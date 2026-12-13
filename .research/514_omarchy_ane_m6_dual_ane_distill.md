# 514 — joshuawarren.com dual-M6-ANE Linux blog distill (omarchy-ane surface, FIRST visit)

**Status:** DISTILLED — pending owner decision (verdict-only recording, zero corpus edits this unit; the batch stages plan-first as `.plans/486_omarchy_ane_m6_dual_ane_batch.md`).
**Date:** 2026-12-13 (post fetched in full this session; omarchy-ane reachability verified via `git ls-remote`)
**Session:** zed@m3, epoch 1797180k; verdict gate session `4e093b8b-6415-4c2f-b33c-d40630183234` round 1 **AGREE** (3 conditions folded — see §Conditions).
**Queue slot:** nominal Batch 508+ window (re-derives at claim per the snapshot convention; disjoint from the live amo claims Plans 478/481-s2 — different sources).

## Source

`https://joshuawarren.com/blog/qwen4-35b-dual-ane-m6-linux/` — "Running Qwen4-35B-A3B across all 41 layers on dual M6 Neural Engines under Linux" (Joshua Warren, 2026-12-11). **POST-ONLY**: the URL is the pin (the B353/B363/B413 + Research 433 precedent — this author's mlx-vulkan post already graded YES B− through this same shape and landed as Batch 430). Companion surface: `joshuawarren/omarchy-ane` — the Linux ANE driver fork the post's PRs (#734/#735/#737/#738) and commit `8e5cb999` live in; reachable from m3 (`git ls-remote` HEAD `1ed144b0560be8b287f6feb9fd77c094e2585e96`), license **UNVERIFIED** (batch T0 pins). First visit: zero `omarchy-ane` rows in the queue snapshot (grep recorded this session); the author's ecosystem is known (omarchy-mlx, Batch 430 / Research 433) but this repo + this post are new surface.

The post live-fetches clean (2026-12-13). Every section read at the verdict: the residency table (41 resident vs 36+5-streamed × batch-1/batch-8), the doorbell arithmetic, the PR summaries, the kernel-module crash narrative, the IOVA sweep, the llama.cpp wiring + weight-verification + compiler-bug disclosure, and the "where the next speedup lives" close. Nothing unread in the post. UNREAD (re-read rows at batch T0): the omarchy-ane tree, the four PR diffs, the three companion posts (hybrid-NE draft head, M1 pipeline, M6 sharding).

## The pinned claim (one sentence)

The post's mineable core is three decision-content laws — a resource-window aliasing that masquerades as a hardware cap until handles are isolated (disjoint 16 MiB IOVA windows admitted 144 resident programs where shared windows walled at 16/116, with the true cap+1 failing clean and typed), symmetric dual-engine sharding of one stacked gate/up graph (two K-tiles, one per identical engine, host-side half-sum, 48→6 calls per layer), and corrupt-stage skip-to-CPU partial admission (2 of 41 layers routed back, 39 stayed resident with coherent output) — plus a second-generation magnitude corroboration of the landed per-call-floor law (H18 ~300 µs doorbell vs ~32 µs tile compute; 96% of batch-1 decode is ioctl/DMA dispatch, not silicon).

## Verdict

**YES B− corpus (ane + rust_perf measurement mixed transcription batch, STAGED — plan-first) / lane intel MEDIUM (league non-scoring reference class + omarchy-ane = the queue's first direct Linux-ANE driver source + the H18-vs-M2 generation wall) / product coverage NONE-major (deepens the ane family — its next source after liquidcodec/anemll/mlx-serve/ane-cgtools) / procedure NO.**

Route: `ane` domain for the ANE host-orchestration candidates (R2, R3, R4, R5); R1 is a routing DECISION the batch lane pre-registers (ane vs rust_perf measurement-honesty — the sink is the ANE program-retain loop but the law generalizes to any handle-windowed accelerator residency; the lane decides, both routes are dedup-clean). The tempting-wrong domain for R1 is none; the tempting-wrong read for R2 is kernel_opt — no, this is ANE host placement, kernel_opt is GPU kernels.

### Dedup evidence (greps at HEAD `43ce105ac` 2026-12-13, 3+ vocabularies per axis, both domains)

| Vocabulary pair | Result |
|---|---|
| doorbell / fewer-bigger / prediction-gap | `ane-prediction-gap-fewer-bigger-calls` **LANDED** (B376, corpus.rs:1156) + the free-width face (B399) — owns the per-call floor axis. The post's doorbell atom is R5 (face), never a rule. |
| corrupt / parity / skip-to-CPU / stage-parity | `ane-stage-parity-gate-cpu-vs-ane-same-model` **LANDED** (B376, corpus.rs:905) — owns DETECTION. R3 is its remediation twin (face-default). |
| resident / retain / evict / free | the residency-billing families own weight/output residency (`one-program-many-functions`, `ane-compile-cache-cap` ~260 MB/program rebuild, `ane-runtime-copy load bill`, `ane-host-output-pool`) — R4 is adjacent (face-default): the post's atom is the explicit retain/FREE lifecycle cost (~25 ms/program teardown+unmap; streaming 5 layers ≈ +4.5 s/pass vs 49.98 ms resident), a per-pass cycling axis the eviction/rebuild rules do not own. |
| iova / cap-wall / disjoint-window / firmware-cap / misdiagnosis | **ZERO owners** in ane AND rust_perf (the only hits: disjoint stack arrays entries_48, disjoint file sets entries_29, disjoint ranges entries_103 — all unrelated; the reviewer's independent grep added the Issue-232 `consumed_window_ledger` "disjoint window proceeds" fixture — Elo replay windows, a different axis). R1 CLEAN. |
| dual-engine / ktile / stacked / two-engine | **ZERO owners** in ane. `ane-split-share-per-silicon` owns ANE↔GPU split CALIBRATION (a different axis — compose); `ktile64` is riir-infer Metal GEMM tile geometry (different substrate). R2 CLEAN. |
| ioctl / dispatch-boundary / driver overhead | zero owners; corroborates `ane-prediction-gap`'s floor axis only (R5). |

omarchy-ane first-visit confirmed (0 queue rows). The reviewer's independent dedup greps (verdict session) confirmed all three cousins landed and R1's vocabulary unowned.

### Ranked candidates

| # | Candidate | Source section | Grade | Notes |
|---|---|---|---|---|
| R1 | `cap-wall-repro-under-disjoint-resource-windows` (working id) | "Measuring the 144-program firmware ceiling" | **B+ LEAD — measurement-honesty decision content** | The law: a program/handle-count ceiling read from repeated failures under a SHARED resource window may be window aliasing, not the hardware/firmware cap — re-run each handle in its own disjoint window before declaring the cap; the real ceiling admits more (144 vs the 16/116 walls); **the TRUE cap+1 fails CLEAN and TYPED** (EIO every time, `dmesg` clean, all 144 retained programs still ran after the sweep) — the typed-clean-failure witness is the load-bearing half, not the bigger number. Regime: handle-windowed accelerator residency (ANE programs, CUDA contexts, compute-unit pools). Anti-regime: failures that carry a typed window-clash error already (the diagnosis is done); caps that reproduce under disjoint windows (the cap is real — declare it). Upstream-state: PRESENT at their pin (their own landed fix — `omarchy-ane` #738 raises `ANE_H18_RES_HARD_MAX` 64→160 after the sweep; decision content, never a PR). **Gate condition 1:** the fixture must rebuild BOTH halves of the witness — the aliased wall MOVES when windows are isolated AND slot N+1 fails clean+typed; if the fixture only shows "more programs fit", R1 demotes to a face. |
| R2 | `dual-engine-ktile-stack-host-half-join` (working id) | "From about 1 tok/s to 111 tok/s" | **B− ane placement decision content** | Stack gate+up into one [1024, 2048] matrix compiled as two [1024,1024] K-tiles, one per identical engine — both run gate and up in ONE call window; host sums the halves and re-splits gate/up; two [1024,512] N-tiles split the down step. The regime IS the decision content: identical engines + the per-call doorbell floor (~300 µs vs ~32 µs compute) making call-count the bound + the two REJECTED alternatives as falsifiers (runtime-weight programs refuse at compile — `mil-hwxc` rejects non-constant rank-2 weights with `h18.unsupported-program`; 3-call layouts fall outside the H18 parity envelope — `slice_by_size` and K=2048 both out; 4 programs/layer is the real floor). **Gate condition 2 (pre-registered falsifier):** the host half-join is price-isolated by the fixture — the post bundles it into the 37 tok/s cell; if the join cost ≥ the dispatch saving at batch-1, R2 becomes a face on `ane-prediction-gap`. Composes `ane-split-share-per-silicon` (ANE↔GPU calibration — different axis) in-rule. |
| R3 | `corrupt-stage-skip-partial-admission` (working id) | "One bonus compiler bug" | **FACE-or-thin on `ane-stage-parity-gate-cpu-vs-ane-same-model`** | The gate owns DETECTION; this is the remediation twin — a numerics-corrupt stage (milc corrupted ONE column in 2/41 layers: layer 14 column 233, layer 38 column 9) skips to CPU while the remaining 39 stay resident, output stays coherent, the degradation is LOUD and the parity census names the skipped stages. Promoted to a rule only if the partial-admission predicate separates from the gate (gate condition 3 posture); face-default. |
| R4 | program retain/free lifecycle cost | "All 41 layers resident vs streaming five" | **FACE-or-thin** | free ≈ 25 ms/program teardown+unmap; streaming 5 layers ≈ +0.9 s/layer ≈ +4.5 s/pass vs 49.98 ms resident pass — the residency-over-streaming placement law's magnitude. Adjacent to `ane-compile-cache-cap` (eviction/rebuild axis) + `one-program-many-functions` (residency billing axis); the per-pass free/retain CYCLING axis is unowned — face-default, thin-rule only if the batch lane wants the lifecycle rule. Quote vintage: the 25 ms number is H18-firmware-dependent. |
| R5 | CORROBORATION + magnitude face on `ane-prediction-gap-fewer-bigger-calls` | doorbell arithmetic + the batch table | **count-neutral face, never a rule** | H18/Linux doorbell floor ~300 µs/call; tile widening 1024 + S=8 batch rows cut 48→6 calls per layer; tile compute ~32 µs; batch-1 decode = 96% ioctl/DMA dispatch (4 ioctls/layer ≈ 0.9 ms vs 0.15 ms CPU/SME2 shared-expert math) — the per-call floor's SECOND-GENERATION magnitude vs our M2/macOS 0.11–0.23 ms gap (consistent order, generation-consistent). Fold into the rule's notes/census face. |
| D1 | kernel-module ABI arity fault | "The three-day kernel crash" | **DROP → lane intel** | `CONFIG_SLAB_BUCKETS`/`KMALLOC_PARTITION_*` changed `__kvmalloc_node_noprof` arity 4→6; the local module's 4-arg call put `x1=1` into the `kmem_buckets*` slot (fault 0x59); fix = match the union kernel `.config` + verify the emitted call is byte-identical. C-kernel class, no Rust-shaped bounded fix-space in any domain — recorded for the omarchy-ane follow-up verdict. |
| D2 | async overlap working-but-not-moving | "async CPU plus Dual-ANE overlap" | **DROP → measurement note** | submit-to-join 0.4–3.4 ms, join wait 0–0.5 ms, decode unchanged at 14 tok/s vs 25 host-only — the overlap SUCCEEDED and the bottleneck moved; the honest-read note rides R5's face. |
| D3 | 144-slot ceiling + 62 free slots | the sweep section | **DROP → record** | residency arithmetic, never a rule. |

Yield: **2 rules + 2–3 faces after ~50% falsification** (R1 + R2 the rules, both carrying their gate conditions; R3/R4 face-or-thin at the batch lane's T1; R5 face certain).

### Conditions (verdict gate, session `4e093b8b-6415-4c2f-b33c-d40630183234`)

1. R1 demotes to a face if its fixture cannot rebuild the TWO-PART witness (aliased wall moves under isolated windows + slot N+1 fails clean and typed) — "more programs fit" alone is not the rule.
2. R2 carries the pre-registered host-half-join falsifier (price-isolated; join ≥ dispatch saving at batch-1 ⇒ face on `ane-prediction-gap`).
3. Batch T0 pins the omarchy-ane license + HEAD `1ed144b` + the PR diffs (#734/#735/#737/#738, commit `8e5cb999`) before any rule moves past staged; license still unverified at T0 ⇒ decision-content-only (no code-shaped fixtures copied from the driver).

### Lane intel (MEDIUM)

- **League: NO scored row moves.** M6 + Linux + omarchy-ane is a NEW non-scoring reference class — our league boxes (m5ultra/amo/bmo) are macOS; an M6/Linux ANE cell can never be scored here. Reference-row posture only: absolute tok/s (20/37/111) is provenance, never headroom; the same-box league law owns any comparison.
- **omarchy-ane = the queue's FIRST direct Linux-ANE driver source** — a follow-up source candidate for its own verdict (C kernel driver + userspace host; the transcription law applies; fold-in at the batch T0 or a separate activation per the lease law).
- **Generation wall (non-negotiable):** `katgpt-core::ane_m2_numerics` is generation-pinned `M2H14g` and refuses other generations at compile time. The post's H18/M6 facts are reference-only and are NEVER interpolated into the M2 pin — the doorbell corroboration (R5) is a magnitude-comparison line, never a constants port.
- The H18 doorbell corroborates `ane-prediction-gap`'s floor axis at a new generation (fold at R5).

### Product coverage

**NONE-major.** Deepens the ane family (its next source after liquidcodec / anemll-forge / mlx-serve reference.md / ane-cgtools); no famous-lib family seeded; no follow-up pool owed.

### Procedure axis

**NO.** The post is a build/report, not an agent-executable procedure; the drive is the queue line + the omarchy-ane follow-up candidate. No skill authored or amended (the stacking law: nothing to stack onto — no standing skill owns Linux-ANE bring-up).

## Caveats

- **Post-only + self-reported:** every number is the author's own cell on one M6 box (`7.3.0-m6-union+`, Omarchy Linux) — provenance, never bars; the omarchy-ane repo + PR diffs are the verification owed at batch T0 (license UNVERIFIED today).
- **Generation + firmware-version sensitivity:** H18 doorbell/teardown/parity-envelope constants are firmware-version-dependent — quote vintage pinned at T0 if any number is quoted in-rule.
- **Fast-moving surface:** omarchy-ane HEAD will have moved by batch time — re-pin + quote re-verify at T0 (the standing law).
- UNREAD residue (re-read rows in Plan 486 T0): the omarchy-ane tree, the four PR diffs, the three companion posts (hybrid-NE MTP draft head on ANE — that one may carry its own specdec-lane intel worth a follow-up; M1 pipeline; M6 sharding).
- The post's `qwen4exp.cpp` llama.cpp integration is upstream-adjacent (llama.cpp watch surface) — no corpus rule from it this pass; the 96%-dispatch finding is the R5 fold.
- No `.raw/` clone this session (ls-remote only) — nothing to tear down.

NOTHING INVENTED — every quote read at the live post this session; every corpus claim a live grep this session; the omarchy-ane pin from a live `git ls-remote` this session.
