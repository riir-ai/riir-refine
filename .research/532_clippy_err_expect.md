# Batch 536 — Clippy err_expect and destructor order
**Status:** Closed. Keep the edit in interactive review. No automatic rule.

[Plan 532](../.plans/532_clippy_err_expect.md) was claimed at `54d1cd04` after a manual edit in seal-game-editor `ba9dc652e1`. Searching the Clippy domain for err_expect, err_then_expect, err_and_expect and the method chain found no existing rule. Two independent readers flagged the extra Debug call on the panic path.

The [pinned implementation](https://github.com/rust-lang/rust-clippy/blob/3908db84fa183f43713298ae61603ddaca755559/clippy_lints/src/methods/err_expect.rs) checks the Result type, a Debug implementation for the success value, and the minimum Rust version. Clippy 0.1.99 (58cf8f9c35) offered MachineApplicable replacements on lines 10 and 26 of the [upstream fixture](https://github.com/rust-lang/rust-clippy/blob/3908db84fa183f43713298ae61603ddaca755559/tests/ui/err_expect.rs). The non-Debug and Rust 1.16 controls were silent.

## Reproducer

Run `clippy-driver --edition=2021 --emit=metadata --error-format=json -W clippy::err_expect effect.rs`. Compile and execute the original, then apply the single suggested span and repeat. Both debug and optimized builds returned 7 on Err. On Ok the original printed `released` and the replacement printed `held: D(Cell { value: false })`.

```rust

use std::{
    cell::Cell,
    panic::{catch_unwind, AssertUnwindSafe},
};
#[derive(Debug)]
struct D<'a>(&'a Cell<bool>);
impl Drop for D<'_> {
    fn drop(&mut self) {
        self.0.set(true);
    }
}
fn run(r: Result<D<'_>, u8>, flag: &Cell<bool>) -> u8 {
    r.err().expect(if flag.get() { "released" } else { "held" })
}
fn main() {
    let flag = Cell::new(false);
    assert_eq!(run(Err(7), &flag), 7);
    let panic = catch_unwind(AssertUnwindSafe(|| run(Ok(D(&flag)), &flag))).unwrap_err();
    println!("{}", panic.downcast_ref::<String>().unwrap());
}
```

The original drops the success value when converting to Option. The rewrite holds it through message evaluation and invokes Debug during panic formatting. The diagnostic alone cannot establish that either change is acceptable. No coverage count, retrieval input, runtime or performance change.
