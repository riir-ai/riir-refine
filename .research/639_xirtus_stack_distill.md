# 639 — xirtus-stack distill program (12 sources, 7 analyst lanes)

**Status:** LANDED T1–T4 — Batch 625 landed 2026-12-29 (zed-3f23f520@m3: 2 rules + 3 faces + 1 drop, all six tranche-A cells executed, falsifiers honored; measured block in plan 635 T1); Batch 626a landed 2026-12-29 (zed-a3eb2958@m3: 4 rules + 1 face, shader_perf; verdict a0a6efa0 r3 AGREE); Batch 627 landed 2026-12-29 (zed-a3eb2958@m3, 475b4f85a: 5 rules + 1 face, kernel_opt — the tranche-B Foreplay/genny candidates (a)(b)(c2)(d)+genny-G1, all suggestion-only; gates green, G1 397/0 store 1303 rows); Batch 628 landed 2026-12-29 (zed-a3eb2958@m3, a732042f0: 3 rules + 1 face, rust_perf — the tranche-C rockforge candidates R1/R3/R4 + the R2 face on entries_217; Tessera T2 prior coverage of 627 recorded). T5–T6 (Batch 626d + the faces roster) staged unclaimed; tranches + ledger: `.plans/635_xirtus_stack_mining_tranches.md` + `.issues/314_xirtus_stack_distill_ledger.md`

- 2026-12-28, zed@m3. User ask: `@distill` on github.com/xirtus/Mapsynth ("good addition to riir-refab under feature flag no consumer yet") + github.com/xirtus/polymour + github.com/xirtus/Foreplay, and Foreplay's README stack table = "distill them all" (Genny, Fauna, Uvea, Flora, xirtus-Instinct, Eris, MapSynth, Tessera, Iguazu, Neptune, RockForge, Miss Daisy).
- **Iguazu NOT re-done** — already distilled 2026-12-27/28 (MARGINAL C+ faces-first, staged nominal Batch 624, gate session `a9e91877-d412-486a-8594-09328d2f06bc`).
- Method: 7 parallel analyst lanes with disjoint scopes (MapSynth-deep / polymour / Foreplay / flora+Tessera+rockforge / genny+fauna+uvea / eris+instinct-spec / neptune+missdaisy-spec). Coordinator verified 5 critical claims by own grep — ALL PASSED: (i) CWBVH8 bit-7 hetero packing `0x80` exists ONLY in Foreplay `sexos_gpu.rs:157-206` (polymour `cwbvh.rs` zero hits); (ii) skyline zero-owner confirmed by `entries_157.rs`'s own context note; (iii) Tessera `changed_since` ground/lib.rs:166; (iv) MapSynth `bake()->Vec<Rect>` events.rs:1093; (v) Foreplay `structure_version`/`transform_version` sexos_gpu.rs:1570-1571.
- Verdict gate: session `e807c7a8-9fd3-4237-93cc-0ea2078bd22a` (claude_code) — r1 REVISE (six conditions) → r2 AGREE with five fold-in fixes, ALL folded in this note + plan 635 + issue 314.

## Pins + licenses

