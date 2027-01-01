# Issue 321: `cargo refine fix` edits code whose lint the project turned off

**Status:** IN PROGRESS — reproduced, root cause read.
**Claimed:** katgpt-rs-e2@amo, 1798820166, expires 2027-01-03T16:16:06Z

A project writes `#![allow(clippy::new_without_default)]` and the fix lane still adds the
`Default` impl. The edit compiles, so the compile gate keeps it. Found while checking issue
320 on 30 crates.io crates: gif 0.14.2, naga 30.0.2, rustls 0.23.49 and wgpu-core 30.0.2 all
turn that lint off at the crate root, and rustls writes down why.

## Reproducer

```rust
#![allow(clippy::new_without_default, clippy::needless_return)]
pub struct W { pub x: u8 }
impl W { pub fn new() -> Self { W { x: 1 } } }
pub fn f(a: u8) -> u8 { return a; }
```

`cargo refine fix --no-verify src` applies both edits. An item-level
`#[allow(clippy::needless_return)]` is ignored in the same way.

## Root cause

`lint_level::gated_lints` tests only lints in the allow-by-default groups.
`LintLevels::enables` already gives the right answer for a default-on lint, but nothing asks.
Attributes on items and on `mod` are not read at all.

## Tasks

- [ ] T1 Gate default-on lints too, when the manifest, the crate root or the file turns them
  off. `--groups` must not override an explicit `allow` of a default-on lint.
- [ ] T2 Item level: decline an edit inside an item whose own attributes, or an enclosing
  item's, allow the lint. The innermost attribute wins.
- [ ] T3 The skip line and the run totals name the reason (allowed by the project, or
  allow-by-default).
- [ ] T4 Reproducer: 0 edits, and one edit again when the attribute is removed.
