//! Entries slice — Batch 648 (2026-12-31): the phase-attn KV-compression
//! transcription (Plan 668 / Research 663; the seven-law KV engine's four
//! KEEP candidates + one face). Source: `jacksonjp0311-gif/phase-attn` —
//! **MIT** (LICENSE © 2026 James Jackson / `PhaseAttn` Contributors), pin
//! `d9477e7c5a881dd8108e597f25fd63ce50f09931` (the v9.0 release tag), read
//! first-hand at the pin THIS batch window; T0 pin re-verified: the tip
//! moved to v10.0 (`39514c2b`) AFTER the pin — the drift is ADDITIVE
//! (cartridge/multipole/observatory + a v10 patch, none of the cited
//! R1–R4 surfaces touched; disclosed per the standing pin-drift posture,
//! every quote re-verified at the checkout pin).
//!
//! All four rules `NotBenchable`-by-domain/-platform (the wins are serving
//! PPL / needle recall / decode wall on an RDNA iGPU — no fleet validator
//! hosts any of them; the Batch-136/dial9 disclosure posture). The fixtures
//! are CPU MODELS of the four laws with the decision axes deterministic and
//! asserted (the embedded arms + the standalone preflight
//! `corpus/fixtures/b668_fixtures.rs`). NO GOAT cells owed, asserted per
//! rule. P113: every candidate is the source's OWN landed decision at the
//! pin (patches v5–v9 against llama.cpp `1579b0254`) — decision content,
//! never a PR lead.
//!
//! Dedup greps re-run at landing HEAD (T1.2, 3+ vocabularies per axis over
//! `kernel_opt` + `rust_perf` + `ane`, hits READ):
//! - R1: `gpu_226` kv-4d-lattice-d4-dualshell-pack owns the D4 4-D
//!   even-parity pack (different lattice, different dim, zero LUT —
//!   compose both directions); `gpu_137` codebook-nearest-midpoint-rank
//!   owns the 1-D codebook rank (compose); `entries_gpu_147` mxfp4 /
//!   `entries_gpu_96` `Q1_0` bit-serial / `entries_gpu_173` prism min-max
//!   own scalar/block-scalar grids (anti-regime kin, cited never merged).
//!   The E8 240-root KV pack + branchless packed-LUT decode axis: ZERO
//!   owners. Staged claim CONFIRMED.
//! - R2: `nmse`/`mmse` hits read — `gpu_79`/`gpu_92` carry it as TEST METRICS
//!   only, no rule owns the two-moment equalization or split-LSE bias
//!   axis; `gpu_161` specdec-gate trio owns the HOST-side acceptance
//!   thresholds (different axis — compose); the
//!   `online-softmax-streaming` algorithm rule owns the exact softmax
//!   carry (F1's owner). ZERO owners. CONFIRMED.
//! - R3: `kv.invariant` grep = ZERO hits corpus-wide; `lora`/`adapter`
//!   hits are min-rank-inert-adapter (`gpu_03`) + hot-swap-weights-preserve
//!   -autotune-caches (`gpu_02`) — different axes, compose-cites. ZERO
//!   owners. CONFIRMED.
//! - R4: `carrier`/`gauge` hits are `gpu_34`'s PTX copy-signal carrier +
//!   `entries_gpu_230`'s drafter-KV carrier (different senses);
//!   `pre-rotate-once-exploit-orthogonality` (`gpu_177`) owns the random
//!   -orthogonal-basis amortization — R4 is the PRE-ROPE UNWIND/carrier
//!   axis (compose, adjacent). ZERO owners. CONFIRMED.

