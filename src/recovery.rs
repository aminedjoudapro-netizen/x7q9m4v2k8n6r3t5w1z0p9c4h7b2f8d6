mod cleanup;
mod interventions;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use windows_sys::Win32::Storage::FileSystem::{
    FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT,
    FILE_SHARE_READ, FILE_SHARE_WRITE,
};

fn checked(file: File, directory: bool) -> io::Result<File> {
    let meta = file.metadata()?;
    if meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 || meta.is_dir() != directory {
        return Err(io::Error::other("Unexpected history path type"));
    }
    Ok(file)
}

fn directory(path: &Path) -> Result<File> {
    fs::create_dir_all(path).map_err(|e| e.to_string())?;
    OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)
        .and_then(|f| checked(f, true))
        .map_err(|e| e.to_string())
}

const LIMIT: u64 = 4 * 1024 * 1024;
const RETENTION: usize = 20;
const PRIMARY: &str = "history.json";
const BACKUP: &str = "previous.json";
type Result<T> = std::result::Result<T, String>;

pub struct Store {
    dir: PathBuf,
    _lock: File,
    _directories: [File; 2],
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn encode(rows: &[Value]) -> Result<Vec<u8>> {
    let payload = serde_json::to_string(rows).map_err(|e| e.to_string())?;
    let record = json!({"schema":1,"sha256":digest(payload.as_bytes()),"reports":rows});
    let bytes = serde_json::to_vec(&record).map_err(|e| e.to_string())?;
    if bytes.len() as u64 > LIMIT {
        return Err("History size limit reached".into());
    }
    Ok(bytes)
}

fn decode(bytes: &[u8]) -> Result<Vec<Value>> {
    if bytes.len() as u64 > LIMIT {
        return Err("History exceeds size limit".into());
    }
    let v: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid JSON")?;
    let rows = v["reports"].as_array().ok_or("Missing report list")?;
    if v["schema"] != 1 || rows.len() > RETENTION {
        return Err("Unsupported history".into());
    }
    for row in rows {
        if !row["timestamp"].is_string()
            || !row["hardware"].is_object()
            || !row["diagnostics"]["findings"].is_array()
            || !row["diagnostics"]["checks"].is_array()
        {
            return Err("Invalid report".into());
        }
    }
    let payload = serde_json::to_vec(rows).map_err(|e| e.to_string())?;
    if v["sha256"].as_str() != Some(&digest(&payload)) {
        return Err("History checksum mismatch".into());
    }
    Ok(rows.clone())
}

impl Store {
    pub fn open(path: &Path) -> Result<Self> {
        let parent = directory(path.parent().ok_or("Invalid data directory")?)?;
        let dir = directory(path)?;
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .open(path.join("history.lock"))
            .and_then(|f| checked(f, false))
            .map_err(|e| e.to_string())?;
        file.try_lock()
            .map_err(|_| "History busy or inaccessible. Retry the operation.")?;
        Ok(Self {
            dir: path.into(),
            _lock: file,
            _directories: [dir, parent],
        })
    }

    fn read(&self, name: &str) -> Result<Option<Vec<u8>>> {
        let file = match OpenOptions::new()
            .read(true)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .open(self.dir.join(name))
            .and_then(|f| checked(f, false))
        {
            Ok(file) => file,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e.to_string()),
        };
        let mut bytes = Vec::new();
        file.take(LIMIT + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        Ok(Some(bytes))
    }

    fn replace(&self, name: &str, bytes: &[u8]) -> Result<()> {
        // A stale partial write can survive a process crash. Only the lock owner cleans it.
        let temp = self.dir.join(format!("{name}.pending"));
        match fs::remove_file(&temp) {
            Ok(()) => (),
            Err(e) if e.kind() == io::ErrorKind::NotFound => (),
            Err(e) => return Err(e.to_string()),
        }
        let mut file = File::create_new(&temp).map_err(|e| e.to_string())?;
        file.write_all(bytes)
            .and_then(|_| file.sync_all())
            .map_err(|e| e.to_string())?;
        drop(file);
        fs::rename(&temp, self.dir.join(name)).map_err(|e| e.to_string())
    }

    pub fn history(&self) -> Result<Vec<Value>> {
        match self.read(PRIMARY)? {
            Some(bytes) => decode(&bytes),
            None if self.read(BACKUP)?.is_none() => Ok(vec![]),
            None => Err("History missing. Inspect recovery.".into()),
        }
    }

    pub fn append(&self, report: Value) -> Result<()> {
        let old = self.read(PRIMARY)?;
        let mut rows = match &old {
            Some(bytes) => decode(bytes)?,
            None if self.read(BACKUP)?.is_none() => Vec::new(),
            None => return Err("History missing. Restore the saved history first.".into()),
        };
        rows.insert(0, report);
        rows.truncate(RETENTION);
        let next = encode(&rows)?;
        decode(&next)?;
        if let Some(bytes) = old {
            self.replace(BACKUP, &bytes)?;
        }
        self.replace(PRIMARY, &next)
    }

