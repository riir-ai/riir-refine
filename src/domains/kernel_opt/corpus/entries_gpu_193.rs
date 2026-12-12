//! Batch 500 — the `kernel_opt` slice, rule half (Plan 477). ONE rule
//! from the 12-12 delta-sweep staged pool
//! (`.distill/001_mining_queue_snapshot.md`): tensorfold 08d044e4. T0
//! clone `.raw/b500-tensorfold` 2026-12-12, pin ancestor-verified of
//! origin/main (Apache-2.0). EVERY quote byte-verified at the pin;
//! line-envelope drift vs the staged brief recorded in the rule (the
//! V-batched loop is :262-279, the chunk loop opens :192, the
//! shared-footprint block is :114-117). NOTHING INVENTED: ORIGINAL
//! Rust CPU-twin fixtures only (the transcription law) — the rule is
//! NotBenchable-by-platform, no GOAT cells owed (asserted). Fixture:
//! `fixtures/b500_fixtures.rs` (standalone debug AND -O).

#![allow(dead_code)]

use crate::domains::kernel_opt::KernelRule;

#[allow(clippy::too_many_lines)]
pub fn entries() -> Vec<KernelRule> {
    vec![
        // ── MemoryAccess — a wave-uniform operand is NEVER staged
        // per-group: the per-group copy multiplies the scarce LDS
        // budget by the group count for bytes every wave could read
        // straight from global; stage only what varies per group,
        // chunked along dims with alignment-respecting stores ──
        // Source: ashhart/tensorfold @ 08d044e4, Apache-2.0.
        KernelRule {
            rule_id: "uniform-operand-never-staged-per-group".to_string(),
            gpu_concept: r#"MECHANISM (the wave-uniform operand staging law; category A — memory access, staging footprint): an operand shared by EVERY group/wave of a cooperative kernel (wave-uniform — its bytes are identical for every consumer) must NEVER be staged per-group into shared/LDS memory: the per-group copy multiplies the scarce LDS budget by the group count for a value every wave could read directly from global. Stage only what VARIES per group; read uniform operands straight from global through the scalar-pointer/wave-broadcast form (each wave holds its own global pointer and issues scalar wide loads — no cross-thread exchange exists to justify the staging); and chunk what genuinely must be staged (the per-group-varying K) along the dims axis with alignment-respecting stores — a row stride that is only 8-byte aligned cannot carry a 16-byte vector store, so the staging splits the 16-byte vector into two 8-byte stores rather than padding the budget or issuing misaligned writes. THE SPECIMEN (ashhart/tensorfold @ 08d044e4d75dadca6f744f834b2191793e061578 #7556 'perf(hip): reduce LDS and vectorize Flash Next sparse_lanes attention', merged, Apache-2.0 — the HIP Flash-Next sparse_lanes attention): the incumbent staged per-group Q — '__shared__ __attribute__((aligned(16))) float qs[kSparseGroup][kSparseMostDims];' (parent 08d044e4~1:zig/kernels/hip/flashnext/sparse_lanes.hpp:27; kSparseMostDims = 256 per zig/kernels/hip/flashnext/sparse.hpp:10, so qs[G][256] per specialization) — AND staged the full V tile in LDS ('__shared__ __attribute__((aligned(16))) uint16_t kv[kLanesTiles][kSparseTile][kLanesRow];', parent :28). The fix removes qs ENTIRELY: '// Uniform wave-invariant Q pointers let RDNA issue scalar s_load_b128 directly without qs LDS staging.' + 'const int h0 = wave * kQHeads;' + 'const float* qp[kQHeads];' (pin 08d044e4:zig/kernels/hip/flashnext/sparse_lanes.hpp:131-134) — each wave holds per-head scalar pointers into global (out-of-range heads clamp to head 0: 'qp[a] = q_base + (h0 + a < group ? h0 + a : 0) * dims;'), zero Q bytes in LDS. V is never staged: the PV accumulation loads V 2-way batched straight from global ('for (; j + 2 <= tn; j += 2)' over pairs with the single-row tail, feeding 'lanes_accum_v4<kKind, kVHeads>(o, &ps[j][hv0], v0);' / lanes_accum_v8, pin :262-279). The per-group-varying K (what must be staged — every lane folds a different K row) stages in 64-dim chunks ('constexpr int kLanesChunk = 64;', pin :9; kLanesChunkPad = kLanesChunk + 4, pin :10) over 8-byte-aligned uint2 stores: '// Row stride is 136 B (8-byte aligned on odd rows); split the 16-byte vector into two uint2 LDS stores.' (pin :201; the chunk loop :192-204, the brief's :193-213 envelope covering chunk + read) — 136 B is 8-byte aligned and NOT 16-byte aligned (136 % 16 == 8), so a 16-byte LDS store would misalign at odd rows and the split is the only legal wide form. The launch side gates admission on the alignment the chunked stores need: 'const aligned = ((ad(q) | ad(k) | ad(v) | ad(parts_o)) & 15) == 0;' + the admission 'if (kernel == .auto and (cache_kind == 1 or cache_kind == 2) and dims > 0 and @rem(dims, 8) == 0 and aligned)' (zig/src/hip/launches/flashnext.zig:564-565; the brief's :564-585 envelope carries the dispatch through block_threads) — the bitwise-OR-of-addresses form means ONE unaligned pointer poisons the whole gate, and the refused set serves the incumbent sparse_parts kernel byte-identically ('} else try l.go(l.fnx.sparse_parts[wide], ...)', :587). The record contract re-pins the landed per-bucket footprint the law produces: 'sparseLanes("8", "f16", 64, 152, 152, .{ 60, 60, 59, 60 }, 5728),' / 'sparseLanes("12", "f16", 128, 114, 114, .{ 51, 51, 51, 56 }, 6288),' (zig/src/core/contract/hip_records_sparse.zig:35-38 — per-bucket LDS 5728/6288 B + 64/128 threads, the rows the Gate-5 chip-fit test consumes), and the numbers RECONSTRUCT exactly from the varying-only staging shape: lanes8 = ks[32][68] u16 4352 + ps[32][8] f32 1024 + fs/m_sh/l_sh[8] 96 + koffs[32] 256 = 5728; lanes12 = 4352 + ps[32][12] 1536 + 144 + 256 = 6288; the incumbent's 26560 (lanes8) = qs 8192 + kv 16896 + ps 1024 + tree/tops/sums 96 + fs/m/l 96 + keys 256 — the delta is exactly the removed uniform-Q stage (8192) + the removed V stage (16896) + the dropped tree arrays (96) minus the new K chunk (4352). The shared footprint LEFT at the pin is exactly the per-group-varying stage that remains: '__shared__ __attribute__((aligned(16))) uint16_t ks[kSparseTile][kLanesChunkPad];' + '__shared__ __attribute__((aligned(16))) float ps[kSparseTile][kPsStride];' (pin :114-115; the brief's :112-117 envelope adds kSteps above and fs/m_sh/l_sh + koffs below) — K chunks and probabilities, nothing uniform. DECISION CONTENT: (a) the uniform-vs-varying partition is the authoring decision — Q (wave-uniform) reads direct through per-wave scalar pointers, K (per-lane-varying) stages chunked, V (streamed once per consumer) reads direct 2-way batched; (b) the chunk axis is dims with alignment-split stores, never row padding and never a misaligned store; (c) admission is a launch-side alignment gate (16-byte on all four pointers via the OR form + dims % 8 + the auto/kind conjuncts) with a byte-identical fallback kernel; (d) the per-bucket record contract re-pins the landed footprint so a regression reds the chip-fit gate. CLASS SIGNATURE: per-group LDS staging of a wave-uniform operand removed in favor of scalar global reads; chunked per-group-varying staging with alignment-respecting stores; launch-side alignment admission + byte-identical fallback; per-bucket LDS record re-pin. REGIME: cooperative attention kernels on RDNA/HIP-class hardware where a group-count x per-group staging of a uniform operand dominates the LDS budget (the sparse lanes8/lanes12 buckets, long-context prefill — the -7.1% to -8.9% e2e TTFT band). ANTI-REGIME: operands with real cross-thread reuse (gpu_04's gate fires — stage them); per-group-varying operands that must be exchanged (stage them, chunked); async-copy pipelines with their own footprint economy (gpu_09); 16-byte-aligned row strides (a single vector store is legal, no split needed); non-RDNA backends whose wide-load geometry differs. KINSHIP (grep over src/domains/kernel_opt/corpus/, vocabularies 'stage|staging', 'uniform|broadcast', 'per-group|group-count', 'LDS|shared', named owners BOTH directions): smem-staging-gated-by-cross-thread-reuse (gpu_04) owns the WHETHER-to-stage reuse-count gate (stage iff within-workgroup reuse > 1, never-stage the single-read operand) — THIS owns the staging FOOTPRINT axis once staging exists (uniform never per-group, varying chunked): a kernel applies gpu_04's gate to decide staging happens, then THIS law to partition what stages; compose both directions. broadcast-uniform-skip-reduce (gpu_02) owns the WRITE side of thread-uniform values (broadcast, never reduce) — adjacent-distinct: post-reduction uniformity vs THIS load-side staging footprint; compose. smem-broadcast-scalar-then-parallel-scatter (gpu_02) owns the broadcast MACHINERY this law's scalar-pointer form avoids needing — compose. attention-softmax-state-exchange-once-per-block (gpu_110) owns the softmax-state exchange FREQUENCY (how often state crosses smem once it exists) — THIS owns whether a LOAD crosses at all (the operand-staging footprint); compose. dequant-once-per-k-tile-into-shared-memory (gpu_01) + row-tile-amortize-input-load (gpu_01) own the stage-once-consumed-by-many economics at the dequant/tile grain — the same direction (a shared value staged once, never per consumer), THIS at the group grain with the explicit uniform-vs-varying partition; compose both directions. cpasync-multistage-tile-pipeline (gpu_09) owns the cp.async staging RING — the chunked-aligned-K atom composes it (an async-copy backend would stage the same chunked geometry through cp.async; no async-copy backend here — RDNA), compose. GREP EVIDENCE: 'wave-invariant|wave-uniform' -> zero owners; 'staged per-group|per-group stag' -> zero owners; 'uniform.*stage' -> broadcast-uniform-skip-reduce (gpu_02, the reduce side) only; 'LDS' mentions (gpu_04/05/09/101/102/106) carry no uniform-operand footprint axis; 'flashnext|sparse_lanes' -> zero prior coverage. Grade B. NotBenchable-by-platform: the win is HIP/RDNA LDS occupancy + e2e prefill TTFT; the corpus validator prices CPU ns/iter + allocs and cannot price an LDS-footprint change (the Batch-475 scalar-u16-lanes precedent is the taxonomy owner; the Batch-485/493/496 validator-axis disclosure posture); decision content verifiable by inspection — the footprint arithmetic is integer and reconstructs the per-bucket records exactly at the fixture. NO GOAT cells owed, asserted (the plan pre-registered none; the taxonomy read re-asserts it). The deciding HIP cell is tracked as the B500 disclosure (a gfx-class bench re-prices the grade; until it runs the grade stands honest-not-benchmarked, never benchmarked-by-proxy). P113: merged upstream — decision content, never a PR (08d044e4 verified merged into tensorfold main, ancestor-verified at the T0 clone). Source: ashhart/tensorfold @ 08d044e4d75dadca6f744f834b2191793e061578 (#7556, merged), Apache-2.0 — zig/kernels/hip/flashnext/sparse_lanes.hpp + zig/src/hip/launches/flashnext.zig + zig/src/core/contract/hip_records_sparse.zig + zig/kernels/hip/flashnext/sparse.hpp; T0 clone .raw/b500-tensorfold 2026-12-12, pin ancestor-verified of origin/main, quotes byte-verified at the pin, clone removed at the landing commit. Quotes verbatim at the pin. LINE-ENVELOPE DRIFT vs the staged brief, verified at the pin: the V-batched loop is :262-279 (brief :244-259), the chunk loop opens :192 (brief :193-213 as the chunk+read envelope), the shared-footprint block is :114-117 (brief :112-117). Batch 500 / Plan 477."#.to_string(),
            ref_shape: r"// ref_shape: the incumbent stages the WAVE-UNIFORM operand per
// group — every group copies the same Q head slice into its own LDS
// rows (qs[G][256]) and parks the full V tile in LDS too — so the LDS
// budget multiplies by the group count for bytes every wave could
// have read straight from global, and the occupancy wall lands before
// the math does.
#![allow(dead_code)]

pub const GROUPS: usize = 8; // the lanes8 bucket (6/8/12 per silicon)
pub const MOST_DIMS: usize = 256; // kSparseMostDims
pub const TILE: usize = 32; // kSparseTile
pub const LANES_ROW: usize = MOST_DIMS + 8;

pub struct LdsUsage {
    pub qs_bytes: usize, // GROUPS x MOST_DIMS x 4 — uniform, staged per group
    pub kv_bytes: usize, // TILE x LANES_ROW x 2 — the V tile parked in LDS
    pub ps_bytes: usize,
}

pub fn lds_usage_per_group() -> LdsUsage {
    LdsUsage {
        qs_bytes: GROUPS * MOST_DIMS * 4, // 8192 B — identical every group
        kv_bytes: TILE * LANES_ROW * 2,   // 16896 B
        ps_bytes: GROUPS * TILE * 4,
    }
}

// every group re-runs this: stage the same uniform Q slice again.
pub fn stage_uniform_q_per_group(q_slice: &[f32], lds: &mut Vec<f32>) {
    debug_assert_eq!(q_slice.len(), MOST_DIMS);
    lds.clear();
    lds.extend_from_slice(q_slice); // identical bytes, group after group
}
"
            .to_string(),
            opt_pattern: r"// opt_pattern: the uniform operand NEVER stages — each wave holds
// its own scalar pointer into global and issues wide loads directly
// (RDNA s_load_b128); V streams 2-way batched from global into the
// accumulation; only the per-group-varying K stages, chunked along
// dims (64-dim chunks) with alignment-respecting stores — the 136-B
// row stride is 8-byte aligned but NOT 16-byte aligned (136 % 16 ==
// 8), so the 16-byte vector splits into two uint2 stores; the launch
// gates admission on 16-byte-aligned pointers (the OR form: one bad
// pointer poisons the gate) + dims % 8 and falls back byte-identically.
#![allow(dead_code)]

pub const LANES_CHUNK: usize = 64; // the dims-axis chunk
pub const LANES_CHUNK_PAD: usize = LANES_CHUNK + 4; // 68 u16 == 136 B

pub struct WaveUniformQ {
    // per-wave scalar pointers into global — no LDS, no exchange;
    // out-of-range heads clamp to head 0 (the source's own form).
    pub group_heads: usize,
    pub h0: usize,
    pub k_q_heads: usize,
}

impl WaveUniformQ {
    pub fn head_ptr(&self, q_base: usize, dims: usize, a: usize) -> usize {
        let h = self.h0 + a;
        let h = if h < self.group_heads { h } else { 0 };
        q_base + h * dims
    }
}

// alignment split: the row stride is 136 B (8-byte aligned, not
// 16-byte), so the 16-byte vector is stored as two uint2 halves —
// same bytes, aligned at every row.
pub fn split_store_u16x8(row: &[u16; 8]) -> ([u16; 4], [u16; 4]) {
    ([row[0], row[1], row[2], row[3]], [row[4], row[5], row[6], row[7]])
}

// 2-way batched V: two rows per step straight from global, tail row
// scalar.
pub fn batched_v_steps(tn: usize) -> (usize, usize) {
    (tn / 2, tn % 2) // pairs, then the tail
}

pub struct LaunchAdmission {
    pub q: usize,
    pub k: usize,
    pub v: usize,
    pub parts_o: usize, // the four pointer addresses
    pub dims: usize,
    pub cache_kind: u32, // 1 or 2 arms the staged-lane kernel
    pub kernel_auto: bool,
}

impl LaunchAdmission {
    // the source's own predicate: ONE unaligned pointer poisons the OR.
    pub fn aligned16(&self) -> bool {
        (self.q | self.k | self.v | self.parts_o) & 15 == 0
    }

    pub fn admits(&self) -> bool {
        self.kernel_auto
            && (self.cache_kind == 1 || self.cache_kind == 2)
            && self.dims > 0
            && self.dims % 8 == 0
            && self.aligned16()
    }
}
"
            .to_string(),
        },
    ]
}
