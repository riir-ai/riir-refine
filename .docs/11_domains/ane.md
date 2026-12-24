# `ane` — the Apple Neural Engine host-orchestration domain (Plan 377)

> Eighth retrieval `HealDomain` (`DomainId::Ane`, `DomainMask` u8 bit 7 — a
> const guard pins the 8-domain ceiling; `ALL` is a const fold, the u32-cast
> spelling refused by `cast_possible_truncation`). Scope: **CoreML/ANE
> placement, streaming, fp16-numerics, graph-lowering, DSP-edge and
> palette-retention decisions** — host-orchestration vocabulary, not kernel
> math (the ANE-family rules already in `kernel_opt` did not move; future ANE
> distills route here). Opt-in (`ane`, default-off, NOT in the release set);
> **zero new deps**; the win metric lives in the CoreML/ANE runtime, so the
> domain is `NotBenchable-by-domain` — disclosed in every rule's notes (the
> domain-unbenchable annotation class).

## Landing (2026-11-14, `486978a2`)

The owner's two-pass ask: "code scan for ane first pass before apply second
pass like kernel" — the `kernel_pregate` shape applied to the CoreML/ANE
surface. Seed corpus = the six Research 409 candidates (the liquidcodec-ane
distill, R1 fixed-window-mask-stateless-streaming B+ two-source lead +
R2–R6), **suggestion-only, no proposers** (the fix lane declines), **parse-only
validator**. Surfaced in `--info`'s corpus row (🧠 ane) + the pins manifest
(`ane_rules: 41` — the ane-native binary-point batch (Batch 606, Plan 599 / Research 604: paoloanzn/ane-native PR #26 @ `01e78b4` BSD-3, 1 rule — `ane-accumulator-binary-point-two-sided-band` [Numerics; the TWO-SIDED band: increment 2^-B vs overflow threshold 2^(31-B), fit window [⌈−log2 p_min⌉, 31−⌈log2 s_max⌉], overflow no-fit → partition / underflow no-fit → PRESCALE (partitioning does nothing below the 2^-31 floor), B=16 reproduces the M2 pin, the M4 compiler default UNKNOWN — never imply 16; fixture b606_ane 3/3 standalone debug AND -O] + the M4 PARTIAL face on ane-mac-parity-reference-is-chip-model-not-host-ieee [the generation-pin open question now carries the B=16 answer; the unmeasured halves named]) prior: the anemll qwen4-35B wave (Batch 598, Plan 592 / Research 598: Anemll/anemll-forge @ `3a819580` MIT, 2 rules — `ane-bonded-cold-boot-warmup-guard` [Lifecycle; the hang-not-error premise + the ACTIVE warmup probe + the kern.bootsessionuuid boot-scoped marker memoized per BOOT not per process + fail-closed; kin B445 the process-scoped contrast] + `vendor-power-cliff-pure-kernel-probe-proactive-backend-switch` [Serving; the CLPC 3.10× clock floor while thermalState reads nominal — the pure-kernel latency probe + the proactive backend switch, magnitudes n=1 provenance never bars]; + the vision chunk-chain faces on prediction-gap + concurrent-same-function + the compile-mode kin note on split-share-per-silicon; fixtures b598_ane 9/9 standalone debug AND -O) prior: the omarchy-ane delta re-distill wave (Batch 530, Plan 539 / Research 539: joshuaswarren/omarchy-ane re-pinned `8e5cb999`→`8d5850662`, 74 commits #739→#805, 3 rules — the ABI-1 fenced-submit two-regime [worker-threads-only async + the double-buffered runway], the host-LUT bridge NaN-payload chain narrowing [the exhaustive 65536-pattern gate mandatory], the envelope S-rung lean-first pick [the typed per-host fat-run refusal + the K>S loud exit] — with 4 count-neutral faces on their owners: the lever discrimination on prediction-gap [row-batching 13.86× at K=8, the callm burst falsified 0.82-0.97×, the SUBMIT_BATCH fixed tax], the axis-isolation-attribution arm on rust_perf instrumented-attribution [no magnitudes], the crossover row, the driver typed-refusal family on cap-wall [EOPNOTSUPP/ESHUTDOWN/workspace-bounds + the libane hardening trio]; D5 mapped-in-place NOTE-ONLY [no isolated receipt; the dmabuf pair measured wall-parity]; fixtures b530_ane 5/5 standalone debug AND -O; en-route repair: three B526-clobbered kernel rule_ids restored [136/163/195], lib 4186/0) + the Research-409 seed + the anemll wave (Batch 376) + the mlx-serve ANE seed wave M1–M8 (Batch 399, Research 432 §Queue slice 2: ddalcu/mlx-serve @ `96311b26` docs/reference.md) + the procedure-bank wrong-API-twin (Batch 401, Research 434's staged candidate #1, same source) + the ane-cgtools direct-framework wave (Batch 445, Plan 434 / Research 467: computer-graphics-tools/ane @ `319b2cba`, 7 rules — caller-mutable IOSurface weights, sourceless-only CSE, emitter-grammar hex literals, the plan-time finite-preservation gate, the FFI tri-state + capability-probe face, the graph-identity foreign-tensor refusal, the zero-copy storage-dtype boundary) + the ANE M2 numerics wave (Batch 449, Plan 436 / Research 469: 123-code/Apple-Neural-Engine @ `57c9eb1e` + the author's blog, 3 rules — the M2-MAC parity reference is the chip's arithmetic model not host IEEE [generation-pinned], the measured activation tables have no closed form, the epilogue contract's bias-in-accumulator-first ordering — with the cold-wake and per-dispatch DRAM weight-stream faces on their owners; the companion katgpt-rs oracle primitive landed as Plan 642 / Bench 999) + the omarchy-ane M6 dual-ANE wave (Batch 513, Plan 486 / Research 514: joshuaswarren/omarchy-ane @ `8e5cb999` MIT + the author's blog, 2 rules — the cap-wall window-aliasing two-part witness [Lifecycle; isolated 16 MiB IOVA windows held 144 resident where shared windows walled at 16/116, slot 145 refused clean typed EIO; `ANE_H18_RES_HARD_MAX 160` probe-clamped, the residency free~25 ms/retain~6 ms magnitude folded as a face-style note] + the dual-engine ktile-stack host-half-join [GraphShape; W_gu = concat(W_gate, W_up) as two K-tiles on two engines in one call window, host sums the halves; the host-half-join falsifier priced NOT fired in-rule with the demotion predicate standing] — with the remediation face on the stage-parity gate and the H18 doorbell corroboration face on prediction-gap on their owners) + the mlx-serve v26.12.3 staged residue (Batch 517, Plan 493 / Research 515 landing addendum — the plan-491 T5a routing consumed: ddalcu/mlx-serve @ `00687aa` tag v26.12.3 MIT, 1 rule — `quant-reads-copied-from-reference-engine` [PaletteQuant; a quantized-scale decode on the accelerator path copies the REFERENCE ENGINE's own bit read verbatim, attribution + version pin recorded, into ONE kernel family parameterized by format, pinned BIT-FOR-BIT by an all-codes probe — 256 codes × {read, ×1.0 dequant} × every format against the production reader, the corner codes included (the mxfp4 code-0 subnormal the dequant product flushes to 0, the NaN spelling); compose-cite ane-mac-parity-reference-is-chip-model-not-host-ieee B449 — the chip-model oracle law one layer up]) + the eval fixtures + router-eval + demonstrability
`T3_DOMAINS[9]`.

## The pregate (`ane_pregate` = ["ane"])

ONE recall-biased needle scan per file — 10 pinned CoreML/ANE needles + the
`neural engine` prose needle + the boundary word `ane` (letter-boundary-checked
so `lane`/`plane` never signal) + the path-word signal (any path component
word `== "ane"` → the whole file is an ANE surface) — then the domain joins
the fan-out only on **signal-line ± 24 spans**. `span_allow` widened to two
gates (kernel + ane) with the same empty-set fallback; explicit
`--domain ane` bypass wins. `RIIR_ANE_PREGATE=0` (exact literal) is
DEMOTE-only from birth (env-switch law). NOT promoted: the G2 cost leg
(added p50 ≤ 1.0 / p95 ≤ 5.0 ms per file over the mixed walk, 3 rounds,
quiet-box PROVENANCE, utility floor = every eval-fixture span still cited
under the gate) is pre-registered in Plan 377 P2.1 and unrun — the owner's
standing promotion law applies only on a measured pass.

## Gates at landing

clippy `-D warnings` at no-default / default / ane / lone /
ane_pregate+latent / all-features (0 new warnings — the all-features
pre-existing set verified by a −u stash A/B); lib tests 3908 default / 4548
wide posture (the wide posture's 1220 s wall filed Issue 238); deny gate
PASS; pins manifest regenerated (carries BOTH this domain's and the
concurrent Batch-362 counts — the shared-checkout coexistence arc is
disclosed in HISTORY.md); numbering gate PASSED.

## Substrate knowledge

The Apple Neural Engine substrate itself (private runtime API, MIL/blob
formats, M3 Max hardware findings, the Rust-bridge negative result + the
working ObjC substrate) lives in [`../12_ane/`](../12_ane/README.md) — the
riir-ai Issue 726 T0 distillation. This file is the retrieval-domain record;
that folder is the hardware/API knowledge it routes on.
