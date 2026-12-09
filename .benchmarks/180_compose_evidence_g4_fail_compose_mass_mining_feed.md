# Bench 180: Compose-Evidence G4 Cell + Compose-Mass Accounting + Mining Feed (Plan 453 Phase 3)

**Date:** 2026-12-10
**Plan:** [453](../.plans/453_compose_screen_assembled_evidence.md) (Phase 3 — T3.1 arm harness · T3.2 evidence record · T3.3 compose-mass · T3.4 mining feed)
**Posture:** `--features compose_screen,rust_perf,kernel_opt,span_shape_dispatch`, `cargo run --bin cargo-refine -- compose-evidence` (dev build — the arm walls are rustc-subprocess walls, harness-build-invariant) + `cargo test --lib compose_screen` (37 green) + `--test compose_screen_gates` (18 green) + `cargo test --lib` default (4125 green)
**Box state (m3, PROVENANCE):** AC Power, battery 100% charged, powermode 2 (High), load 5.58/8.29/8.20 (1/5/15-min), df avail 434 GiB, rustc 1.99.0 (b940084d7 2026-09-28). Interactive Zed lanes active (sibling agents); the evidence run is rustc-subprocess-bound (no GPU, no timing bar at stake — the G4 bar is an agreement count, not a wall).

## The evidence space (disclosed)

The T1.1 fixture's own pair space: 44 face records × their owner rules (40 distinct owners; 37 perf, 7 kernel). Per pair the cheap legs are measured first (standing `syn` parse gate on both snippets, the face marker window, the joint-posture FM leg, the region ride) and the ORACLE is ONE composition arm: the owner's fixed material assembled into one file (one module per material), compiled once (`rustc --edition 2021 --crate-type lib --cap-lints=allow`, 30 s deadline). The face is a prose record — its mechanism rides the owner's material; the record names that scope per pair.

## Gate verdict

| Gate | Bar | Measured | Verdict |
|---|---|---|---|
| G4 agreement | prediction == oracle on every covered pair (zero disagreements — the T-plan pre-registered bar) | **30/40 — 10 disagreements** (named below) over 40 covered pairs; 4 uncovered pairs named (1 parse-fail kernel snippet with a module-level `let`; 3 inner-attribute heads that cannot wrap) | **FAIL — the falsifier fired** |
| T3.1 cost | the arm is the only compile the evidence adds; the assembled-vs-from-scratch delta measured | 40 arms × **70.3 ms median** / 70.4 ms p95 (tail support 3 — the support names the read as weak-tailed; the 10 failing arms fail fast at 60–70 ms, skewing the median low) — 2.67 s total; from-scratch reference (`b478_perf_fixtures.rs`, `--test`) 0.17 s — **delta ≈ 2.5×** | measured, reported |
| T3.3 compose-mass | LEVEL counters only, tracked per landing | `compose-mass: evidence-backed 44 pairs (40 assembly-covered, 4 gate-only) over 40 rules — ratio 1.10`; G4 FAIL carried beside on the history row | landed |
| T3.4 mining feed | report-only intake, idempotent per content | 12 rows queued (top score 31, kernel×kernel), `--misses` section live; re-run wrote 0 / skipped 12 | landed |

## The 10 named disagreements (the finding)

Every disagreement is the SAME mechanism: the parse-gate proxy over-promises for fragment-class snippet material. The corpus entry snippets are pattern MODELS (the batch fixtures wrap them in authored harness scaffolding — that is why the batch fixture gate compiles and the raw snippet does not). The named rows, with the arm's bounded stderr tail:

| pair (owner × batch) | first arm error |
|---|---|
| speculation-scheduler-break-even-flip (kernel_opt × 398) | E0425 `Sched` not found |
| fxhashmap (rust_perf × 416) | E0432 unresolved crate `rustc_hash` |
| dynamic-work-parallelism-ladder (rust_perf × 470) | E0433 unresolved crate `rayon` |
| reactive-memory-gate-needs-hard-backstop (rust_perf × 441) | E0425 `service_unavailable_with_retry_after` not found |
| body-limit-before-decompression… (rust_perf × 478) | E0433 undeclared type `InnerDefaultBodyLimit` |
| merge-returning-batch-sorted-into-aged-queue (rust_perf × 471) | E0401 missing type parameter context |
| caller-fair-round-robin-dispatch (rust_perf × 439) | E0401 missing type parameter context |
| byteset-cardinality-dispatch (rust_perf × 416) | E0106 missing lifetime on `split_on` |
| match-branch-cold-confirm (rust_perf × 416) | E0432 unresolved crate `memchr` |
| driver-pipeline-cache-sealed-adapter-keyed (rust_perf × 415) | E0433 `std::path::Path` not imported |

