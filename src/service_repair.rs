//! User-confirmed start of an automatic Windows maintenance service after a recorded failure.
use serde_json::{Value, json};
use std::{
    mem::{size_of, size_of_val},
    ptr, thread,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::{
        ERROR_SERVICE_ALREADY_RUNNING, ERROR_SERVICE_NEVER_STARTED, ERROR_SERVICE_REQUEST_TIMEOUT,
        GetLastError,
    },
    System::Services::*,
};
const ALLOWED: [&str; 2] = ["BITS", "wuauserv"];
struct Handle(SC_HANDLE);
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            CloseServiceHandle(self.0);
        }
    }
}
fn handle(raw: SC_HANDLE) -> Result<Handle, u32> {
    if raw.is_null() {
        Err(unsafe { GetLastError() })
    } else {
        Ok(Handle(raw))
    }
}
fn open(id: &str, access: u32) -> Result<Handle, u32> {
    let mgr = handle(unsafe { OpenSCManagerW(ptr::null(), ptr::null(), SC_MANAGER_CONNECT) })?;
    let name: Vec<u16> = id.encode_utf16().chain(Some(0)).collect();
    handle(unsafe { OpenServiceW(mgr.0, name.as_ptr(), access) })
}
fn status(service: &Handle) -> Result<SERVICE_STATUS, u32> {
    let mut s = SERVICE_STATUS::default();
    if unsafe { QueryServiceStatus(service.0, &mut s) } == 0 {
        Err(unsafe { GetLastError() })
    } else {
        Ok(s)
    }
}
fn automatic(service: &Handle) -> Result<bool, u32> {
    // QueryServiceConfigW documents an 8 KiB maximum. Word storage preserves pointer alignment.
    let mut buf = [0usize; 8192 / size_of::<usize>()];
    let mut needed = 0;
    let config = buf.as_mut_ptr().cast::<QUERY_SERVICE_CONFIGW>();
    if unsafe { QueryServiceConfigW(service.0, config, size_of_val(&buf) as u32, &mut needed) } == 0
    {
        return Err(unsafe { GetLastError() });
    }
    Ok(unsafe { (*config).dwStartType } == SERVICE_AUTO_START)
}
fn eligible(state: u32, exit: u32, is_auto: bool) -> bool {
    state == SERVICE_STOPPED && exit != 0 && exit != ERROR_SERVICE_NEVER_STARTED && is_auto
}
fn candidate(id: &str) -> Result<Option<u32>, u32> {
    let h = open(id, SERVICE_QUERY_STATUS | SERVICE_QUERY_CONFIG)?;
    let s = status(&h)?;
    Ok(eligible(s.dwCurrentState, s.dwWin32ExitCode, automatic(&h)?).then_some(s.dwWin32ExitCode))
}
pub fn plan() -> Value {
    let mut items = vec![];
    let mut unavailable = vec![];
    for id in ALLOWED {
        match candidate(id) {
            Ok(Some(exit)) => items.push(json!({"service":id,"exit":exit})),
            Err(code) => unavailable.push(json!({"service":id,"code":code})),
            _ => (),
        }
    }
    json!({"items":items,"unavailable":unavailable})
}
fn start_checked(
    id: &str,
    expected: u32,
    current: SERVICE_STATUS,
    auto: bool,
    start: impl FnOnce() -> Result<(), u32>,
    mut read: impl FnMut() -> Result<SERVICE_STATUS, u32>,
    mut wait_next: impl FnMut() -> bool,
) -> Result<Value, u32> {
    if current.dwWin32ExitCode != expected
        || !eligible(current.dwCurrentState, current.dwWin32ExitCode, auto)
    {
        return Ok(json!({"service":id,"state":"changed"}));
    }
    match start() {
        Ok(()) => (),
        Err(ERROR_SERVICE_ALREADY_RUNNING) => {
            return Ok(json!({"service":id,"state":"changed","reason":"already_running"}));
        }
        // SCM may have created a process before the service dispatcher timed out.
        Err(ERROR_SERVICE_REQUEST_TIMEOUT) => {
            return Ok(
                json!({"service":id,"state":"unverified","reason":"start_timeout","code":ERROR_SERVICE_REQUEST_TIMEOUT}),
            );
        }
        Err(code) => return Err(code),
    }
    loop {
        let observed = match read() {
            Ok(status) => status,
            Err(code) => {
                return Ok(
                    json!({"service":id,"state":"unverified","reason":"verification_unavailable","code":code}),
                );
            }
        };
        if observed.dwCurrentState == SERVICE_RUNNING {
            return Ok(
                json!({"service":id,"state":"verified","verification":"service_running","windows_state":SERVICE_RUNNING}),
            );
        }
        if observed.dwCurrentState == SERVICE_START_PENDING && wait_next() {
            continue;
        }
        let stopped_with_error =
            observed.dwCurrentState == SERVICE_STOPPED && observed.dwWin32ExitCode != 0;
        return Ok(
            json!({"service":id, "state": if stopped_with_error { "failed" } else { "unverified" },
            "windows_state":observed.dwCurrentState,"code":observed.dwWin32ExitCode,
            "serviceExitCode":observed.dwServiceSpecificExitCode}),
        );
    }
}

