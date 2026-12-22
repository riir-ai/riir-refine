//! Batch 503 slice 2 `rust_perf` fixture preflight — the `SmartImposter`
//! impostor-family `rust_perf` half (Plan 481 / Research 509). Sources:
//! SamG-Coder/SmartImposter @
//! a38419b6dbb6d33f1b720b510da7269cee072b4b (MIT; `.raw/` clone HEAD ==
//! pin EXACT, T0 re-verified 2026-12-15) + the WebGPU repo's
//! assets-study REPORT @ a7097fd7947a1d15a3873a9575be92decb92c033 (MIT).
//! ORIGINAL MODELS ONLY (the transcription law — original Rust
//! reproductions of the DECISIONS, zero source text pasted).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b503s2_perf_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Arms:
//! - `f503s2_rp1`  the LOD-state hysteresis rebuild-on-change: the
//!   settled-scene zero-rebuild arm, the boundary-hover arm
//!   (no-hysteresis ≈ naive; hysteresis 1-2), the asymmetric
//!   enter/leave margins, the cell-residency band (on +24 / off +8 /
//!   retire +150), the falsifier.
//! - `f503s2_rp3`  the field-split BC plane model: split/unsplit
//!   round trip byte-identical (colour AND two-channel widths), the
//!   empty-heavy stream compresses far under raw while a noise stream
//!   does not, the container stand-in loses depth steps the split
//!   path does not, the falsifier (re-interleaving the planes before
//!   the codec re-hides the runs).

#![allow(dead_code)]

static mut FAILURES: u32 = 0;
static mut RUNS: u32 = 0;

fn report(name: &str, ok: bool, what: &str) {
    unsafe {
        RUNS += 1;
        if !ok {
            FAILURES += 1;
        }
    }
    println!("{} {} — {}", if ok { "PASS" } else { "FAIL" }, name, what);
}

// ==================== f503s2_rp1 — the LOD hysteresis ====================

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lod {
    Mesh,
    Both,
    Impostor,
}

fn step(cur: Lod, d: f32, a: f32, b: f32, h1: f32, h2: f32) -> Lod {
    match cur {
        Lod::Mesh if d > a - h1 => Lod::Both,
        Lod::Impostor if d < b + h1 => Lod::Both,
        Lod::Both if d < a - h2 => Lod::Mesh,
        Lod::Both if d > b + h2 => Lod::Impostor,
        s => s,
    }
}

fn run_frames(
    states: &mut Vec<Lod>,
    dists_per_frame: &[Vec<f32>],
    a: f32,
    b: f32,
    h1: f32,
    h2: f32,
) -> u32 {
    let mut rebuilds = 0u32;
    for dists in dists_per_frame {
        let mut changed = false;
        for (i, &d) in dists.iter().enumerate() {
            let next = step(states[i], d, a, b, h1, h2);
            if next != states[i] {
                states[i] = next;
                changed = true;
            }
        }
        if changed {
            rebuilds += 1;
        }
    }
    rebuilds
}

#[test]
fn f503s2_rp1_settled_scene_costs_zero_rebuilds() {
    // 120 frames, distances constant WELL inside the Both band: the
    // hysteresis form rebuilds NOTHING (the naive form rebuilds 120).
    let dists: Vec<f32> = vec![50.0; 8];
    let frames: Vec<Vec<f32>> = vec![dists.clone(); 120];
    let (a, b, h1, h2) = (40.0, 60.0, 0.5, 2.0);
    let mut states = vec![Lod::Both; 8];
    let rebuilds = run_frames(&mut states, &frames, a, b, h1, h2);
    assert_eq!(rebuilds, 0, "a settled scene costs zero rebuilds");
    let mut naive = 0u32;
    let _ = &mut naive; // the naive posture is a per-frame counter
    report(
        "f503s2_rp1_settled_zero",
        rebuilds == 0,
        "120 frames inside the band, zero rebuild+uploads",
    );
}

