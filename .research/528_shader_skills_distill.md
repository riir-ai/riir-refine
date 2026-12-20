# Research 528 — shader-skills distill (gokayfem/shader-skills) + glsl-studies delta re-verdict
**Status:** MINED — Plan 528, Batch 550, `fb07cb24` (2026-12-17).

## Source

- **Primary — https://github.com/gokayfem/shader-skills** @ `6b5b79a60355a65126fede68501b22306bfc43be` (shallow clone `.raw/shader-skills`, tip 2026-12). License: **MIT**. Clone REMOVED at the recording commit; the batch's T0 re-clones at the pin.
- **Co-source — https://github.com/gokayfem/glsl-studies** @ `fbd8580b87b6b29578f3a4a0f9249128a7de64c9` (shallow clone `.raw/glsl-studies`, tip commit-dated 2026-12-14T14:32+03:00). License: **MIT**. The ALREADY-MINED pin is `eedc89ba80088e3037cd4b8c739bc658a9e850db` (riir-refine Research 470 / Batch 450, landed 2026-12-04). Clone REMOVED at the recording commit.
- **Delta proof:** GitHub commits API for `path=prompt.md` shows the mined pin's prompt.md commit at 2026-11-30 ("Update prompt.md with volumetric/WebGL2 learnings and add AGENTS.md") and a NEW commit at 2026-12-14 ("Document cinematic shader review, GPU optimization and WebGL2 validation") — the delta is verified, not inferred.
- **Upstream state (P113):** every candidate row is the source's OWN landed decision (the worlds are their engines; the docs record their fixes; the checker is their tool) — `UPSTREAM: present-by-construction`, outbound-PR lane EMPTY, decision content only.

## What shader-skills is

The agent-skill packaging of the same author's glsl-studies material (the source's own SKILL.md links glsl-studies as its examples shelf): `skills/shader-art-coding/SKILL.md` + a **275-function GLSL library across 25 modules** + a dependency **bundler** + a Python **checker** (`scripts/glsl_tools.py`, 816 lines) + an **eval harness** (`evals/` — prompts + graders incl. negative evals) + **two WebGPU worlds**:
- `worlds/dive` — underwater scene (JS/WebGPU): cell-order culling + row-merge draws, half-res light shafts, timestamp-ring adaptive resolution.
- `worlds/landscape-engine` — **a Rust/wgpu workspace** (`crates/solstice-render` with GI depth pyramid, HZB, streaming, vegetation) whose docs carry the measured tables: `vegetation-performance.md` (RTX 5080 forest cells 5.938→5.357 ms ground / 4.271→3.547 ms overview), `performance-audit.md` (the CPU table below), `streaming.md` (residency/priorities/budgets).

## What changed in glsl-studies since the mined pin

- **prompt.md restructured + expanded** (113 lines at HEAD). ALL Batch-450-mined learnings re-verified PRESENT at HEAD verbatim (bound-before-solving incl. the `smin(a,b,k)` skip; keep-every-winner incl. the fracture `maxDiff 219` artifact; conservative structure `rmr + 2.0*me`; separate-distance-and-shading; hoist-invariants; protect-signs incl. the exact Voronoi bisector form; the measured A/B table incl. the weave revert). NEW since the pin: the **host-techniques table** (parallel shader compile polling; cull static cells camera-vs-light-frustum separately; fill-rate tiering with depth-aware reconstruction; bounded frames-in-flight + fence poll + resolution steps WITH hysteresis; rotate pixel-pack buffers + fence + late retrieval), **"Choose which work to share"** (passes classified by invalidation; First Song quarter-res water column = 1/16 rays), **temporal-reprojection validity gates** (reject out-of-bounds UVs / depth changes / surface-ID mismatch / disocclusions; clear history after cuts/seeks/resizes), and the **GPU-timer discipline** (poll QUERY_RESULT_AVAILABLE late; discard GPU_DISJOINT_EXT; "CPU time around a queued draw cannot establish GPU execution time"). This NEW material converges with shader-skills' frame-budgets.md — same author — and feeds the ONE batch below.
- **Collections 34 → 48** (~479 → ~1,300 .glsl files; new families: skin, ceramics, food, optics, minerals, interfaces, textiles, wear, ...). Per Research 470's mining scope the standalone studies are APPLICATION surface (positive-instance pool, never a rule source); the rule-bearing surface (prompt.md + `lib/00_common.glsl` layers) is unchanged in shape — most new collections are self-contained (no common lib; `interfaces/` carries a 49-line one). **No separate glsl-studies re-batch** — the delta rides the shader-skills batch as co-source.

