# An inherent any changes the result of search_is_some
**Status:** Review only · [Plan 550](../.plans/550_clippy_search_is_some.md) · 2026-12-17

No search_is_some entry matched under src. The [pinned Clippy lint](https://github.com/rust-lang/rust-clippy/blob/56931712712139c28551fa8737ee38ffc35f4557/clippy_lints/src/methods/search_is_some.rs) checks the original iterator and rewrites the predicate. The [method lookup rules](https://doc.rust-lang.org/reference/expressions/method-call-expr.html) allow an inherent any to win on the new call.

Save as probe.rs and run `clippy-driver --edition=2024 probe.rs -o before --error-format=json 2>log`.

```rust
#![warn(clippy::search_is_some)]
struct Wrap(std::ops::Range<i32>);
impl Iterator for Wrap {
    type Item = i32;
    fn next(&mut self) -> Option<i32> { self.0.next() }
}
impl Wrap {
    fn any(&mut self, _: impl FnMut(i32) -> bool) -> bool { false }
}
fn main() {
    println!("{}", (1..4).find(|&x| x > 1).is_some());
    println!("{}", Wrap(1..4).find(|&x| x > 1).is_some());
}
```

Clippy 0.1.99 (b940084d7e) marked both replacements MachineApplicable. Apply the JSON spans in descending byte order, replacing each `find(|&x| x > 1).is_some()` with `any(|x| x > 1)`. Compile with `rustc --edition=2024 after.rs -o after`. Both binaries ran. The range printed true both times. Wrap changed from true to false. Require evidence the new call resolves to Iterator::any before reconsidering automation. No corpus entry or batch number consumed.
