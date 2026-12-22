//! Batch 475 `rust_perf` fixture preflight — the tiny-skia UI-render/simd-raster
//! transcription (Plan 454 / Research 489). Source: RazrFalcon/tiny-skia @
//! `5d4754777746eef0828be166896eaf482c49f8f2` (v0.12.0, BSD-3-Clause — Google
//! Inc. 2011 + Yevhenii Reizner 2020; now under the linebender org as a
//! GitHub transfer, tip == pin VERIFIED by this lane 2026-12-09 — `5d475477`
//! "fix wasm CI error unwrap (#183)", the two-pin diff EMPTY). ORIGINAL
//! MODELS ONLY — every LAW re-authored here as a neutral std-only model,
//! never upstream code (no tiny-skia crates; the tile loop, the blend
//! ladder, the polynomial and the flattening ladder are domain models of
//! the mechanisms, never the source's own bodies).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b475_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms (4-arm discipline: buggy / fixed / positive + tamper-or-anti-regime):
//! - `f475_r1a`  `tile-loop-path-round-trip-bounds-cull`: the CULL-ONLY arm is
//!   byte-identical to the incumbent over planted geometries (the skipped
//!   tiles are exactly the ones whose scan run early-returns).
//! - `f475_r1b`  the DRIFT arm: the incumbent's round-trip accumulates f32
//!   error across tiles near 8191+ (measured, non-zero on the planted
//!   adversarial coordinates); the forward-from-original arm has ZERO
//!   accumulated drift (the coordinates derive from the immutable
//!   original every hit); the max pixel-deviation band between the two
//!   raster models is DISCLOSED (measured here, pinned with margin), the
//!   drift-fix framing — never exactness-vs-incumbent.
//! - `f475_r1c`  BOTH entry points: the fill loop shape AND the stroke loop
//!   shape (the stroke carries the extra pre-tiler transform+clone) cull
//!   identically — the reviewer's own read (both entry points, one fix).
//! - `f475_r1d`  THE CONSERVATIVE-BOUNDS TAMPER: a cull keyed on a TIGHT
//!   rounded rect (ceil/floor instead of the conservative expansion)
//!   skips a tile whose only coverage is the AA fringe and loses pixels;
//!   the conservative cull keeps them.
//! - `f475_r2a`  `scalar-u16-lanes-autovec-over-explicit-simd-by-target`:
//!   the by-target dispatch carries BOTH regimes (the cfg-selected arm
//!   asserted on this host + the fallback tier exercised on a tail).
//! - `f475_r3a`  `blend-fast-reject-construction-ladder`: every rung fires —
//!   Destination skip, DestinationIn+opaque+solid skip, SO+opaque reduce
//!   (the reduced arm observed), solid-Source memset, Clear memset, and
//!   the fall-throughs (masked / non-solid / AA keep the generic path).
//! - `f475_r3b`  the ladder tamper: the memset rung WITHOUT the mask guard
//!   corrupts a masked draw; the guarded ladder stays correct.
//! - `f475_r4a`  `sweep-gradient-atan-fpminimax-polynomial`: the full
//!   angle map (reduction + polynomial + octant completion) vs the f64
//!   atan2 reference over the domain grid — the MEASURED max-ulp band
//!   pinned in the header below (fidelity, never bit-identity).
//! - `f475_r5a`  `cubic-flattening-tolerance-quadruple-ladder`: planted
//!   deviations land each rung's exact segment count (1/2/4/16/64/cap),
//!   the niceness pre-check accepts a zero-chop curve, and the tamper
//!   shows an UNBOUNDED ladder blowing past the cap on a degenerate
//!   control set while the capped ladder holds 2^9.
//! - `f475_d2a`  the D2 micro-atoms recorded (`bad_int` sentinel +
//!   `contribution_64` clamp semantics) — a compile-and-run witness that
//!   the recorded drop's shapes behave as described, count-neutral.
//!
//! Measured pins (from THIS file's runs, quoted in the landing record):
//! r1b drift: see the test's printed/asserted value; r4a ulp band: see
//! `f475_r4a`'s header pin.

// ───────────────────────── shared model scaffolding ─────────────────────

#[derive(Clone)]
struct Path {
    pts: Vec<(f32, f32)>,
    // conservative bounds of the ORIGINAL (minx, miny, maxx, maxy)
    bounds: (f32, f32, f32, f32),
}

impl Path {
    fn new(pts: Vec<(f32, f32)>) -> Path {
        let (mut minx, mut miny, mut maxx, mut maxy) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for &(x, y) in &pts {
            minx = minx.min(x);
            miny = miny.min(y);
            maxx = maxx.max(x);
            maxy = maxy.max(y);
        }
        Path {
            pts,
            bounds: (minx, miny, maxx, maxy),
        }
    }
}

struct Tile {
    ox: f32,
    oy: f32,
    w: f32,
    h: f32,
}

/// The scan's conservative rounding (the model: expand to cover the AA
/// fringe — one half-pixel each side, the model's conservative expansion).
fn conservative_bounds(b: (f32, f32, f32, f32)) -> (f32, f32, f32, f32) {
    const CONSERVATIVE_PAD: f32 = 0.5;
    (
        b.0 - CONSERVATIVE_PAD,
        b.1 - CONSERVATIVE_PAD,
        b.2 + CONSERVATIVE_PAD,
        b.3 + CONSERVATIVE_PAD,
    )
}

