# Seek dispatch under Clippy rewrites
**Status:** Closed. Plan 593 (d4c34e8e). Keep both candidates out of automatic edits.

On amo, Clippy 0.1.99 (b940084d7e) marked the stream_position edit MachineApplicable in the unwrap variant below. The original prints 7 0. Replacing only the Current seek with f.stream_position() prints 99 0. [Rust method lookup](https://doc.rust-lang.org/reference/expressions/method-call-expr.html) selects the inherent method at the same receiver type. A compile gate accepts both.

No rewind suggestion appeared with either error propagation or unwrap, even after removing the inherent rewind in the propagation case. Manually applying both hypothetical substitutions prints 99 7. This second result is a counterfactual, with no observed Clippy diagnostic for rewind.

Save as probe.rs and run `clippy-driver +1.99.0 --edition 2021 probe.rs && ./probe`. For the applicability check replace the second seek's trailing question mark with `.unwrap()` and pass `--error-format=json`.

```rust
#![allow(dead_code)]
use std::io::{Result, Seek, SeekFrom};
struct File(u64);
impl Seek for File {
    fn seek(&mut self, p: SeekFrom) -> Result<u64> {
        if let SeekFrom::Start(n) = p { self.0 = n; }
        Ok(self.0)
    }
}
impl File {
    fn stream_position(&mut self) -> Result<u64> { Ok(99) }
    fn rewind(&mut self) -> Result<()> { Ok(()) }
}
fn main() -> Result<()> {
    let mut f = File(7);
    let n = f.seek(SeekFrom::Current(0))?;
    f.seek(SeekFrom::Start(0))?;
    println!("{n} {}", f.0);
    Ok(())
}
```
