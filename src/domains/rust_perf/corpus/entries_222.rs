//! Entries slice — Batch 631 (2026-12-29): the xirtus wave-2 POOL tranche 3 —
//! the staged pair (`rust_perf` half) (Plan 635 T6 pool clause / Research 639
//! wave-2 addendum the controlling record; the ledger `.issues/314` Wave-2
//! pool and faces section). Lease: plan 635, zed-d6e9c056@4090 epoch
//! 1798500842.
//! Sources: Foreplay @ `2df00741a6de` (the per-crate split — `foreplay-fauna`
//! and `foreplay-physics` are both **MPL-2.0**, verified in their Cargo.tomls
//! at the pin; T0 extraction: the repo carries `docs/trajectories/` paths
//! with `:` in the filenames — invalid on Windows, so every tree operation
//! (checkout, archive, sparse-checkout) refuses; the anchors were extracted
//! per-file via `git show <pin>:<path>`, which bypasses the tree scan; the
//! clone itself rode `--no-checkout` for the same reason). TWO rules — the
//! staged pair from the Batch 630 landing's T0 receipts (never a silent
//! skip): the gait spring's rate-derived substeps (the analyst label
//! "genny N5" — the file is Foreplay's `foreplay-fauna`, the genny standalone
//! clone lacks it) and the AVBD adaptive-penalty dual ascent (the analyst
//! label "foreplay-misc N1" — the file is Foreplay's `foreplay-physics`;
//! both crate attributions corrected at this batch's T0). All rules here
//! `NotBenchable`-by-domain (stability/convergence decisions the validator
//! prices neither; the Batch-136 annotation class) — the fixture arms model
//! each law's DECISION, derived from the CALLED HELPER'S BODY (the r1
//! lesson). Dedup greps at landing HEAD (`rust_perf` 803 + `kernel_opt`
//! 1303, hits READ): substep/rate-derived = zero owners (the hits are
//! `entries_177`'s `ingest_prefill_substep` API name, `entries_180`'s
//! per-step defer prose, `gpu_09`'s kernel sub-step pipeline — different
//! axes entirely; `entries_220`'s hit is the staged pointer itself);
//! adaptive-penalty/AVBD/dual-ascent/augmented-Lagrangian = ZERO hits
//! corpus-wide (re-verified at this landing's HEAD). Fixture preflight:
//! `corpus/fixtures/b631_perf_fixtures.rs`, debug AND -O, zero warnings.
//!
//! The two rules:
//! - [`phase_budgeted_spring_substeps`] — the explicit spring integrator's
//!   substep count derives from the phase `w·dt` (each substep carries
//!   `w·substep_dt ≤ ~0.3`, the source's calibration), so a stiff spring at
//!   a coarse frame dt stays stable and monotone-convergent where a single
//!   semi-implicit Euler step amplifies ("it would swing wider each time").
//! - [`residual_shrink_gated_penalty_escalation`] — an adaptive-penalty dual
//!   ascent escalates a constraint's penalty ONLY when the residual failed
//!   to shrink past the shrink ratio AND sits above the convergence floor;
//!   converging or converged constraints keep their penalty (the solver
//!   stays soft where it is winning), stuck ones escalate by β toward the
//!   ceiling.

use crate::domains::rust_perf::PerfRule;

