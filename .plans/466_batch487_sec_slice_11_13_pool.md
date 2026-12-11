# Plan 466 — Batch 487: the sec slice of the 11-13 delta-sweep pool

**Status:** open — claim pushed pre-T0; slice C = sec pool (3 rows) of the 11-13 staged pool

**Claimed:** zed-m3-b487@m3, 1796949640, expires 2026-12-13T00:40Z

**Pool:** `.distill/001_mining_queue_snapshot.md` §"STAGED LEADS ADDENDUM — 11-13 delta sweep" (zed-d2d18aff-c2@m3, 2026-11-13) — kernel_opt 21 + rust_perf 4 + sec 3; T0 freshness receipt at the snapshot head (zed-t0-prep@amo, 2026-12-10) probed the three sec rows' law vocabulary ZERO-hit in the sec corpus — unowned, unclaimed, this slice claims them.

**Slicing:** slice A = top-k cluster (B484, plan 463, live claim); slice B = tensorfold kernel quartet (B485, plan 464, LANDED 2026-12-10); THIS = slice C = the sec 3. Domain-disjoint from both live batches' corpora (B484 = kernel_opt corpus; B486 = rust_perf corpus + 2 faces) — zero corpus-file or count-pin collision. The rust_perf 4 stay UNCLAIMED here (deliberate: B486's landing owns the rust_perf count web while its lease is live — never two lanes bumping one count pin); the kernel_opt remainder (12 rows) waits for a later slice behind B484's kernel_opt count landing.

**Nominal batch:** 487 (484 claimed, 485 landed, 486 claimed).

## Tasks

- [ ] T0' clone the three slice sources at lead pins (blobless/shallow, ephemeral `.raw/`): vllm `61968a50` #65229, tensorfold `4be8a265`, tensorfold `a0da83b4` (the T0 receipt is provenance, the re-clone binds); read each body in full; byte-verify every staged quote per row; verify licenses in-tree (vllm Apache-2.0, tensorfold MIT)
- [ ] T1 dedup re-verification at landing HEAD, 3+ vocabularies over the sec corpus (+ rust_perf/kernel_opt spot): excluded-sum | expvents | complement cancellation | subtract the max's own term; peercred | getpeereid | unix socket owner | parent-dir writable; second fill | sentinel agreement | decode twice | warning-masks-fatal; zero owner of each axis, kinship cited in-rule both directions
- [ ] T2 author R1 `excluded-sum-expvents-complement-cancellation` (Numerics) + ORIGINAL Rust fixture: never form the full softmax/LSE-family sum then subtract the max's own term — the complement mass is the quantity of interest and vanishes below an fp32 ulp of 1.0 (~6e-8), which a confident drafter reaches routinely; compute the EXCLUDED sum directly; the tie fix carried (excluding by VALUE zeroes every entry tied for the max — add back all but one); kinship B352 Numerics family + katgpt-core softmax_fix + the Issue-185 monotone-collapse law (compose, never merge)
- [ ] T2 author R2 `unix-socket-owner-only-peercred-three-layer` (InputValidation) + fixture: a local unix socket is owner-only in THREE layers — refuse an existing path, refuse a parent dir writable-by-others unless sticky, verify each peer's uid (SO_PEERCRED / getpeereid); socket permissions are a SECOND layer, never a substitute for keys; the loopback-is-not-owner clause carried
- [ ] T2 author R3 `warned-decode-second-fill-sentinel-agreement` (InputValidation) + fixture: after a warned decode, re-decode over a second fill pattern (zeros, then 0xFF) and refuse unless both passes agree — a codec can mask a fatal error as a warning and return success over rows never written; kinship untrusted-download-verify-then-atomic-install (B345, verify-before-promote family — THIS is verify-by-double-decode sentinel, a new detector shape), adjudicated in-rule
- [ ] T3 grades recorded per rule (all three suggestion-only, never FIXABLE_SEC — the post-B325 posture); no bench_spec (NotBenchable-by-domain: cancellation/permission/sentinel wins have no validator host)
- [ ] T4 standing gates: fixtures standalone debug AND -O (fixtures/b487_sec_fixtures.rs); `cargo test --lib` green (sec + default); clippy −D postures; retrieval floors at the default posture; `py scripts/pins_manifest.py --write` (corpus moved 128 → 131)
- [ ] T5 count web one-landing (AGENTS sec count, README, `.docs/11_domains/sec.md`, health_views sec + total, corpus mod.rs header); Research 499 note (DISTILLED — T0 verification + grades + landing lineage)
- [ ] T6 numbering gate (`py ../katgpt-rs/scripts/numbering_gate.py .`) + commit + push on develop (conventional `feat:` prefix, `Session:` line in the body) + lease fold (`**Lease closed:**` row) + snapshot LANDED row
- [ ] T7 batch verdict gate (request_verdict negotiation, verdict recorded in the landing commit) + teardown (`.raw/` clones rm'd, /tmp target dirs removed, df reported)

## Laws carried

- NOTHING INVENTED — every quote at the pin; ORIGINAL Rust fixtures only (transcription law).
- Dedup-at-mining: zero-owner proofs re-grepped at landing HEAD at 3+ vocabularies; kinship cited in-rule both directions.
- All three suggest-only; the sec fixture discipline: standalone-compiled AND executed BEFORE entry, the gate catches authoring defects.
- The receipts bind: the 11-13 rows are staging-grade, T0 re-verification at THIS lane binds (quotes byte-verified at the re-clone).
- Batch discipline: plan-first (this file), claim-first (pushed pre-T0), commit+push at landing, `Session:` line in the commit body.
