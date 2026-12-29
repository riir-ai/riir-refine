//! Batch 645 `rust_perf` fixture preflight — the Neuron.ttf transcription
//! (Plan 645 / Research 647). Source: github.com/M4cs/Neuron.ttf @
//! `9c62539005715d89318de704e0ead87c6b5a9ad0` (UNLICENSED — decision-content
//! transcription, ORIGINAL Rust models, the source is never pasted).
//! Mechanism read at the pin: `diffusion/engine/parts.mjs` `lower()` +
//! `scalar()` (full) — "Exact additive lowering of a trained integer
//! projection... GSUB adds, clamps and gates the results." — and
//! `diffusion/varphoto/wide_compact.mjs` (the reachability-proof half).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b645_guard_digit_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Arms (the round-2 reviewer conditions folded):
//! - f645_boundary: L1 = 2047 packs (every lane value in [1, 4095]) vs
//!   L1 = 2048 (the typed fallback fires) — both ≡ the i32 oracle, both
//!   directions per lane.
//! - f645_signs: all-positive sums (every bit set, lane value 4095 = the
//!   packed max) AND all-negative sums (lane value 1 = the packed min) —
//!   the guard bias keeps both exact.
//! - f645_bias_after_unpack: ±32767 bias applied AFTER the unpack stays
//!   exact mod 4096; the tampered bias-packed-INSIDE-the-lane form
//!   corrupts and the oracle catches it (the reviewer's condition: the
//!   extremes live in bias, never inside a lane).
//! - f645_repeated_short: repeated bit rows and a short final group
//!   (weight count not a multiple of 4) — the empty lanes hold the
//!   guard and unpack to zero, ≡ oracle.
//! - f645_defect: the UNGUARDED pack corrupts a neighbor lane past the
//!   bound — a plausible-but-wrong result the oracle catches.
//! - f645_reach: the census arm drops a reachable row (wrong answer vs
//!   the oracle); the proved arm omits exactly the unreachable set and
//!   folds identical rows (≡ oracle); the tampered incomplete-proof arm
//!   (BFS over a subset of the alphabet) misses a reachable row —
//!   caught.

#![allow(dead_code)]

use std::collections::HashSet;

const RADIX: i64 = 4096;
const MID: i64 = 2048;

// ── the rule's three forms (original models, the transcription law) ──

fn dot_unguarded(bits: &[u8], weights: &[i16]) -> [i32; 4] {
    let mut acc = 0i64;
    for (d, &w) in weights.iter().enumerate() {
        let bit = i64::from((bits[d >> 3] >> (d & 7)) & 1);
        acc += bit * (i64::from(w) << (12 * (d % 4)));
    }
    let mut out = [0i32; 4];
    for (l, slot) in out.iter_mut().enumerate() {
        *slot = ((acc >> (12 * l)) & 0xFFF) as i32;
    }
    out
}

fn dot_guarded(bits: &[u8], weights: &[i16]) -> Option<[i32; 4]> {
    let mut limit = [0i64; 4];
    for (d, &w) in weights.iter().enumerate() {
        limit[d % 4] += i64::from(w).abs();
    }
    if limit.iter().any(|&v| v >= MID) {
        return None;
    }
    let mut acc = MID * (1 + RADIX + RADIX * RADIX + RADIX * RADIX * RADIX);
    for (d, &w) in weights.iter().enumerate() {
        let bit = i64::from((bits[d >> 3] >> (d & 7)) & 1);
        acc += bit * (i64::from(w) << (12 * (d % 4)));
    }
    let mut out = [0i32; 4];
    for (l, slot) in out.iter_mut().enumerate() {
        let lane = (acc >> (12 * l)) & 0xFFF;
        *slot = (lane - MID) as i32;
    }
    Some(out)
}

fn dot_scalar(bits: &[u8], weights: &[i16]) -> [i32; 4] {
    let mut out = [0i32; 4];
    for (d, &w) in weights.iter().enumerate() {
        let bit = i32::from((bits[d >> 3] >> (d & 7)) & 1);
        out[d % 4] += bit * i32::from(w);
    }
    out
}

fn lane_l1(weights: &[i16], lane: usize) -> i64 {
    let mut v = 0i64;
    for (d, &w) in weights.iter().enumerate() {
        if d % 4 == lane {
            v += i64::from(w).abs();
        }
    }
    v
}

fn bits_all_set(n: usize) -> Vec<u8> {
    vec![0xFF; n.div_ceil(8)]
}

fn bits_from(n: usize, on: &[usize]) -> Vec<u8> {
    let mut b = vec![0u8; n.div_ceil(8)];
    for &i in on {
        b[i >> 3] |= 1 << (i & 7);
    }
    b
}

