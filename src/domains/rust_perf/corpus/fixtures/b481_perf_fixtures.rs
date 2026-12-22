//! Batch 481 `rust_perf` fixture preflight — the magnitude tiered-MoE
//! streamed-serving distill (Plan 460 / Research 494). Source:
//! magnitudedev/magnitude @
//! `328b2962a82bd199ff9a14c27915c971b7458e64` (Apache-2.0; T0 detached at
//! the pin, HEAD == pin verified; mining scope `inference/` ONLY).
//! ORIGINAL MODELS ONLY — every LAW re-authored here as a neutral
//! std-only model, never upstream code (the transcription law binds even
//! though the upstream IS Rust: the fixtures are original reproductions
//! of the MECHANISMS, zero source pasted).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b481_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
#![allow(dead_code)]
//!
//! Arms (the four-arm discipline per rule):
//! - `f481_r1a`  the TWO-REGIME PAIR arm: a regime-epoch price window
//!   refuses a read at a newer regime (None BY CONSTRUCTION) while a
//!   content-keyed derived artifact SURVIVES the same sweep when its
//!   content key still holds (kwemu's pole) — both correct, disjoint
//!   regimes (G1 the pair).
//! - `f481_r1b`  the fresh-window arm: a count at a newer regime starts a
//!   fresh window (the stale samples never blend into the new regime).
//! - `f481_r1c`  the tamper: a price table keyed WITHOUT the regime leaks
//!   a pre-resize price across a capacity resize (the defect arm — the
//!   stale read must be OBSERVED, never clamped away).
//! - `f481_r2a`  the raw-f64 reproducer: one advance across power-of-two
//!   steps loses 1 ULP in the difference (0.9999999999998863) while the
//!   whole+frac shape stays exact — the source's own F-049 trick.
//! - `f481_r2b`  the exactness arm: add's fractional carry + `from_ratio`'s
//!   whole/remainder composition stay exact; the whole-token invariant
//!   holds through a mixed advance sequence.
//! - `f481_r2c`  the tamper: a normalized-only frac clock (whole folded
//!   into the fraction) drifts the same invariant (the defect arm).
//! - `f481_r3a`  the one-shot prior arm: unmeasured reads the bound 1,
//!   the first outcome MEASURES it, and the row never returns to
//!   unjudged across many empty epochs (rate + growing age held).
//! - `f481_r3b`  the caller-bound arm: the unmeasured read is OPTION-
//!   valued — the caller applies the bound, so a measured 0.0 and an
//!   unmeasured key are distinguishable (the never silently-filled
//!   contract).
//! - `f481_r3c`  the tamper: the lazy silent-fallback resurrects the
//    optimistic bound after measurement (the defect arm — the resurrected
//!   prior is OBSERVED as the wrong live value).
//! - `f481_r4a`  the expiry + two-sided read arm: the live read expires
//!   to None past the staleness window while the raw judged history
//!   stays readable (the honesty half).
//! - `f481_r4b`  the reprobe arm: the fresh probe stands on its own
//!   verdict (no frozen-tally blend), the window backs off x2 clamped
//!   [base, 8x base] while probes fall, and resets to base when one
//!   stands.
//! - `f481_r4c`  the tamper: a never-expiring table serves a frozen 0.0
//!   live forever (the defect arm — the trap is OBSERVED).

// ── f481_r1 models ──────────────────────────────────────────────────────
mod r1 {
    /// The regime pole: measured windows keyed by the epoch they were
    /// measured in; a read at a newer epoch refuses by construction.
    #[derive(Default)]
    pub struct RegimePricer {
        pub regime: u64,
        pub windows: std::collections::HashMap<u32, (u64, Option<f64>)>,
    }

    impl RegimePricer {
        pub fn advance_regime(&mut self) {
            self.regime += 1;
        }

        pub fn learn(&mut self, key: u32, seconds: f64) {
            let e = self.windows.entry(key).or_insert((self.regime, None));
            if e.0 < self.regime {
                *e = (self.regime, None); // fresh window at the new regime
            }
            e.1 = Some(seconds);
        }

        /// None = inapplicable at the current regime (never serve stale).
        pub fn price(&self, key: u32) -> Option<f64> {
            let (measured_regime, seconds) = self.windows.get(&key)?;
            if self.regime > *measured_regime {
                return None;
            }
            *seconds
        }
    }

