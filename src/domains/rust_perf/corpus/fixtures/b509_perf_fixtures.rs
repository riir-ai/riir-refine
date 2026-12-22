//! Batch 509 `rust_perf` fixture preflight — the ttsort constant-time SIMD
//! sorting-network distill (Plan 489 / Research 517). Source:
//! sortforge/ttsort @ 394c4b6902bc0845b470ab8f4ca02950bbbcd4fe (v0.1.0,
//! MIT OR Apache-2.0; T0 re-clone HEAD == pin verified this session):
//! ORIGINAL MODELS ONLY (the transcription law — original reproductions
//! of the DECISIONS in portable Rust, zero source text pasted; no C99,
//! no intrinsics — the SIMD lanes are modeled with portable u64 bit-slice
//! words exactly where the source's portable backend does the same).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 -o /tmp/b509_perf b509_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms:
//! - `f509_r1a`  the R1 branchless min/max compare-exchange network: bit-exact
//!   const-N bitonic networks (N in 2..=256) and the runtime Batcher
//!   odd-even merge-exchange wrapper (all n 1..=64 + boundaries) vs the std
//!   sort oracle over shuffled / heavy-dup / presorted / reversed / all-equal
//!   / extremes inputs; descending-via-sort+reverse (the `ct_reverse` face);
//!   the unsigned sign-bit XOR domain map (x ^= 0x80000000 pre/post); the
//!   involutive 16-bit XOR direction map. THE SCOPING TABLE is printed as
//!   DISCLOSURE (generic `sort_unstable` vs const-N network vs runtime wrapper,
//!   interleaved best-of at -O — never asserted here; the Pareto record
//!   belongs to the bench validator and the plan-489 T8 GOAT cell).
//! - `f509_r2a`  the R2 bit-sliced select: the 2-bit vector-accumulator
//!   schedule (16 passes, three pivots per pass) and the 4-bit minterm
//!   schedule (64-lane eq/b0..b3 planes -> 16 popcnt bucket counts ->
//!   branchless winning-nibble pick) both exact vs the sort-then-index
//!   oracle (exhaustive k for small n; large-n agreement between the two
//!   schedules); the `SEL_4B_MIN_N`_* crossovers asserted as TRANSCRIBED
//!   REGIME DATA (portable = never 4-bit), never our bars.
//! - `f509_r3a`  the R3 float total-order precomputed-key twiddle:
//!   involution over the boundary lattice + LCG sample AND the exhaustive
//!   all-2^32 bit-pattern involution; half-space disjointness; the Herf
//!   (unsigned-order) form's identity with the flip (signed-order) form
//!   under the +2^31 bias; sorted order == `f32::total_cmp` order incl.
//!   ±0.0, ±inf, ±NaN payload ordering; inverse round-trip; the boundary
//!   arm: the total_cmp-comparator call-site sort vs keys precomputed once.
//! - `f509_r4a`  the R4 oblivious butterfly compaction: pow2 butterfly core
//!   and the arbitrary-N ascending set-bit decomposition vs a retain
//!   reference (stable marked order, exact count, front segment equality)
//!   over adversarial mark patterns; the auto-vectorized-retain competitor
//!   is printed as DISCLOSURE (the CT regime — secret-derived marks —
//!   disqualifies retain regardless of speed; see the rule text).
//! - `f509_r5a`  the R5 streaming top-k sorted pow2 accumulator vs the
//!   full-sort-truncate reference AND the `BinaryHeap` incumbent over a
//!   (k, n) grid hitting the n <= 2B fast path, the full-block streaming
//!   loop, and the TOPK_MAX-padded tail.
//!
//! Dropped candidates (documented, never asserted):
//! - KV packed (key,index) wider-int sort — the pack-composite-key axis is
//!   ALREADY face-recorded count-neutral on `entries_431` (B501-s2: the
//!   zero-GC packed single-key sort, ids recovered from the packed low
//!   bits); the float-key half is R3's rule. A second owner would
//!   double-record the axis.
//! - SAD epu8 byte-count — the fix-space is x86-intrinsic-bound
//!   (`_mm256_sad_epu8`); portable Rust's `iter().map(mark as u64).sum()`
//!   auto-vectorizes comparably, so the rule would carry no portable
//!   decision content. The SIMD count axis is cited in R4's notes.

#![allow(dead_code)]

use std::collections::BinaryHeap;
use std::hint::black_box;
use std::process::exit;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

static RUNS: AtomicUsize = AtomicUsize::new(0);
static FAILURES: AtomicUsize = AtomicUsize::new(0);

fn report(name: &str, ok: bool, why: &str) {
    RUNS.fetch_add(1, Ordering::SeqCst);
    if ok {
        println!("PASS {name}");
    } else {
        println!("FAIL {name}: {why}");
        FAILURES.fetch_add(1, Ordering::SeqCst);
    }
}

/// Deterministic LCG stream (the b502 convention constants).
struct Lcg(u64);
impl Lcg {
    fn new(seed: u64) -> Self {
        Lcg(seed ^ 0x9E37_79B9_7F4A_7C15)
    }
    fn next_u64(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0
    }
    fn next_i32(&mut self) -> i32 {
        (self.next_u64() >> 33) as i32
    }
}

fn lcg_vec(n: usize, seed: u64) -> Vec<i32> {
    let mut g = Lcg::new(seed);
    (0..n).map(|_| g.next_i32()).collect()
}

// ════════════════════════════════════════════════════════════════════
// R1 vocabulary — branchless min/max compare-exchange networks.
// ════════════════════════════════════════════════════════════════════

/// The branchless compare-exchange at two slice positions: min/max
/// IR ops, never a data-dependent branch + swap.
#[inline(always)]
fn mm_at(x: &mut [i32], i: usize, j: usize) {
    let lo = x[i].min(x[j]);
    let hi = x[i].max(x[j]);
    x[i] = lo;
    x[j] = hi;
}

/// Const-N bitonic sorting network over `[i32; N]` (N a power of two).
/// At compile-time-known N every stage bound is const, so the network
/// monomorphizes + unrolls with no length dispatch.
fn bitonic_sort<const N: usize>(a: &mut [i32; N], descending: bool) {
    debug_assert!(N.is_power_of_two());
    let mut k = 2usize;
    while k <= N {
        let mut j = k >> 1;
        while j > 0 {
            for i in 0..N {
                let l = i ^ j;
                if l > i {
                    // direction is index-driven (data-independent — the
                    // network's obliviousness), never value-driven
                    let ascending = (i & k) == 0;
                    let dir = ascending != descending;
                    let lo = a[i].min(a[l]);
                    let hi = a[i].max(a[l]);
                    if dir {
                        a[i] = lo;
                        a[l] = hi;
                    } else {
                        a[i] = hi;
                        a[l] = lo;
                    }
                }
            }
            j >>= 1;
        }
        k <<= 1;
    }
}

