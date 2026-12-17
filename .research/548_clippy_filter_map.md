# Clippy identity filtering can select an inherent method
**Status:** NEGATIVE · [Plan 548](../.plans/548_clippy_filter_map.md) · 2026-12-17

The queue source pin was rust-clippy 56931712712139c28551fa8737ee38ffc35f4557.
The evidence below comes from installed Clippy 0.1.99 (b940084d7e), independently of that pin.
The existing filter_map_bool_then and map_flatten entries target different expressions.

Run `clippy-driver --edition=2024 probe.rs -o before --error-format=json`.
Apply only MachineApplicable replacement spans in descending byte order.
Compile the result with `rustc --edition=2024 after.rs -o after` and compare stdout.

```rust
struct Trace(std::option::IntoIter<Option<i32>>);
impl Iterator for Trace {
 type Item = Option<i32>;
 fn next(&mut self)->Option<Self::Item>{self.0.next()}
}
impl Trace { fn flatten(self)->std::option::IntoIter<i32>{Some(99).into_iter()} }
fn main(){
 println!("{:?}", Trace(Some(Some(7)).into_iter()).filter_map(|x| x).next());
 println!("{:?}", [Some(7)].into_iter().filter_map(|x| x).next());
 println!("{:?}", [7].into_iter().filter_map(|x| Some(x+1)).next());
 println!("{:?}", [7].into_iter().filter_map(|x| (x>0).then_some(x+1)).next());
}
```

Both identity calls received MachineApplicable `flatten()` replacements.
The first output changed from Some(7) to Some(99). The inherent method wins
method lookup. The array control retained Some(7). The unconditional Some
closure drew map advice without a replacement span. The conditional closure
drew no such advice. Both retained Some(8).

Decline automatic edits. Compilation alone accepted the wrong value.
Reopen only with evidence that the replacement resolves to the intended
iterator method and preserves the required result type. Keep the shadowing
case as a negative control. No rule, count change or performance claim.