    /// The content pole (kwemu's twin): a derived artifact whose content
    /// key still holds SURVIVES a coarse invalidation sweep.
    #[derive(Default)]
    pub struct ContentCache {
        pub generation: u64,
        pub artifacts: std::collections::HashMap<String, (u64, String)>, // key -> (content_hash, artifact)
    }

    impl ContentCache {
        pub fn sweep_coarse_invalidation(&mut self) {
            self.generation += 1; // everything revalidates against its content
        }

        pub fn put(&mut self, key: &str, content_hash: u64, artifact: &str) {
            self.artifacts
                .insert(key.to_string(), (content_hash, artifact.to_string()));
        }

        /// Revalidate by content: a matching content hash survives the sweep.
        pub fn get(&self, key: &str, content_hash: u64) -> Option<&str> {
            let (hash, artifact) = self.artifacts.get(key)?;
            if *hash == content_hash {
                Some(artifact)
            } else {
                None
            }
        }
    }

    /// The tamper: entity-only keys — no regime in the key or the value.
    #[derive(Default)]
    pub struct StaleLeak {
        pub prices: std::collections::HashMap<u32, f64>,
    }

    impl StaleLeak {
        pub fn learn(&mut self, key: u32, seconds: f64) {
            self.prices.insert(key, seconds);
        }

        pub fn price(&self, key: u32) -> Option<f64> {
            self.prices.get(&key).copied() // serves ANY vintage
        }
    }
}

// ── f481_r2 models ──────────────────────────────────────────────────────
mod r2 {
    /// The exact shape: whole + normalized frac.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    pub struct Tokens {
        pub whole: u64,
        pub frac: f64,
    }

    impl Tokens {
        pub fn new(tokens: f64) -> Self {
            assert!(tokens.is_finite() && tokens >= 0.0);
            let floor = tokens.floor();
            let whole = floor as u64;
            let frac = tokens - floor;
            if frac >= 1.0 {
                Self {
                    whole: whole + 1,
                    frac: 0.0,
                }
            } else {
                Self { whole, frac }
            }
        }

        pub fn from_ratio(whole: u64, numerator: u64, denominator: u32) -> Self {
            assert!(denominator > 0);
            let denom = u64::from(denominator);
            let total = whole + numerator / denom;
            Self {
                whole: total,
                frac: (numerator % denom) as f64 / denom as f64,
            }
        }

        pub fn add(self, rhs: Self) -> Self {
            let mut whole = self.whole.saturating_add(rhs.whole);
            let sum = self.frac + rhs.frac;
            let frac = if sum >= 1.0 {
                whole = whole.saturating_add(1);
                sum - 1.0
            } else {
                sum
            };
            Self { whole, frac }
        }

        pub fn get(self) -> f64 {
            self.whole as f64 + self.frac
        }
    }

    /// The tamper: whole folded into one f64 "normalized" accumulator.
    #[derive(Clone, Copy, Debug, Default)]
    pub struct NaiveClock {
        pub pos: f64,
    }

    impl NaiveClock {
        pub fn advance(&mut self, tokens: f64) {
            self.pos += tokens;
        }
    }
}

// ── f481_r3 models ──────────────────────────────────────────────────────
mod r3 {
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub enum Judgement {
        Unjudged,
        Judged { rate: f64, age_tokens: f64 },
    }

    #[derive(Default)]
    pub struct Rates {
        pub rows: std::collections::HashMap<u32, Judgement>,
    }

    impl Rates {
        /// Option-valued: the CALLER applies the bound 1 to None.
        pub fn judged(&self, key: u32) -> Option<(f64, f64)> {
            match self.rows.get(&key) {
                Some(Judgement::Judged { rate, age_tokens }) => Some((*rate, *age_tokens)),
                _ => None,
            }
        }

        /// The first outcome flips permanently; Unjudged never returns.
        pub fn count(&mut self, key: u32, used: bool, now_tokens: f64) {
            let n = usize::from(used) as f64 + 1.0;
            let rate = match self.rows.get(&key) {
                Some(Judgement::Judged { rate, .. }) => *rate,
                _ => (n - 1.0) / n,
            };
            self.rows.insert(
                key,
                Judgement::Judged {
                    rate,
                    age_tokens: now_tokens,
                },
            );
        }

        pub fn age(&mut self, key: u32, tokens_since: f64) {
            if let Some(Judgement::Judged { age_tokens, .. }) = self.rows.get_mut(&key) {
                *age_tokens += tokens_since;
            }
        }
    }

