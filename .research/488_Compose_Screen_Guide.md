# Research 488: Compose Screen Guide — Evidence-Backed Rule Composition

> **Companion to:** katgpt-rs/.research/705_FormalGen_Typed_Composition_Screen.md (the method distillation + verdict of record — moved there per the 673/198 routing precedent). Method source: arXiv:2611.41809 FormalGen (Marom & Buehler); code Apache-2.0 `lamm-mit/FormalGen` @ `84c9d2a` (method-mined, never copied).
> **Date:** 2026-12-08
> **Status:** Active — GOAT guide; Super-GOAT promotion gated on Plan 453 T1.1 ≥ 10 pairs ∧ G2 green (verdict round 2 record)
> **Classification:** Private — selling-point doc (riir-refine consumer-first moat)

---

## TL;DR — commercial value

The rule corpus becomes a **verified composition registry**: every rule carries a typed interface signature, every compose pair is screened by typed-interface match + joint feasibility before any expensive compile gate, every adjudicated pair carries ASSEMBLED FIXTURE EVIDENCE (per-rule fixture verdicts + one composition arm, measured against the compile-gate oracle — never claimed as soundness), and the score-bench accounts compose-mass — adjudicated-pair growth vs corpus growth. Selling point in one line: **"our rulewright mechanically adjudicates compose-not-merge, prices composition by assembled fixture evidence before compile-gating, and shows its composition surface growing — the corpus is a registry of composable, evidence-backed building blocks, not a flat lint list."** No competitor rulewright (clippy-fix tooling class) has a composition screen, assembled pair evidence, or composition accounting.

## The distilled modelless primitive

