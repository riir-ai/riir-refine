# Signed shifts and manual_rotate
**Status:** Closed. Batch 620, [plan 611](../.plans/611_manual_rotate_mining.md), claim `fb7ef734`. Exclude signed rotations from automatic rewrites.

Plan 230 deferred this pattern on thin evidence. The [Rust 1.91.0 lint](https://github.com/rust-lang/rust/blob/1.91.0/src/tools/clippy/clippy_lints/src/manual_rotate.rs)
accepts signed and unsigned integer results. On amo, Clippy 0.1.99
(`b940084d7e`) suggested `x.rotate_left(1)` for both functions below.
Job `0931cc2e6e39` ran the same fixture with rustc 1.99.0, edition 2021,
and `-C overflow-checks=yes` and `no`. Each run found 127 mismatches
out of 256 signed inputs and zero out of 256 unsigned inputs.

```rust
#![warn(clippy::manual_rotate)]
fn signed(x:i8)->i8 { (x << 1) | (x >> 7) }
fn unsigned(x:u8)->u8 { (x << 1) | (x >> 7) }
fn main(){
 let mut n=0;
 for x in u8::MIN..=u8::MAX {
   assert_eq!(unsigned(x), x.rotate_left(1));
   let s=x as i8;
   if signed(s)!=s.rotate_left(1){ n+=1; }
 }
 println!("signed mismatches {n}/256, unsigned 0/256, min {} vs {}", signed(i8::MIN), i8::MIN.rotate_left(1));
 assert_eq!(n,127);
}
```

For -128 the arithmetic right shift fills every bit with one. The left
shift gives zero. OR therefore gives -1, whereas rotation gives 1.
All negative values except -1 differ. The unsigned control covers only
the shown primitive, shift amount and expression. It does not establish
a receiver type for arbitrary source edits.

Claude verdict `ba1613b2` agreed on the signed exclusion and allowed
unsigned candidates. No existing manual_rotate rule was found in
`src/domains/clippy_lints`. Keep the unrestricted pattern review-only.
A narrower rule needs proof of unsigned primitive dispatch and of
equivalent evaluation before admission. No corpus, proposer, counts,
freeze or retrieval changes.
