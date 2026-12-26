# Integer midpoint rewrite safety
**Status:** Closed. Batch 618, [Plan 609](../.plans/609_integer_midpoint_mining.md), claim `8b91ec13`. Keep `manual_midpoint` review-only.

## A compiling rewrite can call the wrong function

Clippy 0.1.99 (`b940084d7e`, amo, 2026-12-26) marked the replacement
`i8::midpoint(a, b)` MachineApplicable. The program below printed 3.
Applying that suggestion alone printed 42. The local type shadows the
primitive in the suggested path, even though both operands have primitive
type. Both versions compiled. No overflow is involved.

```rust
#![warn(clippy::manual_midpoint)]
#[allow(non_camel_case_types)]
struct i8;
impl i8 { fn midpoint(_: P, _: P) -> P { 42 } }
type P = std::primitive::i8;
fn f(a: P, b: P) -> P { (a + b) / 2 }
fn main() { println!("{}", f(2, 4)); }
```

Save the block as `probe.rs` in a scratch directory. Run
`clippy-driver --edition=2021 --error-format=json probe.rs && ./probe`.
Replace the expression in `f` with the diagnostic's suggested replacement
and run `rustc --edition=2021 probe.rs && ./probe`.

## Arithmetic changes even with correct dispatch

The [Rust 1.91.0 Clippy implementation](https://github.com/rust-lang/rust/blob/f8297e351a40c1439a467bbbb6879088047f50b3/src/tools/clippy/clippy_lints/src/operators/manual_midpoint.rs)
checks type agreement, the divisor and MSRV. It excludes chained additions
and literal-one addends. The [integer implementation](https://github.com/rust-lang/rust/blob/f8297e351a40c1439a467bbbb6879088047f50b3/library/core/src/num/mod.rs#L138-L176)
provides unsigned midpoint since 1.85 and signed since 1.87. These are
source observations. The executable results below use the workspace's 1.99 toolchain.

Save the next block separately as `probe.rs`. Run the Clippy command above
with `-C overflow-checks=yes`, then with `-C overflow-checks=no`. Both
runs suggested midpoint for both division functions. Neither suggested it
for the signed shift. For −7, the shift yields −4 and midpoint yields −3.

Each type covers 65,536 pairs. Midpoint agreed with the widened reference
on every pair. Where the narrow sum fit, the original division agreed too.
The table counts overflowing additions. On each of those pairs, explicit
wrapping addition followed by division differed from midpoint. The last
three columns report the actual functions at `(MAX, MAX)`.

| Type | Overflow pairs | Checks on | Checks off | Midpoint |
|---|---:|---|---:|---:|
| i8 | 16,384 | panic | −1 | 127 |
| u8 | 32,640 | panic | 127 | 255 |

The Clippy corpus has no midpoint row. The widened shift examples in
`src/domains/rust_perf/corpus/tests/tests_01.rs` preserve an algorithm's
rounding. Leave them intact. Reconsider a bounded rule only with proof of
primitive dispatch, compatible MSRV and nonoverflowing operands, or explicit
authorization to change overflow handling.

```rust
#![warn(clippy::manual_midpoint)]
fn signed(a: i8, b: i8) -> i8 { (a + b) / 2 }
fn unsigned(a: u8, b: u8) -> u8 { (a + b) / 2 }
fn shifted(a: i8, b: i8) -> i8 { (a + b) >> 1 }
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    macro_rules! probe {
        ($t:ty, $old:ident) => {{
            let mut overflow = 0;
            for a in <$t>::MIN..=<$t>::MAX {
                for b in <$t>::MIN..=<$t>::MAX {
                    let new = <$t>::midpoint(a, b);
                    assert_eq!(i16::from(new), (i16::from(a) + i16::from(b)) / 2);
                    if a.checked_add(b).is_some() {
                        assert_eq!($old(a, b), new);
                    } else {
                        overflow += 1;
                        assert_ne!(a.wrapping_add(b) / 2, new);
                    }
                }
            }
            let max = <$t>::MAX;
            let old = std::panic::catch_unwind(|| $old(max, max)).ok();
            println!("{} {overflow} {old:?} {}", stringify!($t), <$t>::midpoint(max, max));
        }};
    }
    probe!(i8, signed);
    probe!(u8, unsigned);
    println!("shift {} midpoint {}", shifted(-4, -3), i8::midpoint(-4, -3));
}
```
