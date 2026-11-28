use std::hint::black_box;
use std::time::Instant;

use systemworks_correlation::{Observation, ObservationKind, correlate};

#[test]
fn correlates_ten_thousand_observations() {
    const OBSERVATIONS: usize = 10_000;
    let ids: Vec<_> = (0..OBSERVATIONS)
        .map(|index| format!("record-{:05}", (index * 7_919 + 17) % OBSERVATIONS))
        .collect();
    let input: Vec<_> = ids
        .iter()
        .enumerate()
        .rev()
        .map(|(index, id)| {
            let start = (index / 4) as i64 * 1_000_000;
            let (kind, offset) = match index % 4 {
                0 => (ObservationKind::UnexpectedRestart, 0),
                1 => (ObservationKind::BugCheck, 750),
                2 => (ObservationKind::Other, 0),
                _ => (ObservationKind::BugCheck, 350_000),
            };
            Observation {
                evidence_id: id,
                kind,
                timestamp_ms: Some(start + offset),
            }
        })
        .collect();

    let started = Instant::now();
    let result = correlate(black_box(&input));
    let elapsed = started.elapsed();

    assert_eq!(result.associations.len(), OBSERVATIONS / 4);
    for (index, association) in result.associations.iter().enumerate() {
        assert_eq!(association.restart_evidence_id, ids[index * 4]);
        assert_eq!(association.bugcheck_evidence_id, ids[index * 4 + 1]);
        assert_eq!(association.separation_ms, 750);
    }

    println!(
        "observations={OBSERVATIONS} associations={} elapsed_us={}",
        result.associations.len(),
        elapsed.as_micros()
    );
    #[cfg(target_os = "linux")]
    if let Ok(status) = std::fs::read_to_string("/proc/self/status")
        && let Some(peak_rss) = status.lines().find(|line| line.starts_with("VmHWM:"))
    {
        println!("peak RSS {peak_rss}");
    }
}
