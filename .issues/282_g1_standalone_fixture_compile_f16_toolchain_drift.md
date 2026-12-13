# Issue 282: the G1 full-run standalone compile FAILs on 13 pre-existing fixtures — the f16 toolchain-drift class

**Status:** Open — FILED 2026-12-13 from the Batch 504 landing lane (verdict condition 1, session `8fe5c509` AGREE; the finding is PRE-EXISTING at HEAD, verified identical under `git stash` before the batch's corpus edits — zero of the 13 rules are B504's)
**Claimed:** zed-7810781d-successor@m3, 1797140842, expires 2026-12-15T04:40:00Z

## The finding

`cargo run --release -p riir-refine --example kernel_goat_g1 -- --full` on m3 (rustc 1.99.0) FAILs 13 fixture-bearing rules in the standalone/per-arm compile cascade, ALL from the B479–B496-era entries files (184/186/188/189 + the merlin/quartet files):

fp32-log-gauge-fp16-recurrent-state · constant-fill-defeats-dram-bandwidth-microbench · zero-spill-accumulator-alloca-audit · cauchy-schwarz-greedy-lm-head-bound-prune · zero-kv-cross-attention-drafter-shares-target-cache · epilogue-transform-block-aligned-tile-geometry · moe-router-row-threshold-bit-identical-tile-routing · segment-stage-chain-one-launch-bit-equal-fusion · scale-bias-pair-dedupe-u16-index-table · frozen-reference-routing-for-training-side-probes · gather-operand-vectorized-along-contraction-refused-by-name · plane-launch-capped-grid-stride-walk-amortizes-launch-startup · group-limited-selection-typed-route-refusals-sass-identity

The error shape (fp32-log-gauge, the first): the fixture's own `f16` shim collides with the std `f16` primitive class — `error[E0599]: no associated function or constant named 'to_f32' found for type 'f16'` + the "#116909" std-feature note; the opt arm adds E0308 array-size drift (expected 4, found 1). The same 13 FAIL at HEAD under `git stash` (verified 2026-12-13, /tmp/b504-target) — the whole-population `--emit-status` is structurally filter-refused, so the m3 box cannot re-emit the verdict store until this class is resolved or re-homed.

## The class

A corpus fixture defining a LOCAL `type f16` shim compiles standalone under the toolchain the fixture landed with; a later std stabilization of the same NAME changes resolution in the bare `rustc --test` posture (the harness compiles each arm outside the crate, no crate-level renames/aliases to steer it). The per-landing standalone verifications at the original landings predate the toolchain move — the drift is invisible to the lib tests (the corpus strings are data, never compiled in-crate) and ONLY the G1 full run executes them.

## Routes

- **R-route (verify elsewhere):** run the G1 full+emit on amo/bmo whose rustc matches the landing-era toolchain; if the 13 pass there, the m3 verdict is a box-local toolchain drift — the store refresh lane rides the remote box (the B504 follow-up, verdict condition 2) and this issue records the box split.
- **F-route (fix the fixtures):** rename the 13 fixtures' local `f16` shims (e.g. `f16shim`/`half_t`) — a corpus-content change riding its own batch lane with the store re-emit in the same landing.
- The deciding read is whichever box the store refresh runs on: if amo/bmo ALSO fail the 13, the F-route is the fix path and the store refresh waits for it.

## Tasks

- [ ] T1 run the G1 full on amo/bmo at the landing sha; record which side of the R/F route the 13 land on — QUEUED 2026-12-13: rig job `01a26e01-1c0d-72e1-8886-5d52b9409edb` on amo (Shared, est 40m, the compound cmd books checkout `f64fcad28` + the full run + the conditional store commit+push with the loud I282-STORE-PUSHED / I282-G1-RED-ON-AMO markers, the i281 booking law); the verdict wake re-armed on this inbox at 2026-12-13T06:30Z
- [ ] T2 execute the route (the store refresh rides T1's box; the F-route lands as its own corpus batch)
- [-] the names.len() assert-comment compaction (the verdict's nit) — folds into the next riir-refine housekeeping pass
