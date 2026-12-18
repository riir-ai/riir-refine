# Clippy byte and character access
**Status:** Review only. Both suggestions can change method dispatch.

[Plan 567](../.plans/567_clippy_byte_and_char_access.md) was claimed in
`aacf2b89`. Neither lint name appeared at `417d185a5` in Rust sources,
the intake queue, prior plans or research. This is independent of the
hardware batch. No rule IDs are allocated.

## Reproduce

With Clippy 0.1.99 and rustc 1.99.0 (b940084d7), save this as before.rs.
Run `clippy-driver --edition 2024 --error-format=json before.rs`.
For each named lint alone, then together, apply only its MachineApplicable
child spans in descending byte order. There are two replacements per lint.
Compile each variant and the original with `rustc --edition 2024` at
`-Copt-level=0` and `-Copt-level=3`. Run each binary.

```rust
#![warn(clippy::bytes_nth, clippy::chars_next_cmp)]
fn control(s: String) {
    println!("control {:?} {}", s.bytes().nth(1), s.chars().next() == Some('🦀'));
}
fn shadow(s: String) {
    trait Shadow {
        fn starts_with(&self, _: char) -> bool { false }
    }
    impl Shadow for String {}
    trait Lookup: Sized { fn as_bytes(self) -> Vec<u8> { vec![42,42] } }
    impl Lookup for &&String {}
    let t = &&s;
    println!("shadow {:?} {}", t.bytes().nth(1), s.chars().next() == Some('🦀'));
}
fn main() {
    for s in ["", "abc", "🦀ไทย"] {
        control(s.to_owned());
        shadow(s.to_owned());
    }
}
```

Both optimization levels agreed across eight runs. The control always
printed the byte and predicate pairs `None false`, `Some(98) false` and
`Some(159) true`. The original shadow function matched the control.

| Edit | Shadow result |
| --- | --- |
| bytes_nth | All three byte results became Some(42), even on empty input. |
| chars_next_cmp | The last predicate became false. |
| Both | Both changes occurred together. |

[Receiver lookup](https://doc.rust-lang.org/reference/expressions/method-call-expr.html)
checks candidates in order. At `&&String`, the new `t.as_bytes()` resolves
to Lookup before dereferencing to String. At String, Shadow supplies
`starts_with` before dereferencing to str. All edited variants compile.
Require evidence of the replacement method's identity before reconsidering
either automatic edit. A parse or compilation check alone misses both.

Independent reviewer fallback agreed to keep both edits review-only after
checking the four diagnostic spans and the fixture.
