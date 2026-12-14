//! Entries slice 10 — Batch 518, the 12-13d delta-sweep staged pool's
//! sec half (Plan 494; the snapshot §"STAGED LEADS ADDENDUM — 12-13d"
//! consumed): the expm1 polyfill whose switch band must cover the loss
//! region (R8, Numerics — the provider-side twin of the B366 consumer
//! law) and the unproved-completion poison-and-retain law (R9,
//! `DropLeak` — the poison half of the device-lifecycle family beside
//! B439/B500). The staged pool's R10/R11 (measurement rows) RE-ROUTED
//! to `rust_perf` at authoring — they carry no trust boundary; the
//! disclosure rides `rust_perf` `entries_166`'s file header.
//!
//! All suggest-only, all NotBenchable-by-domain (the dial9/Batch-136
//! annotation class), detector none at landing for both — the
//! polyfill's accuracy is a backend-codegen fact and the poison/
//! retain law is a cross-commit ownership protocol, neither bound by
//! a parse-only pass.

use crate::domains::sec::{SecFamily, SecRule};

/// Data table, not logic — grows with distillation batches.
#[allow(clippy::too_many_lines)]
pub(super) fn entries() -> Vec<SecRule> {
    vec![

        // ══ expm1-polyfill-band-covers-loss-region (Numerics;
        // suggest-only; Batch 518) ══
        SecRule {
            rule_id: "expm1-polyfill-band-covers-loss-region".to_string(),
            sec_concept: "a polyfill for a cancellation-prone primitive must cover the band where the naive form actually loses, spelled fold-proof, at a dtype-keyed degree — the incumbent expm1 polyfill switched to `exp(x) - 1` outside |x| < 1e-5, but the naive form keeps full precision only for |x| ≥ 0.5: the 1e-5..0.5 band computed exp(x)-1 with catastrophic cancellation (relative error up to ~2e-2 near x = 0.499, four orders worse than the series it replaced). THE SOURCE \
(shardl/cubecl @ `46939d0…` #2153 \"fix(core): keep expm1 polyfill accurate for small |x|\", MIT; verified at THIS batch's T0, .raw/leads1213e/cubecl @ 72de2c76; the fix's second commit extends the series for f64 — \"The degree-9 series is enough for f32 but leaves f64 millions of ulp off near |x| = 0.5 (expm1(-0.49)). Extend the series to x^15/15! when the float is wider than 32 bits, chosen at comptime, so f32 and narrower types keep the same code. Add test_expm1_f64 (skipped where f64 is unsupported), within 4 ulp of f64::exp_m1 across both signs from 1e-300 to 20.\"; the third commit scopes the test to the series range — \"Past |x| = 0.5 the polyfill is exp(x) - 1, and f64 exp isn't exact on every backend that reports f64 support (wgpu returned expm1(0.5) = -1 in CI). Check the range the f64 series covers.\"): the doc comment at the pin, verbatim — \"For `|x| < 0.5` this uses the Taylor series `x + x^2/2! + ... + x^n/n!` in Horner form, whose truncation error there is below `0.5^n / (n + 1)!` relative to the result. `n` follows the precision of `T`: `9` (about `5e-10`) is enough for f32 and narrower types, while f64 takes `n = 15` (about `1.5e-18`, under its epsilon of `2.2e-16`). Outside that range `exp(x)` is far enough from one that `exp(x) - 1` keeps full precision. The series doesn't rely on the rounding of `exp(x) - 1`, so compilers that fold `(a + 1) - 1` can't change the result. `0`, `-0`, `inf` (`inf`), `-inf` (`-1`) and `NaN` (`NaN`) are kept.\" THE CODE (verified at the pin): the Horner accumulator starts at the highest coefficient and folds DOWN — `let mut p = Vector::new(T::new(1.0 / 362_880.0)); if T::size_bits().comptime() > 32 { p = Vector::new(T::new(1.0 / 1_307_674_368_000.0)); p = p * x + Vector::new(T::new(1.0 / 87_178_291_200.0)); ... }` down through the fixed ladder to `p = p * x + Vector::one();` then `let taylor = x * p;` — the x·p FORM (the series as x·(1 + x/2 + x²/6 + …)), so the result is never computed as (a + 1) − 1 and a compiler's algebraic folding cannot reintroduce the cancellation; the band select `let is_small = x.abs().less_than(&Vector::new(T::new(0.5)));`. THE LAW: (a) THE SWITCH BAND IS DERIVED FROM THE LOSS REGION — the naive form's precision cliff (where 1 + x rounds x away, then exp amplifies) sits at |x| ≈ 0.5, not 1e-5: the band boundary must COVER the region where the naive form loses, not merely where it is 'obviously' bad; (b) FOLD-PROOF SPELLING — the series must be written so its result does not pass through an (a + 1) − 1 shaped expression (the x·p form), because compilers fold that shape algebraically and reintroduce the cancellation the series exists to avoid; (c) DEGREE KEYED AT COMPTIME BY DTYPE — n follows the mantissa (9 for ≤32-bit, 15 for f64), chosen where the constant folds, never a runtime branch; (d) THE SERIES TEST IS BOUNDED TO ITS RANGE — past the band the polyfill IS exp(x)−1 and the backend's exp may itself be inexact (wgpu returned expm1(0.5) = −1 in CI), so the accuracy test covers the series range, and the band edge is disclosed; (e) SPECIALS KEPT — 0/−0/±inf/NaN map to expm1's mathematical answers. REGIME: any backend polyfill for expm1/log1p-class cancellation-prone primitives (GPU shader dialects, embedded libms, JIT backends), approximation ladders with a naive-form fallback. \
ANTI-REGIMES: the CONSUMER-side fix (a caller computing e^d − d − 1 must call expm1 — `sec::kl-penalty-exp-minus-d-cancellation` B366 owns that law; THIS owns what expm1 ITSELF must do when the backend lacks it — compose-never-merge, the provider and consumer faces of one cancellation family); a polyfill whose backend already has an exact native (the polyfill is unreachable); hardware-approximate expm1 with documented tolerance (the tolerance is the contract, not a defect). \
ADJUDICATIONS both directions (dedup verified at THIS batch's HEAD, 3+ vocabularies — 'expm1|exp_m1|polyfill', 'exp.*minus.*1|cancellation.*band', 'horner|taylor.*series' over the sec corpus + the B366 family): `kl-penalty-exp-minus-d-cancellation` (B366, entries_02) owns the CONSUMER-side fix — compose both directions; the log1p twin face (the B460-era rider on the same family) the sibling primitive; `gelu-tanh-cancellation-sigmoid-form` (B366) the 1+tanh pole (the add-side cancellation family — different primitive, same algebra class); `gumbel-uniform-kept-below-one` (B515, entries_09) owns the input-domain shape (generating INSIDE (0,1)) — adjacent numerics discipline, distinct axis; the Issue-940 determinism law (fold ORDER for synced reductions) is upstream context — a Horner series is itself a pinned fold order. GRADE B+ (the pool's second lead: a measured four-orders accuracy cliff with the band, the fold-proof form, the dtype-keyed degree and the specials all in one fix; the falsifying commit history — f64 off by millions of ulp until the degree keyed — is the discipline's own demonstration). Suggest-only, detector none at landing (the accuracy is backend-codegen fact). UPSTREAM: merged cubecl master at the pin (#2153) — decision content, never a PR. Fixture: fixtures/b518_sec_fixtures.rs f518_r8a (the band arm: naive exp(x)−1 loses ~2e-2 relative at the 1e-5..0.5 band edge, the Horner series holds ≤4-ulp-class accuracy across both signs; the fold-proof arm: the (a+1)−1 spelling collapses to a+0 under the folding transformation, the x·p form does not; the dtype arm: the comptime degree key extends the ladder for wide mantissas; the specials arm: 0/−0/±inf/NaN map exactly). Source: shardl/cubecl @ 46939d0ee8e7130826ba31e672594a35857317c2 (#2153, merged), MIT — crates/cubecl-core/src/rewrites/primitives/exp.rs-class expm1 polyfill (the doc comment + the Horner ladder + the comptime degree key at the pin). T0 clone .raw/leads1213e/cubecl 2026-12-13 @ 72de2c76, quotes byte-verified via git show at the pin. Quotes verbatim at the pin. Batch 518 / Plan 494.".to_string(),
            buggy_code: r"// THE NARROW BAND: the polyfill trusts the naive form everywhere
// except a tiny sliver near zero — but exp(x)-1 loses precision
// through catastrophic cancellation across the whole 1e-5..0.5 band
// (1 + x rounds x away as x shrinks; exp amplifies the rounding).
// The term list is also a plain sum — a compiler that folds
// (a + 1) - 1 shapes can collapse the whole construction.
fn expm1_polyfill(x: f32) -> f32 {
    if x.abs() < 1e-5 {
        // series (any spelling — the band is the bug here)
        let mut p = 1.0_f32;
        p = p * x + 0.5;
        p = p * x + 1.0 / 6.0;
        let t = x * p;
        return t;
    }
    // WRONG for 1e-5 <= |x| < 0.5: exp(x) ≈ 1 + x here, so
    // exp(x) - 1 cancels catastrophically (x = 0.4: ~2e-2 relative).
    x.exp() - 1.0
}
".to_string(),
            fixed_code: r"// FIXED: the band covers the loss region (|x| < 0.5 uses the
// series — the naive form only beyond it); the series is the x·p
// Horner form, fold-proof against (a+1)-1 algebra; the degree is
// keyed at comptime by the mantissa width (9 for f32-class, 15 for
// f64-class); specials map to expm1's answers.
fn expm1_polyfill(x: f32) -> f32 {
    if !x.is_finite() {
        return if x.is_nan() { f32::NAN } else if x > 0.0 { f32::INFINITY } else { -1.0 };
    }
    if x == 0.0 { return x; } // 0 and -0 kept
    if x.abs() >= 0.5 {
        // outside the loss region: exp(x) is far enough from 1.
        return x.exp() - 1.0;
    }
    // Horner, x·p form — never (a + 1) - 1.
    let mut p = 1.0_f32 / 362_880.0; // 1/9!
    p = p * x + 1.0 / 40_320.0;
    p = p * x + 1.0 / 5_040.0;
    p = p * x + 1.0 / 720.0;
    p = p * x + 1.0 / 120.0;
    p = p * x + 1.0 / 24.0;
    p = p * x + 1.0 / 6.0;
    p = p * x + 0.5;
    p = p * x + 1.0;
    x * p // x·(1 + x/2 + …) — the cancellation never happens
}

// f64-class ladders extend the SAME accumulator at comptime:
// six more terms (x^15/15! down to x^9/9!) keyed on mantissa bits.
".to_string(),
            family: SecFamily::Numerics,
        },

        // ══ unproved-completion-poisons-and-retains (DropLeak;
        // suggest-only; Batch 518) ══
        SecRule {
            rule_id: "unproved-completion-poisons-and-retains".to_string(),
            sec_concept: "a completion whose drain (synchronize) FAILED must poison the engine and RETAIN the owner, never proceed unproven — the drain error arms `poisoned = true` + `owner.poison()` and every downstream gate answers the typed unproved error; the panic names it (\"EXL3 completion unproved; owner retained\"); `checkHealthy()` runs before each submit and blank/malformed overlap flags refuse at startup. THE SOURCE \
(ashhart/tensorfold @ `69c45323…` \"qwen4: refuse blank overlap flags and retain owners on unproved CUDA completion\", Apache-2.0; verified at THIS batch's T0 via git show — the diff carries: `if (@hasDecl(B, \"checkHealthy\")) try a.backend.checkHealthy();` before each submit; the drain error arm `g.backend.poison();`; the gate field `poisoned: bool = false`; `if (l.poisoned) @panic(\"EXL3 completion unproved; owner retained\");`; `if (l.poisoned) return error.Qwen4UnprovedCompletion;` at EVERY downstream gate; the poison setter `pub fn poison(self: *Self) void` + `pub fn checkHealthy(self: *const Self) !void { if (!self.healthy()) return error.Qwen4UnprovedCompletion; }`; the blank overlap-flag refusal in the commit title). THE LAW: (a) A FAILED PROOF MAKES THE ENGINE UNUSABLE, NOT DISPOSED — poison() flips the gate; nothing downstream proceeds past it; (b) RETAIN THE OWNER — no freeing Drop on the poisoned engine: anything that might read unproven state keeps it resident (the deliberate-leak-until-quiescence discipline); (c) EVERY DOWNSTREAM GATE ANSWERS THE SAME TYPED ERROR — Qwen4UnprovedCompletion at each consumption site, never a partial read; (d) HEALTH BEFORE SUBMIT — checkHealthy() runs before each new submit so a poisoned engine refuses work at the door, not mid-flight; (e) THE ENV LAW INSTANCE — blank/malformed overlap flags refuse at startup by name (the strict-env discipline). REGIME: async GPU/IO completion paths whose consumers need proof of drain (completion → synchronize → consume), engine lifecycles with health gates, CUDA event/class completion protocols. \
ANTI-REGIMES: the RELEASE halves (sec device-live-resource-no-freeing-drop-quiescence-close B439 owns WHEN a device-live resource may finally free — quiescence; THIS the poison arm that PREVENTS reads before any release decision; compose: a poisoned engine never reaches the quiescence close); sec failed-gather-disposes-every-acquired-seal B500 owns FAILURE-path DISPOSAL of acquired units (what a failed acquisition releases — THIS what a failed PROOF refuses to release: the owner is retained, the engine unusable — the two failure laws meet at 'nothing unproven is observable'); kernel_opt fail-closed-page-pool-tlb-flush-before-remap (B507) the device-translate twin (a translation gate that stays shut until a flush proves — the same fail-shut-until-proven shape on the memory plane). \
ADJUDICATIONS both directions (dedup verified at THIS batch's HEAD, 3+ vocabularies — 'poison', 'unproved', 'drain.*fail|synchronize.*fail' over sec + the B439/B500 family files): B439 + B500 own the release/disposal halves — compose-never-merge, named above; B507 the flush-gate twin — compose; `sec::warned-decode-second-fill-sentinel-agreement` (B487) owns the warned-decode re-verification — adjacent fail-closed discipline, distinct axis. GRADE B− decision content, suggestion-only NotBenchable-by-domain (the win metric is the unproven-read class eliminated — a correctness/ownership protocol, no latency axis). Suggest-only, detector none at landing (the poison/retain protocol spans commits). UPSTREAM: the source's own landed fix at the pin — decision content, never a PR. Fixture: fixtures/b518_sec_fixtures.rs f518_r9a (the trap: a failed drain proceeding to consume — the unproven read; the fixed path poisons, retains, and every downstream gate answers the typed error; checkHealthy refuses the next submit at the door; the healthy path submits normally). Source: ashhart/tensorfold @ 69c45323f12b41fa37732ba74652f0b7ee4ec7a7, Apache-2.0 — the qwen4 completion lane (the drain arm + the poisoned gate field + the per-gate errors + the checkHealthy submit gate + the poison setter at the pin). T0 clone .raw/leads1213e/tensorfold 2026-12-13 @ a9e419cc, quotes byte-verified via git show at the pin. Quotes verbatim at the pin. Batch 518 / Plan 494.".to_string(),
            buggy_code: r"// THE UNPROVEN READ: the completion path drains (synchronizes) and
// IGNORES the drain result — a failed sync leaves the engine in an
// unproven state, and every later consumer reads it as if the
// completion landed. No gate, no poison, no record: the unproven
// state ships as truth.
fn complete(side: &mut Side, owner: &mut Engine) -> Result<(), Err> {
    let _ = side.drain(); // the failure is discarded
    consume(side)         // reads possibly-never-completed state
}

fn submit(owner: &Engine, work: Work) -> Result<(), Err> {
    // no health check: a wedged engine accepts more work.
    owner.push(work)
}
".to_string(),
            fixed_code: r#"// FIXED: the drain error POISONS the engine and RETAINS the owner;
// every downstream gate answers the typed unproved error; the panic
// names it; checkHealthy() runs before each submit so a poisoned
// engine refuses at the door.
fn complete(side: &mut Side, owner: &mut Engine) -> Result<(), Err> {
    if side.drain().is_err() {
        owner.poison(); // the gate flips; nothing downstream proceeds
        return Err(Err::Unproved);
    }
    if owner.poisoned {
        return Err(Err::Unproved); // every gate answers the same error
    }
    consume(side)
}

fn submit(owner: &Engine, work: Work) -> Result<(), Err> {
    owner.check_healthy()?; // the door check
    owner.push(work)
}

struct Engine { poisoned: bool }
impl Engine {
    fn poison(&mut self) { self.poisoned = true; }
    fn check_healthy(&self) -> Result<(), Err> {
        if self.poisoned { Err(Err::Unproved) } else { Ok(()) }
    }
}
// The panic spelling names it: "completion unproved; owner retained"
// — the owner is NEVER freed on this path (retain, not dispose).
"#.to_string(),
            family: SecFamily::DropLeak,
        },
    ]
}
