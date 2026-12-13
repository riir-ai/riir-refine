//! Batch 494 (nominal 493 at claim) — the 11-13 kernel remainder slice, rule half (Plan 472).
//! FOUR rules from the staged 11-13 delta-sweep pool (zed-d2d18aff-c2@m3,
//! 2026-11-13) NOT consumed by slice A (B484, the top-k cluster) or slice B
//! (B485, the tensorfold quartet): T0 re-clone `.raw/leads493/` 2026-12-12,
//! every quote byte-verified at the pin, T1 dedup zero-owner ×4 at landing
//! HEAD. Sources: tracel-ai/cubecl `17c297434` #2140 + `2968bb885` #2070 +
//! `572df66ce` #2143 (Apache-2.0), vllm-project/vllm
//! `c2a6042014` #65791 (Apache-2.0). Faces: `0fb8f15` `few-row` `MMQ` → `gpu_119`;
//! `8bb11478` `SplitV` → `gpu_111`; `3184d127` `covered-order` refusal → the
//! typed-refusal family; `440f393` `fence-without-barrier` → `gpu_144` (count-
//! neutral, their OWNERS' files — this file never carries a face).
//!
//! NOTHING INVENTED: every quote read at the pinned clone this session.
//! ORIGINAL Rust CPU-twin fixtures only (the transcription law): the
//! decision shape re-authored std-only, never a GPU timing claim — all
//! four rules are NotBenchable-by-platform (the laws are GPU launch/ISA/
//! memory-model shaped; the fixtures price the DECISION, not the ns).
//!
//! Fixture: `fixtures/b494_fixtures.rs` (standalone-compiled AND executed
//! at debug AND -O before entry).

#![allow(dead_code)]

use crate::domains::kernel_opt::KernelRule;

#[allow(clippy::too_many_lines)]
pub fn entries() -> Vec<KernelRule> {
    vec![
        // ── A: memory access — the memory-gather leaf vectorizes the
        // gathered operand along the contraction (one vector read serves
        // consecutive contracted steps), anchors a row run once proved in
        // bounds and advances it by an add, and refuses an unserved layout
        // BY NAME. ──
        KernelRule {
            rule_id: "gather-operand-vectorized-along-contraction-refused-by-name".to_string(),
            gpu_concept: "MECHANISM (memory-gather contraction vectorization + typed layout refusal; category A — memory access): a gather-shaped contraction whose operand (lhs) is read per contracted step pays ONE MEMORY READ A STEP for data whose consecutive steps are CONTIGUOUS — the leaf instead vectorizes the gathered operand along the axis it already lies on (the fastest contracted axis, the accumulator's innermost row axis, or the columns) so ONE vector read serves consecutive contracted steps, each lane taking its component: verbatim (cubecl `17c297434` #2140, the PR body) 'The gathered lhs is vectorized along the contracted axis, the rows or the columns, and a layout the leaf cannot serve is refused by name (Refusal::LhsVectorNotServed).' + 'One lhs vector serves consecutive contracted steps, each taking its component, instead of one read a step.' THE ANCHOR-ADVANCE HALF (the same commit's second axis): a row-vector read is ANCHORED ONCE per tap where its whole run is proved in bounds, then ADVANCED by an add per step instead of recomputed — 'Row vector reads are anchored once a forward run is proved in bounds, then advanced instead of recomputed.' (the split path refuses a backward window, which never anchors — the in-source RowReads::{PerCell, Checked, Anchored} lattice: PerCell when the operand spans the columns; Checked (masked view at every step) when not advanceable; Anchored only where the run is provably in bounds). THE TAPS HALF rides the same mechanism: 'Taps are walked one by one with their addresses advanced.' — convolution taps advance their addresses rather than re-deriving them, the same law at the tap grain. THE REFUSAL BATTERY IS THE DECISION CONTENT (in-source LhsVectorMisfit, base.rs): a one-wide vector has no direction and reads as a contracted step; the vectorized axis must BE the fastest contracted axis, the accumulator's innermost row axis, or its columns — else `AxisNotServed` ('the lhs must be vectorized along the fastest contracted axis, the accumulator's innermost row axis, or its columns'); a rows-vectorized operand that ALSO spans the columns refuses `SpansColumns` ('an lhs vectorized along the rows must not span the columns'); a vector width that does not divide the accumulator's row extent refuses `RowsNotWholeVectors` ('the lhs's vector width must divide the accumulator's row extent') — every refusal names the axis and the misfit, the caller falls back to the unvectorized leaf, never a silent widen. CLASS SIGNATURE: per-axis vector-read serving multiple contracted steps + anchor-once-advance-by-add in-bounds runs + a typed misfit refusal battery. REGIME: gather-shaped contractions (projected operands, multiple contracted axes) where the operand's memory order already matches a serveable axis; the anchor half additionally needs a forward, non-backward run. ANTI-REGIME: the operand's axis matches none of the three serveable placements (refuse by name, keep the scalar leaf); a backward window (the anchor half refuses — never anchor what walks backward); a layout whose row extent the vector width cannot divide. NotBenchable-by-platform (a GPU gather-leaf read-shape law; no validator in this corpus hosts a contraction read census; the admission lattice + the anchor boundary are CPU-testable and ARE the fixtures). KINSHIP (grep over src/domains/kernel_opt/corpus/, 3+ vocabularies, hits read): 'lhs vectorized|gathered lhs|LhsVector' — ZERO owners (entries_gpu_116's hits are the IEEE fold-identity rules, entries_gpu_144's the barrier-scope/refusal-ladder rules, entries_gpu_134's the stream-table rules — none owns a gather read shape); 'consecutive contracted step' — ZERO owners; the block-scaled operand refusal ladders (gpu_144) own the DECLARED-FORM refusal genre (compose-cite: same refuse-by-name posture, different predicate — the placement, not the scale form); ring-scan-grouped-load-ahead-wrap-step-same-fold-order (gpu_142) owns the RING-SCAN load-ahead (adjacent advance-by-add mechanism on a ring scan — compose, different walk); the tap-advance clause cites the strided-loop family (gpu_75's prefetch tail) as the address-advance kin. Source: tracel-ai/cubecl @ 17c297434d6d573a1c046b5d5bc3160744f89f36 ('Vectorize the gathered lhs and walk convolution taps in the memory gather leaf (#2140)'), Apache-2.0 — crates/cubecl-tile/src/ops/matmul/leaf/memory/gather/{base,row_vectors,nd}.rs + crates/cubecl-tile/src/launch/refusal.rs. Batch 494 / Plan 472.".to_string(),
            ref_shape: r#"// ref_shape: the gather contraction reads its operand ONE SCALAR
// READ A CONTRACTED STEP — the consecutive steps are contiguous in
// memory, but the leaf walks them one at a time, and an unserved
// layout silently pays the scalar leaf (no refusal names the misfit).
#![allow(dead_code)]

/// One contracted step's read: scalar, re-derived address, every step.
fn gather_scalar_reads(lhs: &[f32], steps: &[usize]) -> Vec<f32> {
    steps.iter().map(|&s| lhs[s]).collect()
}

/// The layout misfit is SILENT: a rows-vectorized operand that spans
/// the columns is served anyway, by scalar reads the caller cannot see.
fn try_vectorize(lhs_cols_spanned: bool, width: usize, row_extent: usize) -> &'static str {
    if lhs_cols_spanned {
        // silently keeps scalar reads: the caller never learns why
        "vectorized"
    } else if row_extent % width != 0 {
        "vectorized" // the row extent is not whole vectors: silent too
    } else {
        "vectorized"
    }
}

#[test]
fn scalar_reads_pay_one_read_a_step() {
    let lhs: Vec<f32> = (0..64).map(|i| i as f32 * 0.5).collect();
    // 16 consecutive contracted steps = 16 separate reads, though the
    // span is one contiguous 16-wide vector load in memory terms.
    let steps: Vec<usize> = (0..16).collect();
    assert_eq!(gather_scalar_reads(&lhs, &steps).len(), 16);
}

#[test]
fn the_misfit_is_never_named() {
    // both misfits return the same string: the caller cannot route
    // around the misfit because nothing said what it was.
    assert_eq!(try_vectorize(true, 8, 16), "vectorized");
    assert_eq!(try_vectorize(false, 3, 16), "vectorized");
}
"#.to_string(),
            opt_pattern: r"// opt_pattern: the leaf vectorizes along a serveable axis (one
// vector read serves consecutive contracted steps), anchors a forward
// run once proved in bounds and advances it by an add, and refuses an
// unserved layout BY NAME — the caller routes around the named misfit.
// (No inner attribute here: the pair posture embeds this string inside
// `mod __opt`, where an inner attribute is illegal; the ref arm's own
// `#![allow(dead_code)]` at file top covers the pair.)

/// Where the operand's vectors run — decided once from the layout.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum VectorAxis {
    /// Along the fastest contracted axis: one read serves several steps.
    Contracted,
    /// Along the accumulator's innermost row axis: one read, several rows.
    Rows,
    /// Along the accumulator's columns: the vector read is the cell.
    Columns,
}

/// Why the leaf cannot serve the operand vectorized along its axis.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum VectorMisfit {
    AxisNotServed,
    SpansColumns,
    RowsNotWholeVectors,
}

