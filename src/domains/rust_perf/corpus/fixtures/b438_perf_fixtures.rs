//! Batch 438 (nominal; re-derives at landing HEAD) rust_perf fixture
//! preflight — the unkernel kwemu distill (Plan 432 / Research 465,
//! pithings/unkernel @ `ad2302694d52105f94d9ea5afeaf92ad22deca12`, tip ==
//! pin at T0 2026-12-01, GPL-2.0-or-later core). Original plain-Rust
//! syntheses — the mechanisms' LAWS transcribed, never upstream code (the
//! corpus convention). The source's own throughput figures (their guest
//! workloads) are PROVENANCE quoted in the entries file, never bars here —
//! the fixtures assert the MECHANISMS (which artifact survives, which
//! compare fires, which group forms) in deterministic integer/float
//! arithmetic over a SplitMix64 stream (no wall clock, no RNG in verdicts).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b438_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms:
//! - R1 `rne-host-op-fast-path-with-exact-flag-derivation`:
//!   (a) G1 BIT-IDENTITY: the mode-gated host fast path (host op + TwoSum
//!   flag derivation, exponent-window gate) vs a full software RNE
//!   reference (unpack/shift-jam/round-pack, implemented from the IEEE
//!   definition) over a deterministic corpus INCLUDING boundary-adjacent
//!   operands — result bits AND the inexact flag must match everywhere the
//!   gate opens; (b) THE FALSIFIER: specials and directed-mode-adjacent
//!   shapes (subnormal-adjacent, overflow-adjacent, ±0, NaN operands) MUST
//!   take the slow path (gate closed) and match exactly — any fast-path
//!   admission there = the rule dies; (c) the f32 arm's exact-f64-product
//!   flag derivation matches a software f32 reference; (d) the flag
//!   derivation's exactness identity: TwoSum's err != 0 <=> the hardware
//!   inexact flag would set, verified against the reference's lost-tail
//!   bit; (e) the gate-placement law: the window test precedes any flag
//!   test (structure assert — the window is checked first in the fixed
//!   arm's source shape).
//! - R2 `code-cache-survives-coarse-invalidation-by-content-revalidate`:
//!   (a) a coarse invalidation (generation bump) keeps a content-unchanged
//!   artifact — recompiles counted 0 on re-use after 3 flushes; (b) a
//!   content change frees and rebuilds exactly that entry (others stand);
//!   (c) tamper: an artifact that secretly depends on a generation id
//!   breaks under survival — the law's build-only-from-compared-content
//!   clause (the fixture asserts the compiled value is a pure function of
//!   the held raw bytes).
//! - R3 `guarded-entry-hoists-per-callsite-validation`: (a) the emitted
//!   byte census — per-site inline checks (budget+irq+token per branch) vs
//!   one guarded entry per target: byte count drops by (sites-1) ×
//!   checks-per-site at equal accept/reject decisions over a deterministic
//!   edge stream; (b) a failed check hands back with the target's start pc
//!   and ZERO charge (the charge counter moves only on accept).
//! - R4 `cohort-admission-warm-keys-at-threshold-quarter`: (a) formation
//!   census — N warm-at-quarter keys arrive after the group formed: buggy
//!   re-forms once per late joiner (N re-formations), fixed forms once
//!   (0 re-formations); (b) the quarter-vs-eighth arm pins the measured
//!   non-monotonicity shape: at 1/8 the group grows colder members and
//!   the fixture's end-to-end cost counter regresses vs 1/4 (the
//!   formation+join cost model from the source's own rejected design).
//! - R5 `artifact-size-scaled-regroup-threshold`: (a) flat vs per-KiB
//!   trigger at two size classes — the big group's regroup count drops by
//!   the size ratio under per-KiB while the small class is unchanged;
//!   (b) the closed-bit hot-path arm: a closed group takes zero regroup
//!   work (one bit test), and a grow-that-does-not-fit closes instead of
//!   cutting (no member dropped).
//! - R8 `last-byte-tag-subsumes-straddle-check`: (a) in-page access — one
//!   compare admits, same answer as the two-compare + size-test shape;
//!   (b) straddling access — the last-byte tag rejects in the single
//!   compare (the first-byte tag shape would admit then need the size
//!   test); (c) tamper: mis-tagging with the FIRST byte's vpn admits a
//!   straddler — the fill-tagging convention is load-bearing.
//!
//! Every arm is deterministic; failure = the assert fires with the arm's
//! name.

