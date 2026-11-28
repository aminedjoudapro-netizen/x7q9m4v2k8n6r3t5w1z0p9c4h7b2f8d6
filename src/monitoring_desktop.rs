use serde::Deserialize;
use serde_json::Value;
use std::{io, path::{Path, PathBuf}, sync::Mutex};
use systemworks::monitoring::{FEATURE, Language, Mode, Monitor, Preferences};
use tauri::{AppHandle, Manager, Wry, menu::{Menu, MenuItem}, tray::{MouseButton, TrayIconBuilder, TrayIconEvent}};
use windows_sys::{
    Win32::{Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS}, System::Registry::{HKEY_CURRENT_USER, REG_SZ, RegDeleteKeyValueW, RegSetKeyValueW}},
    w,
};

const TRAY: &str = "systemworks-monitor";
const OPEN: &str = "monitor-open";
const STATE: &str = "monitor-state";
const PAUSE: &str = "monitor-pause";
const RESUME: &str = "monitor-resume";
const QUIT: &str = "monitor-quit";
const UNAVAILABLE: &str = "monitoring_unavailable";
const RUN_PATH: *const u16 = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const STARTUP_NAME: *const u16 = w!("SystemWorksBackground");

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "camelCase", deny_unknown_fields)]
pub enum Request {
    Status,
    Start,
    Stop,
    Pause,
    Resume,
    Preferences {
        #[serde(rename = "closeToTray")]
        close_to_tray: Option<bool>,
        #[serde(rename = "autoStart")]
        auto_start: Option<bool>,
        #[serde(rename = "intervalSeconds")]
        interval_seconds: Option<u64>,
        language: Option<Language>,
    },
}

pub struct DesktopMonitor {
    monitor: Monitor,
    shortcuts: [MenuItem<Wry>; 5],
    changes: Mutex<()>,
    validation: bool,
}

impl DesktopMonitor {
    pub fn setup(app: &AppHandle, device: PathBuf, validation: bool, at_login: bool) -> Result<(), Box<dyn std::error::Error>> {
        let path = device.with_file_name("monitoring");
        let monitor = match Monitor::open(path, move || systemworks::entitlements::require(&device, FEATURE)) {
            Ok(monitor) => monitor,
            Err(_) => {
                if at_login { app.exit(0); }
                return Ok(());
            }
        };
        let shortcuts = [
            MenuItem::with_id(app, OPEN, "Ouvrir SystemWorks", true, None::<&str>)?,
            MenuItem::with_id(app, STATE, "Surveillance désactivée", true, None::<&str>)?,
            MenuItem::with_id(app, PAUSE, "Pause", false, None::<&str>)?,
            MenuItem::with_id(app, RESUME, "Reprendre", false, None::<&str>)?,
            MenuItem::with_id(app, QUIT, "Quitter complètement", true, None::<&str>)?,
        ];
        let menu = Menu::with_items(app, &[&shortcuts[0], &shortcuts[1], &shortcuts[2], &shortcuts[3], &shortcuts[4]])?;
        let icon = app.default_window_icon().ok_or_else(|| io::Error::other(UNAVAILABLE))?;
        TrayIconBuilder::with_id(TRAY)
            .icon(icon.clone())
            .menu(&menu)
            .show_menu_on_left_click(false)
            .on_menu_event(|app, event| menu_event(app, event.id().as_ref()))
            .on_tray_icon_event(|tray, event| match event {
                TrayIconEvent::DoubleClick { button: MouseButton::Left, .. } => reopen(tray.app_handle()),
                TrayIconEvent::Click { button: MouseButton::Right, .. } => {
                    if let Some(state) = tray.app_handle().try_state::<Self>() { state.refresh_tray(tray.app_handle(), false); }
                }
                _ => {}
            })
            .build(app)?;
        app.manage(Self { monitor, shortcuts, changes: Mutex::new(()), validation });
        let state = app.state::<Self>();
        if at_login && (!state.monitor.preferences().auto_start || state.monitor.start().is_err()) {
            app.exit(0);
            return Ok(());
        }
        state.refresh_tray(app, at_login);
        if at_login && let Some(window) = app.get_webview_window("main") {
            let _ = window.hide();
        }
        Ok(())
    }

    pub fn request(&self, app: &AppHandle, request: Request) -> Result<Value, String> {
        let _guard = self.changes.lock().map_err(|_| UNAVAILABLE)?;
        match request {
            Request::Status => (),
            Request::Start | Request::Resume => self.monitor.start()?,
            Request::Pause => self.monitor.pause(),
            Request::Stop => self.monitor.stop(),
            Request::Preferences { close_to_tray, auto_start, interval_seconds, language } => {
                let previous = self.monitor.preferences();
                let next = Preferences {
                    close_to_tray: close_to_tray.unwrap_or(previous.close_to_tray),
                    auto_start: auto_start.unwrap_or(previous.auto_start),
                    interval_seconds: interval_seconds.unwrap_or(previous.interval_seconds),
                    language: language.unwrap_or(previous.language),
                }.validate()?;
                let startup_changed = previous.auto_start != next.auto_start;
                if startup_changed && next.auto_start { self.monitor.authorize()?; }
                if startup_changed && !self.validation { set_startup(next.auto_start)?; }
                if let Err(error) = self.monitor.update(next) {
                    if startup_changed && !self.validation {
                        let _ = set_startup(previous.auto_start);
                    }
                    return Err(error);
                }
            }
        }
        if !matches!(request, Request::Status) { self.refresh_tray(app, false); }
        Ok(self.monitor.public_snapshot())
    }

