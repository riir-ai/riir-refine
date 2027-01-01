# Research 666 — Evaluation order in Clippy some_filter
**Status:** SCREENED 2027-01-01 — review only. [Plan 672](../.plans/672_some_filter_screen.md).

[Bench 094](../.benchmarks/094_default_level_fired_histogram.md) observed this
diagnostic on akin 0.4.0 in wave 5. No existing rule keyed this lint in
`src` or `assets`. The [upstream diagnostic](https://rust.googlesource.com/rust/+/a29e5e14c924426db075adb5eb00d842ccd843c4%5E2..a29e5e14c924426db075adb5eb00d842ccd843c4/)
warns that evaluation order changes.

Run `python3 scripts/plan672_some_filter_probe.py` from the repo root.
The probe applies JSON byte spans in descending order and compiles both
versions with Rust 2024. Clippy 0.1.99 (b940084d7e) reported three
`MaybeIncorrect` replacements. Each version ran with both predicate values.

| Input | Original | Suggested |
|---|---|---|
| Literal 7 and independent flag | None or Some(7) | Same |
| Owned string and independent flag | None or the owned string | Same |
| Predicate reads its argument | Some(7) | No suggestion |
| Cell initially false, value replaces it with true, predicate reads it | Some(false) | None |

The last predicate ignores the closure argument but observes the same
cell. The original writes before reading. The rewrite reads before
writing. Both evaluate the value eagerly. Compilation alone would accept
both. Keep this lint out of automatic fixes unless independence can be
proved. No corpus or runtime changes.
