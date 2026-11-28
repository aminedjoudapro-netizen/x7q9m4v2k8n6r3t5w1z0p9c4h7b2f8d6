//! User-confirmed start of an automatic Windows maintenance service after a recorded failure.
use serde_json::{json, Value};
use std::{mem::{size_of, size_of_val}, ptr, time::{Instant,Duration},thread};
use windows_sys::Win32::{Foundation::{GetLastError,ERROR_SERVICE_NEVER_STARTED},System::Services::*};
const ALLOWED: [&str;2] = ["BITS","wuauserv"];
struct Handle(SC_HANDLE);
impl Drop for Handle { fn drop(&mut self){unsafe {CloseServiceHandle(self.0);}} }
fn handle(raw: SC_HANDLE)->Result<Handle,u32>{if raw.is_null(){Err(unsafe{GetLastError()})}else{Ok(Handle(raw))}}
fn open(id:&str,access:u32)->Result<Handle,u32>{
    let mgr=handle(unsafe{OpenSCManagerW(ptr::null(),ptr::null(),SC_MANAGER_CONNECT)})?;
    let name:Vec<u16>=id.encode_utf16().chain(Some(0)).collect();
    handle(unsafe{OpenServiceW(mgr.0,name.as_ptr(),access)})
}
fn status(service:&Handle)->Result<SERVICE_STATUS,u32>{
    let mut s=SERVICE_STATUS::default();
    if unsafe{QueryServiceStatus(service.0,&mut s)}==0{Err(unsafe{GetLastError()})}else{Ok(s)}
}
fn automatic(service:&Handle)->Result<bool,u32>{
    // QueryServiceConfigW documents an 8 KiB maximum. Word storage preserves pointer alignment.
    let mut buf=[0usize;8192/size_of::<usize>()];
    let mut needed=0;
    let config=buf.as_mut_ptr().cast::<QUERY_SERVICE_CONFIGW>();
    if unsafe{QueryServiceConfigW(service.0,config,size_of_val(&buf) as u32,&mut needed)}==0{return Err(unsafe{GetLastError()})}
    Ok(unsafe{(*config).dwStartType}==SERVICE_AUTO_START)
}
fn eligible(state:u32,exit:u32,is_auto:bool)->bool{
    state==SERVICE_STOPPED && exit!=0 && exit!=ERROR_SERVICE_NEVER_STARTED && is_auto
}
fn candidate(id:&str)->Result<Option<u32>,u32>{
    let h=open(id,SERVICE_QUERY_STATUS|SERVICE_QUERY_CONFIG)?;
    let s=status(&h)?;
    Ok(eligible(s.dwCurrentState,s.dwWin32ExitCode,automatic(&h)?).then_some(s.dwWin32ExitCode))
}
pub fn plan()->Value {
    let mut items=vec![];let mut unavailable=vec![];
    for id in ALLOWED {match candidate(id){
        Ok(Some(exit))=>items.push(json!({"service":id,"exit":exit})),
        Err(code)=>unavailable.push(json!({"service":id,"code":code})),_=>()
    }}
    json!({"items":items,"unavailable":unavailable})
}
fn start_one(id:&str,expected:u32)->Result<Value,u32>{
    let h=open(id,SERVICE_QUERY_STATUS|SERVICE_QUERY_CONFIG|SERVICE_START)?;
    let s=status(&h)?;
    if s.dwWin32ExitCode!=expected || !eligible(s.dwCurrentState,s.dwWin32ExitCode,automatic(&h)?){
        return Ok(json!({"service":id,"state":"changed"}));
    }
    if unsafe{StartServiceW(h.0,0,ptr::null())}==0{return Err(unsafe{GetLastError()})}
    let end=Instant::now()+Duration::from_secs(12);
    loop{
        let observed=status(&h)?;
        if observed.dwCurrentState==SERVICE_RUNNING {return Ok(json!({"service":id,"state":"verified"}))}
        if observed.dwCurrentState!=SERVICE_START_PENDING || Instant::now()>=end {
            return Ok(json!({"service":id,"state":"unverified","windows_state":observed.dwCurrentState,"code":observed.dwWin32ExitCode}))
        }
        thread::sleep(Duration::from_millis(250));
    }
}
pub fn execute(id:&str,exit:u32,confirmed:bool)->Result<Value,String>{
    if !confirmed || !ALLOWED.contains(&id) || !eligible(SERVICE_STOPPED,exit,true){return Err("invalid_service_plan".into())}
    Ok(start_one(id,exit).unwrap_or_else(|code|json!({"service":id,"state":"failed","code":code})))
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test] fn normal_stops_and_manual_services_do_not_qualify(){
    assert!(!eligible(SERVICE_STOPPED,0,true));
    assert!(!eligible(SERVICE_STOPPED,ERROR_SERVICE_NEVER_STARTED,true));
    assert!(!eligible(SERVICE_RUNNING,5,true));
    assert!(!eligible(SERVICE_STOPPED,5,false));
    assert!(eligible(SERVICE_STOPPED,5,true));
 }
 #[test] fn arbitrary_service_and_missing_consent_are_rejected_before_open(){
    assert!(execute("EventLog",1,true).is_err());assert!(execute("BITS",1,false).is_err());
 }
}

