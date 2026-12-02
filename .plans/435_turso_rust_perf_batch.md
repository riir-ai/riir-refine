# Plan 435 — turso rust_perf batch (nominal Batch 446, re-derives at landing HEAD)

**Status:** STAGED UNCLAIMED — the turso distill verdict (Research 468, YES B− corpus / lane-intel NONE / product-coverage YES, delegated-owner AGREE round 1 session `eb2022d2`) staged this batch for the next idle refine-loop lane; a foreign pushed claim naming plan 435 / the turso lane supersedes on fetch — the push is the arbiter.
**Claimed:** zed-f4bab4bb@amo, 1796172397, expires 2026-12-04T00:46Z

**TL;DR:** Author the expected 2–3 rust_perf rules (3–5 ceiling, the verdict-corrected range) + 4–6 count-neutral faces from tursodatabase/turso at the T0 re-pin, per Research 468's ranked table. Lead: R1 `hot-per-call-return-stays-register-class` — the ONLY benchable rule (GOAT candidate); its G2 Pareto cell runs on the aarch64-darwin validator and NAMES the measured ABI. R2/R3 NotBenchable-by-platform (io_uring = Linux); R4 likely NotBenchable-by-domain (contention); R3/R5/R6 face-or-rule at authoring.

## Tasks

- [ ] T0 re-clone `.raw/turso` at the CURRENT tip + two-pin diff vs the verdict pin `453b59dc` (fast-moving — every Research-468 quote re-verified at the NEW pin; cites corrected; the two-pin diff recorded in Research 468's Status if the tip moved)
- [ ] T0b unread-residue slice pass (translate/optimizer + storage/btree named unread — read for face-raisers only, never force into the batch)
- [ ] T1 dedup re-verification at landing HEAD, both vocabularies (the R1 adjacencies re-checked: entries_01's repr rule compose both directions + clippy `result_large_err` (128-byte default; the 40-byte LimboError never trips it) + `large_enum_variant` named as nearest outside neighbours; the WAL/durability owners entries_06/08/81/83/101/102/116 re-grepped)
- [ ] T2 authoring per Research 468's table — R1 first (with verdict condition 1: ABI scope stated "≤ 2 words on SysV x86_64 / AAPCS64", never universal "register-class"; the G2 cell names the measured ABI) + R2 `sq-overflow-lane-drains-before-next-submit` (NotBenchable-by-platform annotation) + R4 `mvcc-group-commit-coordinator-batches-concurrent-committers` (likely NotBenchable-by-domain); R3/R5/R6 decided face-or-rule at authoring with their adjacencies re-read
- [ ] T3 fixtures standalone-compiled AND executed BEFORE entry (debug AND -O, ORIGINAL Rust, zero warnings; R1's fixture reproduces the hot-per-call shape — a step loop over insn-function-shaped calls, payload-vs-fieldless+boxed-error arms)
- [ ] T4 gates at CARGO_TARGET_DIR=/tmp/plan435: rust_perf lib + default lib + clippy −D ×3 postures + retrieval floors + pins_manifest --write + fmt on touched files; R1's G2 Pareto cell on the aarch64-darwin validator (quiet-window discipline; the ABI named in the receipt; box-state routing per the standing law — amo/bmo quiet-window-gated)
- [ ] T5 count web one-landing (AGENTS §Role, README, .docs/11_domains/rust_perf.md, health_views, the kernel-side witness if any, the annotated pins) + score-bench asserted NOT owed (zero clippy_lints delta — the standing convention, asserted at landing)
- [ ] T6 records one-landing: Research 468 → LANDED, snapshot LANDING row, the verdict conditions' discharge noted in the landing row
- [ ] T7 commit+push + dual_allocation + numbering gate + `.raw/turso` teardown (the fresh T0 clone)

## Yield rules

A foreign pushed claim naming plan 435 / Batch 446 / the turso lane supersedes on fetch; lease 48 h from the claim push; the push is the arbiter. Expected landing 2–3 rules + 4–6 faces (3–5 ceiling); the ungoat law governs — a candidate failing its gate at landing is DEMOTED in the landing commit, never deferred.

## Sibling coordination

Plan 306 (leviathan rusqlite sec+rust_perf, CONSUMER-side) is staged-parallel — disjoint class (sec consumer vs turso engine), coordinate-not-collide at authoring; no shared corpus slots owed unless a surface overlaps at dedup time. NOTHING INVENTED — every anchor carried from Research 468 (quotes read at pin `453b59dc`).
