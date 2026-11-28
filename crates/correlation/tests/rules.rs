use systemworks_correlation::{
    Confidence, Observation, ObservationKind, RESTART_BUGCHECK_RULE, correlate,
};

use ObservationKind::{BugCheck, Other, UnexpectedRestart};

fn event(id: &str, kind: ObservationKind, timestamp_ms: Option<i64>) -> Observation<'_> {
    Observation {
        evidence_id: id,
        kind,
        timestamp_ms,
    }
}

#[test]
fn window_is_inclusive_in_both_directions() {
    let window_ms = RESTART_BUGCHECK_RULE.window_ms as i64;
    for offset in [-window_ms, 0, window_ms] {
        let result = correlate(&[
            event("restart", UnexpectedRestart, Some(0)),
            event("stop", BugCheck, Some(offset)),
        ]);
        let [association] = result.associations.as_slice() else {
            panic!("expected one association for offset {offset}");
        };
        assert_eq!(association.restart_evidence_id, "restart");
        assert_eq!(association.bugcheck_evidence_id, "stop");
        assert_eq!(association.separation_ms, offset.unsigned_abs());
        assert_eq!(association.rule.id, "events.restart_near_bugcheck");
        assert_eq!(association.rule.confidence, Confidence::Low);
        assert!(association.rule.limitation.contains("cause"));
    }

    for offset in [-window_ms - 1, window_ms + 1] {
        let result = correlate(&[
            event("restart", UnexpectedRestart, Some(0)),
            event("stop", BugCheck, Some(offset)),
        ]);
        assert!(result.associations.is_empty());
    }
}

#[test]
fn records_are_deduplicated_and_conflicting_references_are_excluded() {
    let restart = event("restart", UnexpectedRestart, Some(10));
    let bugcheck = event("stop", BugCheck, Some(20));
    let result = correlate(&[
        restart,
        bugcheck,
        restart,
        event("conflict-time", BugCheck, Some(9)),
        bugcheck,
        event("conflict-kind", BugCheck, Some(10)),
        event("conflict-time", BugCheck, None),
        event("conflict-kind", Other, Some(10)),
        event("", BugCheck, Some(10)),
    ]);
    assert_eq!(result.duplicate_records, 2);
    assert_eq!(result.conflicting_ids, 2);
    assert_eq!(result.missing_timestamps, 0);
    assert_eq!(result.empty_evidence_records, 1);
    assert_eq!(result.associations.len(), 1);
    assert_eq!(result.associations[0].bugcheck_evidence_id, "stop");
}

#[test]
fn missing_timestamps_and_unrelated_events_do_not_supply_evidence() {
    let absent = event("undated", BugCheck, None);
    let result = correlate(&[
        event("restart", UnexpectedRestart, Some(0)),
        event("unknown-restart", UnexpectedRestart, None),
        absent,
        absent,
        event("unrelated", Other, Some(0)),
        event("distant-stop", BugCheck, Some(1_000_000)),
    ]);
    assert!(result.associations.is_empty());
    assert_eq!(result.missing_timestamps, 2);
    assert_eq!(result.duplicate_records, 1);
    assert!(correlate(&[]).associations.is_empty());
}

#[test]
fn associations_are_chronological_and_independent_of_input_order() {
    let mut observations = [
        event("restart-late", UnexpectedRestart, Some(1_000_000)),
        event("stop-early", BugCheck, Some(100)),
        event("stop-late", BugCheck, Some(999_500)),
        event("restart-early", UnexpectedRestart, Some(0)),
    ];
    let result = correlate(&observations);
    assert_eq!(result.associations.len(), 2);
    assert_eq!(result.associations[0].restart_evidence_id, "restart-early");
    assert_eq!(result.associations[1].restart_evidence_id, "restart-late");
    for _ in 0..observations.len() {
        observations.rotate_left(1);
        assert_eq!(correlate(&observations), result);
    }
    observations.reverse();
    assert_eq!(correlate(&observations), result);
}

#[test]
fn equidistant_matches_are_ambiguous_on_either_side() {
    for opposite in [BugCheck, UnexpectedRestart] {
        let center = match opposite {
            BugCheck => UnexpectedRestart,
            UnexpectedRestart => BugCheck,
            Other => unreachable!(),
        };
        for times in [[10, 30], [10, 10], [30, 30], [20, 20]] {
            let result = correlate(&[
                event("center", center, Some(20)),
                event("first", opposite, Some(times[0])),
                event("second", opposite, Some(times[1])),
            ]);
            assert!(result.associations.is_empty(), "{opposite:?}, {times:?}");
        }
    }
}

#[test]
fn competing_restarts_do_not_reuse_the_same_bugcheck() {
    let result = correlate(&[
        event("farther", UnexpectedRestart, Some(70)),
        event("closer", UnexpectedRestart, Some(40)),
        event("stop", BugCheck, Some(30)),
    ]);
    assert_eq!(result.associations.len(), 1);
    assert_eq!(result.associations[0].restart_evidence_id, "closer");
}

#[test]
fn extreme_timestamps_are_compared_without_overflow() {
    let result = correlate(&[
        event("restart", UnexpectedRestart, Some(i64::MIN)),
        event("stop", BugCheck, Some(i64::MAX)),
    ]);
    assert!(result.associations.is_empty());
}
