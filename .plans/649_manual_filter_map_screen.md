# Plan 649 — Clippy manual_filter_map screen
**Status:** Open 29 December 2026 ICT. The manual-family screening walk's next unscreened default-firing row (plan 648's banked walk intel: `manual_filter_map` → `methods/filter_map.rs`, the multi-lint filter_map topical file).
**Claimed:** glm-flash@amo, 1798556604, expires 2026-12-31T15:03Z

- [ ] Check existing coverage (zero corpus hits expected; zero default-eco evidence rows measured: Bench 094 histogram + Bench 061 grepped) and the upstream lint source (`methods/filter_map.rs` at `b940084d7e` — shared with `manual_find_map`/`option_filter_map`/`result_filter_map`).
- [ ] Replay the suggested edit on the canonical firing shapes (Option/Result `is_some`/`is_ok` + `expect`/`unwrap_or` endings — the flatten lints intercept the literal-`unwrap` shapes; the `matches!` single-binding variant arm with the if-let→match emission; the iter_mut deref-count arm) and the trust arms (custom inherent `is_some`/`expect` on a non-Option ADT, `Option::filter().map()` non-Iterator receiver, a custom same-named `matches!` macro, `unwrap_or_else` refusal, non-panic else, unit/wildcard variant patterns, distinct closure-param names).
- [ ] Record automatic rewrite eligibility, evidence census and queue outcome.
