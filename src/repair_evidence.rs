//! Read-only manual investigations derived from individual diagnostic findings.
//! Catalog entries are display data. No command or executable operation is accepted from a report.
use serde_json::{Value, json};
#[path = "repair_evidence/extra.rs"]
mod extra;

type Text = (&'static str, &'static str);

struct Guide {
    id: &'static str,
    title: Text,
    precondition: Text,
    steps: [Text; 2],
    verification: Text,
}

const STOP: Guide = Guide {
    id: "verify.bugcheck",
    title: (
        "Investigate a Windows stop error",
        "Examiner une erreur d’arrêt de Windows",
    ),
    precondition: (
        "Have the time of the interrupted session and access to the local System log.",
        "Disposer de l’heure de la session interrompue et pouvoir consulter le journal Système local.",
    ),
    steps: [
        (
            "In Event Viewer, open the System record for provider Microsoft-Windows-WER-SystemErrorReporting and event 1001.",
            "Dans l’Observateur d’événements, ouvrir l’enregistrement du journal Système associé au fournisseur Microsoft-Windows-WER-SystemErrorReporting et à l’événement 1001.",
        ),
        (
            "Record the stop code. If Windows names a crash dump, record its local location for a technician.",
            "Relever le code d’arrêt. Si Windows indique un fichier de vidage mémoire, relever son emplacement local pour le technicien.",
        ),
    ],
    verification: (
        "Check that the time and stop code correspond to the interrupted session. A technician can use the dump to investigate the cause.",
        "Vérifier que l’heure et le code d’arrêt correspondent à la session interrompue. Le technicien pourra utiliser le vidage pour rechercher la cause.",
    ),
};
const SHUTDOWN: Guide = Guide {
    id: "verify.shutdown",
    title: (
        "Review an unexpected shutdown",
        "Examiner un arrêt inattendu",
    ),
    precondition: (
        "Have access to the System log and an approximate time for the interruption.",
        "Pouvoir consulter le journal Système et disposer de l’heure approximative de l’interruption.",
    ),
    steps: [
        (
            "Find the Kernel-Power 41 records identified by the scan and note their times and bugcheck fields.",
            "Retrouver les événements Kernel-Power 41 signalés par l’analyse, puis relever leurs heures et leurs champs de contrôle d’erreur.",
        ),
        (
            "Compare them with any recorded power outage, forced restart or corresponding Windows stop-error report.",
            "Les rapprocher des coupures d’alimentation connues, des redémarrages forcés et des rapports d’erreur d’arrêt de Windows.",
        ),
    ],
    verification: (
        "Document the matching session and evidence. Event 41 alone leaves the reason for the shutdown open.",
        "Consigner la session et les éléments concordants. L’événement 41 seul laisse la raison de l’arrêt indéterminée.",
    ),
};
const APP: Guide = Guide {
    id: "verify.application",
    title: (
        "Identify the application that stopped",
        "Identifier l’application qui s’est arrêtée",
    ),
    precondition: (
        "Have access to the Application log and the time of a crash.",
        "Pouvoir consulter le journal Application et connaître l’heure d’un plantage.",
    ),
    steps: [
        (
            "Open the matching Application Error 1000 records. Note each application and faulting module separately.",
            "Ouvrir les événements Application Error 1000 correspondants. Pour chacun, noter l’application et le module en erreur.",
        ),
        (
            "Group only entries that refer to the same application and operation. Record the application version before contacting its publisher.",
            "Regrouper les entrées relatives à la même application et à la même opération. Relever sa version avant de contacter l’éditeur.",
        ),
    ],
    verification: (
        "Identify which records match the user's incident and preserve any unresolved records separately.",
        "Identifier les enregistrements qui correspondent à l’incident de l’utilisateur et conserver séparément les cas non élucidés.",
    ),
};
const SERVICE_EVENTS: Guide = Guide {
    id: "verify.service_termination",
    title: (
        "Identify a service that terminated unexpectedly",
        "Identifier un service qui s’est arrêté de façon inattendue",
    ),
    precondition: (
        "Have access to the System log and the time the dependent feature stopped working.",
        "Pouvoir consulter le journal Système et connaître l’heure de l’interruption de la fonction concernée.",
    ),
    steps: [
        (
            "Find the Service Control Manager 7031 records and note the service name and recovery action for each.",
            "Rechercher les événements Service Control Manager 7031 et relever, pour chacun, le service et l’action de récupération annoncée.",
        ),
        (
            "Look for a later successful start of that service and check its current state in Services.",
            "Rechercher un démarrage ultérieur de ce service, puis vérifier son état actuel dans Services.",
        ),
    ],
    verification: (
        "Record whether the affected feature now works and whether the same service terminated again.",
        "Consigner si la fonction concernée marche de nouveau et si le même service s’est arrêté à nouveau.",
    ),
};
const SERVICES: Guide = Guide {
    id: "verify.service_status",
    title: (
        "Review the service exit code",
        "Examiner le code de sortie du service",
    ),
    precondition: (
        "Use the exact service name and exit codes shown in the evidence.",
        "Disposer du nom exact du service et des codes de sortie indiqués dans les preuves.",
    ),
    steps: [
        (
            "In Services, inspect the named service, its current state and its listed dependencies.",
            "Dans Services, examiner le service désigné, son état actuel et ses dépendances déclarées.",
        ),
        (
            "Match the exit code to a System log record near the incident and check whether this service normally starts on demand.",
            "Rapprocher le code de sortie d’un événement du journal Système proche de l’incident et vérifier si le service démarre normalement à la demande.",
        ),
    ],
    verification: (
        "Test the affected feature and record its result alongside the current service state.",
        "Tester la fonction concernée et consigner le résultat avec l’état actuel du service.",
    ),
};
const UPDATE: Guide = Guide {
    id: "verify.update_history",
    title: (
        "Check whether the update later succeeded",
        "Vérifier si la mise à jour a ensuite réussi",
    ),
    precondition: (
        "Have access to the System log and Windows Update history on the same computer.",
        "Pouvoir consulter le journal Système et l’historique Windows Update du même poste.",
    ),
    steps: [
        (
            "Record the update identifier and error code from each matching WindowsUpdateClient 20 event.",
            "Pour chaque événement WindowsUpdateClient 20 correspondant, relever l’identifiant de la mise à jour et le code d’erreur.",
        ),
        (
            "Look up the same KB or update identifier in Windows Update history, including entries after the failure.",
            "Retrouver le même numéro de KB ou identifiant dans l’historique Windows Update, en incluant les entrées postérieures à l’échec.",
        ),
    ],
    verification: (
        "Record the latest outcome for that update. A later success can explain why an older failure still appears in the log.",
        "Consigner le dernier résultat pour cette mise à jour. Une réussite ultérieure peut expliquer la présence d’un ancien échec dans le journal.",
    ),
};
const DEVICES: Guide = Guide {
    id: "verify.device_status",
    title: (
        "Check the affected device",
        "Contrôler le périphérique concerné",
    ),
    precondition: (
        "Have the reported Plug and Play problem code and access to Device Manager.",
        "Disposer du code de problème Plug-and-Play signalé et pouvoir ouvrir le Gestionnaire de périphériques.",
    ),
    steps: [
        (
            "In Device Manager, locate a present device whose status shows the same problem code and note its name.",
            "Dans le Gestionnaire de périphériques, repérer un périphérique présent dont l’état comporte le même code de problème et noter son nom.",
        ),
        (
            "Inspect its General and Driver tabs. Record the driver provider and version and test the device's normal function.",
            "Examiner les onglets Général et Pilote. Relever le fournisseur et la version du pilote, puis tester la fonction habituelle du périphérique.",
        ),
    ],
    verification: (
        "Record whether the code and the functional symptom both persist on the same device.",
        "Consigner si le code et le symptôme fonctionnel persistent sur le même périphérique.",
    ),
};
const NETWORK: Guide = Guide {
    id: "verify.ip_configuration",
    title: (
        "Check address assignment on the active adapter",
        "Vérifier l’attribution d’adresse sur la carte active",
    ),
    precondition: (
        "Identify the interface used for the affected connection and whether its organization expects static addressing or DHCP.",
        "Identifier l’interface utilisée pour la connexion concernée et déterminer si une adresse statique ou DHCP y est prévue.",
    ),
    steps: [
        (
            "In Windows Network settings, open the active connection's properties and read its IPv4 and IPv6 configuration.",
            "Dans les paramètres Réseau de Windows, ouvrir les propriétés de la connexion active et lire sa configuration IPv4 et IPv6.",
        ),
        (
            "Compare the observed addresses and assignment mode with the expected network configuration. Record intentional isolated or virtual adapters separately.",
            "Comparer les adresses et le mode d’attribution à la configuration réseau attendue. Identifier séparément les interfaces isolées ou virtuelles intentionnelles.",
        ),
    ],
    verification: (
        "Rescan after the expected assignment completes and test the intended destination. Record these two results separately.",
        "Relancer l’analyse après l’attribution attendue, puis tester la destination prévue. Consigner ces deux résultats séparément.",
    ),
};
const SPACE: Guide = Guide {
    id: "verify.system_volume_space",
    title: (
        "Review space available to this Windows account",
        "Examiner l’espace disponible pour ce compte Windows",
    ),
    precondition: (
        "Use the same Windows account and the volume containing Windows. A user quota can affect the measurement.",
        "Utiliser le même compte Windows et le volume qui contient Windows. Un quota utilisateur peut influer sur la mesure.",
    ),
    steps: [
        (
            "Open Storage in Windows Settings and compare the capacity and available space with the finding.",
            "Dans les paramètres Windows, ouvrir Stockage et comparer la capacité et l’espace disponible avec le constat.",
        ),
        (
            "Inspect the largest categories and record which files or applications account for the usage. Leave all files in place during this review.",
            "Examiner les catégories les plus volumineuses et relever les fichiers ou applications concernés. Conserver les fichiers en place pendant cet examen.",
        ),
    ],
    verification: (
        "Run another scan under the same account and compare free bytes and percentage before deciding whether to move any data.",
        "Relancer une analyse avec le même compte et comparer les octets libres et le pourcentage avant de décider d’un éventuel déplacement de données.",
    ),
};

