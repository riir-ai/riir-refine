# Research 672 — A single-binding match holds its temporaries longer than the let that replaces it
**Status:** NEGATIVE, 2027-01-01. Keep `match_single_binding`, `nonstandard_macro_braces` and `new_ret_no_self` review-only. [Plan 678](../.plans/678_binding_return_brace_screen.md), claim `111c0050`.

Wave 5 of [Bench 094](../.benchmarks/094_default_level_fired_histogram.md) counts
`match_single_binding` twice in protobuf-codegen 3.7.2, `new_ret_no_self` once in
slog-async 2.8.0 and `nonstandard_macro_braces` once in gfx-hal 0.9.0, all with exit
code zero. No rule or screen covered them. The cases below are synthetic and say
nothing about those crates.

Run `uv run --no-project --offline python scripts/plan678_binding_return_brace_probe.py`.
It applies each suggestion of Clippy 0.1.99 (`b940084d7e`) on its own, compiles the
result under Rust 2024 and compares the output.

## match_single_binding

Temporaries in a match scrutinee live until the match ends. In a `let` they drop at
the semicolon, and the binding itself lives to the end of the enclosing block.

| Case | Before | After | Clippy's label |
|---|---|---|---|
| value copied out of a guard | `use1`, `drop1` | `drop1`, `use1` | MaybeIncorrect |
| lock read in the scrutinee, `try_lock` in the arm | `1 false` | `1 true` | MaybeIncorrect |
| guard bound by value, code after the match | `use1 drop1 after` | `use1 after drop1` | MaybeIncorrect |
| match in value position | `use1 drop1 2` | `drop1 use1 2` | MaybeIncorrect |
| borrow from a guard | `use1 drop1` | E0716, does not build | MaybeIncorrect |
| plain value, `_` on a call, outer name shadowed | | same | MaybeIncorrect |
| `_` on a place | | same | MachineApplicable |

Four edits compile and change behavior, so the compile gate would keep them. The lock
case matters most: the arm no longer runs under the lock. Only the `_` on a place form
is marked MachineApplicable, and the sample does not show that it occurs in practice.
A rule for it needs evidence of that form first.

## nonstandard_macro_braces

Every edit is marked MachineApplicable. Two of the eight do not compile:

- `format!{"a"}` as a function's last expression becomes `format!("a");`. The added
  semicolon makes the function return `()` (E0308).
- A `vec ! { … }` pattern inside a `macro_rules!` matcher is rewritten to brackets, so
  the macro no longer matches its caller.

The compile gate would revert both. The other six gave the same output. A macro that
the crate defines under a standard name was not reported. The lint is style only, with
one hit in the wave, so the edit is not worth a rule.

## new_ret_no_self

Clippy reports it and offers no edit. Changing the return type or the name is an API
decision.
