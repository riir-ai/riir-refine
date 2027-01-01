//! Seed corpus — GPU kernel optimization rules.
//!
//! Distilled from popcorn (`tilde-research/popcorn`, 100 kernels × ~100 impls × 7
//! backends). See `.research/002_popcorn_kernel_opt_distillation_batch1.md` for the
//! methodology + per-rule source attribution.
//!
//! Each rule pairs a **reference shape** (the naive/slow pattern) with an **optimized
//! pattern** (the hand-tuned GPU pattern). The patterns are Rust-shaped pseudocode (not
//! real CUDA/WGSL/Triton) so the shared `RustAnalyzerPruner` can validate them in the
//! fast path. The GPU *concept* is encoded in the algorithm structure, not the language
//! syntax.
//!
//! ## Current state
//!
//! - **Batch 1 (Research 002):** 21 rules (2 original placeholders + 19 popcorn-distilled)
//!   across 5 categories: memory access, compute, fusion, dispatch, parallelism.
//! - **Batch 2 (Research 003):** 7 flash-attention tiling rules.
//! - **Batch 3 (Research 004):** 6 linear-attention recurrence rules.
//! - **Batch 4 (Research 005):** 9 `MoE` dispatch + backward-pass rules.
//! - **Batch 5 (Research 006):** 4 NSA block-sparse selection rules.
//! - **Batch 6 (Research 007):** 3 varlen packing + chunked reduction rules.
//! - **Batch 7 (Research 008):** 9 Rust-native rules from `burn-cubecl` — autotune
//!   dispatch (panic-safe candidates, multi-priority tune groups, shape-kind
//!   dispatch, vector-width sweep) + conv-as-GEMM + memory layout (1×1 conv as
//!   matmul, contiguity guard, cube-count batch pack, stride-align vectorization,
//!   anchor shape bucketing).
//! - **Batch 8 (Research 009):** 9 burn-cubecl + cubecl-opt rules (kernel
//!   polymorphism + dtype/alignment specialization + IR strength reduction).
//! - **Batch 9 (Research 010):** 8 popcorn rules — fusion (`add_rms_norm`,
//!   `group_norm_linear`, `jsd`) + dtype/quant (`int8_int2_matmul`, `_quant`) + dispatch.
//! - **Batch 10 (Research 011):** 12 popcorn rules — compute (`hadamard_transform`,
//!   `dyt`, `token_shift`, `sparsemax`) + fusion (`selective_log_softmax`) + dispatch
//!   (`softmax`, `rms_norm`) + chunked reduction (`mean_pooling`, `solve_tril`) +
//!   polymorphism (`geglu`, `swiglu`, `rope`) + dtype (`comba`, `gelu`).
//! - **Batch 11 (Research 012):** 11 popcorn rules — linear-attention recurrence
//!   family (`gla`, `simple_gla`, `rwkv7`, `delta_rule`, `iplr_delta_rule`,
//!   `gated_oja_rule`) + parallelism (`chunk_global_cumsum`, `retention`,
//!   `lightning_attn`) + flash-attn tiling (`deltaformer`) + compute (`based`,
//!   `rebased`, `linear_attn`) + dispatch (`lightning_attn`). A 12th candidate
//!   (`chunk-reset-scan`) was dropped as a duplicate of `chunk-reset-cumsum`
//!   (Batch 6). Corpus: **99 rules across 15 categories (A–O)**.
//! - **Batch 12 (Research 013):** 14 popcorn rules — gated delta family
//!   (`gated_delta_rule`, `gated_delta_product`), specialized recurrences
//!   (`mesa_net`, `mesa_net_decode`, `titans_linear`, `ttt`, `rwkv4`, `rwkv6`),
//!   advanced attention (`wall_attn`, `multi_token_attention`), `MoE` gate
//!   (`momoe`), KDA gate (`kda_gate`, `kda_gate_cumsum`), hierarchical mask
//!   (`log_linear_attn`).
//!   Three candidates (`kda` per-key-dim gate, `forgetting_attn` cumsum decay,
//!   `abc` two-state softmax) were dropped as duplicates of existing rules.
//!   Corpus: **113 rules across 15 categories (A–O)**. Category G (linear-attn
//!   recurrence) is now the largest cluster at 17 rules.
//! - **Batch 13 (Research 014):** 6 popcorn rules — final unmined pass. RL loss
//!   stability (`grpo_offpolicy`: `expm1` for KL cancellation), complex-free
//!   `RoPE` (`llama4_rope`: paired reals), multimodal `RoPE` (`qwen2vl_mrope`:
//!   cyclic modality table), `RWKV-7` channel mixing (`rwkv7_channel_mixing`:
//!   stateful cat-prefix shift + squared `ReLU` from `sqrelu`), `RWKV-7` gate output
//!   (`rwkv7_gate_output`: fused reduce-then-broadcast). Two files (`rwkv7_k_update`,
//!   `sigmoid`) yielded no new rule; `tvd` was covered by `upcast-before-reduction`.
//!   Corpus: **119 rules across 15 categories (A–O)**. Category B (compute) is now
//!   the largest cluster at 18 rules.
//! - **Batch 14 (Research 015):** 4 riir-gpu production rules — first batch mining
//!   the stack's own kernels (not external libraries). Norm-fold into matmul
//!   (`gemv_q4k_batched_rmsnorm`: fold `inv_rms` scalar into the GEMV dot),
//!   reduction-split pre-pass (`compute_inv_rms`: scalar pre-pass + fold),
//!   single-plane reduction (Issue 611 fix: one plane suffices), CPU-bottleneck
//!   offload (`gpu_transpose`: GPU compute kernel into pooled memory). Two riir-gpu
//!   files (`lora_fused`, `rope_geglu`) assessed + dropped (`SGMV` overlaps `MoE` grouped,
//!   section-view is pointer arithmetic not an opt). Corpus: **123 rules across 15
//!   categories (A–O)**. Opens riir-gpu (~196K lines) as the next distillation source.
//! - **Batch 15 (Research 016):** 4 riir-gpu production rules — second batch mining
//!   the stack's own kernels. Block-contiguous weight layout (`gemm_ternary_block_contiguous`:
//!   pack 3 separate weight buffers into 1 to cut global-memory accesses 3×), fused
//!   dual GEMV + `GeGLU` (`gemv_geglu_f16`: fuse 2 sibling GEMVs + act into 1 dispatch,
//!   saves 52 dispatches/decode at 26 layers), orthogonal pre-rotation
//!   (`spectralquant/attention.rs`: pre-rotate query once vs each key, ~4096× fewer
//!   rotation FLOPs), water-fill tail-dim shared codebook (`spectralquant/dequant.rs`:
//!   top dims get per-dim codebooks, tail dims share one low-bit codebook, 2.3×
//!   codebook memory reduction). One riir-gpu file (`forward_flashprefill`) assessed
//!   and dropped (cascade structure overlaps `NSA` Category I; 4 staged dispatches
//!   is a non-opt). Corpus: **127 rules across 15 categories (A–O)**. `riir-gpu`
//!   remains open as the next distillation source (5 of ~200 files mined).
//! - **Batch 16 (Research 017):** 4 riir-gpu production rules — third batch mining
//!   the stack's own kernels. `cmma` hardware unit (`gemm_ternary_simdgroup`:
//!   use the cooperative matrix multiply-accumulate hardware unit instead of
//!   scalar ALU — 64 FMAs/cycle on the dedicated unit vs occupancy-bound scalar),
//!   dequant-once-per-K-tile into shared memory (`gemm_ternary_simdgroup`: dequant
//!   a weight tile once, let the hardware matrix unit consume it across all
//!   output rows — m× amortization), swap-large-axis-to-X (`gemm_ternary_simdgroup`:
//!   put the large GEMM axis on the X cube-count for workgroup distribution),
//!   norm-decoupled low-bit scoring (`forward_turboquant`: store per-position L2
//!   norm separately, quantize the unit-normalized key at 2-4 bits, reconstruct
//!   score as norm × dot). Four files assessed + dropped (`lora_fused`: `SGMV`
//!   overlaps Category H `grouped-launch-cumsum-offsets`; `spectralquant/rotation`:
//!   boilerplate, pre-rotate identity already mined; `spectralquant/qjl`: composition
//!   of water-fill with `JL`; `spectralquant/calibration`: two-pass reduce overlaps
//!   `split-reduction-scalar-prepass`). Corpus: **131 rules across 15 categories
//!   (A–O)**. `riir-gpu` remains open as the next distillation source (7 of ~200
//!   files mined).
//! - **Batch 17 (Research 018):** 4 riir-gpu production rules — fourth batch mining
//!   the stack's own kernels, focused on the ternary scalar-ALU hot loop.
//!   Skip-all-zero-packed-words-via-or-reduce (`gemm_ternary_batched`: OR-reduce all
//!   tile rows' pos+neg bit-words, skip the 32-iteration sign-extraction loop when
//!   the whole tile's word is zero — ternary sparsity exploit), hoist-group-invariant-
//!   scale-out-of-word-loop (`gemv_ternary_block_contiguous`: cache the per-group
//!   quant scale in a register across the 4 words it covers, reload only at the
//!   group boundary — 4× fewer global loads), split-sign-accumulators-defer-
//!   subtraction (both ternary files: keep separate pos/neg accumulators inside
//!   the bit loop, subtract once at the end — 32→1 subtracts/word + independent
//!   ILP chains), clamp-tile-indices-to-sentinel-discard-at-write
//!   (`gemm_ternary_batched`: alias OOB tile rows to m-1, compute fully, discard
//!   at write time — keeps the loop body uniform without padding overhead). Two
//!   files assessed + dropped (`rope_geglu_cubecl`: pairing-generic + precomputed
//!   cos/sin table are composition of existing dispatch/precompute principles;
//!   `forward_dflare`: 17-binding layout + heterogeneous KV are architectural, not
//!   kernel optimization). Corpus: **135 rules across 15 categories (A–O)**.
//!   `riir-gpu` remains open as the next distillation source (9 of ~200 files mined).
//! - **Batch 18 (Research 019):** 3 riir-gpu production rules — fifth batch mining
//!   the stack's own kernels, focused on the `Q4_K` quantized GEMV family (4-bit
//!   block-quant format with per-block scale + min). Row-tile-amortize-input-load
//!   (`gemv_q4k_plane_rowtiled`: assign N output rows per plane, load input once,
//!   reuse across N dot products — GEMV to small-GEMM via M-widening), factor-
//!   affine-quant-scale-out-of-element-loop (`gemv_q4k_plane_factored`: when
//!   dequant is affine in the code within a sub-block, factor d·scale and
//!   dmin·min out — `Q4_K`-specific, ternary has no min offset to factor), pin-
//!   lane-to-quant-sub-block-coalesce-byte-loads (`gemv_q4k_plane_factored`: remap
//!   lane→element so each lane is pinned to one sub-block — 8 loads→2, enables
//!   affine factoring). Three sibling `Q4_K` files (qkv, geglu, batched) assessed
//!   and dropped: qkv = composition of fuse-gate-up-gemv-activation (triple fusion);
//!   geglu = same fuse + `Q4_K` dequant; batched = no new opt. Corpus: **138
//!   rules across 15 categories (A–O)**. `riir-gpu` remains open (13 of ~200
//!   files mined).
//! - **Batch 19 (Research 020):** 2 riir-gpu production rules — sixth batch mining
//!   the stack's own kernels, focused on the fused-dispatch family.
//!   Chain-dispatches-single-sync-point (`ternary_ffn_fused`: queue N dependent
//!   dispatches in one command buffer, sync only once at the end — command-buffer-
//!   level fusion distinct from single-kernel fusion; linear dependency chains keep
//!   intermediates bounded, fan-out is the known-bad case per Bench 437),
//!   fuse-residual-via-in-place-output-array (`gemv_ternary_residual_cubecl`: when
//!   a kernel needs N+1 array params but the runtime limits to N, alias the output
//!   buffer as the accumulation input (read-then-write) — bypasses `CubeCL` v0.10's
//!   hard 5-array limit, collapses 128 dispatches/token → 64). Three sibling files
//!   assessed + dropped (`deltanet_input_proj_fused`: same pattern as
//!   `ternary_ffn_fused` — confirms generality; `deltanet_chunked` + base recurrence:
//!   covered by recurrent-vs-chunk-dispatch Batch 11). Corpus: **140 rules across
//!   15 categories (A–O)**. `riir-gpu` remains open (16 of ~200 files mined).
//! - **Batch 20 (Research 021):** 5 riir-gpu production rules — seventh batch mining
//!   the stack's own kernels, focused on the CUDA hardware-instruction cluster +
//!   `CubeCL` LUT + base-3 trit paths. Cooperative-block-wide-quantize-staging
//!   (`gemv_ternary_cuda_raw` fused variant: ALL 256 threads cooperate to quantize
//!   f32→int8 into shared memory once, then each warp reads from shared —
//!   eliminates a separate staging dispatch + global round-trip; distinct from
//!   dequant-once-per-k-tile which is per-tile WEIGHT dequant, this is block-wide
//!   ACTIVATION quantize), byte-perm-lut-via-permutation-immediate
//!   (`gemv_ternary_cuda_raw`: pack {−1,0,1,2} in one int, `__byte_perm`(constant,
//!   constant, code >> shift) decodes 4 codes to 4 signed bytes in ONE PTX
//!   instruction — first CUDA-specific HW-instruction rule, no `CubeCL` analogue),
//!   dp4a-int8-hardware-dot-product (`gemv_ternary_cuda_raw`: NVIDIA `__dp4a` does
//!   4-lane int8 dot in one instruction — distinct from cmma Batch 16 which is
//!   `CubeCL` 8×8×8 matrix tile op, this is scalar 4-lane int8 dot, CUDA-only),
//!   threadgroup-subset-sum-lut-keyed-by-activation (`gemv_ternary_cubecl` LUT
//!   path gated `ternary_lut_gemv`: precompute 16-entry subset-sum table per
//!   4-activation group in threadgroup memory, 4-weight ternary dot = 2 reads + 1
//!   subtract; one build serves every row because the table is keyed by ACTIVATION
//!   subset — structurally different amortization from the `Q4_K` LUT negative
//!   result which was keyed by weight+scale+zero-point and rebuilt 160 tables/row),
//!   base-3-trit-packing-5-per-byte (`gemv_ternary_cubecl` trit path: pack 5
//!   ternary per byte using base-3 mixed-radix, 17.6% denser than 2-bit codes;
//!   REGIME-DEPENDENT — wins on Metal, loses 2.1× on CUDA scalar ALU per Issue
//!   607). Three Metal files assessed + dropped (all 3 REFUTED end-to-end — 3.72×
//!   kernel gain lost to 0.87×/0.95× integration overhead; 2 genuinely novel
//!   patterns deferred to Batch 21). Corpus: **145 rules across 15 categories
//!   (A–O)**. `riir-gpu` remains open (18 of ~200 files mined).
//! - **Batch 21 (Research 022):** 5 riir-gpu production rules — eighth batch mining
//!   the stack's own kernels, focused on the **Metal cross-runtime zero-copy
//!   integration cluster** (`gemm_ternary_metal_zero_copy.rs`, Issue 663 T5). The
//!   patterns are about the INTEGRATION ARCHITECTURE (how a higher-level runtime
//!   hands GPU memory to a raw native dispatch), not the kernel itself.
//!   Cross-runtime-raw-handle-extraction (extract `id<MTLBuffer>` from CubeCL/wgpu
//!   handles via `as_hal::<Metal>().raw_handle()` to bypass wgpu-core validation —
//!   generic, applies to any cross-runtime integration where a wrapper runtime
//!   needs to pass GPU memory to a raw native dispatch without a host round-trip),
//!   pool-buffer-aliasing-dedicated-output (when the runtime sub-allocates handles
//!   within one pool buffer, input/output aliasing breaks hazard tracking — fix:
//!   dedicated output buffer keyed by byte size + GPU→GPU copy back; distinct from
//!   inplace-output-alias Batch 19 which is parameter-count bypass), same-queue-
//!   implicit-ordering-no-sync (dispatch on the shared command queue the wrapper
//!   uses — in-order execution makes explicit sync unnecessary; eliminates the
//!   host-round-trip serialization that refuted Issue 656), per-dispatch-pointer-
//!   re-extraction (when the runtime can reallocate its pool between dispatches,
//!   raw pointers must be re-extracted on EVERY dispatch, not cached — the
//!   correctness invariant that makes raw-handle-extraction safe), no-blocking-
//!   sync-in-async-pipeline (`wait_until_completed` serializes the async pipeline —
//!   use queue ordering + caller's pre-dispatch sync to cover correctness;
//!   complement of chain-dispatches-single-sync-point Batch 19). The 2 refuted
//!   siblings (`gemm_ternary_metal_tensor.rs` + `_wgpu.rs`) are covered by these
//!   general rules: the host-round-trip is the anti-pattern rule #3 fixes, the
//!   per-dispatch staging copies are a special case of rule #2 when the runtime
//!   can't extract raw handles. Corpus: **150 rules across 15 categories (A–O)**.
//!   `riir-gpu` remains open (19 of ~200 files mined).
//! - **Batch 22 (Research 023, 2026-08-14):** mined the `cudarc_kernels/`
//!   directory — the full raw-CUDA forward port for Issue 615 (4 files:
//!   `embedding.rs` + `attention.rs` + `mod.rs` + `deltanet.rs`, ~8278 LOC).
//!   The port exists because the dp4a GEMV kernel's 4.7× speedup is
//!   uncapturable in mixed mode (CPU elementwise + GPU GEMV) — the only way
//!   to capture it is a full GPU-resident forward where ALL ops run on the
//!   same CUDA stream. 5 new rules: dynamic-shared-memory-runtime-sized (A —
//!   `extern __shared__` with launch-time `shared_mem_bytes` for runtime-sized
//!   dimensions like `head_dim`; fixes the Bonsai-27B `head_dim=256` bug where a
//!   compile-time `Shared::<[f32]>::new_slice(128)` was too small),
//!   ternary-bit-plane-u64-as-2x-u32 (A — two bit-planes packed as u64
//!   blocks cast to 2×u32 for per-bit sign extraction; distinct from
//!   base-3-trit-packing-5-per-byte which is arithmetic base-3),
//!   warp-shuffle-intrinsics-for-sub-warp-reduction (B — `__shfl_down_sync`
//!   butterfly reduction for blocks ≤32 threads = one warp; no smem alloc,
//!   no syncthreads; includes the `volatile float* vsmem` companion for the
//!   final 32-thread tail of a larger smem tree), fused-activation-quantize-
//!   for-gemv-consumer (C — fuse RMSNorm/SwiGLU/gate*sigmoid + absmax + int8
//!   quantize into one kernel when the activation feeds a GEMV that reads
//!   int8; eliminates the intermediate f32 HBM round-trip; distinct from
//!   fuse-quant-matmul which is quantize+matmul), cuda-graph-scalar-via-
//!   device-pointer (D — ship a `_devpos` variant that reads scalars from a
//!   device pointer dereferenced at kernel runtime so the captured CUDA graph
//!   can process different inputs each launch; scalar args get baked into the
//!   captured graph at capture time). Corpus: **155 rules across 15 categories
//!   (A–O)**. `riir-gpu` remains open (23 of ~200 files mined; `cudarc_kernels/`
//!   fully covered).
//! - **Batch 23 (Research 024, 2026-08-14):** mined the `attention_cubecl/`
//!   directory — `CubeCL` flash-attention decode cluster (`mod.rs`, 1573 lines).
//!   This is the `CubeCL` portable-path counterpart to the Batch 22 CUDA raw
//!   port. 5 new rules: combined-kv-buffer-keys-then-values (A — store keys
//!   and values as a single contiguous buffer `[keys | values]` to halve
//!   buffer bindings + coalesce via one `kv_off` index), gqa-kv-head-sharing-
//!   bandwidth-reduction (A — Grouped-Query Attention: share KV heads across
//!   query heads via `kv_group = head_idx * n_kv_head / n_head`; reduces KV
//!   cache bandwidth by `n_head/n_kv_head`×; e.g. 2× for Gemma 2 2B's 8:4),
//!   softcap-tanh-attention-score (B — Gemma's `softcap * tanh(score/softcap)`
//!   bounds raw logits to `[-softcap, +softcap]`; smooth + differentiable,
//!   unlike clamp; `softcap=0` disables for LLaMA/MiniCPM), fold-query-tokens-
//!   for-occupancy (D — when `n_head < SM_count`, fold multiple speculative-
//!   decode query tokens into one workgroup via `fold_factor()`; largest
//!   divisor of `seq_len_q` ≤ `workgroup_size/n_head`), hardcoded-fast-path-
//!   jit-specialization (D — dispatch a hardcoded kernel variant when params
//!   match a known config so the JIT can constant-fold dims into optimized
//!   Metal/WGSL shaders; ~24% decode throughput gain on M3 Max).
//! - **Batch 24 (Research 025):** 4 rules from `cudarc_kernels/backward.rs`
//!   (1923 lines; Issue 641 per-layer backward CUDA kernels): widen-index-
//!   multiply-to-64bit (A — cast one operand of an address-producing multiply
//!   to 64-bit when position × stride can exceed 2^31; int32 wraps silently),
//!   dual-accumulator-single-reduction-sweep (B — two block reductions over
//!   the same data fused into one sweep: shared loads + shared barrier tree;
//!   (`RMSNorm` backward's sum(x²) + `dot(grad_y·γ·x)`), dual-grad-same-pass
//!   (C — both partials of a product-rule activation emitted from ONE kernel
//!   sharing input reads + one sigmoid evaluation), broadcast-uniform-skip-
//!   reduce (E — thread-uniform values derived from already-reduced
//!   broadcasts must be broadcast, not re-reduced; re-reducing multiplies by
//!   blockDim.x — the T7.2 validation bug in softmax backward).
//! - **Batch 25 (Research 026):** 5 rules from the Gemma cluster
//!   (`gemma2_cubecl/` + `gemma4_cubecl/`): device-side-argmax-minimal-download
//!   (D — greedy decode needs ONE u32, not the logits: run argmax on device,
//!   download 4 B instead of ~1 MB/token, ~250,000× smaller boundary
//!   crossing), monotone-transform-elision-under-argmax (B — softcap
//!   `cap·tanh(x/cap)` is strictly increasing → argmax unchanged → skip the
//!   256K-tanh pass for greedy decode), fan-out-shared-input-single-sync
//!   (C — N INDEPENDENT sibling kernels sharing one input: upload once,
//!   clone the handle, queue all, first read executes the batched submission),
//!   hot-swap-weights-preserve-autotune-caches (D — `LoRA` training refreshes
//!   weight handles per step while keeping autotune + JIT caches; avoids
//!   ~seconds of re-benchmark + recompile per step), tree-reduction-depth-
//!   over-sequential-accumulate (B — plane tree depth ≈77 vs sequential
//!   depth 2304: ~30× better accuracy, prevents 26-layer gradient divergence,
//!   Issue 424). Corpus: 169 rules across 15 categories (A–O).
//! - **Batch 26 (Research 027):** 8 rules from the wgpu forward-orchestration
//!   cluster (`forward/` + the `buffer.rs` download substrate it consumes) —
//!   the host-side dispatch discipline previous kernel-only batches never
//!   touched: per-slot-uniform-buffer-write-ordering (D — wgpu flushes ALL
//!   `queue.write_buffer` calls before the encoder executes, so N dispatches
//!   sharing ONE uniform buffer all read the LAST write; one 64-byte uniform
//!   per slot, each wired into its own pre-built bind group — the Issues
//!   366/367/368 corruption lineage), derive-params-from-global-invocation-id
//!   (D — encode the per-item parameter in the dispatch grid and decode it
//!   in-kernel: one dispatch for `n_head × seq_len` workgroups with causal
//!   masking + GQA mapping computed inside, zero per-position uniform writes
//!   and zero per-position submits), merge-dispatches-into-single-compute-
//!   pass (D — dispatches within one compute pass execute IN ORDER, so the
//!   consumer reads the producer's writes: 6 `LoRA` dispatches in one pass,
//!   input saves riding the copy channel with no pass at all),
//!   batched-downloads-single-sync-cycle (D — N readbacks share one encoder,
//!   submit, `map_async`, and poll; ~1.28 ms per sync measured regardless of
//!   data size), chunk-encoder-submits-below-driver-limit (D — Metal
//!   DEADLOCKS past a compute-pass-per-encoder ceiling; chunk to ~48
//!   passes/encoder and submit each chunk immediately), prebuilt-bind-
//!   groups-fixed-buffer-combos (A — bind groups for fixed buffer combos are
//!   built once at init: ~768 `create_bind_group` calls per forward → 0),
//!   host-cache-immutable-device-weights (A — constant weights cloned
//!   host-side at init; per-call download was the #1 forward bottleneck at
//!   2 sync stalls), defer-readback-until-after-submit (A — downloading
//!   mid-encoder-construction reads pre-submission stale state; record the
//!   correction and apply it after submit + completion). Corpus: **177 rules
//!   across 15 categories (A–O)**. `riir-gpu` remains open (38 of ~200 files
//!   mined; the forward/ cluster + buffer.rs download substrate assessed).
//! - **Batch 27 (Research 028):** 6 rules from the wgpu backward clusters
//!   (the `backward/` + `backward_dflash/` directories — the low-rank-adapter
//!   backward pass host orchestration + the `DFlare` concat-KV backward):
//!   `staging-packed-uniforms-encoder-ordered-copies` (D — the complementary
//!   fix to per-slot buffers: pack ALL uniform params into ONE 16-byte-aligned
//!   staging vec, upload once, distribute via `encoder.copy_buffer_to_buffer`
//!   immediately before each consuming dispatch — the encoder timeline lands
//!   each copy exactly between dispatches, so ONE shared uniform can change
//!   value per dispatch), `identical-uniforms-share-single-slot` (D — the
//!   exemption to the write-ordering hazard: sharing is safe IFF every write
//!   is byte-identical, the last write being idempotent with all earlier
//!   ones; N uniforms + N bind groups → 1), `persistent-zeros-source-encoder-
//!   copy-clear` (A — re-zeroing accumulators between dispatches needs
//!   encoder-timeline ordering: a device buffer zeroed once at init + copy
//!   clears; queue writes flush before the whole encoder so layer 1 would
//!   accumulate on top of layer 0's values), `fuse-sibling-target-grads-
//!   single-kernel` (C — N sibling targets sharing the same two backward
//!   kernels fuse per KERNEL KIND, not per target: one summed gradient + one
//!   grid-sized param-grad dispatch; 6 → 2), `per-layer-strided-grad-
//!   destination` (D — when a consumer needs per-layer partitioned
//!   gradients, write layer-major strided offsets directly from the same
//!   dispatches: the split falls out for free, no de-interleave pass),
//!   `snapshot-transient-grad-for-deferred-download` (A — a host-needed
//!   gradient living in an overwrite-doomed temp is pinned by an encoder-
//!   ordered copy into a persistent buffer, downloaded after submit — the
//!   LIFETIME complement to defer-readback's TIMING rule). Corpus: **183
//!   rules across 15 categories (A–O)**. `riir-gpu` remains open (42 of
//!   ~200 files mined; the `forward/` + `backward/` + `backward_dflash/`
//!   orchestration clusters assessed).
//! - **Batch 28 (Research 029):** 10 rules from the two largest single
//!   files in riir-gpu — the deltanet `CubeCL` cluster (`deltanet_cubecl.rs`
//!   decode-time recurrence + `deltanet_chunked_cubecl.rs` chunkwise-
//!   parallel prefill, Issue 652 / Plan 533, algorithm Yang & Wang 2024):
//!   `row-owned-register-blocked-recurrence` (G — decompose the per-head
//!   state matrix WITHIN one decode step: one workgroup per (head, row),
//!   the row register-blocked into 4 strided columns per lane, all five
//!   algebra steps on registers between exactly ONE global read + ONE
//!   write — 6 passes over S → 2, ~3× cut of the gating memory quantity,
//!   plus 32× occupancy headroom), `workgroup-equals-plane-native-
//!   reduction` (E — size the workgroup to EXACTLY one hardware plane and
//!   compensate width via register blocking: the native shuffle reduction
//!   then covers the full logical reduction, broadcasts for free, and no
//!   threadgroup memory or barrier exists at all), `smem-broadcast-
//!   scalar-then-parallel-scatter` (E — after a workgroup reduction, the
//!   leader publishes the resulting scalar through the already-reduced
//!   slot and ALL threads scatter their own column: 1 global write per
//!   thread instead of `head_dim` serial writes from one idle-heavy
//!   leader), `token-flattened-elementwise-modulo-shared-weights` (D —
//!   per-token elementwise launches flatten `[p, n_head]` into ONE 1-D index
//!   space with per-head weight tables indexed `i % n_head`: 6144
//!   dispatches → 48, each launch's ~25 CPU allocations amortized away),
//!   `fused-conv-state-shift-dot-silu` (C — the decode conv1d shifts its
//!   sliding window IN PLACE, convolves from the freshly shifted state,
//!   applies `SiLU`, and writes back over the input — one kernel, zero
//!   intermediates, state persists across steps), `softplus-piecewise-
//!   saturation-clamp` (B — `ln(1+e^x)` saturates: x for x > 20, 0 for
//!   x < −20, transcendental only in the safe band; thresholds pinned to
//!   the CPU reference for GPU/CPU bit-comparability), `reverse-running-
//!   decay-weight` (G — the intra-chunk pairwise decay matrix dematerialized
//!   into ONE running scalar carried by the consumer loop running j from t
//!   DOWN to 0: the empty product (=1 at j=t) anchors the recursion and
//!   each step multiplies α[j] after use), `split-decay-outputs-eliminate-
//!   readback` (D — compact packing is a pessimization when it breaks
//!   consumer layouts: write each output component directly into the
//!   buffer shape its consumer reads and the device→host→device unpack
//!   round trip disappears entirely), `carry-dual-layout-dead-slot` (L —
//!   the prefill carry producer parameterized (stride + offset) to write
//!   the decode consumer's native sliding-window layout directly, leaving
//!   slot 0 stale because the decode shift provably overwrites it before
//!   any read), `nonlinearity-forces-raw-input-buffers` (D — the negative
//!   space of in-place aliasing: a sequential in-place producer trick is
//!   incompatible with batched execution when a nonlinearity intervenes,
//!   because later tokens' windows read earlier tokens' POST-activation
//!   values — separate raw read-only inputs + write-only outputs are the
//!   correctness-enabling shape). Corpus: **193 rules across 15 categories
//!   (A–O)**. `riir-gpu` remains open (44 of ~200 files mined; the
//!   deltanet `CubeCL` cluster assessed). Mining also surfaced a confirmed
//!   production bug (cross-chunk `plane_sum` mixing partials of different
//!   columns → block-constant output) — filed as a riir-ai issue.
//! - **Batch 29 (Research 030):** 10 rules from the decode-path fusion
//!   cluster — `deltanet_input_proj_fused.rs` (Issue 602: the 4 `DeltaNet`
//!   input-projection ternary GEMVs chained into one command buffer) +
//!   `epilogue/` (Plan 106 Track 3: the CODA GEMM-plus-epilogue cluster —
//!   `mod.rs` + `coda_primitives` + `gemv_residual` + `norm_residual`):
//!   `defer-readback-gated-by-live-output-size` (A — deferral is NOT
//!   unconditional: 5 concurrent ~70 KB FFN buffers measured 16% SLOWER
//!   via memory pressure while ~8 KB of input-projection outputs chain
//!   freely — gate on total live bytes), `weight-handle-cache-keyed-by-
//!   allocation-identity` (A — a hook receiving CPU weight refs resolves
//!   to cached device handles via the allocation's pointer pair, with an
//!   on-the-fly miss path), `first-readback-pays-queue-drain` (D — after
//!   one dispatch burst the first read drains the queue and the rest
//!   return immediately: syncs are a function of bursts, not read calls),
//!   `epilogue-at-register-write-phase` (C — the CODA insight: memory-
//!   bound elementwise ops execute while the GEMV output is still in
//!   registers, riding lane 0's single store), `delay-rms-scale-past-
//!   gemv-epilogue` (C — the commutation RMSNorm(x)@W = r·(x·γ)@W splits
//!   the norm into extract/γ/defer with the honest 3→3 accounting),
//!   `pack-scalar-params-into-combined-buffer` (D — the ~4-5 Array-param
//!   budget met by one packed f32 params buffer, derived values host-
//!   computed, u32s bitcast through the pack), `enum-dispatch-separate-
//!   kernel-per-variant` (M — no generics in `#[cube]` kernels → host-
//!   level enum + one branch-free kernel per variant + metadata-driven
//!   plumbing), `epilogue-must-be-workgroup-local` (E — fusion legality
//!   is data OWNERSHIP scope, not just dependency: attention stays 9
//!   dispatches while post-attn drops to 1), `launch-unchecked-caller-
//!   owned-size-contract` (D — elide per-launch validation into a
//!   documented `# Safety` contract at the launcher seam), and
//!   `fast-math-contraction-behind-feature-flag` (B — a `cfg_attr` pair
//!   keeps strict-FP the byte-identical default while the dot loop
//!   contracts to FMA only on the opt-in build). Corpus: **203 rules
//!   across 15 categories (A–O)**. `riir-gpu` remains open (49 of ~200
//!   files mined). Mining also surfaced 2 latent cache hazards (pointer-key
//!   staleness on model reload; the key covers only qkv, not z/a/b) and a
//!   stale-doc-numbers bug in `epilogue/mod.rs` L43 — filed as an issue in
//!   the `riir-ai` repo.
//! - **Batch 30 (Research 031):** 6 rules from the D2F training cluster —
//!   `dllm/mod.rs` (Plan 068: discrete-diffusion LM GPU training — the
//!   bidirectional dLLM trainer, the asymmetric distillation loop, the
//!   direct block-causal trainer, and the `RePlaid` adaptive noise schedule):
//!   `zero-init-side-branch-frozen-base-path` (M — run the frozen distillation
//!   teacher through the SAME adapter-capable forward with B=0: W·x +
//!   B·(A·x) = W·x exactly — one code path + one weight set for both
//!   modes), `counter-derived-seed-stateless-noise` (E — the corruption
//!   RNG seeded from ((step << 32) | epoch): every iteration's noise is a
//!   pure function of its indices, replays standalone, and the seed
//!   crosses to the GPU as one uniform), `predicate-gated-skip-empty-
//!   workset-step` (D — one host-side integer check elides the ENTIRE
//!   forward/loss/backward/optimizer batch when masking drew zero, and
//!   guarantees the count-based loss normalizer never divides by zero),
//!   `share-pipeline-set-across-subsystems` (D — one Arc-shared pipeline
//!   set handed to every subsystem constructor: WGSL validation +
//!   compilation paid once per run), `pad-uniform-pod-to-min-binding-size`
//!   (N — explicit _pad u32 fields pin every uniform param struct to
//!   exactly 16 B so one fixed-size buffer helper serves all kernels,
//!   with `size_of` tests pinning the layout in CI), and
//!   `fuse-count-into-mutation-pass` (C — the masked count accumulated
//!   INSIDE the corruption loop instead of a second O(n) scan; the count
//!   feeds both loss normalization and the empty-workset gate). Corpus:
//!   **209 rules across 15 categories (A–O)**. `riir-gpu` remains open (50
//!   of ~200 files mined). Mining also surfaced a unit-incoherent sign
//!   basis in `RePlaid` `adapt()` + a tracker-state orphaning bug in
//!   `adapt_ratios()` + error-swallowing `unwrap_or_default()` on GPU
//!   downloads — filed as an issue in the `riir-ai` repo.
//! - **Batch 31 (Research 033):** 8 rules from the training-substrate
//!   cluster — `lora/mod.rs` + `optimizer.rs` + `dataloader.rs` +
//!   `buffer.rs` (the layers UNDER the dllm training loop mined in
//!   Batch 30): `ragged-pack-offset-table-fused-dispatch` (D — the six
//!   per-adapter GEMV dispatches repacked into contiguous buffers + a
//!   prefix-sum offset table so ONE launch over Σ `out_dim` covers every
//!   adapter: ragged segments need an offset table, a modulo cannot
//!   identify them), `twin-projection-shared-delta-adapter` (L — GQA K/V
//!   twins share ONE adapter pair: params −33%, optimizer dispatches −1
//!   per layer, KV delta cache halves at inference),
//!   `min-rank-inert-adapter-zero-alpha` (M — structurally-required-but-
//!   inert adapters allocate rank=1 + alpha=0: minimum legal footprint,
//!   annihilated by scale, not by buffer contents),
//!   `debug-only-gpu-label-macro` (M — cfg-split label macro: debug gets
//!   format!'d capture labels, release gets a typed None constant),
//!   `sync-map-result-stack-cell` (A — poll(Wait) IS the barrier, so the
//!   map callback parks its result in an `UnsafeCell` instead of an
//!   Arc<Mutex>: zero lock + zero alloc on the readback critical path),
//!   `staging-reuse-grow-only-map-prefix` (A — one loop-owned grow-only
//!   `MAP_READ` staging buffer (~50-500μs driver alloc amortized to zero
//!   steady-state; maps only the copied prefix), `mapped-at-creation-
//!   init-upload` (A — one-shot weights upload via `create_buffer_init`:
//!   no encoder, no submit, no queue-timeline ordering hazard), and
//!   `dtype-normalize-once-at-upload` (N — bf16→f32 is a bit-shift; do
//!   it once at ingestion instead of per-dispatch forever). Corpus:
//!   **217 rules across 15 categories (A–O)**. Mining ALSO surfaced the
//!   CRITICAL `AdamWOptimizer` shared-uniform truncation — every recorded
//!   pass saw the LAST write's `param_count`, silently training only 25%
//!   of `Mlp1.B`/`Mlp2.A` in every GPU `LoRA` loop — FIXED as riir-ai Issue
//!   679A (per-slot uniforms) + 10 residual hazards filed (Issue 679
//!   B1-B10).
//! - **Batch 32a (Research 034):** 11 rules from the `edge_lora` CORE cluster —
//!   `edge_module.rs` + `types.rs` + `training.rs` + `adaptive_width.rs`
//!   (host-side training orchestrators; the first half of the `edge_lora`
//!   module, the 32b half = self-play/arena/consolidation):
//!   `caller-owned-split-scratch` (A — hot-path fn takes ONE caller-owned
//!   scratch, `split_at_mut` carves intermediate+output, returns a
//!   borrowed view; trait-shaped allocating paths quarantined as cold
//!   adapters), `inplace-gate-scale-at-funnel-bottleneck` (C — the sigmoid
//!   gate runs IN PLACE on the rank-wide intermediate AND absorbs the
//!   broadcast scale: rank ops, not `out_dim`, and no wide second pass),
//!   `sign-branch-stable-sigmoid` (B — branch on sign so exp's argument is
//!   always <= 0; the naive form overflows f32 exp at x < -88.7),
//!   `incremental-multi-part-hash-no-concat` (A — BLAKE3 `hasher.update`
//!   per tensor replaces materializing `a || b`: the streaming update IS
//!   the concatenation, zero per-step allocation on the commitment path),
//!   `bool-fields-over-bitset-hot-reads` (L — the REGIME BOUNDARY of
//!   packing: per-tick-read flags stay as bools (decode ALU dominates);
//!   pack only when bytes streamed dominate), `per-layer-grad-norm-lr-
//!   equalization` (B — per-step per-layer grad-norm LR scaling
//!   `min(max_norm/layer_norm, cap)` combats a measured ~1000× vanishing
//!   gradient; zero-norm → 1.0 rails), `width-invariant-superset-
//!   training` (D — ONE superset weight set trained across sampled widths
//!   serves every inference budget; gate: width-1 ≥ 95% of width-4),
//!   `superset-sized-scratch-across-variants` (A — scratch sized ONCE for
//!   the worst-case variant; caveat: consumers with exact-length checks
//!   force per-variant allocs instead), `active-index-grad-scatter-
//!   subset-backward` (H — backward in dense sub-space + precomputed
//!   index scatter into the full buffer; inactive params zero by
//!   construction, no masks, no atomics), `inplace-grad-accumulate-
//!   deferred-postscale` (B — accumulate RAW per sample, ONE post-loop
//!   reciprocal sweep: 1 division total, not batch×params), and
//!   `fuse-loss-and-output-grad-one-pass` (C — loss scalar + analytic
//!   output-gradient from the SAME diff in one sweep). Corpus: **228
//!   rules across 15 categories (A–O)**. Mining ALSO surfaced the
//!   `AdaptiveWidthTrainer` per-episode construction storm (`edges.clone()` +
//!   fresh `TopologyTrainer` + fresh `ForwardCache` + fresh `EdgeGradients`
//!   per EPISODE, root cause = exact-length cache check) + silently ignored
//!   `TrainingConfig` fields (`weight_decay`/`grad_clip_norm`/
//!   `per_layer_lr_scale`) + misreported `mean_weighted_loss` — filed as a
//!   riir-ai issue.
//! - **Batch 32b (Research 035):** 10 rules from the `edge_lora` training
//!   half — `topology_trainer.rs` (1468L, the topology-evolution trainer),
//!   `chain_commit.rs`, `sigmoid_gate.rs`, and `mod.rs` (chain commitment
//!   and per-edge additive gating):
//!   `static-classification-hoist-to-routing-table` (D — the hot loop
//!   re-classifies immutable topology per call via an O(L) scan per edge
//!   plus a fresh Vec per call; classify ONCE at construction into CSR-style
//!   buckets — notably `edge_source_layers()` already computed the exact
//!   mapping but only a cold path consumed it), `sigmoid-deriv-recovered-
//!   from-output` (A — σ'(x) = σ(x)·(1−σ(x)) makes the derivative a pure
//!   function of the OUTPUT: cache only the post-activation, recover the
//!   derivative algebraically incl. through a scale factor — halves
//!   activation-cache traffic), `fuse-weight-grad-input-grad-single-
//!   matrix-visit` (C — the weight-grad outer product WRITES B's grads
//!   while the input-grad transposed matvec READS B: one visit per row
//!   serves both roles), `needless-swap-temp-hoist-to-scratch` (A — a
//!   'defensive' per-iteration `vec![0.0; hd]` motivated by a FALSE
//!   aliasing premise (read buffer ≠ write buffer): write the destination
//!   directly; genuine ping-pong temps are loop-carried state in the
//!   persistent scratch), `scoped-init-at-consume-site` (A — blanket
//!   whole-scratch `clear()` memsets dead lanes + buffers the consumer
//!   re-zeroes anyway: only ACCUMULATION targets need pre-zeroing, scoped
//!   to the live window at the consume site), `monomorphize-per-element-
//!   trait-calls` (B — per-node `&dyn` vtable indirection in the hot loop
//!   → generic `+ ?Sized` (the same file's backward is already generic;
//!   the inconsistent pair was the evidence)), `additive-sigmoid-gates-
//!   not-softmax-routing` (E — softmax routing forces a cross-edge
//!   reduction barrier (max+sum) before ANY gate is final; per-edge
//!   independent sigmoid gates compose additively — embarrassingly
//!   parallel, multiple edges simultaneously near 1.0 by design; the
//!   house sigmoid-not-softmax rule as a kernel-corpus rule),
//!   `commit-over-maintained-item-digests` (B — container commitment
//!   digests the maintained 32-byte per-item digests: O(items), not
//!   O(total payload bytes) per commit), `verify-once-at-trust-boundary`
//!   (D — the load path re-verifies at every layer (deserialize →
//!   `edges_from_bundle` → per-artifact re-hash): verify ONCE where
//!   untrusted bytes become trusted state, return a capability type;
//!   the canonical path paid up to 3 full BLAKE3 passes per load), and
//!   `derive-shape-from-payload-not-cached-field` (A — no cached `in_dim`
//!   field that can drift: `gate_vectors.first().map(|v| v.len())` at the
//!   API boundary is the single source of shape truth; the desync bug
//!   class becomes structurally impossible). Corpus: **238 rules across
//!   15 categories (A–O)**. 21 candidates dropped as duplicates/thin
//!   (routing-table-per-call → covered combos; unroll/scratch/prepass
//!   patterns already in corpus). Mining ALSO surfaced the hot-loop
//!   allocation storm (per-node `vec!` ×2 sites + per-edge `to_vec()`
//!   borrow workaround) + the O(E·L²) routing re-derivation + dead
//!   scratch clears + a false-premise aliasing comment — filed as a
//!   riir-ai issue.
//! - **Batch 32c (Research 036):** 13 rules from the `edge_lora`
//!   self-play/arena/consolidation half — `sleep_consolidation.rs`,
//!   `arena_eval.rs`, `cross_game_edge.rs`, `cross_game_real.rs`,
//!   `{go,bomber,fft}_self_play.rs`:
//!   `incremental-centroid-running-sum` (C — the greedy clustering loop
//!   recomputes each cluster centroid from scratch per comparison: full
//!   member sweep + fresh Vec per (item, cluster) pair; maintain
//!   (sum, count) per cluster instead — the numeric-aggregate twin of
//!   digest maintenance), `length-prefix-shape-faithful-hash` (B —
//!   payload-only multi-part hashing is shape-blind: a=[1,2],b=[3] and
//!   a=[1],b=[2,3] collide; feed part lengths into the stream FIRST),
//!   `order-stable-topk-via-index-sort` (D — sort an INDEX array by
//!   score, truncate to the top-K set, re-sort indices ascending: the
//!   items never move + the output is canonical original order),
//!   `make-unmake-over-clone-per-candidate` (A — candidate search
//!   clones the whole state per probe; apply in place + roll back the
//!   recorded delta, bit-identical, zero per-candidate allocation),
//!   `argmax-rng-tie-break-collect-ties` (B — `max_by` returns the first
//!   max (hidden move-order priority) and softmax sampling adds
//!   normalization to solve a tie problem; one sweep collects
//!   epsilon-ties + one seeded RNG draw), `shape-gated-warm-start-
//!   slot-copy` (D — warm-start copies slot-by-slot only when the full
//!   shape tuple matches; mismatched slots learn during training),
//!   `domain-as-data-not-algorithm-fork` (D — the cross-game aspect is
//!   in the DATA, not the algorithm: convert episodes, delegate to the
//!   unchanged loop; no forked trainer), `one-sweep-spatial-feature-
//!   fanout` (C — 12 spatial statistics from ONE board visit via
//!   per-cell classification indices + a signed indicator + geometry-
//!   derived denominators), `deterministic-tiling-projection-tables`
//!   (A — a modelless fixed projection as construction-time tables:
//!   modulo schedule + even-spacing-with-jitter phases, same seed
//!   rebuilds the identical encoder), `latent-encode-at-capture` (A —
//!   snapshot the latent encoding at capture instead of buffering raw
//!   states: peak memory moves × `hidden_dim`, not moves × full state),
//!   `non-saturating-outcome-reward-floor` (B — raw 0/1 outcomes zero
//!   the gradient weight of every losing episode; 0.15 + 0.70 · clamp
//!   keeps losses teaching), `collect-then-resolve-snapshot-batch` (E —
//!   simultaneous-turn loops collect ALL selections against the frozen
//!   pre-tick snapshot (read-only, parallelizable) then resolve in
//!   fixed order: no information leak, order-independent outcomes), and
//!   `timeout-scalar-tiebreak-decisive-outcome` (D — a capped game
//!   falls through to a maintained-scalar (HP) tiebreak instead of a
//!   flat draw: signal density at zero maintenance cost). Corpus:
//!   **251 rules across 15 categories (A–O)**. 14 candidates dropped
//!   as duplicates/thin (scratch reuse + `legal_buf` hoisting + seed
//!   derivation + 3-accumulator sweeps + modulo zip-cycling + digest
//!   audit trail + per-tick grid-view rebuild etc. — all covered by
//!   existing rules; the grid-view rebuild went to the issue as the
//!   naive side). Mining ALSO surfaced the quadratic centroid storm +
//!   swallowed failed move + `warm_start` weight duplication + per-call
//!   dataset deep-clone + the false-premise sigmoid comment + the dead
//!   init-touch loop + the Wait-vs-continue mismatch + the wasted
//!   encodes — filed as a riir-ai issue.
//! - **Batch 33 (Research 037):** 7 rules from the `spectralquant`
//!   calibration cluster — `calibration.rs`, `rotation.rs`, `qjl.rs`
//!   (the calibration path Research 016 explicitly deferred; the
//!   cluster is bench-only today, sole consumer
//!   `benches/spectralquant_bench.rs`):
//!   `grid-over-output-thread-private-sweep` (E — grid over the OUTPUT
//!   matrix, the long `seq_len` axis swept thread-private in registers,
//!   one store per element: zero cross-thread reduction, no partials
//!   buffer, no reduce kernel), `buffer-set-struct-two-tier-dispatch`
//!   (D — all buffers a kernel family needs hoisted into ONE struct
//!   bound to the config; the preferred entry only writes uniform
//!   content, the raw entry self-allocates for cold callers),
//!   `slot-offset-partial-buffer-write` (A — update one (pos, head)
//!   slot via a computed byte offset mirroring the kernel's base
//!   index; `d_h`×4 bytes, not the whole tensor),
//!   `immutable-operand-upload-at-set-creation` (A — V^T / codebooks /
//!   sign-matrix uploaded ONCE in the buffer-set constructor; mutable
//!   buffers created empty; dispatch never sees operand bytes again),
//!   `selective-projection-effective-rank-head` (B — after an
//!   energy-concentrating transform, the projection operator runs on
//!   the top `d_eff` coords only; operator + FLOPs scale with effective
//!   rank, not ambient dim), `derived-scalar-host-computed-in-uniform`
//!   (N — config-derived scalars computed once on the host + shipped
//!   in the uniform: CPU reference and kernel consume bit-identical
//!   f32 by construction; WGSL sqrt is 2.5-ULP, not correctly
//!   rounded), `rademacher-signs-over-gaussian-projection` (B — ±1
//!   entries: one coin flip per entry, ±1.0 exact in f32 so every
//!   product is exact; conditional-negate strength reduction licensed
//!   but unrealized in the source kernel). Corpus: **258 rules across
//!   15 categories (A–O)**. ONE seed REJECTED on verification:
//!   two-stage tile→reduce is NOT what covariance.wgsl does — the
//!   producer writes no tile partials, so `n_tiles` > 1 would reduce
//!   uninitialized memory (filed as riir-ai Issue 686 H1, not a rule —
//!   encoding it would have put a bug in the corpus as wisdom). 11
//!   further candidates dropped as duplicates/thin (`offset_of!` pin
//!   tests → completion of pad-uniform-pod; flat-1D modulo decode →
//!   derive-params + token-flattened; sign-matrix bitpacking →
//!   bool-fields regime boundary; smem staging + coalescing variants →
//!   covered). Mining ALSO surfaced the layer_offset-dead-in-kernel
//!   multi-layer hazard + the `create_uniform_buffer` doc-lie + the
//!   per-dispatch bind-group family — filed as riir-ai Issue 686.
//! - **Batch 34 (2026-08-15, Research 038):** the Gemma-4 TRAINING
//!   cluster (`gemma4_cubecl_train/`: mod.rs + `backward_gpu.rs` — hybrid
//!   GPU training forward + Phase 2.5 GPU backward; the training
//!   counterpart of Batch 25's inference-side Gemma cluster):
//!   `exact-op-parity-for-analytic-backward` (N — the training forward
//!   evaluates the EXACT op the analytic backward differentiates;
//!   fast_tanh-class approximations bias every gradient), `mirror-ring-
//!   store-sliding-window-contiguity` (A — 2·sw mirrored ring makes any
//!   ≤sw window contiguous by construction; raw-index reads need
//!   `seq_len` ≤ 2·sw), `split-dispatch-expose-fused-intermediate` (D — a
//!   fused chain that discards its intermediate forces consumers to
//!   re-launch the producer; ship a split entry), `preallocated-
//!   activation-slots-inplace-save` (A — save activations into
//!   pre-sized [seq][dim] slots; the forward loop is alloc-free),
//!   `hybrid-cpu-elementwise-gpu-throughput-sync-points` (D — GPU takes
//!   only throughput-bound kernels; elementwise runs CPU-side between
//!   the 4 per-layer syncs), `pre-transposed-consumer-layout-handles-
//!   build-once` (L — backward's W^T materialized once as resident
//!   handles under the frozen-base contract), `shape-matched-sibling-
//!   weight-grads-share-input-loop` (C — wk+wv / gate+up rank-1 updates
//!   share ONE walk of the shared input), `op-major-backward-loop-
//!   inversion-batch-sequence-axis` (D — positions are free inside each
//!   backward op stage; batch each stage into one GEMM + one readback),
//!   `backward-helper-expose-shared-norm-statistic` (H — rmsnorm
//!   backward must return `inv_rms`, not hide it from the gamma-grad
//!   path). Corpus: **270 rules across 15 categories (A–O)**. TWO seeds
//!   resolved by verification: the softcap backward does NOT recompute
//!   tanh — it algebraically recovers it from the cached post-cap
//!   logits (already `sigmoid-deriv-recovered-from-output`); the
//!   dual-KV-cache "pattern" was REJECTED as wisdom — it's an avoidable
//!   2-3× duplication (hazard H9). Bug yield filed as riir-ai Issue
//!   687: mirrored-ring backward OOB panic for `seq_len` > 2·sw (P1,
//!   latent), backward-handle staleness + self-contradictory `LoRA` doc
//!   (P1), Phase 2 processing zero-gradient positions, the
//!   ~2.06M-alloc and 345,088-round-trip storms, the CPU weight-grad
//!   dominance contradicting the header's bottleneck claim, plus 8 more.
//! - **Batch 35 (2026-08-15, Research 039):** the Gemma-2 TRAINING
//!   cluster (`gemma2_cubecl_train/`: `mod.rs` + `attention_gpu.rs` — the
//!   fused causal attention kernel of Issue 430 Option B + the hybrid
//!   `LoRA` training forward/backward; the training counterpart of Batch
//!   25's inference-side cluster, with resident.rs deferred to a later
//!   batch): `mask-sentinel-matches-reduction-identity` (E — masked
//!   lanes PARTICIPATE in a block reduction by writing the identity
//!   element, and the sentinel is REWRITTEN between reductions with
//!   different identities: -inf for max, then 0.0 before the sum),
//!   `smem-staging-gated-by-cross-thread-reuse` (A — stage an operand
//!   into smem iff its within-workgroup reuse exceeds one; single-use
//!   operands stream from global in the same dot loop),
//!   `kernelize-host-chain-after-sync-batching-floor` (C — a
//!   host-serviced segment floors at 2 syncs (down+up) after all
//!   batching; kernelize it when intermediates are chain-local and the
//!   host does no work in the gap — the 52 = 26 layers x 2 proof),
//!   `block-reduction-separate-scratch-runtime-strides` (B — reduce
//!   into separate scratch (the source feeds a later pass) + strides
//!   derived from the runtime extent, never a hardcoded unroll — both
//!   failure modes shipped and failed G1 on 4090),
//!   `saturating-nonlinearity-recovery-breaks-near-cap` (N — recovering
//!   a derivative from the cached output yields exactly 0 once the
//!   output rounds to 1.0 in f32; recompute the RAW argument when
//!   saturation is reachable — the codebase makes the opposite choice
//!   at its two sites), `adapter-grad-join-mirrors-forward-delta-
//!   insertion-point` (H — additive CPU-side `LoRA` deltas on GEMV
//!   outputs mean the backward joins the adapter grad at the same
//!   point and the base transposes are immortal by construction; the
//!   merged convention silently drops the term — Issue 687 H2),
//!   `side-consumer-readback-alias-live-handle-for-dependent-dispatch`
//!   (A — read an intermediate for side consumers but hand the next
//!   dispatch the still-live handle; the re-upload burns ~53 MB/step),
//!   `quadratic-attention-intermediates-recompute-from-linear-saves`
//!   (A — save the Theta(N x d) tensors, recompute the Theta(N^2)
//!   chain in hoisted scratch; the recompute also yields the raw
//!   pre-softcap argument the saturating backward needs). Corpus:
//!   **282 rules across 15 categories (A–O)**. ONE coordinator seed
//!   KILLED by verification ("thread role rotation" is ambient fused-
//!   kernel structure, not decision content — falsification 3-for-3);
//!   Seed 2 CORRECTED (the 52 is post-batching, not pre — that's what
//!   makes the floor rule distinct). 12 candidates dropped as
//!   duplicates/thin. Bug yield filed as riir-ai Issue 688 (15
//!   hazards: the 3-way sync-count doc inconsistency, ~1.1 GB/step
//!   alloc churn from unused `_into` variants + the engine doc-lie,
//!   ~82 MB dead activation slots, the per-launch params buffer, the
//!   256-constant triplication, un-asserted `q_dim`/`kv_dim` derivation,
//!   KV-cache liveness contract, per-layer grad-buffer churn, 262 MB
//!   `EngineActivations` per step, the 2.6x handle-memory doc
//!   understatement, the h-recompute ~9.7 G MACs, and more).
//! - **Batch 36 (2026-08-15, Research 040):** the Gemma-2 RESIDENT
//!   training cluster (`gemma2_cubecl_train/resident.rs` — the Plan `481/482`
//!   all-GPU `LoRA` training path: per-position GEMV forward + batched GEMM
//!   forward + batched backward; the deferred third file of the Batch 35
//!   cluster, completing it): `constant-scale-folded-into-upload-copy`
//!   (C — a hyperparameter-derived CONSTANT scale is folded into the
//!   upload COPY so no kernel ever applies it; the backward keeps the
//!   unscaled original — fold-into-copy, never into the source operand),
//!   `side-branch-operand-residency-matches-mutation-lifetime` (D — an
//!   aux computation riding a GPU hot path keeps ITS operands
//!   device-resident at the step boundary; the hybrid CPU-LoRA path paid
//!   ~70K sync round-trips and ran 4.8x slower than pure CPU),
//!   `activation-checkpoint-as-handle-clone-deferred-batch-readback` (D —
//!   the checkpoint medium during compute is the handle clone (a
//!   refcount bump), never an inline read; the tail `read_batched`
//!   collapses 364 syncs to 26),
//!   `training-forward-shed-decode-loop-shape` (D — the per-position
//!   loop + incremental KV cache is inherited DECODE structure; free the
//!   axis by making attention whole-sequence, ~55K dispatches → ~182),
//!   `sibling-dispatches-before-any-readback` (D — queue ALL independent
//!   sibling dispatches before the FIRST readback; the interleave
//!   serializes completely; applies with DIFFERENT input buffers),
//!   `independent-cpu-work-fills-dispatch-read-window` (D — CPU work
//!   independent of the readback belongs INSIDE the dispatch→read
//!   window; the `LoRA` `param-grad` half is the canonical hoistable work;
//!   visible-but-unexploited in source),
//!   `grad-terms-merge-before-shared-link-jacobian` (H — multiple loss
//!   terms through the SAME nonlinear link must SUM at the link input
//!   with ONE Jacobian application; adding a term after the Jacobian is
//!   silently WRONG, not just slower). Corpus: **282 rules across 15
//!   categories (A–O)**. FOUR seeds falsified by verification (F4 the
//!   per-position path already caches its cos/sin table via
//!   `RopeCosSinCache` + Batch 17 explicitly dropped cos/sin-table
//!   rules; F5 the env-var A/B gate is promotion process, its kernel
//!   content already in the B35 floor rule; B2 the ping-pong swap is
//!   `needless-swap-temp` fix(2)'s loop-carried scratch; B4 the scratch
//!   hoist is a 3-rule composition) + 2 premise corrections (F3 the
//!   per-position path's "ONLY sync point" doc-lie — it issues 93,440
//!   unbatched reads; B1 q/k/v consume different inputs so fan-out's
//!   premise doesn't apply). 1 weak candidate dropped (phase-disjoint
//!   buffer aliasing — 9 KB local win). Bug yield filed as riir-ai
//!   Issue 689 (15 hazards: ~10.2M-transcendental CPU `RoPE` recompute
//!   per forward from not saving `k_post_rope` (P2, cheapest fix), the
//!   93,440-read unbatched legacy readback, the 262 MB `g_logits_all`
//!   fresh alloc + dead zero-fill per backward step, the
//!   comment-lie `g_attn_out_vecs` per-layer allocations, the
//!   nested↔flat reshape round-trip ~327 MB/step, `read_handle` fresh
//!   Vecs ~1.2 GB/step download churn with the `read_handle_into` fix
//!   substrate already in-tree, missed CPU/GPU overlap windows, the
//!   rmsnorm scratch→dest copy API asymmetry, + more).
//! - **Batch 37 (2026-08-15):** the `Q4_K` TRAINING cluster — the trainer
//!   core and weight-buffer management (`gemma4_q4k_train/`: `mod.rs` 1,389 +
//!   `weight_buffers.rs` 553; the `QLoRA` frozen-`Q4_K`-base + `f32`-LoRA-delta
//!   Gemma-4 trainer; `forward_batched.rs` + `backward.rs` deferred to Batch 38
//!   on predicted dedup pressure) — **8 rules, corpus 282 → 290**
//!   (A 52, C 31, D 50, L 10, N 17): `kv-window-device-resident-ring-append`
//!   (A — a KV cache mutated by append + consumed every position lives ON
//!   the device as a persistent ring; only the NEW row crosses the bus —
//!   append-vs-snapshot transfer), `lm-head-loss-positions-only` (D — the
//!   loss-support set is known before the forward; prompt positions' vocab
//!   GEMV + readback + save are provably dead via the backward's
//!   `d_logits[p].is_empty()` skip), `verbatim-upload-on-format-match`
//!   (N — on-disk quant format == device target format → cast the mmap +
//!   upload raw blocks; NEVER dequantize-to-f32-and-requantize — the 4090
//!   OOM class; proposed independently by BOTH agents, merged),
//!   `stream-drain-free-source-during-build` (L — drain the source per
//!   unit during a one-time build: peak host memory O(unit), not O(model)),
//!   `identical-tensor-handle-clone-zero-reupload` (A — a tensor legally
//!   absent from the export because identical to a sibling → clone the
//!   device handle (refcount), never re-upload the bytes),
//!   `sparse-gather-scale-at-read-not-table-prepass` (B — a sparse read
//!   set plus a shared unscaled consumer select the GATHER as the fold
//!   point — the deliberately inverse regime of B36's upload-copy fold),
//!   `tiled-host-transpose-before-quantize` (A — cache-block the host
//!   transpose: naive inner-c store strides 15 KB; every store a cold
//!   line), `materialized-fast-path-bulk-slice-accessor` (D — a bulk
//!   `Option<&[f32]>` accessor branches ONCE per step; the materialized
//!   arm runs direct-index + rayon, not per-row enum dispatch). SIX seeds
//!   falsified by verification (highest-per-agent yet: `mod.rs` F1 the rope
//!   tables ARE cached once — 48 layers share 2 via `rope_table_idx`; F3
//!   `LoraSite::none()` is the correct frozen-base skip, not B31's inert
//!   adapter; F4 gammas built once at construction; F5 the 3 backward
//!   constructors are field-identical — no `merkle_root`-class miss;
//!   `weight_buffers.rs` F4 the setup path is pure enqueue, 0 round-trips;
//!   F5 the GEMV path already ships packed `Q4_K` + in-kernel dequant =
//!   the B15 direction) + 2 confirmations with regime corrections
//!   (scale-at-gather is CORRECT for a sparse read set; quantize runs
//!   once — but the one-time cost is paid TWICE: forward + transposed
//!   backward handles ≈ 14 GB GPU residency on a 24 GB 4090). 1 rule
//!   dropped as dedup (`variant-dedup-constant-table-by-index` —
//!   `share-pipeline-set-across-subsystems` + B17's rope-table-drop
//!   precedent). Bug yield filed as riir-ai Issue 690 (~19 hazards:
//!   43,008 blocking reads/step on the unbatched path (the file's own
//!   Bench 433 doc), ~127 MB/step dead `lm_head` readback at prompt=127,
//!   the dual-KV-cache quadruple-write ~402 MB/step, the O(S^2)
//!   full-attention window collect ~537 MB/step/layer — pure waste,
//!   rows already contiguous, ~40 GB/step sliding-window re-upload, the
//!   2× GPU weight residency, one-time dead zero-inits 7 GB + 48 GB,
//!   two doc-lies, + more).
//! - **Batch 38 (2026-08-15, Research 042):** the `Q4_K` TRAINING cluster,
//!   second half (`gemma4_q4k_train/`: `forward_batched.rs` 1,077 +
//!   `backward.rs` 941 — the layer-major batched forward, the 43,008 to 337
//!   dispatch fix, + the per-position and batched backwards; completes the
//!   cluster, `gemma4_q4k_train/` now FULLY MINED) — **4 rules, corpus
//!   290 → 294** (A 55, D 51): `env-flag-resolved-once-not-per-dispatch`
//!   (D — `std::env::var` on the hot path takes the global env lock +
//!   allocates a `String` per lookup; one instance sits IN FRONT of the
//!   autotuner's deliberately lock-free papaya cache hit),
//!   `flat-activation-slots-as-readback-target` (A — nested
//!   `[pos] → Vec<f32>` activation slots force a scratch + scatter two-copy
//!   tail after every batched readback; the container layout IS the copy
//!   count), `transient-spike-pins-persistent-scratch` (A — a one-shot
//!   `resize(batch × vocab)` ≈ 134 MB pins a persistent scratch at ~8× its
//!   recurring max; grow-only is right for recurring sizes and wrong for a
//!   non-recurring spike), `transposed-consumption-accumulate-not-gather`
//!   (A — `z = Bᵀ·g` against row-major B: k-outer column gather at stride
//!   `rank × 4B`, up to 16× read amplification, → i-outer row accumulation;
//!   summation order changes — fine for grads, NOT for bit-identity gates).
//!   ONE subagent rule KILLED by coordinator math (zero-gradient-position
//!   elision: K/V cross-position coupling re-introduces non-zero gradient at
//!   prompt positions after the topmost layer — support queries attend to
//!   prompt keys — so only the topmost layer's pre-attention chain + the
//!   head can skip; the same flag applies to Issue 687 H3's magnitude
//!   claim). Dedup kills: the backward's per-layer `RoPE` `powf` table rebuild
//!   (third strike — B17 drop + B36-F4 + B37-F1), sibling-batch region
//!   packing (composition of superset-sized + slot-offset), resize-churn
//!   (superset-sized unapplied), rayon-attention direct-write (a 2nd
//!   instance of materialized-fast-path in the SAME file), LoRA-delta
//!   add-pass fusion (B19), the RefCell-scratch API shape (ambient in 3
//!   rules' `opt_pattern`s), the B36 `sibling-dispatches` rule (a measured
//!   NON-application — Bench 437 found the noread combo ~16% slower on
//!   Metal; B29's live-output gate explains it). Bug yield filed as riir-ai
//!   Issue 691:
//!   the headline is that BOTH backward variants have ZERO in-tree callers
//!   (the 941-LOC file is unreached, which is how its dead `x_normed`
//!   compute survived), then dead `x_normed` in both Phase 1s, 48× per-layer
//!   `RoPE` table rebuilds while the trainer caches bit-identical tables, the
//!   ~94 MB/step clone storm, ~380 MB/step fresh output-Vec churn +
//!   ~380 MB/step redundant `hidden` re-uploads (5× per layer), the 134 MB
//!   scratch pinning, the dead `attn_scores` field, 97 env lookups/step,
//!   the strided `LoRA` z-gather at 2 sites, 2 doc inconsistencies.
//! - **Batch 39 (2026-08-15, Research 043):** the `KimiK3` full-model decode
//!   forward (`kimi_k3_gpu_forward.rs`, 2,601 LOC — the largest single
//!   unmined file; hybrid CPU/GPU decode stack: GPU GEMVs + CPU elementwise
//!   glue, 7 forward entry-point variants, dual weight-update paths, MLA KV
//!   cache rewind for the Ouro loop, + the dense `SiTU` FFN helper family) —
//!   **9 rules, corpus 294 → 303** (A 60, C 32, D 53, K 5):
//!   `autotune-cache-extract-outlives-owner` (K — salvage the tuning cache
//!   across owner destruction via Arc inject/extract; re-benchmarking costs
//!   ~5-10 min, the upload ~64 ms), `append-cache-rewind-overwrite-in-place`
//!   (A — re-execution workloads overwrite, never re-append; `O(max_seq)` not
//!   `O(iters × max_seq)`)), `slow-path-bootstraps-raw-buffer-hotswap-cache`
//!   (A — first call boots via the slow path + harvests raw buffers into
//!   order-keyed slots; subsequent calls write in place, zero alloc),
//!   `entrypoint-variants-share-layer-body` (D — versioned entry points
//!   multiply, loop bodies stay shared per axis; forks diverge — observed
//!   twice in one file), `elementwise-offload-needs-device-side-anchor`
//!   (C — a GPU op sandwiched between upload + readback is compute-offload
//!   ONLY; the win is the handle chain — found independently by both mining
//!   agents), `tiny-param-buffer-rebuild-over-cache` (A — 3 f32 = 12 bytes:
//!   rebuild beats caching below a cache line),
//!   `readback-destination-passing-free-fn` (A — `dst: &mut [f32]`, not
//!   `-> Vec<f32>`; the free-fn form also splits the struct borrow),
//!   `variant-owned-output-buffer-clone-escape` (A — enum-variant-owned
//!   output buffers force per-layer-per-token clones out of the match arm;
//!   hoist to the parent + dispatch via free fns over disjoint fields;
//!   merged from both agents), `pipeline-layer-boundary-device-handle`
//!   (D — the Handle is the pipeline currency; host materialization becomes
//!   an internal detail, later fusion composes without boundary changes).
//!   ONE coordinator-verified divergence pair + the merged-both-agents rule
//!   ×2 (the anchor rule + the clone-escape rule — each found independently
//!   by both agents). Bug yield filed as riir-ai Issue 692.
//! - **Batch 40 (2026-08-15, Research 044):** the `KimiK3` GPU backward
//!   (`kimi_k3_gpu_backward.rs`, 4,332 LOC — the largest file in the crate;
//!   hybrid CPU/GPU gradient stack: transposed-GEMV backward via harvested
//!   weight-buffer slots + dense `SiTU` FFN / `MoE` / `MLA` / `KDA` backwards)
//!   — **7 rules, corpus 303 → 310** (A 64, D 54, H 14, N 18):
//!   `host-scratch-mirrors-slot-order-for-coalesced-writes` (A — the host
//!   scratch layout IS the write-call count; slot-ordered contiguity lets the
//!   batched writer coalesce adjacent device buffers), `write-plan-derived-
//!   from-cache-slots-not-recomputed` (A — the mirrored hand-maintained slot
//!   list IS the bug factory; derive the plan from the cache's own
//!   `size_bytes`), `cpu-source-builder-skips-device-roundtrip` (A — when the
//!   host owns the source bytes, the `*_from_cpu` twin deletes the per-matrix
//!   `read_one` syncs entirely; batching them is the lesser fix),
//!   `expert-loop-two-phase-split-batch-across-iterations` (H — split the
//!   per-expert helper at the CPU-dependency point and batch each half across
//!   ALL experts: `2+2·k_r` syncs → ~3), `rmsnorm-backward-gamma-scope-
//!   correction-term` (N — gamma multiplies ONLY the direct `dy` term, never
//!   the normalization correction; the slip is invisible at near-unity gamma
//!   init under percent tolerances — found LIVE wrong in the production `MoE`
//!   backward while the same file carried the correct form),
//!   `per-position-scalar-factored-gemv-collapse` (D — factor data-dependent
//!   per-position scalars out of GEMVs by linearity, but keep scaled and
//!   unscaled consumers on separate accumulators — the fused form is the live
//!   `d_attn_w` wrong-math bug), `foreign-accumulator-bridge-copy-hoist-to-
//!   outer-loop` (A — bridging to a foreign crate's whole-struct gradient
//!   accumulator via full-state copy-in/out per token is a gradient
//!   ping-pong; hoist the bridge to the outer loop). TWO critical wrong-math
//!   bugs (MLA `d_attn_w` spurious attention-weight factor + `MoE` latent
//!   norm gamma over-application) + a NaN-vacuous parity suite + one
//!   actively-failing KDA test filed as riir-ai Issue 693.
//! - **Batch 41 (2026-08-15, Research 045):** the `KimiK3` GPU backward
//!   sequence — the PRODUCTION full-model backward caller (`kimi_k3_gpu_backward_sequence.rs`,
//!   1,328 LOC) + the write substrate it updates through (`weight_buffer_cache.rs`,
//!   459 LOC) — **6 rules, corpus 310 → 316** (A 69, E 18):
//!   `concurrent-disjoint-write-buffer-parallelizes-uploads` (E — native
//!   backends do not serialize disjoint `write_buffer` calls; 256-aligned
//!   chunks from rayon workers, ~8× per-layer update parallelism),
//!   `aliased-slot-allocate-replace-fallback-severs-binding` (A — the B39
//!   boundary condition: an aliased slot's allocate-replace fallback orphans
//!   every subsequent write; `cuda_backend` hits it on EVERY update),
//!   `pool-slot-write-coalescing-owns-only-declared-ranges` (A — the writer-side
//!   complement of the B40 build-side rule: discover contiguous runs at
//!   runtime, never write gap bytes owned by other pool tenants),
//!   `pool-reservation-token-outlives-raw-view` (A — the raw view is not
//!   ownership; drop the wrapper `Handle` and the pool re-issues the range
//!   under the still-alive view), `gpu-type-bridge-borrows-not-clones` (A —
//!   the CPU→GPU type seam borrows activations instead of double-cloning
//!   field-identical types), `superseded-primitive-machinery-zombie` (A —
//!   retire support machinery with its consumer; the tell is a test-only
//!   caller — the zombie LM-head pipeline uploads ~640 MB/step with zero
//!   production readers). Issue 693 H1/H2 production routing PINNED (both
//!   wrong-math bugs inherited via `mla_backward_gpu_batched`/
//!   `moe_backward_gpu_batched`); new hazards filed as riir-ai Issue 694.
//! - **Batch 42 (2026-08-15, Research 046):** the Gemma-2 D2F block-causal
//!   decode cluster — `gemma2_d2f/mod.rs` (1,579 LOC, the CPU-orchestrated
//!   hybrid decode loop) + `gemma2_d2f_sc.rs` (800, Self-Conditioning,
//!   Plan 250) — **4 rules, corpus 316 → 320** (A 70, B 46, D 56):
//!   `refine-loop-invariant-prefix-elision` (D — the denoise loop re-forwards
//!   the provably-invariant prompt prefix every step; masking closes it,
//!   mutation-set closure proves it), `softmax-entropy-via-shift-identity`
//!   (B — `ln(e_t)` = `logit_t` − max, ONE transcendental for the whole entropy
//!   sum), `runtime-identity-gate-cached-verdict-elides-side-projection`
//!   (D — content-classified inertness cached write-through at the mutation
//!   boundary gates whole-stage elision; the gate must cover producer AND
//!   consumer), `expected-embedding-transposed-gemv-resident-head` (A — the
//!   soft-token expectation is the tied `lm_head`'s transposed GEMV on the
//!   already-resident table, not a host mirror walk). Hazards filed as
//!   riir-ai Issue 695 (KV GPU→CPU→GPU round-trip 1.7 GB/block, invariant-
//!   prefix recompute ~227 GMACs, 46.6K blocking reads, hardcoded softcap
//!   divergence, truncate panic, the unreachable trained-SC path).
//! - **Batch 43 (2026-08-15, Research 047):** the Weaver speculative-decode
//!   GPU corrector cluster — `weaver_gpu_corrector.rs` (1,449 LOC, Plan 436
//!   Phase 4 `T4.1`: `GpuWeaverCorrector` + batched scratch + the per-depth and
//!   batched `correct_marginals` entry points) + `weaver_gpu_dflash.rs` (576
//!   LOC, `T4.2`: the `DFlash` draft orchestration wrapper) — **5 rules, corpus
//!   320 → 325** (A 73, B 47, D 57):
//!   `mutable-input-scratch-residency-write-per-call` (A — per-iteration
//!   `create_from_slice` input churn → scratch-resident handles written per
//!   call; the file's own batched path is the positive contrast),
//!   `topk-select-nth-over-full-vocab-sort` (B — O(V log V) full pair sort →
//!   `select_nth_unstable` partition + K-prefix sort over a u32 index buffer),
//!   `post-scatter-renorm-support-set-only` (A — dense re-sum + rescale after
//!   a K-scatter → sum-during-scatter + support-only rescale, bit-identical),
//!   `stack-array-row-view-bridge` (A — `Vec<&[f32]>` heap collect → a
//!   fixed `[&[f32]; 64]` stack bridge, the speculative-decode idiom at 5+
//!   in-tree sites), `empty-slice-sentinel-launders-shape-violation` (D — a
//!   defensive `&[]` sentinel type-checks past the shape contract and lands
//!   in a swallowed `Err`; slice hard + `debug_assert!`). 23 falsifications
//!   (Issue 468 P0/P2 already shipped several rules' fixes — the per-depth
//!   vs batched paths sit side by side as naive/opt contrast). Hazards filed
//!   as riir-ai Issue 697 (the 3-layer silent no-correction chain, the
//!   release-mode embedding OOB window, ~29 alloc requests/call, test-only
//!   reachability with no CI row).
//! - **Batch 44 (2026-08-15, Research 048):** the Weaver GPU kernel
//!   substrate + the `KVarN` quantization cluster — `weaver_gpu/mod.rs`
//!   (1,657 LOC — the 19-dispatch kernel implementations backing the Batch
//!   43 corrector: `GpuWeaverWeights` upload/download, pos-emb add, batched
//!   `SwiGLU`, causal `MHA` with smem softmax, indirect embedding gather,
//!   dot-per-row, softmax-over-K with the Issue 468 `P0` `probs_offset`
//!   write-shift) + the `kvarn/` dir (`kvarn_zone_weights.rs` +
//!   `kvarn_dequant.rs` + `kvarn_quant.rs` — the game-side CPU reference +
//!   zone-scale registry for `KVarN` KV-cache quantization, post-Issue-042
//!   orchestration over canonical `katgpt-kv` primitives) — **9 rules,
//!   corpus 325 → 334** (A 75, B 49, C 33, D 59, E 19, L 11):
//!   `row-dot-split-inner-axis-block-reduce` (E — one thread per output row
//!   pins 128 threads to a single workgroup at production + 16x read
//!   amplification; split the reduction axis instead — workgroup per row,
//!   lane-strided, block-reduced), `fuse-indirect-gather-into-dot-consumer`
//!   (C — a materialized `D*K*h` gather whose only consumer re-reads it in
//!   a dot; gather in-loop via the device-resident index array),
//!   `share-cube-size-const-between-kernel-and-launcher` (D — the
//!   workgroup-size literal restated in 4 kernels vs 6 launchers is a
//!   silent stride contract; one shared const), `stash-kernel-internal-
//!   intermediate-in-smem` (A — a global write + re-read nobody outside
//!   the kernel observes; stash in smem + drop the buffer),
//!   `hoist-bit-address-out-of-packed-row-sweep` (B — the per-row unpack
//!   call re-derives an identical bit address; decompose once per
//!   position), `fold-tile-transpose-into-dequant-scatter` (L —
//!   materialize-then-transpose = 2 reads + 2 writes per element; scatter
//!   the consumer layout at production), `bit-cursor-unpack-to-width-
//!   specialized-byte-batch` (A — a software bit cursor re-derives what a
//!   per-width arm makes compile-time-constant), `single-sweep-minmax-
//!   for-quant-scale` (B — two folds scan the group twice for the (lo, hi)
//!   pair every RTN scale prep needs; one joint sweep),
//!   `serialize-container-canonical-order` (D — `HashMap` iteration order
//!   leaks into serialized bytes, breaking commitment stability; sorted
//!   keys). 22 falsifications (the file's own documented trade-offs —
//!   thread-0 softmax at tiny K, naive-per-head MHA at `seq_len` <= 16 —
//!   plus 8 dedup kills + the canonical `katgpt-kv` positives). Hazards
//!   filed as riir-ai Issue 698 (the legacy `KVarN` round-trip drops the
//!   `VarN` inversion — quantized scales discarded at `kvarn_quant.rs` L160
//!   — masked by vacuous tolerances; the CPU/GPU auto-route doc-lie; the
//!   drifted unpack fork corrupting non-pow2 widths; `GpuWeaverScratch`
//!   dead with known-wrong sizing; the dot-per-row perf cliff).
//! - **Batch 45 (2026-08-15, Research 050):** the SHINE hypernet
//!   meta-LoRA cluster, first half (`hypernet/meta_lora.rs` 732 — the
//!   CPU reference bidirectional forward for memory extraction, Plan
//!   098/104 + `hypernet/train_meta_lora.rs` 601 — the CPU
//!   finite-difference Meta-LoRA trainer) — **3 rules, corpus 334 →
//!   337** (A 77, B 50): `scratch-depth-matches-shape-invariance` (A —
//!   a layer x position x head nest allocates each scratch at the
//!   deepest convenient point though every shape is bound by
//!   (`seq_len`, dim) fixed for the whole call; the tell is two
//!   same-shaped residuals at different depths), `softmax-denominator-
//!   hoist-out-of-weighted-v` (B — `scores[t] / sum_exp` recomputed
//!   `head_dim` times per key position inside the PV loop; the in-tree
//!   optimized twin is `attention.rs` `attention_head` pass 3),
//!   `frozen-cooperand-hoist-out-of-perturbation-loop` (A — the FD
//!   sweep rebuilds the frozen co-operand per candidate and the callee
//!   re-derives its own sweep-invariants per eval; materialization
//!   cadence must match mutation cadence). Hazards filed as riir-ai
//!   Issue 699 (`lora_buf` sized by model `lora_rank` vs adapter rank →
//!   silent `get_unchecked_mut` OOB with real configs' `lora_rank`: 0;
//!   GQA `kvd < out_dim` OOB; `apply_meta_lora` dead + 16x scaling +
//!   transposed A/B layout vs the production path; FD clone storm
//!   quantified; baseline ctx-8 hardcode + single-sample GOAT
//!   estimator).

//! - **Batch 46 (2026-08-15, Research 051):** the `MaxSim` cluster
//!   (`maxsim/dispatch.rs` 449 + `maxsim/spectralquant.rs` 581 + both
//!   WGSL kernels — size-gated CPU/GPU `MaxSim` late-interaction scoring
//!   Plan 085 + the fused `SpectralQuant` dequantize+`MaxSim` single-pass
//!   scorer T5) — **3 rules, corpus 337 → 340** (A 79, D 60):
//!   `size-gate-covers-every-cost-factor` (D — a CPU/GPU size gate
//!   that reads a partial work product `ld * batch` while CPU cost
//!   scales with `lq * ld * dim * batch` silently transposes the
//!   crossover at unbenched shapes; the pinned constant bakes in BOTH
//!   sides' current overheads — SIMD-izing the CPU path or removing
//!   the per-call GPU alloc floor each invalidate it; two in-tree
//!   instances: maxsim `ld*batch` + `gpu_m2p` `rows*num_heads`),
//!   `declared-max-array-taxed-per-thread-under-runtime-bound` (A — a
//!   WGSL function-scope array sized to a hard max `array<f32, 256>`
//!   but bounded at runtime by `d_eff` pays the DECLARED max in
//!   indexable thread-local per thread; pipeline override constants
//!   make the bound compile-time per class),
//!   `shared-operand-side-pair-batch-index-decomposition` (A — a
//!   `[batch × lq × d_h]` pair API bakes per-pair replication of the
//!   shared query side into the batch geometry; decompose the launch
//!   index `(query_idx, doc_idx)` so the shared side crosses the bus
//!   once — share-by-indexing, not replication). 14 falsifications
//!   (per-call buffer churn = documented trade-off + B33/B43
//!   families; `d_eff` scoring = B33 selective-projection;
//!   one-thread-per-pair = B44 row-dot-split regime; unpack bounds
//!   already match scoring bounds — the hypothesized gap does not
//!   exist). Hazards filed as riir-ai Issue 700 (`validate()` never
//!   checks `compressed_k`; the word-vs-byte `bitstream_offset`
//!   doc-lie; the documented-but-unenforced "+1 padding" one-word
//!   OOB read executing in tests; unchecked `d_eff` ≤ 256 and
//!   `d_eff` ≤ `d_h`; the scalar-CPU-fallback substrate-first
//!   violation while `katgpt_core::simd::maxsim_score` sits one
//!   feature-forward away; the bench's own crossover finder
//!   warning against the shipped constant; zero production
//!   callers).
//! - **Batch 47 (Research 052):** the SHINE hypernet second half
//!   (`hypernet/shine.rs` 402 + `routing.rs` 268 + `types.rs` 269 +
//!   `m2p_transformer.rs` 611 + `gpu_m2p.rs` 568 +
//!   `kernels/m2p_attention.wgsl` 173 — the end-to-end
//!   context-to-LoRA pipeline + expert routing + the M2P
//!   alternating-attention CPU reference + its size-gated GPU
//!   dispatch twin; completes the hypernet module alongside Batch
//!   45's meta-LoRA pair) — **3 rules, corpus 340 → 343** (B 51,
//!   D 61, E 20): `per-key-projection-hoist-out-of-query-sweep`
//!   (B — K/V projections re-derived inside the query loop
//!   multiply projection work by seq; the reference twin projects
//!   all QKV once at sweep entry), `multi-head-out-proj-consumes-
//!   head-concat` (E — the attention out-projection needs the head
//!   concat; a per-head thread degenerates to scalar-times-rowsum,
//!   masked by identity-weight fixtures), `shared-producer-prefix-
//!   extract-once-per-input` (D — two sibling methods sharing an
//!   expensive pure producer pay it twice under a composed call;
//!   extract once, thread the artifact). ~17 dedups (the
//!   workgroup(1,1,1) shape = B44/B23/B28 composite; per-column
//!   weight re-upload + round-trip = B33/B28/B26/B40; the size gate
//!   = B46's pre-recorded 2nd instance; the scores/column/hidden
//!   Vec churn = B45 depth instances; the powf freq table =
//!   3rd-strike cos/sin; routing norms = norm-decoupled; the shape
//!   metadata = derive-shape-from-payload). Hazards filed as riir-ai
//!   Issue 701 (WRONG out-projection math in both WGSL kernels AND
//!   the CPU fallback, masked by identity fixtures + a print-only
//!   pseudo-parity check; release-mode stack OOB at default
//!   `head_dim` 512 vs the `[f32; 128]` array; WGSL `array<f32, 256>`
//!   scores overflow at seq > 256; the ~251 GB default memory grid
//!   and the triple-inconsistent 13/15/19H provision constant;
//!   structurally-dead zero modules at toy scale; row-attention
//!   dispatch exceeding the 65535 workgroup limit).
//! - **Batch 49 (Research 055, the Bench-686 measured-lesson distillation):** 1 rule,
//!   corpus 343 → 344 (A 80) — `runtime-arg-loop-bound-demotes-arrays-to-local-memory`
//!   (A — a correctly-sized per-thread array whose per-element
//!   loops are bounded by a RUNTIME kernel arg that is constant at
//!   every call site is demoted to local memory: no unroll, no
//!   register form for dynamically-indexed arrays; hoist the bound
//!   to a compile-time const + unroll — measured −18.4% kernel at
//!   ppl bit-exact; the paired A/B that CAUGHT it is part of the
//!   rule: trading L1-hot global reads for more local-memory
//!   traffic is a LOSS).
//! - **Batch 51 (Research 057):** 3 rules, corpus 344 → 347 (A 81, D 62, N 19) —
//!   the FINAL riir-gpu file-mining batch (`kimi_k3_gpu_backward_batched.rs` +
//!   `attention_q8kv_cubecl.rs`): batched-read-slot-membership-decided-at-launch (D),
//!   unpack-loop-indexed-by-container-word (A), dequant-placement-by-component-
//!   traffic-share (N). Declares the riir-gpu corpus COMPLETE (~115 files mined).
//! - **Batch 52 (measured-GOAT distillation, riir-ai Issue 708 H4):** 1 rule, corpus
//!   347 → 348 (D 62 → 63) — phase-split-per-position-data-liveness-row-storage (a
//!   Phase-A loop writing a single-row buffer per position followed by a Phase-B
//!   per-position consumer only preserves the LAST write; fix = `[seq_len × dim]` row
//!   storage. Distinct from B26/B27 uniform staleness — `DATA` liveness, not values).
//! - **Batch 54 (measured-GOAT distillation, riir-train Plan 339 T1.5 / Bench 470):**
//!   1 rule, corpus 348 → 349 (B 51 → 52) — regularizer-above-noise-floor-coupled-
//!   to-damping-cap (B — a reduced-precision matrix-polynomial iteration on a
//!   rank-deficient Gram gets spurious null-space eigenvalues from SIGNED per-GEMM
//!   format noise (~1e-3 TF32), not from the eps regulariser: eps must sit ABOVE the
//!   noise floor AND below the damping budget (eps <= gamma-1, asserted in code), and
//!   the repair is a second FULL-schedule pass with the Gram re-formed from the DATA
//!   iterate — each knob alone measured FAIL; guard corollary: `t < 1e-20` is false
//!   for NaN, write `!t.is_finite() || t < threshold`).
//! - **Batch 55 (measured-GOAT distillation, riir-ai Issue 716 / Bench 691):** 2 rules,
//!   corpus 349 -> 351 (N 19 -> 20, D 63 -> 64) - outlier-span-escapes-
//!   quantization-via-lossless-sidecar (N - 1-2 massive-activation channels in a
//!   32-block collapse non-outlier neighbors 58x; the KNOWN outlier span (attention
//!   sinks, known a priori) escapes quantization into a lossless f32 sidecar, dead
//!   q8 rows keep strides fixed, 6850x quality at 0.96x perf; Hadamard rotation
//!   loses on BOTH axes - nonzero residual ~MA/16 + strictly larger kernel cost)
//!   and buffer-length-derived-from-allocation-not-binding (D - cubecl derives the
//!   kernel-visible length from `handle.size_in_used()`, NOT the bound `BufferArg`
//!   length; two root-caused occurrences: over-length bindings consume FOLLOWING
//!   rows (Bench 642 rmsnorm, fix = both-ends trims) and zero-length-over-a-real-
//!   handle reads the WRONG buffer (Bench 691 dummy sidecar, fix = real 4-byte
//!   allocation floor-dividing to zero rows); probe corollary: a benign-case-only
//!   probe is worse than no probe).
//! - **Batch 56 (measured-GOAT distillation, riir-ai Issues 719 + 714/720):**
//!   2 rules, corpus 351 -> 353 (A 81 -> 82, D 64 -> 65) -
//!   concurrent-context-init-needs-process-wide-lock (D - the
//!   init-outside-publish-on-success pattern does NOT serialize construction:
//!   every first-caller that misses the fast path runs the full driver-level
//!   sequence (Instance/Adapter/Device + server registration) concurrently,
//!   which wedges NON-DETERMINISTICALLY at the driver level on
//!   4090/Windows/Vulkan (7-thread race: 4 wedged forever inside
//!   `request_device`, another run 1/7 inside `init_device`; a parallel test
//!   suite froze with every worker blocked behind first-call init) AND every
//!   loser leaks its device + server for process lifetime (no deregistration);
//!   the cross-path half: multiple constructors each with their OWN cache
//!   running the SAME sequence need ONE shared process-wide init Mutex with a
//!   double-checked fast path, poison de-fanged, failure not cached) and
//!   superseded-format-constructor-live-fields-only (A - a constructor that
//!   accepts an optional second weight format while unconditionally uploading
//!   the primary f32 set uploads DEAD WEIGHT (~9.7 GiB device stacking on a
//!   ~1.4 GiB `Q4_K` set; 14,089 -> ~3,500 MiB peak); the dead-set proof is a
//!   DISPATCH-SITE audit, never the constructor alone; fix = tiered
//!   live-fields-only variants (`skipped()` / `norms_only()`) with zero-size
//!   placeholder TRIPWIRES (accidental bind fails validation loudly), wired
//!   automatically in the shared constructor; the class shipped twice
//!   back-to-back (Issue 714 cubecl half-skip, Issue 720 the WGSL `Q4_K`
//!   constructors) - bit-identical logits, -10.3 GiB device + -2.2 GiB host).
//! - **Batch 57 (measured-GOAT distillation, riir-ai Issue 715):**
//!   2 rules, corpus 353 -> 355 (A 82 -> 83, D 65 -> 66) -
//!   smem-slot-role-reversal-needs-barrier (A - a shared-memory scratch
//!   whose slot roles reverse between phases needs a barrier at each
//!   reversal: (a) every thread reads the reduction result `smem[0]`, then
//!   thread 0 overwrites that slot with its weight - a slow warp reads a
//!   weight as the tile max and threads disagree on the softmax shift,
//!   length-independent; (b) the last phase reads every `smem[p]` while the
//!   next tile's first phase writes `smem[tid]` with no barrier on the loop
//!   back-edge (reachable only `n_tiles >= 2`); measured 27B / 256-token
//!   probe: NONDETERMINISTIC before (first divergent token 71),
//!   BIT-IDENTICAL (3/3) after; barriers in BLOCK-UNIFORM control flow; the
//!   fix must be audited against every implementation twin - the `CubeCL`
//!   fix did not reach the `cudarc` arm, which dispatches hand-written CUDA)
//!   and tile-loop-back-edge-needs-multi-tile-bitexact-gate (D - a loop that
//!   trips twice only past a size threshold hides every back-edge defect
//!   from fixtures that fit inside ONE iteration: every prior decode test
//!   used `n_positions <= 200` < the 256-wide tile, so the back-edge never
//!   ran; the gate needs a fixture crossing the boundary (`n_positions=300`
//!   -> `n_tiles=2`) AND a bit-exact reproducibility assert over repeats - a
//!   tolerance-only assert cannot see a race in the low mantissa bits;
//!   validated BOTH directions: fails run 0 with `max_diff=0.0586`
//!   barriers-removed, passes with them; second instance: the `q8kv`
//!   multi-tile path, Issue 710 H10).
//! - **Batch 58 (the `ternary_deltanet` sibling-WIP unlock, file mining):**
//!   8 rules, corpus 355 -> 363 (A 83 -> 86, D 66 -> 70, E 20 -> 21) —
//!   `ternary_deltanet_gpu_forward_cudarc.rs` (5,691 lines, the raw-CUDA
//!   decode-forward twin — the LAST never-mined riir-gpu orchestration
//!   file; unblocked when the Issue 717/715 work landed; the `CubeCL` twin
//!   stays blocked on Issue 721 T3, which rewrites its chunked-recurrence
//!   kernels): async-htod-host-source-outlives-copy (A - an async `HtoD`
//!   memcpy reads the host pointer at GPU-COMPLETION time; a stack local
//!   dangles and the GPU silently reads the dead stack slot — persistent
//!   host staging fields + `slice::from_ref`; the host-side complement of
//!   the readback-timing family), captured-graph-bakes-buffer-addresses
//!   (D - state mutators split into address-stable (in-place `memset_zeros`
//!   (the graph SURVIVES) vs identity-changing (alloc/free; the graph
//!   MUST be dropped for lazy re-capture, else replay runs against freed
//!   pointers), output-buffer-rotation-pool-multi-forward (A - K pipelined
//!   forwards writing the same output field: swap the field's handle with
//!   pool[i] per dispatch — an O(1) ownership exchange; ONE sync, K+1
//!   position-aligned reads; the field KEEPS the last buffer between
//!   cycles so the next cycle's out[0] is the live pre-speculation
//!   prediction), mid-pipeline-device-alloc-is-implicit-sync (D -
//!   `cuMemAlloc` can implicitly synchronize the device: an allocation
//!   inside a no-intermediate-sync dispatch sequence is a HIDDEN BARRIER;
//!   pre-allocate the whole cycle at construction sized to the max K),
//!   capture-region-dispatch-only (D - the captured region records GPU
//!   work ONLY: host effects run ONCE at capture and NEVER on replay
//!   (a baked `pos += 1` freezes position silently); syncs/dtoh are not
//!   capturable; preconditions: event tracking off BEFORE any allocation,
//!   non-default stream, pre-upload), occupancy-grid-cap-refuted-uncapped-
//!   default (E - the Issue 705/Bench 684 measured negative, never
//!   distilled at resolution time: the occupancy-derived cap measured a
//!   1-2% LOSS at every size; wavefront locality beats the wave tail; the
//!   cap stays env-gated as measurement apparatus), write-before-read-
//!   state-skips-checkpoint (A - a speculative checkpoint backs up ONLY
//!   the read-modify state; write-before-read append-only caches (KV at
//!   position p) are repaired by re-execution itself — async dtod, ZERO
//!   CPU-GPU sync, host bookkeeping snapshotted by the caller), and
//!   same-input-gemv-segments-single-launch (D - same-input GEMV groups
//!   batched into ONE multi-segment launch, at most 4 segments; nsys
//!   measured 497 GEMV launches/token with m=48 projections at the ~5.6
//!   microsecond latency floor; pad unused slots with segment 0's pointers
//!   (m=0 matches no rows); the generic middle between shared-upload-N-
//!   launches and the bespoke fused pair). Mining yield filed as riir-ai
//!   Issue 722 (13 hazards: the `spec_restore_buffers`/`spec_unrotate`
//!   doc-lie (referenced but nonexistent); `set_lora` release-mode silent
//!   no-op; capture-error-path stream leak; conv1d backward full-buffer
//!   download to recover host-owned data; attention-backward per-token
//!   alloc storm; uncached `lm_head` `dequant_transpose` per backward call;
//!   plus 7 more).
//! - **Batch 60 (measured-GOAT distillation, riir-train Issue 460):**
//!   1 rule, corpus 363 -> 364 (N 20 -> 21) -
//!   pre-gate-recovery-by-division-cancels-algebraically (N - a backward
//!   that needs the pre-gate activation of a multiplicative gate
//!   (`gated = g * pre`, `g = sigmoid(W_g · h)`) must never reconstruct it
//!   by dividing the saved gated output by the gate: sigmoid underflows
//!   to a HARD ZERO in f32 below ~-88 pre-activation and the
//!   reconstruction is `0/0` NaN - silent (the forward stays finite; the
//!   NaN surfaces steps later as an opaque optimizer failure) and common
//!   (4 of 10 real sequences at random init, 4 of 5 seeds; measured
//!   Bench 475, fixed katgpt-rs `e2853fbf`: 6/10 -> 10/10 usable
//!   backward passes); the division is unnecessary because every
//!   gradient consumer multiplies the pre-gate value by gate-derived
//!   factors - `pre * g * (1-g) == gated * (1-g)`, the factor cancels,
//!   bit-identical wherever the old form was finite; where `g == 0` the
//!   pre-gate value is information-theoretically unrecoverable (`gated`
//!   is 0 too - `0/0` carries no information): guard public
//!   reconstructions to 0.0 and SAVE the true value at checkpoint
//!   boundaries; detection tell: the NaN localizes to the single weight
//!   matrix consuming the reconstruction while every post-gate-reading
//!   gradient stays clean).
//! - **Batch 63 (2026-08-19, the `CubeCL` twin unlock — Plan 009 / Research
//!   071):** 3 rules from `ternary_deltanet_gpu_forward.rs` (5,432 lines,
//!   the `CubeCL` decode-forward orchestration twin; the 721-closeout
//!   unblock fired). Two-lane mining, Lane B returned ZERO candidates
//!   (structurally empty: the chunked-recurrence/tree-verify kernels live
//!   in sibling modules already mined at B28, and the spec-decode
//!   mechanisms at B58 from the cudarc twin). Lane A's 3 (coordinator-
//!   verified distinct against the B58/B9/B19/B27/B39 rule texts):
//!   same-input-gemv-weight-concat-at-upload (D 70 -> 71 - N same-input
//!   GEMVs merged by baking the weight CONCAT into the upload; the stock
//!   kernel dispatches it, offset-consumers pay zero extra dispatches,
//!   separate-buffer consumers pay ONE split; the substrate-constrained
//!   third branch of the merge family — B58's segments need a
//!   multi-segment launcher, B15's fusion needs a bespoke kernel, this
//!   needs only frozen weights; Issues 642 F3/F2 + 648 F9);
//!   deferred-residual-fused-into-next-layer-norm (C 33 -> 34 - the
//!   post-FFN residual add deferred ACROSS the layer-loop boundary into
//!   the next iteration's fused add+norm kernel, -63 dispatches/token,
//!   first-layer + tail special cases, the composition ladder documents
//!   B19's producer-side fusion as the better rung; Issue 645 T3);
//!   reset-state-in-place-fill-never-realloc (A 86 -> 87 - sequence reset
//!   via in-place zero-fill kernels over process-lifetime buffer identity,
//!   never re-allocation (128 `create_from_slice` per reset fragmented the
//!   pool to SIGKILL under the Go arena); cursor-bounded caches skip even
//!   the fill; Plan 528 T0.2). 11 Lane-A dedup drops + 24 Lane-B
//!   examinations all mapped to covering rules. Hazard yield filed as
//!   riir-ai Issue (the dead wk/wv device upload, dual/triple weight
//!   residency, the ResidualAdd-as-copy doc-lie, the un-ported B58
//!   rotation pool, the aliasing-UB probe default-off).
//! - **Batch 70 (2026-08-22, Plan 020 — the arxiv barrier-free-sync paper
//!   distill, the Research-076 intake channel):** 3 rules, corpus 367 ->
//!   370 (B 52 -> 53, D 71 -> 73) from arXiv:2608.13757 (Sung, Shyamsunder,
//!   Zhang, Kroening, Choi — barrier-free semaphore allocation for
//!   multi-engine accelerators, CGO '27; Lean 4 bisimulation ~15K lines
//!   0 admitted; measured on real Trainium 2): barrier-free-per-
//!   dependency-wait-from-loop-counters (D — no all-worker barriers at
//!   iteration boundaries; monotone entry counters + the closed-form
//!   wait thresholds of the three allocatable cases; 10-45% latency cut,
//!   3.3x sync-bound microbench), shared-counter-decode-producer-progress
//!   (D — one shared counter per (loop, worker) decoded as `N*r - (N - K)`
//!   under in-order retirement; the per-instruction/per-loop/per-engine
//!   granularity ladder + LICM/CSE reductions), masked-branchless-wait-
//!   collapse (B — the no-wait OR threshold disjunction collapsed into a
//!   single masked threshold via a 0/1 `isGT` multiply; the branchless-
//!   select mechanism on a sync predicate). Honest applicability encoded:
//!   wgpu/CubeCL/Metal expose no fine-grained semaphore (cudarc CUDA
//!   events, host orchestration loops, worker threads are the live
//!   surfaces); the 3.3x is Trainium-specific evidence, the rules encode
//!   the mechanism; the fallback-to-barrier subset is stated in-rule.
//!   Record: Research 080.
//! - **Batch 71 (2026-08-24, Plan 022 — the oMLX external distill, Research
//!   082 consumed / Research 083):** 2 rules, corpus 370 -> 372 (A 87 -> 88,
//!   D 73 -> 74) from jundot/omlx (Apache-2.0 Python/MLX Apple-Silicon
//!   serving engine; the SECOND external batch + first live-repo source):
//!   rotated-ring-undo-via-rebind-reference-snapshot (A — a rotated ring
//!   cache cannot trim, so a rejected speculative verify leaves PHANTOM
//!   tokens; exact undo via the concat path's rebind contract: stash
//!   pre-update attribute refs + staged inputs, restore + replay the
//!   confirmed prefix; thread-local arming; detach-copy only where the
//!   path may setitem in place) + gpu-api-thread-affinity-snapshot-metrics
//!   (D — a background enforcer never calls GPU runtime APIs during active
//!   requests: snapshot (executor-published cached sample + kernel ledger),
//!   flag-and-defer (atomic flag; the clear runs on the inference thread at
//!   the next step boundary through the synchronized path — the
//!   callback-drain SIGABRT class merged in as the justification), cache-once
//!   for immutable device caps). The Research 082 pool's #4 MMA kernel was
//!   killed as B16 dedup (validation evidence only) + #5 Laguna fusions dropped
//!   (`optimizations.py` read at mine time: a hardware-detection stub, the
//!   fusions are not in it). Record: Research 083.
//! - **Batch 72 (2026-08-26, Plan 085 — the frguthmann/NVIDIA external
//!   distill, Research 084):** 1 rule, corpus 372 -> 373 (A 88 -> 89) + 1
//! - **Batch 77 (2026-08-27, lucebox PR #625 external distill, Plan 035 /
//!   Research 091):** 6 rules, corpus 373 -> 379 (A 89 -> 90, C 34 -> 35,
//!   D 74 -> 76, G 19 -> 20, M 9 -> 10) + 1 B63 rider.
//!   spec rider. skip-unchanged-writes-via-dirty-encoding (A — per-element
//!   write elision on ping-pong state buffers; dirty = plain + 2 piggybacked
//!   on the encoding; lazy alternate-rotation cleanup; REGIME-GATED:
//!   sparse ~20% win / dense measured LOSS). Rider: l2-grouped-tile-schedule
//!   gained the NVIDIA applicability conditions (VRAM-limiter, L2 hit below
//!   80%, footprint overlap; N=16; Morton loses; 47%/63->86% evidence) — the
//!   thread-group-tiling candidate itself KILLED at dedup as that rule's
//!   positive instance (the B66 rider precedent).
//!   Record: Research 084.
//! - **Plan 003 (2026-08-14):** router ↔ corpus wiring. `KERNEL_CATEGORIES`
//!   maps each of the 15 corpus categories to its `rule_ids`; the
//!   `KernelExpertRouter` now uses 15 category-keyed experts (one per category)
//!   instead of 4 placeholder identity-vector experts.
//! - **Batch 79 (2026-08-27, BAIR K-Search + cubek-matmul external
//!   distill, Plan 037 / Research 093):** 5 rules, corpus 379 -> 384
//!   (A 90 -> 91, D 76 -> 78, E 21 -> 22, G 20 -> 21).
//!   `first-order-affine-recurrence-associative-scan` (G -- the affine
//!   recurrence as the pair-space monoid, `O(log N)` prefix scan vs `O(N)`
//!   sequential; spec-seeded, search-realized; REGIME: the combine cost
//!   picks the strategy, scalar pairs scan / dxd state chunks;
//!   REL-ERROR gate required, tree-order association is never
//!   bit-identical); `plane-specialization-load-compute-role-split`
//!   (E -- comptime `PlaneFlowPartitionRule` + runtime plane-id branch;
//!   load-only planes raise occupancy without accumulator registers;
//!   never specialize WITHIN a plane; underperforms on Metal);
//!   `vectorized-smem-write-no-bank-padding` (A -- REFUTATION:
//!   line-sized vector stores distribute across banks, the +1 pad
//!   lineage is unnecessary; `SwizzleMode` is the modern complement,
//!   not padding); `ordered-lhs-skip-smem-fragments-as-second-buffer`
//!   (D -- the register fragments ARE the second Lhs buffer; ordering
//!   discipline replaces inter-plane sync; the sequential-halves
//!   allocation correction rides); `interleave-loads-between-tile-matmuls`
//!   (D -- asynchrony is INDUCED by instruction-stream placement between
//!   tile matmuls via `StageEventListener` on `TileMatmulCompleted`;
//!   clean load/compute stage separation REMOVES the overlap). Record:
//!   Research 093 / Plan 037.
//! - **Batch 80 (2026-08-27, WebGPU dispatch-overhead characterization
//!   distill, Plan 038 / Research 094):** 3 rules, corpus 384 -> 387
//!   (C 35 -> 36, D 78 -> 79, E 22 -> 23). Source: arXiv:2604.02344v1
//!   (Maczan -- 4 GPU vendors, Dawn + wgpu-native, 3 browsers; open
//!   data; cross-validated in-tree by riir-ai Bench 761).
//!   `dispatch-cost-sequential-measurement-not-single-op` (D -- single-op
//!   dispatch benchmarks conflate the submit->completion-drain round trip
//!   with enqueue cost, 10-60x overestimate: Dawn 496.8 vs 23.8 us,
//!   Chrome 2071-3123 vs 32.8-66.5 us; N back-to-back dispatches + ONE
//!   tail sync isolates the true cost; submit alone is 40% of it);
//!   `fusion-payback-gated-on-per-dispatch-overhead` (C -- the SAME
//!   `RMSNorm` 6->1 fusion: 1.41x wgpu/Vulkan (24-36 us/dispatch), 0.95x
//!   wgpu/Metal + 0.91x Safari (kernel-penalty-dominated), 0.92x CUDA
//!   (7.4 us); B* batch crossover marks the overhead-bound regime;
//!   payback = `dispatches_saved` x per-dispatch overhead vs fused-kernel
//!   penalty); `grid-collapsing-mega-kernel-occupancy-trap` (E -- WebGPU
//!   has no cross-workgroup sync, so the mega-kernel is ONE workgroup;
//!   17k sequential MADs/thread at production scale vs 65k+ threads; the
//!   tiled middle ground 7->3 dispatches preserves the grid: 2.01x Metal,
//!   1.17x Vulkan; mega-vs-multi honestly inconclusive at toy scale
//!   p>0.38 -- the regime split IS the rule). Record: Research 094 /
//!   Plan 038.
//! - **Deferred:** remaining popcorn kernels are mostly already-covered patterns
//!   or domain-specific math; future batches need new source impl files.
//! - **Batch 81 (2026-08-27, lucebox concurrency-stack distill -- PRs
//!   642/651/659/668, Research 095 / Plan 039):** 6 rules, corpus
//!   387 -> 393 (A 91 -> 93, D 79 -> 82, G 21 -> 22). Source is C++/HIP
//!   on vendored ggml (R9700/gfx1201); patterns port, code does not --
//!   all measured p50/goodput tables are PR-body numbers (absent from
//!   the diffs), cited as source evidence only.
//!   `virtual-tail-packed-tree-verify-over-paged-kv` (A -- tree
//!   candidates as a VIRTUAL TAIL of the committed length; block-table
//!   prefix rows + scratch-slab candidate rows behind ONE logical
//!   index; ancestor-visibility walk gates siblings; `phys = -1` for
//!   invisible rows). `gdn-transition-replay-log-commit-many` (G -- the
//!   forward journals `[gate | key | delta]` per token/head; ONE kernel
//!   replays accepted prefixes via `fmaf(key, delta, gate * current)`:
//!   no second target forward). `cross-lane-column-packed-projections`
//!   (D -- the AXIS-TRANSPOSED fourth member of the same-input family:
//!   N lanes' inputs packed over ONE shared weight; lane-local
//!   consumers carve back out). `identity-keyed-graph-retention-stable-
//!   arena` (D -- composite owner/backend/topology key with the kv axis
//!   BUCKET-quantized; retained metadata arena keeps `nodes[0]` stable;
//!   the SALT prevents cross-bucket aliasing).
//!   `staged-append-rollback-lifo-retry-blocks` (A -- rollback routes
//!   freed blocks to a per-sequence LIFO so retry reproduces the SAME
//!   physical rows; captured graphs + block-table deltas survive
//!   reject+retry). `fail-closed-multi-resource-commit-transaction`
//!   (D -- VALIDATE every destination across ALL resources first, then
//!   `COMMIT_PREVALIDATED`; after the first mutation no recoverable error
//!   may escape). Plus the Batch-81 rider on
//!   `shared-activation-quantize-memo-per-eval` (lucebox 668: the
//!   REQUEST-boundary release half -- memos popped LIFO before pool
//!   trim). Record: Research 095 / Plan 039.
//! - **Batch 84 (2026-08-28, oMLX v0.5.4rc1 -> v0.6.3 release delta --
//!   jundot/omlx PRs #2966/#3133/#3110, Research 098 / Plan 045):** 2 rules
//!   + 1 rider, corpus 396 -> 398 (D 83 -> 84, N 21 -> 22).
//!
//!   Sources are the PR pages + diffs + release notes
//!   (subagent-verified at mine time); the +26.3%/+22.7% figures are
//!   PREFILL-THROUGHPUT, never quality (the research record's "PP"
//!   gloss corrected at mine time). `pad-tail-to-fixed-tile` (D --
//!   residual tails large enough to pay run the resident fixed-shape
//!   tile; intermediate-only padding, strip-before-stateful, never
//!   extend state; floor(S*G/H)+1 = 1357; +29.0% at a 2,047-token
//!   tail) + `token-local-only-approximate-accelerator` (N -- the
//!   delegation boundary for approximate compute is the consumer's
//!   STATE HORIZON: token-local rows tolerate bounded approximation,
//!   recurrent-feeding rows stay checkpoint-precision; the fraction is
//!   a logged ceiling) + the B56 rider
//!   `assigned-columns-only-staging-dequant` (slice to the device
//!   boundary BEFORE dequant; spike 35.8 -> 4.7 GB, bit-identical).
//!   The 4th queued candidate (latch-failed-accelerator-shed-to-
//!   fallback) deferred per the queue verdict -- fold into a
//!   measured-GOAT from our own status=0x9 work instead.
//! - **Batch 82 (2026-08-28, `TreeWY` + Launch-Bound arXiv distill --
//!   2608.20961 + 2608.26612, Research 096 / Plan 043):** 3 rules, corpus
//!   393 -> 396 (D 82 -> 83, E 23 -> 24, G 22 -> 23). Sources are arXiv
//!   papers (B200/vLLM + A100/torch) with measured tables in the papers;
//!   fixtures are original minimal reproductions.
//!   `wy-transform-tree-verify-state-free` (G -- DFS pre-order makes the
//!   GDN transition system strictly lower-triangular; ONE forward
//!   substitution verifies the whole draft state-free; reconstruct only
//!   the accepted state; `O(N*d_v)` pseudo-values vs `N+1` state blocks,
//!   128x smaller per head; win CONDITIONAL on memory pressure; trees
//!   affordable but NOT a throughput win -- externally confirming our
//!   Issue 721 structural negative). `work-scaling-probe-launch-bound`
//!   (D -- 32x the work at 1.55x the time = launch-bound; 5.6-9.0x
//!   isolated kernels returned 0.999x end-to-end vs a measured 1.072x
//!   Amdahl ceiling; f from wrapped `record_function` modules, never
//!   kernel-name matching). `capture-break-count-not-perf-target` (E --
//!   forcing zero graph breaks via dynamic-shape capture made the model
//!   3x SLOWER; unbacked symbolic-shape guards cost more than the eager
//!   dispatch they replace; corroborated by `TreeWY`'s piecewise-capture
//!   eviction cost). Record: Research 096 / Plan 043.
//! - **Batch 87 (2026-08-29, the TTT-KVB App-I boundary distill --
//!   arXiv:2602.21204 "TTT with KV Binding Is Secretly Linear Attention"
//!   (NVIDIA, ICML 2026), Research note = katgpt-rs R516 (`513088cd`) /
//!   Plan 048 / Issue 054):** 2 rules + 1 B79 rider, corpus 398 -> 400
//!   (G 23 -> 25). The BOUNDARY COMPLEMENT of Batch 79's
//!   `first-order-affine-recurrence-associative-scan` (B79 = affine =>
//!   scan; this = what BREAKS the scan):
//!   `state-normalization-between-updates-breaks-associative-scan` (G --
//!   Norm(A+B) != Norm(A)+Norm(B): state normalization between updates
//!   voids associativity outright; the `LaCT` weight-norm anti-shape;
//!   fix-space = normalize q/k instead (phi-side, scan-SAFE) or accept
//!   the sequential form) + `dynamic-kernel-params-break-prefix-scan`
//!   (G -- Theta updated INSIDE the recurrence makes phi
//!   history-dependent through nested-nonlinearity chains; fix-space =
//!   freeze Theta; the paper's V1/V2 reduction rungs are the design
//!   table). Rider on B79's `gpu_concept`: qk/head-side normalization is
//!   part of phi and does NOT break the scan (negative control:
//!   riir-gpu `expand_and_l2_normalize_heads_f32` -- in-tree SAFE).
//!   THEORY-DISTILLED, grade B (throughput AND quality numbers are `LaCT`
//!   end-to-end, never cite isolated); ZERO in-tree firing population
//!   (paper-distilled precedent = B79 itself). Content gate:
//!   `batch87_state_norm_breaks_associative_scan` (the breaker's
//!   wrongness pinned materially, non-vacuous).
//! - **Batch 130 (2026-09-08, the `CloudRift` `cuBLAS`-5090 TMA distill,
//!   Plan 111 / Research 152):** 5 rules, corpus 575 -> 580 (A 121 -> 122,
//!   B 60 -> 61, D 130 -> 132, E 46 -> 47). Source: `cloudrift-ai/emmy`
//!   @ `2aaa0328` (Apache-2.0; the blog landing commit "Mini GPU compiler:
//!   TMA SGEMM kernel beating cuBLAS on RTX 5090" #89 — NOT the
//!   `DeploDock/Emmy` path in the queue lead, which 404s; org is
//!   `cloudrift-ai`, and commit `8764cc2e` later restructured the repo).
//!   `vendor-dispatch-verify-before-outsource` (D — a suspiciously-good
//!   win over a vendor baseline is a dispatcher-bug signal: cuBLAS 5090
//!   batched FP32 dispatches ONE `simt_sgemm_128x32_8x5` across a 32x
//!   range at 33-42% FMA pipe while the same binary escalates to 73/82%
//!   on Pro 6000/H200 — no escalation at ANY threshold means the ladder
//!   is missing, not mistuned), `sub-ms-bench-boost-clock-never-engages` (D — below ~1 ms the boost governor never engages; interleaved-pair
//!   iterations + median + ratio-not-absolute + clock sampling),
//!   `lds-cluster-cross-warp-phase-not-static-distance` (B — after
//!   static latency hiding suffices, the LDS temporal distribution
//!   governs warp phase: clustered LDS halves `dispatch_stall` 44%->22%,
//!   the generator-side cause is emission order at `lower.py:192-198)`,
//!   `tma-single-issuer-bulk-tile` (A — one thread issues the whole 2D
//!   tile, mbarrier byte-count completion, double-buffer parity; the
//!   honest claim is instruction count + simplicity, not FMA pipe;
//!   ragged-K truncation caveat in-rule),
//!   `multiplexed-grid-axis-partition-modes-exclusive` (E — split-K and
//!   batch both consuming blockIdx.z must be refused at config time;
//!   the source's own `ValueError`). Riders: `l2-grouped-tile-schedule`
//!   (SWIZ=8 formula + DRAM parity), `unroll-fixed-inner` (partial-unroll
//!   monotonicWORSE boundary), `autotune-warps-stages` (`launch_bounds`
//!   20x spill negative + triple-buffer same-IPC + tensor-pipe positive
//!   caveat), `cpasync-multistage-tile-pipeline` (82.6% crossover +
//!   `mbarrier.try_wait`), `hardcoded-fast-path-jit-specialization` (the
//!   codegen `#define`/`#if` twin), `launch-heuristic-pinned-to-calibration-arch`
//!   (CC is not a sufficient SKU key), `fast-math-contraction-behind-feature-flag`
//!   (fmad split from `use_fast_math`).
//! - **Batch 144 (2026-09-16, the measured-GOAT self-distill of the riir-ai
//!   4090 prefill-mma campaign, Plan 129):** 5 rules + 2 riders, corpus 607 ->
//!   612 (A 130 -> 134, D 133 -> 134). Source: OUR OWN bench records --
//!   riir-ai `.benchmarks/878`-`884` (Issue 884 rungs T2a/T2b/T4; read-only
//!   citations, the owning lanes keep their code); two independent quote
//!   lanes + caller spot-check, the intake's drifts corrected at admission.
//!   `packed-code-cpasync-stage-per-use-prmt-decode` (A — the B883 rung-5
//!   GOAT: packed 2-bit `Q2_0` codes shrink the A stage 4x — resident 6,144 B
//!   vs payload 4,096 B, pad-skip reconciles the 256-chunk fill — buying
//!   double-buffered depth at ONE barrier per group; per-use 9-op PRMT
//!   decode measured ~free (1.26x from the decode alone); v9 1.222x/1.224x
//!   vs v4-q8 AND 1.062x/1.064x vs v6tb; negative arms in-rule: per-fragment
//!   global-A staging (B881/B882, both formats, both warp geometries), the
//!   256-entry smem decode LUT (B879, sequential-protocol caveat), full-size
//!   double-A v6d), `ldmatrix-byte-subword-granularity-limit` (A — the
//!   complement of B9's positive rule: byte-sub-word fragment consumption
//!   cannot be served under any swizzle; LDS quad-broadcast + per-use decode
//!   is forced and measured winning), `transposed-smem-stage-repairs-
//!   strided-epilogue` (A — the B884 rung-6 GOAT: an epilogue lane map
//!   across the contiguous axis amplifies L2 write sectors 8.01x; the
//!   [TOKS][33] stage (aliases the freed B slab, stride = 1 mod 32) + the
//!   `r = idx & 31` reader map = 35.65M -> 4.46M sectors, L2 SOL 74.7 ->
//!   59.0%, 1.533x over the route winner, T4's 1.8x gate CLEARED),
//!   `per-block-scalar-slab-cpasync-stage` (A — the honest-cap arm: scalar
//!   slab cp.async'd ONCE per group per block via 4-B .ca; read sectors
//!   UNMOVED 84.4M — an issue-count/IPC rule, never quote it as bandwidth),
//!   `profile-sol-table-before-compute-rung` (D — the methodology rung:
//!   record the SOL table + sector counts and route by the TOP limiter
//!   before any compute-side rung; the family's prior rungs ran with no ncu
//!   data while L2 SOL sat at 69.9-89.8%). Riders ×2 on B9:
//!   `cpasync-multistage-tile-pipeline` (+ the packed-code depth face),
//!   `ldmatrix-mma-layout-loads` (+ the granularity-boundary face).
//!   Benchability: the measurements ARE riir-gpu's own scored-lane records
//!   — the tables are the decision content; no re-bench in this repo
//!   (`kernel_verify` STUB). Record: Plan 129 / Research 169.
//! - **Batch 145 (2026-09-16, the Metal-shape pack, Plan 130):** 2 rules +
//!   2 riders + 1 rust-perf rule (`entries_06.rs`), corpus 612 -> 614
//!   (B 63 -> 64, F 14 -> 15). Sources: arXiv 2609.09721 (EFQ-Softmax,
//!   walk #9 lead 1) + youssofal/MTPLX @ `a5e38bb7` (PR #391, Apache-2.0;
//!   the staged charter in `.distill/001`). Two quote lanes + caller
//!   spot-checks; the charter's own dedup verdict CORRECTED at admission:
//!   the `split.?k` grep was truncated and missed
//!   `split-k-two-pass-attention-decode-long-context` (Batch 105) -- the
//!   KV-split rule is scoped to the genuine delta (width-underfill trigger
//!   plus sparse per-slot validity) with a loud distinct-from + a reciprocal
//!   rider on the Batch-105 rule. `direct-low-bit-generation-replaces-
//!   exp-quantize-roundtrip` (B -- the EFQ lane: shifted scores ->
//!   block-scaled E2M1 codes DIRECTLY via the exponent-only scale + one
//!   calibrated affine rule, same (code, scale) operand in numerator AND
//!   denominator; the exp-then-quantize roundtrip deleted; -40.33% is the
//!   VECTOR STAGE of the fused probability- generation kernel (fixpipe
//!   0.3-1.0%, mmad excluded; the paper's kernel table is labeled "LUT" --
//!   variant ambiguity carried); quality claim = beats MXFP4 within 0.005
//!   of FP16 (language gain is operating- point-dependent; the large gains
//!   are VL grounding)); `kv-split-decode-underfill-per-slot-validity`
//!   (F -- the MTPLX lane: decode grids sized over query rows only
//!   underfill at decode M (M=4 -> 8 threadgroups on 40 cores); split the
//!   REDUCTION axis with unnormalized partials + an LSE merge that owns
//!   the divide; PER-SLOT validity for the unsorted argpartition selection
//!   (prefix cut admits/ drops, the <= predicate double-counts),
//!   no-empty-split clamp, one-encoder combine; the underfill negative
//!   cell is DUAL-SOURCED in-regime (MTPLX `hyper_read` v1 13.2 vs 67.8
//!   tok/s + Hopper 2609.12923 fixed 64-row GMMA fragments)).
//!   Riders x2: `same-input-gemv-weight-concat-at-upload` (+ the
//!   hyper-read fused read: family confirmed, the row-parallel v1
//!   negative cell, and the pointer-switch virtual-row weight fold --
//!   concat semantics with zero upload-time copy),
//!   `split-k-two-pass-attention-decode-long-context` (+ the sparse
//!   decode twin cross-ref). `rust_perf`: `mincore-probe-routes-gather-arm`
//!   (suggest-only -- the ~0.5 ms sampled mincore probe routes
//!   warm->fancy-index vs cold->pooled pread against a ~165 ms warm pass;
//!   threshold 0.99, fail-safe to pread, worst-of-all-maps,
//!   small-gather inversion; the macOS FILE-WIDE mincore caveat
//!   encoded). Record: Plan 130 / Research 171.
//! - **Batch 142 (2026-09-10, the `CloudRift` "Outperforming vLLM and
//!   Llama.cpp on Gemma4-12B" distill, Plan 122):** 2 rules, corpus 605 ->
//!   607 (A 129 -> 130, N 43 -> 44). Source: `cloudrift-ai/emmy` @
//!   `321288d8` (Apache-2.0; the tip past Batch 138's `bdd26c53` — HEAD ==
//!   ls-remote verified at mine) x the Gemma4-12B blog (2026-08-01,
//!   fetched full-text; the #761 correction commit `e0d16cf0` read BEFORE
//!   quoting baselines — the 5090 attention Emmy lane has no recorded
//!   goldens, so article ATTENTION-baseline claims carry that caveat; the
//!   accumulation-error table is the repo's own harness and unaffected).
//!   `fast-accumulate-periodic-promote-bounded-error` (N — the A− GOAT
//!   lead: keep the WHOLE consumer-die FP16-input mma chain on the
//!   full-rate f16-accumulate atom (330.3 vs 165.2 TFLOPS on the 4090;
//!   419 vs 209.5 on the 5090) + every 64 K-elements fold the packed f16x2
//!   partials into an f32 shadow + rezero; error FLAT ~3.3e-4 at every K
//!   vs pure-FP16's K-growing 6.0e-4 -> 6.6e-3; blocked promotion = the
//!   bound CONSTANT in K (Blanchard); 1.24-1.55× over the same compiler's
//!   FP32 lane; the UNPROTECTED `PyTorch` `allow_fp16_accumulation` is the
//!   negative control; provenance `DeepGEMM` -> `CUTLASS` -> `Ootomo` ->
//!   Blanchard -> Patterson), `smem-budget-single-buffer-refill-at-kill-
//!   points` (A — the B79/B130 staging-depth family's budget-clamped
//!   boundary arm: d256 FA holds Q+K+V at 96 KB of ~100 KB/CTA, the ring
//!   clamps to 1 (`min(depth, budget // slot_bytes)`), and overlap shifts
//!   from buffer COUNT to refill TIMING at each operand's KILL POINT,
//!   lag 1; live-across-body is the single-buffer degenerate; split-KV is
//!   the occupancy escape, never a deeper ring). Riders ×6: B58 launch-
//!   count (the vLLM plugin-boundary instance, ~1100 vs ~650 launches/step
//!   — count launches per step when pricing an integration boundary), B142
//!   fusion-payback admission axis (a catalog-only fused form FAILED the
//!   fp16 accuracy gate in isolation — admission is per-realized-form,
//!   fail-closed), B18 splitkv trigger (occupancy-deficit read off the
//!   profile: split+combine kernels + CTA count under SM count), B36
//!   vendor-lag external confirmation (cuBLAS FP16 tensorop on consumer
//!   Blackwell = forward-ported Ampere `cutlass_80_*` still on cp.async) +
//!   the stale-blocker corollary (the 20015µs SDPA blocker no longer
//!   reproduces at `bdd26c539`), B38 enumeration-knob governance face,
//!   B130 exact/lossy flag SPLIT face. DEFERRED [-]: the dynM catalog-gap
//!   rider (B104/B128, `entries_gpu_34.rs` — sibling WIP; lands with the
//!   next batch touching the file). `NotBenchable` in this stack
//!   (consumer-GeForce FP16-mma specific; riir-gpu scored lanes are
//!   int8-mma/int32-accum); no league row (Research 163 lane-intel NONE
//!   triple-crossed). Records: Plan 122 / Research 163.
//! - **Batch 139 (2026-09-09, the ds4-metal PR #5 distill, Plan 119):** 4
//!   rules, corpus 601 -> 605 (D 132 -> 133, E 53 -> 54, H 28 -> 29,
//!   I 6 -> 7). Source: `ivanfioravanti/ds4-metal` branch `qwen3.8-flash-next`
//!   @ `18ca8ec` (MIT; the merge of polymorf's PR #5 + 6 post-merge maintainer
//!   commits — the delta past Batch 129's `b85a6174` pin, 19 commits). Two
//!   read lanes (kernel surfaces / host-io-measurement) + coordinator;
//!   Research 154's round1.md caveat closed (read in full at mine time).
//!   `expert-major-tile-order-token-tile-cache-resident` (H — the GOAT lead:
//!   the `MoE` prefill grid re-enumerated (`row_blocks` x `tiles`, experts) so
//!   consecutive threadgroups share a token tile and one expert's weight rows
//!   stay cache-resident across its tiles; a pure permutation of threadgroup
//!   execution — bit-exact by construction; +1.8-2.6% on M5 Max),
//!   `narrow-matvec-one-row-per-simdgroup` (E — decode matvecs with rows
//!   <= 1024 launch one row per simdgroup: threadgroup count doubles, per-row
//!   arithmetic unchanged, rollback -0.55%/-0.54% vs no-op -0.005%; the
//!   `Q4_K` and `MXFP4` `MoE` twins instantiate the ladder at their own grain),
//!   `tile-max-prefiltered-exact-topk` (I — tau = k-th largest tile maximum
//!   is a lower bound on the k-th block score: keep only bound-reaching
//!   tiles, run the SAME radix over the compact set, byte-identical ties
//!   included; capacity fallback reruns the full row in the SAME dispatch;
//!   the producer/consumer enable predicates are CONJOINED at both dispatch
//!   sites — the stale-sidecar defense is dispatch-granularity coupling, not
//!   in-kernel detection), `sustained-load-drift-interleave-protocol` (D —
//!   whole-run drift 10-20%/minutes + a ~25% first-session-at-new-context
//!   penalty: ABBA/BAAB over four fresh processes per frontier OR per-chunk
//!   interleaving in one session, untimed full pass first, no-op control as
//!   the noise floor, ~2% evidence threshold, and the graph-alloc-time-knob
//!   blind spot for same-engine A/Bs). Riders: output-buffer-rotation-pool-
//!   multi-forward (+ the MTP swap-restore face: complete-overwrite snapshot,
//!   pointer-swap adoption, invalidation; B58 cross-ref),
//!   pipeline-cache-key-covers-every-function-constant (+ the DETECTION
//!   half: failed lookups memoized log-once + the working-directory-compile
//!   diagnostic naming the binary/checkout skew), cpasync-multistage-tile-
//!   pipeline (+ the MPP double-buffer Metal instance: one barrier per
//!   k-step, `Q4_K`-only), fast-math-contraction-behind-feature-flag (+ the
//!   staged-loop rejection: eight-terms-ahead staging changed contraction,
//!   logits differ — the negative control), kv-dequant-materialization-
//!   batch-threshold-gate (+ the chunk-width-per-format facet: `Q2` fastest
//!   at 8192-token chunks +35%, `Q4` at 4096 2.2x, regresses at 8192),
//!   swept-shape-bucket-launch-tables (+ the GDN front thread-count row:
//!   256 elsewhere, 1024 on M5, +0.69% over 512's +0.14%),
//!   multi-simdgroup-shared-staged-tile (+ the indexer-scorer instance:
//!   4 query rows staged once per threadgroup, half4 keys, index-order
//!   accumulation preserved), register-rotation-prefetch-loop (+ the merge
//!   16-split prefetch: sixteen splits' loads in flight per round, chain
//!   visits in order — 64 dependent-load rounds -> 4). DROPS: `c73d32a`
//!   tool-call parsing (host chat-template correctness, zero perf content);
//!   the four-row `Q8_0` matvec tile + tg-64/128 sweeps (the source's own
//!   rejected-variants table, riders of record only). Lane intel: M3-decode
//!   leads (one-row matvec occupancy + GDN widening) named for 844/851, NOT
//!   edited; Flash-Next re-arm trigger stays unlit (neither pack <=24-GB
//!   feasible). Records: Plan 119 / Research 154.
//! - **Batch 138 (2026-09-09, the `CloudRift` "Learning `FlashAttention` the Hard
//!   Way" Parts 1+2 distill, Plan 118):** 10 rules, corpus 591 -> 601 (A 127 ->
//!   129, B 61 -> 63, E 51 -> 53, F 13 -> 14, K 11 -> 12, L 16 -> 17, M 19 ->
//!   20). Source: `cloudrift-ai/emmy` @ `bdd26c53` (Apache-2.0; the tip past
//!   Batch 137's `1c058c9d` — carries #758, post-article content) x the FA
//!   articles (Trifonov, 2026-07-06/08; the queue's bare blog path 404s — the
//!   real paths carry `-part-1`/`-part-2`). `split-copy-issue-deposit-depth-
//!   uniform` (A — #758: split the blocking gmem→smem copy into issue+deposit
//!   halves either side of the drain so the depth knob means "chunks in flight"
//!   on EVERY transport; V100 1.53x/1.69x with an honest −39% loser row that
//!   keeps depth 1), `stage-domain-product-of-independent-knobs` (K — the
//!   staging search domain is the PRODUCT of transport×depth×reg-depth,
//!   capability-filtered + resolver-sized; the hand-picked catalog reached only
//!   4 of the register double-buffer's combinations, 16→24 recovery),
//!   `fold-invariant-factor-commutes-to-epilogue` (B — the twist pass algebra:
//!   a factor constant along the fold axis commutes out; divisors hoist as
//!   divisions, a varying divisor keeps the fold whole; exposes the expectation
//!   channel — 1/l applied once, after the fold), `twisted-monoid-dependent-
//!   reduce-fusion` (F — the RECOGNITION mechanism: a dependent reduce fuses
//!   with its producer reduce under a bijection-conjugated monoid, recipes
//!   tried to fixpoint, stable form spelled, singleton injection read, RECIPES
//!   = (SOFTMAX, WELFORD); the FA-2-parity convergence factoid rides here),
//!   `c-fragment-to-a-operand-register-repack` (L — P converts in registers
//!   when fragment lane maps align, four `cvt.rn.f16x2` — the 271µs rung;
//!   Volta m8n8k4 shuffles variant), `stream-invariant-operand-skips-staging-
//!   pipeline` (A — delta-0 operands fill once in the prologue and never enter
//!   the pipeline schedule; the Q hoist, 233µs rung; FA-2 ships it disabled by
//!   default — per-geometry evidence decides), `rewrite-decline-names-refusing-
//!   predicate` (M — "Declining is not neutral": name the refusing predicate
//!   at -vv + report residual clusters post-fixpoint; the only visible symptom
//!   of a silent demotion is the measurement), `defensive-sync-peephole-tile-
//!   body-scope` (E — drop provably-no-op template syncs, tile-body scope only,
//!   nested Loop/Cond bodies are load-bearing), `sfu-exp-swap-pays-only-when-
//!   sfu-limited` (B — the fast-exp refusal twice-measured: an SFU-side swap
//!   pays only when the SFU binds; tensor-bound at ~80% roofline it moves
//!   nothing, and FA-4's FMA-exp answers a DATACENTER-Blackwell imbalance),
//!   `left-right-fold-pair-proves-associative-combine` (E — the 3HT licenser:
//!   foldl + foldr both exist ⇒ an associative combine exists, constructible
//!   from the two folds; "a test for when any loop is secretly associative").
//!   Riders: `setmaxnreg-fit-gate-elected-arrive` (+ the async-MMA admission
//!   half: WS without wgmma/tcgen05 is a pessimization, 213 vs 206 measured),
//!   `autotune-warps-stages` (+ deeper-rings d3/d4 tie→loss),
//!   `online-softmax-streaming` (+ the never-amplifies accuracy license),
//!   `state-normalization-between-updates-breaks-associative-scan` (+ the
//!   injectivity breaker: quantize-in-the-loop voids the scan license,
//!   dequant-precision carrier is the counter-arm). Lane intel: the 4090 lane
//!   is consumer silicon — FA-2 parity is the honest frontier there (the
//!   Q-hoist + C→A repack + split-copy moves are the transferable set; the
//!   FA-3/4 asynchronous-MMA rungs stay locked behind datacenter parts).
//!   Records: Plan 118 / Research 157.
//! - **Batch 137 (2026-09-09, the `CloudRift` matmul-optimization distill,
//!   Plan 116):** 11 rules, corpus 580 -> 591 (A 122 -> 127, E 47 -> 51,
//!   L 15 -> 16, N 42 -> 43). Source: `cloudrift-ai/emmy` @ `1c058c9d`
//!   (Apache-2.0; the renamed successor of the Batch-130 `deplodock` pin
//!   `2aaa0328`) x the "Modern GPU Matmul Optimization" article (Trifonov,
//!   2026-05-29; the queue lead's guessed blog path 404s — the real path is
//!   `/blog/gpu-matmul-optimization`). `smem-fill-align-chunk-not-element`
//!   (N — the slab base alignment derives from the FILL CHUNK, not the
//!   element width: an f16 slab 2 B-aligned takes 16 B writes that fault at
//!   8 mod 16; TMA destinations pin 128 B even at NONE swizzle),
//!   `software-swizzle-shift-row-stride` (A — the software-fill XOR swizzle
//!   shift derives from the ROW STRIDE, not log2(atom): a 128-elem fp16 row
//!   is two atoms and collapses rows — the measured 7.8-way ldmatrix
//!   conflict at D=128; disagreement between the three derivation consumers
//!   is a TMA COPY DEADLOCK), `companion-slab-ring-slot-sync` (A — a scale
//!   sidecar riding the same ring as its codes must carry the slot-row
//!   offset; bare coordinates read slot 0 while codes read slot s — a
//!   minority of cells off 2-3x, invisible in source AND aggregate parity;
//!   found live in-source), `ptxas-recoalesces-scalar-runs-wash` (A — hand
//!   vectorization of regular stride-1 runs is a wash: ptxas recoalesces at
//!   every deployable -O; the pass is deliberately NOT a search dimension;
//!   escape arm = irregular kernels with a static alignment proof),
//!   `ptxas-reschedules-load-order-wash` (A — hand load/FMA interleaving is
//!   a wash for the same reason; ASYNC issue-site placement stays a real
//!   decision), `smem-pad-transport-gated` (A — the bank pad is dead under
//!   TMA (descriptor swizzle) and live under cp.async, with a granularity
//!   fork: 16 B chunk-aligned vs deliberate +1 de-vectorization — the
//!   article's 3.7x arm; fill/drain share ONE pad source of truth),
//!   `split-k-atomic-arm-legality` (E — the atomicAdd arm is semantically
//!   illegal regardless of shape unless ONE component + ADDITIVE monoid +
//!   output-rounds-once + distributive projection; every refusal names the
//!   deferred finalize), `setmaxnreg-fit-gate-elected-arrive` (E, `sm_90`+ —
//!   the .dec/.inc pair is gated on register-file arithmetic (24/240/64K),
//!   the consumer band syncs via a NAMED barrier (CTA-wide __syncthreads is
//!   UB on the divergent branch), ONE elected arrive releases the slot +
//!   carries fence.proxy.async), `splitk-width-shape-need-gate` (E —
//!   needed = max(2*`SM/free_ctas`, K/sqrt(M*N), 1): grid fullness alone
//!   under-splits K-heavy shapes (`mlp_down` ranked its g8k golden ~9000-deep
//!   under the occupancy-only gate)), `splitk-atomic-free-contention-threshold`
//!   (E — the finalize fork keys on SPLITK*M*N contention with a FITTED
//!   threshold and a round-trip cost side; the fork key must be STAMPED on
//!   candidate rows or the interaction dead-weights to atomic),
//!   `ldmatrix-pair-x2-to-x4-adjacency` (L — fuse two +8-adjacent x2
//!   fragment loads into one x4, bit-identical, WAR-checked). Lane intel:
//!   4090 = `sm_89` Ada — cp.async pad arm live, split-K width gate strongest
//!   (prefill GEMMs are the K-heavy family), setmaxnreg Hopper+ only.
//! - **Batch 129 (2026-09-08, the ds4 Qwen Q2 decode-fusion + prefill-structural distill,
//!   Plan 110 / Research 151):** 5 rules, corpus 570 -> 575 (C 45 -> 46,
//!   H 27 -> 28, L 14 -> 15, M 18 -> 19, N 41 -> 42). Source:
//!   `ivanfioravanti/ds4-metal` @ `b85a6174` branch `qwen3.8-flash-next`
//!   (MIT; the PR line's 12-commit linear delta past the Batch-125 pin,
//!   plus the upstream `b6af0ad` SSD seed-bounding commit riding in via
//!   the PR's upstream merge — rider on the Batch-123 static-seed rule).
//!   `pipeline-cache-key-covers-every-function-constant` (M — a keyed
//!   pipeline cache serving driver-specialized variants must name EVERY
//!   bound function constant; subset keys serve one variant's binary for
//!   another's launch args), `block-quant-weight-pad-never-extends-activations`
//!   (N — `Q2_K` 256-block row padding is weight-stride-only; the dequant
//!   loop gates on the LOGICAL bound and partial activation groups are
//!   rejected fail-closed), `expert-remainder-routed-to-smaller-tile-twins`
//!   (H — per-expert tail rows run the smallest covering tile twin under a
//!   compile-time `tail_base`; the runtime-branch alternative measured
//!   -10.98% and was removed in-source),
//!   `window-recurrence-halo-snapshot-block-parallel` (L — a K<=4 causal
//!   conv parallelizes over token blocks behind a HALO-only snapshot; the
//!   full-input snapshot measured slower and was superseded),
//!   `fused-residual-update-writes-separate-next-buffer` (C — fused
//!   residual+norm reads old buffers read-only and writes distinct next
//!   buffers, alias-rejects fail-closed, and gates on the measured session
//!   shape). Riders: device-side-argmax CPU-parity facets (`entries_gpu_02`),
//!   fusion-payback fan-in instance (`entries_gpu_07`), static-seed
//!   dynamic-producer twin (`entries_gpu_31`), kv-dequant expansion-ratio
//!   sharpening (`entries_gpu_34`).
//! - **Batch 128 (2026-09-07, the `PrismML` llama.cpp Metal/FA distill,//!   Plan 109 / Research 150):** 5 rules, corpus 565 -> 570 (A 120 -> 121,
//!   K 9 -> 11, N 39 -> 41). Source: `PrismML-Eng/llama.cpp` master @
//!   `5ea87dda` (MIT; the same fork Batch 127 mined for the CUDA slice —
//!   this batch takes the unmined Metal/FA surface, the M3 box's
//!   first-priority domain).
//!   `kv-dequant-materialization-batch-threshold-gate` (N — the KV
//!   dequant-to-f16 copy is gated on an amortization threshold, ne[1] <
//!   32 keeps the quantized cache; the wide-form scratch stays RESERVED
//!   even on the quantized path so the graph allocator never re-plans),
//!   `offline-device-tuned-table-dispatch` (K — runtime autotune
//!   replaced by a generated per-SKU (Q, NE) table keyed with BUCKETED
//!   context dims, dispatched through exact -> domain-default ->
//!   family-representative -> baseline; the header IS the regeneration
//!   contract), `tuned-config-resource-limit-fallback` (K — the tuned
//!   config re-validated against THIS device's threadgroup-memory limit
//!   at dispatch; exceed falls back to the known-safe baseline, never
//!   errors, never half-clamps),
//!   `quantize-scale-math-wide-precision-denorm-safe` (N — the dynamic
//!   quantize transform (amax/127, 1/qd, round) computed in fp32 inside
//!   the fp16 FA kernel: the scale can be a DENORM and its inverse then
//!   overflows to inf — correctness, no tolerance applies),
//!   `extent-clamped-operand-views-partial-k-tile` (A — static-tile-K
//!   Tensor-API matmul read OOB on partial tails; fix = `dynamic_extent`
//!   with per-iteration operand-view extents clamped to `min(tile, K -
//!   loop_k)`, degenerating to a handful of integer ops on aligned K).
//!   Riders/ledger: `3af988fa` bias-fold SKIPPED (epilogue family
//!   covers), `369e1cd6` row-memcpy SKIPPED
//!   (`wide-row-copy-tile-rows-across-workgroups` covers), `b615f5b4`
//!   per-op compile split SKIPPED (build-infra), and the a3027337
//!   provenance note ('Assisted-by: pi:llama.cpp/Qwen3.8-27B'). Record:
//!   Research 150 / Plan 109.

use std::collections::HashMap;

use crate::corpus::Corpus;
use crate::domains::kernel_opt::{KernelCategory, KernelOptDomain, KernelRule};

mod entries_gpu_01;
mod entries_gpu_02;
mod entries_gpu_03;
mod entries_gpu_04;
mod entries_gpu_05;
mod entries_gpu_06;
mod entries_gpu_07;
mod entries_gpu_08;
mod entries_gpu_09;
mod entries_gpu_10;
mod entries_gpu_100;
mod entries_gpu_101;
mod entries_gpu_102;
mod entries_gpu_103;
mod entries_gpu_104;
mod entries_gpu_105;
mod entries_gpu_106;
mod entries_gpu_107;
mod entries_gpu_108;
mod entries_gpu_109;
mod entries_gpu_11;
mod entries_gpu_110;
mod entries_gpu_111;
mod entries_gpu_112;
mod entries_gpu_113;
mod entries_gpu_114;
mod entries_gpu_115;
mod entries_gpu_116;
mod entries_gpu_117;
mod entries_gpu_118;
mod entries_gpu_119;
mod entries_gpu_12;
mod entries_gpu_120;
mod entries_gpu_121;
mod entries_gpu_122;
mod entries_gpu_123;
mod entries_gpu_124;
mod entries_gpu_125;
mod entries_gpu_126;
mod entries_gpu_127;
mod entries_gpu_128;
mod entries_gpu_129;
mod entries_gpu_13;
mod entries_gpu_130;
mod entries_gpu_131;
mod entries_gpu_132;
mod entries_gpu_133;
mod entries_gpu_134;
mod entries_gpu_135;
mod entries_gpu_136;
mod entries_gpu_137;
mod entries_gpu_138;
mod entries_gpu_139;
mod entries_gpu_14;
mod entries_gpu_140;
mod entries_gpu_141;
mod entries_gpu_142;
mod entries_gpu_143;
mod entries_gpu_144;
mod entries_gpu_145;
mod entries_gpu_146;
mod entries_gpu_147;
mod entries_gpu_148;
mod entries_gpu_149;
mod entries_gpu_15;
mod entries_gpu_150;
mod entries_gpu_151;
mod entries_gpu_152;
mod entries_gpu_153;
mod entries_gpu_154;
mod entries_gpu_155;
mod entries_gpu_156;
mod entries_gpu_157;
mod entries_gpu_158;
mod entries_gpu_159;
mod entries_gpu_16;
mod entries_gpu_160;
mod entries_gpu_161;
mod entries_gpu_162;
mod entries_gpu_163;
mod entries_gpu_164;
mod entries_gpu_165;
mod entries_gpu_166;
mod entries_gpu_167;
mod entries_gpu_168;
mod entries_gpu_169;
mod entries_gpu_17;
mod entries_gpu_170;
mod entries_gpu_171;
mod entries_gpu_172;
mod entries_gpu_173;
mod entries_gpu_174;
mod entries_gpu_175;
mod entries_gpu_176;
mod entries_gpu_177;
mod entries_gpu_178;
mod entries_gpu_179;
mod entries_gpu_18;
mod entries_gpu_180;
mod entries_gpu_181;
mod entries_gpu_182;
mod entries_gpu_183;
mod entries_gpu_184;
mod entries_gpu_185;
mod entries_gpu_186;
mod entries_gpu_187;
mod entries_gpu_188;
mod entries_gpu_189;
mod entries_gpu_19;
mod entries_gpu_190;
mod entries_gpu_191;
mod entries_gpu_192;
mod entries_gpu_193;
mod entries_gpu_194;
mod entries_gpu_195;
mod entries_gpu_196;
mod entries_gpu_197;
mod entries_gpu_198;
mod entries_gpu_199;
mod entries_gpu_20;
mod entries_gpu_200;
mod entries_gpu_201;
mod entries_gpu_202;
mod entries_gpu_203;
mod entries_gpu_204;
mod entries_gpu_205;
mod entries_gpu_206;
mod entries_gpu_207;
mod entries_gpu_208;
mod entries_gpu_209;
mod entries_gpu_21;
mod entries_gpu_210;
mod entries_gpu_211;
mod entries_gpu_212;
mod entries_gpu_213;
mod entries_gpu_214;
mod entries_gpu_215;
mod entries_gpu_216;
mod entries_gpu_217;
mod entries_gpu_218;
mod entries_gpu_219;
mod entries_gpu_22;
mod entries_gpu_220;
mod entries_gpu_221;
mod entries_gpu_222;
mod entries_gpu_223;
mod entries_gpu_224;
mod entries_gpu_225;
mod entries_gpu_226;
mod entries_gpu_227;
mod entries_gpu_228;
mod entries_gpu_229;
mod entries_gpu_23;
mod entries_gpu_230;
mod entries_gpu_231;
mod entries_gpu_232;
mod entries_gpu_233;
mod entries_gpu_234;
mod entries_gpu_235;
mod entries_gpu_236;
mod entries_gpu_24;
mod entries_gpu_25;
mod entries_gpu_26;
mod entries_gpu_27;
mod entries_gpu_28;
mod entries_gpu_29;
mod entries_gpu_30;
mod entries_gpu_31;
mod entries_gpu_32;
mod entries_gpu_33;
mod entries_gpu_34;
mod entries_gpu_35;
mod entries_gpu_36;
mod entries_gpu_37;
mod entries_gpu_38;
mod entries_gpu_39;
mod entries_gpu_40;
mod entries_gpu_41;
mod entries_gpu_42;
mod entries_gpu_43;
mod entries_gpu_44;
mod entries_gpu_45;
mod entries_gpu_46;
mod entries_gpu_47;
mod entries_gpu_48;
mod entries_gpu_49;
mod entries_gpu_50;
mod entries_gpu_51;
mod entries_gpu_52;
mod entries_gpu_53;
mod entries_gpu_54;
mod entries_gpu_55;
mod entries_gpu_56;
mod entries_gpu_57;
mod entries_gpu_58;
mod entries_gpu_59;
mod entries_gpu_60;
mod entries_gpu_61;
mod entries_gpu_62;
mod entries_gpu_63;
mod entries_gpu_64;
mod entries_gpu_65;
mod entries_gpu_66;
mod entries_gpu_67;
mod entries_gpu_68;
mod entries_gpu_69;
mod entries_gpu_70;
mod entries_gpu_71;
mod entries_gpu_72;
mod entries_gpu_73;
mod entries_gpu_74;
mod entries_gpu_75;
mod entries_gpu_76;
mod entries_gpu_77;
mod entries_gpu_78;
mod entries_gpu_79;
mod entries_gpu_80;
mod entries_gpu_81;
mod entries_gpu_82;
mod entries_gpu_83;
mod entries_gpu_84;
mod entries_gpu_85;
mod entries_gpu_86;
mod entries_gpu_87;
mod entries_gpu_88;
mod entries_gpu_89;
mod entries_gpu_90;
mod entries_gpu_91;
mod entries_gpu_92;
mod entries_gpu_93;
mod entries_gpu_94;
mod entries_gpu_95;
mod entries_gpu_96;
mod entries_gpu_97;
mod entries_gpu_98;
mod entries_gpu_99;
mod entries_popcorn;

pub mod goat_g1;
pub mod goat_g2;

#[cfg(test)]
mod tests;

/// Build the kernel optimization corpus from popcorn-distilled rules.
///
/// Returns a BLAKE3-committed [`Corpus<KernelOptDomain>`]. The corpus grows as
/// popcorn distillation batches land (Research 002 is batch 1).
#[must_use]
#[allow(clippy::too_many_lines)] // data table, not logic — grows with distillation batches
pub fn build_kernel_seed_corpus() -> Corpus<KernelOptDomain> {
    let mut entries = entries_popcorn::entries();
    entries.extend(entries_gpu_38::entries());
    entries.extend(entries_gpu_39::entries());
    entries.extend(entries_gpu_40::entries());
    entries.extend(entries_gpu_41::entries());
    entries.extend(entries_gpu_42::entries());
    entries.extend(entries_gpu_43::entries());
    entries.extend(entries_gpu_44::entries());
    entries.extend(entries_gpu_45::entries());
    entries.extend(entries_gpu_46::entries());
    entries.extend(entries_gpu_47::entries());
    entries.extend(entries_gpu_48::entries());
    entries.extend(entries_gpu_49::entries());
    entries.extend(entries_gpu_50::entries());
    entries.extend(entries_gpu_51::entries());
    entries.extend(entries_gpu_52::entries());
    entries.extend(entries_gpu_53::entries());
    entries.extend(entries_gpu_54::entries());
    entries.extend(entries_gpu_55::entries());
    entries.extend(entries_gpu_56::entries());
    entries.extend(entries_gpu_57::entries());
    entries.extend(entries_gpu_58::entries());
    entries.extend(entries_gpu_59::entries());
    entries.extend(entries_gpu_60::entries());
    entries.extend(entries_gpu_61::entries());
    entries.extend(entries_gpu_62::entries());
    entries.extend(entries_gpu_63::entries());
    entries.extend(entries_gpu_64::entries());
    entries.extend(entries_gpu_65::entries());
    entries.extend(entries_gpu_66::entries());
    entries.extend(entries_gpu_67::entries());
    entries.extend(entries_gpu_68::entries());
    entries.extend(entries_gpu_69::entries());
    entries.extend(entries_gpu_70::entries());
    entries.extend(entries_gpu_71::entries());
    entries.extend(entries_gpu_72::entries());
    entries.extend(entries_gpu_73::entries());
    entries.extend(entries_gpu_74::entries());
    entries.extend(entries_gpu_75::entries());
    entries.extend(entries_gpu_76::entries());
    entries.extend(entries_gpu_77::entries());
    entries.extend(entries_gpu_78::entries());
    entries.extend(entries_gpu_79::entries());
    entries.extend(entries_gpu_80::entries());
    entries.extend(entries_gpu_81::entries());
    entries.extend(entries_gpu_82::entries());
    entries.extend(entries_gpu_83::entries());
    entries.extend(entries_gpu_84::entries());
    entries.extend(entries_gpu_85::entries());
    entries.extend(entries_gpu_86::entries());
    entries.extend(entries_gpu_87::entries());
    entries.extend(entries_gpu_88::entries());
    entries.extend(entries_gpu_89::entries());
    entries.extend(entries_gpu_90::entries());
    entries.extend(entries_gpu_91::entries());
    entries.extend(entries_gpu_92::entries());
    entries.extend(entries_gpu_93::entries());
    entries.extend(entries_gpu_94::entries());
    entries.extend(entries_gpu_95::entries());
    entries.extend(entries_gpu_96::entries());
    entries.extend(entries_gpu_97::entries());
    entries.extend(entries_gpu_98::entries());
    entries.extend(entries_gpu_99::entries());
    entries.extend(entries_gpu_100::entries());
    entries.extend(entries_gpu_101::entries());
    entries.extend(entries_gpu_102::entries());
    entries.extend(entries_gpu_103::entries());
    entries.extend(entries_gpu_104::entries());
    entries.extend(entries_gpu_105::entries());
    entries.extend(entries_gpu_106::entries());
    entries.extend(entries_gpu_107::entries());
    entries.extend(entries_gpu_108::entries());
    entries.extend(entries_gpu_109::entries());
    entries.extend(entries_gpu_110::entries());
    entries.extend(entries_gpu_111::entries());
    entries.extend(entries_gpu_112::entries());
    entries.extend(entries_gpu_113::entries());
    entries.extend(entries_gpu_114::entries());
    entries.extend(entries_gpu_115::entries());
    entries.extend(entries_gpu_116::entries());
    entries.extend(entries_gpu_117::entries());
    entries.extend(entries_gpu_118::entries());
    entries.extend(entries_gpu_119::entries());
    entries.extend(entries_gpu_120::entries());
    entries.extend(entries_gpu_121::entries());
    entries.extend(entries_gpu_122::entries());
    entries.extend(entries_gpu_123::entries());
    entries.extend(entries_gpu_124::entries());
    entries.extend(entries_gpu_125::entries());
    entries.extend(entries_gpu_126::entries());
    entries.extend(entries_gpu_127::entries());
    entries.extend(entries_gpu_128::entries());
    entries.extend(entries_gpu_129::entries());
    entries.extend(entries_gpu_130::entries());
    entries.extend(entries_gpu_131::entries());
    entries.extend(entries_gpu_132::entries());
    entries.extend(entries_gpu_133::entries());
    entries.extend(entries_gpu_134::entries());
    entries.extend(entries_gpu_135::entries());
    entries.extend(entries_gpu_136::entries());
    entries.extend(entries_gpu_137::entries());
    entries.extend(entries_gpu_138::entries());
    entries.extend(entries_gpu_139::entries());
    entries.extend(entries_gpu_140::entries());
    entries.extend(entries_gpu_141::entries());
    entries.extend(entries_gpu_142::entries());
    entries.extend(entries_gpu_143::entries());
    entries.extend(entries_gpu_144::entries());
    entries.extend(entries_gpu_145::entries());
    entries.extend(entries_gpu_146::entries());
    entries.extend(entries_gpu_147::entries());
    entries.extend(entries_gpu_148::entries());
    entries.extend(entries_gpu_149::entries());
    entries.extend(entries_gpu_150::entries());
    entries.extend(entries_gpu_151::entries());
    entries.extend(entries_gpu_152::entries());
    entries.extend(entries_gpu_153::entries());
    entries.extend(entries_gpu_154::entries());
    entries.extend(entries_gpu_155::entries());
    entries.extend(entries_gpu_156::entries());
    entries.extend(entries_gpu_157::entries());
    entries.extend(entries_gpu_158::entries());
    entries.extend(entries_gpu_159::entries());
    entries.extend(entries_gpu_160::entries());
    entries.extend(entries_gpu_161::entries());
    entries.extend(entries_gpu_162::entries());
    entries.extend(entries_gpu_163::entries());
    entries.extend(entries_gpu_164::entries());
    entries.extend(entries_gpu_165::entries());
    entries.extend(entries_gpu_166::entries());
    entries.extend(entries_gpu_167::entries());
    entries.extend(entries_gpu_168::entries());
    entries.extend(entries_gpu_169::entries());
    entries.extend(entries_gpu_170::entries());
    entries.extend(entries_gpu_171::entries());
    entries.extend(entries_gpu_172::entries());
    entries.extend(entries_gpu_173::entries());
    entries.extend(entries_gpu_174::entries());
    entries.extend(entries_gpu_175::entries());
    entries.extend(entries_gpu_176::entries());
    entries.extend(entries_gpu_177::entries());
    entries.extend(entries_gpu_178::entries());
    entries.extend(entries_gpu_179::entries());
    entries.extend(entries_gpu_180::entries());
    entries.extend(entries_gpu_181::entries());
    entries.extend(entries_gpu_182::entries());
    entries.extend(entries_gpu_183::entries());
    entries.extend(entries_gpu_184::entries());
    entries.extend(entries_gpu_185::entries());
    entries.extend(entries_gpu_186::entries());
    entries.extend(entries_gpu_187::entries());
    entries.extend(entries_gpu_188::entries());
    entries.extend(entries_gpu_189::entries());
    entries.extend(entries_gpu_190::entries());
    entries.extend(entries_gpu_191::entries());
    entries.extend(entries_gpu_192::entries());
    entries.extend(entries_gpu_193::entries());
    entries.extend(entries_gpu_194::entries());
    entries.extend(entries_gpu_195::entries());
    entries.extend(entries_gpu_196::entries());
    entries.extend(entries_gpu_197::entries());
    entries.extend(entries_gpu_198::entries());
    entries.extend(entries_gpu_199::entries());
    entries.extend(entries_gpu_200::entries());
    entries.extend(entries_gpu_201::entries());
    entries.extend(entries_gpu_202::entries());
    entries.extend(entries_gpu_203::entries());
    entries.extend(entries_gpu_204::entries());
    entries.extend(entries_gpu_205::entries());
    entries.extend(entries_gpu_206::entries());
    entries.extend(entries_gpu_207::entries());
    entries.extend(entries_gpu_208::entries());
    entries.extend(entries_gpu_209::entries());
    entries.extend(entries_gpu_210::entries());
    entries.extend(entries_gpu_211::entries());
    entries.extend(entries_gpu_212::entries());
    entries.extend(entries_gpu_213::entries());
    entries.extend(entries_gpu_214::entries());
    entries.extend(entries_gpu_215::entries());
    entries.extend(entries_gpu_216::entries());
    entries.extend(entries_gpu_217::entries());
    entries.extend(entries_gpu_218::entries());
    entries.extend(entries_gpu_219::entries());
    entries.extend(entries_gpu_220::entries());
    entries.extend(entries_gpu_221::entries());
    entries.extend(entries_gpu_222::entries());
    entries.extend(entries_gpu_223::entries());
    entries.extend(entries_gpu_224::entries());
    // Batch 608 (Plan 601 / Research 606): entries_gpu_225 joins AT
    // LANDING (the mlx PR #5214 fused SDPA backward transcription — the
    // band-geometry rule; the discipline holding).
    entries.extend(entries_gpu_225::entries());
    // Batch 610 (Plan 594 / Research 600): entries_gpu_226 joins AT
    // LANDING (the softspace-local-ai mining batch — the D4 dual-shell
    // lattice KV pack; the discipline holding).
    entries.extend(entries_gpu_226::entries());
    // Batch 615 (Plan 590 / Research 596): the DoSA++ indexer batch.
    entries.extend(entries_gpu_227::entries());
    // Batch 623 (Plan 616 / Research 620): the permalloy kernel half.
    entries.extend(entries_gpu_228::entries());
    // Batch 615 (Plan 615 / Research 619): the JACCL host-orchestration
    // kernel half — the cut-through buffer-identity rule.
    entries.extend(entries_gpu_229::entries());
    entries.extend(entries_gpu_230::entries());
    // Batch 627 (Plan 635 T3 / Research 639): the xirtus tranche-B kernel
    // half — the meta-byte pack, the watermark cursor, the version split,
    // the LEANS invalidation, the colour-wave schedule.
    entries.extend(entries_gpu_231::entries());
    // Batch 633 (Plan 635 T6 pool clause / Research 639 wave-2): the pool
    // remainder kernel half — the cluster-anchored scatter tile + the
    // staged batch gather.
    entries.extend(entries_gpu_232::entries());
    entries.extend(entries_gpu_233::entries());
    entries.extend(entries_gpu_234::entries());
    entries.extend(entries_gpu_235::entries());
    entries.extend(entries_gpu_236::entries());
    entries.extend(entries_gpu_37::entries());
    entries.extend(entries_gpu_36::entries());
    entries.extend(entries_gpu_01::entries());
    entries.extend(entries_gpu_02::entries());
    entries.extend(entries_gpu_03::entries());
    entries.extend(entries_gpu_04::entries());
    entries.extend(entries_gpu_05::entries());
    entries.extend(entries_gpu_06::entries());
    entries.extend(entries_gpu_07::entries());
    entries.extend(entries_gpu_08::entries());
    entries.extend(entries_gpu_09::entries());
    entries.extend(entries_gpu_10::entries());
    entries.extend(entries_gpu_11::entries());
    entries.extend(entries_gpu_12::entries());
    entries.extend(entries_gpu_13::entries());
    entries.extend(entries_gpu_14::entries());
    entries.extend(entries_gpu_15::entries());
    entries.extend(entries_gpu_16::entries());
    entries.extend(entries_gpu_17::entries());
    entries.extend(entries_gpu_18::entries());
    entries.extend(entries_gpu_19::entries());
    entries.extend(entries_gpu_20::entries());
    entries.extend(entries_gpu_21::entries());
    entries.extend(entries_gpu_22::entries());
    entries.extend(entries_gpu_23::entries());
    entries.extend(entries_gpu_24::entries());
    entries.extend(entries_gpu_25::entries());
    entries.extend(entries_gpu_26::entries());
    entries.extend(entries_gpu_27::entries());
    entries.extend(entries_gpu_28::entries());
    entries.extend(entries_gpu_29::entries());
    entries.extend(entries_gpu_30::entries());
    entries.extend(entries_gpu_31::entries());
    entries.extend(entries_gpu_32::entries());
    entries.extend(entries_gpu_33::entries());
    entries.extend(entries_gpu_34::entries());
    entries.extend(entries_gpu_35::entries());
    Corpus::new(entries)
}

/// The category → `rule_ids` mapping — the corpus wiring for [`super::router::KernelExpertRouter`].
///
/// One entry per [`KernelCategory`] (15 total). Each entry carries the category's
/// display name + the static list of `rule_ids` that belong to it. This is the
/// **router→corpus link**: given a routed expert index, a heal pipeline can look
/// up the category + its `rule_ids` without scanning the full corpus.
///
/// # Plan 003 invariants (enforced by tests)
///
/// - **Exhaustive:** every `rule_id` in the 878-rule corpus appears in exactly one
///   category (no orphan rules, no duplicate appearances; re-pinned 878 at Batch
///   249 slice 3 — the B+ remainder (+15: A +1, B +2, D +2, E +3, F +1, K +1,
///   L +1, N +4) + 9 count-neutral delta riders on existing hosts (one honest
///   NO-FACE: row-independent-pass-block-bounded-scratch — no delta commit
///   genuinely matched); was 863 at Batch
///   249 slice 2 — the `TensorFold` drift-pool own-rule set; was 848 at Batch
///   246 (+1 L — the prism fork shard-alignment law, #363); 847 at Batch
///   242 — the mlx-serve GDN/QSA pack (+7 A, +3 B, +9 D, +2 E, +1 K, +1 L, +8 N:
///   ddalcu/mlx-serve @ 1015f785, MIT, 2026-10-14 — the Zig GDN/QSA serving engine
///   for Apple Silicon with embedded MSL kernels; 31 own rules across three slices
///   (97 GDN/QSA/RHT core, 98 quant matmul + packs, 99 attention + oracles); the GOAT
///   is masked-in-place-field-prescale-other-operand — portable CPU-exact novel
///   numerics (mask a packed field in place, pre-scale the OTHER operand by 2^-shift
///   via the f32 bit pattern; the 6-bit straddle exception stated in-source); landed
///   ABOVE the 12-16 estimate per the yield ledger — the sources were richer than
///   the ~50% falsification factor predicted (2 killed/folded of 33 candidates),
///   disclosed per the lithos precedent); re-pinned 816 at Batch
///   240 — the P67–P70 conversion (+1 E, +1 A, +1 B: the subgroup tail-lane
///   clamp law, the pad row-classification interior-memcpy law, the f16 upcast
///   at foreign-graph translation — llama.cpp #30421 + #30526 + #29200, MIT;
///   the fourth staged lead P70 #27703 stayed watch-only, no Rust-side host);
///   was 813 at Batch
///   234 — the llama.cpp #29353 GDN-MMA chunked-prefill pack (+2 G, +1 N, +1 D,
///   +1 A, +1 E: register-resident scan state, bf16 residual-pair 3-mma,
///   in-register triangular inverse, occupancy-keyed value-split ladder,
///   union smem scratch, warp-split overlap + cross-chunk prefetch); was 806 at
///   Batch 232 — the warm background pass quiet-hold yield-chunking cut-invariance
///   law (`TensorFold` c724dd9d); was 804 at Batch
///   231 — the host-pointer-buffer foreign-range pinning law; was 803 at Batch
///   227, 801 at Batch 225, 773 at Batch 207).
/// - **Order-stable:** categories appear in enum-discriminant order (A=0 … O=14).
/// - **Count-stable:** the per-category counts are pinned by tests.
///
/// See [Plan 003](../../../.plans/003_kernel_opt_router_corpus_wiring.md) for the
/// design rationale (one expert per category, not one per rule).
pub const KERNEL_CATEGORIES: [(KernelCategory, &str, &[&str]); 15] = [
    // Batch 525 +3 (Plan 501, the 12-14c staged pool REMAINDER): l2-policy-fractional-constructors-cache-hint-load (the createpolicy.fractional evict_first/evict_last sm_80+ constructor pair — the 1.0 fraction operand mandatory, 0 the typed no-policy on older arch — + the 16-byte ld.global.L2::cache_hint.v4.u32 load; tensorfold 4cec39c, Apache-2.0) + kv-ring-growth-slack-with-branch-floor-and-scoped-retry (quarter-slack 1024-stepped KV ring growth capped at max_context, EXACT below the kernels >= 16/> = 32 branch floors, memoryRefusal-scoped exact retry, reserve-before-copy, atomic swap; tensorfold e7ab295, Apache-2.0) + upload-stage-reuse-after-completion (the metal_stages pool reuses a stage only after its command buffer reports completed-or-error — reader retained until then — zero-on-first-bytes, ONE combined 64-stage cap over free+waiting (per-list caps hit 128), free-then-oldest eviction, prompt-sized stages bypass; tensorfold a2c1fa4, Apache-2.0)
    // A: Memory access patterns (260 rules [Batch 633 +1 (Plan 635 T6 pool clause / Research 639 wave-2, the pool remainder): cluster-anchored-scatter-tile-fits-fallback (the workgroup scatter tile — the overlapping-writers generalization of the writer-scope law, the median-element anchor, the fits-tile admission routing with the straight-to-global fallback, the one drain; neptune b58d15ae MPL-2.0); prior Batch 627 +2 (Plan 635 T3 / Research 639, the xirtus tranche-B kernel half): hetero-leaf-tag-meta-byte-packing (the per-slot meta-byte KIND-SELECTOR pack — bit 7 the proven-spare selector, bits 6..5 the 2-bit tag, bits 4..0 the local offset, the node stays 80 bytes; Foreplay 2df00741a6de MPL-2.0) + per-reader-tile-watermark-cursor (the per-reader TILE-WATERMARK CURSOR — one cursor per reader, take-and-advance fetch, per-tile stamps, thresholded differs, rows upload-ready; Foreplay ground map, same pin); prior Batch 626 +1 (Plan 613 / Research 617, the refract delta batch): file-backed-mmap-gpu-wrap-headroom-admission-fallback (the file-backed mmap GPU-wrap ADMISSION ladder — page-aligned PRIVATE+WRITE mmap, zero-copy allocSharedNoCopy wrap with per-span catch-null fallback, the flip legality file-backed-specific, the 80% working-set headroom bound carried as a disclosed ADMIT gate never a holding claim, entries_119's GB10 ATS stall the measured anti-regime; refract 710fa4f3 Apache-2.0); prior Batch 624 +1 (Plan 615 / Research 619, the mlx #5229+#5217 JACCL host-orchestration batch): cut-through-hop-reduces-inplace-and-forwards-recv-buffer-zero-copy (the buffer-IDENTITY law — an intermediate hop reduces IN PLACE into its recv buffer and forwards THAT buffer zero-copy; the dual-PD registration the enabling fact; the ring-order numerics rider, never bit-identity across topologies); prior Batch 558 +1 (Plan 572 / Research 578, the coldwave engine transcription): gpu-compaction-preserves-order-prefix-scan-not-atomic-append (the order-preserving GPU compaction law — where the compaction consumer depends on element ORDER, writes go through a per-block Hillis-Steele inclusive prefix scan + stable select, never an atomic append whose slot is claimed in completion order; the source header verbatim: 'no atomic append may reorder coplanar surfaces or alpha'; the two-regime pair with gpu_12's self-addressing scatter + the gpu_10 sort / gpu_18 scan-builder compose cites, all adjudicated in-rule; Coldwave-Engine/coldwave @ 3b7ef0aeff2dcfa2c81be47e9258709f6439642f, Coldwave License transcription-only); prior Batch 553 +1 (Research 556): imported-host-memory-per-word-visibility-contract (the host-import seat — host memory the host stores to while kernels read it in place, the per-word visibility contract published with its Release/sync_system recipe, read-only enforced at every device seam, the per-backend capability matrix, and the release lifecycle that never blocks the allocation retry; cubecl afd818fe+054fef1+14757234+13da0196+105c7f2c+70bd6022, MIT OR Apache-2.0)]; prior Batch 534 +1 (Plan 530 / Research 530): guarded-tail-bank-repurposes-activation-stage]; Batch 541 +3 (Plan 540 / Research 540, the Lachesis PTX-semantics batch): proxy-fence-before-arrive-makes-arrive-mean-done (the in-line-vs-done arrive-semantics law — the TMA does not join the SM's line; fence.proxy.async before the arrive makes it mean done; the ~1-in-10 stale-word figure author-reported B300, never a bar) + release-scope-must-include-receiver-thread (the scope-inclusion law — K4 folded as the model-reading row; the 96%/44% figures author-reported) + copy-signal-carries-only-the-copy (the carrier law — S:45128–45150 the commit tracks the PRIOR ASYNC ops, never the issuer's generic writes; the 48% figure author-reported); prior Batch 538 +1 (Plan 538 / Research 538): draft-pass-sparse-tiles-from-verify-toplogits (the verify-guided sparse draft — sink + verify-scored top tiles + recent window, device-length compacted list); prior Batch 503 slice 2 +1 (Plan 481 / Research 509): tile-relative-quantised-instance-records (the SmartImposter 8-byte world-static record layout + tile info sidecar); prior [Batch 529 +1: kv-address-range-partition-slab-resident-grid (Plan 526, the mlx-serve PR-1692 delta — the partition-AXIS-choice law: the slice boundary is the KV ADDRESS RANGE at the measured ≥32K per-head working-set threshold, the grid ordered group→slice so one group's slices share the slab; gpu_86's two-knob structure + gpu_185's permutation are the compose cites) prior: Batch 526 +1: verify-window-state-single-read-register-resident (Plan 522) prior: Batch 525 header drift disclosure: the header sat at 234 while this batch lands +3 — repaired to measured truth 237 here]; [Batch 518 +1 (Plan 494): broadcast-operand-index-derivation-matches-its-extent (the broadcast-index consistency law — two readers of a shared possibly-broadcast operand derive addresses with the SAME rule keyed on the operand's OWN extent; llamacpp 499cfcc #34597, MIT); HEADER DRIFT REPAIR, disclosed: this header sat at 230 while the measured truth before this batch was 233 (the B511-era +3 landed without its header bump) — repaired to measured truth here, + this batch's +1 = 234; the pre-batch drift disclosure: the header sat at 226 while the measured truth was 227 before this batch — the B310-era pin-drift class, repaired to measured truth here] Batch 507 +1 (Plan 485, the 12-13c delta-sweep staged rows): fail-closed-page-pool-tlb-flush-before-remap (the HIP VMM page-pool flush-gate + ownership-whole cluster — after any unmap or a failed map/clear NO page maps anywhere until a flush succeeds (typed KvFlush, pool-global), the flush aid held from creation and charged to admission, map/clear split with unmap-on-clear-failure, real-failure retain-and-quarantine; ashhart/tensorfold @ a34917a6+729eaf33+af82774f, Apache-2.0, NotBenchable-by-platform); Batch 501 +2 (Plan 479 / Research 507, the webgpu-virtual-mesh WGSL slice): pre-cached-stage-input-headers-at-cull (the stage-0 header prefetch law — the stage that touches the pool FIRST copies each survivor's bitstream header words into the flat visible-list record so downstream stages never re-fetch, the headers-vs-payload boundary explicit) + hot-cold-split-meta-single-buffer (the intra-buffer field-layout law — hot 24B records ahead of cold 56B records INSIDE ONE storage buffer, the early-exit path streams 3.3x fewer L2 lines); prior Batch 499 +1: wide-load-weight-only-projection (the tensorfold ec584914+ab441877+035a78e7 wide-load law — byte-granular per-lane loads re-express the SAME arithmetic over quad vector word loads, the fold tree remapped bit-identically, Plan 476); prior Batch 494 +2: gather-operand-vectorized-along-contraction-refused-by-name (the cubecl 17c297434 #2140 memory-gather leaf vectorization law — one vector read serves consecutive contracted steps, the anchor-once-advance-by-add row-run lattice, the typed LhsVectorNotServed misfit battery) + warp-shuffle-group-max-fused-activation-quant-no-cross-warp-sync (the vllm c2a6042014 #65791 fused activation-quant law — the group max folds by width-bounded warp shuffles over the lanes that own the group, no shared memory or __syncthreads, invalid lanes zero-fill and still participate, the measured 3072-group floor arms the vectorized form); Plan 472; prior Batch 427 +1: pad-rows-duplicate-last-real-row-mask-state-writers (the union-neutral duplicate-pad law — rows past R are COPIES of the last real row so the MoE expert union is unchanged while they compute its values, every state writer masked at rows >= in->rows; Picom-code/pico-dgx-ds4 @ 922dddb1, Plan 420 / Research 454, NotBenchable-by-domain); Batch 425 +2: proxy-causality-fence-elision (the two-regime proxy-fence law — the fence is the missing link of a chain: TMA→mbarrier-release→acquire→same-thread-same-proxy MMA is causally ordered transitively and the fences are dead weight, 20-30 TFLOPs on the blockscaled GEMM, the in-source commented fence + law verbatim at the pin; + the tcgen05.cp/MMA same-thread merge instance, the mxfp8 kernel's shipped shape; compose vs the B272 mirror-fence rider both directions) + tmem-buffering-regime-pingpong-vs-double-accumulate (the size-keyed tensor-memory buffering law — slot ping-pong <~2048³, shared-A double accumulation +~100 TFLOPs at large, the crossover shape-reported never pinned, zero tmem owners before); Plan 419 / Research 453, the TK 2.0 distill, ALL NotBenchable-by-platform); [Batch 421 +2 REPAIR: this header sat at 213 while the measured truth before this batch was 214 — the B310-era pin-drift class, repaired + this batch's +1 = 215 here]; Batch 404 +1: slice-operand-to-window-before-kernel (the mlx #4927 decode operand reduction, Plan 403 / Research 438 — slice the KV to the window before the kernel, kernel untouched, home-validated in gemma4_cubecl); [HEADER DRIFT REPAIR, disclosed: this header sat at 209 through B402's verify-window join AND two earlier untraced +1s — the slice's measured truth was 212 before this batch; repaired to measured truth here, the B310-era pin-drift precedent]); Batch 402 +1: verify-window-weight-load-amortization-exact (the mlxfast-27b W4 verify-window load-sharing law with the exactness contract, Plan 402 / Research 437); Batch 400 +1: version-snapshot-reader-before-next-publisher (the mvm 60c42deb transcription, Plan 400 / Research 435 — the exact-N snapshot-isolation edge: reader → publisher-of-N+1, three compile-time refusals)); Batch 335 +1: whole-matrix-unpack-pass-rows-per-tile-gate (the mxfp4-int8-m5 3d060c6 cross-grid unpack-amortization gate — the whole-matrix INT8 unpack pass 1.36-1.51x FP16 vs the in-K-loop tile unpack 0.39-0.55x, the in-source auto gate two-pass once R // E >= 256, both arms implemented in-source, Plan 344 / Research 373); Batch 323 +2: simdgroup-fragment-whole-store-generation-keyed (the TensorFold 0afc366c+bfb0f5a2 #1590 Metal fragment store law — element-by-element thread_elements stores crawl on M1-class (0.04 TFLOPS, 62-78x lost), the lane pair stored WHOLE through a vec reinterpret bit-identical, admission PER GPU GENERATION 13/14 with the M3-class regression the deliberate else branch) + stream-through-load-no-l1-allocate-once-read (the TensorFold acb21860 #1534 EXL3 L1 policy law — the once-read trellis stream loads ld.global.nc.L1::no_allocate bit-identical cache-policy-only, L1 allocation keyed on REUSE never read-only-ness, the prefill revisited tiles keep __ldg); Batch 322 +1: checkpoint-boot-staged-upload-bounded-bytes (the TensorFold 7fce15ce #1643 boot-upload law — a whole-image H2D upload that can exceed the source-custody budget copies through a REUSABLE 64 MiB host stage, the device destination ONE allocation with addresses unchanged, the failure contracts + custody retained on a later-chunk failure); Batch 320 +1: immutable-operand-device-resident-per-buffer-type (the llama.cpp fb59972 H2D-immutable placement quadrant — device-resident beside the consumer per buffer type, weights usage class, init once); Batch 317 +1: ring-scan-grouped-load-ahead-wrap-step-same-fold-order (the TensorFold 6428050c MTP ring-scan law — the grouped scalar load-ahead on a ring scan, eight-slot uint4 register groups via __ldg with the next group in flight, the wrap-step replacing the per-slot 64-bit modulo, and the same-terms-same-order bit-identity contract, Plan 317); the header sat at measured truth 201 (repaired at Batch 307 — the Research-353-flagged drift class); Batch 307 +1: write-coverage-proven-uninitialized-alloc (the vllm fa1cf1d #64419 + 9c7e8ff #64345 zero-fill elision law — skip the fill only under an enumerated write-coverage proof: enumerate the coverage, name the never-written region, classify its readers or pin the producer ordering; the FLA replay-zeros pole and the gpu_138 write-every-output complement bind the opposite duties), Plan 312); Batch 303 +1: golden-ratio-decode-tile-phase-spread (the splash cabbad27 golden-ratio walk — decode tiles stagger their start steps so first-touch DRAM latency hides across tiles; the source names the lockstep anti-regime itself), Plan 308 / Research 345); Batch 302 +2: stage-copy-preserves-fetch-unit-order-swizzle-at-read (the TensorFold d59a895 sector-order law) + capacity-widening-priced-by-shared-allocation-layout (the 15af3c0+c8084c4 reservation gate), Plan 307 / Research 344); Batch 299 +2: table-reached-buffers-declare-residency (the TensorFold 893c8d7b Metal residency law — a table-indirect buffer is not resident unless declared) + stage-fill-shared-physical-axis-reads-through-projection (the cubecl 50041a2 #1940 partition-projection fill), Plan 304 / Research 342); Batch 276 +1: host-context-mirror-fenced-drain-avoidance (the mlxfast-qwen38-125b-a6b-engine @ 59160bd pair, Plan 280 / Research 314); Batch 273 +1: fewrow-mma-fragment-matvec-silicon-tiered-dispatch (the mlx @ c6abf0db #4712 few-row mma-fragment lead — one weight block read once, dequantized in registers, applied to all 6..16 rows through the mma-fragment grid; per-silicon three-tier dispatch; +2 count-neutral rider faces on gpu_117 + gpu_01, mlx @ bff10220 #4682; Plan 277 / Research 310); Batch 268 +1: mma-lane-map-whole-run-vector-loads-split-accumulator-chains (the splash wave — an MMA B-operand lane map re-indexed so each lane's operands are whole contiguous 8-input runs, weights load a step ahead, even/odd MMAs accumulate into separate fp32 chains; a lane-map change moves the split optimum — re-measure it, 16→8); Batch 261 +1: prefill-batch-pool-f16-conversion-sized-by-actual-length (PrismML 25f68a4 #330 -- the FA prefill f16 pool-conversion route: prefill-sized batches (>8 queries) convert a quantized K/V cache of at most N cells to f16 in POOL memory sized by the ACTUAL KV length, decode keeps the in-place quantized read, nothing is reserved at load); Batch 259 +1: tile-history-packed-in-place-register-window-conv-scan (uzu e744e7c -- the conv stage packs each tile's 3 previous rows into O(tiles) scratch and the scan runs the 16 tiles IN PLACE with a register window, no padded history buffer; 460->47 us @T=1024); Batch 257 +1: verify-row-tiles-share-loaded-weight-panel (4d1a3f15 — 32 GB10 verify rows share ONE loaded affine-4 weight panel; the panel is loaded once and tiled across the rows, never per-row); Batch 256 +1: expert-prompt-row-batch-amortizes-weight-pool-stream (7bcab59f — the weight-STREAM amortization over ROW BATCH, the first owner of the axis the corpus explicitly dropped as not-a-rule); Batch 251 +5: the Yukon conversion, Research 284 — lane-permuted-column-reduce-same-butterfly-tree-bit-identity (the L8 arm permutes the lane→row map so the same fold tree runs 40→6 shuffles/token BIT-IDENTICAL, the lazy-rollback checksum depends on it) + per-request-dirty-range-clear-graph-capture-sticky-marks (row-granularity dirty-prefix clear + the stream-capture STICKY mark set no clear resets) + verify-ubatch-full-prestage-lane-token-gate-broadcast (verify-band 8–16 tokens stage ALL inputs once, gate activation distributed + __shfl_sync broadcast — each transcendental evaluated exactly once) + j16-warp-fragment-direct-no-smem-tile (at J=16 an smem tile buys no reuse a register fragment lacks — the anti-pole of the dequant-once staging family) + mbarrier-staged-in-structural-padding (the stream-K arm's two mbarriers live in stride-alignment padding bytes at zero smem cost); Batch 249 slice 3 +1: paced-load-room-counts-free-plus-reclaimable (779c38cc — the intake gauge: room = free + reclaimable-without-writeback, bounded wait, loud refusal, pool fail-fast; the 70% residency bound stays a separate decision); Batch 249 slice 2 +3: the TensorFold own-rule set —
    // slot-keeping-scan-runs-in-place-publish-only-what-moved (the ownership-predicate alias + publish-what-moved split, #711) +
    // kept-state-copies-what-prompt-needs-not-window (the consumer-horizon state copy + the spare-pool arm, cuda_reuse) +
    // residency-hold-gated-ram-fraction-not-working-set (wired buffers are SYSTEM load: the bound is a RAM fraction, the working-set proxy measured-reverted); Batch 242 +7: the mlx-serve pack — resource-limit-first-dispatch-probe-decline-latch + read-amplify-vs-sync-row-ceiling-admission + gqa-shared-channel-block-write-once-owner + joined-projection-in-place-stride-consumption + gqa-reshape-q-down-never-expand-packed-kv + row-bucket-threadgroup-staging-budget-decline + quad-lane-line-load-shuffle-word-exchange-ring; Batch 240 +1: the pad row-classification interior-memcpy law (llama.cpp #30526 — the pad op classifies ROWS: interior+contig rows are memset+memcpy+memset, boundary rows one whole-row memset, row-major threading); Batch 231 +1: the host-pointer-buffer foreign-range pinning law (llama.cpp #30405 — a buffer from a host pointer pins everything it wraps; subtract the foreign ranges, one buffer per disjoint owned range); Batch 227 +1: the
    // coop-tensor per-chip-family layout contract (lithos-metal #35 —
    // measure the slot map with coop_layout, port the layout, never
    // inherit it); Batch 223 +3: the coherence
    // scope by write set (lithos-metal — ordinary loads on the provably
    // immutable class keeps the weight-cache path), the attention two-knob
    // + shared partial workspace (16 copies x 96 KB = 12 GB @ 128K), and
    // the derived-pack immutable-original content-addressed atomic publish;
    // Batch 199 +2: the drafter
    // context ring (the CONTEXT ring, window+block+tile bounded) + the
    // row-independent pass block-bounded scratch (the TensorFold kernel
    // half); Batch 198 +1: the weight-decode
    // amortized across output columns (the column-axis register amortization
    // beside the staging amortizations); Batch 197 +1: the GQA zero-stride batch broadcast (the family's stride-0 member beside B182's row-fold); Batch 194 +4: the decode sidecar ring write, the l1-resident address-identity rewind, the SF sidecar own-granularity, the in-order credit collapse; was 148; Batch 188 +2: the\n    // low-bit warp-run load + the register prefetch-ring cutoff;
    // pair -- evict-last producer stores + dead-line discard;
    // Batch 180 +1: the planar-transposed activation plane layout;
    // Batch 181 +0; Batch 182 +2: the GQA repeat-fold tile-fill + the
    // verify-window prework reorder; Batch 186 +6: the ggml-cpu tiled
    // mul_mat family -- dequant-once staging, VNNI stage transpose,
    // plan-time thread slots, narrow L1 panels, jit band repack,
    // zero-pad ragged tails; Batch 187 +1: the j-major accumulator
    // buffer + the 16x8 register-transpose writeback)
    (
        KernelCategory::MemoryAccess,
        "A: memory access patterns",
        // Batch 601 (Plan 595 / Research 601, the omlx v0.8.9 delta):
        // group-chunk-layer-sweep-amortizes-streamed-weight-loads — the
        // chunk-group weight-load amortization law: hold the K chunk
        // activation states, sweep streamed layers LAYER-MAJOR over the
        // group ('Run consecutive chunks, each layer on all of them
        // before the next layer'), so each streamed layer's weights move
        // once per group instead of once per chunk; the group width is
        // derived from measured per-token activation growth against the
        // stage budget (`job.group = fits`), never a constant; output
        // bit-identical by construction (the schedule moved, not the ops);
        // NotBenchable-by-domain (streamed-prefill wall clock), fixture =
        // move-count amortization G1.
        &[
            // Batch 648 +1 (Plan 668 / Research 663, the phase-attn
            // transcription): the pre-RoPE carrier-mean gauge — exact
            // unwind, stationary carrier, residual quantized (phase-attn
            // d9477e7c).
            "pre-rope-carrier-mean-gauge",
            // Batch 647 +1 (Plan 666 / Research 662, the leads-1230 kernel
            // slice): the fragment-load sink — each multi-reader fragment load
            // moves down its block to its first product under the
            // alias/effects/barrier guards, unrolled-walk gated (cubecl
            // 56c1012c5 #2639).
            "matrix-load-sink-to-first-product",
            // Batch 633 +1 (Plan 635 T6 pool clause / Research 639 wave-2, the
            // pool remainder): the workgroup scatter tile — the median anchor
            // + fits-tile admission + the one drain (neptune flip.rs).
            "cluster-anchored-scatter-tile-fits-fallback",
            // Batch 627 +2 (Plan 635 T3 / Research 639, the xirtus tranche-B
            // kernel half): the meta-byte kind-selector pack (bit 7 proven
            // spare by the legacy count range; the node stays 80 bytes) and
            // the per-reader tile-watermark cursor (take-and-advance fetch,
            // thresholded differs, rows ready for write_buffer).
            "hetero-leaf-tag-meta-byte-packing",
            "per-reader-tile-watermark-cursor",
            // Batch 626 +1 (Plan 613 / Research 617, the refract delta batch): the
            // file-backed mmap GPU-wrap admission ladder — zero-copy wrap with a
            // graceful per-span fallback; the legality is file-backed-specific.
            "file-backed-mmap-gpu-wrap-headroom-admission-fallback",
            // Batch 624 +1 (Plan 615 / Research 619, the JACCL batch): the
            // buffer-identity law — an intermediate hop reduces in place into
            // its recv buffer and forwards THAT buffer zero-copy (dual-PD
            // registration the enabling fact; ring-order numerics rider).
            "cut-through-hop-reduces-inplace-and-forwards-recv-buffer-zero-copy",
            // Batch 602 (Plan 596 / Research 580, the Locals v0.2.2 delta-revisit):
            // admission-bills-per-request-fixed-state-not-just-kv — the fixed-state
            // admission bill; kv-preallocated-to-target-stops-transient-double-cache —
            // the per-layer KV pre-growth; prefill-chunk-width-shrinks-as-score-buffer-grows
            // — the score-budgeted width ladder; prompt-pass-eval-cadence-bounds-transient-
            // when-headroom-short — the eval-cadence transient bound (the new-at-tip
            // surface: READ_WAIT + block-boundary async + the PLE gate slice).
            "prompt-pass-eval-cadence-bounds-transient-when-headroom-short",
            "prefill-chunk-width-shrinks-as-score-buffer-grows",
            "kv-preallocated-to-target-stops-transient-double-cache",
            "admission-bills-per-request-fixed-state-not-just-kv",
            "group-chunk-layer-sweep-amortizes-streamed-weight-loads",
            // Batch 598 (Plan 592 / Research 598, the anemll qwen4-35B batch):
            // va-boundary-guard-band-buffer-placement — the 2 GiB VA-boundary
            // guard-band law: Apple7 MPSMatrixMultiplication silently corrupts
            // (NaNs) when any input/output MTLBuffer crosses or nears a 2 GiB
            // GPU VA boundary; the guard tests (a0>>31)!=(a1>>31) (crossing
            // span), masks 0x7fffffff, refuses hi > 0x80000000 − kGuard with
            // kGuard = 32 MiB, applies ONLY to buffers len < 512 MiB (larger
            // spans disclosed unguarded), the !TARGET_OS_IPHONE realloc loop
            // capped at 16 tries; silent-wrong class, NotBenchable (correctness
            // at vendor-driver VA layout), fixture = placement-refusal G1.
            "va-boundary-guard-band-buffer-placement",
            // Batch 558 (Plan 572 / Research 578): the coldwave engine
            // transcription — order-preserving compaction (the prefix-scan
            // + stable-select law; the atomic-append pole gpu_12 the
            // two-regime pair, adjudicated in-rule).
            "gpu-compaction-preserves-order-prefix-scan-not-atomic-append",
            // Batch 553 (Research 556): the host-import seat — the per-word
            // visibility contract, read-only at every device seam, the
            // per-backend capability matrix, the release lifecycle off the
            // retry path (cubecl afd818fe + the five family commits).
            "imported-host-memory-per-word-visibility-contract",
            "guarded-tail-bank-repurposes-activation-stage", // Batch 534 (Plan 530 / Research 530) — the TensorFold 1.4.3 Metal guarded-bank survivor
            "tile-relative-quantised-instance-records", // Batch 503 slice 2 (Plan 481 / Research 509) — the SmartImposter record-encoding law: 8-byte tile-relative u64 instances (11-bit x/z + tile-carried height range + the 32-bit look word) over a per-tile info sidecar; the 4-byte extreme reconstructs height from the tile's 17x17 ground grid; the render-lane representation, never sync/authority
            "l2-policy-fractional-constructors-cache-hint-load",
            "kv-ring-growth-slack-with-branch-floor-and-scoped-retry",
            "upload-stage-reuse-after-completion",
            "verify-window-state-single-read-register-resident",
            // Batch 524 +1 (Plan 500, the 12-14c staged pool HEAD slice —
            // tensorfold e0a59e36e): the constant-pages no-rewrite law —
            // an append-only page pool replaces the wrapping constant ring:
            // a full page advances, never wraps; pages join residency
            // BEFORE any reader commits; recycle only at the idle point
            // (every committed reader completed); all-live refuses loud.
            "constant-pages-never-rewrite-live-bytes",
            // Batch 523 +1 (Plan 499, dunno patches/0054 — the physical-charge
            // ledger law): the usage counter charges cuMemCreate once,
            // mappings touch nothing, failed releases stay counted, shared
            // pages charge to the first holder and transfer as counted
            // orphan_bytes.
            "vmm-usage-counter-charges-physical-not-mappings",
            // Batch 500 +1 (Plan 477, tensorfold 08d044e4 #7556): the HIP
            // Flash-Next sparse_lanes LDS law — an operand shared by every
            // group/wave is NEVER staged per-group (the per-group copy
            // multiplies the scarce LDS budget by the group count); the
            // incumbent's qs[G][256] + staged V leave LDS, Q read
            // wave-uniform via scalar s_load_b128 pointers, V 2-way batched
            // direct from global, K staged in 64-dim chunks over
            // 8-byte-aligned uint2 stores, the launch-side 16-byte-
            // alignment admission, the per-bucket record contract re-pins
            // 5728/6288 (−78–80% LDS at 0-bit parity, source-reported).
            "pre-cached-stage-input-headers-at-cull", // Batch 501 (Plan 479 / Research 507) — the stage-0 header prefetch law
            "hot-cold-split-meta-single-buffer", // Batch 501 (Plan 479 / Research 507) — the intra-buffer hot/cold field-layout law
            "uniform-operand-never-staged-per-group",
            // Batch 485 +2 (Plan 464 / Research 498, the tensorfold kernel
            // quartet — slice B of the 11-13 delta-sweep pool): R3 the
            // unpadded skewed-row LDS tile (per-row-PAIR skew offsets
            // spread 8 readers over 8 bank groups at true row width —
            // 39,936 B / 230 VGPRs / 3 blocks-WGP, DEPTH-GATED at
            // skew_k = 8192, per-chip registry row, cost 9.5 DECLARED
            // not measured; tensorfold @ b15794d4) + R4 the scale/bias
            // pair-dedupe u16-index table (few-distinct-pair metadata
            // streams as a 16-bit index into a first-seen-order pair
            // table — 20→18 B/group, default-off, non-tensor-unit-only
            // arming, TooManyPairs typed disable, planted control;
            // tensorfold @ 7b9bd02e).
            "row-pair-skew-offset-unpadded-lds-bank-spread",
            "scale-bias-pair-dedupe-u16-index-table",
            // Batch 459 +1 (Plan 443, the 12-02 delta-sweep staged pool
            // slice A): the PDL/restrict mutual-exclusion law — an
            // exclusivity annotation on an inlined helper licenses the
            // hoist of its loads above the dependency wait as
            // non-coherent reads; empty exactly when (PDL && arch >=
            // Hopper), the compile-time gate IS the fixture;
            // ggml-org/llama.cpp @ 9e213cd, MIT.
            "restrict-derived-load-hoist-breaks-pdl-dependency-wait",
            // Batch 427 +1 (Plan 420 / Research 454, Picom-code/pico-dgx-ds4 @
            // 922dddb1, MIT): the duplicated-pad-rows law — a fixed-graph row
            // bucket fills rows past R with COPIES of the last real row (same
            // token/position/slot) so they add NO experts to the union while
            // computing its values; every state writer masks rows >= in->rows
            // (device value). Zero-pad is additive-neutral; a duplicated real
            // row is set-UNION-neutral — the atom zero-padding lacks.
            "pad-rows-duplicate-last-real-row-mask-state-writers",
            // Batch 493 +2 (Plan 472, the 11-13 kernel remainder slice):
            // Batch 499 +1 (Plan 476, tensorfold ec584914+ab441877+035a78e7): the
            // wide-load weight-only projection law — per-lane byte-granular loads
            // re-express the SAME arithmetic over quad word loads (4-lane quad owns
            // one weight group, 16/8/4-byte words per format, the fold tree remapped
            // xor 2/1 + in-register 4/2/1, group partials in group order — bit-
            // identity by construction), the env word-setting (scalar demote, junk
            // refused), rows 1..=4 keyed on the WHOLE projection's row count.
            "wide-load-weight-only-projection",
            // gather-operand-vectorized-along-contraction-refused-by-name (the
            // cubecl 17c297434 #2140 memory-gather leaf law — one vector read
            // serves consecutive contracted steps, anchor-once-advance-by-add
            // row runs, the typed LhsVectorNotServed misfit battery) +
            // warp-shuffle-group-max-fused-activation-quant-no-cross-warp-sync
            // (the vllm c2a6042014 #65791 law — the group max folds by
            // width-bounded warp shuffles, no shared memory or __syncthreads,
            // invalid lanes zero-fill and still participate, the measured
            // 3072-group floor arms the vectorized form; gpu_96 participation
            // + gpu_148/gpu_149 absmax families compose-cited).
            "gather-operand-vectorized-along-contraction-refused-by-name",
            "warp-shuffle-group-max-fused-activation-quant-no-cross-warp-sync",
            // Batch 425 +2 (Plan 419 / Research 453, the TK 2.0 distill,
            // HazyResearch/ThunderKittens @ 67845f5fa48d + the tk-2 post,
            // MIT, ALL NotBenchable-by-platform): R3 the two-regime
            // proxy-fence law (the fence is the missing link of a
            // causality chain; the marker chain elides, generic-store
            // inputs need it; the in-source commented fence + law
            // verbatim) + R4 the tensor-memory buffering regime
            // (slot ping-pong vs shared-A double accumulation,
            // size-keyed, zero tmem owners before).
            "proxy-causality-fence-elision",
            "tmem-buffering-regime-pingpong-vs-double-accumulate",
            // Batch 404 +1 (Plan 403 / Research 438, mlx #4927 @ 58d91ee8): the
            // decode operand reduction — the window makes the last W keys
            // derivable, so slice the KV operand before the kernel and keep
            // the kernel untouched (O(L)→O(W) reads, exact at one query);
            // HOME-VALIDATED (riir-infer-gpu gemma4_cubecl get_combined_kv_window
            // slices before upload); the stride-0 contiguity refusal rides as
            // the face on gpu_65's gqa-zero-stride-batch-broadcast.
            "slice-operand-to-window-before-kernel",
            // Batch 336 +1 (Plan 345 / Research 374): the repeat-axis
            // joint-coding arena law -- one arena row set per JOINT code,
            // aliased by the Tc engine slots through the existing
            // indirection; the Lc*D/c == L*D/G byte pin (loopvq 38d5eff3).
            "repeat-axis-aliased-index-arena",
            // Batch 335 +1 (Plan 344 / Research 373): the cross-grid
            // unpack-amortization gate — the whole-matrix INT8 unpack
            // pass vs the in-K-loop tile unpack, chosen by a MEASURED
            // rows-per-tile byte-accounting crossover (in-source auto
            // line: two-pass once R // E >= 256; both arms implemented
            // in-source; the nearest two-arm kin gpu_113 is cited
            // two-directionally).
            "whole-matrix-unpack-pass-rows-per-tile-gate",
            // Batch 529 +1 (Plan 526, the mlx-serve PR-1692 delta batch): the
            // partition-AXIS choice — the slice boundary is the KV ADDRESS
            // RANGE at the measured ≥32K per-head threshold, the grid ordered
            // group→slice so the concurrent threadgroups share one
            // SLC-resident slab; compose vs gpu_86 (the two-knob structure)
            // + gpu_185 (the bit-identical permutation).
            "kv-address-range-partition-slab-resident-grid",
            // Batch 323 +2 (Plan 323): the TensorFold Metal fragment store
            // cliff (element-by-element crawls on M1-class, whole vector
            // stores bit-identical, admission PER GPU GENERATION 13/14 —
            // the M3-class regression is why the else branch is deliberate)
            // + the EXL3 L1 policy law (a once-read stream loads
            // ld.global.nc.L1::no_allocate; L1 allocation is keyed on
            // REUSE, never read-only-ness alone — the prefill revisited
            // tiles keep __ldg).
            "simdgroup-fragment-whole-store-generation-keyed",
            "stream-through-load-no-l1-allocate-once-read",
            // Batch 322 +1 (Plan 322): the TensorFold boot-upload law — a
            // whole-image H2D upload copies through a REUSABLE 64 MiB host
            // stage, the device destination one allocation, addresses
            // unchanged, custody retained on a later-chunk failure.
            "checkpoint-boot-staged-upload-bounded-bytes",
            // Batch 320 +1 (Plan 320): the H2D-immutable placement quadrant —
            "immutable-operand-device-resident-per-buffer-type",
            // Batch 317 +1 (Plan 317): the TensorFold 6428050c MTP ring-scan
            // law — grouped scalar load-ahead on a ring scan (eight-slot
            // uint4 register groups via __ldg, the next group in flight),
            // the wrap-step replacing the per-slot 64-bit modulo
            // (non-pow2 widths kept), same-terms-same-order bit-identity
            // as the legality contract.
            "ring-scan-grouped-load-ahead-wrap-step-same-fold-order",
            // Batch 304 +4 (Plan 309 / Research 348): the kernel_opt delta pool —
            // the transposed-source row-tile walk + the merge-tile bounded
            // write domain (llama.cpp), the page-reuse fence behind reader
            // completion (vllm), the dual-bank scratch retention (TensorFold).
            "strided-source-row-tile-element-outer-walk",
            "merge-tile-whole-iteration-bounded-write-domain",
            "page-reuse-fenced-behind-reader-completion",
            // Batch 400 +1 (Plan 400 / Research 435): the mvm version-
            // coherence law — an `exact N` reader is ordered before the
            // NEXT publisher by a compiler-inserted edge (snapshot
            // isolation as a graph fact; three compile-time refusals:
            // stale, already-ordered, nothing-publishes).
            "version-snapshot-reader-before-next-publisher",
            "dual-bank-scratch-retention-per-round-class",
            // Batch 307 +1 (Plan 312): the vllm fa1cf1d #64419 + 9c7e8ff
            // #64345 zero-fill elision law — skip the fill only under an
            // enumerated write-coverage proof (coverage enumerated,
            // never-written region named, readers classified / producer
            // ordering pinned); the FLA replay-zeros pole and the
            // gpu_138 write-every-output complement bind the opposite
            // duties.
            "write-coverage-proven-uninitialized-alloc",
            // Batch 303 +1 (Plan 308 / Research 345): the splash golden-ratio
            // walk — decode tiles stagger their start steps so first-touch
            // DRAM latency hides across tiles (the lockstep anti-regime
            // named in the source itself).
            "golden-ratio-decode-tile-phase-spread",
            // Batch 299 +2 (Plan 304 / Research 342): the staged pool's
            // memory-access pair — the Metal residency declaration for
            // table-indirect buffers (TensorFold 893c8d7b) + the
            // projection-aware stage fill (cubecl 50041a2 #1940).
            "table-reached-buffers-declare-residency",
            "stage-fill-shared-physical-axis-reads-through-projection",
            // Batch 302 +2 (Plan 307 / Research 344): the stage-copy keeps the
            // fetch-unit (sector) order, the swizzle lives at the read
            // (TensorFold d59a895 — the cross-unit half of the gpu_41 252
            // rider's within-unit form); capacity widening prices its own
            // delta through the ONE shared allocation-layout source
            // (TensorFold 15af3c0 + c8084c4).
            "stage-copy-preserves-fetch-unit-order-swizzle-at-read",
            "capacity-widening-priced-by-shared-allocation-layout",
            // Batch 276 +1 (the qwen38 @ 59160bd pair, Plan 280 / Research 314):
            // the fenced host context mirror (B-).
            "host-context-mirror-fenced-drain-avoidance",
            // Batch 274 +1 (the uzu trellis family seed, Plan 278 / Research 312):
            // the reversed-LSB tape + aligned-word state decode + the buffer-tail
            // admission; 333c5f2 #1004.
            "trellis-reversed-lsb-tape-aligned-word-state-decode",
            // Batch 273 +1 (the mlx few-row mma-fragment lead, Plan 277 /
            // Research 310): one weight block read ONCE, dequantized in
            // registers, applied to all 6..16 rows through the mma-fragment
            // grid; per-silicon three-tier dispatch.
            "fewrow-mma-fragment-matvec-silicon-tiered-dispatch",
            // Batch 268 +1 (the splash release wave, Plan 273 / Research 305):
            // the MMA B-operand lane map re-indexed so each lane's operands are
            // whole contiguous 8-input runs + split fp32 accumulator chains.
            "mma-lane-map-whole-run-vector-loads-split-accumulator-chains",
            // Batch 256 +1 (the TensorFold `9ccf4727..d1018b31` +988-commit
            // campaign, Plan 260 / Research 291): the weight-STREAM
            // amortization over ROW BATCH — the first owner of the axis
            // the corpus explicitly dropped as not-a-rule (7bcab59f).
            "expert-prompt-row-batch-amortizes-weight-pool-stream",
            "verify-row-tiles-share-loaded-weight-panel",
            // Batch 402 +1 (the mlxfast-27b delta residue, 0c7c3923, Plan 402 / Research 437):
            // verify-window-weight-load-amortization-exact — the W4 verify-window
            // load-sharing law: positions share ONE weight read; each keeps its own
            // accumulator in the stock one-row QMV order (bit-identical columns — the
            // EXACTNESS contract is this rule's axis beside the panel/stream amortizations
            // above, which own the mechanism without the order discipline).
            "verify-window-weight-load-amortization-exact",
            // Batch 249 slice 3 +1 (TensorFold B+ remainder, `9ccf4727` window):
            // paced-load-room-counts-free-plus-reclaimable — the INTAKE gauge
            // (free + reclaimable-without-writeback, bounded wait, loud
            // refusal, pool fail-fast; 779c38cc) — composes with the
            // residency-hold bound below (a separate decision point).
            "paced-load-room-counts-free-plus-reclaimable",
            // Batch 249 slice 2 +3 (TensorFold own-rules, `9ccf4727` window):
            "slot-keeping-scan-runs-in-place-publish-only-what-moved",
            "kept-state-copies-what-prompt-needs-not-window",
            "residency-hold-gated-ram-fraction-not-working-set",
            "packed-code-cpasync-stage-per-use-prmt-decode",
            "ldmatrix-byte-subword-granularity-limit",
            "transposed-smem-stage-repairs-strided-epilogue",
            "per-block-scalar-slab-cpasync-stage",
            "smem-budget-single-buffer-refill-at-kill-points",
            "stream-invariant-operand-skips-staging-pipeline",
            "split-copy-issue-deposit-depth-uniform",
            "smem-pad-transport-gated",
            "ptxas-reschedules-load-order-wash",
            "ptxas-recoalesces-scalar-runs-wash",
            "companion-slab-ring-slot-sync",
            "software-swizzle-shift-row-stride",
            "tma-single-issuer-bulk-tile",
            "matvec-coalesce",
            "coalesced-row-read",
            "vectorized-pack-load",
            "grid-stride-loop",
            "gemm-tiling",
            "masked-boundary-load",
            "offload-cpu-bottleneck-to-gpu-kernel",
            "block-contiguous-weight-layout",
            "batch-pool-read-makes-serial-readahead-redundant",
            "dequant-once-per-k-tile-into-shared-memory",
            "hoist-group-invariant-scale-out-of-word-loop",
            "row-tile-amortize-input-load",
            "pin-lane-to-quant-sub-block-coalesce-byte-loads",
            "cooperative-block-wide-quantize-staging",
            "cross-runtime-raw-handle-extraction",
            "pool-buffer-aliasing-dedicated-output",
            "same-queue-implicit-ordering-no-sync",
            "per-dispatch-pointer-re-extraction",
            "dynamic-shared-memory-runtime-sized",
            "ternary-bit-plane-u64-as-2x-u32",
            "combined-kv-buffer-keys-then-values",
            "gqa-kv-head-sharing-bandwidth-reduction",
            "widen-index-multiply-to-64bit",
            "prebuilt-bind-groups-fixed-buffer-combos",
            "host-cache-immutable-device-weights",
            "defer-readback-until-after-submit",
            "persistent-zeros-source-encoder-copy-clear",
            "snapshot-transient-grad-for-deferred-download",
            "defer-readback-gated-by-live-output-size",
            "weight-handle-cache-keyed-by-allocation-identity",
            "sync-map-result-stack-cell",
            "staging-reuse-grow-only-map-prefix",
            "mapped-at-creation-init-upload",
            "caller-owned-split-scratch",
            "incremental-multi-part-hash-no-concat",
            "superset-sized-scratch-across-variants",
            "sigmoid-deriv-recovered-from-output",
            "needless-swap-temp-hoist-to-scratch",
            "scoped-init-at-consume-site",
            "derive-shape-from-payload-not-cached-field",
            "make-unmake-over-clone-per-candidate",
            "deterministic-tiling-projection-tables",
            "latent-encode-at-capture",
            "slot-offset-partial-buffer-write",
            "immutable-operand-upload-at-set-creation",
            "mirror-ring-store-sliding-window-contiguity",
            "preallocated-activation-slots-inplace-save",
            "smem-staging-gated-by-cross-thread-reuse",
            "side-consumer-readback-alias-live-handle-for-dependent-dispatch",
            "quadratic-attention-intermediates-recompute-from-linear-saves",
            "kv-window-device-resident-ring-append",
            "identical-tensor-handle-clone-zero-reupload",
            "tiled-host-transpose-before-quantize",
            "flat-activation-slots-as-readback-target",
            "transient-spike-pins-persistent-scratch",
            "transposed-consumption-accumulate-not-gather",
            "append-cache-rewind-overwrite-in-place",
            "slow-path-bootstraps-raw-buffer-hotswap-cache",
            "tiny-param-buffer-rebuild-over-cache",
            "readback-destination-passing-free-fn",
            "variant-owned-output-buffer-clone-escape",
            "host-scratch-mirrors-slot-order-for-coalesced-writes",
            "write-plan-derived-from-cache-slots-not-recomputed",
            "cpu-source-builder-skips-device-roundtrip",
            "foreign-accumulator-bridge-copy-hoist-to-outer-loop",
            "aliased-slot-allocate-replace-fallback-severs-binding",
            "pool-slot-write-coalescing-owns-only-declared-ranges",
            "pool-reservation-token-outlives-raw-view",
            "gpu-type-bridge-borrows-not-clones",
            "superseded-primitive-machinery-zombie",
            "expected-embedding-transposed-gemv-resident-head",
            "mutable-input-scratch-residency-write-per-call",
            "post-scatter-renorm-support-set-only",
            "stack-array-row-view-bridge",
            "stash-kernel-internal-intermediate-in-smem",
            "bit-cursor-unpack-to-width-specialized-byte-batch",
            "scratch-depth-matches-shape-invariance",
            "frozen-cooperand-hoist-out-of-perturbation-loop",
            "declared-max-array-taxed-per-thread-under-runtime-bound",
            "shared-operand-side-pair-batch-index-decomposition",
            "runtime-arg-loop-bound-demotes-arrays-to-local-memory",
            "unpack-loop-indexed-by-container-word",
            "superseded-format-constructor-live-fields-only",
            "smem-slot-role-reversal-needs-barrier",
            "async-htod-host-source-outlives-copy",
            "output-buffer-rotation-pool-multi-forward",
            "write-before-read-state-skips-checkpoint",
            "rotated-ring-undo-via-rebind-reference-snapshot",
            "reset-state-in-place-fill-never-realloc",
            "skip-unchanged-writes-via-dirty-encoding",
            "weight-stream-non-temporal-loads",
            "vectorized-smem-write-no-bank-padding",
            "virtual-tail-packed-tree-verify-over-paged-kv",
            "staged-append-rollback-lifo-retry-blocks",
            "cpasync-multistage-tile-pipeline",
            "register-double-buffer-operand-pipeline",
            "xor-swizzle-smem-static-index-tables",
            "multi-pointer-dependency-break",
            "quant-group-scale-fetch-gating",
            "barrier-after-async-mma-before-staged-tile-reuse",
            "share-activation-stream-keep-projection-reductions",
            "functional-cache-versioning-loses-donation-under-kernel-read",
            "fused-kv-write-single-writer-reads-newest-from-input",
            "never-gqa-multiply-full-d-merge-smem",
            "bucketed-sparse-reader-column-partition",
            "bank-group-circular-element-reorder",
            "hazard-tracked-aliasing-scratch-allocator",
            "sparse-demand-paged-kv-cache",
            "tensor-op-strided-device-operand-binding",
            "multi-simdgroup-shared-staged-tile",
            "register-rotation-prefetch-loop",
            "shared-operand-groups-per-warp",
            "whole-row-register-resident-under-length-budget",
            "byte-owning-threads-non-positional-digit-codes",
            "routed-activation-pack-once-shared-operand",
            "role-scoped-store-must-match-compute-guard",
            "compute-role-split-by-accumulator-pressure",
            "kv-reuse-prefix-ends-at-last-evaluated-token",
            "sm90a-window-shape-gated-wgmma-dispatch",
            "streamk-starved-tile-grid-dispatch",
            "extent-clamped-operand-views-partial-k-tile",
            "producer-store-evict-last-pins-cross-stream-consumer",
            "dead-line-l2-discard-after-last-consumer",
            "planar-transposed-activation-multi-column-quant-matvec",
            "verify-fold-gqa-repeats-into-row-axis-tile-fill",
            "gqa-zero-stride-batch-broadcast",
            "verify-window-prework-loads-before-stores",
            "dequant-once-macrotile-stage-reuse-across-microtiles",
            "stage-operand-mac-layout-inplace-transpose-at-repack",
            "plan-time-thread-slot-scratch",
            "narrow-m-l1-panel-sizing",
            "jit-band-repack-stage-per-use-l1-hot",
            "zero-pad-ragged-tail-additive-identity",
            "jmajor-acc-buffer-transpose-writeback",
            "low-bit-warp-run-load-shuffle-redistribute",
            "register-prefetch-ring-measured-cutoff",
            "kv-first-append-unzeroed-alloc-offset-gated-tail",
            "dual-layout-transpose-at-stage",
            "plane-form-activation-reuse-topology",
            "decode-sidecar-coroutine-writes-consumer-stage-ring",
            "l1-resident-operand-reuse-address-identity-rewind",
            "decoupled-sf-sidecar-pipeline-own-granularity",
            "in-order-pipe-credit-release-completion-collapse",
            "weight-decode-amortized-across-output-columns",
            "draft-context-ring-window-bounded",
            "row-independent-pass-block-bounded-scratch",
            "coherence-scope-by-write-set-ordinary-loads-on-immutable",
            "attention-partition-two-knob-shared-partial-workspace",
            "derived-pack-immutable-original-content-addressed-atomic",
            "superblock-scale-replication-to-subblock-scale-slots",
            "coop-tensor-layout-measured-per-chip-family",
            "host-pointer-buffer-foreign-range-subtraction",
            "lifecycle-disjoint-intermediates-union-smem-scratch",
            "pad-row-classification-interior-memcpy",
            "resource-limit-first-dispatch-probe-decline-latch",
            "read-amplify-vs-sync-row-ceiling-admission",
            "gqa-shared-channel-block-write-once-owner",
            "joined-projection-in-place-stride-consumption",
            "gqa-reshape-q-down-never-expand-packed-kv",
            "row-bucket-threadgroup-staging-budget-decline",
            "quad-lane-line-load-shuffle-word-exchange-ring",
            // Batch 251 +5 (the Yukon conversion, Research 284):
            "lane-permuted-column-reduce-same-butterfly-tree-bit-identity",
            "per-request-dirty-range-clear-graph-capture-sticky-marks",
            "verify-ubatch-full-prestage-lane-token-gate-broadcast",
            "j16-warp-fragment-direct-no-smem-tile",
            "mbarrier-staged-in-structural-padding",
            // Batch 417 +1 (Plan 413 / Research 448, NVIDIA/cuda-rust @
            // f35d6ccc2e): the mbarrier INIT-PHASE asymmetry — empty-side
            // barriers of a double-buffered pipeline start ARRIVED (the
            // buffers genuinely free), full-side start un-arrived; B106
            // owns the sizing trick, gpu_141 the declaration order, THIS
            // the init phase (zero prior owner).
            "pre-arrive-empty-side-barriers-of-double-buffered-pipeline",
            // Batch 259 +1 (the uzu e744e7c chunked-GDN prefill pack, Plan 263 /
            // Research 295): the conv stage packs each tile's 3 previous rows
            // into O(tiles) scratch and the scan runs the tiles IN PLACE with a
            // register window -- no padded history buffer (460->47 us @T=1024).
            "tile-history-packed-in-place-register-window-conv-scan",
            // Batch 261 +1 (PrismML 25f68a4 #330, Plan 265 / Research 297):
            // the FA prefill f16 pool-conversion route -- prefill-sized batches
            // (>8 queries) convert a quantized K/V cache of at most N cells to
            // f16 in POOL memory sized by the ACTUAL KV length; decode keeps
            // the in-place quantized read; nothing reserved at load.
            "prefill-batch-pool-f16-conversion-sized-by-actual-length",
            // Batch 379 +2 (Plan 395 / Research 429, the maya-inkling-mini
            // transcription): the decode-attention register-direct admission
            // (the R <= 8 query-head consumers live inside the mma fragment's
            // own column geometry; the smem way pays occupancy + the
            // narrow-cache materialization tax; the prefill pole keeps tiles)
            // + the bytes-in-flight concurrency law (outstanding streams x
            // per-stream reach; split the rows across warps before widening
            // any request; the ceiling anti-regime measured both ways).
            "decode-attn-cache-rows-register-direct-occupancy-not-smem-tile",
            "bytes-in-flight-concurrency-not-prefetch-ahead",
            // Batch 421 +1: the launch-arg staging lifetime law (MemoryAccess).
            "arg-arena-interior-pointers-materialized-at-consume-only",
            // Batch 479 +2: zero-kv-cross-attention-drafter-shares-target-cache (the drafter reads the TARGET's paged KV at trained taps, 0 B own cache; decision content, catonooka/nefon @ 19af3c85d MIT, Plan 458 / Research 492) + mapped-host-kv-capacity-tier-zero-copy (the device-mapped hugepage-aligned host KV tier consumed in place per token, no copy lane; the R7' allocation-ladder prune merged; suggestion-only NotBenchable-by-platform)
            "zero-kv-cross-attention-drafter-shares-target-cache",
            "mapped-host-kv-capacity-tier-zero-copy",
            // Batch 507 +1 (Plan 485, the 12-13c staged rows): the
            // fail-closed device-translation flush gate + ownership-whole
            // page pool — the flush that clears unmapped translations is
            // a CORRECTNESS gate (a stale translation serves wrong bytes,
            // never a lifetime note): pending/settle before ANY map with
            // the typed KvFlush refusal, the aid held from creation and
            // charged to admission, map/clear split with unmap-on-clear
            // -failure ("every live mapping is one the slot holds"),
            // real-failure retain-and-quarantine; ashhart/tensorfold
            // @ a34917a6+729eaf33+af82774f, Apache-2.0.
            // Batch 518 +1 (Plan 494, the 12-13d delta-sweep staged
            // pool): broadcast-operand-index-derivation-matches-its-
            // extent — two readers of a shared possibly-broadcast
            // operand derive addresses with the SAME broadcast rule
            // keyed on the operand's OWN extent, never the consumer
            // batch's stride (the disagreement was wrong-result AND
            // OOB at once); the +inf observability buffer makes a
            // read-past-the-mask visible in the result; llamacpp @
            // 499cfcc #34597 (fastmodulo on the scan), MIT.
            "broadcast-operand-index-derivation-matches-its-extent",
            "fail-closed-page-pool-tlb-flush-before-remap",
            "iq-superblock-per-warp-subblock-split-cache-line-share",
            "coalesced-128-bit-store-f16-dequant-prefill",
            "load-time-quant-format-unification",
            "draft-pass-sparse-tiles-from-verify-toplogits",
            "proxy-fence-before-arrive-makes-arrive-mean-done",
            "release-scope-must-include-receiver-thread",
            "copy-signal-carries-only-the-copy",
        ],
    ),
    // B: Compute patterns (146 rules — [Batch 503 slice 2 +1 (Plan 481 / Research 509): two-pass-atomic-depth-id-point-raster (the SmartImposter far-field nearest-sample law — two passes, exact bits, frame-depth prefill); prior [HEADER DRIFT REPAIR, disclosed: the header sat at 141 while the measured truth was 143 before this batch — the B310-era pin-drift class, repaired to measured truth here] Batch 501 +2 (Plan 479 / Research 507): workgroup-mask-single-atomic-compaction (the mask+popcount-prefix+single-global-atomicAdd compaction law — 1 global RMW per workgroup vs per-lane atomics, slots derived in registers, packed self-contained outputs) + conservative-sphere-hiz-tangent-mip3 (the tangent-rect mip-bound occlusion law — exact tangent-line screen rect, mip ceil(log2(R/3)) bounds the covered span ≤4x4 taps); prior Batch 499 +1: topk-merge-bitonic-replaces-quadratic-ranking (the uzu 858e82a #1416 law — the merge phase's k² winners-ahead ranking → bitonic sort over the packed total-order key, ties lowest-column-first by the inverted-slot encoding, the slice tail removed 5..=16, Plan 476); prior Batch 474 T2 +1: grammar-mask-before-topk-insert, the correctness-bearing W4A4 lm_head mask-before-top-32 law, Plan 452 / Research 486; prior Batch 442 +1: two-pass-fused-multi-reduction-logits-sampler (the multi-reduction fanout over one streamed operand — per-tile per-statistic partials + the max-shift combine with the zero-mass dead-tile gate + the first-index tie rule at both passes + the probs write-back; the EXTENSION of two-pass-partial-reduction-inter-dispatch-barrier (gpu_116, B269) with the in-rule cite, never a second owner; patrickpynadath1/vllm `res` @ 3e034c8f, Plan 431 / Research 464, NotBenchable-by-platform); the header sat at 136 measured truth at Batch 437; Batch 437 +1: affine-bias-term-trailing-group-axis-mma-hi-lo-sums (the trailing group-axis bias GEMM, Plan 421 / Research 463); Batch 427 +1: certified-argmax-residual-bound-shared-across-shards (the A− LEAD — the certified sharded LM head: FP8 coarse read + per-row quantisation-residual bound + rank-SHARED threshold + exact kernel on survivor groups; 1,344,416 rows 0 mismatches; adjudicated vs gpu_158/gpu_121 both directions; Plan 420 / Research 454, NotBenchable-by-domain); Batch 370 +4: certified-prefilter-omission-bound-escalate-exact + device-fp64-absent-two-float-compensated-accumulation + exact-ordering-escalating-precision-ladder + overflow-guard-authoritative-sum-repair-after-loop (the mlx-learn pack, Plan 383 / Research 415); Batch 362 +2: edge-avoiding-atrous-denoise-variance-guided + qmc-fixed-dims-hash-for-unbounded-draws (the ThreeRT pack, Plan 373 / Research 406); Batch 339 +1: deferred-correction-rides-rescale-periodic-flush (the TriAttention prefill_sm89.cu:480+487+375-381 deferred anchor-correction scheduling law -- the exact per-tile correction accumulates in a side register, folds into the accumulator rescale the softmax already pays (fma(out, alpha, -corr*alpha)), flushes on the bounded period %16==15 when dormant, out reads (out - corr) once at the epilogue; bit-identical inside the anchor domain, the fixture pins to_bits equality), Plan 348 / Research 380); Batch 323 +1: inner-loop-select-division-shift-mask-vgpr-pressure (the TensorFold 33b443da #1663 HIP shift/mask law — a select per accumulator element + a runtime division in the K-loop body pushed the tile to 256 VGPRs and spilled INSIDE the loop; shift+mask (__builtin_ctz) + a uniform first-product init when per ∈ {1,2,4}, every sum the same in the same order); Batch 322 +1: boot-identity-hash-read-once (the TensorFold 618625fd digest-threading law — a boot that hashes the same immutable bytes for two identities threads the digest the open cache was KEYED with to the other consumer, one hash per byte per boot, the uncached path still reads once); Batch 321 +3: minifloat-cast-routing-native-vs-software-by-target-direction (the cubecl 6bff8ad4 #2008 cast-ROUTING law — a minifloat cast lowers to the target's own conversion iff the target decodes the format natively AND the cast is the decode direction; per-(arch, format, direction) dispatch, the no-fp6 removal half) + block-scaled-mma-scale-register-owns-its-rows (the cubecl a4616247 #1995 scale-register ownership law — each unit's scale register holds the rows it owns, byte/unit selectors zero as the C++ backend's {0, 0}, the ScaledMmaUnsupported supported-form refusal; its admission face rides gpu_144's ladder) + exl3-span-view-plans-at-planning-granularity (the TensorFold cef784e2+6a8dfec0 #1507 span-view law — a partial view takes its extent at the planning-granularity boundary so plan(view) == plan(whole), the 384-column tail's 8-K-split divergence pinned red); Batch 320 +1: block-scaled-operand-declared-form-refusal-ladder (the cubecl 07cd07a #1977 declared-form + per-axis refusal ladder, beside the run-depth law of Batch 310); Batch 310 +1: mma-accumulator-run-as-one-operand-depth-matches-instruction (cubecl 4549408 + 07cd07a, the #1966 series — a self-contracting product's instruction depth must equal the RUN of accumulators laid into the A operand, never one accumulator's width: m16n8k8 runs at half the m16n8k16 rate, 1.97 ns a call per SM for either, Plan 315); the count sat STALE at 114 through B307 while the measured truth was 115 — repaired to measured truth here with the miss disclosed, the B298-era pin-drift precedent; Batch 309 +1: runtime-trip-count-defeats-unroll-template-the-bound (the mlx e1ef8a9 #4596 sdpa TK=4 key-loop unroll + the llama.cpp 4d426d5 #29298-patch-2 template-on-ncols1 repair — ONE atom: an unrolled scan's loads issue together only when the loop bounds are compile-time; the runtime bound stays as an in-body predicate, the dispatch asserts the {1, 8} family, the depth is a register-pressure trade, Plan 314); Batch 303 +2: fp32-pipe-mma-role-split-biased-bf16-operands (the splash cabbad27 role split — the MMA owns Apple9's FP32 pipe so every other FP32 op is held to the minimum a group scale needs, weights enter as exact bf16 via one add, seeded span sums close the chains) + conditional-pv-accumulator-rescale (the flag-gated PV multiply pass — a shared boolean only a grown running maximum sets, scale-1.0 pages skip it, arithmetic-preserving by construction), Plan 308 / Research 345); Batch 302 +1: topk-sampler-specialization-carries-general-tie-rule (the TensorFold fd058f5 sampler — the sampling-family gap's first owner), Plan 307 / Research 344); Batch 299 +1: contraction-partials-sum-once-at-drain (the cubecl a5e81431 #1937 drain-partials law — reduce count steps→1, sole-reader-guarded), Plan 304 / Research 342); Batch 295 +1: in-flight-transform-count-admits-block-thread-width (the #396 FWHT rows→threads admission, Plan 300 / Research 333); Batch 276 +1: kahan-endpoint-peel-dead-flops-exact (the mlxfast-qwen38-125b-a6b-engine @ 59160bd pair, Plan 280 / Research 314); Batch 275 +1: int8-screen-error-bound-certifies-exact-rescore (Plan 279 / Research 313); Batch 269 +1: two-pass-partial-reduction-inter-dispatch-barrier (llama.cpp df1170213 #30862 -- the oversized-row argmax split ACROSS DISPATCHES, the load-bearing encoder memory barrier, Plan 272 / Research 304; the count repaired by the Batch-267 collision merge -- the B269 landing added the 106th rule but left this comment at 105)); Batch 261 +1: one-warp-ordered-reduce-row-batched-no-smem-barrier (PrismML 483bdab #368 -- the Pascal PQ2_0 mat-vec re-shapes 4 warps + smem + block barrier to ONE warp doing whole rows R=4 batched, licensed by REDUCTION-ORDER PRESERVATION: the chunk assignment lane + 32*w + 128*i and the ((v0+v1)+v2)+v3 fold + butterfly are the generic mmvq's own, bit-identical); Batch 259 +1: per-row-transcendental-hoist-not-per-element (uzu e744e7c -- beta / exp(g) / exp(g_last-g) computed once per ROW not per element; 386->315 us); Batch 251 +3: the Yukon conversion, Research 284 — magic-anchor-mma-exact-int-float-ffma-epilogue (the int8-mma accumulator anchored at 0x4B400000 = 1.5·2^23 makes the I2F vanish; the j128 two-FFMA epilogue is bit-identical over an exhaustively tested domain) + gate-activation-precompute-pass-token-threshold-gated (exp(g) at n_tokens ≥ 32, raw-gate activation at ≥ 64, static_assert forbidding double activation) + signed-trit-remap-single-mma-bias-fold (trits {0,1,2} → signed bytes {−1,0,1} via one carry-free (t + 0x7F) ^ 0x80 per byte, ONE s8.s8 mma per sub-block — half the mma count); Batch 250 slice 2 +6: the envelope-pool slice-2 set — moe-weights-load-time-soa-accumulation-order-pinned (e707790c+f74e2fa6 — the SoA layout + the hazard face) + rms-norm-registers-carry-x-between-passes (623c1639 — float4 loads, x in registers across the barrier) + kquant-dequant-work-item-geometry-wide-stores (13de11e7 — 32 WI per block, wide stores, no scale staging) + mmvq-low-bit-vdr-two-rows-share-q8-loads (2744e48d — VDR 2 + the per-type geometry tables) + moe-group-selection-fused-into-topk (f2f667b0 — the 14-op mask subgraph fused) + attention-row-mask-bitmap-per-row-not-per-block (597e5e50 — one packed word per row + the head_dim-derived geometry); Batch 249 slice 3 +2: nvfp4-row-tile-count-compile-time-switch-dispatch (4e63c652 — one switch to template instantiations, the NT=0 extent guard, bit-for-bit) + tokenizer-segment-memo-between-mutations (2d2930d8b — the (text, first) key, the 1024-byte floor, byte-LRU); Batch 249 slice 2 +1: parser-backtrack-bounded-by-monotone-cursor (the quadratic-rescan bound: monotone cursor + per-marker memos + the 8x⇒24x linearity oracle); Batch 242 +3: the mlx-serve pack — row-count-invariant-bits-split-keyed-on-weight-shape + strided-interleave-split-ordered-merge-serial-reference + gqa-head-position-row-packing-keys-read-once; Batch 240 +1: the f16 upcast at foreign-graph translation (llama.cpp #29200 — upcast every non-f32 INPUT at the boundary, build the subgraph in f32, convert back to the caller's type at the end; the honest supports_op refusal + the tolerance-that-names-its-reason pair ride in-rule); the comment read 86 through B240 — it missed Batch 225's +1 (subbyte-preexpand-int8-tile-reuses-validated-mma-consumer), repaired here: was 87 at Batch 225; Batch 207 +1: the minifloat normal-code decode -- the fused
    // one-shift + bias-difference form with the placed E2M1 decode (the 2^14 lift folded
    // into the caller's block scale) and the emulated-conversion admission predicate, all
    // one cubecl commit; Batch 205 +4: the in-place mma C-operand accumulation (the NVFP4 mmq alias face) + the partial-unroll register-spill cliff (the ROCm 63-VGPR repair) + the aux-sum add-site widening against exact cancellation + the TK-batched strided-loop prefetch (all four from the 10-06 unstaged pool); Batch 203 +1: the log-gate-diff decay no-clamp stability (the cute-triadic-GDN pool; the measured mid-chunk-reference refusal rides in-rule); Batch 201 +1: the pack11/pack12 encode arithmetic (the mlxfast MTP slice; the decode half is B181's); Batch 199 +1: the per-group epilogue
    // deferred between MMA bursts (renamed from the staged moe- name --
    // qmm.cu is the general decode lane, not MoE); Batch 198 +1: the fewrow tensor tile
    // with the PQ2_0 decode fused into the RHS operand -- the A− lead of the
    // PrismML pack) -- was 64 in the comment while the
    // pinned truth was 65 (stale en passant, fixed at Batch 166); 66 at
    // Batch 166, 67 at Batch 170 (scale-identity-elide); 68 at Batch 178
    // (warp-bitonic-topk-merge-shuffle); 69 at Batch 181
    // (tensor-core-mma-staged-quantized-codes-double-buffered); 71 at
    // Batch 186 (the maddubs overflow selector + the scale-hoist epilogue);
    // 74 at Batch 187 (the register-band partition, the lut16-pshufb
    // folded-bias expansion, the GFNI sign-mask expand); 75 at Batch 189
    // (the exact bf16-domain activation LUT); 76 at Batch 193
    // (register-built-right-operand — the comment missed it, repaired at
    // Batch 195); 77 at Batch 195 (last-query-rect-projection)
    (
        KernelCategory::Compute,
        "B: compute",
        &[
            // Batch 647 +1 (Plan 666 / Research 662, the leads-1230 kernel
            // slice): the float-word integer order key — key the raw bf16
            // word, compare keys, read the winner back from the key
            // (tensorfold 3164fa7c8).
            "integer-word-total-order-argmax-key",
            // Batch 651 +1 (Plan 670 / Research 665): a value range proven
            // at load admits the narrow arithmetic.
            "has-no-code-three-gates-int8",
            // Batch 615 +1 (Plan 590 / Research 596).
            "quota-selection-histogram-cap-from-vote-pigeonhole",
            // Batch 598 (Plan 592 / Research 598):
            // threadgroup-scratch-phase-reuse-war-race — the interphase
            // WAR law: a threadgroup scratch array reused across internal
            // phases without a barrier between the last phase's write and
            // the next phase's read is a WAR race manifesting as
            // run-to-run NON-DETERMINISM, not a crash; the split-scratch
            // fix is 0 speed cost; the two-regime pair with gpu_108's
            // loop BACK-EDGE WAR trailing barrier (compose both
            // directions); fixture = adversarial-scheduler determinism G1.
            "threadgroup-scratch-phase-reuse-war-race",
            // EN-RANGE REPAIR (Batch 558, Plan 572's landing): B557 shipped
            // entries_gpu_217's rule WITHOUT joining its category slice (the
            // exhaustive-categories census caught it — the B379/B402 class,
            // 7th instance); the weights-as-code rule backfills here.
            "logic-gate-network-compiled-into-kernel-immediates-zero-vram", // Batch 557 (the weird-silicon 03-lop3-net distill, Research 561) — the weights-as-code family seed: the instruction budget IS the weight budget (SASS census author-reported provenance never a bar); alesha-pro/weird-silicon @ 063d4e43 MIT
            "two-pass-atomic-depth-id-point-raster", // Batch 503 slice 2 (Plan 481 / Research 509) — the SmartImposter far-field two-pass nearest-sample law: atomicMax on the depth's float BITS into a buffer prefilled from the frame depth (free occlusion), then the equality id pass with the larger-key tie; the packed one-pass quantized word is the anti-regime
            "workgroup-mask-single-atomic-compaction", // Batch 501 (Plan 479 / Research 507) — the mask-prefix single-atomic compaction law
            "conservative-sphere-hiz-tangent-mip3", // Batch 501 (Plan 479 / Research 507) — the tangent-rect /3-mip occlusion law
            "zero-spill-accumulator-alloca-audit", // Batch 480 (Plan 459 / Research 493) — the AUDIT-INSTRUMENT rule: loop-indexed simdgroup accumulators still emit %alloca stack spills under #pragma unroll; census via xcrun metal -S -emit-llvm, zero allocas the assertion, the named-scalar remedy the gpu_161 instance (the C2 resolution),
            "cauchy-schwarz-greedy-lm-head-bound-prune", // Batch 480 (Plan 459 / Research 493) — the 2-stage CS greedy lm_head prune: per-row Higham IEEE-754 dot-product radii (pack-time, f64, rounded up to f16) + exact-midpoint m4 = 7.5 screen (radius cut 1.91x) + survivor refine with the full-scan fallback; bit-exact, greedy-only, the C3 RULE resolution beside gpu_173,
            "two-pass-fused-multi-reduction-logits-sampler", // Batch 442 (Plan 431 / Research 464) — the multi-reduction fanout extension of B269
            "scale-block-wider-than-thread-span-chunks-the-group", // Batch 444 (Plan 427 / Research 459) — the scale-block/span chunk law
            // Batch 427 +1 (the batch LEAD; Plan 420 / Research 454): the
            // certified sharded LM head — FP8 coarse read, per-row bound on
            // the quantisation-RESIDUAL norm (whole-row bounds vacuous:
            // ||w|| ||x|| ~ 185 vs top logit 39), the threshold SHARED
            // across TP ranks (ranks that do not hold the winner cannot
            // prune), the exact kernel on surviving 16-row groups; winner
            // always survives, ties included; 1,344,416 rows 0 mismatches.
            "certified-argmax-residual-bound-shared-across-shards",
            // Batch 410 +1 (Plan 409 / Research 443, mlx @ c69303b0):
            // identity-guarded-atomic-elision-packed-bool-word — the
            // atomic law: the identity test (if !val) elides the RMW
            // on identity-heavy streams; the packed bool4 word carries
            // four lanes in ONE atomic (single-lane-clearing mask);
            // the guard appears ONLY on the idempotent ops — Sum's
            // bare fetch_add is the deliberate asymmetry.
            "identity-guarded-atomic-elision-packed-bool-word",
            // Batch 409 +1 (Plan 408 / Research 442, prism @ d12ca13bb #428):
            // offset-block-dot-block-sum-dp4a-correction — the raw-code
            // offset dot: sum = d_Q·(m·Σu + d·Σ(c·u)), TWO dp4a per
            // byte-word (0x01010101 against u gives Σu), the offset one
            // scalar multiply at block granularity, transport-free by
            // the codec's own m-word; vs B180's isum-transport additive
            // cancel — compose.
            "offset-block-dot-block-sum-dp4a-correction",
            // Batch 362 +2 (Plan 373 / Research 406, ThreeRT): the edge-
            // stopping width of a MC image filter computed from a 3x3-FILTERED
            // variance with a positive floor + demodulate/re-modulate around
            // the filter (the per-pixel form leaves firefly-sparse pixels as
            // dark holes); and the QMC dimension budget — fixed-dimension
            // decisions draw the structured sequence by composed id, a
            // data-dependent loop draws from a hash keyed by the same id
            // (QMC's worst case is unbounded Sobol dimensions), the live/
            // offline posture split keyed on where QMC quality is consumed.
            "edge-avoiding-atrous-denoise-variance-guided",
            "qmc-fixed-dims-hash-for-unbounded-draws",
            // Batch 339 +1 (Plan 348 / Research 380): the TriAttention
            // deferred anchor-correction scheduling law -- the exact
            // correction rides the rescale, flushes %16==15 when dormant.
            "deferred-correction-rides-rescale-periodic-flush",
            // Batch 336 +1 (Plan 345 / Research 374): the chunked-argmax
            // identity law -- chunk the K axis, same per-entry ops,
            // STRICT > cross-chunk update so the first-index tie rule
            // holds bit-identically (loopvq 38d5eff3; the GOAT lead).
            "chunked-argmax-strict-gt-tie-identical",
            // Batch 323 +1 (Plan 323): the TensorFold HIP shift/mask law —
            // a select per accumulator element + a runtime division in the
            // K-loop body is a VGPR-pressure cliff before an ALU cost;
            // shift+mask + uniform branch when per ∈ {1,2,4}.
            "inner-loop-select-division-shift-mask-vgpr-pressure",
            // Batch 321 +3 (Plan 321): the cast-routing law (native iff decode
            // direction on a native-decoding target), the scale-register
            // ownership law (selectors zero, supported-form refusal), and the
            // span-view planning-boundary law (plan(view) == plan(whole)).
            // Batch 322 +1 (Plan 322): the TensorFold digest-threading law —
            // one hash per byte per boot; identity consumers take the cache
            // key's digest.
            "boot-identity-hash-read-once",
            "minifloat-cast-routing-native-vs-software-by-target-direction",
            "block-scaled-mma-scale-register-owns-its-rows",
            "exl3-span-view-plans-at-planning-granularity",
            // Batch 320 +1 (Plan 320): the declared operand form + refusal ladder —
            "block-scaled-operand-declared-form-refusal-ladder",
            // Batch 310 +1 (Plan 315): the accumulator-run-as-one-A-operand
            // run-depth law — a self-contracting product's instruction depth
            // must equal the RUN of accumulators it consumes, never one
            // accumulator's width (m16n8k8 runs at half the m16n8k16 rate;
            // cubecl 4549408 + 07cd07a, the #1966 series).
            "mma-accumulator-run-as-one-operand-depth-matches-instruction",
            // Batch 309 +1 (Plan 314): the compile-time trip count — an unrolled
            // scan's loads issue together only when the loop bounds are
            // compile-time; the runtime bound stays as an in-body predicate and
            // the launcher dispatches the {1, 8} template family (mlx #4596 +
            // llama.cpp #29298 patch 2).
            "runtime-trip-count-defeats-unroll-template-the-bound",
            // Batch 304 +1 (Plan 309 / Research 348): the codebook midpoint rank —
            // a fixed monotone table is a branch-free rank with the binary
            // search's tie rule (llama.cpp #31201).
            "codebook-nearest-midpoint-rank-branch-free",
            // Batch 303 +2 (Plan 308 / Research 345): the splash role split —
            // the MMA owns Apple9's FP32 pipe, weights enter as exact bf16
            // via one add, seeded span sums close the chains; the PV
            // accumulator's rescale multiply gated on the shared flag only a
            // grown running maximum sets.
            "fp32-pipe-mma-role-split-biased-bf16-operands",
            "conditional-pv-accumulator-rescale",
            // Batch 299 +1 (Plan 304 / Research 342): the drain partials —
            // a register block contracting a K-lined rhs holds each run as
            // per-lane partials, summed ONCE at the drain (cubecl a5e81431
            // #1937, sole-reader-guarded).
            "contraction-partials-sum-once-at-drain",
            // Batch 302 +1 (Plan 307 / Research 344): the top_k sampler
            // two-pass specialization — slices bound the candidates, the race
            // reuses the general path's own sum orders and tie rule
            // (TensorFold fd058f5; the sampling-family gap's first owner).
            "topk-sampler-specialization-carries-general-tie-rule",
            // Batch 276 +1 (the qwen38 @ 59160bd pair, Plan 280 / Research 314):
            // the Kahan endpoint peel (B-).
            "kahan-endpoint-peel-dead-flops-exact",
            // Batch 274 +1 (uzu 2229bf8 #998): the M16 wide-N measured finalist
            // bypassing the generic tile policy + the format-admitted paired
            // K-chunk issue.
            "trellis-gemm-narrow-m-plan-finalist-and-paired-k-chunks",
            "int8-screen-error-bound-certifies-exact-rescore",
            // Batch 370 +4 (the mlx-learn certified-KNN + compensated-numerics
            // distill, Plan 383 / Research 415, tabulai/mlx-learn @ 07054ce3
            // Apache-2.0): the certified-prefilter omission-barrier law (the
            // partition-scan sibling of the route-screen gpu_121 rule above --
            // the barrier builds DURING the scan and the bound is carried
            // through the merge; per-row escalation + refuse-safe -inf bias),
            // the two-float compensated accumulation for f64-less devices
            // (fast2sum exactness; fold order pinned per Issue-940), the
            // exact-ordering escalating-precision ladder (interval ->
            // double-single -> exact dyadic superaccumulator; ties
            // first-index), and the overflow-guard authoritative-sum law
            // (compensating through +inf launders it into NaN).
            "certified-prefilter-omission-bound-escalate-exact",
            // Batch 623 +1 (Plan 616 / Research 620): the uncertified-screen
            // consumer contract — the screen arms only when every logit
            // consumer accepts the coarse fallback; a reordering consumer
            // demotes the whole head TYPED (the contrast beside this rule's
            // certified escalation).
            "lossy-screen-consumer-contract",
            "device-fp64-absent-two-float-compensated-accumulation",
            "exact-ordering-escalating-precision-ladder",
            "overflow-guard-authoritative-sum-repair-after-loop",
            // Batch 250 slice 2 +6 (the envelope pool, Plan 254 / Research 286):
            // the SoA layout + the register carry + the wide-store geometry +
            // the VDR rework + the group-selection fusion + the row masks.
            "moe-weights-load-time-soa-accumulation-order-pinned",
            "rms-norm-registers-carry-x-between-passes",
            "kquant-dequant-work-item-geometry-wide-stores",
            "mmvq-low-bit-vdr-two-rows-share-q8-loads",
            "moe-group-selection-fused-into-topk",
            "attention-row-mask-bitmap-per-row-not-per-block",
            // Batch 249 slice 3 +2 (TensorFold B+ remainder): the trip-count
            // specialization switch (4e63c652 — one switch, branch-free mma
            // bodies, the NT=0 extent guard) + the tokenizer segment memo
            // (2d2930d8b — the (text, first) key + the amortization floor).
            "nvfp4-row-tile-count-compile-time-switch-dispatch",
            "tokenizer-segment-memo-between-mutations",
            // Batch 249 slice 2 +1 (TensorFold own-rules):
            "parser-backtrack-bounded-by-monotone-cursor",
            "dflash2-pack11-pack12-encode-arithmetic",
            "sfu-exp-swap-pays-only-when-sfu-limited",
            "fold-invariant-factor-commutes-to-epilogue",
            "lds-cluster-cross-warp-phase-not-static-distance",
            "autotune-warps-stages",
            "upcast-before-reduction",
            "branchless-select",
            "unroll-fixed-inner",
            "forceinline-device-fn",
            "recursive-kronecker-cat",
            "optional-bias-branch",
            "shift-via-pad-subtract",
            "sorted-cumsum-threshold",
            "polynomial-taylor-feature-map",
            "positive-feature-map-shift",
            "hierarchical-log2-level-mask",
            "iterative-cg-solve-over-matvec",
            "chunked-test-time-gradient-descent",
            "expm1-for-near-zero-exp-minus-one",
            "complex-mul-via-paired-reals",
            "stateful-shift-via-cat-prefix",
            "squared-relu-activation",
            "pre-rotate-once-exploit-orthogonality",
            "cmma-hardware-unit-over-scalar-alu",
            "skip-all-zero-packed-words-via-or-reduce",
            "split-sign-accumulators-defer-subtraction",
            "clamp-tile-indices-to-sentinel-discard-at-write",
            "factor-affine-quant-scale-out-of-element-loop",
            "byte-perm-lut-via-permutation-immediate",
            "dp4a-int8-hardware-dot-product",
            "threadgroup-subset-sum-lut-keyed-by-activation",
            "warp-shuffle-intrinsics-for-sub-warp-reduction",
            "softcap-tanh-attention-score",
            "dual-accumulator-single-reduction-sweep",
            "monotone-transform-elision-under-argmax",
            "tree-reduction-depth-over-sequential-accumulate",
            "softplus-piecewise-saturation-clamp",
            "fast-math-contraction-behind-feature-flag",
            "sign-branch-stable-sigmoid",
            "log-gate-diff-decay-no-clamp-stability",
            "mma-accumulate-into-resident-accumulator-c-operand",
            "partial-unroll-bounds-register-spill-cliff",
            "auxiliary-sum-widens-at-add-sites-against-cancellation",
            "strided-loop-batched-prefetch-unroll-tail",
            "per-layer-grad-norm-lr-equalization",
            "inplace-grad-accumulate-deferred-postscale",
            "monomorphize-per-element-trait-calls",
            "commit-over-maintained-item-digests",
            "length-prefix-shape-faithful-hash",
            "argmax-rng-tie-break-collect-ties",
            "two-pass-partial-reduction-inter-dispatch-barrier",
            "non-saturating-outcome-reward-floor",
            "selective-projection-effective-rank-head",
            "rademacher-signs-over-gaussian-projection",
            "block-reduction-separate-scratch-runtime-strides",
            "softmax-entropy-via-shift-identity",
            "topk-select-nth-over-full-vocab-sort",
            "hoist-bit-address-out-of-packed-row-sweep",
            "single-sweep-minmax-for-quant-scale",
            "softmax-denominator-hoist-out-of-weighted-v",
            "per-key-projection-hoist-out-of-query-sweep",
            "regularizer-above-noise-floor-coupled-to-damping-cap",
            "masked-branchless-wait-collapse",
            "hw-barrier-beats-mbarrier-polling",
            "mma-fragment-layout-m16n8k16",
            "fwht-shuffle-xor-butterfly-register-resident",
            "fwht-butterfly-staging-ladder-warp-smem-register",
            "fused-vector-site-transcendental-form-nonportable",
            "per-row-scale-folded-into-rhs-staging-tile",
            "rope-pair-partner-via-cross-lane-shuffle",
            "degenerate-selection-falls-back-to-identity-uniform",
            "lut-free-bit-spread-vadd4-unpack",
            "direct-low-bit-generation-replaces-exp-quantize-roundtrip",
            "scale-identity-elide-in-framework-graph-transcription",
            "warp-bitonic-topk-merge-shuffle",
            "tensor-core-mma-staged-quantized-codes-double-buffered",
            "maddubs-overflow-two-exact-mac-selector",
            "subbyte-preexpand-int8-tile-reuses-validated-mma-consumer",
            "hoist-row-invariant-scale-to-subblock-epilogue",
            "register-budget-band-partition-indep-correction-offband",
            "lut16-pshufb-byte-expansion-at-stage",
            "gfni-sign-mask-expand-cmpeq-fallback",
            "exact-bf16-domain-activation-lut",
            "branch-free-top2-insert-order-invariant-guard",
            "last-query-rect-projection",
            "fewrow-tensor-tile-decode-into-rhs-operand",
            "per-group-epilogue-deferred-between-mma-bursts",
            "minifloat-normal-code-shift-bias-diff-decode",
            "f16-upcast-at-foreign-graph-translation",
            // Batch 398 +1 (Plan 398 / Research 432, ddalcu/mlx-serve @
            // 96311b26 MIT): the accidental graph-wide dtype promotion
            // from a constant's/loader's dtype (two incidents; the
            // oracle passes — only the width differs).
            "constant-materializes-in-activation-dtype",
            "provenance-gated-majority-emission-lock", // Batch ~522 +1 (Plan 498, dunno patches/0084 — PGMD)
            "adaptive-block-scale-evaluates-declared-candidates-by-mae", // Batch 523 +1 (Plan 499, dunno patches/0083 — the declared-candidate MAE selection law)
            "row-count-invariant-bits-split-keyed-on-weight-shape",
            "strided-interleave-split-ordered-merge-serial-reference",
            "gqa-head-position-row-packing-keys-read-once",
            // Batch 251 +3 (the Yukon conversion, Research 284):
            "gate-activation-precompute-pass-token-threshold-gated",
            "magic-anchor-mma-exact-int-float-ffma-epilogue",
            "signed-trit-remap-single-mma-bias-fold",
            // Batch 259 +1 (uzu e744e7c, Plan 263 / Research 295): beta /
            // exp(g) / exp(g_last-g) computed once per ROW slot, never per
            // element (386->315 us).
            "per-row-transcendental-hoist-not-per-element",
            // Batch 261 +1 (PrismML 483bdab #368, Plan 265 / Research 297):
            // 4 warps + smem + block barrier -> ONE warp doing whole rows
            // R=4 batched, licensed by REDUCTION-ORDER PRESERVATION
            // (bit-identical to the generic mmvq).
            "one-warp-ordered-reduce-row-batched-no-smem-barrier",
            // Batch 295 +1 (the b10826 open leads, Plan 300 / Research 333):
            // the block's THREAD axis admitted by the grid's ROWS axis — few
            // transforms in flight widen the block to min(n/2, 1024); the
            // stage order is thread-count-independent, so bits match.
            "in-flight-transform-count-admits-block-thread-width",
            // Batch 437 +1 (Plan 421 / Research 463, ml-explore/mlx @
            // 9cb7f69b, MIT — decision content, never a PR): the affine
            // bias term f * sum(x) for ALL groups paid as ONE trailing
            // group-axis GEMM on the matrix unit (sums as hi + lo limbs,
            // the signed-code offset a second pair against the scales);
            // the in-loop boundary keeps only the scale fold (gpu_20's
            // span law). NotBenchable-by-platform.
            "affine-bias-term-trailing-group-axis-mma-hi-lo-sums",
            // Batch 499 +1 (Plan 476, uzu 858e82a #1416): the merge-phase ranking
            // replacement law — the top-k merge's k² winners-ahead counting loop
            // → bitonic descending sort over the packed total-order key (score
            // high half, inverted slot low half), zero padding ends last, ties
            // lowest-column-first by construction; the slice tail removed
            // (5..=16, one wave); gpu_13's exchange discipline cited never merged.
            "topk-merge-bitonic-replaces-quadratic-ranking",
            // Batch 474 T2 +1 (Plan 452 / Research 486): grammar-mask-before-topk-insert —
            // the correctness-bearing W4A4 lm_head masks disallowed tokens to -inf BEFORE
            // warp top-32 so structured-output grammars never miss legal tokens ranked
            // below top-32 (gpu_126 adjudicated both directions)
            "grammar-mask-before-topk-insert",
            // Batch 479 +1: topk-before-softmax-renorm-identity (renorm(softmax(v))[topk] == softmax(v[topk]): expf only on the k winners, selection on raw logits under strict first-index ties; BENCHABLE-shaped, cell pre-registered, catonooka/nefon @ 19af3c85d MIT, Plan 458 / Research 492)
            "topk-before-softmax-renorm-identity",
        ],
    ),
    // C: Fusion patterns (72 rules — [HEADER DRIFT REPAIR, disclosed: sat at 69 while the measured truth was 72 before this batch — the B310-era pin-drift class, repaired to measured truth here, +3 untraced); Batch 497 +1: fusion-reused-intermediate-refusal (the llama.cpp 5feeada #34163 + a420321 #34108 fusion-elision reuse-admission law — a fused kernel storing only the LAST node refuses when any elided intermediate has a use outside the chain, the CUDA operand-identity arms + the Metal per-slot use-count gate one law two engines, the silent never-written read the hazard; Plan 474); Batch 321 +1: comms-boundary-consumer-chain-fuses-into-gather (the vllm becbaea9f #64638 comms-boundary fusion law — a collective's fixed elementwise consumer chain (norm → quant) fuses INTO the gather consumer, the unfused path the fallback, arming a declared per-layer capability); the header sat STALE at 66 while the measured truth was 67 (the Research-353-flagged drift class) — repaired to measured truth with the miss disclosed; Batch 302 +1: multi-projection-prefill-parts-table-body-literal (the TensorFold a05d620 one-grid prompt fusion + the body-literal hazard), Plan 307 / Research 344); Batch 299 +1: adjacent-step-kernels-fuse-mode-specialized (the uzu 13b138eb #1022 mode-SPECIALIZE fusion — −15 dispatches, one-threadgroup-fits + fuse_next gates), Plan 304 / Research 342); Batch 295 +1: same-activation-mmvf-pair-channel-stride-broadcast (the #383 mmvf pair launch — the layout-free member, Plan 300 / Research 333); Batch 284 +1: fusion-unfusable-head-settles-prefix-to-next-search (the burn fusion-search settle law — when no builder fuses from a block head, the head settles unfused with exactly the prefix no fresh builder would start (operations_settled_once_every_builder_closed / operations_settled_while_no_builder_would_start) and the rest goes to the next search — one unfusable op SPLITS the chain at the point fusion dies, never kills the tail; Plan 288 / Research 321); Batch 278 +1: whole-step-gdn-decode-window-one-launch (the Locals conversion — the ENTIRE recurrent-layer decode step as ONE launch, state rows register-resident across an S <= 16 token window, Plan 282 / Research 315); Batch 268 +2: same-input-consecutive-projections-one-dispatch-concatenated-tiles (the splash wave — N float projections OF ONE INPUT sharing one dispatch via concatenated column-tile ranges, each keeping its own tile, bit-identical) + consumer-prepares-consumed-table-producer-writes-plain-rows (the splash wave — a table built by a row-serialized producer moves into the consumer's existing covering prepare phase, byte-identical); Batch 259 +1: precompute-chain-fused-intermediates-never-materialized (uzu e744e7c -- ONE kernel replaces cumsum/gram/a_diag_inv/causal_inv, 6->3 dispatches, kk/a_packed/a_inv never born; 101->78 us); Batch 252 +1: sigmoid-gate-chain-folded-into-consumer-template-arm (the qwen4exp hc_post gate chain, #30602 @ ff5a2337 — fold the SCALE→SIGMOID→SCALE chain into the consumer as a `gated` template arm reading the RAW weights via src[0], scalars as op params, graph-pattern admission + zero-bias guard); Batch 251 +2: the Yukon conversion, Research 284 — dead-destination-scale-elided-consumer-applies-on-load (a deferred zeroing scale whose destination row the GDN kernel is about to overwrite is DEAD WORK — the launcher detects it by pointer+byte-size+n_seqs==1 and the kernel applies the scale's expression during the state load) + stacked-gate-up-single-launch-split-store (TM tile-contiguity makes the stacked gate|up copy the concatenation, so ONE pure-tiling launch computes both with each tile's store split at nrows_lo); Batch 223 +1: the fusion scope by
    // barrier cost (lithos-metal — the boundary decided on MEASURED barrier
    // cost, never dispatch count; in-kernel global barriers priced at
    // dispatch-boundary cost on M3 Pro/M5 Pro → layer-wise); Batch 201 +2: the acceptance-packet one-launch walk (five launches -> one thread) + the producer-folds single-consumer family (7 fusions; the 19% SwiGLU negative rides in-rule); Batch 199 +1: the split-K reduce in
    // one launch with the summation order pinned (the split-k family's
    // launch-count + order member); Batch 195 +1:
    // roundfuse-packed-embedding-gather; Batch 181 +1:
    // fused-transform-quantize-writer; Batch 182 +1: the argmax/top-k
    // epilogue swap; Batch 186 +1: consumer-offset-absorption — the
    // comment read 49 through B186..B189, repaired at Batch 190)
    (
        KernelCategory::Fusion,
        "C: fusion",
        &[
            // Batch 524 +1 (Plan 500, the 12-14c staged pool HEAD slice —
            // llamacpp 8d406b0 #34122): the producer-side consumer-layout
            // convert scratch — a fused RMS_NORM→MUL producer writes its
            // output ALSO as q8_1 rows in the MMVQ consumer's layout (zero
            // per-consumer quantize), the scratch lifetime is ONE
            // graph_compute call (stamp on write, clear at call end), the
            // consumer refuses rows not written THIS call, the horizon=8
            // dependency walk keeps fused dst writes off the scratch.
            "producer-writes-consumer-layout-convert-scratch",
            // Batch 504 +1 (Plan 482 / the 12-13 staged-leads slice): the
            // narrow-consumer chain absorbed into the producer's on-chip
            // epilogue — per-segment norm+scale applied while the tile is
            // in VTCM, the segment table routes each slice to its own
            // destination, the admission gates (single-use, disjoint,
            // the graph-level V-range law) refuse otherwise; llamacpp
            // @ 8612d68 #34506 (hexagon SSM_CONV + L2Norm). Composes
            // gpu_72 (the consumer-side fold direction) + gpu_190 (the
            // independence admission).
            "narrow-consumer-chain-fuses-into-on-chip-producer-epilogue",
            // Batch 497 +1 (Plan 474): the fusion-elision reuse-admission
            // law — a fused kernel storing only the LAST node refuses
            // when an elided intermediate has a use outside the chain
            // (the second consumer reads a never-written buffer,
            // silently); the CUDA operand-identity arms (mul(a, a); a
            // rope factor sourced from the chain) + the Metal per-slot
            // use-count gate, one law two engines; llama.cpp @ 5feeada
            // + a420321, MIT.
            "fusion-reused-intermediate-refusal",
            // Batch 485 +1 (Plan 464 / Research 498): R2 the per-segment
            // stage-chain one-launch fusion — a fixed per-segment launch
            // chain (conv → split ×3 → RMS ×2 → gate/beta) fuses into
            // ONE segmented launch, per-stage VERBATIM arithmetic
            // copies, bit-equal vs the chain it replaces, per-segment
            // never per-layer, the D2D state handoff remains, opt-in +
            // shape gates; tensorfold @ e1da6cb6 (the home prework_fused
            // + vllm a9961c2c the same-window corroboration pair).
            "segment-stage-chain-one-launch-bit-equal-fusion",
            // Batch 321 +1 (Plan 321): the comms-boundary fusion law — the
            // collective consumer's fixed elementwise chain fuses INTO the
            // gather; fused-first dispatch, declared preconditions, fallback
            // parity.
            "comms-boundary-consumer-chain-fuses-into-gather",
            // Batch 304 +1 (Plan 309 / Research 348): the fused-pair
            // replacement writes EVERY legacy output on every admitted path
            // (vllm #63382 — the write-side complement of B302's read-side
            // poison rule).
            "fused-pair-replacement-writes-every-legacy-output-every-path",
            // Batch 299 +1 (Plan 304 / Research 342): the adjacent per-step
            // fusion under a mode SPECIALIZE function-constant (uzu
            // 13b138eb #1022; one-threadgroup-fits + fuse_next host gates).
            "adjacent-step-kernels-fuse-mode-specialized",
            // Batch 284 +1 (the burn/cubek laws, Plan 288 / Research 321):
            // the unfusable-head settle — one unfusable op SPLITS the
            // chain at the point fusion dies; the prefix settles with the
            // head, the rest goes to the next search under fresh builders.
            "fusion-unfusable-head-settles-prefix-to-next-search",
            // Batch 278 +1 (the Locals conversion, Plan 282 / Research 315):
            // the ENTIRE recurrent decode step — conv+silu+gates, both
            // norms, the delta recurrence, the gated output norm — as ONE
            // launch; state rows register-resident across the S <= 16
            // window (the verify-band carrier).
            "whole-step-gdn-decode-window-one-launch",
            // Batch 268 +2 (the splash release wave, Plan 273): same-input
            // projection fusion via concatenated column-tile ranges; the
            // table built by a row-serialized producer moves into the
            // consumer's covering prepare phase.
            "same-input-consecutive-projections-one-dispatch-concatenated-tiles",
            "consumer-prepares-consumed-table-producer-writes-plain-rows",
            "accept-packet-one-launch",
            // Batch 252 +1: sigmoid-gate-chain-folded-into-consumer-template-arm
            // (the qwen4exp hc_post gate chain, #30602 @ ff5a2337 — fold the
            // SCALE→SIGMOID→SCALE chain into the consumer as a `gated`
            // template arm reading the RAW weights via src[0]; graph-pattern
            // admission + zero-bias guard).
            "sigmoid-gate-chain-folded-into-consumer-template-arm",
            "producer-folds-single-consumer-family",
            "fuse-norm-act-linear",
            "fuse-quant-matmul",
            "fuse-softmax-mask",
            "fuse-xent-logsumexp",
            "fuse-add-rms-norm",
            "fuse-group-norm-linear",
            "fuse-jsd-logsumexp",
            "gather-selective-reduction",
            "fuse-gate-transform-chunk-cumsum",
            "rkv-receptance-correction",
            "fold-norm-scalar-into-matmul",
            "fuse-gate-up-gemv-activation",
            "chain-dispatches-single-sync-point",
            "fuse-residual-via-in-place-output-array",
            "deferred-residual-fused-into-next-layer-norm",
            "fused-activation-quantize-for-gemv-consumer",
            "dual-grad-same-pass",
            "fan-out-shared-input-single-sync",
            "fuse-sibling-target-grads-single-kernel",
            "fused-conv-state-shift-dot-silu",
            "epilogue-at-register-write-phase",
            "delay-rms-scale-past-gemv-epilogue",
            "fuse-count-into-mutation-pass",
            "inplace-gate-scale-at-funnel-bottleneck",
            "fuse-loss-and-output-grad-one-pass",
            "fuse-weight-grad-input-grad-single-matrix-visit",
            "incremental-centroid-running-sum",
            "one-sweep-spatial-feature-fanout",
            "shape-matched-sibling-weight-grads-share-input-loop",
            "kernelize-host-chain-after-sync-batching-floor",
            "constant-scale-folded-into-upload-copy",
            "sparse-gather-scale-at-read-not-table-prepass",
            "elementwise-offload-needs-device-side-anchor",
            "fuse-indirect-gather-into-dot-consumer",
            "gate-prep-fold-into-consumer-via-packed-side-tensor",
            "fusion-payback-gated-on-per-dispatch-overhead",
            "sibling-projections-one-kernel-shared-staged-tile",
            "bit-exact-dispatch-fusion-boundary-emulation",
            "grid-range-split-verbatim-impl-composition",
            "heterogeneous-unit-paths-shared-tile-fusion",
            "stream-k-persistent-cta-mac-segments",
            "rht-epilogue-fusion-contract",
            "gumbel-argmax-filtered-sampling-descent",
            "softmax-denominator-cancels-through-scale-invariant-norm",
            "batch-verify-rows-single-dispatch",
            "fused-residual-update-writes-separate-next-buffer",
            "softmax-stats-precompute-exp-in-gemm-loader",
            "fused-transform-quantize-writer",
            "argmax-epilogue-replaces-output-materialization",
            "consumer-offset-absorption-precomputed-weight-row-correction",
            "roundfuse-packed-embedding-gather",
            "splitk-reduce-one-launch-slice-order-pinned",
            // Batch 402 +1 (the mlxfast-27b delta residue, 0c7c3923, Plan 402 / Research 437):
            // splitk-reduce-consumed-in-place-by-consumer-kernel — the reduce with
            // exactly one narrow consumer folds INTO that consumer's reads (chunk order
            // pinned, bit-identical, load-gated); the ELIMINATION pole of the reduce
            // axis beside the one-launch collapse above (which still runs the reduce).
            "splitk-reduce-consumed-in-place-by-consumer-kernel",
            "fusion-scope-by-barrier-cost-not-dispatch-count",
            // Batch 251 +2 (the Yukon conversion, Research 284):
            "dead-destination-scale-elided-consumer-applies-on-load",
            "stacked-gate-up-single-launch-split-store",
            // Batch 259 +1 (uzu e744e7c, Plan 263 / Research 295): ONE kernel
            // replaces cumsum/gram/a_diag_inv/causal_inv, 6->3 dispatches, the
            // kk/a_packed/a_inv intermediates never born (101->78 us).
            "precompute-chain-fused-intermediates-never-materialized",
            // Batch 295 +1 (the b10826 open leads, Plan 300 / Research 333):
            // two single-column mat-vecs over ONE activation share one
            // launch of the same kernel — the second weight addressed as
            // first + byte offset (channel stride), the activation broadcast
            // at stride 0; the same-input family's layout-free member.
            "same-activation-mmvf-pair-channel-stride-broadcast",
            // Batch 302 +1 (Plan 307 / Research 344): one prompt grid over up
            // to four projections through a per-part params table, the shipped
            // body shared as a LITERAL (the nvcc SASS hazard disclosed), the
            // screened-shape allowlist (TensorFold a05d620).
            "multi-projection-prefill-parts-table-body-literal",
        ],
    ), // Batch 525 +5 (Plan 501): chunk-cut-invariant-kernel-choice-opt-in (TF_QWEN4_PREFILL_INVARIANT releases the chunk-row-count-keyed prompt kernels so a row's bits stop depending on where the prompt was cut — exact 0/1 refused at startup by name, the 9-cut 40-row bit-exact battery; tensorfold 8f07c89, Apache-2.0) + static-table-ceiling-falls-back-before-lookup (the 13-slot fused activation table refuses BEFORE the indexed lookup when the producer exceeds the ceiling — slot 13 of 13 — on BOTH direct and routed arms; tensorfold e1e30f2, Apache-2.0) + bulk-channel-fail-closed-no-launch-after-fault (the usable() gate runs BEFORE building the plan or launching — errors latch failed, abort/stopped is ChannelAborted, the four-fault nothing-launches battery; tensorfold 4cec39c, Apache-2.0) + capability-reported-but-silently-wrong-gates-off (Turnip Adreno 6xx reports shaderIntegerDotProduct but computes WRONG q8_1 matmuls — gated (driver_id, deviceID >> 24) == 6 at BOTH enable and advertise sites + the Mesa cite + TODO-remove-on-fix; llamacpp 0c3b205 #33922, MIT) + secondary-cost-tiebreak-variant-selection (equal raw-bytes candidates tiebreak by the GREATER hvx_raw_bytes secondary — the direction is content — the FA fn-pointer tables replacing the stored bool; llamacpp 6f577412 #34650, MIT)
    // D: Dispatch patterns (348 rules [Batch 633 +1 (Plan 635 T6 pool clause / Research 639 wave-2, the pool remainder): staged-batch-gather-per-cell-consume (the staged batch gather — the per-cell redundant scan of a sparse source list hoisted to workgroup batches with a counted staging buffer, the two-stage coarse-then-radius test, the order-licensed early exit; neptune b58d15ae MPL-2.0); prior Batch 627 +2 (Plan 635 T3 / Research 639, the xirtus tranche-B kernel half): structure-transform-version-split-refit-receipt (the change-KIND version split — one monotone counter per kind, typed StructureVersion/TransformVersion tags, the transform path never touches the structure counter, the receipt stamps both; Foreplay TLAS/BLAS cache 2df00741a6de MPL-2.0) + flag-discriminated-temporal-invalidation (the per-instance SEMANTIC flag gates the temporal-history wipe — INSTANCE_FLAG_LEANS never wipes, a moving caster or an untagged rigid body does, the recheck knob arms verification not wiping; Foreplay rays_house + ReSTIR, same pin; the temporal-reprojection family seed, zero prior owners); prior Batch 626 +1 (Plan 613 / Research 617, the refract delta batch): target-hidden-drafter-kv-refresh-fused-draft-chain (the post-verify drafter-KV CORRECTION — rewrite accepted rows from the TARGET's captured post-norm hiddens fused into the SAME command buffer as the next draft, no re-ingest round trip; acceptance-side census contract, never an output-parity claim; coarse-2 scoped, the legacy rollbackTo path untouched; refract 710fa4f3 Apache-2.0); prior  [HEADER DRIFT REPAIR, disclosed: this header sat at 326 while the measured truth before this batch was 331 — the B310-era pin-drift class, repaired to measured truth here, + this batch's +1 = 332] [Batch 561 +1 (Plan 576 / Research 583, the 12-17 delta sweep kernel remainder): indirect-encoder-primed-per-pipeline-threadgroup-pair (the indirect-exec priming law — where commands inside an indirect command buffer set their own pipeline state (inheritPipelineState = false), the parent encoder never observes them and budgets from its own observation; before executeCommandsInBuffer emit ONE zero-grid indirect dispatch per unique (pipeline, threads_per_threadgroup) pair with a representative dispatch's bindings — zero threadgroups execute, Metal API validation passes, the register/threadgroup budget sized for every pipeline; the replay-hang class kIOGPUCommandBufferCallbackErrorHang; cubecl d03b4328fbe1dbe0af451249e798b5ffb3120dbd #2524, MIT OR Apache-2.0)]; prior Batch 526 +2: cascade-drafter-min-yield-arbitration + residency-set-dirty-flag-batched-commit (Plan 522) prior: Batch 525 header drift disclosure: the header sat at 319 while this batch lands +5 — repaired to measured truth 324 here]; [Batch 521 +2 (Plan 497, the 12-14 staged pool kernel half): simd-group-ownership-k-partition-roots (rows own their SIMD groups — the K-partition roots FIXED per projection class by the exact shape ladder, the sparse tail its own row-count class, the MoE bucket path guarded to the 512-expert threadgroup table, the cooperative scratch sized from routed-slot bounds, the optional prefill kernels in a separate compile unit; tensorfold 64cbf11a) + batched-device-zero-single-command-buffer (N device-local clears submit as ONE command buffer, the fallback admission PER-BUFFER typed; tensorfold 43c8ef2f); both NotBenchable-by-platform] prior Batch 519 +1 (Plan 495): per-device-capability-kernel-image-split-refuses-unbuildable-width (the per-capability kernel-image split — a kernel family with a per-generation capability axis compiles into separate device IMAGES so a device JIT-builds only its own class; the crash-vs-reject boundary IS the finding: IGC crashes building the 16-wide kernels for acm-g10 instead of rejecting them, turning unbuildable into startup failure; the lazy-JIT half first-prefill cost; llamacpp 3997020 #34190, MIT); prior Batch 518 +2 (Plan 494): replacement-kernel-byte-parity-admission (the B+ LEAD — the replacement registration declares its predecessor, byte-parity admission at the shapes gate, the tamper arm mandatory, the tolerance the finding; tensorfold cf947754+0631267f+800c0745, Apache-2.0) + capability-gate-allow-list-not-deny-fallthrough (an admission gate enumerated by DENIAL routes the complement into a wrong branch; the allow-list + unknown→NaN; llamacpp 5e2a182 #34518, MIT); HEADER DRIFT REPAIR, disclosed: this header sat at 312 while the measured truth before this batch was 314 (the B511/B504-era +2 landed without their header bump) — repaired to measured truth here, + this batch's +2 = 316; the pre-batch drift disclosure: the header sat at 310 while the measured truth was 310 before this batch — the B310-era pin-drift class kept the count here] Batch 501 +2 (Plan 479 / Research 507): two-phase-pingpong-hiz-disocclusion-rescue (the two-phase Hi-Z law — phase 1 spills bounded typed candidates against the PREVIOUS frame's pyramid, a sizing pass converts the measured count into indirect dispatch dims, phase 2 re-tests vs CURRENT and rescues exactly once, the stationary-steady skip bit counts directly) + firstinstance-workaround-vertex-bucketing (the draw-arg bucketing law — size-bucketed pre-partitioned vertex regions, atomic instanceCount INSIDE DrawIndirectArgs, bucket recovered as vertexIndex >> 9, the zeroed firstInstance unused); prior Batch 499 +1: cooperative-topk-cluster-occupancy-admission (the vllm 6f7845a9 #70394 + 595f3236 #73607 law — the 8-CTA cluster form admitted per (device, TopK, dtype) by a MEASURED occupancy census cached count+1, error-no-cache re-query, the all-thread acquire mbarrier sync twin, Plan 476); prior Batch 496 +1: group-limited-selection-typed-route-refusals-sass-identity [the typed pre-launch route contract + template-default SASS identity + near-tie oracle skip, tensorfold b9adcc3b7, Plan 473/505] ← Batch 493 +2: deterministic-scan-tie-rank-replaces-atomic-compaction (the scheduling-dependent atomic-compaction emit law — tied order AND tie subset — the scan-rank form reuses the last histogram for tie counting, exclusive-scan bases rank every kept element, each written exactly once in column order; byte-identical across runs AND measured faster upstream, llamacpp @ 57d04820 #31084, Plan 463 / Research 499) + block-bounded-topk-prune-max-vs-kth-vector-compare (one vector max-vs-kth compare skips the whole block's insertion walk, non-finite validation BEFORE the skip so a NaN/-Inf in a skipped block still refuses, the planted refusal + controls, tensorfold @ 6a62797e, Plan 463 / Research 499); Batch 474 T2 +5: desc-batched-gpu-copy-replaces-memcpy-fanout + per-key-capture-failure-tracker-bounded-retry + spec-graph-stage-partial-capture-completes-on-replay + pinned-tail-vmm-chunk-for-graph-dummies + schmitt-hysteresis-around-online-breakeven — the perence serving-engine tranche 2, Plan 452 / Research 486; prior Batch 460 +2: checkpoint-replay-reaccepts-never-reverifies (the replay-vs-verify ROUTING law — a replay path re-executes already-decided outcomes, its dispatch condition keys on the replay STATE alone, never conjoined with the verification mode; the recorded tokens re-ACCEPTED (sampler advanced over the position, the recorded token accepted, the final position sampled fresh), never re-verified; greedy determinism licenses the temp-0 skip, temp>0 re-verification re-DRAWS and diverges; ggml-org/llama.cpp @ a14280f #33373 MIT — the ONE-line gate drop, Plan 444, NotBenchable-by-domain) + remote-capability-reported-by-query-never-blanket-supported (the proxy capability-TRUTHFULNESS law — a virtual device answers capability queries FROM the backing implementation, cached under an exact key + a coarse key AND-ed over every node sharing op/params/types (one unsupported instance narrows the family — the wrong-yes costs a compute failure, the wrong-no one fallback), never a blanket constant; the reserve graph in one round trip; llama.cpp @ cdaf1d9 #32532 MIT, Plan 444, NotBenchable-by-domain); prior Batch 443 +1: hadamard-rotation-lives-inside-the-offload-layer (the offload-boundary rotation CONTRACT — the rotation rides the bound layer as engine-visible constants, the caller declares which basis it feeds, the producer's own RHT skips exactly when the basis says the engine applies it, an unavailable basis refuses TYPED; trymirai/uzu `exp/ane` @ f1968388, Plan 423 / Research 455, NotBenchable); Batch 442 +1: rolling-prefix-commit-min-shift-revisable-tail (the rolling prefix-commit policy — the cumprod run makes the commit a contiguous PREFIX by construction, the min_shift gate commits nothing below the floor, budget clamp + stop-token truncation + the renoise; the IN-RULE separation from refine-loop-invariant-prefix-elision (gpu_05) — static hoist vs growing prefix, stale-hoist vs premature-commit failure modes, contrasting fixture arms; patrickpynadath1/vllm `res` @ 3e034c8f, Plan 431 / Research 464, NotBenchable-by-platform); Batch 430 +1: compute-to-compute-narrow-barrier-transfer-guarded (the barrier-SCOPE narrowing law — a dispatch-only hazard past the batch head, transfer-free, wave-free takes the narrow COMPUTE_SHADER -> COMPUTE_SHADER barrier instead of the full ALL_COMMANDS one; the barrier COUNT and schedule bit-identical, only the scope narrows; one copy poisons the narrow path until the next full barrier; default-on discrete GPUs only by device TYPE, the env override both directions; +25.8% RTX 5060 Ti decode source-reported, ids identical; joshuaswarren/omarchy-mlx @ 52ac565 PR 604 MIT fork-local, Research 433, NotBenchable-by-domain); Batch 427 +2: copy-drafts-verified-never-trusted-single-request-steps (prompt/prediction-sourced drafts — every draft verified as any draft, wrong window costs rows never a token, single-request steps, host/device layout replay dies on mismatch; Plan 420 / Research 454) + smallest-fitting-slot-class-first-keep-large-for-long (two-pass admission over the 4x1M+12x128K pool, the later deque preserves order; Plan 420 / Research 454, NotBenchable-by-domain); Batch 425 +2: elect-sync-single-thread-issue-serialization-loop (the A− LEAD — a single-thread-issued instruction behind a computable guard makes the PTX assembler insert an election LOOP over all 32 lanes; elect.sync names the intent and the loop collapses to one ELECT + branch, up to 10% small-GEMM post-measured, sm_90+; the elect_leader helpers in-source at the pin with 38 call sites) + cluster-dims-strands-remainder-SMs (the fixed-cluster launch strands the SMs the DSMEM wiring does not cover — B200 measured 148/132/120/112 active SMs at cluster 2/4/8/16; the repair is cudaLaunchKernelEx preferred+minimum cluster dims and the kernel must support both sizes; + the tmem-touch-forces-occupancy-1 sibling clause — the two hardware occupancy ceilings, one decision); Plan 419 / Research 453, the TK 2.0 distill, ALL NotBenchable-by-platform); [Batch 421 +6: the cuda-async non-reactor residue (Plan 416, NVIDIA/cuda-rust cuda-async @ f35d6ccc2e): frame-confusion-unrepresentable-distinct-atom-variants + thread-local-take-restored-on-every-exit-path + sticky-driver-mode-ends-before-panic-resumes + memoized-device-value-reorders-consumer-stream-on-handoff + graph-capture-bans-allocating-ops-replay-readdresses + once-executor-unwind-settles-failed-waiters-released]); [HEADER DRIFT REPAIR, disclosed at Batch 419: this header sat at 275 through B417's +1 (the launch-invariant-guard join left it unrepaired — the same landing that missed the census arm, the B310-era pin-drift class); the measured truth before this batch was 276, repaired to measured truth + this batch's +3 = 279 here]; [prior repair: this header sat at 269 through B411's +3 — the slice's measured truth was 274 before this batch; repaired to measured truth here, the B310-era pin-drift precedent]; Batch 412 +1: route-bound-at-construction-hot-closure-shape-predicate-only (the mlxfast staged pool, Plan 411 / Research 445 — the construction-time route-installation law: the optimized-vs-stock lane question answered ONCE per model load at the construction gate, the bound router an immutable value whose hot path carries ONLY the rows shape predicate, ineligible binds permanent (no mid-run upgrade, no recovery retry), task-local construction state so concurrent loads cannot mix routes, Layr-Labs/mlxfast-bonsai2-27b-engine @ 0c7c3923 MIT — the Qwen35A3B router-finalizer surface)); Batch 404 +2: windowed-parameter-nyi-gate-forces-full-work-fallback (the batch LEAD, the mlx #4927 NYI-gate law — a capability gate answering not-implemented for a parameter the fast path's API encodes EXACTLY routes every such call to the generic path that ignores the parameter's structure, O(L²) time AND memory, Plan 403 / Research 438) + fused-vjp-ungeneric-direction-falls-back-not-throw (the VJP direction dispatch — valid-but-ungeneric gradient directions route to the composition fallback, never throw, the back()→primals_size-1 role-index law in-rule); [HEADER DRIFT REPAIR, disclosed: this header sat at 262 through B398's +5 (io-gpu-preemption + the specdec cluster ×3 + verify-width) — the slice's measured truth was 267 before this batch; repaired to measured truth here, the B310-era pin-drift precedent]); Batch 362 +3: hw-rayquery-candidate-loop-loses-hits-metal + wesl-variant-flag-set-total-fail-closed + scene-function-compile-failure-degrade-loud (the ThreeRT pack, Plan 373 / Research 406); the header sat STALE at 252 through B354/B357's landings while the measured truth moved to 259 — repaired to measured truth here with the miss disclosed, the B310-era pin-drift precedent); Batch 338 +2: ascending-tile-arena-address-is-loop-index (the TileQuant pack.py:39-42 + gemm_rows_splitk_64x64.py:15-20 address-shape law -- pack sorts payloads into the consumer's traversal order so the hot loop's weight address IS the loop position, zero indirection, Triton prefetches the next tile; the per-tile quantization decision is order-free so the sort is semantically free; NO LICENSE source, decision-content-only) + compiled-handle-direct-launch-key-completeness (the TileQuant launch.py:22-28 direct-launch key completeness -- the cached compiled handle's key must cover every specialization axis (argument dtypes, 16-byte pointer alignment, ==1 / divisible-by-16 / 32-bit-range integer args, constexprs, launch options); a partial key silently reuses a handle compiled for the wrong specialization; hook-bearing callers take the JIT path; adjacent-distinct from the gpu_35 molten function-constant rule); Batch 323 +1: banded-launch-order-shares-weight-tiles (the TensorFold 19c491ce HIP banded launch order — a pure permutation the kernel remaps via band_tile() so kGemmBand=4 consecutive row-blocks in schedule order walk one column block together, sharing each column tile's weights in L2, output byte-identical, the digest rig pinning 14 shapes incl. band edges); Batch 322 +1: vendor-intrinsic-staged-operands-by-value-scheduling-attribute (the llama.cpp 792fcf4e #31341 Adreno X2 law — a vendor-compiler miscompile of __local-pointer operands to the packed dp4a intrinsic is worked around at the call shape: staged operands pass BY VALUE into the intrinsic + the vendor's qcom_wave_pair_mode(1) scheduling attribute, never by dropping the intrinsic; verbatim in-comment hazard, both iq1_s and iq1_m dp4a kernels); Batch 320 +1: plane-storage-barrier-scope-covers-global-exchange (the cubecl 07cd07a #1986 barrier memory-class law — the barrier scope must contain every class the exchange crosses, at the narrowest covering extent; single-source disclosed); Batch 319 +4: metal-icb-replay-rewrite-private-copy (the cubecl c1d0125 Metal-native law — a replayed ICB degrades per unchanged re-run, 10→23 ms over 20 replays; the private-copy rewrite before every replay keeps first-run speed, the last-replay event fences the cross-stream rewrite/run race, HOME-RELEVANT to the static-replay serving lane) + profile-window-nests-committed-since-open (same tip — a stream's single profiling collector lets an inner window STEAL the outer's, zero samples, the first candidate runs; the committed-log + open-index model nests by arithmetic, the #1941 zero-sample disqualification is the refusal half, compose) + glm-top1-chance-rides-pick-word (tensorfold 2dffc954 — the draft's chance rides the 16-byte pick word the gather already moves, out[2]; pick parity by the shared templated body, the f64 oracle as the contract, sampled/structured drafts keep chance 1) + tiny-proj-aux-stream-overlap-size-gated (vllm 914d61fc5 #64425 — the tiny ba GEMM hides on the aux stream, event-fenced, aux-first enqueue order, size-gated at 256 tokens, first regression 272, capture-only (eagerly the switch costs more host time than it saves), plain-cuBLAS-only admission, HOME-RELEVANT to the GDN projection pair), Plan 319); Batch 317 +1: routed-density-pairs-per-item-keys-tile-admission (the TensorFold 0c4c0613+956dff6a+fa45d4be+140ab0ff gfx1201 routed-prompt law — tile admission keys on PAIRS-PER-ITEM density, a per-row f32 tuning bound compared exactly in f64, the coupled bounds searched together with a per-cell veto and both-sides timing + noisy retake, flag-off byte-identical, Plan 317); the header sat at measured truth 241 (repaired at Batch 310 — the Research-353-flagged drift class); Batch 310 +1: warp-per-row-small-blocks-cta-under-load-law (prism 9d9efeadbdd1 #415, the b10831 tip — blocks-per-work-unit < threads-per-CTA idles warps 1..N; the warp-per-row re-map is admitted only while blocks_per_row <= warp_size, one block per lane keeps the butterfly, Plan 315); Batch 307 +1: gate-rank-dispatch-function-constant-variant (the mlx 9e2e8e2 #4791 rank-variant indexing law — an auxiliary operand whose RANK varies (scalar vs per-channel) selects an indexing VARIANT at dispatch: function constant + variant-suffixed kernel + the matching chunk geometry; one stride math for both ranks is silent wrong indexing), Plan 312); Batch 302 +1: whole-window-specialization-omits-metadata-poison-verified (the TensorFold 0ecaf33 admission split + the poison differential), Plan 307 / Research 344); Batch 299 +1: stream-table-consolidates-short-kernel-storms (the TensorFold 893c8d7b shared-round stream table — launches/forward 960 → 60), Plan 304 / Research 342); Batch 297 +1: analytic-constraint-prefix-sum-arange (the vLLM #60445 pigeonhole arange, Plan 303 / Research 338); Batch 295 +2: gdn-conv-chain-fusion-gather-relocation-done-set (the #383/#398 backward gather-relocation + folded store + done-set — the B283 look-ahead's backward twin) + graph-replay-skips-host-node-scans (the #393 uid-memoized compat proof + posture-gated consumer map), Plan 300 / Research 333; Batch 286 +1: blueprint-minimal-compile-specialization-key (the burn/cubek remainder — the blueprint keeps only what fundamentally alters the code, Plan 291 / Research 321); Batch 283 +1: look-ahead-fusion-precomputed-skip-overlap-walk (the prism b10819 window — #391 e75baeeb24 #391: the layer-start look-ahead fusion computes the norm+signed-transform chain AHEAD of its graph position, records the downstream nodes in a `precomputed` set the evaluation loop SKIPS, gated by the memory-overlap walk over the intervening GDN conv-state nodes + leaf-only early operands + unit use-counts + no stream concurrency; the deeper transform+quant fusion wins the shared nodes — the norm+transform fusion stands aside through the alias-aware 8-node window; bit-identity by arithmetic-order replay, Plan 287 / Research 320); Batch 278 +2: constraint-row-recompute-on-device-not-table + overlapped-branch-speculation-commit-or-discard (the Locals conversion — the grammar mask recomputed per step ON DEVICE without the V×|Q| table, and the host-side branch speculation with the frequency-gated early build, Plan 282 / Research 315); Batch 277 +1: semi-static-token-tiles-populated-count-guard (the Humming+Chord pair, Plan 281 / Research 316 — the note renumbered at the B278 merge, first allocation keeps); Batch 275 +2: phase-scoped-command-buffer-commit-cap-raise + host-scalar-kernel-input-intern-table (Plan 279 / Research 313); Batch 272 +1: faulted-collective-fail-stop-no-numerics-fallback (the sonar paired-PCIe-all-reduce window, Plan 276 / Research 308 -- a
    // D prior heads (the count now reads from the first header above): Batch 493 +1: plane-launch-capped-grid-stride-walk-amortizes-launch-startup (the cubecl 572df66ce #2143 capped plane-launch law — a plane walks tiles grid-stride, its own then one whole launch of planes further, so the launch stops STARTING planes; the cap is a min over the natural count, the capped walk stops at the last tile, the one-axis precondition refuses loud; Plan 472); prior Batch 474 T2 +5: desc-batched-gpu-copy-replaces-memcpy-fanout + per-key-capture-failure-tracker-bounded-retry + spec-graph-stage-partial-capture-completes-on-replay + pinned-tail-vmm-chunk-for-graph-dummies + schmitt-hysteresis-around-online-breakeven — the perence serving-engine tranche 2, Plan 452 / Research 486; prior Batch 460 +2: checkpoint-replay-reaccepts-never-reverifies (the replay-vs-verify ROUTING law — a replay path re-executes already-decided outcomes, its dispatch condition keys on the replay STATE alone, never conjoined with the verification mode; the recorded tokens re-ACCEPTED (sampler advanced over the position, the recorded token accepted, the final position sampled fresh), never re-verified; greedy determinism licenses the temp-0 skip, temp>0 re-verification re-DRAWS and diverges; ggml-org/llama.cpp @ a14280f #33373 MIT — the ONE-line gate drop, Plan 444, NotBenchable-by-domain) + remote-capability-reported-by-query-never-blanket-supported (the proxy capability-TRUTHFULNESS law — a virtual device answers capability queries FROM the backing implementation, cached under an exact key + a coarse key AND-ed over every node sharing op/params/types (one unsupported instance narrows the family — the wrong-yes costs a compute failure, the wrong-no one fallback), never a blanket constant; the reserve graph in one round trip; llama.cpp @ cdaf1d9 #32532 MIT, Plan 444, NotBenchable-by-domain); prior Batch 443 +1: hadamard-rotation-lives-inside-the-offload-layer (the offload-boundary rotation CONTRACT — the rotation rides the bound layer as engine-visible constants, the caller declares which basis it feeds, the producer's own RHT skips exactly when the basis says the engine applies it, an unavailable basis refuses TYPED; trymirai/uzu `exp/ane` @ f1968388, Plan 423 / Research 455, NotBenchable); Batch 442 +1: rolling-prefix-commit-min-shift-revisable-tail (the rolling prefix-commit policy — the cumprod run makes the commit a contiguous PREFIX by construction, the min_shift gate commits nothing below the floor, budget clamp + stop-token truncation + the renoise; the IN-RULE separation from refine-loop-invariant-prefix-elision (gpu_05) — static hoist vs growing prefix, stale-hoist vs premature-commit failure modes, contrasting fixture arms; patrickpynadath1/vllm `res` @ 3e034c8f, Plan 431 / Research 464, NotBenchable-by-platform); Batch 430 +1: compute-to-compute-narrow-barrier-transfer-guarded (the barrier-SCOPE narrowing law — a dispatch-only hazard past the batch head, transfer-free, wave-free takes the narrow COMPUTE_SHADER -> COMPUTE_SHADER barrier instead of the full ALL_COMMANDS one; the barrier COUNT and schedule bit-identical, only the scope narrows; one copy poisons the narrow path until the next full barrier; default-on discrete GPUs only by device TYPE, the env override both directions; +25.8% RTX 5060 Ti decode source-reported, ids identical; joshuaswarren/omarchy-mlx @ 52ac565 PR 604 MIT fork-local, Research 433, NotBenchable-by-domain); Batch 427 +2: copy-drafts-verified-never-trusted-single-request-steps (prompt/prediction-sourced drafts — every draft verified as any draft, wrong window costs rows never a token, single-request steps, host/device layout replay dies on mismatch; Plan 420 / Research 454) + smallest-fitting-slot-class-first-keep-large-for-long (two-pass admission over the 4x1M+12x128K pool, the later deque preserves order; Plan 420 / Research 454, NotBenchable-by-domain); Batch 425 +2: elect-sync-single-thread-issue-serialization-loop (the A− LEAD — a single-thread-issued instruction behind a computable guard makes the PTX assembler insert an election LOOP over all 32 lanes; elect.sync names the intent and the loop collapses to one ELECT + branch, up to 10% small-GEMM post-measured, sm_90+; the elect_leader helpers in-source at the pin with 38 call sites) + cluster-dims-strands-remainder-SMs (the fixed-cluster launch strands the SMs the DSMEM wiring does not cover — B200 measured 148/132/120/112 active SMs at cluster 2/4/8/16; the repair is cudaLaunchKernelEx preferred+minimum cluster dims and the kernel must support both sizes; + the tmem-touch-forces-occupancy-1 sibling clause — the two hardware occupancy ceilings, one decision); Plan 419 / Research 453, the TK 2.0 distill, ALL NotBenchable-by-platform); [Batch 421 +6: the cuda-async non-reactor residue (Plan 416, NVIDIA/cuda-rust cuda-async @ f35d6ccc2e): frame-confusion-unrepresentable-distinct-atom-variants + thread-local-take-restored-on-every-exit-path + sticky-driver-mode-ends-before-panic-resumes + memoized-device-value-reorders-consumer-stream-on-handoff + graph-capture-bans-allocating-ops-replay-readdresses + once-executor-unwind-settles-failed-waiters-released]); [HEADER DRIFT REPAIR, disclosed at Batch 419: this header sat at 275 through B417's +1 (the launch-invariant-guard join left it unrepaired — the same landing that missed the census arm, the B310-era pin-drift class); the measured truth before this batch was 276, repaired to measured truth + this batch's +3 = 279 here]; [prior repair: this header sat at 269 through B411's +3 — the slice's measured truth was 274 before this batch; repaired to measured truth here, the B310-era pin-drift precedent]; Batch 412 +1: route-bound-at-construction-hot-closure-shape-predicate-only (the mlxfast staged pool, Plan 411 / Research 445 — the construction-time route-installation law: the optimized-vs-stock lane question answered ONCE per model load at the construction gate, the bound router an immutable value whose hot path carries ONLY the rows shape predicate, ineligible binds permanent (no mid-run upgrade, no recovery retry), task-local construction state so concurrent loads cannot mix routes, Layr-Labs/mlxfast-bonsai2-27b-engine @ 0c7c3923 MIT — the Qwen35A3B router-finalizer surface)); Batch 404 +2: windowed-parameter-nyi-gate-forces-full-work-fallback (the batch LEAD, the mlx #4927 NYI-gate law — a capability gate answering not-implemented for a parameter the fast path's API encodes EXACTLY routes every such call to the generic path that ignores the parameter's structure, O(L²) time AND memory, Plan 403 / Research 438) + fused-vjp-ungeneric-direction-falls-back-not-throw (the VJP direction dispatch — valid-but-ungeneric gradient directions route to the composition fallback, never throw, the back()→primals_size-1 role-index law in-rule); [HEADER DRIFT REPAIR, disclosed: this header sat at 262 through B398's +5 (io-gpu-preemption + the specdec cluster ×3 + verify-width) — the slice's measured truth was 267 before this batch; repaired to measured truth here, the B310-era pin-drift precedent]); Batch 362 +3: hw-rayquery-candidate-loop-loses-hits-metal + wesl-variant-flag-set-total-fail-closed + scene-function-compile-failure-degrade-loud (the ThreeRT pack, Plan 373 / Research 406); the header sat STALE at 252 through B354/B357's landings while the measured truth moved to 259 — repaired to measured truth here with the miss disclosed, the B310-era pin-drift precedent); Batch 338 +2: ascending-tile-arena-address-is-loop-index (the TileQuant pack.py:39-42 + gemm_rows_splitk_64x64.py:15-20 address-shape law -- pack sorts payloads into the consumer's traversal order so the hot loop's weight address IS the loop position, zero indirection, Triton prefetches the next tile; the per-tile quantization decision is order-free so the sort is semantically free; NO LICENSE source, decision-content-only) + compiled-handle-direct-launch-key-completeness (the TileQuant launch.py:22-28 direct-launch key completeness -- the cached compiled handle's key must cover every specialization axis (argument dtypes, 16-byte pointer alignment, ==1 / divisible-by-16 / 32-bit-range integer args, constexprs, launch options); a partial key silently reuses a handle compiled for the wrong specialization; hook-bearing callers take the JIT path; adjacent-distinct from the gpu_35 molten function-constant rule); Batch 323 +1: banded-launch-order-shares-weight-tiles (the TensorFold 19c491ce HIP banded launch order — a pure permutation the kernel remaps via band_tile() so kGemmBand=4 consecutive row-blocks in schedule order walk one column block together, sharing each column tile's weights in L2, output byte-identical, the digest rig pinning 14 shapes incl. band edges); Batch 322 +1: vendor-intrinsic-staged-operands-by-value-scheduling-attribute (the llama.cpp 792fcf4e #31341 Adreno X2 law — a vendor-compiler miscompile of __local-pointer operands to the packed dp4a intrinsic is worked around at the call shape: staged operands pass BY VALUE into the intrinsic + the vendor's qcom_wave_pair_mode(1) scheduling attribute, never by dropping the intrinsic; verbatim in-comment hazard, both iq1_s and iq1_m dp4a kernels); Batch 320 +1: plane-storage-barrier-scope-covers-global-exchange (the cubecl 07cd07a #1986 barrier memory-class law — the barrier scope must contain every class the exchange crosses, at the narrowest covering extent; single-source disclosed); Batch 319 +4: metal-icb-replay-rewrite-private-copy (the cubecl c1d0125 Metal-native law — a replayed ICB degrades per unchanged re-run, 10→23 ms over 20 replays; the private-copy rewrite before every replay keeps first-run speed, the last-replay event fences the cross-stream rewrite/run race, HOME-RELEVANT to the static-replay serving lane) + profile-window-nests-committed-since-open (same tip — a stream's single profiling collector lets an inner window STEAL the outer's, zero samples, the first candidate runs; the committed-log + open-index model nests by arithmetic, the #1941 zero-sample disqualification is the refusal half, compose) + glm-top1-chance-rides-pick-word (tensorfold 2dffc954 — the draft's chance rides the 16-byte pick word the gather already moves, out[2]; pick parity by the shared templated body, the f64 oracle as the contract, sampled/structured drafts keep chance 1) + tiny-proj-aux-stream-overlap-size-gated (vllm 914d61fc5 #64425 — the tiny ba GEMM hides on the aux stream, event-fenced, aux-first enqueue order, size-gated at 256 tokens, first regression 272, capture-only (eagerly the switch costs more host time than it saves), plain-cuBLAS-only admission, HOME-RELEVANT to the GDN projection pair), Plan 319); Batch 317 +1: routed-density-pairs-per-item-keys-tile-admission (the TensorFold 0c4c0613+956dff6a+fa45d4be+140ab0ff gfx1201 routed-prompt law — tile admission keys on PAIRS-PER-ITEM density, a per-row f32 tuning bound compared exactly in f64, the coupled bounds searched together with a per-cell veto and both-sides timing + noisy retake, flag-off byte-identical, Plan 317); the header sat at measured truth 241 (repaired at Batch 310 — the Research-353-flagged drift class); Batch 310 +1: warp-per-row-small-blocks-cta-under-load-law (prism 9d9efeadbdd1 #415, the b10831 tip — blocks-per-work-unit < threads-per-CTA idles warps 1..N; the warp-per-row re-map is admitted only while blocks_per_row <= warp_size, one block per lane keeps the butterfly, Plan 315); Batch 307 +1: gate-rank-dispatch-function-constant-variant (the mlx 9e2e8e2 #4791 rank-variant indexing law — an auxiliary operand whose RANK varies (scalar vs per-channel) selects an indexing VARIANT at dispatch: function constant + variant-suffixed kernel + the matching chunk geometry; one stride math for both ranks is silent wrong indexing), Plan 312); Batch 302 +1: whole-window-specialization-omits-metadata-poison-verified (the TensorFold 0ecaf33 admission split + the poison differential), Plan 307 / Research 344); Batch 299 +1: stream-table-consolidates-short-kernel-storms (the TensorFold 893c8d7b shared-round stream table — launches/forward 960 → 60), Plan 304 / Research 342); Batch 297 +1: analytic-constraint-prefix-sum-arange (the vLLM #60445 pigeonhole arange, Plan 303 / Research 338); Batch 295 +2: gdn-conv-chain-fusion-gather-relocation-done-set (the #383/#398 backward gather-relocation + folded store + done-set — the B283 look-ahead's backward twin) + graph-replay-skips-host-node-scans (the #393 uid-memoized compat proof + posture-gated consumer map), Plan 300 / Research 333; Batch 286 +1: blueprint-minimal-compile-specialization-key (the burn/cubek remainder — the blueprint keeps only what fundamentally alters the code, Plan 291 / Research 321); Batch 283 +1: look-ahead-fusion-precomputed-skip-overlap-walk (the prism b10819 window — #391 e75baeeb24 #391: the layer-start look-ahead fusion computes the norm+signed-transform chain AHEAD of its graph position, records the downstream nodes in a `precomputed` set the evaluation loop SKIPS, gated by the memory-overlap walk over the intervening GDN conv-state nodes + leaf-only early operands + unit use-counts + no stream concurrency; the deeper transform+quant fusion wins the shared nodes — the norm+transform fusion stands aside through the alias-aware 8-node window; bit-identity by arithmetic-order replay, Plan 287 / Research 320); Batch 278 +2: constraint-row-recompute-on-device-not-table + overlapped-branch-speculation-commit-or-discard (the Locals conversion — the grammar mask recomputed per step ON DEVICE without the V×|Q| table, and the host-side branch speculation with the frequency-gated early build, Plan 282 / Research 315); Batch 277 +1: semi-static-token-tiles-populated-count-guard (the Humming+Chord pair, Plan 281 / Research 316 — the note renumbered at the B278 merge, first allocation keeps); Batch 275 +2: phase-scoped-command-buffer-commit-cap-raise + host-scalar-kernel-input-intern-table (Plan 279 / Research 313); Batch 272 +1: faulted-collective-fail-stop-no-numerics-fallback (the sonar paired-PCIe-all-reduce window, Plan 276 / Research 308 -- a
    // pipeline-thread-capacity-declared-by-launcher (the max_total_threads contract + capacity assert + offline-compile pin) +
    // producer-launch-derived-from-actual-group-size (launch extent from the stored actual group_count, never a formula) +
    // length-keyed-dispatch-cut-invariance (length-keyed boundaries select numerics: one arithmetic at every length or an explicit contract + the straddling cut oracle) +
    // tp-checkpoint-byte-agreement-hash-while-loading (identity → every-byte digest DURING the load → compare before serve) +
    // prompt-cache-branch-point-never-superseded (branch points free only by LRU) + kept-state-born-supersede-attribution (born = the keeping request's prompt length) +
    // prompt-cache-stale-invalidation-push-borrower-boundary (push expiry, reclaim at host boundaries with borrowers == 0) +
    // device-divergence-fail-closed-queue-drain (refuse + drain queued work + hold the snapshot); Batch 242 +9: the mlx-serve pack — split-prework-recompute-beats-inter-kernel-barrier + op-chain-collapse-membership-binary-search-mask + device-keyed-threadgroup-size-row-independence + admission-clones-upstream-dispatch-for-bit-order + threadgroup-cap-halving-with-order-preserving-sum + canary-admission-per-config-bit-equal-stock + prompt-form-refused-toolchain-format-gap-reopen-trigger + shared-transform-memo-on-underlying-descriptor-identity + config-cache-keyed-full-layout-not-row-count; Batch 236 +1: the mid-prefill recurrent-state capture boundary-unsplit law (splash 711f8e5+c3dcf53+985463c+79a4329, Apache-2.0 — every planned state boundary (replay point, checkpoints, junctions, shared-prefix) ends a prefill command and the engine copies the lane's state after it, costing one small extra command per turn (17-24/34-60 ms M5 Max source-reported); the fix captures the state INSIDE the command at planned rows — the scan runs as split dispatch runs between capture rows, each storing its carry+recurrent state as a prefill ending there would, fp32 exact by sequential equivalence / bf16 rounds-as-ended, ONE gate over all rows; buffers RESERVED before the command (reserve/copyState/seal, dropped-unsealed returns each buffer once); a lane's checkpoint retires only once its successor is PUBLISHED — a cancelled command keeps it, 8/8 cancelled long prompts retried from the last published checkpoint vs main's 4/8 from the first token; vLLM #60050 @ badfcdbf9 the convergence face — FlashInfer emits the boundary state in the same call, TTFT -20%/-12%/-10% c1/c4/c16, max-abs-err 5e-3 with the final state bit-identical, the 64-token grid + LCM block alignment, off-grid falls back to the split, the all-layers admission; Mamba2 #57329 + Kimi-K3 FlashKDA the same mechanism); Batch 232 +1: the warm background pass quiet-hold yield-chunking cut-invariance (TensorFold c724dd9d — a next-turn background prefill waits warm_quiet of engine quiet and is DROPPED, never queued, when other work arrives; once running it cuts into yield_rows=256-row chunks one in flight so a request waits one chunk at most, keeps the prefill state it reached when it steps aside, and chunking is bit-legal by cut-invariance 'a row's bits do not depend on where a pass is cut'; lessons/dumps/decision-row passes keep their full 2,048-row chunks and the .waits warm mode keeps the history mark the pass may never drop); Batch 227 +1: the exact-pass rows take their sub-pass chunking (lithos-metal #36 — a shape-derived chunk width breaks an N-exact reproduction promise; rows take their sub-pass's chunking, exact chunks are boundary multiples, the fold-chain clone admits only chunked chains); Batch 225 +1 (the Q1_0 tile-loader thread map, recorded late): the mmq-tile-loader thread-map-derives-from-block-geometry (the ported threads_per_row formula put 32 threads on a 4-block span — the disabled-kernel root cause); Batch 224 +1: the MoE mul_mat_id duplicate-id compact-prepass static-bound tile-descriptor dispatch (llama.cpp metal #30373 + vulkan #29998 — the cross-backend family: the dense experts-x-entry-tiles grid where 94% of tiles only launched to exit becomes a two-pass compact prepass + per-tile (expert, first-entry, valid-rows) descriptors + a host-computable static bound (full tiles + at most one partial per expert, min-clamped by n_rows) with tail early-exit; the correctness half: duplicate expert ids overflowed the fixed ne21 capacity assumption 'into the slice of the next expert'; the unconditional-store law: 'conditional stores of the divergent lanes are very slow' — the dummy lands on a never-read padding slot; register half: th_max 768 back to plain mul_mm; +2% pp on Qwen3.6-35B-A3B, ~8-16x grid shrink; the ne02 function-constant fold measured 'no measurable perf change' — the honest null); Batch 223 +3: the open-group barrier placement with the bus-first encode-order sibling axis + the arena eligibility law folded (lithos-metal — the flag on the READER orders a dependency; the swap overlaps a conflicting pair on its immediate predecessor) + the gpu-resident control loop under static ICB replay (every decision per token is GPU data; a later replay can return without doing work) + the cost-aware verify length (L = argmax E[committed]/cost[l] over a profiled table that refuses to extrapolate); Batch 220 +1: the MoE router weight fold into reduce never-materialize (prism #107 — the MUL+VIEW×n+ADD×(n−1) subgraph folds into one kernel so the weighted intermediate is never written or read; bit-identity enforced AGAINST the compiler (__fmul_rn per product + __fadd_rn left-to-right, the FMA-contraction refusal); the aliasing pair: dst over the dying weights STAGES them into pool scratch, dst over x declines; shape-exact matcher, cap 2..15 by the 32-node subgraph limit, 48-case 0.0-error suite); Batch 215 +2: the zero-anchored prompt grid chunk identity (TensorFold — a resumed pass cuts exactly where a cache-off pass cuts BY CONSTRUCTION: end() returns an off-grid start to the grid, resumability is grid-only; GB10 resumed turn 0.19–0.21 s vs 1.06–1.09 s TTFT) + the verified logits-derived outputs path independence (logprob rows read the VERIFIED target logits — drafted, non-drafted, concurrent and resumed all give the same rows by construction; float64 log-softmax oracle within 2e-6; 7%-slower disclosure); Batch 214 +1: the componentwise version guard rollover (llama.cpp #29453 — a MAJOR >= N && MINOR >= M guard evaluates false on every future major rollover (the minor resets to 0), silently un-defining the fast path it guards — a quiet performance loss, never a compile error; the repairs are the ordered guard (major > N || (major == N && minor >= M), the landed form) or the packed single compare (MAJOR * 1000000 + MINOR * 1000 + PATCH, the message's rationale); the guard-taken proof (preprocess the unit — the fast-path symbol present, the fallback symbol absent) is the only test that separates the fast path compiled in from the fallback still passing); Batch 210 +1: the expert-cache write-path regime gate (llama.cpp #29887 — the MoE expert GPU cache: small batches plan-and-evict, large batches read-if-present and never touch the LRU; the update hook rides the scheduler's host-weight split); Batch 208 +3: the fusion residual selected by identity not negation (a negated op-class predicate mispicks the never-written buffer when both ADD operands are matmul outputs — llama.cpp #30100) + the FA fast-path validated exact-shape admission with the V-as-strided-view conjuncts (llama.cpp #29171, pp8192 2.99x source-reported; the in-commit F16-scores revert rides as watch) + the headless draft forward cropped to output rows (llama.cpp #29928 — cache writes persist; prune 0.33 ms vs landed crop 2.9 ms, both recorded); Batch 207 +1: the profile-window drain -- a window opened behind
    // unrelated queued work timed that work as its own and the autotuner elected the outliers
    // (the measurement-honesty D-class member; the backend fact named once, TimestampSampling);
    // Batch 206 +2: the widening-conversion row-chunk staging budget (the 512 MiB bound + the ldc stride-respect that widens dst admission to contiguous_1, one story) + the per-thread-stream blocking-op explicit-sync escape (the legacy-default-stream serialization class; the ROCm -j re-enable rides as the hazard evidence) — both from the 10-07 staged leads; Batch 205 +3: the sibling-kernel admission-gap complement-predicate call + the stream-k work-shape-homogeneity guard + the tail-clamped row-reuse admission widening (all three from the 10-06 unstaged pool); Batch 201 +2: the deferred block release (host teardown held past the finalize seam) + the first-layer-ahead submission (69 us earlier commit; the finer-slicing negative rides in-rule); Batch 199 +1: the declared-
    // uncapturable capability axis (the expert class DECLINES graphs);
    // Batch 198 +2: the ids-path stride
    // rebind correctness law (the #258 per-slot bound) + the single-seq
    // contiguity copy elision; Batch 196 +1: the register-width topk tiled-radix fallback; Batch 195 +3: the write-only touch side queue + the atexit registration-order shutdown law + the lazy-admission reservation TOCTOU fix; Batch 194 +1: the multiwave dual-decode admission gate; was 152; Batch 192 +3: the MoE tile-picker
    // shape-truth + the descriptor-set binding memo with destroy-epoch +
    // the vendor-keyed reduction lane-partition; Batch 189 +2: the shape-bucketed
    // graph-cache LRU + the fused-serving measured-negative ledger;
    // Batch 188 +1: the shape-only\n    // row-invariant plan; Batch 177 +2: the host-gather graph
    // split + the unified-memory page-cache rule; Batch 178 +1: the
    // topology-signature graph-exec sharing rule; Batch 180 +1: the
    // row-kblock item-space flattening + host util search; Batch 181 +2:
    // the engine work-interval thread-shape pin + the in-flight-cap
    // split submission; Batch 182 +1: the post-idle residency-restore
    // touch scheduling; Batch 186 +3: the ggml-cpu tiled family -- the
    // batch-floor force escape, the dead-tail admission defect, the
    // early-admission owned transform)
    (
        KernelCategory::Dispatch,
        "D: dispatch",
        // Batch 598 (Plan 592 / Research 598):
        // indirect-dispatch-gate-stops-draft-chain-device-side — the
        // device-side draft-chain gate: all MTP draft steps in ONE command
        // buffer via indirect threadgroup counts; q4_mtp_gate compares the
        // step-k logit margin vs a two-stage threshold (hi applies after
        // step >= 3) and zeros step k+1's indirect dispatch table ON GPU —
        // the chain early-exits device-side, no host round-trip per step;
        // the contrast kin: gpu_161's specdec-gate family is HOST-side
        // thresholds, gpu_184 owns the FIXED-chain-length pricing — R5
        // owns gate-adaptive device-side truncation (compose).
        &[
            // Batch 648 +2 (Plan 668 / Research 663, the phase-attn
            // transcription): the two-moment equalization FORM + the
            // per-tier split-LSE bias, and the KV-invariant adapter
            // certificate (phase-attn d9477e7c).
            "two-moment-mmse-equalization-split-lse-bias",
            "kv-invariant-adapter-certificate",
            // Batch 650 +1 (Plan 669 / Research 664): a copy out of another
            // library's image updates that library's sync record.
            "borrowed-foreign-image-sync-writeback",
            // Batch 651 +2 (Plan 670 / Research 665): what the pool and the
            // other threads may do while a graph capture is open.
            "capture-page-pinning-addonly",
            "capture-window-process-lock",
            // Batch 633 +1 (Plan 635 T6 pool clause / Research 639 wave-2, the
            // pool remainder): the staged batch gather — workgroup batches
            // stage tile-relevant candidates by counted admission, every cell
            // consumes the staged set, the order-licensed early exit
            // (neptune swe_exact.rs).
            "staged-batch-gather-per-cell-consume",
            // Batch 627 +2 (Plan 635 T3 / Research 639, the xirtus tranche-B
            // kernel half): the change-kind version split (typed receipts, the
            // transform path never bumps structure) and the flag-discriminated
            // temporal invalidation (LEANS never wipes; the recheck knob arms
            // verification, never a blanket wipe).
            "structure-transform-version-split-refit-receipt",
            "flag-discriminated-temporal-invalidation",
            // Batch 626 +1 (Plan 613 / Research 617, the refract delta batch): the
            // target-hidden drafter-KV refresh fused into the next draft CB —
            // acceptance-census contract, coarse-2 scoped.
            "target-hidden-drafter-kv-refresh-fused-draft-chain",
            // Batch 602 (Plan 596 / Research 580, the Locals v0.2.2 delta-revisit) —
            // the constrained-decoding + serving-control tier: certification of
            // assembled parallel branches (sequential masked argmax), the OS-watchdog
            // dropped-chunk recovery, the decode+prefill mixed pass, the budget
            // completability mask, the exact finite-region enumeration, the
            // batch-invariance audit kit, per-row seeded sampling, and the shared-engine
            // failure isolation; ALL NotBenchable-by-domain (MLX serving metrics),
            // fixtures are counted G1s.
            "one-request-failure-must-not-poison-shared-engine",
            "per-row-sampling-one-pass-seeded-noise-key-isolated",
            "batch-invariance-audited-solo-identity-f32-reference-near-tie",
            "exact-few-path-regions-enumerate-argmax-truncation-certified",
            "budget-aware-mask-shortest-completions-bellman-ford",
            "decode-and-prefill-mixed-one-pass-weights-read-once",
            "metal-watchdog-dropped-chunk-rewind-reread-from-marks",
            "parallel-branch-certified-by-sequential-argmax-recompute-on-disagree",
            "indirect-dispatch-gate-stops-draft-chain-device-side",
            "indirect-encoder-primed-per-pipeline-threadgroup-pair",
            "chunk-cut-invariant-kernel-choice-opt-in",
            "static-table-ceiling-falls-back-before-lookup",
            "bulk-channel-fail-closed-no-launch-after-fault",
            "capability-reported-but-silently-wrong-gates-off",
            "secondary-cost-tiebreak-variant-selection",
            "cascade-drafter-min-yield-arbitration",
            "residency-set-dirty-flag-batched-commit",
            // Batch 504 +1 (Plan 482 / the 12-13 staged-leads slice): the
            // uniform-branch hint vs speculative code motion — a source
            // #[likely_uniform] on a branch/loop whose condition or bound
            // is plane-uniform keeps the optimizer's speculative PRE from
            // crossing the boundary (the hint checks BEFORE the divergence
            // verdict, every rewrite site preserves it); cubecl @ 6ef45d13
            // #2454. Zero prior owners of the hint/anti-speculation axis.
            // Batch 518 +2 (Plan 494, the 12-13d delta-sweep staged
            // pool): replacement-kernel-byte-parity-admission (the B+
            // LEAD — a replacement kernel's registration DECLARES its
            // predecessor and the shapes gate compares that
            // predecessor's BYTES on the same rows; the tolerance is
            // the finding; the tamper arm mandatory; the sums bound
            // re-derived from the declared accumulation; tensorfold
            // cf947754+0631267f+800c0745, Apache-2.0) + capability-gate-
            // allow-list-not-deny-fallthrough (an admission gate
            // enumerated by DENIAL routes the complement into a wrong
            // branch; the allow-list + unknown→NaN is the fix shape;
            // llamacpp 5e2a182 #34518, MIT).
            "replacement-kernel-byte-parity-admission",
            "capability-gate-allow-list-not-deny-fallthrough",
            // Batch 519 +1 (Plan 495, the 12-14 delta-sweep staged pool):
            // per-device-capability-kernel-image-split-refuses-
            // unbuildable-width — one capability axis, one build image:
            // two translation units = two JIT device images (NW 8/16),
            // a device builds only its own dpas width; the IGC crash on
            // the 16-wide kernels for acm-g10 is the crash-vs-reject
            // boundary; llamacpp 3997020 #34190, MIT.
            "per-device-capability-kernel-image-split-refuses-unbuildable-width",
            // Batch 521 +2 (Plan 497, the 12-14 staged pool kernel half):
            // simd-group-ownership-k-partition-roots — rows own their
            // SIMD groups, so the K-partition roots are FIXED per
            // projection class (the exact tiles/groups ladder), the
            // sparse tail its own row-count class, the MoE bucket path
            // guarded to the 512-expert threadgroup table, the scratch
            // sized from routed slots; tensorfold 64cbf11a.
            // batched-device-zero-single-command-buffer — N device-local
            // clears submit as ONE command buffer (one commit, one
            // wait), the fallback admission per-buffer typed
            // (availability + 4-byte alignment, VK_WHOLE_SIZE exempt);
            // tensorfold 43c8ef2f (the dispatch half; the lifetime half
            // is sec submission-outcome-unknown-retains-operands at
            // bf6e200a — compose never merge).
            "simd-group-ownership-k-partition-roots",
            "batched-device-zero-single-command-buffer",
            // Batch ~522 +2 (Plan 498, the dunno-engine transcription
            // batch; verdict d5bae679 r1 AGREE): R1 the idle-warp
            // collaborative decode reshape (B+ lead — patches/0071) +
            // R2 the typed-refusal self-healing graph cache (patches/0075).
            "idle-warp-collaborative-decode-reshape-tiny-tiles",
            "typed-graph-refusal-self-heal-cap-cooldown",
            "likely-uniform-branch-loop-hint-skips-speculative-pre",
            // Batch 485 +1 (Plan 464 / Research 498): R1 the bit-identical
            // register-tile routing above a measured row crossover —
            // admission predicate (rows ≥ 257 exclusive, stride == dims,
            // dims % 32, 16-B alignment) + SK=1 one-slice reduction-order
            // preservation; the planted R−1 control proves the byte gate
            // live; tensorfold @ 89ee4c89.
            "two-phase-pingpong-hiz-disocclusion-rescue", // Batch 501 (Plan 479 / Research 507) — the two-phase Hi-Z disocclusion-rescue law
            "firstinstance-workaround-vertex-bucketing", // Batch 501 (Plan 479 / Research 507) — the draw-arg bucketing law
            "moe-router-row-threshold-bit-identical-tile-routing",
            "gpu-indirect-multi-token-dispatch-chain", // Batch 480 (Plan 459 / Research 493) — one indirect submission replays the decode step-graph chain (1..=32, MAX_CHAIN_STEPS) tokens device-side; host bubble 1.62 -> 0.07 ms/tok, the chain-LENGTH pricing the rule's content (the D1-proven axis vs gpu_86/gpu_70/gpu_121),
            "checkpoint-replay-reaccepts-never-reverifies", // Batch 460 (Plan 444) — the replay-vs-verify routing law, llama.cpp @ a14280f #33373
            "remote-capability-reported-by-query-never-blanket-supported", // Batch 460 (Plan 444) — the proxy capability-truthfulness law, llama.cpp @ cdaf1d9 #32532
            "batch-keyed-split-count-starves-long-request", // Batch 455 (Plan 375 / Research 408) — the per-request split-count floor law
            "hadamard-rotation-lives-inside-the-offload-layer", // Batch 443 (Plan 423 / Research 455) — the offload-boundary rotation contract
            "new-quant-mode-refused-where-kernels-absent", // Batch 444 (Plan 427 / Research 459) — the new-mode dispatch-completeness refusal, the NaN+OOB CUDA witness
            "rolling-prefix-commit-min-shift-revisable-tail", // Batch 442 (Plan 431 / Research 464) — the rolling prefix-commit policy
            // Batch 430 +1 (Research 433, joshuaswarren/omarchy-mlx @
            // 52ac565 PR 604, MIT, fork-local — MLX upstream has no Vulkan
            // backend, decision content never a PR): the barrier-SCOPE
            // narrowing law — a dispatch-only hazard past the batch head,
            // transfer-free, wave-free takes the narrow COMPUTE_SHADER ->
            // COMPUTE_SHADER barrier instead of the full ALL_COMMANDS one;
            // the barrier COUNT and schedule are identical, only the scope
            // narrows (one transfer poisons the narrow path until the next
            // full barrier — the flag law). NotBenchable-by-domain.
            "compute-to-compute-narrow-barrier-transfer-guarded",
            // Batch 427 +2 (Plan 420 / Research 454): copy drafts (the
            // host's predicted/prompt tokens as drafts, every draft verified
            // as any draft — wrong window costs rows never a token; single-
            // request steps; host replays the layout fn and dies on drift)
            // and the slot-class admission ladder (small slots first so the
            // big ones stay for long requests; the later deque preserves
            // order).
            "copy-drafts-verified-never-trusted-single-request-steps",
            "smallest-fitting-slot-class-first-keep-large-for-long",
            // Batch 425 +2 (Plan 419 / Research 453, the TK 2.0 distill,
            // HazyResearch/ThunderKittens @ 67845f5fa48d + the tk-2 post,
            // MIT, ALL NotBenchable-by-platform): R1 the A− LEAD — the
            // elect.sync serialization-loop law (the assembler's election
            // loop around laneid-guarded single-thread issues collapses
            // under the ISA's election primitive, ~10% small-GEMM,
            // sm_90+; the elect_leader helpers in-source, 38 call sites)
            // + R2 the cluster-dims SM-stranding law (fixed cluster
            // attrs strand the unwired SMs — the 148/132/120/112 table;
            // preferred+minimum backfill, kernel supports both; + the
            // tmem-touch-forces-occupancy-1 sibling clause).
            "elect-sync-single-thread-issue-serialization-loop",
            "cluster-dims-strands-remainder-SMs",
            // Batch 411 +3 (Plan 410 / Research 444, mlx @ c69303b0 —
            // B410's own staged leads converted):
            // per-row-bounds-bitmask-hoisted-loader — the input-side
            // pole of the tile hoist: rows that straddle the spatial
            // edges per k-iteration (no tile predicate exists) get a
            // per-row precomputed bitmask built once in the loader
            // constructor; the hot tap loop pays two ANDs + one test,
            // zero coordinate arithmetic; the zero-pad arm is the
            // additive identity; mask_t is a 16-bit short (wS <= 15
            // per axis is the small-filter regime); composes with
            // whole-tile-inbounds (the same tile can carry both).
            "per-row-bounds-bitmask-hoisted-loader",
            // dilation-base-table-tap-odometer — the
            // congruence-subsequence precompute: each output's
            // contributing taps are {base + k·f_wgt_jump} keyed on
            // position mod f_out_jump; the host solves {base, size}
            // per phase once (the ONLY idil modulo in the lane), the
            // device iterator starts at the base and wraps to the
            // base never zero, and the table SIZES the K loop — tail
            // taps never visited; the scalar half is gpu_04's
            // derived-scalar instance (cite, never re-owned).
            "dilation-base-table-tap-odometer",
            // strided-reduce-shape-ratio-assumption-guarded-tier-ladder
            // — the four-tier ordered dispatch (small <32 / longcolumn
            // stride<32 && R>=1024 / 2pass >256 && out/32<1024 /
            // looped) where each guard is exactly the assumption its
            // tier makes, first-satisfied-wins; the widening rider is
            // longcolumn-only (32→128 at total >= 32768; 2pass fixed).
            "strided-reduce-shape-ratio-assumption-guarded-tier-ladder",
            // Batch 410 +2 (Plan 409 / Research 443, mlx @ c69303b0):
            // winograd-admission-budget-floor-routes-to-generalist —
            // the fast-conv admission law: shape conjuncts + a
            // working-set budget (recommendedMaxWorkingSetSize/4*3,
            // used subtracted first) + the amortization floor — when
            // the budget forces tiling below 32 rows per tile, return
            // 0 and the caller falls through to the implicit-GEMM
            // generalist; the unfold twin (maxBufferLength division,
            // loud single-row refusal, scratch-max-tile views) rides
            // as faces.
            "winograd-admission-budget-floor-routes-to-generalist",
            // whole-tile-inbounds-hoisted-loader-fast-path — the
            // bounds law: a tile-granularity predicate (first + BN <=
            // N) computed ONCE at loader construction buys the
            // unguarded unrolled copy on the hot posture; the input
            // loaders keep per-row guards because their predicate is
            // not a tile property — the boundary clause.
            "whole-tile-inbounds-hoisted-loader-fast-path",
            // Batch 404 +2 (Plan 403 / Research 438, mlx #4927 @ 58d91ee8):
            // windowed-parameter-nyi-gate-forces-full-work-fallback — the batch
            // LEAD: a capability gate answering not-implemented for a parameter
            // the fast path's API encodes EXACTLY (a window IS a cuDNN diagonal
            // band) routes every such call to the generic path that ignores the
            // parameter's structure — O(L²) time AND memory (133.49→0.43 ms,
            // 41.3→1.35 GB); refuse only the named-unencodable classes; the
            // clip_window vacuous-constraint complement rides in-rule. And
            // fused-vjp-ungeneric-direction-falls-back-not-throw — valid-but-
            // ungeneric gradient directions route to the composition fallback,
            // never throw; the back()→primals_size-1 role-index fix rides
            // in-rule.
            "windowed-parameter-nyi-gate-forces-full-work-fallback",
            "fused-vjp-ungeneric-direction-falls-back-not-throw",
            // Batch 362 +3 (Plan 373 / Research 406, ThreeRT): alpha-cutout
            // traversal over HW ray queries force-opaques every query and
            // walks an ORDERED RESTART past alpha-passed cutouts with per-mode
            // step budgets (shadow 64 / closest 16) and a typed exhaustion
            // answer, the epsilon distance-scaled, the vendor candidate loop
            // reserved for the live view (the R7 strict-variant ray screen
            // folded); conditional-compilation flag TOTALITY fail-closed (a
            // flag the source names that the host does not provide is a
            // compile error, never a silent off — the B129 cache-key twin's
            // flag-provision axis); and the two-tier compile degradation —
            // the CORE template fails closed, user-authored functions degrade
            // LOUD (rebuild without them + a typed reason on the user's log),
            // with the legacy-shim still-needed tripwire folded.
            "hw-rayquery-candidate-loop-loses-hits-metal",
            "wesl-variant-flag-set-total-fail-closed",
            "scene-function-compile-failure-degrade-loud",
            // Batch 354 +2 (Plan 364 / Research 398): the sgl-muse-mega
            // code-cache pair — launch-time-code-as-data-l2-warm (the GOAT
            // lead: the kernel's OWN TEXT made L2-hot from the DATA side at
            // launch, one 4-B probe load per 128-B line at the evict_last
            // policy, loads only, re-warm EVERY launch, readers spread never
            // split, the host-bound ELF-relocation range, __noinline__
            // behind-the-body placement; the ELF-retype portability caveat
            // + the same-L2-backing anti-regime carried in-rule) + the
            // dry-pass FINE arm — dry-pass-icache-warm-before-real (the
            // same instruction addresses executed effects-skipped on
            // garbage inside an existing wait window, so the real first
            // pass finds its lines in the icache; rolled-loop load-bearing;
            // the code-footprint arm lives HERE, gpu_110 keeps the kin
            // pointer; MANDATORY in-rule compose adjudication vs K1 —
            // coarse L2 arm vs fine SM-icache arm).
            "launch-time-code-as-data-l2-warm",
            "dry-pass-icache-warm-before-real",
            // Batch 345 +1 (Plan 357 / Research 389): the LocalSR
            // accelerator-backend acceptance gate — the first real input is
            // the gate (quality floor + speed margin vs the reference),
            // verdict cached per machine identity, over-ceiling inputs keep
            // the reference by policy, every failing arm keeps the reference.
            "accelerator-backend-first-tile-acceptance-gate",
            // Batch 337 +1 (Plan 346 / Research 376): the jitengine
            // declared-input pacing — a call that declares the whole
            // expert stack crosses the commit watermark on its own;
            // per-call one-expert views keep the buffer open (the
            // declared-input lever vs the cap lever, compose).
            "command-buffer-declared-input-pacing",
            // Batch 338 +2 (Plan 347 / Research 379): the TileQuant pair —
            // the address-shape law (pack sorts payloads into the
            // consumer's traversal order so the hot loop's weight address
            // IS the loop index; the quantization decision is order-free
            // so the sort is semantically free) + the direct-launch key
            // completeness (the cached compiled handle's key must cover
            // every specialization axis; partial keys silently reuse the
            // wrong handle; hook-bearing callers take the JIT path;
            // adjacent-distinct from the gpu_35 molten rule).
            "ascending-tile-arena-address-is-loop-index",
            "compiled-handle-direct-launch-key-completeness",
            // Batch 336 +1 (Plan 345 / Research 374): the graph-cache
            // coverage law -- derived bucket ladder from reachable rows,
            // pre-captured, round-UP selection, active-row padding skip,
            // counted fallbacks (vllm-rlt 444638be; gpu_57 cites the LRU
            // amortization half).
            "graph-fallback-coverage-ladder",
            // Batch 341 +2 (Plan 350 / Research 383): the graph-exec-LIFECYCLE
            // pair -- replay-group-eligibility-excludes-mutable-surface (the
            // typed-refusal admission classifier: patchable-field /
            // unknown-resource-access arms, the REFUSE-AND-FALLBACK half;
            // multi-node groups fall back until proven) +
            // patch-validity-against-declared-resource-contract (binding !=
            // contract: per-aspect patchability, declared ranges + grid
            // ceilings, the four named refusals; robbiemu/metal-graph
            // 0cd855b7 Apache-2.0).
            "replay-group-eligibility-excludes-mutable-surface",
            "patch-validity-against-declared-resource-contract",
            // Batch 323 +1 (Plan 323): the TensorFold banded launch order —
            // a pure permutation the kernel remaps so kGemmBand=4
            // consecutive row-blocks share one column tile's weights in L2;
            // output bytes unchanged (the schedule is the only thing moved).
            "banded-launch-order-shares-weight-tiles",
            // Batch 320 +1 (Plan 320): the barrier memory-class law — the scope
            // must contain every class the exchange crosses, narrowest extent
            // first (single-source disclosed; the second-instance trigger rides
            // the watch).
            // Batch 322 +1 (Plan 322): the Adreno X2 vendor-compiler law —
            // staged operands pass BY VALUE into the dp4a intrinsic + the
            // qcom_wave_pair_mode(1) scheduling attribute (the hazard comment
            // verbatim, both iq1_s and iq1_m kernels).
            "vendor-intrinsic-staged-operands-by-value-scheduling-attribute",
            "plane-storage-barrier-scope-covers-global-exchange",
            // Batch 317 +1 (Plan 317): the gfx1201 routed-density law — a
            // MoE routed-prompt kernel's tile admission keys on PAIRS-PER-
            // ITEM density (TensorFold 0c4c0613+956dff6a+fa45d4be+140ab0ff;
            // the f32 bound compared exactly in f64; the coupled bounds
            // searched together, per-cell veto + both-sides timing).
            "routed-density-pairs-per-item-keys-tile-admission",
            // Batch 310 +1 (Plan 315): the warp-per-row small-K admission law —
            // blocks-per-work-unit < threads-per-CTA idles warps 1..N; the
            // warp-per-row re-map is admitted only while blocks_per_row <=
            // warp_size (one block per lane keeps the butterfly; prism
            // 9d9efeadbdd1 #415, the b10831 tip).
            "warp-per-row-small-blocks-cta-under-load-law",
            // Batch 307 +1 (Plan 312): the mlx 9e2e8e2 #4791 rank-variant
            // indexing law — an auxiliary operand whose RANK varies (scalar
            // vs per-channel) selects an indexing VARIANT at dispatch
            // (function constant + variant-suffixed kernel + the matching
            // chunk geometry); one stride math for both ranks is silent
            // wrong indexing.
            "gate-rank-dispatch-function-constant-variant",
            // Batch 304 +1 (Plan 309 / Research 348): the parsed-artifact index is
            // untrusted input — range-check at the load boundary + address-width
            // offsets (llama.cpp #31336a).
            "parsed-artifact-index-range-check-wide-offsets-load-boundary",
            // Batch 299 +1 (Plan 304 / Research 342): the shared-round
            // stream-table consolidation — launches/forward 960 -> 60 at
            // 16 one-row streams (TensorFold 893c8d7b; bit-equal by the
            // inline-body enabler e4b874ec).
            "stream-table-consolidates-short-kernel-storms",
            // Batch 302 +1 (Plan 307 / Research 344): the whole-window
            // specialization omits the page machinery, proven never to read it
            // by the poisoned-metadata differential (TensorFold 0ecaf33).
            "whole-window-specialization-omits-metadata-poison-verified",
            // Batch 297 +1 (Plan 303 / Research 338): the pigeonhole
            // construction — when the constraint set (one logit per
            // request, logits == reqs) pins query_start_loc to arange(0,
            // n+1), CONSTRUCT it (one arange device + one host-side) and
            // delete the six-op bucketize/scatter/cumsum pipeline + the
            // D2H copy; the general path stays as the fallback.
            "analytic-constraint-prefix-sum-arange",
            // Batch 283 +1 (the prism b10819 window, Plan 287 / Research
            // 320): the layer-start look-ahead fusion — compute the
            // norm+signed-transform chain ahead of its graph position,
            // record the downstream nodes in a precomputed set the
            // evaluation loop skips; gated by the memory-overlap walk,
            // leaf-only early operands, unit use-counts, no concurrency.
            "look-ahead-fusion-precomputed-skip-overlap-walk",
            // Batch 278 +2 (the Locals conversion, Plan 282 / Research 315):
            // the grammar constraint recomputed per step ON DEVICE — one
            // thread per vocab token walks the token's bytes through the
            // automaton from the device-resident state, no V×|Q| table,
            // pipeline stays async; the host-side branch speculation —
            // prebuild the common branch while the device runs step n,
            // snapshot/restore on force, per-state frequency gate.
            "constraint-row-recompute-on-device-not-table",
            "overlapped-branch-speculation-commit-or-discard",
            // Batch 274 +1 (uzu 034294c #1002): the dimension-variant kernel family
            // collapsed to ONE kernel + a runtime layout struct over MAX-sized
            // threadgroup buffers with a compile-time budget assert.
            "hadamard-transform-runtime-specialize-bounded-max-layout",
            // Batch 277 +1 (the Humming+Chord pair, Plan 281 / Research 316):
            // the semi-static token-tile schedule — guard only the
            // possibly-empty tiles (j=0 of every block is provably populated
            // and runs UNCONDITIONALLY, giving the compiler a predicate-free
            // anchor); the populated count derives from a sentinel row-index,
            // and correctness rides the epilogue's sentinel re-mask, never
            // the guard.
            "semi-static-token-tiles-populated-count-guard",
            // Batch 272 +1 (the sonar paired-PCIe-all-reduce window, Plan 276 / Research 308):
            // the fail-stop collective policy — a custom collective whose rounding contract
            // differs from the stock backend's is fail-stop (selectors agreed bit-exact at
            // init, faults terminal + pinned, per-step output gate), never a numerics fallback.
            "faulted-collective-fail-stop-no-numerics-fallback",
            // Batch 268 +3 (the splash release wave, Plan 273): the tg/core
            // kernel-variant gate, the prefix-active split-axis
            // linearization, the sub-4.5-bpw one-lane wide-row tile.
            "apple10-narrow-grid-register-tile-threadgroups-per-core",
            "phase-scoped-command-buffer-commit-cap-raise",
            "host-scalar-kernel-input-intern-table",
            "prefix-active-split-axis-linearized-one-dimensional-grid",
            "wide-row-tile-under-bits-per-weight-floor-one-lane",
            // Batch 580 +2 (Plan 579 / Research 585, the infire kernel half):
            // the graph-node engine-assignment law + the grouped-GEMM
            // equal-cost flattened grid.
            "memset-as-compute-graph-node",
            "equal-cost-tile-flattened-schedule",
            // Batch 565 +1 (Plan 588 / Research 594, the NeuralSplice kernel
            // half): the engine-level capability-delegation refusal — probe
            // the engine's live native-speculation status, delegate, never
            // stack two drafters (R4).
            "engine-native-speculation-capability-delegation-refuses-double-speculation",
            // Batch 256 +1 (the TensorFold +988 campaign, Plan 260 / Research
            // 291): the NAMED lead — the selected-prefix relocation before
            // eviction, the overlap-safe move order, the one counted restore
            // report (3c0d6d3c + df4289c7, fixes #966).
            "glm-selected-prefix-move-before-evict",
            "pdl-admission-by-image-set-marker",
            "prefill-batch-atomic-fallback-individual",
            "teardown-takes-list-whole",
            "drain-device-work-before-free",
            "copy-source-quarantine-unproven-free-pinned",
            // Batch 249 slice 3 +2 (TensorFold B+ remainder): per-sequence
            // lazy graph capture on own buffers (3878785 — per-BINDING
            // capture set, shape-keyed, epoch-invalidated) + the one-barrier
            // tile / occupancy pair (f7336e8a — double-buffered whole-tile
            // staging, 2 blocks/SM budget).
            "per-sequence-lazy-graph-capture-on-own-buffers",
            "one-barrier-a-tile-prefetch-occupancy-pair",
            // Batch 250 slice 1 +1 (the uzu-ai envelope pool, Plan 254 /
            // Research 285): the attention route-table retirement by
            // measurement — the same evidence standard that ADDS a route
            // (a measured crossover) RETIRES it when the crossover dies.
            "attention-route-retirement-by-measurement",
            // Batch 249 slice 2 +8 (TensorFold own-rules): the launch-contract
            // pair, the cut-invariance oracle, the TP agreement protocol, and
            // the prompt-cache lifetime quartet.
            "pipeline-thread-capacity-declared-by-launcher",
            "producer-launch-derived-from-actual-group-size",
            "length-keyed-dispatch-cut-invariance",
            "tp-checkpoint-byte-agreement-hash-while-loading",
            "prompt-cache-branch-point-never-superseded",
            "kept-state-born-supersede-attribution",
            "prompt-cache-stale-invalidation-push-borrower-boundary",
            "device-divergence-fail-closed-queue-drain",
            "deferred-block-release",
            "first-layer-ahead-submission",
            "nodecode-arm-bounds-overhead-elimination",
            "profile-sol-table-before-compute-rung",
            "sub-ms-bench-boost-clock-never-engages",
            "vendor-dispatch-verify-before-outsource",
            "sm-count-block-size",
            "predicate-gated-backend",
            "pow2-block-alignment",
            "predicate-gate-div512",
            "multi-condition-predicate",
            "layer-depth-decay-schedule",
            "dual-mode-gate-transform",
            "cyclic-modality-table-selection",
            "swap-large-axis-to-x-for-workgroup-distribution",
            "no-blocking-sync-in-async-pipeline",
            "cuda-graph-scalar-via-device-pointer",
            "fold-query-tokens-for-occupancy",
            "hardcoded-fast-path-jit-specialization",
            "device-side-argmax-minimal-download",
            "hot-swap-weights-preserve-autotune-caches",
            "per-slot-uniform-buffer-write-ordering",
            "derive-params-from-global-invocation-id",
            "merge-dispatches-into-single-compute-pass",
            "batched-downloads-single-sync-cycle",
            "chunk-encoder-submits-below-driver-limit",
            "staging-packed-uniforms-encoder-ordered-copies",
            "identical-uniforms-share-single-slot",
            "per-layer-strided-grad-destination",
            "token-flattened-elementwise-modulo-shared-weights",
            "split-decay-outputs-eliminate-readback",
            "nonlinearity-forces-raw-input-buffers",
            "first-readback-pays-queue-drain",
            "pack-scalar-params-into-combined-buffer",
            "launch-unchecked-caller-owned-size-contract",
            "predicate-gated-skip-empty-workset-step",
            "share-pipeline-set-across-subsystems",
            "ragged-pack-offset-table-fused-dispatch",
            "width-invariant-superset-training",
            "static-classification-hoist-to-routing-table",
            "verify-once-at-trust-boundary",
            "order-stable-topk-via-index-sort",
            "shape-gated-warm-start-slot-copy",
            "domain-as-data-not-algorithm-fork",
            "timeout-scalar-tiebreak-decisive-outcome",
            "buffer-set-struct-two-tier-dispatch",
            "split-dispatch-expose-fused-intermediate",
            "hybrid-cpu-elementwise-gpu-throughput-sync-points",
            "op-major-backward-loop-inversion-batch-sequence-axis",
            "side-branch-operand-residency-matches-mutation-lifetime",
            "activation-checkpoint-as-handle-clone-deferred-batch-readback",
            "training-forward-shed-decode-loop-shape",
            "sibling-dispatches-before-any-readback",
            "independent-cpu-work-fills-dispatch-read-window",
            "lm-head-loss-positions-only",
            "materialized-fast-path-bulk-slice-accessor",
            "env-flag-resolved-once-not-per-dispatch",
            "batched-read-slot-membership-decided-at-launch",
            "entrypoint-variants-share-layer-body",
            "pipeline-layer-boundary-device-handle",
            "per-position-scalar-factored-gemv-collapse",
            "refine-loop-invariant-prefix-elision",
            "runtime-identity-gate-cached-verdict-elides-side-projection",
            "empty-slice-sentinel-launders-shape-violation",
            "share-cube-size-const-between-kernel-and-launcher",
            "serialize-container-canonical-order",
            "size-gate-covers-every-cost-factor",
            "shared-producer-prefix-extract-once-per-input",
            "phase-split-per-position-data-liveness-row-storage",
            "buffer-length-derived-from-allocation-not-binding",
            "concurrent-context-init-needs-process-wide-lock",
            "gpu-api-thread-affinity-snapshot-metrics",
            "tile-loop-back-edge-needs-multi-tile-bitexact-gate",
            "captured-graph-bakes-buffer-addresses",
            "mid-pipeline-device-alloc-is-implicit-sync",
            "capture-region-dispatch-only",
            "same-input-gemv-segments-single-launch",
            "same-input-gemv-weight-concat-at-upload",
            "barrier-free-per-dependency-wait-from-loop-counters",
            "shared-counter-decode-producer-progress",
            "shared-activation-quantize-memo-per-eval",
            "vendor-batched-gemm-contiguity-staging",
            "ordered-lhs-skip-smem-fragments-as-second-buffer",
            "interleave-loads-between-tile-matmuls",
            "dispatch-cost-sequential-measurement-not-single-op",
            "cross-lane-column-packed-projections",
            "identity-keyed-graph-retention-stable-arena",
            "fail-closed-multi-resource-commit-transaction",
            "work-scaling-probe-launch-bound",
            "pad-tail-to-fixed-tile",
            "reduction-restructure-needs-source-owned-comparator",
            "cross-run-profiles-key-on-content-not-stat-triplets",
            "fill-gate-speculation-until-working-set-resident",
            "decayed-frequency-eviction-recency-tiebreak-route-protection",
            // Batch 357 +1 (Plan 367 / Research 401): the moeshift
            // two-tier admission gate — a recent victim demotes into the
            // protected tier ONLY if its decayed score beats the weakest
            // protected entry; refusal reuses the recent slot in place;
            // promotion/demotion are metadata flips over ONE physical
            // slot set (zero bytes moved). The decayed-demand core is a
            // B94 positive instance (the rule above) — the gate + the
            // no-move economy are the claim. DROP-ALLOWED grade.
            "protected-tier-score-gated-admission",
            "defer-promoted-write-to-first-consumer-dispatch",
            "rollback-snapshot-covers-all-mutable-state",
            "scratch-bank-isolates-one-shot-operands-from-hot-cache",
            "sort-consumer-routes-by-physical-slot",
            "row-addressable-operand-index-not-full-tensor-map",
            "wide-row-copy-tile-rows-across-workgroups",
            "monomorphic-hot-caller-last-hit-memo",
            "in-place-write-through-input-emits-fence-consumer",
            "residency-set-wired-once-post-warm-persistent-footprint",
            "container-rebind-over-retrace-for-churn-survival",
            "shape-class-keyed-capability",
            "wavefront-overlap-pair-ceiling",
            "request-shape-decline-mirror-completeness",
            "backing-provenance-causal-shadowed-extent-widen",
            "dispatcher-eligibility-predicate-lags-kernel-capability",
            "sibling-kernel-admission-gap-absorbed-by-generalist",
            "work-splitting-requires-work-shape-homogeneity",
            "tail-clamped-row-reuse-widens-fast-kernel-admission",
            "concurrent-dispatch-dependency-level-barriers",
            "pipelined-token-slot-ping-pong-submit-ahead",
            "a8-activation-route-stability-guard",
            "prefix-reuse-key-must-mirror-the-restore-predicate",
            "request-arrival-work-asks-reuse-state-first",
            "serving-raises-only-behind-strict-flag",
            "derived-key-single-constructor-parity-test",
            "vendor-fused-op-instantiation-check",
            "prefill-chunk-command-buffer-capacity-coupled",
            "captured-graph-init-unconditional-and-stream-ordered",
            "batch-invariance-locks-reduction-geometry",
            "grid-dependency-wait-scoped-to-dependent-operands",
            "refine-by-rescan-prefix-filter-vs-buffered-ties",
            "ane-bank-split-ladder",
            "carried-state-reduction-stays-scalar",
            "ordinal-map-exact-tail-selection",
            "complete-coverage-scatter-collapses-operand-to-dense",
            "env-gate-reaches-and-arms-the-scored-process",
            "dispatch-cliff-bitexact-shape-confinement",
            "readout-trim-needs-committed-id-coverage",
            "dead-output-rows-state-append-only-path",
            "scratch-sizing-shares-dispatch-eligibility-predicate",
            "shader-shape-cutover-keys-on-resource-block-ratio",
            "same-input-folded-transform-memo-per-build",
            "speculation-scheduler-break-even-flip",
            // Batch 398 +1 (Plan 398 / Research 432, ddalcu/mlx-serve @
            // 96311b26 MIT): the speculation gate's DENOMINATOR law.
            "specdec-gate-metric-normalized-by-drafts-per-round",
            "specdec-gate-threshold-arch-normalized",
            "specdec-gate-sticky-decline-tail-match-re-enable",
            // Batch 398 +1 (same batch, the LEAD): the IOGPU
            // interactivity-preemption dispatch budget.
            "io-gpu-preemption-dispatch-budget",
            // Batch 398 +1 (same batch): the verify-width routing laws
            // (named scalars / supported-width list / fp32-dequant truth).
            "verify-width-named-scalars-supported-width-list",
            "new-syntax-family-enumerates-every-keyed-surface",
            "one-time-dense-repack-keyed-sync-publish",
            "sustained-load-drift-interleave-protocol",
            "sentinel-operand-encoding-routes-fused-kernel",
            "host-gather-splits-the-graph-and-the-split-is-the-separable-price",
            "unified-memory-page-cache-is-device-allocatable",
            "graph-exec-update-gated-by-captured-topology-signature",
            "row-kblock-item-space-flattening-host-util-search",
            "engine-work-interval-performance-core-pin",
            "split-submission-in-flight-cap-overlap",
            "idle-gpu-residency-restore-overlapped-behind-queued-work",
            "regime-batch-floor-force-escape",
            "unified-admission-dead-tail",
            "owned-input-transform-early-admission",
            "shape-only-plan-row-invariant-kernel",
            "shape-bucketed-graph-cache-lru",
            "fused-serving-stack-measured-negative-ledger",
            "tile-picker-input-from-dispatch-grid-partition",
            "descriptor-set-binding-memo-destroy-epoch",
            "vendor-keyed-reduction-lane-partition-subgroup-request",
            "first-command-buffer-fresh-buffer-mapping-split",
            "deadline-bounded-poll-of-submitted-completion-event",
            "readback-domain-excludes-cold-tap-copies",
            "adoption-staged-leading-layers-gpu-idle-fill",
            "seed-first-command-buffer-earliest-submission",
            "adoption-trial-rotate-operands-per-launch-dram-streaming",
            "multiwave-dual-decode-admission-gate",
            "write-only-touch-side-queue",
            "atexit-registration-order-shutdown",
            "lazy-admission-reservation-atomic-register",
            "register-width-topk-falls-back-to-tiled-radix-select",
            "ids-path-rebinds-stride-meaning",
            "single-seq-slice-contiguity-copy-elision",
            "declared-uncapturable-expert-declines-graphs",
            "widening-conversion-row-chunk-staging-budget",
            "per-thread-stream-blocking-op-explicit-sync",
            "profile-window-drains-queued-work-before-open",
            "fusion-residual-selected-by-identity-not-negation",
            "fa-fast-path-validated-exact-shape-admission-v-as-strided-view",
            "headless-draft-forward-crops-to-output-rows-cache-writes-persist",
            "expert-cache-write-path-regime-gated",
            "componentwise-version-guard-rollover-silences-fast-path",
            "zero-anchored-prompt-grid-chunk-identity",
            "verified-logits-derived-outputs-path-independence",
            "moe-router-weight-fold-into-reduce-never-materialize",
            "barrier-on-reader-open-group-conflict-swap-overlap",
            "gpu-resident-control-loop-static-icb-replay",
            "cost-aware-verify-length-survival-cost-table",
            "mmq-tile-loader-thread-map-derives-from-block-geometry",
            "moe-duplicate-id-compact-prepass-static-bound-tile-dispatch",
            "exact-pass-rows-take-their-sub-pass-chunking",
            "warm-background-pass-quiet-hold-yield-chunking-cut-invariance",
            "occupancy-keyed-value-split-register-budget-ladder",
            "mid-prefill-recurrent-state-capture-boundary-unsplit",
            "split-prework-recompute-beats-inter-kernel-barrier",
            "op-chain-collapse-membership-binary-search-mask",
            "device-keyed-threadgroup-size-row-independence",
            "admission-clones-upstream-dispatch-for-bit-order",
            "threadgroup-cap-halving-with-order-preserving-sum",
            "canary-admission-per-config-bit-equal-stock",
            "prompt-form-refused-toolchain-format-gap-reopen-trigger",
            "shared-transform-memo-on-underlying-descriptor-identity",
            "config-cache-keyed-full-layout-not-row-count",
            // Batch 251 +1 (the Yukon conversion, Research 284):
            "topk-chunk-partial-lists-head-only-kway-merge",
            // Batch 253 +1 (the upstream window, Research 288):
            "loop-back-edge-scratch-war-trailing-warp-barrier",
            // Batch 254 +1 (the #30795 moe_reduce aliasing refusal, Research 289):
            "fused-read-write-dst-input-overlap-refusal",
            // Batch 261 +1 (PrismML ec1ee3a #307, Plan 265 / Research 297):
            // the quantized K/V branch lacked the F16 branch's GQA>4 ratio
            // rule (1.21-2.95x at long context on the league model); the
            // the widening carries the IN-PLACE PRECONDITION kv_native_supported.
            "dtype-branch-dispatch-parity-in-place-precondition",
            // Batch 286 +1 (the burn/cubek remainder, Plan 291 / Research
            // 321): the blueprint minimality include/exclude law — what may
            // enter a compile-time specialization key at all.
            "blueprint-minimal-compile-specialization-key",
            // Batch 295 +2 (the b10826 open leads, Plan 300 / Research 333):
            // the conv-chain graph fusion (gather relocated into the CONCAT
            // launch, the CPY write-back folded backward, the done-set skip
            // — the B283 look-ahead's BACKWARD twin) + the replay-time
            // host-scan skip (the compat proof memoized on the post-proof
            // uid token; the consumer map built only where its readers run).
            "gdn-conv-chain-fusion-gather-relocation-done-set",
            "graph-replay-skips-host-node-scans",
            // Batch 319 +4 (Plan 319): the 10-30 staged kernel_opt pool —
            // the ICB replay degradation + its private-copy rewrite, the
            // nested profile windows (committed-since-open), the draft
            // chance riding the pick word, the tiny-projection aux-stream
            // overlap (size-gated, capture-only, event-fenced).
            "metal-icb-replay-rewrite-private-copy",
            "profile-window-nests-committed-since-open",
            "glm-top1-chance-rides-pick-word",
            "tiny-proj-aux-stream-overlap-size-gated",
            "route-bound-at-construction-hot-closure-shape-predicate-only",
            // Batch 417 +1 (Plan 413 / Research 448, NVIDIA/cuda-rust @
            // f35d6ccc2e): the launch-contract three-way placement law —
            // host-checkable preconditions checked ONCE at dispatch
            // (checked u64 arithmetic), device-provable properties stay
            // in-body; zero owner of the placement axis before.
            "launch-invariant-guard-checks-once-at-dispatch",
            // Batch 419 +3 (Plan 415 / Research 450, NVIDIA/cuda-rust
            // cuda-async @ f35d6ccc2e): the completion-reactor trio — R1
            // the flag-write notification amortization (ONE scanner over a
            // 1024-slot pinned slab vs the per-op driver host-func hop, the
            // in-source fallback ladder + A/B env), R2 the dead-producer
            // retirement (signal/wake state pair, wake-without-complete,
            // the error resolves at the waiter's own poll; rate-limited +
            // capture-gated probing), R5 the wait-site spin ahead of the
            // completion-callback registration (budget = measured Q3, the
            // sticky query error is the future's error); ALL
            // NotBenchable-by-domain; gpu_60/118/148 + entries_13
            // compose-not-merge in-rule.
            "flag-write-completion-reactor-amortizes-notification",
            "wake-without-complete-fault-resolves-at-waiter-poll",
            "bounded-inline-spin-before-completion-registration",
            // Batch 421 +6 (Plan 416, the B419 T0b staged lane, the
            // cuda-async non-reactor residue): the six Dispatch laws.
            "frame-confusion-unrepresentable-distinct-atom-variants",
            "thread-local-take-restored-on-every-exit-path",
            "sticky-driver-mode-ends-before-panic-resumes",
            "memoized-device-value-reorders-consumer-stream-on-handoff",
            "graph-capture-bans-allocating-ops-replay-readdresses",
            "once-executor-unwind-settles-failed-waiters-released",
            // Batch 474 T2 +5 (Plan 452 / Research 486, the perence serving-engine tranche 2):
            // desc-batched-gpu-copy-replaces-memcpy-fanout (one 128-bit launch replaces up to
            // 57,862 tiny DtoD memcpys; op-count batching unowned beside gpu_07)
            "desc-batched-gpu-copy-replaces-memcpy-fanout",
            "deterministic-scan-tie-rank-replaces-atomic-compaction",
            "block-bounded-topk-prune-max-vs-kth-vector-compare",
            // Batch 496 +1 (Plan 473 / Research 505, tensorfold @ b9adcc3b7): the
            // group-limited route admission law — typed pre-launch route contract,
            // template-default SASS identity, near-tie oracle skip; the mechanism
            // (top-2-sum group scoring) is entries_gpu_104's, cited never re-owned.
            "group-limited-selection-typed-route-refusals-sass-identity",
            // Batch 499 +1 (Plan 476, vllm 6f7845a9 #70394 + 595f3236 #73607): the
            // cluster-census admission law — the 8-CTA cluster form admitted per
            // (device, TopK, dtype) by a MEASURED cudaOccupancyMaxActiveClusters
            // census cached count+1 (0 = not queried), error-no-cache re-query,
            // all-rows-co-reside admission; the acquire-mbarrier sync twin rides
            // the same entry. gpu_94's SM-arithmetic admission genus compose-cited.
            "cooperative-topk-cluster-occupancy-admission",
            // per-key-capture-failure-tracker-bounded-retry (per-(bucket,mode) capture-failure
            // ledger, bounded retry, success-clears; composes graph-fallback-coverage-ladder)
            "per-key-capture-failure-tracker-bounded-retry",
            // spec-graph-stage-partial-capture-completes-on-replay (masked rounds capture
            // stages 0/1/3; the first unmasked round completes stage 2)
            "spec-graph-stage-partial-capture-completes-on-replay",
            // pinned-tail-vmm-chunk-for-graph-dummies (rule-vs-face DECIDED RULE at authoring
            // — one tail chunk + growth/reclaim clamps in the elastically remapped pool)
            "pinned-tail-vmm-chunk-for-graph-dummies",
            // schmitt-hysteresis-around-online-breakeven (face-or-rule DECIDED RULE — the
            // switching discipline vs gpu_29's engagement economics)
            "schmitt-hysteresis-around-online-breakeven",
            // Batch 479 +1: dual-slot-recurrence-state-replay-ring-partial-accept (the committed/working dual-slot recurrence state: full accept promotes by pointer swap, partial accept replays from inline-captured scalars, uncaptured refuses; BENCHABLE-shaped, cell pre-registered, catonooka/nefon @ 19af3c85d MIT, Plan 458 / Research 492)
            "dual-slot-recurrence-state-replay-ring-partial-accept",
            // Batch 490 +1 (Plan 469 / Research 502): frozen-reference-routing-for-training-side-probes (the training-side probe lane — the probe replays the reference pass's Top-8 sets so the measured KL is systematic drift, never routing-avalanche jitter; the --route-ab A/B is the diagnostic contract: frozen KL ~ scale², live KL saturates; the SERVE-side cousin a8-activation-route-stability-guard cited in-rule, never merged; raspy135/Tsuki @ 30ff7fea MIT, NotBenchable-by-domain)
            "frozen-reference-routing-for-training-side-probes",
            // Batch 493 +1 (Plan 472, the 11-13 kernel remainder slice):
            // plane-launch-capped-grid-stride-walk-amortizes-launch-startup
            // (the cubecl 572df66ce #2143 capped plane-launch law — a plane
            // walks tiles grid-stride so the launch stops STARTING planes;
            // the cap is a min over the natural count, the capped walk stops
            // at the last tile, the one-axis precondition refuses loud;
            // spin-barrier-needs-co-residency-capped-launch cited both
            // directions — the cap knob shared, the motive disjoint).
            "plane-launch-capped-grid-stride-walk-amortizes-launch-startup",
            "mapped-host-ring-peer-handoff",
            "prediction-carry-verifier-topk-seeds-next-draft",
            "depth-marginal-tree-parent-conditioned-rescore",
            // Batch 543 +1 (Plan 521 / Research 521): the kind-homogeneous
            // batched verify routing law — all rows share one sampler kind →
            // ONE masked batched pass; mixed kinds → the unchanged per-row
            // loop (per-row NON-atomic fallback). jundot/omlx PR #6203
            // @ 63e3e6d9, Apache-2.0. The masking mechanics fold as clauses
            // citing entries_87/gpu_126; F1/F2 faces landed on their owners.
            "sampler-kind-homogeneous-batched-verify-masked-fallback",
        ],
    ),
    // E: Parallelism patterns (111 rules [Batch 627 +1 (Plan 635 T3 / Research 639, the xirtus tranche-B kernel half): graph-colour-gauss-seidel-dispatch-waves (the GRAPH-COLOUR wave schedule — colour the dependency graph once at asset time (degree-desc id-asc greedy, epoch-stamped marks), pack CSR, one colour per dispatch wave ascending, race-free with no locks; the validator runs at asset time because a colouring bug is a silent race; genny 2c9d0e028e14 GPL-3.0-only transcription-only); prior Batch 553 +2 (Research 556): owner-computes-split-selection-exchanges-score-bits (the rank-split argmax stays bit-exact when every candidate's score is computed ONCE by its OWNER rank from positionally derived noise, the exchange carries exact f64 score bits with the id bit-cast inside the f64 transport, and the pick is a strict total order score-desc/lower-id; tensorfold 0482f049, Apache-2.0) + selection-agrees-before-packed-exchange (a selection-derived VARIABLE-LENGTH exchange is layout-unsafe until the ranks allGather the selections and every rank packs ONE owner's plane — per-owner lens diverge at a near tie while the total can agree, so the fabric moves the corrupt stream silently; the dense fallback past the agree scratch; tensorfold eb96eaf3, Apache-2.0)]; prior Batch 425 +1: chunk-tier-stable-segmentation-under-host-parameter-variation (the tier-stable segmentation law — the pure-grid rule's SEGMENTATION-side twin; TensorFold 9f943b43+9651da0b, Apache-2.0); Batch 474 T2 +1: green-context-sm-partition-safety-gates, NotBenchable-by-platform, Plan 452 / Research 486; prior Batch 437 +2: few-outputs-split-second-pass-break-even + class-relative-split-cap-min-partition-work (Plan 421 / Research 463); Batch 427 +2: gumbel-noise-keyed-seed-position-id-shared-draft-verify (the draft/verify noise-coupling law — same g(seed, position, id) both rows, tokens unchanged, acceptance count moves; Plan 420 / Research 454) + topology-keyed-collective-hop-count-bits-frozen (ring-direct on a switch: same buffers/flags/sum order, bits frozen, bootstrap agreement check, the micro→engine discount stated; Plan 420 / Research 454, NotBenchable-by-domain); [HEADER DRIFT REPAIR, disclosed at Batch 419: this header sat at 99 through B417's +1 — the measured truth before this batch was 101, repaired to measured truth + this batch's +1 = 102 here, the B310-era pin-drift class]; Batch 400 +1: parked-waiters-release-off-worker (the mvm 60c42deb transcription, Plan 400 / Research 435 — waiter custody off the runnable queue + the second parked budget, PARK_STALL fail-closed)); Batch 333 +2: fail-stop-deadline-trap-bounded-cross-rank-wait (sgl-nvidia-mega c396f2ab — the co-resident-launch fail-stop ENFORCEMENT law: %globaltimer deadline on a poll subset every 1024 spins, out-of-line store-to-faulting-address-then-trap, watchdog-derived deadline compiled into every reachable wait path, no partial output; gpu_118 policy + gpu_60 host-poll compose, the enforcement layer was unowned) + peer-mailbox-rotation-depth-reader-residency-plus-one (the cross-launch peer-mailbox recycling law: rotation depth = proven reader residency + 1, never-zero per-writer epoch from per-CTA launch counts, one atomic-width {tag, payload} record, zero-init reads empty; gpu_61 counter-gated rings + gpu_138 scheduler fences compose); Batch 317 +1: row-owns-output-k-full-reduce-exchange-carries-no-arithmetic (the TensorFold e06a6eef+fccb46ac rank-partition law — partition by OUTPUT rows so the exchange is a pure copy, the no-arithmetic exchange contract, the fault reified into the shared id word so every rank refuses together, keepIfAll wire votes; the 'distributed' next-category candidate RECORDED in-rule, Plan 317); the header sat at measured truth 95 (repaired at Batch 310 — the Research-353-flagged drift class); Batch 310 +1: barriers-declared-before-slots-one-free-run (cubecl 4549408 + 07cd07a, the Stages::free atom — SMEM declaration order is an allocation-fragmentation control: persistent barriers first as one run, transient slot data after, or the freed space is pieces that fit nothing, 64->131 KiB past a 99 KiB ceiling, Plan 315); Batch 303 +1: quad-lane-softmax-two-shuffle-16b-store (the splash cabbad27 fused-row quad — four lanes per row, two xor shuffles for max+sum, one 16-byte bf16 store per lane), Plan 308 / Research 345); Batch 299 +1: mma-window-admission-output-width-occupancy-floor (the TensorFold 85571acb width floor — the admission family's starvation-FLOOR pole), Plan 304 / Research 342); Batch 281 +1: all-threads-reach-workgroup-barrier-no-pre-barrier-return (the #26631 patch-4 webgpu face — arrival universality, the gate moves to the post-barrier stores, Plan 285 / Research 318); Batch 277 +1: stream-k-tail-sequenced-deterministic-lockword-reuse (the Humming+Chord pair, Plan 281 / Research 316); Batch 272 +2: ipc-peer-mapping-collective-teardown-pin-on-failure + relaxed-spin-acquire-confirm-metadata-flag-wait (the sonar paired-PCIe-all-reduce window, Plan 276 / Research 308 -- the cross-process mapping teardown as a pinned-order collective whose failures pin to process exit; the two-tier relaxed-spin/acquire-confirm wait with three-way fault classification + deadline + backoff + interleaved peer-fault poll); Batch 268 +1: splitk-tier-ladder-per-tier-ceiling-min-partition-inputs (the splash wave — split-K depth from a tier ladder of occupancy triggers with per-tier ceilings and partition-input floors, ceiling 16 tier-keyed, reassociation disclosed); Batch 253 +1: stream-k-grid-capped-at-useful-work-quanta (the MMQ Stream-K #30553 grid cap — min(nsm, nwork) with nwork = tiles * ceil(K/K_vram), never below the SM default, never an empty-range block; fixup sizing rides the capped grid; the ceiling side stays the B58 measured null); Batch 249 slice 3 +3: per-stream-buffers-by-value-seg-kernel-copies (da676b0d) + fill-foreground-then-fewest-remaining-tokens (c4d07a54) + pool-wait-bound [STALE-COMMENT REPAIR at Batch 253 — this header read 79 through B249's +3; the tests table pinned 82]; Batch 242 +2: the mlx-serve pack — spec-tree-parents-first-walk-register-restart-states + tree-attention-partial-share-tail-walk-ordered-merge; Batch 240 +1: the subgroup tail-lane clamp law (llama.cpp #30421 — every lane of a collective stays LIVE, its loads CLAMP to a valid row (gid_s = min(gid, LINE_STRIDE_A - 1)) at every read site, only its stores gate on the real bound; the pair/splitk store splits into per-element guards); Batch 223 +2: the bounded cross-worker barrier protocol polling fan-in ladder (lithos-metal — serial/simd/wide/leader-release variants, monotone epochs, the 1M-spin loud-fail bound) + the own-slice coprime-stride steal with the claimant-invariance fence elision (gated on measured skew — none of the dense targets' ops qualifies); Batch 215 +1: the staggered segments two-queue fences (TensorFold — cross-queue segment overlap: one MTLFence a segment + an MTLEvent between, the 4,096-row gate, the structural fan-out ceiling, TTFT −5..−8% from 8k); Batch 201 +2: the env-polarity migration hazard (2 flips in ~40 envs, audit method in-rule) + the gather signed-index wrap semantics (the WALKROWS face); Batch 197 +2: the composed-backward A− GOAT lead (tiled library GEMMs through a bounded materialized tile — the fused kernel lost, closed PR #3241) + the threadgroup-scope reduction single-writer; Batch 195 +1: the cross-queue output-retention-until-completion rule; Batch 194 +1: the parity stage-ownership scale lane; was 65; Batch 178 +2: the warp-role
    // specialization by query width + the row-slice epilogue rule;
    // Batch 180 +1: the fixed-order interleaved-accumulator epilogue;
    // Batch 182 +2: the draft-block KV-split simdgroup exchange + the
    // redundant small reduction; Batch 187 +1: the chunk-downsize
    // work-stealing microtile-floor ladder)
    (
        KernelCategory::Parallelism,
        "E: parallelism",
        &[
            // Batch 647 +1 (Plan 666 / Research 662, the leads-1230 kernel
            // slice): the short-axis arg-reduce admission — one thread per
            // output, sequential K, no cross-lane stages (mlx 5112022c4).
            "short-axis-argreduce-one-thread-per-output",
            // Batch 627 +1 (Plan 635 T3 / Research 639, the xirtus tranche-B
            // kernel half): the graph-colour wave schedule — one colour per
            // dispatch wave ascending, race-free with no locks, the plan CSR
            // packed and the validator run at asset time.
            "graph-colour-gauss-seidel-dispatch-waves",
            // Batch 459 +1 (Plan 443, the 12-02 delta-sweep staged pool
            // slice A): tier-stable segmentation — a kernel TIER keyed on
            // chunk SIZE places its size-class boundaries at FIXED row
            // positions (align grid + the sub-small remainder as a chunk
            // of its own) so the same rows take the same tier at every
            // Batch 553 (Research 556): the split-exchange pair —
            // owner-computes + exact score-bit exchange + the pinned total
            // order (0482f049), and the agree-the-selection-before-packing
            // law with the dense fallback (eb96eaf3).
            "owner-computes-split-selection-exchanges-score-bits",
            "selection-agrees-before-packed-exchange",
            // Batch 425 +1: the tier-stable segmentation law — a kernel TIER
            // keyed on chunk SIZE places its size-class boundaries at FIXED
            // row positions (align grid + the sub-small remainder as a chunk of
            // its own) so the same rows take the same tier at every
            // host chunk width; the pure-grid rule's SEGMENTATION-side
            // twin, corroborated by the same commits; TensorFold @
            // 9f943b43+9651da0b, Apache-2.0.
            "chunk-tier-stable-segmentation-under-host-parameter-variation",
            // Batch 427 +2 (Plan 420 / Research 454): the Gumbel noise
            // keyed (seed, position, id) shared by draft + verify rows
            // (sampled specdec stays lossless) and the topology-keyed
            // ring-direct transport (hop count changes, sum order and
            // every bit frozen; bootstrap agreement checked).
            "gumbel-noise-keyed-seed-position-id-shared-draft-verify",
            "topology-keyed-collective-hop-count-bits-frozen",
            // Batch 337 +1 (Plan 346 / Research 376): the jitengine
            // position-pure grid — the chunk grid is a pure function of
            // the row's own position, never of request capacity, so a
            // verify row equals the M = 1 pass at its position across
            // every grid change; PASS_M1 verify twin in-construction.
            "verify-parity-position-pure-grid",
            // Batch 333 +2 (Plan 341): the sgl-nvidia-mega distill —
            // the co-resident-launch fail-stop enforcement law (the
            // deadline's only sound action is a deliberate device
            // fault; gpu_118 + gpu_60 compose) and the cross-launch
            // mailbox rotation law (depth = residency + 1, never-zero
            // epochs; gpu_61 + gpu_138 compose).
            "fail-stop-deadline-trap-bounded-cross-rank-wait",
            "peer-mailbox-rotation-depth-reader-residency-plus-one",
            // Batch 400 +1 (Plan 400 / Research 435): the mvm waiter-
            // custody law — version-waiters park OFF the runnable queue
            // (no block, no queue cell) on the variable's lock-free list,
            // released by the publisher's detach-all, under a SECOND
            // parked budget so a publisher is never blocked behind
            // waiters; over-budget is the explicit PARK_STALL.
            "parked-waiters-release-off-worker",
            // Batch 317 +1 (Plan 317): the rank-partition law — a rank-split
            // matmul partitions by OUTPUT rows so the exchange copies
            // whole rows with no arithmetic, and a fault reifies into the
            // shared id word so every rank refuses together (TensorFold
            // e06a6eef + fccb46ac; the 'distributed' next-category
            // candidate recorded in-rule).
            "row-owns-output-k-full-reduce-exchange-carries-no-arithmetic",
            // Batch 310 +1 (Plan 315): the SMEM declaration-order fragmentation
            // law — persistent barriers declared FIRST as one run, transient
            // slot data after, or the freed space is pieces cut apart by live
            // barriers that fit nothing (cubecl 4549408 + 07cd07a, the
            // Stages::free atom, 64->131 KiB past a 99 KiB ceiling).
            "barriers-declared-before-slots-one-free-run",
            // Batch 304 +4 (Plan 309 / Research 348): the delta pool's parallelism
            // set — concat row-space split + the Metal grid-ceiling slice
            // (llama.cpp), the CUDA gridDim.z silent-zero chunk (vllm), the
            // statistic-producer single-threadgroup row split (lithos).
            "concat-row-space-thread-split-not-singleton-outer-dim",
            "grid-ceiling-sliced-dispatch-per-slice-buffer-rebind",
            "silent-zero-launch-row-chunked-past-grid-z-ceiling",
            "statistic-producer-row-split-single-threadgroup",
            // Batch 303 +1 (Plan 308 / Research 345): the splash fused-row
            // quad — four lanes per row, two xor shuffles for max+sum, one
            // 16-byte bf16 store per lane.
            "quad-lane-softmax-two-shuffle-16b-store",
            // Batch 299 +1 (Plan 304 / Research 342): the MMA-window
            // output-width occupancy floor — rows >= 8 AND n >= 4096 per
            // matrix (TensorFold 85571acb; the admission family's
            // starvation-FLOOR pole).
            "mma-window-admission-output-width-occupancy-floor",
            // Batch 281 +1 (the upstream llama.cpp trio, Plan 285 / Research 318):
            // workgroup-barrier participation is group-universal — no lane
            // returns before the barrier; the work-presence gate moves to the
            // post-barrier stores (the pre-barrier return is a group hang).
            "all-threads-reach-workgroup-barrier-no-pre-barrier-return",
            // Batch 272 +2 (the sonar paired-PCIe-all-reduce window, Plan 276 / Research 308):
            // the cross-process IPC-teardown collective law (importer close -> barrier ->
            // owner dispose, failure pins to process exit, destructors never join) and the
            // two-tier metadata-flag wait (relaxed spin -> same-word acquire confirm ->
            // ordered companion verify, three-way fault classification, deadline + backoff
            // + interleaved peer-fault poll).
            "ipc-peer-mapping-collective-teardown-pin-on-failure",
            "relaxed-spin-acquire-confirm-metadata-flag-wait",
            // Batch 277 +1 (the Humming+Chord pair, Plan 281 / Research 316):
            // the deterministic stream-K tail: sequenced, not atomized —
            // serial chain (<=3 slices, ordered adds, the lock enforces order
            // so the add need not be atomic) vs counter (>3, slice 0 anchors
            // the tile), k=0 adds every partial in CTA order and rounds ONCE,
            // FP32 partials buy cross-launch determinism at a measured cost,
            // and both protocols leave the lock word at 0 for no-reset reuse.
            "stream-k-tail-sequenced-deterministic-lockword-reuse",
            // Batch 268 +1 (the splash release wave, Plan 273): split-K depth
            // from a tier ladder of occupancy triggers with per-tier ceilings
            // and partition-input floors.
            "splitk-tier-ladder-per-tier-ceiling-min-partition-inputs",
            // Batch 249 slice 3 +3 (TensorFold B+ remainder): per-stream
            // by-value seg kernels, copies-not-shared-body (da676b0d), the
            // fill-order SRPT-under-classes comparator (c4d07a54), the
            // bounded-bypass admission queue (1eaa2c53).
            "per-stream-buffers-by-value-seg-kernel-copies",
            "fill-foreground-then-fewest-remaining-tokens",
            "pool-wait-bounded-bypass-later-fitting-goes-first",
            "env-polarity-migration",
            "gather-signed-index-wrap-semantics",
            "spill-fragility-law-accumulator-regcap-cliff",
            "tile-shrink-occupancy-pays-feed-economics",
            "left-right-fold-pair-proves-associative-combine",
            "defensive-sync-peephole-tile-body-scope",
            "splitk-atomic-free-contention-threshold",
            "splitk-width-shape-need-gate",
            "setmaxnreg-fit-gate-elected-arrive",
            "split-k-atomic-arm-legality",
            "multiplexed-grid-axis-partition-modes-exclusive",
            "multi-dim-grid-launch",
            "block-count-clamp",
            "backward-as-conjugate",
            "reverse-scan-via-double-flip",
            "pairwise-distance-decay-matrix",
            "softmax-topk-renormalize-scatter",
            "split-reduction-scalar-prepass",
            "single-plane-sufficient-reduction",
            "broadcast-uniform-skip-reduce",
            "workgroup-equals-plane-native-reduction",
            "smem-broadcast-scalar-then-parallel-scatter",
            "epilogue-must-be-workgroup-local",
            "counter-derived-seed-stateless-noise",
            "additive-sigmoid-gates-not-softmax-routing",
            "collect-then-resolve-snapshot-batch",
            "grid-over-output-thread-private-sweep",
            "mask-sentinel-matches-reduction-identity",
            "concurrent-disjoint-write-buffer-parallelizes-uploads",
            "row-dot-split-inner-axis-block-reduce",
            "multi-head-out-proj-consumes-head-concat",
            "occupancy-grid-cap-refuted-uncapped-default",
            "plane-specialization-load-compute-role-split",
            "grid-collapsing-mega-kernel-occupancy-trap",
            "occupancy-before-async-consumer-ada",
            "capture-break-count-not-perf-target",
            "stripe-sms-l2-semaphore-reduce",
            "simdgroup-row-packing-reduction-amortization",
            "tail-simdgroup-cull-barriers-preserved",
            "virtual-thread-folding-preserves-reduction-tree",
            "tiny-rows-scalar-thread-per-row-downshift",
            "cross-simd-bitonic-alternating-bank-exchange",
            "register-budget-head-split-gqa-reread-trade",
            "batch-composition-invariant-grid-early-return",
            "target-tile-split-k-deterministic-two-dispatch",
            "packed-total-order-multi-field-argmax",
            "radix-select-ordered-key-topk",
            "independent-accumulator-chains-hide-load-latency-at-capped-occupancy",
            "byte-cut-loses-when-plateau-is-issue-bound",
            "spin-barrier-needs-co-residency-capped-launch",
            "ballot-matrix-tie-rank",
            "m-group-shared-weight-scan-register-relief",
            "row-parallelism-ladder-split-vs-pack",
            "distinct-index-bitmap-ascending-compaction",
            "fwht-wide-block-row-per-threadgroup-exchange-ladder",
            "sentinel-readiness-over-separate-flag",
            "ll-flag-in-data-packed-poll",
            "interleave-independent-accumulators-only",
            "narrow-matvec-one-row-per-simdgroup",
            "tier-mismatched-grid-pruning-relaunch",
            "compile-out-rare-paths-register-worst-case",
            "wide-verify-warp-specialized-scores-in-registers-pv",
            "row-slice-expensive-epilogue-across-ctas",
            "fixed-order-interleaved-accumulator-epilogue",
            "draft-block-simdgroup-kv-split-smem-softmax-exchange",
            "simdgroup-redundant-small-reduction-over-barrier-broadcast",
            "chunk-downsize-work-stealing-microtile-floor",
            "redundant-row-reduction-per-width-block-grid-split",
            "dual-consumer-alternating-stage-ownership-scale-lane",
            "cross-queue-output-retention-until-completion",
            "sdpa-backward-as-tiled-matmul-bounded-materialization",
            "threadgroup-scope-reduction-single-writer",
            "staggered-segments-two-queue-fences",
            "bounded-cross-worker-barrier-protocol-polling-fan-in-ladder",
            "own-slice-coprime-stride-steal-claimant-invariant",
            // Batch 417 +1 (Plan 413 / Research 448, NVIDIA/cuda-rust @
            // f35d6ccc2e): the CLC hardware work queue — the THIRD stealing
            // mechanism (the pending set lives in hardware, zero counter),
            // beside B187 (grain + shared-counter) and B223 (per-slice
            // cursors + coprime fan-out); compose-not-merge in-rule.
            "hardware-work-queue-steals-pending-tiles",
            // Batch 419 +1 (Plan 415 / Research 450, NVIDIA/cuda-rust @
            // f35d6ccc2e): the scanner park discipline — the park gate is
            // the armed count, unpark only on the idle→active 0→1
            // transition (+38% A/B provenance); entries_02 threshold-wake
            // + gpu_162 custody compose-not-merge in-rule.
            "transition-gated-unpark-scanner-armed-count-park-gate",
            "warp-role-split-phase-overlap-cross-chunk-prefetch",
            "subgroup-tail-lane-clamp-live-loads-gate-stores",
            "spec-tree-parents-first-walk-register-restart-states",
            "tree-attention-partial-share-tail-walk-ordered-merge",
            // Batch 253 +1 (the upstream window, Research 288):
            "stream-k-grid-capped-at-useful-work-quanta",
            // Batch 437 +2 (Plan 421 / Research 463, ml-explore/mlx @
            // 9cb7f69b, MIT): the few-output split row reduce's
            // three-bound admission (machine-fill target, 16 rows per
            // block, the >= 4 second-pass break-even floor; the count
            // re-derived from the chunk) + the class-relative split-K
            // threadgroup budget (int ~4 tg/core vs fp ~6 scaled by K,
            // the ceilings 8 vs 4 the other way). NotBenchable-by-platform.
            "few-outputs-split-second-pass-break-even",
            "class-relative-split-cap-min-partition-work",
            // Batch 474 T2 +1 (Plan 452 / Research 486, PcificLtd/perence @ 72e5739f):
            // green-context-sm-partition-safety-gates (compute+decode SM split with the
            // spinlock / BW-bound-MoE fences; NotBenchable-by-platform, the B425 posture)
            "green-context-sm-partition-safety-gates",
        ],
    ),
    // F: Flash-attention tiling (28 rules; Batch 608 +1: band-structure-keys-tile-geometry (the mlx PR #5214 fused SDPA backward tile-geometry law — the tile SIZE derived from the window band, floor/cap/doubling ladder, the ≈half-window constant source-asserted never measured, Plan 601 / Research 606); prior  Batch 339 +1: diagonal-boundary-pair-o1-policy-storage (the TriAttention prefill_sm89.cu:303+315-317 O(1) boundary-pair policy law -- a per-head attention precision policy monotone in diagonal tile distance collapses to TWO integer boundaries, expanded in-kernel by closed-form col_at into the three-region traversal; O(1) storage per head independent of context length, the per-tile mask/table shape replaced where monotonicity holds; the NEAR_V8 recency arm rides in-rule: the latest 16 decode rows PLUS row 0 stay 8-bit inside the 4-bit field, decode.py:9+:20), Plan 348 / Research 380); Batch 297 +1: swa-evicted-prefix-tile-analytic-skip (the vLLM #60317 SWA start-tile clamp, Plan 303 / Research 338); Batch 275 +1: query-blocked-prefill-score-span-bound (Plan 279 / Research 313); Batch 257 +1: cluster-dsmem-shared-head-one-row-decode-attention (01b7f3bb — one decode head spread across a thread-block CLUSTER, scores gathered over distributed shared memory, one-CTA-order replay); Batch 256 +1: attention-softmax-state-exchange-once-per-block — the softmax-STATE exchange frequency axis (c05ce72c+80d1aba4); Batch 252 +1: oob-free-loop-inclusive-of-last-full-tile (fattn-tile #30572 @ 5aeac37a — the oob_check=false fast arm's loop bound is INCLUSIVE of the last fully-covered tile, `<` → `<=`, the one-character silent-perf-tax repair); Batch 205 +1: the too-few-channels token-tile broadcast ownership (the lightning-indexer 4-head face); Batch 194 +1: the deferred-permutation bitmask; was 17; Batch 189 +1: the ancestor-mask
    // bit-visibility block-skip tree attention with its measured
    // dispatch cross-over)
    (
        KernelCategory::FlashAttnTiling,
        "F: flash-attn tiling",
        &[
            "prefill-attention-tile-byte-budget",
            // Batch 339 +1 (Plan 348 / Research 380): the TriAttention
            // O(1) boundary-pair policy law -- two integer boundaries over
            // diagonal tile distance, closed-form expansion; the NEAR_V8
            // recency arm rides in-rule.
            "diagonal-boundary-pair-o1-policy-storage",
            // Batch 297 +1 (Plan 303 / Research 338): the SWA evicted-prefix
            // analytic skip — the first in-window tile derives from the
            // window algebra (zero mask reads, static per shape), the active
            // count clamps at zero (totality over degenerate feeds), and the
            // 3D->2D posture switches at num_seqs * num_kv_heads >= 128.
            "swa-evicted-prefix-tile-analytic-skip",
            // Batch 608 +1 (Plan 601 / Research 606): the band-geometry
            // tile-planning law — the SIZE choice keyed on the band
            // (the skip-floor/start-tile atoms above shrink the loop
            // DOMAIN; this chooses what the domain runs on).
            "band-structure-keys-tile-geometry",
            // Batch 256 +1 (the TensorFold +988 campaign, Plan 260 / Research
            // 291): the softmax-STATE exchange frequency axis — once per
            // block, not per key step (c05ce72c + 80d1aba4).
            "attention-softmax-state-exchange-once-per-block",
            "cluster-dsmem-shared-head-one-row-decode-attention",
            "query-blocked-prefill-score-span-bound",
            // Batch 249 slice 3 +1 (TensorFold B+ remainder): the chain
            // round's per-row key bound — the tail kernel's death kept
            // bit-identical (64cc7b01, 7→5 dispatches).
            "chain-rows-attend-own-keys-in-prefix-per-row-key-bound",
            "twisted-monoid-dependent-reduce-fusion",
            "online-softmax-streaming",
            "exp2-log2-base2",
            "block-pointer-2d",
            "heuristic-compile-dispatch",
            "causal-diag-offdiag-split",
            "shared-mem-aware-tile",
            "kv-block-streaming",
            "strict-causal-mask-tril-offset",
            "block-local-reference-frame-for-overflow",
            "two-stage-mask-softmax-then-conv",
            "mask-block-classification-skip-placement",
            "split-k-two-pass-attention-decode-long-context",
            "dense-fast-path-bounded-by-selector-coverage",
            "kv-split-decode-underfill-per-slot-validity",
            "fixed-ref-softmax-decode-walk",
            "ancestor-mask-bit-visibility-block-skip-tree-attention",
            "too-few-channels-token-tile-broadcast-ownership",
            // Batch 252 +1: oob-free-loop-inclusive-of-last-full-tile
            // (fattn-tile #30572 @ 5aeac37a — the oob_check=false fast arm's
            // bound takes the last fully-covered tile, `<` → `<=`).
            "oob-free-loop-inclusive-of-last-full-tile",
            "paged-page-pair-deferred-permutation-bitmask",
        ],
    ),
    // G: Linear-attention recurrence (46 rules - [HEADER REPAIR, disclosed: the header sat at 44 while the measured truth was 45 before this batch - the B310-era pin-drift class; repaired + this batch's +1 = 46 here] Batch 507 +1: output-channel-split-recurrence-bit-exact (the channel-axis decomposition law — a delta-rule recurrence's output channels are independent given the shared coupling input, so splitting the V axis needs NO cross-split reduction and NO order change: bit-exactness by channel independence, not a tree fold; the coupled state axis is the named anti-pattern — its split re-associates the ⟨k,s⟩ fold; admission single-rank/rows≥64/log==0/full + the env-law blank refusal; ashhart/tensorfold @ 3a4422ec+45e4a941+556ee3a8+5a2d137b, Apache-2.0, NotBenchable-by-platform, Plan 485); Batch 303 +1: gdn-decode-tape-deferred-retained-row-fold (the splash cabbad27 tape — a step leaves its rows on the lane's tape and the NEXT step folds the retained ones in before its own rows, one state RMW per step), Plan 308 / Research 345); Batch 275 +2: verify-redecide-licenses-drafter-approximation + pre-sampled-verify-extends-speculative-eligibility (Plan 279 / Research 313); Batch 256 +1: mtp-ring-rebase-covers-rollback-window — the rebase floor covers the speculative rewind window (89aa09a7); Batch 251 +1: the Yukon conversion, Research 284 — lazy-rollback-journaled-window-replay-replaces-eager-state-snapshots (K eager 2-MiB snapshots where the next ubatch reads ≤ 1 → journal final state + window base + RAW inputs, replay W−r tokens bit-identically on rollback, per-warp checksum + eager-slot fallback, magic LAST as the commit point); Batch 203 +2: the state-slice-resident tiling along the non-interacting value axis (the does-not-fit regime beside B28's fits-regime) + the chunk-boundary state checkpoint with the bitwise-reproducible backward (the GJ_SAVE_MASKS knob rides); Batch 197 +3: the segmented entry-state checkpoint with the cheap-replay backward (the register-posture arm folded), the forward-save cache of the expensive chunk-local intermediates, and the chain-rule postprocess kernel; the comment read 30 while the table held 31 since B189's two-chunk overlap — the stale-comment miss repaired here; Batch 189 +1: the
    // two-chunk state-independent overlap scheduling rule)
    (
        KernelCategory::LinearAttnRecurrence,
        "G: linear-attn recurrence",
        &[
            // Batch 602 +1 (Plan 596 / Research 580): parked-row-held-flags-
            // keep-state-bit-exact — the in-batch held-row law over the fused
            // GDN step (a held row keeps conv+recurrent state, output 0; the
            // other rows bit-identical to a held-free batch; the template-arm
            // discipline beside the whole-step owner's states arm).
            "parked-row-held-flags-keep-state-bit-exact",
            // Batch 337 +1 (Plan 346 / Research 376): the jitengine GDN
            // per-position state snapshots — the speculation early-exit
            // substrate; bit-identical to the chained single-position
            // calls; adversarially adjudicated vs the journaling pole.
            "gdn-state-snapshot-per-position-verify-early-exit",
            // Batch 623 +1 (Plan 616 / Research 620): the permalloy
            // state-as-log law — per-row needs (Sᵀk/Sᵀq) as precomputed
            // key-dots against base + log entries, never materialized S;
            // lazy arm bit-identical, rank arm lossy disclosed.
            "gdn-rank-1-lazy-state-log",
            // Batch 303 +1 (Plan 308 / Research 345): the splash tape — a step
            // leaves its rows on the lane's tape and the NEXT step folds
            // the retained ones in before its own rows (one state RMW per
            // step).
            "gdn-decode-tape-deferred-retained-row-fold",
            // Batch 256 +1 (the TensorFold +988 campaign, Plan 260 / Research
            // 291): the ring rebase floor covers the speculative rewind
            // window (89aa09a7).
            "mtp-ring-rebase-covers-rollback-window",
            "verify-redecide-licenses-drafter-approximation",
            "pre-sampled-verify-extends-speculative-eligibility",
            "state-forget-gate",
            "householder-rank1-update",
            "chunkwise-parallel-recurrence",
            "recurrent-vs-chunk-dispatch",
            "multi-write-per-step",
            "chained-two-pass-recurrence",
            "per-key-dim-diagonal-gate",
            "erase-replace-low-rank-transition",
            "oja-subtractive-normalization",
            "identity-plus-low-rank-delta",
            "cumsum-gate-to-decay-matrix",
            "gate-then-correct-delta-rule",
            "gate-then-multi-householder-write",
            "online-gram-ridge-solve",
            "momentum-gated-memory-recurrence",
            "current-token-bonus-read-before-update",
            "wkv-logsumexp-three-channel-state",
            "row-owned-register-blocked-recurrence",
            "reverse-running-decay-weight",
            "tree-verify-recurrent-state-parent-reload",
            "first-order-affine-recurrence-associative-scan",
            "gdn-transition-replay-log-commit-many",
            "wy-transform-tree-verify-state-free",
            "state-normalization-between-updates-breaks-associative-scan",
            "dynamic-kernel-params-break-prefix-scan",
            "whole-sequence-zero-barrier-single-dispatch-scan",
            "smem-envelope-gate-kernel-variant",
            "recurrence-prefill-exact-restructure-before-reformulation",
            "chunk-transition-consumed-by-mma",
            "two-chunk-state-independent-overlap-serial-chunk-recurrence",
            "segmented-checkpoint-cheap-replay-backward",
            "cache-symmetric-intermediates-per-chunk",
            "chain-rule-postprocess-kernel",
            "full-accept-state-store-host-observable-predictor",
            "state-slice-resident-tiling-noninteracting-axis",
            "chunk-boundary-state-checkpoint-bitwise-backward",
            "register-resident-scan-state-one-kernel-layer-pass",
            "in-register-unit-triangular-inverse-warp-substitution",
            // Batch 251 +1 (the Yukon conversion, Research 284):
            "lazy-rollback-journaled-window-replay-replaces-eager-state-snapshots",
            // Batch 479 +1: closed-form-jump-step-gates-c-token-delta-recurrence (beta_eff = 1-(1-beta)^c_eff folds a C-token coarse Delta-rule advance into ONE recurrent step; EXACT only when c_eff = C and (k, v) constant with unit-norm k; c_eff = 1.0 the bit-exact identity arm; the trained 4.4 default the approximation posture; BENCHABLE-shaped, cell pre-registered, catonooka/nefon @ 19af3c85d MIT, Plan 458 / Research 492)
            "closed-form-jump-step-gates-c-token-delta-recurrence",
            // Batch 507 +1 (Plan 485, the 12-13c staged rows): the
            // channel-axis decomposition law for delta-rule recurrences —
            // split the V axis (independent per-channel states, no
            // cross-split reduction, bit-exact), never the coupled state
            // axis (its fold re-associates); the in-pass tree order pins
            // the per-row reduces; ashhart/tensorfold @ 3a4422ec, Apache-2.0.
            "output-channel-split-recurrence-bit-exact",
        ],
    ),
    // H: MoE dispatch + backward pass (51 rules — [Batch 528 +1: deterministic-moe-accumulate-fixed-point-atomic (Plan 525); prior HEADER DRIFT REPAIR, disclosed: sat at 45 while the measured truth was 50 before the B525-era batches — the B310-era pin-drift class, repaired to measured truth here, +5 untraced); Batch 427 +1: batch-aware-expert-reroute-never-single-session (OEA re-route with the determinism guard as the content — one session's rows never re-routed, its text must not depend on its step's width; Plan 420 / Research 454, NotBenchable-by-domain); Batch 380 +1: expert-miss-computes-on-cpu-overlap-gpu-cache (the maya-inkling-mini 8-GB tier, Plan 397 / Research 429 §Delta — the per-miss lane dispatcher prices the CPU pool lane against the PCIe copy lane by WHOEVER IS FREE FIRST ('a miss: the CPU's or the link's, whichever is free first', ik2_main.cu:3498-3499 at e819852f) with both prices measured AS THEY RUN (online EMAs, :3664), the computed expert's blocks riding the copy stream later ('lazy', :309-310), still-arriving slots diverted to the CPU instead of the GPU waiting (:3492-3493), the copy admission bounded per call and in flight so a narrow link is never queued up (:3501-3502), a compute-only miss taking NO cache slot (:3509); measured 40-43 tok/s vs llama.cpp 12.5 on their 8-GB 5070 Laptop — provenance, never a bar); Batch 335 +1: counting-sort-route-permute-one-kernel (the mxfp4-int8-m5 3d060c6 one-kernel route permute — histogram + prefix sums + fetch-add slots emit (pos, tok, esorted, off, tstart); 'One kernel instead of argsort / argsort / take / segments'; rows independent so within-segment order changes no result, Plan 344 / Research 373);  Batch 297 +1: moe-tokens-per-expert-block-m-cap (the vLLM #60504 routing-arithmetic tile ladder, Plan 303 / Research 338); Batch 281 +1: sentinel-id-skip-shrinks-work-set-zero-unowned-rows (the #26631 sentinel-skip op contract — skip-and-zero, shrunk-set re-bound, uniform exit, the NOT_SUPPORTED adoption boundary, Plan 285 / Research 318); Batch 268 +2: moe-lone-tile-register-gemv-uniform-tile-kind (the splash wave — an expert's lone ≤2-row tile runs a lane-per-column register GEMV, all of one expert's tiles one tile kind, per-row independence the precondition) + moe-unverified-rows-route-zero-experts-dense-shape (the splash wave — rows past a lane's verify count route ZERO experts while every kernel keeps its dense shape, rows priced by expected committed tokens per cost); Batch 223 +1: the MoE readiness queue without a grid barrier (lithos-metal — a bounded worker loop picks ready down-work or an unclaimed gate tile; the last producer scans ready work before retiring; the preceding grouping dispatch resets the counters before every replay); Batch 215 +1: the expert member-rows width ladder (TensorFold — member rows per pass is a MEASURABLE 2/3/4 ladder, not a constant: each lane sums in the one-row kernel's order + same simd_sum, bit-identical at every rung; the ladder 11.93→11.24 ms @32, 22.57→20.58 @64, EQUAL at 2; three recorded negatives in-rule); Batch 194 +5: the distance-K ring-overwrite gate, the empty-participant credit, the 32 MiB overlap-reduce mode, the coprime source interleave, the dependency-wave lookahead; was 31; Batch 188 +1: the\n    // sorted-gather run-scan elimination + warp-scan scheduler;\n    // Batch 186 +1: the per-expert mixed dispatch + worst-case\n    // workspace rule)
    (
        KernelCategory::MoeDispatchBackward,
        "H: MoE dispatch + backward",
        &[
            // Batch 528 +1 (Plan 525): the DET_I32 fixed-point-atomic
            // accumulate law — the MoE Stage-2 scatter's f32 atomic adds
            // move the output BITS per run; DET_I32 rounds each addend
            // onto an int32 grid BEFORE the atomic add (exact +
            // associative, every arrival order identical bits), one
            // finalizer converts back; the mode ladder (1 silent clip,
            // 2/4/5 split store), DEFAULT stage2DetMode=2, the host
            // refuses an untakeable DET call, the hover-skip loud-signal
            // hard clause; davidtai/turbonax @ aa009195, Apache-2.0.
            "deterministic-moe-accumulate-fixed-point-atomic",
            // Batch 498 +1 (Plan 475): the in-graph expert-cache
            // lookup+fill law — the cache state moves INTO device
            // tensors the graph's own ops update in place, small
            // batches look up AND fill within the graph (side-stream
            // copies from pinned host memory, per-node event joins,
            // capture never ends over an open op, two-pass consumption
            // off the assign planes); llama.cpp @ ade310008, MIT.
            "in-graph-moe-cache-lookup-and-fill",
            // Batch 427 +1 (Plan 420 / Research 454): OEA batch-aware
            // re-route — remaining slots prefer experts already in the
            // batch's core union; lossy, opt-in; ONE SESSION'S ROWS ARE
            // NEVER RE-ROUTED (its text must not depend on its width).
            "batch-aware-expert-reroute-never-single-session",
            "per-expert-scale-stride-advances-by-expert-grid", // Batch 444 (Plan 427 / Research 459) — the grouped 2D-scale stride law
            // Batch 380 +1 (Plan 397 / Research 429 §Delta, the maya-inkling-mini
            // 8-GB tier): the expert-miss lane dispatcher — the CPU pool lane
            // vs the PCIe copy lane priced by free-first comparison of the
            // lanes' cumulative busy-until times, both prices online EMAs;
            // the computed blocks follow lazily under in-flight + per-call
            // bounds; a compute-only miss evicts nothing.
            "expert-miss-computes-on-cpu-overlap-gpu-cache",
            // Batch 354 +1 (Plan 364 / Research 398): the sgl-muse-mega
            // expert-weight L2 prefetch — one otherwise-idle warp per CTA
            // reads the PREVIOUS step's routing ids (the binding's last
            // top-k, read once with acquire), histograms, and
            // fire-and-forget prefetches the most-routed experts' shard
            // packs under a POLICY budget (48 MiB wide / 4-expert narrow
            // per the post-attention window's measured cost) during the
            // attention phase, before the router runs; L2-resident experts
            // go FIRST in the tile list; the router stays authoritative.
            // C+ on the narrowed claim (the host-HBM tier is published:
            // arXiv:2312.17238 / MoE-Infinity arXiv:2401.14361 — the GPU-L2
            // no-structure form is the delta); the four-family
            // consecutive-step-reuse adjudication set in-rule (gpu_31 tier
            // + signal, gpu_39 enumeration axis, gpu_79/B94/entries_35
            // cache-structure pole, gpu_87 kin).
            "speculative-expert-prefetch-prev-step-routing",
            // Batch 337 +1 (Plan 346 / Research 376): the jitengine
            // compute-ahead — expert compute submitted on a device-side
            // slot snapshot before the host lookup finishes; keep on
            // agree, miss-only row rebuild, never the whole layer.
            "compute-experts-before-router-lookup-fixup",
            // Batch 357 +1 (Plan 367 / Research 401): the moeshift
            // readiness split — selected experts split by READINESS (the
            // scheduler owns the reads, so pending is KNOWN at submit):
            // resident pass submits now, pending ids travel as negative
            // sentinels the kernel self-gates on, the phase rides the sign
            // of one scalar arg, the first threadgroup zero-fills the
            // inactive column, the missing pass dispatches only after the
            // demand-read completion; pending bytes never computed early.
            // The KNOWN-PENDING pole of the readiness-trust axis (B337's
            // rule above is the OPTIMISTIC-SNAPSHOT pole) — compose, never
            // merge.
            "readiness-partitioned-expert-resident-missing-submit",
            // Batch 335 +1 (Plan 344 / Research 373): the one-kernel
            // counting-sort route permute — histogram + prefix sums +
            // fetch-add slots emit (pos, tok, esorted, off, tstart) in
            // ONE launch; rows independent so within-segment order is
            // legal noise (the order-freedom law); B97's id-carrying
            // map + B94's vendor gather cited, the physical permute
            // form unowned.
            "counting-sort-route-permute-one-kernel",
            // Batch 297 +1 (Plan 303 / Research 338): the routed tile
            // derives from the routing arithmetic — tokens_per_expert =
            // M*topk/E ladders BLOCK_M (16/32/64) clamped into the
            // block_shape contract, GROUP_M collapses to 1 under two
            // tiles of scattered stream; the spill-cliff boundary is
            // owned by the regcap law (cited, not re-owned).
            "moe-tokens-per-expert-block-m-cap",
            // Batch 281 +1 (the upstream llama.cpp trio, Plan 285 / Research 318):
            // a negative routing id skips the slot AND zeroes its result row —
            // the compact set shrinks (re-bound), unowned rows get a zero pass,
            // the exit is licensed by per-block uniformity, lagging backends
            // refuse loud.
            "sentinel-id-skip-shrinks-work-set-zero-unowned-rows",
            // Batch 268 +2 (the splash release wave, Plan 273): the lone
            // ≤2-row tile's lane-per-column register GEMV (uniform tile kind
            // per expert); rows past a lane's verify count route ZERO experts
            // under the dense shape.
            "moe-lone-tile-register-gemv-uniform-tile-kind",
            "moe-unverified-rows-route-zero-experts-dense-shape",
            "grouped-launch-cumsum-offsets",
            "l2-grouped-tile-schedule",
            "fused-matmul-activation",
            "fused-backward-chain",
            "activation-recompute-budget",
            "atomic-scatter-reduction",
            "weight-grad-batched-outer-product",
            "csr-index-via-prefix-sum",
            "autotune-aggregate-workload-key",
            "active-index-grad-scatter-subset-backward",
            "backward-helper-expose-shared-norm-statistic",
            "adapter-grad-join-mirrors-forward-delta-insertion-point",
            "grad-terms-merge-before-shared-link-jacobian",
            "expert-loop-two-phase-split-batch-across-iterations",
            "expert-major-work-map-token-scatter-clamped",
            "moe-routed-down-sum-single-accumulate-pass",
            "lpt-min-heap-disjoint-column-ownership",
            "gpu-resident-moe-routing-no-host-sync",
            "indirect-device-dispatch-tile-map-moe",
            "lane-sequenced-deterministic-bucket-scatter",
            "single-threadgroup-fused-count-scan",
            "warp-aggregated-atomic-scatter",
            "routing-by-precomputed-lookup",
            "tile-amplification-precedes-staging-pass",
            "cold-large-prefill-whole-layer-lookahead-over-partial-cache",
            "static-seed-priority-bounded-to-observed-scale",
            "moe-broadcast-quantize-once-scatter",
            "expert-remainder-routed-to-smaller-tile-twins",
            "expert-major-tile-order-token-tile-cache-resident",
            "moe-per-expert-mixed-dispatch-worst-case-workspace",
            "sorted-gather-tile-compaction-warp-scan-scheduler",
            "ring-overwrite-gated-k-back-readiness",
            "empty-participant-progress-credit",
            "work-size-gated-overlap-reduce-mode",
            "coprime-stride-cross-rank-source-interleave",
            "dependency-wave-task-picker-one-wave-lookahead",
            "expert-member-rows-width-ladder-bit-identical",
            "moe-readiness-queue-no-grid-barrier-producer-scans-before-retire",
            "block-shared-moe-draft-routing-depth-decay-reserve",
        ],
    ),
    // I: NSA block-sparse selection (11 rules; Batch 615 +2; Batch 268 +1: block-sparse-union-lists-packed-entry-token-major-values (the splash wave — per-tile-of-8-rows union block lists, packed (block<<ROW_BITS)|row_bitmask entries, token-major values so a block's keys AND values are one contiguous run, closed-form split sizing); Batch 199 +1: the
    // visibility-bounded scan with shape-stable allocations -- the
    // scored-range suffix skip + the graph-reuse bucket contract)
    (
        KernelCategory::NsaBlockSparse,
        "I: NSA block-sparse",
        &[
            // Batch 615 +2 (Plan 590 / Research 596).
            "selection-group-scores-candidate-union-inside-common-visibility",
            "gated-head-proxy-folds-by-tail-activation-rate",
            // Batch 268 +1 (the splash release wave, Plan 273): per-tile
            // union block lists, packed (block<<ROW_BITS)|row_bitmask
            // entries, token-major values, closed-form split sizing.
            "block-sparse-union-lists-packed-entry-token-major-values",
            "block-sparse-gather",
            "precompute-scalar-reduction",
            "block-compression-before-routing",
            "sliding-window-plus-sparse",
            "sparse-kv-index-list-sentinel-padded",
            "running-threshold-prune-compaction-aliasing-guard",
            "tile-max-prefiltered-exact-topk",
            "visibility-bounded-scan-shape-stable-allocations",
        ],
    ),
    // J: Varlen packing + chunked reductions (6 rules; Batch 278 +1:
    // ragged-batch-hybrid-feed-two-contracts (the Locals conversion —
    // per-layer-kind feed contracts over ragged hybrid batches:
    // right_padding for attention, lengths for recurrent, BOTH for
    // sliding-window; Plan 282 / Research 315))
    (
        KernelCategory::VarlenChunkedReduction,
        "J: varlen + chunked reduction",
        &[
            // Batch 278 +1 (the Locals conversion, Plan 282 / Research 315):
            // the per-layer-kind ragged-feed contract — state-unobserved
            // is never zero-fill, and the window layer needs the lengths
            // too or the pad evicts the row's real tokens.
            "ragged-batch-hybrid-feed-two-contracts",
            "varlen-packing",
            "chunk-reset-cumsum",
            "cumsum-additive-bias",
            "chunk-split-mean-pool",
            "ragged-chunk-pad",
        ],
    ), // Batch 525 +1 (Plan 501): spec-round-cost-model-reads-its-timed-posture (the specdec shared-round cost model reads what RAN — heldDepths resolved holds not asked budgets, the 8.4 one-block hold pricing + the 2.5 control, the lone-round one-slot verify window; tensorfold 65b8075+ee8613d+1e78426, Apache-2.0)
    // K: Autotune dispatch (35 rules [Batch 525 header drift disclosure: the header sat at 33 while this batch lands +1 — repaired to measured truth 34 here] — [HEADER DRIFT REPAIR, disclosed: sat at 30 while the measured truth was 33 before this batch — the B310-era pin-drift class, repaired to measured truth here, +3 untraced); Batch 362 +1: refit-slack-loose-tree-vs-rebuild (the ThreeRT pack, Plan 373 / Research 406); Batch 339 +1: Batch 339 +1: lagrangian-shared-budget-policy-allocator (the TriAttention allocate.py:31-40 + select.py:60-74 offline shared-budget allocator law -- per-head argmin(err + lambda*cost) over a logspace(-9,1,400) sweep builds the frontier, each point's budget coordinate is the MEAN cost over all heads, selection cuts at a cost fraction taking min summed error, no eligible point fails LOUD (SystemExit, select.py:71-74); the Gram-weighted consumer-sensitivity error at calibrate.py:63; the config grid counts 86 (T0 correction from the verdict's 66); suggestion-only NotBenchable-by-domain), Plan 348 / Research 380); the header sat STALE at 27 while the measured truth was 28 (the Research-353-flagged drift class) — repaired to measured truth with the miss disclosed; Batch 299 +1: compile-run-rejection-persists-patience-compiles-on-reach (the cubecl 2774afa #1942 round state-consistency law), Plan 304 / Research 342); Batch 286 +1: autotune-candidate-priority-orders-try-first (the burn/cubek remainder — group priority is a cutoff, candidate priority a try-first order, same-launch duplicates removed by proof, ties resolve to the list leader, the first entry is the fallback, Plan 291 / Research 321); Batch 284 +3: autotune-round-bounded-by-roofline-ceiling + autotune-sample-read-cold-not-cache-fill + cost-model-counts-work-the-kernel-skips (the burn/cubek autotune laws, Plan 288 / Research 321 — the bounded round + the family-named Ceiling + the read-pole sample guard + the visited-work cost model); Batch 277 +2: undocumented-fp-dtype-cubin-patch-per-sm-verified + expected-load-headroom-kdepth-split-spill-asymmetry (the Humming+Chord pair, Plan 281 / Research 316); Batch 275 +1: bit-parity-geometry-adoption-no-boot-timing (Plan 279 / Research 313); the stale 15 repaired at Batch 242 — the comment read 14 through B242; Batch 242 +1: the mlx-serve per-generation-plan-table-unmeasured-generation-fallback (measured on the Bonsai 27B shapes — OUR league model); Batch 194 +1: the issue-latency MAD cost model; the comment read 16 while the table held 18 since B249 slice 3 — repaired at Batch 265; Batch 265 +1: autotuner-key-memoized-per-launch-not-rebuilt (vllm #61497)
    (
        KernelCategory::AutotuneDispatch,
        "K: autotune dispatch",
        &[
            "gpu-timer-disjoint-invalidates-pending-queries",
            "spec-round-cost-model-reads-its-timed-posture",
            "constant-fill-defeats-dram-bandwidth-microbench", // Batch 480 (Plan 459 / Research 493) — constant-fill buffers trip Apple-Silicon hardware DRAM compression and inflate synthetic GB/s; the honest-probe triad (SplitMix64-class incompressible typed fill + >= 4x-SLC cold rings + live output checksums), NotBenchable-by-domain,
            // Batch 362 +1 (Plan 373 / Research 406, ThreeRT): an instance
            // tree over MOVING bodies is maintained, not rebuilt — a
            // shape-preserving refit pass while the area-sum ray-cost proxy
            // stays within a measured slack of the build cost (1.3, priced
            // in ray cost), astray detection closing the proxy's blind spot,
            // the loose movers in a side tree rebuilt by their own count,
            // rebuild-vs-refit a hysteresis triple, never a per-frame branch.
            "refit-slack-loose-tree-vs-rebuild",
            // Batch 339 +1 (Plan 348 / Research 380): the TriAttention
            // offline shared-budget allocator -- per-head argmin over a
            // lambda sweep, the frontier cut by a MEAN-cost fraction;
            // suggestion-only, NotBenchable-by-domain.
            "lagrangian-shared-budget-policy-allocator",
            // Batch 304 +1 (Plan 309 / Research 348): the bit-exact-constrained
            // geometry search (lithos) — determinism is the admission predicate.
            "bit-exact-constrained-geometry-search",
            // Batch 299 +1 (Plan 304 / Research 342): the compile-run
            // rejection persistence + patient-batch lazy compile window
            // (cubecl 2774afa #1942 — the round's state-consistency law).
            "compile-run-rejection-persists-patience-compiles-on-reach",
            // Batch 249 slice 3 +1 (TensorFold B+ remainder): the AOT
            // assume-less general pass + the int==1 constexpr carve-out
            // (25690c3e + 462f1a15).
            "triton-aot-variant-assume-less-fallback",
            // Batch 249 slice 2 +1 (TensorFold own-rules): the calibration
            // workload-shape law (verify-window on text, not the proposer's
            // own chain).
            "calibrate-verify-window-on-text-not-proposer-chain",
            "stage-domain-product-of-independent-knobs",
            "panic-safe-autotune-candidate",
            "multi-priority-tune-groups",
            "shape-kind-dispatch",
            "vector-width-pow2-sweep",
            "autotune-cache-extract-outlives-owner",
            "swept-shape-bucket-launch-tables",
            "no-harm-bucket-representative",
            "persistent-kernel-length-bucketed-mechanism-ladder",
            "launch-heuristic-pinned-to-calibration-arch",
            "offline-device-tuned-table-dispatch",
            "tuned-config-resource-limit-fallback",
            "batch-width-aware-partition-shrink",
            "issue-latency-priced-mad-cost-model",
            "autotune-fidelity-synthetic-carries-producer-params",
            "per-generation-plan-table-unmeasured-generation-fallback",
            // Batch 398 +1 (Plan 398 / Research 432, ddalcu/mlx-serve @
            // 96311b26 MIT): the measured round-cost speculation
            // controller — the per-(width × KV bucket) measured table +
            // EV plan + contamination guards; rides K beside its B242
            // table-family sibling.
            "measured-round-cost-spec-controller",
            "kernel-crossover-remeasured-per-mode-generation", // Batch 444 (Plan 427 / Research 459) — the per-(gen x mode) crossover cells
            // Batch 265 +1 (vllm #61497): the per-launch autotuner-key
            // rebuild memoized away (launch_autotuned, the SSD prefill
            // host-overhead lead).
            "autotuner-key-memoized-per-launch-not-rebuilt",
            "bit-parity-geometry-adoption-no-boot-timing",
            // Batch 277 +2 (the Humming+Chord pair, Plan 281 / Research 316):
            // the undocumented-dtype substitute-and-patch reach (the PTX type
            // table is not the hardware capability boundary; per-SM
            // hardware-verified allowlist recording its refusal) + the
            // expected-load headroom with the K-depth split (loose 1.3x cover
            // on deep-K via the spill-cost asymmetry, tight ceil(1.25x, 8) on
            // small-K).
            "undocumented-fp-dtype-cubin-patch-per-sm-verified",
            "expected-load-headroom-kdepth-split-spill-asymmetry",
            // Batch 284 +3 (the burn/cubek autotune laws, Plan 288 / Research
            // 321): the bounded round + the family-named Ceiling (A) + the
            // cold-sample read pole (B) + the visited-work cost model (D).
            "autotune-round-bounded-by-roofline-ceiling",
            "autotune-sample-read-cold-not-cache-fill",
            "cost-model-counts-work-the-kernel-skips",
            // Batch 286 +1 (the burn/cubek remainder, Plan 291 / Research
            // 321): candidate priority is a try-first ORDER inside the
            // bounded round — the cutoff/order/proof-dedup/fallback law.
            "autotune-candidate-priority-orders-try-first",
        ],
    ),
    // L: Conv-as-GEMM + memory layout (36 rules; Batch 362 +1: sah-tree-depth-bounded-by-traversal-stack (the ThreeRT pack, Plan 373 / Research 406); Batch 335 +1: Batch 335 +1: spread-constrained-scale-fold-int8-admission (the mxfp4-int8-m5 3d060c6 scale-fold admission law — q = mag << shift with MAX_SPREAD = 3 ('12 * 2**3 = 96 <= 127'), the quantizer raises small blocks to hi - 3 ('still a valid MXFP4 encoding'), one exact INT8 GEMM + one scale per chunk; heavy-tailed rows refuse; the honest row folding NOT faster than well-engineered per-group corrections, Plan 344 / Research 373);  Batch 323 +2: quant-block-keyed-index-space (the vllm 6c19299fc #64509 Qwen3.5 index-space law — the tile lattice mirrors the quant format's [G, 8, 2] (block, pair, lane) nesting so the block amax is an axis fold and the e2m1x2 pack reads adjacent lanes, no reshapes) + activation-layout-mirrors-weight-bit-serialism (the PrismML-Eng fork 01ea7fcf #420 Q1_0 bit-serial law — the ACTIVATION storage permuted so bit j of every packed weight byte pairs with byte i of activation word j, eight aligned dp4a on (q >> j) & 0x01010101, exact int32, the sign algebra riding the existing isum half-slot); Batch 286 +1: elementwise-operands-presented-in-memory-order (the burn/cubek remainder — permutation changes metadata, not data; the exact-shape vote; the conditional materialize caveat IS the content, Plan 291 / Research 321); Batch 281 +1: physical-warp-size-keys-tile-legality-and-dispatch (the upstream llama.cpp warp-size pair — #30837's static_assert tile-height contract + #30836's wave64 device-warp dispatch repair, Plan 285 / Research 318); Batch 277 +2: swap-ab-decode-operand-roles-tile-legality + one-pack-serves-all-schedules-nibble-order-contract (the Humming+Chord pair, Plan 281 / Research 316); Batch 251 +3: the Yukon conversion, Research 284 — decode-layout-weight-permute-copy-registry (load-time PURE-PERMUTED weight copies TM/WM, originals stay in place, pointer-keyed registry with dl_type, prefix-view legality from the layout itself) + ptq1-value-exact-transcode-roundtrip-fallback (code-3-free PQ2_0 re-encodes to 28-byte PTQ1_0 trit groups, ≈18% fewer weight bytes, DECODE-BACK verified per block, whole-tensor fallback on any code-3 or failed round-trip) + host-dispatch-predicate-mirrors-kernel-compiled-arch (one host+device constexpr fed highest_compiled_arch(cc) on the host and __CUDA_ARCH__ on device, every consumer re-deriving through it); the comment read 22 while the table held 23 since B247 — repaired here; Batch 246 +1: shard-granularity-lcm-never-cut-rotation-block (the prism fork #363 tensor-split law — a shard boundary respects EVERY block constraint on the axis: lcm(type block, rotation block); the rotation reshape keeps the axis boundaries (4D not 2D) so the split survives; views inherit the parent's split scaled by their geometry; a feature-sharded elementwise op slices its full-width mirrored operand per shard); Batch 242 +1: the mlx-serve tp-rank-inferred-from-scale-grid-ambiguity-refused (the sushi/Hadamard pack layout inference — ambiguity refuses, never guesses); Batch 233 +1: the reshape-relabel axis-scramble content-oracle law (llama.cpp #28738 + #30480 — a reshape re-declares bounds over fixed memory and cannot permute axes; the oracle is content comparison vs the per-axis decomposition, never shape); prior: Batch 196 +1: the affine block address pipeliner lead; the comment read 17 while the table held 18 since B193's register-built add — the stale-comment miss repaired here)
    (
        KernelCategory::ConvGemmLayout,
        "L: conv-as-GEMM + layout",
        &[
            "depth-pyramid-per-query-class",
            // Batch 362 +1 (Plan 373 / Research 406, ThreeRT): a tree a
            // fixed-stack device walk must traverse is built UNDER A DEPTH
            // BUDGET derived from that stack minus every other level sharing
            // it — an in-builder fit gate on every split + a closed-form
            // median-split fallback (the overflow semantic is silent missed
            // geometry, so the builder owns the invariant).
            "sah-tree-depth-bounded-by-traversal-stack",
            // Batch 335 +1 (Plan 344 / Research 373): the
            // spread-constrained scale-fold admission — fold per-block
            // power-of-two scales into the integer operand (q = mag <<
            // shift, |q| <= 96 <= 127) under the exponent-window
            // admission (quantizer raises small blocks to hi - 3, the
            // file stays standard MXFP4); one exact INT8 GEMM + one
            // scale per chunk in the epilogue; heavy-tailed rows
            // refuse, never degrade silently.
            "spread-constrained-scale-fold-int8-admission",
            // Batch 323 +2 (Plan 323): the vllm quant-block index space
            // ([G, 8, 2]: the lattice mirrors the (block, pair, lane)
            // nesting so reductions/packing are axis moves, no reshapes)
            // + the fork Q1_0 activation bit-plane law (the ACTIVATION
            // layout permuted to mirror the weight's bit-serialism — bit j
            // of weight byte i pairs with byte i of activation word j).
            "quant-block-keyed-index-space",
            "activation-layout-mirrors-weight-bit-serialism",
            // Batch 281 +1 (the upstream llama.cpp trio, Plan 285 / Research 318):
            // tile-geometry legality and dispatch granularity key on the PHYSICAL
            // warp size — #30837's static_assert at the instantiation + #30836's
            // wave64 device-warp dispatch repair (one law, two arms).
            "physical-warp-size-keys-tile-legality-and-dispatch",
            // Batch 249 slice 3 +1 (TensorFold B+ remainder): the canonical
            // module key + disagree-refused table (b27726a4 — an override
            // answers its module in any spelling; conflicting widths refuse).
            "canonical-module-key-any-spelling-disagree-refused",
            "c-fragment-to-a-operand-register-repack",
            "ldmatrix-pair-x2-to-x4-adjacency",
            "conv-1x1-as-matmul",
            "contiguity-guard-before-reshape",
            "cube-count-bounded-batch-pack",
            "stride-align-vectorization-key",
            "anchor-shape-bucketing",
            "shard-granularity-lcm-never-cut-rotation-block",
            "carry-dual-layout-dead-slot",
            "twin-projection-shared-delta-adapter",
            "bool-fields-over-bitset-hot-reads",
            "pre-transposed-consumer-layout-handles-build-once",
            "stream-drain-free-source-during-build",
            "fold-tile-transpose-into-dequant-scatter",
            "ldmatrix-mma-layout-loads",
            "dequant-byte-pairs-as-aligned-u16-loads",
            "device-affine-scratch-admission-with-pool-fallback",
            "window-recurrence-halo-snapshot-block-parallel",
            "register-built-right-operand-lane-contiguous-plane-layout",
            "affine-block-address-lets-pipeliner-fly",
            "reshape-relabel-axis-scramble-content-oracle",
            "tp-rank-inferred-from-scale-grid-ambiguity-refused",
            // Batch 251 +3 (the Yukon conversion, Research 284):
            "host-dispatch-predicate-mirrors-kernel-compiled-arch",
            "decode-layout-weight-permute-copy-registry",
            "ptq1-value-exact-transcode-roundtrip-fallback",
            // Batch 277 +2 (the Humming+Chord pair, Plan 281 / Research 316):
            // the operand-role swap (weight on mma-M, tokens on mma-N) and the
            // one-pack nibble-order contract (pack in the consumer-canonical
            // fragment order so every schedule's dequant is a shift-immediate
            // permutation of the same words).
            "swap-ab-decode-operand-roles-tile-legality",
            "one-pack-serves-all-schedules-nibble-order-contract",
            // Batch 286 +1 (the burn/cubek remainder, Plan 291 / Research
            // 321): elementwise operands presented in MEMORY order — the
            // per-op presentation-permute law (metadata, not data).
            "elementwise-operands-presented-in-memory-order",
            // Batch 479 +1: epilogue-transform-block-aligned-tile-geometry (the GEMM tile boundary sized to the fused epilogue transform's block boundary + the smem union overlay; suggestion-only NotBenchable-by-platform, catonooka/nefon @ 19af3c85d MIT, Plan 458 / Research 492)
            "epilogue-transform-block-aligned-tile-geometry",
        ],
    ),
    // M: Kernel parametric polymorphism (23 rules; the header sat STALE at 22 while the measured truth was 23 (the Research-353-flagged drift class) — repaired to measured truth with the miss disclosed; Batch 303 +1: apple9-coop-tensor-destination-init-lost-runtime-format (the splash cabbad27 init-loss hazard — constructor init does not survive runtime-format coop-tensor destinations on Apple9, zero element-wise), Plan 308 / Research 345); Batch 186 +1: the
    // const-generic format unification rule)
    (
        KernelCategory::KernelPolymorphism,
        "M: kernel polymorphism",
        &[
            // Batch 304 +1 (Plan 309 / Research 348): device-primitive dedup lands
            // ONLY under per-function SASS identity, carried by an instrument
            // with planted controls (TensorFold).
            "device-primitive-dedup-under-sass-identity",
            // Batch 303 +1 (Plan 308 / Research 345): the splash init-loss
            // hazard — constructor init does not survive runtime-format
            // coop-tensor destinations on Apple9; zero element-wise.
            "apple9-coop-tensor-destination-init-lost-runtime-format",
            "rewrite-decline-names-refusing-predicate",
            "op-family-type-dispatch",
            "inplace-output-alias",
            "layout-permute-for-coalescing",
            "reshape-rank-for-backend",
            "detached-broadcast-insert",
            "enum-dispatch-separate-kernel-per-variant",
            "zero-init-side-branch-frozen-base-path",
            "min-rank-inert-adapter-zero-alpha",
            "debug-only-gpu-label-macro",
            "batch-width-routed-dual-tile-twins",
            "device-m-runtime-mblock-graph-stable-gemm",
            "proven-shape-static-sibling-identical-results-fallback",
            "cooperative-tensor-mma-capability-route",
            "small-batch-matvec-gemm-bridge-rung",
            "lane-owned-topk-output",
            "derived-index-from-pinned-checkpoint-is-a-cache",
            "warm-reachable-dispatch-signatures-before-timed-window",
            "row-aware-indexing-reuses-static-single-token-kernel",
            "pipeline-cache-key-covers-every-function-constant",
            "const-generic-microkernel-format-unification",
        ],
    ),
    // N: dtype + alignment specialization (110 rules — Batch 615 +1; Batch 610 +1: the
    // softspace-local-ai D4 dual-shell lattice KV pack (Plan 594 /
    // Research 600 — the corpus's first lattice-VQ rule, the quant-family
    // seed); [HEADER DRIFT REPAIR, disclosed: sat at 102 while the measured truth was 108 before this batch — the B310-era pin-drift class, repaired to measured truth here, +6 untraced); Batch 427 +2: decision-bits-identical-across-shards-fixed-order-on-reduced-stats (the reduce→gather→fixed-order MLP decision law — same bits on every rank or the step graph forks; Plan 420 / Research 454) + tile-local-exponent-base-coding-raw-escape (bf16x tile-local exponent coding with the raw escape — fixed length, the contrast priced: flat-entropy 7-bit is about par, Huffman 10-48% slower; Plan 420 / Research 454, NotBenchable-by-domain); Batch 404 +1: dependency-version-known-wrong-window-refusal (the mlx #4927 version gate — refuse the fast path below a pinned-wrong version naming the bug class, the TOP_LEFT-when-T_q==T_kv geometry pin as the second clause, Plan 403 / Research 438); [HEADER DRIFT REPAIR, disclosed: this header sat at 97 through B398's mxu join and one earlier untraced +1 — the slice's measured truth was 99 before this batch; repaired to measured truth here, the B310-era pin-drift precedent]); Batch 362 +1: walk-terminating-fill-for-unused-buffer-capacity (the ThreeRT pack, Plan 373 / Research 406); the header sat STALE at 95 through B354's +1 while the measured truth was 96 — repaired to measured truth here with the miss disclosed); Batch 339 +1: Batch 339 +1: tied-rotation-bilinear-invariance-quant-isotropy (the TriAttention common_device.cuh:9+66+75+298 tied-rotation law -- the SAME fixed orthogonal sign-Hadamard rotation applied to BOTH operands before independent per-row absmax quantization: the dot is INVARIANT (orthogonality) while each side's error is ISOTROPIZED (the outlier stops governing the absmax, the small components survive; pinned constants byte-identical in all three TUs, the decode re-rotate keeps the tie across quantize AND decode; the GOAT-eligible lead), Plan 348 / Research 380); Batch 338 +1: batch-wide-column-tile-actmax-scale-pass (the TileQuant quantize_activation.py:29-44 + 77-112 batch-wide activation-scale law -- a dedicated absmax sweep pass computes ONE scale per 64-column tile across the WHOLE batch, every consumer quantizes with the shared scales; the naive posture recomputes the statistics per consumer, multiplying the sweep work by the consumer count AND deriving different scales at different batch slices; the never-zero guard tl.where(max_abs > 0.0, .., 1.0) + the native-dtype rounding before the f32 use; the positive arm of the B335 GEMV-prologue ANTI-face; NO LICENSE source, decision-content-only); Batch 323 +1: nan-preserving-select-over-fmaxf-in-scale-reductions (the TensorFold cef366c9+2b587959 NaN-visibility law — a clamp/reduction inside a numerics contract is the comparison-select form, never the fmaxf family which launders NaN to 0; the amax uses max_nan so a NaN block gets a NaN scale that PROPAGATES to the output that validates the data); Batch 320 +1: word-native-byte-pair-minifloat-conversion (the cubecl 07cd07a #1976 native word conversion law — each pair read out of the word's one register by the conversion's own byte select; capability-gated admission); Batch 303 +2: metal-fma-carries-fast-math-reassociate-off-cannot-pin (the splash cabbad27 emission law — fma() carries the fast-math set reassociate(off) cannot clear, so order pins are a WRITING discipline) + gdn-cross-phase-gate-bitwise-parity (decode reproduces the prefill gate bitwise — lane assignment + channel-order partial fold, ~1-in-10^5 desync without it; the Issue-940 Metal pair), Plan 308 / Research 345); Batch 299 +1: extent-one-dim-skips-every-layout-check-symmetrically (the cubecl f4055ea + 01ae331 degenerate-dim law — one blind spot, two failure modes), Plan 304 / Research 342); Batch 297 +1: head-dim-smem-tile-cap (the vLLM #60289/#60317 SMEM capacity law, Plan 303 / Research 338); Batch 296 +1:
    // vector-width-admission-checks-every-outer-stride — the cubecl #1922
    // all-strides vector-admission law, merge 5bd6d17aa883, Plan 301 /
    // Research 337; Batch 277 +1: zero-exponent-float-mantissa-is-the-format-pivot (the Humming+Chord pair, Plan 281 / Research 316); Batch 275 +2: vocab-prefix-draft-head-zero-copy-views + abort-class-dtype-promotion-funnel-hoist (Plan 279 / Research 313); Batch 267 +1: partial-constant-float-fold-ieee-unsound (the cubecl fold wave, Plan 271 / Research 303 — a partial float constant fold is not IEEE-754-sound: `0.0 + x` is not `x` via signed zeros, `x - x` is not `0` via NaN/inf, `0 * x` is not `0` via -0.0/NaN, `0 / x` is NaN at x = 0 — only the both-constants case folds; FMA formation tests the scalar type, complex refuses); Batch 251 +1: the Yukon conversion, Research 284 — halfword-payload-funnelshift-aligned-word-read (2-byte-aligned packed payloads read as aligned 32-bit words + __funnelshift_r, the third word chosen so an ALIGNED payload re-reads w1 — never past the payload's own bytes, no misaligned access); Batch 249 slice 3 +4: dpas-block-scale-after-accumulate-not-in-operand (9f0d4c79 — the block scale rides the fp32 accumulator, raw codes feed as subnormals) + rank-partial-fp32-travel-round-once-at-epilogue (029bb341 — out = round(float(x) + y)) + hi-lo-split-pow2-prescale-clears-subnormal-floor (913cf15e — ASC 2^8) + cross-rank-reduce-pins-rank-order-not-ring-order (d309dad9 — ncclReduceScatter refused); Batch 249 slice 2 +2: layout-check-values-mod-13-break-block-symmetry (test values must break block symmetry at the row pitch — mod 13 — and ship the must-fail twin) + kernel-contract-planted-gate-controls (every contract gate ships a planted broken control and must go red on it); Batch 242 +8: the mlx-serve pack — masked-in-place-field-prescale-other-operand (the GOAT: consume a packed field WITHOUT shifting it out of the word — mask in place, pre-scale the OTHER operand by 2^-shift via the f32 bit pattern; portable CPU-exact, novel numerics) + decay-gate-dtype-one-point-zero-lock (a bf16 gate near one is exactly 1.0 and that head never forgets — the gate dtype follows the STATE under bf16 activations) + partial-softmax-l-zero-empty-split-skip-flag + lossy-route-physical-error-bar-from-noise-floor (the Issue-750-T3 lossy law's external validation #3) + finiteness-before-diff-nan-blind-comparison-hole + bit-equality-oracle-keyed-on-reference-dispatch + bit-equal-fusion-mirrors-reference-reduction-regime + where-not-multiply-additive-mask-inf; the stale 63 repaired at Batch 234 — the table held 65; now; Batch 215 +1: the HIP affine contraction-off row invariance (TensorFold — a quantized kernel that must bit-match a reference for EVERY row count builds with -ffp-contract=off so every row reduces the same way for any M + one fixed reduction order + one explicit RNE conversion with NaN preservation, verified by a comparator that rejects ANY single-bit mutation including signed zero; Rust spelling: the hazard inverts through explicit mul_add); Batch 201 +4: the pack-worthiness shape admission (M5 Max measured table) + the lossless 11-bit repack trial (MLXFAST_P11) + the draft-tape behavior-gated trial (PRESENT AT BASE provenance) + the per-layer verification coverage admission; Batch 199 +1: the
    // quantized stored-bytes rule (hold the wire bytes, never widened
    // patterns -- the storage-form pole beside B176's kernel-path axis);
    // Batch 198 +1: the tied-Hadamard output fold at load (the versioned metadata contract); Batch 195 +1: the enumerable-domain bit-identity admission gate; Batch 194 +1: the FP4 gather-LUT replicated index width; was 53; Batch 192 +1: the dot
    // macro family that widens at load + f32 accumulation — the CPU refusal
    // pole of the accumulator-dtype family; Batch 177 +2: the
    // residency-audit + bpw-axis rules, both quantization-format decisions;
    // Batch 178 +1: the exact-widening accumulator-precision rule;
    // Batch 180 +1: the deferred-bias exact-isum integer algebra;
    // Batch 186 +1: the convert-once metadata widening)
    (
        KernelCategory::DtypeAlignment,
        "N: dtype + alignment",
        &[
            // Batch 648 +1 (Plan 668 / Research 663, the phase-attn
            // transcription): the E8 240-root shell pack + branchless
            // packed half-LUT decode, the exact shipped bytes pinned
            // (phase-attn d9477e7c).
            "e8-gosset-kv-pack-branchless-lut-decode",
            // Batch 610 +1 (Plan 594 / Research 600, the softspace-local-ai
            // batch): the D4 dual-shell lattice KV pack — quantization
            // onto the even-parity D4 lattice packed into exact 16 bits
            // with the algebraic parity recovery; the corpus's first
            // lattice-VQ rule (the quant-family seed).
            "kv-4d-lattice-d4-dualshell-pack",
            // Batch 615 +1 (Plan 590 / Research 596).
            "coarse-score-record-rescores-only-the-boundary-cell",
            "fp32-log-gauge-fp16-recurrent-state", // Batch 480 (Plan 459 / Research 493) — the FP32 log-gauge over an FP16 recurrent state: S_h = alpha_h * S_tilde_h, the 3-regime rescale (slow arm tracks exactly in the gauge / power-of-2 arm exact in FP16 / absorb-and-reset), the naive-FP16 decay-freeze the falsifier, the bound per-model scoped (D3), BENCHABLE-shaped cell pre-registered,
            // Batch 427 +2 (Plan 420 / Research 454): the cross-shard
            // fixed-order DECISION law (per-rank reduced stats -> one
            // gather -> one thread, fixed fp32 order, same bits or the
            // step graph forks) and the bf16x tile-local exponent coding
            // (4-bit offsets from the tile's least, raw escape behind a
            // flag, decode ~6 integer ops, the same MMAs).
            "decision-bits-identical-across-shards-fixed-order-on-reduced-stats",
            "tile-local-exponent-base-coding-raw-escape",
            // Batch 411 +1 (Plan 410 / Research 444, mlx @ c69303b0):
            // reduce-simd-width-fallback-launch-cap-pairing — the
            // width-keyed execution split (sizeof < 8 the hardware
            // simd primitive, == 8 a 5-round shuffle-down fallback)
            // PAIRED with the host launch clamp keyed on the SAME
            // predicate (itemsize == 8 → min 512) — a fallback whose
            // launch budget is not reduced runs its slowest at the
            // largest occupancy; bites at row >= 2049; exactly ONE
            // clamp site in the backend (looped + all-reduce pass-1
            // size without it, the honest residue); the read-type
            // remap law (gpu_166's bitcast rule) composes in the same
            // call chain, never merged.
            "reduce-simd-width-fallback-launch-cap-pairing",
            // Batch 410 +1 (Plan 409 / Research 443, mlx @ c69303b0):
            // winograd-fixed-transform-as-simdgroup-mma-chain — the
            // transform-as-mma law: a FIXED small transform (the
            // Winograd matrices) rides the SIMD-group/tensor matrix
            // units as one mma chain per tile — (G·g)·Gt — the
            // constants loaded once as two thread_elements per lane,
            // never a scalar loop nest; the out-of-range clause rides
            // the fragment write, never the mma.
            "winograd-fixed-transform-as-simdgroup-mma-chain",
            // Batch 409 +1 (Plan 408 / Research 442, prism @ d12ca13bb #428):
            // min-max-range-scale-asymmetric-block-codec — the codec-choice
            // law: blocks asymmetric around zero spend a second fp16 on a
            // min/max range codec (d=(max−min)/3, m=min, raw codes), all
            // levels inside [min, max], worst-case d/6; the KV-only
            // split-surface clause; measured KLD 0.05/0.06 vs the
            // zero-anchored floor 0.258.
            "min-max-range-scale-asymmetric-block-codec",
            // Batch 410 +1 (Plan 409 / Research 443, mlx @ c69303b0):
            // nan-preflight-preserves-propagation-parity — the NaN
            // preflight law: a hardware lane intrinsic that loses NaN
            // (simd_min/simd_max) gets a simd_any(NaN) preflight at
            // EVERY stage (lane + pairwise + butterfly) so propagation
            // parity holds regardless of which stage observes it; the
            // integer carve-out keeps the bare intrinsic.
            "nan-preflight-preserves-propagation-parity",
            // Batch 410 +1 (Plan 409 / Research 443, mlx @ c69303b0):
            // logical-reduce-width-bitcast-float-carveout — the
            // read-type law: all/any remaps its read type by WIDTH
            // (integers bitcast, sub-4-byte read SIGNED for the bool
            // target); floats are exempt — -0.0 compares equal to
            // zero with a bit set, so truthiness moves to the
            // magnitude-bits test.
            "logical-reduce-width-bitcast-float-carveout",
            // Batch 404 +1 (Plan 403 / Research 438, mlx #4927 @ 58d91ee8):
            // dependency-version-known-wrong-window-refusal — a fast path gated
            // not on capability but on a KNOWN-WRONG dependency version window
            // refuses loud naming the bug class ("wrong gradients when
            // T_kv % 128 != 0 (before 9.15.1)"); the TOP_LEFT-when-T_q==T_kv
            // geometry pin rides as the second clause.
            "dependency-version-known-wrong-window-refusal",
            // Batch 362 +1 (Plan 373 / Research 406, ThreeRT): unused
            // capacity in a walk-indexed device buffer is padded with a
            // WALK-TERMINATING entry (a leaf of one), never zeros — zeros
            // decode as an interior node and the walk cycles through 0/1
            // (stale bytes poison it too); adjudicated vs gpu_30's readiness
            // sentinel both directions (readiness answers a peek, termination
            // answers a decode-and-continue).
            "walk-terminating-fill-for-unused-buffer-capacity",
            // Batch 337 +1 (Plan 346 / Research 376): the jitengine
            // per-op-class exactness admission — integer and MAC classes
            // admit on zero differing pairs, transcendentals refuse on a
            // demonstrated pick flip (the Rust face: fast-math/FMA
            // contraction adoption on pick-feeding paths).
            "compiled-vs-eager-per-op-exactness-admission",
            // Batch 339 +1 (Plan 348 / Research 380): the TriAttention
            // tied-rotation GOAT lead -- the SAME pinned sign-Hadamard
            // rotation on BOTH operands before per-row absmax; the dot
            // invariant, each side's error isotropized.
            "tied-rotation-bilinear-invariance-quant-isotropy",
            // Batch 338 +1 (Plan 347 / Research 379): the batch-wide
            // activation-scale law -- a dedicated absmax sweep pass
            // computes ONE scale per 64-column tile across the WHOLE
            // batch; per-consumer recomputation multiplies the sweep
            // work AND derives different (under-estimated) scales at
            // different batch slices (TileQuant 6c66e0c6; the positive
            // arm of the B335 GEMV-prologue ANTI-face).
            "batch-wide-column-tile-actmax-scale-pass",
            // Batch 336 +1 (Plan 345 / Research 374): the decode-blind
            // absorption law -- every quantization-space transform
            // absorbed into the per-slot DECODE table at load; the hot
            // kernel sees plain coordinates and never learns about
            // loops (loopvq 38d5eff3).
            "load-time-decode-blind-transform-absorption",
            // Batch 323 +1 (Plan 323): the TensorFold NaN-select law — a
            // clamp/reduction inside a numerics contract is the
            // comparison-select form, never fmaxf (which launders NaN to
            // 0); a NaN block gets a NaN scale that propagates.
            "nan-preserving-select-over-fmaxf-in-scale-reductions",
            // Batch 320 +1 (Plan 320): the native word-conversion law — a word
            // of byte-wide minifloat codes converts through the hardware cvt's
            // own byte select out of its one register; capability-gated.
            "word-native-byte-pair-minifloat-conversion",
            // Batch 303 +2 (Plan 308 / Research 345): the Issue-940 Metal pair —
            // fma() carries the fast-math set reassociate(off) cannot clear
            // (order pins are a WRITING discipline) + decode reproduces the
            // prefill gate bitwise (channel-order partial fold, ~1-in-10^5
            // desync without it).
            "metal-fma-carries-fast-math-reassociate-off-cannot-pin",
            "gdn-cross-phase-gate-bitwise-parity",
            // Batch 299 +1 (Plan 304 / Research 342): the degenerate-dim
            // layout law — a size-1 dim contributes NO layout fact, every
            // checker skips it symmetrically (cubecl f4055ea + 01ae331,
            // #1947 + #1936; B296 the family anchor).
            "extent-one-dim-skips-every-layout-check-symmetrically",
            // Batch 297 +1 (Plan 303 / Research 338): the vLLM Gemma-4
            // window — the launch-refusal capacity law: a dtype-default
            // tile at a large head_dim refuses the launch outright; the
            // tile derives from the capacity (head-dim cap, then a
            // halving loop against the measured device smem).
            "head-dim-smem-tile-cap",
            // Batch 296 +1 (Plan 301 / Research 337): the cubecl #1922
            // all-strides vector-admission law — a candidate width is
            // valid only if EVERY non-axis stride is a multiple of it.
            "vector-width-admission-checks-every-outer-stride",
            // Batch 249 slice 3 +4 (TensorFold B+ remainder, `9ccf4727` window):
            // dpas-block-scale-after-accumulate-not-in-operand (9f0d4c79 —
            // the scale rides the fp32 accumulator, never the operand),
            // rank-partial-fp32-travel-round-once-at-epilogue (029bb341 —
            // widen once, add fp32, round once),
            // hi-lo-split-pow2-prescale-clears-subnormal-floor (913cf15e —
            // the residual clears the subnormal floor),
            // cross-rank-reduce-pins-rank-order-not-ring-order (d309dad9 —
            // the collective's ring order is not a contract).
            "dpas-block-scale-after-accumulate-not-in-operand",
            "rank-partial-fp32-travel-round-once-at-epilogue",
            "hi-lo-split-pow2-prescale-clears-subnormal-floor",
            "cross-rank-reduce-pins-rank-order-not-ring-order",
            // Batch 249 slice 2 +2 (TensorFold own-rules): the check-value
            // modulus law + the planted-gate-controls law.
            "layout-check-values-mod-13-break-block-symmetry",
            "kernel-contract-planted-gate-controls",
            "draft-tape-behavior-gated-trial",
            "per-layer-verification-coverage",
            "pack-worthiness-shape-admission",
            "lossless-11bit-repack-trial",
            "smem-fill-align-chunk-not-element",
            "dtype-specialized-float-kind",
            "alignment-gated-zero-copy-view",
            "int2-pack-weights",
            "per-token-activation-quant",
            "ternary-weight-quant",
            "upcast-before-loss",
            "batched-upcast-map",
            "dtype-restricted-backend",
            "water-fill-tail-dim-shared-codebook",
            "norm-decoupled-low-bit-scoring",
            "base-3-trit-packing-5-per-byte",
            "pad-uniform-pod-to-min-binding-size",
            "dtype-normalize-once-at-upload",
            "derived-scalar-host-computed-in-uniform",
            "exact-op-parity-for-analytic-backward",
            "saturating-nonlinearity-recovery-breaks-near-cap",
            "verbatim-upload-on-format-match",
            "rmsnorm-backward-gamma-scope-correction-term",
            "dequant-placement-by-component-traffic-share",
            "outlier-span-escapes-quantization-via-lossless-sidecar",
            "pre-gate-recovery-by-division-cancels-algebraically",
            "token-local-only-approximate-accelerator",
            "lop3-int4-to-half2-dequant",
            "prmt-int8-to-half2-dequant",
            "telescoped-digit-coefficients-byte-fma-dot",
            "bit-plane-plane-sums-input-side-offset-dot",
            "half-domain-exact-band-dequant-with-raw-bit-oracle",
            "tile-coo-sparse-tile-aligned-format",
            "integer-mma-span-epilogue-dequant",
            "router-math-stays-fp32",
            "ue8m0-pow2-scale-as-biased-exponent-byte",
            "coarse-precision-first-exact-refine",
            "shader-fastdiv-mulhi",
            "exhaustive-domain-input-patch-bit-identity",
            "activation-bitplane-popcount-word-dot",
            "swar-lane-widened-base3-dp4a-dot",
            "operand-precision-gated-by-consumer-invariance",
            "fixed-point-parity-needs-reference-rounding",
            "per-block-int32-chunk-rescale-fp32-accum",
            "kv-dequant-materialization-batch-threshold-gate",
            "quantize-scale-math-wide-precision-denorm-safe",
            "sign-expand-one-bit-dp4a-symmetric-epilogue",
            "sign-codec-shared-magnitude-mean-abs",
            "block-quant-weight-pad-never-extends-activations",
            "fast-accumulate-periodic-promote-bounded-error",
            "quantized-pack-residency-audit-unquantized-minority-first",
            "bpw-reduction-buys-memory-not-decode-when-dequant-bound",
            "exact-widening-enables-fp16-pv-accumulation",
            "deferred-bias-ternary-dp4a-exact-isum",
            "signed-activation-codes-drop-dequant-offset-term",
            "proven-redundant-operand-load-elision",
            "dtype-native-source-read-with-shared-admission-predicate",
            "widen-metadata-once-to-mac-native-widths",
            "dot-macro-family-widens-at-load-f32-accumulate",
            "construction-identity-row-classes-replace-probe",
            "fp4-nibble-gather-lut-replicated-index-width",
            "enumerable-domain-bit-identity-admission-gate",
            "tied-hadamard-output-fold-at-load",
            "quantized-stored-bytes-not-widened-patterns",
            "hip-affine-contract-off-row-invariance",
            "bf16-residual-pair-three-mma-near-f32",
            "masked-in-place-field-prescale-other-operand",
            "decay-gate-dtype-one-point-zero-lock",
            "partial-softmax-l-zero-empty-split-skip-flag",
            "lossy-route-physical-error-bar-from-noise-floor",
            "finiteness-before-diff-nan-blind-comparison-hole",
            "bit-equality-oracle-keyed-on-reference-dispatch",
            "bit-equal-fusion-mirrors-reference-reduction-regime",
            "where-not-multiply-additive-mask-inf",
            // Batch 251 +1 (the Yukon conversion, Research 284):
            "halfword-payload-funnelshift-aligned-word-read",
            "vocab-prefix-draft-head-zero-copy-views",
            "abort-class-dtype-promotion-funnel-hoist",
            // Batch 267 +1 (the cubecl fold wave, Plan 271 / Research 303):
            "partial-constant-float-fold-ieee-unsound",
            // Batch 277 +1 (the Humming+Chord pair, Plan 281 / Research 316):
            // the E0 pivot — a zero-exponent float's mantissa IS a
            // sign-magnitude integer (int→float routes through the integer
            // path, float→int and fp zero-points REQUIRE an E0 source, E0
            // sources get +1 mantissa of coverage), the branchless
            // sign-magnitude→two's-complement fold IS the exact dequant.
            "zero-exponent-float-mantissa-is-the-format-pivot",
            // Batch 379 +1 (Plan 395 / Research 429): the FP32-input Dekker
            // hi+lo limb pair riding two idle MMA B-operand columns of ONE
            // mma — one-sided precision recovery at zero extra mma; the fold
            // in the FP32 accumulator; adjudicated vs gpu_93's three-mma
            // both-operand pair form + gpu_102's pow2-prescale + B242's
            // other-operand prescale.
            "fp32-input-hi-lo-two-fp16-mma-columns",
            // Batch 398 +1 (Plan 398 / Research 432, ddalcu/mlx-serve @
            // 96311b26 MIT): the MXU/NAX exactness-scoping law
            // (tile-scoped so the op stays exact, error matched to
            // stock, bar relative).
            "mxu-op-exactness-scoping",
        ],
    ),
    // O: IR strength reduction (12 rules — [HEADER DRIFT REPAIR, disclosed: sat at 11 while the measured truth was 12 before this batch — the B310-era pin-drift class, repaired to measured truth here, +1 untraced); Batch 493 +1: unroll-hint-only-where-local-array-index-varies-per-turn (the cubecl 2968bb885 #2070 unroll-hint admission law — the NVPTX full-unroll hint fires only where a local-array index CAN DIFFER between turns: counter or carried value, loads terminate the search, outside-fed indices go to the cost model, a nested counter varies for its own loop only; the constant-index mma walk and the carried-sum outer loop are the named anti-regimes; Plan 472); prior Batch 268 +1: constexpr-unroll-capacity-bound-zero-guard-holds-array-in-registers (the splash wave — a local array indexed under a RUNTIME loop bound leaves registers; the compile-time capacity bound under #pragma unroll with a zero guard keeps every word in a register, same output); Batch 201 +1: the single-pass continuation scan (the two-phase prompt-lookup scan replaced by the one endpoint pass); Batch 195 +2: the io32
    // count-pinned kernel-source-text narrowing (the TEXT-level static
    // member) + the strided-view offset fit32 launch proof (the
    // launch-proven arbitrary-view member — the family's admission half);
    // Batch 190 +1: the runtime-divisor umax clamp that admits LSR — the
    // family's first RUNTIME-divisor member, generalizing the constant
    // pow2 shift arms)
    (
        KernelCategory::IrStrengthReduction,
        "O: IR strength reduction",
        &[
            // Batch 504 +1 (Plan 482 / the 12-13 staged-leads slice): the
            // routed-slot index-width law — a locally-computed gather
            // index derived from a router/dispatch table must cover the
            // ROUTED DOMAIN's cardinality (rows × experts across the
            // batch), never the per-call row count or a sibling variant's
            // dtype; the ushort wrap read ANOTHER TOKEN's activations
            // (ERR 1.87 at n=65536); llamacpp @ b7eeced2 #34505. Adjacent-
            // distinct from the i64 address-multiply law below (that rule's
            // PRODUCT wraps in the address math, this rule's VALUE wraps
            // before the address forms).
            "routed-slot-index-width-covers-global-slot-domain",
            // Batch 336 +1 (Plan 345 / Research 374): the
            // promote-before-multiply address law -- promote the index
            // to the wide type BEFORE the stride multiply; pools over
            // 2^31 bytes wrap silently otherwise (vllm-rlt 444638be;
            // the Batch-195 host-side prove half is the sibling).
            "i64-index-promote-before-stride-multiply",
            // Batch 268 +1 (the splash release wave, Plan 273): the
            // capacity-bound zero-guarded unroll holds the local array in
            // registers where a runtime loop bound spilled it.
            "constexpr-unroll-capacity-bound-zero-guard-holds-array-in-registers",
            // Batch 493 +1 (Plan 472, the 11-13 kernel remainder slice):
            // unroll-hint-only-where-local-array-index-varies-per-turn (the
            // cubecl 2968bb885 #2070 unroll-hint admission law — the NVPTX
            // full-unroll hint fires only where a local-array index CAN
            // DIFFER between turns: counter or carried value, loads terminate
            // the search, outside-fed indices go to the cost model, a nested
            // counter varies for its own loop only; the constant-index mma
            // walk + the carried-sum outer loop are the named anti-regimes;
            // gpu_75's partial-unroll-bounds + gpu_117's constexpr-capacity
            // own the after-hint halves — compose-cited).
            "unroll-hint-only-where-local-array-index-varies-per-turn",
            "single-pass-continuation-scan",
            "strength-reduce-mul-pow2",
            "strength-reduce-mul-pow2-plus-minus-one",
            "strength-reduce-div-pow2",
            "strength-reduce-mod-pow2",
            "clamp-runtime-divisor-for-lsr-address-reduction",
            "io32-count-pinned-text-narrowing",
            "strided-view-offset-fit32-launch-proof",
        ],
    ),
];

/// Group the flat corpus entries by [`KernelCategory`].
///
/// Returns 15 buckets (one per category), each containing the `KernelRule`s whose
/// `rule_id` appears in that category's slice of [`KERNEL_CATEGORIES`]. This is
/// the category-scoped view of the corpus — a future heal pipeline can consult
/// routed expert's rules first without scanning all 351.
///
/// # Allocation
///
/// Allocates the grouped `Vec` (one per call). This is NOT a hot-path function
/// — it's a corpus-construction helper, called once at boot or test setup. The
/// per-category rule consultation is `O(rules_in_category)` via the static
/// `KERNEL_CATEGORIES` slices.
#[must_use]
pub fn build_corpus_categorized() -> Vec<(KernelCategory, Vec<KernelRule>)> {
    let corpus = build_kernel_seed_corpus();
    // Index rule_id → entry for O(1) category-bucket lookup.
    let by_id: HashMap<&str, &KernelRule> = corpus
        .entries
        .iter()
        .map(|e| (e.rule_id.as_str(), e))
        .collect();
    KERNEL_CATEGORIES
        .iter()
        .map(|(cat, _label, rule_ids)| {
            let rules: Vec<KernelRule> = rule_ids
                .iter()
                .filter_map(|rid| by_id.get(*rid).copied().cloned())
                .collect();
            (*cat, rules)
        })
        .collect()
}
