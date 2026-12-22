//! Batch 557 fixture preflight — the weird-silicon `03-lop3-net`
//! transcription (Research 561): the `kernel_opt` weights-as-code family
//! seed (`entries_gpu_217`) + the `rust_perf` bit-sliced vote epilogue
//! (`entries_190`). Source: alesha-pro/weird-silicon `03-lop3-net` @
//! `063d4e43b0018a066648b13bc0c42a55a02f220c` (tip 2026-12-16, MIT
//! in-tree; T0 clone HEAD == pin EXACT 2026-12-18, Research-561 quotes
//! byte-verified). ORIGINAL MODELS ONLY — the transcription law: the
//! DECISIONS re-authored here as neutral std-only Rust, zero source
//! text pasted (the Python/CUDA pipeline is modeled in std Rust; the
//! SM86 LOP3 immediates are modeled by their exact truth tables).
//!
//! Compiled AND executed BEFORE entry (both postures, zero warnings):
//!   rustc --edition 2021 --test b557_perf_fixtures.rs
//!   rustc --edition 2021 -C opt-level=3 --test b557_perf_fixtures.rs
//!
//! Arms:
//! - `f557_exhaustive`: EVERY imm8 x EVERY 3-input combination — the SWAR
//!   word form (the trilinear mux-nest DNF) is bit-exact with the
//!   per-sample truth-table lookup (the rule's inference-shape claim;
//!   the R2 falsifier — a mismatch kills the batch).
//! - `f557_snap`: the compile-time snap is a pure deterministic sign test
//!   (theta > 0 -> bit m; the 0.0 gate snaps to 0 — the STRICT sign).
//! - `f557_csa_unit`: the Wallace/CSA tree decodes exactly per lane for
//!   ALL 2^6 slot patterns (lane i carries pattern i); the ripple add
//!   matches scalar adds per lane across four branch groups.
//! - `f557_pipeline_bitexact`: seeded random net + random inputs — the
//!   SWAR pipeline (pack -> gate-graph -> CSA -> bit-serial argmax)
//!   matches the per-sample oracle on class ids AND per-class vote
//!   counts.
//! - `f557_threearm`: THE PRE-REGISTERED CELL — correctness first (arms
//!   a/b/oracle agree on the net shape, arms a/b agree on the timing
//!   shape), then the coarse timing PRINTED with the decision inputs.
//!   FALSIFIER (pre-registered, never re-tuned): (a) <= (b) at any size
//!   demotes the `rust_perf` rule to a face on B83 — adjudicated from
//!   these printed numbers, never asserted here (a timing assert would
//!   re-tune the bar on every box). Timing cells are allocation-
//!   inclusive (the output Vecs are part of the epilogue's shape).
//! - `f557_tie`: planted exact ties resolve to the EARLIER class in both
//!   arms (the strict-compare construction).
//! - `f557_tamper`: a single flipped imm8 bit is LOAD-BEARING (the vote
//!   words move — the flip is observable) while the pipeline stays
//!   bit-exact with its own tables — the imm8 bytes ARE the weights,
//!   and a wrong table shifts results silently, which the exhaustive +
//!   pipeline-vs-oracle arms exist to catch in any future edit.
//! - `f557_zero_weight_model`: the compiled artifact holds wire indices +
//!   const imm8 tables ONLY — its size is O(gates) metadata bytes, no
//!   weight buffer exists in the type.

use std::hint::black_box;
use std::time::Instant;

// ── the model ────────────────────────────────────────────────────────

const LANES: usize = 64;
const DEPTH: usize = 2;
const WIDTH: usize = 24; // gates per layer; the last layer carries the votes
const N_IN: usize = 8; // 256 exhaustive inputs
const N_OUT: usize = 4; // classes
const VOTES: usize = 6; // vote gates per class (N_OUT * VOTES == WIDTH)

fn lcg(state: &mut u64) -> u64 {
    *state = state
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    *state
}

/// One 3-input gate over one bit-triple — the exact discrete forward.
/// On SM86 this is one LOP3.LUT with `imm` as the immediate operand.
fn lut3(a: u8, b: u8, c: u8, imm: u8) -> u8 {
    let idx = (u8::from(a & 1) << 2) | (u8::from(b & 1) << 1) | u8::from(c & 1);
    (imm >> idx) & 1
}

