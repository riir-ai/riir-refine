//! Batch 633 `kernel_opt` fixture preflight — the xirtus wave-2 POOL tranche
//! 5, the pool remainder kernel half (Plan 635 T6 pool clause / Research 639
//! wave-2 addendum). Source: neptune @ `b58d15aecd8e88e200d2a259bab291c772b72af3`
//! (MPL-2.0, T0 clone HEAD == pin EXACT). ⛔ PROVENANCE: `swe_exact.rs` is
//! neptune's direct, zero-approximation translation of UE 5.9 FluidFlux
//! shaders (the in-tree header) — the transcription posture rides the N9
//! rule per the Research-639 §220 law. ORIGINAL MODELS ONLY (the shader
//! text is never pasted; the arms are Rust models of the two laws' DECISIONS).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b633_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Arms:
//! - f633_n8_tiled_equals_naive: the tiled path equals the naive path CELL
//!   BY CELL on a clustered-plus-scattered mix (27-node footprints, a
//!   per-cell global grid) — the tile is an optimization, never a
//!   correctness constraint.
//! - f633_n8_traffic: the global-atomic word bound — naive 64x27x4 = 6912
//!   words; the tiled path's global words bounded by the drain (the
//!   GLOBAL-ATOMICS-ONLY figure: fallback writers add their own).
//! - f633_n8_fallback: scattered writers keep the global path verbatim.
//! - f633_n8_mass_gate: the drain gates on the MASS WORD (word 3), never
//!   the four-word sum — a signed-momentum voxel [-1,0,0,+1] drains.
//! - f633_n8_disarm: an inactive anchor disarms the tile for the whole
//!   workgroup (every writer global).
//! - f633_n8_margin_band: the fits band is 1..=dim-2 (the ±1 stencil stays
//!   inside at every node); rel = dim-1 refuses.
//! - f633_n9_identity_and_counts: gather identity + the count axes counted
//!   WHERE THEY EXECUTE (coarse execs, radius execs, consume-side tests);
//!   a coarse-skip mutant reds via f633_n9_two_stage_order (the far source would reach the radius test).
//! - f633_n9_over_cap_call_is_refused + f633_n9_shrunken_margin_reds_
//!   the_license: the coarse_margin PARAMETER law exercised through a
//!   REAL gather_staged call (should_panic at radius 10 > the cap 6;
//!   catch_unwind at margin 3 < radius 5 — the verdict r2's B4).
//! - f633_n9_early_exit_license: the scan mode's early exit needs the
//!   prefix-valid ordering (an inference from the extractor's packing);
//!   the exact-count mode runs every batch.
//! - f633_n9_margin_license: the coarse margin covers the radius CAP; an
//!   over-cap radius is the violating posture the license exists for.

// ───── N8 model: the workgroup scatter tile ─────

use std::collections::HashMap;

const TILE_DIM: usize = 8; // the model's 8^3 tile (the band 1..=6 like the source's x/z)
const WORDS_PER_NODE: usize = 4;

type GlobalGrid = HashMap<[i32; 3], [i64; 4]>;

