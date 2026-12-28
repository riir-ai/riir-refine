# Plan 610 — Batch 619 manual_abs_diff mining
**Status:** COMPLETE — LANDED 2026-12-28 (the re-claim lane's landing commit; T1–T2 + gates all green same session). Session: zed-sweep4090@4090, epoch 1798457014.
**Lease closed:** zed-sweep4090@4090, 1798457014, was expires 2026-12-30T03:03:34Z — folded at the landing: the corpus atom + proposer + FIXABLE_LINTS + lint_level membership + count web + pins/score/freeze gates all landed (see below). (claim record: zed-sweep4090@4090, epoch 1798457014, was expires 2026-12-30T03:03:34Z; prior reservation: zed-2d064141@amo, epoch 1798282769, was expires 2026-12-28T10:59:29Z — lapsed unworked, T0 stood)

- [x] Reserve the batch slot: Batch 619 — the highwater landed at reservation (610).

## T0 probe results (the m3 diagnostic, key refine610-absdiff, recorded 2026-12-26)
**amo db5d69b3 exit 0, Clippy 1.99.0, edition 2021, clippy.toml msrv matrix (one compiler):** `manual_abs_diff` fires **exactly once** on pure `u8` (`if a > b { a - b } else { b - a }`); **absent at 1.59.0** (two `incompatible_msrv` warnings on the explicit `abs_diff` controls); present at 1.60.0 and 1.99.0 — the MSRV gate is 1.60 (the corpus's pinned 1.91 is inside the window, so the lint applies fleet-wide). **No suggestion** on the same-type `i8 -> i8` shape or repeated `take(&Cell<u8>)` calls — the lint is unsigned-subtraction-shaped. **Arithmetic stage (c95f6f5e): PASS** — 65,536 u8 pairs per overflow-checks yes/no; the Cell counterexample recorded (initial 1, take increments returning old, b=5 yields original 3, naive rewrite 4) — a counterexample to blind syntax rewriting, NOT a Clippy misfire: the signed/repeated-evaluation shapes are exactly where the automatic edit breaks. An earlier job failed at diagnostics; superseded by db5d69b3.

- [x] T0: source review — the probe matrix above (signed-output + repeated-evaluation + MSRV all measured by the diagnostic; the pinned-source read + primitive-shadowing tests remain before any fix lands).
- [x] Dedup: no `src/domains/clippy_lints` hit at c9461161; the abs/max-min family carries no manual_abs_diff row — no dedup collision; a new rule row is available if the T1 probes hold.
- [x] T1: pinned-source read (`abs_diff` semantics at the 1.91 std surface) + primitive-shadowing tests + both overflow postures on the u8-only shape.
- [x] T2: the rule row (u8-only, MSRV 1.60+) + corpus + count web, IF T1 holds.
- [x] Landing gates + docs (per the m3 lane's confirmation: this lane owns the landing).
