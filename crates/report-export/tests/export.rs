use serde_json::{Value, json};
use systemworks_report_export::{
    ExportError, MAX_REPORT_BYTES, MAX_SECTION_BYTES, MAX_SECTION_ROWS, export_summary,
};

const EMPTY_SUMMARY: &str = concat!(
    r#"{"schema":"systemworks.diagnostic-summary","version":1,"checks":"#,
    r#"{"ok":0,"review":0,"partial":0,"unavailable":0,"invalid":0,"missing":13},"findings":{"observed":0}}"#,
);

fn summarize(report: &Value) -> Value {
    let bytes = serde_json::to_vec(report).unwrap();
    serde_json::from_str(&export_summary(&bytes).unwrap()).unwrap()
}

#[test]
fn matches_golden_without_disclosing_fixture_values() {
    let output = export_summary(include_bytes!("fixtures/private-report.json")).unwrap();
    assert_eq!(
        output,
        include_str!("fixtures/public-summary.json").trim_end()
    );
    assert!(output.is_ascii());
    for forbidden in [
        "SYNTHETIC",
        "2024-05",
        "123456789012345",
        "42424242",
        "203.0.113.42",
        "events.shutdown",
        "Latest record",
        "767676",
    ] {
        assert!(!output.contains(forbidden), "{forbidden}");
    }
}

#[test]
fn preserves_absence_and_recognizes_escaped_tokens() {
    for report in [
        b"{}".as_slice(),
        br#"{"diagnostics":null}"#,
        br#"{"diagnostics":{"checks":null,"findings":null}}"#,
        br#"{"diagnostics":{"checks":[],"findings":[]}}"#,
    ] {
        assert_eq!(export_summary(report).unwrap(), EMPTY_SUMMARY);
    }
    let escaped =
        br#"{"diagnostics":{"checks":[{"id":"network\u002eadapters","status":"\u006fk"}]}}"#;
    let output: Value = serde_json::from_str(&export_summary(escaped).unwrap()).unwrap();
    assert_eq!(output["checks"]["ok"], 1);
    assert_eq!(output["checks"]["missing"], 12);
}

#[test]
fn distinguishes_invalid_duplicate_and_unavailable_checks() {
    let result = summarize(&json!({
        "diagnostics": {
            "checks": [
                {"id": "events.shutdown", "status": "unavailable"},
                {"id": "events.bugcheck", "status": null},
                {"id": "events.apps"},
                {"id": "events.service", "status": "unknown"},
                {"id": "events.update", "status": "ok"},
                {"id": "events.update", "status": "ok"},
                {"id": "network.adapters", "status": ["ok"]},
                {"id": "network.routes", "status": "partial"},
                {"id": "unknown", "status": "ok"}
            ],
            "findings": [
                {"id": "network.routes"},
                {"id": "events.shutdown"},
                {"id": "events.shutdown"},
                {"id": 123456}
            ]
        },
    }));
    assert_eq!(
        result["checks"],
        json!({"ok": 0, "review": 0, "partial": 1, "unavailable": 1, "invalid": 5, "missing": 6}),
    );
    assert_eq!(result["findings"]["observed"], 1);
}

#[test]
fn normalizes_service_manager_failure_and_rejects_conflicting_service_evidence() {
    let result = summarize(&json!({
        "diagnostics": {"checks": [{"id": "services.scm", "status": "unavailable"}]},
    }));
    assert_eq!(result["checks"]["unavailable"], 5);
    assert_eq!(result["checks"]["missing"], 8);

    for checks in [
        json!([
            {"id":"services.EventLog","status":"ok"},
            {"id":"services.scm","status":"unavailable"}
        ]),
        json!([{"id":"services.scm","status":"review"}]),
    ] {
        let result = summarize(&json!({"diagnostics": {"checks": checks}}));
        assert_eq!(result["checks"]["invalid"], 5);
        assert_eq!(result["checks"]["unavailable"], 0);
        assert_eq!(result["checks"]["missing"], 8);
    }
}

