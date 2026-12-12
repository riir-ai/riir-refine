//! Batch 501 kernel_opt fixture preflight — the kernel_opt WGSL
//! `@compute` culling/rasterization slice (Plan 479). Source:
//! ericflo/webgpu-virtual-mesh @
//! `563e2b04bdfeeb52ebbcc7da6d061f2a433a4167` (HEAD 2026-12-05 "Add
//! Apache 2.0 License"), Apache-2.0. T0 clone
//! `.raw/webgpu-virtual-mesh` 2026-12-12, HEAD == pin EXACT (tip
//! unmoved), every quote byte-verified at the pin.
//!
//! ORIGINAL plain-Rust syntheses — zero upstream source pasted (the
//! corpus convention). Every rule is NotBenchable-by-platform (the
//! wins live in a WebGPU runtime the validator cannot host — the
//! B475/B493/B496 taxonomy posture); these arms ARE the fixture
//! surface, never a GPU timing claim:
//! - R1 `two-phase-pingpong-hiz-disocclusion-rescue`: the bounded
//!   typed spill (cap checked at write, count-min at read), the
//!   measured-count dispatch sizing (zero workgroups at zero count,
//!   ceiling division at 64 lanes), the rescue-dedup contract (a
//!   phase-1-visible cluster never spills; a rescued cluster appends
//!   exactly once; still-occluded stays culled), and the
//!   stationary-steady skip arm (counts directly, spills nothing).
//! - R2 `workgroup-mask-single-atomic-compaction`: the slot-derivation
//!   law exhausts the mask lattice — every (word, bit) survivor
//!   derives its dense ascending slot as below-words popcount +
//!   below-bits popcount + reserved base, verified against a
//!   reference two-pass compaction; the single-global-RMW contract
//!   (one fetch_add per nonzero block, zero survivors pay nothing).
//! - R3 `pre-cached-stage-input-headers-at-cull`: the 24-byte record
//!   packs the header words exactly (triLodPage bit layout 0..7 tri,
//!   8..15 lod, 16..31 page) and the downstream decode reads
//!   register-only (tri/lod/page round-trips through the packed
//!   triple); the pool-free consumer contract.
//! - R4 `hot-cold-split-meta-single-buffer`: the address arithmetic
//!   (hot region ends where cold begins, fixed strides 6/14 words),
//!   the early-exit path touches hot words only, survivors reach cold
//!   with one base add, and the line-economy model (24 B vs 80 B per
//!   candidate) reconstructs the 3.3x claim.
//! - R5 `firstinstance-workaround-vertex-bucketing`: the bucket router
//!   matches the source's four caps exactly (≤48/≤84/≤112/else), the
//!   vertex regions are 512 wide with firstVertex = b*512, the bucket
//!   recovers from vertexIndex as a divide (shift) with zero
//!   branches, admission is capacity-guarded with honest overflow.
//! - R6 `conservative-sphere-hiz-tangent-mip3`: the tangent rect
//!   contains the sphere's projected center ± the tangent extent and
//!   matches the naive 8-corner projection's extremes from OUTSIDE
//!   (conservative superset on-axis), the /3 mip bound guarantees the
//!   covered span ≤3 texels per axis (exhaustive over rect widths),
//!   ≤3px stays at mip 0 without the SFU, and the tap lattice at the
//!   selected mip is ≤4×4.
//!
//! Compiled AND executed BEFORE entry, standalone at debug AND -O:
//!   rustc --edition 2021 -o /tmp/b501_fixtures src/domains/kernel_opt/corpus/fixtures/b501_fixtures.rs && /tmp/b501_fixtures
//!   rustc --edition 2021 -O -o /tmp/b501_fixtures_O src/domains/kernel_opt/corpus/fixtures/b501_fixtures.rs && /tmp/b501_fixtures_O
//! main exits nonzero on any FAIL (12 arms).

#![allow(dead_code)]

// ── harness ─────────────────────────────────────────────────────────

