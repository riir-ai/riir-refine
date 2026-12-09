# Plan 453: Compose Screen + Assembled Fixture Evidence over the Rule Corpus

**Date:** 2026-12-08
**Research:** [katgpt-rs/.research/705_FormalGen_Typed_Composition_Screen.md](../../katgpt-rs/.research/705_FormalGen_Typed_Composition_Screen.md) (method note of record) · guide [488](../.research/488_Compose_Screen_Guide.md) (this repo, private)
**Source paper:** [arXiv:2611.41809](https://arxiv.org/abs/2611.41809) — FormalGen (Marom & Buehler); code Apache-2.0 `lamm-mit/FormalGen` @ `84c9d2a`, method-mined
**Target:** `riir-refine/src/compose_screen/` (new module) + Cargo feature `compose_screen` (opt-in, report-only first)
**Status:** Active — Phase 0 + Phase 1 COMPLETE 2026-12-10 (claimed + landed by zed-453-compose@m3, epoch 1797051840, exp 2026-12-11T17:30Z: P0 verified complete — the 488 guide, katgpt-rs 705 + 643 and both highwaters landed with 08befe24; the P0 box ticked), Phase 1 T1.1–T1.3 landed 2026-12-10: T1.1 ground truth = **44 distinct face pairs over 40 owner rules** (floor ≥ 10 MET; `assets/compose_screen_pairs_v1.jsonl`, extractor `scripts/compose_screen_ground_truth.py` + the compose-adjudication enricher `scripts/compose_screen_enrich_pairs.py`, 23 rows carry `compose_true`, owner resolution verified against the corpus spans), T1.2 negatives = **9 planted, 3 per class** (`assets/compose_screen_negatives_v1.jsonl`, planter `scripts/compose_screen_plant_negatives.py`, every rule id verified present in the corpus), T1.3 prereg below. Phase 2 next (the T2.1/T2.2 screen consuming katgpt-core 643).

**Claimed:** zed-453-compose@m3, 1797051840, expires 2026-12-11T17:30Z
- [x] P0 filing committed (this plan + 488 + katgpt-rs 643 + highwater bumps; the method note landed as katgpt-rs 705 — moved from the originally-allocated riir-refine 487, that number burned per the monotonic discipline) — VERIFIED complete at claim: guide 488 landed 08befe24 with this plan; katgpt-rs 705 + plan 643 on katgpt-rs develop; `.plans/.highwater` 460 and `.research/.highwater` 706+ both bumped in the filing commits.

---

## Goal

Mechanize the `compose-not-merge` front: rank rule pairs by typed-interface signature + joint feasibility, price composable pairs by ASSEMBLED FIXTURE EVIDENCE (per-rule gates + one composition arm) without a from-scratch compile run, and account compose-mass on the score-bench. Evidence honesty (round-2 law for this lane): fixture batteries cover only their listed inputs — assembled evidence is an adjudication AID with a MEASURED compile-gate-oracle agreement rate, never a soundness proof; only the typed-interface + joint-feasibility legs carry a provable claim. Report-only until its gates pass; the compile-gate (`fix_verify`) remains ground truth at apply time — this lane never bypasses it. GOAT gates below are pre-registered; a failed gate demotes the lane in the same LANDING — the refine commit carrying the gate verdict, plus a katgpt-rs 705 grade-line commit citing the refine hash (the Issue-798 sibling-commit law; the grade of record is katgpt-rs 705, not a file in this repo) (ungoat discipline).

## Phase 1 — Ground truth fixture (before any screen code)

### Tasks

- [x] **T1.1** Extract the ground-truth positive set: every face/compose record in the corpus annotations + `.docs/11_domains/*.md` batch rows (compose-not-merge adjudications), normalized to (owner rule, face rule) pairs. Floor: ≥ 10 distinct pairs, else the plan BLOCKS (not enough ground truth to gate a ranker) and this is recorded honestly. **DONE 2026-12-10: 44 distinct (owner, face) pairs over 40 owner rules** — `assets/compose_screen_pairs_v1.jsonl` (face rows carry batch/plan/research provenance + host file; `compose_true` set where the note carries an explicit compose adjudication — 23 rows). Extractors: `scripts/compose_screen_ground_truth.py` (the FACE (Batch N, Plan P / Research R) scan, owner = the rule whose context_notes carry the marker, resolved by file-order rule spans — spot-verified) + `scripts/compose_screen_enrich_pairs.py` (the compose-adjudication classifier over the marker window). The `.docs/11_domains` rows are restatements of the corpus notes (25 compose mentions, none a pair the corpus lacks) — counted, not duplicated.
- [x] **T1.2** Seed the negative set: planted infeasible pairs across three classes — posture conflict (verify-args feature sets unresolvable jointly), region conflict (edit regions overlap neither disjoint nor nested), shape mismatch (SpanShape rows incompatible). ≥ 3 pairs per class. **DONE 2026-12-10: 9 planted, exactly 3 per class** — `assets/compose_screen_negatives_v1.jsonl` (planter `scripts/compose_screen_plant_negatives.py`); every rule id on both sides verified present in the corpus by grep; each row carries the spelled infeasibility (the refusal class Phase 2's joint-feasibility leg must hit) + `expected: refuse`.
- [x] **T1.3** Pre-register the G2 bar in this file BEFORE the first ranked run: mean recovery rank of the T1.1 positives ≤ 1/3 of the connectivity-baseline ordering (same pairs, unranked tie order averaged). No post-hoc re-pin (the bench-hygiene law). **PREREGISTERED 2026-12-10 (the pin of record):** G2 bar = mean recovery rank of the 44 T1.1 positives ≤ **⅓ of the connectivity-baseline mean rank** (44/2 = 22.0), i.e. **bar ≤ 7.34**; the connectivity baseline = the same 44 pairs ordered by unranked tie order (first-come file order), its mean rank computed on the SAME read. Measured on the first `--compose-report` ranked run against `compose_screen_pairs_v1.jsonl`; the number lands in the G1 gate row + score-bench history; a miss demotes to suggestion-only per the gate table — never a re-pin.

## Phase 2 — Signature + ranker (consuming katgpt-core 643 kernel)

### Tasks

- [ ] **T2.1** `compose_screen::signature` — extract the typed interface per rule from EXISTING metadata (`span_shape_annotations`, domain, category, bench_spec, `applies_to_path`, verify posture, trigger tokens); fixed alias table for trigger-token canonicalization. No new metadata collection.
- [ ] **T2.2** `compose_screen::screen` — typed match (owner territory + shape compat) then joint feasibility via the exact-rational leg: posture feature-set joint resolution (the `feature_closure` shape, in-process), region relation (disjoint/nested/overlap), recorded-omitted list for unknown interactions (honest-omission law — never a silent pass). The joint-feasibility solver carries a BUDGET CAP (max vars × max rows constants) and returns a typed refusal (`UndecidableBudget{vars, rows}`) beside `UndecidableNonlinear` — Fourier-Motzkin elimination can square the constraint set per step, so an unbounded run is a correctness and a G3-cost hazard; over budget refuses, never truncates silently.
- [ ] **T2.3** `--compose-report` (report-only, exit 0, the epiplexity_census/coverage-manifest birth posture): ranked pair table + omitted list + cost line. Feature-gated; demote `RIIR_REFINE_COMPOSE_SCREEN=0` exact literal; feature-off byte-identical.

## Phase 3 — Assembled fixture evidence + accounting

### Tasks

- [ ] **T3.1** Composition-arm fixture harness: for screened-compatible pairs, generate the one-file both-rules fixture and compile once (this is the ONLY compile the evidence adds — cheaper than the from-scratch leg, more targeted than the corpus sweep).
- [ ] **T3.2** Evidence record (NOT a certificate — the round-2 rename): (A gate ∧ B gate ∧ posture ∧ region ∧ composition arm) with the assemble-vs-from-scratch classification + the oracle verdict written down per pair. The record ASSERTS nothing about inputs outside the batteries; it REPORTS the agreement rate.
- [ ] **T3.3** Score-bench line `compose-mass: evidence-backed K pairs (M assembly-covered, N gate-only) over C rules` — LEVEL counters only (stationary-surface law); tracked per landing.
- [ ] **T3.4** Mining-queue feed: top unscreened candidates join the `--misses` intake rows (report-only), the epiplexity_census lane shape. NO actuation into fix dispatch — that is owner-gated and out of this plan.

## Phase 4 — Second-instance design note (riir-grams, NO code)

### Tasks

- [ ] **T4.1** One-page design note (inside this repo's `.docs/`, not a grams file): how the act's future verification seam would consume the kernel for topogram composition feasibility. The two-instance law holds — no seam trait until a real second instance lands.

## GOAT gates (pre-registered)

| Gate | Bar | Falsifier |
|---|---|---|
| G1 correctness | all T1.1 positives rank compose-compatible; all T1.2 negatives screen out | a known face ranked incompatible, OR a planted negative accepted — either = FAIL |
| G2 ranking value | mean recovery rank ≤ 1/3 of connectivity baseline (T1.3 pin) | bar missed = demote to suggestion-only, re-open needs a new representation axis, never a re-pin |
| G3 cost | screen adds ≤ 1.0 ms p50 / ≤ 5.0 ms p95 per RUN (registry-level, once; not per file) | over bar = demote the joint-feasibility leg (typed match remains) |
| G4 evidence honesty | assembled fixture evidence matches the compile-gate oracle on every sampled pair (zero disagreements = the bar); the assembled-vs-from-scratch cost delta measured and reported; the 794-vs-268 coverage analog REPORTED as an observation if it appears — never a gate bar (a coverage claim would assert soundness this lane does not have) | ANY oracle disagreement = FAIL loud (the evidence pipeline is wrong, never advisory-silenced) |

## Non-goals

- No fix-dispatch actuation, no compile-gate bypass, no grams seam trait, no Z3 dependency (the joint-feasibility leg is exact-rational Fourier-Motzkin, budget-capped, refine-local — the katgpt-core hoist is Plan 643, DEFERRED).
