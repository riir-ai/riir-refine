# SmartImposter Family — Parallax Octahedral Impostors, WebGPU Far Field, Procedural Vegetation

**Status:** DISTILLED — mining BATCH COMPLETE (slice 1 LANDED 2026-12-13 zed-05c8b544@amo [shader_perf 19→23 — 4 rules + the SP3 face, verdict r1 session 8e237a23 refused the SP3 standalone-rule promotion]; SLICE 2 LANDED 2026-12-15 zed-e2cf4a8c@amo [Batch 503 slice 2: kernel_opt 1247→1249 entries_gpu_209 ×2 — two-pass-atomic-depth-id-point-raster [Compute, B] + tile-relative-quantised-instance-records [MemoryAccess, B−] — + rust_perf 685→687 entries_175 ×2 — lod-state-hysteresis-rebuild-on-change [caching, B−] + field-split-bc-blocks-over-container-formats [io, B−] — + the RP2 outcome as the count-neutral FACE on entries_99's cache-restore-adopt-or-drop-whole-entry [the asset-bake-cache key-completeness instance, the pre-registered FACE-or-dup adjudication executed: rule-only-if-unowned held FALSE — the key-completeness axis is owned, the face carries the bake-key positive instance]; RP1's re-adjudicated validator cell EXECUTED at mining per the plan [bench_spec Some, the physical count cell: ParetoDominant 3/0/0, allocs 1025→2, G-det ×3 stable, G1+G5+G-det ALL PASS]; T0 clones HEAD == pin EXACT re-verified at slice time, all quotes byte-verified; fixtures b503s2 5/5 kernel + b503s2_perf 9/9 rust_perf standalone debug AND -O; goat_g1 range 1..=209 + per_file join + len-pin 210 + status store re-emitted 1249 rows; G1 full cascade 358 green / 0 FAIL; lib 4186/0 default + 4225/0 rust_perf_bench; clippy −D ×3 postures; retrieval floors ran in-suite]). Original slice-1 status: shader_perf 19→23 — 4 rules + the SP3 face after verdict r1 session 8e237a23 REFUSED the SP3 standalone-rule promotion [the T1 conditional met by inference alone, the write-down law held, the fifth rule removed in the follow-up commit; the face carries the consistency + once-derivation axis with the corruption mechanism marked INFERRED-unmeasured], fixtures b503_perf 7/7; slice 2 = kernel_opt + rust_perf KO1/KO2/RP1/RP3 + the RP2 outcome, open under the renewed lease exp 2026-12-15T19:00Z). Lane-intel routed to mmorpg-sprints Issue 478. Verdict-gate session `1cdcfc94-e830-4e80-ad91-96243a41d96d` (r1 AGREE with 5 riders, all folded; decision-row r2 REVISE → r3 final, recorded in 478).

## Sources

| repo | pin | license | grade |
|---|---|---|---|
| SamG-Coder/SmartImposter (Rust+Vulkan RT forest renderer) | `a38419b6dbb6d33f1b720b510da7269cee072b4b` | MIT | YES C+ (CPU-half only; RT GLSL out-of-domain for wgpu corpora) |
| SamG-Coder/SmartImposter-WebGPU (wgpu/WASM port — PRIMARY transcription source) | `a7097fd7947a1d15a3873a9575be92decb92c033` | MIT | YES B− |
| SamG-Coder/ProcThreeTree (Three.js procedural vegetation editor + impostor bake) | `bd05b663b90ea159860c7dd0b2b59a5e39d0b707` | MIT | MARGINAL C (bake = editor reference design, not rules) |

Owner ask (2026-12-12): "maybe good addition for riir-refab and also optimization for our riir mmorpg which consumer is game repositories". Verdict on the routing half: **NOT refab** (motion/retargeting charter; nothing here does motion; procedural vegetation is content, and the game uses authored art). The techniques are renderer-and-press concerns → mmorpg-render (mid-band impostor + census run) and mmorpg-editor (impostor press, IF adopted), routed via mmorpg-sprints Issue 478.

## The techniques (what was read, at the pins)

**Impostor bake + atlas** (desktop `renderer.rs` frame crop, `bake.rgen`; WebGPU port; ProcThreeTree `impostor.js`): hemi-octahedral grid of orthographic views (12×12 desktop, 3–13/axis ProcThreeTree, 144 views WebGPU), baked once + cached keyed on (asset, settings, bake shaders); frames CROPPED to the plant's reach (65–90% of square texels empty for trees — 4.16 GB vs 7.35 GB measured); coverage-weighted mips (empty texels never drag depth/colour toward zero); BC3/BC5 compressed; per-(cell, mip) frame-bounds texture so the march rejects out-of-crop samples at runtime.

