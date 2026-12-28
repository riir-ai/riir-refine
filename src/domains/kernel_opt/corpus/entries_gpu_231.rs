//! Entries slice — Batch 627 (2026-12-29): the xirtus-stack tranche-B `kernel_opt`
//! half (Plan 635 T3 / Research 639 the controlling record — distill program
//! verdict gate session `e807c7a8` r2 AGREE; ledger `.issues/314`). Sources:
//! xirtus Foreplay @ `2df00741a6de` (MPL-2.0 — `sexos_gpu.rs`, `rays_house/mod.rs`,
//! `wavefront_restir.rs`, `foreplay-ground/lib.rs`) and xirtus genny @
//! `2c9d0e028e14` (GPL-3.0-only, transcription-only — original Rust models, the
//! source never pasted). FIVE rules + ONE count-neutral face folded on its
//! owner (`gpu_04` `slot-offset-partial-buffer-write`, the ground-map tile band)
//! in the same commit; every quote byte-verified at the pins 2026-12-28. All
//! five NotBenchable-by-platform (GPU upload/dispatch lanes the validator
//! prices neither; the Batch-136 lane). Fixture preflight:
//! `corpus/fixtures/b627_fixtures.rs`, debug AND -O.

use crate::domains::kernel_opt::corpus::KernelRule;

