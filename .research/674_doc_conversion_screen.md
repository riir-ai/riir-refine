# Research 674 — Empty docs and conversion dispatch
**Status:** REVIEW ONLY 2027-01-02. [Plan 680](../.plans/680_doc_conversion_screen.md), probe `7de190c3`, amo job `2e78fe37`.

[Bench 094](../.benchmarks/094_default_level_fired_histogram.md) wave 5
recorded 67 `empty_docs` and two `from_over_into` warnings in gfx-hal
0.9.0. These counts motivated independent fixtures. The results below
do not establish that gfx-hal exhibits either failure.

Run `uv run --no-project --offline python -B scripts/plan680_doc_conversion_probe.py`
from the repository root with Clippy 0.1.99 (b940084d7e) and Rust 2024.

- Both `///` alone and `#[doc = ""]` satisfied rustdoc with
  `-Dmissing_docs`. Each triggered one diagnostic without a replacement.
  Deleting either attribute manually made rustdoc reject the public
  function. Neither nonempty control triggered a diagnostic.
- Four complete `MachineApplicable` conversion suggestions compiled.
  Direct field access, a macro with an expression arm and an associated
  constant preserved output 7. In the fourth fixture, rewriting
  `read!(self)` to `read!(val)` selected the literal `(val)` arm before
  the expression arm. The result changed from 7 to 9.

Keep both review-only. Empty documentation needs meaningful text.
Conversion review must account for token-sensitive macros even when
the corrected program compiles. The probe reports conversion differences
on stdout, so exit zero alone cannot establish equivalence.
