# Plan 668 — PhaseAttn mining batch (phase-attn @ d9477e7c, the seven-law KV engine)

**Date:** 2026-12-31 (proof arms amended same day per verdict round 1 — R1 LUT shape, R2 slope+ΔF, R3 extension labeling, R4 analytic ratio, R5 dropped)
**Research:** [riir-refine/.research/663_phaseattn_distill_source.md](../.research/663_phaseattn_distill_source.md) (verdict YES B− / LEAGUE INTEL HIGH) · companion [riir-infer/.research/075_PhaseAttn_Phase_Memory_Physics.md](../../riir-infer/.research/075_PhaseAttn_Phase_Memory_Physics.md)
**Source:** `github.com/jacksonjp0311-gif/phase-attn` — MIT, pin `d9477e7c5a881dd8108e597f25fd63ce50f09931` (shallow clone `git clone --depth 1 https://github.com/jacksonjp0311-gif/phase-attn.git .raw/phaseattn-b668 && git -C .raw/phaseattn-b668 rev-parse HEAD` — MUST re-verify the sha matches before any quote enters a rule; the tree's whitepaper is v9 (seven laws / 12 receipts) and is the authority — early-session public fetches of the PDF returned a stale v8 cache, so author from the TREE, never a fetched copy).
**Target:** `kernel_opt` corpus R1–R4 + F1 face; lanes `rust_perf`/`ane` untouched. Suggestion-only NotBenchable-by-domain/-platform batch (Batch-136/dial9 lineage) — **no GOAT cells owed, asserted per rule**; the win metrics (serving PPL/needle recall on Radeon 8060S) live outside every validator host. **R5 (per-layer spectral water-fill) DROPPED at the verdict (round-1 B7): S_l's own ranking is in-source-falsified on ISWA (X5: ranked Top-2 → 0/10, bottom-2 → 10/10) with one hit — no transferable law; X5 stays a lane-intel caution.**
**Landed commit:** `41c9e7d2` (18 files, 2094 insertions; push `7d323770..41c9e7d2`). **df pair:** 277 Gi avail at claim → 209 Gi at teardown (the 68 Gi movement is co-resident lane churn — the sibling seal gates building/cleaning on the shared box through the same window; this lane's own teardown freed the `.raw/phaseattn-b668` clone + `/tmp/plan668` + the extraction temps, ~1.5 GB class, inside that movement — disclosed per the honesty law).

**Status:** LANDED 2026-12-31 — Batch 648 landed same session (the landing commit is the record; `entries_gpu_234` ×4 + F1 face + the drops; fixtures b668 9/9; G1 full PASS 406/0, stores 1312 rows; df pair in the landing row of `.distill/001_mining_queue_snapshot.md`).
**Lease closed:** glm-5.3-flash@amo (zed-295ba23e), 1798706900, expires 2027-01-02T09:28:20Z — the claimed work LANDED 2026-12-31 (Batch 648, see the Status line); folded 2027-01-02 by the katgpt-rs housekeeping lane per the fold-on-landing law, unblocking the mining head for the live idle-loop fork.

---

## Goal

Convert the verdict's four KEEP candidates + one FACE into corpus entries with original Rust fixtures, proving the proof-path law (fixture + falsifier arm + pre-registered bars per rule) before the first corpus edit. Yield estimate 3 rules + 1 face after ~50% falsification. Lane-intel handoff to riir-infer Issue 1366 is a RECOMMENDATION recorded in the queue line — the owning lane files its own updates (filing-is-not-routing).

## Proof paths (pre-registered, per rule — no rule enters the corpus without its arm)

- **R1 E8-pack+LUT:** fixture = original Rust round-trip over the **shipped native LUT shape — 240 roots = 112 Type-A (±1,±1,0⁶)/√2 (±2 lanes) + 128 Type-B (±½)⁸/√2 (±1 lanes in the int8 representation), each stored as TWO uint32s (8×int8 lanes), 512-entry table = 240 live roots + zero-pad pairs (the Python `e8_256`'s 16 cross-polytope rows are a DIFFERENT form with separately-fitted radii — never mixed in)**, asserting (a) bit-exact pack→decode over all 480 live half-entries (max_err ≤ 1e-9) + defined refusal for idx ≥ 240 (the zero-pad rows decode to exact zeros — the fixture pins BOTH behaviors), (b) **falsifier**: a branchy decode arm (idx-threshold pivot + pair table) must show the divergence count the LUT form removes (modeled branch-count axis, never wall-clock), (c) exhaustive coordinate-domain pin.
- **R2 two-moment equalization:** fixture = synthetic isotropic Gaussian keys quantized by a 4-level Lloyd-Max scalar, asserting the CONTRACTION as a **regression slope** E[(q·k)(q·k̂)]/E[(q·k)²] = α (the naive ratio E[q·k̂]/E[q·k] is 0/0 on zero-mean isotropic keys — never used) AND the logit-variance ratio β²α, AND a planted-needle softmax toy whose **archive-LSE bias optimum — defined as the bias minimizing the archive MERGE-WEIGHT error against the unquantized reference (w_a vs the FP16 reference's), measured in the regime the Gaussian partition estimate holds (moderate σ₀², large N_eff) — agrees with the predicted excess ΔF=(β²α−1)σ₀²/2 in magnitude** (the toy measures its own σ₀; a needle-in-archive RECALL objective is explicitly NOT the toy's criterion — it need not peak at −ΔF; the toy compares its merge-weight optimum with the prediction, never merely exhibits a U-shape). **Falsifier:** β=1 (no equalization) must show the exp(−NMSE·s*) suppression gap at s*=25-class margins; a b=0 arm with β armed always runs (the source's own 26B-vs-31B divergence is the constants-never-transfer warning — the fixture never hard-codes −3..−4.5).
- **R3 KV-invariant certificate:** fixture = adapter masks over module families (Q/O/MLP-only ⇒ certificate true, zero violations; any K/V write ⇒ typed violation list — **the source's own check inspects only `k_proj`/`v_proj` leaves; the fixture's rotary-embedding-adjacent arm is OUR extension and is labeled as such**). **Falsifier:** a K-proj adapter must flip the certificate and name the tensor.
- **R4 pre-RoPE carrier gauge:** fixture = synthetic post-RoPE key stream (planted carrier μ + rotating component), asserting the **ANALYTIC variance ratio implied by the planted carrier/residual energies** (the real-model 3.6–8.5× band is a real-weight measurement — on synthetic data the ratio is chosen by the fixture, so asserting the band is circular; assert the analytic value instead) AND exact softmax invariance of a static mean on non-rotary dims (logit shift cancels). **Falsifier:** post-RoPE direct quantization of the same stream at the same bits degrades the quantization SNR measurably.
- **F1 face:** count-neutral face text on the `online-softmax-streaming` owner (entries_popcorn — the streaming-softmax ALGORITHM rule; gpu_161 is the dispatch-BUDGET law that merely uses the carry, wrong owner per round 1): the two-tier FP16-frontier/quantized-archive exact LSE merge as the archive-side instance; no standalone fixture beyond the owner's existing gates.

## Phase 1 — Setup

### Tasks

- [x] **T1.1** Clone at the pin into `.raw/phaseattn-b668`; verify HEAD sha == `d9477e7c…`; record license; grep-scope hygiene (`.raw` never enters dedup greps).
- [x] **T1.2** Re-run the P1–P7 dedup greps at landing HEAD (verdict and authoring can be days apart); expected: same zero-owner verdicts; any new hit = re-adjudicate in this plan before authoring.
- [x] **T1.3** Read the four source surfaces first-hand (R1 `lattices.py`+WGSL+v9-patch quant/LUT paths; R2 whitepaper §5 (v9 Law IV+VI) + v6/v8/v9 patch LSE/bias sites; R3 `lora.py:120` + `packet.py`; R4 `gauge.py`). Quotes byte-verified at the pin; P113 re-check per lead (all expected PRESENT).

## Phase 2 — Authoring

### Tasks

- [x] **T2.1** R1 entry (`entries_gpu_2xx`) — kernel_opt MemoryAccess-quant; composes gpu_226 (D4) + gpu_137 (codebook rank); NotBenchable-by-platform annotation; fixture `b668_*` per proof path (240-root + zero-pad LUT shape).
- [x] **T2.2** R2 entry — kernel_opt serving-numerics (dispatch-D); NotBenchable-by-domain; fixture per proof path (regression-slope contraction + predicted-ΔF toy; form only, never constants).
- [x] **T2.3** R3 entry — kernel_opt serving-control; NotBenchable-by-domain; fixture per proof path (k_proj/v_proj leaves in-source; rotary-adjacent arm labeled OUR extension).
- [x] **T2.4** R4 entry — kernel_opt MemoryAccess-quant; composes gpu_177 (pre-rotate-once, adjacent); fixture per proof path (analytic ratio from planted energies).
- [x] **T2.5** F1 face text on the `online-softmax-streaming` owner (entries_popcorn; count-neutral, compose-cite, no rule).
- [x] **T2.6** R5 / D1 / N recorded as drops with reasons in the batch record (R5: X5 in-source falsification of S_l's own ranking; D1: QSA-specific; N: training-track consumer-thin).

## Phase 3 — Gates (standing)

### Tasks

- [x] **T3.1** `fixtures/b668_*.rs` standalone-compiled AND executed pre-entry (debug AND -O, zero warnings); every rule's falsifier arm must RED its rule when removed.
- [x] **T3.2** G1 cascade `kernel_goat_g1 --full --emit-status` rides the landing (the Issue-260 standing rule); store re-emitted.
- [x] **T3.3** `pins_manifest --write` (kernel_opt count moves only by landed rules; faces count-neutral) + the count web one-landing (AGENTS + README + .docs dated arc + in-test literals).
- [x] **T3.4** Lib + corpus tests at the posture; clippy `-D` ×3 postures; retrieval floors HELD (31/0) — no re-pin.
- [x] **T3.5** fmt bare-per-file; dual_allocation 0/0/0 pre-push; numbering gate.

## Phase 4 — Records + teardown

### Tasks

- [x] **T4.1** Research 663 Status line updated (DISTILLED → LANDED per outcome, demotes recorded same-commit per the ungoat law).
- [x] **T4.2** Queue snapshot: landing row appended (rules, faces, drops, gates, teardown line).
- [x] **T4.3** Lane-intel recommendation reiterated in the landing row (Issue 1366 deltas — the owning lane acts, we never edit it).
- [x] **T4.4** `rm -rf .raw/phaseattn-b668` + `/tmp/plan668` at the landing commit; df pair in the row.
