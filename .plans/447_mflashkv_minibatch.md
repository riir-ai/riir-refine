# Plan 447 — the MFlashKV rust_perf mini-batch — ordering-read-then-fenced-ring lead + 2 suggestion-only rules + 5 faces

**Repos:** [riir-refine]
**Status:** STAGED — plan-first per the batch law (created BEFORE any corpus edit, 2026-12-07); verdict YES B− (Research 481, verdict gate session `7f7e80ee-27c5-4d41-acec-9d65a0e9f5fd` AGREE round 1, closing round 2 with four edits folded); execution is the next session. Yield target: 3 rules + 5 count-neutral faces.

Unclaimed — the executing lane adds its own lease line under the Status line and pushes before any corpus edit.

## Why

MiniMax-AI/MFlashKV @ `d9abc9d4d152347b2ddcc4bfca6352596f69c326` (MIT) — GPU-initiated NVMe-over-RDMA transport for sparse-attention KV serving. NOT KV compression (name-mislead; grep `nvme-over-rdma` / `gpu-initiated-storage`). Full verdict, dedup ledger and lane mapping: Research 481.

## Tasks

- [ ] T0 re-clone at the pin (shallow, `.raw/mflashkv447`), verify HEAD == `d9abc9d4…` or re-pin with the drift recorded; every Research-481 quote byte-verified (`src/cuda/rdma.cuh` publish_nvme_sq + the unsignaled-WQE comment); clone REMOVED at close
- [ ] T1 dedup re-verification at landing HEAD, 3+ vocabularies per candidate (`doorbell`/`ring`/`publish`, `fence`/`ordering`/`barrier`, `io_link`/`linked-sqe`/`chain`; `pin`/`headroom`/`lru`; `warm`/`preload`/`prefetch`/`seed`); the Research-481 ledger rows (gpu_124, gpu_82, gpu_138, gpu_14, entries_05, entries_119) re-read, one line each on why they don't kill
- [ ] T2 `ordering-read-then-fenced-ring` (lead): buggy arm = submit → await → ring (two round trips); fixed arm = payload writes → value-unused ordering read into private scratch → fenced ring in ONE chain (Rust shape io_uring `IOSQE_IO_LINK`); the two-regime clause in-rule (visibility-only → chain+fence; value-dependent → await)
- [ ] T3 **pre-registered demotion test for T2**: G2 axis = completions per publish (1 chain + 1 completion vs 2 round trips) on the model harness; if the harness cannot distinguish the arms with the dependency check deliberately broken → DEMOTE to NotBenchable-by-domain (recorded, not hidden); optional real io_uring linked-vs-unlinked cell on a Linux rig via `agent-mail rig run --est`; the upstream 3.4× is never our own G2
- [ ] T4 `exact-lru-headroom-no-pins` (suggestion-only): reserved capacity headroom + exact recency order protects in-flight/planned entries, replacing per-slot pin bookkeeping
- [ ] T5 `warm-cache-from-selection-union` (suggestion-only, REGIME form): seed a cold cache at a session handoff from the union of blocks the last N tokens selected, N scaled to the preload budget; upstream 512-token / 512-MiB / 84%/49%/18% figures are decision content only, never the trigger
- [ ] T6 faces (count-neutral): completion-collapse → gpu_62; contiguous-write coalescing → `copy-plan-coalesces-contiguous-regions` (B463); generation-bump lazy invalidation → `generation-token-invalidates-stale-async-results` (B462) + `generation-counter-stale-timer-invalidation` (entries_56); reject-before-post feasibility → admission-before-work genus; device-side graph params → `cuda-graph-scalar-via-device-pointer`
- [ ] T7 fixtures standalone-compiled AND executed pre-entry (debug AND -O); ORIGINAL std-only reproductions — never MFlashKV source, never DOCA/NVMe MMIO
- [ ] T8 standing gates at an isolated CARGO_TARGET_DIR: domain lib tests + clippy −D ×3 + retrieval floors both lanes + fmt on touched files + pins_manifest --write + the count web one-landing
- [ ] T9 docs + queue one-landing: Research 481 → RECORD (batch-landed), snapshot LANDING row + this plan box closed + lease folded; `.raw` cleaned
- [ ] T10 commit + push on develop; teardown (CARGO_TARGET_DIR removed) rides the same completion act

## Out of scope (owned elsewhere)

- riir-infer Plan 623 RC/WRITE signalled-WR re-check — that lane files the issue in riir-infer (gated on RDMA hardware time); never edited from here.

## Provenance

- Source pin + quotes: Research 481. Verdict gate session `7f7e80ee-27c5-4d41-acec-9d65a0e9f5fd`.