/// Data table, not logic.
#[must_use]
pub fn entries() -> Vec<KernelRule> {
    vec![
        hetero_leaf_tag_meta_byte_packing(),
        per_reader_tile_watermark_cursor(),
        structure_transform_version_split_refit_receipt(),
        flag_discriminated_temporal_invalidation(),
        graph_colour_gauss_seidel_dispatch_waves(),
    ]
}

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
fn hetero_leaf_tag_meta_byte_packing() -> KernelRule {
    KernelRule {
        rule_id: "hetero-leaf-tag-meta-byte-packing".to_string(),
        gpu_concept: r"MECHANISM (acceleration-structure wire layout — the per-slot meta-byte KIND-SELECTOR pack; category: memory access): a fixed-size BVH8 node carries eight per-slot meta bytes; when a NEW leaf kind must join the structure, pack it INTO the existing byte — spend the provably-spare TOP BIT as a kind selector, then tag bits + a local reference in the bits below — never widen the node (the 80-byte size is the GPU stride AND the pinned assert) and never spill kinds to a side table keyed by node index. THE SOURCE LAW (Foreplay Unified-BVH8, sexos_gpu.rs:140-207, re-verified at the pin 2026-12-28): the legacy spellings leave bit 7 unused BY CONSTRUCTION — 'Per-slot metadata: empty=0x00, inner=0x20 | slot_offset, leaf=(tri_count << 5) | tri_offset' (:140-141) with tri_count in 1..=3, so a legacy leaf byte never reaches bit 7 (max (3<<5)|31 = 0x7F) — and the extension spends exactly that bit: 'Bit 7 == 0: standard 00 = DgfTriangleOmm leaf (meta = (count << 5) | tri_offset, count in 1..=3)' / 'Bit 7 == 1: heterogeneous leaf (meta = 0x80 | ((tag as u8) << 5) | (hetero_offset & 0x1f))' (:156-157), bits 6..5 the 2-bit tag over four kinds (00 DgfTriangleOmm / 01 GaussianSplat48 / 10 HoloPrismBrick / 11 TetRestPoseFInv, :158-161), bits 4..0 the local offset. Decode is ONE branch on the selector (from_meta_byte: 'if (meta & 0x80) == 0 { Self::DgfTriangleOmm } else { Self::from_bits((meta >> 5) & 0b11) }', :187-193), encode one OR ('0x80 | (((self as u8) & 0b11) << 5) | (local_offset & 0x1f)', :198-200), and the node-size pin rides the same file ('const _: () = assert!(std::mem::size_of::<Cwbvh8Node>() == 80);', :151). THE DECODE PRECONDITION (the source's own guard, cited): the node accessor prechecks the slot KIND before decoding — 'if slot >= 8 || ((self.imask >> slot) & 1) != 0 || self.meta[slot] == 0 { return None; }' (leaf_tag, :214-219) — because an INNER byte ('0x20 | slot_offset') aliases a legacy leaf with count 1 ((1<<5)|0 = 0x20), so a bare from_meta_byte on an inner slot misreads it as the standard leaf; the imask bit + the non-zero byte gate first, the selector branch second. THE STALE-READER NOTE (disclosed): a reader compiled against the legacy layout computing the count UNMASKED (meta >> 5) on a hetero byte reads 4 + tag ∈ 4..7 — and the source's own refit readers do exactly that ('let tri_count = (meta >> 5) as usize;' :952/:990, the end index merely clamped at the array length), so the stale reader SILENTLY treats a hetero leaf as a 4-to-7-triangle leaf and walks past its real triangle range — there is NO 1..=3 validation downstream to catch it; the discipline is updating readers and writers in ONE wire-bump commit (or a reader-side selector check before the count read), never an assumed downstream guard. THE SIBLING INSTANCE (the first-seen resolution, named never a rule): polymour's CwbvhNode carries the identical 8-slot meta contract WITHOUT the hetero extension ('Per-slot metadata: empty=0x00, inner=0x20 | slot_offset, leaf=(tri_count << 5) | tri_offset' + the 80-byte assert + 'Maximum triangles per leaf slot (8 slots * 3 tris = 24 <= 31 fits in 5-bit tri_offset)' — polymour cwbvh.rs:47-48/:64/:90, the 314 pool pin) — the extension composes onto that contract without moving it. THE PREMISE IS THE PROOF: the selector bit must be PROVEN unused by every legacy encoding before it is spent — enumerate the legacy forms and bound their bits (here the count range 1..=3 caps a legacy leaf's top bits at 011, and empty/inner never reach bit 7); a legacy form that could reach the selector bit kills the pack. REGIME: fixed-layout acceleration or packet structures whose per-slot byte budget is full but whose legacy value ranges provably leave a top bit; adding leaf/primitive kinds in place under a GPU stride contract. ANTI-REGIME: legacy encodings that can reach the selector bit (widen the structure instead — a versioned wire bump, never a silent re-read of old bytes as new kinds); a side table keyed by node/slot index (the extra indirection per traversal step defeats the packed node's locality — the byte had room); variable-size structures (no fixed budget to protect). FIXTURE f627_a: all four tags round-trip through encode/decode at offset 0 and 31, legacy leaf bytes (count 1..=3) decode as the standard tag, empty and inner bytes never read hetero, the packed node stays 80 bytes, and the widened-node naive form breaks the stride. Source: xirtus Foreplay @ 2df00741a6de (MPL-2.0) — crates/foreplay-render/src/sexos_gpu.rs:140-151 (the meta doc + the size pin), :153-207 (the tag enum + encode/decode + selector) — every quote byte-verified at the pin 2026-12-28; sibling polymour crates/sex-3d/src/gpu/cwbvh.rs:47-48/:64/:90 named, never a rule. Batch 627 / Plan 635 T3 / Research 639.".to_string(),
        ref_shape: r"// naive: a new leaf kind cannot fit the meta byte, so the node WIDENS —
// a parallel tag byte per slot. The stride doubles and every consumer that
// indexes the node array by the pinned 80-byte stride silently mis-reads.
#![allow(dead_code)]

pub struct CwbvhNodeNaive {
    pub p: [f32; 3],
    pub e: [u8; 3],
    pub imask: u8,
    pub child_base_idx: u32,
    pub tri_base_idx: u32,
    pub meta: [u8; 8],
    /// the widening: a second per-slot array for the leaf kind
    pub leaf_tags: [u8; 8],
    pub qlo_x: [u8; 8],
    pub qlo_y: [u8; 8],
    pub qlo_z: [u8; 8],
    pub qhi_x: [u8; 8],
    pub qhi_y: [u8; 8],
    pub qhi_z: [u8; 8],
}

const WIRE_STRIDE: usize = 80;

#[test]
fn ref_widened_node_breaks_the_wire_stride() {
    // the naive repair widens the node past the stride every consumer pins
    assert_ne!(std::mem::size_of::<CwbvhNodeNaive>(), WIRE_STRIDE);
}
"
        .to_string(),
        opt_pattern: r"// optimized: pack the kind INTO the existing byte — bit 7 the selector
// (proven spare: legacy leaf counts are 1..=3, so legacy bytes cap at 0x7F),
// bits 6..5 the 2-bit tag, bits 4..0 the local offset. The node stays 80B.
#![allow(dead_code)]

pub const NODE_STRIDE: usize = 80;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LeafTag {
    #[default]
    DgfTriangleOmm = 0b00,
    GaussianSplat48 = 0b01,
    HoloPrismBrick = 0b10,
    TetRestPoseFInv = 0b11,
}

pub fn encode_hetero_meta(tag: LeafTag, local_offset: u8) -> u8 {
    0x80 | (((tag as u8) & 0b11) << 5) | (local_offset & 0x1f)
}

pub fn is_hetero_meta(meta: u8) -> bool {
    (meta & 0x80) != 0
}

pub fn decode_tag(meta: u8) -> LeafTag {
    if (meta & 0x80) == 0 {
        LeafTag::DgfTriangleOmm // the legacy spelling, selector clear
    } else {
        match (meta >> 5) & 0b11 {
            0b00 => LeafTag::DgfTriangleOmm,
            0b01 => LeafTag::GaussianSplat48,
            0b10 => LeafTag::HoloPrismBrick,
            _ => LeafTag::TetRestPoseFInv,
        }
    }
}

pub fn decode_offset(meta: u8) -> u8 {
    meta & 0x1f
}

pub struct PackedNode {
    pub p: [f32; 3],
    pub e: [u8; 3],
    pub imask: u8,
    pub child_base_idx: u32,
    pub tri_base_idx: u32,
    pub meta: [u8; 8],
    pub qlo_x: [u8; 8],
    pub qlo_y: [u8; 8],
    pub qlo_z: [u8; 8],
    pub qhi_x: [u8; 8],
    pub qhi_y: [u8; 8],
    pub qhi_z: [u8; 8],
}

#[test]
fn opt_packed_node_keeps_the_stride() {
    assert_eq!(std::mem::size_of::<PackedNode>(), NODE_STRIDE);
}

#[test]
fn opt_all_tags_round_trip() {
    for tag in [
        LeafTag::DgfTriangleOmm,
        LeafTag::GaussianSplat48,
        LeafTag::HoloPrismBrick,
        LeafTag::TetRestPoseFInv,
    ] {
        for off in [0u8, 31] {
            let meta = encode_hetero_meta(tag, off);
            assert!(is_hetero_meta(meta));
            assert_eq!(decode_tag(meta), tag);
            assert_eq!(decode_offset(meta), off);
        }
    }
}

#[test]
fn opt_legacy_leaf_bytes_never_read_hetero() {
    // legacy leaf = (count << 5) | offset with count 1..=3: bit 7 stays clear
    for count in 1u8..=3 {
        for offset in [0u8, 17, 31] {
            let legacy = (count << 5) | offset;
            assert!(!is_hetero_meta(legacy));
            assert_eq!(decode_tag(legacy), LeafTag::DgfTriangleOmm);
        }
    }
    // empty and inner spellings stay clear of the selector too
    assert!(!is_hetero_meta(0x00));
    assert!(!is_hetero_meta(0x20 | 5));
}
"
        .to_string(),
    }
}

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
fn per_reader_tile_watermark_cursor() -> KernelRule {
    KernelRule {
        rule_id: "per-reader-tile-watermark-cursor".to_string(),
        gpu_concept: r"MECHANISM (dirty-state change tracking — the per-reader TILE-WATERMARK CURSOR; category: memory access, upload discipline): a simulation map many systems write and many consumers follow must NOT make every consumer re-read or re-upload the whole map every poll — the writer stamps its change UNIT (a tile, not per-cell truth) with one monotone number, and each reader keeps ONE cursor: it asks for what is newer, and the fetch advances the cursor atomically with the answer. THE SOURCE LAW (Foreplay ground map, foreplay-ground/src/lib.rs:9-10, re-verified at the pin 2026-12-28), verbatim: 'Every write stamps the tiles it changed. A reader remembers one number and asks for what is newer, so any number of readers can follow the same map at their own pace.' — four contract halves, each load-bearing: (1) THE CURSOR IS PER READER and the fetch is take-and-advance ('The tiles that changed after version seen, and moves seen up to now. Start at 0 to get what differs from an untouched map.' :170-172 — the cursor is replaced with the current version BEFORE the scan, so the next poll never re-serves a tile this poll already named, even if the consumer has not consumed the rows yet); (2) THE STAMP IS PER TILE, the unit of change ('Cells along the side of a tile, the unit of change. Matsynth's re-bake uses the same.' :46-47 — TILE 32; a tile stamped twice between two polls serves ONCE with the final bytes — rows read current state, never a per-write log); (3) THE CHANGE GATE IS THRESHOLDED PER FIELD ('Changes too small to see are not kept, so they add up from the last kept value instead of being lost one by one.' :132-134 — six per-field STEP floors, a tenth of a millimetre / 10 g per m2 / half a percent class :73-74; a sub-threshold write neither stamps nor bumps the version, and the next write compares against the last KEPT value so accumulation eventually crosses); THE PRECONDITION THAT MAKES (3) TRUE: writers assign ABSOLUTE state computed from their own model, never add deltas to the cell — the source's soil writer sets the whole field from its own accumulator ('c.height = soil.top[k] - rest[k][0]', foreplay-soil/src/map.rs:33), so a too-small step is retried next write against the SAME kept value and eventually crosses; a writer that adds each delta to the cell (cell += 1e-5 per event) compares every delta against the kept value alone and NEVER crosses — its sub-threshold deltas are lost by construction (the fixture's loss arm); the threshold gate is a contract between the differ and writers that hold absolute state; (4) THE ROWS ARE UPLOAD-READY ('The rows of a tile, each with the index of its first cell: ready for write_buffer.' :186-191 — the (first_cell, cells) rows compose the byte offset directly, the same offset-mirrors-the-layout contract gpu_04 pins at slot granularity) and the tile edges state their own blend tax ('A tile marks what changed and no more. A reader that keeps tiles apart needs one more cell all round to blend across their edges, and light or anything else that reaches further must widen the area itself.' :191-193). THE DIRTY-UPLOAD FACE rides gpu_04 slot-offset-partial-buffer-write this batch (the tile-band instance of the delta-write law); THIS rule owns the MULTI-READER half gpu_04 does not carry: independent paces, one cursor each, no reader starves or rewinds another. KINSHIP, compose never merge: gpu_04 owns the write PLACEMENT (only the changed part crosses the bus); entries_139 dirty-region-alignment-over-inflate owns the RECT inflation axis (this rule's one-more-cell-all-round edge clause is its tile-grid instance); gpu_152 declared-input commit watermark owns an ENCODER commit watermark (different watermark: commit pacing, not change tracking); rust_perf entries_81 wal-watermark-pinned-before-snapshot owns the read-ORDER invariant (capture the id BEFORE the snapshot — compose on a WAL-backed lane; the take-and-advance cursor is the same discipline on a reader); gpu_162 version-snapshot coherence owns CONCURRENT publisher/readers (graph-edge ordering — this rule is single-writer multi-reader at rest, no concurrency inside the map). REGIME: simulation fields many systems write and many consumers follow (ground/height/wind maps, dirty-region texture rebakes, scene-change feeds); any poll/serve loop where consumers run at different rates over one shared changing state. ANTI-REGIME: a single consumer that always wants everything (just re-read — a cursor buys nothing); concurrent multi-writer maps (stamp atomicity needs a writer-side discipline this rule does not model); consumers needing per-WRITE history (rows serve current state — an event log is a different substrate); INCREMENTAL DELTA WRITERS (a writer that adds each event's delta to the cell instead of assigning its own absolute state — every sub-threshold delta compares against the kept value alone and never crosses, the deltas LOST; either accumulate externally and assign absolute values, as the source's writers do, or lower the threshold to the delta scale); FIXTURE f627_c: two readers at different paces over one write log get disjoint correct tile sets, the cursor advances with the fetch, a tile stamped twice between polls serves once with the final bytes, sub-threshold writes stamp nothing AND THE LOSS ARM (an incremental writer's thousand 1e-5 deltas leave the map untouched — version 0 — while the absolute writer crosses), border tiles clamp, and rows compose the upload offset. Source: xirtus Foreplay @ 2df00741a6de (MPL-2.0) — crates/foreplay-ground/src/lib.rs:9-10 (the law), :46-47 (TILE), :73-75 (STEP), :131-148 (update/update_in + the threshold clause), :170-184 (changed_since + the take-and-advance), :186-193 (rows + the edge clause) — every quote byte-verified at the pin 2026-12-28. Batch 627 / Plan 635 T3 / Research 639.".to_string(),
        ref_shape: r"// naive: every consumer polls the WHOLE map every frame — no stamps, no
// cursors — so ten followers cost ten full re-reads (and, on the GPU path,
// ten full re-uploads) even when nothing changed.
#![allow(dead_code)]

struct GroundMapNaive {
    cells: Vec<f32>,
}

impl GroundMapNaive {
    /// the whole map, every poll, every reader
    fn read_all(&self) -> &[f32] {
        &self.cells
    }
}

#[test]
fn ref_every_poll_reads_everything() {
    let map = GroundMapNaive { cells: vec![0.0; 10_000] };
    // two polls for two readers: 2x the whole map, changed or not
    assert_eq!(map.read_all().len(), 10_000);
    assert_eq!(map.read_all().len(), 10_000);
}
"
        .to_string(),
        opt_pattern: r#"// optimized: per-tile stamps on write, one cursor per reader, the fetch
// take-and-advance, sub-threshold writes accumulate, rows upload-ready.
#![allow(dead_code)]

const TILE: usize = 32;
const CELL_STEP: f32 = 1e-4; // the smallest change worth sending on

struct GroundMap {
    n: usize,
    cells: Vec<f32>,
    stamps: Vec<u64>,
    version: u64,
}

impl GroundMap {
    fn new(n: usize) -> Self {
        let tiles = n.div_ceil(TILE);
        Self { n, cells: vec![0.0; n], stamps: vec![0; tiles], version: 0 }
    }

    fn write_cell(&mut self, i: usize, v: f32) {
        let old = self.cells[i];
        if (v - old).abs() >= CELL_STEP {
            self.cells[i] = v;
            let next = self.version + 1;
            self.stamps[i / TILE] = next;
            self.version = next;
        }
        // sub-threshold: the kept value is unchanged — the next write
        // compares against it, so accumulation eventually crosses (never lost)
    }

    /// the tiles that changed after cursor, and moves the cursor up to now
    fn changed_since(&self, seen: &mut u64) -> Vec<usize> {
        let since = std::mem::replace(seen, self.version);
        (0..self.stamps.len()).filter(|t| self.stamps[*t] > since).collect()
    }

    /// the rows of one tile: (first cell, cells) — ready for write_buffer
    fn rows(&self, t: usize) -> (usize, &[f32]) {
        let first = t * TILE;
        let len = TILE.min(self.n - first);
        (first, &self.cells[first..first + len])
    }
}

#[test]
fn opt_two_readers_at_their_own_paces() {
    let mut map = GroundMap::new(128);
    let mut fast = 0u64;
    let mut slow = 0u64;
    map.write_cell(0, 1.0); // stamps tile 0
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
fn opt_tile_stamped_twice_serves_once_with_final_bytes() {
    let mut map = GroundMap::new(64);
    let mut seen = 0u64;
    map.write_cell(3, 0.5);
    map.write_cell(3, 2.0); // same tile again between polls
    let tiles = map.changed_since(&mut seen);
    assert_eq!(tiles, vec![0]);
    let (first, cells) = map.rows(tiles[0]);
    assert_eq!(first, 0);
    assert_eq!(cells[3], 2.0); // the FINAL bytes, never a per-write log
}

#[test]
fn opt_sub_threshold_writes_accumulate_never_lost() {
    let mut map = GroundMap::new(64);
    let mut seen = 0u64;
    map.write_cell(1, 1e-5); // below the step: no stamp, no version bump
    assert!(map.changed_since(&mut seen).is_empty());
    map.write_cell(1, 2e-4); // crosses vs the LAST KEPT value (0.0)
    assert_eq!(map.changed_since(&mut seen), vec![0]);
}

#[test]
fn opt_incremental_delta_writers_lose_sub_threshold_deltas() {
    // the ANTI-REGIME arm, modelled on the increment writer's real shape:
    // the writer reads the map's KEPT cell as its accumulator and adds each
    // event's delta (the natural map-backed `cell += delta` pattern) —
    // every sub-threshold delta compares against the kept value alone and
    // never crosses, so the true new height never lands on the map; the
    // kept value is NONZERO (0.5) to prove the loss is not a kept-0 artifact
    let mut map = GroundMap::new(64);
    let mut seen = 0u64;
    map.write_cell(1, 0.5); // a nonzero kept value from earlier absolute writes
    assert_eq!(map.changed_since(&mut seen).len(), 1); // the seeding write
    for _ in 0..1000 {
        let v = map.cells[1] + 1e-5; // kept + delta — the increment shape
        map.write_cell(1, v);
    }
    assert_eq!(map.version, 1, "no increment ever crossed the threshold");
    assert!(map.changed_since(&mut seen).is_empty());
    // the ABSOLUTE writer with the same total crosses immediately
    map.write_cell(1, 0.5 + 1000.0 * 1e-5);
    assert_eq!(map.version, 2);
}

#[test]
fn opt_rows_compose_the_upload_offset_bounded() {
    let mut map = GroundMap::new(70); // the last tile is cut short
    map.write_cell(69, 1.0);
    let mut seen = 0u64;
    let tiles = map.changed_since(&mut seen);
    let (first, cells) = map.rows(tiles[tiles.len() - 1]);
    assert_eq!(first, 64);
    assert_eq!(cells.len(), 6); // 70 - 64, clamped at the border
}
"#
        .to_string(),
    }
}

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
fn structure_transform_version_split_refit_receipt() -> KernelRule {
    KernelRule {
        rule_id: "structure-transform-version-split-refit-receipt".to_string(),
        gpu_concept: r"MECHANISM (acceleration-structure cache lifecycle — the change-KIND VERSION SPLIT with typed receipts; category: dispatch + serving control): a cache whose invalidation cost differs by change KIND carries one monotone counter PER KIND and hands consumers TYPED tags — a transform-only frame must never look like a geometry edit, or every cheap frame pays the expensive rebuild. THE SOURCE LAW (Foreplay TLAS/BLAS cache, sexos_gpu.rs:1546-1552 + :1642-1681, re-verified at the pin 2026-12-28), verbatim: 'Monotonic acceleration-structure version tags distinguishing structural rebuilds/refits from pure rigid transform updates.' (:1546-1547) — StructureVersion(pub u64) bumps on BLAS build/refit or instance membership/flag changes ('Current structural version (bumps on BLAS build/refit or instance membership/flag changes).' :1655); TransformVersion(pub u64) bumps on per-frame transforms WITHOUT any BLAS rebuild ('Current transform version (bumps on instance transform updates without requiring BLAS rebuild).' :1669-1670). THE BUMP DISCIPLINE IS THE LAW'S TEETH: a mesh BLAS upsert bumps structure ONLY when the geometry hash moved ('Compute FNV-1a 64-bit hash of triangle positions for cache invalidation.' :1696 — an unchanged hash inserts nothing and bumps nothing); a per-frame sync bumps transform EVERY call and structure ONLY when membership or flags actually changed (a count mismatch or an id/mesh/flags mismatch — the bump sites at :1826/:1828 and :1868/:1870), so N rigid-body frames re-transform the TLAS without ever touching the BLAS map. THE CONSUMER HALF (the receipts' real enforcement, cited): the version tags are CONSUMED by the batch ray uploader — BLAS arrays re-upload ONLY when the structure tag moved ('Upload flattened BLAS arrays ONLY when StructureVersion changes', cwbvh_batch_ray.rs:1391-1397) and TLAS instances re-upload on the transform tag ('Upload TLAS instances when StructureVersion or TransformVersion changes', :1468-1470) — the skip is the win, and the tags are what make the skip safe. THE STAMPED-RECEIPT FORM IS ORIGINAL DESIGN (disclosed): the source ALSO stamps both tags onto the LightRemap build ('Build a LightRemap table stamped with the cache's current structure_version and transform_version.' :1906), but those stamps are inert provenance — LightRemap's own doc names the opposite duty ('preserving RestirReservoir temporal history when lights reorder, spawn, or despawn across StructureVersion transitions' :1560-1562), nothing in the tree reads its version fields, and nothing refuses on them; the refuse-on-stale-structure receipt consumer (a captured (S, T) serving only while the structure tag holds) is THIS rule's design contribution, modeled as such. THE TYPED TAGS ARE THE DISCRIMINATION: two distinct newtypes make comparing a structure tag to a transform tag a TYPE error, not a silent pass — the failure mode this exists to kill is the single-counter cache where a transform frame and a geometry edit are indistinguishable, so the consumer either rebuilds every frame or trusts a stale tree. KINSHIP, compose never merge: gpu_157 refit-slack-loose-tree-vs-rebuild owns the ONE-TREE decision (refit under slack vs rebuild — THIS owns which consumers re-act when either happens, the cache-wide receipt layer above that decision); gpu_162 version-snapshot-reader-before-next-publisher owns CONCURRENT version coherence (an exact-N reader ordered before the next publisher — different: THIS is change-kind discrimination over one writer's own epochs, no concurrency); rust_perf entries_56 generation-counter-stale-timer-invalidation and the B462 generation-token rule own the single-generation staleness shape (one counter, one axis — THIS is two counters, two axes, and the point is that they are NOT interchangeable); entries_49 certifying-token (rust_perf) owns the capability-token shape (compose on a certified-lane consumer). REGIME: two-level acceleration caches (TLAS over BLASes), skeletal/scene caches whose per-frame updates are cheap but whose structural rebuilds are not, any cache where the question is which KIND of change happened since a consumer last looked. ANTI-REGIME: one change kind (a single counter is simpler and honest); consumers that cannot express a per-kind check (they take the conservative read — but say so, never fake a split); unbounded kind proliferation (three-plus kinds want an enum of epochs, not N counters). FIXTURE f627_b: transform-only syncs bump transform alone (structure tag unchanged, BLAS reused across N frames), a membership change bumps structure, an unchanged-hash upsert bumps nothing, a changed-hash upsert bumps structure only, the receipt stamp captures both tags (a stale structure refuses while a transform-only advance does not), and the two tag kinds refuse cross-comparison at the type level. Source: xirtus Foreplay @ 2df00741a6de (MPL-2.0) — crates/foreplay-render/src/sexos_gpu.rs:1546-1552 (the typed tags + the law), :1642-1681 (the cache + the getters), :1696-1722 (the geometry hash), :1724-1760 (the upsert bump sites), :1809-1876 (the two sync fns + the bump discipline), :1906-1921 (the LightRemap receipt stamp) — every quote byte-verified at the pin 2026-12-28. Batch 627 / Plan 635 T3 / Research 639.".to_string(),
        ref_shape: r"// naive: ONE version counter bumped by everything — a transform-only
// frame and a geometry edit are indistinguishable, so the consumer either
// rebuilds the BLAS every frame (the safe wrong answer) or trusts a stale
// tree after an edit (the unsafe one).
#![allow(dead_code)]

struct TlasCacheNaive {
    blas_tri_count: usize,
    version: u64,
}

impl TlasCacheNaive {
    fn sync_transform_only(&mut self, _mat: [f32; 16]) {
        self.version += 1; // indistinguishable from a rebuild-worthy change
    }
    /// the consumer's only choice: rebuild whenever the version moved
    fn needs_rebuild(&self, seen: u64) -> bool {
        self.version > seen
    }
}

#[test]
fn ref_transform_frames_force_rebuilds() {
    let mut c = TlasCacheNaive { blas_tri_count: 1000, version: 0 };
    let mut seen = 0u64;
    for _ in 0..60 {
        c.sync_transform_only([0.0; 16]); // a rigid body moving
        if c.needs_rebuild(seen) {
            seen = c.version;
            // the naive consumer rebuilds the BLAS EVERY FRAME
        }
    }
    assert_eq!(seen, 60); // 60 rebuild decisions, zero geometry edits
}
"
        .to_string(),
        opt_pattern: r#"// optimized: one monotone counter PER change kind + typed tags; the
// transform path never touches the structure counter, the receipt stamps
// both, and the kinds cannot be cross-compared.
#![allow(dead_code)]

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StructureVersion(pub u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TransformVersion(pub u64);

struct CachedBlas {
    mesh_id: u64,
    geometry_hash: u64,
}

struct TlasCache {
    blas_map: Vec<CachedBlas>,
    instances: Vec<(u32, u64)>,
    structure_version: u64,
    transform_version: u64,
}

impl TlasCache {
    fn upsert_mesh(&mut self, mesh_id: u64, geometry_hash: u64) {
        if let Some(b) = self.blas_map.iter().find(|b| b.mesh_id == mesh_id) {
            if b.geometry_hash == geometry_hash {
                return; // unchanged hash: no insert, no bump
            }
        }
        self.blas_map.retain(|b| b.mesh_id != mesh_id);
        self.blas_map.push(CachedBlas { mesh_id, geometry_hash });
        self.structure_version += 1; // ONLY on a real (re)build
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
        self.transform_version += 1; // EVERY frame
    }

    fn structure_tag(&self) -> StructureVersion {
        StructureVersion(self.structure_version)
    }
    fn transform_tag(&self) -> TransformVersion {
        TransformVersion(self.transform_version)
    }
}

/// the receipt a consumer captured alongside its artifact
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Receipt {
    structure: StructureVersion,
    transform: TransformVersion,
}

impl Receipt {
    /// a stale STRUCTURE refuses; a transform-only advance never does
    fn serves_against(&self, now_s: StructureVersion, now_t: TransformVersion) -> bool {
        if self.structure != now_s {
            return false;
        }
        // the transform half is carried for the receipt's own stamp; a
        // transform-only advance never invalidates a structure-keyed artifact
        let _ = now_t;
        true
    }
}

#[test]
fn opt_transform_frames_never_bump_structure() {
    let mut c = TlasCache {
        blas_map: vec![CachedBlas { mesh_id: 1, geometry_hash: 7 }],
        instances: vec![(1, 1)], // steady state — no membership bump on the first sync
        structure_version: 0,
        transform_version: 0,
    };
    let s0 = c.structure_tag();
    for frame in 0..60u64 {
        c.sync_instances(&[(1, 1)]);
        assert_eq!(c.structure_tag(), s0, "frame {frame}");
    }
    assert_eq!(c.transform_tag(), TransformVersion(60));
}

#[test]
fn opt_membership_change_bumps_structure_and_hash_gate_holds() {
    let mut c = TlasCache {
        blas_map: Vec::new(),
        instances: Vec::new(),
        structure_version: 0,
        transform_version: 0,
    };
    c.sync_instances(&[(1, 1)]);
    assert_eq!(c.structure_tag(), StructureVersion(1)); // count mismatch
    c.sync_instances(&[(1, 1)]);
    assert_eq!(c.structure_tag(), StructureVersion(1)); // steady state
    c.sync_instances(&[(1, 1), (2, 1)]);
    assert_eq!(c.structure_tag(), StructureVersion(2)); // membership grew

    // the hash gate: an unchanged upsert bumps nothing
    c.upsert_mesh(9, 100);
    assert_eq!(c.structure_tag(), StructureVersion(3));
    c.upsert_mesh(9, 100);
    assert_eq!(c.structure_tag(), StructureVersion(3));
    c.upsert_mesh(9, 200);
    assert_eq!(c.structure_tag(), StructureVersion(4));
}

#[test]
fn opt_receipt_refuses_stale_structure_ignores_transform_advance() {
    let mut c = TlasCache {
        blas_map: Vec::new(),
        instances: vec![(1, 1)], // the receipt captures a steady-state posture
        structure_version: 3,
        transform_version: 40,
    };
    let receipt = Receipt { structure: c.structure_tag(), transform: c.transform_tag() };
    // 10 transform-only frames later: the receipt still serves
    for _ in 0..10 {
        c.sync_instances(&[(1, 1)]);
    }
    assert!(receipt.serves_against(c.structure_tag(), c.transform_tag()));
    // a geometry edit moved structure: the receipt refuses
    c.upsert_mesh(9, 555);
    assert!(!receipt.serves_against(c.structure_tag(), c.transform_tag()));
}

#[test]
fn opt_tag_kinds_refuse_cross_comparison() {
    let s = StructureVersion(5);
    let t = TransformVersion(5);
    // the inner VALUES may agree; the KINDS are distinct newtypes — passing
    // a TransformVersion where a StructureVersion is expected is a COMPILE
    // error, never a silent pass (the single-counter failure mode)
    assert_eq!(s.0, t.0);
    fn takes_structure(_s: StructureVersion) {}
    takes_structure(s); // compiles
    // takes_structure(t); // <- would not compile: TransformVersion
    let _ = t;
}
"#
        .to_string(),
    }
}

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
fn flag_discriminated_temporal_invalidation() -> KernelRule {
    KernelRule {
        rule_id: "flag-discriminated-temporal-invalidation".to_string(),
        gpu_concept: r"MECHANISM (temporal-effect serving control — the FLAG-DISCRIMINATED invalidation predicate; category: dispatch + serving control): when a per-frame dynamic change forces temporal-state invalidation (shadow/denoiser/reservoir history wiped on moving occluders), the predicate reads a per-instance SEMANTIC flag that discriminates bounded, identity-preserving motion from genuine occluder motion — a flag, not a motion threshold, decides which history survives. THE SOURCE LAW (Foreplay rays house + ReSTIR temporal validation, re-verified at the pin 2026-12-28), verbatim: 'Wind-swaying plants set INSTANCE_FLAG_LEANS so moving-caster shadow invalidation does not wipe temporal history under trees in wind (rayengine v0.1.7 discipline).' (rays_house/mod.rs:28-30) — INSTANCE_FLAG_NONE = 0, LEANS = 1 << 0, MOVING_CASTER = 1 << 1 beside the cutout/glass/sun-dynamic bits (:30-35). The predicate, verbatim: 'Returns true if a transform update on instance_id should invalidate temporal shadow history. Wind-swaying plants tagged with INSTANCE_FLAG_LEANS never wipe shadow history.' (sexos_gpu.rs:1885-1887) — the decision ladder: no transform change is no invalidation REGARDLESS of flags; a LEANS instance's transform change never wipes; a MOVING_CASTER instance or an untagged rigid instance wipes; an instance the roster no longer carries does not (:1889-1904). The ReSTIR temporal half carries the same discriminator into reservoir reuse, verbatim: 'Re-verify temporal reservoir visibility when dynamic moving casters exist (preserves INSTANCE_FLAG_LEANS).' (wavefront_restir.rs:556) — and the TWO PATHS DIVERGE ON WHAT THE KNOB DOES, quoted in full: the WGSL validation's wipe predicate is 'let invalidate_for_moving = moving_caster_active && !is_swaying_foliage && ((flags & 8u) == 0u);' (:1464) — and the flags word there is a FRAME-WIDE UNIFORM, not instance flags ('let flags = u32(u.lens_and_flags.w);' :1430; the instance flags are the separate c_inst_flags :1435) — bit 3 of that uniform is the recheck knob itself (packed at :2768), so at this call site the WGSL WIPE NEVER FIRES IN EITHER KNOB STATE: 'moving_caster_active' reads the same knob ('validation_params.x' = if adv.moving_caster_recheck then 1.0 else 0.0, :2867), so knob off = no wipe and no recheck, knob on = no wipe but the recheck path live ('Moving-caster invalidation: invalidate/clamp non-foliage history, preserve INSTANCE_FLAG_LEANS' :1459-1460) — never read the clause as an INSTANCE-flag exemption (instance bit 3 is GLASS_OR_WATER, a different flag); the CPU path runs the OPPOSITE posture: 'let allow_hist = geom_ok && (!self.advanced.moving_caster_recheck || swaying);' (:3614) — the same knob DISALLOWS the history of every non-foliage instance when armed (a wipe-class read, not a recheck; the CPU path has no recheck arm at all). The CPU twin's acceptance line in the no-recheck posture: 'geom_ok && (!is_moving_caster || is_swaying_foliage)' (:3788-3790) with the planted test 'Moving caster invalidates rigid geometry, but preserves swaying foliage (INSTANCE_FLAG_LEANS)' (:4098). The law therefore carries the split honestly: THE FLAG DISCRIMINATES (LEANS preserved on both paths — that half is one law); the KNOB's meaning is per-path (GPU: exempt-from-wipe + recheck armed; CPU: history-disallowed when armed) — a consumer must not assume one knob semantics across paths. THE PREDICATE HOLE (disclosed, the source's own shape, scoped): the hole belongs to the shadow-history predicate ONLY — the wipe arm keys on MOVING_CASTER OR a fully-UNTAGGED instance ('(inst.flags & INSTANCE_FLAG_MOVING_CASTER) != 0 || inst.flags == INSTANCE_FLAG_NONE', sexos_gpu.rs:1903) — an instance carrying CUTOUT_OMM, GLASS_OR_WATER or SUN_DYNAMIC WITHOUT the MOVING_CASTER tag never wipes THERE, so a genuinely-moving cutout or sun-dynamic caster that its producer did not tag is a possible STALE-SHADOW case in that lane (the armed ReSTIR CPU path does NOT share it — its disallow covers every non-LEANS instance, cutout/glass/sun-dynamic included); the flag contract puts the tagging duty on the producer, and this rule carries the hole as disclosure, never as a fix. WHY A FLAG AND NOT A THRESHOLD: sway is periodic, bounded, and preserves instance identity — the geometry deforms but the occluder topology and ray behaviour stay; a rigid caster crossing a light path changes the shadow function itself. No displacement magnitude separates those classes (a large slow sway versus a small fast caster) — only the SEMANTIC tag does. KINSHIP: the corpus carries NO temporal-reprojection/ReSTIR owner (dedup greps at landing HEAD: restir, moving caster, reprojection, temporal history, sway over kernel_opt = ZERO owners; the generic race-free hits are gpu_14's single-writer KV placement and gpu_35's fused-stage buffer ownership — different axes) — this rule lands as the family seed; the flag-as-provenance vocabulary composes with gpu_216's per-word visibility contract; gpu_157's hw-rayquery rules own the ray-query candidate loop (the consumer side of the shadows this predicate protects), compose never merge. REGIME: temporal accumulators (shadow denoisers, ReSTIR reservoirs, TAA history) over scenes mixing bounded periodic motion with genuine occluder motion; any invalidation predicate that today keys on transform-changed alone. ANTI-REGIME: instances whose motion genuinely changes occlusion (never tag them LEANS — the flag is a semantic claim by the producer, mis-tagging is a shadow leak the fixture's rigid arm pins); scenes with no temporal state (nothing to preserve); threshold-based sway detection (the measured anti-premise — magnitude does not separate the classes). FIXTURE f627_d: the sway arm preserves history under transform churn (even beside active casters — re-check armed, history kept), the rigid arm wipes, MOVING_CASTER wipes its own, no-transform wipes nothing regardless of flags, and a vanished instance does not. Source: xirtus Foreplay @ 2df00741a6de (MPL-2.0) — crates/foreplay-render/src/rays_house/mod.rs:28-35 (the flags + the discipline), crates/foreplay-render/src/sexos_gpu.rs:1885-1904 (the predicate), crates/foreplay-render/src/wavefront_restir.rs:556 (the recheck doc), :1435-1463 (the WGSL discriminator), :3788-3790 (the CPU acceptance line), :4094-4105 (the planted test) — every quote byte-verified at the pin 2026-12-28. Batch 627 / Plan 635 T3 / Research 639.".to_string(),
        ref_shape: r#"// naive: ANY transform change on ANY instance wipes ALL temporal
// history — the wind-swayed canopy resets the shadow denoiser every
// frame and the accumulator never converges.
#![allow(dead_code)]

struct HistoryNaive {
    frames_accumulated: u32,
}

impl HistoryNaive {
    fn on_transform(&mut self, _instance: u32) {
        self.frames_accumulated = 0; // everything wipes everything
    }
}

#[test]
fn ref_sway_resets_the_accumulator_every_frame() {
    let mut h = HistoryNaive { frames_accumulated: 0 };
    for frame in 0..120u32 {
        h.on_transform(7); // the canopy swaying, instance 7
        assert_eq!(h.frames_accumulated, 0, "frame {frame}");
        // the history never survives one frame — convergence impossible
    }
}
"#
        .to_string(),
        opt_pattern: r"// optimized: the per-instance semantic flags gate the wipe; a transform
// change invalidates only what a MOVING_CASTER or an untagged rigid body
// did — LEANS history survives; the knob's meaning is per-path (the CPU
// path disallows every non-foliage history when armed — no recheck arm
// exists there; the WGSL path's uniform bit 3 gates the whole wipe arm
// off when armed, a frame-wide config bit, never an instance flag); a
// vanished instance wipes nothing.
#![allow(dead_code)]

pub const FLAG_NONE: u32 = 0;
pub const FLAG_LEANS: u32 = 1 << 0;
pub const FLAG_MOVING_CASTER: u32 = 1 << 1;

struct Instance {
    id: u32,
    flags: u32,
}

/// should a transform update on this instance invalidate temporal history?
fn should_invalidate(inst: Option<&Instance>, transform_changed: bool) -> bool {
    if !transform_changed {
        return false; // no motion: no invalidation, flags irrelevant
    }
    let Some(inst) = inst else { return false }; // a vanished instance wipes nothing
    if (inst.flags & FLAG_LEANS) != 0 {
        return false; // wind sway never wipes
    }
    (inst.flags & FLAG_MOVING_CASTER) != 0 || inst.flags == FLAG_NONE
}

#[derive(Default)]
struct History {
    frames_accumulated: u32,
    rechecks_armed: u32,
}

impl History {
    fn on_transform(&mut self, inst: Option<&Instance>, moving_caster_active: bool) {
        if should_invalidate(inst, true) {
            self.frames_accumulated = 0;
        }
        // the taxonomy half: casters arm RE-VERIFICATION, never a wipe
        if moving_caster_active {
            self.rechecks_armed += 1;
        }
    }
    fn on_frame(&mut self) {
        self.frames_accumulated += 1;
    }
}

#[test]
fn opt_sway_preserves_history_under_transform_churn() {
    let mut h = History::default();
    let tree = Instance { id: 7, flags: FLAG_LEANS };
    for _ in 0..120 {
        h.on_transform(Some(&tree), false);
        h.on_frame();
    }
    assert_eq!(h.frames_accumulated, 120); // the accumulator kept every frame
}

#[test]
fn opt_rigid_and_caster_motion_wipe() {
    let mut h = History::default();
    let rigid = Instance { id: 3, flags: FLAG_NONE };
    let caster = Instance { id: 4, flags: FLAG_MOVING_CASTER };
    h.on_frame();
    h.on_transform(Some(&rigid), false);
    assert_eq!(h.frames_accumulated, 0); // untagged rigid wipes
    h.on_frame();
    h.on_transform(Some(&caster), false);
    assert_eq!(h.frames_accumulated, 0); // the caster wipes its own
}

#[test]
fn opt_sway_beside_active_casters_rechecks_without_wiping() {
    let mut h = History::default();
    h.frames_accumulated = 41;
    let tree = Instance { id: 7, flags: FLAG_LEANS };
    h.on_transform(Some(&tree), true); // casters active somewhere
    assert_eq!(h.frames_accumulated, 41); // the history is NOT wiped
    assert_eq!(h.rechecks_armed, 1); // verification armed instead
    // the caster's own transform, same knob: wipe AND arm
    let caster = Instance { id: 4, flags: FLAG_MOVING_CASTER };
    h.on_transform(Some(&caster), true);
    assert_eq!(h.frames_accumulated, 0);
    assert_eq!(h.rechecks_armed, 2);
}

#[test]
fn opt_no_transform_wipes_nothing_and_a_vanished_instance_wipes_nothing() {
    let mut h = History::default();
    h.frames_accumulated = 41;
    // no transform change: no invalidation, flag irrelevant
    assert!(!should_invalidate(Some(&Instance { id: 1, flags: FLAG_MOVING_CASTER }), false));
    assert!(!should_invalidate(None, false));
    h.on_frame();
    assert_eq!(h.frames_accumulated, 42);
    // a vanished instance (not in the roster) with a transform event: no wipe
    h.on_transform(None, false);
    assert_eq!(h.frames_accumulated, 42); // unchanged — nothing wiped
}
"
        .to_string(),
    }
}

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
fn graph_colour_gauss_seidel_dispatch_waves() -> KernelRule {
    KernelRule {
        rule_id: "graph-colour-gauss-seidel-dispatch-waves".to_string(),
        gpu_concept: r"MECHANISM (dependency-partitioned parallel waves — the GRAPH-COLOUR Gauss-Seidel dispatch schedule; category: parallelism): one Gauss-Seidel pass over mutually-dependent blocks cannot run block-parallel (two neighbours would read-modify the same shared state), so colour the dependency graph ONCE at asset time and dispatch ONE COLOUR PER WAVE — intra-colour independence makes each wave race-free with NO locks or atomics, and the schedule is FIXED: colours run in ascending order (the source's own instruction), so the multi-colour Gauss-Seidel pass is deterministic run to run and no shared-clique pair is ever simultaneous. THE SOURCE LAW (genny anatomy compute core, genny-tissue/src/color.rs:5-11, re-verified at the pin 2026-12-28), verbatim: 'VBD updates one vertex block at a time (Gauss-Seidel). Two vertices sharing a tet cannot be updated simultaneously: both would read/modify the same tet's deformation gradient. A proper colouring of the *vertex adjacency graph* (clique per tet) therefore gives a set of vertex lists that can run as independent, race-free dispatches; colours must run in ascending order. A tet mesh is 4-colourable in many cases but greedy colouring on the degree-sorted vertex order typically needs 5-9 colours (a K4 clique alone needs 4).' THE COLOURING IS DETERMINISTIC AND CHEAP: visit order (degree descending, id ascending), smallest colour not used by an adjacent vertex ('Vertices are visited in (degree descending, id ascending) order and get the smallest colour not used by an adjacent vertex. This is deterministic' :61-63), with the conflict set tracked by EPOCH-STAMPED marks — one marks buffer reused across every vertex, the epoch counter bumps per vertex ('Wrapped: clear marks once in a blue moon (never in practice).' :102-110 — O(degree) per vertex, no per-vertex reset pass). THE PLAN IS CSR PACKED FOR THE KERNEL: color_offsets (C+1) + color_vertices (V) + color_of_vertex (V), the wave's workgroup count = ceil(len/64) (:40-52), and the kernel reads its colour from runtime params and walks the CSR slice — verbatim: 'vbd_block: one vertex block (3 DOF) of one graph colour' + 'let color = P.runtime.z; let cstart = indices[off_color_offsets() + color]; let cend = indices[off_color_offsets() + color + 1u];' (anatomy_vbd.wgsl:327-332). THE VALIDATOR AND ITS HONEST POSTURE: no tet may hold two vertices of one colour, and color_vertices must be a permutation grouped by colour WITH each entry agreeing with color_of_vertex ('Verify that no tet has two vertices with the same colour and that the colour of every vertex matches the plan's color_of_vertex.' :123-135; the agreement clause 'validate_coloring: color_vertices disagrees with color_of_vertex' :177-179) — a colouring bug is a SILENT RACE, and the agreement clause is the check that catches a PACKING bug (the same-tet check alone passes a plan whose grouped order disagrees and whose wave then shares a tet — the fixture's corrupted-plan arm). THE SOURCE'S OWN CALLER IS TEST-ONLY: validate_coloring is invoked from the crate's tests ('genny-tissue/src/tests.rs:375') and never from AnatomySolver::new — running it at ASSET TIME beside the packer is THIS RULE'S RECOMMENDATION (a colouring or packing bug is a race the GPU will not report), disclosed as ours, never attributed to the source. ADJACENT-DISTINCT (the receipts' face-or-kin call, adjudicated NOT a face): gpu_21 smem-envelope-gate-kernel-variant owns launch-time CAPACITY admission of a kernel variant (a derived predicate on a runtime-invariant shape) — the colour count is also runtime-invariant, but gpu_21 admits ONE kernel against a staging ceiling while THIS partitions a dependency graph into waves; no shared decision. The corpus carries NO graph-colouring owner (dedup greps at landing HEAD: graph colouring, gauss-seidel, race-free dispatch, chromatic over kernel_opt = ZERO owners; the race-free hits are gpu_14's single-writer KV placement and gpu_35's fused-stage buffer ownership — different axes). REGIME: Gauss-Seidel-class solvers on GPUs (vertex blocks over tet/spring/particle adjacency, per-block line relaxations), any iterative pass whose blocks share mutable state only through a small clique per element. ANTI-REGIME: Jacobi semantics acceptable (block-parallel needs no colouring — accept the extra iteration count instead); the dependency graph changes every frame (recolouring per frame costs more than it saves — colour at asset time only); two colours and a tiny graph (a sequential loop beats the dispatch overhead). FIXTURE f627_e: no same-tet same-colour on a mixed mesh (the validator twin), determinism over build order, a K4 clique costs exactly 4 colours, the shared-tet LOST UPDATE the colouring removes (the naive one-wave form drops a delta; the coloured waves land both), and the workgroup math. Source: xirtus genny @ 2c9d0e028e14 (GPL-3.0-only, transcription-only — original Rust models, the source never pasted) — crates/genny-tissue/src/color.rs:3-11 (the law), :58-66 (the deterministic greedy), :99-118 (the epoch-marks loop), :20-52 (the CSR plan + the workgroup math), :121-155 (the validator) + crates/genny-tissue/src/wgsl/anatomy_vbd.wgsl:327-336 (the kernel's colour read) — every quote byte-verified at the pin 2026-12-28. Batch 627 / Plan 635 T3 / Research 639. FACE (Batch 628f — Plan 635 T6 / Research 639, count-neutral — Foreplay @ `2df00741a6de` MPL-2.0, foreplay-render/src/anatomy/color.rs — the SAME-LINEAGE second checkout of this rule's own source: the file diff against the landed genny-tissue copy is EMPTY modulo the license header (MPL-2.0 vs GPL-3.0-only, 5 diff lines), verified 2026-12-29; T0b — the production caller is `AnatomySolver::new` (foreplay-render/src/anatomy/solver.rs:232, `greedy_color_vertices(v, &mesh.tets)` feeding `pack_index_words` at asset time), so this checkout's consumer is PRODUCTION, and `validate_coloring` stays test-only here too (foreplay-render/src/anatomy/tests.rs:374)): the second instance is CORROBORATION, never independent evidence — the law, the degree-desc/id-asc greedy, the epoch-stamped marks (with the same u32 wrap-clear), the CSR pack, the ceil/64 workgroups, and the validator are byte-identical; what the second checkout adds is (a) the MPL-licensed availability of the same body (the rule's source of record genny-tissue is GPL-3.0-only transcription-only — the MPL copy is the usable-in-tree spelling), (b) the production-caller confirmation of the asset-time posture in a second tree, and (c) the same validate-is-test-only gap (the first landing's honest disclosure carries to this copy verbatim — running `validate_coloring` beside the packer remains this rule's recommendation). Compose, never merge — the rule cites genny @ `2c9d0e028e14` as the source of record; this face records the second checkout, its license posture, and its production caller.".to_string(),
        ref_shape: r"// naive: block-parallel over a Gauss-Seidel pass — every vertex block
// updates in ONE wave, and two blocks sharing a tet read-modify-write the
// SAME tet scratch simultaneously, so one delta is LOST and the pass
// diverges from any sequential order.
#![allow(dead_code)]

/// the shared per-tet scratch both vertices read-modify-write
fn naive_wave(scratch: &mut f64, du: f64, dv: f64) -> f64 {
    // both 'threads' read the same scratch at once...
    let a = *scratch + du;
    let b = *scratch + dv;
    // ...and the LAST WRITE WINS: du never lands
    *scratch = b;
    a // the lost delta, returned for the assertion
}

#[test]
fn ref_one_wave_loses_a_delta() {
    let mut scratch = 1.0;
    let lost = naive_wave(&mut scratch, 2.0, 3.0);
    assert_eq!(scratch, 4.0); // only dv landed
    assert_eq!(lost, 3.0); // du was computed and dropped — the race
    // the sequential total would be 1 + 2 + 3 = 6
    assert_ne!(scratch, 6.0);
}
"
        .to_string(),
        opt_pattern: r#"// optimized: colour the adjacency graph once (degree-desc, id-asc greedy),
// pack the plan CSR, dispatch ONE COLOUR PER WAVE in ascending order —
// shared-tet vertices land in different colours, so every delta lands
// (the wave form equals the sequential total for clique-additive updates).
#![allow(dead_code)]

pub struct ColorPlan {
    pub color_count: usize,
    pub color_offsets: Vec<usize>,   // C+1
    pub color_vertices: Vec<usize>,  // V, grouped by colour
    pub color_of_vertex: Vec<usize>, // V
}

fn colour(vertices: usize, adjacency: &[Vec<usize>]) -> ColorPlan {
    // deterministic visit order: degree descending, id ascending
    let mut order: Vec<usize> = (0..vertices).collect();
    order.sort_by(|a, b| adjacency[*b].len().cmp(&adjacency[*a].len()).then_with(|| a.cmp(b)));
    let mut color_of = vec![usize::MAX; vertices];
    let mut marks = vec![0u32; vertices + 2];
    let mut epoch = 0u32;
    let mut color_count = 0usize;
    for &v in &order {
        epoch += 1; // epoch-stamped marks: no per-vertex reset pass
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
    // CSR pack: vertices grouped by colour, order-preserving within a colour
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
                    return false; // a same-tet same-colour pair is a silent race
                }
            }
        }
    }
    // color_vertices must be a permutation grouped by colour AND agree with
    // color_of_vertex — the agreement clause is what catches a PACKING bug
    // (the same-tet check alone passes a plan whose grouped order disagrees,
    // and the kernel dispatches FROM color_vertices)
    let mut seen = vec![false; plan.color_of_vertex.len()];
    for c in 0..plan.color_count {
        let (s, e) = (plan.color_offsets[c], plan.color_offsets[c + 1]);
        for &v in &plan.color_vertices[s..e] {
            if seen[v] || plan.color_of_vertex[v] != c {
                return false;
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
fn opt_no_same_tet_same_colour_and_deterministic() {
    // two tets sharing an edge: {0,1,2,3} and {1,2,4,5}
    let tets = [[0usize, 1, 2, 3], [1, 2, 4, 5]];
    let adjacency = tet_adjacency(6, &tets);
    let plan = colour(6, &adjacency);
    assert!(validate(&plan, &tets));
    // determinism: the same input colours identically
    let again = colour(6, &adjacency);
    assert_eq!(plan.color_of_vertex, again.color_of_vertex);
}

#[test]
fn opt_a_packing_bug_is_refused_even_when_the_colours_are_right() {
    // corrupt the PLAN's grouped order (swap vertices 1 and 4 between their
    // colour blocks): every same-tet pair still has different COLOURS, so
    // the same-tet check alone passes — but the kernel dispatches FROM
    // color_vertices, so wave colour-0 would run vertex 4 beside vertex 1
    // (they share tet {1,2,4,5}): the agreement clause is what refuses
    let tets = [[0usize, 1, 2, 3], [1, 2, 4, 5]];
    let adjacency = tet_adjacency(6, &tets);
    let mut plan = colour(6, &adjacency);
    let (c1, c4) = (plan.color_of_vertex[1], plan.color_of_vertex[4]);
    let p1 = plan.color_offsets[c1] + plan.color_vertices[plan.color_offsets[c1]..plan.color_offsets[c1 + 1]].iter().position(|&v| v == 1).unwrap();
    let p4 = plan.color_offsets[c4] + plan.color_vertices[plan.color_offsets[c4]..plan.color_offsets[c4 + 1]].iter().position(|&v| v == 4).unwrap();
    plan.color_vertices.swap(p1, p4);
    assert!(!validate(&plan, &tets), "the agreement clause must refuse a racing pack");
}

#[test]
fn opt_k4_clique_costs_four_colours() {
    let k4 = [[0usize, 1, 2, 3]];
    let adjacency = tet_adjacency(4, &k4);
    let plan = colour(4, &adjacency);
    assert_eq!(plan.color_count, 4, "a K4 clique alone needs 4");
    assert!(validate(&plan, &k4));
}

#[test]
fn opt_coloured_waves_land_both_deltas_where_one_wave_lost_one() {
    // one tet, vertices u=0 and v=3 share it — the naive wave lost du
    let tets = [[0usize, 1, 2, 3]];
    let adjacency = tet_adjacency(4, &tets);
    let plan = colour(4, &adjacency);
    assert!(validate(&plan, &tets));
    assert_ne!(plan.color_of_vertex[0], plan.color_of_vertex[3]);

    // the coloured wave schedule: apply each colour's updates in order,
    // every wave's writes complete before the next reads — additive
    // per-clique updates commute, so the total equals the sequential sum
    let mut scratch = 1.0f64;
    let deltas = [2.0f64, 3.0]; // du for vertex 0, dv for vertex 3
    for c in 0..plan.color_count {
        let (s, e) = (plan.color_offsets[c], plan.color_offsets[c + 1]);
        for &v in &plan.color_vertices[s..e] {
            if v == 0 {
                scratch += deltas[0];
            }
            if v == 3 {
                scratch += deltas[1];
            }
        }
    }
    assert_eq!(scratch, 6.0); // 1 + 2 + 3 — nothing lost, no locks
}

#[test]
fn opt_workgroups_are_ceil_len_over_64() {
    let tets = [[0usize, 1, 2, 3]];
    let adjacency = tet_adjacency(70, &tets); // 70 vertices, one tet
    let plan = colour(70, &adjacency);
    let len = plan.color_offsets[1] - plan.color_offsets[0];
    assert_eq!(len.div_ceil(64), 2); // 70 blocks -> 2 workgroups
}
"#
        .to_string(),
    }
}
