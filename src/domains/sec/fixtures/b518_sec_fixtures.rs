//! Batch 518 sec fixture preflight — the 12-13d delta-sweep staged pool's
//! sec half (Plan 494). Sources: shardl/cubecl @ `46939d0…` (#2153, MIT,
//! R8 the expm1 polyfill band) + ashhart/tensorfold @ `69c45323…` (Apache-2.0,
//! R9 the unproved-completion poison-and-retain). T0 clone
//! `.raw/leads1213e` 2026-12-13 — every quote in the entries
//! byte-verified at its pin. ORIGINAL MODELS ONLY — the transcription
//! law: original reproductions of the DECISIONS, zero source pasted.
//!
//! Compiled AND executed BEFORE entry (from `src/domains/sec/fixtures/`):
//! `rustc --edition 2021 -o /tmp/b518_sec_dbg b518_sec_fixtures.rs && /tmp/b518_sec_dbg`
//! and the optimized variant
//! `rustc --edition 2021 -C opt-level=3 -o /tmp/b518_sec_opt b518_sec_fixtures.rs && /tmp/b518_sec_opt`
//! (both exit 0, all PASS, zero warnings).
//!
//! Arms (every arm's report name starts f518):
//! - `f518_r8a`  the expm1 band law — the naive exp(x)-1 spelling loses
//!   ~1e-3-class relative accuracy at the old 1e-5 band edge (the loss
//!   grows toward the band edge); the Horner x·p series holds ≤1e-6
//!   across both signs in the band; the FOLD arm: the (s+1)-1 spelling
//!   is a different (rounded) value than s — the fold-proof form never
//!   crosses +1/−1; the dtype arm: the comptime degree key (9 vs 15);
//!   the specials arm: 0/−0/±inf/NaN map exactly; the fixed band: the
//!   naive form only beyond |x| ≥ 0.5 where it genuinely holds.
//! - `f518_r9a`  the poison-and-retain law — a failed drain poisons, the
//!   owner is RETAINED (no dispose), every downstream gate answers the
//!   same typed error, checkHealthy refuses the next submit at the
//!   door; the trap: the discarded-drain spelling reads unproven state;
//!   the healthy path submits normally.

#![allow(dead_code)]

use std::process::exit;

static mut RUNS: usize = 0;
static mut FAILURES: usize = 0;

fn report(name: &str, ok: bool, why: &str) {
    unsafe { RUNS += 1 };
    if ok {
        println!("PASS {name}");
    } else {
        println!("FAIL {name}: {why}");
        unsafe { FAILURES += 1 };
    }
}

// ════════════════════════════════════════════════════════════════════
// R8 vocabulary — the expm1 polyfill band.
// ════════════════════════════════════════════════════════════════════

/// The OLD band spelling: the series only inside |x| < 1e-5 — the loss
/// region 1e-5..0.5 runs the naive form.
fn expm1_old_band(x: f32) -> f32 {
    if x.abs() < 1e-5 {
        let mut p = 1.0_f32;
        p = p * x + 0.5;
        p = p * x + 1.0 / 6.0;
        return x * p;
    }
    x.exp() - 1.0
}

/// The FIXED spelling: the band covers the loss region (|x| < 0.5);
/// the Horner x·p form; the degree keyed at comptime by mantissa bits;
/// specials kept.
fn expm1_fixed(x: f32) -> f32 {
    if x.is_nan() {
        return f32::NAN;
    }
    if x == f32::INFINITY {
        return f32::INFINITY;
    }
    if x == f32::NEG_INFINITY {
        return -1.0;
    }
    if x == 0.0 {
        return x; // 0 and -0 kept (sign preserved)
    }
    if x.abs() >= 0.5 {
        // outside the loss region: exp(x) is far enough from one.
        return x.exp() - 1.0;
    }
    // Horner, x·p form — never (a + 1) - 1. Degree 9 (f32-class).
    let mut p = 1.0_f32 / 362_880.0; // 1/9!
    p = p * x + 1.0 / 40_320.0;
    p = p * x + 1.0 / 5_040.0;
    p = p * x + 1.0 / 720.0;
    p = p * x + 1.0 / 120.0;
    p = p * x + 1.0 / 24.0;
    p = p * x + 1.0 / 6.0;
    p = p * x + 0.5;
    p = p * x + 1.0;
    x * p
}

