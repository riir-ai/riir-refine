# Clippy skip_while_next and receiver resolution
**Status:** Closed, review only. Plan 561, claim `37d7ad39`.

With edition 2024 and clippy-driver b940084d7e, both expressions
below triggered `clippy::skip_while_next`. Neither diagnostic had a
replacement span. The unrelated unused-mut suggestion is excluded.

## Reproduction

Save the fixture as before.rs and run `clippy-driver --edition=2024
--error-format=json before.rs`. Inspect only diagnostics whose code
matches the lint. In a second copy manually replace both occurrences
of `skip_while(|&x| x<3).next()` with `find(|&x| x>=3)`. Compile and run
both copies with `rustc --edition=2024 -Copt-level=0` and again with
`-Copt-level=3`.

```rust
#![warn(clippy::skip_while_next)]
struct Cursor(u8);
impl Iterator for Cursor {
    type Item=u8;
    fn next(&mut self)->Option<u8>{
        self.0+=1;
        Some(self.0)
    }
}
impl Cursor {
    fn find(&mut self, _:impl FnMut(&u8)->bool)->Option<u8>{ Some(99) }
}
fn main(){
    let mut it=Cursor(0);
    let a=it.skip_while(|&x| x<3).next();
    let b=(1..5).skip_while(|&x| x<3).next();
    println!("{a:?} {b:?}");
}
```

| Variant | Cursor | Range |
|---|---|---|
| Original, both builds | Some(3) | Some(3) |
| Manual rewrite, both builds | Some(99) | Some(3) |

The predicate complement is exact for u8. The custom receiver has an
inherent method named find that accepts the same predicate shape.
[Method lookup](https://doc.rust-lang.org/reference/expressions/method-call-expr.html)
selects it before the trait method on the same receiver type.
The range uses [Iterator::find](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.find).
A second compilation alone cannot establish semantic equivalence.

No existing skip_while_next rule was found in src. Reject a textual
proposer. Any future admission must check method identity and ownership
because skip_while consumes its receiver and find borrows it mutably.
No entry or retrieval change, so corpus counts and performance gates
are unchanged.
