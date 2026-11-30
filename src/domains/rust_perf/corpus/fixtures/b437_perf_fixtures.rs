//! Batch 437 rust_perf fixture preflight — `per-group-reciprocal-scale-fold`
//! (Plan 421 / Research 463; ml-explore/mlx @ 9cb7f69b, MIT — the CPU
//! fp_quantize_dequantize rewrite, mlx/backend/cpu/quantized.cpp:1251-1253;
//! the c69303b0 form divided per element at :1134).
//!
//! ORIGINAL plain-Rust reproduction — zero repo source pasted. What the
//! fixtures pin is the Pareto surface the rule prices: the speed side is
//! the bench cell; THIS file pins the fidelity side — where the folded
//! reciprocal is bit-identical to the per-element divide, where it is not
//! (<= 1 ulp in f32), and that a downstream NARROWING quantizer can turn
//! that ulp into a different CODE (the lossy-regime condition).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b437_perf_fixtures.rs`
//! at debug AND -O.
//!
//! Arms:
//! - F1 the zero-scale guard: an all-zero group yields 0.0 in BOTH arms,
//!   never NaN/inf (the guard is hoisted with the reciprocal).
//! - F2 power-of-two scales: the reciprocal is exact, the arms are
//!   bit-identical.
//! - F3 general scales: the arms disagree on a measured fraction of
//!   elements, never by more than 1 ulp.
//! - F4 the lossy regime: an exact tie under division (3.75 / 3 = 1.25,
//!   the midpoint of the e2m1 grid's 1.0 and 1.5) is NOT a tie under the
//!   folded reciprocal (3.75 * RN(1/3) > 1.25) — the e2m1 code flips; the
//!   random-data flip rate is measured and bounded.

/// The per-element divide (the c69303b0 form): zero check + fdiv each.
fn scale_divide(w: &[f32], scales: &[f32], g: usize, out: &mut Vec<f32>) {
    out.clear();
    for (grp, &s) in w.chunks(g).zip(scales) {
        for &x in grp {
            out.push(if s == 0.0 { 0.0 } else { x / s });
        }
    }
}

/// The fold: the zero guard hoisted to ONE branch per group, one
/// reciprocal per group, a multiply per element.
fn scale_fold(w: &[f32], scales: &[f32], g: usize, out: &mut Vec<f32>) {
    out.clear();
    for (grp, &s) in w.chunks(g).zip(scales) {
        if s == 0.0 {
            out.extend(std::iter::repeat(0.0).take(grp.len()));
            continue;
        }
        let inv = 1.0 / s;
        for &x in grp {
            out.push(x * inv);
        }
    }
}

/// The source's literal shape: the guard folded INTO the reciprocal
/// (`inv = s == 0 ? 0 : 1 / s`), so a zero group multiplies by 0.0.
fn scale_fold_guard_in_inv(w: &[f32], scales: &[f32], g: usize, out: &mut Vec<f32>) {
    out.clear();
    for (grp, &s) in w.chunks(g).zip(scales) {
        let inv = if s == 0.0 { 0.0 } else { 1.0 / s };
        for &x in grp {
            out.push(x * inv);
        }
    }
}

/// Nearest e2m1 magnitude code (grid 0, .5, 1, 1.5, 2, 3, 4, 6), ties to
/// the even code — the narrowing step a quantizer runs after the scale.
fn e2m1_code(v: f32) -> u8 {
    const GRID: [f32; 8] = [0.0, 0.5, 1.0, 1.5, 2.0, 3.0, 4.0, 6.0];
    let a = v.abs().min(6.0);
    let mut best = 0usize;
    for i in 1..8 {
        let d_new = (a - GRID[i]).abs();
        let d_best = (a - GRID[best]).abs();
        if d_new < d_best || (d_new == d_best && i % 2 == 0) {
            best = i;
        }
    }
    best as u8
}

fn ulp_diff(a: f32, b: f32) -> u32 {
    (a.to_bits() as i64 - b.to_bits() as i64).unsigned_abs() as u32
}

struct Xs(u64);
impl Xs {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }
}

fn make(n_groups: usize, g: usize, seed: u64, pow2: bool) -> (Vec<f32>, Vec<f32>) {
    let mut xs = Xs(seed | 1);
    let w: Vec<f32> = (0..n_groups * g).map(|_| xs.unit() * 12.0 - 6.0).collect();
    let scales: Vec<f32> = (0..n_groups)
        .map(|i| {
            if i % 64 == 63 {
                0.0
            } else if pow2 {
                2f32.powi((xs.next() % 8) as i32 - 3)
            } else {
                0.05 + xs.unit() * 3.0
            }
        })
        .collect();
    (w, scales)
}

