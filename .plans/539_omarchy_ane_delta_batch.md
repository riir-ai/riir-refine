# Plan 539 — omarchy-ane delta re-distill batch (nominal Batch 530)

**Status:** STAGED — plan-first, zero corpus edits; verdict gate session `46c4fb40-0930-4d10-9142-d5cf47fc457c` r1 AGREE-conditional, all four conditions folded below; research note `.research/539_omarchy_ane_delta_re_distill.md` is the verdict record; queue snapshot row rides the same commit.
**Claimed:** Omarchy-ane@m3, 1797358601, expires 2026-12-17T18:16:41+00:00

The source is the SECOND visit: B513/Plan 486 landed 2026-12-14 at pin `8e5cb999…` (ane 32→34); the tip has since moved **73 commits** (PRs #739→#804, 2026-12-11→12-15, 140 files, 16,743 insertions). This batch mines that delta. ane live count at verdict time: **35** (B517's R6 landed post-B513).

## Gate conditions (from the verdict gate — blocking, in order)

- [x] G1 (condition 1) re-derive both counts at T0: the ane corpus live rule count (35 at verdict time — never hand-carry the stale 34), and the delta range re-derived from the NEW tip (73 commits was the verdict-time figure; the tip WILL have moved) — DERIVED 2026-12-15: live count **35** (pins_manifest.json `ane_rules = 35` AND `grep -c 'rule_id:'` on `src/domains/ane/corpus.rs` = 35, consistent); delta **74 commits**, `8e5cb999..8d585066` (tip moved +1 past the verdict pin `15ccaf35`: #805 the qwen4 NEON silu-LUT fast path — joins the batch's candidate surface)
- [ ] G2 (condition 2) D2's dedup vs the rust_perf measurement-honesty family wording — `instrumented-attribution-not-production-times` (entries_05:746), `unset-control-arm-silent-default-parity` (entries_05:779), `acceptance-band-derived-from-own-axis-measured-cv` (entries_99:185), the B109/B115 class (entries_106/133); record the FACE-vs-rule decision in the entry's adjudications
- [ ] G3 (condition 3) D2/D9 ownership split — D9 carries the ane lever row (w82 README:146) + all magnitudes; D2 carries the general attribution discipline with NO magnitudes; the same receipt never lands evidence twice
- [ ] G4 (condition 4) D5 evidence-or-demote — find the receipt citation + a killing test for mapped-in-place-chain at T0, else note-only; nothing lands on the dossier's say-so

## T0 — re-pin + verification

- [x] fetch origin; pin tip sha + LICENSE re-verify (MIT expected); re-clone `.raw/omarchy-ane` at the pinned tip (the verdict-time clone was torn down per the `.raw` law) — DONE 2026-12-15: pinned NEW tip `8d58506629e5185d9d2047e26b9b2e35d2bca50a` (main == origin/main), LICENSE MIT re-verified at tip (Copyright 2022 Eileen Yoon), `.raw/omarchy-ane` re-cloned at it
- [x] re-derive the delta range from the new tip (the verdict-time range was `8e5cb999..15ccaf35`, 73 commits — expect drift) — **74 commits**, `8e5cb999..8d585066`, PRs #739→#805
- [ ] read the unread files (never citable in fixed_code until read): `verify_batch_k.py` tail (S>130 paths), `session_wide_block.py` body, `ane_wavefront.py` serial-fallback tail, the IRQ-wake diffs (#777/#779), `ane/src/uapi/drm/ane_accel.h` full text
- [ ] dedup re-verification at landing HEAD (3+ vocabularies): wavefront/callm/burst, double-buffer/out-fence/pre-signaled/runway, NaN-payload narrowing, envelope-S-rung/S-row, mapped-in-place/pipe-traffic; the adjacencies adjudicated in-rule (A7 `ane-budget-envelope` memory envelope; entries_173 reduction tier; `ane-hybrid-pipeline-block-granularity-not-layer-interleave` granularity axis — compose, never merge)
- [ ] confirm B513 R1/R2 shapes are NOT re-landed (D1/D3/D4 are disjoint axes: submit-mechanism, host-bridge numerics, program-envelope batching)

## T1 — authoring

- [ ] D1 `submit-async-fence-presignaled-worker-only` (B+ LEAD, ane): the ABI-1 two-regime — concurrent execs serialize in the driver + `SUBMIT_SYNC` out-fence pre-signaled on return (`ane_accel.h:186-195` cited at the re-pinned sha) ⇒ host worker threads the only async; double-buffer runway ≥2 execs ahead of every host bridge; falsifier = a driver-side-async posture demotes to face; per-ABI scope
- [ ] D3 `host-lut-bridge-replays-chain-nan-narrowing` (B, ane Numerics): the fused replacement narrows NaN payloads like the CHAIN (per-operand source: LUT-NaN → operand → product), never the hardware fcvt's canonical qNaN; **exhaustive 65536-pattern equivalence gate MANDATORY** (all fp16 patterns × NaN payloads × ±inf × subnormals — the ported-numeric-algorithm law)
- [ ] D4 `envelope-srun-batch-verify` (B, ane): S-row envelope batch pass + the S=144 envelope floor + the per-ABI fat S≥256 parity-envelope refusal (T6001 ABI-1, K=1 maxdiff ~0.92) as typed refusal content; lean-first pick with its own falsifier
- [ ] D2 disposition per G2's grep: face on `instrumented-attribution-not-production-times` OR a "control isolates the parallelism axis" sibling rule — NO magnitudes in either (G3)
- [ ] D9 FACE on `ane-prediction-gap-fewer-bigger-calls`: row-batching-not-launch-amortization (w82 README:146 + the #774 falsified-premise commit) — D9 owns the magnitudes (G3)
- [ ] D6 FACE: SUBMIT_BATCH fixed-tax crossover (#756)
- [ ] D7 FACE on `ane-cap-wall-window-aliasing-two-part-witness`: the driver typed refusals (#780 refuse-resident-on-embedded-input, #784 ESHUTDOWN naming, #787 workspace bounds) — never re-lands B513 R1/R2
- [ ] D5 per G4; D8/D10/D11 notes (recorded in the entry headers or the research-note addendum, never rules)

## Gates + landing

- [ ] fixtures `b530_ane` standalone-compiled AND executed pre-entry (debug AND -O; D3's exhaustive 65536 arm included; zero warnings)
- [ ] cargo gates: lib (ane + default postures), clippy -D ×3 postures, pins_manifest --write, retrieval floors, fmt on touched files
- [ ] count web one-landing (AGENTS §ane head + README table + .docs/11_domains/ane.md + tests.rs count pin + pins_manifest + health_views) — 35→N
- [ ] numbering gate + dual_allocation gate before commit
- [ ] research note 539 status flip (DISTILLED → LANDED addendum) + snapshot landing-row sync at landing
- [ ] teardown: `.raw/omarchy-ane` re-clone + /tmp scratch; df check in the Summary
- [ ] commit+push develop (feat: prefix — corpus change), `Session: <lane>, <epoch>` in the body; claim lease per the claim-lease law before implementing
