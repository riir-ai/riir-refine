# 653 — Ravine (diffusionstudio/procedural-webgpu-vegitation) distill verdict

**Status:** DISTILLED — pending owner decision

## Source

- URL: https://github.com/diffusionstudio/procedural-webgpu-vegitation (package `ravine`)
- Pin: `0aa45e9ddb3008472da2518be7f75d680aa9022c` (tip 2026-12-27, "Add LICENSE file and update package metadata")
- License: MIT (DIffusion Studio Inc.) — outbound-PR lane OPEN in principle
- Inspected: 2026-12-29 (m3, `.raw/procedural-webgpu-vegitation`, kept for the batch's mine-time re-read; cleanup rides Batch 646's landing (plan 650))
- Shape: ~20,677 lines Rust + 9,416 lines WGSL; edition 2024; `[profile.release] opt-level = 3, lto = "thin"`; zero `todo!()`/`allow(unused)`; naga dev-dep validates WGSL in `cargo test`; deps glam + bytemuck only (wgpu on wasm32)
- Provenance: Diffusion Studio's showcase demo of their proprietary "Astra 6.3" engine (author konstantinpaulus, "pure math, zero 3D assets" — web-search provenance). The scene's constants (CHANNEL cross-section table, `washed()` bounding boxes, zone thresholds) are scene-specific — grade at PATTERN level, never the constants.
- Web search: repo is real-time WebGPU waterfall demo; no crates.io presence.

## Verdict

YES **B− corpus** (split batch kernel_opt + shader_perf + rust_perf) · lane-intel **MEDIUM** (seal-render waterfall/water/grass ambient lanes as a QUESTION with constraints; seal-tactics wasm client) · coverage neutral · procedure NO.

Verdict gate: REVISE round 1 folded in full, session `688e9629-6efd-4702-8caf-f32a46160d4f` (2026-12-29). Reviewer re-cloned at the pin and re-ran the greps; every factual claim re-verified first-hand by the coordinator (counting-sort owner `entries_gpu_148`, `bevy_canvas_waterfall.rs` header, `src/tests.rs` cap assertions, 24-byte vertex arithmetic).

