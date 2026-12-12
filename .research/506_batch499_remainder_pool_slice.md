# Research 506 — Batch 499: the B497/B498 remainder pool slice (kernel ×3 + rust_perf ×1 + faces ×2)

**Status:** RECORD — landed with the Batch 499 landing commit (Plan 476)

## T0 (the staged rows → verified truth)

Five sources, five blobless clones `.raw/b499-{vllm,tensorfold,uzu,mlx,llamacpp}` (removed at
the landing), all pins ancestor-verified, licenses verified in-tree:

| Row | Source | Pin(s) | Drift | License |
|---|---|---|---|---|
| R1 cooperative-topk | vllm-project/vllm | `6f7845a9` #70394 + `595f3236` #73607 | +32/+37, both MERGED into main | Apache-2.0 |
| R2 wide-load | ashhart/tensorfold | `ec584914`+`ab441877`+`035a78e7` (one arc) | +24 | Apache-2.0 |
| R3 topk-merge-bitonic | trymirai/uzu | `858e82a` #1416 | +15, ancestor of tag 0.7.14 | MIT |
| F1 faces | ml-explore/mlx | `4bd10b4` #5113 + `f76610a` #5112 | +4/+8 | MIT |
| F2 grow-in-place | ggml-org/llama.cpp | `2ce91a9` #34398 | +8 | MIT |

Two parallel reader subagents verified every staged quote byte-exact at the pins and ran the
3+-vocabulary dedup greps; the authoring subagents re-verified the load-bearing mlx/llamacpp
atoms again at the clones. P113: every pin merged/ancestor → decision content, never a PR.

## Staging corrections carried (5, all disclosed in the entries)

1. **R1's "9-15 rows" is the PR TITLE band, not a code bound** — the merged dispatch is
   `num_rows <= 33 && cs8_clusters_fit(...)`; the census decides per device (on a 132-SM part
   132/8 ≈ 16 clusters is the ceiling; 33 is the pre-existing CS4 boundary). Tests upstream
   re-parameterized 9 → 33.
2. **R3's slice clamp is 5..=16, not the body's 8..16** — the body's trailing "* clamp 5"
   paragraph records a folded follow-up; the landed code is `.clamp(5, 16)` (rs:48). 8..16
   carried as the superseded first-pass value.
3. **F1's third atom the staged claim missed** — `tuple_identifier = 18446744073709551437`
   distinct from `list_identifier = 18446744073709551533`: tuples previously SHARED the list
   identifier, so `(x,)` and `[x]` collided in the cache key.
