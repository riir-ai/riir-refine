# Plan 590 — DoSA++ / flash-indexer kernel_opt batch (staged)

**Status:** IN PROGRESS (verdict riir-refine Research 596; companion riir-infer Research 067; batch number allocates at claim)
**Claimed:** zed-f5@amo, 1798234907, expires 2026-12-27T00:00:00Z

Source: `llm-sys/flash-indexer` (artifact landing page) → `llm-sys/dosapp-artifact` @ `48494e3a8e658eeb6ced1e7fc8fb2d5f9a15fc18` + `llm-sys/dosa-sglang` @ `582a8a151d5b14bd3b9d79e932a6390638d11e5a` (Apache-2.0 via the SGLang fork; artifact root carries no LICENSE — transcription-only regardless). DoSA++ paper: alphaXiv `2612.dosa-plus-plus-sparse-attention` (no arXiv ID); DoSA arXiv:2610.13990. Upstream: SGLang PR #44439 OPEN, vLLM PR #63381 — all candidates their own landed decisions, **decision content only, no outbound-PR lane**.

Expected landing: kernel_opt 4–6 rules + rust_perf 1–2 + faces 2–4, ALL suggestion-only **NotBenchable-by-platform** (sm100 CUDA; fleet die sm_89 + Metal — the B425 annotation posture). NO GOAT cells owed (asserted; no GPU validator can host sm100 kernels).

## Proof path (pre-registered before any corpus edit)

- Fixture battery `b590` — standalone `rustc` debug AND `-O`, zero warnings, four-arm discipline per rule (buggy/fixed/all-safe/tamper):
  - R1 shared-gather: the fixture models a 4-query group with overlapping proposal sets; asserts (a) the gathered key set == the OR-union, (b) each query's reranked selection == `TopK(seed ∪ union)` (result-invariance vs independent rerank over each query's own proposals ∪ union), (c) per-key load count == 1 for a key proposed by c ≥ 1 queries (the c−1 saving), (d) tamper: a union that drops a member's proposals changes that member's selection (the certificate is load-bearing).
  - R2 vote ballot: planted votes; most-voted wins, ties to the smaller id; pool across simulated ranks sums before selection; tamper: per-rank argmax instead of pooled counts flips a tie (the pooling is load-bearing).
  - R3 pair-swap permutation: the permutation is an involution mapping the hot set into `[0,H)` contiguously, ascending both sides; non-hot order outside preserved; tamper: a naive compaction that reorders non-hot ids breaks the law's order-preservation.
  - R4 record codec: pack/unpack round-trip over the full 2^12×2^20 code×id space edges; monotonicity: code order == score order (strict + the Invalid sentinel never ranks); tamper: a non-monotone code reorders the rank.
  - R5 logical extent: a reader using the storage capacity reads garbage rows when logical < capacity (the defect); the ordered-extent reader matches the exact-prefix oracle; tamper: extent read AFTER the recovery launch's write races (modeled as a stale read arm).
  - R6 write gating: rerank writes only scores ≥ τ; the returned selection == full-eval selection; the written-count shrinks (the gate's point); tamper: a gate with τ > true kth score changes the result (defect caught).
  - R7 folding: on synthetic gated heads, the folded screen's upper-tail overlap ≥ the all-active fused screen's (the LISA flaw reproduced as the buggy arm); the calibration-tail fraction is a knob.
  - F1 face: policy split (store-side evict-first vs evict-last) decided by the line's consumer graph — fixture models dead-after-union vs consumed-later.
- Falsifiers (pre-registered): R1 dies if a fixture can construct a miss the certificate claims impossible (i.e., a key in the true top-K that the union misses while every member scanned it) — that would mean the sharing is not recall-preserving as stated; R6 dies if write-gating changes the returned selection in any fixture; R7 dies if the folded screen never beats all-active on gated-head synthetics.
- Gates at landing: domain lib tests at postures; clippy −D ×3; retrieval floors BOTH lanes; fmt; pins_manifest --write; count web one-landing; numbering + dual_allocation pre-push; score-bench NOT owed (corpus-only suggestion delta, the B368 disclosure); release binary rebuild at the next maintained-binary lane.

## Phases

## Phase 0 — T0 re-clone + quote verification
- [ ] Re-clone `.raw/dosapp-artifact` at `48494e3a8e658eeb6ced1e7fc8fb2d5f9a15fc18` + `.raw/dosa-sglang` at `582a8a151d5b14bd3b9d79e932a6390638d11e5a`; rev-parse both; re-verify LICENSE posture (artifact root none; fork Apache-2.0); re-check SGLang PR #44439 / vLLM PR #63381 merge state (P113 refresh).
- [ ] Locate + byte-verify every candidate's quote sites in-code (not report-quoted): R1 the OR-union + shared gather sites (`dosa_plus_scan/compact_v5.cu`, `bounded_common_v5.cuh`, `dosa_plus_finish/` gather); R2+R3 `hot_prior.py` (already verified at verdict — re-verify at T0 HEAD); R4 `record5_codec.cuh` + the writer sites; R5 `replay_layout.cuh` + a consumer; R6 the τ write-gate site (`post/boundary.cuh`, `score_emit_loop.cuh`); R7 the fold site (host `selector.py`/`core.py` — locate first; report Eq 4 is the math authority); F3 the PR commit `582a8a1` diff (canonical BQ4 scorer reuse).
- [ ] Re-run the dedup greps at landing HEAD, 3+ vocabularies per candidate; the F1 face-or-rule call against `producer-store-evict-last-pins-cross-stream-consumer` (gpu_48) + `l2-policy-fractional-constructors-cache-hint-load` (gpu_204); the R7 routing call (kernel_opt Dispatch vs note-only).

## Phase 1 — Authoring
- [ ] Allocate the entries files (next free at T0: kernel `entries_gpu_222`+, rust_perf `entries_199`+ — `ls` the corpus dirs, the B518 collision lesson) and author R1–R7 (+ F3 if it survives T0) with the House anatomy; category assignments per candidate table in Research 596.
- [ ] Author F1 (face on gpu_48) + F2 (face on the tie-doctrine cluster) as count-neutral riders on their OWNERS.
- [ ] Write `b590` fixtures per the proof path; run standalone debug AND -O.

## Phase 2 — Gates + landing
- [ ] Domain lib tests; clippy −D ×3 postures; retrieval floors both lanes; fmt gate; pins_manifest --write; G1 census join (expected_corpus_files + per_file_entries + len pin — the Issue-260 standing rule, the B379/B404 blind-list class); count web one-landing (AGENTS ×2, README, .docs/11_domains ×2, health_views, router, tests chains).
- [ ] Queue snapshot LANDING row + plan boxes closed + lease folded; Research 596 status → LANDED; riir-infer Research 067 status update (one line).
- [ ] Commit + push on develop; teardown `.raw/dosapp-artifact` + `.raw/dosa-sglang` + `/tmp/b590*` at the landing commit.
