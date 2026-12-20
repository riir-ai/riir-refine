# Research 475 — meshoptimizer distill

**Status:** LANDED (Batch 458, 2026-12-06 — entries_126, the five rules R1–R5 landed exactly as graded; the pre-registered two-metric fixture executed 7/7 standalone debug AND -O with the reversed-order falsifier arm green — ACMR ties 0.2689==0.2689 across the two pipeline orders while the overfetch axis regresses 59%; the VALIDATOR FALLBACK clause fired as pre-registered — the rust_perf_bench template prices ns/iter+allocs only, a two-metric conjunction on modeled renderer behavior is inexpressible, so R1 landed suggestion-only bench_spec None with the fixture the executed evidence; lane intel T7 recorded-not-filed: the game body-LOD quadric-upgrade issue rides the landing row verbatim, the adopting lane files it)

**Source:** github.com/zeux/meshoptimizer @ `a225a5772c29aef9fc8c182791dcaba048817cf9` — MIT © 2016-2026 Arseny Kapoulkine, v1.3-era tip (merge of PR #1116 `simdtune`); shallow clone `.raw/meshoptimizer` read 2026-12-06 on m3 (user-directed @distill: "may be new goat for our LOD"), removed at the verdict commit. ~8.5k lines across 21 `src/*.cpp` + `meshoptimizer.h` (89 `MESHOPTIMIZER_API` declarations), plus two in-tree companions: `gltf/` (gltfpack) and `demo/clusterlod.h` (continuous cluster LOD, same author, MIT).

**Verdict (the queue row): YES B− corpus / LANE INTEL HIGH — the game body-LOD lane / PRODUCT COVERAGE YES — seeds the mesh-processing family (0 corpus owners).**

## Domain routing

`rust_perf` (layout/caching; R3–R5 need a category call at authoring — closest existing buckets layout/caching). NOT `kernel_opt` — host CPU mesh processing, zero kernels (the CPU-SIMD-vs-kernel trap named: `vertexcodec.cpp`'s SIMD transpose is CPU SIMD → `rust_perf` simd at most, and it lands annotation-only below). NOT `sec`. NOT `shader_perf` — its existing "LOD" rules (`loop-carried-sample-to-explicit-lod`, …) are TEXTURE-sampling LOD, a different domain that shares only the word.

## Provenance chain (the library cites its own upstreams in-file; all verified at the pin)

- **Vertex cache:** Tom Forsyth, Linear-Speed Vertex Cache Optimisation 2006 + Sander/Nehab/Barczak 2007 (`vcacheoptimizer.cpp:5-10`); score tables "Tuned to minimize the ACMR of a GPU that has a cache profile similar to NVidia and AMD" (`:20`, verbatim).
- **Simplification:** Garland & Heckbert 1997 + Garland 1999, Lindstrom 2000, Teschner et al. 2003, Van Sandt et al. 2019 (interpolation search), Hoppe attribute quadrics 1999/2000 (`simplifier.cpp:23-30`).
- **Spatial order:** Fabian Giesen, Decoding Morton codes 2009 (`spatialorder.cpp:7`, `part1By2`).
- **Overdraw:** Sander 2007 (`overdrawoptimizer.cpp:5-9`).

Maintenance: 10-year mature library, stable C API, packaged in Debian/Ubuntu/Nix/Arch/vcpkg/Conan, the three.js/Babylon/bevy-ecosystem standard; provenance only — patterns are timeless.

## Ranked candidate table

| # | pattern | source | grade | notes |
|---|---|---|---|---|
| R1 | `pipeline-order-cache-before-fetch-reorder` — the optimize pipeline's ORDER is the decision content: index → **vcache (Forsyth/ACMR)** → (optional overdraw) → **vfetch** → quantize → filter → shadow-index; the load-bearing pair is cache-BEFORE-fetch (fetch reorder re-numbers vertices and would destroy the triangle order the cache pass built) | README "Core pipeline … (the order is important!)"; `vcacheoptimizer.cpp`, `vfetchoptimizer.cpp` | **B — the lead** | fixture route (rewired per verdict round 1): TWO modeled metrics — (a) ACMR miss count over a modeled 16-entry FIFO post-transform cache must NOT regress AND (b) fetch overfetch (the `meshopt_analyzeVertexFetch` ratio: bytes fetched ÷ unique vertex bytes under a modeled cache line) must IMPROVE — because a single-ACMR axis is ORDER-BLIND: the REVERSED order (fetch→cache) ties or wins ACMR (the cache pass still reorders triangles last) while REGRESSING overfetch (the vertex order was fitted to the pre-cache triangle order) — the pre-registered falsifier IS that reversed-order arm. B440 `clone-directory-whole-when-every-entry-qualifies` model-FS op-count precedent; pre-registered fallback to suggestion-only if the validator refuses the modeled two-metric axis. NotBenchable-on-wall (the win is GPU cache behavior). Magnitudes ours to prove at authoring (the tuned tables target a cache-16 ACMR ≈ 0.6–0.7 class per the source's own tuning comment) |
| R2 | `spatial-morton-presort-before-vertex-optimization` — quantize positions to 20 bits/axis, Morton-interleave, sort vertices; improves the downstream locality of every later pass | `spatialorder.cpp` | B− | adjudicate at authoring vs kernel_opt entries_popcorn's in-rule note "a simple rectangular tiling beat Morton order in practice" — that is a DEVICE tile-traversal data point; THIS is a HOST vertex-buffer layout pre-pass; distinct, cite both directions |
| R3 | `simplify-locks-seam-border-vertices` — quadric edge collapse with a vertex-KIND collapse lattice (manifold/border/seam/complex/fringe; "collapsing kind A into kind B preserves the kind B in the target vertex", verbatim `simplifier.cpp:308-312`), `meshopt_SimplifyLockBorder` (`meshoptimizer.h:469`), attribute-aware quadrics (Hoppe) so UV/normal seams and borders survive simplification | `simplifier.cpp:23-30,308-327,2333-2641`; `meshoptimizer.h:469-473` | B− | the LOD-generation correctness law: simplify without seam locks cracks UV/attribute seams; maps 1:1 onto the body-LOD generator upgrade (lane intel) |
| R4 | `sloppy-simplify-fast-path-exact-for-final-tiers` — `meshopt_simplifySloppy` (vertex clustering, target_error [0..1], honors vertex_lock, returns result_error) vs the exact quadric path; clusterlod.h AMPLIFIES sloppy clusters' error by a factor (`simplify_error_factor_sloppy`) — the source's own quality-cost budget | `meshoptimizer.h:571-580`; `demo/clusterlod.h` | C+/B− | two-regime algorithm selection; measurement-honesty flavor (budget the loss into the metric) |
| R5 | `overdraw-reorder-optional-two-regime` — overdraw sits in the pipeline as "(optional)"; the in-repo reference consumer gltfpack NEVER runs it (grep `overdraw` over `gltf/` at the pin: EMPTY); the Sander tradeoff (ACMR vs overdraw) is hardware/posture-dependent | README; `overdrawoptimizer.cpp:5-9`; `gltf/` grep | B− | "don't run it blind" — vertex-bound vs pixel-bound two-regime; the empty-gltfpack grep is the decision-content witness (method stated) |

Drops (transparency): meshlets/`meshletutils.cpp` + `clusterizer.cpp` + `clusterlod.h` (GPU-driven-rendering prep — kernel_opt-adjacent host orchestration, no consumer lane in our stack; clusterlod stays record-only — the level-mesh axis it would serve is decided out of scope (sprint!344 line 48, verbatim: "Level mesh with no LODs — superseded …"; the record names the AXIS, never clusterlod — attribution fixed per verdict round 1)); `remesher.cpp` (isotropic remeshing, 974 lines, no consumer); `stripifier.cpp` (legacy technique); `tangentspace/quantization/opacitymap/rasterizer` (asset utilities, no bounded rust_perf fix-space); `vertexcodec/indexcodec` SIMD codecs (format decision content, thin fix-space — annotation only); `allocator.cpp` (ambient arena discipline); `vfetchoptimizer` remap body (ambient; the ordering law is R1's).

## Dedup evidence (live greps at corpus HEAD, 2026-12-06)

- `vertex.?cache|forsyth|tipsy|acmr|overdraw|quadric|meshlet|simplif|spatial.?sort|morton|stripif|index.?remap|meshopt` over `src/**/*.rs`: **zero owners** (the hits were unrelated: clippy proposer internals named `simplify*`; kernel_opt gpu_103/gpu_116 unrelated).
- `\b(lod|meshlet|vertex.?buffer|index.?buffer|triangle)\b` over both corpora: **zero mesh-family owners** ("index buffer" hits are an unrelated top-K selection rule; "lod" hits are shader_perf texture-LOD — different domain).
- Mesh-processing family size: **0 rules** — the family is new.

## GOAT axis

R1 is the single benchable-shaped candidate via the MODELED-METRIC route — rewired per verdict round 1 to the TWO-METRIC pair (ACMR non-regression + fetch-overfetch improvement; the reversed-order arm is the falsifier — the original single-ACMR axis was order-blind and would have crowned the WRONG order; the B440 model-FS op-count precedent), with the pre-registered fallback to suggestion-only if the validator refuses the modeled axis. Criteria 2–4 hold (exact semantics: integer miss counts; magnitude story: naive order ≈ near-1.0 ACMR vs the tuned ≈ 0.6–0.7 class at cache 16; deterministic). R2–R5 are NotBenchable-by-domain (GPU render metrics / mesh quality — the validator prices host wall/allocs) — the Batch-136/dial9 annotation class, suggestion-only decision content, never a demotion. Expected after ~50% falsification: **3–4 rules + 0–2 faces**.

## Lane-intel — the game body-LOD lane (HIGH)

Mapped lane: **the game body-LOD lane** — producer `riir-game-sdk/crates/riir-vessel/src/lod.rs` (pack-time `_lod1` twins, sdk issue 047), consumer tier selection mmorpg-remake `.plans/060_limelight_lod_render_half.md` + mmorpg-render `.proposals/001` (render half: `LodPolicy` full/twin hysteresis + `LruArtCache` byte-budgeted decode cache), lane record confirmed live in `mmorpg-sprints/.issues/344` ("Body LOD + presence budget — LOD ladder + bounded decode cache (sge plan 060); impostors past the full-body presence limit. Landed.").

The delta (verified in-source both sides):

1. **Our decimator is vertex clustering on a grid** (lod.rs module doc, verbatim: "the decimator is vertex clustering on a grid derived ONLY from the source data") — the same algorithm class as meshopt's `meshopt_simplifySloppy`, i.e. the LOW-QUALITY tier of meshopt's own ladder. clusterlod.h goes further and amplifies sloppy-simplified clusters' error by a factor — the source's own acknowledgment of the quality cost.
2. meshopt's exact ladder — quadric edge collapse (R3's seam/border locks), attribute-aware (`simplifyWithAttributes`), incremental `WithUpdate`, prune, per-call `result_error`, `simplifyScale` normalization — is the quality tier we do not have. At our fixed 50% budget the quadric path is the reference standard for LOD quality.
3. Transferable cleanly: swap the decimator core inside `decimate_doc`; the contract stays ours (skip-loud per unsupported class, ≤`MIN_DECIMATE_TRIS` verbatim copies, texture re-pointing, node/clip/material untouched); extend `LodStats` with the measured `result_error` (the achieved-ratio disclosure precedent already exists in lod.rs).
4. NOT transferable / gated: (a) **skinned meshes** — our generator merges skin weights per merged vertex; meshopt's attribute-aware mode can carry joints/weights, but a bip01-GLB skinned cell must pass before any claim; (b) **clusterlod.h continuous cluster LOD** — the level-mesh axis it serves is decided out of scope (sprint!344 line 48, verbatim: "Level mesh with no LODs — superseded by our measured split: scenery batching + body LOD; do not re-litigate"); the record names the AXIS, never clusterlod — the record-only grade rests on that axis closure plus the absence of any cluster consumer lane (attribution fixed per verdict round 1); (c) **error-derived swap distances** (`result_error`/`simplifyScale` → gltfpack-style LOD distance selection) — `LodPolicy` is distance-ring based by design (full 24/band 8/instant 48 tiles); an error-metadata wire is a consumer-side change — follow-up option, not a recommendation.
5. Determinism tension (the adopting lane's T1): lod.rs is byte-reproducible by construction; meshopt simplify is deterministic per input, but cross-compiler/cross-platform fp receipts and any port's determinism are UNPROVEN here — must be a gate, never an assumption (the vessel byte-reproducibility law).
6. Adoption vehicles (T0 decision; the verdict does not pick): `meshopt-pure` (pure-Rust port of v1.3, qbart release post — completeness/determinism unverified, verify at adoption) · `meshopt`/`meshoptimizer` crates (C bindings via cc — a new C toolchain in the editor's Windows cross-compile; mmorpg-editor BOUNDARY check) · gltfpack as an external pack-time CLI (toolchain dep).

Offered follow-up: file a **mmorpg-sprints issue** ("LOD generator quadric upgrade — meshoptimizer distill 475") naming: T0 vehicle pick, T1 determinism receipt on real creature GLBs, T2 skinned-mesh cell, T3 GOAT A/B vs the clustering incumbent at EQUAL triangle budget (pre-registered: G1 contract parity + digest pins; G2 quality axis — position error + the editor `just capture` diff; G3 pack-time wall delta bound + non-LOD outputs byte-identical; G4 `_lod1` byte budget vs the `LruArtCache` budget), T4 skip-loud parity. Per the skill the verdict does not file the sibling issue — the adopting lane does.

## Product coverage

New family: **mesh processing** (0 owners). Famous-lib relevance: meshoptimizer is the glTF/three.js/Babylon/bevy-ecosystem standard (Bevy's meshlet/virtual-geometry work builds on it); the rules fire at game/asset-pipeline consumers (the bevy/wgpu class — the corpus's bevy family is the nearest neighbor). Follow-up pool (accumulation clause armed): `meshopt-pure`, `marcogomez/optimesh` (pure-Rust ports), JMS55's bevy meshlet lane, zeux.io vertex-cache article series, `gltf/README.md`.

## Caveats

- C/C++ source — the transcription law applies (language never a gate; fixtures are original Rust).
- Unread at depth (re-read at mine time per Protocol A): `simplifier.cpp` body beyond the cited blocks (~2.9k lines total; header comments + vertex-kind lattice + flip check + API verified), `vertexcodec.cpp` internals (1.9k lines, annotation-only anyway), `clusterizer.cpp`, `meshletutils.cpp`, `remesher.cpp` body, `rasterizer/opacitymap/tangentspace/quantization/allocator` (names skimmed only), `stripifier`, `vfetchoptimizer` body, `indexanalyzer/indexgenerator` bodies.
- Depth-1 clone — no history archaeology; sound (no fix-shaped leads: every mechanism is the source's own landed decision, P113 present-at-pin by construction; outbound-PR empty).
- meshopt-pure/optimesh claims are release-post-level; verify crates.io + tests at adoption.
- The gltfpack-overdraw claim is a grep-empty proof at the pin (method stated above).

## Verdict record

Delegated-owner negotiation (request_verdict, claude_code reviewer): **AGREE round 1, session `afbcb1b8-e581-48a0-bb12-74e89ab2f606`, 2026-12-06** — the gate ran POST-filing (the verdict was committed `185fae385` without it, a process miss the owner challenge surfaced) and caught a real technical defect, which is the argument for the gate's new non-optional status in the distill SKILL.md. Conditions folded: (1) R1's pre-registered axis rewired to the two-metric pair above — the original single-ACMR axis was order-blind; (2) the verdict-gate mandate folded into the distill SKILL.md; (3) the sprint!344 clusterlod attribution tightened (the record closes the level-mesh AXIS, it does not name clusterlod). The reviewer independently verified: the commit + note, the lod.rs clustering quote, the zero-owner greps, the routing, and the SKILL.md's then-absent negotiation requirement.

## Queue slot

Plan **442** (`.plans/442_meshoptimizer_mesh_processing_batch.md`, STAGED UNCLAIMED), nominal **Batch 458** (457 landed `b4a367f98`), entries_126 target, highwaters bumped same commit (research 474→475, plans 441→442). `.raw/meshoptimizer` removed at the verdict commit.

Session: zed@m3, epoch 1796592000.
