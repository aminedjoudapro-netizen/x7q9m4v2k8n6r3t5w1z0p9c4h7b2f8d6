//! Generate a versioned, redacted diagnostic summary from one report.

#![forbid(unsafe_code)]

use std::{fmt, str};

use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

pub const MAX_REPORT_BYTES: usize = 4 * 1024 * 1024;
pub const MAX_SECTION_BYTES: usize = 256 * 1024;
pub const MAX_SECTION_ROWS: usize = 128;
pub const SCHEMA: &str = "systemworks.diagnostic-summary";
pub const VERSION: u8 = 1;

const SERVICE_CHECKS: usize = 5;
const CHECK_IDS: [&str; 13] = [
    "services.EventLog",
    "services.wuauserv",
    "services.BITS",
    "services.Dnscache",
    "services.Dhcp",
    "events.bugcheck",
    "events.shutdown",
    "events.apps",
    "events.service",
    "events.update",
    "network.adapters",
    "network.routes",
    "devices.present",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportError {
    ReportTooLarge,
    SectionTooLarge,
    TooManyRows,
    InvalidReport,
    Encoding,
}

impl fmt::Display for ExportError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::ReportTooLarge => "diagnostic report exceeds the byte limit",
            Self::SectionTooLarge => "diagnostic section exceeds the byte limit",
            Self::TooManyRows => "diagnostic section exceeds the row limit",
            Self::InvalidReport => "invalid diagnostic report structure or JSON",
            Self::Encoding => "could not encode the diagnostic summary",
        })
    }
}

impl std::error::Error for ExportError {}

#[derive(Deserialize)]
struct InputReport<'a> {
    #[serde(borrow)]
    diagnostics: Option<&'a RawValue>,
}

#[derive(Deserialize, Default)]
struct Diagnostics<'a> {
    #[serde(borrow)]
    checks: Option<&'a RawValue>,
    #[serde(borrow)]
    findings: Option<&'a RawValue>,
}

#[derive(Deserialize)]
struct Check<'a> {
    #[serde(borrow)]
    id: Option<&'a RawValue>,
    #[serde(borrow)]
    status: Option<&'a RawValue>,
}

#[derive(Deserialize)]
struct Finding<'a> {
    #[serde(borrow)]
    id: Option<&'a RawValue>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    Missing,
    Ok,
    Review,
    Partial,
    Unavailable,
    Invalid,
}

impl Status {
    fn record(&mut self, value: Option<&RawValue>) {
        *self = match (*self, decode_string(value).as_deref()) {
            (Self::Missing, Some("ok")) => Self::Ok,
            (Self::Missing, Some("review")) => Self::Review,
            (Self::Missing, Some("partial")) => Self::Partial,
            (Self::Missing, Some("unavailable")) => Self::Unavailable,
            _ => Self::Invalid,
        };
    }
}

#[derive(Serialize, Default)]
struct CheckCounts {
    ok: u8,
    review: u8,
    partial: u8,
    unavailable: u8,
    invalid: u8,
    missing: u8,
}

#[derive(Serialize)]
struct FindingCounts {
    observed: u8,
}

#[derive(Serialize)]
struct Summary {
    schema: &'static str,
    version: u8,
    checks: CheckCounts,
    findings: FindingCounts,
}

/// Builds a compact JSON summary from a single SystemWorks diagnostic report.
///
/// The input is a UTF-8 JSON object of at most [`MAX_REPORT_BYTES`]. Each
/// diagnostics array has independent byte and row limits. Missing or null
/// diagnostics, checks and findings are treated as absent. An invalid document
/// or invalid section shape returns an error without including input content.
///
/// Output fields, strings and all possible counter ranges are fixed by the
/// schema. The counts cover known diagnostic controls and aggregate findings;
/// a successful export says nothing about the authenticity of the source report.
pub fn export_summary(report_json: &[u8]) -> Result<String, ExportError> {
    if report_json.len() > MAX_REPORT_BYTES {
        return Err(ExportError::ReportTooLarge);
    }
    let report_json = str::from_utf8(report_json).map_err(|_| ExportError::InvalidReport)?;
    let report: InputReport<'_> = read_object(report_json)?;
    let diagnostics: Diagnostics<'_> = match report.diagnostics {
        Some(section) => read_object(section.get())?,
        None => Diagnostics::default(),
    };
    let summary = Summary {
        schema: SCHEMA,
        version: VERSION,
        checks: count_checks(diagnostics.checks)?,
        findings: count_findings(diagnostics.findings)?,
    };
    serde_json::to_string(&summary).map_err(|_| ExportError::Encoding)
}

fn read_object<'a, T: Deserialize<'a>>(json: &'a str) -> Result<T, ExportError> {
    if !json.trim_ascii_start().starts_with('{') {
        return Err(ExportError::InvalidReport);
    }
    serde_json::from_str(json).map_err(|_| ExportError::InvalidReport)
}

fn read_rows(section: Option<&RawValue>) -> Result<Vec<&RawValue>, ExportError> {
    let Some(section) = section else {
        return Ok(Vec::new());
    };
    if section.get().len() > MAX_SECTION_BYTES {
        return Err(ExportError::SectionTooLarge);
    }
    let rows: Vec<_> =
        serde_json::from_str(section.get()).map_err(|_| ExportError::InvalidReport)?;
    if rows.len() > MAX_SECTION_ROWS {
        return Err(ExportError::TooManyRows);
    }
    Ok(rows)
}

fn decode_string(value: Option<&RawValue>) -> Option<String> {
    serde_json::from_str(value?.get()).ok()
}

fn count_checks(section: Option<&RawValue>) -> Result<CheckCounts, ExportError> {
    let mut statuses = [Status::Missing; CHECK_IDS.len()];
    let mut service_manager = Status::Missing;
    for row in read_rows(section)? {
        let check: Check<'_> = read_object(row.get())?;
        let Some(id) = decode_string(check.id) else {
            continue;
        };
        if id == "services.scm" {
            service_manager.record(check.status);
        } else if let Some(index) = CHECK_IDS.iter().position(|known| *known == id) {
            statuses[index].record(check.status);
        }
    }

    if service_manager != Status::Missing {
        let services = &mut statuses[..SERVICE_CHECKS];
        let all_missing = services.iter().all(|status| *status == Status::Missing);
        services.fill(if service_manager == Status::Unavailable && all_missing {
            Status::Unavailable
        } else {
            Status::Invalid
        });
    }

    let mut counts = CheckCounts::default();
    for status in statuses {
        match status {
            Status::Ok => counts.ok += 1,
            Status::Review => counts.review += 1,
            Status::Partial => counts.partial += 1,
            Status::Unavailable => counts.unavailable += 1,
            Status::Invalid => counts.invalid += 1,
            Status::Missing => counts.missing += 1,
        }
    }
    Ok(counts)
}

fn count_findings(section: Option<&RawValue>) -> Result<FindingCounts, ExportError> {
    let mut seen = [false; CHECK_IDS.len() + 1];
    for row in read_rows(section)? {
        let finding: Finding<'_> = read_object(row.get())?;
        let id = decode_string(finding.id);
        let index = match id.as_deref() {
            Some("storage.system_free_space") => Some(CHECK_IDS.len()),
            Some(id) if id != "network.routes" => CHECK_IDS.iter().position(|known| *known == id),
            _ => None,
        };
        if let Some(index) = index {
            seen[index] = true;
        }
    }
    let observed = seen.iter().filter(|entry| **entry).count() as u8;
    Ok(FindingCounts { observed })
}
