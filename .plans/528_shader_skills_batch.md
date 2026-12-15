# Plan 528 — shader-skills batch (nominal Batch 532)
**Status:** T0 verification in progress — T4.1 and T4.2 verified, corpus mining remains open (verdict gate AGREE session `d13676fe-d47d-4c6e-b4f6-0f455398cf24` r2; claim re-derives numbering at claim time — the push the arbiter). Research: riir-refine `.research/528_shader_skills_distill.md`. Sources: gokayfem/shader-skills @ `6b5b79a6` + gokayfem/glsl-studies @ `fbd8580b`, both MIT.
**Claimed:** codex-528-t0@m3, 1797328878, expires 2026-12-17T10:01:18Z
**Scope:** T0 only. No batch number allocated.
**Lease closed:** codex-map@m3, 1797319526, was expires 2026-12-17T07:25:26Z. T4.1 and T4.2 only. Routed remaining mining to boss@amo (01a27898-3e97).

## Phase 0 — T0 re-verification

- [ ] T0.1 Re-clone both repos at the pinned shas into `.raw/`; record any drift vs this verdict (shader-skills is release-tagged and fast-moving — the pin is load-bearing)
- [ ] T0.2 Re-verify every quoted line at the pins: glsl-studies prompt.md learnings + host table + pass-sharing + temporal gates + GPU-timer discipline; shader-skills performance-audit CPU table + vegetation-performance + streaming + checker SHADER_RULES + depth_pyramid.rs doc; mark per-row verified/not
- [ ] T0.3 Coverage gate BEFORE any authoring: read the unread residue (worlds/dive source main.js + shaders.js, the checker's bundler half, evals/, streaming.md fully) — any new candidate found joins the ranked table with its own grade; nothing lands unread

## Phase 1 — dedup closure (gates the authoring)

- [ ] T1.1 S2 narrow re-grep: readback/fence/frames-in-flight vs gpu_23 (wait-before-first-read), gpu_60 (deadline-poll), gpu_146 (mapped-staging) — record commands + reads; S2 lands ONLY if the readback-ring axis is unowned, else face-or-drop
- [ ] T1.2 S6 narrow re-grep: extraction/heapify/tie-order vs entries_120 + the extraction kin — record commands + reads; same gate
- [ ] T1.3 S1 false-friend documentation: in-rule cite BOTH `reverse-scan-via-double-flip` (kernel_opt cumsum idiom) and entries_gpu_02 `identical-uniforms-share-single-slot` (uniform write-order exemption) as named non-coverage neighbors

## Phase 2 — authoring

- [ ] T2.1 S1 fixture gate FIRST: the Rust fixture reproduces ALL THREE behaviors (backward search per read; last-update-wins replace-in-place; previous-frame preserved) and the rule lands only on OUR validator's ns/iter + alloc numbers — a fixture that only shows HashMap-beats-linear-scan DEMOTES S1 to a face in the same landing
- [ ] T2.2 Author S1 (rust_perf, B+ lead) + S3 (shader_perf, B−) + S8 (shader_perf numerics annotations, 1–2 max, sine-hash lead) + S9 adjudication (face-or-rule vs entries_06)
- [ ] T2.3 Author S2/S4/S5 (kernel_opt GPU-host + measurement) + S6/S7 (rust_perf io/layout) — each gated on its Phase-1 dedup closure; S5 face-or-rule vs `exact-pot-hiz-single-dispatch-lds-cascade` decided with both-direction cites
- [ ] T2.4 Every fix-shaped row carries its upstream-state line (all rows `UPSTREAM: present-by-construction` — their own landed decisions; outbound-PR lane empty)

## Phase 3 — fixtures + gates

- [ ] T3.1 Fixtures `b532_perf` standalone-compiled AND executed at debug AND -O (the gate catches authoring defects pre-entry)
- [ ] T3.2 Gates: corpus lib, clippy -D ×3 postures, fmt (bare rustfmt per touched file), pins_manifest --write (counts move), retrieval floors HELD check; score-bench/freeze NOT owed (zero clippy_lints delta — the standing convention)
- [ ] T3.3 Count web ONE-LANDING: shader_perf 23→+n, kernel_opt +n, rust_perf +n across AGENTS head, README, .docs/11_domains/{shader_perf,kernel_opt,rust_perf}.md, health_views, router witness, category tables, the G1 census re-emit

## Phase 4 — skill + pointer artifacts (ride the batch landing or land at the verdict commit if Phase 2 slips)

- [x] T4.1 katgpt-rs `2b2229774` (7,219 bytes, YAML and skill size gate passed). Fleet skill `shader-art` (katgpt-rs/.agents/skills/shader-art/SKILL.md): transcribed procedure + checker gate + proof workflow; trigger limited to GLSL/SkSL fragment authoring + checking; WGSL conceptual carry-over only; description one line colon-free; YAML safe_load verified; fleet skill gates (80 KB ceiling) pass
- [x] T4.2 riir-ai `8d7bf4571` fframes-video §Shaders pointer line — separate commit in riir-ai, hash recorded in the queue row
- [ ] T4.3 Research note 528 status updated (DISTILLED → MINED at landing); queue row updated with the landing line

## Phase 5 — close

- [ ] T5.1 Commit+push by name (never -A); dual_allocation re-run after final rebase before push
- [ ] T5.2 Teardown: `.raw/` clones + /tmp fixtures removed in the same commit; df -h / in the landing row
