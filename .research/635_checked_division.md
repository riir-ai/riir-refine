# Checked division can evaluate a skipped numerator

[Plan 631](../.plans/631_checked_division.md) screened Clippy 0.1.99
(`b940084d7e`, Rust 2024). Keep `manual_checked_ops` advisory. Plan 156
covered arithmetic diagnostics. This probe checks rewrite equivalence.

Clippy warned on both unsigned functions and supplied help without a
replacement. The pure unsigned forms agreed on all 65,536 pairs in
0..=255. At divisor zero the guarded and eager forms both returned 42
but left the cell at 6 and 9 respectively. A rule that checks only the
returned value misses the write.

Clippy left the signed control alone. With overflow checks disabled,
10 / 2 returned 5 in both forms and a zero divisor gave the fallback.
MIN / −1 still panicked in the original and gave 42 after rewriting.
See the [overflow rules](https://doc.rust-lang.org/reference/expressions/operator-expr.html#overflow)
and [checked_div](https://doc.rust-lang.org/std/primitive.i32.html#method.checked_div).

Run `clippy-driver --edition=2024 -C overflow-checks=off probe.rs -o probe && ./probe`.
The checked expressions are candidate rewrites supplied by the probe.

```rust
#![warn(clippy::manual_checked_ops)]
use std::{cell::Cell, panic::catch_unwind};
fn signed(a:i32,b:i32)->i32 { if b!=0 {a/b} else {42} }
fn unsigned(a:u32,b:u32)->u32 { if b==0 {42} else {a/b} }
fn effect(c:&Cell<u32>,b:u32)->u32 { if b!=0 {c.replace(9)/b} else {42} }
fn main(){
 std::panic::set_hook(Box::new(|_|{}));
 for (a,b) in [(10,2),(10,0),(i32::MIN,-1)] {
 println!("{:?} {:?}",catch_unwind(||signed(a,b)),a.checked_div(b).unwrap_or(42));
 }
 for a in 0..=255u32 {for b in 0..=255u32 {assert_eq!(unsigned(a,b),a.checked_div(b).unwrap_or(42));}}
 let c=Cell::new(6);
 println!("{} {}",effect(&c,0),c.get());
 println!("{} {}",c.replace(9).checked_div(0).unwrap_or(42),c.get());
}
```

Reconsider automation only with proof that the operands are stable,
the numerator can be evaluated unconditionally and signed overflow is
excluded. No corpus or freeze-table changes.
