# Research 539 — omarchy-ane delta re-distill verdict (the post-B513 receipts wave)

**Status:** DISTILLED — pending owner decision (staged plan-first; nominal Batch 530 rides `.plans/539_omarchy_ane_delta_batch.md`; verdict gate session `46c4fb40-0930-4d10-9142-d5cf47fc457c` r1 **AGREE-conditional**, 4 conditions folded — this note and the plan are the recording act)

**Source:** github.com/joshuaswarren/omarchy-ane @ `15ccaf35944a01727900356a06be29d94946258b` (tip at inspection; MIT verified at pin and tip). Clone `riir-refine/.raw/omarchy-ane` (ephemeral, torn down at recording per the `.raw` law — the mining lane re-clones at its own re-pinned sha).

**Inspection date:** 2026-12-16 (zed@m3). Zero cargo, zero GPU.

## Provenance chain

- **This is the SECOND visit.** Batch 513 / Plan 486 landed 2026-12-14 (zed-668442ce@m3, verdict gate `c13303c2` r1 REVISE→folded): ane 32→34, R1 `ane-cap-wall-window-aliasing-two-part-witness` (Lifecycle B+ lead) + R2 `dual-engine-ktile-stack-host-half-join` (GraphShape) + 2 count-neutral faces, mined pin `8e5cb999…` = the LAST of the four mined PR merges (#734/#735/#737/#738, ~2026-12-11 16:4x). Research 514 is the first-visit record; its 2026-12-13 staged row is the controlling verdict.
- **The delta:** 73 commits (`8e5cb999..15ccaf35`, PRs #739→#804, 2026-12-11 16:40 → 2026-12-15 07:56), 140 files, 16,743 insertions — a receipts wave: batch-K decode verify (7.19×/10.55×/13.86× at K=4/6/8, commit 8f24974f), dual-ANE wavefront (2.139×, bit-identical, #802), envelope packs + S-rung ladder, the silu LUT bridge, IRQ-wake fixes (#777/#779), libane hardening (#782/#783/#785), baremetal T8152 host harnesses (BMN-*), chip-table enumeration (T8103/T6000/T8132/T8140, ABI-3), dmabuf/GEM-prime surface sharing (#741/#744), two falsified-premise receipts (#774 launch-amortization; #786 envelope ceiling above S=128).
- **Corpus live state at verdict time:** ane = **35** rules (the B513 row's "34" is stale — Batch 517's R6 `quant-reads-copied-from-reference-engine` landed post-B513, commit `29a45dabd`; the reviewer caught this, the gate's condition 1). rust_perf measurement-honesty family: `instrumented-attribution-not-production-times` (entries_05:746), `unset-control-arm-silent-default-parity` (entries_05:779), `acceptance-band-derived-from-own-axis-measured-cv` (entries_99:185), the B109/B115 class (entries_106/133).

## Verdict

**YES B− corpus DELTA** (ane-dominant mixed ane + rust_perf batch, nominal Batch 530 — re-derive at claim) / **lane intel MEDIUM** / **product coverage: ane family deepens** (omarchy-ane becomes the family's largest external source, after liquidcodec/anemll/mlx-serve/ane-cgtools/maya-inkling) / **procedure marginal-YES, NOTE-ONLY** (the baremetal BMN host-harness procedure passes the three-part test — named trigger (reverse-engineering a hardware rung on a driver-porting lane), ≥3 ordered steps (extract payload into a header → host-harness each rung with pinned fixtures → assert per-step writes incl. sibling instances untouched, e.g. "assert inst3's own tun3 writes, not just inst0 untouched"), failing gates — but no standing skill's trigger overlaps and the consumer lane does not exist yet; author under the amend-first law when an omarchy-ane porting lane opens. Recorded as a note, never a skill without the consumer.)

### Lane mapping (the MEDIUM)

- **League: NO scored row moves.** omarchy-ane is a Linux-driver ANE stack (ane_h18.ko, m6-union kernel) on Apple silicon — a **non-scoring reference class** vs our macOS M5-Ultra CoreML/ANE league boxes; every magnitude below is provenance, never headroom. Same note as B513; the generation wall stays non-negotiable (`ane_m2_numerics` pinned M2H14g; the post's/repo's H18 facts reference-only, never interpolated).
- **The ane family's next-batch intel is HIGH within the family:** the delta hands the doorbell/prediction-gap corpus family its MEASURED LEVER DISCRIMINATION — row-batching vs launch-batching vs engine-parallelism, each falsified or isolated by the receipts (D9/D2 below). Offered: the batch (nominal 530) + a queue line; sibling issues are not updated by this verdict.

## Ranked delta table (grades pre-falsification; UPSTREAM present ⇒ decision content, never a PR)

| # | pattern | source | grade | notes |
|---|---|---|---|---|
| D1 | `submit-async-fence-presignaled-worker-only` | `ane/src/uapi/drm/ane_accel.h:186-195` + `tools/qwen4/ane_direct.py` `SubmitWorker` + `verify_batch_k.py` pipelined arm + receipt `2026-12-15-w7s-pipelined-dispatch` | **B+ LEAD** | The ABI-1 two-regime: concurrent execs on separate `Prog` handles queue in the driver and serialize on the engine (probe: wall = sum of execs, no EBUSY), and `SUBMIT_SYNC`'s out-fence is "guaranteed before SUBMIT_SYNC returns, ABI 1 completion contract" (header verified at the pin by the gate reviewer) ⇒ host worker threads are the ONLY async submit mechanism; double-buffered dispatch (submit order `gu0,gu1,dn0,gu2,dn1…`) keeps ≥2 execs of device runway ahead of every host bridge, bit-identical by construction (same .anec execs). Route: **ane** (the sink is ANE exec dispatch under a firmware-ack floor — not rust_perf concurrency). Falsifier: a driver-side-async posture (concurrent execs pipeline WITHOUT workers) demotes to face. Per-ABI scope (ABI-2 changed BO sizing, #782). UPSTREAM: present (their landed design). |
| D3 | `host-lut-bridge-replays-chain-nan-narrowing` | `tools/qwen4/lut_bridge.c:11-52` (+ the verify_batch_k.py docstring: fp16 has 65536 bit patterns → 256 KB LUT indexed by raw f16 bits; LUT built with the SAME ufunc chain ⇒ bit-identical) | **B** | The fused single-pass replacement of a library ufunc chain must narrow NaN payloads like the CHAIN, never the hardware: fcvt emits the canonical qNaN where numpy narrows the wide NaN's payload; fmul canonicalizes where numpy propagates the FIRST NaN operand's payload; `narrow_nan64`/`narrow_nan32` (:27/:34) implement the per-operand source selection (LUT-NaN → operand → product). The 65536-pattern fp16 domain makes the EXHAUSTIVE equivalence gate cheap — the ported-numeric-algorithm law applies (all patterns × NaN payloads × ±inf × subnormals). Measured −11..−23% block wall. Route: **ane** Numerics (host-bridge half). Composes `ane-activation-tables-measured-no-closed-form` (device tables — distinct) + rust_perf entries_88 reference-round family. UPSTREAM: present. |
| D4 | `envelope-srun-batch-verify` + the parity-envelope refusal | `tools/qwen4/verify_batch_k.py` (pick_envelope_s, gu_pack_path) + receipts (`8f24974f` K=4/6/8; `2026-12-12-jw16-h13-batched-ffn` S=144 ~99-104k tok/s vs 3.6-5.1 ms/tok baseline) | **B** | K candidate rows through the MLP as ONE S-row envelope pass (7.19×/10.55×/13.86× at K=4/6/8 on M6); the S=144 envelope floor ("mil-hwxc's apple-parity-matvec table starts at 144 rows" — in-source); the fat S≥256 packs produce WRONG outputs on T6001 ABI-1 (K=1 diverges maxdiff ~0.92) — a per-ABI typed parity-envelope refusal; lean-first pick (S=144 lean 1.12 ms/block vs fat 1.48). "Envelope" adjudicated vs the existing A7 `ane-budget-envelope` (the measured-stable MEMORY envelope — different mechanism) and rust_perf entries_173 (kernel reduction tier — different axis). Route: **ane**. Falsifier: a lean rung losing to a covering fat rung at equal coverage kills the lean-first pick; the refusal is per-host, never global. UPSTREAM: present. |
| D2 | attribution-axis discipline (FACE-or-rule) | receipt `2026-12-15-w7r-m6-h18g-wavefront` (callm burst x16 = 1.037× vs serial x16; dual parallel_wavefront = 2.139× **vs same 32-program work serial on eng0** — the receipt's own control) | **B−, likely FACE** | A batched-submission win on a multi-engine rig must isolate the engine-parallelism axis before attributing to the batcher. **Gate condition 2:** dedup vs the rust_perf measurement-honesty family wording (`instrumented-attribution-not-production-times` entries_05:746, `unset-control-arm-silent-default-parity` entries_05:779, `acceptance-band-derived-from-own-axis-measured-cv` entries_99:185, B109/B115 class) — the reviewer's read: likely a FACE on `instrumented-attribution-not-production-times` or a "control isolates the parallelism axis" sibling. **Gate condition 3 (ownership split):** D2 carries NO magnitudes; D9 owns the ane-specific lever. Route: **rust_perf**. |
| D5 | mapped-surface in-place chain (zero-pipe traffic) | verify_batch_k.py docstring ("no surface bytes cross a process boundary … ~1.5 MB per block pipe traffic … this arm moves none of it") + #741/#744 dmabuf/GEM-prime surface sharing | **B−, EVIDENCE-OR-DEMOTE** | **Gate condition 4:** no receipt citation + no falsifier yet — at T0 find the killing test + receipt, else NOTE-ONLY. Not landed on the dossier's say-so. |
| D9 | row-batching-not-launch-amortization (FACE) | receipt `2026-12-12-w82-ane-wavefront-verify/README.md:146` ("The measured H18 amortization lever is **row-batching**, not launch amortization") + the #774 falsified-premise commit + the H14/H13 S=8 row-batch ladder (~8× per-row) | **FACE** | Lands on `ane-prediction-gap-fewer-bigger-calls` — the regime discrimination for the doorbell-amortization rule. Verified by the gate reviewer (README:146 + the falsification heading :133). |
| D6 | SUBMIT_BATCH fixed-tax crossover (FACE) | receipt `2026-12-13-m1max-rsi1-…` family / #756 ("16-inch M1 Max crossover sweep — SUBMIT_BATCH fixed tax") | FACE | Crossover row for the submission families. |
| D7 | driver typed refusals (FACE) | #780 (refuse resident call on embedded-input programs), #784 (ESHUTDOWN naming), #787 (resident-program workspace bounds), #782/#783/#785 (libane hardening: BO sizing, sync fence, BAR binding, LOADIDX channel mapping) | FACE | Lands on `ane-cap-wall-window-aliasing-two-part-witness` (the B513 R1 typed-refusal owner) — does NOT re-land B513 R1/R2. |
| D8 | IRQ-wake finish-path + slice drains | #777 (finish-path IRQ wake with slice drains — dual-ANE CPU-burn fix), #779 (v6 stamp-only irq_rx, no level-line ACK) | NOTE | Kernel-side wake discipline — outside the userspace rust_perf wake families; lane-intel for the omarchy-ane follow-up. |
| D10 | chip-table rows | #742-#746 (T8132 M4 Air, T6000 M1 Pro, T8103 M1, T8140 A18 Pro, ABI-3 chip table) | NOTE | Silicon-record material, not a rule. |
| D11 | baremetal BMN host-harness procedure | baremetal/ harnesses (BMN-ADT-2, BMN-R6-1, BMN-MAL-1, BMN-IO-1, BMN-REG-3, BMN-SURF-1, BMN-PG-1, BMN-GPUID-1, BMN-04-1) | NOTE (procedure marginal-YES) | NOTE-ONLY per the second-instance law; author when a porting lane opens. |

**Yield estimate:** 3 rules (D1/D3/D4) + 3-4 faces (D2-or-face, D9, D6, D7) after ~50% coordinator falsification.

## Dedup evidence (greps this session, both vocabularies, live corpus)

- wavefront / callm / burst / submit-burst — zero ane owners.
- double-buffer / out-fence / pre-signaled / device-runway — zero ane owners.
- NaN-payload narrowing — zero owners corpus-wide.
- envelope S-rung / S-row batch programs — zero owners; the two adjacent hits adjudicated distinct: the A7 `ane-budget-envelope` (measured-stable MEMORY envelope, a different mechanism) and rust_perf entries_173 `batch-keyed-gemv-reduction-unroll-vs-weight-tile` (kernel reduction-chain tier, a different axis).
- mapped-in-place / pipe-traffic / surface-sharing — zero ane owners (the existing `ane-host-output-pool-unbounded-call-bound` owns pool growth, not in-place chaining).
- LUT hits = `ane-activation-tables-measured-no-closed-form` (device tables) + `exact-fp16-hex-literal-emission` (B445) — D3 composes, distinct.
- Closest cousins adjudicated: (1) `ane-hybrid-pipeline-block-granularity-not-layer-interleave` owns the pipeline GRANULARITY axis — D1 owns the submit-MECHANISM axis; compose cite, never merge. (2) `ane-cap-wall-window-aliasing-two-part-witness` (B513 R1) owns the typed-refusal family — D7 lands as a face there. (3) entries_173 — compose.

## The gate's four conditions (all folded into the plan as T0/T1 tasks)

1. **Counts corrected:** ane corpus 35 (not 34 — B517's R6 landed post-B513, `29a45dabd`); the delta is 73 commits (not ~65). The count web moves 35→N at the landing.
2. **D2's dedup vs rust_perf wording** (the routing is rust_perf, so the ane-vocabulary grep was insufficient) — the four-family grep above; FACE-vs-rule decision recorded in-rule at T0.
3. **D2/D9 ownership split** (same receipt, w82): D9 holds the ane lever + magnitudes; D2 holds the general attribution discipline with NO magnitudes.
4. **D5 evidence-or-demote** — receipt citation + killing test at T0, else note-only.

## Caveats (honest)

- Several receipts are single-host single-ABI (T6001 / T8103 / M6 t8152) — every regime table is per-silicon, disclosed in-rule.
- All magnitudes are source-reported on their rigs — provenance, never bars; the league claims nothing.
- The tip is fast-moving (73 commits in 4 days) — the batch re-pins at T0 and re-derives the delta range from the NEW tip.
- **Unread at verdict time** (never citable in fixed_code): verify_batch_k.py tail (S>130 paths read via diffstat only), session_wide_block.py body, ane_wavefront.py serial-fallback tail, the IRQ-wake diffs, `ane/src/uapi/drm/ane_accel.h` full text (the gate reviewer read the fence lines at the pin; the batch re-reads at its own re-pin).
- B513's R1/R2 own the resident-cap and dual-engine-K-tile shapes — this delta must not re-land them; D1/D3/D4 are disjoint axes (submit-mechanism, host-bridge numerics, program-envelope batching).

## Queue slot

Staged plan-first, `.plans/539_omarchy_ane_delta_batch.md` (nominal Batch 530, re-derive at claim); the snapshot carries the same-commit row. NOTHING INVENTED — every quote read at the clone at `15ccaf35` or the receipts this session; the three load-bearing claims (D1 header, D3 NaN law, D9 w82 quote) independently re-verified by the gate reviewer.

Session: zed@m3, epoch 1797354815. Verdict gate: session `46c4fb40-0930-4d10-9142-d5cf47fc457c`, round 1, AGREE-conditional.
