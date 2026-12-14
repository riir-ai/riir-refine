# Research 519 — Distill verdict: lotar/dunno-engine

**Status:** LANDED — Batch ~522 (Plan 498) landed 2026-12-14, commits `1953ef93b` + `5eab1098e` (zed-b522@m3): R1/R2/R3 rules + R4 rule + 5 faces + PI records, all three verdict conditions discharged, fixtures b522 17/17 standalone debug AND -O, full lib 4185/0. T0-surfaced staged atoms CONSUMED by the follow-up slice — Batch 523 (Plan 499, zed-16b75719@amo, landings `b54b8d48` + `990a1151`, same day): S1 → `vmm-usage-counter-charges-physical-not-mappings` [MemoryAccess], S2 → `adaptive-block-scale-evaluates-declared-candidates-by-mae` [Compute], S3 → the count-neutral face on gpu_77 (the per-pair specials fallback — the exhaustiveness half of the B227 pairing rider; the pairing mechanism itself was already owned); the adaptive-think ladder stays product-class recorded-not-filed. kernel_opt 1229 → 1231. (was: DISTILLED — pending owner decision) (verdict gate PASSED: delegated-owner round 1 AGREE, session `d5bae679-806b-41de-bc27-03898f0f5e57`, 2026-12-14; three binding conditions folded into Plan 498 T0/T1 as gates)

**Source:** github.com/lotar/dunno-engine — DUNNO Engine (Deep Unified Neural Network Optimizer) v1.0.2. Inspection 2026-12-14 (m3, zero cargo, zero GPU). Clone `.raw/dunno-engine`, PIN `2f7bcb8de6b3625740947993c08d28fb73c8cdc4` (tip at clone), **Apache-2.0** (in-tree LICENSE + NOTICE with full upstream attribution), REMOVED at the verdict commit; re-clone + re-pin at Plan 498 T0.

## Verdict

**YES B− corpus** (mixed transcription batch — kernel_opt GPU atoms + rust_perf serving/proxy atoms + sec faces; staged plan-first Plan 498, UNCLAIMED; nominal Batch ~521 window) / **lane intel MEDIUM** / **product coverage NONE-major** / **procedure NO**.

## Source shape

A serving-recipe/config stack over a fork lineage: 23 CUDA patches (`0054`–`0085`, Zig/CUDA authored by DUNNO on pinned TensorFold `dc2ca8a1` + MiaAI-Lab `0001`–`0050`) + 4 Metal patches (`0001`–`0004` on `ashhart/TensorFold@40c4595f9`) + a 9,816-line Python OpenAI-compatible proxy (`proxy/dunno_proxy.py`) + a standalone KL numerics-verification harness (`benchmarks/verify_numerics_kl.py`, 32 KB) + benchmark/swebench/colab lanes. **The mineable surface is DUNNO-authored code, not the mined TensorFold base** — every patch content line is new over the upstream; the upstream lineage (TensorFold + Mia) is separately mined/watched and stays out of scope. Language Zig/CUDA/Metal/Python — the transcription law applies; fixtures are always original Rust. Serving-recipe-class caveat applies to the `.env`/config surface (graded on the lane axis), but the patch+proxy code carries real decision content. Completeness: full docs (BENCHMARKS/RECOMMENDED_ENV/VERSIONING/CREDITS/NOTICE), SHA256SUMS patch manifests, 2,875 Zig unit tests claimed, offline Python test suites — NOT WIP. Young fast-moving (v1.0.0→v1.0.2 arc); every number self-reported on their boxes — provenance never bars. FIRST VISIT (grep `.distill/` for "dunno" = 0).

## GOAT axis — EMPTY by domain

Every win metric lives in CUDA sm_120 / Metal 4 / serving runtimes the validators cannot host (`kernel_verify` is a STUB; no sm_120 validator; the Metal arm would need the served model — a 26B looped MoE NVFP4, arch-blocked per the maya-inkling classification and reference-row posture). Criterion-1 domain-failure class → per-rule `NotBenchable` annotations, the Batch-136 precedent; grade on decision content × novelty × dedup × yield. Exactness is abundant (SHA-256 bit-exact posture throughout, `100% temperature=0.0 SHA-256` parity claims, 0-ULP chunk modes) and magnitudes are stated (2.08–2.14× attn_sliding, 89.45× compaction TTFT, 10.89× pread restore) — but none benchable here.

## Ranked candidates (all UPSTREAM: present at the pin — their own landed decisions; outbound-PR lane empty by construction)

