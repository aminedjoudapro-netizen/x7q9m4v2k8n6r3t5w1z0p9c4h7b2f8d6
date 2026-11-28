//! Read-only process ranking and system-wide physical memory snapshot.
use serde_json::{Value, json};
use std::{mem::size_of, ptr::null_mut};
use windows_sys::Win32::{
    Foundation::{CloseHandle, ERROR_NO_MORE_FILES, GetLastError, HANDLE, INVALID_HANDLE_VALUE},
    System::{
        Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
            TH32CS_SNAPPROCESS,
        },
        ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS},
        SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX},
        Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION},
    },
};

const TOP_COUNT: usize = 5;
const HIGH_LOAD: u8 = 85;

struct Handle(HANDLE);

impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: Handle is only constructed from a successful Win32 handle acquisition.
        unsafe { CloseHandle(self.0) };
    }
}

#[derive(Clone)]
struct Process {
    name: String,
    working_set_bytes: usize,
}

struct Memory {
    total_bytes: u64,
    available_bytes: u64,
    load_percent: u8,
}

fn system_memory() -> Option<Memory> {
    let mut memory = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    // SAFETY: memory is a writable, initialized MEMORYSTATUSEX with the required length.
    if unsafe { GlobalMemoryStatusEx(&mut memory) } == 0 {
        return None;
    }
    physical_memory(memory.ullTotalPhys, memory.ullAvailPhys, memory.dwMemoryLoad)
}

fn physical_memory(total_bytes: u64, available_bytes: u64, load_percent: u32) -> Option<Memory> {
    if total_bytes == 0 || available_bytes > total_bytes || load_percent > 100 {
        return None;
    }
    Some(Memory { total_bytes, available_bytes, load_percent: load_percent as u8 })
}

fn process_name(field: &[u16]) -> Option<String> {
    let end = field.iter().position(|character| *character == 0).unwrap_or(field.len());
    let name = String::from_utf16_lossy(&field[..end]);
    let base = name.rsplit(['\\', '/']).next()?.trim();
    if base.is_empty() || base.chars().any(char::is_control) {
        return None;
    }
    Some(base.to_owned())
}

fn resident_process(entry: &PROCESSENTRY32W) -> Option<Process> {
    let name = process_name(&entry.szExeFile)?;
    // SAFETY: OpenProcess takes a snapshot PID and a read-only, limited query mask.
    // K32GetProcessMemoryInfo requires only this right on supported Windows versions.
    let raw = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, entry.th32ProcessID) };
    if raw == null_mut() {
        return None;
    }
    let process = Handle(raw);
    let size = size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
    let mut counts = PROCESS_MEMORY_COUNTERS { cb: size, ..Default::default() };
    // SAFETY: the query handle remains live and counts is a writable buffer of the given size.
    if unsafe { K32GetProcessMemoryInfo(process.0, &mut counts, size) } == 0 {
        return None;
    }
    Some(Process { name, working_set_bytes: counts.WorkingSetSize })
}

fn process_rows() -> Result<(Vec<Process>, usize), String> {
    // SAFETY: TH32CS_SNAPPROCESS takes a zero process selector for the system list.
    let raw = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    if raw == INVALID_HANDLE_VALUE {
        return Err("process_list_unavailable".into());
    }
    let table = Handle(raw);
    let mut entry = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
    let mut rows = Vec::new();
    let mut skipped = 0;
    // SAFETY: table is live and entry is initialized with the required size.
    let mut more = unsafe { Process32FirstW(table.0, &mut entry) };
    while more != 0 {
        match resident_process(&entry) {
            Some(process) => rows.push(process),
            None => skipped += 1,
        }
        // SAFETY: table remains live and entry remains writable.
        more = unsafe { Process32NextW(table.0, &mut entry) };
    }
    // SAFETY: capture the current thread's last-error value immediately after the failed call.
    if unsafe { GetLastError() } != ERROR_NO_MORE_FILES {
        return Err("process_list_incomplete".into());
    }
    Ok((rows, skipped))
}

