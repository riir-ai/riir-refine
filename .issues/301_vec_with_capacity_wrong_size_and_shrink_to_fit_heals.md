# Issue 301: fix-lane wrote ~50 wrong-sized `Vec::with_capacity` heals + 24 unrequested `shrink_to_fit` into katgpt-rs (2026-12-21 08:36 +07)
**Status:** OPEN — T2 LANDED `5694aa61` (class A fixed: pushes inside inner loops/closures decline). B/C reclassified BY-DESIGN, pinned by existing tests. D is a deliberate rewrite, now also covered by the class-A guard. Remaining: T1/T5 (writer + scope provenance) and T4 (the `shrink_to_fit` posture decision). Specimen at katgpt-rs `refs/backup/dirty-20261221` (amo-local; worktree healed to HEAD `52b91cfe2`). Sibling of Issue 299 (see §Relation).
**Claimed:** katgpt-rs-3c@amo, 1797829387, expires 2026-12-23T06:00:00+00:00

## Observation

- katgpt-rs (amo) carried 66 dirty tracked files, ALL mtime 2026-12-21 08:36 +07 (one bulk write), uncommitted ~3.5 h later, no live cargo/rustc in the repo. Writer UNKNOWN (no session row names it; shape = a `cargo refine fix` run).
- Two components: (1) a stale-docs overlay reverting HEAD (deleted `.research/721_*`, `.research/.highwater` 721→720, removed the Issue-1280 close record) — not a refine shape, recorded here for provenance only; (2) **59 `crates/**/*.rs` files, +120/−100**: ~50 `Vec::new()` → `Vec::with_capacity(N)` and 24 inserted `shrink_to_fit()` calls.
- Diff for reading: `git -C ../katgpt-rs diff HEAD refs/backup/dirty-20261221 -- crates`.

## Defects (rule soundness — the capacity is inferred wrong)

| class | specimen | why wrong |
|---|---|---|
| A. nested loop sized from the OUTER trip count | `katgpt-core/src/graft.rs` test `mined_table_finds_the_minimal_deciding_subset`: `for a in 0..2 { for b in 0..3 { for c in 0..2 { push } } }` → `with_capacity(2)` | 12 pushes; under-reserve reallocates anyway — a heal that claims a perf win it does not deliver |
| B. conditional push sized as unconditional | `katgpt-core/src/coverage_manifest.rs` tests: `b_covered` pushes only under `if i < 60` in `for i in 0..100` → `with_capacity(100)` | over-reserves 40 % on every arm (`c_covered`, `s_covered` same) |
| C. literal suffix carried into the capacity | `graft.rs` `scrambled_wiring_is_deterministic_and_differs`: `for k in 0..4usize` → `with_capacity(4usize)` | compiles, but the rendering copies the range bound token verbatim — a print-quality defect the corpus will learn from |
| D. array hoisted only to read `.len()` | `coverage_manifest.rs`: `for covered in [100usize, …]` → `let cap_iter = […]; with_capacity(cap_iter.len()); for covered in cap_iter` | restructures the loop (new binding, shadowed `cap_iter` twice in one fn) for a ≤6-element test vec — churn > gain |
| E. `shrink_to_fit()` inserted on return paths (24 sites) | e.g. `katgpt-pruners/src/ropd_rubric/types.rs:163` (also Issue 299 row 3) | not a clippy finding this repo reports; an unrequested realloc on the hot return path — the opposite of the house perf rule (reserve once, never shrink) |

None of A–E is a lint katgpt-rs's clippy config reports (no pedantic/nursery) — AGENTS.md: the fix lane "fixes only what THIS repo's clippy reports".

## Tasks

- [ ] T1 Identify the rule(s) that emitted A–E (grep the rule table for `with_capacity` / `shrink_to_fit` rewrites) and the run that wrote at 08:36 (fix-lane run record / trajectory `ev:` rows of that minute, if captured).
- [x] T2 Capacity inference — **LANDED `5694aa61`**: `PushScan` tracks repetition depth (for/while/loop/closure); a push at depth > 0 declines; a declined repetition that still pushes stops the nested-block descent (which otherwise sized from the INNER header). Fixtures `push_in_inner_loop_skipped`, `push_in_closure_skipped`, `inner_loop_without_push_keeps_capacity`. Original wording: emit `with_capacity` ONLY when the push count is a single unconditional loop over a statically-known trip count (product of nested trip counts when all are static and unconditional); otherwise skip. Negative fixtures: specimens A, B, D.
- [x] T3 BY-DESIGN, no change: `usize_suffix_bound_kept` pins `0..4usize` → `with_capacity(4usize)` on purpose (the suffix is the usize proof), and `suffixed_int_bound_gets_suffix_stripped` handles non-usize suffixes. Class B is also by design: `push_in_nested_if_counts` pins an upper-bound reserve for conditional pushes. Original wording: Render the capacity as an integer expression without the range-bound's type suffix (specimen C fixture).
- [ ] T4 `shrink_to_fit` insertion: gate off unless the invoking repo's clippy reports the lint that motivates it; negative fixture = `ropd_rubric/types.rs:163`.
- [ ] T5 Scope: confirm whether this run was given katgpt-rs (in-scope → T2–T4 only) or a sibling path (→ Issue 299's scope guard regressed on `4c5347c0f8df`+).

**Reclassification (2026-12-21, after reading the proposer):** A = real defect (fixed). B, C = deliberate and test-pinned (an over-reserve upper bound never reallocates). D = the deliberate array temp-binding rewrite (`array_iter_push_loop`/`temp_binding_edits`), now behind the same class-A guard. E = the deliberate `shrink_to_fit_after_build` rust_perf proposer. Open question (T4): should the `rust_perf` domain run at all on a repo whose clippy config does not report these lints?

## Relation

- Issue 299 T5 ("revert the three hunks in katgpt-rs") — its two remaining uncommitted hunks (`editable_constraint.rs:304` `&vec![]`→`&[]`, `ropd_rubric/types.rs:163` `shrink_to_fit`) were part of this same dirt and are now REVERTED by the 2026-12-21 heal (`git checkout HEAD --`; specimen kept in the backup ref). The 299 holder was notified.
