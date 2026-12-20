# 578 — Coldwave-Engine/coldwave: game-engine distill verdict

**Status:** LANDED — Batch 558 (2026-12-19, zed-57652081@amo; the landing hash cites the plan's close commit). Yield: SEVEN rules + ONE count-neutral face — shader_perf R1 `discard-variant-mip-flicker-split-by-mask-and-samples` (the B LEAD) + R3 `workgroup-uniform-load-broadcasts-barrier-reach-bound` + the R6 uniformity-enforcement FACE on `branch-divergent-sample-select`; rust_perf R2 `replay-checksum-canonicalizes-nan-bits` + R5 `both-quartiles-agree-paired-verdict` (`entries_191`); kernel_opt R4 `gpu-compaction-preserves-order-prefix-scan-not-atomic-append` (`entries_gpu_218`, MemoryAccess; the face-or-rule gate resolved RULE, the three-owner adjudication in-rule); sec R7a `flat-number-ffi-surface` + R7b `opaque-provenance-ffi-tile` (`entries_18`, both Ffi). T0 re-clone HEAD == pin EXACT 2026-12-19; every load-bearing quote verified at the pin by the reader sheet + lane spot-checks (five drifts found, all minor: the shaders' real path is `crates/frost_gfx/src/{effects,shaders}/`, R1's quote continues past the note's truncation, R7's tile TYPE lives in `recast.rs:62-64` not ffi.rs — corrections carried into the rules). Fixtures b558: 9 arms standalone-compiled AND executed at debug AND -O, zero warnings (one authoring defect caught pre-entry: the R4 order-comparison pushed slots where the claim reads instance-order). R6 landed as the face on the REAL owner (`branch-divergent-sample-select`, BranchCoherence — the branch arm was already owned there; the originally proposed host `loop-carried-sample-to-explicit-lod` was wrong at adjudication). Counts: kernel 1266 / perf 720 / sec 175 / shader 28 (the +1 kernel and +1 perf PIN-DRIFT ABSORPTION: B557's `entries_gpu_217`/`entries_190` landed with the corpus but never reached the manifest, the category slice, or the census lists — THREE census misses absorbed + disclosed this landing, plus the B557 embedded-pair G1-cascade defect (the unmasked `(m >> 2)` in the lut3 exhaustive test) repaired so the standing `--full --emit-status` runs 364 green / 0 FAIL). EN-RANGE REPAIR: entries_gpu_217 joined `expected_corpus_files`/`per_file_entries` beside 218; entries_gpu_218 joined AT LANDING (the discipline holding). T7's mmorpg-render hazard census (recorded here, NOT filed per the plan): mmorpg-render ships ZERO standalone .wgsl files — its shaders are inline WGSL in the canvas sources (the embedded-.rs lane) — and the census found ONE LIVE INSTANCE of the R1 hazard class: the ink-mask cutout fragment (bevy_canvas.rs:507-510) samples `ink_sheet` with implicit-LOD `textureSample` and discards below the run cutoff IN THE SAME MODULE, and the canvas builds FULL mip chains for its sheets (bevy_canvas.rs:1609-1616, `GROUND_ANISOTROPY` 16 for the ground half — the ink sheets' mip participation needs the per-texture confirmation; the ground is the documented mip consumer). The concrete mitigation menu if leaf-scale flicker is observed on Apple GPUs: the R1 split (a never-discard ink module for maskless runs), lod-0 sampling in the ink fragment, or alpha-to-coverage at 4 samples. riir-shader's discard+sample overlap (post-dof-basic/present.wgsl) is a FALSE POSITIVE for this class: its taps are explicit `textureSampleLevel(..., 0.0)` (the file's own folding-law comment) — no derivative selection, no flicker axis. The record stands as the watch row; the optimize-game or mmorpg-render lane files it when it runs.

**Status at distill (pre-landing):** DISTILLED — pending owner decision

Source: https://github.com/Coldwave-Engine/coldwave · PIN `3b7ef0aeff2dcfa2c81be47e9258709f6439642f`
(tip 2026-12-18T11:06+01:00, v0.5.0 first public release) · inspected 2026-12-19 (zed@m3, shallow
clone `riir-refine/.raw/coldwave`, REMOVED at the recording commit) · verdict-gate session
`0340ea0f-d064-4d7f-a3fe-cfb9c916e12e` (r1 REVISE → r2 AGREE; the r1 corrections: two-commit
recording order, R2's dedup must name the ane NaN-payload rule as neighbor, R1 graded B, two
source-path fixes — all folded). Queue slot: the next mixed shader_perf + rust_perf + sec batch
window; plan-first via `.plans/572_coldwave_engine_transcription_batch.md` (UNCLAIMED).

## Verdict

