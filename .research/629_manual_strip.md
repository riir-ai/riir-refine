# A manual_strip suggestion can call a different method
**Status:** Closed. [Plan 625](../.plans/625_manual_strip_mining.md), claim `1f0547c1`. Keep unrestricted edits review-only.

The coverage report counted seven default-ecosystem hits for `manual_strip`.
No matching proposer was found in the Clippy domain. The dynamic prefix probe
reported silent in [Research 183](183_batch156_frontier_lead_pack2.md) now warns
on m3 with Clippy 0.1.99 (`b940084d7e`), edition 2024. For `s: &str` and
`p: &str`, both guarded slices `&s[p.len()..]` and `&s[..s.len()-p.len()]`
warn after `starts_with(p)` and `ends_with(p)` respectively. A literal suffix
on `&String` with `s.len()-2` stayed silent. The literal prefix below warned.
All three diagnostics had two `HasPlaceholders` spans each. A similar placeholder
appears in [Clippy 10718](https://github.com/rust-lang/rust-clippy/issues/10718).

## Reproducer

Run `clippy-driver --edition=2024 --error-format=json probe.rs`, then execute
the program before and after replacing the body of `prefix` with
`if let Some(t) = s.strip_prefix("é") { t } else { s }`.

```rust
trait Shadow {
    fn strip_prefix(&self, _: &str) -> Option<&str> { Some("shadow") }
}
impl Shadow for String {}
fn prefix(s: &String) -> &str {
    if s.starts_with("é") { &s[2..] } else { s }
}
fn main() {
    for s in ["éxé", "é", "x", ""].map(String::from) {
        println!("{:?}", prefix(&s));
    }
}
```

The original returned `"xé"`, `""`, `"x"`, `""`. The edited version returned
`"shadow"` four times. The original test resolves on `str` through dereferencing,
while the replacement resolves on `String` first. A compile gate accepts both.
A future proposer needs proof of standard method resolution, stable operands
and a fresh binding. No corpus or proposer change was admitted.
