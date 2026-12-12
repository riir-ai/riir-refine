# Issue 279 — the B499 Metal-cell tracked unblock (R2 wide-load + R3 topk-merge-bitonic; R1 hardware-absent)

**Status:** CLOSED 2026-12-12 — both Metal cells measured (R2 MIXED, R3 tie + small-k wins), R1 hardware-absent; the pre-registered ladder bound at the results, grades unchanged, the notes gain their cells via this file. Lease fold: see the row below the checkboxes.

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

- [x] R2 Metal cell authored + run (pre-registered ladder binds — MEASURED, MIXED)
- [x] R3 Metal cell authored + run (pre-registered ladder binds — MEASURED, tie + small-k wins)
- [x] R1 recorded hardware-absent (SM90-only; no fleet Hopper)

**Lease closed:** zed-873ae37f@amo, 1797066125, expires 2026-12-14T09:02:05Z — R2 measured
via tensorfold's own bench (MIXED verdict above), R3 measured via the landed harness (tie at
the fixture posture + small-k wins above), R1 hardware-absent; artifacts session-local
`/tmp/i279-metal/artifacts/` (torn down at close; every quoted number reproduced inline
here); landed `examples/i279_topk_merge_metal.rs` + feature `metal_cell_i279`. Issue CLOSES
2026-12-12, zed-873ae37f@amo. Status: CLOSED — both NotBenchable grades tracked and priced;
grades unchanged (the corpus validator still prices CPU only); the rule notes gain their
cells via this file (the tracked-unblock record of record).

## Verdict — R2 `wide-load-weight-only-projection` — MEASURED (MIXED, honest)

