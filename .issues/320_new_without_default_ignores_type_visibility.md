# Issue 320: `new_without_default` heals types that are not exported — clippy is silent there

**Status:** IN PROGRESS — reproduced, root cause read.
**Claimed:** katgpt-rs-e2@amo, 1798817044, expires 2027-01-03T15:24:04Z

`cargo refine fix` inserted a `Default` impl that clippy does not ask for and nothing calls.
It compiles, so the compile gate passes it: the result is dead code, not a break.

## Reproducer

tiny-handwriting-diffusion-rs at `6c3170d`, cargo-refine 0.7.1 (build `24f8e89ae769`):

- `cargo clippy --lib -- -W clippy::new_without_default` → no finding
- `cargo refine fix src examples tests` → `new_without_default` at `src/random.rs` line 46

The type is `pub struct Ziggurat` with `pub fn new() -> Self`, in `mod random;`, which is
private and not re-exported. The edit was reverted there by hand.

## Root cause

`src/domains/clippy_lints/proposers/new_without_default.rs` requires `new` to be `pub` and
names that "the conservative reading" of clippy's premise, effective exportation. It never
reads the visibility of the type, nor of the module, so it is the wider reading.

## Tasks

- [ ] T1 Refuse when the type is declared in the same file and is not plain `pub`
  (parse-only, test beside `non_pub_new_refuses`).
- [ ] T2 `pub` type in a private module (this reproducer): a parse of one file cannot see
  it. Apply the edit only where the run's own clippy pass reported the lint at that span,
  or make it suggest-only when there is no such report.
- [ ] T3 Check which other proposers rest on effective exportation and share the gap.
- [ ] T4 Rerun the reproducer: 0 edits.
