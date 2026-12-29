//! Batch 631 `rust_perf` fixture preflight — the xirtus wave-2 POOL tranche 3,
//! the staged pair (Plan 635 T6 pool clause / Research 639 wave-2 addendum).
//! Source: Foreplay @ `2df00741a6de` (`foreplay-fauna` + `foreplay-physics`,
//! both MPL-2.0; extracted per-file via `git show <pin>:<path>` — the repo's
//! docs/trajectories paths carry `:` and refuse Windows tree ops; the clone
//! rode `--no-checkout` for the same reason). ORIGINAL MODELS ONLY (the
//! transcription law — the source is never pasted). r1 LESSON CARRIED: every
//! model is derived FROM THE CALLED HELPER'S BODY (`settles`' substep loop,
//! `update_duals_and_penalties`' three-predicate gate), never from the cited
//! function's name.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b631_perf_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Arms:
//! - f631_n5_*: the count formula (the exact pins + the clamp edges), the
//!   per-part phase band (ceil keeps it where floor breaks it), the decay
//!   identity (critical damping 2w => the per-substep eigenvalue 1-phi:
//!   monotone inside the 0.3 budget), the divergence contrast (the single
//!   step at phase 4.5 reads lambda -3.5 — swings wider each time), the
//!   cap trade (64 parts keeps stability to w*dt < 128, the phase exceeds
//!   0.3 there — bounded cost over fast decay, disclosed).
//! - f631_n1_*: the three-predicate gate (the dual step unconditional; the
//!   strict shrink boundary; the convergence-floor no-op), the beta clamp
//!   (max(1.0)), the ceiling (min(k_max)), the intake clamp on the shrink
//!   ratio (0.05..0.99), the unilateral residual + the dual clamp, the
//!   stuck-constraint lifecycle (flat residual escalates every iteration
//!   to the ceiling).

// ───── N5 model: the semi-implicit Euler spring, derived from the body ─────

/// the substep count: `let parts = (w * dt / 0.3).ceil().clamp(1.0, 64.0)`
fn substep_parts(w: f32, dt: f32) -> u32 {
    (w * dt / 0.3).ceil().clamp(1.0, 64.0) as u32
}

/// the FIXED model — `settles`' body verbatim shape (gait.rs:309-320):
/// the count derives from the phase, dt splits, semi-implicit Euler per part.
fn settles_substepped(x: &mut f32, v: &mut f32, to: f32, w: f32, dt: f32) -> u32 {
    let parts = substep_parts(w, dt);
    let dt = dt / parts as f32;
    for _ in 0..parts {
        *v = *v + ((to - *x) * (w * w) - *v * (2.0 * w)) * dt;
        *x = *x + *v * dt;
    }
    parts
}

/// the NAIVE model — one step at the frame dt (the buggy_code's form).
fn settles_single(x: &mut f32, v: &mut f32, to: f32, w: f32, dt: f32) {
    *v = *v + ((to - *x) * (w * w) - *v * (2.0 * w)) * dt;
    *x = *x + *v * dt;
}

#[test]
fn f631_n5_count_formula_pins() {
    // the formula: ceil(w*dt / 0.3), clamped [1, 64]. The pins sit safely
    // OFF the ceil-identity boundaries (w*dt/0.3 a whole number) — those
    // points are unrepresentable in f32 (0.6, 1.8, 3.0 all carry sub-ulp
    // error that flips ceil either way), so the boundary behavior is
    // ceil's own, never the rule's decision content.
    assert_eq!(substep_parts(9.0, 0.05), 2, "w*dt = 0.45 -> p = 1.5 -> ceil 2");
    assert_eq!(substep_parts(9.0, 0.02), 1, "w*dt = 0.18 -> p = 0.6 -> ceil 1 (the floor)");
    assert_eq!(substep_parts(9.0, 0.005), 1, "w*dt = 0.045 -> p = 0.15 -> ceil 1");
    assert_eq!(substep_parts(9.0, 0.12), 4, "w*dt = 1.08 -> p = 3.6 -> ceil 4");
    assert_eq!(substep_parts(9.0, 0.25), 8, "w*dt = 2.25 -> p = 7.5 -> ceil 8");
    assert_eq!(substep_parts(9.0, 2.0), 60, "w*dt = 18 -> p = 60 -> ceil 60 (inside the cap)");
    assert_eq!(substep_parts(9.0, 30.0 / 9.0), 64, "w*dt = 30 -> p = 100 -> the 64 cap");
}

