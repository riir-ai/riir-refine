# 314 — xirtus-stack distill program ledger (13 repos, nothing missed)

**Status:** OPEN — program verdict recorded (`.research/639_xirtus_stack_distill.md`, gate session `e807c7a8-9fd3-4237-93cc-0ea2078bd22a` r2 AGREE); tranches staged in `.plans/635_xirtus_stack_mining_tranches.md`; every candidate below carries a destination (batch / FACE / POOL / DROP). This ledger is the "don't miss any" carrier the owner asked for — claim work with a lease on the batch plan, never on this file.

## Pins (all shallow-cloned at riir-refine/.raw/, KEPT until each batch landing)

Mapsynth `8b407c5f54c6` MPL-2.0 · polymour `8234e5a1af20` GPL-3.0 · Foreplay `2df00741a6de` per-crate split · genny `2c9d0e028e14` mixed (root+4 crates GPL; shared foreplay-* mostly MPL — `foreplay-physiology` is GPL, the prefix does NOT imply MPL) · fauna `1f215315b611` MPL-2.0 (= Foreplay shared-crate set) · uvea `34699c2f2e6b` MPL-2.0 (= foreplay-eyes standalone) · flora `71137ee97745` MPL-2.0 · xirtus-Instinct `9fd62902d4870` MPL-2.0 (spec-only) · eris `0b5ffbd644d1` MPL-2.0 (Foreplay canonical, 6h sync) · Tessera `6e95ce493d13` MPL-2.0 (quarry = Foreplay foreplay-quarry carrying copy) · neptune `b58d15aecd8e` MPL-2.0 · rockforge `432a41dfc682` per-file (runtime MPL, tooling GPL) · missdaisy `a95d34ecd5ef` (spec-only).

## Rule roster — every candidate by name

### Batch 625 (tranche A, GOAT-eligible benchable — plan 635 T1)
| # | rule | source | anchor | pre-registered cell |
|---|---|---|---|---|
| R3 | state-diff partial rebake → upload rects (face-or-rule vs entries_61/143) | MapSynth | events.rs:1093, :475 | footprint sweep {5/25/50/75/~100%}; ≥20× at 5–25%; ~100% ties-or-loses |
| #1 | whitewater cell-key grid rebuild (DEFAULT FACE vs csr-index + dense-id rules) | polymour | physics/whitewater.rs:1-14 | cell decides rule-or-face; n≥10k |
| #2 | LM solver per-damping scratch (DEFAULT FACE vs split-scratch + swap-hoist rules) | polymour | cad_sketch.rs:262-404 | alloc axis at n≥200 |
| #3 | interval-skyline NON-bitmap form (placement-scan-collision-jump owns bitmap variants) | polymour | uv.rs:1020 (`fn skyline`) | ≥2× @8k islands, ≥5× alloc cut |
| F2 | 3×3 symmetric Jacobi eigensolver (control: nalgebra SymmetricEigen) | flora | splat.rs:1118 | ≥1.5× + accuracy bars + 1e-8 boundary arm |
| T1 | age-stamped lazy heap invalidation (deciding control: REAL decrease-key) | Foreplay foreplay-quarry (Tessera copy) | quarry/src/mesh.rs:286-336 | ≥1.3× vs real decrease-key; loss → face-or-drop |

### Batch 626a (shader_perf, ≤5)
| rule | source | anchor |
|---|---|---|
| R1 px-fade detail keep | MapSynth | tools.wgsl:39; solid.wgsl:115-132 |
| R2 variance→roughness mip absorption | MapSynth | trace_mips.wgsl:13-23 |
| U1 dilation-invariant iris ρ | uvea | iris.rs:10-25 |
| U2 refraction-aware mip atom | uvea | shaders/eye.wgsl:60-70 |
| N1 CDLOD zero-crack border morph | neptune | ocean_render.rs:927-941 |

