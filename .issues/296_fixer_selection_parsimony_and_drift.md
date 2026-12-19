# Issue 296 — Exact-tie parsimony ordering in `select_best_candidate` (Cyborg LM transfer)

**Status:** PROPOSED. Scoped by verdict round 1 (session `9c45da3d-1c1c-4fc7-9517-8306543f3007`, 2026-12-19): EXACT ties only, layered AFTER the σ² tie-break — the ε-near-tie form is REFUSED by the recorded Issue-048-T3 design law and is NOT proposed here. Origin: reflex `.research/021_Cyborg_Language_Models_Program_Replacement.md` (track B) — the best-set rule of "Cyborg Language Models" (Ivanitskiy et al., 2026-12, <https://miv.name/clm>) §7.3: *"a list or tree within 0.001 of a winner … and at most 10 bytes larger, wins instead"* — at near-ties, the simpler artifact wins. Our transfer is the lawful subset.
**Claimed:** zed-321475ed@m3, 1797692604, expires 2026-12-21T15:03Z

## The delta

`HealPipeline::select_best_candidate` (`src/self_evolve.rs:557`) resolves **exact combined-score ties** today by:

1. GP σ² override when installed (Issue 048 T3, `with_gp_tiebreak` — higher posterior-variance direction wins; fires ONLY on exact f32 equality; "never overriding payoff" is the recorded design: *"The strict `==` is the DESIGN: an epsilon compare would let near-ties trigger the σ² override, which is exactly what 'never overriding payoff' forbids"*, self_evolve.rs:610-621);
2. otherwise FIRST-INDEX (pool insertion order — test-pinned: `"no GP → first-index tie order"`).

Exact ties are already payoff-equal, so the paper's parsimony instinct transfers lawfully as the FINAL layer: **on exact ties that remain after the σ² step (equal combined score AND equal σ²), order by `Candidate.code` byte length ascending — the smaller fix wins.** Zero payoff override by construction: it fires only where payoff is already exactly equal, never displaces σ², never touches a strictly-greater score. In default (no-GP) builds it replaces the arbitrary first-index resolution.

## Shape (house-consistent with 048)

- Install-time like the GP tie-break: `with_parsimony_tiebreak()` on `HealPipeline`; **default pipeline bit-identical to today** (first-index/σ² unchanged), test-pinned the same way `gp_tiebreak_default_pipeline_has_none_installed` pins 048.
- Layering: payoff → σ² (if installed) → parsimony (if installed) → first-index fallback.
- Promotion to default is a verdict-gated call after the score-bench cell (never self-flipped).

## Scope note — what round 1 folded out (recorded, not a task)

The paper's **score-drift** rule (a stored val score that didn't reproduce on rerun → keep the candidate, re-judge on fresh data, never trust the stored number) has **no candidate-level binding in refine**: the numbers adjacent to selection are outcome history (`evolution.score_candidate` + the `BetaPosterior` belief), not re-runnable measurements. The drift discipline is therefore recorded in reflex Research 021 §2 as corroboration + a design lesson; the standing approximations that already carry it are the content-addressed index-cache digest checks (stale/corrupt entries refuse loud), `collapse_monitor`'s store-level NON-DETERMINISTIC detection, and the P104 unverified-kept audit (`verified=false` on kept edits under a failed final check). No store/field recomputation target exists — filing one would bind to nothing.

## Tasks (each with its proof path)

- [ ] Implement `with_parsimony_tiebreak()` in `self_evolve.rs` beside the GP seam; default bit-identical, pinned by a `parsimony_tiebreak_default_has_none_installed` test mirroring the 048 shape. Proof: fixtures below, standalone-compiled AND executed debug AND -O.
- [ ] Fixture battery: (i) exact tie, no GP → smaller `code` wins (default build: first-index unchanged — the bit-identity pin); (ii) exact tie, GP installed, distinct σ² → σ² wins (parsimony does NOT displace it); (iii) exact tie, GP installed, equal σ² → smaller code wins (the new layer); (iv) strictly greater combined score with larger code → greater score wins regardless of size (the 048 payoff law holds under parsimony); (v) non-tie scores → parsimony never consulted.
- [ ] Score-bench strata: `parsimony_tiebreaks` count per run (report-only until the promotion verdict). **Falsifier (pre-registered):** if the cell shows exact-post-σ² ties never occur in a real campaign window, the layer is dead weight — close this issue NEGATIVE and keep the fixtures as the record.
- [ ] One frozen real read (a `--fix` campaign window): kept-fix size distribution under parsimony vs incumbent ordering + any outcome regression → typed verdict, promotion/demotion recorded here.

## Refusals

- No ε-band, no margin-of-error comparison anywhere in this lane — the 048 design decision (`self_evolve.rs:610-621`) stands; re-opening it is a separate, explicit owner-verdict act, not this issue.
- If the layer shows any payoff movement (a different candidate chosen where scores were NOT exactly equal) → implementation bug; revert, the fixtures above must catch it.
