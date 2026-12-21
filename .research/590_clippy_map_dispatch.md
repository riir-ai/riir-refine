# Clippy map rewrites can change dispatch and evaluation order
**Status:** Closed. Plan 584 claim `9c2e1e64`. Keep both transformations review-only.

The local Clippy domain has no standalone proposer for
[flat_map_identity](https://rust-lang.github.io/rust-clippy/rust-1.99.0/index.html#flat_map_identity)
or [unnecessary_map_on_constructor](https://rust-lang.github.io/rust-clippy/rust-1.99.0/index.html#unnecessary_map_on_constructor).
On m3 with Rust 1.99.0, all five edits below carried `MachineApplicable`.
The same two changed outputs and one compile failure occurred at both
optimization levels. This is a correctness check only.

Save as `map.rs`. Run `clippy-driver --edition=2024 --error-format=json map.rs`.
For each child diagnostic with a suggested replacement, substitute only
that byte range in a fresh copy of the original. Compile the original and
all five variants with `rustc --edition=2024 -Copt-level=0` and again
with `-Copt-level=3`. Compare stdout or the first error code.

```rust
#![warn(clippy::flat_map_identity, clippy::unnecessary_map_on_constructor)]
struct Rows(std::array::IntoIter<[u8; 2], 1>);
impl Iterator for Rows {
    type Item = [u8; 2];
    fn next(&mut self) -> Option<Self::Item> {
        self.0.next()
    }
}
impl Rows {
    fn flatten(self) -> std::array::IntoIter<u8, 1> {
        [9].into_iter()
    }
}
fn inc(v: u8) -> u8 {
    v + 1
}
fn main() {
    let a = [[1, 2]].into_iter().flat_map(|x| x).sum::<u8>();
    let b = Rows([[1, 2]].into_iter()).flat_map(|x| x).sum::<u8>();
    let c = Some(3).map(inc);
    let mut n = 0;
    let mut f = |x| {
        n += x;
        n
    };
    let d = Some(f(1)).map(f);
    let mut g: fn(u8) -> u8 = inc;
    let e = Some({
        g = |x| x * 2;
        3
    })
    .map(g);
    println!("{a} {b} {c:?} {d:?} {e:?}");
}
```

| Independent edit | Observed result |
|---|---|
| Original | `3 3 Some(4) Some(2) Some(6)` |
| a · array iterator, flatten | unchanged |
| b · Rows, flatten | second value changed from 3 to 9 |
| c · Some(inc(3)) | unchanged |
| d · Some(f(f(1))) | E0499, overlapping mutable borrows |
| e · move g outside the block | last value changed from Some(6) to Some(4) |

The inherent method wins [method lookup](https://doc.rust-lang.org/reference/expressions/method-call-expr.html)
on Rows. In e the original evaluates the block before reading g. The
suggestion reads the function pointer before the block changes it, following
[Rust operand evaluation order](https://doc.rust-lang.org/reference/expressions.html#evaluation-order-of-operands).
A compile gate alone would miss b and e. Reconsider only with proof of
method resolution and unchanged callable evaluation and borrows.
No rule, corpus count or performance pin changed.
