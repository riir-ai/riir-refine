# Compiler checks for integer widths and ASCII comparison
**Status:** Complete. Plan 630 found six applicable compiler edits. Keep syntax-only expansion out of the automatic corpus.

On m3 with Rust 2024 and Clippy 0.1.99 (b940084d7e), run
`clippy-driver --edition=2024 --error-format=json probe.rs -o before`.
Apply only the suggested replacements for `manual_bits` and
`manual_ignore_case_cmp` in descending byte order. Compile with
`rustc --edition=2024 after.rs -o after` and compare stdout.

```rust
#![warn(clippy::manual_bits, clippy::manual_ignore_case_cmp)]
use std::mem::size_of;
fn width() -> usize {
    size_of::<u16>() * 8
}
fn w() -> u32 {
    (size_of::<i64>() * 8) as u32
}
fn lower(x: &str, y: &str) -> bool {
    x.to_ascii_lowercase() == y.to_ascii_lowercase()
}
fn upper(x: &str, y: &str) -> bool {
    x.to_ascii_uppercase() != y.to_ascii_uppercase()
}
fn unicode(x: &str, y: &str) -> bool {
    x.to_lowercase() == y.to_lowercase()
}
fn bytes(x: &[u8], y: &[u8]) -> bool {
    x.to_ascii_lowercase() == y.to_ascii_lowercase()
}
fn main() {
    println!("local {}", local::width());
    println!("shadow {}", shadow(&Word("ABC"), "abc"));
    let bits = 8 * size_of::<usize>();
    let pair = size_of::<(u16, u16)>() * 8;
    println!(
        "{} {} {} {} {}",
        width(),
        w(),
        bits,
        std::any::type_name_of_val(&bits),
        pair
    );
    for (x, y) in [("Rust", "rUsT"), ("É", "é"), ("", ""), ("aa", "A")] {
        println!(
            "{} {} {} {}",
            lower(x, y),
            upper(x, y),
            unicode(x, y),
            bytes(x.as_bytes(), y.as_bytes())
        );
    }
}
struct Word(&'static str);
impl std::ops::Deref for Word {
    type Target = str;
    fn deref(&self) -> &str {
        self.0
    }
}
impl Word {
    fn eq_ignore_ascii_case(&self, _: &str) -> bool {
        false
    }
}
fn shadow(w: &Word, y: &str) -> bool {
    w.to_ascii_lowercase() == y.to_ascii_lowercase()
}
mod local {
    fn size_of<T>() -> usize {
        std::mem::size_of::<T>() + 1
    }
    pub fn width() -> usize {
        size_of::<u16>() * 8
    }
}
```

All six replacements were MachineApplicable. The two executables produced
identical output. The three width edits kept the results 16, 64 and 64
on this host. The explicit u32 return used `i64::BITS`. The other two
expressions required `as usize` because [BITS has type u32](https://doc.rust-lang.org/std/primitive.u32.html#associatedconstant.BITS).
The tuple expression stayed unchanged.

The ASCII string equality, string inequality and byte-slice equality used
`eq_ignore_ascii_case`, with negation for inequality. The accented pair
remained unequal under [ASCII comparison](https://doc.rust-lang.org/std/primitive.str.html#method.eq_ignore_ascii_case)
and equal under Unicode lowercasing. Clippy left the Unicode expression alone.

Two additional substitutions on the edited source compiled and changed
the outputs. Clippy had withheld both.

- Replacing the local size function expression with `u16::BITS as usize`
  changed 24 to 16.
- Replacing the comparison in `shadow` with `w.eq_ignore_ascii_case(y)`
  changed true to false because the inherent method won dispatch.

Require resolved function and method identity and preserve the inferred
integer type. No corpus or proposer changes. The probes measure behavior
only.
