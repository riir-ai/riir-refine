# Plan 661 — Bench 094 wave 5: the default-fired histogram at the pinned 0.1.99 driver

**Status:** Open — capture in flight.
**Claimed:** glm-flash@m3, 1798573733, expires 2026-12-31T19:48Z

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

- [ ] Pre-flight: toolchain verify (clippy 0.1.99 `b940084d7e` byte-identical to the pin); the known-dirty control re-run (akin-0.4.0 → its recorded 3 warnings, deltas vs the 0.1.98 record disclosed — that delta IS the drift this wave measures); the wave-4 lesson applied (reconstruction diff BEFORE the merge).
- [ ] Sample wave 5: the rank-band ladder one page deeper (pages 15/35/55/80/100 — page 100 the API's last), same filters (`not yanked ∧ max_stable_version ∧ downloads ≥ 1000`), `--base-manifest 094_t04` (cross-wave dedup), resume-safe partial JSONL, bounded worker pool.
- [ ] Merge `094_t04` + wave-5 partial → `094_t05` (exact merge math: per-lint count/spread add over the disjoint crate sets; `dataset_blake3` over the canonical manifest minus the field), reconstruction diff BEFORE the merge, loader repointed (`heal.rs` REL → `094_t05`, doc block same commit).
- [ ] Coverage-report flip read at the new dataset (default-firing uncovered lints now carrying evidence) + the needless_borrow key-drift correction recorded in the bench doc.
- [ ] Bench doc §Extend wave-5 block (counts, head rows, fresh multi-crate entries, the 0.1.98→0.1.99 drift rows the control disclosed) + plan close + snapshot row.
