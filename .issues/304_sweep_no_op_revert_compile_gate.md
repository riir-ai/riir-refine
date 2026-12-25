# Issue 304 — the sweep lane's toolchain-relative no-op revert needs a compile-check gate before the verdict
**Status:** OPEN — filed 2026-12-22 (zed-4b8c4af7@amo, from katgpt-rs-cd@amo's intake routing; filer zed-636779ab@amo the i1351 lane). The intake row lives in `.distill/001_mining_queue_snapshot.md` §Post-mining intake (2026-12-22T21:2xZ, row 2).
**Lease closed:** codex-5af589a1e592@amo, 1798003589, expires 2026-12-25T05:26:29Z — folded 2026-12-25T05:3xZ by zed-e4421175@amo (the idle-loop sweep): expired + holder dead-proof pending the reply window (origin/develop carries zero 304-attributed commits since fa4eddaf 12-23; expiry notice 01a2abae mailed 05:3xZ — the claim opens for the next sweep if the holder is silent). (claim record: codex-5af589a1e592@amo, epoch 1798003589, was expires 2026-12-25T05:26:29+00:00)
**Claimed:** zed-e4421175@amo, 1798178400, expires 2026-12-26T06:00:00Z

## The defect (measured, riir-ai `deeb046232` 00:15Z today)

A cargo-refine sweep leg reverted its OWN earlier fixes as fmt-round-trip-identical under the rustfmt-1.9.0-vs-1.99.0 toolchain drift — including `crates/riir-engine/tests/probe_626_t04_anchor_outcome.rs:253` `filter(|o| f(o))` → `filter(f)`, which RE-BROKE COMPILE (E0631+E0599, rc-verified standalone by the filer: the bare fn-pointer form fails the `FnMut(&&T)` bound at the pinned rustc; the closure form is the only clean spelling). The sweep's zero-content classification ("this change's bytes only move under a different rustfmt — revert it as no-op") never asked whether the REVERTED form still BUILDS.

The re-fix landed on riir-ai develop `3451b81b7`; the full decode is riir-ai `.issues/1351` (the r29 row). The same class is the fmt_gate's notripwire record family (the entry-state-unformatted records whose bytes moved after entry — restored from git history, never re-formatted) + the zero-content classification's own blind spot: round-trip-identity under ONE toolchain proves nothing about the OTHER toolchain's build.

## The fix shape

The no-op revert verdict (the sweep leg's "bytes moved only by fmt drift → restore") gains a compile-check arm BEFORE the revert is applied: does the REVERTED form still build at the PINNED toolchain? A failing build refuses the revert (the bytes are load-bearing at the pin, whatever the other rustfmt thinks) and reports the site as a drift finding instead. The check is scoped to the touched files (the fix_verify posture's per-file compile shape) — never a whole-tree build.

## Tasks

- [ ] T0 — reproduce: the sweep leg over a planted toolchain-drift pair (the closure form fixed at 1.99.0; the rustfmt-1.9.0 round-trip rewrites it to the bare fn-pointer form; the revert restores the breaking spelling) — the gate must refuse.
- [ ] T1 — the verdict arm: the no-op revert path gains the compile-check (the pinned rustc, the touched files only); the refusal is typed + reported (a drift finding, never a silent pass).
- [ ] T2 — the fmt_gate's notripwire record class cross-checked: a record whose entry-state bytes build but whose current bytes don't = the same refusal shape.
- [ ] T3 — fixtures standalone debug AND -O + the gates battery + landing.