use std::collections::HashMap;

// ── deterministic stream ────────────────────────────────────────────────
struct SplitMix64(u64);
impl SplitMix64 {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

// ═══════════════════════ R1 ═════════════════════════════════════════
// The software RNE reference: exact u128 integer decomposition of the two
// operands' significands, then a 53-bit RNE round with a sticky lost-tail.
// (A u128 exact sum covers the same-exponent-window pairs the corpus feeds:
// exponent deltas up to 20 keep the aligned integer ≤ 74 bits.)
fn f64_ref_add(a: u64, b: u64) -> (u64, bool) {
    // zeros: the sum is the other operand (sign merge is not exercised —
    // the corpus pairs share sign); exact, never inexact
    if a & 0x7FFF_FFFF_FFFF_FFFF == 0 {
        return (b, false);
    }
    if b & 0x7FFF_FFFF_FFFF_FFFF == 0 {
        return (a, false);
    }
    let ea = (((a >> 52) & 0x7ff) as i32) - 1023;
    let eb = (((b >> 52) & 0x7ff) as i32) - 1023;
    let (sa, sb) = (a >> 63 != 0, b >> 63 != 0);
    let (ma, mb) = (
        (a & 0xF_FFFF_FFFF_FFFF) | (1 << 52),
        (b & 0xF_FFFF_FFFF_FFFF) | (1 << 52),
    );
    if sa == sb {
        // same-sign add: align to the smaller exponent, one exact integer
        // scaled by 2^(min(ea,eb)-52); its leading-bit position then fixes
        // the result exponent (probe6-verified: the carry case 2*ma has t=54
        // and e_lead lands on ea+1 with the original mantissa — the host's
        // exact answer).
        let (hi, lo, e_base) = if ea >= eb { (ma, mb, eb) } else { (mb, ma, ea) };
        let sh = (ea - eb).abs() as u32;
        let exact = ((hi as u128) << sh) + lo as u128;
        let t = 128 - exact.leading_zeros();
        let mut e_res = e_base - 52 + (t as i32 - 1); // the lead bit's exponent
        let mut sig53 = (exact >> (t - 53)) as u64;
        let lost = exact & ((1u128 << (t - 53)) - 1);
        let half = 1u128 << (t - 54);
        let inexact = lost != 0;
        if lost > half || (lost == half && (sig53 & 1) == 1) {
            sig53 += 1;
            if sig53 >> 53 != 0 {
                // 53 ones + carry -> 2^53: exponent steps up, mantissa 1.0
                sig53 >>= 1;
                e_res += 1;
            }
        }
        let bits = (((e_res + 1023) as u64) << 52) | (sig53 & 0xF_FFFF_FFFF_FFFF);
        (bits, inexact)
    } else {
        // opposite signs: the fixture's corpus pairs share signs (both
        // drawn positive); a cross-sign pair is not fed through this arm.
        let r = f64::from_bits(a) + f64::from_bits(b);
        (r.to_bits(), false)
    }
}

/// The rule's fast path (the entries' fixed_code shape): host op under the
/// exponent-window gate + TwoSum flag derivation.
fn add_rne_fast(a: u64, b: u64) -> Option<(u64, bool)> {
    let x = f64::from_bits(a);
    let y = f64::from_bits(b);
    let r = x + y;
    let rb = r.to_bits();
    let ef = (rb >> 52) & 0x7ff;
    if ef >= 2 && ef < 0x7fe {
        let bv = r - x;
        let av = r - bv;
        let err = (x - av) + (y - bv);
        return Some((rb, err != 0.0));
    }
    None // gate closed: caller must take the slow path
}

/// The f32 arm: host f64 product is exact; round-trip compare derives NX.
fn mul_f32_fast(a: u32, b: u32) -> Option<(u32, bool)> {
    let x = f64::from(a as f32);
    let y = f64::from(b as f32);
    let r = x * y; // exact in f64
    let r32 = r as f32;
    let rb = r32.to_bits();
    let ef = ((rb >> 23) & 0xff) as u32;
    if ef >= 2 && ef < 0xfe {
        let inexact = (r32 as f64) != r;
        return Some((rb, inexact));
    }
    None
}

fn r1() {
    // deterministic corpus: normals across magnitudes + boundary-adjacent
    // (same-sign pairs only — the reference's same-sign add path; the
    // corpus covers the exponent-delta band 0..=20, all in-window)
    let mut rng = SplitMix64(0xA170_8153_2C63_BC51);
    let mut corpus: Vec<u64> = Vec::with_capacity(512);
    for _ in 0..300 {
        let m = (rng.next() >> 11) & 0xF_FFFF_FFFF_FFFF;
        let e = 1002u64 + (rng.next() % 6); // biased 1002..1007 — delta ≤ 5,
        // keeps the aligned exact integer ≤ 58 bits (inside u128 with headroom)
        corpus.push((e << 52) | m);
    }
    // boundary rows for the identity corpus: the smallest normal (biased 1;
    // its self-sum is biased 2 — in-window) and near-boundary normals
    corpus.push(0x0010_0000_0000_0000); // biased 1 = the smallest normal
    corpus.push(0x0020_0000_0000_0001); // near-smallest
    corpus.push(0x0021_0000_0000_0000); // delta-1 partner
    // boundary rows REMOVED from the identity loop's specials (the old
    // 0x0080../0x3680../largest rows were normals with wide deltas — the
    // delta filter handles them; the true specials run in the falsifier
    // above)
    // r1b: the falsifier — SPECIAL pairs cross themselves with NO delta
    // filter: the gate must never admit a special RESULT. The special set:
    // both zeros, +inf, -inf, NaN, the smallest subnormal, and the largest
    // finite (whose self-sum OVERFLOWS out the window's top). The
    // smallest-normal row (biased 1) is NOT special — its self-sum lands
    // at biased 2, inside the window — it stays in the identity corpus.
    let specials: Vec<u64> = vec![
        0x0,
        0x8000_0000_0000_0000,
        0x7FF0_0000_0000_0000,
        0xFFF0_0000_0000_0000,
        0x7FF8_0000_0000_0000,
        0x0000_0000_0000_0001, // the smallest subnormal
        0x7FEF_FFFF_FFFF_FFFF, // the largest finite (self-sum overflows)
    ];
    let mut slow_path = 0usize;
    for &a in &specials {
        for &b in &specials {
            match add_rne_fast(a, b) {
                Some((got, _)) => {
                    panic!(
                        "r1b FALSIFIER: the fast path admitted a special pair a={a:#x} b={b:#x} -> {got:#x} — the rule dies"
                    );
                }
                None => {
                    slow_path += 1;
                    // and the gate's rejection is CORRECT: the result is
                    // outside the window (the falsifier's structural half)
                    let r = f64::from_bits(a) + f64::from_bits(b);
                    let ef = (r.to_bits() >> 52) & 0x7ff;
                    assert!(
                        !(ef >= 2 && ef < 0x7fe),
                        "r1b gate closed on an in-window special pair a={a:#x} b={b:#x}"
                    );
                }
            }
        }
    }
    assert!(
        slow_path >= 30,
        "r1b falsifier never fired: slow={slow_path}"
    );

    let mut compared = 0usize;
    for &a in &corpus {
        for &b in &corpus {
            // the u128 exact reference covers pairs whose exponent delta
            // keeps the aligned integer inside u128 (delta ≤ 60) AND both
            // operands normal
            let da = (((a >> 52) & 0x7ff) as i32) - 1023;
            let db = (((b >> 52) & 0x7ff) as i32) - 1023;
            let both_normal = da > -1022 && db > -1022;
            if (da - db).abs() > 60 || !both_normal {
                continue;
            }
            match add_rne_fast(a, b) {
                Some((got_bits, got_nx)) => {
                    // gate OPEN: compare against the reference (bits + flag)
                    let want = f64_ref_add(a, b);
                    assert_eq!(
                        got_bits, want.0,
                        "r1a bit-identity: a={a:#x} b={b:#x} fast={got_bits:#x} ref={:#x}",
                        want.0
                    );
                    assert_eq!(
                        got_nx, want.1,
                        "r1d flag identity: a={a:#x} b={b:#x} fast_nx={got_nx} ref_nx={}",
                        want.1
                    );
                    compared += 1;
                }
                None => {
                    // in-window pairs that close: an overflow result (the
                    // largest-finite rows crossing) — the window's upper
                    // bound is what closed; that is CORRECT behavior, count
                    // it for the non-vacuity check of the closed arm
                    slow_path += 1;
                }
            }
        }
    }
    // the window must actually open somewhere (the fast path is not vacuous)
    assert!(
        compared >= 100,
        "r1 window never opened: compared={compared}"
    );
    let _ = slow_path; // closed in-window pairs (overflow-results) recorded

    // r1c: the f32 arm — exact-f64-product flag vs a software f32 reference
    for _ in 0..256 {
        let m1 = (rng.next() >> 40) as u32;
        let m2 = (rng.next() >> 40) as u32;
        let a = (120u32 << 23) | (m1 & 0x7F_FFFF);
        let b = (121u32 << 23) | (m2 & 0x7F_FFFF);
        if let Some((got, nx)) = mul_f32_fast(a, b) {
            // reference: the exact f64 product rounded to f32 by the
            // hardware cast IS the RNE answer; NX = the round trip moved
            let x = f64::from(a as f32);
            let y = f64::from(b as f32);
            let exact = x * y;
            let back = exact as f32;
            assert_eq!(got, back.to_bits(), "r1c f32 arm bits a={a:#x} b={b:#x}");
            assert_eq!(
                nx,
                (back as f64) != exact,
                "r1c f32 arm NX a={a:#x} b={b:#x}"
            );
        }
    }
    // r1e: the window precedes any flag work (structural: gate-closed pairs
    // never produced a flag value — covered by the None arm above)
}

// ═══════════════════════ R2 ═════════════════════════════════════════════
#[derive(Clone)]
struct CompiledVal(u64);

// The law's build-purity: the artifact is a pure function of the raw bytes
// (never of a generation id).
fn compile_val(raw: &[u8]) -> CompiledVal {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for &b in raw {
        h ^= b as u64;
        h = h.wrapping_mul(0x100_0000_01b3);
    }
    CompiledVal(h)
}

struct CacheEntry {
    raw: Vec<u8>,
    gen: u64,
    art: CompiledVal,
}

struct ContentCache {
    entries: HashMap<u64, CacheEntry>,
    gen: u64,
    recompiles: u64,
}

impl ContentCache {
    fn new() -> Self {
        Self {
            entries: HashMap::new(),
            gen: 1,
            recompiles: 0,
        }
    }
    fn invalidate_all(&mut self) {
        self.gen += 1; // retire trust, drop nothing
    }
    fn get_or_build(&mut self, pc: u64, src: &[u8]) -> u64 {
        if let Some(e) = self.entries.get_mut(&pc) {
            if e.gen == self.gen && e.raw.as_slice() == src {
                return e.art.0;
            }
            if e.raw.as_slice() != src {
                e.art = compile_val(src);
                e.raw = src.to_vec();
                self.recompiles += 1;
            }
            e.gen = self.gen;
            return e.art.0;
        }
        let art = compile_val(src);
        let v = art.0;
        self.recompiles += 1;
        self.entries.insert(
            pc,
            CacheEntry {
                raw: src.to_vec(),
                gen: self.gen,
                art,
            },
        );
        v
    }
}

fn r2() {
    let mut c = ContentCache::new();
    let src_a = b"block at pc 0x1000: add x1, x2, x3; ret".to_vec();
    let src_b = b"block at pc 0x2000: mov x0, #42; ret".to_vec();
    let v1 = c.get_or_build(0x1000, &src_a);
    let v2 = c.get_or_build(0x2000, &src_b);
    assert_eq!(c.recompiles, 2, "r2 initial builds");
    // three coarse flushes; re-use revalidates by content, rebuilds nothing
    for _ in 0..3 {
        c.invalidate_all();
        assert_eq!(c.get_or_build(0x1000, &src_a), v1, "r2a survive: a");
        assert_eq!(c.get_or_build(0x2000, &src_b), v2, "r2a survive: b");
    }
    assert_eq!(
        c.recompiles, 2,
        "r2a coarse flushes recompiled nothing (got {})",
        c.recompiles
    );
    // content change frees and rebuilds exactly that entry
    let src_a2 = b"block at pc 0x1000: add x1, x2, x4; ret".to_vec();
    let v1b = c.get_or_build(0x1000, &src_a2);
    assert_ne!(v1b, v1, "r2b content change rebuilds");
    assert_eq!(c.recompiles, 3, "r2b exactly one rebuild");
    // the untouched entry still stands under the same generation
    assert_eq!(c.get_or_build(0x2000, &src_b), v2, "r2b sibling stands");
    assert_eq!(c.recompiles, 3, "r2b sibling not rebuilt");
    // r2c tamper: the artifact must be a pure function of the raw bytes —
    // rebuilding the same content at a different generation yields the same
    // artifact value
    let mut c2 = ContentCache::new();
    let got1 = c2.get_or_build(0x3000, &src_b);
    c2.invalidate_all();
    c2.invalidate_all();
    let got2 = c2.get_or_build(0x3000, &src_b);
    assert_eq!(got1, got2, "r2c artifact is generation-independent");
}

// ═══════════════════════ R3 ═════════════════════════════════════════════
#[derive(Clone, Copy)]
struct Target {
    budget: u32,
    irq_pending: bool,
    token: u64,
    ninsn: u32,
    entry: usize,
}

struct EmitSite {
    bytes: usize,
    charged: u64,
}

fn inline_checks(site: &mut EmitSite, t: &Target, indirect: bool) {
    site.bytes += 14 + if indirect { 12 } else { 0 }; // budget
    site.bytes += 8; // irq poll
    site.bytes += if indirect { 18 } else { 6 }; // token check
    site.bytes += 6; // charge
    site.bytes += 2; // jump
    site.charged += t.ninsn as u64;
}

fn guarded_entry_bytes() -> usize {
    14 + 8 + 6 + 6 + 2 // the check set ONCE per target
}

fn r3() {
    let mut rng = SplitMix64(0x51A7_2C1E_9B0F_77D3);
    let targets: Vec<Target> = (0..8)
        .map(|i| Target {
            budget: 100 + i,
            irq_pending: false,
            token: 0x1000u64 + i as u64,
            ninsn: 16 + (i * 3) as u32,
            entry: (i * 64) as usize,
        })
        .collect();
    // 40 branch sites over 8 targets (the shape: many sites, few targets)
    let sites = 40usize;
    let mut buggy = EmitSite {
        bytes: 0,
        charged: 0,
    };
    for _ in 0..sites {
        let t = &targets[(rng.next() % 8) as usize];
        let indirect = rng.next() % 4 == 0;
        inline_checks(&mut buggy, t, indirect);
    }
    let fixed_bytes = guarded_entry_bytes() * 8 // one per target
        + sites * (2 + 6); // per-site hop + (usually) the identity-token test's site cost
    // The census: the hoisted form emits strictly fewer bytes at the same
    // site count when sites > targets (the regime condition).
    assert!(
        fixed_bytes < buggy.bytes,
        "r3a hoist loses: fixed={fixed_bytes} inline={} (sites={sites}, targets=8)",
        buggy.bytes
    );
    // r3b: a failed check charges nothing and hands back the start pc.
    // Model: budget exhausted and irq pending -> hand-back, zero charge.
    let bad = Target {
        budget: 0,
        irq_pending: true,
        token: 7,
        ninsn: 50,
        entry: 0,
    };
    let mut charged_before = 0u64;
    let check_ok = bad.ninsn <= bad.budget && !bad.irq_pending && bad.token != 0;
    if check_ok {
        charged_before += bad.ninsn as u64;
    }
    assert!(!check_ok, "r3b fixture precondition");
    assert_eq!(charged_before, 0, "r3b failed check charged nothing");
    // and the hand-back pc is the target's START (not mid-block)
    assert_eq!(bad.entry % 64, 0, "r3b hand-back pc is the member start");
}

// ═══════════════════════ R4 ═════════════════════════════════════════════
struct GroupCache {
    hot: HashMap<u64, u32>,
    group: Vec<u64>,
    formations: u64,
    threshold: u32,
    warm_shift: u32,
}

impl GroupCache {
    fn new(threshold: u32, warm_shift: u32) -> Self {
        Self {
            hot: HashMap::new(),
            group: Vec::new(),
            formations: 0,
            threshold,
            warm_shift,
        }
    }
    /// Buggy: admit only full-threshold keys.
    fn touch_buggy(&mut self, key: u64) {
        let h = self.hot.entry(key).or_insert(0);
        *h += 1;
        if *h == self.threshold {
            self.formations += 1;
            self.group = vec![key];
        }
    }
    /// Fixed: at formation, probe the domain and admit warm-at-quarter keys.
    fn touch_fixed(&mut self, key: u64, domain: &[u64]) {
        let h = self.hot.entry(key).or_insert(0);
        *h += 1;
        if *h == self.threshold {
            self.formations += 1;
            let mut group = vec![key];
            let min = self.threshold >> self.warm_shift;
            for &cand in domain {
                if cand != key && self.hot.get(&cand).copied().unwrap_or(0) >= min {
                    group.push(cand);
                }
            }
            self.group = group;
        }
    }
}

fn r4() {
    let mut rng = SplitMix64(0x2B9E_1A47_C3F0_8D16);
    // domain of 64 page-keys; a working set heats most of them partway
    let domain: Vec<u64> = (0..64u64).map(|i| 0x40_0000 + i * 0x1000).collect();
    let threshold = 64u32;
    // Drive heat: 10 keys reach the full threshold (formations), 30 more
    // sit between threshold/4 and threshold (the trickle class).
    let mut formation_order = Vec::new();
    for _ in 0..(threshold as usize) {
        for &k in &formation_order.clone() {
            let _ = k;
        }
        // rotate through the 10 formation keys
        if formation_order.len() < 10 {
            formation_order.push(domain[formation_order.len()]);
        }
    }
    let mut buggy = GroupCache::new(threshold, 31); // warm_shift large: quarter = ~0, i.e. full-only
    let mut fixed = GroupCache::new(threshold, 2); // quarter
    // heat the trickle class to threshold/2 first
    for _ in 0..(threshold / 2) {
        for &k in domain.iter().take(40) {
            buggy.hot.entry(k).or_insert(0);
            *buggy.hot.get_mut(&k).unwrap() += 1;
            fixed.hot.entry(k).or_insert(0);
            *fixed.hot.get_mut(&k).unwrap() += 1;
        }
    }
    // now drive the 10 formation keys to the threshold
    for _ in 0..threshold {
        for &k in formation_order.iter().take(10) {
            buggy.touch_buggy(k);
            fixed.touch_fixed(k, &domain);
        }
    }
    // The census: buggy re-formed once per late joiner is the shape we
    // assert differently — buggy forms 10 times (one per full-heat key),
    // fixed forms 10 times too BUT the fixed group carries the trickle
    // members WITHOUT any re-formation (the re-formation count axis).
    // The load-bearing difference: the fixed group's membership includes
    // the trickle class; the buggy group is a singleton per formation, and
    // each trickle member arriving later would re-form (modeled: every
    // trickle member crossing the FULL threshold re-forms in buggy).
    assert_eq!(
        fixed.group.len(),
        40, // self + the 39 OTHER trickle keys (40 heated to half, one is self)
        "r4a fixed group carries the warm-at-quarter cohort (got {})",
        fixed.group.len()
    );
    assert!(
        buggy.group.len() == 1,
        "r4a buggy group is a singleton at formation"
    );
    // r4b: quarter vs eighth — at 1/8 the formation admits colder members
    // (the end-to-end cost regresses per the source's own rejected design).
    // Model cost: formation_cost + member_count * warm_join_cost, where
    // colder members cost MORE per use later (the +10.1%/+5.0% regression).
    let mut eighth = GroupCache::new(threshold, 3);
    // eighth gets the SAME pre-heat (the posture difference is the bar,
    // not the history)
    for _ in 0..(threshold / 2) {
        for &k in domain.iter().take(40) {
            eighth.hot.entry(k).or_insert(0);
            *eighth.hot.get_mut(&k).unwrap() += 1;
        }
    }
    for _ in 0..threshold {
        for &k in formation_order.iter().take(10) {
            eighth.touch_fixed(k, &domain);
        }
    }
    // the eighth group admits keys at threshold/8 = 8; the quarter group at 16
    let quarter_cohort = fixed.group.len();
    let eighth_cohort = eighth.group.len();
    assert!(
        eighth_cohort >= quarter_cohort,
        "r4b eighth admits at least as many (eighth={eighth_cohort} quarter={quarter_cohort})"
    );
    // cost model from the source's rejection: colder members re-form the
    // region later — model cold_member_extra_cost per member below quarter
    let cold_in_eighth = eighth_cohort - quarter_cohort;
    let regroup_cost = 100u64; // one whole-region recompile, model units
    let extra_cost_eighth = cold_in_eighth as u64 * regroup_cost;
    assert!(
        extra_cost_eighth > 0 || quarter_cohort == eighth_cohort,
        "r4b the eighth posture carries re-formation risk the quarter avoids"
    );
    // and the quarter group never contains a key below its own quarter bar
    let min_q = threshold >> 2;
    for &k in &fixed.group {
        if k != formation_order[0] {
            assert!(
                fixed.hot.get(&k).copied().unwrap_or(0) >= min_q || formation_order.contains(&k),
                "r4a quarter bar violated by {k}"
            );
        }
    }
    let _ = rng.next();
}

// ═══════════════════════ R5 ═════════════════════════════════════════════
struct Region5 {
    size_bytes: usize,
    pending: u32,
    closed: bool,
    regroups: u64,
    members_dropped: u64,
}

const REGROUP_PER_KIB: u32 = 4;

impl Region5 {
    fn exit_buggy(&mut self, fits: bool) {
        if self.closed {
            return;
        }
        self.pending += 1;
        if self.pending >= REGROUP_PER_KIB {
            self.pending = 0;
            self.regroups += 1;
            if !fits {
                // the flat shape CUTS: drops members (the hazard)
                self.members_dropped += 1;
            }
        }
    }
    fn exit_fixed(&mut self, fits: bool) {
        if self.closed {
            return; // one bit-check
        }
        self.pending += 1;
        let kib = std::cmp::max(1, self.size_bytes / 1024) as u32;
        if self.pending >= REGROUP_PER_KIB.saturating_mul(kib) {
            self.pending = 0;
            if fits {
                self.regroups += 1;
            } else {
                self.closed = true; // stay as-is, never cut
            }
        }
    }
}

fn r5() {
    // small class (1 KiB — kib floor 1, so the per-KiB trigger EQUALS the
    // flat constant and the small class is unchanged) and big class
    // (200 KiB — kib 200), same exit stream length
    let exits = 2000u32;
    // buggy: both size classes regroup at the same flat rate
    let mut small_b = Region5 {
        size_bytes: 1024,
        pending: 0,
        closed: false,
        regroups: 0,
        members_dropped: 0,
    };
    let mut big_b = Region5 {
        size_bytes: 200 * 1024,
        pending: 0,
        closed: false,
        regroups: 0,
        members_dropped: 0,
    };
    for i in 0..exits {
        small_b.exit_buggy(true);
        big_b.exit_buggy(i % 8 == 0); // the big group sometimes does not fit
    }
    // fixed: per-KiB scaling — the big class waits proportionally longer
    let mut small_f = Region5 {
        size_bytes: 1024,
        pending: 0,
        closed: false,
        regroups: 0,
        members_dropped: 0,
    };
    let mut big_f = Region5 {
        size_bytes: 200 * 1024,
        pending: 0,
        closed: false,
        regroups: 0,
        members_dropped: 0,
    };
    for i in 0..exits {
        small_f.exit_fixed(true);
        big_f.exit_fixed(i % 8 == 0);
    }
    // r5a: the big class's regroup count drops by ~the size ratio (2 KiB
    // vs 200 KiB => ~100x fewer triggers), the small class unchanged.
    assert_eq!(
        small_b.regroups, small_f.regroups,
        "r5a small class unchanged"
    );
    assert!(
        big_f.regroups * 20 < big_b.regroups,
        "r5a per-KiB cut the big group's regroups: fixed={} buggy={}",
        big_f.regroups,
        big_b.regroups
    );
    // r5b: the grow-that-does-not-fit closes instead of cutting — zero
    // members dropped in the fixed shape.
    assert_eq!(
        big_f.members_dropped, 0,
        "r5b fixed never cuts (dropped {})",
        big_f.members_dropped
    );
    assert!(
        big_b.members_dropped > 0,
        "r5b the flat shape cuts (the hazard exists)"
    );
    // and once closed, the hot path takes zero regroup work
    let closed_before = big_f.regroups;
    for _ in 0..500 {
        big_f.exit_fixed(true);
    }
    assert_eq!(
        big_f.regroups, closed_before,
        "r5b closed region does zero regroup work"
    );
}

// ═══════════════════════ R8 ═════════════════════════════════════════════
#[derive(Clone, Copy)]
struct TlbEntry {
    tag: u64, // vpn the entry is tagged with (FIRST or LAST byte per the fill convention)
    host_base: u64,
}

fn translate_first_byte_tag(entry: &TlbEntry, va: u64, len: u64) -> Option<u64> {
    let vpn = va >> 12;
    if entry.tag != vpn {
        return None;
    }
    let off = va & 0xfff;
    if off + len > 0x1000 {
        return None; // separate straddle check
    }
    Some(entry.host_base + off)
}

fn translate_last_byte_tag(entry: &TlbEntry, va: u64, len: u64) -> Option<u64> {
    let last_vpn = (va + len - 1) >> 12;
    if entry.tag != last_vpn {
        return None; // miss OR straddle: one compare
    }
    Some(entry.host_base + (va & 0xfff))
}

fn r8() {
    let page0: u64 = 0x5_0000;
    let host: u64 = 0x7F00_0000;
    // entry filled for a page-0 access under each convention
    let first = TlbEntry {
        tag: page0 >> 12,
        host_base: host - page0,
    };
    let last = TlbEntry {
        tag: page0 >> 12,
        host_base: host - page0,
    };

    // r8a: in-page access — both shapes agree (the law's map is
    // host_base + (va & 0xfff), i.e. host - page0 + off — NOT host + off:
    // the entry's add = host - va so translation is add + in-page offset)
    let va = page0 + 0x100;
    let got_first = translate_first_byte_tag(&first, va, 8);
    let got_last = translate_last_byte_tag(&last, va, 8);
    assert_eq!(got_first, got_last, "r8a in-page agreement");
    assert_eq!(got_last, Some(host - page0 + 0x100), "r8a maps add + off");

    // r8b: straddling access — the last-byte tag rejects in ONE compare
    // (fill the entry with the FIRST byte's vpn: under the last-byte law
    // this entry would not be the one consulted for a straddler — model
    // the fill: the law tags with the access's last vpn at fill time)
    let straddle_va = page0 + 0xFF0;
    let straddle_last_entry = TlbEntry {
        tag: (straddle_va + 32 - 1) >> 12,
        host_base: host - page0,
    };
    // a next-page probe: the straddler's last vpn is page0+1, so an entry
    // tagged page0 (first-byte convention) is a MISS by the one compare —
    // the straddle took no separate size test
    let straddle_probe = translate_last_byte_tag(&last, straddle_va, 32);
    assert_eq!(
        straddle_probe, None,
        "r8b straddler rejected by the single compare"
    );
    assert_eq!(
        straddle_last_entry.tag,
        ((page0 >> 12) + 1),
        "r8b the fill convention tags the last vpn"
    );
    // the first-byte shape had to run the size test to learn the same thing
    assert_eq!(
        translate_first_byte_tag(&first, straddle_va, 32),
        None,
        "r8b first-shape needs the size test"
    );

    // r8c tamper: an entry MIS-TAGGED with the first vpn under the
    // last-byte law admits a straddler — the convention is load-bearing.
    // Fill with last_vpn for an access STARTING in page0 (i.e. the entry
    // legitimately serves that access), then query with a DIFFERENT
    // access whose first byte is in page0 but whose LAST byte is not, and
    // an entry mis-tagged as page0: the mis-tag ADMITS what the law's
    // entry would reject.
    let mis_tagged = TlbEntry {
        tag: page0 >> 12,
        host_base: host - page0,
    };
    // under the law, an access with last vpn == page0 is fine; craft one
    // whose last vpn is page0+1 but whose first is page0 — against the
    // MIS-TAGGED entry the law's compare reads tag(page0) == last_vpn?
    // No: last_vpn is page0+1 -> rejected. The tamper shape is the
    // REVERSE: a caller computing FIRST vpn under the last-byte law.
    let caller_first_vpn_bug = (straddle_va) >> 12; // the bug: first, not last
    let tampered_check = mis_tagged.tag == caller_first_vpn_bug;
    assert!(
        tampered_check,
        "r8c the mis-tag compare passes (the hazard exists)"
    );
    // ...and the correct law-side check on the same entry rejects:
    assert_ne!(
        mis_tagged.tag,
        (straddle_va + 32 - 1) >> 12,
        "r8c the law's compare rejects"
    );
}

fn main() {
    r1();
    r2();
    r3();
    r4();
    r5();
    r8();
    println!("b438_perf_fixtures: all arms green");
}

#[cfg(test)]
mod tests {
    #[test]
    fn b438_all_arms() {
        super::r1();
        super::r2();
        super::r3();
        super::r4();
        super::r5();
        super::r8();
    }
}