1. **Interface signature** (pure metadata math, deterministic, zero-alloc): per rule, `(domain, category, span-shape row, bench_spec, applies_to_path mask, verify posture, trigger-territory tokens)`. Canonicalization via the alias rule (fixed synonym table, mirroring `connection_screen.py`'s canonical concepts).
2. **Typed match**: a pair is a compose CANDIDATE when the signatures overlap on the pairing axis (same owner territory + compatible shape row) — the cheap 90%-class cut.
3. **Joint feasibility** (the expensive-but-bounded leg): exact-rational joint check over the pair's recorded constraints — verify-posture feature sets jointly resolvable; edit regions disjoint-or-nested; bounds satisfiable TOGETHER (Fourier-Motzkin over linear constraints in the refine-local budget-capped leg, Plan 453 T2.2; nonlinear/unknown interactions recorded OMITTED, never silently assumed).
4. **Assembled fixture evidence** (NOT certificate assembly — the round-2 rename): pair adjudication = rule A's fixture verdict ∧ rule B's fixture verdict ∧ posture resolution ∧ region relation ∧ one composition arm (both applied to one fixture file, compiled once). Assembled without a from-scratch corpus run; the compile-gate remains ground truth at apply time (never bypassed). **Soundness limit, stated plainly and corpus-scoped (owner clarification 2026-12-08):** a Lean law proof holds over its whole domain, so the paper's per-law proofs compose soundly; a fixture battery covers only its listed inputs, so A's fixtures + B's fixtures certify NOTHING about A∘B on inputs neither battery covers. Ours is measured evidence (oracle-agreement rate), and only the typed-interface + joint-feasibility legs carry a provable claim. The workspace's own five `.proofs/` Lean instances DO carry whole-domain theorems — over a `.proofs/` registry the paper's assembly is sound at full strength (the Plan 643 second-consumer class); the evidence-honesty downgrade is specific to the fixture-battery corpus.
5. **Compose-mass accounting**: score-bench line `compose-mass: evidence-backed K pairs (M assembly-covered, N gate-only) over C rules — ratio R`; growth tracked per landing like the paper's 4×-vs-27× curves.

## Connection map

| Component | Home | Consumes | Feeds |
|---|---|---|---|
| generic kernel (`compose_screen` feature) | `katgpt-rs` Plan 643 | typed records + rational constraints | the refine consumer |
| signature extraction | `riir-refine` Plan 453 P2 | existing rule metadata (`span_shape_annotations`, bench_spec, postures) | typed-match ranker |
| ranker + `--compose-report` (report-only) | Plan 453 P2/P3 | kernel + signatures | mining queue (`--misses` intake), score-bench line |
| assembled fixture evidence | Plan 453 P3 | fixture-gate verdicts + composition arms | adjudication records, compose-mass |
| second-instance candidate | riir-grams (design note only, Plan 453 P4) | the two-instance law — NO new seam trait now | future act verification seam |

## Latent ↔ raw boundary

Not applicable by construction: this primitive is **symbolic metadata math** (typed records, exact rationals, boolean feasibility). No embedding, no latent vector, no sigmoid/softmax anywhere; the only numeric outputs are LEVEL counts/ratios for accounting. The house latent-vs-raw laws bind nothing here because no latent state exists on the surface — the sync/latency tiering question reduces to "runs once per scan at registry level" (Plan 453 G3 pins the cost bar).

## What's private vs open

- **Private (this guide + Plan 453):** the rulewright selling point, the corpus-specific signature semantics, the adjudication/accounting UX, the mining-queue wiring.
- **Open (Plan 643, katgpt-core `compose_screen` — DEFERRED hoist spec):** the generic kernel — typed interface records, domain-preservation composition law, exact-rational joint feasibility (Fourier-Motzkin with the budget cap, no Z3), chain-guarantee assembly algebra over any proof-carrying registry. Activates on a second consumer or Plan 453 G2 green; KEYLESS under an existing umbrella (never a new feature key). Apache-2.0-method-derived, our own implementation, no copied code.
- **Method provenance:** arXiv:2611.41809 (CC BY-NC-ND — cited only).

## Validation protocol (pre-registered — the gates that keep or kill the grade)

- **G1 correctness/falsifier:** every historical composed face (ground truth = the face records in the corpus annotations + batch rows) must rank compose-compatible; every planted infeasible pair (seeded negative: posture conflict / region overlap / dimension mismatch) must screen out. Either firing wrong = FAIL.
- **G2 ranking value:** mean rank to recover the known composed faces ≤ 1/3 of the connectivity-baseline ordering on the same pair space (the paper's 455-vs-15,166 shape, scaled honestly to our corpus size; the bar is pre-registered BEFORE the first run).
- **G3 cost:** registry-level screen added wall per scan within the standing G5-class bars (p50 ≤ 1.0 ms / p95 ≤ 5.0 ms, once per run — not per file); demote switch `RIIR_REFINE_COMPOSE_SCREEN=0` exact-literal, feature-off byte-identical.
- **G4 evidence honesty:** assembled fixture evidence matches the compile-gate oracle on every sampled pair (zero disagreements = the bar; ANY disagreement = FAIL loud — the evidence pipeline is wrong, never advisory-silenced); the assembled-vs-from-scratch COST delta is measured and reported; the paper's 794-vs-268 coverage analog is REPORTED as an observation if it appears, never a gate bar (a coverage claim would assert soundness we do not have).
- **Ungоat discipline:** any failed gate demotes the lane in the same LANDING — the refine commit carrying the gate verdict + a katgpt-rs 705 grade-line commit citing the refine hash (the Issue-798 sibling-commit law; the grade of record lives in katgpt-rs 705, not here); the refine HISTORY row records the verdict.

## P0–P3

- **P0** (now): note + guide + plans filed; grade = GOAT, promotion trigger written. ✅ this filing.
- **P1**: kernel refine-local (Plan 453 T2/T3 — records, typed match, Fourier-Motzkin with the size cap, fold). The katgpt-core hoist stays DEFERRED (Plan 643 = the hoist spec; activates on a second consumer or Plan 453 G2 green; keyless under an existing umbrella, never a new key).
- **P2**: refine signature extraction + ranker + report-only `--compose-report` (Plan 453).
- **P3**: assembled fixture evidence + compose-mass score-bench line + mining-queue feed; grams second-instance design note.
- **Owner-gated (never agent-default):** any actuation beyond report-only (ranker feeding fix dispatch), any grams seam trait (waits for a real second instance).