**The march** (`forest/march.wgsl`, the desktop `impostor.rint` ported to a rasterised-box fragment shader): ray in plant space → 3 nearest hemi-octahedral frames by sharpened barycentric weights (`w⁴` normalized) → pick ONE stochastically (blending 3 misaligned views causes ghosting/smeared look; temporal accumulation averages the choice); parallax march against baked depth in the frame's ortho space — adaptive step count from depth span (`clamp(ceil(span/(0.8·SHELL)), 6, 40)`), step range slab-clamped to the ray∩frame-box (exact i_first/i_last), front-crossings-only (empty→solid latch), coverage decided ONCE per crossing (`mix(0.03, 0.97, rnd)` per-pixel threshold — per-step testing biases to max-along-path: crowns too dense, shadows solid), 6-iteration binary refinement, SINGLE-mip march fetches (`floor(lod+0.5)`; exact LOD only for the winning texel's albedo/normal), mesh dissolve handover shares per-channel random numbers with the mesh pass so exactly ONE representation answers per pixel; camera-facing rect rasterisation beyond 192 m (grow = dist/(dist−depth)); depth-slab + frame-bounds skips "picture-neutral" (RESULTS-march.md).

**Far field** (`tf_far_core.wgsl` + RESULTS-far.md): compute point rasteriser — tree = its view rectangle; depth pass `atomicMax` on float bits into a COPY of the frame depth (nearer geometry hides points for free), then an id pass (visibility buffer), resolve lights once; records 24/16/8/4 bytes (8-byte: tile-relative 11-bit x/z + tile-carried height range + 6b variant / 13b tint seed / 6b scale / 7b yaw look-word; 17×17 ground grid for 4-byte); 16M bare points in 0.77 ms; per-tree handover banding by tint seed (no line on the ground); measured thinning schedules (prefix-of-tile-order with weight-preserving fade band).

**Shadows** (RESULTS-shadows.md): the desktop's per-tree shadow ray marched WITHOUT RT — 2.5D grid of 8 m cells + tree-top pyramid, layered march of one sun-facing impostor frame per tree, 16 coverage thresholds; shadow pass 3.2–5.3 ms worst station at 1m/4m/16M trees; halves the picture diff vs desktop.

**Assets/download** (assets-study/REPORT.md): brotli -11 of field-split raw BC blocks = 455.6 MB → **77.9 MB (17%)**, byte-identical decoded captures in the real browser; KTX2/Basis every mode loses the march's needed depth precision and UASTC is no smaller than brotli'd BC; zstd 3.3 GB/s vs brotli 0.8 GB/s decode (Content-Encoding does the brotli part free); frame-crop to own plant = 44% size cut.

**ProcThreeTree distinct bits** (`impostor.js`): capture systems depth/sphere/billboard/latitude; grid 3–13 views/axis, tile 32–1024 px, supersample+resolve MRT bake; rAF-batched async bake with AbortSignal + per-batch progress; atlas metadata v1 (center/radius/grid/tile + byte-length validation); `createTreeLOD` (mesh + impostor at height×6); per-placement reconstruction overrides without recapture; LOD bundle + collision-capsule export.

## Ranked candidates (pre-falsification; full dedup re-runs at mining, plan 481)

| id | domain | grade | notes |
|---|---|---|---|
| SP1 single-stochastic-view-pick-not-blend | shader_perf | B− NotBenchable-by-domain | sharpened-barycentric (w⁴) pick of ONE view + temporal accumulation; regime: multi-view atlas sampling WITH a temporal pass; anti-regime: no temporal accumulation (flicker → blend) |
| SP2 march-coverage-once-per-crossing | shader_perf | B | quality+perf law: per-step testing biases to max-along-path AND costs a fetch/step; ⚠ face-or-rule adjudication vs `loop-carried-sample-to-explicit-lod` BEFORE fixtures |
| SP3 march-single-mip-fetch | shader_perf | B− | ⚠ expected dedup outcome: FACE on `loop-carried-sample-to-explicit-lod` (that owner owns loop-carried-sample LOD; this is the pinned-march-mip instance) — adjudicate before authoring |
| SP4 march-slab-clamp-steps | shader_perf | B− | exact slab clamp of the march's step range before looping |
| SP5 dissolve-handover-shared-random | shader_perf | B− decision content | both bands' shaders share per-channel RNG so exactly one representation answers per pixel; regime: temporal accumulation present |
| KO1 two-pass-atomic-point-raster | kernel_opt | B− | atomicMax-depth-then-id visibility buffer starting from a frame-depth copy |
| KO2 tile-relative-quantised-records | kernel_opt | B− | 8-byte world-static record layout + tile info sidecar |
| RP1 lod-state-hysteresis-rebuild-on-change | rust_perf | B− benchable-shaped | rebuild instance list only on state change; adjacency entries_02 (state-machine FOOTPRINT — different axis), adjudicate at mining |
| RP2 asset-cache-key-binds-shader-hash | rust_perf | C | expected FACE-or-dup vs cache family (entries_98) / gpu_338 key-completeness |
| RP3 brotli-field-split-blocks-over-container-formats | rust_perf | B− NotBenchable-by-domain | custom-consumer BC data textures; anti-regime: albedo-only (universal decoders), CPU-decode-bound paths |

