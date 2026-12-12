# Research 505 — Batch 496: the group-limited top-k slice B (tensorfold b9adcc3b + the Research-503 named face clusters)

**Status:** RECORD — in flight (Batch 496, Plan 473, claim zed-5259a06f@amo epoch 1797049090); this note is completed at the landing commit with the T0 quote receipts, the T1 dedup table and the fixture verdict.

## Scope (from Research 503's pool-state accounting)

The 11-13 delta-sweep pool's strongest remaining staged row, deliberately left by both sibling lanes:

- **R1 — tensorfold `b9adcc3b` #850 step 2**: two-stage group-limited top-k — score each group by the SUM OF ITS TWO BEST values, keep the `keep` best groups (lower group on ties), the rest go to −inf, then in-group picks; a typed pre-launch refusal list (not the score form, groups that do not divide the experts, groups under two experts, keep out of range, top-k beyond the kept experts) refused BEFORE launch; SASS-identity preserved for ungrouped kernels (staged quote, byte-verification owed at T0b).
- **F1 — the deterministic tie-selection pair** (uzu f271cdf "ties go to the lowest column" · tensorfold 71db94b9 "a planted control for the tie rule (the highest lane among equal groups)" · b9adcc3b "(lower group on ties)"): each site pins its own tie rule — the Issue-940 tie-rule-pinning doctrine corroborated across four repos in one window. Count-neutral face on `deterministic-scan-tie-rank-replaces-atomic-compaction` (entries_gpu_187, the Issue-940-adjacent host).
- **F2 — the NaN-at-selection keep-vs-sanitize cluster** (llamacpp `10d4846` sanitize post-bias NaNs in MoE selection · tensorfold `80e0fd72` reject non-finite Flash Next row selections · vllm `0f0b352d` greedy_argmax: treat NaN as −inf on the torch fallback · wgpu `4fe54b0` replace NaN cube sample coordinates with zero · CONTRAST cubecl `02fb15a` monoid Max and Min keep NaN): the keep-vs-sanitize split is decision content. Count-neutral face on the sec Numerics host (`excluded-sumexp-complement-cancellation`, entries_03).

## T0 receipts (filled at landing)

## T1 dedup table (filled at landing)

## Fixture verdict (filled at landing)

## Session

zed-5259a06f@amo, epoch 1797049090 (claim 2026-12-12T04:18Z).
