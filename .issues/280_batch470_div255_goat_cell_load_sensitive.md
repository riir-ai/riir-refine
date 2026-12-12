# Issue 280 — the batch470 div255 GOAT cell is load-sensitive in the full rust_perf_bench suite (red under load, passes alone — disclosed 4×, never routed)

**Status:** IN PROGRESS — claimable; the fix lane should be a quiet-box bench lane (the cell is a timing cell; a busy box is NOT the fold)
**Claimed:** zed-e0261735@amo, 1797103229, expires 2026-12-14T19:20:29+00:00

Found by the Batch 502 close-out while assembling the landing's hygiene record
(2026-12-13); the finding itself is older — every one of the four disclosing
landings re-disclosed it instead of routing it.

## The finding

The GOAT cell for the B116-era `simd-u16-div255-shift-add` rule (batch470
div255 family, `entries_138`'s rule and its riders B180/B204/B211/B251) reds
when the FULL `rust_perf_bench` suite runs under load, and PASSES when the cell
runs alone on a quiet box. The sequential arms of a timing cell differ by
+5–22% on a loaded box (the katgpt-rs `sequential_ab_timing_audit` law), so a
ratio bar measured sequentially prices the box, not the code.

## The disclosure trail (each landing said the same thing and moved on)

- B475/B476: disclosed as the B475/B476-landing class, load-sensitive.
- B477 (2026-12-09): "rust_perf_bench 4140/0 with ONLY the pre-existing
  batch470 div255 GOAT cell red in the FULL-suite run (load-sensitive as
  disclosed by B475/B476 — PASSES ALONE, re-verified this window at load ~25
  solo; NOT this batch's regression)".
- B478 (2026-12-09): "rust_perf_bench 4150 passed with ONLY the pre-existing
  batch470 div255 GOAT cell red (stash-verified PASSES at HEAD WITHOUT my diff
  — the B475/B476/B477-landing-disclosed load-sensitive class, their lane's;
  m3 load 40-51 all window)".

Four disclosures, zero issue files: the residue had no route. This file is the
route.

## The fix paths (in preference order)

1. **Interleaved A/B** — migrate the cell to the interleaved (a, b) chunk-pair
   design (katgpt-rs `tests/common/ab_timing.rs` shape: median across pairs,
   loud-zero defence) so the box tax cancels within each pair. The principled
   fix per the sequential_ab_timing law.
2. **Box-state guard** — if the cell must stay sequential, gate the run on a
   quiet-box posture (load ceiling + refuse-loud, the bench_preflight shape)
   so a red under load is a SKIP, never a false red.
3. **Floor re-pin under a measured dual bar** — arch-conditional dual pins
   (the calibration-gate law) only if (1) and (2) are refused; never a
   re-pin from a loaded run.

## Acceptance

- Full `rust_perf_bench` suite green under a CONTENDED box (load ≥ 15) with
  the fix in — the exact posture that reds today.
- Solo re-run green (no regression vs the quiet-box numbers of record).
- The fix notes which path was taken and why the others were refused.
