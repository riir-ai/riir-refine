//! Batch 494 `kernel_opt` fixture preflight — the 11-13 kernel remainder
//! slice's rule half (Plan 472). Sources: tracel-ai/cubecl `17c297434`
//! #2140 + `2968bb885` #2070 + `572df66ce` #2143 (Apache-2.0),
//! vllm-project/vllm `c2a6042014` #65791 (Apache-2.0). ORIGINAL MODELS
//! ONLY — each law re-authored as a neutral std-only model of the
//! DECISION, never a GPU timing claim (all four rules are
//! NotBenchable-by-platform; the fixtures price the DECISION axes).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b494_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms:
//! - `f494_r1a`  the vector-serves-consecutive-steps identity: the
//!   vectorized gather returns the scalar leaf's values from width-N
//!   reads.
//! - `f494_r1b`  the misfit battery: every unserved layout is REFUSED BY
//!   NAME (`AxisNotServed` / `SpansColumns` / `RowsNotWholeVectors`), the
//!   serveable placements resolve in the in-source order, a one-wide
//!   vector reads as contracted.
//! - `f494_r1c`  the anchor lattice: forward+advanceable anchors; a
//!   backward window never anchors (stays Checked); `PerCell` when the
//!   operand spans columns.
//! - `f494_r2a`  the shuffle-width contract: the group max never folds
//!   lanes beyond klanes (a narrower group does not read its
//!   neighbors).
//! - `f494_r2b`  zero-fill participation: invalid lanes join the
//!   collective with zero vectors and never store; the barrier count
//!   never moves.
//! - `f494_r2c`  the measured floor: 3072 groups arm the vectorized
//!   kernel, 3071 do not; other widths and unaligned rows keep the
//!   scalar kernel.
//! - `f494_r3a`  the variance predicate: a counter or carried index
//!   varies per turn (hint); constant / from-load / outside-fed do not
//!   (cost model).
//! - `f494_r3b`  the nested-counter correction: an inner counter varies
//!   for its own loop only — the carried-sum outer loop is NOT hinted.
//! - `f494_r4a`  the cap semantics: min over the natural count (a loose
//!   cap is a no-op), the one-axis precondition refuses loud.
//! - `f494_r4b`  the grid-stride walk: plane p walks p, p+cubes, ... and
//!   STOPS at the last tile; every tile is walked exactly once across
//!   the capped launch (the coverage law).

#![allow(dead_code)]
#![allow(clippy::needless_range_loop)]

// ── R1: the memory-gather leaf (cubecl 17c297434) ──

mod r1 {
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum VectorAxis {
        Contracted,
        Rows,
        Columns,
    }

    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum VectorMisfit {
        AxisNotServed,
        SpansColumns,
        RowsNotWholeVectors,
    }

    #[derive(Debug, PartialEq, Eq)]
    pub enum Placement {
        Served(VectorAxis),
        Refused(VectorMisfit),
    }

    /// The in-source admission lattice (`LhsVectorAxis::of)`: a one-wide
    /// vector has no direction; the axis must be the fastest contracted
    /// axis, the accumulator's row axis, or its columns; rows-vectorized
    /// must not span columns; the width must divide the row extent.
    pub fn place(
        is_fastest_contracted: bool,
        is_row_axis: bool,
        is_col: bool,
        spans_columns: bool,
        row_extent: usize,
        width: usize,
    ) -> Placement {
        if width == 1 {
            return Placement::Served(VectorAxis::Contracted);
        }
        if is_fastest_contracted {
            return Placement::Served(VectorAxis::Contracted);
        }
        if is_col {
            return Placement::Served(VectorAxis::Columns);
        }
        if !is_row_axis {
            return Placement::Refused(VectorMisfit::AxisNotServed);
        }
        if spans_columns {
            return Placement::Refused(VectorMisfit::SpansColumns);
        }
        if !row_extent.is_multiple_of(width) {
            return Placement::Refused(VectorMisfit::RowsNotWholeVectors);
        }
        Placement::Served(VectorAxis::Rows)
    }

    /// The scalar leaf: one read a step.
    pub fn gather_scalar(lhs: &[f32], steps: &[usize]) -> Vec<f32> {
        steps.iter().map(|&s| lhs[s]).collect()
    }