## Domain routing

- **rust_perf** — S1 (the CPU lead), S6 (io), S7 (layout).
- **kernel_opt** — S2/S4/S5 (GPU-host orchestration + measurement-honesty).
- **shader_perf** — S3 (render-pipeline/pass traffic), S8 (numerics annotations).
- **Tempting WRONG domains named:** (a) kernel_opt-for-everything — the worlds are GPU-flavored, but S1's win is a pure CPU data-structure fix; (b) the reverse trap — routing the CPU table to kernel_opt because the file lives in a GPU repo; (c) clippy_lints — the checker's patterns are GLSL regexes, not Rust structural lints.

## Dedup evidence (live greps this session; T1 re-greps with recorded commands owed for S2/S6)

- **S1 zero owners.** FALSE-FRIENDS named AND verified this session (so the next grep reads them as non-coverage): kernel_opt `reverse-scan-via-double-flip` (the cumsum idiom — parse-only status row) and entries_gpu_02 `identical-uniforms-share-single-slot` (the uniform-buffer last-write-wins EXEMPTION — GPU bind-group write order). Neither is a CPU pending-index axis.
- **S3 half-res/fill-rate tiering: zero owners** in shader_perf (greps: half-res/quarter/reduced-resolution/lower-res).
- **S5 face-or-rule vs the LANDED owner of the pyramid BUILD:** `exact-pot-hiz-single-dispatch-lds-cascade` (Batch 501 slice 2) owns the conservative max-depth BUILD mechanics (exact mip0 footprint + LDS cascade). S5's axis is the CONSUMER-side placement (closest-depth, screen-aligned mips for screen traces vs farthest, power-of-two grid for culling — `depth_pyramid.rs` doc verbatim) — distinct; cite both directions; decided at authoring.
- **S8:** sine-hash / reversed-smoothstep / round() — zero owners. `unbounded-render-loop-guard` ALREADY OWNS the unbounded-loop class — corroboration, never a rule.
- **Temporal VALIDITY gates: zero owners** — the Batch-503 SmartImposter temporal family owns stochastic-averaging/coverage-spend axes, not history-validity gates.
- **S2 (async readback ring) + S6 (bounded tie-order extraction): PENDING DEDUP** — the session's grep output truncated before the fence/readback and extraction scopes completed; Plan 528 T1 re-runs both with narrow scopes (gpu_23 / gpu_60 / gpu_146 readback adjacency; entries_120 + extraction kin) and records the commands before either row lands.

## Ranked candidates (all UPSTREAM: present-by-construction)

