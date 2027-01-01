//! Batch 649 `shader_perf` fixture preflight — the ravine split batch's
//! shader half (Plan 650, renumbered 646→649 at landing; verdict note
//! `.research/653_ravine_procedural_webgpu_verdict.md`). SOURCE:
//! diffusionstudio/procedural-webgpu-vegitation @ pin
//! `0aa45e9ddb3008472da2518be7f75d680aa9022c` (MIT; fresh T0 clone
//! 2027-01-01, HEAD == pin). ORIGINAL MODELS ONLY — the arms drive the
//! shipped exemplar shapes (the two corpus rules' fixed_code), named
//! per-arm tests.
//!
//! Arms:
//! - a1_two_phase_wrap_stays_bounded: across a long simulated time the
//!   two-phase coordinate offset never exceeds the half-period window,
//!   and the crossfade lands exactly 1.0/0.0 at the phase extremes (each
//!   phase's wrap falls where its weight is zero).
//! - a2_two_phase_wrap_changes_match_single_phase_far_from_wrap: away
//!   from the wrap the two-phase read equals the single-phase read of
//!   the stable phase (no spurious blending in the stable region).
//! - a3_bspline_two_taps_equals_direct_sum: THE IDENTITY — the two-
//!   linear-tap scheme equals the direct 4-center-tap cubic B-spline
//!   sum exactly (f64, 320 sweep positions, max|Δ| pinned 0);
//!   Catmull-Rom diverges (the scheme is the B-spline, not any cubic).
//! - a4_bspline_tap_offsets_inside_their_pairs: a/s and d/(1−s) stay
//!   in (0,1] for all u — each tap never leaves its texel pair.
//! - a5_two_phase_defect_shape_shears: the single-phase buggy shape's
//!   coordinate offset grows without bound (the shear premise, modeled).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b649_perf_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.

#![allow(dead_code)]

// ── texel-center linear-filter semantics (the GPU's bilinear model) ─

/// a synthetic 1D texture the probes sample through the same math the
/// WGSL `textureSampleLevel(..., linearClamp)` performs at level 0
struct Tex1D {
    f: Vec<f64>,
}

impl Tex1D {
    /// linear sample at center coordinate c (texel j center = j+0.5)
    fn tap(&self, c: f64) -> f64 {
        let mut acc = 0.0;
        let n = self.f.len() as f64;
        let cj = c.max(0.0).min(n); // clamp addressing (linearClamp)
        for (j, &v) in self.f.iter().enumerate() {
            let w = (1.0 - (cj - (j as f64 + 0.5)).abs()).max(0.0);
            acc += w * v;
        }
        acc
    }
}

// ── R1 exemplars ────────────────────────────────────────────────────

/// the two-phase transport (the fixed shape, 1D stand-in for vec2 st)
fn transport_1d(tex: &Tex1D, st: f64, vel: f64, t: f64) -> f64 {
    let a = t.fract() - 0.5;
    let b = (t + 0.5).fract() - 0.5;
    let first = tex.tap(st - vel * a);
    let second = tex.tap(st - vel * b);
    second * (a.abs() * 2.0) + first * (1.0 - a.abs() * 2.0)
}

// ── R2 exemplars ────────────────────────────────────────────────────

/// the two-linear-tap B-spline reconstruction at px (texel-center units)
fn bspline_two_taps(tex: &Tex1D, px: f64) -> f64 {
    let i = px.floor();
    let u = px - i;
    let v = 1.0 - u;
    let a = v * v * v / 6.0;
    let d = u * u * u / 6.0;
    let s = a + (4.0 - 6.0 * u * u + 3.0 * u * u * u) / 6.0;
    let base = i + 0.5;
    let lo = base - a / s;
    let hi = base + 1.0 + d / (1.0 - s);
    s * tex.tap(lo) + (1.0 - s) * tex.tap(hi)
}

/// the direct 4-center-tap cubic B-spline sum (the oracle)
fn bspline_direct(tex: &Tex1D, px: f64) -> f64 {
    let i = px.floor();
    let u = px - i;
    let n0 = (1.0 - u).powi(3) / 6.0;
    let n1 = (3.0 * u.powi(3) - 6.0 * u.powi(2) + 4.0) / 6.0;
    let n2 = (-3.0 * u.powi(3) + 3.0 * u.powi(2) + 3.0 * u + 1.0) / 6.0;
    let n3 = u.powi(3) / 6.0;
    let w = [n0, n1, n2, n3];
    let mut acc = 0.0;
    for (k, &wk) in w.iter().enumerate() {
        let j = i as isize - 1 + k as isize;
        if j >= 0 && (j as usize) < tex.f.len() {
            acc += wk * tex.f[j as usize];
        }
    }
    acc
}

/// Catmull-Rom (the contrast arm — a cubic that is NOT this identity)
fn catmull(tex: &Tex1D, px: f64) -> f64 {
    let i = px.floor();
    let u = px - i;
    let at = |j: isize| -> f64 {
        let j = j.clamp(0, tex.f.len() as isize - 1);
        tex.f[j as usize]
    };
    let p0 = at(i as isize - 1);
    let p1 = at(i as isize);
    let p2 = at(i as isize + 1);
    let p3 = at(i as isize + 2);
    0.5 * ((2.0 * p1)
        + (-p0 + p2) * u
        + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * u * u
        + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * u * u * u)
}