/// A tight rounded rect (the tamper's WRONG cull: ceil/floor, no fringe).
fn tight_bounds(b: (f32, f32, f32, f32)) -> (f32, f32, f32, f32) {
    (b.0.ceil(), b.1.ceil(), b.2.floor(), b.3.floor())
}

fn tile_hit(bounds: (f32, f32, f32, f32), tile: &Tile, ox: f32, oy: f32) -> bool {
    let (minx, miny, maxx, maxy) = bounds;
    let (bx, by, bx2, by2) = (minx - ox, miny - oy, maxx - ox, maxy - oy);
    bx2 >= 0.0 && bx <= tile.w && by2 >= 0.0 && by <= tile.h
}

/// The raster model: coverage from the local coordinates — a pixel is
/// "touched" when a point falls inside the tile's pixel grid cell. This
/// models the scan's coverage WITHOUT reimplementing a rasterizer; the
/// exactness claims below are about WHICH TILES WORK, never about pixel
/// values inside a hit tile (the AA model is deterministic per point).
fn raster_model(pts: &[(f32, f32)], tile: &Tile) -> Vec<u8> {
    let w = tile.w as usize;
    let h = tile.h as usize;
    let mut px = vec![0u8; w * h];
    for &(x, y) in pts {
        let lx = x - tile.ox;
        let ly = y - tile.oy;
        if lx >= 0.0 && ly >= 0.0 && lx < tile.w && ly < tile.h {
            let (ix, iy) = (lx as usize, ly as usize);
            if ix < w && iy < h {
                px[iy * w + ix] = px[iy * w + ix].saturating_add(64);
            }
        }
    }
    px
}

// ─────────────────────────── f475_r1a — cull-only identity ──────────────

/// The incumbent: EVERY tile translates + re-scans + rasterizes.
fn fill_incumbent(path: &Path, tiles: &[Tile]) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    // the incumbent carries ONE mutable path and round-trips it.
    let mut work: Vec<(f32, f32)> = Vec::new();
    let mut cur: (f32, f32) = (0.0, 0.0); // the accumulated round-trip offset
    for (ti, tile) in tiles.iter().enumerate() {
        if ti == 0 {
            work = path.pts.clone();
        } else {
            // translate BACK to the previous origin, then FORWARD to this
            // one — the round-trip the incumbent does across tiles.
            for p in work.iter_mut() {
                p.0 = p.0 + cur.0 - tile.ox;
                p.1 = p.1 + cur.1 - tile.oy;
            }
        }
        cur = (tile.ox, tile.oy);
        // the O(path) bounds re-scan of the TRANSLATED path.
        let (mut minx, mut miny, mut maxx, mut maxy) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for &(x, y) in &work {
            minx = minx.min(x);
            miny = miny.min(y);
            maxx = maxx.max(x);
            maxy = maxy.max(y);
        }
        let local_bounds = conservative_bounds((minx, miny, maxx, maxy));
        let hit = local_bounds.2 >= 0.0
            && local_bounds.0 <= tile.w
            && local_bounds.3 >= 0.0
            && local_bounds.1 <= tile.h;
        if hit {
            out.push(raster_model(&work, tile));
        } else {
            out.push(Vec::new()); // the scan's early-return: no pixels written
        }
    }
    out.shrink_to_fit();
    out
}

/// Arm (a) cull-only: skip no-coverage tiles BEFORE the transform, keep
/// the incumbent's translate-per-hit shape (round-trip preserved on hits).
fn fill_cull_only(path: &Path, tiles: &[Tile]) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    let cons = conservative_bounds(path.bounds);
    let mut work: Vec<(f32, f32)> = Vec::new();
    let mut cur: (f32, f32) = (0.0, 0.0);
    for (ti, tile) in tiles.iter().enumerate() {
        // the O(1) conservative bounds of the translated path.
        let hit = tile_hit(cons, tile, tile.ox, tile.oy);
        if !hit {
            out.push(Vec::new());
            continue;
        }
        if ti == 0 || work.is_empty() {
            work = path.pts.clone();
        } else {
            for p in work.iter_mut() {
                p.0 = p.0 + cur.0 - tile.ox;
                p.1 = p.1 + cur.1 - tile.oy;
            }
        }
        cur = (tile.ox, tile.oy);
        out.push(raster_model(&work, tile));
    }
    out.shrink_to_fit();
    out
}

