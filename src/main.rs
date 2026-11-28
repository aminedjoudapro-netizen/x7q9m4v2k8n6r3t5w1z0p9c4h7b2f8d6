#![windows_subsystem = "windows"]

use serde_json::Value;
use std::sync::Mutex;
use std::{
    path::PathBuf,
    sync::atomic::{AtomicBool, Ordering},
};
use systemworks::recovery::Store;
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

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            scan,
            history,
            recovery_status,
            repair_history
        ])
        .run(tauri::generate_context!())
        .expect("SystemWorks desktop runtime");
}
