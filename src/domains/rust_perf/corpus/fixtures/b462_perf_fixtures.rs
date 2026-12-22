//! Batch 462 `rust_perf` fixture preflight — the vLLM KV-offload distill
//! pool's Batch 2 (Plan 445; Research 478; the delegated-verdict AGREE
//! round 1 session `88118368…` gated this authoring batch). Source:
//! vllm-project/vllm @ `a43016526` (the LIVE tip at the T0 re-clone
//! 2026-12-07 — drift check vs the verdict pin
//! `a43016526df7be761f82ed02cb6a0cfaf0d52264`: IDENTICAL; blobless clone;
//! all five staged lead commits resolve; every quote byte-verified at the
//! pin; Apache-2.0). The batch's family: the backpressure trio
//! (R1-R3, `tiering/backpressure.py`) + the async-generation family
//! (R4-R5, `v1/kv_offload/async_lookup.py`; R6-R7, the p2p session).
//!
//! Original plain-Rust synthesis — every LAW re-authored as a neutral
//! model, never upstream code, no external deps. Clocks are explicit
//! `now: f64` monotonic-seconds parameters so every arm is deterministic.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b462_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms (R1 `failure-pressure-ema-injection-probe-store-recovery`):
//! - `f462_r1a` THE THRESHOLD ARMS + DROPS-ALL: failures under the
//!   threshold do nothing; at the threshold pressure trips and a
//!   proportional policy drops every store (the injected EMA is 4x the
//!   high watermark — overshoot 3 over ramp 2 = rate 1).
//! - `f462_r1b` THE PROBE LOOP: idle decay clears the injected pressure,
//!   one probe store is admitted; a FAILED probe re-enters pressure at
//!   once; a SUCCESSFUL probe resets the streak and keeps pressure off.
//! - `f462_r1c` THE GATES: no threshold ignores failures entirely
//!   (healthy fast-path intact); failure-induced pressure decays during
//!   warmup (a tier that never succeeded is still probeable).
//!
//! Arms (R2 `proportional-drop-accumulator-fractional-carry`):
//! - `f462_r2a` THE PROPORTIONAL BAND: no drop below/at the high
//!   watermark; at 2x the rate is 0.5 and the decisions alternate; at 4x
//!   the rate is 1 and every store drops (the accumulator untouched).
//! - `f462_r2b` THE FRACTIONAL CARRY TRACKS THE RATE: over changing rates
//!   the realized drop count stays within one decision of the cumulative
//!   target, deterministically.
//! - `f462_r2c` THE CARRY SURVIVES: a healthy endpoint, a metric pop and a
//!   pressure end leave the fraction in place; it lands the next
//!   fractional drop; reset clears it.
//!
//! Arms (R3 `idle-decay-half-life-lazy-on-read`):
//! - `f462_r3a` THE LAZY DECAY CROSSES THE WATER: from 2x the high
//!   watermark, ~2 half-lives of silence clear pressure; 1 half-life
//!   from 4x stays pressured; a second read at the same instant does not
//!   re-decay (the anchor advanced).
//! - `f462_r3b` THE SAMPLE PATH NEVER DECAYS: a completion blends against
//!   the UN-decayed stale EMA — the new sample's weight is not diluted.
//! - `f462_r3c` THE GATES: no decay before warmup completes; a
//!   non-positive half-life disables decay; failure-induced pressure
//!   still decays during warmup.
//!
//! Arms (R4 `store-supersedes-pending-probe-failed-load-marks-resolved-only`):
//! - `f462_r4a` FAILED LOAD MARKS RESOLVED ONLY: the resolved verdict
//!   flips to false with NO re-probe; pending and in-flight entries of a
//!   newer probe are untouched.
//! - `f462_r4b` THE STORE SUPERSEDES: the pending batch entry dies at
//!   flush (no probe fires); the in-flight result dies at drain; an
//!   entry whose requests all finished is dropped.
//! - `f462_r4c` ONE CALL, MIXED PHASES: pending, in-flight, resolved and
//!   unknown keys update independently; only two probes ever ran.
//!
//! Arms (R5 `generation-token-invalidates-stale-async-results`):
//! - `f462_r5a` THE STALE RESULT DROPS: an old-generation result is
//!   discarded at drain; the current generation's lands.
//! - `f462_r5b` THE RECREATED KEY: cleanup + re-lookup mints a NEW
//!   generation; the old result can never poison the new state.
//! - `f462_r5c` ENQUEUE-ONCE TRIPS: a duplicate result for an
//!   already-decided generation trips the loud assert (caught).
//!
//! Arms (R6 `lookup-pending-deadline-force-miss-fall-forward`):
//! - `f462_r6a` THE DEADLINE FORCE-MISS: a parked lookup emits nothing;
//!   past the deadline the pending key is force-MISS, never pinned, and
//!   the single aggregate response fires with hits=[false].
//! - `f462_r6b` EARLY SETTLE: every key resolves on the first poll — the
//!   aggregate fires now with the real hits, each hit pinned.
//! - `f462_r6c` MIXED + DEADLINE: partial progress then the deadline —
//!   one response in wire order, real hits pinned, stragglers false.
//!
//! Arms (R7 `ack-only-after-writes-cannot-land`):
//! - `f462_r7a` CONNECT-ACK HELD UNTIL REGISTRATION LANDS: a deferred
//!   registration sends no ack; a completed one acks; a failed one
//!   disconnects instead of acking; the pending registration counts as
//!   pending work.
//! - `f462_r7b` ABORT-ACK AFTER DRAIN: an in-flight transfer holds the
//!   abort ack parked; once the transport reports it terminal the ack
//!   fires exactly once.
//! - `f462_r7c` NEVER FORCE-RELEASE: past the drain deadline a running
//!   transfer is not force-released and no ack is sent; the retries stay
//!   wait-mode; when it goes terminal the ack follows.
#![allow(dead_code)]

// ═══════════════════════════════════════════════════════════════════
// R1 — failure-pressure EMA injection + probe-store recovery
// (law: tiering/backpressure.py `on_store_failed` + `_FAILURE_EMA_FACTOR`
// + the warmup carve-out `or self._failure_tripped`)
// ═══════════════════════════════════════════════════════════════════