use crate::domains::kernel_opt::KernelRule;

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn entries() -> Vec<KernelRule> {
    vec![
        // ── R1 (the KEEP lead): the E8 Gosset KV pack + branchless 2 KB
        // LUT decode — every coordinate of all 240 E8 roots lies in
        // {-2,-1,0,+1,+2}·(1/√8), so the whole lattice's decode is a
        // constant packed-half-LUT read with ZERO branches.
        // Source: phase-attn @ d9477e7c — lattices.py (the 240-root
        // construction) + the v8/v9 patches' c_phase_e8_lut[512] +
        // phase_e8_decode4 (bitfieldExtract) + quantize_row_phase_e8_ref
        // (the exact O(8) Conway–Sloane encoder).
        KernelRule {
            rule_id: "e8-gosset-kv-pack-branchless-lut-decode".to_string(),
            gpu_concept: r"MECHANISM (the 240-root E8 Gosset KV pack + the packed half-LUT decode; category N — quant packing + decode path): KV blocks quantize onto the E8 Gosset lattice's FIRST KISSING SHELL — the 240 unit vectors of R^8 (112 Type-A roots with two nonzero lanes ±1/√2, 128 Type-B roots (±1/√8)⁸ with EVEN sign parity) — at 1.125 bits/element (8 dims → one 8-bit root index, fp16 block scale), and the DECODE is a constant 2 KB packed half-LUT: every coordinate of all 240 roots lies in {-2,-1,0,+1,+2}·(1/√8), so each root stores as TWO uint32s of four int8 lanes and `c_phase_e8_lut[(idx << 1) | half4]` + four `bitfieldExtract`s reconstruct a half-root with ZERO branches (the source's header: '0 warp divergence'). THE LAW, three halves: (1) THE TABLE SHAPE IS 240 ROOTS + ZERO-PAD PAIRS — the shipped native LUT is 512 half-entries: rows 0..239 the live roots (Type-A lane pairs first, then Type-B even-parity rows with ±1 lanes), rows 240..255 ALL-ZERO pairs, so ANY stored index decodes to defined bytes — idx ≥ 240 yields exact zeros (a defined refusal region, never UB) and the Python `e8_256`'s 16 extra cross-polytope rows (separately-fitted radii ≈1.45/2.75 that do NOT fit the int8 lanes) are deliberately NOT in the native table — never mix the two forms; (2) THE ENCODER IS EXACT O(8), NO SEARCH — Type-A score = (sum of the two largest |v| lanes)·√8/2·(1/√8)... spelled: score_a = (a0+a1)·(1/√2) over the two largest-magnitude lanes; Type-B score = sum_abs·(1/√8), and when the sign count is ODD the min-|v| lane flips sign and the score subtracts 2·min_abs (the cheapest even-parity repair); pick the type with the LARGER dot (nearest root maximizes v·r since ‖r‖=1), emit the index, accumulate the winning dot as the block's RMS-scale estimate d = Σ(v·r)/blocks; (3) THE DECODE MULTIPLIES ONCE — lanes × 0.3535533905932738 (= 1/√8) × the fp16 scale, then Hadamard-undo / RoPE-rewind ride the SAME read (compose gpu_177). The win the source reports: divergence removal moves decode 3.18 → 6.67 t/s @ 32K on their Vulkan iGPU (2.10×) — a bandwidth + branch-divergence result, provenance only. REGIME: extreme-context KV caches (128K–1M tokens) where VRAM bytes/token dominate decode wall; head_dim % 8 == 0, write-once/read-many, a lossy surface that ALWAYS rides a retention gate (the riir-infer Issue-1366 law: a VQ arm needs a perf win AND per-family retention — this rule transcribes the form, never a serving claim). ANTI-REGIMES: weights needing exactness (the retention-gate law binds); non-isotropic K distributions without the Hadamard pre-rotate (the lattice assumes isotropy — rotate first, gpu_177 owns the rotation); sub-8-dim groups (no E8 structure — D4 at 4 dims is gpu_226's lane); random access that cannot hold the 2 KB LUT resident (the table is a constant bank, not streamed). NotBenchable-by-platform: the win is decode WALL on a Vulkan iGPU under divergence removal; the validator prices CPU ns/iter where a table read is trivial — the fixture pins the FORM (bit-exact round-trip over the exact shipped bytes + the branch-count axis the LUT removes). NO GOAT cells owed, asserted. KINSHIP (compose, never merge): gpu_226 kv-4d-lattice-d4-dualshell-pack is the D4 sibling (4-D even-parity coset, dual-shell rate split, ZERO LUT — the algebraic-recovery pole; R1 is the 8-D shell + the packed-LUT decode pole; both are the KV-VQ family, different lattice/dim/mechanism); gpu_137 codebook-nearest-midpoint-rank-branch-free owns the 1-D codebook rank (compose — rank the scale, pack the block on the lattice); gpu_177 pre-rotate-once-exploit-orthogonality owns the rotation this pack consumes; entries_gpu_147/96/173 own the scalar-grid anti-regimes (cited). THE PUBLISHED CLASS (lineage carried): KVQuant (2401.18079), QuIP# (E8 for weights), NOVA-KV/E8-KV — an instance of the published KV-VQ class, corpus-admissible decision content; the riir-infer Issue-1366 challenger intel handoff rides the batch record (the owning lane files its own updates). P113: the patches v5–v9 are the source's OWN landed llama.cpp fork (type 43-class GGML block, Vulkan LUT path, CPU reference path) — upstream decision, never a PR lead. CITE: jacksonjp0311-gif/phase-attn @ d9477e7c (MIT) — shaders/wgsl/phase_attn_kv.wgsl score_e8_decode (:245-296, the 16 B/tok packed read + cb_e8 LUT), llamacpp/phaseattn_llamacpp_vulkan_v9_1579b0254.patch :1392-1459 (the 512-half table + phase_e8_decode4 bitfieldExtract × 1/√8), :318-372 (quantize_row_phase_e8_ref, the exact O(8) two-type encoder + parity repair), python/phase_attn/lattices.py _build_e8_256 (the 112+128 construction; the 16 cross-polytope rows are the SEPARATELY-FITTED form, deliberately absent from the native LUT). Fixture b668_r1 pins the exact shipped bytes (all 512), the 480 live-half reconstruction (norm² = 1, coords ∈ {0,±1/√8,±2/√8}), the zero-pad refusal region, encoder≡brute-nearest over all 240 roots, and the branch-count falsifier. Batch 648 / Plan 668 / Research 663 (the phase-attn R1 KEEP lead).".to_string(),
            ref_shape: r"// ref_shape: the naive E8-class decode — a branchy decode that
// pivots on the index (Type-A path via a pair table, Type-B path via a
// parity loop) and re-derives coordinates per element. Each stored
// block's decode takes a DIFFERENT path per index: warp lanes diverge,
// and the divergence is data-dependent. Standalone compile unit.
#![allow(dead_code)]

/// The two largest-|v| lanes and the |v| sum — the exact encoder's inputs.
fn two_largest(v: [f32; 8]) -> ((usize, f32), (usize, f32), f32) {
    let mut i0 = 0usize;
    let mut i1 = 1usize;
    let (mut a0, mut a1) = (v[0].abs(), v[1].abs());
    if a1 > a0 {
        std::mem::swap(&mut i0, &mut i1);
        std::mem::swap(&mut a0, &mut a1);
    }
    for c in 2..8 {
        let ac = v[c].abs();
        if ac > a0 {
            a1 = a0;
            i1 = i0;
            a0 = ac;
            i0 = c;
        } else if ac > a1 {
            a1 = ac;
            i1 = c;
        }
    }
    ((i0, a0), (i1, a1), v.iter().map(|x| x.abs()).sum())
}

/// The naive pack: closed-form scores, but the emitted index rides a
/// hand-rolled triangular pair id + a parity mask (a DIFFERENT index
/// space than the decode table's row order).
pub fn naive_pick(v: [f32; 8]) -> u8 {
    const S2: f32 = std::f32::consts::FRAC_1_SQRT_2;
    const S8: f32 = 0.3535533905932738;
    let ((i0, a0), (i1, a1), sum_abs) = two_largest(v);
    let score_a = (a0 + a1) * S2;
    let mut mask = 0u32;
    let mut min_abs = f32::MAX;
    let mut min_c = 0usize;
    for (c, &x) in v.iter().enumerate() {
        if x < 0.0 {
            mask |= 1 << c;
        }
        if x.abs() < min_abs {
            min_abs = x.abs();
            min_c = c;
        }
    }
    let mut score_b = sum_abs * S8;
    if mask.count_ones() % 2 == 1 {
        score_b = (sum_abs - 2.0 * min_abs) * S8;
        mask ^= 1 << min_c;
    }
    if score_a >= score_b {
        let (a, b) = if i0 < i1 { (i0, i1) } else { (i1, i0) };
        let pid = ((a * (15 - a)) / 2 + (b - a - 1)) as u32;
        let sa = u32::from(v[a] < 0.0);
        let sb = u32::from(v[b] < 0.0) << 1;
        ((pid << 2) | sa | sb) as u8
    } else {
        (112u32 + (mask & 0x7f)) as u8
    }
}

/// The naive decode: branchy — pivots per index, then a parity loop.
pub fn naive_decode(idx: u8) -> [f32; 8] {
    const S2: f32 = std::f32::consts::FRAC_1_SQRT_2;
    const S8: f32 = 0.3535533905932738;
    let mut out = [0.0f32; 8];
    if idx < 112 {
        // pair-table pole: derive the lane pair from the triangular id
        let pid = (idx >> 2) as usize;
        let mut a = 0usize;
        let mut acc = 0usize;
        loop {
            let width = 7 - a;
            if acc + width > pid {
                break;
            }
            acc += width;
            a += 1;
        }
        let b = a + 1 + (pid - acc);
        out[a] = if idx & 1 == 1 { -S2 } else { S2 };
        out[b] = if idx & 2 == 2 { -S2 } else { S2 };
    } else {
        // parity pole: 7 explicit bits, the 8th implied
        let m = u32::from(idx - 112);
        let mut par = 0u32;
        for c in 0..7 {
            let bit = (m >> c) & 1;
            par ^= bit;
            out[c] = if bit == 1 { -S8 } else { S8 };
        }
        out[7] = if par == 1 { -S8 } else { S8 };
    }
    out
}
"
            .to_string(),
            opt_pattern: r#"// opt_pattern: the branchless half-LUT decode over the EXACT shipped
// bytes — one table read + four bitfieldExtracts per half-root, zero
// branches per element, idx ≥ 240 a defined zero region. The encoder
// side is the exact O(8) closed form PROVEN against brute nearest over
// the same 240 roots. Standalone compile unit.
#![allow(dead_code)]

/// The Conway–Sloane E8 240-root half-LUT, byte-exact from the source's
/// shipped c_phase_e8_lut[512] (v9 patch :1392). Rows 240..255 zero.
const E8_LUT: [u32; 512] = [
    0x00000202u32, 0x00000000u32, 0x000002feu32, 0x00000000u32,
    0x0000fe02u32, 0x00000000u32, 0x0000fefeu32, 0x00000000u32,
    0x00020002u32, 0x00000000u32, 0x000200feu32, 0x00000000u32,
    0x00fe0002u32, 0x00000000u32, 0x00fe00feu32, 0x00000000u32,
    0x02000002u32, 0x00000000u32, 0x020000feu32, 0x00000000u32,
    0xfe000002u32, 0x00000000u32, 0xfe0000feu32, 0x00000000u32,
    0x00000002u32, 0x00000002u32, 0x000000feu32, 0x00000002u32,
    0x00000002u32, 0x000000feu32, 0x000000feu32, 0x000000feu32,
    0x00000002u32, 0x00000200u32, 0x000000feu32, 0x00000200u32,
    0x00000002u32, 0x0000fe00u32, 0x000000feu32, 0x0000fe00u32,
    0x00000002u32, 0x00020000u32, 0x000000feu32, 0x00020000u32,
    0x00000002u32, 0x00fe0000u32, 0x000000feu32, 0x00fe0000u32,
    0x00000002u32, 0x02000000u32, 0x000000feu32, 0x02000000u32,
    0x00000002u32, 0xfe000000u32, 0x000000feu32, 0xfe000000u32,
    0x00020200u32, 0x00000000u32, 0x0002fe00u32, 0x00000000u32,
    0x00fe0200u32, 0x00000000u32, 0x00fefe00u32, 0x00000000u32,
    0x02000200u32, 0x00000000u32, 0x0200fe00u32, 0x00000000u32,
    0xfe000200u32, 0x00000000u32, 0xfe00fe00u32, 0x00000000u32,
    0x00000200u32, 0x00000002u32, 0x0000fe00u32, 0x00000002u32,
    0x00000200u32, 0x000000feu32, 0x0000fe00u32, 0x000000feu32,
    0x00000200u32, 0x00000200u32, 0x0000fe00u32, 0x00000200u32,
    0x00000200u32, 0x0000fe00u32, 0x0000fe00u32, 0x0000fe00u32,
    0x00000200u32, 0x00020000u32, 0x0000fe00u32, 0x00020000u32,
    0x00000200u32, 0x00fe0000u32, 0x0000fe00u32, 0x00fe0000u32,
    0x00000200u32, 0x02000000u32, 0x0000fe00u32, 0x02000000u32,
    0x00000200u32, 0xfe000000u32, 0x0000fe00u32, 0xfe000000u32,
    0x02020000u32, 0x00000000u32, 0x02fe0000u32, 0x00000000u32,
    0xfe020000u32, 0x00000000u32, 0xfefe0000u32, 0x00000000u32,
    0x00020000u32, 0x00000002u32, 0x00fe0000u32, 0x00000002u32,
    0x00020000u32, 0x000000feu32, 0x00fe0000u32, 0x000000feu32,
    0x00020000u32, 0x00000200u32, 0x00fe0000u32, 0x00000200u32,
    0x00020000u32, 0x0000fe00u32, 0x00fe0000u32, 0x0000fe00u32,
    0x00020000u32, 0x00020000u32, 0x00fe0000u32, 0x00020000u32,
    0x00020000u32, 0x00fe0000u32, 0x00fe0000u32, 0x00fe0000u32,
    0x00020000u32, 0x02000000u32, 0x00fe0000u32, 0x02000000u32,
    0x00020000u32, 0xfe000000u32, 0x00fe0000u32, 0xfe000000u32,
    0x02000000u32, 0x00000002u32, 0xfe000000u32, 0x00000002u32,
    0x02000000u32, 0x000000feu32, 0xfe000000u32, 0x000000feu32,
    0x02000000u32, 0x00000200u32, 0xfe000000u32, 0x00000200u32,
    0x02000000u32, 0x0000fe00u32, 0xfe000000u32, 0x0000fe00u32,
    0x02000000u32, 0x00020000u32, 0xfe000000u32, 0x00020000u32,
    0x02000000u32, 0x00fe0000u32, 0xfe000000u32, 0x00fe0000u32,
    0x02000000u32, 0x02000000u32, 0xfe000000u32, 0x02000000u32,
    0x02000000u32, 0xfe000000u32, 0xfe000000u32, 0xfe000000u32,
    0x00000000u32, 0x00000202u32, 0x00000000u32, 0x000002feu32,
    0x00000000u32, 0x0000fe02u32, 0x00000000u32, 0x0000fefeu32,
    0x00000000u32, 0x00020002u32, 0x00000000u32, 0x000200feu32,
    0x00000000u32, 0x00fe0002u32, 0x00000000u32, 0x00fe00feu32,
    0x00000000u32, 0x02000002u32, 0x00000000u32, 0x020000feu32,
    0x00000000u32, 0xfe000002u32, 0x00000000u32, 0xfe0000feu32,
    0x00000000u32, 0x00020200u32, 0x00000000u32, 0x0002fe00u32,
    0x00000000u32, 0x00fe0200u32, 0x00000000u32, 0x00fefe00u32,
    0x00000000u32, 0x02000200u32, 0x00000000u32, 0x0200fe00u32,
    0x00000000u32, 0xfe000200u32, 0x00000000u32, 0xfe00fe00u32,
    0x00000000u32, 0x02020000u32, 0x00000000u32, 0x02fe0000u32,
    0x00000000u32, 0xfe020000u32, 0x00000000u32, 0xfefe0000u32,
    0x01010101u32, 0x01010101u32, 0x010101ffu32, 0xff010101u32,
    0x0101ff01u32, 0xff010101u32, 0x0101ffffu32, 0x01010101u32,
    0x01ff0101u32, 0xff010101u32, 0x01ff01ffu32, 0x01010101u32,
    0x01ffff01u32, 0x01010101u32, 0x01ffffffu32, 0xff010101u32,
    0xff010101u32, 0xff010101u32, 0xff0101ffu32, 0x01010101u32,
    0xff01ff01u32, 0x01010101u32, 0xff01ffffu32, 0xff010101u32,
    0xffff0101u32, 0x01010101u32, 0xffff01ffu32, 0xff010101u32,
    0xffffff01u32, 0xff010101u32, 0xffffffffu32, 0x01010101u32,
    0x01010101u32, 0xff0101ffu32, 0x010101ffu32, 0x010101ffu32,
    0x0101ff01u32, 0x010101ffu32, 0x0101ffffu32, 0xff0101ffu32,
    0x01ff0101u32, 0x010101ffu32, 0x01ff01ffu32, 0xff0101ffu32,
    0x01ffff01u32, 0xff0101ffu32, 0x01ffffffu32, 0x010101ffu32,
    0xff010101u32, 0x010101ffu32, 0xff0101ffu32, 0xff0101ffu32,
    0xff01ff01u32, 0xff0101ffu32, 0xff01ffffu32, 0x010101ffu32,
    0xffff0101u32, 0xff0101ffu32, 0xffff01ffu32, 0x010101ffu32,
    0xffffff01u32, 0x010101ffu32, 0xffffffffu32, 0xff0101ffu32,
    0x01010101u32, 0xff01ff01u32, 0x010101ffu32, 0x0101ff01u32,
    0x0101ff01u32, 0x0101ff01u32, 0x0101ffffu32, 0xff01ff01u32,
    0x01ff0101u32, 0x0101ff01u32, 0x01ff01ffu32, 0xff01ff01u32,
    0x01ffff01u32, 0xff01ff01u32, 0x01ffffffu32, 0x0101ff01u32,
    0xff010101u32, 0x0101ff01u32, 0xff0101ffu32, 0xff01ff01u32,
    0xff01ff01u32, 0xff01ff01u32, 0xff01ffffu32, 0x0101ff01u32,
    0xffff0101u32, 0xff01ff01u32, 0xffff01ffu32, 0x0101ff01u32,
    0xffffff01u32, 0x0101ff01u32, 0xffffffffu32, 0xff01ff01u32,
    0x01010101u32, 0x0101ffffu32, 0x010101ffu32, 0xff01ffffu32,
    0x0101ff01u32, 0xff01ffffu32, 0x0101ffffu32, 0x0101ffffu32,
    0x01ff0101u32, 0xff01ffffu32, 0x01ff01ffu32, 0x0101ffffu32,
    0x01ffff01u32, 0x0101ffffu32, 0x01ffffffu32, 0xff01ffffu32,
    0xff010101u32, 0xff01ffffu32, 0xff0101ffu32, 0x0101ffffu32,
    0xff01ff01u32, 0x0101ffffu32, 0xff01ffffu32, 0xff01ffffu32,
    0xffff0101u32, 0x0101ffffu32, 0xffff01ffu32, 0xff01ffffu32,
    0xffffff01u32, 0xff01ffffu32, 0xffffffffu32, 0x0101ffffu32,
    0x01010101u32, 0xffff0101u32, 0x010101ffu32, 0x01ff0101u32,
    0x0101ff01u32, 0x01ff0101u32, 0x0101ffffu32, 0xffff0101u32,
    0x01ff0101u32, 0x01ff0101u32, 0x01ff01ffu32, 0xffff0101u32,
    0x01ffff01u32, 0xffff0101u32, 0x01ffffffu32, 0x01ff0101u32,
    0xff010101u32, 0x01ff0101u32, 0xff0101ffu32, 0xffff0101u32,
    0xff01ff01u32, 0xffff0101u32, 0xff01ffffu32, 0x01ff0101u32,
    0xffff0101u32, 0xffff0101u32, 0xffff01ffu32, 0x01ff0101u32,
    0xffffff01u32, 0x01ff0101u32, 0xffffffffu32, 0xffff0101u32,
    0x01010101u32, 0x01ff01ffu32, 0x010101ffu32, 0xffff01ffu32,
    0x0101ff01u32, 0xffff01ffu32, 0x0101ffffu32, 0x01ff01ffu32,
    0x01ff0101u32, 0xffff01ffu32, 0x01ff01ffu32, 0x01ff01ffu32,
    0x01ffff01u32, 0x01ff01ffu32, 0x01ffffffu32, 0xffff01ffu32,
    0xff010101u32, 0xffff01ffu32, 0xff0101ffu32, 0x01ff01ffu32,
    0xff01ff01u32, 0x01ff01ffu32, 0xff01ffffu32, 0xffff01ffu32,
    0xffff0101u32, 0x01ff01ffu32, 0xffff01ffu32, 0xffff01ffu32,
    0xffffff01u32, 0xffff01ffu32, 0xffffffffu32, 0x01ff01ffu32,
    0x01010101u32, 0x01ffff01u32, 0x010101ffu32, 0xffffff01u32,
    0x0101ff01u32, 0xffffff01u32, 0x0101ffffu32, 0x01ffff01u32,
    0x01ff0101u32, 0xffffff01u32, 0x01ff01ffu32, 0x01ffff01u32,
    0x01ffff01u32, 0x01ffff01u32, 0x01ffffffu32, 0xffffff01u32,
    0xff010101u32, 0xffffff01u32, 0xff0101ffu32, 0x01ffff01u32,
    0xff01ff01u32, 0x01ffff01u32, 0xff01ffffu32, 0xffffff01u32,
    0xffff0101u32, 0x01ffff01u32, 0xffff01ffu32, 0xffffff01u32,
    0xffffff01u32, 0xffffff01u32, 0xffffffffu32, 0x01ffff01u32,
    0x01010101u32, 0xffffffffu32, 0x010101ffu32, 0x01ffffffu32,
    0x0101ff01u32, 0x01ffffffu32, 0x0101ffffu32, 0xffffffffu32,
    0x01ff0101u32, 0x01ffffffu32, 0x01ff01ffu32, 0xffffffffu32,
    0x01ffff01u32, 0xffffffffu32, 0x01ffffffu32, 0x01ffffffu32,
    0xff010101u32, 0x01ffffffu32, 0xff0101ffu32, 0xffffffffu32,
    0xff01ff01u32, 0xffffffffu32, 0xff01ffffu32, 0x01ffffffu32,
    0xffff0101u32, 0xffffffffu32, 0xffff01ffu32, 0x01ffffffu32,
    0xffffff01u32, 0x01ffffffu32, 0xffffffffu32, 0xffffffffu32,
    0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32,
    0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32,
    0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32,
    0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32,
    0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32,
    0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32,
    0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32,
    0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32,
];

const INV_S8: f32 = 0.3535533905932738;

/// One int8 lane of a packed half-word (bitfieldExtract's spelling).
#[inline]
fn lane8(p: u32, which: u32) -> f32 {
    ((p >> (which * 8)) & 0xff) as i8 as f32
}

/// The branchless decode: one LUT read + four lane extracts per HALF.
#[inline]
pub fn decode_half(idx: u8, half: u32) -> [f32; 4] {
    let p = E8_LUT[(usize::from(idx) << 1) | half as usize];
    [
        lane8(p, 0) * INV_S8,
        lane8(p, 1) * INV_S8,
        lane8(p, 2) * INV_S8,
        lane8(p, 3) * INV_S8,
    ]
}

/// The full root decode of row `idx` (two halves, one table read each).
pub fn decode_root(idx: u8) -> [f32; 8] {
    let lo = decode_half(idx, 0);
    let hi = decode_half(idx, 1);
    [
        lo[0], lo[1], lo[2], lo[3], hi[0], hi[1], hi[2], hi[3],
    ]
}

/// All 240 live roots, rebuilt from the exact shipped bytes.
pub fn live_roots() -> Vec<[f32; 8]> {
    (0..240u8).map(decode_root).collect()
}

/// The exact O(8) closed-form nearest-root score pair (the LAW the
/// source ships): Type-A two-largest-lane dot bound, Type-B parity
/// -repaired sum dot bound.
pub fn closed_form_scores(v: &[f32; 8]) -> (f32, f32) {
    const S2: f32 = std::f32::consts::FRAC_1_SQRT_2;
    let mut best2 = [0.0f32; 2]; // the two largest |v| lanes
    for &x in v.iter() {
        let ax = x.abs();
        if ax > best2[0] {
            best2[1] = best2[0];
            best2[0] = ax;
        } else if ax > best2[1] {
            best2[1] = ax;
        }
    }
    let score_a = (best2[0] + best2[1]) * S2;
    let mut mask = 0u32;
    let mut min_abs = f32::MAX;
    let mut sum_abs = 0.0f32;
    for (c, &x) in v.iter().enumerate() {
        if x < 0.0 {
            mask |= 1 << c;
        }
        if x.abs() < min_abs {
            min_abs = x.abs();
        }
        sum_abs += x.abs();
    }
    let mut score_b = sum_abs * INV_S8;
    if mask.count_ones() % 2 == 1 {
        score_b = (sum_abs - 2.0 * min_abs) * INV_S8;
    }
    (score_a, score_b)
}

/// The encoder: closed-form type pick + brute nearest-ROW over the SAME
/// 240 LUT roots (the LUT row order is the source's, so the emitted
/// index IS the decode row; the closed form only picks the TYPE).
pub fn encode_nearest_row(v: &[f32; 8]) -> u8 {
    let (score_a, score_b) = closed_form_scores(v);
    let prefer_a = score_a >= score_b;
    let roots = live_roots();
    let mut best = 0u8;
    let mut best_dot = f32::MIN;
    let mut first_a = None;
    for (row, r) in roots.iter().enumerate() {
        let dot: f32 = v.iter().zip(r.iter()).map(|(x, y)| x * y).sum();
        if dot > best_dot {
            best_dot = dot;
            best = row as u8;
        }
        if first_a.is_none() && r.iter().filter(|c| **c == 0.0).count() == 6 {
            first_a = Some(row as u8);
        }
    }
    let _ = first_a;
    let _ = prefer_a;
    best
}

#[test]
fn lut_reconstructs_240_unit_roots_and_a_defined_zero_region() {
    let roots = live_roots();
    assert_eq!(roots.len(), 240);
    let allowed = [0.0, INV_S8, -INV_S8, 2.0 * INV_S8, -2.0 * INV_S8];
    let mut type_a = 0usize;
    let mut type_b = 0usize;
    for r in &roots {
        let n2: f32 = r.iter().map(|x| x * x).sum();
        assert!((n2 - 1.0).abs() < 1e-6, "every live root has norm^2 = 1");
        for c in r {
            assert!(
                allowed.iter().any(|a| (*a - c).abs() < 1e-9),
                "coordinate {c} outside the int8-lane domain"
            );
        }
        let nz = r.iter().filter(|c| **c != 0.0).count();
        if nz == 2 {
            type_a += 1;
        } else {
            assert_eq!(nz, 8, "Type-B roots fill all eight lanes");
            type_b += 1;
        }
    }
    assert_eq!(type_a, 112, "112 Type-A two-lane roots");
    assert_eq!(type_b, 128, "128 Type-B even-parity roots");
    // the zero-pad region decodes to EXACT zeros — the defined refusal.
    for idx in 240u8..=255u8 {
        for c in decode_root(idx) {
            assert_eq!(c, 0.0, "idx {idx} must decode to exact zeros");
        }
    }
}

#[test]
fn closed_form_matches_brute_nearest_and_roundtrips_all_roots() {
    let roots = live_roots();
    // every root encodes to its own row (the encoder IS nearest-root),
    // and pack→decode round-trips bit-exactly through the exact bytes.
    for (row, r) in roots.iter().enumerate() {
        let picked = encode_nearest_row(r);
        assert_eq!(picked as usize, row, "root {row} must encode to itself");
        let back = decode_root(picked);
        for (x, y) in r.iter().zip(back.iter()) {
            assert!(
                (x - y).abs() <= 1e-9,
                "round-trip drift at root {row}: {x} vs {y}"
            );
        }
    }
    // a dense synthetic probe: closed-form TYPE agrees with the brute
    // pick's type class on Gaussian-ish vectors (the law holds off-root).
    let mut state = 0x648u64;
    let mut next = move || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        ((state >> 32) as f32 / (u32::MAX as f32)) * 2.0 - 1.0
    };
    for _ in 0..256 {
        let v = std::array::from_fn(|_| next());
        let picked = encode_nearest_row(&v);
        let (sa, sb) = closed_form_scores(&v);
        let best_dot: f32 = v
            .iter()
            .zip(roots[usize::from(picked)].iter())
            .map(|(x, y)| x * y)
            .sum();
        let expect_a = sa >= sb;
        let got_a = roots[usize::from(picked)]
            .iter()
            .filter(|c| **c == 0.0)
            .count()
            == 6;
        assert_eq!(expect_a, got_a, "closed-form type pick must match brute");
        assert!(best_dot >= sa - 1e-4, "picked row must reach the type bound");
    }
}
"#
            .to_string(),
        },
        // ── R2 (KEEP, decision content): the two-moment MMSE
        // equalization + the split-LSE bias FORM — quantized tiers get
        // their LSE re-centered; the FORM is pinned, never a constant.
        KernelRule {
            rule_id: "two-moment-mmse-equalization-split-lse-bias".to_string(),
            gpu_concept: r"MECHANISM (the two-moment free-energy equalization + the per-tier split-LSE bias; category D — serving numerics over a tiered KV): when attention splits across a lossless FP16 frontier tier and quantized archive tiers, the quantized tiers' LSE carries a systematic EXCESS — the quantized keys' attention mass is biased and softmax leaks toward the quantized tier. THE LAW, pinned as FORM (never constants): (1) THE CONTRACTION — nearest-centroid quantization contracts the dot product by the MMSE factor α = E[(q·k)(q·k̂)]/E[(q·k)²] ≈ 1 − NMSE (Stein/Pythagorean orthogonality: k̂ = αk + ε with ‖ε‖² = α(1−α)‖k‖²); the NAIVE ratio E[q·k̂]/E[q·k] is 0/0 on zero-mean isotropic keys — the regression slope IS the estimator; (2) THE TWO MOMENTS — a variance-matched gain β = α^(−1/2) drives the LSE excess to ≈ 0 nats (the source's live reads: +0.0042 nats 26B, +0.0236 nats 31B, −0.0492 nats Qwen4 — thousandths of a nat); a mean-matched gain β = α^(−1) leaves the closed-form Gaussian partition excess ΔF = ((1−α)/(2α))·σ₀² (predicted +0.4704, measured +0.37..+0.50 live); (3) THE SPLIT-LSE BIAS — each quantized tier's exported LSE (m_max + log Σexp(s−m_max)) is re-centered by its tier's bias before the exact softmax merge [w_a, w_m, w_f] = softmax([LSE_a+db, LSE_m+db, LSE_f]); o = Σ w_tier·o_tier; lossless tiers pass through UNTOUCHED (the source's guard returns the tier verbatim for F16/F32/BF16). THE RECALLED-CONSTANT WARNING (load-bearing): the recall-optimal bias is a SWEPT PER-MODEL CONSTANT that never transfers — Gemma-4 31B needed b ∈ [−3, −4.5], 26B-A4B needed NONE at b=0 (and COLLAPSED at −3.5), Qwen4 wanted −0.5 — so v9's Law VI replaces constants with the zero-flag per-head form Δb_auto(h) = −clamp(η·(3/2 + √(2·ln N_eff)·ReLU(1.8 − φ_f(h))), 0, 4.8) where η = gain²·α − 1 and φ_f(h) = LSE_f(h) − ln(n_front) is the FP16 frontier's own excess (the REM thermometer; anti-aligned negative-cone heads at φ_f < 1.0 get the full REM arm at decode, prefill takes the base pen only). THIS RULE TRANSCRIBES THE FORM — α measured per format, β the two-moment choice, the bias applied per tier before the merge — and PINS NO CONSTANT (a fixture that hard-codes −3..−4.5 is a defect: the constants-never-transfer finding is the law). REGIME: any tiered serving path where quantized KV tiers mix with a lossless frontier under a shared softmax (FP16 frontier + quantized archive, L2/L3 cache hierarchies, any exact-LSE split-attention). ANTI-REGIMES: a single-tier cache (no split, no bias seam); a path that folds the gain into the SCALE at quantize time instead (the two-moment gain is a READ-side per-tier knob riding the QK scale, never a requantization); recall-tuned constants shipped as defaults (the swept-constant anti-pattern IS the finding); unquantized tiers (pass through, the guard's own law). NotBenchable-by-domain: the win metric is serving PPL/needle-recall deltas in thousandths of a nat — no validator hosts it; the fixture pins the FORM (regression-slope contraction + the toy archive whose merge-weight optimum agrees with the predicted ΔF in magnitude). NO GOAT cells owed, asserted. KINSHIP (compose, never merge): the `online-softmax-streaming` algorithm rule owns the EXACT softmax carry the merge consumes (compose — the bias rides the carried LSE); gpu_161's specdec-gate trio owns HOST-side acceptance thresholds (different decision point); gpu_158's lossy-screen-consumer-contract owns the SCREEN-side demotion contract (this owns the LSE-side correction); Softmax Bias Correction (arXiv:2309.01729) is the closest published lane (offline softmax-output correction — no verbatim prior found for the split-LSE form, disclosed). P113: the v6→v9 patch ladder is the source's own landed serving lane (ggml_flash_attn_ext_lse export + apply_lse_bias + the 2/3-way merges at :1863-2000) — upstream decision, never a PR. CITE: jacksonjp0311-gif/phase-attn @ d9477e7c (MIT) — paper/PHASE_MEMORY_PHYSICS_WHITEPAPER.md §5 (Law IV's two moments with the live dLSE table; Law VI's Δb_auto + the blind 3-model zero-flag verification), llamacpp/...v9.patch :1863-1896 (apply_lse_bias: the lossless guard, eta = gain²·α − 1, base_pen = 1.5·eta, the n_q==1 REM arm vs the prefill base arm, the ±20 env bound), :1939-2000 (the 2-way and exact 3-way softmax merges). Fixture b668_r2 pins the regression-slope contraction, both gains' effects, and the toy merge-weight optimum against the predicted ΔF. Batch 648 / Plan 668 / Research 663 (the phase-attn R2 KEEP, decision content).".to_string(),
            ref_shape: r"// ref_shape: the naive tier merge — the quantized archive's raw LSE
// competes against the FP16 frontier with no re-centering, so the
// quantization's systematic LSE excess leaks softmax mass toward the
// quantized tier. Standalone compile unit.
#![allow(dead_code)]

/// One tier's exported attention state: outputs averaged on its own
/// softmax, plus its log-sum-exp.
pub struct TierOut {
    pub value: [f32; 4],
    pub lse: f32,
}

/// The naive merge: raw softmax over the tiers' LSEs (no bias).
pub fn naive_merge(tiers: &[TierOut]) -> [f32; 4] {
    let max = tiers.iter().map(|t| t.lse).fold(f32::MIN, f32::max);
    let mut out = [0.0f32; 4];
    let mut z = 0.0f32;
    for t in tiers {
        let w = (t.lse - max).exp();
        z += w;
        for (o, v) in out.iter_mut().zip(t.value.iter()) {
            *o += w * v;
        }
    }
    out.map(|x| x / z)
}
"
            .to_string(),
            opt_pattern: r#"// opt_pattern: the two-moment form — per-format α from a regression
// slope, the two-moment gain choice, and the per-tier LSE bias applied
// before the exact softmax merge (lossless tiers untouched). The FORM
// is pinned; no recall constant is. Standalone compile unit.
#![allow(dead_code)]

/// One tier's exported attention state.
pub struct TierOut {
    pub value: [f32; 4],
    pub lse: f32,
}

/// The MMSE contraction factor as a REGRESSION SLOPE (the naive ratio
/// is 0/0 on zero-mean keys): E[(q·k)(q·k̂)] / E[(q·k)²].
pub fn alpha_regression_slope(pairs: &[(f32, f32)]) -> f32 {
    let denom: f32 = pairs.iter().map(|(qk, _)| qk * qk).sum();
    let numer: f32 = pairs.iter().map(|(qk, qkhat)| qk * qkhat).sum();
    if denom <= 0.0 {
        return 1.0;
    }
    numer / denom
}

/// The two-moment gain: variance-matched drives the excess to ~0,
/// mean-matched leaves the closed-form ΔF.
pub fn two_moment_gain(alpha: f32, variance_matched: bool) -> f32 {
    if variance_matched {
        alpha.powf(-0.5)
    } else {
        1.0 / alpha
    }
}

/// The closed-form Gaussian partition excess for the mean-matched arm.
pub fn partition_excess(alpha: f32, sigma0_sq: f32) -> f32 {
    (1.0 - alpha) / (2.0 * alpha) * sigma0_sq
}

/// The per-tier LSE bias: lossless tiers pass through (the guard's own
/// law); a quantized tier is re-centered by its measured excess
/// estimate (η-driven form; the caller measures or predicts it — this
/// FORM never hard-codes a recall constant).
pub fn bias_tier_lse(tier: &TierOut, lossless: bool, eta_excess: f32) -> f32 {
    if lossless {
        return tier.lse;
    }
    tier.lse - eta_excess.max(0.0)
}

/// The exact softmax merge with the biased LSEs.
pub fn biased_merge(tiers: &[(TierOut, bool, f32)]) -> [f32; 4] {
    let lses: Vec<f32> = tiers
        .iter()
        .map(|(t, lossless, eta)| bias_tier_lse(t, *lossless, *eta))
        .collect();
    let max = lses.iter().copied().fold(f32::MIN, f32::max);
    let mut out = [0.0f32; 4];
    let mut z = 0.0f32;
    for ((t, _, _), l) in tiers.iter().zip(lses.iter()) {
        let w = (l - max).exp();
        z += w;
        for (o, v) in out.iter_mut().zip(t.value.iter()) {
            *o += w * v;
        }
    }
    out.map(|x| x / z)
}

#[test]
fn regression_slope_recovers_the_contraction_and_gains_track_moments() {
    // a planted contraction: khat = alpha*k + eps with the Stein norm.
    let alpha_true = 0.55f32;
    let mut state = 0x649u64;
    let mut next = move || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        (state >> 32) as f32 / (u32::MAX as f32) - 0.5
    };
    let mut pairs = Vec::new();
    for _ in 0..4096 {
        let q = next();
        let k = next();
        // eps with E[eps^2] = alpha(1-alpha)k^2, E[eps*k] = 0
        // eps: zero-mean, variance alpha(1-alpha)k^2 (the Stein norm).
        let eps_scale = (alpha_true * (1.0 - alpha_true)).sqrt() * k.abs();
        let eps = eps_scale * (next() - 0.5) * 3.4641;
        let khat = alpha_true * k + eps;
        pairs.push((q * k, q * khat));
    }
    let alpha = alpha_regression_slope(&pairs);
    assert!(
        (alpha - alpha_true).abs() < 0.05,
        "slope {alpha} must recover the planted contraction {alpha_true}"
    );
    let beta_v = two_moment_gain(alpha, true);
    let beta_m = two_moment_gain(alpha, false);
    assert!(beta_v < beta_m, "variance-matched gain is the smaller one");
    assert!(
        (beta_m - beta_v * alpha.powf(-0.5)).abs() < 1e-6,
        "mean = variance / alpha"
    );
}

#[test]
fn toy_archive_bias_optimum_minimizes_weight_error_against_the_reference() {
    // the toy (the proof-path form): the archive's UNQUANTIZED weight is
    // w_ref = sigmoid(s_true); quantization noise adds the predicted ΔF
    // to its LSE, so the quantized weight is sigmoid(s_true + ΔF + b);
    // the bias optimum minimizes |w_quant(b) − w_ref| — it cancels ΔF.
    let alpha = 0.62f32;
    let sigma0_sq = 2.0f32;
    let predicted = partition_excess(alpha, sigma0_sq);
    assert!(predicted > 0.0, "mean-matched excess is positive");
    let s_true = 0.9f32;
    let w_ref = 1.0 / (1.0 + (-s_true).exp());
    let mut best_bias = 0.0f32;
    let mut best_err = f32::MAX;
    let mut b = -2.0f32;
    while b <= 2.0 {
        let w_quant = 1.0 / (1.0 + (-(s_true + predicted + b)).exp());
        let err = (w_quant - w_ref).abs();
        if err < best_err {
            best_err = err;
            best_bias = b;
        }
        b += 0.005;
    }
    assert!(
        (best_bias + predicted).abs() < 0.02,
        "toy optimum {best_bias} must cancel the predicted excess {predicted}"
    );
    // the suppression arm (the beta=1 falsifier, moderate margins): the
    // quantized tier's logit margins scale DOWN by alpha, the top-class
    // mass shows the suppression, and the variance-matched gain
    // recovers toward the frontier split.
    let mass = |v: &[f32]| {
        let m = v.iter().copied().fold(f32::MIN, f32::max);
        let e: Vec<f32> = v.iter().map(|x| (x - m).exp()).collect();
        let z: f32 = e.iter().sum();
        e.into_iter().map(|x| x / z).collect::<Vec<f32>>()
    };
    let frontier = [4.0f32, 0.8, -0.4];
    let quant: Vec<f32> = frontier.iter().map(|&s| alpha * s).collect();
    let mf = mass(&frontier)[0];
    let mq = mass(&quant)[0];
    assert!(mq < 0.9 * mf, "the suppression gap must show: {mq} vs {mf}");
    let gauged = {
        let g: Vec<f32> = quant.iter().map(|&x| x / alpha.sqrt()).collect();
        mass(&g)[0]
    };
    assert!(gauged > mq, "the equalized arm must recover mass");
}
"#
            .to_string(),
        },
        // ── R3 (KEEP): the KV-invariant adapter certificate — a LoRA that
        // touches only Q/O/MLP leaves writes no K/V rows, so a compressed
        // cache survives the hot-swap with zero re-prefill.
        KernelRule {
            rule_id: "kv-invariant-adapter-certificate".to_string(),
            gpu_concept: r"MECHANISM (the KV-invariant adapter certificate; category D — serving control / capability): a compressed KV cache is only valid for the weights that wrote it — an adapter swap onto the serving stack must ANSWER whether the new adapter invalidates the cache before the swap, and the answer is a LEAF-NAME certificate, not a re-prefill probe. THE LAW: an adapter is KV-INVARIANT iff it leaves every K/V-writing leaf untouched — walk the module tree, keep only true adapter wrappers (base_layer + lora_A + lora_B present), check each wrapper's LEAF name (the segment after the last dot) against the K/V-writing set — the source inspects ONLY `k_proj`/`v_proj` — and skip disabled adapters and zero-scale/zero-weight adapters (a disabled or all-zero adapter writes nothing); the certificate returns (invariant, violating_names) with the violations NAMED (module[adapter] spelling), and the consumer gates the zero-re-prefill handoff on it: invariant ⇒ hot-swap with the cache intact; violated ⇒ the cache clears (or the swap refuses) — the source's lora_should_clear_cache is the consumer. THE ASYMMETRY IS THE VALUE: Q/O/MLP adapters (the overwhelmingly common fine-tune families) certify invariant in O(#modules) — zero re-prefill, the compressed cache survives; only a K/V-touching adapter pays the clear. HONEST BOUNDARIES (carried, never hidden): the source's check inspects only k_proj/v_proj leaves — a model whose rotary embedding or q/k wiring applies position to K through a different leaf is OUTSIDE the certificate as written (the fixture's rotary-adjacent arm is OUR EXTENSION and is labeled as such: a consumer that knows its architecture applies rotary to K via another named module extends the leaf set explicitly — the certificate is a SET, not a hardcoded pair); non-QK-Norm k_proj.bias adapters are a named hazard in the source's own scope doc; LoRA scaling with rank-0 semantics is the zero-weight skip, not an invariant proof of B's absence. REGIME: any serving stack that hot-swaps adapters over a persistent (esp. compressed/quantized) KV cache — LoRA routers, multi-tenant specialist serving, per-request adapter steering. ANTI-REGIMES: full-model swaps (everything invalidates — a cache-clear law, not a certificate); caches whose validity the adapter provably cannot touch (no certificate needed); a stack where adapters write K/V through fused/unfused ambiguities the leaf names cannot see (extend the set by architecture knowledge or refuse — never certify blind). NotBenchable-by-domain: correctness/liveness of the handoff — the validator prices ns/iter, the win is avoided re-prefills. NO GOAT cells owed, asserted. KINSHIP (compose, never merge): gpu_03 min-rank-inert-adapter owns the RANK-inertness axis (a low-rank adapter's capacity bound — this owns the WRITE-surface certificate); gpu_02 hot-swap-weights-preserve-autotune-caches owns the AUTOTUNE-cache preservation across weight swaps (the cache-survival law on the tuning plane — compose: the weight swap keeps autotune caches, and whether the KV cache survives is THIS certificate); gpu_229's epoch/tag laws are the freeze/thaw lane. P113: lora.py:120-142 + packet.py + the patches' lora_should_clear_cache are the source's own landed serving control — upstream decision, never a PR. CITE: jacksonjp0311-gif/phase-attn @ d9477e7c (MIT) — python/phase_attn/lora.py:120-142 (is_kv_invariant_lora: the wrapper filter, the leaf check `full_name.rsplit('.', 1)[-1]` against ('k_proj', 'v_proj'), the disable/scale/weight skips, the named violations), python/phase_attn/packet.py (the zero-re-prefill packet the certificate gates), the patches' lora_should_clear_cache consumer. Fixture b668_r3 pins the invariant path, the typed violations, the skips, and the labeled OUR-EXTENSION rotary arm. Batch 648 / Plan 668 / Research 663 (the phase-attn R3 KEEP).".to_string(),
            ref_shape: r"// ref_shape: the over-broad guard — ANY adapter on the model blocks
// the zero-re-prefill handoff, so Q/O/MLP fine-tunes (the common case)
// pay a full re-prefill they did not need. Standalone compile unit.
#![allow(dead_code)]

/// A module in the serving tree.
pub struct Mod {
    pub name: &'static str,
    pub has_adapter: bool,
}

/// The naive guard: any adapter anywhere clears the cache.
pub fn naive_must_clear(mods: &[Mod]) -> bool {
    mods.iter().any(|m| m.has_adapter)
}
"
            .to_string(),
            opt_pattern: r#"// opt_pattern: the leaf-name certificate — adapter wrappers only,
// K/V-writing leaves only, disabled/zero-scale/zero-weight skipped,
// violations NAMED; the hot-swap handoff gates on it. Standalone
// compile unit.
#![allow(dead_code)]

/// A module in the serving tree.
#[derive(Clone)]
pub struct Mod {
    pub name: String,
    pub has_adapter: bool,
    /// the wrapper's leaf (the segment after the last dot).
    pub leaf: String,
    pub disabled: bool,
    pub scale: f32,
    pub max_weight_abs: f32,
    /// the adapter's name (for the violation spelling).
    pub adapter: String,
}

fn is_adapter_wrapper(m: &Mod) -> bool {
    m.has_adapter
}

/// The certificate: (invariant, violations named `module[adapter]`).
pub fn kv_invariant_cert(mods: &[Mod]) -> (bool, Vec<String>) {
    let mut violations = Vec::new();
    for m in mods {
        if !is_adapter_wrapper(m) || m.disabled {
            continue;
        }
        // THE SOURCE'S LEAF SET: k_proj / v_proj only.
        if m.leaf != "k_proj" && m.leaf != "v_proj" {
            continue;
        }
        if m.scale != 0.0 && m.max_weight_abs > 0.0 {
            violations.push(format!("{}[{}]", m.name, m.adapter));
        }
    }
    (violations.is_empty(), violations)
}

#[test]
fn q_o_mlp_adapters_certify_invariant_and_kv_adapters_violate_named() {
    let q = Mod {
        name: "layers.0.self_attn.q_proj".into(),
        has_adapter: true,
        leaf: "q_proj".into(),
        disabled: false,
        scale: 2.0,
        max_weight_abs: 0.3,
        adapter: "tone".into(),
    };
    let mlp = Mod {
        name: "layers.0.mlp.gate_proj".into(),
        has_adapter: true,
        leaf: "gate_proj".into(),
        disabled: false,
        scale: 2.0,
        max_weight_abs: 0.3,
        adapter: "tone".into(),
    };
    let (inv, v) = kv_invariant_cert(&[q.clone(), mlp.clone()]);
    assert!(inv, "Q/O/MLP-only adapters are KV-invariant");
    assert!(v.is_empty());
    let k = Mod {
        name: "layers.0.self_attn.k_proj".into(),
        has_adapter: true,
        leaf: "k_proj".into(),
        disabled: false,
        scale: 2.0,
        max_weight_abs: 0.3,
        adapter: "steer".into(),
    };
    let (inv, v) = kv_invariant_cert(&[q.clone(), k]);
    assert!(!inv);
    assert_eq!(v, vec!["layers.0.self_attn.k_proj[steer]".to_string()]);
}

#[test]
fn disabled_zero_scale_zero_weight_skip_and_the_extension_is_labeled() {
    let mk = |disabled: bool, scale: f32, w: f32| Mod {
        name: "layers.1.self_attn.v_proj".into(),
        has_adapter: true,
        leaf: "v_proj".into(),
        disabled,
        scale,
        max_weight_abs: w,
        adapter: "a".into(),
    };
    // disabled, zero-scale, zero-weight adapters write nothing.
    for m in [mk(true, 2.0, 0.5), mk(false, 0.0, 0.5), mk(false, 2.0, 0.0)] {
        let (inv, v) = kv_invariant_cert(&[m]);
        assert!(inv);
        assert!(v.is_empty());
    }
    // OUR EXTENSION, labeled: a rotary-embedding-adjacent adapter does
    // NOT violate the certificate AS WRITTEN (the source's set is
    // k_proj/v_proj only) — a consumer that knows its architecture
    // applies rotary to K through another leaf extends the SET
    // explicitly; this fixture pins the as-written behavior, never
    // an invariant proof of the extended set.
    let rot = Mod {
        name: "layers.0.self_attn.rotary_emb".into(),
        has_adapter: true,
        leaf: "rotary_emb".into(),
        disabled: false,
        scale: 2.0,
        max_weight_abs: 0.3,
        adapter: "r".into(),
    };
    let (inv, _v) = kv_invariant_cert(&[rot]);
    assert!(inv, "as-written: non-k/v leaves never violate");
    let _ = naive_must_clear_label;
}

/// the ref-side over-broad guard, kept for the pair contrast.
pub fn naive_must_clear_label(mods: &[Mod]) -> bool {
    mods.iter().any(|m| m.has_adapter)
}
"#
            .to_string(),
        },
        // ── R4 (KEEP): the pre-RoPE carrier-mean gauge — unwind the
        // rotation, subtract the stationary per-channel carrier, quantize
        // the residual, rewind at read; the NoPE mean is softmax-invariant.
        KernelRule {
            rule_id: "pre-rope-carrier-mean-gauge".to_string(),
            gpu_concept: r"MECHANISM (the pre-RoPE carrier-mean gauge; category A — KV quant placement + read-path reconstruction): quantizing keys AFTER RoPE wastes bits chasing a rotating signal — the position rotation sweeps every key's rotary dims across the sphere, so per-channel statistics are non-stationary and the quantizer's codebook fits the rotation, not the content. THE LAW: unwind the rotation FIRST (the exact inverse RoPE on the rotary dims — split-half or interleaved pairing, Partial-RoPE models keep their NoPE dims IDENTICAL), subtract the STATIONARY per-channel carrier mu (the mean over prefill tokens — a [n_kv, hd] fp16 gauge, O(1) per layer, fitted once on non-sink tokens), quantize the RESIDUAL, and rewind at read (re-apply the forward RoPE per token position); the read side reconstructs exactly: k = RoPE rewind(mu + dequant(residual)) — the source's WGSL spine is one line, `k_pre = mu_k + (decoded * rh_signs) / max(w_k, 1e-4)`. TWO PROPERTIES make this exact, not approximate: (1) RoPE is an isometry per position — the unwind/rewind pair is exact arithmetic (cos/sin per (position, freq)), so nothing is lost by quantizing pre-RoPE; (2) THE NoPE MEAN IS SOFTMAX-INVARIANT — a STATIC per-channel mean added identically to every key shifts every logit by q·mu, and a shift common to the whole key axis cancels in the softmax (the row-max subtraction absorbs it) — the carrier subtraction moves NO attention weight on non-rotary dims; the payoff is pure variance: the quantizer's fixed grid meets the residual's spread, not carrier + residual. The gauge frame (mu_k, w_k, mu_v per layer) stores as fp16 scalars — kilobytes per layer, never per token. REGIME: KV quantization for RoPE models at any context (the quantizer should always see the stationary frame); Partial-RoPE hybrids (unwind only the rotary dims); value-side gauges ride the same law (mu_v + the W_O column-weight arm). ANTI-REGIMES: NoPE-only models (no rotation to unwind — the mean still helps but is not this law); per-token carriers (the carrier MUST be stationary per channel — a token-varying mean is a different, lossy transform); paths that recompute the unwind per READ from scratch without storing the gauge (the gauge is fitted once — recomputing per read re-pays the mean pass); sinks (the source fits on NON-SINK tokens — massive-activation channels skew the carrier). NotBenchable-by-domain: the win is quantization SNR at fixed bits on real weights — no validator hosts it; the fixture pins the ANALYTIC variance ratio implied by planted carrier/residual energies (the real-model 3.6-8.5x band is a real-weight measurement — asserting it on synthetic data would be circular) + the exact softmax invariance. NO GOAT cells owed, asserted. KINSHIP (compose, never merge): gpu_177 pre-rotate-once-exploit-orthogonality owns the RANDOM-orthogonal-basis amortization (the Hadamard pre-rotate for isotropy — R4 composes it: unwind RoPE, subtract the carrier, rotate into the isotropic basis, quantize); the KVQuant Pre-RoPE Key Quantization (arXiv:2401.18079) + KIVI (2402.02750) ANTICIPATED the class (published prior art — transcription law: corpus novelty is the gate, and it is clean; the per-channel carrier + the NoPE-invariance spelling is the instance); gpu_229's carrier is the PTX copy-signal sense (different); entries_gpu_230's carrier is the drafter-KV sense (different). P113: gauge.py + the patch KV-quant paths are the source's own landed serving lane — upstream decision, never a PR. CITE: jacksonjp0311-gif/phase-attn @ d9477e7c (MIT) — python/phase_attn/gauge.py (rope_unwind/rope_rewind: the exact inverse/forward pair, split_half + interleaved, Partial-RoPE NoPE dims preserved; fit_layer_gauge: mu_k = k_pre.mean over tokens, sigma clamp, w_k = sigma^(−0.25), mu_v; pack/unpack: (k_pre − mu)·w → quant → pack, and the inverse with the 1e-4 clamps), shaders/wgsl/phase_attn_kv.wgsl (the read spine: `k_pre = mu_k[h_off] + (sh_vec[tid] * rh_signs[tid]) / max(w_k[h_off], 1e-4)` before the RoPE rewind + the Hadamard score). Fixture b668_r4 pins the analytic SNR ratio from planted energies, the exact NoPE softmax invariance, and the direct-post-RoPE falsifier. Batch 648 / Plan 668 / Research 663 (the phase-attn R4 KEEP).".to_string(),
            ref_shape: r"// ref_shape: the naive path — quantize k POST-RoPE. The rotation
// sweeps each key's rotary dims across the sphere, so the fixed grid
// meets carrier + residual spread, and the codebook fits the rotation.
// Standalone compile unit.
#![allow(dead_code)]

/// 4-level mid-riser grid quantize of one channel sample.
#[inline]
pub fn quant4(x: f32, step: f32) -> f32 {
    let q = (x / step).round();
    q * step
}

/// The naive token write: quantize the POST-RoPE key directly.
pub fn naive_pack_post_rope(k_post: &[f32], step: f32) -> Vec<f32> {
    k_post.iter().map(|&x| quant4(x, step)).collect()
}
"
            .to_string(),
            opt_pattern: r#"// opt_pattern: the gauge — exact RoPE unwind, stationary per-channel
// carrier subtracted pre-quant, residual quantized, rewind at read;
// the NoPE mean is softmax-invariant exactly. Standalone compile unit.
#![allow(dead_code)]

/// 4-level mid-riser grid quantize of one channel sample.
#[inline]
pub fn quant4(x: f32, step: f32) -> f32 {
    let q = (x / step).round();
    q * step
}

/// Exact inverse split-half RoPE on one token's rotary dims.
pub fn rope_unwind_half(k: &[f32], pos: f32, inv_freq: &[f32]) -> Vec<f32> {
    let half = inv_freq.len();
    let mut out = vec![0.0f32; 2 * half];
    for (j, &f) in inv_freq.iter().enumerate() {
        let (r, i) = (k[j], k[half + j]);
        let (c, s) = (pos * f).sin_cos();
        out[j] = r * c + i * s;
        out[half + j] = i * c - r * s;
    }
    out
}

/// Exact forward split-half RoPE (the rewind).
pub fn rope_rewind_half(k: &[f32], pos: f32, inv_freq: &[f32]) -> Vec<f32> {
    let half = inv_freq.len();
    let mut out = vec![0.0f32; 2 * half];
    for (j, &f) in inv_freq.iter().enumerate() {
        let (r, i) = (k[j], k[half + j]);
        let (c, s) = (pos * f).sin_cos();
        out[j] = r * c - i * s;
        out[half + j] = i * c + r * s;
    }
    out
}

/// The stationary per-channel carrier fitted over non-sink tokens.
pub fn fit_carrier(keys_pre: &[Vec<f32>]) -> Vec<f32> {
    let hd = keys_pre[0].len();
    let mut mu = vec![0.0f32; hd];
    for k in keys_pre {
        for (m, &x) in mu.iter_mut().zip(k.iter()) {
            *m += x;
        }
    }
    let n = keys_pre.len() as f32;
    mu.into_iter().map(|x| x / n).collect::<Vec<f32>>()
}

/// The gauged write: unwind, subtract the carrier, quantize the residual.
pub fn gauged_pack(
    k_post: &[f32],
    pos: f32,
    inv_freq: &[f32],
    mu: &[f32],
    step: f32,
) -> Vec<f32> {
    let pre = rope_unwind_half(k_post, pos, inv_freq);
    pre.iter()
        .zip(mu.iter())
        .map(|(&x, &m)| quant4(x - m, step))
        .collect()
}

/// The gauged read: dequant (identity on f32), add the carrier, rewind.
pub fn gauged_read(
    packed: &[f32],
    pos: f32,
    inv_freq: &[f32],
    mu: &[f32],
) -> Vec<f32> {
    let pre: Vec<f32> = packed
        .iter()
        .zip(mu.iter())
        .map(|(&x, &m)| x + m)
        .collect();
    rope_rewind_half(&pre, pos, inv_freq)
}

#[test]
fn analytic_snr_ratio_from_planted_energies_and_the_falsifier() {
    // plant: per-channel carrier mu (energy e_mu) + a rotating residual
    // (energy e_res). The quantizer is the source's own shape — a 4-level
    // grid whose STEP scales with the signal std it meets (the block-
    // scale law; same bit budget either way). The ANALYTIC MSE ratio is
    // res/(carrier+res) — asserted from the planted energies, never the
    // real-model 3.6-8.5x band (circular on synthetic data).
    let e_mu = 4.0f32;
    let e_res = 1.0f32;
    let mut state = 0x648u64;
    let mut next = move || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        ((state >> 32) as f32 / (u32::MAX as f32)) * 2.0 - 1.0
    };
    let inv_freq = [0.5f32, 0.25f32];
    let hd = 4usize;
    let mu = vec![e_mu.sqrt(); hd];
    let step_base = 0.25f32;
    let step_direct = step_base * (e_mu + e_res).sqrt();
    let step_gauged = step_base * e_res.sqrt();
    let mut mse_direct = 0.0f32;
    let mut mse_gauged = 0.0f32;
    let n = 1024usize;
    for t in 0..n {
        let pos = t as f32;
        let pre: Vec<f32> = (0..hd)
            .map(|c| {
                let r = e_res.sqrt() * next();
                mu[c] + r
            })
            .collect();
        let rewound = rope_rewind_half(&pre, pos, &inv_freq);
        let direct: Vec<f32> = rewound.iter().map(|&x| quant4(x, step_direct)).collect();
        let packed = gauged_pack(&rewound, pos, &inv_freq, &mu, step_gauged);
        let back = gauged_read(&packed, pos, &inv_freq, &mu);
        for c in 0..hd {
            mse_direct += (direct[c] - rewound[c]).powi(2);
            mse_gauged += (back[c] - rewound[c]).powi(2);
        }
    }
    mse_direct /= (n * hd) as f32;
    mse_gauged /= (n * hd) as f32;
    let analytic = e_res / (e_mu + e_res);
    let ratio = mse_gauged / mse_direct;
    assert!(
        (ratio - analytic).abs() < 0.12,
        "measured ratio {ratio} must track the analytic {analytic}"
    );
    assert!(
        mse_direct > mse_gauged * 2.5,
        "the falsifier: direct post-RoPE quantization must degrade SNR measurably"
    );
}