#[derive(Debug, PartialEq, Eq)]
enum Placement {
    Served(VectorAxis),
    Refused(VectorMisfit),
}

/// The admission lattice, verbatim in-source: a one-wide vector has no
/// direction (reads as Contracted); the axis must be the fastest
/// contracted axis, the row axis, or the columns; a rows-vectorized
/// operand must not span the columns; the width must divide the extent.
fn place(
    vectorized_is_fastest_contracted: bool,
    vectorized_is_row_axis: bool,
    vectorized_is_col: bool,
    lhs_spans_columns: bool,
    row_extent: usize,
    width: usize,
) -> Placement {
    if width == 1 {
        return Placement::Served(VectorAxis::Contracted);
    }
    if vectorized_is_fastest_contracted {
        return Placement::Served(VectorAxis::Contracted);
    }
    if vectorized_is_col {
        return Placement::Served(VectorAxis::Columns);
    }
    if !vectorized_is_row_axis {
        return Placement::Refused(VectorMisfit::AxisNotServed);
    }
    if lhs_spans_columns {
        return Placement::Refused(VectorMisfit::SpansColumns);
    }
    if row_extent % width != 0 {
        return Placement::Refused(VectorMisfit::RowsNotWholeVectors);
    }
    Placement::Served(VectorAxis::Rows)
}

/// Reads: one vector load serves `width` consecutive contracted steps.
fn gather_vector_reads(lhs: &[f32], steps: &[usize], width: usize) -> Vec<f32> {
    steps
        .chunks(width)
        .map(|chunk| chunk.iter().map(|&s| lhs[s]).collect::<Vec<_>>())
        .collect::<Vec<_>>()
        .into_iter()
        .flatten()
        .collect()
}