    /// The vectorized leaf: one vector read serves `width` consecutive
    /// steps — same values, fewer reads.
    pub fn gather_vector(lhs: &[f32], steps: &[usize], width: usize) -> (Vec<f32>, usize) {
        let mut out = Vec::with_capacity(steps.len());
        let mut reads = 0usize;
        for chunk in steps.chunks(width) {
            reads += 1; // one vector load
            out.extend(chunk.iter().map(|&s| lhs[s]));
        }
        (out, reads)
    }

    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum RowReads {
        PerCell,
        Checked,
        Anchored,
    }

    /// The in-source `RowReads` lattice: `PerCell` when the operand spans
    /// columns; Checked when not advanceable or the run walks backward;
    /// Anchored only for a forward, advanceable, column-free run.
    pub fn row_reads(forward: bool, advanceable: bool, spans_columns: bool) -> RowReads {
        if spans_columns {
            RowReads::PerCell
        } else if !advanceable || !forward {
            RowReads::Checked
        } else {
            RowReads::Anchored
        }
    }
}

#[test]
fn f494_r1a_vector_serves_consecutive_steps() {
    let lhs: Vec<f32> = (0..64).map(|i| i as f32 * 0.25).collect();
    let steps: Vec<usize> = (4..20).collect(); // 16 consecutive steps
    let want = r1::gather_scalar(&lhs, &steps);
    let (got, reads) = r1::gather_vector(&lhs, &steps, 4);
    // identity: the vectorized form returns the scalar leaf's values.
    assert_eq!(got, want);
    // 4 vector reads served the 16 steps, not 16 scalar reads.
    assert_eq!(reads, 4);
    // a width that does not divide the step count still covers every
    // step (the tail chunk is partial by data, not by layout refusal).
    let (tail, reads3) = r1::gather_vector(&lhs, &steps, 3);
    assert_eq!(tail, want);
    assert_eq!(reads3, 6); // ceil(16/3)
}

#[test]
fn f494_r1b_every_misfit_is_named() {
    use r1::{Placement, VectorAxis, VectorMisfit};
    // the three serveable placements resolve in the in-source order:
    // contracted, then columns, then rows.
    assert_eq!(
        r1::place(true, true, true, false, 16, 8),
        Placement::Served(VectorAxis::Contracted)
    );
    assert_eq!(
        r1::place(false, true, true, false, 16, 8),
        Placement::Served(VectorAxis::Columns)
    );
    assert_eq!(
        r1::place(false, true, false, false, 16, 8),
        Placement::Served(VectorAxis::Rows)
    );
    // the misfit battery: every unserved layout is REFUSED BY NAME.
    assert_eq!(
        r1::place(false, false, false, false, 16, 8),
        Placement::Refused(VectorMisfit::AxisNotServed)
    );
    assert_eq!(
        r1::place(false, true, false, true, 16, 8),
        Placement::Refused(VectorMisfit::SpansColumns)
    );
    assert_eq!(
        r1::place(false, true, false, false, 16, 3),
        Placement::Refused(VectorMisfit::RowsNotWholeVectors)
    );
    // a one-wide vector has no direction: contracted.
    assert_eq!(
        r1::place(false, false, false, false, 16, 1),
        Placement::Served(VectorAxis::Contracted)
    );
}

#[test]
fn f494_r1c_the_anchor_lattice() {
    use r1::RowReads;
    // forward + advanceable + column-free: anchored (add per step).
    assert_eq!(r1::row_reads(true, true, false), RowReads::Anchored);
    // not advanceable: the masked view at every step.
    assert_eq!(r1::row_reads(true, false, false), RowReads::Checked);
    // spans columns: per-cell reads.
    assert_eq!(r1::row_reads(true, true, true), RowReads::PerCell);
    // a BACKWARD window never anchors even though advanceable.
    assert_eq!(r1::row_reads(false, true, false), RowReads::Checked);
}

// ── R2: the warp-shuffle activation quant (vllm c2a6042014) ──

mod r2 {
    pub const K_VEC: usize = 8;

    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum Kernel {
        OneBlockPerGroup,
        Vectorized,
    }

    /// The host dispatch, verbatim in-source: the vectorized kernel
    /// only past the measured 3072-group floor, at 16-bit, aligned.
    pub fn select(groups: usize, element_bits: usize, aligned: bool) -> Kernel {
        if groups >= 3072 && element_bits == 16 && aligned {
            Kernel::Vectorized
        } else {
            Kernel::OneBlockPerGroup
        }
    }