mod r1 {
    /// Monotonic seconds, injected for determinism.
    pub struct Clock(pub f64);

    /// Seconds per MiB, normalized — the same unit as the watermarks.
    const MIB: f64 = 1.0 * (1 << 20) as f64;

    pub struct EmaDetector {
        pub high: f64,
        pub low: f64,
        pub alpha: f64,
        pub warmup_completions: usize,
        pub decay_half_life_s: f64,
        pub failure_threshold: Option<usize>,
        pub ramp_factor: f64,
        pub ema: f64,
        pub under_pressure: bool,
        pub completions: usize,
        pub warmup_samples: Vec<f64>,
        pub last_update: f64,
        pub consecutive_failures: usize,
        pub failure_tripped: bool,
        /// THE INJECTION CONSTANT: enough that a proportional policy
        /// (ramp 2) drops every store until idle decay admits a probe.
        pub failure_ema_factor: f64,
    }

    impl EmaDetector {
        pub fn new(high: f64, low: f64) -> Self {
            Self {
                high,
                low,
                alpha: 0.15,
                warmup_completions: 10,
                decay_half_life_s: 2.0,
                failure_threshold: Some(3),
                ramp_factor: 2.0,
                ema: 0.0,
                under_pressure: false,
                completions: 0,
                warmup_samples: Vec::new(),
                last_update: 0.0,
                consecutive_failures: 0,
                failure_tripped: false,
                failure_ema_factor: 4.0,
            }
        }

        /// THE LAW: decay toward zero from elapsed idle time, computed
        /// lazily — `ema * 0.5^(dt / half_life)`.
        fn apply_idle_decay(&mut self, now: f64) {
            let dt = now - self.last_update;
            if dt <= 0.0 || self.decay_half_life_s <= 0.0 {
                return;
            }
            self.ema *= 0.5f64.powf(dt / self.decay_half_life_s);
            self.last_update = now;
        }

        /// A completed store: the streak resets, the sample blends
        /// DIRECTLY (never decayed first).
        pub fn on_store_completed(&mut self, now: f64, elapsed_s: f64, num_bytes: usize) {
            if num_bytes == 0 {
                return;
            }
            let s_per_mib = elapsed_s / (num_bytes as f64 / MIB);
            self.consecutive_failures = 0;
            self.completions += 1;
            if self.completions <= self.warmup_completions {
                self.warmup_samples.push(s_per_mib);
                if self.completions == self.warmup_completions {
                    self.ema =
                        self.warmup_samples.iter().sum::<f64>() / self.warmup_samples.len() as f64;
                    self.last_update = now;
                }
                return;
            }
            self.ema = self.alpha * s_per_mib + (1.0 - self.alpha) * self.ema;
            self.last_update = now;
            if self.ema > self.high {
                self.under_pressure = true;
            } else if self.ema < self.low {
                self.under_pressure = false;
                self.failure_tripped = false;
            }
        }

        /// THE INJECTION LAW: after `failure_threshold` consecutive
        /// failures (ENOSPC-class), raise the EMA to the fixed multiple
        /// of the high watermark and trip pressure. Works during warmup.
        pub fn on_store_failed(&mut self, now: f64) {
            let Some(threshold) = self.failure_threshold else {
                return;
            };
            self.consecutive_failures += 1;
            if self.consecutive_failures < threshold {
                return;
            }
            self.ema = (self.ema).max(self.high * self.failure_ema_factor);
            self.last_update = now;
            self.under_pressure = true;
            self.failure_tripped = true;
        }

        /// THE READ: decay applies HERE (lazily), gated on warmup OR a
        /// failure trip — never on the sample path.
        pub fn is_under_pressure(&mut self, now: f64) -> bool {
            if self.under_pressure
                && (self.completions >= self.warmup_completions || self.failure_tripped)
            {
                self.apply_idle_decay(now);
                if self.ema < self.low {
                    self.under_pressure = false;
                    self.failure_tripped = false;
                }
            }
            self.under_pressure
        }

        /// The proportional band: rate = min(1, overshoot / ramp).
        /// `drop_rate` <= 0 admits; >= 1 drops; between, the accumulator.
        pub fn should_store(&mut self, now: f64, accumulator: &mut f64) -> bool {
            if !self.is_under_pressure(now) {
                return true;
            }
            if self.high <= 0.0 {
                return false;
            }
            let overshoot = (self.ema - self.high).max(0.0) / self.high;
            let drop_rate = (overshoot / self.ramp_factor).min(1.0);
            if drop_rate <= 0.0 {
                return true;
            }
            if drop_rate >= 1.0 {
                return false;
            }
            *accumulator += drop_rate;
            if *accumulator >= 1.0 {
                *accumulator -= 1.0;
                return false;
            }
            true
        }
    }

    #[test]
    fn f462_r1a_threshold_arms_and_drops_all() {
        let high = 0.005_f64;
        let mut bp = EmaDetector::new(high, 0.001);
        bp.decay_half_life_s = 0.0; // no decay: the drop must be total
        let now = 100.0;
        let mut acc = 0.0_f64;
        // Under the threshold: nothing trips.
        for _ in 0..bp.failure_threshold.unwrap() - 1 {
            bp.on_store_failed(now);
            assert!(!bp.is_under_pressure(now), "below threshold: no pressure");
        }
        // The arming failure: pressure + drops-all (4x high, ramp 2 →
        // overshoot 3 → rate min(1, 1.5) = 1 → every store dropped).
        bp.on_store_failed(now);
        assert!(bp.is_under_pressure(now));
        for _ in 0..20 {
            assert!(
                !bp.should_store(now, &mut acc),
                "injected pressure drops every store"
            );
        }
        assert_eq!(acc, 0.0, "the accumulator is untouched at rate 1");
    }