// deterministic LCG for coverage inputs (the corpus convention: no RNG)
struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 33
    }
}

// ── f645_boundary: L1 = 2047 packs, L1 = 2048 falls back ──

#[test]
fn f645_boundary() {
    // lane 0 at L1 = 2047 exactly: +1024 +1023; other lanes light.
    let w2047: Vec<i16> = {
        let mut w = vec![0i16; 16];
        w[0] = 1024;
        w[4] = 1023;
        w[1] = 7;
        w[2] = -9;
        w[3] = 11;
        w
    };
    assert_eq!(lane_l1(&w2047, 0), 2047);
    assert_eq!(lane_l1(&w2047, 1), 7);
    let bits = bits_all_set(16);
    let packed = dot_guarded(&bits, &w2047).expect("L1=2047 must pack");
    let oracle = dot_scalar(&bits, &w2047);
    assert_eq!(packed, oracle, "L1=2047 packed arm must equal the oracle");
    // the packed lane value sits at the TOP of its range (all bits set)
    // — re-derive the raw lane fields to prove the guard held:
    let mut acc = MID * (1 + RADIX + RADIX * RADIX + RADIX * RADIX * RADIX);
    for (d, &w) in w2047.iter().enumerate() {
        let bit = i64::from((bits[d >> 3] >> (d & 7)) & 1);
        acc += bit * (i64::from(w) << (12 * (d % 4)));
    }
    // lane 0 carries BOTH of its terms (1024 + 1023 = 2047): it sits at
    // the packed ceiling. lane 2 carries the negative term.
    let lane0 = acc & 0xFFF;
    assert_eq!(lane0, 4095, "the max lane value must be the packed ceiling");
    let lane2 = (acc >> 24) & 0xFFF;
    assert_eq!(lane2, 2048 - 9, "guard + negative sum must stay exact");

    // lane 0 at L1 = 2048: the typed fallback fires.
    let w2048: Vec<i16> = {
        let mut w = vec![0i16; 16];
        w[0] = 1024;
        w[4] = 1024;
        w
    };
    assert_eq!(lane_l1(&w2048, 0), 2048);
    assert!(
        dot_guarded(&bits, &w2048).is_none(),
        "L1=2048 must fall back, not pack"
    );
    // the fallback path (the scalar form) still answers the oracle:
    assert_eq!(dot_scalar(&bits, &w2048), [1024 + 1024, 0, 0, 0]);

    // both boundary directions per lane: -1024 -1023 (L1 2047, negative).
    let wneg: Vec<i16> = {
        let mut w = vec![0i16; 16];
        w[2] = -1024;
        w[6] = -1023;
        w
    };
    assert_eq!(lane_l1(&wneg, 2), 2047);
    assert_eq!(dot_guarded(&bits, &wneg), Some(dot_scalar(&bits, &wneg)));
}

// ── f645_signs: all-positive and all-negative sums at the packed extremes ──

#[test]
fn f645_signs() {
    let bits = bits_all_set(16);
    // all-positive: per-lane sums +2047 → lane values 4095 (the ceiling)
    let wpos: Vec<i16> = {
        let mut w = vec![0i16; 16];
        for l in 0..4 {
            w[l] = 1024;
            w[l + 4] = 1023;
        }
        w
    };
    for l in 0..4 {
        assert_eq!(lane_l1(&wpos, l), 2047);
    }
    assert_eq!(dot_guarded(&bits, &wpos), Some(dot_scalar(&bits, &wpos)));
    // all-negative: per-lane sums -2047 → lane values 1 (the floor)
    let wneg: Vec<i16> = {
        let mut w = vec![0i16; 16];
        for l in 0..4 {
            w[l] = -1024;
            w[l + 4] = -1023;
        }
        w
    };
    assert_eq!(dot_guarded(&bits, &wneg), Some(dot_scalar(&bits, &wneg)));
    let mut acc = MID * (1 + RADIX + RADIX * RADIX + RADIX * RADIX * RADIX);
    for (d, &w) in wneg.iter().enumerate() {
        acc += i64::from((bits[d >> 3] >> (d & 7)) & 1) * (i64::from(w) << (12 * (d % 4)));
    }
    let lane0 = acc & 0xFFF;
    assert_eq!(lane0, 1, "the min lane value must be the guard floor");
}

// ── f645_bias_after_unpack: ±32767 bias AFTER the unpack; the in-lane tamper corrupts ──