const G: usize = 32;

#[test]
fn f1_zero_scale_group_is_positive_zero_never_nan() {
    let w: Vec<f32> = (0..G)
        .map(|i| if i % 2 == 0 { 1.5 } else { -1.5 })
        .collect();
    let (mut a, mut b, mut c) = (Vec::new(), Vec::new(), Vec::new());
    scale_divide(&w, &[0.0], G, &mut a);
    scale_fold(&w, &[0.0], G, &mut b);
    for (x, y) in a.iter().zip(&b) {
        assert_eq!(x.to_bits(), 0);
        assert_eq!(y.to_bits(), 0); // +0.0, bit-identical to the divide arm
    }
    // the unguarded fold would poison the group
    assert!((1.5f32 * (1.0 / 0.0f32)).is_infinite());
    // the guard folded INTO the reciprocal leaks the sign of zero: a
    // negative weight in a zero group becomes -0.0 (a sign-bit code in a
    // sign-magnitude narrow format), where the divide arm wrote +0.0
    scale_fold_guard_in_inv(&w, &[0.0], G, &mut c);
    let neg_zero = c.iter().filter(|v| v.to_bits() == 0x8000_0000).count();
    assert_eq!(neg_zero, G / 2);
}

#[test]
fn f2_power_of_two_scales_bit_identical() {
    let (w, s) = make(512, G, 11, true);
    let (mut a, mut b) = (Vec::new(), Vec::new());
    scale_divide(&w, &s, G, &mut a);
    scale_fold(&w, &s, G, &mut b);
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(&b) {
        assert_eq!(x.to_bits(), y.to_bits());
    }
}

#[test]
fn f3_general_scales_differ_by_at_most_one_ulp() {
    let (w, s) = make(4096, G, 5, false);
    let (mut a, mut b) = (Vec::new(), Vec::new());
    scale_divide(&w, &s, G, &mut a);
    scale_fold(&w, &s, G, &mut b);
    let mut differ = 0usize;
    for (x, y) in a.iter().zip(&b) {
        let d = ulp_diff(*x, *y);
        assert!(d <= 1, "{x} vs {y}: {d} ulp");
        differ += usize::from(d != 0);
    }
    let frac = differ as f64 / a.len() as f64;
    // the fold is NOT bit-identical in general — a measured, bounded share
    assert!(frac > 0.01 && frac < 0.5, "differ fraction {frac}");
}

#[test]
fn f4_lossy_regime_code_flip_at_an_exact_tie() {
    // s = 1.19921875, x = 1.75 * s (exact): x / s = 1.75 exactly, the e2m1
    // midpoint of 1.5 (code 3) and 2.0 (code 4) — ties-to-even picks 4;
    // the folded reciprocal lands one ulp BELOW the tie and picks 3.
    let s = 1.199_218_75f32;
    let x = 1.75f32 * s;
    assert_eq!(f64::from(x), 1.75 * f64::from(s)); // the product is exact
    let div = x / s;
    let fold = x * (1.0 / s);
    assert_eq!(div, 1.75);
    assert!(fold < 1.75, "{fold}");
    assert_eq!(e2m1_code(div), 4);
    assert_eq!(e2m1_code(fold), 3); // the code FLIPS under the fold
}

#[test]
fn f4_random_data_flip_rate_is_small_but_nonzero_on_ties() {
    // random data almost never lands ON a grid midpoint: flips are rare
    let (w, s) = make(4096, G, 23, false);
    let (mut a, mut b) = (Vec::new(), Vec::new());
    scale_divide(&w, &s, G, &mut a);
    scale_fold(&w, &s, G, &mut b);
    let flips = a
        .iter()
        .zip(&b)
        .filter(|(x, y)| e2m1_code(**x) != e2m1_code(**y))
        .count();
    let rate = flips as f64 / a.len() as f64;
    assert!(rate < 1e-3, "random flip rate {rate}");
    // tie-seeded data (values on the midpoints, the max-abs scale chosen so
    // ties are exact under division) flips on a large share
    let mut tie_flips = 0usize;
    let mut ties = 0usize;
    for k in 1..2000u32 {
        let s = 1.0 + k as f32 / 512.0; // varied, mostly non-pow2 scales
        for mid in [0.25f32, 0.75, 1.25, 1.75, 2.5, 3.5, 5.0] {
            let x = mid * s;
            if x / s != mid {
                continue; // the product rounded: not an exact tie
            }
            ties += 1;
            if e2m1_code(x / s) != e2m1_code(x * (1.0 / s)) {
                tie_flips += 1;
            }
        }
    }
    assert!(ties > 1000, "{ties}");
    assert!(tie_flips > 0, "no flip among {ties} exact ties");
}