### Batch 626b (kernel_opt, ≤5)
| rule | source | anchor |
|---|---|---|
| (a) UnifiedLeafTag bit-7 hetero meta-byte | Foreplay | sexos_gpu.rs:157-206 |
| (b) structure/transform version-split + typed refit receipt (C+ suggestion; cousin gpu_157 refit-slack named) | Foreplay | sexos_gpu.rs:1642-1730 |
| (c) ground-map reader watermark (FACE entries_gpu_131 + suggestion) | Foreplay | foreplay-ground/src/lib.rs |
| (d) foliage-sway LEANS temporal reuse (compose gpu_157) | Foreplay | wavefront_restir.rs header |
| G1 greedy vertex-coloring Gauss-Seidel dispatch | genny | genny-tissue/src/color.rs; anatomy_vbd.wgsl:330 |

### Batch 626c (rust_perf geometry, ≤5)
| rule | source | anchor |
|---|---|---|
| R1 Surface Nets family seed (union-find + asymptotic decider) | rockforge | sdf_caves.rs:405-440 |
| R2 dirty-region gradient-stencil halo (min−0.5v, max+1.5v) | rockforge | sdf_caves.rs:1128-1134 |
| R3 bounded weathering cap preserves radial bracket | rockforge | recipe.rs:615-624 |
| R4 cell-width floor for negative features (≥0.8h) | rockforge | quarry/stone.rs:674-678 |
| T2 perceptual-epsilon change gating + changed_since cursor | Tessera | ground/src/lib.rs:125-148, :166 |

### Batch 626d (sec + tails)
| item | source | destination |
|---|---|---|
| #9 wasm fuel host-cap-bypass | polymour | FACE on wasm_validator lane |

### FACE roster (land at the owner's next corpus touch if their batch is unreached)
| face | lands on | source anchor |
|---|---|---|
| MapSynth R4 event-content FNV seed | gpu_03 counter-derived-seed-stateless-noise | events.rs:271-288 |
| eris Taylor-lower-bound skip (2nd instance) | entries_87 lower-bound-precheck | inner.rs:254-285 |
| eris whim tie-break | gpu_187 tie cluster | brain.rs:924-932 |
| eris dear-latch corroboration | sec entries_117 enforcement-effect-latch | market.rs:199-231 |
| neptune N6 matched-clamp CPU↔WGSL parity | entries_88 reference-round-replication | ocean.rs:417-435 ↔ :1040-1052 |
| neptune N7 fixed-point atomic APIC (2nd instance) | entries_gpu_208 DET_I32 | flip.rs:35 |
| flora F5 blue-noise LOD transitions | march-handover-shared-random-channel | splat.rs:551 |
| Foreplay (e) Tiny-NeDO fixed-point accumulation | Issue-940 determinism family | foreplay-physics/neural_deform.rs:5-9 |
| genny G2 cache-line kit | entries_02 align-64 + gpu_21 write-ownership | wiggy_xpbd.rs:12-30 |

