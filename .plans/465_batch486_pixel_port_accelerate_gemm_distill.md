# Plan 465 — Batch 486: Pixel-port measured-GOAT distill (Accelerate GEMM rule + 2 faces)

**Status:** STAGED 2026-12-11 — claimed (Batch 486, T0); Research 497.

**Claimed:** katgpt-rs-64@amo, 1796926828, expires 2026-12-12T18:20:28+00:00

- [x] T0: claim-lease line + push. **DONE 2026-12-11 (katgpt-rs-64@amo, claim `60b03b19`):** rust_perf count re-derived at HEAD = 596 (corpus mod.rs header, Batch 483 = last corpus touch; pins_manifest bare run agrees with the manifest — two PRE-EXISTING prose drifts belong to other lanes: `.docs/11_domains/rust_perf.md` 595 vs manifest 596 → absorbed by this plan's T6 sync; README kernel prose 1187 vs manifest 1191 → batch 485's lane).
  - Re-derive the rust_perf count (596 at 4b202106). — confirmed, unchanged.
  - Dedup greps re-run at HEAD: family 1 (accelerate|cblas|sgemm|veclib|AMX|blas) = 34 raw case-insensitive hits ALL noise (cuBLASLt GPU-baseline mentions, "accelerated"/"blast" substrings) — no Apple platform-BLAS rule exists, R1 unowned, the Research 497 verdict stands. Families 2–4 confirm: kv-cache/re-forward → kernel_opt gpu_05 (`entries_gpu_05.rs:717` — F1's face target confirmed); pool/demand-zero/calloc → entries_03/02/06; cache-block/loop-order → entries_03 + entries_05.
  - Re-verify the quotes at riir-ai 0ef1d452a / 0f328698e. — VERIFIED: 0ef1d452a (v1 single-file `pixel_compare.rs` — Accelerate arm :904–980 incl. `#[link(name = "Accelerate", kind = "framework")]` + cblas_sgemm + the PIXEL_GEMM env latch; teacher-forced KV-seed eval :2172/:2288/:2415), 0f328698e (v2 7-module split — `gemm.rs` 4×16 tile + sysblas :211–280). Research 497's measured numbers match the bench 1313/1314 rows. **T1 note: `VECLIB_MAXIMUM_THREADS=1` is a CALLER env — never set in source (bench 1313 table row + 1314:63); the report-only thread-knob arm prices exactly this. AMX-generation leg (M1–M3) = m3 only (amo/bmo are M5 Ultra = SME gen) — venue is owner-box-gated, the SME leg proceeds on bmo exclusive.**
- [ ] T1: the R1 GOAT cell — isolated, macOS-gated, `rig run --exclusive` on an idle Apple box. Run it on BOTH an AMX generation (M1–M3) and an SME generation (M4+; bmo is an M5 Ultra).
  - Arms: the 4×16 NEON register tile vs cblas_sgemm (VECLIB_MAXIMUM_THREADS=1), as interleaved pairs.
  - Shapes: (512,64,192), (512,64,256), (512,256,64), (512,64,323), plus (256,256,256) and (1024,1024,1024).
  - G1: max rel-err ≤ 1e-5 vs an f64 reference (a tolerance, not bit-identity).
  - BAR: ≥ 1.5× on ≥ 3/4 of the pixel shapes, on each generation.
  - Report-only arms: a GEMV (n=1) anti-regime probe, and VECLIB default threads under 2-thread caller sharding (is the thread knob load-bearing?).
  - Record the box-state PROVENANCE.
  - **EXECUTION STATE (2026-12-11, katgpt-rs-64@amo): harness LANDED `95fba41f` (`examples/pixel_gemm_goat_cell.rs`, std-only, macOS-gated SKIP-loud). Two pre-registered-form amendments, measured at self-test and DISCLOSED here before the exclusive runs: (1) G1 metric — "max rel-err ≤ 1e-5" is arm-INVARIANTLY infeasible (worst-element f32 accumulation is eps·k-bounded ≈ 5.7e-5 vs row scale at k=1024, measured IDENTICALLY both arms — a premise defect, not an arm failure); the cell pins mean-abs-err/rms(ref) ≤ 1e-5, same bar both arms, real headroom (reads 1e-7..4e-7 class). (2) Bar direction — "≥1.5×" = tile/cblas (platform-BLAS-over-hand-NEON; the rows also print `cblas_is=` the reciprocal so the direction can never slip silently). **Contended amo SME-gen smoke (load 16–27, NOT a record): 4/4 pixel shapes PASS — tile/cblas 2.28×/2.39×/2.28× (nt) + 8.91× (nn head input-grad); probes: 256³ 5.2×, 1024³ 9.8×; GEMV n=1 probe: cblas still wins ~7–9× (the anti-regime clause's throughput premise does NOT hold on these synthetic shapes — recorded for T2's wording); cross-run G1+verdict byte-identical.** **Record cell QUEUED: bmo Exclusive `01a262f5` (est 25m, behind the s264 exclusive run + 5 jobs — likely lands late tonight; start/end mail to this lane), runs BOTH VECLIB postures at origin/develop's 95fba41f+. REMAINING: bmo exclusive result recorded in-issue → bar adjudication (T1-fold clause if missed) + the AMX-generation leg (m3 — owner-box-gated, holds with disclosure).
- [ ] T1-fold: if the bar is missed, R1 folds to a count-neutral face on entries_110 `bfmmla-below-fp32-fmla-apple-m5`. Ungoat law: demote it in the landing commit.
- [ ] T2: author R1 (simd).
  - Regime: macOS aarch64 f32 GEMM.
  - Anti-regimes: determinism-pinned or synced reductions (katgpt-rs Issue 940), non-Apple, zero-dep mandates, GEMV, and caller sharding without VECLIB_MAXIMUM_THREADS=1.
  - Carry the cache-blocking ~1% note; compose-cite entries_110 and entries_05.
  - The fixture is original (no source paste), `cfg(target_os="macos")` with a scalar fallback so the 4090/Windows build stays green.
- [ ] T3: F1 face on kernel_opt gpu_05 `refine-loop-invariant-prefix-elision`. The teacher-forced pass seeds the KV cache and supplies the step-0 logits row. It is not bit-equal to a re-forward, so verify every eval row.
- [ ] T4: F2 anti-regime face on entries_02 `reuse-allocation-clear`, compose-citing entries_03 `vec-macro-zero-fill`. On macOS, a large zeroed f32 pool with zero-on-recycle is WORSE, dirty-take is a WASH, and only sys moves. A profile share is not recoverable time.
- [ ] T5: standing gates — fixtures standalone at debug AND -O; lib tests; clippy -D ×3; count pins + the corpus mod.rs header (596 → 597, or 596 if folded).
- [ ] T6: Research 497 landing note + the queue-snapshot LANDED row + AGENTS/docs count sync.
- [ ] T7: commit + push on develop; teardown (.raw, /tmp target dirs) + a df line.
- [-] Outbound PR to Pixel (its KV cache is absent upstream) — toy-repo value; deferred, not owed.
- [-] Mining the candle/ndarray family pool — a follow-up batch, unless it is read inside this window.
