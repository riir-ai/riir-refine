# Plan 436: Batch 448 — ANE M2 Numerics Corpus Batch (123-code/Apple-Neural-Engine)

**Date:** 2026-12-02
**Research:** [riir-refine/.research/469_apple_neural_engine_m2_numerics_distill.md](../.research/469_apple_neural_engine_m2_numerics_distill.md) (+ companion katgpt-rs Research 703 / Plan 642 for the primitive half)
**Source:** 123-code/Apple-Neural-Engine @ `57c9eb1e9e865d3dc19ab8ca9a1124d202a1845e` (NO LICENSE — transcription-only, decision-content-only, original Rust fixtures mandatory, outbound-PR FAIL-CLOSED)
**Domain:** `ane` (fp16-numerics + validation families)
**Status:** CLAIMED — next idle refine-loop lane claims this slot; nominal **Batch 449** — re-derived at landing HEAD 2026-12-02: Batch 448 was TAKEN by the fast-decomp landing (zed-efe781a9@amo) in the filing window; prior landing Batch 448 `origin/develop`
**Claimed:** zed-m3-ane-b449, 1796211071, expires 2026-12-04T11:31Z

---

## Goal

Land the measured M2 ANE arithmetic as corpus decision content: the parity-reference law (chip model, never host IEEE), the generation-pinning law, the measured-activation-tables rule, the epilogue contract, and two count-neutral faces (cold-wake penalty → ane-prediction-gap; weight-stream throughput → ane-weight-palette-depth-retention-gate). All suggestion-only, all `NotBenchable-by-domain` (numerics/admission contracts — the Batch-136 annotation class), all with original Rust fixtures.

## Proof path (pre-registered — no corpus edit before this exists)

- **Fixtures:** `corpus/fixtures/b448_ane_numerics.rs` — original Rust reproductions of the M2 rule set on raw `u16` bits (no `half` dep): product (2^-16 grid, ties away, Ea+Eb < -16 drop, NaN own-sign, denormals kept), fixed-point accumulation (32-bit signed, sticky ±Inf at 2^15 units), output conversion (ties away, denormal outputs kept), epilogue (bias-as-lane−1 first, scale-after with zero→+0). Goldens = the PUBLISHED probe values (facts, not repo bytes): 4096+1024 ones → 5120; `[B,-B,1]×16` → 16 for B∈{1024,3000,4090} and 4 for B≥4096; 2048+1 → 2050; 2052+1 → 2054; bias 2e4-overflow example; gelu(0) = -0.000754.
- **Falsification arms (every rule, four-arm discipline):** a deliberately-wrong model variant — half-even rounding AND NaN→+Inf AND fp32-class accumulation — MUST fail the goldens; the all-safe stub passes; the tampered-verdict arm inverts one golden and must be caught by the fixture's own cross-check.
- **Standing gates:** every_fixture_parses (standalone debug AND -O), clippy −D on the fixture, retrieval floors HELD, pins_manifest `--write` one-landing (rust_perf/kernel_opt counts unchanged; ane +3/+4), kernel G1 census NOT owed (zero kernel_opt surface — asserted), score-bench/freeze NOT owed (zero clippy_lints delta — asserted).

## Phase 1 — Claim + re-verification

### Tasks

- [ ] **T1.1** Claim row in `.distill/001_mining_queue_snapshot.md` (lease 48 h, push before any corpus edit; a foreign pushed claim supersedes).
- [ ] **T1.2** Re-clone `.raw/apple-neural-engine` at the pin `57c9eb1e…`; `rev-parse` verify; if the tip moved, re-verify every quote slated for a note at the NEW pin (the two-pin diff discipline — B414 law).
- [ ] **T1.3** Dedup re-verification, both vocabularies, live corpus: `fixed-point|ties.away|accumulator` (ane + kernel_opt + rust_perf), `activation.*lut|table` (kernel_opt B189/B436), `bias.*scale.*epilogue`, `wake|idle` — confirm the Research-469 verdict rows still hold zero owners; read every hit, never filter.
- [ ] **T1.4** Face-or-rule decisions: R2 (generation-pinned) fold into R1 vs own rule vs face on `ane-split-share-per-silicon-never-interpolated`; F1/F2 confirm their FACE owners still carry the face text's regime.

## Phase 2 — Authoring

### Tasks

- [ ] **T2.1** R1 `ane-mac-parity-reference-is-chip-model-not-host-ieee` — entry + fixture + the compose adjudications in-rule (ane-stage-parity-gate A1 = WHEN, ane-int8-matmul-shape-silent-wrong = form admission, THIS = WHAT).
- [ ] **T2.2** R3 `ane-activation-tables-measured-no-closed-form` — entry + fixture; MANDATORY in-rule adjudication vs kernel_opt `exact-bf16-domain-activation-lut` (B189) + `sigmoid-lut-integer-domain-no-float-env` (B436) both directions; the fused==standalone consistency law in-notes.
- [ ] **T2.3** R4 `ane-epilogue-contract-bias-in-accumulator-scale-after-conversion` — entry + fixture; distinct-from `ane-fp16-range-scale-folds-into-linear-operand` both directions.
- [ ] **T2.4** R2 per the T1.4 decision (fold / own rule / face).
- [ ] **T2.5** F1 face on `ane-prediction-gap-fewer-bigger-calls` (cold-wake 260 ms after ~5 s idle, rail off when idle — the second cost term) + F2 face on `ane-weight-palette-depth-retention-gate` (per-dispatch weight stream; int4 2.37× / sparse 1.55–1.64×) — both count-neutral, cite the face law in their owners' notes.
- [ ] **T2.6** Every quote slated for a note re-verified at the clone; NO repo bytes ship anywhere.

## Phase 3 — Gates + landing

### Tasks

- [ ] **T3.1** Fixture battery: `cargo test -p cargo-refine --lib` (ane posture) + the standalone fixture compile/execute at debug AND -O.
- [ ] **T3.2** `py scripts/pins_manifest.py --write` one-landing with the corpus change; count web re-pin (ane N→N+3..4; health_views; the narrative chains).
- [ ] **T3.3** Retrieval floors + fmt + clippy −D postures + dual_allocation + numbering pre-push.
- [ ] **T3.4** Research-note queue-slot line updated (469 → landed as Batch 449); HISTORY ledger row; `.raw/apple-neural-engine` removed at the landing commit if the claim session re-cloned it.
- [ ] **T3.5** Commit + push on `develop` (`feat:` prefix); the landing carries `Session: <name>, <epoch>` in the body.
