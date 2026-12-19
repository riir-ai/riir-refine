# Plan 575 — the tokenizers v1 transcription batch (rust_perf, the tokenizer/encode family seed)

**Status:** STAGED — plan-first, UNCLAIMED (verdict AGREE r1, delegated-owner session `1568ab0a-2cfe-4f48-b67f-3f401b724c4d`; Research 581 the controlling record; nominal Batch 560+ window — re-derive at claim; the push is the arbiter)

Source: huggingface/tokenizers @ `a2b598011f64c92e6b9b54193481d477e862cd64` (v1.0.1-dev.0, Apache-2.0), blog https://huggingface.co/blog/tokenizers-v1-release (2026-12-16). Verdict: YES B+ corpus, staged multi-batch (the vLLM KV-offload precedent). **Verdict conditions carried below as gates.**

## Tasks

- [ ] T0 re-clone `.raw/tokenizers` at the pin (`a2b598011f64c92e6b9b54193481d477e862cd64`) + tip-move check + byte-verify EVERY Research-581 quote at the clone (module docs, SAFE_MASK, top_index, take()/put(), word_cache, SparseFold).
- [ ] T0b body re-reads (the verdict's unread residue): `bitcannon/src/models/*` grammar bodies + `classify/{neon,avx,wasm}` + `simd/x86.rs` + `literal.rs` + `tests/parity.rs` (the R1 fixture template); `vocab/{buckets,bucket_vocab_store,bucket_added_vocabulary}.rs` bodies (R4/R7); `models/bpe/{merge_hot_cold_queue,merge_multipass,serialization,convert}.rs` + `fold/byte_level.rs` bodies (R2a/R2b); `pipeline/{pre_tokenizer,parallel}.rs` bodies (R9 — the special-token cut quote); `word_cache.rs` body (R6).
- [ ] T0c GENUS CHECK (verdict condition — decides authoring shape BEFORE any corpus edit): R2a (`fold-table-proves-token-remerges-to-itself`) / R2b (`multipass-sweep-exactness-guarded-by-min-rank`) / R9 (`parallel-cut-only-at-invariant-boundaries`) share one genus — load/build-time proof licenses a runtime fast path or cut point. Decide: one umbrella rule + three faces, or three composing rules. Record the decision + reasons in this plan.
- [ ] T1 dedup re-verification at landing HEAD (3+ vocabularies per candidate; mandatory in-rule adjudications: entries_33 minimal-perfect-hash-static-lookup + entries_101/120/66/72/B107 for R3/R4/R6; ascii-run-swar-block-skip + byte-flag-table-masked-run-scan for R1/R7; entries_gpu_108 certified-fast-path for R2a; entries_115 packed-temporal-range-search-key for R3; B326 adaptive-sparse-blocked-table for R4/R8; bounded-batch-buffer-pool + thread-local-codec-context-reuse for R5; entries_06 dynamic-work-parallelism-ladder for R9).
- [ ] T2 authoring batch 1 (the verdict's cap): **R1** (`bitstream-classify-pretokenize-fused-interleaved`, simd family seed + the R10 dependency-drop context note + the SWAR/table-scan adjudications in-rule) + **R2a/R2b** per the T0c genus decision + **R5** (`sharded-scratch-pool-try-lock-skip-never-blocks`). R3 rides as the count-neutral face on entries_115/B107 in the same landing.
- [ ] T2b pre-registered bench bars (R1 is the only BENCHABLE-shaped cell): scalar `build_block_scalar`-shaped incumbent (NEVER a regex engine as a straw man — verdict condition) vs the bitstream arm on a fixed grammar, ns/iter + alloc axis; G1 = byte-exact vs a reference splitter over block-edge carry arms (the parity.rs shape); a Tie/Slower demotes to decision-content first-class, recorded in the landing.
- [ ] T3 fixtures `b<batch>_perf_fixtures.rs` standalone-compiled AND executed debug AND -O, four-arm discipline: R1 parity-oracle + block-edge carry + a scalar-reference tamper arm; R2a fold-identity + a NON-foldable negative (the proof must refuse); R2b SAFE pair multipass + unsafe-pair stops-at-first + `any_unsafe` skips-the-test arm; R5 pool take-skip + all-busy-drop + return-to-pool arms.
- [ ] T4 gates: default lib + rust_perf_bench lib counts, clippy −D ×3 postures, fmt (bare rustfmt per touched file), pins_manifest --write, retrieval floors BOTH lanes, count web one-landing (AGENTS + README + .docs + router + the test-chain witnesses).
- [ ] T5 batch-2 staging decision: R4/R6/R7/R8/R9 bodies re-read (T0b) → face-or-rule table recorded here; batch 2 opens only if ≥2 fresh rules survive.
- [ ] T6 research note status update (`DISTILLED` → LANDED row) + queue landing row.
- [ ] T7 landing commit + dual_allocation gate + teardown (`.raw/tokenizers` removed at batch close; the pin restores).

## Claim

UNCLAIMED. The authoring lane claims per the lease law (`**Claimed:** <session>, <epoch>, expires <ISO-UTC>` appended under this Status line, pushed BEFORE implementing; 48 h expiry).
