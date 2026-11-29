//! Read-only, bounded correlation of System log records from this installation.
use serde_json::{Value, json};
use std::{io::Read, process::Stdio, thread, time::{Duration, Instant}};
use systemworks_correlation::{Observation, ObservationKind, correlate};

const QUERY: &str = r#"
$ErrorActionPreference = 'Stop'
$PSModuleAutoLoadingPreference = 'None'
Import-Module ([IO.Path]::Combine($PSHOME,'Modules','Microsoft.PowerShell.Diagnostics','Microsoft.PowerShell.Diagnostics.psd1'))
$xpath="*[System[((Provider[@Name='Microsoft-Windows-Kernel-Power'] and EventID=41) or (Provider[@Name='Microsoft-Windows-WER-SystemErrorReporting'] and EventID=1001)) and TimeCreated[timediff(@SystemTime) <= 604800000]]]"
try {
 foreach ($r in @(Microsoft.PowerShell.Diagnostics\Get-WinEvent -LogName System -FilterXPath $xpath -MaxEvents 48)) {
   $ms=([DateTimeOffset]$r.TimeCreated).ToUnixTimeMilliseconds()
   [Console]::WriteLine(('{0} {1} {2}' -f $r.RecordId,$r.Id,$ms))
 }
} catch { if ($_.FullyQualifiedErrorId -notlike 'NoMatchingEventsFound,*') { exit 1 } }
"#;

fn query() -> Result<String, ()> {
    let dir = crate::dns_repair::system_directory().map_err(|_| ())?;
    let mut child = crate::dns_repair::child_command(&dir, r"WindowsPowerShell\v1.0\powershell.exe")
        .args(["-NoProfile","-NonInteractive","-NoLogo","-Command", QUERY])
        .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|_| ())?;
    let deadline = Instant::now() + Duration::from_secs(12);
    loop {
        match child.try_wait() {
            Ok(Some(exit)) if exit.success() => break,
            Ok(Some(_)) => return Err(()),
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(50)),
            _ => { let _ = child.kill(); let _ = child.wait(); return Err(()); }
        }
    }
    let mut text = String::new();
    child.stdout.take().ok_or(())?.take(4097).read_to_string(&mut text).map_err(|_| ())?;
    if text.len()>4096 { return Err(()); }
    Ok(text)
}

fn analyze(text: &str) -> Option<Value> {
    let mut observations = Vec::new();
    for line in text.lines() {
        let mut fields = line.split_ascii_whitespace();
        let id = fields.next()?;
        id.parse::<u64>().ok()?;
        let kind = match fields.next()? {
            "41" => ObservationKind::UnexpectedRestart,
            "1001" => ObservationKind::BugCheck,
            _ => return None,
        };
        let timestamp_ms = Some(fields.next()?.parse().ok()?);
        if fields.next().is_some() || observations.len() >= 48 { return None; }
        observations.push(Observation { evidence_id:id, kind, timestamp_ms });
    }
    let associations = correlate(&observations).associations.into_iter().map(|pair| json!({
        "restart_record":pair.restart_evidence_id,"bugcheck_record":pair.bugcheck_evidence_id,
        "separation_ms":pair.separation_ms
    })).collect::<Vec<_>>();
    Some(json!({"available":true,"records":observations.len(),"associations":associations}))
}

pub fn snapshot() -> Value {
    query().ok().and_then(|text|analyze(&text)).unwrap_or_else(||json!({"available":false}))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn pairs_require_two_distinct_observations() {
        assert_eq!(analyze("41 41 1000").unwrap()["associations"],json!([]));
        assert_eq!(analyze("41 41 1000\n42 1001 2100").unwrap()["associations"][0]["separation_ms"],1100);
        assert!(analyze("bad data").is_none());
    }
}