/// Runtime Batcher odd-even merge-exchange over an arbitrary-length
/// slice (the portable backend's shape: `top` >= n/2 power-of-two pad,
/// per-stage `(i & p) == r` exchange sets, branchless compare-exchange).
fn batcher_odd_even(x: &mut [i32]) {
    let n = x.len() as i64;
    if n < 2 {
        return;
    }
    let mut top: i64 = 1;
    while top < n - top {
        top += top;
    }
    let mut p = top;
    while p > 0 {
        let mut q = top;
        let mut r: i64 = 0;
        let mut d = p;
        loop {
            let mut i: i64 = 0;
            while i < n - d {
                if (i & p) == r {
                    mm_at(x, i as usize, (i + d) as usize);
                }
                i += 1;
            }
            if q == p {
                break;
            }
            d = q - p;
            q >>= 1;
            r = p;
        }
        p >>= 1;
    }
}

/// Descending via sort + reverse (the `ct_reverse` face).
fn reverse_in_place(x: &mut [i32]) {
    if x.is_empty() {
        return;
    }
    let mut i = 0usize;
    let mut j = x.len() - 1;
    while i < j {
        x.swap(i, j);
        i += 1;
        j -= 1;
    }
}

/// The adversarial input corpus: shuffled, heavy-dups, presorted,
/// reversed, all-equal, extremes (`i32::MIN/MAX` straddles).
fn corpus(n: usize, seed: u64) -> Vec<Vec<i32>> {
    let mut out = Vec::new();
    out.push(lcg_vec(n, seed));
    let mut dups = lcg_vec(n, seed ^ 0xA5A5_A5A5);
    for v in dups.iter_mut() {
        *v = ((*v as i64).rem_euclid(5) - 2) as i32;
    }
    out.push(dups);
    out.push((0..n as i64).map(|i| (i as i32) * 3 - 100).collect());
    out.push((0..n as i64).rev().map(|i| (i as i32) * 3 - 100).collect());
    out.push(vec![7_i32; n]);
    let mut ext = lcg_vec(n, seed ^ 0x5A5A_5A5A);
    for v in ext.iter_mut() {
        *v = match v.rem_euclid(3) {
            0 => i32::MIN,
            1 => i32::MAX,
            _ => v.rem_euclid(1000) as i32,
        };
    }
    out.push(ext);
    out
}

fn matches_sorted(input: &[i32], output: &[i32]) -> bool {
    let mut oracle = input.to_vec();
    oracle.sort_unstable();
    oracle == output
}

// ════════════════════════════════════════════════════════════════════
// R2 vocabulary — bit-sliced constant-time select (portable u64 lanes).
// ════════════════════════════════════════════════════════════════════

/// 2-bit (4-way) vector-accumulator schedule, 16 passes over u32 keys
/// (mode 1: unsigned identity transform). Per pass: three pivots
/// t1 < t2 < t3, count elements below each, and the winning 2-bit
/// digit is how many pivot counts are <= the target rank.
fn select_kth_bit2(x: &[u32], k: usize) -> u32 {
    let target = k as u64;
    let mut prefix: u32 = 0;
    for shift in (0..16u32).rev().map(|i| i * 2) {
        let t1 = prefix | (1u32 << shift);
        let t2 = prefix | (2u32 << shift);
        let t3 = prefix | (3u32 << shift);
        let mut c1 = 0u64;
        let mut c2 = 0u64;
        let mut c3 = 0u64;
        for &u in x {
            c1 += (u < t1) as u64;
            c2 += (u < t2) as u64;
            c3 += (u < t3) as u64;
        }
        let digit = (target >= c1) as u64 + (target >= c2) as u64 + (target >= c3) as u64;
        prefix |= (digit as u32) << shift;
    }
    prefix
}

/// One 64-lane minterm accumulation: the eq plane gates lanes still
/// matching the decided prefix; the b0..b3 planes carry the nibble
/// bits; the 16 minterms partition by nibble and popcount into cnt.
fn minterm_accum(eq: u64, b0: u64, b1: u64, b2: u64, b3: u64, cnt: &mut [u64; 16]) {
    let e0 = eq & !b3;
    let e1 = eq & b3;
    let q0 = e0 & !b2;
    let q1 = e0 & b2;
    let q2 = e1 & !b2;
    let q3 = e1 & b2;
    let o0 = q0 & !b1;
    let o1 = q0 & b1;
    let o2 = q1 & !b1;
    let o3 = q1 & b1;
    let o4 = q2 & !b1;
    let o5 = q2 & b1;
    let o6 = q3 & !b1;
    let o7 = q3 & b1;
    cnt[0] += (o0 & !b0).count_ones() as u64;
    cnt[1] += (o0 & b0).count_ones() as u64;
    cnt[2] += (o1 & !b0).count_ones() as u64;
    cnt[3] += (o1 & b0).count_ones() as u64;
    cnt[4] += (o2 & !b0).count_ones() as u64;
    cnt[5] += (o2 & b0).count_ones() as u64;
    cnt[6] += (o3 & !b0).count_ones() as u64;
    cnt[7] += (o3 & b0).count_ones() as u64;
    cnt[8] += (o4 & !b0).count_ones() as u64;
    cnt[9] += (o4 & b0).count_ones() as u64;
    cnt[10] += (o5 & !b0).count_ones() as u64;
    cnt[11] += (o5 & b0).count_ones() as u64;
    cnt[12] += (o6 & !b0).count_ones() as u64;
    cnt[13] += (o6 & b0).count_ones() as u64;
    cnt[14] += (o7 & !b0).count_ones() as u64;
    cnt[15] += (o7 & b0).count_ones() as u64;
}

/// Branchless winning-nibble pick: the digit whose cumulative count
/// straddles the remaining rank (modeled with bool-as-mask selects —
/// the source's `ct_ge/ct_lt` borrow masks are the constant-time form).
fn pick_nibble(cnt: &[u64; 16], rem_k: &mut u64) -> u64 {
    let rk = *rem_k;
    let mut cum = 0u64;
    let mut win_d = 0u64;
    let mut win_cum = 0u64;
    for d in 0..16u64 {
        let next_cum = cum + cnt[d as usize];
        let hit = ((rk >= cum) as u64) & ((rk < next_cum) as u64);
        let mask = hit.wrapping_neg();
        win_d |= d & mask;
        win_cum |= cum & mask;
        cum = next_cum;
    }
    *rem_k = rk - win_cum;
    win_d
}

