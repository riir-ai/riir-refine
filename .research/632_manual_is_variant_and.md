# When a predicate rewrite changes dispatch
**Status:** Closed. [Plan 628](../.plans/628_manual_is_variant_and_mining.md), claim `5e4ab00c`. SKIP a separate syntax-only proposer.

Clippy 0.1.99 (b940084d7) suggested two machine-applicable edits for
the following Rust 2024 probe. It left the wrapper expression alone.

```rust
#![warn(clippy::manual_is_variant_and)]
struct W(Option<i32>);
impl std::ops::Deref for W {
    type Target = Option<i32>;
    fn deref(&self) -> &Self::Target { &self.0 }
}
impl W {
    fn is_some_and(self, _: impl FnOnce(i32) -> bool) -> bool { false }
}
fn main() {
    for x in [Some(1), Some(-1), None] {
        let a = x.map(|n| n > 0).unwrap_or_default();
        let b = W(x).map(|n| n > 0) == Some(true);
        let c = x.ok_or(()).map(|n| n > 0) == Ok(true);
        println!("{a} {b} {c}");
    }
}
```

Run `clippy-driver --edition 2024 --error-format=json probe.rs -o before`.
Apply only the spans for `clippy::manual_is_variant_and` in descending
byte order and compile with `rustc --edition 2024`.

| Expression | Replacement | Observed values in input order |
| --- | --- | --- |
| a | `x.is_some_and(\|n\| n > 0)` | true, false, false |
| b | No suggestion | true, false, false |
| c | `x.ok_or(()).is_ok_and(\|n\| n > 0)` | true, false, false |

The original and edited executables agreed on all nine values. As a negative
control, replacing b with `W(x).is_some_and(|n| n > 0)` compiled and returned
false three times. The inherent method won over dereferencing to Option.
The compiler did not propose this unsafe generalization.

Keep the receiver checks in [map_unwrap_or](../src/domains/clippy_lints/proposers/map_unwrap_or.rs).
Its boolean literal path already distinguishes Option and Result. Any future
extension to comparisons or default values must also establish the selected
method and predicate type. No corpus, freeze table or runtime change.
