# Plan 446 — Batch 467 (nominal): the blit rust_perf batch — fixed-point gradient fill rule + prefix-sum-2d rider face
**Status:** LANDED 2026-12-08 — plan-first per the batch law (created BEFORE any corpus edit, 2026-12-07); verdict YES B− (Research 479, verdict gate session `1a0ce2bb-761c-46bb-b7b6-077cc691c338` AGREE round 2); executed as **Batch 469** (entries_137, rust_perf 558 → 559 — the lead BENCHABLE ParetoDominant 4/0/0 two-run + the streaming-sum RIDER FACE on entries_01). Yield delivered: 1 rule + 1 rider face.

**Repos:** [riir-refine]
**Lease closed:** zed-f3558ff7@m3, 1796668527, expires 2026-12-09T18:35:27Z (claim record: zed-f3558ff7@m3, epoch 1796668527, was expires 2026-12-09T18:35:27+00:00)

## Why

nicoburniske/blit @ `ac403cfde73fbcfedb279151d74ebdbdcedb7b9b` (MIT) — a UI framework whose CPU SIMD rasterizer carries the corpus's first UI-render/simd-raster family candidates. Full verdict + dedup record + prior-art map: Research 479. The downstream adoption track (sprint#376) is independent and does not gate this batch.

## Tasks

- [x] T0 re-clone blit at the pin (shallow, `.raw/blit467`), verify HEAD == `ac403cfd…` or re-pin with the drift recorded; every Research-479 quote byte-verified at the checkout; clone REMOVED at close
- [x] T1 dedup re-verification at landing HEAD, 3+ vocabularies per candidate — the round-1 lesson is load-bearing: the window-sum family's names are `prefix-sum` / `integral` / `box-filter` (NOT `box blur` / `sliding window`); gradient re-check adds `ramp`, `lerp`, `color.fill`; compose-not-merge is the pass/fail gate for the rider
- [x] T2 `fixed-point-increment-gradient-fill` (B, BENCHABLE lead): author the entry — buggy arm = per-pixel float lerp+round gradient fill; fixed arm = 12.20 fixed-point channel increments + a chunked (4-pixel) rounding pattern; **fixture header states the equivalence contract** (fast arm EXACT vs an integer reference re-implementing the ramp's documented rule — cite kernel_opt `fixed-point-parity-needs-reference-rounding`'s reference-rounding approach; slow-vs-fast divergence is the ≤ 1 LSB band, never claimed exact)
- [x] T3 `rolling-sum-windowed-mean` RIDER FACE on `prefix-sum-2d` (entries_01): count-neutral rider text carrying the mechanism diff (integral table vs streaming add-entering/subtract-leaving) + the regime (separable passes, small radius, no table); decide at authoring whether the streaming form earns its own rule — only if it BEATS the rider's own bar, per compose-not-merge
- [x] T4 GOAT cell for the lead: pre-registered bars + the falsifier named in-rule (e.g. the fixed arm must win or tie every gradient size; any loss = the rule dies, the negative recorded); --release; bench_preflight PROVENANCE line quoted
- [x] T5 fixtures standalone-compiled AND executed pre-entry (debug AND -O); ORIGINAL std-only reproductions — never blit source, never the fearless_simd dep (std SIMD spellings only)
- [x] T6 standing gates at an isolated CARGO_TARGET_DIR: domain lib tests at postures + clippy −D ×3 + retrieval floors BOTH lanes + fmt on touched files + pins_manifest --write + the count web one-landing
- [x] T7 family seed documentation: the UI-render/simd-raster family's founding rows named in the entry notes; the Research-479 follow-up pool (vello_cpu, Slint SoftwareRenderer, egui epaint, rxi cached-software-rendering, tiny-skia) carries the accumulation clause
- [x] T8 docs + queue updates one-landing: Research 479 → RECORD (batch-landed), snapshot LANDING row added + this plan box closed + lease folded, AGENTS/.docs prose counts re-derived; `.raw` cleaned
- [x] T9 commit + push on develop; teardown (CARGO_TARGET_DIR removed) rides the same completion act

## Provenance

- Source pin + caveats: Research 479 (0.1.0 single-maintainer — re-verify every quote at the batch T0).
- Related: mmorpg-remake Research 003 + mmorpg-sprints sprint#376 (the adoption track — independent).
- Verdict gate session `1a0ce2bb-761c-46bb-b7b6-077cc691c338` (REVISE → AGREE → closing confirm, 3 rounds).
