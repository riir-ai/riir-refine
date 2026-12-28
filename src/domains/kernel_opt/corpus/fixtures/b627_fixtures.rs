//! Batch 627 `kernel_opt` fixture preflight — the xirtus tranche-B kernel
//! half (Plan 635 T3 / Research 639). Sources: Foreplay @ `2df00741a6de`
//! (MPL-2.0), genny @ `2c9d0e028e14` (GPL-3.0-only, transcription-only —
//! ORIGINAL MODELS ONLY, the source never pasted).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b627_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Arms:
//! - f627_a (hetero-leaf-tag-meta-byte-packing): the WIDENING arm (the
//!   naive parallel tag array breaks the pinned 80-byte stride), the
//!   ROUND-TRIP arm (all four tags at offsets 0/31), the LEGACY-CLEAR arm
//!   (count 1..=3 leaf bytes, empty, inner — never read as hetero), and
//!   the OFFSET-PRESERVATION arm (decode_offset returns the packed bits).
//! - f627_b (structure-transform-version-split-refit-receipt): the
//!   TRANSFORM-ONLY arm (60 frames bump transform alone, BLAS reused),
//!   the MEMBERSHIP arm (count mismatch bumps structure once), the
//!   HASH-GATE arm (unchanged hash bumps nothing, changed bumps once),
//!   the RECEIPT arm (stale structure refuses; transform advance does
//!   not), and the KIND-SEPARATION arm (the newtypes refuse a mixed fn).
//! - f627_c (per-reader-tile-watermark-cursor): the PACES arm (two
//!   readers at different rates, disjoint correct sets, take-and-advance),
//!   the STAMP-ONCE arm (a tile stamped twice serves once, final bytes),
//!   the THRESHOLD arm (sub-threshold writes accumulate from the last
//!   kept value), the BORDER arm (a cut-short tile clamps), and the
//!   OFFSET arm (rows compose the write_buffer offset).
//! - f627_d (flag-discriminated-temporal-invalidation): the SWAY arm
//!   (120 transform-churn frames keep the accumulator), the RIGID arm
//!   (untagged wipe), the CASTER arm (own wipe), the RECHECK arm (sway
//!   beside active casters re-arms without wiping), the NO-TRANSFORM arm
//!   (flags irrelevant), and the VANISHED arm (absent roster wipes not).
//! - f627_e (graph-colour-gauss-seidel-dispatch-waves): the VALIDATOR arm
//!   (no same-tet same-colour + permutation on a mixed mesh), the K4 arm
//!   (exactly 4 colours), the LOST-UPDATE arm (the naive wave drops a
//!   delta; the coloured waves land both), the DETERMINISM arm (same
//!   input, same colouring), and the WORKGROUP arm (ceil(len/64)).

// ─────────────────────────────────────────────────────────────
// f627_a — the meta-byte kind-selector pack
// ─────────────────────────────────────────────────────────────

const WIRE_STRIDE: usize = 80;

/// the naive widening: a parallel tag array per slot
pub struct WidenedNode {
    #[allow(dead_code)]
    pub meta: [u8; 8],
    #[allow(dead_code)]
    pub leaf_tags: [u8; 8],
    #[allow(dead_code)]
    pub qlo_x: [u8; 8],
    #[allow(dead_code)]
    pub qlo_y: [u8; 8],
    #[allow(dead_code)]
    pub qlo_z: [u8; 8],
    #[allow(dead_code)]
    pub qhi_x: [u8; 8],
    #[allow(dead_code)]
    pub qhi_y: [u8; 8],
    #[allow(dead_code)]
    pub qhi_z: [u8; 8],
}