4. **F1's token-stream sequence made precise** — `([x], y)` and `([x, y])` streamed
   `list_id, list_id, array_id, array_id` (each container pushes its own identifier; the
   tuple's mislabeled list_id hid the boundary), not the staged gloss "list_id, array, array".
5. **F1's ostream note made precise** — `print_float_constant` sets
   `setprecision(max_digits10)` (no delimiter/framing — which is what collides: [f32 1.0,
   f32 23.0] and [f32 12.0, f32 3.0] both spell "123"); the truly-bare stream is
   `print_int_constant` (compiled.h:47-50), pinned for the cross-kind arm.

## Grades (the verdict adjudicated)

- R1 Dispatch **B−** NotBenchable-by-platform (SM90-only; the fleet die sm_89/Metal —
  **hardware-absent**, recorded in issue 279).
- R2 MemoryAccess **B+** NotBenchable-by-platform — the T0 reader graded A− benchable-shaped
  (the die is Metal); the landing re-graded per the B475 scalar-u16 precedent (the corpus
  validator prices CPU ns/iter, not Metal load-issue; zero quoted numbers in-source). The
  verdict session 8865c67d round 1 AGREE'd the re-grade explicitly. Tracked unblock: issue 279.
- R3 Compute **B** NotBenchable-by-platform (Metal M5-class numbers; the B493/B496 family
  precedent). Tracked unblock: issue 279.
- F2 rust_perf allocation **B−** suggestion-only NotBenchable-by-domain (bench_spec None).
- F1 faces ×2 count-neutral on their OWNERS (gpu_150 the pytree face, gpu_35 the injectivity
  face) — the staged face-cluster-or-rule conditional resolved to FACES exactly as staged:
  the owner rules exist and neither new axis (size-in-key, constant-framing) appeared in
  their notes.

## Dedup (3+ vocabularies, at landing HEAD feeabd00+claim)

R1: `cudaOccupancyMaxActiveClusters` 0 hits (the census probe unowned; gpu_94's
`cudaOccupancyMaxActiveBlocksPerMultiprocessor` is a different API + spend); `cluster` owners
gpu_07 (in-cluster roles) + gpu_172 (launch geometry) — neither owns ADMISSION; `occupancy`
genus owner gpu_94 — compose-cite (measured-probe vs SM-arithmetic). R2: `quad` fragment
senses only; the div255 quad-vector owner is rust_perf entries_138 (compose); gpu_159
bytes-in-flight is the adjacent-ANTI (the ceiling regime where widening loses) — compose both
directions; gpu_01/gpu_09 own the shuffle/butterfly + fold-order contract machinery. R3:
`bitonic` 13 files; the exchange-discipline owner gpu_13 (compose — the simpler instance);
gpu_20's B493 rider documents the winners_ahead mechanism THIS replaces — the rider
annotation rides this landing. F2: `grow`/`recreat` families — entries_14 the recreate-
MANDATORY pole (captured addresses bake) — the two poles of the identity axis, cite both
directions; no owner of grow-IN-PLACE with assignment preservation.

## Gates (all run, all green)

kernel_opt lib 4171/0 · default lib 4171/0 · rust_perf lib 4171/0 · clippy -D ×4 postures
(default / no-default / kernel_opt / rust_perf) clean · retrieval floors 30/0 HELD no re-pin
(the default-posture latent_retrieval lane) · fixtures b499 13/13 + b499_perf 8/8 checks
standalone debug AND -O · pins_manifest --write (kernel 1204 / total 2156 / perf 610 /
notbenchable 441) · g1 store re-emitted 1204 rows — 13 PRE-EXISTING fails = exactly issue
278's 7 T2 rows + the 6 B479/B480 pre-registered-cell rows (membership-verified against the
issue's table; none a B499 rule; my 3 rules pass the cascade). Count web one-landing:
AGENTS + README ×2 + .docs/11_domains ×2 + health_views ×3 + router + tests.rs ×5 chains +
category table ×4 + the rust_perf mod.rs header chain (the missed B495 entry added, the
drift disclosed). score-bench/freeze/release-binary NOT owed (corpus-only delta, zero
clippy_lints surface — the B368 disclosure).

## Fixture-authoring findings

- The b499 kernel fixture (13 arms) needed deterministic canaries, not random-data mutations,
  for R2's tree-order detection: group-order reversal is commutative at small k (ties at
  k=24/row 3, vacuous at 1-2 chunks); the landed canaries use IEEE rounding points where the
  pairings provably diverge ((2^24+1)+1 rounds down at ties-to-even vs (1+1)+2^24 = 2^24+2
  exact; the lane-totals [2^24,3,1,1] shuffle-pairing arm).
- R1's census-cache arm needed the per-(device, TopK, dtype) key-isolation property as its
  own arm (the count+1 encoding + the 0-sentinel + the bounded device table).

## Records

- Landing commit: the Batch 499 landing (this note rides it).
- Tracked unblock: `.issues/279_b499_metal_cell_tracked_unblock.md` (R2/R3 Metal cells;
  R1 hardware-absent recorded there).
- Claim: `e0d9b3bf` (pushed pre-T0, epoch 1797058283); holder zed-f7105a62@amo.
- Teardown: `.raw/b499-*` + /tmp fixture binaries + /tmp/b499-target removed at the landing.

NOTHING INVENTED — every quote read at the pinned clones this session.
Session: zed-f7105a62@amo, epoch 1797058283
