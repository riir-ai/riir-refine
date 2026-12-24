//! Batch 566, Plan 587. A calibration rule for throughput reports.
use crate::domains::rust_perf::PerfRule;

pub(super) fn entries() -> Vec<PerfRule> {
    vec![PerfRule {
        rule_id: "spec-throughput-measured-by-stripped-loop-not-spec-sheet".to_string(),
        name: "Measure sustained loads per cycle with a load-only loop before reporting kernel utilization".to_string(),
        category: "measurement-honesty".to_string(),
        buggy_code: r#"// Treat a nominal three loads per cycle as the sustainable rate.
fn nominal(kernel: f64) -> f64 {
    kernel / 3.0
}
"#.to_string(),
        fixed_code: r#"// Measure loads_only on the same core with matched width and working set.
fn sustained(kernel: f64, loads_only: f64) -> Option<f64> {
    if !(kernel.is_finite() && kernel >= 0.0 && loads_only.is_finite() && loads_only > 0.0) {
        return None;
    }
    let ratio = kernel / loads_only;
    ratio.is_finite().then_some(ratio)
}
"#.to_string(),
        context_notes: Some("Suggestion only. Keep nominal peak and measured utilization separate. In https://pker.xyz/posts/simpleDots the kernel sustained 2.68 loads per cycle. Dividing by three gives 89.3%, while the load-only calibration of 2.75 gives 97.5%. Recheck the calibration if the ratio exceeds one. Pair this check with riir-reflex bench_preflight provenance, the harness lag canary in entries_140 and benchmark spread in entries_70. They cover host load, timing lag and variance independently of the denominator.".to_string()),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }]
}
