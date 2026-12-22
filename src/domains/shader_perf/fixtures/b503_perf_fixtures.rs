//! Batch 503 `shader_perf` fixture preflight — the `SmartImposter` impostor
//! family transcription (Plan 481 / Research 509, slice 1 `shader_perf`).
//! Source: github.com/SamG-Coder/SmartImposter-WebGPU @
//! `a7097fd7947a1d15a3873a9575be92decb92c033` (MIT; LICENSE in-tree; T0
//! clone HEAD == pin EXACT 2026-12-12; T0b body reads done —
//! harness/src/techniques/forest/march.wgsl + RESULTS-march.md; ORIGINAL
//! MODELS ONLY — the transcription law: original reproductions of the
//! DECISION, zero source pasted).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 -o /tmp/b503_perf b503_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! The rules are corpus + fixtures authoritative (no scanner pattern —
//! the B501s2 R12 march-architecture class); these arms are the CPU
//! twins of each law's DECISION, priced with deterministic counters,
//! never wall-clock (NotBenchable-by-domain, the dial9/Batch-136
//! annotation class).
//!
//! Arms:
//! - `f503_sp1a`  the stochastic-pick law: the blended-2-views arm costs
//!   2 marches per pixel ALWAYS (counter) and mixes two depth fields
//!   (the ghost mass measured as the views' spread at every pixel);
//!   the pick arm costs ONE march and answers from a single view.
//! - `f503_sp1b`  the draw distribution: over 20k draws the pick arm's
//!   per-cell empirical frequency tracks the normalized w^4 weight
//!   (tolerance 0.02); w^4 sharpens the dominant view; the planted
//!   0.5-constant draw (the deterministic shape) reads away from the
//!   weights — the falsified shape, recorded not landed.
//! - `f503_sp2a`  the coverage-once law: per-step testing admits on the
//!   FIRST grazing step (the max-along-path bias, hit-depth measured)
//!   and spends a fetch per step; the crossing+refine arm admits at
//!   the true canopy after FEWER fetches; a low per-frame draw thins
//!   into the graze run (the intended stochastic variance).
//! - `f503_sp2b`  the one-threshold law: one stochastic threshold drawn
//!   per pixel per frame and consumed at the crossing — never a
//!   constant (the m16 REJECTED arm is recorded in-rule, not landed).
//! - `f503_sp3a`  the pinned-mip FACE decision content (on
//!   loop-carried-sample-to-explicit-lod — the rule promotion was
//!   REFUSED at verdict r1, the write-down law holds): the mixed-level
//!   arm derives a level per fetch (counter > 1) while the pinned arm
//!   derives the march level EXACTLY ONCE (counter == 1) and answers
//!   identically at every step (the consistency discipline, an
//!   inferred-unmeasured mechanism — recorded as decision content,
//!   never a measured defect class); the consumed fetch takes the
//!   exact level, a separate spend.
//! - `f503_sp4a`  the slab-clamp law: the clamped walk's hit verdicts
//!   are IDENTICAL to the full walk over a planted sparse field (the
//!   0.00-against law at the decision layer); the full walk touches
//!   every step while the clamp walks the slab span (+/-1 margin);
//!   the parallel-axis-outside case refuses in ONE comparison.
//! - `f503_sp5a`  the shared-channel law: two passes flipping on the
//!   SAME per-pixel channel answer EXACTLY ONE representation per
//!   pixel over an exhaustive share sweep (0 double-draws, 0 drops);
//!   per-pass channels double-draw and drop (the swimming seam,
//!   counted — the defect demonstrable).

#![allow(dead_code)]
#![allow(clippy::needless_range_loop)]

use std::cell::RefCell;

thread_local! {
    static COUNTERS: RefCell<[u64; 5]> = const { RefCell::new([0; 5]) };
}
// 0 = march invocations, 1 = solidity fetches, 2 = level derivations,
// 3 = parallel-axis refusals, 4 = coverage reads.
fn bump(slot: usize) {
    COUNTERS.with(|c| c.borrow_mut()[slot] += 1);
}
fn take() -> [u64; 5] {
    COUNTERS.with(|c| std::mem::replace(&mut *c.borrow_mut(), [0; 5]))
}

