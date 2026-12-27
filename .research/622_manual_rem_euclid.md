# Signed remainder normalization can overflow
**Status:** Closed. [Plan 618](../.plans/618_manual_rem_euclid_mining.md), claim `bee9614a`. Exclude unrestricted `manual_rem_euclid` autofixes.

On m3, Clippy 0.1.99 (`b940084d7e`) marked each replacement with
`x.rem_euclid(m)` as `MachineApplicable` for the three literal moduli
below. The original adds the modulus before taking the final remainder.
For example, `x = 28i8` and `m = 100i8` add to 128. With checks disabled
that wraps to −128 and the original returns −28. The edit returns 28.

| Modulus | Inputs | Original panics with checks on | Different values with checks off |
| ---: | ---: | ---: | ---: |
| 64 | 256 | 0 | 0 |
| 65 | 256 | 2 | 2 |
| 100 | 256 | 72 | 72 |

Save this fixture as `screen.rs` and inspect the suggestions with
`clippy-driver --edition 2021 --error-format=json screen.rs`. Run both
fixtures with `rustc --edition 2021 -O -C overflow-checks=on` and
again with `-C overflow-checks=off` on Rust 1.99.0 (`b940084d7`).
The columns printed below are modulus, changed values and panics.

```rust
#![warn(clippy::manual_rem_euclid)]
fn a(x:i8)->i8 { ((x%64)+64)%64 }
fn b(x:i8)->i8 { ((x%65)+65)%65 }
fn c(x:i8)->i8 { ((x%100)+100)%100 }
fn main(){
    std::panic::set_hook(Box::new(|_|{}));
    for (m,f) in [(64,a as fn(i8)->i8),(65,b),(100,c)] {
        let (mut changed,mut panics)=(0,0);
        for x in i8::MIN..=i8::MAX {
            match std::panic::catch_unwind(|| f(x)){
                Err(_)=>panics+=1,
                Ok(y)=>changed+=usize::from(y!=x.rem_euclid(m))
            }
        }
        println!("{m} {changed} {panics}");
    }
}
```

The independent arithmetic sweep covered all 32,512 input and positive
modulus pairs for `i8`. Exactly 4,032 pairs changed in each mode, all
and only the pairs where the intermediate addition overflowed. This sweep
tests arithmetic. Only the three literal forms above were diagnostic probes.

```rust
fn main() {
 std::panic::set_hook(Box::new(|_|{}));
 let mut total = 0;
 for m in 1i8..=127 {
   for x in i8::MIN..=i8::MAX {
     let unsafe_sum = (x%m).checked_add(m).is_none();
     let actual = std::panic::catch_unwind(|| ((x%m)+m)%m);
     let changed = actual.map_or(true, |y| y!=x.rem_euclid(m));
     assert_eq!(changed, unsafe_sum);
     total += usize::from(changed);
   }
 }
 println!("{total}");
}
```

For positive `m` the largest intermediate is `2m − 1`. A narrower
candidate needs proof of primitive dispatch, stable operands and a sum
within the type's range (for unrestricted `i8` inputs, `m ≤ 64`).
Claude verdict `bc051af5` agreed on exclusion and the overflow guard.
The Clippy corpus has no matching rule. The existing B509 Rust performance
fixtures use the method directly. No new entry or proposer passed the
correctness gate, so counts, retrieval and performance baselines stay unchanged.