/// The same gate word-wide (LANES lanes per u64) — the DNF over the
/// imm's set patterns; bit-exact with `lut3` per lane (`f557_exhaustive`).
fn lut3_word(a: u64, b: u64, c: u64, imm: u8) -> u64 {
    let mut acc = 0u64;
    for m in 0..8u32 {
        if (imm >> m) & 1 == 0 {
            continue;
        }
        let am = if (m >> 2) & 1 == 1 { a } else { !a };
        let bm = if (m >> 1) & 1 == 1 { b } else { !b };
        let cm = if m & 1 == 1 { c } else { !c };
        acc |= am & bm & cm;
    }
    acc
}

/// The compile-time snap: the training bridge's deterministic end —
/// `theta_m` > 0 sets bit m (the strict sign test; 0.0 snaps to 0).
fn snap(theta: &[[f32; 8]]) -> Vec<u8> {
    theta
        .iter()
        .map(|t| {
            let mut imm = 0u8;
            for (m, &th) in t.iter().enumerate() {
                if th > 0.0 {
                    imm |= 1 << m;
                }
            }
            imm
        })
        .collect()
}

fn maj3(a: u64, b: u64, c: u64) -> u64 {
    (a & b) | (a & c) | (b & c)
}

fn bit_len(x: usize) -> usize {
    (x.bit_width()) as usize
}

/// Wallace/CSA tree: fold 1-bit-slice words into a bit-sliced integer
/// (LSB-first). Full adder (0x96 xor / 0xE8 maj), half adder.
fn popcount_bits(cur: Vec<u64>) -> Vec<u64> {
    let mut cols: Vec<Vec<u64>> = vec![cur];
    let mut b = 0usize;
    loop {
        while cols.len() <= b + 1 {
            cols.push(Vec::new());
        }
        while cols[b].len() >= 3 {
            let z = cols[b].pop().unwrap();
            let y = cols[b].pop().unwrap();
            let x = cols[b].pop().unwrap();
            cols[b].push(x ^ y ^ z);
            cols[b + 1].push(maj3(x, y, z));
        }
        while cols[b].len() >= 2 {
            let y = cols[b].pop().unwrap();
            let x = cols[b].pop().unwrap();
            cols[b].push(x ^ y);
            cols[b + 1].push(x & y);
        }
        let higher_empty = cols[b + 1..].iter().all(Vec::is_empty);
        if cols[b].len() <= 1 && higher_empty {
            break;
        }
        b += 1;
    }
    while cols.last().is_some_and(Vec::is_empty) {
        cols.pop();
    }
    let mut out: Vec<u64> = cols
        .iter()
        .map(|c| c.first().copied().unwrap_or(0))
        .collect();
    if out.is_empty() {
        out.push(0);
    }
    out
}

/// Ripple add of a bit-sliced value (max `add_max`) into the
/// accumulator (holding max `prev_max`); top rows drop the carry.
fn add_into_acc(acc: &mut Vec<u64>, val: &[u64], prev_max: usize, add_max: usize) {
    if prev_max == 0 {
        *acc = val.to_vec();
        return;
    }
    let out_bits = bit_len(prev_max + add_max);
    let mut carry: Option<u64> = None;
    for i in 0..out_bits {
        let has_a = i < acc.len();
        let a = if has_a { acc[i] } else { 0 };
        let has_v = i < val.len() && val[i] != 0;
        let v = if has_v { val[i] } else { 0 };
        let is_last = i + 1 == out_bits;
        let n = usize::from(has_a) + usize::from(has_v) + usize::from(carry.is_some());
        let word = match n {
            0 => {
                carry = None;
                0
            }
            1 => {
                let only = if has_a {
                    a
                } else if has_v {
                    v
                } else {
                    carry.unwrap()
                };
                carry = None;
                only
            }
            2 => {
                let (x, y) = if !has_a {
                    (v, carry.unwrap())
                } else if !has_v {
                    (a, carry.unwrap())
                } else {
                    (a, v)
                };
                if is_last {
                    carry = None;
                    x ^ y
                } else {
                    carry = Some(x & y);
                    x ^ y
                }
            }
            _ => {
                let z = carry.unwrap();
                if is_last {
                    carry = None;
                    a ^ v ^ z
                } else {
                    carry = Some(maj3(a, v, z));
                    a ^ v ^ z
                }
            }
        };
        if has_a {
            acc[i] = word;
        } else {
            acc.push(word);
        }
    }
}