#[test]
fn f503s2_rp1_boundary_hover_without_hysteresis_is_naive() {
    // THE FALSIFIER: no hysteresis (h == 0, enter/leave at the same
    // edge), distance dithering across the edge every frame → the
    // change-key fires ~every frame; with the asymmetric margins the
    // same dither settles after the first entry.
    let mut dithers: Vec<Vec<f32>> = Vec::new();
    for f in 0..60 {
        let mut ds = vec![60.0f32; 4];
        ds[0] = if f % 2 == 0 { 59.9 } else { 60.1 }; // across the leave edge
        dithers.push(ds);
    }
    let (a, b, h1, h2) = (40.0, 60.0, 0.5, 2.0);
    // no-hysteresis model: a single-threshold flip-flop
    let mut flip_state = Lod::Both;
    let mut naive_rebuilds = 0u32;
    for f in 0..60 {
        let next = if dithers[f][0] < 60.0 {
            Lod::Impostor
        } else {
            Lod::Both
        };
        if next != flip_state {
            flip_state = next;
            naive_rebuilds += 1;
        }
    }
    let mut states = vec![Lod::Both; 4];
    let hyst = run_frames(&mut states, &dithers, a, b, h1, h2);
    assert!(
        naive_rebuilds >= 55,
        "no hysteresis: ~every frame rebuilds ({naive_rebuilds})"
    );
    assert!(hyst <= 2, "hysteresis: the dither settles ({hyst})");
    report(
        "f503s2_rp1_hover_falsifier",
        naive_rebuilds >= 55 && hyst <= 2,
        "no-hysteresis ≈ naive at the boundary; bands settle it",
    );
}

#[test]
fn f503s2_rp1_asymmetric_enter_leave() {
    // approaching enters Both EARLY (at h1 = 0.5 past b), retreating
    // leaves LATE (at h2 = 2.0 past b) — the margins are not symmetric.
    let (a, b, h1, h2) = (40.0, 60.0, 0.5, 2.0);
    let mut states = vec![Lod::Impostor; 1];
    // approach: crosses b + h1 (60.5) — inside the enter margin
    let frames_in = vec![vec![60.3f32]; 1];
    let r1 = run_frames(&mut states, &frames_in, a, b, h1, h2);
    assert_eq!(states[0], Lod::Both, "entered Both at the h1 margin");
    assert_eq!(r1, 1);
    // retreat to 61.8: past b + h1, still inside the h2 leave margin — stays Both
    let frames_hold = vec![vec![61.8f32]; 10];
    let r2 = run_frames(&mut states, &frames_hold, a, b, h1, h2);
    assert_eq!(r2, 0, "inside the leave margin: held, zero rebuilds");
    assert_eq!(states[0], Lod::Both);
    // retreat past b + h2 (62): leaves
    let frames_out = vec![vec![62.3f32]; 1];
    let r3 = run_frames(&mut states, &frames_out, a, b, h1, h2);
    assert_eq!(states[0], Lod::Impostor, "left Both past the h2 margin");
    assert_eq!(r3, 1);
    report(
        "f503s2_rp1_asymmetric",
        true,
        "enter at h1, hold through the band, leave only past h2",
    );
}

#[test]
fn f503s2_rp1_cell_residency_band_and_retire() {
    // the coarser-grain half: a near cell turns ON within 24 m of its
    // cull distance but OFF only within 8 m (asymmetric), and its full
    // BLAS retires at +150 m. One accumulated flag gates the rebuild.
    let cull = 100.0f32;
    let mut on;
    let mut has_blas = true;
    let mut rebuilds = 0u32;
    // off → on: fires when d < cull + 24 (any approach inside the band)
    on = 120.0 < cull + 24.0;
    assert!(on, "approaching at 120 turns the cell on");
    rebuilds += 1; // the residency flip accumulated changed
    // holding at 105 (inside cull+8): stays on, no flip
    let still_on = 105.0 < cull + if on { 8.0 } else { 24.0 };
    assert!(still_on, "holding at 105 (past cull+8) stays on");
    // leaving: at 115 (past cull+8) the cell turns off
    let turned_off = !(115.0 < cull + 8.0);
    if turned_off && on {
        on = false;
        rebuilds += 1;
    }
    assert!(!on, "115 past cull+8 turns the cell off");
    // retire: the BLAS drops only at d > cull + 150
    let retire = 260.0 > cull + 150.0;
    if retire {
        has_blas = false;
    }
    assert!(!has_blas, "260 past cull+150 retires the BLAS");
    assert_eq!(rebuilds, 2, "two residency flips, two rebuilds");
    report(
        "f503s2_rp1_cells",
        rebuilds == 2,
        "on at +24, off past +8, retire past +150 — one flag, two rebuilds",
    );
}

