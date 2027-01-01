# Research 670 — Rustfmt attributes and numeric bindings
**Status:** REVIEW ONLY 2027-01-01. Plan 676, claim `ec63b39f`. Neither lint was covered at `4696d628`.

Bench 094 wave 5 (`.benchmarks/data/094_t05/results_wave5.jsonl`) has
200 rows, 90 distinct lint keys and 1,420 warnings when summing the lints
maps. Filtering to exit code zero leaves 174 rows, 85 keys and 1,397
warnings. All three `deprecated_cfg_attr` warnings came from
protobuf-codegen-3.7.2 (success). All three `just_underscores_and_digits`
warnings came from alga-0.9.3 (compile error). Only the former contributes
successful-crate evidence. Neither sample establishes rewrite safety.

Run `uv run --no-project --offline python -B scripts/plan676_cfg_binding_probe.py`.
Clippy 0.1.99 (b940084d7e), Rust 2024, synthetic metadata builds.

- [deprecated_cfg_attr](https://rust-lang.github.io/rust-clippy/stable/index.html#deprecated_cfg_attr)
  supplied the same MachineApplicable whole-attribute replacement
  `#[rustfmt::skip]` for all three cases. Without the rustfmt cfg, both
  original spellings compiled. With `--cfg rustfmt`, the legacy
  `rustfmt_skip` was unknown while `rustfmt::skip` compiled. All edited
  cases compiled in both states. The replacement erased the inline
  comment in the third case. Require comment preservation before automation.
  These builds test cfg expansion, not formatter output.
- [just_underscores_and_digits](https://rust-lang.github.io/rust-clippy/stable/index.html#just_underscores_and_digits)
  flagged the parameter and shadowing local named `_1` separately and
  both tuple bindings `_2` and `__3`. The closure parameter `_4` got
  no such diagnostic. No replacements were supplied. A rename needs
  binding resolution including the shadow initializer and interpolated
  format references. Leave name selection to the author.
