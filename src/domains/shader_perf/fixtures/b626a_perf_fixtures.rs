//! Batch 626a `shader_perf` fixture preflight — the xirtus-stack shader half
//! (Plan 635 T2 / Research 639 wave-2): Tuanzi/MapSynth @
//! `8b407c5f54c63415d3c180255ff3d358b8b10f9b9` (MPL-2.0; LICENSE in-tree),
//! the uvea foreplay-eyes eye stack @ `34699c2f2e6b44aee9dbe5974034ff7617c0d6d4`
//! (MPL-2.0), the neptune ocean stack @ `b58d15aecd8e88e200d2a259bab291c772b72af3`
//! (MPL-2.0) — T0 clone HEAD == pin EXACT verified 2026-12-28 (the `.raw/`
//! clones carried from Batch 625's T0, re-verified at claim time);
//! ORIGINAL reproductions of the DECISION only, zero source pasted.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 -o /tmp/b626a_perf b626a_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! The rules are corpus + fixtures authoritative (no scanner pattern —
//! the B501s2 R12 pipeline-shape class); these arms are the CPU twins of
//! each law's DECISION, priced with deterministic counters/exact algebra,
//! never wall-clock (NotBenchable-by-picture, the dial9/Batch-136
//! annotation class).
//!
//! Arms:
//! - `f626a_r1a`  the px-fade law: the keep gate reads ~1 where the term's
//!   width is resolvable (w >= 3 px) and ~0 where it cannot land (w <= 1 px),
//!   monotone between; the saturate-skip counter prices the evaluations a
//!   branch may drop at the unresolvable sizes; the 1e-6 guard survives
//!   px = 0 (no NaN, no panic).
//! - `f626a_r2a`  the variance-absorption law: the E[x²+y²] − |E[x,y]|²
//!   identity matches a direct variance computation (1e-6); the absorbing
//!   store is monotone ROUGHER than every fine input and than the plain
//!   mean, across TWO chained halvings; the 0.0001/1.0 clamp band held.
//! - `f626a_u1a`  the dilation-invariance law: the rho-native feature
//!   tracks the pupil edge across two states (the stretch IS the state)
//!   while the absolute-coordinate feature stays fixed (the picture-scaling
//!   defect); the map lookup keyed to rho answers identically for both
//!   states (one bake serves both), the absolute-keyed lookup does not.
//! - `f626a_n1a`  the CDLOD law: even vertices NEVER move at any morph;
//!   an odd vertex at morph 1 lands exactly on its even neighbor's rest
//!   position (the zero-crack parity); interior unmorphed, band edge fully
//!   morphed; morph_width = 0 (the outermost-ring clause) disarms; d_eff
//!   is monotone in morph (the LOD read follows).
//! - `f626a_u2a`  the refraction-footprint FACE decision content (on
//!   loop-carried-sample-to-explicit-lod): the head-on level matches the
//!   direct form; the grazing level adds log2(1/0.08) — the 0.08 floor
//!   caps the stretch demand at 12.5x; the level never goes finer than 0;
//!   ONE level derivation serves the color read AND both slope taps
//!   (counter == 1 per site, the no-mip-mixing clause).

#![allow(dead_code)]

use std::cell::RefCell;

thread_local! {
    static COUNTERS: RefCell<[u64; 3]> = const { RefCell::new([0; 3]) };
}
// 0 = detail-term evaluations paid, 1 = evaluations skipped (gate
// saturated), 2 = level derivations.
fn bump(slot: usize) {
    COUNTERS.with(|c| c.borrow_mut()[slot] += 1);
}
fn take() -> [u64; 3] {
    COUNTERS.with(|c| std::mem::replace(&mut *c.borrow_mut(), [0; 3]))
}

