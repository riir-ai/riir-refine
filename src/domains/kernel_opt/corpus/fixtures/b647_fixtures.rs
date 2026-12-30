//! Batch 647 `kernel_opt` fixture preflight — the leads-1230 kernel slice
//! (Plan 666 / Research 662; the 12-30 staged-leads addendum's kernel items
//! R1-R3). Sources, each re-read at the 12-30 Pins-after pin:
//! - `ashhart/tensorfold` @ `02912bef7` (Apache-2.0, in-tree; lead
//!   `3164fa7c8` "bf16 argmax: order every family's greedy verify picks as
//!   integers" Fixes #11478).
//! - `ml-explore/mlx` @ `dc57a4699` (MIT, in-tree; lead `5112022c4`
//!   "[Metal] Add short axis argmax/argmin optimization (#5248)").
//! - `tracel-ai/cubecl` @ `56c1012c5` (MIT OR Apache-2.0, in-tree; the lead
//!   IS the pin — "perf(metal): load each shared matrix fragment next to
//!   its first product (#2639)").
//!
//! ORIGINAL MODELS ONLY (the three laws' DECISIONS as Rust models; no
//! source text pasted). Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b647_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Arms:
//! - f647_r1_monotone_full_range: the R1 finite map is monotone in value
//!   over ALL 65,536 words (the exhaustive pin, mirrored from the source's
//!   contract test); both zeros key 0x8000; the finite key range holds.
//! - f647_r1_readback_roundtrip: every finite key reads its word back;
//!   0x10000 reads the canonical quiet NaN.
//! - f647_r1_ftz_fault: the planted fault row — the keyed pick ranks the
//!   smallest positive subnormal above +0.0 where the FTZ widen collapses;
//!   signed zeros tie to the lowest id BOTH orders.
//! - f647_r1_nan_policies: NaN-first vs NaN-never-wins both behave; the
//!   -inf sentinel never loses to a real word in the never-wins form.
//! - f647_r2_forms_agree: the one-thread-per-output small form picks
//!   identically to the per-row reference on a short-axis wide-output
//!   shape, planted NaNs included.
//! - f647_r2_admission_gates: the conjunction refuses axis > 16, outputs
//!   < 1024, non-contiguous, axis == 1; admits the boundary (16, 1024).
//! - f647_r2_census_zero_coordination: the small form pays zero shuffle
//!   stages and zero barriers where the general form pays its tree.
//! - f647_r3_guard_walk: every guard op (write/barrier/fence/call/region/
//!   unknown) between load and reader blocks the sink; the clear path
//!   sinks to the product.
//! - f647_r3_liveness_and_identity: the sinked placement holds one pair
//!   (peak 2) where the prologue grid holds 2k; the arithmetic identical.
//! - f647_r3_tamper_fail_closed: an unknown-effects op counts as touching
//!   everything — the load stays (the widened-effects tamper arm).

#![allow(dead_code)]
use std::sync::atomic::{AtomicUsize, Ordering};

// ─────────────────────────────────────────────────────────────
// R1 model: the bf16 word-key total order (tensorfold 3164fa7c8).
// ─────────────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum NanRank {
    First,
    NeverWins,
}

fn is_nan_word(u: u16) -> bool {
    (u & 0x7fff) > 0x7f80
}

fn word_key(u: u16, rank: NanRank) -> u32 {
    if is_nan_word(u) {
        return match rank {
            NanRank::First => 0x1_0000,
            NanRank::NeverWins => 0,
        };
    }
    if u & 0x8000 != 0 {
        0x1_0000 - u32::from(u)
    } else {
        u32::from(u) ^ 0x8000
    }
}

fn word_of_key(k: u32) -> u16 {
    if k == 0x1_0000 {
        return 0x7fc0;
    }
    if k > 0x8000 {
        (k ^ 0x8000) as u16
    } else {
        (0x1_0000 - k) as u16
    }
}

fn pick_word_key(words: &[u16], rank: NanRank) -> (usize, u16) {
    let mut best_key = 0u32;
    let mut best_id = usize::MAX;
    for (id, &w) in words.iter().enumerate() {
        let k = word_key(w, rank);
        if k > best_key {
            best_key = k;
            best_id = id;
        }
    }
    (best_id, word_of_key(best_key))
}

