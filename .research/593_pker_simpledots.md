# 593 — pker.xyz simpleDots: ceiling-first CPU dot-product optimization (F1 face + R2 rule candidate)

**Status:** RECORD — landed as Batch 614 (Plan 587): R1 and R2 as rules, F1 as a face. R1 was promoted by the cell, under a corrected law.

**Corrections, 2026-12-26 (`.benchmarks/190`, independent re-gate).** These override the text below:

- F1.1 derives the count as latency × FP pipes and guesses about 16 for Apple. That is wrong for a dot product. Loads bind first, so the count is latency × the load-bound rate: 5 fused chains or 4 split on M5 Ultra.
- `STRIPE=16` in polars counts f32 lanes, which is four NEON vectors. It does not support a 16-chain claim.
- The dedup missed `batch-keyed-gemv-reduction-unroll-vs-weight-tile` (entries_173), which owns the unroll-or-tile choice at a fixed U=4. R1 cites it.
- R1's id is now `dot-accumulator-chains-cover-latency-times-load-bound-rate`.
- The live U table has rows for 1, 4 and 8 only. The 1.0 and 2 values are its theoretical column.

**Original status:** DISTILLED — MARGINAL C+ — F1 face + one rule candidate (R2); R1 deferred behind the NEON cell. Verdict gate session d17c41ca-184f-4606-8a14-dcf513af7ab6 (round 1 REVISE folded, round 2 AGREE, round 3 final close, 2 of 3 rounds consumed). Recording act: `.plans/587` (faces + optional cell, UNCLAIMED), queue line in `.distill/001`, rust-developer skill amendment landed katgpt-rs first (`94f7594f6`), this repo cites that hash.

## Source

- **URL:** https://pker.xyz/posts/simpleDots — "Measuring & Optimizing on CPU computes" (uploaded 2026-12-07). POST-ONLY: no repo, no clone, nothing in `.raw/`, no license stated on the page → decision-content transcription posture, short attributed quotes only, the URL is the pin (dial9/B353/B413 precedent).
- **Read:** full post, live fetch 2026-12-21. Nothing unread.
- **Posture:** Rust-first tutorial (rustc 1.100.0, `--release`, `-C target-cpu=native`, criterion, cargo-show-asm, `perf stat`, Intel VTune uarch-exploration, uops.info lookups, `taskset -c 2` P-core pinning). Hardware: i9-12900K (Alder Lake), one Golden Cove P-core @ 5.1 GHz, AVX2+FMA, no AVX-512, n = 4096 f32 arrays sized to fit the 48 KiB L1.
- **Maintenance/fast-moving:** a personal blog post — static; re-fetch at any batch lane's T0 if quotes are load-bearing.

## The source's measured walk (provenance, never bars)

| Step | Result |
|---|---|
| Naive `sum += a[i] * b[i]` | 5.0 GFLOP/s ≈ **4% of the load ceiling**; VTune: Back-End Bound 77% / Core 66% / Memory 11%, Port 1 (FP adder) 44%, loads 4% — latency-bound on a scalar `vaddss` chain |
| 8-lane accumulators (`acc[j]` per lane) | 42.9 GFLOP/s (**8.6×**) — one `vaddps` per 8 elements |
| FMA intrinsics, U=1 chain | **23.9 GFLOP/s — SLOWER than the 8-lane vaddps form despite fewer instructions** (one FMA every 4-cycle latency vs one add every 2) |
| FMA, U = latency × throughput = 2 pipes × 4 cycles = **8 chains** | **107.4 GFLOP/s**; measured 2.68 loads/cycle ≈ 98% of the **2.75/cycle stripped-load-loop sustained ceiling** (spec sheet says 3/cycle — the measured ceiling is the honest comparator) |
| Ceilings derived | FMA units: 2/cycle × 8 lanes × 2 FLOP = 163 GFLOP/s; loads on paper: 3/cycle ÷ 2 per FMA → 122 GFLOP/s; loads measured: 2.75/cycle → ~112 GFLOP/s |

## Verdict

**MARGINAL C+ corpus — F1 face + one rule candidate (R2); R1 deferred behind the NEON cell** (label fixed by the verdict gate round 2; not "faces-only" — R2 is a standalone rule candidate, and the queue line must not undercount it or hide the promotion trigger).