#[test]
fn ignores_all_input_numeric_values_and_unrecognized_records() {
    let report = |marker| {
        json!({
            "timestamp": marker,
            "hardware": {"cpu_percent": marker, "disk_total_bytes": marker},
            "diagnostics": {
                "counts": {"ok": marker, "review": marker},
                "checks": [
                    {"id": marker, "status": "ok"},
                    {"id": "devices.present", "status": marker, "count": marker}
                ],
                "findings": [{"id": "events.apps", "event_count": marker}]
            },
        })
    };
    let first = summarize(&report(887_766_554_433_u64));
    let second = summarize(&report(u64::MAX));
    assert_eq!(first, second);
    assert_eq!(first["checks"]["ok"], 0);
    assert_eq!(first["checks"]["invalid"], 1);
    assert_eq!(first["findings"]["observed"], 1);
}

#[test]
fn errors_exclude_source_values_and_reject_invalid_section_shapes() {
    for report in [
        "[{}]",
        r#"{"diagnostics":[[],[]]}"#,
        r#"{"diagnostics":{"checks":{}}}"#,
        r#"{"diagnostics":{"findings":[null]}}"#,
        r#"{"diagnostics":{"checks":[["events.shutdown","ok"]]}}"#,
        r#"{"diagnostics":{"checks":null,"checks":[]}}"#,
        r#"{"diagnostics":{"checks":[{"id":"events.shutdown","status":"ok","status":"review"}]}}"#,
        r#"{"diagnostics":{"findings":[{"id":"events.shutdown","id":"events.bugcheck"}]}}"#,
        r#"{"diagnostics":null,"diagnostics":{"private":"SYNTHETIC-ERROR-BODY"}}"#,
        r#"{"hardware":{"private":"SYNTHETIC-ERROR-BODY"}"#,
    ] {
        let error = export_summary(report.as_bytes()).unwrap_err();
        assert_eq!(error, ExportError::InvalidReport);
        assert!(!error.to_string().contains("SYNTHETIC-ERROR-BODY"));
    }
    let invalid_utf8 = [br#"{"data":""#.as_slice(), &[0xff], br#""}"#].concat();
    assert_eq!(
        export_summary(&invalid_utf8),
        Err(ExportError::InvalidReport)
    );
}

#[test]
fn enforces_report_byte_limit_before_parsing() {
    let mut report = vec![b' '; MAX_REPORT_BYTES];
    report[..2].copy_from_slice(b"{}");
    assert_eq!(export_summary(&report).unwrap(), EMPTY_SUMMARY);
    report.push(b' ');
    assert_eq!(export_summary(&report), Err(ExportError::ReportTooLarge));
}

#[test]
fn enforces_section_byte_limits() {
    let prefix = r#"[{"ignored":""#;
    let suffix = r#""}]"#;
    let exact_size = MAX_SECTION_BYTES - prefix.len() - suffix.len();
    for section in ["checks", "findings"] {
        let report = |size| {
            format!(
                r#"{{"diagnostics":{{"{section}":{prefix}{}{suffix}}}}}"#,
                "a".repeat(size),
            )
        };
        assert_eq!(
            export_summary(report(exact_size).as_bytes()).unwrap(),
            EMPTY_SUMMARY
        );
        assert_eq!(
            export_summary(report(exact_size + 1).as_bytes()),
            Err(ExportError::SectionTooLarge),
        );
    }
}

#[test]
fn enforces_section_row_limits_independently() {
    for section in ["checks", "findings"] {
        let report = |count| {
            let rows = vec![json!({"id": "unknown", "status": "ok"}); count];
            serde_json::to_vec(&json!({"diagnostics": {section: rows}})).unwrap()
        };
        assert_eq!(
            export_summary(&report(MAX_SECTION_ROWS)).unwrap(),
            EMPTY_SUMMARY
        );
        assert_eq!(
            export_summary(&report(MAX_SECTION_ROWS + 1)),
            Err(ExportError::TooManyRows),
        );
    }
}
