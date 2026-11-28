//! Evidence from the single Windows-volume sample collected by the hardware engine.
use serde_json::{Value, json};

// Inclusive product thresholds. Requiring both conditions avoids warning merely because
// a large drive has a small percentage free or a small quota has few absolute bytes.
const GIB: u64 = 1 << 30;
const LOW_FREE_GIB: u64 = 10;
const LOW_FREE_PERCENT: u64 = 10;

/// Returns a warning only for a valid low-space observation. Missing or inconsistent
/// measurements cannot support a finding. Values describe this account's accessible
/// space on the Windows volume, including the effects of any per-user quota.
pub fn assess(hardware: &Value) -> Option<Value> {
    let free = hardware.get("disk_free_bytes")?.as_u64()?;
    let total = hardware.get("disk_total_bytes")?.as_u64()?;
    if total == 0 || free > total || free > LOW_FREE_GIB * GIB {
        return None;
    }
    // Integer arithmetic keeps the decision exact at the percentage boundary for all u64 inputs.
    if u128::from(free) * 100 > u128::from(total) * u128::from(LOW_FREE_PERCENT) {
        return None;
    }

    let remaining_percent = 100.0 * free as f64 / total as f64;
    let percent_en = format!("{remaining_percent:.1}");
    let percent_fr = percent_en.replace('.', ",");
    let evidence = format!(
        "This account has {free} of {total} bytes available on the Windows volume (about {percent_en}%). SystemWorks flags {LOW_FREE_GIB} GiB or less when it also represents {LOW_FREE_PERCENT}% or less of accessible capacity."
    );
    let evidence_fr = format!(
        "Ce compte dispose de {free} octets libres sur une capacité accessible de {total} octets sur le volume Windows (environ {percent_fr} %). SystemWorks signale un espace de {LOW_FREE_GIB} Gio ou moins lorsqu’il représente aussi {LOW_FREE_PERCENT} % ou moins de la capacité accessible."
    );

    Some(json!({
        "id": "storage.system_free_space",
        "title": "Low available space on the Windows volume",
        "evidence": evidence,
        "severity": "warning",
        "confidence": "high",
        "scope": "observed_symptom",
        "cause": "undetermined",
        "impact": "Saving files or installing updates may require more free space.",
        "recommendation": "Open Storage in Windows Settings and review the largest categories. Move files you want to keep to another volume, then scan again.",
        "fr": {
            "title": "Peu d’espace disponible sur le volume Windows",
            "evidence": evidence_fr,
            "impact": "L’enregistrement de fichiers ou l’installation de mises à jour peuvent nécessiter davantage d’espace libre.",
            "recommendation": "Ouvrez Stockage dans les paramètres Windows et examinez les catégories les plus volumineuses. Déplacez les fichiers à conserver vers un autre volume, puis relancez l’analyse."
        }
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hardware(free: u64, total: u64) -> Value {
        json!({ "disk_free_bytes": free, "disk_total_bytes": total })
    }

    #[test]
    fn threshold_boundaries_are_inclusive_and_use_exact_bytes() {
        let free = LOW_FREE_GIB * GIB;
        assert!(assess(&hardware(free, free * 10)).is_some());
        assert!(assess(&hardware(free, free * 10 - 1)).is_none());
        assert!(assess(&hardware(free + 1, free * 20)).is_none());
    }

    #[test]
    fn either_threshold_alone_is_insufficient() {
        assert!(assess(&hardware(2 * GIB, 4 * GIB)).is_none());
        assert!(assess(&hardware(20 * GIB, 8192 * GIB)).is_none());
    }

    #[test]
    fn no_free_space_is_distinct_from_missing_or_invalid_measurements() {
        assert!(assess(&hardware(0, GIB)).is_some());
        for sample in [
            Value::Null,
            json!({}),
            json!({ "disk_total_bytes": 100 }),
            json!({ "disk_free_bytes": 1 }),
            json!({ "disk_total_bytes": null, "disk_free_bytes": 0 }),
            json!({ "disk_total_bytes": 100, "disk_free_bytes": null }),
            json!({ "disk_total_bytes": 100, "disk_free_bytes": -1 }),
            json!({ "disk_total_bytes": 100, "disk_free_bytes": "1" }),
            json!({ "disk_total_bytes": 100, "disk_free_bytes": 0.5 }),
            hardware(0, 0),
            hardware(101, 100),
        ] {
            assert!(assess(&sample).is_none(), "Unexpected finding for {sample}");
        }
    }

    #[test]
    fn evidence_is_bilingual_and_does_not_infer_a_hardware_fault() {
        let sample = hardware(GIB, 20 * GIB);
        let finding = assess(&sample).unwrap();
        assert_eq!(finding["id"], "storage.system_free_space");
        assert_eq!(finding["scope"], "observed_symptom");
        assert_eq!(finding["cause"], "undetermined");
        let en = finding["evidence"].as_str().unwrap();
        let fr = finding["fr"]["evidence"].as_str().unwrap();
        for text in [en, fr] {
            assert!(text.contains(&GIB.to_string()));
            assert!(text.contains(&(20 * GIB).to_string()));
        }
        assert!(en.contains("5.0%"));
        assert!(fr.contains("5,0 %"));
        for key in ["title", "impact", "recommendation"] {
            assert!(finding[key].is_string());
            assert!(finding["fr"][key].is_string());
            assert_ne!(finding[key], finding["fr"][key]);
        }
    }

    #[test]
    fn maximum_capacity_does_not_overflow_or_require_a_volume_name() {
        assert!(assess(&hardware(LOW_FREE_GIB * GIB, u64::MAX)).is_some());
        assert!(assess(&hardware(u64::MAX, u64::MAX)).is_none());
    }
}
