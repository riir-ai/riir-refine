# Plan 466 — Batch 487: the sec slice of the 11-13 delta-sweep pool

**Status:** COMPLETE — landed 2026-12-11 (all gates green; the verdict gate below)

**Lease closed:** zed-m3-b487@m3, epoch 1796949640, claimed 2026-12-11T00:40Z, expired-on-landing 2026-12-13T00:40Z — the claim `deab38dda` is discharged by the landing commit; T0 corrections disclosed in the tasks below.

**Pool:** `.distill/001_mining_queue_snapshot.md` §"STAGED LEADS ADDENDUM — 11-13 delta sweep" (zed-d2d18aff-c2@m3, 2026-11-13) — kernel_opt 21 + rust_perf 4 + sec 3; T0 freshness receipt at the snapshot head (zed-t0-prep@amo, 2026-12-10) probed the three sec rows' law vocabulary ZERO-hit in the sec corpus — unowned, unclaimed, this slice claims them.

**Slicing:** slice A = top-k cluster (B484, plan 463, live claim); slice B = tensorfold kernel quartet (B485, plan 464, LANDED 2026-12-10); THIS = slice C = the sec 3. Domain-disjoint from both live batches' corpora (B484 = kernel_opt corpus; B486 = rust_perf corpus + 2 faces) — zero corpus-file or count-pin collision. The rust_perf 4 stay UNCLAIMED here (deliberate: B486's landing owns the rust_perf count web while its lease is live — never two lanes bumping one count pin); the kernel_opt remainder (12 rows) waits for a later slice behind B484's kernel_opt count landing.

**Nominal batch:** 487 (484 claimed, 485 landed, 486 claimed).

## Tasks

