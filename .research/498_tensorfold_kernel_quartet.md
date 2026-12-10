# Research 498 — the tensorfold kernel quartet (Batch 485, slice B of the 11-13 delta-sweep pool)

**Status:** RECORD — Batch 485 landed (4 kernel_opt rules, all NotBenchable-by-platform; no GOAT cells owed).

## Source

ashhart/tensorfold (Apache-2.0 at v0.6.0+; T0 fresh clone `.raw/leads485`
2026-12-10, blobless shallow-since 2026-10-29). The 11-13 delta-sweep
(zed-d2d18aff-c2@m3) staged 21 kernel_opt + 4 rust_perf + 3 sec rows;
slice A (top-k trio + tie pair + NaN cluster) went to katgpt-rs-d5@amo
(plan 463); THIS lane took slice B — the strong tensorfold quartet, one
clone covering all four rows.

## The four rows

| # | pin | rule (landed) | category | grade |
|---|-----|---------------|----------|-------|
| R1 | `89ee4c89` "run the MoE router's wide calls on register tiles" | `moe-router-row-threshold-bit-identical-tile-routing` | D Dispatch | NotBenchable-by-platform |
| R2 | `e1da6cb6` "hip DeltaNet: prompt conv, split, norms and gates in one launch" | `segment-stage-chain-one-launch-bit-equal-fusion` | C Fusion | NotBenchable-by-platform |
| R3 | `b15794d4` "a skewed-row matrix tile, three blocks a WGP on gfx1151" | `row-pair-skew-offset-unpadded-lds-bank-spread` | A MemoryAccess | NotBenchable-by-platform |
| R4 | `7b9bd02e` "flash next metal: TF_FLASHNEXT_SCALE_INDEX" | `scale-bias-pair-dedupe-u16-index-table` | A MemoryAccess | NotBenchable-by-platform |

## T0 quote verification (2 reader subagents + coordinator)

- C1a (89ee4c89): **EXACT** — the ellipsis hides only the perf clause
  ", where they beat the untiled kernel;" (correctly excluded from the
  law claim). The ~15% figure is commit-body prose (GB10, no
  in-commit measurement artifacts). Threshold 257 is
  external-bench-set (`tf-cuda-test moe-router-bench`, not in-tree).
- C2a (e1da6cb6): **EXACT** — "Exactness: same bytes." paragraph
  present; the fusion is per-segment (7 launches → 1 per segment),
  the D2D conv-state handoff remains, o.fused() + key_dim==128 +
  conv<=8 gates; the gate stage is a VERBATIM copy including the
  no-op spellings (xa * 1.0f, / 1.0f).
- C3a (b15794d4): **CORRECTED** — the source body (and the code
  comment, matrix_gemm.hpp:22) reads "each pair 16 bytes **on in** an
  8-row group" (source typo, preserved in-rule); the staged ellipsis
  hid the cost-placement clause "The registry takes it on gfx1151
  (cost 9.5, between item64 and matrix)" — a DECLARED registry cost,
  not a measurement. Footprint arithmetic verified: padded
  2×2×16×(8×20)×4+4096 = 45,056 B → 2 blocks/WGP; skewed
  2×2×16×(8×16+12)×4+4096 = 39,936 B → 3 blocks/WGP; the LDS bank
  period is 32 words (8 groups of 4), and the per-PAIR +4-word skew
  lands 8 consecutive rows on all 8 groups [0,4,1,5,2,6,3,7].
- C4a (7b9bd02e): **EXACT** — the 10% is closed-form per-group
  arithmetic (16 codes + 2 scale + 2 bias = 20 → 16 + 2 index = 18);
  the arming gate is structural (TF_FLASHNEXT_SCALE_INDEX default 0
  AND no fsr pool AND no tp lane AND !device.tensorUnits()); >65,536
  distinct pairs disables the whole lane with a warning;
  post-patch-scan refusal (error.KernelPatch) guards the
  recorded-source transform; the planted control swaps table entries
  and MUST change outputs.

## T1 dedup (zero-owner ×4 at landing HEAD)