Conditional bar (the gate's own clause): **if fewer than 3 rules survive mine-time re-read, downgrade to a faces-only batch.**

## Ranked candidate table (post-REVISE)

| # | Pattern | Source file | Domain | Grade | UPSTREAM | Notes |
|---|---|---|---|---|---|---|
| 1 | Two-phase wrapped advection transport | `shaders/waves.wgsl` `transport()` | shader_perf SampleBudget | B | absent | Quote corrected at the gate: `lod((st−vel·b)·scale+0.5,…)` — the half-offset rides AFTER scaling; the load-bearing clause is that each phase's weight is zero when it wraps, so the coordinate never drifts unboundedly. Zero corpus owners (entries_187 hits = overflow/workflow prose). |
| 2 | Analytic cubic B-spline from 4 linear taps | `shaders/waves.wgsl` `shelfBands()` | shader_perf SampleBudget | B− (conditional) | absent | Holds ONLY with the in-source reason carried in-rule: slope continuity matters because the glitter path magnifies tiny tilts. Textbook Sigg-Hadwiger class — novelty moderate; adjacent to gpu_208's neptune APIC B-spline face (different axis: reconstruction filtering vs splat kernel) ⇒ compose-cite. |
| 3 | wasm arena pre-sizing (pages cannot shrink) | `src/mesh.rs` `Mesh::sized` + `src/lib.rs` | rust_perf allocation | B− | absent | NARROW form at the gate: growth reallocation leaves DEAD BACKING BLOCKS in linear memory (wasm pages grow but never shrink); generic "pre-size your Vec" is not new. Anti-regime in-rule: hard-coded measured counts go stale when content changes. NotBenchable-by-platform. Composes entries_06's Batch-550 vegetation face (`landscape-engine/docs/vegetation-performance.md`, with_capacity+spare_capacity_mut); entries_58 capacity-accounting adjacent-distinct. Grows the thin wasm family. |
| 4 | Quantize-in-sqrt-domain packed channels | `src/mesh.rs` `Vertex` | rust_perf layout | B− | absent | CORRECTED at the gate: the vertex is **24 bytes** (p [f32;3] 12 + normal [i8;4] 4 + tint [u8;4] 4 + uv [u16;2] 4); `Mesh::sized(10_971_000, …)` × 24 B ≈ 251 MiB, just under the cap. The RULE is the quantization-domain half: `(wind.sqrt()·127.+0.5) as i8` stores the sqrt so millimetre bends on small organs keep resolution in the SAME byte as a palm leaf's full excursion (decode `powi(2)` in `radius()`). |
| 5 | Tag-dispatched 4th normal byte | `src/mesh.rs` `Vertex` | rust_perf layout face (or 2nd rule) | face | absent | The spare signed byte carries per-material semantics (wind excursion / radius² / fracture opening / shoot form / junction flag). The GATE's hazard is the rule's anti-regime: `junction`/`radius`/`opening` carry `debug_assert_eq!` on the material tag, `shoot`/`form` do NOT — a tag-overloaded byte with unguarded accessors. |
| 6 | Log-spaced depth-bin transparent ordering | `shaders/order.wgsl` | kernel_opt Dispatch | CONDITIONAL — delta-only rule or FACE | absent (their design) | DISTINCT-FROM `entries_gpu_148 counting-sort-route-permute-one-kernel` (verified: owns GPU counting sort, carries 5 faces) + `entries_gpu_20`'s 64K-bucket sampler face. Mint ONLY on the delta: (a) the log-distance key `4095 − 694·log2(1+d/0.14)` (log spacing keeps bins well below the resolved bubble radius near the lens — perspective makes distance monotone per ray); (b) the cull pad `max(0.10, clip.w·0.10)` including defocus extent + swept shutter; (c) the two-level scan (each lane owns 16 consecutive bins, scan lane totals only, distribute). HAZARD in-rule: rank comes from `atomicAdd` ⇒ within-bin order is ARRIVAL order and can change between frames — safe only when bins are finer than visible overlap. If the delta reads thin at mine time ⇒ face on gpu_148. Compose: coldwave `gpu-compaction-preserves-order-prefix-scan-not-atomic-append` (B558) owns order-preserving compaction. |
| 7 | Guaranteed-buffer batch partitioning | `src/lib.rs` `generate()` + `src/tests.rs` | kernel_opt host-orchestration | CONDITIONAL B− | absent | SCOPED at the gate: WebGPU default `maxBufferSize` = 256 MiB; the default `maxStorageBufferBindingSize` is 128 MiB — the rule names VERTEX/INDEX buffers only and states the storage limit separately, never a blanket "256 MiB". Evidence upgraded to `src/tests.rs:648/684/704` (asserts roots < 256 MiB, `verts.len()*stride` < 256 MiB, index ≤ 256 MiB) — stronger than the lib.rs comment. The law: partition generated geometry at independent-feature boundaries (crown/banks/water batches in `generate()`) against the GUARANTEED floor, never the adapter query. |
| 8 | Parcel splat + fixed-point atomic mass grid | `shaders/opacity.wgsl` | FACE on entries_gpu_208 | face | present (their own) | WGSL POSITIVE INSTANCE of `deterministic-moe-accumulate-fixed-point-atomic` (pre-quantize-for-associative-adds owner): `units=vec4i(round(v·q·precisionQ))` then `atomicAdd`. Gate note carried: NO clamp before the conversion (unlike the neptune per-addend-clamp face) — the face records the divergence. Tent-kernel unit-area flux pre-weight rides as a splat-family cite beside the neptune 27-node B-spline face. |
| 9 | Media-boundary clamp in interpolation | `shaders/wind.wgsl` `windUVW()` | shader_perf face | face | — | Thin: clamp the sample coordinate to one medium so a plant straddling the waterline never interpolates surface agitation into a dry bank. |
| — | Shared-edge split identity cache | `src/relief.rs` `EdgeCache` | DROPPED | drop | absent | Gate ruling: midpoint caching per (min,max) edge is standard subdivision; the split predicate is scene constants. Compose-cite beside entries_126 `simplify-locks-seam-border-vertices` at most. |
| — | `connect()` strip stitcher; 2×2 box mip; Support intrusive grid | `src/water.rs`, `shaders/mip.wgsl`, `src/support.rs` | DROPPED | drop | — | Thin / standard spatial hash (entries_221/224 "spatial-hash" hits = fixture prose, but no novelty beyond the classic). |

## GOAT

No candidate passes C1 on an existing validator — wins are GPU-bandwidth / wasm-only / picture-quality axes ⇒ C1 fails for a DOMAIN reason ⇒ per-rule annotations (`NotBenchable`, bench_spec None), never demotions (Batch 136 precedent). Graded on decision content × novelty × dedup × yield.

## Axis 2 — lane intel (MEDIUM, per the gate's downgrade)

- **seal-render** ambient lanes (`crates/seal-render/src/bevy_canvas_waterfall*.rs`, `bevy_canvas_water_patches.rs`, `bevy_canvas_grass.rs`): the gate verified the waterfall module's own header — "Every moving part is a closed form of `globals.time` … the water's own fall is the rig's per-run UV flow, a uniform written once." A stateful shallow-water sim (hydraulics.wgsl) goes AGAINST that design; two-phase advection only pays where velocity varies in SPACE, which a uniform UV flow does not. **The follow-up is filed as a QUESTION naming these two constraints, never as a list of transferable techniques.**
- **seal-tactics** web client: wasm arena pre-sizing + guaranteed-buffer batching map to its Bevy wasm uploads (tactics-view). Intel only.
- **riir-retro** rhrc GI: the ravine's probe irradiance (`irradiance.wgsl`, `cache.wgsl` probe paging) — intel only.
- **riir-refab / riir-reframe** (the owner's first guess): **WEAK — no mapping filed.** refab = motion retarget/GLB surgery; reframe = media upscale/depth. The procedural flora/water patterns map to the game render stack instead. Recorded honestly.

## Axis 3 — product coverage

Neutral. shader_perf's WGSL family grew via the xirtus wave (webgpu-virtual-mesh, coldwave, MapSynth, neptune, uvea, rockforge); the ravine is another member, not a gap. The wasm32 NotBenchable-by-platform family in rust_perf is thin (2-3 rules) — candidate 3 grows it. glam already cited (entries_18).

## Axis 4 — procedure

Kill rule satisfied: no named trigger + ≥3 gated steps; the source is a demo, not a repeatable workflow. Note only.

## Dedup evidence (greps over `riir-refine/src`, both vocabularies, hits read; re-verified by the gate reviewer at corpus `77d370e6`)

- advection / flow-map: ZERO owners (entries_187 hits = overflow/workflow prose)
- counting-sort: **gpu_148 owner + 5 faces, gpu_20 64K-bucket face** (first greps missed — `kernel_opt/corpus.rs` is a directory; corrected)
- OIT / order-independent: ZERO in kernel_opt (sec proposer hits irrelevant)
- wasm-cannot-shrink arena: ZERO owners
- vertex 4th byte / sqrt-domain quantization: ZERO owners (entries_138 hits = transparency-hint prose; entries_26 "spare" = spare-memory)
- fixed-point atomic splat: gpu_208 confirmed OWNER ⇒ face
- edge-split: entries_126 adjacent-distinct ⇒ dropped at the gate
- prefix-scan bins: coldwave B558 owns compaction ⇒ compose
- B-spline taps: gpu_208/gpu_232 hits are the neptune APIC splat kernel (different axis) ⇒ compose-cite
- wasm arena: entries_06 vegetation face (Batch 550) is the family's prior member ⇒ compose

## Yield estimate

~11 candidates → post-REVISE: **3-4 rules + 2-3 faces** expected to land; 2 further rules CONDITIONAL (log-bin delta, 256 MiB scoping). Fallback per the gate: fewer than 3 surviving rules ⇒ faces-only batch.

## Honest caveats

- Scene-specific constants everywhere — patterns only.
- The demo layer of a proprietary engine; provenance is this repo only (MIT, outbound-PR open).
- Read ~14 representative files + greps; the 43 shaders / 18 flora submodules are marked unverified — re-read at mine time at the pinned sha (verify HEAD == `0aa45e9d` first; the `.raw/` clone is KEPT for the batch).
- wasm32-only build posture (`cfg(any(target_arch = "wasm32", test))`).
- No benchable lead at all — the batch is annotation-heavy by design.

## Queue slot

Batch 646 — plan `.plans/650_batch646_ravine_split_batch.md`. Snapshot line recorded in the same commit as this note.
