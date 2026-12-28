# 314 — xirtus-stack distill program ledger (13 repos, nothing missed)

**Status:** OPEN — Batch 626a (tranche B, shader_perf) LANDED 2026-12-29 (zed-a3eb2958@m3): 4 rules + 1 count-neutral face — R1 `px-fade-detail-keep` (NEW family PixelFootprint), R2 `variance-absorbed-roughness-mip` (Numerics, two in-source instances priced), U1 `dilation-invariant-feature-coordinate` (NEW family MapSpace), N1 `cdlod-zero-crack-border-morph` (StageTraffic), U2 adjudicated FACE on `loop-carried-sample-to-explicit-lod` (the refraction-footprint instance — the win IS the owner's explicit-LOD law; compose-cites branch-divergent-sample-select). Gates: lib 4340/0, clippy default + no-default -D clean (rust_perf_bench pre-existing red at HEAD, 73 errors, none in the batch's files — disclosed), pins_manifest --write (shader 28→32), fixtures b626a_perf 5/5 standalone debug AND -O zero warnings (the gate caught 3 fixture-authoring defects en route: a sweep that never straddled the keep window, a smoothstep helper with the wrong edge mapping, a px=0 polarity read — all fixed pre-entry), count web one-landing (AGENTS + README + health_views line/tree/order/total — the order pin moved shader ahead of docker at 32 > 31). .raw/{Mapsynth,uvea,neptune} KEPT (wave-2 pool rows named, same plan). Batch 625 (tranche A) LANDED 2026-12-29 (landed `02b566f97` + the verdict-e8e75a9c-r1 follow-up), zed-3f23f520@m3: T1 RULE, R3 RULE, #1 FACE (csr-index-via-prefix-sum), #2 FACE (caller-owned-split-scratch), #3 DEMOTED→FACE (falsifier fired: wall 1.07-1.21x < 2.0, allocs 8192→1 — rides caller-owned-split-scratch), F2 DROP (accuracy held, geomean 1.32x < 1.5, no owner rule — negative recorded). The r1 REVISE's five record fixes landed same-lease (bar provenance, mix/size corrections, T1 snippet + disclosures, profile labels, the committed cell source). Program verdict recorded (`.research/639_xirtus_stack_distill.md`, gate session `e807c7a8-9fd3-4237-93cc-0ea2078bd22a` r2 AGREE); tranches staged in `.plans/635_xirtus_stack_mining_tranches.md`; every candidate below carries a destination (batch / FACE / POOL / DROP). This ledger is the "don't miss any" carrier the owner asked for — claim work with a lease on the batch plan, never on this file.

## Pins (all shallow-cloned at riir-refine/.raw/, KEPT until each batch landing)

Mapsynth `8b407c5f54c6` MPL-2.0 · polymour `8234e5a1af20` GPL-3.0 · Foreplay `2df00741a6de` per-crate split · genny `2c9d0e028e14` mixed (root+4 crates GPL; shared foreplay-* mostly MPL — `foreplay-physiology` is GPL, the prefix does NOT imply MPL) · fauna `1f215315b611` MPL-2.0 (= Foreplay shared-crate set) · uvea `34699c2f2e6b` MPL-2.0 (= foreplay-eyes standalone) · flora `71137ee97745` MPL-2.0 · xirtus-Instinct `9fd62902d4870` MPL-2.0 (spec-only) · eris `0b5ffbd644d1` MPL-2.0 (Foreplay canonical, 6h sync) · Tessera `6e95ce493d13` MPL-2.0 (quarry = Foreplay foreplay-quarry carrying copy) · neptune `b58d15aecd8e` MPL-2.0 · rockforge `432a41dfc682` per-file (runtime MPL, tooling GPL) · missdaisy `a95d34ecd5ef` (spec-only).

## Rule roster — every candidate by name

