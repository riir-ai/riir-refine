# 605 — VROOOM transcription batch (google/vrooom @ db9548db — software Vulkan ICD in Rust)

**Status:** LANDED — Batch 616: `entries_213` x4, sec `entries_22` x2, 2 faces. R3 falsified, R5 two-regime (`.benchmarks/191`). Outcomes in Research 610.
**Lease closed:** zed-25@amo, 1798237082, was expires 2026-12-27T10:18:02Z — closed by the landing
**Source record:** `.research/610_vrooom_distill.md` (verdict YES B−; verdict gate session `90442c11-55fc-4478-b4fe-77d171567560` r1 REVISE → r2 AGREE)

## Goal

Land the vrooom transcription batch: 3–4 rust_perf/sec rules + 4–6 count-neutral faces after falsification, per Research 610's ranked pool (R1–R8) and the pre-registered face-or-rule outcomes. Zero GPU throughout.

## Tasks

- [x] T0 re-clone `.raw/vrooom` at pin `db9548db076f708a0cb09bc349f0b3b90cd22b89` (record `git rev-parse HEAD` == pin; tip-move check; re-verify EVERY Research-610 quote byte-exact at the anchor file:line before any corpus edit) + T0b unread residue pass (`jit/compiler/*` bodies, `icd/graphics/`, `spirv/ir.rs`, `tex/texture/` — grade any new atom found, fold into the pool or record as caveats)
- [x] T1 dedup re-verification at landing HEAD (3+ vocabularies per candidate over rust_perf + sec corpora; the Research-610 dedup lines re-run, hits read and ruled in-row; dedup-at-mining binds)
- [x] T2 authoring `entries_17X.rs` (rust_perf: R1 magazine pool, R2 condvar Dekker, R5 direct-threaded replay [face-or-rule per the pre-registered falsifier], R6 nan-precise minmax [face-or-thin], R7 watertight slab [drop-or-keep]) + sec (R3 fini_array/dlclose, R4 memfd seal verify) + the 6 faces on their OWNERS (F1 pinned-isa → ane + entries_127; F2 capability-split → gpu_194; F3 snapshot-isolation → gpu_162; F4 stall-drain → entries_41/B474; F5 panic-isolation → sec entries_08; F6 bounded-decode → B328)
- [x] T3 fixtures `b6XX_fixtures.rs` standalone-compiled AND executed pre-entry (debug AND -O, zero warnings; original Rust fixtures, never pasted source; R5's fixture carries the falsifier cell: threaded-baked vs match jump-table vs hoist, sequential/periodic/LCG streams, 1K/100K/1M tokens, alloc axis)
- [x] T4 gates (default lib + rust_perf_bench + sec lib where touched; clippy −D all postures; fmt bare-per-file; retrieval floors both lanes)
- [x] T5 R5's bench_spec per the entries_05 dispatch model — **the falsifier verdict is binding**: tie vs the best incumbent ⇒ R5 becomes a FACE on `dispatch-handler-pair-hoist` and the batch closes faces-only MARGINAL C+ record (pre-registered); win ⇒ rule stays
- [x] T6 count pins one-landing (pins_manifest --write; AGENTS §Role + README + .docs/11_domains heads + health_views + the count web)
- [x] T7 research 610 status → LANDED + snapshot landing row + queue line; commit+push; teardown `.raw/vrooom` + scratch at the landing commit
- [x] T8 dual_allocation 0/0/0 pre-push; numbering gate run

## Pre-registered outcomes (from Research 610 + verdict r2)

- R5 falsifier: **tie vs best incumbent ⇒ face on `dispatch-handler-pair-hoist`**; win ⇒ rule. Predictable-stream Tie = regime condition, never failure. Bench on 4090/bmo (not m3), both arches.
- R6: face-or-thin vs gpu_166 `nan-preflight-preserves-propagation-parity` (instruction-selection axis vs algorithmic axis).
- R7: drop-or-keep at authoring (niche BVH-author consumer).
- R8: annotation only (drop-lean).
- GOAT: R5 GOAT-eligible ONLY if the cell wins against BOTH incumbents; all others suggestion-only NotBenchable, bench_spec None (the Batch-136 annotation class).

## Constraints

Fixtures ORIGINAL minimal reproductions (license hygiene). Sibling WIP untouched. One lane only — claim via the lease law (`claim_lease_check.py --item 605`) before the first corpus edit; the push is the arbiter.
