# Removing Map exposes custom Iterator overrides
**Status:** Review only · [Plan 551](../.plans/551_clippy_map_all_any_identity.md) · 2026-12-17

No map_all_any_identity entry matched under src. The [pinned lint](https://github.com/rust-lang/rust-clippy/blob/56931712712139c28551fa8737ee38ffc35f4557/clippy_lints/src/methods/map_all_any_identity.rs) checks both original calls against Iterator and recognizes an identity predicate. Even with trait dispatch guaranteed, removing the adapter can change which implementation runs.

Save as probe.rs. Run `clippy-driver --edition=2024 probe.rs -o before --error-format=json 2>log`.

```rust
#![warn(clippy::map_all_any_identity)]
struct Wrap(std::ops::Range<i32>);
impl Iterator for Wrap {
    type Item = i32;
    fn next(&mut self) -> Option<i32> { self.0.next() }
    fn any<F: FnMut(i32) -> bool>(&mut self, f: F) -> bool {
        println!("any");
        self.0.any(f)
    }
    fn all<F: FnMut(i32) -> bool>(&mut self, f: F) -> bool {
        println!("all");
        self.0.all(f)
    }
}
fn check(x: i32) -> bool { print!("{x} "); x < 2 }
fn main() {
    println!("{}", (1..4).map(check).all(|v| v));
    println!("{}", (1..4).map(check).any(|v| v));
    println!("{}", Wrap(1..4).map(check).all(|v| v));
    println!("{}", Wrap(1..4).map(check).any(|v| v));
}
```

Clippy 0.1.99 marked all four edits MachineApplicable. Apply the JSON spans in descending byte order to produce after.rs, replacing each map and reduction pair with `all(check)` or `any(check)`. Compile with `rustc --edition=2024 after.rs -o after`.

Before and after, all tested 1 and 2 and returned false. Any tested 1 and returned true. The range control printed identical output. Only the rewritten Wrap calls printed the extra lines `all` and `any`, respectively. Comparing only the booleans and predicate traces would miss both effects. Require proof that the receiver implementation preserves observable behavior before automating. No entry or batch number consumed.
