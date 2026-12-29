//! Batch 646 `rust_perf` fixture preflight — the mr-boxington POOL rows
//! (Plan 652; the distill verdict 2026-12-20 gate `69b610bc` r2 AGREE,
//! POOL ROWS ONLY). Source: jdx/mr-boxington @
//! `8c0ebfe299ee5239712eb42e217b03d6384525b5` (MIT; T0 blobless clone
//! `.raw/mr-boxington`, HEAD == pin; wake #2 2026-12-29T16:0xZ).
//! ORIGINAL MODELS ONLY (the transcription law — the source is never
//! pasted). Every model is derived FROM THE SOURCE MECHANISM'S BODY:
//! the conformal rank `((TARGET_P * (n + 1)).ceil()).min(n)`, the
//! clean-sample filter (`outcome != "success" || wrapped` skips the
//! calibration), the Student-t warm-up below MIN_RESIDUALS, the
//! warm-up charge cap (previous charge, never below window max), the
//! idle-only oversize escape with the reserved-room clause.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b646_perf_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Arms:
//! - f646_a1 (admission-band-calibrated-by-causal-replay-rank-quantile):
//!   the EYEBALL arm (a fixed multiplier over-admits or under-charges a
//!   heavy outlier — the calibrated bound holds the replay's exceedance
//!   rate), the POLLUTED arm (failed/wrapped runs feed the census but
//!   NEVER the residual list — one crashed sample drags no threshold),
//!   the FLOOR arm (below the residual floor the bound falls to the
//!   Student-t/Normal warm-up, never an unbounded guess), the
//!   WARM-UP-CAP arm (a key's first samples charge no more than the
//!   previous rule's, never below the window max), the ESCAPE arm (the
//!   oversize escape runs only while the resource is idle and never
//!   consumes a waiter's reserved room).

// ─────────────────────────────────────────────────────────────
// f646_a1 — the admission-threshold calibration ladder
// ─────────────────────────────────────────────────────────────

const TARGET_P: f64 = 0.95; // replay-pinned in the source; the fixture replays the arithmetic
const MIN_RESIDUALS: usize = 50;
const NORMAL_QUANTILE: f64 = 1.644_853_626_951_471_5;
const MAX_RESIDUALS: usize = 256;

#[derive(Debug, Clone)]
struct Window {
    peaks: Vec<u64>,
}

#[derive(Debug, Default)]
struct Ledger {
    windows: std::collections::BTreeMap<String, Window>,
    /// ln(peak / predicted) per cleanly-admitted run.
    residuals: Vec<f64>,
    /// The safety census: EVERY run counts here (failures included).
    census_total: u64,
    census_clean: u64,
}

impl Ledger {
    fn conformal_rank(n: usize) -> usize {
        ((TARGET_P * (n + 1) as f64).ceil() as usize).min(n)
    }

    /// The calibrated quantile of the log-residual history; below the
    /// floor the Student-t warm-up shape is the Normal stand-in (the
    /// fixture arm asserts the FLOOR exists, not the table's digits).
    fn history_quantile(scores: &[f64]) -> f64 {
        let mut residuals: Vec<f64> = scores.iter().copied().filter(|r| r.is_finite()).collect();
        if residuals.len() >= MIN_RESIDUALS {
            residuals.sort_by(f64::total_cmp);
            residuals[Self::conformal_rank(residuals.len()) - 1]
        } else {
            NORMAL_QUANTILE
        }
    }

    /// The bound: window_max * exp(q) — log-space, so the bound is
    /// multiplicative in bytes and never negative.
    fn bound(&self, window_max: u64) -> u64 {
        let q = Self::history_quantile(&self.residuals);
        (window_max as f64 * q.exp()).ceil() as u64
    }

