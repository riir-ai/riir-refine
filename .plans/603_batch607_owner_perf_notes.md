# Plan 603 — Batch 607: owner perf-notes rules (sha2 asm arm, fast-release profile, path-byte sort)

**Status:** LANDED 2026-12-24T08:5xZ — the Batch 607 landing commit carries the full record (issue 306 removed; .research/608 the provenance carrier). Claimed 2026-12-24T07:4xZ (zed-13577419@amo); owner ask 2026-12-24 via `.issues/306_owner_perf_notes_rule_candidates_fast_release_sha2_asm_path_byte_sort.md` (routed to the mining queue same day). Not a distill — no external T0 pin; the source is the owner's own single-box notes (provenance, never a bar). Lane: amo (the builder box — dev-loop advice lands where the dev loop lives).

## Tasks

- [x] Plan-first + claim row in `.distill/001_mining_queue_snapshot.md` + commit + push BEFORE authoring.
- [x] T0 verification rows: (a) `sha2` `asm` feature compiles on the pinned stable toolchain for `aarch64-apple-darwin` (temp crate, quick build); (b) `OsStr::as_encoded_bytes` is 1.74+ — MSRV note carried in-rule; (c) the fixed-form manifests parse (cargo metadata smoke on the fixture manifests).
- [x] T1 dedup greps (3+ vocabularies) over `src/`: sha2/asm-arm, fast-release/incremental profile, path sort/encoded bytes — record results in-rule.
- [x] T2 dist rule `sha2-without-asm-arm-apple-silicon`: scanner `sha2_rows` (section-name, line, raw value) + detector (sha2 in a non-target dependencies section AND absent from every `[target.*.dependencies]` arm; silent on `optional`/`workspace` value rows) + corpus entry + DIST_RULES row + tests.
- [x] T3 dist rule `release-incremental-off-suggests-fast-release-local-profile`: scanner value-shaped key `incremental` (4th key in the Batch-328 exception set) + detector ([profile.release] present AND no profile with `incremental = true`) + corpus entry + DIST_RULES row + tests.
- [x] T4 rust_perf rule `path-ord-sort-by-encoded-bytes` (`entries_205.rs`, category complexity): suggestion-only, order-observability caveat is the decision content (byte order ≠ `Path` component order — the rule must never propose a blind swap where the sorted order is read).
- [x] T5 fixtures: `corpus/fixtures/b607_perf_fixtures.rs` standalone debug AND -O (the compare-cost cell, the order-DIVERGENCE arm `"a.b"` vs `"a/b"`, the BTreeSet iteration-identity arm); dist fixtures ride the corpus buggy/fixed pair + the in-crate fire/silence tests (parametric test already covers new rules).
- [x] T6 corpus test fns appended to the LAST chunk (`corpus/tests/tests_06.rs`) — present-and-parse + provenance needles, the B605 shape.
- [x] T7 gates: `cargo test --lib` default; clippy −D ×3 postures (default + rust_perf + all-features); retrieval floors BOTH lanes (default-posture `retrieval_` + the kernel lane); fmt bare-per-file on touched .rs; pins_manifest --write (dist 8→10, rust_perf 753→754, notbenchable +1, cross-domain total +3); count web one-landing (AGENTS + README + .docs/11_domains + health_views); numbering + dual_allocation green.
- [x] T8 score-bench NOT owed (zero clippy_lints delta); freeze tables NOT owed (dist + suggestion rust_perf are outside FIXABLE_RULES — verify mechanically).
- [x] T9 post-mine census (issue 306 task 4): the dev binary's `--suggest` over the listed sha2 consumers (riir-auth, riir-deployer, seal-game-editor/editor-auth, riir-train) — the new rule fires on the real rows; record the census in the landing row.
- [x] T10 close issue 306 (tasks folded with the commit hash), write `.research/608_owner_perf_notes_rules.md` (RECORD — the provenance carrier), snapshot LANDED row, commit `feat: Batch 607 ...` + push.

## Session

zed-13577419@amo, epoch 1798096800.