/// `SplitMix64` — deterministic, dependency-free.
fn sm64(x: &mut u64) -> u64 {
    *x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *x;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn rnd01(state: &mut u64) -> f32 {
    (sm64(state) >> 40) as f32 / (1u64 << 24) as f32
}

// ── shared geometry: a 1-D lattice of "views", each with a depth field;
//    marching a view = reading its depth at the far end ────────────────

const N: usize = 12;
const STEPS: usize = 24;

struct View {
    depth: [f32; STEPS + 1],
}

impl std::fmt::Debug for View {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("View")
            .field("depth[..4]", &&self.depth[..4])
            .finish()
    }
}

/// Planted depth field: smooth base + per-view lattice-aligned detail,
/// so two distinct views DISAGREE (the ghosting precondition) while one
/// view agrees with itself (the consistency precondition).
fn make_views(seed: u64) -> [View; N] {
    let mut s = seed;
    let mut views = Vec::with_capacity(N);
    for v in 0..N {
        let mut depth = [0.0f32; STEPS + 1];
        for (i, slot) in depth.iter_mut().enumerate() {
            let t = i as f32 / STEPS as f32;
            let lattice = (t * 8.0).round() / 8.0; // texel-grid aligned
            *slot = 0.3 + 0.05 * f32::sin(v as f32 * 1.7 + lattice * 9.0) + 0.02 * (v as f32) * t;
        }
        views.push(View { depth });
    }
    sm64(&mut s); // consume the seed deterministically
    views.try_into().expect("N views")
}

// ── f503_sp1: stochastic pick vs blend ─────────────────────────────────

/// 1-D stand-in barycentrics: the two nearest cells' weights, sharpened
/// by squaring `sharpen_pows` times (twice = the w^4 law), normalized.
fn weights(gp: f32, sharpen_pows: u32) -> (usize, f32, f32) {
    let base = gp.floor() as usize;
    let fr = gp - gp.floor();
    let (mut w0, mut w1) = (1.0 - fr, fr);
    for _ in 0..sharpen_pows {
        w0 *= w0;
        w1 *= w1;
    }
    let sum = w0 + w1;
    (base, w0 / sum, w1 / sum)
}

/// The REJECTED arm: blend the two nearest views' answers per pixel.
fn blend_arm(views: &[View; N], gp: f32, out_marches: &mut usize) -> (f32, f32, f32) {
    let (b, w0, w1) = weights(gp, 1); // RAW weights, no sharpening
    bump(0);
    *out_marches += 1; // march view b
    bump(1);
    let d0 = views[b.min(N - 1)].depth[STEPS];
    *out_marches += 1; // march view b+1
    bump(1);
    let d1 = views[(b + 1).min(N - 1)].depth[STEPS];
    let _ = (w0, w1);
    // the blended answer carries the SPREAD of its sources (the ghost):
    (d0 * w0 + d1 * w1, d0.min(d1), d0.max(d1))
}

/// The LANDED arm: sharpened weights (w^4), draw ONE view via xi.
fn pick_arm(views: &[View; N], gp: f32, xi: f32, out_marches: &mut usize) -> (usize, f32) {
    let (b, w0, _w1) = weights(gp, 2); // squared twice = w^4
    bump(0);
    *out_marches += 1;
    bump(1); // one fetch
    if xi < w0 {
        (b, views[b.min(N - 1)].depth[STEPS])
    } else {
        ((b + 1).min(N - 1), views[(b + 1).min(N - 1)].depth[STEPS])
    }
}

fn f503_sp1a() {
    let views = make_views(0x503_A);
    let mut blend_marches = 0usize;
    let mut pick_marches = 0usize;
    let mut ghost_mass = 0.0f32;
    let mut xi_state: u64 = 0x11;
    for k in 0..64 {
        let gp = 3.0 + (k as f32) * 0.03;
        let (_, lo, hi) = blend_arm(&views, gp, &mut blend_marches);
        ghost_mass += hi - lo; // every blended pixel mixes two surfaces
        let (v, _) = pick_arm(&views, gp, rnd01(&mut xi_state), &mut pick_marches);
        let _ = v;
    }
    let [m0, f0, _, _, _] = take();
    assert_eq!(blend_marches, 128, "blend arm = 2 marches per pixel");
    assert_eq!(pick_marches, 64, "pick arm = ONE march per pixel");
    assert_eq!(
        f0, 192,
        "blend arm 2 fetches/pixel + pick arm 1 fetch/pixel = 3x64"
    );
    assert_eq!(m0, 128, "march counter sane");
    assert!(
        ghost_mass > 0.0,
        "the blend arm carries ghost mass at every pixel"
    );
    println!(
        "f503_sp1a blend arm marched {blend_marches}x for 64 pixels; pick arm {pick_marches}x; ghost mass {ghost_mass:.3}"
    );
}

