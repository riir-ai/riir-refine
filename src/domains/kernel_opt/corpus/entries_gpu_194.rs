//! Batch 501 — the `kernel_opt` WGSL `@compute` culling/rasterization
//! slice, rule half (Plan 479). SIX rules from the
//! webgpu-virtual-mesh distill (Research 507, verdict YES B+ corpus
//! gate `fb2a7428` r2 AGREE). T0 clone
//! `.raw/webgpu-virtual-mesh` 2026-12-12 at pin
//! `563e2b04bdfeeb52ebbcc7da6d061f2a433a4167`, HEAD == pin EXACT (tip
//! unmoved), Apache-2.0 LICENSE in-tree. EVERY quote byte-verified at
//! the pin (`cull_select.wgsl` + `vis_tri_cull.wgsl` read in full at the
//! quoted ranges; the remaining candidates grep -F at their sites).
//! Dedup at authoring HEAD (3+ vocabularies, greps run + hits read):
//! disocclusion/prev-hiz/rescue ZERO; tangent-sphere/mip-bias ZERO;
//! camera-epoch/evicted-pin ZERO; hilbert ZERO everywhere;
//! popcount/atomicOr hits read and adjudicated (`gpu_20` radix tie
//! bitmap, `gpu_55` sign-mask, `gpu_89` popcount-dot — none own the
//! compaction-COST axis); hot/cold hits read (`gpu_10` bank-level
//! split, `gpu_79` write-path regime gate — neither owns the
//! INTRA-BUFFER field-layout axis). NOTHING INVENTED: ORIGINAL
//! Rust CPU-twin fixtures only (the transcription law) — every rule
//! is NotBenchable-by-platform (no wgpu host in the validator), no
//! GOAT cells owed (asserted, the Batch-136 taxonomy). Fixture:
//! `fixtures/b501_fixtures.rs` (standalone debug AND -O).

#![allow(dead_code)]

use crate::domains::kernel_opt::KernelRule;

