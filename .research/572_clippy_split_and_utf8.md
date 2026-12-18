# Clippy split limits and UTF-8 round trips
**Status:** Review only. Both edits can change dispatch while compiling successfully.

[Plan 568](../.plans/568_clippy_split_and_utf8.md) was claimed in `a5ee7d25`.
Neither lint appeared in tracked Rust, Markdown or TOML at `2a5b0c6d`.
The [Clippy example](https://rust-lang.github.io/rust-clippy/master/index.html#string_from_utf8_as_bytes)
uses a slice of the byte array. A whole-string round trip gave no diagnostic here.

## Reproduce

Use rustc 1.99.0 and Clippy 0.1.99 (`b940084d7`) on m3. Save the fixture
as `probe.rs`. Run `clippy-driver --edition=2024 --emit=metadata --error-format=json probe.rs`.
Apply the four suggested replacements in descending byte offset order to a copy.
Compile and run both versions with `rustc --edition=2024 -C opt-level=0`
and repeat with `-C opt-level=3`. Both levels gave these results.

| Lint | Applicability in JSON | String before and after | Custom before | Custom after |
|---|---|---|---|---|
| `needless_splitn` | MachineApplicable | `Some("a")` | `Some("a")` | `Some("a,b,c")` |
| `string_from_utf8_as_bytes` | MaybeIncorrect | `a,` | `a,` | `other` |

`custom.split(',')` resolves to the inherent method, whereas `splitn`
dereferences to `str`. The replacement `Some(&custom[0..2])` calls
the wrapper's range index instead of slicing bytes. Automatic edits
would need positive proof of the replacement receiver and method
or index implementation. A compile check alone accepts both changes.

```rust
struct Custom(String);
impl std::ops::Deref for Custom {
    type Target = str;
    fn deref(&self) -> &str { &self.0 }
}
impl Custom {
    fn split(&self, _: char) -> std::str::Split<'_, char> { self.0.split(';') }
}
fn main() {
    let text = String::from("a,b,c");
    let custom = Custom(text.clone());
    println!("{:?}", text.splitn(3, ',').next());
    println!("{:?}", custom.splitn(3, ',').next());
    println!("{}", std::str::from_utf8(&text.as_bytes()[0..2]).unwrap());
    println!("{}", std::str::from_utf8(&custom.as_bytes()[0..2]).unwrap());
}
impl std::ops::Index<std::ops::Range<usize>> for Custom {
    type Output = str;
    fn index(&self, _: std::ops::Range<usize>) -> &str { "other" }
}
```
