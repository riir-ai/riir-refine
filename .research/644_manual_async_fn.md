# Clippy manual_async_fn changes guard lifetime
**Status:** Review only, 29 December 2026 ICT. Plan 640, claim `8667bcb9`.

On amo with Clippy 0.1.99 b940084d7e, compile the following as a standalone
file with `clippy-driver --edition=2021 -W clippy::manual_async_fn --error-format=json`.

```rust
use std::future::Future;
struct Guard;
impl Drop for Guard {fn drop(&mut self){println!("drop");}}
fn work(_guard: Guard) -> impl Future<Output = ()> {
    async {}
}
fn main(){let task=work(Guard); println!("created"); drop(task);}
```

The original prints `drop` before `created`. Applying both MachineApplicable
byte edits in descending order ([150,166) to `{}`, [99,149) to
`async fn work(_guard: Guard)`) and recompiling with rustc reverses the output.
The edited program warns about the unused import. Neither run polls the future.

The [Rust Reference](https://doc.rust-lang.org/reference/items/functions.html#async-functions)
specifies that async functions capture all parameters. A guard can therefore
keep a lock held across the caller's next statement. Require evidence of
equivalent capture and drop timing before automating this rewrite.
