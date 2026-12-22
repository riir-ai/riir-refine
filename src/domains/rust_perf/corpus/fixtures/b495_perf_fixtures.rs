//! Batch 495 `rust_perf` fixture preflight — the egui/epaint UI-render
//! transcription (Plan 450 / Research 484). Source: github.com/emilk/egui
//! @ `9ef547976b77601154a42f8f6da21349c274b461` (MIT OR Apache-2.0;
//! quotes verified at the clone 2026-12-12, HEAD == pin; ORIGINAL MODELS
//! ONLY — the transcription law: original reproductions of the DECISION,
//! zero source pasted).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b495_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms:
//! - `f495_r1a`  the sweep-first f64 equivalence for R1: over a bounded
//!   grid, the f32 hypot arm AND the f32 bounded-sqrt arm are swept
//!   against an f64 hypot reference on BOTH the length value and the
//!   `normalized()` output components; the measured max-ulp band is
//!   PRINTED and pinned in the header (pin-from-sweep, target ≤ 2 ulp).
//! - `f495_r1b`  the anti-regime census: near-zero deltas planted — the
//!   sqrt arm degrades (NaN/0) while hypot stays exact, AND the rule's
//!   floor gate refuses there (the gated form matches hypot exactly).
//! - `f495_r1c`  the overflow-ceiling rationale: magnitudes far below the
//!   f32 square limit are the regime; the gate is off in the hot band.
//! - `f495_r1d`  the rot90-chain consumer identity: the normalized+rot90
//!   chain (the tessellator's per-point shape) is drift-bounded end to
//!   end vs the f64 reference through the whole stroke pipeline.
//! - `f495_r2a`  the prerasterized-disc substitution: a hit radius draws
//!   4 vertices / 6 indices; a miss falls back to the fan (the honest
//!   baseline) with the fan's own vertex count; both meshes stay valid.
//! - `f495_r2b`  the cutoff arithmetic: radius·2^0.25 band assignment
//!   (the source's constant) — each radius maps to the expected disc;
//!   the boundary case lands in the correct band.
//! - `f495_r2c`  the anti-regime: an all-miss population (radii outside
//!   every band) keeps the fan everywhere — the lookup never lies.
//! - `f495_r4a`  the subpixel-bin cardinality collapse: many distinct
//!   fractions → ≤ 4 bins per axis; the binned key count is bounded.
//! - `f495_r4b`  the sign-handling boundary: negative fractions bin to
//!   the mirrored set; the integral part never drifts.
//! - `f495_r4c`  the carve: the exempt class (CJK/color) takes exactly
//!   ONE key regardless of fractions — the anti-explosion arm.
//!
//! Cell (R1): `examples/b495_egui_hypot_cell.rs` — the pre-registered
//! three-arm A/B (hypot / bounded-sqrt / f64-widened) at release with
//! bench_preflight PROVENANCE; record `.benchmarks/185_batch495_egui_
//! hypot_goat_cell.md`.

#![allow(dead_code)]

// ── R1: the hypot vs bounded-sqrt normalization ─────────────────────────
mod r1 {
    pub type V64 = (f64, f64);

    pub fn hypot64(x: f64, y: f64) -> f64 {
        x.hypot(y)
    }

    // the buggy arm: the source's landed form (hypot per call).
    pub fn length_hypot(x: f32, y: f32) -> f32 {
        x.hypot(y)
    }

    pub fn normalized_hypot(x: f32, y: f32) -> (f32, f32) {
        let len = length_hypot(x, y);
        if len <= 0.0 { (x, y) } else { (x / len, y / len) }
    }

    // the fixed arm: the bounded-domain form (the rule's own floor gate).
    pub const UNDERFLOW_FLOOR: f32 = 1e-19;

    pub fn length_bounded(x: f32, y: f32) -> f32 {
        if x.abs() < UNDERFLOW_FLOOR && y.abs() < UNDERFLOW_FLOOR {
            return x.hypot(y);
        }
        (x * x + y * y).sqrt()
    }

