# Clippy manual_inspect can redirect method dispatch
**Status:** Closed. Keep the generic edit review-only.

Clippy 0.1.99 (b940084d7e 2026-09-28), edition 2024, proposed three MachineApplicable edits in both configurations. I applied the emitted JSON byte ranges in descending order, compiled both versions and compared stdout.

## Reproduction

Save as probe.rs and compile with `clippy-driver --edition=2024 probe.rs`. Repeat with `--cfg shadow`. For the edited pair use the same commands after replacing the map expression with the inspect expression below.

```rust
#![warn(clippy::manual_inspect)]
struct Items(std::ops::Range<u8>);
impl Iterator for Items {
    type Item = u8;
    fn next(&mut self) -> Option<u8> { self.0.next() }
}
#[cfg(shadow)]
impl Items {
    fn inspect<F: FnMut(&u8)>(self, f: F) -> std::iter::Inspect<Self, F> {
        println!("inherent");
        Iterator::inspect(self, f)
    }
}
fn main() {
    let values: Vec<_> = Items(1..3).map(|x| {
        println!("{}", x);
        x
    }).collect();
    println!("{:?}", values);
}

```

```rust
Items(1..3).inspect(|&x| {
    println!("{}", x);
})
```

Both originals and the edited control printed 1, 2 and [1, 2] on separate lines. Only the edited shadow build printed an extra first line, `inherent`. The returned vector alone would miss the change.

The [Rust Reference](https://doc.rust-lang.org/reference/expressions/method-call-expr.html) explains why the inherent method wins for this receiver. Require evidence of the destination method identity before considering automatic application. This test covers dispatch only.