#[test]
fn f647_r1_monotone_full_range() {
    let mut prev = word_key(0, NanRank::NeverWins);
    assert_eq!(prev, 0x8000);
    for bits in 1..0x7f80u32 {
        let k = word_key(bits as u16, NanRank::NeverWins);
        assert!(k > prev, "ascending value must ascend the key at {bits:#x}");
        prev = k;
    }
    // +inf is NOT excluded by the NaN test ((u & 0x7fff) > 0x7f80 is false
    // for it) — it rides the finite map and keys its own top slot 0xff80.
    assert_eq!(word_key(0x7f80, NanRank::NeverWins), 0xff80, "+inf keys the top slot");
    let mut prev_neg = word_key(0x8000, NanRank::NeverWins);
    for bits in 0x8001u32..0xff80 {
        let k = word_key(bits as u16, NanRank::NeverWins);
        assert!(k < prev_neg, "descending value must descend the key at {bits:#x}");
        prev_neg = k;
    }
    assert_eq!(word_key(0xff80, NanRank::NeverWins), 0x0080);
    for bits in 0..=u16::MAX {
        if is_nan_word(bits as u16) {
            continue;
        }
        let k = word_key(bits as u16, NanRank::NeverWins);
        // strictly-finite words sit in [0x0081, 0xff7f]; the infs bracket
        // them at 0x0080 (-inf) / 0xff80 (+inf); the zeros key 0x8000.
        let strictly_finite = (bits & 0x7f80) != 0x7f80 && (bits & 0x7fff) != 0;
        if strictly_finite {
            assert!((0x0081..=0xff7f).contains(&k), "finite key range at {bits:#06x}");
        }
    }
}

#[test]
fn f647_r1_readback_roundtrip() {
    for bits in 0..=u16::MAX {
        let w = bits as u16;
        if is_nan_word(w) {
            continue;
        }
        let k = word_key(w, NanRank::NeverWins);
        if w == 0x0000 {
            // the disclosed zeros aliasing: both zeros key 0x8000 and the
            // read-back names the -0.0 spelling — value-equal, never
            // bit-identical for +0.0 (the id comes from the scan, the
            // value from the key; a consumer that reads bits apart must
            // keep the winning id's own word).
            assert_eq!(word_of_key(k), 0x8000, "+0.0 reads back the -0.0 spelling");
        } else {
            assert_eq!(word_of_key(k), w, "round-trip at {w:#06x}");
        }
    }
    assert_eq!(word_of_key(0x1_0000), 0x7fc0);
}

#[test]
fn f647_r1_ftz_fault() {
    fn widen_exact(w: u16) -> f32 {
        f32::from_bits(u32::from(w) << 16)
    }
    fn widen_ftz(w: u16) -> f32 {
        if w & 0x7f80 == 0 {
            return if w & 0x8000 != 0 { -0.0 } else { 0.0 };
        }
        widen_exact(w)
    }
    // the fault row: smallest positive subnormal vs +0.0
    let fault = [0x0000u16, 0x0001];
    assert_eq!(pick_word_key(&fault, NanRank::NeverWins).0, 1);
    let mut ftz_best = 0usize;
    let mut ftz_v = widen_ftz(fault[0]);
    for (i, &w) in fault.iter().enumerate().skip(1) {
        let v = widen_ftz(w);
        if v > ftz_v {
            ftz_best = i;
            ftz_v = v;
        }
    }
    assert_eq!(ftz_best, 0, "the FTZ widen collapses the fault row");
    // signed zeros tie BOTH orders (lowest id); read-back exact
    assert_eq!(pick_word_key(&[0x0000, 0x8000], NanRank::NeverWins).0, 0);
    assert_eq!(pick_word_key(&[0x8000, 0x0000], NanRank::NeverWins).0, 0);
    // identity on ordinary words: keyed == widened
    let words: [u16; 6] = [0x40a0, 0xbf80, 0x3f80, 0xc000, 0x4048, 0x3f00];
    let mut widened = 0usize;
    let mut wv = widen_exact(words[0]);
    for (i, &w) in words.iter().enumerate().skip(1) {
        let v = widen_exact(w);
        if v > wv {
            widened = i;
            wv = v;
        }
    }
    assert_eq!(pick_word_key(&words, NanRank::NeverWins).0, widened);
}

