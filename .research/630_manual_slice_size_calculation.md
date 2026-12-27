# A slice size edit can bypass a trait method
**Status:** Closed. [Plan 626](../.plans/626_manual_slice_size_calculation_mining.md), claim `36dfb79e`. Keep automatic application disabled for unresolved method calls.

Clippy 0.1.99 (b940084d7, edition 2024) marked the replacement
`std::mem::size_of_val(*s)` as `MachineApplicable`. The original printed
28 and the replacement printed 12. Both compiled on m3.

```rust
#![warn(clippy::manual_slice_size_calculation)]
trait Count { fn len(self) -> usize; }
impl Count for &&[u32] { fn len(self) -> usize { 7 } }
fn bytes(s: &&[u32]) -> usize { s.len() * std::mem::size_of::<u32>() }
fn main() { println!("{}", bytes(&&[1,2,3][..])); }
```

Run `clippy-driver --edition=2024 --error-format=json probe.rs -o before`,
then apply the suggested span, compile to `after` and run both binaries.
[Method lookup](https://doc.rust-lang.org/reference/expressions/method-call-expr.html)
finds the trait on the exact receiver before reaching the slice. The edit
uses the [size of the referent](https://doc.rust-lang.org/std/mem/fn.size_of_val.html)
and skips that call.

In a separate program without the trait, six machine-applicable edits
preserved the results for a three-element u32 slice in both operand orders,
a double reference, a mutable slice, a generic slice and a const function.
The generic call also preserved zero for three unit values. Clippy left
the fixed array and mismatched u16 multiplier alone.

No existing proposer surfaced in the tracked Rust sources. Require evidence
that the selected method is the inherent slice length before admitting a
rule. A successful compile alone misses this change.
