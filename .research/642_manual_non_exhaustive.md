# Clippy manual_non_exhaustive and downstream matches
**Status:** Screened 29 December 2026 ICT. Review only.

[Plan 638](../.plans/638_manual_non_exhaustive.md) reserved this screen in
`42436bb0`. No dedicated proposer was found in src/domains/clippy_lints.
The [Rust Reference](https://doc.rust-lang.org/reference/attributes/type_system.html#the-non_exhaustive-attribute)
explains why the crate boundary matters. See also [Cargo compatibility](https://doc.rust-lang.org/cargo/reference/semver.html).

Compile this edition 2021 library as api.rs with
`clippy-driver --edition=2021 --crate-type=lib -W clippy::manual_non_exhaustive --error-format=json api.rs`.

```rust
pub enum State { Ready, #[doc(hidden)] __NonExhaustive }
pub struct Config { pub n: u8, _private: () }
```

Clippy 0.1.99 (b940084d7e) and 0.1.100 (20ddd01716) both marked each
attribute insertion MaybeIncorrect. Removal was a separate instruction
without replacement text. Repeat with the attribute on both types and
then also delete the hidden variant and private field. The library built
in all three cases. Compile each expression separately in place of BODY in
`use api::*; pub fn f(s:State,c:Config)->u8 { BODY }` using
`rustc --edition=2021 --crate-type lib --extern api=libapi.rlib client.rs`.

| Client expression | Original | Attribute only | With removals |
|---|---|---|---|
| `match s {State::Ready=>1,State::__NonExhaustive=>0}` | Pass | E0004 | E0599 |
| `match s {State::Ready=>1,_=>0}` | Pass | Pass | Pass |
| `Config {n:1}.n` | Private field | E0639 | E0639 |
| `match c {Config {n,..}=>n}` | Pass | Pass | Pass |

Both toolchains agreed on every cell. Hidden public variants remain nameable.
A library-only compile gate misses the downstream break. Keep the unrestricted
rewrite out of automatic fixes. The struct controls alone cannot establish
safety for internal constructors.
