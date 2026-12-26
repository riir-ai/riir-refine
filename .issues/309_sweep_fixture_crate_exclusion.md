# 309 — Workspace sweeps rewrite deliberate-lint fixture crates
**Status:** OPEN — filed 2026-12-26 (claude-m3-i175); T1 claimed (watch-d8 routing 10:39Z). The damage is repaired at the consumer; the exclusion mechanism is the work.
**Claimed:** zed-1a68d4bd@amo, 1798281617, expires 2026-12-27T10:45:00+00:00

## The defect (measured)

The Issue 298 sweep, leg 9 (riir-dapps `7d66d08`), ran `cargo refine fix` over `cloudflare/kat-service/scripts/sample_crate/`. That crate is a FIXTURE: its five lint shapes (`return cents;`, `item.clone();`, `priority == true`, `u32::from_str_radix(text, 10)`, a collapsible `if`) are what the committed refine capture shows on the refine.riir.ai funnel page, and the worker test `refine_capture_contract::sample_crate_still_carries_the_captured_shapes` pins them. The sweep "fixed" all five; that test was red on riir-dapps develop from 2026-12-23 until riir-dapps `804b270` restored the file byte-exact from `7d66d08^`.

cargo-refine has no way to skip such a path: the fix lane walks every tracked crate, and no ignore file or config key exists (grep of `src/` for refineignore, exclude paths: none). The next sweep will rewrite the fixture again.

## Tasks

- [ ] T1 Add a path-exclusion mechanism that BOTH `cargo refine` (dry run) and `cargo refine fix` honor — e.g. a repo-root `.refineignore` (gitignore syntax) or a `[package.metadata.refine] skip = true` key in the fixture crate's own Cargo.toml (preferred: it travels with the crate). Excluded paths stay visible in the report as a counted SKIPPED-FIXTURE line, never silently dropped.
- [ ] T2 Mark riir-dapps `cloudflare/kat-service/scripts/sample_crate` with it (riir-dapps commit, cited here).
- [ ] T3 Sweep-lane check: before a workspace sweep lands a leg, run the target repo's tests that read fixture files (or at least grep the diff for paths under `scripts/`, `fixtures/`, `testdata/`) and refuse to land edits there without the exclusion. Record the rule in the Issue 298 HISTORY row's lessons.
