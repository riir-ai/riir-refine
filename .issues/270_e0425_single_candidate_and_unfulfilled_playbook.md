# Issue 270 — the rustc-lint playbook follow-ups: the E0425 single-candidate template + the `unfulfilled_lint_expectations` playbook

**Status:** OPEN — filed 2026-12-09 by the Tier-1 residual-closure batch (delegated verdict session `336f3121`: round 1 REVISE → round 2 AGREE with binding conditions C1–C3; T3 stayed deferred per the verdict and files HERE; the C3 T0 outcome is pinned below)

**Claimed:** zed-509d7747@amo, 1796806769, expires 2026-12-11T08:59:29+00:00

## Context

Bench 169's structural finding: the `--fix-compile` playbook set is `e0597 + borrowck + E0614` only — every other code takes the MISS path (auto-dumped template-authoring requests; the 38 bench-169 miss files are this issue's standing intake). The motivating screenshot showed an agent hand-fixing an E0425, an E0502, and three lint-denied diagnostics across several compile rounds. The Tier-1 batch closed the lint half (the P21 rustc allowlist + the `unused_mut` feature-casualty gate + the `too_many_arguments` draft advisory); this issue owns the two remaining bounded follow-ups.

## T-A: the E0425 single-candidate template

- [ ] Capture-first: mine the bench-169 E0425 miss files (`.refine/misses/`) + every organic E0425 miss accumulated since, and confirm the typo class dominates the surface before any template is written.
- [ ] Template: apply rustc's own "a candidate might be..." suggestion ONLY when exactly one candidate exists AND (verdict requirement) the candidate resolves under EVERY feature combination of the owning crate — else refuse.
- [ ] The two-feature-set proof-test row (the Tier-1 batch's shape): the refusal must fail visibly if the check is removed.
- [ ] Corpus + gate: N≥20 verified cases (the Bench-045 shape), a territory row in `corpus_gen::territory_of` (E0425 = its own territory, never blended), fixtures standalone-compiled AND executed (debug AND −O).

## T-B: the `unfulfilled_lint_expectations` playbook — the C3 outcome, PINNED

The T0 capture (2026-12-09, scratch crate, `cargo clippy --message-format=json -- -D warnings`): the diagnostic carries code `unfulfilled_lint_expectations` and **NO MachineApplicable child** — the primary span's `suggested_replacement` is null and both children are prose with `spans: []` (`note` "`-D unfulfilled-lint-expectations` implied by `-D warnings`" + `help` "to override `-D warnings` add `#[allow(unfulfilled_lint_expectations)]`"). Per verdict C3: **routes to the playbook fallback lane, NOT the P21 allowlist** — recorded here so the corpus counts stay honest.

- [ ] Author the lint-name playbook via the evolve contract (`lint_name := error_code` — the memory layer needs no change): delete the `#[expect(...)]` attribute the primary span names.
- [ ] Multi-lint attribute (`#[expect(dead_code, unused_mut)]`): remove ONLY the named lint (own fixture) — never the whole attribute.
- [ ] Feature-load-bearing expect → refuse, never delete (the same casualty law as the Tier-1 batch's `unused_mut` gate).
- [ ] Corpus N≥20 + the same gate/process rows as T-A.

## Route

Rides the miner's authoring loop (the miss queue is the intake); claim with a lease before implementing.
