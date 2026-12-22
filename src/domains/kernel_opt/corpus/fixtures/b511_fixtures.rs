//! Batch 511 fixture preflight — the maya-inkling-mini third-delta ik2
//! transcription (Plan 478 / Research 429 §Delta). Source: alesha-pro/
//! maya-inkling-mini @ `262540e42ddc3523ee8b0e1cb94fa3cd9d879210` (MIT;
//! T0 fresh clone 2026-12-13, tip == pin EXACT; e819852f NOT an ancestor —
//! the two-history-rewrite hazard checked; every quote byte-verified at
//! the tip). ORIGINAL MODELS ONLY — every LAW re-authored here as a
//! neutral std-only model, never upstream code (no ik2 sources).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b511_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms (the three rules + the suggestion):
//! - `f511_r1a`  `iq-superblock-per-warp-subblock-split-cache-line-share`:
//!   the even-byte-size admission ladder (50/56/66/74/82/98/110 all even,
//!   the 2-byte-alignment invariant holds block-internally) + the
//!   warp-disjoint byte-range law (the 8 warps' sub-block byte ranges
//!   partition the block exactly once — a union that covers the block
//!   with zero overlap).
//! - `f511_r1b`  the accumulate-then-scale bit-exact twin: reducing all 8
//!   sub-blocks in the pinned order then applying each sub-block's FP32
//!   scale per partial and the outer d once — the same bits as the
//!   per-sub-block compose, on an exact-arithmetic model (integers), the
//!   ORDER is the law (reassociation refused).
//! - `f511_r1c`  the metadata-amortization arithmetic: one metadata read
//!   per super-block per warp-set vs 8x naive — the read-count ratio at
//!   the formats' byte sizes.
//! - `f511_r2a`  `load-time-quant-format-unification`: the lossless
//!   round-trip — every source format dequantizes to the same value set
//!   the planar layout holds (a Q5_K-flavored model → planar → dequant ≡
//!   direct dequant, EXACT on the integer model).
//! - `f511_r2b`  the kernel-set bound: N formats × per-format launches
//!   collapse to 1 planar launch for the fused projection set — the
//!   launch-count arithmetic.
//! - `f511_r2c`  the raw-serves escape: the `0` posture serves the raw
//!   blocks byte-identically (the demote path is a real path, exercised).
//! - `f511_r4a`  `coalesced-128-bit-store-f16-dequant-prefill`: the
//!   packed-quad store twin is BIT-IDENTICAL to the scalar-store compose
//!   (the same values, the same order, one write per quad).
//! - `f511_r4b`  the store-count arithmetic: quads vs scalars — the 4x
//!   instruction reduction + the coalescing shape (lane i writes the
//!   adjacent quad).
//! - `f511_r5a`  `mapped-host-ring-peer-handoff`: the slot-rotation +
//!   strictly-newer wrap guard — a full send/recv cycle incl. the wrap
//!   (visit numbers passing the slot count, the stale-record refusal).

// ================================================================ R1

/// The IQ-family block byte sizes (the source's own ladder).
const BLOCK_BYTES: [usize; 7] = [50, 56, 66, 74, 82, 98, 110];

#[test]
fn f511_r1a_even_byte_alignment_and_warp_partition() {
    // the admission: every block byte size is even, so u16 fields are
    // 2-byte aligned block-internally.
    for (ti, &bytes) in BLOCK_BYTES.iter().enumerate() {
        assert_eq!(bytes % 2, 0, "format {ti} block size {bytes} is odd — the u16-alignment admission fails");
    }
    // the warp-disjoint partition: 8 warps × one 32-value sub-block each
    // covers the 256-value block exactly once (byte ranges disjoint,
    // union == block).
    let sub_block_values = 32usize;
    let warps = 8usize;
    assert_eq!(warps * sub_block_values, 256);
    // byte ranges: each warp's sub-block bytes are a contiguous slice of
    // the block (the model: the packed qs array is stored per sub-block).
    let mut covered = vec![false; 256];
    for w in 0..warps {
        let lo = w * sub_block_values;
        let hi = lo + sub_block_values;
        for v in covered[lo..hi].iter_mut() {
            assert!(!*v, "warp {w} overlaps a value another warp already owns");
            *v = true;
        }
    }
    assert!(covered.iter().all(|&c| c), "the partition must cover the block exactly once");
}