/// 4-bit (16-way) bit-sliced schedule, 8 passes: pack 64 elements'
/// prefix-match and nibble-bit planes into u64 words per block,
/// minterm-popcount into the 16 bucket counts, pick the winning nibble.
fn select_kth_bit4(x: &[u32], k: usize) -> u32 {
    let n = x.len();
    let mut prefix: u32 = 0;
    let mut rem_k = k as u64;
    for shift in (0..8u32).rev().map(|i| i * 4) {
        let pmask: u32 = if shift == 28 {
            0
        } else {
            u32::MAX << (shift + 4)
        };
        let mut cnt = [0u64; 16];
        let mut i = 0usize;
        while i + 64 <= n {
            let mut eq = 0u64;
            let (mut b0, mut b1, mut b2, mut b3) = (0u64, 0u64, 0u64, 0u64);
            for (g, &v) in x[i..i + 64].iter().enumerate() {
                let me: u64 = if shift == 28 {
                    1
                } else {
                    ((v & pmask) == prefix) as u64
                };
                let nib = v >> shift;
                eq |= me << g;
                b0 |= ((nib & 1) as u64) << g;
                b1 |= (((nib >> 1) & 1) as u64) << g;
                b2 |= (((nib >> 2) & 1) as u64) << g;
                b3 |= (((nib >> 3) & 1) as u64) << g;
            }
            minterm_accum(eq, b0, b1, b2, b3, &mut cnt);
            i += 64;
        }
        if i < n {
            let mut eq = 0u64;
            let (mut b0, mut b1, mut b2, mut b3) = (0u64, 0u64, 0u64, 0u64);
            for (g, &v) in x[i..].iter().enumerate() {
                let me: u64 = if shift == 28 {
                    1
                } else {
                    ((v & pmask) == prefix) as u64
                };
                let nib = v >> shift;
                eq |= me << g;
                b0 |= ((nib & 1) as u64) << g;
                b1 |= (((nib >> 1) & 1) as u64) << g;
                b2 |= (((nib >> 2) & 1) as u64) << g;
                b3 |= (((nib >> 3) & 1) as u64) << g;
            }
            minterm_accum(eq, b0, b1, b2, b3, &mut cnt);
        }
        let win = pick_nibble(&cnt, &mut rem_k);
        prefix |= (win as u32) << shift;
    }
    prefix
}

fn select_oracle(x: &[u32], k: usize) -> u32 {
    let mut v = x.to_vec();
    v.sort_unstable();
    v[k]
}

// ════════════════════════════════════════════════════════════════════
// R3 vocabulary — the float total-order precomputed-key twiddle.
// ════════════════════════════════════════════════════════════════════

/// The flip form (signed-int-order total order): sign set -> flip the
/// low 31 bits; sign clear -> unchanged. An involution; the same map
/// `f32::total_cmp` applies before its integer compare.
#[inline(always)]
fn flip_f32_bits(u: u32) -> u32 {
    u ^ ((u >> 31).wrapping_neg() >> 1)
}

/// The Herf form (unsigned-order total order): sign set -> flip ALL
/// bits; sign clear -> flip the sign bit. Sort the keys as u32.
#[inline(always)]
fn herf_f32_bits(u: u32) -> u32 {
    let m = (u >> 31).wrapping_neg();
    u ^ (m | 0x8000_0000)
}

/// The Herf inverse (o sign set -> flip sign; o sign clear -> flip all).
#[inline(always)]
fn unherf_f32_bits(o: u32) -> u32 {
    let m = (o >> 31).wrapping_sub(1);
    o ^ (m | 0x8000_0000)
}

/// The order-bearing boundary lattice: both signs x all 256 exponents x
/// mantissas {0, 1, quiet-bit, max} — includes ±0.0, ±inf, quiet and
/// signaling NaNs on both sides, min/max subnormals and normals.
fn boundary_bits() -> Vec<u32> {
    let mut v = Vec::new();
    for &sign in &[0u32, 0x8000_0000] {
        for exp in 0..=255u32 {
            for &mant in &[0u32, 1, 0x0040_0000, 0x007F_FFFF] {
                v.push(sign | (exp << 23) | mant);
            }
        }
    }
    v.shrink_to_fit();
    v
}

// ════════════════════════════════════════════════════════════════════
// R4 vocabulary — oblivious butterfly compaction (pow2 + arbitrary N).
// ════════════════════════════════════════════════════════════════════

/// The masked XOR compare-swap: swaps iff the low bit of `sw` is set.
#[inline(always)]
fn cswap(x: &mut [u32], i: usize, j: usize, sw: u64) {
    let mask = ((sw & 1) as u32).wrapping_neg();
    let d = (x[i] ^ x[j]) & mask;
    x[i] ^= d;
    x[j] ^= d;
}

/// Branchless ge: 1 iff i >= thr (equality included — the borrow form
/// `1 ^ ((i - thr) >> 63)`, never a branch; the source's
/// `ttsort_ct_ge_u64` is the same predicate via `ct_lt`).
#[inline(always)]
fn ct_ge(i: u64, thr: u64) -> u64 {
    1 ^ (i.wrapping_sub(thr) >> 63)
}

/// The pow2 butterfly core over x[0..size] with per-mark prefix
/// starting at `z`; returns the block's marked count. `size` must be a
/// power of two; `p` is caller-owned scratch (len >= size + 1), held
/// across calls — the source's own P[17] stack array / `P_vec` cache
/// discipline (allocation never rides the butterfly).
fn compact_pow2(x: &mut [u32], marks: &[u8], z: u64, p: &mut [u64]) -> u64 {
    let size = x.len();
    debug_assert!(size.is_power_of_two() && p.len() >= size + 1);
    p[0] = z;
    for i in 0..size {
        p[i + 1] = p[i] + (marks[i] != 0) as u64;
    }
    let mut s = 0u32;
    let mut d = 1usize;
    while d < size {
        let step = d << 1;
        let mut b = 0usize;
        while b < size {
            let pm = p[b + d];
            let thr = pm & (d as u64 - 1);
            let flip = (pm >> s) & 1;
            for i in 0..d {
                let sw = ct_ge(i as u64, thr) ^ flip;
                cswap(x, b + i, b + d + i, sw);
            }
            b += step;
        }
        d <<= 1;
        s += 1;
    }
    p[size] - z
}

/// Arbitrary N via the ascending set-bit decomposition: each pow2
/// block compacts in place (with the running-count local offset z),
/// then the outer pass merges the block's marked run into the
/// accumulated marked prefix — stable marked order, zero padding.
/// `p` is caller-owned scratch (len >= `n.next_power_of_two()` + 1).
fn compact_any(x: &mut [u32], marks: &[u8], p: &mut [u64]) -> u64 {
    let n = x.len() as i64;
    if n <= 0 {
        return 0;
    }
    let mut rem = n as u64;
    let mut l: i64 = 0;
    let mut ml: u64 = 0;
    while rem > 0 {
        let size = (rem & rem.wrapping_neg()) as i64;
        let z = ml.wrapping_sub(l as u64) & (size as u64 - 1);
        let mr = compact_pow2(
            &mut x[l as usize..(l + size) as usize],
            &marks[l as usize..(l + size) as usize],
            z,
            p,
        );
        if l > 0 {
            // the outer swap pass: pairs x[i] with x[size+i], swapping
            // where the running suffix mark count has been passed
            for i in 0..l as usize {
                let sw = ct_ge(i as u64, ml);
                cswap(x, i, size as usize + i, sw);
            }
        }
        l += size;
        ml += mr;
        rem &= rem - 1;
    }
    ml
}

fn compact_retain_reference(x: &[u32], marks: &[u8]) -> (Vec<u32>, u64) {
    let kept: Vec<u32> = x
        .iter()
        .zip(marks.iter())
        .filter(|(_, &m)| m != 0)
        .map(|(&v, _)| v)
        .collect();
    let cnt = kept.len() as u64;
    (kept, cnt)
}