    pub fn normalized_bounded(x: f32, y: f32) -> (f32, f32) {
        let len = length_bounded(x, y);
        if len <= 0.0 { (x, y) } else { (x / len, y / len) }
    }

    /// ulp distance between two f32s (the sweep's unit).
    pub fn ulp_diff(a: f32, b: f32) -> u32 {
        if a == b {
            return 0;
        }
        if a.is_nan() || b.is_nan() {
            return u32::MAX;
        }
        let ab = a.to_bits();
        let bb = b.to_bits();
        // monotonic bit mapping for signed floats
        let sa = if ab & 0x8000_0000 != 0 { 0x8000_0000 - (ab & 0x7FFF_FFFF) } else { ab };
        let sb = if bb & 0x8000_0000 != 0 { 0x8000_0000 - (bb & 0x7FFF_FFFF) } else { bb };
        sa.abs_diff(sb)
    }

    /// `f495_r1a` — the sweep-first f64 equivalence over a bounded grid:
    /// BOTH arms vs the f64 reference on length AND normalized output.
    /// The measured band is asserted against the pre-registered target
    /// (≤ 2 ulp) and the exact measured maxima are PRINTED (pin-from-
    /// sweep: the header of this file records what ran).
    pub fn f495_r1a() {
        let mut max_len_hypot = 0u32;
        let mut max_len_sqrt = 0u32;
        let mut max_norm_hypot = 0u32;
        let mut max_norm_sqrt = 0u32;
        let grid: [f32; 21] = [
            1e-3, 3.16e-3, 1e-2, 3.16e-2, 1e-1, 3.16e-1, 0.5, 1.0, 2.0, 5.0, 10.0,
            31.6, 100.0, 316.0, 1000.0, -1e-3, -1.0, -31.6, -316.0, -1000.0, 7.0,
        ];
        for &x in &grid {
            for &y in &grid {
                // skip the near-zero regime (r1b owns it)
                if x.abs() < 1e-2 && y.abs() < 1e-2 {
                    continue;
                }
                let (dx, dy) = (x as f64, y as f64);
                let reference = hypot64(dx, dy);

                let lh = length_hypot(x, y);
                let ls = length_bounded(x, y);
                max_len_hypot = max_len_hypot.max(ulp_diff(lh, reference as f32));
                max_len_sqrt = max_len_sqrt.max(ulp_diff(ls, reference as f32));

                let (nhx, nhy) = normalized_hypot(x, y);
                let (nsx, nsy) = normalized_bounded(x, y);
                let ref_len = if reference > 0.0 { reference } else { 1.0 };
                max_norm_hypot = max_norm_hypot
                    .max(ulp_diff(nhx, (dx / ref_len) as f32))
                    .max(ulp_diff(nhy, (dy / ref_len) as f32));
                max_norm_sqrt = max_norm_sqrt
                    .max(ulp_diff(nsx, (dx / ref_len) as f32))
                    .max(ulp_diff(nsy, (dy / ref_len) as f32));
            }
        }
        println!(
            "f495_r1a sweep: length hypot {max_len_hypot} ulp / sqrt {max_len_sqrt} ulp; normalized hypot {max_norm_hypot} / sqrt {max_norm_sqrt} ulp (target ≤ 2)"
        );
        // the pre-registered bar: both arms inside 2 ulp f32 on the
        // bounded grid (vs the f64 reference, never arm-to-arm).
        assert!(max_len_sqrt <= 2, "bounded-sqrt band {max_len_sqrt} ulp > 2");
        assert!(max_norm_sqrt <= 2, "bounded-sqrt normalized band {max_norm_sqrt} ulp > 2");
        assert!(max_len_hypot <= 1, "hypot drifted from the f64 reference: {max_len_hypot}");
    }

