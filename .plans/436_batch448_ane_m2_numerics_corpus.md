# Plan 436: Batch 449 — ANE M2 Numerics Corpus Batch (123-code/Apple-Neural-Engine)

> **Title/naming alias:** the FILENAME stem keeps the original `436_batch448_…` spelling (allocated at the filing, when 448 was still free) so every existing citation resolves; the BATCH NUMBER was re-derived at the claim (448 taken by fast-decomp `7d763c70d`) and the landed batch is **Batch 449** — the title above is corrected, the stem stays.

**Date:** 2026-12-02
**Research:** [riir-refine/.research/469_apple_neural_engine_m2_numerics_distill.md](../.research/469_apple_neural_engine_m2_numerics_distill.md) (+ companion katgpt-rs Research 703 / Plan 642 for the primitive half)
**Source:** 123-code/Apple-Neural-Engine @ `57c9eb1e9e865d3dc19ab8ca9a1124d202a1845e` (NO LICENSE — transcription-only, decision-content-only, original Rust fixtures mandatory, outbound-PR FAIL-CLOSED)
**Domain:** `ane` (fp16-numerics + validation families)
**Status:** LANDED — Batch 449, 2026-12-02 (zed-m3-ane-b449@m3): 3 rules + 2 count-neutral faces, all gates green; delegated-owner VERDICT: AGREE (2-round negotiation, session `21ac54a5-5654-4c4f-846a-042e89c180ae`, closed round 2 — routing, the NO-LICENSE transcription posture, the R2 fold, the yield, and the caveats all adjudicated sound; two non-blocking follow-ups named and executed in the verdict-record commit: the 448→449 title alias + the quote-minimality check); the landing record below
**Lease closed:** zed-m3-ane-b449, 1796211071, was expires 2026-12-04T11:31Z — scope discharged 2026-12-02 (Batch 449 LANDED, the Status row above carries the record; the claim line folds per the lease law — stale-claim fold by the 12-04 fleet sweep, zed-24d6019d@amo).

---

## Goal

Land the measured M2 ANE arithmetic as corpus decision content: the parity-reference law (chip model, never host IEEE), the generation-pinning law, the measured-activation-tables rule, the epilogue contract, and two count-neutral faces (cold-wake penalty → ane-prediction-gap; weight-stream throughput → ane-weight-palette-depth-retention-gate). All suggestion-only, all `NotBenchable-by-domain` (numerics/admission contracts — the Batch-136 annotation class), all with original Rust fixtures.

## Proof path (pre-registered — no corpus edit before this exists)

- **Fixtures:** `corpus/fixtures/b448_ane_numerics.rs` — original Rust reproductions of the M2 rule set on raw `u16` bits (no `half` dep): product (2^-16 grid, ties away, Ea+Eb < -16 drop, NaN own-sign, denormals kept), fixed-point accumulation (32-bit signed, sticky ±Inf at 2^15 units), output conversion (ties away, denormal outputs kept), epilogue (bias-as-lane−1 first, scale-after with zero→+0). Goldens = the PUBLISHED probe values (facts, not repo bytes): 4096+1024 ones → 5120; `[B,-B,1]×16` → 16 for B∈{1024,3000,4090} and 4 for B≥4096; 2048+1 → 2050; 2052+1 → 2054; bias 2e4-overflow example; gelu(0) = -0.000754.
- **Falsification arms (every rule, four-arm discipline):** a deliberately-wrong model variant — half-even rounding AND NaN→+Inf AND fp32-class accumulation — MUST fail the goldens; the all-safe stub passes; the tampered-verdict arm inverts one golden and must be caught by the fixture's own cross-check.
- **Standing gates:** every_fixture_parses (standalone debug AND -O), clippy −D on the fixture, retrieval floors HELD, pins_manifest `--write` one-landing (rust_perf/kernel_opt counts unchanged; ane +3/+4), kernel G1 census NOT owed (zero kernel_opt surface — asserted), score-bench/freeze NOT owed (zero clippy_lints delta — asserted).

## Phase 1 — Claim + re-verification

### Tasks

- [x] **T1.1** Claim row in `.distill/001_mining_queue_snapshot.md` (lease 48 h, push before any corpus edit; a foreign pushed claim supersedes). — landed `44fc4ce5`.
- [x] **T1.2** Re-clone `.raw/apple-neural-engine` at the pin `57c9eb1e…`; `rev-parse` verify; if the tip moved, re-verify every quote slated for a note at the NEW pin (the two-pin diff discipline — B414 law). — HEAD == pin at the batch T0; every quote byte-verified (T2.6).
- [x] **T1.3** Dedup re-verification, both vocabularies, live corpus: `fixed-point|ties.away|accumulator` (ane + kernel_opt + rust_perf), `activation.*lut|table` (kernel_opt B189/B436), `bias.*scale.*epilogue`, `wake|idle` — confirm the Research-469 verdict rows still hold zero owners; read every hit, never filter. — zero owners; the `accumulator` hits are the known different-surface poles.
- [x] **T1.4** Face-or-rule decisions: R2 (generation-pinned) fold into R1 vs own rule vs face on `ane-split-share-per-silicon-never-interpolated`; F1/F2 confirm their FACE owners still carry the face text's regime. — R2 FOLDED into R1 as its regime clause (the pin is R1's regime condition, never a standalone rule); F1/F2 owners confirmed.

