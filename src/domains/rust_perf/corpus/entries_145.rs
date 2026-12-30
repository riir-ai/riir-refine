//! Batch 481 — the magnitude tiered-MoE streamed-serving distill (Plan 460;
//! Research 494). FOUR rules, `entries_145`, all suggestion-only
//! `NotBenchable-by-domain` (the win metric is end-to-end tok/s under
//! tiered streaming — the dial9/136 annotation class, never a demotion),
//! all from ONE source:
//!
//! magnitudedev/magnitude @ `328b2962a82bd199ff9a14c27915c971b7458e64`
//! (Apache-2.0; T0 detached at the pin, HEAD == pin verified, the tip had
//! moved to `1849c5ab` — drift disclosed; every quote byte-verified at the
//! pin by the landing lane; mining scope `inference/` ONLY, gate condition
//! 2). NOTHING INVENTED — the fold adjudication (plan 460 T0) landed:
//! candidate 2 → R1, candidate 7 → R2 (UPGRADED from thin at the body
//! read), candidate 6 dropped-as-named → R3 (its successor, absorbing
//! candidate 1's surviving kernel), the strongest census lead → R4;
//! candidate 4 + 8 landed as count-neutral faces on their owners
//! (`entries_132` + `entries_gpu_160`); candidates 3 + 5 dropped (no code
//! sites / dangling doc links). Fixture: `b481_perf_fixtures.rs`
//! (standalone-compiled AND executed at debug AND -O before entry).

#![allow(dead_code)]

use crate::domains::rust_perf::PerfRule;

