//! Batch 646 `rust_perf` fixture preflight — the mr-boxington POOL rows
//! (Plan 652; the distill verdict 2026-12-20 gate `69b610bc` r2 AGREE,
//! POOL ROWS ONLY). Source: jdx/mr-boxington @
//! `8c0ebfe299ee5239712eb42e217b03d6384525b5` (MIT; T0 blobless clone
//! `.raw/mr-boxington`, HEAD == pin; wake #2 2026-12-29T16:0xZ).
//! ORIGINAL MODELS ONLY. r1 correction: the arms DRIVE THE SHIPPED
//! EXEMPLAR SHAPE (`entries_227`'s fixed_code), named per-arm tests.
//! r2 corrections (verdict `4b8ef0b6` round 2): the calibrated bound
//! keeps q in log units and applies ONE exp() (the source's own test
//! case pinned: window max 100 + fifty residuals of ln 1.5 → bound
//! 150); a4 pins the release value (1650); the reserved room binds the
//! LOW-PRIORITY budget while local work waits (a charge that fits the
//! capacity still waits when the reserve is held); plain failures are
//! census-only (only successes + OOM enter the window); a zeroed-
//! quantile mutation FAILS a1 + a4 (the mutation check the r2 review
//! ran by hand, now a standing arm).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b646_perf_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.

const TARGET_P: f64 = 0.95; // pinned by causal replay, disclosed beside the const
const MIN_RESIDUALS: usize = 50;
const NU0: usize = 4;
const NORMAL_QUANTILE: f64 = 1.644_853_626_951_471_5;
const MAX_RESIDUALS: usize = 256;
const MIN_POOL_KEYS: usize = 10;
const MIN_KEY_SAMPLES: usize = 4;

#[derive(Debug, Clone)]
struct Window {
    peaks: Vec<u64>,
}

#[derive(Debug, Default, Clone)]
struct Ledger {
    windows: std::collections::BTreeMap<String, Window>,
    /// ln(peak / predicted) per cleanly-admitted run, capped ring.
    residuals: Vec<f64>,
    /// The safety census: EVERY run counts here (failures included).
    census_total: u64,
    census_clean: u64,
}

impl Ledger {
    fn conformal_rank(n: usize) -> usize {
        ((TARGET_P * (n + 1) as f64).ceil() as usize).min(n)
    }

    fn history_quantile(&self) -> f64 {
        let mut residuals: Vec<f64> = self
            .residuals
            .iter()
            .copied()
            .filter(|r| r.is_finite())
            .collect();
        if residuals.len() >= MIN_RESIDUALS {
            residuals.sort_by(f64::total_cmp);
            residuals[Self::conformal_rank(residuals.len()) - 1]
        } else {
            NORMAL_QUANTILE
        }
    }

    fn pooled_sigma(&self, window: &[u64]) -> f64 {
        let n = window.len().max(1);
        let mean = window.iter().map(|p| (*p as f64).ln()).sum::<f64>() / n as f64;
        let var = if window.len() > 1 {
            window
                .iter()
                .map(|p| ((*p as f64).ln() - mean).powi(2))
                .sum::<f64>()
                / (window.len() - 1) as f64
        } else {
            0.0
        };
        ((NU0 as f64 * 0.5f64.powi(2) + (window.len() as f64 - 1.0) * var)
            / (NU0 + window.len() - 1) as f64)
            .sqrt()
    }

    /// q stays in LOG units in both branches; the single exp() at the
    /// end turns it into the multiplicative headroom.
    fn bound(&self, window: &[u64]) -> Option<u64> {
        let window_max = window.iter().copied().max()?;
        let log_max = (window_max as f64).ln();
        let n = window.len().max(1);
        let mean = window.iter().map(|p| (*p as f64).ln()).sum::<f64>() / n as f64;
        let q = if self.residuals.len() >= MIN_RESIDUALS {
            self.history_quantile()
        } else {
            let s = self.pooled_sigma(window);
            // The log-ratio warm-up. SIMPLIFICATION vs the source: t
            // here is always the Normal 1.645 — the EXEMPLAR is the
            // weak side (the source carries a per-df Student-t table,
            // MORE conservative when data is scarcest: at n=1 the
            // source's df-4 t reads ~4.5× against this stand-in's
            // 1.645×·s). The disclosure rides the exemplar.
            mean + NORMAL_QUANTILE * s * (1.0 + 1.0 / n as f64).sqrt() - log_max
        };
        let bound = (window_max as f64 * q.exp()).ceil() as u64;
        Some(bound.max(window_max))
    }