| # | Pattern | Source | Grade | Notes |
|---|---|---|---|---|
| R1 | `sliding-V2` 4-warp collaborative decode reshape | `patches/0071-v6k-sm120-sliding-attn-decode.patch` | **B+ LEAD** (adjacency gate at T1) | Eliminates 3/4 idle warps on tiny decode tiles (total 3..24 pairs), smem 68→37.25 KiB (2 CTAs/SM), 64-key split-KV (144→1152 CTAs) + 256-key 0-ULP bit-exact chunk modes, env ladder default-ON ≥96 SMs. kernel_opt Dispatch. Dedup: split-KV family (gpu_179 split-COUNT keying / gpu_18 route / gpu_117 ladder) own count/route/ladder axes, NOT the idle-warp reshape; "warp collaborative" corpus hits read = spill law (gpu_44) + verify-warp-specialized (gpu_48) — different mechanisms. **VERDICT CONDITION 1: settle vs gpu_44/48 at T1 before authoring; demote to face if the reshape is occupancy recovery the spill/occupancy law already states.** |
| R2 | self-healing CUDA-graph cache | `patches/0075-v6l-fix-graph-not-permitted.patch` | **B, face-or-rule** | Typed capability-refusal recovery: `GraphNotPermitted`/`OutOfDeviceMemory` → sticky per-key un-holdable + eager fallback + warn-once + counted `graph_refusals` (≤4 or %64) + WIDE_GRAPH_CAP 48 (clamped [0,256]) + evict-before-capture. kernel_opt. Adjacent: gpu_149 (derived-coverage + counted fallback), gpu_57 (LRU/cap), gpu_08 (identity-keyed retention) — **THIS owns the typed-capability-RECOVERY arm none carry**; face-or-rule at T1. |
| R3 | PGMD provenance-gated majority lock | `patches/0084-pgmd-and-answer-loop-guard.patch` (sample.cu) | **B−** | Sampling-time majority emission gated by pad provenance bits (`lock_any` x1-if-p1≥0.5; `lock_if_token` XSCRIBE), 100% bit-exact off, opt-in `DUNNO_PGMD=1` (+1 pass, 5.3× fewer minority draws source-reported). kernel_opt/serving. Dedup: "majority\|quorum" kernel hits = determinism prose contexts, no owner; adjacent to specdec-gate families (compose cites). Plus the same patch's answer-phase loop guard (`long_loop.zig` + 144-line tests — agent-loop safety, likely annotation/record). |
| R4 | proxy stale-reasoning compaction trio | `proxy/dunno_proxy.py` | **B−** | 210K watermark-quantized stale-reasoning compaction (nested `wm1 ≥ wm2 ≥ wm3`) + attempt isolation (`X-Dunno-Attempt-Id`, atomic rollback) + `DUNNO_COMPACT_MIN_YIELD_CHARS=24000` min-yield gating + JSON-safe structured mode. rust_perf serving tier, 0 owners on the attempt-isolation axis. |
| R5 | KL numerics-verification gate | `benchmarks/verify_numerics_kl.py` | **lane-intel-only** (per verdict condition 2) | EQUIVALENT (<1e-3 median first-token KL ∧ ≥10/12 16-token prefix match) / MATERIALLY_LOSSY (>1e-2 ∨ ≤6/12) / BORDERLINE→Stratified-15 escalation + offline self-test + capture/compare/matrix-cmd lanes. Promote to a corpus candidate ONLY if the full read finds a decision atom beyond threshold numbers. |
| F1 | hoisted-tap/1-warp-CTA conv | `patches/0074-v6l-sm120-norm-qkv-conv.patch` | face | "Hoists all static conv tap weights out of the per-row loop" + 1 warp (32 ch)/CTA 4× grid + coalesced uint2/uint4, bit-identical — face on hoist/occupancy families; CONV_V2/QKV_V2/COMBINE_V2 family. |
| F2 | dual-fit same-turn KV anchor | `0085` (CUDA) + `metal/0003` (`findSameTurnAnchor`) | face | −48.4% / 9.8M-tok HARD-51 KV misses (source-reported); face on anchor/prefix-cache families; Metal side ships the Zero-RoPE delete-only KV splice (89.45× compaction TTFT, 0-hole bit-exact — Metal-class, NotBenchable-by-platform). |
| F3 | hot-slot KV affinity slot pick | `patches/0059` (`freeSlotFor`) | face | Free slot preferring the one whose hot GPU KV holds `saved_ptr` (exact or longest column prefix) — hot conversations stay warm in VRAM; face on cache-affinity families. |
| F4 | child-code rlimits sandbox | `proxy/dunno_proxy.py::exec_python_sandbox` | face-or-thin (sec) | RLIMIT_CPU+RLIMIT_AS + `python -I` isolated mode + scrubbed env (PATH/HOME/TMPDIR/PYTHONHASHSEED) + tempfile cwd + bounded output truncation; face-or-thin on agent-child/B373. |
| PI1 | multi-threaded pread NVMe restore | `patches/0072` | POSITIVE INSTANCE | 10.89× vs 160K cold prefill — entries_05's parallel-disjoint-pread owns the law (its face already names the 8-thread parallel-pread loader); record, never land. |
| PI2 | constant-time bearer auth | `proxy/dunno_proxy.py` (`hmac.compare_digest`) | POSITIVE INSTANCE | constant-time-secret-compare owns the class; record. |