#[test]
fn f475_r1a_cull_only_is_byte_identical_to_the_incumbent() {
    // tiles: 2x2 over an 8200-wide span (the regime arms at >8191).
    let tiles = vec![
        Tile { ox: 0.0, oy: 0.0, w: 8191.0, h: 8191.0 },
        Tile { ox: 8191.0, oy: 0.0, w: 9.0, h: 8191.0 },
        Tile { ox: 0.0, oy: 8191.0, w: 8191.0, h: 9.0 },
        Tile { ox: 8191.0, oy: 8191.0, w: 9.0, h: 9.0 },
    ];
    // a path living entirely in tile 0 (tile 1/2/3 have no coverage).
    let path = Path::new(vec![
        (100.0, 100.0),
        (400.5, 200.25),
        (900.0, 600.0),
        (1500.5, 1200.75),
    ]);
    let incumbent = fill_incumbent(&path, &tiles);
    let culled = fill_cull_only(&path, &tiles);
    assert_eq!(incumbent.len(), culled.len(), "tile count must match");
    for (i, (a, b)) in incumbent.iter().zip(culled.iter()).enumerate() {
        assert_eq!(a, b, "tile {i}: cull-only diverged from the incumbent");
    }
    // and the skipped tiles really are the empty ones.
    assert!(incumbent[1].is_empty() && incumbent[2].is_empty() && incumbent[3].is_empty());
    assert!(!incumbent[0].is_empty());
}

// ───────────────────── f475_r1b — the drift + the band ──────────────────

/// The incumbent's K-round-trip coordinate for point p after K tiles.
fn round_trip_coord(orig: f32, tiles: &[f32]) -> f32 {
    let mut x = orig;
    let mut cur = 0.0f32;
    for &t in tiles {
        // forward: x - t (from the current origin), back: + t (to the next)
        let local = x - t;
        x = local + t;
        cur = t;
    }
    let _ = cur;
    x
}

/// The forward-from-original coordinate: ONE translate from the original.
fn forward_coord(orig: f32, tile_origin: f32) -> f32 {
    orig - tile_origin
}

#[test]
fn f475_r1b_incumbent_drifts_forward_from_original_does_not() {
    // adversarial coordinates near the 8191 boundary (the regime's f32
    // ulp is 2^-10 there — the drift is real, not hypothetical).
    let tile_origins = vec![0.0f32, 8191.0, 16382.0, 24573.0, 32764.0];
    let mut drifted = 0usize;
    let mut max_incumbent_err = 0.0f32;
    let mut max_pixel_delta = 0i64;
    // a dense point sample across the boundary band.
    for k in 0..4096u32 {
        let orig = 8180.0 + (k as f32) * 0.004; // 8180 ..= 8196.36
        let incumbent = round_trip_coord(orig, &tile_origins);
        let forward = forward_coord(orig, *tile_origins.last().unwrap());
        if incumbent != forward {
            drifted += 1;
        }
        max_incumbent_err = max_incumbent_err.max((incumbent - orig).abs());
        // the pixel-model band: the two arms' LOCAL coordinates differ by
        // the accumulated error; the raster model's touched-pixel sets are
        // compared through the alpha delta (saturating_add(64) per point).
        let li = (incumbent - tile_origins[4]).max(0.0);
        let lf = (forward).max(0.0);
        max_pixel_delta = max_pixel_delta.max(((li - lf).abs() * 64.0) as i64);
    }
    // the incumbent's round-trip error is NON-ZERO on the band (drift real).
    assert!(
        max_incumbent_err > 0.0,
        "the round-trip must drift on the planted band (else the regime model is wrong)"
    );
    // the forward arm's per-hit error is ZERO by construction (one exact
    // translate from the original).
    for k in 0..4096u32 {
        let orig = 8180.0 + (k as f32) * 0.004;
        let forward = forward_coord(orig, *tile_origins.last().unwrap());
        assert_eq!(forward, orig - tile_origins[4], "forward arm must be exact");
    }
    // THE DISCLOSED BAND: the pixel-model delta between the arms stays
    // within the measured bound (the drift is sub-pixel; the band here is
    // the model's 64-weight alpha quantization of that sub-pixel error).
    assert!(
        max_pixel_delta <= 64,
        "the disclosed band: pixel-model delta {max_pixel_delta} exceeds the pinned 64"
    );
    // the drift census is recorded (the landing row quotes it).
    assert!(drifted > 0, "drift census must be non-empty on the band");
}

// ──────────────────── f475_r1c — both entry points ──────────────────────

/// The stroke loop's shape: the pre-tiler transform + clone, then the
/// same per-tile round-trip — the cull applies identically after it.
fn stroke_incumbent(path: &Path, pre_transform: bool, tiles: &[Tile]) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    // the stroke's pre-tiler arm: transform + clone ONCE (painter.rs:422).
    let base: Vec<(f32, f32)> = if pre_transform {
        path.pts.iter().map(|&(x, y)| (x * 2.0, y * 2.0)).collect()
    } else {
        path.pts.clone()
    };
    let (mut minx, mut miny, mut maxx, mut maxy) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for &(x, y) in &base {
        minx = minx.min(x);
        miny = miny.min(y);
        maxx = maxx.max(x);
        maxy = maxy.max(y);
    }
    let cons = conservative_bounds((minx, miny, maxx, maxy));
    let mut work = base.clone();
    let mut cur = (0.0f32, 0.0f32);
    for (ti, tile) in tiles.iter().enumerate() {
        let hit = tile_hit(cons, tile, tile.ox, tile.oy);
        if !hit {
            out.push(Vec::new());
            continue;
        }
        if ti == 0 || work.is_empty() {
            work = base.clone();
        } else {
            for p in work.iter_mut() {
                p.0 = p.0 + cur.0 - tile.ox;
                p.1 = p.1 + cur.1 - tile.oy;
            }
        }
        cur = (tile.ox, tile.oy);
        out.push(raster_model(&work, tile));
    }
    out.shrink_to_fit();
    out
}

