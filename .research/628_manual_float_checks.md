# Float classification edits can change NaN handling or lose type inference
**Status:** Closed. [Plan 624](../.plans/624_manual_float_checks_mining.md), claim `a4db394a`. Keep both unrestricted edits review-only.

On m3, Rust 1.99.0 and Clippy 0.1.99 (`b940084d7e`), both lints warn by default.
`cargo refine coverage-report` counted 830 lints, 123 covered and 707 uncovered
(397 enabled by default). Neither lint had a corpus entry. This screen changes no rules.

## What the suggestions preserve

[Clippy's float lint](https://github.com/rust-lang/rust-clippy/blob/master/clippy_lints/src/manual_float_methods.rs)
offers three alternatives for `manual_is_finite`, all marked `MaybeIncorrect` by the installed driver.
Excluding the two infinities still accepts NaN.
[Rust's float predicates](https://github.com/rust-lang/rust/blob/main/library/core/src/num/f64.rs)
distinguish those cases.

| Expression for a typed local | NaN | Either infinity | Finite |
|---|---|---|---|
| `x != f32::INFINITY && x != f32::NEG_INFINITY` | true | false | true |
| `x.is_finite()` | false | false | true |
| `!x.is_infinite()` or `x.is_finite() || x.is_nan()` | true | false | true |

For the positive comparison, `manual_is_infinite` suggested `x.is_infinite()`
as `MachineApplicable`. It matched all 11 typed values per width. But removing the
comparison can also remove the type information needed to resolve the method.

## Reproduce

Compile each snippet separately with
`clippy-driver --edition 2021 -Wclippy::manual_is_finite -Wclippy::manual_is_infinite --error-format=json probe.rs`.
Run the binary and repeat after replacing every `f32` with `f64`.

```rust
fn main() {
    let x = 1.0;
    let b = x == f32::INFINITY || x == f32::NEG_INFINITY;
    let _: f32 = x;
    println!("{b}");
}
```

Both widths printed `false`. Replacing the comparison with `x.is_infinite()`
and rebuilding with `rustc --edition 2021 probe.rs` failed with E0689 on both.

```rust
use std::{cell::Cell, ops::Deref};
struct Read(Cell<u32>,f64);
impl Deref for Read {
    type Target=f64;
    fn deref(&self)->&f64 { self.0.set(self.0.get()+1); &self.1 }
}
trait Shadow { fn is_infinite(&self) -> bool; }
impl Shadow for f64 { fn is_infinite(&self) -> bool { true } }
fn main() {
    let mut total=0;
    let mut changed=0;
    for x in [f32::NAN, -f32::NAN, f32::INFINITY, f32::NEG_INFINITY,
              0., -0., 1., -1., f32::MAX, f32::MIN, f32::from_bits(1)] {
        let a=x != f32::INFINITY && x != f32::NEG_INFINITY;
        let b=x == f32::INFINITY || x == f32::NEG_INFINITY;
        assert_eq!(a,!x.is_infinite());
        assert_eq!(b,x.is_infinite());
        changed += usize::from(a != x.is_finite());
        total += 1;
    }
    let x=Read(Cell::new(0),1.);
    let b=*x == f64::INFINITY || *x == f64::NEG_INFINITY;
    println!("{total} {changed} {b} reads={}",x.0.get());
    let x=&1.0f64;
    let b=*x == f64::INFINITY || *x == f64::NEG_INFINITY;
    println!("ref={b} trait={} inherent={}",x.is_infinite(),(*x).is_infinite());
}
```

Both runs printed `11 2 false reads=2` and `ref=false trait=true inherent=false`.
Only the plain local comparisons drew these lints. The custom dereference and
reference with a competing trait were negative controls. A syntax-only rule that
strips the dereference risks losing a read or selecting the trait method.
Any future candidate should require a known primitive type at the call site,
preserve operand evaluation and pass the NaN cases.