#[test]
fn f631_n5_phase_band_ceil_load_bearing() {
    // every UNCLAMPED count keeps the per-part phase <= 0.3: parts = ceil(p)
    // >= p where p = w*dt/0.3, so phi = w*dt/parts = 0.3*p/parts <= 0.3.
    // FLOOR would break the band whenever p is not a whole number.
    for &dt in &[0.05f32, 0.067, 0.1, 0.2, 0.33, 0.45] {
        let p = 9.0 * dt / 0.3;
        let parts = substep_parts(9.0, dt);
        if parts < 64 {
            let phi = 9.0 * dt / parts as f32;
            assert!(
                phi <= 0.3 + 1e-6,
                "dt {dt}: parts {parts} keeps phi {phi} <= 0.3"
            );
            if p.fract() > 1e-4 {
                let floor_parts = p.floor().max(1.0) as u32;
                let phi_floor = 9.0 * dt / floor_parts as f32;
                assert!(
                    phi_floor > 0.3,
                    "dt {dt}: the floor count {floor_parts} breaks the band (phi {phi_floor} > 0.3) — the ceil is load-bearing"
                );
            }
        }
    }
    // the boundary the notes name: w*dt = 0.61 -> p = 2.033:
    // floor = 2 -> phi = 0.305 > 0.3 (OUT); ceil = 3 -> phi = 0.2033 (IN)
    let wdt = 9.0f32 * (0.61f32 / 9.0f32); // w*dt = 0.61 within f32
    let p = wdt / 0.3;
    assert!((p - 2.033_333f32).abs() < 1e-2, "p = {p} ~ 2.033");
    let phi_floor = wdt / 2.0;
    assert!(phi_floor > 0.3, "the floor count leaves phi {phi_floor} above the band");
    let parts_ceil = substep_parts(9.0, 0.61f32 / 9.0f32);
    assert_eq!(parts_ceil, 3, "p = 2.033 -> ceil 3");
    let phi_ceil = wdt / parts_ceil as f32;
    assert!(phi_ceil <= 0.3, "the ceil count keeps phi {phi_ceil} inside the band");
}

#[test]
fn f631_n5_decay_identity_monotone_inside_the_budget() {
    // the source's damping term is 2.0*w — CRITICAL damping — so the
    // discrete substep's eigenvalue is (1 - phi) (double root): inside the
    // 0.3 budget the decay is MONOTONE (lambda in [0.7, 1), no sign flip,
    // no overshoot — the doc's "never swings past to" is exact).
    let (w, dt, to) = (9.0f32, 0.05f32, 0.0f32);
    let (mut x, mut v) = (1.0f32, 0.0f32);
    let parts = settles_substepped(&mut x, &mut v, to, w, dt);
    assert_eq!(parts, 2, "the frame runs 2 substeps (w*dt = 0.45)");
    let phi = w * (dt / parts as f32);
    assert!(phi <= 0.3, "the per-part phase {phi} stays in the budget");
    // monotone: the amplitude shrank and the sign did not flip
    assert!(x > 0.0, "no overshoot past to (the sign held — both eigenvalues positive at phi <= 0.3)");
    assert!(x < 1.0, "the amplitude decayed ({x} < 1)");
    // the known answer from the body's arithmetic (substep 1:
    // v = -81*0.025 = -2.025, x = 1 - 2.025*0.025 = 0.9494; substep 2:
    // v = -2.025 + (-0.9494*81 + 2.025*18)*0.025, x = 0.9494 + v*0.025
    // = 0.8735): the discrete symplectic map carries DISTINCT eigenvalues
    // (the continuum critical-damping double root does not transfer), so
    // the pin is the measured value, never a closed form.
    assert!((x - 0.8735).abs() < 1e-2, "the known answer: x = {x} ~ 0.8735");
    // 20 frames converge hard (monotone, bounded, never past to)
    let (mut x20, mut v20) = (1.0f32, 0.0f32);
    for _ in 0..20 {
        settles_substepped(&mut x20, &mut v20, to, w, dt);
        assert!(x20 >= 0.0 && x20 <= 1.0, "bounded above by the start, above to — monotone");
        assert!(v20 <= 0.0, "the velocity stays restoring (no overshoot energy)");
    }
    assert!(x20 < 0.01, "converged: {x20} < 1e-2 after 20 frames");
}

