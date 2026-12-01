# Research 455: trymirai/uzu @ exp/ane — the ANE prefill-offload branch (first full-source uzu distill)

**Status:** LANDED 2026-12-02 — Batch 443 (Plan 423 executed by zed-3aa8bb3a@amo; the landing row lives in `.distill/001_mining_queue_snapshot.md`)

## Landing delta (2026-12-02, zed-3aa8bb3a@amo)

- T0: tip UNMOVED (`f1968388` still the exp/ane head; zero re-pin); **the `ane` dep license RESOLVED — computer-graphics-tools/ane @ fc5f226 is MIT** (LICENSE in-tree, "Copyright (c) 2026 Computer Graphics Tools"; Cargo.toml `license = "MIT"`; fc5f226 == the dep tip, 0 commits past — lane-intel item 3's staging gate CLEARED, the crate is the next ane-domain distill lead). All 11 staged lead shas re-verified ANCESTORS. Every quote anchor byte-verified at the pin; the unread list CLOSED (stream.rs, transformer.rs, residual.rs, normalization.rs, mlp/*, linear/{mod,output_stack,matmul,ane_weights,input_preparation/*}, decoder.rs, command_buffer.rs + Segments, both unit tests, the wrap seams, layer_pipelines_prefill).
- T1 dedup re-verified at landing HEAD `71fd37a0` (post-Batch-442): R1's contract axis zero owners; all six kinship hosts re-read; Batch 442 took `entries_gpu_176` (kernel 1157→1159), so R1 landed as `entries_gpu_177`.
- T2/T3: R1 `hadamard-rotation-lives-inside-the-offload-layer` (category D, NotBenchable) + faces F1/F2/F3/F5 count-neutral on their hosts (F1/F2/F5 in the ane corpus notes, F3 on gpu_134's gpu_concept); F4 = the B105 positive-instance RECORD in R1's gpu_concept; F6 folded into R1's admission clause.
- T4: fixtures b443 standalone 6/6 debug AND -O (the gate caught ONE authoring defect: the chunk-pair expectation used constants inconsistent with the model's max_tokens — the honest pair re-derived; uzu's own constants live in the unread ane crate); fixture arms EMBEDDED in opt_pattern — G1 cascade GREEN.
- T5: G1 census PASS 302 green / 0 FAIL / 858 parse-only / 1160 rows (186.4s-class release run); lib 4041/0 default + 4072/0 rust_perf_bench + kernel_opt,ane 4041/0; clippy −D ×3 postures clean; retrieval floors HELD both lanes 30/0 no re-pin; fmt gate PASS 978 files; pins_manifest --write (kernel_opt 1159→1160; the D category 291→292); count web one-landing (AGENTS head, README row, .docs standing-total line, router total, health_views 1160/1937, the three re-pin trails).
- T7: lane-intel (a) the league-doc uzu opponent-watch line — filed as a separate riir-ai docs commit (the B442 sequencing precedent); (b) the ane crate staged as the next ane-domain distill lead — its license gate now CLEARED; (c) the specdec×prefill chunk-state note rides this note's lane intel unchanged (the pause stands).

## Source + provenance

- URL: https://github.com/trymirai/uzu, branch `exp/ane`.
- **Pin: `f1968388b7e64ba45df218083c3c603b45899084`** (exp/ane tip, blobless clone `.raw/uzu`, read 2026-11-29; clone removed at verdict commit). MIT (Mirai Tech Inc.), LICENSE verified in-tree.
- Branch delta vs `origin/main`: **12 branch-only commits**, +2552/−329 across 34 files, dated 11-27/28. Foundational commit `f94f4395` "Add Metal ANE prefill offload"; the paired-prefill×specdec enablement `bebd2de7` (Dan Yeh, 11-27).
- **First full-source uzu verdict.** Prior coverage was file/commit-level only: B105 mined uzu's hazard tracker (`@ 115609b`, backends/common/encoder.rs + hazard_tracker.rs + allocator), B274 mined the trellis Hadamard runtime-specialize (`@ 034294c`), B299 landed the #1022 weaver mode-specialize rule, B307 landed the #1030 soft_cap face, B302 dropped #1026, the watch passes staged the specdec/GDN lead pool.
- **All 11 staged 11-24 lead shas verified ANCESTORS of this pin** (`a0aafd7`, `254d51d`, `b226cca`, `7e949d3`, `45cd491`, `91fc416`, `b9a96d0`, `52eed7d`, `8b666cc`, `fba284d`, `63d7127` — merge-base --is-ancestor both branches): a batch at this pin sweeps the staged pool at T0.
- New dependency: `ane = { git = "https://github.com/computer-graphics-tools/ane", rev = "fc5f226ead18986eb1d6e3d136c1800db425cdfb", features = ["metal"] }` — a pinned git dep in a third-party org, admitted via deny.toml `allow-git`. **That crate is a follow-up SOURCE** (its `w8a8` module owns Session/Layer/Queue/Program, the Step protocol, WeightSource W4/U8/U2, Rotation, TOKENS); unread here — staged as the next ane-domain distill lead.

## The branch surface (what the ANE experiment ships)

- **ANE prefill offload** (`backends/metal/ane/mod.rs`, 343 L + `program.rs`, 220 L + `linear/ane_weights.rs`, 53 L): FFN programs built on demand per MLP shape; optional projection offload (`projections: gpu_core_count <= 10` — small-GPU tier); BF16 activations only.
- **Two-regime placement**: `MIN_TOKENS = 256` (smaller batches stay on the GPU — the ANE fixed cost dominates), `MAX_TOKENS = *TOKENS.end()` (larger not compiled for). `input_basis()` answers `AneUnrotated` vs `GpuExpected` per batch; `encode_for_basis` refuses typed `InputBasisUnavailable`.
- **Chunk-pair pipelined prefill** (`pipelined_chunk_lengths`): prompt cut into an EVEN number of near-equal chunks (≤ 2·MAX_TOKENS total, short prompt one chunk); pairs overlap layer-by-layer (GPU layer of chunk B hides under ANE layer of chunk A). Test: `ane_chunking_test.rs` pins evenness/boundedness/coverage over 1..=9000.
- **Rotation inside the offload layer**: `WeightLayer { input_rotation: Rotation { block_size: 32|128, signs }, output_rotation: Option<32> }` — sign vectors + block sizes carried on the bound layer; the GPU path's `pre_norm` receives `apply_input_rht`/`input_basis == AneUnrotated` and SKIPS its own RHT when the ANE will apply it (`transformer_layer.rs`: `Normalization::new_with_unrotated_input`, `encode_with_unrotated_input`).
- **Enumerated weight admission** (`weight_layer()`): U4 zero-point (group 32, unsigned, strides pinned), U8 symmetric, U2 MLX scale+bias; `GroupOutput` scale layout, `scale_stride >= rows`; code-layout table per format (W4 admits InterleavedRows, U8/U2 refuse it); BF16 weights, no biases; per-conjunct typed `None` refusals.
- **Fail-local + retire**: per-layer bind failures stay local ("the layer stays on the GPU", loud eprintln); ANE unavailable (`is_retired`) errors the in-flight prefill and retires the session.
- **Residency integration** (`new_host`): ANE-created `id<MTLBuffer>`s join the context's `MTLResidencySet` via add/remove callbacks; `peak_memory_usage.fetch_max(current_allocated_size)` feeds the census.
- **Command-buffer machinery** (`command_buffer.rs`, +446): `Access { range, write }` declarations feeding barrier tracking (`command_buffer.access(&accesses)`); `Segments` — the encoding cut into committed command-buffer segments AT EVENT BOUNDARIES (cross-engine waits are legal only across commits); `fail()` callable from any thread; `signal_event`/`wait_event` over `MTLSharedEvent`; the `Queue` trait executes the `ane` crate's Step protocol (Dispatch/Signal/Wait) on one encoder.
- **Specdec × paired prefill** (`bebd2de7`): `prefill_chunk_lengths` drives the loop; the speculator state advances per chunk (`speculator.encode_accept` per chunk, "Prompt features have already advanced the speculator state"); `PendingMlp::abandon` drains a started call.
- Provenance note in-source: the FFN program is "adapted from Splash (incoai/splash, commit 031a25a) `runtime/ops/AneFfn.cpp`, Apache-2.0. Not affiliated with Splash."

## Ranked candidates

| # | pattern | source | grade | notes |
|---|---|---|---|---|
| R1 | `hadamard-rotation-lives-inside-the-offload-layer` | `ane/mod.rs` WeightLayer/Rotation + `program.rs` InputBasis + `transformer_layer.rs` apply_input_rht | **B+/A− LEAD** | The offload-boundary rotation-placement law — see below. Zero corpus owner; SECOND independent stack instance (splash `rotationBlob` lane intel, Research 344, never landed + uzu ships it in Rust with the basis contract). |
| F1 | chunk-pair engine pipelining | `ane/mod.rs` pipelined_chunk_lengths + stream.rs | **FACE** | Positive-instance/second-stack of the OWNED `ane-hybrid-pipeline-block-granularity-not-layer-interleave` (the fixed_code shape: "the ANE runs block k's FFN while the GPU mixes block k-1's layer" = uzu's overlapped pairs verbatim in law). Face text: one command-buffer timeline, the Session/Layer split decides steps, MTLSharedEvent signal/wait cross-commit, the even-chunk constraint is the pairing license. |
| F2 | prefill-scale floor + shape ceiling | `MIN_TOKENS` 256 / `MAX_TOKENS = *TOKENS.end()` | **FACE** | On the owned `ane-prediction-gap-fewer-bigger-calls`: the prefill-scale instance of the fixed-cost floor + the TOKENS window as the compiled-shape ceiling ("larger ones are not compiled for"). |
| F3 | accelerator-created buffers join residency + census | `new_host` | **FACE** | Second instance of `table-reached-buffers-declare-residency` (gpu_134/B320: indirect/program-created buffers must be DECLARED into the residency set) + the `fetch_max` peak-memory census feed beside the B369 residency-accounting family. |
| F4 | hazard-tracker access declarations for ANE launches | `command_buffer.rs` `Access{range,write}` + `access()` | **POSITIVE INSTANCE — record, never re-grade** | The B105 rule `hazard-tracked-aliasing-scratch-allocator` WAS MINED FROM THIS REPO (@ 115609b). The branch extends the same tracker's declaration surface to ANE launches (constants + buffers). The corpus already owns this mechanism from uzu's own code — a batch would cite, not land. |
| F5 | device-tier projections gate | `projections: gpu_core_count <= 10` | **FACE (thin)** | On `ane-split-share-per-silicon-never-interpolated`: the placement BREADTH is keyed on device class (small GPUs offload projections too). Face-or-drop at authoring. |
| F6 | enumerated format-admission conjuncts | `AneWeightLayer::new` + `weight_layer()` | **FACE (fold into R1)** | gpu_78 `fa-fast-path-validated-exact-shape-admission` + B168 `route-bound-at-construction-hot-closure-shape-predicate-only` family — the bind-time enumerated admission with typed refusals; folds into R1's contract section as its admission clause. |
| D1 | event segmentation on the encoding | `Segments` | **DROP/thin** | Adjacent to B215 `staggered-segments-two-queue-fences` (cross-queue overlap + fence/event placement), `chunk-encoder-submits-below-driver-limit` (B206 rider), entries_45 one-event-per-side (the event-OWNERSHIP law — uzu's writer split lives in the `ane` crate, unread). No bounded unowned axis visible from this pin; re-grade only if the ane-crate follow-up opens it. |
| D2 | supply-chain pin hygiene | deny.toml allow-git + pinned revs | **DROP** | House practice, not a rule. |

### R1 — the lead, in full

**Law:** when a Hadamard/orthogonal-rotated projection offloads to a second engine, the rotation rides the OFFLOAD CONTRACT — carried as engine-visible constants (sign vectors + block size) on the bound layer and applied by the engine that runs the math — never rotated twice, never silently re-placed. The runtime contract is a DECLARED INPUT BASIS: the caller asks the layer which basis it will feed (`AneUnrotated` when the offload serves this batch, `GpuExpected` otherwise), the producer that would normally rotate (uzu's `pre_norm` via `apply_input_rht`) skips its own rotation exactly when the basis says the engine applies it, and an unavailable basis refuses TYPED (`InputBasisUnavailable`) instead of guessing.

**Why it is a rule, not a face:** two independent stacks arrived at the same placement (splash bakes the rotation into the compiled ANE program as a constant-blob conv + pre-rotates weights one layer ahead — Research 344 lane intel, never landed; uzu carries signs+block on the WeightLayer and declares the basis on the encode API). The wrong forms are concrete and bounded: feed rotated activations to a layer that rotates again (double rotation — wrong values), rotate on the GPU AND in the engine (a full wasted RHT pass per projection per chunk), or rotate on neither (the offloaded math runs in the wrong basis — silent wrong, the `ane-int8-matmul-shape-silent-wrong-gate` class). The fix space is the contract: rotation fields on the bound layer + basis declaration on the encode API + typed refusal.

**Regime:** an offload boundary (ANE/NPU/foreign engine) crossing an orthogonal-rotated projection with a mixed-placement host (some batches on the engine, some on the GPU).
**Anti-regimes:** weights pre-rotated at pack time (the load-bake family — gpu_66 — owns that pole; never rotate twice); single-engine hosts; consumers reading raw coordinates outside the rotated form (the B339 tying law's boundary).

**Kinship (adjudicated in-rule at authoring):** gpu_144 `immutable-operand-device-resident-per-buffer-type` (rotation constants resident beside the consumer — the PLACEMENT axis; R1 owns the CONTRACT axis: who applies it and who is told); gpu_66 `tied-hadamard-output-fold-at-load` (pack-time bake — the other pole); gpu_100 `shard-granularity-lcm-never-cut-rotation-block` (rotation-block-aware sharding — compose); gpu_01 pre-rotate-query (the query-side amortization pole); B339 tied-rotation-invariance (the quantization-time law); `ane-int8-matmul-shape-silent-wrong-gate` (the silent-wrong refusal family).

**GOAT:** (1) NotBenchable-by-domain — Metal/ANE, the corpus's standing no-Metal-validator disclosure; suggestion-only decision-content per the dial9/B136 annotation class. (2) Exactness: CPU-testable fixture (basis declaration + skip + refusal + double-rotation-wrong-value arm). (3) Mechanism magnitude: one RHT pass instead of two, plus the silent-wrong hazard named. (4) Deterministic.

## Dedup evidence (greps at the 1154-rule kernel corpus + ane corpus + rust_perf, both vocabularies)

- `hadamard|input_signs|rotation…sign`: hits are the kinship set above (gpu_11 butterfly mechanism, gpu_66 bake, gpu_100 lcm, gpu_120 uzu's OWN trellis rule, gpu_144 placement, B339 invariance, gpu_01 pre-rotate) — **zero owner of the offload-contract axis**.
- `MTLSharedEvent|shared event|event chain`: entries_45 (splash one-event-per-side — the OWNERSHIP law), the ane seed corpus's idle-gap rule (which NAMES "Metal shared-event chaining (splash's method) show it too" — the gap is NOT hideable by chaining alone), decoupled-sf-sidecar (own-event pipelines) — **no owner of cross-engine Step-protocol chaining on one encoder**; folded into F1's face text, never a standalone rule.
- `barrier…track|declared access`: **B105 is the owner AND uzu is its source** — F4 records the positive instance.
- `pipelin|chunk pair|overlap layer`: B215 staggered two-queue segments (same-engine queue overlap) + the ane block-granularity rule (the cross-engine law) — chunk pairing lands as F1.
- `offload…rotation|basis…unrotated`: zero hits — R1 clear.
- ane-domain roster checked rule-by-rule (20 seed rules + the B358/B399/B401 additions): only the two named owners touch R1's surface.

## Lane intel (HIGH)

1. **League:** uzu's exp/ane branch = their ANE **prefill**-offload arm (FFN always; projections on ≤10-core GPUs; W4A8/U8A8/U2A8 weights; Hadamard in-layer; chunk-pair pipelining; specdec-×-prefill pairing). Recommendation: the league doc's uzu opponent-watch block gains a line — future uzu wheel releases may carry the ANE prefill arm; any future cell must disclose wheel-vs-branch and keep the serial/specdec posture-split law (Bench 1167's physics decomposition). NOT a scored-row movement (uzu is the M3-row non-scoring watch class; the branch is unreleased).
2. **Our league model does NOT ride this arm:** uzu's admission table (BF16 activations, W4/U8/U2 weights, no biases) structurally refuses ternary PQ2_0 — the same refusal class splash's ANE split showed for Bonsai (Research 344 finding 5). Our ANE lanes stay differentiated; the m5ultra prefill lane's levers are unchanged.
3. **The `ane` crate (computer-graphics-tools/ane @ fc5f226) is a staged follow-up source** for the ane domain: Session/Layer/Queue/Program + the Step protocol + WeightSource table + Rotation + TOKENS. Recommend staging as the next ane-domain distill lead (license UNVERIFIED — T0 check first).
4. **Specdec beat lane (1179/1183, paused):** prefill-side speculator state advances per CHUNK under pipelining (`speculator.encode_accept` per chunk; "prompt features have already advanced the speculator state"). Lane intel only — the pause stands.
5. **Staged pool subsumption:** all 11 staged 11-24 uzu lead shas are ancestors of this pin — a batch here re-verifies them at T0 inside the same clone.

## Product coverage

Additive only — the ane domain's serving-engine member count +1 (uzu joins mlx-serve/splash/liquidcodec/anemll lineage). No famous-Rust-lib family in play; uzu IS the famous surface (their CI benches macos-m3-max pools — they measure our hardware class).

## Honest caveats + unread-at-verdict

- **Branch, not release**: everything graded is an unreleased experiment; fast-moving (12 commits in two days) — batch T0 re-pins.
- **Unread (re-read at mine time):** the `ane` crate source (dep, not vendored — its Session/Layer/Queue decide scheduling, incl. the event-writer split entries_45 cares about), `stream.rs` full body (diff hunks only), `transformer.rs`, `residual.rs` (+149), `normalization.rs` (+117), `mlp/mod.rs` (+74), `output_stack.rs` (+49), `mixer/{attention,delta_net,mod}.rs`, `decoder.rs`, `dense.rs`, `common/context.rs` (+38), the `command_buffer.rs` Segments machinery beyond the grep excerpt, `command_buffer_handoff_test.rs`, the GUI source-policy files, the README ANE experiment template.
- `MAX_TOKENS`'s value lives in the ane crate (`TOKENS.end()`) — unread; cite as such.
- The splash FFN-program adaptation is disclosed by uzu in-source ("adapted from Splash … Not affiliated with Splash") — the F1 face credits both stacks.
- P113: every fix-shaped lead is uzu's OWN landed decision (their branch) — no outbound-PR lane exists. The ane crate's pin is their dependency decision.
- Absolute numbers: none quoted — the branch carries no benchmark numbers; the league caveats above govern any future cell.

## Queue slot

Nominal **Batch 431**, **Plan 423** (staged unclaimed), this note 455. Teardown: `.raw/uzu` removed at the verdict commit.
