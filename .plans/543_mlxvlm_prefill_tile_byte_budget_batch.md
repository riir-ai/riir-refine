# Plan 543 — Batch: mlx-vlm #2941 prefill tile byte-budget + nested KV quantization
**Status:** LANDED — Batch 551 corpus `245d99b5`; wide verification PASS (amo job `8e356d55`, shared 4c, pinned 9-sibling mirror @ `245d99b5`: wide lib **4886 passed / 0 failed / 9 ignored** in 516 s; job closed, mirror auto-torn-down, verified on-box 08:2xZ). Prior: verdict gate session `554073bf-ced0-4805-a811-4a54cf767bf5` r1 REVISE folded / r2 AGREE; research note `.research/543`; verdict YES B−, yield 1–3 rules + 0–1 face (delivered: R1+R2 rules, R3 as the module-130 extension)
**Lease closed:** zed-orch-m3@m3, 1797487074, was expires 2026-12-19T06:00Z — folded at the T4 wide-PASS close (the lease was restored and held by codex-722c6732aedf@m3 per the row below; the closing act is the 08:2xZ docs commit)
**Lease closed:** codex-722c6732aedf@m3, 1797493464, expires 2026-12-19T07:44:24Z. Restored the prior lease after fleet confirmation `01a282f5-f432`. Missing local session records did not establish inactivity.

## Goal

Transcribe Neywa-Labs/mlx-vlm PR #2941 (merge `a2301ac`, MIT) into the corpus: R2 `kv-quantization-recursion-covers-nested-containers` (rust_perf caching, the anchor), R1 `prefill-attention-tile-byte-budget` (kernel_opt host-orchestration, face-or-rule with a pre-registered demotion path), R3 `shape-derived-offset-runtime-kernel-input` (kernel_opt dispatch, face-or-rule, contested). All suggestion-only NotBenchable-by-domain (the Batch-136 taxonomy; win metrics = MLX allocator peak + TTFT).

