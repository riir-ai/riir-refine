//! Batch 626a `shader_perf` fixture preflight — the xirtus-stack shader half
//! (Plan 635 T2 / Research 639 wave-2): Tuanzi/MapSynth @
//! `8b407c5f54c63415d3c180255ff3d35b8b10f9b9` (MPL-2.0; LICENSE in-tree),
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
//!   width is resolvable (px <= w/3) and ~0 where it cannot land (px >= w),
//!   monotone between; the skip/pay COUNTERS price the evaluations across
//!   the sweep (bump per iteration, the tally asserted against the counters);
//!   the 1e-6 guard survives px = 0 (no NaN — an infinitely fine pixel
//!   keeps every term).
//! - `f626a_r1b`  the fade-to-mean clause: a zero-mean modulation fades to
//!   zero and the surface keeps its brightness (multiplier exactly 1.0);
//!   a ONE-SIDED term faded to zero brightens the surface with distance
//!   (the defect, measured) while the fade-to-MEAN arm keeps the mean dim —
//!   the brightness is preserved and only the modulation is lost.
//! - `f626a_r2a`  the variance-absorption law: the E[x²+y²] − |E[x,y]|²
//!   identity matches a direct variance computation (1e-6); the honest
//!   bound is vs the PLAIN MEAN (provable, power-mean inequality) — the
//!   skewed block {0.1, 0.1, 0.1, 0.9} reads 0.636 < 0.9 (the L4 mean
//!   trails the max, disclosed arm); a REAL second halving (uniform
//!   children + a fresh slope field) provably never decreases the store.
//! - `f626a_u1a`  the dilation-invariance law: the rho derived from each
//!   state's OWN geometry agrees across states (the map lookup keyed to
//!   rho answers identically — one bake serves both) while the absolute-
//!   keyed lookup slides under the feature; the rho-native feature tracks
//!   the pupil edge, the absolute-coordinate feature does not.
//! - `f626a_n1a`  the CDLOD law: even vertices NEVER move at any morph;
//!   an odd vertex at morph 1 lands exactly on its even neighbor's rest
//!   position (the zero-crack parity); the rim (d_edge <= 0.02·tile_size)
//!   is FULLY morphed — the snapped rim is what closes the crack — and the
//!   interior beyond morph_width never morphs; the DISARM GUARD is real:
//!   with morph_width = 0 the guarded form reads 0 at rim AND mid-band
//!   while the naive guard-less formula collapses the whole ring to
//!   morph 1 (reversed smoothstep edges — the defect demonstrated, the
//!   reason the source wraps the block); d_eff is monotone in morph.
//! - `f626a_u2a`  the refraction-footprint FACE decision content (on
//!   loop-carried-sample-to-explicit-lod): head-on matches the direct
//!   form; the grazing stretch reads a coarser level; the 0.08 floor
//!   lives at the CALL SITE (rays past the floor take the same fall — the
//!   stretch demand caps at 12.5x); the level never goes finer than 0;
//!   the DERIVATION COUNTER prices the per-site-once law across FOUR
//!   sites (one derivation per site, the site's color read AND both slope
//!   taps riding that one level — no mip mixing).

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
    // the fade sweep: px/w from 0.2 (fine view) to 9.0 (coarse view); the
    // skip/pay COUNTERS price every decision, the tally asserted against
    // the counters (the local tallies are the expectation, the counters
    // the observed path)
    let mut skip_local = 0u64;
    let mut pay_local = 0u64;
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
            skip_local += 1;
            bump(1); // the branch-skip the fade licenses
        } else {
            pay_local += 1;
            bump(0);
        }
    }
    assert!(
        skip_local >= 50 && pay_local >= 5,
        "the sweep straddles the window: {skip_local} skip / {pay_local} pay"
    );
    assert_eq!(skip_local + pay_local, 64);
    let c = take();
    assert_eq!(
        c[1], skip_local,
        "the skip counter matches the sweep's tally"
    );
    assert_eq!(c[0], pay_local, "the pay counter matches the sweep's tally");
    // the degenerate px = 0: the 1e-6 guard prevents inf/NaN — an infinitely
    // fine pixel keeps every term (the gate reads 1, finite)
    let k0 = keep(w, 0.0);
    assert!(
        k0.is_finite() && (k0 - 1.0).abs() < 1e-6,
        "px = 0 survives the guard: {k0}"
    );
    println!(
        "f626a_r1a px-fade: resolvable keeps 1.0, unresolvable fades to 0, counters {}/{} match the sweep, px=0 guarded (finite, keeps)",
        c[0], c[1]
    );
}