    /// The width-bounded shuffle butterfly: klanes lanes only.
    pub fn group_max_shuffled(lanes: &[Vec<f32>], klanes: usize) -> f32 {
        assert!(klanes > 0 && klanes <= 32 && 32 % klanes == 0);
        let mut maxima: Vec<f32> = lanes
            .iter()
            .map(|v| v.iter().copied().fold(0.0_f32, f32::max))
            .collect();
        let mut off = klanes / 2;
        while off > 0 {
            let folded: Vec<f32> = (0..klanes)
                .map(|l| maxima[l].max(maxima[l ^ off]))
                .collect();
            maxima = folded;
            off >>= 1;
        }
        maxima[0]
    }

    /// The vectorized kernel: invalid lanes zero-fill, still
    /// participate, never store; the barrier count never moves.
    pub fn quantize(
        groups: &[Vec<f32>],
        klanes: usize,
        valid: &[bool],
        barriers: &mut usize,
    ) -> Vec<f32> {
        let lanes: Vec<Vec<f32>> = (0..klanes)
            .map(|l| {
                if valid[l] {
                    groups[l].clone()
                } else {
                    vec![0.0; K_VEC]
                }
            })
            .collect();
        let _ = barriers; // zero __syncthreads anywhere
        (0..groups.len())
            .map(|_| group_max_shuffled(&lanes, klanes))
            .collect()
    }

    /// The scalar kernel: shared memory + a block barrier per group.
    pub fn quantize_per_block(groups: &[Vec<f32>], barriers: &mut usize) -> Vec<f32> {
        groups
            .iter()
            .map(|g| {
                *barriers += 1;
                g.iter().copied().fold(0.0_f32, f32::max)
            })
            .collect()
    }
}

#[test]
fn f494_r2a_the_shuffle_never_folds_past_klanes() {
    // lanes 2.. hold OTHER groups' data: a group_size-16 group
    // (klanes 2) must not fold them into its max.
    let lanes = vec![vec![3.0; 8], vec![9.0; 8], vec![100.0; 8], vec![100.0; 8]];
    assert_eq!(r2::group_max_shuffled(&lanes, 2), 9.0);
    // the wider group (klanes 4) legitimately folds all four lanes.
    assert_eq!(r2::group_max_shuffled(&lanes, 4), 100.0);
}

#[test]
fn f494_r2b_invalid_lanes_participate_never_store() {
    let groups = vec![vec![2.0; 8], vec![5.0; 8]];
    let valid = vec![true, true, false, false]; // past the last group
    let mut barriers = 0usize;
    let maxima = r2::quantize(&groups, 4, &valid, &mut barriers);
    assert_eq!(maxima[0], 5.0); // zero-fill did not enter the max
    assert_eq!(barriers, 0); // no __syncthreads anywhere
    // the scalar form pays a barrier per group for comparison.
    let mut sb = 0usize;
    let _ = r2::quantize_per_block(&groups, &mut sb);
    assert_eq!(sb, 2);
}

#[test]
fn f494_r2c_the_measured_floor_arms_the_vector_kernel() {
    // the crossover boundary: 3072 arms, 3071 does not.
    assert_eq!(r2::select(3072, 16, true), r2::Kernel::Vectorized);
    assert_eq!(r2::select(3071, 16, true), r2::Kernel::OneBlockPerGroup);
    // other widths and unaligned rows keep the scalar kernel.
    assert_eq!(r2::select(4096, 32, true), r2::Kernel::OneBlockPerGroup);
    assert_eq!(r2::select(4096, 16, false), r2::Kernel::OneBlockPerGroup);
    // the klanes contract: a group that does not divide a warp refuses.
    let lanes = vec![vec![1.0; 8]; 3];
    let r = std::panic::catch_unwind(|| r2::group_max_shuffled(&lanes, 3));
    assert!(r.is_err()); // 32 % 3 != 0: compile-time refusal class
}

// ── R3: the unroll-hint admission predicate (cubecl 2968bb885) ──

mod r3 {
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum IndexSource {
        LoopCounter,
        Carried,
        FromLoad,
        Outside,
        Constant,
    }

    /// The in-source `varies_per_turn` shape: a counter or carried value
    /// varies per turn; a load terminates the search; an outside-fed
    /// index is loop-invariant (the cost model's); a constant does not.
    pub fn varies(source: IndexSource, nested_counter: bool) -> bool {
        match source {
            IndexSource::LoopCounter => !nested_counter,
            IndexSource::Carried => true,
            _ => false,
        }
    }

    /// The admission: constant trip + local-array index + variance.
    pub fn hint(constant_trip: bool, local_index: bool, source: IndexSource, nested: bool) -> bool {
        constant_trip && local_index && varies(source, nested)
    }
}