    /// The tamper: a measured row falls BACK to the optimistic bound
    /// whenever its window is silent.
    #[derive(Default)]
    pub struct FallbackRates {
        pub measured: std::collections::HashMap<u32, f64>,
    }

    impl FallbackRates {
        pub fn count(&mut self, key: u32, used: bool) {
            let n = usize::from(used) as f64 + 1.0;
            let prev = self.measured.get(&key).copied().unwrap_or(1.0);
            self.measured
                .insert(key, (prev * (n - 1.0) + f64::from(used)) / n);
        }

        /// DEFECT: silence resurrects the optimistic prior forever.
        pub fn live_rate(&self, key: u32, silent: bool) -> f64 {
            if silent {
                return 1.0;
            }
            self.measured.get(&key).copied().unwrap_or(1.0)
        }
    }
}

// ── f481_r4 models ──────────────────────────────────────────────────────
mod r4 {
    #[derive(Clone, Copy, Debug)]
    pub struct Row {
        pub rate: f64,
        pub age_tokens: f64,
        pub stale_after: f64,
    }

    pub struct LiveRates {
        pub rows: std::collections::HashMap<u32, Row>,
        pub base: f64,
        pub max: f64,
    }

    impl LiveRates {
        pub fn new(base: f64) -> Self {
            Self {
                rows: std::collections::HashMap::new(),
                base,
                max: base * 8.0,
            }
        }

        pub fn count(&mut self, key: u32, used: bool, now_tokens: f64) {
            let (base, max) = (self.base, self.max);
            let e = self.rows.entry(key).or_insert(Row {
                rate: 1.0,
                age_tokens: now_tokens,
                stale_after: base,
            });
            let expired = now_tokens - e.age_tokens >= e.stale_after;
            if expired {
                // THE DROP: the fresh probe stands on its own verdict.
                e.rate = f64::from(used);
                e.stale_after = if used {
                    base
                } else {
                    (e.stale_after * 2.0).clamp(base, max)
                };
            } else {
                let n = usize::from(used) as f64 + 1.0;
                e.rate = (e.rate * (n - 1.0) + f64::from(used)) / n;
            }
            e.age_tokens = now_tokens;
        }

        /// The LIVE read expires past the window.
        pub fn live_rate(&self, key: u32, now_tokens: f64) -> Option<f64> {
            let r = self.rows.get(&key)?;
            if now_tokens - r.age_tokens >= r.stale_after {
                return None;
            }
            Some(r.rate)
        }

        /// The RAW read: history preserved beside the live read.
        pub fn judged_rate(&self, key: u32) -> Option<f64> {
            self.rows.get(&key).map(|r| r.rate)
        }
    }

    /// The tamper: no expiry — the frozen rate serves live forever.
    #[derive(Default)]
    pub struct FrozenRates {
        pub rows: std::collections::HashMap<u32, f64>,
    }

    impl FrozenRates {
        pub fn count(&mut self, key: u32, used: bool) {
            let n = usize::from(used) as f64 + 1.0;
            let prev = self.rows.get(&key).copied().unwrap_or(1.0);
            self.rows
                .insert(key, (prev * (n - 1.0) + f64::from(used)) / n);
        }

        pub fn live_rate(&self, key: u32) -> Option<f64> {
            self.rows.get(&key).copied()
        }
    }
}

// ── f481_r1a — the two-regime pair ──────────────────────────────────────
#[test]
fn f481_r1a_regime_invalidates_while_content_revalidates() {
    use r1::{ContentCache, RegimePricer};

    // The regime pole: a resize advances the epoch; the pre-resize price
    // is inapplicable BY CONSTRUCTION.
    let mut pricer = RegimePricer::default();
    pricer.learn(7, 0.002);
    assert_eq!(pricer.price(7), Some(0.002), "current-regime read serves");
    pricer.advance_regime(); // the tier resize
    assert_eq!(
        pricer.price(7),
        None,
        "a newer regime refuses by construction"
    );

    // The content pole (kwemu's): a coarse invalidation sweep does NOT
    // kill a derived artifact whose content key still holds.
    let mut cache = ContentCache::default();
    cache.put("plan.bin", 0xABCD, "artifact-v1");
    cache.sweep_coarse_invalidation();
    assert_eq!(
        cache.get("plan.bin", 0xABCD),
        Some("artifact-v1"),
        "content-matching artifact survives the sweep"
    );
    assert_eq!(
        cache.get("plan.bin", 0xDEAD),
        None,
        "content drift revalidates to miss"
    );

    // THE PAIR: both behaviors are correct in their own regimes — a
    // measurement's validity depends on the WORLD (regime), a derived
    // artifact's on its CONTENT.
}

