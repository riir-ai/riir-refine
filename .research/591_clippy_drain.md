# Clippy drain rewrites and reusable buffers
**Status:** Closed. Plan 585 claim `20985561`. Neither edit qualifies for an unconditional text rewrite.

The Clippy corpus and proposers had no matching rule for these lints.
The table shows separate edits emitted by Clippy 0.1.99 (b940084d7e).
All four carried `MachineApplicable`. Both optimization levels agreed.

| Original | Emitted replacement | Observed result |
| --- | --- | --- |
| Full drain into a new vector | `std::mem::take(&mut v)` | Same elements, source capacity 64 → 0 |
| Full drain through a mutable reference | `std::mem::take(src)` | Same elements, source capacity 32 → 0 |
| Extend from an owned source | `dst.append(&mut src)` | Identical stdout |
| Extend through a mutable reference | `dst.append(src)` | Identical stdout |

[Take](https://doc.rust-lang.org/std/mem/fn.take.html) installs the default
value at the source. A loop that relies on scratch capacity can observe the
change. Require evidence that the old allocation need not be retained.
For [append](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.append),
the same expression text needed different edits depending on the binding.
Manually substituting `dst.append(&mut src)` in `through_ref` alone gave
E0596. This was a negative control, not a Clippy error. Retain typed
suggestions for review. No suggestions appeared on the two partial drains
or the explicit `0..src.len()` range. No performance inference.

## Replay

Save the following as `drain.rs`. Run
`clippy-driver +1.99.0 --edition=2024 --error-format=json drain.rs`.
For each replacement in the diagnostic children, apply only that byte span
to a fresh copy. Compare stdout against the original compiled with
`rustc +1.99.0 --edition=2024 -Copt-level=0` and repeat at level 3.

```rust
#![warn(clippy::drain_collect, clippy::extend_with_drain)]
fn main() {
    let mut v = Vec::with_capacity(64);
    v.extend([1u8, 2, 3]);
    let moved: Vec<_> = v.drain(..).collect();
    println!("{moved:?} {}", v.capacity());
    let mut src = vec![4u8, 5, 6];
    let mut dst = vec![3u8];
    dst.extend(src.drain(..));
    println!("{dst:?} {src:?}");
    through_ref(&mut dst, &mut vec![10]);
    split(&mut dst, &mut vec![11]);
    let mut scratch = Vec::with_capacity(32);
    scratch.push(12);
    println!("{:?} {}", drain_ref(&mut scratch), scratch.capacity());
    let mut partial = vec![7u8, 8, 9];
    let mid: Vec<_> = partial.drain(1..2).collect();
    dst.extend(partial.drain(1..));
    println!("{mid:?} {partial:?} {dst:?}");
}
fn through_ref(dst: &mut Vec<u8>, src: &mut Vec<u8>) {
    dst.extend(src.drain(..));
}
fn split(dst: &mut Vec<u8>, src: &mut Vec<u8>) {
    dst.extend(src.drain(0..src.len()));
}
fn drain_ref(src: &mut Vec<u8>) -> Vec<u8> {
    src.drain(..).collect()
}
```