    fn refresh_tray(&self, app: &AppHandle, force_show: bool) {
        let preferences = self.monitor.preferences();
        let mode = self.monitor.mode();
        let french = preferences.language == Language::Fr;
        let title = match (french, mode) {
            (true, Mode::Disabled) => "Surveillance désactivée",
            (true, Mode::Running) => "Surveillance active",
            (true, Mode::Paused) => "Surveillance en pause",
            (true, Mode::Restricted) => "Surveillance réservée à une édition compatible",
            (true, Mode::Unavailable) => "Surveillance indisponible",
            (false, Mode::Disabled) => "Monitoring disabled",
            (false, Mode::Running) => "Monitoring running",
            (false, Mode::Paused) => "Monitoring paused",
            (false, Mode::Restricted) => "Monitoring requires an eligible edition",
            (false, Mode::Unavailable) => "Monitoring unavailable",
        };
        let labels = [
            if french { "Ouvrir SystemWorks" } else { "Open SystemWorks" }, title,
            "Pause", if french { "Reprendre" } else { "Resume" },
            if french { "Quitter complètement" } else { "Quit completely" },
        ];
        for (item, label) in self.shortcuts.iter().zip(labels) { let _ = item.set_text(label); }
        let _ = self.shortcuts[2].set_enabled(mode == Mode::Running);
        let _ = self.shortcuts[3].set_enabled(matches!(mode, Mode::Paused | Mode::Restricted | Mode::Unavailable));
        if let Some(tray) = app.tray_by_id(TRAY) {
            let _ = tray.set_tooltip(Some(format!("SystemWorks · {title}")));
            let hidden = app.get_webview_window("main").and_then(|win| win.is_visible().ok()) == Some(false);
            let _ = tray.set_visible(force_show || hidden || preferences.close_to_tray || mode != Mode::Disabled);
        }
    }

    pub fn hide_on_close(&self, app: &AppHandle) -> bool {
        if self.monitor.preferences().close_to_tray
            && let Some(tray) = app.tray_by_id(TRAY)
            && let Some(window) = app.get_webview_window("main")
            && tray.set_visible(true).is_ok()
        {
            return window.hide().is_ok();
        }
        false
    }

    pub fn shutdown(&self) { self.monitor.shutdown(); }
}

fn reopen(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
    if let Some(state) = app.try_state::<DesktopMonitor>() { state.refresh_tray(app, false); }
}

fn menu_event(app: &AppHandle, id: &str) {
    match id {
        OPEN | STATE => reopen(app),
        QUIT => app.exit(0),
        PAUSE | RESUME => {
            let request = if id == PAUSE { Request::Pause } else { Request::Resume };
            let app = app.clone();
            tauri::async_runtime::spawn_blocking(move || {
                if let Some(state) = app.try_state::<DesktopMonitor>() {
                    let _ = state.request(&app, request);
                }
            });
        }
        _ => {}
    }
}

fn startup_command(executable: &Path) -> Result<Vec<u16>, String> {
    let executable = executable.to_str().filter(|exec| !exec.chars().any(|ch| ch == '"' || ch.is_control())).ok_or(UNAVAILABLE)?;
    let command: Vec<_> = format!("\"{executable}\" --monitor-at-login").encode_utf16().chain([0]).collect();
    if command.len() > 260 { return Err("monitoring_startup_path_too_long".into()); }
    Ok(command)
}

fn set_startup(enable: bool) -> Result<(), String> {
    let result = if enable {
        let executable = std::env::current_exe().map_err(|_| UNAVAILABLE)?;
        let command = startup_command(&executable)?;
        // SAFETY: Les noms constants et la commande UTF-16 sont terminés par NUL.
        unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER, RUN_PATH, STARTUP_NAME, REG_SZ, command.as_ptr().cast(),
                (command.len() * size_of::<u16>()) as u32,
            )
        }
    } else {
        // SAFETY: Les noms UTF-16 constants sont terminés par NUL. Seule cette valeur est supprimée.
        unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_PATH, STARTUP_NAME) }
    };
    match result {
        ERROR_SUCCESS => Ok(()),
        ERROR_FILE_NOT_FOUND if !enable => Ok(()),
        _ => Err(UNAVAILABLE.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn startup_invokes_only_the_quoted_current_program() {
        let command = startup_command(Path::new(r"C:\Program Files\SystemWorks\SystemWorks.exe")).unwrap();
        assert_eq!(String::from_utf16_lossy(&command), "\"C:\\Program Files\\SystemWorks\\SystemWorks.exe\" --monitor-at-login\0");
        assert!(startup_command(Path::new(&format!(r"C:\{}\SystemWorks.exe", "x".repeat(260)))).is_err());
        assert!(startup_command(Path::new("C:\\bad\"path")).is_err());
    }

    #[test]
    fn ipc_actions_validate_the_shape() {
        assert!(serde_json::from_str::<Request>(r#"{"action":"preferences","autoStart":true}"#).is_ok());
        assert!(serde_json::from_str::<Request>(r#"{"action":"preferences","autoStart":"true"}"#).is_err());
        assert!(serde_json::from_str::<Request>(r#"{"action":"preferences","executable":"outside.exe"}"#).is_err());
        assert!(serde_json::from_str::<Request>(r#"{"action":"invalid"}"#).is_err());
    }
}