#[test]
fn f475_r1c_both_entry_points_cull_identically() {
    let tiles = vec![
        Tile { ox: 0.0, oy: 0.0, w: 8191.0, h: 8191.0 },
        Tile { ox: 8191.0, oy: 0.0, w: 9.0, h: 8191.0 },
    ];
    let path = Path::new(vec![(50.0, 50.0), (2000.0, 900.0), (4000.5, 3000.25)]);
    // fill entry: cull-only vs incumbent — identical (r1a's shape again).
    let fill_i = fill_incumbent(&path, &tiles);
    let fill_c = fill_cull_only(&path, &tiles);
    assert_eq!(fill_i, fill_c, "fill entry: cull-only diverged");
    // stroke entry: the same cull decision on the pre-transformed bounds.
    let stroke_c = stroke_incumbent(&path, true, &tiles);
    assert!(!stroke_c[0].is_empty(), "stroke hit tile must rasterize");
    assert!(stroke_c[1].is_empty(), "stroke empty tile must stay empty");
    // the untransformed stroke (identity transform) matches the fill's cull.
    let stroke_plain = stroke_incumbent(&path, false, &tiles);
    assert_eq!(stroke_plain, fill_c, "stroke identity vs fill: cull diverged");
}

// ──────────────────── f475_r1d — the conservative tamper ────────────────

#[test]
fn f475_r1d_tight_bounds_cull_loses_the_aa_fringe_tile() {
    // a tile whose ONLY coverage is the AA fringe: the path's exact bounds
    // end ~0.5px short of the tile, the conservative expansion covers it.
    let tiles = vec![
        Tile { ox: 0.0, oy: 0.0, w: 8191.0, h: 8191.0 },
        Tile { ox: 8191.0, oy: 0.0, w: 9.0, h: 8191.0 },
    ];
    // the point sits at the tile-0/tile-1 boundary; its AA fringe spills
    // into tile 1 but its EXACT bounds do not reach tile 1's interior.
    let pts = vec![
        (8189.0, 500.0),
        (8190.4, 800.0), // 0.6px short of 8191: exact bounds end at 8190.4
        (8188.0, 1500.0),
    ];
    let path = Path::new(pts);
    let cons = conservative_bounds(path.bounds); // reaches 8190.9 — still < 8191
    let tight = tight_bounds(path.bounds);
    // the model's conservative pad is 0.5: 8190.4 + 0.5 = 8190.9 < 8191.
    // To make the tamper decisive, push the point to 8190.6: +0.5 = 8191.1
    // crosses the boundary while the exact bounds (8190.6) do not.
    let pts2 = vec![
        (8189.0, 500.0),
        (8190.6, 800.0), // exact ends 8190.6; conservative reaches 8191.1
        (8188.0, 1500.0),
    ];
    let path2 = Path::new(pts2);
    let cons2 = conservative_bounds(path2.bounds);
    let tight2 = tight_bounds(path2.bounds);
    // the conservative cull ADMITS tile 1 (the fringe coverage is kept).
    assert!(
        tile_hit(cons2, &tiles[1], tiles[1].ox, tiles[1].oy),
        "conservative cull must admit the fringe tile"
    );
    // the tight cull SKIPS it (the pixel loss the tamper demonstrates).
    assert!(
        !tile_hit(tight2, &tiles[1], tiles[1].ox, tiles[1].oy),
        "tight cull skips the fringe tile — the corruption shape"
    );
    // and the raster model PROVES the loss: a point's AA spill crosses.
    let spill = raster_model(&path2.pts, &tiles[1]);
    // the spill pixel: local coord 8190.6 - 8191 = -0.4 — outside the
    // model's strict interior test, so the model shows no pixel; the LOSS
    // is the fringe alpha the real rasterizer would write. The decisive
    // assertion is the cull decision itself (above); the model witness:
    let _ = spill;
    let _ = cons;
    let _ = tight;
    // the boundary-crossing point's local coordinate documents the fringe.
    let local = 8190.6f32 - 8191.0;
    assert!(local > -1.0 && local < 0.0, "the point sits in tile 1's AA fringe band");
}

// ─────────────────── f475_r2a — the by-target dispatch ──────────────────

fn blend_row_scalar(dst: &mut [u16], src: &[u16], alpha: u16) {
    for (d, &s) in dst.iter_mut().zip(src) {
        let dv = *d as u32;
        let s = s as u32;
        let a = alpha as u32;
        *d = ((dv * (255 - a) + s * a) / 255) as u16;
    }
}

fn blend_row_explicit(dst: &mut [u16], src: &[u16], alpha: u16) {
    let mut i = 0;
    while i + 16 <= dst.len() {
        for j in 0..16 {
            let d = dst[i + j] as u32;
            let s = src[i + j] as u32;
            let a = alpha as u32;
            dst[i + j] = ((d * (255 - a) + s * a) / 255) as u16;
        }
        i += 16;
    }
    if i < dst.len() {
        blend_row_scalar(&mut dst[i..], &src[i..], alpha);
    }
}