/// The comptime degree key: mantissa bits decide the ladder length.
const fn series_degree(mantissa_bits: u32) -> usize {
    if mantissa_bits > 32 { 15 } else { 9 }
}

/// The FOLD hazard: the (s + 1) - 1 spelling — a compiler that folds
/// the +1/−1 pair collapses it and reintroduces the cancellation.
fn folded_spelling(x: f32, p: f32) -> f32 {
    let s = x * p;
    (s + 1.0) - 1.0 // the foldable shape
}

fn f518_r8a() {
    // (1) the band arm: at the OLD band edge (x = 1e-5, exactly on the
    // old boundary, so the old spelling runs NAIVE) the naive form
    // loses ~1e-3-class relative accuracy; the series holds ≤1e-6.
    let x = 1e-5_f32;
    let truth = (x as f64).exp_m1(); // f64 ground truth
    let naive = x.exp() - 1.0_f32; // what the old band edge serves
    let rel_err = |v: f64| ((v - truth) / truth).abs();
    report(
        "f518_r8a_1_naive_loses_at_band_edge",
        rel_err(naive as f64) > 1e-4,
        "the naive spelling must lose measurable accuracy at the old band edge (the loss region)",
    );
    let series = expm1_fixed(x);
    report(
        "f518_r8a_2_series_holds_in_band",
        rel_err(series as f64) < 1e-6,
        "the fixed series spelling must hold ~1e-6-class accuracy inside the band",
    );

    // (2) both signs across the band.
    let neg = expm1_fixed(-0.3_f32) as f64;
    let neg_truth = (-0.3_f64).exp_m1();
    report(
        "f518_r8a_3_both_signs",
        ((neg - neg_truth) / neg_truth).abs() < 1e-6,
        "the series must hold across both signs in the band",
    );

    // (3) the fold arm: the (s+1)-1 spelling is NOT s — the +1 step
    // rounds s onto the ulp grid near 1; the x·p form never crosses.
    let s = x * (1.0 + x * 0.5); // ≈ 1.000005e-5
    let folded = folded_spelling(x, 1.0 + x * 0.5);
    report(
        "f518_r8a_4_fold_changes_value",
        folded != s,
        "the (s+1)-1 spelling must differ from s (the folding hazard the x·p form removes)",
    );

    // (4) the dtype arm: the comptime degree key.
    report(
        "f518_r8a_5_dtype_keyed_degree",
        series_degree(24) == 9
            && series_degree(32) == 9
            && series_degree(53) == 15
            && series_degree(33) == 15,
        "the degree must key at comptime on the mantissa width (9 for ≤32-bit, 15 for f64-class)",
    );

    // (5) the specials arm: 0/−0/±inf/NaN map exactly.
    let neg_zero = expm1_fixed(-0.0_f32);
    report(
        "f518_r8a_6_specials_kept",
        expm1_fixed(0.0) == 0.0
            && neg_zero == 0.0
            && neg_zero.is_sign_negative()
            && expm1_fixed(f32::INFINITY) == f32::INFINITY
            && expm1_fixed(f32::NEG_INFINITY) == -1.0
            && expm1_fixed(f32::NAN).is_nan(),
        "0/-0/+inf/-inf/NaN must map to expm1's mathematical answers",
    );

    // (6) the fixed band edge: beyond 0.5 the naive form genuinely
    // holds (the switch is exactly where precision is no longer lost).
    let big = 0.7_f32;
    let big_err = ((expm1_fixed(big) as f64 - (big as f64).exp_m1()) / (big as f64).exp_m1()).abs();
    report(
        "f518_r8a_7_naive_holds_beyond_band",
        big_err < 1e-7,
        "beyond the band the naive spelling must genuinely hold (the switch point is the loss boundary)",
    );

    // (7) the old spelling at a mid-band point also serves the naive
    // form — the whole 1e-5..0.5 region was exposed, not one point.
    let mid = 1e-4_f32;
    let mid_old = expm1_old_band(mid) as f64;
    let mid_err = ((mid_old - (mid as f64).exp_m1()) / (mid as f64).exp_m1()).abs();
    report(
        "f518_r8a_8_whole_band_exposed",
        mid_err > 1e-6,
        "the old band must expose the naive form across the mid band (not one point)",
    );
}

// ════════════════════════════════════════════════════════════════════
// R9 vocabulary — the unproved-completion poison-and-retain law.
// ════════════════════════════════════════════════════════════════════

