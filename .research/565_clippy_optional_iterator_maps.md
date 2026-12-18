# Iterator map simplifications can drop a retained suffix
**Status:** Review only. [Plan 562](../.plans/562_clippy_optional_iterator_maps.md), claim `892a6be6`.

Clippy 0.1.99 (b940084d7e), edition 2024, issued three
`unnecessary_find_map` and two `unnecessary_filter_map` diagnostics
across the two source fixtures. None contained a replacement span.
The transformations below are manual interpretations of the advice.

## A changed lifetime without a changed return value

```rust
#![warn(clippy::unnecessary_find_map)]
use std::rc::Rc;

fn main() {
    let owner = Rc::new(7);
    let mut it = vec![owner.clone(), owner.clone()].into_iter();
    let first = it.find_map(|x| Some(*x));
    println!("{first:?} owners={}", Rc::strong_count(&owner));
}
```

| Expression | Returned | Owners at next statement |
|---|---|---:|
| `it.find_map(\|x\| Some(*x))` | Some(7) | 2 |
| `it.map(\|x\| *x).next()` | Some(7) | 1 |
| `it.by_ref().map(\|x\| *x).next()` | Some(7) | 2 |

[Iterator::find_map](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.find_map)
borrows the receiver mutably. [Iterator::map](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.map)
takes its receiver by value. Moving the vector iterator into a temporary
drops the unconsumed second handle at the semicolon. The borrowed
control keeps it alive. The program never uses the iterator again, so
the borrow checker accepts the move. A check of the return value alone
misses this difference.

## Dispatch control

```rust
#![warn(clippy::unnecessary_find_map, clippy::unnecessary_filter_map)]
struct Cursor(std::ops::Range<i32>);
impl Iterator for Cursor {
    type Item = i32;
    fn next(&mut self) -> Option<i32> { self.0.next() }
}
impl Cursor {
    fn map(self, _: impl FnMut(i32) -> i32) -> std::ops::Range<i32> { 90..93 }
}
fn main() {
    let a = (1..4).find_map(|x| Some(x + 1));
    let b: Vec<_> = (1..4).filter_map(|x| Some(x + 1)).collect();
    let c = Cursor(1..4).find_map(|x| Some(x + 1));
    let d: Vec<_> = Cursor(1..4).filter_map(|x| Some(x + 1)).collect();
    println!("{a:?} {b:?} {c:?} {d:?}");
}
```

Replace each `find_map(|x| Some(x + 1))` with `map(|x| x + 1).next()`
and each `filter_map(|x| Some(x + 1))` with `map(|x| x + 1)`.
Both range controls retained `Some(2)` and `[2, 3, 4]`. The custom
receiver selected its inherent method and changed those values to
`Some(90)` and `[90, 91, 92]`. This extends the
[filter_map control](548_clippy_filter_map.md) to the map target.

## Reproduction and decision

Run `clippy-driver --edition=2024 --error-format=json FILE.rs` on both
originals. Inspect the named diagnostics and their child spans. Compile
and execute all five variants at `rustc --edition=2024 -Copt-level=0`
and again at `-Copt-level=3`. Both builds gave the same results.
Reject an automatic textual proposer. The borrowed control is evidence
for this fixture only. A general repair must also prove method identity.
No entry, retrieval, count or benchmark changes.
