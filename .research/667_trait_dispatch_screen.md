# Research 667 — Clippy edits can change constructor and comparison behavior
**Status:** NEGATIVE, 2027-01-01. Keep both candidates review-only. [Plan 673](../.plans/673_trait_dispatch_screen.md), claim `e70df364`.

[Bench 094](../.benchmarks/094_default_level_fired_histogram.md) reports two
warnings in two crates for each lint across the merged five waves.
Wave 5 itself includes `bounded-collections-0.3.3` for the unit constructor
and `pomelo-impl-0.2.3` for partial ordering. Neither lint key occurred in
the local 662_t01 span capture or the Rust and JSON corpus under `src`
and `assets`. The following synthetic cases test the suggestions. They
make no claim about the behavior of the sampled crates.

Run `uv run --no-project --offline python scripts/plan673_trait_dispatch_probe.py`.
Clippy 0.1.99 (`b940084d7e`) produced four edits. The probe applies each
JSON byte span independently, compiles the original and edited fixtures
under Rust 2024, and checks the exact output. All seven builds succeeded.

| Site | Applicability | Before | After |
|---|---|---|---|
| Derived unit default | MachineApplicable | 1 traced call | 1 traced call |
| Instrumented unit default | MachineApplicable | 1 traced call | 0 traced calls |
| Ordinary key | Unspecified | 3 comparisons agree with Ord | 3 agree |
| Key with inherent reverse cmp | Unspecified | 3 comparisons agree with Ord | Only equality agrees |

`default_constructed_unit_structs` deletes `::default()`. Rust allows a
[custom Default implementation](https://doc.rust-lang.org/std/default/trait.Default.html).
A unit value alone cannot prove that skipping this call is safe. Require
evidence of an effect-free constructor before reconsidering automation.

`non_canonical_partial_ord_impl` replaces the method body with
`{ Some(self.cmp(other)) }`. For the same receiver Rust looks up
[inherent methods first](https://doc.rust-lang.org/reference/expressions/method-call-expr.html).
The shadowing case selects an inherent comparator that reverses the
order, violating [PartialOrd consistency with Ord](https://doc.rust-lang.org/std/cmp/trait.PartialOrd.html).
Reconsider automatic rewriting only with proof of the intended method
and preservation of the original comparison's effects.
