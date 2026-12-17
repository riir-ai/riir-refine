# Research 543 — mlx-vlm PR #2941 distill: prefill tile byte-budget + nested KV quantization
**Status:** MINED in Batch 551 — two rules and one extended example (verdict YES B− corpus / lane intel LOW-MEDIUM / product coverage modest / procedure NO; verdict gate sessions claude_code `554073bf-ced0-4805-a811-4a54cf767bf5` — round 1 REVISE folded, round 2 AGREE with one citation fix applied)

## Source

- URL: https://github.com/Neywa-Labs/mlx-vlm/pull/2941 (mirrored/merged as Blaizzy/mlx-vlm#2941) — "Bound Inkling 2 prefill memory and quantize nested KV caches"
- Merged 2026-12-15 into Blaizzy/mlx-vlm `main`; merge commit `a2301ac`; head branch `pc/inkling-prefill-memory` = `41da68d` + `c98fb9b`. Inspection date 2026-12-17 (m3, this session) — read over the wire (PR `.diff` + PR page); **no `.raw` clone was taken** (nothing local to tear down); the batch lane's T0 re-clones at `a2301ac` and byte-re-verifies every quote before any corpus edit.
- License: MIT per repo (mlx-vlm class); the wire fetch does not carry LICENSE — **T0 re-verifies in-tree at `a2301ac`** before any fixture authoring.
- Closes #2933. Related: #2805 (fused attention + opt-in int8 KV), #2793 (hybrid rotating caches + Gemma 4 shared-KV). Ecosystem consumption: oMLX #6481 (closed, same byte-budget tiling form), omarchy-mlx #2490 (pin bump to v0.8.5), unsloth-zoo #3807.

## What the PR does (the two mechanisms + one kernel change)

1. **Query-tiled prefill attention under a per-tensor byte budget** (`models/inkling2/language.py`, `_ATTENTION_TILE_BYTES = 256 * 1024**2`): long-context Inkling-2 prefill materialized per-head attention biases and — under uniform KV quantization — score/softmax buffers; at 60k keys × 2,048-query chunk these exhausted memory. Fix: rows = `max(1, budget // (b * heads * (size + 1) * q.itemsize))`; the query axis is tiled; **`mx.eval(q, k, v, r, sinks, proj)` before tiling and `mx.eval(out)` per tile** — verbatim: "Without evaluation, MLX's lazy graph can retain all tiles and recreate the full prefill peak." Training keeps the unsplit differentiable path; the caller's chunk size unchanged; every tile keeps the original query positions, all keys, relative bias, padding, query-dependent sinks.
2. **Recursive uniform KV quantization** (`generate/common.py`, `quantize_uniform`): the old top-level walk skipped Inkling's nested `CacheList` entries, so `--kv-bits 8` silently left the global caches unquantized. Fix: recurse `CacheList`/list/tuple; preserve bounded windows (`RotatingKVCache`, bounded `AttentionSinkKVCache`) and conv state; use each leaf's OWN converter (QSAKVCache → QSAQuantizedKVCache preserves indexer state); idempotent (second call no-op); converted bytes pinned against `mx.quantize`.
3. **Shape-generic banded-mask kernel** (`models/inkling/language.py`): the mask kernel's `S - LQ` query offset becomes a runtime `q_offset` input — "exactly one pipeline is compiled per layer kind instead of one per (LQ, S) pair."

## Measured (source-reported, Apple M5 Max 128 GB, MLX 0.32.4; provenance, never bars)