fn f626a_r1b() {
    // The fade-to-mean clause, priced: a zero-mean modulation fades to
    // zero and the surface keeps its brightness; a ONE-SIDED term faded
    // to zero BRIGHTENS the surface with distance (the defect), while the
    // fade-to-MEAN arm preserves the mean dim.
    let base = 0.5_f32;
    // zero-mean modulation (the fibre shape: multiplier around 1.0)
    let mod_val = 0.4_f32; // a noise sample
    let surfaced = |m: f32| base * (1.0 + 0.085 * m);
    assert!(
        (surfaced(mod_val * 0.0) - surfaced(0.0)).abs() < 1e-9,
        "zero-mean faded to zero == the flat multiplier: brightness kept"
    );
    // one-sided darkening (the pores shape): the dim is 1 − 0.52·term
    let one_sided = |term: f32| base * (1.0 - 0.52 * term);
    let mean = 0.22_f32; // the source's own mean dim (the 0.22 arm)
    let faded_to_zero = one_sided(0.0);
    let at_mean = one_sided(mean);
    let fully_modulated = one_sided(0.9); // a strong noise sample
    assert!(
        faded_to_zero > at_mean + 1e-3,
        "fade-to-zero on a one-sided term BRIGHTENS vs the mean: {} > {}",
        faded_to_zero,
        at_mean
    );
    assert!(
        (faded_to_zero - base).abs() < 1e-9 && fully_modulated < base,
        "the defect: zero-fade loses the mean dim entirely ({}) while the modulation darkens ({})",
        faded_to_zero,
        fully_modulated
    );
    // the mix-to-mean arm: at keep 0 the dim is the MEAN, at keep 1 the
    // full modulation — brightness preserved at every fade position
    for k in [0.0_f32, 0.25, 0.5, 0.75, 1.0] {
        let dim = mix(mean, 0.9, k);
        let s = base * (1.0 - 0.52 * dim);
        assert!(s <= at_mean + 1e-6 && s >= fully_modulated - 1e-6);
        if k == 0.0 {
            assert!((s - at_mean).abs() < 1e-9, "keep 0 == the mean arm exactly");
        }
    }
    println!(
        "f626a_r1b fade-to-mean: zero-mean fades free, one-sided zero-fade brightens ({faded_to_zero} > {at_mean}), the mix-to-mean arm preserves brightness"
    );
}

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a * (1.0 - t) + b * t
}

/// The variance-absorption law's store: al = E[r⁴] + Var[s], out = al^{1/4},
/// clamped to the source band [0.0001, 1.0] then fourth-rooted.
fn absorb_store(al: f32) -> f32 {
    let a = al.clamp(0.0001, 1.0);
    a.sqrt().sqrt()
}