    #[test]
    fn f462_r1b_probe_loop() {
        let high = 0.005_f64;
        let mut bp = EmaDetector::new(high, 0.001);
        let mut acc = 0.0_f64;
        // Trip.
        for _ in 0..bp.failure_threshold.unwrap() {
            bp.on_store_failed(100.0);
        }
        assert!(bp.is_under_pressure(100.0));
        // Idle: 60 s of silence at half-life 2 → 4x/2^30 ≈ 0 < low.
        assert!(!bp.is_under_pressure(160.0), "decay admits the probe");
        assert!(bp.should_store(160.0, &mut acc), "the probe store goes");
        // FAILED probe: the streak was never reset by the decay, so one
        // more failure re-arms the threshold and re-injects.
        bp.on_store_failed(160.0);
        assert!(
            bp.is_under_pressure(160.0),
            "a failed probe re-enters pressure at once"
        );
        // Decay again, then a SUCCESSFUL probe resets the streak: one
        // later failure stays under threshold, pressure stays off.
        assert!(!bp.is_under_pressure(220.0));
        bp.on_store_completed(220.0, 0.001, 1 << 20); // a fast store
        assert!(!bp.is_under_pressure(220.0));
        bp.on_store_failed(221.0);
        assert!(!bp.is_under_pressure(221.0), "the streak restarted");
    }

    #[test]
    fn f462_r1c_gates() {
        let high = 0.005_f64;
        // No threshold: failures ignored entirely.
        let mut bp = EmaDetector::new(high, 0.001);
        bp.failure_threshold = None;
        for _ in 0..10 {
            bp.on_store_failed(0.0);
        }
        assert!(
            !bp.is_under_pressure(0.0),
            "failures without a threshold are ignored"
        );
        // Failure-induced pressure decays DURING warmup.
        let mut bp = EmaDetector::new(high, 0.001);
        assert_eq!(bp.completions, 0, "still in warmup");
        bp.on_store_failed(0.0); // threshold 3 → one more
        bp.on_store_failed(0.0);
        bp.on_store_failed(0.0);
        assert!(bp.is_under_pressure(0.0));
        assert!(!bp.is_under_pressure(200.0), "warmup tier still probeable");
    }
}

// ═══════════════════════════════════════════════════════════════════
// R2 — proportional drop rate + the deterministic fractional carry
// (law: tiering/backpressure.py ThrottledDropPolicy.should_store)
// ═══════════════════════════════════════════════════════════════════

mod r2 {
    /// A throttled store gate over a pressured reading. The pressure
    /// state is an input here (the R1 detector owns how it arises).
    pub struct ThrottledGate {
        pub high: f64,
        pub ema: f64,
        pub ramp_factor: f64,
        pub accumulator: f64,
    }

    impl ThrottledGate {
        pub fn decide(&mut self, under_pressure: bool) -> bool {
            if !under_pressure {
                return true;
            }
            if self.high <= 0.0 {
                return false;
            }
            let overshoot = (self.ema - self.high).max(0.0) / self.high;
            let drop_rate = (overshoot / self.ramp_factor).min(1.0);
            if drop_rate <= 0.0 {
                return true;
            }
            if drop_rate >= 1.0 {
                return false;
            }
            self.accumulator += drop_rate;
            if self.accumulator >= 1.0 {
                self.accumulator -= 1.0;
                return false;
            }
            true
        }
    }

    #[test]
    fn f462_r2a_the_proportional_band() {
        let high = 100.0_f64;
        // Below/at the watermark: no drop (the accumulator untouched).
        let mut g = ThrottledGate {
            high,
            ema: high,
            ramp_factor: 2.0,
            accumulator: 0.0,
        };
        for _ in 0..20 {
            assert!(g.decide(true), "at exactly the watermark: no drop");
        }
        assert_eq!(g.accumulator, 0.0);
        // 2x: overshoot 1, ramp 2 → rate 0.5 → the decisions alternate.
        let mut g = ThrottledGate {
            high,
            ema: 2.0 * high,
            ramp_factor: 2.0,
            accumulator: 0.0,
        };
        let outcomes: Vec<bool> = (0..6).map(|_| g.decide(true)).collect();
        assert_eq!(outcomes, vec![true, false, true, false, true, false]);
        // 4x: overshoot 3, rate 1 → all drop, accumulator untouched.
        let mut g = ThrottledGate {
            high,
            ema: 4.0 * high,
            ramp_factor: 2.0,
            accumulator: 0.0,
        };
        for _ in 0..20 {
            assert!(!g.decide(true));
        }
        assert_eq!(g.accumulator, 0.0);
        // Not under pressure at all: admit, untouched.
        let mut g = ThrottledGate {
            high,
            ema: 10.0 * high,
            ramp_factor: 2.0,
            accumulator: 0.5,
        };
        assert!(g.decide(false));
        assert!(
            (g.accumulator - 0.5).abs() < 1e-12,
            "untouched while healthy"
        );
    }

    #[test]
    fn f462_r2b_the_carry_tracks_the_rate() {
        let high = 100.0_f64;
        let mut g = ThrottledGate {
            high,
            ema: high,
            ramp_factor: 2.0,
            accumulator: 0.0,
        };
        let rates = [
            0.25_f64, 0.25, 0.25, 0.25, 0.25, 0.25, 0.25, 0.75, 0.75, 0.1, 0.1, 0.1,
        ];
        let mut drops = 0_usize;
        let mut expected = 0.0_f64;
        for (i, rate) in rates.iter().enumerate() {
            // ema = high * (1 + 2 * rate) gives exactly this drop rate.
            g.ema = high * (1.0 + 2.0 * rate);
            if !g.decide(true) {
                drops += 1;
            }
            expected += rate;
            let err = (drops as f64 - expected).abs();
            assert!(
                err <= 1.0 + 1e-9,
                "decision {}: drops {drops} vs expected {expected:.3} — drift {err}",
                i + 1
            );
        }
    }

