//! A write-ahead log for confirmed local interventions, serialized by Store.
use super::*;
use time::{OffsetDateTime,format_description::well_known::Rfc3339};
const JOURNAL: &str = "interventions.json";
const KEEP: usize = 100;

impl Store {
    pub fn intervention_history(&self) -> Result<Value> {
        let Some(bytes) = self.read(JOURNAL)? else { return Ok(json!([])) };
        let rows: Vec<Value> = serde_json::from_slice(&bytes).map_err(|_|"intervention_log_invalid")?;
        if rows.len()>KEEP || rows.iter().any(|row| !row.is_object()) {
            return Err("intervention_log_invalid".into());
        }
        Ok(json!(rows))
    }

    pub fn intervene(&self, kind:&str, action:impl FnOnce()->Result<Value>) -> Result<Value> {
        if !matches!(kind,"dns_cache"|"maintenance_service"|"staging_cleanup"|"history_recovery") {
            return Err("intervention_kind_invalid".into());
        }
        let now=OffsetDateTime::now_utc().format(&Rfc3339).map_err(|e|e.to_string())?;
        let mut rows=self.intervention_history()?.as_array().cloned().ok_or("intervention_log_invalid")?;
        // A started record after restart means completion was not durably observed.
        for row in &mut rows {
            if row["state"]=="started" {row["state"]=json!("interrupted");}
        }
        rows.insert(0,json!({"kind":kind,"started":now,"state":"started"}));
        rows.truncate(KEEP);
        self.replace(JOURNAL,&serde_json::to_vec(&rows).map_err(|e|e.to_string())?)?;
        let result=action();
        rows[0]["finished"]=json!(OffsetDateTime::now_utc().format(&Rfc3339).map_err(|e|e.to_string())?);
        match &result {
            Ok(value)=>{
                rows[0]["state"]=json!("completed");
                rows[0]["outcome"]=value.clone();
            }
            Err(_)=>{rows[0]["state"]=json!("failed");}
        }
        self.replace(JOURNAL,&serde_json::to_vec(&rows).map_err(|e|e.to_string())?)
            .map_err(|_|"intervention_result_not_logged".to_owned())?;
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::tests::Fixture;
    #[test]
    fn records_before_effect_and_keeps_failure_without_secrets(){
        let fixture=Fixture::new();let store=Store::open(&fixture.0).unwrap();
        let result=store.intervene("dns_cache",||{
            assert_eq!(store.intervention_history().unwrap()[0]["state"],"started");
            Err("sensitive failure details".into())
        });
        assert!(result.is_err());
        let rows=store.intervention_history().unwrap();
        assert_eq!(rows[0]["state"],"failed");
        assert!(!rows.to_string().contains("sensitive"));
    }
    #[test]
    fn bounded_retention_and_unknown_action(){
        let fixture=Fixture::new();let store=Store::open(&fixture.0).unwrap();
        assert!(store.intervene("arbitrary",||panic!("must not run")).is_err());
        let rows=vec![json!({"kind":"dns_cache","state":"completed"});KEEP];
        store.replace(JOURNAL,&serde_json::to_vec(&rows).unwrap()).unwrap();
        store.intervene("dns_cache",||Ok(json!({"state":"already_clear"}))).unwrap();
        assert_eq!(store.intervention_history().unwrap().as_array().unwrap().len(),KEEP);
    }
    #[test]
    fn damaged_journal_prevents_any_effect(){
        let f=Fixture::new();let store=Store::open(&f.0).unwrap();
        store.replace(JOURNAL,b"broken").unwrap();
        assert!(store.intervene("dns_cache",||panic!("must not run")).is_err());
    }
    #[test]
    fn restart_marks_unfinished_operation_and_retains_success(){
        let f=Fixture::new();let store=Store::open(&f.0).unwrap();
        store.replace(JOURNAL,br#"[{"kind":"dns_cache","state":"started"}]"#).unwrap();
        store.intervene("dns_cache",||Ok(json!({"state":"verified"}))).unwrap();
        drop(store);
        let reopened=Store::open(&f.0).unwrap();
        let rows=reopened.intervention_history().unwrap();
        assert_eq!(rows[0]["outcome"]["state"],"verified");
        assert_eq!(rows[1]["state"],"interrupted");
    }
}