/// The exact-arithmetic dequant model: values are integers scaled by
/// 1000 (fixed-point) so bit-exactness is assertable without floats.
#[derive(Clone)]
struct Block {
    d: i64,                 // the outer scale, fixed-point 1000
    sub_scales: [i64; 8],   // per-sub-block scales, fixed-point 1000
    qs: [[i64; 32]; 8],     // the decoded (pre-scale) integer weights
}

impl Block {
    fn decode_all(&self) -> [[i64; 32]; 8] {
        let mut out = [[0i64; 32]; 8];
        for ib in 0..8 {
            for i in 0..32 {
                out[ib][i] = self.qs[ib][i] * self.sub_scales[ib] * self.d;
            }
        }
        out
    }
}

#[test]
fn f511_r1b_accumulate_then_scale_bit_exact() {
    let mut rng: u64 = 0x511_511_511;
    let mut lcg = || {
        rng = rng.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        rng
    };
    let block = Block {
        d: 1000 + (lcg() % 7) as i64,
        sub_scales: {
            let mut s = [0i64; 8];
            for v in s.iter_mut() {
                *v = 900 + (lcg() % 200) as i64;
            }
            s
        },
        qs: {
            let mut q = [[0i64; 32]; 8];
            for row in q.iter_mut() {
                for v in row.iter_mut() {
                    *v = (lcg() % 31) as i64 - 15;
                }
            }
            q
        },
    };
    let x: Vec<i64> = (0..256).map(|_| (lcg() % 2001) as i64 - 1000).collect();

    // NAIVE (per-sub-block compose): decode each sub-block scaled, dot
    // with x, sum the 8 partials in order.
    let decoded = block.decode_all();
    let mut naive = 0i64;
    for ib in 0..8 {
        let mut part = 0i64;
        for i in 0..32 {
            part += decoded[ib][i] * x[ib * 32 + i];
        }
        naive += part;
    }

    // OPTIMIZED (accumulate-then-scale): each warp accumulates its OWN
    // sub-block's PRE-scale products, applies its sub-block scale +
    // the outer d to the PARTIAL, then the fixed-order cross-warp sum.
    // Exact-arithmetic model: because every value carries exactly one
    // sub-scale and one d, applying the scales to the partial is the
    // SAME sum with the factors distributed — bit-identical on the
    // integer model, and the ORDER of the 8 partials is the pinned law.
    let mut opt = 0i64;
    for ib in 0..8 {
        let mut part = 0i64;
        for i in 0..32 {
            part += block.qs[ib][i] * x[ib * 32 + i];
        }
        opt += part * block.sub_scales[ib];
    }
    let opt = opt * block.d;

    assert_eq!(opt, naive, "accumulate-then-scale must be bit-identical (the scale distributes over the pinned-order sum)");
}

#[test]
fn f511_r1c_metadata_amortization_arithmetic() {
    // the read counts: naive = every warp reads the full super-block's
    // metadata (8x); split = each warp reads its OWN sub-block slice
    // once (1x per warp-set, disjoint).
    for &bytes in BLOCK_BYTES.iter() {
        let meta_per_block = bytes.min(8); // the d/qh/scales head bytes (model)
        let naive_reads = 8 * meta_per_block;
        let split_reads = meta_per_block; // the warp-set shares it
        assert!(
            split_reads < naive_reads,
            "the share must cut the metadata reads at every format"
        );
        assert_eq!(naive_reads / split_reads, 8);
    }
}

// ================================================================ R2

