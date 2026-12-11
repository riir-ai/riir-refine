# Plan 468 — forge v0.2.0 corpus batch (Research 501 — the re-distill's four candidates)

**Status:** LANDED 2026-12-11 — Batch 489 (claude-code-b489@amo): rust_perf 597 → 599 (R1 + R2, entries_149) + sec 133 → 135 (R3 + R4, entries_04) + 3 count-neutral sec faces; all four candidates survived (R3's fold gate adjudicated NOT FIRED); 5 window pool rows filed in Research 501's landing row (unclaimed)
**Lease closed:** claude-code-b489@amo, 1797004585, was expires 2026-12-13T15:56:25Z — discharged by Batch 489

Owner ask: re-distill https://github.com/0xtlt/forge (Research 501; prior verdict 2026-12-06 MARGINAL C+ / build-lane intel HIGH; v0.2.0 re-grade at `dd88c427`). Verdict: **YES B− corpus** (rust_perf build-scheduling ×2 + sec build-tool-hygiene ×2), yield 2–3 + 3 face rows; adoption lane CLOSED-NEGATIVE STANDS (sprint!363 pilot — no lane work here). Verdict gate `2968a6a5-e043-4b29-ae74-34e496310557` round 1 AGREE — its three conditions are folded into T0/T2/T4 below.

- [x] T0 — full-depth re-clone at the LIVE tip (`git clone https://github.com/0xtlt/forge.git .raw/forge`; ⭐ gate condition 2: NOT shallow — the 2026-12-06..10 window between the prior pin `ea9b8a3c` and Research 501's visible window was NOT read; re-check each candidate's code still present at the new pin; anything NEW found in the window files as its OWN row, never a quiet merge into this batch). Record: full sha + license + the pin-vs-tip drift.
- [x] T0b — re-read Research 501 + re-verify every quote at the fresh pin (the four candidates + three faces; Research 501's quotes are dated to `dd88c427`).
- [x] T1 — dedup re-verification at landing HEAD, 3+ vocabularies per candidate, rust_perf + kernel_opt + sec (the Research-501 greps are dated; the corpus moves daily). Mandatory in-rule adjudications: `prefault-admission-keyed-to-ram-headroom` (entries_05 — single-job sizing vs THIS's concurrency falloff, compose both directions) + `caller-exclusive-lock-asserted-never-taken` (entries_96 — cited) + B483/B415/B414 (the write-mechanics owners — cite, never re-own) + `probe-unknown-tri-state` (B422 — the S3 face cites it).
- [x] T2 — author rust_perf rules (entries_NN next number, re-derive at claim HEAD):
  - [x] R1 `scheduler-memory-gate-smooth-falloff-above-critical-floor` (B, concurrency/build-scheduling, suggestion-only NotBenchable-by-domain). ⭐ gate condition 3: the fixture prices the ADMISSION DECISION ONLY — cliff vs falloff admission counts at fixed memory levels, the `active_jobs == 0` forward-progress admit, the 3 s claim anti-starvation — forge's mem-state.tsv/flock cross-process plumbing stays OUT. Regime: build schedulers / job pools admitting concurrent heavy jobs under a memory budget. Anti-regime: single-job sizing (entries_05's axis); unlimited-memory schedulers.
  - [x] R2 `power-source-build-budget-machine-shared` (B−, suggestion-only NotBenchable-by-domain) — carried pool row (a); the power-source-axis admission law (battery → half P-cores + QoS utility; machine-shared budget). Fixture = the mode table as a pure decision fn.
- [x] T3 — author sec rules (suggest-only InputValidation):
  - [x] R3 `shared-scheduler-state-files-private-heal-existing` (B− WITH FOLD-TO-FACE GATE — ⭐ gate condition 1: the rule states the cross-account flock-DoS + the heal step as its OWN fixture or it FOLDS to a face on B483 `load-path-per-component-trust-walk`; the 0600-temp+rename/O_NOFOLLOW write mechanics are cited to B483/B415/B414, never re-owned). Fixture: mode-at-creation arms + the heal-existing-permissive-dir arm + the foreign-flock starvation arm; a fixture that cannot carry all three folds the rule.
  - [x] R4 `userns-gid0-identity-map-trust` (B−) — trust gid 0 only under an identity `/proc/self/gid_map`; fixture arms: identity map trusts, non-identity map refuses, absent/unreadable gid_map fails closed, nested-namespace conflation demonstrated.
- [x] T4 — face rows (count-neutral, same commit): S3-probe-2xx → positive-instance cite on `probe-unknown-tri-state` (B422); store verify-on-read → second-instance cite on B483 cache-hit rule; backend-plugin trust → second-instance cite on B483 load-trust rule (rides R3's context_notes if it survives as a rule).
- [x] T5 — fixtures standalone-compiled AND executed BEFORE entry (debug AND -O; the four-arm discipline; original syntheses, never source-pasted).
- [x] T6 — standing gates: domain lib tests at postures + clippy `-D` ×3 + retrieval floors BOTH lanes + fmt + `pins_manifest --write` (same-commit) + count web one-landing.
- [x] T7 — Research 501 → LANDED status + queue-snapshot LANDING row + batch number RE-DERIVED at landing HEAD from the score_history tail.
- [x] T8 — ONE commit `feat: batch <N>` + push + teardown (`.raw/forge` + isolated CARGO_TARGET_DIR removed same session).
- [-] NOT owed (deferred by design, re-checked at landing — no rust_perf proposer moved, zero clippy_lints delta): GOAT cells (all four candidates suggestion-only NotBenchable-by-domain — asserted); score-bench/freeze (zero clippy_lints delta, asserted); release-set binary rebuild (corpus-only suggestion delta unless rust_perf proposers move, re-check at landing); adoption-lane work (sprint!363 closed-negative — out of scope).

Claim lease: 48 h from the claim row; a foreign pushed claim naming plan 468 / the forge batch supersedes on fetch. NOTHING INVENTED — every quote re-verified at the fresh pin at T0b.

## Landing (Batch 489, 2026-12-11, claude-code-b489@amo)

- T0: full-depth clone, tip `dd88c427` == pin (zero drift), MIT OR Apache-2.0; 496-commit window read — 5 own pool rows (w1–w5) in Research 501's landing row, none merged here.
- T1: dedup clean for all four; T1 added two cousins Research 501 did not name — rust_perf entries_119 `memory-headroom-cgroup-honest-not-host-counter` (R1/R2 compose) and sec `secret-file-create-without-0600` (R3 compose, the confidentiality twin).
- T3 R3 fold gate (condition 1): NOT FIRED — all three arms stand in `b489_sec_fixtures.rs` (the foreign-flock arm takes a real flock through a read-only fd).
- T5: `b489_perf` 8/8 + `b489_sec` 8/8 at debug AND -O, zero warnings.
- T6/T7/T8: gate results + the commit hash in the Batch 489 commit body; `.raw/forge` + `/tmp/b489-target` removed same session.