    #[test]
    fn f462_r2c_the_carry_survives() {
        let high = 100.0_f64;
        // Rate 0.75: first decision carries 0.75 and admits.
        let mut g = ThrottledGate {
            high,
            ema: high * 2.5,
            ramp_factor: 2.0,
            accumulator: 0.0,
        };
        assert!(g.decide(true), "0.75 < 1: admit, carry the fraction");
        assert!((g.accumulator - 0.75).abs() < 1e-12);
        // A healthy endpoint + a metric pop are NOT policy resets: the
        // fraction is policy state, not the drop counter.
        assert!(g.decide(false), "healthy: admit");
        assert!(
            (g.accumulator - 0.75).abs() < 1e-12,
            "healthy leaves the carry"
        );
        // Back under pressure at the same 0.75 rate: 0.75 + 0.75 = 1.5
        // → drop, carry 0.5.
        assert!(!g.decide(true));
        assert!((g.accumulator - 0.5).abs() < 1e-12);
        // Rate 0 (at the watermark): admit, carry untouched.
        g.ema = high;
        assert!(g.decide(true));
        assert!((g.accumulator - 0.5).abs() < 1e-12);
        // Rate 0.75 again: 0.5 + 0.75 = 1.25 → drop, carry 0.25.
        g.ema = high * 2.5;
        assert!(!g.decide(true));
        assert!((g.accumulator - 0.25).abs() < 1e-12);
        // Reset clears it (the cache-reset path).
        g.accumulator = 0.0;
        assert!(
            g.decide(true),
            "after reset the first fractional decision admits"
        );
    }
}

// ═══════════════════════════════════════════════════════════════════
// R3 — idle decay half-life, lazy on read
// (law: tiering/backpressure.py `_apply_idle_decay` + the lazy call in
// `is_under_pressure` + the warmup gate)
// ═══════════════════════════════════════════════════════════════════

mod r3 {
    pub struct Detector {
        pub high: f64,
        pub low: f64,
        pub alpha: f64,
        pub warmup_completions: usize,
        pub half_life_s: f64,
        pub ema: f64,
        pub pressured: bool,
        pub completions: usize,
        pub last_update: f64,
    }

    impl Detector {
        /// THE LAW: decay computed at the READ, anchor advanced so
        /// repeated reads never re-decay the same silence.
        pub fn is_pressured(&mut self, now: f64) -> bool {
            if self.pressured && self.completions >= self.warmup_completions {
                let dt = now - self.last_update;
                if dt > 0.0 && self.half_life_s > 0.0 {
                    self.ema *= 0.5f64.powf(dt / self.half_life_s);
                    self.last_update = now;
                }
                if self.ema < self.low {
                    self.pressured = false;
                }
            }
            self.pressured
        }

        /// THE SAMPLE PATH: the new sample blends against the stale EMA
        /// DIRECTLY — no decay before the blend.
        pub fn on_completed(&mut self, now: f64, s_per_mib: f64) {
            self.completions += 1;
            if self.completions > self.warmup_completions {
                self.ema = self.alpha * s_per_mib + (1.0 - self.alpha) * self.ema;
                self.last_update = now;
            }
        }
    }

    fn det(ema_x_high: f64) -> Detector {
        let high = 0.005_f64;
        Detector {
            high,
            low: 0.001,
            alpha: 0.15,
            warmup_completions: 10,
            half_life_s: 2.0,
            ema: ema_x_high * high,
            pressured: true,
            completions: 10,
            last_update: 0.0,
        }
    }

    #[test]
    fn f462_r3a_lazy_decay_crosses_the_water() {
        // From 2x the high watermark, low = high/5: the crossing needs
        // ~3.3 half-lives (the source docstring's own arithmetic: an EMA
        // at 2x high reaches the low water in ~6.6 s at half-life 2).
        let mut d = det(2.0);
        assert!(d.is_pressured(0.0), "no elapsed time: still pressured");
        assert!(!d.is_pressured(7.0), "~3.5 half-lives clear the pressure");
        assert!(d.ema < d.low, "the EMA itself decayed below the low water");
        // From 4x: one half-life → 2x, still far above the low water.
        let mut d = det(4.0);
        assert!(d.is_pressured(2.0), "one half-life from 4x stays pressured");
        let once = d.ema;
        assert!(d.is_pressured(2.0), "the same instant again");
        assert!(
            (d.ema - once).abs() < 1e-15,
            "no double decay of one silence"
        );
        // And the anchor advanced: a later read decays only the new dt.
        assert!(d.is_pressured(4.0), "two half-lives: 1x > low, pressured");
        assert!(!d.is_pressured(11.0), "~5.5 half-lives from 4x: cleared");
    }

    #[test]
    fn f462_r3b_the_sample_path_never_decays() {
        let mut d = det(2.0); // ema = 2x high, pressured, anchor 0
        // Four seconds of silence pass — then a completion lands at t=4.
        // THE LAW: the blend uses the STALE (un-decayed) ema:
        // ema' = alpha*sample + (1-alpha)*2x_high. Decaying first would
        // dilute the new sample's weight.
        let stale = d.ema;
        let sample = 0.0_f64; // an instant (0 s/MiB) store
        d.on_completed(4.0, sample);
        let expected = d.alpha * sample + (1.0 - d.alpha) * stale;
        assert!(
            (d.ema - expected).abs() < 1e-12,
            "the blend is against the stale value, no decay folded in"
        );
    }

    #[test]
    fn f462_r3c_the_gates() {
        let high = 0.005_f64;
        // Before warmup completes: no decay at any elapsed time.
        let mut d = Detector {
            high,
            low: 0.001,
            alpha: 0.15,
            warmup_completions: 10,
            half_life_s: 2.0,
            ema: 2.0 * high,
            pressured: true,
            completions: 0,
            last_update: 0.0,
        };
        assert!(d.is_pressured(1000.0), "warmup holds the pressure");
        assert!((d.ema - 2.0 * high).abs() < 1e-12, "the EMA untouched");
        // half_life <= 0 disables decay entirely.
        let mut d = det(2.0);
        d.half_life_s = 0.0;
        assert!(
            d.is_pressured(1000.0),
            "a non-positive half-life disables decay"
        );
        // Failure-induced pressure is carved out of the warmup gate at
        // the source (`or self._failure_tripped`) — covered by r1c.
    }
}