### Batch 625 (tranche A, GOAT-eligible benchable — plan 635 T1)
| # | rule | source | anchor | pre-registered cell |
|---|---|---|---|---|
| R3 | state-diff partial rebake → upload rects (face-or-rule vs entries_61/143) | MapSynth | events.rs:1093, :475 | **RULE LANDED** (`state-diff-partial-rebake-returns-upload-rects`) — HEADLINE (diff-included producer, --release, the upstream tight-box mark_changed): 3.64x/3.74x/3.74x/3.40x at n=128/256/512/1024, baked fraction 12.5%/12.5%/11.3%/12.5% published beside each; the FILED bar ≥20x at 5-25% was INFEASIBLE, the ≥1.2x bar the results commit recorded is a post-hoc replacement (disclosed); the r2 over-marking artifact + its retractions in plan 635's measured block; ~100% sweep arm 0.975 tie-or-lose BOUND+PASSED |
| #1 | whitewater cell-key grid rebuild (DEFAULT FACE vs csr-index + dense-id rules) | polymour | physics/whitewater.rs:1-14 | **FACE LANDED** on `csr-index-via-prefix-sum` — build-only (the atom) 12.96-14.23x ≥ 3x BUT not atom-specific (the owned CSR/dense-slot law applied); full pass 2.48-2.51x; allocs 29,370→10/frame |
| #2 | LM solver per-damping scratch (DEFAULT FACE vs split-scratch + swap-hoist rules) | polymour | cad_sketch.rs:262-404 | **FACE LANDED** on `caller-owned-split-scratch` — allocs n+1→1, wall 1.58x/2.30x/1.18x (n=512/1024/2048) < 3x |
| #3 | interval-skyline NON-bitmap form (placement-scan-collision-jump owns bitmap variants) | polymour | uv.rs:1020 (`fn skyline`) | **DEMOTED→FACE** (falsifier FIRED: wall 1.07-1.21x < the 2.0 bar; allocs 8192→1, bytes 5.0MB→1.1KB) — rides `caller-owned-split-scratch` |
| F2 | 3×3 symmetric Jacobi eigensolver (control: nalgebra SymmetricEigen) | flora | splat.rs:1118 | **DROP — negative recorded** (accuracy bars HELD incl. the degeneracy clause; geomean 1.32x < 1.5, ≥ 1.0x → face-or-drop, no owner rule carries the axis) |
| T1 | age-stamped lazy heap invalidation (deciding control: REAL decrease-key) | Foreplay foreplay-quarry (Tessera copy) | quarry/src/mesh.rs:286-336 | **RULE LANDED** (`age-stamped-lazy-heap-replaces-decrease-key`) — geomean 1.369-1.465 (--release) ≥ 1.3, allocs 0→0; op-count vs item-count + the ~2× capacity disclosure in-rule |

### Batch 626a (shader_perf, ≤5) — **LANDED 2026-12-29 (zed-a3eb2958@m3): 4 rules + 1 face**
| rule | source | anchor | landing |
|---|---|---|---|
| R1 px-fade detail keep | MapSynth | tools.wgsl:39; solid.wgsl:115-132 | **RULE** `px-fade-detail-keep` (PixelFootprint) |
| R2 variance→roughness mip absorption | MapSynth | trace_mips.wgsl:13-23 | **RULE** `variance-absorbed-roughness-mip` (Numerics) — two in-source instances priced (trace_mips + trace_bake :33-36) |
| U1 dilation-invariant iris ρ | uvea | iris.rs:10-25 | **RULE** `dilation-invariant-feature-coordinate` (MapSpace) — the meat anchor is anatomy.rs:211-227 + the mesh inversion :371-373 |
| U2 refraction-aware mip atom | uvea | shaders/eye.wgsl:60-70 | **FACE** on `loop-carried-sample-to-explicit-lod` (the refraction-footprint instance; compose-cites branch-divergent-sample-select) — T0b adjudicated face-or-rule |
| N1 CDLOD zero-crack border morph | neptune | ocean_render.rs:927-941 | **RULE** `cdlod-zero-crack-border-morph` (StageTraffic) — host half :511 (the outermost-ring select) priced in-rule |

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

### Follow-up scan — foreplay-net (amended 2026-12-28 by the wave-2 deep read + gate `0ffc63e0`; wave-1 row corrected)

**Corrections to this row (gate r1 fixes 1-4, all verified at the pin):** (a) WT IS QUIC-over-UDP AND riir-net **has** `udp_bridge.rs` (plan 537 T2, CF Spectrum inbound-UDP bridge) — the "no UDP lane" framing was doubly wrong; foreplay's raw-UDP reliability layer = marginal lane intel only (LAN/dedicated postures; seal-tactics netplay CLOSED); (b) the "jitter buffer" is `ReplayInterpolationBuffer` in **lib.rs:406-502** (application layer), NOT udp_transport; (c) survival_server "0 syscalls" = SexOS platform claim (the portable atom = batch-then-one-flush, which our drain census already implements); (d) yield re-weighting: **the codec (C1) + bitset interest (C2) + quantized gate (C3) are the corpus mass**; shard-handoff is design content for a topology golden-rules R0/R13 superseded. Full 17.5k LoC read; verdict **YES B− POOL**.

