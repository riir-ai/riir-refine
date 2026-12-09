# Magnitude — Tiered MoE Streamed Serving Engine (inference/ subtree)

**Status:** RECORD — Batch 481 landed 2026-12-09 (zed-8373cdd4@m3; the addendum below records the fold outcome; this note's ranked table is the VERDICT-stage snapshot, superseded at execution by plan 460's T0 fold)

## Landing addendum (2026-12-09, Batch 481 — plan 460 executed)

**Yield: 4 rules + 4 faces** (`entries_145`, rust_perf 590→594) — inside the verdict's 4–5-rule band, one face over the 2–3 estimate. The T0 body read (two parallel readers + grep -F verification at the pin) reshaped the ranked table:

- Candidate 2 → **`regime-epoch-invalidates-learned-prices`** RULE (the kwemu B438 two-regime pair, compose-never-merge both directions in-rule). The absorption bands were found test-pinned upstream (small elastic growth preserve the epoch; ≥20% growth / any shrink / partial↔whole crossings advance it — commits `471c62`-class reproducers), richer than the verdict's grade assumed.
- Candidate 7 → **`token-clock-integer-whole-normalized-frac`** RULE, **UPGRADED from the pre-registered fold** — the source carries its own reproducer (the 0.9999999999998863 assert, F-049) and the fractional half is load-bearing downstream (from_ratio advances; the whole-token invariant assert). The fold clause's "close to a micro-atom" reading did not survive the body read.
- Candidate 6 dropped-as-named (the turnover τ is unbounded, never [0,1]) → **`unmeasured-prior-reads-bound-once-never-returns`** RULE, its successor + candidate 1's surviving kernel (the optimistic one-shot prior, test-pinned `a_stand_rate_is_judged_once_and_never_unjudged`).
- The strongest census lead promoted at T2 → **`silent-measurement-expiry-reprobe-backoff`** RULE (UNOWNED per the T1 dedup; the staleness-window expiry + ×2-clamped backoff; the two-sided read contract test-pinned).
- Candidate 1 NOT authored: the named refusal posture has ZERO code sites (design-doc prose only). Candidate 3 NOT authored: the nearest code mechanisms differ (VRAM borrow/restore; Hold::pays amortization) — doc-only fairness policy. Candidate 5 NOT authored: dangling intra-doc links (the Cohort/Catchers surface does not exist at the pin — repo-side doc-drift flag stands).
- Candidates 4 + 8 → count-neutral FACES on entries_132 + entries_gpu_160. T3's two verdict faces → entries_06 (io batching, ONE-BOUND-TWO-DUTIES) + entries_83 (the analytic pass-ladder, LADDER-OF-POSTURES — the verdict's "adjacent entries_83 class" routing honored with the adjacency made precise).
- Gates at landing: domain lib 4126/0; clippy default + no-default clean (the --all-features 18-error red PRE-EXISTING, verified byte-identical stashed); retrieval floors HELD (perf top-3 53/57, margin intact); fixtures b481 13/13 standalone debug AND -O (the gate caught 4 authoring defects); score-bench heal_rate 0.9643 UNCHANGED (gen-1 SATURATED); freeze-table regen NOT owed (clippy corpus untouched); the G1 emit-status re-emit RIDDEN (+11 rows, 0 digest drifts — the pre-existing store gap repaired).
- Census leads NOT promoted stay pool rows (T0 box): below-break-even-hint / demand-first-ladder / component-park / shared-cache-per-owner / change-pays-expected-hold / named-rows-working-set / prospective-move / epoch-close-once.
- Lane intel re-affirmed: the league candidacy line STAYS UNVERIFIED (no boot check ran); the specdec re-open trigger (DSpark/DFlash2/LiLiCorr satisfies trigger (3)) MAILED to the riir-infer 1179 lane owner — the lanes' statuses change THERE (1183 equally named, stays PAUSED).

## Source

`github.com/magnitudedev/magnitude` @ `328b2962a82bd199ff9a14c27915c971b7458e64` (Apache-2.0, 14.2k stars, 3,878 commits, active; shallow clone `riir-refine/.raw/magnitude`, inspected 2026-12-09, zed@m3 interactive research lane). **Source shape (verdict-gate condition 2):** an agent PRODUCT whose `inference/` subtree (~88 MB) is the Rust MoE serving engine — Bun/TypeScript monorepo around it (`cli/`, `desktop/`, `web/`, `packages/`). **Mining scope is `inference/` ONLY** — the TS side never enters a Rust corpus. Name collision note: NOT the older "magnitude" AI test framework; same org rewrote the product as a local inference engine.

## What it is

Open inference engine that spreads sparse-MoE models across GPU VRAM / system RAM / NVMe SSD tiers, streaming experts up the tiers with prediction + prefetch ahead of the GPU. Owner surfaces (all under `inference/`):

