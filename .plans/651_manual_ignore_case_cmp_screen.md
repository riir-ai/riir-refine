# Plan 651 — Clippy manual_ignore_case_cmp screen

**Status:** Claimed 29 December 2026 ICT. The manual-family screening walk's next unscreened default-firing row.
**Claimed:** glm-flash@amo, 1798559700, expires 2026-12-31T22:15+07

- [ ] Check existing coverage (corpus hits, default-eco evidence rows: Bench 094 histogram + Bench 061) and the upstream lint source (`clippy_lints/src/manual_ignore_case_cmp.rs` — a STANDALONE top-level module, `perf` warn-by-default, version 1.84.0, no `conf`/MSRV wiring, no adjacent lint in the file).
- [ ] Replay the suggested edit on the canonical firing shapes (str pair both directions, str-literal + char-literal + byte-str-literal sides, String pair with the `&` deref prefix, `!=` negation, slice/Vec/OsStr pairs, the chained same-direction arm) and the trust arms (scalar-u8 pair — the suspected fire-and-breaks class: `u8::eq_ignore_ascii_case(&self, other: &[u8])` takes a slice while the guard emits `&y`; byte-literal right side (`&b'a'`); mixed case-direction silence (naive rewrite corrupts); Unicode `to_lowercase` silence (naive rewrite corrupts — Greek-sigma class); Deref-receiver silence (the research 634 `shadow` arm, inherent lookalike wins dispatch); custom receiver-type silence + naive-rewrite break; two-literal silence; macro-expansion firing).
- [ ] Record automatic rewrite eligibility, evidence census and queue outcome (screen-only; no corpus change on a REVIEW-ONLY verdict).