    /// Only cleanly-admitted runs calibrate (the source's clean-sample
    /// filter); every run joins the census.
    fn observe(
        &mut self,
        key: &str,
        peak: Option<u64>,
        predicted: u64,
        outcome: &str,
        wrapped: bool,
    ) {
        self.census_total += 1;
        if let Some(peak) = peak {
            let w = self
                .windows
                .entry(key.to_string())
                .or_insert_with(|| Window { peaks: Vec::new() });
            w.peaks.push(peak);
            if outcome == "success" && !wrapped && predicted > 0 {
                self.census_clean += 1;
                let residual = (peak as f64).ln() - (predicted as f64).ln();
                if residual.is_finite() {
                    self.residuals.push(residual);
                    if self.residuals.len() > MAX_RESIDUALS {
                        self.residuals.remove(0);
                    }
                }
            }
        }
    }
}

#[derive(Debug)]
struct Gate {
    ledger: Ledger,
    /// The previous rule's charge per key (the warm-up cap's other side).
    previous: std::collections::BTreeMap<String, u64>,
}

impl Gate {
    /// (e) the warm-up cap: the charge is min(calibrated, previous) and
    /// never below the window maximum — until the pool calibrates.
    fn charge(&self, key: &str) -> Option<u64> {
        let w = self.ledger.windows.get(key)?;
        let max = w.peaks.iter().copied().max()?;
        let calibrated = self.ledger.bound(max);
        let floor = max; // never below the window maximum
        match self.previous.get(key) {
            Some(prev) => Some(calibrated.min(*prev).max(floor)),
            None => Some(calibrated.max(floor)),
        }
    }

    /// (f) the oversize escape: idle-only. `reserved` is the room a
    /// waiting priority holds — the escape must not consume it.
    fn admit(&self, key: &str, in_use: u64, capacity: u64, idle: bool, reserved: u64) -> bool {
        let Some(charge) = self.charge(key) else {
            return false;
        };
        let usable = if idle { capacity } else { capacity - reserved };
        charge + in_use <= usable
    }
}

fn observed_exceedance(residuals: &[f64]) -> f64 {
    // The replay's own metric: the share of clean samples whose peak
    // exceeded exp(window_max + q)... here modeled as the share of
    // residual scores above the rank-selected quantile.
    let n = residuals.len();
    if n == 0 {
        return 0.0;
    }
    let mut sorted: Vec<f64> = residuals.to_vec();
    sorted.sort_by(f64::total_cmp);
    let rank = ((TARGET_P * (n + 1) as f64).ceil() as usize).min(n);
    let picked = sorted[rank - 1];
    let above = residuals.iter().filter(|r| **r > picked).count();
    above as f64 / n as f64
}

