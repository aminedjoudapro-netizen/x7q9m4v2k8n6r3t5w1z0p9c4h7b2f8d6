//! Remove only abandoned staging copies identical to a valid committed report file.
use super::*;
use windows_sys::Win32::Storage::FileSystem::{DELETE, FILE_DISPOSITION_INFO, FileDispositionInfo, SetFileInformationByHandle};
impl Store {
    fn staged_copy(&self, name:&str, remove:bool, expected:&str)->Result<Option<Value>> {
        let Some(original)=self.read(name)? else {return Ok(None)};
        if decode(&original).is_err() {return Ok(None)}
        let path=self.dir.join(format!("{name}.pending"));
        let opened=OpenOptions::new().access_mode(0x8000_0000 | if remove {DELETE} else {0})
            .share_mode(FILE_SHARE_READ).custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .open(&path).and_then(|f|checked(f,false));
        let mut file=match opened {Ok(f)=>f,Err(e) if e.kind()==io::ErrorKind::NotFound=>return Ok(None),Err(e)=>return Err(e.to_string())};
        let mut bytes=Vec::new();
        (&mut file).take(LIMIT+1).read_to_end(&mut bytes).map_err(|e|e.to_string())?;
        if bytes!=original {return Ok(None)}
        let hash=digest(&bytes);
        if remove {
            if hash!=expected {return Err("cleanup_plan_changed".into())}
            use std::os::windows::io::AsRawHandle;
            let disposition=FILE_DISPOSITION_INFO{DeleteFile:true};
            if unsafe{SetFileInformationByHandle(file.as_raw_handle(), FileDispositionInfo,
                (&disposition as *const FILE_DISPOSITION_INFO).cast(),size_of::<FILE_DISPOSITION_INFO>() as u32)}==0 {
                return Err(io::Error::last_os_error().to_string())
            }
            drop(file);
            if fs::symlink_metadata(&path).is_ok() || self.read(name)?.as_deref()!=Some(original.as_slice()) {
                return Err("cleanup_verification_failed".into());
            }
        }
        Ok(Some(json!({"file":name,"bytes":bytes.len(),"hash":hash})))
    }

    pub fn cleanup(&self,name:Option<&str>,expected:&str,confirmed:bool)->Result<Value>{
        if let Some(id)=name {
            if !confirmed || ![PRIMARY,BACKUP].contains(&id){return Err("cleanup_confirmation_required".into())}
            return self.staged_copy(id,true,expected)?.ok_or_else(||"cleanup_plan_changed".into());
        }
        let mut items=vec![];
        for id in [PRIMARY,BACKUP]{if let Some(item)=self.staged_copy(id,false,"")?{items.push(item)}}
        Ok(json!({"items":items}))
    }
}

#[cfg(test)]
mod cleanup_tests {
    use super::super::tests::{Fixture,report};
    use super::*;
    #[test] fn requires_verified_duplicate_and_fresh_consent(){
        let f=Fixture::new();let s=Store::open(&f.0).unwrap();
        s.append(report(1)).unwrap();
        let valid=s.read(PRIMARY).unwrap().unwrap();
        let staged=f.0.join("history.json.pending");
        fs::write(&staged,b"unique evidence").unwrap();
        assert_eq!(s.cleanup(None,"",false).unwrap()["items"],json!([]));
        fs::write(&staged,&valid).unwrap();
        let plan=s.cleanup(None,"",false).unwrap();
        let hash=plan["items"][0]["hash"].as_str().unwrap();
        assert!(s.cleanup(Some(PRIMARY),hash,false).is_err());
        assert!(s.cleanup(Some(PRIMARY),"expired",true).is_err());
        assert!(s.cleanup(Some("../elsewhere"),hash,true).is_err());
        s.cleanup(Some(PRIMARY),hash,true).unwrap();
        assert!(!staged.exists());assert_eq!(s.history().unwrap(),vec![report(1)]);
    }
}

