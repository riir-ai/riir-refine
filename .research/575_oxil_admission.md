# Oxil admission review for Plan 542
**Status:** Review complete. Six advisory patterns and four exclusions. No automatic edits.

[Plan 542](../.plans/542_oxil_t2_residue_staging.md) claim `939a5c7b`.
[Oxil source](https://github.com/zach0028/oxil/tree/6d55885b5cc81beb4a5ec89e7634f7aef266ea13/crates)
at the pinned revision. Paths below are relative to oxil-engine/src and
oxil-backend/cpp. The serving files last changed at 7178380 and the kernel
examples date to 4ae4c1f. History alone gives no controlled speed comparison.

Claude CLI reviewed the pattern descriptions on 18 December 2026. I checked
the source separately. The rust_perf and kernel_opt corpus searches covered
prefill restore, fork and rewind, pressure and eviction, actor staging, hit
gathering, radius bounds, identity selection and histogram sharding. The
neighboring entries in the plan supply context. No new rule IDs were allocated.

## #OwnerGate T7
Advisory. worker.rs 466–477 passes cancellation to save_hot_session.
hot_prefill.rs 244–284 preserves an existing session or restores the cache,
MTP state, DFlash ring and token prefix together. Changing only token length
leaves the next decode using state from the discarded suffix.

## #OwnerGate T8
Claude revised automatic to advisory after cancellation review.
media_predecode.rs 58–85 holds the permit in the awaiting future. If that
future is dropped, already running blocking work can outlive its permit.
Test aborts separately from cooperative cancellation and check FIFO semantics
before moving preprocessing ahead of submission.

## #OwnerGate T9
Advisory. reclaim.rs 97–122 measures projected headroom again after draining
writes and flushing the allocator. A fixed eviction sequence loses warm state
when these operations suffice. The drain and measurement contracts are local.

## #OwnerGate T10
Advisory. memory.rs 94–109 admits soft pressure to reach worker reclamation.
A queue with no guarantee that the worker runs can accumulate more work.
Preserve hard rejection. Admission policy needs a progress argument.

## #OwnerGate T11
Claude revised automatic to advisory after cache review. media_cache.rs
127–141 saves indexed hits before loading the tower can evict them. With
requests A, B, A and only B cached, two misses for A can replace one miss
followed by reuse. Check duplicate handling, freshness, LRU mutation and
the lifetime of retained GPU buffers before changing lookup order.

## #OwnerGate T12
Advisory. hot_pool.rs 305–320 allows a new slot when the rewind is large,
durable coverage is within 256 tokens and capacity or victim order permits.
The branch returns a miss. It does not guarantee both sessions survive.

## #OwnerGate T13
Skip. kernels_qsa_pool.cpp 59–97 records pair radii. The decode consumer in
kernels_qsa_quest.cpp 44–84 takes the smaller of the component box and
query norm times page radius for each rotated pair. The 1.004 multiplier
at 306–310 depends on storage precision. Neither this constant nor the
decode formula establishes a generic rounding guarantee for prefill.

## #OwnerGate T14
Skip. kernels_qsa_topk.cpp 170–179 relies on ascending block IDs and -1
padding. Score-ordered top-k still needs ranking even when all entries fit.
No second distinct use was established.

## #OwnerGate T15
Skip. kernels_qsa_attn.cpp 87–115 assigns the partial block to the final
split. This relies on complete blocks excluding the tail and exactly one
split owning it. No independent new rule survived review.

## #OwnerGate T16
Skip. kernels_qsa_topk.cpp 159–195 uses eight histogram banks. Bank count
alone gives no contention or occupancy result. There is no independent
workload comparison supporting a fixed bank count.

The six advisories are review notes only. Corpus admission would require
a specific matching site, executable positive and negative fixtures and
validation of its domain assumptions. No benchmark was triggered.
