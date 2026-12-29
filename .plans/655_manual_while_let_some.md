# Plan 655 — Clippy manual_while_let_some screen

**Status:** OPEN — claim lane zed-ebfa2e3c@amo; T0 source read DONE at the pin (loops/manual_while_let_some.rs + the mod.rs wiring), probe next.
**Claimed:** zed-ebfa2e3c@amo, 1798566399, expires 2026-12-31T17:46:39+00:00

- [ ] Check existing coverage (zero corpus hits; zero default-eco evidence rows: Bench 094 histogram + Bench 061 grepped) and the upstream lint source (`clippy_lints/src/loops/manual_while_let_some.rs` at `b940084d7e` — version 1.71.0, style warn-by-default; the `vec_is_empty`/`vec_pop`/`option_unwrap`/`option_expect` diagnostic-item keys, the SpanlessEq same-recv proof, the two PopStmt arms, the multipart emission; the mod.rs from_expansion gate).
- [ ] Replay the suggested edit (`while let Some(pat) = v.pop()` + the pop-stmt deletion/placeholder) on the canonical firing shapes and the trust arms. Probe targets: different-vec silent shape (naive rewrite infinite-loops), VecDeque pop_front/back (silent + naive E0599), the same-stmt second-pop profile, expect-message removal (threads arm), non-first-stmt + macro + is_some silences, wildcard pat + field receiver firing arms.
- [ ] Record automatic rewrite eligibility (machine-applicable per upstream; the screen adjudicates whether the corpus can replay it safely — the deletion arm carries the statement-removal class), evidence census and queue outcome (no corpus change expected).