#[test]
fn f631_n5_single_step_diverges_swing_wider() {
    // the doc-comment's named failure: at phase 4.5 the single step reads
    // lambda = 1 - 4.5 = -3.5 — alternating sign, growing magnitude,
    // the literal "swings wider each time".
    let (w, dt, to) = (9.0f32, 0.5f32, 0.0f32);
    let (mut x, mut v) = (1.0f32, 0.0f32);
    settles_single(&mut x, &mut v, to, w, dt);
    assert!(x < -19.0, "one step: x = {x} swung past to to -19.25 (lambda -3.5)");
    let mut prev_abs = x.abs();
    for i in 0..3 {
        settles_single(&mut x, &mut v, to, w, dt);
        assert!(x.abs() > prev_abs * 3.0, "step {i}: |x| = {} swings wider (|lambda| = 3.5)", x.abs());
        prev_abs = x.abs();
    }
    // the SAME state through the substepped form stays bounded and decays:
    // parts = ceil(4.5/0.3) = 15, per-part phase = 0.3, lambda = 0.7.
    let (mut xs, mut vs) = (1.0f32, 0.0f32);
    let parts = settles_substepped(&mut xs, &mut vs, to, w, dt);
    assert_eq!(parts, 15, "the phase budget splits the 4.5 frame into 15 parts");
    assert!(xs > 0.0 && xs < 1.0, "the substepped form decayed monotonically ({xs})");
}

#[test]
fn f631_n5_cap_trade_disclosed() {
    // at the 64 cap the phase EXCEEDS 0.3 (bounded cost over fast decay —
    // the honest trade). The DISCRETE stability band is phi < 2(sqrt(2)-1)
    // ~ 0.828 (where the map's smaller eigenvalue crosses -1), so the
    // capped form stays stable while w*dt < 64 * 0.828 ~ 53 — and past
    // that even the capped form diverges (the calibration's honest bound).
    let (w, to) = (9.0f32, 0.0f32);
    let dt = 30.0 / 9.0; // w*dt = 30 -> 100 raw -> 64 parts
    let (mut x, mut v) = (1.0f32, 0.0f32);
    let parts = settles_substepped(&mut x, &mut v, to, w, dt);
    assert_eq!(parts, 64);
    let phi = w * (dt / parts as f32);
    assert!(phi > 0.3, "the cap lets phi {phi} exceed the 0.3 decay budget");
    assert!(phi < 0.828, "the cap still holds the stability band (phi {phi} < 0.828)");
    assert!(x > 0.0 && x < 1.0, "the capped run still decays monotonically ({x})");
    // inside the stability edge: w*dt = 50 -> phi = 0.781 < 0.828 —
    // stable but the smaller eigenvalue is negative: oscillatory decay
    // (sign flips, amplitude shrinks)
    let dt_in = 50.0 / 9.0;
    let (mut xi, mut vi) = (1.0f32, 0.0f32);
    let parts_i = settles_substepped(&mut xi, &mut vi, to, w, dt_in);
    assert_eq!(parts_i, 64);
    assert!(xi.abs() < 2.0, "the oscillatory decay stays bounded ({xi})");
    // past the edge: w*dt = 55 -> phi = 0.859 > 0.828 — even the capped
    // form no longer converges (the calibration's honest limit, disclosed)
    let dt_over = 55.0 / 9.0;
    let (mut xo, mut vo) = (1.0f32, 0.0f32);
    let parts_o = settles_substepped(&mut xo, &mut vo, to, w, dt_over);
    assert_eq!(parts_o, 64, "the cap is already maxed — the budget cannot help past the band");
    assert!(xo.abs() > 1.0 || !xo.is_finite(), "past w*dt ~ 53 even the capped form diverges ({xo})");
}

// ───── N1 model: the three-predicate gate, derived from the body ─────

#[derive(Clone)]
struct ConstraintState {
    penalty: f32,
    lambda: f32,
    prev_residual: f32,
}

#[derive(Clone, Copy)]
struct GateConfig {
    penalty_growth: f32,
    max_penalty: f32,
    residual_shrink_ratio: f32,
}

impl GateConfig {
    fn source_default() -> Self {
        Self {
            penalty_growth: 2.0,
            max_penalty: 1.0e9,
            residual_shrink_ratio: 0.5,
        }
    }
    fn beta(&self) -> f32 {
        self.penalty_growth.max(1.0)
    }
    fn k_max(&self) -> f32 {
        self.max_penalty
    }
    fn shrink(&self) -> f32 {
        self.residual_shrink_ratio.clamp(0.05, 0.99)
    }
}

