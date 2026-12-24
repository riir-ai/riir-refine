//! Entries slice — Batch 608 (2026-12-24): the mlx PR #5214 fused SDPA
//! backward transcription (Plan 601 / Research 606 — delegated-owner
//! verdict YES B−, gate session `ea5f2bf7-0bfb-4205-af77-d75a1001444b`
//! round 1 AGREE, all conditions folded into the plan as gates; the
//! authoring lane over the staged pool, the verdict NOT re-litigated).
//! Source: ml-explore/mlx PR #5214 MERGED 2026-12-23 at merge `d21fc35`
//! (head `12e5a80`, force-pushed from `9de6f3b`), MIT — decision
//! content, outbound-PR N/A. Read-only clone `.raw/mlx-pr5214`
//! checkout verified at the merge this batch (`d21fc357`, HEAD == pin
//! EXACT); every quote byte-verified at the pin. C++/Metal sources —
//! the fixtures are ORIGINAL minimal Rust reproductions of the LAW
//! (nothing is translated), compile standalone, and carry NO string
//! literals from the source (assert messages dropped). Suggestion-only
//! NotBenchable-by-domain (Metal backward-kernel metrics; the upstream
//! magnitudes are M4 Max single-source provenance, never bars — the
//! Batch-136 annotation class; GOAT axis EMPTY by construction, the
//! verdict's own finding). THE R1 FALSIFIER ADJUDICATED FIRST per the
//! verdict condition (in-rule, below): SURVIVED — the fixture measures
//! the geometry→skip-ratio coupling, never the skip predicate alone.
//! One own rule here; the batch's three faces ride their OWNERS
//! (`entries_127` the default-freeze hazard, `entries_gpu_127` the
//! window-skip zero-fill + the first-writer latch, `entries_gpu_198`
//! the NAX typed refusal's third engine instance) — count-neutral
//! there. Fixture: `corpus/fixtures/b608_fixtures.rs` —
//! standalone-compiled AND executed (debug AND -O), 9/9. Dedup greps
//! re-run at authoring HEAD `60e516a7` (the claim); results in-rule.

use crate::domains::kernel_opt::corpus::KernelRule;

/// The corpus entry IS the payload (data, not logic) — the kernel
/// build reads these strings; nothing here executes at runtime.
#[must_use]
pub fn entries() -> Vec<KernelRule> {
    vec![r1_band_structure_keys_tile_geometry()]
}