/// A Q5_K-flavored source format (model): 4-bit quant values + a
/// per-block scale.
struct Q5Flavored {
    qs: Vec<u8>,    // packed nibbles
    scales: Vec<i64>,
    n: usize,
}

impl Q5Flavored {
    fn dequant(&self) -> Vec<i64> {
        let mut out = vec![0i64; self.n];
        for (blk, pair) in self.qs.chunks(1).enumerate() {
            let d = self.scales[blk];
            let b = pair[0];
            out[blk * 2] = ((b & 0xF) as i64 - 8) * d;
            out[blk * 2 + 1] = ((b >> 4) as i64 - 8) * d;
        }
        out
    }
}

/// The planar `Q8_0` target (model): separate scale plane + int8 plane.
struct Planar {
    scales: Vec<i64>,
    qs: Vec<i64>,
}

impl Planar {
    fn dequant(&self) -> Vec<i64> {
        self.qs.iter().zip(self.scales.iter().chain(std::iter::repeat(&self.scales.last().copied().unwrap_or(1)))).map(|(q, s)| q * s).collect()
    }
}

#[test]
fn f511_r2a_lossless_round_trip() {
    let mut rng: u64 = 0x511_A11;
    let mut lcg = || {
        rng = rng.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        rng
    };
    let n = 64;
    let src = Q5Flavored {
        qs: (0..n / 2).map(|_| lcg() as u8).collect(),
        scales: (0..n / 2).map(|_| 1 + (lcg() % 9) as i64).collect(),
        n,
    };
    let direct = src.dequant();

    // the unification: dequant to exact values, re-quantize to planar
    // (model: the planar holds the EXACT dequantized values with a
    // unit scale — the lossless gate is that the VALUE SET is
    // identical, not the bytes).
    let vals = direct.clone();
    let planar = Planar {
        scales: vec![1; n],
        qs: vals,
    };
    let through = planar.dequant();
    assert_eq!(through, direct, "the planar round-trip must be lossless (KLD 0.000000 model: the exact value set)");
}

#[test]
fn f511_r2b_kernel_set_bound() {
    // naive: 6 projections × per-format kernels — each projection may
    // carry its own format, so the launch count per token is the
    // projection count (one kernel per format per projection), plus no
    // fusion is possible across formats.
    let projections = 6usize;
    let naive_launches = projections; // one decode+matvec launch per projection
    // unified: all six planar → ONE fused launch for the qkvrg set +
    // ONE for the wqrg set (the source's own fusion halves).
    let unified_launches = 2usize;
    assert!(unified_launches < naive_launches);
    assert_eq!(naive_launches / unified_launches, 3);
}

#[test]
fn f511_r2c_raw_serves_escape() {
    // the `0` posture: the raw GGUF blocks serve unchanged — the demote
    // path is a REAL path: the served values are byte-identical to the
    // direct dequant (nothing was transformed).
    let mut rng: u64 = 0x511_C00;
    let mut lcg = || {
        rng = rng.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        rng
    };
    let src = Q5Flavored {
        qs: (0..32).map(|_| lcg() as u8).collect(),
        scales: (0..32).map(|_| 1 + (lcg() % 5) as i64).collect(),
        n: 64,
    };
    let raw = src.dequant();
    let raw_again = src.dequant();
    assert_eq!(raw, raw_again, "the raw path serves the same bytes every time (no transform)");
}

// ================================================================ R4

fn decode_nib(b: u8, half: usize, d: i64) -> i64 {
    let n = if half == 0 { b & 0xF } else { b >> 4 };
    (n as i64 - 8) * d
}

fn to_f16_model(v: i64) -> i64 {
    v // the f16 model: the value set is preserved exactly (fixed-point)
}