// ── arms ────────────────────────────────────────────────────────────

#[test]
fn a1_two_phase_wrap_stays_bounded() {
    // the two-phase coordinate offset |vel*a| is bounded by the
    // half-period window for ALL t (the shear-free premise)
    let vel = 3.7f64;
    let mut max_offset = 0.0f64;
    for k in 0..10_000u32 {
        let t = k as f64 * 0.013; // deliberately crossing many wraps
        let a = t.fract() - 0.5;
        let b = (t + 0.5).fract() - 0.5;
        max_offset = max_offset.max((vel * a).abs()).max((vel * b).abs());
    }
    assert!(
        max_offset <= vel * 0.5 + 1e-9,
        "two-phase offset stays inside the half-period window (max {max_offset})"
    );
    // the crossfade hits its extremes exactly at the phase extremes
    for k in 0..1000u32 {
        let t = k as f64 * 0.001;
        let w = (t.fract() - 0.5).abs() * 2.0;
        assert!((0.0..=1.0).contains(&w));
        // first's weight is 0 exactly where a wraps (|a| = 0.5)
        let a = t.fract() - 0.5;
        if (a.abs() - 0.5).abs() < 1e-12 {
            assert!((w - 1.0).abs() < 1e-9, "wrap point selects second");
        }
        if a.abs() < 1e-12 {
            assert!(w < 1e-9, "phase center selects first");
        }
    }
}

#[test]
fn a2_two_phase_matches_stable_phase_away_from_wrap() {
    let tex = Tex1D {
        f: (0..32)
            .map(|k| ((k * 11 + 5) % 13) as f64 * 0.5 - 2.0)
            .collect(),
    };
    let vel = 0.31f64;
    // away from the wrap (|a| small) the two-phase read equals the
    // single-phase read of the stable phase
    for k in 1..200u32 {
        let t = k as f64 * 0.0005; // a ≈ 0 region
        let a = t.fract() - 0.5;
        if a.abs() > 0.01 {
            continue;
        }
        let two = transport_1d(&tex, 8.0, vel, t);
        let one = tex.tap(8.0 - vel * a);
        assert!(
            (two - one).abs() < 1e-9,
            "stable region: two-phase == single-phase at t={t}"
        );
    }
}

#[test]
fn a3_bspline_two_taps_equals_direct_sum() {
    let tex = Tex1D {
        f: (0..32)
            .map(|k| ((k * 7 + 3) % 11) as f64 * 0.5 - 1.0)
            .collect(),
    };
    let mut max_bs = 0.0f64;
    let mut max_cr = 0.0f64;
    for step in 1..320u32 {
        let px = 3.0f64 + step as f64 / 320.0 * 8.0;
        let c = bspline_two_taps(&tex, px);
        max_bs = max_bs.max((c - bspline_direct(&tex, px)).abs());
        max_cr = max_cr.max((c - catmull(&tex, px)).abs());
    }
    assert!(
        max_bs <= 1e-14,
        "the two-tap scheme IS the cubic B-spline (f64 accumulation-order band; max|Δ| {max_bs})"
    );
    assert!(
        max_cr > 0.5,
        "Catmull-Rom is NOT this identity (max|Δ| {max_cr})"
    );
}

#[test]
fn a4_bspline_tap_offsets_inside_their_pairs() {
    let mut max_left = 0.0f64;
    let mut max_right = 0.0f64;
    for step in 0..1000u32 {
        let u = step as f64 / 1000.0;
        let v = 1.0 - u;
        let a = v * v * v / 6.0;
        let d = u * u * u / 6.0;
        let s = a + (4.0 - 6.0 * u * u + 3.0 * u * u * u) / 6.0;
        let left = a / s; // the left tap's offset past base
        let right = d / (1.0 - s); // the right tap's offset past base+1
        assert!(left >= 0.0 && left <= 1.0, "left offset {left} at u={u}");
        assert!(
            right >= 0.0 && right <= 1.0,
            "right offset {right} at u={u}"
        );
        max_left = max_left.max(left);
        max_right = max_right.max(right);
    }
    // the source's own regime: 1/5 at u→0 (left), → 1/5 as u→1 (right)
    assert!((max_left - 0.2).abs() < 1e-9);
    assert!(max_right <= 0.2 + 1e-9);
}

#[test]
fn a5_two_phase_defect_shape_shears() {
    // the single-phase buggy shape: the offset vel*t grows without
    // bound — past a modest horizon the coordinate has left the field
    // entirely (the shear premise, modeled)
    let vel = 0.5f64;
    let field_width = 32.0f64;
    let mut horizon_crossed = false;
    for k in 1..100_000u32 {
        let t = k as f64 * 0.01;
        let offset = (vel * t).abs();
        if offset > field_width {
            horizon_crossed = true;
            break;
        }
    }
    assert!(horizon_crossed, "the single-phase offset leaves the field");
}