3+ vocabularies per law over the kernel_opt corpus:
- R1: router-tile/tiles_from/fma-chain — gpu_17's swept-TABLE law is
  the compose kin (single-axis crossover + admission predicate vs
  multi-axis table + ladder); gpu_117 Apple tile lane adjacent;
  fewrow-mma family owns the SMALL side (the pair composes into a
  three-lane dispatch ladder).
- R2: launch-chain/prompt_prep/fuse — gpu_20's MoE prologue collapse
  nearest kin (cite, never merge); gpu_148/149/72 own
  ACTIVATION-INTO-GEMV fusion (different seam; gpu_72's SwiGLU fold
  measured NEGATIVE — the admission lesson carried); the HOME
  corroboration: riir-infer `deltanet_prework_fused` DEFAULT-ON (Bench
  937 −11.4% e2e) + vllm a9961c2c — the multi-source pair the corpus
  prices.
- R3: skew-tile/bank-group/unpadded — entries_gpu_15's "skew" is
  WORK-IMBALANCE skew (vocabulary collision named in-rule); gpu_94/146
  own the REGISTER axis (this trades the SHARED-MEMORY axis);
  llamacpp 5d7d4ae (lightning indexer bank conflicts) the same-window
  face, landed on R3.
- R4: pair-table/u16-index/first-seen — gpu_89 broadcast-scale is the
  SCALE-BROADCAST axis (compose-not-merge both directions named);
  staged uzu 2-bit row-scale adjacent; the transform-refusal guard
  class cites sec B439 wire-decode-bounded-fieldwise (never merged).

## T3 bench adjudication (honest None ×4)

Nothing in any of the four commits was timed. The perf facts are body
prose / declared registry costs / external-bench-set thresholds; the
portable halves are the EXACTNESS MACHINERY each commit ships
(byte-equality contracts incl. non-finite/−0, planted controls that
must red, refusal-arm predicate batteries, resource-fingerprint
records). Decision-content grade; no GOAT cells owed (asserted, the
B471/444 validator-axis disclosure pattern).

## Faces

- vllm `a9961c2c` (GDN prefill state gather/scatter fusion) → face on
  R2 (the same-window third instance beside the home prework_fused
  lane).
- llamacpp `5d7d4ae` (lightning-indexer bank conflicts) → face on R3.
Both subject/body-grade from the sweep staging; quoted as staged with
the sweep's own verification note (the coordinator spot-verify read
the uzu+vllm bodies at the sweep; these two carry subject-grade
provenance, disclosed on the rules).

## Gates (T5)

- fixtures b485 **17/17** standalone `rustc --edition 2021 --test`
  debug AND -O, zero warnings — the gate caught **five** authoring
  defects en route (the Result-return mismatch, the missing Pair
  Debug derive, the padded-footprint 8-rows-per-group factor, the LDS
  bank period 32-words-not-16, the NaN-vector assert_eq → bit
  comparison).
- `cargo test --lib` (default): **4127/0** (+3 repaired pins: corpus
  count chain, router expert total, health_views line/tree).
- clippy −D: default ✓ no-default ✓; all-features 3 pre-existing
  errors in rust_perf entries_140/144 (bench_spec fns — files this
  batch never touched, disclosed per the B481 class).
- pins_manifest --write: kernel_opt 1187 → **1191** (rust_perf 596 /
  sec 128 unchanged).
- Category table + count pins: A 221→223, C 69→70, D 303→304;
  router 1187→1191; health_views line + tree 2118→2122.

## Numbering note

The research number was staged as 497 in the claim, but origin's
Pixel dual-source verdict lane (8f431335, landed while this batch was
in flight) allocated **497** first — first-allocation wins; THIS note
renumbered to **498** at landing, zero external citations moved.
Local develop ff'd onto origin tip before the landing (the dirty-tree
ff — disjoint file sets, verified).

Session: zed-15ebe980@amo, epoch 1796917682 (claim) → landing epoch
1796921xxx. NOTHING INVENTED — every quote verified at the clone.
