# Plan 376 — Batch 362: the ANE conversion/host-placement family (liquidcodec-ane + beshkenadze corroboration)

**Status:** OPEN — REDIRECTED 2026-11-14 (owner call): the six candidates are LANDED as the SEED of the new `ane` retrieval domain (Plan 377, `src/domains/ane/` — suggestion-only, in-corpus fixture arms, pins manifest 6); this plan's REMAINING scope is the measured-cell hardening — the regime conditions in the landed seed cite source quotes; Plan 633's cells (riir-infer) harden them into OUR measurements, and those cells ride back into the domain corpus as fixture/regime updates under THIS plan (not a kernel_opt batch — the domain home moved). Filed 2026-11-14 from Research 409 (verdict YES B− / lane-intel HIGH).


> **CHECKBOX FOLD 2026-12-12 (zed-f7fe10d0@amo, the hygiene lane): the open boxes below are DEAD bookkeeping — REDIRECTED 2026-11-14 (owner call): the six candidates landed as the ane domain seed (Plan 377); this ladder's T0-T10 shapes were consumed by the ane domain's own landing gates. Folded per the landed-plan hygiene class; the boxes stay as the original authoring record, never re-ticked (the landing commit is the arbiter, not checkbox state). Session: zed-f7fe10d0@amo, epoch 1797110284.**
**Lease closed:** zed-i376-hardening@amo, 1797022403, was expires 2026-12-13T21:00:00+00:00 — the live scope (measured-cell hardening) LANDED same session (riir-refine `c0bfab75` + `5cdc9241`; the riir-infer P4.2 tick `112ac3be`); discharged per the landed-batch-lease class
**Redirect fold 2026-12-08 (amo idle lane):** the authoring checkboxes T0–T10 below are the PRE-redirect batch-execution plan — superseded by the Plan-377 seed landing (the six rules landed there with in-corpus fixture arms + the pins manifest; Research 409 flipped DISTILLED→LANDED via that landing). They stay unticked as disclosed redirect residue — no re-execution implied, and the T2–T6 fixture specs below are NOT the landed fixtures (Plan 377's own arms are). The live scope is ONLY the measured-cell hardening lane named above (rides riir-infer Plan 633's cells, under this plan's home).
**Live scope EXECUTED 2026-12-11 (zed-i376-hardening@amo, claim 1797022403, riir-refine `c0bfab75` + fmt-row `5cdc9241`; the riir-infer P4.2 tick `112ac3be`):** the hardening lane is DONE — six count-neutral measured-regime/face updates rode the seed + the prediction-gap rule from riir-infer bench 1220 (placement census + plan-cache 135x + additive co-residency → R3; the p8 parity FAIL third-instance + per-clip worst-case + fp16-tier + CPU int8-negative → R6; T5 sequential cadence → R1; split-posture parity + y_sequence artifact law → R5; Posture-B tier-collapse refuted → prediction-gap). Gates: lib 4167 pass + clippy -D clean at the ane posture, default-posture retrieval 30/30 (222.9 s), pins manifest green, score-bench appended heal_rate 0.9643 UNCHANGED, fmt gate green after the b489 born-clean row. The lease is discharged; remaining plan boxes stay disclosed redirect residue.

## Pre-batch gates

- [-] T0 — dedup re-verification at batch time (the verdict's greps re-run against the live corpus; R1–R6 re-checked for new owners landed since 2026-11-14).
- [-] T1 — source re-pin: re-clone `shershah1024/liquidcodec-ane` (or fetch the pinned raw files) at `177f90246605f60d10df0372396acc3f5222d597`; re-verify every quote used in an entry (the young-repo drift law); re-read the two UNREAD files (`convert/export_tail.py`, `examples/swift/main.swift`) if R4/R5 entries need them.

## Entry authoring (each: decision content + regime conditions + fixture + falsification arm, the 4-arm discipline)

- [-] T2 — R1 `ane-fixed-window-mask-stateless-streaming` (the B+ lead): kinship cites `pad-tail-to-fixed-tile` (gpu_08) in-rule; fixture = a Rust streaming host choosing window-vs-state by the receptive-field bound, with the designed negative-control arm (chunks without left context MUST fail the equivalence check).
- [-] T3 — R2 `ane-fp16-norm-pow2-prescale-overflow`: fixture = fp16 norm overflow vs the pow2-prescale form (residual ~2,300 → x² overflow → prescale caps scaled max at 32); kinship cites the B242/hi-lo prescale family (subnormal-floor pole) both directions.
- [-] T4 — R3 `ane-compute-plan-pin-cpu-and-neural-engine`: fixture = the `.all`-vs-`cpuAndNeuralEngine` placement decision (host config enum; the measured GPU-trap quote in-rule).
- [-] T5 — R4 `ane-graph-restructure-for-ane-lowering`: fixture = fold-projections + linear-as-1×1-conv graph construction; the int4 386/464 fallback row as the regime negative.
- [-] T6 — R5 `ane-precision-dsp-stays-cpu-fp32` + R6 `ane-weight-palette-depth-retention-gate`: author or fold — R5 may fold as a face onto R4's host (the CPU-tail placement decision) if the standalone fix-space reads thin at authoring time; R6 carries the FluidAudio-6-bit discrepancy as its regime condition IN-rule.
- [-] T7 — all suggestion-only, all `NotBenchable`/`bench_spec: None` annotations per the dial9 split; NO exit-code or perf claims.

## Standing gates + landing

- [-] T8 — fixtures standalone-compiled AND executed pre-entry (`corpus/fixtures/b3XX_fixtures.rs` convention); retrieval floors checked both lanes; `cargo refine --score-bench` after landing.
- [-] T9 — count pins via `scripts/pins_manifest.py --write` ONLY with the corpus change in the same commit (never run-to-pass).
- [-] T10 — records: Research 409 status flipped DISTILLED→LANDED (or the honest per-rule outcome); queue snapshot line finalized; riir-infer Plan 633 P4.2 ticked when fixtures cite the measured cells; commit+push `feat:` on develop.
