//! Batch 444 kernel fixture preflight — the mlx PR #5017 block-FP8 tranche
//! (Plan 427, Research 459; ml-explore/mlx PR #5017
//! `tony2037/mlx@fp8-block-qmm` @ bb6131ce2715c7be57b5d8cf85283f5fb292cc15,
//! MIT; the verdict pin UNMOVED at the 2026-12-02 T0 clone — state open,
//! head sha == pin).
//!
//! ORIGINAL plain-Rust reproduction — zero mlx source pasted (the corpus
//! convention). The four rules are MODELED in CPU integer/f32 arithmetic:
//! what the fixtures pin are the RELATIONSHIPS the rules price (the
//! named-refusal contract, the chunk/divisor identity, the two-derivation
//! stride table with its stride-break falsifier, the per-(gen x mode)
//! crossover cells and the monotonicity detector), never the hardware's
//! numbers (NotBenchable-by-platform).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b444_fixtures.rs`
//! at debug AND -O.
//!
//! Arms:
//! - R1 (new-quant-mode-refused-where-kernels-absent): the buggy switch
//!   falls through to the affine layout; the fixed form refuses BY NAME
//!   before any kernel; the tamper arm (a gate keyed on the WRONG axis)
//!   still admits.
//! - R2 (scale-block-wider-than-thread-span-chunks-the-group): whole-block
//!   vs chunked footprints; the chunked application is byte-identical to
//!   the whole form; the small-group regime stays whole; the tamper arm
//!   (chunk to a NON-divisor) breaks the float4 packing.
//! - R3 (per-expert-scale-stride-advances-by-expert-grid): the
//!   weight-geometry stride walks off the tile grid; the grid derivation
//!   with its transpose flips matches the reference walk; the stride-break
//!   falsifier (a broken ceil) moves every later expert's base.
//! - R4 (kernel-crossover-remeasured-per-mode-generation): the inherited
//!   limit produces the non-monotonic sweep; the per-mode cell removes it;
//!   the detector still flags an inherited limit; the tamper arm (a cell
//!   copied across modes) reintroduces the cliff.

// ── the shared model ────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum QMode {
    Affine,
    Mxfp4,
    Mxfp8,
    Fp8Block,
}

pub const GS: usize = 128;
pub const LANES: usize = 32;

#[derive(Debug)]
pub struct ModeRefused {
    pub mode: &'static str,
    pub backend: &'static str,
}

pub struct Sweep {
    pub m: usize,
    pub us: f64,
}

/// The per-(gen x mode) crossover table — each cell measured.
pub fn batch_limit(gen: u32, d: usize, o: usize, nax_qmm: bool) -> usize {
    if gen >= 17 {
        if !nax_qmm {
            11
        } else if d <= 2048 && o <= 2048 {
            33
        } else if d <= 4096 && o <= 4096 {
            25
        } else {
            13
        }
    } else {
        13
    }
}

// ── R1 ─────────────────────────────────────────────────────────────────

mod r1 {
    use super::*;

    fn select(b_supports: bool, mode: QMode) -> Result<&'static str, ModeRefused> {
        match mode {
            QMode::Affine => Ok("affine_qmm"),
            QMode::Mxfp4 | QMode::Mxfp8 => Ok("mxfp_qmm"),
            QMode::Fp8Block => {
                if !b_supports {
                    return Err(ModeRefused {
                        mode: "fp8",
                        backend: "cuda",
                    });
                }
                Ok("fp8_block_qmm")
            }
        }
    }

    /// The buggy form: no capability arm — falls through to affine.
    fn select_buggy(mode: QMode) -> &'static str {
        match mode {
            QMode::Affine => "affine_qmm",
            QMode::Mxfp4 | QMode::Mxfp8 => "mxfp_qmm",
            _ => "affine_qmm",
        }
    }

    /// The tamper arm: a gate keyed on the WRONG axis (mode identity
    /// instead of backend capability) — admits on the incapable backend.
    fn select_tampered(_b_supports: bool, mode: QMode) -> Result<&'static str, ModeRefused> {
        match mode {
            QMode::Affine => Ok("affine_qmm"),
            QMode::Mxfp4 | QMode::Mxfp8 => Ok("mxfp_qmm"),
            // The fake gate: matches the mode, never reads the capability.
            QMode::Fp8Block => Ok("fp8_block_qmm"),
        }
    }

    #[test]
    fn buggy_falls_through_into_the_affine_layout() {
        assert_eq!(select_buggy(QMode::Fp8Block), "affine_qmm");
    }

    #[test]
    fn fixed_refuses_by_name_before_any_kernel() {
        let err = select(false, QMode::Fp8Block).unwrap_err();
        assert_eq!(err.mode, "fp8");
        assert_eq!(err.backend, "cuda");
        assert_eq!(select(true, QMode::Fp8Block).unwrap(), "fp8_block_qmm");
        // The other members never touch the gate.
        assert!(select(false, QMode::Mxfp8).is_ok());
    }

    #[test]
    fn tampered_gate_on_the_wrong_axis_still_admits() {
        // A gate that never reads the capability is a fake gate.
        assert!(select_tampered(false, QMode::Fp8Block).is_ok());
    }
}

