# Issue 296 — Exact-tie parsimony ordering in `select_best_candidate` (Cyborg LM transfer)

**Status:** LANDED (layer + fixtures + measurement lane + first cell, 2026-12-19). Scoped by verdict round 1 (session `9c45da3d-1c1c-4fc7-9517-8306543f3007`, 2026-12-19): EXACT ties only, layered AFTER the σ² tie-break — the ε-near-tie form is REFUSED by the recorded Issue-048-T3 design law and is NOT proposed here. Origin: reflex `.research/021_Cyborg_Language_Models_Program_Replacement.md` (track B) — the best-set rule of "Cyborg Language Models" (Ivanitskiy et al., 2026-12, <https://miv.name/clm>) §7.3: *"a list or tree within 0.001 of a winner … and at most 10 bytes larger, wins instead"* — at near-ties, the simpler artifact wins. Our transfer is the lawful subset.
**Lease closed:** zed-321475ed@m3, 1797692604, expires 2026-12-21T15:03Z (claim record: zed-321475ed@m3, epoch 1797692604, was expires 2026-12-21T15:03:00+00:00; closed at landing)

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

- [x] Implement `with_parsimony_tiebreak()` in `self_evolve.rs` beside the GP seam; default bit-identical, pinned by a `parsimony_tiebreak_default_has_none_installed` test mirroring the 048 shape. Proof: fixtures below, standalone-compiled AND executed debug AND -O (debug default posture + `CARGO_TARGET_DIR=/tmp/i296-target --release`, 5/5 + 25/25 self_evolve + collapse suites green both postures).
- [x] Fixture battery (all five in `self_evolve.rs`, green debug AND -O): (i) exact tie, no GP → smaller `code` wins + the default-build twin stays first-index (the bit-identity pin); (ii) exact tie, GP installed, distinct σ² → σ² wins (parsimony does NOT displace it; counter 0); (iii) exact tie, GP installed, equal σ² → smaller code wins (the new layer; counter 1) — the equal-σ² pair is found by a deterministic bounded search (BLAKE3 embeds + IEEE f64 folds, same every run) over a fixture family whose collision odds beat hand-pinning, with the retrieval order (dot-vs-query ranking) mirrored so the smaller fix arrives as the challenger; (iv) strictly greater combined score with larger code → greater score wins regardless of size (the 048 payoff law holds under parsimony; counter 0); (v) non-tie scores → parsimony never consulted (counter 0, both GP and no-GP twins).
- [x] Per-run strata count `parsimony_tiebreaks` (report-only until the promotion verdict) — **scope correction landed with it: the `--score-bench` fixpoint lane never calls `select_best_candidate`** (it drives the AST proposers directly, `heal_fixpoint_lane_classified`), and neither does the main `--fix` lane (visitor path). The count therefore rides the pipeline (`parsimony_tiebreak_count()`) and the ONE standing lane that runs real selection over the real store: the collapse report (`--collapse-report`, `collapse_monitor::measure_with_parsimony` + `collapse_report_common_with`), armed by the PROMOTE-ONLY env `RIIR_REFINE_PARSIMONY_TIEBREAK` (exact `1`/`true`/`on`; unset byte-identical). **Falsifier first cell (2026-12-19, m3, release build `cargo-refine 0.6.0` @ this tree): `parsimony tiebreaks: 36` over the real 611-row store × 48 spans, double-run `[deterministic]`** — the NEGATIVE branch (exact ties never occur) is REFUTED for this window: ~75% of served spans carry an exact tie the incumbent resolves by arbitrary first-index order. Honest caveat: these are the NO-GP class (GP is not armed in any production lane, so no exact-POST-σ² window exists yet — the post-σ² class becomes observable only when a GP-armed selection lane runs).
- [-] One frozen real read (a `--fix` campaign window): kept-fix size distribution under parsimony vs incumbent ordering + any outcome regression → typed verdict, promotion/demotion recorded here. BLOCKED on a lane that serves selections (the collapse lane is measurement-only over fixtures; the `--fix` visitor path never selects) — the read happens in whatever lane first arms the layer over real serving (the escalation/regate posture or a future GP-armed window), with the env armed for the window. DEFER-MARKED 2026-12-20 (m3 housekeeping lane): unblock = a lane serving real selections with `RIIR_REFINE_PARSIMONY_TIEBREAK` armed; no re-pin or retune before then.

## Landing record (2026-12-19, zed-321475ed@m3)

- `src/self_evolve.rs`: `parsimony: bool` + `parsimony_tiebreaks: usize` on `HealPipeline`; `with_parsimony_tiebreak()` / `has_parsimony_tiebreak()` / `parsimony_tiebreak_count()`; the selection tie ladder is now payoff (`>`) → σ² (strictly-higher takes, strictly-lower refuses) → parsimony (`parsimony_takes`, strict byte-length `<`, counter increments exactly on a decided pick) → first-index. Default pipeline bit-identical (pinned).
- `src/collapse_monitor.rs`: `CollapseMetrics.parsimony_tiebreaks` (carried in the determinism bit-signature, `par=` suffix), `measure_with_parsimony`, `collapse_report_common_with`, `parsimony_lane_armed()`; the armed window prints `parsimony tiebreaks: N (…)`, silent-when-unarmed.
- `src/bin/heal.rs`: the `--collapse-report` mode reads the env once and arms the store + envelope reads (the `fresh(empty)` baseline stays incumbent).
- Pre-existing (NOT this lane, disclosed): 66 lib-test failures in `domains::kernel_opt`/`domains::rust_perf` corpus count-pins (e.g. "batch 528 re-pin: 1259 = kernel 1247 + perf 685") — present at origin/develop before this branch; the mining lanes' re-pin bookkeeping, untouched here.

## Refusals

- No ε-band, no margin-of-error comparison anywhere in this lane — the 048 design decision (`self_evolve.rs:610-621`) stands; re-opening it is a separate, explicit owner-verdict act, not this issue.
- If the layer shows any payoff movement (a different candidate chosen where scores were NOT exactly equal) → implementation bug; revert, the fixtures above must catch it.