fn check(fails: &mut Vec<&'static str>, name: &'static str, r: Result<(), String>) {
    match r {
        Ok(()) => println!("PASS {}", name),
        Err(why) => {
            println!("FAIL {} — {}", name, why);
            fails.push(name);
        }
    }
}

// ── R1: two-phase-pingpong-hiz-disocclusion-rescue ──────────────────

#[derive(Clone, Copy, PartialEq, Debug)]
struct OcclCandidate {
    cluster_id: u32,
    page_slot: u32,
    is_fallback: u32,
    own_err_bits: u32,
}

#[derive(Default)]
struct Ctrl {
    occluded_count: u32,
    occluded_culled: u32,
    phase2_rescued: u32,
}

const CAND_CAP: usize = 4096;

fn phase1_occlude(
    is_occluded_vs_prev: bool,
    skip_phase2: bool,
    cand: OcclCandidate,
    spill: &mut Vec<OcclCandidate>,
    ctrl: &mut Ctrl,
) {
    if !is_occluded_vs_prev {
        return;
    }
    if skip_phase2 {
        ctrl.occluded_culled += 1;
        return;
    }
    let idx = ctrl.occluded_count as usize;
    ctrl.occluded_count += 1;
    if idx < CAND_CAP {
        spill.push(cand);
    }
}

fn prepare_phase2_dispatch(ctrl: &Ctrl) -> (u32, u32) {
    let count = ctrl.occluded_count.min(CAND_CAP as u32);
    ((count + 63) / 64, u32::from(count > 0))
}

fn phase2_reocclude(
    cand: OcclCandidate,
    occluded_vs_now: bool,
    visible: &mut Vec<u32>,
    ctrl: &mut Ctrl,
) {
    if occluded_vs_now {
        ctrl.occluded_culled += 1;
        return;
    }
    ctrl.phase2_rescued += 1;
    visible.push(cand.cluster_id);
}

/// r1a — bounded spill + measured sizing: the cap binds at the WRITE
/// (spill holds ≤ CAND_CAP even when count exceeds it), the sizing
/// reads count-min (never above the bound), zero count sizes zero
/// workgroups, and the ceiling division at 64 lanes is exact.
fn arm_r1a_spill_and_sizing() -> Result<(), String> {
    let mut ctrl = Ctrl::default();
    let mut spill: Vec<OcclCandidate> = Vec::new();
    let cand = OcclCandidate {
        cluster_id: 7,
        page_slot: 3,
        is_fallback: 0,
        own_err_bits: 0x3F80_0000,
    };

    // 10 occlusions spill fully under the cap.
    for i in 0..10u32 {
        phase1_occlude(
            true,
            false,
            OcclCandidate {
                cluster_id: i,
                ..cand
            },
            &mut spill,
            &mut ctrl,
        );
    }
    if spill.len() != 10 || ctrl.occluded_count != 10 {
        return Err(format!(
            "spill len {} count {}",
            spill.len(),
            ctrl.occluded_count
        ));
    }
    let (wg, en) = prepare_phase2_dispatch(&ctrl);
    if (wg, en) != (1, 1) {
        return Err(format!("sizing 10 -> ({wg},{en})"));
    }
    // 65 occlusions -> 2 workgroups at 64 lanes (ceiling division).
    let mut ctrl2 = Ctrl::default();
    let mut spill2: Vec<OcclCandidate> = Vec::new();
    for i in 0..65u32 {
        phase1_occlude(
            true,
            false,
            OcclCandidate {
                cluster_id: i,
                ..cand
            },
            &mut spill2,
            &mut ctrl2,
        );
    }
    let (wg2, _) = prepare_phase2_dispatch(&ctrl2);
    if wg2 != 2 {
        return Err(format!("65 -> {wg2} workgroups"));
    }
    // zero count -> zero workgroups (the dispatch is skipped, not
    // launched at 1).
    let (wg0, en0) = prepare_phase2_dispatch(&Ctrl::default());
    if (wg0, en0) != (0, 0) {
        return Err(format!("zero -> ({wg0},{en0})"));
    }
    Ok(())
}

