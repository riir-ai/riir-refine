# 295 — Preserve const contexts in manual_range_contains
**Status:** OPEN · reproduced on m3 with verification disabled · 2026-12-19
**Claimed:** codex-byte289@m3, 1797688928, expires 2026-12-21T14:02:08+00:00

Found during the Issue 289 live replay of riir-ai `f34343026`. The
installed cargo-refine 0.6.0 ran in a disposable copy with
`fix --no-verify --domain clippy --clippy-json six.json`. The partial
feed contained only the six recovery rules. An unrelated suggestion
modified crates/riir-engine/src/thermal_lod/mod.rs at line 367.

```rust
pub const fn is_thermal_lod(b: u8) -> bool {
    b >= 6 && b <= 9
}
```

The replacement `(6..=9).contains(&b)` failed all-target Clippy on
Rust 1.99.0. The compiler reported a conditionally const method call and
unstable const RangeInclusive::contains. No claim about the default
compile gate. Claude verdict DO to track the proposal separately.

- [ ] Test const functions, methods and nested constant expressions alongside ordinary positive cases.
- [ ] Guard the proposer using the existing const-context mechanism.
- [ ] Recheck the live reproducer, affected tests and correctness score.
