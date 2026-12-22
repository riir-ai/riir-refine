//! Batch 528 fixtures — standalone debug AND -O verified (`rustc --edition 2021 --test`,
//! the `goat_g1` header discipline). One rule (the `DET_I32` lead, Plan 525): R1 the f32
//! order-dependence repro + the fixed-point order-independence walk (all 8! orders),
//! the typed-grid cost arm, the mode-1 silent clip, the ±2^31 split clamp with no
//! clamp flag, the hover-skip loud-signal guard, and the refusal naming arm.
//! 8 checks (2 defect-side + 6 fixed-side), one per falsifier in Research 525.

#![allow(dead_code)]

// ==================== the DEFECT shape (the corpus ref arm) ====================

fn f32_scatter_in_order(order: &[usize], addends: &[f32]) -> f32 {
    let mut acc = 0.0f32;
    for &i in order {
        acc += addends[i];
    }
    acc
}

fn f32_scatter_with_hover(order: &[usize], addends: &[f32], hover: usize) -> f32 {
    let mut acc = 0.0f32;
    for &i in order {
        acc += if i == hover { f32::NAN } else { addends[i] };
    }
    acc
}

// ==================== the FIXED shape (the corpus opt arm) ====================

const GRID18: f32 = 262_144.0; // 2^18 (mode 1, Q13.18)
const GRID22: f32 = 4_194_304.0; // 2^22 (modes 2/5, Q9.22)

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum DetMode {
    One,
    Two,
    Five,
}

#[derive(Default)]
struct Ovf {
    flag: u32,
    row_bit: bool,
    hi: i64,
    log: Vec<(usize, i32)>,
    hover_signal: bool,
}

fn rint(v: f32) -> f32 {
    v.round_ties_even() // Metal rint: round half to even
}

fn det_add(acc: &mut i32, ovf: &mut Ovf, v: f32, hover: bool, mode: DetMode) {
    if hover {
        if mode == DetMode::Five {
            ovf.hover_signal = true;
        }
        return;
    }
    if mode == DetMode::One {
        let clipped = v.clamp(-1023.99, 1023.99);
        *acc += rint(clipped * GRID18) as i32;
        return;
    }
    if v.abs() < 32.0 {
        *acc += rint(v * GRID22) as i32;
        return;
    }
    let fc = v.clamp(-2_147_483_648.0, 2_147_483_648.0);
    let hi = (fc * 0.031_25).trunc() as i64;
    let lo = rint((fc - hi as f32 * 32.0) * GRID22) as i32;
    *acc += lo;
    if mode == DetMode::Two {
        ovf.hi += hi;
        ovf.flag |= 1;
        ovf.row_bit = true;
    } else {
        ovf.log.push((0usize, hi as i32));
    }
}

fn finalize(acc: i32, ovf: &Ovf, mode: DetMode) -> f32 {
    let mut f = acc as f32 / GRID22;
    if mode == DetMode::One {
        return acc as f32 / GRID18;
    }
    match mode {
        DetMode::Two if ovf.row_bit => f = ovf.hi as f32 * 32.0 + f,
        DetMode::Five => {
            let hi_sum: i64 = ovf.log.iter().map(|&(_, h)| h as i64).sum();
            f = hi_sum as f32 * 32.0 + f;
        }
        _ => {}
    }
    f
}

fn det_request(config_topk: usize, mode: DetMode) -> Result<(), String> {
    let limit = match mode {
        DetMode::One => 8,
        DetMode::Two | DetMode::Five => 15,
    };
    if config_topk > limit {
        return Err(format!(
            "invalid TNX_MOE_S2_DET_I32 config (topk {config_topk} > limit {limit})"
        ));
    }
    Ok(())
}

fn permute_order_independence(
    depth: usize,
    perm: &mut Vec<usize>,
    used: &mut Vec<bool>,
    addends: &[f32],
    first: &mut Option<(i32, f32)>,
) {
    let n = addends.len();
    if depth == n {
        let mut acc = 0i32;
        let mut ovf = Ovf::default();
        for &i in perm.iter() {
            det_add(&mut acc, &mut ovf, addends[i], false, DetMode::Two);
        }
        let f = finalize(acc, &ovf, DetMode::Two);
        match *first {
            None => *first = Some((acc, f)),
            Some((a0, f0)) => {
                assert_eq!(acc, a0, "int32 sum moved with order");
                assert_eq!(f.to_bits(), f0.to_bits(), "final bits moved with order");
            }
        }
        return;
    }
    for i in 0..n {
        if !used[i] {
            used[i] = true;
            perm.push(i);
            permute_order_independence(depth + 1, perm, used, addends, first);
            perm.pop();
            used[i] = false;
        }
    }
}