/// Bit-serial argmax over per-class accumulators — the 0xB2 compare
/// chain + the 0xCA select; ties keep the EARLIER class (strict >).
fn argmax_bitsliced(accs: &[Vec<u64>], n_classes: usize) -> (Vec<u64>, Vec<u64>) {
    let width = accs.iter().map(Vec::len).max().unwrap_or(1);
    let mut best = vec![0u64; width];
    if let Some(first) = accs.first() {
        for (b, &w) in first.iter().enumerate() {
            best[b] = w;
        }
    }
    let idx_bits = bit_len(n_classes.saturating_sub(1)).max(1);
    let mut best_i = vec![0u64; idx_bits];
    for c in 1..n_classes {
        let acc = &accs[c];
        let at = |i: usize| if i < acc.len() { acc[i] } else { 0 };
        let mut gt = at(0) & !best[0];
        for b in 1..width {
            gt = (at(b) & !best[b]) | (!(at(b) ^ best[b]) & gt);
        }
        for b in 0..width {
            best[b] = (gt & at(b)) | (!gt & best[b]);
        }
        for (k, bi) in best_i.iter_mut().enumerate() {
            if (c >> k) & 1 == 1 {
                *bi |= gt;
            } else {
                *bi &= !gt;
            }
        }
    }
    (best, best_i)
}

/// The compiled artifact: wire indices + const imm8 tables ONLY — no
/// weight buffer exists in the type (`f557_zero_weight_model` pins the
/// shape: O(gates) metadata bytes, not O(params) weight bytes).
#[derive(Clone)]
struct CompiledGateNet {
    wire_a: [[u8; WIDTH]; DEPTH],
    wire_b: [[u8; WIDTH]; DEPTH],
    wire_c: [[u8; WIDTH]; DEPTH],
    imm8: [[u8; WIDTH]; DEPTH],
    vote_wire: [[u8; VOTES]; N_OUT],
}

impl CompiledGateNet {
    /// Seeded random net: distinct wires per gate, a permutation for the
    /// vote wiring. Deterministic (the unseeded-RNG law).
    fn random(seed: u64) -> Self {
        let mut st = seed | 1;
        let mut wire_a = [[0u8; WIDTH]; DEPTH];
        let mut wire_b = [[0u8; WIDTH]; DEPTH];
        let mut wire_c = [[0u8; WIDTH]; DEPTH];
        let mut imm8 = [[0u8; WIDTH]; DEPTH];
        for l in 0..DEPTH {
            let fan_in = if l == 0 { N_IN } else { WIDTH };
            for g in 0..WIDTH {
                loop {
                    let a = (lcg(&mut st) as usize) % fan_in;
                    let b = (lcg(&mut st) as usize) % fan_in;
                    let c = (lcg(&mut st) as usize) % fan_in;
                    if a != b && b != c && a != c {
                        wire_a[l][g] = a as u8;
                        wire_b[l][g] = b as u8;
                        wire_c[l][g] = c as u8;
                        break;
                    }
                }
                imm8[l][g] = lcg(&mut st) as u8;
            }
        }
        // vote wiring: a permutation of the last layer's WIDTH gates —
        // exactly N_OUT * VOTES slots.
        let mut perm: Vec<u8> = (0..WIDTH as u8).collect();
        for i in (1..perm.len()).rev() {
            let j = (lcg(&mut st) as usize) % (i + 1);
            perm.swap(i, j);
        }
        let mut vote_wire = [[0u8; VOTES]; N_OUT];
        for c in 0..N_OUT {
            for v in 0..VOTES {
                vote_wire[c][v] = perm[c * VOTES + v];
            }
        }
        Self {
            wire_a,
            wire_b,
            wire_c,
            imm8,
            vote_wire,
        }
    }

