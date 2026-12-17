# 02 — Corpus (L0 rule distillation)

> **Purpose:** the BLAKE3-committed corpus of clippy lint fix examples.
> Each lint is distilled into a named rule with a bounded fix-space. The
> corpus is the foundation (L0) of the clippy-fix pipeline.

## Files

| File | Scope |
|---|---|
| [`clippy_corpus.md`](clippy_corpus.md) | `ClippyCorpus` + `ClippyFixEntry` + BLAKE3 commitment + freeze/thaw |
| [`seed_corpus.md`](seed_corpus.md) | `build_seed_corpus()` — the built-in lint examples, with their killed/refuted leads |
| [`authoring_discipline.md`](authoring_discipline.md) | the meta-rule — how rules get authored (Issue 102 T5; consulted at mining time) |

## Source

- [`src/corpus.rs`](../../src/corpus.rs) — `Corpus<D>` (generic, Plan 001),
  `ClippyFixEntry`, BLAKE3 commitment; `ClippyCorpus` is the back-compat alias
- [`src/domains/clippy_lints/corpus.rs`](../../src/domains/clippy_lints/corpus.rs)
  — `build_seed_corpus()` + the per-batch landing enumeration

## See also

- [`../03_drafter/`](../03_drafter/README.md) — L1 consumes corpus entries
- [`../09_lessons/freeze_thaw_pattern.md`](../09_lessons/freeze_thaw_pattern.md) — the freeze/thaw convention

### Late prefix discovery

[Plan 530](../../.plans/530_tensorfold_143_delta.md) records the serial admission control landed in `aa3eab6e`. It checks row counts, final states, failed reservations, cancellation and timeout. The CUDA and Metal candidates still require device controls. No corpus entry or performance claim follows from the trace.

The [M5 control](../../.plans/b534_metal.swift) in `8fb56e6aa` checks the guarded activation bank against dedicated storage. Its [runner](../../.plans/b534_metal.sh) consumes the pinned external Metal shader. The source-only mode checks barrier and lookahead refusals without issuing GPU work. Only a complete device run can establish the bit and static-memory gates.

## Candidate verification

[Plan 544 fixtures](../../.research/544_gradiated_grad_post_training_stack.md#original-decision-fixtures) cover redirect origin, keyed replay, prompt weighting and incremental framing. The standalone tests include optional event parity against the pinned source. Batch 549 includes three rust_perf suggestions and one optional security suggestion based on these cases.

Corpus commit `0d522211d` added the four rules. Amo job `dfc6d0f3` verified the compiled manifest, Clippy, library and retrieval checks for that revision.

[Plan 528](../../.plans/528_shader_skills_batch.md) tests pending motion updates in
[the standalone fixture](../../src/domains/rust_perf/fixtures/p528_motion.rs).
The last write determines whether motion retains the previous position or jumps
immediately. The opt-in `rust_perf_bench` test `p528_pending_motion_admission`
measures the scan and dense index. Batch 550 (`fb07cb24`) admitted
`per-instance-pending-index-replaces-reverse-scan` after the parity and
allocation checks. At 64 instances the index used one more allocation
but fewer bytes. The plan records both timing and allocation results.

Reduced feature coverage (`2f803c7f`) keeps Batch 481's Rust assertions active
without the kernel corpus. Batches 409 and 443 check their kernel rules even
when the ANE corpus is disabled. Each cross-domain assertion runs when its
owning domain is compiled.
