# `shader_perf` — the WGSL render-pipeline domain (Plan 134 / Proposal 014)

> Seventh retrieval `HealDomain`. Scope: **`@vertex`/`@fragment` WGSL source
> patterns with bounded fix-spaces** — loop boundedness (the TDR class),
> texture-sample budgets, branch-vs-sample divergence, stage traffic,
> derivative safety. `@compute` entry points stay `kernel_opt` territory
> (the routing split is the entry-point attribute set — mechanical).
> Enabled by default since 2026-11-07. Use `shader_verify` for in-process WGSL validation.

Batch 649 (Plan 650 / Research 653 — the ravine split batch's shader half) brings the corpus to 34 rules: `two-phase-wrapped-advection` (SampleBudget — the drifting-pattern two-phase crossfade: phases half a period apart via fract(t)−0.5 / fract(t+0.5)−0.5, mixed by abs(a)·2, each phase's wrap falls where its weight is zero, the coordinate offset stays bounded forever; the +0.5 half-offset rides AFTER scaling; the media-boundary clamp face folded on this rule — windUVW clamps y into the sampling medium's half-space BEFORE the interpolation kernel, 'Do not leak surface agitation into a dry bank' verbatim) + `analytic-cubic-bspline-two-linear-taps` (SampleBudget — the identity: per-axis a/s and d/(1−s) tap offsets (s = a + B₁(u)) + the s-blend reproduce the uniform cubic B-spline EXACTLY from 4 linear taps, 16 → 4; fixture-pinned max|Δ| ≤ 1e-14, Catmull-Rom diverges 0.92; LINEAR sampling + clamp + blend-order clauses; the in-source reason — slope continuity, the glitter path — carried; composes gpu_208's neptune P2G B-spline face, the read-side twin). Source procedural-webgpu-vegitation @ `0aa45e9d`, MIT. Fixtures b649_shader 5/5 standalone debug AND -O — the preflight caught the offset-regime claim (a/s ≤ 1/5, not ¼) en route.

