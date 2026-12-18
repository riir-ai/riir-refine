# String receiver changes in Clippy suggestions
**Status:** Closed — review only for string_extend_chars and chars_last_cmp.

[Plan 566](../.plans/566_clippy_string_methods.md) examined two lints
absent from the prior Rust sources, plans, research and mining queue at
`87383909`. Clippy 0.1.99 and rustc 1.99.1 (58cf8f9c3), edition 2024.

## Reproduce

Save as before.rs. Run `clippy-driver --edition 2024 --error-format=json before.rs`.
For each lint separately, then both together, apply its two MachineApplicable
spans from the diagnostic children in descending byte order. Compile each
variant and the original with `rustc --edition=2024 -Copt-level=0` and again
with `-Copt-level=3`. Compare stdout.

```rust
#![warn(clippy::string_extend_chars, clippy::chars_last_cmp)]
fn control(s: String) {
    let mut out = String::from(">");
    out.extend(s.chars());
    println!("control {out} {}", s.chars().last() == Some('🦀'));
}
fn shadow(s: String) {
    trait Shadow {
        fn push_str(&self, _: &str) { println!("trait"); }
        fn ends_with(&self, _: char) -> bool { false }
    }
    impl Shadow for String {}
    let mut out = String::from(">");
    out.extend(s.chars());
    println!("shadow {out} {}", s.chars().last() == Some('🦀'));
}
fn main() {
    for s in ["", "abc", "ไทย🦀"] {
        control(s.to_owned());
        shadow(s.to_owned());
    }
}
```

## Observations

All eight builds ran. For each variant the two optimization levels agreed.
Both control outputs and shadow outputs originally agreed on all inputs
apart from the label. The controls stayed unchanged throughout.

| Edit in shadow | Output change |
|---|---|
| `out.push_str(&s)` | Prints trait even for empty input. The buffer stays at > for both nonempty inputs. |
| `s.ends_with('🦀')` | The Unicode case changes from true to false. |
| Both | Both changes occur together. |

The [Rust Reference on method lookup](https://doc.rust-lang.org/reference/expressions/method-call-expr.html)
explains the order. A shared String reference is searched before its mutable
reference and before dereferencing to str. Both trait methods therefore
win. A compile-only guard accepts the edits. Require proof of the intended
callee before admission. No corpus entry, retrieval change or speed claim.
