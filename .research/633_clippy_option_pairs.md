# Clippy Option pairs and destructor timing
**Status:** Closed. [Plan 629](../.plans/629_clippy_option_pairs.md), claim `5360103b`. Both syntax-only rewrites stay review-only.

No matching lint entries in the Clippy corpus or proposers. On m3 with
Rust 2024 and Clippy 0.1.99 (b940084d7e), I took the suggested replacements
from JSON diagnostics and spliced their byte ranges in reverse order.
All four MachineApplicable edits compiled. Only three preserved the observed
behavior. No runtime change or performance claim follows from this screen.

## A capture can move destruction earlier

```rust
#![warn(clippy::manual_filter)]
struct Mark;
impl Drop for Mark {
    fn drop(&mut self) { print!("drop "); }
}
fn consume(_: Mark) -> bool { true }
fn timing(a: Option<i32>) {
    let mark = Mark;
    let result = match a {
        Some(x) => if consume(mark) { Some(x) } else { None },
        None => None,
    };
    print!("end {result:?} ");
}
fn main() { timing(None); timing(Some(3)); }
```

Clippy suggested `a.filter(|&x| consume(mark))`. On None the trace changed
from `end None drop` to `drop end None`. The closure owns the value even
when Option skips the predicate. Some(3) produced `drop end Some(3)` both
ways. A plain comparison and Clippy's explicitly dereferenced wrapper
predicate both retained their results. Claude verdict
`2e0f695e-05f1-49f1-8b44-362a43d7bb20` confirmed SKIP for automatic filter
edits. Any narrower candidate must exclude moves that change drop timing.

## Zip needs dispatch and evaluation checks

The [upstream examples](https://github.com/rust-lang/rust/blob/1.99.0/src/tools/clippy/tests/ui/manual_option_zip.rs)
led to `a.and_then(|x| b.map(|y| (x, y)))`. Clippy's `a.zip(b)` preserved
all six pairs of a in {None, Some(1), Some(2)} and b in {None, Some(3)}.

Clippy withheld edits for two controls. Forcing `a.zip(right())` on None
added a call to right. Forcing `a.zip(b)` on a wrapper with Deref to
Option and an inherent zip returning None changed Some((3, 4)) to None.
A syntax-only proposer cannot assume the resolved method or a pure right
operand. Keep compiler checks and require both proofs before promotion.
