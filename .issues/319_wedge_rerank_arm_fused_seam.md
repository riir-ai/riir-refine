# Issue 319: Wedge-diversity rerank arm on the fused seam — restore the Clifford-wedge retrieval gain on the crates.io publish posture

**Status:** in progress — Phase 1 + G1 gates LANDED this session (see task state); G2/G5 latency+Pareto cells pending a quiet box (preflight REFUSED at landing: load 12.52, powermode=2 High)

## TL;DR

The Clifford-wedge diverse retrieval (`ShardIndex::retrieve_diverse`, the katgpt-rs Plan 319 Super-GOAT primitive) measured **3.31× retrieval diversity** (G5 pre-compaction, intrinsic-dim vs cosine-top-k) and ships as riir-rag `NeuronDbRetriever`'s **primary latent-KNN path** (`crates/riir-rag/src/retriever.rs` L886-902, "Stage 1: latent KNN via Clifford wedge — the primary path"; `rrf.rs` deliberately preserves the wedge-diverse channel order). But Issue 221 P2b replaced the substrate retriever with the in-repo fused seam (`draft/corpus_index.rs` `RuleIndex` — the ONE retrieval path, zero-private-deps publish posture), and the seam's latent term is a **plain cosine/embedding score** — the wedge-diversity signal has **no call site on the publish posture**. The measured gain is stranded off the production lane this repo ships. This issue adds an opt-in `wedge_rerank` feature: a greedy max-wedge-span rerank over the seam's candidate pool, consuming `katgpt_core::linalg::geometric_product_wedge_into` directly (katgpt-core is already the default build's only public dep — publish-safe, no new dep edges).

## Why this is the fusion (not a bolt-on)

- The seam's latent leg is hash-like on the short structurally-near-identical texts of the clippy corpus (`RetrievalConfig::latent_weight` doc: "its similarity is close to a hash, so at weight 1.0 it injects noise"). The wedge span is the **anti-hash** signal: it scores *structural orthogonality between candidates*, which a per-candidate relevance score cannot express — it diversifies the POOL, not any single candidate's score.
- Mirrors the proven riir-rag semantics: `retrieve_diverse` seeds with the query-relevance winner, then greedily grows the pool's wedge span. The rerank arm replays exactly that fold **over the seam's existing candidate pool** (`SuggestScratch.retrieved`), so relevance ranking stays primary and diversity enters as a pool-shaping pass — never destroying the fused ranking (the `rrf.rs` lesson: "re-sorting by cosine would discard the wedge-diversity ordering"; here the inverse hazard — re-sorting the fused list by wedge — is banned by construction; see T2 placement).
- Precedent posture: `bonsai_retrieval` (dense rerank) and `rule_embed_poc` (trained tables) both slot into `RuleIndex` as opt-in features. This is the third member of that family.

## Audit provenance (2027-01-01 census, this session)

