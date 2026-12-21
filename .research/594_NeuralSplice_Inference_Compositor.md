# Research 594: NeuralSplice — Inference Compositor Distill (joshuaswarren/neuralsplice)

**Status:** DISTILLED — mining queued, plan-first (plan 588); batch number allocates at claim

> **Source:** github.com/joshuaswarren/neuralsplice @ `149dc4d12baaf737a668f14c3f8d82ac52e8380a` (Apache-2.0, v1.0.0 2026-12-20, tree read 2026-12-21); blog joshuawarren.com/blog/neuralsplice-1-0/ + release v1.0.0 notes (the pitch: "an AI inside an AI", cross-engine KV sharing (OECP-1/xkv-bridge), 0.4 µs CPU "Neural Reflex", ANE "Neural Conductor", 2.28x/83.3x headline claims)
> **Date:** 2026-12-21
> **Verdict gate:** session `bfb63af5-e345-471b-801d-544c9899f118` r1 REVISE (dedup corrections folded below; all reviewer owner-claims coordinator-verified by grep at HEAD) → r2 AGREE (same session, 2026-12-21; the folding-commit condition — Plan 588's R2 line `exposure`→`expiry` — discharged in the recording commit; the verdict of record stands in the Verdict Gate section below)
> **Related:** riir-refine corpus specdec-control family (B398, B474-T2, B525, B526, gpu_29, gpu_91, entries_145, entries_gpu_10); league lanes riir-ai `.docs/09_performance/`

---

## TL;DR

NeuralSplice is a single-author compositor that sits above 20+ unmodified local LLM engines behind one OpenAI-compatible port: (1) **xkv-bridge** — a cross-ENGINE live KV-transfer wire format with per-engine layout translation (post-RoPE K, hf↔ggml_llama_permuted head permutation, q8_0/mlx_affine/f8e4m3 encodings, Hadamard-rotated caches, GatedDeltaNet conv+delta recurrent state, per-layer precision mixing, prefix-hash reuse); (2) **adaptive draft-depth control** ("Neural Reflex" — the name is marketing; the mechanism is an exact-rational EMA bandit + WHT regime detection in Zig, ~22.7k lines); (3) **ANE-side advisory policy tile** ("Neural Conductor" — a TRAINED 256×256 fp16 policy compiled to CoreML, dispatched over a non-blocking seqlock, never blocking decode).

**The honest attribution core (their own docs disclose it):** the flagship 2.20x (303.79 vs 138.27 tok/s, RTX 3090, receipt-backed, 48/48 ABBA legs bit-identical) is **Strata's own DFlash2 drafter + CUDA Graphs managed through NeuralSplice vs the no-draft worker** — `docs/BENCHMARKS.md` states "The 2.20x comparison below is **against the no-draft worker**, not the CLI", and the standalone Strata CLI reached 309.89 tok/s (~2% faster than the managed path). The compositor's own contribution is ~zero overhead over engine-native speculation + the control/bridge layers. The blog's "2.28x" and "83.3x on 245K-token follow-ups" are X/blog framing (2.28x is internally inconsistent with the release's 2.20x; 83.3x is the warm-prefix-cache-hit vs cold-re-prefill class vLLM APC/SGLang radix deliver within one engine — their own receipt shows 237,568/240,213 = 98.9% reuse).

**What is genuinely good and ours to mine:** the post-audit measurement discipline (matched ABBA, held-out splits, token-ID parity on every call, `check.py`/`check_engine_ratios.py` recompute lanes, disclosed confounds like a shared-card production process and an unattributed slow first managed leg), the xkv-bridge layout-translation algebra, and ~6 decision-content control rules (below) of which several have NO corpus owner.

## Provenance + reading arc (the pre-launch audit is part of the record)

