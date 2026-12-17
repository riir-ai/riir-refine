# Clippy manual_find dispatch
**Status:** Review only under [Plan 552](../.plans/552_clippy_manual_find.md).

No manual_find rule was found in src. The [upstream lint](https://github.com/rust-lang/rust-clippy/blob/master/clippy_lints/src/loops/manual_find.rs) suggests an iterator call. On amo, clippy-driver 0.1.99 (b940084d7e), edition 2024, marked the edit MachineApplicable. Applying its JSON byte span replaced the loop and trailing None with `it.find(|&x| x == key)`.

Save as probe.rs and run `clippy-driver --edition=2024 probe.rs -o before && ./before`. Apply the suggested edit and repeat with output after.

```rust
#![warn(clippy::manual_find)]
struct Trace(std::ops::Range<i32>);
impl Iterator for Trace {
    type Item = i32;
    fn next(&mut self) -> Option<i32> { self.0.next() }
    fn find<P: FnMut(&i32) -> bool>(&mut self, p: P) -> Option<i32> {
        print!("find ");
        self.0.find(p)
    }
}
fn search(it: &mut impl Iterator<Item = i32>, key: i32) -> Option<i32> {
    for x in it {
        if x == key {
            return Some(x);
        }
    }
    None
}
fn main() {
    for k in [2, 8] {
        let mut a = 0..4;
        let mut b = Trace(0..4);
        println!("{:?} {:?}", search(&mut a, k), a.next());
        println!("{:?} {:?}", search(&mut b, k), b.next());
    }
}
```

| Input | Original | Suggested |
|---|---|---|
| Range hit | Some(2) Some(3) | Some(2) Some(3) |
| Trace hit | Some(2) Some(3) | find Some(2) Some(3) |
| Range miss | None None | None None |
| Trace miss | None None | find None None |

Each pair reports the result and next item. Only the rewrite invokes the logging override. The generic receiver permits this even when the override faithfully delegates the search. Reject unrestricted automatic application. A narrower rule would need evidence about dispatch at the call site. No corpus or count changes.