    /// Pack raw per-sample input bytes into warp-tiled bit-planes:
    /// `in_words[feat` * `n_words` + w], lane = sample % LANES.
    fn pack(&self, x: &[u8], n_words: usize) -> Vec<u64> {
        let mut in_words = vec![0u64; N_IN * n_words];
        for (s, &byte) in x.iter().enumerate() {
            let w = s / LANES;
            let lane = s % LANES;
            for f in 0..N_IN {
                if (byte >> f) & 1 == 1 {
                    in_words[f * n_words + w] |= 1 << lane;
                }
            }
        }
        in_words
    }

    /// SWAR gate-graph: two register banks ping-pong through the layers.
    /// Returns the final layer's words: [gate * `n_words` + w].
    fn eval_swar(&self, in_words: &[u64], n_words: usize) -> Vec<u64> {
        let mut banks: [Vec<u64>; 2] = [
            vec![0u64; WIDTH * n_words],
            vec![0u64; WIDTH * n_words],
        ];
        // layer 0 reads the input planes (fan-in N_IN)
        {
            let dst = &mut banks[1];
            for g in 0..WIDTH {
                for w in 0..n_words {
                    let a = in_words[usize::from(self.wire_a[0][g]) * n_words + w];
                    let b = in_words[usize::from(self.wire_b[0][g]) * n_words + w];
                    let c = in_words[usize::from(self.wire_c[0][g]) * n_words + w];
                    dst[g * n_words + w] = lut3_word(a, b, c, self.imm8[0][g]);
                }
            }
        }
        for l in 1..DEPTH {
            let src_idx = l % 2;
            let (src, dst) = if src_idx == 0 {
                let (lo, hi) = banks.split_at_mut(1);
                (&lo[0], &mut hi[0])
            } else {
                let (lo, hi) = banks.split_at_mut(1);
                (&hi[0], &mut lo[0])
            };
            for g in 0..WIDTH {
                for w in 0..n_words {
                    let a = src[usize::from(self.wire_a[l][g]) * n_words + w];
                    let b = src[usize::from(self.wire_b[l][g]) * n_words + w];
                    let c = src[usize::from(self.wire_c[l][g]) * n_words + w];
                    dst[g * n_words + w] = lut3_word(a, b, c, self.imm8[l][g]);
                }
            }
        }
        let last = DEPTH % 2;
        banks[last].clone()
    }

    /// Vote words per class: [(c * VOTES + v) * `n_words` + w] from the
    /// final layer's gate words.
    fn vote_words(&self, final_words: &[u64], n_words: usize) -> Vec<u64> {
        let mut vw = vec![0u64; N_OUT * VOTES * n_words];
        for c in 0..N_OUT {
            for v in 0..VOTES {
                let gate = usize::from(self.vote_wire[c][v]);
                for w in 0..n_words {
                    vw[(c * VOTES + v) * n_words + w] = final_words[gate * n_words + w];
                }
            }
        }
        vw
    }

    /// Per-sample oracle: exact discrete forward + scalar vote counts.
    fn oracle(&self, x: &[u8]) -> (Vec<u8>, Vec<[u32; N_OUT]>) {
        let mut classes = Vec::with_capacity(x.len());
        let mut votes_all = Vec::with_capacity(x.len());
        for &byte in x {
            let mut h = [0u8; WIDTH];
            for l in 0..DEPTH {
                let mut hn = [0u8; WIDTH];
                for g in 0..WIDTH {
                    let a = if l == 0 {
                        (byte >> self.wire_a[l][g]) & 1
                    } else {
                        h[usize::from(self.wire_a[l][g])]
                    };
                    let b = if l == 0 {
                        (byte >> self.wire_b[l][g]) & 1
                    } else {
                        h[usize::from(self.wire_b[l][g])]
                    };
                    let c = if l == 0 {
                        (byte >> self.wire_c[l][g]) & 1
                    } else {
                        h[usize::from(self.wire_c[l][g])]
                    };
                    hn[g] = lut3(a, b, c, self.imm8[l][g]);
                }
                h = hn;
            }
            let mut votes = [0u32; N_OUT];
            let mut best = 0usize;
            let mut best_count = 0u32;
            for c in 0..N_OUT {
                let mut cnt = 0u32;
                for v in 0..VOTES {
                    cnt += u32::from(h[usize::from(self.vote_wire[c][v])]);
                }
                votes[c] = cnt;
                if cnt > best_count {
                    best_count = cnt;
                    best = c;
                }
            }
            classes.push(best as u8);
            votes_all.push(votes);
        }
        (classes, votes_all)
    }
}