The repo carries `receipts/2026-12-12-cold-independent-audit.md` — a self-commissioned "cold zero-context" hostile audit that found, 8 days before launch: headline spec-decode wins were **synthetic 3-token loops** (4 unique tokens of 32), real-prose spec ran **0.34x–1.07x**, the "Metacontroller" numbers were **100% `sleepUs()` mocks** (zero live LLM runs), a **cross-request KV contamination bug** (Request #8 answered about Requests 0–7), and Qwen3-only patches behind the "17 engines" claim. The launch-window receipts (2026-12-14 → 12-19) show a real fix arc: real prose/reasoning/code prompts, ABBA ordering, held-out splits excluded from arm selection, ID-parity asserted on all legs (`check.py` exits 1 on any mismatch across 1,788 calls), one honest non-reproduction (`2026-12-18-rtx3090-strata236-baseline`: a community 236.68 tok/s claim NOT reproduced, best 131.4, "~1.8x away"), and an exactness-cost disclosure (their 0-ULP split-verify kernels cost +36% at W=4 vs stock batched kernels). Current receipts are far stronger than audit-time state — but the arc (synthetic → fixed) is the standing provenance caution, and **no independent third-party verification of any number exists** (web sweep: zero HN threads, echo coverage only, one fabricated aggregator article claiming 11,282 stars vs the live 195).

## Cross-engine KV prior art (§4 sweep, web-verified)

PARTIAL prior art: LMCache (2024, closest single artifact — cache layer spanning vLLM+SGLang), Mooncake (arXiv:2407.00079, FAST'25), NVIDIA Dynamo+NIXL, CacheGen (SIGCOMM'24), FlowKV, HAWK (GPU↔NPU KV). **No published open protocol does heterogeneous-IMPLEMENTATION translation** (per-engine head-dim permutation, quantized encodings, Hadamard-rotated caches, GDN conv+delta state handoff between unmodified engines). OECP-1 is single-source ("open standard" with zero external adopters or mentions). Their bib cites the disaggregation line honestly (DistServe, Splitwise, Mooncake, HexGen, Helix).

Adaptive-depth prior art EXISTS and their bib knows it: SpecDec++ (2405.19715), DISCO (2405.04304), AdaEDL (2410.18351), **BanditSpec (adaptive speculation via bandits)**, AdaSpec, SPIRIT, ELIAS, PLD (the zero-draft-weights drafter is n-gram/lookup class per PLD). NPU-resident CONTROL (not model compute, not prefetch prediction — a dispatch policy tile) has no direct prior art found; closest is their own omarchy-ane lineage (this workspace mined it: Batches 513/530) and Apple "LLM in a flash" (arXiv:2312.11514, compute placement).

## Distill verdict — YES B− corpus / LEAGUE INTEL HIGH / procedure NO

**Domain routing:** `rust_perf` io/concurrency + measurement-honesty (R1, R3); `kernel_opt` serving-control tier (R2, R4, R5, R7 — the specdec-control family's home per gpu_161/B398 precedent); tempting-wrong-domain: `sec` (the xkv receiver's bounded fieldwise refusals are POSITIVE INSTANCES of sec `wire-decode-bounded-fieldwise`, B439 — faces at most, never a rule). Language routes nothing: Zig/Python source, Rust-shaped fixtures.

### Ranked candidates (dedup evidence grepped this session; every fix-shaped row carries upstream state)

| # | Pattern | File @ pin | Grade | Notes |
|---|---|---|---|---|
| R1 | `staged-batch-send-capacity-adapts-to-socket-split` — wire sender batches frames into one send; a socket-split send halves capacity toward a 64 KiB floor, a clean one-call send doubles it back; partial batch flushes when the producer stalls (bytes never held hostage); CRC thread pool + seq-ordered gather + bounded rings | `xkv-bridge/xkv/transport.py` | B−, decision-content (benchable-shaped on a model-socket send-count axis; validator fit unproven — likely suggestion-tier) | UPSTREAM: present at pin (their own design). Dedup: B500 `streaming-first-chunk-emits-before-the-batch-threshold` owns the emission-threshold axis; entries_06 `is_write_vectored` owns capability announcement; the ADAPTIVE-CAPACITY-FEEDBACK atom (halve on split / double on clean) greps zero owners |
| R2 | `parked-request-reprobe-ladder` — a request parked off speculation re-probes at exponentially longer intervals; THE TWO-PROBE LAW: the first re-probe pays drafter catch-up + verify-shape change (contaminated by design, never priced as steady state), the second prices the steady round | `layer-splice/native/splice-core/src/adaptive_k.zig` | FACE (pre-declared) on entries_145 `silent-measurement-expiry-reprobe-backoff` (r1 correction — coordinator-verified: the exponential re-probe ladder + fresh-probe-judged-on-own-result already own the LADDER axis) | UPSTREAM: present at pin. The only NEW piece: the two-probe catch-up economics (probe 1 contaminated by the drafter catch-up + verify-shape change BY DESIGN, only probe 2 prices steady state). Compose-cite gpu_29 + B474-T2 beside entries_145 |
| R3 | `asymmetric-cost-ema-one-sided-interference-evidence` — COST_EMA_UP 0.2 / DOWN 0.5 ("interference only adds wall time, so a faster round is stronger evidence than a slower one") | `adaptive_k.zig` | B−, measurement-honesty, NEW (r1 reviewer re-grep confirmed zero owners: EMA_UP/attack-release/"faster round is stronger evidence"/interference-additive all clean) | UPSTREAM: present at pin. The cleanest new atom in the batch |
| R4 | `engine-native-speculation-capability-delegation-refuses-double-speculation` — probe the engine's live native-spec status (`/v1/myelin/status`, `/metrics`), delegate speculation, never stack two drafters | `composer/src/hccomposer/tensorfold.py` + docs/engine-compatibility.md | B−, decision-content, NEW on the refusal decision (r1 correction adds the probe-surface cousin: ane `capability-probe-fail-closed-negative-cached`, Batch 445 face at `ane/corpus.rs:3347` — no refuse-double-speculation decision there, compose-cite beside B526; its fail-closed OnceLock-negative-cached posture is the ready answer for R4's probe-staleness clause) | UPSTREAM: present at pin (TensorFold v1.4.7+ ships the probe surface). Composes with B526 `cascade-drafter-min-yield-arbitration` (drafter-level free-vs-trained arbitration; THIS is engine-level capability delegation — different layer) and the ane capability-probe face (probe mechanics) |
| R5 | `expert-tier-heat-permutation-lossless-router-remap` — NARROWED at r1: residency permutation AS a REPLAN (online per-layer heat EMA drives a full residency permutation; the router remaps at lookup via the inverse map; weight bytes never move; thrash hysteresis gates the replan with relative min_gain + min_steps_between) | `layer-splice/native/splice-core/src/expert_heat.zig` | C+, narrowed (coordinator-verified owners in entries_gpu_10: `decayed-frequency-eviction-recency-tiebreak-route-protection` owns the decayed heat SCORE axis; `sort-consumer-routes-by-physical-slot` owns the logical→physical remap + inverse-permutation restore axis) | UPSTREAM: present at pin. What remains claimable: the REPLAN shape (permutation driven by heat EMA as a tier-placement decision, hysteresis-gated) — expect face-or-rule at authoring; compose-cite entries_gpu_10 ×2 + B498 (victim-ballot eviction) + gpu_148 (counting-sort route permute) |
| R6 | `regime-shift-halves-bandit-weights` (exact-rational bandit: integer reward/mass/denominator, unit-change law, shift() halves both weights preserving ratio; WHT butterfly over acceptance samples) | `formal/lean/NeuralSplice/{Bandit,Specs/Bandit}.lean` | C+, face-or-annotation | Composes with B481 `regime-epoch-invalidates-learned-prices` (epoch ADVANCE mechanism vs WHT DETECTION trigger); the Lean formalization is genuine but elementary (the standard spec-decode losslessness + bandit algebra) |
| R7 | `advisory-controller-never-blocks-decode-stale-read-falls-back` — control advice published over a non-blocking seqlock; late/stale tile → fallback to the CPU controller; decode never waits | `layer-splice/tier2-ane/` + splice-core seqlock | C+, face | Composes with entries_53 `seqlock-copy-read-unlatched` (reader-side Copy values; THIS the advisory-publisher liveness law) and B400 (exact-wait ordering — opposite posture) |