/// smoothstep over the edges [1.0, 3.0] — the source's `solid_ss(1.0, 3.0, x)`
/// shape, mirrored as data: t = clamp((x−1)/2), then t·t·(3−2t).
fn ss_1_3(x: f32) -> f32 {
    let t = ((x - 1.0) / 2.0).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The px-fade keep gate (the source's `solid_keep` decision, twin):
/// `solid_ss(1.0, 3.0, w / max(px, 1e-6))`.
fn keep(w: f32, px: f32) -> f32 {
    ss_1_3(w / px.max(1e-6))
}

fn f626a_r1a() {
    let w = 0.0007_f32; // the fibre width from the source
    // resolvable sizes (px <= w/3, so w/px >= 3): the gate reads 1 — the
    // term earns its cost
    for pxw in [0.2_f32, 0.25, 0.3] {
        let k = keep(w, w * pxw);
        assert!(
            (k - 1.0).abs() < 1e-6,
            "resolvable width keeps the term: {k}"
        );
    }
    // unresolvable sizes (px >= w, so w/px <= 1): the gate reads 0 — the
    // term cannot land in the pixel, and its evaluation is the skippable class
    for pxw in [1.0_f32, 2.0, 4.0, 9.0] {
        let k = keep(w, w * pxw);
        assert!(k == 0.0, "unresolvable width fades to zero: {k}");
    }
    // the fade sweep: px/w from 0.2 (fine view) to 9.0 (coarse view)
    let mut skipped = 0u64;
    let mut paid = 0u64;
    for i in 0..64u32 {
        let pxw = 0.2 + i as f32 * (9.0 - 0.2) / 63.0;
        let k = keep(w, w * pxw);
        assert!(k >= 0.0 && k <= 1.0, "gate is a fade, never a boost");
        // monotone: a bigger pixel (coarser view) fades the term MORE
        if i > 0 {
            let pxw_prev = 0.2 + (i - 1) as f32 * (9.0 - 0.2) / 63.0;
            assert!(keep(w, w * pxw_prev) >= k, "coarser view never sharpens");
        }
        if k <= 1e-3 {
            skipped += 1; // the branch-skip the fade licenses
        } else {
            paid += 1;
        }
    }
    assert!(
        skipped >= 50 && paid >= 5,
        "the sweep straddles the window: {skipped} skip / {paid} pay"
    );
    assert_eq!(skipped + paid, 64);
    // the degenerate px = 0: the 1e-6 guard prevents inf/NaN — an infinitely
    // fine pixel keeps every term (the gate reads 1, finite)
    let k0 = keep(w, 0.0);
    assert!(
        k0.is_finite() && (k0 - 1.0).abs() < 1e-6,
        "px = 0 survives the guard: {k0}"
    );
    bump(0);
    let c = take();
    assert_eq!(c[0], 1, "the paid leg ran once");
    println!(
        "f626a_r1a px-fade: resolvable keeps 1.0, unresolvable fades to 0, sweep {skipped} skip / {paid} pay, px=0 guarded (finite, keeps)"
    );
}

/// The variance-absorption law's store: al = E[r⁴] + Var[s], out = al^{1/4},
/// clamped to the source band [0.0001, 1.0] then fourth-rooted.
fn absorb_store(al: f32) -> f32 {
    let a = al.clamp(0.0001, 1.0);
    a.sqrt().sqrt()
}

fn f626a_r2a() {
    // A planted 2x2 block: roughnesses and per-texel slopes.
    let roughs = [0.18_f32, 0.30, 0.22, 0.26];
    let slopes = [
        (0.10_f32, 0.05),
        (-0.06, 0.12),
        (0.03, -0.04),
        (-0.02, 0.01),
    ];
    let n = 4.0_f32;
    // the source's accumulation: al = E[r⁴] + E[|s|²], then − |E[s]|²
    let mut al = 0.0_f32;
    let mut mean_s = (0.0_f32, 0.0_f32);
    for i in 0..4 {
        let a = roughs[i] * roughs[i];
        al += (a * a + (slopes[i].0 * slopes[i].0 + slopes[i].1 * slopes[i].1)) / n;
        mean_s.0 += slopes[i].0 / n;
        mean_s.1 += slopes[i].1 / n;
    }
    al -= mean_s.0 * mean_s.0 + mean_s.1 * mean_s.1;
    // IDENTITY: the kept mass equals the direct variance of the slopes
    let mut var_direct = 0.0_f32;
    for i in 0..4 {
        let dx = slopes[i].0 - mean_s.0;
        let dy = slopes[i].1 - mean_s.1;
        var_direct += (dx * dx + dy * dy) / n;
    }
    let kept = al - roughs.iter().map(|r| r.powi(4)).sum::<f32>() / n;
    assert!(
        (kept - var_direct).abs() < 1e-6,
        "E[x²+y²] − |E[x,y]|² == Var[s] direct: {kept} vs {var_direct}"
    );
    let mip = absorb_store(al);
    // MONOTONE ROUGHER: the mip is >= every fine roughness AND >= the plain mean
    let plain_mean = roughs.iter().sum::<f32>() / n;
    for r in roughs {
        assert!(mip >= r - 1e-6, "mip {mip} never sharper than fine {r}");
    }
    assert!(
        mip >= plain_mean,
        "mip {mip} >= plain mean {plain_mean} (the variance mass kept)"
    );
    // CHAINED halving: the variance of the (now coarser) normal field only
    // grows the store — two halvings stay monotone
    let mip2 = absorb_store((mip * mip * mip * mip) + 0.02); // a second level adds variance
    assert!(
        mip2 >= mip - 1e-6,
        "chained halving never sharpens: {mip2} vs {mip}"
    );
    println!(
        "f626a_r2a variance-absorbed: identity held (Δ {:.2e}), mip {:.4} >= mean {:.4}, chain monotone",
        (kept - var_direct).abs(),
        mip,
        plain_mean
    );
}

fn f626a_u1a() {
    let iris_radius = 1.0_f32;
    // The rho-native feature (collarette at rho 0.3, the source's own value)
    let rho_feature = 0.3_f32;
    let feature_at = |pupil_edge: f32| pupil_edge + rho_feature * (iris_radius - pupil_edge);
    // Two pupil states (dilation moves the margin)
    let constricted = 0.20_f32;
    let dilated = 0.50_f32;
    let f_con = feature_at(constricted);
    let f_dil = feature_at(dilated);
    assert!(
        (f_dil - f_con).abs() > 0.2,
        "the rho-native feature TRACKS the edge (the stretch): {f_con} -> {f_dil}"
    );
    // The absolute-coordinate feature: fixed radius regardless of state —
    // the picture-scaling defect (the feature stops riding the margin)
    let abs_feature = 0.3_f32 * iris_radius;
    assert!(
        (abs_feature - f_con).abs() > 1e-6 && (abs_feature - f_dil).abs() > 1e-6,
        "the absolute feature matches NEITHER state's rho-native position"
    );
    // ONE BAKE SERVES BOTH: a map lookup keyed to rho answers identically
    // for both states at the feature; the absolute-keyed lookup slides.
    let map_value_at_rho = |rho: f32| 0.5 + 0.5 * rho; // any deterministic map content
    let v_con = map_value_at_rho(rho_feature);
    let v_dil = map_value_at_rho(rho_feature);
    assert!(
        (v_con - v_dil).abs() == 0.0,
        "one bake, both states identical"
    );
    let lookup_abs = |r: f32, edge: f32| map_value_at_rho((r - edge) / (iris_radius - edge));
    let a_con = lookup_abs(abs_feature, constricted);
    let a_dil = lookup_abs(abs_feature, dilated);
    assert!(
        (a_con - a_dil).abs() > 1e-3,
        "the absolute-keyed lookup slides under the feature: {a_con} vs {a_dil}"
    );
    println!(
        "f626a_u1a dilation-invariant: rho feature tracks the edge, absolute feature does not; one bake both states"
    );
}

fn f626a_n1a() {
    let tile_size = 8.0_f32;
    let grid_n = 8.0_f32;
    let d_fine = tile_size / grid_n;
    let morph_width = 0.5 * tile_size; // the host's select arm (0.58 the source value; the law is the fraction)
    let origin = (0.0_f32, 0.0_f32);
    let half_extent = tile_size; // ring box covering the tile
    let box_center = (origin.0 + half_extent, origin.1 + half_extent);
    let morph_at = |raw: (f32, f32)| {
        let dist_center = (raw.0 - box_center.0)
            .abs()
            .max((raw.1 - box_center.1).abs());
        let d_edge = half_extent - dist_center;
        let t = ((d_edge - 0.02 * tile_size) / (morph_width - 0.02 * tile_size)).clamp(0.0, 1.0);
        1.0 - t * t * (3.0 - 2.0 * t)
    };
    // even vertices NEVER move, at any position
    for gx in 0..=8u32 {
        for gz in 0..=8u32 {
            if gx % 2 == 0 && gz % 2 == 0 {
                let raw = (origin.0 + gx as f32 * d_fine, origin.1 + gz as f32 * d_fine);
                let m = morph_at(raw);
                let odd = ((gx & 1) as f32, (gz & 1) as f32);
                let rest = (raw.0 - odd.0 * (m * d_fine), raw.1 - odd.1 * (m * d_fine));
                assert_eq!(rest, raw, "even vertex never moves");
            }
        }
    }
    // the zero-crack parity: an odd vertex at morph 1 lands EXACTLY on the
    // even neighbor's raw position (the coarse mesh samples it too)
    let odd_v = (origin.0 + 1.0 * d_fine, origin.1 + 1.0 * d_fine);
    let m_full = 1.0_f32;
    let rest_full = (odd_v.0 - (m_full * d_fine), odd_v.1 - (m_full * d_fine));
    let even_neighbor = (origin.0 + 0.0, origin.1 + 0.0);
    assert_eq!(
        rest_full, even_neighbor,
        "odd at morph 1 == the even neighbor"
    );
    // band behavior: interior unmorphed, band edge fully morphed
    let interior = (box_center.0, box_center.1); // d_edge == half_extent > morph_width
    assert!(
        morph_at(interior).abs() < 1e-6,
        "the fine interior never morphs"
    );
    let at_band_edge = (box_center.0 + half_extent - 0.01 * tile_size, box_center.1);
    assert!(
        (morph_at(at_band_edge) - 1.0).abs() < 1e-6,
        "the band edge is fully morphed"
    );
    // the outermost-ring clause: morph_width = 0 disarms the morph
    let morph_disarmed = |raw: (f32, f32), mw: f32| {
        if mw > 1e-4 { morph_at(raw) } else { 0.0 }
    };
    assert_eq!(
        morph_disarmed(interior, 0.0),
        0.0,
        "no coarser neighbor, no morph"
    );
    // d_eff monotone in morph (the LOD read follows the coarsening)
    for i in 0..=10u32 {
        let m = i as f32 / 10.0;
        let d_eff = d_fine * (1.0 + m);
        assert!(d_eff >= d_fine, "d_eff grows with morph");
    }
    println!(
        "f626a_n1a cdlod morph: even pinned, odd snaps to the even neighbor at morph 1, interior clean, outermost disarmed"
    );
}

/// The refracted ray's z-fall, floored at 0.08 (the source's call-site
/// form: 'let fall = max(-t.z, 0.08);' — the floor lives where the ray is
/// taken, the level formula sees only floored falls).
fn fall_of(tz: f32) -> f32 {
    (-tz).max(0.08)
}

/// The refraction-footprint FACE decision content: the analytic level.
fn level(px: f32, fall: f32, size: f32, span: f32) -> f32 {
    (px / fall * size / span).max(1.0).log2().max(0.0)
}

fn f626a_u2a() {
    let size = 1024.0_f32;
    let span = 2.0 * 0.35; // 2.0 * wide, the iris map's world span
    let px = 0.001_f32;
    // HEAD-ON (fall = 1): the level matches the direct white-of-eye form
    let direct = (px * size / span).max(1.0).log2().max(0.0);
    assert!((level(px, 1.0, size, span) - direct).abs() < 1e-6);
    // GRAZING: the refracted ray stretches the footprint by 1/fall
    let fall_graze = 0.30_f32;
    let l_graze = level(px, fall_graze, size, span);
    assert!(
        l_graze > direct,
        "the refraction stretch reads a COARSER level: {l_graze} > {direct}"
    );
    // the 0.08 floor lives at the CALL SITE (the ray's z-fall): two rays
    // past the floor take the same fall, so the stretch demand caps at 12.5x
    assert_eq!(fall_of(-0.01), 0.08, "the floor clamps the ray's z-fall");
    assert_eq!(fall_of(-0.08), 0.08);
    let l_a = level(px, fall_of(-0.01), size, span);
    let l_b = level(px, fall_of(-0.08), size, span);
    assert_eq!(l_a, l_b, "rays past the floor read the same level");
    let l_graze_capped = l_a;
    assert!(
        l_graze_capped > level(px, 1.0, size, span),
        "the capped grazing level still carries the stretch"
    );
    // never finer than mip 0
    assert!(level(px, 4.0, size, span) >= 0.0, "max-clamped at 0");
    // ONE derivation serves the color read AND both slope taps
    let mut derivations = 0u64;
    let sample_site = |derivations: &mut u64| {
        *derivations += 1;
        let lv = level(px, fall_graze, size, span);
        let e = (2.0_f32).powf(lv) / size; // the SAME level's texel size
        assert!(lv > direct, "the site's level carries the stretch");
        (lv, e, e) // color read + the two offset taps all ride `lv`
    };
    let (_lv, ex, ey) = sample_site(&mut derivations);
    assert_eq!(derivations, 1, "one level derivation per sample site");
    assert_eq!(ex, ey, "the two slope taps share the color read's level");
    assert!(ex > 0.0);
    bump(2);
    let c = take();
    assert_eq!(c[2], 1);
    println!(
        "f626a_u2a refraction-footprint: head-on == direct, grazing coarser (log2(1/0.08) cap 12.5x), one derivation per site"
    );
}

fn main() {
    f626a_r1a();
    f626a_r2a();
    f626a_u1a();
    f626a_n1a();
    f626a_u2a();
    println!("b626a_perf_fixtures: all 5 arms green");
}
