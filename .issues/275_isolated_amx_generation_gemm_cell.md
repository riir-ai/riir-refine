# Issue 275 — the isolated AMX-generation GEMM cell (Plan 465 T1's second leg)

**Status:** OPEN — routed + CARRIED BOSS-SIDE (boss@amo, 2026-12-11T05:26Z: claimable-pending-owner; the m3-window sanction is the owner's call, m3-quiet detection + dispatch fires it when sanctioned; no lease filed by the boss, the unit stays unclaimed-pending-owner); owner-box-gated (see Trigger).

**Claimable:** after a sanctioned m3 window exists — the venue is the owner's laptop; until then the claim line stays ABSENT (an empty claim is not a license). Do NOT self-claim without the window.

- [ ] Run the T1 GOAT cell's AMX-generation leg: `examples/pixel_gemm_goat_cell.rs` (riir-refine develop, sha ≥ the worst-element-guard commit) on an M1–M3 box (the fleet's m3, Apple M3-class = the AMX generation), exclusive-quiet posture, BOTH VECLIB postures (`VECLIB_MAXIMUM_THREADS=1` process + default-thread process), box-state preflight PROVENANCE quoted.
- [ ] Bar (pre-registered, unchanged): tile_time/cblas_time ≥ 1.5× on ≥ 3/4 of the pixel shapes ((512,64,192) nt, (512,64,256) nt, (512,256,64) nn, (512,64,323) nt). G1: mean-abs/rms ≤ 1e-5 vs an f64 oracle PLUS the worst-element guard (max-abs / eps·k·max-term ≤ 1.0), both arms.
- [ ] Record the result in riir-refine `.plans/465_batch486_pixel_port_accelerate_gemm_distill.md` (the T1 row's AMX pending item) + the rule `entries_148` `apple-matrix-unit-via-platform-blas-over-hand-neon-gemm` context_notes (the bar flips from ISOLATED-EVIDENCE-SME-ONLY / NOT-MET-PENDING-on-AMX to both-generations-discharged on a PASS); the T1-fold clause (fold to a count-neutral face on entries_110) stays armed for a miss.

**Context:** Plan 465's T1 pre-registered the isolated GEMM cell on BOTH an AMX generation (M1–M3) and an SME generation (M4+). The SME leg RAN and PASSED (bmo Exclusive 01a262f5, 2026-12-11, 4/4 pixel shapes both VECLIB postures — the landing verdict's item-3 ruling: land on SME-only isolated evidence, record the bar NOT-MET-PENDING on AMX, route this leg as a claimable issue). The landing verdict (round 1, REVISE → items addressed) names THIS issue as the route.

**Trigger:** a quiet m3 window (the owner's laptop; load < the preflight ceiling, AC, no owner builds running). m3 takes NO fleet jobs by box law — this fires only when the owner-sanctioned window exists, via the boss lane's m3-quiet detection or an explicit owner go. Est ~25 min exclusive once running (the SME leg took ~2 min of cell time + build).

**Disclosures:** the harness is std-only + macOS-gated (SKIP-loud elsewhere); the m3 END-TO-END datapoint (Bench 1313: NEON 14.34 s vs Accelerate 6.91 s = 2.07×, M3 Max) is corroboration, never the isolated leg; the AMX matrix unit serves the same Accelerate entry point as SME (the mechanism makes a miss near-impossible, but the pre-registered bar is measured, never assumed).
