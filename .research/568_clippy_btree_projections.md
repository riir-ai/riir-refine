# Map projections can change Rust trait dispatch
**Status:** Review only. [Plan 564](../.plans/564_clippy_btree_projections.md) claimed in b1b9434b6.

Clippy 0.1.99 (b940084d7e) emitted two `clippy::iter_kv_map` suggestions,
both `MachineApplicable`. Job 368044da on amo applied both JSON byte
ranges in descending order. Replacing the two projection expressions
with `m.keys()` and `m.values()` preserved the item checks but changed
the printed result from `0 0` to `1 2` at both optimization levels.
The standard [BTreeMap API](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html)
returns dedicated iterators. The local trait can observe their types
before consumption. Compilation and equal items alone cannot admit these
edits for automatic repair.

Save as `probe.rs` and repeat with the two replacements as `edited.rs`.

```rust
#![warn(clippy::iter_kv_map)]
use std::collections::{BTreeMap, btree_map::{Keys, Values}};
trait Kind { fn kind(self) -> u8; }
impl<I, F> Kind for std::iter::Map<I, F> { fn kind(self) -> u8 { 0 } }
impl Kind for Keys<'_, i32, i32> { fn kind(self) -> u8 { 1 } }
impl Kind for Values<'_, i32, i32> { fn kind(self) -> u8 { 2 } }
fn main() {
    let m = BTreeMap::from([(2, 8), (1, 9)]);
    let keys = m.iter().map(|(k, _)| k);
    let vals = m.iter().map(|(_, v)| v);
    assert!(keys.clone().eq([&1, &2]));
    assert!(vals.clone().eq([&9, &8]));
    println!("{} {}", keys.kind(), vals.kind());
}
```

```sh
clippy-driver --edition=2024 --emit=metadata --error-format=json probe.rs
for opt in 0 3; do
    for src in probe edited; do
        rustc --edition=2024 -C opt-level="$opt" "$src.rs" -o "$src" && "./$src"
    done
done
```