**Instrument:** tensorfold's own `tf-qwen4-projection-bench` (zig), built on amo with zig
0.17.0 (the repo's pinned engine — homebrew 0.17.1 refuses at the comptime check), checkout
`main @ 04a581c9` (the rule's pins `ec584914` + `ab441877` + `035a78e7` all ancestor-verified;
main carries +post-pin drift, disclosed — the mechanism and the bench posture are the rule's).
The bench prints exactly the deciding posture: `picked / scalar_us / candidate_us / outputs_equal`,
median of 20 interleaved scalar/wide iterations per shape after 3 warmups, Metal
`MTLCommandBuffer.gpuSeconds` (real GPU timestamps, not wall clock), byte-equal output check.
BF16 (`TF_WIDE_WORDS`: 2-byte elements → 8-byte words), `K % 8 == 0`, 16B-aligned buffers —
the rule's admission holds at every shape.

**Box state (the quoted-number law):** the quoted sweep ran in the quiet window
`PROVENANCE: power=AC Power load=2.04 swap=15214.06M canary=skipped powermode=0(auto) ane=ok`
(bench_preflight PASSED; load 1.96–2.04 across the sweep, AC, on-charge 9324 min). Three
earlier sweeps at load 5.5 (PASSED preflight, ceiling 6.0) reproduced the same per-shape
pattern within ~±1% — the pattern is stable across box states; the quiet-window table below
is the record (each row is the median of 20 interleaved iterations). Concurrent: compile-lane
jobs only; no dedicated GPU consumer; swap 15 GB disclosed.

**rows=1 (the wide regime; quiet-window run; the three earlier runs within ~±1%):**

| n × k | scalar µs | wide µs | ratio (scalar/wide) | verdict |
|---|---|---|---|---|
| 248320 × 2048 | 1103.8 | 1329.5 | 0.83 | wide LOSES 20% |
| 8192 × 2048 | 33.3 | 52.6 | 0.63 | wide LOSES 58% |
| 4096 × 2048 | 23.9 | 30.3 | 0.79 | wide LOSES 27% |
| 2048 × 4096 | 42.4 | 33.0 | 1.28 | wide WINS 22% |
| 2048 × 2048 | 23.6 | 19.6 | 1.21 | wide WINS 17% |
| 640 × 2048 | 23.4 | 13.2 | 1.77 | wide WINS 44% |
| 512 × 2048 | 23.5 | 12.9 | 1.82 | wide WINS 45% |
| 256 × 2048 | 23.3 | 12.5 | 1.86 | wide WINS 46% |
| 32 × 2048 | 23.6 | 13.2 | 1.80 | wide WINS 44% |
| 1 × 2048 | 22.7 | 14.6 | 1.55 | wide WINS 35% |
| 2048 × 512 | 9.5 | 9.4 | 1.02 | TIE (marginal) |
| 256 × 8192 | 79.3 | 30.4 | 2.61 | wide WINS 62% |
| 8192 × 256 | 8.6 | 15.9 | 0.54 | wide LOSES 84% |
| 4 × 8192 | 84.8 | 32.4 | 2.62 | wide WINS 62% |

**rows=4 (quiet-window run):** the win/loss axis is the same shape dependence — wide wins
n ≤ 640 at k=2048 (n=256: 31.0 → 13.3, 2.33×; n=1: 32.2 → 14.0, 2.30×; n=32: 31.9 → 12.3,
2.59×; n=512: 30.8 → 18.4, 1.68×; n=640: 31.0 → 21.7, 1.43×) and n=256 k=8192 (103.2 → 32.4,
3.19×); wide loses n=2048 k=2048 (31.7 → 51.8, 0.61×), n=2048 k=4096 (56.1 → 99.1, 0.57×),
n=2048 k=512 (13.1 → 17.6, 0.74×) — and the large-n extreme n=248320 k=2048 rows=4: scalar
1299.9 µs vs wide 5278.2 µs (**4.06× SLOWER**).

**Exactness:** `outputs_equal=true` at every shape × every run — the bit-identity by
construction holds on M5 Ultra (the CPU fixtures' 13 arms were the only prior evidence; now
the real GPU arms agree byte-identically too).

**The ladder binds — MIXED, and the finding is real:**

1. **The mechanism is REAL at the latency-bound small-n decode regime** — at n ≤ 2048 (and the
   k=8192 small-n shapes) wide-load wins 1.2×–2.6×, exactly the few-row/loads-dominate regime
   the rule claims. The rule's notes gain the measured cell as its win evidence.
2. **The rows 1..=4 carve is necessary but NOT sufficient on M5 Ultra — the win axis has a
   SECOND dimension, n.** At n ≥ 4096 (k=2048) wide loses 26–57%; at n=248320 (a 248k-vocab
   lm_head shape) wide loses 20–30% at rows=1 and **4.1× at rows=4**; at n=8192 k=256 wide
   loses 82%. Where the weight stream saturates bandwidth (large n ⇒ enough threads in flight
   to hide load latency; scalar_gbs 904–1010 GB/s ≈ DRAM ceiling), the scalar body wins.
3. **The upstream default flip (ab441877) is measured as a REGRESSION on this silicon at those
   shapes**: tensorfold's `pick()` arms wide for EVERY shape at rows 1..=4 (`forRows` keys only
   on the row count — the bench asserts `picked == forRows(.wide, rows)` and printed
   `picked=wide` on every losing row too). The commits carried ZERO timings (the rule's own
   honest hold); this cell is the first measurement, and it prices the flip as shape-blind.
4. **Grade: unchanged (stays NotBenchable-by-platform — the corpus validator still prices CPU
   only). The notes gain the cell**: mechanism win at small-n decode shapes measured 1.2–2.6×;
   a second regime axis (n) recorded; the default flip's shape-blindness priced on M5 Ultra.
   This is a tracked-unblock SUCCESS by the issue's own law — "either outcome is a valid close:
   the point of this row is that the NotBenchable grade is tracked, not that a win is expected."

Harness: tensorfold's own bench (no riir-refine code for R2); build+run recipe in
`/tmp/i279-metal` (torn down at close; the recipe below reproduces):

```sh
# zig 0.17.0 exact (the .zig-version pin; homebrew 0.17.1 refuses at comptime)
curl -fsSLO https://ziglang.org/download/0.17.0/zig-aarch64-macos-0.17.0.tar.xz
# clone tensorfold, then:
zig build tf-qwen4-projection-bench --prefix <out>
<out>/bin/tf-qwen4-projection-bench --rows 1 --repeats 20   # full ultra sweep
<out>/bin/tf-qwen4-projection-bench 2048 2048 --rows 4 --repeats 20  # one shape
```

## Verdict — R3 `topk-merge-bitonic-replaces-quadratic-ranking` — MEASURED (TIE at the fixture posture; bitonic wins small-k; honest close)

**Instrument:** `examples/i279_topk_merge_metal.rs` (landed, feature `metal_cell_i279`) — both
merge arms in WGSL on this box's Metal via wgpu (backend Metal, adapter "Apple M5 Ultra",
timestamp period 1.000 ns/tick): the k² winners-ahead counting loop vs the bitonic descending
sort over the packed total-order key (score high half, `HALF_MASK - slot` low half, zero
padding, workgroup-shared compare-exchange ladder; TG templated per config ∈ {64, 128, 256}).
One workgroup per merge instance, dispatch (1, batch, 1). Timing = per-pass GPU timestamp
deltas, interleaved A/B with alternating pass order, iteration 0 warmup, median over 63 timed
iterations, 3 independent rounds per config. Exactness: BOTH arms pinned BIT-IDENTICAL against
per-instance CPU twins (sorted descending; the fixture's winners-ahead emit) AND each other,
at every config — all cells green (`outputs_equal=true`), including the tie-heavy corpus
(4-bit scores — the column-order tie contract holds on GPU).

**Box state:** `PROVENANCE: power=AC Power load=2.04 swap=15214.06M canary=skipped
powermode=0(auto) ane=ok` (bench_preflight PASSED, quiet window; load 1.96–3.29 across the
runs). Two earlier full-green runs at load 7–43 (busy gates) showed the same qualitative
pattern with noisier absolutes — the quoted table is the quiet-window run.

**The quoted cell (batch 8 — upstream's disclosed batch; medians µs, quad/bitonic per round):**

| TG × k | quad µs (3 rounds) | bitonic µs (3 rounds) | ratio | verdict |
|---|---|---|---|---|
| 128 × 64 (the fixture posture) | 17.75 / 17.54 / 17.67 | 17.58 / 17.50 / 17.46 | **1.00–1.01** | **TIE** |
| 128 × 64 tie-heavy | 17.58 / 17.54 / 17.54 | 17.46 / 17.38 / 17.33 | 1.01 | TIE |
| 128 × 32 | 15.42 / 15.29 / 15.67 | 13.54 / 12.96 / 12.96 | 1.14–1.21 | bitonic WINS ~18% |
| 128 × 16 | 15.96 / 15.46 / 15.75 | 10.50 / 11.75 / 10.46 | 1.32–1.52 | bitonic WINS ~40% |
| 64 × 64 (TG matched to k) | 16.33 / 16.38 / 17.08 | 16.33 / 16.92 / 16.88 | 0.97–1.01 | TIE |
| 64 × 64 tie-heavy | 16.17 / 16.25 / 16.17 | 16.25 / 16.54 / 16.62 | 0.97–0.99 | TIE (quad marginal) |
| 64 × 32 | 13.12 / 13.25 / 13.46 | 12.92 / 13.08 / 13.21 | 1.01–1.02 | TIE |
| 64 × 16 | 10.29 / 13.25 / 13.33 | 10.33 / 10.75 / 10.38 | 1.00 (r0) / 1.23–1.29 | bitonic WINS ~25% (rounds 1–2) |
| 256 × 64 (over-sized TG) | 19.62 / 19.42 / 19.25 | 19.12 / 19.42 / 19.54 | 0.99–1.03 | TIE (both pay +2µs ladder) |
| 128 × 64 batch=1 | 17.21 / 17.17 / 17.12 | 17.00 / 16.71 / 16.67 | 1.01–1.03 | bitonic WINS ~2% |

**The ladder binds — and the honest reading is a mechanism-conditional:**

1. **At the rule's own fixture posture (TG=128, k=64, batch 8) the merge is a TIE on M5 Ultra**
   — ratio 1.00–1.01 at full-range AND tie-heavy scores, both arms bit-identical. The upstream
   22.2 → 7.5 µs (3×) merge win does NOT reproduce at this posture in this isolated cell.
2. **The bitonic wins as k shrinks at wide TG**: 1.2× at k=32, 1.3–1.5× at k=16 (TG=128),
   ~1.25× at k=16/TG=64, ~1.03 at batch=1 — the k² loop's per-lane serial count is the wall
   exactly when k is small enough that the loop's latency can't hide behind parallel lanes.
3. **TG sizing is a wash here** — TG=64/k=64 ties like TG=128/k=64 (the barrier ladder halves
   but the workgroup parallelism halves with it), and TG=256/k=64 costs BOTH arms ~+2 µs (the
   over-wide ladder + the k² loop's wider empty lanes). The all-barrier shared-memory network
   (this harness, WGSL without subgroups) prices differently from uzu's hybrid (simd-shuffle
   below SIMD width + double-buffered threadgroup exchange above, inside the full decode
   pipeline's occupancy context) — that exchange mechanism + pipeline context is the recorded
   divergence class and the named follow-up axis, never a re-run of the same posture.
4. **Grade: unchanged (NotBenchable-by-platform — the corpus validator prices CPU only). The
   notes gain the measured cell**: order-equivalence + tie contract + zero-padding proven on
   real Metal (bit-identical at every config); merge TIE at the fixture posture; bitonic wins
   small-k; the 3× upstream number attributed to the hybrid exchange + pipeline context this
   harness deliberately does not replicate. The CPU fixture's pin (order/tie/padding/formula)
   is now ALSO GPU-pinned.

## R3 harness (landed)

`examples/i279_topk_merge_metal.rs` behind the opt-in feature `metal_cell_i279`
(`dep:wgpu` optional, default-features off + `std,wgsl,metal` — zero new lock packages: wgpu
30.0.1 was already in the lock via the ternary_inference arm; Cargo.lock diff: NONE). The
[[example]] row carries `required-features = ["metal_cell_i279"]` (the P43 law — ungated lanes
never compile it; default `cargo check` verified green untouched). WGSL hosts both merge arms:
the k² winners-ahead counting loop and the bitonic descending sort over the packed total-order
key (score high half, `HALF_MASK - slot` low half, zero padding, workgroup-shared compare-
exchange network, TG templated per config ∈ {64, 128, 256} — the rule's static regime guards
asserted host-side). One workgroup per merge instance, batch 8 (upstream's disclosed batch) +
batch 1 + a k sweep {64, 32, 16} + a tie-heavy corpus (4-bit scores — exercises the column-order
tie contract). Timing = wgpu pass
timestamp deltas (period 1.000 ns/tick on Apple Silicon — the same instrument class as
tensorfold's `gpuSeconds`), interleaved A/B with alternating pass order, iteration 0 warmup,
median over 63 timed iterations, 3 independent rounds. Exactness: both arms pinned BIT-IDENTICAL
against per-instance CPU twins (sorted descending; the fixture's winners-ahead emit) and each
other, at every config — all cells green.

**The corpus-construction lesson the harness pins:** the law's key-distinctness (slot in the
low half) holds WITHIN one merge instance, not across a batch — two requests may carry equal
scores for equal slots, and a flattened batch corpus then holds duplicate packed keys, breaking
both the winners-ahead permutation and the sorted-rank identity. The first harness draft made
exactly that mistake (flattened twins; the exactness gate caught it — the GPU arms were right,
the CPU twins were wrong-grained). The landed twins are per-instance.

## Dep note (constraint 4 — boundary)

`wgpu` is a NEW third-party dep for riir-refine, added per the BOUNDARY.md precedent (third-
party crates are NOT boundary-gated — the kat_service/ureq precedent): OPTIONAL behind
`metal_cell_i279`, never a default dep, never in the release set, zero new lock packages,
[[example]] required-features row keeps ungated lanes clean. Dev-facing instrument only.

## R1 — hardware-absent (unchanged)

The deciding metric needs SM90+ thread-block clusters (`cudaLaunchAttributeClusterDimension`);
the fleet CUDA die is Ada sm_89 (4090) and Metal has no cluster launch. No cell possible in
this fleet; re-opens only if a Hopper-class rig joins.
