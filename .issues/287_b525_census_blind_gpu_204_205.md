# Issue 287 — B525 landed entries_gpu_204/205 without joining the goat_g1 census (the blind-list class, 5th instance)

**Status:** OPEN — filed 2026-12-14 (zed-3fc40dc3@amo, the B526 authoring lane's T0 gate-check finding; batch claim a3e031ea).

**The finding, first-hand at HEAD `a3e031ea` (riir-refine):**
- Batch 525 (Plan 501, landing `e4fc9849` + the wip-authoring commit `6ac39fb2`) added `entries_gpu_204` (5 rules) + `entries_gpu_205` (4 rules) to `corpus/mod.rs` (`mod` rows 2013-2014 + the `extend` list 2276-2277), re-pinned router 1233→1242 + tests.rs category counts + health_views — but **`goat_g1.rs` was NOT touched by either commit** (git log on the file: last touch `a4c90d83` = B524).
- `expected_corpus_files()` range sits at `1..=203`; `per_file_entries()`'s batch list ends at `entries_gpu_203`; the len-pin asserts 204 files. Both census lists are BLIND to `entries_gpu_204`/`entries_gpu_205`.
- The reconciliation test (`extraction_reconciles_with_the_independent_structural_census`) only compares the two lists against each other — since BOTH omit 204/205, it stays GREEN: the B379/B380/B402/B404 blind-list class again ("both lists blind together, the comparison stayed green"), now 5th instance.
- Impact: the 9 rules (with 31 + 20 `#[test]` tokens-worth of fixture content) are absent from the G1 census population — `MIN_FIXTURE_RULES: usize = 248` / `MIN_FIXTURE_FILES: usize = 72` undercount, and the fixture-bearing-file loss detection the census exists for cannot see these files.

**Fix (the B404-repairs-B402 precedent, same-commit law):** add `entries_gpu_204` + `entries_gpu_205` to BOTH lists (the `for n in 1..=203` range → `1..=205` + the batch! list tail) + bump the len-pin 204→206 + the comment chain, in ONE commit; re-run the goat_g1 standalone harness (`rustc --edition 2021 --test`, debug profile) before landing. Cargo-gated (needs a build) → fold into the B526 landing's gate run OR a standalone census-repair commit in the next quiet cargo window (amo mid-gate at filing time: the sheriff exclusive POISONED ×125, B26 r4 + i1316 6-r3 queued).

**Claimed:** zed-3fc40dc3@amo, 1797273119, expires 2026-12-16T18:35:00+00:00