- `engine/` — scheduling (one physical batch, prompt groups/chunks/places), generation (front-pass spec structure), state (advance lifecycle, checkpoints, forks), `executor/` with the expert machinery (`experts/`: interest ledger, horizon clock, watcher, conveyor, landing, staging; `residency.rs`).
- `seismic/` — the numerical compiler (checked language → IR → per-backend estimators → reservation/runtime with transactional workflow admission) + `hardware/feedback-controller` (evolutionary kernel-selection search with confirmation/publication) + `io/` (unified data-movement fabric plane: NvmeDirect/UnifiedDirect, io_uring QD32 O_DIRECT, F_NOCACHE, FILE_FLAG_NO_BUFFERING; buses, leases, priority inheritance).
- `solver/` — typed constraint solver (exact + neighborhood search) behind the planner.
- `engine/families/` — qwen, qwen35, **inkling2**, muse_glimmer, gemma4, llama, lfm2, nemotron_h, **dflash**, deepseek41, glm5next, ergo.
- `cli/src/agent-docs/topics/speculative-methods.md` — the reviewed drafter ladder: **MTP → DFlash → DSpark → DFlash2 → LiLiCorr** (DFlash = uzu's block-diffusion drafter; DSpark adds a confidence head trimming low-confidence suffix tokens; DFlash2 = grouped causal convolutions + several candidates per block position; LiLiCorr = DFlash2 backbone + a lightweight candidate corrector choosing the most consistent path through every block position's top candidates jointly).

## Verdict (gate session `dc44b243-2328-4760-ba2b-a4eba43f6281`, round-1 AGREE, 4 conditions folded)

**YES B− corpus, route rust_perf PRIMARY / kernel_opt SECONDARY, lane-intel HIGH, product-coverage moderate, procedure NO.** All candidates suggestion-only, NotBenchable-by-domain (the win metric is end-to-end tok/s under tiered streaming — the dial9 domain-unbenchable annotation class, not a demotion). Yield ≈ **4–5 rules + 2–3 faces** after ~50% coordinator falsification. Nominal **Batch 481**, Plan 460, this note 494.

## Ranked candidates

| # | Pattern | Source file | Grade | Notes |
|---|---|---|---|---|
| 1 | `measured-rate-gated-planning-refuses-unmeasured` | `design/icn/performance-estimation.md:35-37` (repo-root `design/`; cite FIXED per gate condition 1 — not docs/overview) + `inference/docs/engine/scheduling.md` | B− | Measurement honesty: prices come from `MeasuredTopology`; "Missing scoped evidence is an error; no published table, device-name rule, reported peak or class constant supplies a rate"; a streamed load with no kernel-cache prices fails as an internal error while a whole load plans without them. UPSTREAM: origin (their own landed decision, never a PR). |
| 2 | `regime-epoch-invalidates-learned-prices` | `inference/engine/executor/src/experts/horizon.rs` (`RegimeEpoch`, `policy_fingerprint`) | B− | Learned prices keyed by a regime fingerprint that advances on ANY physical residency input (tier capacity resize, host-tier completion, per-layer `(whole, resolved)` policy change, async-DMA link staging, cover reads) — inapplicable BY CONSTRUCTION the instant the regime changes. FNV-1a over per-layer flags. Two-regime pair with kwemu B438 `code-cache-survives-coarse-invalidation-by-content-revalidate` (survive-via-revalidate vs invalidate-on-regime-change) — compose, never merge. |
| 3 | `prefill-accrues-decode-debt-elapsed-clock` | `inference/docs/engine/scheduling.md` (Fairness) | B− | Decode first under simultaneous demand; prefill accrues decode debt by configured service share; completed decode repays on the ELAPSED clock; cost spans preparation through observed completion; "Emitted token count is not a clock"; residency + preemption debt feed locality credit. Serving-scheduler family's second source (after perence B474). |
| 4 | `cancel-read-only-if-no-piece-begun` | `inference/engine/executor/src/experts/interest.rs` (docstring, verbatim at :74; body UNREAD) | B− | "A read cancels only if no piece of it has begun: cancelling the unstarted pieces of a begun read fails the whole expert after its begun bytes were read, wasting them." io class. REQUIRES the full interest.rs body read before authoring (gate condition 3). |
| 5 | `counterfactual-catchers-price-hint-by-stall-saved` | `interest.rs` (`Cohort`/`Catchers` + `watcher::gate`; body UNREAD) | B− | Each step's resolution forms its counterfactual demand cohort: experts that missed, or hit a record a hint's read-ahead landed, joined with the hint leads whose names would have landed them in time; a lead is priced by the stall ONLY it saves. Measurement/adaptive class. Same body-read requirement. |
| 6 | `turnover-epoch-rates-bound-1-never-returns` | `horizon.rs` `Window` | B− (PRE-REGISTERED FOLD) | Every rate rolls on ONE turnover's epochs; reads its bound, 1, before its first count, never returns (no cold-start artifact). **Pre-registered per gate condition 3: becomes a face or is dropped if no corpus-distinct decision survives the full-body read — thinnest candidate.** |
| 7 | `token-clock-integer-whole-normalized-frac` | `horizon.rs` `Tokens` | C+ (PRE-REGISTERED FOLD) | Exact integer part + normalized frac so power-of-two clock advances never lose precision to IEEE rounding when differences are taken later. **Same pre-registered fold — close to a micro-atom.** |
| 8 | `spec-guess-front-ring-prefetch-ranked-by-measured-name-rates` | `interest.rs` docstring + `experts/watcher/core.rs` `Layer` (`front`, `keys`, `policy`) | B− (kernel_opt adjacency) | Front ring carries the last step's guesses with weights; per-row expert selection keys rank placement; the probability a step uses an expert is the ONE measured rate per name key live at admission, no assumed name relations; read-ahead attributed to the leading interest until bytes' fate is known. Expert-offload family's second, more-developed source (after inkling B379/380). Body-read requirement applies. |

