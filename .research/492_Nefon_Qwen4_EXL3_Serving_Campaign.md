# 492 — catonooka/nefon: Qwen4-35B-A3B EXL3 serving engine + PHOTON/DFly2 sidecar adapters (distill source verdict)

**Status:** DISTILLED — pending owner decision
**Date:** 2026-12-09 · Verdict gate session `8157487a-d3bb-43ea-879f-eb5da8e5128c`, round-1 **AGREE** (4 conditions folded; closing `final_round` call expired — session lifecycle; the round-1 AGREE is the verdict of record per the cap-round-AGREE precedent)

## Verdict line

**YES B− corpus · route kernel_opt PRIMARY / rust_perf SECONDARY · lane-intel HIGH · product-coverage moderate (EXL3 + specdec + graph families — follow-up pool named) · procedure NO** (the campaign discipline — measured same-day A/B, honest noise band ±15–20%, "measured and rejected" tables — is already the fleet's own bench/build-hygiene/calibration-gate discipline; nothing new to stack).

## Source identity

- Repo: `github.com/catonooka/nefon` @ `19af3c85d5f08f947cd199f681b07b8c4fd79408`, MIT (repo-level LICENSE verified; T0 mine-time re-clone re-verifies pin + LICENSE — verdict condition (d)).
- Naming: "(Formerly `Dspine-senorita`)" verbatim in README — the HF cards reference `Dspine-senorita/hyperfold`; same-org rename, HALF-LANDED upstream: the README layout block still says `hyperfold/` while the actual top-level folder is `nefon/` (condition (c) — **read the tree fresh at T0, never the README layout block**).
- Two tracks: Track 1 `nefon/` — C++20/CUDA serving engine (`nefon-serve`, zero Python at runtime) for Qwen4-35B-A3B EXL3 4.0bpw, single 24 GB GPU, OpenAI + Anthropic Messages APIs, optional PHOTON v3 (112 MiB, 8× prefill) + DFly2 (116 MiB, zero-KV drafter) sidecars, tier-2 host-DRAM KV, prefix ring cache, MTP lane. Track 2 `engine/`+`serve/`+`benches/` — the Python/exllamav3 DSpine specdec campaign on Qwen3.8-27B EXL3 4.0bpw-h8 (REPORT.md, Era 2: abliterated target, K8V8, verify graphs, block-size lever).
- Credits name "Fujitsu / PHOTON authors (Ichikawa et al.)" — matches arXiv:2512.20687; the paper research note lives at `riir-infer/.research/053`.
- Companion HF repos: `catonooka/Qwen4-35B-A3B-Heretic-Abliterated-EXL3-4.0bpw` (30 GB, mul1, 4.08 bpw: experts 4.0 / trunk 6 / head 6 / MTP 4 / vision+embedding BF16 / n-gram table K=4) + `catonooka/Qwen4-35B-A3B-Heretic-EXL3-4bpw-HyperFold` (the two sidecar adapters, SHA-256 pinned on-card).

## Ranked candidate table (all "re-read + re-verify at mine time" — only file heads were read this session)

| # | Pattern | Source file | Grade | Notes |
|---|---|---|---|---|
| R1 | Closed-form GDN jump-step gates: `beta_eff = 1−(1−β)^c_eff` + per-head log_decay_mult/beta_bias/v_scale; C-token state advance in one recurrent step | `include/photon_adapter.cuh` (`PhotonGdnLayerGate`), `csrc/photon/post_l2_chunker.cu` | B− (face-or-rule; face-risk vs the chunked-GDN family) | New axis — dedup clean at verdict (zero `beta_eff|c_eff|jump.step|state jump` hits, coordinator + reviewer greps both zero, 2026-12-09). Modelless POC filed: `riir-infer/.issues/1304` (decay-exact + write-approximation boundary; trained corrections stay out of the modelless claim). Prior-art carve: DeltaProduct arXiv:2502.10297 owns the TRAINED math; the serving-over-frozen-engine shape is the candidate. |
| R2 | EXL3 sm86 trellis prefill GEMM: BM64×BN128 tiles matching WHT-128 1:1, BK64 32-barrier pipeline, cp.async.cg 16B zero-fill overlap, trellis `__ldg` + dequant into bank-conflict-free smem, FP16-accum mma.sync m16n8k16; "142-TFLOPS" (their claim, unverified) | `csrc/exl3_sm86/gemm_trellis_prefill.cu`, `mcg_codebook.cuh` | B/B− (UPSTREAM: n/a — fresh code; face-risk HIGH) | The EXL3/trellis corpus face set is BROAD (reviewer re-grep): gpu_110, **120** (uzu trellis tape decode + trellis-GEMM narrow-M plan finalist + Hadamard runtime-specialize), 125, 145 (exl3-span-view planning), 147 (EXL3 L1 no-allocate), 156, 161, 177, 180 (tier-stable chunk segmentation in `metal_exl3/prefill_steps.zig`), entries_gpu_27 tensorfold exl3-fwht128 rider. R2's fused-prefill-GEMM axis may be partially owned — T0 re-grep the specific tile/cp.async mechanism before grading. |
| R3 | QSA paged-int8 KV: per-page int8 K/V + fp16 scales across 10 layers (256 tok/page; footprint table in-source), MQA indexer KV lane, budget ≤ 512 blocks/2048 tokens | `csrc/attention/qsa_paged_int8.cu` | B− (face-risk) | The Qwen4 kernel family has partial coverage: entries_gpu_26 already carries an exllamav3 `qwen4_exp_mtp.py` rider (Qwen4-MTP-adjacent); ds4's `qwen4.metal` was mined at B118. The paged-int8+scales-in-footprint-table + indexer-lane shape is the candidate delta. |
| R4 | Host KV tiering: 20 GiB tier-2 host-DRAM overflow (`tier2_cold_kv.cu`), 24 GiB prefix ring cache, 2 MB hugepages for host→GPU DMA throughput (`host_hugepage_dma.cu`), static VRAM arena allocator | `csrc/attention/tier2_cold_kv.cu`, `csrc/runtime/{prefix_ring_cache.cu, host_hugepage_dma.cu, arena_allocator.cu}` | C+/B− | Host-orchestration family; the hugepage-DMA + ring-cache shapes look unowned — T0 verify vs the io/pinned-memory corpus faces. |
| R5 | DFly2 zero-KV drafter: 3-layer Cross-QSA reading the TARGET's KV at L15/L27/L39 directly (zero own cache), group-32 symmetric INT4, FlashHead-48K Q4 head; graph runner | `include/dfly2_drafter.cuh`, `csrc/spec_decode/dfly2_graph_runner.cu` | B− (face-risk vs entries_gpu_07 checkpoint rule + specdec graph family) | The zero-draft-KV cross-attention axis is NEW vs the corpus's speculative-checkpoint copy-avoidance rule (KV skipped by read/write order) — different mechanism (shared target KV vs skip-by-ordering). Face likely. |
| R6 | Track-2 campaign decision content: verify-graph padded-uniform-decode capture blueprint (static block tables, row-count buckets {2,4,8,16}, padded null-state rows — vLLM PR #61528/#61952 lineage); K8V8 KV (+11–14%/class at equal VRAM, ctx 90k→164k); DSpine block_size 2..16 lever (block 5–6 beat 16 by 24–29% e2e on memory-bound, z-lab #151); boot shape-walk warmup (+22% fresh-server); prefill chunk 2048→8192 (+10% first-4k) | `REPORT.md`, `RESEARCH.md`, Track-2 python | decision content, rust_perf-adjacent | K8V8 is a FACE on our q8kv lane (DEFAULT-ON FOSCAR, riir-infer Issue 1211) — third-party corroboration, never a new rule. The verify-graph blueprint is lane intel for any hybrid-recurrent graph lane in riir-infer-gpu. |

Drops (graded at verdict): the HTTP server surface (ambient — httplib + json.hpp vendored), the tokenizer/chat-encoder plumbing (ambient), the samplers (248k-vocab softmax/sampling — softmax-family, out of sigmoid law scope for corpus rules; ambient), `engine/tree_engine.py` (unopened — unverified, re-read at mine time).

## Dedup evidence (per the gate)

- R1: `beta_eff|c_eff|jump.step|state jump` → zero (coordinator grep + reviewer independent grep, both zero, this session); deltanet cluster (gpu_01/02 riders B22/B24/B28/B114/B118/B251/B322) covers warp reductions, int64 addressing, chunked-prefill forms, checkpoint copy-avoidance — none covers gate-composed state advance. PASS.
- R2–R5: face sets named above; T0 mine-time re-grep is a binding task in the batch plan (458), pre-seeded with the fuller EXL3 list (condition (b)).
- R6: K8V8 → our `quant/q8kv.rs` + Issue 1211 lane (face); verify-graph → gpu_111/23 graph families (face).

## Lane intel (HIGH — the strongest axis)

1. **Acceptance wall, third independent source**: nefon's honest ceiling — "committed-tokens-per-round is the wall — 6.2 (code) / 2.7 (prose) per 42-46 ms round" — joins (i) riir-infer 1183 (mean_j 2.565 untrained on the fixed forward; 2.740 best trained, plan-492 stop) and (ii) riir-ai plan 614's M5-verify gate (L_eff ≥ 4.70–10.26 vs best measured 2.83). **Class change, not a retune** — the standing reading for every specdec re-open.
2. **League threat row (2026-11-25, verbatim)**: "Q2_0 ternary is now MERGED in stock llama.cpp (PR #29600 + FWHT kernels per backend)"; "-mtp GGUF variants carry a PrismML draft head (1.5–1.8× NVIDIA decode, RTX 4090 204 tok/s = 1.83×)". Our specdec lanes closed negative (1179 T1 / plan 639 T5 leg-B; 1253 closed 2026-12-09). The opponent owns specdec; the wall is acceptance.
3. **Verify-graph capture root-cause chain** (REPORT/RESEARCH): AcceleratorError under capture → warmup/capture divergence (exllamav3 issue #501, `EXL3_DSA_TOPK_SPLIT=0` workaround) → upstream BC-graph replay "fastest mode measured" (issue #457/PR #489); vLLM PR #61528 (Mamba2 in piecewise graphs 24.9→10.3 ms) + #61952 (GDN core branch-free with padded null-state rows) — the blueprint for any hybrid-recurrent verify-graph lane.
4. **DSpine drafter cost anatomy**: their port's draft pass 8.7–10.5 ms vs official 0.15 ms/round — "our port's kernelization, not the architecture" (once-built TG/TSV tables, FP8-coarse + BF16 top-16 rescore, captured graph; Marlin head option) — directly consumable when/if 1183 re-opens.
5. **EXL3 lane reference**: riir-infer's EXL3 is CPU-reference + dequant-only GPU; nefon's sm86 fused trellis GEMM kernels are the reference for a fused arm IF ever wanted (no current lane demands it).
6. Absolute tok/s (147 code / 96 prose / 234 structure on a 3090; 8.7–14K tok/s prefill; 142 TFLOPS) are their own numbers under a disclosed ±15–20% noise band, cross-card/cross-quant — **never transfer**; only the wall corroboration + config deltas transfer.

## Product-coverage axis

Moderate: deepens the EXL3/exllamav3 kernel family, the specdec graph family, and seeds the Qwen4-architecture kernel family (QSA/indexer). Follow-up pool: exllamav3's own kernel tree (upstream of this whole family), Tencent/DSpine official plugin (the once-built-tables tail), vLLM spec-decode graph PRs (#61528/#61952 lineage), z-lab/dflash. Accumulation clause: sources read before the batch window fold into Batch 479.

## Caveats (honest)

- WIP-adjacent: single-author campaign repo; README layout block stale vs tree (condition (c)); pin sha not exposed on landing pages — re-verify at T0 (condition (d)).
- Unread files disclosed: only heads of `photon_adapter.cuh`, `post_l2_chunker.cu`, `gemm_trellis_prefill.cu`, `qsa_paged_int8.cu`, `dfly2_drafter.cuh`, `tier2_cold_kv.cu` header region + README/RESEARCH/REPORT; everything else "re-read at mine time".
- Unverified claims: all performance numbers are the source's own, single-source, ±15–20% noise band disclosed — provenance only.
- The adapter weights are frozen artifacts; NO training code in the repo (distillation provenance undisclosed) — consume-as-artifact only, never assumed reproducible.
- The Qwen4 base model itself is NOT supported in riir-infer (zero `qwen4` hits; the format is supported — `quant/exl3.rs` mul1/mcg markers verified). Any Qwen4 lane is its own future decision.

## Recording

Queue line: `.distill/001_mining_queue_snapshot.md` (same commit). Batch plan: `riir-refine/.plans/458_nefon_kernel_opt_batch.md` (STAGED; nominal Batch 479). Paper-side record: `riir-infer/.research/053`. Session: zed@m3, epoch 1797 (2026-12-09); `.raw/nefon` rm'd at the filing commit.

## Landing addendum (Batch 479, 2026-12-09, amo-idle-b479@amo)

**Status: LANDED as Batch 479** (`entries_gpu_183` — 6 rules + 8 count-neutral faces; corpus 1176 -> 1182; the batch gate session `14ef809a-c104-45e3-a27d-a0501c0fe719` round-1 AGREE with conditions folded). T0 re-clone HEAD == pin `19af3c85d` EXACT, MIT verified; the full-tree read (both axes, two reader passes, all files in full) surfaced the two extra rules (`dual-slot-recurrence-state-replay-ring-partial-accept`, `topk-before-softmax-renorm-identity`) and the faces ledger; the R2 binding falsifier EXECUTED (the pipeline halves demoted to gpu_09 faces, the geometry-to-epilogue alignment survived); R11 WY prefill OWNED (gpu_93+gpu_24); R13 downgraded (the uniqueness producer in engine.cu unverified); the weak leads (arena freeze, L2 persistence, VarA zero-shuffle, zero-smem tiny-MoE, the TWO aux-stream fork finds cross-corroborated but both weak vs gpu_16's measurement discipline, slot-indexed partials) + ~20 further face leads (the Ballot-worklist/PRMT-dequant/IR-pinned rows with named owners in the reader reports) recorded NOT landed. 37/37 quotes grep -F verified at the pin BEFORE landing. The verdict's K8V8 + lane-intel rows stand unchanged (the acceptance-wall triple-source + the league threat row ride `riir-infer`'s lanes, never a corpus claim). `.raw/nefon` removed at the landing commit.
