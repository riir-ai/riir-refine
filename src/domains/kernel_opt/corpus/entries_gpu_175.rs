//! Batch 437 — the mlx 83-commit window `kernel_opt` tranche (Plan 421 /
//! Research 463; ml-explore/mlx window `c69303b0` -> T0 clone `9cb7f69b`,
//! +84 commits, MIT — decision content only, never a PR). THREE rules —
//! the int8 affine NAX lane's trailing group-axis bias GEMM (the
//! scaffold's group-boundary descaling framing RE-SCOPED at the landing
//! T1 grep: `integer-mma-span-epilogue-dequant`, `gpu_20`, owns the
//! in-group int-exact accumulate + span-boundary dequant), the CUDA split
//! row reduce's second-pass break-even admission, and the class-relative
//! split-K threadgroup budget — plus four count-neutral faces riding their
//! owners in the same commit (the precomputed hi/lo sum limbs ->
//! `entries_gpu_159`; the biased-code -> signed-byte carry-free decode ->
//! `entries_gpu_09`; the int lane's tiles-per-core admission floor ->
//! `entries_gpu_119`; the CPU exp 1.5 * 2^23 anchor -> `entries_gpu_151`).
//! ALL suggestion-only NotBenchable-by-platform (Metal NAX / CUDA
//! occupancy wall metrics — no corpus validator host; the algebra and the
//! admission arithmetic are CPU-testable and ARE the fixture). Fixture
//! preflight: `fixtures/b437_fixtures.rs` standalone-compiled AND executed
//! pre-entry (debug AND -O, 17/17 both postures).
use crate::domains::kernel_opt::KernelRule;

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn entries() -> Vec<KernelRule> {
    vec![
        KernelRule {
            rule_id: "affine-bias-term-trailing-group-axis-mma-hi-lo-sums".to_string(),
            gpu_concept: r#"MECHANISM (quantized-GEMM bias placement; category B — compute): an affine group-quantized GEMM (w = s·e + f per group) owes the bias term f·sum(x) once per (row, group, column); the group-boundary epilogue form pays it as scalar FMAs at EVERY group boundary inside the K loop. The repair moves the WHOLE bias term out of the loop into ONE trailing GEMM over the GROUP axis: the per-group activation sums form a [rows × K/G] operand, the per-group biases a [K/G × N] operand, and a K/G-deep matmul on the matrix unit adds Σ_g f_g·sum_g(x) for every group after the main loop — the in-loop group boundary keeps only the multiplicative scale fold (sx·s·Σ c·e, the span-boundary dequant law gpu_20 owns). THE SOURCE LAW, verbatim (ml-explore/mlx @ 9cb7f69b, mlx/backend/metal/kernels/quantized_nax.h:2466-2469, the qmm_t_nax_staged_impl header comment): 'qmm_t_nax_staged_impl with 8-bit integer MMAs. x comes from affine_quantize_rows as x = sx * c, with rows padded to a multiple of BM. The weights are w = s * e + f, so when a group ends it adds sx * s * sum(c * e). At the end one MMA adds f * sum(x) of all groups.' and the trailing block's own comment (:2650-2651): 'f * sum(x) of all groups, as b * sum(x) + offset * s * sum(x), with sum(x) in hi and lo parts.' — the weight codes are staged SIGNED (the loader 'stores them as signed' / '8-bit values q - offset.', :2354-2355), so the bias splits into the stored bias b and the re-added offset·s term, each its own trailing MMA pair: 'f_op.run(tHi, tB, ct_f);' 'f_op.run(tLo, tB, ct_f);' (:2681-2682) then 'f_op.run(tHi, tS, ct_f);' 'f_op.run(tLo, tS, ct_f);' (:2688-2689) folded by 'fma(float(loader_w_t::offset), ct_f[i], acc);' (:2694). THE PRECISION HALF: the matrix unit consumes the sums in the narrow input type T, so each per-group sum is stored as a hi + lo limb pair at quantize time (:2346-2350, verbatim: 'const float sum = scale * qsum;' 'const T sum_hi = static_cast<T>(sum);' ... 'xt[K_g + g] = static_cast<T>(sum - float(sum_hi));') and the trailing GEMM runs twice (hi, lo) into the same fp32 accumulator — the Dekker limb law entries_gpu_159's fp32-input-hi-lo-two-fp16-mma-columns owns (the precomputed-stored-in-tensor twist is that rule's count-neutral Batch-437 face, landed there, never duplicated here). DECISION CONTENT: (a) a per-group bilinear correction whose two factors are both per-group vectors (bias × activation sum) IS a K/G-deep GEMM — pay it on the matrix unit once after the loop, never as K/G scalar epilogues; (b) the in-loop boundary then carries only the scale fold; (c) a narrow-operand sum needs the hi/lo pair (a single fp16 operand keeps 11 of a fp32 sum's 24 significand bits — the fixture measures hi-only ~2000x worse than hi + lo); (d) the offset of a signed-staged code re-enters as a second trailing pair against the SCALES (w = s·(e − offset) + (b + offset·s), an exact identity), never as a per-element un-bias. OVERFLOW ENVELOPE (a regime condition, not an assumption): the in-group int8 × int8 products sum into int32 exactly while G·127·128 < 2^31 — any group up to 2^17 values, far above the 64/128 groups the lane admits. ⛔ ADJUDICATIONS (dedup greps at landing HEAD, three vocabularies — 'zero-point|bias term|sum(x)', 'int8|dp4a|imma|integer-mma', 'extra mma|group axis|ones column'): the scaffold's first framing (group-boundary int8 MMA with deferred descaling) is OWNED by integer-mma-span-epilogue-dequant (gpu_20, B107 — int fragments per span, dequantize ONCE at the span boundary, the zero-point term a per-span precomputed-sum LOOKUP in the epilogue) and was RE-SCOPED at the landing T1 grep to the residual this rule owns: the bias PLACEMENT as one trailing group-axis GEMM. fp32-pipe-mma-role-split-biased-bf16-operands (gpu_136) pays '(b - 128 s) * sum(x)' once per group in the FP32 epilogue — the per-group scalar form THIS replaces (compose on a kernel with many groups per K). auxiliary-sum-widens-at-add-sites-against-cancellation (gpu_75) owns the PRECISION of accumulating sum(x) (the accumulator type at the add sites) — compose: the sums here are int-exact qsum × scale, and the limb pair carries them across the narrow MMA boundary. signed-activation-codes-drop-dequant-offset-term (gpu_50) ELIMINATES an activation-side offset by signed codes; THIS keeps a weight-side offset and moves it into the trailing GEMM — opposite sides of the operand. factor-affine-quant-scale-out-of-element-loop (gpu_01) factors sum(x) out of a scalar dot — the algebraic ancestor, no matrix unit. offset-block-dot-block-sum-dp4a-correction (gpu_165) pays Σu with a dp4a against ones per block — the scalar-lane twin. magic-anchor-mma-exact-int-float-ffma-epilogue (gpu_106) owns the int->float conversion of the accumulator itself — orthogonal axis. REGIME: affine (scale + bias) group-quantized GEMMs on matrix units with several groups per K (K/G >= 2) and enough rows to fill the tiles (the int lane's own admission — M >= 32 and ~1.5 output tiles per core, the Batch-437 face on gpu_119). ANTI-REGIME: symmetric (bias-free) quantization — no bias term to place; scalar dot paths with no matrix unit (the per-group FMA is already the cheapest form); one group per K (the trailing GEMM degenerates to the epilogue). NotBenchable-by-platform (the win is Metal NAX matrix-unit vs scalar-epilogue throughput — no corpus validator host; the algebra, the limb precision and the bias split are CPU-testable and ARE the fixture b437 R1). UPSTREAM: ml-explore/mlx MIT, PRESENT at the pin (default-on: 'if (!config::get("MLX_ENABLE_INT8_QMM", 1) || ...', mlx/backend/metal/quantized.cpp:1101) — decision content only, never a PR. Source: ml-explore/mlx @ 9cb7f69b (T0 2026-11-28; every quote byte-verified at the clone; new in the c69303b0 -> 9cb7f69b window). Batch 437 / Plan 421 / Research 463. RIDER (Batch 504 external instance, vLLM @ 80cb7043f6e1c8a7554a677054de3c93a3a408d2 #71803 '[Perf][Model] Inkling 2: add the vision linear bias in the SM12x K-group kernels', Apache-2.0, quotes byte-verified at the pin 2026-12-13): the fp32-dense sibling instance — the vision linear bias joins the SAME kernel's epilogue instead of a separate bias pass (the caller `vision.py` drops `out = out + self.bias.float()` entirely): `if Bias is not None: total = _unfused(total) + tl.load(Bias + cols, cols < N, other=0)[None, :]` in the single-pass tile kernel, `total += tl.load(Bias + offs % N)` in the G>1 sum kernel (added ONCE over the summed partials, never per group — the same out-of-the-K-loop placement law this rule owns, at a plain-fp32 tile instead of a quantized group axis). THE NEW ATOM is the rounding-order barrier: the bias add must NOT fold into the tl.dot MMA — `_unfused` is an identity inline-asm move Triton cannot optimize through (`"mov.b32 $0, $1;"`), with the in-source law 'Adding to a tl.dot result folds the addend into its MMA, which changes the rounding order; this keeps the add separate.' — the same reference-rounding discipline gpu_99's dtype-boundary face owns, cited never re-owned. Count-neutral face, Batch 504 / Plan 482 (the 12-13 staged-leads slice; the staging's 'bias-in-K-group' phrasing corrected here — the bias rides the EPILOGUE of the same kernel, after the loop). FACE (count-neutral, Batch 528 / Plan 525 / Research 525 — davidtai/turbonax @ aa0091957f28c48d1923234ad29e6eeda053dca2, Apache-2.0 + MIT components, tip == pin at the T0 clone 2026-12-15 — the INTEGER-DOMAIN instance of this rule's bias-out-of-the-multiply law): qmm_int8 (the 2-bit Prism prefill route) moves the affine bias multiply INTO the integer domain via the activation code-sums — verbatim src/qmm/qmm_int8.zig:12-13: "y[m,n] = SUM_g as[m,g] * (s[n,g]*C[m,n,g] + b[n,g]*rs[m,g])" with "rs[m,g] = SUM_k xq[m,k]" — the bias b[n,g] rides the group's activation-code SUM (an exact int32 per group) instead of a separate float pass, the same trailing-group-axis placement this rule owns with the sum carried in the codes' own domain; the POSTURE is opt-in + LOSSY and their header says so verbatim (qmm_int8.zig:3-5): "OPT-IN, LOSSY int8-activation prefill route ... Unlike every other 2-bit route in this tree it is NOT lossless: the activation is quantized to int8 per 128-group, so committed tokens can differ from the stock path and greedy serial/speculative byte-equality no longer holds" — the disclosed cost the law demands, beside the placement."#.to_string(),
            ref_shape: r"// NAIVE: the bias term rides the group-boundary epilogue — one
// scalar FMA chain per group per output inside the K loop, the
// matrix unit idle while the scalar pipe pays f * sum(x) K/G times.
fn qmm_tile(acc: &mut [f32], dot: &[i32], sx: &[f32], s: &[f32], f: &[f32], xsum: &[f32]) {
    for g in 0..dot.len() {
        acc[0] += dot[g] as f32 * (sx[g] * s[g]); // the scale fold
        acc[0] += f[g] * xsum[g]; // the bias, per group, scalar
    }
}".to_string(),
            opt_pattern: r"// FIXED: the loop keeps only the scale fold; the bias for ALL
// groups is one trailing K/G-deep GEMM on the matrix unit, the
// sums carried as narrow hi + lo limbs, the signed-code offset a
// second trailing pair against the scales.
fn qmm_tile(acc: &mut [f32], dot: &[i32], sx: &[f32], s: &[f32], b: &[f32], hi: &[f16], lo: &[f16], offset: f32) {
    for g in 0..dot.len() {
        acc[0] = (dot[g] as f32).mul_add(sx[g] * s[g], acc[0]); // in-loop
    }
    let tb = mma_group_axis(hi, b) + mma_group_axis(lo, b); // b * sum(x)
    let ts = mma_group_axis(hi, s) + mma_group_axis(lo, s); // s * sum(x)
    acc[0] = offset.mul_add(ts, acc[0] + tb); // f = b + offset * s
}".to_string(),
        },
        KernelRule {
            rule_id: "few-outputs-split-second-pass-break-even".to_string(),
            gpu_concept: r"MECHANISM (split admission for a few-output reduction; category E — parallelism): a looped row reduce (one block per output, the block loops over the reduced rows) starves the machine when the OUTPUT count is small — n_out × threads can sit far below what fills the GPU. The repair splits each output's rows over `splits` blocks that write partials, then a second COMBINE pass reduces the partials — and the decision content is the THREE-BOUND ADMISSION that decides whether the split pays at all: (1) a machine-fill TARGET — split only up to the count that reaches SPLIT_TARGET_THREADS total threads (ceil(target / (n_out × threads))); (2) a minimum WORK per split block — never fewer than SPLIT_MIN_ROWS rows per block (non_row_reductions / SPLIT_MIN_ROWS caps the count); (3) a BREAK-EVEN FLOOR on the split count — fewer than SPLIT_MIN_SPLITS blocks per output do NOT split at all, because the second pass (one more launch + a partials round trip) is a fixed cost a 2- or 3-way split cannot recover. THE SOURCE LAW, verbatim (ml-explore/mlx @ 9cb7f69b, mlx/backend/cuda/reduce/row_reduce.cu:289-294): '// Split the looped row reduce to reach SPLIT_TARGET_THREADS threads, with at' / '// least SPLIT_MIN_ROWS rows per block. Fewer than SPLIT_MIN_SPLITS blocks per' / '// output do not pay for the second pass.' / 'constexpr size_t SPLIT_TARGET_THREADS = 1 << 17;' / 'constexpr size_t SPLIT_MIN_ROWS = 16;' / 'constexpr size_t SPLIT_MIN_SPLITS = 4;' and the admission (:386-391): 'size_t splits = std::min(' / '(SPLIT_TARGET_THREADS + total_threads - 1) / total_threads,' / 'args.non_row_reductions / SPLIT_MIN_ROWS);' / 'if (splits >= SPLIT_MIN_SPLITS && args.non_row_reductions <= INT32_MAX) {' / 'args.chunk = (args.non_row_reductions + splits - 1) / splits;' / 'args.splits = (args.non_row_reductions + args.chunk - 1) / args.chunk;'. TWO HYGIENE CLAUSES ride the admission: (a) the split count is RE-DERIVED from the rounded-up chunk (splits = ceil(rows / chunk)) so no split block is ever empty — launching the requested count with ceil(rows / splits)-row chunks strands an empty trailing block whenever (splits − 1)·chunk >= rows (9 rows over 4 splits: chunks of 3 cover it in 3 blocks, the 4th is empty — the fixture's sweep counts the naive form's empties and asserts the re-derived form has none); (b) the split is REFUSED past INT32_MAX rows because 'LoopedElemToLoc takes the first row of a split as an int.' (:383) — an index-width guard on the ADMISSION, not in the kernel. The partials live in the ACCUMULATOR type ('Dtype partials_type = std::is_same_v<A, float> ? float32 : out.dtype();' :412 — the store-narrow-once face the sec tranche's accumulate-in-accumulator-type-narrow-once-at-store owns) and the combine pass is one warp per output striding the splits in fixed order (row_reduce_combine, :270-285). DECISION CONTENT: split the REDUCED axis across blocks only when (i) the outputs leave the machine under-filled, (ii) every split keeps a work floor, and (iii) the split count clears the second-pass break-even — else run the single pass; re-derive the count from the chunk; guard the index width at admission. ⛔ ADJUDICATIONS (both directions, dedup greps 'second pass|break-even|few outputs|SPLIT_MIN', 'split-k|splitk', 'row reduce|reduction axis'): row-dot-split-inner-axis-block-reduce (gpu_06, B44) owns the MAPPING change — split the reduction axis inside ONE block per output when outputs are few (lanes stride, block-reduce); THIS is the ADMISSION for the MULTI-BLOCK split that needs a second pass, and its break-even floor is exactly what the in-block split never pays; that rule's B108 rider (the capped-occupancy TIE) is the measured anti-regime this floor guards — compose. splitk-width-shape-need-gate (gpu_37) sizes a GEMM split-K width from occupancy + K-heaviness (two floors, no break-even refusal, no second-pass pricing). splitk-tier-ladder-per-tier-ceiling-min-partition-inputs (gpu_117) walks tiered tg/core asks for a GEMM split depth with per-partition input floors — the min-work bound is the shared genus; the second-pass break-even floor, the chunk re-derivation and the index-width guard are not there. splitk-reduce-one-launch-slice-order-pinned (gpu_67) owns the combine pass as ONE launch with the order pinned — THIS decides whether that pass exists. two-pass-partial-reduction-inter-dispatch-barrier (gpu_116) owns the barrier between the two passes. REGIME: reductions over a long reduced axis with few outputs (row/column sums, norms, small-batch statistics) on GPUs where one block per output under-fills the machine. ANTI-REGIME: many outputs (n_out × threads >= the target — one pass already fills); short reduced axes (rows / 16 < 4 — the floor refuses); capped-occupancy postures with no spare blocks (gpu_06's B108 TIE). NotBenchable-by-platform (the win is CUDA occupancy wall time — no corpus validator host; the admission arithmetic, the non-empty-split invariant and the fixed-order combine are CPU-testable and ARE the fixture b437 R2). UPSTREAM: ml-explore/mlx MIT, PRESENT at the pin — decision content only, never a PR. Source: ml-explore/mlx @ 9cb7f69b (row_reduce.cu, the split new in the c69303b0 -> 9cb7f69b window; quotes byte-verified at the clone). Batch 437 / Plan 421 / Research 463.".to_string(),
            ref_shape: r"// NAIVE: either never split (few outputs starve the machine), or
// split whenever the grid is small — a 2- or 3-way split pays a
// second launch + a partials round trip it cannot recover, and the
// requested count can strand an empty trailing block.
fn plan_row_reduce(n_out: usize, threads: usize, rows: usize) -> (usize, usize) {
    let target = 1 << 17;
    let splits = (target + n_out * threads - 1) / (n_out * threads);
    if splits > 1 {
        let chunk = (rows + splits - 1) / splits;
        return (splits, chunk); // (splits - 1) * chunk may be >= rows
    }
    (1, 0)
}".to_string(),
            opt_pattern: r"// FIXED: the three-bound admission — machine-fill target, a work
// floor per split block, a break-even floor on the split count —
// the count re-derived from the chunk, the index width guarded.
const SPLIT_TARGET_THREADS: usize = 1 << 17;
const SPLIT_MIN_ROWS: usize = 16;
const SPLIT_MIN_SPLITS: usize = 4;

fn plan_row_reduce(n_out: usize, threads: usize, rows: usize) -> (usize, usize) {
    let total = n_out * threads;
    let splits = ((SPLIT_TARGET_THREADS + total - 1) / total).min(rows / SPLIT_MIN_ROWS);
    if splits >= SPLIT_MIN_SPLITS && rows <= i32::MAX as usize {
        let chunk = (rows + splits - 1) / splits;
        return ((rows + chunk - 1) / chunk, chunk); // no empty block
    }
    (1, 0) // under the break-even: the single pass
}".to_string(),
        },
        KernelRule {
            rule_id: "class-relative-split-cap-min-partition-work".to_string(),
            gpu_concept: r"MECHANISM (split-K threadgroup budget keyed by the KERNEL CLASS's per-threadgroup duration; category E — parallelism): a split-K launcher caps how many threadgroups the split may create per GPU core, and the cap is not a machine constant — it scales with how long ONE threadgroup runs. A kernel class whose threadgroups finish faster (the int8 integer-MMA lane) gets a LOWER threadgroups-per-core budget than the fp lane over the same output tiles, and a longer K (more work per threadgroup) RAISES the fp budget: the split's overheads (the partial round trip, the accumulate pass, the wave tail) are paid per threadgroup, so the budget a split may spend tracks the work each threadgroup amortizes them over. THE SOURCE LAW, verbatim (ml-explore/mlx @ 9cb7f69b, mlx/backend/metal/quantized.cpp): the int lane (:1156-1157) '// K partitions for qmm_int_nax. Its threadgroups finish faster than the fp' / '// ones, so it splits only up to about 4 threadgroups per GPU core.' with 'int max_tgs = cores > 0 ? 4 * cores : 64;' (:1162) and 'while ((split_k < 8) && (tiles * split_k * 2 <= max_tgs) &&' / '(K % (split_k * 2 * k_align) == 0) && (K / (split_k * 2) >= 256)) {' (:1164-1165); the fp lane (:1499-1500) '// About 6 threadgroups per GPU core, more for long K, at most 256.' / 'max_tgs = std::min(256, 6 * cores * std::max(K, 2048) / 2048);' with '// Double up to 4 while the grid stays within max_tgs threadgroups and every' / '// partition keeps at least 256 columns.' / 'while ((split_k < 4) && (tiles * split_k * 2 <= max_tgs) &&' (:1503-1505). THE TWO KNOBS ARE INDEPENDENT and the source sets them in OPPOSITE directions: the int lane takes the SMALLER tg/core budget (4·cores vs 6·cores·max(K, 2048)/2048, capped 256) but the DEEPER split ceiling (8 vs 4) — the budget prices per-threadgroup overhead against per-threadgroup duration, the ceiling bounds the partial-accumulate depth; both lanes share the min-partition-work floor (every partition >= 256 K columns) and the group alignment (K % (2·split·max(64, group_size)) == 0 — a partition never cuts a quantization group); an unreported core count falls back to 64 (int) / 256 (fp). The fixture pins the source's own numbers: 12 tiles on 10 cores at K = 4096 split 2 on the int lane and 4 on the fp lane; one tile at K = 16384 splits 8 (int) vs 4 (fp). DECISION CONTENT: (a) key the split-K tg/core budget to the kernel class's per-threadgroup duration (faster class -> smaller budget; longer K -> larger budget, bounded); (b) keep the split-count ceiling a separate knob; (c) hold a min-work-per-partition floor and a group-aligned partition in every class. ⛔ ADJUDICATIONS (dedup greps 'threadgroups per (GPU )?core|tg/core|max_tgs', 'split-k|splitk', 'min partition|inputs per partition|partition floor'): splitk-tier-ladder-per-tier-ceiling-min-partition-inputs (gpu_117, B268) is the NEAREST kin — tiered (tg/core trigger, min inputs per partition, per-tier ceiling) asks, truncated by GPU FAMILY; it shares the genus (tg/core budget + min-partition floor + doubling) and THE DELTA this rule owns is the KEY — the budget varies with the KERNEL CLASS's threadgroup duration (int vs fp over the same tiles) and with K (the fp budget's max(K, 2048)/2048 scale), where gpu_117's tiers are fixed per family and keyed by grid narrowness; compose: a launcher can run gpu_117's ladder per class with the class-relative budget as each tier's tg/core trigger. splitk-width-shape-need-gate (gpu_37) sizes the width from occupancy + K-heaviness (no per-class budget). few-outputs-split-second-pass-break-even (this file) admits a REDUCTION split by a break-even floor on the split COUNT — the sibling admission law for a different kernel. target-tile-split-k-deterministic-two-dispatch (gpu_18) owns the two-dispatch structure the split runs on. stream-k-grid-capped-at-useful-work-quanta (B253) prices persistent grids by work quanta, not threadgroup count. REGIME: split-K launchers carrying MORE THAN ONE kernel class over the same output tiling (int vs fp lanes, quantized vs dense) on GPUs that report a core count. ANTI-REGIME: a single kernel class (one budget suffices — gpu_117's ladder); persistent stream-K grids (the work quanta, not the tg count, are the budget). NotBenchable-by-platform (the win is Metal NAX occupancy wall time; the two partition functions are pure integer arithmetic, CPU-testable, and ARE the fixture b437 R3). UPSTREAM: ml-explore/mlx MIT, PRESENT at the pin — decision content only, never a PR. Source: ml-explore/mlx @ 9cb7f69b (quantized.cpp; the int lane new in the c69303b0 -> 9cb7f69b window; quotes byte-verified at the clone). Batch 437 / Plan 421 / Research 463.".to_string(),
            ref_shape: r"// NAIVE: one tg/core budget for every kernel class — the fast int
// lane is split as deep as the fp lane, its short threadgroups
// cannot amortize the per-threadgroup split overhead.
fn k_partitions(tiles: i32, k: i32, k_align: i32, cores: i32) -> i32 {
    let max_tgs = 6 * cores; // same budget for int and fp
    let mut split = 1;
    while split < 8 && tiles * split * 2 <= max_tgs && k % (split * 2 * k_align) == 0 {
        split *= 2;
    }
    split
}".to_string(),
            opt_pattern: r"// FIXED: the budget follows the class's threadgroup duration —
// int ~4 tg/core, fp ~6 tg/core scaled by K (<= 256) — the ceiling
// a separate knob, every partition >= 256 columns, group-aligned.
fn k_partitions_int(tiles: i32, k: i32, k_align: i32, cores: i32) -> i32 {
    let max_tgs = if cores > 0 { 4 * cores } else { 64 };
    split_doubling(tiles, k, k_align, max_tgs, 8)
}

fn k_partitions_fp(tiles: i32, k: i32, k_align: i32, cores: i32) -> i32 {
    let max_tgs = if cores > 0 { 256.min(6 * cores * k.max(2048) / 2048) } else { 256 };
    split_doubling(tiles, k, k_align, max_tgs, 4)
}

fn split_doubling(tiles: i32, k: i32, k_align: i32, max_tgs: i32, ceiling: i32) -> i32 {
    let mut split = 1;
    while split < ceiling
        && tiles * split * 2 <= max_tgs
        && k % (split * 2 * k_align) == 0
        && k / (split * 2) >= 256
    {
        split *= 2;
    }
    split
}".to_string(),
        },
    ]
}
