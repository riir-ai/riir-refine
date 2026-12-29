# Clippy manual_assert can suppress a panic
**Status:** Review only, 29 December 2026 ICT. A scoped macro intercepted a MachineApplicable edit.

[Plan 639](../.plans/639_manual_assert.md) · claim `117366c5` · [pinned fixtures](https://github.com/rust-lang/rust/blob/b940084d7eb6a299eb4bfeb8e34901bc051e7ac4/src/tools/clippy/tests/ui/manual_assert.rs) · [Rust macro scope](https://doc.rust-lang.org/reference/macros-by-example.html#scoping-exporting-and-importing)

On amo, Clippy 0.1.99 at `b940084d7e` (edition 2021) suggested two
MachineApplicable replacements. All three binaries compiled. The probe
observes whether each call panics via `catch_unwind`.

| Function | bad | Original | Edited | Qualified control |
|---|---|---|---|---|
| plain | false | returns | returns | returns |
| plain | true | panics | panics | panics |
| scoped | false | returns | returns | returns |
| scoped | true | panics | returns | panics |

Unqualified macro lookup finds the local `assert!` first. It evaluates
the condition but ignores failure. A compile gate would accept the loss
of the guard. Qualifying the generated calls as `::core::assert!` restores
this fixture. A future proposer must also verify the original panic macro
and the destination binding. This control alone cannot establish general
equivalence. No matching corpus rule or queue entry was found at
`19ba2a2f`. No proposer was added.

## Replay

Save as `probe.rs` in an empty directory and execute the Bash block there.

```rust
fn plain(bad: bool) {
    if bad {
        panic!("invalid");
    }
}

fn scoped(bad: bool) {
    macro_rules! assert {
        ($condition:expr, $($arg:tt)*) => {{ let _ = $condition; }};
    }
    if bad {
        panic!("invalid");
    }
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    for f in [plain, scoped] {
        for bad in [false, true] {
            println!("{}", std::panic::catch_unwind(|| f(bad)).is_err());
        }
    }
}
```

```bash
set -eu
clippy-driver +1.99.0 --edition=2021 -W clippy::manual_assert --error-format=json probe.rs -o orig 2>diag
uv run --offline --no-project --no-cache python - <<'PY'
import json
from pathlib import Path
src = Path('probe.rs').read_bytes()
edits = [s for line in Path('diag').read_text(encoding='utf8').splitlines()
         for d in [json.loads(line)] if (d.get('code') or {}).get('code') == 'clippy::manual_assert'
         for c in d['children'] for s in c['spans'] if s['suggested_replacement']]
assert len(edits) == 2 and all(s['suggestion_applicability']=='MachineApplicable' for s in edits)
for s in sorted(edits, key=lambda s:s['byte_start'], reverse=True):
    src = src[:s['byte_start']] + s['suggested_replacement'].encode() + src[s['byte_end']:]
Path('edited.rs').write_bytes(src)
Path('qualified.rs').write_bytes(src.replace(b'assert!(', b'::core::assert!('))
PY
for case in edited qualified; do
    rustc +1.99.0 --edition=2021 -A unused_macros "$case.rs" -o "$case"
done
for case in orig edited qualified; do "./$case" > "$case.out"; done
paste orig.out edited.out qualified.out
cmp orig.out qualified.out
test "$(paste -sd, orig.out)" = false,true,false,true
test "$(paste -sd, edited.out)" = false,true,false,false
```