| candidate | anchor | status after wave-2 |
|---|---|---|
| C1 baseline-delta with cross-cell residual prediction (RENAMED; "temporal inertia" stricken — prev_deltas = previous CELL in-frame) | causal_delta_sync.rs:743-876, :1061-1071 | POOL, B− benchable-shaped; cell axis = coherent vs shuffled deltas; first io/netcode family member |
| C2 bitset set-delta interest | relay.rs:685-975 | POOL, suggestion-only, **NO CONSUMER IDENTIFIED** (aoi_fanout_curator = due-table delivery gate, NOT a consumer); hazards: NodeId-vs-raw-index oracle mismatch, remove_entity leaves stale prev_bits (freed-reused index reads "stayed") — fixture needs the slot-reuse arm |
| C3 quantized-domain change gating | godot_multiplayer.rs:1323-1347 | POOL, C+ suggestion (verified) |
| C4 ghost-mirror + authority-epoch handoff | shard_handoff.rs:379-517 | LANE INTEL (topology superseded by golden rules R0/R13) |
| C5 UDP ENet reliability | udp_transport.rs | marginal lane intel (udp_bridge exists) |

Status: **UNCLAIMED POOL** — nobody may quote these as mined. Dedup re-run with operator names at recording HEAD: no owner found at this HEAD for C1/C2/C3 (plan-635 T0 re-runs at landing).

### Wave-2 deep-dive additions (8 subagents, gate `0ffc63e0` r2 AGREE — all UNMINED POOL unless noted)

