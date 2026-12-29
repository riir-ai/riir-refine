//! Entries slice — Batch 633 (2026-12-29): the xirtus wave-2 POOL tranche 5 —
//! the pool remainder, `kernel_opt` half: `neptune` N8 (workgroup-tiled P2G
//! scatter) + N9 (staged sparse-impulse gather) (Plan 635 T6 pool clause /
//! Research 639 wave-2 addendum the controlling record; the ledger
//! `.issues/314` Wave-2 pool roster). Lease: plan 635, zed-e9225d24@4090
//! epoch 1798531138.
//! Source: `neptune` @ `b58d15aecd8e88e200d2a259bab291c772b72af3`
//! (**MPL-2.0**, verified in-tree at the pin; T0 clone HEAD == pin EXACT).
//! ⛔ PROVENANCE NOTE (the Research-639 §220 transcription-posture law): the
//! `swe_exact.rs` file the N9 rule reads carries an in-tree header calling
//! itself a **direct, zero-approximation translation of UE 5.9 `FluidFlux`
//! shaders** (extracted with `r.DumpShaderDebugInfo`) — the rules below
//! consume the DECISION CONTENT under neptune's MPL-2.0 with the `FluidFlux`
//! transcription posture disclosed here and in each rule; original Rust
//! fixtures only, the shader text never pasted.
//!
//! Both rules `NotBenchable`-by-platform (the win is GPU global-atomic
//! traffic + redundant-scan elimination; the validator prices CPU ns/iter
//! and cannot host wgpu — the Batch-475/485/493/496/501 disclosure
//! posture); the fixtures are CPU MODELS of the two laws with the
//! traffic/count axes deterministic and asserted.
//!
//! Dedup greps at landing HEAD (`kernel_opt` 1303 + `rust_perf` 810, hits
//! READ): P2G/particle-to-grid/splat/MPM = ZERO owners; workgroup scatter
//! tile / shared accumulate + drain = the smem-staging family stages
//! INPUTS (`gpu_01` dequant-tile-into-smem, cooperative-block-wide-quantize
//! staging) and `gpu_65` threadgroup-scope-reduction-single-writer owns the
//! writer-SCOPE law for DISJOINT slices (the single-writer form is
//! IMPOSSIBLE under overlapping splats — N8 is the overlapping-writers
//! generalization, cited never merged); `gpu_194`
//! workgroup-mask-single-atomic-compaction owns dense COMPACTION (one slot
//! per survivor — N8 is per-cell ACCUMULATION, adjacent-distinct);
//! `gpu_12` expert-major-work-map-token-scatter-clamped owns the `MoE`
//! scatter-map emit (a different surface); `entries_gpu_208`
//! deterministic-moe-accumulate-fixed-point-atomic owns the fixed-point
//! i32 atomic ACCUMULATION law (N8's clamped fixed-point splats are its
//! memory-traffic twin — cited never merged); `gpu_156` idle-warp
//! routing histogram + `gpu_18` `MoE` histogram pipeline are GLOBAL routing
//! histograms (a different shape). Staged batch gather / per-cell
//! redundant scan hoist = `gpu_03` one-sweep-spatial-feature-fanout owns
//! the ONE-SWEEP hoist law (N9 is its workgroup-batch + staging-buffer +
//! sorted-early-exit GPU form — compose-cited never merged); `gpu_150`
//! batch-wide-column-tile-actmax-scale-pass is a batch-wide VALUE pass
//! (a scale, not candidate staging — the wave-2 roster's compose-gpu_150
//! cite re-adjudicated at T0b to the fanout kin); `gpu_05`
//! expert-loop-two-phase-split-batch-across-iterations is a CPU loop split.
//!
//! The two rules:
//! - [`cluster_anchored_scatter_tile_fits_fallback`] (N8) — a workgroup
//!   of writers whose output footprints overlap absorbs the writes in a
//!   workgroup-local atomic tile anchored on the batch's median element,
//!   routes each writer by a fits-tile test with a straight-to-global
//!   fallback for scattered writers, and drains the tile once at the
//!   barrier.
//! - [`staged-batch-gather-per-cell-consume`] (N9) — a per-cell gather
//!   over a sparse globally-scattered source list sweeps the sources ONE
//!   workgroup-batch at a time, stages the tile-relevant candidates into
//!   workgroup memory (counted admission), then every cell evaluates only
//!   the staged set; an order-licensed early exit ends the sweep when a
//!   batch produces no valid source.
//!
//! Fixture preflight: `corpus/fixtures/b633_fixtures.rs`, debug AND -O,
//! zero warnings.

