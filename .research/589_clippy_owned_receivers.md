# Owned receiver edits can change dispatch and clone order
**Status:** Closed. Plan 583 claim `7aece40d`. Keep both candidates review-only.

No dedicated proposer was found under `src/domains/clippy_lints`.
[implicit_clone](https://rust-lang.github.io/rust-clippy/rust-1.99.0/index.html#implicit_clone)
suggests a clearer spelling. [unnecessary_to_owned](https://rust-lang.github.io/rust-clippy/rust-1.99.0/index.html#unnecessary_to_owned)
can change eager allocation to lazy iteration. Compiling the replacement
did not establish equivalence for either candidate.

Save as `owned.rs` and run `clippy-driver --edition=2024 --error-format=json owned.rs`.
Apply each suggested byte span independently to the original. Build and run
each with `rustc --edition=2024 owned.rs` and again with `-O`.
Rust 1.99.0 (b940084d7) on m3 produced the same results at both optimization levels.

```rust
#![warn(clippy::implicit_clone, clippy::unnecessary_to_owned)]
#[derive(Debug)]
struct Item(u32);
impl Clone for Item {
    fn clone(&self) -> Self {
        print!("C");
        Self(self.0)
    }
}
impl Item {
    fn clone(&self) -> Self {
        Self(self.0 + 10)
    }
}
fn main() {
    let s = String::from("abc");
    let a = s.to_owned();
    let i = Item(4);
    let b = i.to_owned();
    let v = [Item(1), Item(2)];
    for x in v.to_vec() {
        print!("{}", x.0);
    }
    println!(" {} {} {}", a, b.0, s);
}
```

| Single change | Applicability | stdout |
|---|---|---|
| Original | — | `CCC12 abc 4 abc` |
| `s.clone()` | MachineApplicable | `CCC12 abc 4 abc` |
| `i.clone()` | MachineApplicable | `CC12 abc 14 abc` |
| `v.iter().cloned()` | MaybeIncorrect | `CC1C2 abc 4 abc` |

The inherent method wins dot dispatch. The original uses the blanket
ToOwned implementation backed by Clone. Each trait clone prints C and
preserves the value. Lazy iteration interleaves these effects with the
loop body. Reopen only for a rule that proves method identity and preserves
effect order. No production rule, corpus pin or benchmark changed.