// ═══════════════════════════════════════════════════════════════════
// R4 — store supersedes pending probes; failed load marks resolved only
// (law: async_lookup.py `mark_miss` + `mark_present`)
// ═══════════════════════════════════════════════════════════════════

mod r4 {
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum Phase {
        Pending,
        InFlight,
        Resolved,
    }

    pub struct State {
        pub generation: u64,
        pub phase: Phase,
        pub result: Option<bool>,
        pub requests: usize,
    }

    /// The per-key lookup cache with the asymmetric invalidation law.
    pub struct Cache {
        pub states: std::collections::HashMap<String, State>,
        pub next_generation: u64,
        /// (key, generation) batches — what flush would post.
        pub queued: Vec<(String, u64)>,
        /// (key, generation, verdict) — what the worker posts back.
        pub results: Vec<(String, u64, bool)>,
        pub probes_fired: usize,
    }

    impl Cache {
        pub fn new() -> Self {
            Self {
                states: std::collections::HashMap::new(),
                next_generation: 0,
                queued: Vec::new(),
                results: Vec::new(),
                probes_fired: 0,
            }
        }

        pub fn lookup(&mut self, key: &str) -> Option<bool> {
            let gen = match self.states.get(key) {
                None => {
                    let g = self.next_generation;
                    self.next_generation += 1;
                    self.states.insert(
                        key.to_string(),
                        State {
                            generation: g,
                            phase: Phase::Pending,
                            result: None,
                            requests: 0,
                        },
                    );
                    self.queued.push((key.to_string(), g));
                    g
                }
                Some(s) => s.generation,
            };
            let s = self.states.get_mut(key).unwrap();
            s.requests += 1;
            let _ = gen;
            s.result
        }

        pub fn flush(&mut self) {
            let queued = std::mem::take(&mut self.queued);
            for (key, generation) in queued {
                let Some(s) = self.states.get(&key) else {
                    continue;
                };
                if s.generation != generation {
                    continue; // THE STALE-BATCH DROP: superseded before submit
                }
                assert!(s.phase == Phase::Pending, "flush: not pending");
                let s = self.states.get_mut(&key).unwrap();
                s.phase = Phase::InFlight;
                self.probes_fired += 1;
                // The worker answers synchronously in this model.
                self.results.push((key, generation, true));
            }
        }

        pub fn drain(&mut self) {
            let results = std::mem::take(&mut self.results);
            for (key, generation, verdict) in results {
                let Some(s) = self.states.get(&key) else {
                    continue;
                };
                if s.generation != generation {
                    continue; // THE STALE-RESULT DROP: superseded in flight
                }
                let s = self.states.get_mut(&key).unwrap();
                assert!(
                    s.result.is_none(),
                    "enqueue-once: a decided generation gets no second result"
                );
                s.result = Some(verdict);
                s.phase = Phase::Resolved;
            }
        }

        /// THE FAILED-LOAD HALF: only a RESOLVED entry may flip; the
        /// newer probe keeps its phase. No re-probe is enqueued.
        pub fn mark_miss(&mut self, keys: &[&str]) {
            for key in keys {
                if let Some(s) = self.states.get_mut(*key) {
                    if s.phase == Phase::Resolved {
                        s.result = Some(false);
                    }
                }
            }
        }

        /// THE STORE HALF: newer than every prior probe — supersede.
        pub fn mark_present(&mut self, keys: &[&str]) {
            for key in keys {
                let Some(s) = self.states.get_mut(*key) else {
                    continue;
                };
                if s.result == Some(true) {
                    continue;
                }
                if s.requests == 0 {
                    self.states.remove(*key);
                    continue;
                }
                s.generation = self.next_generation;
                self.next_generation += 1;
                s.result = Some(true);
                s.phase = Phase::Resolved;
            }
        }
    }

    impl Default for Cache {
        fn default() -> Self {
            Self::new()
        }
    }

    #[test]
    fn f462_r4a_failed_load_marks_resolved_only() {
        let mut c = Cache::new();
        assert_eq!(c.lookup("k"), None);
        c.flush();
        c.drain();
        assert_eq!(c.lookup("k"), Some(true), "the probe landed a hit");
        // THE LAW: a failed load flips the RESOLVED verdict to false —
        // and nothing else. The retry answers MISS from cache with NO
        // fresh probe.
        c.mark_miss(&["k"]);
        assert_eq!(c.lookup("k"), Some(false), "the corrected verdict");
        assert_eq!(c.queued.len(), 0, "no fresh probe enqueued");
        c.flush();
        assert_eq!(c.probes_fired, 1, "still exactly one probe ever");
        // A newer probe of the same key is untouched by a stale miss:
        // simulate the recreated-entry shape via a second key.
        assert_eq!(c.lookup("k2"), None);
        c.mark_miss(&["k2"]); // still Pending — untouched
        assert_eq!(c.states["k2"].phase, Phase::Pending);
        assert_eq!(c.states["k2"].result, None);
        // Unknown keys never plant entries.
        c.mark_miss(&["ghost"]);
        assert!(!c.states.contains_key("ghost"));
    }

    #[test]
    fn f462_r4b_the_store_supersedes() {
        let mut c = Cache::new();
        // In-flight first: flushed, the worker's answer still pending.
        assert_eq!(c.lookup("f"), None);
        c.flush();
        assert_eq!(c.states["f"].phase, Phase::InFlight);
        let f_gen = c.states["f"].generation;
        assert_eq!(c.probes_fired, 1);
        // Pending: queued this step, NOT flushed.
        assert_eq!(c.lookup("p"), None);
        assert_eq!(c.states["p"].phase, Phase::Pending);
        // THE STORE: newer information than both probes.
        c.mark_present(&["p", "f"]);
        assert_eq!(c.states["p"].result, Some(true));
        assert_eq!(c.states["p"].phase, Phase::Resolved);
        assert_eq!(c.states["f"].result, Some(true));
        assert_eq!(c.states["f"].phase, Phase::Resolved);
        assert_ne!(c.states["f"].generation, f_gen, "the generation bumped");
        // The stale pending batch entry dies at flush: no probe, no assert.
        c.flush();
        assert_eq!(c.probes_fired, 1, "the superseded probe never fired");
        // The stale in-flight result dies at drain: no overwrite, no assert.
        c.results.push(("f".into(), f_gen, false));
        c.drain();
        assert_eq!(c.states["f"].result, Some(true), "the stale result dropped");
        // An entry with NO verdict yet whose requests all finished is
        // dropped by the store (the source: an in-flight entry whose
        // requests all finished — cleanup already removed the reverse
        // index, so its late result is simply ignored).
        assert_eq!(c.lookup("o"), None);
        c.states.get_mut("o").unwrap().requests = 0;
        c.mark_present(&["o"]);
        assert!(!c.states.contains_key("o"), "the orphan dropped");
        // Unknown keys: skipped, never planted.
        c.mark_present(&["ghost"]);
        assert!(!c.states.contains_key("ghost"));
    }

