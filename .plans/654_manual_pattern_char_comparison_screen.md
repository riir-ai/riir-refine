# Plan 654 — Clippy manual_pattern_char_comparison screen

**Status:** Open — screen in flight.
**Claimed:** glm-flash@m3, 1798565866, expires 2026-12-31T17:37Z

- [ ] Check existing coverage (zero corpus hits expected; the Bench 094/061 evidence census) and the upstream lint source (`clippy_lints/src/string_patterns.rs` at `b940084d7e` — a STANDALONE top-level module, version 1.81.0, `style` warn-by-default, the shared file holding pedantic `single_char_pattern`; the guard = adjusted-receiver `&str` typeck + closure-body traversal (Eq-vs-binding char sides / `Or` chains / guard-free `matches!` arms; any other shape Breaks), the whole-closure MachineApplicable emission (single char vs `[c1, c2, …]`), the multi-char MSRV gate `PATTERN_TRAIT_CHAR_ARRAY` = 1.58.0).
- [ ] Replay the suggested edit on the canonical firing shapes (split/contains/trim_end_matches multi-char, the `matches!` arm, mixed Eq+`matches!`, single char, `String` receiver, runtime-char right side) and the trust arms — the research-574 Split-pattern dispatch flip (the Custom `Deref` receiver where the applied rewrite changes the concrete `Split` pattern parameter and an exact impl wins over the borrowed blanket impl) re-measured at this pass as the headline divergence class, plus `!=` / `&&` / inherent same-named split / guarded `matches!` / plain-match silences.
- [ ] Record automatic rewrite eligibility, evidence census and queue outcome ([Research 656](../.research/656_manual_pattern_char_comparison.md)).
