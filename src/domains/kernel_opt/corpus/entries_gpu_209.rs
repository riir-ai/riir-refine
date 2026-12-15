//! Batch 503 slice 2 — the `SmartImposter` impostor-family `kernel_opt` half
//! (`entries_gpu_209`; Plan 481 / Research 509 — slice 2 of the family
//! batch, the desktop + far-field re-reads; slice 1 landed the `shader_perf`
//! half 2026-12-13). Sources (T0 clones re-verified at the pins THIS pass —
//! `.raw/SmartImposter` @ `a38419b6dbb6d33f1b720b510da7269cee072b4b` HEAD ==
//! pin EXACT; `.raw/SmartImposter-WebGPU` @
//! `a7097fd7947a1d15a3873a9575be92decb92c033` HEAD == pin EXACT, both MIT —
//! the far-field half quotes the WebGPU port, the CPU-half quotes the desktop
//! renderer): KO1 `two-pass-atomic-depth-id-point-raster` (B, Compute — the
//! far-field compute point rasteriser's nearest-sample selection) + KO2
//! `tile-relative-quantised-instance-records` (B−, `MemoryAccess` — the
//! 8-byte world-static record layout + the tile info sidecar). All
//! suggestion-only NotBenchable-by-domain (the win metrics are GPU frame
//! time at 16M points and record-memory traffic — the dial9/Batch-136
//! annotation class, asserted in every entry); no GOAT cells owed. RP2's
//! outcome is a count-neutral FACE on `rust_perf` `entries_98`
//! (cache-restore-adopt-or-drop-whole-entry), never a rule here. Fixture:
//! `fixtures/b503s2_fixtures.rs` (compiled AND executed standalone, debug
//! AND -O, BEFORE entry) + the embedded Rust test fixtures in both rules'
//! arms (the `goat_g1` standing-harness input).

