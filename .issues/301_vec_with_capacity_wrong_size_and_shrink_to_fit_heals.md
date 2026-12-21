# Issue 301: fix-lane wrote ~50 wrong-sized `Vec::with_capacity` heals + 24 unrequested `shrink_to_fit` into katgpt-rs (2026-12-21 08:36 +07)
**Status:** OPEN — filed 2026-12-21 (claude leftover-sweep lane @amo); specimen preserved at katgpt-rs `refs/backup/dirty-20261221` (worktree healed to HEAD `52b91cfe2`, nothing lost). Unclaimed. Sibling of Issue 299 (same katgpt-rs dirt carried 299's two T5 hunks — see §Relation).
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
- [ ] T2 Capacity inference: emit `with_capacity` ONLY when the push count is a single unconditional loop over a statically-known trip count (product of nested trip counts when all are static and unconditional); otherwise skip. Negative fixtures: specimens A, B, D.
- [ ] T3 Render the capacity as an integer expression without the range-bound's type suffix (specimen C fixture).
- [ ] T4 `shrink_to_fit` insertion: gate off unless the invoking repo's clippy reports the lint that motivates it; negative fixture = `ropd_rubric/types.rs:163`.
- [ ] T5 Scope: confirm whether this run was given katgpt-rs (in-scope → T2–T4 only) or a sibling path (→ Issue 299's scope guard regressed on `4c5347c0f8df`+).

## Relation

- Issue 299 T5 ("revert the three hunks in katgpt-rs") — its two remaining uncommitted hunks (`editable_constraint.rs:304` `&vec![]`→`&[]`, `ropd_rubric/types.rs:163` `shrink_to_fit`) were part of this same dirt and are now REVERTED by the 2026-12-21 heal (`git checkout HEAD --`; specimen kept in the backup ref). The 299 holder was notified.
