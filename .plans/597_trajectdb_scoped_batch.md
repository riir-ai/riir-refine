# Batch — trajectdb scoped distill (edge/agent modules)

**Status:** CLAIMED — Batch 604 (allocated at claim); verdict gate session `f198f1df-0415-4384-8774-7029a0461afb` r1 REVISE folded → r2 (see `.research/602_trajectdb_vibe_trace_distill.md`)
**Claimed:** zed-f25dbc00@amo, 1798088465, expires 2026-12-26T05:01Z

Source: github.com/future-agi/trajectdb @ `9b7ff1a96ddf279cfa58acbcebea02cca4e0d761`, Apache-2.0. Scope: `src/edge_flight_recorder.rs`, `src/edge_compaction.rs`, `src/storage/branching.rs` ONLY — never the engine/codec core. ⛔ No number of theirs is adoptable as a bench target.

- [ ] Re-clone at the pin (`git clone --depth 1 … .raw/trajectdb` + `rev-parse HEAD` == `9b7ff1a9…`); re-verify every quote at the pin before authoring.
- [ ] Dedup re-verification (literal greps, results recorded): `flight.recorder|prolly|cow.branch|prefix.dedup|trigger.gated` + `reciprocal.rank|rrf` + `content.defined.chunk|rolling.hash` over `src/` — expected zero owners; re-adjudicate F1 (upload-queue eviction) against `entries_133` two-class-eviction + `entries_106` admission-completion-headroom → face-or-rule with reasons.
- [ ] Author entries: R1 `trigger-gated-recorder-ring-pre-post-clip-merge` (rust_perf io — the lead), R2 `prolly-tree-key-hash-delta-sync` (io), R3 `compaction-ledger-rehydration-at-turn-n` (caching), R4 `cow-branch-fork-structural-sharing` (allocation). All suggestion-only, NotBenchable-by-domain annotation class, compose-cites to the kernel ring family (gpu_05/110/142/205) + gpu_105 journaled-rollback carried in-rule. R5 (trajectory pattern) stays NOTE-ONLY per verdict r1 — never a corpus rule.
- [ ] Fixtures `b<batch>_perf_fixtures.rs` — original minimal Rust reproductions (never paste source), standalone-compiled AND executed, debug AND -O, zero warnings.
- [ ] Standing gates: clippy -D ×3 postures (default / rust_perf / no-default), `cargo test -p riir-refine --lib` + rust_perf corpus lane, fmt bare-per-file on touched files.
- [ ] `scripts/pins_manifest.py --write` + the count web one-landing (health_views, README, AGENTS, .docs/11_domains, rust_perf mod.rs head).
- [ ] Retrieval floors (the Issue-170 lane) + score-bench appended.
- [ ] `py ../katgpt-rs/scripts/dual_allocation_gate.py` before push; numbering gate green.
- [ ] Commit+push on develop (shared-tree law: stage named files only; sibling dirty hunks untouched). Teardown: `.raw/trajectdb` removed at the landing commit.