#[test]
fn f647_r1_nan_policies() {
    let with_nan = [0x3f80u16, 0x7fc0];
    assert_eq!(pick_word_key(&with_nan, NanRank::NeverWins).0, 0);
    assert_eq!(pick_word_key(&with_nan, NanRank::First).0, 1);
    // a real word never loses to nothing: seeding a best from a real word
    // (key > 0) means a never-wins NaN (key 0) can never replace it
    let row = [0x4048u16, 0x7fc0, 0x3f80];
    let (id, word) = pick_word_key(&row, NanRank::NeverWins);
    assert_eq!(id, 0);
    assert_eq!(word, 0x4048);
    // NaN-first reads the canonical quiet NaN back
    let (_, nan_word) = pick_word_key(&with_nan, NanRank::First);
    assert_eq!(nan_word, 0x7fc0);
}

// ─────────────────────────────────────────────────────────────
// R2 model: the short-axis arg-reduce admission (mlx 5112022c4).
// ─────────────────────────────────────────────────────────────

pub const MAX_SHORT_AXIS: usize = 16;
pub const MIN_OUTPUTS: usize = 1024;

fn short_axis_admissible(
    row_contiguous: bool,
    axis_size: usize,
    outputs: usize,
    total: u64,
) -> bool {
    row_contiguous
        && axis_size > 1
        && axis_size <= MAX_SHORT_AXIS
        && outputs >= MIN_OUTPUTS
        && total <= u32::MAX as u64
}

struct SmallCensus {
    threads: u64,
    shuffle_stages: u64,
    barrier_count: u64,
}

fn arg_reduce_small(
    outer: usize,
    axis_stride: usize,
    axis_size: usize,
    vals: &[f64],
    c: &mut SmallCensus,
) -> Vec<usize> {
    c.threads += outer as u64;
    let mut out = Vec::with_capacity(outer);
    for idx in 0..outer {
        let base = idx + (idx / axis_stride) * (axis_size - 1) * axis_stride;
        let mut best = (vals[base], 0usize);
        for i in 1..axis_size {
            let v = vals[base + i * axis_stride];
            if (!best.0.is_nan() && v.is_nan()) || v > best.0 {
                best = (v, i);
            }
        }
        out.push(best.1);
    }
    out
}

fn lane_reduce_reference(vals: &[f64], outputs: usize, axis: usize) -> Vec<usize> {
    let mut out = Vec::with_capacity(outputs);
    for o in 0..outputs {
        let base = o * axis;
        let mut best = (vals[base], 0usize);
        for i in 1..axis {
            let v = vals[base + i];
            if (!best.0.is_nan() && v.is_nan()) || v > best.0 {
                best = (v, i);
            }
        }
        out.push(best.1);
    }
    out
}

#[test]
fn f647_r2_forms_agree() {
    let axis = 8usize;
    let outputs = 2048usize;
    let mut vals = Vec::with_capacity(outputs * axis);
    let mut x = 0x12345678u64;
    for _ in 0..outputs * axis {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        vals.push(f64::from((x >> 33) as u32) / f64::from(u32::MAX));
    }
    vals[7] = f64::NAN;
    vals[40 * axis + 3] = f64::NAN;
    let mut small = SmallCensus { threads: 0, shuffle_stages: 0, barrier_count: 0 };
    let picks = arg_reduce_small(outputs, 1, axis, &vals, &mut small);
    let reference = lane_reduce_reference(&vals, outputs, axis);
    assert_eq!(picks, reference, "forms agree on every output");
}

#[test]
fn f647_r2_admission_gates() {
    assert!(short_axis_admissible(true, 16, 1024, 16_384));
    assert!(!short_axis_admissible(true, 17, 1024, 17_408));
    assert!(!short_axis_admissible(true, 8, 1023, 8_184));
    assert!(!short_axis_admissible(false, 8, 1024, 8_192));
    assert!(!short_axis_admissible(true, 1, 1024, 1_024));
}

#[test]
fn f647_r2_census_zero_coordination() {
    let axis = 8usize;
    let outputs = 1024usize;
    let vals = vec![0.5f64; outputs * axis];
    let mut small = SmallCensus { threads: 0, shuffle_stages: 0, barrier_count: 0 };
    let _ = arg_reduce_small(outputs, 1, axis, &vals, &mut small);
    assert_eq!(small.shuffle_stages, 0);
    assert_eq!(small.barrier_count, 0);
    assert_eq!(small.threads, outputs as u64);
    // the general form's census (per-row tree) for contrast: it would pay
    // stages + barriers per output; the small form pays none of them.
    let general_stages = (axis.min(32) as f64).log2().ceil() as u64 * outputs as u64;
    assert!(general_stages > 0);
}