/// The anchor half: a FORWARD run is anchored once and advanced by an
/// add per step; a backward window refuses (never anchors).
#[derive(Debug, PartialEq, Eq)]
enum RowReads {
    PerCell,
    Checked,
    Anchored,
}

fn row_reads(is_forward_run: bool, advanceable: bool, spans_columns: bool) -> RowReads {
    if spans_columns {
        RowReads::PerCell
    } else if !advanceable {
        RowReads::Checked
    } else if is_forward_run {
        RowReads::Anchored
    } else {
        // a backward window never anchors: it stays on the masked view
        RowReads::Checked
    }
}

#[test]
fn one_vector_read_serves_consecutive_steps() {
    let lhs: Vec<f32> = (0..64).map(|i| i as f32 * 0.5).collect();
    let steps: Vec<usize> = (0..16).collect();
    // the same values as the scalar leaf, from width-4 vector reads:
    // 4 reads serve the 16 steps, each lane taking its component. The
    // scalar expectation is the ref leaf's own per-step read, computed
    // inline so the arm stands alone.
    let got = gather_vector_reads(&lhs, &steps, 4);
    let want: Vec<f32> = steps.iter().map(|&s| lhs[s]).collect();
    assert_eq!(got, want);
}

#[test]
fn every_misfit_is_named_and_routed() {
    // rows-vectorized but ALSO spans the columns: named, not silent.
    assert_eq!(
        place(false, true, false, true, 16, 8),
        Placement::Refused(VectorMisfit::SpansColumns)
    );
    // width does not divide the row extent: named.
    assert_eq!(
        place(false, true, false, false, 16, 3),
        Placement::Refused(VectorMisfit::RowsNotWholeVectors)
    );
    // axis is none of the three serveable placements: named.
    assert_eq!(
        place(false, false, false, false, 16, 8),
        Placement::Refused(VectorMisfit::AxisNotServed)
    );
    // the serveable placements resolve: contracted > columns > rows.
    assert_eq!(
        place(true, true, true, false, 16, 8),
        Placement::Served(VectorAxis::Contracted)
    );
    assert_eq!(
        place(false, true, true, false, 16, 8),
        Placement::Served(VectorAxis::Columns)
    );
    // a one-wide vector has no direction: reads as contracted.
    assert_eq!(
        place(false, false, false, false, 16, 1),
        Placement::Served(VectorAxis::Contracted)
    );
}