**YES B− corpus** (mixed transcription batch) · **lane-intel MEDIUM** (mmorpg-render hazard check;
no scored league row moves) · **product-coverage MODEST** (shader_perf's game-engine family second
source after glsl-studies Batch 450) · **procedure YES** (the engine-held-verdict propose/try lane,
folded into the fleet's `optimize-game` skill).

## Provenance chain

- Coldwave License = Apache-2.0 text PLUS one added condition: the engine may not be sold or
  otherwise commercialised "as a Game Engine Product"; free for any game, commercial included.
  → Transcription-only GO: patterns + decision content, ORIGINAL Rust/WGSL fixtures, no source
  pasted. Outbound-PR lane empty by construction — every candidate below is the source's own
  landed decision (P113: all PRESENT at the pin), never a PR lead.
- First visit (no prior coldwave row in `.distill/001`). Single public release (v0.5.0, ~Dec 2026);
  young + fast-moving — re-clone + re-pin + byte-verify every quote at the batch lane's T0.

## Source shape

A from-scratch 2D/3D game engine ("frost"): 16 crates (~371k lines Rust + 71 WGSL + C#-header
surface + Box2D/Jolt/Recast C/C++ shims). One protocol serves editor/CLI/MCP equally. 60 Hz
fixed-step simulation; every step carries an FNV-1a world checksum; `frost test` replays recorded
runs and requires identical checksums and screenshots. `budgets.toml` is enforced live by
`scripts/verify` (no hosted CI). Build profiles are measured in comments (dev opt-1 own crates /
opt-3 deps + audio, opt-level 0 vs 1 vs 2 numbers dated in-tree) — the build-hygiene skill's law
arrived at independently (positive instance, recorded never landed).

## Ranked candidates (all decision content; grades after r2)

| # | rule | grade | domain | evidence at pin |
|---|---|---|---|---|
| R1 | `discard-variant-mip-flicker-split-by-mask-and-samples` | **B LEAD** | shader_perf | `frost_gfx/src/run/masks.rs:3` + `stage.rs::specialize` + `raster.rs::Mode.mask` |
| R2 | `replay-checksum-canonicalizes-nan-bits` | B− | rust_perf | `frost_core/src/column.rs` hash_into + `frost_core/src/world/checksum.rs` + `frost_core/tests/world.rs:579` (all → `data::bits`) |
| R3 | `workgroup-uniform-load-broadcasts-barrier-reach-bound` | B− | shader_perf | `frost_gfx/src/cull.wgsl:33` |
| R4 | `gpu-compaction-preserves-order-prefix-scan-not-atomic-append` | B− face-or-rule | kernel_opt/shader_perf | `cull.wgsl` header + scan body |
| R5 | `both-quartiles-agree-paired-verdict` | C+/B− face-or-rule | rust_perf measurement-honesty | `frost_remote/src/ab.rs` (serves the `profile.ab` command) |
| R6 | face on `loop-carried-sample-to-explicit-lod` | count-neutral | shader_perf | `shaders/main.wgsl:39` |
| R7 | flat-number FFI shim + opaque provenance tile | B−/C+ (1–2 rules) | sec | `DISCIPLINE.md` §2 named-exception list; `frost_physics/src/ffi.rs`; `frost_remote/src/net/…` tile types |

**R1 (the lead), verbatim:** "A graphics card may shade a fragment function that can discard by
another road than one that cannot, whether or not a pixel is discarded: on an Apple card the
levels of a picture read between neighbouring pixels of two small triangles then differ from one
frame to the next of the same draws." Their landed decision: split pipelines — unmasked parts
drawn by a never-discard module (`const MASK` specialized per pass), a 4-sample masked part drawn
by alpha-coverage (discards nothing), the discard module ONLY for a 1-sample masked part; variants
made when the first masked mesh goes on the device (the warm list), never mid-frame. Grade B
honestly: the mechanism is the source's own Apple-hardware observation we cannot re-measure
headlessly; the fixture can only model the split decision.

**R2:** cross-platform per-step checksums hash float BITS after mapping every NaN to one
canonical value — "Every not-a-number as one value: see `data::bits`" — because NaN payloads are
not portable. Closest relative NAMED (the r1 correction): `ane-host-lut-bridge-replays-chain-nan-narrowing`
(Batch 530 D3, omarchy-ane) owns the bit-exact NaN-payload REPLACEMENT side (narrow like the
library chain it replaces, never the hardware's canonical qNaN); R2 owns the CHECKSUM side (one
canonical value before hashing so cross-platform replays agree). Adjacent-composed at authoring.

**R3:** a compute loop bound read from storage is broadcast via `workgroupUniformLoad` "so
browsers can prove every lane reaches every scan barrier" — the uniformity-proof axis for
barrier loops; zero owners (grep `workgroupUniformLoad|uniform.load` over all domains).

**R4:** "no atomic append may reorder coplanar surfaces or alpha" — deterministic order-preserving
GPU compaction via per-block Hillis-Steele prefix scans + stable select instead of atomic append.
Adjacent scan families (entries_gpu_65/96/127/176/185) get the body-read adjudication at authoring;
face-or-rule gate pre-registered.

**R5:** `profile.ab` plays two versions on the SAME recorded steps in interleaved rounds (AB BA),
keeps each step's fastest round, answers with the MEDIAN of per-step ratios and quartiles —
"A change is faster or slower only when both quartiles say so." The quartile-sign-agreement atom
is unowned; adjacent entries_79 (interleave sandwich + forge three-way gate) + entries_96
(lower-median-pair). Face-or-drop at authoring.

**R6 (face):** `main.wgsl:39` — "a sample under a branch that differs between pixels is not
allowed"; every textureSample hoisted above pixel-divergent flow. The BRANCH arm beside the owned
rule's LOOP arm.

**R7:** the Box2D/Jolt/Recast/Fusion shims "take numbers and arrays of numbers, so no [foreign]
structure is ever declared in Rust" (flat-number FFI surface), and cross-FFI bytes enter Rust only
through opaque provenance types ("a tile is a type no other code can make or change" — Detour
trusts a tile's bytes only because only Recast wrote them, in the same program). Two bounded
sec candidates; dedup vs the ffi-callback/out-param/arc-refcount families at authoring.

**Faces (positive instances, recorded never landed):** the measured dev-profile opt-split
(crates@1 / deps@3 / audio@3, dated opt-level comparisons in Cargo.toml comments — the
build-hygiene law, independent arrival); render-only invalidation whose versions "never enter the
world or its checksum" (`frost_render/src/changes.rs` — observer state outside the deterministic
state, the two-brain law's echo).

## Dedup evidence (live greps, 2026-12-19 at landing HEAD)

- shader_perf `discard`+mip/lod/apple: 0 owners (mip hits = the SP3 pinned-march face + the
  Hi-Z exact-footprint rule — different axes).
- `workgroupUniformLoad|uniform.load`: 0 owners, all domains.
- `nan.*canonical|nan payload|quiet nan`: the ane rule above is the only payload-axis owner
  (adjacent-composed, named in R2's adjudication); 0 checksum-side owners.
- rust_perf `quartile|iqr`: only Tukey-IQR outlier-trim mentions (entries_48); no
  sign-agreement gate owner.
- kernel scan/atomic-order: no append-reorder owner visible; the five adjacent scan families
  named for the authoring body-read.
- `interleav`: the bench.rs median-of-pair-ratios + entries_79 sandwich family — R5's atom is
  the quartile-agreement VERDICT, not the interleave discipline.

Dedup-at-mining binds (re-greps at the batch lane's T1).

## Lane intel (Axis 2)

- **mmorpg-render hazard check (named, not filed):** the ambient sprite lane draws with "opaque +
  alpha discard + ordered dither fade" on mipmapped atlases (mmorpg-render AGENTS ambient rules).
  R1's Apple-GPU finding makes any drawn module carrying discard + mipmapped samples a concrete
  flicker hazard on Apple GPUs — the check is: census mmorpg-render/riir-shader WGSL for
  discard-capable fragment entries sampling mipmapped textures; if found, the split (or a
  never-discard variant, or lod-0 sampling) is the mitigation. Recommendation rides the queue
  line; a future optimize-game/mmorpg-render lane files it.
- Order-preserving GPU compaction (R4) = reference intel for any instance-culling lane.
- No scored league row moves — a game engine, not inference; every absolute number
  (draw-call budgets, M4 Max cells) provenance never bars.

## Product coverage (Axis 3)

shader_perf stands at 26 rules; this is the game-engine family's second source (glsl-studies
Batch 450 the first) and adds a determinism/discard family. rust_perf's determinism/checksum
family deepens (Issue-940 adjacent). No famous-lib gap. Follow-up pool (accumulation clause):
bevy/wgpu engine trees remain the canonical game-engine sources for future windows.

## Procedure (Axis 4)

AMENDED (amend-first; no new skill): the fleet's `optimize-game` skill
(`katgpt-rs/.agents/skills/optimize-game/SKILL.md`) gained the engine-held-verdict section —
levers as data with a declared `picture: same|trade` quality class, typed `accepted|trade|rejected`
issued BY THE ENGINE from (a) replay identity (checksum-identical steps, shots within bound) and
(b) paired interleaved A/B on the same recorded steps, median of per-step ratios, accepted only
when both quartiles agree. Landed as katgpt-rs commit `19eb6d7de` (this session; the
sibling-commit citation). Leakage ordering not implicated (no benchmark-tuned protocol
transcribed).

## Yield estimate

3–5 rules + 2–3 faces after ~50% coordinator falsification (R1 + R2 + R3 near-certain;
R4/R5 face-or-rule gates; R7 1–2 rules).

## Caveats

- v0.5.0 first release — fast-moving; re-clone + re-pin at T0; the pin is the record.
- UNREAD residue (re-read rows in Plan 572 T0b): `frost_script` (the C# Fusion AOT compiler —
  a candidate source of its own if a future window wants it), `frost_remote/src/net/` rollback
  body, `frost_physics`, `frost_ui`/`frost_anim`, most of `shaders/` (ao, clouds, occlusion),
  `benches/`, the C#-interop surface.
- All numbers self-reported, single-box M4 Max — provenance never bars.
- The r1 review's flat-path search missed `world/checksum.rs` (it exists — 9,732 bytes, `enum Part`
  line 14, `fn hashed` line 69); both R2 cite paths verified on disk this session.