### UNCLAIMED POOL (listed by name — claimable with a lease, gate covers each claim)
MapSynth R5 (quantile-init k-means, fit.rs:75-77) · MapSynth R6 (fit-vs-paint honesty, METHOD.md rules 2-4) · neptune N2 (hex aperiodic tiling, ocean_render.rs:14-17) · N3 (non-blocking telemetry ring, acoustics.rs:1-16) · N4 (48-byte record contract, lip_extractor.rs:25-45) · N5 (two-regime fluid posture, lib.rs:9-13) · flora F1 (stochastic-rank prefix LOD, grow.rs:1035-1089) · F3 (Beer-Lambert crown AO, grow.rs:734-801) · F4 (TAA jitter guard, dynamics.rs:225-281) · Tessera T3 (reach-slack cull, scatter.wgsl:270) · T4 (empty-bucket draw suppression, gpu.rs:1000) · T5 (length-preserving wind arc, scatter.wgsl in_wind) · T6 (advected gust field, ground/wind.rs:44) · T7 (Felzenszwalb distance transform, quarry/seat.rs:110) · rockforge R5 (band-limited SDF, stone.rs:244-252) · R6 (measured bidirectional LOD admission, recipe.rs:102) · R7 (skin-projection erosion, stone.rs:440-472) · R8 (aspect-matched projection grids, recipe.rs:85-88) · genny G2 (XPBD kit, wiggy_xpbd.rs) · G3 (quasi-static stiff split, circulation.rs:6-13) · G4 (sparse subdivision + transpose, inverse_fit.rs:8-21) · G5 (swept-AABB + normal-gated nearest, solver.rs:289-310) · polymour #4 (BTreeSet audit neighbors, beyond.rs:728-775) · #5 (ReSTIR reservoirs, restir_svgf.rs:191-246) · #6 (CWBVH8 base layout FIRST-SEEN, cwbvh.rs:35-82) · #7 (Voronoi fracture + glue, fracture.rs:62-280) · #8 (4-RoSy remesher, retopo.rs:1338-1560) · #10 (3-way scene merge, beyond.rs:272-420) · fauna F1 (Froude gait, gait.rs:353-558) · F2 (pelt tiles, skin.wgsl:14-45) · F3 (fur-lock bundles, fur.wgsl:6-24) · uvea U3 (two-tier SSS ladder, optics.rs:15-17) · U4 (dome-exit caustic, eye.wgsl:75-90) · neptune FFT ocean solver (open pool item — excluded on dedup/value grounds for the corpus, the gpu_166 line is the slice scope note it is, never a ban).

### Follow-up scan — foreplay-net (added 2026-12-28, post-program)

The program's Foreplay lane read `foreplay-net` at HEADER level only (16.5k LoC, MPL-2.0, listed in the research-639 UNREAD list). A post-program coordinator scan found it is the stack's one genuinely transport-shaped surface — four mechanisms adjacent to riir-net lanes, none of them graded, none mined:

| mechanism | anchor | adjacent fleet lane |
|---|---|---|
| causal delta sync — sparse 32B cell-word diffs + bitpack/delta-RLE wire compression (`< 40 KB/s @ 20 Hz`, upstream claim), bounded out-of-order frame buffering, baseline ACK epochs, AOI eviction/re-entry | causal_delta_sync.rs (2,848 L) | riir-net egress coalescing + drain census; the game-sync wire lanes |
| dense 64-bit bitset spatial interest engine (intrusive spatial-hash grid; entered/stayed/exited deltas) | relay.rs:326-1083 | riir-games-cluster aoi_fanout_curator / AOI reveal bridge; riir-net relay fan-out |
| spatial shard authority handoff — GhostMirroring BEFORE boundary crossing, ≤1-tick commit, monotonic `authority_epoch` fencing vs split-brain | shard_handoff.rs:1-40 | riir-ai shard_rebalance; seal shard/scale lanes |
| UDP transport + jitter-buffer interpolation (riir-net has NO UDP lane today — WS/WT/TCP only) | udp_transport.rs (2,902 L) | riir-net transport tier selector (a UDP rung would be additive `TransportTier`) |

Status: **UNCLAIMED POOL** — grading needs a real read pass (all four anchors are header-read); a targeted distill verdict would open its own research note. Until then this row is the record; nobody may quote these mechanisms as mined.

### DROPS (recorded, never filed)
polymour binned-SAH CPU BVH (anti-regime of gpu_157) · smooth-union/marching-cubes (textbook iq smin + surface-nets naming lesson) · glue union-find (textbook DSU) · Poisson scatter (textbook) · CowMesh (CoW family owned) · Foreplay AgX (commodity), meshlet 64/124 partition (commodity), SexOS/Satin stack (unportable platform), ClassDB 471-class (unverified claim), 3JSE/REA (roadmap prose) · flora F6 GPU cull buckets (naive form owned rules improve on) · xirtus-Instinct + missdaisy as rules (spec-only) · missdaisy M1–M6 vehicle mechanisms (no fleet consumer, profit axis LOW) · rockforge rock_choices! macro + bounded() battery (sec `config-bound-checked-at-intake` B542 owns the shape) · eris goap/htn/mcts (textbook planners, faces only) · eris foreplay-ir (terrain recipe IR, no refine fit).

