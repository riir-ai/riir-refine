# Plan 544 — gradiated/grad client-transport batch
**Status:** LANDED — Batch 549 at `0d522211d`, verified 2026-12-17 on amo. Research 544 records the source and checks.
**Lease closed:** codex-grad@m3, 1797487684, expires 2026-12-19T06:08:04Z — discharged at `0d522211d` after job `dfc6d0f3` passed.

Source: Gradiated/grad @ `151d2dd63fa730e4b1c9a2116df02b62502b1c12` (MIT, 2026-12-17; beta — pin load-bearing, T0 re-clones). Nominal batch number re-derives at claim (first-claim-wins). Expected yield 4–5 rules + 5–7 faces post-falsification, all suggestion/decision-content except R3b's benchable-shaped cell.

- [x] T0 — fresh clone `riir-refine/.raw/grad` at the pin (`--depth 1`); verify HEAD == `151d2dd63…` + LICENSE MIT at the pin; re-verify EVERY quote site in the research note at the fresh clone (R1 transport.rs:640-670; R2 the module doc :4-12 + retry block :675-690; R3 sse.rs:29-50 + lib.rs:63; R5 routing.rs consts + InfoState; R7 core/src/router.rs:1-60; the faces' sites). Anything drifted → re-anchor or drop with the reason.
- [x] T0b — re-run the dedup greps at claim HEAD (both vocabularies per candidate; the R3b entries_30 kin read; the sec HTTP-client family re-check).
- [x] T1 — adjudicate the two face-or-rule calls: R5 (background-load-vs-deadline rule vs faces-only on entries_83 + B508) and R7 (repeated-observations rule vs B402 compose). Record both directions.
- [x] T2 — R3a attacker-position call per the pre-registered demotion: argue the middlebox/proxy path concretely (the Decode error's own wording is the seed) or demote to hardening note + outbound-PR lead; record the call in the entries file.
- [x] T3 — author the entries file(s): R1 `client-redirect-same-origin-gate-bearer-never-crosses-origin` [sec, B] + R2 `keyed-post-idempotency-retry-matrix` [io/concurrency, B−] + R3a `sse-client-parser-line-cap` [sec, B−/demoted-per-T2] + R3b `incremental-parser-resumes-scan-at-last-offset` [rust_perf io, B] (+ R5/R7 per T1); faces count-neutral on their owners (per-read-timeout, agent-child/B393, sensitive_data_boundary compose, B331 reconnect face-or-rule, entries_83 singleflight, B508 compat-fallback). Verify the chosen entries slots are ABSENT at HEAD (`ls` the corpus dir — the B518 lesson).
- [x] T4 — fixtures (ORIGINAL Rust reproductions, never grad source): **R3b's fixture is pre-registered NOW per the r2 condition: chunk count × no-terminator-prefix length as the axes; bytes-scanned count as the measured quantity; the quadratic-vs-offset-carry arms over the same grid; byte-identical event streams both arms.** All fixtures run standalone `rustc` debug AND `-C opt-level=3`, zero warnings; the R3b benchable-shaped cell: pre-register bars before the run (keep-as-decision-content fallback if the validator can't host it).
- [x] T5 — Formatting, numbering, lease lint and allocation checks passed. The compiled dump matched the committed manifest and prose without a rewrite. The four suggestions leave clippy_lints unchanged, so B368 requires no score benchmark.
- [x] T6 — research-note landing addendum + this plan's boxes ticked + the queue-snapshot LANDED row.
- [x] T7 — #OwnerGate Claude `33a46b66-4ee7-48f8-89fb-115b4c468141` SKIP both upstream proposals. Revisit R3a with a demonstrated trust boundary and compatible limit/error contract. Revisit R3b with an upstream patch and end-to-end evidence. No PR sent.
- [x] T8 — commit+push on `develop` (conventional prefix), `rm -rf .raw/grad` rides the landing commit, df/du teardown accounted in the close-out.

## Mining checkpoint at claim cc56e566

- [x] R5 SKIP standalone (Claude 4c0cacea-45ac-475c-af55-3d2f577641c5). Reuse the singleflight and fallback rules.
- [x] R7 DO (Claude 85249816-2168-455f-b891-2b03e81a4edc). The original fixture reverses the row-weighted ranking.
- [x] R3a demoted to hardening. No independent party controlling the stream demonstrated. Keep the parser bounds note in the R3b material.
- [x] T4 standalone decision fixtures in Research 544 passed 5/5 at each of opt-level 0 and 3 with warnings denied. R3b compares framed records across all three-way splits and exact probe counts for 16 chunk grids.
- [x] Integrated R1, R2, R3b and R7 in Batch 549. The count check against the compiled manifest remains part of T5.
- [x] T4 event parity followed the initial fixture record `95897407`. Six tests passed in each build with the reference enabled. Standalone Cargo Clippy passed with warnings denied. The operation counts support decision content only. No throughput claim.

### Batch 549 verification

- [x] Corpus and pins pushed in `0d522211d`. Four new constructors passed the isolated Clippy and syn preflight. The manifest delta comes from the new entries and passed the prose check.
- [x] Amo job `01a282a8-8a8b-7713-87f3-847edfc6d0f3` exited 0 at 06:32 UTC. All three Clippy configurations passed. Default library 4188 passed / 5 ignored, retrieval 30 passed / 3 ignored / 4328 filtered, wide library 4880 passed / 9 ignored. Zero failures. The job removed the temporary checkout and 1.7 GiB target.
