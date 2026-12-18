# distill — canonical worked examples

Reference file for the `distill` skill. Read before your first verdict; re-read when a borderline call matches one of these shapes.

## 1. Thermite (2026-08-18) — the canonical YES

User: "is raygon-renderer/thermite a good distill source?" Verdict: **YES, B+, route `rust_perf` NOT kernel_opt.**

- Inspection: no_std portable-SIMD lib, tiered x86 backends (v1/v2/v3 + polyfills), libdivide-derived `divider.rs`, `DoublePump` register pairing, capability-gated approx ops, benched release profile. WIP signals: no README, `todo!()`s in thermite-special.
- Dedup grep: zero corpus hits for divider / branch-hint / double-pump under both vocabularies → all novel.
- GOAT: `division-by-invariant-multiplication` — branchful-for-constant vs branchfree-for-dynamic two-regime design; integer → bit-identical G1; 5-10x expected; trivially benchable on the Pareto validator.
- Ranked: divider A (GOAT) · capability-gated-approx-op B · double-pump B− · input-domain algorithm selection C · branch-hint-cold-fn C · MM_SHUFFLE macros + packed-struct drop.
- Caveats: WIP repo (mine completed modules only), CPU-SIMD-only domain fit, cite libdivide upstream, `math/policy.rs` unread (timed out — verify at mine time).
- Yield: 1-3 rules. Record: `.research/` note + queue line, same commit.

## 2. Dial9 tokio blog (2026-09-17) — the corrected-verdict precedent

User: distill `dial9-rs "Principles for fast Tokio applications"`. First pass graded MARGINAL B− — every candidate failed GOAT criterion 1 (fairness/coordination metrics live outside the Pareto validator), and "no candidate passes all four ⇒ MARGINAL" was applied as a veto. Owner challenge ("why you ditch B grade?") forced the re-examination that produced the GOAT two-class split and the product-coverage axis. Re-graded: **YES B− / no lane mapping / seeds the tokio family** (Research 179 / Plan 142, nominal Batch 152).

- Dedup: 2 kills were positive instances of the existing tokio family (`tokio-guard-across-await`, `papaya-lockfree`), 1 kill was the corpus's own park-vs-spin rejection — the gate working; recorded as evidence, never as a grade penalty.
- Candidates: `batch-blocking-pool-segment` B (zero corpus hits; distinct from buffered-io/bufwriter-batched SYSCALL batching) · adaptive-yield-K-consecutive-ready B+ content (distinct-from `async-yield-point` BOTH directions + the light/heavy-load anti-regime — long polls are benign until the runtime OR the OS is loaded) · bounded-fanout-semaphore B− (expected drop; adjacent to `bounded-channel-backpressure`, same family distinct fix-space).
- The reusable lesson: **a corrected verdict keeps BOTH grades in the research note** — the correction is resolved precedent the next borderline call cites, not history to quietly overwrite.

## 3. Penthera (2026-10-26) — the language-gate miss

Source: danoszz/penthera — an offline security agent in Node/TS with ZERO `.rs` files. First pass graded NO C+ on "no Rust surface to transcribe": the then-stale routing table ("`sec` DOES NOT EXIST YET") plus the Rust-shaped `Accepts` columns were read as a language gate the skill never owned. Owner challenge ("the distill should just map to the right domain and not skip it by language — rewrite anylang to Rust") forced the correction: **YES B−** (Research 329 / Plan 295 / nominal Batch 291) with 3 transcription candidates — `cors-any-origin-with-credentials` (tower-http dep-gated co-occurrence), `jwt-insecure-validation-flags` (jsonwebtoken field-literal), `auth-cookie-without-secure-flags` (cookie crate + session-vocabulary name gate) — all suggest-only, all NotBenchable-by-domain, all dedup-clean. The lesson is the transcription law in SKILL.md; the dial9 lesson (a corrected verdict keeps BOTH grades) applied unchanged.

## 4. Astra vector-DB gist (2026-12-07) — the procedure-axis founding instance

Source: gist.github.com/jxmorris12/e46b73b75415f98a3e25c435a5d6f8d8 — "LLMs can natively read and write entire vector databases". Astra (GPT-6.2) authored dataset-specific classical retrieval systems (sparse reply matrices, PMI-SVD term vectors, TF-IDF + Dirichlet query likelihood, stable matching, citation-passage margin rescoring, coverage weighting) that outscore CDE/BM25/DPR on three BEIR suites. Graded: **MARGINAL C corpus / lane intel split / procedure YES** — zero corpus rules (retrieval-accuracy decision content has no Rust-shaped home in any domain; forcing one in is the wrong-domain trap) and the founding skill-stacking artifact.

Caveats that bound every future citation: ArguAna's 8,674×8,565 matrix "supports exact lookup because ArguAna queries are public corpus passages" — a test-query lookup, its 76.38 not transferable; NFCorpus's `prior = 61 / [61..70]` is a positional prior over corpus rows; the evaluation notes admit "iterative benchmark development with repeated aggregate feedback" + inspected queries — the grammar-not-answers violation class, measured live at home by the Bench-089 shadow read (banking77 mammoth −10.2pp on paraphrases). Lane-intel split-graded per the verdict amendment: derived-lane seat in the reflex harness HIGH · encoder-as-base + derived rescoring MEDIUM (pending a frozen-read gate) · the CDE threat read LOW (+2.8/+4.7 under full-test tuning is not evidence).