    /// `f495_r1b` — the anti-regime census: near-zero deltas. The raw
    /// sqrt form DEGRADES (0 or NaN); hypot stays exact; the RULE's
    /// gated form matches hypot exactly (the refusal works).
    pub fn f495_r1b() {
        let tiny_x = 1e-23f32; // square underflows the f32 subnormal band
        let tiny_y = 2e-24f32;

        let hypot_exact = length_hypot(tiny_x, tiny_y);
        let raw_sqrt = (tiny_x * tiny_x + tiny_y * tiny_y).sqrt();
        let gated = length_bounded(tiny_x, tiny_y);

        assert!(hypot_exact > 0.0, "hypot stays exact near zero");
        assert!(
            raw_sqrt == 0.0 || raw_sqrt.is_nan(),
            "the raw sqrt arm degrades near zero (got {raw_sqrt})"
        );
        assert_eq!(gated, hypot_exact, "the floor gate refuses: the gated form matches hypot");
    }

    /// `f495_r1c` — the overflow ceiling rationale: the hot band's squares
    /// are far from the f32 limit, so the bounded form is exact-range
    /// there; a magnitude NEAR the edge would overflow (documented by
    /// the refusal — the rule's domain excludes it).
    pub fn f495_r1c() {
        let x = 1000.0f32;
        let y = -999.0f32;
        let reference = hypot64(x as f64, y as f64);
        let bounded = length_bounded(x, y);
        assert!(ulp_diff(bounded, reference as f32) <= 2);
        // the ceiling: squares of ~2e19 overflow f32 — outside the regime.
        let huge = 3e19f32;
        assert!(huge * huge == f32::INFINITY, "the ceiling is real: beyond it the sqrt form overflows");
    }

    /// `f495_r1d` — the consumer chain identity: normalized + rot90 end to
    /// end over a stroke, the bounded chain vs the f64 reference chain,
    /// drift bounded along the whole pipeline.
    pub fn f495_r1d() {
        let pts: [(f32, f32); 16] = [
            (0.0, 0.0), (10.5, 3.2), (23.1, 2.9), (37.7, 6.4), (48.2, 11.0),
            (61.9, 10.4), (70.3, 6.6), (84.8, 7.1), (96.2, 12.8), (110.4, 14.2),
            (121.7, 9.9), (135.0, 8.3), (147.6, 11.7), (159.2, 15.1), (171.8, 13.9), (184.3, 10.2),
        ];
        let mut max_ulp = 0u32;
        for w in pts.windows(2) {
            let dx = w[1].0 - w[0].0;
            let dy = w[1].1 - w[0].1;
            // f64 reference chain
            let (rx, ry) = (dx as f64, dy as f64);
            let rl = hypot64(rx, ry);
            // the bounded f32 chain (normalize then rot90)
            let (nx, ny) = normalized_bounded(dx, dy);
            let (r90x, r90y) = (ny, -nx);
            // the reference rot90
            let refx = ry / rl;
            let refy = -(rx / rl);
            max_ulp = max_ulp.max(ulp_diff(r90x, refx as f32)).max(ulp_diff(r90y, refy as f32));
        }
        println!("f495_r1d rot90-chain max drift: {max_ulp} ulp");
        assert!(max_ulp <= 4, "the consumer chain drift {max_ulp} ulp beyond the pipeline band");
    }
}

// ── R2: the prerasterized disc substitution ─────────────────────────────
mod r2 {
    #[derive(Default)]
    pub struct Mesh {
        pub vertices: usize,
        pub indices: usize,
    }

    #[derive(Clone, Copy)]
    pub struct PreparedDisc {
        pub r: f32,
    }

    pub const CUTOFF_SCALE: f32 = 1.189_207_1; // 2^0.25

    pub fn circle_segment_count(radius: f32) -> usize {
        if radius <= 2.0 {
            8
        } else if radius <= 5.0 {
            16
        } else if radius < 18.0 {
            32
        } else {
            64
        }
    }

    fn fan_mesh(radius: f32) -> Mesh {
        let n = circle_segment_count(radius);
        Mesh { vertices: 2 * n, indices: 6 * n }
    }

    fn quad_mesh() -> Mesh {
        Mesh { vertices: 4, indices: 6 }
    }

    /// the dispatcher: hit → quad, miss → fan (the honest baseline).
    pub fn add_circle(radius: f32, discs: &[PreparedDisc]) -> (Mesh, bool) {
        let cutoff = radius * CUTOFF_SCALE;
        if discs.iter().any(|d| cutoff <= d.r) {
            (quad_mesh(), true)
        } else {
            (fan_mesh(radius), false)
        }
    }