## Lane-intel filing recommendations (file + content NAMED here; sibling lanes act — this lane never edits sibling issues)

1. **seal-sprints** (procedural materials + living surfaces bundle): MapSynth events.rs Surface contract (event→soil-state→dirty-rect rebake; grass_tau recovery ↔ bevy_canvas_grass lanes), earth.rs layered soils + horizon.rs self-shadowing, flora T5/T6 wind arc + advected gust field (leaves/snow/grass lanes), Tessera ground wear→trodden plants, rockforge R7/R8 rock scatter, neptune N1 water LOD rings + waterfall lip/nappe chain, uvea mip recipe. Advisory; seal avatars stay authored Seal M art (genny/fauna procedural bodies are an authoring-variety option, never a runtime swap).
2. **riir-retro** (rhrc + pixel-it): Foreplay LumenZero tier-boundary compose/contrast note (rays near / cascade mid / analytic far — vs our reciprocal 2D form); MapSynth horizon maps; rockforge R1 surface-nets for voxel sprite-stack solid→mesh; Tessera T2 perceptual-epsilon for sprite-sheet diffing.
3. **riir-ai** (cognition): eris lane-intel top-3 (loosely() dispersal → hero hunt anti-convergence composing Issue-1340; learns_hour place×hour-bucket hazard memory → anti-camp, composing riir-stealth + kin_tombstone; Tiring repetition satiation → combo/command damp) + the R13 conservation-census corroboration (tests/town.rs:27-33). fauna Froude gait rides UNDER the brain+FSM (monster motor + pet_follow).
4. **seal-game-editor**: MapSynth material-authoring page idea (fit.rs loop + ab.md instrument); polymour mesh audit→autofix ladder as the export-path seam candidate; Foreplay FeelSpec SSIM/PSNR capture-gate amendment for `just capture`; genny glb_export + anatomy SoA contract ↔ imported-models/ARTB.
5. **riir-train**: foreplay-motion learned instinct net (18→22 pose net, foreplay-rehearsal trainer) — modelless-first law applies; record-don't-act.
6. **riir-net + shard/AOI lanes**: foreplay-net residual (ledger §follow-up scan 2026-12-28) — causal delta sync wire compression ↔ egress coalescing/drain census; bitset spatial interest entered/stayed/exited ↔ aoi_fanout_curator; GhostMirroring + authority_epoch handoff ↔ shard_rebalance / seal shard lanes; UDP + jitter buffer ↔ riir-net (no UDP lane exists today). Header-read only — grading owns a targeted pass before any of it is quoted.

## Procedure items (gate-ratified)

- **mapsynth-fit** skill — CANDIDATE ONLY; authored when the refab port lands (no consumer before then); trigger "fit/grow/author a PBR material from a scan"; boundary vs `shader-art` (GLSL authoring ≠ scan-to-preset fitting) and `pixel-it` (3D→pixel sprites) written into the eventual skill.
- **rust-developer** twin-ladder amendment (genny's 6-rung CPU↔WGSL ladder; cite `rust-port` for rung 2) — advisory.
- sge SSIM/PSNR capture-gate · polymour audit→autofix ladder · missdaisy simulate-not-animate counting falsifier — advisory notes, no sibling edits from this lane.

## Claim rules

Batch work claims a lease on `.plans/635` rows (48h, push is the arbiter); pool items claim THIS issue with a lease line; per-source attribution pins BOTH shas where repos share crates (genny/fauna; Tessera/Foreplay-quarry). GPL-3.0 sources (polymour, genny GPL crates, Foreplay studio crates) = transcription-only, decision content, original fixtures, never pasted source; adult-content domain (genny/fauna): mechanisms only, never anatomical content. `.raw/` clones removed at each batch's landing commit.