- [x] T0 — re-clone `.raw/mlx-vlm` at merge `a2301ac` (blobless, shallow); verify LICENSE in-tree (MIT claimed); byte-re-verify every Research-543 quote at the pin; **T0b unread residue:** `mlx_vlm/models/cache.py` (CacheList internals), `models/base.py` SDPA, `generate/common.py` context around `maybe_quantize_kv_cache`, the inkling2 config — read or explicitly dropped with reasons
  - T0 DONE 2026-12-17 zed-orch-m3@m3: clone blobless at full pin `a2301acb35e488bb565178b3715c849bf7aa8b98` (HEAD rev-parse exact; short-sha fetch needed the API-resolved full sha — GitHub refuses bare short refs), LICENSE in-tree = "MIT License" line 1. Quote re-verification ALL PASS byte-exact: `_ATTENTION_TILE_BYTES = 256 * 1024**2` (inkling2/language.py:43), `rows = max(1, _ATTENTION_TILE_BYTES // (b * heads * (size + 1) * q.itemsize))` (:506), "Without evaluation, MLX's lazy graph can retain all tiles" (:552), `def quantize_uniform` (generate/common.py:260) with CacheList/list/tuple recursion (:268-276) + bounded-window guards (:264-267) + leaf `to_quantized` (:277), `q_offset` runtime kernel input (inkling/language.py:116,138,150,155). T0b residue READ: CacheList (cache.py:1609-1695) is a thin delegation composite with NO own quantize method (walk recursion is load-bearing — confirms R2's mechanism; `from_state` reconstructs via `globals()[c]`); `maybe_quantize_kv_cache` (common.py:160-258) shows the hybridize/turboquant branches share the same recursion shape + the last-layer skip comment; base.py SDPA (:527-600) dispatches quantized caches to specialized paths, falls to `mx.fast.scaled_dot_product_attention` — no dense bias materialization; inkling2 config = frozen dataclasses, the tile budget is a module constant not config (consistent with the note).
- [x] T1 — dedup re-verification at landing HEAD, both vocabularies, INCLUDING `.research` (first-verdict qualification: 493/192 prior mentions). **R1's five-owner adjudication set (the gate for rule-vs-face):** `sdpa-backward-as-tiled-matmul-bounded-materialization` (entries_gpu_65), `windowed-parameter-nyi-gate-forces-full-work-fallback` (entries_gpu_164), `row-independent-pass-block-bounded-scratch` (**entries_gpu_68** — Batch 199; NOT entries_gpu_199, that file is unrelated), `chunk-tier-stable-segmentation-under-host-parameter-variation` (entries_gpu_180), `chunk-cut-invariant-kernel-choice-opt-in` (entries_gpu_204). R1's separable atoms: budget-to-rows derivation, eval-boundary placement (lazy-graph retention), forward-prefill regime. **Demotion path: R1 → forward FACE on gpu_65 (+ gpu_68) if the fixture cannot separate those from the family.** R3 adjudications: `declared-max-array-taxed-per-thread-under-runtime-bound` (gpu_06, opposite direction), `pipeline-cache-key-covers-every-function-constant` (B129), gpu_152
- [x] T2 — authoring: R2 entry (rust_perf corpus, caching category — fixture = container × bits matrix, idempotence, byte-pins vs the reference quantizer, bounded-window + converter-state preservation); R1 entry-or-face per T1; R3 entry-or-face per T1
- [x] T3 — fixtures standalone-compiled AND executed debug AND -O (original Rust; never paste source)
- [x] T4 — gates: lib tests (default + touched postures), clippy -D ×3 postures, fmt (bare rustfmt per touched file), retrieval floors both lanes, pins_manifest --write, G1 census touch if corpus files move — LOCAL legs passed 2026-12-17 (4,193 default lib + 3,568 expanded, clippy -D ×3, G1 362/0 incl. R1 parse-only row, retrieval recall 89.5/94.1/95.8 top-1/3/5 over 238 spans, zero skips — see the T4 note below); WIDE leg PASS amo `8e356d55` (4886/0/9 in 516 s, exit 0)
- [x] T5 — count pins one-landing: pins_manifest + AGENTS + README + .docs/11_domains + health_views + the rust_perf/kernel narrative chains
- [x] T6 — Research 543 status → LANDED row in `.distill/001_mining_queue_snapshot.md` (same commit as the corpus delta); verdict-gate session id carried
- [x] T7 — dual_allocation_gate.py after fetch, pre-push; commit+push develop (`feat:` prefix for the corpus landing); teardown `.raw/mlx-vlm` + /tmp scratch at close — push `245d99b5` + allocation check done at landing; teardown completed 08:2xZ 2026-12-17 (`.raw/mlx-vlm` removed by the closing lane; `/tmp/p543-722c6732` was removed at the corpus push; amo mirror `01a28303` auto-torn-down, verified absent)
- [x] Lane intel follow-through (recorded-not-filed in Research 543): the home-stack clean report stands — no riir-infer issue (both defect classes verified absent, session evidence in the research note); if a league model ever gains a dense additive bias, gpu_65/gpu_68 + the budget law are the reference design

## Non-goals

- No serving-side code change in riir-infer (verified clean).
- No skill (procedure axis NO — the PR's validation recipe restates house bench discipline).
- No outbound-PR (P113: merged — their own landed decision).

## Batch 551 decisions and fixture coverage

Lease `77c06a98` follows the source check at `8966e055`. Rechecked
`byte.?budget|attention.?tile|lazy.?graph|mx.eval|kv.?bits|quantize.*cache|nested.*cache|CacheList`
in the domain sources and `mlx-vlm|mlx_vlm|Inkling-2` in the research and
distill records. Research 493 and 192 mention the project. The watermark
example in Rust module 170 governs prefix compaction.

- **R1** adds a forward prefill rule. Module 65 covers backward attention,
  164 selects the windowed path, 68 uses fixed scratch blocks, 180 stabilizes
  segmentation and 204 preserves kernel choice. Here the number of query
  rows depends on the current key extent and bytes per element. Each tile
  needs an evaluation boundary. The example refuses an impossible one-row
  budget instead of silently exceeding it. The cap applies to each temporary.
- **R2** adds a caching rule for nested containers. Its standalone Rust test
  compares 18 combinations of two container layers and bit width, including
  idempotence, the conversion threshold, preserved windows and converter
  state. Fixed byte values check a toy packer. They do not validate MLX
  quantization numerics.
- **R3** extends `blueprint-minimal-compile-specialization-key` in module 130.
  A shape-derived mask offset can travel as runtime data. Module 06 concerns
  storage bounds, 35 covers genuine function constants and 152 covers grid
  invariance. No additional rule is needed.

Debug and optimized Rust fixture runs checked R1 across 1,025 queries with
3, 7, 15 and 31 keys, empty requests, zero width, arithmetic overflow and
insufficient budget. R3 compared causal masks for query lengths 0–31 and
key lengths from the query length through 127. All examples are advisory.
GPU peak memory, numerical parity on MLX and first-token latency were not
measured. No serving change or speedup claim follows from these fixtures.

Local verification on 2026-12-17 passed 4,193 default library tests (5 ignored)
and 3,568 expanded domain, retrieval and health checks (24 ignored, 1,366
filtered). Regenerating the compiled manifest and registering R1 in the
FlashAttnTiling category corrected the initial failures. Clippy passed
with warnings denied in default, rust_perf_bench without defaults, and
expanded configurations. The compiled manifest and prose agree. Kernel
G1 counted 362 executable passes, 898 parse-only including R1, zero failures.
Both new self-variants ranked first in domain. Across 238 labeled spans,
top-1/3/5 recall was 89.5%, 94.1% and 95.8%, zero skips.

- [x] Pushed the corpus after the allocation check. Removed the 6.8 GiB local target `/tmp/p543-722c6732` with 267 GiB available afterwards. The prior source verifier’s checkout remains untouched.
- [x] Amo job `01a28304-ffdf-73d3-bd57-474c8e356d55` on `245d99b5` completed 2026-12-17 at 08:10:59 UTC. The wide library suite with `kernel_opt,sec,latent_retrieval,ane_pregate` passed 4,886 tests with zero failures, nine ignored and zero filtered out in 516.19 seconds. The runner generated the ignored lockfile offline inside the mirror before running locked tests.
- [x] Confirmed both amo mirror roots and the initial job worktree and target were absent after completion. Local target `/tmp/p543-722c6732` was absent too. The lease holder retains the clean source checkout at `a2301ac` for T7 teardown.


- [x] T4/T7 close-out (zed-4f8221c0@m3, 08:2xZ 2026-12-17): the wide verification job `8e356d55` reached exit 0 — `test result: ok. 4886 passed; 0 failed; 9 ignored; finished in 516.19s` (the log tail was read on-box before purge; the rig end-mail path delivered the fixture-job mails but the wide job's own end-mail was consumed by the holder's live lane — the log is the receipt). The failed pre-retry chain stands recorded in the note above (0bdb5747 / 148a5bea / c5c03cfc — sibling-mirror and `--locked` classes, each named).

```text
katgpt-rs@3f8142a0b3314e3a449f30d29622420e11daa705
riir-ai@ddadd7ed6309b181647e890be59f18fb9e707379
riir-auth@adbae9c3c77dc3d44fba5cf8aefa365a95b24dc9
riir-infer@4c944c2cba6ed595804b8ee8701c861e03cb6d1c
riir-kat@3988977577f3007bdccee5c7a19d1c85481a6876
riir-ledger@f13958fd72c7f524917879c318797a72d96a8891
riir-llm@67c7c6d01c7c5e74a9ae252e43a9c05b737c566c
riir-neuron-db@070c4ab1079a7474a3335d02c12bb2839880ee66
riir-reflexer@c6baf05c5ecfa304db8456318ef513df2bf0fd34
```