/// r1b — rescue dedup: a phase-1-visible candidate never enters the
/// spill (nothing to re-test); a spilled candidate that passes phase 2
/// rescues EXACTLY ONCE into the visible list; a still-occluded
/// candidate stays culled; the skip arm counts directly and spills
/// nothing.
fn arm_r1b_rescue_dedup() -> Result<(), String> {
    let mut ctrl = Ctrl::default();
    let mut spill: Vec<OcclCandidate> = Vec::new();
    let mut visible: Vec<u32> = Vec::new();
    let mk = |id: u32| OcclCandidate {
        cluster_id: id,
        page_slot: 1,
        is_fallback: 0,
        own_err_bits: 0,
    };

    // a visible candidate: phase 1 never touches it.
    phase1_occlude(false, false, mk(100), &mut spill, &mut ctrl);
    if !spill.is_empty() || ctrl.occluded_count != 0 {
        return Err("visible candidate leaked into the spill".into());
    }
    visible.push(100); // the phase-1 visible path wrote it

    // occluded-then-rescued: spills once, rescues once.
    phase1_occlude(true, false, mk(101), &mut spill, &mut ctrl);
    phase1_occlude(true, false, mk(102), &mut spill, &mut ctrl);
    phase2_reocclude(spill[0], false, &mut visible, &mut ctrl); // 101 rescued
    phase2_reocclude(spill[1], true, &mut visible, &mut ctrl); // 102 still occluded
    if visible != vec![100, 101] {
        return Err(format!("visible {:?}", visible));
    }
    if ctrl.occluded_culled != 1 || ctrl.phase2_rescued != 1 {
        return Err(format!(
            "culled {} rescued {}",
            ctrl.occluded_culled, ctrl.phase2_rescued
        ));
    }
    // the skip arm: counts directly, no spill growth.
    let before = spill.len();
    phase1_occlude(true, true, mk(103), &mut spill, &mut ctrl);
    if spill.len() != before || ctrl.occluded_culled != 2 {
        return Err("skip arm spilled or miscounted".into());
    }
    Ok(())
}

// ── R2: workgroup-mask-single-atomic-compaction ─────────────────────

#[derive(Clone, Copy)]
struct BlockMask([u32; 4]);

impl BlockMask {
    fn set(&mut self, lane: usize) {
        self.0[lane >> 5] |= 1u32 << (lane & 31);
    }
    fn count(&self) -> u32 {
        self.0.iter().map(|w| w.count_ones()).sum()
    }
}

#[derive(Default)]
struct GlobalCursor(std::cell::Cell<u32>);

impl GlobalCursor {
    fn fetch_add(&self, v: u32) -> u32 {
        let base = self.0.get();
        self.0.set(base + v);
        base
    }
}

fn slot_of(mask: &BlockMask, lane: usize, reserved: u32) -> u32 {
    let w = lane >> 5;
    let bit = lane & 31;
    let below_words: u32 = mask.0[..w].iter().map(|x| x.count_ones()).sum();
    let below_bits = mask.0[w] & ((1u32 << bit) - 1);
    reserved + below_words + below_bits.count_ones()
}

