# Issue 299: a `cargo refine --fix` run on riir-train left three wrong heals in the sibling katgpt-rs tree — out-of-scope writes, two non-compiling, none reverted
**Status:** OPEN · investigating write scope — filed 2026-12-20 (claude-amo session, amo) from a live observation; report only, the dirty edits were deliberately NOT reverted by the filer (another lane's same-day uncommitted state — the owning run/lane decides).
**Claimed:** codex-315fca73c257@m3, 1797739759, expires 2026-12-22T04:09:19+00:00

## Observation (amo, 2026-12-20 ~03:05Z / 10:06 local)

- Process seen: `~/.cargo/bin/cargo-refine --fix /Users/katopz/git/riir-train/crates` (pid 68476, `etime` 00:12 at 03:0xZ; exited by ~03:10Z).
- At 10:06:43 local, three files in the **katgpt-rs** working tree (a path the run was NOT given) were rewritten, and were still dirty ~25 min after the run exited:

| file | rewrite | result |
|---|---|---|
| `katgpt-rs/crates/katgpt-pruners/src/roaring_membership.rs:352` | `.map(\|v\| CompactBitmap::from_bool_vec(v))` → `.map(CompactBitmap::from_bool_vec)` (redundant_closure) | **E0631 + E0599** — the iterator yields `&Vec<bool>`, `from_bool_vec` takes `&[bool]`; the closure WAS the deref coercion |
| `katgpt-rs/crates/katgpt-pruners/src/editable_constraint.rs:304` (test) | `postcard::to_allocvec::<Vec<RuleEdit>>(&vec![])` → `(&[])` (useless_vec) | non-compiling — the turbofish pins `T = Vec<RuleEdit>`, so `&[]` is the wrong type (cfg(test): invisible to a lib-only gate) |
| `katgpt-rs/crates/katgpt-pruners/src/ropd_rubric/types.rs:163` | inserted `gaps.shrink_to_fit();` before `gaps` is returned | compiles; not a clippy finding this repo reports — an unrequested realloc on a return path |

- Consequence: every build that resolves `../katgpt-rs` live (riir-train, riir-ai, … on amo) failed in `katgpt-pruners` (`could not compile katgpt-pruners (lib) due to 2 previous errors`) until the edits are undone. Observed blocking a riir-train lib-test build; the filer worked around it with `riir-ai/scripts/gate_mirror.py` (katgpt-rs pinned at its HEAD `743aadc04`).

## Defects (three, independent)

1. **Write scope.** The run was given `riir-train/crates` and wrote into a sibling repo. The fix lane must refuse (or at minimum dry-run-report) edits outside the path set it was handed — a path dep's source is not the caller's to rewrite.
2. **Compile gate did not revert.** The lib-level E0631 should have failed the release compile gate and auto-reverted (AGENTS: "the fix lane auto-REVERTS breaking edits"). Either the gate built a posture where `katgpt-pruners` is not compiled, or the revert set excludes out-of-tree files. The test-only `useless_vec` break needs a `--tests` posture to be seen at all.
3. **Rule soundness.** `redundant_closure` → method path is unsound when the closure performs a deref coercion (`&Vec<T>` → `&[T]`, `&String` → `&str`, `&Box<T>` → `&T`); `useless_vec` → `&[]` is unsound under a turbofish/explicit `T = Vec<_>`. (`fix_verify.rs` already notes `redundant_closure` as demoted-then-restored behind bounds — this is a live counterexample for that bound.)

## Tasks

- [ ] T1 Reproduce from the three hunks above (they are in katgpt-rs's working tree as of filing; `git -C ../katgpt-rs diff crates/katgpt-pruners` — if already reverted, the table is the specimen).
- [ ] T2 Scope guard: refuse writes outside the given paths (or outside the invoking repo); test with a path dep in a sibling.
- [ ] T3 Gate coverage: the compile gate must include every crate whose files were touched, and a `--tests` leg when a touched hunk is under `cfg(test)`; revert on failure, including out-of-tree files.
- [ ] T4 Rule bounds: `redundant_closure` skips closures whose argument type differs from the callee's parameter type by a deref coercion; `useless_vec` skips when the expected type is pinned to `Vec<_>`. Add both specimens as negative fixtures.
- [ ] T5 Whoever owns the run: revert the three hunks in katgpt-rs (or confirm they were reverted) and note it here.
