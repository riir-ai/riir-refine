# Research 668 — Clippy edits to comparison and operator operands can change results
**Status:** NEGATIVE, 2027-01-01. Keep `cmp_owned` and `op_ref` review-only. [Plan 674](../.plans/674_operand_form_screen.md), claim `fc5dcdf3`.

The `094_t05` manifest behind [Bench 094](../.benchmarks/094_default_level_fired_histogram.md)
counts two warnings in one crate for each lint. Neither key occurred in
`src`, `assets`, `.plans`, `.research` or `.docs` before this screen. The
cases below are synthetic and say nothing about the sampled crates.

Run `uv run --no-project --offline python scripts/plan674_operand_form_probe.py`.
It applies each suggestion of Clippy 0.1.99 (`b940084d7e`) on its own,
compiles the result under Rust 2024 and compares the output. All nine edits
are marked MachineApplicable and compile. Five changed the output.

| Lint | Case | Before | After |
|---|---|---|---|
| [cmp_owned](https://rust-lang.github.io/rust-clippy/stable/index.html#cmp_owned) | `&str` with `to_owned` or `to_string` (2 edits) | true | true |
| cmp_owned | `ToOwned` that folds case | true | false |
| cmp_owned | `Display` with a counter, and a `PartialEq` of its own | false, 1 call | true, 0 calls |
| [op_ref](https://rust-lang.github.io/rust-clippy/stable/index.html#op_ref) | `String` compared through references (2 edits) | true | true |
| op_ref | `&a + &b` on a Copy type with separate impls | reference impl | value impl |
| op_ref | `a + &b` on the same type | reference impl | value impl |
| op_ref | `left == &b` with `PartialEq<M>` and `PartialEq<&M>` | false | true |
| op_ref | `&a + &b` on a type that is not Copy | no warning | not applicable |

`cmp_owned` compares two different relations. The original uses the owned
type's `PartialEq` on a converted value, and the edit uses the borrowed
type's. They agree for `str` and `String`. Nothing makes them agree for
other types. `op_ref` picks another impl of the operator, and only
convention makes the impls agree.

The move-only control is good news: Clippy did not suggest an edit that
would move the operands.

Reconsider automation only when the operand types are resolved and known.
For `cmp_owned` that is `str` or `String` on both sides. For `op_ref` it is
a type from the standard library. Syntax alone cannot show either.