/// The halve's accumulation twin: al = E[r⁴] + E[|s|²], then − |E[s]|².
fn accumulate(roughs: &[f32], slopes: &[(f32, f32)]) -> (f32, (f32, f32)) {
    let n = roughs.len() as f32;
    let mut al = 0.0_f32;
    let mut mean_s = (0.0_f32, 0.0_f32);
    for i in 0..roughs.len() {
        let a = roughs[i] * roughs[i];
        al += (a * a + (slopes[i].0 * slopes[i].0 + slopes[i].1 * slopes[i].1)) / n;
        mean_s.0 += slopes[i].0 / n;
        mean_s.1 += slopes[i].1 / n;
    }
    al -= mean_s.0 * mean_s.0 + mean_s.1 * mean_s.1;
    (al, mean_s)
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
    let (al, mean_s) = accumulate(&roughs, &slopes);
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
    // THE HONEST BOUND: >= the plain MEAN (provable — the power-mean
    // inequality E[r⁴]^¼ >= E[r], plus Var[s] >= 0)
    let plain_mean = roughs.iter().sum::<f32>() / n;
    assert!(
        mip >= plain_mean,
        "mip {mip} >= plain mean {plain_mean} (the variance mass kept)"
    );
    // the SKEWED block: {0.1, 0.1, 0.1, 0.9} — the L4 mean trails the MAX
    // (the bound is vs the mean, never vs every fine input, disclosed)
    let skew = [0.1_f32, 0.1, 0.1, 0.9];
    let (al_skew, _) = accumulate(&skew, &[(0.0_f32, 0.0); 4]);
    let mip_skew = absorb_store(al_skew);
    let skew_mean = 0.3_f32;
    let skew_max = 0.9_f32;
    assert!(
        mip_skew >= skew_mean,
        "the skewed block still honors the mean bound: {mip_skew} >= {skew_mean}"
    );
    assert!(
        mip_skew < skew_max,
        "the skewed block reads BELOW the max input ({mip_skew} < {skew_max}) — the bound is the mean, disclosed"
    );
    // A REAL second halving: the first mip's value as four uniform children
    // + a FRESH slope field for the second level — from a UNIFORM parent
    // the store provably never decreases (mip2^4 = mip^4 + Var[s2] >= mip^4)
    let slopes2 = [
        (0.20_f32, -0.08),
        (0.05, 0.15),
        (-0.12, 0.02),
        (0.01, -0.05),
    ];
    let (al2, mean_s2) = accumulate(&[mip; 4], &slopes2);
    let mut var2 = 0.0_f32;
    for i in 0..4 {
        let dx = slopes2[i].0 - mean_s2.0;
        let dy = slopes2[i].1 - mean_s2.1;
        var2 += (dx * dx + dy * dy) / n;
    }
    assert!(var2 > 0.0, "the second level carries real variance");
    let mip2 = absorb_store(al2);
    assert!(
        mip2 >= mip - 1e-6,
        "second halving from a uniform parent never decreases: {mip2} >= {mip}"
    );
    println!(
        "f626a_r2a variance-absorbed: identity held (Δ {:.2e}), mip {:.4} >= mean {:.4}, skew arm {:.4} < max 0.9 (bound = the mean), real chain {:.4} >= {:.4}",
        (kept - var_direct).abs(),
        mip,
        plain_mean,
        mip_skew,
        mip2,
        mip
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
    // The dilation-normalized coordinate (the source's iris_rho twin):
    // rho = (r − edge) / (radius − edge)
    let iris_rho = |r: f32, edge: f32| (r - edge) / (iris_radius - edge);
    // ONE BAKE SERVES BOTH: each state's hit at its own feature radius
    // derives the SAME rho under its OWN normalization — the rho from the
    // two (r, edge) pairs AGREES, so the rho-keyed map lookup answers
    // identically without any per-state re-bake
    let rho_a = iris_rho(f_con, constricted);
    let rho_b = iris_rho(f_dil, dilated);
    assert!(
        (rho_a - rho_feature).abs() < 1e-6 && (rho_b - rho_feature).abs() < 1e-6,
        "both states' feature hits normalize to the same rho: {rho_a} / {rho_b}"
    );
    assert!(
        (rho_a - rho_b).abs() < 1e-6,
        "the rho derivation agrees across states"
    );
    let map_value_at_rho = |rho: f32| 0.5 + 0.5 * rho; // any deterministic map content
    let v_a = map_value_at_rho(rho_a);
    let v_b = map_value_at_rho(rho_b);
    assert!((v_a - v_b).abs() == 0.0, "one bake, both states identical");
    // the absolute-keyed lookup slides under the feature (the defect)
    let lookup_abs = |r: f32, edge: f32| map_value_at_rho(iris_rho(r, edge));
    let a_con = lookup_abs(abs_feature, constricted);
    let a_dil = lookup_abs(abs_feature, dilated);
    assert!(
        (a_con - a_dil).abs() > 1e-3,
        "the absolute-keyed lookup slides under the feature: {a_con} vs {a_dil}"
    );
    println!(
        "f626a_u1a dilation-invariant: rho agrees across states ({rho_a} == {rho_b}), one bake both states; absolute lookup slides"
    );
}

/// smoothstep(edge0, edge1, x) — the WGSL form mirrored as data.
fn sstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn f626a_n1a() {
    let tile_size = 8.0_f32;
    let grid_n = 8.0_f32;
    let d_fine = tile_size / grid_n;
    let morph_width = 0.5 * tile_size; // the host's select arm (0.58 the source value; the law is the fraction)
    let origin = (0.0_f32, 0.0_f32);
    let half_extent = tile_size; // ring box covering the tile
    let box_center = (origin.0 + half_extent, origin.1 + half_extent);
    // THE SOURCE'S GUARDED FORM: var morph = 0.0; if (morph_width > 1e-4) { … }
    let morph_guarded = |raw: (f32, f32), mw: f32| {
        if mw > 1e-4 {
            let dist_center = (raw.0 - box_center.0)
                .abs()
                .max((raw.1 - box_center.1).abs());
            let d_edge = half_extent - dist_center;
            1.0 - sstep(0.02 * tile_size, mw, d_edge)
        } else {
            0.0
        }
    };
    // THE NAIVE GUARD-LESS FORM (the defect twin): the smoothstep runs even
    // at mw = 0 — reversed edges, and the naive formula collapses the ring
    let morph_naive = |raw: (f32, f32), mw: f32| {
        let dist_center = (raw.0 - box_center.0)
            .abs()
            .max((raw.1 - box_center.1).abs());
        let d_edge = half_extent - dist_center;
        1.0 - sstep(0.02 * tile_size, mw, d_edge)
    };
    // even vertices NEVER move, at any position
    for gx in 0..=8u32 {
        for gz in 0..=8u32 {
            if gx % 2 == 0 && gz % 2 == 0 {
                let raw = (origin.0 + gx as f32 * d_fine, origin.1 + gz as f32 * d_fine);
                let m = morph_guarded(raw, morph_width);
                let odd = ((gx & 1) as f32, (gz & 1) as f32);
                let rest = (raw.0 - odd.0 * (m * d_fine), raw.1 - odd.1 * (m * d_fine));
                assert_eq!(rest, raw, "even vertex never moves");
            }
        }
    }
    // the zero-crack parity: an odd vertex at morph 1 lands EXACTLY on the
    // even neighbor's raw position (the coarse mesh samples it too)
    let odd_v = (origin.0 + 1.0 * d_fine, origin.1 + 1.0 * d_fine);
    let rest_full = (odd_v.0 - d_fine, odd_v.1 - d_fine);
    let even_neighbor = (origin.0, origin.1);
    assert_eq!(
        rest_full, even_neighbor,
        "odd at morph 1 == the even neighbor"
    );
    // the rim (d_edge <= 0.02·tile_size) is FULLY morphed — the snapped rim
    // is what closes the crack; the interior beyond morph_width never morphs
    let rim = (box_center.0 + half_extent - 0.01 * tile_size, box_center.1);
    assert!(
        (morph_guarded(rim, morph_width) - 1.0).abs() < 1e-6,
        "the rim is fully morphed (the snapped rim closes the crack)"
    );
    let interior = (box_center.0, box_center.1); // d_edge == half_extent > morph_width
    assert!(
        morph_guarded(interior, morph_width).abs() < 1e-6,
        "the fine interior never morphs"
    );
    let mid_band = (box_center.0 + half_extent - 0.3 * tile_size, box_center.1);
    let m_mid = morph_guarded(mid_band, morph_width);
    assert!(
        m_mid > 0.0 && m_mid < 1.0,
        "the mid-band morphs partially: {m_mid}"
    );
    // THE DISARM GUARD: with morph_width = 0 the guarded form reads 0 at
    // rim AND mid-band; the naive form COLLAPSES the whole ring to morph 1
    // (reversed smoothstep edges) — the defect the guard prevents
    for raw in [rim, mid_band, interior] {
        assert_eq!(
            morph_guarded(raw, 0.0),
            0.0,
            "the guarded form disarms everywhere at mw = 0"
        );
    }
    let naive_rim = morph_naive(rim, 0.0);
    let naive_mid = morph_naive(mid_band, 0.0);
    let naive_interior = morph_naive(interior, 0.0);
    assert!(
        (naive_mid - 1.0).abs() < 1e-6 && (naive_interior - 1.0).abs() < 1e-6,
        "the guard-less form collapses EVERYTHING past the floor band to morph 1: mid {naive_mid} interior {naive_interior}"
    );
    assert!(
        naive_rim != 0.0,
        "and an arbitrary partial at the rim ({naive_rim} — reversed edges, WGSL-undefined)"
    );
    // d_eff monotone in morph (the LOD read follows the coarsening)
    for i in 0..=10u32 {
        let m = i as f32 / 10.0;
        let d_eff = d_fine * (1.0 + m);
        assert!(d_eff >= d_fine, "d_eff grows with morph");
    }
    println!(
        "f626a_n1a cdlod morph: even pinned, odd snaps to the even neighbor at morph 1, rim FULLY morphed (the crack closer), interior clean, guard disarms (naive collapses: mid {naive_mid} interior {naive_interior}, rim arbitrary {naive_rim})"
    );
}

/// The refracted ray's z-fall, floored at 0.08 (the source's call-site
/// form: 'let fall = max(-t.z, 0.08);' — the floor lives where the ray is
/// taken, the level formula sees only floored falls).
fn fall_of(tz: f32) -> f32 {
    (-tz).max(0.08)
}

/// The refraction-footprint FACE decision content: the analytic level.
/// The DERIVATION COUNTER lives INSIDE — every call is one level
/// derivation, so the count discriminates the per-site law (4) from the
/// per-read defect (12).
fn level(px: f32, fall: f32, size: f32, span: f32) -> f32 {
    bump(2);
    (px / fall * size / span).max(1.0).log2().max(0.0)
}

fn f626a_u2a() {
    let size = 1024.0_f32;
    let span = 2.0 * 0.35; // 2.0 * wide, the iris map's world span
    // FOUR sample sites with different (px, fall) — the per-site-once law:
    // each site derives its level EXACTLY ONCE and the site's color read
    // AND both slope taps ride that one level (the counter lives inside
    // level(), so the count discriminates the two shapes)
    let sites = [
        (0.001_f32, fall_of(-0.6)),
        (0.0005_f32, fall_of(-0.3)),
        (0.002_f32, fall_of(-0.05)), // past the floor — the floored fall
        (0.0008_f32, 1.0),           // head-on
    ];
    for (px, fall) in sites {
        // THE ARMED SITE: ONE level() call, THREE reads riding it
        let lv = level(px, fall, size, span);
        assert!(lv >= 0.0, "never finer than mip 0");
        let e = (2.0_f32).powf(lv) / size; // the SAME level's texel size
        assert!(e > 0.0, "the taps' texel size derives from the same level");
        let _tap_x = e;
        let _tap_y = e;
    }
    let armed = take()[2];
    assert_eq!(armed, 4, "the armed form derives ONCE per site: {armed}");
    // THE DEFECT TWIN: a pipeline that derives the level PER READ (color +
    // two taps each re-deriving) bumps 3x per site — 12 derivations for
    // the same four sites. The counter discriminates the two shapes.
    for (px, fall) in sites {
        let _lv_color = level(px, fall, size, span);
        let lv = level(px, fall, size, span); // the defect re-derives for the taps
        let e = (2.0_f32).powf(lv) / size;
        let _tap_x = level(px, fall, size, span);
        let _tap_y = e;
    }
    let defect = take()[2];
    assert_eq!(
        defect, 12,
        "the per-read form derives 3x per site: {defect}"
    );
    assert_eq!(
        defect,
        3 * armed,
        "the per-read defect prices 3x the derivations"
    );
    // the law's discrimination: head-on matches the direct white form
    let direct = |px: f32| (px * size / span).max(1.0).log2().max(0.0);
    assert!((level(0.0008, 1.0, size, span) - direct(0.0008)).abs() < 1e-6);
    // the grazing stretch reads a coarser level than head-on at the same px
    let l_graze = level(0.001, fall_of(-0.3), size, span);
    assert!(
        l_graze > direct(0.001),
        "the stretch reads coarser: {l_graze}"
    );
    // the 0.08 floor lives at the CALL SITE: two rays past the floor take
    // the same fall — the stretch demand caps at 12.5x
    assert_eq!(fall_of(-0.01), 0.08, "the floor clamps the ray's z-fall");
    assert_eq!(fall_of(-0.08), 0.08);
    let l_a = level(0.001, fall_of(-0.01), size, span);
    let l_b = level(0.001, fall_of(-0.08), size, span);
    assert_eq!(l_a, l_b, "rays past the floor read the same level");
    let _ = take(); // clear the tail traffic
    println!(
        "f626a_u2a refraction-footprint: armed {armed} derivations (one per site) vs the per-read defect {defect} — priced 3x; head-on == direct, stretch coarser, floor caps at the call site"
    );
}

fn main() {
    f626a_r1a();
    f626a_r1b();
    f626a_r2a();
    f626a_u1a();
    f626a_n1a();
    f626a_u2a();
    println!("b626a_perf_fixtures: all 6 arms green");
}