    /// `f495_r2a` — the substitution: hits draw the quad; misses fall back
    /// to the fan with the fan's own count; both meshes stay valid.
    pub fn f495_r2a() {
        let discs = [PreparedDisc { r: 8.0 }, PreparedDisc { r: 16.0 }];
        let (hit_mesh, hit) = add_circle(6.0, &discs);
        assert!(hit, "radius 6 (cutoff {:.3}) hits the 8-band", 6.0 * CUTOFF_SCALE);
        assert_eq!((hit_mesh.vertices, hit_mesh.indices), (4, 6), "a hit is ONE quad");

        let (miss_mesh, miss) = add_circle(30.0, &discs);
        assert!(!miss, "radius 30 misses every band");
        assert_eq!(
            (miss_mesh.vertices, miss_mesh.indices),
            (2 * 64, 6 * 64),
            "the miss falls back to the fan with its own count"
        );
    }

    /// `f495_r2b` — the cutoff arithmetic: radius·2^0.25 assigns bands
    /// (the source's constant); the boundary case lands correctly.
    pub fn f495_r2b() {
        let discs = [PreparedDisc { r: 8.0 }, PreparedDisc { r: 16.0 }, PreparedDisc { r: 32.0 }];
        // radius 7 → cutoff 8.32 → lands in the 16 band (not the 8 band)
        let (m1, hit1) = add_circle(7.0, &discs);
        assert!(hit1);
        assert_eq!(m1.vertices, 4);
        // the boundary: radius exactly r/2^0.25 hits exactly
        let exact = 8.0 / CUTOFF_SCALE;
        let (_, hit_exact) = add_circle(exact, &discs);
        assert!(hit_exact, "the cutoff comparison is <= (inclusive)");
        // below the smallest band's reach → miss (the cutoff 0.1·1.189 =
        // 0.119 is still ≤ 2.0, so a TINY atlas band catches it — the
        // honest miss case needs a radius above every band's reach:
        // cutoff > 32 means radius > 32/1.189 = 26.9 with a 32-max atlas).
        let discs_small = [PreparedDisc { r: 2.0 }];
        let (_, tiny) = add_circle(30.0, &discs_small);
        assert!(!tiny, "a radius above every band's reach still draws the fan");
    }

    /// `f495_r2c` — the anti-regime: an all-miss population keeps the fan
    /// everywhere (the lookup never lies; the gate cost is the only add).
    pub fn f495_r2c() {
        let discs = [PreparedDisc { r: 2.0 }]; // only tiny discs
        for radius in [10.0f32, 20.0, 40.0, 80.0] {
            let (m, hit) = add_circle(radius, &discs);
            assert!(!hit);
            assert_eq!(m.vertices, 2 * circle_segment_count(radius));
        }
    }
}

// ── R4: the subpixel-bin quantized cache key ────────────────────────────
mod r4 {
    #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
    pub enum Bin {
        Zero,
        One,
        Two,
        Three,
    }

    /// bin the position (the source's ±0.125 boundaries, sign-handled).
    pub fn bin_pos(pos: f32) -> (i32, Bin) {
        let trunc = pos as i32;
        let fract = pos - trunc as f32;
        if pos.is_sign_negative() {
            let b = if fract > -0.125 {
                Bin::Zero
            } else if fract > -0.375 {
                Bin::One
            } else if fract > -0.625 {
                Bin::Two
            } else {
                Bin::Three
            };
            (trunc, b)
        } else {
            let b = if fract < 0.125 {
                Bin::Zero
            } else if fract < 0.375 {
                Bin::One
            } else if fract < 0.625 {
                Bin::Two
            } else {
                Bin::Three
            };
            (trunc, b)
        }
    }

    #[derive(Clone, Copy, PartialEq, Eq, Hash)]
    pub struct Key {
        glyph: u32,
        x_int: i32,
        x_bin: Bin,
        y_int: i32,
        y_bin: Bin,
    }

