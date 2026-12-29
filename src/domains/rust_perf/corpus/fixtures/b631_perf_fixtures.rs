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
//!   identity (the discrete map carries DISTINCT eigenvalues — at phi = 0.3
//!   the dominant one reads ~0.825, monotone sign-preserving decay), the
//!   divergence contrast (the single step at phase 4.5 reads a dominant
//!   |lambda| ~ 27.5 — swings wider each time; the first displacement is
//!   -19.25, not the factor), the
//!   cap trade (64 parts holds the stability band — phi < 2(sqrt(2)-1) ~
//!   0.828 — only while w*dt stays under ~53; the phase exceeds 0.3 there —
//!   bounded cost over fast decay, disclosed).
//! - f631_n1_*: the three-predicate gate (the dual step unconditional; the
//!   strict shrink boundary; the convergence-floor no-op), the beta clamp
//!   (max(1.0)), the ceiling (min(k_max)), the intake clamp on the shrink
//!   ratio (0.05..0.99), the unilateral residual + the LOAD-BEARING dual
//!   clamp (the clamp-less form accumulates negative dual on slack passes
//!   — the reviewer's measured case), the warm-start INFINITY reset (the
//!   first measurement after a reset is baseline-only, never escalates —
//!   the zero-init counterfactual escalates once), and the per-class
//!   census (five shrink-gated surfaces — two floors — plus the floor-only
//!   tet-muscle/contact classes that escalate past their floors with no
//!   shrink test), and the stuck-constraint lifecycle (flat residual
//!   escalates every iteration to the ceiling).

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
    assert_eq!(
        substep_parts(9.0, 0.05),
        2,
        "w*dt = 0.45 -> p = 1.5 -> ceil 2"
    );
    assert_eq!(
        substep_parts(9.0, 0.02),
        1,
        "w*dt = 0.18 -> p = 0.6 -> ceil 1 (the floor)"
    );
    assert_eq!(
        substep_parts(9.0, 0.005),
        1,
        "w*dt = 0.045 -> p = 0.15 -> ceil 1"
    );
    assert_eq!(
        substep_parts(9.0, 0.12),
        4,
        "w*dt = 1.08 -> p = 3.6 -> ceil 4"
    );
    assert_eq!(
        substep_parts(9.0, 0.25),
        8,
        "w*dt = 2.25 -> p = 7.5 -> ceil 8"
    );
    assert_eq!(
        substep_parts(9.0, 2.0),
        60,
        "w*dt = 18 -> p = 60 -> ceil 60 (inside the cap)"
    );
    assert_eq!(
        substep_parts(9.0, 30.0 / 9.0),
        64,
        "w*dt = 30 -> p = 100 -> the 64 cap"
    );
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
    assert!(
        phi_floor > 0.3,
        "the floor count leaves phi {phi_floor} above the band"
    );
    let parts_ceil = substep_parts(9.0, 0.61f32 / 9.0f32);
    assert_eq!(parts_ceil, 3, "p = 2.033 -> ceil 3");
    let phi_ceil = wdt / parts_ceil as f32;
    assert!(
        phi_ceil <= 0.3,
        "the ceil count keeps phi {phi_ceil} inside the band"
    );
}