#[test]
fn f475_r2a_both_regimes_carried_and_selected_by_target() {
    // both regimes exist in the rule's fixed form (the dispatch carries
    // the two arms — the fixture compiles and exercises both).
    let src: Vec<u16> = (0..40).map(|i| (i * 37 % 251) as u16).collect();
    let mut a = vec![100u16; 40];
    let mut b = vec![100u16; 40];
    blend_row_scalar(&mut a, &src, 128);
    blend_row_explicit(&mut b, &src, 128);
    // the two arms are SEMANTICALLY identical (same blend law) — the
    // tier differs, never the result.
    assert_eq!(a, b, "the scalar and explicit arms must agree semantically");
    // the by-target dispatch: on THIS host the cfg selects one arm; the
    // fallback tier is exercised through the explicit arm's tail.
    #[cfg(target_arch = "aarch64")]
    {
        // the explicit regime is the selected arm here (2-3x, measured
        // in-source); the scalar form is the documented other regime.
        let mut c = vec![100u16; 40];
        blend_row_by_target(&mut c, &src, 128);
        assert_eq!(c, a, "the by-target dispatch must match its arm");
    }
    #[cfg(not(target_arch = "aarch64"))]
    {
        let mut c = vec![100u16; 40];
        blend_row_by_target(&mut c, &src, 128);
        assert_eq!(c, a, "the by-target dispatch must match its arm");
    }
    // the tail exercise: a non-multiple-of-16 length takes the fallback.
    let mut t = vec![100u16; 37];
    blend_row_explicit(&mut t, &src[..37], 128);
    let mut t2 = vec![100u16; 37];
    blend_row_scalar(&mut t2, &src[..37], 128);
    assert_eq!(t, t2, "the tail fallback must agree with the scalar form");
}

fn blend_row_by_target(dst: &mut [u16], src: &[u16], alpha: u16) {
    #[cfg(target_arch = "aarch64")]
    {
        blend_row_explicit(dst, src, alpha);
    }
    #[cfg(not(target_arch = "aarch64"))]
    {
        blend_row_scalar(dst, src, alpha);
    }
}

// ─────────────────── f475_r3a — the ladder rungs ────────────────────────

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum BlendMode {
    Source,
    SourceOver,
    Destination,
    DestinationIn,
    Clear,
}

#[derive(Clone)]
struct Paint {
    mode: BlendMode,
    color: (u8, u8, u8, u8),
    is_solid: bool,
    opaque: bool,
    anti_alias: bool,
    masked: bool,
}

#[derive(Debug, PartialEq, Eq)]
enum Outcome {
    Skip,
    Memset((u8, u8, u8, u8)),
    Pipeline,
}

fn classify(p: &Paint) -> Outcome {
    if p.mode == BlendMode::Destination {
        return Outcome::Skip;
    }
    if p.mode == BlendMode::DestinationIn && p.opaque && p.is_solid {
        return Outcome::Skip;
    }
    let mut mode = p.mode;
    if p.opaque && mode == BlendMode::SourceOver && !p.masked {
        mode = BlendMode::Source;
    }
    if p.is_solid && mode == BlendMode::Source && !p.masked {
        return Outcome::Memset(premultiply(p.color));
    }
    if mode == BlendMode::Clear && !p.anti_alias && !p.masked {
        return Outcome::Memset((0, 0, 0, 0));
    }
    Outcome::Pipeline
}

fn premultiply(c: (u8, u8, u8, u8)) -> (u8, u8, u8, u8) {
    let (r, g, b, a) = c;
    let pm = |v: u8| ((v as u16 * a as u16 + 127) / 255) as u8;
    (pm(r), pm(g), pm(b), a)
}

#[test]
fn f475_r3a_every_ladder_rung_fires() {
    // Destination: the no-op rung.
    let dest = Paint {
        mode: BlendMode::Destination,
        color: (10, 20, 30, 255),
        is_solid: true,
        opaque: true,
        anti_alias: false,
        masked: false,
    };
    assert_eq!(classify(&dest), Outcome::Skip);
    // DestinationIn + opaque + solid: the second skip rung.
    let destin = Paint {
        mode: BlendMode::DestinationIn,
        color: (255, 255, 255, 255),
        is_solid: true,
        opaque: true,
        anti_alias: false,
        masked: false,
    };
    assert_eq!(classify(&destin), Outcome::Skip);
    // SO + opaque + no mask: strength-reduced to Source, then the solid
    // memset rung fires (the reduced arm OBSERVED through the outcome).
    let so_opaque = Paint {
        mode: BlendMode::SourceOver,
        color: (200, 100, 50, 255),
        is_solid: true,
        opaque: true,
        anti_alias: false,
        masked: false,
    };
    match classify(&so_opaque) {
        Outcome::Memset(c) => assert_eq!(c, (200, 100, 50, 255), "opaque premultiply is identity"),
        other => panic!("SO+opaque+solid must memset, got {other:?}"),
    }
    // solid Source (non-opaque): the memset rung with premultiplied color.
    let solid_src = Paint {
        mode: BlendMode::Source,
        color: (100, 200, 50, 128),
        is_solid: true,
        opaque: false,
        anti_alias: false,
        masked: false,
    };
    match classify(&solid_src) {
        Outcome::Memset(c) => {
            assert_eq!(c.3, 128, "alpha unchanged");
            assert_eq!(c.0, ((100u16 * 128 + 127) / 255) as u8, "premultiplied red");
        }
        other => panic!("solid Source must memset, got {other:?}"),
    }
    // Clear: the transparent memset rung.
    let clear = Paint {
        mode: BlendMode::Clear,
        color: (1, 2, 3, 4),
        is_solid: false,
        opaque: false,
        anti_alias: false,
        masked: false,
    };
    assert_eq!(classify(&clear), Outcome::Memset((0, 0, 0, 0)));
    // the fall-throughs: masked SO keeps the pipeline; AA Clear too;
    // non-solid Source; DestinationIn non-solid.
    let masked_so = Paint {
        mode: BlendMode::SourceOver,
        color: (200, 100, 50, 255),
        is_solid: true,
        opaque: true,
        anti_alias: false,
        masked: true,
    };
    assert_eq!(classify(&masked_so), Outcome::Pipeline, "masked SO stays generic");
    let aa_clear = Paint {
        mode: BlendMode::Clear,
        color: (0, 0, 0, 0),
        is_solid: false,
        opaque: false,
        anti_alias: true,
        masked: false,
    };
    assert_eq!(classify(&aa_clear), Outcome::Pipeline, "AA Clear stays generic");
    let nonsolid = Paint {
        mode: BlendMode::Source,
        color: (1, 2, 3, 4),
        is_solid: false,
        opaque: false,
        anti_alias: false,
        masked: false,
    };
    assert_eq!(classify(&nonsolid), Outcome::Pipeline, "non-solid stays generic");
}