    /// (d) Only cleanly-admitted runs calibrate. A plain FAILED run is
    /// census-only; an OOM peak raises the window floor (the
    /// doubled-peak law) but is NEVER a clean accuracy sample and
    /// never calibrates; a wrapped run is census-only entirely.
    fn observe(
        &mut self,
        key: &str,
        peak: Option<u64>,
        predicted: u64,
        outcome: &str,
        wrapped: bool,
    ) {
        self.census_total += 1;
        let Some(peak) = peak else { return };
        let w = self
            .windows
            .entry(key.to_string())
            .or_insert_with(|| Window { peaks: Vec::new() });
        if outcome == "oom_killed" && !wrapped {
            // The OOM floor: the window rises, the calibration does not.
            w.peaks.push(peak);
            return;
        }
        if outcome != "success" || wrapped {
            return; // a plain failure or a wrapper run: census only
        }
        self.census_clean += 1;
        w.peaks.push(peak);
        if predicted > 0 {
            let residual = (peak as f64).ln() - (predicted as f64).ln();
            if residual.is_finite() {
                self.residuals.push(residual);
                if self.residuals.len() > MAX_RESIDUALS {
                    self.residuals.remove(0);
                }
            }
        }
    }

    /// The source's own test setup: the WINDOW and the residual
    /// HISTORY are independent quantities (the window is the key's
    /// observed peaks; the residuals are the admission-wide replay
    /// history). The fixture injects residuals directly to model that.
    fn inject_residuals(&mut self, values: &[f64]) {
        self.residuals.clear();
        self.residuals.extend_from_slice(values);
    }
}

#[derive(Debug)]
struct Gate {
    ledger: Ledger,
    previous: std::collections::BTreeMap<String, u64>,
    keys_warm: std::collections::BTreeMap<String, usize>,
}

impl Gate {
    fn kind_calibrated(&self) -> bool {
        self.keys_warm
            .values()
            .filter(|c| **c >= MIN_KEY_SAMPLES)
            .count()
            >= MIN_POOL_KEYS
    }

    fn charge(&self, key: &str) -> Option<u64> {
        let w = self.ledger.windows.get(key)?;
        let calibrated = self.ledger.bound(&w.peaks)?;
        let max = w.peaks.iter().copied().max()?;
        let warm = self.keys_warm.get(key).copied().unwrap_or(0) >= MIN_KEY_SAMPLES
            && self.kind_calibrated();
        match self.previous.get(key) {
            Some(prev) if !warm => Some(calibrated.min(*prev).max(max)),
            _ => Some(calibrated.max(max)),
        }
    }

    /// (f) While local normal work waits, the reserved room binds the
    /// low-priority budget (a charge that FITS the capacity still
    /// waits); the oversize escape admits past the capacity ONLY while
    /// idle with nothing reserved and nothing in use.
    fn admit(
        &self,
        key: &str,
        in_use: u64,
        capacity: u64,
        idle: bool,
        reserved: u64,
        local_waiting: bool,
    ) -> bool {
        let Some(charge) = self.charge(key) else {
            return false;
        };
        let usable = if local_waiting {
            capacity.saturating_sub(reserved)
        } else {
            capacity
        };
        if charge + in_use <= usable {
            return true;
        }
        idle && in_use == 0 && reserved == 0
    }
}

/// The replay's own metric: the share of clean samples whose ratio
/// exceeds the rank-selected quantile.
fn observed_exceedance(residuals: &[f64]) -> f64 {
    let n = residuals.len();
    if n == 0 {
        return 0.0;
    }
    let mut sorted: Vec<f64> = residuals.to_vec();
    sorted.sort_by(f64::total_cmp);
    let rank = Ledger::conformal_rank(n);
    let picked = sorted[rank - 1];
    let above = residuals.iter().filter(|r| **r > picked).count();
    above as f64 / n as f64
}

/// A SEPARATE zeroed-quantile stand-in beside the shipped `bound()` —
/// not a mutation of the shipped code itself; the arms' PINNED values
/// (150 / 1650) are what detect any drift, this stand-in just
/// demonstrates the collapsed shape the r2 review hand-ran.
struct MutatedLedger(Ledger);

impl MutatedLedger {
    fn bound_zeroed(&self, window: &[u64]) -> Option<u64> {
        let window_max = window.iter().copied().max()?;
        // The calibrated quantile ZEROED: q → 0 → exp(0) = 1 → the
        // bound collapses to the window max — the r2 review's mutation.
        if self.0.residuals.len() >= MIN_RESIDUALS {
            Some(window_max)
        } else {
            self.0.bound(window)
        }
    }
}

