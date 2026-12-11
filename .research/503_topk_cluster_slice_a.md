# Research 503 — the top-k cluster slice A: the 11-13 delta-sweep pool's lead rows

**Status:** RECORD — Batch 493 landed (`137db93d`); the pool's remaining rows are staging-grade for the follow-up slices (B492 took rust_perf, B487 took sec, B485 took the tensorfold quartet, B493 (this) took the top-k cluster; the sibling lane's Batch 494 = the kernel remainder per its plan 472 claim).

## Sources (T0 at the pins)

| source | pin | license | read |
|---|---|---|---|
| ggml-org/llama.cpp #31084 | `57d04820dfef7a3519aac276d018a6fd71251895` (2026-11-08) | MIT (in-tree) | FULL diff read: top-k.cu (109±), argsort.metal (136±), test-backend-ops.cpp (60±); the commit body's tail carries the staged quote VERBATIM (past the PR bullet history — the head-only read would have missed it) |
| ashhart/TensorFold | `6a62797e79a9057f9402e40ac56b500db00b50a0` (2026-11-10) | Apache-2.0 (in-tree) | FULL diff read: draw_topk.zig (110±) + the host 2-liner; the body quote byte-matches staging |
| trymirai/uzu #1102 | `f271cdfc3e0fd63edef0842779029550191763ad` (2026-11-11) | MIT (in-tree) | re-verification of the T0 receipt's deep read (zed-t0-prep@amo): RADIX_BITS/BUCKETS (:14-15), two-pass shift (:99), threshold-class gate (:106), the prefix-sum k-th refine (:118-128), winner_orders pack (:162), winners_ahead (:184), the CPU oracle (test :62) — ALL byte-match at the fresh clone |

Clones `.raw/b484/{llamacpp,tensorfold,uzu}` blobless, removed at the landing commit. Clone notes: tensorfold needed `--unshallow` (depth-2400 did not reach the pin); llamacpp `--deepen=1500` on master (the `main` spelling 404s — the standing branch-name trap).

## T1 adjudications (the batch's decisive reads)

1. **uzu `f271cdf` → FACE, not a rule (the T1 kill).** The staged row's "distinct claim" (two-pass 8-bit byte-histogram + single-dispatch k≤512 + ties-to-lowest-column) is OWNED by entries_gpu_20's `radix-select-ordered-key-topk`: the B115 rider already carries "SINGLE-THREADGROUP scope: the two 8-bit histogram passes (high byte, then low byte among the threshold class)" (sourced qwen-3.8-mtp-challenge @ 0863b06 — possibly the same upstream lineage), and B427's rider carries the counting form with the ordered-pass tie rule. The staged row's dedup note anticipated exactly this ("the batch lane's T1 re-adjudicates ... never re-owned"). Landed: a count-neutral rider on the owning rule carrying uzu's three instance deltas — the threadgroup-prefix-sum k-th refinement band (:120-128), the packed `winner_orders` tie order (:162, the THIRD mechanism for the owned contract after packed-key radix and B115's bitmap suffix), and the CPU oracle contract (desc score then asc index, test :62). The body's bench numbers (1.20×/1.55×/4.7×) are upstream provenance, never a bar.
2. **llamacpp `57d04820` → RULE** (`deterministic-scan-tie-rank-replaces-atomic-compaction`, entries_gpu_187 R2). Zero-owner re-verified at 3+ vocabularies (tie-rank / atomic-compaction / deterministic-compaction — the corpus hits were other laws: ballot-matrix-tie-rank owns a REDUCTION tie rank, not selection-emit compaction). The law: an atomic-counter emit makes the tied order AND the tie subset scheduling-dependent; the deterministic form counts ties in the selection pass (the last histogram REUSED — the CUDA form reads per-block tie counts from `block_histograms`, the Metal form parks per-warp counts in the now-unused histogram bins), ranks through exclusive scans, writes each kept element exactly once in column order. Both backends converge on the same discipline; the harness's `deterministic(backend)` + second-graph byte-compare rides the commit. The 20-45% perf claim is upstream provenance (the determinism is not paid for — the atomics + the reset launch were the cost).
3. **tensorfold `6a62797e` → RULE** (`block-bounded-topk-prune-max-vs-kth-vector-compare`, entries_gpu_187 R3). Zero-owner re-verified (block-skip owners are other domains/mechanisms: B243 ascii-run-swar = text runs; B374 exact-lower-bound-prune = shader raymarch blend radius; gpu_133 swa-evicted-prefix = eviction geometry; gpu_127 sentinel-id-skip = zero-row shrink). The law: block the row at the SIMD width, one vector max of the block's ORDERED keys vs the k-th selected key skips the whole block's insertion walk; the whole-row non-finite validation runs BEFORE the skip (the planted test pins a −Inf inside a skipped block still refusing); gated on `filled == k`; the tail block walks scalar; a 400-row differential vs the scalar walk + the two planted controls.

## Categories and grades