/// ARM (a): the bit-sliced epilogue — per-class CSA + ripple add over
/// the branch groups, the bit-serial argmax, ONE unpack pass; the
/// per-class counts decode beside the argmax (the votes kernel half).
fn epilogue_bitsliced(
    vw: &[u64],
    n_words: usize,
    branches: usize,
    votes_per_branch: usize,
    out: &mut Vec<u8>,
    votes_out: &mut Vec<[u32; N_OUT]>,
) {
    out.clear();
    votes_out.clear();
    let slots = branches * votes_per_branch;
    for w in 0..n_words {
        let mut accs: Vec<Vec<u64>> = Vec::with_capacity(N_OUT);
        for c in 0..N_OUT {
            let mut acc: Vec<u64> = Vec::new();
            let mut prev = 0usize;
            for br in 0..branches {
                let mut cur: Vec<u64> = Vec::with_capacity(votes_per_branch);
                for v in 0..votes_per_branch {
                    cur.push(vw[(c * slots + br * votes_per_branch + v) * n_words + w]);
                }
                let val = popcount_bits(cur);
                add_into_acc(&mut acc, &val, prev, votes_per_branch);
                prev += votes_per_branch;
            }
            accs.push(acc);
        }
        let (_best, best_i) = argmax_bitsliced(&accs, N_OUT);
        for lane in 0..LANES {
            let mut cls = 0u8;
            for (k, bi) in best_i.iter().enumerate() {
                cls |= (((bi >> lane) & 1) as u8) << k;
            }
            out.push(cls);
            let mut row = [0u32; N_OUT];
            for (c, acc) in accs.iter().enumerate() {
                let mut cnt = 0u32;
                for (b, word) in acc.iter().enumerate() {
                    cnt += (((word >> lane) & 1) as u32) << b;
                }
                row[c] = cnt;
            }
            votes_out.push(row);
        }
    }
}

/// ARM (b): the realistic incumbent — the vote words are bit-sliced,
/// the epilogue de-transposes: per lane, extract, scalar count, scalar
/// argmax (first-index ties — the SAME tie law, honestly implemented).
fn argmax_per_lane(vw: &[u64], n_words: usize, slots_per_class: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(n_words * LANES);
    for w in 0..n_words {
        for lane in 0..LANES {
            let mut best = 0usize;
            let mut best_count: u32 = 0;
            for c in 0..N_OUT {
                let mut count: u32 = 0;
                for s in 0..slots_per_class {
                    let bits = vw[(c * slots_per_class + s) * n_words + w];
                    count += ((bits >> lane) & 1) as u32;
                }
                if count > best_count {
                    best_count = count;
                    best = c;
                }
            }
            out.push(best as u8);
        }
    }
    out
}

/// ARM (c): fully per-sample evaluation — scalar gates, scalar counts,
/// scalar argmax per sample.
fn per_sample_classes(net: &CompiledGateNet, x: &[u8]) -> Vec<u8> {
    let (classes, _votes) = net.oracle(x);
    classes
}

fn broadcast(a: u8, b: u8, c: u8) -> (u64, u64, u64) {
    let wa = if a == 1 { u64::MAX } else { 0 };
    let wb = if b == 1 { u64::MAX } else { 0 };
    let wc = if c == 1 { u64::MAX } else { 0 };
    (wa, wb, wc)
}