## Phase 2 — Authoring

### Tasks

- [x] **T2.1** R1 `ane-mac-parity-reference-is-chip-model-not-host-ieee` — entry + fixture + the compose adjudications in-rule (ane-stage-parity-gate A1 = WHEN, ane-int8-matmul-shape-silent-wrong = form admission, THIS = WHAT).
- [x] **T2.2** R3 `ane-activation-tables-measured-no-closed-form` — entry + fixture; MANDATORY in-rule adjudication vs kernel_opt `exact-bf16-domain-activation-lut` (B189) + `sigmoid-lut-integer-domain-no-float-env` (B436) both directions; the fused==standalone consistency law in-notes (RECORDED, not re-adjudicated by the fixture).
- [x] **T2.3** R4 `ane-epilogue-contract-bias-in-accumulator-scale-after-conversion` — entry + fixture; distinct-from `ane-fp16-range-scale-folds-into-linear-operand` both directions.
- [x] **T2.4** R2 per the T1.4 decision (fold / own rule / face). — folded per T1.4.
- [x] **T2.5** F1 face on `ane-prediction-gap-fewer-bigger-calls` (cold-wake 260 ms after ~5 s idle, rail off when idle — the second cost term) + F2 face on `ane-weight-palette-depth-retention-gate` (per-dispatch weight stream; int4 2.37× / sparse 1.55–1.64×) — both count-neutral, cite the face law in their owners' notes.
- [x] **T2.6** Every quote slated for a note re-verified at the clone; NO repo bytes ship anywhere. — verified at the T0 (the filing session re-read oracle/m2_mac.py, oracle/m2_epilogue.py, docs/numerics.md, the vectors, epilogue_summary.json, README + the blog's F1/F2 sections).

## Phase 3 — Gates + landing

### Tasks

- [x] **T3.1** Fixture battery: the ane lib posture + the standalone fixture compile/execute at debug AND -O. — measured truth: the package is `riir-refine` (the `cargo-refine` spelling in this box predates the 244 rename); `cargo test -p riir-refine --lib domains::ane::` 38/38 GREEN + `rustc --edition 2021 --test b449_ane_numerics.rs` 16/16 at debug AND -O. The fixture is named `b449_ane_numerics.rs`, NOT this plan's nominal b448 — deliberate: the batch number was re-derived at the claim (Batch 448 taken by fast-decomp), and the fixture name follows the batch.
- [x] **T3.2** `py scripts/pins_manifest.py --write` one-landing with the corpus change; count web re-pin (ane N→N+3..4; health_views; the narrative chains). — ane 29→32 (three rules, R2 folded); count web one-landing: AGENTS.md ane bullet (32 at Batch 449 + the prior-chain), README.md row, health_views ×3 (the stdout line pin, the tree count pin, the tree ORDER swap — ane 32 > docker 31 moves ane above docker in the stable biggest-first sort — and the total 1961→1964); kernel_opt/rust_perf unchanged.
- [x] **T3.3** Retrieval floors + fmt + clippy −D postures + dual_allocation + numbering pre-push. — retrieval floors HELD (the Layer-5b2 posture: 30 passed / 0 failed incl. `retrieval_precision_regression_gate` + `eval_report_is_deterministic` by name); fmt gate PASS 983 files; clippy −D default posture clean; dual_allocation 0/0/0; numbering gate PASSED; claim lint clean. kernel G1 census NOT owed (zero kernel_opt surface — asserted); score-bench/freeze NOT owed (zero clippy_lints delta — asserted).
- [x] **T3.4** Research-note queue-slot line updated (469 → landed as Batch 449); HISTORY ledger row; `.raw/apple-neural-engine` removed at the landing commit if the claim session re-cloned it. — done in this landing commit.
- [x] **T3.5** Commit + push on `develop` (`feat:` prefix); the landing carries `Session: <name>, <epoch>` in the body.

## Landing record (2026-12-02)

**Batch 449** landed — 3 rules + 2 count-neutral faces (R2 folded per T1.4):

- **R1** `ane-mac-parity-reference-is-chip-model-not-host-ieee` (Validation, the A− LEAD) — the MAC-class parity reference is the CHIP'S ARITHMETIC MODEL (the M2 (h14g) measured contract: 2^-16-grid ties-away products, exact 32-bit signed fixed-point sum LSB 2^-16, sticky ±Inf at |sum| >= 2^15, NaN keeps its own sign, denormal inputs kept, product dropped at Ea+Eb < -16), never host IEEE; R2's generation-pinned arithmetic folded as R1's regime clause (M1's model reproduced only 26/56 M2 probes; re-measure per generation). Compose adjudications in-rule: ane-stage-parity-gate (WHEN) + ane-int8-matmul-shape-silent-wrong-gate (form admission) + THIS (WHAT).
- **R3** `ane-activation-tables-measured-no-closed-form` (Numerics) — the chip's activations are MEASURED 65,536-entry tables (PWL ~40 ulp, segmented tanh ~0.75 ulp, gelu(0) = -0.000754 vs the mathematical +0, sigmoid ~0.003 class, boundaries -9.93 / 11.09); MANDATORY in-rule adjudication vs kernel_opt B189 `exact-bf16-domain-activation-lut` + B436 `sigmoid-lut-integer-domain-no-float-env`, both directions.
- **R4** `ane-epilogue-contract-bias-in-accumulator-scale-after-conversion` (Numerics) — bias enters the accumulator FIRST as the lane (bias, 1.0) (the overflow-timing discriminator: 2e4 bias + 2e4, -2e4 sticks at +Inf at the second term where bias-last lands finite), ONE fp16 ties-away conversion, the scale a SEPARATE ties-away fp16 mul after it (zero -> +0; the oracle tie 0x3802 x 0x3900 -> 0x3503 vs the RNE twin 0x3502), ReLU on fp16; distinct-from `ane-fp16-range-scale-folds-into-linear-operand` both directions.
- **F1** cold-wake face on `ane-prediction-gap-fewer-bigger-calls` (~260 ms first call after ~5 s idle — the second cost term beside the 0.11-0.23 ms per-call gap; DEC_KA_HOLD_MS the GPU-side positive form).
- **F2** weight-stream face on `ane-weight-palette-depth-retention-gate` (per-dispatch DRAM weight stream — compression is a throughput lever: int4 2.37x / sparse 1.55-1.64x, M1).

