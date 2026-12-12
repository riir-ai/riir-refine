# Plan 480 — foil bitmap-morphology mining batch (Research 508)

**Status:** verdict AGREED, batch unmined (verdict gate session `f3db16b2-1133-4d99-a0b1-946181c55540` r1 REVISE → r2 AGREE + final close; research note `.research/508_foil_uv_unwrap_distill.md`; source pinned `codepawl/foil @ 0ab1d816331d7870a829746404ef6e0852ccd86e` MIT)

**Claimed:** zed-364c6fb0@amo, 1797092690, expires 2026-12-14T16:30:00Z

- [ ] T0 re-clone `.raw/foil` at the pinned sha (`0ab1d816`) — the filing clone was removed; a stale `.raw/` entry on resume is UNTRUSTED
- [ ] T0b full-body reads owed from the verdict (Protocol A): parameterize.rs, segment.rs, mesh.rs, foil-cli/main.rs, wasm bindings, tests; **quote the R4 (scale-normalize) and R5 (weld) IN-SOURCE SITES — the verdict located their homes via decisions.tsv rows only; the quote is a hard precondition**
- [ ] T1 dedup re-verification at landing HEAD (3+ vocabularies per candidate; the raster/UI-render family entries_137/142/143/153 + mesh-preprocessing entries_126 re-grepped; `cargo refine` idle-loop commits may have landed corpus changes between verdict and batch)
- [ ] T2 authoring — entries_155 (or next free): R1 `bitwise-chebyshev-dilation-word-carry` (A−, the GOAT lead) · R2 `placement-scan-collision-jump` (B+) · R3 `solver-budget-cut-jitters-downstream-decisions` (B− suggestion-only NotBenchable, the measured-negative anchor) · R4 `scale-normalize-before-absolute-geometry-constants` (B− suggestion-only) · R5 `bit-equal-weld-before-topology` (B− suggestion-only, MAIN kin entries_126, genus cite entries_20 — **folds to a face if the mechanism read collapses**) · R6 `contiguous-leaf-precomputed-edge-bvh-record` (B−, kin `kernel_opt/corpus/entries_gpu_158.rs` GPU-traversal distinct) · F1 face on entries_101 hasher-choice · F2 face on entries_06 allocation family. ORIGINAL Rust fixtures only — never paste foil source; every rule carries the raster-family kinship line (entries_137/142/143/153) + the family-extends framing (occupancy-bitmap morphology + placement packing sub-axis)
- [ ] T3 pre-registered gates BEFORE any corpus edit:
  - R1: **exhaustive-equivalence gate per the Batch-59 numeric-port law** — bitwise dilation vs per-bit reference over boundary arms (word-edge carry/borrow chains, last-word mask, rem_bits ∈ {0, 1..63}, radius 1..8, adversarial sparse/dense masks); then the perf-bench Pareto validator + alloc axis with OUR bars (never the decisions.tsv numbers — source-reported)
  - R2: authored synthetic placement harness (board + masks), cells-tested axis + time axis, two-regime arms (dense vs sparse board); the falsifier = the naive slide-by-one control
  - R3/R4/R5: decision-content fixtures (typed arms), NotBenchable-by-domain honestly marked
  - R6: layout fixture with a mini-BVH; time axis only if the harness stays honest (else suggestion-only)
- [ ] T4 faces F1/F2 landed count-neutral on their owners
- [ ] T5 standing gates: fixtures standalone debug AND -O, lib, clippy -D ×3 postures, retrieval floors default posture, pins_manifest --write, count web one-landing
- [ ] T6 research-note addendum (batch outcome row on 508) + AGENTS/queue-snapshot updates
- [ ] T7 numbering gate + dual_allocation gate + teardown (`.raw/foil` + /tmp scratch) in the landing commit
- [ ] T8 commit+push on develop (conventional prefix; the batch number allocated from the live `.highwater` at authoring time — the sibling lane in flight holds 507/479, this batch files 480+)

Caveats carried from the verdict: young 7-commit repo (quotes re-verify at the pin); decisions.tsv numbers are source-reported (our cells never quote them as bars); the batch is 2 benchable + 3 suggestion-only + 1 layout + 2 faces — if R2's authored harness falsifies or R5 folds, yield lands 3–4, still YES-band.
