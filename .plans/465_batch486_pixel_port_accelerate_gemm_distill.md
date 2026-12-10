# Plan 465 — Batch 486: Pixel-port measured-GOAT distill (Accelerate GEMM rule + 2 faces)

**Status:** STAGED 2026-12-11 — claimed (Batch 486, T0); Research 497.

**Claimed:** katgpt-rs-64@amo, 1796926828, expires 2026-12-12T18:20:28+00:00

- [ ] T0: claim-lease line + push.
  - Re-derive the rust_perf count (596 at 4b202106).
  - Re-run the dedup greps at HEAD: accelerate|cblas|sgemm|veclib|AMX|blas; kv cache|re-forward; pool|demand-zero|calloc; cache block|loop order.
  - Re-verify the quotes at riir-ai 0ef1d452a / 0f328698e.
- [ ] T1: the R1 GOAT cell — isolated, macOS-gated, `rig run --exclusive` on an idle Apple box. Run it on BOTH an AMX generation (M1–M3) and an SME generation (M4+; bmo is an M5 Ultra).
  - Arms: the 4×16 NEON register tile vs cblas_sgemm (VECLIB_MAXIMUM_THREADS=1), as interleaved pairs.
  - Shapes: (512,64,192), (512,64,256), (512,256,64), (512,64,323), plus (256,256,256) and (1024,1024,1024).
  - G1: max rel-err ≤ 1e-5 vs an f64 reference (a tolerance, not bit-identity).
  - BAR: ≥ 1.5× on ≥ 3/4 of the pixel shapes, on each generation.
  - Report-only arms: a GEMV (n=1) anti-regime probe, and VECLIB default threads under 2-thread caller sharding (is the thread knob load-bearing?).
  - Record the box-state PROVENANCE.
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