The 4 uncovered pairs (named, never folded): version-snapshot-reader-before-next-publisher (kernel snippet carries a module-level `let` — E0418 at the parse arm... the standing `syn` parse gate passes statements at file level only when they parse as items; `let` is not an item — the snippet fails the parse gate), loop-invariant-dispatch-resolution-hoist + reserve-then-commit-capacity-accounting ×2 (inner-attribute heads — cannot wrap in a module, typed assemble refusal).

## The demote (per the pre-registered ungoat discipline — same landing, never a re-pin)

The prediction legs (parse ∧ window ∧ posture ∧ region) DEMOTE to OBSERVATIONAL: they report, never predict. The arm verdicts stay the record's measured truth — the evidence remains an adjudication AID (the compile-gate `fix_verify` lane stays ground truth at apply time; nothing shipped changes for any scan or fix path — the lane is report-only end to end). Re-open bar: a NEW pre-registered gate over compile-eligible material selection (e.g. arms over the authored batch fixtures, or a material classifier with its own falsifier) — never a re-pin of the zero-disagreement bar over raw snippet material.

## What the G4 FAIL does NOT claim

It does NOT claim the compose screen's typed legs are wrong (G1/G2 stand from bench 179), and it does NOT claim the corpus is defective: the snippet material class was never promised standalone-compilable — the finding is that the parse gate is not a compile proxy for it. The 44 pair records (legs + arms + tails) persist at `.refine/compose_evidence.json` for the next lane's material-selection prereg.

## The release-posture compile break found + CLOSED in this landing

Phase 2's `--compose-report` dispatch referenced the cfg-gated `compose_screen` module UNGATED from the bin — a posture that builds whenever `latent_retrieval` is on WITHOUT `compose_screen` (the bin's own required-features admit exactly that; the default-posture gates never saw it because the bin target is silently skipped when `latent_retrieval` is off — the P43 class). Measured at HEAD (Phase 2's landing): the release feature set build = **2 E0433 errors**; this landing gates both dispatches (report + evidence) under `#[cfg(feature = "compose_screen")]` (the without-feature path already exits 2 at the refusal block) — the release set compiles clean again, and the bin-without-feature posture refuses by name (exit 2, both verbs).

## Tests

37 lib (`compose_screen`) + 18 gates (`compose_screen_gates` — 11 existing + 7 new T3 rows) green at the gate posture; 4125 default lib green; 47 traj_store + 23 score_bench::report green at all-features. Clippy clean for every file this landing touches, at the gate posture AND default AND all-features. Pre-existing residues at HEAD, disclosed not fixed (they pre-date this lane): `kernel_opt/corpus/tests.rs::batch480_rules_landed_and_parse` 133/100 lines (clippy, fires at default + all-features — the batch-480 lane's), `score_bench::generations::freeze_status_holes_are_loud{,_v3}` (filed + claimed same session as issue 273 — CLOSED in this session's follow-up commit `d67ee8e29`), the fmt gate's `FORMATTED-RECORD` tripwire on `domains/sec/fixtures/b474_sec_fixtures.rs` (verified firing at HEAD's stash-clean tree — the batch-474 entry-dirty class; the gate's own remedy names the restore-from-git-history half, not this lane's to execute), and `batch470_simd_div255_goat_cells` (all-features lib — the batch-470 lane's load-sensitive timing cell, verified stash-clean).

Grade line of record: katgpt-rs `.research/705` carries the sibling grade-line commit citing this landing's refine hash (the Issue-798 law) — G4 FAIL + demote recorded there.

Session: zed-453-compose@m3, epoch 1797051840.
