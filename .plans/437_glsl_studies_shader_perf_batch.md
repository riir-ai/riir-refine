# Plan 437 — Batch 450: glsl-studies → shader_perf transcription batch

**Status:** `[ ]` — claimed zed-m3-glslstudies-distill, epoch 1796330000, expires 2026-12-05T17:00Z; **R1 SLICE LANDED 2026-12-03** (f72f6a4a0: rule + Numerics family + the embedded-.rs lane reach + 8 adjudicated negative-control rows; fired at home on seal-render bevy_canvas_fire.rs:872 — the fix branch `fix/fire-pow-negative-base` @ 91dfc92 in seal-render, 536 tests green; sprint!315 carries the receipts + the follow-up pool)
- [x] T0: re-clone `.raw/glsl-studies` at the Research 470 pin `eedc89ba` (or re-pin if moved); re-verify EVERY quote per-row at the tree — `prompt.md` is vintaged ("39 active studies" vs 454), per-row verification binds (DONE at the verdict session: all load-bearing quotes verified; the transmittance <0.02 literal NOT found at tip — the volumeSpan empty-span skip is the verified form, carried into R5's notes)
- [ ] T0b: unread residue — `materials/lib/17_coiling.glsl` (Bezier AABB bound), `sculpt/lib/13_coral.glsl` (center-first + distance-only helpers), fur/fibre/terrain collection READMEs, review sheets
- [ ] T1: dedup re-verification at live HEAD (Research 470's greps re-run; the rust_perf pow rule read in full for the adjudication text — DONE for R1 at the verdict session: rust_perf owns the perf half, correctness axis distinct)
- [x] T2 (Numerics half): extend `ShaderFamily` — `Numerics` added (f72f6a4a0); `Raymarch` still owed for R3/R5/R6
- [x] T3 (R1): `pow-square-undefined-negative-base` LANDED f72f6a4a0 — lead verified end-to-end: fires on seal-render bevy_canvas_fire.rs:872 (the vfx-tornado twistedCylinder port), the exact-square fix applied on the seal-render branch, 8 negative-control adjudication rows over the riir-shader port corpus (3 REAL NaN + 1 MARGINAL + 3 SAFE + 1 LIKELY-IN-RANGE), tornado.wgsl:61 recorded UNREACHED (helper-only file, the render-stage gate does not walk it). R2–R8 remain.
- [x] T4 (R1): fixtures — BUGGY_POW/FIXED_POW four-arm pairs + shape-bounds arms (guarded/vec-exp/literal/Rust-pow silent), executed in the gates suite (12/12)
- [x] T5 (R1): gates — shader_perf lib 30/30 + gates 12/12 + default lib 4059/0 + clippy -D clean (shader_perf lib/tests/all-targets) + fmt + pins_manifest (shader_perf_rules 9)
- [x] T6 (R1): count pins one-landing — pins_manifest --write + AGENTS §shader_perf + README domain table + .docs/11_domains/shader_perf.md Batch-450 section
- [ ] T6 (R2–R8): count pins ride the remaining rules' landing
- [ ] T7: Research 470 is the verdict record (landed 953222a3e); queue snapshot line cites Plan 437 — the R1 landing row rides the next snapshot delta
- [ ] T8: landing + teardown (`.raw/glsl-studies` removed at close — DONE at the verdict session)