// ── f481_r1b — the fresh-window count ───────────────────────────────────
#[test]
fn f481_r1b_count_at_newer_regime_starts_fresh() {
    use r1::RegimePricer;

    let mut pricer = RegimePricer::default();
    pricer.learn(1, 0.010);
    pricer.advance_regime();
    pricer.learn(1, 0.004); // the first count at the new regime
    assert_eq!(
        pricer.price(1),
        Some(0.004),
        "the new regime's own price serves"
    );
    // The stale 0.010 never blends: the fresh window replaced it whole.
    let (_, seconds) = pricer.windows[&1];
    assert_eq!(seconds, Some(0.004));
}

// ── f481_r1c — the stale-leak tamper ────────────────────────────────────
#[test]
fn f481_r1c_tamper_entity_key_leaks_across_resize() {
    use r1::StaleLeak;

    let mut cache = StaleLeak::default();
    cache.learn(7, 0.002); // measured pre-resize
    // THE RESIZE changes the physical regime (every miss now streams
    // from a deeper tier). The entity-only key serves the fiction:
    assert_eq!(
        cache.price(7),
        Some(0.002),
        "the tamper OBSERVES the stale leak — a post-resize plan priced 0.002 when the real miss cost changed"
    );
}

// ── f481_r2a — the raw-f64 1-ULP reproducer ─────────────────────────────
#[test]
fn f481_r2a_raw_f64_loses_one_unit_across_powers_of_two() {
    use r2::Tokens;

    // The source's own reproducer (commit F-049): 1024-step (2/3-class)
    // and 2048-step (1/3-class) advances.
    let raw_1023 = 1023.0_f64 + 2.0 / 3.0;
    assert_eq!(
        (raw_1023 + 1.0) - raw_1023,
        0.9999999999998863_f64,
        "raw f64 loses 1 ULP of a whole token across 2^10"
    );
    let raw_2047 = 2047.0_f64 + 1.0 / 3.0;
    assert!(
        (raw_2047 + 1.0) - raw_2047 < 1.0,
        "raw f64 loses a whole token across 2^11"
    );

    // The whole+frac shape: the same advance is EXACT — asserted in the
    // exact representation (a fused f64 difference would re-introduce
    // the very rounding the law exists to kill).
    let t = Tokens::new(raw_1023);
    let advanced = t.add(Tokens::new(1.0));
    assert_eq!(
        advanced.whole - t.whole,
        1,
        "the whole-token invariant holds by construction"
    );
    assert_eq!(advanced.frac, t.frac, "the frac passes through untouched");
    // `since` in the exact shape = whole diff + frac diff — exactly 1.
    let since = Tokens {
        whole: advanced.whole - t.whole,
        frac: advanced.frac - t.frac,
    };
    assert_eq!(
        (since.whole, since.frac),
        (1, 0.0),
        "the difference is exactly one token"
    );
}

// ── f481_r2b — from_ratio + add exactness ───────────────────────────────
#[test]
fn f481_r2b_from_ratio_and_add_carry_exact() {
    use r2::Tokens;

    // A verify step's mean advance: minimum 1 + 3 accepted over 2 requests
    // = 1 + 1.5 = 2.5 tokens (the source's own from_ratio(1, rows, requests)).
    let step = Tokens::from_ratio(1, 3, 2);
    assert_eq!(
        (step.whole, step.frac),
        (2, 0.5),
        "ratio composed whole + exact remainder"
    );

    // Fractional carry: 0.75 + 0.75 carries into the whole.
    let a = Tokens {
        whole: 5,
        frac: 0.75,
    };
    let b = Tokens {
        whole: 3,
        frac: 0.75,
    };
    let sum = a.add(b);
    assert_eq!(
        (sum.whole, sum.frac),
        (9, 0.5),
        "the carry lands in whole, frac stays < 1"
    );

    // A mixed advance sequence keeps the whole-token invariant per step:
    // a 1.25-token step (minimum 1 + 1/4) gains one or two whole tokens,
    // asserted in the exact representation.
    let mut pos = Tokens::new(raw_clock());
    for _ in 0..64 {
        let before = pos;
        pos = pos.add(Tokens::from_ratio(1, 1, 4)); // exactly 1.25 tokens
        let whole_gain = pos.whole - before.whole;
        assert!(
            pos.frac < 1.0,
            "frac stays normalized (< 1) after every step"
        );
        assert!(
            pos.whole > before.whole || (pos.whole == before.whole && pos.frac >= before.frac),
            "the clock never moves backward"
        );
        assert!(
            (1..=2).contains(&whole_gain),
            "each 1.25 advance gains one or two whole tokens exactly, got {whole_gain}"
        );
    }
}