**Faces (not rules):** io_uring QD32 batched O_DIRECT posture → entries_05/06/118 faces (the direct-read surface is COVERED: ds4 parallel-pread + B480 merlin's `fcntl(F_NOCACHE,1)` + 8-thread pread instance); analytic pass-ladder pricing at load (`ExecutionPlanDraft::settle_bank`) → adjacent entries_83 class.

**Drops:** the Seismic kernel compiler internals (per-chip generated/native code, not portable Rust patterns); the solver (generic, no corpus home); the TS product surface (out of scope by condition 2).

## Dedup evidence (both vocabularies, rust_perf + kernel_opt + sec corpora)

- "learned price"/regime/epoch: no rule owns calibration-invalidation-on-regime-change; nearest = kwemu B438 (opposite regime of one axis — pair, not duplicate); gpu_07 captured-graph + entries_49 certifying-token own content-keyed survival.
- "O_DIRECT"/"uncached"/"F_NOCACHE"/"io_uring": covered (entries_05 ds4 + B480 merlin instance; entries_06/116/118 turso io_uring) → faces only.
- "fairness"/"debt": perence B474 seeded serving-scheduler (chunked-prefill-stall-isolation-cadence, budgeted-queue-drain-min-one-floor); no rule owns decode-first fairness debt on the elapsed clock.
- "prefetch"/"expert": gpu_79 + inkling B379/380 own expert-miss CPU/GPU overlap + `bytes-in-flight-concurrency-not-prefetch-ahead`; no rule owns spec-guess-weighted prefetch ranking or measured per-name interest calibration.
- "calibrat": B412 calibration-band-two-sided owns acceptance bands, not regime-scoped calibration reuse.

## Lane intel (HIGH — candidacy only per gate condition 4; no lane status changes from here)

1. **League opponent candidacy (UNVERIFIED).** Magnitude ships macOS-arm64 Metal + GGUF-from-HF via supported families incl. qwen/qwen35. A league cell on the qwen dense lane (m3) is the only plausible check; Bonsai PQ2_0 custom ternary is very likely unsupported. No league row until a real boot check. Ties to the live threat row (PrismML MTP 204 tok/s = 1.83× on 4090, nefon verdict same day).
2. **Specdec re-open trigger.** The DSpark/DFlash2/LiLiCorr drafter ladder satisfies re-open trigger (3) "a new draft-head objective/architecture" for BOTH paused riir-infer specdec lanes (1179 uzu DFlash lane; 1183 DSpine lane — PAUSED, not closed). Their `dflash` family is a second Rust reference for 1179's T1. **Action: dated line on the queue row + mail the riir-infer 1179 lane owner; the lane's status changes only there.** Fourth source on the acceptance wall after nefon-6.2 / 1183 mean_j 2.565–2.740 / ai plan-614 L_eff.
3. **Expert-offload second source.** inkling B379/380's online-EMA "whoever is free first" dispatcher vs Magnitude's measured per-name calibration + counterfactual catchers + regime epochs — reference material for the riir-infer expert-serving lane, not a new lane.

**Product-coverage moderate:** second/third source for existing famous families (serving scheduler, MoE offload, specdec, io_uring); the SSD tier axis is the piece the mined pool lacks.

**Procedure NO:** engine, not procedure; no standing-skill trigger overlaps.

## Honest caveats

1. **Read depth:** docs (overview, distribution, scheduling, state, generation, assessment contract, tuning header) + horizon.rs head + interest.rs DOCSTRING + watcher core head + io plane head. `interest.rs` (4,903 lines) and `engine/executor/src/residency.rs` (3,376 lines — the one meant; siblings at `planning/bank/residency.rs` 255 and `experts/watcher/residency.rs` 2,114, named per gate condition 3) BODIES UNREAD. Candidates 4/5/8 graded from module docs; the batch MUST re-clone at the pin, read both bodies, and `grep -F`-verify every quote before authoring (Plan 460 pre-registers this).
2. All suggestion-only — grade rests on decision content × novelty × dedup (penthera/perence precedent); no benchable lead claimed.
3. Sec axis deferred: local HTTP service + daemon + remote-access surface unexamined; separate pass (Apache-2.0, transcription fine).
4. Fast-moving repo (3,878 commits, .changeset) — mine at the pin only; quotes re-verified at mine time.

## Queue slot

Nominal **Batch 481** (B479 nefon + B480 merlin landed 2026-12-09). Plan 460 carries the task set; this note is its verdict record. `.raw/magnitude` removed at the recording commit.
