# Clippy manual_contains and slice wrappers
**Status:** Closed. Reject a generic automatic rewrite.

Clippy 0.1.99 (58cf8f9c35 2026-10-13) marked both edits MachineApplicable.
No dedicated manual_contains rule was found in src. This reproduces Clippy's suggestion directly. It does not establish an automatic edit by cargo-refine.

Save as before.rs and run `clippy-driver --edition=2024 before.rs -o before && ./before`.
Apply the two suggested replacements and compile and run again.

```rust
#![warn(clippy::manual_contains)]
struct Bag(Vec<u8>);
impl std::ops::Deref for Bag {
    type Target = [u8];
    fn deref(&self) -> &[u8] { &self.0 }
}
impl Bag {
    #[allow(dead_code)]
    fn contains(&self, x: &u8) -> bool { self.0.iter().filter(|v| *v == x).count() >= 2 }
}
fn main() {
    let plain = [1u8, 2];
    let bag = Bag(plain.to_vec());
    println!("{}", plain.iter().any(|x| *x == 2));
    println!("{}", bag.iter().any(|x| *x == 2));
}
```

| Expressions | Array | Bag |
|---|---|---|
| Original | true | true |
| `plain.contains(&2)` and `bag.contains(&2)` | true | false |
| Keep array edit and use `<[u8]>::contains(&bag, &2)` | true | true |

[Rust method lookup](https://doc.rust-lang.org/reference/expressions/method-call-expr.html) finds the inherent Bag method before the slice method. It requires two matches. Compilation alone misses this change. The qualified call isolates dispatch in this fixture. Reopen only with proof of receiver and comparison semantics.