fn guide(id: &str) -> Option<&'static Guide> {
    match id {
        "events.bugcheck" => Some(&STOP),
        "events.shutdown" => Some(&SHUTDOWN),
        "events.apps" => Some(&APP),
        "events.service" => Some(&SERVICE_EVENTS),
        "events.update" => Some(&UPDATE),
        "services.EventLog" | "services.wuauserv" | "services.BITS" | "services.Dnscache"
        | "services.Dhcp" => Some(&SERVICES),
        "devices.present" => Some(&DEVICES),
        "network.adapters" | "network.dhcp_failure" => Some(&NETWORK),
        "storage.system_free_space" => Some(&SPACE),
        "storage.io_retry" | "storage.surprise_removal" => Some(&extra::DISK),
        "storage.ntfs_structure" | "storage.system_volume_dirty" => Some(&extra::FILESYSTEM),
        "hardware.whea_uncorrected" => Some(&extra::WHEA),
        "security.defender_detection" => Some(&extra::SECURITY),
        "network.dns_timeout" => Some(&extra::DNS),
        "memory.commit_exhaustion" => Some(&extra::MEMORY),
        _ => None,
    }
}

fn observed_text(value: &Value) -> Option<&str> {
    value.as_str().filter(|s| !s.trim().is_empty())
}