#[test]
fn f631_n5_decay_identity_monotone_inside_the_budget() {
    // the source's damping term is 2.0*w — critical damping in the
    // CONTINUUM — but the DISCRETE semi-implicit map carries DISTINCT
    // eigenvalues (the double root does not transfer): inside the
    // 0.3 budget BOTH eigenvalues sit in (0, 1) (0.825 / 0.485 at
    // phi = 0.3) — monotone sign-preserving decay, no sign flip,
    // no overshoot — the doc's "never swings past to" is exact).
    let (w, dt, to) = (9.0f32, 0.05f32, 0.0f32);
    let (mut x, mut v) = (1.0f32, 0.0f32);
    let parts = settles_substepped(&mut x, &mut v, to, w, dt);
    assert_eq!(parts, 2, "the frame runs 2 substeps (w*dt = 0.45)");
    let phi = w * (dt / parts as f32);
    assert!(phi <= 0.3, "the per-part phase {phi} stays in the budget");
    // monotone: the amplitude shrank and the sign did not flip
    assert!(
        x > 0.0,
        "no overshoot past to (the sign held — both eigenvalues positive at phi <= 0.3)"
    );
    assert!(x < 1.0, "the amplitude decayed ({x} < 1)");
    // the known answer from the body's arithmetic (substep 1:
    // v = -81*0.025 = -2.025, x = 1 - 2.025*0.025 = 0.9494; substep 2:
    // v = -2.025 + (-0.9494*81 + 2.025*18)*0.025, x = 0.9494 + v*0.025
    // = 0.8735): the discrete symplectic map carries DISTINCT eigenvalues
    // (the continuum critical-damping double root does not transfer), so
    // the pin is the measured value, never a closed form.
    assert!(
        (x - 0.8735).abs() < 1e-2,
        "the known answer: x = {x} ~ 0.8735"
    );
    // 20 frames converge hard (monotone, bounded, never past to)
    let (mut x20, mut v20) = (1.0f32, 0.0f32);
    for _ in 0..20 {
        settles_substepped(&mut x20, &mut v20, to, w, dt);
        assert!(
            x20 >= 0.0 && x20 <= 1.0,
            "bounded above by the start, above to — monotone"
        );
        assert!(
            v20 <= 0.0,
            "the velocity stays restoring (no overshoot energy)"
        );
    }
    assert!(x20 < 0.01, "converged: {x20} < 1e-2 after 20 frames");
}

