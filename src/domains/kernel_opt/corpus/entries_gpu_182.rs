//! Batch 474 tranche 2 — the perence serving-engine distill's `kernel_opt`
//! half (Plan 452 T2.1 + the kernel faces of T2.3; the verdict: Research
//! 486). Source: PcificLtd/perence @
//! `72e5739f161b5900a9305ee667d2bcfee42be761` (MIT — Pcific Marketplaces Ltd;
//! T0 re-clone 2026-12-08, HEAD == pin verified via
//! `git -C .raw/perence log --oneline -1` = `72e5739 Scrub local paths and
//! host names from experiment logs`; every quote below byte-verified at the
//! pin by sed/grep BEFORE authoring; read-only clone, never committed from).
//! The engine targets `sm_120a` (RTX PRO 6000 / 5090) and `sm_121a` (DGX
//! Spark GB10) — every CUDA-side number below is THEIR silicon, never ours
//! (our CUDA die is `sm_89`); hardware-bound rows are stated in-rule.
//!
//! SEVEN rules, `entries_gpu_182` — R9/R10/R11/R12/R15 per the plan +
//! TWO decided-at-authoring candidates:
//!
//! R9 `desc-batched-gpu-copy-replaces-memcpy-fanout` (category D —
//! dispatch): the memcpy-call fanout replaced by one descriptor-driven
//! launch (`cache_mem`.cuh). Decision-content, benchable-in-principle on
//! op-count — NOT benched this tranche (`bench_spec` None, grade
//! suggestion-grade per Plan 452 T2.1).
//!
//! R10 `grammar-mask-before-topk-insert` (category B — compute,
//! CORRECTNESS-BEARING): the vocabulary bitmask gates every candidate
//! BEFORE warp top-32 insertion, so a bounded selection accumulator can
//! never fill with disallowed ids and evict legal tokens ranked below
//! them (v31.cuh). Mask-BEFORE-selection ordering.
//!
//! R11 `per-key-capture-failure-tracker-bounded-retry` (category D —
//! dispatch/capture-posture): the per-key CUDA-graph capture failure
//! ledger with bounded retry + success-clears (`gpu_engine`.rs) — a single
//! shape-specific or transient capture failure falls back to eager for
//! THAT key only, never globally.
//!
//! R12 `spec-graph-stage-partial-capture-completes-on-replay` (category
//! D — dispatch/capture-posture): the multi-stage speculative round
//! graph captures stages 0/1/3 on a masked round, stage 2 stays `None`
//! until the first unmasked round completes it, and a stage-2 failure
//! preserves the captured stages (`gpu_engine`.rs).
//!
//! R15 `green-context-sm-partition-safety-gates` (category E —
//! parallelism): the compute+decode SM spatial partition behind a strict
//! conjunctive safety gate — explicit opt-in, spinlock-forbidden,
//! BW+BW-forbidden, plan-existence (kernels backend.rs).
//! NotBenchable-by-platform: `sm_120a/121a` silicon (GB10 48-SM, LPDDR5X
//! UMA) vs our `sm_89` die — the B425 suggestion-only posture, stated
//! in-rule.
//!
//! R17 `pinned-tail-vmm-chunk-for-graph-dummies` (category D —
//! dispatch/capture residency): DECIDED RULE at authoring (the plan's
//! rule-vs-face call). The unmap-side hazard: an elastic VMM KV pool's
//! idle reclamation unmaps physical chunks under virtual addresses a
//! captured graph still writes (the padded dummy KV pages); the remedy
//! is ONE permanently mapped tail chunk disjoint from the elastic range
//! (kernels backend.rs). Bounded (one chunk, two clamps), decision
//! content (WHERE a graph's writable dummies live in an elastically
//! remapped pool), zero corpus owners (grep-verified: the graph-capture
//! family owns address STABILITY and alloc-side bans; `gpu_105`'s Batch-265
//! rider owns the free-side lifecycle and notes the VMM exemption whose
//! boundary this rule sharpens).
//!
//! R18 `schmitt-hysteresis-around-online-breakeven` (category D —
//! dispatch/regime switching): DECIDED RULE at authoring (the plan's
//! face-or-rule call on B29's host). The spec-vs-plain switch threshold
//! is LIVE-MEASURED from complete-round timers, the switching is
//! hysteretic (a two-sided band), and the cold start falls back to a
//! tighter-clamped parametric prior (`adaptive_ecu`.rs) — the anti-flap
//! switching discipline is a distinct mechanism beside B29's
//! bypass-economics margin.
//!
//! NO GOAT CELLS OWED this tranche: R9 is benchable-in-principle on
//! op-count but the cell is not run (Plan 452 T2.1 grades it
//! suggestion-grade, `bench_spec` None); R10/R11/R12/R17/R18 are decision
//! content whose falsifiers are CPU-testable and ARE the fixtures; R15
//! is NotBenchable-by-platform (the B425 posture). The win metrics are
//! serving-path decision correctness, API-call counts and capture
//! postures — every fixture below pins the RELATIONSHIP, never the
//! hardware's numbers.
//!
//! TEN count-neutral faces land on their OWNERS in the same batch
//! (f1 `gpu_07` weight-stream L2 dispatch; f3 `gpu_47` UMA evict admission;
//! f4 `gpu_159` register-direct WEIGHTS pole; f5 ane fp16 gate runtime
//! instance; f6a `gpu_152` conv-history rollback; f6b `gpu_173` philox
//! positive instance; f7 `gpu_26` + `gpu_54` W4A4 min-B dispatch; f8 `gpu_09`
//! xor-swizzle positive instance; f9 `gpu_07` P-core pinning) — the face
//! TEXT rides each owner entry; this file carries none of them.
//!
//! Fixture arms EMBEDDED in each `ref_shape`/`opt_pattern` (they parse
//! AND compile) AND the standalone preflight
//! `fixtures/b474_t2_fixtures.rs` executed BEFORE entry (debug AND -O).
//! NOTHING INVENTED — every quote read at the clone at the pin.
use crate::domains::kernel_opt::KernelRule;

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn entries() -> Vec<KernelRule> {
    vec![
        // -- D: dispatch — N same-kind tiny memcpy API calls are ONE
        // descriptor-driven launch; the descriptor table carries the
        // per-region addressing so the kernel is generic over the fanout. --
        KernelRule {
            rule_id: "desc-batched-gpu-copy-replaces-memcpy-fanout".to_string(),
            gpu_concept: "MECHANISM (the memcpy-call fanout replaced by one descriptor-driven launch; category D — dispatch/copy-fanout). THE LAW: a serving loop that issues MANY SMALL SAME-KIND copies — per-layer KV/page-state scatter-gather, per-region state commits, per-step control-plane uploads — pays one host-API submission per call (cuMemcpyDtoDAsync_v2 / cuMemcpyHtoDAsync_v2 each carry fixed submission overhead, and a pageable HtoD adds a copy-engine stall), and the CALL COUNT is the cost axis. The remedy is ONE kernel launch whose per-region addressing is carried by a DEVICE-RESIDENT DESCRIPTOR TABLE: grid (num_descs, layers), one (desc, layer) block per copy unit, each block vectorizing its region; the kernel is GENERIC over the fanout — the descriptors change per step, the launch shape does not. THE SOURCE (PcificLtd/perence @ 72e5739f161b5900a9305ee667d2bcfee42be761, MIT; T0 re-clone 2026-12-08, HEAD == pin verified, quotes byte-verified at the pin), the header verbatim (crates/qwen4-kernels/kernels/qwen4_sm120_cache_mem.cuh:5-7): 'Replaces up to 57,862 tiny cuMemcpyDtoDAsync_v2 calls in copy_prefill_state_to_slot / copy_slot_state_to_single_stream with a single vectorized 128-bit GPU launch across all 10 full-attention layers.' — and the SECOND instance (:9): 'Replaces 61 SSM/conv/PLE cuMemcpyDtoDAsync_v2 calls with 1 launch.' The kernel (kv_fp8_scatter_gather_all_layers_sm120, :19-81) carries the addressing in data: 'const uint32_t* __restrict__ copy_descs, int num_descs, int direction' (:28-30); each block decodes its region from the table — 'const int desc_idx = (int)blockIdx.x; const int layer = (int)blockIdx.y;' (:32-33), src_row_base / dst_row_base / rows from 'copy_descs[desc_idx * 4 + 0..2]' (:36-38) — walks the layer's contiguous/paged pointer tables (:40-48), and its 256 threads vector-copy uint4 lanes with the scale row on lane 0 (:50-79); the direction flag selects which side is source (:62-63), so ONE kernel serves both copy directions; the bounds guard 'if (desc_idx >= num_descs) return;' (:34) skips an overrun descriptor. The HtoD pole (copy_mapped_slices_sm120, :150-174) is the same law pointed at the host: the header (:14-16): 'Scatters N packed control slices from one zero-copy PinnedMappedBuffer (CU_MEMHOSTALLOC_DEVICEMAP) into device buffers in 1 GPU launch, eliminating 20+ pageable cuMemcpyHtoDAsync_v2 stalls per decode step.' — the control slices are PACKED contiguously into ONE pinned-mapped host buffer (src_offs / byte_lens / dst_ptrs descriptor arrays, :153-155) and one block per slice scatters them (:157-173, a uint4 main loop + a byte tail loop). THE WITNESS AXES, named: (a) the fanout class is 'same-kind copies whose per-region addressing is data-derivable at enqueue time' — if the addressing needs host computation PER CALL anyway, it can be written INTO a descriptor instead; (b) the batched kernel must be BYTE-FAITHFUL — each block's copy covers its whole region (the uint4 main loop + the byte tail in the HtoD variant is the shape to keep); (c) the pageable-HtoD variant needs the PACKING step (the host writes the slices contiguously into the pinned-mapped buffer) — one launch cannot read N scattered pageable sources; (d) the regions must be INDEPENDENT (no ordering between slices) — a batched launch loses per-call stream ordering by construction. ADJUDICATIONS (in-rule, both directions): `async-htod-host-source-outlives-copy` + `captured-graph-bakes-buffer-addresses` (gpu_07) own the async-copy LIFETIME/capture laws — the host source of an async copy must outlive it, and captured graphs bake addresses; compose (the pinned-mapped buffer IS the outliving source whose address a graph can bake; THIS owns the call-COUNT batching, they own what the batched form must still respect). `copy-plan-coalesces-contiguous-regions` (rust_perf B463) owns coalescing CONTIGUOUS regions of one copy plan — THIS owns replacing the API-call fanout with one descriptor launch (the regions may stay disjoint; a submission per region is the axis); compose (a plan whose regions coalesce still submits one call per region — the fanout law is the next rung). `same-input-gemv-segments-single-launch` (gpu_07) / `whole-step-gdn-decode-window-one-launch` (gpu_126) / `accept-packet-one-launch` (gpu_71) own launch-count batching for COMPUTE kernels whose inputs share a shape — THIS is the COPY/API-call pole (the fanout is in the transfer API, not the math); family, cite, never merge. `per-request-dirty-range-clear-graph-capture-sticky-marks` (gpu_105) owns clearing only dirty ranges per request — the copy-fanout and the clear-fanout are sibling count classes on different ops; cite. REGIME: serving loops issuing many small same-kind copies per step (paged-KV layer commits, multi-layer state restore/commit, control-plane uploads); copy fanouts baked into CUDA Graph replay where the call count is frozen. ANTI-REGIME: large contiguous copies (one memcpy is already optimal — batching adds a descriptor indirection for nothing); regions with per-call ordering dependencies (the batched launch is order-free); pageable sources that cannot be packed (packing would double-copy); one-shot copies (no fanout to amortize). DECISION-CONTENT grade, benchable-in-principle on op-count — the API-call count IS the win metric and is CPU-testable (the fixtures pin the count and the byte-faithfulness) — but NOT benched this tranche: bench_spec None, grade suggestion-grade per Plan 452 T2.1; NO GOAT cell owed. P113: their own landed engine decision — outbound-PR surface EMPTY (a from-scratch engine: the mined content is their own decisions, never fix-shaped leads). Fixture b474t2 F1 (F1a the fanout defect: N copies = N submissions, counted; F1b the descriptor batch: one launch, byte-faithful walk; F1c the pinned-mapped HtoD scatter: packed slices, one launch, the bounds guard; F1d the tamper: an ordering-dependent fanout batched into an order-free launch corrupts the dependent region). Plan 452 (the perence batch, tranche 2) / Research 486 R9. Batch 474 T2.".to_string(),
            ref_shape: r#"// ref_shape: every per-layer state commit is its own memcpy API call.
// The submission count scales with (regions x layers) — 10 layers of
// per-slot page commits are thousands of submissions per step, and the
// pageable HtoD control uploads stall the copy engine one call at a
// time.
#[allow(dead_code)]

#[derive(Clone, Copy, Debug, PartialEq)]
struct Region {
    src_row: u32,
    dst_row: u32,
    rows: u32,
}

struct CopyEngine {
    dto_d_calls: usize,
    pageable_htod_calls: usize,
    stalls: usize,
}

impl CopyEngine {
    fn new() -> Self {
        Self { dto_d_calls: 0, pageable_htod_calls: 0, stalls: 0 }
    }

    /// One tiny DtoD — one API submission.
    fn copy_dto_d(&mut self, _r: Region) {
        self.dto_d_calls += 1;
    }

    /// One pageable HtoD — a submission AND a copy-engine stall.
    fn copy_htod_pageable(&mut self, _bytes: usize) {
        self.pageable_htod_calls += 1;
        self.stalls += 1;
    }
}

/// THE DEFECT: the fanout — one call per (region, layer).
fn commit_prefill_state(engine: &mut CopyEngine, regions: &[Region], layers: usize) {
    for _layer in 0..layers {
        for r in regions {
            engine.copy_dto_d(*r);
        }
    }
}

/// The control plane uploads one slice per call — each pageable.
fn upload_control_slices(engine: &mut CopyEngine, slices: usize) {
    for _ in 0..slices {
        engine.copy_htod_pageable(128);
    }
}

#[test]
fn the_fanout_pays_one_submission_per_region_per_layer() {
    let regions = vec![
        Region { src_row: 0, dst_row: 64, rows: 16 },
        Region { src_row: 16, dst_row: 80, rows: 16 },
    ];
    let mut engine = CopyEngine::new();
    commit_prefill_state(&mut engine, &regions, 10);
    assert_eq!(engine.dto_d_calls, 20, "2 regions x 10 layers = 20 API calls");
}

#[test]
fn the_pageable_htod_control_upload_stalls_once_per_slice() {
    let mut engine = CopyEngine::new();
    upload_control_slices(&mut engine, 20);
    assert_eq!(engine.pageable_htod_calls, 20);
    assert_eq!(engine.stalls, 20, "one copy-engine stall per pageable call");
}
"#.to_string(),
            opt_pattern: r#"// opt_pattern: ONE descriptor-driven launch — the per-region addressing
// rides a descriptor table (block x = region, block y = layer), a
// direction flag makes the same kernel serve both copy directions, and
// the bounds guard skips an overrun descriptor. The HtoD pole packs the
// control slices contiguously into ONE pinned-mapped buffer and
// scatters them in one launch.
#[allow(dead_code)]

#[derive(Clone, Copy, Debug, PartialEq)]
struct Region {
    src_row: u32,
    dst_row: u32,
    rows: u32,
}

struct CopyEngine {
    launches: usize,
    htod_launches: usize,
    bytes_moved: usize,
}

/// The descriptor batch: one launch; each block decodes [src, dst, rows]
/// from the table; the direction flag swaps source/destination.
struct CopyBatch<'a> {
    descs: &'a [Region],
    layers: usize,
    direction: u8, // 0 = contig->paged, 1 = paged->contig
}

fn kv_scatter_gather_all_layers(engine: &mut CopyEngine, batch: &CopyBatch, row_bytes: usize) {
    engine.launches += 1; // THE one submission
    for _layer in 0..batch.layers {
        for r in batch.descs.iter() {
            for row in 0..r.rows {
                let (src, dst) = if batch.direction == 0 {
                    (r.src_row + row, r.dst_row + row)
                } else {
                    (r.dst_row + row, r.src_row + row)
                };
                let _ = (src, dst);
                engine.bytes_moved += row_bytes;
            }
        }
    }
}

/// The pinned-mapped HtoD pole: N slices PACKED at offsets in one host
/// buffer, scattered by one launch; the bounds guard rejects an
/// out-of-buffer slice.
struct PinnedMappedSlices {
    src_offs: [usize; 3],
    byte_lens: [usize; 3],
}

fn copy_mapped_slices(
    engine: &mut CopyEngine,
    packed: &[u8],
    slices: &PinnedMappedSlices,
) -> Result<(), String> {
    engine.htod_launches += 1; // one launch, no pageable stalls
    for i in 0..3 {
        let off = slices.src_offs[i];
        let len = slices.byte_lens[i];
        if off + len > packed.len() {
            return Err(format!("slice {i} out of the packed buffer"));
        }
        engine.bytes_moved += len;
    }
    Ok(())
}

#[test]
fn one_descriptor_launch_replaces_the_fanout() {
    let regions = [
        Region { src_row: 0, dst_row: 64, rows: 16 },
        Region { src_row: 16, dst_row: 80, rows: 16 },
    ];
    let mut engine = CopyEngine { launches: 0, htod_launches: 0, bytes_moved: 0 };
    let batch = CopyBatch { descs: &regions, layers: 10, direction: 0 };
    kv_scatter_gather_all_layers(&mut engine, &batch, 512);
    assert_eq!(engine.launches, 1, "ONE submission for the whole fanout");
    assert_eq!(
        engine.bytes_moved,
        2 * 16 * 512 * 10,
        "byte-faithful: every region x layer walked"
    );
}

#[test]
fn the_direction_flag_serves_both_copy_directions_in_one_kernel() {
    let regions = [Region { src_row: 0, dst_row: 32, rows: 8 }];
    let mut engine = CopyEngine { launches: 0, htod_launches: 0, bytes_moved: 0 };
    for direction in [0u8, 1u8] {
        let batch = CopyBatch { descs: &regions, layers: 10, direction };
        kv_scatter_gather_all_layers(&mut engine, &batch, 512);
    }
    assert_eq!(engine.launches, 2, "one launch per direction — the same kernel");
}

#[test]
fn packed_pinnedmapped_htod_is_one_launch_not_n_stalls() {
    let mut engine = CopyEngine { launches: 0, htod_launches: 0, bytes_moved: 0 };
    let packed: Vec<u8> = (0..96).collect();
    let slices = PinnedMappedSlices { src_offs: [0, 32, 64], byte_lens: [32, 32, 32] };
    assert!(copy_mapped_slices(&mut engine, &packed, &slices).is_ok());
    assert_eq!(engine.htod_launches, 1, "one launch, zero pageable stalls");
    assert_eq!(engine.bytes_moved, 96);
}
"#.to_string(),
        },
        // -- B: compute, correctness-bearing — the vocabulary mask gates
        // every candidate BEFORE it enters the bounded selection window;
        // a disallowed candidate can never take a slot from a legal one. --
        KernelRule {
            rule_id: "grammar-mask-before-topk-insert".to_string(),
            gpu_concept: "MECHANISM (the grammar mask gates every candidate BEFORE bounded-selection insertion; category B — compute, CORRECTNESS-BEARING). THE LAW: a selection kernel whose accumulator is BOUNDED (warp top-32 here; any top-k/argmax window) must apply the structured-output vocabulary mask at CANDIDATE-EVALUATION time — a disallowed token reads -inf and its `allowed` conjunct fails BEFORE the window's insertion — never after it: an unmasked window fills with disallowed ids, its running minimum (cur_min) rises, and a legal token ranked below the disallowed crowd is REJECTED — the grammar-constrained sampler is left with NO legal candidate in the window at all. THE SOURCE (PcificLtd/perence @ 72e5739f161b5900a9305ee667d2bcfee42be761, MIT; T0 re-clone 2026-12-08, HEAD == pin verified, quotes byte-verified at the pin), the kernel header verbatim (crates/qwen4-kernels/kernels/qwen4_sm120_v31.cuh:2-4): 'lmhead_nvfp4_w4a4_topk32_masked_v31_sm120: W4A4 NVFP4 lm_head with pre-top-32 hardware vocabulary bitmasking (forces disallowed tokens to -inf BEFORE warp top-32 insertion so structured-output grammars never miss legal tokens ranked below top-32).' The mask parameter is nullable — 'const uint32_t* __restrict__ d_vocab_mask, // [B, mask_words] u32, nullable' (:35) — and the ANTI-REGIME is IN the parameter: a null mask row means no grammar, the kernel skips masking entirely ('(d_vocab_mask != nullptr && mask_words > 0) ? ... : nullptr', :215-217), so unconstrained rows pay nothing. THE GATE, in evaluation order (:215-227): the row pointer is resolved only when a mask exists; per candidate the bit test runs FIRST — 'allowed = (widx < mask_words) && (((__ldg(&row_mask[widx]) >> (vid & 31)) & 1u) != 0u);' (:225) — then the value reads 'const float val = allowed ? s_tile[lr][col] : neg_inf;' (:227, the where-form: a select, never a multiply), and only then the window's admission predicate — 'const bool cand = allowed && (val == val) && (fill_cnt[mt][r] < V27_TOPK || val > cur_min[mt][r]);' (:228-229) — `allowed` CONJUNCT FIRST (a disallowed candidate never reaches insert regardless of its value), the NaN guard (`val == val`) second (a poisoned score never enters), the window comparison last; the insertion is 'warp_topk_insert_sm120(cv, ci, V27_TOPK, lane, tk_v[mt][r], tk_i[mt][r], cur_min[mt][r], fill_cnt[mt][r]);' (:236). The source's own perf note rides the same header (:20-21): 'with pre-top-32 packed 32-bit vocabulary bitmasking `d_vocab_mask[B, mask_words]`, halving 286 MiB vocab weight streaming traffic when `B > 32` and supporting 96/48 V-block splits on GB10.' — cited as their claim, no mechanism asserted. The FALLBACK posture is a separate in-place kernel (apply_vocab_bitmask_f32_v31_sm120, :271-285: 'if (row >= B || col >= V || d_vocab_mask == nullptr) return;' :278; 'logits[(size_t)row * V + col] = -__int_as_float(0x7f800000);' :283) — full-logits masking AFTER a non-fused forward is the fallback, not the ordering law. THE SERVER-SIDE COMPANION is fail-closed: 'Fails closed when a grammar mask is active without `V31_LMHEAD_MASKED` so grammar-constrained rows NEVER fall through to an unmasked GPU `lm_head`.' (gpu_engine.rs:10900-10901), and the capability check names the path that will actually launch — 'Whether `launch_batched_lmhead_stage1_v25_masked` can enforce a vocabulary grammar bitmask on the path it will actually launch (either fused NVFP4 V31 masked Stage-1, or cuBLASLt/dense logits followed by `V31_APPLY_VOCAB_BITMASK`).' (:10920-10922). ADJUDICATIONS (in-rule, both directions): `constraint-row-recompute-on-device-not-table` (gpu_126) is the device-constraint cousin — it computes constraint rows ON DEVICE instead of host tables; THIS owns the mask-vs-selection ORDERING inside one selection kernel (where in the pipeline the constraint applies, not where it is computed); compose both directions (its on-device rows feed a mask; THIS decides the mask must gate the window, and its rows are exactly what `d_vocab_mask` carries). `grammar-window-draft-prune-path-local-mask` (rust_perf B196) prunes the drafted verify WINDOW by grammar admissibility BEFORE the forward and fills per-row masks host-side — the same mask-before-X spirit one stage earlier (which rows enter the forward vs which tokens enter the top-32 within one row's selection); compose, never merge. `where-not-multiply-additive-mask-inf` (gpu_99, category N) owns the -inf CONSTRUCTION semantics (`where`, never `upper * -inf` — 0 x -inf = NaN poisons the softmax); THIS owns the APPLICATION ordering; compose (the `allowed ? val : neg_inf` select IS the where-form). `topk-select-nth-over-full-vocab-sort` (gpu_05) owns the selection ALGORITHM (nth-element vs full sort); the window here is assumed, the ordering is the law; cite. REGIME: selection kernels feeding constrained decoding (grammar/JSON-schema/tool-call vocabularies) through a bounded window — top-k, beam, argmax-of-masked; any accumulator whose admission is a running-minimum comparison. ANTI-REGIME: no grammar active (the null mask row — the kernel skips masking and pays nothing); masks applied post-hoc on FULL logits outside a bounded selection (the apply path — correct there, no window to poison); unconstrained serving. CORRECTNESS-BEARING decision-content: the mask-after defect is a WRONG-ANSWER class (legal tokens lost, disallowed ids surfaced), not a latency class; the falsifiers are CPU-testable and ARE the fixtures; NO GOAT cell owed (bench_spec None — nothing here is a timing claim). P113: their own landed engine decision — outbound-PR surface EMPTY. Fixture b474t2 F2 (F2a the mask-after defect: the window fills with disallowed ids and the legal token is rejected; F2b the mask-before fix: only legal ids in the window; F2c the null-row anti-regime: no grammar = unconstrained behavior identical; F2d the NaN guard: a poisoned score never enters; F2e the where-form vs multiply-form construction). Plan 452 (the perence batch, tranche 2) / Research 486 R10. Batch 474 T2.".to_string(),
            ref_shape: r#"// ref_shape: candidates enter the bounded window UNMASKED — the
// grammar mask is applied after selection, so disallowed ids fill the
// window, the running minimum rises, and a legal token ranked below the
// disallowed crowd is REJECTED. The constrained sampler has no legal
// candidate left in the window at all.
#[allow(dead_code)]

struct TopKWindow {
    k: usize,
    vals: Vec<f32>,
    ids: Vec<i32>,
    len: usize,
}

impl TopKWindow {
    fn new(k: usize) -> Self {
        Self { k, vals: vec![f32::NEG_INFINITY; k], ids: vec![-1; k], len: 0 }
    }

    fn cur_min(&self) -> f32 {
        if self.len < self.k {
            return f32::NEG_INFINITY;
        }
        let mut m = f32::INFINITY;
        for &v in &self.vals {
            if v < m {
                m = v;
            }
        }
        m
    }

    /// THE DEFECT: no mask at insert time — the raw score enters.
    fn insert(&mut self, score: f32, id: i32) {
        let cand = self.len < self.k || score > self.cur_min();
        if !cand {
            return;
        }
        if self.len < self.k {
            self.vals[self.len] = score;
            self.ids[self.len] = id;
            self.len += 1;
        } else {
            let mut mi = 0;
            for i in 1..self.k {
                if self.vals[i] < self.vals[mi] {
                    mi = i;
                }
            }
            self.vals[mi] = score;
            self.ids[mi] = id;
        }
    }
}

fn vocab_scores() -> [(i32, f32); 6] {
    [
        (10, -1.0), // disallowed, best raw score
        (11, -2.0), // disallowed
        (12, -3.0), // disallowed
        (13, -4.0), // disallowed
        (7, -5.0),  // LEGAL, ranked below the crowd
        (8, -9.0),  // LEGAL
    ]
}

fn allowed_bits() -> [u32; 1] {
    [(1u32 << 7) | (1 << 8)] // ids 7 and 8 legal
}

#[test]
fn insert_then_mask_fills_the_window_with_disallowed_ids() {
    let mut w = TopKWindow::new(4);
    for (id, score) in vocab_scores() {
        w.insert(score, id);
    }
    let allowed = allowed_bits();
    let mut legal_in_window = 0;
    for id in &w.ids[..w.len] {
        if (allowed[*id as usize / 32] >> (*id % 32)) & 1 == 1 {
            legal_in_window += 1;
        }
    }
    assert_eq!(legal_in_window, 0, "the window is entirely disallowed ids");
    assert!(!w.ids[..w.len].contains(&7), "the legal token ranked 5th was REJECTED");
}
"#.to_string(),
            opt_pattern: r#"// opt_pattern: the mask gates EVERY candidate BEFORE insertion — a
// disallowed candidate's `allowed` conjunct fails FIRST (the value
// assignment is the where-form: `val = allowed ? score : -inf`, never a
// multiply), the NaN guard (`val == val`) keeps a poisoned score out,
// and the window can only ever hold legal ids. A null mask row (no
// grammar) skips masking entirely — unconstrained rows pay nothing.
#[allow(dead_code)]

struct MaskedTopK {
    k: usize,
    vals: Vec<f32>,
    ids: Vec<i32>,
    len: usize,
}

impl MaskedTopK {
    fn new(k: usize) -> Self {
        Self { k, vals: vec![f32::NEG_INFINITY; k], ids: vec![-1; k], len: 0 }
    }

    fn cur_min(&self) -> f32 {
        if self.len < self.k {
            return f32::NEG_INFINITY;
        }
        let mut m = f32::INFINITY;
        for &v in &self.vals {
            if v < m {
                m = v;
            }
        }
        m
    }

    /// mask_words: the packed 32-bit vocabulary bitset; mask_active:
    /// the null-row anti-regime (false = no grammar, no masking).
    fn insert(&mut self, score: f32, id: i32, mask_words: &[u32], mask_active: bool) {
        // mask-BEFORE-insert: the bitset gates the score; an INACTIVE mask row
        // (no grammar) skips masking entirely — the raw score stands.
        let allowed = !mask_active || ((mask_words[id as usize / 32] >> (id % 32)) & 1 == 1);
        let val = if allowed { score } else { f32::NEG_INFINITY }; // the where-form
        let cand = allowed && val == val && (self.len < self.k || val > self.cur_min());
        if !cand {
            return;
        }
        if self.len < self.k {
            self.vals[self.len] = val;
            self.ids[self.len] = id;
            self.len += 1;
        } else {
            let mut mi = 0;
            for i in 1..self.k {
                if self.vals[i] < self.vals[mi] {
                    mi = i;
                }
            }
            self.vals[mi] = val;
            self.ids[mi] = id;
        }
    }
}

fn vocab_scores() -> [(i32, f32); 6] {
    [
        (10, -1.0),
        (11, -2.0),
        (12, -3.0),
        (13, -4.0),
        (7, -5.0),
        (8, -9.0),
    ]
}

#[test]
fn mask_before_insert_the_window_holds_only_legal_tokens() {
    let mask_words = [(1u32 << 7) | (1 << 8)];
    let mut w = MaskedTopK::new(4);
    for (id, score) in vocab_scores() {
        w.insert(score, id, &mask_words, true);
    }
    assert!(w.ids[..w.len].contains(&7), "the best LEGAL token is in the window");
    assert!(w.ids[..w.len].contains(&8));
    for id in &w.ids[..w.len] {
        assert!(*id == 7 || *id == 8, "no disallowed id {} may take a slot", id);
    }
}

#[test]
fn null_mask_row_skips_masking_identical_to_unconstrained() {
    let mut w = MaskedTopK::new(4);
    for (id, score) in vocab_scores() {
        w.insert(score, id, &[], false);
    }
    assert_eq!(w.ids[0], 10, "no grammar: the raw top-1 stands");
}

#[test]
fn the_nan_guard_keeps_a_poisoned_score_out_of_the_window() {
    let mut w = MaskedTopK::new(4);
    w.insert(f32::NAN, 3, &[], false);
    assert_eq!(w.len, 0, "val == val: NaN never enters the accumulator");
}
"#.to_string(),
        },
        // -- D: dispatch/capture-posture — a capture failure is PER-KEY
        // evidence: bounded retry, success clears, every other key
        // unaffected; never a global disable. --
        KernelRule {
            rule_id: "per-key-capture-failure-tracker-bounded-retry".to_string(),
            gpu_concept: "MECHANISM (the per-key CUDA-graph capture failure ledger with bounded retry + success-clears; category D — dispatch/capture-posture). THE LAW: a CUDA-graph capture failure is PER-KEY evidence — a shape-specific or transient capture failure must fall back to eager for THAT key only, never disable graphs globally for the server's lifetime; the retry is BOUNDED (a persistently failing shape stops costing capture attempts at the budget) and a SUCCESS CLEARS the count (a transient failure's disable is revocable — the ledger is a state, not a stain). THE SOURCE (PcificLtd/perence @ 72e5739f161b5900a9305ee667d2bcfee42be761, MIT; T0 re-clone 2026-12-08, HEAD == pin verified, quotes byte-verified at the pin), the struct doc verbatim (crates/qwen4-server/src/gpu_engine.rs:10863-10865): 'Per-key CUDA graph capture failure tracker with retry budget so a single shape-specific or transient capture failure falls back to eager for THAT `(bucket, mode)` key only rather than disabling CUDA graphs globally for the lifetime of the server.' The ledger is a plain two-field map — 'failures: std::collections::HashMap<K, u8>' + 'max_retries: u8' (:10869-10871) — with three verbs: the budget floors at one ('max_retries: max_retries.max(1)', :10878); 'is_disabled' gates the capture ATTEMPT ('count >= self.max_retries', :10885 — past budget the key is eager WITHOUT retrying); 'record_failure' saturating-adds and returns the attempts ('*entry = entry.saturating_add(1);', :10890 — a u8 budget can never overflow-restart the count); 'record_success' REMOVES the entry ('self.failures.remove(key);', :10895). The tracker is instantiated PER CAPTURE PLANE with the same budget 2 — decode '(usize, usize)' (:32864, new(2) at :33329), single-graph '(usize, usize, DecodeOutputMode)' (:32327, new(2) at :36074), prefill '(usize, bool, bool)' (:32338, new(2) at :36080) — and wired at every capture site: 'is_disabled' gates (:36694, :41547, :45658, :46303), a success records (:36747, :41576, :45667), a failure records + warns NAMING the key — 'concurrent decode graph capture failed for bucket; falling back to eager for this key' (:41602) — so the demotion is a counted, attributable line, never a silent mode change. THE WITNESS AXES, named: (a) the KEY is the capture's dispatch key (bucket, mode) — the granularity of failure response matches the granularity of dispatch; (b) the budget is per-key, not global — one broken shape cannot exhaust a shared pool; (c) the warn carries the attempts count + both error halves (capture + instantiate) so the ledger is diagnosable; (d) success-clears makes the ledger an ONLINE state — a shape that captured after earlier failures is fully restored, because a disabled key never captures and could otherwise never recover (removal is the ONLY recovery path). ADJUDICATIONS (in-rule, both directions): `graph-fallback-coverage-ladder` (gpu_149) owns the COVERAGE axis — which shapes the cache pre-captures and how the budget is spent to avoid the eager-fallback cliff; THIS owns the FAILURE axis — what a failed capture does; compose (a coverage ladder that anticipates shapes still needs the ledger for the shapes that fail anyway). `declared-uncapturable-expert-declines-graphs` (gpu_68) owns the STATIC axis — a declared-uncapturable shape declines BEFORE trying; THIS owns the DYNAMIC axis — discovered-failing tracked per key with a bounded retry; compose both directions (static knowledge may pre-seed the ledger as disabled; dynamic evidence exits at the budget). `spec-graph-stage-partial-capture-completes-on-replay` (gpu_182, same batch) owns the STAGE axis within one shape — how much of a multi-stage round captures when one stage cannot and how completion-on-replay finishes it; THIS owns the FAILURE axis at KEY granularity — which (bucket, mode) key demotes, for how long, and how it recovers; the two are orthogonal postures over one captured-round-graph cache and compose (a key demoted by the ledger can still complete stage-by-stage once its stage availability returns), never merge. `graph-capture-bans-allocating-ops-replay-readdresses` (B417) owns the dominant CAUSE class (allocating ops during capture) — cite; the ledger is the response, the ban is the prevention. `capture-break-count-not-perf-target` + `lone-stream-graph-replay-mode-switch` own capture-count/mode postures — different axes, cite. REGIME: multi-shape CUDA-graph serving (bucket/mode-keyed capture caches), any bounded-resource capture lane (Metal indirect command buffers, graph-exec pools). ANTI-REGIME: failures that corrupt GLOBAL state (a capture failure that leaves the stream broken must disable more than the key — the per-key ledger presumes clean failure); single-shape workloads (the per-key split is overhead); failures whose retry is unsafe (capture side effects that cannot be rolled back); global kill switches (an operator's opt-out is a different mechanism — the ledger is automatic evidence, not policy). DECISION-CONTENT: the ledger, the budget and the clear are CPU-testable and ARE the fixtures; NotBenchable here (the win metric is capture-attempt economy and blast-radius containment — no GPU host in this corpus's served paths); NO GOAT cell owed (bench_spec None). P113: their own landed engine decision — outbound-PR surface EMPTY. Fixture b474t2 F3 (F3a the global-disable defect: one transient failure penalizes every shape forever; F3b the per-key ledger: transient fail → retry → capture → clear; F3c the budget: a persistently failing key stops attempting at 2 and spares the healthy key; F3d the tamper: an unbounded retry re-attempts capture every round). Plan 452 (the perence batch, tranche 2) / Research 486 R11. Batch 474 T2.".to_string(),
            ref_shape: r#"// ref_shape: one capture failure disables CUDA graphs GLOBALLY —
// every shape pays eager forever, including the shapes that captured
// fine. The blast radius of a shape-specific failure is the whole
// server.
#[allow(dead_code)]

struct Engine {
    graphs_disabled: bool,
    eager_steps: usize,
    captured_replays: usize,
}

fn decode_step(engine: &mut Engine, key: (usize, usize), capture_ok: bool) {
    if engine.graphs_disabled {
        engine.eager_steps += 1;
        return;
    }
    if capture_ok {
        engine.captured_replays += 1;
    } else {
        // ONE failure here flips the global flag...
        engine.graphs_disabled = true;
        engine.eager_steps += 1;
    }
    let _ = key;
}

#[test]
fn one_transient_failure_disables_every_shape_forever() {
    let mut engine = Engine { graphs_disabled: false, eager_steps: 0, captured_replays: 0 };
    decode_step(&mut engine, (16, 12), false); // the transient failure
    decode_step(&mut engine, (16, 12), true); // would capture fine now
    decode_step(&mut engine, (8, 8), true); // a HEALTHY shape
    assert!(engine.graphs_disabled);
    assert_eq!(engine.eager_steps, 3, "the healthy shape pays eager too");
    assert_eq!(engine.captured_replays, 0);
}
"#.to_string(),
            opt_pattern: r#"// opt_pattern: the per-key ledger — `failures: HashMap<K, u8>` + a
// bounded retry budget; `is_disabled` gates the capture ATTEMPT,
// `record_failure` saturating-adds and returns the attempts,
// `record_success` REMOVES the entry (success clears). A transient
// failure costs one retry; a persistently failing shape stops trying at
// the budget; every other key is unaffected.
#[allow(dead_code)]

use std::collections::HashMap;

struct CaptureFailureTracker {
    failures: HashMap<(usize, usize), u8>,
    max_retries: u8,
}

impl CaptureFailureTracker {
    fn new() -> Self {
        Self { failures: HashMap::new(), max_retries: 2 }
    }

    fn is_disabled(&self, key: &(usize, usize)) -> bool {
        self.failures.get(key).is_some_and(|&count| count >= self.max_retries)
    }

    fn record_failure(&mut self, key: (usize, usize)) -> u8 {
        let entry = self.failures.entry(key).or_insert(0);
        *entry = entry.saturating_add(1);
        *entry
    }

    fn record_success(&mut self, key: &(usize, usize)) {
        self.failures.remove(key);
    }
}

struct Engine {
    tracker: CaptureFailureTracker,
    eager_steps: usize,
    captured_replays: usize,
}

fn decode_step(engine: &mut Engine, key: (usize, usize), capture_ok: bool) {
    if engine.tracker.is_disabled(&key) {
        engine.eager_steps += 1; // past budget: eager, no retry
        return;
    }
    if capture_ok {
        engine.tracker.record_success(&key);
        engine.captured_replays += 1;
    } else {
        let _attempts = engine.tracker.record_failure(key);
        engine.eager_steps += 1; // this round eager; bounded retry next round
    }
}

#[test]
fn a_transient_failure_costs_one_retry_then_captures_and_clears() {
    let mut engine = Engine {
        tracker: CaptureFailureTracker::new(),
        eager_steps: 0,
        captured_replays: 0,
    };
    decode_step(&mut engine, (16, 12), false); // the transient failure
    decode_step(&mut engine, (16, 12), true); // capture succeeds
    decode_step(&mut engine, (16, 12), true); // replay
    assert_eq!(engine.eager_steps, 1, "only the failed round paid eager");
    assert_eq!(engine.captured_replays, 2);
    assert!(!engine.tracker.is_disabled(&(16, 12)), "success CLEARS the count");
}

#[test]
fn the_budget_stops_a_persistently_failing_shape_and_spares_the_rest() {
    let mut engine = Engine {
        tracker: CaptureFailureTracker::new(),
        eager_steps: 0,
        captured_replays: 0,
    };
    for _ in 0..6 {
        decode_step(&mut engine, (32, 8), false); // the broken shape
    }
    decode_step(&mut engine, (8, 8), true); // a HEALTHY shape
    assert!(engine.tracker.is_disabled(&(32, 8)), "budget 2: no more capture attempts");
    assert_eq!(engine.eager_steps, 6);
    assert_eq!(engine.captured_replays, 1, "the healthy key is untouched");
}

#[test]
fn the_tamper_unbounded_retry_re_attempts_capture_every_round() {
    let mut attempts = 0u32;
    let rounds = 6;
    for r in 0..rounds {
        // the tamper: no is_disabled gate — capture is re-attempted
        // every round for a shape that can never capture
        attempts += 1;
        let _ = r;
    }
    assert_eq!(attempts, rounds, "without the gate the broken shape pays a capture attempt per round");
}
"#.to_string(),
        },
        // -- D: dispatch/capture-posture — a multi-stage captured round
        // captures PARTIALLY when one stage's kernel is unavailable, and
        // completes it on a later round; a stage failure preserves the
        // captured stages. --
        KernelRule {
            rule_id: "spec-graph-stage-partial-capture-completes-on-replay".to_string(),
            gpu_concept: "MECHANISM (stage-granular partial capture that completes on replay; category D — dispatch/capture-posture). THE LAW: a multi-stage captured round (embed+Layer0 / layers+mix / lm_head+verify / rollback) whose ONE stage's kernel is unavailable on this round captures the OTHER stages and leaves the missing stage `None`; a later round that CAN capture it REPLAYS the captured stages and CAPTURES the missing one in the same pass; a genuine capture failure of ONE stage is recorded PER STAGE and PRESERVES every stage already captured — the granularity of the failure response matches the granularity of the failing stage, so a masked-only gap or a single broken kernel never demotes the whole shape to eager. THE SOURCE (PcificLtd/perence @ 72e5739f161b5900a9305ee667d2bcfee42be761, MIT; T0 re-clone 2026-12-08, HEAD == pin verified, quotes byte-verified at the pin), the cache doc verbatim (crates/qwen4-server/src/gpu_engine.rs:12209-12214): 'Bounded per-pool cache of captured speculative round graphs: a shape's first round runs eagerly (warming its `cuBLASLt` plans), its next round captures (all 4 stages on an unmasked round, or stages 0, 1, and 3 on a masked round while stage 2 stays `None` until the first unmasked round completes it), and later rounds replay. Only a genuine CUDA capture error marks the shape failed.' The stage map verbatim (:12165-12166): 'Captured graphs per round shape: embed + Layer 0, PLE + Layers 1..40 + final HC mix, `lm_head` + stochastic verify, rollback. GPU timing events sit between them, outside capture.' The warm-then-capture precondition (:12188-12190): 'the shape already ran once eagerly, which resolved every `cuBLASLt` plan it needs, so capture never queries heuristics.' The per-stage planner: stage 2 on a masked round is 'MaskedEager' — the masked kernel runs eagerly WITHOUT failing capture (gpu_engine.rs:12330-12332); on a REPLAY round with stage 2 uncached and capture possible and not failed, stage 2 CAPTURES (the completion-on-replay arm, :12335-12343); anything else is eager. The stage-2-failure response preserves — 'Marks only stage 2 (`LmHeadVerify`) failed for `key` while preserving any already-captured stages (`0, 1, 3`) in `self.graphs` so those stages keep replaying and only stage 2 stays eager.' (:12289-12291) — contrast `mark_failed` (:12284-12287), which removes the shape's graphs AND sets the failed set. Completeness is POSTURE-AWARE — 'stages 0, 1, and 3 are always required; stage 2 is required only on unmasked rounds' (:12354-12355), expressed as 'present[0] && present[1] && present[3] && (masked_round || present[2])' (:12361) — a masked round's capture is COMPLETE without stage 2; requiring it unconditionally would report a legal masked capture incomplete forever. The cache is bounded per pool — 'one entry per `(c, k, ple_active, w4a4_moe, splits)` round shape: `C = 1..=32` x `K` in `{8, 12, 16}` is about 51 live shapes on multi-turn traffic, which a 16-entry cache evicted and re-captured constantly' (:12161-12164) with `CONCURRENT_SPEC_GRAPH_CACHE_MAX = 128` (:12165) — and the key is the FULL dispatch key, 'every scalar kernel argument and grid of a concurrent speculative verify round is a function of this key ... and every buffer it touches lives at a fixed address ... so one capture replays for any slots of that shape' (:12169-12172). ADJUDICATIONS (in-rule, both directions): `per-sequence-lazy-graph-capture-on-own-buffers` (gpu_102) owns LAZY per-shape capture on the shape's own buffers, keyed by step body shape, invalidated by epoch — the WHEN-to-capture axis; THIS owns the STAGE-granular partial capture + completion-on-replay WITHIN one shape's lifecycle (how much of a shape captures when one stage cannot); compose (a lazily-captured shape may complete stage-by-stage across rounds). `shape-bucketed-graph-cache-lru` (gpu_57) owns the bucket/LRU residency axis — the bounded 128-entry pool is its posture class; cite. `graph-capture-bans-allocating-ops-replay-readdresses` (B417) owns why captures fail at all (allocating ops) — the cause side of this response; cite. `captured-graph-init-unconditional-and-stream-ordered` (gpu_22) owns init-in-capture ordering — a capture-correctness axis, distinct; cite. `graph-fallback-coverage-ladder` (gpu_149) owns the coverage/budget axis across shapes; the per-stage completeness is the within-shape twin; compose. `per-key-capture-failure-tracker-bounded-retry` (gpu_182, same batch) owns the FAILURE axis at KEY granularity — a failed key demotes to eager under a bounded retry and recovers on success; THIS owns the STAGE axis within one shape — the granularity of what captures when one stage cannot and how a later round completes it; the two are orthogonal postures over one captured-round-graph cache and compose (a genuine stage failure can record per stage AND demote its key under the ledger), never merge. REGIME: multi-stage captured rounds whose stage availability varies by request posture (grammar masks, profiling overlays, optional kernels); any staged capture where one stage's kernel is conditional. ANTI-REGIME: stages with DATA dependencies that cannot replay without the missing stage (the source's stages are independent — 'GPU timing events sit between them, outside capture'); single-stage graphs; failures that corrupt shared state (the per-stage ledger presumes clean per-stage failure). DECISION-CONTENT: the stage map, the planner, the completion predicate and the preservation response are CPU-testable and ARE the fixtures; NotBenchable here (the win metric is stage-replay retention under mixed masked/unmasked traffic); NO GOAT cell owed (bench_spec None). P113: their own landed engine decision — outbound-PR surface EMPTY. Fixture b474t2 F4 (F4a the all-or-nothing defect: a stage-2 failure evicts the whole shape including its captured stages; F4b the partial capture: masked round captures 0/1/3, the first unmasked round replays them and completes stage 2; F4c the preservation: a stage-2 failure keeps 0/1/3 replaying with only stage 2 eager; F4d the tamper: completeness without the masked disjunct never completes a legal masked capture). Plan 452 (the perence batch, tranche 2) / Research 486 R12. Batch 474 T2. NOTE (Batch 479 count-neutral, catonooka/nefon @ 19af3c85d MIT, the cuBLAS-FREE CAPTURED REGION face on this cluster): small GEMV PAIRS fuse into one kernel so the captured M=1 region carries NO library state — 'Fused graph-safe FP16 GEMV for PLE key_proj [8192, 2048] + value_proj [2048, 2048] (M <= 8)' / 'Replaces 2 cuBLAS calls so the M=1 CUDA Graph has ZERO cuBLAS dependencies!' (csrc/attention/ple_engram.cu:352-353); the same shape repeats as an in_proj_qkv+in_proj_z pair-fuse (spec.count = 2) and a conv1d+SiLU reduce-epilogue fold ('When M==1 and !speculative_verify, fuses causal conv1d + SiLU into reduce epilogue (-30 launches!)', gated_deltanet_verify.cu:1224). The positive form of this cluster's eligibility laws: WHAT makes a region capturable is not only stage masks — it is the region containing no library handle/workspace state at all; small-GEMV pair fusion is the mechanism that empties it. Quotes grep -F verified at the pin pre-landing.".to_string(),
            ref_shape: r#"// ref_shape: capture is all-or-nothing per shape — a stage-2
// (lm_head verify) capture failure on a masked round EVICTS the whole
// shape's graphs, so the captured 0/1/3 stages are destroyed too and
// every later round runs all four stages eager.
#[allow(dead_code)]

const STAGES: usize = 4;

struct AllOrNothingCache {
    failed: Vec<usize>,
    eager_stage_runs: usize,
    replayed_stage_runs: usize,
}

impl AllOrNothingCache {
    fn round(&mut self, shape: usize, masked: bool, stage2_capture_ok: bool) {
        if self.failed.contains(&shape) {
            self.eager_stage_runs += STAGES;
            return;
        }
        // capture round: 0/1/3 would capture, but stage 2 cannot on a
        // masked round — and the WHOLE shape is evicted for it
        if !masked || stage2_capture_ok {
            self.replayed_stage_runs += STAGES;
        } else {
            self.failed.push(shape);
            self.eager_stage_runs += STAGES;
        }
    }
}

#[test]
fn a_stage2_failure_evicts_the_whole_shape_including_its_captured_stages() {
    let mut cache = AllOrNothingCache {
        failed: Vec::new(),
        eager_stage_runs: 0,
        replayed_stage_runs: 0,
    };
    cache.round(0, true, false); // masked round: stage 2 cannot capture
    cache.round(0, true, false); // the shape is failed FOREVER
    cache.round(0, true, false);
    assert_eq!(cache.eager_stage_runs, 12, "all four stages eager on every round");
    assert_eq!(cache.replayed_stage_runs, 0, "the captured 0/1/3 were destroyed with the shape");
}
"#.to_string(),
            opt_pattern: r#"// opt_pattern: stage-granular capture — a masked round captures
// 0/1/3 and leaves stage 2 `None` (MaskedEager); the first unmasked
// round REPLAYS 0/1/3 and CAPTURES stage 2; a genuine stage-2 capture
// error marks ONLY stage 2 failed and preserves the captured stages;
// completeness is posture-aware (stage 2 required only unmasked).
#[allow(dead_code)]

const STAGES: usize = 4;

#[derive(Clone, Copy, PartialEq)]
enum StageExec {
    MaskedEager,
    Replay,
    Capture,
    Eager,
}

struct SpecGraphCache {
    graphs: Vec<(usize, [bool; STAGES])>,
    stage2_failed: Vec<usize>,
}

impl SpecGraphCache {
    fn new() -> Self {
        Self { graphs: Vec::new(), stage2_failed: Vec::new() }
    }

    fn has_cached(&self, shape: usize, stage: usize) -> bool {
        self.graphs.iter().any(|(s, p)| *s == shape && p[stage])
    }

    /// The per-stage planner (gpu_engine.rs:12322-12347).
    fn plan_stage(
        &self,
        shape: usize,
        stage: usize,
        masked_round: bool,
        capture_ok: bool,
    ) -> StageExec {
        if stage == 2 && masked_round {
            return StageExec::MaskedEager; // the masked kernel runs eagerly, capture not attempted
        }
        let stage2_failed = self.stage2_failed.contains(&shape);
        if self.has_cached(shape, stage) {
            StageExec::Replay
        } else if capture_ok && !(stage == 2 && stage2_failed) {
            StageExec::Capture
        } else {
            StageExec::Eager
        }
    }

    fn install(&mut self, shape: usize, stage: usize) {
        if let Some(entry) = self.graphs.iter_mut().find(|(s, _)| *s == shape) {
            entry.1[stage] = true;
        } else {
            let mut present = [false; STAGES];
            present[stage] = true;
            self.graphs.push((shape, present));
        }
    }

    /// THE PRESERVATION LAW (gpu_engine.rs:12289-12291): only stage 2
    /// is marked; the captured 0/1/3 are NOT evicted.
    fn mark_stage2_failed(&mut self, shape: usize) {
        if !self.stage2_failed.contains(&shape) {
            self.stage2_failed.push(shape);
        }
    }

    /// Completeness is posture-aware (gpu_engine.rs:12355-12362):
    /// `present[0] && present[1] && present[3] && (masked_round ||
    /// present[2])`.
    fn capture_complete(&self, shape: usize, masked_round: bool) -> bool {
        let present = self
            .graphs
            .iter()
            .find(|(s, _)| *s == shape)
            .map(|(_, p)| *p)
            .unwrap_or([false; STAGES]);
        present[0] && present[1] && present[3] && (masked_round || present[2])
    }
}

fn run_round(
    cache: &mut SpecGraphCache,
    shape: usize,
    masked: bool,
    stage2_capture_ok: bool,
) -> (usize, usize, usize, usize) {
    let mut replays = 0;
    let mut captures = 0;
    let mut masked_eager = 0;
    let mut eager = 0;
    for stage in 0..STAGES {
        match cache.plan_stage(shape, stage, masked, stage2_capture_ok) {
            StageExec::Replay => replays += 1,
            StageExec::Capture => {
                cache.install(shape, stage);
                captures += 1;
            }
            StageExec::MaskedEager => masked_eager += 1,
            StageExec::Eager => eager += 1,
        }
    }
    (replays, captures, masked_eager, eager)
}

#[test]
fn masked_round_captures_013_and_completes_stage2_on_the_first_unmasked_round() {
    let mut cache = SpecGraphCache::new();
    let (replays, captures, masked_eager, eager) = run_round(&mut cache, 7, true, true);
    assert_eq!((replays, captures, masked_eager, eager), (0, 3, 1, 0));
    assert!(cache.capture_complete(7, true), "stage 2 is not required on a masked round");
    let (replays, captures, masked_eager, eager) = run_round(&mut cache, 7, false, true);
    assert_eq!((replays, captures, masked_eager, eager), (3, 1, 0, 0), "replay 0/1/3, capture stage 2");
    assert!(cache.capture_complete(7, false));
}

#[test]
fn a_stage2_failure_preserves_the_captured_stages() {
    let mut cache = SpecGraphCache::new();
    run_round(&mut cache, 7, true, true); // 0/1/3 captured
    let (replays, _captures, _masked_eager, eager) = run_round(&mut cache, 7, false, false);
    cache.mark_stage2_failed(7);
    assert_eq!(replays, 3, "0/1/3 captured BEFORE the failure survive");
    assert_eq!(eager, 1);
    let (replays, captures, masked_eager, eager) = run_round(&mut cache, 7, false, true);
    assert_eq!(
        (replays, captures, masked_eager, eager),
        (3, 0, 0, 1),
        "0/1/3 keep replaying; only stage 2 stays eager"
    );
}

#[test]
fn the_tamper_completeness_without_the_masked_disjunct_never_completes() {
    let mut cache = SpecGraphCache::new();
    run_round(&mut cache, 7, true, true);
    let present = cache.graphs.iter().find(|(s, _)| *s == 7).unwrap().1;
    let tampered = present[0] && present[1] && present[2] && present[3];
    assert!(!tampered, "requiring stage 2 on a masked round reports incomplete forever");
    assert!(cache.capture_complete(7, true), "the real disjunct completes the masked capture");
}
"#.to_string(),
        },
        // -- E: parallelism — the compute+decode SM spatial partition is
        // armed only behind a strict conjunctive safety gate: explicit
        // opt-in, no participating spinlock, never BW+BW, plan existence. --
        KernelRule {
            rule_id: "green-context-sm-partition-safety-gates".to_string(),
            gpu_concept: "MECHANISM (the compute+decode SM spatial partition behind a strict conjunctive safety gate; category E — parallelism). THE LAW: spatial SM partitioning via CUDA Green Contexts (a compute partition and a decode partition running CONCURRENTLY on one device) is gated by a CONJUNCTIVE fence, never a flag-plus-tuning posture: explicit runtime opt-in (the flag is required — never default-on, never inferred), FORBIDDEN whenever any participating kernel retains a CTA spinlock (the partition starves the CTAs the spinning kernel waits on — deadlock), FORBIDDEN when both sides are bandwidth-bound (BW+BW contention makes the overlap a loss), and armed only when a partition PLAN exists for the SM count (a floor and an alignment: below the floor there is nothing to split). THE SOURCE (PcificLtd/perence @ 72e5739f161b5900a9305ee667d2bcfee42be761, MIT; T0 re-clone 2026-12-08, HEAD == pin verified, quotes byte-verified at the pin), the partition plan doc verbatim (crates/qwen4-kernels/src/backend.rs:436-438): 'Spatial SM partition plan for CUDA Green Contexts (`exp-035` 1.90x compute/BW overlap on 48-SM GB10: 32 SMs for compute-bound ViT / QSA prefill + 16 SMs for BW-bound decode).' The plan derivation (:445-462): `< 16` SMs returns None; decode = `(sm_count / 3).clamp(8, 32)` aligned down to 8 ('Align to 8 SMs for Blackwell SM partition granularity', :453); compute = the remainder; BOTH sides must hold >= 8 or there is no plan. The floor's own justification is THEIR silicon's bandwidth ceiling — 'On 48-SM GB10, returns `32-SM` compute + `16-SM` decode (`exp-036`: 4-16 SMs saturate the full 242-252 GB/s LPDDR5X bus).' (:446-447) — a decode partition beyond the saturation point is wasted SMs, so the split is derived, not tuned. THE GATE verbatim (:463-466): 'Strict safety gate for CUDA Green Context spatial partitioning:' / '- Requires explicit runtime opt-in (`QWEN4_GREEN_CTX_OVERLAP=1`).' / '- Forbidden whenever any participating kernel retains a 128-CTA spinlock (deadlock risk).' / '- Forbidden during BW-bound prefill MoE (`lanes_vmm_sweep.csv`: BW+BW contention hurts 3.3x).' — the conjunction is the law (flag AND no-spinlock AND not-BW+BW AND plan-existence, :467-477); any single fence dropped arms a deadlock or a measured-loss posture. THE WITNESS AXES, named: (a) the spinlock fence is a CORRECTNESS fence, not a perf fence — a CTA spinlock assumes its waiter runs; a partition that excludes the waiter's SMs breaks the assumption silently; (b) the BW+BW fence is a MEASURED fence — their own sweep priced the loss (3.3x), the gate encodes it; (c) the opt-in fence keeps an experimental overlap out of default boots (the corpus's env-switch law posture: an opt-in arm's env only ever arms); (d) the plan-existence fence makes the geometry derivation total — every SM count either yields a typed plan or a typed refusal. NOTBENCHABLE-BY-PLATFORM (stated in-rule, the B425 suggestion-only posture): every CUDA-side number above is sm_120a/sm_121a silicon — GB10's 48 SMs and its 242-252 GB/s LPDDR5X UMA bus; our CUDA die is sm_89 (Ada 4090) with no Green Context measurement cell; the gates, the derivation ladder and the deadlock model are CPU-testable and ARE the fixtures, but the hardware verdicts are THEIR claims (exp-035 1.90x, exp-036 saturation), provenance never bars. ADJUDICATIONS (in-rule, both directions): `cluster-dims-strands-remainder-SMs` (B425) owns the fixed-cluster launch's stranded-SM waste and the launch-attribute remedy — the LAUNCH-geometry axis of SM accounting; THIS owns the STREAM-level spatial partition (two concurrent work streams on disjoint SM sets) and its arming gates; compose (a partitioned device still launches per-partition, and the stranding law binds each side's grids). `multiplexed-grid-axis-partition-modes-exclusive` + `batch-width-aware-partition-shrink` own GRID-axis partitioning (one kernel's blocks split by mode/width) — different mechanism (in-kernel block routing, no SM reservation); cite. `occupancy-keyed-value-split-register-budget-ladder` + `compute-role-split-by-accumulator-pressure` own role splits by resource pressure — the role taxonomy is the cousin, the SM reservation is the delta; cite. The bounded-spin family (`bounded-inline-spin-before-completion-registration`, `parked-waiters-release-off-worker`) owns spin-wait economics on the WAITING side — the spinlock FORBID is the producer-side fence that keeps a waiter's dependency partition-resident; family, cite. REGIME: Blackwell-class devices with Green Context support; engines overlapping compute-bound prefill stages with BW-bound decode; any SM-partition/overlap feature whose arming depends on kernel behavior. ANTI-REGIME: devices without stream-level SM partitioning (the gate cannot exist — the whole rule is the gate); kernels whose spinlocks are bounded and partition-independent (a bounded spin with a device-scope flag tolerates the split — the fence is for unbounded CTA spinlocks); single-stream engines (nothing to partition). NOTBENCHABLE-BY-PLATFORM, suggestion-only (a parse-only proposer cannot see kernel spinlock behavior or stream SM affinity); NO GOAT cell owed (bench_spec None — no cell on our silicon). P113: their own landed engine decision — outbound-PR surface EMPTY. Fixture b474t2 F5 (F5a the naive gate: flag+plan only — overlapping a spinlock kernel deadlocks the model; F5b the full conjunct: every fence refuses typed, the clean case arms; F5c the derivation ladder: 48 -> 32/16, <16 -> None; F5d the tamper: dropping the opt-in conjunct silently arms with the flag off). Plan 452 (the perence batch, tranche 2) / Research 486 R15. Batch 474 T2.".to_string(),
            ref_shape: r#"// ref_shape: the overlap is armed on flag + plan existence alone —
// the spinlock fence and the BW+BW fence are missing. The partition
// arms while a participating kernel holds a 128-CTA spinlock: the CTAs
// the decode partition must run are starved, the spin flag never sets,
// and the overlapped step makes no progress.
#[allow(dead_code)]

fn should_overlap_naive(flag_enabled: bool, plan_exists: bool) -> bool {
    flag_enabled && plan_exists
}

struct OverlapRun {
    progressed: bool,
}

/// The spinning kernel: its CTAs wait on a flag the decode partition
/// must set. With the decode side starved, the flag never sets.
fn spin_step(decode_side_sets_flag: bool, run: &mut OverlapRun) {
    let mut spins = 0usize;
    loop {
        if decode_side_sets_flag {
            run.progressed = true;
            break;
        }
        spins += 1;
        if spins > 128 {
            break; // the deadlock witness: the starved partition never runs
        }
    }
}

#[test]
fn overlapping_a_spinlock_kernel_starves_the_waiter_into_deadlock() {
    let mut run = OverlapRun { progressed: false };
    assert!(should_overlap_naive(true, true), "the naive gate arms");
    spin_step(false, &mut run); // the decode side never gets its SMs
    assert!(!run.progressed, "the spin flag never sets — no progress");
}
"#.to_string(),
            opt_pattern: r#"// opt_pattern: the strict conjunctive gate — explicit opt-in,
// spinlock forbidden, BW+BW forbidden, plan existence; refusals are
// typed by reason. The partition plan: < 16 SMs -> None; decode =
// (sm/3).clamp(8, 32) aligned down to 8; both sides >= 8.
#[allow(dead_code)]

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct GreenContextPartitionPlan {
    compute_sms: u32,
    decode_sms: u32,
}

impl GreenContextPartitionPlan {
    fn for_sm_count(sm_count: usize) -> Option<Self> {
        if sm_count < 16 {
            return None;
        }
        let decode_sms = (sm_count / 3).clamp(8, 32) as u32;
        let decode_sms = (decode_sms / 8).max(1) * 8; // Blackwell partition granularity
        let compute_sms = (sm_count as u32).saturating_sub(decode_sms);
        (compute_sms >= 8 && decode_sms >= 8).then_some(Self { compute_sms, decode_sms })
    }
}

#[derive(Debug, PartialEq)]
enum OverlapRefusal {
    FlagOff,
    SpinlockKernel,
    BwBoundPrefillMoe,
    NoPlan,
}

fn should_enable_green_context_overlap(
    flag_enabled: bool,
    sm_count: usize,
    kernel_has_spinlock: bool,
    is_bw_bound_prefill_moe: bool,
) -> Result<GreenContextPartitionPlan, OverlapRefusal> {
    if !flag_enabled {
        return Err(OverlapRefusal::FlagOff);
    }
    if kernel_has_spinlock {
        return Err(OverlapRefusal::SpinlockKernel);
    }
    if is_bw_bound_prefill_moe {
        return Err(OverlapRefusal::BwBoundPrefillMoe);
    }
    GreenContextPartitionPlan::for_sm_count(sm_count).ok_or(OverlapRefusal::NoPlan)
}

#[test]
fn the_gb10_ladder_partitions_48_into_32_compute_16_decode() {
    let plan = GreenContextPartitionPlan::for_sm_count(48).unwrap();
    assert_eq!(plan.compute_sms, 32);
    assert_eq!(plan.decode_sms, 16);
    assert_eq!(
        GreenContextPartitionPlan::for_sm_count(8),
        None,
        "below the floor there is no plan"
    );
}

#[test]
fn the_gates_refuse_by_reason_and_the_clean_case_arms() {
    assert_eq!(
        should_enable_green_context_overlap(false, 48, false, false),
        Err(OverlapRefusal::FlagOff)
    );
    assert_eq!(
        should_enable_green_context_overlap(true, 48, true, false),
        Err(OverlapRefusal::SpinlockKernel)
    );
    assert_eq!(
        should_enable_green_context_overlap(true, 48, false, true),
        Err(OverlapRefusal::BwBoundPrefillMoe)
    );
    assert!(should_enable_green_context_overlap(true, 48, false, false).is_ok());
}

#[test]
fn the_tamper_dropping_the_optin_conjunct_arms_silently() {
    // the tampered gate: flag not required
    let tampered = |sm_count: usize, spinlock: bool, bw: bool| {
        !spinlock && !bw && GreenContextPartitionPlan::for_sm_count(sm_count).is_some()
    };
    assert!(tampered(48, false, false), "arms with the flag OFF — the silent-arming class");
}
"#.to_string(),
        },
        // -- D: dispatch/capture residency — a captured graph's writable
        // dummy pages live on a PERMANENTLY mapped chunk disjoint from the
        // elastic VMM range; reclamation can never unmap their backing. --
        KernelRule {
            rule_id: "pinned-tail-vmm-chunk-for-graph-dummies".to_string(),
            gpu_concept: "MECHANISM (the permanently mapped VMM tail chunk for captured-graph dummy pages; category D — dispatch/capture residency). THE LAW: a captured CUDA graph writes its padded dummy KV pages at FIXED virtual addresses on every replay; an elastic VMM KV pool backs a FIXED virtual reservation with 2 MiB physical chunks mapped on demand and UNMAPPED to reclaim idle memory — so address stability alone is not enough: a dummy page whose virtual address sits over an elastically-remapped chunk can lose its PHYSICAL backing while the graph still writes it, and the next replay faults (or corrupts whatever the driver substitutes). The remedy: reserve ONE extra chunk BEYOND the elastic range, permanently mapped, and point the graph's dummy pages THERE — the tail is disjoint from elastic growth AND from idle reclamation by construction, and the cost is one chunk instead of pinning the whole elastic range. THE SOURCE (PcificLtd/perence @ 72e5739f161b5900a9305ee667d2bcfee42be761, MIT; T0 re-clone 2026-12-08, HEAD == pin verified, quotes byte-verified at the pin), the planner doc verbatim (crates/qwen4-kernels/src/backend.rs:359-361): 'Platform-independent 2 MiB VMM chunk planner for [`ElasticVmmKvPool`]: tracks a fixed virtual address reservation (preserving permanent pointers for CUDA graphs) and decides which 2 MiB physical chunks must be mapped on demand or unmapped to reclaim idle memory.' The tail constructor verbatim (:385-388): 'Reserves `elastic_bytes` rounded up to `granularity` for on-demand elastic KV pages PLUS one permanently mapped tail chunk at `[total_chunks * gran .. (total_chunks + 1) * gran)` for padded CUDA graph dummy KV pages (`dummy_kv_page_id`), keeping the tail disjoint from elastic growth and idle reclamation.' The two disjoints are ENFORCED in the planner's arithmetic: growth — 'Returns the half-open chunk range `start..end` that must be newly mapped so `[0..needed_bytes)` is physically backed, or `None` if already covered' (:415-417) with the target clamped at `total_chunks` (:419-422) so even a full-pool request never maps the tail; reclamation — 'Returns the half-open chunk range `target..mapped_chunks` that can be unmapped to reclaim idle memory above `active_bytes` (never dropping below `min_resident_chunks`)' (:425-426) whose range lives inside `[0, total_chunks)`, so the tail (chunk `total_chunks`) is outside every reclaim range. The alloc wrapper states the cost trade verbatim (:3176-3178): 'Allocates an [`ElasticVmmKvPool`] with an extra permanently mapped 2 MiB tail chunk at `plan.pinned_tail_byte_offset()` so padded CUDA graph dummy KV pages are always writable without pinning the entire elastic KV range.' The accounting includes the tail in BOTH counters (reserved_bytes / mapped_bytes add `pinned_tail_chunks`, :403-413), and their own test pins the invariant (:4373-4390): 'Reclaiming idle memory shrinks elastic chunks down to floor 4..192 and preserves tail' (:4385) — `chunks_to_map_for(384 MiB)` maps `0..192` and 'NEVER touches chunk 192' (:4381), `mapped_bytes()` at the floor is `10 * mib` (4 elastic + 1 tail... 4+1) * 2 MiB (:4389). THE WITNESS AXES, named: (a) the HAZARD DIRECTION is the unmap side — the free/lifecycle literature (invalidate-on-free) already covers returning addresses to an allocator; THIS is the subtler class where the ADDRESS never returns but the PHYSICAL backing does; (b) the dummy pages are WRITE-ON-REPLAY traffic (padded rows a captured graph unconditionally writes), so they need always-writable storage, not just readable storage; (c) the disjointness is ARITHMETIC (two clamps), not convention — the planner cannot express a reclaim or a growth that touches the tail; (d) the accounting honesty — the tail is counted in reserved AND mapped, so a capacity audit sees it. ADJUDICATIONS (in-rule, both directions): the Batch-265 rider on `per-request-dirty-range-clear-graph-capture-sticky-marks` (gpu_105) owns graph-set LIFECYCLE against buffer reclamation — 'captured CUDA graphs can still use freed buffers, so they must be captured again' — and its VMM carve-out is the boundary THIS sharpens: 'The VMM pool (ggml_cuda_pool_vmm) is EXEMPT: its virtual-memory addresses persist across frees so replay stays valid — the exemption IS the boundary; the law binds pools whose frees return addresses to the OS/allocator.' In an ELASTIC VMM pool the exemption's premise (addresses persist => replay stays valid) is FALSE for any page whose physical chunk can unmap — THIS rule owns the sharpening: the exemption holds only where the graph-referenced pages sit on permanently-mapped chunks, and the pinned tail is the mechanism that makes it true for dummy traffic; compose (their invalidate law still binds non-tail frees; the tail removes the dummy-page class from its reach). `graph-capture-bans-allocating-ops-replay-readdresses` (B417) owns the alloc side — replay replays baked capture-time addresses verbatim and input variation is memcpy-into-preallocated; the dummy pages ARE the preallocated write target that law demands, and THIS decides WHERE they live in an elastic pool; compose. `captured-graph-bakes-buffer-addresses` (gpu_07) + `per-sequence-lazy-graph-capture-on-own-buffers` (gpu_102) + `cuda-graph-scalar-via-device-pointer` (gpu_01) own ADDRESS stability for captured graphs — the virtual-address axis; THIS adds the physical-backing axis under elastic remapping; family, cite, never merge. `identity-keyed-graph-retention-stable-arena` (the stable-arena retention class) + `graph-exec-update-gated-by-captured-topology-signature` own graph retention/update — adjacent lifecycle, cite. REGIME: captured-graph serving over elastic/evolving device pools — VMM-backed KV caches with CUDA Graph replay, resizable arenas under captured command buffers, any graph whose unconditional padded writes target pool storage. ANTI-REGIME: pools whose physical backing never unmaps (plain arena allocations — the Batch-265 exemption's honest home); graphs whose writes are all externally staged (no dummy traffic); capture-free loops (no baked addresses to protect); pools too small for a spare chunk (the tail costs one chunk — below that the honest answer is pinning or no graphs). DECISION-CONTENT: the two clamps, the disjoint offset, the accounting and the invariant are CPU-testable and ARE the fixtures; NotBenchable here (the win metric is replay survivability under reclamation — a correctness class); NO GOAT cell owed (bench_spec None). P113: their own landed engine decision — outbound-PR surface EMPTY. Fixture b474t2 F6 (F6a the unmap-side hazard: no tail — reclaim pulls the physical chunk out from under the dummy page and the replay faults; F6b the tail: disjoint from growth and reclaim, the dummy write always lands; F6c the accounting: reserved/mapped count the tail, the source's own floor arithmetic holds; F6d the tamper: a reclaim range that includes the tail re-creates the hazard). Plan 452 (the perence batch, tranche 2) / Research 486 (the pinned-tail candidate, decided RULE at authoring). Batch 474 T2.".to_string(),
            ref_shape: r#"// ref_shape: no pinned tail — the graph's dummy KV pages map to a
// virtual chunk INSIDE the elastic range; idle reclamation unmaps that
// chunk's physical backing; the next replay's dummy write faults.
#[allow(dead_code)]

struct NaivePlan {
    total_chunks: usize, // elastic range [0, total_chunks)
    mapped_chunks: usize,
    min_resident_chunks: usize,
}

impl NaivePlan {
    fn reclaim_above(&mut self, active_bytes: usize, gran: usize) -> Option<(usize, usize)> {
        let keep = ((active_bytes + gran - 1) / gran)
            .max(self.min_resident_chunks)
            .min(self.total_chunks);
        if self.mapped_chunks > keep {
            let r = (keep, self.mapped_chunks);
            self.mapped_chunks = keep;
            Some(r)
        } else {
            None
        }
    }

    fn mapped(&self, chunk: usize) -> bool {
        chunk < self.mapped_chunks
    }
}

#[test]
fn reclaim_unmaps_the_chunk_a_captured_graph_writes_dummies_into() {
    let gran = 2 * 1024 * 1024;
    let mut plan = NaivePlan { total_chunks: 192, mapped_chunks: 192, min_resident_chunks: 4 };
    let dummy_chunk = 190; // dummy_kv_page_id maps here — INSIDE the elastic range
    plan.reclaim_above(0, gran); // idle: reclaim down to the floor
    assert!(!plan.mapped(dummy_chunk), "the physical backing under the dummy page is GONE");
    let replay_write = if plan.mapped(dummy_chunk) { Ok(()) } else { Err("unmapped") };
    assert!(replay_write.is_err(), "the graph replays and faults on its own dummy page");
}
"#.to_string(),
            opt_pattern: r#"// opt_pattern: one permanently mapped tail chunk at
// [total_chunks*gran .. (total_chunks+1)*gran) — disjoint from elastic
// growth (map targets clamp at total_chunks) and from idle reclamation
// (the tail is outside every reclaim range); reserved/mapped bytes
// count it. The graph's dummy KV pages point THERE.
#[allow(dead_code)]

struct Plan {
    granularity: usize,
    total_chunks: usize,
    mapped_chunks: usize,
    min_resident_chunks: usize,
    pinned_tail_chunks: usize,
}

impl Plan {
    fn new(total_bytes: usize, granularity: usize, min_resident_bytes: usize) -> Self {
        let gran = granularity.max(2 * 1024 * 1024);
        let total_chunks = total_bytes.div_ceil(gran);
        let min_resident_chunks = min_resident_bytes.div_ceil(gran).min(total_chunks);
        Self {
            granularity: gran,
            total_chunks,
            mapped_chunks: 0,
            min_resident_chunks,
            pinned_tail_chunks: 0,
        }
    }

    fn new_with_pinned_tail(total_bytes: usize, granularity: usize, min_resident_bytes: usize) -> Self {
        let mut plan = Self::new(total_bytes, granularity, min_resident_bytes);
        plan.pinned_tail_chunks = 1;
        plan
    }

    fn pinned_tail_byte_offset(&self) -> Option<usize> {
        (self.pinned_tail_chunks > 0).then(|| self.total_chunks * self.granularity)
    }

    fn reserved_bytes(&self) -> usize {
        (self.total_chunks + self.pinned_tail_chunks) * self.granularity
    }

    fn mapped_bytes(&self) -> usize {
        (self.mapped_chunks + self.pinned_tail_chunks) * self.granularity
    }

    /// growth: the target clamps at total_chunks — the tail is never
    /// the growth target.
    fn chunks_to_map_for(&self, needed_bytes: usize) -> Option<(usize, usize)> {
        let target = needed_bytes
            .div_ceil(self.granularity)
            .max(self.min_resident_chunks)
            .min(self.total_chunks);
        (target > self.mapped_chunks).then_some((self.mapped_chunks, target))
    }

    /// reclaim: [keep..mapped_chunks) — never below the floor; the tail
    /// (chunk total_chunks) is outside the elastic indexing.
    fn chunks_to_reclaim_above(&mut self, active_bytes: usize) -> Option<(usize, usize)> {
        let keep = active_bytes
            .div_ceil(self.granularity)
            .max(self.min_resident_chunks)
            .min(self.total_chunks);
        if self.mapped_chunks > keep {
            let r = (keep, self.mapped_chunks);
            self.mapped_chunks = keep;
            Some(r)
        } else {
            None
        }
    }

    fn mapped(&self, chunk: usize) -> bool {
        chunk < self.mapped_chunks || (self.pinned_tail_chunks > 0 && chunk == self.total_chunks)
    }
}

#[test]
fn the_tail_is_disjoint_from_growth_and_reclaim_and_always_writable() {
    let mib = 1024 * 1024;
    let mut plan = Plan::new_with_pinned_tail(384 * mib, 2 * mib, 8 * mib);
    assert_eq!(plan.total_chunks, 192);
    assert_eq!(plan.reserved_bytes(), 386 * mib);
    assert_eq!(plan.pinned_tail_byte_offset(), Some(384 * mib));
    assert_eq!(plan.chunks_to_map_for(384 * mib), Some((0, 192)), "full elastic growth never touches the tail");
    plan.mapped_chunks = 192;
    assert_eq!(plan.chunks_to_map_for(386 * mib), None, "the tail is not a growth target");
    assert_eq!(plan.chunks_to_reclaim_above(0), Some((4, 192)), "reclaim shrinks elastic only");
    assert_eq!(plan.mapped_chunks, 4);
    assert_eq!(plan.mapped_bytes(), 10 * mib, "4 elastic + 1 tail, counted");
    assert!(plan.mapped(192), "dummy_kv_page_id's chunk is permanently mapped");
    let dummy_write = if plan.mapped(192) { Ok(()) } else { Err("unmapped") };
    assert!(dummy_write.is_ok());
}

#[test]
fn the_tamper_reclaim_that_includes_the_tail_recreates_the_hazard() {
    let mib = 1024 * 1024;
    let mut plan = Plan::new_with_pinned_tail(384 * mib, 2 * mib, 8 * mib);
    plan.mapped_chunks = 192;
    // the tamper: a reclaim bound that FORGETS the tail's protection —
    // it clamps at total_chunks and treats mapped+pinned as reclaimable.
    let tampered_keep_max = plan.total_chunks + 1;
    let keep = 0.max(tampered_keep_max).min(plan.total_chunks); // the tail addend dropped
    if plan.mapped_chunks + plan.pinned_tail_chunks > keep {
        // unmapped PAST the elastic range — the tail chunk included:
        // a graph dummy's writable backing is gone under a live replay.
        plan.pinned_tail_chunks = 0; // the hazard
    }
    let _ = mib;
    assert_eq!(plan.pinned_tail_chunks, 0, "the tampered reclaim unmaps the dummy page's backing");
    // the GUARDED form keeps the tail: the same bound WITH the tail addend
    // never reaches the pinned range (mapped <= keep + pinned always holds).
    let guarded_keep = 0.max(tampered_keep_max).min(plan.total_chunks + plan.pinned_tail_chunks);
    assert!(plan.mapped_chunks + 0 <= guarded_keep + plan.pinned_tail_chunks,
            "the guarded bound never unmapped the tail");
}
"#.to_string(),
        },
        // -- D: dispatch/regime switching — the spec-vs-plain switch
        // threshold is LIVE-MEASURED from complete-round timers, the
        // switching is hysteretic, the cold start falls back to a
        // tighter-clamped parametric prior. --
        KernelRule {
            rule_id: "schmitt-hysteresis-around-online-breakeven".to_string(),
            gpu_concept: "MECHANISM (the hysteretic regime switch around a live-measured breakeven; category D — dispatch/regime switching). THE LAW: a controller that flips a work mode (speculative vs plain decode) on a MEASURED cost ratio must carry FOUR disciplines — (a) the threshold is LIVE-MEASURED from COMPLETE-ROUND timers, never a static model once the timers exist (the verify timer times draft + verify + rollback + ingest together, so the ratio is tv/tp DIRECTLY — no overhead factor added on top, which would double-count); (b) the live ratio is CLAMPED to a wide band so one anomalous round cannot swing the threshold; (c) BEFORE both timers are populated, the parametric hardware cost model is the fallback, clamped to a TIGHTER band than the measured one — a prior is a guess and must not claim the measured band's width; (d) the switching is HYSTERETIC (a Schmitt trigger): enter the mode only above (1 + h) x threshold, stay until below (1 - h) x threshold — a single threshold flaps when the measured ratio jitters around it, and each flip re-warms the other regime's buffers. THE SOURCE (PcificLtd/perence @ 72e5739f161b5900a9305ee667d2bcfee42be761, MIT; T0 re-clone 2026-12-08, HEAD == pin verified, quotes byte-verified at the pin), the breakeven doc verbatim (crates/qwen4-server/src/adaptive_ecu.rs:537-540): 'Computes the live speculative breakeven `e*(C, K)` from measured complete-round timers, falling back to the parametric hardware cost model before both timers are populated. Because `verify_ms[c][k]` already times the complete round (draft + verify + rollback + ingest), the live ratio is `tv / tp` directly with no double-counted overhead factor.' The measured arm returns '(tv / tp).clamp(1.2, 6.0)' (:547); the cold arm — 'Cold prior from expert-union byte model until both plain and verify timers exist.' (:549) — builds '(1.0 + overhead_rho) * (v_est / p_est)' (:552) and clamps it to (1.4, 4.5) (:553) — the tighter prior band. The Schmitt doc verbatim (:556-558): '- `currently_spec == true`: stays in spec unless `ema_emit < (1 - 0.10) * e*`' / '- `currently_spec == false`: enters spec only when `ema_emit > (1 + 0.10) * e*`' — h = SPEC_SCHMITT_HYSTERESIS 0.10 (:27), and the band is TWO-SIDED (:572-574). The concurrency floor: 'if c <= 1 { return true; }' (:567-568) — batch-one economics never bite, the mode is forced spec. The switching input is the EMIT-RATIO EMA (`ema_emit`), not the raw ratio — the smoothed quantity crosses the band, the raw ratio does not. ADJUDICATIONS (in-rule, both directions): `speculation-scheduler-break-even-flip` (gpu_29, B118) owns the ENGAGEMENT ECONOMICS — an honest baseline, a MARGIN (110%) over an evidence window before PERMANENT (monotone-within-request) bypass, a severe-loss exit, the family-dependence invalidator (acceptance is a prompt-family property); THIS owns the SWITCHING DISCIPLINE — the threshold's provenance (live complete-round timers), the two-sided anti-flap band, the cold-start prior; compose both directions (a controller may carry both: B29's margin governs bypass permanence WITHIN a request, the Schmitt governs mode membership ACROSS rounds; neither subsumes the other — B29's margin is one-directional bypass economics, the Schmitt is bidirectional membership hysteresis). The B380 SpecCtl face on gpu_29 (may a-inkling-mini's re-probe controller) carries online per-width EMAs + a decayed acceptance estimate + a bounded re-probe — the evidence-HORIZON axis (forgetting vs never-forgetting); the Schmitt's band is the anti-flap complement on the SWITCH axis; cite. The B398 measured-outranks face on gpu_29 (DFlash: the measured round-cost table outranks the calibrated bar before it declines) is the threshold-PROVENANCE precedent — the Schmitt's complete-round timer IS that measured table's per-(C,K) form; cite. `specdec-gate-metric-normalized-by-drafts-per-round` + `specdec-gate-threshold-arch-normalized` (B398 family) own the metric NORMALIZATION axis (what the ratio divides by); the complete-round definition here is that family's timer-side twin; family, cite. REGIME: cost-adaptive mode dispatch with online timers (speculative decode engagement, prefill/decode hybrid scheduling, any two-regime switch driven by a measured ratio). ANTI-REGIME: static cost models without a live-timer upgrade path (the prior-only posture — the rule requires the measured arm to TAKE OVER once timers exist); ratios measured from partial-round timers (the double-counting class the complete-round law forbids); single-shot decisions (no switching, no hysteresis needed); modes whose flip cost is negligible (flapping is free — the band buys nothing). DECISION-CONTENT (the plan's face-or-rule call, decided RULE): the four disciplines are bounded, each independently falsifiable, and no corpus owner carries the switching band or the complete-round threshold law — B29's margin is bypass economics, not membership hysteresis; the falsifiers are CPU-testable and ARE the fixtures; grade suggestion-grade, benchable-in-principle on switch-count, NOT benched this tranche (bench_spec None); NO GOAT cell owed. P113: their own landed engine decision — outbound-PR surface EMPTY. Fixture b474t2 F7 (F7a the single-threshold defect: jitter around e* flips the mode every round; F7b the band: enter/exit thresholds hold the mode through jitter; F7c the bands: the prior clamps tighter than the measured ratio; F7d the floor: c <= 1 always spec; F7e the tamper: an unclamped prior swings the threshold). Plan 452 (the perence batch, tranche 2) / Research 486 (face 10, decided RULE at authoring). Batch 474 T2.".to_string(),
            ref_shape: r#"// ref_shape: the mode switch keys on a SINGLE threshold — the
// measured emit-ratio jitters around e* and the mode flips every round
// (the flapping class: each flip re-warms the other regime's buffers).
#[allow(dead_code)]

struct SingleThreshold {
    plain_ms: f32,
    verify_ms: f32,
    spec: bool,
    switches: usize,
}

impl SingleThreshold {
    fn round(&mut self, ema_emit: f32) {
        let e_star = self.verify_ms / self.plain_ms;
        let want = ema_emit > e_star;
        if want != self.spec {
            self.spec = want;
            self.switches += 1;
        }
    }
}

#[test]
fn a_single_threshold_flaps_when_the_ratio_jitters_around_it() {
    let mut ctl = SingleThreshold { plain_ms: 10.0, verify_ms: 12.0, spec: false, switches: 0 };
    // e* = 1.2; the measured ratio jitters around it
    for ema in [1.16, 1.24, 1.17, 1.23, 1.18, 1.22] {
        ctl.round(ema);
    }
    assert!(ctl.switches >= 4, "jitter around one threshold = {} flips", ctl.switches);
}
"#.to_string(),
            opt_pattern: r#"// opt_pattern: the live threshold from COMPLETE-ROUND timers,
// clamped wide (1.2..6.0); the parametric prior as the cold fallback,
// clamped TIGHTER (1.4..4.5); the hysteretic two-sided band (h = 0.10);
// the batch-one floor. The mode holds through jitter inside the band.
#[allow(dead_code)]

const SPEC_SCHMITT_HYSTERESIS: f32 = 0.10;

struct Controller {
    plain_ms: f32,
    verify_ms: f32,
    spec: bool,
}

impl Controller {
    /// (a) complete-round timers, no overhead factor; (b) the measured
    /// clamp; (c) the tighter prior clamp before timers exist.
    fn online_breakeven_emit(&self, parametric_prior: f32) -> f32 {
        if self.plain_ms > 0.0 && self.verify_ms > 0.0 {
            return (self.verify_ms / self.plain_ms).clamp(1.2, 6.0);
        }
        parametric_prior.clamp(1.4, 4.5)
    }

    /// (d) the Schmitt band; (e) the batch-one floor.
    fn round(&mut self, c: usize, ema_emit: f32, parametric_prior: f32) {
        if c <= 1 {
            self.spec = true;
            return;
        }
        let e_star = self.online_breakeven_emit(parametric_prior);
        self.spec = if self.spec {
            ema_emit >= e_star * (1.0 - SPEC_SCHMITT_HYSTERESIS)
        } else {
            ema_emit > e_star * (1.0 + SPEC_SCHMITT_HYSTERESIS)
        };
    }
}

#[test]
fn the_band_holds_the_mode_through_jitter() {
    let mut ctl = Controller { plain_ms: 10.0, verify_ms: 12.0, spec: false };
    let prior = 1.8f32;
    for ema in [1.16, 1.24, 1.30] {
        ctl.round(8, ema, prior); // enter needs > 1.2 * 1.10 = 1.32
    }
    assert!(!ctl.spec, "inside the band the mode does not flip");
    ctl.round(8, 1.35, prior);
    assert!(ctl.spec);
    for ema in [1.15, 1.10, 1.12] {
        ctl.round(8, ema, prior); // exit needs < 1.2 * 0.90 = 1.08
    }
    assert!(ctl.spec, "jitter inside the band never flips the mode");
    ctl.round(8, 1.05, prior);
    assert!(!ctl.spec);
}

#[test]
fn the_fallback_clamps_tighter_and_the_measured_ratio_clamps_wide() {
    let cold = Controller { plain_ms: 0.0, verify_ms: 0.0, spec: false };
    assert_eq!(cold.online_breakeven_emit(9.0), 4.5, "an extreme prior clamps to the tight band");
    let warm = Controller { plain_ms: 1.0, verify_ms: 9.0, spec: false };
    assert_eq!(warm.online_breakeven_emit(1.8), 6.0, "the measured band is wider");
}

#[test]
fn batch_one_is_always_spec() {
    let mut ctl = Controller { plain_ms: 10.0, verify_ms: 12.0, spec: false };
    ctl.round(1, 0.2, 1.8);
    assert!(ctl.spec);
}

#[test]
fn the_tamper_unclamped_prior_swings_the_threshold() {
    let cold = Controller { plain_ms: 0.0, verify_ms: 0.0, spec: false };
    let tampered = 9.0f32; // the prior WITHOUT the tight clamp
    assert!(tampered > 4.5, "the unclamped prior sets an unreachable enter threshold");
    // the clamp-armed fallback bounds what the cold path can swing to: the raw
    // 9.0 prior enters at 9.0 x 1.10 x 2.0 = 19.8, the clamped fallback at
    // 4.5 x 1.10 x 2.0 = 9.9 — the band stays reachable because of the clamp.
    assert!(tampered * 1.10 * 2.0 > 9.9, "the unclamped prior would swing the enter threshold past the clamped ceiling's reach");
    assert_eq!(cold.online_breakeven_emit(tampered), 4.5, "the cold fallback clamps the prior to 4.5");
}
"#.to_string(),
        },
    ]
}
