# Clippy iterator receiver resolution
**Status:** Review only. Both automatic edits changed behavior in compiling programs.

[Plan 580](../.plans/580_clippy_iterator_receivers.md) was claimed in `9514c3c5`.
At `330d8c1c`, the corpus already mentions these diagnostics as co-firing
with other lints. Neither has a dedicated automatic proposer. The existing
`iter_nth_zero` and `iter_skip_next` rules have different input expressions.

## Decision

Keep both suggestions out of automatic fixes. With the same receiver types and
inputs as the controls, method lookup can select a local trait. The
[Rust method lookup order](https://doc.rust-lang.org/reference/expressions/method-call-expr.html)
places an owned vector before its borrowed form and an array reference before
the unsized slice reference. Here the former selects the consuming trait
`len` and the latter selects the array trait `get`. A future proposer needs
evidence that the replacement resolves to the intended library method.

## Replay

Save the fixture as `before.rs`. Run
`clippy-driver +1.99.0 --edition 2024 --error-format=json before.rs`.
Clippy 0.1.99 (`b940084d7e`) reported two MachineApplicable spans per lint.
Apply the replacement spans in descending byte order, separately and together.
For each variant including the original, compile with
`rustc +1.99.0 --edition 2024 -Copt-level=0 before.rs`, run it, and repeat
with `-Copt-level=3`. Both levels produced the same results. The plain
control always returned the original pair for each index.

| Applied edits | Shadowed, index 1 | Shadowed, index 3 |
|---|---|---|
| Original | (3, Some(4)) | (3, None) |
| iter_count | (99, Some(4)) | (99, None) |
| iter_nth | (3, Some(2)) | (3, Some(2)) |
| Both | (99, Some(2)) | (99, Some(2)) |

```rust
#![warn(clippy::iter_count, clippy::iter_nth)]
fn plain(a: [u8; 3], i: usize) -> (usize, Option<u8>) {
    (ordinary(a.to_vec()), a.iter().nth(i).copied())
}
fn shadow(a: [u8; 3], i: usize) -> (usize, Option<u8>) {
    trait Local {
        fn get(&self, i: usize) -> Option<&u8>;
    }
    impl Local for [u8; 3] {
        fn get(&self, _: usize) -> Option<&u8> {
            self.first()
        }
    }
    (count(a.to_vec()), a.iter().nth(i).copied())
}
fn main() {
    for i in [1, 3] {
        println!("{:?} {:?}", plain([2, 4, 6], i), shadow([2, 4, 6], i));
    }
}
fn count(v: Vec<u8>) -> usize {
    trait Local {
        fn len(self) -> usize;
    }
    impl Local for Vec<u8> {
        fn len(self) -> usize {
            99
        }
    }
    v.iter().count()
}
fn ordinary(v: Vec<u8>) -> usize {
    v.iter().count()
}
```
