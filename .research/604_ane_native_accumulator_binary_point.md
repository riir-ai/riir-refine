# Research 604 — ane-native PR #26: the ANE accumulator binary point (a two-sided hardware band)

**Status:** DISTILLED — Batch 606 LANDED 2026-12-24 (the R1 rule `ane-accumulator-binary-point-two-sided-band` — the `ane` corpus 40→41 — + the M4 PARTIAL face folded on the B449 owner; claim `9db7d590b` → landing commit this file's sibling; fixtures b606_ane 3/3 standalone debug AND −O; the plan-599 gates all green; verdict session `e24fecc4` r1 AGREE, all three conditions folded; the lane-intel follow-up filed as katgpt-rs Issue 1287, OPEN unclaimed)

## Source + provenance

- Source: https://github.com/paoloanzn/ane-native/pull/26 — "feat(matmul): expose the experimental ANE accumulator binary point". MERGED `01e78b4` into `main` 2026-12-23 (branch `feat/fp32-matmul`, commits `d0efbbd` + `eddbe24`). Inspected 2026-12-24 over the wire (full PR diff read; the REST of the repo — session machinery, preflight validator, benchmarks — UNVERIFIED, re-read at mine time; this note grades the PR delta only).
- Repo: `paoloanzn/ane-native` — an independent C/C++17 inference SDK for the Apple Neural Engine (ane-native.dev), **BSD 3-Clause** (license-clean, PR-able — unlike the 123-code NO-LICENSE M2 source B449 was mined from). 261 stars / 20 forks / 50 commits at inspection. Runs on macOS's PRIVATE `AppleNeuralEngine.framework` + Apple's compiler. Verified config: **M4, macOS 26.7.1 (25G241), Apple clang 21.0.0**.
- Provenance chain: no relation to `123-code/Apple-Neural-Engine` (the B449 M2 oracle source) — independent implementation, different author. Upstream context: refs their issue #25 ("Investigate FP32 matmul compilation failures on M4 and support FP32 where possible") — native FP32 matmul FAILS on M4 and remains UNRESOLVED; the binary point is the precision lever WITHIN FP16 matmul. The attribute's semantics are being formalized in `joshuaswarren/mil-hwx-compiler#124` (open): "ANEBinaryPoint sets the accumulator binary point, per program or per operation (Workbook #334)".
- P113 posture: the PR is the author's LANDED decision — decision content only, never a PR lead.

## The measured law (quotes at the merged tree, from the PR diff + docs)

> "Accept 4–31 fractional bits. More fractional bits preserve smaller products but leave less room for intermediate sums. On M4, a sum of 1 overflows at 31 bits."

> "Increasing `B` preserves smaller products but reduces the range of intermediate sums. On this M4, each step halves both the accumulation increment (`2^-B`) and the positive overflow threshold (`2^(31-B)`). At `B = 20`, summing 64 products of `2^-10 × 2^-10` gives `2^-14`. At `B = 16`, the same products round to zero. At `B = 31`, even a partial sum of 1 can overflow before later terms cancel it."

- Emission: the private MIL attribute `ANEBinaryPoint = int32(B)` is written into the `program(1.3)` header, ONLY when requested; unset = compiler default, byte-identical output (their offline preflight asserts `!strstr(p.mil, "ANEBinaryPoint")` and the exact `program(1.3) {` prefix for unset graphs; all 28 settings 4..=31 verified on M4/macOS 26.7.1). One setting covers the whole program including every row/width partition; out-of-range → `ANE_ARGUMENT` leaving the prior setting intact; sealed graph → `ANE_STATE`.
- Published probe rows (M4 expected outputs — license-clean goldens): row mean of four `0.0625` products at B=4/6/31 → `0`, `0.0625`, `0.0625`; row mean of `[0,1,1,2]` at B=4/6/31 → `1`, `1`, `inf`. Integration test pins: products alternating 2^-13/2^-20 → B=4 both vanish, B≥20 both exact; the exact sum 64·16·2^-10 = 1 fits FP16 but overflows the B=31 accumulator (`inf`, both rows).
- The B=31 sticky semantics ("even a partial sum of 1 can overflow before later terms cancel it") is the SAME sticky-±Inf law B449 quotes for M2 ("an interior partial > 2^15 sticks at inf even when later terms cancel") — at threshold 2^(31-B) instead of the fixed 2^15.

## The B=16 instance reproduces the M2 pin (partial answer to the generation-pin open question)

B449 (`ane-mac-parity-reference-is-chip-model-not-host-ieee`) pins the M2 (h14g) contract: products on a 2^-16 grid, one exact 32-bit signed fixed-point sum LSB 2^-16, sticky ±Inf at |sum| ≥ 2^15 — and carries THE GENERATION PIN: "MEASURED ON M2 (h14g) ONLY — the repo's own open question is whether the M2 accumulator holds on M3/M4/M5".

This PR's M4 data: 32-bit fixed-point accumulator, binary point PROGRAMMABLE 4..=31, increment 2^-B, sticky overflow at 2^(31-B). **At B=16: increment 2^-16, threshold 2^15 — the M2 contract instance EXACTLY.** The accumulator MECHANISM generalizes with B as the parameter; the M2 pin is the B=16 point.

**PARTIAL only — UNMEASURED on M4:** the product-drop rule (Ea+Eb < -16), NaN acting as inf with its own sign, denormal inputs kept, ties-away rounding, the fp16-output conversion — none are addressed by the PR. **UNKNOWN:** the M4 compiler DEFAULT binary point when the attribute is omitted — the PR does not measure it, and nothing may imply it is 16.

## Ranked candidates

| # | pattern | grade | notes |
|---|---|---|---|
| R1 | `ane-accumulator-binary-point-two-sided-band` — the programmable binary point is a TWO-SIDED band: increment 2^-B vs overflow threshold 2^(31-B), each +1 bit halving both; THREE regimes: (a) fits — B in [⌈−log2 p_min⌉, 31 − ⌈log2 s_max⌉]; (b) overflow side no-fit → partition the accumulation dimension (bounds the partial sum); (c) underflow side no-fit → prescale the operand (products below the 2^-31 floor can never be represented; partitioning does nothing for them — composes `ane-fp16-range-scale-folds-into-linear-operand`). Suggestion-only, NotBenchable-by-platform. | B− | target domain `ane`, Numerics family (alt Validation); regime data = the 28-setting measured table + published probe rows; verdict condition 1 shape |
| F1 | count-neutral face on B449 — the M4 datapoint: accumulator = 32-bit fixed point, B programmable 4..31, increment 2^-B, sticky at 2^(31-B); B=16 reproduces the 2^-16/2^15 contract; generation-pin open question now carries a PARTIAL M4 answer (unmeasured halves listed) | face | rides `ane-mac-parity-reference-is-chip-model-not-host-ieee` in-place |
| D1 | attribute-emission-only-when-requested + byte-identical unset output | DROP | positive instance of the armed-arm-byte-identity (env-switch) law |
| D2 | range check at intake + sealed-graph refusal + failed-edit-preserves-state | DROP | positive instance of config-bound-checked-at-intake (B542 family) |
| D3 | one-setting-per-program (last-success-wins) + the `ane::binary_point` explicit tag type disambiguating overload position | DROP | thin API design, no bounded fix-space |

## Dedup evidence (live greps, 2026-12-24, both vocabularies)

- `ANEBinaryPoint|binary point|binary_point` across `src/domains/` → **ZERO owners** (ane, kernel_opt, rust_perf, sec, shader_perf).
- `2^(31|accumulator.*overflow|fixed-point accumulator|overflow.*threshold` → ONE hit, `src/domains/ane/corpus.rs:575` — inside B449's own lane-discipline note (the quote under adjudication, not an owner).
- Closest cousins, all COMPOSE (verdict-checked): (1) B449 owns WHAT the MAC parity reference is (chip model, M2-pinned + generation pin); R1 owns WHICH B (the selection band) — reference vs selection, distinct axes; (2) kernel_opt `deterministic-moe-accumulate-fixed-point-atomic` (DET_I32 Q13.18/Q9.22) — a HOST-chosen fixed-point grid for GPU atomic-add determinism, not a hardware-programmable accumulator band; (3) `ane-fp16-norm-pow2-prescale-overflow` + `ane-fp16-range-scale-folds-into-linear-operand` — fp16 RANGE levers at partial-sum seams; floating-point prescale, no binary-point/threshold pair; R1 regime (c) composes the latter by name.
- Tempting WRONG domain: kernel_opt (fixed-point accumulate) — rejected; the mechanism is ANE host-orchestration of a device attribute.

## Lane intel (Axis 2)

- **Primary: katgpt-rs `ane_m2_numerics` (Plan 642).** The `AneGeneration::M2H14g` pin refuses future variants "at compile time — never interpolate". This PR is the FIRST measured M4 evidence toward an M4 generation variant. Follow-up (filed as katgpt-rs Issue 1287 — NOT owner-gated per the gating law, verdict gate condition 3; a Claude verdict decides implementation): a NEW variant `AneGeneration::M4BinaryPoint { b }` — never parameterize `M2H14g` (the M2 goldens stay pinned); the type docs mark the product-drop / NaN-sign / denormal / ties-away halves UNMEASURED-on-M4 and the variant REFUSES any query depending on them; goldens = the PR's published BSD-3 probe rows cited verbatim (the license-clean class). The "full 56-probe set is an owner-gated extension" wording in the katgpt-rs AGENTS ane_m2_numerics row is out of date under the gating law — the implementing lane corrects it.
- **Secondary: riir-infer clef-ANE / riir-infer-ane.** FP32 matmul compilation FAILS on M4 (ane-native #25, unresolved); on M4-class silicon the binary point is the precision lever within FP16 matmul. B449's lane discipline ("for long contractions where precision matters, keep the accumulation off the ANE") gains the deliberate-trade corollary: SHORT contractions can trade range for precision via B, chosen by R1's band.
- **NOT transferable:** their private-framework C session architecture (we never consume ane-native); the PR carries no perf numbers — nothing tok/s-shaped exists.

## Product coverage (Axis 3)

The ane family (live count 40 `rule_id`s) has no standalone C/C++ ANE-SDK member; ane-native (BSD-3, 261 stars, contract-quality measured tables in docs) is a good STANDING source for future distills. Follow-up pool (read before the batch window folds into the same batch): the repo's remaining surface — preflight validator, procedure-slot resolution, MIL text emission, weights packing, the MobileNetV2 benchmark lane.

## Procedure (Axis 4)

NO — no repeatable agent procedure; library feature + measured numerics.

## Verdict gate

Delegated verdict session `e24fecc4-f906-4f9a-a23a-5705f718230f`, round 1 AGREE (2026-12-24). Conditions folded: (1) the rule carries THREE regimes + a third fixture falsifier so the refuse path cannot quietly send underflow to partitioning; (2) the M4 follow-up is a NEW `AneGeneration` variant, never a parameterization of `M2H14g`; (3) the follow-up is NOT owner-gated — filed as katgpt-rs Issue 1287 under the Plan 642 lineage, decided by Claude verdict. Numbering verified live: riir-refine `.research` 604 / `.plans` 599 free (highwaters 603/598 bumped in the same commit); katgpt-rs numbers taken (research 722 / plans 644) — all three artifacts land HERE.

## Queue slot + honest caveats

- Queue: after the forge v0.2.3 delta batch (Batch 603, claimed); this batch (Plan 599) staged claimable-fresh behind it — 1 rule + 1 face, thin.
- Caveats: single-device measurement (M4 + macOS 26.7.1, PRIVATE attribute Apple may change or remove — "support may vary across chips and macOS versions", their own caveat); no home firing on our M1-class/M5-Ultra fleet until a first-hand cell; the M4 default B is unknown (never imply 16); only the PR delta was read — the rest of the repo is re-read at mine time; batch yield thin (1+1) — the value concentrates in the lane-intel line.
