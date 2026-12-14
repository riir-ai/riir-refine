//! Batch 521 — the 12-14 delta-sweep staged pool `kernel_opt` half
//! (`entries_gpu_200`; Plan 497; the snapshot §"STAGED LEADS" rows S1 +
//! S3 consumed). Source: ashhart/tensorfold, Apache-2.0 — commit
//! `64cbf11a…` `"mlx_tf: port isolated prefill kernels and bounded
//! scratch layout"` (S1) + commit `43c8ef2f…` `"perf(vulkan_tf): exact
//! prefill, decode, and staging dispatch acceleration"` (S3, the
//! DISPATCH half only; the lifetime half of that commit is sec
//! `submission-outcome-unknown-retains-operands-until-confirmed`
//! territory at the LATER commit `bf6e200a` — compose, never merge).
//! T0 clone `.raw/b521-tensorfold` 2026-12-14 — HEAD `cbb2e25b` ==
//! clone tip, both pin commits verified ancestors of HEAD, S1 an
//! ancestor of the snapshot pin `fb7791df` (its state readable AT the
//! pin), S3 landed AFTER the pin (its anchors read at the S3 commit).
//! The T0 brief's bare anchor paths (`kernels/…`, `src/…`) resolve
//! under `engines/mlx_tf/` (S1) and `engines/vulkan_tf/` (S3); the
//! layer-mlp guard sits at :135-136 (brief said :137); the build arms
//! live in the engine sub-build `engines/mlx_tf/build.zig` (brief said
//! root `build.zig`) — all disclosed, every quote byte-verified at its
//! pin. NOTHING INVENTED: the CPU-twin fixture arms ARE the fixture
//! surface (the transcription law) — both rules are
//! NotBenchable-by-platform (the wins live in Metal tensor-op dispatch
//! shapes and Vulkan command-buffer submission costs the validator
//! cannot host — the Batch-136 taxonomy posture). Fixture:
//! `fixtures/b521_fixtures.rs` (standalone debug AND -O).

#![allow(dead_code)]

use crate::domains::kernel_opt::KernelRule;