/// N5 — the gait spring's rate-derived substeps (`foreplay-fauna` `gait.rs`).
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
fn phase_budgeted_spring_substeps() -> PerfRule {
    PerfRule {
        rule_id: "phase-budgeted-spring-substeps".to_string(),
        name: "an explicit spring integrator stepped once per frame at a coarse dt amplifies when the phase w·dt crosses the stability bound (the amplitude grows every step — the source's own law: 'in one piece it would swing wider each time') — derive the substep count from the phase (parts = (w * dt / 0.3).ceil().clamp(1.0, 64.0)), split dt across the parts, and run the same semi-implicit Euler per substep so every substep's phase stays inside the decay band and the spring converges monotonically toward its target".to_string(),
        category: "complexity".to_string(),
        buggy_code: r#"// NAIVE (the single-step form the substep loop replaces — the explicit
// spring integrated once per frame regardless of the phase w*dt):
// a spring that never swings past `to` — except it does, whenever
// w*dt crosses the stability bound: the semi-implicit Euler amplification
// |1 - (w*dt)^2| leaves the decay band and the amplitude grows every step.
fn settles_single<T>(x: &mut T, v: &mut T, to: T, w: f32, dt: f32)
where
    T: Copy + std::ops::Add<Output = T> + std::ops::Sub<Output = T> + std::ops::Mul<f32, Output = T>,
{
    // ONE step at the frame dt — at w = 9, dt = 0.5 the phase is 4.5:
    // |1 - 20.25| = 19.25x per step. The neck springs, the leap dip and
    // the landing settle all swing wider each frame until they explode.
    *v = *v + ((to - *x) * (w * w) - *v * (2.0 * w)) * dt;
    *x = *x + *v * dt;
}

// The fixed-step-count cousin is no better: a constant 4 substeps caps the
// phase at w*dt/4 only for ONE frame rate — a slower frame (dt doubles)
// quadruples the phase and the bound is gone again.
fn settles_fixed4<T>(x: &mut T, v: &mut T, to: T, w: f32, dt: f32)
where
    T: Copy + std::ops::Add<Output = T> + std::ops::Sub<Output = T> + std::ops::Mul<f32, Output = T>,
{
    let dt = dt / 4.0;
    for _ in 0..4 {
        *v = *v + ((to - *x) * (w * w) - *v * (2.0 * w)) * dt;
        *x = *x + *v * dt;
    }
}
"#
        .to_string(),
        fixed_code: r#"// FIXED: the phase-budgeted substep loop (gait.rs:309-320 verbatim shape —
// the doc-comment IS the law: "A spring that never swings past `to`. A long
// step is taken in short ones: in one piece it would swing wider each time,
// in a small animal already at 60 steps a second."):
fn settles<T>(x: &mut T, v: &mut T, to: T, w: f32, dt: f32)
where
    T: Copy + std::ops::Add<Output = T> + std::ops::Sub<Output = T> + std::ops::Mul<f32, Output = T>,
{
    // the substep count derives from the PHASE w*dt: each part carries
    // w*substep_dt ~= 0.3 (the source's per-substep phase calibration —
    // (1 - 0.3^2) = 0.91, inside the decay band), so ANY frame dt lands
    // in the stable regime; ceil keeps the band (floor would leave one
    // part over it), the 64 cap bounds the worst-case cost, the 1.0
    // floor keeps the loop live.
    let parts = (w * dt / 0.3).ceil().clamp(1.0, 64.0);
    let dt = dt / parts;
    for _ in 0..parts as usize {
        *v = *v + ((to - *x) * (w * w) - *v * (2.0 * w)) * dt;
        *x = *x + *v * dt;
    }
}
// THE CALL-SITE SHAPE (the source's): the free fn is called from three
// springs (the neck loop settles(x, v, to, quick, dt) at :1277, the leap
// dip settles(&mut dip.0, &mut dip.1, 0.0, w, dt) at :1379 and :1453 —
// w = 9.0 * quick both), beside the same-named METHOD settles(&mut self,
// dt) at :1372 that orchestrates the leap-dip decay and calls the free fn
// itself. `quick = (0.85 / h).max(1.0).sqrt()` scales the spring rate by
// the creature's hip height — the phase budget is what makes the scaled
// rate safe at every scale and every frame dt.
// THE BOUNDARY (same-file contrast, gait.rs:302-305): the exponential
// approach `to + (x - to) * (-rate * dt).exp()` needs NO substeps — it is
// a closed form, unconditionally stable for any dt. The substep law binds
// the EXPLICIT velocity-coupled oscillator (the v-coupled spring), never
// the closed-form approach; a codebase that can swap the spring for the
// exponential form should do that instead and drop the loop.
"#
        .to_string(),
        context_notes: Some("Grade B− — NotBenchable-by-domain (the validator prices neither a stability/accuracy axis nor a bounded-cost loop restructure; the decision content is the PHASE-DERIVED SUBSTEP COUNT). ⛔ THE LAW (crates/foreplay-fauna/src/gait.rs:309-320 `settles`, byte-verified at the Foreplay pin 2df00741a6de via per-file `git show` extraction — the repo's docs/trajectories paths carry `:` and refuse every Windows tree operation; foreplay-fauna MPL-2.0 verified in its Cargo.toml at the pin). THE MECHANISM: a semi-implicit Euler spring (`*v += ((to - *x) * (w*w) - *v * (2.0*w)) * dt; *x += *v * dt`) is stable only while the phase w·dt keeps the amplification |1 − (w·dt)²| inside (0,1); the naive single-step form swings wider each frame once the frame dt or the spring rate crosses the bound — the source's own doc-comment names the failure ('in one piece it would swing wider each time, in a small animal already at 60 steps a second' — the small-fast animal is exactly the w·dt ≫ 1 regime). THE FIX IS THE COUNT, NOT THE STEP: `let parts = (w * dt / 0.3).ceil().clamp(1.0, 64.0); let dt = dt / parts;` — each substep carries phase ≈ 0.3 (the source's calibration; (1 − 0.09) = 0.91 decay per substep — monotone convergence, the 'never swings past to' guarantee), ceil keeps EVERY part inside the band (a floor form would leave the last part over it), the 64.0 cap bounds the worst-case loop cost (a pathological frame dt pays 64 substeps, never unbounded), the 1.0 floor keeps the loop live at tiny dt. THE CALL SITES (the instance census, T0-corrected: the research row's '3 instances' meant call sites): THREE free-fn call sites — the neck spring loop :1277 (`settles(x, v, to, quick, dt)`), the leap-dip settle :1379 and the air-phase settle :1453 (`settles(&mut self.dip.0, &mut self.dip.1, 0.0, w, dt)` with `w = 9.0 * quick`), beside the same-named METHOD :1372 (`fn settles(&mut self, dt)`) that orchestrates the leap-dip decay and calls the free fn — one mechanism, four surfaces. THE RATE SCALER: `quick = (0.85 / h).max(1.0).sqrt()` scales the spring rate by hip height — the phase budget is what makes a SCALED rate safe at every creature scale and every frame dt; a hand-picked constant substep count decouples from the rate and breaks at the next scale or frame rate. THE DECAY/STABILITY MATH (the fixture pins it, derived from the body): the source's damping term is `2.0 * w` — critical damping for the spring constant `w*w` in the CONTINUUM — but the DISCRETE semi-implicit map carries DISTINCT eigenvalues λ± = (2−2φ−φ² ± sqrt((2−2φ−φ²)² − 4(1−2φ)))/2 over the phase φ = w·substep_dt: at φ = 0.3 both are positive (λ_max ≈ 0.825) — monotone sign-preserving decay, no overshoot (the doc's 'never swings past `to`' is exact inside the budget); the DISCRETE stability band is φ < 2(sqrt(2)−1) ≈ 0.828 (where the smaller eigenvalue crosses −1 — sign-flip decay below it, divergence above); the single frame step at φ_frame = 4.5 reads |λ| ≈ 27.5 — alternating sign with growing magnitude, the literal 'swings wider each time'. THE 0.3 BUDGET IS THE DECAY BUDGET, WELL INSIDE THE STABILITY BAND; at the 64-cap the phase can exceed 0.3 while staying stable (the honest trade: bounded cost over fast decay — oscillatory decay past φ ≈ 0.5 as λ_min goes negative), and the capped form itself stops converging past w·dt ≈ 64·0.828 ≈ 53 (the calibration's honest bound, disclosed — never claim the cap guarantees stability). WHY 'COMPLEXITY' NOT 'numerics': the shipped fix is a loop restructure (count + split + loop) around an UNCHANGED integrator body — the arithmetic is the naive form's own; the decision is how many times it runs. THE BOUNDARY (same-file contrast :302-305, carried in-rule): the exponential approach `to + (x - to) * (-rate * dt).exp()` is closed-form and unconditionally stable — where the behaviour fits the exponential form, swap and drop the loop; the substep law binds the explicit velocity-coupled oscillator only. ANTI-REGIMES: fixed-timestep engines whose compile-time substep already bounds the phase (the budget is a constant — nothing to derive); implicit or closed-form integrators (stable by construction — the loop is pure overhead); springs whose per-substep cost dwarfs the stability win (the 64 cap exists because the source deemed 64 spring steps cheap — a heavy per-step body re-prices it). THE CONSTANTS ARE THE SOURCE'S CALIBRATION: 0.3 (the per-substep phase budget) and 64 (the cap) are marked as calibration, not derived — re-derive both if the integrator family changes. DEDUP (greps at landing HEAD, hits READ): substep/sub-step/rate-derived = zero owners — the hits are entries_177's `ingest_prefill_substep` API name (a serving ingest call, different sense), entries_180's per-step defer prose (serving state), gpu_09's kernel sub-step pipeline (register-ring latency hiding — a different axis), and entries_220's own staged-pointer mention; swing-wider/phase-budget = zero hits. NotBenchable-by-domain bench_spec None (the fixture arms model the DECISION: the count formula, the band guarantee, the cap, the divergence-vs-convergence contrast — prices, not wall-clock). FIXTURES ORIGINAL, DERIVED FROM THE CALLED HELPER'S BODY: the f631_n5 arms re-derive the semi-implicit Euler step from the body, the count formula, the per-part phase bound, the clamp edges, and the single-step divergence the doc-comment names. CITE: xirtus/Foreplay @ 2df00741a6de -- crates/foreplay-fauna/src/gait.rs:309-320 (the substep loop) + :1277/:1372/:1379/:1453 (the surfaces) + :302-305 (the exponential contrast), MPL-2.0. Batch 631 / Plan 635 T6 pool clause / Research 639 wave-2 (the staged N5, analyst label 'genny N5' — the file is Foreplay's foreplay-fauna).".to_string()),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}

/// N1 — the AVBD adaptive-penalty dual ascent (`foreplay-physics` `avbd.rs`).
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
fn residual_shrink_gated_penalty_escalation() -> PerfRule {
    PerfRule {
        rule_id: "residual-shrink-gated-penalty-escalation".to_string(),
        name: "an adaptive-penalty constraint solver (AVBD/augmented-Lagrangian family) that escalates every constraint's penalty unconditionally per iteration (penalty *= beta, no convergence test) over-stiffens the winning constraints until the whole solve goes rigid — gate the escalation per constraint on the RESIDUAL failing to shrink (res > shrink_ratio * prev_residual, strict) AND sitting above the convergence floor (res > 1e-5), then record prev_residual so the next iteration compares against the just-measured residual; clamp the growth factor at >= 1 and the penalty at the ceiling k_max".to_string(),
        category: "complexity".to_string(),
        buggy_code: r#"// NAIVE (the unconditional escalation — every hard constraint's penalty
// grows by beta every iteration regardless of whether it is converging):
fn update_duals_and_penalties_unconditional(&mut self) {
    for c in &mut self.distance_constraints {
        if !c.stiffness.is_hard() {
            continue;
        }
        let len = (self.nodes[c.a].position - self.nodes[c.b].position).length();
        let err = len - c.rest_length;
        let res = err.abs();
        // the dual step is fine — the ESCALATION is the defect:
        c.lambda += c.penalty * err;
        c.penalty *= self.config.penalty_growth; // every iteration, no test
        // no prev_residual tracking — nothing to compare against
    }
    // ...same shape for pins, rigid attachments, joints...
}
// The cost is not cycles — it is the SOLUTION: converging constraints
// stiffen toward k_max anyway (1.0e9), the soft-constraint regime the
// solver exists for collapses into rigid clamps, and the residual floor
// never gets a chance to matter because nothing reads it.
"#
        .to_string(),
        fixed_code: r#"// FIXED: the shrink-gated escalation (avbd.rs:2129-2216 `update_duals_and_penalties`
// verbatim shape — ONE gate shared by every constraint class):
fn update_duals_and_penalties(&mut self, contacts: &mut [AvbdContactConstraint]) -> (f32, f32) {
    let mut max_res = 0.0_f32;
    let mut max_pen = 0.0_f32;
    let beta = self.config.penalty_growth.max(1.0); // never shrink the penalty here
    let k_max = self.config.max_penalty;            // the ceiling (1.0e9 default)
    let shrink = self.config.residual_shrink_ratio.clamp(0.05, 0.99); // 0.5 default

    // 1. Distance constraints
    for c in &mut self.distance_constraints {
        if !c.stiffness.is_hard() {
            continue;
        }
        let len = (self.nodes[c.a].position - self.nodes[c.b].position).length();
        let err = len - c.rest_length;
        let res = if c.unilateral_max {
            err.max(0.0) // one-sided: only the violating direction is residual
        } else {
            err.abs()
        };
        max_res = max_res.max(res);
        c.lambda += c.penalty * err; // the dual step, EVERY iteration
        if res > 1.0e-5 && res > shrink * c.prev_residual {
            c.penalty = (c.penalty * beta).min(k_max); // escalate ONLY when stuck
        }
        c.prev_residual = res; // the next iteration compares against THIS
        max_pen = max_pen.max(c.penalty);
    }

    // 2..N — pins, rigid attachments, rigid joints (pos + cone planes):
    // the SAME three-line gate per constraint class — measure, dual-step,
    // escalate iff (res > floor && res > shrink * prev), record prev.
    // ...
    (max_res, max_pen)
}
"#
        .to_string(),
        context_notes: Some("Grade B− — NotBenchable-by-domain (the validator prices neither a convergence-quality axis nor a solver-stiffness outcome; the decision content is the SHRINK-GATED ESCALATION PREDICATE). ⛔ THE LAW (crates/foreplay-physics/src/avbd.rs:2129-2216 `update_duals_and_penalties`, byte-verified at the Foreplay pin 2df00741a6de via per-file `git show` extraction — foreplay-physics MPL-2.0 verified in its Cargo.toml at the pin; the analyst label 'foreplay-misc N1' corrected — the file is foreplay-physics). THE MECHANISM: the AVBD (adaptive penalty / augmented-Lagrangian) solver couples every hard constraint's dual update (`lambda += penalty * err` — every iteration, unconditional) with a PENALTY STATE MACHINE whose escalation is GATED: `if res > 1.0e-5 && res > shrink * c.prev_residual { c.penalty = (c.penalty * beta).min(k_max); } c.prev_residual = res;`. THREE PREDICATES IN ONE GATE: (1) the convergence floor — a residual at or below 1e-5 is SOLVED; escalating its penalty would stiffen a winning constraint for nothing (the floor makes the gate a two-sided no-op on converged state: no escalation, and prev_residual keeps tracking); (2) the shrink test, STRICT — a residual that failed to shrink past shrink_ratio × its previous value is STUCK and earns growth; a merely-flat-but-shrinking residual (res ≤ shrink·prev) keeps its penalty one more iteration (the 0.5 default: grow only when the residual did not at least HALVE); (3) the clamps — `penalty_growth.max(1.0)` (the gate never softens a penalty here; softening is the solver's separate schedule) and `.min(k_max)` (1.0e9 — the ceiling every escalation respects) + the shrink ratio's own intake clamp `.clamp(0.05, 0.99)` — a misconfigured ratio OUTSIDE the clamp re-enters the bounded range: below 0.05 the gate becomes hair-trigger (escalate on any residual above the floor that fails to shrink 95%+), above 0.99 nearly deaf (grow only on a ~flat residual), so the intake clamp bounds the config surface at both ends and the gate stays meaningful. THE UNILATERAL ARM: one-sided constraints (unilateral_max) measure their residual as `err.max(0.0)` — only the violating direction counts (a slack rope is zero-residual, never escalates) — AND clamp their dual after the update (`c.lambda = c.lambda.max(0.0)`: a one-sided constraint's dual never goes negative — the slack direction cannot accumulate pulling force; the bilateral classes carry no clamp). THE SHAPE IS PER-CLASS UNIFORM: distance constraints, pin constraints, two-way rigid attachments and rigid joints (position AND cone planes — the joints carry `penalty_pos`/`penalty_cone` pairs with per-plane prev_residuals) all run the IDENTICAL three-line gate over their own state — one law, ~7 surfaces; a new constraint class copies the gate or it over/under-stiffens relative to the rest of the solve. THE DUAL STEP IS NOT THE DECISION: `lambda += penalty * err` runs unconditionally every iteration (the augmented-Lagrangian dual ascent) — the rule's decision content is ONLY the escalation gate + the prev_residual recording; a naive form that drops prev_residual tracking loses the comparison baseline and either always or never escalates. WHY 'COMPLEXITY' NOT 'numerics': the shipped fix is a gate predicate + one state field around an UNCHANGED dual step — the arithmetic is the naive form's own. REGIME: iterative constraint solvers with per-constraint adaptive penalties (physics rigs, position-based dynamics with stiffness adaptation, any augmented-Lagrangian outer loop). ANTI-REGIMES: solvers with a GLOBAL penalty schedule (one penalty for all constraints — the gate needs per-constraint residuals to mean anything); fixed-penalty PBD (no escalation state at all); solvers whose penalty softens on convergence (a two-sided schedule — this law's gate is one-sided by design; compose, never merge). THE CONSTANTS: 1e-5 (the convergence floor), 0.5 (the shrink default), 2.0 (the growth default), 1.0e9 (the ceiling) and the intake clamps (0.05..0.99 on the ratio, >=1.0 on beta) are the source's calibration + config surface, byte-verified at the pin — carry them as data, never re-derive. DEDUP (greps at landing HEAD, hits READ): adaptive-penalty/penalty-growth/AVBD/dual-ascent/augmented-Lagrangian/residual-shrink = ZERO hits corpus-wide (re-verified at this landing's HEAD — the Batch 630 T0's zero stands). NotBenchable-by-domain bench_spec None (the fixture arms model the DECISION: the three-predicate gate, the strict shrink boundary, the floor no-op, the clamps, the unilateral arm, the per-class uniformity — outcomes, not wall-clock). FIXTURES ORIGINAL, DERIVED FROM THE CALLED HELPER'S BODY: the f631_n1 arms re-derive the gate from the body (the dual step + the gate + the prev recording), never from the cited function's name. CITE: xirtus/Foreplay @ 2df00741a6de -- crates/foreplay-physics/src/avbd.rs:2129-2216 (`update_duals_and_penalties`: the distance class :2146-2164, the pin class :2166-2177, the rigid attachments :2179-2192, the joints :2194-2216), MPL-2.0. Batch 631 / Plan 635 T6 pool clause / Research 639 wave-2 (the staged N1, analyst label 'foreplay-misc N1' — the file is foreplay-physics).".to_string()),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}

/// Batch 631 — the staged pair (Plan 635 T6 pool clause / Research 639 wave-2).
pub fn entries() -> Vec<PerfRule> {
    vec![
        phase_budgeted_spring_substeps(),
        residual_shrink_gated_penalty_escalation(),
    ]
}
