# Batch 537 — Clippy or_fun_call
**Status:** Closed. Review only. No automatic rewrite.

The [pinned lint](https://github.com/rust-lang/rust-clippy/blob/3908db84fa183f43713298ae61603ddaca755559/clippy_lints/src/methods/or_fun_call.rs#L281) starts with `HasPlaceholders`. There is no seed rule in `src/domains/clippy_lints`. The example in `src/cf_workers_ai.rs::REACHABLE` deliberately tests a miss. Preserve that fixture.

## Replay

With clippy-driver 0.1.99 (b940084d7e), run `clippy-driver --edition=2021 -W clippy::or_fun_call --emit=metadata --error-format=json effect.rs`. Apply the four child span replacements for this lint in descending byte order. Compile and execute each version with `rustc --edition=2021`.

```rust
use std::cell::Cell;
fn side(n:&Cell<u32>)->u32 { n.set(n.get()+1); 42 }
fn pure()->u32 { 42 }
fn boom()->u32 { panic!("fallback") }
fn main(){
 for o in [Some(7),None] {
  let n=Cell::new(0);
  let r=o.ok_or(());
  let a=o.unwrap_or(side(&n));
  let b=r.unwrap_or(side(&n));
  let p=o.unwrap_or(pure());
  let e=std::panic::catch_unwind(|| o.unwrap_or(boom())).is_err();
  println!("{o:?} {a} {b} {p} {} {e}",n.get());
 }
}
```

All four edits carried `HasPlaceholders`. The closures for Option and Result were `|| side(&n)` and `|_| side(&n)`. The other two replacements passed the functions directly.

| Input | Values before and after | Counter before → after | Panic caught before → after |
|---|---|---|---|
| Some(7) | 7, 7, 7 | 2 → 0 | true → false |
| None | 42, 42, 42 | 2 → 2 | true → true |

The [Option contract](https://doc.rust-lang.org/std/option/enum.Option.html#method.unwrap_or) explains the difference. The eager argument runs even on success. A compile check misses both changes.

A separate ownership control with `o: Option<&str>` compiled as `o.unwrap_or(String::new().as_str()).len()`. Clippy emitted no matching edit there. Manually moving the temporary into `unwrap_or_else(|| String::new().as_str())` failed with [E0515](https://doc.rust-lang.org/error_codes/E0515.html).

Keep the decision with the caller. Revisit only with evidence that skipping the fallback preserves effects, panic behavior and lifetimes. No new rule, retrieval change, count update or performance claim.
