# Issue 279 — the B499 Metal-cell tracked unblock (R2 wide-load + R3 topk-merge-bitonic; R1 hardware-absent)

**Status:** OPEN — filed by the Batch 499 landing (Plan 476) per the verdict's condition 2; unowned — a Metal-idle lane may claim per the lease law
**Claimed:** zed-873ae37f@amo, 1797066125, expires 2026-12-14T09:02:05Z

The verdict (session 8865c67d, round 1, AGREE) required the NotBenchable-by-platform grades
to carry a tracked unblock, because the die (amo/bmo M5-class Metal) could in principle run
the deciding metric even though the corpus validator prices only CPU ns/iter.

## The rows

- **R2 `wide-load-weight-only-projection`** (entries_gpu_192) — the deciding metric is the
  Metal GPU load-issue µs of the quad-word projection vs the scalar body (tensorfold's own
  `tf-qwen4-projection-bench` prints exactly this posture: picked / scalar_us / candidate_us /
  outputs_equal). A Rust/Metal harness would re-express the two arms (per-lane u16 byte loads
  vs 16/8/4-byte word loads, fold tree xor 2/1 + in-register 4/2/1) as MSL or as a wgpu
  compute shader. The landing's CPU twin pins bit-identity (13 arms green), not the win.
- **R3 `topk-merge-bitonic-replaces-quadratic-ranking`** (entries_gpu_192) — the deciding
  metric is the Metal merge µs (upstream: merge 22.2 → 7.5 µs, slice 31.0 → 23.2 µs M5 Max
  batch 8). A wgpu/Metal harness would host both merge forms (the k² winners-ahead counting
  loop vs the bitonic descending sort over packed keys) over u32 arrays.
- **R1 `cooperative-topk-cluster-occupancy-admission`** (entries_gpu_192) — **hardware-absent,
  no cell possible in this fleet**: the deciding metric needs SM90+ thread-block clusters
  (`cudaLaunchAttributeClusterDimension`); the fleet CUDA die is Ada sm_89 (4090) and Metal
  has no cluster launch. Recorded hardware-absent per the verdict's own alternative — no
  issue tracking beyond this row. Re-opens only if a Hopper-class rig joins the fleet.

## The unblock

A Metal-idle lane (amo or bmo, GPU-free window, `scripts/bench_preflight.sh` PROVENANCE
required for any quoted number) claims this issue, authors the two harnesses, and runs the
cells. The pre-registered ladder binds at the results: a win at the claimed shapes upgrades
the rule's notes with the measured cell (never a grade change to BENCHABLE — the corpus
validator still prices CPU only); a tie or loss records the negative honestly in the rule's
notes and closes this issue. Either outcome is a valid close: the point of this row is that
the NotBenchable grade is tracked, not that a win is expected.

Estimate: ~1-2 h per harness (the arms are small; the CPU twins in `fixtures/b499_fixtures.rs`
are the behavioral oracle both harnesses must match bit-identically).

## Status line note

- [ ] R2 Metal cell authored + run (pre-registered ladder binds)
- [ ] R3 Metal cell authored + run (pre-registered ladder binds)
- [x] R1 recorded hardware-absent (SM90-only; no fleet Hopper)
