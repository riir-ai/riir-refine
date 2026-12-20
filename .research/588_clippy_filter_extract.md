# Filtering retains wrappers that flattening removes
**Status:** Closed. Both suggestions require review. Plan 582 claim `85b8a8c9`.

The [Option lint](https://rust-lang.github.io/rust-clippy/master/index.html#iter_filter_is_some)
and [Result lint](https://rust-lang.github.io/rust-clippy/master/index.html#iter_filter_is_ok)
warn about a change to the item type. Neither lint has a named proposer in
the local Clippy domain. Rust 1.99.0 (b940084d7) marked both replacements
`HasPlaceholders`. A successful build can hide a different trait implementation.

```rust
#![warn(clippy::iter_filter_is_some, clippy::iter_filter_is_ok)]
trait Mark { fn mark(self) -> i32; }
impl Mark for i32 { fn mark(self) -> i32 { self + 100 } }
impl Mark for Option<i32> { fn mark(self) -> i32 { self.unwrap() } }
impl Mark for Result<i32,i32> { fn mark(self) -> i32 { self.unwrap() } }
fn main() {
    let a = [Some(1),None,Some(3)].into_iter().filter(Option::is_some)
        .collect::<Vec<_>>().into_iter().map(Mark::mark).sum::<i32>();
    let b = [Ok(1),Err(2),Ok(3)].into_iter().filter(Result::is_ok)
        .collect::<Vec<_>>().into_iter().map(Mark::mark).sum::<i32>();
    println!("{a:?} {b:?}");
}
```

Run `clippy-driver --edition=2021 --emit=metadata --error-format=json trial.rs`.
Apply the two suggested byte ranges from last to first, replacing each filter
with `flatten()`. Run both versions with `rustc --edition=2021 -Copt-level=0`
and again at level 3. Both profiles gave these results.

| Consumer after filter | Original | Suggested |
|---|---|---|
| count only | 2 and 2 | 2 and 2 |
| inferred vector | [Some(1), Some(3)] and [Ok(1), Ok(3)] | [1, 3] twice |
| vectors explicitly typed with wrappers | same wrapped values | E0308 |
| inferred vector followed by Mark, above | 4 and 4 | 204 and 204 |

A direct map with unwrap instead triggered separate option_filter_map and
result_filter_map diagnostics on nested wrappers. Exclude those from this
pair. Reopen only for a consumer-specific transformation that proves the
downstream item type and method selection are preserved. No rule or pin changed.