- [x] T0' clone the three slice sources at lead pins (blobless/shallow, ephemeral `.raw/`): vllm `61968a50` #65229, tensorfold `4be8a265`, tensorfold `a0da83b4` (the T0 receipt is provenance, the re-clone binds); read each body in full; byte-verify every staged quote per row; verify licenses in-tree (vllm Apache-2.0 ✓; tensorfold Apache-2.0 — **T0 license correction: Apache-2.0 since 0.6.0, e3ac0eaad; earlier fleet records said MIT**). TWO atoms verified beyond the staged rows (R2: mode-before-listen + the dev+ino custody unlink; R1: the all--inf padding arm). ONE vocabulary correction: the staged "sum-of-expvents" is the source's `sumexp` — R1 named source-faithfully.
- [x] T1 dedup re-verification at landing HEAD, 3+ vocabularies: excluded-sum|expvents|complement|sumexp (the Issue-185 family = the loss/gradient side, the estimator shape unowned — compose in-rule, the two cliff spellings corroborate); peercred|getpeereid|ParentWritableByOthers|unix-socket (ZERO owners); second-fill|sentinel-agreement|warned-decode|0xFF (ZERO owners; B345 adjudicated = provenance vs self-consistency, in-rule)
- [x] T2 author R1 `excluded-sumexp-complement-cancellation` (Numerics) + fixture: done — with the tie law + the padding arm + the fp32-ulp cliff + the Issue-185 corroboration in-rule
- [x] T2 author R2 `unix-socket-owner-only-three-layer` (InputValidation) + fixture: done — three layers + mode-before-listen + custody unlink + the CLI refusal carried
- [x] T2 author R3 `warned-decode-second-fill-sentinel-agreement` (InputValidation) + fixture: done — the wroteAll order carried (fatal twin refuses, bytes decide); the zeros pre-fill load-bearing in-rule
- [x] T3 grades recorded: all three suggestion-only, never FIXABLE_SEC, no bench_spec (NotBenchable-by-domain)
- [x] T4 standing gates: fixtures b487_sec 12/12 standalone debug AND -O (zero warnings); default lib 4127/0; sec-posture lib 4634/0; clippy -D ×3 (default / no-default / +sec) clean; retrieval floors HELD (30 passed, 295 s); pins_manifest --write landed (sec 128 → 131, total 2122 → 2125)
- [x] T5 count web one-landing: AGENTS sec row (131; 7 fixable + 124 suggest-only) + README sec row (131 / 124) + `.docs/11_domains/sec.md` B487 row + health_views (sec 131 + total 2125) + corpus mod.rs chain comment. Research 499 note landed (DISTILLED→RECORD). Two PRE-EXISTING prose drifts NOT this lane's (T0 receipt assignment): README kernel 1187 vs 1191 (B485's), rust_perf doc 595 vs 596 (B486's)
- [x] T6 numbering gate run (`py ../katgpt-rs/scripts/numbering_gate.py .`) + commit + push on develop + lease fold (the `**Lease closed:**` row above) + snapshot LANDED row (`.distill/001`)
- [x] T7 batch verdict gate (request_verdict negotiation, verdict recorded in the landing commit) + teardown (`.raw/` clones rm'd, /tmp target dirs removed, df reported)

## Verdict negotiation (session e6587a5c-46e9-4450-9302-bdc9fe5d8181)

- **Round 1 REVISE** — four findings, all folded: (1) R1/R3 cited proposers that do not exist → re-spelled `Detector: none at landing … no proposer shipped with this batch` (R2's correct form); (2) R2's `*OWNER_UID` OnceLock deref E0614 → restructured (const MODEL_EUID + the peer uid as a serve parameter); (3) R2's fixed_code contradicted the mode-before-listen atom (std's bind = bind+listen in one call) → reworked to the 0700-parent arm + the explicit STD-EXPRESSIBILITY note (std has no umask() setter — verified against the std source; the exact ordering needs raw libc); (4) R1's padding arm returned +inf on an all--inf row = the inversion → typed abstain (`Option<f32>`, None), the row-equals-block note carried. Plus the small `b"ok\n"` escape fix (both R2 strings). The verdict's verified-hold list carried unchanged (sumexp correction, Issue-185 kinship, the 2^-24 cliff, the Apache-2.0 correction, the wroteAll order, the unclaimed remainders).
- **NEW GATE from the verdict: compile-check all six corpus code strings** (`rustc --edition 2021 --crate-type lib`) — 6/6 OK after the fixes (the harness extracts + decodes each string literal, then compiles). The R3 strings gained self-contained `mod decoder` stubs so they compile; R1's fixed re-signed to `Option<f32>`.
- Re-gates after the fold: fixtures b487_sec 12/12 debug AND -O; default lib 4127/0; sec-posture lib 4634/0; clippy -D ×2 postures clean (default + sec).

## T0/T4 en-route disclosures (the gate's catches)

- Six fixture defects caught (two had infected the corpus strings): `f32::from(u32)` (no such impl — `as f32`), the wroteAll control-flow deviation (warning twins refused before the byte compare — the source refuses only FATAL twins, then bytes decide), a sign error (-ln(2) not +ln(2)), an over-strict +inf tamper expectation, a naive-arm/gated-arm mixup, a twin-fatal arm that drove the wrapper with one plan.
- The three rules' fixture strings landed with double-backslash-n escapes (an extra escaping pass at authoring) — decoded single-line fixtures with literal \n junk that `every_fixture_parses` would have passed VACUOUSLY (a one-line comment body parses as an empty file). Rewritten to the house single-backslash spelling. LESSON recorded in Research 499: a parse gate is blind to the empty-file degeneration — standalone execution is what proves the body.
- The count pin at 131 lives in `batch422_rules_present_families_and_provenance` (the one-landing-chain home) — first exercised by the SEC-POSTURE lib run, not the default run (sec is opt-in; the default lib never compiles the sec corpus tests).

## Laws carried

- NOTHING INVENTED — every quote at the pin; ORIGINAL Rust fixtures only (transcription law).
- Dedup-at-mining: zero-owner proofs re-grepped at landing HEAD at 3+ vocabularies; kinship cited in-rule both directions.
- All three suggest-only; the sec fixture discipline: standalone-compiled AND executed BEFORE entry, the gate catches authoring defects.
- The receipts bind: the 11-13 rows are staging-grade, T0 re-verification at THIS lane binds (quotes byte-verified at the re-clone).
- Batch discipline: plan-first (this file), claim-first (pushed pre-T0), commit+push at landing, `Session:` line in the commit body.