    #[test]
    fn f462_r4c_one_call_mixed_phases() {
        let mut c = Cache::new();
        // Resolved: a probe delivered a miss.
        assert_eq!(c.lookup("r"), None);
        c.flush();
        c.results.pop(); // suppress the model's auto-answer
        c.results
            .push(("r".into(), c.states["r"].generation, false));
        c.drain();
        assert_eq!(c.states["r"].result, Some(false));
        // In-flight: flushed, answer suppressed.
        assert_eq!(c.lookup("i"), None);
        c.flush();
        c.results.clear();
        // Pending: queued, not flushed.
        assert_eq!(c.lookup("q"), None);
        c.mark_present(&["q", "i", "r", "ghost"]);
        for k in ["q", "i", "r"] {
            assert_eq!(c.states[k].result, Some(true), "{k} superseded");
            assert_eq!(c.states[k].phase, Phase::Resolved, "{k} resolved");
        }
        assert!(!c.states.contains_key("ghost"));
        // The stale pending batch dies at flush; the stale in-flight
        // answer dies at drain; only the two original probes ever ran.
        c.results.push(("i".into(), 0, false)); // a stale-generation fake
        c.flush();
        c.drain();
        assert_eq!(c.probes_fired, 2, "only the two flushed probes ran");
        assert_eq!(c.lookup("q"), Some(true));
        assert_eq!(c.lookup("i"), Some(true));
    }
}

// ═══════════════════════════════════════════════════════════════════
// R5 — the generation token invalidates stale async results
// (law: async_lookup.py LookupState.generation + the drain check + the
// enqueue-once assert; composes entries_109 epoch-guarded-selection-
// identity — that rule FAILS LOUD on mismatch, this DROPS silently)
// ═══════════════════════════════════════════════════════════════════

mod r5 {
    pub struct Entry {
        pub generation: u64,
        pub result: Option<bool>,
    }

    pub struct TokenCache {
        pub states: std::collections::HashMap<String, Entry>,
        pub next_generation: u64,
        pub results: Vec<(String, u64, bool)>,
        pub dropped_stale: usize,
    }

    impl TokenCache {
        pub fn new() -> Self {
            Self {
                states: std::collections::HashMap::new(),
                next_generation: 0,
                results: Vec::new(),
                dropped_stale: 0,
            }
        }

        pub fn lookup(&mut self, key: &str) -> Option<bool> {
            if !self.states.contains_key(key) {
                let g = self.next_generation;
                self.next_generation += 1;
                self.states.insert(
                    key.to_string(),
                    Entry {
                        generation: g,
                        result: None,
                    },
                );
                self.enqueue_once(key, g);
            }
            self.states[key].result
        }

        /// The enqueue-once law: one enqueue per generation, here
        /// simulated by the worker answering exactly once.
        fn enqueue_once(&mut self, key: &str, generation: u64) {
            self.results.push((key.to_string(), generation, true));
        }

        /// THE LAW: compare tokens; a mismatch DROPS (silently, counted).
        pub fn drain(&mut self) {
            let results = std::mem::take(&mut self.results);
            for (key, generation, verdict) in results {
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

        /// Cleanup + re-lookup: the recreated key mints a NEW generation.
        pub fn cleanup_and_relookup(&mut self, key: &str) {
            self.states.remove(key);
            self.lookup(key);
        }
    }

    impl Default for TokenCache {
        fn default() -> Self {
            Self::new()
        }
    }

    #[test]
    fn f462_r5a_the_stale_result_drops() {
        let mut c = TokenCache::new();
        assert_eq!(c.lookup("k"), None);
        let stale_gen = c.states["k"].generation;
        // Simulate cleanup + re-lookup: a NEW generation.
        c.cleanup_and_relookup("k");
        let new_gen = c.states["k"].generation;
        assert_ne!(stale_gen, new_gen, "the recreated key mints a new token");
        // A forged stale result for the OLD generation lands in the
        // queue; drain applies the current generation's result and drops
        // BOTH stale ones (the old generation's own queued answer dies
        // beside the forgery — that IS the law working).
        c.results.push(("k".into(), stale_gen, false));
        c.drain();
        assert_eq!(c.dropped_stale, 2, "both stale-generation results dropped");
        assert_eq!(
            c.states["k"].result,
            Some(true),
            "the current result landed"
        );
    }

    #[test]
    fn f462_r5b_tokens_are_opaque_and_key_scoped() {
        let mut c = TokenCache::new();
        assert_eq!(c.lookup("a"), None);
        assert_eq!(c.lookup("b"), None);
        let ga = c.states["a"].generation;
        let gb = c.states["b"].generation;
        assert_ne!(
            ga, gb,
            "each key's token is minted from the monotone counter"
        );
        // Bump ONLY a's token (the store-supersede shape): b's results
        // are unaffected — equality comparison, no ordering.
        c.states.get_mut("a").unwrap().generation = c.next_generation;
        c.next_generation += 1;
        c.drain();
        assert_eq!(c.states["b"].result, Some(true), "b's token untouched");
        assert_eq!(c.dropped_stale, 1, "a's old result dropped, b's applied");
    }

    #[test]
    fn f462_r5c_enqueue_once_trips() {
        let mut c = TokenCache::new();
        assert_eq!(c.lookup("k"), None);
        c.drain();
        assert_eq!(c.states["k"].result, Some(true), "decided exactly once");
        assert!(c.results.is_empty(), "no second result pending");
        // A stray duplicate for the DECIDED generation violates the
        // invariant — the assert trips LOUD (caught here).
        let generation = c.states["k"].generation;
        c.results.push(("k".into(), generation, true));
        let trip = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            c.drain();
        }));
        assert!(trip.is_err(), "the duplicate result must trip the assert");
    }
}

