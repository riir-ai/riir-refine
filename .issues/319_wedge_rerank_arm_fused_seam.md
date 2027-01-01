# Issue 319: Wedge-diversity rerank arm on the fused seam — restore the Clifford-wedge retrieval gain on the crates.io publish posture

**Status:** open, unclaimed → claimed this session (see lease below)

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

### Phase 1 — the rerank arm (opt-in `wedge_rerank`, default-OFF)

- [ ] T1.1 New module `src/draft/wedge_rerank.rs` behind `#[cfg(feature = "wedge_rerank")]` (feature row: `wedge_rerank = []` — zero new deps; consumes `katgpt_core::linalg::geometric_product_wedge_into`). Public surface: `WedgeRerankConfig { pool: usize (default 32, the top-M candidates read from the pool), dim: usize (default LATENT_DIM), floor: f32 }` + `wedge_rerank_into(pool: &mut Vec<RetrievedChunk>, cfg, scratch: &mut WedgeRerankScratch)` — greedy seed = the pool's rank-1 (relevance winner, NEVER reordered off rank-1: the seed stays the fused ranking's top; diversity shapes slots 2..k only, mirroring `retrieve_diverse`'s seed contract `test_retrieve_diverse_seed_is_cosine_nearest`), then greedy argmax fold `span(c) = Σ_{s ∈ selected} wedge_l1_norm_8(emb_s, emb_c)` over the remaining pool, strict `>` first-index tie-break (the ndb fold's exact tie discipline).
- [ ] T1.2 Candidate embeddings: the seam's chunk embeddings are `LATENT_DIM`-dim (`ModellessEmbedder`). The wedge kernel takes `&[f32]` of any dim — the rerank uses the SAME chunk-side embeddings the seam already scored (zero extra forward pass; the embeddings must be retained in `RetrievedChunk` or the scratch — if `RetrievedChunk` does not carry them, extend the scratch, not the public struct; NAMED decision: retain in scratch keyed by candidate index, cleared per call per the seam's determinism contract).
- [ ] T1.3 Placement (the load-bearing decision): rerank the **latent channel's candidate pool BEFORE fusion** — never post-fusion. The seam's fused score composes latent + BM25 (+ optional legs); the rerank reorders only the latent-leg contribution pool so the fusion still owns the final ranking. Post-fusion reordering is REFUSED by design (it would destroy the fused ranking the `rrf.rs` ordering law protects). Wiring site: the seam's candidate-collection step in `retrieve_for_scoring_into` (the ONE retrieval path — a single call site, feature-gated).
- [ ] T1.4 Config surface: `RetrievalConfig.wedge_rerank: Option<WedgeRerankConfig>` (`None` = feature compiles but the arm is disarmed per-index — the `two_stage_oversample` precedent from ndb's `NeuronDbRetrieverConfig`). CLI: no new flag in Phase 1 (env `RIIR_REFINE_WEDGE_RERANK=1` PROMOTE-ONLY arms the default config in the scan lane — the env-switch law: promote-only arms on exact `1`/`true`/`on`).

### Phase 2 — gates (all pre-registered; every bar falsifiable)

- [ ] T2.1 G1 correctness fixtures (`tests/wedge_rerank_gates.rs`, own `[[test]]` row same commit per the P30 law): (a) seed stays rank-1 — the fused top rule never moves; (b) duplicate-heavy pool diversifies — k near-identical candidates collapse to fewer slots with span ≥ the plain pool's span; (c) determinism — same pool → byte-identical output ×2; (d) feature-off builds compile the module to nothing (`--no-default-features` clean + the cfg-gated green-zero rule: the test file carries its required-features row).
- [ ] T2.2 G2 latency: added wall ≤ 0.5 ms per suggest call at the composite fixture scale (pool ≤ 32 candidates × D=64 wedge ≈ 32×525ns ≈ 17µs arithmetic floor — the bar has ~30× headroom; measure `--release`, quote the bench_preflight PROVENANCE line per the box-state law).
- [ ] T2.3 G3 no-regression: feature-off byte-identical (the unarmed posture runs the incumbent seam untouched); `cargo clippy --all-targets -- -D warnings` at default + all-features + no-default.
- [ ] T2.4 G4 zero-alloc steady state: `WedgeRerankScratch` reuse (cleared-per-call, capacity persists — the `SuggestScratch` discipline); counting-allocator 0 allocs across 100 warm `suggest_into` calls with the arm armed.
- [ ] T2.5 G5 PARETO (the promotion gate — both legs mandatory):
  - **No-regression leg**: on the oracle-labeled composite fixtures (`retrieval_eval.rs` + `eval_fixtures_composite.rs`), armed recall@5 ≥ unarmed recall@5 with paired LB95 ≥ −0.5pp (the noise band; strictly worse = FAIL). Rank-1 flip census: 0 flips required (the seed contract makes this structural — the fixture census PROVES it).
  - **Gain leg**: pool wedge-span (the ndb G5 metric — `intrinsic_dim` or span-sum) improves ≥ 1.15× vs the unarmed pool on the composite fixtures (the 3.31× ndb number came from a shard-embedding substrate; 1.15× is the honest first bar for a text-embedding substrate — pre-registered, not tuned post-hoc).
  - **Falsifier (pre-registered)**: recall@5 drops beyond the band, OR span gain < 1.0×, OR any fixture's top-rule changes vs unarmed → the feature STAYS opt-in and the arm is demoted in the same commit (the ungoat law). Re-open = a pool-shape class change, never a threshold retune.
- [ ] T2.6 GOAT record: `.benchmarks/319_wedge_rerank_goat.md` with every gate row + PROVENANCE.

### Phase 3 — promotion decision (owner-visible, not owner-gated per the 2026-11-11 gating decree)

- [ ] T3.1 If ALL gates PASS: record the verdict + the default-arining proposal (env stays the arming surface; promotion to default-on is a separate owner-visible act — the release set does NOT change in this issue).
- [ ] T3.2 If any gate FAILS: demote in the same commit, record the negative, re-open bar stated.

## Related

- katgpt-rs Research 299 (CliffordNet distill; Super-GOAT) / Plan 319 / `.benchmarks/319_geometric_product_goat.md`
- riir-neuron-db `crates/riir-rag/src/retriever.rs` (the wired half — the fold semantics this arm mirrors) + `index/mod.rs` `retrieve_diverse_inner` (the tie-break + seed contract to replicate)
- riir-refine Issue 221 P2b (the seam swap that orphaned the wedge path — the reason this gain went unwired)
- riir-ai Issue 1408 (the companion stall — the civ CGSP adapter wiring, same primitive, game-runtime side)

**Claimed:** zed-glm-m3, 1798792793, expires 2027-01-03T08:39:53Z
