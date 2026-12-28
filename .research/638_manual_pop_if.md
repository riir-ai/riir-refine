# A pop predicate changes trait implementations
**Status:** Screened 28 December 2026 ICT. Keep unrestricted `manual_pop_if` advisory.

[Plan 634](../.plans/634_manual_pop_if.md) · claim `043f1ec7` · [upstream Clippy fixtures](https://github.com/rust-lang/rust/blob/b940084d7e/src/tools/clippy/tests/ui/manual_pop_if.rs)

Clippy 0.1.99 (`b940084d7e`) emitted two `MachineApplicable` suggestions on m3.
Both compiled. The original passes a shared reference to the predicate through
`last().is_some_and(...)`. The replacement passes a mutable reference through
`pop_if`. With distinct trait implementations for those references, the
method call selects a different implementation and leaves the seven in place.

| Input | Direct comparison, before → after | Trait predicate, before → after |
|---|---|---|
| `[]` | `[]` → `[]` | `[]` → `[]` |
| `[7]` | `[]` → `[]` | `[]` → `[7]` |
| `[8]` | `[8]` → `[8]` | `[8]` → `[8]` |

No existing proposer matched this lint under `src/domains`. An automatic
rule would need to preserve the original predicate argument type and prove
equivalent dispatch. No corpus or proposer changes in this screening.

Save as `probe.rs` in a scratch directory.

```rust
trait Allowed {
    fn allowed(self) -> bool;
}
impl Allowed for &i32 {
    fn allowed(self) -> bool { *self == 7 }
}
impl Allowed for &mut i32 {
    fn allowed(self) -> bool { false }
}
fn main() {
    for mut a in [vec![], vec![7], vec![8]] {
        let mut b = a.clone();
        if a.last().is_some_and(|x| *x == 7) {
            a.pop().unwrap();
        }
        if b.last().is_some_and(|x| x.allowed()) {
            b.pop().unwrap();
        }
        println!("{a:?} {b:?}");
    }
}
```

Apply only the two emitted suggestions in descending byte order.

```sh
set -eu
clippy-driver --edition=2021 --error-format=json -W clippy::manual_pop_if probe.rs -o orig 2>diag.jsonl
python3 - <<'PY'
import json, pathlib
src = pathlib.Path('probe.rs').read_bytes()
edits = [s for line in open('diag.jsonl', encoding='utf-8')
         for d in [json.loads(line)] if (d.get('code') or {}).get('code') == 'clippy::manual_pop_if'
         for c in d['children'] for s in c['spans'] if s['suggested_replacement'] is not None]
assert len(edits) == 2
for s in sorted(edits, key=lambda s: -s['byte_start']):
    print(s['suggestion_applicability'], s['suggested_replacement'])
    src = src[:s['byte_start']] + s['suggested_replacement'].encode() + src[s['byte_end']:]
pathlib.Path('edited.rs').write_bytes(src)
PY
rustc --edition=2021 edited.rs -o edit
./orig
./edit
```