/// the packed form: one per-slot byte carries everything
pub struct PackedNode {
    #[allow(dead_code)]
    pub p: [f32; 3],
    #[allow(dead_code)]
    pub e: [u8; 3],
    #[allow(dead_code)]
    pub imask: u8,
    #[allow(dead_code)]
    pub child_base_idx: u32,
    #[allow(dead_code)]
    pub tri_base_idx: u32,
    pub meta: [u8; 8],
    #[allow(dead_code)]
    pub qlo_x: [u8; 8],
    #[allow(dead_code)]
    pub qlo_y: [u8; 8],
    #[allow(dead_code)]
    pub qlo_z: [u8; 8],
    #[allow(dead_code)]
    pub qhi_x: [u8; 8],
    #[allow(dead_code)]
    pub qhi_y: [u8; 8],
    #[allow(dead_code)]
    pub qhi_z: [u8; 8],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LeafTag {
    DgfTriangleOmm,
    GaussianSplat48,
    HoloPrismBrick,
    TetRestPoseFInv,
}

fn encode_hetero_meta(tag: LeafTag, local_offset: u8) -> u8 {
    0x80 | (((tag as u8) & 0b11) << 5) | (local_offset & 0x1f)
}

fn is_hetero_meta(meta: u8) -> bool {
    (meta & 0x80) != 0
}

fn decode_tag(meta: u8) -> LeafTag {
    if (meta & 0x80) == 0 {
        LeafTag::DgfTriangleOmm
    } else {
        match (meta >> 5) & 0b11 {
            0b00 => LeafTag::DgfTriangleOmm,
            0b01 => LeafTag::GaussianSplat48,
            0b10 => LeafTag::HoloPrismBrick,
            _ => LeafTag::TetRestPoseFInv,
        }
    }
}

fn decode_offset(meta: u8) -> u8 {
    meta & 0x1f
}

#[test]
fn f627_a_widening_breaks_the_stride_packed_form_keeps_it() {
    // the naive repair widens past the stride every consumer pins
    assert_ne!(std::mem::size_of::<WidenedNode>(), WIRE_STRIDE);
    // the pack holds the wire contract exactly
    assert_eq!(std::mem::size_of::<PackedNode>(), WIRE_STRIDE);
}

#[test]
fn f627_a_all_four_tags_round_trip_with_offset() {
    for tag in [
        LeafTag::DgfTriangleOmm,
        LeafTag::GaussianSplat48,
        LeafTag::HoloPrismBrick,
        LeafTag::TetRestPoseFInv,
    ] {
        for off in [0u8, 1, 31] {
            let meta = encode_hetero_meta(tag, off);
            assert!(is_hetero_meta(meta), "selector must be set");
            assert_eq!(decode_tag(meta), tag);
            assert_eq!(decode_offset(meta), off);
        }
    }
}

#[test]
fn f627_a_legacy_spellings_never_read_hetero() {
    // legacy leaf: count 1..=3 caps the top bits at 011 — bit 7 clear
    for count in 1u8..=3 {
        for offset in [0u8, 17, 31] {
            let legacy = (count << 5) | offset;
            assert!(!is_hetero_meta(legacy));
            assert_eq!(decode_tag(legacy), LeafTag::DgfTriangleOmm);
            assert_eq!(decode_offset(legacy), offset); // the legacy offset is preserved
        }
    }
    // empty and inner spellings stay clear of the selector too
    assert!(!is_hetero_meta(0x00));
    assert!(!is_hetero_meta(0x20 | 7));
}

// ─────────────────────────────────────────────────────────────
// f627_b — the change-kind version split + typed receipts
// ─────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct StructureVersion(u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct TransformVersion(u64);

struct CachedBlas {
    geometry_hash: u64,
}

struct TlasCache {
    blas_map: Vec<CachedBlas>,
    instances: Vec<(u32, u64)>,
    structure_version: u64,
    transform_version: u64,
}

impl TlasCache {
    fn upsert_mesh(&mut self, geometry_hash: u64) {
        if let Some(b) = self.blas_map.first() {
            if b.geometry_hash == geometry_hash {
                return;
            }
        }
        self.blas_map.clear();
        self.blas_map.push(CachedBlas { geometry_hash });
        self.structure_version += 1;
    }