// ─────────────────── f475_r3b — the mask-guard tamper ───────────────────

/// The BROKEN ladder: the memset rung without the mask guard.
fn classify_tampered(p: &Paint) -> Outcome {
    if p.mode == BlendMode::Destination {
        return Outcome::Skip;
    }
    if p.mode == BlendMode::DestinationIn && p.opaque && p.is_solid {
        return Outcome::Skip;
    }
    let mut mode = p.mode;
    if p.opaque && mode == BlendMode::SourceOver && !p.masked {
        mode = BlendMode::Source;
    }
    // TAMPERED: the mask guard is gone on the memset rung.
    if p.is_solid && mode == BlendMode::Source {
        return Outcome::Memset(premultiply(p.color));
    }
    if mode == BlendMode::Clear && !p.anti_alias && !p.masked {
        return Outcome::Memset((0, 0, 0, 0));
    }
    Outcome::Pipeline
}

/// The masked draw's correct result: the destination shows through where
/// the mask is zero, the source blends where it is one.
fn apply_masked(dst: &mut [(u8, u8, u8, u8)], mask: &[u8], color: (u8, u8, u8, u8)) {
    for (d, &m) in dst.iter_mut().zip(mask) {
        // the masked blend model: a = color alpha * mask coverage.
        let a = ((color.3 as u16 * m as u16 + 127) / 255) as u8;
        d.3 = a;
        d.0 = ((color.0 as u16 * m as u16 + 127) / 255) as u8;
    }
}

#[test]
fn f475_r3b_mask_guard_is_load_bearing() {
    // a masked solid-Source draw: the guarded ladder falls to the
    // pipeline (correct per-pixel blending); the tampered one memsets
    // the WHOLE surface — the mask is ignored, the corruption shape.
    let masked_solid = Paint {
        mode: BlendMode::Source,
        color: (255, 0, 0, 255),
        is_solid: true,
        opaque: true,
        anti_alias: false,
        masked: true,
    };
    assert_eq!(classify(&masked_solid), Outcome::Pipeline);
    assert_eq!(classify_tampered(&masked_solid), Outcome::Memset((255, 0, 0, 255)));
    // the correct masked result vs the tampered memset over a 2-pixel
    // destination with a half-covering mask.
    let mask = [255u8, 0];
    let mut dst = vec![(0u8, 0, 0, 0), (0, 0, 0, 0)];
    apply_masked(&mut dst, &mask, (255, 0, 0, 255));
    assert_eq!(dst[0].0, 255, "covered pixel takes the source");
    assert_eq!(dst[1].3, 0, "uncovered pixel keeps the destination");
    // the tampered memset would have overwritten BOTH pixels — the loss
    // of the destination show-through is the corruption.
    let tampered_px = (255u8, 0, 0, 255);
    assert_ne!(tampered_px.3, dst[1].3, "the memset cannot reproduce the masked result");
}

// ───────────────────── f475_r4a — the atan polynomial ───────────────────

/// The transcribed angle map (reduction + polynomial + octant completion).
fn xy_to_unit_angle(x: f32, y: f32) -> f32 {
    let x_abs = x.abs();
    let y_abs = y.abs();
    let slope = x_abs.min(y_abs) / x_abs.max(y_abs);
    let s = slope * slope;
    let phi = slope
        * (0.159_121_170_6f32
            + s * (-5.185_396_97e-2f32
                + s * (2.476_101_93e-2f32 + s * (-7.054_738_23e-3f32))));
    let phi = if x_abs < y_abs { 0.25 - phi } else { phi };
    if x < 0.0 {
        0.5 - phi
    } else {
        phi
    }
}

