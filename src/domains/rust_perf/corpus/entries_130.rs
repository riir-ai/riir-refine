//! Batch 462 — the vLLM KV-offload distill pool, Batch 2 (Plan 445;
//! Research 478; the delegated-verdict AGREE round 1 session
//! `88118368-86da-4d22-b0cd-a6a0b33ca909` recorded the YES B+ verdict and
//! gated this authoring batch). SEVEN rules, ``entries_130``, the
//! backpressure trio + the async-generation family, all from ONE source:
//!
//! vllm-project/vllm @ `a43016526` (the LIVE tip at the T0 re-clone
//! 2026-12-07 — drift check vs the verdict pin
//! `a43016526df7be761f82ed02cb6a0cfaf0d52264`: IDENTICAL, the tip has not
//! moved; blobless clone, all five staged lead commits resolve:
//! `b5d252b`/`cc5f57a`/`1b7ddf0`/`22573dc`/`b6fc215`; every quote
//! byte-verified at the pin; Apache-2.0).
//!
//! R1 `failure-pressure-ema-injection-probe-store-recovery` (caching)
//! R2 `proportional-drop-accumulator-fractional-carry` (caching)
//! R3 `idle-decay-half-life-lazy-on-read` (caching)
//! R4 `store-supersedes-pending-probe-failed-load-marks-resolved-only`
//!    (concurrency)
//! R5 `generation-token-invalidates-stale-async-results` (concurrency,
//!    composes `entries_109`'s `epoch-guarded-selection-identity`)
//! R6 `lookup-pending-deadline-force-miss-fall-forward` (concurrency)
//! R7 `ack-only-after-writes-cannot-land` (concurrency, composes the
//!    landed `never-release-inflight-write-handle` — `entries_129` R1)
//!
//! The backpressure trio reads one file (`tiering/backpressure.py`); the
//! async-generation family reads `v1/kv_offload/async_lookup.py` (R4-R5)
//! and the p2p session (R6: `tiering/p2p/session/server.py`; R7:
//! `session.py` + `server.py` + `p2p/data/base.py`). R7's never-force-
//! release clause is `entries_129` R1's law AT THIS SOURCE — compose,
//! cited in-rule, never merged.
//!
//! T0b pinning-test reads (the unread test LOC gate — read BEFORE
//! authoring): `test_failed_stores_activate_pressure`, `test_failures_ignored_without_threshold` + `test_success_resets_failure_streak`, `test_failure_pressure_drops_all_stores`, `test_failure_pressure_decays_before_warmup` + `test_probe_after_decay`
//! (R1), `test_drop_count_tracks_rate` + `test_drop_count_tracks_changing_rates`, `test_fractional_state_survives_healthy_endpoints_and_metrics`, `test_no_drop_at_exactly_high_water` + `test_full_drop_at_severe_pressure`, `test_throttled_reset_restarts_decisions` (R2),
//! `test_ema_decays_while_under_pressure`, `test_ema_stays_pressured_if_not_enough_decay`, `test_no_decay_before_warmup` + `test_no_decay_applied_during_new_sample`, `test_reset_clears_last_update` (R3),
//! `test_mark_miss_flips_cached_verdict_without_reprobing`, `test_mark_miss_skips_newer_unresolved_probe`, `test_mark_present_handles_mixed_phases`, `test_store_drops_orphaned_in_flight_state` (R4),
//! `test_stale_result_ignored_after_cleanup_and_key_reuse`, `test_enqueue_once_invariant_enforced` (R5),
//! `test_sessions.py` the HIT_PENDING-deadline force-MISS arm ("A
//! `HIT_PENDING` key that stays pending past the batch `deadline` is
//! force-MISS and never pinned; the deferred aggregate response fires
//! with hits=[False]") (R6), `test_ack_withheld_until_registration_completes`, `test_failed_registration_rejects_peer`, `test_pending_registration_is_pending_work`, `test_abort_fetch_defers_ack_when_cancel_pending`, `test_abort_fetch_acks_after_drain`, `test_abort_fetch_never_force_cancels_after_timeout`, `test_abort_acks_after_late_terminal_without_transfer_done` (R7).
//!
//! NO benchable rule this batch (the GOAT-lead benchable set is Batch
//! 3's per the plan) — all seven are suggestion-only
//! NotBenchable-by-domain (admission-policy/liveness/correctness win
//! metrics — the dial9/Batch-136 annotation class). ALL carry full
//! `context_notes`.
//!
//! Fixture arms EMBEDDED in `fixed_code` AND the standalone preflight
//! `fixtures/b462_perf_fixtures.rs` executed BEFORE entry (debug AND
//! -O, zero warnings; the gate caught four authoring defects en route —
//! the decay arithmetic vs the source's own ~6.6 s docstring, the
//! co-flushed probe pair, the forged-stale drop count, the
//! resolved-entry orphan shape — all fixed to the honest model).
//! NOTHING INVENTED — every quote read at the clone at the pin
//! (`.raw/vllm`).
use crate::domains::rust_perf::PerfRule;

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn b462_rules() -> Vec<PerfRule> {
    vec![
        // ── R1 — the failure-pressure injection + probe-store loop. ────
        PerfRule {
            rule_id: "failure-pressure-ema-injection-probe-store-recovery".to_string(),
            name: "a storage tier whose stores FAIL has no completions to update its pressure EMA, so a latency-only detector never learns the tier died — after N consecutive failures the detector INJECTS pressure (the EMA raised to a fixed multiple of the high watermark, enough that a proportional policy drops every store), and recovery is by PROBE: idle decay clears the injected pressure, one probe store is admitted, a FAILED probe re-enters pressure at once (the failure streak resets only on a successful completion), and a successful probe lets the EMA recover organically; failure-induced pressure is carved out of the warmup gate so a tier that never succeeded stays probeable".to_string(),
            category: "caching".to_string(),
            buggy_code: r#"// The detector reads only store-completion latency. A tier whose
// stores fail fast (ENOSPC on a full filesystem) produces NO
// completions: the EMA never moves, `is_under_pressure` stays false,
// and every store is submitted into the failing tier forever — the
// retry loop burns the request path against a dead disk.
#![allow(dead_code)]

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Health {
    Ok,
    Full, // ENOSPC-class: every store fails
}

struct Detector {
    ema: f64,
    high: f64,
    completions: usize,
}

struct Tier {
    health: Health,
    detector: Detector,
    submitted: usize,
}

impl Tier {
    fn store(&mut self) -> bool {
        if self.detector.ema > self.detector.high {
            return false; // the only pressure signal is latency
        }
        self.submitted += 1;
        match self.health {
            Health::Ok => {
                self.detector.completions += 1;
                true
            }
            // THE DEFECT: the failure is not observed as pressure —
            // nothing updates, the next store is submitted too.
            Health::Full => false,
        }
    }
}
"#.to_string(),
            fixed_code: r#"// THE LAW: failures ARE pressure. A consecutive-failure threshold
// arms injection: ema = max(ema, high * FAILURE_EMA_FACTOR) — the
// factor (4x here) is chosen so the PROPORTIONAL policy's
// min(1, overshoot/ramp) saturates at rate 1 and drops every store.
// Recovery is by probe: idle decay (R3's law) clears the injected EMA
// while no stores run, `is_under_pressure` flips false, ONE probe
// store goes; a failed probe re-injects at once (the streak resets
// only on a successful completion); a successful probe resets the
// streak and the EMA recovers organically. Failure-induced pressure
// decays during warmup (`failure_tripped` is the carve-out), and a
// tier with no threshold ignores failures entirely.
#![allow(dead_code)]

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Health {
    Ok,
    Full, // ENOSPC-class: every store fails
}

struct Detector {
    ema: f64,
    high: f64,
    low: f64,
    completions: usize,
    under_pressure: bool,
    consecutive_failures: usize,
    failure_tripped: bool,
    failure_threshold: Option<usize>,
    failure_ema_factor: f64,
    decay_half_life_s: f64,
    last_update: f64,
}

impl Detector {
    const FAILURE_EMA_FACTOR: f64 = 4.0;

    /// The idle-decay read (R3's law, inlined here for the probe loop).
    fn is_under_pressure(&mut self, now: f64) -> bool {
        if self.under_pressure
            && (self.completions >= 10 || self.failure_tripped)
        {
            let dt = now - self.last_update;
            if dt > 0.0 && self.decay_half_life_s > 0.0 {
                self.ema *= 0.5f64.powf(dt / self.decay_half_life_s);
                self.last_update = now;
            }
            if self.ema < self.low {
                self.under_pressure = false;
                self.failure_tripped = false;
            }
        }
        self.under_pressure
    }

    /// THE INJECTION: the threshold arms; the factor saturates the
    /// proportional band; the warmup carve-out keeps the tier probeable.
    fn on_store_failed(&mut self, now: f64) {
        let Some(threshold) = self.failure_threshold else {
            return; // no threshold: failures are not tier health
        };
        self.consecutive_failures += 1;
        if self.consecutive_failures < threshold {
            return;
        }
        self.ema = (self.ema).max(self.high * Self::FAILURE_EMA_FACTOR);
        self.last_update = now;
        self.under_pressure = true;
        self.failure_tripped = true;
    }

    fn on_store_completed(&mut self, now: f64, s_per_mib: f64) {
        self.consecutive_failures = 0; // ONLY a success resets the streak
        self.completions += 1;
        if self.completions > 10 {
            self.ema = 0.15 * s_per_mib + 0.85 * self.ema;
            self.last_update = now;
            if self.ema > self.high {
                self.under_pressure = true;
            } else if self.ema < self.low {
                self.under_pressure = false;
                self.failure_tripped = false;
            }
        }
    }
}

struct Tier {
    health: Health,
    detector: Detector,
    submitted: usize,
}

impl Tier {
    fn store(&mut self, now: f64) -> bool {
        if self.detector.is_under_pressure(now) {
            return false;
        }
        self.submitted += 1;
        match self.health {
            Health::Ok => {
                self.detector.on_store_completed(now, 0.0001);
                true
            }
            // THE LAW: the failure feeds the detector.
            Health::Full => {
                self.detector.on_store_failed(now);
                false
            }
        }
    }
}

#[test]
fn failures_arm_pressure_and_drop_every_store() {
    let d = Detector {
        ema: 0.0,
        high: 0.005,
        low: 0.001,
        completions: 20,
        under_pressure: false,
        consecutive_failures: 0,
        failure_tripped: false,
        failure_threshold: Some(3),
        failure_ema_factor: 4.0,
        decay_half_life_s: 0.0, // no decay: the drop must be total
        last_update: 0.0,
    };
    let mut tier = Tier { health: Health::Full, detector: d, submitted: 0 };
    // Under the threshold nothing trips.
    for _ in 0..2 {
        assert!(!tier.store(0.0), "the store is submitted below threshold");
    }
    // The arming failure: pressure + drops-all (4x high over ramp 2
    // saturates the proportional band at rate 1).
    assert!(!tier.store(0.0));
    assert!(tier.detector.under_pressure);
    for _ in 0..10 {
        assert!(!tier.store(0.0), "injected pressure drops every store");
    }
    assert_eq!(tier.submitted, 3, "only the threshold arming submitted");
}

#[test]
fn the_probe_loop_recovers_or_re_arms() {
    let d = Detector {
        ema: 0.0,
        high: 0.005,
        low: 0.001,
        completions: 20,
        under_pressure: false,
        consecutive_failures: 0,
        failure_tripped: false,
        failure_threshold: Some(3),
        failure_ema_factor: 4.0,
        decay_half_life_s: 2.0,
        last_update: 0.0,
    };
    let mut tier = Tier { health: Health::Full, detector: d, submitted: 0 };
    for _ in 0..3 {
        tier.store(0.0);
    }
    assert!(tier.detector.is_under_pressure(0.0));
    // 60 s of silence at half-life 2: 4x/2^30 ≈ 0 < low → the probe.
    assert!(!tier.detector.is_under_pressure(60.0));
    tier.health = Health::Ok;
    assert!(tier.store(60.0), "the probe store goes");
    assert_eq!(tier.detector.consecutive_failures, 0, "the success resets");
    // A later lone failure stays under threshold: no re-trip. (store()
    // returns the store's SUCCESS — health Full fails the store — so
    // the submission is asserted via the counter.)
    tier.health = Health::Full;
    let submitted_before = tier.submitted;
    assert!(!tier.store(61.0), "the store itself fails (Full)");
    assert_eq!(
        tier.submitted,
        submitted_before + 1,
        "one failure under a reset streak still SUBMITS"
    );
    assert!(!tier.detector.is_under_pressure(61.0));
    // And the failed-probe re-arm: with the streak armed again, the
    // next failure re-injects at once.
    tier.detector.consecutive_failures = 2;
    tier.store(62.0);
    assert!(tier.detector.is_under_pressure(62.0), "the failed probe re-arms");
}

#[test]
fn failure_pressure_decays_during_warmup_and_none_ignores_failures() {
    // A tier that never succeeds never finishes warmup: its pressure
    // must still decay so it gets probed again.
    let mut d = Detector {
        ema: 0.0,
        high: 0.005,
        low: 0.001,
        completions: 0,
        under_pressure: false,
        consecutive_failures: 0,
        failure_tripped: false,
        failure_threshold: Some(3),
        failure_ema_factor: 4.0,
        decay_half_life_s: 2.0,
        last_update: 0.0,
    };
    for t in [0.0, 1.0, 2.0] {
        d.on_store_failed(t);
    }
    assert!(d.is_under_pressure(2.0));
    assert!(!d.is_under_pressure(200.0), "the warmup tier still decays");
    // No threshold: failures ignored entirely.
    let mut d = Detector {
        ema: 0.0,
        high: 0.005,
        low: 0.001,
        completions: 20,
        under_pressure: false,
        consecutive_failures: 0,
        failure_tripped: false,
        failure_threshold: None,
        failure_ema_factor: 4.0,
        decay_half_life_s: 2.0,
        last_update: 0.0,
    };
    for t in 0..10 {
        d.on_store_failed(t as f64);
    }
    assert!(!d.is_under_pressure(10.0), "failures without a threshold are ignored");
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (admission-policy/liveness class — the defect is a request path burning stores into a dead tier forever, never a latency; the dial9/Batch-136 annotation class). SOURCE: vllm-project/vllm @ a43016526 (the LIVE tip at the T0 re-clone 2026-12-07; drift check vs the verdict pin a43016526df7be761f82ed02cb6a0cfaf0d52264: IDENTICAL; Apache-2.0). THE LAW, verbatim at the pin (vllm/v1/kv_offload/tiering/backpressure.py on_store_failed docstring): 'Enter pressure after `failure_threshold` consecutive failures. Idle decay then lets probe stores through: a failed probe re-enters pressure at once, and a successful one resets the failure streak.' + the _FAILURE_EMA_FACTOR comment: 'Failure-induced pressure raises the EMA to this multiple of the high water mark, enough for ThrottledDropPolicy (ramp_factor=2.0) to drop every store until idle decay lets a probe store through.' + the threshold comment: 'Consecutive failed stores that put a storage tier under pressure (e.g. ENOSPC/EDQUOT on a full filesystem). Not applied to tiers such as p2p, whose store failures are per-request rather than tier health.' + the warmup carve-out (is_under_pressure): 'self._completions >= self._warmup_completions or self._failure_tripped' with the field comment 'Failure-induced pressure can start before warmup completes, so it must be allowed to decay during warmup.' THE ATOM: completion-latency detectors are BLIND to the failing-fast tier (no completions = no signal) — failure COUNT is the second channel, and injection + probe is the recovery loop: inject at a factor that saturates the proportional policy, let idle decay open one probe slot, treat the failed probe as evidence (re-arm) and the successful probe as recovery (streak reset). The streak resets ONLY on a completed store. RUST SHAPE: on_store_failed (threshold + inject + trip) beside on_store_completed (streak reset + organic blend), is_under_pressure carrying the warmup-or-failure-tripped decay gate; the p2p exclusion is the two-regime boundary (per-request failures are not tier health). REGIME: storage tiers/pools admitted by a health or latency signal (disks, object stores, caches, connection pools, worker queues) where the failure mode produces no success samples. ANTI-REGIMES: per-request failure semantics (p2p-class — route the retry, do not condemn the tier); detectors fed by an external health probe (the failure channel is redundant); tiers whose failures are self-healing within one retry. DEDUP (live greps at HEAD 2026-12-07, 3+ vocabularies, rust_perf + kernel_opt + sec): the failure-pressure injection axis has 0 owners ('consecutive.*failure|failure_threshold|ENOSPC' hits are the throughput-loop + wire-protocol families, read, distinct; 'probe.*store|pressure' hits are gpu_01/02 Metal memory pressure — hardware memory pressure, a different domain; sec 'probe' hits are probe evidence/instrumentation words) — the nearest neighbours are all different planes: entries_62's EMA decay 0.995 is a FIT-weight decay in an online cost regression (no pressure state, no injection, no probe), gpu_155's 'ramp' is the readahead grow ladder, entries_45's progress-event is a two-writer liveness handoff; the research's own dedup evidence named probe-store/drop-accumulator CLEAN (sole hit gpu_155's 'ramp' word). T0b PINNING TESTS (read before authoring): tests/v1/kv_offload/tiering/test_backpressure.py — test_failed_stores_activate_pressure ('A tier whose stores fail fast is put under pressure, so later stores are dropped instead of being submitted to it'; the healthy streak reset — 'A healthy tier that starts failing must not keep bypassing the policy'), test_failures_ignored_without_threshold (threshold None: 10 failures, is_under_pressure False + is_healthy True), test_success_resets_failure_streak ((T-1) failures + success + (T-1) failures → never trips), test_failure_pressure_drops_all_stores (threshold 1 + decay 0 → should_store False ×20 — the saturation arm), test_failure_pressure_decays_before_warmup ('A tier that never succeeds never finishes warmup; its pressure must still decay so it gets probed again'), test_probe_after_decay (parametrized both arms: the failed probe re-enters pressure at once; the successful probe keeps pressure off through one more failure). UPSTREAM: present at the pin — the source's own landed decision, decision content only, never a PR. Fixture: b462_perf_fixtures.rs f462_r1a-r1c (the threshold arming + drops-all, the probe loop both arms, the gates). Plan 445 (the vLLM KV-offload distill pool, Batch 2 — backpressure trio + async-generation family) / Research 478. Batch 462.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R2 — the proportional band + the fractional carry. ──────────
        PerfRule {
            rule_id: "proportional-drop-accumulator-fractional-carry".to_string(),
            name: "a throttling gate that answers admit/drop per decision realizes a fractional drop rate with a DETERMINISTIC ACCUMULATOR, never sampling: rate = min(1, overshoot/ramp) where overshoot = (ema - high)/high; each fractional decision adds the rate and drops when the accumulator reaches one, carrying the remainder into the next decision — so the realized drop count tracks the target rate within one decision over any window; the carried fraction is POLICY STATE distinct from the drop counter: it survives healthy fast-paths, metric pops and pressure ends (untouched at rate 0 and rate 1), and only reset clears it".to_string(),
            category: "caching".to_string(),
            buggy_code: r#"// Two classic defects beside the accumulator:
// 1. The rate is applied by SAMPLING (rand below rate) — the realized
//    count drifts O(sqrt(N)) from the target and the sequence is
//    unreproducible across runs.
// 2. The carry lives in the METRIC counter — the pop-and-reset
//    metrics path (and the healthy fast-path bypass) silently clears
//    the fraction, and the drop count drifts by the discarded part.
#![allow(dead_code)]

struct Gate {
    high: f64,
    ema: f64,
    ramp_factor: f64,
    /// THE DEFECT: the fraction rides the REPORTED counter.
    stores_dropped: f64,
    rng_state: u64,
}

impl Gate {
    fn should_store(&mut self, under_pressure: bool) -> bool {
        if !under_pressure {
            return true;
        }
        let overshoot = (self.ema - self.high).max(0.0) / self.high;
        let drop_rate = (overshoot / self.ramp_factor).min(1.0);
        // sampled: xorshift as the stand-in coin
        self.rng_state ^= self.rng_state << 13;
        self.rng_state ^= self.rng_state >> 7;
        self.rng_state ^= self.rng_state << 17;
        let coin = (self.rng_state >> 11) as f64 / (1u64 << 53) as f64;
        if coin < drop_rate {
            self.stores_dropped += 1.0; // the fraction is conflated with the metric
            return false;
        }
        true
    }

    /// The metrics pop-and-reset — THE LEAK: it clears the carry.
    fn pop_metrics(&mut self) -> f64 {
        let n = self.stores_dropped;
        self.stores_dropped = 0.0;
        n
    }
}
"#.to_string(),
            fixed_code: r#"// THE LAW: the accumulator is policy state, separate from the drop
// counter. The rate is computed from severity; a fractional rate is
// realized by adding it to the accumulator and dropping when the
// accumulator reaches one, subtracting one and carrying the remainder.
// Rate 0 and rate 1 bypass the accumulator entirely (it is only ever
// touched in the fractional band), so the healthy fast-path, the
// metric pop and a pressure end never disturb the carry. The count
// tracks the cumulative target within one decision, deterministically.
#![allow(dead_code)]

struct Gate {
    high: f64,
    ema: f64,
    ramp_factor: f64,
    /// THE CARRY: policy state, cleared only by reset.
    drop_accumulator: f64,
    /// The reported metric (pop-and-reset semantics) — never the carry.
    stores_dropped: usize,
}

impl Gate {
    fn should_store(&mut self, under_pressure: bool) -> bool {
        if !under_pressure {
            return true; // the accumulator untouched while healthy
        }
        if self.high <= 0.0 {
            return false;
        }
        let overshoot = (self.ema - self.high).max(0.0) / self.high;
        let drop_rate = (overshoot / self.ramp_factor).min(1.0);
        if drop_rate <= 0.0 {
            return true; // at/below the watermark: untouched
        }
        if drop_rate >= 1.0 {
            return false; // saturated: untouched
        }
        self.drop_accumulator += drop_rate;
        if self.drop_accumulator >= 1.0 {
            self.drop_accumulator -= 1.0;
            self.stores_dropped += 1;
            return false;
        }
        true
    }

    fn pop_metrics(&mut self) -> usize {
        let n = self.stores_dropped;
        self.stores_dropped = 0; // the carry is NOT here
        n
    }

    /// The cache-reset path — the only thing that clears the carry.
    fn reset(&mut self) {
        self.drop_accumulator = 0.0;
        self.stores_dropped = 0;
    }
}

#[test]
fn the_proportional_band() {
    let high = 100.0_f64;
    let mut g = Gate { high, ema: high, ramp_factor: 2.0, drop_accumulator: 0.0, stores_dropped: 0 };
    for _ in 0..20 {
        assert!(g.should_store(true), "at exactly the watermark: no drop");
    }
    assert_eq!(g.drop_accumulator, 0.0, "untouched at rate 0");
    // 2x: overshoot 1, ramp 2 → rate 0.5 → the decisions alternate.
    g.ema = 2.0 * high;
    let outcomes: Vec<bool> = (0..6).map(|_| g.should_store(true)).collect();
    assert_eq!(outcomes, vec![true, false, true, false, true, false]);
    // 4x: overshoot 3, rate 1 → all drop, accumulator untouched.
    g.ema = 4.0 * high;
    for _ in 0..20 {
        assert!(!g.should_store(true));
    }
    assert_eq!(g.drop_accumulator, 0.0, "untouched at rate 1");
    // Healthy: admit, untouched.
    assert!(g.should_store(false));
    assert_eq!(g.drop_accumulator, 0.0);
}

#[test]
fn the_carry_tracks_the_rate_within_one() {
    let high = 100.0_f64;
    let mut g = Gate { high, ema: high, ramp_factor: 2.0, drop_accumulator: 0.0, stores_dropped: 0 };
    let rates = [0.25_f64, 0.25, 0.25, 0.25, 0.25, 0.25, 0.25, 0.75, 0.75, 0.1, 0.1, 0.1];
    let mut drops = 0_usize;
    let mut expected = 0.0_f64;
    for (i, rate) in rates.iter().enumerate() {
        g.ema = high * (1.0 + 2.0 * rate); // ema = high*(1+2r) gives rate r
        if !g.should_store(true) {
            drops += 1;
        }
        expected += rate;
        let err = (drops as f64 - expected).abs();
        assert!(err <= 1.0 + 1e-9, "decision {i}: drift {err} over the target");
    }
}

#[test]
fn the_carry_survives_healthy_endpoints_and_metric_pops() {
    let high = 100.0_f64;
    // Rate 0.75: the first decision carries 0.75 and admits.
    let mut g = Gate { high, ema: high * 2.5, ramp_factor: 2.0, drop_accumulator: 0.0, stores_dropped: 0 };
    assert!(g.should_store(true));
    assert!((g.drop_accumulator - 0.75).abs() < 1e-12);
    // The metric pop is NOT a policy reset.
    assert_eq!(g.pop_metrics(), 0);
    assert!((g.drop_accumulator - 0.75).abs() < 1e-12, "the carry survives the pop");
    // A healthy endpoint leaves it; the next fractional decision
    // consumes it: 0.75 + 0.75 = 1.5 → drop, carry 0.5.
    assert!(g.should_store(false));
    assert!(!g.should_store(true));
    assert!((g.drop_accumulator - 0.5).abs() < 1e-12);
    // Rate 0 (back at the watermark): admit, carry untouched.
    g.ema = high;
    assert!(g.should_store(true));
    assert!((g.drop_accumulator - 0.5).abs() < 1e-12);
    // Rate 0.75 again: 0.5 + 0.75 → drop, carry 0.25.
    g.ema = high * 2.5;
    assert!(!g.should_store(true));
    assert!((g.drop_accumulator - 0.25).abs() < 1e-12);
    // Reset is the only clearer.
    g.reset();
    assert!(g.should_store(true), "after reset the first fractional decision admits");
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (admission-policy class — the win metric is drop-count fidelity to the severity signal, an admission outcome no latency-alloc validator hosts; the dial9/Batch-136 annotation class). SOURCE: vllm-project/vllm @ a43016526 (the LIVE tip at the T0 re-clone 2026-12-07, IDENTICAL to the verdict pin; Apache-2.0). THE LAW, verbatim at the pin (vllm/v1/kv_offload/tiering/backpressure.py ThrottledDropPolicy docstring): 'Instead of dropping all stores when pressure is detected, the drop rate scales with how far the EMA exceeds the high watermark:: overshoot = (ema - high_water) / high_water; drop_rate = min(1.0, overshoot / ramp_factor). With the default `ramp_factor=2.0`, stores ramp from 0% drop at the high watermark to 100% drop at 3x the high watermark. This keeps secondary tiers populated under moderate pressure, reducing cache misses (and therefore recomputation / ITL regression) while still protecting TTFT under severe congestion. Accumulate `drop_rate` across store decisions. When the accumulator reaches one, drop the store and subtract one from the accumulator, carrying the remaining fraction into the next decision.' THE ATOMS: (a) the RATE is severity-scaled, not binary — moderate pressure keeps the secondary tier partially populated (fewer misses/recomputations) while severe congestion still protects the front; (b) the REALIZATION is deterministic — an accumulator that carries the fractional remainder makes the realized count track the cumulative target within one decision forever, no RNG, replay-stable; (c) the accumulator is POLICY STATE distinct from the drop counter — it is untouched at rate 0 and rate 1 (the band edges bypass it) and untouched while healthy, so the healthy fast-path and the pop-and-reset metrics never disturb the carry; only reset clears it (the source's reset overrides super().reset() to zero it explicitly). RUST SHAPE: decide(under_pressure) → the band edges early-return, the fractional band adds/carries; pop_metrics separate; reset clears both. REGIME: any admit/drop or throttle/forward gate driven by a severity signal (cache-tier admission, rate limizers, load sheds, sampling gates) where the realized rate must match the configured rate. ANTI-REGIMES: gates whose decision is genuinely probabilistic by contract (a sampled trace profile wants randomness — this law is for drop POLICY); single-shot decisions with no stream to track a rate over (a one-off refusal has no carry); binary policies (the band collapsed to always/never — the accumulator is dead weight). DEDUP (live greps at HEAD 2026-12-07, 3+ vocabularies): 'drop_rate|drop rate|fractional carry|drop_accumulator|drop accumulator' — ZERO hits across rust_perf + kernel_opt + sec (the research's own dedup evidence named probe-store/drop-accumulator CLEAN with the sole 'ramp' hit at gpu_155's readahead ladder, read, distinct); 'throttle' hits are the cooldown/eviction families (different mechanism — those gate WHEN, this gates the RATE); the fractional-realization genus has no owner (the sampling-avoidance half is novel beside entries_94's calibration-probe rule, which is a measurement-posture law, not an admission realizability law). T0b PINNING TESTS (read before authoring): tests/v1/kv_offload/tiering/test_backpressure.py — test_no_drop_when_not_under_pressure, test_no_drop_at_exactly_high_water, test_partial_drop_at_moderate_pressure (2x: 'some stores should be allowed' AND 'some stores should be dropped'), test_full_drop_at_severe_pressure (4x: ×20 False), test_drop_rate_increases_with_severity (monotone across 1.5/2.0/2.5/3.5), test_drop_count_tracks_rate (parametrized 0.0/0.4/0.75/1.0: 'After each decision, the drop count is within one store of the target' — abs(drops − expected) ≤ 1.0), test_drop_count_tracks_changing_rates ('Dropped stores track the cumulative expected count as rates change'), test_fractional_state_survives_healthy_endpoints_and_metrics ('Preserve the accumulated fraction until it contributes to a later drop' — the pop + the healthy fast-path + the pressure end all leave it; the final arms replay the carry arithmetic exactly), test_throttled_reset_restarts_decisions. UPSTREAM: present at the pin. Fixture: b462_perf_fixtures.rs f462_r2a-r2c (the proportional band, the within-one tracking, the carry survival). Plan 445 / Research 478. Batch 462.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R3 — idle decay, lazy on read. ─────────────────────────────
        PerfRule {
            rule_id: "idle-decay-half-life-lazy-on-read".to_string(),
            name: "pressure state that recovers by decay computes the decay LAZILY at the pressure read — ema *= 0.5^(dt/half_life) with the anchor timestamp advanced so repeated reads never re-decay the same silence — never on a timer thread, and never on the sample path: a fresh completion is newer information and blends against the un-decayed stale value (decaying first would dilute the new sample's weight); the decay is gated on warmup completion, a non-positive half-life disables it entirely, and reset clears the anchor".to_string(),
            category: "caching".to_string(),
            buggy_code: r#"// Two classic decay defects beside the lazy fold:
// 1. A TIMER decays the EMA on a fixed tick — a background thread,
//    wakeups for a state nobody is reading, and (worse) the decay
//    runs while a completion is in flight, so the blend can mix a
//    decayed stale value with the new sample.
// 2. The SAMPLE path applies the decay before blending — the fresh
//    observation's weight is diluted by the stale decay.
#![allow(dead_code)]

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;

pub struct Detector {
    pub ema: f64,
    pub high: f64,
    pub under_pressure: AtomicBool,
    pub last_update: f64,
}

impl Detector {
    /// THE TIMER DEFECT: decay runs off-thread on a fixed tick —
    /// racing the sample path, waking for reads nobody makes.
    pub fn spawn_decay_thread(det: Arc<Self>, stop: Arc<AtomicBool>) -> thread::JoinHandle<()> {
        thread::spawn(move || {
            while !stop.load(Ordering::Relaxed) {
                thread::sleep(std::time::Duration::from_secs(1));
                // the anchor race: this write can interleave with a
                // completion's blend on the caller thread
                if det.ema > det.high {
                    det.ema *= 0.84; // ~1 s of half-life decay, blind to dt
                }
            }
        })
    }

    /// THE BLEND DEFECT: decay folded into the sample path.
    pub fn on_completed(&mut self, now: f64, s_per_mib: f64) {
        let dt = now - self.last_update;
        if dt > 0.0 {
            self.ema *= 0.5f64.powf(dt / 2.0); // decay FIRST
        }
        self.ema = 0.15 * s_per_mib + 0.85 * self.ema;
        self.last_update = now;
    }
}
"#.to_string(),
            fixed_code: r#"// THE LAW: the decay is a LAZY READ-TIME fold. `_apply` runs only
// inside the pressure read, advances the anchor, and is skipped when
// dt <= 0 or the half-life is non-positive. The sample path blends
// DIRECTLY against the stale value — a fresh completion is newer
// information than the silence. No timer thread exists.
#![allow(dead_code)]

pub struct Detector {
    pub ema: f64,
    pub high: f64,
    pub low: f64,
    pub under_pressure: bool,
    pub completions: usize,
    pub warmup_completions: usize,
    pub half_life_s: f64,
    pub last_update: f64,
}

impl Detector {
    /// THE LAZY FOLD: at the read, anchor advanced, gated.
    fn apply_idle_decay(&mut self, now: f64) {
        let dt = now - self.last_update;
        if dt <= 0.0 || self.half_life_s <= 0.0 {
            return;
        }
        self.ema *= 0.5f64.powf(dt / self.half_life_s);
        self.last_update = now;
    }

    pub fn is_under_pressure(&mut self, now: f64) -> bool {
        if self.under_pressure && self.completions >= self.warmup_completions {
            self.apply_idle_decay(now);
            if self.ema < self.low {
                self.under_pressure = false;
            }
        }
        self.under_pressure
    }

    /// THE SAMPLE PATH: the blend against the UN-decayed stale EMA.
    pub fn on_completed(&mut self, now: f64, s_per_mib: f64) {
        self.completions += 1;
        if self.completions > self.warmup_completions {
            self.ema = 0.15 * s_per_mib + 0.85 * self.ema;
            self.last_update = now;
        }
    }
}

#[test]
fn the_lazy_fold_crosses_and_never_double_decays() {
    let high = 0.005_f64;
    let mut d = Detector {
        ema: 4.0 * high,
        high,
        low: 0.001,
        under_pressure: true,
        completions: 10,
        warmup_completions: 10,
        half_life_s: 2.0,
        last_update: 0.0,
    };
    // One half-life from 4x → 2x: still pressured.
    assert!(d.is_under_pressure(2.0));
    let once = d.ema;
    // The same instant again: dt = 0 → no re-decay.
    assert!(d.is_under_pressure(2.0));
    assert!((d.ema - once).abs() < 1e-15, "one silence decays once");
    // The anchor advanced: a later read decays only the new dt.
    assert!(d.is_under_pressure(4.0), "two half-lives: 1x, above the low water");
    // ~5.5 half-lives from 4x: cleared.
    assert!(!d.is_under_pressure(11.0));
    assert!(d.ema < d.low);
}

#[test]
fn the_sample_path_blends_against_the_stale_value() {
    let high = 0.005_f64;
    let mut d = Detector {
        ema: 2.0 * high,
        high,
        low: 0.001,
        under_pressure: true,
        completions: 10,
        warmup_completions: 10,
        half_life_s: 2.0,
        last_update: 0.0,
    };
    // Four seconds of silence, then a completion: the blend uses the
    // STALE ema — expected = alpha*0 + (1-alpha)*(2x_high).
    let stale = d.ema;
    d.on_completed(4.0, 0.0);
    let expected = 0.15 * 0.0 + 0.85 * stale;
    assert!(
        (d.ema - expected).abs() < 1e-12,
        "no decay folded into the blend"
    );
}

#[test]
fn the_gates_hold() {
    let high = 0.005_f64;
    // Before warmup: no decay at any elapsed time, EMA untouched.
    let mut d = Detector {
        ema: 2.0 * high,
        high,
        low: 0.001,
        under_pressure: true,
        completions: 0,
        warmup_completions: 10,
        half_life_s: 2.0,
        last_update: 0.0,
    };
    assert!(d.is_under_pressure(1000.0), "warmup holds");
    assert!((d.ema - 2.0 * high).abs() < 1e-12);
    // half_life <= 0 disables decay entirely.
    let mut d = Detector {
        ema: 2.0 * high,
        high,
        low: 0.001,
        under_pressure: true,
        completions: 10,
        warmup_completions: 10,
        half_life_s: 0.0,
        last_update: 0.0,
    };
    assert!(d.is_under_pressure(1000.0), "a non-positive half-life disables decay");
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (state-recovery policy class — the win metric is pressure-state correctness under silence + no timer wakeups, a policy outcome no latency-alloc validator hosts; the dial9/Batch-136 annotation class). SOURCE: vllm-project/vllm @ a43016526 (the LIVE tip at the T0 re-clone 2026-12-07, IDENTICAL to the verdict pin; Apache-2.0). THE LAW, verbatim at the pin (vllm/v1/kv_offload/tiering/backpressure.py _apply_idle_decay docstring): 'Decay the EMA toward zero based on elapsed idle time. Uses the formula `ema * 0.5^(dt / half_life)` so the EMA halves every `decay_half_life_s` seconds of silence. This lets the detector recover from pressure when no stores are attempted (and therefore no completions arrive to update the EMA organically).' + the constant comment: 'When under pressure and no completions arrive, the EMA decays toward zero so the detector can eventually recover. The half-life controls how quickly: after this many seconds of silence the EMA halves. With a 2 s half-life and high_water=0.005, an EMA frozen at 0.010 reaches low_water=0.001 in ~6.6 s.' THE ATOMS: (a) LAZY ON READ — the fold runs inside is_under_pressure() (the only place the state is consumed), the anchor timestamp advances so repeated reads never re-decay one silence; no timer thread, no wakeups, no anchor race with the sample path; (b) THE SAMPLE PATH NEVER DECAYS — the pinned test says it outright: 'on_store_completed applies the new sample directly without idle decay — decay only runs in is_under_pressure()'; the blend is against the un-decayed stale EMA so the new sample keeps its full weight; (c) THE GATES — decay only when the warmup completed (or failure-induced pressure, R1's carve-out), a non-positive half-life disables it, reset zeroes the anchor. RUST SHAPE: apply_idle_decay(&mut self, now) with the dt<=0/half-life<=0 early return; is_under_pressure(now) as the only caller on the pressure path; on_completed blending directly. REGIME: any lazy state that recovers toward a baseline from elapsed idle time (pressure EMAs, backoff timers, trust scores, rate budgets, circuit-breaker halves) read through a predicate. ANTI-REGIMES: state whose recovery must be observed by ANOTHER thread at a wall-clock deadline (a lease expiry needs the timer — this law is for read-consumed state); decay that must be visible to watchers between reads (publish it at the read instead); monotone-growing state where decay is meaningless. DEDUP (live greps at HEAD 2026-12-07, 3+ vocabularies): 'half.life|half_life|idle.*decay|0.5 ^' — the decay hits are entries_39's RAM-page decay comment, entries_62's fit decay 0.995 (an online least-squares WEIGHT decay — no pressure state, no lazy-on-read law, no warmup gate), entries_73's split-decay pole (a layout pole name), entries_74's calibration (fit per device), entries_04's ratio decay — all different planes, read, distinct; 'lazy.*on.*read' zero hits; the timer-vs-lazy fold has no owner (the nearest neighbour is gpu_156's paced-prefetch — a work-pacing law, not a state-recovery fold). T0b PINNING TESTS (read before authoring): tests/v1/kv_offload/tiering/test_backpressure.py — test_ema_decays_while_under_pressure ('~2.05 half-lives → EMA * 0.24' at THEIR test constants; the fold + the clear), test_ema_stays_pressured_if_not_enough_decay ('2s = 1 half-life → EMA * 0.5 = HIGH * 2, still above LOW'), test_no_decay_before_warmup ('Still in warmup (_completions=0 < _warmup_completions), so decay should not be applied in is_under_pressure'), test_no_decay_applied_during_new_sample ('on_store_completed applies the new sample directly without idle decay — decay only runs in is_under_pressure()'; the blend-vs-stale arithmetic pinned exactly), test_reset_clears_last_update, test_ema_decay test family (decay_half_life_s=0 arms elsewhere in the file). UPSTREAM: present at the pin. Fixture: b462_perf_fixtures.rs f462_r3a-r3c (the crossing + no-double-decay, the stale blend, the gates). Plan 445 / Research 478. Batch 462.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R4 — the asymmetric invalidation by information precedence. ─
        PerfRule {
            rule_id: "store-supersedes-pending-probe-failed-load-marks-resolved-only".to_string(),
            name: "invalidating a cached async verdict is asymmetric BY INFORMATION PRECEDENCE: a failed load is evidence about the OLD probe's generation, so it may only force an already-RESOLVED entry to false — a newer pending or in-flight probe keeps its phase and lands its own result (forcing it would trip the phase asserts); a store completion is NEWER than every probe started before it, so it SUPERSEDES them — the generation token bumps, the verdict answers true now, and the stale batch entry plus the stale in-flight result die on the generation check before any assert; an entry whose requests all finished is dropped by the store, an unknown key never plants one, and the corrected miss is served from cache with no re-probe".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r#"// Two invalidation defects beside the asymmetry:
// 1. The failed-load handler forces EVERY cached state to false —
//    including a newer probe still PENDING/IN_FLIGHT. Forcing its
//    phase to a verdict corrupts the newer probe's landing: its own
//    result arrives into a decided state (the double-write the
//    enqueue-once assert exists to catch) or the state it forced was
//    mid-batch (the phase assert on the scheduler thread).
// 2. The store handler only sets `result = true` — it leaves the
//    stale probes' generations intact, so the stale batch entry still
//    submits a probe and the stale in-flight result still lands,
//    overwriting the store's true verdict with a stale miss.
#![allow(dead_code)]

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Phase {
    Pending,
    InFlight,
    Resolved,
}

struct State {
    generation: u64,
    phase: Phase,
    result: Option<bool>,
}

struct Cache {
    states: std::collections::HashMap<String, State>,
}

impl Cache {
    /// THE DEFECT 1: forced regardless of phase.
    fn mark_miss(&mut self, keys: &[&str]) {
        for key in keys {
            if let Some(s) = self.states.get_mut(*key) {
                s.result = Some(false);
                s.phase = Phase::Resolved; // a pending probe corrupted
            }
        }
    }

    /// THE DEFECT 2: no supersession — the stale probes survive.
    fn mark_present(&mut self, keys: &[&str]) {
        for key in keys {
            if let Some(s) = self.states.get_mut(*key) {
                s.result = Some(true);
                s.phase = Phase::Resolved;
                // generation UNTOUCHED: the queued batch entry still
                // fires, the in-flight result still lands over this.
            }
        }
    }
}
"#.to_string(),
            fixed_code: r#"// THE LAW: the failed load marks RESOLVED entries only; the store
// supersedes by bumping the generation. The pinned tests name both
// halves: mark_miss leaves 'a newer probe still PENDING or IN_FLIGHT'
// alone ('its own result will land, and forcing it to RESOLVED here
// would trip the phase asserts'); mark_present 'advances the
// generation [making] a stale pending batch entry fail flush()'s
// generation check and a stale in-flight result fail drain_results()'s,
// before either phase assert is reached.'
#![allow(dead_code)]

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Phase {
    Pending,
    InFlight,
    Resolved,
}

struct State {
    generation: u64,
    phase: Phase,
    result: Option<bool>,
    requests: usize,
}

struct Cache {
    states: std::collections::HashMap<String, State>,
    next_generation: u64,
    queued: Vec<(String, u64)>,
    results: Vec<(String, u64, bool)>,
    probes_fired: usize,
}

impl Cache {
    fn lookup(&mut self, key: &str) -> Option<bool> {
        if !self.states.contains_key(key) {
            let g = self.next_generation;
            self.next_generation += 1;
            self.states.insert(
                key.to_string(),
                State { generation: g, phase: Phase::Pending, result: None, requests: 0 },
            );
            self.queued.push((key.to_string(), g));
        }
        let s = self.states.get_mut(key).unwrap();
        s.requests += 1;
        s.result
    }

    fn flush(&mut self) {
        for (key, generation) in std::mem::take(&mut self.queued) {
            let Some(s) = self.states.get(&key) else { continue };
            if s.generation != generation {
                continue; // THE STALE-BATCH DROP
            }
            assert!(s.phase == Phase::Pending, "flush: not pending");
            let s = self.states.get_mut(&key).unwrap();
            s.phase = Phase::InFlight;
            self.probes_fired += 1;
            self.results.push((key, generation, true)); // the worker's answer
        }
    }

    fn drain(&mut self) {
        for (key, generation, verdict) in std::mem::take(&mut self.results) {
            let Some(s) = self.states.get(&key) else { continue };
            if s.generation != generation {
                continue; // THE STALE-RESULT DROP
            }
            let s = self.states.get_mut(&key).unwrap();
            assert!(s.result.is_none(), "enqueue-once");
            s.result = Some(verdict);
            s.phase = Phase::Resolved;
        }
    }

    /// THE FAILED-LOAD HALF: RESOLVED entries only.
    fn mark_miss(&mut self, keys: &[&str]) {
        for key in keys {
            if let Some(s) = self.states.get_mut(*key) {
                if s.phase == Phase::Resolved {
                    s.result = Some(false);
                }
            }
        }
    }

    /// THE STORE HALF: newer than every prior probe — supersede.
    fn mark_present(&mut self, keys: &[&str]) {
        for key in keys {
            let Some(s) = self.states.get_mut(*key) else { continue };
            if s.result == Some(true) {
                continue;
            }
            if s.requests == 0 {
                self.states.remove(*key); // the orphan drop
                continue;
            }
            s.generation = self.next_generation;
            self.next_generation += 1;
            s.result = Some(true);
            s.phase = Phase::Resolved;
        }
    }
}

#[test]
fn failed_load_marks_resolved_only() {
    let mut c = Cache {
        states: std::collections::HashMap::new(),
        next_generation: 0,
        queued: vec![],
        results: vec![],
        probes_fired: 0,
    };
    assert_eq!(c.lookup("k"), None);
    c.flush();
    c.drain();
    assert_eq!(c.lookup("k"), Some(true));
    // The failed load flips the resolved verdict; NO re-probe.
    c.mark_miss(&["k"]);
    assert_eq!(c.lookup("k"), Some(false), "served from cache");
    assert_eq!(c.queued.len(), 0, "no fresh probe enqueued");
    c.flush();
    assert_eq!(c.probes_fired, 1, "still exactly one probe ever");
    // A newer PENDING probe is untouched by a stale miss.
    assert_eq!(c.lookup("k2"), None);
    c.mark_miss(&["k2"]);
    assert_eq!(c.states["k2"].phase, Phase::Pending, "the newer probe keeps its phase");
    assert_eq!(c.states["k2"].result, None);
    // Unknown keys never plant entries.
    c.mark_miss(&["ghost"]);
    assert!(!c.states.contains_key("ghost"));
}

#[test]
fn the_store_supersedes_both_stale_halves() {
    let mut c = Cache {
        states: std::collections::HashMap::new(),
        next_generation: 0,
        queued: vec![],
        results: vec![],
        probes_fired: 0,
    };
    // In-flight first: flushed, the worker's answer still pending.
    assert_eq!(c.lookup("f"), None);
    c.flush();
    let f_gen = c.states["f"].generation;
    assert_eq!(c.probes_fired, 1);
    // Pending: queued, not flushed.
    assert_eq!(c.lookup("p"), None);
    // THE STORE: newer than both probes.
    c.mark_present(&["p", "f"]);
    for k in ["p", "f"] {
        assert_eq!(c.states[k].result, Some(true));
        assert_eq!(c.states[k].phase, Phase::Resolved);
    }
    assert_ne!(c.states["f"].generation, f_gen, "superseded");
    // The stale batch entry dies at flush; the stale in-flight result
    // dies at drain — both BEFORE any phase assert.
    c.flush();
    c.results.push(("f".into(), f_gen, false));
    c.drain();
    assert_eq!(c.probes_fired, 1, "the superseded probe never fired");
    assert_eq!(c.states["f"].result, Some(true), "the stale result never landed");
    // The orphan (no verdict, no requests left) is dropped by the store.
    assert_eq!(c.lookup("o"), None);
    c.states.get_mut("o").unwrap().requests = 0;
    c.mark_present(&["o"]);
    assert!(!c.states.contains_key("o"));
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (correctness/liveness class — the defects are a corrupted newer probe (the double-write the enqueue-once assert catches, or a mid-batch phase assert on the scheduler thread) and a stale miss overwriting a store's true verdict; the dial9/Batch-136 annotation class). SOURCE: vllm-project/vllm @ a43016526 (the LIVE tip at the T0 re-clone 2026-12-07, IDENTICAL to the verdict pin; Apache-2.0). THE LAW, verbatim at the pin (vllm/v1/kv_offload/async_lookup.py mark_present docstring): 'Unlike mark_miss(), which leaves a newer probe alone (#59096), a store completion is newer information than any probe started before it, so this supersedes them: advancing the generation makes a stale pending batch entry fail flush()'s generation check and a stale in-flight result fail drain_results()'s, before either phase assert is reached.' + mark_miss's doc: 'Force the cached verdict for `keys` to False after a failed load, so the scheduler stops re-issuing the doomed promotion (livelock, #49176). Keys with no cached entry are skipped, and so are keys whose entry is a newer probe still PENDING or IN_FLIGHT: its own result will land, and forcing it to RESOLVED here would trip the phase asserts in flush() / drain_results() on the scheduler thread.' THE ATOM: invalidation strength follows information precedence — a failed load reports the OLD generation (conservative: force only what is already decided), a store reports the PRESENT (superseding: bump the token, answer true now, let the stale halves die on the token check before any assert). The same one line does three jobs on the supersede side: the verdict (true now), the invalidation (the token bump kills both stale halves), and the reclamation (the request-less entry drops). RUST SHAPE: mark_miss(keys) with the phase guard; mark_present(keys) with the generation bump + the orphan drop; flush/drain generation checks ahead of the phase asserts. REGIME: any cache of async verdicts with two invalidation sources of different freshness (probe caches, existence caches, speculation caches, remote-index mirrors). ANTI-REGIMES: single-source invalidation (the asymmetry needs two information sources to rank); invalidations that are idempotent-by-value (a monotone counter never regresses — the asymmetry is dead weight); caches where the newer probe's result can be reconciled by merge instead of precedence. DEDUP (live greps at HEAD 2026-12-07, 3+ vocabularies): 'supersed|mark_present|newer information' — entries_08's 'superseded in-tree' is a measurement-honesty instrument note; entries_20's 'eviction order past the superseded states' is a checkpoint-lifecycle eviction-ORDER law (which state evicts last), read, distinct — no probe-supersession owner; the research's dedup evidence listed this candidate under B+ selection without a compose pair — CLEAN. T0b PINNING TESTS (read before authoring): tests/v1/kv_offload/test_async_lookup.py — test_mark_miss_flips_cached_verdict_without_reprobing (the livelock regression #49176: the verdict served from cache as False 'with no re-probe enqueued', _lookup_batch == [], the queue empty, the entry retained with the reverse index intact), test_mark_miss_skips_newer_unresolved_probe (parametrized pending/in-flight: 'Forcing B's PENDING / IN_FLIGHT entry to RESOLVED made flush() or drain_results() assert on the scheduler thread'; B's own probe result still delivered), test_mark_present_handles_mixed_phases ('One call updates pending, in-flight and resolved keys independently'; the stale pending batch skipped at flush, the in-flight result ignored, unknown never probed, calls == 2), test_store_drops_orphaned_in_flight_state ('A store must not retain an in-flight state after its request ended'). UPSTREAM: present at the pin. Fixture: b462_perf_fixtures.rs f462_r4a-r4c (resolved-only, both stale halves die, mixed phases one call). Plan 445 / Research 478. Batch 462.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R5 — the generation token + the enqueue-once assert. ────────
        PerfRule {
            rule_id: "generation-token-invalidates-stale-async-results".to_string(),
            name: "an async result carries the generation token of the state it was produced for: application time compares tokens and DROPS a mismatched result silently (a late result for a deleted-and-recreated state is expected, never an error), the token is opaque identity compared for equality only so bumping one key's token cannot touch another key's, and each generation is enqueued exactly once — a second result for an already-decided generation trips the assert, because a silent overwrite could flip a corrected miss back and reopen the livelock".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r#"// The stale-result defect: results are keyed by the key alone, so
// a result produced for a DELETED state lands into the RECREATED
// state — the recreated key inherits a verdict a probe it never
// issued delivered (and a corrected miss can flip back to true).
// The decided state also accepts a SECOND result: a silent overwrite
// that reopens the livelock the first verdict corrected.
#![allow(dead_code)]

struct Entry {
    result: Option<bool>,
}

struct Cache {
    states: std::collections::HashMap<String, Entry>,
    results: Vec<(String, bool)>, // (key, verdict) — NO token
}

impl Cache {
    fn lookup(&mut self, key: &str) -> Option<bool> {
        if !self.states.contains_key(key) {
            self.states.insert(key.to_string(), Entry { result: None });
            self.results.push((key.to_string(), true)); // the probe's answer
        }
        self.states[key].result
    }

    fn cleanup_and_relookup(&mut self, key: &str) {
        // THE DEFECT: the recreated state is indistinguishable from the
        // original — the old result still matches by key.
        self.states.remove(key);
        self.lookup(key);
    }

    fn drain(&mut self) {
        for (key, verdict) in std::mem::take(&mut self.results) {
            if let Some(e) = self.states.get_mut(&key) {
                // THE DEFECT: no decided check — a duplicate result
                // silently overwrites a corrected miss.
                e.result = Some(verdict);
            }
        }
    }
}
"#.to_string(),
            fixed_code: r#"// THE LAW: the token rides the result; the drain compares and DROPS
// a mismatch (counted, never an error); the token is opaque equality-
// compared identity; and the enqueue-once invariant is ASSERTED — a
// second result for a decided generation trips loud, 'a silent
// overwrite could flip a corrected miss back to True and reopen the
// failed-load livelock'.
#![allow(dead_code)]

struct Entry {
    generation: u64,
    result: Option<bool>,
}

struct Cache {
    states: std::collections::HashMap<String, Entry>,
    next_generation: u64,
    results: Vec<(String, u64, bool)>,
    dropped_stale: usize,
}

impl Cache {
    fn lookup(&mut self, key: &str) -> Option<bool> {
        if !self.states.contains_key(key) {
            let g = self.next_generation;
            self.next_generation += 1;
            self.states.insert(key.to_string(), Entry { generation: g, result: None });
            // enqueue-once: one enqueue per generation.
            self.results.push((key.to_string(), g, true));
        }
        self.states[key].result
    }

    fn cleanup_and_relookup(&mut self, key: &str) {
        self.states.remove(key);
        self.lookup(key); // the recreated key mints a NEW generation
    }

    /// THE LAW: compare tokens; a mismatch DROPS (silently, counted).
    fn drain(&mut self) {
        for (key, generation, verdict) in std::mem::take(&mut self.results) {
            let Some(e) = self.states.get(&key) else {
                self.dropped_stale += 1;
                continue;
            };
            if e.generation != generation {
                self.dropped_stale += 1;
                continue;
            }
            assert!(
                e.result.is_none(),
                "enqueue-once: a second result for a decided generation \
                 trips here (a silent overwrite could flip a corrected \
                 miss back and reopen the livelock)"
            );
            let e = self.states.get_mut(&key).unwrap();
            e.result = Some(verdict);
        }
    }
}

#[test]
fn the_recreated_key_mints_a_new_generation() {
    let mut c = Cache {
        states: std::collections::HashMap::new(),
        next_generation: 0,
        results: vec![],
        dropped_stale: 0,
    };
    assert_eq!(c.lookup("k"), None);
    let stale = c.states["k"].generation;
    c.cleanup_and_relookup("k");
    assert_ne!(stale, c.states["k"].generation, "new token on recreation");
    // A forged stale result + the real one: both stale drops, the
    // current lands.
    c.results.push(("k".into(), stale, false));
    c.drain();
    assert_eq!(c.dropped_stale, 2, "both stale-generation results dropped");
    assert_eq!(c.states["k"].result, Some(true), "the current result landed");
}

#[test]
fn tokens_are_opaque_and_key_scoped() {
    let mut c = Cache {
        states: std::collections::HashMap::new(),
        next_generation: 0,
        results: vec![],
        dropped_stale: 0,
    };
    assert_eq!(c.lookup("a"), None);
    assert_eq!(c.lookup("b"), None);
    // Bump ONLY a's token (the store-supersede shape): b's result is
    // unaffected — equality comparison, no ordering, no cross-talk.
    c.states.get_mut("a").unwrap().generation = c.next_generation;
    c.next_generation += 1;
    c.drain();
    assert_eq!(c.states["b"].result, Some(true), "b's token untouched");
    assert_eq!(c.dropped_stale, 1, "a's old result dropped, b's applied");
}

#[test]
fn enqueue_once_trips_loud() {
    let mut c = Cache {
        states: std::collections::HashMap::new(),
        next_generation: 0,
        results: vec![],
        dropped_stale: 0,
    };
    assert_eq!(c.lookup("k"), None);
    c.drain();
    assert_eq!(c.states["k"].result, Some(true), "decided exactly once");
    assert!(c.results.is_empty(), "no second result pending");
    // A stray duplicate for the DECIDED generation trips the assert.
    let generation = c.states["k"].generation;
    c.results.push(("k".into(), generation, true));
    let trip =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| c.drain()));
    assert!(trip.is_err(), "the duplicate result must trip the assert");
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (correctness class — the defects are a recreated state inheriting a verdict no probe of its own delivered and a duplicate result silently flipping a corrected miss back; the dial9/Batch-136 annotation class). SOURCE: vllm-project/vllm @ a43016526 (the LIVE tip at the T0 re-clone 2026-12-07, IDENTICAL to the verdict pin; Apache-2.0). THE LAW, verbatim at the pin (vllm/v1/kv_offload/async_lookup.py): the field comment (async_lookup.py:100-102) 'Results from an older state must not be applied after cleanup removes and recreates a key. self._next_generation = 0'; the drain check (drain_results) 'if state is None or state.generation != generation: continue'; the flush check (flush) 'if state is None or state.generation != generation: continue'; the ENQUEUE-ONCE ASSERT (drain_results): 'Each lookup generation is enqueued exactly once. A matching generation must not receive a second result; stale generations were discarded above.' + the assert text 'cached key received a second lookup result; the enqueue-once invariant is broken and could reopen the failed-load livelock'; the OPAQUE-TOKEN note (mark_present): 'Generations are opaque identity tokens compared for equality only, so bumping one key cannot affect another key's results.' THE ATOMS: (a) the token is minted per state LIFETIME — cleanup + re-lookup is a new token, so a result can never cross the recreation boundary; (b) the application-time comparison DROPS a mismatch (counted, never an error — a late result for a dead generation is expected); (c) equality only, no ordering — the token carries no semantics, bumping one key's cannot touch another's; (d) the enqueue-once invariant is ASSERTED at drain — the loud-trip is the addition over a plain token check. COMPOSE (the verdict's pass/fail gate): epoch-guarded-selection-identity (entries_109, B400) is the nearest owner of the token genus — that rule FAILS LOUD on token mismatch at ACT time (a same-thread select-then-act pair must not act on mutated queue state — the loud failure names the mutation); THIS rule DROPS SILENTLY on token mismatch at APPLICATION time (a cross-thread late result for a dead generation is expected and benign — dropping is the correct posture, a loud failure would poison the drain); polarity contrast, both directions adjudicated in-rule, compose never merge; entries_129's R3 already cites the same epoch rule for its reset-fence — the three form the token family's host-side set. T0b PINNING TESTS (read before authoring): tests/v1/kv_offload/test_async_lookup.py — test_stale_result_ignored_after_cleanup_and_key_reuse ('generation != stale_generation'; a forged stale-generation result injected before the current one; the final lookup answers False — the CURRENT probe's miss, never the forged true), test_enqueue_once_invariant_enforced ('(a) Normal operation: the key is enqueued once and resolved once, with no second result left pending. (b) A stray/duplicate result for the now-decided key violates the enqueue-once invariant and must trip the assert'), test_new_key_returns_none + test_flush_skips_lookup_cleaned_up_before_submit (the flush-side generation check). UPSTREAM: present at the pin. Fixture: b462_perf_fixtures.rs f462_r5a-r5c (the stale drop, the opaque key-scope, the loud trip). Plan 445 / Research 478. Batch 462.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R6 — the lookup deadline force-miss fall-forward. ───────────
        PerfRule {
            rule_id: "lookup-pending-deadline-force-miss-fall-forward".to_string(),
            name: "a lookup fan-out that defers its aggregate response until every key settles bounds the wait by a DEADLINE fixed at enqueue time: at the deadline the still-pending keys are force-resolved to MISS and never pinned, the single aggregate response fires in the original wire order with the misses included, and the consumer falls forward (recompute or fallback) instead of waiting on a stuck producer — exactly one response per request, however many re-polls settled the rest".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r#"// The unbounded deferral: the aggregate response waits until every
// key resolves. A producer that never answers one key (a stuck peer,
// a lost HIT_PENDING) parks the whole lookup forever — the consumer
// never gets its response, the synthetic request never finishes, and
// the keys it WOULD have resolved rot behind the straggler.
#![allow(dead_code)]

use std::collections::{HashMap, VecDeque};

struct ActiveLookup {
    keys: Vec<String>,
    resolved: HashMap<String, bool>,
    pending: VecDeque<String>,
    response_sent: Option<Vec<bool>>,
}

impl ActiveLookup {
    /// THE DEFECT: no deadline. Pending keys wait forever.
    fn re_poll(&mut self, answers: &HashMap<String, bool>) {
        for k in std::mem::take(&mut self.pending) {
            match answers.get(&k) {
                Some(&hit) => {
                    self.resolved.insert(k, hit);
                }
                None => self.pending.push_back(k),
            }
        }
        if self.pending.is_empty() && self.response_sent.is_none() {
            let hits: Vec<bool> = self.keys.iter().map(|k| self.resolved[k]).collect();
            self.response_sent = Some(hits);
        }
    }
}
"#.to_string(),
            fixed_code: r#"// THE LAW: the deadline is fixed at ENQUEUE time (enqueued_at +
// _LOOKUP_PENDING_TIMEOUT_S — 5.0 s in the source); a re-poll settles
// what it can; at the deadline the remaining pending keys are
// force-resolved to MISS ('so the consumer can fall back instead of
// waiting on a stuck producer') and NEVER pinned; the one aggregate
// response fires in wire order; the forced keys' falseness rides in it.
#![allow(dead_code)]

use std::collections::{HashMap, VecDeque};

struct ActiveLookup {
    keys: Vec<String>, // wire order, preserved for the aggregate
    resolved: HashMap<String, bool>,
    pending: VecDeque<String>,
    deadline: f64,
    response_sent: Option<Vec<bool>>,
    pinned: Vec<String>,
}

impl ActiveLookup {
    fn new(keys: &[&str], enqueued_at: f64, timeout_s: f64) -> Self {
        Self {
            keys: keys.iter().map(|s| s.to_string()).collect(),
            resolved: HashMap::new(),
            pending: keys.iter().map(|s| s.to_string()).collect(),
            deadline: enqueued_at + timeout_s,
            response_sent: None,
            pinned: Vec::new(),
        }
    }

    fn re_poll(&mut self, now: f64, answers: &HashMap<String, bool>) {
        for k in std::mem::take(&mut self.pending) {
            match answers.get(&k) {
                Some(&hit) => {
                    self.resolved.insert(k.clone(), hit);
                    if hit {
                        self.pinned.push(k); // only real hits pin
                    }
                }
                None => self.pending.push_back(k),
            }
        }
        // THE DEADLINE: force-MISS the stragglers, never pinned.
        if !self.pending.is_empty() && now >= self.deadline {
            for k in std::mem::take(&mut self.pending) {
                self.resolved.insert(k, false);
            }
        }
        if self.pending.is_empty() && self.response_sent.is_none() {
            let hits: Vec<bool> = self.keys.iter().map(|k| self.resolved[k]).collect();
            self.response_sent = Some(hits); // exactly one response
        }
    }
}

fn map(pairs: &[(&str, bool)]) -> HashMap<String, bool> {
    pairs.iter().map(|(k, v)| (k.to_string(), *v)).collect()
}

#[test]
fn the_deadline_force_misses_and_never_pins() {
    let timeout = 5.0_f64;
    let mut lk = ActiveLookup::new(&["hA"], 100.0, timeout);
    lk.re_poll(100.0, &map(&[]));
    assert!(lk.response_sent.is_none(), "parked: nothing yet");
    // Past the deadline: force-MISS, never pinned, one response.
    lk.re_poll(100.0 + timeout + 0.1, &map(&[]));
    assert_eq!(lk.response_sent.clone().unwrap(), vec![false]);
    assert!(lk.pinned.is_empty(), "a forced key is never pinned");
}

#[test]
fn early_settle_fires_with_real_hits() {
    let timeout = 5.0_f64;
    let mut lk = ActiveLookup::new(&["a", "b"], 0.0, timeout);
    lk.re_poll(0.0, &map(&[("a", true), ("b", false)]));
    assert_eq!(lk.response_sent.clone().unwrap(), vec![true, false]);
    assert_eq!(lk.pinned, vec!["a".to_string()], "only the hit pinned");
}

#[test]
fn mixed_then_deadline_one_response_in_wire_order() {
    let timeout = 5.0_f64;
    let mut lk = ActiveLookup::new(&["h1", "h2", "h3"], 0.0, timeout);
    lk.re_poll(1.0, &map(&[("h1", true)]));
    assert!(lk.response_sent.is_none());
    assert_eq!(lk.pinned, vec!["h1".to_string()]);
    lk.re_poll(timeout + 1.0, &map(&[]));
    assert_eq!(
        lk.response_sent.clone().unwrap(),
        vec![true, false, false],
        "wire order preserved"
    );
    // Idempotent: a later poll sends nothing more.
    lk.re_poll(timeout + 2.0, &map(&[("h3", true)]));
    assert_eq!(lk.response_sent.as_ref().unwrap().len(), 3);
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (liveness class — the defect is a consumer parked forever behind a stuck producer, its settled keys rotting with it; the dial9/Batch-136 annotation class). SOURCE: vllm-project/vllm @ a43016526 (the LIVE tip at the T0 re-clone 2026-12-07, IDENTICAL to the verdict pin; Apache-2.0). THE LAW, verbatim at the pin (vllm/v1/kv_offload/tiering/p2p/session/server.py): the _ActiveLookup docstring 'Aggregates per-key HIT/MISS resolutions and defers the single outbound LookupRespMsg until every key has been resolved or the `deadline` fires (remaining `pending` keys then force-MISS). Exactly one LookupRespMsg is emitted per LookupMsg, carrying every key in the original wire order.' + the deadline field comment 'Absolute deadline (``time.monotonic``). Once reached, remaining ``pending`` keys are force-resolved to MISS so the consumer can fall back instead of waiting on a stuck producer.' + the constant '_LOOKUP_PENDING_TIMEOUT_S = 5.0' + the deadline ORIGIN: 'deadline=enqueued_at + _LOOKUP_PENDING_TIMEOUT_S' (the _PendingLookup doc: 'The deadline for any resulting HIT_PENDING / RETRY key is measured from `enqueued_at`.') + _resolve_pending_lookups: 'If `deadline` has passed, remaining `pending` keys are force-resolved to MISS so the consumer can fall back instead of waiting on a stuck producer.' THE ATOMS: (a) the deadline anchors at ENQUEUE, not at poll — a slow dispatch path cannot extend its own window invisibly; (b) the forced key is NEVER pinned (claim_hits only for real hits — a forced miss must not reserve a block for content that was never confirmed); (c) exactly ONE aggregate response in the original wire order — the forced falseness rides in it, so the consumer's fallback sees a complete answer, never a partial protocol; (d) the response is idempotent after finalize. RUST SHAPE: re_poll(now) settling real answers, the deadline arm force-resolving the rest, the wire-order response; the pinned vec carries real hits only. REGIME: aggregated async lookups with per-key progress (peer lookups, federated existence checks, speculative prefetch gates, multi-shard reads). ANTI-REGIMES: lookups whose consumer can tolerate a partial protocol (stream per-key results instead — but then no aggregate contract exists to bound); keys whose miss is destructive (forcing a miss on a key the consumer treats as authoritative-absent — the rule is for FALL-FORWARD consumers); deadlines owned by the transport layer already (double-bounding adds nothing). DEDUP (live greps at HEAD 2026-12-07, 3+ vocabularies): 'force.*miss|fall.forward|stuck producer|lookup.*deadline' — zero owners (the deadline hits are entries_18's scope-keyed table, entries_36's pin-at-lookup lifecycle, entries_90's child-pipe drain, entries_117's parked admission — all different planes, read, distinct); entries_117's queued-timeout-parks-place-for-idempotent-retry is the nearest GENUS neighbour (a timeout over a waiting entry) but owns the ADMISSION-park axis (the entry keeps its place on retry) — THIS owns the AGGREGATE-RESPONSE liveness axis (the parked keys force-miss so the answer completes); entries_129's R3 reset-hold MISS-not-RETRY is the RETRY-channel sibling (a reset hold answers miss so requests recompute) — compose: both convert a wait into progress, ours at a deadline, theirs at a reset fence, adjudicated in-rule. T0b PINNING TESTS (read before authoring): tests/v1/kv_offload/tiering/p2p/test_sessions.py — the force-MISS arm at ~L1991 ('A HIT_PENDING key that stays pending past the batch `deadline` is force-MISS and never pinned; the deferred aggregate response fires with hits=[False]' — the forged deadline into the past, one response, no claim_hits call, exactly one on_request_finished), plus the neighbouring deadline family (test_lookup_deadline_starts_after_handshake, test_partial_response_rearms_lookup_deadline, test_lookup_progress_keeps_overlapping_batches_alive, test_buffered_lookup_response_precedes_expiry — the CLIENT-side timeout family, read for the boundary: the server-side batch deadline is the enqueue-anchored one this rule pins). UPSTREAM: present at the pin. Fixture: b462_perf_fixtures.rs f462_r6a-r6c. Plan 445 / Research 478. Batch 462.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R7 — the ack is permission, gated on cannot-land. ──────────
        PerfRule {
            rule_id: "ack-only-after-writes-cannot-land".to_string(),
            name: "an ack that is the peer's PERMISSION is sent only when the local evidence proves the writes cannot land: a connect-ack ('the peer treats ConnectAck as permission to send') waits until the destination registration COMPLETES — acking while registration is still in flight would let a fetch arrive for blocks this side cannot yet serve, and a failed registration rejects the peer instead of acking; an abort-ack ('the ack lets the peer reuse the destination blocks') waits until every in-flight transfer is terminal — a transfer the transport does not report terminal is never force-released however long the drain takes (releasing the handle or removing the agent does not stop a write already in flight), so past the drain deadline the ack stays held behind a logged warning".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r#"// Two ack defects beside the gate:
// 1. The connect ack fires when the registration STARTS, not when it
//    lands — the peer treats the ack as permission to send, so a
//    fetch can arrive for blocks this side has not registered yet.
// 2. The abort ack fires when the drain TIMES OUT, force-releasing
//    the still-running transfer — but releasing the handle does not
//    stop a write already in flight: the peer reuses blocks that are
//    still being written into.
#![allow(dead_code)]

use std::collections::HashMap;

struct Session {
    registration_started: bool,
    inflight: HashMap<u64, ()>,
    sent: Vec<&'static str>,
}

const CONNECT_ACK: &str = "ConnectAck";
const ABORT_ACK: &str = "AbortAck";

impl Session {
    /// THE DEFECT: ack on START, not on land.
    fn on_connect(&mut self) {
        self.registration_started = true;
        self.sent.push(CONNECT_ACK);
    }

    /// THE DEFECT: ack on TIMEOUT with a force release.
    fn on_abort_timed_out(&mut self, now: f64, deadline: f64) {
        if now >= deadline {
            // force-release the still-running transfers
            self.inflight.clear();
            self.sent.push(ABORT_ACK); // the peer reuses live blocks
        }
    }
}
"#.to_string(),
            fixed_code: r#"// THE LAW: the ack rides the cannot-land evidence. Connect: the ack
// is 'deferred to _poll_registration once the registration lands; a
// failed registration marks the connection dead instead'. Abort: the
// drain 'sends AbortAckMsg only once none of them can still write to
// the peer'; 'a transfer that NIXL does not report terminal is never
// force-released, however long the drain takes'; past the deadline
// 'the drain only logs a warning' — the ack stays held. The in-flight
// registration counts as pending work so the engine keeps ticking.
#![allow(dead_code)]

use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum RegState {
    Pending,
    Landed,
    Failed,
}

struct Session {
    registration: Option<RegState>,
    inflight: HashMap<u64, ()>,
    cancel_calls: Vec<&'static str>,
    pending_abort: Option<f64>, // started_at
    sent: Vec<&'static str>,
    dead: bool,
    slow_logged: bool,
}

const CONNECT_ACK: &str = "ConnectAck";
const ABORT_ACK: &str = "AbortAck";
const DISCONNECT: &str = "Disconnect";
const DRAIN_TIMEOUT_S: f64 = 30.0;

impl Session {
    fn on_connect(&mut self) {
        self.registration = Some(RegState::Pending); // async start
    }

    fn poll(&mut self, now: f64) {
        match self.registration {
            Some(RegState::Pending) => {} // has_pending_work: no ack
            Some(RegState::Landed) => {
                if !self.sent.contains(&CONNECT_ACK) && !self.dead {
                    self.sent.push(CONNECT_ACK);
                }
                self.registration = None;
            }
            Some(RegState::Failed) => {
                if !self.dead {
                    self.dead = true;
                    self.sent.push(DISCONNECT); // reject, never ack
                }
                self.registration = None;
            }
            None => {}
        }
        if let Some(started_at) = self.pending_abort {
            self.drain_abort_once(now, started_at);
        }
    }

    fn drain_abort_once(&mut self, now: f64, started_at: f64) {
        // wait-mode cancels only; terminal tids were popped by the
        // transport-report callback (never force-released here)
        for _ in 0..self.inflight.len() {
            self.cancel_calls.push("wait");
        }
        if self.inflight.is_empty() {
            self.sent.push(ABORT_ACK); // only once none can write
            self.pending_abort = None;
            return;
        }
        if now - started_at >= DRAIN_TIMEOUT_S && !self.slow_logged {
            self.slow_logged = true; // 'the drain only logs a warning'
        }
    }

    fn on_abort(&mut self, now: f64) {
        self.pending_abort = Some(now);
        self.drain_abort_once(now, now);
    }

    fn transport_reported_terminal(&mut self, tid: u64) {
        self.inflight.remove(&tid);
    }

    fn has_pending_work(&self) -> bool {
        self.registration == Some(RegState::Pending) || self.pending_abort.is_some()
    }
}

#[test]
fn connect_ack_waits_for_the_registration() {
    let mut s = Session {
        registration: None,
        inflight: HashMap::new(),
        cancel_calls: vec![],
        pending_abort: None,
        sent: vec![],
        dead: false,
        slow_logged: false,
    };
    s.on_connect();
    s.poll(0.0);
    assert!(!s.sent.contains(&CONNECT_ACK), "the ack must not precede registration");
    assert!(s.has_pending_work(), "in-flight registration keeps the engine ticking");
    s.registration = Some(RegState::Landed);
    s.poll(1.0);
    assert!(s.sent.contains(&CONNECT_ACK));
    // A failed registration rejects the peer instead of acking.
    let mut s = Session {
        registration: Some(RegState::Failed),
        inflight: HashMap::new(),
        cancel_calls: vec![],
        pending_abort: None,
        sent: vec![],
        dead: false,
        slow_logged: false,
    };
    s.poll(1.0);
    assert!(s.dead);
    assert_eq!(s.sent, vec![DISCONNECT]);
    assert!(!s.sent.contains(&CONNECT_ACK));
}

#[test]
fn abort_ack_after_the_drain_never_force_released() {
    let mut s = Session {
        registration: Some(RegState::Landed),
        inflight: HashMap::new(),
        cancel_calls: vec![],
        pending_abort: None,
        sent: vec![],
        dead: false,
        slow_logged: false,
    };
    s.poll(0.0);
    s.inflight.insert(7, ());
    s.on_abort(0.0);
    assert!(!s.sent.contains(&ABORT_ACK), "an in-flight transfer holds the ack");
    // Past the deadline with the transfer still running: no force
    // release, no ack, wait-mode only, the slow drain logged.
    for now in [DRAIN_TIMEOUT_S + 1.0, DRAIN_TIMEOUT_S + 60.0] {
        s.poll(now);
        assert!(s.inflight.contains_key(&7), "never force-released");
        assert!(!s.sent.contains(&ABORT_ACK));
        assert!(s.cancel_calls.iter().all(|m| *m == "wait"));
    }
    assert!(s.slow_logged);
    // When the transport reports it terminal, the ack follows — once.
    s.transport_reported_terminal(7);
    s.poll(DRAIN_TIMEOUT_S + 61.0);
    assert_eq!(s.sent.iter().filter(|m| **m == ABORT_ACK).count(), 1);
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (correctness class — the defects are a fetch served against unregistered blocks and a peer reusing blocks an in-flight write is still filling; the dial9/Batch-136 annotation class). SOURCE: vllm-project/vllm @ a43016526 (the LIVE tip at the T0 re-clone 2026-12-07, IDENTICAL to the verdict pin; Apache-2.0). THE LAW, verbatim at the pin — CONNECT half (vllm/v1/kv_offload/tiering/p2p/session/session.py module doc): 'Both sides advertise their NIXL metadata via ConnectMsg when their session is connected; the peer's ConnectMsg starts transport.add_remote_peer_async off the scheduler thread, and ConnectAckMsg is sent only once that registration lands.' + the field comment 'Registration is O(num_blocks) and runs off this thread, so ConnectAckMsg is held back until the future resolves — the ack is what tells the peer it may start sending, and nothing may be served before the peer's blocks are registered here.' + the deferral comment 'ConnectAckMsg is deferred to _poll_registration once the registration lands; sending it now would let the peer fetch against blocks this side has not registered yet.' + the transport-side doc (p2p/data/base.py add_remote_peer_async) 'the session starts it here and sends `ConnectAckMsg` only once the returned future resolves. The acknowledgement is therefore the peer's guarantee that this side is ready to serve, and no `write_blocks` can arrive before it.' — ABORT half (server.py _drain_abort docstring): 'Cancels the aborted round, then asks the transport to cancel its inflight transfers in `mode=\"wait\"`. Sends `AbortAckMsg` only once none of them can still write to the peer: the ack lets the peer reuse the destination blocks. A transfer that NIXL does not report terminal is never force-released, however long the drain takes: neither releasing its handle nor removing the remote agent stops a WRITE that is already in flight. Past `_CANCEL_DRAIN_TIMEOUT_S` the drain only logs a warning.' THE ATOM: an ack is a PERMISSION GRANT, not a status report — it must fire on the RECEIVER-SIDE evidence that granting it is safe (the destination registered; every writer terminal), never on the sender-side convenience (registration started; drain timed out). The timed-out drain DEGRADES TO LOGGING, never to force-release. COMPOSE (per the verdict's compose gate): never-release-inflight-write-handle (entries_129 R1, Batch 461) is the HANDLE-custody law at this same source — the never-force-released clause IS that rule's instance in _drain_abort; THIS rule owns the ACK-gate axis (what the peer may be told), entries_129 R1 owns the HANDLE axis (what the local registry may drop) — adjacent mechanisms at one source site, compose cited in-rule, never merged; the quiescence family (entries_129 R1-R3) composes gpu_63/70/111/118 (device-side retention) and this rule joins that host-side set; the research's dedup evidence named ack-quiescence CLEAN ('permission to reuse|ready to serve' zero hits). T0b PINNING TESTS (read before authoring): tests/v1/kv_offload/tiering/p2p/test_sessions.py — test_ack_withheld_until_registration_completes ('The peer treats ConnectAck as permission to send, so acking while registration is still in flight would let a FetchMsg arrive for blocks this side cannot yet write to'), test_failed_registration_rejects_peer ('A registration that fails kills the connection instead of acking' — DisconnectMsg sent, data_plane_fault named), test_pending_registration_is_pending_work ('if the session reported idle the ack would never be sent'), test_abort_fetch_defers_ack_when_cancel_pending ('If cancel(mode=\'wait\') reports still-inflight tids, the ack is deferred and the abort is parked'), test_abort_fetch_acks_after_drain ('Once the transport reports the tid as DONE the parked abort completes and AbortAckMsg is sent'), test_abort_fetch_never_force_cancels_after_timeout ('releasing the handle or removing the peer does not stop a NIXL WRITE, so the ack would let the peer reuse blocks that are still being written'; wait-mode only; the peers map untouched), test_abort_acks_after_late_terminal_without_transfer_done ('the aborted round sends no TransferDoneMsg'; the ack fires exactly once). UPSTREAM: present at the pin. Fixture: b462_perf_fixtures.rs f462_r7a-r7c. Plan 445 / Research 478. Batch 462.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
