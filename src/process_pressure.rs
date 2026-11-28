//! Instantaneous working set of accessible processes; shared pages may appear in several rows.
use serde_json::{Value,json};
use std::mem::{size_of,zeroed};
use windows_sys::Win32::{
    Foundation::{CloseHandle,INVALID_HANDLE_VALUE,GetLastError,ERROR_NO_MORE_FILES},
    System::{Diagnostics::ToolHelp::*,ProcessStatus::{K32GetProcessMemoryInfo,PROCESS_MEMORY_COUNTERS},
    Threading::{OpenProcess,PROCESS_QUERY_LIMITED_INFORMATION,PROCESS_VM_READ}}
};

pub fn snapshot()->Result<Value,String>{
    // No write or termination access is requested. Handles never leave this function.
    unsafe {
        let table=CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS,0);
        if table==INVALID_HANDLE_VALUE{return Err("process_list_unavailable".into())}
        let mut entry:PROCESSENTRY32W=zeroed();
        entry.dwSize=size_of::<PROCESSENTRY32W>() as u32;
        let mut more=Process32FirstW(table,&mut entry);
        let mut rows=Vec::new();
        let mut skipped=0;
        while more!=0{
            let h=OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION|PROCESS_VM_READ,0,entry.th32ProcessID);
            let mut counter:PROCESS_MEMORY_COUNTERS=zeroed();
            counter.cb=size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
            if !h.is_null() && K32GetProcessMemoryInfo(h,&mut counter,counter.cb)!=0{
                let len=entry.szExeFile.iter().position(|c|*c==0).unwrap_or(entry.szExeFile.len());
                let name=String::from_utf16_lossy(&entry.szExeFile[..len]);
                rows.push((counter.WorkingSetSize,name));
            }else{skipped+=1;}
            if !h.is_null(){CloseHandle(h);}
            more=Process32NextW(table,&mut entry);
        }
        let end=GetLastError();
        CloseHandle(table);
        if end!=ERROR_NO_MORE_FILES{return Err("process_list_incomplete".into())}
        rows.sort_unstable_by(|a,b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        let readable=rows.len();
        let top:Vec<_>=rows.into_iter().take(5).map(|(bytes,name)|json!({"name":name,"working_set_bytes":bytes})).collect();
        Ok(json!({"top":top,"readable":readable,"unavailable":skipped}))
    }
}
#[cfg(test)]
mod tests{
    #[test] fn live_windows_processes_are_ranked(){
        let result=super::snapshot().unwrap();
        let rows=result["top"].as_array().unwrap();
        assert!(!rows.is_empty() && rows.len()<=5);
        assert!(rows.windows(2).all(|w|w[0]["working_set_bytes"].as_u64()>=w[1]["working_set_bytes"].as_u64()));
    }
}
