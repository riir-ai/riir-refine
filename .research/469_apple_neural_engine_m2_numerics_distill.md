# Research 469: 123-code/Apple-Neural-Engine — M2 Numerics + FPGA Distill

> **Source:** https://github.com/123-code/Apple-Neural-Engine @ `57c9eb1e9e865d3dc19ab8ca9a1124d202a1845e` (last commit 2026-12-01 "added README"; NO LICENSE file in tree — all-rights-reserved by default → transcription-only, decision-content-only posture, original Rust fixtures mandatory, outbound-PR FAIL-CLOSED, the TileQuant/TriAttention precedent).
> **Companion blog:** https://joseignacio.vercel.app/m2-neural-engine-fpga — "How Does the Apple Neural Engine Work?" (the author's own write-up; the M2 numerics section IS the repo's measured content).
> **Inspection date:** 2026-12-02 (clone `.raw/apple-neural-engine`, removed at the filing commit).
> **Status:** DISTILLED — LANDED as Batch 449 (2026-12-02, zed-m3-ane-b449@m3: 3 rules + 2 faces on their owners + fixture `b449_ane_numerics.rs` 16/16 debug AND -O + the port zero-mismatch receipt vs the source's Python scalar reference; the claim row + landing record in `.distill/001_mining_queue_snapshot.md`; plan 436 all boxes closed. **Companion LANDED 2026-12-02:** the katgpt-rs Plan 642 `ane_m2_numerics` oracle primitive shipped same day — `crates/katgpt-core/src/ane_m2_numerics.rs`, Bench 999 GOAT PASS (the rules' WHAT beside the corpus's WHEN; zed-m3-ane-p642@m3)
> **Language:** Python (oracle/probes) + SystemVerilog (RTL) — zero `.rs`. The transcription law applies: language is never a gate; the RULE's Rust shape is what routes.
> **Session:** m3, epoch 1796210277

---

## TL;DR

The author ran ~230k numerical probes on an **M2 (h14g)** Apple Neural Engine via `aneforge` (direct-to-ANE graph compilation), reverse-engineered the exact MAC+epilogue arithmetic, and **verified a bit-exact reference model against every one of ~221k recorded silicon outputs** (`oracle/test_silicon_m2.py`), then re-implemented it in SystemVerilog and verified the FPGA board **bit for bit on 296,323 outputs**. The headline finding: **the M2 accumulator is NOT floating-point at all** — every fp16×fp16 product is rounded onto an exact fixed-point grid (LSB 2^-16, ties **away from zero**), summed in a **32-bit signed integer** (bias loaded first), which sticks at ±Inf when |sum| ≥ 2^15 (2^31 units × 2^-16 = **32,768** — explaining the overflow the Bryngelson paper's fp32-class model could not). The paper's M1 model reproduces only **26/56** of the repo's M2 probe rows: same company, one generation, different arithmetic.

**Why it matters here:** the ane corpus's parity lane (`ane-stage-parity-gate-cpu-vs-ane-same-model`, `ane-int8-matmul-shape-silent-wrong-gate`) says "check against a host reference" — but for MAC-class parity the host is **structurally the wrong oracle** (IEEE half-even + fp32 accumulation vs the chip's ties-away + exact fixed-point). This source supplies the missing instrument, measured and verified. It also supplies the **generation-pinned-arithmetic** law (M1 model ≠ M2 model) and the **measured activation tables** (8 ops × 65,536 inputs, no closed form found).

**Delta vs the workspace's existing ANE record:** Research 377 (katgpt-rs) distilled Bryngelson arXiv:2606.22283 — the M1 paper — and shipped `ane_roofline` (DEFAULT-ON, Bench 379) + `ane_fused_chain` (Plan 439). That record carries the **paper's M1 numerics model** (Research 377 item 5: "fp32-class wide accumulator, radix-4 tiles, MAC output port saturates at 2^15") and the **cost model** (2 MB cliff, 0.23 ms dispatch floor, family floors, stream-vs-fold int4 2.37×/sparse 1.55–1.64×). It does NOT carry an arithmetic oracle, and its numerics model is now **known wrong on M2-class silicon**. This distill is the correction + the missing instrument, not a re-distillation of the paper.

---

## Provenance chain

| Source | Claim | Verified at |
|---|---|---|
| Repo @ `57c9eb1e` | M2 MAC rules + epilogue rules + activation tables | `oracle/m2_mac.py` (134 lines), `oracle/m2_epilogue.py`, `docs/numerics.md` (73 lines) read in full this session |
| Repo @ `57c9eb1e` | 221k-vector replay bit-exact | `oracle/test_silicon_m2.py` header: "Replayed bit-exact against every vector in `silicon/vectors/` (~221k outputs: probes, 196k K=1 products, random matmuls K=2..16384, five convolutions)" |
| Repo @ `57c9eb1e` | FPGA bit-exact | README: "matches the real chip on 296,323 outputs, bit for bit"; `fpga/verify.py` prints PASS/mismatch count |
| Blog | M2 rules narrative + the 5116-vs-5120 example + the [B,-B,1] tile probe | fetched 2026-12-02 |
| Bryngelson arXiv:2606.22283 | the M1 model (already in the workspace as Research 377) | cited via `docs/numerics.md` ("matches 24/50 of the M2 probes" — note: the numerics.md says 24/50 for the RTL-implemented M1 model vs the m2_mac.py statement of 26/56; both readings recorded, the direction is identical) |
| Prior published art | Q16.16 fixed-point accumulator claims for M1-era ANE (ideaverse.ai "Retrospectively Reverse-Engineering Apple Neural Engine"; techstacks repost: "accumulation is 32-bit Q16.16 fixed-point") | web search 2026-12-02 — the fixed-point MECHANISM class was public before; what is new is the M2 RULE SET (rounding direction, NaN sign, denormals, product-drop, bias-first, sticky-overflow) + the bit-exact verification + the measured activation tables |

**License posture:** no LICENSE file at the pin (`find -iname "*license*"` returns nothing). Decision-content-only: rule notes carry short verbatim quotes (the established transcription practice); corpus fixtures are OUR original Rust; nothing from the repo ships; outbound-PR lane closed for this source.

---

## The M2 measured model (the decision content, condensed)

`oracle/m2_mac.py` verbatim contract (docstring):

1. **Product** = exact fp16 × fp16; a NaN acts as inf **with its own sign** (the paper's "NaN → +Inf" is wrong on M2); `0 × inf → +0`; **denormal inputs kept** (M1 model flushes them).
2. **Product drop**: if `Ea + Eb < -16` (denormals count as exponent -14) the product is dropped to 0 (alignment shift > 20, `MAX_SHIFT = 20`); otherwise rounded to a multiple of **2^-16, ties away from zero**.
3. **Accumulator** = exact fixed-point sum, sign + 31 bits, LSB 2^-16. No tile rounding visible (M1's radix-4 12-bit-window tiles are NOT in the M2 datapath).
4. **Overflow**: a running sum with |sum| ≥ 2^15 **sticks at ±Inf** (no wrap); `Inf - Inf → +0`; index order matched every order probe.
5. **Output**: fixed-point → fp16, **ties away from zero** (`2048+1 → 2050`, `2052+1 → 2054`); fp16 denormal outputs kept.

Epilogue (`oracle/m2_epilogue.py` + `docs/numerics.md`):

- **Bias**: rounded to the 2^-16 grid (ties away) and added **inside** the accumulator **before** the products — implemented as lane -1: `m2_dot([bias16] + x, [0x3C00] + w)` (bias × 1.0 through the same product path). Matters for overflow timing: "bias 2e4 then +2e4, -2e4 overflows" (bias-first reaches the stick threshold earlier). fp32 biases are first rounded to fp16 (RNE).
- **Scale**: a separate fp16 multiply on the converted MAC output, ties away; **zero loses its sign** (`0 × -2.5 → +0`).
- **ReLU**: on the fp16 output.
- **Activations**: the same 65,536-entry table as the standalone op (**fused == standalone, all 65,536 inputs** — a consistency law). Tables are **measured, not modelled**: closed-form attempts REJECTED (uniform 33-knot PWL ~40 ulp; tanh-based sigmoid; bit-segmented tables fit tanh to ~0.75 ulp only). Boundaries: sigmoid flat below -9.93; exp → Inf above 11.09; gelu(0) = -0.000754 (paper M1: -0.000543); sigmoid error class ~0.003.

---

## Domain routing

**`ane`** — the fp16-numerics + placement/streaming/graph-lowering domain. NOT `kernel_opt` (the RTL is an FPGA MAC pipeline, not a GPU kernel; zero WGSL/CUDA/Metal content — the trap check named and run: grep `cuda|wgsl|cubecl|metal` over `rtl/` = 0 hits). NOT `sec`. NOT `rust_perf` (no Rust hot-path code at all in the source).

## Dedup gate (live corpus greps, both vocabularies)

| Candidate | Source vocab greps | Corpus-vocab greps | Verdict |
|---|---|---|---|
| MAC parity reference = chip model | `fixed-point`, `accumulator`, `ties away`, `round away` | ane corpus: the only accumulator hits are `ane-fp16-norm-pow2-prescale-overflow` (norm-statistics overflow pole — different surface) + the deep-k chunking notes ("accumulator add is exact in fp32" — describes OUR chunking, not chip semantics); kernel_opt/rust_perf: no fixed-point-rounding rule | **NOVEL** |
| Generation-pinned arithmetic | `m1 model`, `h14g`, `per generation` | `ane-split-share-per-silicon-never-interpolated` owns the SPLIT axis (per-silicon A/B shares); no arithmetic-generation owner | **NOVEL** (face-or-rule vs split-share at authoring) |
| Activation tables measured | `activation`, `lut`, `table` | kernel_opt owns `exact-bf16-domain-activation-lut` (B189, float-domain EXACT) + `sigmoid-lut-integer-domain-no-float-env` (B436, no-float APPROXIMATE); ane corpus: ZERO activation-table rules | **NOVEL** (mandatory in-rule adjudication vs B189 + B436) |
| Epilogue bias-first/scale-after | `bias`, `scale`, `epilogue` | `ane-fp16-range-scale-folds-into-linear-operand` owns RANGE-SCALE folding into the linear operand (a range lever); no epilogue-contract owner | **NOVEL** |
| Cold-wake penalty | `wake`, `idle`, `keep-alive` | ane corpus idle hits are ALL the dispatch-gap family (`ane-prediction-gap-fewer-bigger-calls`: "fixed 0.11–0.23 ms gap no submission trick hides" — the PER-CALL cost); kernel_opt wake hits are mvm park/wake machinery (unrelated); the anemll keep-alive face (B376) rode a GPU keep-alive owner | **NOVEL as face** on ane-prediction-gap (the second cost term of the same fewer-bigger-calls decision) |
| Dispatch overhead / fuse everything | `dispatch floor`, `0.19`, `0.23` | COVERED — `ane-prediction-gap-fewer-bigger-calls` + Research 377 item 2 + `ane_roofline`'s dispatch-floor axis | **DUPLICATE — drop** |
| Weight-stream throughput (int4 2.37×/sparse 1.55–1.64×) | `palette`, `stream`, `2.37` | Research 377 item 4 carries it; `ane_roofline` models stream-vs-fold per format; `ane-weight-palette-depth-retention-gate` owns palette RETENTION (quality), `ane-load-bills-runtime-copy-shape` owns load-time copy costs | **FACE** on ane-weight-palette-depth-retention-gate (the per-dispatch weight-stream mechanism = why compression buys throughput) |
| 2 MB scratchpad / shape limits / Winograd auto / 8-accumulator budget / channel round-robin | `scratchpad`, `winograd`, `16,384`, `kernel width` | all consumed substrate-side: `ane_roofline`'s 2 MB working-set cliff axis (Bench 379 G1) + Bryngelson ch. 9/11 shape facts already in Research 377 | **DROP** — consumed by the roofline primitive + Research 377 |
| LLM decode bandwidth-bound → GPU | `decode`, `bandwidth`, `40-50 dispatches` | our own measured negatives: katgpt-rs Issue 564 (Moka ANE 4.66× slower), riir-ai ANE-hybrid closed-negative; `ane_roofline` routing verdicts classify compute-vs-dispatch | **DROP from corpus — lane-intel confirmation line** |

## Ranked candidate table

| # | Pattern | Source file | Grade | Notes |
|---|---|---|---|---|
| R1 | **`ane-mac-parity-reference-is-chip-model-not-host-ieee`** (the LEAD) — a bit-exactness/parity claim on the ANE MAC class compares against the CHIP'S ARITHMETIC MODEL (M2 instance: 2^-16-grid products ties-away, 32-bit signed fixed-point sum, sticky ±Inf at \|sum\| ≥ 2^15, NaN keeps its own sign, denormal inputs kept, product dropped when Ea+Eb < -16), never host IEEE fp16/fp32 (half-even + fp32 accumulation) — host IEEE disagrees on predictable inputs (`[4096, 1×1024]`: chip 5120; the `[B,-B,1]` tile probe: chip keeps all 16 ones at B=4096 where the M1 model says 4) | `oracle/m2_mac.py`, `docs/numerics.md` | A− (suggestion-only, NotBenchable-by-domain — numerics contract, no perf axis) | Composes with A1 `ane-stage-parity-gate-cpu-vs-ane-same-model` (WHEN to tap stages) and `ane-int8-matmul-shape-silent-wrong-gate` (form admission) — THIS supplies WHAT to compare against. The sharp corpus gap: every existing parity rule names a HOST reference; the host is the wrong oracle for the MAC class. Fixture = our original Rust port of the rule set + the published probe values as goldens (5120; [B,-B,1] table; 2048+1→2050/2052+1→2054; the bias-overflow example) |
| R2 | **`ane-mac-arithmetic-generation-pinned`** — arithmetic models are pinned per chip generation: the paper's M1 model reproduces 26/56 M2 probe rows; M2 differs in rounding direction (away vs half-even), NaN semantics (own sign vs +Inf), denormals (kept vs flushed), accumulator shape (exact fixed-point vs fp32-class tiles) | `docs/numerics.md` ("The paper's M1 model predicted only 26 of my 56 probe rows on the M2"), blog tile-probe table | B (face-or-rule vs `ane-split-share-per-silicon-never-interpolated` — the never-interpolate law on the ARITHMETIC axis vs that rule's split-share axis; compose, not merge) | Can fold into R1 as its generation clause; decision at authoring |
| R3 | **`ane-activation-tables-measured-no-closed-form`** — the chip's activations are measured 65,536-entry tables; NO closed form reproduces them (33-knot PWL ~40 ulp; bit-segmented tanh ~0.75 ulp); approximate class, sigmoid error ~0.003; boundaries (sigmoid flat < -9.93, exp→Inf > 11.09, gelu(0) = -0.000754); fused==standalone all inputs | `oracle/m2_epilogue.py`, `silicon/vectors/act_*.npz`, numerics.md | B | MANDATORY in-rule adjudication vs kernel_opt B189 `exact-bf16-domain-activation-lut` (float-domain EXACT — our-table class) and B436 `sigmoid-lut-integer-domain-no-float-env` (no-float regime): the ane delta is the CHIP's OWN table is approximate, so a "recompute the activation correctly" host formula can NEVER be bit-exact — bit-exact claims need the measured table; tolerance claims must disclose the ~0.003 class |
| R4 | **`ane-epilogue-contract-bias-in-accumulator-scale-after-conversion`** — the chip epilogue order is: bias (2^-16 grid, ties away) enters the accumulator BEFORE products (bias × 1.0 as lane -1; overflow timing depends on bias-first), convert to fp16 (ties away), scale as separate fp16 multiply (ties away, zero → +0), ReLU on fp16 | `oracle/m2_epilogue.py` | B− | Distinct from `ane-fp16-range-scale-folds-into-linear-operand` (range-management folding) — THIS is the chip's own epilogue CONTRACT; a bias-last epilogue fixture is not chip-parity |
| F1 | cold-wake penalty → **FACE on `ane-prediction-gap-fewer-bigger-calls`**: the rail turns off when idle; first call after ~5 s idle costs ~260 ms — the second cost term beside the per-call 0.11–0.23 ms gap, in the same fewer-bigger-calls decision | blog Part 3 (Power) | count-neutral face | The keep-alive DECISION's chip-side price datum (kernel_opt B376's DEC_KA_HOLD_MS face is the GPU-side positive form) |
| F2 | weight-stream throughput → **FACE on `ane-weight-palette-depth-retention-gate`**: weights stream from DRAM EVERY dispatch as a separate stream, so compression is a throughput lever, not disk savings (int4 2.37×, sparse 1.55–1.64×) | blog Part 3 (Memory) | count-neutral face | Mechanism citation for the palette family; the cost model already consumes it via `ane_roofline` |
| D1 | dispatch-overhead/fuse-everything | blog Part 2 | DROP | covered by ane-prediction-gap + Research 377 + ane_roofline |
| D2 | scratchpad/shape-limits/Winograd/accumulator-budget/round-robin | blog Part 3 | DROP | consumed by ane_roofline (Bench 379 G1 routing) + Research 377 items 1/3 |
| D3 | LLM-decode-on-GPU routing | blog Part 5 | DROP | our own measured negative (Issue 564, riir-ai closed-negative) — lane-intel line |
| D4 | FPGA/SoC RTL (5-stage MAC pipeline, PicoRV32 SoC, UART harness) | `rtl/`, `fpga/`, `firmware/` | DROP | hardware design; no Rust-shaped decision content beyond R1's contract (which the oracle models, not the RTL) |

## GOAT candidate test (the corpus's two-class law)

No candidate is Pareto-benchable: every pattern is a numerics/admission CONTRACT (correctness + instrument class), not a perf shape — **domain-unbenchable is an annotation, not a demotion** (Batch 136 precedent). All four suggestion-only rows carry `NotBenchable-by-domain`, `bench_spec: None`. The grade stands on decision content × novelty × dedup clearance × yield: the R1 gap is real (the corpus's own parity rules name the wrong oracle), the content is measured + bit-exact-verified by the source, and the fixtures are authorable in original Rust.

## Yield estimate

Expected **3 rules (R1 lead, R3, R4; R2 face-or-rule) + 2 faces** after ~50% coordinator falsification; 4 recorded as the CEILING, never the forecast. Fixtures: original Rust reproductions of the M2 rule set (raw-`u16` bit math, no `half` dep needed) with the published probe values as goldens; the falsification arm = a deliberately-wrong variant (half-even rounding, NaN→+Inf) MUST fail the goldens — proving the fixture discriminates (the every_fixture_parses + four-arm discipline).

## Lane-intel axis (fires — ANE lanes are live in this workspace)

1. **ANE decode closure gets external measured confirmation.** Blog Part 5: LLM token decode is bandwidth-bound on the ANE (~1 multiply per weight byte) + 40–50 dispatches/token at ~0.2 ms each; at batch 16 the GPU is 2.7× faster and 4.6× more efficient. This corroborates our own closed negatives — katgpt-rs Issue 564 (Moka on ANE 4.66× slower, dispatch-floor-dominated at 105K params) and riir-ai's ANE-hybrid closed-negative. No lane flip; the league record cites this as external confirmation. **Prefill/encoder stays the ANE win case** (Bench 379's routing verdicts, Bryngelson ch. 11).
2. **The parity-instrument gap is live in OUR lanes.** `riir-infer-ane` (the shared Core ML/ANE host — digest/verify/stage/cache, plan 619) + `clef-ane` + the laya e8 int8-table stack all inherit the corpus's "check against a host reference" guidance. For MAC-class parity claims that guidance is structurally wrong on M2-class silicon (ties-even + fp32 host math vs the chip's contract). The rules + the companion katgpt-rs primitive plan (Research 703 / Plan 642: `ane_m2_numerics` oracle) fix the instrument. Follow-up offered: when any ANE-served lane next claims or debugs numerics parity, run the stage-parity gate WITH the chip-model reference (R1), not the host reference.
3. **Research 377 carries a correction flag.** Its item 5 (fp32-class M1 numerics) is superseded for M2-class silicon by the measured fixed-point model. The katgpt-rs research note (703) records the supersession; Research 377 gets a one-line pointer at the filing commit.
4. **`aneforge`** (the direct-to-ANE compilation tool the probes use) is lane intel only — our lanes compile through CoreML (plan 619 posture); direct-ANE authoring is a different (unsupported-by-Apple, signature-gated) posture, recorded not adopted.

## Product-coverage axis

The ane corpus IS the famous-coverage vehicle: CoreML/ANE runs on every Apple-silicon Mac and iPhone; our own stack consumes it at home (clef-ane decision lane, laya ANE table stack, npc_brain.mlpackage in riir-ai). Rules fire at home on the ANE lanes' parity work. Follow-up pool (accumulation clause armed): the rest of the direct-ANE tooling line (`thebasedcapital/ane-infer` — 19 private-API methods incl. chaining/RT/telemetry; `aneforge` itself if it ever publishes a Rust surface; the networkyy.com / ideaverse.ai reverse-engineering line as transcription sources) + the next generation's numerics when someone measures M3/M4/M5 MAC semantics (the repo's own open question: "Whether the M2's exact accumulator holds on the M3, M4 and M5, or changes again").

## Honest caveats

- **NO LICENSE** → transcription-only decision content; original fixtures mandatory; never ship repo bytes; outbound-PR fail-closed.
- **Single-generation claim.** Every rule is measured on M2 (h14g) only; the repo itself flags M3/M4/M5 as open. The rules must carry the generation pin in their regime conditions (R2's law) — an M1-class host claim using the M2 rules is the misuse class.
- **The corpus's chip-parity consumer is hypothetical today.** No ANE lane currently runs bit-exactness claims against the chip; the rules arm the moment one does (the stage-parity gate's "before trusting a new compiled artifact" trigger). This is the Batch-409 ane-seed posture: land the decision content while the surface is small, not after the first silent-wrong incident.
- **Numerics.md self-inconsistency (minor):** numerics.md says the RTL-implemented M1 model "matches 24/50 of the M2 probes"; m2_mac.py says the paper model predicted 26/56. Two different probe sets; both recorded, the direction (M1 model fails on M2) is identical. Quote either with its probe-set name.
- **Coverage of the source:** oracle/ + docs/ + silicon probe scripts read; the npz vectors (5.1 MB) NOT loaded (no numpy run this session — the bit-exact claims cite the repo's own test harness at the pin, not re-executed); sim/ testbenches + fpga/ harness read at skim level; firmware.S not read (RISC-V boot asm, no decision content). Unverified-at-mine-time: nothing material to the candidates.

## Bottom line

**YES B corpus / lane-intel MODERATE (confirmation + instrument-gap) / product-coverage YES (ane family, 7th source).** Mine as ONE batch (nominal **Batch 449** — re-derived at landing HEAD: Batch 448 was taken by the fast-decomp landing in the filing window; plan 436 staged): lead with `ane-mac-parity-reference-is-chip-model-not-host-ieee`, land R3 + R4 + the two faces behind it. The companion research-side filing (katgpt-rs Research 703 + Plan 642, the `ane_m2_numerics` oracle primitive) carries the same source's primitive half — one verdict negotiation covers both. Queue line + plan filed with this note; `.raw/apple-neural-engine` removed at the filing commit.
