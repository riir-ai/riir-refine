# Clippy manual_swap can call a local function
**Status:** Screened 29 December 2026 ICT. Keep unrestricted `manual_swap` review-only.

[Plan 637](../.plans/637_manual_swap.md) · claim `8be874db` · [upstream fixtures](https://github.com/rust-lang/rust/blob/b940084d7eb6a299eb4bfeb8e34901bc051e7ac4/src/tools/clippy/tests/ui/swap.rs) · [receiver checks](https://github.com/rust-lang/rust/blob/b940084d7eb6a299eb4bfeb8e34901bc051e7ac4/src/tools/clippy/clippy_lints/src/swap.rs#L108-L143)

On amo, Clippy 0.1.99 (`b940084d7e`, edition 2021) emitted three
`MachineApplicable` replacements. All four binaries compiled. Each pair
started at 1, 2. The table gives the resulting order.

| Case | Original | Clippy edits | Absolute path control | Clippy edits plus forced indexer call |
|---|---|---|---|---|
| Copy locals | 2, 1 | 2, 1 | 2, 1 | 2, 1 |
| Copy locals under scoped std | 2, 1 | 2, 2 | 2, 1 | 2, 2 |
| Custom IndexMut receiver | 2, 1 | 2, 1 (unchanged source) | 2, 1 | 2, 2 |
| Array | 2, 1 | 2, 1 | 2, 1 | 2, 1 |

The relative `std::mem::swap` picked the local function. A compile gate
would accept the lost value. Qualifying it as `::std::mem::swap` restored
byte-identical output here. Clippy limited indexed method suggestions to
slices, arrays, Vec and VecDeque. The forced call demonstrates why extending
that matcher to arbitrary indexers is unsafe. It is a separate control.

The independent m3 replay used a function-local `mod std` with a no-op
`mem::swap` on the same compiler and edition. Its three MachineApplicable
edits preserved the plain locals and array. The shadowed pair stayed
`(1, 2)` instead of becoming `(2, 1)`. Absolute qualification restored
all three results. The two different wrong pairs reflect the different
local functions. See m3 report `01a2bf8e-6a6b-7913-ad8d-4629d40aa267`.

No existing manual_swap rule was found in the corpus or queue at
`f63290b3`. Leave the proposer and corpus unchanged. A narrower candidate
would need proven standard-library resolution and distinct plain mutable
locals. Retain the receiver restriction and verify evaluation order before
considering any indexed extension.

## Replay

Save the first block as `probe.rs` and run the second with Bash in an empty directory.

```rust
use std::ops::{Index, IndexMut};

struct Slots([u8; 2]);
impl Index<usize> for Slots {
    type Output = u8;
    fn index(&self, i: usize) -> &u8 { &self.0[i] }
}
impl IndexMut<usize> for Slots {
    fn index_mut(&mut self, i: usize) -> &mut u8 { &mut self.0[i] }
}
impl Slots {
    fn swap(&mut self, i: usize, j: usize) { self.0[i] = self.0[j]; }
}
mod shadow {
    mod std {
        pub mod mem {
            pub fn swap(a: &mut u8, b: &mut u8) { *a = *b; }
        }
    }
    pub fn run(mut a: u8, mut b: u8) -> (u8, u8) {
        let tmp = a;
        a = b;
        b = tmp;
        (a, b)
    }
}
fn main() {
    let (mut a, mut b) = (1u8, 2u8);
    let tmp = a;
    a = b;
    b = tmp;
    let mut s = Slots([1, 2]);
    let tmp = s[0];
    s[0] = s[1];
    s[1] = tmp;
    let mut v = [1u8, 2];
    let tmp = v[0];
    v[0] = v[1];
    v[1] = tmp;
    println!("{:?} {:?} {:?} {:?}", (a,b), shadow::run(1,2), s.0, v);
}
```

```bash
set -eu
clippy-driver +1.99.0 --edition=2021 --error-format=json -W clippy::manual_swap probe.rs -o orig 2>diag.jsonl
uv run --no-project --offline python - <<'PY'
import json
from pathlib import Path
src = Path("probe.rs").read_bytes()
edits = [s for line in Path("diag.jsonl").read_text(encoding="utf8").splitlines()
         for d in [json.loads(line)] if (d.get("code") or {}).get("code") == "clippy::manual_swap"
         for c in d["children"] for s in c["spans"] if s["suggested_replacement"]]
assert [s["line_start"] for s in edits] == [21, 29, 37]
assert all(s["suggestion_applicability"] == "MachineApplicable" for s in edits)
for s in sorted(edits, key=lambda s: s["byte_start"], reverse=True):
    src = src[:s["byte_start"]] + s["suggested_replacement"].encode() + src[s["byte_end"]:]
Path("edited.rs").write_bytes(src)
Path("absolute.rs").write_bytes(src.replace(b"std::mem::swap", b"::std::mem::swap"))
Path("forced.rs").write_bytes(src.replace(b"let tmp = s[0];\n    s[0] = s[1];\n    s[1] = tmp;", b"s.swap(0, 1);"))
PY
./orig > orig.txt
for case in edited absolute forced; do
    rustc +1.99.0 --edition=2021 -A dead_code "$case.rs" -o "$case"
    "./$case" > "$case.txt"
done
cat orig.txt edited.txt absolute.txt forced.txt
cmp orig.txt absolute.txt
test "$(cat edited.txt)" = '(2, 1) (2, 2) [2, 1] [2, 1]'
test "$(cat forced.txt)" = '(2, 1) (2, 2) [2, 2] [2, 1]'
```
