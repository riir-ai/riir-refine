# Plan 425: everystate rust_perf batch (nominal Batch 432)

**Status:** LANDED 2026-11-30 as Batch 432 (katgpt-rs-21@amo; the `feat: batch 432` landing commit is the arbiter) — rust_perf 439→442 (entries_111: R1 parallel-results-identical-ordered-merge-impure-fallback + R2 sound-cache-admission-read-set-delta + N1 cache-pays-measured-per-unit-interleaved-trial [T0b compile.rs], ALL suggestion-only NotBenchable-by-domain) + 4 count-neutral faces (F1 + intern + compile-fallback in R1; F2 big-stack on entries_51); R3/R5/bag-merge DROPPED; falsifiers did NOT fire; yield floor MET. Prior: IN FLIGHT / STAGED.
**Lease closed:** katgpt-rs-21@amo, 1796038496, was expires 2026-12-02T12:00:00+00:00 — closed by completion (the Batch 432 landing).

## Source

- `mattzcarey/everystate` @ pin `68d7036b405b72bfd71b0f4d45f7a3c41982c61b` (origin/main at verdict, 2026-11-30). MIT. Re-clone `.raw/everystate` at the pin for T0; tip-move check + quote re-verification per the standing discipline (fast-moving repo, v0.4.3, changesets).

## Tasks

- [x] **T0 — re-clone + re-pin + quote re-verify.** `git clone --depth 1` at the pin; `git -C .raw/everystate rev-parse HEAD`; re-verify EVERY quote the rule bodies carry (par.rs header + the three laws, stepcache.rs hit/admission lines, intern.rs lock-once line, simulate.rs splitmix line, main.rs 1 GB stack) byte-exact at the pin; tip moved ⇒ re-pin per the B414 discipline with the re-verify note.
- [x] **T0b — unread-residue re-read.** `eval.rs`, `compile.rs`, `liveness.rs`, `stdlib.rs`, `community.rs` (the Research 457 unread list) — census for additional candidates up to the 4–6-rule cap; anything new goes through its own dedup grep BEFORE entry.
- [x] **T1 — dedup re-verification at landing HEAD.** Re-grep both vocabularies per candidate against the corpus AS IT THEN STANDS (the Batch-409 lesson): R1 vs the kernel_opt ordered-merge family + the full concurrency family; R2 vs the cache/memoization family incl. entries_38; R3–R5 vs the seeded-rng/intern/memo hits.
- [x] **T2 — authoring.** rust_perf entries (next free slot after the sibling's entries file at landing HEAD): R1 `parallel-results-identical-ordered-merge-impure-fallback` (concurrency, the LEAD, NotBenchable-by-domain annotation, cites the kernel_opt reduction-merge family as kin compose-not-merge) + R2 `sound-cache-admission-read-set-delta` (caching) + F1 folded into R1 (frozen-read-phase/single-writer-merge clause) + R3–R5 face-or-drop decided at authoring with the axis read + F2 the big-stack face (decided face-or-drop vs entries_51's bounded-depth axis). All decision-content suggestion-grade unless a fixture proves benchable.
- [x] **T3 — fixtures standalone pre-entry.** ORIGINAL Rust reproductions, standalone-compiled AND executed at debug AND -O, zero warnings: R1's fixture = a mini canonical-order traversal (deterministic state-id stream) with the buggy arm = naive parallel merge (order-dependent ids) + the fixed arm = the ordered-merge + impure-fallback contract asserting byte-identical output vs the sequential reference at N=4 workers + a third-strike sequential-escalation arm; R2's fixture = a read-set-delta cache whose buggy arm trusts the hash match and the fixed arm re-compares every read (corruption arm proves the verify is load-bearing); R3's fixture = same-seed same-output across two runs (trivial but pins the law).
- [x] **T4 — gates.** `CARGO_TARGET_DIR=/tmp/plan425`: default lib + rust_perf_bench lib counts (bench_spec-None asserts), clippy -D ×3 postures, fmt gate on touched files, pins_manifest --write, retrieval floors + Layer 5b2, count web one-landing (AGENTS head + README + .docs/11_domains + health_views + witnesses).
- [x] **T5 — records one-landing.** Research 457 Status → LANDED with the yield table; queue snapshot LANDING row; batch number re-derived at landing HEAD (432 unless the folder moved — the B417 first-landed-keeps-it rule).
- [x] **T6 — landing + teardown.** `feat: batch 432` push; `rm -rf .raw/everystate` + `/tmp/plan425` + fixture binaries at close.

## Falsifiers (pre-registered)

- R1: if the ordered-merge contract cannot be expressed as a bounded Rust-shaped fix (e.g. the fallback protocol needs host-loop semantics the fixture cannot reproduce) → drop R1 to a lane-intel row, keep the determinism reference-design note. If a corpus owner surfaces at T1 → fold as face on the owner, never re-grade.
- R2: if the admission contract reduces to "verify before trust" ambient (the fixture cannot separate the read-set-delta axis from ordinary HashMap Eq) → drop to face on the memoization family.
- Yield floor: 1 rule + 2 faces. Below that, land as faces-only and say so.

## Yield rules

A pushed claim naming plan 425 / Batch 432 / the everystate lane supersedes on fetch; expiry 48 h from claim; push is the arbiter. NOTHING INVENTED — every quote re-verified at T0.

## Landing record (2026-11-30, katgpt-rs-21@amo)

- T0: tip == pin `68d7036b405b` (UNMOVED); MIT verified; 41/41 quoted spans in entries_111 + 7/7 in the entries_51 face byte-verified at the pin (comment wraps joined).
- T0b: compile.rs yielded N1 (rule) + the fast-path-is-pure face; liveness.rs/community.rs nothing perf-shaped; stdlib.rs bag_merge = ambient (DROP).
- T1: R1 — kernel_opt gpu_04 collect-then-resolve-snapshot-batch surfaced as owner of the frozen-snapshot two-phase HALF (credited in-rule, compose-not-merge); the impure-fallback/takeover/strike/id-canonicalization contract unowned → stays a rule. R2/N1 unowned (kin adjudicated in-rule). R3 owned by gpu_03 (Batch-418 splitmix face) → DROP. R4 folds into R1. R5 ambient → DROP.
- T3: fixtures/b432_perf_fixtures.rs 12/12 debug AND -O, zero warnings (two arm defects caught: XOR-keyed locator collision; shared-slot budget arm).
- T4 (amo queue jobs 095f7461 + 1932af1099, CARGO_TARGET_DIR=/tmp/plan425): lib default 4032/0, lib rust_perf_bench 4063/0; clippy -D default + rust_perf_bench clean; clippy --all-features --keep-going: zero findings in touched files, 4 PRE-EXISTING lints in src/traj_evidence.rs (lib-test target, landed eead6660, not this batch — disclosed, not touched); pins_manifest AGREE (442/296/146/15); fmt gate PASSED 963 files; Layer 5b2 retrieval 30/0 PASS; first gate run red on too_many_lines in entries_111 → the corpus-convention allow attribute, re-gated green.
- T5: Research 457 LANDED + yield table; snapshot LANDING row; batch number 432 kept (first allocated 48f723e1, first landed); Plan 428 re-derives.
- T6: teardown .raw/everystate + /tmp/plan425 + fixture binaries.
