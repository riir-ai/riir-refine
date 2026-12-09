# The Grams Second-Instance Design Note — topogram composition feasibility through the compose-screen kernel

> **Plan 453 T4.1** (the grams design note — NO code, NO seam trait). The
> two-instance law holds: the `riir-grams` act's future verification seam
> waits for a real second consumer before any trait lands. This note is
> the design-of-record for HOW that seam would consume the
> `compose_screen` kernel when the second instance arrives, so the future
> wiring is a read of this page, not a re-derivation.
>
> **Companion docs:** the method note of record is
> katgpt-rs `.research/705` (FormalGen distill); the consumer guide is
> this repo's `.research/488`; the lane itself is
> `src/compose_screen/` (feature `compose_screen`, report-only) — its
> gate verdicts live in `.benchmarks/179` (G1/G2 PASS, G3 projection not
> met) and `.benchmarks/180` (G4 FAILED — the prediction legs are
> observational; the arm verdicts are the measured truth).

## What the grams act is (the second-instance candidate)

`riir-grams`'s `grammaturgy` act composes topograms: a repair, a fill, or
a compose step takes existing topogram documents and emits a new one
(the riir-ai `strategy_grammar` instance, plan 645, is the first act
consumer; the map instance is the other). A composed topogram is valid
only if its parts compose — exactly the question this repo's compose
screen answers for RULES: are the two pieces' interfaces compatible, do
their constraints resolve jointly, is there evidence the composition
works?

## The mapping (rule lane → topogram lane)

| compose_screen concept (rules) | grams act analog (topograms) |
|---|---|
| `RuleSignature` (domain, categories, shape bits, benchability, territory tokens) | the topogram's declared vocabulary: domain tag, step-lattice pitch, the act's FORMAT_VERSION, the carrier's `step:<n>` triple surface |
| territory-token overlap (the typed match) | the act's own vocabulary overlap — two topograms whose steps speak the same `step:` grammar region |
| declared posture/region rows (`constraints::DECLARED_PAIRS`) | the act's recorded composition adjudications (compose/not notes at the document level — the same face-record discipline the rule corpus carries) |
| joint feasibility (exact integer Fourier-Motzkin over 0/1 indicators) | the joint constraint check over the composed document's bounds — step indices, lattice extents, capacity rows: ALL integral affine by construction, the same domain the FM leg is exact over |
| `Undecidable` (the honest omission) | the act's typed `Abstain` — a composition the recorded evidence cannot decide is refused as a value, never guessed (the grams laws already name decline-as-default) |
| assembled fixture evidence (one compile per pair) | one VALIDATOR RUN per composed pair — the act's existing round-trip/golden gates are the oracle; the G4 lesson (bench 180) applies verbatim: cheap legs are observational, the oracle run is the truth |
| compose-mass counters | the act's composition-surface accounting (adjudicated pairs over documents) |

## What the seam would consume (when the second instance lands)

1. **The kernel half is already hoist-shaped.** `compose_screen::signature`
   + `screen` are domain-parameterized by tables, not by rule types — the
   Plan 643 hoist spec (katgpt-core, DEFERRED) names the generic records.
   The grams act would path-dep the hoisted kernel crate and carry its
   OWN signature extraction (topogram vocabulary), never a rules dep.
2. **The FM leg needs nothing new.** `feasibility.rs` is exact over ℤ
   with implicit 0/1 box rows; topogram constraints (step indices, pitch,
   extents) encode as indicator + bound rows directly. The MAX_VARS/MAX_ROWS
   budget refusals carry over unchanged (a topogram compose has the same
   blow-up shape per elimination step).
3. **The evidence half carries the G4 lesson, not the G4 bar.** The grams
   act's oracle is its own round-trip gate (deterministic, in-process) —
   cheaper than a rustc subprocess. The design note's law: cheap legs
   report; the oracle verdict is written down per composition; an
   agreement-rate claim needs a NEW pre-registered bar over oracle-eligible
   material — the zero-disagreement-over-raw-material shape is measured
   FALSE for this repo's corpus and must not be re-registered blindly.
4. **What the seam must NOT take:** the rule corpus's alias/stop tables
   (rules vocabulary), the DECLARED_PAIRS rows (rule adjudications), the
   fixture harness (rustc-bound). Those are consumer-side by construction.

## The two-instance law compliance

NO trait, no crate, no feature exists for this seam today. The trigger
remains the grams act's real second consumer (riir-grams Proposal 061's
kill check lineage); when it fires, the hoist spec (katgpt-rs Plan 643)
activates and THIS page is the design input. Until then this note is
prose only — the lane's boundary pins (no actuation, no grams seam, no
Z3) are unchanged.
