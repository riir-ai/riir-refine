# A custom max_value can change an overflow result
**Status:** Closed. [Plan 620](../.plans/620_manual_saturating_arithmetic_mining.md), claim `d801147b`. Review only.

Clippy 0.1.99 (`b940084d7e`, m3, edition 2021) marked the replacement
`x.saturating_add(y)` as `MachineApplicable` for this function. The original
prints 42. Applying the suggestion prints 255. The two results held with
`-C overflow-checks=yes` and `no`. Both versions compiled.

```rust
struct Foo;
impl Foo { fn max_value() -> u8 { 42 } }
fn f(x: u8, y: u8) -> u8 {
    x.checked_add(y).unwrap_or(Foo::max_value())
}
fn main() { println!("{}", f(255, 1)); }
```

Run `clippy-driver --edition=2021 --error-format=json min.rs -o min` and
inspect the help span for `clippy::manual_saturating_arithmetic`. Run
`./min`, apply just that span and repeat. The [upstream lint description](https://codebrowser.dev/rust/rust/src/tools/clippy/clippy_lints/src/methods/mod.rs.html)
describes integer bounds. A user function with the same name can return
any value. A compilation check alone misses the difference.

For each row below, enumerate all 65,536 ordered byte pairs, casting each
operand to the indicated type. Compare `x.checked_OP(y).unwrap_or(fallback)`
with `x.saturating_OP(y)`. Counts were identical under both overflow settings.

| Type | Operation | Fallback | Differences | Suggested |
| --- | --- | --- | ---: | --- |
| u8 | add | u8::MAX | 0 | yes |
| u8 | sub | 0 | 0 | yes |
| u8 | mul | u8::MAX | 0 | yes |
| i8 | add | i8::MAX | 8,256 | no |
| i8 | sub | i8::MIN | 8,256 | no |
| i8 | mul | i8::MAX | 31,224 | no |
| u8 | mul | 0 | 63,568 | no |

Clippy also left a custom associated constant and an inline counter increment
alone. The counter ran once even for 1 + 1 because `unwrap_or` evaluates its
argument eagerly. Reconsider a bounded rule only with proof of primitive
unsigned operations and a side-effect-free fallback equal to the correct
bound. No corpus entry, count change, retrieval or performance gate applies.