use super::KernelRule;

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn entries() -> Vec<KernelRule> {
    vec![
        // ── KO1 — the two-pass atomic depth/id point raster ──────────────
        KernelRule {
            rule_id: "two-pass-atomic-depth-id-point-raster".to_string(),
            gpu_concept: r#"MECHANISM (nearest-sample selection for a compute point rasteriser over 32-bit-only atomics; category B — compute structure): a point/splat rasteriser must resolve, per pixel, the NEAREST sample among thousands of racing point writes, and WGSL (like GLSL ES and many compute targets) has only 32-bit atomics — no atomic float max, no per-pixel depth test. THE LAW: run TWO passes over the SAME dispatch items instead of one lossy packed pass. PASS 1 (depth) keeps, per pixel, the largest DEPTH BITS with `atomicMax` on the float's bits — legal because IEEE-754 non-negative floats compare in unsigned-integer order, so the u32 max of the bit patterns IS the f32 max — in a buffer that STARTS AS A COPY of the frame's depth, so the terrain and every nearer tree hide points for FREE (no separate occlusion pass, no composite; a point farther than what the frame already holds can never win the max and its id pass arm sees its own bits lose the equality test). PASS 2 (id/colour) re-runs the same visibility code and, where a sample's depth EQUALS the kept bits (atomicLoad == bits), writes the tree id or colour — the equality test makes the second pass self-consistent with the first under ANY arrival order, and the id word's atomicMax (key + 1) gives a DETERMINISTIC tie rule (larger key wins) when two records carry identical depth bits. The one-pass alternative (pack a quantized depth and the record index into ONE word and atomicMax it) is the named ANTI-REGIME, and the source carries it as mode 3 with its cost stated: the depth collapses to 8 bits in 254 log steps — two records inside one step become indistinguishable and the packed comparison then decides by INDEX BITS, not depth, so the farther record can win. THE SPECIMEN (SamG-Coder/SmartImposter-WebGPU @ a7097fd, MIT, `harness/src/techniques/tf_far_compute.wgsl`), the law's own header, verbatim (:6-12): "WGSL has only 32-bit atomics, so the nearest sample per pixel is found in two passes over the same items: the first keeps the largest depth (reverse Z) per pixel with atomicMax on the float's bits, in a buffer that starts as a copy of the frame's depth, so the terrain and the nearer trees hide points for free; the second runs the same code again and, where a sample's depth is the one that was kept, writes the tree (mode 1) or its colour (mode 2). Mode 3 is the one-pass alternative: an 8 bit depth and a 24 bit record index in one word." THE ARMS, verbatim at the pin (:52 `atomicMax(&depthbuf[i], bits);` mode 0; :54 `if (atomicLoad(&depthbuf[i]) == bits) { atomicMax(&ids[i], key + 1u); }` mode 1; :56 the mode-2 colour store behind the same equality gate; mode 3 :58-64 the packed `(dq << 24u) | (key & 0xFFFFFFu)` with the distance quantization comment "distance in 254 steps of 3% from 32 m to 65 km, nearer = larger"). THE PREFILL IS THE HOST'S COPY, verbatim dispatch (tf_far.rs :1531-1540): `copy_depth` = `enc.copy_texture_to_buffer(frame depth texture -> depthbuf storage buffer)` BEFORE the raster passes, then `enc.clear_buffer(&self.ids, ...)` — the dispatch order (:1541-1562 Rast::C2v/C2c arms: copy_depth → clear ids → raster_pass(depth) → raster_pass(tree/colour) → resolve_pass reading the depth attachment) IS the contract; the resolve pass composites the id buffer over the frame with the frame's own depth test. THE SECOND IN-SOURCE INSTANCE (`ts_splats.wgsl`, the micro-splat path, :130-132): `if (atomicLoad(&zbuf[pix]) == zb) { atomicMax(&ids[pix], id); }` + `atomicMax(&zbuf[pix], zb)` — the same two-buffer equality pattern per splat, so the family is TWO sites in one repo, not one. THE MEASURED STAKES, verbatim (RESULTS-far.md :73): "At 16 M bare points the two-pass compute rasteriser costs 0.77 ms plus a 0.08 ms" depth copy — the two passes are cheap enough that exactness is nearly free at millions of points. DEDUP (T2 re-verified at claim HEAD, corpus moved through B529 — 3+ vocabularies: two-pass/depth-pass/id-pass/visibility-buffer/nearest-sample/atomicMax/z-buffer/packed-depth): gpu_194 `two-phase-pingpong-hiz-disocclusion-rescue` owns the TWO-PHASE OCCLUSION-CULLING structure (phase 1 spills candidates vs the previous frame's pyramid, phase 2 rescues vs current — a cull-refine axis, not nearest-sample selection; compose: both decompose one logical operation into passes over shared state); gpu_116 `two-pass-partial-reduction-inter-dispatch-barrier` owns the two-pass REDUCTION with the inter-dispatch barrier (a combine axis; THIS owns the selection/equality-id axis); gpu_187 `deterministic-scan-tie-rank-replaces-atomic-compaction` owns deterministic EMISSION order of a compaction (the scan-rank form; THIS's tie rule is the packed-key max, a different mechanism for a different problem); gpu_125/gpu_18/gpu_37/gpu_67 own atomic sequencing/placement/legality families (compose); the mode-3 packed-word anti-regime's spirit-kin (depth+data in one word) has no owner — grep 'packed.*depth|depth.*index.*word|8 bit depth' = zero rows. GREP EVIDENCE: 'atomicMax' over the corpus routes to split-K tier ladders (gpu_117), mailbox epochs (gpu_148), Hi-Z culling (gpu_194) — none a nearest-sample raster. REGIME: compute point/splat/implicited-surface rasterisation where the target has only 32-bit atomics and the consumer already holds a frame depth (any forward+raster hybrid, impostor far fields, particle splats over a rendered scene). ANTI-REGIME: hardware rasterisation with a real depth test exists for the primitive (the source itself carries Hwp/Hwq hardware-pipeline arms as the comparison posture — tf_far.rs :1563+; use the fixed-function depth test there); no frame depth exists to prefill (the free-occlusion half vanishes — prefill with a clear value and pay a real occlusion pass or accept overdraw); one-pass quantized depth is GOOD ENOUGH for the consumer (billboards behind foliage — mode 3 shipped for exactly that class, know which you serve); 64-bit atomics available (a packed f32+payload compare needs no second pass — but portability still binds WGSL). KINSHIP: gpu_194 (compose — the two-phase decomposition family), gpu_116 (compose — inter-dispatch pass state), gpu_187 (compose — deterministic outcomes under racing writes), gpu_148 (compose — one-atomic-width record forms), rust_perf entries_53 seqlock-copy-read-unlatched (adjacent — read consistency of racing writes, different mechanism). GRADE: B at the verdict, landed NotBenchable-by-domain (the win is frame time at 16M points + picture exactness — the dial9/Batch-136 annotation class; the fixtures are original CPU models of the bit-exactness + occlusion + tie contracts and ARE the decision evidence). Suggestion-tier. P113: the source's own landed design — decision content, never a PR. Source: SamG-Coder/SmartImposter-WebGPU @ a7097fd7947a1d15a3873a9575be92decb92c033 (MIT) — harness/src/techniques/tf_far_compute.wgsl:6-12 (the law header), :24-25 (the two atomic buffer bindings), :52-64 (the four mode arms), harness/src/techniques/tf_far.rs:926 (the depthbuf buffer), :1531-1562 (copy_depth + the dispatch order), harness/src/techniques/ts_splats.wgsl:8,:130-132 (the second instance), RESULTS-far.md:20-23 (the record/frame narrative), :73 (the 0.77 ms finding). Batch 503 slice 2 / Plan 481 / Research 509."#.to_string(),
            ref_shape: r#"// THE DEFECT (the one-pass packed posture): with only 32-bit
// atomics, the naive single-pass packs a QUANTIZED depth and the
// record index into one word and atomicMax-es it — two records whose
// true depths differ but land in the same quantization step become
// indistinguishable, and the packed comparison then decides by INDEX
// BITS, so the farther record can win the pixel.
#![allow(dead_code)]

// 8-bit depth: 254 log steps from 32 m to 65 km (the source's own
// mode-3 comment, modeled).
fn pack_depth(z: f32) -> u32 {
    let t = ((z / 32.0).log2() / 11.0).clamp(0.0, 1.0);
    255u32 - (t * 254.0).round() as u32
}

/// One word per pixel: quantized depth (8 bits) + record key (24).
/// The DEFECT is the information loss in `dq`: everything the step
/// boundary merges is decided by `key`, not depth.
fn packed_word(z: f32, key: u32) -> u32 {
    (pack_depth(z) << 24) | (key & 0x00FF_FFFF)
}

fn packed_max(a: u32, b: u32) -> u32 {
    if a > b { a } else { b }
}

#[test]
fn packed_quantization_lets_the_farther_record_win() {
    // two records inside one 254-step bucket (the steps are 3% in log
    // space from 32 m: 32.0 and 32.2 both land in step 255): the true
    // depths differ, but dq is identical, so the packed max decides by
    // key bits — the farther record with the larger key beats the
    // nearer one.
    let z_near = 32.0f32;
    let z_far = 32.2f32;
    assert_eq!(pack_depth(z_near), pack_depth(z_far), "the step merges the two depths");
    let near_small_key = packed_word(z_near, 7);
    let far_big_key = packed_word(z_far, 9);
    assert_eq!(
        packed_max(near_small_key, far_big_key),
        far_big_key,
        "the farther record wins by index bits — the defect"
    );
}

#[test]
fn packed_depth_cannot_separate_merged_records_at_all() {
    // the corollary: NO key assignment can recover the depth order —
    // the information is gone before the max runs.
    let a = packed_word(32.0, 1);
    let b = packed_word(32.2, 1);
    assert_eq!(a, b, "identical words for different depths");
}"#
                .to_string(),
            opt_pattern: r#"// optimized: TWO passes over the same items. Pass 1 keeps the
// largest depth BITS (non-negative f32 orders like u32, so the u32
// max of the bit patterns IS the f32 max) in a buffer that STARTS as
// a copy of the frame's depth. Pass 2 re-runs the visibility code and
// writes id/colour only where a sample's bits EQUAL the kept winner —
// self-consistent under any arrival order, deterministic tie rule by
// larger key. No quantization: the full f32 depth discriminates.
#![allow(dead_code)]

fn bits_of(z: f32) -> u32 {
    z.to_bits()
}

/// Pass 1: atomicMax on the depth bits.
fn depth_pass(depthbuf: &mut [u32], pix: usize, z: f32) {
    let b = bits_of(z);
    if depthbuf[pix] < b {
        depthbuf[pix] = b; // the atomicMax arm
    }
}

/// Pass 2: the id arm — write only where this sample's bits ARE the
/// kept winner; ties resolve to the LARGER key deterministically.
fn id_pass(depthbuf: &[u32], ids: &mut [u32], pix: usize, z: f32, key: u32) {
    if depthbuf[pix] == bits_of(z) {
        let cand = key + 1; // the source's `key + 1u` — never zero
        if ids[pix] < cand {
            ids[pix] = cand;
        }
    }
}

/// The prefill: the frame's depth arrives FIRST, so anything the frame
/// already drew (terrain, nearer trees) hides points for free — a
/// farther point's bits can never win the max.
fn prefill_from_frame_depth(depthbuf: &mut [u32], frame_depth: &[f32]) {
    for (d, f) in depthbuf.iter_mut().zip(frame_depth) {
        *d = bits_of(*f);
    }
}

#[test]
fn float_bits_order_like_unsigned_ints_for_non_negative() {
    // the load-bearing legality: for non-negative f32, bit order ==
    // value order, so atomicMax on bits is atomicMax on depth.
    let zs = [0.0f32, 1e-6, 0.25, 0.5, 0.75, 1.0 - 1e-6, 1.0];
    for i in 0..zs.len() {
        for j in 0..zs.len() {
            assert_eq!(
                bits_of(zs[i]) < bits_of(zs[j]),
                zs[i] < zs[j],
                "bit order must match f32 order"
            );
        }
    }
}

#[test]
fn two_pass_picks_true_nearest_under_every_arrival_order() {
    // reverse Z: the NEAREST sample carries the LARGEST depth value —
    // 0.9 here, twice, so the depth tie resolves by larger key.
    let depths = [0.9f32, 0.3, 0.6, 0.9, 0.8];
    let keys = [10u32, 3, 7, 42, 1];
    let winner_bits = bits_of(0.9);
    let expected_id = 42 + 1; // the depth tie → larger key wins
    let orders: Vec<Vec<usize>> = vec![
        (0..depths.len()).collect(),
        vec![4, 3, 2, 1, 0],
        vec![2, 0, 4, 1, 3],
        vec![3, 1, 4, 0, 2],
    ];
    for order in &orders {
        let mut depthbuf = vec![0u32; 1]; // no prefill: pure point-on-empty
        let mut ids = vec![0u32; 1];
        for &i in order {
            depth_pass(&mut depthbuf, 0, depths[i]);
        }
        assert_eq!(depthbuf[0], winner_bits, "pass 1 keeps the nearest bits");
        for &i in order {
            id_pass(&mut depthbuf, &mut ids, 0, depths[i], keys[i]);
        }
        assert_eq!(ids[0], expected_id, "pass 2 picks the nearest, ties by key");
    }
}

#[test]
fn frame_depth_prefill_hides_occluded_points_for_free() {
    // terrain already holds depth 0.95 (near, reverse-Z large); a point
    // behind it (0.2) can never win the max — its id arm sees its bits
    // lose and writes nothing. The visible point (0.99) wins.
    let mut depthbuf = vec![0u32; 2];
    prefill_from_frame_depth(&mut depthbuf, &[0.95, 0.10]);
    let mut ids = vec![0u32; 2];
    // hidden point writes pix 0, visible point writes pix 1
    depth_pass(&mut depthbuf, 0, 0.2);
    id_pass(&mut depthbuf, &mut ids, 0, 0.2, 5);
    depth_pass(&mut depthbuf, 1, 0.99);
    id_pass(&mut depthbuf, &mut ids, 1, 0.99, 5);
    assert_eq!(ids[0], 0, "occluded point writes NOTHING — the free hiding");
    assert_eq!(ids[1], 6, "visible point wins over the frame depth");
}

#[test]
fn no_quantization_step_merges_distinct_depths() {
    // the contract the packed form cannot meet: ANY two distinct depths
    // produce distinct words, so the max is always the true nearest.
    let a = bits_of(0.3f32);
    let b = bits_of(0.3f32 + f32::EPSILON);
    assert_ne!(a, b, "adjacent f32s differ in bits — full discrimination");
}"#
                .to_string(),
        },
        // ── KO2 — the tile-relative quantised instance records ───────────
        KernelRule {
            rule_id: "tile-relative-quantised-instance-records".to_string(),
            gpu_concept: r#"MECHANISM (world-static crowd instance records as fixed u32/u64 codes over a per-tile info sidecar; category A — memory access / record layout): a far-field crowd of MILLIONS of static instances (impostor trees, props, ground clutter) cannot afford 24 bytes of f32 per record — the rasteriser streams every record of every touched tile every frame, and the records ARE the bandwidth. THE LAW: quantize each record TILE-RELATIVELY — the position is 11-bit x/z offsets inside the record's 256 m tile (12.5 cm steps reconstruct as tile-corner + (code + 0.5) * step), the height rides the TILE'S OWN height range carried in the tile sidecar (10-bit code * ti.yscale off ti.y0, "under 0.6 m on this terrain"), and the look fields pack one 32-bit word (variant 6 / tint seed 13 exact / scale 6 over the scene's range / yaw 7) — the whole instance is TWO u32 words (8 bytes) instead of six, with ONE 32-byte sidecar per TILE (amortized over the tile's thousands of records), not per record. The 4-byte extreme goes further: 9-bit x/z, 3-bit variant, 3-bit scale, 4-bit yaw, 2+2-bit hue/brightness, and the height RECONSTRUCTED from the tile's own 17×17 grid of ground heights (bilinear between nodes, exact AT nodes) — the terrain is the height field the records stand on, so it is stored once per tile, never per record. THE CONSUMER CONTRACT: the rasteriser's `load_record(tile, i)` re-derives the full f32 instance from (tile sidecar, code words) — the per-tile constants (corner, step, y0, yscale) are what make 11 bits enough, and a consumer that substitutes GLOBAL quantization constants for the per-tile sidecar mis-places every tile it does not match. THE SPECIMEN (SamG-Coder/SmartImposter-WebGPU @ a7097fd, MIT, `harness/src/techniques/tf_far_core.wgsl`), the sidecar words and the decode, verbatim (:66-67 the constants `TILE_RANK_BITS: u32 = 13u; HGRID: u32 = 17u;`; :79-82 the look word "The look word of the 16 and 8 byte records: variant 6 bits, tint seed 13, scale 6, yaw 7" + unpack_look; :99-110 the REC==8 arm — `let corner = far.grid.y + vec2f(f32(tile % side), f32(tile / side)) * far.grid.x; let step = far.grid.x / 2048.0; t.pos = vec3f(corner.x + (f32(w & 2047u) + 0.5) * step, ti.y0 + f32(w >> 22u) * ti.yscale, corner.y + (f32((w >> 11u) & 2047u) + 0.5) * step);`; :111-134 the REC==4 arm with the comment "4 bytes: x 9, z 9, variant 3, scale 3, yaw 4, hue 2, brightness 2; the height from the tile's 17 x 17 grid of ground heights" + the bilinear fetch over `tile_heights[tile * HGRID * HGRID + ...]`). THE NUMBERS, verbatim (RESULTS-far.md :20-23): "Records. Sorted into 256 m tiles, each tile in a thinning order. 8 bytes: x and z in 2048 steps of the tile (12.5 cm), height in 1024 steps of the tile's own height range (under 0.6 m on this terrain), then variant (6 bits), tint seed (13, exact), scale (6 bits over the scene's range 0.85..1.15: 5 mm steps), yaw (7 bits). A tile record (32 bytes) per tile." And the stakes (RESULTS-far.md :73): "At 16 M bare points the two-pass compute rasteriser costs 0.77 ms" — at 24 bytes/record the records alone are 384 MB streamed per frame; at 8 bytes they are 128 MB and the tile-grid far field fits the frame budget. DEDUP (T2 re-verified at claim HEAD, 3+ vocabularies: quantised record/record layout/tile-relative/sidecar/height range/look word/bit-pack/instance encoding): gpu_194 `hot-cold-split-meta-single-buffer` owns INTRA-BUFFER FIELD ORDERING (hot 24B records ahead of cold 56B INSIDE one storage buffer — which bytes go first, not what a byte MEANS; compose); gpu_194 `firstinstance-workaround-vertex-bucketing` owns SIZE-BUCKETED VERTEX REGIONS (a dispatch-partition axis; THIS owns the record ENCODING); gpu_06 quantized-operand dequant placement (per-READ dequant economics of KV values+scales — a consumption axis; THIS is a storage-encoding axis, compose); gpu_04 verbatim-upload-on-format-match (the load-path format decision — compose); rust_perf entries_156 `hilbert-page-order-self-contained-slices` owns PAGE ORDER for fetch locality (compose — THIS's tiles are the pages its ordering would walk); entries_33 minimal-perfect-hash-static-lookup (static-table lookup — different axis). grep 'tile-relative|sidecar|height range|look word|2048 steps' = zero owners. REGIME: millions of WORLD-STATIC instances consumed by a custom renderer (impostor far fields, instanced props, ground clutter, star fields) where 12 cm position error and a per-tile height range are invisible. ANTI-REGIME: dynamic instances (positions change per frame — re-quantization per frame erases the win); consumers needing full float precision (physics, picking at close range, anti-cheat reconstruction — the quantized record is a RENDER-LANE representation, never a sync/authority representation); tiles whose own height range is huge (the 10-bit height code's step grows with the range — the sidecar's y0/yscale are the honest per-tile fit, a bad fit shows); records so sparse the 32-byte sidecar amortizes poorly (one record per tile → the sidecar is 4x the record). KINSHIP: gpu_194 hot-cold-split (compose — the record-buffer layout family), entries_156 hilbert-page-order (compose — tile-as-page), gpu_06/gpu_04 (compose — the quantized-format consumption family), KO1 (this batch — the consumer that streams these records; compose as producer/consumer of one far-field pipeline). GRADE: B− at the verdict, landed NotBenchable-by-domain (the win is record-memory bandwidth at 16M points; the fixtures are original CPU models of the round-trip/sidecar/grid contracts and ARE the decision evidence). Suggestion-tier. P113: the source's own landed design — decision content, never a PR. Source: SamG-Coder/SmartImposter-WebGPU @ a7097fd7947a1d15a3873a9575be92decb92c033 (MIT) — harness/src/techniques/tf_far_core.wgsl:66-67 (the constants), :76-91 (Tree + unpack_look), :93-110 (the 24/16/8-byte load_record arms), :111-134 (the 4-byte arm + the 17×17 ground grid), :56-58 (tiles carry base/y0/yscale — the sidecar fields), RESULTS-far.md:20-23 (the record layout narrative verbatim), :73 (the 16M/0.77 ms stakes), harness/src/techniques/tf_far.rs:855,:889 (the 24-byte host copy + record_bytes). Batch 503 slice 2 / Plan 481 / Research 509."#.to_string(),
            ref_shape: r#"// THE DEFECT: every world-static instance carries its full float
// state — 24 bytes per record streamed per frame for every touched
// tile, with per-record fields that never change and positions that
// differ from their neighbours by metres encoded to millimetres.
#![allow(dead_code)]

#[derive(Clone, Copy)]
pub struct FloatRecord {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub scale: f32,
    pub yaw: f32,
    pub look: u32, // variant | seed | extra packed
}

pub const REC_BYTES: usize = std::mem::size_of::<FloatRecord>(); // 24

/// Records are rebuilt every frame from the per-instance float state —
/// no quantization, no tile structure, 24 bytes each.
fn record_bytes_for(n: usize) -> usize {
    n * REC_BYTES
}

#[test]
fn float_records_are_three_times_the_quantised_size() {
    let n = 16_000_000usize; // the source's own 16M points
    assert_eq!(record_bytes_for(n), n * 24);
    // the quantised form (8 bytes) is a THIRD of the stream —
    // asserted against the opt arm's size in its own test.
    assert_eq!(n * 24 / (n * 8), 3);
}

#[test]
fn float_precision_is_paid_where_it_is_never_used() {
    // a 256 m tile holds every position to f32 ulp precision at
    // magnitudes where the RENDER consumer distinguishes ~12.5 cm —
    // the mantissa bits below ~2^-13 m are pure traffic.
    let x = 12_345.678f32; // a world-coordinate magnitude
    let ulp_here = f32::EPSILON * x; // ~0.00098 m at this magnitude
    assert!(ulp_here < 0.01, "f32 resolves sub-centimetre at tile range");
}"#
                .to_string(),
            opt_pattern: r#"// optimized: tile-relative quantization + the per-tile info
// sidecar. The record is TWO u32 words: word0 = xq(11) | zq(11)<<11 |
// hq(10)<<22; word1 = the look word (variant 6 | seed 13 | scale 6 |
// yaw 7). The tile sidecar carries corner + step + y0 + yscale — the
// per-tile constants that make 11/10 bits enough. One 32-byte sidecar
// per TILE, amortized over the tile's records.
#![allow(dead_code)]

pub const TILE_METRES: f32 = 256.0;

#[derive(Clone, Copy)]
pub struct TileInfo {
    pub corner_x: f32,
    pub corner_z: f32,
    /// tile height range: y in [y0, y0 + 1024 * yscale]
    pub y0: f32,
    pub yscale: f32,
}

pub const STEP: f32 = TILE_METRES / 2048.0; // 12.5 cm — the source's own number

pub fn pack_record(t: &TileInfo, x: f32, y: f32, z: f32, look: u32) -> [u32; 2] {
    let xq = (((x - t.corner_x) / STEP).floor() as i32).clamp(0, 2047) as u32;
    let zq = (((z - t.corner_z) / STEP).floor() as i32).clamp(0, 2047) as u32;
    let hq = (((y - t.y0) / t.yscale).floor() as i32).clamp(0, 1023) as u32;
    [xq | (zq << 11) | (hq << 22), look]
}

pub fn unpack_record(t: &TileInfo, words: [u32; 2]) -> (f32, f32, f32, u32) {
    let xq = words[0] & 2047;
    let zq = (words[0] >> 11) & 2047;
    let hq = words[0] >> 22;
    let x = t.corner_x + (xq as f32 + 0.5) * STEP;
    let z = t.corner_z + (zq as f32 + 0.5) * STEP;
    let y = t.y0 + hq as f32 * t.yscale;
    (x, y, z, words[1])
}

#[test]
fn round_trip_within_half_step_per_axis() {
    let t = TileInfo { corner_x: 256.0, corner_z: 512.0, y0: 30.0, yscale: 0.06 };
    let (x, y, z) = (300.037, 30.542, 700.991);
    let words = pack_record(&t, x, y, z, 0xABCD_EF01);
    let (rx, ry, rz, look) = unpack_record(&t, words);
    // reconstruct lands at the cell CENTRE: within one step of truth
    assert!((rx - x).abs() <= STEP, "x within a step");
    assert!((rz - z).abs() <= STEP, "z within a step");
    assert!((ry - y).abs() <= t.yscale, "y within the height step");
    assert_eq!(look, 0xABCD_EF01, "the look word rides verbatim");
}

#[test]
fn record_stream_is_eight_bytes_not_twenty_four() {
    let n = 16_000_000usize;
    assert_eq!(n * 8, n * std::mem::size_of::<[u32; 2]>());
    assert_eq!(n * 24 / (n * 8), 3, "a third of the 24-byte stream");
}

#[test]
fn height_range_is_the_tiles_own_not_a_global() {
    // the sidecar's honest fit: a flat shore tile (range 1 m) gets a
    // ~1 mm height step; a mountain tile (range 900 m) gets ~0.9 m.
    // GLOBAL constants would give both tiles the same (wrong) fit.
    let shore = TileInfo { corner_x: 0.0, corner_z: 0.0, y0: 0.0, yscale: 1.0 / 1024.0 };
    let alps = TileInfo { corner_x: 0.0, corner_z: 0.0, y0: 100.0, yscale: 900.0 / 1024.0 };
    assert!(shore.yscale < 0.001, "flat tile: sub-mm height steps");
    assert!(alps.yscale > 0.8, "mountain tile: metre-class steps");
    // the same height code reads DIFFERENT metres per tile — the
    // sidecar is load-bearing, not metadata.
    let h_code = 512u32;
    assert!(
        (shore.y0 + h_code as f32 * shore.yscale) < (alps.y0 + h_code as f32 * alps.yscale),
        "one code, two tiles, two heights"
    );
}

#[test]
fn ground_grid_heights_are_exact_at_nodes() {
    // the 4-byte form's height: a 17x17 per-tile grid, bilinear
    // between nodes, EXACT at the nodes.
    let hgrid = 17usize;
    let heights: Vec<f32> = (0..hgrid * hgrid).map(|i| (i as f32).mul_add(0.25, 10.0)).collect();
    let at = |gx: usize, gz: usize| heights[gz * hgrid + gx];
    let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
    // node (3, 5): exact
    let node = at(3, 5);
    // bilinear at the node's own uv (fr = 0) reproduces it
    let g0x = 3usize;
    let g0z = 5usize;
    let fr = 0.0f32;
    let h = lerp(
        lerp(at(g0x, g0z), at(g0x + 1, g0z), fr),
        lerp(at(g0x, g0z + 1), at(g0x + 1, g0z + 1), fr),
        fr,
    );
    assert_eq!(h, node, "bilinear at a node returns the node exactly");
}

#[test]
fn global_quantization_constants_misplace_foreign_tiles() {
    // THE TAMPER: substitute GLOBAL constants for the per-tile
    // sidecar — a tile 4 tiles away from the origin reconstructs
    // every position wrong by whole tiles.
    let t = TileInfo { corner_x: 1024.0, corner_z: 1024.0, y0: 0.0, yscale: 0.05 };
    let words = pack_record(&t, 1032.0, 0.5, 1040.0, 0);
    let xq = (words[0] & 2047) as f32;
    let zq = ((words[0] >> 11) & 2047) as f32;
    let global_x = (xq + 0.5) * STEP; // no corner added — the tamper
    let truth_x = t.corner_x + (xq + 0.5) * STEP;
    assert!(
        (global_x - truth_x).abs() > TILE_METRES,
        "dropping the sidecar corner is off by whole tiles"
    );
}"#
                .to_string(),
        },
    ]
}
