# Power-of-two checks can change at zero or skip a call
**Status:** Closed. [Plan 619](../.plans/619_manual_is_power_of_two_mining.md), claim `4ef56284`. Review only.

Clippy 0.1.99 (`b940084d7e`) on m3 suggested `is_power_of_two()` for all
four functions and marked every edit `MachineApplicable`. The [upstream
lint](https://github.com/rust-lang/rust-clippy/blob/master/clippy_lints/src/manual_is_power_of_two.rs)
covers both population counts and bit masks. The results below apply to
the pinned compiler.

| Expression | Checks on | Checks off |
| --- | --- | --- |
| Population count | 0 of 256 differ | 0 of 256 differ |
| Unguarded mask | 1 panic at zero | 1 changed result at zero |
| Mask guarded by a nonzero test | 0 of 256 differ | 0 of 256 differ |
| Repeated call returning 2 | Calls drop from 2 to 1 | Calls drop from 2 to 1 |

At zero, checked subtraction panics. Wrapping subtraction gives 255, so
the mask accepts zero while the method rejects it. The call counter
demonstrates a separate change even with a nonzero return value.

Save this as `s.rs`. Inspect the replacement spans with
`clippy-driver --edition 2021 --error-format=json s.rs`. Run
`rustc --edition 2021 -O -C overflow-checks=on s.rs && ./s` and repeat
with checks off. Replace the body of `twice` with `f().is_power_of_two()`
and repeat to compare the last line.

```rust
#![warn(clippy::manual_is_power_of_two)]
fn bits(x:u8)->bool { x.count_ones()==1 }
fn mask(x:u8)->bool { x & (x-1)==0 }
fn guarded(x:u8)->bool { x!=0 && x & (x-1)==0 }
fn twice(f:impl Fn()->u8)->bool { f() & (f()-1)==0 }
fn main(){
    std::panic::set_hook(Box::new(|_|{}));
    for f in [bits,mask,guarded] {
        let mut bad=0;
        for x in 0..=255u8 {
            bad+=usize::from(std::panic::catch_unwind(|| f(x)).ok()!=Some(x.is_power_of_two()));
        }
        println!("{bad} {:?}",std::panic::catch_unwind(|| f(0)));
    }
    let calls=std::cell::Cell::new(0);
    let f=|| { calls.set(calls.get()+1); 2u8 };
    println!("{} {}",twice(f),calls.get());
}
```

Correctness fails for a lint-wide fix. Keep the corpus and count pins
unchanged. No candidate reaches performance or retrieval testing. A narrower
rule would need to prove that its match preserves evaluation and handles zero.
