# Plan 437 — Batch 450: glsl-studies → shader_perf transcription batch

**Status:** `[ ]` — claimed zed-m3-glslstudies-distill, epoch 1796330000, expires 2026-12-05T17:00Z
- [ ] T0: re-clone `.raw/glsl-studies` at the Research 470 pin `eedc89ba` (or re-pin if moved); re-verify EVERY quote per-row at the tree — `prompt.md` is vintaged ("39 active studies" vs 454), per-row verification binds
- [ ] T0b: unread residue — `materials/lib/17_coiling.glsl` (Bezier AABB bound), `sculpt/lib/13_coral.glsl` (center-first + distance-only helpers), fur/fibre/terrain collection READMEs, review sheets
- [ ] T1: dedup re-verification at live HEAD (Research 470's greps re-run; the rust_perf pow rule read in full for the adjudication text)
- [ ] T2: extend `ShaderFamily` — add `Numerics` (precision/NaN) + `Raymarch` (SDF/march decision content); scanner stubs where the shape is textual, corpus-only entries otherwise (the `invariant-recompute-to-varying` precedent)
- [ ] T3: author entries — R1 `pow-negative-undefined-nan-guard` (lead) · R2 `fragment-local-array-spill-top-k-recompute` (co-lead, kernel_opt spill kin cited in-rule both directions) · R3 `exact-lower-bound-prune-includes-blend-radius` (runner-up-tracking anti-regime in-rule) · R4 `squared-distance-compare-sign-guard` · R5 `volume-march-analytical-span-bound` (+ transmittance-early-exit companion clause) · R6 `distance-only-query-split-from-attribute-path` · R8 as 1–2 annotations; R7 face-or-rule decided at T1
- [ ] T4: fixtures — ORIGINAL WGSL reproductions, four-arm discipline (buggy/fixed/all-safe/tampered); the pow-NaN arm must demonstrate the NaN (not a tolerance); executed debug AND release before entry
- [ ] T5: gates — lib tests + clippy −D at default/no-default/shader_perf postures; retrieval floors HELD no re-pin; fmt gate
- [ ] T6: count pins one-landing — pins_manifest `--write` + AGENTS §Role + README domain table + .docs/11_domains shader_perf head + health_views
- [ ] T7: Research 470 is the verdict record (already landed); queue snapshot line cites Plan 437
- [ ] T8: landing + teardown (`.raw/glsl-studies` removed at close)
