# 271 — The fix CTA still prints "~N% fixable" on heuristic-only runs (0 clippy findings) — drop/reword the number, and gate plain fix on heuristic-only citation sets

**Status:** OPEN — R1 (suppress/reword the CTA number at 0 anchored spans) + R2 (plain-fix refusal guard) proposed; shape decision pending, then implement

**Claimed:** zed-79101f8d@m3, 1796807378, expires 2026-12-11T08:58Z

## The finding

On a clippy-clean scoped dry run the roll-up still prints a fixability PROMISE over rows that are not diagnostics:

```
🔍 Found clippy 162 | perf 162 | kernel 36 — 360 total
🛠️ ~40% fixable via `cargo refine fix` (compile-gated; the suggest-only rows stay manual) — heuristic matches only, 0 clippy findings

scanned 1 file · 54 spans · 54 with suggestions (top-3 per domain) · 0 oracle-anchored · 0 corpus-covered · 0 no-corpus-rule
```

- All 360 rows are `[heuristic]` retrieval leads; the `→` snippets are the corpus rules' FIXTURE code (`fn sum_vec(v: &Vec<i32>)`, `struct Terrain { data: Vec<f32> }`), zero occurrences in the scanned file.
- The issue-165 suffix (`— heuristic matches only, 0 clippy findings`) mitigates the read, but the "~40% fixable" line above it still asserts ≈144 compile-gated edits that do not exist. The 2026-12-03 HISTORY row (zed-79331213@amo) concedes the shape "read by the owner as findings" — the suffix was the remedy; the misleading number itself stayed.
- **Proving the count is over non-findings** (same file, same session): a real clippy JSON feed carries `0` diagnostic rows, and `cargo refine fix --repo-posture --clippy-json <feed>` lands `fixed 0 file(s) / 0 edit(s)` — the CTA's ~40% had no referent.
- **Hazard of acting on it:** plain `cargo refine fix` at heuristic spans drafts corpus-rule edits no diagnostic asked for. Measured hazard class on this box: the top-ranked perf rows on the GEMM/attention spans (`loop-order-innermost-contiguous`, `transposed-weight-register-gemv`) are sum-reorder class — applying them breaks the 9-row bit-identity anchor riir-ai Bench 1313's pixel lane is contracted to keep. A tool line that invites exactly that run is the defect, suffix or no suffix.

## Reproduce (m3, cargo-refine 0.6.0 build `62ced1603d48`, riir-ai @ `bc1dd3d39`, 2026-12-09)

```sh
cd ../riir-ai
cargo refine crates/riir-poc/examples/pixel_compare.rs
# → 360 heuristic rows, "~40% fixable", 0 clippy findings
cargo clippy -p riir-poc --example pixel_compare --message-format=json > /tmp/feed.json
grep -c '"reason":"diagnostic"' /tmp/feed.json   # → 0
cargo refine fix --repo-posture --clippy-json /tmp/feed.json crates/riir-poc/examples/pixel_compare.rs
# → fixed 0 file(s) / 0 edit(s) — nothing to verify (no edits)
```

## Prior art

- HISTORY.md 2026-12-03 — `suggest_fix_cta` + `suggest_fix_cta_discloses_heuristic_only_runs` (4/4 run_rollup): the disclosure suffix, landed zed-79331213@amo. This issue is the follow-up: keep the suffix for the MIXED posture (anchored > 0), stop asserting a fixable count in the zero-anchored posture.

## Tasks

- [ ] R1: when `clippy_feed.is_some() && n_oracle_spans == 0`, the CTA prints `0 clippy findings — N retrieval lead(s) only; nothing fixable` (number suppressed). Decision-content: suppress vs reword-to-zero — R1 default proposed is suppress-with-explicit-text; a kept percentage must print `0%` and never cite the citation-based denominator.
- [ ] R2: plain `cargo refine fix` REFUSES exit 2 — naming `--repo-posture` or an explicit heuristic opt-in flag — when the run's clippy-lane citation set is heuristic-only (0 anchored spans). Fail-loud instead of drafting at unanchored spans.
- [ ] Extend `suggest_fix_cta` tests to pin the zero-anchored shape (extend the existing 4/4 run_rollup block).
- [ ] Update AGENTS.md §CLI UX contract (the issue-165 roll-up row) and any docs-gate check quoting the line.