const STENCIL: [[i32; 3]; 27] = {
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

struct WgTile {
    origin: [i32; 3],
    armed: bool,
    voxels: Vec<[i64; 4]>,
    smem_words: u64,
    global_words: u64,
}

impl WgTile {
    fn new() -> Self {
        Self {
            origin: [0; 3],
            armed: false,
            voxels: vec![[0; 4]; TILE_DIM * TILE_DIM * TILE_DIM],
            smem_words: 0,
            global_words: 0,
        }
    }
    fn anchor(&mut self, anchor_cell: Option<[i32; 3]>, margin: [i32; 3]) {
        match anchor_cell {
            Some(c) => {
                self.origin = [c[0] - margin[0], c[1] - margin[1], c[2] - margin[2]];
                self.armed = true;
            }
            None => self.armed = false,
        }
    }
    /// the band 1..=dim-2 per axis: the ±1 stencil stays inside.
    fn fits(&self, cell: [i32; 3]) -> bool {
        if !self.armed {
            return false;
        }
        for a in 0..3 {
            let rel = cell[a] - self.origin[a];
            if rel < 1 || rel > TILE_DIM as i32 - 2 {
                return false;
            }
        }
        true
    }
    fn absorb_node(&mut self, cell: [i32; 3], c: [i64; 4]) {
        let l = |a: usize, cell: [i32; 3]| (cell[a] - self.origin[a]) as usize;
        let v = &mut self.voxels[(l(2, cell) * TILE_DIM + l(1, cell)) * TILE_DIM + l(0, cell)];
        for k in 0..4 {
            v[k] += c[k];
        }
        self.smem_words += WORDS_PER_NODE as u64;
    }
    /// the drain gates on the MASS WORD (word 3), never the sum.
    fn drain(&mut self, global: &mut GlobalGrid) -> u64 {
        if !self.armed {
            return 0;
        }
        let mut words = 0u64;
        for lz in 0..TILE_DIM {
            for ly in 0..TILE_DIM {
                for lx in 0..TILE_DIM {
                    let v = &self.voxels[(lz * TILE_DIM + ly) * TILE_DIM + lx];
                    if v[3] == 0 {
                        continue;
                    }
                    let cell = [
                        self.origin[0] + lx as i32,
                        self.origin[1] + ly as i32,
                        self.origin[2] + lz as i32,
                    ];
                    let g = global.entry(cell).or_insert([0; 4]);
                    for k in 0..4 {
                        g[k] += v[k];
                    }
                    words += WORDS_PER_NODE as u64;
                }
            }
        }
        self.global_words += words;
        self.armed = false;
        words
    }
}

fn p2g_naive(global: &mut GlobalGrid, base: [i32; 3], c: [i64; 4], words: &mut u64) {
    for o in STENCIL {
        let cell = [base[0] + o[0], base[1] + o[1], base[2] + o[2]];
        let v = global.entry(cell).or_insert([0; 4]);
        for k in 0..4 {
            v[k] += c[k];
        }
        *words += WORDS_PER_NODE as u64;
    }
}

fn p2g_tiled(tile: &mut WgTile, global: &mut GlobalGrid, writers: &[([i32; 3], [i64; 4])]) {
    for (base, c) in writers {
        if tile.fits(*base) {
            for o in STENCIL {
                tile.absorb_node([base[0] + o[0], base[1] + o[1], base[2] + o[2]], *c);
            }
        } else {
            for o in STENCIL {
                let cell = [base[0] + o[0], base[1] + o[1], base[2] + o[2]];
                let v = global.entry(cell).or_insert([0; 4]);
                for k in 0..4 {
                    v[k] += c[k];
                }
            }
            tile.global_words += 27 * WORDS_PER_NODE as u64;
        }
    }
    tile.drain(global);
}

#[test]
fn f633_n8_tiled_equals_naive() {
    // clustered writers around the anchor PLUS scattered far writers:
    // tiled == naive CELL BY CELL (the tile is an optimization, never a
    // correctness constraint).
    let mut writers = Vec::new();
    for i in 0..12i64 {
        writers.push(([4, 4, 4], [i, 1, 1, 1]));
    }
    writers.push(([4, 5, 4], [1, 2, 3, 4])); // inside the band
    writers.push(([500, 3, 5], [5, 6, 7, 8])); // scattered
    writers.push(([-40, 0, 0], [1, 1, 1, 2])); // scattered, negative side

    let mut tiled_grid = GlobalGrid::default();
    let mut tile = WgTile::new();
    tile.anchor(Some([5, 5, 5]), [1, 1, 1]);
    p2g_tiled(&mut tile, &mut tiled_grid, &writers);

    let mut naive_grid = GlobalGrid::default();
    let mut naive_words = 0u64;
    for (base, c) in &writers {
        p2g_naive(&mut naive_grid, *base, *c, &mut naive_words);
    }
    assert_eq!(tiled_grid, naive_grid, "tiled == naive per cell");
    assert_eq!(naive_words, writers.len() as u64 * 27 * 4);
}

#[test]
fn f633_n8_traffic() {
    // the source's shape: 64 writers x 27 nodes x 4 words = 6,912 naive
    // global words; the tiled path (all writers absorbed) pays the smem
    // words plus the bounded drain. The 6,912 -> <=1,536 figure covers
    // GLOBAL ATOMICS ONLY and assumes every writer fits the tile —
    // fallback writers add their own words.
    let naive_words = 64u64 * 27 * 4;
    assert_eq!(naive_words, 6912);
    let mut tile = WgTile::new();
    tile.anchor(Some([5, 5, 5]), [1, 1, 1]);
    let mut global = GlobalGrid::default();
    let writers: Vec<([i32; 3], [i64; 4])> = (0..64).map(|i| ([5, 5, 5], [i, 1, 1, 1])).collect();
    for w in &writers {
        assert!(tile.fits(w.0));
    }
    p2g_tiled(&mut tile, &mut global, &writers);
    assert_eq!(tile.smem_words, 64 * 27 * 4); // every writer absorbed
    assert!(tile.global_words <= (TILE_DIM * TILE_DIM * TILE_DIM * 4) as u64);
    assert!(tile.global_words < naive_words / 8);
    assert_eq!(global[&[5, 5, 5]][0], (0..64).sum::<i64>()); // word0: the i sum
    assert_eq!(global[&[5, 5, 5]][3], 64); // word3: the mass, 1 per writer
}

#[test]
fn f633_n8_fallback() {
    let mut tile = WgTile::new();
    tile.anchor(Some([5, 5, 5]), [1, 1, 1]);
    let mut global = GlobalGrid::default();
    p2g_tiled(&mut tile, &mut global, &[([997, 3, 5], [1, 2, 3, 4])]);
    assert_eq!(tile.smem_words, 0);
    assert_eq!(tile.global_words, 27 * 4);
    assert_eq!(global[&[997, 3, 5]][0], 1);
}

#[test]
fn f633_n8_mass_gate() {
    // the drain gates on the MASS WORD: a voxel with signed momentum
    // [-1,0,0,+1] sums to zero but its mass is positive — it DRAINS.
    // (the four-word-sum form would LOSE it — the verdict r1's B4.)
    let mut tile = WgTile::new();
    tile.anchor(Some([5, 5, 5]), [1, 1, 1]);
    let mut global = GlobalGrid::default();
    p2g_tiled(&mut tile, &mut global, &[([5, 5, 5], [-1, 0, 0, 1])]);
    assert_eq!(global[&[5, 5, 5]][3], 1, "the mass word drained the voxel");
    assert_eq!(global[&[5, 5, 5]][0], -1, "the signed momentum arrived");
}

#[test]
fn f633_n8_disarm() {
    // an inactive anchor disarms the tile for the WHOLE workgroup: even
    // a would-fit cell takes the global path (the tile is never
    // half-trusted).
    let mut tile = WgTile::new();
    tile.anchor(None, [1, 1, 1]);
    let mut global = GlobalGrid::default();
    p2g_tiled(&mut tile, &mut global, &[([5, 5, 5], [1, 2, 3, 4])]);
    assert!(!tile.fits([5, 5, 5]));
    assert_eq!(tile.smem_words, 0);
    assert_eq!(tile.global_words, 27 * 4);
    assert_eq!(global[&[5, 5, 5]][3], 4);
}

#[test]
fn f633_n8_margin_band() {
    // the fits band is 1..=dim-2 per axis: rel = dim-1 refuses (the ±1
    // stencil at that base would write outside the tile).
    let mut tile = WgTile::new();
    tile.anchor(Some([5, 5, 5]), [1, 1, 1]); // origin [4,4,4], dim 8
    assert!(tile.fits([5, 5, 5])); // rel 1
    assert!(tile.fits([10, 10, 10])); // rel 6 = dim-2: the last fit
    assert!(!tile.fits([11, 10, 10])); // rel 7 = dim-1: refuses
    assert!(!tile.fits([4, 5, 5])); // rel 0: refuses
}

// ───── N9 model: the staged batch gather ─────

const BATCH: usize = 8;
const RADIUS_CAP: f64 = 6.0; // the coarse margin's license

#[derive(Default)]
struct Counters {
    coarse_execs: u64,
    radius_execs: u64,
    consume_tests: u64,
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
                cells[ci][0] += strengths[si] * t * t;
            }
        }
    }
}