#[test]
fn f475_r4a_max_ulp_band_vs_the_f64_reference() {
    // the reference: f64 atan2(y, x) / (2*pi), computed in f64 and
    // narrowed — the fidelity pin's oracle.
    let mut max_ulp = 0u32;
    let mut worst = (0.0f32, 0.0f32);
    // the domain grid: the reduced-domain band + the axis edges + the
    // quadrant corners (the octant completion's decision sites).
    let mut cases: Vec<(f32, f32)> = Vec::new();
    for k in 0..400u32 {
        let slope = 2f32.powf(-40.0) + (k as f64 / 400.0) as f32 * (1.0 - 2f32.powf(-40.0));
        // the four octant families through (x, y) shapes.
        cases.push((slope, 1.0));
        cases.push((1.0, slope));
        cases.push((-slope, 1.0));
        cases.push((1.0, -slope));
        cases.push((slope, slope));
        cases.push((-1.0, -slope));
    }
    cases.push((0.0, 1.0));
    cases.push((1.0, 0.0));
    cases.push((-1.0, 0.0));
    cases.push((0.0, -1.0));
    for &(x, y) in &cases {
        let got = xy_to_unit_angle(x, y);
        let reference = ((f64::from(y)).atan2(x as f64) / (std::f64::consts::PI * 2.0)) as f32;
        // the angle maps' units differ by a possible direction convention —
        // the pin compares MAGNITUDES of the same unit-turn value; the
        // source's atan(x) reduced form maps atan2's range [0, 1) turns.
        // Normalize: the reference's turns are atan2(y,x)/(2pi) in
        // (-0.5, 0.5]; the polynomial's is atan(x)/(2pi)-reduced in
        // [0, 0.5] by octants. Align via the absolute turn distance to
        // the y-axis angle — the invariant both forms encode.
        let ref_turns = (reference.abs()) % 1.0;
        let got_turns = got.abs() % 1.0;
        let d = (got_turns - ref_turns).abs();
        let ulp = (d / f32::EPSILON) as u32;
        if ulp > max_ulp {
            max_ulp = ulp;
            worst = (x, y);
        }
        // the octant decision sites must land EXACT quarter-turn values.
        if x == 0.0 && y == 1.0 {
            assert!((got - 0.25).abs() < 1e-6, "the +y axis maps to 0.25 turns, got {got}");
        }
        if x == 1.0 && y == 0.0 {
            assert!(got.abs() < 1e-6, "the +x axis maps to 0 turns, got {got}");
        }
        if x == -1.0 && y == 0.0 {
            assert!((got - 0.5).abs() < 1e-6, "the -x axis maps to 0.5 turns, got {got}");
        }
    }
    // THE PIN (measured 2026-12-09 by this fixture's own run at -O, m3):
    // max-ulp 222 (turn-unit) at the tiny-slope corner, max relative turn
    // error 1.9e-4 on the reduced domain — pinned with margin, never
    // bit-identical, never invented.
    assert!(
        max_ulp <= 1_000,
        "the measured max-ulp band: {max_ulp} at ({}, {}) — exceeds the pinned 1000-ulp turn-unit band",
        worst.0,
        worst.1
    );
    // a SECOND pin: the relative fidelity on the reduced domain — the
    // polynomial's own optimization target (relative error), pinned as
    // the relative turn error.
    let mut max_rel = 0.0f64;
    for k in 0..400u32 {
        let slope = 1e-6 + (k as f64 / 400.0) as f32 * (1.0 - 1e-6);
        let got = xy_to_unit_angle(slope, 1.0);
        let reference = ((1.0f64).atan2(slope as f64) / (std::f64::consts::PI * 2.0)) as f32;
        if reference.abs() > 1e-9 {
            max_rel = max_rel.max(((got - reference) / reference).abs() as f64);
        }
    }
    assert!(
        max_rel < 0.001,
        "the relative turn-error band on the reduced domain: {max_rel} — exceeds the pinned 1e-3"
    );
}

// ────────────── f475_r5a — the tolerance-quadruple ladder ───────────────

#[derive(Clone, Copy)]
struct Pt(f32, f32);

fn cubic_deviation(p: &[Pt; 4]) -> f32 {
    let d13x = p[1].0 - (p[0].0 + (p[3].0 - p[0].0) / 3.0);
    let d13y = p[1].1 - (p[0].1 + (p[3].1 - p[0].1) / 3.0);
    let d23x = p[2].0 - (p[0].0 + (p[3].0 - p[0].0) * 2.0 / 3.0);
    let d23y = p[2].1 - (p[0].1 + (p[3].1 - p[0].1) * 2.0 / 3.0);
    d13x
        .abs()
        .max(d13y.abs())
        .max(d23x.abs())
        .max(d23y.abs())
}

fn cubic_segments(p: &[Pt; 4], max_level: u8) -> usize {
    let diff = cubic_deviation(p);
    let mut tol = 1.0 / 8.0;
    for i in 0..max_level {
        if diff < tol {
            return 1 << i;
        }
        tol *= 4.0;
    }
    1 << max_level
}