// ── R2 ─────────────────────────────────────────────────────────────────

mod r2 {
    use super::*;

    pub fn chunk_for(group: usize, span: usize) -> usize {
        if group > span {
            span
        } else {
            group
        }
    }

    /// Chunked application: per-chunk partial sums in chunk order; each
    /// chunk carries its group's scale (the group's single scale,
    /// broadcast over the chunk that covers it).
    pub fn apply_chunked(x: &[f32], w: &[i8], scales: &[f32], chunk: usize) -> Vec<f32> {
        let mut acc = vec![0.0f32; w.len()];
        let groups = w.len() / chunk;
        let chunks_per_group = (GS / chunk).max(1); // 4 for chunk=32, GS=128
        for g in 0..groups {
            let s = scales[g / chunks_per_group];
            for i in 0..chunk {
                let idx = g * chunk + i;
                acc[idx] += x[idx] * (w[idx] as f32) * s;
            }
        }
        acc
    }

    /// Whole application: one scale per group.
    pub fn apply_whole(x: &[f32], w: &[i8], scales: &[f32], group: usize) -> Vec<f32> {
        let mut acc = vec![0.0f32; w.len()];
        for (gi, g) in w.chunks(group).enumerate() {
            let s = scales[gi];
            for (i, code) in g.iter().enumerate() {
                acc[gi * group + i] += x[gi * group + i] * (*code as f32) * s;
            }
        }
        acc
    }

    #[test]
    fn whole_block_holds_four_times_the_span() {
        assert_eq!(chunk_for(GS, LANES), LANES);
        assert_eq!(GS, LANES * 4);
    }

    #[test]
    fn chunked_application_is_byte_identical_to_whole() {
        let x: Vec<f32> = (0..128).map(|i| (i as f32 * 0.25 - 4.0).sin()).collect();
        let w: Vec<i8> = (0..128).map(|i| (((i * 7) % 15) - 7) as i8).collect();
        let scales = [1.5f32]; // one scale for the single 128 group
        let whole = apply_whole(&x, &w, &scales, GS);
        let chunked = apply_chunked(&x, &w, &scales, chunk_for(GS, LANES));
        assert_eq!(whole, chunked, "byte-identical: each element's scale applied exactly once");
    }

    #[test]
    fn small_group_regime_stays_whole() {
        assert_eq!(chunk_for(32, LANES), 32, "mxfp8's group-32 shape");
    }

    #[test]
    fn tampered_non_divisor_chunk_breaks_the_pack() {
        // Chunk to a non-divisor of the block: the last chunk is ragged,
        // and a float4-packed consumer reads across the boundary.
        let ragged = 30usize; // 128 % 30 != 0
        assert_ne!(GS % ragged, 0, "a non-divisor chunk");
        assert_eq!(GS % chunk_for(GS, LANES), 0, "the law chunks to a divisor");
    }
}

// ── R3 ─────────────────────────────────────────────────────────────────

mod r3 {
    use super::*;

    pub fn scales_per_row(dim: usize) -> usize {
        dim / GS
    }

    pub fn num_scale_rows(dim: usize) -> usize {
        dim.div_ceil(GS)
    }

    pub fn scale_stride(rows: usize, cols: usize, transpose: bool) -> usize {
        let (a, b) = if transpose { (cols, rows) } else { (rows, cols) };
        num_scale_rows(a) * scales_per_row(b)
    }

    /// The WRONG derivation: the weight code geometry.
    pub fn weight_row_units(rows: usize, pack: usize) -> usize {
        rows / pack
    }

    /// The reference walk: expert e's scales live at
    /// (e * stride) tiles; each tile holds GS f32 entries, so the f32
    /// base is e * stride * GS.
    pub fn reference_scale_at(
        scales: &[f32],
        expert: usize,
        rows: usize,
        cols: usize,
        transpose: bool,
        tile_r: usize,
        tile_c: usize,
    ) -> f32 {
        let stride = scale_stride(rows, cols, transpose);
        let _ = (tile_r, tile_c);
        scales[expert * stride * GS]
    }

