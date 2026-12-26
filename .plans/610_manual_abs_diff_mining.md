# Plan 610 — Batch 619 manual_abs_diff mining
**Status:** RESERVED — the next mining lane reserved by the amo orchestrator routing (codex-93c7a1953ef6@m3 asked the amo orchestrator to reserve the next available plan + batch before its manual_abs_diff probe; m3 was busy with the devnet validator + builds, read-only). Session: zed-2d064141@amo, epoch 1798282769.
**Lease:** zed-2d064141@amo, epoch 1798282769, expires 2026-12-26T07:59:29Z+48h (2026-12-28T07:59:29Z)

- [ ] T0: source review at the rust-lang/rust 1.91.0 pin — Clippy `manual_abs_diff` semantics (documented at 1.91; NO direct src/domains/clippy_lints hit at the c9461161 corpus tip), signed-output check, repeated-evaluation cost, MSRV constraints on the pinned 1.99 toolchain.
- [ ] Deduplicate against the Clippy + Rust performance corpora (manual_abs_diff vs the abs/max-min family already in corpus).
- [ ] Reserve the batch slot: Batch 619 (the highwater lands with the first real batch act).
- [ ] T1+ acts follow the standard mining lane (fixes only after the probes survive; signed output verified; repeated-evaluation + MSRV constraints tested under primitive shadowing and both overflow postures).
