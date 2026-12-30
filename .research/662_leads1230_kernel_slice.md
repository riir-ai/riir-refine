# Research 662 — the leads-1230 kernel slice (Batch 647, Plan 666)

**Status:** LANDED — Batch 647 converted the staged 12-30 pool's kernel slice
(R1 the A− LEAD + R2 B + R3 B+) plus a 9-face roster; every quote re-verified
at the 12-30 Pins-after pins this batch window. Sources: tensorfold
@ `02912bef7` (Apache-2.0, in-tree verified; lead `3164fa7c8`), mlx
@ `dc57a4699` (MIT, in-tree; lead `5112022c4`), cubecl @ `56c1012c5`
(MIT OR Apache-2.0, in-tree; the lead IS the pin), splash @ `0f6074d4f`
(faces only). Claim: `d08898d6d` (2026-12-31T01:44+07, glm-5.3-flash@m3).

## The three rules

### R1 — `integer-word-total-order-argmax-key` (Compute, A− LEAD, correctness-bearing)

tensorfold `3164fa7c8` "bf16 argmax: order every family's greedy verify picks
as integers" (Fixes #11478): every greedy/speculative verify pick keys the
RAW 16-bit word — `(u & 0x8000u) ? (0x10000u - u) : (u ^ 0x8000u)` — instead
of widening to float and comparing floats. Three swept defect classes the
float compare inherits: FTZ collapsing ±subnormals into one bucket, signed
zeros drifting apart across compare paths, and NaN rank depending on the
platform's lowered compare. The map is strictly monotone in float VALUE over
all non-NaN words; the zeros tie at 0x8000; strictly-finite keys sit in
[0x0081, 0xff7f] with the infs bracketing (−inf 0x0080, +inf 0xff80 — the NaN
test `(u & 0x7fff) > 0x7f80` excludes only NaNs, so inf ride the finite map).
NaN rank is a caller POLICY (NaN-first 0x10000 / NaN-never-wins 0 — both
spellings shipped in-source). The read-back half is load-bearing: the pick
carries the key and reads the winning logit back FROM the key; the ONE
disclosed aliasing is the zeros 2→1 (key 0x8000 reads back −0.0 —
value-equal, never bit-identical for +0.0; a bits-apart consumer keeps the
winning id's own word). Ties stay lowest-id by strict >. The source pins the
map exhaustively (all 65,536 words) and plants signed-zero/subnormal/NaN
fault rows.

**Authoring-gate catches (the fixture gate's job, both mine):** (1) my first
monotone arm asserted +inf keys 0xff7f — wrong, +inf keys its own top slot
0xff80 (the [0x0081, 0xff7f] doc range is for strictly-finite words);
(2) my first round-trip arm asserted bit-identity at +0.0 — the zeros
aliasing breaks it (value-equal only). Both fixed in the same session; the
embedded arms + the 11-arm standalone preflight carry the corrected
contracts.

Dedup: `gpu_20` packed-total-order (multi-field packing), `gpu_149`
chunked-argmax strict-tie (chunking), `gpu_187` scan-tie-rank (selection
ranks), `gpu_166` NaN-visibility (consumed — the explicit key is its
sanctioned repair), `entries_gpu_184` total_cmp host pole (compose) — the
bf16-word-key/FTZ axis itself ZERO owners (staged claim confirmed).

### R2 — `short-axis-argreduce-one-thread-per-output` (Parallelism, B)

mlx `5112022c4` (#5248): the arg-reduce admission conjunction
`row_contiguous && axis_size > 1 && axis_size <= 16 && out.size() >= 1024
&& in.size() <= UINT32_MAX` dispatches `arg_reduce_small` — ONE thread per
OUTPUT with a sequential axis walk (NaN-wins comparator explicit), zero
simd shuffles, zero barriers, zero shared scratch, where the general form
pays a threadgroup per row with the shuffle tree + barrier + lane-0
finalize. The coordination machinery IS the work at axis 4-16. The ≥1024
output floor keeps the one-thread-per-output grid from underfilling.
Dedup: gpu_167's strided-reduce tier ladder owns the SUM-class dispatch
(adjacent family, different comparator — compose); gpu_06's per-row GEMV
map + gpu_134's wide-kernel admission floor are the same-shaped poles;
the arg-reduce short-axis admission itself ZERO owners (staged claim
confirmed).

### R3 — `matrix-load-sink-to-first-product` (MemoryAccess, B+)

cubecl `56c1012c5` (#2639, the pin): `SinkMatrixLoadsPass` moves each
multi-reader `matrix.load` down its block to its first product — a grid
loaded ahead of its products holds whole-grid registers on a target whose
compiler keeps loads as stated (Metal; `fragment_load_order` is the target
property). The guards are fail-closed (past no may-write, barrier, fence,
call, region holder; unknown effects touch everything; single-reader loads
stay). The gate composes with `prefers_unrolled_steps`: the in-source
4-setting table (512×18432×2560 int8, M2 Pro, median 7) shows NEITHER HELPS
ALONE — looped+sink is 3-5% SLOWER (10.94/11.70 vs 10.66/11.10),
unrolled+sink is the win (9.79/10.23 vs 10.53/13.67). Plain value loads
stay put (sinking slowed one setting 1.6%). Dedup: entries_05
weight-tile-consumption-order owns DATA-LAYOUT repacking (a different axis —
R3 moves the load instruction, never the bytes); gpu_125 pack-order and
gpu_190 fusion and gpu_163 load-sharing all adjacent-distinct; the
load-placement axis ZERO owners (staged claim confirmed).

## The face roster (9 landed, 1 trimmed)

| Owner | Face | Source |
|---|---|---|
| gpu_148 whole-matrix-unpack-pass | Vulkan rows×slots counting-sort grouping, groups-of-one direct | tf `1ec86ce6` |
| gpu_183 closed-form-jump-step | one-row lanes reuse the parity ping-pong IN PLACE (2N full-state copies deleted) | tf `aac50397` |
| gpu_201 idle-warp-collaborative | graph-cache OOM shed-oldest + `retry_runs << failures` pause, held graphs replay | tf `ff7c3157` |
| gpu_150 compiled-handle-key | template-arg NAMES unbound — `run([("A",2)])` vs `[("B",2)]` collided; length-prefix fix | mlx `e3bfb83` #5177 |
| gpu_07 smem-slot-role-reversal | entry-cube barrier ELIDED when accumulators not reused (`smem_slots_accumulation_reused`) | cubecl `eeb441a` |
| gpu_180 restrict-derived-load-hoist | command cut at ATTENTION TILE row ends — 1.21 logprob drift witness | splash `24e2656` #1152 |
| rust_perf entries_14 concurrent-round-parity | strict canonical_reduce batch-invariance auditor (sealed SHA-256 receipts) | tf `941a8981` |
| rust_perf entries_04 sortedness | rerank pre-sorted ascent fast path (linear check, sort only on first descent) | tf `d9863cfe` |
| rust_perf entries_145 kl-penalty | erf A&S 7.1.26 cancels below 0.84375 (erf(0) = 5.96e-8); per-range rational repair | cubecl `b0e7fc4` #2271 |

TRIMMED: the staged row's gpu_147 streaming-policy face (`eeb441a`'s
streaming `cs` half — only VALUE buffers stream, scales/codebooks stay
cached): gpu_147's three rules (nan-preserving-select, banded-launch-order,
quant-block-keyed-index-space) own none of that law cleanly — count-neutral
faces must compose with the owner's law, so the face stays unlanded rather
than misfiled. A future load-policy owner rule could take it.

## Gates

- Fixtures `corpus/fixtures/b647_fixtures.rs` standalone rustc debug AND -O:
  11/11 (the gate caught the two R1 authoring defects pre-entry — recorded
  above). All six entry strings compile standalone as test units.
- G1 harness `kernel_goat_g1 --full --emit-status`: **PASS** — 402
  fixture-bearing rules across 120 files, 402 green / 0 FAIL / 906
  parse-only, store re-emitted 1308 rows; the three new rules fixture-green.
- Category census re-pinned one-landing: MemoryAccess 261 · Compute 153 ·
  Parallelism 112 (the `KERNEL_CATEGORIES` lists + the tests.rs literals).
- Count web one-landing: pins_manifest 1308 (`--write`); router expert-total
  literal; health_views corpus-line string + tree rows + total 2548; tests.rs
  three re-pin chains (newest-first); AGENTS kernel count; README feature
  table; `.docs/11_domains/kernel_opt.md` dated arc.
- Lib tests 4378/0 at default posture (kernel_opt rides kernel_pregate);
  corpus subset 556/0 at kernel_opt; clippy −D ×3 postures (default /
  no-default / all-features) clean; retrieval floors 31/0 at BOTH latent
  and kernel+latent — HELD, no re-pin; rustfmt per touched file (strings
  byte-stable — digests verified by the corpus suite post-fmt).
- rust_perf count unchanged at 818 (the three rust_perf touches are
  count-neutral faces — no `--score-bench`/freeze-table owed, zero
  clippy_lints delta).

## NotBenchable disclosure

All three rules NotBenchable-by-platform (the validator prices CPU ns/iter;
the wins are device ordering-visibility / dispatch-coordination /
load-placement). No GOAT cells owed, asserted. P113: all three sources'
lands are their own upstream decisions at the pins — decision content,
never PR leads.

## Lane intel carried (not corpus)

- The staged row's prism scored-tag ladder note (now topping `prism-b12397`)
  stays the perf-rematch charter's owner-gated watch — untouched here.
- `splash 1.9.x` wave (next-block expert prefetch, INT8 prompts, streamed
  expert retention) remains league watch.
- bevy `71bae0f` (the 0.19 `Res<T>` storage-lookup regression + the
  upstream compile-time fix) is game-stack watch — OUR 0.19 PIN CARRIES IT;
  no refine corpus action (the fleet's bevy consumers own it).

Session: glm-5.3-flash@m3 (zed, this thread), 2026-12-31 ~02:2x-03:4x +07.
Teardown: `.raw/leads647` + /tmp gate targets removed at the landing.
