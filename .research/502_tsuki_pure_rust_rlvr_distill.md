# Distill Verdict — raspy135/Tsuki (pure-Rust O(1)-VRAM continual RL & self-distillation engine)

**Status:** DISTILLED — pending owner decision
**Source:** github.com/raspy135/Tsuki @ `30ff7feae401f88439d5949af16921a6f3725ff6` (tip 2026-12-10, "docs(readme): tighten VRAM units"; 21 commits total, 49★, 6 forks), MIT in `Cargo.toml` (`license = "MIT"`). Shallow clone `.raw/Tsuki` 2026-12-11, REMOVED at the recording commit; re-clone + re-pin at T0 per Plan 469.
**Inspection:** 2026-12-11, zed@m3 distill lane. Full tree read: `src/` (16 .rs, ~14.9k LOC) + `docs/DESIGN.md` (145 lines, the math spec) + `Cargo.toml` + structure of `tsuki/` (the legacy Python mirror — excluded) + `tasks/` + `examples/try_1night/`.
**Verdict gate:** delegated-owner negotiation session `d3ff61e3-9723-432c-be73-c476d18b16a1` — round 1 REVISE (6 corrections: lease attribution, the 735 gradcheck gate, R5 dedup pass, R4 face-default, R2 honest baseline, numbering re-read), round 2 AGREE (one non-blocking T1 addition folded). This note is the corrected record; the session id is the verdict of record.

## Verdict

**YES B− corpus (fold-to-C+ pre-registered) / LANE INTEL HIGH / product-coverage modest / procedure NO.**

