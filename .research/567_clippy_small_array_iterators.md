# Small-array rewrites can change trait dispatch
**Status:** Review only. [Plan 563](../.plans/563_clippy_small_array_iterators.md), claim `160f1764`.

Clippy 0.1.99 (b940084d7e) emitted two diagnostics each for
`iter_on_single_items` and `iter_on_empty_collections`. All four
suggestion spans were `MaybeIncorrect`. The [array iterator](https://doc.rust-lang.org/stable/std/array/struct.IntoIter.html),
[Once](https://doc.rust-lang.org/stable/std/iter/struct.Once.html) and
[Empty](https://doc.rust-lang.org/stable/std/iter/struct.Empty.html)
can select distinct implementations of the same local trait.

Save this as `probe.rs`.

```rust
#![warn(clippy::iter_on_single_items, clippy::iter_on_empty_collections)]
trait Kind { fn kind(self) -> u8; }
impl<const N: usize> Kind for std::array::IntoIter<i32, N> { fn kind(self) -> u8 { 1 } }
impl Kind for std::iter::Once<i32> { fn kind(self) -> u8 { 2 } }
impl Kind for std::iter::Empty<i32> { fn kind(self) -> u8 { 3 } }
fn main() {
    let a = [7].into_iter().kind();
    let b = [].into_iter().kind();
    let c = [7].into_iter().sum::<i32>();
    let d: Vec<i32> = [].into_iter().collect();
    println!("{a} {b} {c} {d:?}");
}
```

Run `clippy-driver --edition=2024 --error-format=json probe.rs`.
Apply the four child spans to a copy in descending byte-offset order.
They replace both occurrences of `[7].into_iter()` with `std::iter::once(7)`
and both `[].into_iter()` expressions with `std::iter::empty()`.
Compile each version with `rustc --edition=2024 -Copt-level=0` and again
with `-Copt-level=3`. Execute each binary.

| Build | Original | All four suggested edits |
|---|---|---|
| opt-level 0 | `1 1 7 []` | `2 3 7 []` |
| opt-level 3 | `1 1 7 []` | `2 3 7 []` |

Summing and collecting preserved these fixture results. Both calls to
`kind` changed. Successful compilation cannot establish equivalent
dispatch. Reject both general textual rewrites. No rule was added, so
freeze tables, retrieval gates, corpus counts and benchmarks are unchanged.