fn report(mut processes: Vec<Process>, skipped: usize, memory: Option<Memory>) -> Value {
    processes.sort_unstable_by(|left, right| {
        right.working_set_bytes.cmp(&left.working_set_bytes).then(left.name.cmp(&right.name))
    });
    let readable = processes.len();
    let top: Vec<_> = processes.into_iter().take(TOP_COUNT).map(|row| {
        json!({ "name": row.name, "working_set_bytes": row.working_set_bytes })
    }).collect();

    let memory_data = memory.as_ref().map(|info| json!({
        "total_bytes": info.total_bytes,
        "available_bytes": info.available_bytes,
        "used_bytes": info.total_bytes - info.available_bytes,
        "load_percent": info.load_percent
    }));
    let high_load = memory.is_some_and(|info| info.load_percent >= HIGH_LOAD);
    let recommendation = if high_load {
        json!({
            "id": "resample_high_memory_usage",
            "en": "Physical memory use is high in this snapshot. Check again if slowdowns persist. If an app you recognize stays high, save your work before closing it normally.",
            "fr": "L’utilisation de la mémoire physique est élevée sur ce relevé. Reprenez une mesure si les ralentissements persistent. Si une application connue reste gourmande, enregistrez votre travail avant de la fermer normalement."
        })
    } else {
        Value::Null
    };
    json!({
        "top": top,
        "readable": readable,
        "unavailable": skipped,
        "memory": memory_data,
        "working_set_notice": {
            "en": "This list is a snapshot of reading-accessible processes. Shared pages may appear in several rows. Adding the rows does not measure system-wide memory use.",
            "fr": "Cette liste montre les processus accessibles en lecture au moment du relevé. Des pages partagées peuvent figurer dans plusieurs lignes. La somme des lignes ne mesure pas l’utilisation globale de la mémoire."
        },
        "recommendation": recommendation
    })
}

/// Captures a one-time observation with no process or system modifications.
pub fn snapshot() -> Result<Value, String> {
    let (processes, skipped) = process_rows()?;
    Ok(report(processes, skipped, system_memory()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks_and_limits_rows_without_summing_working_sets() {
        let processes = [(90, "z"), (90, "b"), (95, "a"), (11, "c"), (15, "d"), (3, "e")]
            .into_iter()
            .map(|(working_set_bytes, name)| Process { name: name.into(), working_set_bytes })
            .collect();
        let result = report(processes, 2, physical_memory(100, 28, 72));
        let rows = result["top"].as_array().unwrap();
        assert_eq!(rows.len(), 5);
        assert_eq!(rows[0]["name"], "a");
        assert_eq!(rows[1]["name"], "b");
        assert_eq!(rows[4]["name"], "c");
        assert_eq!(result["readable"], 6);
        assert_eq!(result["unavailable"], 2);
        assert_eq!(result["memory"]["used_bytes"], 72);
        assert!(result["recommendation"].is_null());
        assert!(result["working_set_notice"]["fr"].is_string());
    }

    #[test]
    fn handles_unknown_and_inconsistent_memory() {
        for memory in [
            physical_memory(0, 0, 0),
            physical_memory(100, 150, 50),
            physical_memory(100, 50, 105),
        ] {
            let result = report(Vec::new(), 0, memory);
            assert!(result["memory"].is_null());
            assert!(result["recommendation"].is_null());
        }
    }

    #[test]
    fn suggests_rechecking_only_after_high_usage() {
        let low = report(Vec::new(), 0, physical_memory(100, 16, 84));
        let high = report(Vec::new(), 0, physical_memory(100, 15, 85));
        assert!(low["recommendation"].is_null());
        assert_eq!(high["recommendation"]["id"], "resample_high_memory_usage");
        assert!(high["recommendation"]["en"].is_string());
        assert!(high["recommendation"]["fr"].is_string());
    }

    #[test]
    fn names_exclude_paths_and_control_characters() {
        for value in ["C:\\Test\\program.exe", "/fixture/program.exe", "program.exe\0unused"] {
            assert_eq!(process_name(&value.encode_utf16().collect::<Vec<_>>()).as_deref(), Some("program.exe"));
        }
        assert!(process_name(&[b'a' as u16, 7, b'b' as u16]).is_none());
    }

    #[test]
    fn live_windows_processes_are_ranked() {
        // Never print or persist this snapshot or process names.
        let result = snapshot().unwrap();
        let rows = result["top"].as_array().unwrap();
        assert!(!rows.is_empty() && rows.len() <= TOP_COUNT);
        assert!(rows.windows(2).all(|w| w[0]["working_set_bytes"].as_u64() >= w[1]["working_set_bytes"].as_u64()));
        for row in rows {
            let name = row["name"].as_str().expect("process basename");
            assert!(!name.contains(['\\', '/']));
        }
        let total = result["memory"]["total_bytes"].as_u64().expect("physical memory");
        let available = result["memory"]["available_bytes"].as_u64().expect("available memory");
        let used = result["memory"]["used_bytes"].as_u64().expect("used memory");
        assert_eq!(used + available, total);
    }
}
