//! Entries slice — Batch 647 (2026-12-31): the leads-1230 kernel slice
//! (Plan 666 / Research 662; the 12-30 staged-leads addendum's kernel items
//! R1–R3, the pool's A− lead + two B/B+ rows). Sources, each re-read at the
//! 12-30 Pins-after pin this batch window:
//! - `ashhart/tensorfold` @ `02912bef7` (**Apache-2.0**, verified in-tree at
//!   the pin; the lead commit `3164fa7c8` "bf16 argmax: order every family's
//!   greedy verify picks as integers" (Fixes #11478) is an ancestor).
//! - `ml-explore/mlx` @ `dc57a4699` (**MIT**, verified in-tree at the pin;
//!   the lead commit `5112022c4` "[Metal] Add short axis argmax/argmin
//!   optimization (#5248)" is an ancestor).
//! - `tracel-ai/cubecl` @ `56c1012c5` (**MIT OR Apache-2.0**, verified
//!   in-tree at the pin; the lead commit IS the pin — `perf(metal): load
//!   each shared matrix fragment next to its first product (#2639)`).
//!
//! All three rules `NotBenchable`-by-platform (the wins are GPU
//! ordering-visibility / dispatch-coordination / fragment-load-placement
//! axes; the validator prices CPU ns/iter and cannot host Metal — the
//! Batch-475/485/493/496/501 disclosure posture); the fixtures are CPU
//! MODELS of the three laws with the decision axes deterministic and
//! asserted (the embedded arms + the standalone preflight
//! `corpus/fixtures/b647_fixtures.rs`).
//!
//! Dedup greps at landing HEAD (3+ vocabularies per axis over
//! `kernel_opt` + `rust_perf` + `ane`, hits READ):
//! - R1: `gpu_20` packed-total-order-multi-field-argmax owns PACKING
//!   multi-fields into one comparable value (a different axis — R1 orders a
//!   SINGLE float word as an integer with NaN/FTZ/signed-zero semantics);
//!   `gpu_149` chunked-argmax-strict-gt-tie-identical owns CHUNKING with
//!   the strict-> tie law; `gpu_187` deterministic-scan-tie-rank owns
//!   selection-pass tie RANKS; `gpu_166` NaN-propagation-parity owns the
//!   NaN-visibility law around lossy intrinsics (R1 CONSUMES it — the
//!   integer key makes NaN handling EXPLICIT and order-pinned instead of
//!   compare-dependent); `entries_gpu_184` fp32-log-gauge owns the host
//!   `total_cmp` pole of the total-order family (compose — R1 is the
//!   device word pole). The bf16-word-key/FTZ axis: ZERO owners. Staged
//!   claim CONFIRMED.
//! - R2: `gpu_167` strided-reduce-shape-ratio-assumption-guarded-tier-ladder
//!   owns the SUM-class strided-reduce dispatch tiers; `gpu_06`
//!   one-thread-per-row matvec mapping is the GEMV pole; `gpu_134`
//!   wide-kernel-admission owns the output-width occupancy floor; the
//!   arg-reduce short-axis admission (axis ≤ 16 && outputs ≥ 1024 &&
//!   row-contiguous → one thread per output, sequential K, NO cross-lane
//!   reduction at all): ZERO owners. Staged claim CONFIRMED
//!   (adjacent-distinct, compose both directions).
//! - R3: `entries_05` weight-tile-consumption-order owns DATA-LAYOUT
//!   repacking at conversion time; `gpu_125` pin-lane-to-quant-sub-block
//!   owns pack ORDER at quantize time; `gpu_190` producer-side fusion
//!   admission owns op FUSION; `gpu_163` verify-window-weight-load
//!   amortization owns load SHARING across speculative positions.
//!   Instruction placement (sinking a shared fragment load down its block
//!   to its first consumer under alias/effects/barrier guards): ZERO
//!   owners. Staged claim CONFIRMED.