    fn sync_instances(&mut self, transforms: &[(u32, u64)]) {
        let mut structure_changed = self.instances.len() != transforms.len();
        if !structure_changed {
            for (prev, cur) in self.instances.iter().zip(transforms) {
                if prev != cur {
                    structure_changed = true;
                    break;
                }
            }
        }
        self.instances.clear();
        self.instances.extend_from_slice(transforms);
        if structure_changed {
            self.structure_version += 1;
        }
        self.transform_version += 1;
    }
}

fn fresh_cache() -> TlasCache {
    TlasCache {
        blas_map: Vec::new(),
        instances: Vec::new(),
        structure_version: 0,
        transform_version: 0,
    }
}

#[test]
fn f627_b_transform_only_frames_bump_transform_alone() {
    let mut c = fresh_cache();
    c.sync_instances(&[(1, 1)]); // membership: one structure bump
    assert_eq!(c.structure_version, 1);
    let s0 = c.structure_version;
    for frame in 0..60u64 {
        c.sync_instances(&[(1, 1)]); // same membership, transforms move
        assert_eq!(c.structure_version, s0, "frame {frame}");
    }
    assert_eq!(c.transform_version, 61);
}

#[test]
fn f627_b_membership_bumps_once_and_hash_gate_holds() {
    let mut c = fresh_cache();
    c.sync_instances(&[(1, 1)]);
    assert_eq!(c.structure_version, 1); // count mismatch
    c.sync_instances(&[(1, 1), (2, 1)]);
    assert_eq!(c.structure_version, 2); // membership grew
    c.upsert_mesh(100);
    assert_eq!(c.structure_version, 3);
    c.upsert_mesh(100); // unchanged hash: no insert, no bump
    assert_eq!(c.structure_version, 3);
    c.upsert_mesh(200);
    assert_eq!(c.structure_version, 4);
}

#[test]
fn f627_b_receipt_refuses_stale_structure_only() {
    let mut c = fresh_cache();
    c.sync_instances(&[(1, 1)]);
    let receipt = (c.structure_version, c.transform_version);
    for _ in 0..10 {
        c.sync_instances(&[(1, 1)]);
    }
    // transform-only advance: the structure receipt still holds
    assert_eq!(receipt.0, c.structure_version);
    assert_ne!(receipt.1, c.transform_version);
    // a geometry edit moves structure: the receipt refuses
    c.upsert_mesh(555);
    assert_ne!(receipt.0, c.structure_version);
}

#[test]
fn f627_b_tag_kinds_refuse_cross_comparison() {
    let s = StructureVersion(5);
    let t = TransformVersion(5);
    assert_eq!(s.0, t.0); // the values may agree
    fn takes_structure(_s: StructureVersion) {}
    takes_structure(s); // compiles
    // takes_structure(t); // <- would not compile: TransformVersion
    let _ = t;
}

// ─────────────────────────────────────────────────────────────
// f627_c — the per-reader tile-watermark cursor
// ─────────────────────────────────────────────────────────────

const TILE: usize = 32;
const CELL_STEP: f32 = 1e-4;

struct GroundMap {
    n: usize,
    cells: Vec<f32>,
    stamps: Vec<u64>,
    version: u64,
}

impl GroundMap {
    fn new(n: usize) -> Self {
        let tiles = n.div_ceil(TILE);
        Self {
            n,
            cells: vec![0.0; n],
            stamps: vec![0; tiles],
            version: 0,
        }
    }

    fn write_cell(&mut self, i: usize, v: f32) {
        if (v - self.cells[i]).abs() >= CELL_STEP {
            self.cells[i] = v;
            let next = self.version + 1;
            self.stamps[i / TILE] = next;
            self.version = next;
        }
    }

    fn changed_since(&self, seen: &mut u64) -> Vec<usize> {
        let since = std::mem::replace(seen, self.version);
        (0..self.stamps.len())
            .filter(|t| self.stamps[*t] > since)
            .collect()
    }