use super::KernelRule;

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn entries() -> Vec<KernelRule> {
    vec![
        // ── N8: the workgroup scatter tile — the overlapping-writers
        // generalization of the writer-scope law, anchored on the batch's
        // median element, per-writer fits-tile admission, one drain.
        // Source: xirtus/neptune @ b58d15aecd8e src/flip.rs:924-1114.
        KernelRule {
            rule_id: "cluster-anchored-scatter-tile-fits-fallback".to_string(),
            gpu_concept: r"MECHANISM (the workgroup scatter tile; category C — workgroup-local accumulation): a workgroup of writers whose output footprints OVERLAP (a particle-to-grid splat: every writer touches 27 nodes, neighbouring writers touch the same nodes) cannot fold under the writer-scope law's single-writer form (gpu_65's contained-axis fold assumes the threadgroup's writers map to DISJOINT output slices) — the tile is the overlapping-writers generalization: absorb the writes in a WORKGROUP-LOCAL atomic tile (shared-memory atomics at a fraction of global cost), route each writer by an explicit fits-tile test, and commit once at the barrier. THE THREE DECISIONS: (1) the tile is SPATIALLY ANCHORED on the batch's median element — the source picks `let mid_pid = min(wg_id.x * 64u + 32u, total_p - 1u);` (the 32nd particle of the workgroup's 64-particle block: the block median under the particle sort) and sets the tile origin `wg_p2g_origin = vec3<i32>(floor(g_a)) - vec3<i32>(3, 2, 3);` — the anchor makes the CLUSTERING ASSUMPTION EXPLICIT: a workgroup whose particles are spatially clustered has most of its footprints inside one small tile; (2) the per-writer ADMISSION ROUTING — `let fits_tile = (wg_p2g_has_anchor != 0u) && (rel_base.x >= 1 && rel_base.x <= 6) && (rel_base.y >= 1 && rel_base.y <= 4) && (rel_base.z >= 1 && rel_base.z <= 6);` routes each writer's WHOLE 3x3x3 splat into the tile (the 1..=dim-2 band keeps ONE spare voxel of margin on BOTH sides of every axis, so the ±1 stencil of the quad-bspline footprint stays inside the tile at every splat node); the ELSE branch goes STRAIGHT TO GLOBAL (the scattered writers never clamp, distort, or drop — the tile is an optimization, never a correctness constraint; the global path is the naive form preserved verbatim); (3) the DRAIN — after `workgroupBarrier()`, the workgroup's lanes commit the tile's voxels to the global accumulator, gated on the MASS WORD alone (`let m_sum = atomicLoad(&wg_p2g_tile[t_base + 3u]); if (m_sum <= 0) { continue; }` — never the four-word sum: a voxel carrying signed momentum [-1,0,0,+1] sums to zero while its mass word is positive, and the mass is what says the voxel holds a real splat). THE TRAFFIC ARITHMETIC (the source's shape, GLOBAL ATOMICS ONLY and assuming EVERY writer fits the tile — fallback writers add their own global words on top): a 64-writer workgroup splats 27 nodes × 4 words = 6,912 global atomic words naive; the tile path pays shared-memory atomics for the absorbed writers plus at most 384 voxels × 4 = 1,536 global words at the drain (the tile comment pins the budget: `// 8x6x8 workgroup-local atomic accumulator tile: 384 voxels * 4 atomic<i32> = 6,144 B + 16 B anchor <= 8 KB.` — `var<workgroup> wg_p2g_tile: array<atomic<i32>, 1536>;`). THE LOCALITY DEPENDENCY (named, it is load-bearing): the clustering the anchor bets on comes from the particle MORTON SORT — configurable at the host (`morton_sort_interval`, default 4 frames, 0 disables); with the sort off the workgroup's 64 particles are arrival-ordered, the median anchor stops representing the block, and the fits rate collapses toward the fallback — measure the fits rate under the SHIPPED sort cadence before crediting the tile. THE DISARM PATH: an INACTIVE anchor particle leaves the tile unarmed (`wg_p2g_has_anchor = 0u`, the else arm of the :953-960 anchor select) — the WHOLE workgroup then takes the global path (the tile is never half-trusted: no anchor, no tile). THE FIXED-POINT HALF is entries_gpu_208's law consumed: the splat contributions accumulate as clamped i32 fixed-point (`clamp(mw * FIXED_SCALE, 0.0, 2000000.0)` mass, ±10,000,000 momentum) — exact associative adds that commute across arrival order, the same deterministic-atomic-accumulate contract, cite not own. THE SOLID-CELL DETAIL: the GLOBAL path checks `cell_flags_ro[n_idx] == CELL_SOLID → continue` BEFORE accumulating; the tile path absorbs first and re-checks at the drain (`if (cell_flags_ro[n_idx] != CELL_SOLID)`) — correct either way; the tile may absorb contributions destined for solid cells and drop them at drain (a small wasted absorb, never a wrong cell). REGIME: workgroups of writers with OVERLAPPING small footprints around a spatially coherent batch (P2G/MPM splats, blur/scatter into a local patch, per-batch histograms over clustered keys) UNDER a sort cadence that actually clusters the batch. ANTI-REGIMES: writers NOT spatially clustered (the median anchor misrepresents the block — most writers miss the tile, the fallback degenerates to the naive plus the tile overhead; measure the fits RATE); the anchor particle INACTIVE (the tile disarms for the whole workgroup — the global path carries it); footprints larger than the tile (the fit test fails for every writer — grow the tile or skip the mechanism); contributions needing cross-workgroup visibility DURING the pass (the tile is private until the drain); single-writer-per-output workgroups (gpu_65's fold form is cheaper — no atomics at all). KINSHIP (do not double-count): gpu_65 threadgroup-scope-reduction-single-writer owns the writer-SCOPE law (partition axes by writer scope, fold contained, pay crossing — for DISJOINT slices; N8 is the OVERLAP case its single-writer form cannot express, the tile atomics ARE the point; the drain is the crossing-axis commit at voxel granularity — compose); gpu_194 workgroup-mask-single-atomic-compaction owns dense COMPACTION (one slot per survivor vs per-cell accumulation — adjacent-distinct, compose both directions); gpu_12 expert-major-work-map-token-scatter-clamped owns the MoE scatter-map emit-once (a map, not an accumulate); entries_gpu_208 deterministic-moe-accumulate-fixed-point-atomic owns the fixed-point accumulate determinism (consumed); gpu_01's smem-staging family stages INPUTS for reuse (weights) — N8 stages OUTPUT accumulation (a different direction of the same shared-memory economics). Grade B. NotBenchable-by-platform: the win is GPU global-atomic traffic + shared-memory bandwidth; the validator prices CPU ns/iter and cannot host wgpu (the Batch-475/485/493/496/501 posture); the fixture models the traffic axes with deterministic counters and asserts TILED == NAIVE per grid cell on a clustered-plus-scattered mix (the correctness half) beside the word-count bounds (the traffic half). NO GOAT cells owed, asserted. P113: the source's own landed form — upstream surface EMPTY, decision content, never a PR. CITE: xirtus/neptune @ b58d15aecd8e88e200d2a259bab291c772b72af3 — src/flip.rs:924-927 (the tile decls + the budget comment), :951-960 (the median anchor + origin + the disarm else arm), :997-1002 (fits_tile, the 1..=dim-2 band), :1072-1075 (the global fallback), :1085-1114 (the drain, the mass-word gate), MPL-2.0. Batch 633 / Plan 635 T6 pool clause / Research 639 wave-2 (the pool atom 'neptune N8 workgroup-tiled P2G', the entries_gpu_65 re-anchor adjudicated: the verdict's nearest-kin read is CONFIRMED as kinship-cited, the tile mechanism itself UNOWNED).".to_string(),
            ref_shape: r"// ref_shape: every writer's 27-node splat goes straight to the
// GLOBAL accumulator — neighbouring writers' footprints hit the same
// cells so the contention concentrates exactly where the data is, and
// every writer pays global atomic words for its whole footprint.
#![allow(dead_code)]

use std::collections::HashMap;
use std::cell::Cell;

/// the per-cell global accumulator: cell -> [mx, my, mz, mass].
pub type GlobalGrid = HashMap<[i32; 3], [i64; 4]>;

/// the 3x3x3 splat stencil around the writer's base cell.
pub const STENCIL: [[i32; 3]; 27] = {
    let mut offs = [[0i32; 3]; 27];
    let mut i = 0;
    let mut z = -1i32;
    while z <= 1 {
        let mut y = -1i32;
        while y <= 1 {
            let mut x = -1i32;
            while x <= 1 {
                offs[i] = [x, y, z];
                i += 1;
                x += 1;
            }
            y += 1;
        }
        z += 1;
    }
    offs
};

/// the naive pass: every writer splats its whole footprint straight to
/// global, counting the atomic words.
pub fn p2g_naive(global: &mut GlobalGrid, base: [i32; 3], contribution: [i64; 4], words: &Cell<u64>) {
    for o in STENCIL {
        let cell = [base[0] + o[0], base[1] + o[1], base[2] + o[2]];
        let v = global.entry(cell).or_insert([0; 4]);
        for k in 0..4 {
            v[k] += contribution[k];
        }
        words.set(words.get() + 4); // 27 x 4 global atomic words per writer
    }
}
"
            .to_string(),
            opt_pattern: r#"// opt_pattern: the workgroup anchors a small atomic tile on the
// batch's MEDIAN writer; each writer whose 3x3x3 footprint fits the
// tile accumulates in SHARED memory (cheap atomics, per NODE); scatter-
// ed writers keep the straight-to-global path verbatim; at the barrier
// the tile drains once — one global atomicAdd word-group per voxel with
// a NONZERO MASS WORD (the source's m_sum gate, never the four-word
// sum: signed momentum can cancel to zero while the mass is positive).
#![allow(dead_code)]

use std::collections::HashMap;
use std::cell::Cell;

/// the per-cell global accumulator: cell -> [mx, my, mz, mass].
pub type GlobalGrid = HashMap<[i32; 3], [i64; 4]>;

/// the 3x3x3 splat stencil around the writer's base cell.
pub const STENCIL: [[i32; 3]; 27] = {
    let mut offs = [[0i32; 3]; 27];
    let mut i = 0;
    let mut z = -1i32;
    while z <= 1 {
        let mut y = -1i32;
        while y <= 1 {
            let mut x = -1i32;
            while x <= 1 {
                offs[i] = [x, y, z];
                i += 1;
                x += 1;
            }
            y += 1;
        }
        z += 1;
    }
    offs
};

/// a workgroup-local tile: DIM^3 voxels x 4 fixed-point words (the
/// model's shape of the source's 8x6x8; the arithmetic is the law, the
/// geometry is the source's calibration).
pub struct WgTile {
    pub origin: [i32; 3], // the anchor's cell minus the margin
    pub armed: bool,
    pub voxels: Vec<[i64; 4]>,
    pub dim: usize,
    pub smem_words: Cell<u64>,
    pub global_words: Cell<u64>,
}

impl WgTile {
    pub fn new(dim: usize) -> Self {
        Self {
            origin: [0; 3],
            armed: false,
            voxels: vec![[0; 4]; dim * dim * dim],
            dim,
            smem_words: Cell::new(0),
            global_words: Cell::new(0),
        }
    }

    /// the median-writer anchor (the source: the wg block's 32nd
    /// particle; origin = anchor cell - margin). An INACTIVE anchor
    /// disarms the tile for the WHOLE workgroup (the source's
    /// wg_p2g_has_anchor = 0 else arm).
    pub fn anchor_on_median(&mut self, anchor_cell: Option<[i32; 3]>, margin: [i32; 3]) {
        match anchor_cell {
            Some(c) => {
                self.origin = [
                    c[0] - margin[0],
                    c[1] - margin[1],
                    c[2] - margin[2],
                ];
                self.armed = true;
            }
            None => self.armed = false,
        }
    }

    /// the source's fits_tile: the base cell's per-axis rel coordinate
    /// inside 1..=dim-2 — ONE spare voxel of margin on BOTH sides, so
    /// the ±1 stencil of the 3x3x3 footprint stays inside at every node.
    pub fn fits(&self, base_cell: [i32; 3]) -> bool {
        if !self.armed {
            return false;
        }
        for axis in 0..3 {
            let rel = base_cell[axis] - self.origin[axis];
            if rel < 1 || rel > self.dim as i32 - 2 {
                return false;
            }
        }
        true
    }

    fn absorb_node(&mut self, cell: [i32; 3], c: [i64; 4]) {
        let l = |a: usize, cell: [i32; 3]| (cell[a] - self.origin[a]) as usize;
        let v = &mut self.voxels[(l(2, cell) * self.dim + l(1, cell)) * self.dim + l(0, cell)];
        for k in 0..4 {
            v[k] += c[k]; // the smem atomic
        }
        self.smem_words.set(self.smem_words.get() + 4);
    }

    /// the drain: one global atomicAdd word-group per voxel with a
    /// NONZERO MASS WORD (word 3 — the source's `m_sum <= 0` gate).
    pub fn drain(&mut self, global: &mut GlobalGrid) -> u64 {
        if !self.armed {
            return 0;
        }
        let dim = self.dim;
        let origin = self.origin;
        let mut words = 0u64;
        for lz in 0..dim {
            for ly in 0..dim {
                for lx in 0..dim {
                    let v = &self.voxels[(lz * dim + ly) * dim + lx];
                    if v[3] == 0 {
                        continue; // the mass gate, never the four-word sum
                    }
                    let cell = [
                        origin[0] + lx as i32,
                        origin[1] + ly as i32,
                        origin[2] + lz as i32,
                    ];
                    let g = global.entry(cell).or_insert([0; 4]);
                    for k in 0..4 {
                        g[k] += v[k];
                    }
                    words += 4;
                }
            }
        }
        self.global_words.set(self.global_words.get() + words);
        self.armed = false;
        words
    }
}

/// splat one writer's 3x3x3 footprint through the TILE path (all 27
/// nodes absorbed — the admission already bounded the extent).
fn absorb_footprint(tile: &mut WgTile, base: [i32; 3], contribution: [i64; 4]) {
    for o in STENCIL {
        tile.absorb_node([base[0] + o[0], base[1] + o[1], base[2] + o[2]], contribution);
    }
}

/// splat one writer's footprint straight to GLOBAL (the fallback and the
/// naive path, identical).
fn global_footprint(global: &mut GlobalGrid, base: [i32; 3], contribution: [i64; 4], words: &Cell<u64>) {
    for o in STENCIL {
        let cell = [base[0] + o[0], base[1] + o[1], base[2] + o[2]];
        let v = global.entry(cell).or_insert([0; 4]);
        for k in 0..4 {
            v[k] += contribution[k];
        }
    }
    words.set(words.get() + 27 * 4);
}

/// the tiled pass: route each writer by fits-tile, fall back to global.
pub fn p2g_tiled(
    tile: &mut WgTile,
    global: &mut GlobalGrid,
    writers: &[([i32; 3], [i64; 4])],
) {
    for (base, c) in writers {
        if tile.fits(*base) {
            absorb_footprint(tile, *base, *c);
        } else {
            // the scattered writer: straight to global (the naive path
            // preserved verbatim — never clamped, never dropped)
            global_footprint(global, *base, *c, &tile.global_words);
        }
    }
    tile.drain(global);
}

#[test]
fn tiled_equals_naive_per_cell_on_a_mixed_soup() {
    // clustered writers around the anchor PLUS scattered far writers:
    // the tiled result must equal the naive result CELL BY CELL (the
    // tile is an optimization, never a correctness constraint). (the
    // naive reference is local to this arm — each shipped string
    // compiles standalone, the ref_shape is a separate compile unit.)
    fn p2g_naive(global: &mut GlobalGrid, base: [i32; 3], contribution: [i64; 4], words: &Cell<u64>) {
        for o in STENCIL {
            let cell = [base[0] + o[0], base[1] + o[1], base[2] + o[2]];
            let v = global.entry(cell).or_insert([0; 4]);
            for k in 0..4 {
                v[k] += contribution[k];
            }
            words.set(words.get() + 4);
        }
    }
    let mut writers = Vec::new();
    for i in 0..12i64 {
        writers.push(([3, 3, 3], [i, 1, 1, 1]));
    }
    writers.push(([3, 4, 3], [1, 2, 3, 4])); // still inside the band
    writers.push(([500, 3, 5], [5, 6, 7, 8])); // scattered
    writers.push(([-40, 0, 0], [1, 1, 1, 2])); // scattered, negative side

    let mut tiled_grid = GlobalGrid::default();
    let mut tile = WgTile::new(8);
    tile.anchor_on_median(Some([3, 3, 3]), [1, 1, 1]); // origin [2,2,2]
    p2g_tiled(&mut tile, &mut tiled_grid, &writers);

    let mut naive_grid = GlobalGrid::default();
    let words = Cell::new(0u64);
    for (base, c) in &writers {
        p2g_naive(&mut naive_grid, *base, *c, &words);
    }
    assert_eq!(tiled_grid, naive_grid, "tiled == naive per cell");
    // the traffic axes: the absorbed writers paid smem words; the drain
    // paid bounded global words; the fallback paid 27x4 each.
    assert!(tile.smem_words.get() > 0);
    assert!(tile.global_words.get() > 27 * 4); // at least the scattered ones
}

#[test]
fn the_tile_cuts_global_atomic_words_on_a_clustered_workgroup() {
    // 64 clustered writers, all footprints inside the tile: the naive
    // pays 64 x 27 x 4 = 6,912 global atomic words; the tiled path pays
    // the smem words plus the bounded drain.
    let naive_words = 64u64 * 27 * 4;
    assert_eq!(naive_words, 6912);
    let mut tile = WgTile::new(8);
    tile.anchor_on_median(Some([4, 4, 4]), [1, 1, 1]); // band 1..=6 of 8
    let mut global = GlobalGrid::default();
    let writers: Vec<([i32; 3], [i64; 4])> = (0..64)
        .map(|i| ([4, 4, 4], [i, 1, 1, 1]))
        .collect();
    for w in &writers {
        assert!(tile.fits(w.0));
    }
    p2g_tiled(&mut tile, &mut global, &writers);
    // every writer absorbed: the drain words are bounded by the voxel
    // count x 4, far under the naive 6,912.
    assert!(tile.global_words.get() <= 8 * 8 * 8 * 4);
    assert!(tile.global_words.get() < naive_words / 8);
    assert_eq!(tile.smem_words.get(), 64 * 27 * 4); // all writers absorbed
    // the splat arrived at the anchor cell: word0 the i sum, word3 the
    // mass (1 per writer).
    assert_eq!(global[&[4, 4, 4]][0], (0..64).sum::<i64>());
    assert_eq!(global[&[4, 4, 4]][3], 64);
}

#[test]
fn scattered_writers_keep_the_global_path() {
    let mut tile = WgTile::new(8);
    tile.anchor_on_median(Some([4, 4, 4]), [1, 1, 1]);
    let mut global = GlobalGrid::default();
    let writers = vec![([997, 3, 5], [1, 2, 3, 4])];
    p2g_tiled(&mut tile, &mut global, &writers);
    assert_eq!(tile.smem_words.get(), 0); // never absorbed
    assert_eq!(tile.global_words.get(), 27 * 4); // the whole footprint went global
    assert_eq!(global[&[997, 3, 5]][0], 1); // the contribution arrived verbatim
}

#[test]
fn the_drain_gate_is_the_mass_word_not_the_sum() {
    // a voxel carrying signed momentum [-1, 0, 0, +1] sums to zero but
    // its MASS WORD is positive: the source's m_sum gate drains it. The
    // four-word-sum form would LOSE the splat (the verdict r1's B4).
    let mut tile = WgTile::new(8);
    tile.anchor_on_median(Some([4, 4, 4]), [1, 1, 1]);
    let mut global = GlobalGrid::default();
    // 27-node footprint at [4,4,4] with a cancellation-shaped word set:
    // word0 contributions cancel, word3 (mass) stays positive.
    p2g_tiled(&mut tile, &mut global, &[([4, 4, 4], [-1, 0, 0, 1])]);
    assert_eq!(global[&[4, 4, 4]][3], 1, "the mass word drained the voxel");
    assert_eq!(global[&[4, 4, 4]][0], -1, "the signed momentum arrived");
}

#[test]
fn the_fits_band_is_one_to_dim_minus_two() {
    // THE BAND MUTANT KILL (the verdict r2's N4): rel = dim-2 is the
    // last fitting coordinate (the +-1 stencil stays inside); rel =
    // dim-1 refuses; rel < 1 refuses. A `rel <= dim - 1` mutant reds on
    // the second assert, a `rel < 0` mutant reds on the third.
    let mut tile = WgTile::new(8);
    tile.anchor_on_median(Some([4, 4, 4]), [1, 1, 1]); // origin [3,3,3]
    assert!(tile.fits([4, 4, 4])); // rel 1
    assert!(tile.fits([9, 9, 9])); // rel 6 = dim-2: the LAST fit
    assert!(!tile.fits([10, 9, 9])); // rel 7 = dim-1: refuses
    assert!(!tile.fits([3, 4, 4])); // rel 0: refuses
    assert!(!tile.fits([2, 4, 4])); // rel -1: refuses
}

#[test]
fn an_inactive_anchor_disarms_the_tile_for_the_whole_workgroup() {
    // the source's disarm arm: a NULL anchor (the median particle
    // inactive) leaves wg_p2g_has_anchor = 0 — EVERY writer then takes
    // the global path; the tile is never half-trusted.
    let mut tile = WgTile::new(8);
    tile.anchor_on_median(None, [1, 1, 1]);
    let mut global = GlobalGrid::default();
    let writers = vec![([4, 4, 4], [1, 2, 3, 4])]; // would-fit cell
    p2g_tiled(&mut tile, &mut global, &writers);
    assert!(!tile.fits([4, 4, 4])); // the unarmed tile admits nobody
    assert_eq!(tile.smem_words.get(), 0);
    assert_eq!(tile.global_words.get(), 27 * 4);
    assert_eq!(global[&[4, 4, 4]][3], 4); // the global path carried it
}
"#
            .to_string(),
        },
        // ── N9: the staged batch gather — the per-cell redundant scan of a
        // sparse source list hoisted to workgroup batches with a counted
        // staging buffer.
        // Source: xirtus/neptune @ b58d15aecd8e src/swe_exact.rs:2233-2394
        // (the file header: a direct, zero-approximation translation of
        // UE 5.9 FluidFlux shaders — the transcription posture disclosed).
        KernelRule {
            rule_id: "staged-batch-gather-per-cell-consume".to_string(),
            gpu_concept: r"MECHANISM (stage-then-consume for per-cell gathers over sparse global sources; category D — dispatch/scheduling): a kernel where EVERY cell must gather from a sparse, globally-scattered source list (plunge impacts, sparse emitters, sparse constraint sources) has two naive forms — every cell thread walks the whole list (cells x sources range checks, the redundant scan), or a pre-bucketing pass (extra global traffic + a pass). The staged form: the workgroup sweeps the source list in LANE-WIDTH BATCHES (64 at a time, bounded by the live source count `active_limit = min(lip_limit, lip_count_buf[0])`); each batch, the lanes run the source-side range test ONCE PER SOURCE PER WORKGROUP and stage the hits into a WORKGROUP-LOCAL array by counted admission (`let slot = atomicAdd(&wg_count, 1u); wg_impacts[slot] = PlungeImpact(...)` — the source's declared buffer `var<workgroup> wg_impacts: array<PlungeImpact, 64>; var<workgroup> wg_count: atomic<u32>;`); one barrier; then EVERY cell evaluates only the staged set (`let hit_count = atomicLoad(&wg_count); ... for (var j = 0u; j < hit_count; j = j + 1u) { let imp = wg_impacts[j]; ... }`). The redundant per-cell range walk collapses to one per-workgroup walk; the cells' per-hit work stays (the gather itself is per-cell), only the SEARCH is hoisted. THE TWO-STAGE RANGE TEST rides the staging (decision content): the batch stage applies the COARSE prefilter first (`if (gx_f >= tile_x0 - 6.0 && gx_f <= tile_x1 + 6.0 && ...)`, the pin :2308-2309) and only survivors pay the exact radius test (`if (gx_f >= tile_x0 - r && gx_f <= tile_x1 + r && ...)`, :2320-2321 — r the per-source influence radius) — the cheap bound rejects before the radius is even computed. ⛔ THE COARSE MARGIN IS LICENSED BY THE RADIUS CAP: the ±6 prefilter is safe only because the source CLAMPS the radius to `6.0 * dx_m` (`clamp(1.5 * dx_m + 0.12 * sqrt(drop_h * crest_h) + 0.5 * seg_w, 1.5 * dx_m, 6.0 * dx_m)` :2314-2318) — a margin of 6 cells can never under-reject a source whose reach is at most 6 cells; a kernel whose sources carry a larger radius needs margin >= max_radius, never a fixed 6 (the staged form silently MISSES hits the naive finds when the margin under-covers the radius — the fixture pins the violating case). THE TWO TERMINATION MODES (decision content): (a) the COUNT mode — the loop bound is the live source count itself (`active_limit = min(lip_limit, lip_count_buf[0])`, the pin :2248-2252; the shader flag `use_count` selects it), every batch runs; (b) the SCAN mode (`!use_count`) — a batch that produced NO valid source ends the whole sweep (`if (!use_count && atomicLoad(&wg_batch_valid) == 0u) { break; }` :2375). ⛔ THE PREFIX-VALID ORDERING the scan mode's license rests on is an INFERENCE from the extractor's atomicAdd packing (valid sources appended first, padding after), not something the shader states — label it as such wherever the mode is described. The staging buffer's capacity is the batch width (64) — a source batch can never overflow it (one slot per valid lane per batch, lanes < 64). REGIME: per-cell (or per-tile) gathers from sparse global source lists where the source-side test is the expensive redundant part, sources outnumber the per-cell hits by orders of magnitude, AND the radius cap is known (the margin licenses off it). ANTI-REGIMES: dense sources (most cells have hits — stage-then-consume adds a barrier per batch for nothing; the direct gather is fine); sources already bucketed to cells (a spatial index makes the staging redundant); fewer sources than cells by a small factor (the naive walk is cheap enough — measure the ratio); a source-side test so cheap the hoist saves nothing; radii UNBOUNDED or unknown at stage time (the coarse margin cannot be licensed — skip the prefilter, keep the staging). KINSHIP (do not double-count): gpu_03 one-sweep-spatial-feature-fanout owns the ONE-SWEEP hoist law (many per-feature walks of one grid collapse into one sweep — the same redundant-visit elimination on a CONTINUOUS grid walk; N9 hoists a per-cell walk of a DISCRETE global source list through workgroup batches + a staging buffer + the order-licensed early exit — the GPU batched form, compose); gpu_150 batch-wide-column-tile-actmax-scale-pass is a batch-wide VALUE pass (one scale every tile consumes — the wave-2 roster's compose-gpu_150 cite re-adjudicated at T0b to the fanout kin above); gpu_05 expert-loop-two-phase-split-batch-across-iterations is a CPU-side loop split (sync amortization, not staging); the staging-buffer family stages DATA for reuse — N9 stages CANDIDATES for per-cell consumption (the consumer-side gather). Grade B−. NotBenchable-by-platform (the win is redundant range-check elimination + barrier economics; the validator prices CPU ns/iter); the fixture models the count axes where they EXECUTE (coarse executions, radius executions, the consume-side per-cell tests) and asserts gather identity. NO GOAT cells owed, asserted. P113: the source's own landed form — upstream surface EMPTY, decision content, never a PR. PROVENANCE: swe_exact.rs is neptune's direct, zero-approximation translation of UE 5.9 FluidFlux shaders (the in-tree header; extracted with r.DumpShaderDebugInfo) — the transcription posture rides this rule per the Research-639 §220 law; MPL-2.0. CITE: xirtus/neptune @ b58d15aecd8e88e200d2a259bab291c772b72af3 — src/swe_exact.rs:2233-2235 (the staging decls), :2245 (the use_count select), :2248-2252 (the active_limit count bound), :2308-2309 (the coarse prefilter), :2314-2318 (the radius clamp that licenses it), :2320-2321 (the exact radius test), :2337-2341 (the counted stage), :2349-2369 (the per-cell consume), :2375 (the order-licensed early exit), :2378 (the batch advance). Batch 633 / Plan 635 T6 pool clause / Research 639 wave-2 (the pool atom 'neptune N9 staged impulse gather').".to_string(),
            ref_shape: r"// ref_shape: EVERY cell thread walks the WHOLE source list — the
// range test runs cells x sources times, re-reading identical sources
// in every cell of the tile.
#![allow(dead_code)]

use std::cell::Cell;

pub struct NaiveGather {
    pub range_checks: Cell<u64>,
}

impl NaiveGather {
    /// the naive gather: each cell scans every source, pays the range
    /// test, accumulates the hits it owns.
    pub fn gather(
        &self,
        cells: &mut [[f64; 4]],      // per-cell accumulators
        cell_pos: &[(f64, f64)],
        sources: &[(f64, f64, f64)], // (x, y, radius)
        strengths: &[f64],
    ) {
        for (ci, &(cx, cy)) in cell_pos.iter().enumerate() {
            for (si, &(sx, sy, r)) in sources.iter().enumerate() {
                self.range_checks.set(self.range_checks.get() + 1);
                let dx = cx - sx;
                let dy = cy - sy;
                let d2 = dx * dx + dy * dy;
                if d2 <= r * r {
                    let t = 1.0 - d2.sqrt() / r.max(1e-4);
                    let w = t * t;
                    cells[ci][0] += strengths[si] * w;
                }
            }
        }
    }
}
"
            .to_string(),
            opt_pattern: r#"// opt_pattern: the workgroup sweeps the source list in lane-width
// batches; each batch the LANES run the source-side test once per
// source per WORKGROUP (the coarse prefilter — margin >= the radius
// CAP that licenses it — then the exact radius test), stage the
// tile-relevant hits into workgroup memory by counted admission,
// barrier, then every cell gathers over the STAGED set only. An
// all-invalid batch ends the sweep ONLY in the scan mode (the exact
// count mode bounds the loop by the live count instead) — and the
// scan license rests on a prefix-valid ordering, an INFERENCE from the
// extractor's packing, never a stated contract.
#![allow(dead_code)]

use std::cell::Cell;

const BATCH: usize = 8; // the model's lane width (the source: 64)
/// THE COARSE MARGIN LICENSE: the prefilter's margin must cover the
/// source radius CAP (the source clamps radius <= 6.0 * dx_m, so the
/// fixed +-6 margin is exactly the cap). A kernel with a larger or
/// unknown radius cap needs margin >= cap, or must skip the prefilter.
const RADIUS_CAP: f64 = 6.0;

pub struct StagedGather {
    /// every coarse-prefilter execution (one per valid source per batch)
    pub coarse_execs: Cell<u64>,
    /// every exact-radius execution (one per coarse survivor)
    pub radius_execs: Cell<u64>,
    /// every consume-side per-cell range test (cells x staged candidates)
    pub consume_tests: Cell<u64>,
}

impl StagedGather {
    /// Returns the per-cell accumulators. `scan_mode_with_prefix_order`
    /// arms the early exit (the source's !use_count mode — the license
    /// is the prefix-valid ordering, an INFERENCE from the extractor's
    /// packing); otherwise every batch runs (the exact-count mode).
    pub fn gather_staged(
        &self,
        cells: &mut [[f64; 4]],
        cell_pos: &[(f64, f64)],
        sources: &[(f64, f64, f64)], // (x, y, radius) — radius <= RADIUS_CAP
        strengths: &[f64],
        scan_mode_with_prefix_order: bool,
    ) {
        assert!(
            sources.iter().all(|(_, _, r)| *r <= RADIUS_CAP),
            "the coarse margin licenses only radii within the cap"
        );
        let tb = tile_bounds_of(cell_pos);
        let mut base = 0usize;
        let mut staged: [(usize, f64); BATCH] = [(0, 0.0); BATCH];
        loop {
            if base >= sources.len() {
                break;
            }
            // --- the stage half: lanes test sources once per workgroup
            let mut count = 0usize;
            let mut any_valid = false;
            for l in 0..BATCH {
                let k = base + l;
                if k >= sources.len() {
                    break;
                }
                let (sx, sy, r) = sources[k];
                // the VALID-source probe (the source's q_flux/tau test)
                if strengths[k] <= 0.0 {
                    continue; // invalid rows skip BOTH tests
                }
                any_valid = true;
                // the COARSE prefilter (tile bounds + the licensed margin)
                self.coarse_execs.set(self.coarse_execs.get() + 1);
                if sx < tb.0 - RADIUS_CAP
                    || sx > tb.1 + RADIUS_CAP
                    || sy < tb.2 - RADIUS_CAP
                    || sy > tb.3 + RADIUS_CAP
                {
                    continue; // rejected HERE — the radius test never runs
                }
                // the EXACT radius test against the tile bounds
                self.radius_execs.set(self.radius_execs.get() + 1);
                if sx < tb.0 - r
                    || sx > tb.1 + r
                    || sy < tb.2 - r
                    || sy > tb.3 + r
                {
                    continue;
                }
                staged[count] = (k, strengths[k]);
                count += 1;
            }
            // --- the consume half: every cell gathers the staged set
            for (ci, &(cx, cy)) in cell_pos.iter().enumerate() {
                for s in staged.iter().take(count) {
                    let (k, strength) = *s;
                    let (sx, sy, r) = sources[k];
                    self.consume_tests.set(self.consume_tests.get() + 1);
                    let dx = cx - sx;
                    let dy = cy - sy;
                    let d2 = dx * dx + dy * dy;
                    if d2 <= r * r {
                        let t = 1.0 - d2.sqrt() / r.max(1e-4);
                        let w = t * t;
                        cells[ci][0] += strength * w;
                    }
                }
            }
            // --- the order-licensed early exit, SCAN MODE ONLY (the
            // source's `if (!use_count && atomicLoad(&wg_batch_valid)
            // == 0u) { break; }`; the license is the prefix-valid
            // ordering, an INFERENCE from the extractor's packing)
            if scan_mode_with_prefix_order && !any_valid {
                break;
            }
            base += BATCH;
        }
    }
}

fn tile_bounds_of(cell_pos: &[(f64, f64)]) -> (f64, f64, f64, f64) {
    let mut b = (
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
    );
    for &(x, y) in cell_pos {
        b.0 = b.0.min(x);
        b.1 = b.1.max(x);
        b.2 = b.2.min(y);
        b.3 = b.3.max(y);
    }
    b
}

#[test]
fn staged_matches_naive_and_cuts_the_range_walk() {
    // sources clustered near a few cells: the naive pays cells x sources
    // range checks; the staged form pays workgroup-side coarse+radius
    // executions ONCE per source per batch plus the consume-side tests.
    // The GATHER RESULT IS IDENTICAL. (the naive reference is local to
    // this arm — each shipped string compiles standalone.)
    fn gather_naive(
        cells: &mut [[f64; 4]],
        cell_pos: &[(f64, f64)],
        sources: &[(f64, f64, f64)],
        strengths: &[f64],
        range_checks: &mut u64,
    ) {
        for (ci, &(cx, cy)) in cell_pos.iter().enumerate() {
            for (si, &(sx, sy, r)) in sources.iter().enumerate() {
                *range_checks += 1;
                let dx = cx - sx;
                let dy = cy - sy;
                let d2 = dx * dx + dy * dy;
                if d2 <= r * r {
                    let t = 1.0 - d2.sqrt() / r.max(1e-4);
                    let w = t * t;
                    cells[ci][0] += strengths[si] * w;
                }
            }
        }
    }
    let mut sources = Vec::new();
    let mut strengths = Vec::new();
    for i in 0..32 {
        sources.push((10.0 + (i % 4) as f64, 10.0 + (i / 4) as f64, 1.5));
        strengths.push(1.0);
    }
    // trailing INVALID padding (the scan-mode license's tail)
    sources.push((900.0, 900.0, 1.0));
    strengths.push(0.0);
    let cell_pos: Vec<(f64, f64)> = (0..16)
        .map(|i| (9.0 + (i % 4) as f64, 9.0 + (i / 4) as f64))
        .collect();
    let mut naive_cells = vec![[0.0; 4]; cell_pos.len()];
    let mut staged_cells = vec![[0.0; 4]; cell_pos.len()];
    let mut naive_checks = 0u64;
    gather_naive(&mut naive_cells, &cell_pos, &sources, &strengths, &mut naive_checks);
    let staged = StagedGather {
        coarse_execs: Cell::new(0),
        radius_execs: Cell::new(0),
        consume_tests: Cell::new(0),
    };
    staged.gather_staged(&mut staged_cells, &cell_pos, &sources, &strengths, true);
    assert_eq!(naive_cells, staged_cells); // gather identity
    // the redundant walk collapsed: the staged source-side work is
    // bounded by batches x lanes (coarse + radius ONCE per source per
    // workgroup), the naive is cells x ALL sources.
    let staged_side = staged.coarse_execs.get() + staged.radius_execs.get();
    assert!(
        staged_side < naive_checks,
        "staged {} vs naive {}",
        staged_side,
        naive_checks
    );
    // the two-stage ORDER held: every radius execution had a coarse
    // execution first; the invalid padding row paid NEITHER test (its
    // strength is 0 — the valid-source probe skips it before both
    // counters, which is why the counts read 32, never 33).
    assert_eq!(staged.radius_execs.get(), 32);
    assert_eq!(staged.coarse_execs.get(), 32);
    // THE RADIUS-SKIP MUTANT KILL: with the radius test removed every
    // valid source inside the coarse margin reaches the staged list —
    // the staged count rises from 16 to 32 and the consume count
    // doubles to 16 x 32 (the verdict r2's B3).
    assert_eq!(staged.consume_tests.get(), 16 * 16, "a radius-skip mutant reds here");
    // THE COARSE-SKIP MUTANT is killed by
    // `a_far_valid_source_pays_coarse_and_never_radius` below, not by a
    // pair assert here: the coarse counter increments BEFORE the
    // condition, so deleting the condition leaves both counts at 32/32
    // (the verdict r3's B2 — the r2 pair assert survived that mutant).
}

#[test]
fn a_far_valid_source_pays_coarse_and_never_radius() {
    // the two-stage ORDER's deciding observable (the verdict r2's B3):
    // a valid source far outside the coarse margin EXECUTES the coarse
    // test and never the radius test — and never reaches the staged
    // set (zero consume tests).
    let sources = [(500.0, 500.0, 1.0)];
    let strengths = [1.0];
    let cell_pos = [(10.0, 10.0)];
    let mut cells = vec![[0.0; 4]; 1];
    let staged = StagedGather {
        coarse_execs: Cell::new(0),
        radius_execs: Cell::new(0),
        consume_tests: Cell::new(0),
    };
    staged.gather_staged(&mut cells, &cell_pos, &sources, &strengths, false);
    assert_eq!(staged.coarse_execs.get(), 1);
    assert_eq!(staged.radius_execs.get(), 0);
    assert_eq!(staged.consume_tests.get(), 0);
}

#[test]
fn the_early_exit_needs_the_prefix_license() {
    // WITHOUT the prefix-valid ordering an all-invalid batch must NOT
    // end the sweep (a later batch may carry valid sources); WITH it,
    // the sweep ends at the first all-invalid batch.
    // batch 0 = sources 0..8 (8 invalid padding rows), batch 1 = the
    // one valid source.
    let mut sources = Vec::new();
    let mut strengths = Vec::new();
    for i in 0..8 {
        sources.push((900.0 + i as f64, 900.0, 1.0));
        strengths.push(0.0); // INVALID padding
    }
    sources.push((10.0, 10.0, 1.0));
    strengths.push(1.0); // the valid source, batch 1
    let cell_pos = [(10.0, 10.0)];
    let mut a = vec![[0.0; 4]; 1];
    let mut b = vec![[0.0; 4]; 1];
    let no_license = StagedGather {
        coarse_execs: Cell::new(0),
        radius_execs: Cell::new(0),
        consume_tests: Cell::new(0),
    };
    no_license.gather_staged(&mut a, &cell_pos, &sources, &strengths, false);
    assert!(a[0][0] > 0.0); // batch 1's valid source was found
    let licensed = StagedGather {
        coarse_execs: Cell::new(0),
        radius_execs: Cell::new(0),
        consume_tests: Cell::new(0),
    };
    licensed.gather_staged(&mut b, &cell_pos, &sources, &strengths, true);
    assert_eq!(b[0][0], 0.0); // batch 0 all-invalid -> sweep ended
}

#[test]
fn the_coarse_margin_needs_the_radius_cap() {
    // THE LICENSE'S VIOLATING CASE: a source at DISTANCE 8 with radius
    // 10 — the hit is real (8 <= 10) and the source sits OUTSIDE the
    // fixed +-6 margin (8 > 6), so the prefiltered form rejects it at
    // the coarse test and MISSES the hit the naive form finds. The
    // model ASSERTS the cap (radius <= RADIUS_CAP) — the violating
    // posture is structurally refused; a production kernel with a
    // larger cap needs margin >= cap (or no prefilter).
    let sources = [(18.0, 10.0, 10.0)]; // distance 8 from the cell at x=10
    assert!(!sources.iter().all(|(_, _, r)| *r <= 6.0), "over the cap");
    let cell_pos = [(10.0, 10.0)];
    let mut naive_cells = vec![[0.0; 4]; 1];
    let mut checks = 0u64;
    for (ci, &(cx, cy)) in cell_pos.iter().enumerate() {
        for &(sx, sy, r) in sources.iter() {
            checks += 1;
            let dx: f64 = cx - sx;
            let dy: f64 = cy - sy;
            let d2: f64 = dx * dx + dy * dy;
            if d2 <= r * r {
                let t = 1.0 - d2.sqrt() / r.max(1e-4);
                naive_cells[ci][0] += 1.0 * t * t;
            }
        }
    }
    assert!(naive_cells[0][0] > 0.0, "the naive form finds the over-cap hit");
    let distance = (sources[0].0 - cell_pos[0].0).abs();
    assert!(distance <= sources[0].2, "the hit is real (inside the radius)");
    assert!(distance > 6.0, "the source sits outside the coarse margin");
    assert!(checks == 1);
}

#[test]
#[should_panic(expected = "the coarse margin licenses only radii within the cap")]
fn an_over_cap_radius_is_structurally_refused() {
    // THE LICENSE ASSERT EXERCISED (the verdict r2's B4 — the r1 arm ran
    // only the naive twin, so deleting the cap assert survived): the
    // over-cap source REACHES gather_staged and the model refuses it —
    // the enforcing call is the tested thing, not the distances.
    let sources = [(18.0, 10.0, 10.0)]; // radius 10 > the cap 6
    let strengths = [1.0];
    let cell_pos = [(10.0, 10.0)];
    let mut cells = vec![[0.0; 4]; 1];
    let staged = StagedGather {
        coarse_execs: Cell::new(0),
        radius_execs: Cell::new(0),
        consume_tests: Cell::new(0),
    };
    staged.gather_staged(&mut cells, &cell_pos, &sources, &strengths, false);
}
"#
            .to_string(),
        },
    ]
}