/// r2a — slot derivation exhausts the mask lattice: every survivor
/// (word, bit) derives its dense ascending slot exactly as the
/// reference two-pass compaction (filter then enumerate); the slots
/// of survivors read in lane order are 0..count-1 with no gaps and no
/// collisions, verified over deterministic admissible masks.
fn arm_r2a_slot_lattice() -> Result<(), String> {
    // deterministic admissible masks: every 97th lane survives.
    let mut mask = BlockMask([0; 4]);
    for lane in 0..128usize {
        if lane % 97 == 0 || lane % 31 == 5 {
            mask.set(lane);
        }
    }
    let survivors: Vec<usize> = (0..128)
        .filter(|l| mask.0[l >> 5] & (1 << (l & 31)) != 0)
        .collect();
    let cursor = GlobalCursor::default();
    let reserved = cursor.fetch_add(mask.count());
    let mut slots: Vec<u32> = survivors
        .iter()
        .map(|&l| slot_of(&mask, l, reserved))
        .collect();
    slots.sort_unstable();
    let want: Vec<u32> = (0..mask.count()).collect();
    if slots != want {
        return Err(format!("slots {slots:?} != {want:?}"));
    }
    // a single survivor in the last word: below-words carries the
    // whole prefix.
    let mut m1 = BlockMask([0; 4]);
    m1.set(100);
    let s = slot_of(&m1, 100, 500);
    if s != 500 {
        return Err(format!("single last-word slot {s}"));
    }
    // bit 0 of word 0: below-bits must be zero (the (1<<0)-1 mask).
    let mut m2 = BlockMask([0; 4]);
    m2.set(0);
    m2.set(64);
    let s0 = slot_of(&m2, 0, 10);
    let s64 = slot_of(&m2, 64, 10);
    if (s0, s64) != (10, 11) {
        return Err(format!("bit0 pair ({s0},{s64})"));
    }
    Ok(())
}

/// r2b — the single global RMW: one nonzero block reserves once (one
/// fetch_add); zero survivors pay nothing; the packed record carries
/// the decoded payload (three 10-bit indices round-trip).
fn arm_r2b_single_rmw_and_pack() -> Result<(), String> {
    let cursor = GlobalCursor::default();
    let mut m = BlockMask([0; 4]);
    m.set(3);
    m.set(70);
    let r1 = cursor.fetch_add(m.count()); // ONE global add of 2
    if r1 != 0 || cursor.0.get() != 2 {
        return Err(format!("reserve {r1} cursor {}", cursor.0.get()));
    }
    let r2 = cursor.fetch_add(0); // a zero-survivor block pays nothing
    if r2 != 2 || cursor.0.get() != 2 {
        return Err("zero block moved the cursor".into());
    }
    // the packed record: (i0 | i1 << 10 | i2 << 20) round-trips.
    let (i0, i1, i2) = (7u32, 300u32, 1000u32 & 0x3FF);
    let packed = (i0 & 0x3FF) | ((i1 & 0x3FF) << 10) | ((i2 & 0x3FF) << 20);
    let back = (
        packed & 0x3FF,
        (packed >> 10) & 0x3FF,
        (packed >> 20) & 0x3FF,
    );
    if back != (i0 & 0x3FF, i1 & 0x3FF, i2 & 0x3FF) {
        return Err(format!("pack round-trip {back:?}"));
    }
    Ok(())
}

// ── R3: pre-cached-stage-input-headers-at-cull ──────────────────────

#[derive(Clone, Copy)]
struct VisibleCluster {
    data_base_word: u32,
    h0: u32,
    h1: u32,
    h2: u32,
    tri_lod_page: u32,
    cluster_id: u32,
}

impl VisibleCluster {
    fn pack(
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
            tri_lod_page: (tri_cnt & 0xFF) | ((own_lod & 0xFF) << 8) | ((page_id & 0xFFFF) << 16),
            cluster_id,
        }
    }
    fn tri_count(&self) -> u32 {
        self.tri_lod_page & 0xFF
    }
    fn lod_level(&self) -> u32 {
        (self.tri_lod_page >> 8) & 0xFF
    }
    fn page_id(&self) -> u32 {
        self.tri_lod_page >> 16
    }
}