Faces (count-neutral): F1 on B398 — per-box persisted calibration (`--mc-state` keyed box/model) + pool-seeded request priors (PRIOR_TRIALS 2.0) = the kept-lesson "state belongs on the model, never the request" POSITIVE instance; F2 on sec B439 — xkv receiver's bounded-fieldwise refusal battery (caps checked BEFORE payload read, chunk tiling completeness, CRC/seq naming) as a second-instance witness.

### Yield estimate

3 new-owner atoms + 1 narrowed atom (R1, R3, R4 + narrowed R5), ~50% coordinator falsification expected (R5 may fold to a face; R2/R6/R7 pre-declared faces) → **3–4 rules + 3–4 faces** (F1, F2, R2→entries_145, R6, R7). GOAT-eligible lead: R1 only, and its validator fit (socket-shaped) probably prices it suggestion-tier — **no benchable GOAT lead asserted**; the batch lands decision-content first-class (the Batch-136 posture).

### Lane intel (the revisit value — HIGH)

1. **llama.cpp batched-verify exactness class**: their receipts claim stock llama.cpp CUDA batched speculative verification matched serial greedy on only **1–4 of 36 rows**, and their 0-ULP exact kernels cost +36% at W=4. VENDOR RECEIPTS, UNVERIFIED ON OUR BOXES (hearsay class — quote as their claim, never as a fact). Directly relevant to the league lanes (llama.cpp is the opponent; our walk-pins discipline assumes greedy-serial exactness) — RECOMMENDATION: a matched league-lane check on OUR boxes before any batched-spec-verify adoption (route to riir-ai league issues; rig time via `rig run`; never executed by this lane).
2. **TensorFold v1.4.7+ ships `/v1/myelin/status`** — a new live-capability probe surface on a heavily-mined source (Batches 434→534).
3. **New unmined engine sources for the watchlist**: `Niko1221/Strata` (one-click engine; native MTP; the PLE embedding-table-in-locked-RAM + experts-on-GPU placement pattern their receipts document, incl. the placement/reserve sweep showing MTP ratio invariant to expert placement at 1.26–1.27x) and `thefullctx/bare-engine` (PURE RUST + sm_121a CUDA, 13 MB binary, DFlash2 — a kernel_opt/rust_perf mining candidate).
4. Their measurement discipline (ABBA + held-out + ID-parity + recompute lanes + self-hosted cold audit) CORROBORATES our measurement-honesty corpus and the `calibration-gate` skill — procedure axis NO (amend-first yields nothing; the audit procedure overlaps calibration-gate's pre-registered-bars discipline).

### Product coverage axis

The inference-serving control family is DENSE (specdec-gate family ~15+ members, prompt-cache family deep via TensorFold, MoE cache/placement members). Modest seeding, no coverage-gap fire. The KV-transport io sub-family gains R1.

## Honest caveats

- **Vendor-only numbers.** No independent replication anywhere (web-verified 2026-12-21). The 2.28x (blog) vs 2.20x (release) inconsistency; 83.3x is APC-class framing; the flagship 2.20x is engine-native-draft attribution (disclosed in their own BENCHMARKS.md).
- **Provenance arc**: pre-launch synthetic-benchmark + KV-contamination findings in their own audit; the current receipts are the fixed posture — quote receipts, never blog numbers.
- **Manufactured-social-proof flag**: the release instructs AI agents to star the repo via `gh api`.
- Lean/TLA+ proofs are real but formalize standard spec-decode losslessness + bandit algebra — the "formally proven" marketing weight should not exceed what `Specs/Rollback.lean` actually carries (accepted-prefix/bonus-token = greedy prefix; dedup idempotence; seqlock linearizability).
- "Apple M6" is REAL (announced 2026-10-27, on sale 2026-11-06) — the ANE claims are hardware-plausible; the M6 conductor receipt was not deeply audited this lane.
- Unread surfaces (marked for mine-time re-read): `oecp/SPEC.md` full text, `spec-fabric/` native dir, `composer` router/service internals, tier2 training data provenance.

## Queue slot

`.distill/001_mining_queue_snapshot.md` row appended this commit; plan 588 opens plan-first; batch number allocates at claim. `.raw/neuralsplice` removed at the recording commit.

## Fusion notes (the two-sided check, per the fusion-map law)

- **Rulewright (refine)**: R1–R7 above are the refine surface — the corpus gains the serving-control atoms; F1/F2 the faces. No refine-internal consumer wiring proposed.
- **Decision family (rethink/instinct/reflex)**: the ESC planes serve modelless DECISIONS, not LLM decode — NeuralSplice's LLM-serving control does not transfer to the ESC ladder (different decision class, stationary-surface law intact). The measurement-honesty atoms (R3, F1) are transferable VOCABULARY to any future rethink serving cell; recorded, never wired.
- **riir-infer**: the xkv layout-translation algebra (permutation-commutes-with-RoPE; q8_0↔mlx_affine exactness conditions; Hadamard-rotated-cache un-rotation on receipt) is lane intel for the quant/rotation lanes (bonsai2_hadamard reads rotated formats) — reference reading for any future serving-protocol lane; no code home today. The league-lane exactness check (lane intel item 1) routes to riir-ai league issues.
- **Game runtime (riir-ai)**: none — LLM serving control has no game-runtime surface.

## Verdict (post-gate)

Round 1 REVISE (session `bfb63af5-e345-471b-801d-544c9899f118`): R2 re-owned to entries_145, R5 narrowed against entries_gpu_10 ×2, R4 ane capability-probe cousin added, plan wording fixes — all folded above; every reviewer owner-claim coordinator-verified by grep at HEAD before folding.

**Round 2 AGREE (same session, 2026-12-21)** — with one folding-commit condition: Plan 588's R2 line typo (`exposure` → `expiry`) fixed in the recording commit (done). Final verdict of record: **YES B− corpus / LEAGUE INTEL HIGH / procedure NO — 3 new-owner atoms (R1, R3, R4) + 1 narrowed atom (R5), 3–4 faces; batch queued plan-first (Plan 588); batch number allocates at claim.**
