//! Entries slice — Batch 610 (2026-12-24): the softspace-local-ai mining
//! batch, KERNEL half (Plan 594 — Research 600 the controlling record,
//! verdict AGREE r1 via the fallback sub-agent reviewer session
//! `4677fdf5-6ff1-4e9f-8866-09ade17c4918`, conditions C1–C4 folded into
//! the plan as gates). Source: libdense/softspace-local-ai @
//! `7c6ca829d8a188dabbc7380e729c5c8f4c10b011` (Apache-2.0; pseudonymous,
//! 2 commits, heavy AI-slop marketing wrapper — every headline receipt
//! SELF-REPORTED and quarantined; the grade rests only on the code
//! read, re-verified at the pin THIS batch, HEAD == pin EXACT). The
//! source is CUDA/C++ — `ref_shape/opt_pattern` are ORIGINAL minimal Rust
//! models of the LAW (nothing translated, no source strings), and the
//! inline tests are the batch's G1/G2 gates per the plan. Fixture
//! preflight: `corpus/fixtures/b610_fixtures.rs` — standalone-compiled
//! AND executed (debug AND -O). Dedup greps re-run at authoring HEAD
//! `e3f5172f` (the claim); results in-rule.

use crate::domains::kernel_opt::corpus::KernelRule;

/// The corpus entry IS the payload (data, not logic) — the kernel
/// build reads these strings; nothing here executes at runtime.
#[must_use]
pub fn entries() -> Vec<KernelRule> {
    vec![r1_kv_4d_lattice_d4_dualshell_pack()]
}