fn raw_clock() -> f64 {
    1023.0 + 2.0 / 3.0
}

// ── f481_r2c — the normalized-only tamper ───────────────────────────────
#[test]
fn f481_r2c_tamper_naive_accumulator_drifts_the_invariant() {
    use r2::{NaiveClock, Tokens};

    let mut naive = NaiveClock::default();
    let mut exact = Tokens::default();
    let step = 2.0 / 3.0;
    for _ in 0..4096 {
        naive.advance(step);
        exact = exact.add(Tokens::new(step));
    }
    // The naive accumulator's position drifts from the exact one.
    let drift = (naive.pos - exact.get()).abs();
    assert!(
        drift > 0.0,
        "the tamper OBSERVES the drift: naive f64 accumulation diverges from the exact clock by {drift}"
    );
    // And the exact clock stays on the closed form: 4096 * (2/3) = 2730.666...
    let expected_whole = 4096_u64 * 2 / 3;
    let expected_rem = (4096_u64 % 3) as f64 * (2.0 / 3.0);
    assert_eq!(
        exact.whole, expected_whole,
        "the exact whole matches the closed form"
    );
    assert!(
        (exact.frac - expected_rem.fract()).abs() < 1e-9,
        "the exact frac matches"
    );
}

// ── f481_r3a — the one-shot prior lifecycle ─────────────────────────────
#[test]
fn f481_r3a_bound_once_then_measured_forever() {
    use r3::Rates;

    let mut rates = Rates::default();
    assert_eq!(
        rates.judged(1),
        None,
        "unmeasured reads None — the caller applies the bound"
    );

    // The first outcome MEASURES the key.
    rates.count(1, false, 10.0);
    let (rate, _) = rates.judged(1).expect("measured after the first outcome");
    assert!(
        (rate - 0.0).abs() < 1e-12,
        "0 successes over the trial window"
    );

    // Many empty epochs: never returns to unjudged, keeps its rate, ages.
    for step in 1..=100_u64 {
        rates.age(1, f64::from(step as u32) * 0.0 + 1.0);
    }
    let (rate, age) = rates.judged(1).expect("never returns to unjudged");
    assert!(
        (rate - 0.0).abs() < 1e-12,
        "keeps its last measured rate across empty epochs"
    );
    assert!(age > 10.0, "age grows while silent");
}

// ── f481_r3b — the option-valued caller-bound contract ──────────────────
#[test]
fn f481_r3b_unmeasured_is_option_valued_never_a_number() {
    use r3::Rates;

    let mut rates = Rates::default();
    // A measured 0.0 and an unmeasured key are DISTINGUISHABLE.
    rates.count(2, false, 5.0);
    assert_eq!(
        rates.judged(2),
        Some((0.0, 5.0)),
        "measured-zero is a value"
    );
    assert_eq!(
        rates.judged(3),
        None,
        "unmeasured is absence — the caller applies the bound 1"
    );

    // The admission reads: unmeasured admits (bound 1), measured-zero refuses.
    let admit = |judged: Option<(f64, f64)>| judged.map_or(1.0, |(rate, _)| rate) >= 1.0;
    assert!(
        admit(rates.judged(3)),
        "the unmeasured key admits once (bound 1)"
    );
    assert!(
        !admit(rates.judged(2)),
        "the measured-zero key refuses — no bound resurrection"
    );
}

// ── f481_r3c — the resurrected-prior tamper ─────────────────────────────
#[test]
fn f481_r3c_tamper_silent_fallback_resurrects_the_bound() {
    use r3::FallbackRates;

    let mut rates = FallbackRates::default();
    rates.count(9, false); // measured 0.0
    assert!((rates.live_rate(9, false) - 0.0).abs() < 1e-12);
    // THE DEFECT: silence resurrects the optimistic 1.0 forever.
    assert_eq!(
        rates.live_rate(9, true),
        1.0,
        "the tamper OBSERVES the resurrected prior — a measured-0.0 row served as optimistic-1.0 the moment it goes silent"
    );
}

