# Batch 538 — Clippy iter_overeager_cloned
**Status:** Closed. Keep this suggestion advisory for arbitrary Clone implementations.

The [Clippy lint](https://github.com/rust-lang/rust-clippy/blob/master/clippy_lints/src/methods/iter_overeager_cloned.rs) can move cloning after an adapter. [Rust permits custom Clone code](https://doc.rust-lang.org/std/clone/trait.Clone.html). No existing rule for this lint appeared in the Rust or Markdown corpus before Plan 534.

## Replay

Save as `effect.rs`. With Clippy 0.1.99 (b940084d7e), run `clippy-driver --edition=2021 -W clippy::iter_overeager_cloned --emit=metadata --error-format=json effect.rs`. Apply only this lint's child suggestions in descending byte order. Compile and run both versions using `rustc --edition=2021`.

```rust
use std::cell::Cell;
struct V<'a>(u8, &'a Cell<u32>);
impl Clone for V<'_> {
    fn clone(&self) -> Self {
        self.1.set(self.1.get()+1);
        Self(self.0, self.1)
    }
}
fn main() {
    let n = Cell::new(0);
    let vs = [V(0,&n), V(1,&n), V(2,&n)];
    let a: Vec<_> = vs.iter().cloned().filter(|v| v.0 != 0).collect();
    println!("{} {} clones={}", a[0].0, a[1].0, n.replace(0));
    let b: Vec<_> = vs.iter().cloned().take(1).collect();
    println!("{} clones={}", b[0].0, n.get());
}
```

Both edits were MachineApplicable. The first substituted `.filter(|&v| v.0 != 0).cloned()`, the second `.take(1).cloned()`.

| Adapter | Values in both runs | Original clones | Edited clones |
| --- | --- | ---: | ---: |
| filter | 1, 2 | 3 | 2 |
| take | 0 | 1 | 1 |

Filtering first skips the observable clone of the rejected element. The take control consumes one element in each version. Equal outputs alone cannot justify applying this edit automatically. No rule or performance claim follows.
