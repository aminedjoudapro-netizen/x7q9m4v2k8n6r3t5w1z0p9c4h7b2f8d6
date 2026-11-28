//! Converts minimized, individual Windows System events to correlation observations.
//!
//! A v1 batch begins with the exact line [`V1_HEADER`]. Subsequent rows contain
//! four tab-separated fields, in order.
//!
//! | Field | Required representation |
//! |---|---|
//! | Evidence reference | `system:<generation>:<record>`, with a nonzero `u32` generation and nonzero `u64` event record ID |
//! | Provider | `kernel-power` for Microsoft-Windows-Kernel-Power, `wer-systemerrorreporting` for Microsoft-Windows-WER-SystemErrorReporting, or `other` |
//! | Event ID | Windows event ID as a `u16` |
//! | Creation time | UTC FILETIME in 100 ns ticks since 1601-01-01, in the range `0..=i64::MAX`, or `-` if unavailable |
//!
//! Numbers use canonical unsigned ASCII decimal, without leading zeros. Rows
//! accept LF and CRLF. The input covers a single host and its System log. The
//! source assigns a generation number that changes when record IDs can restart.
//! No host or user identifier, event message, or event payload is part of v1.
//!
//! Only Kernel-Power 41 and WER-SystemErrorReporting 1001 participate in the
//! current rule. Other tuples are represented by [`ObservationKind::Other`].
//! Coverage counters and scan timestamps in historical reports cannot supply
//! these individual observations.
//!
//! [Windows FILETIME reference](https://learn.microsoft.com/en-us/windows/win32/sysinfo/file-times)

use std::fmt;
use std::num::{NonZeroU32, NonZeroU64};
use std::str::FromStr;

use super::{Observation, ObservationKind};

pub const V1_HEADER: &str = "systemworks.windows-events/v1";

const UNIX_EPOCH_FILETIME: i64 = 116_444_736_000_000_000;
const FILETIME_TICKS_PER_MILLISECOND: i64 = 10_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordField {
    Columns,
    EvidenceId,
    Provider,
    EventId,
    Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdapterError {
    /// No supported version header was present.
    UnsupportedFormat,
    /// A field was invalid. The line number is one-based and includes the header.
    InvalidRecord { line: usize, field: RecordField },
}

impl fmt::Display for AdapterError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedFormat => write!(formatter, "unsupported Windows event batch format"),
            Self::InvalidRecord { line, field } => {
                write!(
                    formatter,
                    "invalid {field:?} in Windows event batch at line {line}"
                )
            }
        }
    }
}

impl std::error::Error for AdapterError {}

/// Converts an entire event batch or reports the first invalid field.
///
/// Evidence IDs borrow from the input. Missing dates remain `None`. Fractional
/// Unix milliseconds round down, including before 1970-01-01. Duplicate
/// references are passed through for [`crate::correlate`] to resolve using the
/// normalized kinds and timestamps. An empty v1 batch is valid.
///
/// ```
/// use systemworks_correlation::{adapter, correlate};
///
/// let batch = concat!(
///     "systemworks.windows-events/v1\n",
///     "system:1:41\tkernel-power\t41\t116444736000000000\n",
///     "system:1:42\twer-systemerrorreporting\t1001\t116444736010000000",
/// );
/// let observations = adapter::adapt(batch)?;
/// let result = correlate(&observations);
/// assert_eq!(result.associations[0].separation_ms, 1_000);
/// # Ok::<(), adapter::AdapterError>(())
/// ```
pub fn adapt(batch: &str) -> Result<Vec<Observation<'_>>, AdapterError> {
    let mut lines = batch.lines();
    if lines.next() != Some(V1_HEADER) {
        return Err(AdapterError::UnsupportedFormat);
    }

    lines
        .enumerate()
        .map(|(index, row)| {
            parse_record(row).map_err(|field| AdapterError::InvalidRecord {
                line: index + 2,
                field,
            })
        })
        .collect()
}

fn parse_record(row: &str) -> Result<Observation<'_>, RecordField> {
    let mut fields = row.split('\t');
    let (Some(evidence_id), Some(provider), Some(event_id), Some(created_at), None) = (
        fields.next(),
        fields.next(),
        fields.next(),
        fields.next(),
        fields.next(),
    ) else {
        return Err(RecordField::Columns);
    };

    let (generation, record) = evidence_id
        .strip_prefix("system:")
        .and_then(|reference| reference.split_once(':'))
        .ok_or(RecordField::EvidenceId)?;
    decimal::<NonZeroU32>(generation).ok_or(RecordField::EvidenceId)?;
    decimal::<NonZeroU64>(record).ok_or(RecordField::EvidenceId)?;

    let event_id = decimal::<u16>(event_id).ok_or(RecordField::EventId)?;
    let kind = match (provider, event_id) {
        ("kernel-power", 41) => ObservationKind::UnexpectedRestart,
        ("wer-systemerrorreporting", 1001) => ObservationKind::BugCheck,
        ("kernel-power" | "wer-systemerrorreporting" | "other", _) => ObservationKind::Other,
        _ => return Err(RecordField::Provider),
    };
    let timestamp_ms = if created_at == "-" {
        None
    } else {
        let ticks = decimal::<i64>(created_at).ok_or(RecordField::Timestamp)?;
        Some((ticks - UNIX_EPOCH_FILETIME).div_euclid(FILETIME_TICKS_PER_MILLISECOND))
    };
    Ok(Observation {
        evidence_id,
        kind,
        timestamp_ms,
    })
}

fn decimal<T: FromStr>(value: &str) -> Option<T> {
    if value.is_empty()
        || (value.len() > 1 && value.starts_with('0'))
        || !value.bytes().all(|byte| byte.is_ascii_digit())
    {
        return None;
    }
    value.parse().ok()
}