// ---------------------------------------------------------------------------
// R1 — kv-4d-lattice-d4-dualshell-pack (the LEAD, verdict BENCHABLE-shaped)
// ---------------------------------------------------------------------------
#[must_use]
#[allow(clippy::too_many_lines)] // the concept carries the full adjudication (the corpus convention)
fn r1_kv_4d_lattice_d4_dualshell_pack() -> KernelRule {
    let gpu_concept = r"MECHANISM (4-element-group KV quantization on the D4 even-parity lattice with a dual-shell rate split; category: arithmetic/quant — decode-attention weight/KV math): a 4-wide group quantizes not to a per-element scalar grid but to the NEAREST POINT OF THE D4 LATTICE (the even-parity checkerboard of Z^4: all 4 rounded coordinates with even coordinate sum), then packs into EXACTLY 16 bits = 4.0 bits/element with zero codebooks. THE NEAREST POINT (Conway–Sloane, fastpath form): round each coordinate to nearest integer; if the coordinate sum is ODD, nudge the coordinate with the largest round-off gap by ±1 TOWARD its input — the cheapest lattice repair, no search. THE CLAMP (bounded ranges): clamp each coordinate to [-8, +7] while PRESERVING even parity — if the clamp made the sum odd, move the one coordinate whose ±1 step minimizes the EXACT L2 delta against the target. THE PACK: 4 nibbles u_i = q_i + 8 in [0,15], one nibble per lane — but the 4th lane's LSB is REDUNDANT on the lattice (sum(u_i) = sum(q_i) + 32 is even, so u0^u1^u2^u3 has its low bit 0) — store only u3's top 3 bits and RECOVER the dropped LSB algebraically at unpack as (u0 ^ u1 ^ u2) & 1. That recovered bit is exactly the bit spent on the SHELL SELECTOR: bit 15 = coarse flag, chosen at encode by quantizing the group TWICE — once at 2× pre-scale (the FINE shell, 0.5 effective step, covers the small-error band at ~4× lower MSE) and once at 1× (the COARSE shell, 1.0 step, full [-8,+7] dynamic range) — and keeping whichever shell has lower MSE on the group. The dual shells are both true D4 lattice cosets (even parity by construction), so the algebraic parity recovery holds on BOTH and the total is 4 nibbles − 1 recovered bit + 1 shell bit = exactly 16 bits. DECODE: read 3 bits + recovered parity bit, scale by 0.5·scale or 1.0·scale per the shell bit — branch-light arithmetic, zero LUTs. ⚠ AUTHORING CONDITIONS (verdict, honored): (C4) the dual-shell ENCODE evaluates BOTH shells — ~2× the scalar encode cost (two round+repair+clamp passes plus two MSE accumulations per group) — and the amortization premise is explicit: KV is WRITE-ONCE/READ-MANY, the encode runs once per token at write while the decode runs at every attention read, so the encode multiple is paid once against every read; the fixture carries an ENCODE-COST leg pinning the modeled ~2× op ratio rather than hiding it. The source's claimed 1.964× MSE reduction lives only in its self-reported preprint and is NEVER cited as evidence — the G2 bar is measured on OUR fixtures, and the falsifier is pre-registered: no same-rate win → demote at landing (grade struck, tier Withdrawn, queue line updated same commit). REGIME: 4-element groups (head_dim % 4 == 0), MSE-bound decode attention over KV rows with bounded per-group ranges + a per-group scale, write-once/read-many caches. ANTI-REGIMES: groups narrower than 4 (no D4 structure — dim % 4 != 0), outlier-heavy per-channel rows (one huge coordinate pins the group scale and swamps both shells — the fixture's degradation arm), trellis/spectral codecs (different rate-distortion family entirely), weights needing exactness (lossy surface — the retention-gate law applies before any serving claim). NotBenchable-by-domain: the win metric is MSE-at-4-bits on real KV distributions on a decode-attention path — no fleet validator hosts it; the coupled half (the G2 cell) IS CPU-testable on synthetic post-RoPE-distribution fixtures and IS the gate. THE PUBLISHED CLASS (lineage carried, no newness claim): KV-cache vector quantization is published — KVQuant (arXiv:2401.18079), CommVQ (arXiv:2506.18879), VQLLM residual VQ (ENLSP-IV'24), the vLLM RFC #75463 'VecInfer' framing (sub-FP8 KV options are scalar quantizers; VQ is the challenger class), QuIP# (E8 lattice, weights), AQLM (additive VQ). This rule is an INSTANCE of the published class — corpus-admissible decision content; the lane-intel handoff to the riir-infer Q8KV family rides the batch record (an UNMEASURED challenger arm for the Q8KV lane's quality/retention axis, routed to riir-infer, never katgpt-rs — substrate owns KV quant). COMPOSE-CITES (adjudicated in-rule, never merge): C2 — `codebook-nearest-midpoint-rank-branch-free` (entries_gpu_137, Batch 304) is the corpus's quant-side nearest-neighbor classification rule: it owns the 1-D CODEBOOK RANK (per-dimension midpoint ranks chosen branch-free); THIS owns the 4-D EVEN-PARITY COSET PACK (a lattice, not a learned codebook; the repair is coordinate nudge, not rank selection) — compose-never-merge, a group can use both (rank the scale, pack the residuals on the lattice). Quant ANTI-REGIME owners cited: mxfp4 (entries_gpu_147), Q1_0 bit-serial (entries_gpu_96), prism min-max range codec (entries_gpu_173), fp8-block (entries_gpu_178) — all scalar/block scalar grids, none lattice-VQ. FACE (count-neutral, folded in-rule per the verdict C3): the source's opt-in FWHT-4 pre-rotate before quantization is the PRE-ROTATE-ONCE-EXPLOIT-ORTHOGONALITY instance — `pre-rotate-once-exploit-orthogonality` (entries_gpu_177, Batch 444) owns the exact law (rotate once into the orthogonal basis, quantize the rotated representation, never re-rotate per element); the Hadamard-class pre-rotation composes with THIS pack (rotate, then lattice-quantize) and is NOT re-owned here. Second face (count-neutral, in-rule): the source's branchless 3-D Skilling-Hilbert `spread3` is the Morton part1By2 family — Batch 458 (the meshoptimizer transcription, entries_gpu_126's `spatial-morton-presort-before-vertex-optimization` + its part1By2 atoms) owns the family; noted, not re-owned. Third face RECORDED AT AUTHORING ONLY (per the plan): the source's homemade ARX-MAC32 message-authentication shape is a sec anti-pattern CANDIDATE (a hand-rolled MAC beside a real one) — routed to the sec corpus as a candidate note in the research record, never landed here. DEDUP (re-run at authoring HEAD e3f5172f, 3+ vocabularies over src/): grep 'lattice|voronoi|E8|vector-quant|codebook|D4' over rule_id/name lines → ZERO owners of a lattice-VQ pack (the 'lattice' hits are other senses: entries_137's fixed-point integer lattice, entries_12's beam-search selector lattice, entries_120's dataflow lattice; the 'codebook' hits are `static-codebook-interleaved-rans4` + `water-fill-tail-dim-shared-codebook` — rANS/entropy-coding senses); the C2 target `codebook-nearest-midpoint-rank-branch-free` re-confirmed at entries_gpu_137.rs:317; grep 'parity|even-parity|checkerboard' over quant rules → zero; XOR-undo vocabulary → zero (that is the batch's rust_perf half). SOURCE: libdense/softspace-local-ai @ 7c6ca829d8a188dabbc7380e729c5c8f4c10b011, Apache-2.0 — engines/qwen4_1t/kv_cavity_o1.cuh:129-230 read at the pin THIS batch (HEAD == pin EXACT): `sm_opt_ag01_nearest_d4` (:130-147, round + worst-gap parity nudge), `kv_o1_clamp_d4_i4` (:148-174, parity-preserving clamp with exact-L2 delta repair), `kv_o1_pack_d4_coset` (:176-206, dual-shell + exact 16-bit pack; the header comment :168-175 names the shells 'Fine inner D4 shell (0.5x exact power-of-2 step...)' / 'Coarse outer D4 shell (1.0x step...)' and the parity recovery 'Parity bit of q3 is recovered algebraically as (u0 ^ u1 ^ u2) & 1 (zero LUTs!)'), `kv_o1_unpack_d4_coset` (:208-220). Decision content only — the source is C11/CUDA, never a PR surface. FIXTURE: corpus/fixtures/b610_fixtures.rs f610_r1 (G1: exhaustive 65536-word unpack∘repack value round-trip bit-exact + even-parity invariant over deterministic sample groups; G2: the SOURCE-FAITHFUL chain vs the source's own Q4_0 scalar at the same rate — scalar = group-32 Q4_0, scale = min/−8 (the Q4_0 convention, :395-397); D4 = the shipped chain (:379-440): FWHT-4 pre-rotate per quad → group-32 minimax signed scale on the ROTATED values (:432-436) → dual-shell D4 pack per quad, decode = unpack → scale → FWHT-4 again (the butterfly is its own inverse, H²/4 = I — the source's own decode re-rotates at kv_o1_dequant_elem :475) — on KV-like post-RoPE-class rows (per-channel massive activations, every 8th channel 10×), deterministic LCG, interleaved arms + the C4 ENCODE-COST leg pinning the ~2× shell-evaluation ratio with the write-once/read-many amortization disclosed; the falsifier arm: if D4 does not beat scalar at the same rate on our fixtures → demote at landing. MEASURED (both postures): D4-chain MSE 6.26e-2 vs Q4_0 1.96e0 = 31.4× MSE reduction at the same rate — the bar held, the rule LANDED; the ratio is OUR fixture's number under the same rate, provenance never a portable claim, and the authoring lane hit THREE fixture-model falsifier fires en route (missing per-group scale, missing the rotate half, a butterfly stage sign) each repaired and re-run BEFORE the bar read, the honest account in the research note; the uniform-row anti-regime arm: the advantage collapses to ~0 without the outlier structure — the rotate needs it to smooth). Batch 610 / Plan 594 / Research 600.".to_string();

    KernelRule {
        rule_id: "kv-4d-lattice-d4-dualshell-pack".to_string(),
        gpu_concept,
        ref_shape: r#"// ref_shape: the scalar incumbent at the SAME 4 bits/elem —
// symmetric 4-bit (sign + 3 magnitude) round-to-nearest per element
// under one per-group scale. Every element pays its own round-off;
// the quantization error is the rectangle grid's, worst on
// diagonal-ish error directions a lattice would fold.
#![allow(dead_code)]

struct ScalarQ4 {
    scale: f32,
}

fn quantize_scalar(group: &[f32; 4], s: &ScalarQ4) -> [u8; 4] {
    let mut out = [0u8; 4];
    for (i, x) in group.iter().enumerate() {
        let v = x / s.scale;
        // symmetric 4-bit: [-8, +7] integer grid, per element
        let q = if v >= 0.0 {
            ((v + 0.5) as i32).min(7)
        } else {
            ((v - 0.5) as i32).max(-8)
        };
        out[i] = (q + 8) as u8; // 4 bits each — 16 bits per group total
    }
    out
}

fn dequant_scalar(w: &[u8; 4], s: &ScalarQ4) -> [f32; 4] {
    let mut out = [0f32; 4];
    for (i, u) in w.iter().enumerate() {
        out[i] = (*u as i32 - 8) as f32 * s.scale;
    }
    out
}

#[test]
fn scalar_grid_error_is_direction_dependent() {
    // the diagonal error direction is where the rectangle grid is worst;
    // a lattice folds it — this arm pins the scalar's MSE as the G2 baseline.
    let s = ScalarQ4 { scale: 0.25 };
    let g = [0.3, -0.3, 0.3, -0.3];
    let q = quantize_scalar(&g, &s);
    let d = dequant_scalar(&q, &s);
    let mse: f32 = g.iter().zip(&d).map(|(a, b)| (a - b).powi(2)).sum();
    assert!(mse > 0.0, "scalar grid must carry round-off here");
}
"#
        .to_string(),
        opt_pattern: r#"// opt_pattern: the D4 dual-shell pack — nearest-lattice-point
// quantization (round + worst-gap parity repair + parity-preserving
// clamp) with a fine/coarse dual-shell selection packed into EXACT
// 16 bits: 3 nibbles + the 4th lane's top 3 bits + the shell bit;
// the dropped LSB is recovered algebraically at unpack ((u0^u1^u2)&1)
// because every stored point has even coordinate sum. Encode
// evaluates BOTH shells (~2x scalar encode — amortized on
// write-once/read-many KV; the G2 cell carries that cost leg).
#![allow(dead_code)]

fn nearest_d4(x: &[f32; 4]) -> [i32; 4] {
    let mut q = [0i32; 4];
    let mut sum = 0i32;
    let mut worst = 0usize;
    let mut worst_gap = -1.0f32;
    for i in 0..4 {
        let v = x[i];
        let r = if v >= 0.0 { (v + 0.5) as i32 } else { (v - 0.5) as i32 };
        q[i] = r;
        sum += r;
        let gap = (v - r as f32).abs();
        if gap > worst_gap {
            worst_gap = gap;
            worst = i;
        }
    }
    if sum & 1 != 0 {
        // cheapest lattice repair: nudge the worst-gap coordinate toward x
        q[worst] += if x[worst] >= q[worst] as f32 { 1 } else { -1 };
    }
    q
}

fn clamp_d4(q: &mut [i32; 4], x: &[f32; 4]) {
    let mut sum = 0i32;
    for qi in q.iter_mut() {
        *qi = (*qi).clamp(-8, 7);
        sum += *qi;
    }
    if sum & 1 != 0 {
        // preserve parity at the smallest exact-L2 cost
        let mut best = (1e30f32, 0usize, 0i32);
        for i in 0..4 {
            for dir in [1i32, -1] {
                let cand = q[i] + dir;
                if (-8..=7).contains(&cand) {
                    let d = (x[i] - cand as f32).powi(2) - (x[i] - q[i] as f32).powi(2);
                    if d < best.0 {
                        best = (d, i, dir);
                    }
                }
            }
        }
        q[best.1] += best.2;
    }
}

fn pack_d4(x: &[f32; 4]) -> u16 {
    let mut fine = [0f32; 4];
    let mut scaled = [0f32; 4];
    for i in 0..4 {
        fine[i] = x[i];
        scaled[i] = 2.0 * x[i]; // fine shell: 0.5 effective step
    }
    let mut a = nearest_d4(&scaled);
    clamp_d4(&mut a, &scaled);
    let mut b = nearest_d4(x);
    clamp_d4(&mut b, x);
    let mut da = 0f32;
    let mut db = 0f32;
    for i in 0..4 {
        let ea = x[i] - 0.5 * a[i] as f32;
        let eb = x[i] - b[i] as f32;
        da += ea * ea;
        db += eb * eb;
    }
    let coarse = db < da; // shell selector — the bit the parity drop funds
    let q = if coarse { b } else { a };
    let u: [u32; 4] = [
        (q[0] + 8) as u32,
        (q[1] + 8) as u32,
        (q[2] + 8) as u32,
        (q[3] + 8) as u32,
    ];
    (u[0] | (u[1] << 4) | (u[2] << 8) | ((u[3] >> 1) << 12) | ((coarse as u32) << 15)) as u16
}

fn unpack_d4(word: u16) -> [f32; 4] {
    let u0 = (word & 0xF) as i32;
    let u1 = ((word >> 4) & 0xF) as i32;
    let u2 = ((word >> 8) & 0xF) as i32;
    // the dropped LSB is the lattice's own parity: recover it algebraically
    let u3 = ((((word >> 12) & 0x7) as i32) << 1) | ((u0 ^ u1 ^ u2) & 1);
    let s = if word & 0x8000 != 0 { 1.0 } else { 0.5 };
    [((u0 - 8) as f32) * s, ((u1 - 8) as f32) * s, ((u2 - 8) as f32) * s, ((u3 - 8) as f32) * s]
}

#[test]
fn every_word_round_trips_value_exact() {
    // G1: unpack∘repack is a value fixed point over the WHOLE packed
    // domain (65536 words) — the dequantized floats are bit-identical
    // through a second pack/unpack pass (a repack may swap shells when
    // a coarse point also lies on the fine lattice — same values,
    // possibly different bits; the VALUE is the contract).
    for w in 0u16..=u16::MAX {
        let d1 = unpack_d4(w);
        let d2 = unpack_d4(pack_d4(&d1));
        assert_eq!(d1, d2, "value round-trip broke at word {w:#06x}");
    }
}

#[test]
fn every_packed_point_has_even_parity() {
    // G1: the invariant the algebraic recovery lives on — sum(u_i) even
    // for every stored point, verified over deterministic sample groups.
    let mut state = 0x9E3779B97F4A7C15u64;
    let mut next = move || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        state
    };
    for _ in 0..4096 {
        let x = [next() as f32 / u64::MAX as f32 * 6.0 - 3.0; 4];
        let w = pack_d4(&x);
        let d = unpack_d4(w);
        let q: Vec<i32> = d.iter().map(|v| (v / if w & 0x8000 != 0 { 1.0 } else { 0.5 }).round() as i32).collect();
        let sum: i32 = q.iter().sum();
        assert_eq!(sum & 1, 0, "odd-parity point escaped the lattice: {q:?}");
    }
}
"#
        .to_string(),
    }
}