    pub fn status(&self) -> Result<Value> {
        let current = self.read(PRIMARY)?;
        let backup = self.read(BACKUP)?;
        let valid_backup = backup.as_ref().is_some_and(|b| decode(b).is_ok());
        let state = match current {
            Some(ref bytes) if decode(bytes).is_ok() => "healthy",
            None => "missing",
            Some(_) if valid_backup => "corrupt",
            Some(_) => "unrecoverable",
        };
        Ok(json!({"state":state,"can_repair":valid_backup && state!="healthy"}))
    }

    pub fn repair(&self, confirmed: bool) -> Result<Value> {
        if !confirmed {
            return Err("Explicit confirmation required".into());
        }
        if self.status()?["can_repair"] != true {
            return Err("No restorable incident".into());
        }
        let backup = self.read(BACKUP)?.ok_or("Missing backup")?;
        decode(&backup)?;
        if self.read(PRIMARY)?.is_some() {
            // Preserve even oversized data without loading the entire file into memory.
            fs::rename(self.dir.join(PRIMARY), self.dir.join("last-damaged.json"))
                .map_err(|e| e.to_string())?;
        }
        self.replace(PRIMARY, &backup)?;
        let actual = self.read(PRIMARY)?.ok_or("Restore verification failed")?;
        if actual != backup {
            return Err("Restored bytes differ".into());
        }
        decode(&actual)?;
        self.status()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    pub(super) struct Fixture(pub(super) PathBuf);
    impl Fixture {
        pub(super) fn new() -> Self {
            let dir = std::env::temp_dir().join(format!(
                "sw-test-{}-{}",
                std::process::id(),
                std::thread::current().name().unwrap().replace(':', "_")
            ));
            fs::create_dir(&dir).unwrap();
            Self(dir)
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    pub(super) fn report(n: usize) -> Value {
        json!({"timestamp":format!("t{n}"),"hardware":{},"diagnostics":{"findings":[],"checks":[]}})
    }
    #[test]
    fn verified_rollback_under_corruption() {
        let fixture = Fixture::new();
        let s = Store::open(&fixture.0).unwrap();
        s.append(report(1)).unwrap();
        s.append(report(2)).unwrap();
        s.replace(PRIMARY, b"broken").unwrap();
        assert!(s.append(report(3)).is_err());
        assert!(s.repair(false).is_err());
        assert_eq!(s.status().unwrap()["state"], "corrupt");
        assert_eq!(s.repair(true).unwrap()["state"], "healthy");
        assert_eq!(s.history().unwrap(), vec![report(1)]);
        assert_eq!(s.read("last-damaged.json").unwrap().unwrap(), b"broken");
        assert!(s.repair(true).is_err());
    }
    #[test]
    fn bounded_history_and_exclusive_writes() {
        let f = Fixture::new();
        let s = Store::open(&f.0).unwrap();
        assert!(Store::open(&f.0).is_err());
        for i in 0..25 {
            s.append(report(i)).unwrap();
        }
        let h = s.history().unwrap();
        assert_eq!(h.len(), 20);
        assert_eq!(h[0], report(24));
        fs::remove_file(f.0.join(PRIMARY)).unwrap();
        assert!(s.append(report(26)).is_err());
        assert!(s.repair(true).is_ok());
        assert_eq!(s.history().unwrap()[0], report(23));
    }
    #[test]
    fn oversized_generations() {
        let f = Fixture::new();
        let s = Store::open(&f.0).unwrap();
        s.append(report(1)).unwrap();
        s.append(report(2)).unwrap();
        let oversize = vec![b'x'; LIMIT as usize + 4];
        s.replace(BACKUP, &oversize).unwrap();
        assert_eq!(s.status().unwrap()["state"], "healthy");
        s.append(report(3)).unwrap();
        s.replace(PRIMARY, &oversize).unwrap();
        assert_eq!(s.repair(true).unwrap()["state"], "healthy");
        assert_eq!(
            fs::metadata(f.0.join("last-damaged.json")).unwrap().len(),
            LIMIT + 4
        );
    }
    #[test]
    fn corrupt_backup_rejected() {
        let f = Fixture::new();
        let s = Store::open(&f.0).unwrap();
        s.replace(PRIMARY, b"broken").unwrap();
        s.replace(BACKUP, b"broken").unwrap();
        assert_eq!(s.status().unwrap()["state"], "unrecoverable");
        assert!(s.repair(true).is_err());
        let bytes = encode(&[report(1)]).unwrap();
        let mut v: Value = serde_json::from_slice(&bytes).unwrap();
        v["reports"][0]["timestamp"] = json!("edited");
        assert!(decode(&serde_json::to_vec(&v).unwrap()).is_err());
    }
}
#[cfg(test)]
mod numeric_history {
    use super::*;
    #[test]
    fn sampled_fractions_survive_json_checksum_verification() {
        for denominator in 13..340 {
            let row = json!({"timestamp":"2026-11-28T00:00:00Z","hardware":{"cpu_percent":100.0/denominator as f64},"diagnostics":{"checks":[],"findings":[]}});
            let bytes = encode(&[row.clone()]).unwrap();
            assert_eq!(decode(&bytes).unwrap(), vec![row]);
        }
    }
}