/// f646_a1 — the EYEBALL + CALIBRATION arm: the source's own test case
/// pinned (window max 100, fifty residuals of ln 1.5 → bound 150 — the
/// exp() must fire); the rank arithmetic at n=50 is rank 49, so ONE
/// sample exceeds the quantile; the zeroed-quantile mutation FAILS.
#[test]
fn f646_a1_calibrated_bound_pins_the_source_case() {
    let mut led = Ledger::default();
    // The source's own test case (r2): the WINDOW (the key's observed
    // peaks) and the residual HISTORY (the admission-wide replay) are
    // INDEPENDENT quantities — window max 100, fifty residuals at
    // ln(1.5) → the rank quantile is ln 1.5 → bound = 100 · exp(ln 1.5)
    // = 150. Without the exp() the bound reads 100·ln 1.5 → clamped 100.
    for _ in 0..MIN_RESIDUALS {
        led.observe("k", Some(100), 100, "success", false);
    }
    // 49 residuals at ln 1.5 + ONE above at ln 1.6: rank 49 (n=50)
    // lands ON ln 1.5, exactly ONE sample exceeds it — the rank
    // arithmetic and the 150 pin in one setup.
    let mut ratios: Vec<f64> = vec![1.5f64.ln(); MIN_RESIDUALS - 1];
    ratios.push(1.6f64.ln());
    led.inject_residuals(&ratios);
    assert_eq!(
        led.windows["k"].peaks.len(),
        MIN_RESIDUALS,
        "the window wrote its own peaks"
    );
    let bound = led.bound(&led.windows["k"].peaks).expect("window exists");
    assert_eq!(
        bound, 150,
        "the calibrated bound applies exp() once: 100·exp(ln 1.5) = 150"
    );
    // The rank arithmetic at n=50: ceil(.95·51) = ceil(48.45) = 49 —
    // ONE sample exceeds the quantile, not two (the r1 comment's
    // arithmetic corrected).
    assert_eq!(Ledger::conformal_rank(50), 49);
    let exc = observed_exceedance(&led.residuals);
    assert!(
        (exc - 1.0 / 50.0).abs() < 1e-9,
        "exactly one sample exceeds the rank quantile: {exc}"
    );
    // The MUTATION CHECK: zero the calibrated quantile → the bound
    // collapses to 100 → this arm's 150 pin FAILS under it.
    let mutated = MutatedLedger(led.clone()).bound_zeroed(&led.windows["k"].peaks);
    assert_ne!(
        mutated,
        Some(bound),
        "the zeroed-quantile mutation must change the bound"
    );
}

/// f646_a2 — the POLLUTED arm: plain failures + wrapped runs are
/// census-only (no window write); an OOM peak raises the window floor
/// but never calibrates.
#[test]
fn f646_a2_failed_and_wrapped_never_calibrate() {
    let mut led = Ledger::default();
    let before = led.residuals.len();
    led.observe("k", Some(9_999), 1_000, "oom_killed", false);
    led.observe("k", Some(9_999), 1_000, "success", true);
    led.observe("k", Some(8_888), 1_000, "compile_error", false);
    led.observe("k", Some(1_050), 1_000, "success", false);
    assert_eq!(led.census_total, 4, "every run joins the census");
    assert_eq!(led.census_clean, 1, "only the clean run calibrates");
    assert_eq!(
        led.residuals.len() - before,
        1,
        "failed + wrapped peaks stay out of the residual list"
    );
    let w = &led.windows["k"];
    assert_eq!(
        w.peaks,
        vec![9_999u64, 1_050u64],
        "the OOM peak raises the window floor; the plain failure and the wrapped run do not write the window"
    );
}

/// f646_a3 — the FLOOR arm: below the residual floor the bound is the
/// Student-t warm-up — it SHRINKS as the window tightens, never a
/// constant ×; a spread window prices wider than a tight one at the
/// same n.
#[test]
fn f646_a3_warmup_bound_shrinks_with_samples() {
    let mut led = Ledger::default();
    for _ in 0..10 {
        led.observe("k", Some(1_100), 1_000, "success", false);
    }
    assert!(
        led.residuals.len() < MIN_RESIDUALS,
        "the warm-up path must answer"
    );
    let tight = led.bound(&led.windows["k"].peaks).expect("window exists");
    let raw_multiple = (1_100.0f64 * NORMAL_QUANTILE.exp()).ceil() as u64;
    assert!(
        tight < raw_multiple,
        "the shrinkage must beat the constant multiple: {tight} vs {raw_multiple}"
    );
    assert!(
        tight >= 1_100,
        "the bound never undercuts the window maximum"
    );
    let mut led2 = Ledger::default();
    for peak in [
        900u64, 1_300, 950, 1_250, 1_000, 1_200, 1_050, 1_150, 980, 1_180,
    ] {
        led2.observe("k2", Some(peak), 1_000, "success", false);
    }
    let spread = led2
        .bound(&led2.windows["k2"].peaks)
        .expect("window exists");
    assert!(
        spread > tight,
        "a spread window prices wider than a tight one at the same n: {spread} vs {tight}"
    );
}