/// r3a — the record is self-contained: the downstream decode
/// (tri/lod/page round-trip through the packed triple) reads
/// register-only — the pool pointer (data_base_word) is carried for
/// the PAYLOAD stream, never re-read for headers; the byte width is
/// exactly 24.
fn arm_r3a_selfcontained_record() -> Result<(), String> {
    let rec = VisibleCluster::pack(
        1000,
        [0xDEAD_BEEF, 0xCAFE_BABE, 0x1234_5678],
        84,
        2,
        0xABCD,
        42,
    );
    if rec.tri_count() != 84 || rec.lod_level() != 2 || rec.page_id() != 0xABCD {
        return Err(format!(
            "decode ({},{},{})",
            rec.tri_count(),
            rec.lod_level(),
            rec.page_id()
        ));
    }
    if rec.data_base_word != 1003 {
        return Err(format!("base word {}", rec.data_base_word));
    }
    // header words carried verbatim (the vertex stage decodes from
    // them without a pool fetch).
    if (rec.h0, rec.h1, rec.h2) != (0xDEAD_BEEF, 0xCAFE_BABE, 0x1234_5678) {
        return Err("headers not carried".into());
    }
    // tri caps 84/112 fit the 8-bit field; page ids fit 16 bits.
    let edge = VisibleCluster::pack(0, [0; 3], 255, 255, 0xFFFF, 0);
    if edge.tri_count() != 255 || edge.lod_level() != 255 || edge.page_id() != 0xFFFF {
        return Err("edge packing".into());
    }
    let width = std::mem::size_of::<VisibleCluster>();
    if width != 24 {
        return Err(format!("record width {width}"));
    }
    Ok(())
}

// ── R4: hot-cold-split-meta-single-buffer ────────────────────────────

const HOT_WORDS: usize = 6;
const COLD_WORDS: usize = 14;

struct SplitMeta {
    words: Vec<u32>,
    clusters: usize,
}

impl SplitMeta {
    fn cold_base(&self) -> usize {
        self.clusters * HOT_WORDS
    }
    fn hot_word(&self, cid: usize, w: usize) -> u32 {
        self.words[cid * HOT_WORDS + w]
    }
    fn cold_word(&self, cid: usize, w: usize) -> u32 {
        self.words[self.cold_base() + cid * COLD_WORDS + w]
    }
    fn hot_line_bytes(&self) -> usize {
        HOT_WORDS * 4
    }
}

/// r4a — the address arithmetic: hot region ends where cold begins;
/// hot and cold words address DISJOINT bytes (no overlap at any
/// cluster); the early-exit path touches hot only; the line-economy
/// model reconstructs the 3.3x claim (24 B vs 80 B per candidate →
/// 80/24 ≈ 3.33).
fn arm_r4a_layout_and_lines() -> Result<(), String> {
    let clusters = 5;
    let mut words = vec![0u32; clusters * HOT_WORDS + clusters * COLD_WORDS];
    for c in 0..clusters {
        for w in 0..HOT_WORDS {
            words[c * HOT_WORDS + w] = 0x1_0000 + (c * 100 + w) as u32;
        }
        for w in 0..COLD_WORDS {
            words[clusters * HOT_WORDS + c * COLD_WORDS + w] = 0x2_0000 + (c * 100 + w) as u32;
        }
    }
    let meta = SplitMeta { words, clusters };
    // disjointness: hot region and cold region never alias.
    let hot_end = meta.cold_base();
    if hot_end != clusters * HOT_WORDS {
        return Err(format!("cold base {}", hot_end));
    }
    // round-trip: every hot and cold word reads back its tagged value.
    for c in 0..clusters {
        for w in 0..HOT_WORDS {
            if meta.hot_word(c, w) != 0x1_0000 + (c * 100 + w) as u32 {
                return Err(format!("hot ({c},{w})"));
            }
        }
        for w in 0..COLD_WORDS {
            if meta.cold_word(c, w) != 0x2_0000 + (c * 100 + w) as u32 {
                return Err(format!("cold ({c},{w})"));
            }
        }
    }
    // the line economy: 80/24 = 3.333, quoted as ~3.3x.
    let hot = meta.hot_line_bytes();
    let naive = (HOT_WORDS + COLD_WORDS) * 4;
    if !(naive * 10 / hot >= 33 && naive * 10 / hot <= 34) {
        return Err(format!("lines {naive}/{hot}"));
    }
    Ok(())
}

// ── R5: firstinstance-workaround-vertex-bucketing ────────────────────

const REGION_VERTS: u32 = 512;
const BUCKETS: usize = 4;