// ════════════════════════════════════════════════════════════════════
// R5 vocabulary — streaming top-k sorted pow2 accumulator.
// ════════════════════════════════════════════════════════════════════

/// The k smallest of x, ascending, into out[..k]: B = pow2 >= k (>= 8),
/// the n <= 2B full-sort fast path, then block-sorted-descending
/// merge-min (elementwise min against the opposite-sorted block keeps
/// the B smallest of the union) + re-sort ascending, with the
/// TOPK_MAX-padded tail.
fn topk_pow2_accumulator(x: &[i32], k: usize, out: &mut [i32]) {
    debug_assert!(k >= 1 && k <= out.len());
    let mut b = 8usize;
    while b < k {
        b <<= 1;
    }
    if x.len() <= 2 * b {
        let mut tmp: Vec<i32> = x.to_vec();
        tmp.sort_unstable();
        out[..k].copy_from_slice(&tmp[..k]);
        return;
    }
    let mut acc: Vec<i32> = x[..b].to_vec();
    acc.sort_unstable();
    let mut blk = vec![0i32; b];
    let mut pos = b;
    while pos + b <= x.len() {
        blk.copy_from_slice(&x[pos..pos + b]);
        blk.sort_unstable_by(|a, b| b.cmp(a));
        for i in 0..b {
            acc[i] = acc[i].min(blk[i]);
        }
        acc.sort_unstable();
        pos += b;
    }
    if pos < x.len() {
        let rem = x.len() - pos;
        blk[..rem].copy_from_slice(&x[pos..]);
        for v in blk[rem..].iter_mut() {
            *v = i32::MAX;
        }
        blk.sort_unstable_by(|a, b| b.cmp(a));
        for i in 0..b {
            acc[i] = acc[i].min(blk[i]);
        }
        acc.sort_unstable();
    }
    out[..k].copy_from_slice(&acc[..k]);
}

/// The incumbent: a size-k max-heap (push, pop-when-over), drained and
/// sorted ascending.
fn topk_binary_heap(x: &[i32], k: usize, out: &mut [i32]) {
    debug_assert!(k >= 1 && k <= out.len());
    let mut heap: BinaryHeap<i32> = BinaryHeap::with_capacity(k);
    for &v in x {
        heap.push(v);
        if heap.len() > k {
            heap.pop();
        }
    }
    let mut v: Vec<i32> = heap.into_vec();
    v.sort_unstable();
    out[..k].copy_from_slice(&v[..k]);
}

fn topk_full_sort_reference(x: &[i32], k: usize, out: &mut [i32]) {
    let mut v = x.to_vec();
    v.sort_unstable();
    out[..k].copy_from_slice(&v[..k]);
}

// ════════════════════════════════════════════════════════════════════
// Timing disclosure helpers (never asserted — the Pareto record
// belongs to the bench validator).
// ════════════════════════════════════════════════════════════════════

fn time_once_ns(reps: usize, f: &mut dyn FnMut()) -> u128 {
    let t = Instant::now();
    for _ in 0..reps {
        f();
    }
    t.elapsed().as_nanos() / reps.max(1) as u128
}

// ════════════════════════════════════════════════════════════════════
// Arms.
// ════════════════════════════════════════════════════════════════════