fn hypotheses(id: &str) -> &'static [Text] {
    match id {
        "events.shutdown" => &[("A forced restart or loss of power", "Un redémarrage forcé ou une coupure d’alimentation")],
        "storage.io_retry" => &[("A delay in the storage path", "Un délai sur le chemin de stockage")],
        "storage.surprise_removal" => &[("An intentional unplug or an interruption along the device connection", "Un retrait volontaire ou une interruption de la connexion du périphérique")],
        "storage.system_volume_dirty" => &[("Outstanding writes or an interrupted shutdown", "Des écritures en attente ou un arrêt interrompu")],
        "network.dhcp_failure" | "network.adapters" => &[("Address assignment was incomplete while the interface changed networks", "L’attribution d’adresse était incomplète lors d’un changement de réseau")],
        "network.dns_timeout" => &[("A resolver or its network path was temporarily unavailable", "Un résolveur ou son chemin réseau était temporairement indisponible")],
        "memory.commit_exhaustion" => &[("Application demand approached the Windows commit limit", "La demande des applications a approché la limite de mémoire engagée de Windows")],
        _ => &[],
    }
}

/// Produces manual investigations in original finding order. Missing or unrecognised
/// findings add no procedure. Older reports retain their original-language evidence.
pub fn catalog(diagnostics: &Value) -> Value {
    let mut entries = Vec::new();
    if let Some(findings) = diagnostics["findings"].as_array() {
        for finding in findings {
            let Some(id) = finding["id"].as_str() else {
                continue;
            };
            let Some(rule) = guide(id) else { continue };
            let Some(evidence) = observed_text(&finding["evidence"]) else {
                continue;
            };
            let evidence_fr = observed_text(&finding["fr"]["evidence"]).unwrap_or(evidence);
            let confidence = match finding["confidence"].as_str() {
                Some(c @ ("high" | "medium" | "low")) => c,
                _ => "unknown",
            };
            let classification = match id {
                "storage.ntfs_structure" | "hardware.whea_uncorrected" => "manual_intervention_required",
                _ => "investigation_required",
            };
            let causes = hypotheses(id);
            entries.push(json!({
                "findingId": id, "procedureId": rule.id, "mode": "manual",
                "classification": classification, "executable": false, "estimatedMinutes": null,
                "rollback": "read_only", "permissions": "Read access to the records named in the prerequisites.",
                "possibleCauses": causes.iter().map(|s|s.0).collect::<Vec<_>>(),
                "risk": "low", "cause": "undetermined", "confidence": confidence,
                "title": rule.title.0, "evidence": evidence,
                "preconditions": [rule.precondition.0], "steps": rule.steps.map(|s| s.0),
                "verification": rule.verification.0,
                "fr": {
                    "permissions": "Droit de consulter les éléments indiqués dans les préconditions.",
                    "possibleCauses": causes.iter().map(|s|s.1).collect::<Vec<_>>(),
                    "title": rule.title.1, "evidence": evidence_fr,
                    "preconditions": [rule.precondition.1], "steps": rule.steps.map(|s| s.1),
                    "verification": rule.verification.1
                }
            }));
        }
    }
    Value::Array(entries)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_supported_finding_has_bilingual_read_only_guidance() {
        let ids = [
            "events.bugcheck",
            "events.shutdown",
            "events.apps",
            "events.service",
            "events.update",
            "services.EventLog",
            "services.wuauserv",
            "services.BITS",
            "services.Dnscache",
            "services.Dhcp",
            "devices.present",
            "network.adapters",
            "storage.system_free_space",
            "storage.ntfs_structure","storage.io_retry","storage.surprise_removal","storage.system_volume_dirty",
            "hardware.whea_uncorrected","security.defender_detection","network.dns_timeout",
            "network.dhcp_failure","memory.commit_exhaustion",
        ];
        let findings: Vec<_> = ids.iter().map(|id| json!({
            "id":id, "evidence":format!("Record for {id}"), "fr":{"evidence":format!("Preuve pour {id}")},
            "confidence":"medium"
        })).collect();
        let results = catalog(&json!({"findings":findings}));
        assert_eq!(results.as_array().unwrap().len(), ids.len());
        for (i, id) in ids.iter().enumerate() {
            let result = &results[i];
            assert_eq!(result["findingId"], *id);
            assert_eq!(result["mode"], "manual");
            assert_eq!(result["executable"], false);
            assert_eq!(result["rollback"], "read_only");
            assert!(result["estimatedMinutes"].is_null());
            let expected = if matches!(*id,"storage.ntfs_structure" | "hardware.whea_uncorrected") {
                "manual_intervention_required"
            } else { "investigation_required" };
            assert_eq!(result["classification"],expected);
            assert_eq!(result["risk"], "low");
            assert_eq!(result["cause"], "undetermined");
            assert_eq!(result["confidence"], "medium");
            assert_eq!(result["evidence"], format!("Record for {id}"));
            assert_eq!(result["fr"]["evidence"], format!("Preuve pour {id}"));
            for field in ["title", "verification"] {
                assert!(result[field].as_str().is_some_and(|s| !s.is_empty()));
                assert!(result["fr"][field].as_str().is_some_and(|s| !s.is_empty()));
                assert_ne!(result[field], result["fr"][field]);
            }
            for field in ["preconditions", "steps"] {
                assert_eq!(
                    result[field].as_array().unwrap().len(),
                    result["fr"][field].as_array().unwrap().len()
                );
                assert!(!result[field].as_array().unwrap().is_empty());
            }
        }
    }

    #[test]
    fn checks_unknown_or_missing_evidence_do_not_generate_repairs() {
        for input in [
            Value::Null,
            json!({}),
            json!({"checks":[{"id":"events.shutdown","status":"review"}]}),
            json!({"findings":[{"id":"events.shutdown","evidence":"  "},{"id":"services.other","evidence":"unknown"},
                               {"id":"events.shutdown","evidence":42},{"id":"network.routes","evidence":"default route"}]}),
        ] {
            assert_eq!(catalog(&input), json!([]));
        }
    }

    #[test]
    fn legacy_evidence_is_preserved_and_only_catalogued_fields_control_the_procedure() {
        let finding = json!({"id":"events.shutdown","evidence":"Record #812","steps":["replace files"],
            "mode":"automatic","risk":"critical","cause":"confirmed","confidence":"invented","fr":{"evidence":""}});
        let result = &catalog(&json!({"findings":[finding]}))[0];
        assert_eq!(result["fr"]["evidence"], "Record #812");
        assert_eq!(result["confidence"], "unknown");
        assert_eq!(result["cause"], "undetermined");
        assert_eq!(result["mode"], "manual");
        assert_ne!(result["steps"][0], "replace files");
    }
}
