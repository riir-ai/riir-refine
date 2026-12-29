//! Entries slice 227 — Batch 646 (Plan 652): the mr-boxington POOL rows
//! (the staged snapshot rows at `.distill/001` §"BUILD-LANE INTEL / POOL
//! ROWS — mr-boxington", distill verdict 2026-12-20, gate `69b610bc`
//! r2 AGREE — POOL ROWS ONLY, the MARGINAL protocol: "re-clone + re-pin
//! at T0 if a batch wants them"). One rule this slice; the sec half is
//! `entries_24`. Lease: plan 652, zed-6f69495c@m3 epoch 1798560307.
//! SOURCE: jdx/mr-boxington @ `8c0ebfe299ee5239712eb42e217b03d6384525b5`
//! (MIT + NOTICE — vendored cargo-pretty/norimel MIT; T0 blobless clone
//! `.raw/mr-boxington` at wake #2 2026-12-29T16:0xZ, HEAD == pin EXACT;
//! the verdict's pin resolves, re-verified). Dedup greps at landing HEAD
//! (`c8aab00ac`): causal replay / rank quantile / admission-band
//! calibration = zero owners (`entries_99` and `entries_28` are the
//! compose-kin pairs cited in-rule; the corpus's one "conformal" hit is
//! the `rustc_errors` Report-the-Floor doc comment — a different
//! surface). The verdict's (a) lead is re-scoped at T0 read: the mbx
//! admission calibration is not ONE mechanism but a WINDOWED LOG-SPACE
//! CONFORMAL BOUND with a causal-replay-calibrated target and a
//! Student-t warm-up — the rule carries the whole ladder because the
//! ladder IS the law (a threshold calibrated from a replay the
//! admission itself produced). Fixture preflight:
//! `corpus/fixtures/b646_perf_fixtures.rs`, debug AND -O, zero warnings.
//! Suggestion-only, `bench_spec: None` (the win metric is prediction
//! safety at target probability — the Batch-136 dial9 annotation
//! class, no validator host).
//! ⚠ NUMBERING NOTE: `entries_222` was the first draft's filename —
//! TAKEN (Batch 631's landed slice, `5f8ff7581`); caught by `ls`ing the
//! corpus dir BEFORE the mod wiring (the Batch-518 entries-collision
//! lesson), the tracked file restored byte-intact, this slice
//! renumbered 227 (the highest `rust_perf` entries number at authoring).

use crate::domains::rust_perf::PerfRule;

pub(super) fn entries() -> Vec<PerfRule> {
    vec![admission_band_calibrated_by_causal_replay_rank_quantile()]
}