// ═══════════════════════════════════════════════════════════════════
// R6 — the lookup pending deadline force-miss fall-forward
// (law: p2p/session/server.py `_ActiveLookup` + `_resolve_pending_lookups`
// + `_LOOKUP_PENDING_TIMEOUT_S = 5.0`)
// ═══════════════════════════════════════════════════════════════════

mod r6 {
    pub struct ActiveLookup {
        /// Wire order, preserved for the aggregate response.
        pub keys: Vec<String>,
        pub resolved: std::collections::HashMap<String, bool>,
        pub pending: std::collections::VecDeque<String>,
        /// Absolute monotonic deadline, fixed at ENQUEUE time.
        pub deadline: f64,
        pub response_sent: Option<Vec<bool>>,
        pub pinned: Vec<String>,
        pub finished: bool,
    }

    impl ActiveLookup {
        pub fn new(keys: &[&str], enqueued_at: f64, timeout_s: f64) -> Self {
            Self {
                keys: keys.iter().map(|s| s.to_string()).collect(),
                resolved: std::collections::HashMap::new(),
                pending: keys.iter().map(|s| s.to_string()).collect(),
                deadline: enqueued_at + timeout_s,
                response_sent: None,
                pinned: Vec::new(),
                finished: false,
            }
        }

        /// One re-poll pass: real answers settle; the deadline
        /// force-resolves the rest; finalize when nothing is pending.
        pub fn re_poll(
            &mut self,
            now: f64,
            answers: &std::collections::HashMap<String, bool>,
            timeout_s: f64,
        ) {
            let pending: Vec<String> = self.pending.drain(..).collect();
            for k in pending {
                match answers.get(&k) {
                    Some(&hit) => {
                        self.resolved.insert(k.clone(), hit);
                        if hit {
                            self.pinned.push(k);
                        }
                    }
                    None => self.pending.push_back(k),
                }
            }
            if !self.pending.is_empty() && now >= self.deadline {
                // THE FORCE-MISS: never pinned, resolved to false.
                for k in self.pending.drain(..) {
                    self.resolved.insert(k, false);
                }
            }
            if self.pending.is_empty() && self.response_sent.is_none() {
                let hits: Vec<bool> = self.keys.iter().map(|k| self.resolved[k]).collect();
                self.response_sent = Some(hits);
                self.finished = true;
            }
            let _ = timeout_s;
        }
    }

    fn map(pairs: &[(&str, bool)]) -> std::collections::HashMap<String, bool> {
        pairs.iter().map(|(k, v)| (k.to_string(), *v)).collect()
    }

    #[test]
    fn f462_r6a_the_deadline_force_miss() {
        let timeout = 5.0_f64;
        let mut lk = ActiveLookup::new(&["hA"], 100.0, timeout);
        // First serve: nothing resolves — parked, no response.
        lk.re_poll(100.0, &map(&[]), timeout);
        assert!(lk.response_sent.is_none(), "parked: nothing yet");
        // Past the deadline: force-MISS, never pinned, one response.
        lk.re_poll(100.0 + timeout + 0.1, &map(&[]), timeout);
        let hits = lk.response_sent.expect("the aggregate fired");
        assert_eq!(hits, vec![false], "the pending key force-MISS");
        assert!(lk.pinned.is_empty(), "a forced key is never pinned");
        assert!(lk.finished, "the synthetic request finished");
    }

    #[test]
    fn f462_r6b_early_settle() {
        let timeout = 5.0_f64;
        let mut lk = ActiveLookup::new(&["a", "b"], 0.0, timeout);
        lk.re_poll(0.0, &map(&[("a", true), ("b", false)]), timeout);
        let hits = lk
            .response_sent
            .expect("all settled: the aggregate fires now");
        assert_eq!(hits, vec![true, false]);
        assert_eq!(lk.pinned, vec!["a".to_string()], "only the hit pinned");
        assert!(lk.finished);
    }

    #[test]
    fn f462_r6c_mixed_then_deadline() {
        let timeout = 5.0_f64;
        let mut lk = ActiveLookup::new(&["h1", "h2", "h3"], 0.0, timeout);
        // Poll 1: h1 hits; h2/h3 stay pending.
        lk.re_poll(1.0, &map(&[("h1", true)]), timeout);
        assert!(lk.response_sent.is_none());
        assert_eq!(lk.pinned, vec!["h1".to_string()]);
        // Poll 2 past the deadline: h2/h3 forced false; ONE response in
        // the original wire order.
        lk.re_poll(timeout + 1.0, &map(&[]), timeout);
        let hits = lk.response_sent.clone().expect("one aggregate response");
        assert_eq!(hits, vec![true, false, false], "wire order preserved");
        assert_eq!(lk.pinned, vec!["h1".to_string()]);
        // Idempotent: a later poll sends nothing more.
        lk.re_poll(timeout + 2.0, &map(&[("h3", true)]), timeout);
        assert_eq!(lk.response_sent.as_ref().unwrap().len(), 3);
    }
}

// ═══════════════════════════════════════════════════════════════════
// R7 — ack-only-after-writes-cannot-land
// (law: p2p/session/session.py `_on_connect`/`_pending_registration` +
// p2p/session/server.py `_drain_abort` + p2p/data/base.py
// `add_remote_peer_async`)
// ═══════════════════════════════════════════════════════════════════

mod r7 {
    use std::collections::HashMap;

    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum RegState {
        Pending,
        Landed,
        Failed,
    }

    pub struct Session {
        pub peer: String,
        pub registration: Option<RegState>,
        pub inflight: HashMap<u64, ()>,
        pub cancel_calls: Vec<(u64, &'static str)>,
        pub pending_abort: Option<(String, u64, f64)>,
        pub sent: Vec<&'static str>,
        pub dead: bool,
        pub slow_logged: bool,
    }

