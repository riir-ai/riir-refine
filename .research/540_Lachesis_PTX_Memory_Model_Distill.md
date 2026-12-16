# Research 540 — Lachesis (PTX formal model) distill verdict

**Status:** DISTILLED — pending owner decision

## Source + provenance

- **Blog:** https://p-b-p-b.github.io/blog/2026/lachesis-part-1/ — "Lachesis: Proving GPU kernels in Lean (Part 1)", 2026-12-15, Bo Peng, Wenhao Chai, Zhifei Li. POST-ONLY, the URL is the pin (the B353/B363/B413 precedent). Inspected 2026-12-16.
- **Repo:** github.com/builtin-pb/lachesis — shallow clone `.raw/lachesis` at PIN `bff6b9f7802ff73a7f4776241f99f93f0fa5f50b` (10 commits, 58★, 5 forks; `.raw` removed at this recording commit — quotes re-verify at the batch lane's T0 re-clone).
- **License:** Apache-2.0 (LICENSE) + NOTICE with per-file third-party licenses: NVIDIA CUTLASS BSD-3-Clause + FlashAttention BSD-3-Clause (kernels/fa4-*, hardware/tests/minitwins) + Triton MIT (hardware/tests/minitwins/py) + TransformerEngine/FlashInfer/SealKV/quack Apache-2.0 (the compiled-PTX kernel artifacts). Transcription-only posture — our fixtures are always original Rust reproductions; the outbound-PR lane is EMPTY by construction (every mechanism is the source's own landed decision or finding).
- **Read:** `README.md` (the proved kernels + build), `DETAILS.md` (results, the FA4 error-bound methodology, the 11 small-kernel patterns, the litmus-test protocol), `Lachesis/README.md` (model design, the trusted-modules law, SURFACE.md pointer). **UNREAD:** the Lean model itself (~1,900 lines), `SURFACE.md`'s 65 marked departures, the litmus bodies, `kernels/index.json` — re-read rows in Plan 540 T0.
- **Prior contact:** arXiv:2610.08378 counted in `.research/258_arxiv_walk14_closeout.md` (2026-10-13) — never distilled; the Dec release (blog + repo) is the new material.
- **SealKV spelling check (verdict rider 6, EXECUTED this session from the repo NOTICE):** SealKV = Dao-AILab/sealkv-kv-quant-inference @ c8b0bc8c, "Copyright 2026 The SealKV Authors", Apache-2.0 — a third-party KV-quant inference project, UNRELATED to the fleet's `seal-*` game repos. Recorded here so no provenance text ever links them.

## What the source is

A Lean 4 formal model of NVIDIA's PTX (the language every NVIDIA GPU kernel compiles to) with a checker (`evtchk`) that decides small litmus programs against it. The authors filled the PTX manual's ordering gaps by asking what the hardware does, validated each reading with 1,600+ litmus tests on A100/H200/B300, and proved 5 production kernels race-free/fault-free/hang-free within explicit error bounds: FlashAttention-4's forward and causal-with-CLC kernels, TransformerEngine's FusedAdam, SealKV's narrow merge, FlashInfer's DeepSeek-V3 router. They report 26 bugs found in FBGEMM/CUTLASS/FlashAttention/FlashInfer/SGLang/Triton (the motivating one: FBGEMM's `bf16_fast_gemv` split partial-sum race, ~1 wrong result in 70 at tuned shapes). Model honesty disclosed by the authors: two known gaps (load-buffering fault paths judged clean; warp-divergent `bar.sync` admitted), 65 deliberate departures from the manual marked in code, refusal-by-name for unsupported constructs (wgmma, function calls, sparse/block-scaled tcgen05).

The BLOG is the graded surface — it carries the hardware-semantic findings in author-prose with measured litmus rates. The Lean model itself is NOT mineable (a formal semantics is not a fix-space; mining it would grade unread text).

## Verdict

Delegated-owner gate PASSED: round 1 **AGREE**, session `1d9bb20c-f86c-486c-9758-45b2b7b27dc8`; closing call AGREE, session `47f2d93d-7648-4d4f-9e89-62c37eb6d7a1`. Seven binding riders folded (each an obligation in Plan 540's pre-registered gates and the rules' wording):

1. **Three-way provenance split per rule** — spec-mandated (the manual says it) / model-reading (Lachesis fills a gap) / hardware-observed-only. K1 must NOT read "the spec is silent" until T0 has the exact PTX-manual cross-proxy quote; interim wording: "spec-required (cross-proxy), hardware-witnessed (~1-in-10 stale words without it)".
2. **Hardware scope named in every rule** — A100/H200/B300 (sm_80/90/100) as author-reported + "not re-measured in-fleet (no NVIDIA box)"; all numbers provenance, never bars.
3. **T3 fixtures are PROTOCOL MODELS** — Rust threads/atomics on ARM prove the protocol's logic, never GPU behaviour; a green ARM fixture is never cited as hardware evidence.
4. **K4 DECIDED: folded into K2** as its model-reading row (class per rider 1) — no face-or-drop remains.
5. **M1 NARROWED to the delay-control atom** (order-vs-latency attribution); the control-must-fire law is cited as existing fleet law (the canary rule + `proof_negative_test.sh` + gpu_162's recorded mvm litmus-mutant practice), never restated.
6. **SealKV spelling check at T0** — done this session (above); T0 copies the check into the batch record.
7. **Profit axis corpora-only** (kernel_opt + rust_perf); the 4090 PTX-dump-and-check follow-up stays NAMED-NOT-FILED (no issue).

**YES B− corpus (mixed kernel_opt + rust_perf transcription batch, STAGED plan-first — Plan 540; nominal Batch window re-derives at claim) / lane-intel MEDIUM-LOW (no open issue moves, no scored league row — correctness not perf; FV-method corroboration recorded-not-filed per the InVeil/Research-536 precedent) / product-coverage: family EXTENSION — the CUDA fence/proxy/scope family gains its SEMANTICS tier (what a scope means on the machine; when a scope orders nothing), none of the mined CUDA sources carried it / procedure NO.**

## Ranked candidate table (rider-adjusted grades)

| id | rule | domain | grade | provenance class (rider 1) | zero-owner axis |
|---|---|---|---|---|---|
| K1 | `proxy-fence-before-arrive-makes-arrive-mean-done` | kernel_opt | B+ | spec-required (cross-proxy) + hardware-witnessed — T0 pins the manual quote | arrive semantics (in-line vs done) |
| K2 | `release-scope-must-include-receiver-thread` | kernel_opt | B+ | spec-mandated (PTX's scope rule) — the blog supplies the machine meanings + measured rates | scope-inclusion + machine meanings |
| K3 | `copy-signal-carries-only-the-copy` | kernel_opt | B | spec-mandated (the copy's signal orders the copy's own writes) — T0 pins the text | signal-carrier scoping |
| K4 | folded into K2 as the model-reading row (rider 4) | — | — | model-reading (which thread performs a cross-cluster TMA copy's release) | — |
| M1 | `fence-effect-attributed-by-equal-delay-control` (narrowed, rider 5) | rust_perf measurement-honesty | C+ | hardware-observed methodology (author practice) | order-vs-latency attribution |

Candidate content:

- **K1 — the in-line-vs-done law.** An mbarrier arrive with `.release.cta` means the thread's prior accesses are IN LINE at the SM's single memory unit, not DONE — sufficient for same-block consumers (they join the same line and wait behind), insufficient for the TMA/async proxy (bypasses the line entirely) or cross-SM cluster links (served without regard to the line). The blog's measured case (the TMA ring): readers arrive on the empty mbarrier (`.release.cta`, the PTX-correct default) → the producer commands the TMA refill → ~1 word in 10 loaded from the NEXT tile with smem busy; `fence.proxy.async` before the arrive → zero. Machine meaning: the proxy fence holds the thread until its in-line accesses complete, so an arrive after it means "done". The CUDA programming guide's writer-only-fence example is the anti-pattern witness (the second fence is the easy one to miss).
- **K2 — the scope-inclusion law + machine meanings.** A release and an acquire synchronize only when each one's scope includes the other's thread — a `.cta` release/acquire between blocks orders NOTHING (96% stale plain-flag reads on B300 with the writer fixed; 44% stale reads through cluster links with a `.cta` release into another block). Machine meanings carried in-rule: `.cta` release/acquire = nothing extra beyond compiler ordering (in-line sufficiency); `.cluster`/`.gpu` release = wait for the writer's earlier writes to reach the L2; `.cluster`/`.gpu` acquire = drop the reader's stale L1 copies. K4's model-reading row rides here: the TMA's writes and signal are performed in the block whose shared memory they land in — within the destination's `.cta` scope — so the destination's default `.cta` wait suffices for the copy itself (the model's reading of a manual ambiguity, hardware-confirmed: zero stale words).
- **K3 — the carrier law.** Waiting on a TMA copy's mbarrier signal tells the waiter about the COPY's writes and nothing else — the issuing thread's earlier writes are NOT carried (B missed A's earlier global write in ~48% of reads even with a cluster-scope wait + fence in B; a proxy fence in B does not help — the order must START in A, only A can wait for its own writes). Fix: the issuer releases BEFORE the copy at a scope reaching the receiver (a release fence before the copy makes the copy's signal carry it); the receiver acquires at that scope.
- **M1 — the delay-control atom (narrowed).** When a fix's mechanism is order (a fence) rather than latency, attribute it: run a plain delay as long as the fence and show the delay alone does NOT produce the fix. The broader control-must-fire law is EXISTING fleet law — cited, never restated: the canary rule ("an arm is only a canary if its own perturbation REDS it"), `katgpt-rs/scripts/proof_negative_test.sh` (perturbation arms prove spec tests catch errors), gpu_162's in-rule recorded mvm practice ("a litmus that cannot fail proves nothing... every property has at least one mutant that must be caught" with measured detection counts). The blog's blind rounds (freeze verdicts before the hardware runs) corroborate the one-frozen-read law — recorded, never landed.

## Dedup-grep evidence (run at landing HEAD this session, 3+ vocabularies per candidate)

- `(?i)proxy` over kernel_opt → gpu_172 `proxy-causality-fence-elision` (owns the ELISION regime + the generic-STORE input-staleness pole — K1 owns the complementary generic-LOAD in-flight + arrive-semantics pole; two-regime compose, adjudicated in-rule), entries_gpu_169's CLC lane-0 async-response rider, entries_gpu_101/11/132/15/151/157/173 unrelated senses. Zero owners on the arrive-semantics axis.
- `(?i)mbarrier|arrive|acquire|memory.?model|happens.?before` → gpu_106 `mbarrier-staged-in-structural-padding` (WHERE barriers live — placement axis), gpu_141 init-phase family (barrier LIFECYCLE), gpu_169 CLC (single-lane async-response ownership), gpu_09 `stripe-sms-l2-semaphore-reduce` (acquire-spin USAGE), gpu_118 `relaxed-spin-acquire-confirm-metadata-flag-wait` (two-tier wait protocol), gpu_162 `version-snapshot-reader-before-next-publisher` (version-coherence edges). None owns scope-inclusion semantics or arrive machine meaning.
- `(?i)\btma\b|cp\.async|async.?proxy|tensor.?memory` → gpu_09 cpasync ring + the TMA-vs-cpasync crossover rider, `tma-single-issuer-bulk-tile` (producer-side mbarrier lifecycle), gpu_172. None owns the reader-side proxy-fence placement law.
- `(?i)scope.{0,40}include|synchronizes.{0,20}only|\.cta\b|\.cluster\b|\.gpu\b|threadfence` → the acquire/fence usage sites only (stripe-sms, page-reuse, lazy-rollback commit points). Zero owners of the scope-inclusion law; B430 `compute-to-compute-narrow-barrier-transfer-guarded` owns barrier-SCOPE CHOICE for cost — different axis, compose.
- rust_perf measurement-honesty family → entries_08 `aa-control-prices-the-fidelity-instrument` (comparator noise; compose), entries_116 R6 `on-disk-layout-check-proves-the-clone-happened` (prove the mechanism ran — adjacent axis), B109/B181/B182/B186/B518/B510/pico R12 the absent-work/loud-zero class (different axes). Zero rule-id owners of the delay-control axis.

## GOAT axis: empty by construction

Every candidate is correctness/synchronization/measurement-honesty — no latency axis the Pareto validator prices. The magnitudes are corruption FREQUENCIES (1-in-70 wrong results; 96%/44%/48% stale-read rates), never perf bars. The Batch-136 annotation class: all suggestion-only decision content, bench_spec None, never a demotion.

## Lane mapping (mandatory output)

- **No open issue moves; no scored league row** (correctness, not perf).
- **FV-method (recorded-not-filed, the InVeil/Research-536 precedent):** the litmus/control methodology corroborates the fleet's own practice — `proof_negative_test.sh`, the canary law, the G5-parity discipline. Corroboration, not a filing.
- **Named-not-filed follow-up:** the fleet's 4090 CUDA kernels could in principle be PTX-dumped (`-ptx`) and judged by Lachesis's checker. Doubly parked: no open correctness lane exists, and the 4090 is DEAD per the standing Temporary note. No issue filed (rider 7).
- **Product coverage:** family EXTENSION — the corpus's CUDA fence/proxy/scope rules all carry usage-side decisions; this source brings the SEMANTICS tier. No famous-lib family seeded.

## Procedure axis: NO

The repo's own auditor reading path (Lachesis/README.md §"Reading path for an auditor") is the upstream procedure of record; no fleet task trigger overlaps; a skill would restate the plan (the direction-inversion law).

## Yield estimate

2–3 rules + 1 face after ~50% falsification (K1/K2 near-certain; K3 strong; M1 drop-or-face at authoring against the recorded mvm/aa-control density).

## Caveats

1. All hardware readings author-reported on A100/H200/B300 — we cannot rerun (no NVIDIA box; the 4090 DEAD). Provenance-never-bars; falsification at the batch lane is by reading, not re-measurement.
2. PTX/NVIDIA-only scope — our GPU surfaces are Metal/CubeCL; home-firing is thin (the mined CUDA sources' consumers + a future 4090 lane). Profit axis corpora-only (rider 7).
3. The Lean model itself UNREAD (~1,900 lines; SURFACE.md's 65 departures unverified; two author-disclosed gaps: load-buffering fault paths, warp-divergent `bar.sync`). The rules grade from the blog's hardware table + DETAILS.md + the litmus narrative; T0 re-read rows bind.
4. The blog is POST-ONLY — its URL is the pin; the repo clone gives litmus file names + DETAILS; quote re-verification at the batch lane's T0 binds (the pin can move — 10 commits, fresh repo).
5. M1's novelty is the weakest row — the discipline is formulated in-corpus (gpu_162's recorded mvm practice) and practiced fleet-side; the claim is narrowed to the delay-control atom with drop-or-face pre-registered.

## Queue slot

Plan 540 staged plan-first, UNCLAIMED — the claim rides the authoring lane's allocation commit. Queue line: `.distill/001_mining_queue_snapshot.md` (2026-12-16 delta row). Highwaters 539→540 this commit; dual_allocation_gate run pre-allocation (0 findings) and re-run pre-push.

NOTHING INVENTED — every quote read at the live blog or the pinned clone this session; every corpus claim a live grep this session; the verdict negotiated before any file was written.
