# Absolute difference can change overflow and operand reads
**Status:** Closed. [Plan 621](../.plans/621_manual_abs_diff_mining.md), claim `372b8a1a`. Review only.

The [upstream lint](https://fuchsia.googlesource.com/third_party/rust/%2B/refs/heads/upstream/stable/src/tools/clippy/clippy_lints/src/manual_abs_diff.rs)
recognizes a conditional subtraction. On m3, Clippy 0.1.99 (`b940084d7e`)
offered three `MachineApplicable` spans in the probe below. It skipped
`raw` and `calls`. Only the highlighted expressions changed.

| Function | Replacement | Original | Edited |
|---|---|---|---|
| unsigned | `a.abs_diff(b)` | 65,536 exact pairs | 65,536 exact pairs |
| signed, overflow checks on | `a.abs_diff(b)` | 16,512 panics | 0 panics |
| signed, overflow checks off | `a.abs_diff(b)` | 65,536 exact pairs | 65,536 exact pairs |
| reads, both modes | `(**a).abs_diff(b)` | 3 after two reads | 3 after one read |

All returning arithmetic results matched the widened i16 reference. The cast
in `signed` occurs after i8 subtraction. Differences from 128 through 255
overflow before that cast, giving twice the sum of 1 through 128 failing
ordered pairs. The other counterexample involves only unsigned numbers.
Evaluating the operand once skips the second observable dereference.

Reproduce with `clippy-driver --edition=2021 --error-format=json probe.rs`.
Compile before and after applying the three suggestions with
`rustc --edition=2021 -C overflow-checks=yes probe.rs`, run `./probe`, then
repeat with `overflow-checks=no`. Keep panic unwinding enabled.

```rust
use std::cell::Cell;
fn unsigned(a: u8, b: u8) -> u8 {
    if a > b {
        a - b
    } else {
        b - a
    }
}
fn signed(a: i8, b: i8) -> u8 {
    if a > b {
        (a - b) as u8
    } else {
        (b - a) as u8
    }
}
fn raw(a: i8, b: i8) -> i8 {
    if a > b {
        a - b
    } else {
        b - a
    }
}
fn next(c: &Cell<u8>) -> u8 {
    let v = c.get();
    c.set(v + 1);
    v
}
fn calls(c: &Cell<u8>, b: u8) -> u8 {
    if next(c) > b {
        next(c) - b
    } else {
        b - next(c)
    }
}
struct Count(Cell<u8>);
impl std::ops::Deref for Count {
    type Target = u8;
    fn deref(&self) -> &u8 {
        next(&self.0);
        &5
    }
}
fn reads(a: &Count, b: u8) -> u8 {
    if **a > b {
        **a - b
    } else {
        b - **a
    }
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let (mut errors, mut panics) = (0, 0);
    for a in 0..=255u8 {
        for b in 0..=255u8 {
            assert_eq!(unsigned(a, b), (a as i16 - b as i16).unsigned_abs() as u8);
            let (x, y) = (a as i8, b as i8);
            match std::panic::catch_unwind(|| signed(x, y)) {
                Ok(v) => errors += usize::from(v != (x as i16 - y as i16).unsigned_abs() as u8),
                Err(_) => panics += 1,
            }
        }
    }
    let c = Count(Cell::new(0));
    println!(
        "errors={errors} panics={panics} result={} reads={}",
        reads(&c, 2),
        c.0.get()
    );
}
```

Claude verdict DO (`e6c39b4b-51d8-4e6d-a21a-b69b9557138f`). Exclude
unrestricted rewrites. A narrower candidate must prove unsigned primitive
types and stable operands without observable reads. No corpus, count,
retrieval or performance change.
