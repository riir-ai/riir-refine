//! Batch 444 — the mlx PR #5017 block-FP8 `kernel_opt` tranche (Plan 427 /
//! Research 459; ml-explore/mlx PR #5017 `tony2037/mlx@fp8-block-qmm` @
//! bb6131ce2715c7be57b5d8cf85283f5fb292cc15, MIT — the verdict pin UNMOVED at
//! the 2026-12-02 T0 shallow clone of the PR head branch: state open /
//! unmerged `await verification`, head sha == the pin, verified via the
//! GitHub API at T0). FOUR rules — the fp8-block CONSUMPTION family's first
//! members (the fp8-adjacent corpus rules were format-coding/load-side
//! only): R1 the new-quant-mode dispatch-completeness refusal (the NaN+OOB
//! CUDA witness; category `D`), R2 the scale-block-wider-than-thread-span
//! chunk law (category `Compute`), R3 the per-expert gather scale stride
//! (category `MoeDispatchBackward`), R4 the per-(gen x mode) kernel-crossover
//! table (category `AutotuneDispatch`). R5 `dequantize-then-accelerated-dense-
//! fallback` FACE-HELD (see the `gpu_159` block — the two-regime weight-side
//! ladder rides the KV pole's owner). THREE count-neutral faces riding their
//! owners in the same commit: F1 the template-reuse-vs-per-variant pole +
//! the accepted-ambiguity contrast -> `superblock-scale-replication-to-
//! subblock-scale-slots` [`gpu_34`]; F2 `scale-dtype-is-not-a-mode-discriminator`
//! -> `tp-rank-inferred-from-scale-grid-ambiguity-refused` [`gpu_98`]; F3 the
//! benchmark-routes-the-missing-path engagement instance -> the
//! `kv-dequant-materialization-batch-threshold-gate` block [`gpu_159`] (the
//! gather path found only when the `MoE` benchmark ran — the R5 face-hold
//! decision rides there too). ALL NotBenchable-by-platform (Metal fp8
//! qmv/qmm latency + NAX-vs-no-NAX prefill live in Apple's Metal stack; the
//! corpus hosts no fp8 kernel — the B425 annotation class, suggestion-only
//! first-class; the refusal gate, the chunk arithmetic, the stride
//! arithmetic and the crossover table are CPU-testable and ARE the
//! fixtures). Fixture arms EMBEDDED in `opt_pattern` (the cascade-green
//! posture) AND the standalone preflight `fixtures/b444_fixtures.rs`
//! executed BEFORE entry (debug AND -O). NOTHING INVENTED — every quote
//! read at the clone at the pin.
use crate::domains::kernel_opt::KernelRule;

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn entries() -> Vec<KernelRule> {
    vec![
        // ── D: dispatch — a new quant mode must be enumerated at EVERY
        // consuming dispatch site; a backend lacking the kernels refuses BY
        // NAME, never falls through a parameter-driven switch into a
        // structurally different layout. ──
        KernelRule {
            rule_id: "new-quant-mode-refused-where-kernels-absent".to_string(),
            gpu_concept: "MECHANISM (new-mode dispatch completeness; category D — dispatch). THE LAW: when a new layout mode joins a parameter-driven quantization switch, it must be enumerated at EVERY consuming dispatch site — a backend that lacks the mode's kernels refuses BY NAME (typed raise naming the mode), never falls through the switch into a structurally different path whose memory layout the mode's bytes do not fit. THE WITNESS IS PRODUCTION-GRADE: before the fix commit, CUDA's kernel selection did not check the new mode — an fp8-block request fell into the AFFINE path (8-bit weights + per-group f32 biases, a different scale layout, no e4m3 tile grid) and produced NaNs + out-of-bounds reads; the fix is the mode gate at the consuming predicates + one explicit raise per backend. THE SOURCE (ml-explore/mlx PR #5017 `tony2037/mlx@fp8-block-qmm` @ bb6131ce2715c7be57b5d8cf85283f5fb292cc15, MIT — the verdict pin UNMOVED at the 2026-12-02 T0 clone; state open/unmerged `await verification`, head sha == pin verified via the GitHub API): (a) THE REFUSAL, verbatim ops.cpp:5002-5006 — \"msg << \"[\" << tag << \"] 'fp8' quantization is not supported on CUDA yet.\"; throw std::invalid_argument(msg.str());\" inside `if (cu::is_available())` — named mode, named backend, typed exception, before any kernel is selected; (b) THE GATES — `validate_fp8_block_params` + `validate_fp8_block_gpu` run at EVERY consuming entry (quantized_matmul :5033-5034, quantize/dequantize, gather_qmm paths), and the mode is threaded as an explicit parameter everywhere (`qmode != QuantizationMode::Fp8` at the crossover call sites, metal/quantized.cpp :2388/:2594); (c) THE TEST CONTRACT mirrors the gate — \"@unittest.skipIf(mx.cuda.is_available(), 'fp8 block quantization NYI on CUDA')\" (test_quantized.py:3293) — the skip predicate names the SAME refusal, so a backend gaining kernels flips the tests on rather than silently mis-running them; (d) THE VALIDATION the fast path demands (ops.cpp:4975-4992): group size 128, one f32/bf16 scale per [128,128] tile, last dim divisible — the mode's OWN contract, checked before dispatch, never assumed from the legacy affine fields. ADJUDICATION vs the gpu_16 family BOTH DIRECTIONS (the verdict's mandatory read): `dispatcher-eligibility-predicate-lags-kernel-capability` (gpu_16) owns the dead-CONSERVATIVE direction — the gate declines what the kernels CAN do, the cost is slowness; `request-shape-decline-mirror-completeness` (gpu_16) owns decline-key completeness for REQUEST-dependent branches of an EXISTING path; THIS owns the NEW-MEMBER direction — the switch predates the enum arm and ADMITS what the kernels cannot READ: memory unsafety, not slowness. The three are the completeness triad (too-conservative / decline-key-incomplete / new-member-admitted); a fourth mode would need all three gates re-checked. REGIME: any parameter/enum-driven backend dispatch (quantization modes, layout modes, capability-gated kernel families) gaining a member that not every backend can read. ANTI-REGIME: closed switches with a total match (the compiler enforces enumeration); backends sharing one kernel family (no per-mode kernels to lack); modes routed at load time with their own load-side refusal (gpu_98's genus). KINSHIPS (adjudicated in-rule): the gpu_16 pair above (compose both directions — the triad, never merge); windowed-parameter-nyi-gate-forces-full-work-fallback (gpu_163 — the NYI-gate law: THIS is the explicit-raise pole of it, the named refusal beats the silent fallback every time); dependency-version-known-wrong-window-refusal (gpu_164 — the version-gated refusal family); ane-int8-matmul-shape-silent-wrong-gate (the silent-wrong family this gate prevents). GREP EVIDENCE (3+ vocabularies at landing HEAD, the T1 re-greps): 'unsupported|fallthrough' quantization-mode owners -> ZERO; 'kernels-absent|mode.*refus' -> ZERO owners; the dispatch-completeness neighbors are exactly the gpu_16 pair (adjudicated above). NotBenchable-by-platform (the witness numbers are CUDA/Metal kernel behavior; the refusal gate, the validation ordering and the skip-predicate contract are CPU-testable and ARE the fixture). P113: every fix-shaped surface is the PR's own landed decision at the pin — outbound-PR surface EMPTY by construction. Source: ml-explore/mlx PR #5017 @ bb6131ce (MIT, root LICENSE verified in-tree). Batch 444 / Plan 427 / Research 459. DEGENERATE-MINIMUM FACE (Batch 518 / Plan 494, count-neutral thin - ggml-org/llama.cpp @ 1e98336, CUDA: specialize mm_ids_helper for n_expert_used == 1 (#34581), MIT, verified at THIS batch T0): a specialization ladder keyed on a small config must cover its DEGENERATE MINIMUM, not only the common values - the mm_ids template dispatch ladder {2, 4, 6, 8, ...} gained case 1 (single-expert decode took the generic path before); the dispatch-completeness triad ladder-membership instance.".to_string(),
            ref_shape: r#"// ref_shape: the mode switch predates the new enum arm. The CUDA
// (or any second-backend) arm falls through to the AFFINE path — 8-bit
// codes with per-group f32 biases — while the request's bytes are an
// e4m3 tile grid: every scale read is garbage (NaN-class), every code
// read walks the wrong layout (OOB-class). Nothing names the refusal.
#![allow(dead_code)]

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum QMode {
    Affine,
    Mxfp4,
    Mxfp8,
    Fp8Block, // the new member: [128,128] tiles, one f32 scale each
}

pub struct Backend {
    pub supports_fp8_block: bool,
}

fn select_kernel(b: &Backend, mode: QMode, scales_per_row: usize) -> &'static str {
    match mode {
        QMode::Affine => "affine_qmm",
        QMode::Mxfp4 | QMode::Mxfp8 => "mxfp_qmm",
        // THE DEFECT: no arm checks `supports_fp8_block`. Fp8Block falls
        // through to the affine kernel — the scale grid ([128,128] tiles,
        // 1 f32 each) is read as per-group biases: NaNs + OOB reads.
        _ => {
            let _ = scales_per_row;
            "affine_qmm"
        }
    }
}

#[test]
fn the_new_mode_falls_through_into_a_foreign_layout() {
    let b = Backend {
        supports_fp8_block: false,
    };
    // The backend cannot read fp8-block, yet the dispatcher hands the
    // request to the affine kernel instead of refusing by name.
    assert_eq!(select_kernel(&b, QMode::Fp8Block, 4), "affine_qmm");
}
"#
            .to_string(),
            opt_pattern: r#"// opt_pattern: the new member is enumerated at EVERY consuming site.
// A backend that lacks the kernels refuses BY NAME — typed error naming
// the mode AND the backend — before any kernel is selected; the mode is
// threaded explicitly into every capability-sensitive call; the test
// contract's skip predicate names the SAME refusal, so a backend
// gaining kernels flips its tests on rather than mis-running them.
#![allow(dead_code)]

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum QMode {
    Affine,
    Mxfp4,
    Mxfp8,
    Fp8Block,
}

pub struct Backend {
    pub supports_fp8_block: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ModeRefused {
    pub mode: &'static str,
    pub backend: &'static str,
}

fn select_kernel(b: &Backend, mode: QMode) -> Result<&'static str, ModeRefused> {
    match mode {
        QMode::Affine => Ok("affine_qmm"),
        QMode::Mxfp4 | QMode::Mxfp8 => Ok("mxfp_qmm"),
        QMode::Fp8Block => {
            // The mode's OWN contract validated before dispatch — never
            // assumed from the legacy affine fields.
            if !b.supports_fp8_block {
                return Err(ModeRefused {
                    mode: "fp8",
                    backend: "cuda",
                });
            }
            Ok("fp8_block_qmm")
        }
    }
}

fn run(b: &Backend, mode: QMode) -> Result<&'static str, String> {
    select_kernel(b, mode)
        .map_err(|e| format!("'{}' quantization is not supported on {} yet.", e.mode, e.backend))
}

#[test]
fn the_backend_lacking_kernels_refuses_by_name() {
    let b = Backend {
        supports_fp8_block: false,
    };
    let err = run(&b, QMode::Fp8Block).unwrap_err();
    assert_eq!(
        err,
        "'fp8' quantization is not supported on cuda yet.",
        "named mode, named backend, before any kernel runs"
    );
    // A capable backend takes the mode's own kernel.
    let b2 = Backend {
        supports_fp8_block: true,
    };
    assert_eq!(run(&b2, QMode::Fp8Block).unwrap(), "fp8_block_qmm");
}
"#
            .to_string(),
        },
        // ── Compute — a scale block wider than a scalar matvec lane's
        // per-thread span chunks the group to the span (or its divisor)
        // instead of widening the register footprint. ──
        KernelRule {
            rule_id: "scale-block-wider-than-thread-span-chunks-the-group".to_string(),
            gpu_concept: "MECHANISM (scale-block/span chunk law; category Compute — register-footprint arithmetic). THE LAW: when a scale BLOCK is wider than a scalar matvec lane's per-thread element span, the loader chunks the block to the span (or its divisor) instead of widening the register footprint — the scale is applied per chunk with the chunk's own partial sums, byte-identical to the whole-block form; when the block fits the span, process whole. THE SOURCE (ml-explore/mlx PR #5017 @ bb6131ce, MIT, pin-verified at the 2026-12-02 T0 clone): fp_quantized.h:766-767, verbatim — 'constexpr int chunk = is_block_scaled<group_size> ? 32 : group_size;' + 'constexpr int nf4 = chunk / 4; // float4 lanes per quant group' — in the fp8-block mode (group_size 128) the per-group scale block is chunked to 32 (the qmv lane span), four chunks per group; the author's own arithmetic in the review thread names the defect the law prevents: 'if qmv_wide process 128 elements at once the register usage for each lane is going to four times more than mxfp8 does' — the mxfp8 modes (group 32) process whole, the block mode (group 128) chunks, ONE template two regimes keyed on the block/span comparison. TWO-REGIME: block ≤ span → process the group whole (mxfp8's group-32 shape); block > span → chunk to the span or its divisor (128 → 32, the divisor so float4 packs stay whole). DISTINCT from the scale-family siblings (adjudicated both directions, the verdict's mandatory reads): `superblock-scale-replication-to-subblock-scale-slots` (gpu_34) adapts the OTHER side — it replicates the scale into sub-block slots so a whole-block CONSUMER contract survives; THIS adapts the consumer's chunk instead; `block-scaled-mma-scale-register-owns-its-rows` (gpu_141/B321-cubecl) owns hardware MMA scale-register ownership — a different dispatch class entirely (tensor-core paths, not scalar qmv lanes). REGIME: scalar (non-MMA) matvec/matmul kernels consuming block-scaled quant layouts where the scale group exceeds the lane span. ANTI-REGIME: MMA paths with hardware scale registers (the gpu_141 class); groups already ≤ the span; consumers whose contract requires whole-group visibility (then it is gpu_34's replication law, not this one). GREP EVIDENCE (T1 at landing HEAD): 'scale-block-wider|chunk-the-group|span-chunk' -> ZERO owners; the nearest kin are the two adjudicated siblings. NotBenchable-by-platform (the 4x register-footprint figure is Metal qmv_wide provenance — the author's review-thread measurement, never a bar; the chunk/divisor arithmetic and the byte-identical result contract are CPU-testable and ARE the fixture). P113: landed decision at the pin, no PR lane. Source: ml-explore/mlx PR #5017 @ bb6131ce (MIT). Batch 444 / Plan 427 / Research 459.".to_string(),
            ref_shape: r#"// ref_shape: the loader processes the whole 128-wide scale block per
// lane — four times the register footprint of the group-32 modes, for
// the same result. Nothing in the loader keys on the block/span ratio.
#![allow(dead_code)]

pub const GROUP: usize = 128; // fp8 block mode
pub const LANES: usize = 32; // the qmv lane span

/// One lane loads its WHOLE group's scales (128 f32 slots).
pub fn lane_scales_whole(scales: &[f32], group: usize) -> Vec<f32> {
    let mut out = Vec::with_capacity(GROUP);
    out.extend_from_slice(&scales[group * GROUP..(group + 1) * GROUP]);
    out
}

pub fn footprint_per_lane() -> usize {
    GROUP // 128 f32 slots held per lane — 4x the group-32 shape
}

#[test]
fn the_whole_block_loads_four_times_the_span() {
    let scales: Vec<f32> = (0..256).map(|i| i as f32).collect();
    let held = lane_scales_whole(&scales, 0).len();
    assert_eq!(held, 128, "the lane holds the whole 128-wide block");
    assert_eq!(footprint_per_lane(), LANES * 4, "4x the group-32 shape");
}
"#
            .to_string(),
            opt_pattern: r#"// opt_pattern: chunk to the span (or its divisor) when the block is
// wider — constexpr keyed on the comparison, exactly the source's own
// shape; the per-chunk partial sums accumulate in order, byte-identical
// to the whole-block form; block <= span processes whole.
#![allow(dead_code)]

pub const GROUP: usize = 128; // fp8 block mode
pub const LANES: usize = 32; // the qmv lane span

/// The source's own law: chunk = block>span ? span : block.
pub fn chunk_for(group: usize, span: usize) -> usize {
    if group > span {
        span
    } else {
        group
    }
}

/// The lane holds ONE chunk; groups are processed in `GROUP / chunk`
/// ordered chunks with the sums folded in chunk order (Issue-940 fold
/// order pinned — the identity holds because each element's scale is
/// applied exactly once either way).
pub fn lane_scales_chunked(scales: &[f32], group: usize) -> (Vec<f32>, usize) {
    let chunk = chunk_for(GROUP, LANES);
    let mut out = Vec::with_capacity(chunk);
    out.extend_from_slice(&scales[group * GROUP..group * GROUP + chunk]);
    (out, GROUP / chunk) // chunks per group
}

pub fn footprint_per_lane() -> usize {
    chunk_for(GROUP, LANES)
}

#[test]
fn the_block_chunks_to_the_span_with_identical_application() {
    let scales: Vec<f32> = (0..256).map(|i| i as f32).collect();
    let (held, chunks) = lane_scales_chunked(&scales, 0);
    assert_eq!(held.len(), 32, "one span-sized chunk per lane");
    assert_eq!(chunks, 4, "four chunks per 128 group");
    assert_eq!(footprint_per_lane(), LANES, "the group-32 footprint");
    // Byte-identical application: the chunk sequence concatenated is the
    // whole block, in order.
    let mut whole = Vec::with_capacity(GROUP);
    for c in 0..chunks {
        whole.extend_from_slice(&scales[c * LANES..(c + 1) * LANES]);
    }
    assert_eq!(whole, scales[..GROUP]);
    // The small-group regime stays whole (mxfp8's shape).
    assert_eq!(chunk_for(32, LANES), 32);
}
"#
            .to_string(),
        },
        // ── MoeDispatchBackward — grouped (per-expert) weights with 2D
        // block scales advance the scale base by the expert's OWN
        // scale-grid count, never a byte-geometry or shared stride. ──
        KernelRule {
            rule_id: "per-expert-scale-stride-advances-by-expert-grid".to_string(),
            gpu_concept: "MECHANISM (grouped-scale stride law; category E — MoE dispatch backward / gather family). THE LAW: grouped (per-expert) weights carrying 2D block scales advance the scale base pointer by the expert's OWN scale-grid count — `ceil(rows / gs) * scales_per_row` — never a byte-geometry stride borrowed from the weight codes and never one shared stride across modes; the weight stride and the scale stride are DIFFERENT derivations (codes pack bytes_per_pack/pack_factor per row, scales tile ceil-rows per group). THE SOURCE (ml-explore/mlx PR #5017 @ bb6131ce, MIT, pin-verified at the 2026-12-02 T0 clone): fp_quantized.h:2528-2530, verbatim — 'const size_t stride_s = size_t(num_scale_rows<group_size>(transpose ? N : K)) * (transpose ? K_g : N_g);' with K_g/N_g = `scales_per_row<group_size>(K)`/`(N)` (:2524/:2526) — consumed at :2567 as 'scales + group * stride_s' in the gather path; beside it the weight stride 'const size_t stride_w = transpose ? N * K_w : K * N_w;' — two derivations, never one. THE INCIDENT CHAIN IS THE FIXTURE MATERIAL: the initial commit MISSED the gather path entirely — found only when the author's MoE benchmark ran (see the benchmark-routes-the-missing-path face on the gpu_159 block) — and the landed test family (test_fp8_block_gather_qmm :3234 + the sorted many-tokens variant :3296) pins the stride by RESULT: gather against the dequantized reference across (rows, cols) x transpose x dtype x sorted/unsorted, so breaking the stride makes the tests fail ('Breaking the per-expert scale stride in gather_qmm_rhs makes the sorted tests fail'). num_scale_rows is ceil for block mode (a [128,128] tile grid over K rows: ceil(K/128) rows of scales) vs size/gs for per-group modes — the SAME multiplier the transpose flips (transpose ? N : K, K_g : N_g). REGIME: grouped/gathered quantized weights with 2D block scales — MoE expert tables, per-batch weight slices, any `scales + expert * stride` base advance. ANTI-REGIME: 1D per-group scales (one stride derivation); ungrouped weights; scale-less layouts. GREP EVIDENCE (T1 at landing HEAD): 'expert-grid|scale-stride-advances|per-expert.*stride' -> ZERO owners (the gather-scale neighbors own a different axis: sparse-gather-scale-at-read-not-table-prepass is read-side hoisting, not base-advance geometry). NotBenchable-by-platform (Metal gather_qmm provenance; the ceil/stride arithmetic and the transpose case table are CPU-testable and ARE the fixture — the stride-break pin is the pre-registered falsifier arm, exactly the source's own test law). P113: landed decision at the pin. Source: ml-explore/mlx PR #5017 @ bb6131ce (MIT). Batch 444 / Plan 427 / Research 459.".to_string(),
            ref_shape: r#"// ref_shape: the gather path advances the scale base by the WEIGHT
// byte stride's geometry (or a single shared count) — for block scales
// over a non-multiple tile grid (ceil rows) that walks past the right
// tiles on the partial rows / transposed case. The weight path is fine;
// the scale base is wrong.
#![allow(dead_code)]

pub const GS: usize = 128;

/// The weight codes' row bytes — the WRONG derivation for scales.
pub fn weight_row_units(rows: usize, pack: usize) -> usize {
    rows / pack // e.g. rows/32 packed units per row
}

/// The defect: scales advanced by the weight-code geometry.
pub fn scale_base_wrong(
    scales: &[f32],
    expert: usize,
    rows: usize,
    pack: usize,
) -> usize {
    expert * weight_row_units(rows, pack)
}

#[test]
fn the_shared_geometry_stride_walks_off_the_tile_grid() {
    // K = 200 rows, N = 256: the true scale grid is ceil(200/128) = 2 rows
    // × 256/128 = 2 per-row = 4 tiles per expert; the weight geometry says
    // 200/32 = 6 units — the advance lands a grid and a half ahead for
    // expert 1.
    let scales = vec![0.0f32; 8 * 4 * 128];
    let base = scale_base_wrong(&scales, 1, 200, 32);
    assert_eq!(base, 6, "expert 1 starts at weight-unit 6");
    // The truth: 2 scale rows * scales_per_row — the base is 4 tiles.
    let truth = 1 * (200usize.div_ceil(GS)) * (256 / GS);
    assert_eq!(truth, 4, "the grid walk lands at tile 4");
    assert_ne!(base, truth, "the wrong stride misses the tile grid");
}
"#
            .to_string(),
            opt_pattern: r"// opt_pattern: two derivations, never one — the weight stride from the
// pack geometry, the scale stride from the expert's own scale grid
// (ceil(rows/gs) * scales_per_row), transpose flipping both sides the
// way the source does; the stride-break falsifier arm pins it.
#![allow(dead_code)]

pub const GS: usize = 128;

pub fn scales_per_row(dim: usize) -> usize {
    dim / GS // group-aligned dims: one scale row per 128
}

pub fn num_scale_rows(dim: usize) -> usize {
    dim.div_ceil(GS) // block mode: the ceil tile grid
}

/// The source's own shape (:2528-2530): stride_s =
/// num_scale_rows(transpose ? N : K) * (transpose ? K_g : N_g).
pub fn scale_stride(rows: usize, cols: usize, transpose: bool) -> usize {
    let (a, b) = if transpose { (cols, rows) } else { (rows, cols) };
    num_scale_rows(a) * scales_per_row(b)
}

pub fn weight_stride(rows: usize, cols: usize, pack: usize, transpose: bool) -> usize {
    let row_units = rows / pack;
    if transpose {
        cols * row_units
    } else {
        rows * (cols / pack)
    }
}

pub fn scale_base(scales_stride: usize, expert: usize) -> usize {
    expert * scales_stride
}

#[test]
fn the_scale_stride_is_the_experts_own_grid() {
    // K=200, N=384, packed 32: weight grid 200*12; scale grid
    // ceil(200/128)=2 rows * 384/128=3 = 6 — two DIFFERENT derivations.
    assert_eq!(weight_stride(200, 384, 32, false), 200 * (384 / 32));
    assert_eq!(scale_stride(200, 384, false), 2 * 3);
    // Transpose flips which side takes the ceil.
    assert_eq!(scale_stride(200, 384, true), 3); // ceil(384/128)=3 rows * 200/128=1 per-row
    // Base advance for expert 1 uses the SCALE stride:
    assert_eq!(scale_base(scale_stride(200, 384, false), 1), 6);
    // STRIDE-BREAK FALSIFIER (the source's own pin): an off-by-one grid
    // (1 scale row instead of ceil 2) moves every later expert's base.
    let broken = num_scale_rows(128) * scales_per_row(384);
    assert_ne!(broken, num_scale_rows(200) * scales_per_row(384));
}
"
            .to_string(),
        },
        // ── AutotuneDispatch — a kernel-family crossover tuned with one
        // mode's kernel inventory does not transfer to a mode lacking that
        // generation's specialized kernels; re-measure per (mode x
        // generation); a non-monotonic M sweep is the detector. ──
        KernelRule {
            rule_id: "kernel-crossover-remeasured-per-mode-generation".to_string(),
            gpu_concept: "MECHANISM (per-(mode x generation) crossover tables; category — autotune/dispatch). THE LAW: a kernel-family dispatch crossover (the M threshold where the matrix kernels take over from the vector kernels) tuned with one mode's kernel inventory does NOT transfer to a mode lacking that generation's specialized kernels — the table is measured per (generation x mode) pair, never inherited, and a NON-MONOTONIC M sweep is the detector that an inherited limit crossed a kernel-inventory cliff. THE SOURCE (ml-explore/mlx PR #5017 @ bb6131ce, MIT, pin-verified at the 2026-12-02 T0 clone): metal/quantized.cpp:89-92, verbatim — '// The limits for gen 17 assume the NAX matrix kernels, modes without them (fp8) switch to the matrix kernels earlier.' + 'get_qmv_batch_limit(int D, int O, metal::Device& d, bool nax_qmm = true)' with 'if (!nax_qmm) { return 11; } else if (D <= 2048 && O <= 2048) { return 33; } ...' — the gen-17 NAX modes return 33/25/13 by size, the no-NAX mode returns the MEASURED 11, and every consuming call site threads the mode explicitly ('qmode != QuantizationMode::Fp8' :2388/:2594). THE INCIDENT IS THE DETECTOR'S PROVENANCE: the review-thread measurement showed the INHERITED gen-15 limits produced a non-monotonic sweep (M=16 318 µs vs M=32 320 µs on 8192x4096) plus the 2048x2048 M=16 62->46 µs cliff ('up to 2.3x faster... with no change at any other M') — the re-measured crossover landed at M=11 and removed the anomaly. COMPOSES specdec-gate-threshold-arch-normalized (the per-ARCH normalization — THIS adds the MODE dimension: per-(gen x mode) tables, never inherited); the dispatch-cliff family; R1 of this batch (the same mode-threading discipline at the crossover call sites). REGIME: kernel-family crossovers on hardware with per-generation specialized kernels (NAX/MMA/AMX-class accelerators) serving multiple quant/layout modes not all of which the generation covers. ANTI-REGIME: single-kernel families (no crossover); modes sharing the full kernel inventory (then the gen table IS the mode table); crossovers already keyed on measured per-mode cells. GREP EVIDENCE (T1 at landing HEAD): 'crossover.*remeasured|per-mode-generation|mode-generation' -> ZERO owners; the arch-normalized specdec gate owns the generation axis only. NotBenchable-by-platform (the 2.3x/62->46 figures are M5 Pro review-thread measurements — decision content, never a bar; the table structure and the monotonicity detector are CPU-testable and ARE the fixture). P113: landed decision at the pin. Source: ml-explore/mlx PR #5017 @ bb6131ce (MIT). Batch 444 / Plan 427 / Research 459.".to_string(),
            ref_shape: r#"// ref_shape: one crossover table inherited across modes. The gen-17
// limits were tuned WITH the NAX matrix kernels; the fp8 mode (no NAX
// kernels) inherits them — the sweep goes non-monotonic: M=16 is SLOWER
// than M=32 because M=16 is still on the slow vector kernels while the
// table says the matrix kernels should have taken over.
#![allow(dead_code)]

pub struct Sweep {
    pub m: usize,
    pub us: f64,
}

/// The inherited table: keyed on generation + size ONLY.
pub fn batch_limit(gen: u32, d: usize, o: usize) -> usize {
    if gen >= 17 {
        if d <= 2048 && o <= 2048 {
            33
        } else if d <= 4096 && o <= 4096 {
            25
        } else {
            13
        }
    } else {
        13
    }
}

#[test]
fn the_inherited_limit_produces_a_nonmonotonic_sweep() {
    // The no-NAX mode's measured wall times at 2048x2048 (review-thread
    // shape): M=16 still on vector kernels (62us), M=32 on matrix (46us).
    let sweep = [
        Sweep { m: 8, us: 70.0 },
        Sweep { m: 16, us: 62.0 }, // INHERITED limit 33: vector kernels
        Sweep { m: 32, us: 46.0 }, // finally switched at 33
        Sweep { m: 64, us: 44.0 },
    ];
    // The cliff: M=16 (below the inherited 33) pays MORE than M=32.
    let m16 = sweep.iter().find(|s| s.m == 16).unwrap().us;
    let m32 = sweep.iter().find(|s| s.m == 32).unwrap().us;
    assert!(
        m16 > m32 * 1.2,
        "non-monotonic: M=16 {m16} vs M=32 {m32} — an inherited crossover"
    );
    assert_eq!(batch_limit(17, 2048, 2048), 33, "the NAX-tuned limit");
}
"#
            .to_string(),
            opt_pattern: r#"// opt_pattern: the table is keyed per (generation x mode) with each
// cell MEASURED — the no-NAX mode carries its own earlier crossover —
// and a monotonicity detector on the sweep flags any cell that hides a
// kernel-inventory cliff.
#![allow(dead_code)]

pub struct Sweep {
    pub m: usize,
    pub us: f64,
}

/// Per-(gen x mode) cells, each measured; nax_qmm = the mode has the
/// generation's matrix kernels (the source's own parameter, threaded at
/// every consuming call site).
pub fn batch_limit(gen: u32, d: usize, o: usize, nax_qmm: bool) -> usize {
    if gen >= 17 {
        if !nax_qmm {
            11 // measured: no NAX kernels — switch much earlier
        } else if d <= 2048 && o <= 2048 {
            33
        } else if d <= 4096 && o <= 4096 {
            25
        } else {
            13
        }
    } else {
        13
    }
}

/// The detector: a healthy sweep is (weakly) monotone downward once the
/// crossover has passed; a mid-sweep rise above 1.2x the later cell
/// flags an inherited limit crossing an inventory cliff.
pub fn sweep_is_monotone(sweep: &[Sweep]) -> Option<(usize, usize)> {
    for w in sweep.windows(2) {
        if w[0].us > w[1].us * 1.2 {
            return Some((w[0].m, w[1].m));
        }
    }
    None
}

#[test]
fn the_per_mode_table_keeps_the_sweep_monotone() {
    assert_eq!(batch_limit(17, 2048, 2048, true), 33, "NAX modes");
    assert_eq!(batch_limit(17, 2048, 2048, false), 11, "the fp8 mode");
    // With the measured cell the same M sweep no longer dips: M=16 is
    // past the crossover (11) and rides the matrix kernels.
    let sweep = [
        Sweep { m: 8, us: 48.0 },
        Sweep { m: 16, us: 46.0 },
        Sweep { m: 32, us: 46.0 },
        Sweep { m: 64, us: 44.0 },
    ];
    assert!(
        sweep_is_monotone(&sweep).is_none(),
        "the re-measured table removes the cliff"
    );
    // And the detector still catches an inherited limit:
    let inherited = [
        Sweep { m: 16, us: 62.0 },
        Sweep { m: 32, us: 46.0 },
    ];
    assert_eq!(sweep_is_monotone(&inherited), Some((16, 32)));
}
"#
            .to_string(),
        },
    ]
}