/// the distance-class gate — `update_duals_and_penalties`' body verbatim shape
/// (the dual step unconditional; the gate; prev recorded after).
fn gate_step(
    c: &mut ConstraintState,
    err: f32,
    unilateral_max: bool,
    cfg: &GateConfig,
) -> f32 {
    let res = if unilateral_max {
        err.max(0.0)
    } else {
        err.abs()
    };
    c.lambda += c.penalty * err;
    if unilateral_max {
        c.lambda = c.lambda.max(0.0);
    }
    if res > 1.0e-5 && res > cfg.shrink() * c.prev_residual {
        c.penalty = (c.penalty * cfg.beta()).min(cfg.k_max());
    }
    c.prev_residual = res;
    res
}

#[test]
fn f631_n1_converging_constraint_never_escalates() {
    // the residual halves every iteration: res <= shrink * prev holds from
    // the second measurement — the penalty NEVER grows (the solver stays
    // soft where it is winning).
    let cfg = GateConfig::source_default();
    let mut c = ConstraintState { penalty: 100.0, lambda: 0.0, prev_residual: 0.0 };
    // iteration 1: prev = 0 (zero-init) — any residual above the floor is
    // > shrink*0, so the FIRST measurement can escalate (the source's own
    // zero-init behavior: prev_residual starts 0)
    let r1 = gate_step(&mut c, 0.4, false, &cfg);
    assert_eq!(r1, 0.4);
    assert_eq!(c.penalty, 200.0, "the first measurement escalates (0.4 > 0.5*0)");
    // iteration 2: the residual halved: 0.2 <= 0.5*0.4 = 0.2 — strict >
    // fails -> NO escalation
    gate_step(&mut c, 0.2, false, &cfg);
    assert_eq!(c.penalty, 200.0, "a shrinking residual keeps its penalty (strict)");
    // iteration 3: halved again
    gate_step(&mut c, 0.1, false, &cfg);
    assert_eq!(c.penalty, 200.0, "still winning: no growth");
}

#[test]
fn f631_n1_stuck_constraint_escalates_to_the_ceiling() {
    // a flat residual above the floor: every iteration fails the shrink
    // test (res > shrink*prev holds when prev == res) and escalates by
    // beta until the ceiling clamps it.
    let cfg = GateConfig::source_default();
    let mut c = ConstraintState { penalty: 100.0, lambda: 0.0, prev_residual: 0.01 };
    for i in 0..40 {
        let res = gate_step(&mut c, 0.01, false, &cfg);
        assert_eq!(res, 0.01, "the residual is stuck flat");
        if i < 30 {
            assert!(c.penalty >= 100.0, "escalating");
        }
    }
    assert_eq!(c.penalty, 1.0e9, "the stuck constraint's penalty rode beta to the ceiling");
    // the ceiling holds under further escalation
    gate_step(&mut c, 0.01, false, &cfg);
    assert_eq!(c.penalty, 1.0e9, "min(k_max) clamps the growth");
}

#[test]
fn f631_n1_convergence_floor_no_op() {
    // a residual at/below 1e-5 is SOLVED: no escalation even when flat.
    // prev = 8e-6, res = 8e-6: the shrink test WOULD pass (8e-6 > 0.5*8e-6
    // = 4e-6, strict) — the floor predicate is what refuses the escalation.
    let cfg = GateConfig::source_default();
    let mut c = ConstraintState { penalty: 500.0, lambda: 0.0, prev_residual: 8.0e-6 };
    let res = gate_step(&mut c, 8.0e-6, false, &cfg);
    assert_eq!(res, 8.0e-6);
    assert_eq!(c.penalty, 500.0, "the floor predicate refuses the escalation even though the shrink test would pass");
    // and the dual still stepped (the dual step is unconditional — the
    // gate gates ONLY the penalty)
    assert_eq!(c.lambda, 500.0 * 8.0e-6, "the dual step ran regardless");
}

#[test]
fn f631_n1_strict_shrink_boundary_binary_exact() {
    // the shrink test is STRICT (>): a residual exactly AT shrink*prev
    // does NOT escalate. Binary-exact values: prev = 0.25, shrink = 0.5,
    // res = 0.125 (0.5 * 0.25 is exact in f32; 0.125 is exact).
    let cfg = GateConfig::source_default();
    let mut c = ConstraintState { penalty: 100.0, lambda: 0.0, prev_residual: 0.25 };
    let boundary = cfg.shrink() * 0.25;
    assert_eq!(boundary, 0.125, "0.5 * 0.25 is exact");
    let res = gate_step(&mut c, boundary, false, &cfg);
    assert_eq!(res, 0.125);
    assert_eq!(c.penalty, 100.0, "res == shrink*prev: the strict > refuses the escalation");
    // one ulp above the boundary escalates
    let mut c2 = ConstraintState { penalty: 100.0, lambda: 0.0, prev_residual: 0.25 };
    let next_up = f32::from_bits(0.125f32.to_bits() + 1);
    gate_step(&mut c2, next_up, false, &cfg);
    assert_eq!(c2.penalty, 200.0, "res just above the boundary escalates");
}

