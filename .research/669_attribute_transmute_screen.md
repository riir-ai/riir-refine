# Research 669 — Attribute removal across configurations and identity transmute
**Status:** CLOSED 2027-01-01. Review only for both candidates. Plan 675, lease `fb77253b`.

Bench 094 wave 5 records eight double_must_use and six useless_transmute
warnings, each lint confined to one sampled crate. These were the two
highest counts without a literal key in src, assets, .plans, .docs or
.research before the claim. Synthetic probes establish risk, without
classifying the sampled crates.

Run `uv run --no-project --offline python -B scripts/plan675_attribute_transmute_probe.py`.
Rust 2024, Clippy 0.1.99 (b940084d7e), metadata only.

- [double_must_use](https://rust-lang.github.io/rust-clippy/stable/index.html#double_must_use)
  offered one MachineApplicable deletion. With strict enabled the return
  type also carries must_use. Two discarded calls produced four warnings
  before deletion and three after. Without strict, two warnings became
  one. The call to issue() lost its only warning. The message-bearing
  explicit() control retained its function attribute. A single configuration
  cannot certify a public API change.
- [useless_transmute](https://rust-lang.github.io/rust-clippy/stable/index.html#useless_transmute)
  reported both u32 and String identity conversions. Neither diagnostic
  carried a replacement. Leave the unsafe block and its scope to review.