#[derive(Debug, PartialEq)]
enum Err {
    Unproved,
    Other,
}

struct Engine {
    poisoned: bool,
    /// RETAIN: the owner is never dropped on the poison path — the
    /// retained flag models the custody (nothing frees the engine).
    retained: bool,
}

impl Engine {
    fn new() -> Self {
        Self {
            poisoned: false,
            retained: true,
        }
    }
    fn poison(&mut self) {
        self.poisoned = true;
        // RETAIN: no dispose, no free — the owner stays resident.
        self.retained = true;
    }
    fn check_healthy(&self) -> Result<(), Err> {
        if self.poisoned {
            Err(Err::Unproved)
        } else {
            Ok(())
        }
    }
}

struct Side {
    drain_ok: bool,
}

impl Side {
    fn drain(&self) -> Result<(), Err> {
        if self.drain_ok {
            Ok(())
        } else {
            Err(Err::Other) // the synchronize failure class
        }
    }
}

/// THE TRAP: the drain result discarded — the unproven state ships.
fn complete_trap(side: &Side, owner: &Engine, consumed: &mut bool) -> Result<(), Err> {
    let _ = side.drain();
    if owner.poisoned {
        return Err(Err::Unproved);
    }
    *consumed = true; // reads possibly-never-completed state
    Ok(())
}

/// FIXED: the drain error arms poison + retain; every gate answers the
/// typed error; checkHealthy before each submit.
fn complete_fixed(side: &Side, owner: &mut Engine, consumed: &mut bool) -> Result<(), Err> {
    if side.drain().is_err() {
        owner.poison();
        return Err(Err::Unproved);
    }
    if owner.poisoned {
        return Err(Err::Unproved);
    }
    *consumed = true;
    Ok(())
}

fn submit(owner: &Engine, pushed: &mut bool) -> Result<(), Err> {
    owner.check_healthy()?;
    *pushed = true;
    Ok(())
}

fn f518_r9a() {
    // (1) the trap: a failed drain + a non-poisoned engine → the unproven
    // read ships (consumed = true on a state nobody proved).
    let mut consumed = false;
    let bad = Side { drain_ok: false };
    let owner = Engine::new();
    let r = complete_trap(&bad, &owner, &mut consumed);
    report(
        "f518_r9a_1_trap_unproven_read",
        r.is_ok() && consumed,
        "the discarded-drain spelling must consume unproven state (the trap being named)",
    );

    // (2) the fixed path: the failed drain poisons + retains.
    let mut consumed2 = false;
    let mut owner2 = Engine::new();
    let r2 = complete_fixed(&bad, &mut owner2, &mut consumed2);
    report(
        "f518_r9a_2_drain_poisons",
        r2 == Err(Err::Unproved) && owner2.poisoned && !consumed2,
        "the failed drain must poison the engine and refuse the typed unproved error",
    );
    report(
        "f518_r9a_3_owner_retained",
        owner2.retained,
        "the owner must be RETAINED on the poison path (never disposed)",
    );

    // (3) every downstream gate answers the same typed error.
    let mut consumed3 = false;
    let r3 = complete_fixed(&Side { drain_ok: true }, &mut owner2, &mut consumed3);
    report(
        "f518_r9a_4_all_gates_typed",
        r3 == Err(Err::Unproved) && !consumed3,
        "every downstream gate must answer the same typed unproved error",
    );

    // (4) checkHealthy refuses the next submit at the door.
    let mut pushed = false;
    let r4 = submit(&owner2, &mut pushed);
    report(
        "f518_r9a_5_door_check_refuses",
        r4 == Err(Err::Unproved) && !pushed,
        "checkHealthy must refuse the next submit before any work is accepted",
    );

    // (5) the healthy path submits normally.
    let mut pushed2 = false;
    let mut healthy = Engine::new();
    let r5 = complete_fixed(&Side { drain_ok: true }, &mut healthy, &mut consumed2);
    let r6 = submit(&healthy, &mut pushed2);
    report(
        "f518_r9a_6_healthy_serves",
        r5.is_ok() && r6.is_ok() && pushed2,
        "the healthy path must submit and consume normally",
    );
}

fn main() {
    f518_r8a();
    f518_r9a();

    let runs = unsafe { RUNS };
    let failures = unsafe { FAILURES };
    println!("b518_sec: {runs} runs, {failures} failures");
    if failures > 0 {
        exit(1);
    }
    exit(0);
}
