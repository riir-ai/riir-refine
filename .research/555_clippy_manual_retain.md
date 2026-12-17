# Clippy manual_retain and collection state
**Status:** Closed. Keep generic rewrites review-only.

Clippy 0.1.99 (58cf8f9c35 2026-10-13) marked each edit MachineApplicable.
I applied the emitted JSON byte range and replacement to each original source,
then compiled and ran both forms with clippy-driver --edition=2024.
No dedicated manual_retain entry appeared in the riir-refine source search.

## Reproduction

```rust
#![warn(clippy::manual_retain)]
use std::collections::HashSet;
use std::hash::{BuildHasher, DefaultHasher};
#[derive(Default)]
struct Tagged(u8);
impl BuildHasher for Tagged {
    type Hasher = DefaultHasher;
    fn build_hasher(&self) -> DefaultHasher { DefaultHasher::new() }
}
fn main() {
    let mut v = HashSet::with_hasher(Tagged(7));
    v.extend(0u32..256);
    v = v.into_iter().filter(|&n| n < 1).collect();
    assert_eq!(v.len(), 1);
    assert!(v.contains(&0));
    println!("{}", v.hasher().0);
}
```

The original prints 0. Replacing the assignment with `v.retain(|&n| n < 1);`
prints 7. Both membership assertions pass. The tag makes the builder state
observable without changing the hashing algorithm. Collection builds a new
set with the default builder, while retention keeps the supplied builder.
See the [HashSet API](https://doc.rust-lang.org/std/collections/struct.HashSet.html)
for FromIterator, retain and hasher.

## Controls

For each limit in [1, 255], collect 0..256 into a fresh collection of u32,
then compare `v = v.into_iter().filter(|&n| n < limit).collect();`
with `v.retain(|&n| n < limit);`. Vec preserved exact sequence and capacity
256 in both cases. Standard HashSet preserved membership. At limit 1 its
reported capacity changed from 3 to 426 in the observed pair. At 255 both
reported 448. Capacity is sample-specific and unsuitable as a golden value.

The builder tag alone rules out unconditional admission. A Vec-specific
proposal would need independent evidence for drop behavior and predicates.
No performance claim or automatic rule follows from these controls.