// ==================== the checks ====================

#[test]
fn r1_f32_order_changes_the_bits() {
    let addends = [1.0e8f32, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0];
    let a = f32_scatter_in_order(&[0, 1, 2, 3, 4, 5, 6, 7], &addends);
    let b = f32_scatter_in_order(&[7, 6, 5, 4, 3, 2, 1, 0], &addends);
    assert_ne!(a, b, "the f32 path is order-dependent by construction");
}

#[test]
fn r1_f32_hover_is_loud_nan() {
    let addends = [1.0f32, 2.0, 4.0];
    let y = f32_scatter_with_hover(&[0, 1, 2], &addends, 1);
    assert!(y.is_nan(), "the f32 path shows the skip as NaN");
}

#[test]
fn r1_fixed_point_is_order_independent() {
    let addends = [1.0e8f32, 1.0, 0.5, -0.25, 1.0e7 + 0.125, 2.0, 0.1, 3.5];
    let mut perm = Vec::new();
    let mut used = vec![false; addends.len()];
    let mut first: Option<(i32, f32)> = None;
    permute_order_independence(0, &mut perm, &mut used, &addends, &mut first);
    assert!(first.is_some());
}

#[test]
fn r1_det_bits_differ_from_f32_bits() {
    let addends = [0.1f32, 0.2, 0.3];
    let mut acc = 0i32;
    let mut ovf = Ovf::default();
    for &v in &addends {
        det_add(&mut acc, &mut ovf, v, false, DetMode::Two);
    }
    let det = finalize(acc, &ovf, DetMode::Two);
    let f32sum: f32 = addends.iter().sum();
    assert_ne!(det, f32sum, "the 2^-22 grid is not the f32 path");
}

#[test]
fn r1_mode_one_clips_silently_at_1023_99() {
    let addends = [2000.0f32, 1.0, 2.0];
    let mut acc = 0i32;
    let mut ovf = Ovf::default();
    for &v in &addends {
        det_add(&mut acc, &mut ovf, v, false, DetMode::One);
    }
    let clipped = 1023.99f32 * GRID18;
    let want = (clipped as i64 + GRID18 as i64 + 2 * GRID18 as i64) as i32;
    assert_eq!(acc, want, "mode 1 clipped 2000.0 to 1023.99");
    assert_eq!(ovf.flag, 0, "mode 1 sets NO overflow flag");
    assert!(!ovf.row_bit);
}

#[test]
fn r1_split_clamps_at_2pow31_with_no_clamp_flag() {
    let mut acc = 0i32;
    let mut ovf = Ovf::default();
    det_add(&mut acc, &mut ovf, 5.0e9, false, DetMode::Two);
    assert_eq!(
        ovf.hi, 67_108_864,
        "hi came from the CLAMPED value, not the true 156250000"
    );
    assert_eq!(
        ovf.flag, 1,
        "the overflow flag records the SPLIT, no separate clamp signal"
    );
}

#[test]
fn r1_hover_skips_but_mode_five_signals_loud() {
    let addends = [1.0f32, 2.0, 4.0];
    let mut acc = 0i32;
    let mut ovf = Ovf::default();
    for (i, &v) in addends.iter().enumerate() {
        det_add(&mut acc, &mut ovf, v, i == 1, DetMode::Five);
    }
    assert!(
        ovf.hover_signal,
        "mode 5 keeps the loud sentinel for the skip"
    );
    let want = (1.0 * GRID22) as i32 + (4.0 * GRID22) as i32;
    assert_eq!(
        acc, want,
        "the hover element was skipped, the rest added exactly"
    );
}

#[test]
fn r1_det_refusal_names_the_config_never_falls_back() {
    let err = det_request(16, DetMode::Two).unwrap_err();
    assert!(
        err.contains("topk 16") && err.contains("15"),
        "the refusal names the config: {err}"
    );
    assert!(det_request(8, DetMode::Two).is_ok());
    let err1 = det_request(9, DetMode::One).unwrap_err();
    assert!(err1.contains("8"), "mode 1's own limit is 8: {err1}");
}
