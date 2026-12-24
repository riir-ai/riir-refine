# TrajectDB distill — vibe tracing / time travel for AI players

**Status:** DISTILLED — Batch 604 LANDED 2026-12-24 (the 4 rules + the F1 face transcribed into `entries_203` + the face folded on entries_133 two-class-eviction; claim `b3daf150` → landing commit this file's sibling; fixtures b604 7/7 standalone debug AND −O; the plan-597 gates all green)

- **Source:** https://github.com/future-agi/trajectdb — pin `9b7ff1a96ddf279cfa58acbcebea02cca4e0d761` (clone `.raw/trajectdb`, REMOVED at the recording commit; batch re-clones at this pin)
- **License:** Apache-2.0 · v1.12.0 · 1504 files / ~1.18M lines Rust · last commit 2026-12-24 (today) · CI green, fuzz targets, `[profile.release]` lto/opt3 (they benchmark)
- **Inspected:** 2026-12-24, m3, zed@m3 · verdict-gate session `f198f1df-0415-4384-8774-7029a0461afb` r1 REVISE (corrections folded) → r2
- **What it is:** single-binary Rust DB for AI-agent trajectories — Merkle-DAG prefix dedup, CoW branching from any past point, context-compaction ledger with rehydration modes, edge flight recorder (trigger-gated ring), `TRAJECTORY '<pattern>'` step-sequence queries, RLVR/GRPO feeders, ClickHouse/PG wire parity.

## Verdict

**YES B− corpus (scoped) / LANE-INTEL HIGH / coverage modest / procedure YES.** The engine (columnar core, codec family, wire parity) is OUT of batch scope — it overlaps the already-mined DB families (turso / hydra-db / relate / ajika / codegraph) and is a mega-project. The batch scopes to the edge/agent modules (zero-dep, pure-Rust, deterministic — the ideal mining posture). ⛔ **No number of theirs is adoptable as a target** (self-reported, several parity rows UNVERIFIED by their own honesty notes) — mechanisms only.

## Ranked candidates

| # | Pattern | File (at pin) | Grade | Notes |
|---|---|---|---|---|
| R1 | `trigger-gated-recorder-ring-pre-post-clip-merge` — bounded ring enforced on BOTH `max_ring_bytes` AND `max_ring_duration_ms`; versioned BLAKE3-checksummed trigger-policy DATA (AND/OR trees, per-rule cooldown, rate limits, anti-rollback guards, DoS depth caps); clip capture `[t_trigger − pre, t_trigger + post]` merging overlapping triggers with priority promotion + zero frame duplication; priority upload queue `(priority, triggered_at DESC, clip_id)` with low-priority-first eviction so P0 is never displaced by P3 | `src/edge_flight_recorder.rs` (module doc verbatim at pin) | B (lead) | rust_perf io, suggestion-only NotBenchable-by-domain (win = bandwidth-saved %, not ns) |
| R2 | `prolly-tree-key-hash-delta-sync` — history-independent `(key, hash)` sync entries (`cturn:` / `cedge:`) + delta merge; their own 96.6%-smaller-than-O(N) figure is provenance, never a bar | `src/edge_compaction.rs` module doc | B− | io/caching decision content |
| R3 | `compaction-ledger-rehydration-at-turn-n` — compaction chain with cycle+depth guards (≤1024) + deterministic iterative `O(|V|)` rehydrate in modes `ExactLlmView` / `FullLossless` / `AtTurn(N)` | `src/edge_compaction.rs` module doc | B− | caching decision content |
| R4 | `cow-branch-fork-structural-sharing` — branch from any past trajectory point, 0 B copied (their 22 µs figure is provenance) | `src/storage/branching.rs:2460` `create_branch` | B− | allocation decision content |
| F1 | upload-queue eviction kin → FACE on `entries_133` two-class-eviction / `entries_106` admission-completion-headroom (compose, never merge) | `src/edge_flight_recorder.rs` | face | adjudicate at authoring |
| ~~R5~~ | trajectory pattern query — **FOLDED INTO THIS NOTE, never a rule** (verdict r1 condition): the step-sequence matcher is design-level, and its stalemate-detection value overlaps the frustration-drive law (a sigmoid drive replans through the FSM — riir-ai owner rule). Diagnostic QUERY only, never a behaviour gate | `src/query/parser.rs:6628` (`Expr::Trajectory(pat)`) | note | see Lane intel |

**Yield:** ~3–4 rules + 1–2 faces after ~50% coordinator falsification.

## Dedup evidence (greps this session, `riir-refine/src`, both vocabularies)

- `flight.recorder|prolly|cow.branch|prefix.dedup|trigger.gated|reciprocal.rank|rrf|content.defined.chunk` → **ZERO owners** (one unrelated "trigger-gated" test comment in needless_range_loop).
- Closest cousins READ and adjudicated compose-not-merge: kernel_opt ring family (gpu_05 `append-cache-rewind-overwrite-in-place`, gpu_110 `mtp-ring-rebase-covers-rollback-window`, gpu_142 `ring-scan-grouped-load-ahead`, gpu_205 `kv-ring-growth-slack`) owns STATE-ring rebase/scan/resize — R1 owns the OBSERVATION-recorder pattern (cheap always-on ring, expensive capture on a signed trigger); gpu_105 `lazy-rollback-journaled-window-replay` owns the rollback DATA shape (the branch-by-recompute cousin); entries_02/03 VecDeque rings are trivial complexity rules.

## Lane intel — the owner ask: vibe tracing / time travel for seal-* AI players

**"Expect we faster" — honest verdict: structurally YES for the seal use case, with three named conditions.** The seal sim is deterministic, so time travel = **branch-by-recompute** (re-sim from tick T with recorded stimuli + one overridden decision) — no storage-layer CoW needed; trajectdb's CoW DAG exists because LLM token streams cannot be recomputed. The conditions (verdict r1):

1. **Checkpoints.** Re-sim from tick T needs the state at T — without a snapshot cadence the cost is O(T) from tick 0 per branch. "Near-zero storage **plus a snapshot cadence**"; ndb Warm-tier is the natural carrier.
2. **Determinism.** Recompute works only if every decision input is raw and Issue-940-pinned. Seal AI players run latent cognition (sigmoid drives, HLA); local-only f32 folds may differ across platforms/builds. The digest-mismatch gate catches this after the fact; replay must pin SAME binary + platform, and any unpinned cognition path is a listed blocker.
3. **LLM-backed players.** Wherever a seal player calls a model, replay must read the recorded output from the log like any other input — a fresh call will not reproduce it. That is exactly the case trajectdb's storage design exists for; branch-by-recompute stays cheap only while the stimulus log treats model outputs as recorded inputs.

**Substrate census (verified this session):** we already have — ndb (Warm-tier LocalKv, WAL/R2 sealed segments, Merkle, lineage `parent_commitment` chain, standby replay cursors, BM25), riir-scenelab `trace_index.rs` (SVO ingest → Merkle chain, ShardIndex+Bm25 channels — forward-only append), seal-remake runetrace (`SEAL_RUNETRACE_OUT` per-tick belt + brain pod rows + `players.md`, unconditional when armed), **seal-remake** `src/harness.rs` `replay::run_with_replay` / `ReplayLog::snapshot()` (per-tick `HeroCognitionDebugPod` — citation corrected per verdict r1: this lives in seal-remake, NOT scenelab), riir-engine `causal_id::what_if` (KG-level interventional queries — adjacent, causal-graph level, not tick-level). **Missing:** trigger-gated ring, trigger policy as versioned signed DATA, step-sequence pattern query, At-Tick(N) rehydration, priority upload.

**Concept promote (owner-directed, rides this session — outside the corpus lane proper):** filed as **riir-game-sdk `.issues/072_vibe_trace_time_travel.md`** with the boundary-honest split — riir-scenelab's charter (riir-game-sdk/BOUNDARY.md:100, "scenario/strategy LAB") excludes prod-runtime machinery, so: ring + trigger policy + seal → the runtime loop home (riir-simloop, riir-ai); pattern query + At-Tick(N) rehydration → riir-scenelab (lab scope); sealed-segment persistence → ndb R2Wal (exists); trigger-policy signing → reuse vessel signing + anti-rollback (consume-never-DIY, never a new scheme).

**Priority-upload tie-in:** the P0-first clip upload is the exact shape for shipping vibe traces off deployed authorities under the sprint#540 CF DO cost gate — anomaly-gated shipping instead of always-on traffic.

## Coverage

Engine internals → follow-up pool only (clickhouse-family engines: databend, glaredb, parquet-family, duckdb — sources read before a future batch window fold into it). The agent-trajectory/trace family is NEW (zero corpus owners) but our corpora are code-fix corpora; the seeds above are its founding rows.

## Procedure (Axis 4)

YES — new skill `seal-remake/.agents/skills/vibe-tracing/SKILL.md` (trigger "vibe tracing / trace this vibe"; UNCLAIMED — nearest by trigger text: `seal-e2e-regram` = post-failure ops lane, `seal-e2e-gram` = vibe gates; tracing is the always-on observation instrument feeding both). Per verdict r1: written for **today's tools only** (runetrace collection, `harness.rs` replay with the digest/determinism gate, manual pattern reading from brain rows) — the 072 pieces (trigger ring, pattern query, branch-at-tick) are marked future inside the skill, never shipped as verbs without tools.

## Honest caveats

- 1.18M lines — never mine whole; the module-level scope is edge/agent only.
- Benchmark theater: self-reported numbers, no independent verification; the repo's own honesty notes disclose unverified parity rows. Mechanisms transcribe; numbers never become targets (restated in issue 072).
- `engine.rs` is a 54k+-line monolith — module-level grading only.
- Apache-2.0: transcription + outbound-PR eligible; P113 — every lead is PRESENT at the pin (their landed decisions), decision content only.
- The concept promote is an owner directive riding this session, not a corpus-lane output — recorded as such.

## Queue slot

Batch plan: `.plans/597_trajectdb_scoped_batch.md` (batch number allocates at claim). Queue line + research note + plan + skill + issue 072 recorded in the same session.

NOTHING INVENTED — every quote at the pin. Session: zed@m3, epoch 1798…, 2026-12-24.