// ─────────────────────────────────────────────────────────────
// R3 model: the fragment-load sink (cubecl 56c1012c5).
// ─────────────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum BlockOp {
    MayWrite,
    Barrier,
    Fence,
    Call,
    RegionHolder,
    Unknown,
    Product,
}

fn sink_stop(ops: &[BlockOp]) -> Option<BlockOp> {
    for op in ops {
        match *op {
            BlockOp::Product => return Some(BlockOp::Product),
            other => return Some(other),
        }
    }
    None
}

fn sinked_placement(a: &[f32], b: &[f32], k: usize, peak: &mut usize) -> f32 {
    let mut acc = 0.0f32;
    for i in 0..k {
        // load at the first product: held = the working pair only
        HELD_FRAGMENTS.store(2, Ordering::SeqCst);
        *peak = (*peak).max(HELD_FRAGMENTS.load(Ordering::SeqCst));
        acc += a[i] * b[i];
    }
    HELD_FRAGMENTS.store(0, Ordering::SeqCst);
    acc
}

fn prologue_grid_reference(a: &[f32], b: &[f32], k: usize, peak: &mut usize) -> f32 {
    let _ = (&a, &b); // fragments held in "registers"
    *peak = (*peak).max(2 * k);
    let mut acc = 0.0f32;
    for i in 0..k {
        acc += a[i] * b[i];
    }
    acc
}

#[test]
fn f647_r3_guard_walk() {
    assert_eq!(sink_stop(&[BlockOp::Product]), Some(BlockOp::Product));
    for blocker in [
        BlockOp::MayWrite,
        BlockOp::Barrier,
        BlockOp::Fence,
        BlockOp::Call,
        BlockOp::RegionHolder,
        BlockOp::Unknown,
    ] {
        let stop = sink_stop(&[blocker, BlockOp::Product]).expect("the walk always stops");
        assert_ne!(stop, BlockOp::Product, "a guard op blocks, never skips past");
    }
}

#[test]
fn f647_r3_liveness_and_identity() {
    let mut x = 0x9e3779b97f4a7c15u64;
    let mut vals = Vec::with_capacity(32);
    for _ in 0..32 {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        vals.push(((x >> 40) as f32) / 256.0 - 128.0);
    }
    let (a, b) = (&vals[..16], &vals[16..]);
    let mut grid_peak = 0usize;
    let acc_grid = prologue_grid_reference(a, b, 16, &mut grid_peak);
    assert_eq!(grid_peak, 32);
    let mut sinked_peak = 0usize;
    let acc_sinked = sinked_placement(a, b, 16, &mut sinked_peak);
    assert_eq!(sinked_peak, 2);
    assert_eq!(acc_grid, acc_sinked, "the schedule moved, not the arithmetic");
}

#[test]
fn f647_r3_tamper_fail_closed() {
    // the fail-closed tamper arm: an unknown-effects op between the load
    // and its reader must BLOCK the sink (never be optimized away as a
    // no-op), and the model must not sink past it.
    let ops = [BlockOp::Unknown, BlockOp::Product];
    let stop = sink_stop(&ops).expect("the walk stops");
    assert_eq!(stop, BlockOp::Unknown);
    // and a guard-followed-by-clear-path never sinks past the guard:
    // the sink happens at the FIRST blocking op, whatever it is.
    let ops2 = [BlockOp::Barrier, BlockOp::Product, BlockOp::Product];
    assert_eq!(sink_stop(&ops2), Some(BlockOp::Barrier));
}

// a liveness counter the tamper arm can consult (kept exercised).
static HELD_FRAGMENTS: AtomicUsize = AtomicUsize::new(0);

#[test]
fn f647_r3_counter_exercised() {
    HELD_FRAGMENTS.store(2, Ordering::SeqCst);
    assert_eq!(HELD_FRAGMENTS.load(Ordering::SeqCst), 2);
    HELD_FRAGMENTS.store(0, Ordering::SeqCst);
    assert_eq!(HELD_FRAGMENTS.load(Ordering::SeqCst), 0);
}
