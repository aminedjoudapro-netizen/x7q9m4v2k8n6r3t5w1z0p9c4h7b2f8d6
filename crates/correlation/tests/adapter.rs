use systemworks_correlation::adapter::{AdapterError, RecordField, V1_HEADER, adapt};
use systemworks_correlation::{ObservationKind, correlate};

#[test]
fn matches_the_exact_source_pairs_within_the_window() {
    let batch = concat!(
        "systemworks.windows-events/v1\r\n",
        "system:1:42\twer-systemerrorreporting\t1001\t116444736010000000\r\n",
        "system:1:41\tkernel-power\t41\t116444736000000000\r\n",
        "system:1:40\tkernel-power\t1001\t116444736000000000\r\n",
        "system:1:39\twer-systemerrorreporting\t41\t116444736000000000\r\n",
        "system:1:38\tother\t1001\t116444736000000000\r\n",
        "system:1:43\twer-systemerrorreporting\t1001\t116444739000000000\r\n",
    );

    let observations = adapt(batch).unwrap();
    assert_eq!(observations.len(), 6);
    assert_eq!(observations[0].kind, ObservationKind::BugCheck);
    assert_eq!(observations[1].kind, ObservationKind::UnexpectedRestart);
    assert!(
        observations[2..5]
            .iter()
            .all(|row| row.kind == ObservationKind::Other)
    );

    let result = correlate(&observations);
    let [association] = result.associations.as_slice() else {
        panic!("expected one association for the supported source pairs");
    };
    assert_eq!(association.restart_evidence_id, "system:1:41");
    assert_eq!(association.bugcheck_evidence_id, "system:1:42");
    assert_eq!(association.separation_ms, 1_000);
}

#[test]
fn converts_utc_filetime_to_unix_milliseconds() {
    let batch = concat!(
        "systemworks.windows-events/v1\n",
        "system:1:1\tkernel-power\t41\t133485408000000000\n",
        "system:1:2\tkernel-power\t41\t116444736000000000\n",
        "system:1:3\tkernel-power\t41\t116444735999999999\n",
        "system:1:4\tkernel-power\t41\t116444736000009999\n",
        "system:1:5\tkernel-power\t41\t116444736000010000\n",
        "system:1:6\tkernel-power\t41\t0\n",
        "system:1:7\tkernel-power\t41\t9223372036854775807",
    );
    let observations = adapt(batch).unwrap();
    let actual: Vec<_> = observations.iter().map(|row| row.timestamp_ms).collect();
    assert_eq!(
        actual,
        [
            Some(1_704_067_200_000), // 2024-01-01T00:00:00Z
            Some(0),
            Some(-1),
            Some(0),
            Some(1),
            Some(-11_644_473_600_000),
            Some(910_692_730_085_477),
        ],
    );
}

#[test]
fn missing_timestamps_are_preserved_and_cannot_correlate() {
    let batch = concat!(
        "systemworks.windows-events/v1\n",
        "system:1:1\tkernel-power\t41\t-\n",
        "system:1:2\twer-systemerrorreporting\t1001\t116444736000000000\n",
    );
    let observations = adapt(batch).unwrap();
    assert_eq!(observations[0].timestamp_ms, None);
    let result = correlate(&observations);
    assert!(result.associations.is_empty());
    assert_eq!(result.missing_timestamps, 1);
}

#[test]
fn duplicate_and_conflicting_references_reach_correlation() {
    let batch = concat!(
        "systemworks.windows-events/v1\n",
        "system:1:1\tkernel-power\t41\t116444736000000000\n",
        "system:1:1\tkernel-power\t41\t116444736000000000\n",
        "system:1:2\twer-systemerrorreporting\t1001\t116444736010000000\n",
        "system:1:3\twer-systemerrorreporting\t1001\t116444736000000000\n",
        "system:1:3\tother\t1001\t116444736000000000\n",
        "system:2:1\tother\t1\t116444736000000000\n",
    );
    let observations = adapt(batch).unwrap();
    assert_eq!(observations.len(), 6);
    assert_eq!(observations[0], observations[1]);
    let result = correlate(&observations);
    assert_eq!(result.duplicate_records, 1);
    assert_eq!(result.conflicting_ids, 1);
    assert_eq!(result.associations.len(), 1);
    assert_eq!(result.associations[0].bugcheck_evidence_id, "system:1:2");
}

#[test]
fn rejects_an_unsupported_version_or_a_historical_aggregate() {
    let history = r#"{
        "timestamp": "2024-01-01T00:00:00Z",
        "hardware": {},
        "diagnostics": {
            "findings": [{
                "id": "events.bugcheck",
                "evidence": "3 matching records in the last 24 hours. Latest record #42."
            }],
            "checks": []
        }
    }"#;
    for input in ["", "systemworks.windows-events/v2", history] {
        assert_eq!(adapt(input), Err(AdapterError::UnsupportedFormat));
    }
    assert!(adapt(V1_HEADER).unwrap().is_empty());
}

#[test]
fn rejects_invalid_fields_without_returning_a_partial_batch() {
    let cases = [
        ("system:1:2\tkernel-power\t41", RecordField::Columns),
        (
            "system:1:2\tkernel-power\t41\t-\textra",
            RecordField::Columns,
        ),
        ("", RecordField::Columns),
        (
            "application:1:2\tkernel-power\t41\t-",
            RecordField::EvidenceId,
        ),
        ("system:0:2\tkernel-power\t41\t-", RecordField::EvidenceId),
        ("system:01:2\tkernel-power\t41\t-", RecordField::EvidenceId),
        (
            "system:4294967296:2\tkernel-power\t41\t-",
            RecordField::EvidenceId,
        ),
        ("system:1:0\tkernel-power\t41\t-", RecordField::EvidenceId),
        (
            "system:1:18446744073709551616\tkernel-power\t41\t-",
            RecordField::EvidenceId,
        ),
        ("system:1:2:3\tkernel-power\t41\t-", RecordField::EvidenceId),
        ("system:1:2\tunknown\t41\t-", RecordField::Provider),
        ("system:1:2\tkernel-power\t+41\t-", RecordField::EventId),
        ("system:1:2\tkernel-power\t65536\t-", RecordField::EventId),
        ("system:1:2\tkernel-power\t41\t", RecordField::Timestamp),
        ("system:1:2\tkernel-power\t41\t-1", RecordField::Timestamp),
        ("system:1:2\tkernel-power\t41\t000", RecordField::Timestamp),
        (
            "system:1:2\tkernel-power\t41\t9223372036854775808",
            RecordField::Timestamp,
        ),
        (
            "system:1:2\tkernel-power\t41\t2024-01-01T01:00:00+01:00",
            RecordField::Timestamp,
        ),
    ];
    for (row, field) in cases {
        let batch = format!("{V1_HEADER}\nsystem:1:1\tkernel-power\t41\t-\n{row}\n");
        assert_eq!(
            adapt(&batch),
            Err(AdapterError::InvalidRecord { line: 3, field }),
        );
    }
}