    const CONNECT_ACK: &str = "ConnectAck";
    const ABORT_ACK: &str = "AbortAck";
    const DISCONNECT: &str = "Disconnect";
    const DRAIN_TIMEOUT_S: f64 = 30.0;

    impl Session {
        pub fn new(peer: &str) -> Self {
            Self {
                peer: peer.to_string(),
                registration: None,
                inflight: HashMap::new(),
                cancel_calls: Vec::new(),
                pending_abort: None,
                sent: Vec::new(),
                dead: false,
                slow_logged: false,
            }
        }

        /// THE CONNECT HALF: registration starts ASYNC; the ack is
        /// deferred to the poll that sees it land.
        pub fn on_connect(&mut self) {
            self.registration = Some(RegState::Pending);
        }

        /// A poll pass: drive the registration + any parked abort drain.
        pub fn poll(&mut self, now: f64) {
            match self.registration {
                Some(RegState::Pending) => {
                    // In-flight registration keeps the session busy —
                    // `has_pending_work` in the source — but no ack.
                }
                Some(RegState::Landed) => {
                    if !self.sent.contains(&CONNECT_ACK) && !self.dead {
                        self.sent.push(CONNECT_ACK);
                    }
                    self.registration = None;
                }
                Some(RegState::Failed) => {
                    if !self.dead {
                        self.dead = true;
                        self.sent.push(DISCONNECT);
                    }
                    self.registration = None;
                }
                None => {}
            }
            if let Some((_, _, started_at)) = self.pending_abort {
                self.drain_abort_once(now, started_at);
            }
        }

        /// One wait-mode drain attempt for a parked abort.
        fn drain_abort_once(&mut self, now: f64, started_at: f64) {
            // Rate-limited wait-mode cancel of every in-flight tid.
            let tids: Vec<u64> = self.inflight.keys().copied().collect();
            for tid in tids {
                self.cancel_calls.push((tid, "wait"));
            }
            // Only terminal tids (the transport popped them) leave the
            // registry; a still-running one is NEVER force-released.
            self.inflight.retain(|tid, _| {
                // the model: the test removes terminal tids directly
                let _ = tid;
                true
            });
            if self.inflight.is_empty() {
                self.sent.push(ABORT_ACK);
                self.pending_abort = None;
                return;
            }
            if now - started_at >= DRAIN_TIMEOUT_S && !self.slow_logged {
                self.slow_logged = true; // the source logs a warning here
            }
        }

        pub fn on_abort(&mut self, req: &str, round: u64, now: f64) {
            self.pending_abort = Some((req.to_string(), round, now));
            self.drain_abort_once(now, now);
        }

        /// The transport's terminal report: the tid leaves the registry.
        pub fn transport_reported_terminal(&mut self, tid: u64) {
            self.inflight.remove(&tid);
        }

        pub fn has_pending_work(&self) -> bool {
            self.registration == Some(RegState::Pending) || self.pending_abort.is_some()
        }
    }

    #[test]
    fn f462_r7a_connect_ack_held_until_registration_lands() {
        let mut s = Session::new("peer:1");
        s.on_connect();
        assert_eq!(s.registration, Some(RegState::Pending));
        s.poll(0.0);
        assert!(
            !s.sent.contains(&CONNECT_ACK),
            "the ack must not precede registration"
        );
        assert!(
            s.has_pending_work(),
            "in-flight registration keeps the engine ticking"
        );
        // The registration lands: the NEXT poll acks.
        s.registration = Some(RegState::Landed);
        s.poll(1.0);
        assert!(s.sent.contains(&CONNECT_ACK), "acked once it landed");
        // A FAILED registration rejects the peer instead of acking.
        let mut s = Session::new("peer:2");
        s.on_connect();
        s.registration = Some(RegState::Failed);
        s.poll(1.0);
        assert!(s.dead);
        assert_eq!(s.sent, vec![DISCONNECT], "disconnect, never ack");
        assert!(!s.sent.contains(&CONNECT_ACK));
    }

    #[test]
    fn f462_r7b_abort_ack_after_drain() {
        let mut s = Session::new("peer:3");
        s.on_connect();
        s.registration = Some(RegState::Landed);
        s.poll(0.0);
        s.inflight.insert(42, ());
        s.on_abort("req-1", 0, 10.0);
        assert!(
            !s.sent.contains(&ABORT_ACK),
            "an in-flight transfer holds the ack"
        );
        // The transport reports the transfer terminal: the next drain acks.
        s.transport_reported_terminal(42);
        s.poll(11.0);
        assert_eq!(
            s.sent.iter().filter(|m| **m == ABORT_ACK).count(),
            1,
            "the abort ack fires exactly once"
        );
        assert!(s.pending_abort.is_none(), "the parked abort completed");
    }

    #[test]
    fn f462_r7c_never_force_release() {
        let mut s = Session::new("peer:4");
        s.on_connect();
        s.registration = Some(RegState::Landed);
        s.poll(0.0);
        s.inflight.insert(7, ());
        s.on_abort("req-2", 0, 0.0);
        // Past the drain deadline with the transfer still running: no
        // force release, no ack, the retries stay wait-mode.
        for now in [DRAIN_TIMEOUT_S + 1.0, DRAIN_TIMEOUT_S + 60.0] {
            s.poll(now);
            assert!(s.inflight.contains_key(&7), "never force-released");
            assert!(!s.sent.contains(&ABORT_ACK), "no ack while it runs");
            assert!(
                s.cancel_calls.iter().all(|(_, m)| *m == "wait"),
                "wait-mode only"
            );
        }
        assert!(s.slow_logged, "the slow drain is logged, still held");
        // When the transport finally reports it terminal, the ack follows.
        s.transport_reported_terminal(7);
        s.poll(DRAIN_TIMEOUT_S + 61.0);
        assert_eq!(s.sent.iter().filter(|m| **m == ABORT_ACK).count(), 1);
    }
}