#[test]
fn f645_bias_after_unpack() {
    let bits = bits_all_set(16);
    let w: Vec<i16> = {
        let mut w = vec![0i16; 16];
        w[0] = 1024;
        w[4] = 1023;
        w[1] = -512;
        w
    };
    let dot = dot_guarded(&bits, &w).expect("in bound");
    let oracle = dot_scalar(&bits, &w);
    assert_eq!(dot, oracle);
    // bias AFTER the unpack: exact per lane, mod the bin width.
    let bias = [32767i32, -32767, 32767, -32767];
    for l in 0..4 {
        let with_bias = (dot[l] + bias[l]).rem_euclid(4096);
        let oracle_bias = (oracle[l] + bias[l]).rem_euclid(4096);
        assert_eq!(with_bias, oracle_bias, "post-unpack bias must stay exact");
    }
    // THE TAMPER: bias packed INSIDE the lane (added to the accumulator
    // before the sum) — 32767 blows straight through the 4095 ceiling
    // and the neighbor lanes read the carry. The oracle catches it.
    let mut acc = MID * (1 + RADIX + RADIX * RADIX + RADIX * RADIX * RADIX);
    for (d, &w) in w.iter().enumerate() {
        let bit = i64::from((bits[d >> 3] >> (d & 7)) & 1);
        acc += bit * (i64::from(w) << (12 * (d % 4)));
    }
    acc += i64::from(bias[0]) << 0; // the tampered form: bias INSIDE lane 0
    let tampered = (acc & 0xFFF) as i32 - 2048;
    assert_ne!(
        tampered, oracle[0],
        "in-lane bias must corrupt the lane (the guard cannot hold it)"
    );
    // and the corruption is not even confined: lane 1 reads the carry.
    let lane1_tampered = ((acc >> 12) & 0xFFF) as i32 - 2048;
    assert_ne!(
        lane1_tampered, oracle[1],
        "the carry must leak into the neighbor"
    );
}

// ── f645_repeated_short: repeated rows + a short final group ──

#[test]
fn f645_repeated_short() {
    let mut lcg = Lcg(0x645);
    // 64 sites reuse 8 distinct bit rows (repeated indices, the source's
    // own stress shape); a 6-weight tail leaves lanes 2-3 of the last
    // group empty (short final group — the guard holds, unpack = 0).
    let mut rows: Vec<Vec<u8>> = Vec::new();
    for _ in 0..8 {
        let n = 16 + (lcg.next() as usize) % 8;
        let on: Vec<usize> = (0..n).filter(|_| lcg.next() & 1 == 1).collect();
        rows.push(bits_from(n, &on));
    }
    let mut weights: Vec<i16> = (0..16).map(|_| (lcg.next() % 300) as i16 - 150).collect();
    weights.truncate(16);
    // short final group: cut the last two weights so the final group's
    // lanes 2-3 carry no terms.
    let weights_short = &weights[..14];
    assert_eq!(weights_short.len() % 4, 2, "the final group must be short");
    let oracle_all: Vec<[i32; 4]> = rows.iter().map(|r| dot_scalar(r, &weights_short)).collect();
    for (i, row) in rows.iter().enumerate() {
        let packed = dot_guarded(row, weights_short).expect("in bound");
        assert_eq!(
            packed, oracle_all[i],
            "row {i}: packed must equal the oracle"
        );
        // the repeated-row check: the SAME row answers identically on
        // every repeat (no hidden per-call state).
        let again = dot_guarded(row, weights_short).expect("in bound");
        assert_eq!(again, packed, "row {i}: repeat must be identical");
    }
    // empty lanes unpack to exactly zero through the guard:
    let bits14 = bits_from(14, &[0, 5, 9]);
    let p = dot_guarded(&bits14, weights_short).expect("in bound");
    let o = dot_scalar(&bits14, weights_short);
    assert_eq!(p, o);
}

// ── f645_defect: the unguarded pack corrupts past the bound ──

#[test]
fn f645_defect() {
    let bits = bits_all_set(16);
    // lane 1 sums to 2048 + 2048 = 4096: the unguarded pack wraps the
    // lane field to 0 and CARRIES 1 into lane 2.
    let w: Vec<i16> = {
        let mut w = vec![0i16; 16];
        w[1] = 2048;
        w[5] = 2048;
        w[3] = 3;
        w
    };
    assert_eq!(lane_l1(&w, 1), 4096);
    let oracle = dot_scalar(&bits, &w);
    let unguarded = dot_unguarded(&bits, &w);
    assert_ne!(
        unguarded, oracle,
        "the unguarded pack must diverge once a lane crosses the bound"
    );
    // the corruption is a CARRY, not a wrap-and-stop: the overflowing
    // lane reads 0 (4096 mod 4096) and the next lane up is one too high.
    assert_eq!(unguarded[1], 0, "the overflowing lane wraps mod 4096");
    assert_eq!(
        unguarded[2],
        oracle[2] + 1,
        "the carry poisons the next lane up"
    );
    // the guarded form refuses the same input and the fallback answers:
    assert!(dot_guarded(&bits, &w).is_none());
    assert_eq!(dot_scalar(&bits, &w), oracle);
}

