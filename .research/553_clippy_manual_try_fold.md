# Clippy manual_try_fold and iterator state
**Status:** Review only under [Plan 553](../.plans/553_clippy_manual_try_fold.md).

A [try_fold](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.try_fold) stops on failure. The original fold continues pulling items after the accumulator becomes None. A caller retaining the iterator can observe that difference.

Save as before.rs and run `clippy-driver --edition=2024 before.rs -o before && ./before`. Clippy 0.1.99 (58cf8f9c35) reported HasPlaceholders. Complete the suggestion by replacing the expression after `it.by_ref().` with `try_fold(0u8, |acc, x| acc.checked_add(x))` and repeat.

```rust
#![warn(clippy::manual_try_fold)]
fn main() {
    for values in [[1u8, 2, 3], [255, 1, 3]] {
        let mut it = values.into_iter();
        let sum = it.by_ref().fold(Some(0u8), |acc, x| acc.and_then(|a| a.checked_add(x)));
        println!("{sum:?} {:?}", it.next());
    }
}
```

| Input | Original sum and next | Edited sum and next |
|---|---|---|
| 1, 2, 3 | Some(6) None | Some(6) None |
| 255, 1, 3 | None None | None Some(3) |

The overflow leaves 3 available only after the edit. Reject a generic automatic rewrite even when both sums match. A narrower rule would need proof that skipping the remaining pulls has no observable effect.