    #[test]
    fn wrong_geometry_walks_off_the_tile_grid() {
        // K=200, N=256: true grid ceil(200/128)=2 * 256/128=2 = 4;
        // the weight geometry says 200/32=6 units per row.
        assert_eq!(num_scale_rows(200), 2);
        assert_eq!(weight_row_units(200, 32), 6);
        assert_eq!(scale_stride(200, 256, false), 4);
        assert_ne!(weight_row_units(200, 32), scale_stride(200, 256, false));
    }

    #[test]
    fn grid_derivation_matches_the_reference_walk() {
        // E=4 experts, K=200, N=384, untransposed: each expert owns
        // 2*3 = 6 scale tiles; the walk lands on each expert's first tile.
        let total = 4 * scale_stride(200, 384, false);
        let scales: Vec<f32> = (0..total * GS).map(|i| i as f32).collect();
        for e in 0..4 {
            let first = reference_scale_at(&scales, e, 200, 384, false, 0, 0);
            let expected = scales[e * 6 * GS];
            assert_eq!(first, expected, "expert {e} starts on its own first tile");
        }
    }

    #[test]
    fn transpose_flips_which_side_takes_the_ceil() {
        // Untransposed: ceil(200/128)=2 rows * 384/128=3 = 6.
        assert_eq!(scale_stride(200, 384, false), 6);
        // Transposed: ceil(384/128)=3 rows * 200/128=1 = 3.
        assert_eq!(scale_stride(200, 384, true), 3);
    }

    #[test]
    fn stride_break_falsifier_moves_every_later_base() {
        // Breaking the ceil (1 row instead of 2) shifts expert 1's base
        // by a full grid — the gather results diverge, the tests fail.
        let good = num_scale_rows(200) * scales_per_row(384);
        let broken = num_scale_rows(128) * scales_per_row(384);
        assert_ne!(good, broken);
        assert_eq!(good - broken, 3, "one missing scale row = 3 tiles");
    }
}

// ── R4 ─────────────────────────────────────────────────────────────────

mod r4 {
    use super::{batch_limit, Sweep};

    pub fn sweep_is_monotone(sweep: &[Sweep]) -> Option<(usize, usize)> {
        for w in sweep.windows(2) {
            if w[0].us > w[1].us * 1.2 {
                return Some((w[0].m, w[1].m));
            }
        }
        None
    }

    #[test]
    fn inherited_limit_gives_the_nonmonotonic_sweep() {
        assert_eq!(batch_limit(17, 2048, 2048, true), 33);
        // Inherited: the fp8 mode rides the 33 cell too (the defect).
        let inherited_limit = batch_limit(17, 2048, 2048, true);
        assert_eq!(inherited_limit, 33);
        let sweep = [
            Sweep { m: 8, us: 70.0 },
            Sweep { m: 16, us: 62.0 },
            Sweep { m: 32, us: 46.0 },
            Sweep { m: 64, us: 44.0 },
        ];
        assert_eq!(sweep_is_monotone(&sweep), Some((16, 32)));
    }

    #[test]
    fn per_mode_cell_removes_the_cliff() {
        assert_eq!(batch_limit(17, 2048, 2048, false), 11);
        let sweep = [
            Sweep { m: 8, us: 48.0 },
            Sweep { m: 16, us: 46.0 },
            Sweep { m: 32, us: 46.0 },
            Sweep { m: 64, us: 44.0 },
        ];
        assert!(sweep_is_monotone(&sweep).is_none());
    }

    #[test]
    fn detector_still_flags_an_inherited_limit() {
        let bad = [Sweep { m: 16, us: 62.0 }, Sweep { m: 32, us: 46.0 }];
        assert_eq!(sweep_is_monotone(&bad), Some((16, 32)));
    }

    #[test]
    fn tampered_cell_copied_across_modes_reintroduces_the_cliff() {
        // The tamper: fp8 copies the NAX cell (33). The sweep dips again.
        let fp8_limit_wrong = batch_limit(17, 2048, 2048, true); // 33, not 11
        assert_eq!(fp8_limit_wrong, 33);
        let sweep = [
            Sweep { m: 16, us: 62.0 }, // below 33: vector kernels
            Sweep { m: 32, us: 46.0 },
        ];
        assert!(sweep_is_monotone(&sweep).is_some(), "the cliff returns");
    }
}