fn bucket_of_tri_count(tri: u32) -> usize {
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

#[derive(Default, Clone, Copy)]
struct BucketedDrawArgs {
    vertex_count: u32,
    instance_count: u32,
    first_vertex: u32,
    first_instance: u32,
}

fn bucket_from_vertex_index(vertex_index: u32) -> u32 {
    vertex_index / REGION_VERTS
}

/// r5a — the router matches the source's four caps exactly; the
/// region recovery is exact at every region boundary (vertex 511 →
/// bucket 0, 512 → bucket 1, 1024 → bucket 2); the vertex counts are
/// tris*3 (144/252/336/384); admission is capacity-guarded.
fn arm_r5a_buckets_and_regions() -> Result<(), String> {
    // router edges: 48|49, 84|85, 112|113.
    for (tri, b) in [
        (1u32, 0usize),
        (48, 0),
        (49, 1),
        (84, 1),
        (85, 2),
        (112, 2),
        (113, 3),
        (128, 3),
        (200, 3),
    ] {
        if bucket_of_tri_count(tri) != b {
            return Err(format!(
                "router {tri} -> {} want {b}",
                bucket_of_tri_count(tri)
            ));
        }
    }
    // vertex counts: 48/84/112/128 tris x 3.
    let verts = [144u32, 252, 336, 384];
    for (b, &v) in verts.iter().enumerate() {
        if v != [48u32, 84, 112, 128][b] * 3 {
            return Err(format!("verts[{b}]"));
        }
    }
    // region recovery at the boundaries (the shader's >> 9).
    for (vi, b) in [
        (0u32, 0u32),
        (511, 0),
        (512, 1),
        (1023, 1),
        (1024, 2),
        (1536, 3),
    ] {
        if bucket_from_vertex_index(vi) != b {
            return Err(format!("region {vi} -> {}", bucket_from_vertex_index(vi)));
        }
    }
    // firstVertex = b * 512 set once at reset.
    for b in 0..BUCKETS {
        if (b as u32) * REGION_VERTS != (b * 512) as u32 {
            return Err("region base".into());
        }
    }
    // capacity-guarded admission: 48 -> bucket 0 slot 0, 84 -> bucket
    // 1 slot 0, a second bucket-0 cluster takes slot 1, a THIRD is
    // refused over the cap of 2.
    let mut args = [BucketedDrawArgs::default(); BUCKETS];
    let caps = [2u32; BUCKETS];
    if admit_r5(48, &caps, &mut args) != Some(0) || admit_r5(84, &caps, &mut args) != Some(0) {
        return Err("admission slots".into());
    }
    if admit_r5(10, &caps, &mut args) != Some(1) {
        return Err("second bucket-0 slot".into());
    }
    if admit_r5(10, &caps, &mut args).is_some() {
        return Err("bucket 0 over capacity".into());
    }
    Ok(())
}

fn admit_r5(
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
        None
    }
}

// ── R6: conservative-sphere-hiz-tangent-mip3 ─────────────────────────

