# An ok_or edit can select a wrapper method
**Status:** Closed. [Plan 627](../.plans/627_manual_ok_or_mining.md), claim `9e27c2e8`. Review only.

The [upstream cases](https://chromium.googlesource.com/external/github.com/rust-lang/rust/+/063fdc0aa1a715dad4145935d1a28225858fd064/src/tools/clippy/tests/ui/manual_ok_or.rs) cover the direct conversion. This replay tests a receiver with a competing method.

```rust
#![warn(clippy::manual_ok_or)]
struct W(Option<i32>);
impl std::ops::Deref for W {
    type Target = Option<i32>;
    fn deref(&self) -> &Self::Target { &self.0 }
}
impl W {
    fn ok_or(&self, _: i32) -> Result<i32,i32> { Ok(99) }
}
fn err() -> i32 { print!("e "); 4 }
fn main() {
    for x in [Some(3), None] {
        println!("{:?}", x.map_or(Err(err()), Ok));
        println!("{:?}", W(x).map_or(Err(err()), |v| Ok(v)));
    }
}
```

On m3, Clippy 0.1.99 (b940084d7e, edition 2024) marked both edits
`MachineApplicable`. Replay only the two `clippy::manual_ok_or` JSON spans
from `clippy-driver --edition=2024 --error-format=json before.rs`.
Ignore the overlapping redundant closure suggestion. Compile both versions
with rustc in edition 2024, with and without `-O`. Both profiles agreed.

| Suggested expression | Some(3) before → after | None before → after |
|---|---|---|
| `x.ok_or(err())` | Ok(3) → Ok(3) | Err(4) → Err(4) |
| `W(x).ok_or(err())` | Ok(3) → Ok(99) | Err(4) → Ok(99) |

Every expression printed one eager `e` in both versions. The wrapper
dereferences to a copyable Option for `map_or`, but its inherent `ok_or`
wins after the edit. Compilation and evaluation counts both miss the error.

Claude #OwnerGate `d35d82a1-b98e-4eb9-b750-0886a526922f` returned SKIP.
Keep automatic edits disabled unless method resolution proves the intended
Option methods on both sides. No production rule changed.
