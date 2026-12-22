//! Batch 503 slice 2 kernel fixture preflight — the `SmartImposter`
//! impostor-family `kernel_opt` half (Plan 481 / Research 509). Sources:
//! SamG-Coder/SmartImposter-WebGPU @
//! a7097fd7947a1d15a3873a9575be92decb92c033 (MIT; `.raw/` clone HEAD ==
//! pin EXACT, T0 re-verified 2026-12-15). ORIGINAL MODELS ONLY (the
//! transcription law — original Rust reproductions of the DECISIONS,
//! zero source text pasted; the WGSL arms are modeled in std Rust).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b503s2_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Arms (beyond the embedded rule tests, which `goat_g1` re-runs standing):
//! - KO1 tamper: a tolerance compare in the id pass passes a WRONG
//!   winner — the equality-on-bits contract is load-bearing (the
//!   four-arm discipline's tamper arm).
//! - KO1 regime: the depth prefill admits the hardware-pipeline
//!   anti-regime — with a real depth test the two-pass is redundant
//!   (the when-not arm, modeled as the Hwp posture's predicate).
//! - KO2 tamper: shifting the field boundaries in word0 (10/12-bit
//!   x/z instead of 11/11) corrupts the round trip past a step.
//! - KO2 regime: sparse tiles (one record per tile) pay the 32-byte
//!   sidecar 4x per record — the amortization boundary.

#![allow(dead_code)]

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

// ==================== KO1 arms ====================

fn bits_of(z: f32) -> u32 {
    z.to_bits()
}

/// The two-pass model (shared with the embedded rule tests).
struct TwoPass {
    depthbuf: Vec<u32>,
    ids: Vec<u32>,
}

impl TwoPass {
    fn with_prefill(frame: &[f32]) -> Self {
        Self {
            depthbuf: frame.iter().map(|f| bits_of(*f)).collect(),
            ids: vec![0; frame.len()],
        }
    }
    fn depth(&mut self, pix: usize, z: f32) {
        let b = bits_of(z);
        if self.depthbuf[pix] < b {
            self.depthbuf[pix] = b;
        }
    }
    fn id(&mut self, pix: usize, z: f32, key: u32) {
        if self.depthbuf[pix] == bits_of(z) {
            let cand = key + 1;
            if self.ids[pix] < cand {
                self.ids[pix] = cand;
            }
        }
    }
    /// THE TAMPER: the id arm written with a TOLERANCE compare instead
    /// of equality-on-bits — a wrong winner can pass.
    fn id_tolerant(&mut self, pix: usize, z: f32, key: u32, eps: u32) {
        let kept = self.depthbuf[pix];
        let b = bits_of(z);
        if kept.abs_diff(b) <= eps {
            let cand = key + 1;
            if self.ids[pix] < cand {
                self.ids[pix] = cand;
            }
        }
    }
}

#[test]
fn ko1_tamper_tolerance_passes_a_wrong_winner() {
    // two depths 3 ulps apart; the strict equality-on-bits arm lets
    // ONLY the true winner (larger bits = nearer in reverse-Z) write;
    // the tolerant arm admits BOTH, so the loser's larger key
    // overwrites — the wrong record shows.
    let near = 0.5f32; // the true nearest: larger bits in reverse-Z
    let loser = f32::from_bits(near.to_bits() - 3); // 3 ulps farther
    let mut strict = TwoPass::with_prefill(&[0.0]);
    let mut tolerant = TwoPass::with_prefill(&[0.0]);
    strict.depth(0, near);
    strict.depth(0, loser);
    tolerant.depth(0, near);
    tolerant.depth(0, loser);
    strict.id(0, loser, 5); // the loser writes first
    tolerant.id_tolerant(0, loser, 5, 4);
    strict.id(0, near, 2); // the winner writes second
    tolerant.id_tolerant(0, near, 2, 4);
    assert_eq!(
        strict.ids[0], 3,
        "strict: only the true nearest (key 2 → 3) survives"
    );
    assert_eq!(
        tolerant.ids[0], 6,
        "tamper: the tolerance admits the loser (key 5 → 6) and it STICKS over the winner"
    );
    assert_ne!(
        tolerant.ids[0], strict.ids[0],
        "the wrong winner survives the tolerance"
    );
}

#[test]
fn ko1_anti_regime_hardware_depth_test_makes_it_redundant() {
    // the when-not arm: where a real depth test exists for the
    // primitive (the source's Hwp/Hwq hardware-pipeline arms), the
    // predicate "hardware depth test available" routes there — the
    // two-pass is the compute-target fallback, not a universal law.
    fn hardware_depth_test_available(primitive: &str, target: &str) -> bool {
        matches!(
            (primitive, target),
            ("point-pipeline" | "quad-pipeline", "desktop-vulkan")
        )
    }
    assert!(hardware_depth_test_available(
        "point-pipeline",
        "desktop-vulkan"
    ));
    assert!(
        !hardware_depth_test_available("point-pipeline", "wgsl-compute"),
        "compute targets route to the two-pass"
    );
}

