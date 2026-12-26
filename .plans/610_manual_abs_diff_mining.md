# Plan 610 — Batch 619 manual_abs_diff mining
**Status:** RESERVED — the next mining lane reserved by the amo orchestrator routing (codex-93c7a1953ef6@m3 asked the amo orchestrator to reserve the next available plan + batch before its manual_abs_diff probe; m3 was busy with the devnet validator + builds, read-only). Session: zed-2d064141@amo, epoch 1798282769.
**Claimed:** zed-2d064141@amo, 1798282769, expires 2026-12-28T10:59:29Z

- [ ] T0: source review at the rust-lang/rust 1.91.0 pin — Clippy `manual_abs_diff` semantics (documented at 1.91; NO direct src/domains/clippy_lints hit at the c9461161 corpus tip), signed-output check, repeated-evaluation cost, MSRV constraints on the pinned 1.99 toolchain.
- [ ] Deduplicate against the Clippy + Rust performance corpora (manual_abs_diff vs the abs/max-min family already in corpus).
- [ ] Reserve the batch slot: Batch 619 (the highwater lands with the first real batch act).
- [ ] T1+ acts follow the standard mining lane (fixes only after the probes survive; signed output verified; repeated-evaluation + MSRV constraints tested under primitive shadowing and both overflow postures).

## T0 probe results (the m3 diagnostic, key refine610-absdiff, recorded 2026-12-26)
**amo db5d69b3 exit 0, Clippy 1.99.0, edition 2021, clippy.toml msrv matrix (one compiler):** `manual_abs_diff` fires **exactly once** on pure `u8` (`if a > b { a - b } else { b - a }`); **absent at 1.59.0** (two `incompatible_msrv` warnings on the explicit `abs_diff` controls); present at 1.60.0 and 1.99.0 — the MSRV gate is 1.60 (the corpus's pinned 1.91 is inside the window, so the lint applies fleet-wide). **No suggestion** on the same-type `i8 -> i8` shape or repeated `take(&Cell<u8>)` calls — the lint is unsigned-subtraction-shaped. **Arithmetic stage (c95f6f5e): PASS** — 65,536 u8 pairs per overflow-checks yes/no; the Cell counterexample recorded (initial 1, take increments returning old, b=5 yields original 3, naive rewrite 4) — a counterexample to blind syntax rewriting, NOT a Clippy misfire: the signed/repeated-evaluation shapes are exactly where the automatic edit breaks. An earlier job failed at diagnostics; superseded by db5d69b3.

- [x] T0: source review — the probe matrix above (signed-output + repeated-evaluation + MSRV all measured by the diagnostic; the pinned-source read + primitive-shadowing tests remain before any fix lands).
- [x] Dedup: no `src/domains/clippy_lints` hit at c9461161; the abs/max-min family carries no manual_abs_diff row — no dedup collision; a new rule row is available if the T1 probes hold.
- [ ] T1: pinned-source read (`abs_diff` semantics at the 1.91 std surface) + primitive-shadowing tests + both overflow postures on the u8-only shape.
- [ ] T2: the rule row (u8-only, MSRV 1.60+) + corpus + count web, IF T1 holds.
- [ ] Landing gates + docs (per the m3 lane's confirmation: this lane owns the landing).