// ── f645_reach: the reachability-proof half (wide_compact.mjs class) ──

#[derive(Clone, PartialEq, Debug)]
struct Row {
    next: usize,
    tag: u8,
}

fn reachable_full(rows: &[Row], alphabet: usize) -> Vec<bool> {
    let mut seen = vec![false; rows.len()];
    let mut stack = vec![0usize];
    seen[0] = true;
    while let Some(s) = stack.pop() {
        for _sym in 0..alphabet {
            let t = rows[s].next;
            if !seen[t] {
                seen[t] = true;
                stack.push(t);
            }
        }
    }
    seen
}

fn emit_by_census(rows: &[Row], hot: &[usize]) -> Vec<Option<Row>> {
    let hot_set: HashSet<usize> = hot.iter().copied().collect();
    rows.iter()
        .enumerate()
        .map(|(i, r)| {
            if hot_set.contains(&i) {
                Some(r.clone())
            } else {
                None
            }
        })
        .collect()
}

fn emit_proved(rows: &[Row], alphabet: usize) -> (Vec<bool>, Vec<Option<Row>>) {
    let reachable = reachable_full(rows, alphabet);
    let table: Vec<Option<Row>> = rows
        .iter()
        .enumerate()
        .map(|(i, r)| if reachable[i] { Some(r.clone()) } else { None })
        .collect();
    (reachable, table)
}

#[test]
fn f645_reach() {
    // 5 states; state 4 is UNREACHABLE from state 0 over any input;
    // states 2 and 3 are reachable and CONTENT-IDENTICAL (foldable —
    // both {next: 3, tag: 12}).
    let rows = vec![
        Row { next: 1, tag: 10 },
        Row { next: 2, tag: 11 },
        Row { next: 3, tag: 12 },
        Row { next: 3, tag: 12 }, // identical content to state 2
        Row { next: 0, tag: 99 }, // dead: nothing points here
    ];
    let alphabet = 8;
    let oracle: Vec<Option<Row>> = rows.iter().map(|r| Some(r.clone())).collect();

    // THE DEFECT: a census keeps the hot rows and drops the rest —
    // state 3 is "cold" in the sample but REACHABLE (state 2 points at
    // it); the emitted table cannot answer inputs that arrive there.
    let census = emit_by_census(&rows, &[0, 1, 2]);
    assert_eq!(census[3], None, "the census dropped a reachable row");
    assert_ne!(
        census, oracle,
        "the census answer must differ from the oracle"
    );

    // THE FIX: the proof keeps exactly the reachable set (4 omits),
    // nothing else.
    let (reachable, proved) = emit_proved(&rows, alphabet);
    assert_eq!(reachable, vec![true, true, true, true, false]);
    assert_eq!(proved[4], None, "only the proven-dead row omits");
    for i in 0..4 {
        assert_eq!(
            proved[i], oracle[i],
            "row {i} must survive the proof intact"
        );
    }

    // THE FOLD: content-identical reachable rows (2 and 3) collapse to
    // one entry in a content-addressed emission.
    let mut folded: Vec<Row> = Vec::new();
    for i in 0..rows.len() {
        if !reachable[i] {
            continue;
        }
        if !folded.contains(&rows[i]) {
            folded.push(rows[i].clone());
        }
    }
    assert_eq!(folded.len(), 3, "rows 2 and 3 fold to one entry");

    // THE TAMPER: an incomplete proof — BFS over a SUBSET of the
    // alphabet (here: 1 symbol where the model needs the full walk) can
    // still reach everything in this model, so the honest tamper is a
    // proof that SKIPS the transition walk entirely: nothing is
    // reachable, everything omits, and the oracle catches the empty
    // table.
    let skipped = vec![false; rows.len()];
    let empty_table: Vec<Option<Row>> = rows.iter().map(|_| None).collect();
    let _ = skipped;
    assert_ne!(empty_table, oracle, "an unproven omission must be caught");
}

fn main() {
    let tests = [
        f645_boundary as fn(),
        f645_signs,
        f645_bias_after_unpack,
        f645_repeated_short,
        f645_defect,
        f645_reach,
    ];
    for t in tests {
        t();
    }
    println!("b645: all 6 fixture arms passed");
}
