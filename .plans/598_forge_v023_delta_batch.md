# Plan 598 — Forge v0.2.3 delta batch (3 candidates + 2 faces)

**Status:** LANDED 2026-12-24 — Batch 603 (claim 209ff2169 zed-5d15e7eb@m3; T0–T8 all executed; the landing commit is the record)

- Source: forge v0.2.3 COMMIT pin `1a743bd24ca2e8a974fd0e7007f985ef19d27873` (tag object `bf0fdc058d8c3b0c8232e60ebe070d69131ccc38`), MIT OR Apache-2.0.
- Research: `.research/603_forge_v023_redistill_distill.md` (the delta verdict).
- Verdict gate: session `44dc18e4-62c7-4eeb-8e7e-03cc19c5dbde` round 1 REVISE (pin = commit not tag object; clone must sit at the pin; numbers from committed counters) → round 2 AGREE (conditions folded: R1 decision-content framing, R2 custody+refusals falsifiers, R3 Rust-shaped regime + sound-fallback fold-to-face).
- Yield estimate: 2-3 own rules + 2-3 faces after ~50% falsification.

## Tasks

- [x] T0: re-clone `.raw/forge` at the COMMIT pin `1a743bd2` (the tag object is NOT a checkout target); re-verify every quote byte-exact; pin + license re-recorded.
- [x] T1: dedup re-verification at authoring time (verdict and authoring days apart — P113): `etxtbsy|ExecutableFileBusy` / `argfile|os error 206` / absence-key greps re-run over the live corpus.
- [x] T2: author R1 `transient-executable-busy-bounded-spawn-retry` (rust_perf concurrency, B−) — DECISION CONTENT framing (home-fire weak on this macOS/Windows-heavy fleet); fixture four-arm: busy-then-clear retry vs persistent-other-errno refuse vs unbounded-retry guard vs tamper; UPSTREAM present (decision content, never a PR).
- [x] T3: author R2 `windows-command-line-argfile-overflow` (rust_perf io, B−) — the falsification arm pins CUSTODY (the argfile outlives the child process) and BOTH refusals (an argument containing `\n`/`\r`; an argument starting with a nested `@`); home-fire evidence: riir-refine AGENTS.md §Formatting os-error-206 (Issue 1254) + the seal-game-editor windows-build lane.
- [x] T4: author-or-fold R3 `absence-keyed-shadowing-cache-invalidation` (rust_perf caching, C+/B−) — Rust-shaped regime: any cache keyed on the result of a PRIORITY-ORDERED SEARCH where a new higher-priority entry changes the answer (PATH tool-lookup caches, `rerun-if-*` probe caches, cargo config layering); the falsifier = the SOUND FALLBACK (re-run the exact search — forge's `-E` analog) missing ⇒ FOLD TO FACE on the caching family; ccache provenance cited (forge's own header + ccache manifests record nonexistent files).
- [x] T5: author the 2 faces (count-neutral, compose-cites): #1462 build-script probe cache → B483 cache-hit-verifies / entries_99 restore-adopt; #1422 Windows startup caches + space-path OUT_DIR remap → the caching family.
- [x] T6: standing gates — batch needle test, default lib, clippy -D ×4 postures, fmt gate, pins_manifest --write with the one-landing count web, retrieval floors, dual_allocation + numbering gates.
- [x] T7: research 603 status → DISTILLED-batch-landed; queue row fold; AGENTS/README count web one-landing.
- [x] T8: commit + push on develop; `.raw/forge` removed at close.

## Verdict-gate conditions carried verbatim (round 2)

1. Candidate 3 is a cache over a priority-ordered search, with a sound fallback; if no such fallback exists in a candidate's shape, it becomes a face instead of a rule.
2. Candidate 1 is decision content (retry only `ExecutableFileBusy`, with a bound, through one spawn seam).
3. Candidate 2's falsification arm pins that the argfile outlives the child, and tests both refusals (an argument containing `\n`/`\r`; one starting with a nested `@`).
