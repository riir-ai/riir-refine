# A local std module can intercept a boolean reset
**Status:** Screened 29 December 2026 ICT. Keep unrestricted `manual_take` review-only.

[Plan 636](../.plans/636_manual_take.md) · claim `809aaa699` · [Clippy fixtures](https://github.com/rust-lang/rust/blob/b940084d7e/src/tools/clippy/tests/ui/manual_take.rs)

Clippy 0.1.99 (`b940084d7e`, edition 2021, m3) suggested three
`MachineApplicable` edits. Both binaries compiled. The table shows
(return value, final flag) for an initially true flag.

| Expression | Original | Suggested | Absolute path control |
|---|---|---|---|
| Ordinary reset | (true, false) | (true, false) | (true, false) |
| Negated result | (false, false) | (false, false) | (false, false) |
| Reset inside shadow | (true, false) | (false, true) | (true, false) |

All initially false cases agreed. The indexed expression received no
suggestion. Its mutable index counter stayed at zero for false and one
for true. An unconditional mutable borrow would break that distinction.

The generated relative path resolves to the local function in `shadow`.
Using `::std::mem::take` restored byte-identical output on this fixture.
A future rule should restrict destinations to simple boolean locals, respect
the 1.40 MSRV and verify the library path in the target crate. The existing
`mem_replace_with_default` corpus entry matches a different input. No
proposer or corpus changes.

Save as `probe.rs` in an empty scratch directory.

```rust
use std::ops::{Index, IndexMut};
struct Slot(bool, usize);
impl Index<usize> for Slot {
    type Output = bool;
    fn index(&self, _: usize) -> &bool { &self.0 }
}
impl IndexMut<usize> for Slot {
    fn index_mut(&mut self, _: usize) -> &mut bool {
        self.1 += 1;
        &mut self.0
    }
}
fn main() {
    for initial in [false, true] {
        println!("shadow {:?}", shadow::check(initial));
        let mut x = initial;
        let mut y = initial;
        let mut s = Slot(initial, 0);
        let a = if x { x = false; true } else { false };
        let b = if y { y = false; false } else { true };
        let c = if s[0] { s[0] = false; true } else { false };
        println!("{initial} {a} {x} {b} {y} {c} {} {}", s.0, s.1);
    }
}
mod shadow {
    mod std {
        pub mod mem {
            pub fn take(_: &mut bool) -> bool { false }
        }
    }
    pub fn check(mut x: bool) -> (bool, bool) {
        let a = if x { x = false; true } else { false };
        (a, x)
    }
}
```

Apply exactly the emitted suggestions and check both controls.

```sh
set -eu
clippy-driver --edition=2021 --error-format=json -W clippy::manual_take probe.rs -o orig 2>diag.jsonl
python3 - <<'PY'
import json, pathlib
src = pathlib.Path('probe.rs').read_bytes()
edits = [s for line in open('diag.jsonl', encoding='utf-8')
         for d in [json.loads(line)] if (d.get('code') or {}).get('code') == 'clippy::manual_take'
         for c in d['children'] for s in c['spans'] if s['suggested_replacement'] is not None]
assert len(edits) == 3 and all(e['suggestion_applicability'] == 'MachineApplicable' for e in edits)
for s in sorted(edits, key=lambda s: -s['byte_start']):
    print(s['suggestion_applicability'], s['suggested_replacement'])
    src = src[:s['byte_start']] + s['suggested_replacement'].encode() + src[s['byte_end']:]
pathlib.Path('after.rs').write_bytes(src)
PY
rustc --edition=2021 after.rs -o edited
./orig
./edited
sed 's/std::mem::take/::std::mem::take/g' after.rs > absolute.rs
rustc --edition=2021 absolute.rs -o absolute
./orig > expected
./edited > actual
./absolute > control
cmp expected control
sed 's/^shadow (true, false)$/shadow (false, true)/' expected > predicted
cmp predicted actual
if cmp -s expected actual; then exit 1; fi
```
