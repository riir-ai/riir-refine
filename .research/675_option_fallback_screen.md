# Option fallback replay
**Status:** Review only. Plan 681, probe `da1f344b` on Clippy 0.1.99 (b940084d7e).

Run `uv run --no-project --offline --no-cache python -B scripts/plan681_option_fallback_probe.py`.
Check the printed verdicts for both branches. Exit status alone does not detect a changed output.

Of nine Rust 2024 programs, six received edits. All six rebuilt and printed
the same output for Some and None.

- `manual_unwrap_or_default` offered two Unspecified edits. The custom
  default printed once on None. Neither the borrowed receiver with a
  competing trait nor the explicit Item(0) produced a report.
- `option_if_let_else` offered four MaybeIncorrect edits. The literal used
  map_or. The side effect, division and index stayed lazy via map_or_else.
  The conflicting borrow control had no report.

Neither lint supplied a machine-applicable edit. This sample provides no
basis for automatically applying either lint across arbitrary receivers.