use crate::domains::kernel_opt::KernelRule;

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn entries() -> Vec<KernelRule> {
    vec![
        // ── R1 (the A− LEAD): every greedy verify pick keys the RAW float
        // word as an integer — the monotone map makes the order explicit,
        // compare-independent, and FTZ-proof.
        // Source: tensorfold @ 3164fa7c8 (Fixes #11478) — the commit body +
        // zig/src/core/tree_round.zig:40-56, zig/kernels/metal/ops/argmax.metal:7-14,
        // zig/kernels/cuda/qwen35_argmax.cuh:4-7, the exhaustive pin
        // zig/tests/contract/metal_bf16_argmax_order.zig.
        KernelRule {
            rule_id: "integer-word-total-order-argmax-key".to_string(),
            gpu_concept: r"MECHANISM (the float-word integer order key; category B — compute/reduction-ordering, correctness-bearing): a greedy/speculative verify pick (or any argmax over floating logits) that WIDENS to float and compares floats inherits three silent platform behaviors — a denormal flush-to-zero collapses positive and negative subnormals into one bucket, +0.0 and −0.0 can drift apart across compare paths, and a NaN's place in the order depends on which compare the platform lowers. THE LAW: key the RAW word as an integer and compare KEYS. The finite map is monotone and closed: `(u & 0x8000u) ? (0x10000u - u) : (u ^ 0x8000u)` — sign-magnitude below and magnitude-plus-sign above, so BOTH zeros sit at 0x8000, every strictly-finite key sits in [0x0081, 0xff7f] with the infinities bracketing them (−inf keys 0x0080, +inf keys 0xff80 — the NaN test `(u & 0x7fff) > 0x7f80` excludes only NaNs, so inf ride the finite map), and the map is strictly monotone in float VALUE over all non-NaN words (the source pins it exhaustively over all 65,536 words). NON-FINITE handling is a POLICY the caller pins, not an accident: NaN-first ranks a NaN at 0x10000 (above +inf), NaN-never-wins ranks it at 0 (below −inf, so it can never replace a best seeded from a real word) — the source ships BOTH (`ops/argmax.metal` tf_argmax_bf16_key returns 0x10000 for NaN, 'first NaN, else lowest max' matching MLX's own contract; `qwen35_argmax.cuh` argmax_key returns 0) and the Qwen4 drawer keeps a NaN poisoning its row through a 0xffffffff key. THE READ-BACK HALF is load-bearing: the pick carries the KEY through the reduction and reads the winning logit back FROM the key (0x10000 → the canonical 0x7fc0 quiet NaN; k > 0x8000 → k ^ 0x8000; else 0x10000 − k) so probabilities and returned VALUES are unchanged — the order moved, never the numbers. ONE DISCLOSED ALIASING: the zeros key 2→1 and the read-back names the −0.0 spelling at key 0x8000 — value-equal (−0.0 == +0.0), never bit-identical for +0.0; a consumer that must read the zeros' BITS apart keeps the winning id's own word (the ids come from the scan, not the key). Ties go to the LOWEST id everywhere and the comparison is strict > on keys, so the earliest max wins exactly as a float compare with the same tie rule would. WHY NOT plain total_cmp: a host f32::total_cmp orders IEEE-754 totalOrder (splitting the zeros, ranking NaN by payload); the word map is the STORAGE-TYPE-NATIVE spelling — it runs in integer registers with no float unit, is bit-identical across Metal/CUDA/Vulkan/host, and its NaN rank is EXPLICIT code instead of an intrinsics contract (compose with entries_gpu_184's host pole, never merge). REGIME: any argmax/argmin/pick over bf16/f16 logits in a reduction whose order must survive platform compare differences, FTZ, and signed zeros (greedy/speculative verify picks, beam scoring, top-1 census). ANTI-REGIMES: logits already in a wider type the hardware compares exactly (fp32/f64 keys ARE their own order — total_cmp or plain compare is fine); an order where NaN-by-payload ranking is REQUIRED (IEEE totalOrder — the map's NaN rank is one policy, never payload-sorted); a pick that must return the compared float bits verbatim from the comparison path WITHOUT the key→word read-back (the read-back is the cost of the law — skip the law, not the read-back); packed storage where the 16-bit word shares its register with other fields (unpack first — the map takes the raw word only). KINSHIP (do not double-count): gpu_20 packed-total-order-multi-field-argmax owns PACKING multiple fields into one comparable word (R1 orders a SINGLE float word; compose — pack the key, then key it); gpu_149 chunked-argmax-strict-gt-tie-identical owns the CHUNKED reduction with the strict-> tie law (R1 supplies the key that chunk's cross-chunk update compares; compose both directions); gpu_187 deterministic-scan-tie-rank-replaces-atomic-compaction owns tie RANKS in the selection pass (same tie contract, different mechanism); gpu_166 NaN-propagation-parity owns NaN VISIBILITY around lossy intrinsics (consumed — the explicit key is one of its sanctioned repairs); entries_gpu_184 fp32-log-gauge owns the host total_cmp pole (compose, the device pole is R1). Grade A− (correctness-bearing, the staged pool's lead: the source swept Metal/CUDA/Vulkan/host with planted signed-zero/subnormal/NaN fault rows and the exhaustive 65,536-word pin). NotBenchable-by-platform: the win is ORDER CORRECTNESS under FTZ/signed-zero/NaN plus integer-register compare cost on device; the validator prices CPU ns/iter (the host arm is a u32 map — trivially cheap, never the point). NO GOAT cells owed, asserted. P113: the source's own landed sweep (their lfm2/lfm3 kernels already keyed words — the commit is the generalization to every sibling family), the naive widen-to-float compare is the swept defect, decision content, never a PR. CITE: ashhart/tensorfold @ 3164fa7c8 (pin 02912bef7, Apache-2.0) — zig/src/core/tree_round.zig:40-56 (finiteKey + the nonfinite rank bits), zig/kernels/metal/ops/argmax.metal:7-14 (tf_argmax_bf16_key NaN-first + the key→word read-back), zig/kernels/cuda/qwen35_argmax.cuh:4-7 (the NaN-never-wins spelling), zig/tests/contract/metal_bf16_argmax_order.zig (the exhaustive pin + the planted fault rows). Batch 647 / Plan 666 / Research 662 (the staged atom 'tensorfold 3164fa7c A− LEAD').".to_string(),
            ref_shape: r"// ref_shape: the verify pick widens each bf16 logit to float and
// compares floats. Under a flush-to-zero build the ±subnormal pair
// collapses to one bucket; +0.0 and -0.0 compare equal but can arrive
// at different picks through different compare paths; a NaN's rank is
// whatever the platform's compare does. Each shipped string compiles
// standalone (this is its own compile unit).
#![allow(dead_code)]

/// The FTZ widen stand-in: subnormals (and zeros) read as signed zero.
fn widen_ftz(w: u16) -> f32 {
    if w & 0x7f80 == 0 {
        return if w & 0x8000 != 0 { -0.0 } else { 0.0 };
    }
    f32::from_bits(u32::from(w) << 16)
}

/// The pick: widen to float, compare floats, strict > (ties lowest id).
pub fn pick_widen_compare(words: &[u16]) -> usize {
    let mut best_id = 0usize;
    let mut best = widen_ftz(words[0]);
    for (id, &w) in words.iter().enumerate().skip(1) {
        let v = widen_ftz(w);
        if v > best {
            best = v;
            best_id = id;
        }
    }
    best_id
}
"
            .to_string(),
            opt_pattern: r#"// opt_pattern: key the raw word, compare KEYS, read the winning
// word back. The finite map is monotone in value over all finite
// words; both zeros key 0x8000; a NaN ranks by the caller's policy
// (NaN-first 0x10000 / NaN-never-wins 0); ties stay lowest-id by
// strict >. The pick carries only the (key, id) pair — the value
// reads back from the key exactly. Standalone compile unit.
#![allow(dead_code)]

/// NaN policy of the pick.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NanRank {
    First,
    NeverWins,
}

fn is_nan_word(u: u16) -> bool {
    (u & 0x7fff) > 0x7f80
}

/// Order key of a bf16 word under `rank`: monotone; both zeros 0x8000.
pub fn word_key(u: u16, rank: NanRank) -> u32 {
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

/// The bf16 word a key names: 0x10000 is the canonical quiet NaN,
/// everything else is the key's own word back again.
pub fn word_of_key(k: u32) -> u16 {
    if k == 0x1_0000 {
        return 0x7fc0;
    }
    if k > 0x8000 {
        (k ^ 0x8000) as u16
    } else {
        (0x1_0000 - k) as u16
    }
}

/// The pick: keys compared with strict > (ties keep the lowest id);
/// the winning LOGIT is read back from the winning key.
pub fn pick_word_key(words: &[u16], rank: NanRank) -> (usize, u16) {
    let nothing = 0u32; // a real finite key is never 0 (-inf is 0x0080)
    let mut best_key = nothing;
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
fn key_is_monotone_in_value_across_the_word_range() {
    // positive side: ascending bits = ascending value = ascending key;
    // negative side: ascending bits = DESCENDING value = descending key;
    // both zeros tie at 0x8000; -inf keys 0x0080; every positive word
    // keys above every negative word of the same magnitude class.
    let mut prev = word_key(0, NanRank::NeverWins);
    assert_eq!(prev, 0x8000, "+0.0 keys 0x8000");
    for bits in 1..0x7f80u32 {
        let k = word_key(bits as u16, NanRank::NeverWins);
        assert!(k > prev, "ascending value must ascend the key at {bits:#x}");
        prev = k;
    }
    // +inf is NOT excluded by the NaN test — it rides the finite map to
    // its own top slot.
    assert_eq!(word_key(0x7f80, NanRank::NeverWins), 0xff80, "+inf keys the top slot");
    let mut prev_neg = word_key(0x8000, NanRank::NeverWins);
    for bits in 0x8001u32..0xff80 {
        let k = word_key(bits as u16, NanRank::NeverWins);
        assert!(k < prev_neg, "descending value must descend the key at {bits:#x}");
        prev_neg = k;
    }
    assert_eq!(word_key(0xff80, NanRank::NeverWins), 0x0080, "-inf keys 0x0080");
    assert_eq!(
        word_key(0, NanRank::NeverWins),
        word_key(0x8000, NanRank::NeverWins),
        "the two zeros tie"
    );
    assert!(
        word_key(0x0001, NanRank::NeverWins) > word_key(0x8001, NanRank::NeverWins),
        "the smallest positive subnormal outranks the smallest negative one"
    );
}

#[test]
fn pick_keys_match_value_picks_and_survive_the_ftz_fault() {
    fn widen_exact(w: u16) -> f32 {
        f32::from_bits(u32::from(w) << 16)
    }
    fn widen_pick(words: &[u16]) -> usize {
        let mut best = 0usize;
        let mut best_v = widen_exact(words[0]);
        for (i, &w) in words.iter().enumerate().skip(1) {
            let v = widen_exact(w);
            if v > best_v {
                best = i;
                best_v = v;
            }
        }
        best
    }
    fn widen_ftz(w: u16) -> f32 {
        if w & 0x7f80 == 0 {
            return if w & 0x8000 != 0 { -0.0 } else { 0.0 };
        }
        widen_exact(w)
    }
    // identity on ordinary words: the keyed pick == the widened pick
    let words: [u16; 6] = [0x40a0, 0xbf80, 0x3f80, 0xc000, 0x4048, 0x3f00];
    assert_eq!(
        pick_word_key(&words, NanRank::NeverWins).0,
        widen_pick(&words),
        "keyed == widened on FTZ-free words"
    );
    // the fault row: the smallest positive subnormal vs +0.0 — the keyed
    // form ranks the subnormal ABOVE; the FTZ widen collapses the row.
    let fault = [0x0000u16, 0x0001];
    assert_eq!(pick_word_key(&fault, NanRank::NeverWins).0, 1, "subnormal beats +0.0");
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
    // signed zeros tie -> lowest id, read-back returns the word
    assert_eq!(pick_word_key(&[0x0000, 0x8000], NanRank::NeverWins).0, 0);
    assert_eq!(pick_word_key(&[0x8000, 0x0000], NanRank::NeverWins).0, 0);
    // NaN policy: never-wins keeps the number; first takes the NaN
    let with_nan = [0x3f80u16, 0x7fc0];
    assert_eq!(pick_word_key(&with_nan, NanRank::NeverWins).0, 0);
    assert_eq!(pick_word_key(&with_nan, NanRank::First).0, 1);
    // the read-back round-trip: every finite key reads its word back,
    // EXCEPT +0.0 — the disclosed zeros aliasing (value-equal, never
    // bit-identical; a bits-apart consumer keeps the winning id's word)
    for bits in 0..=u16::MAX {
        let w = bits as u16;
        if is_nan_word(w) {
            continue;
        }
        let k = word_key(w, NanRank::NeverWins);
        if w == 0x0000 {
            assert_eq!(word_of_key(k), 0x8000, "+0.0 reads back the -0.0 spelling");
        } else {
            assert_eq!(word_of_key(k), w, "round-trip at {w:#06x}");
        }
    }
    assert_eq!(word_of_key(0x1_0000), 0x7fc0, "the NaN key reads the canonical NaN");
}
"#
            .to_string(),
        },
        // ── R2: the short-axis arg-reduce admission — one thread per
        // OUTPUT with a sequential K loop when the axis is short and the
        // output set is wide; no cross-lane reduction at all.
        // Source: mlx @ 5112022c4 (#5248) — mlx/backend/metal/kernels/arg_reduce.metal:76-93,
        // mlx/backend/metal/primitives.cpp:86-102.
        KernelRule {
            rule_id: "short-axis-argreduce-one-thread-per-output".to_string(),
            gpu_concept: r"MECHANISM (the short-axis arg-reduce admission; category E — parallelism/work mapping): an argmax/argmin dispatch that launches a THREADGROUP per output row and reduces ACROSS LANES (simd shuffles + a shared-memory combine + a final lane-0 pass) pays its coordination machinery even when the reduction axis is short — the axis loop fits one lane. THE LAW: when the reduction axis is SHORT and the output count is WIDE, map ONE THREAD PER OUTPUT with a sequential axis walk and drop every cross-lane stage — no simd shuffle, no barrier, no shared scratch, no second kernel. The source's admission is the pinned conjunction: `in.flags().row_contiguous && axis_size > 1 && axis_size <= 16 && out.size() >= 1024 && in.size() <= UINT32_MAX` (row-contiguity makes the per-output base a multiply-free `idx + (idx / axis_stride) * (axis_size - 1) * axis_stride` fold; the ≤16 axis bound keeps the sequential loop's trip count at a cost one lane absorbs; the ≥1024 output floor keeps the one-thread-per-output grid from underfilling the device — below it the across-lane form's occupancy wins; the u32 input bound keeps the offset math in 32-bit registers). THE KERNEL is one thread, one output: seed the best with element 0, walk `axis_size - 1` strided elements with the arg compare (the source's reduce keeps NaN-wins semantics explicitly: `(!isnan(best.val) && isnan(vals[i])) || vals[i] > best.val` — the policy rides the comparator, never the dispatch), write one index. THE COORDINATION SAVINGS is the point: the general form's per-row cost includes the threadgroup launch tax, the shuffle tree (log2(lsize) stages), the barrier, and the lane-0 finalize — machinery that is ~all of the work at axis 4-16; the small form pays one strided load per element and nothing else. REGIME: argmax/argmin (any arg-reduce) over a SHORT contiguous axis with MANY outputs (per-token vocab-classification argmax over a small axis, per-position small-window picks, per-row short-column argmax in a wide output map). ANTI-REGIMES: a LONG axis (the sequential walk loses to the lane-parallel tree — the general form is the incumbent); FEW outputs (the one-thread-per-output grid underfills — the ≥1024 floor is load-bearing); a NON-contiguous view (the base fold assumes row-contiguity — the general stride machinery carries it); a sum-class reduce where the axis walk would serialize the additions the tree parallelizes (gpu_167's tier ladder owns the SUM-class dispatch — adjacent family, different comparator, compose both directions); an axis that fits a SIMD lane EXACTLY where the shuffle tree is already one stage (measure — the admission's floor exists because the crossover is not at zero). KINSHIP (do not double-count): gpu_167 strided-reduce-shape-ratio-assumption-guarded-tier-ladder owns the SUM-class four-tier dispatch over (work-per-output, stride, width) — R2 is the ARG-comparator member with its own admission (compose; the tier-ladder's guards are the same shape of assumption-pinning); gpu_06 one-thread-per-row matvec mapping owns the GEMV work-map pole (same mapping shape, different operator — compose); gpu_134 wide-kernel-admission occupancy-floor owns the wide-output admission thinking (R2's ≥1024 floor is the arg-reduce instance of the same occupancy logic — compose); gpu_149/gpu_187/gpu_20 own the argmax ORDER/TIE machinery R2 composes with (the pick's comparator is theirs; R2 owns only the DISPATCH MAP). Grade B. NotBenchable-by-platform: the win is Metal dispatch/coordination cost on the short-axis regime; the validator prices CPU ns/iter and cannot host Metal (the Batch-475/485/493/496/501 posture); the fixture models the mapping (one thread per output, zero combine stages) and asserts pick identity between the forms on a short-axis wide-output shape. NO GOAT cells owed, asserted. P113: the source's own landed PR (#5248, merged at the pin) — upstream decision content, never a PR. CITE: ml-explore/mlx @ 5112022c4 (pin dc57a4699, MIT) — mlx/backend/metal/primitives.cpp:86-102 (the admission conjunction + the dispatch), mlx/backend/metal/kernels/arg_reduce.metal:76-93 (arg_reduce_small: the base fold + the sequential walk + the NaN-wins comparator). Batch 647 / Plan 666 / Research 662 (the staged atom 'mlx 5112022 B').".to_string(),
            ref_shape: r"// ref_shape: every output row launches a threadgroup; the axis
// reduce walks the lanes (a shuffle tree + a combine + a finalize)
// even when the axis is 4-16 elements — the coordination IS the work.
// Standalone compile unit.
#![allow(dead_code)]

use std::cell::Cell;

pub struct ReduceCensus {
    pub threadgroups: Cell<u64>,
    pub shuffle_stages: Cell<u64>,
    pub barrier_count: Cell<u64>,
}

/// The general form: one threadgroup per output, lanes cooperate.
pub fn arg_reduce_general(
    outer: usize,
    axis_size: usize,
    vals: &[f64],
    c: &ReduceCensus,
) -> Vec<usize> {
    let mut out = Vec::with_capacity(outer);
    for o in 0..outer {
        c.threadgroups.set(c.threadgroups.get() + 1);
        let lanes = axis_size.min(32);
        let stages = (lanes as f64).log2().ceil() as u64;
        c.shuffle_stages.set(c.shuffle_stages.get() + stages);
        c.barrier_count.set(c.barrier_count.get() + 1);
        let base = o * axis_size;
        let mut best = (vals[base], 0usize);
        for i in 1..axis_size {
            let v = vals[base + i];
            if (!best.0.is_nan() && v.is_nan()) || v > best.0 {
                best = (v, i);
            }
        }
        out.push(best.1);
    }
    out
}
"
            .to_string(),
            opt_pattern: r#"// opt_pattern: the short-axis admission — one thread per output,
// a sequential axis walk, ZERO cross-lane stages. The admission
// conjunction is pinned: row-contiguous, axis > 1, axis <= 16,
// outputs >= 1024, u32 offsets. The comparator carries the NaN-wins
// policy explicitly. Standalone compile unit.
#![allow(dead_code)]

pub struct ReduceCensus {
    pub threads: u64,
    pub shuffle_stages: u64,
    pub barrier_count: u64,
}

pub const MAX_SHORT_AXIS: usize = 16;
pub const MIN_OUTPUTS: usize = 1024;

pub fn short_axis_admissible(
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

/// One thread = one output: seed with element 0, walk the axis.
pub fn arg_reduce_small(
    outer: usize,
    axis_stride: usize,
    axis_size: usize,
    vals: &[f64],
    c: &mut ReduceCensus,
) -> Vec<usize> {
    debug_assert!(short_axis_admissible(
        true,
        axis_size,
        outer,
        (outer * axis_size) as u64
    ));
    c.threads += outer as u64; // one thread per OUTPUT, no threadgroups
    let mut out = Vec::with_capacity(outer);
    for idx in 0..outer {
        // the row-contiguous base fold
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

#[test]
fn small_form_matches_the_lane_form_and_skips_the_coordination() {
    // 2048 outputs x axis 8: the admission holds; picks identical to the
    // per-row reference; the census shows ZERO shuffles and ZERO barriers.
    let axis = 8usize;
    let outputs = 2048usize;
    let mut vals = Vec::with_capacity(outputs * axis);
    let mut x = 0x12345678u64;
    for _ in 0..outputs * axis {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        vals.push(f64::from((x >> 33) as u32) / f64::from(u32::MAX));
    }
    vals[7] = f64::NAN; // plant NaNs: the comparator keeps NaN-wins
    vals[40 * axis + 3] = f64::NAN;
    let mut small = ReduceCensus { threads: 0, shuffle_stages: 0, barrier_count: 0 };
    let picks = arg_reduce_small(outputs, 1, axis, &vals, &mut small);
    let mut reference = Vec::with_capacity(outputs);
    for o in 0..outputs {
        let base = o * axis;
        let mut best = (vals[base], 0usize);
        for i in 1..axis {
            let v = vals[base + i];
            if (!best.0.is_nan() && v.is_nan()) || v > best.0 {
                best = (v, i);
            }
        }
        reference.push(best.1);
    }
    assert_eq!(picks, reference, "forms agree on every output");
    assert_eq!(small.shuffle_stages, 0, "no shuffle stages");
    assert_eq!(small.barrier_count, 0, "no barriers");
    assert_eq!(small.threads, outputs as u64, "one thread per output");
}

#[test]
fn the_admission_refuses_long_axis_and_thin_outputs() {
    assert!(short_axis_admissible(true, 16, 1024, 16_384));
    assert!(!short_axis_admissible(true, 17, 1024, 17_408), "axis > 16 refuses");
    assert!(!short_axis_admissible(true, 8, 1023, 8_184), "outputs < 1024 refuses");
    assert!(!short_axis_admissible(false, 8, 1024, 8_192), "non-contiguous refuses");
    assert!(!short_axis_admissible(true, 1, 1024, 1_024), "axis == 1 refuses");
}
"#
            .to_string(),
        },
        // ── R3: sink each multi-reader fragment load down its block to
        // its FIRST product — Metal keeps loads where the source puts
        // them, and a grid loaded ahead holds whole-grid registers.
        // Source: cubecl @ 56c1012c5 (#2639, the pin) — crates/cubecl-opt/src/passes/sink_loads.rs.
        KernelRule {
            rule_id: "matrix-load-sink-to-first-product".to_string(),
            gpu_concept: r"MECHANISM (the fragment-load sink; category A — memory access / instruction placement): a matmul microkernel that loads a GRID of matrix fragments AHEAD of the products over them holds every loaded fragment in registers simultaneously — on a target whose compiler keeps loads where the source puts them (Metal), the register pressure is the WHOLE GRID, not the working pair. THE LAW: move each multi-reader fragment load down its block to its FIRST product — a fragment several ops read is live from its first consumer to its last, so placing the load at the first consumer makes it live exactly over that window instead of from the prologue. THE GUARDS are the correctness envelope (a load moves past NO op that may write what it reads or touch its fragment, past no barrier or fence, past no call, past no region-holding op; an op stating no effects counts as touching EVERYTHING — fail-closed by construction; a load meeting any guard before a reader stays put; single-reader loads and loads whose next op is already the reader keep their placement). THE GATE is a TARGET PROPERTY, not a shape heuristic: `fragment_load_order` records that a target's compiler runs those loads as stated (Metal yes — the pass runs only there); the microkernel shape reads it through `prefers_unrolled_steps` — a SUM several fragments high or wide is better served UNROLLED (each step's loads sit next to their products) than LOOPED (the loop's rotates re-load through the same placement). THE MEASURED TABLE (the source's, 512×18432×2560 int8, Apple M2 Pro, median of 7): looped as-written 10.66/11.10 ms vs looped+sink 10.94/11.70 (the pass ALONE is 3-5% SLOWER on a looped kernel — the movement is waste until unrolling consumes it); unrolled as-written 10.53/13.67 vs unrolled+sink 9.79/10.23 — NEITHER HELPS ALONE, the win is the COMPOSITION (unrolled walk + sinked loads). Plain (non-matrix) value loads: sinking gained nothing and slowed one setting 1.6% — they stay put (the law is FRAGMENT-scoped, not a general load-motion pass). REGIME: matmul microkernels on a load-placement-faithful target (Metal), written as an UNROLLED sum of fragment products, where a prologue loads the whole fragment grid. ANTI-REGIMES: a LOOPED walk on the same target (sink the loads without unrolling and you pay 3-5% — the source measured it); a target whose compiler already schedules loads itself (the property gate is false — the pass would move loads a scheduler would have moved anyway, or fight its scheduler); loads feeding ONE product (already minimal liveness); a block where an alias/effects-unknown op sits between the load and its first reader (the guard stops the sink — fail-closed is correct, never widen the effect claims to force it). KINSHIP (do not double-count): entries_05 weight-tile-consumption-order owns DATA-LAYOUT repacking at conversion time (weights reordered so consumption is local — R3 moves the LOAD INSTRUCTION, never the bytes; compose); gpu_125 pin-lane-to-quant-sub-block owns pack ORDER at quantize (layout, same distinction); gpu_190 producer-side fusion admission owns op FUSION (merging producers into consumers — different transform, adjacent economics); gpu_163 verify-window-weight-load-amortization owns load SHARING across speculative positions (amortize, not place); gpu_01's sibling-projection fusion owns kernel-BOUNDARY fusion (R3 is inside one block). Grade B+ (the staged pool's strongest scheduling lead; the measured composition table is in-source). NotBenchable-by-platform: the win is Metal register-pressure/scheduling on a GPU microkernel; the validator prices CPU ns/iter and cannot host Metal (the Batch-475/485/493/496/501 posture); the fixture models LIVENESS (fragments held) and the guard set (a writing op / barrier / call between load and reader blocks the sink; the sink happens when the path is clear) with deterministic counters. NO GOAT cells owed, asserted. P113: the source's own landed PR (#2639) — upstream decision content, never a PR. CITE: tracel-ai/cubecl @ 56c1012c5 (= the pin, MIT OR Apache-2.0) — crates/cubecl-opt/src/passes/sink_loads.rs:1-92 (the pass doc + the guarantee list + reader_to_join), crates/cubecl-ir/src/runtime_properties.rs (fragment_load_order), crates/cubecl-tile/src/tile/base.rs (prefers_unrolled_steps), the commit body (the measured 4-setting table). Batch 647 / Plan 666 / Research 662 (the staged atom 'cubecl 56c1012 B+').".to_string(),
            ref_shape: r"// ref_shape: the microkernel prologue loads the WHOLE fragment
// grid, then walks the products. Every fragment is live from the
// prologue to its last reader — register pressure = the whole grid.
// Standalone compile unit.
#![allow(dead_code)]

/// A stand-in fragment: one value plus its load recording.
pub struct Frag {
    pub val: f32,
}

pub struct Liveness {
    /// fragments held simultaneously (the peak register proxy)
    pub peak_held: usize,
    pub held: usize,
}

/// Load the whole grid first, then consume pair by pair.
pub fn prologue_grid(a: &[f32], b: &[f32], k: usize, lv: &mut Liveness) -> f32 {
    let frag_a: Vec<Frag> = a.iter().take(k).map(|&v| Frag { val: v }).collect();
    let frag_b: Vec<Frag> = b.iter().take(k).map(|&v| Frag { val: v }).collect();
    lv.held = frag_a.len() + frag_b.len();
    lv.peak_held = lv.peak_held.max(lv.held);
    let mut acc = 0.0f32;
    for i in 0..k {
        acc += frag_a[i].val * frag_b[i].val;
    }
    acc
}
"
            .to_string(),
            opt_pattern: r#"// opt_pattern: each shared fragment's load sits at its FIRST
// product; the fragment is live exactly over its reader window. The
// guard walk stops the sink at any op that may write what the load
// reads, any barrier/fence, any call, any region holder (an
// unknown-effects op touches everything). The unrolled-walk gate is
// the property pair: fragment_load_order (the target keeps loads as
// stated) x prefers_unrolled_steps (the shape is better unrolled).
// Standalone compile unit.
#![allow(dead_code)]

/// A stand-in fragment: one value.
pub struct Frag {
    pub val: f32,
}

/// A block op the guard walk consults.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BlockOp {
    /// may write what the load reads -> blocks the sink
    MayWrite,
    Barrier,
    Fence,
    Call,
    RegionHolder,
    /// states no effects -> touches EVERYTHING (fail-closed)
    Unknown,
    /// a product reading the fragment -> the sink target
    Product,
}

/// The first op between the load and the fragment's first reader the
/// load cannot pass: `Product` means sink there; a guard op means the
/// load STAYS (fail-closed).
pub fn sink_stop(ops: &[BlockOp]) -> Option<BlockOp> {
    for op in ops {
        match *op {
            BlockOp::Product => return Some(BlockOp::Product),
            BlockOp::MayWrite
            | BlockOp::Barrier
            | BlockOp::Fence
            | BlockOp::Call
            | BlockOp::RegionHolder
            | BlockOp::Unknown => return Some(*op),
        }
    }
    None
}

/// Load-on-first-consume placement: peak liveness = one pair per step.
pub fn sinked_placement(a: &[f32], b: &[f32], k: usize, peak: &mut usize) -> f32 {
    let mut acc = 0.0f32;
    let mut held = 0usize;
    for i in 0..k {
        let fa = Frag { val: a[i] }; // the load sits at the first product
        let fb = Frag { val: b[i] };
        held = 2;
        *peak = (*peak).max(held);
        acc += fa.val * fb.val;
        held = 0;
    }
    acc
}

/// The reference twin (local to this arm): prologue grid, peak = 2k.
pub fn prologue_grid_reference(a: &[f32], b: &[f32], k: usize, peak: &mut usize) -> f32 {
    let frag_a: Vec<Frag> = a.iter().take(k).map(|&v| Frag { val: v }).collect();
    let frag_b: Vec<Frag> = b.iter().take(k).map(|&v| Frag { val: v }).collect();
    *peak = (*peak).max(frag_a.len() + frag_b.len());
    let mut acc = 0.0f32;
    for i in 0..k {
        acc += frag_a[i].val * frag_b[i].val;
    }
    acc
}

#[test]
fn the_guard_walk_blocks_at_every_stopping_op() {
    // clear path: the sink target is the product
    assert_eq!(sink_stop(&[BlockOp::Product]), Some(BlockOp::Product));
    // every guard op between the load and the reader blocks the sink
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
fn sinked_placement_holds_one_pair_not_the_grid() {
    // k=16 fragment pairs: the prologue-grid form holds all 32; the
    // sinked form holds 2 at a time; the arithmetic is identical.
    let mut x = 0x9e3779b97f4a7c15u64;
    let mut vals = Vec::with_capacity(32);
    for _ in 0..32 {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        vals.push(((x >> 40) as f32) / 256.0 - 128.0);
    }
    let (a, b) = (&vals[..16], &vals[16..]);
    let mut grid_peak = 0usize;
    let acc_grid = prologue_grid_reference(a, b, 16, &mut grid_peak);
    assert_eq!(grid_peak, 32, "the prologue grid holds every fragment");
    let mut sinked_peak = 0usize;
    let acc_sinked = sinked_placement(a, b, 16, &mut sinked_peak);
    assert_eq!(sinked_peak, 2, "the sinked form holds one pair");
    assert_eq!(acc_grid, acc_sinked, "the schedule moved, not the arithmetic");
}
"#
            .to_string(),
        },
    ]
}
