//! Effective local capabilities. WebView input never selects a subscription plan.
use std::{collections::BTreeMap, path::Path, sync::LazyLock};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum Edition {
    Free,
    Standard,
    Advanced,
    Professional,
    #[serde(rename = "Business Standard")]
    BusinessStandard,
    #[serde(rename = "Business Premium")]
    BusinessPremium,
    Enterprise,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Feature {
    #[serde(rename = "diagnostics.basic")]
    DiagnosticsBasic,
    #[serde(rename = "diagnostics.deep")]
    DiagnosticsDeep,
    #[serde(rename = "repairs.guided")]
    RepairsGuided,
    #[serde(rename = "repairs.dns")]
    RepairsDns,
    #[serde(rename = "repairs.services")]
    RepairsServices,
    #[serde(rename = "optimization.snapshot")]
    OptimizationSnapshot,
    #[serde(rename = "optimization.cleanup")]
    OptimizationCleanup,
    #[serde(rename = "monitoring.session")]
    MonitoringSession,
    #[serde(rename = "gaming.session")]
    GamingSession,
    #[serde(rename = "monitoring.background")]
    MonitoringBackground,
    #[serde(rename = "diagnostics.advanced")]
    DiagnosticsAdvanced,
}

static EDITIONS: LazyLock<BTreeMap<Edition, Vec<Feature>>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../commercial/editions.json"))
        .expect("typed edition catalog")
});

fn plan_type(plan: &Value) -> Edition {
    if plan == "Plus" {
        Edition::Standard
    } else {
        serde_json::from_value(plan.clone()).unwrap_or(Edition::Free)
    }
}

pub fn edition(plan: &Value) -> Edition {
    plan_type(plan)
}

pub fn plan_features() -> Value {
    json!(&*EDITIONS)
}

pub fn features(plan: &Value) -> &'static [Feature] {
    &EDITIONS[&plan_type(plan)]
}

impl From<Edition> for Value {
    fn from(edition: Edition) -> Self {
        json!(edition)
    }
}

pub fn effective_features(state: &Value) -> Vec<Feature> {
    let mut rights = features(&state["plan"]).to_vec();
    if state["trial"]["status"] == "active" {
        if let Ok(feature @ (Feature::MonitoringSession | Feature::OptimizationSnapshot)) =
            serde_json::from_value(state["trial"]["feature"].clone())
        {
            if !rights.contains(&feature) {
                rights.push(feature);
            }
        }
    }
    rights
}

pub fn require(dir: &Path, id: &str) -> Result<(), String> {
    let feature: Feature = match id {
        "performance_sample" => Feature::MonitoringSession,
        "dns_repair" => Feature::RepairsDns,
        "optimization_snapshot" => Feature::OptimizationSnapshot,
        "advanced_correlation" => Feature::DiagnosticsAdvanced,
        _ => serde_json::from_value(Value::from(id)).map_err(|_| "edition_required")?,
    };
    let state = crate::licensing::status(dir)?;
    if effective_features(&state).contains(&feature) {
        Ok(())
    } else {
        Err("edition_required".into())
    }
}

pub fn trial(dir: &Path, request: &Value) -> Result<Value, String> {
    match request["action"].as_str() {
        Some("state") => Ok(crate::licensing::status(dir)?["trial"].clone()),
        Some("start") => crate::licensing::start_trial(
            dir,
            request["feature"].as_str().ok_or("trial_invalid_feature")?,
        ),
        _ => Err("trial_invalid_request".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_plan_uses_a_distinct_typed_entry_and_preserves_existing_rights() {
        let plans = [
            "Free",
            "Standard",
            "Advanced",
            "Professional",
            "Business Standard",
            "Business Premium",
            "Enterprise",
        ];
        assert_eq!(EDITIONS.len(), plans.len());
        let mut previous = Vec::new();
        for name in plans {
            let key = Value::from(name);
            assert_eq!(json!(edition(&key)), key);
            let current = features(&key);
            assert!(previous.iter().all(|f| current.contains(f)));
            assert_eq!(current.contains(&Feature::RepairsDns), name != "Free");
            assert_eq!(
                current.contains(&Feature::MonitoringBackground),
                !["Free", "Standard"].contains(&name)
            );
            assert_eq!(
                current.contains(&Feature::DiagnosticsAdvanced),
                !["Free", "Standard", "Advanced"].contains(&name)
            );
            previous = current.to_vec();
        }
        assert_eq!(features(&json!("Plus")), features(&json!("Standard")));
        assert_eq!(edition(&json!("unknown")), Edition::Free);
        assert!(features(&json!(null)).contains(&Feature::DiagnosticsBasic));
        assert_eq!(plan_features().as_object().unwrap().len(), 7);
    }

    #[test]
    fn only_individually_qualified_trial_rights_are_projected() {
        for feature in [
            "repairs.dns",
            "gaming.session",
            "monitoring.background",
            "diagnostics.advanced",
            "unknown",
        ] {
            assert_eq!(
                effective_features(
                    &json!({"plan":"Free","trial":{"status":"active","feature":feature}})
                ),
                features(&json!("Free"))
            );
        }
        for status in ["expired", "eligible", "unavailable", "included", "used"] {
            assert!(
                !effective_features(
                    &json!({"plan":"Free","trial":{"status":status,"feature":"monitoring.session"}})
                )
                .contains(&Feature::MonitoringSession)
            );
        }
    }
}