- Wired half (no action): ndb `retrieve_diverse*` family → `riir-rag` retriever Stage-1 (real call chain, default on the `neuron_db` provider posture); `elastic_lifecycle` wedge-span growth (`lifecycle.rs` L329) — opt-in, no production constructor found (watch item, not this issue's scope).
- Unwired half (THIS issue): the publish posture's `RuleIndex` seam — zero wedge call sites; `riir-refine/src/draft/corpus_index.rs` grep census: only doc-comment mentions of `retrieve_diverse` remain (`draft/domain_router.rs` L33, `draft/retriever.rs` L22, `ragplane/query.rs` L211).
- Full census record: katgpt-rs Research 299 live-state refresh, commit `d54ca77af`.

## Tasks

### Phase 1 — the rerank arm (opt-in `wedge_rerank`, default-OFF) — LANDED 2027-01-01

- [x] T1.1 New module `src/draft/wedge_rerank.rs` behind `#[cfg(feature = "wedge_rerank")]` (feature row: `wedge_rerank = []` — zero new deps; consumes `katgpt_core::linalg::geometric_product_wedge_into`). **RESOLVED design (the seam read changed the shape):** the rerank operates on the FINAL ranked rule list, not the candidate pool — `merge_retrieved_best` is an ORDER-INVARIANT per-rule max-fold, so pool reordering pre-fusion is a no-op; the only output-shaping placement is the final list, and the seed contract (rank-1 pinned) preserves the fused ranking exactly as this task required. No config knobs in v1 (the ungoat law — nothing pre-added for the gate to tune): the arm is armed by `RetrievalConfig.wedge_rerank` (cfg-gated field — no knob exists when the feature is off, the retired-mode refusal law) or the PROMOTE-ONLY env `RIIR_REFINE_WEDGE_RERANK` (exact `1`/`true`/`on`, `arms_from` matcher test-pinned).
- [x] T1.2 **RESOLVED:** the seam retains chunk embeddings (`RuleRetriever.rows[].dir`, `[f32; LATENT_DIM=8]` — `IndexedChunk`); the rule's representative embedding = the FIRST-seen candidate chunk bound to the rule (deterministic: the multi-scale append order), looked up per ranked rule via `by_zone_hash` → `RuleRetriever::dir_for` (new cfg-gated accessor). No struct extension needed.
- [x] T1.3 **PLACEMENT RESOLVED (supersedes the pre-fusion sketch above):** the shaping runs in `rank_into` AFTER `finalize_ranked`, reordering `ranked[1..len]` in place — slot 0 (the fused winner) pinned, scores never touched (pure permutation). The in-place reorder is the classic order-swap walk (no temp buffer, no clones — G4-clean). Scratch: `SuggestScratch.wedge` (cfg-gated `WedgeScratch { span, order, dirs }`, cleared per call, capacity persists).
- [x] T1.4 G1 unit battery in-module (9 tests): antisymmetry/self-zero, seed pin + distinct-rises-over-duplicates, missing-directions keep positions, all-None noop, identical-embeddings identity posture, single/empty noops, permutation correctness, scratch warm reuse, env matcher exact literals (case-exact, promote-only).

### Phase 2 — gates (all pre-registered; every bar falsifiable) — G1/G3 landed; G2/G4-cell/G5 pending quiet box

- [x] T2.1 G1 fixtures: `tests/wedge_rerank_gates.rs` (own `[[test]]` row, required-features `wedge_rerank`, whole-file `#![cfg]` — the two-spelling discipline): **5/5 PASS** — (a) seed pinned armed vs unarmed on the mini corpus; (b) duplicate-embedding rules cannot regress a distinct sibling's slot; (c) all-identical-embedding corpus byte-identical armed vs unarmed (scores AND order — the identity posture); (d) determinism ×2 + score-multiset invariance (the shaping is a permutation — scores never touched); (e) unarmed knob byte-identical to the default build. In-module unit battery 9/9 (part of the lib suite at the feature posture).
- [ ] T2.2 G2 latency: added wall ≤ 0.5 ms per suggest call at the composite fixture scale (pool ≤ 32 candidates × D=64 wedge ≈ 32×525ns ≈ 17µs arithmetic floor — the bar has ~30× headroom; measure `--release`, quote the bench_preflight PROVENANCE line per the box-state law). **PENDING — preflight REFUSED at the landing window (load 12.52, powermode=2 High); the number ships from a quiet box or not at all.**
- [x] T2.3 G3 no-regression: `cargo clippy --all-targets -D warnings` at default / `--features wedge_rerank` / `--no-default-features` — ALL CLEAN; lib suite default **4382 passed / 0 failed** (byte-identical incumbent), feature posture **4391 / 0**; fmt gate PASSED; pins_manifest clean (no corpus change). En-route repairs: a fuzzy-edit dropped `retrieve_for_scoring_into<'a>`'s lifetime (caught by the compile, restored); two unit-fixture index bugs (items-as-identity) caught by the lib suite.
- [ ] T2.4 G4 zero-alloc steady state: the scratch-reuse law is IMPLEMENTED (cleared per call, capacity persists — the `SuggestScratch` discipline; the in-place permutation walk needs no temp buffer); the counting-allocator cell (0 allocs/100 warm armed calls) is PENDING the quiet box (it rides the same release-mode run as T2.2).
- [ ] T2.5 G5 PARETO (the promotion gate — both legs mandatory):
  - **No-regression leg**: on the oracle-labeled composite fixtures (`retrieval_eval.rs` + `eval_fixtures_composite.rs`), armed recall@5 ≥ unarmed recall@5 with paired LB95 ≥ −0.5pp (the noise band; strictly worse = FAIL). Rank-1 flip census: 0 flips required (the seed contract makes this structural — the fixture census PROVES it; the G1a gate already pins it hermetically).
  - **Gain leg**: pool wedge-span (the ndb G5 metric — `intrinsic_dim` or span-sum) improves ≥ 1.15× vs the unarmed pool on the composite fixtures (the 3.31× ndb number came from a shard-embedding substrate; 1.15× is the honest first bar for a text-embedding substrate — pre-registered, not tuned post-hoc).
  - **Falsifier (pre-registered)**: recall@5 drops beyond the band, OR span gain < 1.0×, OR any fixture's top-rule changes vs unarmed → the feature STAYS opt-in and the arm is demoted in the same commit (the ungoat law). Re-open = a pool-shape class change, never a threshold retune.
- [ ] T2.6 GOAT record: `.benchmarks/319_wedge_rerank_goat.md` — PENDING (opened only when T2.2/T2.4/T2.5 measure; no bench record without a number).

### Phase 3 — promotion decision (owner-visible, not owner-gated per the 2026-11-11 gating decree)

- [ ] T3.1 If ALL gates PASS: record the verdict + the default-arining proposal (env stays the arming surface; promotion to default-on is a separate owner-visible act — the release set does NOT change in this issue).
- [ ] T3.2 If any gate FAILS: demote in the same commit, record the negative, re-open bar stated.

## Related

- katgpt-rs Research 299 (CliffordNet distill; Super-GOAT) / Plan 319 / `.benchmarks/319_geometric_product_goat.md`
- riir-neuron-db `crates/riir-rag/src/retriever.rs` (the wired half — the fold semantics this arm mirrors) + `index/mod.rs` `retrieve_diverse_inner` (the tie-break + seed contract to replicate)
- riir-refine Issue 221 P2b (the seam swap that orphaned the wedge path — the reason this gain went unwired)
- riir-ai Issue 1408 (the companion stall — the civ CGSP adapter wiring, same primitive, game-runtime side)

**Claimed:** zed-glm-m3, 1798792793, expires 2027-01-03T08:39:53Z