Both rules Dispatch (D) — placed in the KERNEL_CATEGORIES D row beside the top-k family. Both NotBenchable-by-platform (the honest T3): the wins need the GPU emit/insertion pass; the fixtures pin the portable halves (differential determinism, tie-subset, write-once, equivalence, skipped-block refusal, planted controls). No GOAT cells owed (asserted — the Batch-485/471 validator-axis disclosure).

The R2 grade's argsort.metal basis (the validator axis named): R2's source diff spans BOTH backends — the CUDA half (top-k.cu: warp-contiguous reads, `warp_reduce_sum`/`__ballot_sync`/`__popc`, the shared `warp_ties[]` array) and the Metal half (argsort.metal: `simd_prefix_exclusive_sum`, `simd_ballot`, threadgroup atomics, the shared-memory histogram reuse). The corpus validator's bench axis is CPU ns/iter + alloc counts (`rust_perf_bench`'s harness); the WIN here lives in warp-synchronous scan/ballot primitives that have no honest CPU-priced counterpart — a CPU twin models the CONTRACT (determinism, tie-subset, column order) but cannot price the emit pass's latency, so a cell would rig either the arm (absent GPU work) or the baseline (a straw atomic twin). NotBenchable-by-platform is the grade the sibling B485 quartet carried for the same Metal/CUDA-staging class; the determinism contract itself IS CPU-testable and IS the fixture.

## Fixtures

`corpus/fixtures/b493_fixtures.rs` — 9 tests, standalone `rustc --edition 2021 --test` debug AND −O green, zero warnings. The gate caught TWO authoring defects in the fixture's own arithmetic (both instructive, recorded):
1. **The rank arithmetic must derive from the selection contract** — the fixture hand-picked `rank = 2` where the contract (above < k by construction; the threshold IS the k-th key) gave 0. A rank the selection cannot produce made the scheduling-proof vacuous (every permutation kept the same ties — because NO ties were kept).
2. **The threshold-as-min-key overflow class** — picking the threshold as the row's MINIMUM lets `above_total > k`, and the emit indexing overflows. Real selections derive the threshold from the k-th bucket; the fixture now sorts-desc and takes `keys[k-1]`, mirroring the contract.

## Pool state after this batch

The 11-13 delta-sweep pool (kernel_opt 21 + rust_perf 4 + sec 3):
- kernel_opt: B485 took the tensorfold quartet (4), B493 (this) took the top-k cluster (2 rules + 1 face-row; the uzu lead row adjudicated face). Remaining staged RULE rows: cubecl 17c2974/440f393 + the lower tier (2968bb8, 572df66), vllm c2a60420/8bb11478/b8a3e82d, tensorfold b7183378/19106138/3184d127, llamacpp 0fb8f15 — the sibling lane's plan 472 (Batch 494 at its landing; claimed as "Batch 493" pre-renumber) covers exactly these. Face clusters unowned: the tie pair (71db94b9/b9adcc3b → Issue-940 hosts; b9adcc3b's group-limited top-k MECHANISM itself stays an unclaimed staged row), the NaN-at-selection cluster (10d4846/80e0fd72/0f0b352d/4fe54b0/02fb15a), workspace pinning, act-quant fusion, in-flight caps, capability-gated alloc, prefetch-scoping, incremental scan, compute-once, cache policy — the follow-up slices' material.
- rust_perf 4: consumed by B492 (2 rules + 2 faces).
- sec 3: consumed by B487 (3 rules).
- b9adcc3b (group-limited top-k, two-stage best-2-sum + typed pre-launch refusals): deliberately NOT taken by either lane's scope — the strongest remaining staged row, left for the next slice lane with the T1d zero-owner grep standing.

## En-route repair

B486's tests_06 needles (`AMX-GENERATION PENDING` / `ISOLATED EVIDENCE SME-ONLY` / `NOT-MET-PENDING`) sat red at origin — the Issue-275 discharge landing (3b742303) rewrote entries_148's note to the BOTH-GENERATIONS/DISCHARGED state without updating its own needle pin (the B486/i275 residue). Re-pinned in this batch's landing (disclosed, not silently folded).

## The 547/548 test-count note

The kernel corpus suite total was 548 throughout this batch; the landing commit's "lib 4170/0 (547 kernel corpus tests green)" quoted an intermediate run's PASSED count — at that moment one test (the Dispatch category-table pin) was still red mid-fix, fixed in the same landing. Final state: 548 passed / 0 failed. No test was added by the rebase (a2d04031 is docs-only).

## Session

katgpt-rs-d5@amo, claim epoch 1796959200 (plan 463 + snapshot claim row pushed pre-T0, e950ab95), T0–T2 authoring + landing same lane; landing `137db93d` (verdict r1 REVISE conditions discharged: rebase a2d04031, narrow re-runs green, the entries_140/144 all-features clippy reds healed in-landing — a SUPPRESSION heal, not a logic fix: `#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)` on both bench_spec fns (the attribute appears 431x across the domains) + one `RefCell` doc backtick, the B489 en-route precedent; the argsort.metal NotBenchable basis named above); the nominal "Batch 484" number in the claim row was superseded by landing-order allocation (B485–B492 landed from other lanes in the interim; this landing is Batch 493 — the sibling's plan-472 claim renumbers to 494 per its own mail).
