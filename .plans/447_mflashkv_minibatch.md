# Plan 447 — the MFlashKV rust_perf mini-batch — ordering-read-then-fenced-ring lead + 2 suggestion-only rules + 5 faces

**Repos:** [riir-refine]
**Status:** LANDED 2026-12-08 — plan-first per the batch law (created BEFORE any corpus edit, 2026-12-07); verdict YES B− (Research 481, verdict gate session `7f7e80ee-27c5-4d41-acec-9d65a0e9f5fd` AGREE round 1, closing round 2 with four edits folded); executed as **Batch 468** (entries_136, rust_perf 555 → 558 — 1 benchable + 2 suggestion-only, 5 count-neutral faces; commit `head` of this landing). Yield delivered: 3 rules + 5 faces.
**Lease closed:** zed-f3558ff7@m3, 1796664576, expires 2026-12-09T17:29:36Z (claim record: zed-f3558ff7@m3, epoch 1796664576, was expires 2026-12-09T17:29:36+00:00)

## Why

MiniMax-AI/MFlashKV @ `d9abc9d4d152347b2ddcc4bfca6352596f69c326` (MIT) — GPU-initiated NVMe-over-RDMA transport for sparse-attention KV serving. NOT KV compression (name-mislead; grep `nvme-over-rdma` / `gpu-initiated-storage`). Full verdict, dedup ledger and lane mapping: Research 481.

## Tasks

- [x] T0 re-clone at the pin (shallow, `.raw/mflashkv447`), verify HEAD == `d9abc9d4…` — EXACT, no drift, no re-pin; every Research-481 code quote byte-verified (`src/cuda/rdma.cuh` publish_nvme_sq :155-173 + the unsignaled-WQE comment :48-49); the paper quotes (R2/R3) byte-verified via pdftotext of the IN-REPO PDF (sha256 294c3d5a… — the quote authority); clone REMOVED at close
- [x] T1 dedup re-verification at landing HEAD, 3+ vocabularies per candidate — CLEAN, compose cites in-rule; the Research-481 ledger rows (gpu_124, gpu_82, gpu_138, gpu_14, entries_05, entries_119) re-read, one line each in R1's notes
- [x] T2 `ordering-read-then-fenced-ring` (lead): buggy arm = submit → await → ring (two round trips); fixed arm = payload writes → value-unused ordering read into private scratch → fenced ring in ONE chain (Rust shape io_uring `IOSQE_IO_LINK`); the two-regime clause in-rule (visibility-only → chain+fence; value-dependent → await)
- [x] T3 **pre-registered demotion test for T2** EXECUTED, NOT fired: the model harness distinguishes the arms on the completions axis (1 vs 2 completions at every payload count, f468_r1e) AND the fence tamper on the hazard axis; the deliberately-blind waits-only control cannot see the fence — the hazard axis is load-bearing; **G2 the validator cell: ParetoDominant 4/0/0 TWO-RUN stable (1.69-1.87× at 256/1024/4096/16384, allocs 0→0)**; the G0 absent-work save recorded (the first harness folded to a closed form at -O — the poll spin black_boxed per iteration); the real io_uring Linux cell stays OPTIONAL (not owed — the count axis is the pinned axis); the upstream 3.4× never our own G2
- [x] T4 `exact-lru-headroom-no-pins` (suggestion-only)
- [x] T5 `warm-cache-from-selection-union` (suggestion-only, REGIME form)
- [x] T6 faces (count-neutral, in-notes on their OWNERS): completion-collapse → gpu_62; contiguous-write coalescing → `copy-plan-coalesces-contiguous-regions` (B463); generation-bump lazy invalidation → `generation-token-invalidates-stale-async-results` (B462) + `generation-counter-stale-timer-invalidation` (entries_56); reject-before-post feasibility → the entries_99/B274 admission-before-work genus; device-side graph params → `cuda-graph-scalar-via-device-pointer`
- [x] T7 fixtures standalone-compiled AND executed pre-entry (debug AND -O — 13/13 zero warnings; the gate caught no arm defects this batch, one authoring defect caught on review before compile: the tamper arms' panic pattern + the R3 salience correlation were rewritten pre-compile)
- [x] T8 standing gates at the isolated CARGO_TARGET_DIR (/tmp/plan447): domain lib tests default/rust_perf 4095/0 + rust_perf_bench 4127/0 + no-default 1089/0; clippy −D ×3 clean (12 doc_markdown mechanicals via the rulewright's own fix lane); retrieval floors HELD (precision gate + the priced synth floor re-measured BLENDED 1875 spans top-1 97.9% — no re-pin); fmt gate PASSED; pins_manifest --write AGREE (558/162/396); the count web one-landing (tests_02 ×3, tests_04 ×1 + tests_05 ×4, kernel witness, health_views ×2, README, AGENTS, .docs)
- [x] T9 docs + queue one-landing: Research 481 → RECORD, snapshot LANDING row + this plan box closed + lease folded; `.raw` cleaned
- [x] T10 commit + push on develop; teardown (CARGO_TARGET_DIR removed) rides the same completion act

## Out of scope (owned elsewhere)

- riir-infer Plan 623 RC/WRITE signalled-WR re-check — that lane files the issue in riir-infer (gated on RDMA hardware time); never edited from here.

## Provenance

- Source pin + quotes: Research 481. Verdict gate session `7f7e80ee-27c5-4d41-acec-9d65a0e9f5fd`.
