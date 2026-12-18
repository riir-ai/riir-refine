# Clippy manual_str_repeat and owned strings
**Status:** Closed. Review only. Method lookup can change the result.

Clippy 0.1.99 (58cf8f9c35) emitted three MachineApplicable suggestions for this
Rust 2024 fixture. Apply only the manual_str_repeat byte spans in descending
order from `clippy-driver --edition=2024 --error-format=json before.rs`.
The overlapping manual_repeat_n suggestions are a separate lint.

```rust
#![warn(clippy::manual_str_repeat)]
use std::iter::repeat;
trait Repeat { fn repeat(self, n: usize) -> String; }
impl Repeat for String { fn repeat(self, _: usize) -> String { "shadow".into() } }
fn main() {
    for n in [0, 1, 3] {
        let mut calls = 0;
        let a = repeat(String::from("ไทย")).take(n).collect::<String>();
        let b = repeat('🦀').take(n).collect::<String>();
        let c = repeat({ calls += 1; "x" }).take(n).collect::<String>();
        println!("{a}|{b}|{c}|{calls}");
    }
}
```

With rustc at opt-level 0 and 3, the first column was empty, ไทย and ไทยไทยไทย.
The replacement `String::from("ไทย").repeat(n)` printed shadow in all three
rows at both levels. The crab and x columns retained their exact strings and
the counter remained one even for zero repetitions. Removing the trait and
using a borrowed string literal preserved all columns in the control.

[Rust receiver lookup](https://doc.rust-lang.org/reference/expressions/method-call-expr.html)
can select a visible trait method on String before dereferencing to str.
Compilation and lint removal therefore cannot certify this edit. This tests
Clippy directly. No cargo-refine misapplication was observed or assumed.
