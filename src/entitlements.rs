use std::sync::LazyLock;
use std::collections::BTreeMap;
use serde_json::Value;

static EDITIONS: LazyLock<BTreeMap<String,Vec<String>>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../commercial/editions.json")).expect("validated edition configuration")
});
pub fn edition(plan: &Value) -> &'static str {
    match plan.as_str() {
        Some("Plus" | "Standard" | "Advanced") => "Plus",
        Some("Professional" | "Business Standard" | "Business Premium" | "Enterprise") => "Professional",
        _ => "Free"
    }
}
pub fn features(plan:&Value)->&'static [String] { &EDITIONS[edition(plan)] }
pub fn require(dir:&std::path::Path,feature:&str)->Result<(),String>{
    let state=crate::licensing::status(dir)?;
    if features(&state["plan"]).iter().any(|f|f==feature) { Ok(()) } else {Err("edition_required".into())}
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn direct_request_without_valid_licence_is_rejected(){
        let d=std::env::temp_dir().join(format!("sw-licence-gate-{}",std::process::id()));
        std::fs::create_dir(&d).unwrap();
        for command in ["performance_sample","dns_repair","optimization_snapshot"] { assert_eq!(require(&d,command),Err("edition_required".to_owned())); }
        std::fs::remove_dir_all(&d).unwrap();
    }
    #[test] fn unknown_fails_closed_and_existing_plans_keep_access(){
        for plan in ["Free","unrecognized","expired"] {assert!(features(&Value::from(plan)).is_empty());}
        assert_eq!(edition(&Value::from("Advanced")),"Plus");
        assert!(features(&Value::from("Plus")).iter().any(|s|s=="performance_sample"));
        assert!(!features(&Value::from("Plus")).iter().any(|s|s=="advanced_correlation"));
        for plan in ["Plus", "Standard", "Advanced", "Professional", "Business Standard", "Business Premium", "Enterprise"] {
            assert!(features(&Value::from(plan)).iter().any(|feature| feature == "optimization_snapshot"), "{plan}");
        }
        assert_eq!(edition(&Value::from("Enterprise")),"Professional");
    }
}
