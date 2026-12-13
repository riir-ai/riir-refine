# Bench 186 — plan 453 G4 re-open scored run: the prereg's falsifier FIRES again (32/40, FAIL — the prediction legs demote PERMANENTLY)

**Date:** 2026-12-13 · **Box:** amo (M5 Ultra, AC) · **Posture:** worktree at refine `ed35b484` (origin/develop), debug host build, `--features compose_screen,span_shape_dispatch` (+ defaults incl. rust_perf/kernel_opt), driver = the `t453_reopen_scored_run` `#[ignore]`d gates test (the same `run_compose_evidence_to` walk the verb runs)
**Lease:** `zed-9d55b42f@amo`, epoch 1797164548, expires 2026-12-15T12:16:36Z (the prereg's own lease, refined `ed35b484`)
**The prereg of record:** [`.plans/453_compose_screen_assembled_evidence.md`](../.plans/453_compose_screen_assembled_evidence.md) §"G4 re-open prereg — compile-eligible material selection" (landed `ed35b484`)

## The run

Census + scoring in ONE process (the prereg's execution law), over the full 44-pair fixture space; 40 assembly-covered pairs; the scratch-cargo posture armed and RESOLVED (the instrument is valid):

| leg | measured |
|---|---|
| scratch deps (pin → resolved) | `rayon =1.12.0 → 1.12.0` · `rustc-hash =2.1.4 → 2.1.4` · `memchr =2.8.4 → 2.8.4` |
| population | 40 covered / 44; **eligible 40** (floor 30 — MET) |
| eligibility census | **0 INELIGIBLE-DEP · 0 INELIGIBLE-SCAFFOLD · 0 INELIGIBLE-NOT-RUST** — every covered pair's material names only {std, rayon, rustc_hash, memchr} roots and carries no file-scope-`let` class |
| deadline arms | **0** (cap 2) — instrument valid, no re-run owed |
| spawn refusals | 0 |
| bar (zero prediction-vs-oracle disagreements among eligible) | **32/40 — 8 disagreements — `FAIL`** |
| arm wall | median 70.3 ms · p95 70.3 ms (tail support 3) · total 2.8 s; from-scratch reference 0.1 s — delta **1.95x** |

Record: `.refine/compose_evidence.json` (schema `compose_evidence_v1`, additive fields `scratch_deps` + `g4_reopen` + per-pair `ineligible`), generated epoch 1797167040.

## The verdict: the falsifier FIRED — the prediction legs re-demote to observational PERMANENTLY

The prereg pinned it: any eligible Pass/Fail disagreement = the prediction legs re-demote to observational PERMANENTLY for this mechanism; a third prereg requires a MECHANISM change, never a re-pin. This run is that disagreement, on a floor-met, instrument-valid population — the honest measured answer is **no material selection under the E1–E3 census rescues the parse-gate proxy on raw snippet material**.

### The 8 eligible disagreements (the finding)

| pair (owner × batch) | first scratch-posture error |
|---|---|
| speculation-scheduler-break-even-flip (kernel_opt × 398) | E0425 `Sched` not found |
| dynamic-work-parallelism-ladder (rust_perf × 470) | E0433 unresolved `rayon` path surface |
| reactive-memory-gate-needs-hard-backstop (rust_perf × 441) | E0425 `service_unavailable_with_retry_after` not found |
| body-limit-before-decompression-bounds-the-wrong-size (rust_perf × 478) | E0433 undeclared type `InnerDefaultBodyLimit` |
| merge-returning-batch-sorted-into-aged-queue (rust_perf × 471) | E0401 missing type parameter context |
| caller-fair-round-robin-dispatch (rust_perf × 439) | E0401 missing type parameter context |
| byteset-cardinality-dispatch (rust_perf × 416) | E0106 missing lifetime on `split_on` |
| driver-pipeline-cache-sealed-adapter-keyed (rust_perf × 415) | E0433 `Path` not imported |

One nuance of record: `dynamic-work-parallelism-ladder` still errors on an unresolved `rayon` ref — the fixed material references a `rayon` path surface the scratch posture's import does not reach (the crate resolves; the failing name is a deeper path). It stays a name-resolution-class failure like the other seven.

### What the instrument DID buy (the honest credit line)

Bench 180 had 10 disagreements; this run has 8. The scratch posture + E1 flipped the two pure dep-class pairs (`fxhashmap`, `match-branch-cold-confirm` — the unresolved-crate `rustc_hash`/`memchr` class) to agreement, exactly the class the prereg's instrument targeted. The residual 8 are the fragment-class mechanism itself: the corpus's fixed snippets are pattern MODELS whose referenced symbols live in the harness scaffolding the batch fixtures author around them (bench 180's own finding, now measured under a fairer instrument). The E1–E3 census cannot see name-resolution-class material by its spelled scope (deps/grammar legs), and the measured population confirms nothing else was hiding: every covered pair passed all three legs.

### What each verdict restores (the prereg's own table, executed)

- **PASS would have re-claimed** the prediction claim scoped to the eligible population. **Did not happen.**
- **FAIL demotes the prediction legs to observational PERMANENTLY** — they report, never predict; the arm verdicts stay the record's measured truth; the evidence remains an adjudication AID; the compile-gate (`fix_verify`) lane stays ground truth at apply time. This CONFIRMS the standing posture (the legs have been observational since bench 180), now with the permanent demote clause attached: **no further prereg over this mechanism without a mechanism change** — bench 180's named alternative (arms over the authored batch fixtures) is the only re-open shape left on the table.

## Instrument notes (for the next lane that touches this surface)

- The dep pin key must be the PACKAGE name (`rustc-hash`, hyphen) — the first prebuild attempt keyed `rustc_hash` and refused at the index (`no matching package named rustc_hash`); the lib name the snippets import stays `rustc_hash` (cargo's normalization). Recorded here because it is exactly the trap the next scratch-posture author re-steps on.
- The census's E1 walks INTO the assembly's modules (the materials live inside `mod` wrappers — a top-level `file.items` walk finds nothing).
- Scratch pre-build compiles the three deps ONCE so per-arm walls measure arm compiles (median 70 ms includes cargo's per-invocation overhead — the bare-rustc instrument's ~0.5 ms arms are not comparable, and need not be: the instrument changed).
- The 4 uncovered pairs are bench 180's own (1 parse-gate let + 3 inner-attribute heads) — unchanged, named, never folded.

## Standing gates

- `compose_screen::evidence` lib tests: 23 green (new: census E1/E2/E3 fixtures, the fold's PASS/BELOW-FLOOR/deadline-cap/instrument verdicts, `locked_version`, plus the recursive-mod walk fix the E1 fixture caught).
- `compose_screen_gates`: 18 green at `--features compose_screen,span_shape_dispatch`.
- The scored run is the `#[ignore]`d `t453_reopen_scored_run` driver — one execution per landing, never a standing gate cost.

## Landing

refine commit = this bench doc + the census/posture/fold code + the plan's prereg outcome row (the lease closes in the same commit); the katgpt-rs `.research/705` grade line cites the refine hash (the Issue-798 sibling-commit law; the grade of record is katgpt-rs 705).