Drops: lawn 192-view ground layer (forest-specific), canopy geometric-optical model (stand-scale content), DLSS/SER/NGX (NVIDIA-only), FFT ocean/globe/atmosphere (out of scope), erosion/succession/forest-growth sim (content generation, not perf), F-16 flight model (out of scope).

**Yield estimate:** 4–6 rules + 2–3 faces after ~50% coordinator falsification. No GOAT benchable candidate — the win metrics live in GPU frame time / image quality the rust_perf validator cannot host (the dial9/Batch-136 annotation class); RP1 is the only benchable-shaped candidate, validator fit re-adjudicates at mining. P113: every fix-shaped candidate is the source's OWN landed code (PRESENT at pins) — decision content only, outbound-PR surface EMPTY.

## Dedup gate evidence

- `octahedral` across mmorpg-render/mmorpg-remake/mmorpg-editor/riir-refine src: **zero hits** (grep 2026-12-12).
- `impostor` in game-stack src: only mmorpg-remake presence/party — a **cull class** (capsule/not-drawn), not a visual impostor. Corpus hits are false-friends: entries_88/144 "bool-impostor" (serde coercion face), entries_153 cites the grep vocabulary in adjudications only.
- shader_perf rule-name grep: 7 rules, no impostor/LOD-band/far-field family. kernel_opt/rust_perf: no rendering-impostor owners. Zero-coverage instrument proven live both directions (real strings hit: presence.rs impostor rows, entries_88 bool-impostor).

## Lane intel — game repositories (the owner's actual question; full reference design in mmorpg-sprints Issue 478)

- sprint!344 live state: shared-billboard shader landed for AMBIENT quads only; KTX2 press+transcode landed; body LOD landed with presence impostors = capsule/not-drawn. **No distance-band visual impostor lane exists** for scenery/monsters in mmorpg-render/mmorpg-remake.
- Precedent that bounds the claim: mmorpg-render Research 001 / Issue 003 meshlet REFUTED ("every cell refuted", optimize-game standing negative) and the same-box webgpu-virtual-mesh verdict (2026-12-12, session `fb2a7428`) recorded the bounded negative. Impostors attack DRAW-CALL COUNT for scattered repeated props (not triangle count) — but adoption is unproven until the sprint!343 census instrument (`draw census switch`, landed mmorpg-render `492ac631`) measures a real zone. **Census-first is the precondition.**
- Plan 412 boundary (decided via verdict r2/r3, recorded in 478): `strip_body_stand_ins` (viewer.rs:3065-3067) + `attach_monster_meshes` (viewer.rs:2983-2988) govern EVERY body — nothing stands in for absent art. A press-baked impostor from the SAME vessel art, displayed only where that art is present, is a cheaper rendering of the real picture, not a stand-in — admitted under census-first + per-family pre-registered fidelity gates + gameplay-signal channels preserved (monsters) + picking/targeting resolves to the same entity; players/NPCs/named/boss/quest monsters excluded; re-open triggers recorded.
- KTX2 caveat (data textures ONLY; sprint!344's landed albedo lane is NOT reopened): brotli of field-split BC blocks = 17% of raw, byte-identical captures; KTX2/Basis loses march-relevant depth precision; UASTC no smaller than brotli'd BC.
- Far-field point rasteriser + 2.5D shadow grid: LOW relevance at the game's zone scale (study only).

## Procedure axis

NO/deferred — the measure-vs-reference discipline is owned by calibration-gate + optimize-game bench law; the ProcThreeTree bake procedure lives in Issue 478 as reference design until an editor impostor lane exists (a skill now would be sprawl).

## Caveats

Unread files (re-read at mine time per protocol): tf_far_{compute,cull,draw}.wgsl bodies, shadows/{build,csm,resolve,gbuffer}.wgsl bodies, SmartImposter renderer.rs/atlas.rs bodies, ProcThreeTree lod.js/shaders.js, RESULTS-{canopy,march,near,combined}.md bodies. Clones REMOVED at the recording commit (teardown law); re-clone at the pins above for mining. WebGPU numbers are one machine (RTX 5080, Edge 158) — provenance, never a bar.