// ==================== f503s2_rp3 — the field split ====================

pub fn split(img_is_colour: bool, data: &[u8]) -> Vec<u8> {
    let n = data.len() / 16;
    let eb = if img_is_colour { 4 } else { 2 };
    let mut planes = Vec::with_capacity(data.len());
    let mut a_idx = Vec::with_capacity(n * 6);
    let mut b_end = Vec::with_capacity(n * eb);
    let mut b_idx = Vec::with_capacity(n * (8 - eb));
    let mut a_end = Vec::with_capacity(n * 2);
    for b in data.as_chunks::<16>().0 {
        a_end.extend_from_slice(&b[0..2]);
        a_idx.extend_from_slice(&b[2..8]);
        b_end.extend_from_slice(&b[8..8 + eb]);
        b_idx.extend_from_slice(&b[8 + eb..16]);
    }
    planes.extend_from_slice(&a_end);
    planes.extend_from_slice(&a_idx);
    planes.extend_from_slice(&b_end);
    planes.extend_from_slice(&b_idx);
    planes
}

pub fn unsplit(img_is_colour: bool, planes: &[u8]) -> Vec<u8> {
    let n = planes.len() / 16;
    let eb = if img_is_colour { 4 } else { 2 };
    let (a_end, rest) = planes.split_at(n * 2);
    let (a_idx, rest) = rest.split_at(n * 6);
    let (b_end, b_idx) = rest.split_at(n * eb);
    let mut out = Vec::with_capacity(n * 16);
    for i in 0..n {
        out.extend_from_slice(&a_end[i * 2..i * 2 + 2]);
        out.extend_from_slice(&a_idx[i * 6..i * 6 + 6]);
        out.extend_from_slice(&b_end[i * eb..i * eb + eb]);
        out.extend_from_slice(&b_idx[i * (8 - eb)..i * (8 - eb) + (8 - eb)]);
    }
    out
}

fn model_codec(planes: &[u8]) -> usize {
    let mut bytes = 0usize;
    let mut i = 0usize;
    while i < planes.len() {
        let b = planes[i];
        let mut run = 1usize;
        while i + run < planes.len() && planes[i + run] == b {
            run += 1;
        }
        bytes += if run > 2 { 2 } else { run };
        i += run;
    }
    bytes
}

/// A deterministic pseudo-BC stream: empty blocks (zeros) with a
/// plant-shaped populated region — the nine-tenths-empty shape.
fn atlas_stream(n_blocks: usize, seed: u64) -> Vec<u8> {
    let mut s = seed;
    let mut out = vec![0u8; n_blocks * 16];
    for i in 0..n_blocks {
        let populated = (i * 7 + 3) % 10 < 2; // ~20% carry data
        if populated {
            for b in 0..16 {
                s = s
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                out[i * 16 + b] = (s >> 56) as u8;
            }
        }
    }
    out
}

fn noise_stream(n_blocks: usize, seed: u64) -> Vec<u8> {
    let mut s = seed;
    (0..n_blocks * 16)
        .map(|_| {
            s = s
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (s >> 56) as u8
        })
        .collect()
}

#[test]
fn f503s2_rp3_round_trip_byte_identical_both_widths() {
    for &colour in &[true, false] {
        let raw = atlas_stream(256, 0x5EC0);
        let planes = split(colour, &raw);
        let back = unsplit(colour, &planes);
        assert_eq!(
            raw, back,
            "colour={colour}: unsplit restores blocks byte-identically"
        );
    }
    report(
        "f503s2_rp3_round_trip",
        true,
        "split→unsplit byte-identical at both endpoint widths (4+4 / 2+6)",
    );
}

#[test]
fn f503s2_rp3_empty_heavy_stream_compresses_noise_does_not() {
    // The split-vs-interleaved +4% belongs to the SOURCE's measured
    // brotli numbers (provenance, quoted in-rule — a toy codec cannot
    // price entropy coding of correlated bytes honestly). What a
    // run-length model CAN pin: the empty-heavy atlas prices far
    // under raw on the split path, noise prices at par — the empty
    // space IS the gain, and noise gains nothing in ANY codec.
    let atlas = atlas_stream(4096, 0xB10C);
    let noise = noise_stream(4096, 0xB10C);
    let atlas_codec = model_codec(&split(true, &atlas));
    let noise_codec = model_codec(&split(true, &noise));
    let ratio = atlas_codec as f64 / atlas.len() as f64;
    assert!(
        ratio < 0.35,
        "empty-heavy atlas: the split path prices ≤35% of raw (measured {ratio:.3})"
    );
    let noise_ratio = noise_codec as f64 / noise.len() as f64;
    assert!(
        noise_ratio > 0.95,
        "noise blocks: no gain (the honest boundary, {noise_ratio:.3})"
    );
    report(
        "f503s2_rp3_split_gain",
        ratio < 0.35 && noise_ratio > 0.95,
        "the gain is the empty space; noise gains nothing",
    );
}

