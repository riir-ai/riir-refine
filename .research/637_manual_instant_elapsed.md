# A clock read moves across a function call
**Status:** Screened 2026-12-28. Keep unrestricted `manual_instant_elapsed` edits advisory.

[Plan 633](../.plans/633_manual_instant_elapsed.md) · claim `3213e976`

Clippy 0.1.99 (`b940084d7e`) marked both edits below `MachineApplicable`.
Across three pairs on m3, the original exited 0 each time. The edited
binary exited 101 each time at the assertion. The local control's zero
flag varied even without edits, so it is deliberately unasserted.

[Rust evaluates operands left to right](https://doc.rust-lang.org/reference/expressions.html#evaluation-order-of-operands).
The subtraction reads the clock before calling `sample`. Its earlier left
operand makes the [duration saturate to zero](https://doc.rust-lang.org/std/time/struct.Instant.html#monotonicity).
The replacement reads the clock after the sleep, including the delay.
The sleep separates the observations. This is a correctness test.

No existing proposer matched in `src/domains`. A future rule needs proof
that evaluating the receiver can safely move before the clock read.
This batch adds no automatic fix or corpus row.

Save as `probe.rs` in a scratch directory.

```rust
use std::time::{Duration, Instant};

fn sample() -> Instant {
    let t = Instant::now();
    std::thread::sleep(Duration::from_millis(20));
    t
}

fn main() {
    let start = Instant::now();
    let control = Instant::now() - start;
    let observed = Instant::now() - sample();
    println!("{} {}", control.is_zero(), observed.is_zero());
    assert!(observed.is_zero());
}
```

```sh
clippy-driver --edition 2024 -W clippy::manual_instant_elapsed --error-format=json probe.rs -o probe
sed -e 's/Instant::now() - start/start.elapsed()/' -e 's/Instant::now() - sample()/sample().elapsed()/' probe.rs > fixed.rs
rustc --edition 2024 fixed.rs -o fixed
./probe
./fixed
```