#[allow(clippy::too_many_lines)]
pub fn entries() -> Vec<KernelRule> {
    vec![
        // ── S1 — the row-owns-simdgroup K-partition law: when a row
        // tile's SIMD groups are bound to it (slice per simdgroup), the
        // K-partition roots are FIXED per projection class by a shape
        // ladder, the MoE bucket path is guarded to the threadgroup
        // expert table's capacity instead of silently degrading, the
        // cooperative scratch is sized from ROUTED-slot bounds, and the
        // optional prefill kernels compile in a separate unit ──
        // Source: ashhart/tensorfold @ 64cbf11a (S1), Apache-2.0.
        KernelRule {
            rule_id: "simd-group-ownership-k-partition-roots".to_string(),
            gpu_concept: r#"MECHANISM (the row-owns-simdgroup K-partition law; category Dispatch — the K-split shape + the bucket-path admission + the scratch bound ride the launch planner; the scratch bound is MemoryAccess-adjacent, cited there in notes): when a kernel binds each threadgroup SIMD group to its row tile (`slice [[simdgroup_index_in_threadgroup]]` — rows OWN their SIMD groups), the K-axis partition is per-SIMDGROUP, not per-thread: each slice owns one K-partition root range, and the partition's SHAPE must be decided per projection CLASS by a shape ladder, not left to a one-size split. THE SPECIMEN (ashhart/tensorfold @ 64cbf11a1 "mlx_tf: port isolated prefill kernels and bounded scratch layout", Apache-2.0; commit body verbatim: "Keep four K-partition roots when rows own their SIMD groups"): the qk64 batched MoE kernel binds `uint slice [[simdgroup_index_in_threadgroup]]` (kernels/qk_moe_batched.metal:10) and the decode qmv-1 lane picks the K-partition root count by an exact shape ladder (src/model_qk_flags.zig:24-29), the in-source comment naming the classes verbatim "100% contiguous 32-col 128-bit uint4 streaming with empirically optimal K-splitting". THE LADDER TRANSCRIBED EXACT (model_qk_flags.zig:28-36): `is_sk1 = (tiles >= 1024) or (tiles >= 256 and g_cnt >= 32)` → SK=1 zero-barrier, 32 threads (wide projections — lm_head, 2B/27B/30B in_proj per the comment); `is_sk8 = (tiles <= 64 and g_cnt >= 32)` → SK=8, 256 threads ("256..512 SGs!" — narrow out_proj/o_proj/down_proj classes); everything else → SK=4, 128 threads ("192..1028 SGs!" — 0.8B in_proj_all G=16, 1.5B qkv/o, 7B/27B). THE BATCHED-MOE TAIL IS ITS OWN CLASS: a per-expert count of ≤ 16 tokens is a sparse tail that forces SK=4 across ALL four simdgroups regardless of the decode ladder (kernels/qk_moe_batched.metal:39-43, the in-source comment "Sparse tail (<= 16 tokens): SK=4 K-split across all 4 SGs") — the same rows-own-simdgroups binding admits a second admission path keyed on ROW COUNT, and the K-split g-range per slice is `p.G * slice / SK .. p.G * (slice + 1) / SK` (:42-43) so the partition is a CLOSED exact cover of the G axis. THE ROOTS ARE PER-CLASS CONSTANTS, NOT SWEEPS: `float4 roots[SK][4]` (metal:117-120) — the K-partition root array is sized by the CLASS's SK, and the cooperative scratch is sized by the SAME constant (`threadgroup float partial[(SK - 1) * VALUES * 32]`, metal:34; the dual-value variant `partial[2 * (SK - 1) * VALUES * 32]` at :214) — a class's SK, its thread count, its root array and its scratch are ONE decision, never independent knobs. THE MOE BUCKET PATH IS GUARDED TO THE THREADGROUP EXPERT TABLE'S CAPACITY: `pub const moe_bucket_max_experts: usize = 512` (src/model_prefill_layout.zig:4) and the batched bucket path admits only `c.n_routed_experts <= max_bucket_experts` (src/model_layer_mlp.zig:135-136 — the guard is a conjunct of the batched-path admission) — a model with 513 routed experts takes the non-bucketed path instead of the bucket path overflowing (or silently degrading on) a 512-row threadgroup expert table; the guard is part of the admission contract, never an afterthought. THE SCRATCH IS SIZED FROM ROUTED-SLOT BOUNDS: `moeScratch` sizes `max_slots = rows * num_experts_per_tok` (the ROUTED slots) and the sums stride 16-aligned as `((max_slots + 15) / 16) * 16` (model_prefill_layout.zig:21-34) — never rows × n_routed_experts: a 128-row top_k=8 config against a 384-expert model sizes its scratch for 1024 slots, not 49152 (48x less); the full-expert-count sizing is the defect shape. THE OPTIONAL PREFILL KERNELS COMPILE IN A SEPARATE UNIT: the engine sub-build carries a `test-prefill-exact-host` step and Metal-free aarch64-macOS OBJECT arms for the prefill sources (`prefill_compile` from c_api.zig, `prefill_gpu_compile` from prefill_exact_gpu.zig — engines/mlx_tf/build.zig:120, :129-136, :141-147; the commit body "compile optional prefill kernels in a separate library"), so a host without the Metal-linked prefill toolchain still builds and tests the decode path — the prefill kernel set never joins the unit the decode path compiles from. DECISION CONTENT: (a) ROWS-OWN-SIMDGROUPS IS THE ADMISSION PREMISE — the whole law arms only where the kernel binds slices to rows; a warp-per-row or lane-per-row kernel has no per-slice K-root to fix; (b) THE LADDER IS PER PROJECTION CLASS — the SK root count is a function of (tile count, group count) with exact thresholds (transcribed above), the sparse tail its own row-count-keyed class, and the class decision carries the thread count and the scratch size with it; (c) THE BUCKET GUARD IS CAPACITY-EXACT — the threadgroup expert table's capacity (512) bounds the batched path's admission, and beyond it the fallback path runs instead of an overflow or a silent degrade; (d) THE SCRATCH BOUND IS ROUTED-SLOT-EXACT — rows × top_k (+ the 16-aligned sums stride), never the full expert count; (e) OPTIONAL KERNELS ARE SEPARATE UNITS — a missing prefill toolchain costs the prefill lane, never the decode build. REGIME: Metal tensor-op (simdgroup-matrix) kernels whose K axis partitions across the threadgroup's simdgroups; per-projection-class decode ladders; MoE batched paths with a threadgroup-resident expert table; scratch planners that must not size from the full expert cardinality. ANTI-REGIME: kernels where the K axis reduces WITHIN one simdgroup (no per-slice roots — the butterfly/shuffle families own that); a single fixed SK for every projection class (one size does not fit lm_head and out_proj — the ladder IS the finding); a scratch bound keyed on the full expert count (the defect this law replaces); a bucket path that silently falls back without the capacity guard (silent degrade is the anti-shape — the guard refuses BY CONJUNCT). KINSHIP (greps at authoring HEAD over src/domains/kernel_opt/corpus/, 3+ vocabularies — 'K-partition|K-split|SK=', 'simdgroup_index_in_threadgroup|rows own', 'bucket.*expert|max_bucket|routed-slot|scratch.*slot', every hit read): `fewrow-mma-fragment-matvec-silicon-tiered-dispatch` (entries_gpu_119) owns the few-row admission ladder by SILICON tier (a runtime threshold table per machine class) — THIS owns the K-partition SHAPE per projection class (a static shape ladder, no silicon axis, and the decision is the K-root count + its scratch, never a kernel-family route) — adjacent admission-by-shape axes, compose (a silicon-tiered route can carry a per-class K ladder inside each tier); `launch-heuristic-pinned-to-calibration-arch` (entries_gpu_23) owns the launch HEURISTIC pinned to a calibration architecture (the heuristic's numbers are measured, per-arch) — THIS the K-root ladder keyed on SHAPE (tiles/groups), not calibrated constants — compose (the ladder's thresholds may be calibrated per arch later; the SHAPE-keyed structure is this rule's); `scratch-sizing-shares-dispatch-eligibility-predicate` (entries_gpu_13, B116) owns ONE predicate shared by the allocator's size helper and the encoder's eligibility (drift between them is OOB one way) — THIS the scratch BOUND's content (routed slots, not experts) beside the bucket guard that shares the same admission conjunct family — compose (the guard + the scratch bound are the two statements the shared-predicate rule would bind); the bucket guard's capacity conjunct is the same admission family as `smallest-fitting-slot-class-first-keep-large-for-long`'s slot capacity (entries_gpu_173) only in shape — different axis (expert-table rows, not slot classes), cited not folded. GRADE B−: a shape-keyed dispatch law with a transcribed-exact ladder, a capacity guard, and a scratch bound — all CPU-fixture-testable; suggestion-only, the win lives in Metal dispatch shapes the validator cannot host. NotBenchable-by-platform (Metal tensor-op + Vulkan-free; the Batch-136 taxonomy posture). NO GOAT cells owed, asserted (NotBenchable-by-platform). P113: the engine's own landed commit — decision content, never a PR. Source: ashhart/tensorfold @ 64cbf11a1 (Apache-2.0) — engines/mlx_tf/kernels/qk_moe_batched.metal:10, :34, :39-43, :82, :117-120, :214; engines/mlx_tf/src/model_qk_flags.zig:24-29 (the ladder + comment, verbatim); engines/mlx_tf/src/model_prefill_layout.zig:4, :21-34; engines/mlx_tf/src/model_layer_mlp.zig:135-136 (the bucket guard); engines/mlx_tf/build.zig:120, :129-136, :141-147 (the Metal-free aarch64-macOS object arms); commit body (verbatim sentences). T0 clone .raw/b521-tensorfold 2026-12-14 @ cbb2e25b, S1 verified ancestor of pin fb7791df, quotes byte-verified at the pin. Quotes verbatim at the pin. Batch 521 / Plan 497 (the 12-14 staged pool)."#.to_string(),
            ref_shape: r#"// ref_shape: the K-split shape is ONE global constant (or a
// per-launch sweep) regardless of projection class, the MoE bucket
// path admits any expert count (the threadgroup expert table
// overflows or silently degrades past its capacity), the scratch is
// sized from the FULL expert count, and the optional prefill kernels
// compile into the same unit as the decode path.
#![allow(dead_code)]

/// one K-split for every projection class — lm_head and out_proj
/// take the same partition shape.
const SK: usize = 2;

struct LaunchPlan {
    sk: usize,
    threads: usize,
    scratch_floats: usize,
}

/// the K-partition shape never consults the projection's tile or
/// group count — every class gets the same roots.
fn launch_plan(_tiles: usize, _g_cnt: usize) -> LaunchPlan {
    LaunchPlan {
        sk: SK,
        threads: 128,
        scratch_floats: (SK - 1) * 16 * 32,
    }
}

/// the batched bucket path admits ANY expert count — the threadgroup
/// expert table overflows past its capacity rows (or the path
/// silently degrades without saying so).
const MAX_BUCKET_EXPERTS: usize = 512;

fn bucket_path_admitted(n_routed_experts: usize) -> bool {
    n_routed_experts > 0 // no capacity conjunct — the defect
}

/// the scratch bound is the FULL expert count, not the routed slots.
fn moe_scratch_floats(rows: usize, n_routed_experts: usize, hidden: usize) -> usize {
    let _ = hidden;
    rows * n_routed_experts * 2 // 48x oversized at top_k=8
}

/// the prefill kernels compile INTO the decode unit — a host without
/// the prefill toolchain cannot build the decode path.
fn build_units() -> Vec<&'static str> {
    vec!["decode+prefill" ] // one unit, both kernel sets
}
"#
            .to_string(),
            opt_pattern: r#"// opt_pattern: the K-partition roots are FIXED per projection
// class by the exact shape ladder (the class decision carries the
// thread count and the scratch size with it), the sparse tail is its
// own row-count-keyed class, the bucket path is guarded to the
// threadgroup expert table's capacity by an admission conjunct, the
// scratch is sized from routed-slot bounds with a 16-aligned sums
// stride, and the optional prefill kernels compile in a separate
// unit the decode build never needs.
#![allow(dead_code)]

/// the transcribed-exact ladder: SK=1 wide (zero-barrier), SK=8
/// narrow, SK=4 everything else.
fn k_roots(tiles: usize, g_cnt: usize) -> (usize, usize) {
    let is_sk1 = tiles >= 1024 || (tiles >= 256 && g_cnt >= 32);
    let is_sk8 = tiles <= 64 && g_cnt >= 32;
    if is_sk1 {
        (1, 32)
    } else if is_sk8 {
        (8, 256)
    } else {
        (4, 128)
    }
}

/// the sparse tail is its own class: <= 16 rows forces SK=4 across
/// all slices, regardless of the decode ladder.
fn k_roots_batched(count: usize, tiles: usize, g_cnt: usize) -> (usize, usize) {
    if count <= 16 {
        return (4, 128); // the sparse tail across all 4 slices
    }
    k_roots(tiles, g_cnt)
}

/// scratch follows the class: (SK - 1) * VALUES * 32 floats, or the
/// dual-value variant's 2x.
fn scratch_floats(sk: usize, dual_value: bool) -> usize {
    let base = (sk - 1) * 16 * 32;
    if dual_value { 2 * base } else { base }
}

/// the threadgroup expert table's capacity bounds the batched path —
/// the guard is an ADMISSION conjunct, never a silent fallback.
const MAX_BUCKET_EXPERTS: usize = 512;

fn bucket_path_admitted(n_routed_experts: usize) -> bool {
    n_routed_experts <= MAX_BUCKET_EXPERTS
}

/// the scratch bound is the ROUTED slots: rows * top_k, sums stride
/// 16-aligned — never the full expert count.
fn moe_scratch_floats(rows: usize, top_k: usize, hidden: usize) -> usize {
    let max_slots = rows * top_k;
    let sums_stride = (max_slots + 15) / 16 * 16;
    max_slots * hidden * 2 + sums_stride * 4
}

/// optional prefill kernels live in their own compile unit — the
/// decode build never needs the prefill toolchain.
fn build_units() -> Vec<&'static str> {
    vec!["decode", "prefill_object"]
}
"#
            .to_string(),
        },
        // ── S3 — the batched device-zero law: N device-local state
        // clears submit as ONE command buffer, the fallback admission
        // is PER-BUFFER (availability + alignment + the
        // odd-length/coherent filter, typed never silent) ──
        // Source: ashhart/tensorfold @ 43c8ef2f (S3, the dispatch half),
        // Apache-2.0.
        KernelRule {
            rule_id: "batched-device-zero-single-command-buffer".to_string(),
            gpu_concept: r#"MECHANISM (the batched device-zero law; category Dispatch — the submission shape + the per-buffer admission): a reset that clears N device-local state buffers submits ALL its device-side clears as ONE command buffer — one begin, one commit, one device wait amortizes N fill commands — and the admission of each buffer to that batched fill is PER-BUFFER and TYPED: a buffer reaches the batched fill only when the fill command is available AND its geometry satisfies the fill alignment, and every other buffer routes to a named fallback (host memset for coherent host-mapped memory, chunked staged upload for odd-length or fill-incapable device memory) — never a silent skip, never a per-buffer submission that turns one reset into N round trips. THE SPECIMEN (ashhart/tensorfold @ 43c8ef2fe "perf(vulkan_tf): exact prefill, decode, and staging dispatch acceleration", Apache-2.0; the commit body's dispatch half verbatim: "Clear device-local recurrent state buffers in a single command buffer via vkCmdFillBuffer in Model.reset(), falling back to staged upload when unavailable or unaligned"). THE SUBMISSION SHAPE: `zeroBuffers` (engines/vulkan_tf/src/model_util.zig:67, introduced AT 43c8ef2f) runs ONE admission scan over the buffer set — zero-length skipped, coherent host-mapped buffers memset on the host (no GPU round trip), device-local buffers partitioned into `need_gpu_fill` (fill available AND `(buf.len & 3) == 0`) vs `need_fallback` (everything else, TYPED flags) — then ONE `beginCommandBuffer()` records a fill per admitted buffer, ONE `commit()` + ONE `waitIdle()` (model_util.zig:74-95): the batched submit is the law's content (one submission amortizes N clears). THE PER-BUFFER FALLBACK ADMISSION: a buffer's fill is admitted only when `cmdFillBuffer != null` AND its offset is 4-byte aligned AND its size is 4-byte aligned (or the explicit whole-buffer sentinel — `size != VK_WHOLE_SIZE and (size & 3) != 0` refuses, engines/vulkan_tf/src/gpu_commands.zig:31-36); a fill that returns false (failed command buffer, missing entry point, misaligned geometry) flips THAT buffer to the fallback set INSIDE the batch loop while the batch still commits what was recorded (model_util.zig:77-84) — the fallback is per-buffer, the batch is not poisoned by one ineligible member; the fallback path itself is typed: chunked (1 MiB) zero-page staged upload for device memory, and the odd-length/coherent filter routes coherently — nothing silently drops. THE CALL SHAPE: `Model.reset()` zeroes its five recurrent-state buffers through the batched helper (engines/vulkan_tf/src/model.zig:356-357 — gdn_conv, gdn_state, mamba_conv_state, mamba_ssm_state, short_conv_state), and the singular convenience wrapper `zeroBuffer` routes through the SAME batched machinery (`&.{buf}`, model_util.zig:132) — there is no separate single-buffer submission path that could regress to N round trips. THE SOURCE'S OWN REGRESSION TEST names the law: "zeroBuffers batches device-local clears into one vkCmdFillBuffer submission with fallback" (engines/vulkan_tf/src/exact_accel_gpu_test.zig:129, the mock-Vulkan host test). LINEAGE (compose, never merge): the LIFETIME half of the same acceleration family — operands retained until a submission's outcome is confirmed — is sec `submission-outcome-unknown-retains-operands-until-confirmed` (sec entries_11, Batch 520 R1) at the LATER commit bf6e200a; THIS rule owns the DISPATCH half at 43c8ef2f (the batched submit + the per-buffer admission), the lifetime rule owns WHEN operands may be released — the two compose on one command-buffer lifecycle and neither owns the other's axis. DECISION CONTENT: (a) N CLEARS, ONE SUBMISSION — the reset's device-side clears ride ONE command buffer (one commit, one wait), never one submission per buffer; (b) THE ADMISSION IS PER-BUFFER AND TYPED — availability (the fill entry point), offset alignment, size alignment (the whole-buffer sentinel exempt), and the coherent/odd-length filter partition the buffer set BEFORE any submission; (c) THE FALLBACK IS NAMED AND CHUNKED — host memset for coherent mappings, 1 MiB-chunked staged upload for the rest, per-buffer, inside a batch that still commits its eligible members; (d) THE SINGULAR WRAPPER RIDES THE BATCHED MACHINERY — no second path exists to regress to per-buffer submissions. REGIME: device-local recurrent-state resets (GDN/Mamba/SSM state buffers), any multi-buffer clear over a fill-capable transfer queue, batched device initialization that must not degenerate to per-buffer round trips. ANTI-REGIME: coherent host-mapped buffers (a GPU fill round trip for host-memset-able memory is the anti-shape); zero-length buffers (skip, never a fill command for nothing); a submission whose ONE ineligible buffer cancels the whole batch (the per-buffer admission is the finding's other half — the batch commits its eligible members); unaligned fills forced through (the transfer-queue alignment contract is the refusal boundary, typed). KINSHIP (greps at authoring HEAD over src/domains/kernel_opt/corpus/, 3+ vocabularies — 'fillBuffer|vkCmdFill|zeroBuffers', 'single command buffer|one submission|one commit', 'coherent.*memset|staged upload', every hit read): `reset-state-in-place-fill-never-realloc` (entries_gpu_07) owns the reset ALLOCATION axis (reset in place, never realloc — the buffer identity survives) — THIS the reset SUBMISSION axis (how the clears reach the device); compose (an in-place reset's clears ride this law's batched submit); `batched-downloads-single-sync-cycle` (entries_gpu_26) owns the DOWNLOAD direction (N reads, one sync cycle) — THIS the device-WRITE direction (N clears, one submission) — the same batching law per transfer direction, compose both; `persistent-zeros-source-encoder-copy-clear` (entries_gpu_02) owns the zero SOURCE axis (a persistent zeros buffer copied in, vs fill) — THIS the submission batching + admission axis over whatever zero mechanism the backend offers (the copy-clear rule names the source, this names the batch); `merge-dispatches-into-single-compute-pass` (entries_gpu_26) owns the encoder-level PASS merge (compute passes fused) — adjacent submission-amortization axis, distinct surface (compute dispatches, not transfer fills), cited not folded; the sec `submission-outcome-unknown-retains-operands-until-confirmed` lifetime half cited above, compose never merge. GRADE C+: a dispatch-shape law with a clean admission ladder and a named lineage split; suggestion-only. NotBenchable-by-platform (the win lives in Vulkan command-buffer submission costs the validator cannot host; the admission ladder + the batch-count arithmetic are CPU-fixture-testable and ARE the fixtures). NO GOAT cells owed, asserted (NotBenchable-by-platform). P113: the engine's own landed commit — decision content, never a PR. Source: ashhart/tensorfold @ 43c8ef2fe (Apache-2.0) — engines/vulkan_tf/src/model_util.zig:67-130 (zeroBuffers, introduced at this commit), :132 (the singular wrapper), engines/vulkan_tf/src/model.zig:24 (the re-export), :356-357 (Model.reset's call site), engines/vulkan_tf/src/gpu_commands.zig:31-36 (the fillBuffer refusals, verbatim), engines/vulkan_tf/src/exact_accel_gpu_test.zig:129 (the source's own mock-Vulkan regression test); commit body (the dispatch half, verbatim). T0 clone .raw/b521-tensorfold 2026-12-14 @ cbb2e25b, S3 verified ancestor of HEAD (landed after pin fb7791df — its anchors read at the S3 commit), quotes byte-verified at the commit. Quotes verbatim at the pin. Batch 521 / Plan 497 (the 12-14 staged pool)."#.to_string(),
            ref_shape: r"// ref_shape: every buffer's clear is its OWN submission (N round
// trips for one reset), the fill is forced through without the
// alignment/availability admission (the unaligned fill is a
// transfer-queue contract violation), coherent host-mapped memory
// takes a GPU round trip, and one ineligible buffer poisons the
// whole batch.
#![allow(dead_code)]

enum BufKind { DeviceLocal, CoherentHost, ZeroLen }

struct Buf { kind: BufKind, len: usize, offset: usize }

/// per-buffer submit — N device buffers, N command buffers.
fn reset_round_trips(bufs: &[Buf], submissions: &mut usize) {
    for b in bufs {
        match b.kind {
            BufKind::ZeroLen => {}
            BufKind::CoherentHost => {
                // a GPU round trip for host-memset-able memory
                *submissions += 1;
            }
            BufKind::DeviceLocal => {
                // no admission: the fill goes through regardless of
                // alignment (the unaligned fill violates the transfer
                // contract) — one submission per buffer.
                *submissions += 1;
            }
        }
    }
}

/// one ineligible member cancels the whole batch.
fn batched_or_nothing(bufs: &[Buf]) -> bool {
    bufs.iter().all(|b| b.len % 4 == 0)
}
"
            .to_string(),
            opt_pattern: r"// opt_pattern: the reset's device-local clears ride ONE command
// buffer (one commit, one wait); the admission is per-buffer and
// typed (availability + 4-byte offset/size alignment, the
// whole-buffer sentinel exempt); coherent host-mapped memory
// memsets on the host; zero-length skips; the fallback is a named,
// chunked staged upload that never poisons the batch; the singular
// wrapper rides the same batched machinery.
#![allow(dead_code)]

#[derive(Clone, Copy, PartialEq)]
enum BufKind {
    DeviceLocal,
    CoherentHost,
    ZeroLen,
}

struct Buf {
    kind: BufKind,
    len: usize,
    offset: usize,
}

/// the fill's own refusal ladder — typed, per buffer.
fn fill_admitted(fill_available: bool, b: &Buf) -> bool {
    if b.kind == BufKind::ZeroLen || b.len == 0 {
        return false; // skip, never a fill for nothing
    }
    if !fill_available {
        return false;
    }
    if b.offset % 4 != 0 {
        return false;
    }
    b.len % 4 == 0 // the whole-buffer sentinel would be exempt
}

/// ONE command buffer for every admitted buffer; the fallback set is
/// per-buffer and typed; the batch commits its eligible members.
fn batched_reset(
    bufs: &[Buf],
    fill_available: bool,
    submissions: &mut usize,
    fills_recorded: &mut usize,
    host_memsets: &mut usize,
    staged_uploads: &mut usize,
) -> Result<(), String> {
    let mut recorded = 0usize;
    for b in bufs {
        match b.kind {
            BufKind::ZeroLen => {}
            BufKind::CoherentHost => *host_memsets += 1, // no GPU round trip
            BufKind::DeviceLocal => {
                if fill_admitted(fill_available, b) {
                    recorded += 1;
                } else {
                    *staged_uploads += 1; // the named fallback
                }
            }
        }
    }
    if recorded > 0 {
        *submissions += 1; // ONE begin + ONE commit + ONE wait
        *fills_recorded += recorded;
    }
    Ok(())
}

/// the singular wrapper routes through the SAME batched machinery.
fn reset_one(b: &Buf, fill_available: bool, submissions: &mut usize) -> bool {
    let mut fills = 0;
    let mut memsets = 0;
    let mut uploads = 0;
    batched_reset(&[*b], fill_available, submissions, &mut fills, &mut memsets, &mut uploads)
        .is_ok()
}
"
            .to_string(),
        },
    ]
}