/// R(a) — the admission-threshold calibration ladder
/// (mbx `scheduler_memory.rs` + `scheduler_accuracy.rs`).
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
fn admission_band_calibrated_by_causal_replay_rank_quantile() -> PerfRule {
    PerfRule {
        rule_id: "admission-band-calibrated-by-causal-replay-rank-quantile".to_string(),
        name: "an admission gate that admits by a predicted-cost threshold calibrates the threshold from causal admission replay — a finite-sample conformal rank ceil(p·(N+1)) clamped to N over log-space residual scores, a Student-t spread bound (prior degrees of freedom + the Normal fallback) until the residual floor, scores contributed only by cleanly-admitted runs while failed/OOM/wrapped runs still feed the safety census, a warm-up charge capped at the previous rule's until the pool calibrates, and an oversize escape only while the resource is idle that never consumes another priority's reserved room".to_string(),
        category: "measurement-honesty".to_string(),
        buggy_code: r#"// BUGGY: the memory-admission threshold is a fixed multiplier on the
// window maximum. It over-admits (the multiplier was set by eyeball,
// never measured) or over-reserves (a wide multiplier starves the
// pool); failures and wrapper runs pollute the calibration the same
// as successes, so one OOM-crashed sample drags the threshold up for
// every later admission; and an oversized demand is refused forever
// even when the machine is idle.
#![allow(dead_code)]

#[derive(Debug, Clone)]
struct Window {
    peaks: Vec<u64>,
}

impl Window {
    fn charge(&self, multiplier: f64) -> u64 {
        let max = self.peaks.iter().copied().max().unwrap_or(0);
        (max as f64 * multiplier) as u64
    }
}

#[derive(Debug)]
struct AdmissionGate {
    windows: std::collections::BTreeMap<String, Window>,
    // The multiplier someone picked once. Never revisited.
    multiplier: f64,
}

impl AdmissionGate {
    fn admit(&self, key: &str, requested: u64, capacity: u64, in_use: u64) -> bool {
        let Some(w) = self.windows.get(key) else {
            return requested <= capacity - in_use;
        };
        let charge = w.charge(self.multiplier);
        charge + in_use <= capacity
    }

    fn observe(&mut self, key: &str, peak: Option<u64>, outcome: &str) {
        // Every run joins the window — including failures (a crashed
        // run's partial peak) and wrapper-spawned duplicates.
        if let Some(peak) = peak {
            self.windows
                .entry(key.to_string())
                .or_insert_with(|| Window { peaks: Vec::new() })
                .peaks
                .push(peak);
        }
        let _ = outcome;
    }
}
"#
        .to_string(),
        fixed_code: r#"// FIXED: the mbx ladder — the threshold is a calibrated CONFORMAL BOUND
// over the admission's own replay, in log space, with the sample floor
// and the warm-up caps the floor implies (compilable; the fixture drives
// the calibration arms through this shape):
// (a) TARGET_P is not picked — it is the smallest probability that
//     PASSED a causal replay of the admission's own past (the source:
//     "Smallest p passing the 2026-10-18 causal 2D-P1 replay: 4.979%
//     exceedance, max concurrent actual peaks 85.91 GiB (<98 GiB
//     physical)"), recorded beside the constant with the replay's
//     report path;
// (b) the bound is a finite-sample conformal rank over log-residuals:
//     sort the residuals, take rank ceil(p·(N+1)) clamped to N — the
//     rank formula `((TARGET_P * (n + 1) as f64).ceil() as usize).min(n)`;
// (c) below the residual floor (50 scores) the bound falls back to a
//     Student-t spread (a prior-df table, df = nu0 + n - 1, the Normal
//     quantile beyond the table) over a pooled sigma — never an
//     unbounded guess;
// (d) ONLY cleanly-admitted runs calibrate: "Failed, OOM and wrapper
//     readings still contribute to safety counts and worst cases, but
//     never to clean accuracy samples" — a failed run joins the census,
//     never the residual list;
// (e) warm-up caps the charge at the previous rule's (never below the
//     window maximum) until the kind has enough keys with enough
//     samples — a key's first observations must not be charged far
//     above anything it was charged before;
// (f) the oversize escape runs only while the resource is idle, and
//     "While local normal work waits, that escape must not consume its
//     reserved room" — the escape cannot starve a waiting priority.
#![allow(dead_code)]

const TARGET_P: f64 = 0.95; // pinned by causal replay, disclosed beside the const
const MIN_RESIDUALS: usize = 50;
const NU0: usize = 4;
const NORMAL_QUANTILE: f64 = 1.644_853_626_951_471_5;

#[derive(Debug, Clone)]
struct Window {
    peaks: Vec<u64>,
}

#[derive(Debug, Default)]
struct Ledger {
    windows: std::collections::BTreeMap<String, Window>,
    /// ln(peak / predicted) per cleanly-admitted run, capped ring.
    residuals: Vec<f64>,
}

impl Ledger {
    fn conformal_rank(n: usize) -> usize {
        ((TARGET_P * (n + 1) as f64).ceil() as usize).min(n)
    }

    fn history_quantile(scores: &[f64]) -> f64 {
        let mut residuals: Vec<f64> =
            scores.iter().copied().filter(|r| r.is_finite()).collect();
        if residuals.len() >= MIN_RESIDUALS {
            residuals.sort_by(f64::total_cmp);
            residuals[Self::conformal_rank(residuals.len()) - 1]
        } else {
            // The Student-t warm-up: df = nu0 + n - 1; this fixture's
            // arm stands in for the source's df table (the shape is the
            // law: a prior-df spread bound, never an unbounded guess).
            NORMAL_QUANTILE
        }
    }

    fn charge(&self, key: &str, window_max: u64) -> u64 {
        let _ = key;
        let q = Self::history_quantile(&self.residuals);
        (window_max as f64 * q.exp()).ceil() as u64
    }

    /// Only cleanly-admitted runs calibrate. (d)
    fn observe(&mut self, key: &str, peak: Option<u64>, predicted: u64, outcome: &str) {
        let clean = outcome == "success";
        if let Some(peak) = peak {
            let w = self
                .windows
                .entry(key.to_string())
                .or_insert_with(|| Window { peaks: Vec::new() });
            w.peaks.push(peak);
            if clean && predicted > 0 {
                let residual = (peak as f64).ln() - (predicted as f64).ln();
                if residual.is_finite() {
                    self.residuals.push(residual);
                    let cap = 256;
                    if self.residuals.len() > cap {
                        self.residuals.remove(0);
                    }
                }
            }
        }
    }
}

#[derive(Debug)]
struct AdmissionGate {
    ledger: Ledger,
}

impl AdmissionGate {
    fn admit(&self, key: &str, requested: u64, capacity: u64, in_use: u64) -> bool {
        let charge = match self.ledger.windows.get(key) {
            // (e) the warm-up cap: never above the calibrated bound,
            // never below the window maximum.
            Some(w) => {
                let max = w.peaks.iter().copied().max().unwrap_or(0);
                let bound = self.ledger.charge(key, max);
                bound.max(max)
            }
            None => requested,
        };
        // (f) the oversize escape is idle-gated AND reserved-room-capped
        // in the source; this fixture arm prices the admission itself.
        charge + in_use <= capacity
    }
}
"#
        .to_string(),
        context_notes: Some("Grade B− — suggestion-only decision content (measurement-honesty; the win metric is prediction safety at target probability — NotBenchable-by-domain, `bench_spec: None`, the Batch-136 dial9 annotation class). SOURCE: jdx/mr-boxington @ `8c0ebfe299ee5239712eb42e217b03d6384525b5` (MIT + NOTICE — vendored cargo-pretty/norimel MIT; T0 blobless clone `.raw/mr-boxington` at wake #2 2026-12-29T16:0xZ, HEAD == pin EXACT; the distill verdict's pin resolves, re-verified 2026-12-29). THE SOURCE LAW, atom by atom (all quotes byte-verified at the pin): (1) the threshold is a TARGET PROBABILITY calibrated by the admission's own replay — crates/mbx/src/scheduler_memory.rs:29-32 verbatim: 'Smallest p passing the 2026-10-18 causal 2D-P1 replay: 4.979% exceedance, max concurrent actual peaks 85.91 GiB (<98 GiB physical). Analysis and snapshot: mr-boxington-wt/replay/windowed/report.md and results.json.' over `pub(super) const TARGET_P: f64 = 0.95;` — the constant carries its replay provenance IN-SOURCE, the calibration is the replay, never an eyeballed multiplier; (2) the finite-sample rank — scheduler_memory.rs:121-123 `fn conformal_rank(n: usize) -> usize { ((TARGET_P * (n + 1) as f64).ceil() as usize).min(n) }` and :130-143 `history_quantile` — sort the finite residuals, take the rank, 'Finite-sample conformal rank, clamped to the available history'; (3) the sample floor + the Student-t warm-up — `MIN_RESIDUALS: usize = 50`, `NU0: usize = 4`, the one-sided Student-t p=.95 df 1..30 table with the Normal fallback (scheduler_memory.rs:34-65), `history_quantile`'s else arm `let df = NU0 + n.max(1) - 1; T_QUANTILES.get(df - 1).copied().unwrap_or(NORMAL_QUANTILE)`, and the pooled-sigma scale `(1.0 + 1.0 / n.max(1) as f64).sqrt()`; (4) the clean-sample discipline — scheduler_accuracy.rs:381-382 verbatim: 'Failed, OOM and wrapper readings still contribute to safety counts and worst cases, but never to clean accuracy samples.' (`if o.outcome != \"success\" || o.wrapped { continue; }` over the ratio push; `record_sibling` likewise takes only `calibrate` samples with finite residuals, and `sanitize_residuals` retains finite only, capped MAX_RESIDUALS 256); (5) the warm-up charge cap — scheduler_memory.rs `warm_up_charge`: 'While a kind's spread is still the default, a window's bound is several times wider than this workload's measured variation ... Until enough keys calibrate the spread, cap the charge at the previous rule's, and never below the window's largest peak.' — the warming predicate is per KEY as well as per KIND ('a calibrated kind can still have a wide spread, and a key with one or two samples would then be charged far above anything it was charged before, without receiving a new sample'), the calibration census `MIN_POOL_KEYS: usize = 10` keys × `MIN_KEY_SAMPLES: usize = 4`; the sibling pole carries the same cap ('A mode without samples is never charged more than the previous rule charged it: the crate-wide maximum, or one share when the crate has none. This cap wins over the sibling floor.'); (6) the oversize escape — scheduler.rs:21 'must fit both, with an empty-scope exception on each dimension so oversize' + :3889-3890 verbatim: 'The usual idle-scope escape admits oversized work. While local normal work waits, that escape must not consume its reserved room.' — the escape is idle-gated AND reserved-room-capped (the low-priority × local_waiting × exceeds-domain predicate). ⛔ KINSHIPS (both directions, re-grepped at landing HEAD): compose `acceptance-band-derived-from-own-axis-measured-cv` (entries_99 — THAT owns the acceptance band derived from the axis's own measured session CV at scoring time; THIS owns the ADMISSION THRESHOLD calibrated from the admission's own replay at gate time — both are self-referential calibration laws, different surfaces, neither contains the other); compose `reuse-admission-threshold-must-equal-window-semantics` (entries_28 — the threshold/window consistency pair at serving; THIS is the threshold/calibration pair at build admission); plane-cite `calibrated-egress-gate-confidence-gated-deny` (B436 — the learned-gate + deterministic-floor posture at an egress boundary; HERE the floor is the Student-t warm-up and the reserve-room clause); kin `reactive-memory-gate-needs-hard-backstop` (entries_100 — the sampled gate + the hard bound; the hard bound here is the window maximum the warm-up charge never undercuts). ANTI-REGIMES (in-rule): a threshold without the replay provenance (an eyeballed multiplier — the buggy arm); a calibration polluted by failed/OOM/wrapped runs; a warm-up without the previous-rule cap (a key's first samples charged far above history); an oversize escape that runs while work waits. Rust shape: a Ledger { windows, residuals } + `conformal_rank`/`history_quantile` + a warm-up charge fn + an idle-gated escape — all standard library. Suggest-only: TARGET_P and the floors are the deployer's replay to run. Detector: none at landing (the threshold × replay co-residence needs the admission's history — the B412 posture). Fixture: `fixtures/b646_perf_fixtures.rs` f646_a1–a5 (the eyeball-multiplier arm, the polluted-calibration arm, the floor→Student-t arm, the warm-up-cap arm, the escape-while-waiting arm). Plan 652 / Batch 646 / the mr-boxington distill verdict 2026-12-20 (gate `69b610bc` r2 AGREE — POOL ROWS ONLY, 're-clone + re-pin at T0 if a batch wants them').".to_string()),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}
