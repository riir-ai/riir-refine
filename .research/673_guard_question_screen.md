# Research 673 — Guard and question mark edits can lose source information
**Status:** REVIEW ONLY 2027-01-02. [Plan 679](../.plans/679_guard_question_screen.md), claim `7074d389`, probe `4f1e3a38`.

[Research 259](259_batch228_coverage_pack19.md) deferred both candidates.
[Bench 094](../.benchmarks/094_default_level_fired_histogram.md) wave 5
recorded two redundant_guards warnings in axum-auth 0.8.1 and two
needless_question_mark warnings in spirv_cross 0.23.1. Both builds exited
successfully. Those counts motivated the independent examples below.
They do not describe the code in either crate.

Run `uv run --no-project --offline python -B scripts/plan679_guard_question_probe.py`.
The probe applies the two spans of each suggestion together and checks
the resulting program with Rust 2024 and Clippy 0.1.99 (b940084d7e).

- [redundant_guards](https://clippy.rust-lang.org/stable/index.html#redundant_guards)
  gave four MaybeIncorrect suggestions. The literal and range controls
  retained their outputs. Replacing `Some(x) if x == 1` with `Some(1)`
  made a later `Some(1)` arm statically unreachable. With
  `deny(unreachable_patterns)` the original compiled and the edit failed.
  Another edit erased a comment inside the guard.
- [needless_question_mark](https://clippy.rust-lang.org/stable/index.html#needless_question_mark)
  gave two MachineApplicable suggestions. Both preserved the success and
  error results. Removing the wrapper from `Ok(/*keep*/ n?)` erased the
  comment. The control converting the error from u8 to u16 drew no warning.

Keep both out of automatic fixes. A compile check catches the broken arm
but cannot detect either lost comment. Reconsider when an edit can preserve
trivia across both spans and check reachability in the surrounding match.
