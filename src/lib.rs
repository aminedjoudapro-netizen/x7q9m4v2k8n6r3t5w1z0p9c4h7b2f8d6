pub mod hardware;
pub mod recovery;
pub mod windows;

use serde_json::{Value, json};
use std::path::Path;
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

pub fn collect() -> Result<Value, String> {
    let hardware = std::thread::scope(|scope| {
        let system = scope.spawn(windows::scan);
        let metrics = hardware::snapshot();
        system
            .join()
            .map(|diagnostics| (metrics, diagnostics))
            .map_err(|_| "Diagnostic worker failed")
    })?;
    let timestamp = OffsetDateTime::now_utc()
        .format(&Rfc3339)
        .map_err(|e| e.to_string())?;
    Ok(json!({"timestamp": timestamp, "hardware": hardware.0, "diagnostics": hardware.1}))
}

pub fn scan_and_save(dir: &Path) -> Result<Value, String> {
    let report = collect()?;
    recovery::Store::open(dir)?.append(report.clone())?;
    Ok(report)
}