Gates: lib default 4056/0; ane corpus tests 38/38 (incl. the new `b449_m2_numerics_rules_present` presence/parse gate); fixture `b449_ane_numerics.rs` 16/16 standalone debug AND -O; port fidelity 11,822 cases vs the source's Python scalar reference at the pin (54 published probe rows + 768 K=1 products + 3000 random dots K 1..80 + 8000 scale products), ZERO mismatches; pins_manifest --write (ane 29→32, total 1961→1964); count web one-landing (AGENTS.md bullet, README.md row, health_views stdout line + tree count + tree order swap + total); retrieval floors HELD (Layer-5b2 posture 30/0 by name); fmt gate PASS; clippy −D default clean; dual_allocation 0/0/0; numbering gate PASSED; claim lint clean. Score-bench/freeze NOT owed (zero clippy_lints delta — asserted); kernel G1 census NOT owed (zero kernel_opt surface — asserted). The EN-ROUTE REPAIR rides the landing: the prior session's interrupted edit had eaten the Batch-376 wave header + the int8 rule's `AneRule {` + `rule_id:` lines (the file was syntactically broken); repaired from git HEAD before any further authoring.

Session: zed-m3-ane-b449, epoch 1796211071

## Delegated-owner verdict (2026-12-02, recorded)

**AGREE** — 2-round negotiation (round 1 AGREE; round 2 the close), reviewer session `21ac54a5-5654-4c4f-846a-042e89c180ae`. The reviewer verified the landing against `origin/develop` (commit present, fixture on disk, 32 `rule_id:` entries, pins_manifest `ane_rules: 32`) and adjudicated: the routing to `ane` correct (the kernel_opt trap check named and run); the R2 fold correct (a condition on R1's parity claim, not a separate decision); the overlap clauses present in-rule both directions (R3 vs B189 + B436; R4 vs ane-fp16-range-scale-folds); the 3-rules + 2-faces yield correct (the cold-wake and weight-stream cost terms are faces on existing owners, not new decisions); the licence handling sound (own Rust fixture, published-probe goldens = facts, the 11,822-case zero-mismatch port receipt strong, the four-arm fixture discriminates the two models); the landing stands with the disclosed caveats (single-generation pin, no live consumer — the Batch-409 posture — the 56-probe extension out of scope, Plan 642 separate + unclaimed). Two non-blocking follow-ups, executed in the verdict-record commit: (a) the plan title's 448→449 alias (the filename stem kept so citations resolve — this section's note above); (b) the Research-469 verbatim quotes re-checked minimal + attributed. NOTHING INVENTED. Session: zed-m3-ane-b449, epoch 1796211071
