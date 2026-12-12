# Plan 475: Batch 498 — the in-graph moe-cache slice (kernel_opt) + the uzu Hadamard FP32 faces

**Status:** OPEN — T0 in progress
**Claimed:** zed-f888178f@amo, 1797052554, expires 2026-12-14T06:00:00+00:00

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

- [ ] T0 — claim (this file + `.highwater` 474→475) + dual_allocation + claim lint, push BEFORE any corpus edit; coordination mail to zed-81b5aeb6@amo
- [ ] T0.5 — clones `.raw/b498-*` (llama.cpp blobless at `ade3100` + uzu at `730cb0f`/`f12a03d` pins), pin shas + licenses, read the three diffs in full, byte-verify every quote at the pins, P113 upstream-state re-check, dedup re-verification at landing HEAD (3+ vocabs)
- [ ] T1 — author R1 in `src/domains/kernel_opt/` corpus (category per the taxonomy read; context_notes carry the entries_35 boundary + the graph-capture fallback arm)
- [ ] T2 — F1/F2 faces folded on their owners (count-neutral; never re-owned)
- [ ] T3 — fixtures `corpus/fixtures/b498_fixtures.rs` (original Rust reproductions, the four-arm discipline; standalone debug AND -O green BEFORE corpus entry)
- [ ] T4 — gates: domain corpus tests + full default lib + clippy `-D` (default + no-default) + `pins_manifest.py --write` + retrieval floor gate + rustfmt touched files; the p521 deny-gate verification rides close-out (the sweep's NO ACTION row: pin 0.13.3 = unaffected band + zero P-521 usage — verify the gate is green, file the ignore row only if it reds)
- [ ] T5 — count web one-landing: pins_manifest + AGENTS + README + `.docs/11_domains/kernel_opt.md` row + health_views + router total + tests.rs chains + mod.rs membership + the category header
- [ ] T6 — verdict gate (`request_verdict`) BEFORE landing; session id recorded
- [ ] T7 — landing commit+push; `.distill/001_mining_queue_snapshot.md` LANDING row in the same push; score-bench/freeze/release-binary NOT owed if the delta is suggestion-only corpus (assert at T4)
- [ ] T8 — teardown: `.raw/b498-*` removed; df check; doc-sync + boundary pairing rows (katgpt-rs) in the same close-out

## Pre-registered notes

- Yield estimate: 1 rule + 2 faces (the staged grades: lead B, faces count-neutral). Expected falsification class: the in-graph cache law's fixture must REPRODUCE the host-round-trip-vs-in-graph split (the ≤8-token batch reads the device tensors, the graph-capture fallback keyed on use_cuda_graph), then the integration contract.
- No GOAT cells (GPU law cross-platform transcription, NotBenchable-by-platform asserted pre-landing per the Batch-485/493/496 posture) — re-asserted at T1 after the taxonomy read.
- Sources all MIT/Apache-2.0 (llama.cpp MIT, uzu MIT) — transcription-only posture, fixtures original.
- The plan follows the corpus transcription law: never paste source; quote ≤ 1 sentence with attribution in context_notes.
- Remaining pool after this lane + B497: cooperative-topk cluster occupancy (vllm 6f7845a9), wide-load weight-only projection (tensorfold ec584914 arc), topk-merge-bitonic (uzu 858e82a), compile-cache-key cluster (mlx 4bd10b4+f76610a), ggml-scheduler-grow-in-place (llamacpp 2ce91a9) — the next slices' rows, untouched by this lane.