#[allow(clippy::too_many_lines)]
pub fn entries() -> Vec<KernelRule> {
    vec![
        // ── Compute/Dispatch — a two-phase occlusion pipeline rescues
        // dis-occlusions AGAINST THE CURRENT frame's depth pyramid via
        // a measured-count indirect re-test, and demotes to
        // direct-counting when the camera is stationary ──
        // Source: ericflo/webgpu-virtual-mesh @ 563e2b04, Apache-2.0.
        KernelRule {
            rule_id: "two-phase-pingpong-hiz-disocclusion-rescue".to_string(),
            gpu_concept: r"MECHANISM (the two-phase Hi-Z occlusion law; category G — culling/dispatch): single-frame Hi-Z occlusion culling has an IRREVERSIBLE error mode — a cluster occluded against LAST frame's depth pyramid but dis-occluded THIS frame (the occluder moved or the camera moved past it) is culled forever unless something re-tests it. The law: phase 1 occlusion-tests every candidate against the PREVIOUS frame's Hi-Z and, on occlusion, does NOT cull silently — it SPILLS the candidate (id + page slot + fallback flag + own-error bits) into a bounded candidate list; a ONE-WORKGROUP sizing pass reads the measured candidate count and sizes a SECOND indirect dispatch at exactly that count; phase 2 re-tests only the spilled candidates against the CURRENT frame's Hi-Z — survivors are rescued into the visible list (zero duplicates: a phase-1-visible cluster never enters the candidate list, a rescued cluster appends exactly once), and the whole cascade (phase 1 -> size -> phase 2) is one submission chain of compute passes with NO mid-frame CPU fence (the sizing is itself a compute pass writing DispatchIndirectArgs). The demote lever is a REGIME bit, not a build flag: when the camera is stationary-steady the previous frame's pyramid is exact, so skipPhase2 counts phase-1 occlusions directly and never spills (the bit-7 control word: 'skipPhase2 (stationary-steady exact Hi-Z: count occluded directly without spilling candidates)'). Motion guards bound the skip: the skip arms only inside measured sphere-radius/velocity envelopes (1.03 stationary / 1.14 moving), so camera-cut frames (warmup) never skip. THE SPECIMEN (ericflo/webgpu-virtual-mesh @ 563e2b04bdfeeb52ebbcc7da6d061f2a433a4167, Apache-2.0 — cull_select.wgsl): phase 1 tests 'let viewC = (viewMat * vec4<f32>(sphere.xyz, 1.0)).xyz;' against 'uniforms.prevCullView, uniforms.prevCullProj' — '// 5. Phase 1 Hi-Z occlusion culling against previous frame's depth pyramid' (pin :507-508); the skip arm 'if ((flags & 128u) != 0u) { atomicAdd(&ctrl.occludedCulled, 1u); } else { let occIdx = atomicAdd(&ctrl.occludedCount, 1u); if (occIdx < uniforms.params0.w) { occludedCandidates[occIdx] = OccludedCandidate(cid, slot, select(0u, 1u, isFallback), bitcast<u32>(ownErrPx)); } }' (:509-521) — the candidate list is BOUNDED at params0.w and the overflow path counts the candidate as culled (the bound is the honest-degradation posture, never silent unboundedness); the sizing pass 'fn prepare_phase2_dispatch() { let count = min(atomicLoad(&ctrl.occludedCount), uniforms.params0.w); ctrl.p2WorkgroupX = (count + 63u) / 64u; ctrl.p2WorkgroupY = select(0u, 1u, count > 0u); }' (:543-548) — the indirect dispatch is sized at the MEASURED count, zero workgroups on a zero count; phase 2 'fn cull_phase2(@builtin(global_invocation_id) gid: vec3<u32>) { ... let cand = occludedCandidates[gid.x]; ... if (isOccludedByHiZ(cullSphere, uniforms.cullView, uniforms.cullProj)) { atomicAdd(&ctrl.occludedCulled, 1u); return; } ... writeVisibleEntry(true, ...); }' (:551-593) re-tests against the CURRENT pyramid ('uniforms.cullView, uniforms.cullProj'). DECISION CONTENT: (a) the spill is typed and bounded — cluster id, page slot, fallback bit, own-error bits packed in 16 bytes (OccludedCandidate), the bound checked at write (occIdx < params0.w) with count-min at read; (b) the sizing pass is DATA-DRIVEN (the measured count, never a worst-case constant) and emits the dispatch dimensions itself, keeping the cascade CPU-fence-free; (c) the rescue appends through the same writeVisibleEntry the phase-1 visible path uses, so the visible list stays duplicate-free by construction; (d) skipPhase2 is a per-frame regime decision carried in the control flags, armed by stationary-steady motion guards, never a compile-time feature. CLASS SIGNATURE: phase-1 occlusion spills a bounded typed candidate list instead of culling; a sizing pass converts the measured count into indirect dispatch dimensions; phase 2 re-tests the spill against the CURRENT pyramid and rescues via the shared visible-write path; a stationary regime bit counts directly without spilling. REGIME: GPU-driven occlusion pipelines where the depth pyramid is built once per frame and consumed by the next (Hi-Z consumers), scenes with real dis-occlusion churn (camera or occluder motion); the stationary-steady skip is the common-case demote. ANTI-REGIME: pipelines whose occlusion test is exact against the SAME frame (no two-frame gap — phase 2 would re-test every already-exact decision); bounded candidate lists overflowing every frame (the bound is the degradation, size it honestly); CPU-driven culling where a mid-frame fence is already paid (the indirect cascade's value collapses). KINSHIP (grep over src/domains/kernel_opt/corpus/, vocabularies 'disocclusion|dis.?occlusion', 'prev.?hiz|prevhiz', 'hiz.*rescue|rescue.*hiz', 'phase.?2', named owners BOTH directions — ALL ZERO at authoring HEAD, the only corpus 'occlusion' hit is painter-occlusion-truncate-front-most (entries_139, host painter ORDER, no GPU axis)): mmorpg-render Research 001's own fusion sketch ('COLD meshes trust last frame's visibility — phase-1 only, no phase-2 re-test') is the SCHEDULING-policy face of this law's skip lever — the corpus rule carries it as the regime clause; gpu_187 deterministic-scan-tie-rank owns the DETERMINISTIC-COMPACTION axis of a cull's output (the write side) — THIS owns the CULL-CORRECTNESS axis (what survives to write); compose. hi-z/mip hits in the corpus (gpu_55/89/20 popcount/sign/topk vocabularies) are unrelated axes. Grade B (the family lead). NotBenchable-by-platform: the win is frame-time on a WebGPU runtime (dis-occlusion recall vs cull rate); the corpus validator prices CPU ns/iter + allocs and cannot host wgpu (the Batch-475 taxonomy owner; the Batch-485/493/496 validator-axis disclosure posture); decision content verifiable by inspection — the bounded-spill/indirect-sizing/rescue-dedup contract is integer and reconstructs at the fixture. NO GOAT cells owed, asserted (NotBenchable-by-platform, no GOAT cells). P113: the source's own landed decision, upstream surface EMPTY (a one-person engine, the fix-shaped leads all fixed in-source) — decision content, never a PR. Source: ericflo/webgpu-virtual-mesh @ 563e2b04bdfeeb52ebbcc7da6d061f2a433a4167, Apache-2.0 — src/engine/shaders/cull_select.wgsl:34 (skipPhase2 control bit) + :507-523 (phase-1 spill) + :543-548 (measured-count sizing) + :551-593 (phase-2 rescue); T0 clone .raw/webgpu-virtual-mesh 2026-12-12, HEAD == pin EXACT, quotes byte-verified at the pin, clone removed at the landing commit. Quotes verbatim at the pin. Batch 501 / Plan 479. FACE (Batch 628e — Plan 635 T6 / Research 639, count-neutral — Foreplay @ `2df00741a6de` MPL-2.0, foreplay-render/src/meshlet.rs:1075-1125 + visbuf_pipeline.rs:244-292; T0b in-body verified — the roster's 'header-read' caveat retired): the CPU-reference SECOND INSTANCE of the two-pass law — `cull_hiz_two_pass` Pass 1 tests every candidate's AABB against `prev_hiz`, rejects collect into `pass1_rejected`, Pass 2 re-tests ONLY those against `curr_hiz` and rescues exactly once (`pass2_newly_visible`, the set the pipeline rasterizes at visbuf_pipeline.rs:286-292). THE STRUCTURAL FACT this instance adds: the CURRENT pyramid is built FROM the pass-1 survivors — Pass 1a rasterizes every prev-surviving cluster into the VisBuffer FIRST (:244-260), `copy_visbuf_depth_into` extracts that depth, `curr_hiz = HiZPyramid::build_from_depth(...)` (:273-275) — the occluders ARE the phase-1 visible set, so the rescue test reads the depth the first half of the answer wrote; the two-phase decomposition and the pyramid provenance are one dependency chain, not two stages. THE HONEST DIFFERENCE (disclosed, never claimed): the spill is an unbounded CPU Vec (`pass1_rejected`) — no typed 16-byte candidate, no sizing pass, no indirect dims; the bounded-spill/indirect-sizing halves are the GPU-side generalization this CPU posture does not carry (nothing to size, no atomic to bound). FACE (Batch 628e — same source, meshlet.rs:1000-1041 `is_aabb_occluded` + megalights_substrate.rs:663-715 `resolve_hybrid_visibility`; the roster's 'typed unprovable→never-cull' regrade verified in-body): the CONSERVATIVE-PREDICATE half of the same verdict law — a cluster culls ONLY on strict proof: the screen rect is ENLARGED before sampling (floor the mins, ceil the maxes, then clamp to the buffer), the depth compare carries a +1e-5 slack (`min_z > hiz_max_depth + 1e-5`), and every ambiguous projection case resolves VISIBLE (`clip.w <= 1e-6` → visible; `ndc.z <= 0.0` → visible); outside-viewport is the one unambiguous-cull arm. The megalights twin extends the direction to the TIER level with a typed verdict (`VisibilityTraceTier::{ScreenSpaceHzb, HardwareRayTrace, SkippedZeroDistance}`): the cheap screen-space tier can only ever answer OCCLUDED (a hit inside a double-biased window — `hit_t > bias` rejects self-hits, `hit_t <= min(screen_trace_max_t, light_distance - bias)` rejects occluders beyond the light), a miss is UNRESOLVED and escalates to the hardware tier, and an absent hardware answer reads `unwrap_or(false)` = VISIBLE — occlusion is declared only by a tier that proved it, never by an unprovable one (a r1 note: that absent answer is still LABELLED `HardwareRayTrace`, so the tier does not distinguish proved-visible from no-answer — the tier names the resolver invoked, not the strength of its evidence). Compose: the spill-instead-of-cull direction at three granularities — rect (enlarge + slack), predicate (ambiguous → visible), tier (unproven → escalate, absent → visible).".to_string(),
            ref_shape: r"// ref_shape: single-phase occlusion culls against LAST frame's
// depth pyramid and never revisits — a dis-occluded cluster is culled
// on frame N (correct then) and stays culled on frame N+1 (wrong
// forever, the occluder moved away): the error compounds until the
// cluster's LOD parent forces a re-request.
#![allow(dead_code)]

#[derive(Clone, Copy)]
pub struct OcclCandidate {
    pub cluster_id: u32,
    pub page_slot: u32,
}

pub struct CullStats {
    pub occluded_culled: u32,
    pub visible: u32,
}

// the ONE-phase pass: occluded means gone, no record kept.
pub fn cull_phase1_only(
    occluded: &[OcclCandidate],
    stats: &mut CullStats,
) {
    // every occluded verdict is final — nothing is spilled, nothing
    // is re-tested, a dis-occlusion is invisible to this pass.
    stats.occluded_culled += occluded.len() as u32;
}

pub fn visible_after_phase1(vis_now: u32) -> u32 {
    // the visible list never learns what phase-1 culled, so a
    // dis-occluded cluster re-enters ONLY via the LOD re-request path
    // (frames later, popping).
    vis_now
}
"
            .to_string(),
            opt_pattern: r"// opt_pattern: phase 1 SPILLS occluded candidates (bounded, typed)
// instead of culling silently; a sizing pass turns the measured spill
// count into the phase-2 dispatch dimensions (one compute pass, no
// CPU fence); phase 2 re-tests ONLY the spill against the CURRENT
// pyramid — occluded stays culled, anything else is rescued into the
// visible list exactly once; a stationary-steady regime bit counts
// directly and never spills.
#![allow(dead_code)]

#[derive(Clone, Copy)]
pub struct OcclCandidate {
    pub cluster_id: u32,
    pub page_slot: u32,
    pub is_fallback: u32,
    pub own_err_bits: u32,
}

pub struct Ctrl {
    pub occluded_count: u32,
    pub occluded_culled: u32,
    pub phase2_rescued: u32,
}

pub const CAND_CAP: usize = 4096; // params0.w — the honest bound

// phase 1: spill, never silently cull (skip_phase2 arms on a
// stationary-steady camera, where last frame's pyramid is exact).
pub fn phase1_occlude(
    is_occluded_vs_prev: bool,
    skip_phase2: bool,
    cand: OcclCandidate,
    spill: &mut Vec<OcclCandidate>,
    ctrl: &mut Ctrl,
) {
    if !is_occluded_vs_prev {
        return; // visible — the phase-2 path never sees it
    }
    if skip_phase2 {
        ctrl.occluded_culled += 1; // counted directly, no spill
        return;
    }
    let idx = ctrl.occluded_count as usize;
    ctrl.occluded_count += 1;
    if idx < CAND_CAP {
        spill.push(cand); // the bound is checked at the WRITE
    } // overflow: honestly counted culled at read (count-min)
}

// the sizing pass: measured count -> dispatch dims (a compute pass
// writing the indirect args itself — no CPU round-trip).
pub fn prepare_phase2_dispatch(ctrl: &Ctrl) -> (u32, u32) {
    let count = ctrl.occluded_count.min(CAND_CAP as u32);
    (
        (count + 63) / 64, // workgroups at 64 lanes
        u32::from(count > 0),
    )
}

// phase 2: re-test the spill against the CURRENT pyramid; rescue
// exactly once through the shared visible-write path.
pub fn phase2_reocclude(
    cand: OcclCandidate,
    occluded_vs_now: bool,
    visible: &mut Vec<u32>,
    ctrl: &mut Ctrl,
) {
    if occluded_vs_now {
        ctrl.occluded_culled += 1; // still occluded — stays culled
        return;
    }
    ctrl.phase2_rescued += 1;
    visible.push(cand.cluster_id); // zero duplicates by construction
}
"
            .to_string(),
        },
        // ── Compute — a workgroup compacts its survivors through a
        // bitmask + popcount-prefix + ONE global atomicAdd; packed
        // outputs carry their decoded payload ──
        // Source: ericflo/webgpu-virtual-mesh @ 563e2b04, Apache-2.0.
        KernelRule {
            rule_id: "workgroup-mask-single-atomic-compaction".to_string(),
            gpu_concept: r"MECHANISM (the mask-prefix compaction law; category C — workgroup compaction): a workgroup compacting an UNPREDICTABLE subset of its lanes into a dense global output pays per-lane global atomics on the naive form (every surviving lane atomicAdd's the shared output cursor — 128 contended RMWs). The law: survivors set ONE BIT each in a workgroup-local mask (one atomicOr per survivor into a 4-word mask for a 128-lane workgroup: 'atomicOr(&smMask[lid.x >> 5u], 1u << (lid.x & 31u))'); after one barrier the whole mask reads as registers (four atomicLoads), the survivor count is four popcounts ('let c0 = countOneBits(m0); ... cnt = c0 + c1 + c2 + countOneBits(m3);'), ONE lane (lid.x == 0) executes the SINGLE global atomicAdd reserving the whole output block ('if (lid.x == 0u && cnt > 0u) { smGlobalBase = atomicAdd(&tGlobalCtrl.totalSurvTris, cnt); }'), and every surviving lane DERIVES its own slot WITHOUT a scan primitive: word-prefix (the popcounts of the mask words below its word: 'prefix = c0 + c1' for word 2) + the popcount of its own word below its bit ('countOneBits(wMask & maskBelow)' where maskBelow = (1u << bit) - 1) + the reserved base — then writes its packed payload ('tOutTris[dst] = vec2<u32>(packedVis, packedIdx)'). The output records are PACKED to carry the decoded payload: the survivor's downstream consumer reads the vec2<u32> record and needs NO re-fetch of the source pool (packedVis carries group + visible-index + lane bits, packedIdx carries the three 10-bit vertex indices at 10/10/10) — the compaction pays the decode ONCE, at the compacting stage. One global atomic per WORKGROUP (one per ≤128 survivors) replaces 128 contended per-lane atomics; slot derivation is pure register arithmetic (the mask words + prefixes), zero extra passes, zero scan-library dependency — the no-scan-primitives WGSL substitute is the portable shape. THE SPECIMEN (ericflo/webgpu-virtual-mesh @ 563e2b04, Apache-2.0 — vis_tri_cull.wgsl tri_cull_scene, workgroup_size(128)): the survivor test 'if (keep) { packedVis = (groupIdPlus1 << 27u) | ((visIdx & 0xFFFFFu) << 7u) | (lid.x & 0x7Fu); packedIdx = (i0 & 0x3FFu) | ((i1 & 0x3FFu) << 10u) | ((i2 & 0x3FFu) << 20u); atomicOr(&smMask[lid.x >> 5u], 1u << (lid.x & 31u)); }' (pin :287-291); the count 'let c0 = countOneBits(m0); let c1 = atomicLoad-free register path ... cnt = c0 + c1 + c2 + countOneBits(m3);' (:295-302); the reserve 'if (lid.x == 0u && cnt > 0u) { smGlobalBase = atomicAdd(&tGlobalCtrl.totalSurvTris, cnt); }' (:303-305); the slot 'let dst = smGlobalBase + prefix + countOneBits(wMask & maskBelow);' (:309-324) and the packed write (:326). DECISION CONTENT: (a) the mask lives workgroup-local (smem atomics), the ONLY global RMW is the one block reservation; (b) slot derivation is word-prefix + within-word popcount — exact dense order (ascending lane within the workgroup) without cooperative scan primitives WGSL lacks; (c) the packed output width is the AUTHORING decision — carry whatever the downstream stage would otherwise re-read (here: identity + decoded indices), bounded to the record size; (d) the reserve is conditional on cnt > 0 (zero survivors pay no global traffic). CLASS SIGNATURE: survivor -> one mask bit; barrier; four-word popcount count; single-lane single global block reserve; per-lane register slot derivation; packed self-contained output records. REGIME: per-workgroup stream compaction into a global output (visible-list build, prefix-free compaction, any subset-to-dense gather) on APIs without cooperative scan primitives; output consumers that would otherwise re-read the source pool. ANTI-REGIME: workgroups larger than the mask register budget (word count scales, the shape holds but the register reads grow — chunk it); outputs needing CROSS-workgroup order beyond block-reservation order (the global atomicAdd orders whole blocks, lanes within a block are lane-ordered — if the consumer needs global lane order, blocks interleave); dense subset ratios near 100% (a copy-with-count is cheaper than mask arithmetic). KINSHIP (grep over src/domains/kernel_opt/corpus/, vocabularies 'popcount|countOneBits', 'atomicor.*mask|mask.*atomicor', 'prefix', named owners BOTH directions): gpu_187 deterministic-scan-tie-rank-replaces-atomic-compaction owns the DETERMINISM axis (scan-rank replaces scheduling-dependent atomic emit so tied order is stable across runs) — THIS owns the COST axis (mask+popcount replaces per-lane global atomic contentions) and derives a lane-deterministic order as a side effect; adjacent-distinct, compose both directions (a consumer wanting cross-run bit-identity orders via gpu_187; one wanting minimal global RMWs compacts via THIS). gpu_20's B115 rider owns the top-k TIE bitmap (atomic-OR set bits walked with popcount for SELECTION) — adjacent-distinct: selection-vs-compaction, same mask-popcount vocabulary, different decision; compose. gpu_55 sign-mask expansion + gpu_89 popcount-dot own the pack/consume of sign BITMAPS in quant formats — unrelated axis. distinct-index-bitmap-ascending-compaction (research-note kinship, zero grep hits at authoring HEAD beyond the staged note) named adjacent in Research 507. Grade B. NotBenchable-by-platform: the win is GPU atomic contention + occupancy; the validator prices CPU ns/iter + allocs and cannot host wgpu (the Batch-475/485/493/496 disclosure posture); decision content integer and reconstructs at the fixture (slot derivation exhausts the mask lattice). NO GOAT cells owed, asserted. P113: the source's own landed decision, upstream surface EMPTY — decision content, never a PR. Source: ericflo/webgpu-virtual-mesh @ 563e2b04bdfeeb52ebbcc7da6d061f2a433a4167, Apache-2.0 — src/engine/shaders/vis_tri_cull.wgsl:287-291 + :295-305 + :308-328; T0 clone .raw/webgpu-virtual-mesh 2026-12-12, HEAD == pin EXACT, quotes byte-verified at the pin, clone removed at the landing commit. Quotes verbatim at the pin. Batch 501 / Plan 479.".to_string(),
            ref_shape: r"// ref_shape: every surviving lane takes its OWN global atomic —
// 128 contended RMWs serialize on one cursor, and the output record
// is just an index, so the vertex stage re-fetches the source pool
// to decode what the compaction already had in registers.
#![allow(dead_code)]

pub struct OutputCursor(pub std::sync::atomic::AtomicU32);

pub fn compact_per_lane_atomics(
    survive: &[bool],          // 128 lanes
    cursor: &OutputCursor,
    out: &mut Vec<u32>,        // bare lane indices, payload lost
) {
    for (lane, &keep) in survive.iter().enumerate() {
        if keep {
            let dst = cursor
                .0
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            out.push(lane as u32); // one global atomic PER LANE
        }
    }
}
"
            .to_string(),
            opt_pattern: r"// opt_pattern: survivors set one bit in a WORKGROUP mask; one
// barrier; the count is four popcounts; ONE lane reserves the whole
// output block with a single global atomicAdd; every survivor derives
// its own slot (word-prefix + below-bit popcount) and writes a PACKED
// record carrying the decoded payload — one global RMW per
// workgroup, zero scan primitives.
#![allow(dead_code)]

#[derive(Clone, Copy)]
pub struct PackedSurvivor {
    pub vis: u32, // group << 27 | visIdx << 7 | lane
    pub idx: u32, // i0 | i1 << 10 | i2 << 20
}

pub struct BlockMask([u32; 4]); // 128 lanes / 32 per word

impl BlockMask {
    pub fn set(&mut self, lane: usize) {
        self.0[lane >> 5] |= 1u32 << (lane & 31);
    }

    pub fn count(&self) -> u32 {
        self.0.iter().map(|w| w.count_ones()).sum()
    }
}

pub struct GlobalCursor(pub std::sync::atomic::AtomicU32);

// the single global RMW: ONE lane reserves the whole block for the
// workgroup (zero survivors pay no global traffic).
pub fn reserve_block(mask: &BlockMask, cursor: &GlobalCursor) -> u32 {
    let cnt = mask.count();
    if cnt == 0 {
        return 0;
    }
    cursor.0.fetch_add(cnt, std::sync::atomic::Ordering::Relaxed)
}

// every survivor derives its own slot in registers: the popcount of
// the mask words BELOW its word + the popcount of its own word BELOW
// its bit. Exact dense ascending-lane order, no scan primitive.
pub fn slot_of(mask: &BlockMask, lane: usize, reserved: u32) -> u32 {
    let w = lane >> 5;
    let bit = lane & 31;
    let below_words: u32 = mask.0[..w].iter().map(|x| x.count_ones()).sum();
    let below_bits = mask.0[w] & ((1u32 << bit) - 1);
    reserved + below_words + below_bits.count_ones()
}
"
            .to_string(),
        },
        // ── MemoryAccess — the stage that touches a pool FIRST copies
        // each survivor's later-stage header words into the output
        // record, so downstream stages never re-fetch the pool ──
        // Source: ericflo/webgpu-virtual-mesh @ 563e2b04, Apache-2.0.
        KernelRule {
            rule_id: "pre-cached-stage-input-headers-at-cull".to_string(),
            gpu_concept: r"MECHANISM (the stage-0 header prefetch law; category A — memory access, dependent-latency hops): a multi-stage GPU pipeline where stage 0 (cull/compact/select) is the ONLY stage allowed to touch a random-access pool has a dependent-latency failure mode on the naive form — later stages receive a bare index and must RE-FETCH the pool (each fetch is a full dependent memory latency hop: index -> pool read -> decode), so every surviving item pays the pool cost N more times. The law: stage 0 copies everything a survivor's downstream stages need into the OUTPUT RECORD ITSELF (the bitstream header words the vertex/tile stages decode: base word + h0 + h1 + h2 + the packed tri/lod/page triple), producing a flat, self-contained visible-list record — the downstream stages read ONLY the compacted list and never touch the pool ('eliminates clusters[] & 3x pagePool header fetches in vertex shader!' + 'eliminates 4 rPagePool loads and 1 full dependent memory latency hop'). THE SPECIMEN (ericflo/webgpu-virtual-mesh @ 563e2b04, Apache-2.0 — cull_select.wgsl): the record '// Pre-cached 24B VisibleCluster: eliminates clusters[] & 3x pagePool header fetches in vertex shader! struct VisibleCluster { dataBaseWord: u32, h0: u32, h1: u32, h2: u32, triLodPage: u32, clusterId: u32 };' (pin :36-44); the copy at the surviving write 'let clusterBaseWord = slot * pageStrideWords + clusterDataOff; let h0 = pagePool[clusterBaseWord + 0u]; let h1 = pagePool[clusterBaseWord + 1u]; let h2 = pagePool[clusterBaseWord + 2u]; let triLodPage = (triCnt & 0xFFu) | ((ownLod & 0xFFu) << 8u) | ((pageId & 0xFFFFu) << 16u); visibleClusters[bOff + localIdx] = VisibleCluster(clusterBaseWord + 3u, h0, h1, h2, triLodPage, cid);' (:312-325) — the ONLY stage reading pagePool is the one writing the record; the downstream consumer confirms: vis_tri_cull.wgsl reads 'let vis = tVisible[visIdx]; let dataBaseWord = vis.dataBaseWord; let h0 = vis.h0; let h1 = vis.h1; let h2p = vis.h2Packed;' (:145-156) and decodes bitstream fields from the copied headers with no pool access ('let tRaw = readPoolU32(dataBaseWord, tBitPos);' — the PAYLOAD still streams from the pool; only the per-cluster HEADERS are pre-cached; the law's boundary is headers-vs-payload). DECISION CONTENT: (a) the prefetch boundary is headers-vs-payload — bulk payloads (vertex bitstreams) stay pooled and stream; only the small fixed-shape per-item header fields copy; (b) the record packs headers at fixed offsets so downstream decode is register arithmetic (bit extracts), never pointer chasing; (c) the copy rides the stage that ALREADY pays the pool fetch (the cull reads the header to decide survival — the copy is free marginal bytes on a fetch already done); (d) downstream stages take the compacted list as their sole pool-free input. CLASS SIGNATURE: first-touching stage writes self-contained output records (survivor headers inline); downstream stages are pool-free; payload-vs-header boundary explicit. REGIME: multi-stage pipelines over a random-access pool (cull -> raster, decode -> consume, filter -> process) where the first stage touches the pool anyway and later stages would re-fetch; small fixed-shape headers; large payloads. ANTI-REGIME: headers as large as payloads (the record bloats the compacted list's bandwidth); single-stage pipelines (nothing downstream to spare); downstream stages needing ARBITRARY pool regions (only headers were copied — the boundary must cover every downstream read or the law silently doesn't hold). KINSHIP (grep over src/domains/kernel_opt/corpus/, vocabularies 'header.*prefetch|prefetch.*header', 'stage.?0', 'dependent.*latency|latency.*hop', named owners BOTH directions): entries_gpu_10 decayed-frequency eviction + entries_gpu_60 specdec lead-submission + entries_gpu_163 verify-window weight amortization + entries_gpu_184 lm_head prune READ and adjudicated at authoring HEAD — none owns the header-copy axis (they own cache policy, submission overlap, weight-load sharing, prune certification); compose-cite gpu_163 (the closest cousin: amortize a load ACROSS positions vs THIS across STAGES — different axis). gpu_04/05/09/101/102/106 'LDS' hits carry no header-prefetch axis. Grade B. NotBenchable-by-platform: the win is eliminated dependent loads in a GPU pipeline; validator cannot host wgpu (the standing disclosure posture); decision content integer and reconstructs at the fixture (record width vs fetch-count arithmetic). NO GOAT cells owed, asserted. P113: the source's own landed decision, upstream surface EMPTY — decision content, never a PR. Source: ericflo/webgpu-virtual-mesh @ 563e2b04bdfeeb52ebbcc7da6d061f2a433a4167, Apache-2.0 — src/engine/shaders/cull_select.wgsl:36-44 + :292-335, src/engine/shaders/vis_tri_cull.wgsl:145-156 (the pool-free consumer); T0 clone .raw/webgpu-virtual-mesh 2026-12-12, HEAD == pin EXACT, quotes byte-verified at the pin, clone removed at the landing commit. Quotes verbatim at the pin. Batch 501 / Plan 479.".to_string(),
            ref_shape: r"// ref_shape: the cull writes a bare cluster id; the vertex stage
// pays FOUR dependent loads per survivor — fetch the cluster record,
// then three pool header words, then decode — all of it re-reading
// data the cull already had in registers when it decided survival.
#![allow(dead_code)]

pub struct VisibleEntry {
    pub cluster_id: u32, // and nothing else
}

pub struct PagePool;

impl PagePool {
    // four dependent hops: clusters[] then header words 0..2
    pub fn cluster_header(&self, cluster_id: u32) -> (u32, u32, u32, u32) {
        let base = cluster_id as usize * 14; // cold-region stride
        let data_off = self.word(base + 12);
        let h0 = self.word(data_off as usize);
        let h1 = self.word(data_off as usize + 1);
        let h2 = self.word(data_off as usize + 2);
        (data_off, h0, h1, h2)
    }
    fn word(&self, _i: usize) -> u32 {
        0 // the fetch + decode the downstream stage pays
    }
}
"
            .to_string(),
            opt_pattern: r"// opt_pattern: the stage that ALREADY fetched the headers to
// decide survival copies them into a 24-byte self-contained record;
// the vertex stage decodes from the record alone — zero pool reads,
// the payload streams as before.
#![allow(dead_code)]

pub struct VisibleCluster {
    pub data_base_word: u32, // payload streams from here
    pub h0: u32,
    pub h1: u32,
    pub h2: u32,
    pub tri_lod_page: u32, // bits 0..7 tri, 8..15 lod, 16..31 page
    pub cluster_id: u32,
}

impl VisibleCluster {
    // stage 0: header words copied ONTO the survival write (the fetch
    // already happened for the verdict — the copy is marginal bytes).
    pub fn pack(
        cluster_base_word: usize,
        pool_header: [u32; 3],
        tri_cnt: u32,
        own_lod: u32,
        page_id: u32,
        cluster_id: u32,
    ) -> Self {
        VisibleCluster {
            data_base_word: (cluster_base_word + 3) as u32,
            h0: pool_header[0],
            h1: pool_header[1],
            h2: pool_header[2],
            tri_lod_page: (tri_cnt & 0xFF)
                | ((own_lod & 0xFF) << 8)
                | ((page_id & 0xFFFF) << 16),
            cluster_id,
        }
    }

    // the downstream stage: register arithmetic only, pool-free.
    pub fn tri_count(&self) -> u32 {
        self.tri_lod_page & 0xFF
    }
    pub fn lod_level(&self) -> u32 {
        (self.tri_lod_page >> 8) & 0xFF
    }
    pub fn page_id(&self) -> u32 {
        self.tri_lod_page >> 16
    }
}
"
            .to_string(),
        },
        // ── Layout — hot fields live ahead of cold fields INSIDE ONE
        // storage buffer so the common cull path streams one region ──
        // Source: ericflo/webgpu-virtual-mesh @ 563e2b04, Apache-2.0.
        KernelRule {
            rule_id: "hot-cold-split-meta-single-buffer".to_string(),
            gpu_concept: r"MECHANISM (the intra-buffer hot/cold field-layout law; category A — memory access, L2-line economy): per-item metadata has a hot subset (fields every candidate touches) and a cold subset (fields only survivors or rare paths touch); the naive forms split them WRONG — either all fields interleaved in one array (cold bytes pollute every hot line) or hot/cold in SEPARATE buffers (a second bind slot; WebGPU's universal 8-storage-buffer cap makes spare slots a hard budget). The law: ONE storage buffer, hot region FIRST (fixed-stride hot records, here 24 B: parent sphere + error + lod), cold region AFTER at the region offset (fixed-stride cold records, here 56 B: cull sphere, own sphere, own error, cone, page, child, data offset, counts) — address arithmetic is one base + one stride multiply, ~85% of candidates exit before touching the cold region, and the hot scan streams ~3.3x fewer L2 lines. THE SPECIMEN (ericflo/webgpu-virtual-mesh @ 563e2b04, Apache-2.0 — cull_select.wgsl): the binding comment '// Hot/Cold split ClusterMeta inside ONE storage buffer: Hot [0 .. totalClusters * 6): 24B/cluster (parentSphere.xyzw, parentError, lodAndGroup); Cold [totalClusters * 6 ..): 56B/cluster (cullSphere, ownSphere, ownError, cone, page, child, dataOff, counts)' (pin :85-87); the two address forms in the same shader — hot 'clustersRaw[cid * 6u + ...]' (:577, 6 words = 24 B), cold 'let coldBase = totalClusters * 6u + cid * 14u; let cullSphere = ... clustersRaw[coldBase + 0u] ...' (:560-566, 14 words = 56 B) — the cold base is the hot region's end, one add. DECISION CONTENT: (a) the split axis is FIELD FREQUENCY (hot = touched by every candidate's early-exit path, cold = touched by survivors or rare paths), not type or mutability; (b) the cold region's base is the hot region's byte length — no second bind slot, the 8-buffer cap stays unspent; (c) strides are fixed per region (6 and 14 words) so indexing stays multiply-add; (d) the authoring split decides WHICH fields are hot from the early-exit ORDER (the fields read before the first return are hot). CLASS SIGNATURE: one storage buffer; fixed-stride hot records first; cold records at the hot region's end; per-region stride arithmetic; early-exit fields hot. REGIME: per-item metadata scanned by a cull/filter whose early-exit rate is high; buffer-slot-capped APIs (WebGPU 8 storage buffers) where a second buffer costs a real slot; L2-line-bound scans. ANTI-REGIME: flat reference modes where every item survives to cold (the split buys nothing — wash); items whose hot fields are sparse/variable-width (fixed strides break); CPU-side struct-of-arrays already split (this law is the GPU-side single-buffer shape of the same idea). KINSHIP (grep over src/domains/kernel_opt/corpus/, vocabularies 'hot.?cold', 'cold.*region|scratch.*region', named owners BOTH directions): entries_gpu_10 hot-bank-vs-scratch-region READ at authoring HEAD — owns the BANK-level split (hot resident Slots + separate scratch Slots for one-shot operands, two allocations with distinct policies); THIS owns the INTRA-BUFFER field-layout axis (one allocation, hot fields ahead of cold fields, no policy difference) — adjacent-distinct, compose (a pipeline can bank-split policies AND field-split layout). gpu_79 device-cache write-path regime gate owns admission/write policy vs batch width — different axis. gpu_185/156/54/138 hits read, unrelated. Grade B−. NotBenchable-by-platform (the L2-line win is GPU-side; the standing disclosure posture); decision content integer (line-count arithmetic at the fixture). NO GOAT cells owed, asserted. P113: the source's own landed decision, upstream surface EMPTY — decision content, never a PR. Source: ericflo/webgpu-virtual-mesh @ 563e2b04bdfeeb52ebbcc7da6d061f2a433a4167, Apache-2.0 — src/engine/shaders/cull_select.wgsl:85-87 + :560-566 + :577; T0 clone .raw/webgpu-virtual-mesh 2026-12-12, HEAD == pin EXACT, quotes byte-verified at the pin, clone removed at the landing commit. Quotes verbatim at the pin. Batch 501 / Plan 479. CAPABILITY-KEYED FACE (Batch 616, Plan 605 / Research 610; google/vrooom @ db9548db, crates/vrooom-icd tile_sched.rs:434): split by whether the item can EVER need the cold part. Each wave keeps a 128-byte slot, and the large save/resume area comes from a second pool, allocated only for shaders that contain a suspension point.".to_string(),
            ref_shape: r"// ref_shape: all per-cluster fields interleave in one fixed-stride
// array — every candidate's early-exit (frustum/backface cull) pulls
// the cull sphere AND the cold cone/page/child bytes into the same
// L2 lines, so the hot scan streams the whole record width.
#![allow(dead_code)]

pub const STRIDE_WORDS: usize = 20; // hot 6 + cold 14 interleaved

pub struct ClusterMeta {
    pub words: Vec<u32>, // len = clusters * STRIDE_WORDS
}

impl ClusterMeta {
    // the EARLY-EXIT read touches word 0..3 (cull sphere) but the
    // line it lands in carries words 4..19 (cold) along for free.
    pub fn cull_sphere_w0(&self, cid: usize) -> u32 {
        self.words[cid * STRIDE_WORDS]
    }
    pub fn bytes_per_cull_line(&self) -> usize {
        STRIDE_WORDS * 4 // 80 B streamed per candidate
    }
}
"
            .to_string(),
            opt_pattern: r"// opt_pattern: ONE buffer, hot region first (6 words/cluster),
// cold region at the hot region's end (14 words/cluster) — the
// early-exit path streams 24 B/cluster; survivors add one base to
// reach cold. No second bind slot.
#![allow(dead_code)]

pub const HOT_WORDS: usize = 6; // 24 B: parentSphere + error + lod
pub const COLD_WORDS: usize = 14; // 56 B: spheres/cone/page/child/...

pub struct SplitMeta {
    pub words: Vec<u32>, // hot[c*6 ..] then cold[base + c*14 ..]
    pub clusters: usize,
}

impl SplitMeta {
    pub fn cold_base(&self) -> usize {
        self.clusters * HOT_WORDS // the hot region's byte end
    }

    // the early-exit path: hot words only.
    pub fn hot_word(&self, cid: usize, w: usize) -> u32 {
        self.words[cid * HOT_WORDS + w]
    }

    // survivors: one add reaches the cold region.
    pub fn cold_word(&self, cid: usize, w: usize) -> u32 {
        self.words[self.cold_base() + cid * COLD_WORDS + w]
    }

    pub fn hot_line_bytes(&self) -> usize {
        HOT_WORDS * 4 // 24 B per candidate — 3.3x fewer lines
    }
}
"
            .to_string(),
        },
        // ── Dispatch — workgroups bucket by tri count into
        // pre-partitioned vertex regions; the vertex shader recovers
        // the bucket from vertexIndex with one shift ──
        // Source: ericflo/webgpu-virtual-mesh @ 563e2b04, Apache-2.0.
        KernelRule {
            rule_id: "firstinstance-workaround-vertex-bucketing".to_string(),
            gpu_concept: r"MECHANISM (the draw-arg bucketing law; category D — dispatch/indirect): an API constraint that zeroes a draw-arg field (WebGPU requires firstInstance = 0) removes the classic per-cluster-instance discrimination; the naive fallback is one draw PER bucket value or a uniform-driven switch in the vertex shader (per-vertex branches). The law: pre-partition the OUTPUT space by the discriminating size (cluster tri count into four buckets ≤48/≤84/≤112/else), place each bucket at a FIXED vertex-region offset (bucket b's clusters pack at firstVertex = b * 512 vertices), let the cull atomically bump each bucket's instanceCount INSIDE the DrawIndirectArgs struct itself ('instanceCount: atomic<u32>' — one atomicAdd per admitted cluster into the exact indirect-draw field), and recover the bucket in the vertex shader as a shift on vertexIndex ('vertexIndex >> 9' — 512 = 2^9, zero branches): the vertex code derives every discriminator (bucket, local slot) from the built-in, the draw stays ONE multi-bucket indirect call, and the API's zeroed field is simply unused. THE SPECIMEN (ericflo/webgpu-virtual-mesh @ 563e2b04, Apache-2.0 — cull_select.wgsl): the args 'struct DrawIndirectArgs { vertexCount: u32, instanceCount: atomic<u32>, firstVertex: u32, firstInstance: u32 };' (pin :53-58 — instanceCount IS the atomic); the buckets '// 0.. 63: Phase 1 4-bucket DrawIndirectArgs (<=48, <=84, <=112, <=128 tris)' (:61); the router 'fn bucketForTriCount(triCnt: u32) -> u32 { return select(select(select(3u, 2u, triCnt <= 112u), 1u, triCnt <= 84u), 0u, triCnt <= 48u); }' (:288-290); the admission 'localIdx = atomicAdd(&ctrl.p1Indirect[b].instanceCount, 1u);' (:309) guarded by bucket capacity ('if (localIdx < bCap)' :311); the regions 'let bVerts = array<u32, 4>(144u, 252u, 336u, 384u); ... ctrl.p1Indirect[b].vertexCount = bVerts[b]; ... ctrl.p1Indirect[b].firstVertex = b * 512u; ctrl.p1Indirect[b].firstInstance = 0u;' (:339-349 — 144/252/336/384 = 48/84/112/128 tris x 3 verts, firstVertex at b*512, firstInstance pinned 0 per the API). DECISION CONTENT: (a) bucket boundaries come from the source's own size distribution (tri-count caps at the meshlet size bound); (b) region width (512 vertices) is the AUTHORING constant — big enough for the max bucket's vertex count, a power of two so the recovery is a shift; (c) the atomic rides the INDIRECT ARGS FIELD (the incremented count IS the draw's instance count — no separate counter to copy); (d) capacity-guarded admission (localIdx < bCap) overflows honestly. CLASS SIGNATURE: size-bucketed pre-partitioned vertex regions; atomic instanceCount inside DrawIndirectArgs; bucket recovered as vertexIndex >> log2(region_width); firstInstance pinned 0 unused. REGIME: APIs that zero a draw-arg discriminator (WebGPU firstInstance = 0); one-draw multi-population dispatch where per-instance data would otherwise need uniform switches or per-bucket draws. ANTI-REGIME: uniform population sizes (buckets collapse to one — the partition is pure overhead, the anti-regime named in Research 507); populations exceeding region width (raise the width — must stay a power of two for the shift); APIs where the discriminating field works (use it directly). KINSHIP (grep over src/domains/kernel_opt/corpus/, vocabularies 'draw_arg|drawarg|indirect', 'bucket', 'firstInstance|instance_index', named owners BOTH directions): gpu_02/gpu_04/gpu_193 uniform-family hits read at authoring HEAD — uniform-operand-never-staged (gpu_193) owns staging footprint, broadcast-uniform-skip-reduce (gpu_02) owns write-side uniformity, derived-scalar-host-computed-in-uniform (gpu_04) owns uniform-pushed derived scalars — none owns the DRAW-ARG bucketing axis (dispatch-level population discrimination); compose (a bucketed draw's per-bucket geometry can consume gpu_04's uniform-derived scalars). 'bucket' hits elsewhere carry hash/eviction bucket vocabularies, unrelated. Grade B−. NotBenchable-by-platform (the win is draw-call count + vertex-shader branch elimination on a WebGPU runtime; the standing disclosure posture); decision content integer (bucket/region arithmetic at the fixture). NO GOAT cells owed, asserted. P113: the source's own landed decision, upstream surface EMPTY — decision content, never a PR. Source: ericflo/webgpu-virtual-mesh @ 563e2b04bdfeeb52ebbcc7da6d061f2a433a4167, Apache-2.0 — src/engine/shaders/cull_select.wgsl:53-64 + :288-290 + :302-311 + :337-350; T0 clone .raw/webgpu-virtual-mesh 2026-12-12, HEAD == pin EXACT, quotes byte-verified at the pin, clone removed at the landing commit. Quotes verbatim at the pin. Batch 501 / Plan 479.".to_string(),
            ref_shape: r"// ref_shape: one draw per bucket value — the CPU re-records four
// indirect draws per frame (or the vertex shader branches on a
// uniform bucket id per instance), and the zeroed firstInstance
// field forces a separate counter buffer the draw args copy from.
#![allow(dead_code)]

pub struct DrawArgs {
    pub vertex_count: u32,
    pub instance_count: u32,
    pub first_vertex: u32,
    pub first_instance: u32, // API pins this to 0 — useless here
}

// four draws per frame, one per tri-size class; CPU-side counters
// must be memcpy'd into the args before each submit.
pub fn per_bucket_draws(
    counts: [u32; 4],
    staging: &mut [DrawArgs],
) -> usize {
    let verts = [144u32, 252, 336, 384];
    for b in 0..4 {
        staging[b] = DrawArgs {
            vertex_count: verts[b],
            instance_count: counts[b], // copied, not incremented
            first_vertex: 0,
            first_instance: 0,
        };
    }
    4
}
"
            .to_string(),
            opt_pattern: r"// opt_pattern: ONE draw; the cull atomically bumps instanceCount
// INSIDE the DrawIndirectArgs (the incremented count IS the draw);
// each bucket's clusters pack at firstVertex = b * 512; the vertex
// shader recovers the bucket as vertexIndex >> 9 — zero branches,
// firstInstance stays 0 and unused.
#![allow(dead_code)]

pub const REGION_VERTS: u32 = 512; // power of two — the shift
pub const BUCKETS: usize = 4;

#[derive(Default)]
pub struct BucketedDrawArgs {
    pub vertex_count: u32, // set once: tris*3 at reset
    pub instance_count: u32, // the ATOMIC the cull bumps
    pub first_vertex: u32, // set once: b * 512
    pub first_instance: u32, // 0 forever
}

pub fn bucket_of_tri_count(tri: u32) -> usize {
    if tri <= 48 {
        0
    } else if tri <= 84 {
        1
    } else if tri <= 112 {
        2
    } else {
        3
    }
}

// the cull's admission: one add into the args field, capacity-guarded.
pub fn admit_cluster(
    tri: u32,
    caps: &[u32; BUCKETS],
    args: &mut [BucketedDrawArgs; BUCKETS],
) -> Option<u32> {
    let b = bucket_of_tri_count(tri);
    let slot = args[b].instance_count;
    if slot < caps[b] {
        args[b].instance_count += 1;
        Some(slot)
    } else {
        None // honest overflow
    }
}

// the vertex-side recovery: bucket = vertexIndex >> 9, no branches.
pub fn bucket_from_vertex_index(vertex_index: u32) -> u32 {
    vertex_index / REGION_VERTS // >> log2(512) in the shader
}
"
            .to_string(),
        },
        // ── Compute — a bounding-sphere occlusion test projects the
        // sphere's screen rect by exact tangent lines and selects the
        // Hi-Z mip so the covered span is bounded at ≤4x4 taps ──
        // Source: ericflo/webgpu-virtual-mesh @ 563e2b04, Apache-2.0.
        KernelRule {
            rule_id: "conservative-sphere-hiz-tangent-mip3".to_string(),
            gpu_concept: r"MECHANISM (the tangent-rect mip-bound occlusion law; category G — culling): conservative occlusion of a SPHERE against a depth pyramid has two naive failure directions — project the bounding AABB (8 corner transforms, over-wide rect, over-conservative culls) or project the sphere loosely (missed occlusions). The law: (1) the screen rect comes from EXACT tangent-line intersection per axis — the tangent construction (sin A = r/len, cos A = sqrt(1 − sin²), the two rotated view-space directions, projected where their z stays positive: 'if (leftZ > 1e-4) { minNdcX = p00 * (leftX / leftZ); }') yields the tightest guaranteed rect with NO AABB and NO 8-corner transform (2 axes × 2 tangents, one inverseSqrt each); (2) the Hi-Z mip is SELECTED so the rect's covered span is bounded: mip = ceil(log2(R/3)) guarantees (x1−x0) ≤ 3 and (y1−y0) ≤ 3 at the chosen mip ('// ceil(log2(R/3)) guarantees (x1-x0) <= 3 and (y1-y0) <= 3; skip log2 SFU when <= 3px!' — the ≤3px case skips the SFU entirely, mip stays 0); (3) the depth probe is a monotone cascade — ONE tap early-out, then the 3 remaining corners ('// Monotone 1-tap early-out + parallel 3-corner + bounded <=4x4 interior verification!'), then the bounded interior walk that the /3 bound caps at ≤4×4 minus corners; (4) the depth compare carries a proportional bias ('+ 0.00003' against the sphere's near-point ndcZ). textureLoad-on-explicit-mip APIs force manual mip selection (no implicit gradient) — the /3 bound is what makes selection both conservative and cheap: the walk cost is O(1) in world size. THE SPECIMEN (ericflo/webgpu-virtual-mesh @ 563e2b04, Apache-2.0 — cull_select.wgsl isOccludedByHiZ): the tangent block 'let lx2 = cx * cx + z * z; if (lx2 > r * r) { let invL = inverseSqrt(lx2); let ux = cx * invL; let uz = z * invL; let sinA = r * invL; let cosA = sqrt(max(0.0, 1.0 - sinA * sinA)); let leftX = ux * cosA - uz * sinA; let leftZ = uz * cosA + ux * sinA; ... if (leftZ > 1e-4) { minNdcX = p00 * (leftX / leftZ); } }' (pin :183-201, mirrored for y :204-224); the mip law 'let maxRect = max(rectW, rectH); var mip = 0u; if (maxRect > 3.0) { mip = u32(clamp(ceil(log2(maxRect * (1.0 / 3.0))), 1.0, f32(maxMip))); }' (:241-245) + its comment (:240); the cascade 'let d00 = textureLoad(hizTex, ...).r; if (ndcZMin <= (d00 + 0.00003)) { return false; } if (x0 != x1 || y0 != y1) { let d10 ... let maxCornerDepth = max(max(d10, d01), d11); if (ndcZMin <= (maxCornerDepth + 0.00003)) { return false; } if ((x1 - x0) > 1u || (y1 - y0) > 1u) { for ... } }' (:254-279) — the interior loop skips corners ((x == x0 || x == x1) && (y == y0 || y1)) and returns NOT-occluded on any visible tap. DECISION CONTENT: (a) the rect is tangent-exact per axis (the axis-independent construction means an axis tangent can be out of frustum — the guarded z > 1e-4 keeps the frustum-clamped default); (b) the /3 divisor pairs the mip bound with the ≤4×4 walk and the ≤3px zero-SFU fast path — change one, re-derive all three; (c) the probe order is monotone by cost (1 tap likely-occluded early-out, corners next, walk last) and monotone by information (each stage only runs if the previous said still-occluded); (d) the bias epsilon is proportional to the depth encoding (0.00003 on a [0,1] depth). CLASS SIGNATURE: tangent-line screen rect (no AABB, no corner transforms); mip = ceil(log2(rect/3)) with the ≤3px mip-0 skip; 1-tap → 3-corner → ≤4×4 interior cascade; proportional depth bias. REGIME: sphere-occluder culling against explicit-mip depth pyramids on APIs without implicit LOD (textureLoad-class consumers); high candidate counts where per-candidate tap count dominates. ANTI-REGIME: AABB-based consumers (project the box, don't sphere-tangent it); implicit-LOD sampling APIs (hardware picks the mip); tiny mip pyramids (maxMip small — the clamp saturates and the walk bound loosens, re-derive); depth precisions where a fixed epsilon mis-scales (proportional form holds, constant doesn't). KINSHIP (grep over src/domains/kernel_opt/corpus/, vocabularies 'tangent.*sphere|sphere.*tangent', 'bounding.*sphere.*screen', 'hiz|hi_z|mip.*select', named owners BOTH directions — ALL ZERO at authoring HEAD; the corpus hiz/mip hits (gpu_55/89/20 vocabularies, gpu_187) carry no sphere-projection axis; entries_139 painter-occlusion owns host painter ORDER, no overlap). Grade B−. NotBenchable-by-platform (the win is texture-tap count per candidate on a GPU runtime; the standing disclosure posture); decision content verifiable by inspection — the /3 bound and the walk cap are integer-verifiable at the fixture (span arithmetic exhausts the mip lattice). NO GOAT cells owed, asserted. P113: the source's own landed decision, upstream surface EMPTY — decision content, never a PR. Source: ericflo/webgpu-virtual-mesh @ 563e2b04bdfeeb52ebbcc7da6d061f2a433a4167, Apache-2.0 — src/engine/shaders/cull_select.wgsl:163-281; T0 clone .raw/webgpu-virtual-mesh 2026-12-12, HEAD == pin EXACT, quotes byte-verified at the pin, clone removed at the landing commit. Quotes verbatim at the pin. Batch 501 / Plan 479.".to_string(),
            ref_shape: r"// ref_shape: transform the sphere's AABB's EIGHT corners to NDC,
// take min/max — 8 mat4 multiplies per candidate, a rect wider than
// the sphere's true extent, and a mip choice that makes the depth
// walk unbounded in screen size (a near sphere spans hundreds of
// taps).
#![allow(dead_code)]

pub fn aabb_screen_rect_mip0(
    corners: [(f32, f32, f32); 8],
    project: impl Fn(f32, f32, f32) -> (f32, f32),
    rect_w: f32,
) -> ((f32, f32), usize) {
    let mut min_x = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    for (x, y, z) in corners {
        let (sx, sy) = project(x, y, z);
        min_x = min_x.min(sx);
        max_x = max_x.max(sx);
        min_y = min_y.min(sy);
        max_y = max_y.max(sy);
    }
    // mip 0 always: the walk spans the FULL projected rect.
    let span = ((max_x - min_x) * rect_w).ceil() as usize;
    ((min_x, min_y), span * span.max(&1)) // taps grow with size
}
"
            .to_string(),
            opt_pattern: r"// opt_pattern: EXACT tangent lines per axis give the tightest
// sphere rect (one inverseSqrt per axis, no corner transforms); the
// mip is ceil(log2(rect/3)) so the covered span is ≤4x4 — the ≤3px
// case stays at mip 0 with no log2 SFU; the probe cascades 1 tap →
// 3 corners → bounded interior, any visible tap exits not-occluded.
#![allow(dead_code)]

/// (x0, x1, y0, y1) from tangent lines; guarded where the tangent's
/// z leaves the frustum (falls back to the clamped default ±1).
pub fn tangent_rect_axis(
    c: f32, // view-space center coordinate on the axis
    z: f32,
    r: f32,
    p00: f32,
) -> (f32, f32) {
    let l2 = c * c + z * z;
    let mut lo = -1.0;
    let mut hi = 1.0;
    if l2 > r * r {
        let inv = 1.0 / l2.sqrt();
        let u = c * inv;
        let w = z * inv;
        let sin_a = r * inv;
        let cos_a = (1.0 - sin_a * sin_a).max(0.0).sqrt();
        let (lx, lz) = (u * cos_a - w * sin_a, w * cos_a + u * sin_a);
        let (rx, rz) = (u * cos_a + w * sin_a, w * cos_a - u * sin_a);
        if lz > 1e-4 {
            lo = p00 * (lx / lz);
        }
        if rz > 1e-4 {
            hi = p00 * (rx / rz);
        }
    }
    (lo, hi)
}

/// mip selection: covered span ≤ 3 texels per axis at the chosen mip
/// (the /3 bound); ≤3px stays at mip 0 — no SFU.
pub fn select_mip(rect_w: f32, rect_h: f32, max_mip: u32) -> u32 {
    let max_rect = rect_w.max(rect_h);
    if max_rect <= 3.0 {
        0
    } else {
        ((max_rect / 3.0).log2().ceil() as u32).clamp(1, max_mip)
    }
}

/// span bound: at the selected mip the tap lattice is ≤4x4.
pub fn span_bound(rect_w: f32, mip: u32) -> f32 {
    rect_w / (1u32 << mip) as f32
}
"
            .to_string(),
        },
    ]
}
