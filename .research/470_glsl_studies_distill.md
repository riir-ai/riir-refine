# Research 470 — glsl-studies distill (gokayfem/glsl-studies → shader_perf)

**Status:** DISTILLED — pending owner decision

## Source

- URL: https://github.com/gokayfem/glsl-studies
- PIN: `eedc89ba80088e3037cd4b8c739bc658a9e850db` (shallow clone `.raw/glsl-studies`, tip commit-dated 2026-11-30T16:13:52+03:00)
- License: **MIT** (project shader source + docs + previews) + in-repo `THIRD_PARTY_NOTICES.md` for adapted helpers (David Hoskins hash family MIT; Inigo Quilez techniques — voronoi edges / smin / distfunctions — cited in `credit.md` with per-file rows). Transcription GO; outbound-PR lane empty by construction (every candidate is their own landed decision — the optimization pass commit `b0dd0b47` is cited in `credit.md`; UPSTREAM: present-by-construction, the P113 check trivially satisfied in-tree).
- Clone REMOVED at the verdict commit.

## What the source is

454 procedural graphics studies for **GLSL ES 3.00 / WebGL2** (479 `.glsl` files) across 34 collections (sculpt, materials, volumes, thermal, terrain, fibres, fur, vfx_*…). Structure: `lib/00_common.glsl` shared layers per collection + standalone fragment-shader studies + rendered JPG previews per study + per-50-study review sheets. Zero TODO/FIXME density (grep 0). Zero `.rs` — irrelevant per the transcription law.

**The load-bearing find is `prompt.md`** — "GLSL Procedural Shader Optimization Prompt & Learnings": every rule claims a measured A/B benchmark (Apple M4 ANGLE; SwiftShader headless for the standalone tier), with a reverts-and-bugs pitfalls section and a verification workflow (uncontended GPU, warm-up + 3-rep medians, diagnostics parity `nonFiniteDist/exhaustedNear/exhaustedHole/overshoot/nonFiniteShade`, bit-exact-or-sub-pixel targets). This is measured-decision-content of exactly the class the corpus mines — the repo carries its own optimization campaign with magnitudes (2.01×, 1.23×, 1.06–1.37×, 1.17×).

**Provenance caveats:** LLM-assisted authorship disclosed (`prompt.md` is itself an agent-optimization prompt; review sheets per 50 studies). All numbers self-reported on Apple M4 ANGLE + SwiftShader — provenance, never bars (shader_perf has no bench validator; the annotation class applies anyway). ⚠ `prompt.md` is **vintaged** — it says "39 active studies" vs 454 today; each quote re-verified at the tree: the big ones verified this session (below); the transmittance `< 0.02` literal was NOT found at the tip (the verified in-source form is the stronger empty-span skip, §R5) — per-row re-verification at the batch's T0 binds.

## Domain routing

**shader_perf** (WGSL render-pipeline). The tempting WRONG domain: kernel_opt (@compute + host-orchestration) — these are @fragment raymarch/material studies. GLSL ES 3.00 → WGSL transcription; fixtures ORIGINAL WGSL. `shader_perf` stands at **8 rules** (re-derived live this session from `corpus.rs` — families SampleBudget/LoopBoundedness/StageTraffic/BranchCoherence/DerivativeSafety, unchanged since Plan 134 2026-09-16) — the corpus's thinnest GPU-adjacent domain against a whole-fleet render surface (mmorpg-render's canvas WGSL, riir-shader gamefx). **Product-coverage YES: this source is shader_perf's first large external seed; new ShaderFamily variants (numerics/precision; raymarch/SDF) are part of the batch, not a blocker (enum extension, same-commit).**

## Dedup evidence (live greps this session, 3+ vocabularies)

- **register spill / local array**: kernel_opt owns the accumulator/unroll axes (`partial-unroll-bounds-register-spill-cliff` entries_gpu_75, `spill-fragility-law-accumulator-regcap-cliff`) — in-rule cite BOTH directions; the fragment local-array-indexing axis is unowned.
- **volumetric / transmittance / Beer / volume march**: ZERO owners in kernel_opt + rust_perf + shader_perf. Clean.
- **squared-distance / `dot(v,v)` compare**: zero real owners (one substring false positive ruled out).
- **raymarch / SDF / smin**: zero owners in shader_perf; kernel_opt hits are compute bounding families — render-side SDF pruning unowned.
- **pow**: rust_perf owns the perf half (entries_03 pow→mul class) — the NaN-correctness axis is distinct and MANDATORY in-rule adjudication both directions.
- **const-fold / invariant hoist**: `const-fold-loop-bound` + `invariant-recompute-to-varying` own the hoisting territory — R7 (p-invariant cache) grades face-or-rule against them.

## Ranked candidates (all quotes verified at the pin this session)

