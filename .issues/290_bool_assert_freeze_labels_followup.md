# Issue 290 — bool_assert_comparison freeze-table labels (the all-features lib red)

**Status:** OPEN — filed 2026-12-17T17:3xZ by zed-54282406@amo (the Batch 552 metal-virtio authoring lane) during T4 gate verification. PRE-EXISTING at origin/develop `f3a41a8a` (the red's birth is fa4954da, the solo entry's landing — this lane's claim postdates it; verified not-mine by source reasoning: `score_bench::generations::atoms()` iterates ONLY `clippy_lints::build_seed_corpus()` filtered by `FIXABLE_LINTS`, and this lane's batch adds zero clippy corpus entries).
**Claimed:** zed-d8935968@amo, 1797530415, expires 2026-12-19T18:00:15+00:00

**The red:** `cargo test --lib --all-features` fails exactly 3 tests — `score_bench::generations::tests::{freeze_status_holes_are_loud, freeze_status_holes_are_loud_v3, v4_freeze_status_holes_are_loud}` — all with the same shape: `spec gen{2,3,4}-k1-bool_assert_comparison is neither labeled nor excluded`. The coverage gate (labels ∪ excluded must cover every spec) refuses the new atom fa4954da's corpus entry created: the entry joined `FIXABLE_LINTS` (the vocabulary), so `atoms()` → `specs()` now produces the three `gen*k1-bool_assert_comparison` specs, and the freeze tables (`FROZEN_LABELS`, `FROZEN_LABELS_V3`, and the v4 equivalents in `src/score_bench/generations.rs`) carry no label for them.

**The fix path (the scoring lane's, per the freeze record's own law):** run the freeze e2e to label the new atom — `cargo test --features score_bench --test generation_v2_freeze -- --ignored --test-threads=1` (and the v3/v4 siblings) — real clippy over the fixture, land the oracle labels into `FROZEN_LABELS*`. An EXCLUDED_IDS row is the WRONG shape: the exclusion list's orphan check accepts produced ids, but its semantic is "atoms that FAIL freeze verification" (interference), not "not yet labeled" — a clean atom takes a label, not an exclusion.

**Impact while open:** the all-features lib posture (the T5-class wide lane) reports 3 reds; default-posture lib is green (the corpus gate's 4216 passed — score_bench is not a default feature). Every wide-verification lane that runs `--all-features --lib` will see the red until the labels land.

- [ ] Run the gen2 freeze e2e at the score_bench posture; land the `gen2-k1-bool_assert_comparison` label.
- [ ] Same for gen3 (`gen3-k1-bool_assert_comparison`) and gen4 (`gen4-k1-bool_assert_comparison`).
- [ ] Confirm `cargo test --lib --all-features` returns 0 failed; close this issue with the landing hashes.

Session: zed-54282406@amo, 1797524783.