Batch 558 (Plan 572 / Research 578 — the coldwave engine transcription) brings the corpus to 28 rules: `discard-variant-mip-flicker-split-by-mask-and-samples` (SampleBudget, the B LEAD — the mask/coverage/discard module split: unmasked parts draw by a never-discard module, 4-sample masked parts by alpha-to-coverage which discards nothing, the discard variant ONLY for a 1-sample masked part, built at first-masked-mesh warm-list time never mid-frame; the Apple-GPU mip-flicker mechanism the source's own hardware observation, grade B honest — the fixture models the split DECISION only) + `workgroup-uniform-load-broadcasts-barrier-reach-bound` (LoopBoundedness — a compute loop bound read from storage per-lane breaks barrier reach when views disagree; the `workgroupUniformLoad` broadcast makes every lane's trip count equal, 'so browsers can prove every lane reaches every scan barrier' verbatim) + the count-neutral FACE on `branch-divergent-sample-select` (the uniformity-ENFORCEMENT instance — where the dialect enforces uniformity analysis the one-arm sample is a legality axis, 'a sample under a branch that differs between pixels is not allowed' + the occlusion.wgsl fwidth/dpdx second site; the owner's decision frame stands where enforcement is absent). Source Coldwave-Engine/coldwave @ `3b7ef0aeff2dcfa2c81be47e9258709f6439642f`, Coldwave License transcription-only. The mmorpg-render ambient-sprite discard+mipmapped-atlas hazard recorded as lane intel in the research note, NOT filed. Fixtures b558 f558_r1_split + f558_r3_uniform + f558_r6_face standalone debug AND -O.

Batch 550 brings the corpus to 26 rules. The pass-sharing rule groups passes by their invalidation inputs. Two advisory diagnostics recognize the literal sine hash with scale 43758.5453 and equal or reversed literal smoothstep edges. Dynamic thresholds require human review. Neither diagnostic rewrites a shader.

## Why this domain (the measured empty field)

Source-level WGSL perf analysis does not exist to adopt: tint/naga validate
semantics and stop; spirv-opt fixes at the IR where the author never sees
it; frame profilers measure after the fact. The measured workspace surface
(2026-09-16): 190 tracked `.wgsl` in riir-shader (131 fragment · 46 vertex
· 27 compute, 0 file-level mixed), 124 in riir-ai — all `@compute`.

## The scanner (third no-`syn` line scanner after docker and dist)

`src/domains/shader_perf/scanner.rs` — block-aware, zero deps (no `syn`, no
`regex`). Stage attributes open render-fn blocks; loop/branch blocks carry
`has_sample`/`has_exit`/`fetch_count` flags decided at CLOSE time on the
whole block. Comment-stripped + string-masked lines only — a `// @fragment`
doc mention is not a stage.

## Rules at landing (8; the honest ledger)

| rule | family | class |
|---|---|---|
| `unbounded-render-loop-guard` | LoopBoundedness | **bounded** (guard-insertion proposer, `FIXABLE_SHADER`) |
| `loop-carried-sample-to-explicit-lod` | SampleBudget | two-regime — suggest-only v1 (explicit LOD only where reconstructible) |
| `branch-divergent-sample-select` | BranchCoherence | decision rule — suggest-only FOREVER (the DL3059 refusal) |
| `const-fold-loop-bound` | LoopBoundedness | suggest-lean (permutation-cost decision) |
| `fragment-sample-budget-annotation` | SampleBudget | Class B — fires at ≥ 10 fetches (measured port max 9: three-tsl/surface; the first calibration at ≥ 5 fired on 4 clean ports and the negative control demoted it) |
| `vertex-stage-texture-fetch-annotation` | StageTraffic | Class B |
| `derivative-in-nonuniform-flow` | DerivativeSafety | Class B (naga's uniformity analysis owns the hard errors) |
| `invariant-recompute-to-varying` | StageTraffic | corpus-only — not line-expressible v1 (needs vertex-output dataflow) |

**Close-condition ledger (honest):** 1 bounded rule landed vs the ≥ 6 bar —
recorded as a **sec-style marginal landing**: opt-in, doc-noted, the rules
NOT folded into kernel_opt (they are render-stage vocabulary; folding them
across the routing split would be the wrong consolidation). The domain
serves `--suggest` citations + the loop-guard fix; promotion waits on the
shader-toy editor consumer.

**Dedup ledger (T1.1):** `uniform-struct-tail-pad` → citation of
kernel_opt's `pad-uniform-pod` family (not re-shipped);
`render-adjacent-compute-workgroup-size` → kernel_opt's
`row-dot-split-inner-axis-block-reduce` already fires on
`@workgroup_size(1…)` (not re-shipped).

## The oracle ladder

| Tier | Check | Gate |
|---|---|---|
| 0 | text round-trip invariants — brace balance + `@stage` entry-point multiset + `@group/@binding` multiset byte-identical | always (plain `shader_perf`) |
| 1 | `naga` parse+validate in-process (`shader_verify` → `dep:naga`; already in the lock via the riir-gpu arm — zero new packages) | `--fix --verify`-shaped checks; degrades to Tier 0 with ONE line (the Issue 018 oracle-split) |
| 2 | capture-fidelity (byte-identical pre/post at pinned frame+seed) | the CONSUMER repo's harness (riir-shader / the editor gate) — never a riir-refine dep |

The naga-vs-Tint divergence (`ptr<workgroup>` params: Tint-legal,
naga-rejected — riir-shader Plan 001) is recorded in the domain: naga
rejections on browser-legal shapes degrade to Tier 0 + the browser smoke is
final truth.

## The frame-time budget tier (T2.1, 2026-09-17)

The measurement VERDICT half of the domain: **the rules are ours, the
sidecars are riir-shader's** (issue 018 there — commits `34ff053` +
`a92000a`): every automated capture (single / sweep / burst) writes a
`<capture>.frames.json` sidecar beside the PNG — schema
`riir_shader_frame_time_v1` (effect, capture path, warmup config,
`frame_budget_ms` echo, n/mean/p50/p90/min/max/fps + the per-frame sample
ring, bounded 8192 frames, reset on effect switch).

`cargo refine --frame-time-report [PATHS…]` consumes them:

- **Budget report**: per-effect p50/p90/mean vs the carried budget
  (`--frame-budget <MS>` overrides), `OK`/`OVER` per row, and the fix
  hint — the over-budget effects are exactly where `--domain shader_perf`
  (the sample-budget / loop-boundedness corpus) should run next. The tier
  PRIORITIZES the source-scan rules; it does not replace them.
- **A/B diff** (`--vs <PATH>`): pairs pre/post by effect slug, verdicts at
  `--frame-delta-pct` (default ±5% on p50 → IMPROVED/REGRESSED/FLAT). Two
  evidence guards are load-bearing: **warmup parity** (a pair captured
  under different warmup configs is not evidence) and **pairing
  uniqueness** (several sidecars per effect on a side — the burst class —
  refuses; the tool never invents pairings).

The module (`src/frame_time_report.rs`, domain handle
`domains::shader_perf::frame_time` under the feature) is deliberately
UNGATED — the corpus_coverage/horizon_report law: pure over its inputs,
no domain machinery, lib-tested at default features. Refusal law: exit 1
on an empty scan, any unparsable sidecar, or (A/B) any mismatch with zero
usable pairs — an incomplete measurement REDs, never prints a flattering
partial as a pass. Noise discipline is documented, not mechanized: one run
is one run — confirm IMPROVED/REGRESSED with a second sweep pair before
acting on it.

Gates: 11 lib fixtures + 8 process-boundary CLI contracts
(`tests/frame_time_report_cli.rs`); live validation = the 29-effect
riir-shader sweep (29/29 parse, 9.3 ms wall) + self-A/B FLAT exit 0 +
warmup-mismatch / empty-dir exit 1 (`.benchmarks/094`). The walker matches
the FULL `.frames.json` filename suffix, not `Path::extension()` (which
returns `json` — the empty-sweep bug the CLI test caught live before any
consumer ran).

## Gates

- `tests/shader_perf_gates.rs` — fixture firing (buggy→fixed pairs),
  **the negative control: ZERO findings over the 190-file vgpu port corpus**
  (SKIP-loud when the sibling is absent; ≥ 100 render-stage population
  floor), determinism, the refusal table, proposer idempotence + Tier-0
  cleanliness, G2 latency (< 1 ms/file, release-gated).
- The router floors: `shader_perf` is opt-in — all default-state floors
  unchanged; shader-on states inherit their twins' floors until a standing
  lane carries the feature (re-measure + re-pin then, per the Issue 020
  contract).

## Batch 450 (2026-12-03) — the glsl-studies distill slice

Nine rules now. `Numerics` family added with `pow-square-undefined-negative-base`
(Batch 450 R1 — the glsl-studies distill, Plan 437 / Research 470): WGSL leaves
`pow(x, y)` indeterminate for `x < 0`, and the exact square is the one defined
one-fmul rewrite. The scanner shape is the square-exponent class only (literal-2
exponent, unguarded balanced on-line base) — guarded, vec-exponent, and
non-square shapes stay silent, and Rust host `.pow(` never matches. The lane
also reaches WGSL embedded in `.rs` sources (raw-string shaders — the
mmorpg-render canvas class) under the same `has_render` gate, LINE RULES ONLY:
the block rules key on bare `loop`/`while` lines host Rust also carries. The
negative control adjudicated eight port-corpus lines (five REAL/MARGINAL NaN
class + three safe-by-construction); `vfx-tornado/tornado.wgsl`'s
twistedCylinder catch is a helper-only file the render-stage gate does not
walk — recorded in Plan 437 for the riir-shader lane.

## Batch 450 remainder (2026-12-03) — R2–R8, the `Raymarch` family

Fifteen rules now. Six joined from the same distill (Plan 437 / Research 470,
gokayfem/glsl-studies @ eedc89ba, quotes re-verified at the tree):
`fragment-local-array-spill-top-k-recompute` (R2 — the 2.01x scratch-spill
class; 15_fracture's rolling top-3 insert is the fixed shape),
`exact-lower-bound-prune-includes-blend-radius` (R3 — the smooth-min bound
must include k and never fold the runner-up into the primary exit; the
source's maxDiff = 219 artifact is the anti-regime),
`squared-distance-compare-sign-guard` (R4 — squaring flips the predicate for
`thr <= 0`; the sign guard is the fix), `volume-march-analytical-span-bound`
(R5 — one dot-triple bounds the march; the empty-span skip is the companion
clause), `distance-only-query-split-from-attribute-path` (R6 — the measured
1.17x on 01_feather), and `sdf-numeric-step-and-normal-scaling` (R8 — the
eps^2 underflow + the minStep ring pair). The `Raymarch` family carries
R2/R3/R5/R6/R8 (R4 stays `Numerics` — the predicate flip is semantics).
R7 is a count-neutral FACE (the p-invariant cache is the loop-invariant
axis — adjacent to `const-fold-loop-bound` +
`invariant-recompute-to-varying`). Scanner shapes: R2 per-fn aggregate
(>= 16 local array elements at fragment close), R4 per-line (the
RHS-squared-token compare, sign-guard tokens silent), R5/R6 fn aggregates
(in-loop density/attribute calls, the span precheck's absence), R8a
per-line (the double-eps offset). R3's scanner predicate is DEFERRED (the
blend-radius tightening is not line-shaped — the corpus + fixture are
authoritative). Negative control: two adjudications on
adaptive-quality-field.wgsl (the volume-march REAL-and-declined for the
demo lane + its palette fold cheap); R2/R3's predicted may-fire measured
don't over the 236-file port corpus.

## Batch 501 slice 2 (2026-12-12) — the webgpu-virtual-mesh shader half

Nineteen rules now. Four joined from the webgpu-virtual-mesh distill (Plan
479 / Research 507, ericflo/webgpu-virtual-mesh @ 563e2b04, quotes
byte-verified at the pin): `tile-list-deferred-resolve` (StageTraffic — the
classify-compute appends packed 8x8 tiles per asset with instanceCount
counted inside the indirect args, the material pass draws only touched tiles
as instanced quads, the fragment discards on vis-pixel mismatch; the source
header's 16x16 vs the code's 8x8 drift recorded),
`analytic-homogeneous-barycentric-resolve` (Numerics — the fragment-stage
vis-buffer reconstruction via homogeneous analytic barycentrics, exact in
ONE division, the db.x+db.y+db.z==0 identity cutting a third of the
derivative FMAs, model transforms once per pixel after the mix; the reader
CORRECTED the routing premise — the pass is @fragment, which strengthens the
rule), `exact-pot-hiz-single-dispatch-lds-cascade` (StageTraffic — mip 0
max-reduces the exact PoT footprint, mips 1-4 in ONE dispatch via LDS with
3 barriers, 60% fewer barriers, the exactness clause load-bearing),
`uniform-scale-similarity-distance-fast-path` (Numerics — the
similarity-transform identity ||M·p−E|| == sc·||p−M⁻¹·E|| gives
distances with 0 mat4x4 muls when scale is uniform, reflections exact).
Plus one count-neutral FACE on invariant-recompute-to-varying (the
march-loop pre-bake pole — volumetric_light.wgsl:69 pre-bakes ortho shadow
UV + depth step once outside the 28-step march) and one recorded-not-graded
annotation (the workgroup-uniform SGPR scalarization — vis_tri_cull.wgsl:144-145
— backend-verification-gated, no rule). Pipeline-shape rules ship corpus-only,
no scanner patterns (the B450 R3 deferred-shape precedent).

## Batch 503 slice 1 (2026-12-13) — the SmartImposter impostor family

Twenty-three rules now. Four joined from the SmartImposter distill (Plan 481 /
Research 509, SamG-Coder/SmartImposter-WebGPU @ a7097fd79, quotes byte-verified
at the pin; slice 1 = the shader_perf half — kernel_opt/rust_perf follow as
slice 2): `march-coverage-once-per-crossing` (SampleBudget — the coverage
read spent once per crossing at the binary-refined hit against ONE per-pixel
threshold drawn per frame; per-step testing biases to max-along-path AND
costs a fetch/step; m16 the measured REJECTED deterministic arm),
`march-slab-clamp-step-range` (Raymarch — the march's loop indices clamp to
the ray∩sub-box slab (±1 margin for filtered reads), the
ray-parallel-outside case refuses in one comparison; composes the
volume-march-analytical-span-bound owner; m17 counters: steps −21-24%,
reads −15-17%, hits identical), `march-handover-shared-random-channel`
(BranchCoherence — both LOD passes flip representation on the SAME
per-pixel random channel so exactly one answers per pixel; h06 the measured
band LOSES under temporal accumulation), and
`march-stochastic-view-pick-not-blend` (SampleBudget — the N nearest atlas
frames picked stochastically via w⁴-sharpened weights with temporal
accumulation as the blender, never blended in one frame; blending N
misaligned parallax views ghosts and pays N fetches).
Plus one count-neutral FACE on loop-carried-sample-to-explicit-lod (the
pinned-march-mip twin — the consistency + once-derivation axis beside the
owner's derivative-safety axis; the mixed-mip corruption mechanism is
INFERRED-unmeasured — the source's only level experiment says the pin's
rounding is not picture-bearing, so the discipline lands as decision
content). VERDICT RECORD: the SP3 standalone-rule promotion was REFUSED at
verdict r1 (session 8e237a23) — the plan's T1 conditional was met by
inference alone, the write-down law holds, SP3 ships as the face only; the
first landing's fifth rule (`march-single-mip-field-consistency`) was
removed in the same follow-up commit. All suggestion-only
NotBenchable-by-domain (the dial9/Batch-136 annotation class);
march-architecture rules ship corpus-only, no scanner patterns (the B501s2
R12 precedent). Fixtures: `fixtures/b503_perf_fixtures.rs` (7 arms,
standalone debug AND -O — the CPU twins of each law's decision,
deterministic counters, never wall-clock).

