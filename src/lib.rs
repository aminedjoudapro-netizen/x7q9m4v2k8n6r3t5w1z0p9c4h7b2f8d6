pub mod account;
pub mod licensing;
pub mod hardware;
pub mod recovery;
pub mod windows;
pub mod storage_diagnostic;

use serde_json::{Value, json};
use std::path::Path;
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

pub fn collect() -> Result<Value, String> {
    let (hardware, mut diagnostics) = std::thread::scope(|scope| {
        let system = scope.spawn(windows::scan);
        let metrics = hardware::snapshot();
        system
            .join()
            .map(|diagnostics| (metrics, diagnostics))
            .map_err(|_| "Diagnostic worker failed")
    })?;
    if let Some(finding) = storage_diagnostic::assess(&hardware) {
        diagnostics["findings"].as_array_mut().ok_or("Invalid findings structure")?.push(finding);
    }
    diagnostics["procedures"] = repair_evidence::catalog(&diagnostics);
    let timestamp = OffsetDateTime::now_utc()
        .format(&Rfc3339)
        .map_err(|e| e.to_string())?;
    Ok(json!({"timestamp": timestamp, "hardware": hardware, "diagnostics": diagnostics}))
}

pub fn scan_and_save(dir: &Path) -> Result<Value, String> {
    let report = collect()?;
    recovery::Store::open(dir)?.append(report.clone())?;
    Ok(report)
}
pub mod entitlements;

pub mod repair_evidence;
pub mod dns_repair;
pub mod performance_sample;
pub mod process_pressure;
pub mod monitoring;
