# Plan 661 — Bench 094 wave 5: the default-fired histogram at the pinned 0.1.99 driver

**Status:** CLOSED 2026-12-30 ICT — wave 5 LANDED `833576509`: t05 = waves 1+2+3+4+5 merged (2,492 candidates / 980 sampled / **837 compiled-clean** / 142 compile_error / 1 timeout / 3,799 warnings / **202 distinct lints**, `dataset_blake3 eb3595c3…`); wave-5 standalone 200 crates (174 ok / 26 compile_error), 1,397 warnings, 85 distinct lints, 7.4 min at 6 workers (m3, AC, night window); loader repointed (heal.rs REL → 094_t05 + the corpus_coverage doc block); coverage flip **92 → 104** evidence-carrying uncovered default-firing heads (+12; the comparable axis — the denominator moved with the driver: 442→395). **The 0.1.98→0.1.99 drift rows recorded**: `enum_variant_names` 196/4 + `question_mark` 202/9 the new top heads, `result_large_err` 75/2 + `empty_docs` 70/3 join, `needless_borrow` 201/46 vs `needless_borrows_for_generic_args` 183/9 — the pair's TWO DISTINCT keys both live at 0.1.99, **the re-rank's key-drift claim REFUTED by probe** (the 0.1.99 driver emits `clippy::needless_borrow` MA on the borrow-chain shape — the corpus rule keys the live emission); 16 lints fresh vs t04, ZERO dropped (monotone); `manual_slice_size_calculation` 18 now evidence-carrying (the plan-620-family corpus rule gains default-eco evidence). Control: akin-0.4.0 cold → 5 warnings at 0.1.99 vs 3 recorded at 0.1.98 (manual_inspect + some_filter NEW-FOR-THIS-CRATE — the drift disclosed, never patched). Reconstruction diff BEFORE the merge (498 fetched / 40 dedup-skipped / 200=200 unique / cross-wave overlap 0). ZERO dual-evidence rows still (the Bench-061 local half is a separate lane). Pack-19 standing verdicts survive the refresh unchanged in direction.
**Lease closed:** glm-flash@m3, 1798573733, was expires 2026-12-31T19:48Z — the wave LANDED same lease (claim `c88cc4779`, landing `833576509`).

The manual-family walk is COMPLETE (plans 642/646–660); the screening lane's
own instrument — the [RE-RANK row](../.distill/001_mining_queue_snapshot.md)
(2026-12-30) — names the next head: **both evidence histograms are
STALE-FLAGGED and the next evidence refresh is a Bench-094 re-capture at the
pinned 0.1.99 driver** ("counts RANK, they do not measure today" — Bench 061
captured at cargo 1.97 2026-08-30, Bench 094 at clippy 0.1.98 2026-09-17; the
pinned driver moved to 0.1.99 `b940084d7e`). The Extend protocol
([`.benchmarks/094_default_level_fired_histogram.md`](../.benchmarks/094_default_level_fired_histogram.md)
§Extend) is explicitly rerunnable and the driver
(`scripts/sample_default_fired_histogram.py`) is tracked + resume-safe. Zero
GPU; plain `cargo clippy` over a crates.io sample; m3 night window.

En-route premise correction riding this unit: the re-rank's "NEW minor
finding" — that the corpus keys `needless_borrow` (the "pre-rename spelling")
while the 0.1.99 driver emits `needless_borrows_for_generic_args`, making the
old-key entry "likely unreachable via oracle anchoring" — is **REFUTED by
probe**: the pinned 0.1.99 driver emits `clippy::needless_borrow` (1 MA
diagnostic, exact corpus-key match) on the borrow-chain shape — the two lints
are DISTINCT (`needless_borrows_for_generic_args` is the generic-args lint,
a separate key; the corpus's `needless_borrow` rule keys the live emission).
The corpus entry is reachable via oracle anchoring; the key-drift row
narrowed to "the pack-19 verdict adjudicated the OTHER lint" — the histogram
carries BOTH rows (150/39 + 20/6) and the coverage join keys each
independently.

- [x] Pre-flight: toolchain verify (clippy 0.1.99 `b940084d7e` — byte-identical to the pin, `cargo clippy --version` read); the known-dirty control re-run (akin-0.4.0 cold → **5 warnings at 0.1.99 vs 3 recorded at 0.1.98** — `empty_line_after_doc_comments`, `question_mark`, `let_and_return` carried + `manual_inspect` and `some_filter` NEW-FOR-THIS-CRATE; the delta disclosed as the drift this wave measures); the wave-4 lesson applied (reconstruction diff BEFORE the merge: 498 fetched / 40 dedup-skipped / 200 sampled = 200 file rows / 200 unique / cross-wave overlap 0).
- [x] Sample wave 5: pages 15/35/55/80/100 (page 100 the API's last), same filters, `--base-manifest 094_t04`, resume-safe partial JSONL, 6 workers — 200 crates, 174 ok / 26 compile_error / 0 timeout, 1,397 warnings / 85 distinct lints, 7.4 min (m3 AC night).
- [x] Merge `094_t04` + wave-5 partial → `094_t05` (exact merge math, `dataset_blake3 eb3595c3…`, wave-1 verdicts carried byte-identical), loader repointed (`heal.rs` REL → `094_t05`, the corpus_coverage doc block same commit), clippy-clean at the feature posture.
- [x] Coverage-report flip read at the new dataset (**92 → 104** evidence-carrying uncovered default-firing heads; the fresh 0.1.99 rows land in the join immediately — `manual_slice_size_calculation` 18, `map_flatten`, `ptr_eq`, `nonstandard_macro_braces`, `new_ret_no_self`, `redundant_slicing`, `indexing_slicing` now evidence-carrying) + the needless_borrow key-drift correction recorded in the bench doc (the probe receipt: the 0.1.99 driver emits the corpus key MA — the re-rank's claim refuted, the pair two distinct keys both live).
- [x] Bench doc §Extend wave-5 block (population, blake3, the drift rows, the flip, ZERO-dual-evidence still, pack-19 verdicts survive) + plan close + snapshot row.
