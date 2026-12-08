# Research 487: FormalGen — Typed Composition Screen + Assembled Fixture Evidence over a Verified Registry

> **Source:** [FormalGen: Agentic formalization and verification of physical mechanisms for compositional design](https://arxiv.org/abs/2611.41809) — Lee Marom, Markus J. Buehler (MIT), arXiv:2611.41809v1, submitted 2026-11-30. Paper CC BY-NC-ND 4.0 (cite-only). Code **public Apache-2.0**: `lamm-mit/FormalGen` @ `84c9d2a565a9c4be022d13d3ca33522b044030e4` (cloned to `.raw/formalgen` this session, removed at filing).
> **Date:** 2026-12-08
> **Status:** Active — GOAT (fusion); Super-GOAT promotion gated on Plan 453 T1.1 ≥ 10 ground-truth pairs AND G2 green · Claude verdict AGREE (round 1 REVISE → round 2 AGREE + final close, session a3663a40-3af2-485b-ac01-fb4f0936b543, cap not hit)
> **Related Research:** 488 (this repo — the Compose Screen guide); katgpt-rs 294 (dismissed cousin — manifold navigation, signal-diff §2.4); riir-train 106 (cubical category nerve LoRA — training-side category theory, unrelated axis)
> **Related Plans:** riir-refine 453 (consumer: compose screen + assembled fixture evidence + compose-mass accounting); katgpt-rs 643 (hoist SPEC, DEFERRED — the generic kernel)
> **Classification:** Private — internal decision content (riir-refine)

---

## TL;DR

FormalGen formalizes published physical mechanisms as category-theoretic models — **interfaces are typed objects** (quantity label + SI dimensions + carrier type + admissible domain), **laws are morphisms** `f: (X,D_X) → (Y,D_Y)` with domain preservation `f(D_X) ⊆ D_Y` — then: (a) ranks candidate connections by **typed-interface match + JOINT domain feasibility** (Z3 over linear constraints; nonlinear ones disclosed-omitted), recovering 100 verified connections at rank 455 vs 15,166 for connectivity ranking (**97% fewer candidates**, precision@k 20-22% vs 3.0% base rate); (b) **assembles chain certificates from constituent law proofs without proof search** (794/794 chains accepted vs 268/794 by default tactics from scratch), and chains certified by proof reuse grew **27×** while the registry grew only 4× (8→32 mechanisms) — the composition surface grows superlinearly in reusable proofs; (c) mutates verified models with genetic operators (addition / substitution / crossover) where **Lean checks behavioral claims BEFORE finite-element testing**.

**Distilled for riir-refine (modelless, no training anywhere):**

The rule corpus is already FormalGen's registry wearing different names. A rule is a morphism; its metadata (domain × category × `SpanShape` × bench_spec × `applies_to_path` × verify posture) is the interface; the count-pinned 4-arm fixture battery is the per-law certificate's ANALOG — input-listed evidence, not a domain-wide proof (§2.4); the compile-gate (`fix_verify`) is the end-to-end "default tactics" leg — expensive and, per the paper's own measurement, structurally incomplete for compose chains. The fusion lands three primitives the rulewright lacks today:

1. **Compose screen** — typed-interface feasibility screen over rule pairs: signature match (owner-rule territory + shape compat) then JOINT feasibility (posture compatibility: verify-args feature sets jointly resolvable; edit-region overlap/adjacency constraints; disclosed-omitted unknowns). Automates the FRONT of the `compose-not-merge` adjudication, which today is manual per batch (Batch 469's rider-face row is the convention in action).
2. **Assembled fixture evidence** — a compose pair's adjudication is priced by assembling per-rule fixture verdicts + ONE composition arm, without a from-scratch end-to-end run. Honest limit (verdict round 2): unlike a Lean law proof — which holds over its whole domain and composes soundly — a fixture battery covers only its LISTED inputs; assembled evidence is an adjudication AID measured against the compile-gate oracle, never a soundness proof. Corpus-scoped: the workspace's five `.proofs/` Lean instances are the domain-wide exception (§2.4) — over THOSE registries the paper's certificate assembly applies at full soundness. The compile-gate stays ground truth at apply time (never bypassed — safety law intact).
3. **Compose-mass accounting** — the score-bench carries evidence-backed-pair growth vs corpus growth (the 4×-vs-27× metric): the corpus's compose surface is currently UNMEASURED.

## 1. Paper Core Findings

1. **Interface typing is the cheap screen.** Signature `s(x) = (canonical quantity label, SI dimension powers, carrier type)`; typed match retains 36,120/418,793 field pairs (91.4% cut). Canonicalization = fixed alias table (the concept merge), like our lint-key normalization (Issue 168's AHEAD_OF_PIN registry + Issue 167's pattern-mentioned disclosure).
2. **Joint feasibility beats per-range checks.** 46 pairs pass every individual bound yet fail jointly (Z3 over linear constraints); nonlinear constraints are recorded as OMITTED, never silently dropped, and checked later (state search / Lean). Fixed-parameter propagation loop solves single-unknown Eq constraints to fixpoint first (`connection_screen.py:fixed_by_owner`).
3. **Connectivity ranking carries almost no feasibility signal.** Top-1000 KG-ranked pairs pass at 3.2% vs 3.0% base rate; typed-match ranking reaches 18-22%. Recovery to 100 verified connections: rank 455 (compositional graph) vs 3,148 (typed only) vs 15,166 (connectivity).
4. **Fault diagnostics**: connectivity missed all 30 seeded faulty variants; domain checks caught 28, dimensions 5; algebraically-equivalent rewrites all accepted (soundness over recall of rewrites).
5. **Proof assembly is both cheaper and more complete than proof search.** Assembled domain-preservation proofs: 794/794 chains (31 certificates) with zero search; default tactics from scratch: 268/794 under budget. Registry 8→32: individual proofs 58→234 (4×), 2-mechanism chains 175→4,766 (27×), plus 14,872 three- and 40,015 four-mechanism chains — 59,653 total, all certified by assembly.
6. **Mutations over verified models**: addition (new component + coupling maps), substitution (replace law within a fixed input-output boundary — the demote-the-loser law's shape), crossover (transfer subdiagram via entry/exit maps — the FACE mechanism's shape). Every candidate passes the same source-review + kernel check before the expensive test; one Lean-passing candidate FAILED simulation and the agents traced + repaired the wall law (verify-before-test caught a modeling fault the kernel could not).
7. **Subcomposition reuse**: a verified group serves as a composite morphism elsewhere provided its assumptions hold — cumulative discovery.

## 2. Distillation

### 2.1 The fusion (pinned claim)

**Typed-interface composition screening (canonical-surface match + joint posture/region feasibility, nonlinear unknowns disclosed-omitted) plus assembled fixture evidence from per-rule fixture batteries (an adjudication aid measured against the compile-gate oracle — never a soundness claim), over the riir-refine rule corpus — mechanically ranking `compose-not-merge` candidates and pricing composed faces by assembled evidence, with compose-mass accounting on the score-bench — consuming rule metadata that already ships, distinguished from span_shape_dispatch (retrieval pruning) and from the manual compose-not-merge convention (no typed screen) by the pair-level joint-feasibility decision.**

Corpus mapping (rules ↔ FormalGen):

| FormalGen | riir-refine | Ships today? |
|---|---|---|
| law / morphism | corpus rule (domain × category × span annotations) | yes |
| interface (quantities + domain) | rule surface signature: domain, category, `SpanShape` row, bench_spec, `applies_to_path`, verify posture | metadata exists, no signature TYPE |
| canonical concept + alias table | lint key + AHEAD_OF_PIN registry + Issue-167 disclosures | partially |
| SI dimension + carrier | shape axis (body form, decl vs line rule) | partially (`span_shape_dispatch`) |
| typed match | owner-rule territory overlap + shape compat | **NO (manual)** |
| joint linear feasibility | posture compatibility (verify-args feature sets jointly resolvable — `feature_closure.py`'s shape) + edit-region overlap/adjacency | **NO (compile-gate finds late)** |
| nonlinear disclosed-omitted | the house honest-omission law (match) | yes (as law) |
| per-law certificate (Lean) | 4-arm count-pinned fixture gate | yes per-rule |
| certificate ASSEMBLY (paper: sound — Lean proofs hold over the whole domain) | assembled FIXTURE EVIDENCE (ours: batteries cover listed inputs only — measured oracle agreement, not soundness) | **NO** |
| mutations | face (crossover), demote-the-loser (substitution), new-rule (addition) | manual |
| test stage (FEA) | compile-gate `fix_verify` + clippy re-run | yes |
| registry growth 4×/27× | compose-mass on score-bench | **NO (unmeasured)** |

### 2.2 Consumer reframe (priority #1 — strong)

The rulewright's `compose-not-merge` adjudication is manual, per batch, recorded as faces citing owner entries (`.docs/11_domains/rust_perf.md`, e.g. Batch 469's prefix-sum-2d rider face). The candidate space is quadratic in corpus size (~600 rules → ~180k within-domain pairs) and grows every batch; the faces are found by judgment alone; whether a pair composes is discovered at compile-gate time or missed. The compose screen ranks that space by typed signature + joint feasibility; assembled fixture evidence prices the pair BEFORE the expensive gate; compose-mass makes the corpus's composition growth visible for the first time. Output lands report-only first (`--compose-report` + score-bench line, the coverage-manifest/batch-diversity birth posture), then feeds the mining queue (`--misses` intake, the epiplexity_census lane shape).

### 2.3 Game reframe (priority #2 — moderate, not primary)

Game-side analogs ship as late refusals, not registry ranks: the interaction book's walk dry-runs requirements before applying anything; the RUN press refuses vessels whose interfaces mismatch (basename-keyed asset index — the mirror-twin lint); the editor's `covered_twice` refuses an item covered twice by modifier bands (a JOINT-feasibility refusal at authoring time — the closest shipped cousin of §1.2). A compose screen could rank step×grant×shop compositions for quest authors, but the editor's validated forms already block most infeasible authoring — the gap is ranking, not feasibility. Decision family (ESC tables, escalate grammar): no cross-lane composition surface — thin, not pursued. Primary consumer stays the rulewright (fusion priority #1).

### 2.4 Signal-diffs (every coverage dismissal)

- **`span_shape_dispatch` / `kernel_pregate` / `ane_pregate`**: consume span-shape/path-word signals to narrow the per-query retrieval fan-out (a RANKING/PRUNING decision over rules for one input file). The compose screen consumes interface signatures + joint constraints to screen COMPOSITION feasibility of registry PAIRS (a pairing decision over the corpus itself). Different signal, different decision; compose (the screen's signature includes the shape axis as one input), never merge.
- **`compose-not-merge` convention**: an adjudication OUTPUT (a face record), applied manually; carries no typed screen, no joint feasibility, no certificate, no accounting. The screen mechanizes its FRONT; faces remain the output artifact.
- **grammaturgy `Compose` seam** (riir-grams): GENERATION (prompt text → Topogram, abstain-typed), not feasibility screening. **`descent_repair` seam**: bounded single-element moves over ONE corrupted document's `step:<n>` triples with a CostTable — a mutation operator without interface typing, registry-level composition, or certificates; FormalGen's operators act ACROSS a registry of verified models with entry/exit maps. The grams side is named in the guide as a second-instance candidate only (the two-instance law holds — no new seam trait proposed now).
- **Fixture gates**: per-rule local evidence exists (count-pinned, 4-arm); the ASSEMBLY of pair evidence and the registry-scale accounting do not. (Round-2 note: the paper's per-law certificates are Lean proofs valid over whole domains — soundly composable; fixture batteries are input-listed evidence — composable only as MEASURED evidence, never as soundness. The rename carries this.)
- **`feature_closure.py` (riir-chain) / `cfg_row_implication_gate` (katgpt-rs)**: joint feature-set feasibility for BUILD postures — the posture-compatibility check inside our screen is the same resolution shape; compose, cite as the posture-axis cousin.
- **Lean proofs across the workspace** (`Phase5Specialization.lean` etc.): proof reuse via specialization exists repo-locally; assembled-composition ACCOUNTING at registry scale does not. Scope note (owner challenge 2026-12-08, "we do have lean?"): the fixture-battery limit above is CORPUS-scoped — the five `.proofs/` instances (katgpt-rs + riir-ai/riir-chain/riir-neuron-db/riir-dapps) carry whole-domain Lean theorems (any-interleaving TUNA conservation, every-mint-path mint ceiling, at-most-once nonce replay, every-scalar HLA boundedness, the dapps shipped-binary refinement), gated by the proof gates (build + no-`sorry` + axiom budget + the script-pinned theorem inventories) with perturbation negative-controls and paired Rust spec-match twins. Over a `.proofs/` registry, FormalGen's certificate assembly applies at FULL soundness (universally-quantified guarantees compose by modus ponens) — that class is named as a second-consumer candidate in Plan 643's activation trigger (a), where no evidence-honesty downgrade is needed. The missing piece on our side is the same as everywhere: registry-scale chain ENUMERATION + assembled-certification accounting (the 4×/27× metric) over the proofs' own interface algebra.
- **katgpt-rs 294 (Viable Manifold Graph)**: navigates a latent subgraph by Jacobian-volume + viability predicate — different mechanism entirely (graph traversal vs typed-interface feasibility), dismissed.
- **GOAT gates themselves** (pre-registered falsifiers before expensive benches): the verify-before-expensive-test culture already lived workflow-wide; the paper's addition is the COMPOSITION claim with assembled certificates — which our gates do not yet do.

### 2.5 Stationary-surface check (4a)

The compose screen is a pure function of corpus metadata — a STATIC surface. All outputs are LEVEL readouts (precision@k, evidence-backed-pair counts, compose-mass ratio — the growth curves are counters/ratios, like the paper's own). No dynamics signal (slope/churn monitor) is wired anywhere; nothing mutates state in response to the screen.

### 2.6 PoC posture

The novelty claim rests on the §1 searches (external none-direct, internal zero after signal-diffs). The QUALITY axis ("97%-class candidate reduction on OUR corpus") is explicitly **pre-registered, not claimed** — it is Plan 453's G2 bar with its falsifier. Architectural feasibility needs no defend-wrong PoC: the paper's own Apache-2.0 code (pinned sha) demonstrates the mechanics, and every input the fusion needs (rule metadata, fixture gates, compile-gate) already ships.

## 3. Verdict

**GOAT (fusion) — Super-GOAT promotion written and gated.** Scoring (round 2, post-review): Q1 no prior art — external searches found no published analog of typed-interface + joint-feasibility composition ranking over a verified model registry (closest: semantic scientific-workflow composition — concept exists, no quantified ranking-vs-connectivity benchmark; near-concurrent arXiv:2612.02353 is single-field QM library building, one day later, no registry/mutation/gating); internal zero after signal-diffs. Q2 new behavior class — mechanical compose adjudication + assembled pair evidence are capabilities the rulewright lacks (manual + compile-gate only). Q3 selling point — "our rulewright ranks rule compositions by typed interface and joint posture feasibility and prices composed faces by assembled fixture evidence before any compile gate, with compose-mass accounting." Q4 force multiplier — rulewright corpus + fixture-gate discipline + score-bench + gram-family second-instance candidate + the Lean-proof conventions: ≥2 pillars. **Downgraded from Super-GOAT to GOAT on review (round 1 REVISE, addressed):** (a) the ground truth is thin — ~5 distinct composed-face phrases across batch rows, so Plan 453 T1.1's ≥10-pair floor may honestly BLOCK and Q2's measured axis could be unmeasurable today; (b) the certificate analogy overstated soundness (fixture batteries cover listed inputs; only the interface + feasibility legs are provable). **Promotion trigger (pre-written): T1.1 collects ≥ 10 ground-truth pairs AND G2 (recovery-rank bar) is green — the grade re-tiers to Super-GOAT in the same commit as the bench record.**

**Selling point (explicit):** the self-evolve rule corpus becomes a verified composition registry — mined rules stop being a flat list and become composable, evidence-backed building blocks whose pair space is screened mechanically, exactly the transition FormalGen demonstrates for physical mechanisms.

**MOAT gate**: riir-refine — consumer-first moat, in scope (corpus structure, selection math, eval harness extension, rulewright-consumed primitive). katgpt-rs — the hoist target, **DEFERRED**: Plan 643 is kept as the hoist SPEC only (a single-consumer hoist would violate the extract-on-second-consumer law; the kernel builds refine-local under Plan 453 T2/T3 first; 643 activates on a second consumer or Plan 453 G2 green, and any future katgpt-core landing is KEYLESS under an existing umbrella — never a new feature key, the feature-cap law). No public leak: guide + plans in private repos; the paper is CC BY-NC-ND (cited, not reproduced); the Apache-2.0 code is method-mined, never copied.

**Routing**: note + guide here (`487`, `488`); consumer plan `riir-refine/.plans/453`; hoist-spec plan `katgpt-rs/.plans/643` (DEFERRED). Fusion priority ladder #1 (self-evolve stack) satisfied. Proof path: Plan 453 carries the fixture (historical face records + seeded pairs), the falsification arm (a known composed face ranked below bar = FAIL; a planted infeasible pair accepted = FAIL), and the pre-registered G1-G4 bars. Ungoat discipline: if the gates fail, the grade is struck and the lane demoted in the same commit.