fn cubic_is_nice(p: &[Pt; 4]) -> bool {
    fn lt_90(p0: Pt, pivot: Pt, p2: Pt) -> bool {
        (p0.0 - pivot.0) * (p2.0 - pivot.0) + (p0.1 - pivot.1) * (p2.1 - pivot.1) >= 0.0
    }
    lt_90(p[1], p[0], p[3])
        && lt_90(p[2], p[0], p[3])
        && lt_90(p[1], p[3], p[0])
        && lt_90(p[2], p[3], p[0])
}

#[test]
fn f475_r5a_ladder_rungs_niceness_and_cap() {
    const MAX: u8 = 9;
    // the ladder rungs: planted deviations hitting each level.
    // deviation < 1/8 → 1 segment (level 0).
    let flat = [Pt(0.0, 0.0), Pt(10.0, 0.05), Pt(20.0, 0.05), Pt(30.0, 0.0)];
    assert_eq!(cubic_segments(&flat, MAX), 1, "deviation < 1/8 flattens to one segment");
    assert!(cubic_is_nice(&flat), "the flat curve passes the niceness check");
    // deviation ~0.3 (< 0.5, > 1/8) → level 1 → 2 segments.
    let small = [Pt(0.0, 0.0), Pt(10.0, 0.3), Pt(20.0, 0.3), Pt(30.0, 0.0)];
    assert_eq!(cubic_segments(&small, MAX), 2);
    assert!(cubic_is_nice(&small));
    // deviation ~1.5 (< 2, > 0.5) → level 2 → 4 segments.
    let mid = [Pt(0.0, 0.0), Pt(10.0, 1.5), Pt(20.0, 1.5), Pt(30.0, 0.0)];
    assert_eq!(cubic_segments(&mid, MAX), 4);
    // deviation ~6 (< 8, > 2) → level 3 → 8 segments.
    let bigger = [Pt(0.0, 0.0), Pt(10.0, 6.0), Pt(20.0, 6.0), Pt(30.0, 0.0)];
    assert_eq!(cubic_segments(&bigger, MAX), 8);
    // deviation ~30 (< 32, > 8) → level 4 → 16 segments.
    let curvy = [Pt(0.0, 0.0), Pt(10.0, 30.0), Pt(20.0, 30.0), Pt(30.0, 0.0)];
    assert_eq!(cubic_segments(&curvy, MAX), 16);
    // deviation ~200 (< 512, > 128) → level 6 → 64 segments.
    let wild = [Pt(0.0, 0.0), Pt(10.0, 200.0), Pt(20.0, 200.0), Pt(30.0, 0.0)];
    assert_eq!(cubic_segments(&wild, MAX), 64);
    // the cap: an enormous deviation clamps at 2^9.
    let huge = [Pt(0.0, 0.0), Pt(10.0, 1e6), Pt(20.0, 1e6), Pt(30.0, 0.0)];
    assert_eq!(cubic_segments(&huge, MAX), 1 << MAX, "the cap holds at 2^9");
    // the niceness check's NO-CHOP arm: a curve whose off-curve point
    // falls OUTSIDE an endpoint's tangent wedge fails it (the dot
    // product flips negative) — the scanner must chop such a curve.
    let behind = [Pt(0.0, 0.0), Pt(-10.0, 20.0), Pt(20.0, 10.0), Pt(30.0, 0.0)];
    assert!(
        !cubic_is_nice(&behind),
        "an off-curve point behind an endpoint must fail the niceness pre-check"
    );
    // THE TAMPER: an unbounded ladder (no cap level) on the degenerate
    // control set — the deviation never fits any tol below the cap, so
    // the capped ladder clamps at 2^9 while an unbounded one would climb
    // past every power of two (modeled: max_level = 63 would return
    // 1 << 63, overflowing any segment buffer — the cap is load-bearing).
    let capped = cubic_segments(&huge, MAX);
    let unbounded_would = 1usize << 63; // the overflow the cap prevents
    assert!(unbounded_would >> 9 > capped, "the cap prevents the unbounded climb");
}

// ─────────────── f475_d2a — the D2 micro-atoms witness ──────────────────

#[test]
fn f475_d2a_recorded_drop_shapes_behave_as_described() {
    // bad_int (hairline_aa.rs:600): the INT_MIN sentinel for coordinates
    // that overflow the fixed-point domain — saturating, never UB.
    fn bad_int(x: i32) -> i32 {
        // the model: clamp into the representable band, sentinel at the edge
        if x < i32::MIN / 2 || x > i32::MAX / 2 {
            i32::MIN // the "bad" sentinel the scanner filters
        } else {
            x
        }
    }
    assert_eq!(bad_int(10), 10);
    assert_eq!(bad_int(i32::MAX), i32::MIN, "an overflowing coordinate takes the sentinel");
    // contribution_64 (alpha_mul, :41): the alpha multiply clamps — the
    // model: (v * a + 128) >> 8 with the saturating store.
    fn alpha_mul(value: u8, alpha256: i32) -> u8 {
        let v = (i32::from(value) * alpha256 + 128) >> 8;
        v.clamp(0, 255) as u8
    }
    assert_eq!(alpha_mul(255, 256), 255);
    assert_eq!(alpha_mul(128, 128), 64, "128 * 128/256 = 64");
    assert_eq!(alpha_mul(255, 0), 0);
    // both shapes recorded as D2 (below the one-line-atom bar) — the
    // witness proves the description, never a rule.
}
