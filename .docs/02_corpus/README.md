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