#[test]
fn f557_exhaustive() {
    // EVERY imm8 x EVERY 3-input combination, broadcast across all 64
    // lanes: the word form must equal the per-sample lookup on every
    // lane. This is the R2 inference-shape falsifier.
    for imm in 0..=255u8 {
        for m in 0..256u32 {
            let a = ((m >> 2) & 1) as u8;
            let b = ((m >> 1) & 1) as u8;
            let c = (m & 1) as u8;
            let per_sample = lut3(a, b, c, imm);
            let (wa, wb, wc) = broadcast(a, b, c);
            let word = lut3_word(wa, wb, wc, imm);
            for lane in 0..LANES {
                assert_eq!(
                    (word >> lane) & 1,
                    u64::from(per_sample),
                    "imm {imm} pattern {m} lane {lane}"
                );
            }
        }
    }
    // mixed-lane words: 64 draws of a random imm + random per-lane
    // patterns — the lanes need NOT agree for the word form to be exact.
    let mut st = 0x5555_5555_5555_5555u64;
    for _ in 0..64 {
        let imm = (lcg(&mut st) >> 32) as u8;
        let mut wa = 0u64;
        let mut wb = 0u64;
        let mut wc = 0u64;
        for lane in 0..LANES {
            let m = (lcg(&mut st) >> 40) as u32 & 7;
            wa |= u64::from((m >> 2) & 1) << lane;
            wb |= u64::from((m >> 1) & 1) << lane;
            wc |= u64::from(m & 1) << lane;
        }
        let word = lut3_word(wa, wb, wc, imm);
        for lane in 0..LANES {
            let a = ((wa >> lane) & 1) as u8;
            let b = ((wb >> lane) & 1) as u8;
            let c = ((wc >> lane) & 1) as u8;
            assert_eq!((word >> lane) & 1, u64::from(lut3(a, b, c, imm)));
        }
    }
}

#[test]
fn f557_snap() {
    let theta = [[0.5, -0.25, 1.0, -1.0, 0.0, 0.25, -0.5, 2.0]];
    let i1 = snap(&theta);
    let i2 = snap(&theta);
    assert_eq!(i1, i2, "the snap is deterministic");
    // theta > 0 at indices 0,2,5,7 (the 0.0 gate snaps to 0 — STRICT):
    // imm8 = 1 + 4 + 32 + 128 = 165.
    assert_eq!(i1[0], 0b1010_0101);
}

#[test]
fn f557_csa_unit() {
    // ALL 2^6 slot patterns, lane i carries pattern i: the tree decodes
    // exactly to popcount(i) per lane.
    let mut cur = vec![0u64; 6];
    for (slot, word) in cur.iter_mut().enumerate() {
        for lane in 0..LANES {
            if ((lane as u64) >> slot) & 1 == 1 {
                *word |= 1 << lane;
            }
        }
    }
    let out = popcount_bits(cur);
    for lane in 0..LANES {
        let mut decoded = 0u32;
        for (b, word) in out.iter().enumerate() {
            decoded |= (((word >> lane) & 1) as u32) << b;
        }
        assert_eq!(u64::from(decoded), u64::from((lane as u64).count_ones()));
    }
    // the ripple add: four branch groups of 6-bit counts — decode per
    // lane and compare against the scalar per-lane sums.
    let mut st = 0xC5A5_C5A5_C5A5_C5A5u64;
    let branches = 4usize;
    let mut acc: Vec<u64> = Vec::new();
    let mut prev = 0usize;
    let mut scalar_sums = [0u64; LANES];
    for _ in 0..branches {
        let mut cur = Vec::with_capacity(6);
        for _ in 0..6 {
            cur.push(lcg(&mut st));
        }
        for lane in 0..LANES {
            for word in &cur {
                scalar_sums[lane] += (word >> lane) & 1;
            }
        }
        let val = popcount_bits(cur);
        add_into_acc(&mut acc, &val, prev, 6);
        prev += 6;
    }
    for lane in 0..LANES {
        let mut decoded = 0u64;
        for (b, word) in acc.iter().enumerate() {
            decoded |= ((word >> lane) & 1) << b;
        }
        assert_eq!(decoded, scalar_sums[lane], "lane {lane}");
    }
}