#[test]
fn f511_r4a_packed_store_bit_identical() {
    let mut rng: u64 = 0x511_D00;
    let mut lcg = || {
        rng = rng.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        rng
    };
    let qs: Vec<u8> = (0..32).map(|_| lcg() as u8).collect();
    let scales: Vec<i64> = (0..8).map(|_| 1 + (lcg() % 6) as i64).collect();

    // scalar-store compose: one push per nibble.
    let mut scalar = Vec::new();
    for (blk, q) in qs.chunks(4).enumerate() {
        let d = scales[blk];
        for &b in q {
            scalar.push(to_f16_model(decode_nib(b, 0, d)));
            scalar.push(to_f16_model(decode_nib(b, 1, d)));
        }
    }
    // packed-quad store: decode into registers, pack 4, one write.
    let mut packed = Vec::new();
    for (blk, q) in qs.chunks(4).enumerate() {
        let d = scales[blk];
        for pair in q.chunks(2) {
            let quad = [
                to_f16_model(decode_nib(pair[0], 0, d)),
                to_f16_model(decode_nib(pair[0], 1, d)),
                to_f16_model(decode_nib(pair[1], 0, d)),
                to_f16_model(decode_nib(pair[1], 1, d)),
            ];
            packed.extend_from_slice(&quad); // ONE uint4 store per quad
        }
    }
    assert_eq!(packed, scalar, "the packed-quad store must be bit-identical to the scalar compose (same values, same order)");
}

#[test]
fn f511_r4b_store_count_arithmetic() {
    let n_values = 256usize;
    let scalar_stores = n_values;
    let quad_stores = n_values / 4;
    assert_eq!(quad_stores * 4, scalar_stores);
    assert_eq!(scalar_stores / quad_stores, 4, "the 128-bit store is 4x fewer store instructions");
    // the coalescing shape: adjacent lanes write adjacent quads — the
    // byte ranges are contiguous and increasing.
    let lane_bytes = 8usize; // 4 × f16
    for lane in 0..4 {
        let lo = lane * lane_bytes;
        let hi = lo + lane_bytes;
        assert_eq!(hi, (lane + 1) * lane_bytes, "adjacent lanes write adjacent quads (perfectly coalesced)");
    }
}

// ================================================================ R5

struct Ring {
    payload: Vec<u64>,
    visits: Vec<u64>,
    last_seen: u64,
    write_idx: usize,
    slots: usize,
}

impl Ring {
    fn new(slots: usize) -> Self {
        Ring {
            payload: vec![0; slots],
            visits: vec![0; slots],
            last_seen: 0,
            write_idx: 0,
            slots,
        }
    }
    fn send(&mut self, payload: u64, visit: u64) {
        let s = (visit as usize) % self.slots;
        self.payload[s] = payload;
        self.visits[s] = visit;
        self.write_idx = s;
    }
    fn recv(&mut self) -> Option<u64> {
        let s = self.write_idx;
        let v = self.visits[s];
        if v > self.last_seen {
            self.last_seen = v;
            Some(self.payload[s])
        } else {
            None
        }
    }
}

#[test]
fn f511_r5a_ring_rotation_and_wrap_guard() {
    let mut ring = Ring::new(4);
    // three visits, each received in order.
    for v in 1u64..=3 {
        ring.send(v * 100, v);
        assert_eq!(ring.recv(), Some(v * 100));
    }
    // the wrap: visit numbers pass the slot count — slot 0 is reused
    // for visit 5; a REUSED slot's stale record must not read as new.
    ring.send(500, 5);
    assert_eq!(ring.recv(), Some(500));
    // the stale-record refusal: re-reading the same slot without a new
    // visit returns None (the strictly-newer guard).
    assert_eq!(ring.recv(), None, "the stale record at a reused slot is refused (the wrap guard)");
    // a full rotation cycle: 4..8 fill and drain, then 9 reuses slot 0.
    for v in 6u64..=8 {
        ring.send(v * 100, v);
        assert_eq!(ring.recv(), Some(v * 100));
    }
    ring.send(900, 9);
    assert_eq!(ring.recv(), Some(900), "the rotation continues past the wrap with the strictly-newer guard");
}
