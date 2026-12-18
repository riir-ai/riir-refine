# distill — provenance (the misses behind each law)

Reference file for the `distill` skill. Each law in SKILL.md traces to a miss recorded here; the laws stand without this file, read it when you need the WHY.

## Snapshot counts are claims, not facts (2026-10-31)

Sibling sessions land batches continuously — a queue-snapshot count read at verdict time can be stale by hours, and one full verdict round paid for it: the Research-485 arc filed three wait-gates on an issue a sibling session had already implemented and closed. Hence the LIVE-STATE rule in Pre-flight: re-derive counts from the domain `corpus.rs`, check `git log` on `.distill/`, and `git log --follow` any sibling issue/plan before calling it OPEN or blocked.

## The transcription-law founding miss — penthera (2026-10-26)

Penthera's first pass graded NO on "no Rust surface to transcribe" — a gate that exists NOWHERE in this skill. The then-stale routing table ("`sec` DOES NOT EXIST YET") plus the Accepts columns' Rust-shaped wording invited the misread. Owner challenge ("the distill should just map to the right domain and not skip it by language — rewrite anylang to Rust") forced the transcription law. Full grading: `examples.md` §penthera.

## The FOLD / P113 founding miss (Research 362)

Research 362 graded sccache's `pre_exec`-disables-posix_spawn as the A-lead GOAT candidate — the mechanism was sccache's OWN landed fix at the pin (`mock_command.rs:269–282` + the `share_jobserver` opt-in flag), caught only because the wetrun lane re-derived the fix site in-source. The outbound-PR lane would have shipped a duplicate-of-their-own-code PR. Cost of the check: one grep per lead at the already-open clone.

## Stationary-surface category error (rethink Issue 047 round 1, 2026-10-31)

A monitor-shaped candidate whose regime conditions presuppose a stateful host (drifting rates, sloping values, oscillating selection) was graded against a feed-forward/exact target surface. The fixture cannot reproduce the real host posture without mutated host state ⇒ the regime is unreachable — the candidate is KILL/ANNOTATE, not a weak-keep.

## The GOAT two-class split — dial9 (2026-09-17)

The retired veto reading ("no benchable candidate ⇒ MARGINAL") meant no tokio source could EVER grade YES while the corpus contained a tokio family graded in by earlier verdicts — that contradiction is the tell that the gate was misread. Owner challenge ("why you ditch B grade?") forced the split: a domain-level benchability gap is a per-rule ANNOTATION, never a source demotion. Both grades preserved in Research 179 (a corrected verdict keeps BOTH grades — resolved precedent, not history to overwrite). Full story: `examples.md` §dial9.

## Lane-intel founding miss — qwen38-recipe verdict (2026-09-05)

The qwen38-flash-6bit-m3-ultra-recipe verdict was graded C+/MARGINAL correctly on the corpus axis — and simultaneously filed the owner-challenged finding (a production-qualified instance of the ANE-GDN configuration our own Bench 775/779 named as the sign-flip path for the open Issue 769 lane) as a conversation FOOTNOTE. The lane intelligence was the most valuable thing in the source and nearly went unrecorded. That miss is why Axis 2 is mandatory for every perf-relevant source.

## Product-coverage founding miss — dial9 tokio (2026-09-17)

The dial9 verdict recorded "0 tokio hits in riir-ai/.issues" — an ISSUE-LEDGER fact that must never be read as a surface fact: our own repos run tokio, and rules mined from a source fire at home too. A small family on a top-tier lib is a coverage gap a seeding source can fill.

## Procedure-axis founding — the Astra gist (2026-12-07)

Owner directive: "stack md too, not just corpus." The Astra vector-DB gist carried no corpus rules but a repeatable agent procedure — the founding skill-stacking artifact. Grading + caveat bounds: `examples.md` §Astra.

## Verdict-gate founding miss — meshoptimizer (2026-12-06)

The meshoptimizer verdict (YES B−) was committed without the gate under the "docs-only recording" misread — while the fleet's own YES verdicts (stateright, turso, ane-cgtools, open-daytona, RES dLLM) all carry negotiation session ids in their queue rows. When the gate ran late (owner challenge), it caught a real technical defect in the filed artifacts: the pre-registered R1 bench axis was ORDER-BLIND (a single-ACMR metric cannot discriminate the pipeline order — the reversed fetch→cache order ties or wins ACMR while regressing fetch overfetch) and would have crowned the wrong order in a staged plan. The gate is cheap; a wrong pre-registered axis is not.

Pre-gate precedent, kept honest: the Tacit MARGINAL verdict of 2026-12-05 recorded conversation-only without a negotiation — a valid recording SHAPE, but under this gate its verdict would have negotiated first.

## Batch 59 — the exhaustive-equivalence founding

A magic-number division port landed with casual tests only; the exhaustive/boundary equivalence gate was added after floor-vs-ceil magic broke at d=3 x=3 and u32-wrap carry loss broke at d=7 x=u32::MAX — both caught pre-landing once the gate existed, both invisible at small random tests.

## Research 057 — the subagent-grep lesson

A subagent's failed grep is not evidence of absence. The coordinator verifies every CRITICAL reachability claim with its own grep.

## Plan-first precedent — Plan 006 / Batch 60

Plan 006 was created retroactively at owner request (2026-08-18); every batch after it is plan-first — the plan opens BEFORE the first corpus edit.