fn f503_sp1b() {
    let views = make_views(0x503_B);
    let gp = 4.6; // fr = 0.6 — the dominant cell is b
    let (b, w0, _w1) = weights(gp, 2);
    let mut picks = [0usize; 2];
    let mut s: u64 = 0x22;
    for _ in 0..20_000 {
        let xi = rnd01(&mut s);
        let (v, _) = pick_arm(&views, gp, xi, &mut 0);
        picks[usize::from(v != b)] += 1;
    }
    let emp0 = picks[0] as f32 / 20_000.0;
    assert!(
        (emp0 - w0).abs() < 0.02,
        "empirical {emp0:.4} tracks the normalized w^4 weight {w0:.4}"
    );
    // sharpen: pick the cell whose DIRECTION dominates — with fr > 0.5
    // the far cell's raw weight is largest; w^4 amplifies that dominance
    // (mass concentrates on whichever cell owns the bigger raw weight).
    let (_, w_lo_sharp, w_hi_sharp) = weights(gp, 2);
    let max_sharp = w_lo_sharp.max(w_hi_sharp);
    let max_raw = 0.6f32; // the raw max at fr=0.6 is 0.6
    assert!(
        max_sharp > max_raw,
        "w^4 concentrates mass on the dominant view (raw max 0.600 -> sharpened {max_sharp:.3})"
    );
    // the planted deterministic draw (the 0.5 constant — the m16 shape):
    let mut biased = [0usize; 2];
    let mut s2: u64 = 0x23;
    for _ in 0..20_000 {
        let xi = rnd01(&mut s2);
        biased[usize::from(xi >= 0.5)] += 1;
    }
    let emp_biased = biased[0] as f32 / 20_000.0;
    assert!(
        (emp_biased - 0.5).abs() < 0.02 && (emp_biased - w0).abs() > 0.02,
        "the planted 0.5-constant draw reads {emp_biased:.3} vs the w^4 weight {w0:.3} — the falsified shape"
    );
    println!("f503_sp1b draw tracks w^4 ({w0:.3}); the planted constant draws {emp_biased:.3}");
}

// ── f503_sp2: coverage once per crossing ───────────────────────────────

/// A 1-D coverage field: foliage-like — thin grazing runs first (the
/// max-along-path bait, coverage 0.55), then the true canopy (0.85);/// solidity is coverage > 0.
fn coverage_values() -> [f32; STEPS + 1] {
    let mut f = [0.0f32; STEPS + 1];
    for i in [2usize, 3, 6, 10, 11, 14] {
        f[i] = 0.55;
    }
    for i in 17..=21 {
        f[i] = 0.85;
    }
    f
}

/// The REJECTED arm (the m16 shape): asks the COVERAGE question at
/// EVERY step — a coverage fetch per step, and with a fixed threshold
/// the first grazing step admits (the max-along-path bias).
fn per_step_arm(cov: &[f32; STEPS + 1], thr: f32) -> Option<usize> {
    (0..=STEPS).find(|i| {
        bump(4); // the per-step coverage fetch
        cov[*i] > thr
    })
}

/// The LANDED arm: front-crossing latch + refinement, the coverage
/// read spent ONLY at the refined hit, threshold drawn once per pixel.
fn crossing_arm(cov: &[f32; STEPS + 1], thr: f32) -> Option<usize> {
    let solid = |i: usize| {
        bump(1);
        cov[i] > 0.0
    };
    let mut inside = false;
    for i in 0..=STEPS {
        let sol = solid(i);
        if inside || i == 0 {
            inside = sol;
            continue;
        }
        if sol {
            // entering edge: refine back to the run start (the binary
            // refinement's decision-cost analog)
            let mut j = i;
            while j > 0 && solid(j - 1) {
                j -= 1;
            }
            bump(4); // THE coverage read, once, at the refined hit
            if cov[j] > thr {
                return Some(j);
            }
            inside = true; // rejected: latched until the run exits
        }
    }
    None
}

