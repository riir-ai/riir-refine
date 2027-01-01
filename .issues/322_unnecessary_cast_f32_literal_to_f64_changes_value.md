# Issue 322: `unnecessary_cast` rewrites `1e-3f32 as f64` to `1e-3_f64`, which is a different number
**Status:** IN PROGRESS. Found 2027-01-02 by the Proposal 072 consumer sweep.
**Claimed:** codex-b8e75f7d5b65@m3, 1798830907, expires 2027-01-01T22:15:07Z

## What happened

The literal arm of `src/domains/clippy_lints/proposers/unnecessary_cast.rs`
(`rewrite_typed_literal`) strips an existing suffix and writes the cast target's.
For a float literal whose suffix is another float type, that is not an identity:
`1e-3f32 as f64` rounds to f32 first and then widens; `1e-3_f64` never rounds.

The 2026-12-22 sweep (riir-train `06e8345ef`) did this to two literals in
`crates/riir-train-engine/src/hnet_probe/trainer.rs`, under a comment saying the
f32 step is deliberate. `hnet_probe::trainer::tests::wsd_schedule_shape` then fails:
left 0.0008673652, right 0.00086736516. These two are the only lines of that shape
in that commit; the sibling repos the sweep touched have not been checked.

The compile gate cannot catch this, because both forms compile.

## Tasks

- [ ] Refuse when the operand is a float literal with an explicit suffix that differs
      from the cast target (`f32` to `f64`, and `f64` to `f32` for double rounding).
      Keep the same-suffix case (`2.0f32 as f32`) and the unsuffixed case.
- [ ] Tests: `1e-3f32 as f64` and `1e-3_f32 as f64` refuse; the kept cases still fix.
- [ ] Correct the module doc, which calls every suffix substitution bit-identical.
- [ ] Search the repos swept on 2026-12-22 for the same rewrite and restore any found:
      `git log -p --since=2026-12-20 | rg '^-.*[0-9]_?f32 as f64'`.