**Drops:** `0082` rebrand (mechanical, 148 KB); Quorum-2 bash consensus + anti-loop escape + arbiter gate (product design for riir-agents-class lanes, no Rust fix-space — recorded-not-filed lane intel); metal `0004` chip-aware projection dispatch (thin, face-or-drop at T0); benchmark-suite mechanics (measurement positive instances); the answer-temp two-phase `0069` (kept OFF by their own default — recorded).

## Lane intel (live-state verified 2026-12-14)

1. **riir-infer Issue 1182 drift_guard** (DEFAULT-ON, Bench 1254 stride-256 calibration): the dunno KL verdict-threshold gate (median-KL bands + prefix-match floor + stratified-borderline escalation) is a second reference design for lossy-arm acceptance gating. Recommendation named-not-filed — the 1182 lane owns any pointer.
2. **riir-infer 1179 (PAUSED specdec) + 1253 (MTP draft-block):** DFlash2 + suffix-lookup hybrid spec (`0062`/`0072`: suffix lookup from prompt/cache text as extra drafts + deeper suffix depth 11/15 + `effectiveVerifyRows` widening) = reference designs; suffix-lookup adjacency to the landed copy-drafts family (pico R2) checked at batch T1.
3. **League:** NO scored row moves — cross-silicon (RTX 5090 / 6000 / M5 Max), arch-blocked model (Inkling-2-Mini-Derisked looped MoE); non-scoring reference class. Their Metal 3-way cells (Inkling 70/72, Qwen4 71/72, Cyber-Frost 68/72 General-72) are quality rows, not perf rows.
4. **Prior-coverage hazard (the B402 lesson):** the base lineage (TensorFold `dc2ca8a1` + Mia `0001`–`0050`) sits inside actively-mined/watched surfaces; Plan 498 T0 greps every DUNNO patch atom against landed entries before authoring, with the ≥2-of-3 stop condition (verdict condition 3). The Mia `0001`–`0050` surface itself is UNREAD — a separate source, its own verdict if wanted.

## Dedup evidence (3+ vocabularies, live greps at HEAD `91c03f0c2`)

graph-HEAL/recovery → 0 owners; majority/PGMD → 0 owners (hits = determinism prose); attempt-isolation/min-yield/watermark → 0 owners; graph fallback/evict → gpu_149/57/08 adjacent compose; idle-warp reshape → no owner (gpu_44 spill / gpu_48 verify-warp = different mechanisms); pread → entries_05 owner (positive instance); ct-auth → constant-time-secret-compare owner (positive instance); rlimit-child → B373/agent-child adjacent (face-or-thin at T1).

## Yield estimate

2–3 rules + 4–6 faces after ~50% falsification (R2 near-certain; R3 firm; R1 gated on T1 adjacency; R4 firm; F1–F4 near-certain; PI1/PI2 records). The verdict-condition stop can legitimately take this to faces-only — still a valid B−.

## Caveats

- Fork-relative patch format = context lines only in this verdict's reads; no full-file reads of the resulting tree — quote re-verification owed at T0 (the patch + lines ARE the landed code).
- Proxy read sampled (~100 of 9,816 lines: auth, sandbox, env config); `test_dunno_proxy.py` (309 KB), `bench_suite.py`, `swebench/`, `colab/`, `mac-metal/` scripts unread — re-read rows in Plan 498 T0.
- All numbers self-reported, single-source; cross-silicon/cross-model cells never headroom.
- Young fast-moving repo (re-clone + re-pin at T0); `VERSION`-driven releases move fast.
- 5-vertex round-trips: the patch stack references Mia patches `0001`–`0050` as its base — those are a separate unmined surface, deliberately out of scope.
- Verdict gate session `d5bae679-806b-41de-bc27-03898f0f5e57` (round 1 AGREE; conditions: R1-T1-adjacency gate, R5-lane-intel-only, prior-coverage stop condition) — recorded in Plan 498 as gating `- [ ]` rows.

NOTHING INVENTED — every quote read directly at the pinned clone this session; every corpus claim a live grep this session. Session: zed@m3 (user-directed @distill), epoch 1797240000.
