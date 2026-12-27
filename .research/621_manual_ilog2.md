# Clippy manual_ilog2 changes the zero case
**Status:** NEGATIVE. [Plan 617](../.plans/617_manual_ilog2_mining.md), claim `8bac4e03`. Keep the unrestricted rewrite review-only.

On m3 with Rust 1.99.0 (`b940084d7`), Clippy emitted one
`MachineApplicable` replacement for function `c` below. It suggested
`x.ilog2()`. The two forms that spell the width with `u8::BITS` drew
no suggestion. All three arithmetic forms agreed with the proposed
replacement on all 255 positive inputs in both overflow modes.

For zero, the leading-zero count is eight. With overflow checks off,
each subtraction returns 4294967295. With checks on, each panics.
The [standard library](https://doc.rust-lang.org/std/primitive.u8.html#method.ilog2)
specifies that `ilog2(0)` panics, which the fourth row confirms in both runs.

```rust
#![warn(clippy::manual_ilog2)]
fn a(x:u8)->u32 {u8::BITS-1-x.leading_zeros()}
fn b(x:u8)->u32 {u8::BITS-x.leading_zeros()-1}
fn c(x:u8)->u32 {7-x.leading_zeros()}
fn d(x:u8)->u32 {x.ilog2()}
fn main() {
 std::panic::set_hook(Box::new(|_|{}));
 for f in [a,b,c,d] {
   for x in 1u8..=255 {assert_eq!(f(x),d(x));}
   println!("{:?}",std::panic::catch_unwind(||f(0)).ok());
 }
}
```

Save as `probe.rs` in a scratch directory. The panic hook suppresses
expected error messages. Each line prints the return value or `None` on panic.

```sh
clippy-driver --edition=2021 --emit=metadata --error-format=json probe.rs
for mode in yes no; do
  rustc --edition=2021 -C overflow-checks=$mode probe.rs && ./probe
done
```

The existing `manual_bit_width` corpus examples cover the full width
minus the leading-zero count. The matching-width case preserves zero without the
additional one. No `manual_ilog2` entry was present. Claude verdict
`e3649550` (result UUID prefix, 2026-12-27) agreed to skip the general
rewrite. A narrower rule needs proof of primitive dispatch and a nonzero
input. No entries, proposers or counts changed, so no corpus parse,
retrieval, freeze or score-bench updates apply.