fn gather_staged(
    cells: &mut [[f64; 4]],
    cell_pos: &[(f64, f64)],
    sources: &[(f64, f64, f64)],
    strengths: &[f64],
    scan_mode_with_prefix_order: bool,
    coarse_margin: f64,
    ctr: &mut Counters,
) {
    // THE LICENSE LAW (the verdict r2's B4): the margin parameter must
    // cover every source's radius — the enforcing assert reads the
    // PARAMETER, never the pinned cap, so a shrunken margin (a mutant
    // or a mis-tuned kernel) reds exactly when it under-covers.
    assert!(
        sources.iter().all(|(_, _, r)| *r <= coarse_margin),
        "the coarse margin licenses only radii within itself"
    );
    let tb = tile_bounds_of(cell_pos);
    let mut base = 0usize;
    let mut staged: [(usize, f64); BATCH] = [(0, 0.0); BATCH];
    loop {
        if base >= sources.len() {
            break;
        }
        let mut count = 0usize;
        let mut any_valid = false;
        for l in 0..BATCH {
            let k = base + l;
            if k >= sources.len() {
                break;
            }
            let (sx, sy, r) = sources[k];
            if strengths[k] <= 0.0 {
                continue; // invalid rows skip BOTH tests
            }
            any_valid = true;
            ctr.coarse_execs += 1; // the coarse test EXECUTES here
            if sx < tb.0 - coarse_margin
                || sx > tb.1 + coarse_margin
                || sy < tb.2 - coarse_margin
                || sy > tb.3 + coarse_margin
            {
                continue; // rejected at the coarse test
            }
            ctr.radius_execs += 1; // the radius test EXECUTES here
            if sx < tb.0 - r || sx > tb.1 + r || sy < tb.2 - r || sy > tb.3 + r {
                continue;
            }
            staged[count] = (k, strengths[k]);
            count += 1;
        }
        for (ci, &(cx, cy)) in cell_pos.iter().enumerate() {
            for s in staged.iter().take(count) {
                let (k, strength) = *s;
                let (sx, sy, r) = sources[k];
                ctr.consume_tests += 1; // the consume-side test EXECUTES here
                let dx = cx - sx;
                let dy = cy - sy;
                let d2 = dx * dx + dy * dy;
                if d2 <= r * r {
                    let t = 1.0 - d2.sqrt() / r.max(1e-4);
                    cells[ci][0] += strength * t * t;
                }
            }
        }
        if scan_mode_with_prefix_order && !any_valid {
            break;
        }
        base += BATCH;
    }
}

