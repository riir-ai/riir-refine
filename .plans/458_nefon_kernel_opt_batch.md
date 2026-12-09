# Plan 458 — nefon (catonooka/nefon) kernel_opt mining batch — STAGED

**Status:** STAGED — nominal Batch 479; verdict `riir-refine/.research/492` (gate session `8157487a-d3bb-43ea-879f-eb5da8e5128c`, round-1 AGREE)

Source: `github.com/catonooka/nefon` @ `19af3c85d5f08f947cd199f681b07b8c4fd79408` (MIT). Route: kernel_opt PRIMARY / rust_perf SECONDARY. T0 re-clone re-verifies pin + LICENSE (condition (d)); read the tree, never the README layout block (condition (c) — hyperfold→nefon rename half-landed upstream).

## Tasks

- [ ] T0: fresh shallow clone `.raw/nefon` at the pin; re-verify sha + LICENSE at the pin; full-tree read (only heads were read at verdict — everything below re-reads in full).
- [ ] T1: dedup re-verification with the PRE-SEEDED face set (condition (b) — reviewer's fuller grep): EXL3/trellis faces at entries_gpu_110, **120** (uzu trellis tape decode + trellis-GEMM narrow-M plan finalist + Hadamard runtime-specialize), 125, 145 (exl3-span-view planning), 147 (EXL3 L1 no-allocate), 156, 161, 177, 180 (tier-stable chunk segmentation `metal_exl3/prefill_steps.zig`), entries_gpu_26 (`qwen4_exp_mtp.py` rider), entries_gpu_27 (tensorfold exl3 fwht128 rider); GDN/specdec faces at gpu_01/02 (B22/B24/B28 cluster), gpu_07 (speculative checkpoint copy-avoidance), gpu_111/23 (graph families). R2/R3/R5 annotated FACE-RISK-UP.
- [ ] T2: entry authoring per the ranked table (492 §Ranked): R1 jump-step gates (face-or-rule vs chunked-GDN family — the modelless POC `riir-infer/.issues/1304` owns the math half; the corpus entry carries the SERVING shape only), R2 EXL3 sm86 prefill GEMM tile/cp.async mechanism, R3 QSA paged-int8 + indexer lane, R4 tier-2 KV + hugepage DMA + prefix ring, R5 DFly2 cross-attention zero-KV drafter, R6 Track-2 decision content (verify-graph blueprint as decision content; K8V8 as a FACE on the q8kv lane — never a new rule).
- [ ] T3: fixtures — standalone-compiled AND executed debug AND -O before entry (R1's fixture is the POC 1304 result itself — cite it, do not duplicate the harness); every quote byte-verified at the pin.
- [ ] T4: standing gates (kernel_opt lib + clippy −D + retrieval floors + G1 census with the emit-status store re-emit riding the landing).
- [ ] T5: count web one-landing (AGENTS + README + .docs/11_domains + health_views + tests needles + pins_manifest --write with the corpus change).
- [ ] T6: records one-landing (this plan's boxes, 492 addendum, queue-snapshot LANDING row); `rm -rf .raw/nefon` at the landing commit; df delta line.

## Falsifiers / bars (pre-registered)

- R1 face-or-rule decided by whether the fixture can express the serving shape (gate composition + truncation boundary) beyond the POC's math-only cell — if not, R1 lands as an annotation on the chunked-GDN family.
- R2 lands only if the specific tile geometry (BM64×BN128=WHT-128 1:1, 32-barrier BK64 pipeline, cp.async zero-fill) survives the gpu_120 trellis-GEMM-family re-grep as a new mechanism axis.
- K8V8: FACE only (our q8kv lane owns the rule).
- Any candidate whose regime conditions presuppose their static VRAM arena / 24-GB-card posture without a portable shape → NotBenchable-by-platform annotation, never a demotion of the source.

Yield estimate (from 492): ~2–4 rules + 3–5 faces post-falsification.