fn start_one(id: &str, expected: u32) -> Result<Value, u32> {
    let h = open(
        id,
        SERVICE_QUERY_STATUS | SERVICE_QUERY_CONFIG | SERVICE_START,
    )?;
    let before = status(&h)?;
    let is_auto = automatic(&h)?;
    let mut deadline = None;
    start_checked(
        id,
        expected,
        before,
        is_auto,
        || {
            if unsafe { StartServiceW(h.0, 0, ptr::null()) } == 0 {
                Err(unsafe { GetLastError() })
            } else {
                Ok(())
            }
        },
        || status(&h),
        || {
            let end = *deadline.get_or_insert_with(|| Instant::now() + Duration::from_secs(12));
            let remaining = end.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return false;
            }
            thread::sleep(remaining.min(Duration::from_millis(250)));
            true
        },
    )
}
pub fn execute(id: &str, exit: u32, confirmed: bool) -> Result<Value, String> {
    if !confirmed || !ALLOWED.contains(&id) || !eligible(SERVICE_STOPPED, exit, true) {
        return Err("invalid_service_plan".into());
    }
    Ok(start_one(id, exit)
        .unwrap_or_else(|code| json!({"service":id,"state":"failed","code":code})))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn normal_stops_and_manual_services_do_not_qualify() {
        assert!(!eligible(SERVICE_STOPPED, 0, true));
        assert!(!eligible(
            SERVICE_STOPPED,
            ERROR_SERVICE_NEVER_STARTED,
            true
        ));
        assert!(!eligible(SERVICE_RUNNING, 5, true));
        assert!(!eligible(SERVICE_STOPPED, 5, false));
        assert!(eligible(SERVICE_STOPPED, 5, true));
    }
    #[test]
    fn arbitrary_service_and_missing_consent_are_rejected_before_open() {
        assert!(execute("EventLog", 1, true).is_err());
        assert!(execute("BITS", 1, false).is_err());
        assert!(execute("BITS", 0, true).is_err());
        assert!(execute("wuauserv", ERROR_SERVICE_NEVER_STARTED, true).is_err());
    }

    fn sample(state: u32, code: u32) -> SERVICE_STATUS {
        SERVICE_STATUS {
            dwCurrentState: state,
            dwWin32ExitCode: code,
            ..Default::default()
        }
    }

    #[test]
    fn changed_config_or_exit_rejects_before_a_start_or_verification() {
        for (state, code, automatic) in [
            (SERVICE_RUNNING, 5, true),
            (SERVICE_STOPPED, 0, true),
            (SERVICE_STOPPED, 3, true),
            (SERVICE_STOPPED, 5, false),
        ] {
            let result = start_checked(
                "BITS",
                5,
                sample(state, code),
                automatic,
                || panic!("started"),
                || panic!("queried"),
                || panic!("waited"),
            )
            .unwrap();
            assert_eq!(result["state"], "changed");
        }
    }

    #[test]
    fn dispatcher_errors_preserve_whether_the_system_accepted_the_operation() {
        for (error, outcome) in [
            (ERROR_SERVICE_ALREADY_RUNNING, "changed"),
            (ERROR_SERVICE_REQUEST_TIMEOUT, "unverified"),
        ] {
            let result = start_checked(
                "BITS",
                5,
                sample(SERVICE_STOPPED, 5),
                true,
                || Err(error),
                || panic!("queried"),
                || panic!("waited"),
            )
            .unwrap();
            assert_eq!(result["state"], outcome);
        }
        assert_eq!(
            start_checked(
                "BITS",
                5,
                sample(SERVICE_STOPPED, 5),
                true,
                || Err(5),
                || panic!("queried"),
                || panic!("waited")
            ),
            Err(5)
        );
    }

    #[test]
    fn verified_requires_independent_running_observation_and_preserves_other_outcomes() {
        for (post, state) in [
            (Err(5), "unverified"),
            (Ok(sample(SERVICE_STOPPED, 0)), "unverified"),
            (Ok(sample(SERVICE_STOPPED, 3)), "failed"),
            (Ok(sample(SERVICE_RUNNING, 0)), "verified"),
        ] {
            let mut responses = [Ok(sample(SERVICE_START_PENDING, 0)), post].into_iter();
            let mut remaining = 1;
            let outcome = start_checked(
                "BITS",
                5,
                sample(SERVICE_STOPPED, 5),
                true,
                || Ok(()),
                || responses.next().unwrap(),
                || {
                    remaining -= 1;
                    remaining == 0
                },
            )
            .unwrap();
            assert_eq!(outcome["state"], state);
            assert_eq!(responses.len(), 0);
        }
        let timeout = start_checked(
            "BITS",
            5,
            sample(SERVICE_STOPPED, 5),
            true,
            || Ok(()),
            || Ok(sample(SERVICE_START_PENDING, 0)),
            || false,
        )
        .unwrap();
        assert_eq!(timeout["state"], "unverified");
        assert_eq!(timeout["windows_state"], SERVICE_START_PENDING);
    }
}