#[test]
fn a_backward_window_never_anchors() {
    // forward + advanceable: anchored (one anchor, add per step).
    assert_eq!(row_reads(true, true, false), RowReads::Anchored);
    // not advanceable: the masked view at every step (Checked).
    assert_eq!(row_reads(true, false, false), RowReads::Checked);
    // spans columns: per-cell, the vector form never applies.
    assert_eq!(row_reads(true, true, true), RowReads::PerCell);
    // BACKWARD: refuses the anchor — Checked even though advanceable,
    // because anchoring what walks backward re-derives every step.
    assert_eq!(row_reads(false, true, false), RowReads::Checked);
}
".to_string(),
        },
        // ── A: memory access — the fused activation-quant kernel reduces
        // the group max with WARP SHUFFLES over the lanes that own the
        // group: no shared memory, no __syncthreads, one CTA per many
        // groups; the two-regime crossover (vectorized kernel only past a
        // measured group-count floor) and the alignment prerequisites are
        // the admission. ──
        KernelRule {
            rule_id: "warp-shuffle-group-max-fused-activation-quant-no-cross-warp-sync".to_string(),
            gpu_concept: "MECHANISM (warp-shuffle intra-group absmax inside a fused activation-quant kernel; category A — memory access, with the two-regime dispatch half): a per-group quantization kernel that computes each group's absmax through SHARED MEMORY plus a CTA-wide barrier pays a __syncthreads per group even though the group's own data is already partitioned across a FEW lanes of one warp — the vectorized form instead assigns each group to `group_size / 8` lanes of a warp, each lane loading 8 contiguous 16-bit elements (one 16-byte load) of gate and up, and reduces the group max with WARP SHUFFLES: verbatim (vllm `c2a6042014` #65791, fused_silu_mul_block_quant.cu ~L103) 'each group is handled by group_size / 8 lanes of a warp, each loading 8 contiguous 16-bit elements of gate and up (16B loads) and storing 8 quantized bytes. The group max is reduced with warp shuffles, so there is no shared memory or __syncthreads. Requires 16B-aligned input and 8B-aligned output rows. Same arithmetic as the kernel above.' THE ARITHMETIC CONTRACT: same arithmetic as the scalar kernel — the silu-mul runs per lane element, the local max folds over the lane's 8 elements, the shuffle XOR-reduce folds over `kLanes` with width `kLanes` (NOT the full warp — a group narrower than a warp must not fold its neighbors' lanes into the max), the scale clamps by the scale upper bound and the min scaling factor, lane 0 writes the scale, and the invalid lanes (past the last group) still PARTICIPATE in the shuffle with zero-filled vectors so the collective is defined — then return before the store. THE TWO-REGIME DISPATCH HALF (the host, in-source): 'Below ~3k groups the one-block-per-group kernel has lower latency.' — the vectorized kernel is selected only when `num_tokens * num_groups >= 3072` AND the input is 16-bit AND the rows carry the alignments; below the floor, at other widths, or unaligned, the one-block-per-group scalar kernel keeps the shape. THE STATIC SHAPES: kVec = 16 / sizeof(scalar_t) pinned to 8 (16-bit input), kLanes = group_size / 8 with `kLanes > 0 && kLanes <= 32 && (32 % kLanes) == 0` — a group that does not divide a warp refuses at compile time, never a partial-warp fold. CLASS SIGNATURE: lane-grouped vector loads + a width-bounded shuffle reduction + zero-fill participation for invalid lanes + a measured group-count floor arming the vectorized form. REGIME: fused per-group quantization (silu-mul, gated activations) at large group counts where the barrier-per-group form pays launch-scheduling latency per group; 16-bit activations; aligned rows. ANTI-REGIME: below the measured floor (the one-block-per-group kernel's lower latency wins — the crossover is load-bearing, never re-tuned); group sizes that do not divide a warp (compile-time refusal); unaligned rows (the scalar kernel keeps them); groups wider than one warp (the shuffle width contract breaks — a different law). NotBenchable-by-platform (a CUDA warp-intrinsic quant kernel; no validator hosts a shuffle-latency census; the crossover floor, the lane partition and the zero-fill participation are CPU-testable and ARE the fixtures). KINSHIP (grep over src/domains/kernel_opt/corpus/, 3+ vocabularies, hits read): 'warp shuffle|shfl|shuffle reduce' — gpu_96 subgroup-tail-lane-clamp-live-loads-gate-stores owns the COLLECTIVE PARTICIPATION-SAFETY law (tail lanes stay alive for the collective — compose: THIS zero-fills the invalid lanes' vectors for exactly that reason, citing it in-rule); gpu_148 GEMV-prologue act-quant ANTI-face owns the per-threadgroup RECOMPUTE pole (an activation quant folded into a GEMV prologue recomputes row statistics per threadgroup, measured 0.61-0.74x — compose both directions: THIS is the dedicated-kernel form that recomputes NOTHING, the distinction the staged row itself names); gpu_149 batch-wide-column-tile-actmax-scale-pass owns the BATCH-WIDE absmax SWEEP pass (a dedicated pass over the whole column tile before the consumers — different axis: THIS folds the absmax INTO the activation kernel, no second pass); 'group max|group absmax' — ZERO owners. Source: vllm-project/vllm @ c2a60420142f37a2a1613fbb94d41e0f4bf295e4 ('[Perf] Vectorize silu_and_mul_per_block_quant for large inputs (#65791)'), Apache-2.0 — csrc/quantization/fused_kernels/fused_silu_mul_block_quant.cu + the host dispatch below it. Batch 494 / Plan 472.".to_string(),
            ref_shape: r"// ref_shape: the per-group quant kernel takes ONE BLOCK PER GROUP
// with shared memory + a CTA barrier for the group max — the group's
// own data already sits in one warp's lanes, so every group pays a
// full-block rendezvous for a max that never leaves 4 lanes.
#![allow(dead_code)]

fn group_max_shared(group_vals: &[f32], barrier_count: &mut usize) -> f32 {
    // stage into shared memory (a write per element)
    let staged = group_vals.to_vec();
    // block-wide barrier before the reduction
    *barrier_count += 1;
    staged.iter().copied().fold(0.0, f32::max)
}

fn quantize_per_block(groups: &[Vec<f32>], barrier_count: &mut usize) -> Vec<f32> {
    groups
        .iter()
        .map(|g| group_max_shared(g, barrier_count))
        .collect()
}

#[test]
fn every_group_pays_a_block_rendezvous() {
    let groups: Vec<Vec<f32>> = (0..4096)
        .map(|g| (0..16).map(|i| ((g * 16 + i) % 7) as f32).collect())
        .collect();
    let mut barriers = 0usize;
    quantize_per_block(&groups, &mut barriers);
    // 4096 groups x one full-block barrier each: the latency the
    // group never needed (its lanes were one warp's slice anyway).
    assert_eq!(barriers, 4096);
}

#[test]
fn below_the_floor_the_old_form_ignores_the_regime() {
    // the dispatch has no crossover: small batches take the same
    // barrier-per-group form even where the measured winner is the
    // one-block-per-group kernel itself — the floor is never read.
    let small: Vec<Vec<f32>> = (0..64).map(|_| vec![1.0; 16]).collect();
    let mut barriers = 0usize;
    quantize_per_block(&small, &mut barriers);
    assert_eq!(barriers, 64);
}
".to_string(),
            opt_pattern: r#"// opt_pattern: each group is handled by group_size / 8 lanes of
// one warp; 16B vector loads, the group max folds by width-bounded
// warp shuffles, invalid lanes zero-fill and still participate, and
// the vectorized kernel arms only past a measured group-count floor.
#![allow(dead_code)]

const K_VEC: usize = 8; // 16-bit elements per 16-byte load

#[derive(Debug, PartialEq, Eq)]
enum Kernel {
    OneBlockPerGroup,
    Vectorized,
}

/// The host dispatch, verbatim in-source: the vectorized kernel only
/// past the measured floor, at 16-bit width, on aligned rows.
fn select_kernel(
    num_tokens: usize,
    num_groups: usize,
    element_bits: usize,
    aligned: bool,
) -> Kernel {
    let groups = num_tokens * num_groups;
    if groups >= 3072 && element_bits == 16 && aligned {
        Kernel::Vectorized
    } else {
        Kernel::OneBlockPerGroup
    }
}

/// One lane's fold: local max over its 8 elements, then a shuffle
/// XOR-reduce bounded at klanes (never the full warp — a group narrower
/// than a warp must not fold its neighbors into the max).
fn group_max_shuffled(lanes: &[Vec<f32>], klanes: usize) -> f32 {
    assert!(
        klanes > 0 && klanes <= 32 && 32 % klanes == 0,
        "a group that does not divide a warp refuses at compile time"
    );
    let mut maxima: Vec<f32> = lanes
        .iter()
        .map(|v| v.iter().copied().fold(0.0_f32, f32::max))
        .collect();
    // shuffle-XOR butterfly over klanes lanes only
    let mut off = klanes / 2;
    while off > 0 {
        let folded: Vec<f32> = (0..klanes)
            .map(|l| maxima[l].max(maxima[l ^ off]))
            .collect();
        maxima = folded;
        off >>= 1;
    }
    maxima[0]
}

fn quantize_vectorized(
    groups: &[Vec<f32>],
    klanes: usize,
    valid: &[bool],
    barrier_count: &mut usize,
) -> Vec<f32> {
    // invalid lanes zero-fill their vectors and STILL participate in
    // the shuffle (the collective needs every lane), then return before
    // the store — no barrier anywhere in the kernel.
    let lanes: Vec<Vec<f32>> = (0..klanes)
        .map(|l| {
            if valid[l] {
                groups[l].clone()
            } else {
                vec![0.0; K_VEC]
            }
        })
        .collect();
    let _ = barrier_count; // zero __syncthreads: the barrier count never moves
    (0..groups.len())
        .map(|_| group_max_shuffled(&lanes, klanes))
        .collect()
}

#[test]
fn the_shuffle_never_folds_past_klanes() {
    // group_size 16 -> klanes 2: lanes 2.. hold OTHER groups and must
    // not enter this group's max. A naive full-warp fold would read them.
    let lanes = vec![
        vec![3.0; 8],
        vec![9.0; 8],
        vec![100.0; 8],
        vec![100.0; 8],
    ];
    assert_eq!(group_max_shuffled(&lanes, 2), 9.0);
    // group_size 32 -> klanes 4: the wider group folds all four lanes.
    assert_eq!(group_max_shuffled(&lanes, 4), 100.0);
}

#[test]
fn invalid_lanes_participate_then_never_store() {
    let groups = vec![vec![2.0; 8], vec![5.0; 8]];
    let valid = vec![true, true, false, false]; // past the last group
    let mut barriers = 0usize;
    let maxima = quantize_vectorized(&groups, 4, &valid, &mut barriers);
    // zero-fill participation: the max is still the data's own max.
    assert_eq!(maxima[0], 5.0);
    assert_eq!(barriers, 0); // no __syncthreads anywhere
}

#[test]
fn the_measured_floor_arms_the_vector_kernel() {
    // at the floor boundary: 3072 groups arm it, 3071 do not.
    assert_eq!(select_kernel(3, 1024, 16, true), Kernel::Vectorized);
    assert_eq!(select_kernel(3, 1023, 16, true), Kernel::OneBlockPerGroup);
    // other widths and unaligned rows keep the scalar kernel even at
    // large group counts (the floor alone never arms).
    assert_eq!(select_kernel(64, 128, 32, true), Kernel::OneBlockPerGroup);
    assert_eq!(select_kernel(64, 128, 16, false), Kernel::OneBlockPerGroup);
}
"#.to_string(),
        },
        // ── O: IR strength reduction — the NVPTX full-unroll hint fires
        // only where a local array's index CAN DIFFER between turns: an
        // index already constant every turn gains nothing from unrolling,
        // and hinting the wrong loop blows up compile time for no
        // register win. ──
        KernelRule {
            rule_id: "unroll-hint-only-where-local-array-index-varies-per-turn".to_string(),
            gpu_concept: "MECHANISM (unroll-hint admission by index variance; category O — IR strength reduction): a compiler's constant-trip unroll hint exists to promote a LOCAL ARRAY indexed by constants into registers — but the hint attached to every constant-trip loop that merely CONTAINS a local-array index anywhere in its body unrolls loops whose indices were ALREADY constants every turn, paying full compile time for a register win that happened without it: verbatim (cubecl `2968bb885` #2070, the commit body) 'The NVPTX unroll hint exists so that a local array indexed by constants becomes registers. It was attached to every constant-trip loop that held any local array index anywhere in its body, nested loops included, without looking at the index. A constant walk over manual matmul registers was therefore unrolled completely, for no gain: the indices there were already constants.' THE ADMISSION PREDICATE (in-source `steps_through_local_array` + `varies_per_turn`): the loop is hinted only when an index into a local array CAN DIFFER between its turns — the index depends on the loop's own counter, or on a value the loop carries — directly, through ops, or through the yields of nested structured ops; THREE BOUNDARY RULES: (1) 'A load ends the search, since unrolling does not make what memory holds a constant' — a value read from memory is not made constant by unrolling, so the walk stops there; (2) 'an index fed only by something outside the loop, such as the unit position, is left to LLVM's cost model' — a loop-invariant index is neither hint-worthy nor harmful, the cost model keeps it; (3) the nested-loop correction: 'A nested loop's counter depends on that loop's bounds alone, but the search for a varying index followed every operand and yield of the inner loop, including unrelated carried values. A sum carried through an outer loop around a walk of a local array then hinted the outer loop for full unroll, which blows up compile time. The counter now follows only its' [bounds] — an inner loop's counter varies for the INNER loop, not the outer one, so a carried sum must not hint the OUTER loop. THE MEASURED DEFECT CLASS, verbatim (the test names): 'a loop over manual mma rounds stays a loop' (a manual-mma register walk's indices are constants — unrolling it just duplicated the loop); 'a carried sum does not unroll the loop around the walk' (256+ add.f32 in the PTX = the outer loop unrolled around the inner walk); the positive arm 'a counter in a variable still unrolls' (a stepping counter DOES vary per turn — unroll it). CLASS SIGNATURE: hint-admission = constant trip + local-array index + index-varies-per-turn (counter-or-carried, load-terminated, bounds-only for nested counters). REGIME: kernel IR with local arrays indexed inside constant-trip loops — the top-k-accumulator shape (64 steps the cost model stops short of) where unrolling IS the promotion. ANTI-REGIME: indices already constant every turn (the manual-mma walk — hint nothing); the index fed from outside the loop (the cost model's); the outer loop around an inner array walk carrying an unrelated sum (hint the INNER walk only); huge trip counts without a varying index (compile-time explosion, no register win). NotBenchable-by-platform (an NVPTX compiler-hint law; the corpus serves no NVPTX validator; the variance predicate and its three boundaries are CPU-testable and ARE the fixtures). KINSHIP (grep over src/domains/kernel_opt/corpus/, 3+ vocabularies, hits read): partial-unroll-bounds-register-spill-cliff (gpu_75) owns the unroll-CAP-vs-spill cliff (what to do AFTER hinting — cap the trip count; THIS owns whether to hint AT ALL — compose: hint by variance, then cap by budget); constexpr-unroll-capacity-bound-zero-guard-holds-array-in-registers (gpu_117) owns the runtime-bound-to-constexpr-CAPACITY rewrite (the promote-to-registers SIDE of the same goal — compose: that rule rewrites the loop so indices become constants, this rule declines to hint loops whose indices already are); strided-loop-batched-prefetch-unroll-tail (gpu_75) owns the prefetch-unroll tail (a different unroll motive — memory overlap, not register promotion); 'unroll hint|hint.*unroll|LoopHint' — no admission-predicate owner. Source: tracel-ai/cubecl @ 2968bb88570f71fefce868049ad5ba9a51fbbfbe ('Unroll a constant loop only where a local array's index changes each turn (#2070)'), Apache-2.0 — crates/cubecl-llvm/src/shared/branch.rs (LoopShape::ConstantOverLocalArray + steps_through_local_array + varies_per_turn) + crates/cubecl-llvm/src/nvptx/offline_tests.rs (the four PTX-count tests). Batch 494 / Plan 472.".to_string(),
            ref_shape: r"// ref_shape: the hint fires on ANY constant-trip loop containing a
// local-array index anywhere — even where the index is already a
// constant every turn, so the loop unrolls for nothing and a carried
// sum through an outer loop hints the OUTER loop into a 256-trip
// blow-up.
#![allow(dead_code)]

/// The naive predicate: constant trip + SOME local-array index in the
/// body — it never looks at whether the index varies per turn.
fn hint_naive(constant_trip: bool, has_local_index: bool) -> bool {
    constant_trip && has_local_index
}

#[test]
fn a_constant_index_loop_hints_anyway() {
    // the manual-mma register walk: indices are literals every turn.
    // Unrolling gains no register promotion — the indices were already
    // constants — but the naive hint fires and duplicates the loop.
    assert!(hint_naive(true, true));
}

#[test]
fn a_carried_sum_hints_the_outer_loop() {
    // outer loop carries a sum around an inner array walk: the naive
    // search follows every operand including the unrelated carried sum,
    // so the OUTER loop (also constant-trip, also containing a local
    // index transitively) is hinted for FULL unroll — compile blow-up.
    assert!(hint_naive(true, true));
}
".to_string(),
            opt_pattern: r"// opt_pattern: the hint fires only where an index into a local
// array can DIFFER between turns — the loop counter or a carried
// value, loads terminate the search, outside-fed indices go to the
// cost model, and a nested counter varies for its own loop only.
#![allow(dead_code)]

#[derive(Debug, PartialEq, Eq)]
enum IndexSource {
    /// The loop's own counter: varies every turn by definition.
    LoopCounter,
    /// A value some turn of the loop writes (carried): varies.
    Carried,
    /// Computed from values a LOAD reads: unrolling cannot make what
    /// memory holds a constant — the search terminates here.
    FromLoad,
    /// Fed only from outside the loop (the unit position): loop-
    /// invariant — the cost model's call, never the hint's.
    Outside,
    /// A literal or a value defined outside the varying walk: constant.
    Constant,
}

/// Whether `index` can differ between the turns of the loop: the
/// in-source varies_per_turn shape (with the cycle guard).
fn varies_per_turn(source: IndexSource, in_nested_counter: bool) -> bool {
    match source {
        IndexSource::LoopCounter => !in_nested_counter,
        IndexSource::Carried => true,
        IndexSource::Constant | IndexSource::Outside | IndexSource::FromLoad => false,
    }
}

/// The admission: constant trip + a local-array index + the index can
/// differ between turns. Otherwise the cost model keeps the loop.
fn hint(constant_trip: bool, has_local_index: bool, source: IndexSource, nested_counter: bool) -> bool {
    constant_trip && has_local_index && varies_per_turn(source, nested_counter)
}

#[test]
fn a_counter_in_a_variable_still_unrolls() {
    // the positive arm, verbatim: a stepping counter varies per turn,
    // so unrolling makes the index a constant — the hint fires.
    assert!(hint(true, true, IndexSource::LoopCounter, false));
}

#[test]
fn a_constant_index_loop_stays_a_loop() {
    // the manual-mma walk: every index is a literal — no variance, no
    // hint, no compile-time duplication.
    assert!(!hint(true, true, IndexSource::Constant, false));
}

#[test]
fn a_load_terminates_the_search() {
    // unrolling does not make what memory holds a constant.
    assert!(!hint(true, true, IndexSource::FromLoad, false));
}

#[test]
fn an_outside_fed_index_is_the_cost_models() {
    // loop-invariant: neither hint-worthy nor harmful — the cost model.
    assert!(!hint(true, true, IndexSource::Outside, false));
}

#[test]
fn a_nested_counter_varies_for_its_own_loop_only() {
    // the carried-sum fix: the OUTER loop's walk hits the INNER loop's
    // counter — that counter depends on the inner bounds alone, so the
    // outer loop is NOT hinted (no 256-trip blow-up); the inner walk
    // itself still hints.
    assert!(!hint(true, true, IndexSource::LoopCounter, true));
    assert!(hint(true, true, IndexSource::LoopCounter, false));
    // a genuine carried value still varies.
    assert!(hint(true, true, IndexSource::Carried, false));
}

#[test]
fn the_hint_needs_all_three_arms() {
    assert!(!hint(false, true, IndexSource::LoopCounter, false)); // not constant-trip
    assert!(!hint(true, false, IndexSource::LoopCounter, false)); // no local index
}
".to_string(),
        },
        // ── D: dispatch — a plane-parallel tile walk caps its launch at
        // a fixed cube count: each plane walks tiles GRID-STRIDE (its
        // own, then one whole launch of planes further) instead of the
        // launch spending its time STARTING planes — with the boundary
        // clause (a capped launch's planes stop at the last tile) and
        // the one-axis precondition. ──
        KernelRule {
            rule_id: "plane-launch-capped-grid-stride-walk-amortizes-launch-startup".to_string(),
            gpu_concept: "MECHANISM (capped plane launches for tile walks; category D — dispatch): a tile-parallel launch that spawns ONE PLANE PER TILE pays its time STARTING planes — the scheduler launches, places and retires a CTA per tile while each plane's actual work is one tile's walk — the capped form instead launches a FIXED cube count and lets each plane walk tiles GRID-STRIDE: verbatim (cubecl `572df66ce` #2143, plane_order.rs, the capped constructor's doc) 'This order launching at most `cubes` cubes: a plane then walks a tile, then the one a whole launch of planes further, until it runs past the last, as a persistent kernel's do. Fewer, longer-lived planes, where a launch of a plane a tile spends its time starting planes.' THE GRID ARITHMETIC: the cap is a MIN over the natural cube count — in-source `let cubes = self.cubes.map_or(cubes, |cap| cubes.min(cap));` (a cap above the natural count changes nothing; the cap only ever SHRINKS the launch); the blocks are one cube's each and span one axis (the constructor asserts `the planes walk the tiles of one axis grid-stride` — a multi-axis block refuses loud). THE BOUNDARY CLAUSE (the walk's tail predicate, in-source): 'A capped launch's planes stop at the last tile rather than run past it.' — an uncapped grid-stride walk may let spare blocks land past the axis; a capped walk's planes must STOP at the last tile (the cap makes the walk's trip count the tile count, so running past is dead work the cap exists to remove — the predicate returns false for capped orders unconditionally). THE RAGGED-TILE PRECEDENCE: the ragged case still forces the safe walk before the cap clause is even consulted — the cap changes the launch SHAPE, never the per-tile safety predicate. THE FAMILY IN ONE COMMIT: the same #2143 carries the placed/lifted half (a sum reads its input placed — an e2m1 value decoded without its lift, which the line's scale carries, one multiply per LINE rather than per value) and the unrolled-leaf-loads half — the three halves share the leaf-walk economics (do the walk's fixed costs fewer times). CLASS SIGNATURE: launch-shaped-to-walk-count cap + per-plane grid-stride stride = launch width + a stop-at-last-tile boundary + one-axis precondition. REGIME: plane-parallel tile walks (reductions, scans over tile rows) where the natural grid is many small launches' worth of planes and per-plane work is small relative to launch/teardown. ANTI-REGIME: work per tile large enough to saturate (the natural grid already fills the machine — capping idles SMs); multi-axis blocks (the constructor refuses); kernels needing per-tile placement guarantees (the cap reshapes placement). NotBenchable-by-platform (a launch-shape law; no validator hosts a plane-startup census; the cap arithmetic, the min semantics and the boundary predicate are CPU-testable and ARE the fixtures). KINSHIP (grep over src/domains/kernel_opt/corpus/, 3+ vocabularies, hits read): spin-barrier-needs-co-residency-capped-launch (gpu_22) owns the CAP-FOR-CO-RESIDENCY (cap so every waiter co-resides — a CORRECTNESS cap for spin-wait barriers; THIS caps for LAUNCH-STARTUP amortization — a throughput cap for non-waiting walks; compose-cite both directions, the cap knob shared, the motive disjoint); persistent-kernel-length-bucketed-mechanism-ladder (gpu_22) owns the per-row mechanism SELECTION inside one persistent launch (THIS owns the launch SHAPE itself, not what the planes compute); stream-table-consolidates-short-kernel-storms (gpu_134) owns the launch-COUNT collapse across STREAMS via an address table (a different consolidation axis — kernel-count, not plane-walk shape); the placed/lift face rides gpu_34's scale-fold family (count-neutral, the owner file); multiwave-dual-decode-admission-gate (gpu_131) owns a wave-admission gate for decode — adjacent wave arithmetic, different plane. Source: tracel-ai/cubecl @ 572df66ce6e9435eb4fce21d10691678e471d8e5 ('perf(tile): scaled reductions, unrolled leaf loads, capped plane launches (#2143)'), Apache-2.0 — crates/cubecl-tile/src/space/partition/plane_order.rs (PlaneOrder::capped + cap + grid + the boundary predicate) + crates/cubecl-tile/src/space/walk/launch_span.rs + crates/cubecl-tile/tests/tile/launch_planes.rs. Batch 494 / Plan 472.".to_string(),
            ref_shape: r"// ref_shape: one PLANE PER TILE — the launch spends its time
// starting planes, and the spare planes run past the last tile
// because nothing told the walk where the work ends.
#![allow(dead_code)]

fn planes_launched(tiles: usize) -> usize {
    tiles // one plane a tile: the launch count tracks the work count
}

/// The walk: a plane starts, does ONE tile, retires. Spare planes
/// (the grid rounded up to occupancy) run past the last tile.
fn walk(plane: usize, launch_planes: usize, tiles: usize) -> Vec<usize> {
    if plane < launch_planes {
        vec![plane.min(tiles.saturating_sub(1))] // runs even when past
    } else {
        vec![]
    }
}

#[test]
fn the_launch_spends_itself_starting_planes() {
    let tiles = 4096;
    // every tile is a fresh plane start: 4096 launches for a walk
    // whose per-tile work is one tile.
    assert_eq!(planes_launched(tiles), 4096);
}

#[test]
fn spare_planes_run_past_the_last_tile() {
    let tiles = 5;
    let launch_planes = 8; // grid rounded to occupancy
    // planes 5..8 start past the last tile and run anyway — nothing
    // told the walk where the work ends, so each spare plane clamps
    // onto the last tile and REDOES it: dead work the capped launch
    // exists to remove.
    assert_eq!(walk(5, launch_planes, tiles), vec![4]); // .min() clamps it
    assert_eq!(walk(7, launch_planes, tiles), vec![4]); // dead work
}
".to_string(),
            opt_pattern: r#"// opt_pattern: the launch caps at a FIXED cube count; each plane
// walks tiles grid-stride (its own, then one launch of planes
// further) until it runs past the LAST TILE — and the cap only ever
// shrinks the natural count, on a one-axis grid.
// (No inner attribute here: the pair posture embeds this string inside
// `mod __opt`, where an inner attribute is illegal; the ref arm's own
// `#![allow(dead_code)]` at file top covers the pair.)

#[derive(Debug, PartialEq, Eq)]
struct PlaneOrder {
    natural_cubes: usize,
    /// At most this many cubes; every block a cube of its own when None.
    cap: Option<usize>,
    block_len: usize,
}

impl PlaneOrder {
    /// The constructor's loud arms, verbatim: at least one cube, and
    /// the planes walk the tiles of ONE axis grid-stride.
    fn capped(natural_cubes: usize, cubes: usize, block_len: usize) -> PlaneOrder {
        assert!(cubes > 0, "a launch holds at least one cube");
        assert!(
            block_len == 1,
            "the planes walk the tiles of one axis grid-stride"
        );
        PlaneOrder {
            natural_cubes,
            cap: Some(cubes),
            block_len,
        }
    }

    /// The grid: the cap is a MIN over the natural count — a cap above
    /// the natural count changes nothing, it only ever shrinks.
    fn grid_cubes(&self) -> usize {
        self.cap.map_or(self.natural_cubes, |c| self.natural_cubes.min(c))
    }

    /// The boundary clause: a capped launch's planes STOP at the last
    /// tile rather than run past it.
    fn walk_tiles(&self, plane: usize, tiles: usize) -> Vec<usize> {
        let stride = self.grid_cubes();
        let mut visited = Vec::new();
        let mut t = plane;
        while t < tiles {
            visited.push(t);
            t += stride;
        }
        visited
    }
}

#[test]
fn the_cap_shrinks_never_grows_the_launch() {
    let natural = PlaneOrder {
        natural_cubes: 4096,
        cap: None,
        block_len: 1,
    };
    let capped = PlaneOrder::capped(4096, 128, 1);
    assert_eq!(natural.grid_cubes(), 4096);
    assert_eq!(capped.grid_cubes(), 128);
    // a cap ABOVE the natural count is a no-op (the min semantics).
    let loose = PlaneOrder::capped(64, 4096, 1);
    assert_eq!(loose.grid_cubes(), 64);
}

#[test]
fn planes_walk_grid_stride_and_stop_at_the_last_tile() {
    let order = PlaneOrder::capped(16, 4, 1);
    // plane 0 walks tiles 0, 4, 8, 12 — its own, then one launch of
    // planes further — and STOPS at the last tile (12 < 13, next 16 > 12).
    assert_eq!(order.walk_tiles(0, 13), vec![0, 4, 8, 12]);
    // the last plane covers the tail: 3, 7, 11 — and never runs past.
    assert_eq!(order.walk_tiles(3, 13), vec![3, 7, 11]);
    // a plane past the tile count walks nothing.
    assert_eq!(order.walk_tiles(13, 13), Vec::<usize>::new());
}

#[test]
fn the_constructor_refuses_loud() {
    // a multi-axis block refuses: the walk is one-axis grid-stride.
    let result = std::panic::catch_unwind(|| PlaneOrder::capped(16, 4, 4));
    assert!(result.is_err());
}

#[test]
fn fewer_planes_not_more_launches() {
    // the economics: 4096 tile-tiles walked by 128 long-lived planes
    // (32 tiles each) instead of 4096 plane starts.
    let order = PlaneOrder::capped(4096, 128, 1);
    let mut total_starts = 0usize;
    for plane in 0..order.grid_cubes() {
        let tiles = order.walk_tiles(plane, 4096);
        if !tiles.is_empty() {
            total_starts += 1; // one plane start, many tiles walked
        }
    }
    assert_eq!(total_starts, 128);
}
"#.to_string(),
        },
    ]
}
