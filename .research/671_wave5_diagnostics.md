# Research 671 — Five Clippy diagnostics from wave 5
**Status:** Screen complete 2027-01-01. Plan 677, lease commit `96165be6`. No automatic rule added.

Bench 094 data in `.benchmarks/data/094_t05/results_wave5.jsonl` contains
six warnings across four crates. Only three warnings survive the exit-zero filter.
The JSON records counts. The examples below are independent Rust 2024 fixtures.

| Diagnostic | Crate | Count | Exit | Clippy 0.1.99 (b940084d7e) |
|---|---|---:|---:|---|
| empty_line_after_outer_attr | alga 0.9.3 | 2 | 101 | MaybeIncorrect deletion. Check which item the attribute should cover. |
| suspicious_arithmetic_impl | alga 0.9.3 | 1 | 101 | No replacement. XOR can implement addition on bits. |
| needless_doctest_main | powershell_script 1.1.0 | 1 | 0 | No replacement. Check the complete example. |
| write_literal | yaxpeax-arch 0.3.4 | 1 | 0 | Two MachineApplicable spans, one replacement and one deletion. |
| single_range_in_vec_init | hi-doc 0.4.4 | 1 | 0 | Two MaybeIncorrect alternatives. Collecting a range and repeating zero both lose the required range element type. |

Run `uv run --offline --no-project python -B scripts/plan677_wave5_probe.py`.
Separate offline `cargo test --doc` runs each executed one passing test,
first with explicit main and then after manually removing the wrapper.
[Rustdoc preprocessing](https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html#pre-processing-examples)
adds a main when absent. The assertion fixture covers an ordinary unit-returning
example only. Recheck hidden lines and return types on the actual example.

For write_literal, replaying both spans in descending byte order escaped
the braces as `a{{b}}` and removed the argument. Both binaries wrote
`v=a{b}` into a String. Keep this as a candidate for atomic driver edits.
A single fixture and one successful crate provide no coverage for other
format strings or custom writers. The other four remain review-only.
