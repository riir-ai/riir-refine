# Plan 475: Batch 498 — the in-graph moe-cache slice (kernel_opt) + the uzu Hadamard FP32 faces

**Status:** LANDED — T0–T8 complete (the landing commit carries the fold)
**Lease closed:** zed-f888178f@amo, epoch 1797052554, expiry 2026-12-14T06:00:00+00:00 — folded at the landing (the claimant's own lane; the admission@amo premature fold stood down on objection, mail 01a268e1 06:12Z, custody resumed)

T6 verdict: session 54cad346-87b8-410b-9ce7-e2074e1b67ee, round 1 of 3, reviewer claude_code+advisor — `#Verdict: AGREE (conditional)`. Conditions: (1) the lease fold — superseded by the custody resume, folded normally; (2) census exit + store 1201 + NAMED-file staging — executed; (3) the examples/b483_flint_crc_cell.rs redundant_closure warning recorded PRE-EXISTING in an untouched file (last touched Batch 483, `13b51a61`), the "lint ignores -D warnings" mechanism claim NOT endorsed — recorded here verbatim.

Mines the 12-12 delta-sweep staged pool (`.distill/001_mining_queue_snapshot.md`, zed-1ad792bb@amo) — the moe-cache lead as the rule, the uzu Hadamard faces as count-neutral riders. **Disjoint-slice declaration vs the concurrent Batch 497 (Plan 474, zed-81b5aeb6@amo, claimed 05:11Z):** this lane takes NO row B497 claims — their write set is the fusion-reuse kernel entry + gpu_52/gpu_20 (argmax host) + gpu_111 (sync-cost) + sec entries_04; this lane's hosts are the kernel_opt NEW entry + rust_perf entries_35 + entries_gpu_51/65/166. Coordination mail sent at claim. Nothing invented: every quote byte-verified at the pin at T0.

## Scope

- **R1 `in-graph-moe-cache-lookup-and-fill`** (kernel_opt) — llamacpp `ade3100` #33963, the entries_35 moe-cache family's GRAPH-INTEGRATION successor: batches ≤8 tokens look up the expert cache and copy missing experts ON DEVICE within the graph ("without a round trip to the host per layer"), the cache state IN TENSORS the ops update in place (map/lru/class as I32 tensors, one LRU per frequency class), graph-capture-safe (the chunked host-fallback arm keyed on use_cuda_graph), `-dio` direct-io macOS arm + `LLAMA_MOE_CACHE_IN_GRAPH=0` demote (the env-switch law verbatim). entries_35 (rust_perf) owns the host-cache eviction policy — THIS owns the in-graph device-side integration; dedup clean per the sweep (in-graph/in-within-graph grep 2 hits = other laws) — RE-VERIFY at landing HEAD (3+ vocabularies).
  - Upstream state (P113): MERGED PRs = their own landed decision → decision content only, never a PR.
  - Benchable? GPU law from llamacpp CUDA — expected NotBenchable-by-platform (the fleet die is sm_89/Metal; the B485/B493/B496 validator-axis disclosure posture). Grade on decision content × novelty × dedup clearance. No GOAT cell owed — asserted in the plan pre-landing (re-assert at T1 with the taxonomy read).
- **F1 uzu `730cb0f` #1418** "Keep W8 ScaleBias corrections in FP32 on Metal" (90 → 96 temp registers DISCLOSED) → FACE on the Hadamard family — the fp32-corrections-not-narrowed axis.
- **F2 uzu `f12a03d` #1425** "Unify FP32 Hadamard epilogues across Metal matmul — Run Metal Hadamard and bias in FP32. Round once" (W8 prefill −8.2/−7.1/−7.8% M5 class) → FACE on the Hadamard family — the single-round epilogue unification.
  - LEAGUE-RELEVANT: the opponent's W8/Hadamard numerics posture moved; the Bonsai ternary lane is Hadamard-rotated too — riir-infer's W8/quant lane reads these as reference rows. Face text carries the league note.
  - Hosts at T0: entries_gpu_51/65/166 owners per the sweep — grep the actual files, fold on the RIGHT owner, never re-own.

## Tasks

- [x] T0 — claim (this file + `.highwater` 474→475) + dual_allocation + claim lint, push BEFORE any corpus edit; coordination mail to zed-81b5aeb6@amo
- [x] T0.5 — clones `.raw/b498-*` (llama.cpp blobless at `ade3100` + uzu at `730cb0f`/`f12a03d` pins), pin shas + licenses, read the three diffs in full, byte-verify every quote at the pins, P113 upstream-state re-check, dedup re-verification at landing HEAD (3+ vocabs)
- [x] T1 — author R1 in `entries_gpu_191.rs` (category H — MoE dispatch; all quotes byte-verified at the pins; dedup greps clean at landing HEAD; the fixture gate caught the victim-ballot semantics en route — same-layer SELECTED entries skipped, unselected other-layer entries evictable — corrected in-rule)
- [x] T2 — F1/F2 faces folded on their owner (entries_gpu_51, count-neutral, commit `5952f740`)
- [x] T3 — fixtures `corpus/fixtures/b498_fixtures.rs` (7 arms: admission gate, ownership handoff, victim ballot, two-pass zero-rows, join/capture ordering, parity tables + the planted determinism/convergence control) — 7/7 standalone debug AND -O, zero warnings
- [x] T4 — gates: kernel lib 4171/0 + default lib 4171/0 + clippy `-D` (default + no-default + kernel_opt, exit 0; the b483 redundant_closure warning PRE-EXISTING, untouched file, Batch 483 `13b51a61`) + `pins_manifest.py --write` (1201/2152) + G1 store re-emit **1201 rows** (full population — the EN-RANGE REPAIR: the census range stopped at 184 since B480, six batches absent, both lists, the B379/B404 class; repaired here with 185..191 backfilled, `.issues/278` filed for the 7 latent embedded-arm defects the backfill surfaced + the 6 pre-existing fails unchanged; MIN_FIXTURE floors 339/98 vs 248/72 hold)
- [x] T5 — count web one-landing: pins_manifest + AGENTS (1201 header + the B498 row) + README (1201) + `.docs/11_domains/kernel_opt.md` B498 row + health_views (kernel 1201 + total 2152 + the tree pins) + router.rs (`rules_for_expert_total` 1201) + tests.rs (5 re-pin chain sites + the per-category MoeDispatchBackward 49→50) + mod.rs membership (mod + extend + the KERNEL_CATEGORIES H-list + the category header)
- [x] T6 — verdict gate: session `54cad346-87b8-410b-9ce7-e2074e1b67ee`, round 1, AGREE conditional (recorded in the header)
- [x] T7 — landing commit+push (NAMED files only, per verdict condition 2); `.distill/001_mining_queue_snapshot.md` LANDING row in the same push; score-bench/freeze/release-binary NOT owed (suggestion-only corpus delta — the faces are count-neutral note edits, no proposer/drafter surface moved)
- [x] T8 — teardown: `.raw/b498-llamacpp` removed; df check; doc-sync/boundary pairing rows ride the close-out

## Pre-registered notes

- Yield estimate: 1 rule + 2 faces (the staged grades: lead B, faces count-neutral). Expected falsification class: the in-graph cache law's fixture must REPRODUCE the host-round-trip-vs-in-graph split (the ≤8-token batch reads the device tensors, the graph-capture fallback keyed on use_cuda_graph), then the integration contract.
- No GOAT cells (GPU law cross-platform transcription, NotBenchable-by-platform asserted pre-landing per the Batch-485/493/496 posture) — re-asserted at T1 after the taxonomy read.
- Sources all MIT/Apache-2.0 (llama.cpp MIT, uzu MIT) — transcription-only posture, fixtures original.
- The plan follows the corpus transcription law: never paste source; quote ≤ 1 sentence with attribution in context_notes.
- Remaining pool after this lane + B497: cooperative-topk cluster occupancy (vllm 6f7845a9), wide-load weight-only projection (tensorfold ec584914 arc), topk-merge-bitonic (uzu 858e82a), compile-cache-key cluster (mlx 4bd10b4+f76610a), ggml-scheduler-grow-in-place (llamacpp 2ce91a9) — the next slices' rows, untouched by this lane.
- The p521 deny-gate verification (T4's NO ACTION row): `./scripts/deny_gate.sh` ran clean at close-out (pin 0.13.3 = the unaffected band, zero P-521 usage in the tree — the sweep's NO ACTION verdict stands, no ignore row needed).
- The EN-RANGE repair found 7 latent embedded-arm defects in B485/B490/B494/B496's fixture-bearing rules (the standalone fixtures passed at their landings; the embedded copies fail the harness cascade) — filed `.issues/278` for their owners; the 6 B479/B480 pre-registered-cell fails unchanged.