// ── f481_r4a — the expiry + two-sided read ──────────────────────────────
#[test]
fn f481_r4a_live_expires_while_raw_history_preserved() {
    use r4::LiveRates;

    let mut rates = LiveRates::new(32.0);
    rates.count(2, false, 0.0); // measured 0.0 at token 0
    assert_eq!(
        rates.live_rate(2, 31.0),
        Some(0.0),
        "fresh before the window"
    );
    assert_eq!(
        rates.live_rate(2, 32.0),
        None,
        "expired AT the window (age >= stale_after)"
    );
    assert_eq!(
        rates.judged_rate(2),
        Some(0.0),
        "raw history preserved beside the live read"
    );
}

// ── f481_r4b — the reprobe ladder ───────────────────────────────────────
#[test]
fn f481_r4b_reprobe_stands_alone_and_backs_off() {
    use r4::LiveRates;

    let mut rates = LiveRates::new(32.0);
    rates.count(2, false, 0.0); // 0/1: measured 0.0, window 32

    // Expire silently to token 40, then a FAILING re-entry probe.
    rates.count(2, false, 40.0);
    let after_fail_1 = {
        let r = &rates.rows[&2];
        assert!(
            (r.rate - 0.0).abs() < 1e-12,
            "the fresh probe stands ALONE (no 1/2 blend)"
        );
        r.stale_after
    };
    assert!(
        (after_fail_1 - 64.0).abs() < 1e-9,
        "backoff doubles 32 -> 64 after a failed re-entry, got {after_fail_1}"
    );

    // Keep failing: the ladder climbs 128 -> 256, clamped at 8x base.
    let mut now = 40.0 + after_fail_1;
    for expected in [128.0, 256.0] {
        rates.count(2, false, now);
        assert!(
            (rates.rows[&2].stale_after - expected).abs() < 1e-9,
            "the ladder climbs to {expected}, got {}",
            rates.rows[&2].stale_after
        );
        now += rates.rows[&2].stale_after;
    }
    rates.count(2, false, now);
    assert!(
        rates.rows[&2].stale_after.max(rates.base * 8.0) <= rates.base * 8.0 + 1e-9,
        "the window never exceeds 8x base"
    );
    assert!(
        (rates.rows[&2].stale_after - 256.0).abs() < 1e-9,
        "the clamp holds at 8x base = 256, got {}",
        rates.rows[&2].stale_after
    );

    // A STANDING probe snaps the window back to base and restores 1.0
    // from the SINGLE probe (the drop made it stand alone).
    let t = now + rates.rows[&2].stale_after;
    rates.count(2, true, t);
    assert_eq!(
        rates.rows[&2].rate, 1.0,
        "1.0 from one standing probe, not a blend"
    );
    assert_eq!(rates.rows[&2].stale_after, 32.0, "reset to base on a stand");
}

// ── f481_r4c — the never-expiring trap tamper ───────────────────────────
#[test]
fn f481_r4c_tamper_frozen_rate_traps_selection_forever() {
    use r4::FrozenRates;

    let mut rates = FrozenRates::default();
    rates.count(5, false); // the transient warmup dip: 0.0
    // 10^9 tokens later, the frozen 0.0 still serves live.
    assert_eq!(
        rates.live_rate(5),
        Some(0.0),
        "the tamper OBSERVES the trap: no silence policy means a transient dip is a permanent verdict"
    );
}

// ── the arm census ──────────────────────────────────────────────────────
#[test]
fn f481_provenance_witness() {
    // 12 arms across 4 rules — the census the batch record quotes.
    let arms = [
        "f481_r1a_regime_invalidates_while_content_revalidates",
        "f481_r1b_count_at_newer_regime_starts_fresh",
        "f481_r1c_tamper_entity_key_leaks_across_resize",
        "f481_r2a_raw_f64_loses_one_unit_across_powers_of_two",
        "f481_r2b_from_ratio_and_add_carry_exact",
        "f481_r2c_tamper_naive_accumulator_drifts_the_invariant",
        "f481_r3a_bound_once_then_measured_forever",
        "f481_r3b_unmeasured_is_option_valued_never_a_number",
        "f481_r3c_tamper_silent_fallback_resurrects_the_bound",
        "f481_r4a_live_expires_while_raw_history_preserved",
        "f481_r4b_reprobe_stands_alone_and_backs_off",
        "f481_r4c_tamper_frozen_rate_traps_selection_forever",
    ];
    assert_eq!(arms.len(), 12);
}