- Matched single-layer attention (b1, 24Q/8KV, d128, BF16, 8-bit KV, 60k keys, 2,048 queries): temporary MLX allocator peak above resident inputs **24.231 GB → 1.120 GB** (≈21.6×); two fresh-process measurements per variant in reversed orders, agreeing.
- Tile-budget tuning at 90k, matched full-model requests: 64 MiB 205.60 s / 220.98 s TTFT vs 256 MiB 154.86 s / 191.06 s (−24.7% / −13.5%); MLX peak ~29.6 GB both budgets. The budget trades per-tile peak against tile count (34 vs 137 evaluated calls per global layer) — one constant tunes it.
- Honesty disclosures in-source (positive instances of house practice, recorded never landed): outputs "not bit-identical", max abs 0.00003052; load classes disclosed; no pooling; a 400k experiment interrupted and NOT claimed as a supported context limit; the 36 GiB "guideline is not a hard cap".
- Tests: tiled-vs-unsplit reference parity at bf16/fp32 × sliding on/off × bits none/4/8 with budget-forced tiny tiles; padded prefill + sinks; nested quantization (container × bits matrix), idempotence, byte-pins, specialized-converter state preservation; looped prefill→decode quantization continuity; training-gradient path.

## Verdict (per track)

1. **Corpus: YES B−** — 1 anchor rule + 2 face-or-rule candidates, all suggestion-only NotBenchable-by-domain (win metrics = MLX allocator peak + TTFT; the Batch-136 annotation class):
   - **R2 `kv-quantization-recursion-covers-nested-containers`** (rust_perf caching, the ANCHOR, near-certain): a uniform conversion pass over a composite prompt cache must recurse every container class, preserve bounded-window members and auxiliary state, use each leaf's own converter, be idempotent, and pin converted bytes against the reference quantizer. Defect class: a top-level-only walk silently leaves members unconverted — memory paid, feature silently absent. Bounded fix-space + regime + our own fixtures.
   - **R1 `prefill-attention-tile-byte-budget`** (kernel_opt host-orchestration, face-or-rule): bind per-launch dense attention temporaries by a byte-budget query tiling with an evaluation/submission boundary between tiles. Three separable atoms: (a) the budget-to-rows DERIVATION (variable, batch/heads/kv_len/itemsize-derived vs the family's fixed blocks), (b) the EVAL-BOUNDARY placement (lazy graphs retain tile closures and recreate the peak — genuinely unowned; the corpus's graph rules are CUDA-graph capture class, not lazy-eval), (c) the forward-prefill regime. **Pre-registered demotion path: forward FACE on gpu_65 (+ gpu_68) if the fixture cannot separate those atoms from the owned family.**
   - **R3 `shape-derived-offset-runtime-kernel-input`** (kernel_opt dispatch, face-or-rule, CONTESTED): move a shape-derived scalar to a runtime kernel argument to cut compile-key cardinality to one pipeline per layer kind. Mandatory both-directions adjudication vs `declared-max-array-taxed-per-thread-under-runtime-bound` (gpu_06 — the OPPOSITE direction: compile-time bounds buy register promotion; disjoint regimes: compile-cost-bound JIT runtimes vs register-promotion-bound precompiled kernels) + `pipeline-cache-key-covers-every-function-constant` (B129, key completeness) + `verify-parity-position-pure-grid` (gpu_152).
