# Plan 575 — the tokenizers v1 transcription batch (rust_perf, the tokenizer/encode family seed)
**Status:** LANDED — Batch 562, four tokenizer suggestions and one packed-rank example (Research 581, verdict AGREE r1, session `1568ab0a-2cfe-4f48-b67f-3f401b724c4d`)
**Lease closed:** codex-315fca73c257@m3, 1797740801, expires 2026-12-22T04:26:41+00:00

Source: huggingface/tokenizers @ `a2b598011f64c92e6b9b54193481d477e862cd64` (v1.0.1-dev.0, Apache-2.0), blog https://huggingface.co/blog/tokenizers-v1-release (2026-12-16). Verdict: YES B+ corpus, staged multi-batch (the vLLM KV-offload precedent). **Verdict conditions carried below as gates.**

## Tasks

- [x] T0 re-clone `.raw/tokenizers` at the pin (`a2b598011f64c92e6b9b54193481d477e862cd64`) + tip-move check + byte-verify EVERY Research-581 quote at the clone (module docs, SAFE_MASK, top_index, take()/put(), word_cache, SparseFold).
- [x] T0b body re-reads (the verdict's unread residue): `bitcannon/src/models/*` grammar bodies + `classify/{neon,avx,wasm}` + `simd/x86.rs` + `literal.rs` + `tests/parity.rs` (the R1 fixture template); `vocab/{buckets,bucket_vocab_store,bucket_added_vocabulary}.rs` bodies (R4/R7); `models/bpe/{merge_hot_cold_queue,merge_multipass,serialization,convert}.rs` + `fold/byte_level.rs` bodies (R2a/R2b); `pipeline/{pre_tokenizer,parallel}.rs` bodies (R9 — the special-token cut quote); `word_cache.rs` body (R6).
- [x] T0c GENUS CHECK (verdict condition — decides authoring shape BEFORE any corpus edit): R2a (`fold-table-proves-token-remerges-to-itself`) / R2b (`multipass-sweep-exactness-guarded-by-min-rank`) / R9 (`parallel-cut-only-at-invariant-boundaries`) share one genus — load/build-time proof licenses a runtime fast path or cut point. Decide: one umbrella rule + three faces, or three composing rules. Record the decision + reasons in this plan.
- [x] T1 dedup re-verification at landing HEAD (3+ vocabularies per candidate; mandatory in-rule adjudications: entries_33 minimal-perfect-hash-static-lookup + entries_101/120/66/72/B107 for R3/R4/R6; ascii-run-swar-block-skip + byte-flag-table-masked-run-scan for R1/R7; rust_perf entries_108 certified-fast-path for R2a; entries_115 packed-temporal-range-search-key for R3; B326 adaptive-sparse-blocked-table for R4/R8; bounded-batch-buffer-pool + thread-local-codec-context-reuse for R5; entries_06 dynamic-work-parallelism-ladder for R9).
- [x] T2 authoring batch 1 (the verdict's cap): **R1** (`bitstream-classify-pretokenize-fused-interleaved`, simd family seed + the R10 dependency-drop context note + the SWAR/table-scan adjudications in-rule) + **R2a/R2b** per the T0c genus decision + **R5** (`sharded-scratch-pool-try-lock-skip-never-blocks`). R3 rides as the count-neutral face on entries_115/B107 in the same landing.
- [x] T2b pre-registered bench bars (R1 is the only BENCHABLE-shaped cell): scalar `build_block_scalar`-shaped incumbent (NEVER a regex engine as a straw man — verdict condition) vs the bitstream arm on a fixed grammar, ns/iter + alloc axis; G1 = byte-exact vs a reference splitter over block-edge carry arms (the parity.rs shape); a Tie/Slower demotes to decision-content first-class, recorded in the landing.
- [x] T3 fixtures `b<batch>_perf_fixtures.rs` standalone-compiled AND executed debug AND -O, four-arm discipline: R1 parity-oracle + block-edge carry + a scalar-reference tamper arm; R2a fold-identity + a NON-foldable negative (the proof must refuse); R2b SAFE pair multipass + unsafe-pair stops-at-first + `any_unsafe` skips-the-test arm; R5 pool take-skip + all-busy-drop + return-to-pool arms.
- [x] T4 gates: default lib + rust_perf_bench lib counts, clippy −D ×3 postures, fmt (bare rustfmt per touched file), pins_manifest --write, retrieval floors BOTH lanes, count web one-landing (AGENTS + README + .docs + router + the test-chain witnesses).
- [x] T5 batch-2 staging decision: R4/R6/R7/R8/R9 bodies re-read (T0b) → face-or-rule table recorded here; batch 2 opens only if ≥2 fresh rules survive.
- [x] T6 research note status update (`DISTILLED` → LANDED row) + queue landing row.
- [x] T7 landing commit + dual_allocation gate + teardown (`.raw/tokenizers` removed at batch close; the pin restores).

## Batch 562 evidence

Upstream HEAD and the shallow clone matched `a2b598011f64c92e6b9b54193481d477e862cd64`.
The Research 581 quote checks found two typography differences in the
bitcannon module and the SAFE_MASK comment. The draft corrects both.
The listed production bodies were reviewed at the same pin. Upstream tests were inspected only.

Keep the proofs separate. In tk-encode, `models/bpe/model.rs` lines 133–168
replay whole pre-tokens and check the resulting ID. Byte-level folding
also needs a neighbor check (`fold/byte_level.rs` lines 126–158).
`models/bpe/tables.rs` lines 179–181 instead compare the current rank
with the minimum neighboring rank reachable through the product.
`merge_multipass.rs` lines 103–141 allow one unsafe occurrence, then
reconsider the ordering. A whole-token identity cannot license that sweep.
`tokenizer/pipeline/parallel.rs` lines 312–340 split at runtime special-token
boundaries. Keep that scheduling example with entries_06.

Standalone debug and optimized builds of `b562_perf_fixtures.rs` passed
the four fixture groups. A separate optimized parity check extracted the
two actual R1 examples from entries_195. All 66,820 comparisons matched.
For lengths 0 through 257, 4096 and 65536 it used each possible repeated
byte, setting offset 63 to a digit for inputs longer than 64, plus one
seeded mixed input per length. The R1 fixture compares two mask builders.
Time the actual entries_195 scalar splitter separately for the rule verdict.

## Integration and timing

Amo `a0b1f90d` passed both library suites (default 4,243 passed, 5 ignored,
bench feature 4,282 passed, 28 ignored). Strict library Clippy passed with
defaults, with rust_perf_bench, and with only rust_perf enabled. Both
documented retrieval commands passed 31 tests with 3 ignored each.
Manifest regeneration matched byte for byte (728 rules, 181 benchable,
547 outside the harness). The extra kernel-only retrieval configuration
without defaults still references disabled domains in pre-existing tests.
It is outside these passes. The failed setup attempts yielded no timings.

Amo isolated run `3484de51`, Dec 20, 2026. The extracted R1 example
compares scalar class changes with two bit planes and carry. Both classify
bytes with the same ASCII grammar. Inputs repeat the mixed case, digit,
space and punctuation sample in `entries_195::split_spec`. Each size uses
15 alternating pairs, floor(2,000,000 / bytes) iterations per arm and pair,
optimized rustc, black-boxed inputs and outputs, and preallocated output.
Each time column is a median. Ratios are medians of paired observations.

| Bytes | Scalar ns | Bitstream ns | Bitstream / scalar | Allocations per arm |
|---:|---:|---:|---:|---:|
| 63 | 48.92 | 41.18 | 0.8432 | 0 |
| 64 | 49.19 | 42.74 | 0.8680 | 0 |
| 65 | 49.85 | 43.44 | 0.8710 | 0 |
| 4,096 | 3,098.53 | 2,948.68 | 0.9487 | 0 |
| 65,536 | 49,581.97 | 47,316.67 | 0.9481 | 0 |

All five paired speedups exceeded 1.05×. The two larger sizes barely
cleared that threshold. The independent 102,400-byte fixture compared
two mask builders (ratio 0.3609) and cannot support a claim about the
shipped example. Neither test measures end-to-end tokenizer throughput.
R2a, R2b and R5 remain suggestions without performance claims.

Preflight before and after matched. Free memory was about 63.6 GiB
(4,165,677 free 16 KiB pages). Swap was in use and the canary was skipped.

```text
PROVENANCE: power=AC Power load=4.58 swap=3894.19M canary=skipped powermode=0(auto) ane=ok
```

## Follow-up selection

- Stage R4. Remap symbols before choosing a dense layout. Check that the live count fits below the sentinel in `tables.rs:182–208`. The added vocabulary has a different external ID order.
- Stage R7. Filter candidate starts, then check bytes, longest-match order and token boundaries. Research 581 records the portable fallback and the long-key limitation.
- Keep R6 with existing cache examples. The executable key path stores seven bytes directly. Longer keys need a full comparison for exactness.
- Keep R8 with the sparse map example and R9 with the scheduling example. R9 cuts only at recognized special tokens and falls back to serial processing when fewer than two tasks result.

Two candidates meet the follow-up threshold. Their independent review precedes any further corpus entries.
