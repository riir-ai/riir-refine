# Issue 299: a `cargo refine --fix` run on riir-train left three wrong heals in the sibling katgpt-rs tree — out-of-scope writes, two non-compiling, none reverted
**Status:** OPEN · Amo runs `4c5347c0f8df` with the scope, rollback and parent feature guards. T5 awaits the originating lane’s review of two uncommitted edits.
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

- [x] T1 Reproduce from the three hunks above (they are in katgpt-rs's working tree as of filing; `git -C ../katgpt-rs diff crates/katgpt-pruners` — if already reverted, the table is the specimen).
- [x] T2 Scope guard: refuse writes outside the given paths (or outside the invoking repo); test with a path dep in a sibling.
- [x] T3 Gate coverage: the compile gate must include every crate whose files were touched, and a `--tests` leg when a touched hunk is under `cfg(test)`; revert on failure, including out-of-tree files.
- [x] T4 Rule bounds: `redundant_closure` skips closures whose argument type differs from the callee's parameter type by a deref coercion; `useless_vec` skips when the expected type is pinned to `Vec<_>`. Add both specimens as negative fixtures.
- [ ] T5 Whoever owns the run: revert the three hunks in katgpt-rs (or confirm they were reverted) and note it here.
- [x] T6 Detect feature gates on immediate parent module declarations during automatic verification and prove rollback for a test-only edit.


## Verification record · 2026-12-20 Bangkok

Amo read-only job `c856a3a4` found exactly the three reported diffs. The
Issue 298 sweep agent confirmed that its job never started. Leave these
same-day edits to the originating lane. The PID and matching diff alone
do not identify the writer.

On m3, `rustc --test --emit=metadata` accepted both minimal originals.
Removing the closure around a slice-taking associated function produced
E0631. Passing `&[]` to a function instantiated with `Vec<u8>` produced
E0308. The third edit is a separate performance concern.

The scanner followed links and rustfmt could format child modules. Both
paths merit containment. Neither finding explains the historical edits on
its own. With `fix_verify` enabled, the verifier already groups touched
files by owning package and uses `cargo check --all-targets`. A consumer
check alone cannot exercise its dependency's unit tests. The two-package
regression therefore pairs a valid consumer edit with a test-only error in
its dependency and checks the surviving bytes in both packages.

The first job stopped before compilation due to a missing mirror declaration.
Pinned amo jobs `6e04ff5c` and `9fde3fb5` cover the scoped checks and
failure matrix respectively. The Issue 298 holder received the installation result.

### Guard verification

Commit `823222824` passed the scoped Clippy invocation, 49 focused tests
and the explicitly invoked Cargo rollback fixture on amo (`6e04ff5c`).
The fixture now includes a test-only failure. Qualified calls retain the
closure when the same-file signature census finds a reference parameter.
Explicit Vec type arguments and typed bindings protect the array rewrite.
These are syntactic safeguards. Unknown signatures still need verification.
The full failure matrix passed 14/14 on amo (9fde3fb5), including
`sibling_test_only_failure_reverts_without_losing_consumer_edit`.
A test-only type error in the dependency was reverted and a valid edit in
the consumer survived. This verifies the enabled fix_verify path with
both files supplied. It does not identify which process wrote the original
hunks. Amo job `d5f6b6de` built the locked release at `823222824` and checked
two crates connected by a path dependency. The binary refused the hard link
with exit 2. After removing that link, the scan skipped both symlink forms
and the dependency source matched the original byte for byte. The smoke
ran offline with the automatic oracle disabled. It does not reproduce the
historical process. Job `aa7cca2b` verified both digests, preserved the
old executable and checked the installed release features. Rollback test
commit `f530e515` covers the cross-package failure case.

The three files were still modified at installation. The ownership inquiry
received a reply from the Plan 767 lane on Dec 20 at 16:30 Bangkok
(`01a292c9-b244-78c1-beed-6ff7b94bf90c`). Its two later invocations
refused at baseline and the lane disclaims ownership. The responder
reported that `roaring_membership.rs` was clean and two paths remained
modified. This does not establish who wrote the edits or how the first
one was resolved.

Job `55eb92ca` compares the three live paths read-only and reproduces
the reported edits in an isolated copy of katgpt-rs at `36f044e41`.
The empty-array test requires both a test target and `coexplain_pruner`.
The other modules require `bfcf_lsh_cms` and `ropd_rubric`. A library
check alone cannot establish that the changed test compiles. The Issue 298 holder
received the scope and rollback results in `01a291b7-66e8-7b33-accd-e7e9842337af`.


### Feature-enabled reproduction on amo, Dec 20

Job `55eb92ca` confirmed the original empty-array test passed on
katgpt-rs `36f044e41` (one executed, 633 filtered). Replaying the
three reported changes in isolation produced E0631 at
`roaring_membership.rs:354` and E0308 at `editable_constraint.rs:304`.
The latter expects a reference to a vector because the call explicitly
selects `Vec<RuleEdit>`. A borrowed empty array has the wrong type.

The read-only comparison found the closure change gone. The array
substitution and `ropd_rubric/types.rs:163` capacity change remained.
The latter has no demonstrated compile failure. Leave both to the
originating lane. T5 stays open pending restoration confirmation.

## Parent feature verification — 4c5347c0f

The parent `lib.rs` gates `editable_constraint` on `coexplain_pruner`.
The new regression selected zero packages before the fix. It now selects
one and restores the original test source after the invalid array edit.
The ungated control selects zero. The original invocation flags remain unknown.

With `fix_verify`, 15 matrix tests and 45 verifier unit tests passed
(three unit tests ignored). Strict Clippy passed for the library, CLI and
matrix. Automatic escalation follows one parent hop and preserves explicit
`--verify-args` and baseline fallback behavior. See
[verification scope](../.docs/07_examples/cargo_refine.md).


## Amo follow-up · 2026-12-20 17:09 Bangkok

Read-only job `5df984b9` compared all three paths with HEAD.
`roaring_membership.rs` matched. The incompatible array argument at
`editable_constraint.rs:304` and the extra `gaps.shrink_to_fit()` in
`ropd_rubric/types.rs` were still present. No new attribution evidence.
At 17:09 the installed build was `8232228240f1`. Job `e9568cb4` passed
the failure matrix and staged the locked release. At 17:55 Bangkok,
job `e0cfda1a` verified the old and staged checksums, saved a verified copy
at `~/.agent-mail/i299-parent.nzs2l1N1/previous.ivMjk7Cb`, and replaced
the executable. The installed `~/.cargo/bin/cargo-refine` reported build
`4c5347c0f8df` with the complete release feature set. Its SHA-256 was
`e158be5a77e2a0fa28194aa84a59b6abef11cc4122ccaaf4a23439b2f1523471`.
The final diff still listed both files. Installation did not change them.
