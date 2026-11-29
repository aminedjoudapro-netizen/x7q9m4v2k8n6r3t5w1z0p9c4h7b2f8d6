//! Clears only the local Windows DNS client cache after explicit consent.
//!
//! Preconditions: a readable local DNS client cache, the inbox Windows tools, and
//! a token already authorized by Windows. This module never requests elevation.
//! Risk: subsequent lookups may take longer or depend on DNS reachability once
//! cached entries are removed. No settings are exported or changed. The cache
//! is transient and repopulates naturally. Discarded entries cannot be restored.
//! A verified result means an independent read observed zero cache entries.
//! It does not establish resolution of the original DNS symptom.

use serde_json::{Value, json};
use std::{
    ffi::OsString,
    io::Read,
    os::windows::{ffi::OsStringExt, process::CommandExt},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::Mutex,
    thread,
    time::{Duration, Instant},
};
use windows_sys::Win32::System::{
    SystemInformation::GetSystemDirectoryW, Threading::CREATE_NO_WINDOW,
};

const LIMIT: Duration = Duration::from_secs(8);
const MAX_COUNT_OUTPUT: u64 = 32;
const PROBE_SCRIPT: &str = r#"
    $ErrorActionPreference = 'Stop'
    $PSModuleAutoLoadingPreference = 'None'
    try {
        $manifest = [IO.Path]::Combine($PSHOME, 'Modules\DnsClient\DnsClient.psd1')
        Import-Module -Name $manifest -ErrorAction Stop
        $count = @(DnsClient\Get-DnsClientCache -ErrorAction Stop).Count
        [Console]::WriteLine($count.ToString([Globalization.CultureInfo]::InvariantCulture))
    } catch { exit 1 }
"#;
static ACTIVE: Mutex<()> = Mutex::new(());

#[derive(Clone, Copy)]
enum ProcessFailure {
    Start,
    Exit,
    Timeout,
    Read,
}

/// Caller must supply explicit confirmation and execute this blocking routine on a worker.
pub fn repair(confirmed: bool) -> Result<Value, String> {
    if !confirmed {
        return Err("dns_confirmation_required".into());
    }
    let _guard = ACTIVE.try_lock().map_err(|_| "dns_repair_busy")?;
    let directory = system_directory()?;
    repair_with(confirmed, || probe(&directory), || flush(&directory))
}

fn outcome(state: &str, reason: &str, before: Option<u32>, after: Option<u32>) -> Value {
    json!({
        "id": "dns-client-cache",
        "state": state,
        "reason": reason,
        "beforeCount": before,
        "afterCount": after,
        "rollbackAvailable": false
    })
}

fn repair_with(
    confirmed: bool,
    mut probe: impl FnMut() -> Result<u32, ProcessFailure>,
    flush: impl FnOnce() -> Result<(), ProcessFailure>,
) -> Result<Value, String> {
    if !confirmed {
        return Err("dns_confirmation_required".into());
    }
    let before = match probe() {
        Ok(0) => return Ok(outcome("already_clear", "no_cache_entries", Some(0), Some(0))),
        Ok(count) => Some(count),
        Err(_) => return Ok(outcome("failed", "precheck_unavailable", None, None)),
    };

    match flush() {
        Ok(()) => match probe() {
            Ok(after @ 0) => Ok(outcome("verified", "empty_cache_observed", before, Some(after))),
            Ok(after) => Ok(outcome("partial", "cache_entries_observed", before, Some(after))),
            Err(_) => Ok(outcome("partial", "verification_unavailable", before, None)),
        },
        Err(ProcessFailure::Timeout | ProcessFailure::Read) => {
            // The process may have altered the cache before its completion became uncertain.
            // Record an independent observation without attributing it to this invocation.
            Ok(outcome("partial", "execution_unconfirmed", before, probe().ok()))
        }
        Err(ProcessFailure::Start) => Ok(outcome("failed", "could_not_start", before, None)),
        Err(ProcessFailure::Exit) => Ok(outcome("failed", "windows_rejected", before, None)),
    }
}

pub(crate) fn system_directory() -> Result<PathBuf, String> {
    let mut buffer = [0u16; 512];
    // SAFETY: the buffer is writable for the number of UTF-16 elements passed.
    let length = unsafe { GetSystemDirectoryW(buffer.as_mut_ptr(), buffer.len() as u32) } as usize;
    if length == 0 || length >= buffer.len() {
        return Err("dns_system_directory_unavailable".into());
    }
    let directory = PathBuf::from(OsString::from_wide(&buffer[..length]));
    if directory.is_absolute() {
        Ok(directory)
    } else {
        Err("dns_system_directory_unavailable".into())
    }
}

pub(crate) fn child_command(directory: &Path, program: &str) -> Command {
    let mut command = Command::new(directory.join(program));
    command
        .current_dir(directory)
        .env("PATH", directory)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW);
    command
}

