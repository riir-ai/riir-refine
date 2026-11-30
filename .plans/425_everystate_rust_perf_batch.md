# Plan 425: everystate rust_perf batch (nominal Batch 432)

**Status:** IN FLIGHT — claimed 2026-11-30 (was STAGED — unclaimed (Research 457 verdict YES B− corpus / lane-intel MEDIUM; fired on owner go or the next idle batch window)
**Claimed:** katgpt-rs-21@amo, 1796038496, expires 2026-12-02T12:00:00+00:00

## Source

- `mattzcarey/everystate` @ pin `68d7036b405b72bfd71b0f4d45f7a3c41982c61b` (origin/main at verdict, 2026-11-30). MIT. Re-clone `.raw/everystate` at the pin for T0; tip-move check + quote re-verification per the standing discipline (fast-moving repo, v0.4.3, changesets).

## Tasks

- [ ] **T0 — re-clone + re-pin + quote re-verify.** `git clone --depth 1` at the pin; `git -C .raw/everystate rev-parse HEAD`; re-verify EVERY quote the rule bodies carry (par.rs header + the three laws, stepcache.rs hit/admission lines, intern.rs lock-once line, simulate.rs splitmix line, main.rs 1 GB stack) byte-exact at the pin; tip moved ⇒ re-pin per the B414 discipline with the re-verify note.
- [ ] **T0b — unread-residue re-read.** `eval.rs`, `compile.rs`, `liveness.rs`, `stdlib.rs`, `community.rs` (the Research 457 unread list) — census for additional candidates up to the 4–6-rule cap; anything new goes through its own dedup grep BEFORE entry.
- [ ] **T1 — dedup re-verification at landing HEAD.** Re-grep both vocabularies per candidate against the corpus AS IT THEN STANDS (the Batch-409 lesson): R1 vs the kernel_opt ordered-merge family + the full concurrency family; R2 vs the cache/memoization family incl. entries_38; R3–R5 vs the seeded-rng/intern/memo hits.
- [ ] **T2 — authoring.** rust_perf entries (next free slot after the sibling's entries file at landing HEAD): R1 `parallel-results-identical-ordered-merge-impure-fallback` (concurrency, the LEAD, NotBenchable-by-domain annotation, cites the kernel_opt reduction-merge family as kin compose-not-merge) + R2 `sound-cache-admission-read-set-delta` (caching) + F1 folded into R1 (frozen-read-phase/single-writer-merge clause) + R3–R5 face-or-drop decided at authoring with the axis read + F2 the big-stack face (decided face-or-drop vs entries_51's bounded-depth axis). All decision-content suggestion-grade unless a fixture proves benchable.
- [ ] **T3 — fixtures standalone pre-entry.** ORIGINAL Rust reproductions, standalone-compiled AND executed at debug AND -O, zero warnings: R1's fixture = a mini canonical-order traversal (deterministic state-id stream) with the buggy arm = naive parallel merge (order-dependent ids) + the fixed arm = the ordered-merge + impure-fallback contract asserting byte-identical output vs the sequential reference at N=4 workers + a third-strike sequential-escalation arm; R2's fixture = a read-set-delta cache whose buggy arm trusts the hash match and the fixed arm re-compares every read (corruption arm proves the verify is load-bearing); R3's fixture = same-seed same-output across two runs (trivial but pins the law).
- [ ] **T4 — gates.** `CARGO_TARGET_DIR=/tmp/plan425`: default lib + rust_perf_bench lib counts (bench_spec-None asserts), clippy -D ×3 postures, fmt gate on touched files, pins_manifest --write, retrieval floors + Layer 5b2, count web one-landing (AGENTS head + README + .docs/11_domains + health_views + witnesses).
- [ ] **T5 — records one-landing.** Research 457 Status → LANDED with the yield table; queue snapshot LANDING row; batch number re-derived at landing HEAD (432 unless the folder moved — the B417 first-landed-keeps-it rule).
- [ ] **T6 — landing + teardown.** `feat: batch 432` push; `rm -rf .raw/everystate` + `/tmp/plan425` + fixture binaries at close.

## Falsifiers (pre-registered)

- R1: if the ordered-merge contract cannot be expressed as a bounded Rust-shaped fix (e.g. the fallback protocol needs host-loop semantics the fixture cannot reproduce) → drop R1 to a lane-intel row, keep the determinism reference-design note. If a corpus owner surfaces at T1 → fold as face on the owner, never re-grade.
- R2: if the admission contract reduces to "verify before trust" ambient (the fixture cannot separate the read-set-delta axis from ordinary HashMap Eq) → drop to face on the memoization family.
- Yield floor: 1 rule + 2 faces. Below that, land as faces-only and say so.

## Yield rules

A pushed claim naming plan 425 / Batch 432 / the everystate lane supersedes on fetch; expiry 48 h from claim; push is the arbiter. NOTHING INVENTED — every quote re-verified at T0.