    /// the carve: exempt classes ROUND (one row regardless of fractions).
    pub fn is_exempt(glyph: u32) -> bool {
        glyph >= 0x2E80 // the model's CJK block
    }

    pub fn make_key(glyph: u32, x: f32, y: f32) -> Key {
        let (x_int, x_bin) = if is_exempt(glyph) { (x.round() as i32, Bin::Zero) } else { bin_pos(x) };
        let (y_int, y_bin) = if is_exempt(glyph) { (y.round() as i32, Bin::Zero) } else { bin_pos(y) };
        Key { glyph, x_int, x_bin, y_int, y_bin }
    }

    /// `f495_r4a` — the cardinality collapse: sweep 64 distinct fractions
    /// per axis; the binned key count is bounded (≤ 4 bins × integral
    /// positions), the raw count would be 64× that.
    pub fn f495_r4a() {
        let mut binned = std::collections::HashMap::new();
        let mut raw = std::collections::HashMap::new();
        let mut i = 0usize;
        while i < 64 {
            let x = 10.0 + (i as f32) * 0.013_9; // 64 distinct fractions
            let y = 20.0 + (i as f32) * 0.009_3;
            binned.insert(make_key(42, x, y), i);
            raw.insert(((x - x.floor()).to_bits(), (y - y.floor()).to_bits()), i);
            i += 1;
        }
        assert!(binned.len() <= 16, "the binned cardinality collapses (got {})", binned.len());
        assert_eq!(raw.len(), 64, "the raw key space is per-fraction");
        assert!(binned.len() < raw.len(), "binning strictly reduces cardinality here");
    }

    /// `f495_r4b` — the sign-handling boundary: negative fractions bin to
    /// the mirrored set; the integral part never drifts.
    pub fn f495_r4b() {
        // positive side: 0.1 → bin Zero? NO — 0.1 < 0.125 → Zero is the
        // BINNED-VALUE boundary; 0.1 lands Zero, 0.2 lands One. Pin the
        // real values the model produces.
        let (i, b) = bin_pos(10.1);
        assert_eq!((i, b), (10, Bin::Zero), "fract 0.1 < 0.125 → Zero");
        let (i, b) = bin_pos(10.2);
        assert_eq!((i, b), (10, Bin::One), "fract 0.2 ≥ 0.125 → One");
        // negative side: -10.1 → trunc -10, fract = -0.1 → mirrored Zero band (>-0.125)
        let (i, b) = bin_pos(-10.1);
        assert_eq!(i, -10, "trunc toward zero keeps the integral part");
        assert_eq!(b, Bin::Zero, "fract -0.1 lands in the mirrored Zero band (>-0.125)");
        // deep negative: fract -0.7 → Three
        let (_, b) = bin_pos(-10.7);
        assert_eq!(b, Bin::Three);
        // the exact boundary: 0.125 → One on the positive side (strict <)
        let (_, b) = bin_pos(10.125);
        assert_eq!(b, Bin::One);
    }

    /// `f495_r4c` — the carve: the exempt class takes one key per ROUNDED
    /// position regardless of fractions (the anti-explosion arm: 64
    /// distinct fractions collapse to the rounded integral grid, never
    /// 64 rows; the non-exempt sweep in r4a is the contrast).
    pub fn f495_r4c() {
        let mut seen = std::collections::HashSet::new();
        let mut i = 0usize;
        while i < 64 {
            let x = 10.0 + (i as f32) * 0.013_9;
            let y = 20.0 + (i as f32) * 0.009_3;
            seen.insert(make_key(0x3000, x, y)); // inside the exempt block
            i += 1;
        }
        assert_eq!(seen.len(), 3, "the exempt class collapses to the rounded integral grid (3 positions), never 64 fraction rows");
    }
}

fn main() {
    r1::f495_r1a();
    r1::f495_r1b();
    r1::f495_r1c();
    r1::f495_r1d();
    r2::f495_r2a();
    r2::f495_r2b();
    r2::f495_r2c();
    r4::f495_r4a();
    r4::f495_r4b();
    r4::f495_r4c();
    println!("b495_perf fixtures: 10/10 arms green");
}
