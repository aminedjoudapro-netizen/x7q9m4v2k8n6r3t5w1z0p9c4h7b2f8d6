//! Temporal associations for normalized event observations from one Windows host.

#![forbid(unsafe_code)]

pub mod adapter;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObservationKind {
    UnexpectedRestart,
    BugCheck,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Observation<'a> {
    /// Stable, nonempty source reference unique within the input batch.
    pub evidence_id: &'a str,
    pub kind: ObservationKind,
    /// Event creation time in Unix milliseconds UTC, when available.
    pub timestamp_ms: Option<i64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Confidence {
    Low,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Rule {
    pub id: &'static str,
    /// Inclusive bound on the absolute difference between the two timestamps.
    pub window_ms: u64,
    pub confidence: Confidence,
    pub limitation: &'static str,
}

pub static RESTART_BUGCHECK_RULE: Rule = Rule {
    id: "events.restart_near_bugcheck",
    window_ms: 120_000,
    confidence: Confidence::Low,
    limitation: "Temporal proximity alone cannot establish a shared boot, a cause, or event order.",
};

#[derive(Debug, PartialEq, Eq)]
pub struct Association<'a> {
    pub rule: &'static Rule,
    pub restart_evidence_id: &'a str,
    pub bugcheck_evidence_id: &'a str,
    pub separation_ms: u64,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct CorrelationResult<'a> {
    /// Associations appear in ascending order by restart timestamp.
    pub associations: Vec<Association<'a>>,
    /// Extra copies from groups whose kind and timestamp agree.
    pub duplicate_records: usize,
    /// Number of nonempty IDs with disagreeing kinds or timestamps.
    pub conflicting_ids: usize,
    /// Number of distinct, nonconflicting restart or bugcheck IDs without a timestamp.
    pub missing_timestamps: usize,
    /// Number of input records with an empty evidence reference.
    pub empty_evidence_records: usize,
}

#[derive(Clone, Copy)]
struct TimedEvidence<'a> {
    id: &'a str,
    timestamp_ms: i64,
}

/// Pairs an unexpected restart with a bugcheck only when each is the other's
/// uniquely closest event of the opposite kind within the rule's time window.
///
/// Supply observations from a single host and a consistent time basis. Exact
/// duplicates collapse to one record. Conflicting IDs are omitted, as are
/// unusable evidence references and missing timestamps.
pub fn correlate<'a>(observations: &[Observation<'a>]) -> CorrelationResult<'a> {
    let mut result = CorrelationResult::default();
    let mut restarts = Vec::new();
    let mut bugchecks = Vec::new();

    {
        let mut by_id: Vec<_> = observations.iter().collect();
        by_id.sort_unstable_by(|left, right| left.evidence_id.cmp(right.evidence_id));
        for records in by_id.chunk_by(|left, right| left.evidence_id == right.evidence_id) {
            let first = records[0];
            if first.evidence_id.is_empty() {
                result.empty_evidence_records += records.len();
                continue;
            }
            if records[1..].iter().any(|record| *record != first) {
                result.conflicting_ids += 1;
                continue;
            }
            result.duplicate_records += records.len() - 1;

            let candidates = match first.kind {
                ObservationKind::UnexpectedRestart => &mut restarts,
                ObservationKind::BugCheck => &mut bugchecks,
                ObservationKind::Other => continue,
            };
            if let Some(timestamp_ms) = first.timestamp_ms {
                candidates.push(TimedEvidence {
                    id: first.evidence_id,
                    timestamp_ms,
                });
            } else {
                result.missing_timestamps += 1;
            }
        }
    }

    restarts.sort_unstable_by_key(|event| event.timestamp_ms);
    bugchecks.sort_unstable_by_key(|event| event.timestamp_ms);

    for (restart_index, restart) in restarts.iter().enumerate() {
        let Some(bugcheck_index) = nearest_unique(&bugchecks, restart.timestamp_ms) else {
            continue;
        };
        let bugcheck = &bugchecks[bugcheck_index];
        let separation_ms = restart.timestamp_ms.abs_diff(bugcheck.timestamp_ms);
        if separation_ms <= RESTART_BUGCHECK_RULE.window_ms
            && nearest_unique(&restarts, bugcheck.timestamp_ms) == Some(restart_index)
        {
            result.associations.push(Association {
                rule: &RESTART_BUGCHECK_RULE,
                restart_evidence_id: restart.id,
                bugcheck_evidence_id: bugcheck.id,
                separation_ms,
            });
        }
    }
    result
}

fn nearest_unique(candidates: &[TimedEvidence<'_>], timestamp_ms: i64) -> Option<usize> {
    let at_or_after = candidates.partition_point(|event| event.timestamp_ms < timestamp_ms);
    let before = at_or_after.checked_sub(1);
    let after = (at_or_after < candidates.len()).then_some(at_or_after);
    let nearest = match (before, after) {
        (Some(left), Some(right)) => {
            let left_gap = candidates[left].timestamp_ms.abs_diff(timestamp_ms);
            let right_gap = candidates[right].timestamp_ms.abs_diff(timestamp_ms);
            match left_gap.cmp(&right_gap) {
                std::cmp::Ordering::Less => left,
                std::cmp::Ordering::Greater => right,
                std::cmp::Ordering::Equal => return None,
            }
        }
        (Some(index), None) | (None, Some(index)) => index,
        (None, None) => return None,
    };
    let nearest_timestamp = candidates[nearest].timestamp_ms;
    let same_timestamp = |event: &TimedEvidence<'_>| event.timestamp_ms == nearest_timestamp;
    let shared_with_previous = nearest
        .checked_sub(1)
        .and_then(|index| candidates.get(index))
        .is_some_and(same_timestamp);
    let shared_with_next = candidates.get(nearest + 1).is_some_and(same_timestamp);
    if shared_with_previous || shared_with_next {
        return None;
    }
    Some(nearest)
}