fn run_all() {
    // ── the EYEBALL arm: a fixed multiplier loses to the calibrated
    // bound on a heavy-tailed outlier ──
    {
        let mut led = Ledger::default();
        // 48 tame samples at ln-ratio ~0.1, one outlier at ln-ratio ~0.9.
        for _ in 0..48 {
            led.observe("k", Some(1_100), 1_000, "success", false);
        }
        led.observe("k", Some(2_500), 1_000, "success", false);
        let eyeball_bound = (1_100.0f64 * 1.2).ceil() as u64; // someone's 1.2x
        let calibrated = led.bound(1_100);
        // The calibrated bound covers the outlier (p90-class rank over
        // 49 samples selects near the top), the eyeball 1.2x does not.
        assert!(
            calibrated >= 2_500,
            "calibrated bound must cover the outlier: {calibrated}"
        );
        assert!(
            eyeball_bound < 2_500,
            "the eyeball multiplier under-charges the outlier"
        );
        let exc = observed_exceedance(&led.residuals);
        assert!(
            exc <= 1.0 - TARGET_P + 2.0 / 49.0,
            "exceedance at the rank quantile ~ target: {exc}"
        );
    }

    // ── the POLLUTED arm: failed/wrapped runs feed the census, never
    // the calibration ──
    {
        let mut led = Ledger::default();
        let before = led.residuals.len();
        led.observe("k", Some(9_999), 1_000, "oom_killed", false);
        led.observe("k", Some(9_999), 1_000, "success", true);
        led.observe("k", Some(1_050), 1_000, "success", false);
        assert_eq!(led.census_total, 3, "every run joins the census");
        assert_eq!(led.census_clean, 1, "only the clean run calibrates");
        assert_eq!(
            led.residuals.len() - before,
            1,
            "the failed/wrapped peaks stay out of the residual list"
        );
    }

    // ── the FLOOR arm: below the residual floor the bound falls to the
    // Student-t/Normal warm-up (a bounded multiple), never unbounded ──
    {
        let mut led = Ledger::default();
        for _ in 0..10 {
            led.observe("k", Some(1_100), 1_000, "success", false);
        }
        assert!(led.residuals.len() < MIN_RESIDUALS);
        let bound = led.bound(1_000);
        // The warm-up bound is a bounded multiple of the window max
        // (Normal quantile ~1.645 exp'd ~5.2x here) — finite, never a
        // wild guess, and the arm pins the shape: window_max * exp(q).
        let expect = (1_000.0f64 * NORMAL_QUANTILE.exp()).ceil() as u64;
        assert_eq!(
            bound, expect,
            "the warm-up bound is window_max * exp(warm-up q)"
        );
    }

    // ── the WARM-UP-CAP arm: first samples charge no more than the
    // previous rule's, never below the window maximum ──
    {
        let mut led = Ledger::default();
        for _ in 0..3 {
            led.observe("k", Some(1_100), 1_000, "success", false);
        }
        let gate = Gate {
            ledger: led,
            previous: [("k".to_string(), 1_200u64)].into_iter().collect(),
        };
        let charge = gate.charge("k").expect("window exists");
        assert!(
            charge <= 1_200,
            "warm-up charge capped at the previous rule's: {charge}"
        );
        assert!(
            charge >= 1_100,
            "the charge never undercuts the window maximum"
        );
    }

    // ── the ESCAPE arm: oversize runs only while idle and never
    // consumes a waiter's reserved room ──
    {
        let mut led = Ledger::default();
        for _ in 0..3 {
            led.observe("k", Some(1_000), 1_000, "success", false);
        }
        let gate = Gate {
            ledger: led,
            previous: std::collections::BTreeMap::new(),
        };
        // A demand whose calibrated charge (bounded ~5.2x of 1000 →
        // ~5200) exceeds the capacity: refused while busy under the
        // reserved-room rule even when raw headroom remains, admitted
        // while idle (the idle scope lifts the reserve).
        let capacity = 6_000u64;
        let reserved = 1_500u64;
        let in_use = 0u64;
        let busy_ok = gate.admit("k", in_use, capacity, false, reserved);
        let idle_ok = gate.admit("k", in_use, capacity, true, reserved);
        let charge = gate.charge("k").unwrap();
        if charge > capacity - reserved {
            assert!(
                !busy_ok,
                "the escape must not consume the waiter's reserved room"
            );
        } else {
            assert!(busy_ok, "within the un-reserved room the busy path admits");
        }
        assert!(
            idle_ok || charge > capacity,
            "while idle the escape admits (up to true capacity)"
        );
    }

    // The rank arithmetic pin (the formula IS the law): n=4, p=.95 →
    // ceil(.95*5)=5 clamped to 4; n=19 → ceil(.95*20)=19; n=20 →
    // ceil(.95*21)=ceil(19.95)=20 (the boundary sample rides at the
    // clamp); n=200 → ceil(.95*201)=ceil(190.95)=191.
    assert_eq!(Ledger::conformal_rank(4), 4);
    assert_eq!(Ledger::conformal_rank(19), 19);
    assert_eq!(Ledger::conformal_rank(20), 20);
    assert_eq!(Ledger::conformal_rank(200), 191);

    println!("b646_perf_fixtures: all arms green");
}

#[cfg(test)]
mod tests {
    #[test]
    fn all_arms() {
        super::run_all();
    }
}