2. **Lane intel: LOW-MEDIUM.** League: NO scored row moves (Inkling-2 = 26B looped MoE, league-external per the maya verdicts' arch classification; mlx-vlm is watch-class Apple runtime beside mlx/omlx/tensorfold already ledgered). This PR is the Python/MLX side of mechanisms the ledger already tracks on the Zig/Swift/Metal side: TensorFold inkling2 metal #5917 (mined — gpu_152 + gpu_180), oMLX #6481 (closed, same byte-budget form), oMLX PR-1692 (mined, batch #14/Plan 526). Prior mlx-vlm mentions: `.research/493` (Merlin uses mlx-vlm as its pipelined mx.async_eval baseline — same model family) and `.research/192` row 16 (JustFit 6.93× the mlx-vlm context baseline). **This is the first mlx-vlm VERDICT** (no prior distill verdict exists — greps over .distill AND .research).
3. **Product coverage: modest** — deepens the corpus's Apple-runtime/MLX-serving family (mlx B404/B273, mlx-serve B242/B398-B401, omlx PR-1692 B517, tensorfold, splash precedents); no famous-lib seeding (MLX is Python/Swift, not a Rust lib).
4. **Procedure: NO** — the PR's budget-sweep table + fresh-process A/B + output-diff disclosure restates house bench discipline (bench_preflight + entries_96 lower-median-pair); no new agent-executable procedure; no skill (amend-first law satisfied by non-authoring).

## HOME-STACK CHECK (the owner's ask: "check and fix our code if has") — riir-infer VERIFIED CLEAN, no fix owed

Both defect classes are structurally absent from our serving paths. Evidence (read this session):

- **Score/mask/bias materialization at prefill: ABSENT.** All serving prefill attention arms are tiled flash with online softmax over smem/register tiles: `qwen_attention_prefill_cmma_pv_cubecl.rs` (s_tile/p_tile [8×8] smem regions, 28 KB smem plan, accumulator fragments, online-softmax rescale — body read), `attention_cubecl` block-causal (1 KB smem scores, per-query serial), `attention_prefill_metal_tensor.rs` (matmul2d flash, header: "Q and P are half, scores and O accumulate in f32"), `prefill_cuda_attention.rs`/`_fa.rs` (online-softmax flash, headers), prefill chunk fixed 128, ANE `ane_prefill/bank.rs` (attention EXCLUDED from the bank — `None` for attention slots; fixed `block_tokens` 2048; byte ceiling enforced at registration). No dense additive mask or relative-bias tensor exists in the league models (Gemma-2 softcap computed per-pair in-kernel — `attention_cubecl/mod.rs` tanh sites).
- **KV-quant skip for nested caches: ABSENT.** Our KV quantization is quantize-on-write at the decode dispatch (`Q8KVBuffers::quantize_kv`, `Q8KVCache`, sink-guard sidecar deliberate) routed uniformly through `launch_q8kv_attention` at all three gemma2_cubecl dispatch sites behind the demote-only `RIIR_Q8KV_FOLD` — there is no post-hoc cache-walking conversion pass that could skip containers. The hybrid GDN+attention `HybridCache` never routes through any selective quantization pass.
- **Pipeline-compile explosion: ABSENT.** Pipelines key on compile-time layer constants (ktile64, template args); shapes are runtime; prefill chunk fixed.
- **Corroboration (not proof):** pp32k prefill league cells run at 0.76–1.00× vs llama.cpp on 128 GB boxes — a 24-GB temporary class would be impossible to miss.
- Residue disclosed: the tiled-cmma parent and the fa CUDA arm were read at header + tile-structure level, not line-by-line; the CPU parity oracles materialize per-head score vectors per query row (`vec![0.0; n_positions]` in tests/oracles — test-only, sequential, not a serving path).
- **No issue filed; no code changed.** The verify-recode hook: if a league model ever gains a dense additive bias (Inkling-class relative positions), the gpu_65/gpu_68 family + this note's budget law is the reference design.

## Dedup evidence (live greps this session, both vocabularies)

- Over `src/domains/**`: `byte.?budget|attention.?tile|score.?tensor|bias.?tensor|lazy.?graph|mx\.eval|kv.?bits|quantize.*cache|nested.*cache|CacheList` — hits read and ruled: KV-quant rules own dequant placement/outlier spans/read-quantized arms (NOT conversion-walk coverage); tile rules own weight tiles (`dequant-once-per-k-tile-into-shared-memory`) not attention temporaries; zero owners of the container-recursion axis; the byte-budget axis owned only by the five family rules below.
- Over `.distill` + `.research`: `mlx-vlm|mlx_vlm|Inkling-2` — no prior mlx-vlm verdict; the Inkling hits are model-pack lane intel + maya-inkling engine verdicts (different sources).
- **R1's five-owner adjudication set (all verified landed this session):**
  1. `sdpa-backward-as-tiled-matmul-bounded-materialization` (entries_gpu_65, Batch 197) — bounded score-TILE materialization, MLX, backward/VJP side, `MLX_SDPA_VJP_BLOCK` env knob + tuning-tradeoff note. Closest kin.
  2. `windowed-parameter-nyi-gate-forces-full-work-fallback` (entries_gpu_164, Batch 404) — the mlx window-attention NYI gate routed windowed calls to the FULL-work path: O(L²) time AND peak memory. The forward O(L²)-peak axis on the same engine.
  3. `row-independent-pass-block-bounded-scratch` (**entries_gpu_68**, Batch 199 — the file is gpu_68, NOT gpu_199; gpu_199 is unrelated) — fixed 512-row blocks shrink GiB-class partials to one block. The FIXED-block pole of R1's variable budget-derived sizing.
  4. `chunk-tier-stable-segmentation-under-host-parameter-variation` (entries_gpu_180, Batch 459) — the segmentation plane of the query-grid family.
  5. `chunk-cut-invariant-kernel-choice-opt-in` (entries_gpu_204, Batch 525) — the variant-choice plane (TF_QWEN4_PREFILL_INVARIANT); cites gpu_180 by name.
  R1's verdict-stage claim "zero owners on the byte-budget attention-temporary axis" holds only because the family spells "tile"/"block", never "budget" — the T1 both-directions adjudication against all five decides rule-vs-face.
- R2's nearest kin: `cache-restore-adopt-or-drop-whole-entry` (rust_perf entries_99) — the composite-cache transaction axis; R2 is the WALK-COVERAGE axis (distinct). `outlier-span-escapes-quantization-via-lossless-sidecar` and the read-quantized arms — representation axes, not walk axes.

## Ranked candidate table

| # | Pattern | Source site | Grade | Notes |
|---|---|---|---|---|
| R2 | `kv-quantization-recursion-covers-nested-containers` | generate/common.py `quantize_uniform` | B− ANCHOR | UPSTREAM: present (merged — decision content, never PR); fixture = container × bits matrix + idempotence + byte-pins + state preservation |
| R1 | `prefill-attention-tile-byte-budget` | models/inkling2/language.py `_attention` | B− face-or-rule | Five-owner adjudication set (above); demotion = forward face on gpu_65+gpu_68; the eval-boundary + budget-derivation atoms are the separable content |
| R3 | `shape-derived-offset-runtime-kernel-input` | models/inkling/language.py mask kernel | C+/B− face-or-rule | Contested vs declared-max (opposite direction); may drop at authoring |
| D1 | 64-vs-256 MiB budget tradeoff (34 vs 137 calls/layer) | PR body | fold into R1 | the budget-vs-tile-count tuning datum; one constant |
| D2 | "not bit-identical, max abs 3.05e-5" + interrupted-400k NOT claimed | PR body | record never land | measurement-honesty positive instances |
| D3 | budget-forced-tiny-tile parity + padded rows + training-gradient tests | tests/test_inkling.py | record never land | G1 fixture discipline positive instances |

## Yield estimate

**1–3 rules + 0–1 face after ~50% falsification.** R2 near-certain; R1 lands rule-or-face per the T1 adjudication; R3 face-or-rule. Honest ceiling: this is a single-PR source inside a family already mined five deep.

## Honest caveats

- Single PR — thin surface; the surrounding mlx_vlm files (cache.py's CacheList internals, base.py SDPA) UNREAD (re-read rows in Plan 543 T0b); quotes come from the PR diff itself.
- All numbers source-reported on Apple M5 Max 128 GB — provenance, never bars; our league boxes never serve Inkling.
- License not re-verified in-tree at verdict time (wire fetch carries no LICENSE) — T0 binds.
- No `.raw` clone this session (read over the wire; the pin `a2301ac` is the provenance; batch T0 re-clones + byte-verifies).

## Queue slot

Batch plan: `.plans/543_mlxvlm_prefill_tile_byte_budget_batch.md` — Batch 551 added forward prefill tiling and nested KV conversion. Runtime offsets extend the existing minimal specialization key example.

NOTHING INVENTED — every quote read at the live PR diff/description this session; every corpus/queue claim a live grep this session. Session: zed (m3, GLM 5.3 Flash), epoch 1797515000.
