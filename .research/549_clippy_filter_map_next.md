# An inherent find_map can silently change a Clippy edit
**Status:** Rejected for automatic edits · [Plan 549](../.plans/549_clippy_filter_map_next.md) · 2026-12-17

No filter_map_next entry matched under src. The [pinned lint](https://github.com/rust-lang/rust-clippy/blob/56931712712139c28551fa8737ee38ffc35f4557/clippy_lints/src/methods/filter_map_next.rs) checks Iterator and MSRV on the original expression. A receiver can provide an [inherent method](https://doc.rust-lang.org/reference/expressions/method-call-expr.html) with the suggested name.

Save as probe.rs and run `clippy-driver --edition=2024 probe.rs -o before --error-format=json 2>log`. Apply the two suggested replacements in descending byte order, compile the result with rustc --edition=2024 and compare both binaries.

```rust
#![warn(clippy::filter_map_next)]
struct Wrap(std::ops::Range<i32>);
impl Iterator for Wrap {
    type Item = i32;
    fn next(&mut self) -> Option<i32> { self.0.next() }
}
impl Wrap {
    fn find_map(&mut self, _: impl FnMut(i32) -> Option<i32>) -> Option<i32> { Some(99) }
}
fn main() {
    println!("{:?}", (1..4).filter_map(|x| (x > 1).then_some(x)).next());
    println!("{:?}", Wrap(1..4).filter_map(|x| (x > 1).then_some(x)).next());
}
```

Installed Clippy 0.1.99 (b940084d7e) emitted MaybeIncorrect for the range and MachineApplicable for Wrap. The compiled replacements matched the JSON edits byte for byte. The range printed Some(2) both times. Wrap changed from Some(2) to Some(99). This is a local toolchain result, independent of the source pin.

Keep review-only. Reconsider when the replacement resolves to Iterator::find_map and differential tests also cover borrow and consumption changes. No rule, count or performance change.