- **Domain routing:** rust_perf — `simd` (F1) + `measurement-honesty` (R2). Tempting wrong domain: kernel_opt (dot product + accumulators sound GPU; gpu_21 owns the GPU form — this is host SIMD).
- **Lane intel:** NONE — no open league row moves (league rows are Metal/CUDA GPU inference cells; this is x86 AVX2 host craft). Decision-family check per family: refine — latent_matcher/drafter dot loops potential consumers, craft corroboration, no open issue; rethink/instinct — ESC gate loops tiny and stationary, not-transferable; reflex — embed/scoring dots under the 1 ms G2 bar, and the sync-crossing ones are bound to `dot_f32_ordered`'s scalar fold by the Issue-940 law, which the face's anti-regime cites — compose, no issue.
- **Product coverage:** NONE-major — deepens the simd + measurement-honesty families, seeds no famous-lib family.
- **Procedure axis:** YES, amend-first — landed as a sub-block under `### Hot-loop rules (non-negotiable)` in `katgpt-rs/.agents/skills/rust-developer/SKILL.md` (the fleet-global home; `~/.agents` rides the symlink; seal-game-editor's local copy untouched per project-override). katgpt-rs `94f7594f6`.

## Candidates

### F1 — FACE on `simd-chunk` (entries_01), count-neutral, near-certain

The dot+FMA **second engine instance** of the owned FP-chain law + three NEW atoms the owner lacks:

1. **The chain-count derivation.** `simd-chunk`'s bench note carries "N independent accumulator chains (STRIPE=16 in polars)" as a constant; the blog DERIVES the count: chains = instruction latency × throughput per cycle (x86: 2 FMA pipes × 4-cycle FMA latency = 8; Apple P-core: ~4 fmla pipes × ~4-cycle latency ≈ 16). The constant becomes an arithmetic fact of the target's table.
2. **The FMA-latency inversion** (the measured negative): FMA at U=1 (23.9) LOSES to split vmulps+vaddps at 8 lanes (42.9) — fewer instructions, worse chain (4-cycle FMA vs 2-cycle add). Sharpen: fusing the multiply doubles the chain latency; without enough chains, the fused form is slower.
3. **The load-ceiling saturation terminal.** Beyond L×T chains, throughput plateaus at the LOAD ceiling (U=8 → 1.33 of 2.0 FMA/cycle = load-bound; 2.68 measured vs 2.75 sustained) — more accumulators buy nothing; stop.

In-rule adjudications (compose-never-merge, both directions): `simd-chunk` (the SUM twin — owns the mechanism, cites polars; the face rides ITS context_notes); `f32-counter-to-int` (entries_01 — the INTEGER-tally twin where reassociation is FREE, u64 associative; the face's regime is strict-FP f32 where the count is hand-rolled); kernel_opt gpu_21 `independent-accumulator-chains-hide-load-latency-at-capped-occupancy` (the GPU twin, 1.8×-at-4096/flat-at-2048 two-regime — same physics, different substrate, cite both); `transposed-weight-register-gemv` (entries_03 — the GEMV-layout twin; a single dot is not GEMV); **anti-regime (Issue 940): any dot whose result crosses the sync boundary stays on `dot_f32_ordered`'s ordered scalar fold** — the fast form is LOCAL-ONLY results; **B486 `apple-matrix-unit-via-platform-blas-over-hand-neon-gemm`'s GEMV anti-regime carve-out cited** (hand SIMD is the Apple GEMV posture; this is that posture's quantified form), never re-owned.

### R2 — standalone rule candidate `spec-throughput-measured-by-stripped-loop-not-spec-sheet`, C+/B−

Measurement-honesty: a spec-sheet throughput figure (3 loads/cycle) is a best case; measure the SUSTAINED ceiling with a stripped loop (2.75/cycle) before comparing any kernel's utilization or claiming "at the hardware limit" (the blog measured the 2.75 by reducing the loop to loads only, no math). Dedup clean: no owner — `ceiling` greps hit memory/plan-buffer/occupancy senses; `harness-lag-canary-invalidates-the-run` (entries_140) owns instrument health (different axis); `benchmark-spread-above-threshold-reports-unstable` (entries_70) owns stability. Compose cites (never merged): **riir-reflex `scripts/bench_preflight.sh`'s PROVENANCE line** (extends the box-state discipline from machine posture to per-loop sustained ceiling), harness-lag-canary, benchmark-spread. Suggestion-only, NotBenchable-by-domain (the deciding metric is a hardware-counter calibration, not a code delta the validator prices).

### R1 — DEFERRED behind the NEON cell (the promotion trigger)

`fma-dot-chain-count-is-latency-times-throughput` becomes a standalone rule ONLY IF the home cell measures. Plan 587 T5 stages the optional cell: aarch64 NEON `fmla` U-sweep **U ∈ {1, 4, 8, 16, 32}** on a quiet amo/bmo under a claimed lease — NEVER m3 (BUSY with a sibling seal-view release build at verdict time, load 42/16 per the amo watch note). x86 numbers are provenance; the cell carries its own Apple latency/throughput provenance row (community-measured M-series fmla figures, or measured in-cell via a chains-saturation probe). Pre-registered falsifier: **if the plateau sits at U=8 on Apple, the Apple-table assumption (≈16 chains) was wrong — recorded as a FINDING, never a failed run.** G2 cell design: buggy = U=1 FMA chain (or scalar chain), fixed = the U at the measured knee; G1 tolerance band (float reassociation changes bits — the transposed-gemv `distance-sq-no-sqrt` tolerance precedent); G4 alloc-free.

### Drops (the gate working)

- Misaligned-input peeling — named "known trick" in the post's What's-Next, never developed (unmineable; gpu_124 `kahan-endpoint-peel-dead-flops-exact` owns a DIFFERENT peel — endpoint dead ops).
- Threads section — ambient (and our Rayon law already prices it).
- Data-reuse discussion — corroborates `row-tile-amortize-input-load` (gpu_01) / the GEMV→small-GEMM family; record never land.
- `hsum256` horizontal sum — standard; the Issue-940 ordered-fold law owns the order axis.
- FLOP/byte counting (4 bytes/FLOP → which limit binds) — methodology; folds into F1's regime text.
- `taskset` P-core pinning for benchmarks — DROPPED at the verdict gate (Linux-only; macOS offers QoS hints not core pinning; the Apple fleet cannot execute it). Adjacent host `per-length-thread-pool-selection` (entries_110, B429) already owns the P/E-core pool-size axis.

## Dedup evidence (live greps this session, read per hit)

- `accumulator` over rust_perf + kernel_opt → `simd-chunk` (entries_01 bench spec verbatim: "N independent accumulator chains (STRIPE=16 in polars) are each legal sequential FP"), `f32-counter-to-int` (ParetoDominant 7.5–20.5×), `transposed-weight-register-gemv` (entries_03), gpu_21 — none carries the L×T derivation, the FMA inversion, or the ceiling terminal. `dot.?product` → ane/kernel_opt GEMV family (fold-norm-scalar, dp4a, row-tile — different axes).
- `ceiling|taskset|uops|vtune|perf stat` over rust_perf → no measured-sustained-ceiling owner; the ceiling hits are other senses (memcpy threshold, pool ceiling, FREQUENT_MAX_COUNT).
- `peel|hybrid core|P-core|E-core` → kahan-endpoint-peel (different peel), entries_110 (P/E pool sizing — the pinning atom adjacent, dropped).
- Queue snapshot: no prior `pker`/`simpleDots` row — FIRST VISIT. Last landing Batch 580 (infire).

## Caveats

- POST-ONLY blog; every number is the author's own box (i9-12900K, rustc 1.100) — provenance never bars; R1's cell (if ever run) measures on OUR silicon and cites its own provenance.
- The blog is a tutorial with no incident; the corpus value is the quantified honesty atoms, which is why the grade is MARGINAL C+ (faces + one rule candidate), not B-band.
- The U=8 plateau result is the author's own honest read (1.33 vs 2.0 expected = load-bound) — carried as-is.
- No `.raw/` to tear down; no outbound-PR lane by construction (POST-ONLY).

## Queue slot

Staged as the F1-face + R2 authoring window: `riir-refine/.plans/587_pker_simpledots_faces_and_cell.md` (UNCLAIMED; the claim rides the authoring lane's allocation commit per the lease law). Gate record: session `d17c41ca-184f-4606-8a14-dcf513af7ab6`, rounds 2/3 + final close. Skill amendment: katgpt-rs `94f7594f6` (hard-cited).

NOTHING INVENTED — every number and mechanism read directly from the live post this session; every corpus/lane claim a live grep this session; every counter re-read at write time (research 592→593, plans 586→587, dual_allocation 0/0/0 pre-allocation). Session: zed@m3, epoch 1797839000.