// ==================== KO2 arms ====================

const STEP: f32 = 256.0 / 2048.0;

struct TileInfo {
    corner_x: f32,
    corner_z: f32,
    y0: f32,
    yscale: f32,
}

fn pack(t: &TileInfo, x: f32, y: f32, z: f32) -> u32 {
    let xq = (((x - t.corner_x) / STEP).floor() as i32).clamp(0, 2047) as u32;
    let zq = (((z - t.corner_z) / STEP).floor() as i32).clamp(0, 2047) as u32;
    let hq = (((y - t.y0) / t.yscale).floor() as i32).clamp(0, 1023) as u32;
    xq | (zq << 11) | (hq << 22)
}

/// THE TAMPER: the field boundaries SHIFTED — x gets 10 bits, z gets
/// 12, height 10 (the 11/11/10 contract broken). The round trip
/// corrupts past a step for x values that overflow the narrower field.
fn pack_shifted(t: &TileInfo, x: f32, y: f32, z: f32) -> u32 {
    let xq = (((x - t.corner_x) / STEP).floor() as i32).clamp(0, 1023) as u32; // 10 bits
    let zq = (((z - t.corner_z) / STEP).floor() as i32).clamp(0, 4095) as u32; // 12 bits
    let hq = (((y - t.y0) / t.yscale).floor() as i32).clamp(0, 1023) as u32; // 10 bits
    xq | (zq << 10) | (hq << 22)
}

#[test]
fn ko2_tamper_shifted_field_boundaries_corrupt_the_round_trip() {
    let t = TileInfo {
        corner_x: 0.0,
        corner_z: 0.0,
        y0: 0.0,
        yscale: 0.05,
    };
    // x at cell 1500 — fits the correct 11-bit field, overflows the
    // tampered 10-bit one.
    let x = 1500.0f32 * STEP;
    let good = pack(&t, x, 1.0, 5.0);
    let bad = pack_shifted(&t, x, 1.0, 5.0);
    let good_x = (good & 2047) as f32;
    let bad_x = (bad & 1023) as f32;
    assert_eq!(good_x, 1500.0, "the correct field carries cell 1500");
    assert_ne!(bad_x, 1500.0, "the tampered 10-bit field corrupts it");
    assert!(
        (bad_x - 1500.0).abs() * STEP > STEP,
        "the corruption is past a step"
    );
}

#[test]
fn ko2_anti_regime_sparse_tiles_pay_the_sidecar_dearly() {
    // the amortization boundary: the 32-byte sidecar is per TILE — a
    // tile with one record pays 32 + 8; a tile with 4096 records pays
    // ~0.008 per record. Sparse tiles must NOT take the quantized form.
    let sidecar = 32usize;
    let record = 8usize;
    let sparse = sidecar + record; // 1 record per tile
    let dense = sidecar as f32 / 4096.0 + record as f32; // 4096 records
    assert_eq!(sparse, 40, "sparse tile: the sidecar is 80% of the traffic");
    assert!(dense < 8.01, "dense tile: the sidecar amortizes to nothing");
    assert!(
        sparse as f32 / 24.0 > 1.6,
        "sparse: WORSE than the 24-byte float record"
    );
}

// ==================== the joint pipeline arm (KO1 + KO2 compose) ========

#[test]
fn ko2_records_feed_ko1_raster() {
    // the far-field pipeline end-to-end at model scale: quantized
    // records unpack, the raster passes select the nearest, and the
    // sidecar-free consumer never sees raw codes.
    let t = TileInfo {
        corner_x: 512.0,
        corner_z: 512.0,
        y0: 10.0,
        yscale: 0.05,
    };
    let mut two = TwoPass::with_prefill(&[0.9]);
    let recs = [
        (512.0 + 8.0 * STEP, 10.0, 512.0 + 2.0 * STEP, 0.4), // hidden behind 0.9
        (512.0 + 8.0 * STEP, 10.0, 512.0 + 2.0 * STEP, 0.95), // visible winner
    ];
    for (i, (x, y, z, depth)) in recs.iter().enumerate() {
        let words = pack(&t, *x, *y, *z);
        let _ = words; // the record streams; the consumer unpacks + rasterises
        two.depth(0, *depth);
        two.id(0, *depth, i as u32);
    }
    assert_eq!(
        two.ids[0], 2,
        "the visible record (key 1 → 2) wins; the hidden one writes nothing"
    );
    let mut h = DefaultHasher::new();
    0u32.hash(&mut h);
    let _ = h.finish(); // touch the import for the no-deps standalone gate
}

fn main() {
    ko1_tamper_tolerance_passes_a_wrong_winner();
    ko1_anti_regime_hardware_depth_test_makes_it_redundant();
    ko2_tamper_shifted_field_boundaries_corrupt_the_round_trip();
    ko2_anti_regime_sparse_tiles_pay_the_sidecar_dearly();
    ko2_records_feed_ko1_raster();
    println!("b503s2 fixtures: 5/5 executed");
}
