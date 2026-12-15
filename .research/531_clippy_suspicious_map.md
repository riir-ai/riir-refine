# Batch 535 — Clippy map before count
**Status:** Closed. Leave `suspicious_map` to Clippy. No automatic edit.

[Plan 531](../.plans/531_clippy_suspicious_map.md) reserved this review in `53dba0a99`. The tracked Rust and TOML search for `suspicious_map`, `map_count`, `map_then_count` and `map_before_count` returned no matches. Both independent reviewers rejected unconditional removal.

## Evidence

The [pinned lint](https://github.com/rust-lang/rust-clippy/blob/3908db84fa183f43713298ae61603ddaca755559/clippy_lints/src/methods/suspicious_map.rs#L11-L35) examines non-unit closures, including local bindings. It returns early for known mutations of captured variables. The absence of such a mutation does not establish that evaluation is redundant.

Clippy 0.1.99 (`b940084d7e`) emitted `clippy::suspicious_map` at lines 5 and 9 of the [upstream fixture](https://github.com/rust-lang/rust-clippy/blob/3908db84fa183f43713298ae61603ddaca755559/tests/ui/suspicious_map.rs). No negative example triggered. Neither diagnostic supplied a replacement in any primary or child span.

The same driver flagged three of the four mapped expressions below. Both debug and optimized executions passed the assertions. The panic hook printed the expected division error before `catch_unwind` returned.

```rust
#![warn(clippy::suspicious_map)]
use std::cell::Cell;
fn main() {
    let hits = Cell::new(0);
    let count = (0..3).map(|x| { hits.set(hits.get() + 1); x }).count();
    assert_eq!((count, hits.get()), (3, 3));
    hits.set(0);
    let bare = (0..3).count();
    assert_eq!((bare, hits.get()), (3, 0));
    let mut n = 0;
    let observed = (0..3).map(|x| { n += x; x }).count();
    assert_eq!((observed, n), (3, 3));
    let result = std::panic::catch_unwind(|| (0..3).map(|x| 12 / (x - 1)).count());
    assert!(result.is_err());
    let direct = (0..3).map(|x| x * 2).count();
    assert_eq!(direct, bare);
}
```

Save the block as `controls.rs`. Run `clippy-driver --edition 2024 --emit metadata --error-format=json controls.rs`, then compile and execute with `rustc --edition 2024` both with and without `-O`. Expect warnings on lines 5, 13 and 15. Explicit mutation on line 11 suppresses the warning. The other two effects survive the lint's filters, so a successful re-lint after removing the closure would conceal behavior changes. Substituting a filter also requires knowing the intended cardinality. No corpus, freeze, retrieval or runtime inputs changed.