| # | Pattern (rule id sketch) | Source | Grade | Notes |
|---|---|---|---|---|
| S1 | `per-instance-pending-index-replaces-reverse-scan` | worlds/landscape-engine/docs/performance-audit.md + main implementation | **B+ LEAD, BENCHABLE-shaped, PENDING FIXTURE GATE** | The movement table searched pending moves BACKWARDS every read → quadratic; repeated moves accumulated duplicate records sorted at frame end. Fix: per-instance pending index, direct lookup, replace-in-place (last-update-wins), previous-frame transforms preserved for motion vectors; upload ranges still merge. Their own measured table: 17.10→0.0394 ms @ 8,192 objects; 308.5→0.1608 ms @ 32,768; checksums identical. **The rule's claim rests on OUR validator's ns/iter + alloc numbers — the fixture must reproduce ALL THREE behaviors (backward search per read; last-update-wins replace-in-place; previous-frame preserved); a fixture that only demonstrates HashMap-beats-linear-scan DEMOTES S1 to a face in the same landing (that comparison is settled elsewhere).** |
| S2 | async GPU readback ring (rotate staging + fence + retrieve late) | glsl-studies prompt.md host table + worlds/dive timestamp ring + gallery fence-poll | **candidate, PENDING DEDUP** | "Avoid per-frame `finish`, blocking readback and repeated state queries. For capture, rotate pixel-pack buffers, fence transfers and retrieve completed data later." Adjudicate at authoring vs gpu_23 wait-before-first-read / gpu_60 deadline-poll / gpu_146 mapped-staging kin. |
| S3 | `pass-sharing-classified-by-invalidation` + fill-rate tiering with depth-aware reconstruction | glsl-studies prompt.md "Choose which work to share" + fill-rate row | **B−** | Classify each pass by what INVALIDATES its result before sharing across frames (production decisions: After Rain / New Earth shared density field / First Song quarter-res water column = 1/16 rays with reconstruction). Keep silhouettes/depth/critical refraction at output res; lower scattering/reflections/bloom with depth-aware reconstruction. Zero owners. |
| S4 | GPU-timer validity (poll late, discard disjoint, never CPU-wall-as-GPU) | glsl-studies prompt.md "Prove the result" §2 | **B−** | measurement-honesty class. mmorpg-render's own `bevy_canvas_gpu_timer.rs` carries an adjacent clause (non-increasing timestamps answer None) — cite both directions. |
| S5 | `depth-pyramid-per-query-class` (face-or-rule) | worlds/landscape-engine/crates/solstice-render/src/gi/depth_pyramid.rs | **B− face-or-rule** | One reduction cannot serve both query classes: culling wants FARTHEST on a power-of-two grid (conservative rejection); screen traces want NEAREST, screen-aligned (mip texel `pixel >> n` covers exactly the shifting pixels); sharing rejects visible geometry or misses hits. The BUILD is owned by the B501 rule; the consumer-side placement axis is the candidate. |
| S6 | bounded tie-order-preserving extraction (heapify + budget) | performance-audit.md streaming section | **candidate, PENDING DEDUP** | "Streaming sorted ALL requested pages even when a frame would fetch only a small number. A linear-time heap build and bounded extraction preserve the exact priority and page-ID tie ordering" — determinism-preserving ("identical camera paths yield identical request traces"). Adjudicate vs entries_120 + extraction kin at T1. |
| S7 | CSR contiguous dep/dependant lists | performance-audit.md layout section | **C+** | "Immutable dependency and dependant lists use contiguous offsets and entries, rather than a `Vec` header per page per direction" — ~32 B/page header saving on 64-bit (16 on wasm32), layout-class disclosure carried ("layout savings, not measured reductions in total application memory"). Adjacency/CSR greps zero owners. |
| S8 | checker numerics/portability annotations (1–2 max) | scripts/glsl_tools.py SHADER_RULES | **B−/C+** | sine-hash ban lead (`fract(sin(..))` / `43758.5453` — "pattern differs across GPUs and degrades at large inputs"; scannable regex; use hash12/22/33 class; value noise keeps its look when porting); reversed smoothstep edges (must increase). round() −0.0/.5 as a clause. WebGL1-isms DROP (the port-checker's own purpose). Unbounded-loop = corroboration of the landed owner. |
| S9 | lazy particle-pool retain-across-restart | vegetation-performance.md | **C+ face-or-rule** | Delay simulation-buffer allocation until first need, retain across restarts (27.58 MiB idle saving @ 262,144-particle capacity) — deferral axis vs bounded-batch-buffer-pool's pooling axis; decided at authoring. |
| D1 | WebGL1-ism port lints; auto-quality hold-down policy (loading-gated reports, never step up, DPI-aware last step); kelp LOD distance bands; streaming parent-first + install budget; ABBA benchmark methodology | frame-budgets.md + auto-quality.js + dive | **DROP/RECORD** | Port-lint (checker's purpose); policy design (RECORD — game adaptive-lane corroboration); LOD bands corroborated at home by the game body_lod hysteresis lane (positive instance, never a rule); streaming admission = face pool on entries_156 (`exact-capacity-admission-planner` / `camera-epoch-anti-ping-pong-pinning`); ABBA + medians + uncontended-GPU = independent arrival of the house bench_preflight / ab_timing laws (positive instances). |

## Yield estimate

4–6 rules + 3–5 faces after ~50% coordinator falsification (S1 near-certain behind its fixture gate; S3/S4/S8 strong; S5/S7/S9 gate at authoring; S2/S6 pending dedup).

## Lane mapping (the owner-named lanes, honest verdicts)

- **fframes: REAL.** `fframes::Shader` runs SkSL/Shadertoy GLSL on the Skia backend (riir-ai fframes-video skill §Shaders, verified this session) — the procedure axis + S3/S8 fire there. A pointer line lands in that skill as a separate riir-ai commit (hash recorded in the queue row after push).
- **riir-reframe / the Ideogram plan-010 lane: ZERO — honest.** reframe-wgpu carries NN compute kernels (seedvr2/vsr/depth/scene_nn*.wgsl); the Ideogram port is a model port. Forcing a procedural-render mapping here would be fake coverage.
- **riir-shader: REAL consumer.** WGSL post/bloom/effects shaders — S3 (pass order, depth-aware reconstruction), S8 numerics fire there.
- **mmorpg-render/mmorpg-remake: LANE INTEL HIGH — the named future arm.** `bevy_canvas_gpu_timer.rs` exists (frame bracket markers, UNSEEN-never-pass, promote-only install, wasm never arms) but NO adaptive controller consumes it — the window-pressure observer is RSS/body_pool-based on the mmorpg-remake side. The dive's timestamp-band controller (async 6-slot ring, skip-when-busy, 9.8–13.6 ms band → pixel multiplier `11.7/GPUms` clamped 0.5–1.7, demote ladder pixels→draw-distance→pixels) is the candidate shape for a future arm of that timer lane. Per the verdict gate: recorded here as the named future arm — NO new issue opened unless that lane asks.
- **League: NONE** (no inference surface).

## Procedure axis — YES (the founding second instance after Astra)

The source IS an agent skill (`shader-art-coding`, installable via `npx skills add gokayfem/shader-skills`) with a tested checker + eval harness. Stacking law applied:
- **Trigger:** "author/debug/port/check a procedural GLSL fragment shader" is claimed by NO standing skill. The two nearest BY TRIGGER TEXT: `fframes-video` (riir-ai — the video lane; its §Shaders hosts the fframes::Shader surface but does not claim shader AUTHORING) and `optimize-game` (katgpt-rs — the render-stack perf harness; budget questions, not authoring).
- **Output:** ONE new compact fleet skill `shader-art` at katgpt-rs/.agents/skills/ (transcribed procedure + checker gate + proof workflow; trigger LIMITED to GLSL/SkSL fragment authoring + checking; WGSL framed as conceptual carry-over only — the checker regexes are GLSL; description one line, colon-free; YAML-safe_load checked) + the pointer line in riir-ai fframes-video §Shaders as a separate commit.
- **Leakage ordering:** n/a (no benchmark-tuning protocol in the source procedure; the proof workflow already demands frozen baselines + A/B alternation — transcribed as-is).

## Queue slot

Nominal **Batch 532** (Batch 531 closed; numbering re-derived at claim — the push the arbiter). **riir-refine Plan 528** staged plan-first UNCLAIMED (both highwaters 527→528 this commit; dual_allocation gate run at allocation). Mining scope: `frame-budgets.md` + `worlds/landscape-engine/docs/*` + `glsl_tools.py` + glsl-studies prompt.md host table + the two worlds' implementations — the 275-function library and the ~1,300 studies are application surface (positive-instance pool only).

## Verdict gate

Session `d13676fe-d47d-4c6e-b4f6-0f455398cf24`: **r1 AGREE** (six riders folded: S1 false-friends named; S1 fixture gate with the demote-to-face clause; new-skill routing with the riir-ai pointer as a separate commit; S2/S6 ranked pending-dedup; no new game issue; S8 capped at 1–2 annotations) + **final_round AGREE r2** (recording checks: YAML safe_load; repo-qualified citations; highwater bumps in the same commit; stage-by-name; teardown with df).

NOTHING INVENTED — every quote read at the pinned clones this session; the delta claim API-verified.

Session: zed@m3, epoch 1797310968