// ---------------------------------------------------------------------------
// R1 — band-structure-keys-tile-geometry (the LEAD, verdict B−)
// ---------------------------------------------------------------------------
#[must_use]
#[allow(clippy::too_many_lines)] // the concept carries the full adjudication (the corpus convention)
fn r1_band_structure_keys_tile_geometry() -> KernelRule {
    let gpu_concept = r"MECHANISM (tile-geometry planning keyed on mask band structure; category F — attention tiling/planning): when a mask gives the computation BAND structure (a sliding window, a banded causal form), the TILE SIZE is a band-coupled decision, not a hardware-sweep constant — tiles that straddle a band edge can never be skipped, so the geometry is derived FROM the band so the per-tile skip test eliminates the most work. THE DERIVATION, verbatim (ml-explore/mlx PR #5214 merge d21fc357, mlx/backend/metal/scaled_dot_product_attention.cpp, sdpa_vjp_blocks): 'int default_block = 1024;' then '// With a window, tiles of about half the window let more tiles be skipped.' 'if (window > 0) { default_block = 256; while (default_block < 1024 && default_block * 2 <= window / 2) { default_block *= 2; } }' — a floor (256), a doubling climb keyed on window/2, a hardware cap (1024); the no-window feed keeps the hardware default. THE COUPLING (what the skip test eliminates as a function of the tile): a (query-tile, key-tile) pair is skippable iff the nearest distance between the two row intervals exceeds the window half-width — at tile s the surviving fraction per row-tile is ~(s + 2w)/s + O(1) tiles of a total s/L row-tiles, so the ratio falls monotonically as s grows past the band and the fixed hardware default (1024 ≫ w) visits whole extra band-widths of pairs every row-tile. THE FALSIFIER (verdict condition, adjudicated FIRST at authoring): SURVIVED — the atom here is the SIZE CHOICE keyed on the band (a planning decision made once per shape), NOT the skip predicate itself; the fixture measures the skip ratio AS A FUNCTION OF TILE SIZE (direction only) and the ladder's shape, with the predicate present as the measurement oracle. The analytic-band SKIP atom (compute the loop bounds from the window algebra — which tiles to run) is OWNED elsewhere and cited: ancestor-mask-bit-visibility-block-skip-tree-attention (entries_gpu_57) whose Batch-199 rider carries TensorFold's DFlash2 clamped tile-floor ('lo = tl.maximum(s - window, 0) // BK * BK' — the forward attention's analytic loop-domain shrink) and swa-evicted-prefix-tile-analytic-skip (entries_gpu_133, the SWA start-tile clamp — the FIRST in-window tile index from window algebra). Both shrink the loop DOMAIN; neither chooses the tile SIZE — a band-tuned size composes with both (the skip floor arithmetic is unchanged by the size it runs on), and the cost MODEL that must count the skipped work (cost-model-counts-work-the-kernel-skips, entries_gpu_129 — the autotune ceiling side) is the estimation twin of this planning decision: cite, compose, never merge. ⚠ AUTHORING CONDITIONS (verdict, honored): the ≈half-window constant is the source's ASSERTED heuristic — its comment names the intent and no tile-size sweep exists in-source; the fixture tests the DIRECTION (smaller tiles relative to the band raise the skip ratio) and never re-pins the ½ constant as measured; the launch-overhead side of the trade (smaller tiles = more programs) is real and NOT modeled — the constant buys that balance, not a higher skip ratio. REGIME: attention/prefix computations whose mask gives the work BAND structure (sliding window, banded causal, local attention), a tiled implementation whose skip test can drop whole tile pairs, geometry chosen once per shape. ANTI-REGIMES: dense masks (no band — the skip test has nothing to eliminate, geometry-from-band is a no-op: the fixture's arm); masks whose structure is row-sparse and NOT interval-shaped (a bitmap-visibility scheme is the other family — entries_gpu_57's per-row bitmap owns it); feeds short enough that the tile clamp swallows the geometry (min(blk, seq) collapses the ladder — the geometry needs the sequence long relative to the tile); a single-tile computation (nothing to plan). NotBenchable-by-domain: the win metric is skipped-pair WORK fraction on a Metal attention backward — no fleet validator hosts it; the upstream magnitudes (8.1 ms fused vs 6.81 GB unfused at L=8192, the D=256 regression rows the PR itself carries) are provenance, never bars; the coupling arithmetic (interval distance, ratio vs size, ladder shape) is CPU-testable and IS the fixture. DEDUP (greps at authoring HEAD 60e516a7, 3+ vocabularies): 'caches its default' → ZERO owners (the R2 face's atom); 'half the window|tiles of about half' → the hits are R435 flood limiting, the gencheck window, the RES commit, the admission-FIFO window — none a tile-geometry owner; 'default_block|window.*tile.*geometr' → zero; the owned set re-confirmed at HEAD: gpu_57 + its B199 rider (entries_gpu_57), gpu_133 swa start-tile (entries_gpu_133), gpu_129 cost model (entries_gpu_129), gpu_127 zero-fill (entries_gpu_127). SOURCE: ml-explore/mlx PR #5214 merge d21fc3576d72f07705f003b8fd7910d3ae777276 (head 12e5a80), MIT — sdpa_vjp_blocks (:1387-1404) read at the pin; the per-tile O(1) skip test + the host-side plan in the same file; the vjp kernel side (scaled_dot_product_attention_vjp.metal) consumes the plan. Present at merge = their landed decision, never a PR lead (P113). Fixture: corpus/fixtures/b608_fixtures.rs f608_r1 (oracle-classification arm, direction arm over the 8..128 ladder at w=16/L=512, ladder-shape cells, band-beats-fixed at L=4096/w=64 with the >0.25 margin, dense anti-regime, the finer-than-ladder direction disclosure). Batch 608 / Plan 601 / Research 606.".to_string();

    KernelRule {
        rule_id: "band-structure-keys-tile-geometry".to_string(),
        gpu_concept,
        ref_shape: r#"// ref_shape: the fixed-hardware-default tile plan — one block
// size chosen for the silicon, applied to every feed; a windowed
// feed pays whole extra band-widths of tile pairs per row-tile
// because the straddling geometry defeats the skip test.
#![allow(dead_code)]

#[derive(Debug, Clone, Copy)]
struct FixedPlan {
    seq_len: usize,
    window: usize,
    tile: usize,
}

impl FixedPlan {
    fn n_tiles(&self) -> usize {
        (self.seq_len + self.tile - 1) / self.tile
    }

    // the skip predicate: a pair survives unless the row intervals
    // are farther apart than the window half-width.
    fn pair_skippable(&self, qi: usize, ki: usize) -> bool {
        let q0 = qi * self.tile;
        let q1 = (q0 + self.tile).min(self.seq_len) - 1;
        let k0 = ki * self.tile;
        let k1 = (k0 + self.tile).min(self.seq_len) - 1;
        k0 > q1 + self.window || q0 > k1 + self.window
    }

    fn skip_ratio(&self) -> f64 {
        let n = self.n_tiles();
        let mut skipped = 0usize;
        for qi in 0..n {
            for ki in 0..n {
                if self.pair_skippable(qi, ki) {
                    skipped += 1;
                }
            }
        }
        f64::from(skipped as u32) / f64::from((n * n) as u32)
    }
}

#[test]
fn the_fixed_default_wastes_band_pairs_on_a_windowed_feed() {
    let plan = FixedPlan { seq_len: 4096, window: 64, tile: 1024 };
    let ratio = plan.skip_ratio();
    // the fixed tile visits ~3 key tiles per row tile at ANY window
    // narrower than the tile: the ratio is pinned by the tile count,
    // not by the band.
    assert!(ratio < 0.5, "fixed default wastes the band: {ratio}");
}
"#
        .to_string(),
        opt_pattern: r#"// opt_pattern: the band-derived tile ladder — floor, doubling
// climb keyed on the window half-width, hardware cap; the no-window
// feed keeps the hardware default. The ≈half-window target is a
// source-asserted heuristic (launch-overhead balance), asserted here
// as SHAPE and DIRECTION only, never as a measured optimum.
#![allow(dead_code)]

#[derive(Debug, Clone, Copy)]
struct BandPlan {
    seq_len: usize,
    window: usize,
    tile: usize,
}

impl BandPlan {
    fn n_tiles(&self) -> usize {
        (self.seq_len + self.tile - 1) / self.tile
    }

    fn pair_skippable(&self, qi: usize, ki: usize) -> bool {
        let q0 = qi * self.tile;
        let q1 = (q0 + self.tile).min(self.seq_len) - 1;
        let k0 = ki * self.tile;
        let k1 = (k0 + self.tile).min(self.seq_len) - 1;
        k0 > q1 + self.window || q0 > k1 + self.window
    }

    fn skip_ratio(&self) -> f64 {
        let n = self.n_tiles();
        let mut skipped = 0usize;
        for qi in 0..n {
            for ki in 0..n {
                if self.pair_skippable(qi, ki) {
                    skipped += 1;
                }
            }
        }
        f64::from(skipped as u32) / f64::from((n * n) as u32)
    }
}

fn derive_default_block(window: usize, floor: usize, cap: usize) -> usize {
    if window == 0 {
        return cap;
    }
    let mut blk = floor;
    while blk < cap && blk * 2 <= window / 2 {
        blk *= 2;
    }
    blk
}

#[test]
fn smaller_tiles_relative_to_the_band_raise_the_skip_ratio() {
    let ratios: Vec<f64> = [8usize, 16, 32, 64, 128]
        .iter()
        .map(|&s| BandPlan { seq_len: 512, window: 16, tile: s }.skip_ratio())
        .collect();
    for pair in ratios.windows(2) {
        assert!(pair[0] > pair[1], "ratio must fall as tile grows: {ratios:?}");
    }
}

#[test]
fn the_ladder_shape_is_floor_cap_doubling() {
    assert_eq!(derive_default_block(0, 256, 1024), 1024);
    assert_eq!(derive_default_block(256, 256, 1024), 256);
    assert_eq!(derive_default_block(1024, 256, 1024), 512);
    assert_eq!(derive_default_block(2048, 256, 1024), 1024);
}

#[test]
fn band_derived_geometry_beats_the_fixed_default_on_windowed_work() {
    let derived = derive_default_block(64, 256, 1024);
    let band = BandPlan { seq_len: 4096, window: 64, tile: derived };
    let fixed = BandPlan { seq_len: 4096, window: 64, tile: 1024 };
    assert!(band.skip_ratio() > fixed.skip_ratio() + 0.25);
}

#[test]
fn a_dense_mask_is_the_anti_regime() {
    let plan = BandPlan { seq_len: 512, window: 512, tile: 32 };
    assert!(plan.skip_ratio().abs() < 1e-12);
}
"#
        .to_string(),
    }
}