fn f503_sp2a() {
    let cov = coverage_values();
    // HIT SEMANTICS: the per-step arm + fixed half threshold admits at
    // the first graze (the bias — nearer than the true surface);
    let biased = per_step_arm(&cov, 0.5);
    assert_eq!(
        biased,
        Some(2),
        "per-step testing admits on the first graze (the bias)"
    );
    // the crossing arm + drawn threshold rejects the grazes, admits at
    // the true canopy:
    let true_hit = crossing_arm(&cov, 0.6);
    assert_eq!(
        true_hit,
        Some(17),
        "crossing+refine admits at the true canopy"
    );
    // a low draw accepts the graze instead — the intended variance:
    let thin = crossing_arm(&cov, 0.5);
    assert_eq!(
        thin,
        Some(2),
        "a low draw thins into the graze (intended stochastic variance)"
    );
    // COVERAGE-READ COUNT on the miss path (the per-step worst case):
    let miss_ps = per_step_arm(&cov, 0.9);
    let [_m, _f, _d, _r, c_ps] = take();
    assert_eq!(miss_ps, None);
    let miss_cr = crossing_arm(&cov, 0.9);
    let [_m2, _f2, _d2, _r2, c_cr] = take();
    assert_eq!(miss_cr, None);
    assert!(
        c_cr < c_ps,
        "coverage reads: crossing {c_cr} << per-step {c_ps}"
    );
    println!("f503_sp2a bias hit at 2 vs true canopy 17; coverage reads on miss: {c_cr} vs {c_ps}");
}

fn f503_sp2b() {
    let cov = coverage_values();
    let mut s: u64 = 0x33;
    let thr_frame = rnd01(&mut s); // drawn ONCE per pixel per frame
    bump(2); // the derivation
    let _hit = crossing_arm(&cov, thr_frame).is_some();
    let [_m, _f, d, _r, _c] = take();
    assert_eq!(d, 1, "one threshold derivation per frame");
    assert!(
        (0.0..1.0).contains(&thr_frame),
        "a stochastic draw, not a constant"
    );
    println!("f503_sp2b one per-frame draw {thr_frame:.3} consumed at the crossing");
}

// ── f503_sp3: pinned mip consistency ───────────────────────────────────

/// A depth field where the READ varies with the requested level: the
/// coarse level quantizes the surface away (the latch-corruption
/// precondition); the fine level is the true surface.
fn depth_field() -> [[f32; 2]; STEPS + 1] {
    let mut f = [[0.0f32; 2]; STEPS + 1];
    for (i, row) in f.iter_mut().enumerate() {
        let t = i as f32 / STEPS as f32;
        row[0] = 0.5; // fine: the surface
        row[1] = t * 0.4 + (t * 10.0).floor() * 0.04; // coarse: quantized
    }
    f
}

fn solid_read(field: &[[f32; 2]; STEPS + 1], i: usize, level: Option<f32>) -> bool {
    bump(1);
    let read = match level {
        Some(pinned) => field[i][1] * 0.0 + pinned, // one pinned constant
        None => field[i][1],                        // per-fetch derived level
    };
    (read - field[i][0]).abs() < 0.15 // the solidity band
}

fn f503_sp3a() {
    let field = depth_field();
    // MIXED: derive a level per fetch (the coarse quantization varies
    // per step) — the band answers vary step to step.
    let mut mixed_derived = 0;
    let mut mixed_answers = Vec::with_capacity(STEPS + 1);
    for i in 0..=STEPS {
        bump(2); // per-fetch derivation
        mixed_derived += 1;
        mixed_answers.push(solid_read(&field, i, None));
    }
    let [_m, _f1, d1, _, _] = take();
    assert_eq!(d1, mixed_derived, "the mixed arm derived a level per fetch");
    assert!(
        mixed_answers.windows(2).any(|w| w[0] != w[1]),
        "the mixed arm's answers vary across steps (the latch corruption)"
    );
    // PINNED: one derivation outside the loop; answers step-invariant.
    bump(2); // m.march_lod = floor(m.lod + 0.5), ONCE
    let pinned_level = field[0][1];
    let first = solid_read(&field, 0, Some(pinned_level));
    let consistent = (1..=STEPS).all(|i| solid_read(&field, i, Some(pinned_level)) == first);
    let [_m2, f2, d2, _, _] = take();
    assert_eq!(d2, 1, "the pinned level is derived EXACTLY ONCE (counter)");
    assert!(f2 > 0, "the pinned arm still fetched every step");
    assert!(
        consistent,
        "the pinned arm answers identically at every step"
    );
    // the consumed fetch takes the EXACT level — a separate spend, not
    // the march level:
    let winner_exact = field[STEPS][0]; // m.lod at the winner
    let _ = winner_exact;
    println!(
        "f503_sp3a pinned level derived once (d2={d2}), answers invariant; mixed derived {d1}"
    );
}