#[test]
fn f631_n1_beta_clamp_and_intake_clamp() {
    // beta = penalty_growth.max(1.0): a sub-1 growth clamps to 1 — the
    // gate never softens a penalty (penalty * 1.0 = no change).
    let cfg_beta = GateConfig { penalty_growth: 0.5, max_penalty: 1.0e9, residual_shrink_ratio: 0.5 };
    assert_eq!(cfg_beta.beta(), 1.0);
    let mut c = ConstraintState { penalty: 100.0, lambda: 0.0, prev_residual: 0.01 };
    gate_step(&mut c, 0.01, false, &cfg_beta);
    assert_eq!(c.penalty, 100.0, "beta clamped to 1: the stuck constraint holds its penalty");
    // the shrink intake clamp: below 0.05 -> 0.05 (hair-trigger), above
    // 0.99 -> 0.99 (nearly deaf) — the config surface is bounded both ways.
    let cfg_lo = GateConfig { penalty_growth: 2.0, max_penalty: 1.0e9, residual_shrink_ratio: 0.0 };
    assert_eq!(cfg_lo.shrink(), 0.05);
    let cfg_hi = GateConfig { penalty_growth: 2.0, max_penalty: 1.0e9, residual_shrink_ratio: 1.5 };
    assert_eq!(cfg_hi.shrink(), 0.99);
}

#[test]
fn f631_n1_unilateral_residual_and_dual_clamp() {
    // the one-sided constraint: the residual reads only the violating
    // direction (err.max(0.0)) and the dual never goes negative.
    let cfg = GateConfig::source_default();
    // slack: err = -0.3 (the wrong direction) -> res = 0 -> the floor
    // predicate fails -> no escalation; the dual clamp holds at 0.
    let mut c = ConstraintState { penalty: 100.0, lambda: 0.0, prev_residual: 0.0 };
    let res = gate_step(&mut c, -0.3, true, &cfg);
    assert_eq!(res, 0.0, "the slack direction is zero-residual");
    assert_eq!(c.lambda, 0.0, "the dual clamp: lambda = max(0, 100 * -0.3) = 0");
    assert_eq!(c.penalty, 100.0, "a slack rope never escalates");
    // the violating direction: err = +0.25 (f32-exact against the 100.0
    // penalty — 100 * 0.25 = 25.0 exact) -> res = 0.25 -> escalates on the
    // first measurement (prev = 0), the dual accumulates POSITIVE.
    let mut c2 = ConstraintState { penalty: 100.0, lambda: 0.0, prev_residual: 0.0 };
    let res2 = gate_step(&mut c2, 0.25, true, &cfg);
    assert_eq!(res2, 0.25);
    assert_eq!(c2.lambda, 25.0, "the dual step accumulates the pull (exact)");
    assert_eq!(c2.penalty, 200.0, "the violating direction escalates");
}

#[test]
fn f631_n1_per_class_gate_uniformity() {
    // the law's shape claim: every constraint class runs the IDENTICAL
    // gate over its own state (distance, pin, rigid attachment, joints
    // per plane). The model: two classes with independent state both
    // escalate/hold by their OWN residuals — one stuck, one converging —
    // in the same pass, without cross-talk.
    let cfg = GateConfig::source_default();
    let mut stuck = ConstraintState { penalty: 10.0, lambda: 0.0, prev_residual: 0.02 };
    let mut winning = ConstraintState { penalty: 10.0, lambda: 0.0, prev_residual: 0.0 };
    gate_step(&mut stuck, 0.02, false, &cfg); // flat -> escalates
    gate_step(&mut winning, 0.0001, false, &cfg); // first measurement, prev = 0
    // 1e-4 is ABOVE the 1e-5 floor — the winning class escalates on its
    // first measurement (prev = 0 zero-init: any above-floor residual
    // beats shrink*0), then holds once shrinking.
    assert_eq!(stuck.penalty, 20.0, "the stuck class escalates");
    assert_eq!(winning.penalty, 20.0, "the winning class escalates ONCE (prev was 0)");
    gate_step(&mut winning, 0.00005, false, &cfg); // halved -> strict test fails
    assert_eq!(winning.penalty, 20.0, "the winning class holds");
    gate_step(&mut stuck, 0.02, false, &cfg); // still flat -> escalates again
    assert_eq!(stuck.penalty, 40.0, "the stuck class keeps escalating");
}