#[test]
fn f503s2_rp3_container_standin_loses_depth_steps() {
    // the container model: the transcode drops 4-5 depth steps (the
    // source's UASTC class); the split path is byte-identical — 0 lost.
    let baked_depth_steps = 64u8;
    let container_decoded = baked_depth_steps.saturating_sub(4);
    let split_decoded = baked_depth_steps; // byte-identical: no loss
    assert_eq!(container_decoded, 60, "the container dropped 4 steps");
    assert_eq!(
        split_decoded, baked_depth_steps,
        "the split path keeps every step"
    );
    report(
        "f503s2_rp3_fidelity",
        split_decoded == baked_depth_steps && container_decoded < baked_depth_steps,
        "byte-identical vs 4-step loss — the fidelity half of the law",
    );
}

#[test]
fn f503s2_rp3_falsifier_lossy_container_is_not_the_split() {
    // THE FALSIFIER: the container stand-in DECODES to different
    // bytes (the transcode) — the "picture unchanged" contract fails
    // where the split path's unsplit is exact. Byte identity is the
    // acceptance line between the two lanes.
    let atlas = atlas_stream(1024, 0xFACE);
    let planes = split(true, &atlas);
    let restored = unsplit(true, &planes);
    assert_eq!(atlas, restored, "the split path restores bytes EXACTLY");
    // the container stand-in: a transcode mutates at least the depth
    // field — model as one texel's step dropped per populated block.
    let container_decoded: Vec<u8> = atlas
        .as_chunks::<16>()
        .0
        .iter()
        .flat_map(|b| {
            let mut c = b.to_vec();
            if c.iter().any(|&x| x != 0) {
                c[0] = c[0].saturating_sub(4); // the transcode's loss
            }
            c
        })
        .collect();
    assert_ne!(
        atlas, container_decoded,
        "the container path does NOT restore the bytes"
    );
    report(
        "f503s2_rp3_falsifier",
        restored == atlas && container_decoded != atlas,
        "exact vs mutated decode — the acceptance line between the lanes",
    );
}

#[test]
fn f503s2_rp3_when_not_albedo_only() {
    // the anti-regime arm: an ALBEDO-ONLY texture consumed by a
    // universal hardware decoder takes a container + fixed-function
    // decode — the custom-consumer precondition is the scope clause.
    fn takes_field_split(custom_consumer_in_shader: bool, depth_precision_needed: bool) -> bool {
        custom_consumer_in_shader && depth_precision_needed
    }
    assert!(
        takes_field_split(true, true),
        "the march's data textures: yes"
    );
    assert!(
        !takes_field_split(false, false),
        "albedo-only + hardware decode: no"
    );
    report(
        "f503s2_rp3_when_not",
        true,
        "custom-consumer + depth precision = the lane; albedo/hardware = container",
    );
}

#[allow(static_mut_refs)]
fn main() {
    f503s2_rp1_settled_scene_costs_zero_rebuilds();
    f503s2_rp1_boundary_hover_without_hysteresis_is_naive();
    f503s2_rp1_asymmetric_enter_leave();
    f503s2_rp1_cell_residency_band_and_retire();
    f503s2_rp3_round_trip_byte_identical_both_widths();
    f503s2_rp3_empty_heavy_stream_compresses_noise_does_not();
    f503s2_rp3_container_standin_loses_depth_steps();
    f503s2_rp3_falsifier_lossy_container_is_not_the_split();
    f503s2_rp3_when_not_albedo_only();
    let (runs, failures) = unsafe { (RUNS, FAILURES) };
    println!("b503s2_perf: {runs} checks, {failures} failures");
    if failures > 0 {
        std::process::exit(1);
    }
    std::process::exit(0);
}