#[test]
fn f633_n9_identity_and_counts() {
    let mut sources = Vec::new();
    let mut strengths = Vec::new();
    for i in 0..32 {
        sources.push((10.0 + (i % 4) as f64, 10.0 + (i / 4) as f64, 1.5));
        strengths.push(1.0);
    }
    // trailing INVALID padding (the scan-mode license's tail; invalid
    // rows skip BOTH tests — they never pay the coarse test)
    sources.push((900.0, 900.0, 1.0));
    strengths.push(0.0);
    let cell_pos: Vec<(f64, f64)> = (0..16)
        .map(|i| (9.0 + (i % 4) as f64, 9.0 + (i / 4) as f64))
        .collect();
    let mut naive_cells = vec![[0.0; 4]; cell_pos.len()];
    let mut staged_cells = vec![[0.0; 4]; cell_pos.len()];
    let mut naive_checks = 0u64;
    gather_naive(
        &mut naive_cells,
        &cell_pos,
        &sources,
        &strengths,
        &mut naive_checks,
    );
    let mut ctr = Counters::default();
    gather_staged(
        &mut staged_cells,
        &cell_pos,
        &sources,
        &strengths,
        true,
        RADIUS_CAP,
        &mut ctr,
    );
    assert_eq!(naive_cells, staged_cells, "gather identity");
    // the count axes measured where they EXECUTE:
    // - 33 valid-source rows in the sweep (32 + the padding row is
    //   INVALID so it skips): 32 valid sources, each pays coarse once
    //   and radius once (all inside the margin) = 32 + 32.
    assert_eq!(ctr.coarse_execs, 32);
    assert_eq!(ctr.radius_execs, 32);
    // - the consume side: 16 cells x the STAGED candidates. Only 16 of
    //   the 32 valid sources pass the radius test (i/4 > 3 puts y past
    //   the tile + radius band) — the staged set is 16 per sweep.
    assert_eq!(ctr.radius_execs, 32); // all 32 valid sources EXECUTE it
    assert_eq!(ctr.consume_tests, 16 * 16);
    // the redundant walk collapsed: the source-side work is 64 vs the
    // naive's cells x ALL sources = 16 x 33.
    assert!(ctr.coarse_execs + ctr.radius_execs < naive_checks);
    // THE COARSE-SKIP MUTANT is killed by `f633_n9_two_stage_order`
    // below (coarse == 1 && radius == 0 for a far valid source), not by
    // a pair assert here: the coarse counter increments BEFORE the
    // condition, so deleting the condition leaves both counts at 32/32
    // (the verdict r3's B2).
    assert_eq!(ctr.radius_execs, ctr.coarse_execs);
}

#[test]
fn f633_n9_two_stage_order() {
    // a far VALID source pays the coarse test and never the radius test:
    // coarse_execs == 1, radius_execs == 0 (the deciding observable — a
    // radius-test mutant cannot produce it).
    let sources = [(500.0, 500.0, 1.0)];
    let strengths = [1.0];
    let cell_pos = [(10.0, 10.0)];
    let mut cells = vec![[0.0; 4]; 1];
    let mut ctr = Counters::default();
    gather_staged(
        &mut cells, &cell_pos, &sources, &strengths, false, RADIUS_CAP, &mut ctr,
    );
    assert_eq!(ctr.coarse_execs, 1);
    assert_eq!(ctr.radius_execs, 0);
    assert_eq!(ctr.consume_tests, 0);
}