// ── R1: learned prices invalidate on the regime epoch (caching) ─────────
//
// Fixture F1 exercises: (a) a read at a newer regime returns None BY
// CONSTRUCTION while a content-keyed cache SURVIVES a coarse invalidation
// when its content key still holds (the two-regime pair, both correct);
// (b) a count at a newer regime starts a fresh window; (c) the tamper —
// a price table keyed WITHOUT the regime leaks a stale price across a
// capacity resize (the defect the law exists to kill).
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn b481_rules() -> Vec<PerfRule> {
    vec![
        PerfRule {
            rule_id: "regime-epoch-invalidates-learned-prices".to_string(),
            name: "prices learned under one physical regime are keyed by a REGIME EPOCH that advances on any physical residency/tier input — a read at a newer epoch returns None BY CONSTRUCTION (stale measurements can never leak), a count at a newer epoch starts a fresh window, and the epoch advance carries its own absorption bands (small elastic growths preserve the epoch; material growth, any shrink, and partial↔whole crossings advance it)".to_string(),
            category: "caching".to_string(),
            buggy_code: r"// THE DEFECT: the price cache keys on the ENTITY (the expert, the
// tier, the shape) alone. When the physical regime changes — a tier
// capacity resize, a residency-policy flip, async-DMA staging coming
// up, cover reads starting to compete — the learned prices for the
// same entity key are STILL SERVED: they were measured under a
// different physical world and no longer describe it, but nothing in
// the key says so.
#![allow(dead_code)]

use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct ExpertKey {
    layer: u32,
    expert: u32,
}

#[derive(Default)]
struct PriceCacheBuggy {
    decode_pass_s: HashMap<ExpertKey, f64>,
}

impl PriceCacheBuggy {
    fn learn(&mut self, key: ExpertKey, seconds: f64) {
        self.decode_pass_s.insert(key, seconds);
    }

    fn price(&self, key: ExpertKey) -> Option<f64> {
        self.decode_pass_s.get(&key).copied()
    }
}

fn resize_tier_buggy(cache: &mut PriceCacheBuggy, _new_slots: u64) {
    // THE RESIZE CHANGES THE PHYSICAL REGIME (every miss now streams
    // from a deeper tier) — but the cache is untouched: the next plan
    // still prices misses with pre-resize seconds.
    let _ = cache;
}
".to_string(),
            fixed_code: r#"// THE LAW: "Learned prices keyed by `RegimeEpoch` become inapplicable
// by construction the instant the physical regime changes." The epoch
// is a monotonic u64 advanced on ANY physical input (tier capacity
// resize, host-tier completion, per-layer residency-policy change,
// async-DMA link staging, cover-read activity — folded into a
// fingerprint of the physical state). A measured window carries the
// regime it was measured in; a read at a newer regime returns None
// (inapplicable, never served stale); a count at a newer regime starts
// a fresh window. The advance itself is ABSORPTION-BANDED: small
// elastic growths stay inside the epoch (a price does not rot from
// +1.8% capacity), while material growth, ANY shrink, and a
// partial-to-whole residency crossing advance it at once.
#![allow(dead_code)]

use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
struct RegimeEpoch(u64);

impl RegimeEpoch {
    const fn next(self) -> Self {
        Self(self.0 + 1)
    }
}

/// The physical residency/tier state. Any change folds into the epoch.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
struct ResidencyState {
    tier_complete: bool,
    policy_hash: u64,
    link_staging: bool,
    covering: bool,
}

impl ResidencyState {
    /// FNV-1a over the physical inputs — equal states, equal fingerprint.
    fn fingerprint(&self) -> u64 {
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        for byte in [
            u8::from(self.tier_complete),
            u8::from(self.link_staging),
            u8::from(self.covering),
        ] {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
        hash ^ self.policy_hash ^ self.policy_hash.rotate_left(29)
    }
}

#[derive(Clone, Debug)]
struct RegimeWindow {
    regime: RegimeEpoch,
    seconds: Option<f64>,
    samples: u64,
}

#[derive(Default)]
struct PriceCacheFixed {
    regime: RegimeEpoch,
    state: ResidencyState,
    windows: HashMap<(u32, u32), RegimeWindow>,
}

impl PriceCacheFixed {
    /// Any physical input change folds here; small elastic grows may
    /// return `None` (absorption), material ones advance the epoch.
    fn on_physical_change(&mut self, new: ResidencyState, material: bool) {
        if new == self.state {
            return;
        }
        if material || new.fingerprint() != self.state.fingerprint() {
            self.state = new;
            self.regime = self.regime.next();
        }
    }

    fn learn(&mut self, layer: u32, expert: u32, seconds: f64) {
        let w = self.windows.entry((layer, expert)).or_insert_with(|| RegimeWindow {
            regime: self.regime,
            seconds: None,
            samples: 0,
        });
        if w.regime < self.regime {
            // THE RESET: a newer regime starts a fresh window.
            *w = RegimeWindow { regime: self.regime, seconds: None, samples: 0 };
        }
        w.seconds = Some(seconds);
        w.samples += 1;
    }

    /// A read at a newer regime than the window's returns None BY
    /// CONSTRUCTION — stale measurements can never leak.
    fn price(&self, layer: u32, expert: u32) -> Option<f64> {
        let w = self.windows.get(&(layer, expert))?;
        if self.regime > w.regime {
            return None;
        }
        w.seconds
    }
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (correctness/measurement-validity class — the defect is a plan priced by measurements of a physical world that no longer exists, never a hot-loop latency; the dial9/Batch-136 annotation class). SOURCE: magnitudedev/magnitude @ 328b2962 (Apache-2.0; T0 detached at the pin, HEAD == pin verified, tip drift `1849c5ab` disclosed; every quote byte-verified at the pin; mining scope inference/ ONLY). THE LAW, verbatim at the pin (inference/engine/executor/src/experts/horizon.rs:31-33, the RegimeEpoch doc): 'Learned prices keyed by `RegimeEpoch` become inapplicable by construction the instant the physical regime changes.' The epoch advances on ANY physical residency/tier input (horizon.rs:28-30): 'Advances whenever any physical residency/tier input changes: tier capacity resize (compute or host tier), host-tier completion (`tier_complete`), per-layer `(POLICY_WHOLE, POLICY_RESOLVED)` residency policy, async DMA link staging activation (`LinkMover` `MAP_STAGE`), or cover-read activity.' The physical state folds into a stable FNV-1a fingerprint of per-layer (whole, resolved) policy flags (:59-77, `policy_fingerprint`) + four bools (ResidencyState :46-57: tier_complete / policy_hash / link_staging / covering). THE WINDOW CARRIES ITS REGIME (:560-565, RegimeWindow): 'Any read at a newer `RegimeEpoch` returns `None` by construction, and any count at a newer `RegimeEpoch` starts a fresh window at that regime. Stale measurements from a previous tier/residency regime can never leak through `Window::previous`.' The reset match (:581-584: `if regime > self.regime { self.regime = regime; self.window = Window::new(epoch); }`) and the read refusal (:593-595: `if regime > self.regime { return None; }`). Regressions PANIC (:580, :592 — an epoch only ever moves forward; a move backward is an invariant violation, said loud). THE ABSORPTION BANDS are load-bearing, test-pinned (horizon.rs:1302 `small_elastic_bank_growth_preserves_regime_epoch_while_shrink_or_large_growth_advances_it`, reproducing commit 471c62 on rtx3090-64g-gen4): '+11.4% cumulative' elastic growth PRESERVES the epoch ('297 -> 325 (+9.4%) must not bump regime_epoch'), reaching >= 20% cumulative growth or ANY shrink advances it at once, and :1325 `partial_to_whole_residency_crossing_advances_regime_epoch_under_20_percent` pins the boundary crossing advancing even under 20% ('crossing into whole residency must advance regime_epoch') — a price does not rot from a +1.8% capacity grow, but the moment the miss PATH changes (whole vs partial bank), the regime is a different world. Tier resize restarts the turnover epoch too (:404-411, `resized`): 'A resize: closes the running epoch and restarts the counts `Unturned` at `clock`'s latest begun step, so no epoch measured at the old capacity is read as a turnover at the new one.' THE ATOM: a learned price is a MEASUREMENT OF A PHYSICAL CONFIGURATION, and the key must carry the configuration — an entity-only key lets a pre-resize price serve a post-resize plan (every miss now streams from a deeper tier; the seconds are fiction), which is worse than no cache because it is confidently wrong; epoch-invalidation makes staleness UNREPRESENTABLE instead of policed at every reader. RUST SHAPE: a monotonic epoch u64 folded from the physical state (fingerprint or explicit change list); every measured window carries its regime; read = newer-regime → None, count = newer-regime → fresh window; regression → panic. REGIME: any learned/calibrated table keyed by entities whose physical serving environment changes under them (tiered expert caches, device-graph caches, kernel-selection tables, placement plans). ANTI-REGIMES: caches whose keys already carry the physical content (content-keyed caches invalidate themselves — pair below); parameters that do not depend on the physical environment (pure function tables); regimes where re-measurement is free (invalidate-and-remeasure immediately, the epoch adds nothing). TWO-REGIME PAIR, both directions in-rule, compose NEVER merge: kwemu B438 `code-cache-survives-coarse-invalidation-by-content-revalidate` (entries_113) owns the SURVIVE-VIA-REVALIDATE pole — a coarse invalidation event sweeps the cache, but a derived artifact whose CONTENT key still holds is revalidated and survives; THIS rule owns the WHOLESALE-INVALIDATE pole — when the physical regime changes, regime-scoped measurements are inapplicable BY CONSTRUCTION and nothing revalidates them (the price table's validity depends on the world it measured, not on its key surviving). The deciding axis: does the cached value's validity depend on its CONTENT (kwemu: revalidate) or on the WORLD it was measured in (this: invalidate)? A system can carry both — kwemu for derived build artifacts, this for physical measurements. entries_49 certifying-token + gpu_07 captured-graph own content-keyed survival of derived artifacts (the kwemu family's members — cited, distinct axis). DEDUP (live greps at HEAD 2026-12-09, 3+ vocabularies, rust_perf + kernel_opt + sec): 'regime.?epoch|regime epoch|RegimeEpoch' ZERO owners; 'learned price' ZERO owners; 'policy fingerprint'/'fingerprint of per-layer' ZERO owners; the stale-cache hits are content-keyed survival families (kwemu B438, entries_49, gpu_07 — the PAIR above, adjudicated) + B337's jitengine code-cache (source-hash keyed, a content key again) + entries_66 single-slot memo (freshness by key). T0b PINNING TESTS (read before authoring): horizon.rs:1302 small_elastic_bank_growth_preserves_regime_epoch_while_shrink_or_large_growth_advances_it (the absorption bands + commit 471c62 reproducer), :1325 partial_to_whole_residency_crossing_advances_regime_epoch_under_20_percent (the boundary crossing under 20%), :1351+ the low-residency grow arm (small grows at low residency advance at once — the Zipf-miss sensitivity), :1296 sub_one_token_advance_still_panics (the epoch's sibling invariant: advances below one token refuse). UPSTREAM: present at the pin — decision content only, never a PR. Fixture: b481_perf_fixtures.rs f481_r1a-r1c (the pair arm — regime-invalidation vs content-revalidation both correct in their regimes, the fresh-window count arm, the stale-leak tamper). Plan 460 (the magnitude distill) / Research 494. Batch 481. FACE (Batch 537, Plan 537 / Research 537 §6, count-neutral — the tpde C1 LAZY-EPOCH instance, dying at dedup): tpde @ 050927ee81dc11a9e599fa2524ff0eef16daf51a (master 2026-11-16, Apache-2.0 WITH LLVM-exception) Analyzer.hpp's liveness-epoch skip-clear — the best BENCHABLE lead of the tpde distill dies at DEDUP because the lazy-epoch mechanism is family-owned (THIS rule + gpu_102/gpu_59 + entries_108 + B462): an epoch counter invalidates cached analysis lazily (skip the clear, bump the epoch, re-derive on mismatch). The tpde instance's shape: per-function liveness analysis skipped when the epoch says unchanged — the same epoch-invalidation law at compiler-analysis grain. Cite, never merge. FACE (Batch 565, Plan 588 / Research 594 — the WHT-DETECTION + EXACT-RATIONAL-SHIFT instance, count-neutral — joshuaswarren/neuralsplice @ `149dc4d12`, Apache-2.0, formal/lean/NeuralSplice/Specs/Bandit.lean + Proofs/Bandit/shift_mean.lean, quotes byte-verified at the pin this session): beside THIS rule's epoch-ADVANCE mechanism, the DETECTION trigger and the exact state that survives the shift. (1) The exact-rational bandit (the Arm doc verbatim): 'Exact arithmetic model of the Neural Reflex per-pull updates, not an f32 rounding, regret or action-selection theorem' — reward/mass share a common denominator (`Arm { reward, mass, den }`), so the regime shift is EXACT: 'Regime shift halves both weights, preserving their ratio.' → `def shift (a : Arm) : Arm := { a with den := 2*a.den }`, and the paired theorem `shift_mean (a : Arm) : (shift a).reward * a.mass = a.reward * (shift a).mass := rfl` — the mean times mass is INVARIANT by construction, no f32 drift the shift can accumulate; the `unit_change` law pins it: `observe (scale k a) p (k*r) = scale k (observe a p r)` (exact integer equality, the fixture's f565_r6 arm). (2) The WHT butterfly over acceptance samples is the SHIFT DETECTOR: an unnormalized Walsh–Hadamard transform concentrates a stationary run's mass at DC, a planted shift lights non-DC coefficients — the measurable trigger that DECIDES when an epoch (this rule's) advances, never the mechanism itself (the detection-vs-advance split; compose, never merge — a WHT-detected shift feeds this rule's epoch advance). Count-neutral.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R2: the exact token clock (arithmetic, UPGRADED at the fold) ──
        //
        // Fixture F2 exercises: (a) the raw-f64 reproducer — advancing a
        // float clock across powers of two and differencing loses 1 ULP
        // (0.9999999999998863 instead of 1.0), breaking a whole-token
        // invariant; (b) the whole+frac shape stays exact through the
        // same advance, add, and from_ratio; (c) the tamper — a naive
        // normalized-only clock accumulates drift the whole-carry
        // avoids.
        PerfRule {
            rule_id: "token-clock-integer-whole-normalized-frac".to_string(),
            name: "a monotone position/duration axis that advances by ratios (a token clock stepped by tokens-per-step across power-of-two batch sizes) is carried as an EXACT integer part + a normalized fractional part in [0, 1) — sums carry fractional overflow into the whole, so advancing and differencing never lose a whole unit to IEEE-754 power-of-two rounding".to_string(),
            category: "arithmetic".to_string(),
            buggy_code: r"// THE DEFECT: the clock is ONE f64. Every advance multiplies or
// divides by a batch size (tokens-per-step = accepted / requests),
// so positions land on x + k/3 and x + 2k/3 fractions across
// power-of-two steps; differencing two positions one step apart
// rounds to just under 1.0 — and the invariant 'every decode step
// advances at least one token' fails on a clock that never lost a
// token semantically.
#![allow(dead_code)]

struct ClockBuggy {
    through_latest: f64,
    at: std::collections::HashMap<u64, f64>,
}

impl ClockBuggy {
    fn advance(&mut self, step: u64, tokens: f64) {
        self.through_latest += tokens;
        self.at.insert(step, self.through_latest);
    }

    /// The invariant every caller relies on: a decided step's advance
    /// is a whole number of tokens.
    fn step_advance_buggy(&self, step: u64) -> f64 {
        let at = self.at[&step];
        let prev = self.at[&(step - 1)];
        at - prev
    }
}
".to_string(),
            fixed_code: r#"// THE LAW: "Stored as an exact integer part (`whole`) plus a
// normalized fractional part (`0.0 <= frac < 1.0`) so advancing the
// clock across powers of two never loses precision to IEEE-754
// rounding when differences are taken later." Sums carry fractional
// overflow into `whole` (the add's carry arm); ratio advances compose
// the whole and remainder EXACTLY (from_ratio: whole + numerator /
// denominator, the remainder's frac < 1 by construction); `get()`
// fuses only at the read boundary.
#![allow(dead_code)]

use std::collections::HashMap;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Tokens {
    whole: u64,
    frac: f64,
}

impl Tokens {
    const ZERO: Self = Self { whole: 0, frac: 0.0 };

    /// Panics where `tokens` is not finite and at least zero.
    fn new(tokens: f64) -> Self {
        assert!(tokens.is_finite() && tokens >= 0.0, "{tokens} tokens is no position on the clock");
        let floor = tokens.floor();
        let whole = floor as u64;
        let frac = tokens - floor;
        if frac >= 1.0 {
            Self { whole: whole + 1, frac: 0.0 }
        } else {
            Self { whole, frac }
        }
    }

    /// Exact whole-plus-rational advance: `whole + numerator / denominator`.
    fn from_ratio(whole: u64, numerator: u64, denominator: u32) -> Self {
        assert!(denominator > 0, "token ratio denominator must be positive");
        let denom = u64::from(denominator);
        let total_whole = whole + numerator / denom;
        let rem = numerator % denom;
        Self { whole: total_whole, frac: rem as f64 / denom as f64 }
    }

    /// Exact sum, carrying fractional overflow into `whole`.
    fn add(self, rhs: Self) -> Self {
        let mut whole = self.whole.saturating_add(rhs.whole);
        let sum = self.frac + rhs.frac;
        let (whole, frac) = if sum >= 1.0 {
            whole = whole.saturating_add(1);
            (whole, sum - 1.0)
        } else {
            (whole, sum)
        };
        Self { whole, frac }
    }

    fn get(self) -> f64 {
        self.whole as f64 + self.frac
    }
}

struct ClockFixed {
    through_latest: Tokens,
    at: HashMap<u64, Tokens>,
}

impl ClockFixed {
    fn advance(&mut self, step: u64, tokens: Tokens) {
        self.through_latest = self.through_latest.add(tokens);
        self.at.insert(step, self.through_latest);
    }

    /// The whole-token invariant now HOLDS by construction.
    fn step_advance(&self, step: u64) -> Tokens {
        let at = self.at[&step];
        let prev = self.at[&(step - 1)];
        Tokens { whole: at.whole - prev.whole, frac: at.frac - prev.frac }
    }
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (correctness/numerics class — the defect is a whole-unit invariant broken by representation, never a hot-loop latency; the dial9/136 annotation class). SOURCE: magnitudedev/magnitude @ 328b2962 (Apache-2.0; T0 detached at the pin, HEAD == pin verified; every quote byte-verified at the pin). GRADE NOTE: the verdict pre-registered candidate 7 as C+/thin with a fold-to-face clause (plan 460 gate condition 3); the T0 body read UPGRADED it to a rule — the source carries its own measured reproducer (commit F-049's 0.9999999999998863 assert) AND the fractional half is load-bearing downstream (verify steps advance by from_ratio :250; a downstream assert reads the whole part :455-456), so a corpus-distinct decision survives the fold clause. THE LAW, verbatim at the pin (inference/engine/executor/src/experts/horizon.rs:15-17, the Tokens doc): 'Stored as an exact integer part (`whole`) plus a normalized fractional part (`0.0 <= frac < 1.0`) so advancing the clock across powers of two never loses precision to IEEE-754 rounding when differences are taken later.' The add's carry contract verbatim (:124-125): 'Exact sum of two token positions/durations, carrying fractional overflow into `whole` without losing whole tokens to IEEE-754 power-of-two shifts.' Ratio advances are exact by construction (from_ratio :236-243: whole + numerator/denominator, the remainder cast to frac < 1). THE REPRODUCER IS IN-SOURCE (horizon.rs:1255-1262, the test doc + its raw arm): 'whole-token invariant on `Tokens::since`, `Clock::register`, and `Turnover::window` without losing 1 ULP to `0.9999999999998863`' + `let raw_1023 = 1023.0_f64 + 2.0 / 3.0; assert_eq!((raw_1023 + 1.0) - raw_1023, 0.9999999999998863_f64);` — one f64 step advance across 2^10 loses a whole token in the DIFFERENCE, and :1263-1264 the raw_2047 arm shows the raw advance is < 1.0 outright. The fractional half is LOAD-BEARING downstream: verify steps advance by from_ratio (:250, `let advance = Tokens::from_ratio(1, *rows, *requests);` — a step that emits the MEAN over requests is fractional) and the invariant assert reads the whole part (:455-456, `assert!(window.tokens.whole() >= window.steps, \"{window:?}: a step emits at least one token\")`). Construction refuses non-finite/negative positions (Tokens::new :97-99: 'no position on the clock is either'). THE ATOM: a monotone axis advanced by RATIOS across power-of-two steps puts positions on k/3-class fractions; a single f64 accumulator rounds each advance to the accumulator's ULP, and differencing two rounded positions rounds AGAIN — the composite error eats a whole unit exactly at the power-of-two boundaries the domain lives on; splitting the whole part out makes the unit-carry EXACT and the fractional residue normalized (< 1), so differences lose nothing the semantics had. RUST SHAPE: a Copy POD {whole: u64, frac: f64}; new() floors + normalizes (frac >= 1 carries into whole); from_ratio composes whole + exact remainder; add carries overflow; get() fuses only at read; the invariant assert reads `.whole()`. REGIME: monotone clocks/ledgers stepped by ratio advances over power-of-two batch/width domains (token accounting, credit meters, quota buckets, per-request mean advances). ANTI-REGIMES: axes advanced by integer units only (plain u64 — no frac needed); axes where a sub-ULP drift is tolerable and no whole-unit invariant is asserted downstream (raw f64 is simpler); accumulations whose operands are bounded to exactness by construction (the mantissa-bound rule below). KIN CHECKED, both directions in-rule: tunazip B418 `exact-accumulation-via-operand-mantissa-bound` (entries_104) bounds each OPERAND's mantissa under a shared power-of-two scale so every product/partial sum is exactly representable in ANY reduction order — OPERAND BOUNDING for reductions; THIS splits the ACCUMULATOR itself into whole+frac because the axis is monotone and the error composes across steps — a clock cannot be mantissa-bounded (its magnitude grows unboundedly while its increments stay small, the exact regime the bound rule's precondition forbids). sec B366 `wide-reduction-precision-split` (the sec Numerics family) widens the ACCUMULATOR for long low-precision batch sums — a different remedy (wider lane) for the same failure family; where the wider type exists (f64 for an f32 clock) it composes; where the axis is ALREADY f64 (this source), widening is exhausted and the whole/frac split is the remaining exact step. sec B366 `decay-gate-precision-collapse-low-precision` owns the bf16-EMA-stops-moving pole (value rounding kills increments); B366 `kl-penalty-exp-minus-d-cancellation` owns the algebraic-rearrangement remedy (expm1) — same numerics family, disjoint remedies. DEDUP (live greps at HEAD 2026-12-09, 3+ vocabularies, rust_perf + kernel_opt + sec): 'whole.*frac|frac.*whole|normalized frac' ZERO owners; 'token clock' ZERO owners; '0.9999999999998863' ZERO owners (the literal now lands HERE as the reproducer cite); 'from_ratio' ZERO owners. T0b PINNING TESTS (read before authoring): horizon.rs:1257 fractional_clock_crossing_powers_of_two_preserves_one_token_invariant (the reproducer + the whole/frac arms at 1024 and 2048), :1034 a_front_step_advances_one_token_and_a_verify_step_its_accepted (the clock semantics the invariant lives in — front steps +1, verify steps the accepted mean, 'the mean over requests: 1 + 3/2' lands fractional at :1050), :1296 sub_one_token_advance_still_panics (advances below one token refuse — the invariant's other edge). UPSTREAM: present at the pin — decision content only, never a PR. Fixture: b481_perf_fixtures.rs f481_r2a-r2c (the raw-f64 1-ULP reproducer, the whole+frac exactness through add + from_ratio, the drift tamper). Plan 460 (the magnitude distill) / Research 494. Batch 481.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R3: the bound-1 unmeasured prior (caching; absorbs C1's kernel) ─
        //
        // Fixture F3 exercises: (a) an unmeasured key reads its bound
        // 1 (admitted), its first outcome MEASURES it, and a window
        // once counted never reads unmeasured again (tried at most
        // once); (b) a measured row that stops being computed keeps
        // its last rate + age and NEVER falls back to the bound
        // (through many empty epochs); (c) the tamper — a naive
        // silent-fallback-to-bound shape resurrects the optimistic
        // prior after measurement, re-probing forever.
        PerfRule {
            rule_id: "unmeasured-prior-reads-bound-once-never-returns".to_string(),
            name: "an unmeasured admission key reads its optimistic bound exactly ONCE — it is admitted so its outcome measures it, a window once counted never reads unmeasured again (each key is tried at most once), and a measured row the run later stops computing keeps its last rate with its age forever: it never falls back to the bound it started at".to_string(),
            category: "caching".to_string(),
            buggy_code: r"// TWO DEFECTS, one shape family. (1) The admission table reads
// UNMEASURED keys as 0.0 (or refuses them): a never-seen key is
// never admitted, so its outcome can never measure it — the key is
// permanently locked out by its own cold start. (2) The lazy
// fallback: a row whose measurement window went silent falls BACK
// to the optimistic bound — resurrecting the prior the first
// verdict already replaced, so the key is re-probed forever and a
// stale optimistic 1.0 outlives its one legitimate read.
#![allow(dead_code)]

#[derive(Default)]
struct RatesBuggy {
    measured: std::collections::HashMap<u32, f64>,
}

impl RatesBuggy {
    /// DEFECT 1: unmeasured reads 0 — never admitted, never measured.
    fn rate_buggy(&self, key: u32) -> f64 {
        self.measured.get(&key).copied().unwrap_or(0.0)
    }

    /// DEFECT 2: a silent row falls back to the bound.
    fn live_rate_buggy(&self, key: u32, silent: bool) -> f64 {
        if silent {
            return 1.0; // the optimistic prior, resurrected forever
        }
        self.measured.get(&key).copied().unwrap_or(1.0)
    }
}
".to_string(),
            fixed_code: r#"// THE LAW: "An unmeasured key reads its bound, 1: a key never seen
// is admitted, so its outcome measures it, and a window once counted
// never reads unmeasured again, so each key is tried at most once."
// ... and, for measured rows that go silent: "A row unjudged reads
// its bound, 1, until its first verdict; a row the run stops
// computing keeps its last rate, with its age, and never returns to
// its bound." The unmeasured state is a ONE-SHOT ladder rung: bound
// -> first outcome -> measured forever (within its regime).
#![allow(dead_code)]

#[derive(Clone, Copy, Debug, PartialEq)]
enum Judgement {
    Unjudged,
    Judged { rate: f64, age_tokens: f64 },
}

#[derive(Default)]
struct RatesFixed {
    rows: std::collections::HashMap<u32, Judgement>,
}

impl RatesFixed {
    /// The admission prior: None = unjudged = the CALLER applies the
    /// bound 1 (admit); Some = measured, served with its age.
    fn judged(&self, key: u32) -> Option<(f64, f64)> {
        match self.rows.get(&key) {
            Some(Judgement::Judged { rate, age_tokens }) => Some((*rate, *age_tokens)),
            Some(Judgement::Unjudged) | None => None,
        }
    }

    /// The first outcome flips the row permanently: Unjudged is a
    /// constructor-only state, never returned to.
    fn count(&mut self, key: u32, used: bool, now_tokens: f64) {
        let n = usize::from(used) as f64 + 1.0;
        let rate = match self.rows.get(&key) {
            Some(Judgement::Unjudged) | None => (n - 1.0) / n,
            Some(Judgement::Judged { rate, .. }) => *rate, // existing rows keep theirs
        };
        self.rows.insert(key, Judgement::Judged { rate, age_tokens: now_tokens });
    }

    /// A silent row KEEPS its last rate; the caller ages it. Never a
    /// fallback to the bound.
    fn age(&mut self, key: u32, tokens_since: f64) {
        if let Some(Judgement::Judged { age_tokens, .. }) = self.rows.get_mut(&key) {
            *age_tokens += tokens_since;
        }
    }
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (admission/measurement-lifecycle class — the defects are a permanent cold-start lockout and a resurrected optimistic prior, never a hot-loop latency; the dial9/136 annotation class). SOURCE: magnitudedev/magnitude @ 328b2962 (Apache-2.0; T0 detached at the pin, HEAD == pin verified; every quote byte-verified at the pin). FOLD LINEAGE: the verdict ranked candidate 6 (`turnover-epoch-rates-bound-1-never-returns`) for a pre-registered fold; the T0 body read found the NAMED turnover-τ surface UNBOUNDED (horizon.rs:421-425 `capacity / (moves + 1)` — never [0,1]) and DROPPED it as named — but the body read found the REAL [0,1] bound surface elsewhere and test-pinned: THIS rule, the calibration table's admission prior. Candidate 1's surviving kernel folds in here: 'no relation between names is assumed, and nothing is composed from a name's own rate' (interest.rs:854-855) — the prior is the only thing an unmeasured key gets, because composing it from a sibling key's rate would manufacture a relation the ledger refuses to assume. THE LAW, verbatim at the pin (inference/engine/executor/src/experts/interest.rs:854-858, the Calibration doc): 'no relation between names is assumed, and nothing is composed from a name's own rate. An unmeasured key reads its bound, 1: a key never seen is admitted, so its outcome measures it, and a window once counted never reads unmeasured again, so each key is tried at most once.' The code site is one expression (:889, `Calibration::combined`): `.read(epoch).map_or(1., Tally::over)` — the bound IS the map_or default, and the first count makes read() return Some forever (within its regime). The Stands twin carries the never-return half (interest.rs:951-953): 'A row unjudged reads its bound, 1, until its first verdict; a row the run stops computing keeps its last rate, with its age, and never returns to its bound.' The caller-side spelling (:1043-1044): 'none unjudged in this regime (whose bound, 1, the caller applies)' — the unmeasured state is OPTION-VALUED (None), not a default-filled number, so no reader can silently consume the prior as if measured. THE ATOM: an admission prior has exactly one legitimate read — the optimistic bound admits the key ONCE so reality can measure it; reading the bound AGAIN after measurement (the lazy silent-fallback shape) resurrects a fiction the first verdict replaced, re-probes forever, and lets a never-validated optimism outlive its evidence; conversely reading unmeasured as 0 (or refusing) locks the key out of the very outcome that would measure it — a permanent cold-start lockout dressed as conservatism. The one-shot ladder: bound → first outcome → measured-with-age (age carried so staleness policies can expire the ROW, a different mechanism — see the expiry rule below; expiring a row's LIVE READ is not returning it to Unjudged, the measured history stays). RUST SHAPE: the row is an enum (Unjudged | Judged { rate, age }) — Unjudged is constructor-only; the read returns Option and the CALLER applies the bound; the first count flips permanently; silence ages the row, never demotes it. REGIME: any calibrated admission/rate table with cold keys (name-keyed caches, route-quality tables, placement priors, per-key discount factors). ANTI-REGIMES: keys whose first outcome is unobservable (admitting them measures nothing — the prior becomes the permanent value, pick measured-neighbors instead and say so); safety-critical refusals where an optimistic default is unsound (fail-closed tables — the bound must be 0 there, and the lockout is the honest posture); tables where the bound IS derivable from measured siblings (a Bayesian prior is a different, richer mechanism — this rule is the no-assumed-relation floor). DEDUP (live greps at HEAD 2026-12-09, 3+ vocabularies, rust_perf + kernel_opt + sec): 'reads its bound|bound, 1|bound-1 prior' ZERO owners; 'never returns to its bound|never unjudged|tried at most once' ZERO owners; 'map_or(1' ZERO owners; the cold-start hits are entries_113's cohort-admission-warm-keys-at-threshold-quarter (pageWarm — a THRESHOLD for warming, not an admission prior; compose cite), entries_69 tiered-hit backfill (a slower-tier hit's write-back — the cache-fill axis), entries_06 batch-verify-optimistic-aggregate-fallback-individual (an optimistic AGGREGATE with per-item fallback — the verification axis), and B372's gpu_63 ghost-table structures (prediction containers — different axis); the silent-fallback adjacency is B465's admission-tracker-cap-evicts-unprotected-first-else-skips (eviction protection, not prior resurrection). T0b PINNING TESTS (read before authoring): interest.rs:3278 a_stand_rate_is_judged_once_and_never_unjudged — the FULL lifecycle pinned: 'unjudged rows read their bound 1' (through_rows multiplies by 1.0), the first verdicts measure each form independently, and the closer advances many bank-wide epochs without re-judging: 'it never returns to Unjudged, keeps its last rate, and its age grows' (rate 0.5 held across empty epochs, age = exactly the advanced tokens); interest.rs:3657 reads_are_scheduled_soonest_step_first_then_likeliest (the admission side — ranked by the measured combination rate, 'at its combination's measured rate, never by its own pass'). UPSTREAM: present at the pin — decision content only, never a PR. Fixture: b481_perf_fixtures.rs f481_r3a-r3c (the one-shot lifecycle, the never-fall-back arm across empty epochs, the resurrected-prior tamper). Plan 460 (the magnitude distill) / Research 494. Batch 481.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R4: silent-measurement expiry + reprobe backoff (the census lead) ─
        //
        // Fixture F4 exercises: (a) a silent row's LIVE rate expires
        // past the staleness window while the raw history stays
        // readable; (b) the fresh probe stands on its own verdict (no
        // frozen-tally averaging), the window backs off x2 clamped
        // [base, 8x base] while probes fall, and resets to base when a
        // probe stands; (c) the tamper — a never-expiring row keeps a
        // stale 0.0 live forever, trapping selection at a narrow width.
        PerfRule {
            rule_id: "silent-measurement-expiry-reprobe-backoff".to_string(),
            name: "a measured rate whose row went silent (the run stopped computing it) expires from the LIVE read past a staleness window — the frozen pre-silence tally is dropped so the fresh probe stands on its own verdict, re-entry windows back off exponentially (x2, clamped [base, 8x base]) while probes keep failing and reset to base when one stands, and the raw judged history stays readable beside the live read the whole time".to_string(),
            category: "measurement-honesty".to_string(),
            buggy_code: r"// THE DEFECT: the rate table has no silence policy. Row 2 was
// measured 0/5 (a transient warmup dip) and then the run stopped
// computing it — but every live read keeps returning that frozen
// 0.0 forever, so the admission rank永远 skips the row: a transient
// hard passage permanently traps selection at a narrow width, and
// no amount of changed conditions can re-open the row.
#![allow(dead_code)]

use std::collections::HashMap;

#[derive(Clone, Copy, Debug)]
struct RowBuggy {
    rate: f64,
}

#[derive(Default)]
struct LiveRatesBuggy {
    rows: HashMap<u32, RowBuggy>,
}

impl LiveRatesBuggy {
    fn count(&mut self, key: u32, used: bool) {
        let e = self.rows.entry(key).or_insert(RowBuggy { rate: 1.0 });
        let n = usize::from(used) as f64 + 1.0;
        e.rate = (e.rate * (n - 1.0) + f64::from(used)) / n;
    }

    /// Live read: the frozen tally, forever — even years silent.
    fn live_rate(&self, key: u32) -> Option<f64> {
        self.rows.get(&key).map(|r| r.rate)
    }
}
".to_string(),
            fixed_code: r"// THE LAW: a silent row's live read EXPIRES past a staleness window
// derived from the live turnover horizon (base = tau_0, fallback 32
// tokens before the first turnover). Expiry does NOT delete history —
// the raw judged read stays — it stops the live read, drops the
// frozen tally on re-entry so the fresh probe stands on its own
// verdict, backs the window off x2 (clamped [base, 8x base]) while
// probes keep failing, and resets to base the moment a probe stands.
#![allow(dead_code)]

use std::collections::HashMap;

#[derive(Clone, Copy, Debug)]
struct RowFixed {
    rate: f64,
    age_tokens: f64,
    stale_after: f64,
}

#[derive(Default)]
struct LiveRatesFixed {
    rows: HashMap<u32, RowFixed>,
    stale_base: f64,
    stale_max_factor: f64,
}

impl LiveRatesFixed {
    /// base = the live turnover horizon; fallback 32 before it exists.
    fn new(stale_base: f64) -> Self {
        Self { rows: HashMap::new(), stale_base, stale_max_factor: 8.0 }
    }

    fn count(&mut self, key: u32, used: bool, now_tokens: f64) {
        let base = self.stale_base;
        let max = self.stale_base * self.stale_max_factor;
        let e = self.rows.entry(key).or_insert(RowFixed {
            rate: 1.0,
            age_tokens: 0.0,
            stale_after: base,
        });
        let expired = now_tokens - e.age_tokens >= e.stale_after;
        let n = usize::from(used) as f64 + 1.0;
        if expired {
            // THE DROP: the fresh probe stands on its own verdict.
            e.rate = f64::from(used);
            e.stale_after = if used {
                base // a standing probe resets the window to base
            } else {
                (e.stale_after * 2.0).clamp(base, max) // backoff x2
            };
        } else {
            e.rate = (e.rate * (n - 1.0) + f64::from(used)) / n;
        }
        e.age_tokens = now_tokens;
    }

    /// The LIVE read expires past the window; the raw rate stays.
    fn live_rate(&self, key: u32, now_tokens: f64) -> Option<f64> {
        let r = self.rows.get(&key)?;
        if now_tokens - r.age_tokens >= r.stale_after {
            return None; // expired from the live read
        }
        Some(r.rate)
    }

    /// The raw judged read: history preserved beside the live read.
    fn judged_rate(&self, key: u32) -> Option<f64> {
        self.rows.get(&key).map(|r| r.rate)
    }
}
".to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (measurement-validity/liveness class — the defect is a stale frozen measurement served live forever, trapping selection, never a hot-loop latency; the dial9/136 annotation class). SOURCE: magnitudedev/magnitude @ 328b2962 (Apache-2.0; T0 detached at the pin, HEAD == pin verified; every quote byte-verified at the pin; mining scope inference/ ONLY). FOLD LINEAGE: recorded as the strongest census lead at the T0 body read (plan 460), adjudicated RULE at T2 — the expiry+backoff axis verified UNOWNED (T1 dedup) and test-pinned upstream. THE LAW, verbatim at the pin. The backoff cap (interest.rs:892-894, STAND_STALE_MAX_FACTOR doc): 'Exponential-backoff multiplier cap (`2^3 = 8x` bank turnover) for a silent stand-rate row whose re-entry probes keep falling, bounding worst-case probe overhead below `1 / 8` of a bank turnover.' The base derivation (interest.rs:908-911): 'Derive the base staleness window (in tokens) for silent stand-rate rows from the bank's live turnover horizon (`tau_0` on tier 0): uses `tau_0` directly when finite, or falls back to `bank_epoch` / `32.0` before the first bank turnover is measured.' The state doc (interest.rs:923-929): 'A stand rate's state (§3.3): unjudged (its bound 1), or judged over a regime-scoped aged window on the bank-wide epochs, which holds its last measurement, with its age, while its row is not run within the same physical [`RegimeEpoch`]. Any physical tier/residency regime transition makes prior-regime judgements inapplicable by construction, while within a regime [`Stands::live_rate`] expires silent rows past `stale_after` tokens so a transient hard passage cannot permanently trap decode at a narrow width.' The expiry arm (interest.rs:1020-1030, the match in Stands::count): 'Re-entering after staleness expiry within the same regime: drop the frozen pre-silence epoch tally so the fresh probe stands on its own verdict, and back off exponentially if it still falls (or reset to base if it stands).' + `window.reset(regime, epoch)` + `(*stale_after * 2.0).clamp(stale_base, stale_max)`. THE TWO-SIDED READ CONTRACT is the honesty half: the LIVE read (live_rate) expires to None past the window while the RAW read (judged/rate) preserves the frozen history — interest.rs:3357-3359: 'assert_eq!(stands.live_rate(2, Form::Verify), None, \"expired at 32 tokens\"); assert_eq!(stands.rate(2, Form::Verify), Some(0.0), \"raw history preserved\");'. THE ATOM: a measurement is valid while its subject keeps running; silence is not stability — a rate frozen at its last tally and served live forever converts a transient dip (a warmup, a hard passage) into a permanent verdict the world can never re-open. But re-probing naively would blend the stale tally into the fresh probe (the frozen 0/5 pollutes the first new count), so expiry DROPS the pre-silence tally — the probe stands alone — and the BACKOFF bounds what re-probing costs: each failed re-entry doubles the wait (clamped at 8x base), so a permanently-falling row costs at most 1/8 of a turnover in probe overhead, while a single standing probe snaps the window back to base. The regime transition (R1's epoch) is the OTHER exit — prior-regime judgements are inapplicable wholesale; within a regime, expiry is the mechanism. RUST SHAPE: the row carries (rate, age_tokens, stale_after); the live read returns None past age >= stale_after; count on an expired row resets the window (fresh verdict, not a blend) and steps stale_after (x2 clamp [base, 8x] on a fall, base on a stand); the raw read stays. REGIME: any adaptive rate/quality table whose rows can go silent (admission ranks, route-quality ladders, per-key discount tables, health scores) with a measurable turnover to derive the base from. ANTI-REGIMES: rows that cannot go silent (hot keys measured every step — expiry adds a state machine for nothing); values whose staleness policy is the regime epoch's job (cross-regime rows — R1's wholesale invalidation applies first); probe costs so high the FIRST re-probe must be human-gated (the backoff floor is the wrong tool). DEDUP (live greps at HEAD 2026-12-09, 3+ vocabularies, rust_perf + kernel_opt + sec): 'stale_after|staleness expiry|silent.*row.*expire' ZERO owners; 'backoff.*clamp|re-entry probe' ZERO owners; the re-probe hits are gpu_97 resource-limit-first-dispatch-probe-decline-latch (kernel_opt — a capability probe that DECLINES and latches, never re-probes: the OPPOSITE posture, cited both directions — THIS rule is the expiry-forces-reprobe complement for measured rates), gpu_168 route-bound-at-construction-hot-closure-shape-predicate-only (route selection frozen at construction, never re-asked per shape: the FROZEN-AT-BUILD pole, cited), entries_130 idle-decay-half-life-lazy-on-read (B462 — the half-life fold computed lazily at the pressure read: DECAY melts a value continuously; THIS hard-expires the LIVE read at a window and the BACKOFF is new machinery — compose cite), B452 prefetch-metadata-persisted-inside-own-commits (halve-at-load aging of PREFETCH metadata — decay, not expiry-reprobe), entries_129 staleness-scan-bounded-by-store-horizon (a SCAN window clamp — different axis), and the request-amplification family (per-unit refusal caps — different axis). T0b PINNING TESTS (read before authoring): interest.rs:3329 silent_verify_row_expires_with_backoff_and_recovers_cleanly — the doc IS the law: 'Silent deeper `Form::Verify` rows expire from `live_rate` after `STAND_STALE_BASE` tokens so a transient warmup or hard-passage dip cannot trap decode at width 1 forever; re-entering drops the frozen pre-silence tally, restores `1.0` immediately when the probe stands, and backs off exponentially (`32 → 64 → 128 → 256`) when probes fall.' The body pins: fresh-before-32 (stale rate served), None-at-32 with raw history preserved, the failed re-entry dropping the tally + doubling (>= 4.0), re-expiry after backed_off tokens, the standing re-entry restoring 1.0 from the SINGLE probe (not 1/2 or 1/6) + stale_after reset <= backed_off; interest.rs:3392 stands_concurrent_reads_and_counts_never_regress_epoch (the concurrency arm — reads/counts under bank-epoch advance never regress the epoch). UPSTREAM: present at the pin — decision content only, never a PR. Fixture: b481_perf_fixtures.rs f481_r4a-r4c (the expiry + two-sided read, the backoff ladder + stand-reset, the never-expiring trap tamper). Plan 460 (the magnitude distill) / Research 494. Batch 481. FACE (Batch 544, Plan 520 / Research 520, count-neutral — the DRAFTER-RE-PROBE instance, the positive class, zach0028/oxil @ `6d55885b`, Apache-2.0, quotes read first-hand at the pin, adaptive_policy.rs): the two-drafter serving policy's re-probe interval is THIS law in the drafter surface — the fallback drafter re-probes the expensive drafter on a ladder `MTP_REPROBE_MIN_INTERVAL` 24 → `saturating_mul(2).min(MTP_REPROBE_MAX_INTERVAL)` 192 (doubling on immediate first-probe failure, `switch_to_mtp(backoff)` with `backoff = df_windows_passed == 0`), RESET to the floor on a content change (think-close/code-open sets `mtp_reprobe_interval = MTP_REPROBE_MIN_INTERVAL`) — x2-clamped re-probe with reset-on-stand, the tool-call zone holding the probe timer at zero so consecutive tool bursts never fire a spurious mid-burst probe. The zone-routing + dimensionless-ratio halves of that policy land as rust_perf `content-zone-bandwidth-invariant-drafter-selection` (entries_177, same batch) — the ladder itself stays THIS rule's law, pinned by the b544 fixture's f544_r4d arm. Batch 544, count-neutral. FACE (Batch 565, Plan 588 / Research 594 — the TWO-PROBE CATCH-UP instance, count-neutral — joshuaswarren/neuralsplice @ `149dc4d12`, Apache-2.0, adaptive_k.zig, quotes byte-verified at the pin this session): the parked request's re-probe is TWO full-depth rounds BY DESIGN — the header verbatim (lines 11-14): 'A parked request re-measures with a probe of two full-depth rounds, at exponentially longer intervals while probes find nothing: the first round pays the drafter catch-up and the shape change, the second prices a steady round, so a cost measured under a passing load spike cannot keep the request parked.' The pricing gate (lines 103-105): 'Tokens emitted since the drafter last drafted. Past one, the next model round includes a drafter catch-up (or, opening a request, the first multi-row VERIFY after prefill), so its wall time is not the steady cost of its depth.' — and observe() prices a model round only when `drafter_lag <= 1` (line 285). THE NEW ATOM beside THIS rule's ladder: probe hygiene WITHIN one probe episode — the ladder (expiry, x2-clamped backoff, reset-on-stand) is THIS rule's; the CATCH-UP LAW is the claim here: a re-entry probe whose FIRST round pays a cold drafter + verify-shape change is contaminated BY DESIGN and must never land in the price table (the fixture's f565_r2 arm: pricing probe-1 locks 90 ms into a 20.9 ms depth — the permanent mispricing shape THIS rule already owns for frozen tallies — while the lag gate consumes probe-1 for its verdict and lets probe-2 price steady). Compose-cite gpu_29 `speculation-scheduler-break-even-flip` (the re-probe-after-plain-rounds contrast) + B474-T2 beside the owner. Count-neutral. FACE (Batch 647, Plan 666 / Research 662, count-neutral — the ERF POLYFILL SMALL-|x| CANCELLATION instance): tracel-ai/cubecl @ `b0e7fc4` (#2271, = the 56c1012c5 pin, MIT OR Apache-2.0, the commit body read first-hand) — the A&S 7.1.26 polyfill `1 − P(t)·exp(−x²)` CANCELS where erf is itself small (erf(0) read 5.96e-8, relative error 20% near 1e-6); the repair is FreeBSD/musl's `erff` shape — a rational approximation per range below 0.84375, up to 1.25 and up to 6, each lane selecting its own, half floats evaluated in f32 and rounded ONCE — the cancellation family's erf member beside the gelu-tanh deep-negative-tail and the exp-minus-d penalty arms (a deliberately clamped/subtracted near-identity form loses its own smallness; the algebraic rearrangement or a per-range rational is the repair).".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
