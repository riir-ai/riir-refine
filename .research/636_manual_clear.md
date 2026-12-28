# Clippy manual_clear can dispatch to an inherent wrapper method
**Status:** Screened on 2026-12-28. Keep unrestricted edits advisory.

[Plan 632](../.plans/632_manual_clear.md) · claim `46b7dade` ·
[upstream proposal](https://github.com/rust-lang/rust-clippy/issues/16615).

Clippy 0.1.99 (`b940084d7e`, edition 2024) marked all four replacements
`MachineApplicable`. For lengths 0 through 64, the vector, deque and UTF-8
string controls agreed on length and capacity. The vector also preserved
the observed destruction sequence. These observations apply to this build.

The wrapper resolves `truncate` through `DerefMut` to the vector but defines
its own `clear`. The original exits 0. Applying the four suggestions compiles
and exits 101 at `w.is_empty()` because the method appended 9 to the original 1.
An automatic rule needs evidence of both resolved methods. No existing
`manual_clear` proposer was found under `src/domains`. No corpus entry or
performance claim follows from this counterexample.

Save the Rust block as `probe.rs` in an isolated directory and run

```sh
clippy-driver --edition 2024 -W clippy::manual_clear --error-format=json probe.rs -o probe
./probe
sed 's/\.truncate(0)/.clear()/g' probe.rs > fixed.rs
rustc --edition 2024 fixed.rs -o fixed
./fixed
```

```rust
use std::{cell::RefCell, collections::VecDeque, ops::{Deref, DerefMut}};
struct Wrapped(Vec<u8>);
impl Deref for Wrapped {
    type Target = Vec<u8>;
    fn deref(&self) -> &Vec<u8> { &self.0 }
}
impl DerefMut for Wrapped {
    fn deref_mut(&mut self) -> &mut Vec<u8> { &mut self.0 }
}
impl Wrapped {
    fn clear(&mut self) { self.0.push(9); }
}
struct Item<'a>(usize, &'a RefCell<Vec<usize>>);
impl Drop for Item<'_> {
    fn drop(&mut self) { self.1.borrow_mut().push(self.0); }
}
fn main() {
    for n in 0..=64 {
        let log = RefCell::new(Vec::new());
        let mut v: Vec<_> = (0..n).map(|i| Item(i, &log)).collect();
        let cap = v.capacity();
        v.truncate(0);
        assert_eq!((v.len(), v.capacity()), (0, cap));
        let old = log.take();
        v.extend((0..n).map(|i| Item(i, &log)));
        v.clear();
        assert_eq!(log.take(), old);
        assert_eq!((v.len(), v.capacity()), (0, cap));
        let mut q = VecDeque::from(vec![1; n]);
        let mut other = q.clone();
        q.truncate(0);
        other.clear();
        assert_eq!((q.len(), q.capacity()), (other.len(), other.capacity()));
        let mut s = "é".repeat(n);
        let mut copy = s.clone();
        s.truncate(0);
        copy.clear();
        assert_eq!((s.len(), s.capacity()), (copy.len(), copy.capacity()));
    }
    let mut w = Wrapped(vec![1]);
    w.truncate(0);
    assert!(w.is_empty());
    let mut w = Wrapped(vec![1]);
    w.clear();
    assert_eq!(w.0, [1, 9]);
}
```
