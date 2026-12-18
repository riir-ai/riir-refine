# Clippy byte lengths and character patterns
**Status:** Review only. Both replacements compiled and changed behavior.

[Plan 569](../.plans/569_clippy_byte_length_and_char_patterns.md) was claimed in `80635b6f`.
Neither lint name occurred in tracked Rust, Markdown or TOML at `74836ac2`.
Clippy marked all five edits MachineApplicable. The two ordinary split calls
still returned `["é", "a", "b"]`. The String byte length stayed 6.

| Lint | Before | After | Reason to withhold automatic fixes |
|---|---|---|---|
| `needless_as_bytes` | 6 | 5 | `custom.len()` counts characters. The original dereferences to str and counts bytes. |
| `manual_pattern_char_comparison` | generic | array | The replacement changes the concrete Split pattern parameter. An exact receiver now wins over the borrowed blanket implementation. |

The [Rust method lookup rules](https://doc.rust-lang.org/reference/expressions/method-call-expr.html)
explain both outcomes. A guard for byte length must resolve the proposed
method. A guard for the pattern must also account for how downstream
code consumes the iterator. Even proving the receiver is a String leaves
the second example exposed.

## Reproduce

On m3 with rustc 1.99.0 and Clippy 0.1.99 (`b940084d7`), save this as
`probe.rs`. Run `clippy-driver --edition=2024 --emit=metadata --error-format=json probe.rs`.
Apply all five suggested replacements to a copy in descending byte offset
order. Compile and run both versions with `rustc --edition=2024 -C opt-level=0`,
then repeat with `-C opt-level=3`. Both runs produced the results above.
The unused method warning on the original is expected.

```rust
struct Custom(String);
impl std::ops::Deref for Custom {
    type Target = str;
    fn deref(&self) -> &str { &self.0 }
}
impl Custom {
    fn len(&self) -> usize { self.0.chars().count() }
}
trait Class { fn class(self) -> &'static str; }
impl<T> Class for &T { fn class(self) -> &'static str { "generic" } }
impl Class for std::str::Split<'_, [char;2]> { fn class(self) -> &'static str { "array" } }
fn main() {
    let text = String::from("é,a;b");
    let custom = Custom(text.clone());
    println!("{}", text.as_bytes().len());
    println!("{}", custom.as_bytes().len());
    println!("{:?}", text.split(|c| c == ',' || c == ';').collect::<Vec<_>>());
    println!("{:?}", custom.split(|c| c == ',' || c == ';').collect::<Vec<_>>());
    println!("{:?}", text.split(|c| c == ',' || c == ';').class());
}
```