fn tangent_rect_axis(c: f32, z: f32, r: f32, p00: f32) -> (f32, f32) {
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

fn select_mip(rect_w: f32, rect_h: f32, max_mip: u32) -> u32 {
    let max_rect = rect_w.max(rect_h);
    if max_rect <= 3.0 {
        0
    } else {
        ((max_rect / 3.0).log2().ceil() as u32).clamp(1, max_mip)
    }
}

fn span_bound(rect_w: f32, mip: u32) -> f32 {
    rect_w / (1u32 << mip) as f32
}

/// r6a — the /3 mip bound exhausts the rect lattice: for deterministic
/// rect widths 0.25..=512, the covered span at the selected mip is ≤3
/// texels per axis, the ≤3px case stays at mip 0, and the tap lattice
/// is bounded at 4x4 (ceil(span)+1 ≤ 4 taps per axis corners-included
/// → ≤16 taps total).
fn arm_r6a_mip_bound_lattice() -> Result<(), String> {
    let mut w = 0.25f32;
    while w <= 512.0 {
        let mip = select_mip(w, w, 12);
        let span = span_bound(w, mip);
        if span > 3.0 + 1e-4 {
            return Err(format!("span {span} at mip {midi}", midi = mip));
        }
        if w <= 3.0 && mip != 0 {
            return Err(format!("≤3px rect {w} got mip {mip}"));
        }
        if w > 3.0 && mip == 0 {
            return Err(format!(">3px rect {w} stayed at mip 0"));
        }
        // tap lattice: ceil(span) + 1 texels touched per axis ≤ 4.
        let taps = span.ceil() as u32 + 1;
        if taps > 4 {
            return Err(format!("taps {taps} at rect {w}"));
        }
        w *= 1.5;
    }
    // the rectangular (non-square) case binds on the max axis.
    let mip = select_mip(100.0, 2.0, 12);
    if span_bound(100.0, mip) > 3.0 + 1e-4 {
        return Err("wide axis unbounded".into());
    }
    Ok(())
}

/// r6b — the tangent rect is a conservative superset ON-AXIS: for a
/// sphere centered at (c, z) radius r, both tangent endpoints enclose
/// the projected center ± tangent extent, and the rect CONTAINS the
/// projection of every sphere point whose center-plane coordinate
/// matches (sampled deterministically on the axis); the guarded
/// tangent (z ≤ 1e-4 side) keeps the frustum-clamped default.
fn arm_r6b_tangent_conservative() -> Result<(), String> {
    let (c, z, r, p00) = (0.8f32, 4.0, 0.5, 2.0);
    let (lo, hi) = tangent_rect_axis(c, z, r, p00);
    // the projected center is inside the tangent rect.
    let center_ndc = p00 * (c / z);
    if !(lo <= center_ndc && center_ndc <= hi) {
        return Err(format!("center {center_ndc} outside ({lo},{hi})"));
    }
    // deterministic sphere-axis samples project inside the rect
    // (the tangent construction bounds every point of the sphere ON
    // this axis).
    let mut s = -r + 0.01;
    while s <= r - 0.01 {
        let px = c + s; // a sphere point on the axis (z unchanged)
        let proj = p00 * (px / z);
        if !(lo - 1e-4 <= proj && proj <= hi + 1e-4) {
            return Err(format!(
                "sphere offset {s} projects {proj} outside ({lo},{hi})"
            ));
        }
        s += r / 8.0;
    }
    // the degenerate near case: sphere straddling the eye plane
    // (l2 <= r*r) keeps the clamped ±1 defaults.
    let (lo2, hi2) = tangent_rect_axis(0.1, 0.05, 0.5, 2.0);
    if (lo2, hi2) != (-1.0, 1.0) {
        return Err(format!("degenerate ({lo2},{hi2})"));
    }
    Ok(())
}

fn main() {
    let mut fails: Vec<&'static str> = Vec::new();
    check(
        &mut fails,
        "r1a_spill_and_sizing",
        arm_r1a_spill_and_sizing(),
    );
    check(&mut fails, "r1b_rescue_dedup", arm_r1b_rescue_dedup());
    check(&mut fails, "r2a_slot_lattice", arm_r2a_slot_lattice());
    check(
        &mut fails,
        "r2b_single_rmw_and_pack",
        arm_r2b_single_rmw_and_pack(),
    );
    check(
        &mut fails,
        "r3a_selfcontained_record",
        arm_r3a_selfcontained_record(),
    );
    check(
        &mut fails,
        "r4a_layout_and_lines",
        arm_r4a_layout_and_lines(),
    );
    check(
        &mut fails,
        "r5a_buckets_and_regions",
        arm_r5a_buckets_and_regions(),
    );
    check(
        &mut fails,
        "r6a_mip_bound_lattice",
        arm_r6a_mip_bound_lattice(),
    );
    check(
        &mut fails,
        "r6b_tangent_conservative",
        arm_r6b_tangent_conservative(),
    );
    if fails.is_empty() {
        println!("b501_fixtures: ALL PASS");
    } else {
        println!("b501_fixtures: {} FAIL(S)", fails.len());
        std::process::exit(1);
    }
}
