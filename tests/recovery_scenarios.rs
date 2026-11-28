#![cfg(windows)]

use serde_json::{Value, json};
use std::{
    env, fs,
    io::ErrorKind,
    os::windows::fs::OpenOptionsExt,
    path::PathBuf,
    process,
    sync::atomic::{AtomicU64, Ordering},
};
use systemworks::recovery::Store;

const HISTORY: &str = "history.json";
const BACKUP: &str = "previous.json";
const HISTORY_PENDING: &str = "history.json.pending";
const BACKUP_PENDING: &str = "previous.json.pending";
const REJECTED_HISTORY: &str = "last-damaged.json";

struct Fixture {
    root: PathBuf,
    reports: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let base = env::temp_dir();
        let root = loop {
            let serial = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = base.join(format!("systemworks-recovery-{}-{serial}", process::id()));
            match fs::create_dir(&path) {
                Ok(()) => break path,
                Err(error) if error.kind() == ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("Could not create the recovery test fixture: {error}"),
            }
        };
        let reports = root.join("reports");
        Self { root, reports }
    }

    fn open(&self) -> Store {
        Store::open(&self.reports).expect("open isolated history store")
    }

    fn file(&self, name: &str) -> PathBuf {
        self.reports.join(name)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        for name in [
            HISTORY,
            BACKUP,
            HISTORY_PENDING,
            BACKUP_PENDING,
            REJECTED_HISTORY,
            "history.lock",
        ] {
            let _ = fs::remove_file(self.file(name));
        }
        let _ = fs::remove_dir(&self.reports);
        let _ = fs::remove_dir(&self.root);
    }
}

fn report(sequence: u8) -> Value {
    json!({
        "timestamp": format!("2026-11-28T12:00:{sequence:02}Z"),
        "hardware": {},
        "diagnostics": {"findings": [], "checks": []}
    })
}

#[test]
fn stale_pending_generations_never_replace_committed_history() {
    let fixture = Fixture::new();
    let store = fixture.open();
    store.append(report(1)).unwrap();
    store.append(report(2)).unwrap();
    drop(store);

    let committed = fs::read(fixture.file(HISTORY)).unwrap();
    let previous = fs::read(fixture.file(BACKUP)).unwrap();
    // Simulate a process exit before the renames. A valid but stale pending
    // primary must be ignored just as an incomplete pending backup is.
    fs::write(fixture.file(HISTORY_PENDING), &previous).unwrap();
    fs::write(fixture.file(BACKUP_PENDING), b"{\"schema\":").unwrap();

    let store = fixture.open();
    assert_eq!(
        store.status().unwrap(),
        json!({"state": "healthy", "can_repair": false})
    );
    assert_eq!(store.history().unwrap(), vec![report(2), report(1)]);
    assert_eq!(fs::read(fixture.file(HISTORY)).unwrap(), committed);
    assert_eq!(fs::read(fixture.file(BACKUP)).unwrap(), previous);

    store.append(report(3)).unwrap();
    assert_eq!(
        store.history().unwrap(),
        vec![report(3), report(2), report(1)]
    );
    assert_eq!(fs::read(fixture.file(BACKUP)).unwrap(), committed);
    assert!(!fixture.file(HISTORY_PENDING).exists());
    assert!(!fixture.file(BACKUP_PENDING).exists());
}

#[test]
fn restore_refuses_a_backup_with_an_invalid_checksum() {
    let fixture = Fixture::new();
    let store = fixture.open();
    store.append(report(1)).unwrap();
    store.append(report(2)).unwrap();
    drop(store);

    let mut backup: Value = serde_json::from_slice(&fs::read(fixture.file(BACKUP)).unwrap()).unwrap();
    backup["reports"][0]["timestamp"] = json!("2026-11-28T12:00:33Z");
    let invalid_backup = serde_json::to_vec(&backup).unwrap();
    let damaged_history = b"incomplete primary bytes";
    fs::write(fixture.file(BACKUP), &invalid_backup).unwrap();
    fs::write(fixture.file(HISTORY), damaged_history).unwrap();

    let store = fixture.open();
    assert_eq!(
        store.status().unwrap(),
        json!({"state": "unrecoverable", "can_repair": false})
    );
    assert!(store.history().is_err());
    assert!(store.repair(true).is_err());
    assert_eq!(fs::read(fixture.file(HISTORY)).unwrap(), damaged_history);
    assert_eq!(fs::read(fixture.file(BACKUP)).unwrap(), invalid_backup);
    assert!(!fixture.file(REJECTED_HISTORY).exists());
}

#[test]
fn primary_access_failure_preserves_both_generations_and_allows_retry() {
    let fixture = Fixture::new();
    let store = fixture.open();
    store.append(report(1)).unwrap();
    store.append(report(2)).unwrap();

    let committed = fs::read(fixture.file(HISTORY)).unwrap();
    let previous = fs::read(fixture.file(BACKUP)).unwrap();
    // A Windows exclusive file handle produces an access failure without
    // modifying permissions or depending on whether the test runs as admin.
    let denied = fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(fixture.file(HISTORY))
        .unwrap();
    assert!(store.history().is_err());
    assert!(store.status().is_err());
    assert!(store.append(report(3)).is_err());
    assert!(store.repair(true).is_err());
    drop(denied);

    assert_eq!(fs::read(fixture.file(HISTORY)).unwrap(), committed);
    assert_eq!(fs::read(fixture.file(BACKUP)).unwrap(), previous);
    store.append(report(3)).unwrap();
    assert_eq!(
        store.history().unwrap(),
        vec![report(3), report(2), report(1)]
    );
    assert_eq!(fs::read(fixture.file(BACKUP)).unwrap(), committed);
}

#[test]
fn declining_confirmation_leaves_a_restorable_incident_untouched() {
    let fixture = Fixture::new();
    let store = fixture.open();
    store.append(report(1)).unwrap();
    store.append(report(2)).unwrap();
    drop(store);

    let backup = fs::read(fixture.file(BACKUP)).unwrap();
    let damaged_history = b"truncated history";
    fs::write(fixture.file(HISTORY), damaged_history).unwrap();

    let store = fixture.open();
    let restorable = json!({"state": "corrupt", "can_repair": true});
    assert_eq!(store.status().unwrap(), restorable);
    assert!(store.repair(false).is_err());
    assert_eq!(store.status().unwrap(), restorable);
    assert_eq!(fs::read(fixture.file(HISTORY)).unwrap(), damaged_history);
    assert_eq!(fs::read(fixture.file(BACKUP)).unwrap(), backup);
    assert!(!fixture.file(REJECTED_HISTORY).exists());
    assert!(!fixture.file(HISTORY_PENDING).exists());

    assert_eq!(
        store.repair(true).unwrap(),
        json!({"state": "healthy", "can_repair": false})
    );
    assert_eq!(store.history().unwrap(), vec![report(1)]);
    assert_eq!(fs::read(fixture.file(HISTORY)).unwrap(), backup);
    assert_eq!(fs::read(fixture.file(REJECTED_HISTORY)).unwrap(), damaged_history);
}