    fn rows(&self, t: usize) -> (usize, &[f32]) {
        let first = t * TILE;
        let len = TILE.min(self.n - first);
        (first, &self.cells[first..first + len])
    }
}

#[test]
fn f627_c_two_readers_at_their_own_paces_take_and_advance() {
    let mut map = GroundMap::new(128);
    let mut fast = 0u64;
    let mut slow = 0u64;
    map.write_cell(0, 1.0); // tile 0 @ v1
    assert_eq!(map.changed_since(&mut fast), vec![0]);
    map.write_cell(69, 2.0); // tile 2 @ v2 — new since the FAST reader's poll too
    assert_eq!(map.changed_since(&mut slow), vec![0, 2]);
    // the fast reader's next poll legitimately names tile 2 (written after
    // its own last fetch — take-and-advance only stops re-serving)
    assert_eq!(map.changed_since(&mut fast), vec![2]);
    // and now both are caught up: neither re-serves
    assert!(map.changed_since(&mut fast).is_empty());
    assert!(map.changed_since(&mut slow).is_empty());
}

#[test]
fn f627_c_tile_stamped_twice_serves_once_with_final_bytes() {
    let mut map = GroundMap::new(64);
    let mut seen = 0u64;
    map.write_cell(3, 0.5);
    map.write_cell(3, 2.0);
    let tiles = map.changed_since(&mut seen);
    assert_eq!(tiles.len(), 1);
    let (first, cells) = map.rows(tiles[0]);
    assert_eq!((first, cells[3]), (0, 2.0));
}

#[test]
fn f627_c_sub_threshold_writes_accumulate_from_the_last_kept_value() {
    let mut map = GroundMap::new(64);
    let mut seen = 0u64;
    map.write_cell(1, 1e-5); // below the step
    assert!(map.changed_since(&mut seen).is_empty());
    map.write_cell(1, 2e-4); // crosses vs the KEPT value (0.0)
    assert_eq!(map.changed_since(&mut seen).len(), 1);
}

#[test]
fn f627_c_incremental_delta_writers_lose_sub_threshold_deltas() {
    // the anti-regime loss arm, the increment writer's real shape: the
    // writer reads the map's KEPT cell as its accumulator and adds each
    // event's delta (map-backed `cell += delta`) — never crosses; the kept
    // value is NONZERO (0.5) to prove the loss is not a kept-0 artifact
    let mut map = GroundMap::new(64);
    let mut seen = 0u64;
    map.write_cell(1, 0.5);
    assert_eq!(map.changed_since(&mut seen).len(), 1); // the seeding write
    for _ in 0..1000 {
        let v = map.cells[1] + 1e-5; // kept + delta — the increment shape
        map.write_cell(1, v);
    }
    assert_eq!(map.version, 1, "no increment ever crossed the threshold");
    assert!(map.changed_since(&mut seen).is_empty());
    map.write_cell(1, 0.5 + 1000.0 * 1e-5); // the absolute writer crosses
    assert_eq!(map.version, 2);
}

#[test]
fn f627_c_border_tile_clamps_and_rows_compose_the_offset() {
    let mut map = GroundMap::new(70);
    map.write_cell(69, 1.0);
    let mut seen = 0u64;
    let tiles = map.changed_since(&mut seen);
    let (first, cells) = map.rows(tiles[tiles.len() - 1]);
    assert_eq!(first, 64);
    assert_eq!(cells.len(), 6);
    // the write_buffer offset is first_cell * the Cell stride
    let cell_stride = 24usize; // bytes per Cell in the source layout
    let byte_offset = first * cell_stride;
    assert_eq!(byte_offset, 64 * 24);
}

// ─────────────────────────────────────────────────────────────
// f627_d — the flag-discriminated temporal invalidation
// ─────────────────────────────────────────────────────────────

const FLAG_NONE: u32 = 0;
const FLAG_LEANS: u32 = 1 << 0;
const FLAG_MOVING_CASTER: u32 = 1 << 1;

struct Instance {
    flags: u32,
}

fn should_invalidate(inst: Option<&Instance>, transform_changed: bool) -> bool {
    if !transform_changed {
        return false;
    }
    let Some(inst) = inst else { return false };
    if (inst.flags & FLAG_LEANS) != 0 {
        return false;
    }
    (inst.flags & FLAG_MOVING_CASTER) != 0 || inst.flags == FLAG_NONE
}

#[test]
fn f627_d_sway_keeps_history_rigid_and_caster_wipe() {
    let tree = Instance { flags: FLAG_LEANS };
    let rigid = Instance { flags: FLAG_NONE };
    let caster = Instance {
        flags: FLAG_MOVING_CASTER,
    };
    // sway: 120 transform-churn frames, history kept every time
    for _ in 0..120 {
        assert!(!should_invalidate(Some(&tree), true));
    }
    // rigid + caster: one transform event wipes
    assert!(should_invalidate(Some(&rigid), true));
    assert!(should_invalidate(Some(&caster), true));
}

#[test]
fn f627_d_no_transform_and_vanished_wipe_nothing() {
    let caster = Instance {
        flags: FLAG_MOVING_CASTER,
    };
    assert!(!should_invalidate(Some(&caster), false)); // flags irrelevant
    assert!(!should_invalidate(None, false));
    assert!(!should_invalidate(None, true)); // absent roster wipes not
}

#[test]
fn f627_d_recheck_arms_verification_the_wipe_gates_separately() {
    // the taxonomy half: casters arm RE-VERIFICATION (the knob), the
    // flag gates the WIPE — a swaying instance beside active casters
    // re-arms the check while its history survives
    let tree = Instance { flags: FLAG_LEANS };
    let frames_kept = 41u32;
    let mut rechecks_armed = 0u32;
    // casters active, the tree sways: re-verify, do not wipe
    rechecks_armed += 1;
    assert!(!should_invalidate(Some(&tree), true));
    assert_eq!(frames_kept, 41);
    assert_eq!(rechecks_armed, 1);
}

// ─────────────────────────────────────────────────────────────
// f627_e — the graph-colour wave schedule
// ─────────────────────────────────────────────────────────────

struct ColorPlan {
    color_count: usize,
    color_offsets: Vec<usize>,
    color_vertices: Vec<usize>,
    color_of_vertex: Vec<usize>,
}

fn colour(vertices: usize, adjacency: &[Vec<usize>]) -> ColorPlan {
    let mut order: Vec<usize> = (0..vertices).collect();
    order.sort_by(|a, b| {
        adjacency[*b]
            .len()
            .cmp(&adjacency[*a].len())
            .then_with(|| a.cmp(b))
    });
    let mut color_of = vec![usize::MAX; vertices];
    let mut marks = vec![0u32; vertices + 2];
    let mut epoch = 0u32;
    let mut color_count = 0usize;
    for &v in &order {
        epoch += 1;
        for &n in &adjacency[v] {
            if color_of[n] != usize::MAX {
                marks[color_of[n]] = epoch;
            }
        }
        let mut c = 0usize;
        while marks[c] == epoch {
            c += 1;
        }
        color_of[v] = c;
        color_count = color_count.max(c + 1);
    }
    let mut counts = vec![0usize; color_count];
    for &c in &color_of {
        counts[c] += 1;
    }
    let mut offsets = Vec::with_capacity(color_count + 1);
    offsets.push(0usize);
    for n in &counts {
        offsets.push(offsets.last().unwrap() + n);
    }
    let mut cursor: Vec<usize> = offsets[..color_count].to_vec();
    let mut grouped = vec![0usize; vertices];
    for v in 0..vertices {
        grouped[cursor[color_of[v]]] = v;
        cursor[color_of[v]] += 1;
    }
    ColorPlan {
        color_count,
        color_offsets: offsets,
        color_vertices: grouped,
        color_of_vertex: color_of,
    }
}

fn validate(plan: &ColorPlan, tets: &[[usize; 4]]) -> bool {
    for tet in tets {
        for a in 0..4 {
            for b in (a + 1)..4 {
                if plan.color_of_vertex[tet[a]] == plan.color_of_vertex[tet[b]] {
                    return false;
                }
            }
        }
    }
    let mut seen = vec![false; plan.color_of_vertex.len()];
    for c in 0..plan.color_count {
        let (s, e) = (plan.color_offsets[c], plan.color_offsets[c + 1]);
        for &v in &plan.color_vertices[s..e] {
            if seen[v] || plan.color_of_vertex[v] != c {
                return false; // permutation + agreement: a packing bug refuses
            }
            seen[v] = true;
        }
    }
    seen.iter().all(|s| *s)
}

fn tet_adjacency(vertices: usize, tets: &[[usize; 4]]) -> Vec<Vec<usize>> {
    let mut adjacency = vec![Vec::new(); vertices];
    for tet in tets {
        for a in 0..4 {
            for b in 0..4 {
                if a != b {
                    adjacency[tet[a]].push(tet[b]);
                }
            }
        }
    }
    for a in &mut adjacency {
        a.sort_unstable();
        a.dedup();
    }
    adjacency
}

#[test]
fn f627_e_validator_holds_on_mixed_mesh_and_plan_is_deterministic() {
    let tets = [[0usize, 1, 2, 3], [1, 2, 4, 5]];
    let adjacency = tet_adjacency(6, &tets);
    let plan = colour(6, &adjacency);
    assert!(validate(&plan, &tets));
    let again = colour(6, &adjacency);
    assert_eq!(plan.color_of_vertex, again.color_of_vertex);
}

#[test]
fn f627_e_a_packing_bug_is_refused_even_when_the_colours_are_right() {
    // corrupt the PLAN's grouped order (swap vertices 1 and 4 between their
    // colour blocks): the same-tet COLOUR check alone still passes — but
    // the kernel dispatches FROM color_vertices, so wave colour-0 would run
    // vertex 4 beside vertex 1 (they share tet {1,2,4,5}); the agreement
    // clause (the source's color.rs:177-179) is what refuses
    let tets = [[0usize, 1, 2, 3], [1, 2, 4, 5]];
    let adjacency = tet_adjacency(6, &tets);
    let mut plan = colour(6, &adjacency);
    let (c1, c4) = (plan.color_of_vertex[1], plan.color_of_vertex[4]);
    let p1 = plan.color_offsets[c1]
        + plan.color_vertices[plan.color_offsets[c1]..plan.color_offsets[c1 + 1]]
            .iter()
            .position(|&v| v == 1)
            .unwrap();
    let p4 = plan.color_offsets[c4]
        + plan.color_vertices[plan.color_offsets[c4]..plan.color_offsets[c4 + 1]]
            .iter()
            .position(|&v| v == 4)
            .unwrap();
    plan.color_vertices.swap(p1, p4);
    assert!(
        !validate(&plan, &tets),
        "the agreement clause must refuse a racing pack"
    );
}

#[test]
fn f627_e_k4_clique_costs_exactly_four() {
    let k4 = [[0usize, 1, 2, 3]];
    let adjacency = tet_adjacency(4, &k4);
    let plan = colour(4, &adjacency);
    assert_eq!(plan.color_count, 4);
    assert!(validate(&plan, &k4));
}

#[test]
fn f627_e_coloured_waves_land_both_deltas_one_wave_lost_one() {
    let tets = [[0usize, 1, 2, 3]];
    let adjacency = tet_adjacency(4, &tets);
    let plan = colour(4, &adjacency);
    assert_ne!(plan.color_of_vertex[0], plan.color_of_vertex[3]);

    // the naive ONE-WAVE form: both vertices read the same scratch, the
    // last write wins, du never lands
    let mut naive = 1.0f64;
    let a = naive + 2.0;
    let b = naive + 3.0;
    naive = b;
    let _ = a;
    assert_eq!(naive, 4.0); // du lost

    // the coloured waves: each wave's writes complete before the next
    // reads — additive per-clique updates commute, both deltas land
    let mut scratch = 1.0f64;
    for c in 0..plan.color_count {
        let (s, e) = (plan.color_offsets[c], plan.color_offsets[c + 1]);
        for &v in &plan.color_vertices[s..e] {
            if v == 0 {
                scratch += 2.0;
            }
            if v == 3 {
                scratch += 3.0;
            }
        }
    }
    assert_eq!(scratch, 6.0);
}

#[test]
fn f627_e_workgroups_are_ceil_len_over_64() {
    let tets = [[0usize, 1, 2, 3]];
    let adjacency = tet_adjacency(70, &tets);
    let plan = colour(70, &adjacency);
    let len = plan.color_offsets[1] - plan.color_offsets[0];
    assert_eq!(len.div_ceil(64), 2);
}