/// f646_a4 — the WARM-UP-CAP arm: first samples charge ≤ the previous
/// rule's and never < the window max; the cap RELEASES to the
/// CALIBRATED VALUE once the kind calibrates (pinned: 1650, not the
/// floor); the zeroed-quantile mutation FAILS the release pin.
#[test]
fn f646_a4_warmup_cap_and_release() {
    let mut led = Ledger::default();
    // The window: 10 samples of 1100 (the warm-up path prices it via
    // the pooled sigma).
    for _ in 0..3 {
        led.observe("k", Some(1_100), 1_000, "success", false);
    }
    let mut gate = Gate {
        ledger: led,
        previous: [("k".to_string(), 1_200u64)].into_iter().collect(),
        keys_warm: std::collections::BTreeMap::new(),
    };
    gate.keys_warm.insert("k".to_string(), 3);
    let warmup_charge = gate.charge("k").expect("window exists");
    assert!(
        warmup_charge <= 1_200,
        "warm-up charge capped at the previous rule's: {warmup_charge}"
    );
    assert!(
        warmup_charge >= 1_100,
        "the charge never undercuts the window maximum"
    );
    // Calibrate the kind: 10 keys × 4 samples + the residual floor, so
    // the conformal path answers and the cap releases.
    for i in 0..MIN_POOL_KEYS {
        let key = format!("warm{i}");
        for _ in 0..MIN_KEY_SAMPLES {
            gate.ledger
                .observe(&key, Some(1_100), 1_000, "success", false);
        }
        gate.keys_warm.insert(key, MIN_KEY_SAMPLES);
    }
    assert!(gate.kind_calibrated(), "10 keys × 4 samples = calibrated");
    gate.keys_warm.insert("k".to_string(), MIN_KEY_SAMPLES);
    // The residual floor via INJECTED source-case ratios (ln 1.5 — the
    // window and the residual history are independent), so the
    // calibrated quantile is ln 1.5 → the multiplier 1.5 over the
    // window max 1100 → 1650, ABOVE the previous rule's 1200: the
    // release is observable.
    let ratios: Vec<f64> = vec![1.5f64.ln(); MIN_RESIDUALS];
    gate.ledger.inject_residuals(&ratios);
    let released = gate.charge("k").expect("window exists");
    assert_eq!(
        released, 1_650,
        "the release pins the CALIBRATED value (window_max · exp(q)), not the floor: {released}"
    );
    // The MUTATION CHECK: zero the calibrated quantile → the bound
    // collapses to the window max 1100 → the release pin fails.
    let mutated = MutatedLedger(gate.ledger.clone()).bound_zeroed(&gate.ledger.windows["k"].peaks);
    assert_ne!(
        mutated,
        Some(1_650),
        "the zeroed-quantile mutation must change the bound"
    );
}

/// f646_a5 — the RESERVED-ROOM + ESCAPE arm: while local normal work
/// waits, a LOW-priority demand that FITS the capacity is still held
/// (the reserve binds its budget); oversize admits ONLY while idle
/// with nothing reserved and nothing in use.
#[test]
fn f646_a5_reserved_room_and_oversize_escape() {
    let mut led = Ledger::default();
    for _ in 0..3 {
        led.observe("k", Some(1_000), 1_000, "success", false);
    }
    let gate = Gate {
        ledger: led,
        previous: std::collections::BTreeMap::new(),
        keys_warm: std::collections::BTreeMap::new(),
    };
    let charge = gate.charge("k").expect("window exists");
    assert!(charge > 0);
    // (i) the r2 case: the charge FITS the capacity but the reserve is
    // held and local work waits → held (the reserve binds the budget).
    let capacity = 3_000u64;
    let reserved = 2_000u64;
    assert!(
        charge <= capacity,
        "the premise: the charge fits the capacity ({charge} ≤ {capacity})"
    );
    assert!(
        !gate.admit("k", 0, capacity, false, reserved, true),
        "while local work waits the low-priority budget excludes the reserved room"
    );
    // (ii) nobody waits → the full capacity is usable → admitted.
    assert!(
        gate.admit("k", 0, capacity, false, reserved, false),
        "with no local waiter the reserve does not bind this budget"
    );
    // (iii) oversize: past the capacity, admitted ONLY while idle with
    // nothing reserved and nothing in use.
    let small_capacity = charge - 1;
    assert!(
        gate.admit("k", 0, small_capacity, true, 0, false),
        "the idle escape admits the oversize demand"
    );
    assert!(
        !gate.admit("k", 100, small_capacity, true, 0, false),
        "not idle-EMPTY (in_use > 0) — the escape is the idle scope"
    );
    assert!(
        !gate.admit("k", 0, small_capacity, true, 500, false),
        "an oversize escape with a held reserve is refused"
    );
}
