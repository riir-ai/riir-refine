# Saturating subtraction edits can stop compiling
**Status:** Closed. [Plan 623](../.plans/623_implicit_saturating_sub_mining.md), claim `810a70c5`. Review only.

[Upstream Clippy](https://github.com/rust-lang/rust-clippy/blob/master/clippy_lints/src/implicit_saturating_sub.rs) rewrites two shapes, both marked MachineApplicable:

- `if x != 0 { x -= 1; }` to `x = x.saturating_sub(1);`
- `if a >= b { a - b } else { 0 }` to `a.saturating_sub(b)`

Probed on m3 with Rust 1.99.0 and Clippy 0.1.99 (b940084d7).

| Case | Before | After |
|---|---|---|
| All `u8` pairs, plus the decrement over all `u8` and `i8` values | 892506 | 892506 |
| Literal and inverted operands | 2832086 | 2832086 |
| Integer type fixed by a later use | compiles, prints 4 | error E0689 |
| Operand read through a custom `Deref`, `Index` or `Deref` field | 2 reads | 1 read |

Clippy gave no warning for these: signed differences, function calls as operands, custom `Sub`, decrements through a field or index (including a custom `Index` or `Deref`), and `if n >= 1 { n -= 1; }`.

### infer.rs (stops compiling)

```rust
fn main(){ let mut x=5; if x != 0 { x -= 1; } let y:u8=x; println!("{y}"); }
```

After the exact suggestion: `x = x.saturating_sub(1);` fails with "can't call method `saturating_sub` on ambiguous numeric type". The difference form fails the same way when `a` is an untyped literal binding.

### dderef.rs (loses a read)

```rust
use std::{cell::Cell,ops::Deref};
struct C{v:u8,reads:Cell<u32>}
impl Deref for C{type Target=u8;fn deref(&self)->&u8{self.reads.set(self.reads.get()+1);&self.v}}
fn main(){ let c=C{v:9,reads:Cell::new(0)}; let b=4u8;
 let r=if *c >= b { *c - b } else { 0 }; println!("{r} reads={}",c.reads.get()); }
```

Prints `5 reads=2` before and `5 reads=1` after `(*c).saturating_sub(b)`.

### probe.rs and lit.rs (controls)

```rust
use std::cell::Cell;
fn main(){
 let mut sum=0u64;
 for a in u8::MIN..=u8::MAX {
  let mut x=a; if x != 0 { x -= 1; }
  let mut y=a; if y > 0 { y -= 1; }
  let mut n=a; if n >= 1 { n -= 1; }
  let mut s=a as i8; if s != i8::MIN { s -= 1; }
  for b in u8::MIN..=u8::MAX {
   let ge=if a >= b { a - b } else { 0 };
   let gt=if a > b { a - b } else { 0 };
   let lt=if a < b { 0 } else { a - b };
   sum=sum*31%1_000_003+u64::from(ge)+u64::from(gt)*3+u64::from(lt)*7;
  }
  sum+=u64::from(x)+u64::from(y)+u64::from(n)+u64::from(s as u8);
 }
 println!("{sum}");
 let c=Cell::new(0);
 let f=|v:u8|{c.set(c.get()+1);v};
 let r=if f(9) >= f(4) { f(9) - f(4) } else { 0 };
 println!("{r} calls={}",c.get());
}
```

```rust
fn f(b:u8)->u8{ if 100 >= b { 100 - b } else { 0 } }
fn g(a:u16)->u16{ if a > 7 { a - 7 } else { 0 } }
fn inv(a:u8,b:u8)->u8{ if a > b { 0 } else { b - a } }
fn main(){ let mut s=0u64; for a in 0..=255u8{ s+=u64::from(f(a))+u64::from(g(a.into())); for b in 0..=255u8 {s+=u64::from(inv(a,b));}} println!("{s}"); }
```

Run each with `clippy-driver --edition=2021 -Wclippy::implicit_saturating_sub --error-format=json FILE.rs`, run the binary, apply the suggestions, compile and run again.

## Decision

Exclude unrestricted edits from automatic admission. A compile check catches the E0689 case but not the lost read. A narrower rule could be considered if it requires an integer type visible in the syntax, as the `manual_is_multiple_of` proposer does for the same error, and operands that are plain local names. No corpus or performance change. Decided by the lane (Claude) under the rule used in Research 623 to 626, with no separate reviewer.