fn probe(directory: &Path) -> Result<u32, ProcessFailure> {
    let modules = directory.join(r"WindowsPowerShell\v1.0\Modules");
    let mut command = child_command(directory, r"WindowsPowerShell\v1.0\powershell.exe");
    command
        .env("PSModulePath", modules)
        .args(["-NoLogo", "-NoProfile", "-NonInteractive", "-Command", PROBE_SCRIPT])
        .stdout(Stdio::piped());
    let mut child = command.spawn().map_err(|_| ProcessFailure::Start)?;
    wait(&mut child)?;
    let mut bytes = Vec::new();
    child
        .stdout
        .take()
        .ok_or(ProcessFailure::Read)?
        .take(MAX_COUNT_OUTPUT + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| ProcessFailure::Read)?;
    parse_count(&bytes)
}

fn parse_count(bytes: &[u8]) -> Result<u32, ProcessFailure> {
    if bytes.len() as u64 > MAX_COUNT_OUTPUT {
        return Err(ProcessFailure::Read);
    }
    let count = std::str::from_utf8(bytes).map_err(|_| ProcessFailure::Read)?.trim();
    if count.is_empty() || !count.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(ProcessFailure::Read);
    }
    count.parse().map_err(|_| ProcessFailure::Read)
}

fn flush(directory: &Path) -> Result<(), ProcessFailure> {
    // Invoke the inbox executable directly. The switch is fixed and there is no shell.
    let mut child = child_command(directory, "ipconfig.exe")
        .arg("/flushdns")
        .stdout(Stdio::null())
        .spawn()
        .map_err(|_| ProcessFailure::Start)?;
    wait(&mut child)
}

fn wait(child: &mut std::process::Child) -> Result<(), ProcessFailure> {
    let deadline = Instant::now() + LIMIT;
    let failure = loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                return if status.success() { Ok(()) } else { Err(ProcessFailure::Exit) };
            }
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(20)),
            Ok(None) => break ProcessFailure::Timeout,
            Err(_) => break ProcessFailure::Read,
        }
    };
    if child.kill().is_ok() {
        let _ = child.wait();
    }
    Err(failure)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn simulate(
        initial: Result<u32, ProcessFailure>,
        final_count: Result<u32, ProcessFailure>,
        operation: Result<(), ProcessFailure>,
    ) -> Value {
        let mut responses = [initial, final_count].into_iter();
        repair_with(true, || responses.next().unwrap(), || operation).unwrap()
    }

    #[test]
    fn refusal_never_starts_a_probe_or_a_flush() {
        assert_eq!(
            repair_with(false, || panic!("probe"), || panic!("flush")),
            Err("dns_confirmation_required".into())
        );
        assert_eq!(repair(false), Err("dns_confirmation_required".into()));
    }

    #[test]
    fn unavailable_or_empty_baseline_never_flushes() {
        let unavailable = repair_with(true, || Err(ProcessFailure::Start), || panic!("flush")).unwrap();
        let empty = repair_with(true, || Ok(0), || panic!("flush")).unwrap();
        assert_eq!(unavailable["reason"], "precheck_unavailable");
        assert_eq!(empty["state"], "already_clear");
        assert_eq!(empty["beforeCount"], 0);
    }

    #[test]
    fn success_requires_an_independent_empty_cache_observation() {
        let verified = simulate(Ok(12), Ok(0), Ok(()));
        assert_eq!(verified["state"], "verified");
        assert_eq!(verified["beforeCount"], 12);
        assert_eq!(verified["afterCount"], 0);
        assert_eq!(verified["rollbackAvailable"], false);
        for after in [Ok(2), Err(ProcessFailure::Read)] {
            assert_eq!(simulate(Ok(12), after, Ok(()))["state"], "partial");
        }
    }

    #[test]
    fn rejection_or_timeout_never_claims_success() {
        for (failure, state, reason) in [
            (ProcessFailure::Exit, "failed", "windows_rejected"),
            (ProcessFailure::Start, "failed", "could_not_start"),
        ] {
            let mut baseline = Some(8);
            let report = repair_with(true, || Ok(baseline.take().expect("baseline only")), || Err(failure))
                .unwrap();
            assert_eq!(report["state"], state);
            assert_eq!(report["reason"], reason);
            assert!(report["afterCount"].is_null());
        }
    }

    #[test]
    fn uncertain_execution_observes_again_without_claiming_success_or_repeating_the_flush() {
        for operation in [ProcessFailure::Timeout, ProcessFailure::Read] {
            for (observation, expected) in [(Ok(0), Some(0)), (Ok(2), Some(2)), (Err(ProcessFailure::Read), None)] {
                let report = simulate(Ok(8), observation, Err(operation));
                assert_eq!(report["state"], "partial");
                assert_eq!(report["reason"], "execution_unconfirmed");
                assert_eq!(report["afterCount"], json!(expected));
            }
        }
    }

    #[test]
    fn only_an_invariant_numeric_count_is_accepted() {
        assert!(matches!(parse_count(b"42\r\n"), Ok(42)));
        for bad in [
            &b""[..], b"Warning\r\n0", b"+0", b"0\n0", b"4294967296", &[0xff],
            b"000000000000000000000000000000000",
        ] {
            assert!(parse_count(bad).is_err());
        }
    }
}