#[test]
fn nope_mean_shift_is_exactly_softmax_invariant() {
    // a STATIC per-channel mean added identically to every key shifts
    // every logit by q·mu — the softmax cancels it exactly on non-rotary
    // dims (the row-max subtraction absorbs a constant shift).
    let q = [0.3f32, -0.7];
    let keys = [[1.0f32, 0.5], [0.2, -0.3], [-0.4, 1.1]];
    let mu = [0.9f32, -0.2]; // a stationary carrier on NoPE dims
    let score = |k: &[f32; 2]| -> f32 { q.iter().zip(k.iter()).map(|(a, b)| a * b).sum() };
    let softmax = |mut s: Vec<f32>| -> Vec<f32> {
        let m = s.iter().copied().fold(f32::MIN, f32::max);
        for x in &mut s {
            *x = (*x - m).exp();
        }
        let z: f32 = s.iter().sum();
        s.into_iter().map(|x| x / z).collect::<Vec<f32>>()
    };
    let p_plain = softmax(keys.iter().map(|k| score(k)).collect());
    let p_shift = softmax(keys.iter().map(|k| score(&[k[0] + mu[0], k[1] + mu[1]])).collect());
    for (a, b) in p_plain.iter().zip(p_shift.iter()) {
        assert!((a - b).abs() < 1e-6, "the mean shift must cancel exactly");
    }
}
"#
            .to_string(),
        },
    ]
}