- **Corpus:** 3 rules + 1 face-default + 1 C+ consumer-thin rule staged → 2–3 rules + 2–4 faces after ~50% falsification. All suggestion-only **NotBenchable-by-domain** (the win metrics are training VRAM / training-side KL fidelity — no validator hosts them; the dial9/Batch-136 annotation class) except R2 + R5 which are benchable-shaped CPU cells with consumer-thin consumer bases and pre-registered fold clauses.
- **Lane-intel HIGH:** maps onto riir-train's just-landed GPU RLVR backward lane (`.issues/470`, T4 CLOSED PASS 2026-12-10, bench 762) — Tsuki's Method-B is the SAME problem class (RLVR on a large model) with a fundamentally different solve: no attention-backward (token-local VJP), NO optimizer states (closed-form ridge Woodbury per target), O(1) VRAM in dataset tokens. The A/B proposal is named-not-filed (blocked until 735's gradcheck closes — see Lane intel).
- **Product-coverage:** seeds the corpus's FIRST training-loop host-orchestration cluster (grep `woodbury|null.?space|sufficient.?stat|frozen.?route` = 0 owners in all corpora; the corpus has no training-loop family). Follow-up pool (accumulation clause): smalltide itself (the sibling carrying the CUDA tap/VJP kernels — the deeper half of this source), the verl/OpenRLHF/TRL class (the PyTorch baselines Tsuki positions against), and any future Rust-native RL trainer surface in riir-train.
- **Procedure:** NO. The 1-night A/B procedure (eval A → collect → dream → hot-reload → eval B → paired bootstrap CI, `examples/try_1night/run_1night_ab.sh`) is already owned at home by perf-rematch (the league's A/B discipline) + calibration-gate (pre-registration + frozen reads); a skill would restate them — the drive is the riir-train issue, the corpus batch is Plan 469.

## Source shape

Tsuki is the overnight training half of a two-repo stack: **SmallTide** (the serving engine, sibling repo `../smalltide`, NOT in the clone) serves by day; Tsuki converts daytime waking logs / RLVR rollouts into a compact BF16 LoRA overlay overnight. ⛔ **The CUDA tap/VJP kernels live in smalltide's crates** (`smalltide-model-*::dream_tap`, `prefill_for_dream`, the `GpuStreamOp::Stage2BWoodbury` GPU stream ops) — **the mineable surface in THIS clone is host orchestration + linalg + pipeline + verifiers + store, never the kernel half.** Tsuki's own `tsuki/` dir is the legacy Python mirror (proxy + verifiers + an HF-PEFT GRPO trainer) — excluded from mining, useful only as the "what the pure-Rust path replaced" reference.

The documented pipeline (DESIGN.md §3, verified against `src/dream_qwen4.rs` Qwen4-35B-A3B + `src/dream.rs` Inkling-2-Mini):

1. **Phase 0 — Canary null-space basis `U0`:** per-target orthonormal activation subspace from a fixed general-knowledge canary set; updates project orthogonally against protected directions (`project_nullspace`, `linalg.rs:140`).
2. **Stage 1 — Null-space sketch `Q_l` + Top-64 exact output pullback:** per-target input sketch basis (k = 64), re-projected out of U0 "to guarantee machine-precision Canary null-space orthogonality" (`dream_qwen4.rs:1482`), then QR-reduced; the policy-gradient signal is computed at the vocabulary head via **sparse Top-64 logits** and pulled through the hyper-connection mixer on host (`pullback.rs`).
3. **Stage 2B — Chunk-local token-local VJP + closed-form Woodbury:** trajectories stream in fixed C = 256-token chunks; the per-layer VJP runs reverse immediately and reuses ONE fixed scratch arena ("Allocate O(1)-depth reusable GPU streaming scratch (~75 MiB total regardless of model depth!)" — `dream.rs:1273`); per target it accumulates only **fixed-shape sufficient statistics** `G [k×k]`, `R [d_out×k]` in the Q basis, then solves `(G + λI) C^T = R^T` by f64 Cholesky and compresses by exact cyclic-Jacobi Eckart-Young SVD (`svd_compress_woodbury`, `linalg.rs:292` — "Preserves exact row-orthonormality of A AND exact Canary null-space orthogonality A @ U0 = 0"). **No Adam, no momentum/variance buffers anywhere.**
4. **Stage 3 — Symmetric 8-block Equal-KL Huberized non-negative QP** (`solve_nnqp`, projected gradient over the block-scale simplex) allocating per-block KL budget with zero artificial layer caps.
5. **Stage 4 — Hard canary-KL ray line search** over 11 taus on the live forward, plus a **Live-Route MoE Audit** (routing measured under actual discrete Top-8, not frozen routes) and a BF16 serve-time audit.
6. **Stage 5 — Versioned overlay store:** eval-gated promote (canary KL + regression gate), 14-generation rotation, atomic rollback, morning reports, 1.1 s GPU hot-reload via `POST /v1/overlay/reload`.

Supporting surfaces: `verifiers.rs` (pure-Rust RLVR verifiers: anti-loop, tool-schema, code sandbox with `env_clear` + minimal-env + hard timeouts), `distiller.rs` (reverse-chronological 4 MiB block reader, constant-RAM newest-first JSONL, tool-outcome linking, PII redaction + `#nolearn`), `self_distill.rs` (hindsight OPSD episodes + skill consolidation via the local model), `collect.rs` (concurrent rollout collector + temp=0 evaluator), `compare.rs` (paired task-clustered bootstrap 95% CI + exact two-sided sign test).

## Ranked candidate table

| # | Pattern | Source | Grade | Notes |
|---|---|---|---|---|
| R1 | `fixed-shape-sufficient-statistics-over-stored-stream` | `dream.rs:1273` + `dream_qwen4.rs:1865–1985` + DESIGN.md §3 | **B− LEAD** | rust_perf caching/allocation. The law: when a streaming pipeline's downstream need is a **rank-k closed-form update** (ridge/Woodbury), accumulate fixed-shape per-target statistics (`G [k×k]`, `R [d_out×k]`) in a projected basis `Q` instead of retaining the token stream; regime = the update needs only the k-dim projection; anti-regime = full-history consumers (per-token logprobs, replay buffers). NotBenchable-by-domain (training-VRAM axis). Evidence quotes: "O(1)-depth reusable GPU streaming scratch (~75 MiB total regardless of model depth!)"; the README's measured `+242–274 MiB` flat from 30K→500K tokens (source-reported, provenance never bars). Dedup: woodbury 0 / sufficient-stat 0 / sketch-basis-accumulation 0 owners (entries_03/23/04 hits are distance/float families, read). UPSTREAM: present-by-construction (their landed design). |
| R2 | `sparse-top-k-pullback-over-dense-vocab-transpose` | `pullback.rs:1–3` | **B− BENCHABLE-shaped, fold clause** | rust_perf. Top-64 sparse gather over the BF16 unembed rows replaces the dense [vocab≈200K, H] transpose matmul: "> 0.9999 cosine exact, 3,000x faster than dense 200K-vocab transpose matmul, zero extra GPU VRAM" (source-reported). The cell measures OUR form with TWO baselines per the verdict round 2: (i) the full dense transpose AND (ii) the best reasonable dense alternative — gather + small GEMM over the same top-k rows. **Pre-registered fold: if the sparse form only wins against (i), fold R2 to C+** (the 3000x mostly measures the k-to-vocab ratio, not technique). Exactness = top-64 support softmax vs full-softmax KL ≤ 1e-4 tolerance arm. |
| R3 | `frozen-reference-routing-for-training-side-probes` | `dream.rs:617–619` | **B−/C+** | kernel_opt decision content, training-side probe axis. "Frozen-route linearization: probes and the KL guard replay the reference pass's Top-8 expert sets, so the forward pass is smooth in the update and the measured KL is the systematic drift rather than the scale-independent routing-avalanche jitter (see `--route-ab`)." Distinct from gpu_18 `a8-activation-route-stability-guard` (the serve-side cousin — same token, different plane: training-side measurement stability vs serving-side activation stability); the corpus's route families are all serve-side → 0 owners on the training-probe axis. Applies to any discrete-routing trainer (MoE or quantized-routing). |
| R4 | f32-side-branch-eval-fidelity (face) | `dream.rs:1–6` | **C+ FACE by default** | Face on entries_gpu_04's side-branch family (`zero-init-side-branch-frozen-base-path` / `side-branch-operand-residency-matches-mutation-lifetime` are the nearest owners — cited never merged). The axis: "Zero BF16 1-ULP quantization cliff during Stage 3 & Stage 4 (F32 Additive LoRA `y += sc * B(Ax)`)" — never merge the update into lossy weights before a measurement; evaluate the delta additively in the wide dtype. Promotion to a rule ONLY if a fixture in OUR tree reproduces a measured BF16-merge fidelity cliff; the source's own claim is never quoted as evidence (verdict round 2). |
| R5 | `loo-ridge-critic-gram-subtraction` | `dream.rs:460–462` | **C+ consumer-thin, face-fallback** | rust_perf arithmetic, benchable-shaped. Exact LOO ridge critic via per-trajectory Gram subtraction: `G_loo = G_all − G_i`, `b_loo = b_all − b_i` — "so each trajectory's predictions V_{-i}(s_{i,t}) have ZERO self-reward leakage while sharing the other siblings in its prompt group". Verdict round 1 dedup pass (the reviewer's hits, coordinator-verified): `tests/t48_gp_acquisition_ab.rs:136` `loo_sigmas` owns the LOO-EXACTNESS class via the **rebuild-per-query pole** ("rebuild-per-query keeps the training set exact"); the Sherman-Morrison logdet slate arm (`Cargo.toml:496` comment) is a different problem (set selection). R5 = the O(1)-update pole of the same class → rule candidate at C+ with mandatory in-rule cites (t48 as the contrast regime) and the **pre-registered face-fallback** if T1 finds the form covered. **Round-2 T1 addition:** the fixture must check the subtraction result matches the rebuild-per-query recompute within a stated tolerance — Gram subtraction loses precision on ill-conditioned full Grams; the tolerance arm is the rule's own falsifier. |
| D1 | zero-length-bias Dr.GRPO token weighting | `dream.rs:2233` class | **→ LANE INTEL, not corpus** | "Exact symmetric Dr. GRPO zero-length-bias weighting: normalize every trajectory to identical total weight `sum_t w_t = 1024.0` so `sum(adv * w) == 0.0` (exact baseline centering + 0% length bias!)" — a training-recipe law with no Rust fix-space in refine's domains. riir-train has DegRPO (decoupled mode/action, `goat_242_degrpo.rs`) but grep `length.bias` = 0 — the law is NEW there. Carried into the lane-intel filing recommendation. |
| D2 | canary-KL eval gate + versioned store + rollback | `store.rs` + Stage 4 | **→ LANE INTEL, not corpus** | The training-side promotion discipline: eval-gate → typed verdict (`PROMOTED`/`REJECTED`/`MANUAL`) → atomic pointer swap → 14-gen rotation → instant rollback → morning report. Consumable pattern for ANY riir-train overlay lane; matches the house adoption-gate/calibration-gate shapes. |
| D3 | OPSD hindsight self-distillation loop | `self_distill.rs` + `distiller.rs` | **→ corroboration only** | Waking-log outcome linking (tool_recovery/tool_failure/tool_success/loop_retry_abort) → hindsight episodes → token-level OPSD. Maps onto the existing distillation lanes (`dspine_distill_*`, `.docs/04_distillation_rl`); no new lane. |
| D4 | reverse-chronological 4 MiB block reader | `distiller.rs:3–8` | **→ thin, T1 re-read** | "Reads multi-hundred-MB … newest-first in constant RAM (reverse 4 MiB block reader — zero full-file slurp!)"; the `newest.?first` grep hits entries_115 (the WAL family — different axis). Probably a face at best; re-read at T1. |
| F1 | env-cleared minimal-env spawn of untrusted verifier code | `verifiers.rs:560–655` | **FACE on B373** | `env_clear()` + a keep-list (PATH/HOME/TEMP/RUSTUP_HOME/CARGO_HOME…) + `python -I` + hard timeout via `try_wait` polling + kill-on-timeout. The strip-vs-clear axis is distinct from B373 `external-helper-config-pinned-invocation` (env STRIP of `GIT_*`); the untrusted-code-spawn class fires at the RLVR-verifier consumer base (riir-train's own verifiers). |
| F2 | temp dir `prefix_{pid}_{counter}` | `verifiers.rs:654–658` | **positive instance, record never land** | Exactly the shared_temp_path REPAIR form (pid + atomic counter). House practice independently arrived at. |
| — | anti-loop verifier (verbatim/Jaccard repeats) | `verifiers.rs` AntiLoopVerifier | drop-or-thin | Adjacent to existing loop-detection work; T1 re-read decides face-or-drop. |

**UPSTREAM state:** every fix-shaped row is their OWN landed decision (present-by-construction at the pin) — the outbound-PR lane is EMPTY except a possible R2-class pullback absence-check in smalltide (NOT verifiable from this clone — the kernels live there); disclosed thin.

## Dedup evidence (live greps this session, both vocabularies)

- `woodbury` = **0 hits** across all corpora. `null.?space` = only kernel_opt `entries_gpu_06`'s Newton-Schulz PSD-iteration rule (iteration robustness vs format noise floor — different mechanism, cited never merged).
- `sketch|random.projection|lindenstrauss` = entries_03/23/04 hits are distance/float families (read) — the **sketch-basis G/R accumulation axis unowned**.
- `unembed|sparse.?pullback|logit.?top` = **0 hits**.
- `1.?ulp|quantization.?cliff|side.?branch` = entries_gpu_04 owns side-branch-operand-residency + the merged-weight gradient-join law + zero-init-side-branch-frozen-base-path (adjacent — R4 lands as a face there, the eval-fidelity axis distinct).
- `frozen.?route|route.?lineariz|routing.?jitter` = 0 owners (one unrelated fixture hit; gpu_18 is the serve-side cousin, cited in-rule).
- `env_clear|minimal.?env` = **0 hits** (B373 is env-STRIP; F1 is the complementary axis).
- `sherman|morrison|downdate` in corpora = 0 (the hit is a Cargo.toml comment describing a set-selection arm — different problem).
- `loo|leave-one-out` = t48's rebuild-per-query σ² (the contrast regime; R5's Gram-subtraction pole distinct, cites mandatory).
- riir-train side: `length.bias` = 0 (D1 is new there); `woodbury|null.?space` in riir-train issues/plans/research = 0 (plan 067 ffo_schur / plan 296 sparse-OPD are different update families — read at the lane's T0 if the A/B issue is ever filed).

## Lane intel — riir-train (the primary axis; live-state verified 2026-12-11)

**Mapped lane:** riir-train `.issues/470` — "wire the EXISTING GPU deltanet backward into the Bonsai RLVR trainer" — **T4 CLOSED PASS 2026-12-10** (bench 762, rig job `e7582a33`: BAR 0/1/3 + BAR 2 print-resolution PASS on the first non-vacuous GPU-vs-CPU read of the folded league checkpoint). Lease state (verified at the files this session): **470 stays leased** — `**Claimed:** zed-593b26fc@4090, 1796873931, expires 2026-12-17T12:00:00+00:00` (the narrowed synthetic-advantage remainder); **`.issues/735` is leased** — `**Claimed:** zed-285f6163@4090, 1796876160, expires 2026-12-16T18:00:00+00:00` — and 735 carries an **OPEN FINDING: the example-level CE gradcheck fails its finite differences 15–130x on BOTH postures** (recompute +0.0189 vs +0.2786 unfolded / −0.0065 vs +0.866 folded; layer-level FD gates + the recompute-vs-reference lib test PASS; the suspect surface is the example-level wiring).

**The mapping:** Tsuki's Method-B solves the same problem (RLVR updates on a large model) with a different solve shape than our landed backward lane:

| Axis | Our landed backward lane (i470) | Tsuki Method-B |
|---|---|---|
| Backward | full GPU backward through the folded ternary checkpoint (grad-ckpt) | NO attention-backward — token-local VJP per chunk, exact through their arch's pieces |
| Optimizer state | Adam-class (momentum/variance buffers) | NONE — closed-form ridge solve `(G+λI)C^T = R^T` per target |
| Extra VRAM | backward scratch + optimizer states (lane's own numbers own this) | source-reported `+242–274 MiB` O(1) in tokens; `+0.60 GiB` on a 30B |
| Update form | trained LoRA overlay | trained LoRA overlay (closed-form, 1-pass) + SVD compression + null-space protection |

**The offered follow-up (NAMED-NOT-FILED — sibling read-only + both leases active):** a riir-train issue proposing the **Method-B-class closed-form arm** as an A/B beside the landed backward lane, with pre-registered bars:

- **(i) VRAM-delta cell:** the backward lane's scratch + optimizer-state footprint vs the closed-form arm's fixed-shape stats. The premise (ours heavier) is **UNMEASURED** — the cell is the proposal, never a claim.
- **(ii) Wall-time per response-token** at matched token budget.
- **(iii) Held-out paired-task CI** (Tsuki's compare.rs shape = the house paired-bootstrap discipline) on the same RLVR suite.
- **(iv) G1 closed-form exactness vs an FD-VERIFIED reference on a tiny model** — per the verdict round 1 correction: **never against the landed backward lane**, which is not yet certified as a gradient reference (735's open gradcheck finding).
- **Falsifier:** held-out regression worse than the backward arm at matched token budget — **typed NO VERDICT until 735's gradcheck closes**; any backward-arm comparison before that is unadjudicable.
- **Gating law:** the riir-train issue files AFTER 735's gradcheck closes (the zed-285f6163 lane owns it), under its own lease.

**Transferable regardless of arm adoption:** D1 (zero-length-bias weighting — a recipe lever for `nf_grpo`/`rlvr_reward`); D2 (the canary-KL eval gate + versioned store + rollback discipline); R5's LOO Gram-subtraction critic (zero self-reward leakage — credit-assignment lever beside our critic surfaces); the frozen-route probe discipline if a discrete-routing trainer ever exists here.

**NOT transferable:** the NVFP4 / Top-8-MoE / hyper-connection VJP specifics (their arch); **the CUDA tap/VJP kernels (live in smalltide, not in this clone)**; absolute tok/s and benchmark numbers (their silicon, their tasks, single-seed — provenance never bars); Qwen4-35B-A3B is not the league model (ours: Bonsai-2.5-27B dense ternary + the kimi_k3 class).

**katgpt-rs note (one line, no claim):** the closed-form one-pass overlay is *deterministically constructed from data* — adjacent to the "raw/lora hot-swap (deterministically constructed)" weight-mutation class — but it IS least-squares-from-data (trained), so it is riir-train territory, not modelless.

## Procedure axis

NO. The trigger-relevant procedure (overnight A/B + paired bootstrap CI + eval-gated promotion) is owned by perf-rematch + calibration-gate at home; authoring a skill would restate them (the direction-inversion law — the drive is Plan 469 + the named riir-train issue, the note is the record).

## Caveats

- **The kernel half is absent from the clone** (lives in sibling smalltide) — the mineable surface is host orchestration only; every rule's evidence is the orchestration, never the kernels.
- Source-reported benchmarks (RTX PRO 6000 / DGX Spark GB10, single-seed, their task suites) — provenance never bars; the paired-CI methodology they ship is the transferable half, not the numbers.
- Young fast-moving repo (21 commits, tip 2026-12-10) — re-clone + re-pin + two-pin diff at T0; quote re-verification per row.
- The A/B PyTorch-class comparison table (README §3) is their marketing framing — never quoted as a magnitude.
- UNREAD residue (re-read rows in Plan 469 T0b): `self_distill.rs` body, `store.rs` gate internals, `verifiers.rs` anti-loop + tool-schema bodies, `collect.rs`, `scheduler.rs`, `probe_loop.rs`, `chat_template.rs`, the `tsuki/` Python mirror (excluded), `tasks/*.jsonl` shapes.
- Batch numbering disclosure: forge claims Batch 489 (plan 468, pushed pre-T0 on origin), the 11-13 pool rides nominal Batch 482 — this verdict stages **nominal Batch 490**.

## Queue slot

Plan **469** staged plan-first in the recording commit (`docs:` prefix, one commit with this note + the queue-snapshot lane-intel line + the highwater bumps 501→502 / 468→469); the batch window is a separate unit after the claim; `.raw/Tsuki` removed at the recording commit.