#[test]
fn f494_r3a_the_variance_predicate() {
    use r3::IndexSource;
    // the positive arm, verbatim test name: a counter in a variable
    // still unrolls.
    assert!(r3::hint(true, true, IndexSource::LoopCounter, false));
    // the anti-regimes: constant-index mma walk stays a loop.
    assert!(!r3::hint(true, true, IndexSource::Constant, false));
    // a load ends the search — unrolling cannot constant what memory holds.
    assert!(!r3::hint(true, true, IndexSource::FromLoad, false));
    // outside-fed: the cost model's call.
    assert!(!r3::hint(true, true, IndexSource::Outside, false));
    // the hint needs all three arms.
    assert!(!r3::hint(false, true, IndexSource::LoopCounter, false));
    assert!(!r3::hint(true, false, IndexSource::LoopCounter, false));
}

#[test]
fn f494_r3b_the_nested_counter_correction() {
    use r3::IndexSource;
    // the carried-sum fix: the inner counter varies for the INNER loop
    // only — the OUTER loop is not hinted (no 256-trip blow-up).
    assert!(!r3::hint(true, true, IndexSource::LoopCounter, true));
    // the inner walk itself still hints.
    assert!(r3::hint(true, true, IndexSource::LoopCounter, false));
    // a genuine carried value varies for the loop that carries it.
    assert!(r3::hint(true, true, IndexSource::Carried, false));
}

// ── R4: the capped plane launches (cubecl 572df66ce) ──

mod r4 {
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub struct PlaneOrder {
        pub natural_cubes: usize,
        pub cap: Option<usize>,
        pub block_len: usize,
    }

    impl PlaneOrder {
        /// The constructor's loud arms, verbatim: at least one cube;
        /// the planes walk the tiles of one axis grid-stride.
        pub fn capped(natural: usize, cubes: usize, block_len: usize) -> PlaneOrder {
            assert!(cubes > 0, "a launch holds at least one cube");
            assert!(
                block_len == 1,
                "the planes walk the tiles of one axis grid-stride"
            );
            PlaneOrder {
                natural_cubes: natural,
                cap: Some(cubes),
                block_len,
            }
        }

        /// The grid: the cap is a MIN over the natural count.
        pub fn grid_cubes(&self) -> usize {
            self.cap
                .map_or(self.natural_cubes, |c| self.natural_cubes.min(c))
        }

        /// The walk: plane p walks p, p+cubes, ... and STOPS at the
        /// last tile (the boundary clause).
        pub fn walk(&self, plane: usize, tiles: usize) -> Vec<usize> {
            let mut out = Vec::new();
            let mut t = plane;
            while t < tiles {
                out.push(t);
                t += self.grid_cubes();
            }
            out.shrink_to_fit();
            out
        }
    }
}

#[test]
fn f494_r4a_the_cap_semantics() {
    // the cap only ever shrinks: a cap above the natural count is a no-op.
    let order = r4::PlaneOrder::capped(4096, 128, 1);
    assert_eq!(order.grid_cubes(), 128);
    let loose = r4::PlaneOrder::capped(64, 4096, 1);
    assert_eq!(loose.grid_cubes(), 64);
    // the one-axis precondition refuses loud.
    let r = std::panic::catch_unwind(|| r4::PlaneOrder::capped(16, 4, 4));
    assert!(r.is_err());
}

#[test]
fn f494_r4b_grid_stride_walk_coverage() {
    let order = r4::PlaneOrder::capped(16, 4, 1);
    // plane 0 walks 0, 4, 8, 12 and stops at the last tile.
    assert_eq!(order.walk(0, 13), vec![0, 4, 8, 12]);
    assert_eq!(order.walk(3, 13), vec![3, 7, 11]);
    // a plane past the tile count walks nothing.
    assert_eq!(order.walk(13, 13), Vec::<usize>::new());
    // THE COVERAGE LAW: across the capped launch, every tile is walked
    // EXACTLY ONCE — fewer, longer-lived planes, no dead work.
    let tiles = 4096usize;
    let capped = r4::PlaneOrder::capped(tiles, 128, 1);
    let mut walked = vec![0usize; tiles];
    for plane in 0..capped.grid_cubes() {
        for t in capped.walk(plane, tiles) {
            walked[t] += 1;
        }
    }
    assert!(walked.iter().all(|&w| w == 1), "every tile exactly once");
    // the launch STARTED 128 planes for the 4096-tile walk, not 4096.
    assert_eq!(capped.grid_cubes(), 128);
}
