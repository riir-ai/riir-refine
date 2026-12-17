# Plan 543 — Batch: mlx-vlm #2941 prefill tile byte-budget + nested KV quantization

**Status:** STAGED — T0 IN PROGRESS (claim below; verdict gate session `554073bf-ced0-4805-a811-4a54cf767bf5` r1 REVISE folded / r2 AGREE; research note `.research/543`; verdict YES B−, yield 1–3 rules + 0–1 face)
**Claimed:** zed-orch-m3@m3, 1797487074, expires 2026-12-19T06:00Z

## Goal

Transcribe Neywa-Labs/mlx-vlm PR #2941 (merge `a2301ac`, MIT) into the corpus: R2 `kv-quantization-recursion-covers-nested-containers` (rust_perf caching, the anchor), R1 `prefill-attention-tile-byte-budget` (kernel_opt host-orchestration, face-or-rule with a pre-registered demotion path), R3 `shape-derived-offset-runtime-kernel-input` (kernel_opt dispatch, face-or-rule, contested). All suggestion-only NotBenchable-by-domain (the Batch-136 taxonomy; win metrics = MLX allocator peak + TTFT).

- [ ] T0 — re-clone `.raw/mlx-vlm` at merge `a2301ac` (blobless, shallow); verify LICENSE in-tree (MIT claimed); byte-re-verify every Research-543 quote at the pin; **T0b unread residue:** `mlx_vlm/models/cache.py` (CacheList internals), `models/base.py` SDPA, `generate/common.py` context around `maybe_quantize_kv_cache`, the inkling2 config — read or explicitly dropped with reasons
- [ ] T1 — dedup re-verification at landing HEAD, both vocabularies, INCLUDING `.research` (first-verdict qualification: 493/192 prior mentions). **R1's five-owner adjudication set (the gate for rule-vs-face):** `sdpa-backward-as-tiled-matmul-bounded-materialization` (entries_gpu_65), `windowed-parameter-nyi-gate-forces-full-work-fallback` (entries_gpu_164), `row-independent-pass-block-bounded-scratch` (**entries_gpu_68** — Batch 199; NOT entries_gpu_199, that file is unrelated), `chunk-tier-stable-segmentation-under-host-parameter-variation` (entries_gpu_180), `chunk-cut-invariant-kernel-choice-opt-in` (entries_gpu_204). R1's separable atoms: budget-to-rows derivation, eval-boundary placement (lazy-graph retention), forward-prefill regime. **Demotion path: R1 → forward FACE on gpu_65 (+ gpu_68) if the fixture cannot separate those from the family.** R3 adjudications: `declared-max-array-taxed-per-thread-under-runtime-bound` (gpu_06, opposite direction), `pipeline-cache-key-covers-every-function-constant` (B129), gpu_152
- [ ] T2 — authoring: R2 entry (rust_perf corpus, caching category — fixture = container × bits matrix, idempotence, byte-pins vs the reference quantizer, bounded-window + converter-state preservation); R1 entry-or-face per T1; R3 entry-or-face per T1
- [ ] T3 — fixtures standalone-compiled AND executed debug AND -O (original Rust; never paste source)
- [ ] T4 — gates: lib tests (default + touched postures), clippy -D ×3 postures, fmt (bare rustfmt per touched file), retrieval floors both lanes, pins_manifest --write, G1 census touch if corpus files move
- [ ] T5 — count pins one-landing: pins_manifest + AGENTS + README + .docs/11_domains + health_views + the rust_perf/kernel narrative chains
- [ ] T6 — Research 543 status → LANDED row in `.distill/001_mining_queue_snapshot.md` (same commit as the corpus delta); verdict-gate session id carried
- [ ] T7 — dual_allocation_gate.py after fetch, pre-push; commit+push develop (`feat:` prefix for the corpus landing); teardown `.raw/mlx-vlm` + /tmp scratch at close
- [ ] Lane intel follow-through (recorded-not-filed in Research 543): the home-stack clean report stands — no riir-infer issue (both defect classes verified absent, session evidence in the research note); if a league model ever gains a dense additive bias, gpu_65/gpu_68 + the budget law are the reference design

## Non-goals

- No serving-side code change in riir-infer (verified clean).
- No skill (procedure axis NO — the PR's validation recipe restates house bench discipline).
- No outbound-PR (P113: merged — their own landed decision).