**POOL additions:** MapSynth C1 shape-then-normalize volume conservation (events.rs:598-773; gated 1e-4·cut) · MapSynth C2 banked-time diffusion accumulator (events.rs:972-985; **corrected**: variance = r(r+1) not 3·r(r+1); round() overspends the bank — rule form = floor or signed debt; kin entries_130.rs:344) · MapSynth C3 closed-form steady-state weathering + one logistic (object.rs:930-952) · **MapSynth C9 same-shape interpolation guard** (object.rs:340-344 — on mismatch interpolate EVALUATED VALUES never boundaries; seal-clock/sky lanes; the wave's best find) · genny N1 subwave vertex-disjoint constraint ordering (**face-or-rule vs `entries_18 repr-align-register-partition-store-forwarding`** — ordering lever vs layout lever; compose-cite mandatory) · genny N2 reverse-pass symmetric relaxation (solver.rs:406-440) · genny N3 drift-band pair-cache invalidation (solver.rs:536-589) · genny N4 triangle-inequality broadphase early-out (wiggy_xpbd.rs:1324-1335; zero hits) · genny N5 rate-derived substep scheduling (gait.rs:286-296 + wiggy:1281-1298; 3 instances) · genny N7 DVec3-interior/f32-boundary predicates (near.rs:5-11) · polymour N2 monotone-accumulator early-abandon (retopo.rs:992-1003) · polymour N3 endpoint-bucket chaining ×2 (retopo.rs:1196-1249 + fracture.rs:416-443) · foreplay-misc N1 AVBD adaptive-penalty dual ascent (avbd.rs:2132-2156; zero hits; duals-replace-compliance, rule-distinct from genny G2/G3) · foreplay-misc N5 8-wide SoA i8 crowd inference (crowd_instinct.rs:1-19; pre-file dedup owed) · neptune N8 workgroup-tiled P2G scatter (flip.rs:924-1114; **re-anchored**: nearest owner entries_gpu_65; delta = spatially-anchored median tile + two-path fallback; 6912→≤1536 global atomics only, shared-mem separate; scattered-particle fixture arm) · neptune N9 staged sparse-impulse gather (swe_exact.rs:2270-2394; compose gpu_150).

**FACE roster additions:** gpu_194 ×2 (Hi-Z typed unprovable→never-cull verdict — wave-2 N1 regraded per gate R1; visbuf_pipeline.rs:286 disocclusion pass, header-read) · gpu_157 (megalights_substrate.rs:752-830 temporal-variance denoiser) · entries_126 ×2 (bounce-ray fused Morton key; QEM flip/fin-fold robustness) · entries_173 ×2+clause (4×4 NEON matvec 2nd instance; dual-input mirror sweep) · entries_113 (BLAS geometry-hash revalidation, 2nd source — corroborates Foreplay (b) version-split) · entries_80 (sculpt generation-stamp — the wrap-clear IS the corpus reset form; dedup gate working) · entries_103 (ListBase both-guards) · entries_191 (NaN-canonical rollback hash, 2nd instance) · gpu_187 ×2 (to_bits tuple; bound_cave bit-key) · sec B375 (sanitize-then-sum-then-resanitize) · dense-id u16 remap (6B/tri) · gpu_157 (children-after-parent reverse-refit) · genny G1 2nd instance (foreplay CPU coloring) · Issue-940 fail-loud amendment · px-fade fur instance (rides 626a R1) · T1 same-lineage corroboration (nanite lazy heap — NOT independent evidence; real-decrease-key control unchanged) · R3 corroboration (polymour take_dirty_pages cwbvh.rs:1053-1077, 2nd dirty→upload-rect instance).

**Corrections recorded:** LumenZero mid-tier = SINUSOIDAL FAKE (lumen_zero.rs:1338-1372) — the genuine RC is gen2_moonshots.rs PenumbraHologramSolver (:1489-1697); rhrc lane intel retargets, LumenZero never cited as a cascade · SVGF scoped (SVGF_DENOISE_WGSL vacuous only; megalights variance denoiser → gpu_157 face; visbuf disocclusion → gpu_194 face candidate) · AgX ≥4 spellings (one = Narkowicz ACES mislabeled) · missdaisy 5/7 verified in code (377→"about 345"; 50ms prose) · ClassDB 446 methods/15 classes · MapSynth "37"→72 stored f32s + port-scope gap (events.rs needs bark/rock/masonry/calib ~1.5k LoC std) · UE "Fluid Flux" provenance on swe_exact/shorebreak · sss.rs dead-doc-path resolved · eris sigmoid disclosure (nne RL decode = masked softmax, legitimate).

**Lane-intel additions (advisory, sibling lanes act):** riir-net — C1 codec rides INSIDE frame payloads on any transport (complementary to egress coalescing; CF DO billing is MESSAGE-COUNT so byte compression doesn't cut the billed axis — record next to sprint#540) · CompactReplayFrameV2 delta-from-observer encoding (18B vs our 150B AVTD — record don't act) · harbor_match procedure exemplar (replay-hash benchmark receipt; one-command-per-actor-per-tick Busy refusal; latest() coalesce) · hero_reconcile — decayed visual offset with snap-above-threshold (lane intel if desync rubber-banding shows) · riir-retro — gen2_moonshots PenumbraHologramSolver forward-form RC (index-arithmetic cross-reference ONLY) · seal-render — checkerboard coverage census (lumen_zero.rs:198-202) + the 4-stage brink→nappe waterfall recipe (brink convexity predicate, v0=max(v_swe,v_crit), parabolic march + ledge relaunch, nappe ribbons) · riir-ai — attack-token pool (anti-dogpile caps+cooldowns), relief-as-reward counterfactual scoring, alarm-contagion max+0.2·min, stalk FSM, deepened top-3 · seal e2e — softlock SCC prover, ddmin reproducer, typed-inverse command bus · R13 corroborations: crush_collapse mass census, soil layer books, rockforge surface_state receipts, foreplay-net has NO value-event lane (the one-lane law is ours alone).

**Unchanged from wave 1:** the pool rows, FACE roster, and drops below (wave-1); N1-N7 neptune anchors except N3 (strengthened, 2nd in-source instance FluxAsyncQueryRing) and N5 (enriched: lip extractor is the coupling seam; surface.rs unified query fail-closed).

### DROPS (recorded, never filed)
polymour binned-SAH CPU BVH (anti-regime of gpu_157) · smooth-union/marching-cubes (textbook iq smin + surface-nets naming lesson) · glue union-find (textbook DSU) · Poisson scatter (textbook) · CowMesh (CoW family owned) · Foreplay AgX (commodity), meshlet 64/124 partition (commodity), SexOS/Satin stack (unportable platform), ClassDB 471-class (unverified claim), 3JSE/REA (roadmap prose) · flora F6 GPU cull buckets (naive form owned rules improve on) · xirtus-Instinct + missdaisy as rules (spec-only) · missdaisy M1–M6 vehicle mechanisms (no fleet consumer, profit axis LOW) · rockforge rock_choices! macro + bounded() battery (sec `config-bound-checked-at-intake` B542 owns the shape) · eris goap/htn/mcts (textbook planners, faces only) · eris foreplay-ir (terrain recipe IR, no refine fit).

## Lane-intel filing recommendations (file + content NAMED here; sibling lanes act — this lane never edits sibling issues)

1. **seal-sprints** (procedural materials + living surfaces bundle): MapSynth events.rs Surface contract (event→soil-state→dirty-rect rebake; grass_tau recovery ↔ bevy_canvas_grass lanes), earth.rs layered soils + horizon.rs self-shadowing, flora T5/T6 wind arc + advected gust field (leaves/snow/grass lanes), Tessera ground wear→trodden plants, rockforge R7/R8 rock scatter, neptune N1 water LOD rings + waterfall lip/nappe chain, uvea mip recipe. Advisory; seal avatars stay authored Seal M art (genny/fauna procedural bodies are an authoring-variety option, never a runtime swap).
2. **riir-retro** (rhrc + pixel-it): Foreplay LumenZero tier-boundary compose/contrast note (rays near / cascade mid / analytic far — vs our reciprocal 2D form); MapSynth horizon maps; rockforge R1 surface-nets for voxel sprite-stack solid→mesh; Tessera T2 perceptual-epsilon for sprite-sheet diffing.
3. **riir-ai** (cognition): eris lane-intel top-3 (loosely() dispersal → hero hunt anti-convergence composing Issue-1340; learns_hour place×hour-bucket hazard memory → anti-camp, composing riir-stealth + kin_tombstone; Tiring repetition satiation → combo/command damp) + the R13 conservation-census corroboration (tests/town.rs:27-33). fauna Froude gait rides UNDER the brain+FSM (monster motor + pet_follow).
4. **seal-game-editor**: MapSynth material-authoring page idea (fit.rs loop + ab.md instrument); polymour mesh audit→autofix ladder as the export-path seam candidate; Foreplay FeelSpec SSIM/PSNR capture-gate amendment for `just capture`; genny glb_export + anatomy SoA contract ↔ imported-models/ARTB.
5. **riir-train**: foreplay-motion learned instinct net (18→22 pose net, foreplay-rehearsal trainer) — modelless-first law applies; record-don't-act.
6. **riir-net + shard/AOI lanes**: foreplay-net residual (ledger §follow-up scan, AMENDED by the wave-2 deep read + gate `0ffc63e0`) — the corpus mass is C1 baseline-delta codec + C2 bitset interest + C3 quantized gate (all POOL, suggestion-only; **C2 has NO consumer identified** — aoi_fanout_curator is a due-table delivery gate, an ADJACENT LANE NOT A CONSUMER); shard-handoff GhostMirroring/authority_epoch = design content for a topology golden-rules R0/R13 superseded; UDP reliability = marginal (udp_bridge.rs exists, plan 537 T2); jitter buffer = application-layer lib.rs:406-502. CF DO billing is message-count — byte compression doesn't cut the billed axis. Nobody may quote any of it as mined.

## Procedure items (gate-ratified)

- **mapsynth-fit** skill — CANDIDATE ONLY; authored when the refab port lands (no consumer before then); trigger "fit/grow/author a PBR material from a scan"; boundary vs `shader-art` (GLSL authoring ≠ scan-to-preset fitting) and `pixel-it` (3D→pixel sprites) written into the eventual skill.
- **rust-developer** twin-ladder amendment (genny's 6-rung CPU↔WGSL ladder; cite `rust-port` for rung 2) — advisory.
- sge SSIM/PSNR capture-gate · polymour audit→autofix ladder · missdaisy simulate-not-animate counting falsifier — advisory notes, no sibling edits from this lane.

## Claim rules

Batch work claims a lease on `.plans/635` rows (48h, push is the arbiter); pool items claim THIS issue with a lease line; per-source attribution pins BOTH shas where repos share crates (genny/fauna; Tessera/Foreplay-quarry). GPL-3.0 sources (polymour, genny GPL crates, Foreplay studio crates) = transcription-only, decision content, original fixtures, never pasted source; adult-content domain (genny/fauna): mechanisms only, never anatomical content. `.raw/` clones removed at each batch's landing commit.