| repo | pin | license | size | verdict |
|---|---|---|---|---|
| Mapsynth | `8b407c5f54c6` | MPL-2.0 | 30.3k LoC src, 28 test files, no benches, opt-level-3-only release | MARGINAL-YES: C+ corpus / B lane intel |
| polymour | `8234e5a1af20` | GPL-3.0-only (transcription-only) | 246k LoC, 337 rs, no benches/CI, missing `sex-satin` sibling blocks compilation | YES B+ |
| Foreplay | `2df00741a6de` | per-crate split: ~66 crates MPL-2.0, 12 GPL-3.0 studio, MIT-OpenRigLogic vendored (Epic @ `994deb4`), Apache-2.0 MHR persona data | 1.94M LoC, ~78 crates | YES (bounded): 4–5 rules + faces, suggestion-only |
| genny | `2c9d0e028e14` | MIXED per manifest: root + four genny-side crates (incl. `foreplay-physiology`) GPL-3.0-only; shared `foreplay-*` crates mostly MPL-2.0 — ⚠ the `foreplay-*` prefix does NOT imply MPL; record per manifest; conservative GPL posture governs anything touching both | 155k LoC / 9 crates | YES B− |
| fauna | `1f215315b611` | MPL-2.0 (repo IS Foreplay's shared-crate set; per-repo sha attribution) | 297k LoC | MARGINAL C+ faces-first |
| uvea | `34699c2f2e6b` | MPL-2.0 (= Foreplay `foreplay-eyes` published standalone — provenance noted) | 5.2k LoC, all read | YES B− |
| flora | `71137ee97745` | MPL-2.0 | 7.8k LoC + 1.9k WGSL | YES B |
| xirtus-Instinct | `9fd62902d4870` | MPL-2.0 | SPEC-ONLY: README + media gifs; docs/ has NO text files (verified); implementation lives in Foreplay `foreplay-motion` | DECLINE (spec-only, pointer) |
| eris | `0b5ffbd644d1` | MPL-2.0 (synced from Foreplay every 6h — Foreplay is the canonical edit site) | 77.3k LoC, 309 tests, no benches | MARGINAL lane-intel: 0 rules / 2 faces + 1 corroboration |
| Tessera | `6e95ce493d13` | MPL-2.0 (members ground + quarry) | 7.1k LoC | YES B+ |
| neptune | `b58d15aecd8e` | MPL-2.0 | 76k LoC, WGSL inline in .rs | GO LOW-YIELD |
| rockforge | `432a41dfc682` | per-file: runtime crates MPL-2.0, tooling GPL — record per file | 32k LoC, 102 tests | YES B |
| missdaisy | `a95d34ecd5ef` | README-only at pin (docs/ text absent — verified) | spec-only; implements in `foreplay-crumple`/`gameplay` | NO-GO (spec-only pointer + procedure note) |

Clones: `.raw/` KEPT (2.7G total, Foreplay 1.9G) for the staged batches per the permalloy/iguazu precedent — removed at each batch landing.

## Per-repo verdicts + candidates

Destination codes: **625** = tranche A (plan 635, GOAT-eligible benchable) · **626a** shader_perf · **626b** kernel_opt · **626c** rust_perf geometry · **626d** sec + tails · **FACE** = count-neutral face at the named owner's next corpus touch · **POOL** = unclaimed pool (listed in `.issues/314`, claimable with a lease) · **DROP** = recorded reason, never filed.

### MapSynth @ `8b407c5f54c6` — MARGINAL-YES (C+ corpus / B lane intel)

30.3k LoC, 65 rs + 20 WGSL, 28 test files (4.8k LoC, incl. naga WGSL wall + CPU contract tests). `unsafe_op_in_unsafe_fn=deny`, `undocumented_unsafe_blocks=deny` — house-compatible. No benches; GPU lanes benched ad-hoc via examples. Modules: engines bark/ground/rock; `fit.rs` auto-fitting (palette k-means, template match, coordinate search @256px, tone fit); `ab.rs` spectral A/B judge; `solid.rs` 27 volumetric point-functions + WGSL twin; `earth.rs` layered soils; `events.rs` living surfaces; `object.rs`+`bvh.rs` whole-mesh bake (sun-time map, weathering processes); `trace.rs` scan→vector; mural/carve/sketch/people/ceiling/cartoon/bas/signs/tomb/lost = ornamental content engines; `pile.rs`/`hide.rs`/`carpet.rs` fabrics.

| cand | pattern + regime | anchor | dedup | dest |
|---|---|---|---|---|
| R1 | **px-fade detail keep** — sub-pixel feature amplitude fades by pixel width (anti-sparkle AMPLITUDE axis; corpus LOD owners are sampling axes) | tools.wgsl:39; solid.wgsl:115-132 | sparkle/px-fade/pixel-width → 1 unrelated prose hit; unowned | 626a |
| R2 | **variance→roughness mip absorption** — mip downsample keeps slope energy, residual variance becomes roughness | trace_mips.wgsl:13-23 | mip-roughness/variance in shader corpus → 0 | 626a |
| R3 | **state-diff partial rebake returns upload rects** — 32-texel dirty tiles + 1-texel stencil halo, wrap-aware rect split, `bake()->Vec<Rect>` (events.rs:1093); recompute production half | events.rs:48-54, :1035-1064 | dirty-region GENUS owned (entries_61/entries_143/entries_135-R3 own skip/cull/load); the recompute+upload-rect half unowned → **face-or-rule at authoring** | **625** |
| R4 | event-content FNV seed (`0xcbf29ce484222325 ^ count`) | events.rs:271-288 | FACE on gpu_03 counter-derived-seed-stateless-noise (same class, different fold) | FACE |
| R5 | quantile-init k-means (clustering init RNG-independence) | fit.rs:75-77 | unowned; tiny, suggestion | POOL |
| R6 | "change the simulation, never paint the output" — fit tone only, shape from sim | METHOD.md rules 2-4; fit.rs:5 | measurement-honesty family adjacent (B427-R8 labels, never the fit-vs-paint split) | POOL |

GOAT lead: **R3** — benchable on rust_perf_bench; G1 incremental≡full (upstream tests assert equality; `mark()` widens one texel, events.rs:475); G2 pre-registered footprint sweep {5/25/50/75/~100% dirty} — near-100% MUST tie-or-lose (bars in plan 635); rule text carries the one-texel stencil halo + cross-references rockforge R2. Lane intel: seal-render living terrain (events.rs Surface ↔ grass/weather lanes; horizon.rs Max-1988 maps), seal-remake zone ground events (footprints/ruts — visual-only, R13-safe), seal-game-editor material-authoring page (fit.rs loop + ab.md as authoring instrument), riir-vessel trace 3-mode ladder (baked BC3/BC5/BC1 → grain overlays → live; 85KB vectors vs 28MB scans), riir-retro horizon maps. riir-refab adoption: see `.proposals/001_mapsynth_material_lane.md` — std-only subset port, feature `mapsynth` default-OFF, **loud refusal applies ONLY with the feature off** (not the trellis2 both-postures stub shape); no `image` dep (raw slices); wgpu NOT ported. Procedure: **mapsynth-fit** skill CANDIDATE ONLY — authored when the refab port lands (no consumer before then); trigger "fit/grow/author a PBR material from a scan"; no overlap with `shader-art` (GLSL authoring ≠ scan-to-preset fitting) or `pixel-it` (3D→pixel sprites) — boundary written into the eventual skill. DROPS: bvh.rs (binned-SAH owned by entries_gpu_157 family), holo/crystal octahedral packing (niche), all ornamental content engines, trace_gpu/micromesh/terrain_micro variants. UNREAD for authoring: events.rs apply() :527-812, object.rs bake bodies, fit.rs search tail, ab.rs stats, ground/bark/rock/earth/snow/preset/mesh, docs/ subdirs, 20 of 28 test files.

### polymour @ `8234e5a1af20` — YES B+ (GPL-3.0 transcription-only)

246k LoC (sex-3d 148k, apps 82k); no benches/profiles/CI (README "334+ Mrays/s M5" is an UNVERIFIED claim, never ours); README "341 tests" claim stale (673 `#[test]` in sex-3d). Missing `sex-satin` sibling blocks compilation — fixtures are standalone-original.

| cand | pattern + regime | anchor | dedup | dest |
|---|---|---|---|---|
| #1 | whitewater HashMap spatial hash rebuilt per frame → counting-sort CSR | physics/whitewater.rs:1-14 | **CSR layout OWNED** (`csr-index-via-prefix-sum`, `dense-id-domain-hashmap-to-slot-array` named); candidate narrows to the sparse 3D cell-key rebuild atom → **DEFAULT FACE; cell decides** | 625 (face-first) |
| #2 | LM solver `jtj.clone()` per damping attempt | cad_sketch.rs:262-404 | **`caller-owned-split-scratch` + `needless-swap-temp-hoist-to-scratch` named** — same allocation class → **DEFAULT FACE; rule only if LM-specific shape proven** (per-damping diagonal mutation reuse without rebuild) | 625 (face-first) |
| #3 | skyline UV packer per-rect Vec rebuild + width ladder | **uv.rs:1020 (`fn skyline`)** | **`placement-scan-collision-jump` (entries_157) owns rect-placement scanning INCLUDING "skyline packers' bitmap variants"**; claim narrows to the interval-skyline NON-bitmap form its anti-regime leaves open; uv_pro.rs `SkylinePacker` edits in place — different packer, EXCLUDED | 625 |
| #4 | audit_mesh `Vec<BTreeSet<u32>>` vertex neighbors | beyond.rs:728-775 | BTreeSet-per-vertex unowned; kin entries_126 meshopt family | POOL |
| #5 | ReSTIR DI reservoirs (WRS merge, MIS combine, M-capping) | gpu/restir_svgf.rs:191-246 | zero owner ('restir' 0; entries_115 reservoir = bypassed control only) | POOL |
| #6 | CWBVH8 base Ylitie-2017 80-byte layout | gpu/cwbvh.rs:35-82 | zero corpus owner ('cwbvh' 0); base layout = **polymour FIRST-SEEN** (bit-shared with Foreplay per their own doc; Foreplay's bit-7 hetero packing is the separate Foreplay atom) | POOL (decision content) |
| #7 | Voronoi radial-impact fracture + interior UVs + glue union-find | fracture.rs:62-280, :695 | zero owner (entries_gpu_226 'voronoi' = D4-lattice false positive) | POOL |
| #8 | 4-RoSy quad remesher (Gauss-Seidel orientation+position fields) | retopo.rs:1338-1560 | zero owner; strong decision content | POOL |
| #9 | wasm addon fuel+memory host-cap-bypass + atomic transactions | polymour-wasm/src/lib.rs:8-60 | FACE on wasm_validator fuel-bounded lane | 626d (FACE) |
| #10 | 3-way scene merge (aspect-by-aspect, conflict = both differ AND disagree) | beyond.rs:272-420 | no merge-semantics owner; procedure overlap noted | POOL |

OWNED (faces/compose only): A-Trous SVGF = gpu_157 `edge-avoiding-atrous-denoise-variance-guided` (compose for the temporal/disocclusion atoms); binned-SAH CPU BVH = ANTI-REGIME of gpu_157 `sah-tree-depth-bounded-by-traversal-stack`; CoW = entries_83/203/174. Smooth-union = textbook iq smin (naming lesson: `to_mesh_marching_cubes` is surface-nets). Poisson scatter = textbook area-CDF. Drops: glue union-find (textbook DSU), FLIP potentials (no axis beyond #1), meshlet cluster LOD (claim unverified in source), AgX tonemap (unread — note not claim). Procedure: mesh audit→per-target score→autofix→re-audit ladder (beyond.rs:691-949) — skill seam candidate for the sge export path, ADVISORY NOTE only (no sibling edits). Lane intel: uv_pro texel-density/atlas lanes ↔ riir-vessel/feat-vessel-pack (pattern transcription, GPL never a dep); MCP 16-tool taxonomy ↔ riir-mcp-client/riir-viz GM dashboard (template if the editor ever charters an MCP lane).

### Foreplay @ `2df00741a6de` — YES (bounded; suggestion-only)

1.94M LoC, ~78 crates; header+targeted reads only for the priority crates, everything else UNSEEN (list at bottom). License map read from LICENSES/README.md: every candidate below sits in an MPL-2.0 crate; the FeelSpec procedure sits in GPL crates → procedure-text-only consumption.

| cand | pattern + regime | anchor | dedup | dest |
|---|---|---|---|---|
| (a) | CWBVH8 **UnifiedLeafTag bit-7 hetero meta-byte** `0x80 | ((tag)<<5) | offset` — one traversal tree serving triangles/splats/SDF/skinned-tets via typed leaf dispatch | sexos_gpu.rs:123-151, :157-247, :860-893 | **VERIFIED unique** (polymour zero `0x80` hits); base layout polymour-first-seen | 626b |
| (b) | TlasBlasCache **dual version counters** (structure vs transform — animated transforms bump transform-only, zero BLAS work) + typed refit receipt | sexos_gpu.rs:1642-1730, :370-390 | **closest cousin gpu_157 `refit-slack-loose-tree-vs-rebuild`; the zero-owner claim is WITHDRAWN** — narrow claim = the version-split + typed receipt; grade C+ suggestion | 626b |
| (c) | ground-map reader-watermark dirty-tile delta (`changed_since(&mut seen)`, contiguous row runs) | foreplay-ground/src/lib.rs | run-coalescing = FACE on entries_gpu_131 `copy-plan-coalesces-contiguous-regions`; watermark half = decision content | 626b (face + suggestion) |
| (d) | foliage-sway-safe temporal reuse (`INSTANCE_FLAG_LEANS` — history survives sway, M_max clamps) | wavefront_restir.rs header + sexos_gpu.rs flags | A-Trous owned gpu_157 (compose); sway-keep clause = the decision content | 626b |
| (e) | fillers: bounce-only Morton Z-sort (var<workgroup>), RestirPgCell 8-bin EMA guiding, Tiny-NeDO fixed-point 64-bit gradient accumulation | wavefront_restir.rs:433-478; foreplay-physics/neural_deform.rs:5-9 | Morton kin entries_126; **Tiny-NeDO FACE on the Issue-940 determinism family** (fixed-point as the adjacent pole to our fold-order pins) | 626b (faces) |

GOAT: none — no validator hosts GPU traversal/refit walls (honest bench_spec None). Lane intel: **riir-retro rhrc** — their LumenZero tier-boundary (rays near / angular-cascade mid / analytic far, lumen_zero.rs:1-25) is a compose/contrast note for OUR reciprocal 2D form; their cascade math bodies UNREAD (never claim parity). **seal-anim** — foreplay-motion's learned instinct net (IN=18 pose questions → OUT=22 joints, trained by foreplay-rehearsal) is riir-train territory; modelless-first law; record-don't-act. **bevy pilot_dylib** — their hot-reload STATE-migration claim UNVERIFIED (`rg migrat` zero in foreplay-ir; IrValue is a Godot-Variant mirror) — never cited as landed. Procedure: **FeelSpec** closed-loop verification (Observe→Plan→Act→Verify over EditorCommand; 300-tick headless gates with mid-run live tuning; CMA-ES feel autotuner; SSIM/PSNR gates `ssim < 0.985` fails) → ADVISORY: amend the sge capture lane with an SSIM/PSNR diff arm + route feel-autotune through `calibration-gate`; prover_10kx invariant-sweep ≈ our chaos gate (nothing new). Drops: AgX (commodity), meshlet 64/124 partition (commodity, C), SexOS/Satin zero-syscall stack (unportable platform), ClassDB 471-class claim (unverified), 3JSE/REA roadmap prose. UNREAD: wavefront_restir bodies (4,225L), SVGF shader bodies, unified_pipeline (10,250L), nanite_cluster_gpu (9,551L), persona_gpu (9,379L), oxide_mst_view (15,667L), hyper_view (8,197L), physics rapier/godot bridges, net module bodies, crumple vehicle bodies (missdaisy claim UNVERIFIED), ground/soil bodies, motion bodies, harness rpc.rs (5,855L), all 52 verifier suites, eyes/anatomy/physiology/face-studio.

### flora @ `71137ee97745` — YES B

| cand | pattern + regime | anchor | dedup | dest |
|---|---|---|---|---|
| F1 | stochastic-rank prefix LOD with area conservation (bucket+shuffle ranks spread through space; shader keeps rank ≤ frac, scales 1/sqrt(frac) — total leaf area constant) | grow.rs:1035-1089; draw.wgsl vs_leaf | stochastic-rank/area-conserv zero | POOL |
| F2 | **3×3 symmetric Jacobi eigensolver** (10 sweeps, det-flip, quat+σ) | splat.rs:1118 | jacobi corpus hits = chain-rule Jacobians; **no eigensolver owner**; glam has NO symmetric eigensolver — control = nalgebra `SymmetricEigen` via harness `[dep:]` marker | **625** |
| F3 | Beer-Lambert crown AO (LAD voxel grid, 7 sky dirs, exp(-0.5·τ) march) | grow.rs:734-801 | transmittance = 1 prose hit | POOL |
| F4 | TAA foliage jitter guard (sub-pixel attenuation smoothstep + per-frame clamp; needle-class tighter) | dynamics.rs:225-281 | taa/jitter hits = projection-schedule + specdec gates — no temporal-stability owner | POOL |
| F5 | 4-tier foliage LOD ladder + per-pixel R2 blue-noise transitions | splat.rs:540-635 | FACE on `march-handover-shared-random-channel` (shared-random axis) | FACE |
| F6 | GPU cull: projected-height bucket pick + atomicAdd + bucket-cap clamp | cull.wgsl | naive form the owned Hi-Z/compaction rules improve on — lane intel | DROP (lane intel) |

F2 = GOAT-eligible benchable (bars in plan 635: G1 orthonormality + determinism; G2 time + accuracy vs nalgebra; boundary arm at the absolute 1e-8 skip threshold).

### Tessera @ `6e95ce493d13` — YES B+

Members: `ground` (tessera-ground) + `quarry`. ⚠ **ATTRIBUTION CORRECTED (gate r1 fix 5): quarry's `mesh.rs` is byte-identical to Foreplay `crates/foreplay-quarry/src/mesh.rs` and the standalone rockforge clone has NO quarry crate — Foreplay owns the pin; Tessera cited as the carrying copy.** The gate's round-1 "vendored rockforge-quarry, cite both" line is struck.

| cand | pattern + regime | anchor | dedup | dest |
|---|---|---|---|---|
| T1 | **age-stamped lazy heap invalidation** — heap entries carry `age = age[a]+age[b]`, stale pops skipped; decrease-key replaced by monotone bump | quarry/src/mesh.rs:286-336 (canonical: Foreplay foreplay-quarry) | unowned vs entries_136 generation-tokens (async results) / entries_42 queue-ordering / entries_161 radix-select; **deciding control = indexed heap with REAL decrease-key** (eager rebuild = straw framing only) | **625** |
| T2 | **perceptual-epsilon change gating with accumulation** — sub-threshold writes accumulate against the last kept value ("not lost one by one") + tile stamps + `changed_since` reader cursor (ground/lib.rs:166) | ground/src/lib.rs:56, :125-148 | dirty-tile/changed_since zero; substrate-class | 626c |
| T3 | screen-space LOD pick `min_px` with reach slack (cull must cover displacement: wind sway 5.2·sway.y + ground response) | shaders/scatter.wgsl:270 | min_px/projected-size zero | POOL |
| T4 | CPU skip_unused empty-bucket draw suppression (±0.99/1.01 rounding room) | src/gpu.rs:1000 | empty-draw zero; software-GPU consumer-thin | POOL |
| T5 | length-preserving wind arc `sin(angle)/angle` + tanh clamp ("no stem folds over"); trodden plants via ground.wear | shaders/scatter.wgsl in_wind | gust/sway zero | POOL |
| T6 | advected multi-octave gust field — octave rejected by consumer span; all readers of one Wind feel the same gust | ground/src/wind.rs:44 | gust zero | POOL |
| T7 | Felzenszwalb-Huttenlocher exact distance transform (f64 lower envelope, 2-pass) | quarry/src/seat.rs:110 | distance-transform zero | POOL |

### rockforge @ `432a41dfc682` — YES B (per-file licenses: runtime MPL, tooling GPL)

| cand | pattern + regime | anchor | dedup | dest |
|---|---|---|---|---|
| R1 | **Surface Nets family seed** — dual vertices at edge-crossing centroids + union-find crossing groups + asymptotic decider | sdf_caves.rs:405-440 | surface nets/dual contour/asymptotic decider **zero — no SDF→mesh family in corpus** | **626c** (gate reviewer recommendation) |
| R2 | **dirty-region halo must include the gradient stencil** (min−0.5·voxel, max+1.5·voxel) + tile-seam single-ownership | sdf_caves.rs:1128-1134, :458-473 | halo/stencil zero | 626c |
| R3 | bounded weathering cap preserves the radial bracket (removal ≤ size·mix(0.28,0.45,severity); ordered layers, fresh abrasion strips older patina) | recipe.rs:615-624 | unowned | 626c |
| R4 | cell-width floor for negative features (crack width ≥ 0.8·h — "a slit thinner than a cell breaks into a row of holes") | quarry/stone.rs:674-678 | unowned | 626c |
| R5 | band-limited SDF relief (evaluate only within `band` of the face) | quarry/stone.rs:244-252 | unowned; face-adjacent to exact-lower-bound-prune family if pushed | POOL |
| R6 | measured bidirectional LOD admission (kept only when max radial deviation ≤ budget, measured BOTH directions) | recipe.rs:102, :177-221 | adjacent sloppy-simplify owns the sloppy factor; this owns measured admission | POOL |
| R7 | skin-projection erosion (nearest-skin effect applied to all points behind it) | quarry/stone.rs:440-472 | unowned | POOL |
| R8 | aspect-matched per-part projection grids; missing Voronoi cell keeps its ID reserved | recipe.rs:85-88; rock_forge.rs:916-922 | unowned | POOL |

### genny @ `2c9d0e028e14` — YES B− (GPL posture; adult-content domain: MECHANISMS ONLY, never anatomical content)

Mixed licenses per manifest (root + four genny-side crates GPL-3.0-only incl. `foreplay-physiology`; shared `foreplay-*` crates mostly MPL-2.0). WGSL↔Rust layout pinned by tests; naga dev-dep.

| cand | pattern + regime | anchor | dedup | dest |
|---|---|---|---|---|
| G1 | greedy vertex-coloring → race-free Gauss-Seidel dispatch (per-color dynamic uniform offsets; 8-storage-buffer budget packing; 64-wide workgroups) | genny-tissue/src/color.rs:1-30; anatomy_vbd.wgsl:330 | graph-coloring zero; kin gpu_21 subdivision-write-ownership (face cite) | 626b |
| G2 | XPBD soft-tissue perf kit (32-byte aligned prebaked constraints; pinned-constraint culling; zero-sqrt bend fast path; principal-axis 1D SAP; Far-At-Rest + 3-ray odd-parity self-collision; hydrostatic volume preserve) | genny-v5/wiggy_xpbd.rs:12-30, :524-531 | cache-line kin entries_02 align-64 (face); XPBD/cloth clean (gpu_60 hit = metaphor) | POOL (faces at next touch) |
| G3 | quasi-static stiff split (only time constants integrate — "stable at any frame rate instead of a stiff integrator") | foreplay-physiology/circulation.rs:6-13 | stiff/quasi-static grep owed at T0 | POOL |
| G4 | exact sparse subdivision operator + transpose pull-back (X_sub = M·P exact to 1e-6 ⇒ Mᵀ·G; Nicolet preconditioner) | genny-pelvis/inverse_fit.rs:8-21 | subdivision operator unowned (gpu_21 = work-subdivision, face kin) | POOL |
| G5 | swept-AABB broadphase + normal-gated nearest (tree bounds from/to per step; back-facing cloth rejected) | foreplay-drape/solver.rs:289-310 | SAP kin entries_143/157 = different axes | POOL |

Coverage: seeds the physics/procedural-geometry families (0 corpus owners) — follow-up pool: **rapier + parry + Avian** (accumulation clause: pool sources read before the batch window fold into the same batch). Procedure YES: the 6-rung CPU↔WGSL twin ladder (versioned binary SoA contract / CPU reference in the shader's arithmetic order / naga layout gate / asset-time-vs-per-frame split / analytical downgrade path / QA gates with failing assertions) → ADVISORY: amend `rust-developer` (cite `rust-port` for rung 2). Lane intel: glb_export.rs zero-dep glTF-2 exporter + strict validator ↔ pixel-it/seal imported models; anatomy/soa.rs versioned SoA contract ↔ riir-vessel ARTB; fauna gait → riir-ai monster motor (gait rides UNDER the brain+FSM per the house law). Numbers: "under 180 µs" / "< 1.0 ms" claims = source-only, never ours.

### fauna @ `1f215315b611` — MARGINAL C+ faces-first (ANALYST-REPORTED grades)

297k LoC but the mineable share is ~15-20k (gait + coat + plan/flesh/wing); ~60 per-species growth files = the ambient-structure KILL class.

| cand | pattern | anchor | dedup | dest |
|---|---|---|---|---|
| F1 | Froude-class gait selection + grounded-foot pinning ("Speed and size choose the gait… the Froude number says when a walk stops paying") | foreplay-fauna/gait.rs:1-5, :353-558 | gait/froude/footfall zero | POOL (lane intel: riir-ai monster motor + seal pet_follow) |
| F2 | pelt tile placement (27-cell 3×3×3 lattice jittered-tile loop, best-height, 12-cover vocabulary) | shaders/skin.wgsl:14-45 | worley/cellular clean | POOL |
| F3 | fur-lock bundle shader w/ distance collapse | shaders/fur.wgsl:6-24 | thin — fold-or-face at T0b | POOL |

### uvea @ `34699c2f2e6b` — YES B− (ANALYST-REPORTED grades; = foreplay-eyes standalone)

| cand | pattern | anchor | dedup | dest |
|---|---|---|---|---|
| U1 | dilation-invariant iris representation (stroma in normalized ρ — dilation stretches, never scales) | iris.rs:10-25 | pupil/dilat clean | 626a |
| U2 | refraction-aware mip atom (texture LOD priced through the refracted footprint 1/fall) | shaders/eye.wgsl:60-70 | kin glsl-studies refraction-pass rule = pass-budget axis, distinct | 626a |
| U3 | two-tier SSS stand-in ladder (wrapped per-channel diffuse vs 11-tap separable Gaussian — one law, two fidelity tiers, disclosed approximation) | optics.rs:15-17 | scatter hits = false senses | POOL |
| U4 | caustic via light-ray dome-exit refraction | eye.wgsl:75-90 | unowned | POOL |
| U6 | grow-then-bake with disclosed loss (azimuthal-equidistant UV; "lose the view-dependent cornea parallax") | bake.rs:5-9 | mirrors the house "reference keeps the job" law | NOTE |

Drops: U5 branching-walk sclera vessels (drop-thin), animal pupil presets (data). Face material: gpu.rs 2×2 rotated-grid 4-tap mips + sRGB fold → texture-pipeline face.

### eris @ `0b5ffbd644d1` — MARGINAL lane-intel (0 rules / 2 faces + 1 corroboration)

No benches; the win metric is simulation fidelity — no validator class. **Analyst-reported novelty claims (not coordinator-verified).** Sigmoid-law check: COMPLIANT (argmax + priority/whim ties; linear-share draws over a fixed near-band; logistic response curves per-consideration — never softmax).

Faces: Taylor-lower-bound skip in exp-weighted argmax (inner.rs:254-285) → **entries_87 lower-bound-precheck** (second instance); deterministic whim tie-break `beats()` (brain.rs:924-932, utility.rs:192-198) → **gpu_187 tie cluster**. Corroboration: market `dear` re-trigger latch (market.rs:199-231) → **sec entries_117 enforcement-effect-latch** (B441). Conservation corroboration: `money_only_changes_hands` test (tests/town.rs:27-33) = R13/OutcomeRow echo — cite in audit prose if useful.

Lane intel (top-3, ADVISORY — file+content named, never sibling-edited by this lane): (1) `loosely()` crowd-dispersal near-tie pick (brain.rs:897-922 — offers within `near` of best draw a linear share, seeded splitmix pick) → riir-ai: hero hunt anti-convergence (composes the Issue-1340 value axis; also monster packs picking the same hero); (2) `learns_hour` asymmetric hour-learning (animal.rs:47-74 — harm ⇒ +0.9 delta, quiet ⇒ 0.95 decay, 8 time-buckets, u8-quantized, class-gated) → riir-ai: place × hour-bucket hazard memory (anti-camp; our ledgers are place-keyed only; composes riir-stealth + kin_tombstone); (3) `Tiring` repetition satiation (brain.rs:156-163 — per-repetition share loss + hard cap + recovery) → riir-ai: combo/command damp axis (our damps are time-shaped, this is repetition-shaped). Also: multiplicative clamped price/wage walk (market.rs:67-76) → seal shop dynamics idea; cause-chain EventIds → runetrace cause ids; drawn-LUT curves = our authored-DATA law echo. UNREAD: nne_learning_agents.rs (3.6k L), statetree_smartobjects.rs (3.2k L), multiverse_mcts, encounter_director, living/* (25 files).

### xirtus-Instinct @ `9fd62902d4870` — DECLINE (spec-only)

README + media gifs only; docs/ has no text files (verified). Implementation = Foreplay `foreplay-motion` (MPL-2.0, Matsynth-lineage text vendored from xirtus/Matsynth @ `c78940fd` per LICENSES/README) + trainer `foreplay-rehearsal`. The `.fipack` typed-class refusals + checksum mirror riir-vessel A2 laws (BLAKE3 > their FNV-1a64) — compose-note, zero new content. Procedure axis EMPTY (no stackable workflow against standing skills).

### neptune @ `b58d15aecd8e` — GO LOW-YIELD

WGSL inline in .rs (reaches shader_perf as .rs raw strings, line-rules per the Issue-212 posture). Feature ladder ocean→world.

| cand | pattern | anchor | dedup | dest |
|---|---|---|---|---|
| N1 | CDLOD zero-crack border morph (odd boundary vertices snapped onto even coarse-ring vertices BEFORE displacement — adjacent rings share bit-identical coords; morph 0.58×tile smoothstep) | ocean_render.rs:11-13, :511, :927-941 | clipmap/CDLOD/crack-morph zero | 626a |
| N2 | hexagonal barycentric aperiodic tiling (3 hashed rotated taps, variance-preserving sum(vp_i²)=1) | ocean_render.rs:14-17 | zero | POOL |
| N3 | non-blocking GPU→CPU telemetry ring (single-pass workgroup reductions → 64B buffer, 3-frame map_async staging ring) | acoustics.rs:1-16 | compose entries_gpu_61 (overwrite-gating owns safety; THIS owns the readback pole) | POOL |
| N4 | 48-byte fixed-stride record contract (Pod size-asserted; second emitter produces layout-compatible records) | lip_extractor.rs:25-45 | kin entries_gpu_209/entries_73 (compose) | POOL |
| N5 | two-regime fluid posture (2.5D SWE whole-map + narrow-band 3D APIC/FLIP plunge band + ballistic outside) | lib.rs:9-13; flip.rs:19-22 | zero fluid owner; two-regime family compose | POOL |
| N6 | matched-clamp CPU↔WGSL parity (finite_depth_dispersion mirrored line-for-line incl. clamp floors; Stockham parity test) | ocean.rs:417-435 ↔ :1040-1052 | FACE on entries_88 reference-round-replication | FACE |
| N7 | overflow-safe fixed-point atomic<i32> APIC scatter | flip.rs:35 | FACE on entries_gpu_208 (B528 TurboNAX DET_I32) — second instance | FACE |

**FFT ocean solver EXCLUDED on its own dedup/value grounds** (JONSWAP/Tessendorf/dispersion = algorithm-shaped domain math, lane intel; the gpu_166 line is the MLX-slice scope note it is — never a standing corpus ban; left as an open pool item if a lane ever wants it). Also dropped: multigrid RB-SOR (textbook), buoyancy/tube-ride (domain controllers), Toksvig/Schlick/Eikonal/caustics/SSFR/Weber/Ihmsen (simulation-domain lane intel, zero-owner each — `foam|whitecap|toksvig|gerstner|jonswap|multigrid` all zero). Provenance posture exemplary IN-SOURCE: box-labeled measured bench tables + "104/104 live GPU+CPU tests" in README; numbers stay upstream provenance.

### missdaisy @ `a95d34ecd5ef` — NO-GO (spec-only)

README-only at the pin (docs/ text absent — verified; 7 media images). Implementing crates (probe): `foreplay-crumple`, `foreplay-gameplay`, `foreplay-snow` — owned by the Foreplay lane. M1-M6 mechanisms (tyre thermal/wear grip, active suspension level-ride, crash-from-metal two-solver posture, parts book 377/2,819, laminated windscreens ≤5 cracks, cumulative dents) = design-doc grade, zero quotable code. **Vehicles have NO fleet consumer today — profit axis LOW, recorded not routed.** Procedure gold (advisory note only): the **simulate-not-animate counting falsifier** ("55 glasses: 0.13° vs 3.0° lean, 54/55 fall — simulated, not animated" — a physics claim proven by COUNTING on the real sim, echoing our real-boot/PROGRESS law) + box-labeled measured tables + the declared-gaps honesty section (README:104-112, "two crash tests just miss their limits").

## Cross-source coordination (coordinator-resolved)

1. **CWBVH8 first-seen:** base Ylitie-2017 80-byte layout = polymour (`gpu/cwbvh.rs`, bit-shared with Foreplay per their own doc); Foreplay's `UnifiedLeafTag` bit-7 hetero packing = a separate Foreplay atom (VERIFIED: polymour has zero `0x80` hits). Neither batch re-lands the other's atom; both cite this resolution.
2. **SVGF A-Trous** = gpu_157 owned — both repos faces/compose only.
3. **Binned-SAH CPU BVH** = anti-regime of gpu_157 `sah-tree-depth-bounded-by-traversal-stack` — dropped by both analysts.
4. **CoW families** owned (entries_83/203/174) — polymour CowMesh = compose/face only.
5. **Tessera quarry = Foreplay foreplay-quarry** (byte-identical mesh.rs) — Foreplay canonical, Tessera carrying copy.
6. **eris upstream = Foreplay** (6h sync) — any future outbound-PR cites Foreplay as canonical.

## Program yield (post-~50% falsification)

**8–15 rules total** + ~25–35 faces + 4 procedure items + the lane-intel bundles. Tranche split (≤5 landed rules per batch, per the gate): **625** = MapSynth R3 + polymour #1/#2/#3 (face-first cells) + flora F2 + Tessera T1 · **626a** shader_perf ≤5 (MapSynth R1/R2, uvea U1/U2, neptune N1) · **626b** kernel_opt ≤5 (Foreplay (a)/(b)/(c)/(d), genny G1) · **626c** rust_perf geometry ≤5 (rockforge R1/R2/R3/R4, Tessera T2) · **626d** sec + tails (polymour #9 face + the faces roster). Everything else = faces or the unclaimed pool listed by name in `.issues/314`. If tranche-A cells all tie → faces-only close = MARGINAL C+ record, never stretched.

## Weakest points (disclosed)

1. eris / xirtus-Instinct / missdaisy are thin — lane-intel/pointer grades, honestly graded.
2. genny's mixed licenses (root GPL vs crate MPL) — conservative GPL posture; adult-content domain: mechanisms only, never anatomical content.
3. Foreplay read coverage is header-level for most of 1.94M LoC — the UNREAD list above is explicit; "UNSEEN, not clean".
4. Every magnitude number is modeled or upstream-claimed — **analyst-reported**; GOAT cells must measure; no README number is ever ours.
5. Three face-or-rule calls adjudicate at authoring (MapSynth R3; polymour #1; polymour #2).
6. The ~50% falsifier governs every batch; per-source attribution pins BOTH shas for the genny/fauna shared-crate overlap.
7. eris novelty-vs-our-ledgers, uvea/fauna grades, modeled magnitudes = **analyst-reported**; the coordinator-verified list is the five claims at the top.

## Wave-2 deep-dive addendum (2026-12-28, gate session `0ffc63e0-bd87-44da-8328-73fb7ae01ea3`: r1 REVISE 5 folds + 2 notes → r2 AGREE 4 clerical folds)

Owner challenge: "you didn't use subagent to dig the gain for each repo" + the WT=QUIC=UDP correction. Response: **8 deep-dive subagents, one per wave-1 UNREAD residue, full body reads** (one agent rate-limited once, resumed, delivered). This addendum amends the sections above in place; every wave-2 candidate is UNMINED until a batch claims it (lease on plan 635 / ledger 314).

### Verdict updates
- **foreplay-net — NEW source verdict: YES B− POOL.** Full 17.5k LoC read (MPL-2.0). Corpus has NO net domain (operator-name dedup re-run: all net terms zero-owner at this HEAD — plan-635 T0 re-runs at landing). Candidates: **C1 "baseline-delta with cross-cell residual prediction"** (B− benchable-shaped; CORRECTED per gate r1 R2: `prev_deltas` persists across the diffs loop = the PREVIOUS CELL's delta in the same frame, NOT the same cell's delta from the previous tick — "velocity continuity/temporal inertia" STRICKEN; mechanism = temporal delta vs ACKed baseline + cross-cell delta coherence + cross-cell second-order residual (the width ladder — r1 correction: NOT zigzag); without baseline the reference is the previous cell; PackBits applied-to-bitpacked only-if-shrinks; cell axis = spatially coherent vs shuffled deltas, incoherent = anti-regime; first member of a new rust_perf io/netcode family seed) · **C2 bitset set-delta interest** (suggestion-only, **NO CONSUMER IDENTIFIED** — gate r1 R3: aoi_fanout_curator is a per-viewer due-table delivery gate with distance-band stagger, NO entered/stayed/exited set-diff; NOT a consumer; hazards carried in rule text: oracle keys NodeId vs bitset raw index; `remove_entity` does not clear prev_bits so a freed-and-reused index reads "stayed" — fixture needs the slot-reuse arm; reference allocs = ONE BTreeSet + three Vecs per observer) · **C3 quantized-domain change gating** (C+ suggestion; verified at quantized_values_equal) · C4 ghost-mirror/authority-epoch handoff = LANE INTEL (golden rules R0/R13 superseded the topology) · C5 UDP ENet reliability = marginal lane intel (udp_bridge.rs already exists in riir-net, plan 537 T2).
- **MapSynth: C+ → B− corpus / B+ lane intel.** C1 shape-then-normalize volume conservation (gated 1e-4·cut, tests assert) · **C2 banked-time diffusion accumulator (CORRECTED per gate r1 R4: three box passes radius r have variance r(r+1) — the code's factor 3 cancels against the trailing /3.0; "only covered time spent" NOT exact — round() can overspend the bank and .max(0.0) discards the debt; rule form = floor or signed debt, upstream rounding recorded as the defect; kin `proportional-drop-accumulator-fractional-carry` rust_perf entries_130.rs:344)** · C3 weathering as closed-form steady states + ONE logistic · **C9 same-shape interpolation guard** (the best find — on shape mismatch interpolate EVALUATED VALUES never boundaries; seal-clock/sky lanes). R6 upgraded to numeric (25% quarter-nudge + scale-visible-fixed + search-never-crosses-zero).
- **neptune: LOW → LOW-MEDIUM.** **N8 workgroup-tiled P2G scatter** (kernel_opt B, RE-ANCHORED per gate r1 note 1: nearest owner = `threadgroup-scope-reduction-single-writer` entries_gpu_65; N8's delta = the spatially anchored median-particle tile + the two-path fallback; 6912→≤1536 covers GLOBAL atomics only, shared-memory atomics a separate axis; fixture adds the scattered-particle arm) · N9 staged sparse-impulse gather (sibling, compose) · R9 bit-key crossing symmetry → FACE gpu_187. Provenance: swe_exact/shorebreak = UE "Fluid Flux" conventions port — transcription posture note rides any rule from those files.
- **Foreplay YES-bounded stands; polymour YES B+ stands; eris MARGINAL holds; genny YES B− stands (+7 pool atoms, N1 regraded); rockforge YES B body-confirmed.**

### Gate-mandated corrections to wave-1 rows
1. **Hi-Z candidate FACE-graded** (gate r1 R1): entries_gpu_194 `conservative-sphere-hiz-tangent-mip3` + `two-phase-pingpong-hiz-disocclusion-rescue` OWN the family; Foreplay's hiz_classify uses the 8-corner AABB projection gpu_194's ref_shape names as the naive arm; mip loop exits `ix1-ix0 <= 2` = up to 3×3 taps (never "≤2 texels"). Surviving delta = the typed unprovable→never-cull verdict → FACE text on gpu_194.
2. **LumenZero retarget:** the mid tier is a SINUSOIDAL fake (0.92+0.04·sin+0.04·cos, lumen_zero.rs:1338-1372) — the genuine RC is gen2_moonshots.rs PenumbraHologramSolver (:1489-1697; forward-form 2D dyadic: transmittance hand-off, `(d·branching) % d_far` child mapping = a differential-test cross-reference for OUR WGSL merge's index arithmetic ONLY, energy forms differ). The wave-1 lane-intel row retargets; LumenZero must NOT be cited as a cascade.
3. **SVGF scoped (gate r1 R5):** "vacuous" holds ONLY for SVGF_DENOISE_WGSL (fixed σ, step 1). Crate-wide withdrawn: megalights_substrate.rs:752-830 denoiser driven by temporal_variance → **FACE on gpu_157**; visbuf_pipeline.rs:286 disocclusion pass (rasterizes clusters disoccluded in pass 2) → **FACE candidate on gpu_194 two-phase-pingpong-hiz-disocclusion-rescue** (header-read label, gate r2 clerical fold 3).
4. **AgX: at least FOUR spellings** (gpu_pathtracer.rs:686 smoothstep sigmoid is the fourth; cine_postprocess + clustered_lighting carry further unclassified fns); one is the Narkowicz ACES fit MISLABELED AgX (wavefront_restir.rs:1609-1612) — nobody cites that path as AgX. Drop stands.
5. **missdaisy upgraded UNVERIFIED → 5/7 verified in code** (tyre 24-sector wear ring, level-ride, windscreen MOST=5, dents 45J hypot, unzip/lurch/hold); 2 prose corrections (parts "about 345" not 377; 50ms in no test). ClassDB measured 446 methods/15 classes. Wave-1's OUT=22 → 132 scalars (22×6).
6. **polymour #1/#2 DEFAULT-FACE CONFIRMED sharpened:** whitewater hash rebuilt TWICE per emit step; dense-id inapplicable (float-floor cell keys); LM clone semantically required (destructive solve) — the atom is the nested Vec<Vec<f64>> storage; nothing LM-specific survives.
7. **MapSynth "37 numbers" → 72 stored f32s** (calib.rs:5 doc stale vs code — propagates to refab proposal 001/issue 011); port-scope GAP: events.rs drags the engine-grow half (preset.rs → bark/rock/masonry/calib, ~1.5k LoC, all std — name them in issue 011); determinism gates = FOUR-part invariant + n=79 partial-tile boot; NO rayon (std scoped threads); image = I/O helpers only; WGSL twins paste after TOOLS_WGSL.
8. sss.rs dead-doc-path RESOLVED (crate left the tree); eris foreplay-ir verified-empty; eris sigmoid disclosure: nne RL policy decode uses masked softmax (legitimate) — cognition compliant; polymour Nanite claim VERIFIED real (textbook vertex-clustering, drop stands).

### Wave-2 pool + faces (all UNMINED)
**POOL:** foreplay-net C1 (renamed), C2 (no consumer, hazards carried), C3; mapsynth C1/C2(corrected)/C3/C9; genny N1 (face-or-rule vs `entries_18 repr-align-register-partition-store-forwarding` — the ORDERING lever on the store-forwarding axis the corpus owns at LAYOUT level; compose-cite mandatory), N2 reverse-pass relaxation, N3 drift-band pair-cache invalidation, N4 triangle-inequality broadphase early-out (zero hits), N5 rate-derived substep scheduling (3 instances), N7 DVec3-interior predicates; polymour N2 monotone early-abandon, N3 endpoint-bucket chaining ×2; foreplay-misc N1 AVBD adaptive-penalty dual ascent (zero hits), N5 8-wide SoA i8 crowd inference (pre-file dedup owed); neptune N8 (re-anchored)/N9.
**FACES roster additions:** gpu_194 ×2 (Hi-Z typed verdict; visbuf disocclusion pass, header-read) · gpu_157 (MegaLights variance denoiser) · entries_126 ×2 (bounce-ray fused Morton; QEM flip/fin-fold guards) · entries_173 ×2+clause (4×4 NEON matvec; dual-input mirror sweep) · entries_113 (BLAS geometry-hash revalidation, 2nd source) · entries_80 (sculpt generation-stamp — the dedup gate working: the wrap-clear IS the corpus form) · entries_103 (ListBase both-guards) · entries_191 (NaN-canonical rollback hash, 2nd instance) · gpu_187 ×2 (to_bits tuple; bound_cave bit-key) · sec B375 (aggregate re-clamp) · dense-id u16 remap · gpu_157 (children-after-parent reverse-refit layout) · genny G1 2nd instance · Issue-940 fail-loud amendment · px-fade fur instance (rides 626a R1) · T1 same-lineage corroboration (nanite lazy heap — NOT independent evidence, real-decrease-key control unchanged) · R3 corroboration (polymour take_dirty_pages, 2nd instance of dirty→upload-rect).

### Read censuses (wave-2, disclosed)
foreplay-net 17.5k LoC ~90% line-read · foreplay-render ~8-9% at depth, 100% of the wave-1 priority list · foreplay-misc 16 modules body-level · polymour 28 files/~34k LoC (residual ~55% = editor plumbing, structure-grepped) · eris ~25 modules (living/mind.rs 2.5k + ~15 town-sim files still unread, same-class) · neptune ~85% structure/~35% deep-body · rockforge mineable core full; editor surface unread (rate-limit) · mapsynth ~30% full + 3k targeted (solid.rs 27 material bodies ~25% unread — NO candidates drawn from them) · genny/fauna mechanisms-level (species = data tables, KILL class confirmed).

All analyst-reported labels from wave-1 carry forward unchanged; this AGREE upgrades none of them. Coordinator-verified wave-2 items: entries_18 store-forwarding ownership, entries_130:344 cite, the genny sub-wave anchors, a sample of the dedup greps.