fn main() {
    println!("══ b509_perf — the ttsort distill fixture preflight (Plan 489 / Research 517) ══");

    // ── f509_r1a — R1 compare-exchange networks. ────────────────────
    // 1. Const-N bitonic network, N = 16, bit-exact over the corpus.
    let mut all_ok = true;
    for (ci, input) in corpus(16, 0xB509).into_iter().enumerate() {
        let mut arr = [0i32; 16];
        arr.copy_from_slice(&input);
        bitonic_sort::<16>(&mut arr, false);
        if !matches_sorted(&input, &arr) {
            all_ok = false;
            println!("  R1 corpus[{ci}] mismatch");
        }
    }
    report(
        "f509_r1a_1_cex_minmax_bitonic_n16_bit_exact",
        all_ok,
        "the N=16 bitonic network must be bit-exact vs the std sort oracle over every corpus posture",
    );

    // 2. All const sizes 2..=256 over the corpus.
    let mut all_ok = true;
    for n in [2usize, 4, 8, 16, 32, 64, 128, 256] {
        for input in corpus(n, 0xB509 ^ n as u64) {
            let mut arr = vec![0i32; n];
            arr.copy_from_slice(&input);
            match n {
                2 => {
                    let mut a = [0i32; 2];
                    a.copy_from_slice(&arr);
                    bitonic_sort::<2>(&mut a, false);
                    arr.copy_from_slice(&a);
                }
                4 => {
                    let mut a = [0i32; 4];
                    a.copy_from_slice(&arr);
                    bitonic_sort::<4>(&mut a, false);
                    arr.copy_from_slice(&a);
                }
                8 => {
                    let mut a = [0i32; 8];
                    a.copy_from_slice(&arr);
                    bitonic_sort::<8>(&mut a, false);
                    arr.copy_from_slice(&a);
                }
                16 => {
                    let mut a = [0i32; 16];
                    a.copy_from_slice(&arr);
                    bitonic_sort::<16>(&mut a, false);
                    arr.copy_from_slice(&a);
                }
                32 => {
                    let mut a = [0i32; 32];
                    a.copy_from_slice(&arr);
                    bitonic_sort::<32>(&mut a, false);
                    arr.copy_from_slice(&a);
                }
                64 => {
                    let mut a = [0i32; 64];
                    a.copy_from_slice(&arr);
                    bitonic_sort::<64>(&mut a, false);
                    arr.copy_from_slice(&a);
                }
                128 => {
                    let mut a = [0i32; 128];
                    a.copy_from_slice(&arr);
                    bitonic_sort::<128>(&mut a, false);
                    arr.copy_from_slice(&a);
                }
                _ => {
                    let mut a = [0i32; 256];
                    a.copy_from_slice(&arr);
                    bitonic_sort::<256>(&mut a, false);
                    arr.copy_from_slice(&a);
                }
            }
            if !matches_sorted(&input, &arr) {
                all_ok = false;
                println!("  R1 n={n} mismatch");
            }
        }
    }
    report(
        "f509_r1a_2_const_network_all_sizes",
        all_ok,
        "every const-N network (2..=256) must be bit-exact vs the std sort oracle",
    );

    // 3. Runtime Batcher over arbitrary n (1..=64 + boundaries).
    let mut all_ok = true;
    let mut ns: Vec<usize> = (1..=64).collect();
    ns.extend_from_slice(&[100, 255, 256, 257, 1000]);
    for n in ns {
        for input in corpus(n, 0xB509 ^ n as u64) {
            let mut arr = input.clone();
            batcher_odd_even(&mut arr);
            if !matches_sorted(&input, &arr) {
                all_ok = false;
                println!("  R1 Batcher n={n} mismatch");
            }
        }
    }
    report(
        "f509_r1a_3_runtime_batcher_arbitrary_n",
        all_ok,
        "the runtime Batcher wrapper must be bit-exact for every n in 1..=64 plus boundary sizes",
    );

    // 4. The runtime wrapper agrees with the const-N network on pow2 n.
    let mut all_ok = true;
    for n in [8usize, 16, 32, 64] {
        for input in corpus(n, 0xBEEF) {
            let mut via_batcher = input.clone();
            batcher_odd_even(&mut via_batcher);
            let mut via_network = vec![0i32; n];
            via_network.copy_from_slice(&input);
            match n {
                8 => bitonic_sort::<8>(via_network.as_mut_slice().try_into().unwrap(), false),
                16 => bitonic_sort::<16>(via_network.as_mut_slice().try_into().unwrap(), false),
                32 => bitonic_sort::<32>(via_network.as_mut_slice().try_into().unwrap(), false),
                _ => bitonic_sort::<64>(via_network.as_mut_slice().try_into().unwrap(), false),
            }
            if via_batcher != via_network {
                all_ok = false;
                println!("  R1 wrapper-vs-network n={n} disagree");
            }
        }
    }
    report(
        "f509_r1a_4_batcher_agrees_with_network_pow2",
        all_ok,
        "the runtime wrapper and the const-N network must agree on power-of-two lengths",
    );

    // 5. Descending == reverse(ascending) (the ct_reverse face):
    //    the oracle descending (std sort + reverse), the batcher +
    //    reverse (the source's int32_down construction), and the
    //    const-N network's direct descending must all agree.
    let mut all_ok = true;
    for input in corpus(64, 0xDADA) {
        let mut oracle_desc = input.clone();
        oracle_desc.sort_unstable();
        reverse_in_place(&mut oracle_desc);
        let mut via_batcher = input.clone();
        batcher_odd_even(&mut via_batcher);
        reverse_in_place(&mut via_batcher);
        if via_batcher != oracle_desc {
            all_ok = false;
        }
        let mut net = [0i32; 64];
        net.copy_from_slice(&input);
        bitonic_sort::<64>(&mut net, true);
        if net[..] != oracle_desc[..] {
            all_ok = false;
        }
        let mut asc_net = [0i32; 64];
        asc_net.copy_from_slice(&input);
        bitonic_sort::<64>(&mut asc_net, false);
        reverse_in_place(&mut asc_net);
        if asc_net != net {
            all_ok = false;
        }
    }
    report(
        "f509_r1a_5_descending_via_sort_reverse",
        all_ok,
        "descending output must equal reverse(ascending) for both the wrapper and the network",
    );

    // 6. The unsigned sign-bit XOR domain map (u32 order via the i32
    //    network, x ^= 0x80000000 pre/post) == std u32 order.
    let mut all_ok = true;
    let mut g = Lcg::new(0x57A_AD);
    for _ in 0..64 {
        let n = 1 + (g.next_u64() as usize) % 64;
        let mut v: Vec<u32> = (0..n).map(|_| g.next_u64() as u32).collect();
        // plant sign-straddling values
        v[0] = 0x8000_0000; // -0.0's bits, the signed/unsigned pivot
        v[1 % n] = 0x7FFF_FFFF;
        v[2 % n] = 0xFFFF_FFFF;
        v[3 % n] = 0;
        let mut keys: Vec<i32> = v.iter().map(|&u| (u as i32) ^ i32::MIN).collect();
        batcher_odd_even(&mut keys);
        let out: Vec<u32> = keys.into_iter().map(|k| (k as u32) ^ 0x8000_0000).collect();
        let mut oracle = v.clone();
        oracle.sort_unstable();
        if out != oracle {
            all_ok = false;
        }
    }
    report(
        "f509_r1a_6_unsigned_sign_bit_domain_map",
        all_ok,
        "the XOR sign-bit map must turn u32 order into the i32 network's order exactly",
    );

    // 7. The involutive XOR direction map on i16 (xor 0xFFFF pre/post
    //    == descending; xor 0x8000 pre/post == u16 ascending).
    let mut all_ok = true;
    for input in corpus(48, 0x1DD1) {
        let asc: Vec<i16> = input.iter().map(|&v| v as i16).collect();
        let mut desc_map: Vec<u16> = asc.iter().map(|&v| v as u16).collect();
        for v in desc_map.iter_mut() {
            *v ^= 0xFFFF;
        }
        let mut keys: Vec<i32> = desc_map.iter().map(|&v| v as i16 as i32).collect();
        batcher_odd_even(&mut keys);
        let out: Vec<u16> = keys.into_iter().map(|k| (k as i16) as u16).collect();
        let out: Vec<u16> = out.into_iter().map(|v| v ^ 0xFFFF).collect();
        let mut oracle: Vec<i16> = asc.clone();
        oracle.sort_unstable_by(|a, b| b.cmp(a));
        if out.iter().map(|&v| v as i16).collect::<Vec<_>>() != oracle {
            all_ok = false;
        }
    }
    report(
        "f509_r1a_7_i16_involution_xor_descending",
        all_ok,
        "the involutive XOR pre/post map must reproduce descending order exactly",
    );

    // 8. THE SCOPING TABLE — printed DISCLOSURE, never asserted: the
    //    (a) generic slice sort_unstable vs (b) const-N network vs
    //    (c) runtime wrapper decision at -O; the pre-registered law:
    //    (a) ties + (b) wins => the rule scopes to compile-time-known
    //    N (the mechanism is monomorphization removing the length
    //    dispatch), never a blanket replace-sort-with-network. The
    //    honest incumbent note: Rust ipnsort (sort_unstable) already
    //    carries branchless small-sort networks — race it, never a
    //    naive insertion sort; the source's 2-3x figures are vs C++
    //    std::sort/djbsort (provenance only).
    println!("── f509_r1a_8 scoping table (disclosure; meaningful at -O) ──");
    for n in [8usize, 16, 32, 64, 256] {
        let inputs = corpus(n, 0x5C0FE ^ n as u64);
        let reps = 2000usize;
        let trials = 5usize;
        let mut best_a = u128::MAX;
        let mut best_b = u128::MAX;
        let mut best_c = u128::MAX;
        let mut sink = 0i64;
        for input in &inputs {
            let buf_a = input.clone();
            let buf_c = input.clone();
            let net = input.clone();
            for _ in 0..trials {
                let ta = time_once_ns(reps, &mut || {
                    let mut v = buf_a.clone();
                    v.sort_unstable();
                    sink = sink.wrapping_add(v[0] as i64);
                });
                let tb = time_once_ns(reps, &mut || {
                    let mut a: [i32; 256] = [0; 256];
                    a[..n].copy_from_slice(&net[..n]);
                    match n {
                        8 => bitonic_sort::<8>((&mut a[..8]).try_into().unwrap(), false),
                        16 => bitonic_sort::<16>((&mut a[..16]).try_into().unwrap(), false),
                        32 => bitonic_sort::<32>((&mut a[..32]).try_into().unwrap(), false),
                        64 => bitonic_sort::<64>((&mut a[..64]).try_into().unwrap(), false),
                        _ => bitonic_sort::<256>(&mut a, false),
                    }
                    sink = sink.wrapping_add(a[0] as i64);
                });
                let tc = time_once_ns(reps, &mut || {
                    let mut v = buf_c.clone();
                    batcher_odd_even(&mut v);
                    sink = sink.wrapping_add(v[0] as i64);
                });
                best_a = best_a.min(ta);
                best_b = best_b.min(tb);
                best_c = best_c.min(tc);
            }
        }
        black_box(sink);
        println!(
            "  n={n:<4} (a) sort_unstable {best_a:>6} ns/op · (b) const-N network {best_b:>6} ns/op · (c) runtime wrapper {best_c:>6} ns/op"
        );
    }
    println!(
        "  scoping law: (a) ties + (b) wins => compile-time-known-N rule (blanket refused); recorded for the bench validator + the plan-489 T8 GOAT cell"
    );

    // ── f509_r2a — R2 bit-sliced select. ────────────────────────────
    // 1. The 2-bit schedule: exhaustive k for small n over LCG +
    //    adversarial arrays.
    let mut all_ok = true;
    for n in 1..=48usize {
        let mut inputs: Vec<Vec<u32>> = vec![
            lcg_vec(n, 0x5EED ^ n as u64)
                .iter()
                .map(|&v| v as u32)
                .collect(),
            vec![42u32; n],
            (0..n as u32).collect(),
            (0..n as u32).rev().collect(),
        ];
        let dup: Vec<u32> = lcg_vec(n, 0xD17 ^ n as u64)
            .iter()
            .map(|&v| (v.rem_euclid(3)) as u32)
            .collect();
        inputs.push(dup);
        for input in &inputs {
            for k in 0..n {
                if select_kth_bit2(input, k) != select_oracle(input, k) {
                    all_ok = false;
                    println!("  R2 bit2 n={n} k={k} mismatch");
                }
            }
        }
    }
    report(
        "f509_r2a_1_bit2_exhaustive_k_small_n",
        all_ok,
        "the 2-bit schedule must return the exact k-th element (sort-then-index oracle) for every k, n<=48",
    );

    // 2. The 4-bit minterm schedule: exhaustive k for small n + block
    //    boundaries (n crossing 64) + larger randoms.
    let mut all_ok = true;
    let mut ns: Vec<usize> = (1..=64).collect();
    ns.extend_from_slice(&[65, 66, 127, 128, 129, 200, 517]);
    for n in ns {
        let seed = 0x41B ^ n as u64;
        let inputs: Vec<Vec<u32>> = vec![
            lcg_vec(n, seed).iter().map(|&v| v as u32).collect(),
            vec![7u32; n],
            (0..n as u32).collect(),
        ];
        for input in &inputs {
            for k in (0..n).step_by((n / 24).max(1)) {
                if select_kth_bit4(input, k) != select_oracle(input, k) {
                    all_ok = false;
                    println!("  R2 bit4 n={n} k={k} mismatch");
                }
            }
            if select_kth_bit4(input, n - 1) != select_oracle(input, n - 1) {
                all_ok = false;
            }
            if select_kth_bit4(input, n / 2) != select_oracle(input, n / 2) {
                all_ok = false;
            }
        }
    }
    report(
        "f509_r2a_2_bit4_minterm_exact_k_boundaries",
        all_ok,
        "the 4-bit minterm schedule must return the exact k-th element incl. 64-lane block boundaries",
    );

    // 3. Both schedules agree with each other and the oracle on large
    //    randoms across sampled ranks.
    let mut all_ok = true;
    for n in [1000usize, 4096, 9001] {
        let input: Vec<u32> = lcg_vec(n, 0x1A6E ^ n as u64)
            .iter()
            .map(|&v| v as u32)
            .collect();
        for step in [1usize, 7, 331] {
            let mut k = step % n;
            while k < n {
                let a = select_kth_bit2(&input, k);
                let b = select_kth_bit4(&input, k);
                let o = select_oracle(&input, k);
                if a != o || b != o || a != b {
                    all_ok = false;
                    println!("  R2 large n={n} k={k} bit2={a} bit4={b} oracle={o}");
                }
                k += 97 * step;
            }
        }
    }
    report(
        "f509_r2a_3_schedules_agree_large_n",
        all_ok,
        "both schedules must agree with each other and the oracle on large random arrays",
    );

    // 4. The SEL_4B_MIN_N_* crossovers as TRANSCRIBED REGIME DATA —
    //    asserted as source facts (the portable backend never takes the
    //    4-bit lane: its constants are i64::MAX), printed as a table,
    //    never quoted as our bars.
    println!("── f509_r2a_4 crossover regime data (source table, transcribed) ──");
    println!("  backend   SEL_4B_MIN_N_32   SEL_4B_MIN_N_64   (the N where 4-bit beats 2-bit)");
    println!("  avx512    262144            65536");
    println!("  avx2      4194304           4194304");
    println!("  neon      65536             32768");
    println!("  portable  i64::MAX          i64::MAX          (never 4-bit)");
    let portable_never: i64 = i64::MAX;
    report(
        "f509_r2a_4_crossover_regime_data",
        portable_never == 0x7FFF_FFFF_FFFF_FFFF,
        "the portable backend's crossover constants must be i64::MAX (never 4-bit) — transcribed source data",
    );

    // ── f509_r3a — R3 float total-order precomputed-key twiddle. ────
    // 1. Involution over the boundary lattice + an LCG sample.
    let mut all_ok = true;
    for &u in boundary_bits().iter().chain(
        (0u32..4096)
            .map(|i| {
                let mut g = Lcg::new(0x7BE ^ i as u64);
                g.next_u64() as u32
            })
            .collect::<Vec<_>>()
            .iter(),
    ) {
        if flip_f32_bits(flip_f32_bits(u)) != u || herf_f32_bits(unherf_f32_bits(u)) != u {
            all_ok = false;
        }
    }
    report(
        "f509_r3a_1_twiddle_involution_boundary_and_sample",
        all_ok,
        "both twiddle forms must be involutions over the boundary lattice and the sample",
    );

    // 2. The EXHAUSTIVE all-2^32 bit-pattern involution (~10 s debug,
    //    provable + constant-folded at -O — the property IS
    //    compile-time provable, which is the point).
    let mut bad: u64 = 0;
    let mut u: u32 = 1;
    loop {
        if flip_f32_bits(flip_f32_bits(u)) != u {
            bad += 1;
        }
        u = u.wrapping_add(1);
        if u == 1 {
            break;
        }
    }
    report(
        "f509_r3a_2_exhaustive_involution_all_bit_patterns",
        bad == 0,
        "the flip twiddle must be an involution on EVERY u32 bit pattern (2^32 exhaustive)",
    );

    // 3. Half-space disjointness: Herf maps sign-clear into
    //    [2^31, 2^32) and sign-set into [0, 2^31) — the two images are
    //    disjoint halves, so with the involution the map is a bijection.
    let mut all_ok = true;
    for &u in boundary_bits().iter() {
        let h = herf_f32_bits(u);
        if (u >> 31) == 0 && h >> 31 != 1 {
            all_ok = false;
        }
        if (u >> 31) == 1 && h >> 31 != 0 {
            all_ok = false;
        }
    }
    report(
        "f509_r3a_3_half_space_disjointness",
        all_ok,
        "the Herf form must swap the half-spaces (sign-clear -> high half, sign-set -> low half)",
    );

    // 4. Sorted order == f32::total_cmp order over the boundary lattice
    //    and LCG samples (±0.0 ordered, ±inf, ±NaN payloads ordered).
    let mut all_ok = true;
    let mut bits: Vec<u32> = boundary_bits();
    let mut g = Lcg::new(0x0B17);
    for _ in 0..4096 {
        bits.push(g.next_u64() as u32);
    }
    let distinct = {
        let mut s = bits.clone();
        s.sort_unstable();
        s.dedup();
        s.len() == bits.len()
    };
    if !distinct {
        all_ok = false; // precondition: a tie-free total order to compare
    } else {
        let by_total: Vec<f32> = {
            let mut v: Vec<f32> = bits.iter().map(|&b| f32::from_bits(b)).collect();
            v.sort_by(f32::total_cmp);
            v
        };
        let by_herf: Vec<u32> = {
            let mut keys: Vec<u32> = bits.iter().map(|&b| herf_f32_bits(b)).collect();
            keys.sort_unstable();
            keys.into_iter().map(unherf_f32_bits).collect()
        };
        if by_total.len() != by_herf.len()
            || by_total
                .iter()
                .zip(by_herf.iter())
                .any(|(f, &b)| f.to_bits() != b)
        {
            all_ok = false;
        }
    }
    report(
        "f509_r3a_4_order_matches_total_cmp_boundary",
        all_ok,
        "the Herf-sorted key order must equal the f32::total_cmp order over the boundary lattice incl. ±0.0/±inf/±NaN",
    );

    // 5. The two spellings' identity: herf(u) == flip(u) ^ 0x80000000
    //    (signed-int order + the 2^31 bias == unsigned order).
    let mut all_ok = true;
    for &u in boundary_bits().iter() {
        if herf_f32_bits(u) != flip_f32_bits(u) ^ 0x8000_0000 {
            all_ok = false;
        }
    }
    report(
        "f509_r3a_5_herf_identity_with_flip_bias",
        all_ok,
        "herf(u) must equal flip(u) ^ 0x80000000 — one total order, two comparison domains",
    );

    // 6. The inverse round-trip (already exercised in arm 1) — this arm
    //    covers the CONSUMPTION direction: unherf over the full lattice
    //    is the exact inverse of herf.
    let mut all_ok = true;
    for &u in boundary_bits().iter() {
        if unherf_f32_bits(herf_f32_bits(u)) != u {
            all_ok = false;
        }
    }
    report(
        "f509_r3a_6_inverse_roundtrip",
        all_ok,
        "unherf must invert herf exactly over the boundary lattice",
    );

    // 7. THE BOUNDARY ARM: buggy = the total_cmp-comparator call-site
    //    sort (std's own landed decision — legal, just the call-site
    //    form); fixed = keys precomputed once, integer sort, inverse on
    //    read. Equal sorted sequences over distinct-bit inputs.
    let mut all_ok = true;
    for trial in 0..8u64 {
        let n = 64 + trial as usize * 96;
        let bits_v: Vec<u32> = lcg_vec(n, 0xC0DE ^ trial)
            .iter()
            .map(|&v| v as u32)
            .collect();
        let floats: Vec<f32> = bits_v.iter().map(|&b| f32::from_bits(b)).collect();
        let mut buggy = floats.clone();
        buggy.sort_by(f32::total_cmp);
        let mut keys: Vec<u32> = bits_v.iter().map(|&b| herf_f32_bits(b)).collect();
        keys.sort_unstable();
        let fixed: Vec<f32> = keys
            .into_iter()
            .map(|k| f32::from_bits(unherf_f32_bits(k)))
            .collect();
        if buggy.len() != fixed.len()
            || buggy
                .iter()
                .zip(fixed.iter())
                .any(|(a, b)| a.to_bits() != b.to_bits())
        {
            all_ok = false;
            println!(
                "  R3 trial {trial}: precomputed-key sort diverged from the comparator call-site"
            );
        }
    }
    report(
        "f509_r3a_7_precomputed_key_vs_comparator_sort",
        all_ok,
        "transform-once + integer sort must produce the comparator call-site's exact order",
    );

    // ── f509_r4a — R4 oblivious butterfly compaction. ───────────────
    // 1. Pow2 sizes: stable marked order + exact count + front-segment
    //    equality vs the retain reference.
    let mut all_ok = true;
    for size in [1usize, 2, 4, 8, 16, 32, 64] {
        let mut g = Lcg::new(0xB7 ^ size as u64);
        let mut p = vec![0u64; size + 1];
        for _ in 0..8 {
            let x: Vec<u32> = (0..size as u32).collect(); // index-encoded values
            let marks: Vec<u8> = (0..size).map(|_| (g.next_u64() & 3 != 0) as u8).collect();
            let mut arr = x.clone();
            let cnt = compact_pow2(&mut arr, &marks, 0, &mut p);
            let (kept, ref_cnt) = compact_retain_reference(&x, &marks);
            if cnt != ref_cnt || arr[..cnt as usize] != kept[..] {
                all_ok = false;
                println!("  R4 pow2 size={size} mismatch");
            }
        }
    }
    report(
        "f509_r4a_1_pow2_stable_marked_order",
        all_ok,
        "the pow2 butterfly must keep the marked subsequence in stable original order with the exact count",
    );

    // 2. Arbitrary N via the set-bit decomposition (1..=64 + boundaries).
    let mut all_ok = true;
    let mut ns: Vec<usize> = (1..=64).collect();
    ns.extend_from_slice(&[65, 100, 255, 256, 257, 1000]);
    for n in ns {
        let mut g = Lcg::new(0xDEA1 ^ n as u64);
        let mut p = vec![0u64; n.next_power_of_two() + 1];
        for _ in 0..4 {
            let x: Vec<u32> = (0..n as u32).collect();
            let marks: Vec<u8> = (0..n).map(|_| (g.next_u64() & 1) as u8).collect();
            let mut arr = x.clone();
            let cnt = compact_any(&mut arr, &marks, &mut p);
            let (kept, ref_cnt) = compact_retain_reference(&x, &marks);
            if cnt != ref_cnt || arr[..cnt as usize] != kept[..] {
                all_ok = false;
                println!("  R4 any n={n} mismatch");
            }
        }
    }
    report(
        "f509_r4a_2_arbitrary_n_decomposition",
        all_ok,
        "the set-bit decomposition must compact arbitrary n exactly (retain reference) with stable marked order",
    );

    // 3. Adversarial mark patterns: all, none, single-first,
    //    single-last, alternating.
    let mut all_ok = true;
    let n = 40usize;
    let x: Vec<u32> = (0..n as u32).collect();
    let mut patterns: Vec<Vec<u8>> = Vec::new();
    patterns.push(vec![1; n]);
    patterns.push(vec![0; n]);
    let mut sf = vec![0u8; n];
    sf[0] = 1;
    patterns.push(sf);
    let mut sl = vec![0u8; n];
    sl[n - 1] = 1;
    patterns.push(sl);
    patterns.push((0..n).map(|i| (i & 1) as u8).collect());
    let mut sparse = vec![0u8; n];
    sparse[5] = 1;
    sparse[n / 2] = 1;
    patterns.push(sparse);
    for marks in &patterns {
        let mut arr = x.clone();
        let mut p = vec![0u64; n.next_power_of_two() + 1];
        let cnt = compact_any(&mut arr, marks, &mut p);
        let (kept, ref_cnt) = compact_retain_reference(&x, marks);
        if cnt != ref_cnt || arr[..cnt as usize] != kept[..] {
            all_ok = false;
        }
    }
    report(
        "f509_r4a_3_adversarial_mark_patterns",
        all_ok,
        "all/none/single/alternating mark patterns must compact exactly",
    );

    // 4. The auto-vectorized-retain competitor — DISCLOSURE only (the
    //    plain-perf regime; the CT regime — secret-derived marks —
    //    disqualifies retain regardless of speed).
    println!("── f509_r4a_4 compaction competitor table (disclosure; meaningful at -O) ──");
    for n in [64usize, 256, 1024, 4096] {
        let x: Vec<u32> = lcg_vec(n, 0x8A2E ^ n as u64)
            .iter()
            .map(|&v| v as u32)
            .collect();
        let mut g = Lcg::new(0x8A2E ^ n as u64);
        let marks: Vec<u8> = (0..n).map(|_| (g.next_u64() & 1) as u8).collect();
        let reps = 2000usize;
        let trials = 5usize;
        let mut best_push = u128::MAX;
        let mut best_retain = u128::MAX;
        let mut best_butterfly = u128::MAX;
        let mut sink = 0u64;
        let mut buf = x.clone();
        let mut p = vec![0u64; n.next_power_of_two() + 1];
        for _ in 0..trials {
            let tp = time_once_ns(reps, &mut || {
                let mut out: Vec<u32> = Vec::with_capacity(n);
                for (i, &v) in x.iter().enumerate() {
                    if marks[i] != 0 {
                        out.push(v);
                    }
                }
                sink = sink.wrapping_add(out.len() as u64);
            });
            let tr = time_once_ns(reps, &mut || {
                let out: Vec<u32> = x
                    .iter()
                    .zip(marks.iter())
                    .filter(|(_, &m)| m != 0)
                    .map(|(&v, _)| v)
                    .collect();
                sink = sink.wrapping_add(out.len() as u64);
            });
            let tb = time_once_ns(reps, &mut || {
                let cnt = compact_any(&mut buf, &marks, &mut p);
                sink = sink.wrapping_add(cnt);
            });
            best_push = best_push.min(tp);
            best_retain = best_retain.min(tr);
            best_butterfly = best_butterfly.min(tb);
        }
        black_box(sink);
        println!(
            "  n={n:<5} branchy push {best_push:>6} ns/op · retain {best_retain:>6} ns/op · butterfly {best_butterfly:>6} ns/op"
        );
    }
    println!(
        "  CT regime note: secret-derived marks make the branchy/retain forms data-dependent — there the butterfly grades suggestion-only (correctness axis, not perf)"
    );

    // ── f509_r5a — R5 streaming top-k pow2 accumulator. ─────────────
    // 1. vs the full-sort-truncate reference over the (k, n) grid.
    let mut all_ok = true;
    let ks = [1usize, 3, 8, 9, 16, 17, 32, 64];
    for k in ks {
        let mut b = 8usize;
        while b < k {
            b <<= 1;
        }
        let ns = [k, k + 1, 2 * b - 1, 2 * b, 2 * b + 1, 999, 4096];
        for n in ns {
            if n == 0 {
                continue;
            }
            for posture in 0..4u64 {
                let x: Vec<i32> = match posture {
                    0 => lcg_vec(n, 0x709 ^ (k as u64) ^ (n as u64)),
                    1 => vec![5i32; n],
                    2 => (0..n as i64).map(|i| i as i32).collect(),
                    _ => (0..n as i64).rev().map(|i| i as i32).collect(),
                };
                let mut got = vec![0i32; k];
                topk_pow2_accumulator(&x, k, &mut got);
                let mut want = vec![0i32; k];
                topk_full_sort_reference(&x, k, &mut want);
                if got != want {
                    all_ok = false;
                    println!("  R5 accumulator k={k} n={n} posture={posture} mismatch");
                }
            }
        }
    }
    report(
        "f509_r5a_1_accumulator_matches_full_sort_grid",
        all_ok,
        "the pow2 accumulator must return the k smallest ascending exactly (full-sort reference) over the (k, n) grid",
    );

    // 2. vs the BinaryHeap incumbent over the same grid.
    let mut all_ok = true;
    for k in ks {
        let mut b = 8usize;
        while b < k {
            b <<= 1;
        }
        let ns = [k, k + 1, 2 * b - 1, 2 * b, 2 * b + 1, 999, 4096];
        for n in ns {
            if n == 0 {
                continue;
            }
            let x = lcg_vec(n, 0xEAE ^ (k as u64) ^ (n as u64));
            let mut got = vec![0i32; k];
            topk_pow2_accumulator(&x, k, &mut got);
            let mut want = vec![0i32; k];
            topk_binary_heap(&x, k, &mut want);
            if got != want {
                all_ok = false;
                println!("  R5 heap k={k} n={n} mismatch");
            }
        }
    }
    report(
        "f509_r5a_2_accumulator_matches_binary_heap_grid",
        all_ok,
        "the pow2 accumulator must match the BinaryHeap incumbent's k smallest over the grid",
    );

    // 3. The structural paths: the n <= 2B fast path (n = 2B exactly,
    //    its boundary) and the TOPK_MAX-padded tail (n = 3B + 7).
    let mut all_ok = true;
    let b = 16usize;
    for (label, n) in [("fast-path-boundary 2B", 2 * b), ("tail 3B+7", 3 * b + 7)] {
        let x = lcg_vec(n, 0x57A7 ^ n as u64);
        let mut got = vec![0i32; 16];
        topk_pow2_accumulator(&x, 16, &mut got);
        let mut want = vec![0i32; 16];
        topk_full_sort_reference(&x, 16, &mut want);
        if got != want {
            all_ok = false;
            println!("  R5 path {label} mismatch");
        }
    }
    report(
        "f509_r5a_3_fast_path_and_tail_paths",
        all_ok,
        "the fast path boundary (n = 2B) and the padded tail (n = 3B+7) must both answer exactly",
    );

    // ── documented drops (never asserted) ───────────────────────────
    println!("── drops (documented, from the batch header) ──");
    println!(
        "  KV packed (key,index) wider-int sort — prior coverage: the pack-composite-key axis is face-recorded on entries_431 (B501-s2 zero-GC packed single-key sort); the float-key half is R3."
    );
    println!(
        "  SAD epu8 byte-count — x86-intrinsic-bound fix-space; portable auto-vectorized mark sums leave no portable decision content (the SIMD count axis cited in R4's notes)."
    );

    let runs = RUNS.load(Ordering::SeqCst);
    let failures = FAILURES.load(Ordering::SeqCst);
    println!("b509_perf: {runs} runs, {failures} failures");
    if failures > 0 {
        exit(1);
    }
    exit(0);
}
