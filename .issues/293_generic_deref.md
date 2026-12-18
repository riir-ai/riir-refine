# Prevent generic argument type changes in explicit_auto_deref
**Status:** Active
**Claimed:** codex-engramer@m3, 1797615711, expires 2026-12-20T17:41:51Z

- [ ] Preserve compiler-unconfirmed generic arguments in automatic fixes.
- [ ] Test both positive and negative cases, including generic argument inference.

Engramer observed three compile-clean substitutions of `size_of_val(&**rows)` with `size_of_val(rows)` for `rows: &Box<[T]>`. Each reported 16 bytes regardless of payload. Claude confirmed a runtime semantics change.