#[test]
fn f633_n9_early_exit_license() {
    // 8 invalid padding rows then one valid source: without the license
    // the sweep continues and finds it; with the license it stops at the
    // first all-invalid batch. (the license is the PREFIX-VALID ordering
    // — an INFERENCE from the extractor's packing, never a stated
    // contract; the exact-count mode needs no license, it bounds by the
    // live count.)
    let mut sources = Vec::new();
    let mut strengths = Vec::new();
    for i in 0..8 {
        sources.push((900.0 + i as f64, 900.0, 1.0));
        strengths.push(0.0);
    }
    sources.push((10.0, 10.0, 1.0));
    strengths.push(1.0);
    let cell_pos = [(10.0, 10.0)];
    let mut a = vec![[0.0; 4]; 1];
    let mut b = vec![[0.0; 4]; 1];
    let mut c1 = Counters::default();
    gather_staged(
        &mut a, &cell_pos, &sources, &strengths, false, RADIUS_CAP, &mut c1,
    );
    assert!(
        a[0][0] > 0.0,
        "no license: batch 1's valid source was found"
    );
    let mut c2 = Counters::default();
    gather_staged(
        &mut b, &cell_pos, &sources, &strengths, true, RADIUS_CAP, &mut c2,
    );
    assert_eq!(b[0][0], 0.0, "licensed: the sweep ended at batch 0");
    assert!(c2.consume_tests == 0 && c1.consume_tests > 0);
}

#[test]
fn f633_n9_margin_license() {
    // THE LICENSE'S VIOLATING POSTURE: a radius beyond the margin pokes
    // past the coarse prefilter — the model ASSERTS the cap (radius <=
    // RADIUS_CAP), so the violating posture is structurally refused;
    // this arm documents WHY by showing the naive form FINDS the
    // over-cap hit the prefiltered form would miss. A kernel with a
    // larger cap needs margin >= cap (or no prefilter).
    // a source at DISTANCE 8 with radius 10: the hit is real (8 <= 10)
    // and the source sits OUTSIDE the coarse margin (8 > 6) — the
    // prefiltered form rejects it at the coarse test and MISSES the hit
    // the naive form finds. The margin MUST be >= the radius cap.
    let sources = [(18.0, 10.0, 10.0)]; // distance 8 from the cell at x=10
    assert!(!sources.iter().all(|(_, _, r)| *r <= RADIUS_CAP));
    let cell_pos = [(10.0, 10.0)];
    let mut naive_cells = vec![[0.0; 4]; 1];
    let mut checks = 0u64;
    gather_naive(&mut naive_cells, &cell_pos, &sources, &[1.0], &mut checks);
    assert!(
        naive_cells[0][0] > 0.0,
        "the naive form finds the over-cap hit"
    );
    let distance = (sources[0].0 - cell_pos[0].0).abs();
    assert!(
        distance <= sources[0].2,
        "the hit is real (inside the radius)"
    );
    assert!(
        distance > RADIUS_CAP,
        "the source sits outside the coarse margin"
    );
}

#[test]
#[should_panic(expected = "the coarse margin licenses only radii within itself")]
fn f633_n9_over_cap_call_is_refused() {
    // THE LICENSE ASSERT EXERCISED (the verdict r2's B4 — the r1 arm ran
    // only the naive twin): the over-cap source REACHES gather_staged
    // and the model refuses it.
    let sources = [(18.0, 10.0, 10.0)];
    let strengths = [1.0];
    let cell_pos = [(10.0, 10.0)];
    let mut cells = vec![[0.0; 4]; 1];
    let mut ctr = Counters::default();
    gather_staged(
        &mut cells, &cell_pos, &sources, &strengths, false, RADIUS_CAP, &mut ctr,
    );
}

#[test]
fn f633_n9_shrunken_margin_reds_the_license() {
    // the fixture's coarse_margin PARAMETER law: a shrunken margin (3)
    // with a legal-under-the-cap radius (5) the margin does not cover
    // REDS the call — the license reads the parameter, never the pinned
    // cap constant.
    let sources = [(14.0, 10.0, 5.0)]; // radius 5 > the margin 3
    let strengths = [1.0];
    let cell_pos = [(10.0, 10.0)];
    let mut cells = vec![[0.0; 4]; 1];
    let mut ctr = Counters::default();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        gather_staged(
            &mut cells, &cell_pos, &sources, &strengths, false, 3.0, &mut ctr,
        );
    }));
    assert!(result.is_err(), "the shrunken margin must red the license");
}
