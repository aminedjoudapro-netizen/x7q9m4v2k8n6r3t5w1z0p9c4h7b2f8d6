//! Remove only abandoned staging copies identical to a valid committed report file.
use super::*;
use std::os::windows::io::AsRawHandle;
use windows_sys::Win32::{
    Foundation::GENERIC_READ,
    Storage::FileSystem::{
        BY_HANDLE_FILE_INFORMATION, DELETE, FILE_DISPOSITION_INFO, FileDispositionInfo,
        GetFileInformationByHandle, SetFileInformationByHandle,
    },
};

fn open_for_cleanup(path: &Path, access: u32) -> Result<Option<File>> {
    let opened = OpenOptions::new()
        .access_mode(access)
        .share_mode(FILE_SHARE_READ)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)
        .and_then(|file| checked(file, false));
    match opened {
        Ok(file) => Ok(Some(file)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.to_string()),
    }
}

fn contents(file: &File) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    file.take(LIMIT + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| error.to_string())?;
    Ok(bytes)
}

impl Store {
    fn staged_copy(&self, name: &str, expected: Option<&str>) -> Result<Option<Value>> {
        // Keep the committed generation readable and deny writers and renames through verification.
        let Some(original) = open_for_cleanup(&self.dir.join(name), GENERIC_READ)? else {
            return Ok(None);
        };
        let bytes = contents(&original)?;
        if decode(&bytes).is_err() {
            return Ok(None);
        }
        let path = self.dir.join(format!("{name}.pending"));
        let access = if expected.is_some() {
            GENERIC_READ | DELETE
        } else {
            GENERIC_READ
        };
        let Some(staged) = open_for_cleanup(&path, access)? else {
            return Ok(None);
        };
        let mut info = BY_HANDLE_FILE_INFORMATION::default();
        // SAFETY: info is writable and staged holds the exact file inspected below.
        if unsafe { GetFileInformationByHandle(staged.as_raw_handle(), &mut info) } == 0 {
            return Err(io::Error::last_os_error().to_string());
        }
        if info.nNumberOfLinks != 1 || contents(&staged)? != bytes {
            return Ok(None);
        }
        let hash = digest(&bytes);
        if let Some(expected) = expected {
            if hash != expected {
                return Err("cleanup_plan_changed".into());
            }
            let disposition = FILE_DISPOSITION_INFO { DeleteFile: true };
            // SAFETY: staged owns the validated handle; disposition lives through the call.
            let removed = unsafe {
                SetFileInformationByHandle(
                    staged.as_raw_handle(),
                    FileDispositionInfo,
                    (&disposition as *const FILE_DISPOSITION_INFO).cast(),
                    size_of::<FILE_DISPOSITION_INFO>() as u32,
                )
            };
            if removed == 0 {
                return Err(io::Error::last_os_error().to_string());
            }
            drop(staged);
            match fs::symlink_metadata(&path) {
                Err(error) if error.kind() == io::ErrorKind::NotFound => (),
                _ => return Err("cleanup_verification_failed".into()),
            }
        }
        Ok(Some(
            json!({"file": name, "bytes": bytes.len(), "hash": hash}),
        ))
    }

    pub fn cleanup(&self, name: Option<&str>, expected: &str, confirmed: bool) -> Result<Value> {
        if let Some(name) = name {
            if !confirmed || ![PRIMARY, BACKUP].contains(&name) {
                return Err("cleanup_confirmation_required".into());
            }
            return self
                .staged_copy(name, Some(expected))?
                .ok_or_else(|| "cleanup_plan_changed".into());
        }
        let mut items = Vec::new();
        for name in [PRIMARY, BACKUP] {
            if let Some(item) = self.staged_copy(name, None)? {
                items.push(item);
            }
        }
        Ok(json!({"items": items}))
    }
}

#[cfg(test)]
mod cleanup_tests {
    use super::super::tests::{Fixture, report};
    use super::*;
    #[test]
    fn requires_verified_duplicate_and_fresh_consent() {
        let f = Fixture::new();
        let s = Store::open(&f.0).unwrap();
        s.append(report(1)).unwrap();
        let valid = s.read(PRIMARY).unwrap().unwrap();
        let staged = f.0.join("history.json.pending");
        fs::write(&staged, b"unique evidence").unwrap();
        assert_eq!(s.cleanup(None, "", false).unwrap()["items"], json!([]));
        fs::write(&staged, &valid).unwrap();
        let plan = s.cleanup(None, "", false).unwrap();
        let hash = plan["items"][0]["hash"].as_str().unwrap();
        assert!(s.cleanup(Some(PRIMARY), hash, false).is_err());
        assert!(s.cleanup(Some(PRIMARY), "expired", true).is_err());
        assert!(s.cleanup(Some("../elsewhere"), hash, true).is_err());
        s.cleanup(Some(PRIMARY), hash, true).unwrap();
        assert!(!staged.exists());
        assert_eq!(s.history().unwrap(), vec![report(1)]);
    }

    #[test]
    fn a_link_to_a_committed_file_is_not_a_cleanup_candidate() {
        let fixture = Fixture::new();
        let store = Store::open(&fixture.0).unwrap();
        store.append(report(1)).unwrap();
        let staged = fixture.0.join("history.json.pending");
        fs::hard_link(fixture.0.join(PRIMARY), &staged).unwrap();
        assert_eq!(store.cleanup(None, "", false).unwrap()["items"], json!([]));
        assert!(store.cleanup(Some(PRIMARY), "", true).is_err());
        assert!(staged.exists());
        assert_eq!(store.history().unwrap(), vec![report(1)]);
    }

    #[test]
    fn outstanding_writer_prevents_deleting_the_duplicate() {
        let fixture = Fixture::new();
        let store = Store::open(&fixture.0).unwrap();
        store.append(report(1)).unwrap();
        let original = fixture.0.join(PRIMARY);
        let staged = fixture.0.join("history.json.pending");
        fs::copy(&original, &staged).unwrap();
        let plan = store.cleanup(None, "", false).unwrap();
        let hash = plan["items"][0]["hash"].as_str().unwrap();
        let writer = OpenOptions::new().write(true).open(original).unwrap();
        assert!(store.cleanup(Some(PRIMARY), hash, true).is_err());
        assert!(staged.exists());
        drop(writer);
        store.cleanup(Some(PRIMARY), hash, true).unwrap();
        assert_eq!(store.history().unwrap(), vec![report(1)]);
    }
}
