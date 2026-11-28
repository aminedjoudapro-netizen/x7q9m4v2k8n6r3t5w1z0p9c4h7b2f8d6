#![windows_subsystem = "windows"]

use serde_json::Value;
use std::sync::{Mutex, OnceLock};
use std::{
    path::PathBuf,
    sync::atomic::{AtomicBool, Ordering},
};
use systemworks::{account::Accounts, licensing, recovery::Store};
use tauri::Manager;

// Tauri can dispatch multiple read commands concurrently. Serialize short disk operations
// inside this process while preserving the filesystem lock against external writers.
static HISTORY_GATE: Mutex<()> = Mutex::new(());
fn with_store<T>(dir: &std::path::Path, operation: impl FnOnce(&Store) -> Result<T, String>) -> Result<T, String> {
    let _gate = HISTORY_GATE.lock().map_err(|_| "History worker interrupted")?;
    operation(&Store::open(dir)?)
}

static SCANNING: AtomicBool = AtomicBool::new(false);
struct ScanGuard;
impl Drop for ScanGuard {
    fn drop(&mut self) {
        SCANNING.store(false, Ordering::Release);
    }
}

fn data(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let leaf = if std::env::args_os().any(|arg| arg == "--validation-profile") {
        "validation-reports"
    } else {
        "reports"
    };
    app.path()
        .app_local_data_dir()
        .map(|p| p.join(leaf))
        .map_err(|e| e.to_string())
}

async fn background<T: Send + 'static>(
    job: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(job)
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn scan(app: tauri::AppHandle) -> Result<Value, String> {
    let dir = data(&app)?;
    if SCANNING
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return Err("A scan is already running".into());
    }
    background(move || {
        let _guard = ScanGuard;
        let report = systemworks::collect()?;
        with_store(&dir, |store| store.append(report.clone()))?;
        Ok(report)
    })
    .await
}

#[tauri::command]
async fn history(app: tauri::AppHandle) -> Result<Vec<Value>, String> {
    let dir = data(&app)?;
    background(move || with_store(&dir, Store::history)).await
}

#[tauri::command]
async fn recovery_status(app: tauri::AppHandle) -> Result<Value, String> {
    let dir = data(&app)?;
    background(move || with_store(&dir, Store::status)).await
}

#[tauri::command]
async fn repair_history(app: tauri::AppHandle, confirmed: bool) -> Result<Value, String> {
    let dir = data(&app)?;
    background(move || with_store(&dir, |store| store.repair(confirmed))).await
}

// Account and device operations share a process-level order, independently of report scans.
static ACCOUNTS: OnceLock<Accounts> = OnceLock::new();
static ACCOUNT_GATE: Mutex<()> = Mutex::new(());

#[tauri::command]
async fn account(app: tauri::AppHandle, request: Value) -> Result<Value, String> {
    let leaf = if std::env::args_os().any(|arg| arg == "--validation-profile") {
        "validation-account"
    } else {
        "account"
    };
    let root = app.path().app_local_data_dir().map_err(|e|e.to_string())?.join(leaf);
    background(move || {
        let _gate = ACCOUNT_GATE.lock().map_err(|_| "account_store_unavailable")?;
        let accounts = ACCOUNTS.get_or_init(Accounts::default);
        let profile = root.join("profiles");
        let entitlement = root.join("device");
        let action = request.get("action").and_then(Value::as_str).ok_or("account_invalid_request")?;
        let is_device_action = matches!(action, "activate" | "renameDevice" | "deactivate");
        let (mut state, device) = if is_device_action {
            let state = accounts.handle(&profile, &serde_json::json!({"action":"state"}))?;
            if action != "activate" && state["signedIn"] != true {
                return Err("account_sign_in_required".into());
            }
            let device = match action {
                "activate" => licensing::activate(&entitlement, request["license"].as_str().ok_or("license-invalid")?)?,
                "renameDevice" => licensing::rename_device(&entitlement, request["name"].as_str().ok_or("license-name-invalid")?)?,
                "deactivate" if request["confirmed"] == true => licensing::deactivate(&entitlement)?,
                _ => return Err("account_confirmation_required".into()),
            };
            (state, device)
        } else if action == "logout" {
            let state = accounts.handle(&profile, &request)?;
            let device = licensing::status(&entitlement).unwrap_or_else(|_| serde_json::json!({
                "plan": null, "expires": null, "deviceId": null, "devices": []
            }));
            (state, device)
        } else {
            // Resolve licence status before a profile mutation so a committed change
            // can never be reported as having failed due to a second store.
            let device = licensing::status(&entitlement)?;
            (accounts.handle(&profile, &request)?, device)
        };
        let fields = state.as_object_mut().ok_or("account_invalid_state")?;
        for key in ["plan","deviceId","devices","expires"] {
            fields.insert(key.into(),device.get(key).ok_or("license-invalid")?.clone());
        }
        fields.insert("version".into(), Value::from(env!("CARGO_PKG_VERSION")));
        Ok(state)
    }).await
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            scan,
            history,
            recovery_status,
            repair_history,
            account
        ])
        .run(tauri::generate_context!())
        .expect("SystemWorks desktop runtime");
}