#[test]
fn f557_pipeline_bitexact() {
    let net = CompiledGateNet::random(0xB557_0001);
    let mut st = 0xB557_0002u64;
    let n_samples = 8_192;
    let n_words = n_samples / LANES;
    let x: Vec<u8> = (0..n_samples).map(|_| (lcg(&mut st) & 0xFF) as u8).collect();

    let in_words = net.pack(&x, n_words);
    let final_words = net.eval_swar(&in_words, n_words);
    let vw = net.vote_words(&final_words, n_words);

    let mut classes_a = Vec::new();
    let mut votes_a = Vec::new();
    epilogue_bitsliced(&vw, n_words, 1, VOTES, &mut classes_a, &mut votes_a);

    let (classes_o, votes_o) = net.oracle(&x);

    assert_eq!(classes_a, classes_o, "class ids must match per sample");
    for (s, (a, o)) in votes_a.iter().zip(votes_o.iter()).enumerate() {
        assert_eq!(a, o, "sample {s} vote counts");
    }
}

#[test]
fn f557_tie() {
    // all vote words zero -> every class ties at 0 -> class 0 wins.
    let n_words = 2usize;
    let vw = vec![0u64; N_OUT * VOTES * n_words];
    let mut classes = Vec::new();
    let mut votes = Vec::new();
    epilogue_bitsliced(&vw, n_words, 1, VOTES, &mut classes, &mut votes);
    assert!(classes.iter().all(|&c| c == 0));

    // a stronger tie: classes 0,1,2 each hold ONE vote on lane 3 of
    // word 0 (three different vote slots), class 3 zero — the winner
    // must be class 0 (the earliest max), and per-lane independence
    // must hold (lane 5 all-zero ties to class 0 as well).
    let mut vw2 = vec![0u64; N_OUT * VOTES * n_words];
    let lane = 3u32;
    vw2[(0 * VOTES + 0) * n_words] |= 1 << lane;
    vw2[(VOTES + 1) * n_words] |= 1 << lane;
    vw2[(2 * VOTES + 2) * n_words] |= 1 << lane;
    let mut classes2 = Vec::new();
    let mut votes2 = Vec::new();
    epilogue_bitsliced(&vw2, n_words, 1, VOTES, &mut classes2, &mut votes2);
    assert_eq!(classes2[3], 0, "three-way tie resolves to the earlier class");
    assert_eq!(classes2[5], 0, "the all-zero lane ties to class 0");
    assert_eq!(votes2[3], [1, 1, 1, 0]);

    // arm (b) honors the same tie law on the same planted word.
    let classes_b = argmax_per_lane(&vw2, n_words, VOTES);
    assert_eq!(classes_b[3], 0);
    assert_eq!(classes_b[5], 0);
}

#[test]
fn f557_tamper() {
    // a single flipped imm8 bit is LOAD-BEARING: the vote words move
    // (the flip is observable), while the pipeline stays bit-exact with
    // its own tables — the imm8 bytes ARE the weights, and a wrong
    // table shifts results silently.
    let net = CompiledGateNet::random(0xB557_0003);
    let mut tampered = net.clone();
    tampered.imm8[1][3] ^= 0b0001_0000; // flip the m=4 pattern bit
    let all_inputs: Vec<u8> = (0..=255u8).collect();
    let n_words = 4usize; // 256 samples = 4 words of 64 lanes

    let clean_in = net.pack(&all_inputs, n_words);
    let clean_final = net.eval_swar(&clean_in, n_words);
    let clean_vw = net.vote_words(&clean_final, n_words);

    let tamp_in = tampered.pack(&all_inputs, n_words);
    let tamp_final = tampered.eval_swar(&tamp_in, n_words);
    let tamp_vw = tampered.vote_words(&tamp_final, n_words);

    assert_ne!(clean_vw, tamp_vw, "the flipped gate bit must be observable");
    // and each net's pipeline stays bit-exact with its OWN tables —
    // including the tampered one (the law is table-agnostic):
    for net_ref in [&net, &tampered] {
        let in_words = net_ref.pack(&all_inputs, n_words);
        let final_words = net_ref.eval_swar(&in_words, n_words);
        let vw = net_ref.vote_words(&final_words, n_words);
        let mut classes = Vec::new();
        let mut votes = Vec::new();
        epilogue_bitsliced(&vw, n_words, 1, VOTES, &mut classes, &mut votes);
        let (classes_o, votes_o) = net_ref.oracle(&all_inputs);
        assert_eq!(classes, classes_o);
        for (a, o) in votes.iter().zip(votes_o.iter()) {
            assert_eq!(a, o);
        }
    }
}