#[test]
fn f631_n5_single_step_diverges_swing_wider() {
    // the doc-comment's named failure: at phase 4.5 the single step's
    // dominant eigenvalue reads ~ -27.5 — alternating sign, growing
    // magnitude, the literal "swings wider each time" (the first
    // displacement -19.25 is the state, not the factor).
    let (w, dt, to) = (9.0f32, 0.5f32, 0.0f32);
    let (mut x, mut v) = (1.0f32, 0.0f32);
    settles_single(&mut x, &mut v, to, w, dt);
    assert!(
        x < -19.0,
        "one step: x = {x} swung past to to -19.25 (the first displacement; the dominant eigenvalue reads ~27.5)"
    );
    let mut prev_abs = x.abs();
    for i in 0..3 {
        settles_single(&mut x, &mut v, to, w, dt);
        assert!(
            x.abs() > prev_abs * 3.0,
            "step {i}: |x| = {} swings wider (the dominant eigenvalue reads ~27.5)",
            x.abs()
        );
        prev_abs = x.abs();
    }
    // the SAME state through the substepped form stays bounded and decays:
    // parts = ceil(4.5/0.3) = 15, per-part phase = 0.3, the dominant
    // eigenvalue ~0.825 (monotone sign-preserving decay).
    let (mut xs, mut vs) = (1.0f32, 0.0f32);
    let parts = settles_substepped(&mut xs, &mut vs, to, w, dt);
    assert_eq!(
        parts, 15,
        "the phase budget splits the 4.5 frame into 15 parts"
    );
    assert!(
        xs > 0.0 && xs < 1.0,
        "the substepped form decayed monotonically ({xs})"
    );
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
    assert!(
        phi > 0.3,
        "the cap lets phi {phi} exceed the 0.3 decay budget"
    );
    assert!(
        phi < 0.828,
        "the cap still holds the stability band (phi {phi} < 0.828)"
    );
    assert!(
        x > 0.0 && x < 1.0,
        "the capped run still decays monotonically ({x})"
    );
    // inside the stability edge: w*dt = 50 -> phi = 0.781 < 0.828 —
    // stable but the smaller eigenvalue is negative: OSCILLATORY decay —
    // tested PER SUBSTEP (the per-frame amplitude collapses so fast that
    // a frame-level assert would test nothing): single body substeps at
    // phi = 0.781, asserting sign flips and a shrinking amplitude once
    // the first transient has passed.
    let (w_s, tau, to_s) = (9.0f32, 0.781f32 / 9.0f32, 0.0f32);
    let (mut xs, mut vs) = (1.0f32, 0.0f32);
    let mut flips = 0usize;
    let mut prev_x = xs;
    let mut max_abs_after_transient = 0.0f32;
    for step in 0..24usize {
        vs = vs + ((to_s - xs) * (w_s * w_s) - vs * (2.0 * w_s)) * tau;
        xs = xs + vs * tau;
        if xs.signum() != prev_x.signum() && prev_x != 0.0 {
            flips += 1;
        }
        prev_x = xs;
        if step >= 6 {
            max_abs_after_transient = max_abs_after_transient.max(xs.abs());
        }
    }
    assert!(
        flips >= 2,
        "the oscillatory regime flips sign per substep ({flips} flips in 24 substeps at phi 0.781)"
    );
    assert!(
        max_abs_after_transient < 1.0,
        "the amplitude SHRINKS once the transient has passed (max |x| after substep 6 = {max_abs_after_transient})"
    );
    // past the edge: w*dt = 55 -> phi = 0.859 > 0.828 — even the capped
    // form no longer converges (the calibration's honest limit, disclosed)
    let dt_over = 55.0 / 9.0;
    let (mut xo, mut vo) = (1.0f32, 0.0f32);
    let parts_o = settles_substepped(&mut xo, &mut vo, to, w, dt_over);
    assert_eq!(
        parts_o, 64,
        "the cap is already maxed — the budget cannot help past the band"
    );
    assert!(
        xo.abs() > 1.0 || !xo.is_finite(),
        "past w*dt ~ 53 even the capped form diverges ({xo})"
    );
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

/// the warm-start reset — `prepare_substep_warm_start`'s gated-class body
/// (avbd.rs:1325-1374): every gated class's prev_residual reads INFINITY
/// after a reset, so the FIRST measurement after a reset never escalates
/// (`res > shrink * inf` is false) — it only records the baseline. The
/// struct's zero default would escalate once per reset; the reset is the
/// source's own guard against that.
fn warm_start_reset(c: &mut ConstraintState) {
    c.prev_residual = f32::INFINITY;
}

/// the distance-class gate — `update_duals_and_penalties`' body verbatim shape
/// (the dual step unconditional + the unilateral dual clamp; the gate; prev
/// recorded after). `clamped` mirrors the shipped-vs-source distinction the
/// r1 review measured: the SOURCE carries the unilateral dual clamp; a form
/// without it accumulates negative dual on slack passes.
fn gate_step(c: &mut ConstraintState, err: f32, unilateral_max: bool, cfg: &GateConfig) -> f32 {
    gate_step_ex(c, err, unilateral_max, cfg, true)
}

fn gate_step_ex(
    c: &mut ConstraintState,
    err: f32,
    unilateral_max: bool,
    cfg: &GateConfig,
    clamped: bool,
) -> f32 {
    let res = if unilateral_max {
        err.max(0.0)
    } else {
        err.abs()
    };
    c.lambda += c.penalty * err;
    if unilateral_max && clamped {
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
    let mut c = ConstraintState {
        penalty: 100.0,
        lambda: 0.0,
        prev_residual: 0.0,
    };
    // the warm-start reset arms prev to INFINITY — the FIRST measurement
    // NEVER escalates (res > shrink*inf is false): it only records the
    // baseline. (A zero-init prev would escalate once — the measured
    // difference the r1 review priced: 1 escalation vs 0.)
    warm_start_reset(&mut c);
    assert_eq!(c.prev_residual, f32::INFINITY);
    let r1 = gate_step(&mut c, 0.4, false, &cfg);
    assert_eq!(r1, 0.4);
    assert_eq!(
        c.penalty, 100.0,
        "the first measurement after a reset records the baseline, never escalates"
    );
    // iteration 2: the residual halved: 0.2 <= 0.5*0.4 = 0.2 — strict >
    // fails -> NO escalation
    gate_step(&mut c, 0.2, false, &cfg);
    assert_eq!(
        c.penalty, 100.0,
        "a shrinking residual keeps its penalty (strict)"
    );
    // iteration 3: halved again
    gate_step(&mut c, 0.1, false, &cfg);
    assert_eq!(c.penalty, 100.0, "still winning: no growth");
    // the counterfactual the mechanism guards against: WITHOUT the reset
    // (zero-init prev) the same halving sequence escalates ONCE
    let mut c0 = ConstraintState {
        penalty: 100.0,
        lambda: 0.0,
        prev_residual: 0.0,
    };
    gate_step(&mut c0, 0.4, false, &cfg);
    assert_eq!(
        c0.penalty, 200.0,
        "zero-init prev escalates once — the reset exists to prevent this"
    );
}

#[test]
fn f631_n1_stuck_constraint_escalates_to_the_ceiling() {
    // a flat residual above the floor: every iteration fails the shrink
    // test (res > shrink*prev holds when prev == res) and escalates by
    // beta until the ceiling clamps it.
    let cfg = GateConfig::source_default();
    let mut c = ConstraintState {
        penalty: 100.0,
        lambda: 0.0,
        prev_residual: f32::INFINITY,
    };
    // the warm-start reset arms the baseline: the first measurement is
    // record-only, then every flat iteration fails the shrink test
    // (res > shrink*prev holds when prev == res) and escalates by beta
    // until the ceiling clamps it.
    let mut escalations = 0usize;
    for i in 0..40 {
        let before = c.penalty;
        let res = gate_step(&mut c, 0.01, false, &cfg);
        assert_eq!(res, 0.01, "the residual is stuck flat");
        if c.penalty > before {
            escalations += 1;
        }
        if i == 0 {
            assert_eq!(
                escalations, 0,
                "the reset arm: the first measurement is baseline-only"
            );
        }
    }
    assert!(
        escalations >= 24,
        "the stuck constraint escalated from iteration 2 on ({escalations} times: 100 * 2^24 = 1.68e9 reaches the 1e9 ceiling on the 24th)"
    );
    assert_eq!(
        c.penalty, 1.0e9,
        "the stuck constraint's penalty rode beta to the ceiling"
    );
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
    let mut c = ConstraintState {
        penalty: 500.0,
        lambda: 0.0,
        prev_residual: 8.0e-6,
    };
    let res = gate_step(&mut c, 8.0e-6, false, &cfg);
    assert_eq!(res, 8.0e-6);
    assert_eq!(
        c.penalty, 500.0,
        "the floor predicate refuses the escalation even though the shrink test would pass"
    );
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
    let mut c = ConstraintState {
        penalty: 100.0,
        lambda: 0.0,
        prev_residual: 0.25,
    };
    let boundary = cfg.shrink() * 0.25;
    assert_eq!(boundary, 0.125, "0.5 * 0.25 is exact");
    let res = gate_step(&mut c, boundary, false, &cfg);
    assert_eq!(res, 0.125);
    assert_eq!(
        c.penalty, 100.0,
        "res == shrink*prev: the strict > refuses the escalation"
    );
    // one ulp above the boundary escalates
    let mut c2 = ConstraintState {
        penalty: 100.0,
        lambda: 0.0,
        prev_residual: 0.25,
    };
    let next_up = f32::from_bits(0.125f32.to_bits() + 1);
    gate_step(&mut c2, next_up, false, &cfg);
    assert_eq!(c2.penalty, 200.0, "res just above the boundary escalates");
}

#[test]
fn f631_n1_beta_clamp_and_intake_clamp() {
    // beta = penalty_growth.max(1.0): a sub-1 growth clamps to 1 — the
    // gate never softens a penalty (penalty * 1.0 = no change).
    let cfg_beta = GateConfig {
        penalty_growth: 0.5,
        max_penalty: 1.0e9,
        residual_shrink_ratio: 0.5,
    };
    assert_eq!(cfg_beta.beta(), 1.0);
    let mut c = ConstraintState {
        penalty: 100.0,
        lambda: 0.0,
        prev_residual: 0.01,
    };
    gate_step(&mut c, 0.01, false, &cfg_beta);
    assert_eq!(
        c.penalty, 100.0,
        "beta clamped to 1: the stuck constraint holds its penalty"
    );
    // the shrink intake clamp: below 0.05 -> 0.05 (hair-trigger), above
    // 0.99 -> 0.99 (nearly deaf) — the config surface is bounded both ways.
    let cfg_lo = GateConfig {
        penalty_growth: 2.0,
        max_penalty: 1.0e9,
        residual_shrink_ratio: 0.0,
    };
    assert_eq!(cfg_lo.shrink(), 0.05);
    let cfg_hi = GateConfig {
        penalty_growth: 2.0,
        max_penalty: 1.0e9,
        residual_shrink_ratio: 1.5,
    };
    assert_eq!(cfg_hi.shrink(), 0.99);
}

#[test]
fn f631_n1_unilateral_residual_and_dual_clamp() {
    // the one-sided constraint: the residual reads only the violating
    // direction (err.max(0.0)) and the dual never goes negative.
    let cfg = GateConfig::source_default();
    // slack: err = -0.3 (the wrong direction) -> res = 0 -> the floor
    // predicate fails -> no escalation; the dual clamp holds at 0.
    let mut c = ConstraintState {
        penalty: 100.0,
        lambda: 0.0,
        prev_residual: 0.0,
    };
    let res = gate_step(&mut c, -0.3, true, &cfg);
    assert_eq!(res, 0.0, "the slack direction is zero-residual");
    assert_eq!(
        c.lambda, 0.0,
        "the dual clamp: lambda = max(0, 100 * -0.3) = 0"
    );
    assert_eq!(c.penalty, 100.0, "a slack rope never escalates");
    // the reviewer's measured case (the r1 B1 fix): 4 slack passes at a
    // HIGH penalty, then a violation — the clamp is load-bearing. The
    // shipped-form (no clamp) accumulates negative dual; the source-form
    // stays at 0 and the next violation pulls the RIGHT way.
    let mut src = ConstraintState {
        penalty: 5000.0,
        lambda: 0.0,
        prev_residual: 0.0,
    };
    for _ in 0..4 {
        gate_step_ex(&mut src, -0.3, true, &cfg, true);
    }
    assert_eq!(
        src.lambda, 0.0,
        "the source form: 4 slack passes leave the dual at 0"
    );
    gate_step_ex(&mut src, 0.01, true, &cfg, true);
    assert!(
        src.lambda > 0.0,
        "the next violation pulls positive (+{})",
        src.lambda
    );
    let mut shipped = ConstraintState {
        penalty: 5000.0,
        lambda: 0.0,
        prev_residual: 0.0,
    };
    for _ in 0..4 {
        gate_step_ex(&mut shipped, -0.3, true, &cfg, false);
    }
    assert!(
        (shipped.lambda - (-6000.0)).abs() < 1.0,
        "the clamp-less form: 4 slack passes at penalty 5000 accumulate lambda = -6000 ({})",
        shipped.lambda
    );
    gate_step_ex(&mut shipped, 0.01, true, &cfg, false);
    assert!(
        shipped.lambda < 0.0,
        "the clamp-less form's next violation reads a NEGATIVE dual ({}) — the constraint pulls the wrong way",
        shipped.lambda
    );
    // the violating direction: err = +0.25 (f32-exact against the 100.0
    // penalty — 100 * 0.25 = 25.0 exact) -> res = 0.25 -> escalates on a
    // zero-init prev (the struct default; the reset would refuse it).
    let mut c2 = ConstraintState {
        penalty: 100.0,
        lambda: 0.0,
        prev_residual: 0.0,
    };
    let res2 = gate_step(&mut c2, 0.25, true, &cfg);
    assert_eq!(res2, 0.25);
    assert_eq!(
        c2.lambda, 25.0,
        "the dual step accumulates the pull (exact)"
    );
    assert_eq!(c2.penalty, 200.0, "the violating direction escalates");
}

#[test]
fn f631_n1_per_class_census_not_uniformity() {
    // the HONEST census (the r1 B3 fix): the shrink-gated classes run the
    // same gate over their own state — distance/pin/attachment/joint-pos
    // at floor 1e-5, the joint CONE at floor 1e-4 with the inside-cone
    // dual reset, and the tet muscles + contacts carry NO shrink test at
    // all (floor-only: always escalate past the floor). The model: two
    // shrink-gated classes with independent state both escalate/hold by
    // their OWN residuals — one stuck, one converging — in the same pass,
    // without cross-talk; the floor-only classes modeled beside them.
    let cfg = GateConfig::source_default();
    let mut stuck = ConstraintState {
        penalty: 10.0,
        lambda: 0.0,
        prev_residual: f32::INFINITY,
    };
    let mut winning = ConstraintState {
        penalty: 10.0,
        lambda: 0.0,
        prev_residual: f32::INFINITY,
    };
    // both classes start from a warm-start reset (INFINITY): the first
    // measurement is baseline-only for both.
    gate_step(&mut stuck, 0.02, false, &cfg);
    gate_step(&mut winning, 0.0001, false, &cfg);
    assert_eq!(
        stuck.penalty, 10.0,
        "the reset arm: no escalation on the first measurement"
    );
    assert_eq!(
        winning.penalty, 10.0,
        "the reset arm: no escalation on the first measurement"
    );
    // second measurement: the stuck class is flat (0.02 > 0.5*0.02) ->
    // escalates; the winning class halved (0.00005 <= 0.5*0.0001) -> holds
    gate_step(&mut stuck, 0.02, false, &cfg);
    gate_step(&mut winning, 0.00005, false, &cfg);
    assert_eq!(stuck.penalty, 20.0, "the stuck class escalates");
    assert_eq!(winning.penalty, 10.0, "the winning class holds");
    gate_step(&mut stuck, 0.02, false, &cfg);
    assert_eq!(stuck.penalty, 40.0, "the stuck class keeps escalating");
    // the FLOOR-ONLY classes (tet muscles x1.25 above 1e-3 / contacts x1.5
    // above 1e-4): the floor-only model — a residual above the floor
    // escalates EVERY iteration even while shrinking (no shrink test)
    let mut muscle = ConstraintState {
        penalty: 10.0,
        lambda: 0.0,
        prev_residual: f32::INFINITY,
    };
    // tet-muscle body: escalate iff |c_vol| > 1e-3, factor 1.25
    // (0.004 chosen so the HALVED residual 0.002 stays above the floor —
    // the shrink-while-escalating premise needs room above it)
    let vol_res = 0.004f32;
    muscle.lambda += muscle.penalty * vol_res;
    if vol_res > 1.0e-3 {
        muscle.penalty = (muscle.penalty * 1.25).min(cfg.k_max());
    }
    assert_eq!(
        muscle.penalty, 12.5,
        "the floor-only class escalates past its floor (1e-3)"
    );
    let vol_res2 = vol_res / 2.0; // 0.002 — still above the 1e-3 floor
    muscle.lambda += muscle.penalty * vol_res2;
    if vol_res2 > 1.0e-3 {
        muscle.penalty = (muscle.penalty * 1.25).min(cfg.k_max());
    }
    assert_eq!(
        muscle.penalty, 15.625,
        "the floor-only class escalates even while SHRINKING (no shrink test — the census boundary)"
    );
}