| # | Pattern (WGSL rule id sketch) | Source | Grade | Notes |
|---|---|---|---|---|
| R1 | `pow-negative-undefined-nan-guard` | prompt.md §5.H.1 + guarded call sites (`fibres/lib/07_carbon_fibre_tow.glsl:434` `pow(max(dot(N,H),0.0),28.0)`) | **B+ LEAD** | GLSL ES 3.00 AND WGSL both leave `pow(x,y)` undefined for x<0 — NaN rings on SwiftShader/WebGL2 AND in our wgpu lane. Fix: `x*x` for squares, `pow(max(x,1e-6),y)`. Textually scannable (`pow(` without a `max(`/`abs(` guard prefix — annotated-only if the FP-check is weak). In-rule adjudication vs rust_perf's pow→mul: correctness axis vs perf axis. |
| R2 | `fragment-local-array-spill-top-k-recompute` | prompt.md §2.A + `sculpt/lib/15_fracture.glsl:199` VERBATIM ("Gather the 3 candidates per level … without storing all 81 sites in local arrays" + the rolling top-3 insert at :236–245) | **B+ co-lead** | Large dynamically-indexed local array in a fragment entry → scratch spill dwarfs ALU (2.01× their box). Fix = top-K rolling candidates + recompute sites on the fly. kernel_opt spill kin cited in-rule (accumulator-pressure axes vs array-indexing axis). |
| R3 | `exact-lower-bound-prune-includes-blend-radius` | prompt.md §2.B + §3.2/§3.6 + `sculpt/lib/00_common.glsl` + `materials/lib/00_common.glsl` voronoi2/voronoi3 (inner shell first, `thr = rmr + 2.*me` tightening, `t2 = thr*thr`) | **B+** | Two-regime: exact bound available vs heuristic. Regime clauses ARE the decision content: bound must be mathematically exact; must include the smooth-min blend radius k (never tighter — their crease artifact); MUST NOT break runner-up distance tracking (their measured `maxDiff = 219` artifact). Provenance: IQ voronoi-edges construction + their measured prune. |
| R4 | `squared-distance-compare-sign-guard` | prompt.md §2.F + §3.5 (the sign trap) | **B** | `length(v) > thr` → `dot(v,v) > thr*thr` ONLY under `thr > 0.`; the buggy arm is the UNGUARDED rewrite (squaring flips the predicate and culls valid geometry). Zero owners. |
| R5 | `volume-march-analytical-span-bound` | `volumes/lib/00_common.glsl:43–51` `volumeSpan` (ray-sphere span, `h <= 0.` → inverted/empty span skips the loop) + §5.G.1 | **B−** | Analytical tNear/tFar before any volumetric march; empty span skips the loop entirely (stronger than the doc's `< 0.02` transmittance break — the break form carries the vintage caveat, land the span-bound as the rule and carry the early-exit as its companion clause). Zero owners. |
| R6 | `distance-only-query-split-from-attribute-path` | prompt.md §2.C (1.17× on `01_feather`) | **B−** | SDF recomputes tangent/atan/attribute math every march step; fix = distance-only variant + need-flag, attributes only on the winning hit / shading call. Decision content (annotation class). |
| R7 | `p-invariant-fragment-cache-keyed` | prompt.md §2.D | **C+ face-or-rule** | Adjacent to `const-fold-loop-bound` + `invariant-recompute-to-varying`; the hash-keyed fragment-global cache is a different axis (loop-carried vs loop-invariant) — face-or-rule decided at the batch's T1. |
| R8 | SDF numerics annotation cluster (tetrahedral-normal double-scale eps² underflow §5.H.2; `minStep > hitThreshold` contour slicing §5.H.3; soft-shadow zebra on non-unit SDFs §5.H.4) | prompt.md §5.H | **B−/C+ tier** | 1–2 annotation rules max (likely one combined `sdf-numeric-step-and-normal-scaling` + one shadow-quality annotation); the rest faces. |
| D1 | seamless-loop `fract(uTime/T)` convention; exposure/dark-floor calibration; dithering halftone anti-pattern | prompt.md §5 | DROP | App/art-direction conventions, no bounded fix-space. |
| D2 | §4 measurement workflow (uncontended GPU, warm-up medians, parity targets) | prompt.md §4 | RECORD, never land | Independent arrival of the house laws: uncontended GPU = the Bench-649 GPU-exclusivity discipline; warm-up+medians = bench_preflight; diagnostics parity = the G5/G1 shape. Positive instances. |
| D3 | Hoskins hash / IQ primitives as code | credit.md | DROP | Third-party code, not rules; cite as provenance only. |

## Yield estimate

8 staged + 3 drops + 1 record → **3–5 rules + 2–3 faces after ~50% falsification** (R1/R2/R3 near-certain; R4/R5 strong; R6/R8 gate at authoring; R7 face-or-rule).

## Lane mapping

League: NONE (no inference surface). GAME LANE (home firing, the domain's standing purpose): shader_perf findings fire on mmorpg-render's canvas WGSL (grass/fog/snow/rain/ice shaders) + riir-shader gamefx — no open issue moves; the corpus exists to fire at home. Product-coverage: shader_perf 8→~13 target; new families Numerics + Raymarch.

## Queue slot

Nominal **Batch 450** window; **Plan 437** (filed same unit, plan-first). Mining scope: `prompt.md` + the `lib/00_common.glsl` layers (sculpt, materials, volumes, thermal) — the 454 standalone studies are application surface (positive-instance pool only, not a rule source). UNREAD residue for the plan's T0b: fur/fibre/terrain collection READMEs, review sheets, the remaining lib bodies (terrain/lib, thermal/lib beyond spot checks).

NOTHING INVENTED — every quote read at the pinned clone this session; every corpus claim a live grep this session.

Session: zed-m3-glslstudies-distill, epoch 1796330000