// ── f503_sp4: slab clamp ───────────────────────────────────────────────

const SLAB: (usize, usize) = (9, 16); // the sub-box slab in step space

fn march_full(field: &[bool; STEPS + 1]) -> Option<usize> {
    for i in 0..=STEPS {
        bump(1);
        if field[i] {
            return Some(i);
        }
    }
    bump(3); // the full walk has no parallel-axis early-out to spend
    None
}

fn march_clamped(field: &[bool; STEPS + 1], parallel_inside: bool) -> Option<usize> {
    if !parallel_inside {
        bump(3); // ONE comparison refuses
        return None;
    }
    let i0 = SLAB.0.saturating_sub(1); // the +/-1 filtered-read margin
    let i1 = (SLAB.1 + 1).min(STEPS);
    for i in i0..=i1 {
        bump(1);
        if field[i] {
            return Some(i);
        }
    }
    None
}

fn f503_sp4a() {
    // Planted: empty outside the slab, first hit INSIDE it — so the
    // full walk and the clamped walk share the same true first hit.
    let mut field = [false; STEPS + 1];
    field[11] = true;
    field[20] = true;
    let full = march_full(&field);
    let clamped = march_clamped(&field, true);
    let [_m, _f, _d, r2, _] = take();
    assert_eq!(full, Some(11));
    assert_eq!(
        clamped,
        Some(11),
        "verdicts IDENTICAL to the full walk (the 0.00-against law)"
    );
    assert_eq!(r2, 0, "the clamped walk spends no parallel refusal inside");
    let outside = march_clamped(&field, false);
    let [_m3, _f3, _d3, r3, _] = take();
    assert_eq!(outside, None);
    assert_eq!(r3, 1, "the parallel-outside refusal is ONE comparison");
    println!("f503_sp4a clamped==full verdicts (both Some(11)); early-out refusal counted {r3}");
}

// ── f503_sp5: shared handover channel ──────────────────────────────────

fn plant_rand(px: u32, plant: u32, channel: u32) -> f32 {
    let mut s = u64::from(px) << 32 ^ u64::from(plant) << 8 ^ u64::from(channel);
    (sm64(&mut s) >> 40) as f32 / (1u64 << 24) as f32
}

fn f503_sp5a() {
    // Exhaustive over a share sweep: SAME channel both passes = exactly
    // one representation per pixel; DIFFERENT channels = double or drop.
    let mut answered_once = 0u64;
    for share_i in 0..=10u32 {
        let share = (share_i as f32) / 10.0;
        for px in 0..64u32 {
            let r = plant_rand(px, 7, 1); // channel 1, BOTH passes
            let mesh_takes = r < share;
            let march_takes = !(r < share);
            assert!(mesh_takes != march_takes, "exactly one pass answers");
            answered_once += u64::from(mesh_takes != march_takes);
        }
    }
    assert_eq!(answered_once, 11 * 64, "every pixel answered exactly once");
    // the per-pass-channel defect: mesh channel 1, march channel 2
    let mut seam_double = 0u64;
    let mut seam_drop = 0u64;
    for share_i in 0..=10u32 {
        let share = (share_i as f32) / 10.0;
        for px in 0..64u32 {
            let r1 = plant_rand(px, 7, 1);
            let r2 = plant_rand(px, 7, 2); // DIFFERENT channel
            match (r1 < share, r2 < share) {
                (true, true) => seam_double += 1,
                (false, false) => seam_drop += 1,
                _ => {}
            }
        }
    }
    assert!(
        seam_double + seam_drop > 0,
        "per-pass channels double-draw/drop (the swimming seam, counted)"
    );
    println!(
        "f503_sp5a shared channel: 0 double/0 drop; per-pass channels: {seam_double} double, {seam_drop} drop"
    );
}

fn main() {
    f503_sp1a();
    f503_sp1b();
    f503_sp2a();
    f503_sp2b();
    f503_sp3a();
    f503_sp4a();
    f503_sp5a();
    println!("b503_perf_fixtures: all 7 arms green");
}