#[test]
fn f557_zero_weight_model() {
    // the artifact's size is O(gates) metadata bytes: 3 wire tables +
    // 1 imm8 table per layer, plus the vote permutation. No weight
    // buffer, no heap pointer fields (a Vec would make the struct
    // 3 words per field — the exact size pins the shape).
    let expect = DEPTH * WIDTH * 3 + DEPTH * WIDTH + N_OUT * VOTES;
    assert_eq!(std::mem::size_of::<CompiledGateNet>(), expect);
    assert_eq!(expect, 216);
}

#[test]
fn f557_threearm() {
    let net = CompiledGateNet::random(0xB557_0004);
    let mut st = 0xB557_0005u64;
    let n_samples = 65_536;
    let n_words = n_samples / LANES;
    let x: Vec<u8> = (0..n_samples).map(|_| (lcg(&mut st) & 0xFF) as u8).collect();

    // ── correctness first: arms a/b/oracle agree on the net shape ──
    let in_words = net.pack(&x, n_words);
    let final_words = net.eval_swar(&in_words, n_words);
    let vw = net.vote_words(&final_words, n_words);
    let mut classes_a = Vec::new();
    let mut votes_a = Vec::new();
    epilogue_bitsliced(&vw, n_words, 1, VOTES, &mut classes_a, &mut votes_a);
    let classes_b = argmax_per_lane(&vw, n_words, VOTES);
    let (classes_o, _votes_o) = net.oracle(&x);
    assert_eq!(classes_a, classes_o, "arm (a) vs oracle (net shape)");
    assert_eq!(classes_b, classes_o, "arm (b) vs oracle (net shape)");
    let classes_c = per_sample_classes(&net, &x);
    assert_eq!(classes_c, classes_o, "arm (c) vs oracle");

    // ── the timing cell: the REALISTIC vote shape — 8 classes x 24
    //    vote slots (4 branch groups x 6 votes), seeded synthetic vote
    //    words; both arms must AGREE here too before anything times. ──
    const SLOTS: usize = 24;
    const BRANCHES: usize = 4;
    let mut synth = vec![0u64; N_OUT * SLOTS * n_words];
    for word in &mut synth {
        *word = lcg(&mut st);
    }
    let mut cls_syn_a = Vec::new();
    let mut votes_syn = Vec::new();
    epilogue_bitsliced(&synth, n_words, BRANCHES, 6, &mut cls_syn_a, &mut votes_syn);
    let cls_syn_b = argmax_per_lane(&synth, n_words, SLOTS);
    assert_eq!(cls_syn_a, cls_syn_b, "arms a/b must agree on the timing shape");

    // coarse, allocation-inclusive, best-of-5 — the DECISION INPUT, not
    // the record; the falsifier is adjudicated from these numbers.
    let iters = 5usize;
    let mut best_a = u128::MAX;
    let mut best_b = u128::MAX;
    for _ in 0..iters {
        let t = Instant::now();
        {
            let mut out = Vec::new();
            let mut vt = Vec::new();
            epilogue_bitsliced(&synth, n_words, BRANCHES, 6, &mut out, &mut vt);
            black_box(&out);
            black_box(&vt);
        }
        best_a = best_a.min(t.elapsed().as_nanos());
        let t = Instant::now();
        {
            let out = argmax_per_lane(&synth, n_words, SLOTS);
            black_box(&out);
        }
        best_b = best_b.min(t.elapsed().as_nanos());
    }
    let ns_a = best_a / n_samples as u128;
    let ns_b = best_b / n_samples as u128;
    println!("arm (a) bit-sliced epilogue : {ns_a} ns/sample (best of {iters}, 24-slot shape)");
    println!("arm (b) per-lane incumbent  : {ns_b} ns/sample (best of {iters}, 24-slot shape)");
    println!(
        "DECISION INPUT: a={} b={} -> falsifier fires (rule dies to a B83 face): {}",
        ns_a,
        ns_b,
        ns_a <= ns_b
    );
}
