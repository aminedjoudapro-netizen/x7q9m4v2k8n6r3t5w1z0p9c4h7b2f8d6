use std::{hint::black_box, time::Instant};

use serde_json::{Value, json};
use systemworks_report_export::export_summary;

fn main() {
    const REPORTS: usize = 1_000;
    let baseline: Value =
        serde_json::from_slice(include_bytes!("../tests/fixtures/private-report.json")).unwrap();
    let expected = include_str!("../tests/fixtures/public-summary.json").trim_end();
    let reports: Vec<_> = (0..REPORTS)
        .map(|index| {
            let mut report = baseline.clone();
            report["hardware"]["disk_free_bytes"] = json!(index * 1_234_567);
            report["diagnostics"]["checks"][0]["detail"] =
                json!("Détail synthétique. ".repeat(index % 64));
            serde_json::to_vec(&report).unwrap()
        })
        .collect();
    let input_bytes: usize = reports.iter().map(Vec::len).sum();

    let start = Instant::now();
    for report in &reports {
        assert_eq!(export_summary(black_box(report)).unwrap(), expected);
    }
    let duration = start.elapsed();
    println!(
        "reports={REPORTS} input_bytes={input_bytes} summary_bytes={} elapsed_us={}",
        expected.len(),
        duration.as_micros()
    );

    #[cfg(target_os = "linux")]
    if let Ok(status) = std::fs::read_to_string("/proc/self/status")
        && let Some(peak_rss) = status.lines().find(|line| line.starts_with("VmHWM:"))
    {
        println!("{peak_rss}");
    }
}
