# Plan 530 — TensorFold 1.4.3, nominal Batch 534
**Status:** Source and admission checks complete, Metal control queued, CUDA pending — [Research 530](../.research/530_tensorfold_143_delta.md), verdict AGREE via /root/delta_verdict. No corpus edits yet.
**Lease closed:** codex-metal@m3, 1797320335, was expires 2026-12-17T07:38:55Z
**Lease closed:** codex-fill-eval, 1797319808, was expires 2026-12-17T07:30:08Z

- [x] Fetch, verify lease and batch slot, claim before implementation. Reclone the pinned tag, verify caller reach, repeat source and operator dedup across src and pending plans. Fold overlaps into existing entries.
- [x] Lead with an original Rust admission trace. Compare discovery off/on for four distinct suffixes plus unrelated control. Require identical tokens and state, three waits, fewer evaluated prefix rows and only one new mark, including the second follower. Test lookahead, retained final token, equal earlier chunk boundaries, mismatched owners, already passed cuts, disabled waits, outstanding byte/slot promises and allocation failure. No mutation on refusal. Timeout and producer cancellation must resume independently with no stranded waiter or budget leak. Reject an always-recompute arm on work count.
- [ ] CUDA conditional fixture against materialized FP32 combine for worlds 2/3/4/8, uneven rows and multiple pieces. Preserve expert order, FMA, shared contribution, own term in ascending rank position and final rounding. Require bit equality and elimination of one temporary FP32 store and load per element. A cancellation-sensitive own-first reorder must fail. Refuse aliasing, short input lifetime and other consumers. Keep test-only scope.
- [ ] Metal conditional fixture at 63/64/65 rows, multiple K groups and forced TF_CTL=1 full tile. Compare identical NAX arithmetic with a hypothetical dedicated third bank, require identical bits and 8192 vs 12288 static bytes. Poison invalid rows, verify barriers before use and overwrite, reject concurrent lookahead into activation scratch. No traffic or baseline speed claim.
- [ ] Author only survivors as original suggestion fixtures with bench_spec None where supported. Run G1 fixture parity and negative controls, kernel_goat_g1 --full --emit-status, domain tests, retrieval floors, G3 regression and Clippy. G2 performance claims require matched GPU runs including end-to-end wait costs, actual device resources and a serving caller. Keep unmeasured rows suggestion-only. Withdraw failed grades in the landing commit.
- [ ] Recount pins, update AGENTS, docs, research and queue with evidence, run standing gates, commit and push develop, remove scratch and isolated targets.

## Admission check

The source lease landed at `bf3bc710`. Run `clippy-driver --edition=2021 --test -D warnings .plans/b534_admission.rs -o "$scratch/admission"` with a fresh scratch directory, then execute the binary. Two tests passed. The serial trace counted 45 evaluated rows without sharing and 21 with one eight-row mark and three followers. Timeout, producer cancellation before publication and forced recomputation returned to 45 with identical output and no outstanding promises. Allocation refusal is injected. This tests work accounting under a host lock and makes no claim about concurrent scheduling or latency.

See the caller audit in [Research 530](../.research/530_tensorfold_143_delta.md). Corpus publication waits for the device conditions above. No latency benchmark was run.

## Metal device check

Run `bash .plans/b534_metal.sh` on M5 with macOS 26 or later and the matching Swift toolchain. The wrapper fetches the external shader at the audited revision and verifies its BLAKE3. Set `B534_SHADER` to an existing copy to run offline. The Swift harness changes the guarded activation bank only, prohibits the SIMD fallback and requires the pipeline to report exactly 8192 or 12288 static threadgroup bytes.

The 12 paired cells cover 63, 64 and 65 rows, two and nine K groups, a forced guarded full tile and separate padded readouts for the partial tiles. Invalid input rows contain BF16 NaNs. Normal stores must leave the output guard untouched. The padded readout must show zero. Both arms must match an exact integer oracle for the live rows. This is a correctness check on the pinned shader and makes no claim about deployed path selection or speed.

The `--source-only` run on m3 rejected the lookahead mutation and deletion of each barrier. All six generated source variants compiled with the offline Metal 4.0 compiler. Device checks are still pending.

Fixture `8fb56e6aa` is queued on amo as exclusive job `01a278a7-dab8-7070-a7b6-a1e063209a23`. The rig could not resolve the new commit at submission, so the runner carries the two fixture files with BLAKE3 pins and the pinned external shader. Read `~/rr-530-8fb56e6aa-verdict.log` there on notification to `codex-fill-eval@m3`. Require exit zero, a named M5 device, all 12 paired rows and the final PASS before checking the Metal task. Source validation alone does not satisfy it.
