mod stability;
pub mod service_repair;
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
    collect_with("standard", &[])
}

pub fn collect_with(level: &str, groups: &[String]) -> Result<Value, String> {
    if level == "custom" {
        let unique: std::collections::HashSet<_> = groups.iter().collect();
        if groups.is_empty() || groups.len() > 4 || unique.len() != groups.len()
            || groups.iter().any(|g| !matches!(g.as_str(),"events"|"network"|"devices"|"services")) {
            return Err("invalid_scan_groups".into());
        }
    } else if !groups.is_empty() || !matches!(level,"standard"|"quick"|"deep"|"full") {
        return Err("invalid_scan_level".into());
    }
    let (hardware, mut diagnostics) = std::thread::scope(|scope| {
        let system = scope.spawn(|| match level {
            "quick" => windows::scan_quick(),
            "deep" | "full" => windows::scan_deep(),
            "custom" => windows::scan_custom(groups),
            _ => windows::scan(),
        });
        let metrics = hardware::snapshot();
        system
            .join()
            .map(|diagnostics| (metrics, diagnostics))
            .map_err(|_| "Diagnostic worker failed")
    })?;
    if let Some(finding) = storage_diagnostic::assess(&hardware) {
        diagnostics["findings"].as_array_mut().ok_or("Invalid findings structure")?.push(finding);
    }
    if level == "full" { diagnostics["stability"] = stability::snapshot(); }
    diagnostics["service_plan"] = service_repair::plan();
    diagnostics["procedures"] = repair_evidence::catalog(&diagnostics);
    let timestamp = OffsetDateTime::now_utc()
        .format(&Rfc3339)
        .map_err(|e| e.to_string())?;
    Ok(json!({"scan_level": level, "scan_groups":groups, "timestamp": timestamp, "hardware": hardware, "diagnostics": diagnostics}))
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
