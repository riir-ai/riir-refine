# 463 — the mlx 83-commit window batch (ml-explore/mlx c69303b0 → 9cb7f69b)

**Status:** RECORD — kernel tranche LANDED as Batch 437 (2026-12-01, entries_gpu_175, 3 rules + 4 count-neutral faces); the sec tranche landed earlier under the same plan (`e07965c9` + `2f436ec4`, sec 109→113); the rust_perf tranche (`per-group-reciprocal-scale-fold`) is HELD — its bmo bench cell did not support the speed claim (push form 1.3–7% faster, the vectorizable in-place form 7–12% SLOWER at ≥ 64K; fidelity cost 1 ulp on 25% of elements + code flips at ties + the guard-in-reciprocal sign-of-zero trap); staged on the local ref `refs/wip/plan421-rustperf` (`21fe31d5`), numbers in Plan 421's T3 row.

## Source

- ml-explore/mlx, MIT. Window base `c69303b0` (2026-11-03, the B410/B411/B412 pin) → T0 fresh clone `9cb7f69b` (84 commits ahead; `.raw/mlx-window`, removed at the plan's teardown). Every quote in the landed rules was re-read byte-exact at `9cb7f69b` by the landing lane (comment text joined across `//` line breaks).
- Upstream state (P113): every mined mechanism is PRESENT at the pin (the int8 NAX QMM lane is default-on, `MLX_ENABLE_INT8_QMM` default 1) — decision content only, never an outbound PR.

## Landed — kernel tranche (Batch 437, entries_gpu_175)

| rule | category | grade | source | fixture |
|---|---|---|---|---|
| `affine-bias-term-trailing-group-axis-mma-hi-lo-sums` | B compute | A− (re-scoped) | `quantized_nax.h:2466-2469`, `:2650-2651`, `:2681-2694`, `:2346-2350` | b437 R1 (4 arms) |
| `few-outputs-split-second-pass-break-even` | E parallelism | B+ | `row_reduce.cu:289-294`, `:383-391`, `:412` | b437 R2 (5 arms) |
| `class-relative-split-cap-min-partition-work` | E parallelism | B+ | `metal/quantized.cpp:1156-1165`, `:1499-1506` | b437 R3 (5 arms) |

All three suggestion-only, NotBenchable-by-platform (Metal NAX / CUDA occupancy wall metrics; the algebra and admission arithmetic ARE the fixtures).

Count-neutral faces (same commit): `fp32-input-hi-lo-two-fp16-mma-columns` (gpu_159 — the precomputed-stored-in-tensor limb pair), `lop3-int4-to-half2-dequant` (gpu_09 — the biased-code → signed-byte carry-free add+xor, the 6-bit spread is the new atom), `fewrow-mma-fragment-matvec-silicon-tiered-dispatch` (gpu_119 — the ~1.5 tiles/core + M ≥ 32 admission floor), `deferred-correction-rides-rescale-periodic-flush` (gpu_151 — the same 1.5·2^23 anchor on the CPU exp path).

## The T1 re-scope (landing-HEAD dedup — the Batch-409 prior-coverage lesson, fired)

The scaffold (`97038060`) framed rule 1 as `group-boundary-int8-mma-deferred-descaling` — int-exact MMA inside the group, the dequantizing scale paid once at the group boundary. The landing grep (three vocabularies: `zero-point|bias term|sum(x)`, `int8|dp4a|imma|integer-mma`, `extra mma|group axis|ones column`) found that law OWNED by `integer-mma-span-epilogue-dequant` (gpu_20, B107 — int fragments per span, dequantize once at the span boundary). The rule was re-scoped to the residual no owner holds: the bias term `f·sum(x)` for ALL groups paid as ONE trailing group-axis GEMM on the matrix unit (`[rows × K/G] × [K/G × N]`), the sums carried as hi + lo limbs, the signed-code offset re-entering as a second trailing pair against the scales — versus the per-group epilogue form of gpu_20 / gpu_136. Two scaffold claims were also corrected: the int32 envelope (the scaffold's "~2^24/8 MACs" → the exact `G·127·128 < 2^31`, any group ≤ 2^17), and the kin cite (`deferred-correction-rides-rescale-periodic-flush` lives in gpu_151, not gpu_136).

Rule 3's nearest kin is `splitk-tier-ladder-per-tier-ceiling-min-partition-inputs` (gpu_117): same genus (tg/core budget + min-partition floor + doubling). The owned delta is the KEY — the budget varies with the kernel class's per-threadgroup duration (int ~4 tg/core vs fp ~6·max(K,2048)/2048, capped 256) while the ceilings move the other way (8 vs 4); gpu_117's tiers are fixed per GPU family. Recorded in-rule as compose, not merge.

## Fixture gate

`src/domains/kernel_opt/corpus/fixtures/b437_fixtures.rs` — 17 tests, standalone `rustc --edition 2021 --test` at debug AND -O, all green, zero warnings, re-run after rustfmt. Mutation probe: changing the trailing offset to 7 reds R1; the hi-only vs hi+lo arm measured a ~2173× pooled error ratio (bar 10×).

## Drops (honest, T5)

Recorded in Plan 421's T0 row: `sincos_checked` (prior pin), QQMatmul validation throw, empty-tensor guards ×4 classes, `quantize_impl` alloc plumbing, arch-suffix detection, double-buffered staging (prior pin), bit_cast plumbing, fuse Groups merge/unmerge plumbing. The staged `grouped_mm` cudnn MoE path produced no candidate in the T0 slate (not read past the T0 pass — UNSEEN, not a verdict). The horizontal-fusion pass (`mlx/compile/fuse.cpp`, byte-scored pair candidates + the `is_connected` cycle refusal) stays LANE INTEL — no compiler-fusion lane in the corpus to host it.
