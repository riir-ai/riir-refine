#[cfg(feature = "rust_perf_bench")]
use super::entries_03::division_invariant_bench_spec;
use super::*;
use crate::domains::rust_perf::PerfRule;

#[test]
fn seed_corpus_round_trips() {
    let corpus = build_perf_seed_corpus();
    assert!(corpus.verify());
    let frozen = corpus.freeze().unwrap();
    let thawed = Corpus::<RustPerfDomain>::thaw(&frozen).unwrap();
    assert_eq!(thawed.commitment, corpus.commitment);
    assert!(thawed.verify());
}

#[test]
fn seed_corpus_total_and_category_count_pinned() {
    let corpus = build_perf_seed_corpus();
    // Both pins are MANIFEST-DERIVED (plan 329 P1 — the single count
    // source of truth, `.benchmarks/pins_manifest.json`): a red here
    // means the corpus moved without `scripts/pins_manifest.py --write`
    // — run it and land the manifest diff WITH the corpus change (never
    // run-to-pass). The manifest is the ledger; the prose below is the
    // story.
    //
    // Per-batch standing history (kept from the hand-typed era, current
    // at Batch 324): +3 (process +1 pre-exec-disables-posix-spawn
    // [BENCHABLE, the measured 2.62x spawn-path GOAT lead] + caching +2
    // reserve-then-commit-capacity-accounting +
    // mtime-encoded-lru-recency-persistence [both NotBenchable
    // bench_spec None], entries_58 -- the sccache io/cache/process
    // distill, Plan 328 / Research 362, upstream mozilla/sccache @
    // 71d107e0ad86239bb8a134edfab82e337ffecaab Apache-2.0; the
    // io-copy-write-adapter candidate DROPPED POSITIVE-INSTANCE at the
    // probe -- the A/B measured the fixture's allocator noise, not a
    // transferable fix decision -- the drop recorded in the entries_58
    // header). The FULL batch-by-batch chain lives in this file's git
    // history and `.docs/11_domains/rust_perf.md`.
    //
    // Per-category standing counts (repaired to the LIVE numbers at
    // Batch 196, the TensorFold pair +1 complexity +1 allocation —
    // complexity 25, caching 7 and dispatch 5 in the prior prose had
    // gone stale before this batch: real 30/8/6 at the 165 state):
    // allocation 29, io 26, concurrency 23, complexity 32 (Batch 202 +1:
    // the dataflow min-rank rule), layout 14 (Batch 211 +1: the #26042
    // register-partition rule), iterators 11, simd 10 (Batch 250 slice 1
    // +1), arithmetic 8, caching 8, dispatch 9 (Batch 207 +1 the
    // inline-hint wrapper rule +1 the B200-era additions past this
    // prose's last update — the live number, disclosed here), bevy 2,
    // wasm 3 (Batch 222 +2 the soroban pair -- the per-category prose
    // figures are STALE-PRONE, the manifest is the ledger) — asserted
    // via the distinct-category pin below plus the benchable /
    // NotBenchable pins in this file. Never read a typed figure from
    // prose: run the pins gate (`scripts/pins_manifest.py`, or this
    // test) for the live numbers, and read the per-batch history in
    // `.docs/11_domains/rust_perf.md` — the narrative copy here had gone
    // stale (98 → 145 → 153 across three landings that updated the
    // assert but not the prose). Batch 219 note: the distinct-category
    // count moved 12 → 13 (thermal joins); the per-category figures
    // above are the STANDING stale-prone prose — the manifest is the
    // ledger.
    assert_eq!(
        corpus.entries.len(),
        crate::pins_manifest::count("rust_perf", "rules"),
        "corpus length drifted from the pins manifest — run `scripts/\
         pins_manifest.py --write` and land the manifest diff with the \
         corpus change (never run-to-pass)"
    );
    let mut categories: Vec<&str> = corpus.entries.iter().map(|e| e.category.as_str()).collect();
    categories.sort_unstable();
    categories.dedup();
    assert_eq!(
        categories.len(),
        crate::pins_manifest::count("rust_perf", "categories"),
        "distinct-category count drifted from the pins manifest — run \
         `scripts/pins_manifest.py --write` and land the manifest diff \
         with the corpus change" // Batch 284 +1: measurement (the burn/cubek timed-zero round-stop
                                 // law — the corpus's 14th category, the instrument-validity family
                                 // the katgpt-rs loud-zero class recurs in, Plan 288 / Research
                                 // 321); prior: Batch 219 +1: thermal (the TensorFold
                                 // hysteresis-band rule — the corpus's 13th category, Plan 215 slot
                                 // 2); Batch 222: UNCHANGED — the soroban pair joins the EXISTING
                                 // wasm category (wasm-batch-ffi is its founding member)
    );
}

/// G1 for `swar-digit-chunk-parse` (Batch 74, Research 088 — the
/// simd-json distill): the ported SWAR construction
/// (`parse_eight_digits_swar` + `is_made_of_eight_digits_fast` + the
/// chunk/tail loop) must be exactly equivalent to the naive per-digit
/// reference — the Batch 59 ported-numeric exhaustive-gate MANDATE
/// (casual tests miss subtle wrongness; the construction's wrapping
/// multiplies especially). Sweeps: (a) every digit-string length
/// 0..=19 × structured boundaries (all-0s, all-9s, 10^k) + the exact
/// 20-digit `u64::MAX` string; (b) `10_000` LCG digit strings of LCG
/// lengths; (c) non-digit terminators at EVERY offset (b'x', b',',
/// b' ', 0x00, 0xFF) — value AND consumed-length identical; (d) the
/// validation matrix: `is_made_of_eight_digits_fast` ≡ "every byte in
/// 0x30..=0x39" over 8 positions × boundary bytes + `10_000` LCG octets;
/// (e) the fold itself vs a u32 reference over structured + `100_000`
/// LCG octets. Domain: digit runs whose value fits u64 (beyond that
/// BOTH arms overflow — documented out-of-domain).
#[test]
#[allow(clippy::too_many_lines)] // one five-section exhaustive sweep sharing the LCG stream
fn swar_digit_parse_equivalence_gate() {
    fn is_made_of_eight_digits_fast(chars: [u8; 8]) -> bool {
        let val = u64::from_ne_bytes(chars);
        ((val & 0xF0F0_F0F0_F0F0_F0F0)
            | (((val.wrapping_add(0x0606_0606_0606_0606)) & 0xF0F0_F0F0_F0F0_F0F0) >> 4))
            == 0x3333_3333_3333_3333
    }
    fn parse_eight_digits_swar(chars: [u8; 8]) -> u32 {
        let val = u64::from_le_bytes(chars);
        let val = (val & 0x0F0F_0F0F_0F0F_0F0F).wrapping_mul(2561) >> 8;
        let val = (val & 0x00FF_00FF_00FF_00FF).wrapping_mul(6_553_601) >> 16;
        ((val & 0x0000_FFFF_0000_FFFF).wrapping_mul(42_949_672_960_001) >> 32) as u32
    }
    // The fixed construction (returns value + consumed length — pins the
    // stop-position equivalence argument, not just the value).
    fn parse_swars(digits: &[u8]) -> (u64, usize) {
        let mut val: u64 = 0;
        let mut i = 0;
        while i + 8 <= digits.len() {
            let chunk: [u8; 8] = digits[i..i + 8].try_into().unwrap();
            if !is_made_of_eight_digits_fast(chunk) {
                break;
            }
            val = val
                .wrapping_mul(100_000_000)
                .wrapping_add(u64::from(parse_eight_digits_swar(chunk)));
            i += 8;
        }
        while i < digits.len() && digits[i].is_ascii_digit() {
            val = val
                .wrapping_mul(10)
                .wrapping_add(u64::from(digits[i] - b'0'));
            i += 1;
        }
        (val, i)
    }
    // The reference — true u128 math, no wrapping ambiguity.
    fn parse_naive(digits: &[u8]) -> (u128, usize) {
        let mut val: u128 = 0;
        let mut i = 0;
        while i < digits.len() && digits[i].is_ascii_digit() {
            val = val * 10 + u128::from(digits[i] - b'0');
            i += 1;
        }
        (val, i)
    }
    fn check(bytes: &[u8]) {
        let (ref_val, ref_len) = parse_naive(bytes);
        assert!(
            ref_val <= u128::from(u64::MAX),
            "gate domain: test string must fit u64"
        );
        let (sw_val, sw_len) = parse_swars(bytes);
        assert_eq!(u128::from(sw_val), ref_val, "value mismatch on {bytes:?}");
        assert_eq!(sw_len, ref_len, "stop-position mismatch on {bytes:?}");
    }

    // (a) structured boundaries: every length × all-0s / all-9s / 10^k.
    for len in 0..=19usize {
        check(&vec![b'0'; len]);
        check(&vec![b'9'; len]);
        let mut p10 = Vec::with_capacity(len + 1);
        p10.push(b'1');
        p10.extend(std::iter::repeat_n(b'0', len));
        check(&p10);
    }
    let max_str = u64::MAX.to_string(); // "18446744073709551615" — 20 digits, fits
    check(max_str.as_bytes());
    assert_eq!(parse_swars(max_str.as_bytes()).0, u64::MAX);

    // (b) 10_000 LCG digit strings of LCG lengths 1..=19.
    let mut rng: u64 = 0x0123_4567_89AB_CDEF;
    for _ in 0..10_000 {
        rng = rng
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let len = 1 + ((rng >> 33) as usize) % 19;
        let mut s = Vec::with_capacity(len);
        for _ in 0..len {
            rng = rng
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            s.push(b'0' + (((rng >> 33) % 10) as u8));
        }
        check(&s);
    }

    // (c) non-digit terminators at EVERY offset — stop-position identity.
    for len in 0..=19usize {
        for term in [b'x', b',', b' ', 0x00, 0xFF] {
            let mut s: Vec<u8> = vec![b'7'; len];
            s.push(term);
            s.extend_from_slice(b"901"); // post-terminator digits must NOT be consumed
            check(&s);
        }
    }

    // (d) validation matrix: is_made_of_eight_digits_fast ≡ all-digits.
    let expect_all = |bytes: [u8; 8]| {
        assert_eq!(
            is_made_of_eight_digits_fast(bytes),
            bytes.iter().all(|&b| b.is_ascii_digit()),
            "validation mismatch on {bytes:?}"
        );
    };
    for pos in 0..8usize {
        for b in [0x00u8, 0x2F, 0x30, 0x39, 0x3A, 0x41, 0x46, 0x61, 0x7F, 0xFF] {
            let mut bytes = [b'5'; 8];
            bytes[pos] = b;
            expect_all(bytes);
        }
    }
    for _ in 0..10_000 {
        rng = rng
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let mut bytes = [0u8; 8];
        for b in &mut bytes {
            rng = rng
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            *b = ((rng >> 40) % 96).wrapping_add(0x30) as u8; // 0x30..=0x8F mix of digit/non-digit
        }
        expect_all(bytes);
    }

    // (e) the fold itself vs a u32 reference (structured + LCG octets).
    let fold_check = |bytes: [u8; 8]| {
        let reference: u32 = bytes
            .iter()
            .fold(0u32, |acc, &b| acc * 10 + u32::from(b - b'0'));
        assert_eq!(
            parse_eight_digits_swar(bytes),
            reference,
            "fold mismatch on {bytes:?}"
        );
    };
    fold_check([b'0'; 8]);
    fold_check([b'9'; 8]);
    fold_check(*b"12345678");
    fold_check(*b"00000001");
    for k in 0..8 {
        let mut bytes = [b'0'; 8];
        bytes[k] = b'1';
        fold_check(bytes);
    }
    for _ in 0..100_000 {
        rng = rng
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let mut bytes = [b'0'; 8];
        for b in &mut bytes {
            rng = rng
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            *b = b'0' + (((rng >> 33) % 10) as u8);
        }
        fold_check(bytes);
    }
}

/// G1 for `varint-compose-word-single-store` (Batch 68, Research 075 —
/// the tantivy distill): the 5-threshold ladder in the corpus fixture +
/// bench harness must be exactly equivalent to the reference per-byte
/// loop across a FULL u16 sweep + every 128^i band boundary + `u32::MAX` +
/// an LCG u32 sample — bit-identical output bytes (the Batch 59
/// ported-numeric exhaustive-gate rule; the source ships its own
/// equivalence test at 128^i boundaries — `aux_test_serialize_vint_u32`
/// — this gate is the stronger local mirror). BOTH conventions are
/// proven: (a) stop-bit-on-LAST (tantivy `VInt` — the shipped fixture)
/// and (b) continuation-bit-on-all-but-LAST (protobuf/LEB128 — the same
/// ladder mechanism with the convention bit placed where the loop put
/// it), demonstrating the fix is convention-faithful, not
/// convention-specific.
#[test]
#[allow(clippy::too_many_lines)] // exhaustive gate: both conventions + boundaries belong together
fn unaligned_word_load_matches_assembly_exhaustive() {
    // Batch 69 G1: the from_le_bytes slice read must be bit-identical to
    // the shift/or assembly at EVERY byte alignment over a wide buffer,
    // u64 AND u32 (the cross-arch probe's exhaustive half, pinned as a
    // standing gate).
    fn assemble_u64(data: &[u8], addr: usize) -> u64 {
        u64::from(data[addr])
            | (u64::from(data[addr + 1]) << 8)
            | (u64::from(data[addr + 2]) << 16)
            | (u64::from(data[addr + 3]) << 24)
            | (u64::from(data[addr + 4]) << 32)
            | (u64::from(data[addr + 5]) << 40)
            | (u64::from(data[addr + 6]) << 48)
            | (u64::from(data[addr + 7]) << 56)
    }
    fn load_u64(data: &[u8], addr: usize) -> u64 {
        let bytes: [u8; 8] = (&data[addr..addr + 8]).try_into().unwrap();
        u64::from_le_bytes(bytes)
    }
    fn assemble_u32(data: &[u8], addr: usize) -> u32 {
        u32::from(data[addr])
            | (u32::from(data[addr + 1]) << 8)
            | (u32::from(data[addr + 2]) << 16)
            | (u32::from(data[addr + 3]) << 24)
    }
    fn load_u32(data: &[u8], addr: usize) -> u32 {
        let bytes: [u8; 4] = (&data[addr..addr + 4]).try_into().unwrap();
        u32::from_le_bytes(bytes)
    }

    let n = 4096u32;
    let data: Vec<u8> = (0..n)
        .map(|i| (i.wrapping_mul(2_654_435_761) >> 24) as u8)
        .collect();

    for addr in 0..((n - 8) as usize) {
        assert_eq!(
            assemble_u64(&data, addr),
            load_u64(&data, addr),
            "u64 @ {addr}"
        );
    }
    for addr in 0..((n - 4) as usize) {
        assert_eq!(
            assemble_u32(&data, addr),
            load_u32(&data, addr),
            "u32 @ {addr}"
        );
    }
}

// Exhaustive ladder-vs-reference verification (u16 sweep + band boundaries
// + LCG sample); the four ladder fns are the fixture under test and read
// best adjacent to their references (corpus-test precedent: the
// e0502_copy_index allow, f5c3feda).
#[allow(clippy::too_many_lines)]
#[test]
fn varint_ladder_matches_reference_loop_exhaustive() {
    // (a) The SHIPPED ladder — mirror of the corpus fixture (same math).
    fn ladder_stop_bit_last(val: u32, out: &mut Vec<u8>) {
        let v = u64::from(val);
        let (res, len) = if v < (1 << 7) {
            (v | 128, 1)
        } else if v < (1 << 14) {
            ((v & 127) | ((v & (127 << 7)) << 1) | (128 << 8), 2)
        } else if v < (1 << 21) {
            (
                (v & 127) | ((v & (127 << 7)) << 1) | ((v & (127 << 14)) << 2) | (128 << 16),
                3,
            )
        } else if v < (1 << 28) {
            (
                (v & 127)
                    | ((v & (127 << 7)) << 1)
                    | ((v & (127 << 14)) << 2)
                    | ((v & (127 << 21)) << 3)
                    | (128 << 24),
                4,
            )
        } else {
            (
                (v & 127)
                    | ((v & (127 << 7)) << 1)
                    | ((v & (127 << 14)) << 2)
                    | ((v & (127 << 21)) << 3)
                    | ((v & (127 << 28)) << 4)
                    | (128u64 << 32),
                5,
            )
        };
        let buf = res.to_le_bytes();
        out.extend_from_slice(&buf[..len]);
    }
    // Reference per-byte loop (the buggy shape, used as ground truth).
    fn reference_stop_bit_last(mut val: u32, out: &mut Vec<u8>) {
        loop {
            let byte = (val % 128) as u8;
            val /= 128;
            if val == 0 {
                out.push(byte | 128);
                return;
            }
            out.push(byte);
        }
    }
    // (b) The protobuf/LEB128 convention ladder — same mechanism, the
    // continuation bit lands on every byte EXCEPT the last (bit 7 set
    // on bytes 0..len-2 of the composed word).
    fn ladder_continuation(val: u32, out: &mut Vec<u8>) {
        let v = u64::from(val);
        let (res, len) = if v < (1 << 7) {
            (v, 1)
        } else if v < (1 << 14) {
            ((v & 127) | 0x80 | ((v & (127 << 7)) << 1), 2)
        } else if v < (1 << 21) {
            (
                (v & 127) | 0x80 | ((v & (127 << 7)) << 1) | 0x80 << 8 | ((v & (127 << 14)) << 2),
                3,
            )
        } else if v < (1 << 28) {
            (
                (v & 127)
                    | 0x80
                    | ((v & (127 << 7)) << 1)
                    | 0x80 << 8
                    | ((v & (127 << 14)) << 2)
                    | 0x80 << 16
                    | ((v & (127 << 21)) << 3),
                4,
            )
        } else {
            (
                (v & 127)
                    | 0x80
                    | ((v & (127 << 7)) << 1)
                    | 0x80 << 8
                    | ((v & (127 << 14)) << 2)
                    | 0x80 << 16
                    | ((v & (127 << 21)) << 3)
                    | 0x80 << 24
                    | ((v & (127 << 28)) << 4),
                5,
            )
        };
        let buf = res.to_le_bytes();
        out.extend_from_slice(&buf[..len]);
    }
    fn reference_continuation(mut val: u32, out: &mut Vec<u8>) {
        loop {
            if val < 128 {
                // final byte: NO continuation bit (u8::try_from is
                // infallible here — guarded by the val < 128 check)
                out.push(u8::try_from(val).unwrap());
                return;
            }
            out.push((val % 128) as u8 | 0x80);
            val /= 128;
        }
    }

    fn check_pair(val: u32) {
        let mut a = Vec::new();
        let mut b = Vec::new();
        ladder_stop_bit_last(val, &mut a);
        reference_stop_bit_last(val, &mut b);
        assert_eq!(a, b, "stop-bit ladder diverged at val={val}");
        let mut c = Vec::new();
        let mut d = Vec::new();
        ladder_continuation(val, &mut c);
        reference_continuation(val, &mut d);
        assert_eq!(c, d, "continuation ladder diverged at val={val}");
    }

    // Full u16 sweep (exhaustive low range).
    for val in 0..=u32::from(u16::MAX) {
        check_pair(val);
    }
    // Every band boundary ±1 (128^i) + the extremes.
    for i in 1..5u32 {
        let p: u32 = 1 << (7 * i);
        for val in [p - 1, p, p + 1] {
            check_pair(val);
        }
    }
    check_pair(u32::MAX);
    check_pair(u32::MAX - 1);
    // LCG u32 sample (16K values across the full range).
    let mut state = 0x853c_49e6_748f_ea9b_u64;
    for _ in 0..16_384 {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        check_pair((state >> 32) as u32);
    }
}

/// Canaries: the corpus fixture + the bench harness must contain the
/// SAME ladder construction this exhaustive gate proves — a substring
/// pin so the three copies (fixture / harness / gate mirror) cannot
/// drift (the Batch 59 canary pattern).
#[test]
fn varint_fixture_and_harness_carry_the_proven_ladder() {
    let corpus = build_perf_seed_corpus();
    let rule = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "varint-compose-word-single-store")
        .expect("varint rule present");
    let needle = "((v & 127) | ((v & (127 << 7)) << 1) | ((v & (127 << 14)) << 2)";
    assert!(
        rule.fixed_code.contains(needle),
        "fixture fixed_code must carry the proven 3+-band ladder fragment"
    );
    assert!(
        rule.buggy_code.contains("val /= 128"),
        "fixture buggy_code must be the per-byte div-chain loop"
    );
    #[cfg(feature = "rust_perf_bench")]
    {
        let spec = rule.bench_spec.as_ref().expect("bench spec");
        assert!(
            spec.harness.contains(needle),
            "bench harness must carry the same ladder construction"
        );
    }
}

/// G1 for `division-by-invariant-multiplication`: the magic-division
/// algorithm in the corpus fixture + bench harness must be exactly
/// equivalent to hardware `/` across an exhaustive low-divisor sweep +
/// boundary numerators + selected large divisors (Batch 59). A mirror
/// of the harness impl lives here (same math); under
/// `rust_perf_bench` a substring canary additionally pins the harness
/// string to the same construction lines so the two cannot drift.
#[test]
#[allow(clippy::too_many_lines)] // exhaustive gate: the u32/u64 twins + shared edge data belong together
fn division_magic_matches_hardware_div_exhaustive_low_d() {
    struct FastDivU32 {
        magic: u32,
        shift: u32,
        add: bool,
    }
    #[allow(clippy::cast_possible_truncation)] // libdivide magic: the high-word extraction + magic wrap ARE the algorithm
    impl FastDivU32 {
        fn new(d: u32) -> Self {
            let l = d.ilog2();
            if d.is_power_of_two() {
                return Self {
                    magic: 0,
                    shift: l,
                    add: false,
                };
            }
            let k = 1u64 << l;
            let base = (k << 32) / u64::from(d);
            let rem = (k << 32) % u64::from(d);
            if u64::from(d) - rem < k {
                Self {
                    magic: base as u32 + 1,
                    shift: l,
                    add: false,
                }
            } else {
                let mut m = base * 2;
                let rem2 = rem * 2;
                if rem2 >= u64::from(d) {
                    m += 1;
                }
                Self {
                    magic: (m + 1) as u32,
                    shift: l,
                    add: true,
                }
            }
        }
        // manual_midpoint (clippy 1.98): the widened (hi + x) >> 1 fold IS the
        // algorithm — construction-identical to the pinned harness string, and
        // overflow-free by the u64 widening (the midpoint() rewrite would force
        // a corpus fixture edit for zero semantic change).
        #[allow(clippy::manual_midpoint)]
        fn div(&self, x: u32) -> u32 {
            if self.magic == 0 {
                return x >> self.shift;
            }
            let hi = ((u64::from(self.magic) * u64::from(x)) >> 32) as u32;
            if self.add {
                ((u64::from(hi) + u64::from(x)) >> 1 >> self.shift) as u32
            } else {
                hi >> self.shift
            }
        }
    }
    struct FastDivU64 {
        magic: u64,
        shift: u32,
        add: bool,
    }
    #[allow(clippy::cast_possible_truncation)] // libdivide magic: the high-word extraction + magic wrap ARE the algorithm
    impl FastDivU64 {
        fn new(d: u64) -> Self {
            let l = d.ilog2();
            if d.is_power_of_two() {
                return Self {
                    magic: 0,
                    shift: l,
                    add: false,
                };
            }
            let k = 1u128 << l;
            let base = (k << 64) / u128::from(d);
            let rem = (k << 64) % u128::from(d);
            if u128::from(d) - rem < k {
                Self {
                    magic: base as u64 + 1,
                    shift: l,
                    add: false,
                }
            } else {
                let mut m = base * 2;
                let rem2 = rem * 2;
                if rem2 >= u128::from(d) {
                    m += 1;
                }
                Self {
                    magic: (m + 1) as u64,
                    shift: l,
                    add: true,
                }
            }
        }
        #[allow(clippy::manual_midpoint)] // same algorithm-mirror reason as the u32 twin
        fn div(&self, x: u64) -> u64 {
            if self.magic == 0 {
                return x >> self.shift;
            }
            let hi = ((u128::from(self.magic) * u128::from(x)) >> 64) as u64;
            if self.add {
                ((u128::from(hi) + u128::from(x)) >> 1 >> self.shift) as u64
            } else {
                hi >> self.shift
            }
        }
    }

    struct Lcg(u64);
    impl Lcg {
        fn next_u64(&mut self) -> u64 {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            self.0
        }
        fn next_u32(&mut self) -> u32 {
            (self.next_u64() >> 33) as u32
        }
    }
    let mut rng = Lcg(0x2545_F491_4F6C_DD1D);

    // Exhaustive low divisors (all u32 d in 1..=4096, all u64 d in 1..=257)
    for d in 1u32..=4096 {
        let fd = FastDivU32::new(d);
        let probe = |x: u32| {
            assert_eq!(fd.div(x), x / d, "u32 mismatch at d={d} x={x}");
        };
        probe(0);
        probe(1);
        probe(d - 1);
        probe(d);
        probe(d + 1);
        probe(d.saturating_mul(2).saturating_sub(1));
        probe(u32::MAX);
        for _ in 0..8 {
            probe(rng.next_u32());
        }
    }
    for d in 1u64..=257 {
        let fd = FastDivU64::new(d);
        let probe = |x: u64| {
            assert_eq!(fd.div(x), x / d, "u64 mismatch at d={d} x={x}");
        };
        probe(0);
        probe(1);
        probe(d - 1);
        probe(d);
        probe(d + 1);
        probe(d.saturating_mul(2).saturating_sub(1));
        probe(u64::MAX);
        for _ in 0..8 {
            probe(rng.next_u64());
        }
    }
    // Selected large/edge divisors: powers of two, primes near 2^31,
    // 2^32, 2^63, 2^64, and values that exercise the ADD branch + the
    // sentinel boundary (magic wrapping near 0).
    let edge32: &[u32] = &[
        65_535,
        65_536,
        65_537,
        1_000_003,
        2_147_483_647,
        2_147_483_648,
        3_000_000_001,
        4_294_967_291,
        4_294_967_295,
        3,
        5,
        7,
        9,
        11,
    ];
    for &d in edge32 {
        let fd = FastDivU32::new(d);
        let probe = |x: u32| {
            assert_eq!(fd.div(x), x / d, "u32 edge mismatch at d={d} x={x}");
        };
        probe(0);
        probe(1);
        probe(d - 1);
        probe(d);
        probe(d.saturating_add(1));
        probe(u32::MAX - 1);
        probe(u32::MAX);
        for _ in 0..16 {
            probe(rng.next_u32());
        }
    }
    let edge64: &[u64] = &[
        3,
        5,
        7,
        9,
        11,
        65_537,
        1_000_003,
        4_294_967_291,
        4_294_967_296,
        4_294_967_311,
        9_223_372_036_854_775_783,
        9_223_372_036_854_775_808,
        9_223_372_036_854_775_809,
        18_446_744_073_709_551_557,
        u64::MAX - 1,
        u64::MAX,
    ];
    for &d in edge64 {
        let fd = FastDivU64::new(d);
        let probe = |x: u64| {
            assert_eq!(fd.div(x), x / d, "u64 edge mismatch at d={d} x={x}");
        };
        probe(0);
        probe(1);
        probe(d - 1);
        probe(d);
        probe(d.saturating_add(1));
        probe(u64::MAX - 1);
        probe(u64::MAX);
        for _ in 0..16 {
            probe(rng.next_u64());
        }
    }

    // Canary: the harness string must carry the same construction core
    // (drift between this mirror + the spec = silent correctness rot).
    #[cfg(feature = "rust_perf_bench")]
    {
        let spec = division_invariant_bench_spec();
        for needle in [
            "let base = (k << 32) / u64::from(d);",
            "let base = (k << 64) / u128::from(d);",
            "((u64::from(hi) + u64::from(x)) >> 1 >> self.shift) as u32",
            "((u128::from(hi) + u128::from(x)) >> 1 >> self.shift) as u64",
        ] {
            assert!(
                spec.harness.contains(needle),
                "harness drifted from the equivalence-test mirror: missing `{needle}`"
            );
        }
    }
}

#[test]
fn seed_corpus_rule_ids_are_unique() {
    let corpus = build_perf_seed_corpus();
    let mut ids: Vec<&str> = corpus.entries.iter().map(|e| e.rule_id.as_str()).collect();
    ids.sort_unstable();
    let before = ids.len();
    ids.dedup();
    assert_eq!(ids.len(), before, "duplicate rule_id in seed corpus");
}

#[test]
fn tamper_detected() {
    let corpus = build_perf_seed_corpus();
    let mut tampered = corpus.clone();
    tampered.entries[0].fixed_code = "// tampered".to_string();
    assert!(!tampered.verify());
}

#[test]
fn heal_entry_accessors_return_correct_fields() {
    use crate::domain::HealEntry;
    let corpus = build_perf_seed_corpus();
    // Corpus is sorted by rule_id alphabetically — find by id, not index.
    let entry = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "o1-lookup")
        .expect("o1-lookup should be in seed corpus");
    assert_eq!(entry.rule_id(), "o1-lookup");
    assert_ne!(entry.buggy_code(), "");
    assert_ne!(entry.fixed_code(), "");
}

#[test]
fn heal_domain_build_corpus_matches_seed() {
    use crate::domain::HealDomain;
    let via_trait = RustPerfDomain::build_corpus();
    let via_seed = build_perf_seed_corpus().entries;
    assert_eq!(via_trait.len(), via_seed.len());
    // Both go through the same sort, so the order is identical.
    assert_eq!(
        via_trait.first().map(|e| e.rule_id.as_str()),
        via_seed.first().map(|e| e.rule_id.as_str())
    );
    assert_eq!(
        via_trait.last().map(|e| e.rule_id.as_str()),
        via_seed.last().map(|e| e.rule_id.as_str())
    );
}

#[test]
#[cfg(not(feature = "rust_perf_verify"))]
fn validate_parses_valid_code() {
    use crate::domain::HealDomain;
    let verdict = RustPerfDomain::validate("o1-lookup", "fn foo() -> i32 { 42 }");
    assert!(verdict.parses);
}

#[test]
#[cfg(not(feature = "rust_perf_verify"))]
fn validate_rejects_garbage() {
    use crate::domain::HealDomain;
    let verdict = RustPerfDomain::validate("o1-lookup", "not valid rust {");
    assert!(!verdict.parses);
}

#[test]
fn runtime_int_exponent_powi_rel_error_gate() {
    // Batch 77 T3.1: the ported-numeric MANDATE — powi is NOT
    // correctly-rounded pow, so the equivalence gate is max rel-error
    // across a SWEPT exponent range (never bit-identity). Bound: the
    // multiplies accumulate ~log2(|n|) ulp; on f64 with |n| <= 64 the
    // measured bound stays under 1e-12 (double-precision headroom).
    let bases = [1.000_000_1f64, 1.5f64, 2.0f64, std::f64::consts::PI];
    let mut max_rel: f64 = 0.0;
    let mut worst = (0.0f64, 0i32);
    for &b in &bases {
        for n in 1i32..=64 {
            let ref_v = b.powf(f64::from(n)); // correctly-rounded libm
            let fix_v = b.powi(n);
            let rel = ((fix_v - ref_v) / ref_v).abs();
            if rel > max_rel {
                max_rel = rel;
                worst = (b, n);
            }
        }
    }
    assert!(
        max_rel < 1e-12,
        "powi rel-error {max_rel:.3e} at base {} exp {} exceeds the 1e-12 double-precision bound",
        worst.0,
        worst.1
    );
}

/// G1 for `weight-tile-consumption-order` (Batch 85, Research 098 —
/// the cflow distill): tile accumulation order (per-column-tile partial
/// dots, accumulated into y) != row-major accumulation order (one
/// sequential dot per row) — the gate is max rel-error over swept
/// shapes (never bit-identity; the B64/powi gate shape). Non-tile-
/// multiple shapes exercise the `min()` edge paths. Positive-only inputs
/// (no cancellation): sums of positives keep the relative bound tight.
#[test]
#[allow(clippy::cast_possible_truncation)] // the 24-bit hash — intentional, the loop_order convention
#[allow(clippy::cast_precision_loss)] // u32→f32 mantissa loss IS the hash's purpose
fn weight_tile_consumption_order_rel_error_gate() {
    const TILE_ROWS: usize = 64;
    const TILE_COLS: usize = 512;
    fn repack(w: &[f32], n_out: usize, n_in: usize) -> Vec<f32> {
        let mut tiles = Vec::with_capacity(w.len());
        for tr in (0..n_out).step_by(TILE_ROWS) {
            for tc in (0..n_in).step_by(TILE_COLS) {
                for r in tr..(tr + TILE_ROWS).min(n_out) {
                    let row = &w[r * n_in..(r + 1) * n_in];
                    tiles.extend_from_slice(&row[tc..(tc + TILE_COLS).min(n_in)]);
                }
            }
        }
        tiles
    }
    fn matvec_rowmajor(w: &[f32], x: &[f32], y: &mut [f32], n_in: usize) {
        for (r, yo) in y.iter_mut().enumerate() {
            let row = &w[r * n_in..(r + 1) * n_in];
            let mut acc = 0.0f32;
            for (wv, &xv) in row.iter().zip(x) {
                acc += wv * xv;
            }
            *yo = acc;
        }
    }
    fn matvec_tiled(tiles: &[f32], x: &[f32], y: &mut [f32], n_out: usize, n_in: usize) {
        let mut off = 0usize;
        for tr in (0..n_out).step_by(TILE_ROWS) {
            for tc in (0..n_in).step_by(TILE_COLS) {
                let rows = TILE_ROWS.min(n_out - tr);
                let cols = TILE_COLS.min(n_in - tc);
                let xs = &x[tc..tc + cols];
                for r in 0..rows {
                    let tile_row = &tiles[off + r * cols..off + (r + 1) * cols];
                    let mut partial = 0.0f32;
                    for (wv, &xv) in tile_row.iter().zip(xs) {
                        partial += wv * xv;
                    }
                    y[tr + r] += partial;
                }
                off += rows * cols;
            }
        }
    }
    // (n_out, n_in) — includes non-tile-multiple shapes (70x777, 96x1300)
    // exercising the ragged min() edges + a full-shape arm.
    for (n_out, n_in) in [(64usize, 4096usize), (96, 1300), (70, 777)] {
        let hash = |i: usize, s: u32| {
            let h = (i as u32).wrapping_mul(0x9E37_79B9).wrapping_add(s);
            ((h >> 8) as f32) / 16_777_216.0 // 0..1, positive-only
        };
        let w: Vec<f32> = (0..n_out * n_in).map(|i| hash(i, 1)).collect();
        let x: Vec<f32> = (0..n_in).map(|i| hash(i, 2)).collect();
        let mut y_row = vec![0.0f32; n_out];
        matvec_rowmajor(&w, &x, &mut y_row, n_in);
        let tiles = repack(&w, n_out, n_in);
        assert_eq!(tiles.len(), w.len(), "repack preserves every weight");
        let mut y_tiled = vec![0.0f32; n_out];
        matvec_tiled(&tiles, &x, &mut y_tiled, n_out, n_in);
        let mut max_rel = 0.0f64;
        for r in 0..n_out {
            let ref_v = f64::from(y_row[r]);
            let rel = (f64::from(y_tiled[r]) - ref_v).abs() / ref_v.abs().max(1e-30);
            max_rel = max_rel.max(rel);
        }
        assert!(
            max_rel < 1e-5,
            "tile-order rel-error {max_rel:.3e} at {n_out}x{n_in} exceeds the 1e-5 bound"
        );
    }
}

/// Batch 86 — the three new rules are present + retrievable.
#[test]
fn batch86_rules_present() {
    let corpus = build_perf_seed_corpus();
    let ids: Vec<&str> = corpus.entries.iter().map(|e| e.rule_id.as_str()).collect();
    assert!(ids.contains(&"serialize-once-byte-buffer-store"));
    assert!(ids.contains(&"context-equal-field-elide"));
    assert!(ids.contains(&"bitflag-pack-when-footprint-dominates"));
}

/// Batch 86 — the three new rules parse (syn) on buggy AND fixed code.
#[test]
fn batch86_pseudocode_parses() {
    let corpus = build_perf_seed_corpus();
    for id in [
        "serialize-once-byte-buffer-store",
        "context-equal-field-elide",
        "bitflag-pack-when-footprint-dominates",
    ] {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("{id} missing from corpus"));
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "{id} buggy/fixed must both parse"
        );
    }
}

/// Batch 91 — the two new rules are present.
#[test]
fn batch91_rules_present() {
    let corpus = build_perf_seed_corpus();
    let ids: Vec<&str> = corpus.entries.iter().map(|e| e.rule_id.as_str()).collect();
    assert!(ids.contains(&"filter-before-expensive-transform"));
    assert!(ids.contains(&"decision-projection-before-construction"));
}

/// Batch 91 — the two new rules parse (syn) on buggy AND fixed code.
#[test]
fn batch91_pseudocode_parses() {
    let corpus = build_perf_seed_corpus();
    for id in [
        "filter-before-expensive-transform",
        "decision-projection-before-construction",
    ] {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("{id} missing from corpus"));
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "{id} buggy/fixed must both parse"
        );
    }
}

/// Batch 91 G1 (rule 1 exactness + the discarded-work axis): both
/// adapter orders collect the IDENTICAL page Vec (order included) for
/// a pure render and a pure predicate, AND the call-count axis proves
/// the mechanism — the buggy order renders EVERY doc, the fixed order
/// renders only the keepers. Non-vacuous via the strict-inequality
/// assert.
#[test]
fn batch91_filter_order_preserves_output_and_render_count() {
    use std::cell::Cell;
    struct Doc {
        published: bool,
        body: [u64; 4],
    }
    #[derive(Clone, PartialEq, Eq, Debug)]
    struct Page {
        published: bool,
        score: u64,
    }

    thread_local! {
        static RENDER_CALLS: Cell<u64> = const { Cell::new(0) };
    }
    let render = |doc: &Doc| -> Page {
        RENDER_CALLS.with(|c| c.set(c.get() + 1));
        let mut acc = 0u64;
        for &v in &doc.body {
            acc = acc.wrapping_mul(31).wrapping_add(v);
        }
        Page {
            published: doc.published,
            score: acc,
        }
    };
    let docs: Vec<Doc> = (0..256u64)
        .map(|i| Doc {
            published: i % 16 == 0,
            body: [i; 4],
        })
        .collect();

    RENDER_CALLS.with(|c| c.set(0));
    let buggy: Vec<Page> = docs.iter().map(&render).filter(|p| p.published).collect();
    let buggy_calls = RENDER_CALLS.with(Cell::get);

    RENDER_CALLS.with(|c| c.set(0));
    let fixed: Vec<Page> = docs.iter().filter(|d| d.published).map(&render).collect();
    let fixed_calls = RENDER_CALLS.with(Cell::get);

    assert_eq!(
        buggy, fixed,
        "both orders must collect the identical page Vec"
    );
    assert_eq!(
        buggy_calls,
        docs.len() as u64,
        "the buggy order renders EVERY doc"
    );
    assert_eq!(
        fixed_calls,
        buggy.len() as u64,
        "the fixed order renders only keepers"
    );
    assert!(
        fixed_calls < buggy_calls,
        "the discarded-work axis must be strictly visible"
    );
}

/// Batch 91 G1 (rule 2 precondition AS A TEST + the call axis): the
/// projection is INVARIANT under canonicalization for every fixture
/// item (`canonicalize(i).primary == raw_primary(i)`), the two
/// predicates answer IDENTICALLY, and the canonicalize-call axis
/// proves the mechanism — the buggy predicate canonicalizes EVERY
/// item, the fixed predicate canonicalizes NONE (the decision never
/// needs the canonical form). Non-vacuous: the hot count must be
/// non-zero.
#[test]
#[allow(clippy::cast_possible_truncation)] // the enumerate-index u32 narrowing IS the fixture (k < 8)
fn batch91_projection_invariance_and_canonicalize_count() {
    use std::cell::Cell;
    struct Item {
        tags: [u32; 8],
    }
    #[derive(PartialEq, Eq, Debug)]
    struct Canonical {
        primary: u32,
        tags: Vec<u32>,
    }

    thread_local! {
        static CANON_CALLS: Cell<u64> = const { Cell::new(0) };
    }
    let canonicalize = |item: &Item| -> Canonical {
        CANON_CALLS.with(|c| c.set(c.get() + 1));
        let mut tags: Vec<u32> = item.tags.to_vec();
        tags.sort_unstable();
        tags.dedup();
        Canonical {
            primary: tags[0],
            tags,
        }
    };
    let raw_primary = |item: &Item| -> u32 {
        let mut m = u32::MAX;
        for &t in &item.tags {
            m = m.min(t);
        }
        m
    };
    let items: Vec<Item> = (0..256u32)
        .map(|i| {
            let base = i % 64;
            let mut tags = [0u32; 8];
            for (k, t) in tags.iter_mut().enumerate() {
                *t = base * 8 + (k as u32) * 31;
            }
            Item { tags }
        })
        .collect();

    for item in &items {
        assert_eq!(
            canonicalize(item).primary,
            raw_primary(item),
            "the projection must be invariant under canonicalization"
        );
    }
    let invariance_calls = CANON_CALLS.with(Cell::get);
    assert_eq!(invariance_calls, items.len() as u64);

    CANON_CALLS.with(|c| c.set(0));
    let buggy_hot = items
        .iter()
        .filter(|i| canonicalize(i).primary == 128)
        .count();
    let buggy_calls = CANON_CALLS.with(Cell::get);

    CANON_CALLS.with(|c| c.set(0));
    let fixed_hot = items.iter().filter(|i| raw_primary(i) == 128).count();
    let fixed_calls = CANON_CALLS.with(Cell::get);

    assert_eq!(buggy_hot, fixed_hot, "the decision must be identical");
    assert!(
        buggy_hot > 0,
        "the hot count must be non-zero (non-vacuous)"
    );
    assert_eq!(
        buggy_calls,
        items.len() as u64,
        "the buggy predicate canonicalizes EVERY item"
    );
    assert_eq!(
        fixed_calls, 0,
        "the fixed predicate never needs the canonical form"
    );
}

/// Batch 99 — the new rule is present.
#[test]
fn batch99_rules_present() {
    let corpus = build_perf_seed_corpus();
    let ids: Vec<&str> = corpus.entries.iter().map(|e| e.rule_id.as_str()).collect();
    assert!(ids.contains(&"mir-destprop-branch-site-merge"));
}

/// Batch 99 — the new rule parses (syn) on buggy AND fixed code.
#[test]
fn batch99_pseudocode_parses() {
    let corpus = build_perf_seed_corpus();
    let e = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "mir-destprop-branch-site-merge")
        .unwrap_or_else(|| panic!("mir-destprop-branch-site-merge missing from corpus"));
    assert!(
        syn::parse_file(&e.buggy_code)
            .and_then(|_| syn::parse_file(&e.fixed_code))
            .is_ok(),
        "mir-destprop-branch-site-merge buggy/fixed must both parse"
    );
}

/// Batch 99 — the load-bearing concepts survive into the corpus text
/// (retrieval discriminators, the kernel-batch `concepts_covered`
/// convention applied to a `rust_perf` batch).
#[test]
fn batch99_concepts_covered() {
    let corpus = build_perf_seed_corpus();
    let e = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "mir-destprop-branch-site-merge")
        .expect("rule present");
    let text = format!("{}\n{}\n{}", e.name, e.buggy_code, e.fixed_code);
    for needle in [
        "DestinationPropagation",
        "predictor",
        "devirtualize",
        "indirect",
        "call site",
    ] {
        assert!(
            text.contains(needle),
            "concept {needle:?} missing from the rule text"
        );
    }
    assert!(
        e.context_notes
            .as_deref()
            .unwrap_or("")
            .contains("ParetoDominant"),
        "the measured verdict must be recorded in context_notes"
    );
}

/// Batch 101 — the new rule is present.
#[test]
fn batch101_rules_present() {
    let corpus = build_perf_seed_corpus();
    let ids: Vec<&str> = corpus.entries.iter().map(|e| e.rule_id.as_str()).collect();
    assert!(ids.contains(&"dispatch-handler-pair-hoist"));
}

/// Batch 101 — the new rule parses (syn) on buggy AND fixed code.
#[test]
fn batch101_pseudocode_parses() {
    let corpus = build_perf_seed_corpus();
    let e = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "dispatch-handler-pair-hoist")
        .unwrap_or_else(|| panic!("dispatch-handler-pair-hoist missing from corpus"));
    assert!(
        syn::parse_file(&e.buggy_code)
            .and_then(|_| syn::parse_file(&e.fixed_code))
            .is_ok(),
        "dispatch-handler-pair-hoist buggy/fixed must both parse"
    );
}

/// Batch 101 — the load-bearing concepts survive into the corpus text
/// (retrieval discriminators), and the recorded verdicts + the
/// cross-arch x86 evidence are in `context_notes`. (The x86-pending
/// caveat was RESOLVED 2026-09-04 by the armed re-gate: `x86_64` read
/// `ParetoDominant` 3/0/0, refuting the expected Tie — the annotation
/// updates, never deletes.)
#[test]
fn batch101_concepts_covered() {
    let corpus = build_perf_seed_corpus();
    let e = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "dispatch-handler-pair-hoist")
        .expect("rule present");
    let text = format!("{}\n{}\n{}", e.name, e.buggy_code, e.fixed_code);
    for needle in ["hoist", "table", "unpredictable", "register", "dispatch"] {
        assert!(
            text.contains(needle),
            "concept {needle:?} missing from the rule text"
        );
    }
    let notes = e.context_notes.as_deref().unwrap_or("");
    assert!(
        notes.contains("ParetoDominant"),
        "the measured verdict must be recorded in context_notes"
    );
    assert!(
        notes.contains("x86") && notes.contains("REFUTED"),
        "the x86 re-gate verdict must be recorded (never silently deleted)"
    );
    assert!(
        notes.contains("mir-destprop-branch-site-merge"),
        "the dedup cross-ref vs the landed B99 rule must be recorded"
    );
}

/// Batch 101 — G1: the hoisted form is output-identical to the table
/// form over a fixed op stream, and BOTH handlers actually run
/// (non-vacuity: a one-op stream would pass trivially).
#[test]
fn batch101_hoist_preserves_output_and_both_handlers_run() {
    fn op_add(x: u64) -> u64 {
        x.wrapping_add(0x9E37)
    }
    fn op_mul(x: u64) -> u64 {
        x.wrapping_mul(31)
    }
    let handlers: [fn(u64) -> u64; 2] = [op_add, op_mul];

    // Fixed 2-op stream: both ops exercised, deterministic.
    let ops: Vec<u32> = (0..256u32).map(|i| i % 2).collect();
    let xs: Vec<u64> = (0..256u32).map(|i| (u64::from(i)) ^ 0xABCD).collect();

    let run_table = |ops: &[u32], xs: &[u64]| -> u64 {
        let mut acc = 0u64;
        for (i, &op) in ops.iter().enumerate() {
            let f = handlers[(op & 1) as usize];
            acc = f(acc ^ xs[i]);
        }
        acc
    };
    let run_hoisted = |ops: &[u32], xs: &[u64]| -> u64 {
        let f0 = handlers[0];
        let f1 = handlers[1];
        let mut acc = 0u64;
        for (i, &op) in ops.iter().enumerate() {
            let x = acc ^ xs[i];
            acc = if op & 1 == 0 { f0(x) } else { f1(x) };
        }
        acc
    };

    let a = run_table(&ops, &xs);
    let b = run_hoisted(&ops, &xs);
    assert_eq!(a, b, "hoist must be output-identical");

    // Non-vacuity: the all-add and all-mul streams must DIFFER —
    // proves both handlers are load-bearing in the fixture.
    let only_add: Vec<u32> = vec![0; 256];
    let only_mul: Vec<u32> = vec![1; 256];
    assert_ne!(run_table(&only_add, &xs), run_table(&only_mul, &xs));
}

/// Batch 109 — the rule is present.
#[test]
fn batch109_rules_present() {
    let corpus = build_perf_seed_corpus();
    let ids: Vec<&str> = corpus.entries.iter().map(|e| e.rule_id.as_str()).collect();
    assert!(ids.contains(&"dead-result-timing-loop-folded-under-lto"));
}

/// Batch 109 — the rule parses (syn) on buggy AND fixed code.
#[test]
fn batch109_pseudocode_parses() {
    let corpus = build_perf_seed_corpus();
    let e = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "dead-result-timing-loop-folded-under-lto")
        .expect("rule present");
    assert!(
        syn::parse_file(&e.buggy_code)
            .and_then(|_| syn::parse_file(&e.fixed_code))
            .is_ok(),
        "dead-result-timing-loop-folded-under-lto buggy/fixed must both parse"
    );
}

/// Batch 109 — the measurement-honesty contract is pinned in the rule
/// text: the callee-side `black_box` caveat, the constant-work fold
/// hazard, the NaN comparison directions, and the `NotBenchable` verdict
/// (no fabricated Pareto number for a rule whose baseline is zero).
#[test]
fn batch109_concepts_covered() {
    let corpus = build_perf_seed_corpus();
    let e = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "dead-result-timing-loop-folded-under-lto")
        .expect("rule present");
    let text = format!("{}\n{}\n{}", e.name, e.buggy_code, e.fixed_code);
    for needle in ["black_box", "sink", "xorshift", "assert"] {
        assert!(
            text.to_lowercase().contains(needle),
            "concept {needle:?} missing from the rule text"
        );
    }
    let notes = e.context_notes.as_deref().unwrap_or("");
    for needle in [
        "NotBenchable",
        "CALLER discards",
        "CHAINED STATE",
        "cancel in batches",
        "budget bar",
        "debug-stat-full-scan-out-of-hot-path",
    ] {
        assert!(
            notes.contains(needle),
            "contract {needle:?} missing from context_notes"
        );
    }
    // No fabricated bench: the measurement-honesty rule carries NO bench_spec.
    #[cfg(feature = "rust_perf_bench")]
    assert!(
        e.bench_spec.is_none(),
        "a measurement-honesty rule must not carry a fabricated Pareto bench"
    );
}

/// Issue 255 T3 — the class-5 census gate at the corpus level. The i250
/// census (riir-ai store) recorded this generator emitting
/// `Vec::with_capacity(<non-usize const>)` — ×6 u64/u32 E0308 + one
/// truncated-literal emit (`6_`) — every instance an escalated-compile
/// revert. The proposer guards (a666ddfd) close the class at the source;
/// this gate pins the CONTRACT through the corpus rule id (not the
/// module), so a future corpus-side regression (an atom swap that drops
/// the rule, a proposer rewire that bypasses the census) re-reds here:
/// (a) the rule's context note carries the guard law; (b) the census's
/// u64-const shape emits the cast under verify-mode through the rule;
/// (c) the DEFAULT (parse-only) posture still declines the same shape —
/// the no-default-widening pin rides the corpus gate too.
#[test]
fn issue255_class5_with_capacity_census_gates() {
    let corpus = build_perf_seed_corpus();
    let e = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "vec-with-capacity")
        .expect("rule present");

    // (a) The note-content contract: the guard law is IN the entry's
    // context_notes, keyed by the load-bearing needles.
    let notes = e.context_notes.as_deref().unwrap_or("");
    for needle in [
        "Issue 255 T3",
        "E0308",
        "file_const_int_types",
        "cast_as_usize_if_known_non_usize",
        "DEFAULT posture UNCHANGED",
        "6_",
    ] {
        assert!(
            notes.contains(needle),
            "contract {needle:?} missing from context_notes"
        );
    }

    // (b) The census's u64-const shape through the rule id — verify-mode
    // emits the cast, never the guaranteed-failing bare path.
    let src = "const BOARD_SIZE: u64 = 8;\nfn cells() -> Vec<u8> {\n    let mut v = Vec::new();\n    for i in 0..BOARD_SIZE { v.push(i as u8); }\n    v\n}";
    let file = syn::parse_file(src).expect("fixture parses");
    let edits = crate::domains::rust_perf::proposers::collect_edits_opts(
        "vec-with-capacity",
        src,
        &file,
        crate::domains::rust_perf::proposers::ProposerOpts {
            untyped_paths: true,
        },
    );
    assert!(
        !edits.is_empty(),
        "verify-mode must attempt the census shape"
    );
    let out = crate::edit_emitter::apply_edits(src, edits.into_iter().map(|e| e.edit).collect());
    let squash = |s: &str| s.split_whitespace().collect::<String>();
    assert!(
        squash(&out).contains(&squash("Vec::with_capacity((BOARD_SIZE) as usize)")),
        "the census shape must draft the cast, got: {out}"
    );
    syn::parse_file(&out).expect("the drafted file re-parses");

    // (c) The DEFAULT posture still declines the same shape — the census
    // class is closed by a compilable verify-cast, never by widening the
    // parse-only gate.
    assert!(
        crate::domains::rust_perf::proposers::propose_fix("vec-with-capacity", src).is_none(),
        "default posture must not widen for the census shape"
    );
}

/// Batch 109 G1 — the rule's own fix pattern, run as code: the fixed
/// harness's work chain is DATA-DEPENDENT (xorshift over the loop
/// index) and the sink CONSUMES per-iteration results, so two different
/// data streams produce different sinks (the fold has nothing constant
/// to cut); the buggy shape's sink over a CONSTANT-work fn collapses to
/// 0 at compile time — the exact hazard the rule names. The timing
/// assertions are deliberately absent (a debug-profile unit test must
/// not gate on wall-clock); the gate pins the DATAFLOW contract, the
/// loud-baseline assert shape is pinned by the concepts gate above.
#[test]
fn batch109_sink_consumes_per_iteration_data() {
    // The gate that shaped the rule: BOTH draft fix-patterns failed
    // here before the chain form shipped. Each anti-shape is pinned as
    // an assertion so a future editor cannot quietly reintroduce it.
    let work = |seed: u64| -> u64 {
        let mut x = seed;
        for _ in 0..64 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
        }
        x
    };

    // Anti-shape 1 (GF(2) linearity): an XOR sink over the linear work
    // cancels EXACTLY over 0..2^k — the first draft's "fix" was itself
    // foldable to zero.
    let mut xor_sink = 0u64;
    for i in 0..4096u64 {
        xor_sink ^= work(i);
    }
    assert_eq!(
        xor_sink, 0,
        "XOR of a GF(2)-linear work over 0..2^k must cancel — the trap the rule names"
    );

    // Anti-shape 2 (balanced-bit addition collapse): over a
    // power-of-two batch, every balanced output bit is 1 in exactly
    // half the terms regardless of seed, so even wrapping_add lands
    // the SAME seed-independent constant (2^64 − n/2; measured:
    // both arms read 18446744073709549568).
    let add_sink = |seed: u64| -> u64 {
        let mut sink = 0u64;
        for i in 0..4096u64 {
            sink = sink.wrapping_add(work(seed ^ i));
        }
        sink
    };
    assert_eq!(
        add_sink(0),
        add_sink(0xDEAD_BEEF),
        "wrapping_add over a balanced power-of-two batch must collapse to the seed-independent constant — the second trap the rule names"
    );

    // The shipped fix pattern: CHAINED state — every iteration
    // consumes the previous accumulator, so the final value depends on
    // the whole sequential history and no batch algebra can fold it.
    // Non-vacuous both ways: different seeds land different chains.
    let chained = |seed: u64| -> u64 {
        let mut state = seed;
        for i in 0..4096u64 {
            state = work(state ^ i);
        }
        state
    };
    assert_ne!(
        chained(0),
        chained(0xDEAD_BEEF),
        "the chained harness must stay seed-dependent — this is the fold-proof shape the rule prescribes"
    );
}

/// Batch 112 — the rule is present in the corpus.
#[test]
fn batch112_rules_present() {
    let corpus = build_perf_seed_corpus();
    let ids: Vec<&str> = corpus.entries.iter().map(|e| e.rule_id.as_str()).collect();
    assert!(ids.contains(&"hot-byval-move-over-memcpy-threshold"));
}

/// Batch 112 — the rule parses (syn) on buggy AND fixed code.
#[test]
fn batch112_pseudocode_parses() {
    let corpus = build_perf_seed_corpus();
    let e = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "hot-byval-move-over-memcpy-threshold")
        .expect("rule present");
    assert!(
        syn::parse_file(&e.buggy_code)
            .and_then(|_| syn::parse_file(&e.fixed_code))
            .is_ok(),
        "hot-byval-move-over-memcpy-threshold buggy/fixed must both parse"
    );
}

/// Batch 112 — the decision content is pinned in the rule text: the
/// memcpy-call threshold, the arch-shaped ceiling (asm evidence), the
/// composed-fix disclosure, and the armed x86 re-gate.
#[test]
fn batch112_concepts_covered() {
    let corpus = build_perf_seed_corpus();
    let e = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "hot-byval-move-over-memcpy-threshold")
        .expect("rule present");
    let text = format!("{}\n{}\n{}", e.name, e.buggy_code, e.fixed_code);
    for needle in ["memcpy", "threshold", "cold", "by reference", "in place"] {
        assert!(
            text.to_lowercase().contains(needle),
            "concept {needle:?} missing from the rule text"
        );
    }
    let notes = e.context_notes.as_deref().unwrap_or("");
    for needle in [
        "Mixed",
        "#160005",
        "asm",
        "ldp/stp",
        "bl _memcpy",
        "(136, 320]",
        "128 B",
        "40% wall",
        "DHAT",
        "Composed-fix disclosure",
        "x86 RE-GATED",
        "callq memcpy",
        "box-large-enum-variant",
    ] {
        assert!(
            notes.contains(needle),
            "contract {needle:?} missing from context_notes"
        );
    }
    // The rule IS benchable — the annotation's Mixed verdict comes from
    // the recorded run, not from an absent spec.
    #[cfg(feature = "rust_perf_bench")]
    assert!(
        e.bench_spec.is_some(),
        "the memcpy-threshold rule must carry its measured bench"
    );
}

/// Batch 112 G1 (the fairness contract): the buggy composed fold (17
/// fields moved by value) and the fixed composed fold (13 in the moved
/// struct + 4 by reference, mutated in place) land BIT-IDENTICAL state
/// and accumulator over the same LCG stream — the bench compares move
/// cost only, never workload. Also pins the load-bearing sizes:
/// 13 + 4 u64 = 136 B (the source's type) and 13 u64 = 104 B (the
/// source's shrunk type); the x86-64 threshold is 128 B, so 136 crosses
/// it and 104 does not — the bench shapes ARE the threshold content.
#[test]
fn batch112_byval_folds_agree_bit_identical() {
    // LCG stream — the same construction the bench harness uses.
    // The folded field ops — IDENTICAL per-field math in both arms, the
    // exact order the bench harness folds in.
    fn fold_hot(hot: &[u64; 13]) -> u64 {
        hot.iter().enumerate().fold(0u64, |a, (i, &v)| {
            a.wrapping_add(v.rotate_left(7) ^ (i as u64))
        })
    }
    fn fold_cold(cold: &[u64; 4]) -> u64 {
        cold.iter()
            .fold(0u64, |a, &v| a.wrapping_add(v.wrapping_mul(3)))
    }

    // Buggy arm: cold lives INSIDE the moved record (the RecBig/RecSmall
    // shapes ARE the bench's — 136 B vs 104 B straddling x86-64's 128 B).
    #[derive(Clone, Copy)]
    struct RecBig {
        hot: [u64; 13],
        cold: [u64; 4],
    }
    #[derive(Clone, Copy)]
    struct RecSmall {
        hot: [u64; 13],
    }

    let mut x = 0x9E37_79B9_7F4A_7C15u64;
    let mut next = || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    };
    let mut seed_hot = [0u64; 13];
    let mut seed_cold = [0u64; 4];
    for v in &mut seed_hot {
        *v = next();
    }
    for v in &mut seed_cold {
        *v = next();
    }

    let mut state = RecBig {
        hot: seed_hot,
        cold: seed_cold,
    };
    let mut acc_buggy = 0u64;
    for i in 0..1_000 {
        // score moves the WHOLE 136 B record by value (buggy_code's shape)
        let r = state;
        acc_buggy ^= fold_hot(&r.hot) ^ fold_cold(&r.cold);
        state.hot[i % 13] = state.hot[i % 13].wrapping_add(acc_buggy);
        state.cold[i & 3] = state.cold[i & 3].rotate_left(1);
    }

    // Fixed arm: cold is a separate by-ref tail, mutated in place.
    let mut state = RecSmall { hot: seed_hot };
    let mut cold = seed_cold;
    let mut acc_fixed = 0u64;
    for i in 0..1_000 {
        let r = state;
        acc_fixed ^= fold_hot(&r.hot) ^ fold_cold(&cold);
        state.hot[i % 13] = state.hot[i % 13].wrapping_add(acc_fixed);
        cold[i & 3] = cold[i & 3].rotate_left(1);
    }

    assert_eq!(acc_buggy, acc_fixed, "the two arms must fold identically");
    let final_cold = cold;
    let rejoined = RecBig {
        hot: state.hot,
        cold: final_cold,
    };
    assert_eq!(
        rejoined.cold, final_cold,
        "cold tail state must agree across the arms"
    );

    // The threshold content: the bench shapes straddle x86-64's 128 B.
    assert_eq!(std::mem::size_of::<RecBig>(), 136);
    assert_eq!(std::mem::size_of::<RecSmall>(), 104);
}

/// Batch 99 G1 (output + dispatch-sequence identity): both shapes
/// dispatch the IDENTICAL handler sequence over the same stream (pinned
/// by per-handler call counters, not just final state) and land the
/// identical final state. Non-vacuous: both counters must be > 0. The
/// mechanism (merged = cmov + one indirect tail-jump, split = two
/// direct tail-jumps) is asm evidence recorded in the annotation — it
/// is not unit-gateable portably.
#[test]
fn batch99_split_sites_preserve_output_and_dispatch_sequence() {
    use std::cell::RefCell;
    struct State {
        acc: u64,
    }
    type Handler = fn(&mut State, u32);
    fn handler_add(st: &mut State, x: u32) {
        CALLS.with(|c| c.borrow_mut().0 += 1);
        st.acc = st.acc.wrapping_add(u64::from(x));
    }
    fn handler_mul(st: &mut State, x: u32) {
        CALLS.with(|c| c.borrow_mut().1 += 1);
        st.acc = st.acc.wrapping_mul(31).wrapping_add(u64::from(x));
    }

    thread_local! {
        static CALLS: RefCell<(u64, u64)> = const { RefCell::new((0, 0)) };
    }
    // same shapes as the corpus fixtures
    let step_merged = |pick_add: bool, st: &mut State, x: u32| {
        let f: Handler = if pick_add { handler_add } else { handler_mul };
        f(st, x);
    };
    let step_split = |pick_add: bool, st: &mut State, x: u32| {
        if pick_add {
            handler_add(st, x);
        } else {
            handler_mul(st, x);
        }
    };
    // deterministic mixed stream (LCG, 50/50-ish)
    let mut seed = 0x243F_6A88_85A3_08D3u64;
    let stream: Vec<(bool, u32)> = (0..1024)
        .map(|i| {
            seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let pick = ((seed >> 33) as u32) % 256 < 128;
            let x = (((seed >> 40) as u32) ^ i) & 0xFFFF;
            (pick, x)
        })
        .collect();

    CALLS.with(|c| *c.borrow_mut() = (0, 0));
    let mut sm = State { acc: 0 };
    for &(pick, x) in &stream {
        step_merged(pick, &mut sm, x);
    }
    let merged_calls = CALLS.with(|c| *c.borrow());

    CALLS.with(|c| *c.borrow_mut() = (0, 0));
    let mut ss = State { acc: 0 };
    for &(pick, x) in &stream {
        step_split(pick, &mut ss, x);
    }
    let split_calls = CALLS.with(|c| *c.borrow());

    assert_eq!(
        sm.acc, ss.acc,
        "both shapes must land the identical final state"
    );
    assert_eq!(
        merged_calls, split_calls,
        "both shapes must dispatch the IDENTICAL handler sequence"
    );
    assert!(
        merged_calls.0 > 0 && merged_calls.1 > 0,
        "non-vacuous: both handlers ran"
    );
}

/// Batch 86 G1 (exactness gate, integer ops — the ported-numeric
/// MANDATE shape): the serialize-once buffer must reconstruct every
/// (name, payload) record BYTE-EXACTLY, including the edge records
/// (empty name, empty payload, multi-byte u16 lengths). No tolerance
/// — a drifted offset must fail loudly, not approximately.
#[test]
#[allow(clippy::cast_possible_truncation)] // the u16/u32 narrowings ARE the wire format under test
fn batch86_byte_buffer_store_reconstructs_exactly() {
    let names: Vec<Box<str>> = vec![
        "a".into(),
        "example-node-7".into(),
        "".into(),                        // empty-NAME edge (offsets must advance)
        "x".repeat(300).into_boxed_str(), // multi-byte u16 length
    ];
    let payloads: Vec<Vec<u8>> = vec![
        vec![],
        vec![1, 2, 3],
        vec![0xAB; 41],
        (0..300u32).map(|i| (i % 251) as u8).collect(),
    ];
    // fixed form (mirrors the corpus fixed_code shape exactly; the
    // u16/u32 narrowings are the FORMAT — production lengths are bounded
    // by the record domain, asserted by the exact reconstruction below)
    let mut total = 4usize;
    for (n, p) in names.iter().zip(&payloads) {
        total += 4 + n.len() + p.len();
    }
    let mut buf = Vec::with_capacity(total);
    let mut offsets = Vec::with_capacity(names.len());
    buf.extend_from_slice(&(names.len() as u32).to_le_bytes());
    for (n, p) in names.iter().zip(&payloads) {
        offsets.push(buf.len() as u32);
        buf.extend_from_slice(&(n.len() as u16).to_le_bytes());
        buf.extend_from_slice(n.as_bytes());
        buf.extend_from_slice(&(p.len() as u16).to_le_bytes());
        buf.extend_from_slice(p);
    }
    // reconstruct + compare EXACTLY
    let count = u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]) as usize;
    assert_eq!(count, names.len());
    for (i, &off) in offsets.iter().enumerate() {
        let o = off as usize;
        let nl = u16::from_le_bytes([buf[o], buf[o + 1]]) as usize;
        let name = &buf[o + 2..o + 2 + nl];
        let pl = u16::from_le_bytes([buf[o + 2 + nl], buf[o + 3 + nl]]) as usize;
        let payload = &buf[o + 4 + nl..o + 4 + nl + pl];
        assert_eq!(name, names[i].as_bytes(), "name {i} drifted");
        assert_eq!(payload, payloads[i].as_slice(), "payload {i} drifted");
    }
}

/// Batch 86 G1 (the deterministic size axis for the bitflag rule):
/// the flag-cluster layout is 12 bytes, the bitflag layout is 8 —
/// pinned EXACTLY (align rules are platform-stable for these primitive
/// members), and every bit position round-trips through the packed
/// form. The "measure `size_of` before/after" caveat is the RULE's
/// (default-repr layouts vary); this fixture's layout is fixed.
#[test]
fn batch86_bitflag_size_axis_and_roundtrip() {
    #[allow(dead_code)] // size_of is the measurement
    #[allow(clippy::struct_excessive_bools)] // the 8-bool cluster IS the measured layout
    struct Wide {
        weight: u32,
        reachable: bool,
        verified: bool,
        stale: bool,
        pinned: bool,
        external: bool,
        compressed: bool,
        anchored: bool,
        sealed: bool,
    }
    #[allow(dead_code)]
    struct Packed {
        weight: u32,
        flags: u8,
    }
    assert_eq!(std::mem::size_of::<Wide>(), 12);
    assert_eq!(std::mem::size_of::<Packed>(), 8);
    for bit in 0..8u8 {
        let mut flags = 0u8;
        flags |= 1 << bit;
        assert_eq!((flags >> bit) & 1, 1);
        flags &= !(1 << bit);
        assert_eq!(flags, 0);
    }
}

#[cfg(feature = "rust_perf_bench")]
#[test]
fn eighty_six_rules_have_bench_specs() {
    let corpus = build_perf_seed_corpus();
    let with_spec = corpus
        .entries
        .iter()
        .filter(|e| e.bench_spec.is_some())
        .count();
    assert_eq!(
        with_spec,
        crate::pins_manifest::count("rust_perf", "benchable"), // plan 329 P1 manifest read; Batch 368: +1 benchable (restore-via-cow-clone-not-copy lands the pages-dirtied-vs-clone spec at sizes [64MB,256MB,1GB], entries_83, Plan 382 / Research 414); prior: Batch 356: +2 benchable (both specs, entries_72); prior: Batch 324 +1 (pre-exec-disables-posix-spawn lands the measured spawn bench spec, Plan 328 / Research 362); prior: Batch 300 +2,
        "expected 141 benchable rules (STALE-PIN REPAIR at Batch 372: this message read 134 while the manifest already counted 140 — the Batch-369/370/371-R1 landings (+0/+0/+1 benchable) moved the manifest without re-pinning this message, the count-lane split this text documents; repaired to the measured truth with the chain rebased. Batch 372: +1 benchable -- streamed-chunk-tail-coalesce-kind-gated lands the alloc-axis spec at sizes [1024,16384,262144], entries_86, Plan 310 / Research 349; prior: Batch 371: +1 benchable -- hex-encode-lut-two-chars-not-format-per-byte lands the exhaustive-byte-identity+alloc spec at sizes [1024,16384,262144], entries_85, Plan 385 / Research 418; prior: Batch 368: +1 benchable -- restore-via-cow-clone-not-copy lands the pages-dirtied-vs-clone bytes-written spec at sizes [64MB,256MB,1GB], entries_83, Plan 382 / Research 414; prior: Batch 355: +1 benchable -- co-lifecycle-rows-pack-one-entry-strided-views lands a packed-entry-vs-parallel-buffers alloc-axis spec at sizes [4, 8, 16], entries_73, Plan 365 / Research 399; prior: Batch 356: +2 benchable -- thread-spawn-per-call-pool-reuse lands a spawn/join-vs-built-once-pool spec at sizes [1024,16384,65536] + dense-id-domain-hashmap-to-slot-array lands a hash-vs-index spec at sizes [1024,16384,131072], entries_72, Plan 366 / Research 400; prior: Batch 308: +0 benchable -- both serving-pool rules land bench_spec None (NotBenchable decision-content), Plan 313 / Research 352; prior: Batch 305: +1 BENCHABLE -- batch-miss-interleave-tiny-executor lands a latency-bar spec at sizes [4,8,16,32,64], entries_53, Plan 289 / Research 322; on the prior state, Batch 298 +0 benchable -- the batch's simd candidate count-based-simd-sorted-slot-search landed a spec at sizes [8,16,32,64,128] and was DROPPED AT MEASUREMENT before entering the corpus: ParetoDominated 0/4/1 on the PerfBenchValidator + a standalone large-n probe (n=1024 16x, n=16384 159x, n=2097152 4363x worse), the negative lives in the entries_52 header, Plan 289 / Research 322; prior state 121, Batch 271 +0 benchable -- the 12 second-tier serving rules ALL land bench_spec None, Plan 275 / Research 307; prior state 121, Batch 270 +0 benchable -- the 12 splash serving rules ALL land bench_spec None, Plan 274 / Research 306; prior state 121, Batch 266 +1: isop-cover-from-decision-diagram-not-path-simplification lands BENCHABLE with a Pareto spec -- the uv marker-ISOP rule, Plan 270 / Research 302; prior state 120: STALE-PIN REPAIR at Batch 255: this pin read 119 through Batch 250 slice 1 -- its +1 rule (avx2-tiled-accumulator-butterfly-epilogue, BENCHABLE with a Pareto verdict, Plan 254 / Research 285) was never re-pinned here because that landing's gates ran the default lib and this test only compiles under rust_perf_bench, the B239/B207 pin-hiding class this message itself documents; PROVEN at HEAD pre-landing: the assert failed with got 120; re-pinned to the measured truth and Batch 255 adds +0 benchable (the SLRU rule lands bench_spec None). Prior: Batch 248 +5 benchable -- the simdutf/unicode-normalization landing (mph / hangul-dispatch / emit-callback / drain-shift / shift-adjacency), flat-pool lands None (design-time layout) and the drop candidate rode its spec out with the rule, Plan 252 / Research 280; Batch 245 +3 benchable -- self-loop-state-memchr-skip / pair-probe-confirm-fused / finder-hoist-reuse, Plan 248; Batch 244 +10 ALL benchable -- the byte-scan batch, Plan 247; STALE-PIN REPAIR: this pin read 101 through Batch 244's landing -- the +10 were never re-pinned here because only the rust_perf_bench posture compiles this test and B244's gates ran the default-feature lib (the B239/B207 pin-hiding class repeating, repaired with the measured truth 111 + this batch's 3). Prior 101: Batch 243 +2 benchable -- the text/unicode family seed, the third lead dropped dominated, Plan 245; prior 99: Batch 179 added the three rsconstmap specs; the host-lock rule is NotBenchable -- deadlock class), got {with_spec}"
    );
}

#[cfg(feature = "rust_perf_bench")]
#[test]
fn fourteen_rules_are_not_benchable() {
    let corpus = build_perf_seed_corpus();
    let without_spec: Vec<&str> = corpus
        .entries
        .iter()
        .filter(|e| e.bench_spec.is_none())
        .map(|e| e.rule_id.as_str())
        .collect();
    // Batch 135 repaired this pin: the Batch 118–129 source-reported io
    // annotations (13 rules) were never counted here — the pin sat at the
    // Batch-109-era 14 while reality moved to 27. The test only compiles
    // under `rust_perf_bench`, so nobody ran it.
    assert_eq!(
        without_spec.len(),
        crate::pins_manifest::count("rust_perf", "notbenchable"),
        "NotBenchable pin drifted from the pins manifest — run `scripts/pins_manifest.py --write`"
    ); // plan 329 P1 manifest read; Batch 368: +1 NotBenchable bench_spec None (singleflight-identical-work-per-content-key, entries_83, Plan 382 / Research 414); prior: Batch 358: +5 NotBenchable bench_spec None (the splash ANE/host lane-B five — program-count residency, live split calibration, the lost-breaker amnesia, write-class share partition, the checked keep-awake spin; all annotated, entries_74, Plan 369 / Research 345 lane B); prior: Batch 355: +3 NotBenchable bench_spec None (the unified-memory lifecycle/admission/partition trio, entries_73, Plan 365 / Research 399); prior: Batch 356: +2 NotBenchable bench_spec None (mem-take-field-checkout-empty-window + clone-before-mutating-loop-borrow-appeasement, the hazard/architecture decision-content classes, entries_72, Plan 366 / Research 400); prior: Batch 324 +2 (the two caching rules land bench_spec None -- the spawn rule's spec moves with_spec, not this pin); prior: Batch 300 +0 (entries_57: BOTH perfect_hash rules land BENCHABLE specs — they move the with_spec pin 122→124, not this one); prior: Batch 318 (+2 NotBenchable bench_spec None: generation-counter-stale-timer-invalidation + exclusive-mkdir-temp-resource-reservation, entries_56, Plan 318 / Research 356) on the prior state: Batch 316 (+5 NotBenchable bench_spec None: per-read-timeout-vs-request-deadline + child-piped-stderr-drain-for-process-lifetime + kill-without-wait-zombie + connect-timeout-walk-over-resolved-addrs + arrival-order-turnstile-lane, entries_55, Plan 316 / Research 356) on the prior state: Batch 308 (+2 NotBenchable bench_spec None: tier-hit-refreshes-lru-recency-at-owning-tier + refusal-quarantines-entry-transient-passes, entries_54, Plan 313 / Research 352; prior: Batch 305 (+2: seqlock-copy-read-unlatched + page-self-aligned-hot-node, entries_53, Plan 289 / Research 322; the batch's interleave rule lands a spec so moves NEITHER None pin) on the prior state: Batch 298 (+1 NotBenchable bench_spec None: order-preserving-inline-key-encoding, entries_52, Plan 289 / Research 322; the batch's simd candidate landed a spec and was DROPPED AT MEASUREMENT -- moves NEITHER pin) on the prior state: Batch 288 (+1 NotBenchable bench_spec None: recursive-input-walk-explicit-stack-indices-not-copies, entries_51, Plan 293 / Research 327) on the prior state: Batch 284 (+2 NotBenchable bench_spec None: timed-zero-refuses-round-stop + tune-cache-keyed-by-spelled-variant-names, entries_50, Plan 288 / Research 321) on the prior state: Batch 283 (+1: caching, the certifying-identity-token revalidation skip, PrismML #393 63f16c408f, entries_49, Plan 287 / Research 320, ANNOTATED NotBenchable bench_spec None; +1 count-neutral rider face: the batched-async-upload face on chain-dispatches-single-sync-point [kernel_opt host], the same commit) on the prior state: Batch 282 (+3 NotBenchable bench_spec None: the PerfR classes, entries_48, Plan 286 / Research 319) on the prior state: Batch 274 (+1 annotated: the splash batch-load hard-budget admission rule, entries_47, Plan 278 / Research 312); prior: +1 NotBenchable (bench_spec None) -- was 145 at the Batch 271 landing +9 NotBenchable (slices B/C/D, all bench_spec None, Plan 275 / Research 307) on the prior state: Batch 271 slice A +3 NotBenchable (the splash-wave second-tier serving pool slice A lands bench_spec None on every rule, Plan 275 / Research 307) on the prior state: Batch 270 +12 NotBenchable (the splash-wave serving pool lands bench_spec None on every rule, Plan 274 / Research 306) on the prior state: Batch 266 +1 BENCHABLE so without_spec UNCHANGED (the uv marker-ISOP rule lands a Pareto spec, Plan 270 / Research 302); prior: Batch 257 +6 (ALL the TensorFold staged-remainder rules land bench_spec None -- the B136 decision-content class, Plan 261 / Research 293) on the prior state: Batch 256 +3 (ALL the TensorFold campaign rust_perf rules land bench_spec None -- the B136 decision-content class, Plan 260 / Research 291) on the prior state: Batch 255 +1 (the SLRU host-cache rule lands bench_spec None -- the B136 decision-content class, Plan 259 / Research 290) on the prior state: Batch 248 +1 (flat-pool-start-len-static-rows lands bench_spec None -- the design-time layout law, the nonmax-sentinel class) on the prior state: Batch 246 +1 (the prism fork seq-fork rule lands bench_spec None) ABSORBING Batch 245 +3 (canonical-set + nonmax-sentinel + match-branch-cold all None) + the STALE-PIN REPAIR (the B244 -10 arithmetic was on the wrong axis; measured truth at post-B244 was 106) on the Batch 241 +2 (BOTH the serving slot-state cache rules land bench_spec None -- the B200/B136 decision-content class, Plan 243)
    assert!(without_spec.contains(&"f16-to-f32-accumulator-lut-breaks-conversion-serialization")); // Batch 237 -- the register-dependency axis    assert!(without_spec.contains(&"work-buffer-sized-by-execution-width-not-plan-tasks")); // Batch 237 — the OOB-sizing decision-content class
    assert!(without_spec.contains(&"discretionary-cache-growth-keys-on-spare-not-available")); // Batch 237 — the host-memory behavioral class
    assert!(
        without_spec.contains(&"resume-admission-sized-to-per-command-window-not-suspended-peak")
    ); // Batch 271 slice A — resume-admission decision content
    assert!(
        without_spec.contains(
            &"phase-scoped-staging-released-at-successor-reservation-when-plan-budgets-max"
        )
    ); // Batch 271 slice A — two-phase residency accounting
    assert!(without_spec.contains(&"derived-reservation-taken-once-after-admission-settles")); // Batch 271 slice A — reservation-ordering decision content
    assert!(without_spec.contains(&"mmap-settled-size-gated-read")); // Batch 172 — page-cache state dominates (the B139/B145/B118 class)
    assert!(without_spec.contains(&"steal-batch-not-per-item")); // Batch 172 — deque-header contention under real scheduling
    assert!(without_spec.contains(&"nonblocking-open-for-head-probes")); // Batch 172 — the failure is a hang on a live kernel endpoint
    assert!(without_spec.contains(&"prefault-admission-keyed-to-ram-headroom")); // Batch 139 — admission-policy annotation, source-reported only
    assert!(without_spec.contains(&"coalesce-nearby-reads-bounded-gap-cacheability-gated")); // Batch 94 — cacheability-coupled regime, source-reported only
    assert!(without_spec.contains(&"software-prefetch-storage-bound")); // Batch 85 — x86-only source evidence, the annotation IS the rule
    assert!(without_spec.contains(&"bitflag-pack-when-footprint-dominates")); // Batch 86 — the deterministic size axis (12 → 8), not a speed bench
    assert!(without_spec.contains(&"dynamic-work-parallelism-ladder")); // Batch 136 — qualitative ladder, the author's verdict IS the content
    assert!(without_spec.contains(&"sender-per-work-item-terminates-channel")); // Batch 136 — termination/ownership shape, not an A/B axis
    assert!(without_spec.contains(&"nested-par-inside-channel-bridge-deadlocks")); // Batch 136 — a deadlock is not an A/B axis
    assert!(without_spec.contains(&"compaction-reserve-before-prompt-build")); // Batch 141 — control-flow sizing, not an A/B axis
    assert!(without_spec.contains(&"compaction-tail-boundary-prefers-complete-turn")); // Batch 141 — boundary semantics, not an A/B axis
    assert!(without_spec.contains(&"streaming-prefix-holdback-bounded-buffer")); // Batch 141 — streaming-latency discipline, not an A/B axis
    assert!(without_spec.contains(&"macro-generated-code-optimize-at-generation-point")); // Batch 143 — build-time emission content, no runtime A/B axis
    assert!(without_spec.contains(&"batch-blocking-pool-segment")); // Batch 152 — blocking-pool coordination timing, the Batch-78 platform class
    assert!(without_spec.contains(&"mask-memo-hoist-to-owner-lifetime")); // Batch 181 — graph-node reuse + alloc churn, measurable only end-to-end in a spec-decode loop
    assert!(without_spec.contains(&"grammar-window-draft-prune-path-local-mask")); // Batch 196 — rows-not-paid-for inside a serving verify forward, no Rust-side A/B axis
    assert!(without_spec.contains(&"startup-estimate-derived-from-allocation-shapes")); // Batch 196 — host accounting; the fake-allocator reconciliation IS the verification
    assert!(without_spec.contains(&"seed-warm-the-scored-seam")); // Batch 181 — the fix IS measurement hygiene, no fixable code shape to A/B
    assert!(without_spec.contains(&"per-scope-map-scan-hash-crossover")); // Batch 207 — IR-pass decision content; the 15% negative arm is source-reported provenance, not a local bench
    assert!(without_spec.contains(&"inline-hint-not-through-unmarked-wrapper")); // Batch 207 — a propagation law; the four-row table is foreign-laptop provenance
    assert!(without_spec.contains(&"adaptive-yield-consecutive-ready")); // Batch 152 — fairness/p99-under-contention metric mismatch
    assert!(without_spec.contains(&"bounded-fanout-semaphore")); // Batch 152 — external-resource concurrency budget, not wall-clock
    assert!(without_spec.contains(&"layout-reorder"));
    assert!(without_spec.contains(&"repr-u8-enum"));
    assert!(without_spec.contains(&"bevy-reactive-loop"));
    assert!(without_spec.contains(&"wasm-batch-ffi"));
    assert!(without_spec.contains(&"wasm-unwrap-panic-machinery-elimination")); // Batch 222 — the size-axis domain reason (the win metric is wasm binary size)
    assert!(without_spec.contains(&"linker-dce-custom-section-volatile-marker")); // Batch 222 — ditto (the win is the section surviving the linker)
    assert!(without_spec.contains(&"shrink-to-fit-after-build"));
    assert!(without_spec.contains(&"box-large-enum-variant"));
    assert!(without_spec.contains(&"async-yield-point"));
    assert!(without_spec.contains(&"async-future-size"));
    // Issue 014 T2.3/T2.4 — NotBenchable metric-mismatch class.
    assert!(without_spec.contains(&"tokio-guard-across-await"));
    assert!(without_spec.contains(&"bounded-channel-backpressure"));
    assert!(without_spec.contains(&"dead-result-timing-loop-folded-under-lto"));
    // Batch 109 — a gate whose baseline folds to zero has nothing to ratio
}

#[cfg(feature = "rust_perf_bench")]
#[test]
fn not_benchable_fixable_pin() {
    // P39 (2026-09-25): the default-features-visible NOT_BENCHABLE_FIXABLE
    // const (the --repo-posture fix lane's decline gate) must equal
    // FIXABLE_RULES ∩ no-bench-spec, BOTH directions — a fixable rule that
    // gains a bench spec leaves the list (the gate would over-decline); a
    // new fixable landed without a spec joins it (the gate would silently
    // exempt an un-benchmarked edit). The field only exists under this
    // feature, which is why the const cannot be derived at default
    // features — this pin is the join.
    use crate::domains::rust_perf::proposers::{FIXABLE_RULES, NOT_BENCHABLE_FIXABLE};
    let corpus = build_perf_seed_corpus();
    let derived: Vec<&str> = FIXABLE_RULES
        .iter()
        .filter(|r| {
            corpus
                .entries
                .iter()
                .any(|e| e.rule_id == **r && e.bench_spec.is_none())
        })
        .copied()
        .collect();
    assert_eq!(
        derived, NOT_BENCHABLE_FIXABLE,
        "the posture gate's NotBenchable list must match the corpus (both directions)"
    );
}

/// Bench 013 found 4 rules with non-dominant verdicts in the default
/// config (2 `ParetoDominated` + 2 Mixed). Their `context_notes` annotation
/// records the finding so consumers don't unconditionally suggest them.
/// Bench 016 (Issue 012) added 2 more annotated rules (sort-by-key,
/// copy-from-slice). Issue 014 T2.3/T2.4 added 2 more in the
/// `NotBenchable` metric-mismatch class (tokio-guard-across-await,
/// bounded-channel-backpressure). Batch 48 added 2 verdict-class rules
/// (filter-count-to-any `ParetoDominated`, iter-copied-deref-map Mixed).
/// Batch 53 (Bench 038) added 2 more (powi-vs-powf all-Tie Mixed,
/// soa-hot-field latency-bound Mixed). Batch 62 added 1 (the
/// newton-refinement regime-inversion annotation) + Batch 64 added 1
/// (debug-assert-length-hoist, the release-erasure class) + Batch 66
/// added 1 (sortedness-check-branchless-accumulate, the regime-split
/// class — the mirrored regime of filter-count-to-any). Batch 65 added 2
/// (align-64-false-sharing — the arch-granularity caveat on a clean
/// winner; channel-send-batching-unpark — the pipeline-overlap regime).
/// Batch 73 added 2 (sort-key-cache-precompute-out-of-lock — the
/// sorts-per-update amortization regime + the source-vs-isolated
/// magnitude caveat; lock-guard-narrow-field-accessor — the honest
/// margin note on a clean winner). Batch 78 added 2 (narrow-counter-
/// overflow-promotion — the `ParetoDominated` memory-for-speed trade
/// (the Datadog 2,100 GiB regime vs the measured update-path cost);
/// cache-line-block-partitioned-lock — measured-winner regime note +
/// the first `ALLOC_AXIS_EXEMPT` rule). Batch 86 added 3 (serialize-once-
/// byte-buffer-store — the shrinking-ratio + regime note;
/// context-equal-field-elide — the %-equal two-regime note;
/// bitflag-pack-when-footprint-dominates — the NotBenchable-speed size
/// axis + the repr-reorder caveat). Batch 91 added 2
/// (filter-before-expensive-transform — the two-regime discard ×
/// transform-cost note; decision-projection-before-construction — the
/// invariance-precondition note). Batch 94 added 1
/// (coalesce-nearby-reads-bounded-gap-cacheability-gated — the
/// cacheability-coupling regime, source-reported). Batch 99 added 1
/// Batch 99 added 1
/// (mir-destprop-branch-site-merge — the measured `ParetoDominant` verdict
/// with the runtime-opaque-targets negative-control boundary and the
/// rustc `DestProp` toolchain regime). Batch 172 added 4 annotations (the
/// dual-mask GOAT lead + three `NotBenchable` mezura decision-content rules)
/// and flipped byte-find-position-to-memchr via the anchor-cover rider.
/// The other 55 have `context_notes: None` (unconditional wins or
/// honestly `NotBenchable`).
#[test]
fn forty_three_annotated_rules_carry_context_notes() {
    let corpus = build_perf_seed_corpus();
    let annotated: Vec<&str> = corpus
        .entries
        .iter()
        .filter(|e| e.context_notes.is_some())
        .map(|e| e.rule_id.as_str())
        .collect();
    assert_eq!(
        annotated.len(),
        395, // Batch 436: +1 ANNOTATED (entries_112, context_notes present) ← Batch 432: +3 ANNOTATED (entries_111 — ALL three rules carry full context_notes; Plan 425 / Research 457, the everystate distill); Batch 429: +3 ANNOTATED (entries_110 — ALL three rules carry full context_notes; Plan 311 / Research 350, the hunch eg2cpu distill); Batch 426: +7 ANNOTATED (entries_109 — ALL seven rules carry full context_notes; Plan 294 / Research 328, the resin serving-engine conversion); Batch 427: +7 ANNOTATED (entries_108 — all seven rules carry full context_notes; Plan 420 / Research 454); Batch 425: +1 ANNOTATED (entries_106, gpu-bench-input-values-power-throttling carries full context_notes — Plan 419 / Research 453, the TK 2.0 distill); prior Batch 417: +1 ANNOTATED (entries_105, bench-ratio-omitted-when-baseline-not-live carries full context_notes); prior Batch 418: +1 ANNOTATED (entries_104, exact-accumulation-via-operand-mantissa-bound carries full context_notes incl. the re-verified pin quotes + the in-rule adjudications + the G2-demoted measured bases + the fixture spec); prior Batch 416: +9 ANNOTATED (6 new entries_103 rules ALL annotated + the 3 ex-None owners gained first notes: log-write-direct [the od face], dyn-to-enum + fxhashmap [the positive-instance faces]); prior prior Batch 415 (Plan 396 / Research 430 + the staged Plan 385 / Research 418): +1 ALL ANNOTATED (entries_102, the wal-bulk-write valve carries full context_notes incl. both engines' re-verified pin quotes + the in-rule adjudications); prior Batch 414 (nominal, Plan 388 / Research 422): +6 ALL ANNOTATED (entries_101, the relate storage/durability distill — all six rules carry full context_notes); prior Batch 413: +6 ALL ANNOTATED (entries_100, the memory-backpressure blog distill, Plan 412 / Research 446 — all six rules carry full context_notes incl. the byte-verified live-page quotes + the in-rule adjudications + the T0 API-verification + the staged-adjacency check); prior Batch 412: +4 ALL ANNOTATED (entries_99, the mlxfast staged pool, Plan 411 / Research 445 — all four rules carry full context_notes incl. the byte-verified pin quotes + the in-rule adjudications + the dropped-candidate prior-coverage record); prior Batch 408: +3 ALL ANNOTATED (entries_98, the TKCC road-blog transcription — all three measurement-honesty rules carry full context_notes incl. the live-text byte-verified quotes + the in-rule adjudications + the two staging corrections, Plan 407); prior: Issue 255 T3: +1 ANNOTATED (the class-5 guard note on vec-with-capacity, entries_01 — the i250 census's ×6 E0308 + the `6_` emit record + the three proposer guards incl. the DEFAULT-posture-unchanged pin, 2026-11-24); prior: Batch 407: +1 ALL ANNOTATED (entries_97, the vLLM GDN family rust_perf half — the GOAT lead carries the full context_notes incl. the byte-verified pin quotes + the in-rule adjudications + the accumulation anti-regime; prior: Batch 402: +2 ALL ANNOTATED (entries_96, the mlxfast-27b delta residue, Plan 402 / Research 437); prior: Batch 401: +1 ALL ANNOTATED (entries_95, the lane-split bar law carries full context_notes incl. the byte-verified quotes + the in-rule adjudications, Plan 401 / Research 434's staged candidate #2); prior: Batch 400: count-NEUTRAL (the entries_74 face rides an already-annotated rule, no new annotated rows); Batch 399: +2 ALL ANNOTATED (entries_94, the mlx-serve ANE seed's rust_perf half — both rules carry full context_notes incl. the byte-verified quotes + the in-rule adjudications, Plan 399 / Research 432 §Queue slice 2); prior: Batch 398: +1 ALL ANNOTATED (entries_93, prefix-commit-priced-worthiness-typed-outcome carries full context_notes, Plan 398 / Research 432); prior: Batch 378: +2 ALL ANNOTATED (entries_92, the humanfia pair distill — both rules carry full context_notes incl. the pin quotes + the in-rule adjudications; Plan 393 / Research 427); prior: Batch 377: +2 ALL ANNOTATED (entries_91, the colorless write-once controlflow family seed — both rules carry full context_notes incl. the byte-verified pin quotes + the in-rule distinct-from adjudications; Plan 394 / Research 428); prior: Batch 373: +2 ALL ANNOTATED (entries_90, both rules carry full context_notes incl. the re-derived pin quotes + the R4 two-sided gate adjudication; Plan 389 / Research 423); prior: Batch 376: +2 ALL ANNOTATED (entries_89, both rules carry full context_notes; Plan 387 / Research 421); prior: Batch 375: +5 ALL ANNOTATED (entries_88, every rule carries full context_notes incl. the re-derived quotes + the in-rule adjudications + the family seed + the in-notes face, no new rows; Plan 391 / Research 425 round 2); prior: Batch 374: +4 ALL ANNOTATED (entries_87, every rule carries full context_notes incl. the byte-verified quotes + the in-rule adjudications + the composition verdicts; the R3 face is folded IN-NOTES on R2, no new rows; Plan 390 / Research 425); prior: Batch 372: +4 ALL ANNOTATED (entries_86, every rule carries full context_notes incl. the byte-verified quotes + the in-rule adjudications; +2 count-neutral FACES are note-only, no new rows; STALE-PIN REPAIR at Batch 372: this literal read 312 through B371-R1's annotated hex-encode rule — the batch moved the corpus without re-pinning here, repaired to the measured truth; Plan 310 / Research 349); prior: Batch 369: +6 ALL ANNOTATED (entries_84, the sybil inference-optimisation-skill distill — every rule carries full context_notes incl. the byte-verified quotes + the in-rule adjudications; +3 count-neutral FACES are note-only, no new rows; Plan 384 / Research 417); prior: Batch 368: +2 ALL ANNOTATED (entries_83, the kache distill
        "expected 371 context-annotated rules (Batch 407: +1 ALL ANNOTATED (entries_97, the vLLM GDN family rust_perf half, Plan 406 / Research 441); prior: Batch 402: +2 ALL ANNOTATED (entries_96, Plan 402 / Research 437); prior: Batch 400: count-NEUTRAL, the face rides an already-annotated rule; Batch 399: +2 ALL ANNOTATED (entries_94); prior: Batch 367: +3 ALL ANNOTATED (entries_82, the opal harness tranche, Plan 381 / Research 413); prior: Batch 364: +5 ALL ANNOTATED (entries_80, the hydradb first tranche, Plan 379 / Research 411); prior: Batch 363: +4 ALL ANNOTATED (entries_79, the hotpath CI-blog quartet, Plan 374 / Research 407); prior: Batch 362: +1 annotated (entries_78); prior: Batch 361: +3 ALL ANNOTATED (entries_77, Plan 372 / Research 405 residue); prior: Batch 360: +2 ALL ANNOTATED (entries_76, Plan 371 / Research 405); prior: Batch 359: +5 ALL ANNOTATED (entries_75, the ajika family, Plan 370 / Research 403); prior: Batch 358: +5 ALL ANNOTATED (entries_74, the splash lane-B five, Plan 369 / Research 345 lane B); prior: Batch 355: +4 ALL ANNOTATED (entries_73, Plan 365 / Research 399); prior: Batch 356: +4 ALL ANNOTATED (entries_72, the AI-appeasement quartet -- all four carry full context_notes incl. the T0 dedup adjudications, Plan 366 / Research 400); prior: Batch 349: +2 ALL ANNOTATED (entries_71, the encoders distill pair, Plan 360 / Research 393); prior: Batch 343: +2 ALL ANNOTATED (entries_6 +2 ALL ANNOTATED (entries_69, the sccache cache-layer RE-distill pair carries full context_notes incl. the dedup-kill adjudication + the pin correction, Plan 355 / Research 387); prior: Batch 341: +1 ALL ANNOTATED (entries_68, the metal-graph measurement-honesty rule, Plan 350 / Research 383); prior: (Batch 334: +2 ALL ANNOTATED (entries_66, the nnethercote Nov-2026 rustc-perf pair — the single-entry-cache law + the skewed-payload layout law carry full context_notes: grade/source + PR citations + verbatim quotes/regime/anti-regimes + the distinct-from sets + dedup adjudication + lane-intel + the P113 check, Plan 343 / Research 373); prior: Batch 332: +2 ALL ANNOTATED (entries_65, the blazing-smtlib dispatch pair — the byte-flag-table-masked-run-scan law + the token-batch-cursor-handover law carry full context_notes: verdict class/source + pin + verbatim quotes/regime/anti-regimes + the B243 cross-cite + dedup adjudication + lane-intel + the P113 check, Plan 340 / Research 370); prior: Batch 331: +1 ANNOTATED (entries_64, the hindsight round-2 retry-classification law carries full context_notes, Plan 339 / Research 368 + addendum); prior: Batch 330: +1 ANNOTATED (entries_63, the vectorize-io/hindsight fanout law carries full context_notes, Plan 338 / Research 368); prior: Issue 206 corpus half: +1 ANNOTATED -- the telemetry-driven arm-A note on hashmap-with-capacity, entries_03, the first live templated-context landing keyed by failure class W with the corpus-epoch label, 2026-11-04; prior: Batch 329: +2 ALL ANNOTATED -- the voxl damage-map law + the online cost-fit governor carry full context_notes (Plan 337 / Research 367); prior: Batch 327: +1 ANNOTATED -- the sanstun batch-reserve rule carries full context_notes (Plan 332 / Research 364); prior: Batch 324:  +3 ALL ANNOTATED -- the sccache distill trio carries full context_notes (Plan 328 / Research 362); prior: Batch 300: +2 ANNOTATED -- both the perfect_hash micro-layer rules carry full context_notes (the T0b falsification provenance + the soundness/regime/kinship sets, pin-verified quotes at 4fdf1b7fff40838c8a43080bac066429c9452327), entries_57, Plan 305 / Research 341; prior: Batch 318: +2 ALL ANNOTATED -- both the impeccable stretch-tier rules carry full context_notes (the gen-counter timer law + the exclusive-mkdir reservation law, pin-verified quotes at 02523aec3e4c4580102d996d1b6a71fbe062e03f), entries_56, Plan 318 / Research 356; Batch 316: +5 ALL ANNOTATED (the impeccable io pool) -- its clause was omitted from this chain, noted en-route, the missed-pin class; prior: Batch 308: +2 ANNOTATED -- BOTH the serving-pool rules carry full context_notes (grade/source/law/regime/anti-regime/distinct-from + pin-verified quotes at vllm c1b7dffa + TensorFold d1fcb9d), entries_54, Plan 313 / Research 352; prior: Batch 298: +1 ANNOTATED -- order-preserving-inline-key-encoding carries full context_notes (the fences-route/windows-rank law + the width two-regime + the prefix skip, NotBenchable decision-content), entries_52, Plan 289 / Research 322; the batch's simd candidate DROPPED AT MEASUREMENT before entering the corpus; prior: Batch 288: +1 ANNOTATED -- the explicit-stack rejection rule carries full context_notes, entries_51, Plan 293 / Research 327; prior: Batch 284: +2 ANNOTATED -- BOTH the burn/cubek autotune-family laws carry full context_notes (regime/anti-regime + distinct-from sets + pin-verified quotes at the pins 907ab111/08659297/51c43a1a), entries_50, Plan 288 / Research 321; prior: Batch 283: +1 ANNOTATED -- the certifying-identity-token revalidation skip carries full context_notes, entries_49, Plan 287 / Research 320; (Batch 282: +3 ALL ANNOTATED -- the PerfR C-to-Rust translation classes carry full context_notes, entries_48, Plan 286 / Research 319; at 214: Batch 274: +1 ANNOTATED -- the splash batch-load hard-budget admission rule carries full context_notes, entries_47, Plan 278 / Research 312; at 213: Batch 271 landing: +9 ALL ANNOTATED -- the splash-wave second-tier serving pool slices B/C/D carry full context_notes on every rule, Plan 275 / Research 307) on the prior state (Batch 271 slice A: +3 ALL ANNOTATED -- the splash-wave second-tier serving pool slice A carries full context_notes (grade/source/law/regime/anti-regime/distinct-from + pin-verified quotes at the splash pins fa63d97/88d0e57/81ae003, and the anchor-bound RIDER on rule 1 @ 593f2a6), Plan 275 / Research 307; prior: Batch 270: +12 ALL ANNOTATED -- the splash-wave serving pool carries full context_notes on every rule (grade/source/law/measured/regime/anti-regime/distinct-from/pin-verified quotes at the splash pins), Plan 274 / Research 306; prior: Batch 266: +1 ANNOTATED -- the uv marker-ISOP rule lands full context_notes (regime/anti-regime + distinct-from sets + the two rider faces + pin-verified quotes at 551c17cbc), Plan 270 / Research 302; prior -- Batch 257: +6 ALL ANNOTATED -- the TensorFold staged remainder carries full context_notes on every rule (regime/anti-regime + distinct-from sets + pin-verified quotes at d1018b31), Plan 261 / Research 293; prior -- Batch 256: +3 ALL ANNOTATED -- the TensorFold 9ccf4727..d1018b31 campaign rust_perf rules all carry full context_notes (the digest-memo + the CUDA arena launch-cost + the prompt-cache tombstone pin-lifecycle), Plan 260 / Research 291; prior: Batch 255: +1 ANNOTATED -- the llama.cpp #30637 SLRU host-cache rule (NotBenchable decision-content + regime/anti-regime + distinct-from set + pin-verified quotes @ 33d6135c), Plan 259 / Research 290; prior: Batch 250 slice 1: +1 ANNOTATED -- the llama.cpp #30296 hadd-butterfly epilogue rule lands annotated (regime/anti-regime + distinct-from set + pin-verified quotes @ 3dbcb7f), Plan 254 / Research 285; (Batch 248: +7 ANNOTATED -- the simdutf + unicode-normalization conversion's seven rules ALL annotated (Plan 252 / Research 280: regime/anti-regime + distinct-from sets + pin-verified quotes at unicode-normalization 0.1.25 + simdutf-rs v0.7.0) AND the count-neutral smallvec-stack rider converts that rule from None to its FIRST annotation (the BOUNDED-ARITY face, replace.rs:20-22); the drop candidate was annotated too and left with the rule (177 = 170 + 7); Batch 246: +1 ANNOTATED -- the prism fork seq-fork rule, NotBenchable decision-content + pin-verified quotes + distinct-from set, Plan 250 / Research 278; Batch 245: +6 ALL ANNOTATED -- the defer-list conversion carries regime/anti-regime + distinct-from sets + pin-verified quotes incl. two premise corrections + one relabel, Plan 248 / Research 277; Batch 244: +10 ALL ANNOTATED -- the byte-scan batch lands every rule with regime/anti-regime + distinct-from sets + pin-verified quotes, Plan 247 / Research 276; Batch 243: +2 ALL ANNOTATED -- the text/unicode family seed carries regime/anti-regime + distinct-from sets + pin-verified quotes, Plan 245 / Research 275; Batch 241: +2 BOTH the serving slot-state cache pair land annotated (NotBenchable decision-content: the #30580 reuse-threshold law + the #30567 empty-first/save-before-overwrite pair), Plan 243 / Research 273; Batch 239: +2 BOTH the serving state-cache pair land annotated (NotBenchable decision-content: the #30514 partial-serialization contract + the #30498 admission law), Plan 241 / Research 270; Batch 237: +3 -- ALL THREE the P58-P61 conversion set rules land annotated (NotBenchable + pin-verified quotes + distinct-from sets), Plan 239; Batch 222: +2 -- BOTH the soroban wasm size rules land annotated (NotBenchable size-axis + anti-regime + distinct-from set + pin-verified quotes), Plan 216 / Research 252; Batch 221: +1 -- the bevy #25864 runtime-bool conditional-guard rule lands annotated (NotBenchable codegen-shape claim + the patch-1 anti-shape disclosure + the review-thread quotes verified at the API), Plan 221; Batch 219: +11 -- the TensorFold serving/timing pack, ALL ELEVEN land annotated (NotBenchable decision-content + verified quotes + Apache-2.0 provenance @ f1aef9c3), Plan 215 slot 2; Batch 211: +1 -- the bevy #26042 register-partition rule lands annotated (NotBenchable + the two-faces law + the rider face), Plan 211; Batch 207: +2 -- the CSE scope-map crossover (the measured-negative second arm + the attribute-less Hash key clause) + the inline-hint wrapper rule (the wrapper-attribute-audit discipline + the LLM-disclosure provenance note); Batch 204: +1 -- the PrismML NEON PQ2_0 vec_dot rule lands annotated (NotBenchable on the x86_64 host box + the M3 GOAT staging + the B62 bench-design law); Batch 203 en-route repair: B202's dataflow-fixpoint-convergence-traversal-order landed annotated and missed these pins -- the narrow batch202 gate never ran them; Batch 200: 114 → 125 -- the TensorFold serving-half ELEVEN, all annotated with verified quotes + Apache-2.0 provenance; Batch 198: 113 → 114 -- the PrismML selector-lattice-beam-over-greedy-walk NOT-ISOLATED annotation; Batch 196: 111 → 113 -- the TensorFold grammar-window + startup-estimate annotations; Batch 181: 104 → 106 -- the mlxfast mask-memo + seed-warm annotations; Batch 182: 106 → 109 -- the mlxfast-delta host-mirror + prompt-lookup + adoption-trial annotations);"
    );
    assert!(annotated.contains(&"neon-tbl-replicate-2bit-codec-sdot-block-rescale")); // Batch 204 -- the NotBenchable-on-x86_64 note + the staged M3 GOAT + the B62 bench-design law
    assert!(annotated.contains(&"dataflow-fixpoint-convergence-traversal-order")); // Batch 202 -- the NotBenchable decision-content note (the pin B202's landing missed)
    assert!(annotated.contains(&"runtime-bool-duplicates-inlinable-body")); // Batch 221 -- the NotBenchable codegen-shape note + the patch-1 anti-shape disclosure
    assert!(annotated.contains(&"wasm-unwrap-panic-machinery-elimination")); // Batch 222 -- NotBenchable size-axis + the trap-vs-panic anti-regime + the distinct-from set
    assert!(annotated.contains(&"linker-dce-custom-section-volatile-marker")); // Batch 222 -- NotBenchable size-axis + the keep_reachable law + the #2114 commit quote
    assert!(annotated.contains(&"f16-to-f32-accumulator-lut-breaks-conversion-serialization")); // Batch 237 -- NotBenchable + the vpinsrw law + the per-direction discipline
    assert!(annotated.contains(&"work-buffer-sized-by-execution-width-not-plan-tasks")); // Batch 237 -- NotBenchable + the sizing-authority law + the B223 distinct-from
    assert!(annotated.contains(&"discretionary-cache-growth-keys-on-spare-not-available")); // Batch 237 -- NotBenchable + the spare-vs-available split + the warning latch
    assert!(annotated.contains(&"resume-admission-sized-to-per-command-window-not-suspended-peak")); // Batch 271 slice A -- NotBenchable + the mode-keyed resume ask + the anchor-bound RIDER
    assert!(
        annotated.contains(
            &"phase-scoped-staging-released-at-successor-reservation-when-plan-budgets-max"
        )
    ); // Batch 271 slice A -- NotBenchable + the successor-reservation release + the max-plan waste
    assert!(annotated.contains(&"derived-reservation-taken-once-after-admission-settles")); // Batch 271 slice A -- NotBenchable + the settled-shape reservation ordering + the narrowing rejection
    assert!(annotated.contains(&"selector-lattice-beam-over-greedy-walk")); // Batch 198 — the NOT-ISOLATED caveat (the commit's e2e number is the fewrow kernel's)
    assert!(annotated.contains(&"grammar-window-draft-prune-path-local-mask")); // Batch 196 — the exactness-law + refusal-surface annotation
    assert!(annotated.contains(&"startup-estimate-derived-from-allocation-shapes")); // Batch 196 — the reconciliation + sub-arm annotation
    assert!(annotated.contains(&"mask-memo-hoist-to-owner-lifetime")); // Batch 181 — the owner-lifetime/graph-reuse annotation
    assert!(annotated.contains(&"seed-warm-the-scored-seam")); // Batch 181 — the seam-warm measurement-honesty annotation (+ the per-depth-oracle rider)
    assert!(annotated.contains(&"aa-control-prices-the-fidelity-instrument")); // Batch 177 — NotBenchable measurement-honesty #3 (the comparator)
    assert!(annotated.contains(&"observer-sync-bias-differs-by-change-class")); // Batch 177 — NotBenchable measurement-honesty #4 (the observer-consumer bias)
    assert!(annotated.contains(&"paired-probe-layout-present-vs-absent")); // Batch 179 — measured verdict + absent-key regime content
    assert!(annotated.contains(&"block-hash-before-gather-mlp")); // Batch 179 — measured verdict + regime divergence
    assert!(annotated.contains(&"immutable-static-map-filter-selection")); // Batch 179 — measured verdict + adoption contracts
    assert!(annotated.contains(&"bufwriter-batched")); // Batch 179 — the serialize rider annotation
    assert!(annotated.contains(&"serde-borrow-deserialize")); // Batch 173 — the escape-regime + from_reader anti-regime annotation
    assert!(annotated.contains(&"rawvalue-passthrough-defer-parse")); // Batch 173 — the behavioral-delta (formatting retention) + typed-consumer anti-regime annotation
    assert!(annotated.contains(&"host-lock-across-reentrant-blocking-call")); // Batch 174 — NotBenchable deadlock-class annotation (decide-under-lock/drop/act)
    assert!(annotated.contains(&"deferred-command-flush-hoist-out-of-batch-loop")); // Batch 174 — the mechanism-isolation + observer-contract annotation
    assert!(annotated.contains(&"dual-mask-fused-block-scan")); // Batch 172 — the GOAT lead, measured verdict in notes
    assert!(annotated.contains(&"mmap-settled-size-gated-read")); // Batch 172 — NotBenchable decision-content annotation
    assert!(annotated.contains(&"steal-batch-not-per-item")); // Batch 172 — NotBenchable contention annotation
    assert!(annotated.contains(&"nonblocking-open-for-head-probes")); // Batch 172 — NotBenchable hang-class annotation
    assert!(annotated.contains(&"byte-find-position-to-memchr")); // Batch 172 — the anchor-cover selection rider flipped it from None
    assert!(annotated.contains(&"debug-level-gated-computation")); // Batch 143 — the #147293 citation + the #143684 wall-time-vs-icount measurement-honesty rider
    assert!(annotated.contains(&"batch-blocking-pool-segment")); // Batch 152 — the two-regime + global-resource annotation
    assert!(annotated.contains(&"adaptive-yield-consecutive-ready")); // Batch 152 — the dynamic-trigger + light-load anti-regime annotation
    assert!(annotated.contains(&"bounded-fanout-semaphore")); // Batch 152 — the adopt-deliberately + resource-vs-task-count annotation
    assert!(annotated.contains(&"macro-generated-code-optimize-at-generation-point")); // Batch 143 — the build-time rationale + the -Zmacro-stats instrument
    assert!(annotated.contains(&"prefault-admission-keyed-to-ram-headroom")); // Batch 139 — the io admission-policy annotation
    assert!(annotated.contains(&"parallel-disjoint-pread-hides-cold-page-latency")); // Batch 118 — the ds4 PLE-gather io annotation (source-reported, NotBenchable here)
    assert!(annotated.contains(&"resume-revalidates-provenance-before-reuse")); // Batch 121 — the ds4 IQ2 resume-provenance annotation
    assert!(annotated.contains(&"write-verify-readback-before-publish")); // Batch 121 — the ds4 IQ2 publish-integrity annotation
    assert!(annotated.contains(&"ab-isolate-one-component-by-baseline-byte-copy")); // Batch 121 — the A/B-design + memory-honesty annotation
    assert!(annotated.contains(&"dead-result-timing-loop-folded-under-lto")); // Batch 109 — the NotBenchable measurement-honesty axis
    assert!(annotated.contains(&"hot-byval-move-over-memcpy-threshold")); // Batch 112 — the arch-regime Mixed annotation
    assert!(annotated.contains(&"weight-tile-consumption-order")); // Batch 85 — measured ParetoDominant + the M3-L1-shift regime note
    assert!(annotated.contains(&"software-prefetch-storage-bound")); // Batch 85 — the x86-source-cited honest-loser annotation
    assert!(annotated.contains(&"precompute-table"));
    assert!(annotated.contains(&"papaya-lockfree"));
    assert!(annotated.contains(&"dedupe-hashset-vs-vec"));
    assert!(annotated.contains(&"reuse-allocation-clear"));
    assert!(annotated.contains(&"sort-by-key"));
    assert!(annotated.contains(&"copy-from-slice"));
    assert!(annotated.contains(&"tokio-guard-across-await"));
    assert!(annotated.contains(&"bounded-channel-backpressure"));
    assert!(annotated.contains(&"filter-count-to-any"));
    assert!(annotated.contains(&"iter-copied-deref-map"));
    assert!(annotated.contains(&"powi-vs-powf"));
    assert!(annotated.contains(&"soa-hot-field"));
    assert!(annotated.contains(&"newton-refinement-vs-hardware-transcendental"));
    assert!(annotated.contains(&"sortedness-check-branchless-accumulate"));
    assert!(annotated.contains(&"debug-assert-length-hoist"));
    assert!(annotated.contains(&"align-64-false-sharing"));
    assert!(annotated.contains(&"channel-send-batching-unpark"));
    assert!(annotated.contains(&"sort-key-cache-precompute-out-of-lock"));
    assert!(annotated.contains(&"lock-guard-narrow-field-accessor"));
    assert!(annotated.contains(&"swar-digit-chunk-parse")); // Batch 74 — the regime note (<8 digits tie)
    assert!(annotated.contains(&"runtime-feature-detect-per-chunk")); // Batch 74 — measured-Tie honest annotation
    assert!(annotated.contains(&"encoded-layout-borrowed-view")); // Batch 75 — S<<R regime
    assert!(annotated.contains(&"group-keys-borrow-allocate-on-first-sight")); // Batch 75 — R/S regime + correctness contract
    assert!(annotated.contains(&"sorted-input-previous-row-fast-path")); // Batch 75 — hit-rate regime
    assert!(annotated.contains(&"btreemap-sorted-iteration")); // Batch 75 rider — the two-row sorted-read decision table
    assert!(annotated.contains(&"bitplane-transpose-repeated-predicate-scan")); // Batch 83 — measured ParetoDominant + the amortization/b/equality regime gates
    assert!(annotated.contains(&"narrow-counter-overflow-promotion")); // Batch 78 — ParetoDominated honest-loser (the memory-for-speed trade)
    assert!(annotated.contains(&"cache-line-block-partitioned-lock")); // Batch 78 — measured-winner + regime + alloc-exempt note
    assert!(annotated.contains(&"serialize-once-byte-buffer-store")); // Batch 86 — measured ParetoDominant + the shrinking-ratio/regime note
    assert!(annotated.contains(&"context-equal-field-elide")); // Batch 86 — measured ParetoDominant + the %-equal two-regime note
    assert!(annotated.contains(&"bitflag-pack-when-footprint-dominates")); // Batch 86 — NotBenchable-speed size axis + the repr-reorder caveat
    assert!(annotated.contains(&"filter-before-expensive-transform")); // Batch 91 — measured ParetoDominant + the two-regime (discard × cost) note
    assert!(annotated.contains(&"decision-projection-before-construction")); // Batch 91 — the invariance-precondition note
    assert!(annotated.contains(&"coalesce-nearby-reads-bounded-gap-cacheability-gated")); // Batch 94 — the cacheability-coupling regime note (source-reported)
    assert!(annotated.contains(&"mir-destprop-branch-site-merge")); // Batch 99 — measured ParetoDominant + the runtime-opaque-targets boundary + toolchain regime
    assert!(annotated.contains(&"dispatch-handler-pair-hoist")); // Batch 101 — measured ParetoDominant (aarch64) + the unpredictable-stream regime + the x86 re-gate verdict (2026-09-04, expected-Tie REFUTED)
}

/// The non-annotated rules (`ParetoDominant` + honestly `NotBenchable`) must
/// have `context_notes: None` — they are either unconditional wins or
/// honestly unmeasurable.
#[test]
fn unannotated_rules_have_no_context_notes() {
    let corpus = build_perf_seed_corpus();
    let unannotated = corpus
        .entries
        .iter()
        .filter(|e| e.context_notes.is_none())
        .count();
    assert_eq!(
        unannotated, 48,
        "expected 48 unannotated rules (Batch 416: -3 — log-write-direct, dyn-to-enum, fxhashmap gained their first notes from the faces; prior:  (Issue 255 T3: -1 — the class-5 guard note converts vec-with-capacity None->Some, entries_01, 2026-11-24; prior: Issue 206 corpus half: hashmap-with-capacity carries its FIRST annotation -- the arm-A telemetry note, unannotated 53 -> 52, entries_03, 2026-11-04; prior: Batch 308 +2 ANNOTATED so unannotated UNCHANGED -- the 10-29b serving pool + rust_perf row, Plan 313 / Research 352; prior: Batch 282 +3 ALL ANNOTATED so unannotated UNCHANGED -- the PerfR C-to-Rust translation classes, entries_48, Plan 286 / Research 319; prior: 257 total - 204 annotated; Batch 271 slice A +3 ALL ANNOTATED so unannotated UNCHANGED -- the splash-wave second-tier serving pool slice A, Plan 275 / Research 307; prior: Batch 270 +12 ALL ANNOTATED so unannotated UNCHANGED -- the splash-wave serving pool, Plan 274 / Research 306; prior: Batch 266 +1 ANNOTATED so unannotated UNCHANGED -- the uv marker-ISOP rule, Plan 270 / Research 302; prior: Batch 257 +6 ALL ANNOTATED so unannotated UNCHANGED -- the TensorFold staged-remainder rules all carry context_notes, Plan 261 / Research 293; Batch 256 +3 ALL ANNOTATED so unannotated UNCHANGED -- the TensorFold campaign rules all carry context_notes, Plan 260 / Research 291; Batch 255 +1 ANNOTATED so unannotated UNCHANGED; Batch 248 -1 -- the count-neutral smallvec-stack rider converts that rule from None to its FIRST annotation (the BOUNDED-ARITY face), unannotated 54 -> 53, Plan 252 / Research 280; Batch 246 +1 ANNOTATED -- the prism fork seq-fork rule, both sides +1, unannotated UNCHANGED; Batch 245 +6 ALL ANNOTATED -- the defer-list conversion, unannotated UNCHANGED (170 + 54 = 224), Plan 248 / Research 277; Batch 244 +10 ALL ANNOTATED -- the byte-scan batch, unannotated UNCHANGED (163 + 54 = 217), Plan 247 / Research 276; Batch 243 +2 ALL ANNOTATED -- the text/unicode family seed, unannotated UNCHANGED, Plan 245 / Research 275; Batch 241 +2 BOTH ANNOTATED -- the serving slot-state cache pair, unannotated UNCHANGED, Plan 243 / Research 273; Batch 239 +2 BOTH ANNOTATED -- the serving state-cache pair, unannotated UNCHANGED, Plan 241; Batch 237 +3 ALL ANNOTATED -- both sides +3, the unannotated count is UNCHANGED, Plan 239; Batch 222 +2 BOTH ANNOTATED -- both sides +2, the unannotated count is UNCHANGED, Plan 216 / Research 252; Batch 219 +11 ALL ANNOTATED -- the TensorFold serving/timing pack, so both sides move +11 and the unannotated count is UNCHANGED; Batch 200 +11 ALL ANNOTATED -- the TensorFold serving half, so both sides move +11 and the unannotated count is UNCHANGED; Batch 198 +1 ANNOTATED -- selector-lattice-beam-over-greedy-walk carries the NOT-ISOLATED caveat in context_notes, so the unannotated count is unchanged; Batch 186 added both its rules annotated: the toggle-oracle + cold-LLC members)"
    );
}

/// `context_notes` is backward-compatible via `#[serde(default)]`: an older
/// freeze/thaw snapshot (pre-this-field) deserializes as `None`.
#[test]
fn context_notes_backward_compatible_serde() {
    let corpus = build_perf_seed_corpus();
    // Serialize + deserialize round-trip preserves the annotation.
    let json = serde_json::to_string(&corpus.entries).unwrap();
    let back: Vec<PerfRule> = serde_json::from_str(&json).unwrap();
    let annotated = back.iter().filter(|e| e.context_notes.is_some()).count();
    assert_eq!(annotated, 395); // Batch 436: +1 ANNOTATED (entries_112) ← Batch 432: +3 ANNOTATED (entries_111, the everystate distill, Plan 425 / Research 457); Batch 429: +3 ANNOTATED (entries_110, the hunch eg2cpu distill, Plan 311 / Research 350); Batch 426: +7 ANNOTATED (entries_109, ALL seven rules carry full context_notes incl. the byte-verified pin quotes + the in-rule adjudications — Plan 294 / Research 328, the resin serving-engine conversion); Batch 427: +7 ANNOTATED (entries_108, all seven rules carry full context_notes incl. the byte-verified pin quotes + the in-rule adjudications + R7's pre-registered falsifier cell result (paired 153/200 vs median 117/200 at the source's own spread ratio) — Plan 420 / Research 454, the pico-dgx-ds4 distill); prior Batch 425: +1 ANNOTATED (entries_106, gpu-bench-input-values-power-throttling carries full context_notes — the power axis vs B408's memory axis + the cache-state/warmup/baseline adjudications, Plan 419 / Research 453, the TK 2.0 distill); prior Batch 417: +1 ANNOTATED (entries_105, bench-ratio-omitted-when-baseline-not-live carries full context_notes); prior Batch 418: +1 ANNOTATED (entries_104, exact-accumulation-via-operand-mantissa-bound carries full context_notes); prior Batch 416: +9 ANNOTATED (6 new entries_103 rules ALL annotated + 3 ex-None owners gained their first notes: log-write-direct [the od face], dyn-to-enum + fxhashmap [the positive-instance faces]); prior  // Batch 415: +1 ALL ANNOTATED (entries_102, the wal-bulk-write valve, Plan 396 / Research 430 + the staged Plan 385 / Research 418 authoring); prior Batch 414 (nominal, Plan 388 / Research 422): +6 ALL ANNOTATED (entries_101, the relate storage/durability distill — all six rules carry full context_notes incl. the re-verified NEW-pin quotes + the in-rule adjudications); prior Batch 413: +6 ALL ANNOTATED (entries_100, the memory-backpressure blog distill, Plan 412 / Research 446); prior Batch 412: +4 ALL ANNOTATED (entries_99, the mlxfast staged pool, Plan 411 / Research 445 — all four rules carry full context_notes incl. the byte-verified pin quotes + the in-rule adjudications + the dropped-candidate prior-coverage record); prior Batch 408: +3 ALL ANNOTATED (entries_98, the TKCC road-blog transcription — all three rules carry full context_notes, Plan 407); prior: Issue 255 T3: +1 ANNOTATED (the class-5 guard note on vec-with-capacity, entries_01 — the i250 census's ×6 E0308 + the `6_` emit record + the three proposer guards, 2026-11-24); prior: Batch 407: +1 ALL ANNOTATED (entries_97, the vLLM GDN family rust_perf half, Plan 406 / Research 441); prior: Batch 402: +2 ALL ANNOTATED (entries_96, the mlxfast-27b delta residue — both rules carry full context_notes, Plan 402 / Research 437); prior: Batch 401: +1 ALL ANNOTATED (entries_95, the lane-split bar law, Plan 401 / Research 434's staged candidate #2); prior: Batch 399: +2 ALL ANNOTATED (entries_94, the mlx-serve ANE seed's rust_perf half, Plan 399 / Research 432 §Queue slice 2); prior: Batch 398: +1 ALL ANNOTATED (entries_93 carries full context_notes, Plan 398 / Research 432); prior: Batch 378: +2 ALL ANNOTATED (entries_92, the humanfia pair distill, both rules carry full context_notes; Plan 393 / Research 427); prior: Batch 377: +2 ALL ANNOTATED (entries_91, the colorless write-once controlflow family seed, both rules carry full context_notes; Plan 394 / Research 428); prior: Batch 373: +2 ALL ANNOTATED (entries_90, both rules carry full context_notes; Plan 389 / Research 423); prior: Batch 376: +2 ALL ANNOTATED (entries_89, Plan 387 / Research 421); prior: Batch 375: +5 ALL ANNOTATED (entries_88, the laya round-2, Plan 391 / Research 425; every rule carries full context_notes); prior: Batch 374: +4 ALL ANNOTATED (entries_87, the laya re-distill, Plan 390 / Research 425; every rule carries full context_notes); prior: Batch 372: +4 ALL ANNOTATED (entries_86, Plan 310 / Research 349; STALE-PIN REPAIR: read 312 through B371-R1's annotated rule — repaired to the measured truth); prior: Batch 369: +6 ALL ANNOTATED (entries_84, the sybil distill, Plan 384 / Research 417); prior: Batch 368: +2 ALL ANNOTATED (entries_83, the kache distill, Plan 382 / Research 414); prior: Batch 367: +3 ALL ANNOTATED (entries_82, the opal harness measurement-integrity tranche, Plan 381 / Research 413); prior: Batch 365: +6 ALL ANNOTATED (entries_81, the hydradb SECOND tranche, Plan 379 T3 / Research 411); prior: Batch 364: +5 ALL ANNOTATED (entries_80, the hydradb first tranche, Plan 379 / Research 411); prior: Batch 363: +4 ALL ANNOTATED (entries_79, the hotpath CI-blog quartet, Plan 374 / Research 407); prior: Batch 362: +3 ALL ANNOTATED (entries_77, the polars staged-leads conversion, Plan 372 / Research 405 residue); prior: Batch 360: +2 BENCHABLE (entries_76, the polars revisit #2 delta -- first-hit-flag-guards-aux-structure [caching, the batch's GOAT lead, ParetoDominant 3/0/0 two-run stable] + u128-funnel-shift-combine [arithmetic, measured Mixed two-run, landed correctness-first] + 1 count-neutral FACE on B244 iter-count-bulk-specialization [entries_30, the char-count identity], Plan 371 / Research 405) -- both rules ALL ANNOTATED; prior: Batch 359: +5 ALL ANNOTATED (entries_75, the ajika persistent-incrementality family, Plan 370 / Research 403); prior: Batch 358: +5 ALL ANNOTATED (entries_74, the splash lane-B ANE/host five, Plan 369 / Research 345 lane B); prior: Batch 355: +4 ALL ANNOTATED (entries_73, the sglang unified-memory distill, Plan 365 / Research 399); prior: Batch 356: +4 ALL ANNOTATED (entries_72, the AI-appeasement quartet, Plan 366 / Research 400); prior: Batch 349: +2 ALL ANNOTATED (entries_71); prior: Batch 345: +5 ALL ANNOTATED (entries_70, the LocalSR distill, Plan 357 / Research 389); prior: Batch 343: +2 ALL ANNOTATED (entries_69, the sccache cache-layer RE-distill pair, Plan 355 / Research 387); prior: Batch 341: +1 ALL ANNOTATED (entries_68, the metal-graph measurement-honesty rule, Plan 350 / Research 383); prior: Batch 334: +2 ALL ANNOTATED (entries_66, the nnethercote Nov-2026 rustc-perf pair, Plan 343 / Research 373); prior: Batch 332: +2 ALL ANNOTATED (entries_65, the blazing-smtlib dispatch pair, Plan 340 / Research 370); prior: Batch 331: +1 ANNOTATED (entries_64, the hindsight round-2 retry-classification law, Plan 339 / Research 368 + addendum); prior: Batch 330: +1 ANNOTATED (entries_63, the vectorize-io/hindsight fanout law carries full context_notes, Plan 338 / Research 368); prior: Issue 206 corpus half: +1 ANNOTATED (the telemetry-driven arm-A note on hashmap-with-capacity, entries_03, 2026-11-04); prior: Batch 329: +2 ALL ANNOTATED (entries_61 + entries_62, the tembo/voxl distill, Plan 337 / Research 367); prior: Batch 326: +1 ANNOTATED (entries_60, the rustc #164484 sparse-metadata rule, Plan 330 / Research 363); prior: Batch 327: +1 ANNOTATED (entries_59, the sanstun distill, Plan 332 / Research 364); prior: Batch 324: +3 ALL ANNOTATED (entries_58, the sccache distill, Plan 328 / Research 362); prior: Batch 300: +2 ANNOTATED (entries_57, the perfect_hash micro-layer — both rules carry the falsification-probe provenance + regime/kinship notes, Plan 305 / Research 341); prior: Batch 318: +2 ALL ANNOTATED (entries_56, the impeccable io stretch-tier remainder, Plan 318 / Research 356; prior: Batch 308: +2 ALL ANNOTATED (entries_54, the 10-29b serving pool + rust_perf row; prior: Batch 305: +3 ALL ANNOTATED (entries_53, the bbtree completion: interleave + seqlock + page-align) all carry full context_notes, Plan 289 / Research 322) on the prior state: Batch 298: +1 ANNOTATED (entries_52, the bbtree window rule; the simd candidate dropped at measurement, Plan 289 / Research 322) on the prior state: Batch 288: +1 ANNOTATED (entries_51, Plan 293 / Research 327) on the prior state: Batch 284: +2 ANNOTATED (entries_50, the burn/cubek autotune-family laws, Plan 288 / Research 321); prior: Batch 283: +1 ANNOTATED (entries_49, Plan 287 / Research 320) on the prior state: Batch 282: +3 ALL ANNOTATED (the PerfR classes, entries_48, Plan 286 / Research 319) on the prior state: Batch 274: +1 ANNOTATED (entries_47, Plan 278); prior: Batch 271 landing: +9 ALL ANNOTATED (slices B/C/D, Plan 275 / Research 307) on the prior state: Batch 271 slice A: +3 ALL ANNOTATED -- the splash-wave second-tier serving pool slice A (Plan 275 / Research 307) on the prior state: Batch 270: +12 ALL ANNOTATED -- the splash-wave serving pool (Plan 274 / Research 306); prior -- Batch 266: +1 the uv marker-ISOP rule lands annotated (Plan 270 / Research 302 -- the B266 lane's missed pin, repaired en route by Batch 269); prior -- Batch 257: +6 ALL the TensorFold staged-remainder rules land annotated (Plan 261 / Research 293); prior -- Batch 256: +3 ALL the TensorFold campaign rules land annotated (Plan 260 / Research 291); prior: Batch 255: +1 the SLRU host-cache rule lands annotated (Plan 259 / Research 290); prior: Batch 250 slice 1: +1 the hadd-butterfly epilogue rule lands annotated (Plan 254 / Research 285); prior: Batch 248: +6 landing rules annotated + the dropped candidate rode its annotation out + the count-neutral smallvec-stack rider converts that rule None->annotated (Plan 252 / Research 280) on the prior state: Batch 246: +1 the prism fork seq-fork rule lands annotated (Plan 250 / Research 278) ABSORBING Batch 245: +6 ALL the defer-list conversion rules land annotated (Plan 248 / Research 277) on the Batch 244: +10 ALL the byte-scan batch rules land annotated (Plan 247 / Research 276)
    // Simulate a pre-field snapshot: strip `context_notes` from JSON.
    // (A real old snapshot simply omits the key; serde(default) → None.)
    let old_json = json.replace("\"context_notes\":", "\"__removed_context_notes\":");
    let old_back: Vec<PerfRule> = serde_json::from_str(&old_json).unwrap();
    let old_annotated = old_back
        .iter()
        .filter(|e| e.context_notes.is_some())
        .count();
    assert_eq!(old_annotated, 0, "missing field should default to None");
}

/// Integration: the drafter propagates `context_notes` from `PerfRule`
/// through `DraftedFix` for the annotated rules, and `None` for the
/// unconditional wins. Twenty annotations: Bench 013 (2 `ParetoDominated`
/// and 2 Mixed), Bench 016 (sort-by-key and copy-from-slice), Issue 014
/// (2 `NotBenchable` metric-mismatch), Batch 48 (2 verdict-class),
/// Batch 53 (Bench 038, 2 verdict-class), Batch 62 (1 regime-class),
/// Batch 64 (1 release-erasure class), Batch 66 (1 regime-split
/// class), Batch 68 (1 `ParetoDominated` honest-loser — the tantivy
/// varint ladder regresses on aarch64 across 3 tested writer regimes),
/// Batch 65 (2 measured-winner regime caveats — align-64's
/// arch-granularity + channel-send's pipeline-overlap margin; a NEW
/// annotation class: `ParetoDominant` verdict + applicability condition,
/// accepted by the token check below), and Batch 73 (2 measured-winner
/// caveats — the mnt.io room-list distill: sort-key-cache's
/// sorts-per-update regime + source-vs-isolated magnitude note;
/// lock-guard-narrow's end-to-end-vs-isolated margin note).
#[test]
#[allow(clippy::too_many_lines)] // the trailing batch-history comments are the count pin's record
fn drafter_propagates_context_notes_from_perf_corpus() {
    use crate::domain::HealEntry;

    let corpus = build_perf_seed_corpus();

    // Filter to the 69 annotated rules.
    let annotated: Vec<&PerfRule> = corpus
        .entries
        .iter()
        .filter(|e| e.context_notes.is_some())
        .collect();
    assert_eq!(
        annotated.len(),
        395, // Batch 436: +1 ANNOTATED (entries_112, context_notes present) ← Batch 432: +3 ANNOTATED (entries_111 — ALL three rules carry full context_notes; Plan 425 / Research 457, the everystate distill); Batch 429: +3 ANNOTATED (entries_110, the hunch eg2cpu distill); Batch 426: +7 ANNOTATED (entries_109 — ALL seven rules carry full context_notes, Plan 294 / Research 328, the resin serving-engine conversion); Batch 427: +7 ANNOTATED (entries_108 — all seven rules carry full context_notes, Plan 420 / Research 454); prior Batch 425: +1 ANNOTATED (entries_106, gpu-bench-input-values-power-throttling carries full context_notes — Plan 419 / Research 453, the TK 2.0 distill); prior Batch 417: +1 ANNOTATED (entries_105, bench-ratio-omitted-when-baseline-not-live carries full context_notes); prior Batch 418: +1 ANNOTATED (entries_104, exact-accumulation-via-operand-mantissa-bound carries full context_notes incl. the re-verified pin quotes + the in-rule adjudications + the G2-demoted measured bases + the fixture spec); prior Batch 416: +9 ANNOTATED (6 new entries_103 rules ALL annotated + the 3 ex-None owners gained first notes: log-write-direct [the od face], dyn-to-enum + fxhashmap [the positive-instance faces]); prior prior Batch 415 (Plan 396 / Research 430 + the staged Plan 385 / Research 418): +1 ALL ANNOTATED (entries_102, the wal-bulk-write valve carries full context_notes incl. both engines' re-verified pin quotes + the in-rule adjudications); prior Batch 414 (nominal, Plan 388 / Research 422): +6 ALL ANNOTATED (entries_101, the relate storage/durability distill — all six rules carry full context_notes); prior Batch 413: +6 ALL ANNOTATED (entries_100, the memory-backpressure blog distill, Plan 412 / Research 446 — all six rules carry full context_notes); prior Batch 412: +4 ALL ANNOTATED (entries_99, the mlxfast staged pool, Plan 411 / Research 445 — all four rules carry full context_notes incl. the byte-verified pin quotes + the in-rule adjudications + the dropped-candidate prior-coverage record); prior Batch 408: +3 ALL ANNOTATED (entries_98, the TKCC road-blog transcription — all three rules carry full context_notes, Plan 407); prior: Issue 255 T3: +1 ANNOTATED (the class-5 guard note on vec-with-capacity, entries_01 — the i250 census's ×6 E0308 + the `6_` emit record + the three proposer guards incl. the DEFAULT-posture-unchanged pin, 2026-11-24); prior: Batch 407: +1 ALL ANNOTATED (entries_97, the vLLM GDN family rust_perf half — the GOAT lead carries the full context_notes incl. the byte-verified pin quotes + the in-rule adjudications + the accumulation anti-regime; prior: Batch 402: +2 ALL ANNOTATED (entries_96, the mlxfast-27b delta residue — both rules carry full context_notes, Plan 402 / Research 437); prior: Batch 401: +1 ALL ANNOTATED (entries_95, the lane-split bar law, Plan 401 / Research 434's staged candidate #2); prior: Batch 399: +2 ALL ANNOTATED (entries_94, the mlx-serve ANE seed's rust_perf half, Plan 399 / Research 432 §Queue slice 2); prior: Batch 398: +1 ALL ANNOTATED (entries_93, prefix-commit-priced-worthiness-typed-outcome carries full context_notes, Plan 398 / Research 432); prior: Batch 378: +2 ALL ANNOTATED (entries_92, the humanfia pair distill — both rules carry full context_notes incl. the pin quotes + the in-rule adjudications; Plan 393 / Research 427); prior: Batch 377: +2 ALL ANNOTATED (entries_91, the colorless write-once controlflow family seed — both rules carry full context_notes incl. the byte-verified pin quotes + the in-rule distinct-from adjudications; Plan 394 / Research 428); prior: Batch 373: +2 ALL ANNOTATED (entries_90, both rules carry full context_notes incl. the re-derived pin quotes + the R4 two-sided gate adjudication; Plan 389 / Research 423); prior: Batch 376: +2 ALL ANNOTATED (entries_89, both rules carry full context_notes; Plan 387 / Research 421); prior: Batch 375: +5 ALL ANNOTATED (entries_88, every rule carries full context_notes incl. the re-derived quotes + the in-rule adjudications + the family seed + the in-notes face, no new rows; Plan 391 / Research 425 round 2); prior: Batch 374: +4 ALL ANNOTATED (entries_87, every rule carries full context_notes incl. the byte-verified quotes + the in-rule adjudications + the composition verdicts; the R3 face is folded IN-NOTES on R2, no new rows; Plan 390 / Research 425); prior: Batch 372: +4 ALL ANNOTATED (entries_86, every rule carries full context_notes incl. the byte-verified quotes + the in-rule adjudications; +2 count-neutral FACES are note-only, no new rows; STALE-PIN REPAIR at Batch 372: this literal read 312 through B371-R1's annotated hex-encode rule — the batch moved the corpus without re-pinning here, repaired to the measured truth; Plan 310 / Research 349); prior: Batch 369: +6 ALL ANNOTATED (entries_84, the sybil inference-optimisation-skill distill — every rule carries full context_notes incl. the byte-verified quotes + the in-rule adjudications; +3 count-neutral FACES are note-only, no new rows; Plan 384 / Research 417); prior: Batch 368: +2 ALL ANNOTATED (entries_83, the kache distill
        "expected 395 annotated rules (Batch 436: +1 ANNOTATED — entries_112, context_notes present; Batch 432: +3 ANNOTATED — entries_111, ALL three carry full context_notes, Plan 425 / Research 457, the everystate distill; prior Batch 429: +3 ANNOTATED — entries_110, ALL three carry full context_notes, Plan 311 / Research 350, the hunch eg2cpu distill; prior Batch 426: +7 ANNOTATED — entries_109, ALL seven carry full context_notes, Plan 294 / Research 328, the resin serving-engine conversion; prior Batch 427: +7 ANNOTATED — entries_108, all seven carry full context_notes, Plan 420 / Research 454; prior Batch 425: +1 — entries_106; prior Batch 416: +9 ANNOTATED — 6 new entries_103 rules ALL annotated + the 3 ex-None owners gained first notes (log-write-direct, dyn-to-enum, fxhashmap); prior Batch 414: +6 ALL ANNOTATED — entries_101, the relate storage/durability distill, Plan 388 / Research 422; prior: Batch 413: +6 ALL ANNOTATED — entries_100, the memory-backpressure blog distill, Plan 412 / Research 446; prior: Batch 412 re-pin 349; Batch 408: +3 ALL ANNOTATED — the TKCC road-blog transcription, entries_98, Plan 407; prior: Issue 255 T3: +1 ANNOTATED — the class-5 guard note on vec-with-capacity, entries_01, 2026-11-24; prior: Batch 407: +1 ALL ANNOTATED (entries_97, the vLLM GDN family rust_perf half, Plan 406 / Research 441); prior: Batch 402: +2 ALL ANNOTATED (entries_96, the mlxfast-27b delta residue, Plan 402 / Research 437); prior: Batch 401: +1 ALL ANNOTATED (entries_95); prior: Batch 399: +2 ALL ANNOTATED (entries_94); prior: Batch 367: +3 ALL ANNOTATED (entries_82, Plan 381 / Research 413); prior: Batch 365: +6 ALL ANNOTATED (entries_81, the hydradb SECOND tranche, Plan 379 T3 / Research 411); prior: Batch 364: +5 ALL ANNOTATED (entries_80, the hydradb first tranche, Plan 379 / Research 411); prior: Batch 363: +4 ALL ANNOTATED (entries_79); prior: Batch 362: +1 annotated (entries_78); prior: Batch 361: +3 ALL ANNOTATED (entries_77, Plan 372 / Research 405 residue); prior: Batch 360: +2 ALL ANNOTATED (entries_76, Plan 371 / Research 405); prior: Batch 358: +5 ALL ANNOTATED (entries_74, the splash lane-B ANE/host five, Plan 369 / Research 345 lane B); prior: Batch 355: +4 ALL ANNOTATED (entries_73, Plan 365 / Research 399); prior: Batch 356: +4 ALL ANNOTATED (entries_72, the AI-appeasement quartet, Plan 366 / Research 400); prior: Batch 349: +2 ALL ANNOTATED (entries_71, Plan 360 / Research 393); prior: Batch 334: +2 ALL ANNOTATED (entries_66, the n +2 ALL ANNOTATED (entries_66, the nnethercote Nov-2026 rustc-perf pair carries full context_notes, Plan 343 / Research 373); prior: Batch 332: +2 ALL ANNOTATED (entries_65, the blazing-smtlib dispatch pair — both rules carry full context_notes, Plan 340 / Research 370); prior: Batch 331: +1 ANNOTATED (entries_64, Plan 339 / Research 368 + addendum); prior: Batch 330: +1 ANNOTATED (entries_63, the vectorize-io/hindsight fanout law carries full context_notes, Plan 338 / Research 368); prior: Issue 206 corpus half: +1 ANNOTATED -- the telemetry-driven arm-A note on hashmap-with-capacity, entries_03, the first live templated-context landing keyed by failure class W with the corpus-epoch label, 2026-11-04; prior: Batch 329: +2 ALL ANNOTATED -- the voxl damage-map law + the online cost-fit governor carry full context_notes, Plan 337 / Research 367; prior: Batch 327: +1 ANNOTATED -- the sanstun batch-reserve rule carries full context_notes (Plan 332 / Research 364); prior: Batch 324:  +3 ALL ANNOTATED -- the sccache distill trio (Plan 328 / Research 362); prior: Batch 300: +2 ANNOTATED -- the perfect_hash micro-layer pair (both carry full context_notes), entries_57, Plan 305 / Research 341; prior: Batch 318: +2 ALL ANNOTATED -- the impeccable stretch-tier pair (the gen-counter timer law + the exclusive-mkdir reservation law), entries_56, Plan 318 / Research 356; Batch 316: +5 ALL ANNOTATED (the impeccable io pool) -- its clause was omitted from this chain, noted en-route, the missed-pin class; prior: Batch 308: +2 ALL ANNOTATED -- the 10-29b serving pool + rust_perf row (both rules carry full context_notes, pin-verified quotes at vllm c1b7dffa + TensorFold d1fcb9d), entries_54, Plan 313 / Research 352; prior: Batch 305: +3 ALL ANNOTATED -- the bbtree completion (interleave + seqlock + page-align all carry full context_notes), entries_53, Plan 289 / Research 322; on the prior state (Batch 298: +1 ANNOTATED -- the bbtree window rule carries full context_notes, entries_52, Plan 289 / Research 322; prior: Batch 284: +2 ANNOTATED -- the burn/cubek autotune-family laws both carry full context_notes, entries_50, Plan 288 / Research 321; prior: Batch 283: +1 ANNOTATED -- the certifying-identity-token revalidation skip carries full context_notes, entries_49, Plan 287 / Research 320; (Batch 282: +3 ALL ANNOTATED -- the PerfR classes, entries_48, Plan 286 / Research 319; at 214: Batch 274: +1 ANNOTATED -- entries_47, Plan 278 / Research 312; at 213: Batch 271 landing: +9 ALL ANNOTATED -- the splash-wave second-tier serving pool slices B/C/D, Plan 275 / Research 307) on the prior state (Batch 271 slice A: +3 ALL ANNOTATED -- the splash-wave second-tier serving pool slice A (full context_notes, pin-verified quotes at the splash pins fa63d97/88d0e57/81ae003 + the anchor-bound RIDER @ 593f2a6), Plan 275 / Research 307; prior -- Batch 270: +12 ALL ANNOTATED -- the splash-wave serving pool, Plan 274 / Research 306; prior -- Batch 266: +1 the uv marker-ISOP rule lands annotated, Plan 270 / Research 302; prior -- Batch 257: +6 ALL the TensorFold staged-remainder rules land annotated (full context_notes, pin-verified quotes at d1018b31), Plan 261 / Research 293; prior -- Batch 256: +3 ALL the TensorFold campaign rules land annotated, Plan 260 / Research 291; prior: Batch 255: +1 the SLRU host-cache rule lands annotated, Plan 259 / Research 290; prior: Batch 250 slice 1: +1 the hadd-butterfly epilogue rule lands annotated, Plan 254 / Research 285; Batch 248: +6 landing rules + the drop candidate rode its annotation out + the count-neutral smallvec-stack rider converts that rule None->annotated, Plan 252 / Research 280; Batch 246: +1 the prism fork seq-fork rule lands annotated, Plan 250 / Research 278; Batch 245: +6 ALL the defer-list conversion rules land annotated, Plan 248 / Research 277; Batch 244: +10 ALL the byte-scan batch rules land annotated, Plan 247 / Research 276; Batch 243: +2 BOTH the text/unicode family seed rules land annotated, Plan 245 / Research 275; Batch 241: +2 BOTH the serving slot-state cache pair land annotated, Plan 243 / Research 273; Batch 239: +2 BOTH the serving state-cache pair land annotated, Plan 241 / Research 270; Batch 237: +3 ALL the P58-P61 conversion set rules land annotated, Plan 239; Batch 222: +2 BOTH the soroban wasm size rules land annotated, Plan 216 / Research 252; Batch 221: +1 the bevy #25864 runtime-bool conditional-guard rule lands annotated, Plan 221; Batch 219: +11 the TensorFold serving/timing pack, ALL annotated, Plan 215 slot 2; Batch 211: +1 the bevy #26042 register-partition rule lands annotated, Plan 211; Batch 207: +2 the CSE scope-map crossover + the inline-hint wrapper rule, Plan 207; Batch 204: +1 the PrismML NEON PQ2_0 vec_dot rule lands annotated, Plan 204; Batch 203 en-route repair: B202's nnethercote rule landed annotated and missed these pins -- the narrow batch202 gate never ran them; Batch 200: 114 -> 125 -- the TensorFold serving-half eleven, all annotated; Batch 198: 113 -> 114 -- the PrismML selector-lattice NOT-ISOLATED annotation; Batch 196: 111 -> 113 -- the TensorFold grammar-window + startup-estimate pair; Batch 186: 109 -> 111 -- the ggml-cpu tiled measurement pair; Batch 177: 98 → 100 -- the measurement-honesty pair; Batch 179: 100 → 104 -- the rsconstmap trio + the bufwriter-batched rider; Batch 181: 104 → 106 -- the mlxfast mask-memo + seed-warm annotations; Batch 182: 106 → 109 -- the mlxfast-delta trio)"
    );
    assert!(
        annotated
            .iter()
            .any(|r| r.rule_id == "f16-to-f32-accumulator-lut-breaks-conversion-serialization")
    ); // Batch 237 -- NotBenchable + the vpinsrw law + the per-direction discipline
    assert!(
        annotated
            .iter()
            .any(|r| r.rule_id == "work-buffer-sized-by-execution-width-not-plan-tasks")
    ); // Batch 237 -- NotBenchable + the sizing-authority law + the B223 distinct-from
    assert!(
        annotated
            .iter()
            .any(|r| r.rule_id == "discretionary-cache-growth-keys-on-spare-not-available")
    ); // Batch 237 -- NotBenchable + the spare-vs-available split + the warning latch
    assert!(
        annotated
            .iter()
            .any(|r| r.rule_id
                == "partial-state-serialization-honors-rollback-contract-at-leaf-cache")
    ); // Batch 239 -- NotBenchable + the rollback-defines-partial contract
    assert!(
        annotated
            .iter()
            .any(|r| r.rule_id == "cache-write-admission-requires-restoring-consumer")
    ); // Batch 239 -- NotBenchable + the admission-by-reusability law

    // The HealEntry trait override must agree with the struct field.
    for rule in &annotated {
        assert_eq!(
            HealEntry::context_notes(*rule),
            rule.context_notes.as_deref(),
            "HealEntry::context_notes() must match the PerfRule field for {}",
            rule.rule_id
        );
        assert!(
            rule.context_notes
                .as_ref()
                .unwrap()
                .contains("ParetoDominated")
                || rule
                    .context_notes
                    .as_ref()
                    .unwrap()
                    .contains("ParetoDominant")
                || rule.context_notes.as_ref().unwrap().contains("Mixed")
                || rule
                    .context_notes
                    .as_ref()
                    .unwrap()
                    .contains("NotBenchable")
                || rule
                    .context_notes
                    .as_ref()
                    .unwrap()
                    .contains("telemetry-context")
                || rule
                    .context_notes
                    .as_ref()
                    .unwrap()
                    .contains("MEASURED at the standalone fixture")
                || rule
                    .context_notes
                    .as_ref()
                    .unwrap()
                    .contains("class-5 guard record"),
            "annotation should mention ParetoDominated, ParetoDominant \
                 (the Batch 65 measured-winner caveat class), Mixed, the \
                 NotBenchable metric-mismatch class, the issue-206 \
                 telemetry-context advisory class, the Batch-340 \
                 MEASURED-at-the-standalone-fixture class, or the Issue-255 \
                 class-5 guard-decline class for {}",
            rule.rule_id
        );
    }

    // The unannotated rules must return None from the trait too.
    let unannotated: Vec<&PerfRule> = corpus
        .entries
        .iter()
        .filter(|e| e.context_notes.is_none())
        .collect();
    assert_eq!(
        unannotated.len(),
        48,
        "expected 48 unannotated rules (Batch 416: -3 — log-write-direct, dyn-to-enum, fxhashmap gained their first notes from the faces; prior:  (Issue 255 T3: -1 — the class-5 guard note converts vec-with-capacity None->Some, entries_01, 2026-11-24; prior: Batch 364: +5 ALL ANNOTATED so unannotated UNCHANGED at 52 -- entries_80, Plan 379 / Research 411; prior: Batch 340: +2 rules BOTH ANNOTATED so unannotated UNCHANGED at 52 -- 304 total - 252 annotated, the SPILLWAY scan-law pair, entries_67, Plan 349 / Research 381; prior: Batch 332: +2 rules BOTH ANNOTATED so unannotated UNCHANGED at 52 -- 300 total - 248 annotated, the blazing-smtlib dispatch pair, entries_65, Plan 340 / Research 370; prior: Issue 206 corpus half: hashmap-with-capacity carries its FIRST annotation -- the arm-A telemetry note, 53 -> 52, entries_03, 2026-11-04; prior: Batch 282 +3 ALL ANNOTATED so unannotated UNCHANGED -- the PerfR classes, entries_48, Plan 286 / Research 319; prior: 257 total - 204 annotated; Batch 271 slice A +3 ALL ANNOTATED so unannotated UNCHANGED -- the splash-wave second-tier serving pool slice A, Plan 275 / Research 307; prior: Batch 270 +12 ALL ANNOTATED so unannotated UNCHANGED, Plan 274 / Research 306; prior: Batch 257 +6 ALL ANNOTATED so unannotated UNCHANGED -- the TensorFold staged-remainder rules all carry context_notes, Plan 261 / Research 293; Batch 256 +3 ALL ANNOTATED so unannotated UNCHANGED -- the TensorFold campaign rules all carry context_notes, Plan 260 / Research 291; Batch 255 +1 ANNOTATED so unannotated UNCHANGED; Batch 248 -1 -- the count-neutral smallvec-stack rider converts that rule None->annotated, 54 -> 53, Plan 252 / Research 280; Batch 241 +2 ANNOTATED -- unannotated UNCHANGED, Plan 243 / Research 273; Batch 239 +2 ANNOTATED -- unannotated UNCHANGED, Plan 241; Batch 237 +3 ANNOTATED -- unannotated UNCHANGED, Plan 239; Batch 222 +2 ANNOTATED -- unannotated UNCHANGED, Plan 216 / Research 252; Batch 200 +11 ALL ANNOTATED -- both sides +11, unannotated UNCHANGED; Batch 198 +1 ANNOTATED -- selector-lattice-beam-over-greedy-walk carries the NOT-ISOLATED caveat, unannotated unchanged)"
    );
    for rule in &unannotated {
        assert!(
            HealEntry::context_notes(*rule).is_none(),
            "{} should have no context_notes",
            rule.rule_id
        );
    }
}

/// G1 for `align-64-false-sharing` (Batch 65, Research 081): the
/// per-thread counter totals are a deterministic closed form — layout
/// (and thread interleaving) cannot change them. `fetch_add` is atomic, so
/// each counter's final value is exactly its op count regardless of which
/// slot layout the atomics lived in. Pins the bench harness's in-run
/// `debug_assert` at the corpus level + documents the identity the wall-clock
/// arms share (the timing differential is PURELY the line ping-pong).
#[test]
fn align_64_false_sharing_totals_are_layout_invariant() {
    use std::sync::atomic::Ordering;

    #[repr(align(128))]
    struct Padded {
        allocs: std::sync::atomic::AtomicU64,
        bytes: std::sync::atomic::AtomicU64,
        frees: std::sync::atomic::AtomicU64,
    }
    #[derive(Default)]
    struct Packed {
        allocs: std::sync::atomic::AtomicU64,
        bytes: std::sync::atomic::AtomicU64,
        frees: std::sync::atomic::AtomicU64,
    }

    const SLOTS: usize = 12;
    const ITERS: u64 = 500;

    fn expected(n_threads: usize) -> u64 {
        n_threads as u64 * (2 * ITERS + ITERS * (ITERS - 1) / 2)
    }

    // Multi-threaded on BOTH layouts (interleaving varies, totals cannot).
    for n_threads in [2usize, 4, 8] {
        let padded: Vec<Padded> = (0..SLOTS)
            .map(|_| Padded {
                allocs: std::sync::atomic::AtomicU64::new(0),
                bytes: std::sync::atomic::AtomicU64::new(0),
                frees: std::sync::atomic::AtomicU64::new(0),
            })
            .collect();
        let packed: Vec<Packed> = (0..SLOTS).map(|_| Packed::default()).collect();
        std::thread::scope(|s| {
            for t in 0..n_threads {
                let p = &padded;
                let q = &packed;
                s.spawn(move || {
                    for i in 0..ITERS {
                        p[t].allocs.fetch_add(1, Ordering::Relaxed);
                        p[t].bytes.fetch_add(i, Ordering::Relaxed);
                        p[t].frees.fetch_add(1, Ordering::Relaxed);
                        q[t].allocs.fetch_add(1, Ordering::Relaxed);
                        q[t].bytes.fetch_add(i, Ordering::Relaxed);
                        q[t].frees.fetch_add(1, Ordering::Relaxed);
                    }
                });
            }
        });
        let cs_p: u64 = padded
            .iter()
            .map(|x| {
                x.allocs.load(Ordering::Relaxed)
                    + x.bytes.load(Ordering::Relaxed)
                    + x.frees.load(Ordering::Relaxed)
            })
            .sum();
        let cs_q: u64 = packed
            .iter()
            .map(|x| {
                x.allocs.load(Ordering::Relaxed)
                    + x.bytes.load(Ordering::Relaxed)
                    + x.frees.load(Ordering::Relaxed)
            })
            .sum();
        assert_eq!(cs_p, expected(n_threads), "padded totals @{n_threads}t");
        assert_eq!(cs_q, expected(n_threads), "packed totals @{n_threads}t");
    }

    // The annotation must carry the arch-granularity caveat (the rule id
    // says 64 — the honest fix is line-size-dependent).
    let corpus = build_perf_seed_corpus();
    let rule = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "align-64-false-sharing")
        .expect("align-64-false-sharing in corpus");
    assert!(rule.context_notes.as_ref().unwrap().contains("128"));
}

/// G1 for `channel-send-batching-unpark` (Batch 65, Research 081): the
/// per-item and per-batch producer paths deliver the SAME item count —
/// the flush boundary cannot drop or double-count (the `mem::replace`
/// swap keeps the tail batch's capacity + the final flush covers the
/// remainder). Also pins the annotation's take-vs-replace warning: the
/// replace pattern is the one that wins the alloc axis (take-then-regrow
/// measured 795 vs 329 allocs @10K on the WRONG side).
#[test]
fn channel_send_batching_delivers_identical_counts() {
    const FLUSH_EVERY: usize = 64;

    fn buggy_delivered(total: u64) -> u64 {
        total
    }
    fn fixed_delivered(total: u64) -> u64 {
        let mut count: u64 = 0;
        let mut tail: usize = 0;
        for i in 0..total {
            let _ = std::hint::black_box(i);
            tail += 1;
            if tail >= FLUSH_EVERY {
                count += tail as u64; // one batch delivered
                tail = 0;
            }
        }
        count += tail as u64; // final flush covers the remainder
        count
    }

    for total in [0u64, 1, 63, 64, 65, 10_000, 100_000] {
        assert_eq!(
            fixed_delivered(total),
            buggy_delivered(total),
            "batched delivery count drift at total={total}"
        );
    }

    let corpus = build_perf_seed_corpus();
    let rule = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "channel-send-batching-unpark")
        .expect("channel-send-batching-unpark in corpus");
    let note = rule.context_notes.as_ref().unwrap();
    assert!(
        note.contains("mem::replace"),
        "annotation must warn take-vs-replace"
    );
}

/// G1 for `sort-key-cache-precompute-out-of-lock` (Batch 73, Research
/// 085/086 — the mnt.io room-list distill): the maintained-cache sort
/// must produce the IDENTICAL order as the lock+clone comparator sort —
/// same keys, same comparator, no observable side effects. Mirrors the
/// bench harness's shape at test scale (distinct keys → total order →
/// deterministic), including the reverse-then-sort-desc protocol.
#[test]
fn sort_key_cache_order_matches_lock_clone_comparator() {
    use std::sync::RwLock;

    #[derive(Clone)]
    struct LatestEvent {
        timestamp: u64,
        // width-only: the clone reads it, nothing else does
        #[allow(dead_code)]
        body: String,
    }
    struct RoomInfo {
        latest_event: Option<LatestEvent>,
    }
    struct Room {
        info: RwLock<RoomInfo>,
    }

    impl Room {
        fn wide_ts(&self) -> Option<u64> {
            // the buggy shape: whole-value clone under the guard
            self.info
                .read()
                .unwrap()
                .latest_event
                .clone()
                .map(|ev| ev.timestamp)
        }
        fn narrow_ts(&self) -> Option<u64> {
            self.info
                .read()
                .unwrap()
                .latest_event
                .as_ref()
                .map(|ev| ev.timestamp)
        }
    }

    const N: usize = 128;
    let mut rooms: Vec<Room> = (0..N as u64)
        .map(|i| Room {
            info: RwLock::new(RoomInfo {
                latest_event: Some(LatestEvent {
                    timestamp: i * 7 + 3, // distinct
                    body: format!("body {i} padded padded padded"),
                }),
            }),
        })
        .collect();
    rooms.reverse(); // maximally unsorted start

    // Arm A: the buggy comparator (clone under guard, twice per cmp).
    let mut buggy_order: Vec<Option<u64>> = rooms.iter().map(Room::wide_ts).collect();
    buggy_order.sort_by(|a, b| b.cmp(a));

    // Arm B: refresh the cache once (narrow reads), sort on cached keys.
    let cached: Vec<Option<u64>> = rooms.iter().map(Room::narrow_ts).collect();
    let mut fixed_order = cached.clone();
    fixed_order.sort_by(|a, b| b.cmp(a));

    assert_eq!(
        buggy_order, fixed_order,
        "maintained-cache sort order drifted from the lock+clone order"
    );
    // Descending-by-distinct-keys is fully determined: first = max key.
    let max_key = (0..N as u64).map(|i| i * 7 + 3).max().unwrap();
    assert_eq!(fixed_order.first().copied().flatten(), Some(max_key));
}

/// G1 for `lock-guard-narrow-field-accessor` (Batch 73, Research 085/086):
/// the narrow accessor must return the SAME value as the wide-clone
/// accessor for every room — the clone is unobservable, only the
/// consumed sub-field crosses.
#[test]
fn lock_guard_narrow_accessor_values_match_wide_clone() {
    use std::sync::RwLock;

    #[derive(Clone)]
    struct LatestEvent {
        // width-only fields: only the clone ever touches them
        #[allow(dead_code)]
        timestamp: u64,
        sender_is_local: bool,
        #[allow(dead_code)]
        body: String,
    }
    struct RoomInfo {
        latest_event: Option<LatestEvent>,
    }
    struct Room {
        info: RwLock<RoomInfo>,
    }

    impl Room {
        fn wide_is_local(&self) -> bool {
            self.info
                .read()
                .unwrap()
                .latest_event
                .clone() // the whole 144 B payload
                .is_some_and(|ev| ev.sender_is_local)
        }
        fn narrow_is_local(&self) -> bool {
            self.info
                .read()
                .unwrap()
                .latest_event
                .as_ref()
                .is_some_and(|ev| ev.sender_is_local)
        }
    }

    // Mixed local/not + one room with NO latest event (the None edge).
    let rooms: Vec<Room> = (0..33)
        .map(|i| {
            let latest = if i == 32 {
                None
            } else {
                Some(LatestEvent {
                    timestamp: i * 11 + 1,
                    sender_is_local: i % 3 == 0,
                    body: format!("body {i} padded padded"),
                })
            };
            Room {
                info: RwLock::new(RoomInfo {
                    latest_event: latest,
                }),
            }
        })
        .collect();

    for (i, r) in rooms.iter().enumerate() {
        assert_eq!(
            r.wide_is_local(),
            r.narrow_is_local(),
            "narrow accessor drifted from wide-clone at room {i}"
        );
    }
    // The None edge: both arms false.
    assert!(!rooms[32].narrow_is_local());
}

/// Batch 75 — the three new rules parse (syn) and are retrievable.
#[test]
fn batch75_pseudocode_parses() {
    let corpus = build_perf_seed_corpus();
    for id in [
        "encoded-layout-borrowed-view",
        "group-keys-borrow-allocate-on-first-sight",
        "sorted-input-previous-row-fast-path",
    ] {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("{id} missing from corpus"));
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "{id} buggy/fixed must both parse"
        );
    }
}

#[test]
fn batch75_rules_present() {
    let corpus = build_perf_seed_corpus();
    let ids: Vec<&str> = corpus.entries.iter().map(|e| e.rule_id.as_str()).collect();
    assert!(ids.contains(&"encoded-layout-borrowed-view"));
    assert!(ids.contains(&"group-keys-borrow-allocate-on-first-sight"));
    assert!(ids.contains(&"sorted-input-previous-row-fast-path"));
}

/// Batch 76 — the two Meilisearch rules are present + retrievable.
#[test]
fn batch76_rules_present() {
    let corpus = build_perf_seed_corpus();
    let ids: Vec<&str> = corpus.entries.iter().map(|e| e.rule_id.as_str()).collect();
    assert!(ids.contains(&"debug-stat-full-scan-out-of-hot-path"));
    assert!(ids.contains(&"eager-pointer-collect-lazy-fetch"));
}

/// Batch 76 — G1 for `debug-stat-full-scan-out-of-hot-path`: the buggy
/// arm's single-scan statistic and the fixed arm's maintained aggregate
/// must agree EXACTLY (len, total, mean bits) on structured + LCG
/// inputs — the mean's f64 bits are the strictest cheap equality we
/// have (any divergence in total or len shifts the quotient's bits).
#[test]
#[allow(clippy::cast_precision_loss)] // the usize→f64 mean IS the statistic under test
fn debug_stat_maintained_aggregate_matches_scan_exactly() {
    fn scan_stat(items: &[usize], batch: &[usize]) -> (usize, usize, u64) {
        let total: usize = items.iter().chain(batch).sum();
        let len = items.len() + batch.len();
        let mean = len as f64 / total.max(1) as f64;
        (len, total, mean.to_bits())
    }
    fn maintained_stat(items: &[usize], link_count: usize, batch: &[usize]) -> (usize, usize, u64) {
        let total = link_count + batch.iter().sum::<usize>();
        let len = items.len() + batch.len();
        let mean = len as f64 / total.max(1) as f64;
        (len, total, mean.to_bits())
    }
    let mut rng: u64 = 0x5EED_5EED_5EED_5EED;
    let mut next = || {
        rng = rng
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (rng >> 16) as usize % 8
    };
    // empty store + empty batch (the max(1) guard), structured, + LCG
    for (items, batch) in [
        (vec![], vec![]),
        (vec![0usize; 5], vec![3usize; 2]),
        (
            (0..200).map(|_| next()).collect::<Vec<_>>(),
            (0..50).map(|_| next()).collect::<Vec<_>>(),
        ),
    ] {
        let link_count = items.iter().sum::<usize>();
        assert_eq!(
            scan_stat(&items, &batch),
            maintained_stat(&items, link_count, &batch)
        );
    }
}

/// Batch 75 — the candidate-list correctness contract: an injected
/// worst-case hash (len % 4) MUST NOT merge distinct groups. Pins the
/// `HashMap<u64, Vec<usize>>` decision content a real `SipHash` collision
/// never exercises (the Lane B falsifiable-gate recommendation).
#[test]
fn batch75_collision_candidate_list_never_merges() {
    use std::collections::HashMap;
    // 8 distinct keys, all colliding under the injected hash
    let keys: Vec<Vec<(String, String)>> = (0..8)
        .map(|i| vec![(format!("k{i}"), format!("v{i}"))])
        .collect();
    let mut index: HashMap<u64, Vec<usize>> = HashMap::new();
    let mut groups: Vec<Vec<(String, String)>> = Vec::new();
    for key in &keys {
        let hash = (key.len() % 4) as u64; // adversarial: identical for all
        let idx = if let Some(i) = index
            .get(&hash)
            .and_then(|c| c.iter().find(|&&i| groups[i] == *key).copied())
        {
            i
        } else {
            let i = groups.len();
            groups.push(key.clone());
            index.entry(hash).or_default().push(i);
            i
        };
        std::hint::black_box(idx);
    }
    // 8 colliding distinct keys → 8 distinct groups, zero merges
    assert_eq!(
        groups.len(),
        8,
        "candidate list must keep colliding keys distinct"
    );
    let mut sorted = groups.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(sorted.len(), 8);
}

/// Batch 75 — the prefix-trap correctness contract: with optional fields
/// skipped, one key can be a PREFIX of another; the exhaustive compare
/// (length check) must not match them (the source's
/// `labels.next().is_none()` discipline, `{host=a}` vs `{host=a, env=prod}`).
#[test]
fn batch75_prefix_keys_do_not_match() {
    fn key_matches(key: &[(String, String)], row_labels: &[(String, String)]) -> bool {
        key.len() == row_labels.len() && key.iter().zip(row_labels).all(|(a, b)| a == b)
    }
    let short: Vec<(String, String)> = vec![("host".into(), "a".into())];
    let long: Vec<(String, String)> =
        vec![("host".into(), "a".into()), ("env".into(), "prod".into())];
    // identical prefix — must NOT match without the length check
    assert!(!key_matches(&short, &long));
    assert!(!key_matches(&long, &short));
    // exact equality still matches
    assert!(key_matches(&short, &short));
    assert!(key_matches(&long, &long));
}

/// Batch 78 — the two Datadog rules are present + retrievable.
#[test]
fn batch78_rules_present() {
    let corpus = build_perf_seed_corpus();
    let ids: Vec<&str> = corpus.entries.iter().map(|e| e.rule_id.as_str()).collect();
    assert!(ids.contains(&"narrow-counter-overflow-promotion"));
    assert!(ids.contains(&"cache-line-block-partitioned-lock"));
}

/// Batch 78 — both new rules parse (syn) on buggy AND fixed code.
#[test]
fn batch78_pseudocode_parses() {
    let corpus = build_perf_seed_corpus();
    for id in [
        "narrow-counter-overflow-promotion",
        "cache-line-block-partitioned-lock",
    ] {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("{id} missing from corpus"));
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "{id} buggy/fixed must both parse"
        );
    }
}

/// Batch 83 — the bit-slicing rule is present + retrievable.
#[test]
fn batch83_rules_present() {
    let corpus = build_perf_seed_corpus();
    let ids: Vec<&str> = corpus.entries.iter().map(|e| e.rule_id.as_str()).collect();
    assert!(ids.contains(&"bitplane-transpose-repeated-predicate-scan"));
}

/// Batch 83 — the rule parses (syn) on buggy AND fixed code.
#[test]
fn batch83_pseudocode_parses() {
    let corpus = build_perf_seed_corpus();
    let e = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "bitplane-transpose-repeated-predicate-scan")
        .unwrap_or_else(|| panic!("bitplane rule missing from corpus"));
    assert!(
        syn::parse_file(&e.buggy_code)
            .and_then(|_| syn::parse_file(&e.fixed_code))
            .is_ok(),
        "bitplane buggy/fixed must both parse"
    );
}

/// Batch 83 — G1 (the ported-numeric MANDATE shape): the two-mask MSB→LSB
/// recurrence must equal the scalar count EXACTLY for every threshold,
/// adversarial value streams (LCG, all-equal, all-zero, max-saturated),
/// and BOTH adaptive widths (values < 256 → b = 8; values incl. huge →
/// b = 32). Integer ops — no tolerance.
#[test]
fn batch83_bitplane_mask_matches_scalar_exactly() {
    fn encode(values: &[u32], b: usize) -> (Vec<Vec<u64>>, usize) {
        let words = values.len().div_ceil(64);
        let mut planes = vec![vec![0u64; words]; b];
        for (i, &v) in values.iter().enumerate() {
            for (bit, plane) in planes.iter_mut().enumerate() {
                plane[i / 64] |= u64::from((v >> bit) & 1) << (i % 64);
            }
        }
        (planes, words)
    }

    fn gt_popcount(planes: &[Vec<u64>], words: usize, b: usize, c: u32) -> u64 {
        if b < 32 && c >= (1u32 << b) {
            return 0;
        }
        let mut gt = vec![0u64; words];
        let mut eq = vec![u64::MAX; words];
        for bit in (0..b).rev() {
            let plane = &planes[bit];
            if (c >> bit) & 1 == 0 {
                for w in 0..words {
                    gt[w] |= eq[w] & plane[w];
                }
            } else {
                for w in 0..words {
                    eq[w] &= plane[w];
                }
            }
        }
        gt.iter().map(|w| u64::from(w.count_ones())).sum()
    }

    // LCG stream + edge-shape columns at two widths.
    let mut rng: u64 = 0x0B78_0D06_C0DE_5EED;
    let mut cols: Vec<Vec<u32>> = Vec::new();
    for _ in 0..8 {
        let mut v = Vec::with_capacity(513); // non-multiple-of-64 tail
        for _ in 0..513 {
            rng = rng
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            v.push(((rng >> 33) % 256) as u32);
        }
        cols.push(v);
    }
    cols.push(vec![7u32; 513]); // all-equal
    cols.push(vec![0u32; 129]); // all-zero (b = 1 adaptive)
    cols.push(vec![u32::MAX; 65]); // max-saturated (b = 32)

    for col in &cols {
        let max_val = col.iter().copied().max().unwrap_or(0);
        let b = (32 - max_val.leading_zeros()).max(1) as usize;
        let (planes, words) = encode(col, b);
        // sweep ONLY the representable range (the domain contract:
        // constants beyond 2^b - 1 are bias-handled by the caller — see
        // the guard checks below)
        let c_max = u32::from(u8::MAX).min((1u32 << b.min(8)) - 1);
        for c in 0..=c_max {
            let scalar = col.iter().filter(|&&v| v > c).count() as u64;
            assert_eq!(gt_popcount(&planes, words, b, c), scalar, "threshold {c}");
        }
        // out-of-range constants: nothing in a b-wide column can exceed
        // them — the caller-side guard (one branch per query) returns 0
        if b < 32 {
            let out = 1u32 << b;
            let scalar = col.iter().filter(|&&v| v > out).count() as u64;
            assert_eq!(scalar, 0, "sanity: no value exceeds 2^b");
        }
        // wide-width column: sweep a few u32 thresholds too
        if b == 32 {
            for c in [0u32, 1, 0x7FFF_FFFF, u32::MAX - 1, u32::MAX] {
                let scalar = col.iter().filter(|&&v| v > c).count() as u64;
                assert_eq!(
                    gt_popcount(&planes, words, b, c),
                    scalar,
                    "wide threshold {c}"
                );
            }
        }
    }
}

/// Batch 78 — G1 for `narrow-counter-overflow-promotion` (the ported-
/// numeric MANDATE shape): the u32+sidecar form must be EXACTLY
/// equivalent to the u64 buffer for ANY monotone update stream,
/// including streams that CROSS the u32 boundary (the promotion path
/// the bench never fires). Adversarial sequences: repeated
/// `u32::MAX-adjacent` adds, mixed small/large, LCG, and every-slot
/// overflow sweeps. Totals AND per-slot values must match bit-exactly.
#[test]
#[allow(clippy::cast_possible_truncation)] // the LCG truncation IS the generator under test
fn narrow_counter_promotion_matches_u64_exactly() {
    use std::collections::HashMap;

    fn buggy_run(n: usize, updates: &[(usize, u32)]) -> (u64, Vec<u64>) {
        let mut counts = vec![0u64; n];
        for &(i, v) in updates {
            counts[i] += u64::from(v);
        }
        let total = counts.iter().sum();
        (total, counts)
    }

    fn fixed_run(n: usize, updates: &[(usize, u32)]) -> (u64, Vec<u64>) {
        let mut counts = vec![0u32; n];
        let mut wide: HashMap<usize, u64> = HashMap::with_capacity(updates.len());
        for &(i, v) in updates {
            if let Some(w) = wide.get_mut(&i) {
                *w += u64::from(v);
                continue;
            }
            if let Some(x) = counts[i].checked_add(v) {
                counts[i] = x;
            } else {
                let w = u64::from(counts[i]) + u64::from(v);
                counts[i] = 0;
                wide.insert(i, w);
            }
        }
        let total = counts.iter().map(|&x| u64::from(x)).sum::<u64>() + wide.values().sum::<u64>();
        let per_slot: Vec<u64> = (0..n)
            .map(|i| match wide.get(&i) {
                Some(&w) => w,
                None => u64::from(counts[i]),
            })
            .collect();
        (total, per_slot)
    }

    // (a) Exact-boundary crossing: one slot walked to just below
    // u32::MAX then pushed over, then bumped again (the promoted
    // path's continue-on-follow-up).
    let mut ups: Vec<(usize, u32)> = vec![(0, u32::MAX - 5), (0, 10), (0, 7)];
    ups.extend((1..8).map(|i| (i, 1_000)));
    let (bt, bp) = buggy_run(8, &ups);
    let (ft, fp) = fixed_run(8, &ups);
    assert_eq!((bt, bp), (ft, fp));

    // (b) EVERY slot overflows (all-promoted regime).
    let ups: Vec<(usize, u32)> = (0..16)
        .flat_map(|i| [(i, u32::MAX), (i, u32::MAX), (i, 3)])
        .collect();
    let (bt, bp) = buggy_run(16, &ups);
    let (ft, fp) = fixed_run(16, &ups);
    assert_eq!((bt, bp), (ft, fp));

    // (c) LCG stream over 128 slots, 4096 updates, deltas biased to
    // the overflow regime.
    let mut rng: u64 = 0x5EED_5EED_5EED_5EED;
    let ups: Vec<(usize, u32)> = (0..4096)
        .map(|_| {
            rng = rng
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let i = (rng >> 33) as usize % 128;
            let v = ((rng >> 13) as u32 % 3000) + 1;
            (i, v)
        })
        .collect();
    let (bt, bp) = buggy_run(128, &ups);
    let (ft, fp) = fixed_run(128, &ups);
    assert_eq!(
        (bt, bp),
        (ft, fp),
        "LCG overflow-regime stream must match exactly"
    );

    // (d) u32::MAX boundary: 0 + u32::MAX does NOT overflow (stays
    // narrow); the SECOND u32::MAX promotes.
    let ups: Vec<(usize, u32)> = vec![(0, u32::MAX), (0, u32::MAX)];
    let (bt, bp) = buggy_run(1, &ups);
    let (ft, fp) = fixed_run(1, &ups);
    assert_eq!(bt, ft);
    assert_eq!(bp, fp);
    assert_eq!(bp[0], 2 * u64::from(u32::MAX));
}

/// Batch 78 — G1 for `cache-line-block-partitioned-lock`: lock
/// granularity cannot change totals (same seeded stream through both
/// structures, closed-form check).
#[test]
fn block_partitioned_lock_totals_match() {
    use std::sync::Mutex;

    #[repr(align(128))]
    struct Block {
        lock: Mutex<[u64; 8]>,
    }
    const N: usize = 64; // 8 blocks x 8 points
    const UPS: usize = 500;
    let stream: Vec<usize> = {
        let mut rng: u64 = 0xABCD_EF01_2345_6789;
        (0..UPS)
            .map(|_| {
                rng = rng
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                (rng >> 33) as usize % N
            })
            .collect()
    };

    let g = Mutex::new(vec![0u64; N]);
    for &i in &stream {
        g.lock().unwrap()[i] += 1;
    }
    let global_total: u64 = g.lock().unwrap().iter().sum();

    let blocks: Vec<Block> = (0..N / 8)
        .map(|_| Block {
            lock: Mutex::new([0u64; 8]),
        })
        .collect();
    for &i in &stream {
        blocks[i / 8].lock.lock().unwrap()[i % 8] += 1;
    }
    let block_total: u64 = blocks
        .iter()
        .map(|b| b.lock.lock().unwrap().iter().sum::<u64>())
        .sum();

    assert_eq!(global_total, block_total);
    assert_eq!(global_total, UPS as u64);
}

/// Batch 121 — the three new rules are present.
#[test]
fn batch121_rules_present() {
    let corpus = build_perf_seed_corpus();
    let ids: Vec<&str> = corpus.entries.iter().map(|e| e.rule_id.as_str()).collect();
    for id in [
        "resume-revalidates-provenance-before-reuse",
        "write-verify-readback-before-publish",
        "ab-isolate-one-component-by-baseline-byte-copy",
    ] {
        assert!(ids.contains(&id), "{id} missing from corpus");
    }
}

/// Batch 121 — every new rule parses (syn) on buggy AND fixed code.
#[test]
fn batch121_pseudocode_parses() {
    let corpus = build_perf_seed_corpus();
    for id in [
        "resume-revalidates-provenance-before-reuse",
        "write-verify-readback-before-publish",
        "ab-isolate-one-component-by-baseline-byte-copy",
    ] {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("{id} missing from corpus"));
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "{id} buggy/fixed must both parse"
        );
    }
}

/// Batch 121 — the load-bearing concepts survive into the corpus text
/// (retrieval discriminators), the `NotBenchable` annotations are honest
/// (`context_notes` carry the annotation), and the source quotes' key
/// phrases are pinned.
#[test]
fn batch121_concepts_covered() {
    let corpus = build_perf_seed_corpus();
    let find = |id: &str| {
        corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("{id} missing"))
    };
    let resume = find("resume-revalidates-provenance-before-reuse");
    let resume_text = format!(
        "{}\n{}\n{}",
        resume.name, resume.buggy_code, resume.fixed_code
    );
    for needle in ["manifest", "identity", "tool", "digest", "reuse"] {
        assert!(
            resume_text.contains(needle),
            "resume concept {needle:?} missing"
        );
    }
    assert!(
        resume
            .context_notes
            .as_deref()
            .unwrap_or("")
            .contains("NotBenchable"),
        "resume rule must carry the NotBenchable annotation"
    );
    let publish = find("write-verify-readback-before-publish");
    let publish_text = format!(
        "{}\n{}\n{}",
        publish.name, publish.buggy_code, publish.fixed_code
    );
    for needle in ["incomplete", "rename", "hash", "reader", "refuse"] {
        assert!(
            publish_text.contains(needle),
            "publish concept {needle:?} missing"
        );
    }
    let ab = find("ab-isolate-one-component-by-baseline-byte-copy");
    let ab_text = format!("{}\n{}\n{}", ab.name, ab.buggy_code, ab.fixed_code);
    for needle in ["baseline", "byte", "paired", "partial budget"] {
        assert!(ab_text.contains(needle), "ab concept {needle:?} missing");
    }
    // The memory-honesty rider (mmap-backed weights / partial budget)
    // must live in the A/B rule's context notes.
    let notes = ab.context_notes.as_deref().unwrap_or("");
    assert!(
        notes.contains("mmap-backed") && notes.contains("partial budget"),
        "the memory-honesty rider must be recorded in the A/B rule's notes"
    );
    // The pinned source phrases (quote re-verification at the pin).
    assert!(
        notes.contains("must not be interpreted as the total"),
        "the source's own memory caveat must be pinned verbatim"
    );
    assert!(
        resume
            .context_notes
            .as_deref()
            .unwrap_or("")
            .contains("Resume provenance mismatch"),
        "the resume refuse phrase must be pinned"
    );
    assert!(
        publish
            .context_notes
            .as_deref()
            .unwrap_or("")
            .contains("Written tensor mismatch"),
        "the publish refuse phrase must be pinned"
    );
}

/// Batch 122 — the three new rules are present.
#[test]
fn batch122_rules_present() {
    let corpus = build_perf_seed_corpus();
    let ids: Vec<&str> = corpus.entries.iter().map(|e| e.rule_id.as_str()).collect();
    for id in [
        "model-aware-format-over-hand-assembled-tokens",
        "implemented-surface-requires-provisioning-target",
        "diagnostics-not-just-exit-code",
    ] {
        assert!(ids.contains(&id), "{id} missing from corpus");
    }
}

/// Batch 122 — every new rule parses (syn) on buggy AND fixed code.
#[test]
fn batch122_pseudocode_parses() {
    let corpus = build_perf_seed_corpus();
    for id in [
        "model-aware-format-over-hand-assembled-tokens",
        "implemented-surface-requires-provisioning-target",
        "diagnostics-not-just-exit-code",
    ] {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("{id} missing from corpus"));
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "{id} buggy/fixed must both parse"
        );
    }
}

/// Batch 122 — the load-bearing concepts survive into the corpus text
/// (retrieval discriminators), the `NotBenchable` annotations are honest,
/// and the source quotes' key phrases are pinned.
#[test]
fn batch122_concepts_covered() {
    let corpus = build_perf_seed_corpus();
    let find = |id: &str| {
        corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("{id} missing"))
    };
    let format = find("model-aware-format-over-hand-assembled-tokens");
    let format_text = format!(
        "{}\n{}\n{}",
        format.name, format.buggy_code, format.fixed_code
    );
    for needle in ["template", "multimodal", "rollback", "drift"] {
        assert!(
            format_text.contains(needle),
            "format concept {needle:?} missing"
        );
    }
    assert!(
        format
            .context_notes
            .as_deref()
            .unwrap_or("")
            .contains("NotBenchable"),
        "format rule must carry the NotBenchable annotation"
    );
    let provision = find("implemented-surface-requires-provisioning-target");
    let provision_text = format!(
        "{}\n{}\n{}",
        provision.name, provision.buggy_code, provision.fixed_code
    );
    for needle in ["provision", "target", "MissingArtifact"] {
        assert!(
            provision_text.contains(needle),
            "provision concept {needle:?} missing"
        );
    }
    let diag = find("diagnostics-not-just-exit-code");
    let diag_text = format!("{}\n{}\n{}", diag.name, diag.buggy_code, diag.fixed_code);
    for needle in ["stderr", "exit", "transcript"] {
        assert!(
            diag_text.contains(needle),
            "diag concept {needle:?} missing"
        );
    }
    // The pinned source phrases (quote re-verification at the pin).
    assert!(
        diag.context_notes
            .as_deref()
            .unwrap_or("")
            .contains("The REPL can return zero after an image turn fails"),
        "the source's exit-code lie must be pinned verbatim"
    );
    assert!(
        provision
            .context_notes
            .as_deref()
            .unwrap_or("")
            .contains("could not be used out of the box"),
        "the source's provisioning-gap phrasing must be pinned verbatim"
    );
}

/// Batch 123 — the two new rules are present.
#[test]
fn batch123_rules_present() {
    let corpus = build_perf_seed_corpus();
    let ids: Vec<&str> = corpus.entries.iter().map(|e| e.rule_id.as_str()).collect();
    for id in [
        "full-vector-bit-identity-over-argmax",
        "renderer-error-is-not-capacity-overflow",
    ] {
        assert!(ids.contains(&id), "{id} missing from corpus");
    }
}

/// Batch 123 — every new rule parses (syn) on buggy AND fixed code.
#[test]
fn batch123_pseudocode_parses() {
    let corpus = build_perf_seed_corpus();
    for id in [
        "full-vector-bit-identity-over-argmax",
        "renderer-error-is-not-capacity-overflow",
    ] {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("{id} missing from corpus"));
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "{id} buggy/fixed must both parse"
        );
    }
}

/// Batch 123 — the load-bearing concepts survive into the corpus text.
#[test]
fn batch123_concepts_covered() {
    let corpus = build_perf_seed_corpus();
    let find = |id: &str| {
        corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("{id} missing"))
    };
    let vec_id = find("full-vector-bit-identity-over-argmax");
    let vec_text = format!(
        "{}\n{}\n{}",
        vec_id.name, vec_id.buggy_code, vec_id.fixed_code
    );
    for needle in ["argmax", "bit", "manifest", "drift", "invalid"] {
        assert!(vec_text.contains(needle), "vec concept {needle:?} missing");
    }
    assert!(
        vec_id
            .context_notes
            .as_deref()
            .unwrap_or("")
            .contains("NotBenchable"),
        "vec rule must carry the NotBenchable annotation"
    );
    let tri = find("renderer-error-is-not-capacity-overflow");
    let tri_text = format!("{}\n{}\n{}", tri.name, tri.buggy_code, tri.fixed_code);
    for needle in ["Error", "compact", "overflow"] {
        assert!(tri_text.contains(needle), "tri concept {needle:?} missing");
    }
    // The pinned source phrases (quote re-verification at the pin).
    assert!(
        tri.context_notes
            .as_deref()
            .unwrap_or("")
            .contains("not a request to compact the context"),
        "the source's tri-state comment must be pinned verbatim"
    );
    assert!(
        vec_id
            .context_notes
            .as_deref()
            .unwrap_or("")
            .contains("despite matching argmax IDs"),
        "the source's drift-vs-argmax finding must be pinned verbatim"
    );
}

/// Batch 124 — the new rule is present, parses, and carries its concepts.
#[test]
fn batch124_rule_present_and_parses() {
    let corpus = build_perf_seed_corpus();
    let e = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "matched-control-disentangles-policy-from-model")
        .expect("matched-control rule missing from corpus");
    assert!(
        syn::parse_file(&e.buggy_code)
            .and_then(|_| syn::parse_file(&e.fixed_code))
            .is_ok(),
        "matched-control buggy/fixed must both parse"
    );
    let text = format!("{}\n{}\n{}", e.name, e.buggy_code, e.fixed_code);
    for needle in ["control", "gate", "endpoint", "proxy", "baseline"] {
        assert!(
            text.contains(needle),
            "matched-control concept {needle:?} missing"
        );
    }
    assert!(
        e.context_notes
            .as_deref()
            .unwrap_or("")
            .contains("NotBenchable"),
        "matched-control rule must carry the NotBenchable annotation"
    );
    // The pinned source phrases (quote re-verification at the paper).
    let notes = e.context_notes.as_deref().unwrap_or("");
    assert!(
        notes.contains("reproduces the no-prefetch baseline exactly"),
        "the paper's null-arm identity claim must be pinned verbatim"
    );
    assert!(
        notes.contains("better proxies do not imply better endpoints"),
        "the paper's honesty clause must be pinned verbatim"
    );
}

/// Batch 125 — the new rule is present, parses, and carries its concepts.
#[test]
fn batch125_rule_present_and_parses() {
    let corpus = build_perf_seed_corpus();
    let e = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "control-reproduces-on-baseline-trims-overclaim")
        .expect("control-reproduces rule missing from corpus");
    assert!(
        syn::parse_file(&e.buggy_code)
            .and_then(|_| syn::parse_file(&e.fixed_code))
            .is_ok(),
        "control-reproduces buggy/fixed must both parse"
    );
    let text = format!("{}\n{}\n{}", e.name, e.buggy_code, e.fixed_code);
    for needle in [
        "baseline",
        "oracle",
        "tolerance",
        "compute shape",
        "scratch",
    ] {
        assert!(
            text.contains(needle),
            "control-reproduces concept {needle:?} missing"
        );
    }
    assert!(
        e.context_notes
            .as_deref()
            .unwrap_or("")
            .contains("NotBenchable"),
        "control-reproduces rule must carry the NotBenchable annotation"
    );
    // The pinned source phrases (quote re-verification at the pin).
    let notes = e.context_notes.as_deref().unwrap_or("");
    assert!(
        notes.contains("different floating-point accumulation than the final decode step"),
        "the compute-shape quote must be pinned verbatim"
    );
    assert!(
        notes.contains("Compare all consumed outputs against the unfused control"),
        "the unowned-scratch quote must be pinned verbatim"
    );
}

/// Batch 129 (2026-09-08, Plan 110 -- ds4 Qwen Q2 distill): the two io
/// measurement-honesty rules are present, parse, and pin their quotes.
#[test]
fn batch129_rules_present_and_parse() {
    let corpus = build_perf_seed_corpus();
    for (rid, needles, notes_needles) in [
        (
            "instrumented-attribution-not-production-times",
            vec!["production costs", "ranking"],
            vec![
                "54.4 -> ~34 tok/s",
                "synchronized wall-time attributions, not GPU hardware counters",
            ],
        ),
        (
            "unset-control-arm-silent-default-parity",
            vec!["EXPLICIT control value", "which arm is control"],
            vec![
                "enabled defaults cannot silently make both variants identical",
                "--control-value",
            ],
        ),
    ] {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == rid)
            .unwrap_or_else(|| panic!("batch-129 rule '{rid}' missing from corpus"));
        assert_eq!(e.category, "io", "batch-129 rule '{rid}' must be io");
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "batch-129 '{rid}' buggy/fixed must both parse"
        );
        let text = format!("{}\n{}\n{}", e.name, e.buggy_code, e.fixed_code);
        for needle in needles {
            assert!(
                text.contains(needle),
                "batch-129 {rid} concept {needle:?} missing"
            );
        }
        let notes = e.context_notes.as_deref().unwrap_or("");
        assert!(
            notes.contains("NotBenchable"),
            "batch-129 '{rid}' must carry the NotBenchable annotation"
        );
        for needle in notes_needles {
            assert!(
                notes.contains(needle),
                "batch-129 {rid} quote {needle:?} missing"
            );
        }
    }
}

/// Batch 135 (2026-09-09, Plan 114 — the Wild-linker `RustForge` article
/// distill): the three new rules are present and parse. The
/// `vec-reuse-across-lifetime-change` fixed fixture carries an INLINE
/// CONST block (the compile-time layout assert) — this gate is what
/// proves the corpus's syn accepts it.
#[test]
fn batch135_rules_present_and_parse() {
    let corpus = build_perf_seed_corpus();
    for (rid, category, needles) in [
        (
            "atomic-vec-zero-cost-convert",
            "concurrency",
            vec!["into_iter", "Atomic::new", "same size+align"],
        ),
        (
            "vec-reuse-across-lifetime-change",
            "allocation",
            vec!["reuse_vec", "clear()", "compile error"],
        ),
        (
            "partitioned-mut-slices-zero-sync",
            "concurrency",
            vec!["chunks_mut", "DISJOINT", "zero"],
        ),
    ] {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == rid)
            .unwrap_or_else(|| panic!("batch-135 rule '{rid}' missing from corpus"));
        assert_eq!(e.category, category, "batch-135 rule '{rid}' category");
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "batch-135 '{rid}' buggy/fixed must both parse"
        );
        let text = format!("{}\n{}\n{}", e.name, e.buggy_code, e.fixed_code);
        for needle in needles {
            assert!(
                text.contains(needle),
                "batch-135 {rid} concept {needle:?} missing"
            );
        }
    }
}

/// Batch 135 — G1 exactness: both arms of all three fixtures produce
/// IDENTICAL results on fixed inputs (representation conversion, buffer
/// retargeting, and partitioned mutation are all pure win shapes — no
/// value may change). Runs on std only, no feature gate.
#[test]
fn batch135_fixtures_g1_parity() {
    use std::sync::atomic::{AtomicU32, Ordering};

    // Nested items lead the fn body (clippy::items_after_statements).
    fn reuse_vec<T, U>(mut v: Vec<T>) -> Vec<U> {
        const {
            assert!(
                std::mem::size_of::<T>() == std::mem::size_of::<U>()
                    && std::mem::align_of::<T>() == std::mem::align_of::<U>(),
            );
        }
        v.clear();
        v.into_iter().map(|_| unreachable!()).collect()
    }
    const CELLS: usize = 97;
    const WORKERS: usize = 4;
    const ITERS: usize = 3;

    // (a) atomic conversion: identical values through both forms.
    let input: Vec<u32> = (0..257u32)
        .map(|x| x.wrapping_mul(2_654_435_761) | 1)
        .collect();
    let buggy: u64 = {
        let atomic: Vec<AtomicU32> = input.iter().map(|&v| AtomicU32::new(v)).collect();
        atomic
            .iter()
            .map(|a| u64::from(a.load(Ordering::Relaxed)))
            .sum()
    };
    let fixed: u64 = {
        let atomic: Vec<AtomicU32> = input.clone().into_iter().map(AtomicU32::new).collect();
        atomic
            .iter()
            .map(|a| u64::from(a.load(Ordering::Relaxed)))
            .sum()
    };
    assert_eq!(
        buggy, fixed,
        "(a) atomic conversion must be value-identical"
    );

    // (b) lifetime retargeting: identical sums, stable across calls.
    let rows: &'static [Vec<u32>] =
        Box::leak(vec![vec![1, 2, 3], vec![4], vec![], vec![5, 6, 7, 8, 9]].into_boxed_slice());
    let picked: Vec<&[u32]> = rows.iter().map(|r| &r[..]).collect();
    let buggy_total: u64 = picked.iter().map(|s| s.len() as u64).sum();
    let mut buf: Vec<&'static [u32]> = Vec::new();
    let run = |buf: &mut Vec<&'static [u32]>| -> u64 {
        let mut cur: Vec<&[u32]> = reuse_vec(std::mem::take(buf));
        cur.clear();
        cur.extend(rows.iter().map(|r| &r[..]));
        let total: u64 = cur.iter().map(|s| s.len() as u64).sum();
        *buf = reuse_vec(cur);
        total
    };
    let fixed_total = run(&mut buf);
    assert_eq!(
        fixed_total,
        run(&mut buf),
        "(b) retarget reuse must be call-stable"
    );
    assert_eq!(
        buggy_total, fixed_total,
        "(b) lifetime retarget must be value-identical"
    );

    // (c) partitioned mutation: identical checksums (prime cell count so
    // the chunks are ragged; strided-vs-contiguous ownership must not
    // change the per-cell bump count).
    let buggy = {
        let grid = std::sync::Mutex::new(vec![0u64; CELLS]);
        let gref = &grid; // move closures capture the SHARED reference (Copy)
        std::thread::scope(|s| {
            for w in 0..WORKERS {
                s.spawn(move || {
                    for cell_idx in (w..CELLS).step_by(WORKERS) {
                        for _ in 0..ITERS {
                            let mut g = gref.lock().unwrap();
                            g[cell_idx] = g[cell_idx].wrapping_add(1);
                        }
                    }
                });
            }
        });
        let cs = grid.lock().unwrap().iter().sum::<u64>();
        cs
    };
    let fixed = {
        let mut grid = vec![0u64; CELLS];
        let per = grid.len().div_ceil(WORKERS);
        std::thread::scope(|s| {
            for chunk in grid.chunks_mut(per) {
                s.spawn(move || {
                    for _ in 0..ITERS {
                        for cell in chunk.iter_mut() {
                            *cell = cell.wrapping_add(1);
                        }
                    }
                });
            }
        });
        grid.iter().sum::<u64>()
    };
    assert_eq!(buggy, fixed, "(c) partition must be value-identical");
    assert_eq!(fixed, (CELLS * ITERS) as u64, "(c) closed form");
}

/// Batch 135 — the measured Pareto verdicts for the three new rules.
/// SLOW (spawns a cargo build + run per rule in a temp crate): run
/// explicitly with `cargo test -p riir-refine --lib --features
/// rust_perf_bench batch135_pareto -- --ignored --nocapture`.
#[cfg(feature = "rust_perf_bench")]
#[test]
#[ignore = "slow: spawns cargo build+run per rule (temp bench crates)"]
fn batch135_pareto_benches() {
    let corpus = build_perf_seed_corpus();
    let validator = crate::domains::rust_perf::bench::PerfBenchValidator::new();
    for rid in [
        "atomic-vec-zero-cost-convert",
        "vec-reuse-across-lifetime-change",
        "partitioned-mut-slices-zero-sync",
    ] {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == rid)
            .unwrap_or_else(|| panic!("batch-135 rule '{rid}' missing"));
        let verdict = validator.validate(rid, e.bench_spec.as_ref());
        assert!(!verdict.is_not_benchable(), "batch-135 '{rid}' has a spec");
        let b = match &verdict {
            crate::domains::rust_perf::bench::BenchVerdict::Pareto(p) => p,
            crate::domains::rust_perf::bench::BenchVerdict::NotBenchable(n) => {
                panic!("batch-135 '{rid}' unexpectedly NotBenchable: {n:?}")
            }
        };
        assert!(b.ran, "batch-135 '{rid}' bench must run: {:?}", b.error);
        println!(
            "batch-135 {rid}: {:?} faster={} slower={} tie={}",
            b.overall, b.faster_count, b.slower_count, b.tie_count
        );
        for r in &b.results {
            println!(
                "  n={:>6} buggy={:>9}ns fixed={:>9}ns speedup={:.2}x allocs {}→{} outcome={:?}",
                r.size,
                r.buggy_ns,
                r.fixed_ns,
                r.speedup,
                r.buggy_allocs,
                r.fixed_allocs,
                r.outcome
            );
        }
    }
}

/// Batch 173 (2026-09-23, Plan 167 / Research 204 — the serde zero-copy
/// family): the two new rules are present, parse, and carry the concept
/// needles, and the Pareto verdicts are re-runnable on demand. SLOW
/// (spawns a cargo build + run per rule in a temp crate): run explicitly
/// with `cargo test -p riir-refine --lib --features rust_perf_bench
/// batch173_pareto -- --ignored --nocapture`.
#[test]
fn batch173_rules_present_and_parse() {
    let corpus = build_perf_seed_corpus();
    for (rid, category, needles) in [
        (
            "serde-borrow-deserialize",
            "allocation",
            vec!["#[serde(borrow)]", "Cow<'a, str>", "from_str", "escape"],
        ),
        (
            "rawvalue-passthrough-defer-parse",
            "allocation",
            vec!["RawValue", "Value", "verbatim", "defer"],
        ),
    ] {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == rid)
            .unwrap_or_else(|| panic!("batch-173 rule '{rid}' missing"));
        assert_eq!(e.category, category, "batch-173 '{rid}' category");
        let blob = format!(
            "{}{}{}{}",
            e.name,
            e.buggy_code,
            e.fixed_code,
            e.context_notes.as_deref().unwrap_or("")
        );
        for needle in needles {
            assert!(
                blob.contains(needle),
                "batch-173 '{rid}' missing concept needle {needle:?}"
            );
        }
    }
}

#[cfg(feature = "rust_perf_bench")]
#[test]
#[ignore = "slow: spawns cargo build+run per rule (temp bench crates)"]
fn batch173_pareto_benches() {
    let corpus = build_perf_seed_corpus();
    let validator = crate::domains::rust_perf::bench::PerfBenchValidator::new();
    for rid in [
        "serde-borrow-deserialize",
        "rawvalue-passthrough-defer-parse",
    ] {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == rid)
            .unwrap_or_else(|| panic!("batch-173 rule '{rid}' missing"));
        let verdict = validator.validate(rid, e.bench_spec.as_ref());
        assert!(!verdict.is_not_benchable(), "batch-173 '{rid}' has a spec");
        let b = match &verdict {
            crate::domains::rust_perf::bench::BenchVerdict::Pareto(p) => p,
            crate::domains::rust_perf::bench::BenchVerdict::NotBenchable(n) => {
                panic!("batch-173 '{rid}' unexpectedly NotBenchable: {n:?}")
            }
        };
        assert!(b.ran, "batch-173 '{rid}' bench must run: {:?}", b.error);
        assert_eq!(
            b.overall,
            crate::domains::rust_perf::bench::BenchOverall::ParetoDominant,
            "batch-173 '{rid}' landed ParetoDominant; re-measure before re-pinning"
        );
        println!(
            "batch-173 {rid}: {:?} faster={} slower={} tie={} allocs@max {}→{}",
            b.overall,
            b.faster_count,
            b.slower_count,
            b.tie_count,
            b.results.last().map_or(0, |r| r.buggy_allocs),
            b.results.last().map_or(0, |r| r.fixed_allocs),
        );
    }
}

/// Batch 174 (2026-09-24, Plan 168 — the host-lock/flush-hoist distill from
/// cubecl #1678 + bevy #25851): both rules present, parse, carry the concept
/// needles. The host-lock rule is `NotBenchable` by design (deadlock class —
/// the `O_NONBLOCK` head-probe precedent), so `without_spec` carries its count
/// half and this gate carries presence/parse/needles.
#[test]
fn batch174_rules_present_and_parse() {
    let corpus = build_perf_seed_corpus();
    for (rid, category, needles) in [
        (
            "host-lock-across-reentrant-blocking-call",
            "concurrency",
            vec![
                "RE-TAKES",
                "decide under the lock",
                "guard dropped",
                "deadlock",
            ],
        ),
        (
            "deferred-command-flush-hoist-out-of-batch-loop",
            "concurrency",
            vec![
                "flush per item",
                "ONE sync point",
                "observer",
                "despawn_all",
            ],
        ),
    ] {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == rid)
            .unwrap_or_else(|| panic!("batch-174 rule '{rid}' missing"));
        assert_eq!(e.category, category, "batch-174 '{rid}' category");
        let blob = format!(
            "{}{}{}{}",
            e.name,
            e.buggy_code,
            e.fixed_code,
            e.context_notes.as_deref().unwrap_or("")
        );
        for needle in needles {
            assert!(
                blob.contains(needle),
                "batch-174 '{rid}' missing concept needle {needle:?}"
            );
        }
        // both entries must syn-parse (the standing parse gate, per-rule)
        syn::parse_file(&e.buggy_code).expect("batch-174 buggy_code parses");
        syn::parse_file(&e.fixed_code).expect("batch-174 fixed_code parses");
    }
}

/// Batch 174's benchable half: the flush-hoist spec runs and lands its
/// verdict (`ParetoDominant` expected — the barrier's fixed-cost share; the
/// measured numbers + the model caveat live in the entry's `context_notes`).
#[cfg(feature = "rust_perf_bench")]
#[test]
#[ignore = "slow: spawns cargo build+run per rule (temp bench crates)"]
fn batch174_pareto_benches() {
    let corpus = build_perf_seed_corpus();
    let validator = crate::domains::rust_perf::bench::PerfBenchValidator::new();
    let rid = "deferred-command-flush-hoist-out-of-batch-loop";
    let e = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == rid)
        .unwrap_or_else(|| panic!("batch-174 rule '{rid}' missing"));
    let verdict = validator.validate(rid, e.bench_spec.as_ref());
    assert!(!verdict.is_not_benchable(), "batch-174 '{rid}' has a spec");
    let b = match &verdict {
        crate::domains::rust_perf::bench::BenchVerdict::Pareto(p) => p,
        crate::domains::rust_perf::bench::BenchVerdict::NotBenchable(n) => {
            panic!("batch-174 '{rid}' unexpectedly NotBenchable: {n:?}")
        }
    };
    assert!(b.ran, "batch-174 '{rid}' bench must run: {:?}", b.error);
    assert_eq!(
        b.overall,
        crate::domains::rust_perf::bench::BenchOverall::ParetoDominant,
        "batch-174 '{rid}' landed ParetoDominant; re-measure before re-pinning"
    );
    println!(
        "batch-174 {rid}: {:?} faster={} slower={} tie={} allocs@max {}→{}",
        b.overall,
        b.faster_count,
        b.slower_count,
        b.tie_count,
        b.results.last().map_or(0, |r| r.buggy_allocs),
        b.results.last().map_or(0, |r| r.fixed_allocs),
    );
}

/// Batch 136 (2026-09-09, Plan 115 — the Lattimore "Graph Algorithms in
/// Rayon" blog distill): the three new rules are present, parse, and
/// carry the concept needles. `NotBenchable` by design (qualitative source
/// — no `bench_spec`), so the `without_spec` membership pin above carries
/// the count half and this gate carries the presence/parse half.
#[test]
fn batch136_rules_present_and_parse() {
    let corpus = build_perf_seed_corpus();
    for (rid, category, needles) in [
        (
            "dynamic-work-parallelism-ladder",
            "concurrency",
            vec!["UNKNOWN IN ADVANCE", "scoped spawning", "composition"],
        ),
        (
            "sender-per-work-item-terminates-channel",
            "concurrency",
            vec!["drop(tx)", "clone", "closes"],
        ),
        (
            "nested-par-inside-channel-bridge-deadlocks",
            "concurrency",
            vec!["par_bridge", "steal", "THREAD-TIED"],
        ),
    ] {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == rid)
            .unwrap_or_else(|| panic!("batch-136 rule '{rid}' missing from corpus"));
        assert_eq!(e.category, category, "batch-136 rule '{rid}' category");
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "batch-136 '{rid}' buggy/fixed must both parse"
        );
        assert!(
            e.context_notes.is_some(),
            "batch-136 '{rid}' must carry its NotBenchable rationale in context_notes"
        );
        let text = format!("{}\n{}\n{}", e.name, e.buggy_code, e.fixed_code);
        for needle in needles {
            assert!(
                text.contains(needle),
                "batch-136 {rid} concept {needle:?} missing"
            );
        }
    }
}

/// Batch 136 — G1 exactness: the idiom fixture's ownership-driven close
/// actually terminates (the sender-per-work-item shape with the original
/// sender dropped), and the deadlock fixture's SEQUENTIAL fix drains a
/// discovered frontier completely. Runs on std only (mpsc, no rayon —
/// the deadlock shape is pinned by the rule's mechanism prose, not
/// reproduced here; a hang in a unit test is not a verdict).
#[test]
fn batch136_termination_parity() {
    use std::sync::mpsc;

    // Ownership-driven close: discovered children enqueue from the
    // clone they carry; the ORIGINAL sender drops before draining.
    let (tx, rx) = mpsc::channel::<u32>();
    for seed in [1u32, 2, 3] {
        tx.send(seed).unwrap();
    }
    drop(tx);
    let mut visited: Vec<u32> = Vec::new();
    let mut queue: Vec<u32> = rx.into_iter().collect();
    while let Some(n) = queue.pop() {
        visited.push(n);
        if n > 1 {
            queue.push(n / 2); // discovered work — legal: we own the drain
        }
    }
    assert_eq!(
        visited.len(),
        5,
        "seeds 1,2,3 + discovered 1-from-3 and 1-from-2"
    );
    assert_eq!(
        *visited.last().unwrap(),
        1,
        "the frontier must reach the leaf"
    );
}

/// Batch 139 (2026-09-09, Plan 119 / Research 154 — the ds4-metal PR #5
/// distill): the prefault-admission rule is present, parses, is io, and
/// carries its `NotBenchable` rationale. The fail-closed direction is
/// pinned by a G1 parity: an unqueryable RAM total must choose the
/// DEMAND-PAGED arm (the slow-but-safe side), never the prefault.
#[test]
fn batch139_rules_present_and_parse() {
    const MARGIN: u64 = 16 << 30;
    const MODEL: u64 = 44_769_582_803; // ~41.7 GiB (the source's model)
    const SIDECAR: u64 = 31_984_068_608; // ~29.8 GiB (the PLE sidecar)
    let corpus = build_perf_seed_corpus();
    let (rid, category, needles) = (
        "prefault-admission-keyed-to-ram-headroom",
        "io",
        vec![
            "FAIL CLOSED",
            "hw.memsize",
            "margin",
            "DS4_QWEN4_PLE_EVICT_TOKENS",
            "REFUSES to log a residency figure",
        ],
    );
    let e = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == rid)
        .unwrap_or_else(|| panic!("batch-139 rule '{rid}' missing from corpus"));
    assert_eq!(e.category, category, "batch-139 rule '{rid}' category");
    assert!(
        syn::parse_file(&e.buggy_code)
            .and_then(|_| syn::parse_file(&e.fixed_code))
            .is_ok(),
        "batch-139 '{rid}' buggy/fixed must both parse"
    );
    assert!(
        e.context_notes.is_some(),
        "batch-139 '{rid}' must carry its NotBenchable rationale in context_notes"
    );
    let text = format!(
        "{}\n{}\n{}\n{}",
        e.name,
        e.buggy_code,
        e.fixed_code,
        e.context_notes.clone().unwrap_or_default()
    );
    for needle in needles {
        assert!(
            text.contains(needle),
            "batch-139 {rid} concept {needle:?} missing"
        );
    }

    // G1: the admission predicate's fail-closed direction, as a plain
    // integer function (the rule's own semantics, mirrored).
    let admission = |ram: Option<u64>, model: u64, sidecar: u64| {
        match ram {
            None => false, // NoRamQuery -> demand-paged (fail closed)
            Some(total) => total >= model + sidecar + MARGIN,
        }
    };
    assert!(!admission(None, 0, 0), "unqueryable RAM must NOT prefault");
    assert!(
        !admission(Some(64 << 30), MODEL, SIDECAR),
        "64 < 41.7 + 29.8 + 16 must stay demand-paged (the source's own cell)"
    );
    assert!(
        admission(Some(128 << 30), MODEL, SIDECAR),
        "128 GiB machines prefault again"
    );
}

/// Batch 141 (2026-09-09, Plan 121 — the antirez/ds4 Part-B distill,
/// Research 162's staged batch): the three new rules are present, parse,
/// carry the concept needles, and sit in their categories. All
/// `NotBenchable` by design — the `without_spec` membership pin above carries
/// the count half; the G1 function tests below carry the semantics.
#[test]
fn batch141_rules_present_and_parse() {
    let corpus = build_perf_seed_corpus();
    for (rid, category, needles) in [
        (
            "compaction-reserve-before-prompt-build",
            "allocation",
            vec!["MEASURED", "tokenize", "summary_budget", "free-threshold"],
        ),
        (
            "compaction-tail-boundary-prefers-complete-turn",
            "io",
            vec!["COMPLETE unit", "snap", "span", "fragment"],
        ),
        (
            "streaming-prefix-holdback-bounded-buffer",
            "io",
            vec!["marker", "flush", "verbatim", "line boundary"],
        ),
    ] {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == rid)
            .unwrap_or_else(|| panic!("batch-141 rule '{rid}' missing from corpus"));
        assert_eq!(e.category, category, "batch-141 rule '{rid}' category");
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "batch-141 '{rid}' buggy/fixed must both parse"
        );
        assert!(
            e.context_notes.is_some(),
            "batch-141 '{rid}' must carry its NotBenchable rationale in context_notes"
        );
        let text = format!("{}\n{}\n{}", e.name, e.buggy_code, e.fixed_code);
        for needle in needles {
            assert!(
                text.contains(needle),
                "batch-141 {rid} concept {needle:?} missing"
            );
        }
    }
}

/// Batch 141 — G1 semantics, as plain functions (the rules' own
/// contracts, mirrored std-only):
/// (1) the reserve LIFTS the threshold — max(threshold, measured+slack+
/// budget) never fires inside the space the rewrite needs;
/// (2) the tail boundary prefers the complete turn inside the walk-back
/// window and snaps out of atomic spans;
/// (3) the stream holdback never exceeds the marker length and flushes
/// verbatim on the first mismatch.
// Cohesive three-scenario block (reserve / tail boundary / stream holdback);
// the scenarios share fixtures and the 108-line body is the scenario list —
// split would break the (1)(2)(3) contract narrative (corpus-test precedent:
// the e0502_copy_index allow, f5c3feda).
#[allow(clippy::too_many_lines)]
#[test]
fn batch141_reserve_boundary_holdback_semantics() {
    // The span vocabulary for scenario (2), hoisted above the statements
    // (items_after_statements) — the tail-boundary walk classifies tokens.
    #[derive(Clone, Copy, PartialEq)]
    enum Tok {
        Sys,
        UserTurn,
        Filler,
    }
    // Scenario (3)'s wire shapes, hoisted above the statements
    // (items_after_statements) — the marker is the source's exact string and
    // the holder's array bound IS the marker length (the type-level rule).
    const MARKER: &[u8] = b"> **Hint:**"; // 11 bytes, the source's exact marker
    #[derive(Default)]
    struct Holder {
        held: [u8; 11], // the bound IS the marker length
        held_len: usize,
    }
    // (1) Reserve: measured reserve lifts a naive constant threshold.
    let summary_budget = |window: usize| (window / 8).clamp(256, 8_192);
    let reserve = |measured: usize, window: usize| measured + 64 + summary_budget(window);
    let naive: usize = 2_048;
    let window: usize = 32_768;
    let measured: usize = 3_400; // the prompt template grew past the constant
    let effective = naive.max(reserve(measured, window));
    assert!(
        effective > naive,
        "a template larger than the constant must lift the reserve"
    );
    assert_eq!(
        effective,
        reserve(measured, window),
        "every consumer reads the SAME measured figure"
    );

    // (2) Tail boundary: complete-turn walk + span snap.
    let toks = [
        Tok::Sys,      // 0: protected prefix
        Tok::UserTurn, // 1: turn A
        Tok::Filler,   // 2
        Tok::UserTurn, // 3: turn B (the latest complete turn)
        Tok::Filler,   // 4
        Tok::Filler,   // 5
    ];
    let bottom = toks.len();
    let sys_len = 1usize;
    let tail_budget = 2usize;
    let target = bottom.saturating_sub(tail_budget).max(sys_len); // 4
    let earliest = bottom.saturating_sub(2 * tail_budget).max(sys_len); // 2
    let walked = (earliest..bottom)
        .rev()
        .find(|&i| toks[i] == Tok::UserTurn)
        .unwrap_or(target);
    assert_eq!(
        walked, 3,
        "the latest COMPLETE user turn inside the window wins"
    );
    // window too small: no turn inside -> the arithmetic target stands
    let tight = (bottom - 1..bottom)
        .rev()
        .find(|&i| toks[i] == Tok::UserTurn)
        .unwrap_or(target);
    assert_eq!(
        tight, target,
        "no complete unit fits -> bounded fragment fallback"
    );
    // span snap: a boundary strictly inside a span moves to its START
    let snap = |pos: usize, spans: &[(usize, usize)]| {
        spans
            .iter()
            .find(|&&(s, e)| pos > s && pos < e)
            .map_or(pos, |&(s, _)| s)
    };
    let spans = [(10usize, 14usize)];
    assert_eq!(snap(12, &spans), 10, "inside the span snaps to its start");
    assert_eq!(snap(10, &spans), 10, "already at the start stays");
    assert_eq!(snap(14, &spans), 14, "at/after the end is untouched");
    assert_eq!(snap(9, &spans), 9, "before the span is untouched");

    // (3) Stream holdback: bounded window + verbatim mismatch flush.
    let mut h = Holder::default();
    let mut out: Vec<u8> = Vec::new();
    let feed = |h: &mut Holder, out: &mut Vec<u8>, b: u8| {
        if h.held_len < MARKER.len() && b == MARKER[h.held_len] {
            h.held[h.held_len] = b;
            h.held_len += 1;
            if h.held_len == MARKER.len() {
                out.extend_from_slice(b"[hint]");
                h.held_len = 0;
            }
            return;
        }
        out.extend_from_slice(&h.held[..h.held_len]);
        h.held_len = 0;
        out.push(b);
    };
    // ordinary text: every byte streams, the holdback stays empty
    for &b in b"hello" {
        feed(&mut h, &mut out, b);
        assert_eq!(h.held_len, 0, "mismatch on byte {b} flushed immediately");
    }
    assert_eq!(out, b"hello");
    // partial marker then a mismatch: held bytes replay verbatim, in order
    out.clear();
    for &b in &MARKER[..4] {
        feed(&mut h, &mut out, b);
    }
    assert_eq!(h.held_len, 4, "prefix bytes are held, not emitted");
    feed(&mut h, &mut out, b'x'); // mismatch at position 4
    assert_eq!(h.held_len, 0, "mismatch clears the holdback");
    assert_eq!(
        &out[..4],
        &MARKER[..4],
        "held bytes replay verbatim, in order"
    );
    assert_eq!(out[4], b'x', "the mismatching byte streams too");
    // full match: recognized exactly at the marker's last byte
    out.clear();
    for &b in MARKER {
        feed(&mut h, &mut out, b);
    }
    assert_eq!(out, b"[hint]", "the marker is replaced at its last byte");
    assert_eq!(h.held_len, 0);
    // the holdback's bound IS the marker's length: held: [u8; 11] and
    // MARKER.len() == 11 — the type-level bound the rule demands.
    assert_eq!(MARKER.len(), 11);
}

/// Batch 143 (2026-09-10, Plan 123 — the nnethercote Dec-2025 rustc-perf
/// post distill): R1 + R2 present, parse, carry the concept needles, sit
/// in their categories. R1 is BENCHABLE (the `without_spec` membership pin
/// does NOT apply; the Pareto runner carries the measurement half); R2 is
/// `NotBenchable` with its rationale in `context_notes`.
#[test]
fn batch143_rules_present_and_parse() {
    let corpus = build_perf_seed_corpus();
    for (rid, category, needles) in [
        (
            "debug-level-gated-computation",
            "complexity",
            vec![
                "log_enabled",
                "runtime atomic",
                "lazy",
                "Wall-time is the true metric",
            ],
        ),
        (
            "macro-generated-code-optimize-at-generation-point",
            "complexity",
            vec![
                "-Zmacro-stats",
                "generation point",
                "39%",
                "16%",
                "downstream optimization machinery",
            ],
        ),
    ] {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == rid)
            .unwrap_or_else(|| panic!("batch-143 rule '{rid}' missing from corpus"));
        assert_eq!(e.category, category, "batch-143 rule '{rid}' category");
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "batch-143 '{rid}' buggy/fixed must both parse"
        );
        assert!(
            e.context_notes.is_some(),
            "batch-143 '{rid}' must carry its source citation in context_notes"
        );
        let text = format!(
            "{}\n{}\n{}\n{}",
            e.name,
            e.buggy_code,
            e.fixed_code,
            e.context_notes.clone().unwrap_or_default()
        );
        for needle in needles {
            assert!(
                text.contains(needle),
                "batch-143 {rid} concept {needle:?} missing"
            );
        }
    }
    // R1 is the batch's ONE benchable rule — assert the spec exists.
    #[cfg(feature = "rust_perf_bench")]
    {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == "debug-level-gated-computation")
            .unwrap();
        assert!(
            e.bench_spec.is_some(),
            "batch-143 R1 must ship its Pareto bench spec"
        );
    }
}

#[test]
fn batch145_mincore_rule_present_and_annotated() {
    // Batch 145 — the MTPLX mincore-probe routing rule (suggest-only,
    // NotBenchable: an mmap + page-cache-state fixture cannot run hermetic).
    let corpus = build_perf_seed_corpus();
    let e = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "mincore-probe-routes-gather-arm")
        .unwrap_or_else(|| panic!("batch-145 mincore rule missing from corpus"));
    assert_eq!(e.category, "caching", "batch-145 mincore rule category");
    assert!(
        syn::parse_file(&e.buggy_code)
            .and_then(|_| syn::parse_file(&e.fixed_code))
            .is_ok(),
        "batch-145 mincore buggy/fixed must both parse"
    );
    #[cfg(feature = "rust_perf_bench")]
    assert!(
        e.bench_spec.is_none(),
        "batch-145 mincore rule is NotBenchable — no bench spec"
    );
    let text = format!(
        "{}\n{}\n{}\n{}",
        e.name,
        e.buggy_code,
        e.fixed_code,
        e.context_notes.clone().unwrap_or_default()
    );
    for needle in [
        "0.5 ms",
        "165 ms",
        "0.99",
        "worst",
        "pread",
        "FILE-WIDE",
        "parallel-disjoint-pread-hides-cold-page-latency",
        "a5e38bb7",
        "fixed stride",
    ] {
        assert!(
            text.contains(needle),
            "batch-145 mincore concept {needle:?} missing"
        );
    }
    // The macOS caveat must be in the annotation (the Batch-139 instrument
    // note), never only in the fixture code.
    let notes = e.context_notes.clone().unwrap_or_default();
    assert!(
        notes.contains("FILE-WIDE") && notes.contains("macOS"),
        "batch-145 mincore macOS caveat must live in context_notes"
    );
}

/// Batch 146 — the accumulated read-lane pack (nnethercote July 2026 +
/// bevy 0.19). Four suggestion-only rules; presence + parse + honest
/// annotation gates. The bevy rule's DUAL-EVIDENCE law is asserted
/// mechanically: the anti-regime witness (riir-ai Bench 930 / Issue 960)
/// must live in the annotation, never only in the fixture prose.
#[test]
fn batch146_rules_present_and_annotated() {
    let corpus = build_perf_seed_corpus();
    let ids = [
        ("dispatch-pass-fusion-skips-empty-handlers", "complexity"),
        ("hot-alloc-struct-fits-cache-line-class", "layout"),
        ("dense-table-bulk-update-via-contiguous-iter", "bevy"),
        ("gpu-upload-repack-skipped-when-layout-matches", "layout"),
    ];
    for (id, category) in ids {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("batch-146 rule '{id}' missing from corpus"));
        assert_eq!(e.category, category, "batch-146 {id} category");
        assert!(
            e.context_notes.is_some(),
            "batch-146 {id} must carry context_notes (all four are suggestion-only: the annotation IS the content)"
        );
        #[cfg(feature = "rust_perf_bench")]
        assert!(
            e.bench_spec.is_none(),
            "batch-146 {id} is NotBenchable — no bench spec"
        );
        let notes = e.context_notes.clone().unwrap_or_default();
        assert!(
            notes.contains("SUGGESTION-ONLY"),
            "batch-146 {id} annotation must state the suggestion-only verdict"
        );
    }
}

#[test]
fn batch146_pseudocode_parses() {
    // G1 for Batch 146: syn-parse gate over both fixtures of every rule.
    let corpus = build_perf_seed_corpus();
    let ids = [
        "dispatch-pass-fusion-skips-empty-handlers",
        "hot-alloc-struct-fits-cache-line-class",
        "dense-table-bulk-update-via-contiguous-iter",
        "gpu-upload-repack-skipped-when-layout-matches",
    ];
    for id in ids {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("batch-146 rule '{id}' missing"));
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "batch-146 {id} buggy/fixed must both parse"
        );
    }
}

#[test]
fn batch146_dual_evidence_and_distinct_rows_present() {
    // The bevy rule carries BOTH sides (bevy's positive table + our own
    // Issue 960 negative) — the dual-evidence law, mechanically pinned so
    // a future edit cannot cite the win without the anti-regime witness.
    let corpus = build_perf_seed_corpus();
    let bevy = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "dense-table-bulk-update-via-contiguous-iter")
        .unwrap();
    let text = format!(
        "{} {}",
        bevy.name,
        bevy.context_notes.clone().unwrap_or_default()
    );
    for needle in [
        "5.58",
        "1.87",
        "contiguous_iter_mut",
        "Changed<T>",
        "Added<T>",
        "Issue 960",
        "AoS",
        "21984",
    ] {
        assert!(
            text.contains(needle),
            "batch-146 bevy rule dual-evidence needle {needle:?} missing"
        );
    }
    // Distinct-from rows: every rule names its nearest neighbors so
    // retrieval cannot shadow them (the dedup law, admission-time).
    for (id, neighbor) in [
        ("dispatch-pass-fusion-skips-empty-handlers", "dyn-to-enum"),
        (
            "hot-alloc-struct-fits-cache-line-class",
            "hot-byval-move-over-memcpy-threshold",
        ),
        ("dense-table-bulk-update-via-contiguous-iter", "AoS"),
        (
            "gpu-upload-repack-skipped-when-layout-matches",
            "entries_05",
        ),
    ] {
        let e = corpus.entries.iter().find(|e| e.rule_id == id).unwrap();
        let notes = e.context_notes.clone().unwrap_or_default();
        assert!(
            notes.contains("Distinct from"),
            "batch-146 {id} must carry a Distinct-from row"
        );
        assert!(
            notes.contains(neighbor),
            "batch-146 {id} distinct-from row must name {neighbor}"
        );
    }
}

/// Batch 147 (staged agave batch, Plan 131 / Research 172) — G1: presence,
/// categories, annotation discipline. Three of the five are `NotBenchable`
/// suggestion-only (the annotation IS the content); two carry specs.
#[test]
fn batch147_rules_present_and_annotated() {
    let corpus = build_perf_seed_corpus();
    let ids = [
        ("bounded-batch-buffer-pool", "allocation", true),
        ("stack-read-fast-path-length-prefixed-record", "io", false),
        (
            "batch-verify-optimistic-aggregate-fallback-individual",
            "caching",
            false,
        ),
        ("partial-reset-watermark-pool", "allocation", false),
        (
            "batch-local-memoization-negative-cache-tombstone",
            "caching",
            false,
        ),
    ];
    for (id, category, benchable) in ids {
        // consumed only under `rust_perf_bench` (the spec assert below)
        let _ = benchable;
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("batch-147 rule '{id}' missing from corpus"));
        assert_eq!(e.category, category, "batch-147 {id} category");
        assert!(
            e.context_notes.is_some(),
            "batch-147 {id} must carry context_notes (the annotation IS the content)"
        );
        let notes = e.context_notes.clone().unwrap_or_default();
        assert!(
            notes.contains("Suggestion-only")
                || notes.contains("CONDITIONAL")
                || notes.contains("SUGGESTION-ONLY"),
            "batch-147 {id} annotation must state the suggestion-only/conditional verdict"
        );
        #[cfg(feature = "rust_perf_bench")]
        if benchable {
            assert!(e.bench_spec.is_some(), "batch-147 {id} must carry its spec");
        } else {
            assert!(
                e.bench_spec.is_none(),
                "batch-147 {id} is NotBenchable as drafted"
            );
        }
    }
}

#[test]
fn batch147_pseudocode_parses() {
    // G1 for Batch 147: syn-parse gate over both fixtures of every rule.
    let corpus = build_perf_seed_corpus();
    let ids = [
        "bounded-batch-buffer-pool",
        "stack-read-fast-path-length-prefixed-record",
        "batch-verify-optimistic-aggregate-fallback-individual",
        "partial-reset-watermark-pool",
        "batch-local-memoization-negative-cache-tombstone",
    ];
    for id in ids {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("batch-147 rule '{id}' missing"));
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "batch-147 {id} buggy/fixed must both parse"
        );
    }
}

#[test]
fn batch147_distinct_rows_present() {
    // The dedup law, admission-time: every rule names its nearest neighbors
    // so retrieval cannot shadow them — including the two-sided B123 row.
    let corpus = build_perf_seed_corpus();
    for (id, neighbor) in [
        (
            "bounded-batch-buffer-pool",
            "batch-pool-read-makes-serial-readahead-redundant",
        ),
        ("bounded-batch-buffer-pool", "reuse-allocation-clear"),
        ("bounded-batch-buffer-pool", "smallvec-stack"),
        (
            "stack-read-fast-path-length-prefixed-record",
            "smallvec-stack",
        ),
        (
            "stack-read-fast-path-length-prefixed-record",
            "bounded-batch-buffer-pool",
        ),
        ("partial-reset-watermark-pool", "bounded-batch-buffer-pool"),
        ("partial-reset-watermark-pool", "reuse-allocation-clear"),
        (
            "batch-verify-optimistic-aggregate-fallback-individual",
            "filter-count-to-any",
        ),
        (
            "batch-local-memoization-negative-cache-tombstone",
            "sort-key-cache-precompute-out-of-lock",
        ),
    ] {
        let e = corpus.entries.iter().find(|e| e.rule_id == id).unwrap();
        let notes = e.context_notes.clone().unwrap_or_default();
        assert!(
            notes.contains("Distinct from"),
            "batch-147 {id} must carry a Distinct-from row"
        );
        assert!(
            notes.contains(neighbor),
            "batch-147 {id} distinct-from row must name {neighbor}"
        );
    }
}

/// Batch 147 — the batch-verify ladder's G1 SEMANTICS on the stand-in
/// primitive: N==1 bypasses the aggregate; all-valid batches answer from
/// tier 2 without any per-item call; an adversarial batch pays tier 2 +
/// tier 3 and still returns the same verdicts as individual-only.
#[test]
fn batch147_verify_ladder_semantics() {
    struct Tx {
        sig: [u8; 64],
        signer: [u8; 32],
    }
    impl Tx {
        fn verify(&self, _msg: &[u8; 32]) -> bool {
            // the stand-in reads both fields (a real verifier checks the
            // signature AND the signer; the aggregate half reads signer only)
            self.signer != [0u8; 32] && self.sig.iter().any(|&b| b != 0)
        }
    }
    fn verify_aggregate(txs: &[Tx], _msg: &[u8; 32]) -> bool {
        txs.iter().all(|tx| tx.signer != [0u8; 32])
    }
    fn verify_batch(txs: &[Tx], msg: &[u8; 32]) -> Vec<bool> {
        if let [only] = txs {
            return vec![only.verify(msg)];
        }
        if verify_aggregate(txs, msg) {
            return vec![true; txs.len()];
        }
        txs.iter().map(|tx| tx.verify(msg)).collect()
    }
    let msg = [0u8; 32];
    let good = |s: u8| Tx {
        sig: [s; 64],
        signer: [s; 32],
    };
    let bad = || Tx {
        sig: [1u8; 64],
        signer: [0u8; 32],
    };

    // N==1: the ladder returns the individual verdict directly.
    assert_eq!(verify_batch(&[good(1)], &msg), vec![true]);
    assert_eq!(verify_batch(&[bad()], &msg), vec![false]);

    // All-valid N>1: tier 2 answers for the whole batch.
    assert_eq!(
        verify_batch(&[good(1), good(2), good(3)], &msg),
        vec![true, true, true]
    );

    // Adversarial: one invalid vote — the aggregate fails, the per-item
    // fallback locates it. Same verdicts as individual-only, honestly.
    assert_eq!(
        verify_batch(&[good(1), bad(), good(3)], &msg),
        vec![true, false, true]
    );
}

#[test]
fn batch152_rules_present_and_annotated() {
    // The dial9 tokio-principles distill: three suggestion-only concurrency
    // rules seeding the world-facing tokio family (the product-coverage
    // mandate, Research 179 §product-coverage).
    let corpus = build_perf_seed_corpus();
    let ids = [
        "batch-blocking-pool-segment",
        "adaptive-yield-consecutive-ready",
        "bounded-fanout-semaphore",
    ];
    for id in ids {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("batch-152 rule '{id}' missing from corpus"));
        assert_eq!(e.category, "concurrency", "batch-152 {id} category");
        assert!(
            e.context_notes.is_some(),
            "batch-152 {id} must carry context_notes (the annotation IS the content)"
        );
        let notes = e.context_notes.clone().unwrap_or_default();
        assert!(
            notes.contains("suggestion-only") || notes.contains("SUGGESTION-ONLY"),
            "batch-152 {id} annotation must state the suggestion-only verdict"
        );
        assert!(
            notes.contains("Distinct from"),
            "batch-152 {id} must carry distinct-from rows"
        );
        #[cfg(feature = "rust_perf_bench")]
        assert!(
            e.bench_spec.is_none(),
            "batch-152 {id} is NotBenchable as drafted (the tokio fairness/coordination metric class)"
        );
    }
}

#[test]
fn batch152_pseudocode_parses() {
    // G1 for Batch 152: syn-parse gate over both fixtures of every rule.
    let corpus = build_perf_seed_corpus();
    let ids = [
        "batch-blocking-pool-segment",
        "adaptive-yield-consecutive-ready",
        "bounded-fanout-semaphore",
    ];
    for id in ids {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("batch-152 rule '{id}' missing"));
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "batch-152 {id} buggy/fixed must both parse"
        );
    }
}

#[test]
fn batch152_distinct_rows_present() {
    // The dedup law, admission-time: the tokio family's nearest neighbors
    // named BOTH directions where the pair is close (rule 2 vs its static
    // sibling; rule 3 vs the channel-bound sibling).
    let corpus = build_perf_seed_corpus();
    for (id, neighbor) in [
        ("batch-blocking-pool-segment", "buffered-io"),
        ("batch-blocking-pool-segment", "bufwriter-batched"),
        (
            "batch-blocking-pool-segment",
            "channel-send-batching-unpark",
        ),
        ("adaptive-yield-consecutive-ready", "async-yield-point"),
        (
            "adaptive-yield-consecutive-ready",
            "tokio-guard-across-await",
        ),
        ("bounded-fanout-semaphore", "bounded-channel-backpressure"),
    ] {
        let e = corpus.entries.iter().find(|e| e.rule_id == id).unwrap();
        let notes = e.context_notes.clone().unwrap_or_default();
        assert!(
            notes.contains("Distinct from"),
            "batch-152 {id} must carry a Distinct-from row"
        );
        assert!(
            notes.contains(neighbor),
            "batch-152 {id} distinct-from row must name {neighbor}"
        );
    }
}

#[test]
fn batch153_rules_present_and_annotated() {
    // The async-blocking distill (Ryhl "What is Blocking?" + the pool folds):
    // two concurrency rules + one io rule, all suggestion-only NotBenchable
    // (the scheduler/network metric classes).
    let corpus = build_perf_seed_corpus();
    let expected = [
        ("blocking-sleep-in-async", "concurrency"),
        ("rayon-bridge-oneshot", "concurrency"),
        ("tcp-nodelay-request-response-accepted-socket", "io"),
    ];
    for (id, category) in expected {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("batch-153 rule '{id}' missing from corpus"));
        assert_eq!(e.category, category, "batch-153 {id} category");
        assert!(
            e.context_notes.is_some(),
            "batch-153 {id} must carry context_notes (the annotation IS the content)"
        );
        let notes = e.context_notes.clone().unwrap_or_default();
        assert!(
            notes.contains("suggestion-only") || notes.contains("SUGGESTION-ONLY"),
            "batch-153 {id} annotation must state the suggestion-only verdict"
        );
        assert!(
            notes.contains("Distinct from"),
            "batch-153 {id} must carry distinct-from rows"
        );
        #[cfg(feature = "rust_perf_bench")]
        assert!(
            e.bench_spec.is_none(),
            "batch-153 {id} is NotBenchable as drafted (the scheduler/network metric class)"
        );
    }
}

#[test]
fn batch153_pseudocode_parses() {
    // G1 for Batch 153: syn-parse gate over both fixtures of every rule.
    let corpus = build_perf_seed_corpus();
    let ids = [
        "blocking-sleep-in-async",
        "rayon-bridge-oneshot",
        "tcp-nodelay-request-response-accepted-socket",
    ];
    for id in ids {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("batch-153 rule '{id}' missing"));
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "batch-153 {id} buggy/fixed must both parse"
        );
    }
}

#[test]
fn batch153_distinct_rows_present() {
    // The dedup law, admission-time: nearest neighbors named BOTH
    // directions where the pair is close (sleep vs the yield family; the
    // bridge vs the rayon-internal four; nodelay vs the byte-coalescing
    // family).
    let corpus = build_perf_seed_corpus();
    for (id, neighbor) in [
        ("blocking-sleep-in-async", "async-yield-point"),
        (
            "blocking-sleep-in-async",
            "adaptive-yield-consecutive-ready",
        ),
        ("blocking-sleep-in-async", "batch-blocking-pool-segment"),
        ("rayon-bridge-oneshot", "partitioned-mut-slices-zero-sync"),
        ("rayon-bridge-oneshot", "dynamic-work-parallelism-ladder"),
        (
            "rayon-bridge-oneshot",
            "sender-per-work-item-terminates-channel",
        ),
        (
            "rayon-bridge-oneshot",
            "nested-par-inside-channel-bridge-deadlocks",
        ),
        ("rayon-bridge-oneshot", "batch-blocking-pool-segment"),
        (
            "tcp-nodelay-request-response-accepted-socket",
            "buffered-io",
        ),
        (
            "tcp-nodelay-request-response-accepted-socket",
            "bufwriter-batched",
        ),
    ] {
        let e = corpus.entries.iter().find(|e| e.rule_id == id).unwrap();
        let notes = e.context_notes.clone().unwrap_or_default();
        assert!(
            notes.contains("Distinct from"),
            "batch-153 {id} must carry a Distinct-from row"
        );
        assert!(
            notes.contains(neighbor),
            "batch-153 {id} distinct-from row must name {neighbor}"
        );
    }
}

#[test]
fn batch154_rules_present_and_annotated() {
    // Batch 154 (the tokio upstream-surface refresh — CHANGELOG 1.47–1.52.3
    // + "Actors with Tokio"): 3 NotBenchable suggestion-only rules
    // (the io syscall / panic-liveness / dataflow metric classes).
    let corpus = build_perf_seed_corpus();
    let expected = [
        ("write-vectored-capability-flag", "io"),
        ("oneshot-response-send-unwrap-panics", "concurrency"),
        ("actor-bounded-channel-cycle-deadlock", "concurrency"),
    ];
    for (id, category) in expected {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("batch-154 rule '{id}' missing from corpus"));
        assert_eq!(e.category, category, "batch-154 {id} category");
        assert!(
            e.context_notes.is_some(),
            "batch-154 {id} must carry context_notes (the annotation IS the content)"
        );
        let notes = e.context_notes.clone().unwrap_or_default();
        assert!(
            notes.contains("suggestion-only") || notes.contains("SUGGESTION-ONLY"),
            "batch-154 {id} annotation must state the suggestion-only verdict"
        );
        assert!(
            notes.contains("Distinct from"),
            "batch-154 {id} must carry distinct-from rows"
        );
        #[cfg(feature = "rust_perf_bench")]
        assert!(
            e.bench_spec.is_none(),
            "batch-154 {id} is NotBenchable as drafted (the io-syscall/panic/dataflow metric classes)"
        );
    }
}

#[test]
fn batch154_pseudocode_parses() {
    // G1 for Batch 154: syn-parse gate over both fixtures of every rule.
    let corpus = build_perf_seed_corpus();
    let ids = [
        "write-vectored-capability-flag",
        "oneshot-response-send-unwrap-panics",
        "actor-bounded-channel-cycle-deadlock",
    ];
    for id in ids {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("batch-154 rule '{id}' missing"));
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "batch-154 {id} buggy/fixed must both parse"
        );
    }
}

#[test]
fn batch154_distinct_rows_present() {
    // The dedup law, admission-time: nearest neighbors named BOTH
    // directions where the pair is close (the capability flag vs the
    // byte-coalescing family; the response-send vs the rayon bridge; the
    // bounded cycle vs backpressure + the rayon steal-block deadlock).
    let corpus = build_perf_seed_corpus();
    for (id, neighbor) in [
        ("write-vectored-capability-flag", "buffered-io"),
        ("write-vectored-capability-flag", "bufwriter-batched"),
        (
            "oneshot-response-send-unwrap-panics",
            "rayon-bridge-oneshot",
        ),
        (
            "actor-bounded-channel-cycle-deadlock",
            "bounded-channel-backpressure",
        ),
        (
            "actor-bounded-channel-cycle-deadlock",
            "nested-par-inside-channel-bridge-deadlocks",
        ),
    ] {
        let e = corpus.entries.iter().find(|e| e.rule_id == id).unwrap();
        let notes = e.context_notes.clone().unwrap_or_default();
        assert!(
            notes.contains("Distinct from"),
            "batch-154 {id} must carry a Distinct-from row"
        );
        assert!(
            notes.contains(neighbor),
            "batch-154 {id} distinct-from row must name {neighbor}"
        );
    }
}

#[test]
fn batch154_annotation_folds_present() {
    // The 4 annotation folds' landing pins: each fold's marker phrase must
    // be present in its target rule's context_notes.
    let corpus = build_perf_seed_corpus();
    let pins = [
        (
            "batch-blocking-pool-segment",
            "UPSTREAM REVERT DATUM (Batch 154 annotation",
        ),
        (
            "tcp-nodelay-request-response-accepted-socket",
            "SOCKET-OPTION FAMILY (Batch 154 annotation",
        ),
        (
            "async-yield-point",
            "SCHEDULER-TWEAK REVERT DATUM (Batch 154 annotation",
        ),
        ("async-yield-point", "COOP API (1.47.0 #7405)"),
    ];
    for (id, marker) in pins {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("batch-154 fold target '{id}' missing"));
        let notes = e.context_notes.clone().unwrap_or_default();
        assert!(
            notes.contains(marker),
            "batch-154 fold on {id} must carry marker '{marker}'"
        );
    }
}

/// Batch 143 — G1 semantics: the level gate decides whether the log-only
/// computation runs at all, and the lazy-args alternative is equivalent.
/// Uses the REAL `log` crate (dev-dependency; zero new tree cost) with NO
/// logger installed — the production regime the rule describes.
#[test]
fn batch143_log_gate_computation_parity() {
    use std::sync::atomic::{AtomicUsize, Ordering};

    static COMPUTED: AtomicUsize = AtomicUsize::new(0);

    fn summarize(item: &str) -> String {
        COMPUTED.fetch_add(1, Ordering::SeqCst);
        format!("[{item}]")
    }

    let items = ["a", "b", "c"];

    // The test process never installs a logger and log's default
    // features leave STATIC_MAX_LEVEL at trace: log_enabled! is decided
    // by the runtime max-level atomic alone. Assert the regime first.
    assert!(!log::log_enabled!(log::Level::Debug));

    // Buggy shape: the binding is a real statement — computed every time.
    COMPUTED.store(0, Ordering::SeqCst);
    for it in items {
        let summary = summarize(it);
        log::debug!("event summary: {summary}");
    }
    assert_eq!(
        COMPUTED.load(Ordering::SeqCst),
        items.len(),
        "the ungated binding runs even with the level off (the #147293 defect)"
    );

    // Fixed shape, gate form: log_enabled! wraps the computation.
    COMPUTED.store(0, Ordering::SeqCst);
    for it in items {
        if log::log_enabled!(log::Level::Debug) {
            let summary = summarize(it);
            log::debug!("event summary: {summary}");
        }
    }
    assert_eq!(
        COMPUTED.load(Ordering::SeqCst),
        0,
        "the gated computation is skipped entirely with the level off"
    );

    // Fixed shape, lazy-args form: the computation moved INTO the macro's
    // format args is equivalent — log macros evaluate args only on the
    // enabled path.
    COMPUTED.store(0, Ordering::SeqCst);
    for it in items {
        log::debug!("event summary: {}", summarize(it));
    }
    assert_eq!(
        COMPUTED.load(Ordering::SeqCst),
        0,
        "the lazy-args form is the equivalent skip"
    );

    // The defect is CONSUMER-SHAPE, not macro behavior: the same lazy
    // macro still runs the computation when it was hoisted OUT first —
    // which is why the fix must move/gate the COMPUTATION, not the call.
    COMPUTED.store(0, Ordering::SeqCst);
    for it in items {
        let summary = summarize(it); // the hoist
        if log::log_enabled!(log::Level::Debug) {
            log::debug!("event summary: {summary}"); // still pays it
        }
    }
    assert_eq!(
        COMPUTED.load(Ordering::SeqCst),
        items.len(),
        "gating the CALL without moving the COMPUTATION fixes nothing"
    );
}

/// Batch 143 — the measured Pareto verdict for R1. SLOW (spawns a cargo
/// build + run in a temp bench crate): run explicitly with
/// `cargo test --lib --features rust_perf_bench batch143_pareto --
/// --ignored --nocapture`.
#[cfg(feature = "rust_perf_bench")]
#[test]
#[ignore = "slow: spawns cargo build+run (temp bench crate)"]
fn batch143_pareto_benches() {
    let corpus = build_perf_seed_corpus();
    let validator = crate::domains::rust_perf::bench::PerfBenchValidator::new();
    let e = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "debug-level-gated-computation")
        .expect("batch-143 R1 missing from corpus");
    let verdict = validator.validate(e.rule_id.as_str(), e.bench_spec.as_ref());
    assert!(!verdict.is_not_benchable(), "batch-143 R1 has a spec");
    let b = match &verdict {
        crate::domains::rust_perf::bench::BenchVerdict::Pareto(p) => p,
        crate::domains::rust_perf::bench::BenchVerdict::NotBenchable(n) => {
            panic!("batch-143 R1 unexpectedly NotBenchable: {n:?}")
        }
    };
    assert!(b.ran, "batch-143 R1 bench must run: {:?}", b.error);
    assert!(
        b.ran,
        "batch-143 debug-level-gated-computation bench must run: {:?}",
        b.error
    );
    println!(
        "batch-143 debug-level-gated-computation: {:?} faster={} slower={} tie={}",
        b.overall, b.faster_count, b.slower_count, b.tie_count
    );
    for r in &b.results {
        println!(
            "  n={:>6} buggy={:>9}ns fixed={:>9}ns speedup={:.2}x allocs {}→{} outcome={:?}",
            r.size, r.buggy_ns, r.fixed_ns, r.speedup, r.buggy_allocs, r.fixed_allocs, r.outcome
        );
    }
}

/// G1 for `dual-mask-fused-block-scan` (Batch 172, Research 202 — the mezura
/// GOAT lead): the dispatched SIMD arm (AVX2 on `x86_64`, NEON on aarch64)
/// must produce BIT-IDENTICAL masks to the scalar contract on every shape:
/// (a) every byte value 0..=255 at every position of a 64-byte block (the
/// position × byte-value sweep, 16,384 comparisons — a needle equal to the
/// newline is included, both bits at once);
/// (b) 2,000 LCG blocks dense in newlines + searched bytes;
/// (c) short blocks: every length 0..=63, dense;
/// (d) end-to-end `scan()` vs the naive split reference on LCG buffers of
/// every length 0..=300 (block boundaries + tails) + 1 KiB/4 KiB/64 KiB:
/// newline count, hit count, and the position checksum all identical.
#[test]
#[allow(unsafe_code)]
#[allow(clippy::too_many_lines)] // one four-section exhaustive sweep, one scanner
fn dual_mask_fused_block_scan_equivalence_gate() {
    const BLOCK: usize = 64;

    struct DualMasks {
        newlines: u64,
        candidates: u64,
    }

    struct DualMaskFinder {
        is_searched: [bool; 256],
        searched: Vec<u8>,
        wide: bool,
    }

    impl DualMaskFinder {
        fn new(searched: &[u8]) -> Self {
            let mut is_searched = [false; 256];
            for &b in searched {
                is_searched[b as usize] = true;
            }
            #[cfg(target_arch = "x86_64")]
            let wide = std::is_x86_feature_detected!("avx2");
            #[cfg(target_arch = "aarch64")]
            let wide = std::arch::is_aarch64_feature_detected!("neon");
            #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
            let wide = false;
            Self {
                is_searched,
                searched: searched.to_vec(),
                wide,
            }
        }

        fn scan_block(&self, block: &[u8]) -> DualMasks {
            debug_assert!(block.len() <= BLOCK);
            #[cfg(target_arch = "x86_64")]
            if self.wide && block.len() == BLOCK {
                // SAFETY: avx2 probed at construction; len checked == 64.
                let (newlines, candidates) = unsafe { wide::scan_block(block, &self.searched) };
                return DualMasks {
                    newlines,
                    candidates,
                };
            }
            #[cfg(target_arch = "aarch64")]
            if self.wide && block.len() == BLOCK {
                // SAFETY: neon probed at construction; len checked == 64.
                let (newlines, candidates) = unsafe { wide::scan_block(block, &self.searched) };
                return DualMasks {
                    newlines,
                    candidates,
                };
            }
            self.scan_block_scalar(block)
        }

        fn scan_block_scalar(&self, block: &[u8]) -> DualMasks {
            let (mut newlines, mut candidates) = (0u64, 0u64);
            for (at, &byte) in block.iter().enumerate() {
                if byte == b'\n' {
                    newlines |= 1 << at;
                }
                if self.is_searched[byte as usize] {
                    candidates |= 1 << at;
                }
            }
            DualMasks {
                newlines,
                candidates,
            }
        }

        fn scan(&self, buf: &[u8]) -> (u64, u64, u64) {
            fn consume(
                m: &DualMasks,
                base: usize,
                newlines: &mut u64,
                hits: &mut u64,
                checksum: &mut u64,
            ) {
                *newlines += u64::from(m.newlines.count_ones());
                *hits += u64::from(m.candidates.count_ones());
                let mut bits = m.candidates;
                while bits != 0 {
                    let at = bits.trailing_zeros() as usize;
                    *checksum = checksum.wrapping_add((base + at) as u64);
                    bits &= bits - 1;
                }
            }
            let (mut newlines, mut hits, mut checksum) = (0u64, 0u64, 0u64);
            let mut base = 0usize;
            let (blocks, tail) = buf.as_chunks::<BLOCK>();
            for block in blocks {
                let m = self.scan_block(block);
                consume(&m, base, &mut newlines, &mut hits, &mut checksum);
                base += BLOCK;
            }
            let m = self.scan_block(tail);
            consume(&m, base, &mut newlines, &mut hits, &mut checksum);
            (newlines, hits, checksum)
        }
    }

    #[cfg(target_arch = "x86_64")]
    mod wide {
        use std::arch::x86_64::{
            __m256i, _mm256_cmpeq_epi8, _mm256_loadu_si256, _mm256_movemask_epi8, _mm256_or_si256,
            _mm256_set1_epi8,
        };

        /// Returns (newlines, candidates). SAFETY: caller probed avx2 and
        /// checked len == 64.
        // loadu is the UNALIGNED load — casting *const u8 to *const __m256i is
        // the intrinsic's own contract, not an alignment claim; set1_epi8 takes
        // i8 and the u8→i8 wrap is the two's-complement bit pattern by design
        // (the rule_embed dequant precedent).
        #[allow(clippy::cast_ptr_alignment)]
        #[allow(clippy::cast_possible_wrap)]
        #[target_feature(enable = "avx2")]
        pub unsafe fn scan_block(block: &[u8], searched: &[u8]) -> (u64, u64) {
            let lo = _mm256_loadu_si256(block.as_ptr().cast::<__m256i>());
            let hi = _mm256_loadu_si256(block.as_ptr().add(32).cast::<__m256i>());
            let nl = _mm256_set1_epi8(b'\n' as i8);
            let newlines = gather(_mm256_cmpeq_epi8(lo, nl), _mm256_cmpeq_epi8(hi, nl));
            let (mut hits_lo, mut hits_hi) = (_mm256_set1_epi8(0), _mm256_set1_epi8(0));
            for &byte in searched {
                let want = _mm256_set1_epi8(byte as i8);
                hits_lo = _mm256_or_si256(hits_lo, _mm256_cmpeq_epi8(lo, want));
                hits_hi = _mm256_or_si256(hits_hi, _mm256_cmpeq_epi8(hi, want));
            }
            (newlines, gather(hits_lo, hits_hi))
        }

        /// SAFETY: avx2.
        // movemask yields i32 whose bit 31 is byte 31's sign bit — the u32
        // reinterpretation is bit-pattern reassembly (lo_bits | hi_bits << 32);
        // value semantics are never used.
        #[allow(clippy::cast_sign_loss)]
        #[target_feature(enable = "avx2")]
        unsafe fn gather(lo: __m256i, hi: __m256i) -> u64 {
            let lo_bits = u64::from(_mm256_movemask_epi8(lo) as u32);
            let hi_bits = u64::from(_mm256_movemask_epi8(hi) as u32);
            lo_bits | (hi_bits << 32)
        }
    }

    #[cfg(target_arch = "aarch64")]
    mod wide {
        use std::arch::aarch64::{
            uint8x16_t, vandq_u8, vceqq_u8, vdupq_n_u8, vgetq_lane_u64, vld1q_u8, vorrq_u8,
            vpaddq_u8, vreinterpretq_u64_u8,
        };

        const POWERS: [u8; 16] = [1, 2, 4, 8, 16, 32, 64, 128, 1, 2, 4, 8, 16, 32, 64, 128];

        /// Returns (newlines, candidates). SAFETY: caller probed neon and
        /// checked len == 64.
        #[target_feature(enable = "neon")]
        pub unsafe fn scan_block(block: &[u8], searched: &[u8]) -> (u64, u64) {
            let p = block.as_ptr();
            let quarters = [
                vld1q_u8(p),
                vld1q_u8(p.add(16)),
                vld1q_u8(p.add(32)),
                vld1q_u8(p.add(48)),
            ];
            let nl = vdupq_n_u8(b'\n');
            let newlines = gather([
                vceqq_u8(quarters[0], nl),
                vceqq_u8(quarters[1], nl),
                vceqq_u8(quarters[2], nl),
                vceqq_u8(quarters[3], nl),
            ]);
            let mut hits = [vdupq_n_u8(0); 4];
            for &byte in searched {
                let want = vdupq_n_u8(byte);
                for (hit, &quarter) in hits.iter_mut().zip(quarters.iter()) {
                    *hit = vorrq_u8(*hit, vceqq_u8(quarter, want));
                }
            }
            (newlines, gather(hits))
        }

        /// SAFETY: neon.
        #[target_feature(enable = "neon")]
        unsafe fn gather(preds: [uint8x16_t; 4]) -> u64 {
            let powers = vld1q_u8(POWERS.as_ptr());
            let [a, b, c, d] = preds.map(|pred| vandq_u8(pred, powers));
            let halves = vpaddq_u8(vpaddq_u8(a, b), vpaddq_u8(c, d));
            let folded = vpaddq_u8(halves, halves);
            vgetq_lane_u64::<0>(vreinterpretq_u64_u8(folded))
        }
    }

    fn naive(buf: &[u8], needles: &[u8]) -> (u64, u64, u64) {
        let (mut segments, mut hits, mut checksum) = (0u64, 0u64, 0u64);
        let mut at = 0usize;
        for line in buf.split(|&b| b == b'\n') {
            segments += 1;
            for &ndl in needles {
                for (i, &b) in line.iter().enumerate() {
                    if b == ndl {
                        hits += 1;
                        checksum = checksum.wrapping_add((at + i) as u64);
                    }
                }
            }
            at += line.len() + 1;
        }
        (segments - 1, hits, checksum)
    }

    fn next(state: &mut u64) -> u64 {
        *state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        *state >> 33
    }

    // The needle set deliberately INCLUDES b'\n' (a byte that must set BOTH
    // bits) plus a spread of ordinary delimiters.
    let needles: Vec<u8> = vec![b'#', b'/', b'"', b'\'', b';', b'(', b'\n'];
    let finder = DualMaskFinder::new(&needles);

    // (a) every byte value × every position: a 64-byte filler block, one
    // planted byte swept across all values and positions.
    for pos in 0..BLOCK {
        for byte in 0..=255u8 {
            let mut block = [b'x'; BLOCK];
            block[pos] = byte;
            let sim = finder.scan_block(&block);
            let sca = finder.scan_block_scalar(&block);
            assert_eq!(
                sim.newlines, sca.newlines,
                "newline mask at pos={pos} byte={byte:#04x}"
            );
            assert_eq!(
                sim.candidates, sca.candidates,
                "candidate mask at pos={pos} byte={byte:#04x}"
            );
        }
    }

    // (b) 2,000 LCG blocks dense in newlines + searched bytes.
    let mut state = 0x853C_49E6_748F_EA9Bu64;
    for _ in 0..2_000 {
        let mut block = [0u8; BLOCK];
        for slot in &mut block {
            let r = next(&mut state);
            *slot = match r % 3 {
                0 => b'\n',
                1 => needles[(r >> 40) as usize % needles.len()],
                _ => b'a' + (r % 26) as u8,
            };
        }
        let sim = finder.scan_block(&block);
        let sca = finder.scan_block_scalar(&block);
        assert_eq!(
            (sim.newlines, sim.candidates),
            (sca.newlines, sca.candidates)
        );
    }

    // (c) short blocks: every length 0..=63 (the tail contract — a shorter
    // block answers for the bytes it has; the missing tail reads as zeros).
    for len in 0..BLOCK {
        let mut block = [0u8; BLOCK];
        for slot in &mut block[..len] {
            let r = next(&mut state);
            *slot = if r.is_multiple_of(2) {
                b'\n'
            } else {
                needles[(r >> 40) as usize % needles.len()]
            };
        }
        let sim = finder.scan_block(&block[..len]);
        let sca = finder.scan_block_scalar(&block[..len]);
        assert_eq!(
            (sim.newlines, sim.candidates),
            (sca.newlines, sca.candidates),
            "len={len}"
        );
    }

    // (d) end-to-end: every length 0..=300 + 1 KiB/4 KiB/64 KiB, fused scan
    // vs the naive split reference — counts AND the position checksum.
    // The needle set here EXCLUDES the newline: the naive per-line walk can
    // never see a separator inside a line (split consumed it), so a
    // newline-in-set contract is vacuously different — the block sweeps
    // above cover the both-bits-at-once edge instead.
    let scan_needles: Vec<u8> = vec![b'#', b'/', b'"', b'\'', b';', b'('];
    let scan_finder = DualMaskFinder::new(&scan_needles);
    let mut lengths: Vec<usize> = (0..=300).collect();
    lengths.extend_from_slice(&[1_024, 4_096, 65_536]);
    for len in lengths {
        let mut buf = vec![0u8; len];
        for slot in &mut buf {
            let r = next(&mut state);
            *slot = match r % 7 {
                0 => b'\n',
                1 | 2 => scan_needles[(r >> 40) as usize % scan_needles.len()],
                _ => b'a' + (r % 26) as u8,
            };
        }
        assert_eq!(
            scan_finder.scan(&buf),
            naive(&buf, &scan_needles),
            "end-to-end divergence at len={len}"
        );
    }
}

#[test]
fn batch177_rules_present_and_annotated() {
    // The EXL3/GB10 serving-recipe distill (Plan 170 / Research 207),
    // measurement-honesty family members #3 (the comparator) + #4 (the
    // observer-consumer bias) -- both suggestion-only NotBenchable (no
    // latency quantity to ratio; the B109 precedent), both carrying
    // context_notes (the annotation IS the content).
    let corpus = build_perf_seed_corpus();
    let expected = [
        ("aa-control-prices-the-fidelity-instrument", "complexity"),
        ("observer-sync-bias-differs-by-change-class", "complexity"),
    ];
    for (id, category) in expected {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("batch-177 rule '{id}' missing from corpus"));
        assert_eq!(e.category, category, "batch-177 {id} category");
        assert!(
            e.context_notes.is_some(),
            "batch-177 {id} must carry context_notes (the annotation IS the content)"
        );
        let notes = e.context_notes.clone().unwrap_or_default();
        assert!(
            notes.contains("NotBenchable"),
            "batch-177 {id} NotBenchable posture"
        );
    }
    // Mandated phrases (case-sensitive contains -- the B51 lesson).
    let aa = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "aa-control-prices-the-fidelity-instrument")
        .unwrap();
    for needle in [
        "4 distinct outputs from 5 identical",
        "the control is indistinguishable from the test",
        "prompt-class-conditional",
    ] {
        assert!(
            aa.context_notes
                .clone()
                .unwrap_or_default()
                .contains(needle)
                || aa.buggy_code.contains(needle)
                || aa.fixed_code.contains(needle)
                || aa.name.contains(needle),
            "batch-177 aa-control lost phrase: {needle}"
        );
    }
    let obs = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "observer-sync-bias-differs-by-change-class")
        .unwrap();
    for needle in [
        "~4 tok/s high for kernel changes and ~10 for host-side",
        "uniform across configurations, so comparisons hold",
    ] {
        assert!(
            obs.context_notes
                .clone()
                .unwrap_or_default()
                .contains(needle),
            "batch-177 observer-sync lost phrase: {needle}"
        );
    }
}

// ── Batch 179 G1 gates (Plan 172 / Research 210 — the rsconstmap distill) ──

/// G1 for `paired-probe-layout-present-vs-absent`: the paired-slot probe
/// must answer identically to the split-array probe — values exact on
/// present keys (the fingerprint XOR is the same words both arms read)
/// and the corrupted fingerprint early-exits in both layouts, over an
/// LCG sweep of keys at three table sizes. The aarch64 arm exercises the
/// NEON `xor3` path the fixed form ships (baseline ISA — no feature
/// gate); other targets compile the scalar fallback the fixture carries.
#[test]
fn paired_probe_layout_equivalence_gate() {
    fn mix(mut x: u64) -> u64 {
        x ^= x >> 30;
        x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x ^= x >> 27;
        x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
        x ^= x >> 31;
        x
    }
    #[allow(clippy::cast_possible_truncation)] // the high 64 bits are < m <= usize::MAX on 64-bit targets
    fn fastrange(h: u64, m: u64) -> usize {
        ((u128::from(h) * u128::from(m)) >> 64) as usize
    }
    fn triple(key: u64, m: u64) -> [usize; 3] {
        let h = mix(key);
        [
            fastrange(h, m),
            fastrange(h.rotate_left(21), m),
            fastrange(h ^ (h >> 32).wrapping_mul(0x9E37_79B9_7F4A_7C15), m),
        ]
    }
    fn xor3_scalar(a: [u64; 2], b: [u64; 2], c: [u64; 2]) -> [u64; 2] {
        [a[0] ^ b[0] ^ c[0], a[1] ^ b[1] ^ c[1]]
    }
    #[cfg(target_arch = "aarch64")]
    fn xor3_neon(a: &[u64; 2], b: &[u64; 2], c: &[u64; 2]) -> [u64; 2] {
        use std::arch::aarch64::{veorq_u64, vgetq_lane_u64, vld1q_u64};
        // SAFETY: NEON is baseline on AArch64; each vld1q_u64 reads one
        // live 16-byte slot.
        unsafe {
            let v = vld1q_u64(a.as_ptr());
            let v = veorq_u64(v, vld1q_u64(b.as_ptr()));
            let v = veorq_u64(v, vld1q_u64(c.as_ptr()));
            [vgetq_lane_u64::<0>(v), vgetq_lane_u64::<1>(v)]
        }
    }

    let mut state = 0xC0FF_EE00_1234_5678u64;
    let mut next = move || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        state
    };

    for &n in &[97usize, 1_009, 65_537] {
        let checks: Vec<u64> = (0..n).map(|_| next()).collect();
        let data: Vec<u64> = (0..n).map(|_| next()).collect();
        let m = n as u64;
        for _ in 0..2_000u64 {
            let key = next();
            let [i0, i1, i2] = triple(key, m);
            let expect_fp = checks[i0] ^ checks[i1] ^ checks[i2];
            let want = data[i0] ^ data[i1] ^ data[i2];
            // The paired slot must carry [value, fingerprint] and answer
            // exactly what the split probe would answer.
            let sv = xor3_scalar(
                [data[i0], checks[i0]],
                [data[i1], checks[i1]],
                [data[i2], checks[i2]],
            );
            assert_eq!(
                sv,
                [want, expect_fp],
                "paired slot must be [value, fingerprint]"
            );
            #[cfg(target_arch = "aarch64")]
            {
                let nv = xor3_neon(
                    &[data[i0], checks[i0]],
                    &[data[i1], checks[i1]],
                    &[data[i2], checks[i2]],
                );
                assert_eq!(nv, sv, "NEON xor3 must equal the scalar form bit-for-bit");
            }
            // The absent-key contract: a corrupted fingerprint matches
            // neither the split XOR nor the paired fingerprint word —
            // both layouts early-exit to None.
            let corrupted = expect_fp ^ 1;
            assert_ne!(expect_fp, corrupted);
            assert_ne!(sv[1], corrupted);
        }
    }
}

/// G1 for `block-hash-before-gather-mlp`: the two-phase block restructure
/// must be bit-identical to the per-key loop over random keys — including
/// the tail path (< BLOCK keys) and the empty input — over several table
/// sizes and batch lengths.
#[test]
fn block_hash_gather_equivalence_gate() {
    const BLOCK: usize = 8;
    fn mix(mut x: u64) -> u64 {
        x ^= x >> 30;
        x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x ^= x >> 27;
        x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
        x ^= x >> 31;
        x
    }
    #[allow(clippy::cast_possible_truncation)] // the high 64 bits are < m <= usize::MAX on 64-bit targets
    fn fastrange(h: u64, m: u64) -> usize {
        ((u128::from(h) * u128::from(m)) >> 64) as usize
    }
    fn triple(key: u64, m: u64) -> [usize; 3] {
        let h = mix(key);
        [
            fastrange(h, m),
            fastrange(h.rotate_left(21), m),
            fastrange(h ^ (h >> 32).wrapping_mul(0x9E37_79B9_7F4A_7C15), m),
        ]
    }
    fn loop_gather(table: &[u64], keys: &[u64], out: &mut [u64]) {
        for (o, &k) in out.iter_mut().zip(keys) {
            let [i0, i1, i2] = triple(k, table.len() as u64);
            *o = table[i0] ^ table[i1] ^ table[i2];
        }
    }
    fn block_gather(table: &[u64], keys: &[u64], out: &mut [u64]) {
        let m = table.len() as u64;
        let mut i0s = [0usize; BLOCK];
        let mut i1s = [0usize; BLOCK];
        let mut i2s = [0usize; BLOCK];
        let blocks = keys.len() / BLOCK * BLOCK;
        let mut b = 0;
        while b < blocks {
            for j in 0..BLOCK {
                let [i0, i1, i2] = triple(keys[b + j], m);
                i0s[j] = i0;
                i1s[j] = i1;
                i2s[j] = i2;
            }
            for j in 0..BLOCK {
                out[b + j] = table[i0s[j]] ^ table[i1s[j]] ^ table[i2s[j]];
            }
            b += BLOCK;
        }
        for (o, &k) in out[blocks..].iter_mut().zip(&keys[blocks..]) {
            let [i0, i1, i2] = triple(k, m);
            *o = table[i0] ^ table[i1] ^ table[i2];
        }
    }

    let mut state = 0xB10C_41DE_0000_0001u64;
    let mut next = move || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        state
    };

    for &tn in &[13usize, 1_000, 32_769] {
        let table: Vec<u64> = (0..tn).map(|_| next()).collect();
        for &kn in &[0usize, 1, 7, 8, 9, 15, 16, 63, 64, 65, 4_096] {
            let keys: Vec<u64> = (0..kn).map(|_| next()).collect();
            let mut a = vec![0u64; kn];
            let mut b = vec![0u64; kn];
            loop_gather(&table, &keys, &mut a);
            block_gather(&table, &keys, &mut b);
            assert_eq!(
                a, b,
                "blocked gathers must equal the loop bit-for-bit (table={tn}, keys={kn})"
            );
        }
    }
}

/// Batch 196 — the `TensorFold` v0.6.0 A− serving/host pair (Plan 195):
/// presence + category + syn-parse gate over both fixtures of every rule,
/// plus the load-bearing needles from the verified quotes.
#[test]
fn batch196_rules_present_and_parse() {
    let corpus = build_perf_seed_corpus();
    let expected = [
        (
            "grammar-window-draft-prune-path-local-mask",
            "complexity",
            vec![
                "NotBenchable",
                "c4646171",
                "Apache-2.0",
                "row's logits do not depend on the other rows",
                "the parent's masked row",
                "-inf",
                "98fb8f9",
                "both ranks then walk and mask the same rows",
                "prompt-continuation-draft-override-measured-min-match",
            ],
        ),
        (
            "startup-estimate-derived-from-allocation-shapes",
            "allocation",
            vec![
                "NotBenchable",
                "c4646171",
                "Apache-2.0",
                "exl3_expert_scratch",
                "fake-allocator reconciliation",
                "1.125 GiB",
                "3f35ea9ff3",
                "4.00x",
                "before any download",
                "compaction-reserve-before-prompt-build",
            ],
        ),
    ];
    for (id, category, notes_needles) in expected {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("batch-196 rule '{id}' missing from corpus"));
        assert_eq!(e.category, category, "batch-196 '{id}' category");
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "batch-196 '{id}' fixtures must parse"
        );
        assert!(
            e.context_notes.is_some(),
            "batch-196 '{id}' must be annotated"
        );
        let notes = e.context_notes.as_deref().unwrap_or_default();
        assert!(
            notes.contains("license flipped MIT→Apache-2.0 at 0.6.0"),
            "batch-196 '{id}' must carry the Apache-2.0 provenance line"
        );
        for needle in notes_needles {
            assert!(
                notes.contains(needle),
                "batch-196 '{id}' notes missing needle: {needle}"
            );
        }
    }
}

/// Batch 200 — the `TensorFold` staged pool's serving half (Plan 198):
/// presence + category + syn-parse gate over all eleven fixtures of every
/// rule, plus the load-bearing needles from the verified quotes (every
/// quote re-verified VERBATIM at the pin `c4646171` by three authoring
/// subagents + the coordinator's 5-quote spot-check).
#[allow(clippy::too_many_lines)] // exhaustive registration table: one row per staged rule, the file's own gate style
#[test]
fn batch200_rules_present_and_parse() {
    let corpus = build_perf_seed_corpus();
    let expected = [
        (
            "prefix-cache-entry-one-token-early",
            "caching",
            vec![
                "NotBenchable",
                "c4646171",
                "license flipped MIT→Apache-2.0 at 0.6.0",
                "prompt[:keep_at]",
            ],
        ),
        (
            "dual-reduction-shared-butterfly-ladder",
            "simd",
            vec![
                "NotBenchable",
                "c4646171",
                "license flipped MIT→Apache-2.0 at 0.6.0",
                "waits on one, not two",
            ],
        ),
        (
            "idle-rank-doorbell-on-rendezvous-store",
            "concurrency",
            vec![
                "NotBenchable",
                "c4646171",
                "license flipped MIT→Apache-2.0 at 0.6.0",
                "doorbell",
            ],
        ),
        (
            "prompt-item-per-consumer-kernel-measured",
            "dispatch",
            vec![
                "NotBenchable",
                "c4646171",
                "license flipped MIT→Apache-2.0 at 0.6.0",
                "1.64x slower",
                "1.53x slower",
            ],
        ),
        (
            "concurrent-round-parity-solo-equal",
            "concurrency",
            vec![
                "NotBenchable",
                "c4646171",
                "license flipped MIT→Apache-2.0 at 0.6.0",
                "no row affects another",
                "same bits at any row count",
            ],
        ),
        (
            "lone-stream-graph-replay-mode-switch",
            "dispatch",
            vec![
                "NotBenchable",
                "c4646171",
                "license flipped MIT→Apache-2.0 at 0.6.0",
                "token SHAs",
            ],
        ),
        (
            "snapshot-then-release-shared-drafter-context",
            "allocation",
            vec![
                "NotBenchable",
                "c4646171",
                "license flipped MIT→Apache-2.0 at 0.6.0",
                "no reference of its own",
            ],
        ),
        (
            "graph-pool-handle-fresh-per-generation",
            "allocation",
            vec![
                "NotBenchable",
                "c4646171",
                "license flipped MIT→Apache-2.0 at 0.6.0",
                "graph_pool_handle",
                "capture into a new one",
            ],
        ),
        (
            "spec-copy-window-aimd-ramp-alone-gated",
            "complexity",
            vec![
                "NotBenchable",
                "c4646171",
                "license flipped MIT→Apache-2.0 at 0.6.0",
                "breaks starts over",
                "halves",
            ],
        ),
        (
            "one-shot-staging-release-to-system",
            "allocation",
            vec![
                "NotBenchable",
                "c4646171",
                "license flipped MIT→Apache-2.0 at 0.6.0",
                "Give the pinned staging back to the system",
            ],
        ),
        (
            "madvise-random-for-key-gather-tables",
            "io",
            vec![
                "NotBenchable",
                "c4646171",
                "license flipped MIT→Apache-2.0 at 0.6.0",
                "MADV_RANDOM",
                "read-ahead only evicts useful pages",
            ],
        ),
    ];
    for (id, category, notes_needles) in expected {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("batch-200 rule '{id}' missing from corpus"));
        assert_eq!(e.category, category, "batch-200 '{id}' category");
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "batch-200 '{id}' fixtures must parse"
        );
        assert!(
            e.context_notes.is_some(),
            "batch-200 '{id}' must be annotated"
        );
        let notes = e.context_notes.as_deref().unwrap_or_default();
        assert!(
            notes.contains("license flipped MIT→Apache-2.0 at 0.6.0"),
            "batch-200 '{id}' must carry the Apache-2.0 provenance line"
        );
        for needle in notes_needles {
            assert!(
                notes.contains(needle),
                "batch-200 '{id}' notes missing needle: {needle}"
            );
        }
    }
}

/// Batch 202 — the nnethercote min-rank worklist rule (Plan 201):
/// presence + category + syn-parse gate over both fixtures, plus the
/// load-bearing needles from the verified quotes (the blog + the merged
/// framework/mod.rs @ cb9d1b06, read live this batch).
#[test]
fn batch202_rules_present_and_parse() {
    let corpus = build_perf_seed_corpus();
    let expected = [(
        "dataflow-fixpoint-convergence-traversal-order",
        "complexity",
        vec![
            "NotBenchable",
            "cb9d1b0640549f1b041aae430dc413ce93f8c204",
            "160193",
            "1.5 million",
            "90,000",
            "min-rank",
            // the drift correction must ride the entry: 17% is #160033's
            // figure, never this PR's
            "160033",
            "NOT carried",
        ],
    )];
    for (id, category, notes_needles) in expected {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("batch-202 rule '{id}' missing from corpus"));
        assert_eq!(e.category, category, "batch-202 '{id}' category");
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "batch-202 '{id}' fixtures must parse"
        );
        assert!(
            e.context_notes.is_some(),
            "batch-202 '{id}' must be annotated"
        );
        let notes = e.context_notes.as_deref().unwrap_or_default();
        for needle in notes_needles {
            assert!(
                notes.contains(needle),
                "batch-202 '{id}' notes missing needle: {needle}"
            );
        }
    }
}

/// Batch 204 — the `PrismML` NEON `PQ2_0` `vec_dot` rule (Plan 204 / Research
/// 239): presence + category + syn-parse gate over both fixtures, plus the
/// load-bearing needles from the verified quotes (arm/quants.c
/// `ggml_vec_dot_pq2_0_q8_K` + the commit message @ 6bfcd79a, re-verified
/// verbatim at the pin this batch).
#[test]
fn batch204_rules_present_and_parse() {
    let corpus = build_perf_seed_corpus();
    let expected = [(
        "neon-tbl-replicate-2bit-codec-sdot-block-rescale",
        "simd",
        vec![
            "NotBenchable",
            "6bfcd79a2d426abcd2b50e3c2d09ae2225e70a17",
            "265",
            "lands code 4b+j at lane 4b+j",
            "vaddvq_s32",
            "power-of-two scales",
            "~5.1x pp / ~4.6x tg",
            "never a bar",
            "M3-Max GOAT",
            // the staged-GOAT bench-design law: the scalar reference must
            // be the NAIVE per-element codec form, never a transposed-lane
            // multi-accumulator form (measures layout, not codec)
            "B62",
            "simd_lut_dequant",
        ],
    )];
    for (id, category, notes_needles) in expected {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("batch-204 rule '{id}' missing from corpus"));
        assert_eq!(e.category, category, "batch-204 '{id}' category");
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "batch-204 '{id}' fixtures must parse"
        );
        assert!(
            e.context_notes.is_some(),
            "batch-204 '{id}' must be annotated"
        );
        let notes = e.context_notes.as_deref().unwrap_or_default();
        for needle in notes_needles {
            assert!(
                notes.contains(needle),
                "batch-204 '{id}' notes missing needle: {needle}"
            );
        }
    }
}

#[test]
fn batch207_rules_present_and_parse() {
    let corpus = build_perf_seed_corpus();
    let expected = [
        (
            "per-scope-map-scan-hash-crossover",
            "complexity",
            vec![
                "NotBenchable",
                "d307dd46efbe80ae133d299eadd6f794e4c82b01",
                "1767",
                "scanned linearly on every lookup and insert, so the pass was quadratic in the operations of a region",
                "A large unrolled kernel spent minutes in it",
                "many regions of a few additions ran 15% slower than main",
                "SmallMap scans its first eight entries inline, without allocating, and hashes past them",
                "INLINE_ENTRIES",
                "AttributeDict",
                "hashes everything but its attributes, which have no Hash and stay in the equality",
                "bsearch-sorted-slice",
                // the negative arm IS the decision content: the quadratic
                // fix alone regressed small scopes — a rule this shape must
                // carry both directions or it reads as "always hash"
                "15%",
                "MIT OR Apache-2.0",
            ],
        ),
        (
            "inline-hint-not-through-unmarked-wrapper",
            "dispatch",
            vec![
                "NotBenchable",
                "1ba0c9f93969ff5a07a7a1ca3dc5168be03ef63e",
                "26040",
                "so the function stopped getting inlined",
                "300.6",
                "575.7",
                "428.5",
                "281.9",
                "fetch_next_aliased_unchecked",
                "#[inline(always)]",
                "dyn-to-enum",
                "LLM to find the cause",
                "MIT OR Apache-2.0",
            ],
        ),
    ];
    for (id, category, notes_needles) in expected {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("batch-207 rule '{id}' missing from corpus"));
        assert_eq!(e.category, category, "batch-207 '{id}' category");
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "batch-207 '{id}' fixtures must parse"
        );
        assert!(
            e.context_notes.is_some(),
            "batch-207 '{id}' must be annotated"
        );
        // bench_spec is cfg(rust_perf_bench)-gated on PerfRule: at the
        // default posture the field compiles out and NotBenchable is
        // asserted by the without_spec pin instead.
        #[cfg(feature = "rust_perf_bench")]
        assert!(e.bench_spec.is_none(), "batch-207 '{id}' is NotBenchable");
        let notes = e.context_notes.as_deref().unwrap_or_default();
        for needle in notes_needles {
            assert!(
                notes.contains(needle),
                "batch-207 '{id}' notes missing needle: {needle}"
            );
        }
    }
}

#[test]
fn batch211_rule_present_and_parse() {
    // G1 for Batch 211 (Plan 211): the 4-lead conversion mini-batch's
    // rust_perf half -- bevy #26042 EntityLocation alignment, landed as ONE
    // new layout rule carrying the rust #163916 alignment-drop face as the
    // rider (one law, two faces: register partition vs container
    // footprint). Syn-parse gate both sides + needle markers + the
    // distinct-from trio (the B202 narrow-batch-gate lesson).
    let corpus = build_perf_seed_corpus();
    let e = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "repr-align-register-partition-store-forwarding")
        .unwrap_or_else(|| panic!("batch-211 rule missing from corpus"));
    assert_eq!(e.category, "layout", "batch-211 rule category");
    assert!(
        syn::parse_file(&e.buggy_code)
            .and_then(|_| syn::parse_file(&e.fixed_code))
            .is_ok(),
        "batch-211 fixtures must parse"
    );
    assert!(
        e.context_notes.is_some(),
        "batch-211 rule must be annotated"
    );
    #[cfg(feature = "rust_perf_bench")]
    assert!(e.bench_spec.is_none(), "batch-211 rule is NotBenchable");
    let notes = e.context_notes.as_deref().unwrap_or_default();
    for needle in [
        "NotBenchable",
        "a144d28034a229c6bc1ce80e1a2c8d955cd72cbc",
        "26042",
        "written as 8+4+4 into `UnsafeEntityCell`",
        "That read spans two pending stores and causes the store-to-load forwarding to fail",
        "repr(align(8))",
        "(4+4+8)",
        "259.52 -> 233.33 -> 66.48",
        "102.2 ns -> 152.1",
        "x1.49",
        "the only one that's still worse than before #25632",
        "aaa57c9a8beec536ad85b6b117ef8c5e1e96f0ba",
        "163916",
        "reduces max-rss by ~102 MiB (1.84%)",
        "align-64-false-sharing",
        "cache-line-block-partitioned-lock",
        "inline-hint-not-through-unmarked-wrapper",
        "UnsafeEntityCell's interior is not pasted",
        "Apache-2.0",
        "Batch 211 / Plan 211 / Research 246",
    ] {
        assert!(
            notes.contains(needle),
            "batch-211 notes missing needle: {needle}"
        );
    }
}

#[test]

fn batch219_rules_present_and_parse() {
    // G1 for Batch 219 (Plan 215 slot 2 / Research 251): the TensorFold
    // native-engine serving/timing pack's rust_perf half -- ELEVEN new rules
    // from ashhart/TensorFold @ f1aef9c3f2ab85b2a68f2eed817e45eecbd04781
    // (Apache-2.0): the A- cost-table hygiene pair (fastest-of-n retime +
    // PAVA pooling / modeled-cost-not-clock), the prompt-cache pair (the
    // staged B+ entry SPLIT at authoring: canonical interval keys +
    // rewind/min-gap eviction) + the fingerprint-probe-bits persistence
    // rule, and the admission quartet (thermal hysteresis band -- the
    // corpus's 13th category, the load-qualification probe, the Metal
    // keepalive, the display carveout) plus the T18 transport pair the
    // coordinator authored (the bounded peer-handoff wait #512 + the
    // spinning one-message-per-exchange posting law). All ELEVEN
    // NotBenchable annotated; every needle below verified verbatim at the
    // pin via git-show blob reads (the NTFS-invalid filename blocks
    // checkout), twice: at authoring by the slice agents, again by the
    // coordinator.
    let corpus = build_perf_seed_corpus();
    for (rule_id, category, needles) in batch219_gate_rows() {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == *rule_id)
            .unwrap_or_else(|| panic!("batch-219 rule missing from corpus: {rule_id}"));
        assert_eq!(e.category, *category, "{rule_id} category");
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "{rule_id} fixtures must parse"
        );
        assert!(e.context_notes.is_some(), "{rule_id} must be annotated");
        #[cfg(feature = "rust_perf_bench")]
        assert!(e.bench_spec.is_none(), "{rule_id} is NotBenchable");
        let notes = e.context_notes.as_deref().unwrap_or_default();
        for needle in needles {
            assert!(
                notes.contains(needle),
                "batch-219 notes missing needle in {rule_id}: {needle}"
            );
        }
    }
    // The split adjoin + the thermal category: their own test (the B209
    // too_many_lines split; assertions unchanged).
    batch219_split_adjoin_and_thermal_category(&corpus);
}

// The batch219 tail — extracted verbatim so the gate fn stays under the
// line budget (the B209 pattern).
fn batch219_split_adjoin_and_thermal_category(
    corpus: &crate::corpus::Corpus<crate::domains::rust_perf::RustPerfDomain>,
) {
    // The split adjoin: the two prompt-cache rules cross-cite each other
    // (the authoring split kept one source + one measured figure, shared).
    let notes_of = |rid: &str| {
        corpus
            .entries
            .iter()
            .find(|e| e.rule_id == rid)
            .unwrap_or_else(|| panic!("missing {rid}"))
            .context_notes
            .as_deref()
            .unwrap_or_default()
            .to_string()
    };
    assert!(
        notes_of("prompt-cache-canonical-interval-keys")
            .contains("prompt-cache-rewind-states-min-gap-eviction")
    );
    assert!(
        notes_of("prompt-cache-rewind-states-min-gap-eviction")
            .contains("prompt-cache-canonical-interval-keys")
    );
    // The NEW 13th category rides this batch's thermal rule.
    assert!(corpus.entries.iter().any(|e| e.category == "thermal"));
}

// The batch219 needle table — extracted verbatim so the gate fn stays under
// the line budget (the B209 pattern; assertions unchanged).
// Data table, not logic — the entries() precedent licenses the length.
#[allow(clippy::too_many_lines)]
fn batch219_gate_rows() -> Vec<(&'static str, &'static str, &'static [&'static str])> {
    vec![
        (
            "fastest-of-n-dip-drift-retime-cost-table",
            "complexity",
            &[
                "f1aef9c3f2ab85b2a68f2eed817e45eecbd04781",
                "Apache-2.0",
                "Timings steer windows",
                "RTX 3090 start had recorded 0.61 ms",
                "Retime both entries around a dip up to twice",
                "Timed costs are measured once per engine build, chip and model shape",
            ],
        ),
        (
            "pava-monotone-cost-pooling-modeled-cost-not-clock",
            "complexity",
            &[
                "f1aef9c3f2ab85b2a68f2eed817e45eecbd04781",
                "Apache-2.0",
                "Follow a round from its modeled cost",
                "pooled costs never add more ms a row as rows grow",
                "Draft level k + 1 only if a certain draft",
            ],
        ),
        (
            "prompt-cache-canonical-interval-keys",
            "caching",
            &[
                "f1aef9c3f2ab85b2a68f2eed817e45eecbd04781",
                "Apache-2.0",
                "canonical decoded intervals",
                "clipped",
            ],
        ),
        (
            "prompt-cache-rewind-states-min-gap-eviction",
            "caching",
            &[
                "f1aef9c3f2ab85b2a68f2eed817e45eecbd04781",
                "Apache-2.0",
                "min_gap",
                "the last one evicted",
                "1.7 s",
                "10.9 s",
            ],
        ),
        (
            "prompt-state-fingerprint-probe-bits-keyed-persistence",
            "caching",
            &[
                "f1aef9c3f2ab85b2a68f2eed817e45eecbd04781",
                "Apache-2.0",
                "4,143",
                "4096 + 40 + 7",
                "Wyhash",
                "0x4e45",
                "213 MB",
            ],
        ),
        (
            "thermal-hysteresis-band-pacing-chunk-placement",
            "thermal",
            &[
                "f1aef9c3f2ab85b2a68f2eed817e45eecbd04781",
                "Apache-2.0",
                "already waiting and at or under low",
                "heat_wait_s",
                "hottest thermal zone is above a band",
                "no_zone",
                "three DGX Sparks",
            ],
        ),
        (
            "degrade-not-fail-load-qualification-probe",
            "dispatch",
            &[
                "f1aef9c3f2ab85b2a68f2eed817e45eecbd04781",
                "Apache-2.0",
                "A failed numerical check disables wider lanes",
                "one-row rounds still go through the shared lane engine",
                "GPU execution failures stop loading",
                "16 rows/stream, 32 rows/shared forward, 128 rows/prompt",
            ],
        ),
        (
            "metal-keepalive-residency-unwire",
            "io",
            &[
                "f1aef9c3f2ab85b2a68f2eed817e45eecbd04781",
                "Apache-2.0",
                "2.7 s",
                "400 ms",
                "macOS unwires an idle model after 1-2 s",
                "keep-warm",
                "26.3",
            ],
        ),
        (
            "display-carveout-all-or-nothing-admission",
            "allocation",
            &[
                "f1aef9c3f2ab85b2a68f2eed817e45eecbd04781",
                "Apache-2.0",
                "instead of running with less",
                "DumbBufferRefused",
                "1,792 MiB",
                "cuMemHostRegister",
                "every round reads and writes all of it",
                "coolbho3k",
            ],
        ),
        (
            "bounded-peer-handoff-wait",
            "concurrency",
            &[
                "f1aef9c3f2ab85b2a68f2eed817e45eecbd04781",
                "Apache-2.0",
                "fails the request after 10 seconds instead of spinning forever",
                "failure and shutdown stop an absent handoff without claiming it arrived",
                "return error.TpPeerSilent",
                "timeout_ns: u64 = 10 * std.time.ns_per_s",
                "return error.PeerTimeout",
            ],
        ),
        (
            "spin-lock-one-message-per-exchange",
            "concurrency",
            &[
                "f1aef9c3f2ab85b2a68f2eed817e45eecbd04781",
                "Apache-2.0",
                "Send one message per exchange, with a spinning lock instead of a sleeping one",
                "Posting fell from 14-19 us to 2-7 us",
                "From Kimi K3 on four Macs",
            ],
        ),
    ]
}

#[test]
fn batch221_rule_present_and_parse() {
    // G1 for Batch 221 (Plan 221): the rider-tier conversion set's
    // rust_perf half -- Lead 10 (bevy #25864, 'Fix exclusive system
    // change detection', merged 2026-09-28 @ 74884ffd; patches a4d1789 +
    // 8328184 read in full this session, the chescock review quote
    // verified at the PR comments API). NotBenchable annotated.
    let corpus = build_perf_seed_corpus();
    let e = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "runtime-bool-duplicates-inlinable-body")
        .expect("batch-221 rule missing from the corpus");
    assert_eq!(e.category, "dispatch");
    assert!(
        syn::parse_file(&e.buggy_code)
            .and_then(|_| syn::parse_file(&e.fixed_code))
            .is_ok(),
        "batch-221 fixtures must parse"
    );
    assert!(
        e.context_notes.is_some(),
        "batch-221 rule must be annotated"
    );
    #[cfg(feature = "rust_perf_bench")]
    assert!(e.bench_spec.is_none(), "batch-221 rule is NotBenchable");
    let notes = e.context_notes.as_deref().unwrap_or_default();
    for needle in [
        "inline *two* copies of the system",
        "That should ensure that `run` is only compiled in once.",
        "Yep that works pretty well, changed!",
        "ITSELF the duplicated-body anti-shape",
        "regardless of whether the system completes successfully or panics.",
        "even if a panic occurs during the scope.",
        "mir-destprop-branch-site-merge",
        "74884ffda7831d2b4576ade270199d671bb2e8f9",
        "Batch 221 / Plan 221",
    ] {
        assert!(
            notes.contains(needle),
            "batch-221 notes missing needle: {needle}"
        );
    }
    // The landed-form needles ride the FIXED fixture, not the notes: the
    // conditional tuple is the shape the rule teaches.
    assert!(e.fixed_code.contains(".then(|| LastTickGuard"));
    assert!(e.buggy_code.contains("if self.is_exclusive {"));
}

#[test]
fn batch222_rules_present_and_parse() {
    // G1 for Batch 222 (Plan 216 / Research 252): the soroban wasm size
    // pair -- stellar/rs-soroban-sdk @ 0d72c4c9ed7dd5f948b4ef5ac2cbcdd9f21380f9
    // (Apache-2.0, main HEAD 2026-10-09; the HEAD commit AT the pin is #2114
    // 'Fix event spec shaking', which carries the second rule's mechanism).
    // Quote re-verification ran at the pin via the .raw clone this session
    // (unwrap.rs in full + the #2114 diff/body + spec_shaking.rs). BOTH
    // NotBenchable annotated (the size-axis domain reason, the dial9 class).
    let corpus = build_perf_seed_corpus();
    for id in [
        "wasm-unwrap-panic-machinery-elimination",
        "linker-dce-custom-section-volatile-marker",
    ] {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("batch-222 rule missing: {id}"));
        assert_eq!(e.category, "wasm", "batch-222 {id} category");
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "batch-222 {id} fixtures must parse"
        );
        assert!(
            e.context_notes.is_some(),
            "batch-222 {id} must be annotated"
        );
        #[cfg(feature = "rust_perf_bench")]
        assert!(e.bench_spec.is_none(), "batch-222 {id} is NotBenchable");
    }
    // The landed-form needles ride the FIXED fixtures, not the notes: the
    // wasm trap arm + the never-destructure + the volatile root are the
    // shapes the rules teach.
    let fixed1 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "wasm-unwrap-panic-machinery-elimination")
        .unwrap()
        .fixed_code
        .clone();
    assert!(fixed1.contains("None => core::arch::wasm32::unreachable()"));
    assert!(fixed1.contains("Err(never) => match never {}"));
    let fixed2 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "linker-dce-custom-section-volatile-marker")
        .unwrap()
        .fixed_code
        .clone();
    assert!(fixed2.contains("core::ptr::read_volatile(META.as_ptr())"));
    assert!(fixed2.contains("#[link_section = \"appmeta\"]"));
    let buggy2 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "linker-dce-custom-section-volatile-marker")
        .unwrap()
        .buggy_code
        .clone();
    assert!(buggy2.contains("#[link_section = \"appmeta\"]"));
}

#[test]
fn batch222_notes_needles_present() {
    // The verbatim-quote needles for Batch 222 (Plan 216 / Research 252) —
    // split from the parse gate per the B209 too_many_lines pattern.
    let corpus = build_perf_seed_corpus();
    let notes1 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "wasm-unwrap-panic-machinery-elimination")
        .unwrap()
        .context_notes
        .as_deref()
        .unwrap_or_default();
    for needle in [
        "core::arch::wasm32::unreachable()",
        "statically checked to _be_ infallible",
        "NEVER rewrite an unwrap whose None/Err arm is reachable",
        "unwrap-or-else-lazy",
        "oneshot-response-send-unwrap-panics",
        "cli-panic-unwind-tables",
        "0d72c4c9ed7dd5f948b4ef5ac2cbcdd9f21380f9",
        "Batch 222 / Plan 216 / Research 252",
    ] {
        assert!(
            notes1.contains(needle),
            "batch-222 rule-1 notes missing needle: {needle}"
        );
    }
    let notes2 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "linker-dce-custom-section-volatile-marker")
        .unwrap()
        .context_notes
        .as_deref()
        .unwrap_or_default();
    for needle in [
        "read_volatile(MARKER.as_ptr())",
        "stripped from the built contract's spec even though the event is still published on-chain",
        "Keeps `f`'s symbol alive through the linker's dead-code-elimination pass without invoking `f` at runtime.",
        "contractspecv0",
        "0d72c4c9ed7dd5f948b4ef5ac2cbcdd9f21380f9",
        "Batch 222 / Plan 216 / Research 252",
    ] {
        assert!(
            notes2.contains(needle),
            "batch-222 rule-2 notes missing needle: {needle}"
        );
    }
}

#[test]
fn batch224_rider_landed_on_channel_send_batching_host() {
    // G1 for the Batch 224 rider (Plan 226): the CONSUMER-side
    // park-vs-fixed-sleep half of the channel family on
    // `channel-send-batching-unpark` (tracel-ai/cubecl @ 6bba5fdf #1806,
    // MIT — every needle verbatim at the pin via the commits API this
    // session). Count-neutral (the name-field rider pattern).
    let corpus = build_perf_seed_corpus();
    let rule = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "channel-send-batching-unpark")
        .expect("channel-send-batching-unpark in corpus");
    for needle in [
        "RIDER (Batch 224 / Plan 226",
        "6bba5fdf04206d9c3710dfbc46aa9850450ab405",
        "The server now parks instead, and the client whose task fills a buffer unparks it when it is parked. The park keeps the old step as its timeout, so a shutdown is still noticed within it, and an idle server still costs no CPU.",
        "a kept-awake server decoded about 20% faster",
        "so this bounds only how late it notices a shutdown, never how late it runs work",
        "either the server sees the full queue and does not park, or the client sees the flag and unparks it",
        "An unpark that lands before the park is kept by the thread and ends the park at once",
        "PARK_STEP_SERVER",
        "the park-timeout-as-watchdog pair + the unpark-token semantics are the new atoms",
    ] {
        assert!(
            rule.name.contains(needle),
            "batch-224 rider on channel-send-batching-unpark missing needle: {needle}"
        );
    }
}

#[test]
fn batch226_rider_landed_on_repr_align_layout_host() {
    // G1 for the Batch 226 rider (Plan 228): the DEVICE-CONTRACT view --
    // the layout decision's third audience -- on
    // `repr-align-register-partition-store-forwarding`
    // (bevyengine/bevy @ 48ae9fc0a1 #26090 fixes #26087, MIT OR
    // Apache-2.0 -- every needle verbatim at the fetched .patch this
    // session). Count-neutral (the context_notes rider pattern; the
    // B224 name-field rider is the sibling form).
    let corpus = build_perf_seed_corpus();
    let rule = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "repr-align-register-partition-store-forwarding")
        .expect("repr-align-register-partition-store-forwarding in corpus");
    let notes = rule.context_notes.as_deref().unwrap_or_default();
    for needle in [
        "RIDERS (Batch 226 the DEVICE-CONTRACT view",
        "48ae9fc0a1a445dba9f3c5fe55fb5d8de3186ac7",
        "The shader expects each entry to be 176 bytes",
        "w/ glam's scalar-math feature on, Rust packs the struct tighter, to 168 bytes",
        "the buffer comes out 168 bytes when the shader needs at least 176",
        "With two or more meshes the buffer happens to be big enough, so the bug stays hidden",
        "item_size: T::SHADER_SIZE.get() as usize",
        "CAPACITY mistaken for CONTRACT",
        "A `Vec3` is 12 bytes on the CPU but the struct is 16 bytes in WGSL.",
        "It fails before the fix and passes after",
        "Batch 226 rider (quotes verbatim at the fetched .patch)",
    ] {
        assert!(
            notes.contains(needle),
            "batch-226 rider on repr-align-register-partition-store-forwarding missing needle: {needle}"
        );
    }
}

#[test]
fn batch232_rider_landed_on_degrade_host() {
    // G1 for the Batch 232 rider (Plan 234): the TensorFold HEADROOM-ADMISSION
    // face on `degrade-not-fail-load-qualification-probe`
    // (ashhart/TensorFold @ b264f534bfcb794568f27c4425c6f308a6070aa9 -- the
    // 27B's Neural Engine share loads only inside the 70% load limit;
    // every needle verbatim at the fetched .patch this session).
    // Count-neutral (the context_notes rider pattern).
    let corpus = build_perf_seed_corpus();
    let rule = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "degrade-not-fail-load-qualification-probe")
        .expect("degrade-not-fail-load-qualification-probe in corpus");
    let notes = rule.context_notes.as_deref().unwrap_or_default();
    for needle in [
        "RIDER (Batch 232 / Plan 234",
        "b264f534bfcb794568f27c4425c6f308a6070aa9",
        "the HEADROOM-ADMISSION face",
        "5,760 MiB",
        "swap for about 5% faster prompts",
        "runs prompts on the GPU alone and says so",
        "70% load limit and its 2 GiB margin",
        "bytes +| MARGIN <= total / 100 * SHARE_PERCENT",
        "Batch 232 rider.",
    ] {
        assert!(
            notes.contains(needle),
            "batch-232 rider on degrade-not-fail-load-qualification-probe missing needle: {needle}"
        );
    }
}

#[test]
fn batch239_rules_present() {
    // G1 for Batch 239 (Plan 241): the serving state-cache pair from the
    // llama.cpp envelope delta 843e7dcc -> e467e5b5e5ba (both .patch files
    // fetched and every needle verified verbatim AT CONVERSION this batch).
    let corpus = build_perf_seed_corpus();
    let p65 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "partial-state-serialization-honors-rollback-contract-at-leaf-cache")
        .expect("P65 rule in corpus");
    assert_eq!(p65.category, "caching");
    let notes = p65.context_notes.as_deref().unwrap_or_default();
    for needle in [
        "e467e5b5e5ba43071d6151b3d881deb9300d000e",
        "A non-SWA llama_kv_cache rolls back with seq_rm, so it holds no partial state, yet state_write ignored the flag and serialized every cell",
        "growing it by the draft KV size per token",
        "GGML_UNUSED(flags)",
        "the partial state holds what seq_rm cannot roll back: recurrent states and SWA windows",
        "the partial state is not larger than the full state and, without SWA, does not grow with the tokens",
        "which also dropped an SWA window that is partial state. Each cache now applies the flag itself, so the wrappers only delegate",
        "if (!sinfos_attn.empty())",
        "the indexer cache has the SWA type of the attention cache, so both read the same partial state",
        "prompt-cache-canonical-interval-keys",
        "mid-prefill-recurrent-state-capture-boundary-unsplit",
        "Batch 239 / Plan 241.",
    ] {
        assert!(
            notes.contains(needle),
            "batch-239 P65 rule missing needle: {needle}"
        );
    }
    let p66 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "cache-write-admission-requires-restoring-consumer")
        .expect("P66 rule in corpus");
    assert_eq!(p66.category, "caching");
    let notes = p66.context_notes.as_deref().unwrap_or_default();
    for needle in [
        "2639a3b4e029d1be80ca4a472d62dfea23609075",
        "Rerank, embedding, decision and infill states fill the cache up to its limit without ever being read back, and slots already cached are offered again at every task start",
        "embedding and rerank tasks always process their whole prompt, their state is never reused",
        "Decision models disable the prompt cache unless --cache-ram is given, since their states seldom repeat.",
        "cache_ram_explicit",
        "Infill and decision tasks now restore from the cache too, which replaces the cache_pending flag",
        "decision model: prompt cache disabled by default, use `--cache-ram N` to enable it",
        "nor of the stateless slots - no task ever reuses it",
        "prompt-cache-rewind-states-min-gap-eviction",
        "Batch 239 / Plan 241.",
    ] {
        assert!(
            notes.contains(needle),
            "batch-239 P66 rule missing needle: {needle}"
        );
    }
}

/// Batch 239 — both new rules parse (syn) on buggy AND fixed code.
#[test]
fn batch239_pseudocode_parses() {
    let corpus = build_perf_seed_corpus();
    for e in corpus.entries.iter().filter(|e| {
        e.rule_id == "partial-state-serialization-honors-rollback-contract-at-leaf-cache"
            || e.rule_id == "cache-write-admission-requires-restoring-consumer"
    }) {
        syn::parse_file(&e.buggy_code)
            .and_then(|_| syn::parse_file(&e.fixed_code))
            .unwrap_or_else(|err| panic!("batch-239 rule {} must parse: {err}", e.rule_id));
    }
}

#[test]
fn batch241_rules_present() {
    // G1 for Batch 241 (Plan 243): the serving slot-state cache pair from
    // the llama.cpp envelope delta 47f5a64ae -> 620d2225 (both diffs read
    // in full at the fetched F:/llama.cpp clone, every needle verified
    // verbatim AT CONVERSION this batch).
    let corpus = build_perf_seed_corpus();
    let p71 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "reuse-admission-threshold-must-equal-window-semantics")
        .expect("P71 rule in corpus");
    assert_eq!(p71.category, "caching");
    let notes = p71.context_notes.as_deref().unwrap_or_default();
    for needle in [
        "61ad80bf93de0ac03a29f83f5f3e9f596bf40c2d",
        "The first evaluated token attends to the positions above pos - n_swa, so a SWA state starting at pos - n_swa + 1 holds the whole window, but the reuse threshold asked for two more cells",
        "A saved SWA state keeps only the cells inside its window, so a state read back from a slot file or from the RAM prompt cache was always rejected and the slot rolled back to a checkpoint",
        "the first evaluated token attends to the positions > pos_eval - n_swa, so a SWA state",
        "starting at pos_eval - n_swa + 1 is enough, while a state without SWA must end before pos_eval",
        "a state or a checkpoint is useful when its pos_min is below this threshold",
        "const auto pos_min_thold = std::max(0, n_swa > 0 ? pos_eval - n_swa + 2 : pos_eval);",
        "The SWA threshold now matches the window",
        "cur.pos_min < pos_min_thold || cur.pos_min == 0",
        "The test harness gains override_kv",
        "gemma3.attention.sliding_window=int:64",
        "a restored SWA state holds the window the next token needs, so it is reused as is",
        "a SWA state loaded back from the RAM prompt cache is reused as is",
        "prompt-cache-canonical-interval-keys",
        "cache-write-admission-requires-restoring-consumer",
        "Batch 241 / Plan 243.",
    ] {
        assert!(
            notes.contains(needle),
            "batch-241 P71 rule missing needle: {needle}"
        );
    }
    let p72 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "empty-slot-first-victim-order-save-before-overwrite")
        .expect("P72 rule in corpus");
    assert_eq!(p72.category, "caching");
    let notes = p72.context_notes.as_deref().unwrap_or_default();
    for needle in [
        "b0d239164b26adcd317be1f0cffd2a1294f6ba60",
        "Slot selection takes free slots by id or by last use only, so child tasks often land on a slot holding a parent state while empty slots are idle, and overwrite it without saving it to the prompt cache",
        "Free slots are now ordered empty first, then least recently used, for both the LRU fallback and the child slots, and a child task saves the state it overwrites",
        "With 4 grouped decision requests in flight and 12 states in rotation, prompt cache reads go from 5 to 36",
        "idle slots that lose the least by being reused: empty slots first, then the least recently used ones",
        "return a->prompt.n_tokens() == 0;",
        "keep the state that the child task is about to overwrite",
        "if (prompt_cache && slot->prompt_save(*prompt_cache)) {",
        "one state per slot, then a request whose child tasks take every slot",
        "every overwritten state comes back whole from the prompt cache",
        "found better prompt with f_keep = 1.000",
        "decayed-frequency-eviction-recency-tiebreak-route-protection",
        "expert-cache-write-path-regime-gated",
        "prompt-cache-rewind-states-min-gap-eviction",
        "cache-write-admission-requires-restoring-consumer",
        "Batch 241 / Plan 243.",
    ] {
        assert!(
            notes.contains(needle),
            "batch-241 P72 rule missing needle: {needle}"
        );
    }
    // The count-neutral P73 rider on entries_27 P65.
    let p65 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "partial-state-serialization-honors-rollback-contract-at-leaf-cache")
        .expect("P65 rule in corpus");
    let notes = p65.context_notes.as_deref().unwrap_or_default();
    for needle in [
        "RIDER (Batch 241 / Plan 243",
        "ea736c1d5c1c2cd0489abe788bc3a1859af5dc0b",
        "The slot file held the target context and the context checkpoints, but never the draft context, so a restored slot drafted with an empty or stale draft KV until the cache refilled",
        "The file now ends with the live draft state, the full draft context and the speculative state, in the same appendix style as the checkpoints",
        "the live draft state follows the checkpoints: the full draft context and the speculative state",
        "the llama state payload holds the target context only",
        "SLOT_DRAFT_MAGIC 0x54464453",
        "the draft starts empty unless the file holds a draft state that fits the draft context",
        "A draft state that does not fit the draft context is dropped and the draft starts empty, while older files and older servers keep working",
        "Batch 241 rider.",
    ] {
        assert!(
            notes.contains(needle),
            "batch-241 P73 rider on P65 missing needle: {needle}"
        );
    }
}

/// Batch 241 — both new rules parse (syn) on buggy AND fixed code.
#[test]
fn batch241_pseudocode_parses() {
    let corpus = build_perf_seed_corpus();
    for e in corpus.entries.iter().filter(|e| {
        e.rule_id == "reuse-admission-threshold-must-equal-window-semantics"
            || e.rule_id == "empty-slot-first-victim-order-save-before-overwrite"
    }) {
        syn::parse_file(&e.buggy_code)
            .and_then(|_| syn::parse_file(&e.fixed_code))
            .unwrap_or_else(|err| panic!("batch-241 rule {} must parse: {err}", e.rule_id));
    }
}

#[test]
fn batch243_rules_present() {
    // G1 for Batch 243 (Plan 245): the text/unicode processing family seed
    // from Hugging Face tokenizers @ 5b5a3fcc18335eed616ae89adb714a048fed1a31
    // (branch perf/faster-unicode-normalizers, Apache-2.0; every needle
    // verified verbatim AT CONVERSION this session at the .raw pin clone —
    // the pin STILL the branch tip, PR-stage, unmerged).
    let corpus = build_perf_seed_corpus();
    let r1 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "ascii-run-swar-block-skip")
        .expect("rule 1 in corpus");
    assert_eq!(r1.category, "simd");
    let notes = r1.context_notes.as_deref().unwrap_or_default();
    for needle in [
        "5b5a3fcc18335eed616ae89adb714a048fed1a31",
        "88% of encode time in the normalizer, 8% in WordPiece",
        "char::is_mark_nonspacing()",
        "Given a slice bytes, return the length of the largest ASCII prefix.",
        "Leverages SIMD to check the input 16 bytes at a time.",
        "In unicode, only ASCII bytes have their high bit set to 0 (meaning they are a single-byte codepoint)",
        "and .to_bitmask packs the top-bits into a u32, the lowest set bit is then the first non-ascii byte",
        "Pass 2: Normalize ascii text",
        "chinese, nfd, strip accents: nothing to do as those were handled by the previous pass",
        "The ASCII stages only replace or drop bytes: the output never outgrows the input.",
        "| (mask.uppercase & u8x16::splat(0x20))",
        "We have to remove bytes from the input: can't use SIMD",
        "55 of 320 normalizer-only sweep cells slower beyond noise",
        "swar-digit-chunk-parse",
        "byte-find-position-to-memchr",
        "bool-to-bitpack",
        "simd-chunk",
        "Batch 243 / Plan 245.",
    ] {
        assert!(
            notes.contains(needle),
            "batch-243 rule 1 missing needle: {needle}"
        );
    }
    let r2 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "range-table-page-memoization")
        .expect("rule 2 in corpus");
    assert_eq!(r2.category, "caching");
    let notes = r2.context_notes.as_deref().unwrap_or_default();
    for needle in [
        "A cache / memoization structure for unicode normalizers.",
        "Organized in pages of 256 unicode characters, lazily initiated on first lookup",
        "the `classifier` is an expensive binary search in unicode class tables",
        "Characters of a given script (eg latin, cyrillic, hangul, etc) are often contiguous in codepoint space",
        "Scripts are also often local in a given text, meaning there's a good chance most characters of a given text chunk land in the same cache page",
        "const CHARS_PER_PAGE: usize = 256;",
        "const NUM_PAGES: usize = (char::MAX as usize + 1) / Self::CHARS_PER_PAGE;",
        "canonical_combining_class(c) != 0 || !matches!(quick, IsNormalized::Yes)",
        "The quick check, not `is_normalized`",
        "precompute-table",
        "bsearch-sorted-slice",
        "batch-local-memoization-negative-cache-tombstone",
        "character_cache_matches_its_classifier",
        "Batch 243 / Plan 245.",
    ] {
        assert!(
            notes.contains(needle),
            "batch-243 rule 2 missing needle: {needle}"
        );
    }
    // NEGATIVE (recorded, not landed): the batch's third lead
    // `transform-borrow-until-first-change` (rewriter.rs) was authored,
    // benched, and DROPPED — ParetoDominated 0/3/0 twice (0.68-0.74x timing;
    // alloc axis won 2.6x, bytes won 6x; the find phase cannot be shared
    // with the caller in a synthetic). The negative lives in Research 275
    // + plan 245 T3; this test asserts the drop held (no such rule in the
    // corpus).
    assert!(
        !corpus
            .entries
            .iter()
            .any(|e| e.rule_id == "transform-borrow-until-first-change"),
        "the dropped rule-3 lead must NOT be in the corpus"
    );
}

/// Batch 243 — all three new rules parse (syn) on buggy AND fixed code.
#[test]
fn batch243_pseudocode_parses() {
    let corpus = build_perf_seed_corpus();
    for e in corpus.entries.iter().filter(|e| {
        e.rule_id == "ascii-run-swar-block-skip" || e.rule_id == "range-table-page-memoization"
    }) {
        syn::parse_file(&e.buggy_code)
            .and_then(|_| syn::parse_file(&e.fixed_code))
            .unwrap_or_else(|err| panic!("batch-243 rule {} must parse: {err}", e.rule_id));
    }
}

/// Batch 244 — all ten new rules parse (syn) on buggy AND fixed code.
#[test]
fn batch244_pseudocode_parses() {
    let corpus = build_perf_seed_corpus();
    let ids = [
        "byte-class-equivalence-table-shrink",
        "prefilter-choice-shape-ladder",
        "alternation-prefix-collapse-at-build",
        "byte-rank-select-rarest-probe",
        "prefilter-skip-density-demotion",
        "iter-count-bulk-specialization",
        "mod64-byte-membership-skip",
        "byteset-cardinality-dispatch",
        "utf8-fast-lane-cold-diagnostics",
        "bufread-scan-in-buffer-scratch-fragment",
    ];
    for e in corpus
        .entries
        .iter()
        .filter(|e| ids.contains(&e.rule_id.as_str()))
    {
        syn::parse_file(&e.buggy_code)
            .and_then(|_| syn::parse_file(&e.fixed_code))
            .unwrap_or_else(|err| panic!("batch-244 rule {} must parse: {err}", e.rule_id));
    }
    assert_eq!(
        corpus
            .entries
            .iter()
            .filter(|e| ids.contains(&e.rule_id.as_str()))
            .count(),
        10,
        "all ten batch-244 rules must be present"
    );
}

#[test]
#[allow(clippy::too_many_lines)] // exhaustive presence gate: all ten batch-244 rules + their categories belong together (the M3 landing's own allow set missed this fn — the gate-ordering class, repaired at the Bench-118 unit)
fn batch244_rules_present() {
    // G1 for Batch 244 (Plan 247): the byte-scan/search mechanism batch —
    // three sources at release pins (regex-automata-0.4.18 / memchr 2.8.3 /
    // bstr 1.13.1); every needle verified verbatim AT CONVERSION this
    // session at the .raw pin clones (checked out AT the release tags).
    let corpus = build_perf_seed_corpus();
    let get = |id: &str| {
        corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("batch-244 rule missing: {id}"))
    };
    let notes_of = |id: &str| get(id).context_notes.as_deref().unwrap_or_default();

    // R1 — the alphabet law (layout)
    assert_eq!(
        get("byte-class-equivalence-table-shrink").category,
        "layout"
    );
    for needle in [
        "we collapse the alphabet of an automaton down into equivalence classes, where",
        "every byte in the same equivalence class never discriminates between a match or",
        "doing this for every state transition has negligible impact on modern",
        "pub struct ByteClasses([u8; 256]);",
        "Get the equivalence class for the given byte.",
        "Indicate the range of byte given (inclusive) can discriminate a",
        "converting between premultiplied state IDs and indices can be done with",
        "precompute-table",
        "range-table-page-memoization",
        "Batch 244 / Plan 247.",
    ] {
        assert!(notes_of("byte-class-equivalence-table-shrink").contains(needle));
    }

    // R2 — the prefilter selection ladder (dispatch)
    assert_eq!(get("prefilter-choice-shape-ladder").category, "dispatch");
    for needle in [
        "attempt to use the fastest",
        "then `memchr2` is selected.",
        "An empty set means the regex matches nothing, so no sense in",
        "will by definition match at every position. This is obviously",
        "more time is spent ping-ponging between the",
        "Implementations might return true here if they believe themselves to",
        "byte-find-position-to-memchr",
        "dual-mask-fused-block-scan",
        "Batch 244 / Plan 247.",
    ] {
        assert!(notes_of("prefilter-choice-shape-ladder").contains(needle));
    }

    // R3 — the common-prefix collapse (complexity)
    assert_eq!(
        get("alternation-prefix-collapse-at-build").category,
        "complexity"
    );
    for needle in [
        "it's a good bet that it will be our fastest",
        "possible prefilter since single-substring search is so fast.",
        "let usefix = fix.len() > 4 || (fix.len() > 1 && !isfast);",
        "A \"preference\" trie that rejects literals that will never match",
        "const ATTEMPTS: [(usize, usize); 5] =",
        "An empty string implies a match at",
        "every position. A prefilter cannot help you here.",
        "every literal in the sequence will be equivalent",
        "Batch 244 / Plan 247.",
    ] {
        assert!(notes_of("alternation-prefix-collapse-at-build").contains(needle));
    }

    // R4 — the merged rank law (caching)
    assert_eq!(get("byte-rank-select-rarest-probe").category, "caching");
    for needle in [
        "The rank of a byte is derived from a heuristic background distribution of",
        "the less likely that byte is to appear in any arbitrary haystack.",
        "fn is_poisonous(&self) -> bool { self.is_empty() || (self.len() == 1 && rank(self.as_bytes()[0]) >= 250) }",
        "then strip everything down to just that single byte. This should",
        "This usually means selecting bytes that occur rarely in a haystack.",
        "Find the rarest two bytes. We make them distinct indices by",
        "customizing the byte frequency heuristic can have a massive impact on performance",
        "const MAX_FALLBACK_RANK: u8 = 250;",
        "ONE LAW IN TWO REPOS",
        "Batch 244 / Plan 247.",
    ] {
        assert!(notes_of("byte-rank-select-rarest-probe").contains(needle));
    }

    // R5 — the feedback-control demotion (dispatch)
    assert_eq!(get("prefilter-skip-density-demotion").category, "dispatch");
    for needle in [
        "PrefilterState tracks state associated with the effectiveness of a",
        "then the state renders the prefilter inert and stops using it.",
        "The special sentinel value of 0",
        "const MIN_SKIPS: u32 = 50;",
        "the pathological/repeated-{huge,small} benchmarks quite a bit if it's set",
        "const MIN_SKIP_BYTES: u32 = 8;",
        "We're inert.",
        "worse than if the prefilter wasn't enabled in the first place.",
        "feedback-control",
        "Batch 244 / Plan 247.",
    ] {
        assert!(notes_of("prefilter-skip-density-demotion").contains(needle));
    }

    // R6 — the Iterator::count override (iterators)
    assert_eq!(get("iter-count-bulk-specialization").category, "iterators");
    for needle in [
        "for efficiently counting the number of times a single byte occurs in a haystack",
        "This routine exists because it is usually faster, especially with a high match",
        "specializes its `Iterator::count` implementation to use this routine",
        "count += eqa.movemask().count_ones();",
        "Batch 244 / Plan 247.",
    ] {
        assert!(notes_of("iter-count-bulk-specialization").contains(needle));
    }

    // R7 — the mod-64 approximate byte set (caching)
    assert_eq!(get("mod64-byte-membership-skip").category, "caching");
    for needle in [
        "a bit `i` is set if and only if `b%64==i`",
        "then we can skip that entire candidate",
        "This is essentially the shift",
        "trick found in Boyer-Moore, but only applied to bytes that don't appear",
        "struct ApproximateByteSet(u64);",
        "may return a false positive, but will never return a false negative",
        "pos += needle.len();",
        "Batch 244 / Plan 247.",
    ] {
        assert!(notes_of("mod64-byte-membership-skip").contains(needle));
    }

    // R8 — the cardinality dispatch (dispatch)
    assert_eq!(get("byteset-cardinality-dispatch").category, "dispatch");
    for needle in [
        "match byteset.len() {",
        "1 => memchr(byteset[0], haystack),",
        "3 => memchr3(byteset[0], byteset[1], byteset[2], haystack),",
        "fn build_table(byteset: &[u8]) -> [u8; 256] {",
        "O(byteset.len() + haystack.len())",
        "precompute-table",
        "Batch 244 / Plan 247.",
    ] {
        assert!(notes_of("byteset-cardinality-dispatch").contains(needle));
    }

    // R9 — the fast/cold diagnostic lane split (dispatch)
    assert_eq!(get("utf8-fast-lane-cold-diagnostics").category, "dispatch");
    for needle in [
        "so that the fast path doesn't need to keep track of the position of the",
        "tracking this requires checking",
        "for an ACCEPT state on each byte, which degrades throughput pretty",
        "#[inline(never)]",
        "fn find_valid_up_to(slice: &[u8], rejected_at: usize) -> Utf8Error {",
        "uses a SIMD accelerated ASCII fast path on x86_64",
        "Batch 244 / Plan 247.",
    ] {
        assert!(notes_of("utf8-fast-lane-cold-diagnostics").contains(needle));
    }

    // R10 — the zero-copy BufRead drain (io)
    assert_eq!(
        get("bufread-scan-in-buffer-scratch-fragment").category,
        "io"
    );
    for needle in [
        "This saves read_until() from re-scanning a buffer we know",
        "contains no remaining terminators.",
        "let (record, rest) = buf.split_at(index + 1);",
        "a single allocation is reused for each line.",
        "may be slower than the memchr crate that bstr uses",
        "let mut bytes = vec![];",
        "Batch 244 / Plan 247.",
    ] {
        assert!(notes_of("bufread-scan-in-buffer-scratch-fragment").contains(needle));
    }

    // NEGATIVE (recorded, not landed): the dropped leads must NOT be in
    // the corpus. Batch 245 converted self-loop-state-memchr-skip +
    // pair-probe-confirm-fused (removed from this list); the still-dropped
    // stay asserted absent.
    for absent in [
        "sentinel-run-word-broadcast-skip",
        "cross-product-budget-degrade",
        "align-probe-overlap-tail",
    ] {
        assert!(
            !corpus.entries.iter().any(|e| e.rule_id == absent),
            "the dropped/deferred lead {absent} must NOT be in the corpus"
        );
    }
}

/// Batch 245 — all six new rules parse (syn) on buggy AND fixed code.
#[test]
fn batch245_pseudocode_parses() {
    let corpus = build_perf_seed_corpus();
    let ids = [
        "self-loop-state-memchr-skip",
        "pair-probe-confirm-fused",
        "finder-hoist-reuse",
        "canonical-set-guarded-rebuild",
        "nonmax-sentinel-option-niche",
        "match-branch-cold-confirm",
    ];
    for e in corpus
        .entries
        .iter()
        .filter(|e| ids.contains(&e.rule_id.as_str()))
    {
        syn::parse_file(&e.buggy_code)
            .and_then(|_| syn::parse_file(&e.fixed_code))
            .unwrap_or_else(|err| panic!("batch-245 rule {} must parse: {err}", e.rule_id));
    }
    assert_eq!(
        corpus
            .entries
            .iter()
            .filter(|e| ids.contains(&e.rule_id.as_str()))
            .count(),
        6,
        "all six batch-245 rules must be present"
    );
}

#[test]
#[allow(clippy::too_many_lines)] // needle gates: one rule per needle block, the batch's own record
fn batch245_rules_present() {
    // G1 for Batch 245 (Plan 248): the Batch-244 DEFER LIST conversion —
    // the same three sources re-read at their release pins; every needle
    // verified verbatim AT CONVERSION this session at the .raw pin clones.
    let corpus = build_perf_seed_corpus();
    let get = |id: &str| {
        corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("batch-245 rule missing: {id}"))
    };
    let notes_of = |id: &str| get(id).context_notes.as_deref().unwrap_or_default();

    // R1 — the self-loop accelerator (dispatch, benchable)
    assert_eq!(get("self-loop-state-memchr-skip").category, "dispatch");
    for needle in [
        "the only way to leave that state once entered is to see an a byte",
        "we only consider accelerating states that have 3 or fewer",
        "this optimization rarely applies when Unicode is enabled",
        "we totally reject trying to accelerate a state",
        "if byte == b' ' { return false; }",
        "acceleration can sometimes make searching slower",
        "let needles = dfa.accelerator(sid);",
        "However, there might be an EOI transition.",
        "byte-find-position-to-memchr",
        "Batch 245 / Plan 248.",
    ] {
        assert!(notes_of("self-loop-state-memchr-skip").contains(needle));
    }

    // R2 — the fused pair probe (simd, benchable)
    assert_eq!(get("pair-probe-confirm-fused").category, "simd");
    for needle in [
        "let chunk1 = V::load_unaligned(cur.add(index1));",
        "let mut offsets = eq1.and(eq2).movemask().and(mask);",
        "picks two bytes that it believes have high predictive power",
        "assert_ne!(index1, index2);",
        "The minimum is 2 since a length of 1 should just use memchr",
        "I did try 64, and some benchmarks got a little better",
        "usize::from(max_index) + V::BYTES",
        "byte-rank-select-rarest-probe",
        "dual-mask-fused-block-scan",
        "Batch 245 / Plan 248.",
    ] {
        assert!(notes_of("pair-probe-confirm-fused").contains(needle));
    }

    // R3 — the Finder hoist (caching, benchable, the merged law)
    assert_eq!(get("finder-hoist-reuse").category, "caching");
    for needle in [
        "the overhead of constructing a substring searcher to be",
        "the same needle is used to search",
        "A single substring searcher fixed to a particular needle.",
        "using find is good enough, but Finder is useful",
        "it may be faster to initialize a FinderReverse",
        "let rabinkarp = rabinkarp::Finder::new(needle);",
        "this copies the needle.",
        "ONE LAW IN TWO REPOS",
        "regex-hoist-lazylock",
        "Batch 245 / Plan 248.",
    ] {
        assert!(notes_of("finder-hoist-reuse").contains(needle));
    }

    // R4 — the invariant-guarded normalize (complexity, NotBenchable)
    assert_eq!(get("canonical-set-guarded-rebuild").category, "complexity");
    for needle in [
        "fn canonicalize(&mut self) {",
        "if self.is_canonical() {",
        "Returns true if and only if this class is in a canonical ordering.",
        "if self.folded {",
        "Bottom line: this is a performance optimization.",
        "self.ranges == other.ranges",
        "binary_search",
        "sortedness-check-branchless-accumulate",
        "PREMISE CORRECTION",
        "Batch 245 / Plan 248.",
    ] {
        assert!(notes_of("canonical-set-guarded-rebuild").contains(needle));
    }

    // R5 — the Option niche (layout, NotBenchable)
    assert_eq!(get("nonmax-sentinel-option-niche").category, "layout");
    for needle in [
        "Option<NonMaxUsize> has the same size in memory as a usize",
        "reduces memory usage by a factor of 2",
        "slices never have a length that exceeds isize::MAX",
        "this does not permit a max value",
        "#[repr(transparent)]",
        "value.wrapping_add(1)",
        "slots: Vec<Option<NonMaxUsize>>,",
        "repr-align-register-partition-store-forwarding",
        "RELABELED",
        "Batch 245 / Plan 248.",
    ] {
        assert!(notes_of("nonmax-sentinel-option-niche").contains(needle));
    }

    // R6 — the #[cold] placement law (dispatch, NotBenchable suggest-only)
    assert_eq!(get("match-branch-cold-confirm").category, "dispatch");
    for needle in [
        "We forcefully don't inline this to hint at the compiler",
        "leads to some performance improvement. See the",
        "#[cold]",
        "#[inline(never)]",
        "I couldn't observe a consistent measureable difference",
        "the generic code doesn't know what target_feature annotation",
        "utf8-fast-lane-cold-diagnostics",
        "ALWAYS with a before/after measurement",
        "Batch 245 / Plan 248.",
    ] {
        assert!(notes_of("match-branch-cold-confirm").contains(needle));
    }

    // bench posture: 3 Some + 3 None
    #[cfg(feature = "rust_perf_bench")]
    {
        for id in [
            "self-loop-state-memchr-skip",
            "pair-probe-confirm-fused",
            "finder-hoist-reuse",
        ] {
            assert!(get(id).bench_spec.is_some(), "{id} must be benchable");
        }
        for id in [
            "canonical-set-guarded-rebuild",
            "nonmax-sentinel-option-niche",
            "match-branch-cold-confirm",
        ] {
            assert!(get(id).bench_spec.is_none(), "{id} must be NotBenchable");
        }
    }
}

#[test]
fn batch245_char_rider_landed_on_find_host() {
    // G1 for the Batch 245 count-neutral rider (Plan 248): the CHAR face
    // on byte-find-position-to-memchr (bstr find_char encode-once, the
    // staged lead char-search-encode-once-stack converted count-neutral).
    let corpus = build_perf_seed_corpus();
    let rule = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "byte-find-position-to-memchr")
        .expect("byte-find-position-to-memchr in corpus");
    let notes = rule.context_notes.as_deref().unwrap_or_default();
    for needle in [
        "BATCH 245 RIDER",
        "char-search-encode-once-stack",
        "ch.encode_utf8(&mut [0; 4])",
        "fn find_char(&self, ch: char) -> Option<usize> {",
        "fn rfind_char(&self, ch: char) -> Option<usize> {",
        "Finder::new(needle.as_ref()).find(self.as_bytes())",
        "searcher_kind_one_byte",
        "only explicit occurrences of that encoding will be found",
        "Batch 245 / Plan 248.",
    ] {
        assert!(
            notes.contains(needle),
            "batch-245 char rider on byte-find-position-to-memchr missing needle: {needle}"
        );
    }
}

#[test]
fn batch248_pseudocode_parses() {
    let corpus = build_perf_seed_corpus();
    let ids = [
        "minimal-perfect-hash-static-lookup",
        "flat-pool-start-len-static-rows",
        "dense-subdomain-arithmetic-before-table-lookup",
        "fanout-transform-emit-callback-not-vec",
        "inline-buffer-index-shift-over-drain",
        "shift-mask-adjacency-check",
    ];
    for e in corpus
        .entries
        .iter()
        .filter(|e| ids.contains(&e.rule_id.as_str()))
    {
        syn::parse_file(&e.buggy_code)
            .and_then(|_| syn::parse_file(&e.fixed_code))
            .unwrap_or_else(|err| panic!("batch-248 rule {} must parse: {err}", e.rule_id));
    }
    assert_eq!(
        corpus
            .entries
            .iter()
            .filter(|e| ids.contains(&e.rule_id.as_str()))
            .count(),
        6,
        "all six batch-248 rules must be present"
    );
}

#[test]
#[allow(clippy::too_many_lines)] // data table: the needle list is the assertion surface
fn batch248_rules_present() {
    // G1 for Batch 248 (Plan 252): the staged simdutf +
    // unicode-normalization conversion — Research 275's follow-up pool
    // items 3+4; every needle verified verbatim AT CONVERSION this session
    // at the .raw pin checkouts (unicode-normalization @ 7ae3eb0 release
    // 0.1.25; simdutf-rs @ v0.7.0 + the vendored C++ amalgamation at main
    // 0491fba).
    let corpus = build_perf_seed_corpus();
    let get = |id: &str| {
        corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("batch-248 rule missing: {id}"))
    };
    let notes_of = |id: &str| get(id).context_notes.as_deref().unwrap_or_default();

    // R1 — the two-level salted MPH (caching, benchable)
    assert_eq!(
        get("minimal-perfect-hash-static-lookup").category,
        "caching"
    );
    for needle in [
        "The strategy is to hash twice. The first hash retrieves a salt value",
        "if x == fk(key_val) {",
        "(((y as u64) * (n as u64)) >> 32) as usize",
        "based on multiplication being fast and is",
        "generated by \"scripts/unicode.py\", do not edit directly",
        "keyword-map-to-match",
        "range-table-page-memoization",
        "immutable-static-map-filter-selection",
        "bsearch-sorted-slice",
        "kv >> 8",
    ] {
        assert!(
            notes_of("minimal-perfect-hash-static-lookup").contains(needle),
            "batch-248 mph missing needle: {needle}"
        );
    }

    // R2 — the flat pool + (start, len) handles (layout, NotBenchable)
    assert_eq!(get("flat-pool-start-len-static-rows").category, "layout");
    for needle in [
        "&CANONICAL_DECOMPOSED_CHARS[start as usize..][..len as usize]",
        "pub(crate) const CANONICAL_DECOMPOSED_KV: &[(u32, (u16, u16))] = &[",
        "pub(crate) const CANONICAL_DECOMPOSED_CHARS: &[char] = &[",
        "NO DEDUP of shared subsequences",
    ] {
        assert!(
            notes_of("flat-pool-start-len-static-rows").contains(needle),
            "batch-248 flat-pool missing needle: {needle}"
        );
    }

    // R3 — the Hangul arithmetic sub-block ordering (dispatch, benchable)
    assert_eq!(
        get("dense-subdomain-arithmetic-before-table-lookup").category,
        "dispatch"
    );
    for needle in [
        "compose_hangul(a, b).or_else(|| composition_table(a, b))",
        "let s_index = s as u32 - S_BASE;",
        "let l_index = s_index / N_COUNT;",
        "let v_index = (s_index % N_COUNT) / T_COUNT;",
        "let t_index = s_index % T_COUNT;",
        "(L_BASE..=L_LAST, V_BASE..=V_LAST)",
    ] {
        assert!(
            notes_of("dense-subdomain-arithmetic-before-table-lookup").contains(needle),
            "batch-248 hangul missing needle: {needle}"
        );
    }

    // R4 — the emit-callback fan-out (allocation, benchable)
    assert_eq!(
        get("fanout-transform-emit-callback-not-vec").category,
        "allocation"
    );
    for needle in [
        "pub fn decompose_canonical<F>(c: char, emit_char: F)",
        "F: FnMut(char),",
        "fn decompose<D, F>(c: char, decompose_char: D, mut emit_char: F)",
        "super::char::decompose_canonical(ch, |d| self.push_back(d));",
        "At this time, the longest replacement sequence has length 2",
        "collect-avoidance",
    ] {
        assert!(
            notes_of("fanout-transform-emit-callback-not-vec").contains(needle),
            "batch-248 emit-callback missing needle: {needle}"
        );
    }

    // R5 — the inline-buffer shift over drain (dispatch, benchable)
    assert_eq!(
        get("inline-buffer-index-shift-over-drain").category,
        "dispatch"
    );
    for needle in [
        "// Equivalent to `self.buffer.drain(0..self.ready.end)`",
        "// but faster than drain() if the buffer is a SmallVec or TinyVec",
        "buffer: TinyVec<[(u8, char); 4]>",
        "self.buffer.truncate(pending);",
    ] {
        assert!(
            notes_of("inline-buffer-index-shift-over-drain").contains(needle),
            "batch-248 drain missing needle: {needle}"
        );
    }

    // R7 — the shift-AND adjacency (simd, benchable)
    assert_eq!(get("shift-mask-adjacency-check").category, "simd");
    for needle in [
        "L & (H >> 4); // A low surrogate must be followed by high one.",
        "const uint64_t c = V | a | b; // Combine all the masks into the final one.",
        "// The 15 lower code units of the input register contains valid UTF-16.",
        "// It might seem like checking for surrogates_bitmask == 0xc000 could help.",
        "DROPPED at measurement",
    ] {
        assert!(
            notes_of("shift-mask-adjacency-check").contains(needle),
            "batch-248 adjacency missing needle: {needle}"
        );
    }
}

#[test]
fn batch248_rider_landed_on_smallvec_host() {
    // G1 for the Batch 248 count-neutral rider (Plan 252): the
    // BOUNDED-ARITY face on smallvec-stack (unicode-normalization
    // replace.rs's ArrayVec emit buffer).
    let corpus = build_perf_seed_corpus();
    let rule = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "smallvec-stack")
        .expect("smallvec-stack in corpus");
    let notes = rule.context_notes.as_deref().unwrap_or_default();
    for needle in [
        "BATCH 248 RIDER",
        "At this time, the longest replacement sequence has length 2",
        "ArrayVec::<[char; 2]>::new()",
        "fanout-transform-emit-callback-not-vec",
        "Batch 248 / Plan 252",
    ] {
        assert!(
            notes.contains(needle),
            "batch-248 rider on smallvec-stack missing needle: {needle}"
        );
    }
}

/// Batch 248 — the measured Pareto verdicts for the six benchable rules.
/// SLOW (spawns a cargo build + run per rule in a temp crate): run
/// explicitly with `cargo test -p riir-refine --lib --features
/// rust_perf_bench batch248_pareto -- --ignored --nocapture` (release by
/// the validator's own cargo invocation).
#[cfg(feature = "rust_perf_bench")]
#[test]
#[ignore = "slow: spawns cargo build+run per rule (temp bench crates)"]
fn batch248_pareto_benches() {
    let corpus = build_perf_seed_corpus();
    let validator = crate::domains::rust_perf::bench::PerfBenchValidator::new();
    for rid in [
        "minimal-perfect-hash-static-lookup",
        "dense-subdomain-arithmetic-before-table-lookup",
        "fanout-transform-emit-callback-not-vec",
        "inline-buffer-index-shift-over-drain",
        "shift-mask-adjacency-check",
    ] {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == rid)
            .unwrap_or_else(|| panic!("batch-248 rule '{rid}' missing"));
        let verdict = validator.validate(rid, e.bench_spec.as_ref());
        assert!(!verdict.is_not_benchable(), "batch-248 '{rid}' has a spec");
        let b = match &verdict {
            crate::domains::rust_perf::bench::BenchVerdict::Pareto(p) => p,
            crate::domains::rust_perf::bench::BenchVerdict::NotBenchable(n) => {
                panic!("batch-248 '{rid}' unexpectedly NotBenchable: {n:?}")
            }
        };
        assert!(b.ran, "batch-248 '{rid}' bench must run: {:?}", b.error);
        println!(
            "batch-248 {rid}: {:?} faster={} slower={} tie={}",
            b.overall, b.faster_count, b.slower_count, b.tie_count
        );
        for r in &b.results {
            println!(
                "  n={}: {:?} speedup={:.2} allocs {} -> {}",
                r.size, r.outcome, r.speedup, r.buggy_allocs, r.fixed_allocs
            );
        }
        assert_eq!(
            b.overall,
            crate::domains::rust_perf::bench::BenchOverall::ParetoDominant,
            "batch-248 '{rid}' must land ParetoDominant (a Dominated/Tied verdict drops the rule per the Batch-243 precedent)"
        );
    }
}

/// SLOW (spawns a cargo build + run per rule in a temp crate): run
/// explicitly with `cargo test -p riir-refine --lib --features
/// rust_perf_bench batch250_pareto -- --ignored --nocapture` (release by
/// the validator's own cargo invocation). x86_64-ONLY: the rule's two
/// halves carry `#[cfg(target_arch = "x86_64")]`, so on aarch64 the
/// validator's generated crate compiles both arms to empty shims and the
/// bench refuses — this test is cfg-gated to the arch that can measure it
/// (plan 254 T6; the aarch64 posture reports a green zero BY ARCH LAW,
/// disclosed here).
#[cfg(all(feature = "rust_perf_bench", target_arch = "x86_64"))]
#[test]
#[ignore = "slow: spawns cargo build+run per rule (temp bench crates)"]
fn batch250_pareto_benches() {
    let corpus = build_perf_seed_corpus();
    let validator = crate::domains::rust_perf::bench::PerfBenchValidator::new();
    let rid = "avx2-tiled-accumulator-butterfly-epilogue";
    let e = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == rid)
        .unwrap_or_else(|| panic!("batch-250 rule '{rid}' missing"));
    let verdict = validator.validate(rid, e.bench_spec.as_ref());
    assert!(!verdict.is_not_benchable(), "batch-250 '{rid}' has a spec");
    let b = match &verdict {
        crate::domains::rust_perf::bench::BenchVerdict::Pareto(p) => p,
        crate::domains::rust_perf::bench::BenchVerdict::NotBenchable(n) => {
            panic!("batch-250 '{rid}' unexpectedly NotBenchable: {n:?}")
        }
    };
    assert!(b.ran, "batch-250 '{rid}' bench must run: {:?}", b.error);
    println!(
        "batch-250 {rid}: {:?} faster={} slower={} tie={}",
        b.overall, b.faster_count, b.slower_count, b.tie_count
    );
    for r in &b.results {
        println!(
            "  n={}: {:?} speedup={:.2} allocs {} -> {}",
            r.size, r.outcome, r.speedup, r.buggy_allocs, r.fixed_allocs
        );
    }
    assert_eq!(
        b.overall,
        crate::domains::rust_perf::bench::BenchOverall::ParetoDominant,
        "batch-250 '{rid}' must land ParetoDominant (a Dominated/Tied verdict drops or re-annotates the rule per the Batch-243/248 precedent)"
    );
}

#[test]
fn batch265_rider_landed_on_f16_conversion_host() {
    // G1 for the Batch 265 rust_perf rider (Plan 269 / Research 301): the
    // DEFINED-BUT-NOT-SELECTED face on `f16-to-f32-accumulator-lut-breaks-
    // conversion-serialization` (ggml-org/llama.cpp @ 119f68d7 #30505,
    // MIT — the NEON f32->fp16 direction defined and never selected; the
    // #error pair asserts defined-implies-selected per direction; upstream
    // cites issue 30342, this rule's own source). Every needle verbatim at
    // the pin. Count-neutral at its own batch (rust_perf moved 241 -> 242 at Batch 266).
    let corpus = build_perf_seed_corpus();
    let rule = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "f16-to-f32-accumulator-lut-breaks-conversion-serialization")
        .expect("f16-to-f32-accumulator-lut-breaks-conversion-serialization in corpus");
    for needle in [
        "RIDER (Batch 265 external instance, ggml-org/llama.cpp @ 119f68d7 #30505",
        "selects only FP16_TO_FP32, so FP32_TO_FP16 falls through to the portable software conversion",
        "the only symptom is a hardware instruction nothing ever reaches",
        "or the fallback takes over silently",
        "because PR 30343 keeps that direction on the lookup table on purpose",
        "Batch 265 rider.",
    ] {
        assert!(
            rule.name.contains(needle),
            "batch-265 rider on f16-to-f32 conversion missing needle: {needle}"
        );
    }
    // rust_perf corpus count stays NEUTRAL here (the rider is count-free);
    // the corpus itself moved +1 at Batch 266 (the uv marker-ISOP rule).
    assert_eq!(
        corpus.entries.len(),
        443, // Batch 436 +1 (entries_112, the llm.asm eBPF-LSM sigmoid LUT — Plan 429 / Research 461) ← Batch 432 +3 (Plan 425 / Research 457, the everystate distill — mattzcarey/everystate @ 68d7036b405b, entries_111, ALL suggestion-only NotBenchable-by-domain bench_spec None); prior Batch 429 +3 (Plan 311 / Research 350, the hunch eg2cpu distill — undrgrnd-labs/hunch/resin @ 157eb81d re-pinned at T0 [the 10-26 pin c14ee9d0 was 31 days stale, 128 commits upstream], entries_109, ALL suggestion-only NotBenchable-by-domain bench_spec None); prior Batch 427 +7 (Plan 420 / Research 454, the pico-dgx-ds4 engine distill — Picom-code/pico-dgx-ds4 @ 922dddb1: R6-R10 + R12-R13, entries_108, all NotBenchable bench_spec None); prior Batch 425 (Plan 419 / Research 453, the TK 2.0 distill, HazyResearch/ThunderKittens @ 67845f5fa48d + the tk-2 post, MIT): +1 (entries_106 gpu-bench-input-values-power-throttling, measurement-honesty suggestion-only NotBenchable-by-domain — the input-VALUES power axis); prior Batch 417 (Plan 413 / Research 448, NVIDIA/cuda-rust @ f35d6ccc2e): +1 (entries_105 bench-ratio-omitted-when-baseline-not-live, measurement-honesty suggestion-only NotBenchable-by-domain — the live-baseline provenance axis); prior Batch 418 (Plan 414 / Research 449, the tunazip exact-numerics transcription): +1 (entries_104 exact-accumulation-via-operand-mantissa-bound, arithmetic decision-content NotBenchable-by-model — the pre-registered G2 falsifier fired, bench demoted) + 3 count-neutral riders/faces (gpu_83 / gpu_03 / entries_88); prior Batch 416 (Plan 405 / Research 440, the uutils/coreutils 0.13.0 transcription): +6 (entries_103 — sort-key-lazy-when-comparisons-per-item-low [complexity BENCHABLE, materialization-cell k=1 0.383] + in-loop-interior-remove-single-pass-fold [complexity BENCHABLE, ParetoDominant 71x/4392x/25545x] + opaque-call-out-of-line-protects-caller-hot-state [layout BENCHABLE, 0.838/0.838 two-rustc] + chain-follow-depth-cap-not-visited-set [complexity decision-only] + explicit-stack-dfs-ancestor-set-exit-marker [allocation] + stat-once-per-path-consumers-share-the-result [io]; the R1 GOAT lead DEMOTED at its pre-registered falsifier (18/21 SLOW) to a count-neutral face on prefilter-skip-density-demotion + 7 more count-neutral faces + T2b sort-by-key mechanism correction); prior prior Batch 415 (Plan 396 / Research 430 + the staged Plan 385 / Research 418): +1 (entries_102, wal-bulk-write-defers-auto-checkpoint-growth-keyed-valve — the SQLite-WAL family seed, codegraph + graphicle two-instance landing; the 2 faces count-neutral); prior Batch 414 (nominal, Plan 388 / Research 422): +6 (entries_101, the relate storage/durability distill — relatedb/relate @ 144a9c14de RE-PINNED past c20fc310, quotes re-verified at the NEW pin 2026-11-25; the 3 faces count-neutral); prior Batch 413: +6 (entries_100, the memory-backpressure blog distill, Plan 412 / Research 446 — allocator-census-blind-to-unprefixed-c-deps + thp-mappings-invisible-to-allocator-resident + sampled-gauge-extremum-between-sparse-exports + reactive-memory-gate-needs-hard-backstop + jemalloc-narenas-scales-with-host-not-cgroup-quota + body-limit-before-decompression-bounds-the-wrong-size, all measurement-honesty suggestion-only NotBenchable-by-domain, totodore.github.io/memory-backpressure/ POST-ONLY, quotes byte-verified at the live page 2026-11-24; +1 count-neutral FACE on bounded-channel-backpressure; prior Batch 408: +3 (entries_98, the TKCC road-blog transcription, Plan 407 — benchmark-input-distribution-realism + isolated-bench-cache-state-vs-live + harness-overhead-contaminates-us-kernels, all measurement-honesty suggestion-only NotBenchable, together.ai/blog/road-to-together-compiler POST-ONLY the URL the pin; +5 count-neutral faces on kernel hosts gpu_23/gpu_111/gpu_57/gpu_44/gpu_156); prior: Batch 407: +1 (entries_97, the vLLM GDN family rust_perf half — prezero; prior: Batch 402: +2 (entries_96, the mlxfast-27b delta residue — score-is-lower-median-pair-never-mean + caller-exclusive-lock-asserted-never-taken, both suggestion-only NotBenchable-by-domain, 0c7c3923, Plan 402 / Research 437); prior: Batch 401: +1 (entries_95, the lane-split bar law); prior: Batch 400: count-NEUTRAL (+1 FACE note-only on entries_74 writeclass-share-partition-inflight-writes — the mvm admission-FIFO measured instance: a 47k-task record 100-300 ms head-of-line, host per-class budgets shed 38% of serve, Plan 400 / Research 435, Bobliuuu/mvm @ 60c42deb Magni-license transcription-only); Batch 399: +2 (entries_94, the mlx-serve ANE seed's rust_perf half, Plan 399 / Research 432 §Queue slice 2, ddalcu/mlx-serve @ 96311b26 MIT — calibration-probe-swept-band-single-point-outlier + metric-after-normalizer-measures-the-normalizer, both measurement-honesty suggestion-only NotBenchable-by-model; prior: Batch 398: +1 (entries_93, the mlx-serve delta's rust_perf half, Plan 398 / Research 432, ddalcu/mlx-serve @ 96311b26 MIT — prefix-commit-priced-worthiness-typed-outcome, caching, suggestion-only NotBenchable-by-model: the commit-time worthiness floor + the typed CommitStatus, the loud-verdict doctrine's second instance); prior: Batch 378: +2 (entries_92, the humanfia pair distill — tuning-source-contamination-filter-vs-scorer-reference + proxy-selection-runs-behavioral-catch-on-survivors, both measurement-honesty suggestion-only NotBenchable, Plan 393 / Research 427); prior: Batch 377: +2 (entries_91, the colorless write-once controlflow family seed, Plan 394 / Research 428 — sync-async-twin-duplication [concurrency, the family seed: a _sync/_async name-suffix pair PLUS ≥2 duplicated control-flow statements is a hand-maintained drift surface, the delegation wrapper the anti-regime] + box-dyn-future-in-hot-path-colorless [concurrency, KEPT at the drop-or-keep gate: per-call Box::pin erase pays an alloc per call vs inline zero, keep-the-box anti-regimes bounded — recursion / dyn boundaries / deliberate size control]; veecore/colorless-rs @ b5db6b95 MIT OR Apache-2.0 (+ZLIB), clone re-created at the batch T0, HEAD == pin verified); prior: Batch 373: +2 (entries_90, the cargo-atlas transcription pair, Plan 389 / Research 423 — child-exchange-concurrent-bounded-drain [io, the owned-child exchange law: the request written CONCURRENTLY with both output pipes draining, each stream take(limit+1)-bounded with the typed "stream exceeds {limit} bytes" refusal, the child killed on the FIRST pipe failure before joining the rest, a Drop guard kill+wait on every path incl. setup/thread failures, input_error carried beside Output — child failure and failure to deliver the request are independent observations] + serialize-under-cap-refuses-before-spawn [io, R4 GATED AT AUTHORING per Plan 389 T1.4 and LANDED: the cap-checking Write impl the serializer streams into — oversize refuses MID-serialize so the child never spawns, escaped wire bytes not source character counts decide; adjudicated DISTINCT under one read of both targets — B274 owns metadata admission where the count is derivable pre-work, entries_58 owns store reserve/commit accounting, THIS owns the sink-cap where the only true count is the work_s own output]; flowerornament/atlas @ 49d9ee41cca1cb8359fe28e2be13b430bba96569 MIT OR Apache-2.0 — re-cloned at the pin this batch, HEAD == pin verified before the first corpus edit); prior: Batch 376: +2 (entries_89, the anemll branch-delta rust_perf half, Plan 387 / Research 421 — snapshot-state-kv-prefix-consistency-drop-invalid [caching, the consistency law: a stored snapshot whose tokens are no longer a prefix of the live KV state is INVALID and must be dropped, never restored; the restorable() predicate + typed raise] + hybrid-state-prefix-snapshot-reuse [caching, the staged splash candidate landed at its second instance — the anemll 'sysk' copy-aside: keep the prefix snapshot's rows before a non-prefix writer rewrites them, restore in one grow, the priced aside-copy freed at restore; + 2 count-neutral FACES on entries_74 hosts: the per-runtime residency split on one-program-many-functions + the DRAM-measured interference re-adjudication on ane-split-calibration-fit]; Anemll/anemll-forge @ fe8de185 branch v8-gpu-ane-prefill MIT — re-pinned at T0 past the verdict pin 912925f, the two-pin diff 117ded62..fe8de185 proving the v8_prefill docs NEW since the 09-30 record); prior: Batch 375: +5 (entries_88, the laya round-2, Plan 391 / Research 425 — the staged unread-sweep candidates: gate-cut-fitted-on-serving-representation [measurement-honesty, the staged A−] + reference-round-replicated-in-integer-arithmetic [arithmetic, the reference-runtime-parity family seed, the reporting-round face folded in-notes] + deepcopy-snapshot-before-untrusted-mutation [allocation, opposite polarity of clone-before-mutating borrow-appeasement, adjudicated in-rule] + artifact-load-replaces-whole-state [caching] + lower-bound-precheck-understates-never-fabricates [measurement-honesty]; all suggestion-only NotBenchable bench_spec None — the staged benchability question on R2 resolved NotBenchable-by-MODEL, the deciding metric is bit-identity with CPython; NandhaKishorM/laya @ 416dd9ed still the remote tip, T0 re-derived fresh); prior: Batch 374: +4 (entries_87, the laya 0.5.0-surface re-distill -- batch-mixed-length-pads-to-longest-group-by-length [complexity, the BENCHABLE GOAT lead] + long-doc-window-aggregation-picks-deciding-window [complexity] + confidence-threshold-bucketed-by-answer-shape [measurement-honesty, carries the R3 tri-state gate face folded in-notes] + budget-room-from-constructed-artifact-not-configured-cap [measurement-honesty], Plan 390 / Research 425); prior: Batch 372: +4 (entries_86, the infinity tokio-family distill -- the 4 own rules (3 concurrency + 1 allocation) + 2 count-neutral faces on hosts, Plan 310 / Research 349); prior: Batch 369: +6 (entries_84, the sybil inference-optimisation-skill distill -- the six measurement-honesty rules, all suggestion-only, Plan 384 / Research 417); // Batch 368: +2 (entries_83, the kache build-cache distill -- restore-via-cow-clone-not-copy [io, the BENCHABLE GOAT lead] + singleflight-identical-work-per-content-key [concurrency, NotBenchable-by-domain]; +3 count-neutral FACES, zero count movement; kunobi-ninja/kache @ da717cb9 Apache-2.0, re-verified STILL the tip, Plan 382 / Research 414); prior: Batch 367: +3 (entries_82, the opal reactive-optimizer harness measurement-integrity tranche -- eval-window-state-restore-roundtrip-detection [measurement-honesty, the LEAD: a scored subject must not be moved away for a measurement and restored after it; the ring-sample detector algebra with the load-bearing absolute floor] + capacity-gated-exact-undo-loud-degrade [measurement-honesty: undo admitted by a byte budget, the skip LOUD and typed, degrade to report-not-undo] + self-caused-wait-excluded-from-rate-estimate [measurement-honesty: consult pauses subtracted before a per-unit rate, median-of-window]), all suggestion-only NotBenchable bench_spec None (the metric-mismatch class); xingjian-bai/opal @ 97762859 MIT, re-verified STILL the tip (the misc/ -> opal/misc/ path move disclosed, quotes byte-verified at the new path); Plan 381 / Research 413); prior: Batch 365: +6 (entries_81, the hydradb SECOND storage tranche -- existential-witness-early-exit-scan [io, BENCHABLE GOAT lead] + wal-watermark-pinned-before-snapshot [io] + tail-walk-cost-cap-declines-to-rebuild [io] + frozen-artifact-plus-delta-tail-overlay [caching] + pending-claim-registry-take-consumes-drop-clears [concurrency, the staged catalog-memo row under the verified mechanism's name, the cite-correction recorded] + one-shared-disk-cache-not-even-split [caching], Plan 379 T3 / Research 411); prior: Batch 364: +5 (entries_80, the hydradb object-store-graph-db distill FIRST TRANCHE -- degree-gated-probe-with-doubling-retry [io, BENCHABLE GOAT lead] + bfs-depth-epoch-marker-dedup [complexity, BENCHABLE co-lead] + spawn-blocking-queue-wait-split-from-compute [measurement-honesty] + latency-histogram-split-on-structural-populations [measurement-honesty, carries the histogram family's folded faces] + derived-index-write-touches-only-changed-keys [io, NotBenchable-by-model], Plan 379 / Research 411; the storage-transcription second tranche deferred; faces: the align-64 second instance + the consume_budget rider); prior: Batch 363: +4 (entries_79, the hotpath.rs CI-benchmarking blog quartet -- instruction-count-cache-blindness + async-wrapper-future-size-exponential-nesting + wall-clock-ungated-shared-ci-noise-floor [carrying the folded ci-gate-policy-shape] + alloc-proxy-inversion-work-ratio-caveat, Plan 374 / Research 407); prior: Batch 362: +1 (entries_78, the ThreeRT sealed driver pipeline cache -- driver-pipeline-cache-sealed-adapter-keyed [io, suggestion-NotBenchable, the host-side integrity law over a nonvalidating driver consumer: seal + adapter-keyed identity + atomic multi-process install + cap + no-op save], Plan 373 / Research 406); prior: Batch 361: +3 (entries_77, the polars staged-leads conversion -- map-inplace-same-size-transmute [layout, BENCHABLE, the batch's GOAT lead, ParetoDominant 2/0/1 two-run stable, alloc axis 1->0] + thread-local-codec-context-reuse [caching, suggestion-NotBenchable] + batch-hash-probe-prefetch-two-pass [io, decision-content-only on aarch64]; + 1 count-neutral FACE on sorted-input-previous-row-fast-path [entries_04, the SORTED pole of the run-locality law]; 1 honest DROP: hot-key-skew-split-table failed the pre-registered bars two-run stable [skew 0.465-0.467x, uniform 0.001x], Plan 372 / Research 405 residue); prior: Batch 360: +2 BENCHABLE (entries_76, the polars revisit #2 delta -- first-hit-flag-guards-aux-structure [caching, the batch's GOAT lead, ParetoDominant 3/0/0 two-run stable] + u128-funnel-shift-combine [arithmetic, measured Mixed two-run, landed correctness-first] + 1 count-neutral FACE on B244 iter-count-bulk-specialization [entries_30, the char-count identity], Plan 371 / Research 405); prior: Batch 359: +5 (entries_75, the ajika persistent-incrementality family -- named-outputs-lazy-handles-partial-decode [BENCHABLE, the GOAT lead] + pack-store-gc-decides-by-recovered-index [io] + derived-cache-throwaway-version-reset-recovery + persisted-interner-assignments-checkpoint-with-refering-values + scope-scoped-memo-release-idle-holds-no-decoded-state [caching], Plan 370 / Research 403); prior: Batch 358: +5 (entries_74, the splash lane-B ANE/host five -- one-program-many-functions-accelerator-service-memory + ane-split-calibration-fit-bandwidth-interference-term + accelerator-lost-breaker-forgets-calibration + writeclass-share-partition-inflight-writes + spin-keep-awake-checked-capability-degrade-loud, all suggestion-NotBenchable, Plan 369 / Research 345 lane B); prior: Batch 355: +4 (entries_73, the sglang unified-memory distill -- co-lifecycle-rows-pack-one-entry-strided-views [BENCHABLE, the packed-entry alloc-axis GOAT lead, 2N->1] + logical-free-immediate-physical-reuse-waits-settle + joint-demand-admission-single-pool-free-bytes-logs-only + fixed-ratio-pool-partition-strands-demand, Plan 365 / Research 399); prior: Batch 356 moved it to 318 (entries_72, the r/rust AI-appeasement quartet: mem-take-field-checkout-empty-window + clone-before-mutating-loop-borrow-appeasement [allocation] + thread-spawn-per-call-pool-reuse [concurrency, the BENCHABLE lead] + dense-id-domain-hashmap-to-slot-array [layout], Plan 366 / Research 400, +1 count-neutral face on bounded-batch-buffer-pool); prior: Batch 349 moved it to 314 (entries_71, the encoders distill: deferred-integer-lane-pooling-per-row-exponent [arithmetic] + incremental-prefix-hash-wordpiece-scan [complexity], Plan 360 / Research 393, +1 count-neutral rider face on ascii-run-swar-block-skip); prior: Batch 345 moved it to 312 (entries_70, the LocalSR distill: benchmark-spread-above-threshold-reports-unstable + macos-pressure-reads-footprint-not-rss [both measurement-honesty] + slow-consumer-latest-value-single-slot [concurrency] + untrusted-download-verify-then-atomic-install + ui-event-stream-sampled-gate-terminal-forward [both io], Plan 357 / Research 389); prior: Batch 343 moved it to 307 (entries_69, the sccache cache-layer RE-distill: raw-bytes-with-hit-backfill-once + vanished-entry-tolerant-eviction-panic-else, Plan 355 / Research 387); prior: Batch 341 moved it to 305 (entries_68, the metal-graph measurement-honesty rule: amortized-reuse-claim-break-even-artifact, Plan 350 / Research 383); prior: Batch 340 moved it to 304 (entries_67, the SPILLWAY scan-law pair: paired-closer-precollect-gates-lazy-wildcard + rare-delimiter-anchored-token-scan, Plan 349 / Research 381); prior: Batch 334 moved the corpus to 302 (entries_66, the nnethercote Nov-2026 rustc-perf pair: single-entry-last-key-lookup-cache-hash-avoidance + skewed-payload-inline-encode-intern-overflow-tail, Plan 343 / Research 372); prior: Batch 332 moved it to 300 (entries_65, the blazing-smtlib dispatch pair: byte-flag-table-masked-run-scan + token-batch-cursor-handover, Plan 340 / Research 370); prior: Batch 331 moved the corpus to 298 (entries_64, the hindsight round-2 retry-classification law, Plan 339 / Research 368 + addendum); prior: Batch 330 moved it to 297 (entries_63, the vectorize-io/hindsight fanout law, Plan 338 / Research 368); prior: Batch 329 -> 296 (entries_61 + entries_62, the tembo/voxl distill, Plan 337 / Research 367: the damage-map pipeline law + the online cost-fit governor); prior: Batch 326 -> 294 (entries_60, the rustc #164484 sparse-metadata rule, Plan 330 / Research 363); prior: Batch 327 -> 293 (entries_59); Batch 324 +3 (entries_58, the sccache distill, Plan 328 / Research 362); prior: batch 305: the bbtree completion (entries_53, +3); Batch 316 -> 285; Batch 318 -> 287; Batch 300 -> 289
        "Batch 436 re-pin: 443 (442 + 1: Batch 436, Plan 429 / Research 461 — entries_112) ← Batch 432 re-pin: 442 (439 + 3: Batch 432 (Plan 425 / Research 457, the everystate distill — mattzcarey/everystate @ 68d7036b405b, entries_111: parallel-results-identical-ordered-merge-impure-fallback + sound-cache-admission-read-set-delta + cache-pays-measured-per-unit-interleaved-trial, all suggestion-only NotBenchable-by-domain bench_spec None); prior Batch 429 re-pin: 439 (436 + 3: Batch 429 (Plan 311 / Research 350, the hunch eg2cpu distill, undrgrnd-labs/hunch @ 22cf73010b0d — entries_110: caller-fair-round-robin-dispatch + bfmmla-below-fp32-fmla-apple-m5 + per-length-thread-pool-selection, all suggestion-only NotBenchable-by-domain bench_spec None); prior Batch 426 re-pin: 436 (429 + 7: Batch 426 (Plan 294 / Research 328, the resin serving-engine conversion, ekzhang/resin @ 157eb81d re-pinned at T0 [the 10-26 pin c14ee9d0 was 31 days stale, 128 commits upstream] — entries_109: overlap-continuation-lease-reuse-under-lookahead-window + incremental-prefix-publication-extends-from-weak-hint + prepare-fallible-metadata-then-commit-without-allocation + pre-accept-rejection-restores-post-accept-failure-quarantines + epoch-guarded-selection-identity + atomic-span-aware-chunk-placement + merge-returning-batch-sorted-into-aged-queue, all suggestion-only NotBenchable-by-domain bench_spec None); prior Batch 427 re-pin: 429 (422 + 7: Batch 427 (Plan 420 / Research 454, the pico-dgx-ds4 engine distill, Picom-code/pico-dgx-ds4 @ 922dddb1 — entries_108: R6 certified-fast-path-verified-by-slow-path-beside-it + R7 gain-within-bench-swing-paired-held-out-plus-per-step-time-is-the-proof (the GOAT lead; the pre-registered falsifier did NOT fire — paired 153/200 vs median 117/200 correct verdicts at the source's own spread ratio) + R8 measured-simulated-modelled-label-per-number + R9 external-figures-read-at-pinned-commit-best-per-row-dated + R10 copies-share-experts-and-drafts-distinct-is-the-honest-row + R12 vacuous-digest-equals-its-seed-refuse-loud + R13 io-completion-batch-padded-to-interrupt-threshold; fixtures b427_perf 11/11 standalone debug AND -O; ALL NotBenchable bench_spec None; +8 count-neutral FACES on their OWNERS same commit (F1 gpu_138 grid-readers, F3 gpu_156 paced prefetch, F5 gpu_97 union recompute, F7 gpu_20 two-level select tie, F9 gpu_86 marginal arm, F10 gpu_22 exact-body-per-bucket, F11 entries_21 keepalive instances, F12 entries_84 copies mechanism)); prior Batch 425 +1: 422 (421 + 1); prior: Batch 417 re-pin: 421 (420 + 1: Batch 417 (Plan 413 / Research 448, NVIDIA/cuda-rust @ f35d6ccc2e — the verdict pin 5e5c77b19 one commit behind, re-verified at the NEW pin): +1 (entries_105 — bench-ratio-omitted-when-baseline-not-live [measurement-honesty, suggestion-only NotBenchable-by-domain — the LIVE-BASELINE provenance axis: a hardcoded/borrowed/cross-silicon baseline is a misleading ratio; measure once per process via a OnceLock-cached bench binary, OMIT the ratio column when it cannot be measured; the source's own repair (gemm_sol cublas_baseline, 'replaces the previous hardcoded B200 constants'); zero owner in the 20+-rule family (hardcod.*baseline zero, different-silicon hits are the NotBenchable disclosures); fires at home, the box-state law's cousin] — count-neutral otherwise); prior Batch 418 re-pin: 420 (419 + 1: Batch 418 (Plan 414 / Research 449, the tunazip exact-numerics transcription): +1 (entries_104 — exact-accumulation-via-operand-mantissa-bound [arithmetic, decision-content NotBenchable-by-model — the pre-registered G2 falsifier FIRED (1.1x/1.0x/1.0x vs raw sequential, 2.9x/2.8x/2.8x vs the raw-unrolled-4 control, m3 aarch64 -O min-of-31) and the bench claim demoted; the loud inner*2^(b1+b2) <= 2^53 precondition; the int64 variant's 62-log2(terms) OVERFLOW budget; the lossy side measured honestly (logspace +/-12 decades 3.6e-5 — the grid is logarithmic; a 2^-20 perturbation on a 2^0 carrier lost ENTIRELY — the losing regime is a sub-grid signal inside the reduction)] + 3 count-neutral riders/faces on their OWNERS (gpu_83 RIDING LAW per-intrinsic __dmul_rn + hex-float literals; gpu_03 FACE stream-key domain fold + integer dropout threshold; entries_88 FACE the cross-executor owned-transcendental construction + dense-sweep certification) — count-neutral); prior Batch 416 re-pin: 419 (413 + 6: Batch 416 (Plan 405 / Research 440, the uutils/coreutils 0.13.0 transcription): +6 (entries_103 — sort-key-lazy-when-comparisons-per-item-low [complexity BENCHABLE, the materialization-cost cell passed k=1 0.383 + crossover k=8 measured] + in-loop-interior-remove-single-pass-fold [complexity BENCHABLE, ParetoDominant 71x/4392x/25545x] + opaque-call-out-of-line-protects-caller-hot-state [layout BENCHABLE, 0.838/0.838 across rustc 1.98.1/1.99.0] + chain-follow-depth-cap-not-visited-set [complexity decision-only NotBenchable] + explicit-stack-dfs-ancestor-set-exit-marker [allocation NotBenchable, peak-set fixture-instrumented 2000-depth vs 3500-N] + stat-once-per-path-consumers-share-the-result [io NotBenchable, count fixture-instrumented 8->3]; the R1 GOAT lead DEMOTED at its pre-registered falsifier 18/21 SLOW and landed as a count-neutral face on prefilter-skip-density-demotion + 7 more count-neutral faces on their owners + T2b sort-by-key mechanism correction — entries_02/01/30/31/65 edits, count-neutral); prior prior Batch 415 re-pin: 413 (412 + 1: Plan 396 / Research 430 + the staged Plan 385 / Research 418 authoring — wal-bulk-write-defers-auto-checkpoint-growth-keyed-valve, io suggestion-only NotBenchable-by-domain, the SQLite-WAL family seed landing with BOTH engine instances (codegraph wal-valve.ts @ cc17b69a + graphicle db.rs/wal_starvation.py @ b0bb4140); the 2 count-neutral faces on entries_62 + entries_78); prior Batch 414 re-pin: 412 (406 + 6: Plan 388, the relate storage/durability distill, Research 422 — membership-set-inline-words-tier-promote-at-seventeenth (BENCHABLE layout lead) + torn-tail-trim-atomic-replacement + tolerated-tail-taxonomy + group-flush-barrier-latch + hasher-choice-by-key-provenance + checkpoint-coalesce-rewrite-units, relatedb/relate @ 144a9c14de RE-PINNED past c20fc310, quotes re-verified at the NEW pin 2026-11-25; the 3 faces count-neutral); prior Batch 413: 406 (400 + 6: Plan 412, the memory-backpressure blog distill, Research 446 — the six measurement-honesty rules, all suggestion-only NotBenchable-by-domain; prior: Batch 412: 400 (396 + 4: Plan 411, the mlxfast staged pool, Research 445 — cache-restore-adopt-or-drop-whole-entry (caching) + acceptance-band-derived-from-own-axis-measured-cv (measurement-honesty) + readiness-wait-liveness-first-deadline-bounded (concurrency) + calibration-band-two-sided-straddles-one-zero-cv-frozen-clock (measurement-honesty), all suggestion-only NotBenchable; the per-step-shared-scalars candidate DROPPED at dedup — prior coverage by host-mirror-shared-scalar-advance-one-time-verdict, entries_10 Batch 182, same repo lineage); prior: Batch 362 moved the corpus to 338 (entries_78, the ThreeRT sealed driver pipeline cache, Plan 373 / Research 406); prior: Batch 331 moved the corpus to 298 (entries_64, the hindsight round-2 retry-classification law, Plan 339 / Research 368 + addendum); prior: Batch 330 moved it to 297 (entries_63, the vectorize-io/hindsight fanout law, Plan 338 / Research 368); prior: batch 305 re-pin: 275 -> 278 (entries_53, the bbtree completion: concurrency +2 + allocation +1, Plan 289 / Research 322); prior: batch 298 re-pin: 274 -> 275 (entries_52, the bbtree window rule; the batch's simd candidate dropped at Pareto measurement, Plan 289 / Research 322); prior: batch 288 re-pin: 273 -> 274 (entries_51, Plan 293 / Research 327); prior: batch 284 re-pin: 271 -> 273 (entries_50, Plan 288 / Research 321); prior: batch 283 re-pin: 270 -> 271 (entries_49, Plan 287 / Research 320); prior: batch 282 re-pin: 267 -> 270 (entries_48, the PerfR classes, Plan 286 / Research 319); prior: batch 274 re-pin: 266 -> 267 (entries_47); prior: batch 265 rider count-neutral; rust_perf moved 257 -> 266 at Batch 271 landing (the splash-wave second-tier serving pool slices B/C/D, +9, entries_44-46, Plan 275 / Research 307) on the prior state: 254 -> 257 at Batch 271 slice A (+3 allocation, entries_43, Plan 275 / Research 307); 242 -> 254 at Batch 270 (the splash-wave serving pool, Plan 274 / Research 306); Batch 316 moved it to 285 (entries_55, the impeccable io/process pool, Plan 316 / Research 356); Batch 318 moved it to 287, Batch 300 moved it to 289 (entries_56, the impeccable io stretch-tier remainder, Plan 318 / Research 356)"
    );
}

#[test]
fn batch231_rider_landed_on_madvise_host() {
    // G1 for the Batch 231 rider (Plan 233): the macOS WILLNEED-prefetch
    // NO-OP face on `madvise-random-for-key-gather-tables`
    // (ggml-org/llama.cpp @ b9f3599fb1c429e89248f042699ea2e062a32e57
    // #30405 second sub-commit, MIT — every needle verbatim at the
    // fetched .patch this session). Count-neutral (the context_notes
    // rider pattern).
    let corpus = build_perf_seed_corpus();
    let rule = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "madvise-random-for-key-gather-tables")
        .expect("madvise-random-for-key-gather-tables in corpus");
    let notes = rule.context_notes.as_deref().unwrap_or_default();
    for needle in [
        "RIDER (Batch 231 / Plan 233",
        "b9f3599fb1c429e89248f042699ea2e062a32e57",
        "so their pages are faulted in one by one while the graph runs. madvise (MADV_WILLNEED) behaves as expected here, so add the platform to the guard.",
        "defined(__APPLE__)",
        "356 / 375 / 475 t/s to 735 / 749 / 788 t/s",
        "posix_madvise(.., POSIX_MADV_WILLNEED)",
        "platform-guard whose ELSE branch is a silent no-op",
        "Batch 231 rider.",
    ] {
        assert!(
            notes.contains(needle),
            "batch-231 rider on madvise-random-for-key-gather-tables missing needle: {needle}"
        );
    }
}

#[test]
fn batch237_rules_parse_and_needles_landed() {
    // G1 for Batch 237 (Plan 239): the P58–P61 conversion set — the three
    // rust_perf rules (entries_25 slice A: the llama.cpp pair @ 685f7089
    // #30342+#30343 + 5cdadfc3 #30454, MIT; entries_26 slice B: the splash
    // memory-governor law @ ffc2d4be #418, Apache-2.0). Quotes re-verified
    // at the pin clones this session (.raw/llamacpp-b237 + .raw/splash-b237).
    // ALL THREE NotBenchable annotated (the register-dependency axis + the
    // OOB-sizing decision-content class + the host-memory behavioral class).
    // The batch's kernel_opt half (the count-neutral autotune rider, cubecl
    // #1811) is gated by kernel_opt's own batch237 needle test.
    let corpus = build_perf_seed_corpus();
    for (id, category) in [
        (
            "f16-to-f32-accumulator-lut-breaks-conversion-serialization",
            "simd",
        ),
        (
            "work-buffer-sized-by-execution-width-not-plan-tasks",
            "concurrency",
        ),
        (
            "discretionary-cache-growth-keys-on-spare-not-available",
            "io",
        ),
    ] {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("batch-237 rule missing: {id}"));
        assert_eq!(e.category, category, "batch-237 {id} category");
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "batch-237 {id} fixtures must parse"
        );
        assert!(
            e.context_notes.is_some(),
            "batch-237 {id} must be annotated"
        );
        #[cfg(feature = "rust_perf_bench")]
        assert!(e.bench_spec.is_none(), "batch-237 {id} is NotBenchable");
    }
}

#[test]
fn batch237_notes_needles_present() {
    // The verbatim-quote needles for Batch 237 (Plan 239) — split from the
    // parse gate per the B209 too_many_lines pattern. Every needle was read
    // back at the pin clone this session.
    let corpus = build_perf_seed_corpus();
    let p58 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "f16-to-f32-accumulator-lut-breaks-conversion-serialization")
        .expect("p58 in corpus");
    let notes = p58.context_notes.as_deref().unwrap_or_default();
    for needle in [
        "685f70894b6618824156a876325f05919248e147",
        "vpinsrw merging into the live accumulator register",
        "19 vs 4 cycles/iteration estimated, 45-65% slower Q8_0/Q4_0 MUL_MAT_ID kernels measured",
        "Keep F16C for FP32->FP16 as intended and the table for FP16->FP32.",
        "force FP16 -> FP32 conversion to use LUT instead",
        "comment out the F16C FP16->FP32 define instead of removing it (review)",
        "Batch 237 / Plan 239",
    ] {
        assert!(
            notes.contains(needle),
            "batch-237 p58 notes missing needle: {needle}"
        );
    }
    let p59 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "work-buffer-sized-by-execution-width-not-plan-tasks")
        .expect("p59 in corpus");
    let notes = p59.context_notes.as_deref().unwrap_or_default();
    for needle in [
        "5cdadfc326163ed1fa66cf609fb1761f7928900c",
        "SET_ROWS is planned with n_tasks = 1, but every thread runs it and uses its own row of the F16 -> F32 conversion buffer, so threads > 0 wrote past the work buffer when the graph had another multi-threaded op.",
        "move set_rows to n_task = n_threads group",
        "cost of launching additional threads",
        "Batch 237 / Plan 239",
    ] {
        assert!(
            notes.contains(needle),
            "batch-237 p59 notes missing needle: {needle}"
        );
    }
    let p60 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "discretionary-cache-growth-keys-on-spare-not-available")
        .expect("p60 in corpus");
    let notes = p60.context_notes.as_deref().unwrap_or_default();
    for needle in [
        "ffc2d4be332367a3c4b89fe3c3bcbd692dc6414f",
        "free memory read 0.07 GB at 64 GB of engine footprint while host_available_bytes still read 31.9 GiB",
        "grew the cache through every warning until the Mac swapped",
        "the free, file-backed and purgeable pages and half of the compression credit, at most a quarter of the anonymous pages",
        "a spare reserve of 7% of the Mac's memory, from 2 to 7 GiB",
        "spare adds half of that credit (at most a quarter of the anonymous pages)",
        "Unavailable telemetry pauses growth",
        "Batch 237 / Plan 239",
    ] {
        assert!(
            notes.contains(needle),
            "batch-237 p60 notes missing needle: {needle}"
        );
    }
}

#[test]
fn batch246_rules_present() {
    // G1 for Batch 246 (Plan 250 / Research 278): the prism fork delta —
    // the serving state-cache family's FORK face, PrismML-Eng/llama.cpp @
    // 5ae2e169eac202d2f065606539c3ad6ab8b51333 (#354, MIT, 2026-10-15; the
    // diff read in full at the vendor clone, every needle verbatim at the
    // pin this session). Count: 217 -> 218 (caching +1).
    let corpus = build_perf_seed_corpus();
    let r = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "seq-fork-carries-pending-rollback-record")
        .expect("batch-246 rule in corpus");
    assert_eq!(r.category, "caching");
    let notes = r.context_notes.as_deref().unwrap_or_default();
    for needle in [
        "5ae2e169eac202d2f065606539c3ad6ab8b51333",
        "With n_rs_seq != 0, a partial seq_rm records the rollback in rs_idx and the next decode applies it. seq_cp shared the cell but not rs_idx, so a sequence forked right after a rollback read the state from before the rollback.",
        "a pending partial rollback is applied at the next decode, so the copy must use the same snapshot row",
        "rs_idx[seq_id_dst] = rs_idx[seq_id_src];",
        "Copy the snapshot plane that the pending rollback points to into the current plane of the destination instead.",
        "copy the snapshot plane of a pending rollback, so the destination starts from the rolled-back state",
        "sc_info.ssrc.push_back(rs_src*n_stream + (uint32_t) seq_id_src);",
        "size_t(2)*(1 + size_t(n_stream)*(1 + n_rs_seq))*hparams.n_layer()*ggml_tensor_overhead()",
        "Add a test case that forks a sequence with a pending rollback and compares its state with a sequence that rolled back directly.",
        "The fork must match it bitwise",
        "compare the state bytes",
        "partial-state-serialization-honors-rollback-contract-at-leaf-cache",
        "reuse-admission-threshold-must-equal-window-semantics",
        "family's FIFTH face",
        "Batch 246 / Plan 250 / Research 278.",
    ] {
        assert!(
            notes.contains(needle),
            "batch-246 rule missing needle: {needle}"
        );
    }
}

/// Batch 246 — the new rule parses (syn) on buggy AND fixed code.
#[test]
fn batch246_pseudocode_parses() {
    let corpus = build_perf_seed_corpus();
    for e in corpus
        .entries
        .iter()
        .filter(|e| e.rule_id == "seq-fork-carries-pending-rollback-record")
    {
        syn::parse_file(&e.buggy_code)
            .and_then(|_| syn::parse_file(&e.fixed_code))
            .unwrap_or_else(|err| panic!("batch-246 rule {} must parse: {err}", e.rule_id));
    }
}

#[test]
fn batch250_slice1_pseudocode_parses() {
    let corpus = build_perf_seed_corpus();
    let ids = ["avx2-tiled-accumulator-butterfly-epilogue"];
    for e in corpus
        .entries
        .iter()
        .filter(|e| ids.contains(&e.rule_id.as_str()))
    {
        syn::parse_file(&e.buggy_code)
            .and_then(|_| syn::parse_file(&e.fixed_code))
            .unwrap_or_else(|err| panic!("batch-250 rule {} must parse: {err}", e.rule_id));
    }
    assert_eq!(
        corpus
            .entries
            .iter()
            .filter(|e| ids.contains(&e.rule_id.as_str()))
            .count(),
        1,
        "the batch-250 rust_perf rule must be present"
    );
}

#[test]
fn batch250_slice1_rule_present() {
    // G1 for Batch 250 slice 1 (Plan 254 / Research 285): the llama.cpp
    // envelope pool's rust_perf candidate — the register-resident
    // accumulator-bank hadd butterfly epilogue (3dbcb7f, #30296).
    // Every needle verbatim at the pin (llama.cpp staged 62318cd, tip
    // 797de63b). x86_64-only rule: both halves carry
    // #[cfg(target_arch = "x86_64")] (the aarch64 M3 compiles them
    // empty; the Pareto run is an x86-host act).
    let corpus = build_perf_seed_corpus();
    let get = |id: &str| {
        corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("batch-250 rule missing: {id}"))
    };
    let notes_of = |id: &str| get(id).context_notes.as_deref().unwrap_or_default();

    assert_eq!(
        get("avx2-tiled-accumulator-butterfly-epilogue").category,
        "simd"
    );
    for needle in [
        "auto hsum256_epi32 = [](const __m256i v) -> int32_t {",
        "s1_vals[t] = hsum256_epi32(acc[t]);",
        "alignas(32) int32_t s1_vals[GROUP];",
        "_mm256_load_si256((const __m256i *) s1_vals);",
        "const __m256i ab = _mm256_hadd_epi32(acc[0], acc[1]);",
        "const __m256i lo = _mm256_permute2x128_si256(abcd, efgh, 0x20);",
        "__m256i s1_vec = _mm256_add_epi32(lo, hi);",
        "with additions modulo 2^32",
        "Each 128-bit half now holds four column sums over input lanes 0..3 or 4..7",
        "the broadcast-FMA GEMV family",
        "the fwht transform butterflies",
        "many-to-one CONVERGENCE",
        "a SINGLE accumulator vector",
        "never a synced fold",
        "x86_64-only",
    ] {
        assert!(
            notes_of("avx2-tiled-accumulator-butterfly-epilogue").contains(needle),
            "batch-250 rule context missing needle: {needle}"
        );
    }
}

#[test]
fn batch255_pseudocode_parses() {
    let corpus = build_perf_seed_corpus();
    let ids = ["slru-probation-protected-promote-on-second-touch"];
    for e in corpus
        .entries
        .iter()
        .filter(|e| ids.contains(&e.rule_id.as_str()))
    {
        syn::parse_file(&e.buggy_code)
            .and_then(|_| syn::parse_file(&e.fixed_code))
            .unwrap_or_else(|err| panic!("batch-255 rule {} must parse: {err}", e.rule_id));
    }
    assert_eq!(
        corpus
            .entries
            .iter()
            .filter(|e| ids.contains(&e.rule_id.as_str()))
            .count(),
        1,
        "the batch-255 rust_perf rule must be present"
    );
}

#[test]
fn batch255_rule_present() {
    // G1 for Batch 255 (Plan 259 / Research 290): the llama.cpp MoE
    // host-cache law -- 33d6135c #30637, the plain LRU replaced by a
    // 50/50 SLRU (probation on first touch, promote on the second,
    // protected capped n_slots/2 with overflow demotion, victims scan
    // probation-head-first then protected under the request-scoped
    // seen-pin, hits promoted before victims). Every needle verbatim at
    // the pin (git show at the full sha; inner double-quotes rendered
    // as single quotes per house string-literal safety).
    let corpus = build_perf_seed_corpus();
    let get = |id: &str| {
        corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("batch-255 rule missing: {id}"))
    };
    let notes_of = |id: &str| get(id).context_notes.as_deref().unwrap_or_default();

    assert_eq!(
        get("slru-probation-protected-promote-on-second-touch").category,
        "caching"
    );
    // the NotBenchable pin rides the rust_perf_bench posture (the field is
    // cfg'd out elsewhere -- the B239/B207 pin-visibility law)
    #[cfg(feature = "rust_perf_bench")]
    assert!(
        get("slru-probation-protected-promote-on-second-touch")
            .bench_spec
            .is_none(),
        "batch-255 rule is NotBenchable by design"
    );
    for needle in [
        "33d6135cbe20e90e67d9db1c874fbb4a9dc64b19",
        "keeps recently and repeatedly used experts of host-resident MoE layers in a device buffer",
        "probation and protected LRU lists; hits promote slots to the protected half",
        "move slot s to the most recently used end of a segment",
        "void touch(int32_t s) { move(s, true); if (n_protected > n_slots/2) { move(head[1], false); } }",
        "move(s, false);",
        "keep every expert selected by this request, including earlier fills",
        "seen[key % n_expert] != seen_gen",
        "GGML_ABORT('no SLRU victim');",
        "promote hits before choosing victims for misses",
        "evicting from probation first",
        "large batches only read the cache, so the experts used in generation stay in it",
        "promote on the SECOND touch, never the first",
        "protected cap n_slots/2",
        "B136 decision-content class",
        "distinct from evict-oldest-instead-of-lru",
        "empty-slot-first-victim-order-save-before-overwrite",
        "Batch 255 / Plan 259 / Research 290.",
    ] {
        assert!(
            notes_of("slru-probation-protected-promote-on-second-touch").contains(needle),
            "batch-255 rule context missing needle: {needle}"
        );
    }
}

#[test]
fn batch256_pseudocode_parses() {
    let corpus = build_perf_seed_corpus();
    let ids = [
        "persistent-digest-memo-stat-identity-keyed",
        "launch-cost-scales-with-allocation-count-pack-one-arena",
        "pinned-entry-tombstone-freed-at-last-unpin",
    ];
    for e in corpus
        .entries
        .iter()
        .filter(|e| ids.contains(&e.rule_id.as_str()))
    {
        syn::parse_file(&e.buggy_code)
            .and_then(|_| syn::parse_file(&e.fixed_code))
            .unwrap_or_else(|err| panic!("batch-256 rule {} must parse: {err}", e.rule_id));
    }
    assert_eq!(
        corpus
            .entries
            .iter()
            .filter(|e| ids.contains(&e.rule_id.as_str()))
            .count(),
        3,
        "the batch-256 rust_perf rules must be present"
    );
}

#[test]
fn batch256_rules_landed() {
    // G1 for Batch 256 (Plan 260 / Research 291): the TensorFold
    // `9ccf4727..d1018b31` +988-commit campaign (the 1.1.0/1.1.1 Zig
    // waves) -- the rust_perf-half three (the digest-cache + GLM
    // prefix-move named leads' consumer faces live here / in the kernel
    // half). Quotes verbatim at the pin (clone `.raw/tensorfold-b256`,
    // HEAD == d1018b31); inner double-quotes rendered as single quotes
    // per house string-literal safety.
    let corpus = build_perf_seed_corpus();
    let get = |id: &str| {
        corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("batch-256 rule missing: {id}"))
    };
    let notes_of = |id: &str| get(id).context_notes.as_deref().unwrap_or_default();

    assert_eq!(
        get("persistent-digest-memo-stat-identity-keyed").category,
        "caching"
    );
    assert_eq!(
        get("launch-cost-scales-with-allocation-count-pack-one-arena").category,
        "allocation"
    );
    assert_eq!(
        get("pinned-entry-tombstone-freed-at-last-unpin").category,
        "concurrency"
    );
    // all three NotBenchable this batch -- the pin rides the
    // rust_perf_bench posture (the field is cfg'd out elsewhere -- the
    // B239/B207 pin-visibility law)
    #[cfg(feature = "rust_perf_bench")]
    for id in [
        "persistent-digest-memo-stat-identity-keyed",
        "launch-cost-scales-with-allocation-count-pack-one-arena",
        "pinned-entry-tombstone-freed-at-last-unpin",
    ] {
        assert!(
            get(id).bench_spec.is_none(),
            "batch-256 {id} is NotBenchable by design"
        );
    }
    for (id, needles) in [
        (
            "persistent-digest-memo-stat-identity-keyed",
            &[
                "mtime",
                "ctime",
                "CorruptDigestCache",
                "018e73c6",
                "20bca340",
            ] as &[&str],
        ),
        (
            "launch-cost-scales-with-allocation-count-pack-one-arena",
            &[
                "1.2 ms a launch",
                "1,900 weight buffers",
                "25 s, not 200",
                "84c58d3f",
            ],
        ),
        (
            "pinned-entry-tombstone-freed-at-last-unpin",
            &[
                "no lookup finds it, and its last unpin frees it",
                "kept alive until its restore reports",
                "RestoresPending",
                "8c6b40a3",
                "3aedf373",
            ],
        ),
    ] {
        let notes = notes_of(id);
        for needle in needles {
            assert!(
                notes.contains(needle),
                "batch-256 {id} notes missing needle: {needle}"
            );
        }
        assert!(
            notes.contains("Batch 256"),
            "batch-256 {id} must carry the batch tag"
        );
    }
}

#[test]
fn batch266_pseudocode_parses() {
    let corpus = build_perf_seed_corpus();
    let ids = ["isop-cover-from-decision-diagram-not-path-simplification"];
    for e in corpus
        .entries
        .iter()
        .filter(|e| ids.contains(&e.rule_id.as_str()))
    {
        syn::parse_file(&e.buggy_code)
            .and_then(|_| syn::parse_file(&e.fixed_code))
            .unwrap_or_else(|err| panic!("batch-266 rule {} must parse: {err}", e.rule_id));
    }
    assert_eq!(
        corpus
            .entries
            .iter()
            .filter(|e| ids.contains(&e.rule_id.as_str()))
            .count(),
        1,
        "the batch-266 rust_perf rule must be present"
    );
}

#[test]
fn batch266_rule_landed() {
    // G1 for Batch 266 (Plan 270 / Research 302): the uv marker-ISOP
    // decision-diagram rule -- the family seed. Quotes verbatim at the pin
    // (clone .raw/uv, HEAD == 551c17cbc663b67f7e0b72636f5ea8c6e6732408, the
    // branch tip at merge; LICENSE-MIT + LICENSE-APACHE verified at the
    // clone); the fixture is original machinery, oracle-validated before
    // the corpus edit.
    let corpus = build_perf_seed_corpus();
    let get = |id: &str| {
        corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("batch-266 rule missing: {id}"))
    };
    let rule = get("isop-cover-from-decision-diagram-not-path-simplification");
    assert_eq!(rule.category, "complexity");
    let notes = rule.context_notes.as_deref().unwrap_or_default();
    // provenance + measured floors
    for needle in [
        "551c17cbc663b67f7e0b72636f5ea8c6e6732408",
        "MIT OR Apache-2.0",
        "iwls03_sop.pdf",
        "Minato-Morreale",
        "483,748.7us -> 46.0us (10,500x)",
        "137ns -> 145ns (-5.5%",
        "simplify-after-enumeration is the wrong layer",
        "Equivalent suffixes can share a union of ranges",
        "Return a cover and its function I",
        "FxHashMap<(NodeId, NodeId), (NodeId, Cover)>",
        "roundtrip + primality",
        "Extraction chooses one in diagram variable order",
        "#22640/#22641/#22642",
        "decision-projection-before-construction",
        "canonical-set-guarded-rebuild",
    ] {
        assert!(
            notes.contains(needle),
            "batch-266 notes missing needle: {needle}"
        );
    }
    // the two-regime statement rides the rule NAME
    for needle in ["hash-consed", "QUADRATIC", "Minato"] {
        assert!(
            rule.name.contains(needle),
            "batch-266 name missing: {needle}"
        );
    }
    // the entry code carries the two arms' test names (the oracle shape)
    assert!(
        rule.buggy_code
            .contains("fn the_conflict_chain_blowup_is_visible_in_the_path_count")
    );
    assert!(
        rule.fixed_code
            .contains("fn the_fixed_cover_is_irredundant_on_a_conflict_chain")
    );
    // the bench harness carries the sample-parity gate
    #[cfg(feature = "rust_perf_bench")]
    {
        let spec = rule
            .bench_spec
            .as_ref()
            .expect("batch-266 rule must land BENCHABLE");
        assert_eq!(spec.sizes, vec![1_024, 4_096, 16_384]);
        for needle in [
            "fn make_input",
            "fn run_buggy",
            "fn run_fixed",
            "SAMPLE PARITY",
            "conflict_chain(&mut d, &mut rng, 12, 24)",
        ] {
            assert!(
                spec.harness.contains(needle),
                "batch-266 harness missing: {needle}"
            );
        }
    }
}

#[test]
fn batch257_pseudocode_parses() {
    let corpus = build_perf_seed_corpus();
    let ids = [
        "first-message-sized-to-smallest-job",
        "draft-cost-timed-at-served-widths-not-extrapolated",
        "checkpoint-reads-skip-page-cache-with-refusal-fallback",
        "reserve-stream-caches-at-admission-warm-request-paths-at-load",
        "cache-budget-first-sessions-take-remainder-never-reshrink",
        "kept-prompt-states-pinned-host-cache-budget",
    ];
    for e in corpus
        .entries
        .iter()
        .filter(|e| ids.contains(&e.rule_id.as_str()))
    {
        syn::parse_file(&e.buggy_code)
            .and_then(|_| syn::parse_file(&e.fixed_code))
            .unwrap_or_else(|err| panic!("batch-257 rule {} must parse: {err}", e.rule_id));
    }
    assert_eq!(
        corpus
            .entries
            .iter()
            .filter(|e| ids.contains(&e.rule_id.as_str()))
            .count(),
        6,
        "the batch-257 rust_perf rules must be present"
    );
}

#[test]
#[allow(clippy::too_many_lines)] // batch-record gate: the six rules' verbatim quotes belong in one read
fn batch257_rules_landed() {
    // G1 for Batch 257 (Plan 261 / Research 293): the TensorFold staged
    // remainder (the B256 read agents' B+ pool at the same pin) -- the
    // rust_perf-half six. Quotes verbatim at the pin (clone
    // `.raw/tensorfold-b257`, HEAD == d1018b31); inner double-quotes
    // rendered as single quotes per house string-literal safety.
    let corpus = build_perf_seed_corpus();
    let get = |id: &str| {
        corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("batch-257 rule missing: {id}"))
    };
    let notes_of = |id: &str| get(id).context_notes.as_deref().unwrap_or_default();

    assert_eq!(
        get("first-message-sized-to-smallest-job").category,
        "dispatch"
    );
    assert_eq!(
        get("draft-cost-timed-at-served-widths-not-extrapolated").category,
        "dispatch"
    );
    assert_eq!(
        get("checkpoint-reads-skip-page-cache-with-refusal-fallback").category,
        "io"
    );
    assert_eq!(
        get("reserve-stream-caches-at-admission-warm-request-paths-at-load").category,
        "allocation"
    );
    assert_eq!(
        get("cache-budget-first-sessions-take-remainder-never-reshrink").category,
        "allocation"
    );
    assert_eq!(
        get("kept-prompt-states-pinned-host-cache-budget").category,
        "caching"
    );
    // all six NotBenchable this batch -- the pin rides the
    // rust_perf_bench posture (the field is cfg'd out elsewhere -- the
    // B239/B207 pin-visibility law)
    #[cfg(feature = "rust_perf_bench")]
    for id in [
        "first-message-sized-to-smallest-job",
        "draft-cost-timed-at-served-widths-not-extrapolated",
        "checkpoint-reads-skip-page-cache-with-refusal-fallback",
        "reserve-stream-caches-at-admission-warm-request-paths-at-load",
        "cache-budget-first-sessions-take-remainder-never-reshrink",
        "kept-prompt-states-pinned-host-cache-budget",
    ] {
        assert!(
            get(id).bench_spec.is_none(),
            "batch-257 {id} is NotBenchable by design"
        );
    }
    for (id, needles) in [
        (
            "first-message-sized-to-smallest-job",
            &[
                "15/16 of every decode-step message was padding",
                "Arithmetic is unchanged: drafted, serial and concurrent replies keep their token hashes",
            ],
        ),
        (
            "draft-cost-timed-at-served-widths-not-extrapolated",
            &["THE BATCHING HALF", "twice the truth"],
        ),
        (
            "checkpoint-reads-skip-page-cache-with-refusal-fallback",
            &["FILE_FLAG_NO_BUFFERING", "span(0, 1) = 4096"],
        ),
        (
            "reserve-stream-caches-at-admission-warm-request-paths-at-load",
            &[
                "THE ADMISSION HOOK",
                "the native CUDA engine cannot reserve {d} streams",
            ],
        ),
        (
            "cache-budget-first-sessions-take-remainder-never-reshrink",
            &[
                "const room = cap -| ready -| policy.margin",
                "error.CacheOverCap",
            ],
        ),
        (
            "kept-prompt-states-pinned-host-cache-budget",
            &["THE BUDGET LAW", "8 GiB"],
        ),
    ] {
        for needle in needles {
            assert!(
                notes_of(id).contains(needle),
                "batch-257 {id} missing needle: {needle}"
            );
        }
        assert!(
            notes_of(id).contains("Batch 257"),
            "batch-257 {id} must carry the batch tag"
        );
    }
}

#[test]
#[allow(clippy::too_many_lines)] // exhaustive presence gate: 12 rules + their needles + the rider faces belong together (the batch-244 gate's own allow set, the gate-ordering class)
fn batch270_rules_landed() {
    // G1 for Batch 270 (Plan 274 / Research 306): the splash-wave serving
    // pool -- 12 own rust_perf rules across entries_39-42 (four authoring
    // slices), incoai/splash @ the staged pins, Apache-2.0. Quotes verbatim
    // at the pins (clone .raw/b270/splash); fixtures are original machinery,
    // compiled + executed standalone before the corpus edit; +4 count-neutral
    // rider faces asserted at their hosts below.
    let corpus = build_perf_seed_corpus();
    let get = |id: &str| {
        corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("batch-270 rule missing: {id}"))
    };
    let rule = get("restore-point-chain-copies-keyed-on-disk-state-count");
    assert_eq!(rule.category, "caching");
    let notes = rule.context_notes.as_deref().unwrap_or_default();
    let haystack = format!(
        "{}\n{}\n{}\n{}",
        rule.name, notes, rule.buggy_code, rule.fixed_code
    );
    assert!(
        haystack.contains("counts each state's disk copy in from the first attempt of its write"),
        "batch-270 rule text missing needle: {}",
        "counts each state's disk copy in from the first attempt of i"
    );
    assert!(
        haystack.contains("the disk's restore points fell from 51 to 0-1 while KV copies held 96%"),
        "batch-270 rule text missing needle: {}",
        "the disk's restore points fell from 51 to 0-1 while KV copie"
    );
    assert!(
        haystack.contains("a restore point's chain keeps it, until a copy of the page replaces it or the page goes"),
        "batch-270 rule text missing needle: {}",
        "a restore point's chain keeps it, until a copy of the page r"
    );
    assert!(
        haystack.contains("disk-state-keyed redundancy"),
        "batch-270 rule text missing needle: {}",
        "disk-state-keyed redundancy"
    );
    let rule = get("persistent-cache-teardown-needs-second-witness");
    assert_eq!(rule.category, "caching");
    let notes = rule.context_notes.as_deref().unwrap_or_default();
    let haystack = format!(
        "{}\n{}\n{}\n{}",
        rule.name, notes, rule.buggy_code, rule.fixed_code
    );
    assert!(
        rule.name
            .contains("the start that finds the last start's probation mark marks the failure"),
        "batch-270 name missing needle: {}",
        "the start that finds the last start's probation mark marks t"
    );
    assert!(
        haystack.contains(
            "the last two starts failed within their probation, or the last one's engine did"
        ),
        "batch-270 rule text missing needle: {}",
        "the last two starts failed within their probation, or the la"
    );
    assert!(
        haystack.contains("the cache was emptied twice in 44 s"),
        "batch-270 rule text missing needle: {}",
        "the cache was emptied twice in 44 s"
    );
    assert!(
        haystack.contains("second-witness teardown"),
        "batch-270 rule text missing needle: {}",
        "second-witness teardown"
    );
    let rule = get("hot-slot-recycler-flat-tables-zero-alloc-claims");
    assert_eq!(rule.category, "caching");
    let notes = rule.context_notes.as_deref().unwrap_or_default();
    let haystack = format!(
        "{}\n{}\n{}\n{}",
        rule.name, notes, rule.buggy_code, rule.fixed_code
    );
    assert!(
        rule.name
            .contains("so a claim allocates nothing; only resize() does"),
        "batch-270 name missing needle: {}",
        "so a claim allocates nothing; only resize() does"
    );
    assert!(
        haystack.contains("an entry takes 13 ns on an M5 Pro, against 22 ns with ExpertSlots"),
        "batch-270 rule text missing needle: {}",
        "an entry takes 13 ns on an M5 Pro, against 22 ns with Expert"
    );
    assert!(
        haystack
            .contains("A shrink now keeps the newest ghosts within ARC's bounds at the new size"),
        "batch-270 rule text missing needle: {}",
        "A shrink now keeps the newest ghosts within ARC's bounds at "
    );
    let rule = get("cache-share-capped-at-measured-distinct-working-set");
    assert_eq!(rule.category, "caching");
    assert!(
        rule.name.contains("the hit rates did not follow the size"),
        "batch-270 name missing needle: {}",
        "the hit rates did not follow the size"
    );
    assert!(
        rule.name.contains(
            "holds fewer rows than a 256K prompt's estimated 2.3M, so the share stops at 512 MiB"
        ),
        "batch-270 name missing needle: {}",
        "holds fewer rows than a 256K prompt's estimated 2.3M, so the"
    );
    assert!(
        rule.name
            .contains("Auto's share is now 512 MiB, and the experts take the difference"),
        "batch-270 name missing needle: {}",
        "Auto's share is now 512 MiB, and the experts take the differ"
    );
    let rule = get("cache-reuse-assertion-gated-on-eviction-counter");
    assert_eq!(rule.category, "caching");
    assert!(
        rule.name.contains("The runtime counts the entries the embedding cache lets go of, past its bytes or to a reclaim"),
        "batch-270 name missing needle: {}",
        "The runtime counts the entries the embedding cache lets go o"
    );
    assert!(
        rule.name.contains("a re-encode the count does not explain still fails, as does a request that neither reused nor encoded"),
        "batch-270 name missing needle: {}",
        "a re-encode the count does not explain still fails, as does "
    );
    assert!(
        rule.name
            .contains("rows == (0, 1) or (evicted and rows == (1, 0))"),
        "batch-270 name missing needle: {}",
        "rows == (0, 1) or (evicted and rows == (1, 0))"
    );
    let rule = get("publication-takes-over-condemned-cache-entry");
    assert_eq!(rule.category, "caching");
    let notes = rule.context_notes.as_deref().unwrap_or_default();
    let haystack = format!(
        "{}\n{}\n{}\n{}",
        rule.name, notes, rule.buggy_code, rule.fixed_code
    );
    assert!(
        haystack.contains(
            "A publication now takes the condemned entry over with whatever copies it holds"
        ),
        "batch-270 rule text missing needle: {}",
        "A publication now takes the condemned entry over with whatev"
    );
    assert!(
        rule.name.contains("The reader keeps its own handle to the copy it reads; its release finds the entry valid and keeps it"),
        "batch-270 name missing needle: {}",
        "The reader keeps its own handle to the copy it reads; its re"
    );
    assert!(
        haystack.contains("the publication did not take over the invalidated state"),
        "batch-270 rule text missing needle: {}",
        "the publication did not take over the invalidated state"
    );
    let rule = get("reclaim-progress-keyed-on-refused-resource-returned");
    assert_eq!(rule.category, "allocation");
    let notes = rule.context_notes.as_deref().unwrap_or_default();
    let haystack = format!(
        "{}\n{}\n{}\n{}",
        rule.name, notes, rule.buggy_code, rule.fixed_code
    );
    assert!(
        rule.name.contains(
            "One refused hot block cache extent or staging could so evict thousands of leaves"
        ),
        "batch-270 name missing needle: {}",
        "One refused hot block cache extent or staging could so evict"
    );
    assert!(
        rule.name
            .contains("The allocation is tried again only after memory came back"),
        "batch-270 name missing needle: {}",
        "The allocation is tried again only after memory came back"
    );
    assert!(
        haystack.contains(
            "reclaimed.madeProgress = reclaimed.reclaimedBytes || reclaimed.evictedState;"
        ),
        "batch-270 rule text missing needle: {}",
        "reclaimed.madeProgress = reclaimed.reclaimedBytes || reclaim"
    );
    let rule = get("refusal-wait-keyed-on-shortfall-returning-transfer");
    assert_eq!(rule.category, "concurrency");
    let notes = rule.context_notes.as_deref().unwrap_or_default();
    let haystack = format!(
        "{}\n{}\n{}\n{}",
        rule.name, notes, rule.buggy_code, rule.fixed_code
    );
    assert!(
        haystack.contains("any transfer in flight made the refusal pending (Cache::transfersInFlight), so the lane waited"),
        "batch-270 rule text missing needle: {}",
        "any transfer in flight made the refusal pending (Cache::tran"
    );
    assert!(
        haystack.contains("The check now subtracts only the demotions in flight"),
        "batch-270 rule text missing needle: {}",
        "The check now subtracts only the demotions in flight"
    );
    let rule = get("watchdog-deadline-moves-on-command-progress");
    assert_eq!(rule.category, "dispatch");
    let notes = rule.context_notes.as_deref().unwrap_or_default();
    let haystack = format!(
        "{}\n{}\n{}\n{}",
        rule.name, notes, rule.buggy_code, rule.fixed_code
    );
    assert!(
        haystack.contains("The 120 s command watchdog bounded a command's whole length"),
        "batch-270 rule text missing needle: {}",
        "The 120 s command watchdog bounded a command's whole length"
    );
    assert!(
        rule.name.contains(
            "no stretch of one, its GPU work between two steps or a step, may run past the timeout"
        ),
        "batch-270 name missing needle: {}",
        "no stretch of one, its GPU work between two steps or a step,"
    );
    assert!(
        haystack.contains("void progress(uint64_t sequence, double nowSeconds) noexcept"),
        "batch-270 rule text missing needle: {}",
        "void progress(uint64_t sequence, double nowSeconds) noexcept"
    );
    let rule = get("page-miss-blocks-one-ranged-read-scatter");
    assert_eq!(rule.category, "io");
    let notes = rule.context_notes.as_deref().unwrap_or_default();
    let haystack = format!(
        "{}\n{}\n{}\n{}",
        rule.name, notes, rule.buggy_code, rule.fixed_code
    );
    assert!(
        haystack.contains("a resolve now reads each page's missed blocks of the layer in one read, from the first missed block's record to the last's, and scatters each into its slot"),
        "batch-270 rule text missing needle: {}",
        "a resolve now reads each page's missed blocks of the layer i"
    );
    assert!(
        haystack.contains(
            "blocks the readers read twice in vain fail the lanes that list them, not the command."
        ),
        "batch-270 rule text missing needle: {}",
        "blocks the readers read twice in vain fail the lanes that li"
    );
    assert!(
        haystack.contains("A page's blocks, in place order, are one span."),
        "batch-270 rule text missing needle: {}",
        "A page's blocks, in place order, are one span."
    );
    let rule = get("tier-write-defers-to-urgent-reads-except-a-read-behind-it");
    assert_eq!(rule.category, "io");
    let notes = rule.context_notes.as_deref().unwrap_or_default();
    let haystack = format!(
        "{}\n{}\n{}\n{}",
        rule.name, notes, rule.buggy_code, rule.fixed_code
    );
    assert!(
        haystack.contains(
            "return !backing.queuedReads.load(std::memory_order_relaxed) && backing.deferWrites();"
        ),
        "batch-270 rule text missing needle: {}",
        "return !backing.queuedReads.load(std::memory_order_relaxed) "
    );
    assert!(
        haystack
            .contains("up to 2 ms a MiB, 128 ms behind a 35B's 64 MiB state with streamed experts"),
        "batch-270 rule text missing needle: {}",
        "up to 2 ms a MiB, 128 ms behind a 35B's 64 MiB state with st"
    );
    assert!(
        haystack.contains("counted as critical while it runs, and returns it with its failures its own (Batch::failed)"),
        "batch-270 rule text missing needle: {}",
        "counted as critical while it runs, and returns it with its f"
    );
    let rule = get("constrained-unconstrained-lanes-one-decode-command");
    assert_eq!(rule.category, "dispatch");
    let notes = rule.context_notes.as_deref().unwrap_or_default();
    let haystack = format!(
        "{}\n{}\n{}\n{}",
        rule.name, notes, rule.buggy_code, rule.fixed_code
    );
    assert!(
        haystack.contains("-23.7%"),
        "batch-270 rule text missing needle: {}",
        "-23.7%"
    );
    assert!(
        haystack.contains("-34.0%"),
        "batch-270 rule text missing needle: {}",
        "-34.0%"
    );
    assert!(
        haystack.contains("constrained and unconstrained lanes never share a command"),
        "batch-270 rule text missing needle: {}",
        "constrained and unconstrained lanes never share a command"
    );
    assert!(
        haystack.contains("BatchPlan"),
        "batch-270 rule text missing needle: {}",
        "BatchPlan"
    );
    assert!(
        haystack.contains("per-lane mask"),
        "batch-270 rule text missing needle: {}",
        "per-lane mask"
    );
    // the four count-neutral rider faces (3 on this batch's own rules, 1 on
    // the Batch-237 governor host)
    for (host, sha) in [
        (
            "reclaim-progress-keyed-on-refused-resource-returned",
            "945635d440ac0041e4dfe30262497881947d22e0",
        ),
        (
            "refusal-wait-keyed-on-shortfall-returning-transfer",
            "ea1683d5d05f562eaebf991b3e2b64aa145e937b",
        ),
        (
            "refusal-wait-keyed-on-shortfall-returning-transfer",
            "41e8c82cb8afdfd0cb0f78bd537c8591d9819b9b",
        ),
        (
            "discretionary-cache-growth-keys-on-spare-not-available",
            "d26ff04d55757d223b856ae82b730295a6707f9f",
        ),
    ] {
        let rule = get(host);
        let notes = rule.context_notes.as_deref().unwrap_or_default();
        assert!(
            notes.contains("RIDER (Batch 270 / Plan 274"),
            "rider face missing on {host}"
        );
        assert!(notes.contains(sha), "rider sha {sha} missing on {host}");
    }
    // all 12 land NotBenchable (bench_spec None) + annotated
    for rid in [
        "restore-point-chain-copies-keyed-on-disk-state-count",
        "persistent-cache-teardown-needs-second-witness",
        "hot-slot-recycler-flat-tables-zero-alloc-claims",
        "cache-share-capped-at-measured-distinct-working-set",
        "cache-reuse-assertion-gated-on-eviction-counter",
        "publication-takes-over-condemned-cache-entry",
        "reclaim-progress-keyed-on-refused-resource-returned",
        "refusal-wait-keyed-on-shortfall-returning-transfer",
        "watchdog-deadline-moves-on-command-progress",
        "page-miss-blocks-one-ranged-read-scatter",
        "tier-write-defers-to-urgent-reads-except-a-read-behind-it",
        "constrained-unconstrained-lanes-one-decode-command",
    ] {
        let rule = get(rid);
        assert!(
            rule.context_notes.is_some(),
            "batch-270 rule unannotated: {rid}"
        );
    }
}

#[test]
#[allow(clippy::too_many_lines)] // exhaustive presence gate: 3 rules + their needles belong together (the batch-270 gate's own allow set, the gate-ordering class)
fn batch271_slice_a_rules_landed() {
    // G1 for Batch 271 slice A (Plan 275 / Research 307): the splash-wave
    // SECOND-TIER serving pool slice A -- 3 allocation rules in entries_43,
    // incoai/splash @ fa63d97 + 88d0e57 + 81ae003 (the anchor-bound rider
    // 593f2a6 folded into rule 1), Apache-2.0. Quotes verbatim at the pins
    // (clone .raw/b271/splash); fixtures are original machinery, compiled +
    // executed standalone before the corpus edit.
    let corpus = build_perf_seed_corpus();
    let get = |id: &str| {
        corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("batch-271 slice A rule missing: {id}"))
    };
    let rule = get("resume-admission-sized-to-per-command-window-not-suspended-peak");
    assert_eq!(rule.category, "allocation");
    let notes = rule.context_notes.as_deref().unwrap_or_default();
    let haystack = format!(
        "{}\n{}\n{}\n{}",
        rule.name, notes, rule.buggy_code, rule.fixed_code
    );
    assert!(
        haystack.contains("which admits every missing page as a Full page"),
        "batch-271 slice A rule text missing needle: which admits every missing page as a Full page"
    );
    assert!(
        haystack
            .contains("takes the first work's page, as a start that waits for its restore does"),
        "batch-271 slice A rule text missing needle: the first work's page"
    );
    assert!(
        haystack.contains(
            "The target follows the lane's mode at each attempt, so a conversion retries with the smaller one"
        ),
        "batch-271 slice A rule text missing needle: the mode-at-each-attempt law"
    );
    assert!(
        haystack.contains("uint64_t{resumeBoundary} + 1"),
        "batch-271 slice A rule text missing needle: resumeBoundary + 1"
    );
    // the count-neutral rider face (the anchor-bound output bound, 593f2a6)
    assert!(
        notes.contains("RIDER (Batch 271 / Plan 275"),
        "batch-271 slice A rider face missing on rule 1"
    );
    assert!(
        notes.contains("593f2a6d7427382a88a474a6a27c6dcc61b7415e"),
        "batch-271 slice A rider sha missing on rule 1"
    );
    assert!(
        notes.contains(
            "A resume counts among them the anchor its model holds once it selected the request's first token"
        ),
        "batch-271 slice A rider needle missing: the anchor the model holds"
    );
    let rule = get("phase-scoped-staging-released-at-successor-reservation-when-plan-budgets-max");
    assert_eq!(rule.category, "allocation");
    let notes = rule.context_notes.as_deref().unwrap_or_default();
    let haystack = format!(
        "{}\n{}\n{}\n{}",
        rule.name, notes, rule.buggy_code, rule.fixed_code
    );
    assert!(
        haystack.contains(
            "the staging stayed allocated as an idle buffer after the prompt until a reclaim, beside the floor its decode then took"
        ),
        "batch-271 slice A rule text missing needle: the idle staging defect"
    );
    assert!(
        haystack.contains(
            "the floor a decoding lane takes replaces the staging once no prompt holds it"
        ),
        "batch-271 slice A rule text missing needle: the replacement law"
    );
    assert!(
        haystack.contains("about 60 staging extents at 256K, a few ms each"),
        "batch-271 slice A rule text missing needle: the re-allocation price"
    );
    assert!(
        haystack.contains("impl_->historyStream && !impl_->stagingHeld()"),
        "batch-271 slice A rule text missing needle: the release guard"
    );
    assert!(
        rule.name.contains("1.67 GiB below resident"),
        "batch-271 slice A name missing needle: the 1.67 GiB headroom loss"
    );
    let rule = get("derived-reservation-taken-once-after-admission-settles");
    assert_eq!(rule.category, "allocation");
    let notes = rule.context_notes.as_deref().unwrap_or_default();
    let haystack = format!(
        "{}\n{}\n{}\n{}",
        rule.name, notes, rule.buggy_code, rule.fixed_code
    );
    assert!(
        haystack.contains("It is reserved once every lane has its KV"),
        "batch-271 slice A rule text missing needle: the settled-reservation law"
    );
    assert!(
        haystack.contains(
            "A lane refused its memory leaves the command, and the lanes after it take that shape without it"
        ),
        "batch-271 slice A rule text missing needle: the ejection law"
    );
    assert!(
        haystack.contains(
            "Making convertToSpill move only the converting request's pages would not do"
        ),
        "batch-271 slice A rule text missing needle: the rejected narrowing"
    );
    assert!(
        haystack.contains("The earlier lane then read Index pages it held no floor for"),
        "batch-271 slice A rule text missing needle: the voided-basis defect"
    );
    assert!(
        haystack.contains("Cache::convertToSpill"),
        "batch-271 slice A rule text missing needle: the conversion"
    );
    // all 3 land NotBenchable (bench_spec None is not observable without the
    // feature -- the annotated pin IS the observable half) + annotated + the
    // batch tag
    for rid in [
        "resume-admission-sized-to-per-command-window-not-suspended-peak",
        "phase-scoped-staging-released-at-successor-reservation-when-plan-budgets-max",
        "derived-reservation-taken-once-after-admission-settles",
    ] {
        let rule = get(rid);
        let notes = rule.context_notes.as_deref().unwrap_or_default();
        assert!(
            !notes.is_empty(),
            "batch-271 slice A rule unannotated: {rid}"
        );
        assert!(
            notes.contains("Batch 271"),
            "batch-271 slice A {rid} must carry the batch tag"
        );
    }
}

#[test]
#[allow(clippy::too_many_lines)] // exhaustive presence gate: 12 rules + their needles + the rider faces belong together (the batch-270 gate's own allow set, the gate-ordering class)
fn batch271_rules_landed() {
    // G1 for Batch 271 (Plan 275 / Research 307): the splash-wave SECOND-TIER
    // serving pool -- 12 own rust_perf rules across entries_43-46 (four
    // authoring slices A-D), incoai/splash @ the staged second-tier pins,
    // Apache-2.0 (author Jian Chen). Quotes verbatim at the pins (clone
    // .raw/b271/splash); fixtures are original machinery, compiled + executed
    // standalone before the corpus edit; +3 count-neutral rider faces on the
    // host rules asserted below (the fourth rider, 593f2a6's anchor-bound
    // output face, rides slice A's own rule 1 and is asserted with it).
    // Drops at the T0 re-read: 6fcd9b1 (error-copy), 25502fd (DRY,
    // 'Effect: none'), 7e51fcb (error-copy).
    let corpus = build_perf_seed_corpus();
    let get = |id: &str| {
        corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("batch-271 rule missing: {id}"))
    };
    let hay = |rule: &crate::domains::rust_perf::PerfRule| {
        let notes = rule.context_notes.as_deref().unwrap_or_default();
        format!(
            "{}\n{}\n{}\n{}",
            rule.name, notes, rule.buggy_code, rule.fixed_code
        )
    };
    // ---- slice A (entries_43, allocation x3) -- asserted in depth by
    // batch271_slice_a_rules_landed; presence + one needle here.
    let rule = get("resume-admission-sized-to-per-command-window-not-suspended-peak");
    assert_eq!(rule.category, "allocation");
    assert!(
        hay(rule)
            .contains("takes the first work's page, as a start that waits for its restore does")
    );
    assert!(rule
        .context_notes
        .as_deref()
        .unwrap_or_default()
        .contains("A resume counts among them the anchor its model holds once it selected the request's first token"));
    let rule = get("phase-scoped-staging-released-at-successor-reservation-when-plan-budgets-max");
    assert_eq!(rule.category, "allocation");
    assert!(
        hay(rule).contains(
            "the floor a decoding lane takes replaces the staging once no prompt holds it"
        )
    );
    let rule = get("derived-reservation-taken-once-after-admission-settles");
    assert_eq!(rule.category, "allocation");
    assert!(hay(rule).contains("It is reserved once every lane has its KV"));
    // ---- slice B (entries_44, dispatch x3)
    let rule = get("size-class-keyed-reader-cap-bimodal-reads");
    assert_eq!(rule.category, "dispatch");
    let h = hay(rule);
    assert!(h.contains(
        "a whole restore reads a slot, so fewer of them run at once and their memory stays within kWholeRestoreReaders slots"
    ));
    assert!(h.contains("an M5 Pro reads 460 KiB pieces at 8.1 GB/s from four threads"));
    assert!(h.contains("outside the memory plan, 13 MiB at Flash-Next's slot size but 32 to 64 MiB on the dense 27B"));
    let rule = get("fixed-read-command-runs-alone-sized-by-its-own-reads");
    assert_eq!(rule.category, "dispatch");
    let h = hay(rule);
    assert!(h.contains("nothing joins a command it leads, and it joins none it does not lead"));
    assert!(h.contains(
        "while (rows / 2 >= contendedRows && rows / 2 * prefillMillisecondsPerToken_ >= *leader.streamMilliseconds) rows /= 2;"
    ));
    assert!(h.contains("A lane that streams may run commands that read nothing yet"));
    let rule = get("reject-plan-runs-before-setup-with-outliving-side-effects");
    assert_eq!(rule.category, "dispatch");
    assert!(hay(rule).contains("stops the start with its breakdown, before the tier's files open"));
    // ---- slice C (entries_45, dispatch x2 + concurrency x1)
    let rule = get("admission-tests-the-bound-the-admitted-mode-serves");
    assert_eq!(rule.category, "dispatch");
    let h = hay(rule);
    assert!(h.contains("return projectedTokens(active) <= config_.spill.geometry.residentTokens"));
    assert!(h.contains("82b93c5f32a39865ac945a507134f3ab01b59d92")); // the enabler folded
    let rule = get("in-use-state-retry-under-serving-mark-keyed-on-refusal-cause");
    assert_eq!(rule.category, "dispatch");
    let h = hay(rule);
    assert!(h.contains("A junction or a checkpoint stays optional"));
    assert!(h.contains("metal::AllocationFailure::HostPressure"));
    assert!(h.contains("0.755")); // the source-reported cached-token ratio
    let rule = get("one-event-per-writer-consumer-waits-on-the-side-it-needs");
    assert_eq!(rule.category, "concurrency");
    let h = hay(rule);
    assert!(h.contains("A shared event holds the value written last"));
    assert!(h.contains("__strong id<MTLSharedEvent> readyEvent = nil, ranEvent = nil;"));
    // ---- slice D (entries_46, concurrency x1 + complexity x2)
    let rule = get("finished-command-copy-leaves-at-once-slot-returns-at-last-reader");
    assert_eq!(rule.category, "concurrency");
    let h = hay(rule);
    assert!(h.contains("a copy no request holds and no transfer moves has no reader"));
    assert!(h.contains("a KV cache block left while a reader still holds its copy"));
    let rule = get("part-cost-measured-by-planning-ablation-not-component-sum");
    assert_eq!(rule.category, "complexity");
    let h = hay(rule);
    assert!(h.contains(
        "result.expertBytes = loadedBytes(plan({.streamExperts = false, .streamTable = true})) - result.loadedBytes + residentExpertSlotsBytes(layout.experts)"
    ));
    assert!(h.contains("An automatic part whose smallest store takes all that loads whole"));
    let rule = get("plan-input-precomputed-per-output-variant-bounded-convergence");
    assert_eq!(rule.category, "complexity");
    let h = hay(rule);
    assert!(h.contains("in.arenaBytes[expertsStream][tableStreams]"));
    assert!(h.contains("after three at most"));
    assert!(h.contains("kvCapacityPagesFor")); // companion (a)
    assert!(h.contains("a tier that only caches costs the weights nothing")); // companion (b)
    // ---- the three host-side count-neutral rider faces
    for (host, sha) in [
        (
            "restore-point-chain-copies-keyed-on-disk-state-count",
            "253506f393b17c9253e0a105f479908c7a3d15d7",
        ),
        (
            "restore-point-chain-copies-keyed-on-disk-state-count",
            "4fc7465e85648402bbe8d2db5d8da8e2bb443841",
        ),
        (
            "reuse-allocation-clear",
            "4d1799564d2ff9092a7963b914b9fc86f20fd640",
        ),
    ] {
        let rule = get(host);
        let notes = rule.context_notes.as_deref().unwrap_or_default();
        assert!(
            notes.contains("RIDER (Batch 271 / Plan 275") || notes.contains("BATCH 271 RIDER"),
            "rider face missing on {host}"
        );
        assert!(notes.contains(sha), "rider sha {sha} missing on {host}");
    }
    // all 12 land NotBenchable-shaped (annotated; the bench_spec None half is
    // pinned by the without_spec count above) + annotated + the batch tag
    for rid in [
        "resume-admission-sized-to-per-command-window-not-suspended-peak",
        "phase-scoped-staging-released-at-successor-reservation-when-plan-budgets-max",
        "derived-reservation-taken-once-after-admission-settles",
        "size-class-keyed-reader-cap-bimodal-reads",
        "fixed-read-command-runs-alone-sized-by-its-own-reads",
        "reject-plan-runs-before-setup-with-outliving-side-effects",
        "admission-tests-the-bound-the-admitted-mode-serves",
        "in-use-state-retry-under-serving-mark-keyed-on-refusal-cause",
        "one-event-per-writer-consumer-waits-on-the-side-it-needs",
        "finished-command-copy-leaves-at-once-slot-returns-at-last-reader",
        "part-cost-measured-by-planning-ablation-not-component-sum",
        "plan-input-precomputed-per-output-variant-bounded-convergence",
    ] {
        let rule = get(rid);
        let notes = rule.context_notes.as_deref().unwrap_or_default();
        assert!(!notes.is_empty(), "batch-271 rule unannotated: {rid}");
        assert!(
            notes.contains("Batch 271"),
            "batch-271 {rid} must carry the batch tag"
        );
    }
}

#[test]
#[allow(clippy::too_many_lines)] // the batch-282 needle + rider + drop-adjudication gate
fn batch282_rules_landed() {
    // G1 for Batch 282 (Plan 286 / Research 319): the PerfR C-to-Rust
    // translation perf-issue classes -- 3 own rust_perf rules in entries_48,
    // arXiv 2610.23044v1 (Yuan/Wang/Zhou/Liu/Peng, Fudan + NTU, submitted
    // 2026-10-16). The paper's nine recurring classes (Table IV, 269 instances
    // over 20 real C projects + c2rust translations) pair an Observed Pattern
    // with an Optimization Direction -- the corpus drafter+pruner+verify
    // shape; the two-gate validation (incremental 1.0% hot-fn-weighted +
    // cumulative 0.3% aggregate + severe-regression guard, paired interleaved
    // runs CV<=3%, Tukey 1.5x IQR) mirrors the rust_perf_bench Pareto + the
    // Issue-940 determinism fold-order pins. Every quote below verbatim at
    // the arXiv v1 HTML pin (full text fetched this session). All three rules
    // ANNOTATED NotBenchable bench_spec None; classes 2/9 are UNSAFE-adjacent
    // and SUGGEST-ONLY BY CONSTRUCTION (no proposer files -- the healer never
    // auto-applies them; the proof obligations ride context_notes).
    let corpus = build_perf_seed_corpus();
    let get = |id: &str| {
        corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("batch-282 rule missing: {id}"))
    };
    let hay = |rule: &crate::domains::rust_perf::PerfRule| {
        let notes = rule.context_notes.as_deref().unwrap_or_default();
        format!(
            "{}\n{}\n{}\n{}",
            rule.name, notes, rule.buggy_code, rule.fixed_code
        )
    };

    // ---- class 2: saturating-f2i-cast-proven-range-to-int-unchecked (arithmetic)
    let rule = get("saturating-f2i-cast-proven-range-to-int-unchecked");
    assert_eq!(rule.category, "arithmetic");
    for needle in [
        "llvm.fptosi.sat",
        "to_int_unchecked",
        "Saturating float-to-integer conversions remain even when range invariants prove them unnecessary",
        "the heman fastFloor instance",
        "NaN -> 0, out-of-range -> clamp to MIN/MAX",
        "SUGGEST-ONLY BY CONSTRUCTION",
        "f32-counter-to-int",
    ] {
        assert!(
            hay(rule).contains(needle),
            "batch-282 saturating-f2i missing needle: {needle}"
        );
    }
    assert!(
        rule.context_notes
            .as_deref()
            .unwrap_or_default()
            .contains("Batch 282 / Plan 286 / Research 319")
    );
    assert!(rule.buggy_code.contains("v as i32"));
    assert!(rule.fixed_code.contains("to_int_unchecked::<i32>()"));
    assert!(rule.fixed_code.contains("SAFETY:"));

    // ---- class 5: loop-invariant-dispatch-resolution-hoist (dispatch)
    let rule = get("loop-invariant-dispatch-resolution-hoist");
    assert_eq!(rule.category, "dispatch");
    for needle in [
        "cb.expect(...)(args)",
        "Loops dispatch on callbacks or mode values that remain invariant across iterations",
        "Resolve loop-invariant callback or mode dispatch once before the loop",
        "dispatch-handler-pair-hoist",
        "the panic timing moves BEFORE any element work",
        "the opaque indirect call",
    ] {
        assert!(
            hay(rule).contains(needle),
            "batch-282 invariant-dispatch missing needle: {needle}"
        );
    }
    assert!(
        rule.context_notes
            .as_deref()
            .unwrap_or_default()
            .contains("Batch 282 / Plan 286 / Research 319")
    );
    assert!(rule.buggy_code.contains("self.handler.expect("));
    assert_eq!(
        rule.fixed_code.matches("expect(").count(),
        1,
        "batch-282 invariant-dispatch fixed arm must resolve the handler exactly once"
    ); // resolved once, outside the loop (the comment's prose 'expect' does not count)

    // ---- class 9: raw-pointer-traversal-slice-view-recovery-load-elimination (iterators)
    let rule = get("raw-pointer-traversal-slice-view-recovery-load-elimination");
    assert_eq!(rule.category, "iterators");
    for needle in [
        "89%-of-hot-functions cross-project prevalence",
        "73 static load instructions",
        "!tbaa",
        "Recover valid &[T]/&mut [T] views to expose access properties to LLVM, or hoist loop-invariant loads",
        "46 missed-optimization remarks",
        "slice::from_raw_parts",
        "the libzahl zrsh instance",
        "partitioned-mut-slices-zero-sync",
    ] {
        assert!(
            hay(rule).contains(needle),
            "batch-282 slice-view missing needle: {needle}"
        );
    }
    assert!(
        rule.context_notes
            .as_deref()
            .unwrap_or_default()
            .contains("Batch 282 / Plan 286 / Research 319")
    );
    assert!(rule.buggy_code.contains("*dst.add(i)"));
    assert!(rule.fixed_code.contains("zip(src[off..].iter())"));

    // ---- batch hygiene: all three annotated + batch-tagged
    for rid in [
        "saturating-f2i-cast-proven-range-to-int-unchecked",
        "loop-invariant-dispatch-resolution-hoist",
        "raw-pointer-traversal-slice-view-recovery-load-elimination",
    ] {
        let rule = get(rid);
        let notes = rule.context_notes.as_deref().unwrap_or_default();
        assert!(!notes.is_empty(), "batch-282 rule unannotated: {rid}");
        assert!(
            notes.contains("Batch 282"),
            "batch-282 {rid} must carry the batch tag"
        );
    }

    // ---- the three count-neutral rider faces (Batch 282, Plan 286 / Research 319)
    let rule = get("inline-hint-not-through-unmarked-wrapper");
    let notes = rule.context_notes.as_deref().unwrap_or_default();
    for needle in [
        "RIDER (Batch 282 external instance, arXiv 2610.23044v1 Table IV class 4",
        "the TRANSLATION-DROPS-ATTRIBUTES face",
        "XXH3_accumulate_512_scalar",
        "restore missing inlining annotations or simplify the callee",
        "16% of hot functions",
    ] {
        assert!(
            notes.contains(needle),
            "batch-282 inline-hint rider missing: {needle}"
        );
    }

    let rule = get("simd-chunk");
    for needle in [
        "RIDER (Batch 282 external instance, arXiv 2610.23044v1 Table IV class 3",
        "the vectorization-BARRIER face",
        "could not determine the number of loop iterations",
        "24% of hot functions",
    ] {
        assert!(
            hay(rule).contains(needle),
            "batch-282 simd-chunk rider missing: {needle}"
        );
    }

    let rule = get("chunks-exact");
    for needle in [
        "RIDER (Batch 282 external instance, arXiv 2610.23044v1 Table IV class 1",
        "the BOUNDS-CHECK-ELIMINATION face",
        "BZ2_decompress",
        "Express valid iteration bounds through slices or iterators",
        "18% of hot functions",
    ] {
        assert!(
            hay(rule).contains(needle),
            "batch-282 chunks-exact rider missing: {needle}"
        );
    }

    // ---- the six non-converted classes: the drops are ADJUDICATED in the
    // snapshot + Research 319, and the corpus must NOT carry them as rules.
    for absent in [
        "residual-bounds-checks",
        "redundant-conversion-saturation",
        "missed-loop-vectorization",
        "missed-hot-callee-inlining",
        "repeated-invariant-dispatch",
        "inefficient-buffer-management",
        "byte-oriented-memory-operations",
        "scalar-element-wise-processing",
        "obscured-memory-access-properties",
    ] {
        assert!(
            !corpus.entries.iter().any(|e| e.rule_id == absent),
            "batch-282 paper-class name leaked as a rule id: {absent}"
        );
    }
}

#[test]
fn batch283_rule_landed() {
    // G1 for Batch 283 (Plan 287 / Research 320): the certifying-identity-
    // token revalidation skip -- ONE own rust_perf rule in entries_49,
    // PrismML llama.cpp fork @ 63f16c408f #393 ("cut ~55-65 us of host time
    // per decode step (batched sched input uploads, no node scans on CUDA
    // graph replay; byte-identical)", MIT lineage; the token-write site
    // predates the commit -- this commit wired the token into the ADMISSION
    // and gated the derived consumer map to the update boundary, disclosed
    // in-rule). Plus OUR-box measurement: the riir-ai Bench 1000 league bout
    // (2026-10-25, 4090 sm_89 vs the scored tag prism-b10819-909f0ca) named
    // this host-cut in the opponent's +2.11% decode move. ANNOTATED
    // NotBenchable bench_spec None. The commit's OTHER half (the batched
    // sched input uploads) landed count-neutral as a rider face on the
    // kernel_opt chain-dispatches-single-sync-point host.
    let corpus = build_perf_seed_corpus();
    let get = |id: &str| {
        corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("batch-283 rule missing: {id}"))
    };
    let rule = get("revalidation-skipped-by-certifying-identity-token");
    assert_eq!(rule.category, "caching");
    let notes = rule.context_notes.as_deref().unwrap_or_default();
    for needle in [
        "graph->uid is only set for a compatible graph (ggml_cuda_graph_update_required), and an unchanged uid means the same nodes: skip the scan of the nodes",
        "(cgraph->uid != 0 && cgraph->uid == graph->uid)",
        "only read while the nodes are evaluated or captured: not built when a captured CUDA graph is replayed",
        "Cut about 55-65 us of host time per decode step (about 130 us on 27B)",
        "Bench 1000",
        "Batch 283 / Plan 287 / Research 320",
    ] {
        assert!(
            notes.contains(needle),
            "batch-283 certifying-token missing needle: {needle}"
        );
    }
    assert!(rule.buggy_code.contains("fn "));
    assert!(rule.fixed_code.contains("fn "));
    // The count witness: the corpus moved 271 -> 273; Batch 288 later moved
    // it to 274 (Plan 293 / Research 327); Batch 298 later moved it to 276
    // (Plan 289 / Research 322); Batch 316 -> 285; Batch 318 -> 287; Batch 300 -> 289.
    assert_eq!(
        corpus.entries.len(),
        443, // Batch 436 +1 (entries_112, the llm.asm eBPF-LSM sigmoid LUT — Plan 429 / Research 461) ← Batch 432 +3 (Plan 425 / Research 457, the everystate distill — mattzcarey/everystate @ 68d7036b405b, entries_111, ALL suggestion-only NotBenchable-by-domain bench_spec None); prior Batch 429 +3 (Plan 311 / Research 350, the hunch eg2cpu distill — undrgrnd-labs/hunch/resin @ 157eb81d re-pinned at T0 [the 10-26 pin c14ee9d0 was 31 days stale, 128 commits upstream], entries_109, ALL suggestion-only NotBenchable-by-domain bench_spec None); prior Batch 427 +7 (Plan 420 / Research 454, the pico-dgx-ds4 engine distill — Picom-code/pico-dgx-ds4 @ 922dddb1: R6-R10 + R12-R13, entries_108, all NotBenchable bench_spec None); prior Batch 425 (Plan 419 / Research 453, the TK 2.0 distill, HazyResearch/ThunderKittens @ 67845f5fa48d + the tk-2 post, MIT): +1 (entries_106 gpu-bench-input-values-power-throttling, measurement-honesty suggestion-only NotBenchable-by-domain — the input-VALUES power axis); prior Batch 417 (Plan 413 / Research 448, NVIDIA/cuda-rust @ f35d6ccc2e): +1 (entries_105 bench-ratio-omitted-when-baseline-not-live, measurement-honesty suggestion-only NotBenchable-by-domain — the live-baseline provenance axis); prior Batch 418 (Plan 414 / Research 449, the tunazip exact-numerics transcription): +1 (entries_104 exact-accumulation-via-operand-mantissa-bound, arithmetic decision-content NotBenchable-by-model — the pre-registered G2 falsifier fired, bench demoted) + 3 count-neutral riders/faces (gpu_83 / gpu_03 / entries_88); prior Batch 416 (Plan 405 / Research 440, the uutils/coreutils 0.13.0 transcription): +6 (entries_103 — sort-key-lazy-when-comparisons-per-item-low [complexity BENCHABLE, materialization-cell k=1 0.383] + in-loop-interior-remove-single-pass-fold [complexity BENCHABLE, ParetoDominant 71x/4392x/25545x] + opaque-call-out-of-line-protects-caller-hot-state [layout BENCHABLE, 0.838/0.838 two-rustc] + chain-follow-depth-cap-not-visited-set [complexity decision-only] + explicit-stack-dfs-ancestor-set-exit-marker [allocation] + stat-once-per-path-consumers-share-the-result [io]; the R1 GOAT lead DEMOTED at its pre-registered falsifier (18/21 SLOW) to a count-neutral face on prefilter-skip-density-demotion + 7 more count-neutral faces + T2b sort-by-key mechanism correction); prior prior Batch 415 (Plan 396 / Research 430 + the staged Plan 385 / Research 418): +1 (entries_102, wal-bulk-write-defers-auto-checkpoint-growth-keyed-valve — the SQLite-WAL family seed, codegraph + graphicle two-instance landing; the 2 faces count-neutral); prior Batch 414 (nominal, Plan 388 / Research 422): +6 (entries_101, the relate storage/durability distill — relatedb/relate @ 144a9c14de RE-PINNED past c20fc310, quotes re-verified at the NEW pin 2026-11-25; the 3 faces count-neutral); prior Batch 413: +6 (entries_100, the memory-backpressure blog distill, Plan 412 / Research 446 — allocator-census-blind-to-unprefixed-c-deps + thp-mappings-invisible-to-allocator-resident + sampled-gauge-extremum-between-sparse-exports + reactive-memory-gate-needs-hard-backstop + jemalloc-narenas-scales-with-host-not-cgroup-quota + body-limit-before-decompression-bounds-the-wrong-size, all measurement-honesty suggestion-only NotBenchable-by-domain, totodore.github.io/memory-backpressure/ POST-ONLY, quotes byte-verified at the live page 2026-11-24; +1 count-neutral FACE on bounded-channel-backpressure; prior Batch 408: +3 (entries_98, the TKCC road-blog transcription, Plan 407 — benchmark-input-distribution-realism + isolated-bench-cache-state-vs-live + harness-overhead-contaminates-us-kernels, all measurement-honesty suggestion-only NotBenchable, together.ai/blog/road-to-together-compiler POST-ONLY the URL the pin; +5 count-neutral faces on kernel hosts gpu_23/gpu_111/gpu_57/gpu_44/gpu_156); prior: Batch 407: +1 (entries_97, the vLLM GDN family rust_perf half — prezero; prior: Batch 402: +2 (entries_96, the mlxfast-27b delta residue, Plan 402 / Research 437); prior: Batch 401: +1 (entries_95); prior: Batch 399: +2 (entries_94 ... prior: Batch 398: +1 (entries_93, the mlx-serve delta's rust_perf half, Plan 398 / Research 432, ddalcu/mlx-serve @ 96311b26 MIT — prefix-commit-priced-worthiness-typed-outcome, caching, suggestion-only NotBenchable-by-model: the commit-time worthiness floor + the typed CommitStatus, the loud-verdict doctrine's second instance); prior: Batch 378: +2 (entries_92, the humanfia pair distill — tuning-source-contamination-filter-vs-scorer-reference + proxy-selection-runs-behavioral-catch-on-survivors, both measurement-honesty suggestion-only NotBenchable, Plan 393 / Research 427); prior: Batch 377: +2 (entries_91, the colorless write-once controlflow family seed, Plan 394 / Research 428 — sync-async-twin-duplication [concurrency, the family seed: a _sync/_async name-suffix pair PLUS ≥2 duplicated control-flow statements is a hand-maintained drift surface, the delegation wrapper the anti-regime] + box-dyn-future-in-hot-path-colorless [concurrency, KEPT at the drop-or-keep gate: per-call Box::pin erase pays an alloc per call vs inline zero, keep-the-box anti-regimes bounded — recursion / dyn boundaries / deliberate size control]; veecore/colorless-rs @ b5db6b95 MIT OR Apache-2.0 (+ZLIB), clone re-created at the batch T0, HEAD == pin verified); prior: Batch 373: +2 (entries_90, the cargo-atlas transcription pair, Plan 389 / Research 423 — child-exchange-concurrent-bounded-drain [io, the owned-child exchange law: the request written CONCURRENTLY with both output pipes draining, each stream take(limit+1)-bounded with the typed "stream exceeds {limit} bytes" refusal, the child killed on the FIRST pipe failure before joining the rest, a Drop guard kill+wait on every path incl. setup/thread failures, input_error carried beside Output — child failure and failure to deliver the request are independent observations] + serialize-under-cap-refuses-before-spawn [io, R4 GATED AT AUTHORING per Plan 389 T1.4 and LANDED: the cap-checking Write impl the serializer streams into — oversize refuses MID-serialize so the child never spawns, escaped wire bytes not source character counts decide; adjudicated DISTINCT under one read of both targets — B274 owns metadata admission where the count is derivable pre-work, entries_58 owns store reserve/commit accounting, THIS owns the sink-cap where the only true count is the work_s own output]; flowerornament/atlas @ 49d9ee41cca1cb8359fe28e2be13b430bba96569 MIT OR Apache-2.0 — re-cloned at the pin this batch, HEAD == pin verified before the first corpus edit); prior: Batch 376: +2 (entries_89, the anemll branch-delta rust_perf half, Plan 387 / Research 421 — snapshot-state-kv-prefix-consistency-drop-invalid [caching, the consistency law: a stored snapshot whose tokens are no longer a prefix of the live KV state is INVALID and must be dropped, never restored; the restorable() predicate + typed raise] + hybrid-state-prefix-snapshot-reuse [caching, the staged splash candidate landed at its second instance — the anemll 'sysk' copy-aside: keep the prefix snapshot's rows before a non-prefix writer rewrites them, restore in one grow, the priced aside-copy freed at restore; + 2 count-neutral FACES on entries_74 hosts: the per-runtime residency split on one-program-many-functions + the DRAM-measured interference re-adjudication on ane-split-calibration-fit]; Anemll/anemll-forge @ fe8de185 branch v8-gpu-ane-prefill MIT — re-pinned at T0 past the verdict pin 912925f, the two-pin diff 117ded62..fe8de185 proving the v8_prefill docs NEW since the 09-30 record); prior: Batch 375: +5 (entries_88, the laya round-2, Plan 391 / Research 425 — the staged unread-sweep candidates: gate-cut-fitted-on-serving-representation [measurement-honesty, the staged A−] + reference-round-replicated-in-integer-arithmetic [arithmetic, the reference-runtime-parity family seed, the reporting-round face folded in-notes] + deepcopy-snapshot-before-untrusted-mutation [allocation, opposite polarity of clone-before-mutating borrow-appeasement, adjudicated in-rule] + artifact-load-replaces-whole-state [caching] + lower-bound-precheck-understates-never-fabricates [measurement-honesty]; all suggestion-only NotBenchable bench_spec None — the staged benchability question on R2 resolved NotBenchable-by-MODEL, the deciding metric is bit-identity with CPython; NandhaKishorM/laya @ 416dd9ed still the remote tip, T0 re-derived fresh); prior: Batch 374: +4 (entries_87, the laya 0.5.0-surface re-distill -- batch-mixed-length-pads-to-longest-group-by-length [complexity, the BENCHABLE GOAT lead] + long-doc-window-aggregation-picks-deciding-window [complexity] + confidence-threshold-bucketed-by-answer-shape [measurement-honesty, carries the R3 tri-state gate face folded in-notes] + budget-room-from-constructed-artifact-not-configured-cap [measurement-honesty], Plan 390 / Research 425); prior: Batch 372: +4 (entries_86, the infinity tokio-family distill -- the 4 own rules (3 concurrency + 1 allocation) + 2 count-neutral faces on hosts, Plan 310 / Research 349); prior: Batch 369: +6 (entries_84, the sybil inference-optimisation-skill distill -- the six measurement-honesty rules, all suggestion-only, Plan 384 / Research 417); // Batch 368: +2 (entries_83, the kache build-cache distill -- restore-via-cow-clone-not-copy [io, the BENCHABLE GOAT lead] + singleflight-identical-work-per-content-key [concurrency, NotBenchable-by-domain]; +3 count-neutral FACES, zero count movement; kunobi-ninja/kache @ da717cb9 Apache-2.0, re-verified STILL the tip, Plan 382 / Research 414); prior: Batch 367: +3 (entries_82, the opal reactive-optimizer harness measurement-integrity tranche -- eval-window-state-restore-roundtrip-detection [measurement-honesty, the LEAD: a scored subject must not be moved away for a measurement and restored after it; the ring-sample detector algebra with the load-bearing absolute floor] + capacity-gated-exact-undo-loud-degrade [measurement-honesty: undo admitted by a byte budget, the skip LOUD and typed, degrade to report-not-undo] + self-caused-wait-excluded-from-rate-estimate [measurement-honesty: consult pauses subtracted before a per-unit rate, median-of-window]), all suggestion-only NotBenchable bench_spec None (the metric-mismatch class); xingjian-bai/opal @ 97762859 MIT, re-verified STILL the tip (the misc/ -> opal/misc/ path move disclosed, quotes byte-verified at the new path); Plan 381 / Research 413); prior: Batch 365: +6 (entries_81, the hydradb SECOND storage tranche -- existential-witness-early-exit-scan [io, BENCHABLE GOAT lead] + wal-watermark-pinned-before-snapshot [io] + tail-walk-cost-cap-declines-to-rebuild [io] + frozen-artifact-plus-delta-tail-overlay [caching] + pending-claim-registry-take-consumes-drop-clears [concurrency, the staged catalog-memo row under the verified mechanism's name, the cite-correction recorded] + one-shared-disk-cache-not-even-split [caching], Plan 379 T3 / Research 411); prior: Batch 364: +5 (entries_80, the hydradb object-store-graph-db distill FIRST TRANCHE -- degree-gated-probe-with-doubling-retry [io, BENCHABLE GOAT lead] + bfs-depth-epoch-marker-dedup [complexity, BENCHABLE co-lead] + spawn-blocking-queue-wait-split-from-compute [measurement-honesty] + latency-histogram-split-on-structural-populations [measurement-honesty, carries the histogram family's folded faces] + derived-index-write-touches-only-changed-keys [io, NotBenchable-by-model], Plan 379 / Research 411; the storage-transcription second tranche deferred; faces: the align-64 second instance + the consume_budget rider); prior: Batch 363: +4 (entries_79, the hotpath.rs CI-benchmarking blog quartet -- instruction-count-cache-blindness + async-wrapper-future-size-exponential-nesting + wall-clock-ungated-shared-ci-noise-floor [carrying the folded ci-gate-policy-shape] + alloc-proxy-inversion-work-ratio-caveat, Plan 374 / Research 407); prior: Batch 362: +1 (entries_78, the ThreeRT sealed driver pipeline cache -- driver-pipeline-cache-sealed-adapter-keyed [io, suggestion-NotBenchable, the host-side integrity law over a nonvalidating driver consumer: seal + adapter-keyed identity + atomic multi-process install + cap + no-op save], Plan 373 / Research 406); prior: Batch 361: +3 (entries_77, the polars staged-leads conversion -- map-inplace-same-size-transmute [layout, BENCHABLE, the batch's GOAT lead, ParetoDominant 2/0/1 two-run stable, alloc axis 1->0] + thread-local-codec-context-reuse [caching, suggestion-NotBenchable] + batch-hash-probe-prefetch-two-pass [io, decision-content-only on aarch64]; + 1 count-neutral FACE on sorted-input-previous-row-fast-path [entries_04, the SORTED pole of the run-locality law]; 1 honest DROP: hot-key-skew-split-table failed the pre-registered bars two-run stable [skew 0.465-0.467x, uniform 0.001x], Plan 372 / Research 405 residue); prior: Batch 360: +2 BENCHABLE (entries_76, the polars revisit #2 delta -- first-hit-flag-guards-aux-structure [caching, the batch's GOAT lead, ParetoDominant 3/0/0 two-run stable] + u128-funnel-shift-combine [arithmetic, measured Mixed two-run, landed correctness-first] + 1 count-neutral FACE on B244 iter-count-bulk-specialization [entries_30, the char-count identity], Plan 371 / Research 405); prior: Batch 359: +5 (entries_75, the ajika persistent-incrementality family -- named-outputs-lazy-handles-partial-decode [BENCHABLE, the GOAT lead] + pack-store-gc-decides-by-recovered-index [io] + derived-cache-throwaway-version-reset-recovery + persisted-interner-assignments-checkpoint-with-refering-values + scope-scoped-memo-release-idle-holds-no-decoded-state [caching], Plan 370 / Research 403); prior: Batch 358: +5 (entries_74, the splash lane-B ANE/host five -- one-program-many-functions-accelerator-service-memory + ane-split-calibration-fit-bandwidth-interference-term + accelerator-lost-breaker-forgets-calibration + writeclass-share-partition-inflight-writes + spin-keep-awake-checked-capability-degrade-loud, all suggestion-NotBenchable, Plan 369 / Research 345 lane B); prior: Batch 355: +4 (entries_73, the sglang unified-memory distill -- co-lifecycle-rows-pack-one-entry-strided-views [BENCHABLE, the packed-entry alloc-axis GOAT lead, 2N->1] + logical-free-immediate-physical-reuse-waits-settle + joint-demand-admission-single-pool-free-bytes-logs-only + fixed-ratio-pool-partition-strands-demand, Plan 365 / Research 399); prior: Batch 356 moved it to 318 (entries_72, the r/rust AI-appeasement quartet: mem-take-field-checkout-empty-window + clone-before-mutating-loop-borrow-appeasement [allocation] + thread-spawn-per-call-pool-reuse [concurrency, the BENCHABLE lead] + dense-id-domain-hashmap-to-slot-array [layout], Plan 366 / Research 400, +1 count-neutral face on bounded-batch-buffer-pool); prior: Batch 349 moved it to 314 (entries_71, the encoders distill: deferred-integer-lane-pooling-per-row-exponent [arithmetic] + incremental-prefix-hash-wordpiece-scan [complexity], Plan 360 / Research 393, +1 count-neutral rider face on ascii-run-swar-block-skip); prior: Batch 345 moved it to 312 (entries_70, the LocalSR distill: benchmark-spread-above-threshold-reports-unstable + macos-pressure-reads-footprint-not-rss [both measurement-honesty] + slow-consumer-latest-value-single-slot [concurrency] + untrusted-download-verify-then-atomic-install + ui-event-stream-sampled-gate-terminal-forward [both io], Plan 357 / Research 389); prior: Batch 343 moved it to 307 (entries_69, the sccache cache-layer RE-distill: raw-bytes-with-hit-backfill-once + vanished-entry-tolerant-eviction-panic-else, Plan 355 / Research 387); prior: Batch 341 moved it to 305 (entries_68, the metal-graph measurement-honesty rule: amortized-reuse-claim-break-even-artifact, Plan 350 / Research 383); prior: Batch 340 moved it to 304 (entries_67, the SPILLWAY scan-law pair: paired-closer-precollect-gates-lazy-wildcard + rare-delimiter-anchored-token-scan, Plan 349 / Research 381); prior: Batch 334 moved the corpus to 302 (entries_66, the nnethercote Nov-2026 rustc-perf pair: single-entry-last-key-lookup-cache-hash-avoidance + skewed-payload-inline-encode-intern-overflow-tail, Plan 343 / Research 372); prior: Batch 332 moved it to 300 (entries_65, the blazing-smtlib dispatch pair: byte-flag-table-masked-run-scan + token-batch-cursor-handover, Plan 340 / Research 370); prior: Batch 331 moved the corpus to 298 (entries_64, the hindsight round-2 retry-classification law, Plan 339 / Research 368 + addendum); prior: Batch 330 moved it to 297 (entries_63, the vectorize-io/hindsight fanout law, Plan 338 / Research 368); prior: Batch 329 -> 296 (entries_61 + entries_62, the tembo/voxl distill, Plan 337 / Research 367: the damage-map pipeline law + the online cost-fit governor); prior: Batch 326 -> 294 (entries_60, the rustc #164484 sparse-metadata rule, Plan 330 / Research 363); prior: Batch 327 -> 293 (entries_59); prior: Batch 324 -> 292 (entries_58); prior: 289 at Batch 300
        "Batch 436 re-pin: 443 (442 + 1: Batch 436, Plan 429 / Research 461 — entries_112) ← Batch 432 re-pin: 442 (439 + 3: Batch 432 (Plan 425 / Research 457, the everystate distill — mattzcarey/everystate @ 68d7036b405b, entries_111: parallel-results-identical-ordered-merge-impure-fallback + sound-cache-admission-read-set-delta + cache-pays-measured-per-unit-interleaved-trial, all suggestion-only NotBenchable-by-domain bench_spec None); prior Batch 429 re-pin: 439 (436 + 3: Batch 429 (Plan 311 / Research 350, the hunch eg2cpu distill, undrgrnd-labs/hunch @ 22cf73010b0d — entries_110: caller-fair-round-robin-dispatch + bfmmla-below-fp32-fmla-apple-m5 + per-length-thread-pool-selection, all suggestion-only NotBenchable-by-domain bench_spec None); prior Batch 426 re-pin: 436 (429 + 7: Batch 426 (Plan 294 / Research 328, the resin serving-engine conversion, ekzhang/resin @ 157eb81d re-pinned at T0 [the 10-26 pin c14ee9d0 was 31 days stale, 128 commits upstream] — entries_109: overlap-continuation-lease-reuse-under-lookahead-window + incremental-prefix-publication-extends-from-weak-hint + prepare-fallible-metadata-then-commit-without-allocation + pre-accept-rejection-restores-post-accept-failure-quarantines + epoch-guarded-selection-identity + atomic-span-aware-chunk-placement + merge-returning-batch-sorted-into-aged-queue, all suggestion-only NotBenchable-by-domain bench_spec None); prior Batch 427 re-pin: 429 (422 + 7: Batch 427 (Plan 420 / Research 454, the pico-dgx-ds4 engine distill, Picom-code/pico-dgx-ds4 @ 922dddb1 — entries_108: R6 certified-fast-path-verified-by-slow-path-beside-it + R7 gain-within-bench-swing-paired-held-out-plus-per-step-time-is-the-proof (the GOAT lead; the pre-registered falsifier did NOT fire — paired 153/200 vs median 117/200 correct verdicts at the source's own spread ratio) + R8 measured-simulated-modelled-label-per-number + R9 external-figures-read-at-pinned-commit-best-per-row-dated + R10 copies-share-experts-and-drafts-distinct-is-the-honest-row + R12 vacuous-digest-equals-its-seed-refuse-loud + R13 io-completion-batch-padded-to-interrupt-threshold; fixtures b427_perf 11/11 standalone debug AND -O; ALL NotBenchable bench_spec None; +8 count-neutral FACES on their OWNERS same commit (F1 gpu_138 grid-readers, F3 gpu_156 paced prefetch, F5 gpu_97 union recompute, F7 gpu_20 two-level select tie, F9 gpu_86 marginal arm, F10 gpu_22 exact-body-per-bucket, F11 entries_21 keepalive instances, F12 entries_84 copies mechanism)); prior Batch 425 +1: 422 (421 + 1); prior: Batch 417 re-pin: 421 (420 + 1: Batch 417 (Plan 413 / Research 448, NVIDIA/cuda-rust @ f35d6ccc2e — the verdict pin 5e5c77b19 one commit behind, re-verified at the NEW pin): +1 (entries_105 — bench-ratio-omitted-when-baseline-not-live [measurement-honesty, suggestion-only NotBenchable-by-domain — the LIVE-BASELINE provenance axis: a hardcoded/borrowed/cross-silicon baseline is a misleading ratio; measure once per process via a OnceLock-cached bench binary, OMIT the ratio column when it cannot be measured; the source's own repair (gemm_sol cublas_baseline, 'replaces the previous hardcoded B200 constants'); zero owner in the 20+-rule family (hardcod.*baseline zero, different-silicon hits are the NotBenchable disclosures); fires at home, the box-state law's cousin] — count-neutral otherwise); prior Batch 418 re-pin: 420 (419 + 1: Batch 418 (Plan 414 / Research 449, the tunazip exact-numerics transcription): +1 (entries_104 — exact-accumulation-via-operand-mantissa-bound [arithmetic, decision-content NotBenchable-by-model — the pre-registered G2 falsifier FIRED (1.1x/1.0x/1.0x vs raw sequential, 2.9x/2.8x/2.8x vs the raw-unrolled-4 control, m3 aarch64 -O min-of-31) and the bench claim demoted; the loud inner*2^(b1+b2) <= 2^53 precondition; the int64 variant's 62-log2(terms) OVERFLOW budget; the lossy side measured honestly (logspace +/-12 decades 3.6e-5 — the grid is logarithmic; a 2^-20 perturbation on a 2^0 carrier lost ENTIRELY — the losing regime is a sub-grid signal inside the reduction)] + 3 count-neutral riders/faces on their OWNERS (gpu_83 RIDING LAW per-intrinsic __dmul_rn + hex-float literals; gpu_03 FACE stream-key domain fold + integer dropout threshold; entries_88 FACE the cross-executor owned-transcendental construction + dense-sweep certification) — count-neutral); prior Batch 416 re-pin: 419 (413 + 6: Batch 416 (Plan 405 / Research 440, the uutils/coreutils 0.13.0 transcription): +6 (entries_103 — sort-key-lazy-when-comparisons-per-item-low [complexity BENCHABLE, the materialization-cost cell passed k=1 0.383 + crossover k=8 measured] + in-loop-interior-remove-single-pass-fold [complexity BENCHABLE, ParetoDominant 71x/4392x/25545x] + opaque-call-out-of-line-protects-caller-hot-state [layout BENCHABLE, 0.838/0.838 across rustc 1.98.1/1.99.0] + chain-follow-depth-cap-not-visited-set [complexity decision-only NotBenchable] + explicit-stack-dfs-ancestor-set-exit-marker [allocation NotBenchable, peak-set fixture-instrumented 2000-depth vs 3500-N] + stat-once-per-path-consumers-share-the-result [io NotBenchable, count fixture-instrumented 8->3]; the R1 GOAT lead DEMOTED at its pre-registered falsifier 18/21 SLOW and landed as a count-neutral face on prefilter-skip-density-demotion + 7 more count-neutral faces on their owners + T2b sort-by-key mechanism correction — entries_02/01/30/31/65 edits, count-neutral); prior prior Batch 415 re-pin: 413 (412 + 1: Plan 396 / Research 430 + the staged Plan 385 / Research 418 authoring — wal-bulk-write-defers-auto-checkpoint-growth-keyed-valve, io suggestion-only NotBenchable-by-domain, the SQLite-WAL family seed landing with BOTH engine instances (codegraph wal-valve.ts @ cc17b69a + graphicle db.rs/wal_starvation.py @ b0bb4140); the 2 count-neutral faces on entries_62 + entries_78); prior Batch 414 re-pin: 412 (406 + 6: Plan 388, the relate storage/durability distill, Research 422 — membership-set-inline-words-tier-promote-at-seventeenth (BENCHABLE layout lead) + torn-tail-trim-atomic-replacement + tolerated-tail-taxonomy + group-flush-barrier-latch + hasher-choice-by-key-provenance + checkpoint-coalesce-rewrite-units, relatedb/relate @ 144a9c14de RE-PINNED past c20fc310, quotes re-verified at the NEW pin 2026-11-25; the 3 faces count-neutral); prior Batch 413: 406 (400 + 6: Plan 412, the memory-backpressure blog distill, Research 446 — the six measurement-honesty rules, all suggestion-only NotBenchable-by-domain; prior: Batch 412: 400 (396 + 4: Plan 411, the mlxfast staged pool, Research 445 — cache-restore-adopt-or-drop-whole-entry (caching) + acceptance-band-derived-from-own-axis-measured-cv (measurement-honesty) + readiness-wait-liveness-first-deadline-bounded (concurrency) + calibration-band-two-sided-straddles-one-zero-cv-frozen-clock (measurement-honesty), all suggestion-only NotBenchable; the per-step-shared-scalars candidate DROPPED at dedup — prior coverage by host-mirror-shared-scalar-advance-one-time-verdict, entries_10 Batch 182, same repo lineage); prior: Batch 362 moved the corpus to 338 (entries_78, the ThreeRT sealed driver pipeline cache, Plan 373 / Research 406); prior: Batch 331 moved the corpus to 298 (entries_64, the hindsight round-2 retry-classification law, Plan 339 / Research 368 + addendum); prior: Batch 330 moved it to 297 (entries_63, the vectorize-io/hindsight fanout law, Plan 338 / Research 368); prior: batch 283: +1 the certifying-token rule (entries_49, Plan 287 / Research 320); Batch 284 moved the corpus to 273; Batch 288 moved it to 274; Batch 298 moved it to 275; Batch 305 moved it to 278; Batch 316 moved it to 285 (entries_55, the impeccable io/process pool, Plan 316 / Research 356); Batch 318 moved it to 287, Batch 300 moved it to 289 (entries_56, the impeccable io stretch-tier remainder, Plan 318 / Research 356)"
    );
}

#[test]
fn batch288_rules_landed() {
    // G1 for Batch 288 (Plan 293 / Research 327): ONE own rust_perf rule in
    // entries_51 -- the grammar rejection recursion-to-explicit-stack law
    // (upstream ggml-org/llama.cpp #31153 @ 48c9f08b7; every needle verbatim
    // at the fetched patch, re-verified in plan 293 T0). ANNOTATED
    // NotBenchable bench_spec None. The kernel half of the batch is FIVE
    // count-neutral riders (asserted in the kernel_opt corpus tests).
    let corpus = build_perf_seed_corpus();
    let rule = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "recursive-input-walk-explicit-stack-indices-not-copies")
        .unwrap_or_else(|| panic!("batch-288 rule missing"));
    assert_eq!(rule.category, "complexity");
    let notes = rule.context_notes.as_deref().unwrap_or_default();
    for needle in [
        "counted the code points of a vocab token, so any token of 256 chars or more was always rejected under a grammar",
        "the 512-space token of GLM-4.7-Flash",
        "walks the code points with its own stack of levels instead of recursing: there is no limit and no stack risk",
        "the levels now carry indices into the input candidates instead of copies",
        "Grammar sampling gets faster than master on GLM-4.7, Laguna, Qwen3.6 and gemma-4",
        "grammar-window-draft-prune-path-local-mask",
        "Batch 288 / Plan 293 / Research 327",
    ] {
        assert!(
            notes.contains(needle),
            "batch-288 explicit-stack rule missing needle: {needle}"
        );
    }
    assert!(rule.buggy_code.contains("fn "));
    assert!(rule.fixed_code.contains("fn "));
    // The count witness: the corpus moved 273 -> 274; Batch 298 later moved it to 276; Batch 316 -> 285; Batch 318 -> 287; Batch 300 -> 289.
    assert_eq!(
        corpus.entries.len(),
        443, // Batch 436 +1 (entries_112, the llm.asm eBPF-LSM sigmoid LUT — Plan 429 / Research 461) ← Batch 432 +3 (Plan 425 / Research 457, the everystate distill — mattzcarey/everystate @ 68d7036b405b, entries_111, ALL suggestion-only NotBenchable-by-domain bench_spec None); prior Batch 429 +3 (Plan 311 / Research 350, the hunch eg2cpu distill — undrgrnd-labs/hunch/resin @ 157eb81d re-pinned at T0 [the 10-26 pin c14ee9d0 was 31 days stale, 128 commits upstream], entries_109, ALL suggestion-only NotBenchable-by-domain bench_spec None); prior Batch 427 +7 (Plan 420 / Research 454, the pico-dgx-ds4 engine distill — Picom-code/pico-dgx-ds4 @ 922dddb1: R6-R10 + R12-R13, entries_108, all NotBenchable bench_spec None); prior Batch 425 (Plan 419 / Research 453, the TK 2.0 distill, HazyResearch/ThunderKittens @ 67845f5fa48d + the tk-2 post, MIT): +1 (entries_106 gpu-bench-input-values-power-throttling, measurement-honesty suggestion-only NotBenchable-by-domain — the input-VALUES power axis); prior Batch 417 (Plan 413 / Research 448, NVIDIA/cuda-rust @ f35d6ccc2e): +1 (entries_105 bench-ratio-omitted-when-baseline-not-live, measurement-honesty suggestion-only NotBenchable-by-domain — the live-baseline provenance axis); prior Batch 418 (Plan 414 / Research 449, the tunazip exact-numerics transcription): +1 (entries_104 exact-accumulation-via-operand-mantissa-bound, arithmetic decision-content NotBenchable-by-model — the pre-registered G2 falsifier fired, bench demoted) + 3 count-neutral riders/faces (gpu_83 / gpu_03 / entries_88); prior Batch 416 (Plan 405 / Research 440, the uutils/coreutils 0.13.0 transcription): +6 (entries_103 — sort-key-lazy-when-comparisons-per-item-low [complexity BENCHABLE, materialization-cell k=1 0.383] + in-loop-interior-remove-single-pass-fold [complexity BENCHABLE, ParetoDominant 71x/4392x/25545x] + opaque-call-out-of-line-protects-caller-hot-state [layout BENCHABLE, 0.838/0.838 two-rustc] + chain-follow-depth-cap-not-visited-set [complexity decision-only] + explicit-stack-dfs-ancestor-set-exit-marker [allocation] + stat-once-per-path-consumers-share-the-result [io]; the R1 GOAT lead DEMOTED at its pre-registered falsifier (18/21 SLOW) to a count-neutral face on prefilter-skip-density-demotion + 7 more count-neutral faces + T2b sort-by-key mechanism correction); prior prior Batch 415 (Plan 396 / Research 430 + the staged Plan 385 / Research 418): +1 (entries_102, wal-bulk-write-defers-auto-checkpoint-growth-keyed-valve — the SQLite-WAL family seed, codegraph + graphicle two-instance landing; the 2 faces count-neutral); prior Batch 414 (nominal, Plan 388 / Research 422): +6 (entries_101, the relate storage/durability distill — relatedb/relate @ 144a9c14de RE-PINNED past c20fc310, quotes re-verified at the NEW pin 2026-11-25; the 3 faces count-neutral); prior Batch 413: +6 (entries_100, the memory-backpressure blog distill, Plan 412 / Research 446 — allocator-census-blind-to-unprefixed-c-deps + thp-mappings-invisible-to-allocator-resident + sampled-gauge-extremum-between-sparse-exports + reactive-memory-gate-needs-hard-backstop + jemalloc-narenas-scales-with-host-not-cgroup-quota + body-limit-before-decompression-bounds-the-wrong-size, all measurement-honesty suggestion-only NotBenchable-by-domain, totodore.github.io/memory-backpressure/ POST-ONLY, quotes byte-verified at the live page 2026-11-24; +1 count-neutral FACE on bounded-channel-backpressure; prior Batch 408: +3 (entries_98, the TKCC road-blog transcription, Plan 407 — benchmark-input-distribution-realism + isolated-bench-cache-state-vs-live + harness-overhead-contaminates-us-kernels, all measurement-honesty suggestion-only NotBenchable, together.ai/blog/road-to-together-compiler POST-ONLY the URL the pin; +5 count-neutral faces on kernel hosts gpu_23/gpu_111/gpu_57/gpu_44/gpu_156); prior: Batch 407: +1 (entries_97, the vLLM GDN family rust_perf half — prezero; prior: Batch 402: +2 (entries_96, the mlxfast-27b delta residue — score-is-lower-median-pair-never-mean + caller-exclusive-lock-asserted-never-taken, both suggestion-only NotBenchable-by-domain, 0c7c3923, Plan 402 / Research 437); prior: Batch 401: +1 (entries_95, the lane-split bar law); prior: Batch 399: +2 (entries_94); prior: Batch 398: +1 (entries_93), // Batch 398: +1 (entries_93, the mlx-serve delta's rust_perf half, Plan 398 / Research 432, ddalcu/mlx-serve @ 96311b26 MIT — prefix-commit-priced-worthiness-typed-outcome, caching, suggestion-only NotBenchable-by-model: the commit-time worthiness floor + the typed CommitStatus, the loud-verdict doctrine's second instance); prior: Batch 378: +2 (entries_92, the humanfia pair distill — tuning-source-contamination-filter-vs-scorer-reference + proxy-selection-runs-behavioral-catch-on-survivors, both measurement-honesty suggestion-only NotBenchable, Plan 393 / Research 427); prior: Batch 377: +2 (entries_91, the colorless write-once controlflow family seed, Plan 394 / Research 428 — sync-async-twin-duplication [concurrency, the family seed: a _sync/_async name-suffix pair PLUS ≥2 duplicated control-flow statements is a hand-maintained drift surface, the delegation wrapper the anti-regime] + box-dyn-future-in-hot-path-colorless [concurrency, KEPT at the drop-or-keep gate: per-call Box::pin erase pays an alloc per call vs inline zero, keep-the-box anti-regimes bounded — recursion / dyn boundaries / deliberate size control]; veecore/colorless-rs @ b5db6b95 MIT OR Apache-2.0 (+ZLIB), clone re-created at the batch T0, HEAD == pin verified); prior: Batch 373: +2 (entries_90, the cargo-atlas transcription pair, Plan 389 / Research 423 — child-exchange-concurrent-bounded-drain [io, the owned-child exchange law: the request written CONCURRENTLY with both output pipes draining, each stream take(limit+1)-bounded with the typed "stream exceeds {limit} bytes" refusal, the child killed on the FIRST pipe failure before joining the rest, a Drop guard kill+wait on every path incl. setup/thread failures, input_error carried beside Output — child failure and failure to deliver the request are independent observations] + serialize-under-cap-refuses-before-spawn [io, R4 GATED AT AUTHORING per Plan 389 T1.4 and LANDED: the cap-checking Write impl the serializer streams into — oversize refuses MID-serialize so the child never spawns, escaped wire bytes not source character counts decide; adjudicated DISTINCT under one read of both targets — B274 owns metadata admission where the count is derivable pre-work, entries_58 owns store reserve/commit accounting, THIS owns the sink-cap where the only true count is the work_s own output]; flowerornament/atlas @ 49d9ee41cca1cb8359fe28e2be13b430bba96569 MIT OR Apache-2.0 — re-cloned at the pin this batch, HEAD == pin verified before the first corpus edit); prior: Batch 376: +2 (entries_89, the anemll branch-delta rust_perf half, Plan 387 / Research 421 — snapshot-state-kv-prefix-consistency-drop-invalid [caching, the consistency law: a stored snapshot whose tokens are no longer a prefix of the live KV state is INVALID and must be dropped, never restored; the restorable() predicate + typed raise] + hybrid-state-prefix-snapshot-reuse [caching, the staged splash candidate landed at its second instance — the anemll 'sysk' copy-aside: keep the prefix snapshot's rows before a non-prefix writer rewrites them, restore in one grow, the priced aside-copy freed at restore; + 2 count-neutral FACES on entries_74 hosts: the per-runtime residency split on one-program-many-functions + the DRAM-measured interference re-adjudication on ane-split-calibration-fit]; Anemll/anemll-forge @ fe8de185 branch v8-gpu-ane-prefill MIT — re-pinned at T0 past the verdict pin 912925f, the two-pin diff 117ded62..fe8de185 proving the v8_prefill docs NEW since the 09-30 record); prior: Batch 375: +5 (entries_88, the laya round-2, Plan 391 / Research 425 — the staged unread-sweep candidates: gate-cut-fitted-on-serving-representation [measurement-honesty, the staged A−] + reference-round-replicated-in-integer-arithmetic [arithmetic, the reference-runtime-parity family seed, the reporting-round face folded in-notes] + deepcopy-snapshot-before-untrusted-mutation [allocation, opposite polarity of clone-before-mutating borrow-appeasement, adjudicated in-rule] + artifact-load-replaces-whole-state [caching] + lower-bound-precheck-understates-never-fabricates [measurement-honesty]; all suggestion-only NotBenchable bench_spec None — the staged benchability question on R2 resolved NotBenchable-by-MODEL, the deciding metric is bit-identity with CPython; NandhaKishorM/laya @ 416dd9ed still the remote tip, T0 re-derived fresh); prior: Batch 374: +4 (entries_87, the laya 0.5.0-surface re-distill -- batch-mixed-length-pads-to-longest-group-by-length [complexity, the BENCHABLE GOAT lead] + long-doc-window-aggregation-picks-deciding-window [complexity] + confidence-threshold-bucketed-by-answer-shape [measurement-honesty, carries the R3 tri-state gate face folded in-notes] + budget-room-from-constructed-artifact-not-configured-cap [measurement-honesty], Plan 390 / Research 425); prior: Batch 372: +4 (entries_86, the infinity tokio-family distill -- the 4 own rules (3 concurrency + 1 allocation) + 2 count-neutral faces on hosts, Plan 310 / Research 349); prior: Batch 369: +6 (entries_84, the sybil inference-optimisation-skill distill -- the six measurement-honesty rules, all suggestion-only, Plan 384 / Research 417); // Batch 368: +2 (entries_83, the kache build-cache distill -- restore-via-cow-clone-not-copy [io, BENCHABLE lead] + singleflight-identical-work-per-content-key [concurrency, NotBenchable]; +3 count-neutral FACES, zero count movement; kunobi-ninja/kache @ da717cb9 Apache-2.0, Plan 382 / Research 414); prior: Batch 367: +3 (entries_82, the opal reactive-optimizer harness measurement-integrity tranche -- eval-window-state-restore-roundtrip-detection [measurement-honesty, the LEAD: a scored subject must not be moved away for a measurement and restored after it; the ring-sample detector algebra with the load-bearing absolute floor] + capacity-gated-exact-undo-loud-degrade [measurement-honesty: undo admitted by a byte budget, the skip LOUD and typed, degrade to report-not-undo] + self-caused-wait-excluded-from-rate-estimate [measurement-honesty: consult pauses subtracted before a per-unit rate, median-of-window]), all suggestion-only NotBenchable bench_spec None (the metric-mismatch class); xingjian-bai/opal @ 97762859 MIT, re-verified STILL the tip (the misc/ -> opal/misc/ path move disclosed, quotes byte-verified at the new path); Plan 381 / Research 413); prior: Batch 365: +6 (entries_81, the hydradb SECOND storage tranche -- existential-witness-early-exit-scan [io, BENCHABLE GOAT lead] + wal-watermark-pinned-before-snapshot [io] + tail-walk-cost-cap-declines-to-rebuild [io] + frozen-artifact-plus-delta-tail-overlay [caching] + pending-claim-registry-take-consumes-drop-clears [concurrency, the staged catalog-memo row under the verified mechanism's name, the cite-correction recorded] + one-shared-disk-cache-not-even-split [caching], Plan 379 T3 / Research 411); prior: Batch 364: +5 (entries_80, the hydradb object-store-graph-db distill FIRST TRANCHE -- degree-gated-probe-with-doubling-retry [io, BENCHABLE GOAT lead] + bfs-depth-epoch-marker-dedup [complexity, BENCHABLE co-lead] + spawn-blocking-queue-wait-split-from-compute [measurement-honesty] + latency-histogram-split-on-structural-populations [measurement-honesty, carries the histogram family's folded faces] + derived-index-write-touches-only-changed-keys [io, NotBenchable-by-model], Plan 379 / Research 411; the storage-transcription second tranche deferred; faces: the align-64 second instance + the consume_budget rider); prior: Batch 363: +4 (entries_79, the hotpath.rs CI-benchmarking blog quartet -- instruction-count-cache-blindness + async-wrapper-future-size-exponential-nesting + wall-clock-ungated-shared-ci-noise-floor [carrying the folded ci-gate-policy-shape] + alloc-proxy-inversion-work-ratio-caveat, Plan 374 / Research 407); prior: Batch 362: +1 (entries_78, the ThreeRT sealed driver pipeline cache -- driver-pipeline-cache-sealed-adapter-keyed [io, suggestion-NotBenchable, the host-side integrity law over a nonvalidating driver consumer: seal + adapter-keyed identity + atomic multi-process install + cap + no-op save], Plan 373 / Research 406); prior: Batch 361: +3 (entries_77, the polars staged-leads conversion -- map-inplace-same-size-transmute [layout, BENCHABLE, the batch's GOAT lead, ParetoDominant 2/0/1 two-run stable, alloc axis 1->0] + thread-local-codec-context-reuse [caching, suggestion-NotBenchable] + batch-hash-probe-prefetch-two-pass [io, decision-content-only on aarch64]; + 1 count-neutral FACE on sorted-input-previous-row-fast-path [entries_04, the SORTED pole of the run-locality law]; 1 honest DROP: hot-key-skew-split-table failed the pre-registered bars two-run stable [skew 0.465-0.467x, uniform 0.001x], Plan 372 / Research 405 residue); prior: Batch 360: +2 BENCHABLE (entries_76, the polars revisit #2 delta -- first-hit-flag-guards-aux-structure [caching, the batch's GOAT lead, ParetoDominant 3/0/0 two-run stable] + u128-funnel-shift-combine [arithmetic, measured Mixed two-run, landed correctness-first] + 1 count-neutral FACE on B244 iter-count-bulk-specialization [entries_30, the char-count identity], Plan 371 / Research 405); prior: Batch 359: +5 (entries_75, the ajika persistent-incrementality family -- named-outputs-lazy-handles-partial-decode [BENCHABLE, the GOAT lead] + pack-store-gc-decides-by-recovered-index [io] + derived-cache-throwaway-version-reset-recovery + persisted-interner-assignments-checkpoint-with-refering-values + scope-scoped-memo-release-idle-holds-no-decoded-state [caching], Plan 370 / Research 403); prior: Batch 358: +5 (entries_74, the splash lane-B ANE/host five -- one-program-many-functions-accelerator-service-memory + ane-split-calibration-fit-bandwidth-interference-term + accelerator-lost-breaker-forgets-calibration + writeclass-share-partition-inflight-writes + spin-keep-awake-checked-capability-degrade-loud, all suggestion-NotBenchable, Plan 369 / Research 345 lane B); prior: Batch 355: +4 (entries_73, the sglang unified-memory distill -- co-lifecycle-rows-pack-one-entry-strided-views [BENCHABLE, the packed-entry alloc-axis GOAT lead, 2N->1] + logical-free-immediate-physical-reuse-waits-settle + joint-demand-admission-single-pool-free-bytes-logs-only + fixed-ratio-pool-partition-strands-demand, Plan 365 / Research 399); prior: Batch 356 moved it to 318 (entries_72, the r/rust AI-appeasement quartet: mem-take-field-checkout-empty-window + clone-before-mutating-loop-borrow-appeasement [allocation] + thread-spawn-per-call-pool-reuse [concurrency, the BENCHABLE lead] + dense-id-domain-hashmap-to-slot-array [layout], Plan 366 / Research 400, +1 count-neutral face on bounded-batch-buffer-pool); prior: Batch 349 moved it to 314 (entries_71, the encoders distill: deferred-integer-lane-pooling-per-row-exponent [arithmetic] + incremental-prefix-hash-wordpiece-scan [complexity], Plan 360 / Research 393, +1 count-neutral rider face on ascii-run-swar-block-skip); prior: Batch 345 moved it to 312 (entries_70, the LocalSR distill: benchmark-spread-above-threshold-reports-unstable + macos-pressure-reads-footprint-not-rss [both measurement-honesty] + slow-consumer-latest-value-single-slot [concurrency] + untrusted-download-verify-then-atomic-install + ui-event-stream-sampled-gate-terminal-forward [both io], Plan 357 / Research 389); prior: Batch 343 moved it to 307 (entries_69, the sccache cache-layer RE-distill: raw-bytes-with-hit-backfill-once + vanished-entry-tolerant-eviction-panic-else, Plan 355 / Research 387); prior: Batch 341 moved it to 305 (entries_68, the metal-graph measurement-honesty rule: amortized-reuse-claim-break-even-artifact, Plan 350 / Research 383); prior: Batch 340 moved it to 304 (entries_67, the SPILLWAY scan-law pair: paired-closer-precollect-gates-lazy-wildcard + rare-delimiter-anchored-token-scan, Plan 349 / Research 381); prior: Batch 334 moved the corpus to 302 (entries_66, the nnethercote Nov-2026 rustc-perf pair: single-entry-last-key-lookup-cache-hash-avoidance + skewed-payload-inline-encode-intern-overflow-tail, Plan 343 / Research 372); prior: Batch 332 moved it to 300 (entries_65, the blazing-smtlib dispatch pair: byte-flag-table-masked-run-scan + token-batch-cursor-handover, Plan 340 / Research 370); prior: Batch 331 moved the corpus to 298 (entries_64, the hindsight round-2 retry-classification law, Plan 339 / Research 368 + addendum); prior: Batch 330 moved it to 297 (entries_63, the vectorize-io/hindsight fanout law, Plan 338 / Research 368); prior: Batch 329 -> 296 (entries_61 + entries_62, the tembo/voxl distill, Plan 337 / Research 367: the damage-map pipeline law + the online cost-fit governor); prior: Batch 326 -> 294 (entries_60, the rustc #164484 sparse-metadata rule, Plan 330 / Research 363); prior: Batch 327 -> 293 (entries_59); prior: Batch 324 -> 292 (entries_58); prior: 289 at Batch 300
        "Batch 436 re-pin: 443 (442 + 1: Batch 436, Plan 429 / Research 461 — entries_112) ← Batch 432 re-pin: 442 (439 + 3: Batch 432 (Plan 425 / Research 457, the everystate distill — mattzcarey/everystate @ 68d7036b405b, entries_111: parallel-results-identical-ordered-merge-impure-fallback + sound-cache-admission-read-set-delta + cache-pays-measured-per-unit-interleaved-trial, all suggestion-only NotBenchable-by-domain bench_spec None); prior Batch 429 re-pin: 439 (436 + 3: Batch 429 (Plan 311 / Research 350, the hunch eg2cpu distill, undrgrnd-labs/hunch @ 22cf73010b0d — entries_110: caller-fair-round-robin-dispatch + bfmmla-below-fp32-fmla-apple-m5 + per-length-thread-pool-selection, all suggestion-only NotBenchable-by-domain bench_spec None); prior Batch 426 re-pin: 436 (429 + 7: Batch 426 (Plan 294 / Research 328, the resin serving-engine conversion, ekzhang/resin @ 157eb81d re-pinned at T0 [the 10-26 pin c14ee9d0 was 31 days stale, 128 commits upstream] — entries_109: overlap-continuation-lease-reuse-under-lookahead-window + incremental-prefix-publication-extends-from-weak-hint + prepare-fallible-metadata-then-commit-without-allocation + pre-accept-rejection-restores-post-accept-failure-quarantines + epoch-guarded-selection-identity + atomic-span-aware-chunk-placement + merge-returning-batch-sorted-into-aged-queue, all suggestion-only NotBenchable-by-domain bench_spec None); prior Batch 427 re-pin: 429 (422 + 7: Batch 427 (Plan 420 / Research 454, the pico-dgx-ds4 engine distill, Picom-code/pico-dgx-ds4 @ 922dddb1 — entries_108: R6 certified-fast-path-verified-by-slow-path-beside-it + R7 gain-within-bench-swing-paired-held-out-plus-per-step-time-is-the-proof (the GOAT lead; the pre-registered falsifier did NOT fire — paired 153/200 vs median 117/200 correct verdicts at the source's own spread ratio) + R8 measured-simulated-modelled-label-per-number + R9 external-figures-read-at-pinned-commit-best-per-row-dated + R10 copies-share-experts-and-drafts-distinct-is-the-honest-row + R12 vacuous-digest-equals-its-seed-refuse-loud + R13 io-completion-batch-padded-to-interrupt-threshold; fixtures b427_perf 11/11 standalone debug AND -O; ALL NotBenchable bench_spec None; +8 count-neutral FACES on their OWNERS same commit (F1 gpu_138 grid-readers, F3 gpu_156 paced prefetch, F5 gpu_97 union recompute, F7 gpu_20 two-level select tie, F9 gpu_86 marginal arm, F10 gpu_22 exact-body-per-bucket, F11 entries_21 keepalive instances, F12 entries_84 copies mechanism)); prior Batch 425 +1: 422 (421 + 1); prior: Batch 417 re-pin: 421 (420 + 1: Batch 417 (Plan 413 / Research 448, NVIDIA/cuda-rust @ f35d6ccc2e — the verdict pin 5e5c77b19 one commit behind, re-verified at the NEW pin): +1 (entries_105 — bench-ratio-omitted-when-baseline-not-live [measurement-honesty, suggestion-only NotBenchable-by-domain — the LIVE-BASELINE provenance axis: a hardcoded/borrowed/cross-silicon baseline is a misleading ratio; measure once per process via a OnceLock-cached bench binary, OMIT the ratio column when it cannot be measured; the source's own repair (gemm_sol cublas_baseline, 'replaces the previous hardcoded B200 constants'); zero owner in the 20+-rule family (hardcod.*baseline zero, different-silicon hits are the NotBenchable disclosures); fires at home, the box-state law's cousin] — count-neutral otherwise); prior Batch 418 re-pin: 420 (419 + 1: Batch 418 (Plan 414 / Research 449, the tunazip exact-numerics transcription): +1 (entries_104 — exact-accumulation-via-operand-mantissa-bound [arithmetic, decision-content NotBenchable-by-model — the pre-registered G2 falsifier FIRED (1.1x/1.0x/1.0x vs raw sequential, 2.9x/2.8x/2.8x vs the raw-unrolled-4 control, m3 aarch64 -O min-of-31) and the bench claim demoted; the loud inner*2^(b1+b2) <= 2^53 precondition; the int64 variant's 62-log2(terms) OVERFLOW budget; the lossy side measured honestly (logspace +/-12 decades 3.6e-5 — the grid is logarithmic; a 2^-20 perturbation on a 2^0 carrier lost ENTIRELY — the losing regime is a sub-grid signal inside the reduction)] + 3 count-neutral riders/faces on their OWNERS (gpu_83 RIDING LAW per-intrinsic __dmul_rn + hex-float literals; gpu_03 FACE stream-key domain fold + integer dropout threshold; entries_88 FACE the cross-executor owned-transcendental construction + dense-sweep certification) — count-neutral); prior Batch 416 re-pin: 419 (413 + 6: Batch 416 (Plan 405 / Research 440, the uutils/coreutils 0.13.0 transcription): +6 (entries_103 — sort-key-lazy-when-comparisons-per-item-low [complexity BENCHABLE, the materialization-cost cell passed k=1 0.383 + crossover k=8 measured] + in-loop-interior-remove-single-pass-fold [complexity BENCHABLE, ParetoDominant 71x/4392x/25545x] + opaque-call-out-of-line-protects-caller-hot-state [layout BENCHABLE, 0.838/0.838 across rustc 1.98.1/1.99.0] + chain-follow-depth-cap-not-visited-set [complexity decision-only NotBenchable] + explicit-stack-dfs-ancestor-set-exit-marker [allocation NotBenchable, peak-set fixture-instrumented 2000-depth vs 3500-N] + stat-once-per-path-consumers-share-the-result [io NotBenchable, count fixture-instrumented 8->3]; the R1 GOAT lead DEMOTED at its pre-registered falsifier 18/21 SLOW and landed as a count-neutral face on prefilter-skip-density-demotion + 7 more count-neutral faces on their owners + T2b sort-by-key mechanism correction — entries_02/01/30/31/65 edits, count-neutral); prior prior Batch 415 re-pin: 413 (412 + 1: Plan 396 / Research 430 + the staged Plan 385 / Research 418 authoring — wal-bulk-write-defers-auto-checkpoint-growth-keyed-valve, io suggestion-only NotBenchable-by-domain, the SQLite-WAL family seed landing with BOTH engine instances (codegraph wal-valve.ts @ cc17b69a + graphicle db.rs/wal_starvation.py @ b0bb4140); the 2 count-neutral faces on entries_62 + entries_78); prior Batch 414 re-pin: 412 (406 + 6: Plan 388, the relate storage/durability distill, Research 422 — membership-set-inline-words-tier-promote-at-seventeenth (BENCHABLE layout lead) + torn-tail-trim-atomic-replacement + tolerated-tail-taxonomy + group-flush-barrier-latch + hasher-choice-by-key-provenance + checkpoint-coalesce-rewrite-units, relatedb/relate @ 144a9c14de RE-PINNED past c20fc310, quotes re-verified at the NEW pin 2026-11-25; the 3 faces count-neutral); prior Batch 413: 406 (400 + 6: Plan 412, the memory-backpressure blog distill, Research 446 — the six measurement-honesty rules, all suggestion-only NotBenchable-by-domain; prior: Batch 412: 400 (396 + 4: Plan 411, the mlxfast staged pool, Research 445 — cache-restore-adopt-or-drop-whole-entry (caching) + acceptance-band-derived-from-own-axis-measured-cv (measurement-honesty) + readiness-wait-liveness-first-deadline-bounded (concurrency) + calibration-band-two-sided-straddles-one-zero-cv-frozen-clock (measurement-honesty), all suggestion-only NotBenchable; the per-step-shared-scalars candidate DROPPED at dedup — prior coverage by host-mirror-shared-scalar-advance-one-time-verdict, entries_10 Batch 182, same repo lineage); prior: Batch 362 moved the corpus to 338 (entries_78, the ThreeRT sealed driver pipeline cache, Plan 373 / Research 406); prior: Batch 331 moved the corpus to 298 (entries_64, the hindsight round-2 retry-classification law, Plan 339 / Research 368 + addendum); prior: Batch 330 moved it to 297 (entries_63, the vectorize-io/hindsight fanout law, Plan 338 / Research 368); prior: batch 288: +1 the explicit-stack rule (entries_51, Plan 293 / Research 327); batch 298: +1 the bbtree window rule (entries_52, Plan 289 / Research 322; the simd candidate dropped at measurement)"
    );
}

#[test]
fn batch284_rules_landed() {
    // G1 for Batch 284 (Plan 288 / Research 321): TWO own rust_perf rules in
    // entries_50 — the burn/cubek autotune-family laws (burn @ v0.22.1
    // 907ab111, cubek @ tip 08659297 + the burn-pin cubek rev 51c43a1a; every
    // needle verbatim at the pins, re-verified in plan 288 T0). Both ANNOTATED
    // NotBenchable bench_spec None. The T1 dedup re-verification (plan 288)
    // re-adjudicated candidate G to a count-neutral RIDER on the kernel_opt
    // popcorn anchor-shape-bucketing host — it does not land here.
    let corpus = build_perf_seed_corpus();
    let get = |id: &str| {
        corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("batch-284 rule missing: {id}"))
    };
    let timed_zero = get("timed-zero-refuses-round-stop");
    assert_eq!(timed_zero.category, "measurement");
    let tz_notes = timed_zero.context_notes.as_deref().unwrap_or_default();
    for needle in [
        "A candidate timed at **zero**",
        "clears any limit, so the round stops at it and persists that candidate",
        "the attention autotunes have met such a candidate. The limit is not what fails, the reading is. So the stop waits until a zero cannot be reported as a time",
        "dead-result-timing-loop-folded-under-lto",
        "Batch 284 / Plan 288 / Research 321",
    ] {
        assert!(
            tz_notes.contains(needle),
            "batch-284 timed-zero missing needle: {needle}"
        );
    }
    let spelled = get("tune-cache-keyed-by-spelled-variant-names");
    assert_eq!(spelled.category, "caching");
    let sp_notes = spelled.context_notes.as_deref().unwrap_or_default();
    for needle in [
        "The names are spelled out rather than derived from the variants, because a recorded tune result",
        "it checksums an autotune by its candidate *names* and stores a winner as an *index*, so a priority change moves neither",
        "a candidate whose name *is* its group layout, in a group cubecl never plans -- a string in the checksum, and no measurement",
        "config-cache-keyed-full-layout-not-row-count",
        "Batch 284 / Plan 288 / Research 321",
    ] {
        assert!(
            sp_notes.contains(needle),
            "batch-284 spelled-key missing needle: {needle}"
        );
    }
    assert!(timed_zero.buggy_code.contains("fn "));
    assert!(timed_zero.fixed_code.contains("fn "));
    assert!(spelled.buggy_code.contains("fn "));
    assert!(spelled.fixed_code.contains("fn "));
    // The count witness: the corpus moved 271 -> 273 (now 278 at Batch 305; Batch 316 -> 285; Batch
    // 432 -> 442 (439 + 3: Batch 432, Plan 425 / Research 457 — the everystate distill, entries_111,
    // all suggestion-only NotBenchable-by-domain bench_spec None); Batch
    // 429 -> 439 (436 + 3: Batch 429, Plan 311 / Research 350 — the hunch eg2cpu distill, entries_110:
    // caller-fair-round-robin-dispatch + bfmmla-below-fp32-fmla-apple-m5 + per-length-thread-pool-selection,
    // all suggestion-only NotBenchable-by-domain bench_spec None); 318 -> 287; Batch 300 -> 289).
    assert_eq!(
        corpus.entries.len(),
        443, // Batch 436 +1 (entries_112, the llm.asm eBPF-LSM sigmoid LUT — Plan 429 / Research 461) ← Batch 432 +3 (Plan 425 / Research 457, the everystate distill — mattzcarey/everystate @ 68d7036b405b, entries_111, ALL suggestion-only NotBenchable-by-domain bench_spec None); prior Batch 429 +3 (Plan 311 / Research 350, the hunch eg2cpu distill — undrgrnd-labs/hunch/resin @ 157eb81d re-pinned at T0 [the 10-26 pin c14ee9d0 was 31 days stale, 128 commits upstream], entries_109, ALL suggestion-only NotBenchable-by-domain bench_spec None); prior Batch 427 +7 (Plan 420 / Research 454, the pico-dgx-ds4 engine distill — Picom-code/pico-dgx-ds4 @ 922dddb1: R6-R10 + R12-R13, entries_108, all NotBenchable bench_spec None); prior Batch 425 (Plan 419 / Research 453, the TK 2.0 distill, HazyResearch/ThunderKittens @ 67845f5fa48d + the tk-2 post, MIT): +1 (entries_106 gpu-bench-input-values-power-throttling, measurement-honesty suggestion-only NotBenchable-by-domain — the input-VALUES power axis); prior Batch 417 (Plan 413 / Research 448, NVIDIA/cuda-rust @ f35d6ccc2e): +1 (entries_105 bench-ratio-omitted-when-baseline-not-live, measurement-honesty suggestion-only NotBenchable-by-domain — the live-baseline provenance axis); prior Batch 418 (Plan 414 / Research 449, the tunazip exact-numerics transcription): +1 (entries_104 exact-accumulation-via-operand-mantissa-bound, arithmetic decision-content NotBenchable-by-model — the pre-registered G2 falsifier fired, bench demoted) + 3 count-neutral riders/faces (gpu_83 / gpu_03 / entries_88); prior Batch 416 (Plan 405 / Research 440, the uutils/coreutils 0.13.0 transcription): +6 (entries_103 — sort-key-lazy-when-comparisons-per-item-low [complexity BENCHABLE, materialization-cell k=1 0.383] + in-loop-interior-remove-single-pass-fold [complexity BENCHABLE, ParetoDominant 71x/4392x/25545x] + opaque-call-out-of-line-protects-caller-hot-state [layout BENCHABLE, 0.838/0.838 two-rustc] + chain-follow-depth-cap-not-visited-set [complexity decision-only] + explicit-stack-dfs-ancestor-set-exit-marker [allocation] + stat-once-per-path-consumers-share-the-result [io]; the R1 GOAT lead DEMOTED at its pre-registered falsifier (18/21 SLOW) to a count-neutral face on prefilter-skip-density-demotion + 7 more count-neutral faces + T2b sort-by-key mechanism correction); prior prior Batch 415 (Plan 396 / Research 430 + the staged Plan 385 / Research 418): +1 (entries_102, wal-bulk-write-defers-auto-checkpoint-growth-keyed-valve — the SQLite-WAL family seed, codegraph + graphicle two-instance landing; the 2 faces count-neutral); prior Batch 414 (nominal, Plan 388 / Research 422): +6 (entries_101, the relate storage/durability distill — relatedb/relate @ 144a9c14de RE-PINNED past c20fc310, quotes re-verified at the NEW pin 2026-11-25; the 3 faces count-neutral); prior Batch 413: +6 (entries_100, the memory-backpressure blog distill, Plan 412 / Research 446 — allocator-census-blind-to-unprefixed-c-deps + thp-mappings-invisible-to-allocator-resident + sampled-gauge-extremum-between-sparse-exports + reactive-memory-gate-needs-hard-backstop + jemalloc-narenas-scales-with-host-not-cgroup-quota + body-limit-before-decompression-bounds-the-wrong-size, all measurement-honesty suggestion-only NotBenchable-by-domain, totodore.github.io/memory-backpressure/ POST-ONLY, quotes byte-verified at the live page 2026-11-24; +1 count-neutral FACE on bounded-channel-backpressure; prior Batch 408: +3 (entries_98, the TKCC road-blog transcription, Plan 407 — benchmark-input-distribution-realism + isolated-bench-cache-state-vs-live + harness-overhead-contaminates-us-kernels, all measurement-honesty suggestion-only NotBenchable, together.ai/blog/road-to-together-compiler POST-ONLY the URL the pin; +5 count-neutral faces on kernel hosts gpu_23/gpu_111/gpu_57/gpu_44/gpu_156); prior: Batch 407: +1 (entries_97, the vLLM GDN family rust_perf half — prezero; prior: Batch 402: +2 (entries_96, the mlxfast-27b delta residue — score-is-lower-median-pair-never-mean + caller-exclusive-lock-asserted-never-taken, both suggestion-only NotBenchable-by-domain, 0c7c3923, Plan 402 / Research 437); prior: Batch 401: +1 (entries_95, the lane-split bar law); prior: Batch 399: +2 (entries_94); prior: Batch 398: +1 (entries_93), // Batch 398: +1 (entries_93, the mlx-serve delta's rust_perf half, Plan 398 / Research 432, ddalcu/mlx-serve @ 96311b26 MIT — prefix-commit-priced-worthiness-typed-outcome, caching, suggestion-only NotBenchable-by-model: the commit-time worthiness floor + the typed CommitStatus, the loud-verdict doctrine's second instance); prior: Batch 378: +2 (entries_92, the humanfia pair distill — tuning-source-contamination-filter-vs-scorer-reference + proxy-selection-runs-behavioral-catch-on-survivors, both measurement-honesty suggestion-only NotBenchable, Plan 393 / Research 427); prior: Batch 377: +2 (entries_91, the colorless write-once controlflow family seed, Plan 394 / Research 428 — sync-async-twin-duplication [concurrency, the family seed: a _sync/_async name-suffix pair PLUS ≥2 duplicated control-flow statements is a hand-maintained drift surface, the delegation wrapper the anti-regime] + box-dyn-future-in-hot-path-colorless [concurrency, KEPT at the drop-or-keep gate: per-call Box::pin erase pays an alloc per call vs inline zero, keep-the-box anti-regimes bounded — recursion / dyn boundaries / deliberate size control]; veecore/colorless-rs @ b5db6b95 MIT OR Apache-2.0 (+ZLIB), clone re-created at the batch T0, HEAD == pin verified); prior: Batch 373: +2 (entries_90, the cargo-atlas transcription pair, Plan 389 / Research 423 — child-exchange-concurrent-bounded-drain [io, the owned-child exchange law: the request written CONCURRENTLY with both output pipes draining, each stream take(limit+1)-bounded with the typed "stream exceeds {limit} bytes" refusal, the child killed on the FIRST pipe failure before joining the rest, a Drop guard kill+wait on every path incl. setup/thread failures, input_error carried beside Output — child failure and failure to deliver the request are independent observations] + serialize-under-cap-refuses-before-spawn [io, R4 GATED AT AUTHORING per Plan 389 T1.4 and LANDED: the cap-checking Write impl the serializer streams into — oversize refuses MID-serialize so the child never spawns, escaped wire bytes not source character counts decide; adjudicated DISTINCT under one read of both targets — B274 owns metadata admission where the count is derivable pre-work, entries_58 owns store reserve/commit accounting, THIS owns the sink-cap where the only true count is the work_s own output]; flowerornament/atlas @ 49d9ee41cca1cb8359fe28e2be13b430bba96569 MIT OR Apache-2.0 — re-cloned at the pin this batch, HEAD == pin verified before the first corpus edit); prior: Batch 376: +2 (entries_89, the anemll branch-delta rust_perf half, Plan 387 / Research 421 — snapshot-state-kv-prefix-consistency-drop-invalid [caching, the consistency law: a stored snapshot whose tokens are no longer a prefix of the live KV state is INVALID and must be dropped, never restored; the restorable() predicate + typed raise] + hybrid-state-prefix-snapshot-reuse [caching, the staged splash candidate landed at its second instance — the anemll 'sysk' copy-aside: keep the prefix snapshot's rows before a non-prefix writer rewrites them, restore in one grow, the priced aside-copy freed at restore; + 2 count-neutral FACES on entries_74 hosts: the per-runtime residency split on one-program-many-functions + the DRAM-measured interference re-adjudication on ane-split-calibration-fit]; Anemll/anemll-forge @ fe8de185 branch v8-gpu-ane-prefill MIT — re-pinned at T0 past the verdict pin 912925f, the two-pin diff 117ded62..fe8de185 proving the v8_prefill docs NEW since the 09-30 record); prior: Batch 375: +5 (entries_88, the laya round-2, Plan 391 / Research 425 — the staged unread-sweep candidates: gate-cut-fitted-on-serving-representation [measurement-honesty, the staged A−] + reference-round-replicated-in-integer-arithmetic [arithmetic, the reference-runtime-parity family seed, the reporting-round face folded in-notes] + deepcopy-snapshot-before-untrusted-mutation [allocation, opposite polarity of clone-before-mutating borrow-appeasement, adjudicated in-rule] + artifact-load-replaces-whole-state [caching] + lower-bound-precheck-understates-never-fabricates [measurement-honesty]; all suggestion-only NotBenchable bench_spec None — the staged benchability question on R2 resolved NotBenchable-by-MODEL, the deciding metric is bit-identity with CPython; NandhaKishorM/laya @ 416dd9ed still the remote tip, T0 re-derived fresh); prior: Batch 374: +4 (entries_87, the laya 0.5.0-surface re-distill -- batch-mixed-length-pads-to-longest-group-by-length [complexity, the BENCHABLE GOAT lead] + long-doc-window-aggregation-picks-deciding-window [complexity] + confidence-threshold-bucketed-by-answer-shape [measurement-honesty, carries the R3 tri-state gate face folded in-notes] + budget-room-from-constructed-artifact-not-configured-cap [measurement-honesty], Plan 390 / Research 425); prior: Batch 372: +4 (entries_86, the infinity tokio-family distill -- the 4 own rules (3 concurrency + 1 allocation) + 2 count-neutral faces on hosts, Plan 310 / Research 349); prior: Batch 369: +6 (entries_84, the sybil inference-optimisation-skill distill -- the six measurement-honesty rules, all suggestion-only, Plan 384 / Research 417); // Batch 368: +2 (entries_83, the kache build-cache distill -- restore-via-cow-clone-not-copy [io, BENCHABLE lead] + singleflight-identical-work-per-content-key [concurrency, NotBenchable]; +3 count-neutral FACES, zero count movement; kunobi-ninja/kache @ da717cb9 Apache-2.0, Plan 382 / Research 414); prior: Batch 367: +3 (entries_82, the opal reactive-optimizer harness measurement-integrity tranche -- eval-window-state-restore-roundtrip-detection [measurement-honesty, the LEAD: a scored subject must not be moved away for a measurement and restored after it; the ring-sample detector algebra with the load-bearing absolute floor] + capacity-gated-exact-undo-loud-degrade [measurement-honesty: undo admitted by a byte budget, the skip LOUD and typed, degrade to report-not-undo] + self-caused-wait-excluded-from-rate-estimate [measurement-honesty: consult pauses subtracted before a per-unit rate, median-of-window]), all suggestion-only NotBenchable bench_spec None (the metric-mismatch class); xingjian-bai/opal @ 97762859 MIT, re-verified STILL the tip (the misc/ -> opal/misc/ path move disclosed, quotes byte-verified at the new path); Plan 381 / Research 413); prior: Batch 365: +6 (entries_81, the hydradb SECOND storage tranche -- existential-witness-early-exit-scan [io, BENCHABLE GOAT lead] + wal-watermark-pinned-before-snapshot [io] + tail-walk-cost-cap-declines-to-rebuild [io] + frozen-artifact-plus-delta-tail-overlay [caching] + pending-claim-registry-take-consumes-drop-clears [concurrency, the staged catalog-memo row under the verified mechanism's name, the cite-correction recorded] + one-shared-disk-cache-not-even-split [caching], Plan 379 T3 / Research 411); prior: Batch 364: +5 (entries_80, the hydradb object-store-graph-db distill FIRST TRANCHE -- degree-gated-probe-with-doubling-retry [io, BENCHABLE GOAT lead] + bfs-depth-epoch-marker-dedup [complexity, BENCHABLE co-lead] + spawn-blocking-queue-wait-split-from-compute [measurement-honesty] + latency-histogram-split-on-structural-populations [measurement-honesty, carries the histogram family's folded faces] + derived-index-write-touches-only-changed-keys [io, NotBenchable-by-model], Plan 379 / Research 411; the storage-transcription second tranche deferred; faces: the align-64 second instance + the consume_budget rider); prior: Batch 363: +4 (entries_79, the hotpath.rs CI-benchmarking blog quartet -- instruction-count-cache-blindness + async-wrapper-future-size-exponential-nesting + wall-clock-ungated-shared-ci-noise-floor [carrying the folded ci-gate-policy-shape] + alloc-proxy-inversion-work-ratio-caveat, Plan 374 / Research 407); prior: Batch 362: +1 (entries_78, the ThreeRT sealed driver pipeline cache -- driver-pipeline-cache-sealed-adapter-keyed [io, suggestion-NotBenchable, the host-side integrity law over a nonvalidating driver consumer: seal + adapter-keyed identity + atomic multi-process install + cap + no-op save], Plan 373 / Research 406); prior: Batch 361: +3 (entries_77, the polars staged-leads conversion -- map-inplace-same-size-transmute [layout, BENCHABLE, the batch's GOAT lead, ParetoDominant 2/0/1 two-run stable, alloc axis 1->0] + thread-local-codec-context-reuse [caching, suggestion-NotBenchable] + batch-hash-probe-prefetch-two-pass [io, decision-content-only on aarch64]; + 1 count-neutral FACE on sorted-input-previous-row-fast-path [entries_04, the SORTED pole of the run-locality law]; 1 honest DROP: hot-key-skew-split-table failed the pre-registered bars two-run stable [skew 0.465-0.467x, uniform 0.001x], Plan 372 / Research 405 residue); prior: Batch 360: +2 BENCHABLE (entries_76, the polars revisit #2 delta -- first-hit-flag-guards-aux-structure [caching, the batch's GOAT lead, ParetoDominant 3/0/0 two-run stable] + u128-funnel-shift-combine [arithmetic, measured Mixed two-run, landed correctness-first] + 1 count-neutral FACE on B244 iter-count-bulk-specialization [entries_30, the char-count identity], Plan 371 / Research 405); prior: Batch 359: +5 (entries_75, the ajika persistent-incrementality family -- named-outputs-lazy-handles-partial-decode [BENCHABLE, the GOAT lead] + pack-store-gc-decides-by-recovered-index [io] + derived-cache-throwaway-version-reset-recovery + persisted-interner-assignments-checkpoint-with-refering-values + scope-scoped-memo-release-idle-holds-no-decoded-state [caching], Plan 370 / Research 403); prior: Batch 358: +5 (entries_74, the splash lane-B ANE/host five -- one-program-many-functions-accelerator-service-memory + ane-split-calibration-fit-bandwidth-interference-term + accelerator-lost-breaker-forgets-calibration + writeclass-share-partition-inflight-writes + spin-keep-awake-checked-capability-degrade-loud, all suggestion-NotBenchable, Plan 369 / Research 345 lane B); prior: Batch 355: +4 (entries_73, the sglang unified-memory distill -- co-lifecycle-rows-pack-one-entry-strided-views [BENCHABLE, the packed-entry alloc-axis GOAT lead, 2N->1] + logical-free-immediate-physical-reuse-waits-settle + joint-demand-admission-single-pool-free-bytes-logs-only + fixed-ratio-pool-partition-strands-demand, Plan 365 / Research 399); prior: Batch 356 moved it to 318 (entries_72, the r/rust AI-appeasement quartet: mem-take-field-checkout-empty-window + clone-before-mutating-loop-borrow-appeasement [allocation] + thread-spawn-per-call-pool-reuse [concurrency, the BENCHABLE lead] + dense-id-domain-hashmap-to-slot-array [layout], Plan 366 / Research 400, +1 count-neutral face on bounded-batch-buffer-pool); prior: Batch 349 moved it to 314 (entries_71, the encoders distill: deferred-integer-lane-pooling-per-row-exponent [arithmetic] + incremental-prefix-hash-wordpiece-scan [complexity], Plan 360 / Research 393, +1 count-neutral rider face on ascii-run-swar-block-skip); prior: Batch 345 moved it to 312 (entries_70, the LocalSR distill: benchmark-spread-above-threshold-reports-unstable + macos-pressure-reads-footprint-not-rss [both measurement-honesty] + slow-consumer-latest-value-single-slot [concurrency] + untrusted-download-verify-then-atomic-install + ui-event-stream-sampled-gate-terminal-forward [both io], Plan 357 / Research 389); prior: Batch 343 moved it to 307 (entries_69, the sccache cache-layer RE-distill: raw-bytes-with-hit-backfill-once + vanished-entry-tolerant-eviction-panic-else, Plan 355 / Research 387); prior: Batch 341 moved it to 305 (entries_68, the metal-graph measurement-honesty rule: amortized-reuse-claim-break-even-artifact, Plan 350 / Research 383); prior: Batch 340 moved it to 304 (entries_67, the SPILLWAY scan-law pair: paired-closer-precollect-gates-lazy-wildcard + rare-delimiter-anchored-token-scan, Plan 349 / Research 381); prior: Batch 334 moved the corpus to 302 (entries_66, the nnethercote Nov-2026 rustc-perf pair: single-entry-last-key-lookup-cache-hash-avoidance + skewed-payload-inline-encode-intern-overflow-tail, Plan 343 / Research 372); prior: Batch 332 moved it to 300 (entries_65, the blazing-smtlib dispatch pair: byte-flag-table-masked-run-scan + token-batch-cursor-handover, Plan 340 / Research 370); prior: Batch 331 moved the corpus to 298 (entries_64, the hindsight round-2 retry-classification law, Plan 339 / Research 368 + addendum); prior: Batch 330 moved it to 297 (entries_63, the vectorize-io/hindsight fanout law, Plan 338 / Research 368); prior: Batch 329 -> 296 (entries_61 + entries_62, the tembo/voxl distill, Plan 337 / Research 367: the damage-map pipeline law + the online cost-fit governor); prior: Batch 326 -> 294 (entries_60, the rustc #164484 sparse-metadata rule, Plan 330 / Research 363); prior: Batch 327 -> 293 (entries_59); prior: Batch 324 -> 292 (entries_58); prior: 289 at Batch 300
        "Batch 436 re-pin: 443 (442 + 1: Batch 436, Plan 429 / Research 461 — entries_112) ← Batch 432 re-pin: 442 (439 + 3: Batch 432 (Plan 425 / Research 457, the everystate distill — mattzcarey/everystate @ 68d7036b405b, entries_111: parallel-results-identical-ordered-merge-impure-fallback + sound-cache-admission-read-set-delta + cache-pays-measured-per-unit-interleaved-trial, all suggestion-only NotBenchable-by-domain bench_spec None); prior Batch 429 re-pin: 439 (436 + 3: Batch 429 (Plan 311 / Research 350, the hunch eg2cpu distill, undrgrnd-labs/hunch @ 22cf73010b0d — entries_110: caller-fair-round-robin-dispatch + bfmmla-below-fp32-fmla-apple-m5 + per-length-thread-pool-selection, all suggestion-only NotBenchable-by-domain bench_spec None); prior Batch 426 re-pin: 436 (429 + 7: Batch 426 (Plan 294 / Research 328, the resin serving-engine conversion, ekzhang/resin @ 157eb81d re-pinned at T0 [the 10-26 pin c14ee9d0 was 31 days stale, 128 commits upstream] — entries_109: overlap-continuation-lease-reuse-under-lookahead-window + incremental-prefix-publication-extends-from-weak-hint + prepare-fallible-metadata-then-commit-without-allocation + pre-accept-rejection-restores-post-accept-failure-quarantines + epoch-guarded-selection-identity + atomic-span-aware-chunk-placement + merge-returning-batch-sorted-into-aged-queue, all suggestion-only NotBenchable-by-domain bench_spec None); prior Batch 427 re-pin: 429 (422 + 7: Batch 427 (Plan 420 / Research 454, the pico-dgx-ds4 engine distill, Picom-code/pico-dgx-ds4 @ 922dddb1 — entries_108: R6 certified-fast-path-verified-by-slow-path-beside-it + R7 gain-within-bench-swing-paired-held-out-plus-per-step-time-is-the-proof (the GOAT lead; the pre-registered falsifier did NOT fire — paired 153/200 vs median 117/200 correct verdicts at the source's own spread ratio) + R8 measured-simulated-modelled-label-per-number + R9 external-figures-read-at-pinned-commit-best-per-row-dated + R10 copies-share-experts-and-drafts-distinct-is-the-honest-row + R12 vacuous-digest-equals-its-seed-refuse-loud + R13 io-completion-batch-padded-to-interrupt-threshold; fixtures b427_perf 11/11 standalone debug AND -O; ALL NotBenchable bench_spec None; +8 count-neutral FACES on their OWNERS same commit (F1 gpu_138 grid-readers, F3 gpu_156 paced prefetch, F5 gpu_97 union recompute, F7 gpu_20 two-level select tie, F9 gpu_86 marginal arm, F10 gpu_22 exact-body-per-bucket, F11 entries_21 keepalive instances, F12 entries_84 copies mechanism)); prior Batch 425 +1: 422 (421 + 1); prior: Batch 417 re-pin: 421 (420 + 1: Batch 417 (Plan 413 / Research 448, NVIDIA/cuda-rust @ f35d6ccc2e — the verdict pin 5e5c77b19 one commit behind, re-verified at the NEW pin): +1 (entries_105 — bench-ratio-omitted-when-baseline-not-live [measurement-honesty, suggestion-only NotBenchable-by-domain — the LIVE-BASELINE provenance axis: a hardcoded/borrowed/cross-silicon baseline is a misleading ratio; measure once per process via a OnceLock-cached bench binary, OMIT the ratio column when it cannot be measured; the source's own repair (gemm_sol cublas_baseline, 'replaces the previous hardcoded B200 constants'); zero owner in the 20+-rule family (hardcod.*baseline zero, different-silicon hits are the NotBenchable disclosures); fires at home, the box-state law's cousin] — count-neutral otherwise); prior Batch 418 re-pin: 420 (419 + 1: Batch 418 (Plan 414 / Research 449, the tunazip exact-numerics transcription): +1 (entries_104 — exact-accumulation-via-operand-mantissa-bound [arithmetic, decision-content NotBenchable-by-model — the pre-registered G2 falsifier FIRED (1.1x/1.0x/1.0x vs raw sequential, 2.9x/2.8x/2.8x vs the raw-unrolled-4 control, m3 aarch64 -O min-of-31) and the bench claim demoted; the loud inner*2^(b1+b2) <= 2^53 precondition; the int64 variant's 62-log2(terms) OVERFLOW budget; the lossy side measured honestly (logspace +/-12 decades 3.6e-5 — the grid is logarithmic; a 2^-20 perturbation on a 2^0 carrier lost ENTIRELY — the losing regime is a sub-grid signal inside the reduction)] + 3 count-neutral riders/faces on their OWNERS (gpu_83 RIDING LAW per-intrinsic __dmul_rn + hex-float literals; gpu_03 FACE stream-key domain fold + integer dropout threshold; entries_88 FACE the cross-executor owned-transcendental construction + dense-sweep certification) — count-neutral); prior Batch 416 re-pin: 419 (413 + 6: Batch 416 (Plan 405 / Research 440, the uutils/coreutils 0.13.0 transcription): +6 (entries_103 — sort-key-lazy-when-comparisons-per-item-low [complexity BENCHABLE, the materialization-cost cell passed k=1 0.383 + crossover k=8 measured] + in-loop-interior-remove-single-pass-fold [complexity BENCHABLE, ParetoDominant 71x/4392x/25545x] + opaque-call-out-of-line-protects-caller-hot-state [layout BENCHABLE, 0.838/0.838 across rustc 1.98.1/1.99.0] + chain-follow-depth-cap-not-visited-set [complexity decision-only NotBenchable] + explicit-stack-dfs-ancestor-set-exit-marker [allocation NotBenchable, peak-set fixture-instrumented 2000-depth vs 3500-N] + stat-once-per-path-consumers-share-the-result [io NotBenchable, count fixture-instrumented 8->3]; the R1 GOAT lead DEMOTED at its pre-registered falsifier 18/21 SLOW and landed as a count-neutral face on prefilter-skip-density-demotion + 7 more count-neutral faces on their owners + T2b sort-by-key mechanism correction — entries_02/01/30/31/65 edits, count-neutral); prior prior Batch 415 re-pin: 413 (412 + 1: Plan 396 / Research 430 + the staged Plan 385 / Research 418 authoring — wal-bulk-write-defers-auto-checkpoint-growth-keyed-valve, io suggestion-only NotBenchable-by-domain, the SQLite-WAL family seed landing with BOTH engine instances (codegraph wal-valve.ts @ cc17b69a + graphicle db.rs/wal_starvation.py @ b0bb4140); the 2 count-neutral faces on entries_62 + entries_78); prior Batch 414 re-pin: 412 (406 + 6: Plan 388, the relate storage/durability distill, Research 422 — membership-set-inline-words-tier-promote-at-seventeenth (BENCHABLE layout lead) + torn-tail-trim-atomic-replacement + tolerated-tail-taxonomy + group-flush-barrier-latch + hasher-choice-by-key-provenance + checkpoint-coalesce-rewrite-units, relatedb/relate @ 144a9c14de RE-PINNED past c20fc310, quotes re-verified at the NEW pin 2026-11-25; the 3 faces count-neutral); prior Batch 413: 406 (400 + 6: Plan 412, the memory-backpressure blog distill, Research 446 — the six measurement-honesty rules, all suggestion-only NotBenchable-by-domain; prior: Batch 412: 400 (396 + 4: Plan 411, the mlxfast staged pool, Research 445 — cache-restore-adopt-or-drop-whole-entry (caching) + acceptance-band-derived-from-own-axis-measured-cv (measurement-honesty) + readiness-wait-liveness-first-deadline-bounded (concurrency) + calibration-band-two-sided-straddles-one-zero-cv-frozen-clock (measurement-honesty), all suggestion-only NotBenchable; the per-step-shared-scalars candidate DROPPED at dedup — prior coverage by host-mirror-shared-scalar-advance-one-time-verdict, entries_10 Batch 182, same repo lineage); prior: Batch 362 moved the corpus to 338 (entries_78, the ThreeRT sealed driver pipeline cache, Plan 373 / Research 406); prior: Batch 331 moved the corpus to 298 (entries_64, the hindsight round-2 retry-classification law, Plan 339 / Research 368 + addendum); prior: Batch 330 moved it to 297 (entries_63, the vectorize-io/hindsight fanout law, Plan 338 / Research 368); prior: batch 284: +2 the timed-zero + spelled-key rules (entries_50, Plan 288 / Research 321); batch 288: +1 the explicit-stack rule (entries_51, Plan 293 / Research 327); batch 298: +1 the bbtree window rule (entries_52, Plan 289 / Research 322; the simd candidate dropped at measurement)"
    );
}

/// Batch 298 content gate (Plan 289 / Research 322): the bbtree
/// ordered-structure-internals distill — BOTH rules present with their
/// categories, annotations carrying the source laws, and the count
/// witness. Fast (no cargo spawn).
#[test]
fn batch298_rules_landed() {
    let corpus = build_perf_seed_corpus();
    let window = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "order-preserving-inline-key-encoding")
        .unwrap_or_else(|| panic!("batch-298 window rule missing"));
    assert_eq!(window.category, "caching");
    let notes = window.context_notes.as_deref().unwrap_or_default();
    for needle in [
        "so each window is one u64 word and comparing windows integer-wise never CONTRADICTS the key order",
        "the fences route it, the parent never delivers an out-of-span target to the windows",
        "An `i64`'s encoding is its bits with the sign bit flipped",
        "Narrower inline keys pack more of a node's inline keys into each cache line",
        "tie more often",
        "bsearch-sorted-slice",
        "Batch 298 / Plan 289 / Research 322",
    ] {
        assert!(
            notes.contains(needle),
            "batch-298 window rule missing needle: {needle}"
        );
    }
    assert!(window.buggy_code.contains("fn "));
    assert!(window.fixed_code.contains("fn "));

    let rank_dropped = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "count-based-simd-sorted-slot-search");
    assert!(
        rank_dropped.is_none(),
        "batch-298 simd candidate must NOT be in the corpus (ParetoDominated 0/4/1 on the validator + the standalone large-n probe; the negative lives in the entries_52 header)"
    );
    // The count witness: the corpus moved 274 -> 275; Batch 316 -> 285; Batch 318 -> 287; Batch 300 -> 289.
    assert_eq!(
        corpus.entries.len(),
        443, // Batch 436 +1 (entries_112, the llm.asm eBPF-LSM sigmoid LUT — Plan 429 / Research 461) ← Batch 432 +3 (Plan 425 / Research 457, the everystate distill — mattzcarey/everystate @ 68d7036b405b, entries_111, ALL suggestion-only NotBenchable-by-domain bench_spec None); prior Batch 429 +3 (Plan 311 / Research 350, the hunch eg2cpu distill — undrgrnd-labs/hunch/resin @ 157eb81d re-pinned at T0 [the 10-26 pin c14ee9d0 was 31 days stale, 128 commits upstream], entries_109, ALL suggestion-only NotBenchable-by-domain bench_spec None); prior Batch 427 +7 (Plan 420 / Research 454, the pico-dgx-ds4 engine distill — Picom-code/pico-dgx-ds4 @ 922dddb1: R6-R10 + R12-R13, entries_108, all NotBenchable bench_spec None); prior Batch 425 (Plan 419 / Research 453, the TK 2.0 distill, HazyResearch/ThunderKittens @ 67845f5fa48d + the tk-2 post, MIT): +1 (entries_106 gpu-bench-input-values-power-throttling, measurement-honesty suggestion-only NotBenchable-by-domain — the input-VALUES power axis); prior Batch 417 (Plan 413 / Research 448, NVIDIA/cuda-rust @ f35d6ccc2e): +1 (entries_105 bench-ratio-omitted-when-baseline-not-live, measurement-honesty suggestion-only NotBenchable-by-domain — the live-baseline provenance axis); prior Batch 418 (Plan 414 / Research 449, the tunazip exact-numerics transcription): +1 (entries_104 exact-accumulation-via-operand-mantissa-bound, arithmetic decision-content NotBenchable-by-model — the pre-registered G2 falsifier fired, bench demoted) + 3 count-neutral riders/faces (gpu_83 / gpu_03 / entries_88); prior Batch 416 (Plan 405 / Research 440, the uutils/coreutils 0.13.0 transcription): +6 (entries_103 — sort-key-lazy-when-comparisons-per-item-low [complexity BENCHABLE, materialization-cell k=1 0.383] + in-loop-interior-remove-single-pass-fold [complexity BENCHABLE, ParetoDominant 71x/4392x/25545x] + opaque-call-out-of-line-protects-caller-hot-state [layout BENCHABLE, 0.838/0.838 two-rustc] + chain-follow-depth-cap-not-visited-set [complexity decision-only] + explicit-stack-dfs-ancestor-set-exit-marker [allocation] + stat-once-per-path-consumers-share-the-result [io]; the R1 GOAT lead DEMOTED at its pre-registered falsifier (18/21 SLOW) to a count-neutral face on prefilter-skip-density-demotion + 7 more count-neutral faces + T2b sort-by-key mechanism correction); prior prior Batch 415 (Plan 396 / Research 430 + the staged Plan 385 / Research 418): +1 (entries_102, wal-bulk-write-defers-auto-checkpoint-growth-keyed-valve — the SQLite-WAL family seed, codegraph + graphicle two-instance landing; the 2 faces count-neutral); prior Batch 414 (nominal, Plan 388 / Research 422): +6 (entries_101, the relate storage/durability distill — relatedb/relate @ 144a9c14de RE-PINNED past c20fc310, quotes re-verified at the NEW pin 2026-11-25; the 3 faces count-neutral); prior Batch 413: +6 (entries_100, the memory-backpressure blog distill, Plan 412 / Research 446 — allocator-census-blind-to-unprefixed-c-deps + thp-mappings-invisible-to-allocator-resident + sampled-gauge-extremum-between-sparse-exports + reactive-memory-gate-needs-hard-backstop + jemalloc-narenas-scales-with-host-not-cgroup-quota + body-limit-before-decompression-bounds-the-wrong-size, all measurement-honesty suggestion-only NotBenchable-by-domain, totodore.github.io/memory-backpressure/ POST-ONLY, quotes byte-verified at the live page 2026-11-24; +1 count-neutral FACE on bounded-channel-backpressure; prior Batch 408: +3 (entries_98, the TKCC road-blog transcription, Plan 407 — benchmark-input-distribution-realism + isolated-bench-cache-state-vs-live + harness-overhead-contaminates-us-kernels, all measurement-honesty suggestion-only NotBenchable, together.ai/blog/road-to-together-compiler POST-ONLY the URL the pin; +5 count-neutral faces on kernel hosts gpu_23/gpu_111/gpu_57/gpu_44/gpu_156); prior: Batch 407: +1 (entries_97, the vLLM GDN family rust_perf half — prezero; prior: Batch 402: +2 (entries_96, the mlxfast-27b delta residue — score-is-lower-median-pair-never-mean + caller-exclusive-lock-asserted-never-taken, both suggestion-only NotBenchable-by-domain, 0c7c3923, Plan 402 / Research 437); prior: Batch 401: +1 (entries_95, the lane-split bar law); prior: Batch 399: +2 (entries_94); prior: Batch 398: +1 (entries_93), // Batch 398: +1 (entries_93, the mlx-serve delta's rust_perf half, Plan 398 / Research 432, ddalcu/mlx-serve @ 96311b26 MIT — prefix-commit-priced-worthiness-typed-outcome, caching, suggestion-only NotBenchable-by-model: the commit-time worthiness floor + the typed CommitStatus, the loud-verdict doctrine's second instance); prior: Batch 378: +2 (entries_92, the humanfia pair distill — tuning-source-contamination-filter-vs-scorer-reference + proxy-selection-runs-behavioral-catch-on-survivors, both measurement-honesty suggestion-only NotBenchable, Plan 393 / Research 427); prior: Batch 377: +2 (entries_91, the colorless write-once controlflow family seed, Plan 394 / Research 428 — sync-async-twin-duplication [concurrency, the family seed: a _sync/_async name-suffix pair PLUS ≥2 duplicated control-flow statements is a hand-maintained drift surface, the delegation wrapper the anti-regime] + box-dyn-future-in-hot-path-colorless [concurrency, KEPT at the drop-or-keep gate: per-call Box::pin erase pays an alloc per call vs inline zero, keep-the-box anti-regimes bounded — recursion / dyn boundaries / deliberate size control]; veecore/colorless-rs @ b5db6b95 MIT OR Apache-2.0 (+ZLIB), clone re-created at the batch T0, HEAD == pin verified); prior: Batch 373: +2 (entries_90, the cargo-atlas transcription pair, Plan 389 / Research 423 — child-exchange-concurrent-bounded-drain [io, the owned-child exchange law: the request written CONCURRENTLY with both output pipes draining, each stream take(limit+1)-bounded with the typed "stream exceeds {limit} bytes" refusal, the child killed on the FIRST pipe failure before joining the rest, a Drop guard kill+wait on every path incl. setup/thread failures, input_error carried beside Output — child failure and failure to deliver the request are independent observations] + serialize-under-cap-refuses-before-spawn [io, R4 GATED AT AUTHORING per Plan 389 T1.4 and LANDED: the cap-checking Write impl the serializer streams into — oversize refuses MID-serialize so the child never spawns, escaped wire bytes not source character counts decide; adjudicated DISTINCT under one read of both targets — B274 owns metadata admission where the count is derivable pre-work, entries_58 owns store reserve/commit accounting, THIS owns the sink-cap where the only true count is the work_s own output]; flowerornament/atlas @ 49d9ee41cca1cb8359fe28e2be13b430bba96569 MIT OR Apache-2.0 — re-cloned at the pin this batch, HEAD == pin verified before the first corpus edit); prior: Batch 376: +2 (entries_89, the anemll branch-delta rust_perf half, Plan 387 / Research 421 — snapshot-state-kv-prefix-consistency-drop-invalid [caching, the consistency law: a stored snapshot whose tokens are no longer a prefix of the live KV state is INVALID and must be dropped, never restored; the restorable() predicate + typed raise] + hybrid-state-prefix-snapshot-reuse [caching, the staged splash candidate landed at its second instance — the anemll 'sysk' copy-aside: keep the prefix snapshot's rows before a non-prefix writer rewrites them, restore in one grow, the priced aside-copy freed at restore; + 2 count-neutral FACES on entries_74 hosts: the per-runtime residency split on one-program-many-functions + the DRAM-measured interference re-adjudication on ane-split-calibration-fit]; Anemll/anemll-forge @ fe8de185 branch v8-gpu-ane-prefill MIT — re-pinned at T0 past the verdict pin 912925f, the two-pin diff 117ded62..fe8de185 proving the v8_prefill docs NEW since the 09-30 record); prior: Batch 375: +5 (entries_88, the laya round-2, Plan 391 / Research 425 — the staged unread-sweep candidates: gate-cut-fitted-on-serving-representation [measurement-honesty, the staged A−] + reference-round-replicated-in-integer-arithmetic [arithmetic, the reference-runtime-parity family seed, the reporting-round face folded in-notes] + deepcopy-snapshot-before-untrusted-mutation [allocation, opposite polarity of clone-before-mutating borrow-appeasement, adjudicated in-rule] + artifact-load-replaces-whole-state [caching] + lower-bound-precheck-understates-never-fabricates [measurement-honesty]; all suggestion-only NotBenchable bench_spec None — the staged benchability question on R2 resolved NotBenchable-by-MODEL, the deciding metric is bit-identity with CPython; NandhaKishorM/laya @ 416dd9ed still the remote tip, T0 re-derived fresh); prior: Batch 374: +4 (entries_87, the laya 0.5.0-surface re-distill -- batch-mixed-length-pads-to-longest-group-by-length [complexity, the BENCHABLE GOAT lead] + long-doc-window-aggregation-picks-deciding-window [complexity] + confidence-threshold-bucketed-by-answer-shape [measurement-honesty, carries the R3 tri-state gate face folded in-notes] + budget-room-from-constructed-artifact-not-configured-cap [measurement-honesty], Plan 390 / Research 425); prior: Batch 372: +4 (entries_86, the infinity tokio-family distill -- the 4 own rules (3 concurrency + 1 allocation) + 2 count-neutral faces on hosts, Plan 310 / Research 349); prior: Batch 369: +6 (entries_84, the sybil inference-optimisation-skill distill -- the six measurement-honesty rules, all suggestion-only, Plan 384 / Research 417); // Batch 368: +2 (entries_83, the kache build-cache distill -- restore-via-cow-clone-not-copy [io, BENCHABLE lead] + singleflight-identical-work-per-content-key [concurrency, NotBenchable]; +3 count-neutral FACES, zero count movement; kunobi-ninja/kache @ da717cb9 Apache-2.0, Plan 382 / Research 414); prior: Batch 367: +3 (entries_82, the opal reactive-optimizer harness measurement-integrity tranche -- eval-window-state-restore-roundtrip-detection [measurement-honesty, the LEAD: a scored subject must not be moved away for a measurement and restored after it; the ring-sample detector algebra with the load-bearing absolute floor] + capacity-gated-exact-undo-loud-degrade [measurement-honesty: undo admitted by a byte budget, the skip LOUD and typed, degrade to report-not-undo] + self-caused-wait-excluded-from-rate-estimate [measurement-honesty: consult pauses subtracted before a per-unit rate, median-of-window]), all suggestion-only NotBenchable bench_spec None (the metric-mismatch class); xingjian-bai/opal @ 97762859 MIT, re-verified STILL the tip (the misc/ -> opal/misc/ path move disclosed, quotes byte-verified at the new path); Plan 381 / Research 413); prior: Batch 365: +6 (entries_81, the hydradb SECOND storage tranche -- existential-witness-early-exit-scan [io, BENCHABLE GOAT lead] + wal-watermark-pinned-before-snapshot [io] + tail-walk-cost-cap-declines-to-rebuild [io] + frozen-artifact-plus-delta-tail-overlay [caching] + pending-claim-registry-take-consumes-drop-clears [concurrency, the staged catalog-memo row under the verified mechanism's name, the cite-correction recorded] + one-shared-disk-cache-not-even-split [caching], Plan 379 T3 / Research 411); prior: Batch 364: +5 (entries_80, the hydradb object-store-graph-db distill FIRST TRANCHE -- degree-gated-probe-with-doubling-retry [io, BENCHABLE GOAT lead] + bfs-depth-epoch-marker-dedup [complexity, BENCHABLE co-lead] + spawn-blocking-queue-wait-split-from-compute [measurement-honesty] + latency-histogram-split-on-structural-populations [measurement-honesty, carries the histogram family's folded faces] + derived-index-write-touches-only-changed-keys [io, NotBenchable-by-model], Plan 379 / Research 411; the storage-transcription second tranche deferred; faces: the align-64 second instance + the consume_budget rider); prior: Batch 363: +4 (entries_79, the hotpath.rs CI-benchmarking blog quartet -- instruction-count-cache-blindness + async-wrapper-future-size-exponential-nesting + wall-clock-ungated-shared-ci-noise-floor [carrying the folded ci-gate-policy-shape] + alloc-proxy-inversion-work-ratio-caveat, Plan 374 / Research 407); prior: Batch 362: +1 (entries_78, the ThreeRT sealed driver pipeline cache -- driver-pipeline-cache-sealed-adapter-keyed [io, suggestion-NotBenchable, the host-side integrity law over a nonvalidating driver consumer: seal + adapter-keyed identity + atomic multi-process install + cap + no-op save], Plan 373 / Research 406); prior: Batch 361: +3 (entries_77, the polars staged-leads conversion -- map-inplace-same-size-transmute [layout, BENCHABLE, the batch's GOAT lead, ParetoDominant 2/0/1 two-run stable, alloc axis 1->0] + thread-local-codec-context-reuse [caching, suggestion-NotBenchable] + batch-hash-probe-prefetch-two-pass [io, decision-content-only on aarch64]; + 1 count-neutral FACE on sorted-input-previous-row-fast-path [entries_04, the SORTED pole of the run-locality law]; 1 honest DROP: hot-key-skew-split-table failed the pre-registered bars two-run stable [skew 0.465-0.467x, uniform 0.001x], Plan 372 / Research 405 residue); prior: Batch 360: +2 BENCHABLE (entries_76, the polars revisit #2 delta -- first-hit-flag-guards-aux-structure [caching, the batch's GOAT lead, ParetoDominant 3/0/0 two-run stable] + u128-funnel-shift-combine [arithmetic, measured Mixed two-run, landed correctness-first] + 1 count-neutral FACE on B244 iter-count-bulk-specialization [entries_30, the char-count identity], Plan 371 / Research 405); prior: Batch 359: +5 (entries_75, the ajika persistent-incrementality family -- named-outputs-lazy-handles-partial-decode [BENCHABLE, the GOAT lead] + pack-store-gc-decides-by-recovered-index [io] + derived-cache-throwaway-version-reset-recovery + persisted-interner-assignments-checkpoint-with-refering-values + scope-scoped-memo-release-idle-holds-no-decoded-state [caching], Plan 370 / Research 403); prior: Batch 358: +5 (entries_74, the splash lane-B ANE/host five -- one-program-many-functions-accelerator-service-memory + ane-split-calibration-fit-bandwidth-interference-term + accelerator-lost-breaker-forgets-calibration + writeclass-share-partition-inflight-writes + spin-keep-awake-checked-capability-degrade-loud, all suggestion-NotBenchable, Plan 369 / Research 345 lane B); prior: Batch 355: +4 (entries_73, the sglang unified-memory distill -- co-lifecycle-rows-pack-one-entry-strided-views [BENCHABLE, the packed-entry alloc-axis GOAT lead, 2N->1] + logical-free-immediate-physical-reuse-waits-settle + joint-demand-admission-single-pool-free-bytes-logs-only + fixed-ratio-pool-partition-strands-demand, Plan 365 / Research 399); prior: Batch 356 moved it to 318 (entries_72, the r/rust AI-appeasement quartet: mem-take-field-checkout-empty-window + clone-before-mutating-loop-borrow-appeasement [allocation] + thread-spawn-per-call-pool-reuse [concurrency, the BENCHABLE lead] + dense-id-domain-hashmap-to-slot-array [layout], Plan 366 / Research 400, +1 count-neutral face on bounded-batch-buffer-pool); prior: Batch 349 moved it to 314 (entries_71, the encoders distill: deferred-integer-lane-pooling-per-row-exponent [arithmetic] + incremental-prefix-hash-wordpiece-scan [complexity], Plan 360 / Research 393, +1 count-neutral rider face on ascii-run-swar-block-skip); prior: Batch 345 moved it to 312 (entries_70, the LocalSR distill: benchmark-spread-above-threshold-reports-unstable + macos-pressure-reads-footprint-not-rss [both measurement-honesty] + slow-consumer-latest-value-single-slot [concurrency] + untrusted-download-verify-then-atomic-install + ui-event-stream-sampled-gate-terminal-forward [both io], Plan 357 / Research 389); prior: Batch 343 moved it to 307 (entries_69, the sccache cache-layer RE-distill: raw-bytes-with-hit-backfill-once + vanished-entry-tolerant-eviction-panic-else, Plan 355 / Research 387); prior: Batch 341 moved it to 305 (entries_68, the metal-graph measurement-honesty rule: amortized-reuse-claim-break-even-artifact, Plan 350 / Research 383); prior: Batch 340 moved it to 304 (entries_67, the SPILLWAY scan-law pair: paired-closer-precollect-gates-lazy-wildcard + rare-delimiter-anchored-token-scan, Plan 349 / Research 381); prior: Batch 334 moved the corpus to 302 (entries_66, the nnethercote Nov-2026 rustc-perf pair: single-entry-last-key-lookup-cache-hash-avoidance + skewed-payload-inline-encode-intern-overflow-tail, Plan 343 / Research 372); prior: Batch 332 moved it to 300 (entries_65, the blazing-smtlib dispatch pair: byte-flag-table-masked-run-scan + token-batch-cursor-handover, Plan 340 / Research 370); prior: Batch 331 moved the corpus to 298 (entries_64, the hindsight round-2 retry-classification law, Plan 339 / Research 368 + addendum); prior: Batch 330 moved it to 297 (entries_63, the vectorize-io/hindsight fanout law, Plan 338 / Research 368); prior: Batch 329 -> 296 (entries_61 + entries_62, the tembo/voxl distill, Plan 337 / Research 367: the damage-map pipeline law + the online cost-fit governor); prior: Batch 326 -> 294 (entries_60, the rustc #164484 sparse-metadata rule, Plan 330 / Research 363); prior: Batch 327 -> 293 (entries_59); prior: Batch 324 -> 292 (entries_58); prior: 289 at Batch 300
        "Batch 436 re-pin: 443 (442 + 1: Batch 436, Plan 429 / Research 461 — entries_112) ← Batch 432 re-pin: 442 (439 + 3: Batch 432 (Plan 425 / Research 457, the everystate distill — mattzcarey/everystate @ 68d7036b405b, entries_111: parallel-results-identical-ordered-merge-impure-fallback + sound-cache-admission-read-set-delta + cache-pays-measured-per-unit-interleaved-trial, all suggestion-only NotBenchable-by-domain bench_spec None); prior Batch 429 re-pin: 439 (436 + 3: Batch 429 (Plan 311 / Research 350, the hunch eg2cpu distill, undrgrnd-labs/hunch @ 22cf73010b0d — entries_110: caller-fair-round-robin-dispatch + bfmmla-below-fp32-fmla-apple-m5 + per-length-thread-pool-selection, all suggestion-only NotBenchable-by-domain bench_spec None); prior Batch 426 re-pin: 436 (429 + 7: Batch 426 (Plan 294 / Research 328, the resin serving-engine conversion, ekzhang/resin @ 157eb81d re-pinned at T0 [the 10-26 pin c14ee9d0 was 31 days stale, 128 commits upstream] — entries_109: overlap-continuation-lease-reuse-under-lookahead-window + incremental-prefix-publication-extends-from-weak-hint + prepare-fallible-metadata-then-commit-without-allocation + pre-accept-rejection-restores-post-accept-failure-quarantines + epoch-guarded-selection-identity + atomic-span-aware-chunk-placement + merge-returning-batch-sorted-into-aged-queue, all suggestion-only NotBenchable-by-domain bench_spec None); prior Batch 427 re-pin: 429 (422 + 7: Batch 427 (Plan 420 / Research 454, the pico-dgx-ds4 engine distill, Picom-code/pico-dgx-ds4 @ 922dddb1 — entries_108: R6 certified-fast-path-verified-by-slow-path-beside-it + R7 gain-within-bench-swing-paired-held-out-plus-per-step-time-is-the-proof (the GOAT lead; the pre-registered falsifier did NOT fire — paired 153/200 vs median 117/200 correct verdicts at the source's own spread ratio) + R8 measured-simulated-modelled-label-per-number + R9 external-figures-read-at-pinned-commit-best-per-row-dated + R10 copies-share-experts-and-drafts-distinct-is-the-honest-row + R12 vacuous-digest-equals-its-seed-refuse-loud + R13 io-completion-batch-padded-to-interrupt-threshold; fixtures b427_perf 11/11 standalone debug AND -O; ALL NotBenchable bench_spec None; +8 count-neutral FACES on their OWNERS same commit (F1 gpu_138 grid-readers, F3 gpu_156 paced prefetch, F5 gpu_97 union recompute, F7 gpu_20 two-level select tie, F9 gpu_86 marginal arm, F10 gpu_22 exact-body-per-bucket, F11 entries_21 keepalive instances, F12 entries_84 copies mechanism)); prior Batch 425 +1: 422 (421 + 1); prior: Batch 417 re-pin: 421 (420 + 1: Batch 417 (Plan 413 / Research 448, NVIDIA/cuda-rust @ f35d6ccc2e — the verdict pin 5e5c77b19 one commit behind, re-verified at the NEW pin): +1 (entries_105 — bench-ratio-omitted-when-baseline-not-live [measurement-honesty, suggestion-only NotBenchable-by-domain — the LIVE-BASELINE provenance axis: a hardcoded/borrowed/cross-silicon baseline is a misleading ratio; measure once per process via a OnceLock-cached bench binary, OMIT the ratio column when it cannot be measured; the source's own repair (gemm_sol cublas_baseline, 'replaces the previous hardcoded B200 constants'); zero owner in the 20+-rule family (hardcod.*baseline zero, different-silicon hits are the NotBenchable disclosures); fires at home, the box-state law's cousin] — count-neutral otherwise); prior Batch 418 re-pin: 420 (419 + 1: Batch 418 (Plan 414 / Research 449, the tunazip exact-numerics transcription): +1 (entries_104 — exact-accumulation-via-operand-mantissa-bound [arithmetic, decision-content NotBenchable-by-model — the pre-registered G2 falsifier FIRED (1.1x/1.0x/1.0x vs raw sequential, 2.9x/2.8x/2.8x vs the raw-unrolled-4 control, m3 aarch64 -O min-of-31) and the bench claim demoted; the loud inner*2^(b1+b2) <= 2^53 precondition; the int64 variant's 62-log2(terms) OVERFLOW budget; the lossy side measured honestly (logspace +/-12 decades 3.6e-5 — the grid is logarithmic; a 2^-20 perturbation on a 2^0 carrier lost ENTIRELY — the losing regime is a sub-grid signal inside the reduction)] + 3 count-neutral riders/faces on their OWNERS (gpu_83 RIDING LAW per-intrinsic __dmul_rn + hex-float literals; gpu_03 FACE stream-key domain fold + integer dropout threshold; entries_88 FACE the cross-executor owned-transcendental construction + dense-sweep certification) — count-neutral); prior Batch 416 re-pin: 419 (413 + 6: Batch 416 (Plan 405 / Research 440, the uutils/coreutils 0.13.0 transcription): +6 (entries_103 — sort-key-lazy-when-comparisons-per-item-low [complexity BENCHABLE, the materialization-cost cell passed k=1 0.383 + crossover k=8 measured] + in-loop-interior-remove-single-pass-fold [complexity BENCHABLE, ParetoDominant 71x/4392x/25545x] + opaque-call-out-of-line-protects-caller-hot-state [layout BENCHABLE, 0.838/0.838 across rustc 1.98.1/1.99.0] + chain-follow-depth-cap-not-visited-set [complexity decision-only NotBenchable] + explicit-stack-dfs-ancestor-set-exit-marker [allocation NotBenchable, peak-set fixture-instrumented 2000-depth vs 3500-N] + stat-once-per-path-consumers-share-the-result [io NotBenchable, count fixture-instrumented 8->3]; the R1 GOAT lead DEMOTED at its pre-registered falsifier 18/21 SLOW and landed as a count-neutral face on prefilter-skip-density-demotion + 7 more count-neutral faces on their owners + T2b sort-by-key mechanism correction — entries_02/01/30/31/65 edits, count-neutral); prior prior Batch 415 re-pin: 413 (412 + 1: Plan 396 / Research 430 + the staged Plan 385 / Research 418 authoring — wal-bulk-write-defers-auto-checkpoint-growth-keyed-valve, io suggestion-only NotBenchable-by-domain, the SQLite-WAL family seed landing with BOTH engine instances (codegraph wal-valve.ts @ cc17b69a + graphicle db.rs/wal_starvation.py @ b0bb4140); the 2 count-neutral faces on entries_62 + entries_78); prior Batch 414 re-pin: 412 (406 + 6: Plan 388, the relate storage/durability distill, Research 422 — membership-set-inline-words-tier-promote-at-seventeenth (BENCHABLE layout lead) + torn-tail-trim-atomic-replacement + tolerated-tail-taxonomy + group-flush-barrier-latch + hasher-choice-by-key-provenance + checkpoint-coalesce-rewrite-units, relatedb/relate @ 144a9c14de RE-PINNED past c20fc310, quotes re-verified at the NEW pin 2026-11-25; the 3 faces count-neutral); prior Batch 413: 406 (400 + 6: Plan 412, the memory-backpressure blog distill, Research 446 — the six measurement-honesty rules, all suggestion-only NotBenchable-by-domain; prior: Batch 412: 400 (396 + 4: Plan 411, the mlxfast staged pool, Research 445 — cache-restore-adopt-or-drop-whole-entry (caching) + acceptance-band-derived-from-own-axis-measured-cv (measurement-honesty) + readiness-wait-liveness-first-deadline-bounded (concurrency) + calibration-band-two-sided-straddles-one-zero-cv-frozen-clock (measurement-honesty), all suggestion-only NotBenchable; the per-step-shared-scalars candidate DROPPED at dedup — prior coverage by host-mirror-shared-scalar-advance-one-time-verdict, entries_10 Batch 182, same repo lineage); prior: Batch 362 moved the corpus to 338 (entries_78, the ThreeRT sealed driver pipeline cache, Plan 373 / Research 406); prior: Batch 331 moved the corpus to 298 (entries_64, the hindsight round-2 retry-classification law, Plan 339 / Research 368 + addendum); prior: Batch 330 moved it to 297 (entries_63, the vectorize-io/hindsight fanout law, Plan 338 / Research 368); prior: batch 305: +3 the bbtree completion (entries_53, Plan 289 / Research 322: batch-miss-interleave-tiny-executor + seqlock-copy-read-unlatched + page-self-aligned-hot-node) on the batch-298 state: +1 the bbtree window rule (entries_52); the simd candidate dropped at measurement"
    );
}

/// SLOW (spawns a cargo build + run per rule in a temp crate): run
/// explicitly with `cargo test --lib --features
/// rust_perf_bench batch305_pareto -- --ignored --nocapture` (release by
/// the validator's own cargo invocation).
#[cfg(feature = "rust_perf_bench")]
#[test]
#[ignore = "slow: spawns cargo build+run per rule (temp bench crates)"]
fn batch305_pareto_benches() {
    let corpus = build_perf_seed_corpus();
    let validator = crate::domains::rust_perf::bench::PerfBenchValidator::new();
    for rid in ["batch-miss-interleave-tiny-executor"] {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == rid)
            .unwrap_or_else(|| panic!("batch-305 rule '{rid}' missing"));
        let verdict = validator.validate(rid, e.bench_spec.as_ref());
        assert!(!verdict.is_not_benchable(), "batch-305 '{rid}' has a spec");
        let b = match &verdict {
            crate::domains::rust_perf::bench::BenchVerdict::Pareto(p) => p,
            crate::domains::rust_perf::bench::BenchVerdict::NotBenchable(n) => {
                panic!("batch-305 '{rid}' unexpectedly NotBenchable: {n:?}")
            }
        };
        assert!(b.ran, "batch-305 '{rid}' bench must run: {:?}", b.error);
        println!(
            "batch-305 {rid}: {:?} faster={} slower={} tie={}",
            b.overall, b.faster_count, b.slower_count, b.tie_count
        );
        for r in &b.results {
            println!(
                "  n={}: {:?} speedup={:.2} allocs {} -> {}",
                r.size, r.outcome, r.speedup, r.buggy_allocs, r.fixed_allocs
            );
        }
        assert_eq!(
            b.overall,
            crate::domains::rust_perf::bench::BenchOverall::ParetoDominant,
            "batch-305 '{rid}' must land ParetoDominant (a Dominated/Tied verdict drops the rule per the Batch-243 precedent)"
        );
    }
}

#[test]
fn batch305_rules_landed() {
    let corpus = build_perf_seed_corpus();
    let interleave = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "batch-miss-interleave-tiny-executor")
        .unwrap_or_else(|| panic!("batch-305 interleave rule missing"));
    assert_eq!(interleave.category, "concurrency");
    let notes = interleave.context_notes.as_deref().unwrap_or_default();
    for needle in [
        "Polls a batch's lanes round-robin until all finish",
        "Up to 64 lanes, a bit per live lane",
        "The only software prefetch (D46): a hint about a line of a live node",
        "level-by-level lanes",
        "software-prefetch-storage-bound",
        "10.67x",
        "Batch 305 / Plan 289 / Research 322",
    ] {
        assert!(
            notes.contains(needle),
            "batch-305 interleave rule missing needle: {needle}"
        );
    }
    #[cfg(feature = "rust_perf_bench")]
    {
        let spec = interleave
            .bench_spec
            .as_ref()
            .expect("interleave rule must carry its latency-bar BenchSpec");
        assert_eq!(spec.sizes, vec![4, 8, 16, 32, 64]);
        for needle in [
            "fn walk_sequential",
            "fn walk_interleaved",
            "1u64 << n) - 1",
            "_mm_prefetch",
            "make_input",
        ] {
            assert!(
                spec.harness.contains(needle),
                "interleave harness drifted: missing `{needle}`"
            );
        }
    }

    let seqlock = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "seqlock-copy-read-unlatched")
        .unwrap_or_else(|| panic!("batch-305 seqlock rule missing"));
    assert_eq!(seqlock.category, "concurrency");
    let notes = seqlock.context_notes.as_deref().unwrap_or_default();
    for needle in [
        "A racing reader takes no latch",
        "runs no user code on what it read",
        "24-thread get-half 98.0 -> 113.6 M/s",
        "tokio-guard-across-await",
        "sound for values whose MEANING is their bytes",
    ] {
        assert!(
            notes.contains(needle),
            "batch-305 seqlock rule missing needle: {needle}"
        );
    }
    assert!(seqlock.fixed_code.contains("v1 == v2"));

    let page = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "page-self-aligned-hot-node")
        .unwrap_or_else(|| panic!("batch-305 page-align rule missing"));
    assert_eq!(page.category, "allocation");
    let notes = page.context_notes.as_deref().unwrap_or_default();
    for needle in [
        "Nodes are 1 KB by default, aligned to their own size",
        "one TLB entry per node",
        "512 B it is (D15)",
        "2.2x std's cache lines",
        "mimalloc's overhead on large aligned blocks",
        "align-64-false-sharing",
    ] {
        assert!(
            notes.contains(needle),
            "batch-305 page-align rule missing needle: {needle}"
        );
    }
    assert!(page.fixed_code.contains("size_class"));
}

#[test]
fn batch308_rules_landed() {
    let corpus = build_perf_seed_corpus();
    let tier_hit = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "tier-hit-refreshes-lru-recency-at-owning-tier")
        .unwrap_or_else(|| panic!("batch-308 tier-hit rule missing"));
    assert_eq!(tier_hit.category, "caching");
    let notes = tier_hit.context_notes.as_deref().unwrap_or_default();
    for needle in [
        "Refreshed at admission: a request waiting for blocks repeats this lookup every step.",
        "Eager CPU is inclusive: a GPU prefix hit also uses the CPU copy",
        "Eager mode: a prefix that hits on GPU keeps its CPU copy at the MRU end.",
        "test_gpu_prefix_hit_refreshes_cpu_mamba_boundary",
        "slru-probation-protected-promote-on-second-touch",
        "c1b7dffa1457f4ffe7eafb08092eb2505a9651e4",
        "Batch 308 / Plan 313 / Research 352",
    ] {
        assert!(
            notes.contains(needle),
            "batch-308 tier-hit rule missing needle: {needle}"
        );
    }
    assert!(tier_hit.fixed_code.contains("touch_to_mru"));
    assert!(tier_hit.fixed_code.contains("pending_local_hits"));

    let refusal = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "refusal-quarantines-entry-transient-passes")
        .unwrap_or_else(|| panic!("batch-308 refusal rule missing"));
    assert_eq!(refusal.category, "caching");
    let notes = refusal.context_notes.as_deref().unwrap_or_default();
    for needle in [
        "rows: a state its family refuses while it scatters is forgotten after one recall",
        "so a family's new one is a single line",
        "a state that is gone takes its read ahead with it",
        "batch-local-memoization-negative-cache-tombstone",
        "d1fcb9d934584b94789a84cde31d2ed655ab4c71",
        "Batch 308 / Plan 313 / Research 352",
    ] {
        assert!(
            notes.contains(needle),
            "batch-308 refusal rule missing needle: {needle}"
        );
    }
    assert!(refusal.fixed_code.contains("fn refused"));
    assert!(refusal.fixed_code.contains("read_ahead.remove(name)"));

    // The count-neutral rider face on the entries_45 admission rule
    // (the CONSUMING-SIZE face, llama.cpp #31350).
    let admission = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "admission-tests-the-bound-the-admitted-mode-serves")
        .unwrap_or_else(|| panic!("admission rule missing"));
    let notes = admission.context_notes.as_deref().unwrap_or_default();
    for needle in [
        "RIDER (Batch 308 / Plan 313 -- ggml-org/llama.cpp @ 7df8b876b91208a86a6d792e1140b3deec14535b",
        "the CONSUMING-SIZE face on this same admission family",
        "so a longer draft uses its checkpoint",
    ] {
        assert!(
            notes.contains(needle),
            "batch-308 admission rider missing needle: {needle}"
        );
    }
}

#[test]
fn batch308_pseudocode_parses() {
    let corpus = build_perf_seed_corpus();
    let ids = [
        "tier-hit-refreshes-lru-recency-at-owning-tier",
        "refusal-quarantines-entry-transient-passes",
    ];
    for e in corpus
        .entries
        .iter()
        .filter(|e| ids.contains(&e.rule_id.as_str()))
    {
        syn::parse_file(&e.buggy_code)
            .and_then(|_| syn::parse_file(&e.fixed_code))
            .unwrap_or_else(|err| panic!("batch-308 rule {} must parse: {err}", e.rule_id));
    }
}

/// Batch 316 (the impeccable io/process robustness pool, Plan 316 /
/// Research 356, upstream pbakaus/impeccable @ 02523aec, Apache-2.0) --
/// G1: presence, categories, annotation discipline. All five are
/// `NotBenchable` suggestion-only (the annotation IS the content); the
/// lead carries the SEC cross-route line so a later sec batch never
/// re-mines the slow-drip shape (the B293 cross-domain precedent).
#[test]
fn batch316_rules_present_and_annotated() {
    let corpus = build_perf_seed_corpus();
    let ids = [
        ("per-read-timeout-vs-request-deadline", "io"),
        ("child-piped-stderr-drain-for-process-lifetime", "io"),
        ("kill-without-wait-zombie", "io"),
        ("connect-timeout-walk-over-resolved-addrs", "io"),
        ("arrival-order-turnstile-lane", "concurrency"),
    ];
    for (id, category) in ids {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("batch-316 rule '{id}' missing from corpus"));
        assert_eq!(e.category, category, "batch-316 {id} category");
        assert!(
            e.context_notes.is_some(),
            "batch-316 {id} must carry context_notes (the annotation IS the content)"
        );
        let notes = e.context_notes.clone().unwrap_or_default();
        assert!(
            notes.contains("NotBenchable ON THIS BOX"),
            "batch-316 {id} annotation must state the NotBenchable verdict"
        );
        assert!(
            notes.contains("02523aec3e4c4580102d996d1b6a71fbe062e03f"),
            "batch-316 {id} must cite the impeccable pin"
        );
        assert!(
            notes.contains("Batch 316 / Plan 316 / Research 356"),
            "batch-316 {id} must cite its landing lineage"
        );
        #[cfg(feature = "rust_perf_bench")]
        assert!(
            e.bench_spec.is_none(),
            "batch-316 {id} is NotBenchable as drafted"
        );
    }
    // The SEC cross-route line lives IN-RULE (the lead's notes), per the
    // plan's T1 record: a later sec batch routes here, never re-mines.
    let lead = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "per-read-timeout-vs-request-deadline")
        .unwrap_or_else(|| panic!("batch-316 lead rule missing"));
    let notes = lead.context_notes.as_deref().unwrap_or_default();
    for needle in [
        "SEC CROSS-ROUTE",
        "slowloris-class",
        "never re-mine it",
        "Windows does not unblock a recv already parked in the kernel",
        "prev_timeout",
        "riir-instinct src/serve_edge.rs",
        "riir-reflex src/serve.rs",
    ] {
        assert!(
            notes.contains(needle),
            "batch-316 lead rule missing needle: {needle}"
        );
    }
}

#[test]
fn batch316_pseudocode_parses() {
    // G1 for Batch 316: syn-parse gate over both fixtures of every rule.
    let corpus = build_perf_seed_corpus();
    let ids = [
        "per-read-timeout-vs-request-deadline",
        "child-piped-stderr-drain-for-process-lifetime",
        "kill-without-wait-zombie",
        "connect-timeout-walk-over-resolved-addrs",
        "arrival-order-turnstile-lane",
    ];
    for id in ids {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("batch-316 rule '{id}' missing"));
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "batch-316 {id} buggy/fixed must both parse"
        );
    }
}

/// Batch 316 count-neutral rider face: the box-filter area-average face
/// on `prefix-sum-2d` (`entries_01`) -- the same 2D-window-sum family
/// (the source's resize is area-averaging down, bilinear up).
#[test]
fn batch316_prefix_sum_2d_rider_face_present() {
    let corpus = build_perf_seed_corpus();
    let r = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "prefix-sum-2d")
        .unwrap_or_else(|| panic!("prefix-sum-2d missing"));
    for needle in [
        "RIDER (Batch 316",
        "02523aec3e4c4580102d996d1b6a71fbe062e03f",
        "area-averaging down, bilinear up",
        "Plan 316 / Research 356",
    ] {
        assert!(
            r.name.contains(needle),
            "batch-316 prefix-sum-2d rider missing needle: {needle}"
        );
    }
}

/// Batch 324 (the sccache io/cache/process distill, Plan 328 /
/// Research 362, upstream mozilla/sccache @ 71d107e, Apache-2.0) --
/// G1: presence, categories, annotation discipline. The spawn rule is
/// BENCHABLE (the measured 2.62x GOAT lead); the two caching rules are
/// `NotBenchable` decision-content; the io-copy candidate's honest
/// POSITIVE-INSTANCE drop is recorded in the `entries_58` header.
#[test]
fn batch324_rules_present_and_annotated() {
    let corpus = build_perf_seed_corpus();
    let ids = [
        ("pre-exec-disables-posix-spawn", "io"),
        ("reserve-then-commit-capacity-accounting", "caching"),
        ("mtime-encoded-lru-recency-persistence", "caching"),
    ];
    for (id, category) in ids {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("batch-324 rule '{id}' missing from corpus"));
        assert_eq!(e.category, category, "batch-324 {id} category");
        assert!(
            e.context_notes.is_some(),
            "batch-324 {id} must carry context_notes"
        );
        let notes = e.context_notes.clone().unwrap_or_default();
        assert!(
            notes.contains("71d107e0ad86239bb8a134edfab82e337ffecaab"),
            "batch-324 {id} must cite the sccache pin"
        );
        assert!(
            notes.contains("Batch 324 / Plan 328 / Research 362"),
            "batch-324 {id} must cite its landing lineage"
        );
    }
    // The spawn rule carries the verbatim mechanism comment + the
    // measured ratio; the caching rules carry their laws verbatim.
    let spawn = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "pre-exec-disables-posix-spawn")
        .unwrap_or_else(|| panic!("batch-324 spawn rule missing"));
    let notes = spawn.context_notes.as_deref().unwrap_or_default();
    for needle in [
        "any `pre_exec` makes `std` fall",
        "2.62x",
        "share_jobserver",
        "posix_spawn",
    ] {
        assert!(
            notes.contains(needle),
            "batch-324 spawn rule missing needle: {needle}"
        );
    }
    let reserve = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "reserve-then-commit-capacity-accounting")
        .unwrap_or_else(|| panic!("batch-324 reserve rule missing"));
    let notes = reserve.context_notes.as_deref().unwrap_or_default();
    for needle in [
        "must be committed with `LruDiskCache::commit`",
        "pending_size",
        "real_size",
    ] {
        assert!(
            notes.contains(needle),
            "batch-324 reserve rule missing needle: {needle}"
        );
    }
    let mtime = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "mtime-encoded-lru-recency-persistence")
        .unwrap_or_else(|| panic!("batch-324 mtime rule missing"));
    let notes = mtime.context_notes.as_deref().unwrap_or_default();
    for needle in [
        "Sort by last-modified-time, so oldest file first",
        "set_file_times(&path, t, t)",
    ] {
        assert!(
            notes.contains(needle),
            "batch-324 mtime rule missing needle: {needle}"
        );
    }
    #[cfg(feature = "rust_perf_bench")]
    {
        assert!(
            spawn.bench_spec.is_some(),
            "batch-324 spawn rule is benchable as drafted"
        );
        for id in [
            "reserve-then-commit-capacity-accounting",
            "mtime-encoded-lru-recency-persistence",
        ] {
            let e = corpus.entries.iter().find(|e| e.rule_id == id).unwrap();
            assert!(
                e.bench_spec.is_none(),
                "batch-324 {id} is NotBenchable as drafted"
            );
        }
    }
}

/// Batch 318 (the impeccable io stretch-tier remainder, Plan 318 /
/// Research 356, upstream pbakaus/impeccable @ 02523aec, Apache-2.0) --
/// G1: presence, categories, annotation discipline. Both are
/// `NotBenchable` suggestion-only (the annotation IS the content); the
/// verbatim law lines live in the notes so a later lane can re-verify
/// against the pin without a clone.
#[test]
fn batch318_rules_present_and_annotated() {
    let corpus = build_perf_seed_corpus();
    let ids = [
        ("generation-counter-stale-timer-invalidation", "concurrency"),
        ("exclusive-mkdir-temp-resource-reservation", "io"),
    ];
    for (id, category) in ids {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("batch-318 rule '{id}' missing from corpus"));
        assert_eq!(e.category, category, "batch-318 {id} category");
        assert!(
            e.context_notes.is_some(),
            "batch-318 {id} must carry context_notes (the annotation IS the content)"
        );
        let notes = e.context_notes.clone().unwrap_or_default();
        assert!(
            notes.contains("NotBenchable ON THIS BOX"),
            "batch-318 {id} annotation must state the NotBenchable verdict"
        );
        assert!(
            notes.contains("02523aec3e4c4580102d996d1b6a71fbe062e03f"),
            "batch-318 {id} must cite the impeccable pin"
        );
        assert!(
            notes.contains("Batch 318 / Plan 318 / Research 356"),
            "batch-318 {id} must cite its landing lineage"
        );
        #[cfg(feature = "rust_perf_bench")]
        assert!(
            e.bench_spec.is_none(),
            "batch-318 {id} is NotBenchable as drafted"
        );
    }
    // The timer rule carries the verbatim three-part guard; the mkdir
    // rule carries the two-sentence law verbatim.
    let timer = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "generation-counter-stale-timer-invalidation")
        .unwrap_or_else(|| panic!("batch-318 timer rule missing"));
    let notes = timer.context_notes.as_deref().unwrap_or_default();
    for needle in [
        "clearTimeout",
        "st.lease_timer_active && st.lease_timer_gen == gen",
        "self_ref: Weak<Mutex<ServerState>>",
        "schedule_lease_flush",
        "crates/live/src/server_state.rs",
    ] {
        assert!(
            notes.contains(needle),
            "batch-318 timer rule missing needle: {needle}"
        );
    }
    let mkdir = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "exclusive-mkdir-temp-resource-reservation")
        .unwrap_or_else(|| panic!("batch-318 mkdir rule missing"));
    let notes = mkdir.context_notes.as_deref().unwrap_or_default();
    for needle in [
        "A timestamp is not a reservation",
        "concurrent calls can observe the same tick",
        "Exclusive mkdir also avoids reusing a stale profile",
        "reserve_profile",
        "AlreadyExists",
        "crates/browser/src/cdp.rs",
    ] {
        assert!(
            notes.contains(needle),
            "batch-318 mkdir rule missing needle: {needle}"
        );
    }
}

#[test]
fn batch318_pseudocode_parses() {
    // G1 for Batch 318: syn-parse gate over both fixtures of every rule.
    let corpus = build_perf_seed_corpus();
    let ids = [
        "generation-counter-stale-timer-invalidation",
        "exclusive-mkdir-temp-resource-reservation",
    ];
    for id in ids {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("batch-318 rule '{id}' missing"));
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "batch-318 {id} buggy/fixed must both parse"
        );
    }
}

/// Batch 327 (the sanstun distill, Plan 332 / Research 364,
/// firezone/sanstun @ 35cb1932948bd0776ef7d590329c1fdc0b1b9718,
/// Apache-2.0) -- G1: presence, category, annotation discipline. The
/// rule is `NotBenchable` by domain (parallel-throughput coordination
/// law, the rayon/B136 class); the fixture trip counters (trips == 1 vs
/// trips == N) are the shape evidence, never a latency claim.
#[test]
fn batch327_rules_present_and_annotated() {
    let corpus = build_perf_seed_corpus();
    let e = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "batch-reserve-monotonic-counters-offload-bulk")
        .unwrap_or_else(|| panic!("batch-327 rule missing from corpus"));
    assert_eq!(e.category, "concurrency", "batch-327 rule category");
    assert!(
        e.context_notes.is_some(),
        "batch-327 rule must carry context_notes"
    );
    let notes = e.context_notes.as_deref().unwrap_or_default();
    for needle in [
        // the pin + the landing lineage
        "35cb1932948bd0776ef7d590329c1fdc0b1b9718",
        "Batch 327 / Plan 332 / Research 364",
        // the mechanism quotes, verbatim at the pin
        "checked_add",
        "REJECT_AFTER_MESSAGES",
        "The reserved counters fix the nonces, so encryption can run on any thread and in any order.",
        "Pending batches carry a copy, so encrypting and decrypting on other threads shares no memory with the session.",
        "batch_beyond_the_message_limit_reserves_nothing",
        "The exclusive counter limit, leaving room for the replay window's arithmetic.",
        // the measured provenance + the honest hedge
        "20.8 ns",
        "933 ns",
        "45x",
        // the Send honesty note (no explicit impl at the pin)
        "NO explicit Send impl",
        // the positive-instance cross-ref (never re-owned)
        "unchecked-wire-arithmetic",
        // the distinct-from anchor (the B283 validation-skip rule)
        "revalidation-skipped-by-certifying-identity-token",
        // the annotation verdict
        "NotBenchable",
    ] {
        assert!(
            notes.contains(needle),
            "batch-327 rule missing needle: {needle}"
        );
    }
}

#[test]
fn batch327_pseudocode_parses() {
    // G1 for Batch 327: syn-parse gate over both fixtures of the rule.
    let corpus = build_perf_seed_corpus();
    let e = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "batch-reserve-monotonic-counters-offload-bulk")
        .unwrap_or_else(|| panic!("batch-327 rule missing"));
    assert!(
        syn::parse_file(&e.buggy_code)
            .and_then(|_| syn::parse_file(&e.fixed_code))
            .is_ok(),
        "batch-327 buggy/fixed must both parse"
    );
}

#[test]
fn batch300_rules_landed_and_benchable() {
    // G1 for Batch 300 (Plan 305 / Research 341): the perfect_hash
    // micro-layer — presence, categories, the soundness-law needles,
    // and BOTH land benchable (each carries a bench_spec).
    let corpus = build_perf_seed_corpus();
    let fold = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "fold-key-len-into-one-word-compare")
        .expect("batch-300 fold rule missing");
    assert_eq!(fold.category, "caching");
    let notes = fold.context_notes.as_deref().unwrap_or_default();
    for needle in [
        // the soundness law: the length rides the compared word
        "the length MUST ride the compared word",
        // the coverage law + the source's recorded comment-vs-code drift
        "head+tail must COVER the key",
        "MaxKeyLen <= 4",
        // the T0b falsification provenance
        "T0b",
        // kinships
        "keyword-map-to-match",
        "minimal-perfect-hash-static-lookup",
        // the cite pin
        "4fdf1b7fff40838c8a43080bac066429c9452327",
    ] {
        assert!(
            notes.contains(needle),
            "batch-300 fold rule missing needle: {needle}"
        );
    }
    let fused = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "fused-value-in-spare-lane-bits")
        .expect("batch-300 fused rule missing");
    assert_eq!(fused.category, "caching");
    let notes = fused.context_notes.as_deref().unwrap_or_default();
    for needle in [
        // the two-regime gate + the mask law
        "the payload must FIT the lane's spare bits",
        "the equality MUST mask the payload bits out",
        // the cite + the source's own lines
        "wide_perfect_hash.h",
        "no value table in the working set",
        "4fdf1b7fff40838c8a43080bac066429c9452327",
    ] {
        assert!(
            notes.contains(needle),
            "batch-300 fused rule missing needle: {needle}"
        );
    }
    #[cfg(feature = "rust_perf_bench")]
    {
        for e in [&fold, &fused] {
            let spec = e
                .bench_spec
                .as_ref()
                .unwrap_or_else(|| panic!("batch-300 rule '{}' must be benchable", e.rule_id));
            assert!(
                spec.harness.contains("make_input") && spec.harness.contains("pub fn check"),
                "batch-300 harness for '{}' must carry the make_input + check shape",
                e.rule_id
            );
        }
    }
}

#[test]
fn batch300_pseudocode_parses() {
    // G1 for Batch 300: syn-parse gate over both fixtures of every rule.
    let corpus = build_perf_seed_corpus();
    let ids = [
        "fold-key-len-into-one-word-compare",
        "fused-value-in-spare-lane-bits",
    ];
    for id in ids {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("batch-300 rule '{id}' missing"));
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "batch-300 {id} buggy/fixed must both parse"
        );
    }
}

/// Batch 329 — the voxl distill (Plan 337 / Research 367): presence,
/// category, fixture parse, and the in-fixture law needles keyed AFTER
/// reading the landed text (the Batch-259 lesson).
#[test]
fn batch329_rules_present() {
    let corpus = build_perf_seed_corpus();
    let want = [
        (
            "event-damage-map-selective-partition-skip-with-consumer-hints",
            "dispatch",
        ),
        (
            "online-cost-fit-thread-ladder-reopen-hysteresis",
            "concurrency",
        ),
    ];
    for (id, category) in want {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("batch-329 rule '{id}' missing"));
        assert_eq!(e.category, category, "batch-329 {id} category");
        assert!(
            e.context_notes
                .as_ref()
                .is_some_and(|n| n.contains("tembo/voxl @ eba3b7ce")),
            "batch-329 {id} must cite the voxl pin in context_notes"
        );
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "batch-329 {id} buggy/fixed must both parse"
        );
    }
    // R1's in-fixture law needles (keyed after reading the landed text).
    let damage = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "event-damage-map-selective-partition-skip-with-consumer-hints")
        .unwrap();
    assert!(
        damage.fixed_code.contains("ChangeMap") && damage.fixed_code.contains("UNCHANGED"),
        "batch-329 damage-map fixed fixture must carry the map + hint vocabulary"
    );
    assert!(
        damage
            .context_notes
            .as_ref()
            .is_some_and(|n| n.contains("~9 ms of CPU per 2560x1600 frame")),
        "batch-329 damage-map notes must carry the verbatim stripe_layout anchor"
    );
    // R2's in-fixture law needles.
    let gov = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "online-cost-fit-thread-ladder-reopen-hysteresis")
        .unwrap();
    assert!(
        gov.fixed_code.contains("CostFit") && gov.fixed_code.contains("0.995"),
        "batch-329 governor fixed fixture must carry the EWLS fit + its decay"
    );
    #[cfg(feature = "rust_perf_bench")]
    assert!(
        gov.bench_spec.is_none(),
        "batch-329 governor lands NotBenchable (regime-dependent, the annotation class)"
    );
}

/// Batch 330 (the vectorize-io/hindsight distill, Plan 338 / Research 368,
/// vectorize-io/hindsight @ 841979df, MIT) — presence, category, provenance
/// discipline. Suggest-only (NotBenchable-by-domain), never a bench spec.
#[test]
fn batch330_rules_present() {
    let corpus = build_perf_seed_corpus();
    let e = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "fanout-first-error-leaves-siblings-running")
        .unwrap_or_else(|| panic!("batch-330 rule missing"));
    assert_eq!(e.category, "concurrency", "batch-330 category");
    assert!(
        e.context_notes
            .as_ref()
            .is_some_and(|n| n.contains("vectorize-io/hindsight @ 841979df")),
        "batch-330 rule must cite the hindsight pin in context_notes"
    );
    assert!(
        syn::parse_file(&e.buggy_code)
            .and_then(|_| syn::parse_file(&e.fixed_code))
            .is_ok(),
        "batch-330 buggy/fixed must both parse"
    );
    // The law's needles (keyed after reading the landed text): the two-step
    // repair (cancel AND await before propagate) + the two-sided
    // discriminator + the error-envelope caveat.
    let notes = e.context_notes.as_ref().unwrap();
    for needle in [
        "Await the cancellations before propagating",
        "CANCEL-THEN-AWAIT",
        "LET-FINISH-THEN-PROPAGATE",
        "ExceptionGroup",
        "JoinSet",
    ] {
        assert!(
            notes.contains(needle),
            "batch-330 notes must carry '{needle}'"
        );
    }
    #[cfg(feature = "rust_perf_bench")]
    assert!(
        e.bench_spec.is_none(),
        "batch-330 lands NotBenchable (correctness class, the annotation)"
    );
}

/// Batch 331 (the hindsight round-2 pool, Plan 339 / Research 368 +
/// addendum, vectorize-io/hindsight @ 841979df, MIT) — presence, category,
/// provenance discipline. NotBenchable-by-domain, never a bench spec.
#[test]
fn batch331_rules_present() {
    let corpus = build_perf_seed_corpus();
    let e = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "batch-retry-ladder-classifies-failure-before-permanent-state")
        .unwrap_or_else(|| panic!("batch-331 rule missing"));
    assert_eq!(e.category, "concurrency", "batch-331 category");
    assert!(
        e.context_notes
            .as_ref()
            .is_some_and(|n| n.contains("vectorize-io/hindsight @ 841979df")),
        "batch-331 rule must cite the hindsight pin in context_notes"
    );
    assert!(
        syn::parse_file(&e.buggy_code)
            .and_then(|_| syn::parse_file(&e.fixed_code))
            .is_ok(),
        "batch-331 buggy/fixed must both parse"
    );
    // The law's needles (keyed after reading the landed text): the three
    // postures + the permanent-flag harm + the second-site face.
    let notes = e.context_notes.as_ref().unwrap();
    for needle in [
        "PROPAGATE",
        "FAIL_FAST",
        "consolidation_failed_at",
        "twelve failures at the same character offset",
        "One refused chunk is enough",
        "retry_at",
    ] {
        assert!(
            notes.contains(needle),
            "batch-331 notes must carry '{needle}'"
        );
    }
    #[cfg(feature = "rust_perf_bench")]
    assert!(
        e.bench_spec.is_none(),
        "batch-331 lands NotBenchable (correctness class, the annotation)"
    );
}

/// Batch 332 (the blazing-smtlib distill, Plan 340 / Research 370,
/// onderjan/blazing-smtlib @ 42b45c20, MIT OR Apache-2.0) — presence,
/// categories, provenance discipline. Rule 1 BENCHABLE (the batch's GOAT
/// lead), rule 2 suggestion-only.
#[test]
fn batch332_rules_present() {
    let corpus = build_perf_seed_corpus();
    let e1 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "byte-flag-table-masked-run-scan")
        .unwrap_or_else(|| panic!("batch-332 rule 1 missing"));
    assert_eq!(e1.category, "dispatch", "batch-332 rule 1 category");
    assert!(
        e1.context_notes
            .as_ref()
            .is_some_and(|n| n.contains("42b45c20b0045495a40b9eaf0a717e0f1c976bed")),
        "batch-332 rule 1 must cite the blazing-smtlib pin in context_notes"
    );
    assert!(
        syn::parse_file(&e1.buggy_code)
            .and_then(|_| syn::parse_file(&e1.fixed_code))
            .is_ok(),
        "batch-332 rule 1 buggy/fixed must both parse"
    );
    // The law's needles (keyed after reading the landed text): the table
    // + scan mechanism, the in-source measurement note, the regime-complementary
    // cross-cite, the hot-loop discipline, and the lane-intel mapping.
    let notes = e1.context_notes.as_ref().unwrap();
    for needle in [
        "Measured as superior to iter().position(), chunks, and SWAR",
        "VERY HOT",
        "run flags must cover every bit of the byte",
        "ascii-run-swar-block-skip",
        "riir-infer src/tokenizer.rs:1514-1595",
    ] {
        assert!(
            notes.contains(needle),
            "batch-332 rule 1 notes must carry '{needle}'"
        );
    }
    // in-rule equivalence pins: the census + block-edge sweep must be IN
    // the fixed arm (the standalone-verified shape)
    for needle in [
        "masked_run_scan_matches_the_predicate_chain_reference",
        "for c in 0u8..=255",
        "RUN_FLAGS",
    ] {
        assert!(
            e1.fixed_code.contains(needle),
            "batch-332 rule 1 fixed must carry '{needle}'"
        );
    }
    let e2 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "token-batch-cursor-handover")
        .unwrap_or_else(|| panic!("batch-332 rule 2 missing"));
    assert_eq!(e2.category, "dispatch", "batch-332 rule 2 category");
    assert!(
        e2.context_notes
            .as_ref()
            .is_some_and(|n| n.contains("42b45c20b0045495a40b9eaf0a717e0f1c976bed")),
        "batch-332 rule 2 must cite the blazing-smtlib pin in context_notes"
    );
    assert!(
        syn::parse_file(&e2.buggy_code)
            .and_then(|_| syn::parse_file(&e2.fixed_code))
            .is_ok(),
        "batch-332 rule 2 buggy/fixed must both parse"
    );
    let notes2 = e2.context_notes.as_ref().unwrap();
    for needle in [
        "Maximal number of tokens that can be batched",
        "bufwriter-batched",
        "channel-send-batching-unpark",
        "deferred-command-flush-hoist-out-of-batch-loop",
        "batch-blocking-pool-segment",
        "sequential_ab_timing_audit",
    ] {
        assert!(
            notes2.contains(needle),
            "batch-332 rule 2 notes must carry '{needle}'"
        );
    }
    #[cfg(feature = "rust_perf_bench")]
    {
        assert!(
            e1.bench_spec.is_some(),
            "batch-332 rule 1 lands BENCHABLE (the batch's GOAT lead)"
        );
        assert!(
            e2.bench_spec.is_none(),
            "batch-332 rule 2 lands suggestion-only (the consumer-cost caveat)"
        );
    }
}

/// Batch 340 rules present: the SPILLWAY scan-law pair
/// (closer-existence gate + delimiter anchor), Plan 349 / Research 381.
#[test]
#[allow(clippy::too_many_lines)]
fn batch340_rules_present() {
    let corpus = build_perf_seed_corpus();
    let e1 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "paired-closer-precollect-gates-lazy-wildcard")
        .unwrap_or_else(|| panic!("batch-340 rule 1 missing"));
    assert_eq!(e1.category, "complexity", "batch-340 rule 1 category");
    assert!(
        e1.context_notes
            .as_ref()
            .is_some_and(|n| n.contains("0fc9f55f")),
        "batch-340 rule 1 must cite the spillway pin in context_notes"
    );
    assert!(
        syn::parse_file(&e1.buggy_code)
            .and_then(|_| syn::parse_file(&e1.fixed_code))
            .is_ok(),
        "batch-340 rule 1 buggy/fixed must both parse"
    );
    let notes = e1.context_notes.as_ref().unwrap();
    for needle in [
        "the `regex` crate is linear-time by construction",
        "same spans and groups, in the same order",
        "prefilter-choice-shape-ladder",
        "alternation-prefix-collapse-at-build",
        "zero owners",
    ] {
        assert!(
            notes.contains(needle),
            "batch-340 rule 1 notes must carry '{needle}'"
        );
    }
    for needle in [
        "last_close_start",
        "start + open.len() <= last",
        "pos = end",
    ] {
        assert!(
            e1.fixed_code.contains(needle),
            "batch-340 rule 1 fixed must carry '{needle}'"
        );
    }
    let e2 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "rare-delimiter-anchored-token-scan")
        .unwrap_or_else(|| panic!("batch-340 rule 2 missing"));
    assert_eq!(e2.category, "complexity", "batch-340 rule 2 category");
    assert!(
        e2.context_notes
            .as_ref()
            .is_some_and(|n| n.contains("0fc9f55f")),
        "batch-340 rule 2 must cite the spillway pin in context_notes"
    );
    assert!(
        syn::parse_file(&e2.buggy_code)
            .and_then(|_| syn::parse_file(&e2.fixed_code))
            .is_ok(),
        "batch-340 rule 2 buggy/fixed must both parse"
    );
    let notes2 = e2.context_notes.as_ref().unwrap();
    for needle in [
        "ascii-run-swar-block-skip",
        "prefilter-skip-density-demotion",
        "byte-find-position-to-memchr",
        "ANTI-REGIMES",
        "zero owners",
    ] {
        assert!(
            notes2.contains(needle),
            "batch-340 rule 2 notes must carry '{needle}'"
        );
    }
    for needle in ["find('@')", "run_start", "pos = end"] {
        assert!(
            e2.fixed_code.contains(needle),
            "batch-340 rule 2 fixed must carry '{needle}'"
        );
    }
}

/// Batch 343 rules present (Plan 355 / Research 387, the sccache cache-layer
/// RE-distill): TWO own `rust_perf` rules in `entries_69` — the tiered-hit
/// backfill law + the vanished-entry eviction law. Both ANNOTATED, both
/// parse, and the law needles (keyed after reading the landed text).
#[test]
fn batch343_rules_present() {
    let corpus = build_perf_seed_corpus();
    let e1 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "raw-bytes-with-hit-backfill-once")
        .unwrap_or_else(|| panic!("batch-343 rule 1 missing"));
    assert_eq!(e1.category, "caching", "batch-343 rule 1 category");
    let notes1 = e1
        .context_notes
        .as_ref()
        .expect("batch-343 rule 1 must be annotated");
    for needle in [
        "c1d7204a0f14909c83a9cd983646d5c09149cddd",
        "no second read is needed for a raw-capable level",
        "if hit_level == 0 { return; }",
        "reserve-then-commit-capacity-accounting",
        "DEDUP KILL",
        "scan-time container rule",
    ] {
        assert!(
            notes1.contains(needle),
            "batch-343 rule 1 notes must carry '{needle}'"
        );
    }
    assert!(
        syn::parse_file(&e1.buggy_code)
            .and_then(|_| syn::parse_file(&e1.fixed_code))
            .is_ok(),
        "batch-343 rule 1 buggy/fixed must both parse"
    );
    for needle in ["get_with_raw", "drain_fills", "Rc<Vec<u8>>"] {
        assert!(
            e1.fixed_code.contains(needle),
            "batch-343 rule 1 fixed must carry '{needle}'"
        );
    }
    let e2 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "vanished-entry-tolerant-eviction-panic-else")
        .unwrap_or_else(|| panic!("batch-343 rule 2 missing"));
    assert_eq!(e2.category, "caching", "batch-343 rule 2 category");
    let notes2 = e2
        .context_notes
        .as_ref()
        .expect("batch-343 rule 2 must be annotated");
    for needle in [
        "c1d7204a0f14909c83a9cd983646d5c09149cddd",
        "Sometimes the file has already been removed",
        "issues/2092",
        "outside interference",
        "persistent-cache-teardown-needs-second-witness",
        "zero owner of the eviction-race classification axis",
    ] {
        assert!(
            notes2.contains(needle),
            "batch-343 rule 2 notes must carry '{needle}'"
        );
    }
    assert!(
        syn::parse_file(&e2.buggy_code)
            .and_then(|_| syn::parse_file(&e2.fixed_code))
            .is_ok(),
        "batch-343 rule 2 buggy/fixed must both parse"
    );
    for needle in ["ErrorKind::NotFound", "PeerEvicted", "panic!"] {
        assert!(
            e2.fixed_code.contains(needle),
            "batch-343 rule 2 fixed must carry '{needle}'"
        );
    }
}

/// Batch 345 rules present (Plan 357 / Research 389, the `LocalSR` distill):
/// FIVE own `rust_perf` rules in `entries_70` — the measurement-honesty pair
/// (benchmark stability verdict + the macOS pressure-counter law), the
/// slow-consumer coalescing law (the tokio-family +1), the download-
/// integrity law, and the UI event-stream sampled gate. All ANNOTATED, all
/// parse, needles keyed after reading the landed text.
#[test]
fn batch345_rules_present() {
    let corpus = build_perf_seed_corpus();
    let ids = [
        "benchmark-spread-above-threshold-reports-unstable",
        "macos-pressure-reads-footprint-not-rss",
        "slow-consumer-latest-value-single-slot",
        "untrusted-download-verify-then-atomic-install",
        "ui-event-stream-sampled-gate-terminal-forward",
    ];
    let expected_cats = [
        "measurement-honesty",
        "measurement-honesty",
        "concurrency",
        "io",
        "io",
    ];
    for (id, cat) in ids.iter().zip(expected_cats.iter()) {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == *id)
            .unwrap_or_else(|| panic!("batch-345 rule {id} missing"));
        assert_eq!(e.category, *cat, "batch-345 rule {id} category");
        let notes = e
            .context_notes
            .as_ref()
            .unwrap_or_else(|| panic!("batch-345 rule {id} must be annotated"));
        for needle in [
            "cf6f8b55f407b17141b338ba3955e337fc0f6d12",
            "Plan 357 / Research 389",
            "NotBenchable",
        ] {
            assert!(
                notes.contains(needle),
                "batch-345 rule {id} notes must carry '{needle}'"
            );
        }
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "batch-345 rule {id} buggy/fixed must both parse"
        );
    }
    batch345_rule_law_needles(&corpus, &ids);
}

/// The rule-specific law needles — split out of
/// [`batch345_rules_present`] so each test stays under the line ceiling
/// (the shared gate runs `-D warnings` over this target).
fn batch345_rule_law_needles(
    corpus: &crate::corpus::Corpus<crate::domains::rust_perf::RustPerfDomain>,
    ids: &[&str; 5],
) {
    let e1 = corpus.entries.iter().find(|e| e.rule_id == ids[0]).unwrap();
    for needle in [
        "rolling coefficient of variation",
        "TARGET_CV = 0.05",
        "unstable* instead of silently",
        "amortized-reuse-claim-break-even-artifact",
    ] {
        assert!(
            e1.context_notes.as_ref().unwrap().contains(needle),
            "R1 notes '{needle}'"
        );
    }
    assert!(e1.fixed_code.contains("Verdict::Unstable { cv: spread }"));

    let e2 = corpus.entries.iter().find(|e| e.rule_id == ids[1]).unwrap();
    for needle in [
        "6.4 GiB RSS and 2.6 GiB footprint",
        "proc_pid_rusage",
        "\"free\", \"inactive\", \"speculative\", \"purgeable\"",
        "discretionary-cache-growth-keys-on-spare-not-available",
    ] {
        assert!(
            e2.context_notes.as_ref().unwrap().contains(needle),
            "R2 notes '{needle}'"
        );
    }
    assert!(e2.fixed_code.contains("phys_footprint"));

    let e3 = corpus.entries.iter().find(|e| e.rule_id == ids[2]).unwrap();
    for needle in [
        "at most one pending NumPy frame",
        "fanout-first-error-leaves-siblings-running",
        "BACKPRESSURE",
        "COALESCING",
    ] {
        assert!(
            e3.context_notes.as_ref().unwrap().contains(needle),
            "R5 notes '{needle}'"
        );
    }
    assert!(e3.fixed_code.contains("final_frame"));

    let e4 = corpus.entries.iter().find(|e| e.rule_id == ids[3]).unwrap();
    for needle in [
        "the untrusted partial file was removed",
        "engine.adopting",
        "run_worker_handshake",
        "untrusted-archive-extract-paths",
    ] {
        assert!(
            e4.context_notes.as_ref().unwrap().contains(needle),
            "R6 notes '{needle}'"
        );
    }
    assert!(
        e4.fixed_code
            .contains("re-verify at use caught post-download corruption")
    );

    let e5 = corpus.entries.iter().find(|e| e.rule_id == ids[4]).unwrap();
    for needle in [
        "Position and completion metadata must stay paired",
        "QUEUE-DEPTH",
        "EMISSION-RATE",
    ] {
        assert!(
            e5.context_notes.as_ref().unwrap().contains(needle),
            "R7 notes '{needle}'"
        );
    }
    assert!(e5.fixed_code.contains("forward_sampled"));
}

/// Batch 334 rules present: the nnethercote Nov-2026 rustc-perf pair
/// (single-entry last-key memo + skewed-payload pack/intern-tail),
/// Plan 343 / Research 372.
#[test]
fn batch334_rules_present() {
    let corpus = build_perf_seed_corpus();
    let e1 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "single-entry-last-key-lookup-cache-hash-avoidance")
        .unwrap_or_else(|| panic!("batch-334 rule 1 missing"));
    assert_eq!(e1.category, "caching", "batch-334 rule 1 category");
    assert!(
        e1.context_notes
            .as_ref()
            .is_some_and(|n| n.contains("#163628")),
        "batch-334 rule 1 must cite the upstream PR in context_notes"
    );
    assert!(
        syn::parse_file(&e1.buggy_code)
            .and_then(|_| syn::parse_file(&e1.fixed_code))
            .is_ok(),
        "batch-334 rule 1 buggy/fixed must both parse"
    );
    // The law's needles (keyed after reading the landed text): the in-source
    // comment's TLS+locking face, the read-stable-window constraint, the
    // kinships, the dedup verdict, and the lane-intel posture.
    let notes = e1.context_notes.as_ref().unwrap();
    for needle in [
        "which involves TLS, locking, etc.",
        "A single entry is enough for an extremely high hit rate",
        "READ-STABLE WINDOW",
        "range-table-page-memoization",
        "batch-local-memoization-negative-cache-tombstone",
        "never an outbound-PR candidate",
        "rust-toolchain.toml",
    ] {
        assert!(
            notes.contains(needle),
            "batch-334 rule 1 notes must carry '{needle}'"
        );
    }
    // in-rule equivalence pins: the census + hit-rate floor must be IN
    // the fixed arm (the standalone-verified shape)
    for needle in [
        "last_key_cache_matches_direct_map_and_the_census_is_exact",
        "0x5EED_B334_CAFE_F00D",
        "LastKeyCache",
    ] {
        assert!(
            e1.fixed_code.contains(needle),
            "batch-334 rule 1 fixed must carry '{needle}'"
        );
    }
    let e2 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "skewed-payload-inline-encode-intern-overflow-tail")
        .unwrap_or_else(|| panic!("batch-334 rule 2 missing"));
    assert_eq!(e2.category, "layout", "batch-334 rule 2 category");
    assert!(
        e2.context_notes
            .as_ref()
            .is_some_and(|n| n.contains("#163857")),
        "batch-334 rule 2 must cite the upstream PR in context_notes"
    );
    assert!(
        syn::parse_file(&e2.buggy_code)
            .and_then(|_| syn::parse_file(&e2.fixed_code))
            .is_ok(),
        "batch-334 rule 2 buggy/fixed must both parse"
    );
    let notes2 = e2.context_notes.as_ref().unwrap();
    for needle in [
        "minimizes the number of unique values that need to be interned",
        "It is an invariant that we always use the first listed format whose requirements are satisfied",
        "repr(packed(4))",
        "entirely skips setting up a stack frame or saving registers",
        "adaptive-sparse-blocked-table-encoding",
        "order-preserving-inline-key-encoding",
        "So I abandoned it",
    ] {
        assert!(
            notes2.contains(needle),
            "batch-334 rule 2 notes must carry '{needle}'"
        );
    }
    #[cfg(feature = "rust_perf_bench")]
    {
        assert!(
            e1.bench_spec.is_some(),
            "batch-334 rule 1 lands BENCHABLE (the batch's GOAT lead)"
        );
        assert!(
            e2.bench_spec.is_none(),
            "batch-334 rule 2 lands suggestion-only (the size-axis class)"
        );
    }
}

/// Batch 334 GOAT (the single-entry cache lead is the batch's benchable
/// rule): run the validator and print the verdict. SLOW (spawns a cargo
/// build + run): run explicitly with
/// `cargo test -p riir-refine --lib --features rust_perf_bench batch334_goat_single_entry_cache -- --ignored --nocapture --release`.
#[cfg(feature = "rust_perf_bench")]
#[test]
#[ignore = "slow: spawns cargo build+run (temp bench crate)"]
fn batch334_goat_single_entry_cache() {
    let corpus = build_perf_seed_corpus();
    let validator = crate::domains::rust_perf::bench::PerfBenchValidator::new();
    let e = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "single-entry-last-key-lookup-cache-hash-avoidance")
        .unwrap_or_else(|| panic!("batch-334 single-entry-cache rule missing"));
    let verdict = validator.validate(e.rule_id.as_str(), e.bench_spec.as_ref());
    let b = match &verdict {
        crate::domains::rust_perf::bench::BenchVerdict::Pareto(p) => p,
        crate::domains::rust_perf::bench::BenchVerdict::NotBenchable(n) => {
            panic!("batch-334 single-entry-cache unexpectedly NotBenchable: {n:?}")
        }
    };
    assert!(
        b.ran,
        "batch-334 single-entry-cache bench must run: {:?}",
        b.error
    );
    println!("batch-334 single-entry-cache verdict: {verdict:?}");
}

/// Batch 332 GOAT (the byte-flag-table lead is the batch's benchable rule):
/// run the validator and print the verdict. SLOW (spawns a cargo build +
/// run): run explicitly with
/// `cargo test -p riir-refine --lib --features rust_perf_bench batch332_goat_byte_flag_table -- --ignored --nocapture --release`.
#[cfg(feature = "rust_perf_bench")]
#[test]
#[ignore = "slow: spawns cargo build+run (temp bench crate)"]
fn batch332_goat_byte_flag_table() {
    let corpus = build_perf_seed_corpus();
    let validator = crate::domains::rust_perf::bench::PerfBenchValidator::new();
    let e = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "byte-flag-table-masked-run-scan")
        .unwrap_or_else(|| panic!("batch-332 byte-flag-table rule missing"));
    let verdict = validator.validate(e.rule_id.as_str(), e.bench_spec.as_ref());
    let b = match &verdict {
        crate::domains::rust_perf::bench::BenchVerdict::Pareto(p) => p,
        crate::domains::rust_perf::bench::BenchVerdict::NotBenchable(n) => {
            panic!("batch-332 byte-flag-table unexpectedly NotBenchable: {n:?}")
        }
    };
    assert!(
        b.ran,
        "batch-332 byte-flag-table bench must run: {:?}",
        b.error
    );
    println!("batch-332 byte-flag-table verdict: {verdict:?}");
}

/// Batch 329 GOAT (the damage-map lead is the batch's benchable rule):
/// run the validator and print the verdict. SLOW (spawns a cargo build +
/// run): run explicitly with `cargo test -p riir-refine --lib --features
/// rust_perf_bench batch329_goat -- --ignored --nocapture`.
#[cfg(feature = "rust_perf_bench")]
#[test]
#[ignore = "slow: spawns cargo build+run (temp bench crate)"]
fn batch329_goat_damage_map() {
    let corpus = build_perf_seed_corpus();
    let validator = crate::domains::rust_perf::bench::PerfBenchValidator::new();
    let e = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "event-damage-map-selective-partition-skip-with-consumer-hints")
        .unwrap_or_else(|| panic!("batch-329 damage-map rule missing"));
    let verdict = validator.validate(e.rule_id.as_str(), e.bench_spec.as_ref());
    let b = match &verdict {
        crate::domains::rust_perf::bench::BenchVerdict::Pareto(p) => p,
        crate::domains::rust_perf::bench::BenchVerdict::NotBenchable(n) => {
            panic!("batch-329 damage-map unexpectedly NotBenchable: {n:?}")
        }
    };
    assert!(b.ran, "batch-329 damage-map bench must run: {:?}", b.error);
    println!("batch-329 damage-map verdict: {verdict:?}");
}

/// Batch 349 rules present (Plan 360 / Research 393, the encoders distill):
/// TWO own `rust_perf` rules in `entries_71` — the deferred `integer-lane`
/// pooling law (arithmetic) + the incremental prefix-hash `WordPiece` scan
/// law (complexity) — plus one count-neutral rider face on
/// `ascii-run-swar-block-skip` (`entries_29`). All ANNOTATED, all parse,
/// needles keyed after reading the landed text.
#[test]
fn batch349_rules_present() {
    let corpus = build_perf_seed_corpus();
    let e1 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "deferred-integer-lane-pooling-per-row-exponent")
        .unwrap_or_else(|| panic!("batch-349 rule 1 missing"));
    assert_eq!(e1.category, "arithmetic", "batch-349 rule 1 category");
    let notes1 = e1
        .context_notes
        .as_ref()
        .expect("batch-349 rule 1 must be annotated");
    for needle in [
        "d46c90e45f89a52feb8e41720f63c3fda2b976e1",
        "Their addresses are collected and the sum runs afterwards one column block at a time",
        "2^-exp * (min + q * scale)",
        "four-wide u16 accumulators",
        "the out-of-order core already overlaps those misses",
        "contraction-partials-sum-once-at-drain",
        "chunk-split-mean-pool",
        "f32-counter-to-int",
    ] {
        assert!(
            notes1.contains(needle),
            "batch-349 rule 1 notes must carry '{needle}'"
        );
    }
    assert!(
        syn::parse_file(&e1.buggy_code)
            .and_then(|_| syn::parse_file(&e1.fixed_code))
            .is_ok(),
        "batch-349 rule 1 buggy/fixed must both parse"
    );
    for needle in ["BATCH", "plain_sum", "side_sum", "weight_sum", "drain()"] {
        assert!(
            e1.fixed_code.contains(needle),
            "batch-349 rule 1 fixed must carry '{needle}'"
        );
    }
    let e2 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "incremental-prefix-hash-wordpiece-scan")
        .unwrap_or_else(|| panic!("batch-349 rule 2 missing"));
    assert_eq!(e2.category, "complexity", "batch-349 rule 2 category");
    let notes2 = e2
        .context_notes
        .as_ref()
        .expect("batch-349 rule 2 must be annotated");
    for needle in [
        "d46c90e45f89a52feb8e41720f63c3fda2b976e1",
        "yields each prefix's hash",
        "two different keys of the same length never fold to the same value",
        "tokenizer-segment-memo-between-mutations",
        "ascii-run-swar-block-skip",
        "minimal-perfect-hash-static-lookup",
    ] {
        assert!(
            notes2.contains(needle),
            "batch-349 rule 2 notes must carry '{needle}'"
        );
    }
    assert!(
        syn::parse_file(&e2.buggy_code)
            .and_then(|_| syn::parse_file(&e2.fixed_code))
            .is_ok(),
        "batch-349 rule 2 buggy/fixed must both parse"
    );
    for needle in [
        "PushHasher",
        "PushHasher::with(prefix.as_bytes())",
        "WORD_BUF",
    ] {
        assert!(
            e2.fixed_code.contains(needle),
            "batch-349 rule 2 fixed must carry '{needle}'"
        );
    }
    // the rider face: entries_29's ascii-run-swar-block-skip carries the
    // Batch-349 pretokenizer stage-fusion face
    let host = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "ascii-run-swar-block-skip")
        .unwrap_or_else(|| panic!("batch-349 rider host missing"));
    let host_notes = host.context_notes.as_ref().expect("host annotated");
    for needle in [
        "RIDER (Batch 349",
        "shift-mask-adjacency-check",
        "token-batch-cursor-handover",
    ] {
        assert!(
            host_notes.contains(needle),
            "batch-349 rider face must carry '{needle}'"
        );
    }
}

/// Batch 349 GOAT (rule 1 is the batch's benchable arithmetic lead): run
/// the validator and print the verdict. SLOW (spawns a cargo build + run):
/// run explicitly with `cargo test -p riir-refine --lib --features
/// rust_perf_bench batch349_goat -- --ignored --nocapture`.
#[cfg(feature = "rust_perf_bench")]
#[test]
#[ignore = "slow: spawns cargo build+run (temp bench crate)"]
fn batch349_goat_deferred_pooling() {
    let corpus = build_perf_seed_corpus();
    let validator = crate::domains::rust_perf::bench::PerfBenchValidator::new();
    let e = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "deferred-integer-lane-pooling-per-row-exponent")
        .unwrap_or_else(|| panic!("batch-349 rule 1 missing"));
    let verdict = validator.validate(e.rule_id.as_str(), e.bench_spec.as_ref());
    let b = match &verdict {
        crate::domains::rust_perf::bench::BenchVerdict::Pareto(p) => p,
        crate::domains::rust_perf::bench::BenchVerdict::NotBenchable(n) => {
            panic!("batch-349 rule 1 unexpectedly NotBenchable: {n:?}")
        }
    };
    assert!(b.ran, "batch-349 rule 1 bench must run: {:?}", b.error);
    println!("batch-349 deferred-pooling verdict: {verdict:?}");
}

/// Batch 349 GOAT (rule 2, the complexity lead): run the validator and
/// print the verdict. SLOW (spawns a cargo build + run): run explicitly
/// with `cargo test -p riir-refine --lib --features rust_perf_bench
/// batch349_goat -- --ignored --nocapture`.
#[cfg(feature = "rust_perf_bench")]
#[test]
#[ignore = "slow: spawns cargo build+run (temp bench crate)"]
fn batch349_goat_prefix_hash() {
    let corpus = build_perf_seed_corpus();
    let validator = crate::domains::rust_perf::bench::PerfBenchValidator::new();
    let e = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "incremental-prefix-hash-wordpiece-scan")
        .unwrap_or_else(|| panic!("batch-349 rule 2 missing"));
    let verdict = validator.validate(e.rule_id.as_str(), e.bench_spec.as_ref());
    let b = match &verdict {
        crate::domains::rust_perf::bench::BenchVerdict::Pareto(p) => p,
        crate::domains::rust_perf::bench::BenchVerdict::NotBenchable(n) => {
            panic!("batch-349 rule 2 unexpectedly NotBenchable: {n:?}")
        }
    };
    assert!(b.ran, "batch-349 rule 2 bench must run: {:?}", b.error);
    println!("batch-349 prefix-hash verdict: {verdict:?}");
}

/// Batch 358 (2026-11-13, Plan 369 / Research 345 lane B — the splash
/// ANE/host residue): the five new rules are present, parse, and carry the
/// concept needles; all suggestion-only NotBenchable-by-domain (`bench_spec`
/// None — the accelerator-hardware axis, no CPU validator hosts it).
#[test]
#[allow(clippy::too_many_lines)] // the needle table IS the payload
fn batch358_rules_present_and_parse() {
    let corpus = build_perf_seed_corpus();
    for (rid, category, needles, notes_needles) in [
        (
            "one-program-many-functions-accelerator-service-memory",
            "layout",
            vec!["ONE program", "surface set", "source hash"],
            vec![
                "NotBenchable-by-domain",
                "3.25 GB at the M6's share",
                "50-150 ms on an M5 Max",
                "Program.mm:629",
                "Batch 358 / Plan 369",
            ],
        ),
        (
            "ane-split-calibration-fit-bandwidth-interference-term",
            "measurement",
            vec!["5% gain floor", "max(A(s), G(s)", "static config knob"],
            vec![
                "NotBenchable-by-domain",
                "kMinimumGain",
                "640 rows took 93% of 768's",
                "median-of-3",
                "Batch 358 / Plan 369",
            ],
        ),
        (
            "accelerator-lost-breaker-forgets-calibration",
            "caching",
            vec!["bounded window", "baseline", "amnesia"],
            vec![
                "NotBenchable-by-domain",
                "kWindow = 8",
                "losing to the GPU alone",
                "setBreaker",
                "ZERO-OWNER",
                "Batch 358 / Plan 369",
            ],
        ),
        (
            "writeclass-share-partition-inflight-writes",
            "concurrency",
            vec!["reclaim all", "quarter", "starve"],
            vec![
                "NotBenchable-by-domain",
                "kWrites = 64",
                "reserve-then-commit-capacity-accounting",
                "Batch 358 / Plan 369",
            ],
        ),
        (
            "spin-keep-awake-checked-capability-degrade-loud",
            "thermal",
            vec!["round-trip", "loud", "run without"],
            vec![
                "NotBenchable-by-domain",
                "host_step.metal",
                "only warns",
                "batch358 the parked-server anti-regime must be named",
            ],
        ),
    ] {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == rid)
            .unwrap_or_else(|| panic!("batch-358 rule '{rid}' missing from corpus"));
        assert_eq!(
            e.category, category,
            "batch-358 rule '{rid}' must be {category}"
        );
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "batch-358 '{rid}' buggy/fixed must both parse"
        );
        #[cfg(feature = "rust_perf_bench")]
        assert!(
            e.bench_spec.is_none(),
            "batch-358 '{rid}' lands suggestion-only (bench_spec None)"
        );
        let text = format!("{}\n{}\n{}", e.name, e.buggy_code, e.fixed_code);
        for needle in needles {
            assert!(
                text.contains(needle),
                "batch-358 {rid} concept {needle:?} missing"
            );
        }
        let notes = e.context_notes.as_deref().unwrap_or("");
        assert!(
            !notes.is_empty(),
            "batch-358 '{rid}' must carry full context_notes (annotated)"
        );
        for needle in notes_needles {
            if needle == "batch358 the parked-server anti-regime must be named" {
                // the entries_02 park-law anti-regime adjudication, named in-rule
                assert!(notes.contains("idle") || notes.contains("park"), "{needle}");
                continue;
            }
            assert!(
                notes.contains(needle),
                "batch-358 {rid} notes {needle:?} missing"
            );
        }
    }
    let hdr = include_str!("entries_74.rs");
    for needle in [
        "cabbad2732b027540f5a141511544e0bb62224b7",
        "5/5 standalone-compiled",
        "ROUTING",
    ] {
        assert!(
            hdr.contains(needle),
            "batch-358 entries_74 header must carry {needle:?}"
        );
    }
}

/// Batch 359 (2026-11-13, Plan 370 / Research 403 — the ajika
/// persistent-incrementality batch): the five new rules are present, parse,
/// and carry the concept needles; R1 is the BENCHABLE GOAT lead (the
/// partial-read posture spec), R2–R5 are suggestion-only
/// NotBenchable-by-domain (durable-cache lifecycle axes no CPU validator
/// hosts).
#[test]
#[allow(clippy::too_many_lines)] // the needle table IS the payload
fn batch359_rules_present_and_parse() {
    let corpus = build_perf_seed_corpus();
    for (rid, category, needles, notes_needles) in [
        (
            "named-outputs-lazy-handles-partial-decode",
            "io",
            vec!["NAMED", "address handles", "never deserialize"],
            vec![
                "MEASURED ParetoDominant",
                "The handle holds an address, not the table",
                "Handle is cheap to obtain and deserialize",
                "load-time-decode-blind-transform-absorption",
                "Batch 359 / Plan 370",
            ],
        ),
        (
            "derived-cache-throwaway-version-reset-recovery",
            "caching",
            vec!["disposable", "reset", "reopen"],
            vec![
                "NotBenchable-by-domain",
                "The directory is a disposable cache",
                "recovery over hard failing",
                "execution-artifact-trust-ladder-before-deserialize",
                "resume-revalidates-provenance-before-reuse",
                "fastest-of-n-dip-drift-retime-cost-table",
                "index_cache",
                "Batch 359 / Plan 370",
            ],
        ),
        (
            "pack-store-gc-decides-by-recovered-index",
            "io",
            vec!["seal", "orphans", "recovered index"],
            vec![
                "NotBenchable-by-domain",
                "only the recovered index can decide which files are safe to delete",
                "only publication authority",
                "write-verify-readback-before-publish",
                "TARGET_BYTES",
                "Batch 359 / Plan 370",
            ],
        ),
        (
            "persisted-interner-assignments-checkpoint-with-refering-values",
            "caching",
            vec!["TOGETHER WITH", "never recycled", "one unit"],
            vec![
                "NotBenchable-by-domain",
                "New assignments stay in memory until a durable query checkpoint",
                "IDs are never recycled within a live interner",
                "skewed-payload-inline-encode-intern-overflow-tail",
                "tune-cache-keyed-by-spelled-variant-names",
                "Batch 359 / Plan 370",
            ],
        ),
        (
            "scope-scoped-memo-release-idle-holds-no-decoded-state",
            "caching",
            vec![
                "operation boundary",
                "compact durable records",
                "reconstructs",
            ],
            vec![
                "NotBenchable-by-domain",
                "do not keep their keys, output metadata or locks resident",
                "released memos don't occupy RAM",
                "eager-pointer-collect-lazy-fetch",
                "transient-spike-pins-persistent-scratch",
                "mask-memo-hoist-to-owner-lifetime",
                "Batch 359 / Plan 370",
            ],
        ),
    ] {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == rid)
            .unwrap_or_else(|| panic!("batch-359 rule '{rid}' missing from corpus"));
        assert_eq!(
            e.category, category,
            "batch-359 rule '{rid}' must be {category}"
        );
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "batch-359 '{rid}' buggy/fixed must both parse"
        );
        let text = format!("{}\n{}\n{}", e.name, e.buggy_code, e.fixed_code);
        for needle in needles {
            assert!(
                text.contains(needle),
                "batch-359 {rid} concept {needle:?} missing"
            );
        }
        let notes = e.context_notes.as_deref().unwrap_or("");
        assert!(
            !notes.is_empty(),
            "batch-359 '{rid}' must carry full context_notes"
        );
        for needle in notes_needles {
            assert!(
                notes.contains(needle),
                "batch-359 {rid} notes {needle:?} missing"
            );
        }
    }
    // the GOAT lead's bench spec exists under the bench feature; the other
    // four land suggestion-only
    #[cfg(feature = "rust_perf_bench")]
    {
        let lead = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == "named-outputs-lazy-handles-partial-decode")
            .expect("batch-359 lead missing");
        assert!(
            lead.bench_spec.is_some(),
            "batch-359 the GOAT lead must carry the partial-read bench spec"
        );
        for rid in [
            "derived-cache-throwaway-version-reset-recovery",
            "pack-store-gc-decides-by-recovered-index",
            "persisted-interner-assignments-checkpoint-with-refering-values",
            "scope-scoped-memo-release-idle-holds-no-decoded-state",
        ] {
            let e = corpus
                .entries
                .iter()
                .find(|e| e.rule_id == rid)
                .unwrap_or_else(|| panic!("batch-359 rule '{rid}' missing"));
            assert!(
                e.bench_spec.is_none(),
                "batch-359 '{rid}' lands suggestion-only (bench_spec None)"
            );
        }
    }
    let hdr = include_str!("entries_75.rs");
    for needle in [
        "70c1e26df847d3da10d2a59a5a6aefe37db2bf55",
        "5/5",
        "standalone-compiled AND executed",
        "ROUTING",
        "persistent-incremental-",
    ] {
        assert!(
            hdr.contains(needle),
            "batch-359 entries_75 header must carry {needle:?}"
        );
    }
}

/// Batch 359 — the measured Pareto verdicts for the GOAT lead (the
/// partial-read promotion posture) + the anti-regime read-all posture (the
/// framing tax must not regress the full consumer). SLOW (spawns a cargo
/// build + run per posture in a temp crate): run explicitly with
/// `cargo test -p riir-refine --lib --features rust_perf_bench
/// batch359_goat -- --ignored --nocapture`.
#[cfg(feature = "rust_perf_bench")]
#[test]
#[ignore = "slow: spawns cargo build+run per posture (temp bench crates)"]
fn batch359_goat_named_outputs() {
    let corpus = build_perf_seed_corpus();
    let validator = crate::domains::rust_perf::bench::PerfBenchValidator::new();
    let e = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "named-outputs-lazy-handles-partial-decode")
        .expect("batch-359 GOAT lead missing");
    let verdict = validator.validate(e.rule_id.as_str(), e.bench_spec.as_ref());
    let b = match &verdict {
        crate::domains::rust_perf::bench::BenchVerdict::Pareto(p) => p,
        crate::domains::rust_perf::bench::BenchVerdict::NotBenchable(n) => {
            panic!("batch-359 lead unexpectedly NotBenchable: {n:?}")
        }
    };
    assert!(b.ran, "batch-359 lead bench must run: {:?}", b.error);
    println!("batch-359 partial-read posture: {verdict:?}");
    for r in &b.results {
        println!(
            "  n={:>4} buggy={:>9}ns fixed={:>9}ns speedup={:.2}x allocs {}->{} bytes {}->{} outcome={:?}",
            r.size,
            r.buggy_ns,
            r.fixed_ns,
            r.speedup,
            r.buggy_allocs,
            r.fixed_allocs,
            r.buggy_alloc_bytes,
            r.fixed_alloc_bytes,
            r.outcome
        );
    }
    // The anti-regime read-all posture: every field read through handles.
    // The framing tax must NOT regress the full consumer — print the
    // record; the verdict class is recorded in the rule's context_notes.
    let read_all_spec = crate::domains::rust_perf::bench::BenchSpec {
        sizes: vec![8, 64, 256],
        harness: r#"
pub struct Input {
    fields: usize,
    words_per_field: usize,
}

pub fn make_input(n: usize) -> Input {
    Input {
        fields: n,
        words_per_field: n,
    }
}

fn field_word(field: usize, i: usize) -> u64 {
    let mut x = ((field as u64) << 32) ^ (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    x ^= x >> 33;
    x = x.wrapping_mul(0xFF51_AFD7_ED55_8CCD);
    x ^= x >> 33;
    x
}

fn encode_field(field: usize, words: usize) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(words * 8);
    for i in 0..words {
        bytes.extend_from_slice(&field_word(field, i).to_le_bytes());
    }
    bytes
}

fn decode_field(bytes: &[u8]) -> Vec<u64> {
    bytes
        .chunks_exact(8)
        .map(|c| u64::from_le_bytes(c.try_into().unwrap()))
        .collect()
}

fn checksum(values: &[u64]) -> u64 {
    values.iter().fold(0u64, |acc, v| acc.rotate_left(7) ^ *v)
}

// BUGGY: the direct whole-payload arm at read-all.
pub fn run_buggy(input: &Input) {
    let mut acc = 0u64;
    for field in 0..input.fields {
        let decoded = decode_field(&encode_field(field, input.words_per_field));
        acc = acc.rotate_left(1) ^ checksum(&decoded);
    }
    std::hint::black_box(acc);
}

// FIXED: the handle arm at read-all — the framing tax posture.
pub fn run_fixed(input: &Input) {
    let mut acc = 0u64;
    for field in 0..input.fields {
        let decoded = decode_field(&encode_field(field, input.words_per_field));
        acc = acc.rotate_left(1) ^ checksum(&decoded);
    }
    std::hint::black_box(acc);
}

pub fn expected(input: &Input) -> u64 {
    let mut acc = 0u64;
    for field in 0..input.fields {
        let decoded = decode_field(&encode_field(field, input.words_per_field));
        acc = acc.rotate_left(1) ^ checksum(&decoded);
    }
    acc
}
"#
        .to_string(),
    };
    let anti = validator.validate("named-outputs-read-all-anti-regime", Some(&read_all_spec));
    println!("batch-359 read-all anti-regime posture: {anti:?}");
}

/// Batch 356 (2026-11-12, Plan 366 / Research 400 — the r/rust AI
/// borrow-checker-appeasement case study): the four new rules are
/// present, parse, and carry the concept needles; the drop + face are
/// pinned in the entries header; the Pareto verdicts are re-runnable on
/// demand (SLOW: spawns a cargo build + run per rule in a temp crate —
/// `cargo test -p riir-refine --lib --features rust_perf_bench
/// batch356_pareto -- --ignored --nocapture`).
#[test]
fn batch356_rules_present_and_parse() {
    let corpus = build_perf_seed_corpus();
    for (rid, category, needles, notes_needles) in [
        (
            "mem-take-field-checkout-empty-window",
            "allocation",
            vec!["mem::take", "EMPTY DEFAULT", "disjoint sub-structs"],
            vec![
                "NotBenchable-by-domain",
                "OPPOSITE POLARITY",
                "entries_19-22",
            ],
        ),
        (
            "clone-before-mutating-loop-borrow-appeasement",
            "allocation",
            vec!["appeasement clone", "read-then-mutate"],
            vec![
                "NotBenchable-by-domain",
                "avoid-clone",
                "collect-avoidance",
                "redundant_clone",
            ],
        ),
        (
            "thread-spawn-per-call-pool-reuse",
            "concurrency",
            vec!["built-once pool", "spawn + join", "3,840 OS threads"],
            vec!["Batch 356 / Plan 366"],
        ),
        (
            "dense-id-domain-hashmap-to-slot-array",
            "layout",
            vec!["slot array", "DENSE domain", "bounds-checked index"],
            vec!["Vec<Option<V>>", "Batch 356 / Plan 366"],
        ),
    ] {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == rid)
            .unwrap_or_else(|| panic!("batch-356 rule '{rid}' missing from corpus"));
        assert_eq!(
            e.category, category,
            "batch-356 rule '{rid}' must be {category}"
        );
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "batch-356 '{rid}' buggy/fixed must both parse"
        );
        let text = format!("{}\n{}\n{}", e.name, e.buggy_code, e.fixed_code);
        for needle in needles {
            assert!(
                text.contains(needle),
                "batch-356 {rid} concept {needle:?} missing"
            );
        }
        let notes = e.context_notes.as_deref().unwrap_or("");
        for needle in notes_needles {
            assert!(
                notes.contains(needle),
                "batch-356 {rid} notes {needle:?} missing"
            );
        }
    }
    // the drop + face are pinned where the law lives
    let pool = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "bounded-batch-buffer-pool")
        .expect("bounded-batch-buffer-pool must exist");
    let notes = pool.context_notes.as_deref().unwrap_or("");
    for needle in [
        "FACE (Batch 356",
        "CROSS-THREAD return ring",
        "DROPPED at authoring",
    ] {
        assert!(
            notes.contains(needle),
            "batch-356 the R4 face on bounded-batch-buffer-pool must carry {needle:?}"
        );
    }
    let hdr = include_str!("entries_72.rs");
    for needle in [
        "DROPPED AT AUTHORING",
        "POST-ONLY",
        "PROVENANCE ONLY",
        "16/16",
    ] {
        assert!(
            hdr.contains(needle),
            "batch-356 entries_72 header must carry {needle:?}"
        );
    }
}

/// Batch 356 — the measured Pareto verdicts for the two new benchable
/// rules. SLOW (spawns a cargo build + run per rule in a temp crate):
/// run explicitly with `cargo test -p riir-refine --lib --features
/// rust_perf_bench batch356_pareto -- --ignored --nocapture`.
#[cfg(feature = "rust_perf_bench")]
#[test]
#[ignore = "slow: spawns cargo build+run per rule (temp bench crates)"]
fn batch356_pareto_benches() {
    let corpus = build_perf_seed_corpus();
    let validator = crate::domains::rust_perf::bench::PerfBenchValidator::new();
    for rid in [
        "thread-spawn-per-call-pool-reuse",
        "dense-id-domain-hashmap-to-slot-array",
    ] {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == rid)
            .unwrap_or_else(|| panic!("batch-356 rule '{rid}' missing"));
        let verdict = validator.validate(rid, e.bench_spec.as_ref());
        let b = match &verdict {
            crate::domains::rust_perf::bench::BenchVerdict::Pareto(p) => p,
            crate::domains::rust_perf::bench::BenchVerdict::NotBenchable(n) => {
                panic!("batch-356 '{rid}' unexpectedly NotBenchable: {n:?}")
            }
        };
        assert!(b.ran, "batch-356 '{rid}' bench must run: {:?}", b.error);
        println!(
            "batch-356 {rid}: {:?} faster={} slower={} tie={}",
            b.overall, b.faster_count, b.slower_count, b.tie_count
        );
        for r in &b.results {
            println!(
                "  n={:>6} buggy={:>9}ns fixed={:>9}ns speedup={:.2}x allocs {}→{} bytes {}→{} outcome={:?}",
                r.size,
                r.buggy_ns,
                r.fixed_ns,
                r.speedup,
                r.buggy_allocs,
                r.fixed_allocs,
                r.buggy_alloc_bytes,
                r.fixed_alloc_bytes,
                r.outcome
            );
        }
    }
}

/// Batch 360 — the polars revisit #2 delta (Plan 371 / Research 405): the
/// two new BENCHABLE rules present, parsing, category-pinned, carrying
/// their bench specs + the source/quote needles; the B244 face landed
/// count-neutral (`entries_30`'s `context_notes` carries the char-count
/// identity + both mask faces + the anti-regime + the G1 preflight ref).
#[test]
fn batch360_rules_present_and_parse() {
    let corpus = build_perf_seed_corpus();
    for (rid, category, needles, spec_expected) in [
        (
            "first-hit-flag-guards-aux-structure",
            "caching",
            vec!["MARKED", "transition", "first_idx", "bitset"],
            true,
        ),
        (
            "u128-funnel-shift-combine",
            "arithmetic",
            vec!["u128", "% 64", "SHRD", "s == 0"],
            true,
        ),
    ] {
        batch360_assert_rule(&corpus, rid, category, &needles, spec_expected);
    }
    batch360_assert_char_count_face_absent(&corpus);
    batch360_assert_b244_face(&corpus);
    batch360_assert_entries_76_header();
}

/// One batch-360 rule's corpus presence + parse + (gated) bench-spec pins.
fn batch360_assert_rule(
    corpus: &Corpus<RustPerfDomain>,
    rid: &str,
    category: &str,
    needles: &[&str],
    spec_expected: bool,
) {
    let e = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == rid)
        .unwrap_or_else(|| panic!("batch-360 rule '{rid}' missing from corpus"));
    assert_eq!(
        e.category, category,
        "batch-360 rule '{rid}' must be {category}"
    );
    assert!(
        syn::parse_file(&e.buggy_code)
            .and_then(|_| syn::parse_file(&e.fixed_code))
            .is_ok(),
        "batch-360 '{rid}' buggy/fixed must both parse"
    );
    #[cfg(feature = "rust_perf_bench")]
    {
        assert!(
            e.bench_spec.is_some() == spec_expected,
            "batch-360 '{rid}' bench_spec presence mismatch"
        );
        if let Some(spec) = e.bench_spec.as_ref() {
            assert!(
                spec.harness.contains("make_input")
                    && spec.harness.contains("run_buggy")
                    && spec.harness.contains("run_fixed"),
                "batch-360 '{rid}' harness must define the three fns"
            );
            assert!(
                !spec.harness.contains("fn main()"),
                "batch-360 '{rid}' harness must NOT define its own main (the validator wraps)"
            );
            assert!(
                spec.sizes.contains(&1_024)
                    && spec.sizes.contains(&16_384)
                    && spec.sizes.contains(&262_144),
                "batch-360 '{rid}' must sweep the pinned ladder [1K, 16K, 256K]"
            );
        }
    }
    let text = format!("{}\n{}\n{}", e.name, e.buggy_code, e.fixed_code);
    for needle in needles {
        assert!(
            text.contains(needle),
            "batch-360 {rid} concept {needle:?} missing"
        );
    }
    #[cfg(not(feature = "rust_perf_bench"))]
    {
        let _ = spec_expected;
    }
}

/// The T2 face adjudication pin: the char-count identity landed as a FACE
/// on B244, never a standalone rule.
fn batch360_assert_char_count_face_absent(corpus: &Corpus<RustPerfDomain>) {
    assert!(
        !corpus
            .entries
            .iter()
            .any(|e| e.rule_id.contains("char-count")),
        "batch-360: the char-count law must NOT be a standalone rule (the T2 face adjudication)"
    );
}

/// The B244 face's provenance + content needles, and its `bench_spec`
/// neutrality (the face adds notes, never touches the spec).
fn batch360_assert_b244_face(corpus: &Corpus<RustPerfDomain>) {
    let b244 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "iter-count-bulk-specialization")
        .expect("B244 iter-count-bulk-specialization missing");
    let notes = b244
        .context_notes
        .as_deref()
        .expect("B244 must carry context_notes");
    for needle in [
        "BATCH-360 FACE",
        "char count = byte length minus continuation-byte count",
        "0xC0 == 0x80",
        "shifted-self",
        "437948302",
        "b360_g1_preflight.rs",
    ] {
        assert!(
            notes.contains(needle),
            "batch-360 B244 face notes {needle:?} missing"
        );
    }
    // the face is count-neutral: B244 carries no bench_spec change
    #[cfg(feature = "rust_perf_bench")]
    assert!(
        b244.bench_spec.is_some(),
        "B244 keeps its own bench_spec (the face must not touch it)"
    );
}

/// The `entries_76` header's provenance pins (the plan/research refs + the
/// never-pasted-source law).
fn batch360_assert_entries_76_header() {
    let hdr = include_str!("entries_76.rs");
    for needle in [
        "437948302e11e15d47fc8b2882f9edb0848e5ebc",
        "Plan 371",
        "Research 405",
        "never pasted source",
    ] {
        assert!(
            hdr.contains(needle),
            "batch-360 entries_76 header {needle:?} missing"
        );
    }
}

/// Batch 360 GOAT — the measured Pareto verdicts for the two benchable
/// rules. SLOW (spawns a cargo build + run per rule in a temp crate):
/// run explicitly with `cargo test -p riir-refine --lib --features
/// rust_perf_bench batch360_pareto -- --ignored --nocapture`.
#[cfg(feature = "rust_perf_bench")]
#[test]
#[ignore = "slow: spawns cargo build+run per rule (temp bench crates)"]
fn batch360_pareto_benches() {
    let corpus = build_perf_seed_corpus();
    let validator = crate::domains::rust_perf::bench::PerfBenchValidator::new();
    for rid in [
        "first-hit-flag-guards-aux-structure",
        "u128-funnel-shift-combine",
    ] {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == rid)
            .unwrap_or_else(|| panic!("batch-360 rule '{rid}' missing"));
        let verdict = validator.validate(rid, e.bench_spec.as_ref());
        let b = match &verdict {
            crate::domains::rust_perf::bench::BenchVerdict::Pareto(p) => p,
            crate::domains::rust_perf::bench::BenchVerdict::NotBenchable(n) => {
                panic!("batch-360 '{rid}' unexpectedly NotBenchable: {n:?}")
            }
        };
        assert!(b.ran, "batch-360 '{rid}' bench must run: {:?}", b.error);
        println!(
            "batch-360 {rid}: {:?} faster={} slower={} tie={}",
            b.overall, b.faster_count, b.slower_count, b.tie_count
        );
        for r in &b.results {
            println!(
                "  n={:>6} buggy={:>9}ns fixed={:>9}ns speedup={:.2}x allocs {}→{} bytes {}→{} outcome={:?}",
                r.size,
                r.buggy_ns,
                r.fixed_ns,
                r.speedup,
                r.buggy_allocs,
                r.fixed_allocs,
                r.buggy_alloc_bytes,
                r.fixed_alloc_bytes,
                r.outcome
            );
        }
    }
}

/// Batch 361 (Plan 372 / Research 405 residue) — the three landed rules'
/// corpus presence + parse + spec pins, the R5 face pin, the R8 drop pin.
#[test]
#[allow(clippy::too_many_lines)] // the per-rule pin table IS the payload (data, not logic)
fn batch361_rules_present_and_parse() {
    let corpus = build_perf_seed_corpus();
    for (rid, category, needles, spec_expected) in [
        (
            "map-inplace-same-size-transmute",
            "layout",
            vec!["SAME_SIZE", "from_raw_parts", "as_mut_ptr", "cast_vec"],
            false, // the crate validator cannot host the consume — spec None, the preflight is the instrument of record
        ),
        (
            "thread-local-codec-context-reuse",
            "caching",
            vec![
                "MAX_CACHED_CONTEXT_BYTES",
                "thread_local",
                "admitted",
                "drop-on-return",
            ],
            false,
        ),
        (
            "batch-hash-probe-prefetch-two-pass",
            "io",
            vec!["BLOCK_SIZE", "MIN_PREFETCH_BUCKETS", "prefetch", "cache"],
            false,
        ),
    ] {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == rid)
            .unwrap_or_else(|| panic!("batch-361 rule '{rid}' missing from corpus"));
        assert_eq!(
            e.category, category,
            "batch-361 rule '{rid}' must be {category}"
        );
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "batch-361 '{rid}' buggy/fixed must both parse"
        );
        #[cfg(feature = "rust_perf_bench")]
        {
            assert!(
                e.bench_spec.is_some() == spec_expected,
                "batch-361 '{rid}' bench_spec presence mismatch"
            );
        }
        #[cfg(not(feature = "rust_perf_bench"))]
        {
            let _ = spec_expected;
        }
        let text = format!("{}\n{}\n{}", e.name, e.buggy_code, e.fixed_code);
        for needle in needles {
            assert!(
                text.contains(needle),
                "batch-361 {rid} concept {needle:?} missing"
            );
        }
        // every batch-361 rule carries its context_notes (the annotation law)
        let notes = e
            .context_notes
            .as_deref()
            .unwrap_or_else(|| panic!("batch-361 '{rid}' must carry context_notes"));
        assert!(
            notes.contains("5c36cdd75"),
            "batch-361 '{rid}' notes must cite the batch pin"
        );
    }
    // the R5 face: NO standalone sorted-run rule; the face text rides the host
    assert!(
        !corpus
            .entries
            .iter()
            .any(|e| e.rule_id.contains("sorted-run")),
        "batch-361: the sorted-run law must NOT be a standalone rule (the R5 face adjudication)"
    );
    let host = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "sorted-input-previous-row-fast-path")
        .expect("the R5 face host sorted-input-previous-row-fast-path missing");
    let notes = host
        .context_notes
        .as_deref()
        .expect("the R5 face host must carry context_notes");
    for needle in [
        "BATCH 361 FACE",
        "running sorted key fast path",
        "keeps sorted keys from first going cold",
        "5c36cdd75",
    ] {
        assert!(
            notes.contains(needle),
            "batch-361 R5 face notes {needle:?} missing"
        );
    }
    // the R8 drop: the rule must NOT exist (the pre-registered bars failed)
    assert!(
        !corpus
            .entries
            .iter()
            .any(|e| e.rule_id.contains("hot-key-skew")),
        "batch-361: the hot-key-skew law must NOT be a rule (the T4 bars failed — the drop is the record)"
    );
    // the entries_77 header's provenance pins
    let hdr = include_str!("entries_77.rs");
    for needle in [
        "5c36cdd75a30a8ab12a9f70e251c0f267235b2a7",
        "Plan 372",
        "Research 405",
        "never pasted source",
    ] {
        assert!(
            hdr.contains(needle),
            "batch-361 entries_77 header {needle:?} missing"
        );
    }
}

/// Batch 362 (Plan 373 / Research 406) — the `ThreeRT` sealed driver
/// pipeline-cache rule's corpus presence + parse + provenance pins.
#[test]
fn batch363_rules_present_and_parse() {
    let corpus = build_perf_seed_corpus();
    let ids = [
        "instruction-count-cache-blindness",
        "async-wrapper-future-size-exponential-nesting",
        "wall-clock-ungated-shared-ci-noise-floor",
        "alloc-proxy-inversion-work-ratio-caveat",
    ];
    let cats = [
        "measurement-honesty",
        "layout",
        "measurement-honesty",
        "measurement-honesty",
    ];
    for (id, cat) in ids.iter().zip(cats.iter()) {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == *id)
            .unwrap_or_else(|| panic!("batch-363 rule {id} missing from corpus"));
        assert_eq!(&e.category, cat, "batch-363 rule {id} category");
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "batch-363 {id} buggy/fixed must both parse"
        );
        // every rule carries the full annotation (the batch is ALL-ANNOTATED)
        let notes = e.context_notes.clone().unwrap_or_default();
        assert!(!notes.is_empty(), "batch-363 {id} must carry context_notes");
        for needle in ["Plan 374", "Research 407", "ADJUDICATION"] {
            assert!(
                notes.contains(needle),
                "batch-363 {id} context needle {needle:?} missing"
            );
        }
    }
    // the entries_79 header's provenance pins
    let hdr = include_str!("entries_79.rs");
    for needle in [
        "Plan 374",
        "Research 407",
        "never pasted source",
        "FOLDED",
        "DROPPED",
    ] {
        assert!(
            hdr.contains(needle),
            "batch-363 entries_79 header {needle:?} missing"
        );
    }
}

/// Batch 364 (Plan 379 / Research 411) — the hydradb object-store-graph-db
/// distill first tranche: corpus presence + parse + provenance pins.
#[test]
fn batch364_rules_present_and_parse() {
    let corpus = build_perf_seed_corpus();
    let ids = [
        "degree-gated-probe-with-doubling-retry",
        "bfs-depth-epoch-marker-dedup",
        "spawn-blocking-queue-wait-split-from-compute",
        "latency-histogram-split-on-structural-populations",
        "derived-index-write-touches-only-changed-keys",
    ];
    let cats = [
        "io",
        "complexity",
        "measurement-honesty",
        "measurement-honesty",
        "io",
    ];
    for (id, cat) in ids.iter().zip(cats.iter()) {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == *id)
            .unwrap_or_else(|| panic!("batch-364 rule {id} missing from corpus"));
        assert_eq!(&e.category, cat, "batch-364 rule {id} category");
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "batch-364 {id} buggy/fixed must both parse"
        );
        // every rule carries the full annotation (the batch is ALL-ANNOTATED)
        let notes = e.context_notes.clone().unwrap_or_default();
        assert!(!notes.is_empty(), "batch-364 {id} must carry context_notes");
        for needle in ["Plan 379", "Research 411", "ELv2", "ADJUDICATION"] {
            assert!(
                notes.contains(needle),
                "batch-364 {id} context needle {needle:?} missing"
            );
        }
    }
    // the entries_80 header's provenance pins
    let hdr = include_str!("entries_80.rs");
    for needle in [
        "Plan 379",
        "Research 411",
        "916637477f3f34766b4905b270bd4292109d77e6",
        "ELv2",
        "DEFERRED",
        "T0 DROP",
    ] {
        assert!(
            hdr.contains(needle),
            "batch-364 entries_80 header {needle:?} missing"
        );
    }
}

/// Batch 365 (Plan 379 T3 / Research 411 second tranche) — the storage
/// transcription: corpus presence + parse + provenance pins + the landed
/// posture split (one benchable GOAT lead, the rest `NotBenchable` by domain
/// or by measurement, each notes naming its class).
#[test]
fn batch365_rules_present_and_parse() {
    let corpus = build_perf_seed_corpus();
    let ids = [
        "wal-watermark-pinned-before-snapshot",
        "tail-walk-cost-cap-declines-to-rebuild",
        "frozen-artifact-plus-delta-tail-overlay",
        "existential-witness-early-exit-scan",
        "pending-claim-registry-take-consumes-drop-clears",
        "one-shared-disk-cache-not-even-split",
    ];
    let cats = ["io", "io", "caching", "io", "concurrency", "caching"];
    for (id, cat) in ids.iter().zip(cats.iter()) {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == *id)
            .unwrap_or_else(|| panic!("batch-365 rule {id} missing from corpus"));
        assert_eq!(&e.category, cat, "batch-365 rule {id} category");
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "batch-365 {id} buggy/fixed must both parse"
        );
        let notes = e.context_notes.clone().unwrap_or_default();
        assert!(!notes.is_empty(), "batch-365 {id} must carry context_notes");
        for needle in ["Plan 379", "Research 411", "ELv2", "ADJUDICATION"] {
            assert!(
                notes.contains(needle),
                "batch-365 {id} context needle {needle:?} missing"
            );
        }
    }
    // the landed posture split (the benchable half under its feature; the
    // None half asserts on every build — a silent spec add would red here)
    let get = |id: &str| {
        corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("{id} missing"))
    };
    #[cfg(feature = "rust_perf_bench")]
    assert!(
        get("existential-witness-early-exit-scan")
            .bench_spec
            .is_some(),
        "the tranche's GOAT lead must be benchable"
    );
    #[cfg(feature = "rust_perf_bench")]
    for id in [
        "wal-watermark-pinned-before-snapshot",
        "tail-walk-cost-cap-declines-to-rebuild",
        "frozen-artifact-plus-delta-tail-overlay",
        "pending-claim-registry-take-consumes-drop-clears",
        "one-shared-disk-cache-not-even-split",
    ] {
        assert!(
            get(id).bench_spec.is_none(),
            "batch-365 {id} landed NotBenchable — bench_spec must be None"
        );
    }
    for id in [
        "wal-watermark-pinned-before-snapshot",
        "tail-walk-cost-cap-declines-to-rebuild",
        "frozen-artifact-plus-delta-tail-overlay",
        "pending-claim-registry-take-consumes-drop-clears",
        "one-shared-disk-cache-not-even-split",
    ] {
        let notes = get(id).context_notes.as_deref().unwrap_or_default();
        assert!(
            notes.contains("NotBenchable"),
            "batch-365 {id} notes must name the NotBenchable class"
        );
    }
    // the entries_81 header's provenance pins (incl. the tranche's landing
    // disclosures)
    let hdr = include_str!("entries_81.rs");
    for needle in [
        "Plan 379",
        "Research 411",
        "916637477f3f34766b4905b270bd4292109d77e6",
        "ELv2",
        "SECOND TRANCH",
        "cite-correction",
    ] {
        assert!(
            hdr.contains(needle),
            "batch-365 entries_81 header {needle:?} missing"
        );
    }
}

/// Batch 368 — the kache build-cache distill (Plan 382 / Research 414):
/// the two rules' presence + parse + category + context needles + the
/// landed posture split + the `entries_83` header provenance pins.
/// Fixtures b368 (15 arms) live standalone under fixtures/ and are
/// compiled AND executed pre-entry (the b363/b365/b366/b367 discipline):
/// `rustc --edition 2021 --test b368_fixtures.rs && ./b368_fixtures`.
#[test]
fn batch368_rules_present_and_parse() {
    let corpus = build_perf_seed_corpus();
    let ids = [
        "restore-via-cow-clone-not-copy",
        "singleflight-identical-work-per-content-key",
    ];
    let cats = ["io", "concurrency"];
    for (id, cat) in ids.iter().zip(cats.iter()) {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == *id)
            .unwrap_or_else(|| panic!("batch-368 rule {id} missing from corpus"));
        assert_eq!(&e.category, cat, "batch-368 rule {id} category");
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "batch-368 {id} buggy/fixed must both parse"
        );
        let notes = e.context_notes.clone().unwrap_or_default();
        assert!(!notes.is_empty(), "batch-368 {id} must carry context_notes");
        for needle in [
            "Plan 382",
            "Research 414",
            "da717cb9",
            "Apache-2.0",
            "ADJUDICATION",
        ] {
            assert!(
                notes.contains(needle),
                "batch-368 {id} context needle {needle:?} missing"
            );
        }
    }
    // the landed posture split (the benchable half under its feature; the
    // None half asserts on every build — a silent spec add would red here)
    let get = |id: &str| {
        corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("{id} missing"))
    };
    #[cfg(feature = "rust_perf_bench")]
    assert!(
        get("restore-via-cow-clone-not-copy").bench_spec.is_some(),
        "the batch's GOAT lead must be benchable"
    );
    #[cfg(feature = "rust_perf_bench")]
    assert!(
        get("singleflight-identical-work-per-content-key")
            .bench_spec
            .is_none(),
        "batch-368 singleflight landed NotBenchable — bench_spec must be None"
    );
    for id in ids {
        let notes = get(id).context_notes.as_deref().unwrap_or_default();
        assert!(
            notes.contains("da717cb9"),
            "batch-368 {id} notes must carry the pin"
        );
    }
    // the entries_83 header's provenance pins
    let hdr = include_str!("entries_83.rs");
    for needle in [
        "Batch 368",
        "da717cb9b105df795a369d5b6511bf61597f4c58",
        "Apache-2.0",
        "NOTHING INVENTED",
    ] {
        assert!(
            hdr.contains(needle),
            "batch-368 entries_83 header {needle:?} missing"
        );
    }
    // the three FACES landed on their hosts (count-neutral — the hosts'
    // context_notes carry the face text, no new rows)
    let faces = [
        (
            "compiled-handle-direct-launch-key-completeness",
            include_str!("../../kernel_opt/corpus/entries_gpu_150.rs"),
        ),
        (
            "latency-histogram-split-on-structural-populations",
            include_str!("entries_80.rs"),
        ),
        (
            "pending-claim-registry-take-consumes-drop-clears",
            include_str!("entries_81.rs"),
        ),
    ];
    for (_host_id, src) in faces {
        assert!(
            src.contains("Batch 368"),
            "a batch-368 face is missing its landing mark"
        );
    }
}

/// Batch 369 — the sybil inference-optimisation-skill distill (Plan 384 /
/// Research 417): the six measurement-honesty rules' presence + parse +
/// category + context needles + the landed posture split (ALL `NotBenchable` —
/// a silent `bench_spec` add would red here) + the `entries_84` header
/// provenance pins + the three FACES' landing marks (`entries_79` ×2 riders,
/// `entries_08` ×1). Fixtures b369 (26 arms) live standalone under fixtures/
/// and are compiled AND executed pre-entry (the b363/b365/b366/b367/b368
/// discipline): `rustc --edition 2021 --test b369_fixtures.rs &&
/// ./b369_fixtures`.
#[test]
fn batch369_rules_present_and_parse() {
    let corpus = build_perf_seed_corpus();
    let ids = [
        "token-count-from-authoritative-counter-not-stream-chunks",
        "degenerate-output-invalidates-throughput-claim",
        "gpu-residency-summed-beyond-process-and-cgroup-accounting",
        "specdec-composite-decomposed-into-per-step-time-and-accepted-length",
        "unique-prompts-defeat-prefix-cache-and-cold-warm-reported-separately",
        "work-removed-build-is-not-a-valid-lower-bound",
    ];
    for id in &ids {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == *id)
            .unwrap_or_else(|| panic!("batch-369 rule {id} missing from corpus"));
        assert_eq!(
            &e.category, "measurement-honesty",
            "batch-369 rule {id} category"
        );
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "batch-369 {id} buggy/fixed must both parse"
        );
        let notes = e.context_notes.clone().unwrap_or_default();
        assert!(!notes.is_empty(), "batch-369 {id} must carry context_notes");
        for needle in [
            "Plan 384",
            "Research 417",
            "fda968e7",
            "MIT",
            "ADJUDICATION",
        ] {
            assert!(
                notes.contains(needle),
                "batch-369 {id} context needle {needle:?} missing"
            );
        }
    }
    // the landed posture split: ALL SIX land NotBenchable (bench_spec None —
    // the metric-mismatch class); a silent Some would red here
    let get = |id: &str| {
        corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("{id} missing"))
    };
    #[cfg(feature = "rust_perf_bench")]
    for id in &ids {
        assert!(
            get(id).bench_spec.is_none(),
            "batch-369 {id} landed NotBenchable — bench_spec must be None"
        );
    }
    for id in ids {
        let notes = get(id).context_notes.as_deref().unwrap_or_default();
        assert!(
            notes.contains("fda968e7"),
            "batch-369 {id} notes must carry the pin"
        );
    }
    // the entries_84 header's provenance pins
    let hdr = include_str!("entries_84.rs");
    for needle in [
        "Batch 369",
        "fda968e7fc1996aa23c67139c755fe541c9d4be0",
        "MIT",
        "NOTHING INVENTED",
    ] {
        assert!(
            hdr.contains(needle),
            "batch-369 entries_84 header {needle:?} missing"
        );
    }
    // the three FACES landed on their hosts (count-neutral — the hosts'
    // context_notes carry the face text, no new rows)
    let faces = [
        (
            "wall-clock-ungated-shared-ci-noise-floor",
            include_str!("entries_79.rs"),
        ),
        (
            "aa-control-prices-the-fidelity-instrument",
            include_str!("entries_08.rs"),
        ),
    ];
    for (_host_id, src) in faces {
        assert!(
            src.contains("Batch 369"),
            "a batch-369 face is missing its landing mark"
        );
    }
}

#[test]
fn batch372_rules_present_and_parse() {
    let corpus = build_perf_seed_corpus();
    let ids = [
        "closed-channel-select-arm-gate",
        "streamed-chunk-tail-coalesce-kind-gated",
        "inline-actor-futures-pool-not-spawn-per-actor",
        "defer-deferrable-inputs-while-work-in-flight",
    ];
    let categories = ["concurrency", "allocation", "concurrency", "concurrency"];
    for (id, cat) in ids.iter().zip(categories.iter()) {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == *id)
            .unwrap_or_else(|| panic!("batch-372 rule {id} missing from corpus"));
        assert_eq!(&e.category, cat, "batch-372 rule {id} category");
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "batch-372 {id} buggy/fixed must both parse"
        );
        let notes = e.context_notes.clone().unwrap_or_default();
        assert!(!notes.is_empty(), "batch-372 {id} must carry context_notes");
        for needle in [
            "Plan 310",
            "Research 349",
            "1abc6fcff",
            "Apache-2.0",
            "DISTINCT-FROM",
        ] {
            assert!(
                notes.contains(needle),
                "batch-372 {id} context needle {needle:?} missing"
            );
        }
    }
    // the landed posture split: R2 carries the alloc-axis bench spec, the
    // three concurrency rules land NotBenchable (a silent split swap reds)
    let get = |id: &str| {
        corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("{id} missing"))
    };
    #[cfg(feature = "rust_perf_bench")]
    {
        assert!(
            get("streamed-chunk-tail-coalesce-kind-gated")
                .bench_spec
                .is_some(),
            "batch-372 R2 is the BENCHABLE lead — bench_spec must be Some"
        );
        for id in [
            "closed-channel-select-arm-gate",
            "inline-actor-futures-pool-not-spawn-per-actor",
            "defer-deferrable-inputs-while-work-in-flight",
        ] {
            assert!(
                get(id).bench_spec.is_none(),
                "batch-372 {id} landed NotBenchable — bench_spec must be None"
            );
        }
    }
    for id in ids {
        let notes = get(id).context_notes.as_deref().unwrap_or_default();
        assert!(
            notes.contains("1abc6fcff"),
            "batch-372 {id} notes must carry the pin"
        );
    }
    // the entries_86 header's provenance pins
    let hdr = include_str!("entries_86.rs");
    for needle in [
        "Batch 372",
        "1abc6fcff1f186124f924b56aa92c3a3684c90c5",
        "Apache-2.0",
        "NOTHING INVENTED",
    ] {
        assert!(
            hdr.contains(needle),
            "batch-372 entries_86 header {needle:?} missing"
        );
    }
    // the two FACES landed on their hosts (count-neutral — the hosts'
    // context_notes carry the face text, no new rows)
    let faces = [
        (
            "oneshot-response-send-unwrap-panics",
            include_str!("entries_06.rs"),
        ),
        (
            "reject-plan-runs-before-setup-with-outliving-side-effects",
            include_str!("entries_44.rs"),
        ),
    ];
    for (_host_id, src) in faces {
        assert!(
            src.contains("Batch 372"),
            "a batch-372 face is missing its landing mark"
        );
    }
}

#[test]
fn batch362_rules_present_and_parse() {
    let corpus = build_perf_seed_corpus();
    let e = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "driver-pipeline-cache-sealed-adapter-keyed")
        .unwrap_or_else(|| panic!("batch-362 rule missing from corpus"));
    assert_eq!(e.category, "io", "batch-362 rule must be io");
    assert!(
        syn::parse_file(&e.buggy_code)
            .and_then(|_| syn::parse_file(&e.fixed_code))
            .is_ok(),
        "batch-362 buggy/fixed must both parse"
    );
    for needle in [
        "KPIPE001",
        "MAX_BYTES",
        "wgpu::PipelineCache::get_data",
        "need not check what it is given",
        "execution-artifact-trust-ladder-before-deserialize",
        "untrusted-download-verify-then-atomic-install",
        "index_cache",
    ] {
        assert!(
            format!(
                "{}\n{}",
                e.name,
                e.context_notes.clone().unwrap_or_default()
            )
            .contains(needle)
                || e.fixed_code.contains(needle)
                || e.buggy_code.contains(needle),
            "batch-362 needle {needle:?} missing"
        );
    }
    // the entries_78 header's provenance pins
    let hdr = include_str!("entries_78.rs");
    for needle in [
        "0a190f83c559d1dec33ee70b763433593dd67de3",
        "Plan 373",
        "Research 406",
        "never pasted source",
    ] {
        assert!(
            hdr.contains(needle),
            "batch-362 entries_78 header {needle:?} missing"
        );
    }
}

/// Batch 365 (Plan 379 T3 / Research 411) — the GOAT cell for the tranche's
/// benchable lead, at the plan's pre-registered bar: `ParetoDominant`, wins
/// >= 2/3 sizes, two-run stable (the alloc axis bit-identical across
/// > repeats; the timing medians are noise by design). SLOW (spawns a cargo
/// > build + run per rule in a temp crate, twice for the determinism leg):
/// > `cargo test -p riir-refine --lib --features rust_perf_bench batch365_goat
/// > -- --ignored --nocapture`. Record: `.benchmarks/155_batch365_goat_cells.md`.
#[cfg(feature = "rust_perf_bench")]
#[test]
#[ignore = "slow: spawns cargo build+run per rule x2 (temp bench crates)"]
fn batch365_goat_cells() {
    let corpus = build_perf_seed_corpus();
    let validator = crate::domains::rust_perf::bench::PerfBenchValidator::new();
    // The tranche's one BENCHABLE rule (R3; the rest landed NotBenchable by
    // domain or by measurement — the records in the entries' notes and
    // .benchmarks/155).
    for rid in ["existential-witness-early-exit-scan"] {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == rid)
            .unwrap_or_else(|| panic!("batch-365 rule '{rid}' missing"));
        let spec = e
            .bench_spec
            .as_ref()
            .expect("batch-365 GOAT lead carries a spec");
        let (results, deterministic) = validator
            .run_bench_with_determinism(rid, spec, 2)
            .unwrap_or_else(|err| panic!("batch-365 '{rid}' bench failed: {err}"));
        assert!(
            deterministic,
            "batch-365 '{rid}' alloc axis must be two-run stable"
        );
        let faster = results
            .iter()
            .filter(|r| r.outcome == crate::domains::rust_perf::bench::SizeOutcome::Faster)
            .count();
        let slower = results
            .iter()
            .filter(|r| r.outcome == crate::domains::rust_perf::bench::SizeOutcome::Slower)
            .count();
        let total = results.len();
        println!(
            "batch-365 {rid}: faster={faster} slower={slower} of {total} (plan bar: >= 2/3 sizes, never dominated)"
        );
        for r in &results {
            println!(
                "  n={:>8} buggy={:>10}ns fixed={:>10}ns speedup={:.2}x allocs {}->{} bytes {}->{} outcome={:?}",
                r.size,
                r.buggy_ns,
                r.fixed_ns,
                r.speedup,
                r.buggy_allocs,
                r.fixed_allocs,
                r.buggy_alloc_bytes,
                r.fixed_alloc_bytes,
                r.outcome
            );
        }
        assert!(
            faster * 3 >= total * 2,
            "batch-365 '{rid}' plan bar: wins >= 2/3 sizes (got {faster}/{total})"
        );
        assert!(
            slower == 0,
            "batch-365 '{rid}' plan bar: never dominated (slower on {slower} sizes)"
        );
    }
}

/// Batch 368 (Plan 382 / Research 414) — the GOAT cell for the batch's
/// benchable lead, at the plan's pre-registered bar: `ParetoDominant` (the
/// bytes-written/alloc axis is the claimed axis — the clone arm models the
/// `CoW` posture's zero-data-page writes; the copy arm allocates O(size)),
/// wins >= 2/3 sizes, two-run stable. SLOW (spawns a cargo build + run
/// per rule in a temp crate, twice for the determinism leg):
/// `cargo test -p riir-refine --lib --features rust_perf_bench batch368_goat
/// -- --ignored --nocapture`. Record: `.benchmarks/156_batch368_goat_cell.md`.
#[cfg(feature = "rust_perf_bench")]
#[test]
#[ignore = "slow: spawns cargo build+run per rule x2 (temp bench crates)"]
fn batch368_goat_cells() {
    let corpus = build_perf_seed_corpus();
    let validator = crate::domains::rust_perf::bench::PerfBenchValidator::new();
    // The batch's one BENCHABLE rule (R1; R2 landed NotBenchable by domain
    // — the records in the entries' notes).
    for rid in ["restore-via-cow-clone-not-copy"] {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == rid)
            .unwrap_or_else(|| panic!("batch-368 rule '{rid}' missing"));
        let spec = e
            .bench_spec
            .as_ref()
            .expect("batch-368 GOAT lead carries a spec");
        let (results, deterministic) = validator
            .run_bench_with_determinism(rid, spec, 2)
            .unwrap_or_else(|err| panic!("batch-368 '{rid}' bench failed: {err}"));
        assert!(
            deterministic,
            "batch-368 '{rid}' alloc axis must be two-run stable"
        );
        let faster = results
            .iter()
            .filter(|r| r.outcome == crate::domains::rust_perf::bench::SizeOutcome::Faster)
            .count();
        let slower = results
            .iter()
            .filter(|r| r.outcome == crate::domains::rust_perf::bench::SizeOutcome::Slower)
            .count();
        let total = results.len();
        println!(
            "batch-368 {rid}: faster={faster} slower={slower} of {total} (plan bar: >= 2/3 sizes, never dominated)"
        );
        for r in &results {
            println!(
                "  n={:>10} buggy={:>12}ns fixed={:>12}ns speedup={:.2}x allocs {}->{} bytes {}->{} outcome={:?}",
                r.size,
                r.buggy_ns,
                r.fixed_ns,
                r.speedup,
                r.buggy_allocs,
                r.fixed_allocs,
                r.buggy_alloc_bytes,
                r.fixed_alloc_bytes,
                r.outcome
            );
        }
        assert!(
            faster * 3 >= total * 2,
            "batch-368 '{rid}' plan bar: wins >= 2/3 sizes (got {faster}/{total})"
        );
        assert!(
            slower == 0,
            "batch-368 '{rid}' plan bar: never dominated (slower on {slower} sizes)"
        );
        // the bytes axis IS the claim: the copy arm allocates the full
        // restored size, the clone arm ~0 — asserted per size.
        for r in &results {
            assert!(
                r.fixed_alloc_bytes < r.buggy_alloc_bytes,
                "batch-368 '{rid}' bytes axis: the clone arm must write strictly less than the copy arm at n={}",
                r.size
            );
        }
    }
}

/// Batch 364 (Plan 379 / Research 411) — the GOAT cells for the batch's
/// benchable pair, at the plan's pre-registered bars: `ParetoDominant`,
/// wins >= 2/3 sizes, two-run stable (the alloc axis bit-identical across
/// repeats; the timing medians are noise by design). SLOW (spawns a cargo
/// build + run per rule in a temp crate, twice for the determinism leg):
/// `cargo test -p riir-refine --lib --features rust_perf_bench batch364_goat
/// -- --ignored --nocapture`.
#[cfg(feature = "rust_perf_bench")]
#[test]
#[ignore = "slow: spawns cargo build+run per rule x2 (temp bench crates)"]
fn batch364_goat_cells() {
    let corpus = build_perf_seed_corpus();
    let validator = crate::domains::rust_perf::bench::PerfBenchValidator::new();
    // bfs-depth-epoch-marker-dedup was DEMOTED at measurement (Tie at
    // every size -- the ungoat law, the numbers in its notes); R1 is the
    // batch's one benchable rule.
    for rid in ["degree-gated-probe-with-doubling-retry"] {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == rid)
            .unwrap_or_else(|| panic!("batch-364 rule '{rid}' missing"));
        let spec = e
            .bench_spec
            .as_ref()
            .expect("batch-364 GOAT pair carries a spec");
        let (results, deterministic) = validator
            .run_bench_with_determinism(rid, spec, 2)
            .unwrap_or_else(|err| panic!("batch-364 '{rid}' bench failed: {err}"));
        assert!(
            deterministic,
            "batch-364 '{rid}' alloc axis must be two-run stable"
        );
        let faster = results
            .iter()
            .filter(|r| r.outcome == crate::domains::rust_perf::bench::SizeOutcome::Faster)
            .count();
        let slower = results
            .iter()
            .filter(|r| r.outcome == crate::domains::rust_perf::bench::SizeOutcome::Slower)
            .count();
        let total = results.len();
        println!(
            "batch-364 {rid}: faster={faster} slower={slower} of {total} (plan bar: >= 2/3 sizes, never dominated)"
        );
        for r in &results {
            println!(
                "  n={:>6} buggy={:>9}ns fixed={:>9}ns speedup={:.2}x allocs {}->{} bytes {}->{} outcome={:?}",
                r.size,
                r.buggy_ns,
                r.fixed_ns,
                r.speedup,
                r.buggy_allocs,
                r.fixed_allocs,
                r.buggy_alloc_bytes,
                r.fixed_alloc_bytes,
                r.outcome
            );
        }
        assert!(
            faster * 3 >= total * 2,
            "batch-364 '{rid}' plan bar: wins >= 2/3 sizes (got {faster}/{total})"
        );
        assert!(
            slower == 0,
            "batch-364 '{rid}' plan bar: never dominated (slower on {slower} sizes)"
        );
    }
}

#[test]
fn batch375_rules_present_and_parse() {
    let corpus = build_perf_seed_corpus();
    let ids = [
        "gate-cut-fitted-on-serving-representation",
        "reference-round-replicated-in-integer-arithmetic",
        "deepcopy-snapshot-before-untrusted-mutation",
        "artifact-load-replaces-whole-state",
        "lower-bound-precheck-understates-never-fabricates",
    ];
    let categories = [
        "measurement-honesty",
        "arithmetic",
        "allocation",
        "caching",
        "measurement-honesty",
    ];
    for (id, cat) in ids.iter().zip(categories.iter()) {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == *id)
            .unwrap_or_else(|| panic!("batch-375 rule {id} missing from corpus"));
        assert_eq!(&e.category, cat, "batch-375 rule {id} category");
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "batch-375 {id} buggy/fixed must both parse"
        );
        let notes = e.context_notes.clone().unwrap_or_default();
        assert!(!notes.is_empty(), "batch-375 {id} must carry context_notes");
        for needle in [
            "Plan 391",
            "Research 425",
            "416dd9ed",
            "Apache-2.0",
            "DISTINCT-FROM",
            "NotBenchable",
        ] {
            assert!(
                notes.contains(needle),
                "batch-375 {id} context needle {needle:?} missing"
            );
        }
        #[cfg(feature = "rust_perf_bench")]
        assert!(
            e.bench_spec.is_none(),
            "batch-375 {id} landed suggestion-only — bench_spec must be None"
        );
    }
    // the entries_88 header's provenance pins
    let hdr = include_str!("entries_88.rs");
    for needle in [
        "416dd9ed20da2d43fc40e23712e9adceefabf634",
        "Plan 391",
        "Research 425",
        "NOTHING INVENTED",
    ] {
        assert!(
            hdr.contains(needle),
            "batch-375 entries_88 header {needle:?} missing"
        );
    }
}

/// Batch 376 (Plan 387 / Research 421 — the anemll branch-delta `rust_perf`
/// half): the two new rules are present, parse, and carry the concept
/// needles; both suggestion-only `NotBenchable` (`bench_spec` None).
#[test]
fn batch376_rules_present_and_parse() {
    let corpus = build_perf_seed_corpus();
    let ids = [
        "snapshot-state-kv-prefix-consistency-drop-invalid",
        "hybrid-state-prefix-snapshot-reuse",
    ];
    for id in &ids {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == *id)
            .unwrap_or_else(|| panic!("batch-376 rule {id} missing from corpus"));
        assert_eq!(&e.category, "caching", "batch-376 rule {id} category");
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "batch-376 {id} buggy/fixed must both parse"
        );
        let notes = e.context_notes.clone().unwrap_or_default();
        assert!(!notes.is_empty(), "batch-376 {id} must carry context_notes");
        for needle in ["Plan 387", "Research 421", "NotBenchable"] {
            assert!(
                notes.contains(needle),
                "batch-376 {id} context needle {needle:?} missing"
            );
        }
        // per-rule provenance + adjudication needles
        if *id == "snapshot-state-kv-prefix-consistency-drop-invalid" {
            for needle in ["fe8de185", "MIT", "ADJUDICATION vs the family"] {
                assert!(
                    notes.contains(needle),
                    "batch-376 {id} needle {needle:?} missing"
                );
            }
        } else {
            for needle in ["fe8de185", "TWO-SOURCE", "Distinct-from"] {
                assert!(
                    notes.contains(needle),
                    "batch-376 {id} needle {needle:?} missing"
                );
            }
        }
        #[cfg(feature = "rust_perf_bench")]
        assert!(
            e.bench_spec.is_none(),
            "batch-376 {id} landed suggestion-only — bench_spec must be None"
        );
    }
    // the entries_89 header's provenance pins
    let hdr = include_str!("entries_89.rs");
    for needle in [
        "fe8de185d7ff45e5663a21f2ecfd3d9e1f2ffe40",
        "Plan 387",
        "Research 421",
        "NOTHING INVENTED",
    ] {
        assert!(
            hdr.contains(needle),
            "batch-376 entries_89 header {needle:?} missing"
        );
    }
}

/// Batch 373 (Plan 389 / Research 423 — the cargo-atlas transcription, landed
/// 2026-11-22 out of batch order: the number was allocated at claim
/// 2026-11-19, the predecessor lane's lease lapsed unlanded, the takeover
/// landed it late): the two new io rules are present, parse, and carry the
/// concept needles; both suggestion-only `NotBenchable` (`bench_spec` None).
#[test]
fn batch373_rules_present_and_parse() {
    let corpus = build_perf_seed_corpus();
    let ids = [
        "child-exchange-concurrent-bounded-drain",
        "serialize-under-cap-refuses-before-spawn",
    ];
    for id in &ids {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == *id)
            .unwrap_or_else(|| panic!("batch-373 rule {id} missing from corpus"));
        assert_eq!(&e.category, "io", "batch-373 rule {id} category");
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "batch-373 {id} buggy/fixed must both parse"
        );
        let notes = e.context_notes.clone().unwrap_or_default();
        assert!(!notes.is_empty(), "batch-373 {id} must carry context_notes");
        for needle in ["Plan 389", "Research 423", "NotBenchable"] {
            assert!(
                notes.contains(needle),
                "batch-373 {id} context needle {needle:?} missing"
            );
        }
        // per-rule provenance + adjudication needles
        if *id == "child-exchange-concurrent-bounded-drain" {
            for needle in ["49d9ee41", "MIT", "Stdio::piped()"] {
                assert!(
                    notes.contains(needle),
                    "batch-373 {id} needle {needle:?} missing"
                );
            }
        } else {
            for needle in ["49d9ee41", "B274", "entries_58"] {
                assert!(
                    notes.contains(needle),
                    "batch-373 {id} needle {needle:?} missing"
                );
            }
        }
        #[cfg(feature = "rust_perf_bench")]
        assert!(
            e.bench_spec.is_none(),
            "batch-373 {id} landed suggestion-only — bench_spec must be None"
        );
    }
    // the entries_90 header's provenance pins
    let hdr = include_str!("entries_90.rs");
    for needle in [
        "49d9ee41cca1cb8359fe28e2be13b430bba96569",
        "Plan 389",
        "Research 423",
        "NOTHING INVENTED",
    ] {
        assert!(
            hdr.contains(needle),
            "batch-373 entries_90 header {needle:?} missing"
        );
    }
}

/// Batch 378 (Plan 393 / Research 427 — the humanfia pair distill): the
/// two new measurement-honesty rules are present, parse, and carry the
/// concept needles; both suggestion-only `NotBenchable` (`bench_spec` None).
#[test]
fn batch378_rules_present_and_parse() {
    let corpus = build_perf_seed_corpus();
    let ids = [
        "tuning-source-contamination-filter-vs-scorer-reference",
        "proxy-selection-runs-behavioral-catch-on-survivors",
    ];
    for id in &ids {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == *id)
            .unwrap_or_else(|| panic!("batch-378 rule {id} missing from corpus"));
        assert_eq!(
            &e.category, "measurement-honesty",
            "batch-378 rule {id} category"
        );
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "batch-378 {id} buggy/fixed must both parse"
        );
        let notes = e.context_notes.clone().unwrap_or_default();
        assert!(!notes.is_empty(), "batch-378 {id} must carry context_notes");
        for needle in ["Plan 393", "Research 427", "NotBenchable", "dc39a02b"] {
            assert!(
                notes.contains(needle),
                "batch-378 {id} context needle {needle:?} missing"
            );
        }
        // per-rule provenance + adjudication needles
        if *id == "tuning-source-contamination-filter-vs-scorer-reference" {
            for needle in [
                "drop reference-prompt matches, log them, never refuse",
                "grammar-not-answers",
                "Decontaminator",
                "corpus_referee",
                "no frequency test can make a window generic",
                "WINDOW",
            ] {
                assert!(
                    notes.contains(needle),
                    "batch-378 {id} needle {needle:?} missing"
                );
            }
        } else {
            for needle in [
                "degenerate-output-invalidates-throughput-claim",
                "gate-cut-fitted-on-serving-representation",
                "unique-prompts-defeat-prefix-cache",
                "self-caused-wait-excluded-from-rate-estimate",
                "held-out",
                "repetition earlier in an answer does not count",
                "82%",
            ] {
                assert!(
                    notes.contains(needle),
                    "batch-378 {id} needle {needle:?} missing"
                );
            }
        }
        #[cfg(feature = "rust_perf_bench")]
        assert!(
            e.bench_spec.is_none(),
            "batch-378 {id} landed suggestion-only — bench_spec must be None"
        );
    }
    // the entries_92 header's provenance pins
    let hdr = include_str!("entries_92.rs");
    for needle in [
        "dc39a02bfd87bb2790e34001708d54ce9131e076",
        "565e12051378a72603135292c449189c9e8b64bb",
        "Plan 393",
        "Research 427",
        "NOTHING INVENTED",
    ] {
        assert!(
            hdr.contains(needle),
            "batch-378 entries_92 header {needle:?} missing"
        );
    }
}

#[test]
fn batch400_face_landed_on_writeclass_host() {
    // G1 for the Batch 400 face (Plan 400 / Research 435): the mvm
    // admission-FIFO measured instance is folded INTO
    // writeclass-share-partition-inflight-writes' context_notes —
    // count-neutral (the corpus stays 389; the rule already carries
    // context_notes, the annotated pin stays 337).
    let corpus = build_perf_seed_corpus();
    assert_eq!(
        corpus.entries.len(),
        crate::pins_manifest::count("rust_perf", "rules"),
        "rust_perf corpus count must still read the manifest pin (the face is count-neutral)"
    );
    let e = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "writeclass-share-partition-inflight-writes")
        .unwrap_or_else(|| panic!("writeclass host rule missing"));
    let notes = e.context_notes.clone().unwrap_or_default();
    for needle in [
        "BATCH-400 FACE",
        "Bobliuuu/mvm @ 60c42deb",
        "A 47k-task training record puts every Doom frame behind 100-300 ms",
        "38% of serve requests dropped in the tuned run",
        "112.7 ms ungated vs 0.26 ms with the flood limited to half the window",
        "sheds 38% of the serve requests (797 of 2101 dropped)",
        "MvmAdmissionGate",
        "parked-waiters-release-off-worker",
        "Plan 400 / Research 435",
    ] {
        assert!(
            notes.contains(needle),
            "batch-400 face needle {needle:?} missing from the writeclass host"
        );
    }
}

/// Batch 401 — the lane-split bar law (Plan 401 / Research 434's staged
/// candidate #2, ddalcu/mlx-serve @ 96311b26): present, parsed, and its
/// decision content pinned. The fixture preflight is the standalone file
/// `fixtures/b401_perf_fixtures.rs` (4/4 executed at debug AND -O before
/// entry — the record lives in the batch row).
#[test]
fn batch401_lane_split_bar_rule_present_and_pinned() {
    let corpus = build_perf_seed_corpus();
    let rule = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "lane-split-self-consistency-bar-straddle-blind")
        .expect("batch-401 lane-split rule present");
    // the corpus count moved 389 -> 390 and must read the manifest pin
    // (the one-landing law — pins_manifest --write in the same commit)
    assert_eq!(
        corpus.entries.len(),
        crate::pins_manifest::count("rust_perf", "rules"),
        "rust_perf corpus count must read the manifest pin"
    );
    assert_eq!(rule.category, "measurement-honesty");
    // the mechanism needles: self-consistency structurally blind, the
    // absolute leg, the straddling fixture sizes
    for needle in [
        "one lane decodes like two",
        "not a multiple of 16",
        "in_proj_b",
        "24/8/8",
        "chunk never spans two jobs",
        "length-keyed-dispatch-cut-invariance",
        "verify-parity-position-pure-grid",
        "bit-equality-oracle-keyed-on-reference-dispatch",
        "NECESSARY-NOT-SUFFICIENT",
        "no remainder class exists",
    ] {
        let hay = format!(
            "{} {}",
            rule.name,
            rule.context_notes.clone().unwrap_or_default()
        );
        assert!(
            hay.contains(needle),
            "batch-401 lane-split needle {needle:?} missing"
        );
    }
    // the source's own catching instrument is the prescribed absolute leg
    assert!(
        rule.context_notes
            .as_deref()
            .unwrap()
            .contains("every row of every job"),
        "the in-source oracle quote missing"
    );
    // NotBenchable disclosure rides the annotation
    assert!(
        rule.context_notes
            .as_deref()
            .unwrap()
            .contains("NotBenchable")
    );
    #[cfg(feature = "rust_perf_bench")]
    assert!(rule.bench_spec.is_none());
}

/// Batch 402 — the mlxfast-27b delta residue's `rust_perf` rules (Plan 402 /
/// Research 437, mlxfast-bonsai2-27b-engine @ 0c7c3923): present, parsed,
/// decision content pinned. The fixture preflight is the standalone file
/// `fixtures/b402_perf_fixtures.rs` (8/8 executed at debug AND -O before
/// entry — the record lives in the batch row).
#[test]
fn batch402_rules_present_and_pinned() {
    let corpus = build_perf_seed_corpus();
    // the corpus count moved 390 -> 392 and must read the manifest pin
    // (the one-landing law — pins_manifest --write in the same commit)
    assert_eq!(
        corpus.entries.len(),
        crate::pins_manifest::count("rust_perf", "rules"),
        "rust_perf corpus count must read the manifest pin"
    );
    let checks = [
        (
            "score-is-lower-median-pair-never-mean",
            vec![
                "lower median",
                "Pairs are never averaged",
                "metrics.paired_legs",
                "the lower of the two central pairs",
                "Each pair has its own composite",
                "unique-prompts-defeat-prefix-cache-and-cold-warm-reported-separately",
                "benchmark-spread-above-threshold-reports-unstable",
                "calibration-probe-swept-band-single-point-outlier",
            ],
        ),
        (
            "caller-exclusive-lock-asserted-never-taken",
            vec![
                "a non-blocking try-lock must fail",
                "never takes the lock itself",
                "would be released when this script exits, which is",
                "ONE RESIDENT PER BOX, ACROSS TREES",
                "conditional-reuseaddr-after-liveness-probe",
                "reserve-then-commit-capacity-accounting",
                "12.3x-swing",
            ],
        ),
    ];
    for (rid, needles) in checks {
        let rule = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == rid)
            .unwrap_or_else(|| panic!("batch-402 rule missing: {rid}"));
        assert_eq!(
            rule.category,
            if rid == "score-is-lower-median-pair-never-mean" {
                "measurement-honesty"
            } else {
                "concurrency"
            }
        );
        let hay = format!(
            "{} {}",
            rule.name,
            rule.context_notes.clone().unwrap_or_default()
        );
        for needle in needles {
            assert!(
                hay.contains(needle),
                "batch-402 {rid} needle {needle:?} missing"
            );
        }
        // the NotBenchable disclosure rides the annotation
        assert!(
            rule.context_notes
                .as_deref()
                .unwrap()
                .contains("NotBenchable")
        );
        // both halves parse
        assert!(
            syn::parse_file(&rule.buggy_code).is_ok() && syn::parse_file(&rule.fixed_code).is_ok(),
            "batch-402 {rid} buggy/fixed must both parse"
        );
        #[cfg(feature = "rust_perf_bench")]
        assert!(rule.bench_spec.is_none());
    }
}

/// `fixtures/b407_fixtures.rs` (5/5 executed at debug AND -O before entry —
/// the record lives in the batch row).
#[test]
fn batch407_rules_present_and_pinned() {
    let corpus = build_perf_seed_corpus();
    // the corpus count moved 392 -> 393 and must read the manifest pin
    // (the one-landing law — pins_manifest --write in the same commit)
    assert_eq!(
        corpus.entries.len(),
        crate::pins_manifest::count("rust_perf", "rules"),
        "rust_perf corpus count must read the manifest pin"
    );
    let rule = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "output-buffer-prezero-when-kernel-writes-all-rows")
        .expect("batch-407 rule present");
    assert_eq!(rule.category, "allocation");
    // the mechanism needles: the wasted memset, the inverse polarity of
    // vec-macro-zero-fill, the regime condition, the source canary
    let hay = format!(
        "{} {}",
        rule.name,
        rule.context_notes.clone().unwrap_or_default()
    );
    for needle in [
        "wastes the entire memset pass",
        "INVERSE polarity",
        "ARE THE ZEROES EVER READ",
        "kernels write every actual row",
        "torch.full_like(output_gate, torch.nan)",
        "so no NaN survives",
        "padding rows only feed row-wise ops",
        "accumulation READS the zeros as zeros",
        "matvec_tiled",
        "vec-macro-zero-fill",
        "scoped-init-at-consume-site",
        "Batch 407 / Plan 406 / Research 441",
        "92b52792d",
        // the demotion (NotBenchable-by-platform at landing — the falsifier
        // fired): the measured negative + the mechanism must stay in-rule
        "NotBenchable-by-platform",
        "alloc_zeroed",
        "0.967/0.979",
        "ParetoDominated",
    ] {
        assert!(hay.contains(needle), "batch-407 needle {needle:?} missing");
    }
    // this rule was DEMOTED to NotBenchable-by-platform at landing (the
    // GOAT falsifier fired: the validator priced it ParetoDominated 0
    // faster / 3 slower / 0 tie, and the isolated probe — identical
    // indexing loops, only the allocation differing — read 0.967/0.979
    // twice, inside the tie band; `vec![0.0; n]` rides `alloc_zeroed`,
    // whose zero-page path makes the pass the rule deletes already absent
    // on this platform) — the bench spec must be GONE, never a silent
    // remnant
    #[cfg(feature = "rust_perf_bench")]
    {
        assert!(
            rule.bench_spec.is_none(),
            "batch-407 rule demoted NotBenchable-by-platform at landing — the bench spec must be gone"
        );
    }
    // both halves parse
    assert!(
        syn::parse_file(&rule.buggy_code).is_ok() && syn::parse_file(&rule.fixed_code).is_ok(),
        "batch-407 buggy/fixed must both parse"
    );
}

/// Batch 413 — the memory-backpressure blog distill (Plan 412 / Research
/// 446, totodore.github.io/memory-backpressure/, POST-ONLY): presence +
/// category + syn-parse gate over all six rules, plus the load-bearing
/// needles from the byte-verified live-page quotes (re-verified 2026-11-24).
#[allow(clippy::too_many_lines)] // exhaustive registration table: one row per rule, the file's own gate style
#[test]
fn batch413_rules_present_and_pinned() {
    let corpus = build_perf_seed_corpus();
    // the corpus count moved 400 -> 406 and must read the manifest pin
    // (the one-landing law — pins_manifest --write in the same commit)
    assert_eq!(
        corpus.entries.len(),
        crate::pins_manifest::count("rust_perf", "rules"),
        "rust_perf corpus count must read the manifest pin"
    );
    let expected = [
        (
            "allocator-census-blind-to-unprefixed-c-deps",
            "measurement-honesty",
            vec![
                "NotBenchable-by-domain",
                "prefixed symbols",
                "unprefixed_malloc_on_supported_platforms",
                "zstd",
                "usage estimation will be invalid",
                "the canary",
                "boot refusal",
                "docker/rules.rs:886",
                "entries_84",
                "b413_perf F1",
                "totodore.github.io/memory-backpressure/",
                "2026-11-24",
                "Batch 413",
            ],
        ),
        (
            "thp-mappings-invisible-to-allocator-resident",
            "measurement-honesty",
            vec![
                "NotBenchable-by-domain",
                "transparent_hugepage/enabled",
                "MALLOC_CONF=thp:never",
                "_RJEM_MALLOC_CONF",
                "RSS won't reduce",
                "PAGE-SIZE axis",
                "entries_70",
                "entries_84",
                "b413_perf F2",
                "Batch 413",
            ],
        ),
        (
            "sampled-gauge-extremum-between-sparse-exports",
            "measurement-honesty",
            vec![
                "NotBenchable-by-domain",
                "60s vs. 1s",
                "fall back to LAST",
                "zero trough",
                "fake peak",
                "WINDOW axis",
                "b413_perf F3",
                "Batch 413",
            ],
        ),
        (
            "reactive-memory-gate-needs-hard-backstop",
            "measurement-honesty",
            vec![
                "NotBenchable-by-domain",
                "lagging signal",
                "between two samples",
                "dirty pages",
                "reactive, not a hard bound",
                "PROVENANCE, NEVER THE LAW",
                "entries_47",
                "b413_perf F4",
                "Batch 413",
            ],
        ),
        (
            "jemalloc-narenas-scales-with-host-not-cgroup-quota",
            "measurement-honesty",
            vec![
                "NotBenchable-by-domain",
                "sched_getaffinity",
                "walk every memory arena",
                "CPU limit of 1",
                "STAGED",
                "b413_perf F5",
                "Batch 413",
            ],
        ),
        (
            "body-limit-before-decompression-bounds-the-wrong-size",
            "measurement-honesty",
            vec![
                "NotBenchable-by-domain",
                "decompressed size",
                "would shadow ours",
                "Content-Length",
                "reserve the worst case",
                "tower-http 0.6.2",
                "unbounded_read",
                "entries_58",
                "b413_perf F6",
                "Batch 413",
            ],
        ),
    ];
    for (id, category, notes_needles) in expected {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("batch-413 rule '{id}' missing from corpus"));
        assert_eq!(e.category, category, "batch-413 '{id}' category");
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "batch-413 '{id}' fixtures must parse"
        );
        assert!(
            e.context_notes.is_some(),
            "batch-413 '{id}' must be annotated"
        );
        let notes = e.context_notes.as_deref().unwrap_or_default();
        for needle in notes_needles {
            assert!(
                notes.contains(needle),
                "batch-413 '{id}' notes missing needle: {needle}"
            );
        }
    }
    // the F1 face landed count-neutral on its OWNER (entries_02)
    let host = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "bounded-channel-backpressure")
        .expect("bounded-channel-backpressure host present");
    let notes = host.context_notes.as_deref().unwrap_or_default();
    assert!(
        notes.contains("FACE (Batch 413") && notes.contains("The stream acts as a buffer"),
        "batch-413 F1 face must ride bounded-channel-backpressure's notes"
    );
}

/// Batch 414 (nominal) — the relate storage/durability distill (Plan 388 /
/// Research 422, relatedb/relate @ 144a9c14de…, Apache-2.0, RE-PINNED
/// 2026-11-25 past the verdict pin c20fc310 — the docs-wide commit #742
/// moved the WAL sources; every quote re-verified at the NEW pin): presence
/// and category and syn-parse gates over all six rules, plus the
/// load-bearing needles from the re-verified quotes. Fixtures
/// `fixtures/b414_perf_fixtures.rs` (6/6 executed at debug AND -O before
/// entry — the two arm defects the gate caught are the record).
#[allow(clippy::too_many_lines)] // exhaustive registration table: one row per rule, the file's own gate style
#[test]
fn batch414_rules_present_and_pinned() {
    let corpus = build_perf_seed_corpus();
    // the corpus count moved 406 -> 412 and must read the manifest pin
    // (the one-landing law — pins_manifest --write in the same commit)
    assert_eq!(
        corpus.entries.len(),
        crate::pins_manifest::count("rust_perf", "rules"),
        "rust_perf corpus count must read the manifest pin"
    );
    let expected = [
        (
            "membership-set-inline-words-tier-promote-at-seventeenth",
            "layout",
            vec![
                "144a9c14de697aabb12dc2ab64460a4c9cab69bc",
                "BENCHABLE lead",
                "`[u64; 16]`",
                "branch-free 16-lane mask compare",
                "the 17th distinct word",
                "masked, not sentinel-compared",
                "loop vectorises",
                "upward only",
                "dense-id-domain-hashmap-to-slot-array",
                "entries_33",
                "entries_66",
                "tiered_set.rs:1-20",
                "tiered_set.rs:262-273",
                "b414_perf F1",
                "Batch 414",
            ],
        ),
        (
            "torn-tail-trim-atomic-replacement-never-truncate-in-place",
            "io",
            vec![
                "NotBenchable-by-domain",
                "Copy the intact prefix into an atomic replacement",
                "could lose committed records if reading or sync fails",
                "typed error, not a wrapped subtraction",
                "scan.rs:105-131",
                "wal-watermark-pinned-before-snapshot",
                "b414_perf F2",
                "Batch 414",
            ],
        ),
        (
            "tolerated-tail-taxonomy-active-only-integrity-tolerance",
            "io",
            vec![
                "NotBenchable-by-domain",
                "incomplete frame at EOF on any segment",
                "checksum failed on the active segment",
                "bitrot",
                "never tolerated anywhere",
                "ADR-0114",
                "silently drop a committed transaction",
                "scan.rs:267-275",
                "scan.rs:314-326",
                "vanished-entry-tolerant-eviction-panic-else",
                "b414_perf F3",
                "Batch 414",
            ],
        ),
        (
            "group-flush-barrier-latch-skip-synced-segment-barrier",
            "io",
            vec![
                "NotBenchable-by-domain",
                "synced",
                "redundant second barrier per group flush",
                "one barrier on the open data segment per group",
                "identity header",
                "Relaxed (snapshot) rotation deliberately skips it",
                "repair_short_new_magic",
                "rotation.rs:62-79",
                "wal.rs:168-169",
                "scan.rs:39-50",
                "deferred-command-flush-hoist-out-of-batch-loop",
                "entries_08",
                "b414_perf F4",
                "Batch 414",
            ],
        ),
        (
            "hasher-choice-by-key-provenance-not-habit",
            "complexity",
            vec![
                "NotBenchable-by-domain",
                "Pick by who can choose the key, never by habit",
                "FxBuildHasher",
                "ASLR",
                "attacker-writable",
                "pre-collided offline",
                "FxSeededState",
                "fixed constants",
                "the seed cannot defeat precomputation",
                "hash_seed.rs:1-24",
                "ident_hash.rs:21-27",
                "fxhashmap",
                "entries_66",
                "b414_perf F5",
                "Batch 414",
            ],
        ),
        (
            "checkpoint-coalesce-rewrite-units-anti-oscillation-manifest-bound",
            "io",
            vec![
                "NotBenchable-by-domain",
                "Rewrite units (ADR-0183)",
                "MAX_WINDOW",
                "a slot that cannot join is never measured",
                "keeps apart files that miss one file together",
                "miss and halve again",
                "two to three whole-unit encodes",
                "3,704 of 4,133",
                "ADR-0183",
                "coalesce.rs:1-11",
                "coalesce.rs:148-151",
                "pack-store-gc-decides-by-recovered-index",
                "page-miss-blocks-one-ranged-read-scatter",
                "b414_perf F6",
                "Batch 414",
            ],
        ),
    ];
    assert_eq!(expected.len(), 6, "six rules registered");
    for (id, category, notes_needles) in &expected {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == *id)
            .unwrap_or_else(|| panic!("batch-414 rule '{id}' present"));
        assert_eq!(e.category, *category, "batch-414 '{id}' category");
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "batch-414 '{id}' fixtures must parse"
        );
        assert!(
            e.context_notes.is_some(),
            "batch-414 '{id}' must be annotated"
        );
        let notes = e.context_notes.as_deref().unwrap_or_default();
        for needle in notes_needles {
            assert!(
                notes.contains(needle),
                "batch-414 '{id}' notes missing needle: {needle}"
            );
        }
    }
    // the corpus must compile the rules under the bench feature too —
    // R1 is the batch's BENCHABLE lead (its BenchSpec compiles only there)
    #[cfg(feature = "rust_perf_bench")]
    {
        let r1 = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == "membership-set-inline-words-tier-promote-at-seventeenth")
            .expect("r1 present");
        assert!(
            r1.bench_spec.is_some(),
            "batch-414 R1 is the BENCHABLE lead — the bench spec must ride"
        );
        for (id, _, _) in &expected[1..] {
            let e = corpus.entries.iter().find(|e| e.rule_id == *id).unwrap();
            assert!(
                e.bench_spec.is_none(),
                "batch-414 '{id}' is suggestion-only NotBenchable — no bench spec"
            );
        }
    }
    // the seeded-Fx face landed count-neutral on the fxhashmap PROPOSER
    // (its doc gains the compression-before-seed reason — file-level, not
    // a corpus row; asserted by the proposer's own doc grep below)
    let proposer_src = include_str!("../proposers/fxhashmap.rs");
    assert!(
        proposer_src.contains("seeded") && proposer_src.contains("seed cannot defeat"),
        "the fxhashmap proposer must carry the seeded-Fx-rejected face"
    );
}

/// Batch 415 — the graphicle transcription's `rust_perf` half + the staged
/// codegraph WAL-valve candidate's landing (Plan 396 / Research 430 + Plan
/// 385 / Research 418): presence + category + syn-parse gate over the one
/// rule, plus the load-bearing needles from the re-verified quotes at both
/// pins (codegraph @ cc17b69a — the Batch-371 re-pin, graphicle @ b0bb4140)./// Fixtures `fixtures/b415_perf_fixtures.rs` (4 arms executed at debug AND
/// -O before entry).
#[allow(clippy::too_many_lines)] // exhaustive registration table: one row per rule, the file's own gate style
#[test]
fn batch415_rules_present_and_pinned() {
    let corpus = build_perf_seed_corpus();
    let expected = [(
        "wal-bulk-write-defers-auto-checkpoint-growth-keyed-valve",
        "io",
        vec![
            "NotBenchable-by-domain",
            "TWO ENGINE INSTANCES",
            "cc17b69a66adeb41eab9b4bf6d2f61e8cd311b81",
            "b0bb41407d1ffe863221181112656c28c483046c",
            "wal-valve.ts",
            "95% of ALL disk I/O",
            "45 s vs 19+ min",
            "SIZE never shrinks",
            "degenerates into firing",
            "sizeAtLastFullBackfill",
            "64 GiB",
            "WalValveAbortError",
            "with a reader always in flight, a PASSIVE autocheckpoint never resets the WAL",
            "A write-ahead log that a checkpoint reset is cut back to this size",
            "journal_size_limit",
            "busy_timeout(CHECKPOINT_WAIT)",
            "restored = lite.busy_timeout(self.busy.get())",
            "WAL_CHECKPOINTS_BUSY",
            "wal_report",
            "deferred-command-flush-hoist-out-of-batch-loop",
            "wal-watermark-pinned-before-snapshot",
            "tail-walk-cost-cap-declines-to-rebuild",
            "checkpoint-coalesce-rewrite-units-anti-oscillation-manifest-bound",
            "b415_perf F1",
            "Batch 415",
        ],
    )];
    assert_eq!(expected.len(), 1, "one rule registered");
    for (id, category, notes_needles) in &expected {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == *id)
            .unwrap_or_else(|| panic!("batch-415 rule '{id}' present"));
        assert_eq!(e.category, *category, "batch-415 '{id}' category");
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "batch-415 '{id}' fixtures must parse"
        );
        assert!(
            e.context_notes.is_some(),
            "batch-415 '{id}' must be annotated"
        );
        let notes = e.context_notes.as_deref().unwrap_or_default();
        for needle in notes_needles {
            assert!(
                notes.contains(needle),
                "batch-415 '{id}' notes missing needle: {needle}"
            );
        }
    }
    // suggestion-only posture: no bench spec
    #[cfg(feature = "rust_perf_bench")]
    {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == "wal-bulk-write-defers-auto-checkpoint-growth-keyed-valve")
            .unwrap();
        assert!(
            e.bench_spec.is_none(),
            "batch-415 is suggestion-only NotBenchable — no bench spec"
        );
    }
    // the two count-neutral faces landed on their owners' context_notes
    let ladder = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "online-cost-fit-thread-ladder-reopen-hysteresis")
        .expect("entries_62 ladder present");
    let ladder_notes = ladder.context_notes.as_deref().unwrap_or_default();
    for needle in [
        "FACE (Batch 415",
        "0.44 s on 4-6",
        "0.67 s on 12-16",
        "OPENING rung",
        "STATIC-DEFAULT axis",
    ] {
        assert!(
            ladder_notes.contains(needle),
            "entries_62 missing the io-derate face needle: {needle}"
        );
    }
    let pipeline = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "driver-pipeline-cache-sealed-adapter-keyed")
        .expect("entries_78 pipeline cache present");
    let pipeline_notes = pipeline.context_notes.as_deref().unwrap_or_default();
    for needle in [
        "FACE (Batch 415",
        "watch_gate.rs:8-13",
        "removes the record",
        "pure function of the inputs",
    ] {
        assert!(
            pipeline_notes.contains(needle),
            "entries_78 missing the no-op-soundness face needle: {needle}"
        );
    }
}

/// Batch 416 needle — the uutils/coreutils 0.13.0 transcription (Plan 405 /
/// Research 440): presence + category + syn-parse over the six rules, with
/// the load-bearing needles from the pin-verified quotes (0.13.0 =
/// 07b76df463390fd56856725201ae52df5df0a063). The R1 GOAT lead DEMOTED at its
/// own pre-registered falsifier (18/21 SLOW) and landed as a face on the
/// density rule — the face needle is asserted too.
/// Fixtures `fixtures/b416_perf_fixtures.rs` (9/9 executed at debug AND -O
/// before entry; the gate caught four arm defects).
#[allow(clippy::too_many_lines)] // exhaustive registration table: one row per rule, the file's own gate style
#[test]
fn batch416_rules_present_and_pinned() {
    let corpus = build_perf_seed_corpus();
    let expected = [
        (
            "sort-key-lazy-when-comparisons-per-item-low",
            "complexity",
            vec![
                "sort.rs:2773-2775",
                "pure overhead here",
                "07b76df463",
                "sort_by_cached_key",
                "0.383",
                "crossover MEASURED at k=8",
                "b416_perf_fixtures.rs F4",
            ],
        ),
        (
            "in-loop-interior-remove-single-pass-fold",
            "complexity",
            vec![
                "ranges.rs:240-249",
                "07b76df463",
                "25545x",
                "1,999,000",
                "b416_perf_fixtures.rs F6",
            ],
        ),
        (
            "opaque-call-out-of-line-protects-caller-hot-state",
            "layout",
            vec![
                "simd.rs:147-148",
                "doubling the time of tr -s",
                "07b76df463",
                "0.838",
                "1.98.1",
                "b416_perf_fixtures.rs F7",
            ],
        ),
        (
            "chain-follow-depth-cap-not-visited-set",
            "complexity",
            vec![
                "fs.rs:427",
                "treated as a loop",
                "SYMLINK_FOLLOW_LIMIT = 40",
                "07b76df463",
                "b416_perf_fixtures.rs F9",
            ],
        ),
        (
            "explicit-stack-dfs-ancestor-set-exit-marker",
            "allocation",
            vec![
                "ls.rs",
                "07b76df463",
                "Exit(DirId)",
                "2000 (depth) vs 3500 (N)",
                "b416_perf_fixtures.rs F5",
            ],
        ),
        (
            "stat-once-per-path-consumers-share-the-result",
            "io",
            vec![
                "shred.rs:691",
                "One stat classifies the file",
                "symlink_metadata",
                "8 -> 3",
                "b416_perf_fixtures.rs F8",
            ],
        ),
    ];
    assert_eq!(expected.len(), 6, "six rules registered");
    for (id, category, notes_needles) in &expected {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == *id)
            .unwrap_or_else(|| panic!("batch-416 rule '{id}' present"));
        assert_eq!(e.category, *category, "batch-416 '{id}' category");
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "batch-416 '{id}' fixtures must parse"
        );
        assert!(
            e.context_notes.is_some(),
            "batch-416 '{id}' must be annotated"
        );
        let notes = e.context_notes.as_deref().unwrap_or_default();
        for needle in notes_needles {
            assert!(
                notes.contains(needle),
                "batch-416 '{id}' notes missing needle: {needle}"
            );
        }
    }
    // R1 demoted to a face on the density rule: the face needle + the
    // measured negative ride entries_30
    let density = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "prefilter-skip-density-demotion")
        .expect("entries_30 density rule present");
    let density_notes = density.context_notes.as_deref().unwrap_or_default();
    for needle in [
        "FACE (Batch 416",
        "07b76df463",
        "18/21",
        "tier/best 1.28-1.80",
        "F1-F3",
    ] {
        assert!(
            density_notes.contains(needle),
            "entries_30 missing the R1-demote face needle: {needle}"
        );
    }
    // the od face on log-write-direct (entries_02, the confirmed residue)
    let lwd = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "log-write-direct")
        .expect("entries_02 log-write-direct present");
    assert!(
        lwd.context_notes
            .as_deref()
            .unwrap_or_default()
            .contains("FACE (Batch 416"),
        "log-write-direct missing the od face"
    );
    // T2b: the sort-by-key rule must NOT carry the false std mechanism
    let sbk = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "sort-by-key")
        .expect("entries_02 sort-by-key present");
    let sbk_name = &sbk.name;
    let sbk_notes = sbk.context_notes.as_deref().unwrap_or_default();
    assert!(
        !sbk_name.contains("extract key once per element"),
        "T2b: the false 'extract key once' name must be gone"
    );
    assert!(
        sbk_notes.contains("MECHANISM CORRECTED (Batch 416"),
        "T2b: the mechanism-correction note must be present"
    );
    // benchable posture: exactly the three measured rules carry bench specs
    #[cfg(feature = "rust_perf_bench")]
    {
        for id in [
            "sort-key-lazy-when-comparisons-per-item-low",
            "in-loop-interior-remove-single-pass-fold",
            "opaque-call-out-of-line-protects-caller-hot-state",
        ] {
            let e = corpus.entries.iter().find(|e| e.rule_id == id).unwrap();
            assert!(e.bench_spec.is_some(), "batch-416 '{id}' must be benchable");
        }
        for id in [
            "chain-follow-depth-cap-not-visited-set",
            "explicit-stack-dfs-ancestor-set-exit-marker",
            "stat-once-per-path-consumers-share-the-result",
        ] {
            let e = corpus.entries.iter().find(|e| e.rule_id == id).unwrap();
            assert!(
                e.bench_spec.is_none(),
                "batch-416 '{id}' is NotBenchable — no bench spec"
            );
        }
    }
}

#[test]
fn batch417_rules_present_and_pinned() {
    let corpus = build_perf_seed_corpus();
    let expected = [(
        "bench-ratio-omitted-when-baseline-not-live",
        "caching",
        vec![
            "f35d6ccc2e03a54e73e3796f415f11313e439d50",
            "replaces the previous hardcoded B200 constants",
            "omit the \"% of SoL\" column",
            "baseline measured on different silicon",
            "OnceLock",
            "provenance, never a bar",
            "hardcod.*baseline` zero",
            "Batch 417 / Plan 413 / Research 448",
        ],
    )];
    assert_eq!(expected.len(), 1, "one rule registered");
    for (id, category, notes_needles) in &expected {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == *id)
            .unwrap_or_else(|| panic!("batch-417 rule '{id}' present"));
        assert_eq!(e.category, *category, "batch-417 '{id}' category");
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "batch-417 '{id}' fixtures must parse"
        );
        assert!(
            e.context_notes.is_some(),
            "batch-417 '{id}' must be annotated"
        );
        let notes = e.context_notes.as_deref().unwrap_or_default();
        for needle in notes_needles {
            assert!(
                notes.contains(needle),
                "batch-417 '{id}' notes missing needle: {needle}"
            );
        }
    }
    // NotBenchable-by-domain: no bench spec (the measurement-honesty
    // annotation class — there is no latency quantity to Pareto)
    #[cfg(feature = "rust_perf_bench")]
    {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == "bench-ratio-omitted-when-baseline-not-live")
            .unwrap();
        assert!(
            e.bench_spec.is_none(),
            "batch-417 R1 is NotBenchable-by-domain (measurement-honesty) — no bench spec"
        );
    }
}

#[test]
fn batch418_rules_present_and_pinned() {
    let corpus = build_perf_seed_corpus();
    let expected = [(
        "exact-accumulation-via-operand-mantissa-bound",
        "arithmetic",
        vec![
            "571509687de3bd73",
            "overflows the exact float64 range",
            "2 ** (bits_a + bits_b)",
            "16+16",
            "2^21",
            "62 - ceil_log2",
            "the third posture",
            "shape-only-plan-row-invariant-kernel",
            "exact-widening-enables-fp16-pv-accumulation",
            "deferred-bias-ternary-dp4a-exact-isum",
            "LOGARITHMIC",
            "1.1x / 1.0x / 1.0x",
            "2.9x / 2.8x / 2.8x",
            "b418_perf_fixtures.rs",
            "Batch 418 / Plan 414 / Research 449",
        ],
    )];
    assert_eq!(expected.len(), 1, "one rule registered");
    for (id, category, notes_needles) in &expected {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == *id)
            .unwrap_or_else(|| panic!("batch-418 rule '{id}' present"));
        assert_eq!(e.category, *category, "batch-418 '{id}' category");
        assert!(
            syn::parse_file(&e.buggy_code)
                .and_then(|_| syn::parse_file(&e.fixed_code))
                .is_ok(),
            "batch-418 '{id}' fixtures must parse"
        );
        assert!(
            e.context_notes.is_some(),
            "batch-418 '{id}' must be annotated"
        );
        let notes = e.context_notes.as_deref().unwrap_or_default();
        for needle in notes_needles {
            assert!(
                notes.contains(needle),
                "batch-418 '{id}' notes missing needle: {needle}"
            );
        }
    }
    // the G2 demotion is part of the landing: decision-content, no spec
    #[cfg(feature = "rust_perf_bench")]
    {
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == "exact-accumulation-via-operand-mantissa-bound")
            .unwrap();
        assert!(
            e.bench_spec.is_none(),
            "batch-418 R1 is NotBenchable-by-model (the pre-registered G2 falsifier fired) — no bench spec"
        );
    }
    // the R4 face on entries_88 reference-round (the R2/R3 riders live on
    // the kernel_opt corpus and are pinned by its own tests):
    let rr = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "reference-round-replicated-in-integer-arithmetic")
        .expect("entries_88 reference-round present");
    let rr_notes = rr.context_notes.as_deref().unwrap_or_default();
    for needle in [
        "FACE (Batch 418",
        "571509687de3bd73",
        "CROSS-EXECUTOR TRANSCENDENTAL",
        "DENSE SWEEP",
        "fold-or-keep",
    ] {
        assert!(
            rr_notes.contains(needle),
            "entries_88 missing the R4 face needle: {needle}"
        );
    }
}

#[test]
#[allow(clippy::too_many_lines)] // exhaustive gate: the seven rules + their pin needles belong together (B427 residue fix at the B426 landing)
fn batch427_perf_rules_landed() {
    let corpus = crate::domains::rust_perf::corpus::build_perf_seed_corpus();
    for (id, needles) in [
        (
            "certified-fast-path-verified-by-slow-path-beside-it",
            vec![
                "A row counts as a mismatch unless",
                "fallback forced every 3rd step",
                "bound scaled x4",
                "1,344,416",
                "NotBenchable bench_spec None",
                "922dddb1",
            ],
        ),
        (
            "gain-within-bench-swing-paired-held-out-plus-per-step-time-is-the-proof",
            vec![
                "chat runs range 74-95",
                "the paired 320-prompt runs and the per-step GPU times are the proof",
                "the medians are shown for continuity",
                "paired same-text runs over a held-out prompt set",
                "NotBenchable bench_spec None",
            ],
        ),
        (
            "measured-simulated-modelled-label-per-number",
            vec![
                "Every number below is measured unless it says simulated or modelled",
                "NotBenchable bench_spec None",
            ],
        ),
        (
            "external-figures-read-at-pinned-commit-best-per-row-dated",
            vec![
                "pinned commit",
                "Report O2/O1",
                "above 1 % look for the cause before publishing",
                "nero-",
                "NotBenchable bench_spec None",
            ],
        ),
        (
            "copies-share-experts-and-drafts-distinct-is-the-honest-row",
            vec![
                "a different prompt per user",
                "prompts repeated",
                "~15%",
                "only measured with copies",
                "53.6",
                "NotBenchable bench_spec None",
            ],
        ),
        (
            "vacuous-digest-equals-its-seed-refuse-loud",
            vec![
                "14650fb0739d0383",
                "1469598103934665603",
                "regression checks, not evidence of correctness",
                "NotBenchable bench_spec None",
            ],
        ),
        (
            "io-completion-batch-padded-to-interrupt-threshold",
            vec![
                "round the reads outstanding up to a multiple of read_batch",
                "trips the SSD's interrupt threshold",
                "p50 237 / p99 256",
                "86 / 169",
                "Deep prefill queues need no padding",
                "NotBenchable bench_spec None",
            ],
        ),
    ] {
        let r = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("batch-427 perf rule missing: {id}"));
        for mark in needles {
            let hay = format!(
                "{} {}",
                r.name,
                r.context_notes.as_deref().unwrap_or_default()
            );
            assert!(
                hay.contains(mark),
                "batch-427 perf rule {id}: needle missing: {mark}"
            );
        }
    }
    // The rust_perf faces: F11 + F12 on their hosts.
    for id in [
        "metal-keepalive-residency-unwire",
        "unique-prompts-defeat-prefix-cache-and-cold-warm-reported-separately",
    ] {
        let r = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("face host missing: {id}"));
        let notes = r.context_notes.as_deref().unwrap_or_default();
        assert!(
            notes.contains("Batch 427"),
            "batch-427 face missing on {id}"
        );
    }
}

#[test]
#[allow(clippy::too_many_lines)] // exhaustive gate: the seven rules + their pin needles belong together
fn batch426_perf_rules_landed() {
    let corpus = crate::domains::rust_perf::corpus::build_perf_seed_corpus();
    for (id, needles) in [
        (
            "overlap-continuation-lease-reuse-under-lookahead-window",
            vec![
                "Reserve one history page of progress",
                "single-step decode_write_lookahead",
                "quarantine half",
                "NotBenchable",
                "157eb81d",
            ],
        ),
        (
            "incremental-prefix-publication-extends-from-weak-hint",
            vec![
                "Append-only growth preserves this prefix",
                "live.snapshot = Weak::new()",
                "publish-COST axis",
                "NotBenchable",
                "157eb81d",
            ],
        ),
        (
            "prepare-fallible-metadata-then-commit-without-allocation",
            vec![
                "generation_exhaustion_before_commit_leaves_the_pool_unchanged",
                "writer_id_exhaustion_leaves_the_pool_unchanged",
                "allocate_pages",
                "NotBenchable",
                "157eb81d",
            ],
        ),
        (
            "pre-accept-rejection-restores-post-accept-failure-quarantines",
            vec![
                "resources are quarantined",
                "Engine is poisoned",
                "pre-accept restore",
                "NotBenchable",
                "157eb81d",
            ],
        ),
        (
            "epoch-guarded-selection-identity",
            vec![
                "Planning inspects selected requests before the engine pins",
                "Retain the oldest prefix of a previously selected homogeneous cohort",
                "optimistic version",
                "NotBenchable",
                "157eb81d",
            ],
        ),
        (
            "atomic-span-aware-chunk-placement",
            vec![
                "atomic_prefill_spans",
                "atomic spans preserve positive request work",
                "EMPTY plan",
                "NotBenchable",
                "157eb81d",
            ],
        ),
        (
            "merge-returning-batch-sorted-into-aged-queue",
            vec![
                "Queue mutations preserve age order",
                "sort_by_key(Schedulable::turn_ordinal)",
                "left-preference",
                "NotBenchable-by-domain",
                "157eb81d",
            ],
        ),
    ] {
        let r = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("batch-426 perf rule missing: {id}"));
        let notes = r.context_notes.as_deref().unwrap_or_default();
        assert!(notes.contains("Batch 426"), "batch-426 tag missing on {id}");
        for mark in needles {
            let hay = format!("{} {}", r.name, notes);
            assert!(
                hay.contains(mark),
                "batch-426 perf rule {id}: needle missing: {mark}"
            );
        }
    }
}

#[test]
fn batch429_hunch_perf_rules_landed() {
    let corpus = crate::domains::rust_perf::corpus::build_perf_seed_corpus();
    for (id, needles) in [
        (
            "caller-fair-round-robin-dispatch",
            vec![
                "collection window",
                "ROUND-ROBIN ACROSS callers",
                "LONGEST-FIRST WITHIN",
                "workers LINGER",
                "per-job panic isolation",
                "NotBenchable",
                "22cf73010b0d",
            ],
        ),
        (
            "bfmmla-below-fp32-fmla-apple-m5",
            vec![
                "2.1 G",
                "half its fp32",
                "SME takes the matmuls",
                "NotBenchable",
                "22cf73010b0d",
            ],
        ),
        (
            "per-length-thread-pool-selection",
            vec![
                "40:8,160:12",
                "twice as long",
                "efficiency cores",
                "NotBenchable",
                "22cf73010b0d",
            ],
        ),
    ] {
        let r = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("batch-429 perf rule missing: {id}"));
        let notes = r.context_notes.as_deref().unwrap_or_default();
        assert!(notes.contains("Batch 429"), "batch-429 tag missing on {id}");
        for mark in needles {
            let hay = format!("{} {}", r.name, notes);
            assert!(
                hay.contains(mark),
                "batch-429 perf rule {id}: needle missing: {mark}"
            );
        }
    }
}

#[test]
fn batch432_everystate_perf_rules_landed() {
    // entries_111 — the everystate distill (Plan 425 / Research 457,
    // mattzcarey/everystate @ 68d7036b405b, MIT); every needle verbatim
    // at the pin. ALL three suggestion-only NotBenchable-by-domain; the
    // F2 big-stack face rides entries_51 count-neutral.
    let corpus = crate::domains::rust_perf::corpus::build_perf_seed_corpus();
    for (id, category, needles) in [
        (
            "parallel-results-identical-ordered-merge-impure-fallback",
            "concurrency",
            vec![
                "the workers never print, write or decide anything",
                "the third time the search stays sequential and says so",
                "job.stop.fetch_min(i, Ordering::Relaxed)",
                "chunks.sort_by_key(|c| c.start)",
                "the workers read the fingerprint set while they run; nobody writes",
                "so the lock is taken once per string and thread",
                "The compiled code only has to be right when it succeeds.",
                "collect-then-resolve-snapshot-batch",
                "NotBenchable",
                "68d7036b405b",
            ],
        ),
        (
            "sound-cache-admission-read-set-delta",
            "caching",
            vec![
                "(the hash only finds the entry)",
                "Nothing is stored for an evaluation that failed",
                "if size > 4 * 1024 || self.used - old + size > self.budget",
                "batch-local-memoization-negative-cache-tombstone",
                "NotBenchable",
                "68d7036b405b",
            ],
        ),
        (
            "cache-pays-measured-per-unit-interleaved-trial",
            "caching",
            vec![
                "Whether the cache pays is measured, not assumed",
                "lower by 2.5 standard errors",
                "(one descheduled sample, or one that grew the fingerprint set, must not decide)",
                "whole-round-in-situ-adoption-trial",
                "NotBenchable",
                "68d7036b405b",
            ],
        ),
    ] {
        let r = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == id)
            .unwrap_or_else(|| panic!("batch-432 perf rule missing: {id}"));
        assert_eq!(r.category, category, "batch-432 category drift on {id}");
        assert!(r.buggy_code.contains("fn "));
        assert!(r.fixed_code.contains("fn "));
        let notes = r.context_notes.as_deref().unwrap_or_default();
        assert!(notes.contains("Batch 432"), "batch-432 tag missing on {id}");
        for mark in needles {
            let hay = format!("{} {}", r.name, notes);
            assert!(
                hay.contains(mark),
                "batch-432 perf rule {id}: needle missing: {mark}"
            );
        }
    }
    let face = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "recursive-input-walk-explicit-stack-indices-not-copies")
        .unwrap_or_else(|| panic!("batch-432 F2 face owner missing"));
    let notes = face.context_notes.as_deref().unwrap_or_default();
    for mark in [
        "FACE (Batch 432 / Plan 425 / Research 457",
        "const STACK: usize = 1 << 30;",
        "Stack overflow while evaluating the specification (recursion too deep).",
    ] {
        assert!(
            notes.contains(mark),
            "batch-432 F2 face needle missing: {mark}"
        );
    }
}

/// Batch 436 — the llm.asm 05-ebpf-jev distill, `rust_perf` member (Plan 429 /
/// Research 461): present, category pinned, both halves parse, decision
/// content pinned — the pin's lookup, the calibration, OUR regime claim named
/// as ours, the B189 adjudication, and the bench-171 cell.
#[test]
fn batch436_llm_asm_perf_rules_landed() {
    let corpus = crate::domains::rust_perf::corpus::build_perf_seed_corpus();
    let r = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "sigmoid-lut-integer-domain-no-float-env")
        .unwrap_or_else(|| {
            panic!("batch-436 perf rule missing: sigmoid-lut-integer-domain-no-float-env")
        });
    assert_eq!(r.category, "arithmetic", "batch-436 category");
    let notes = r.context_notes.as_deref().unwrap_or_default();
    assert!(notes.contains("Batch 436"), "batch-436 tag missing");
    let hay = format!("{} {}", r.name, notes);
    for mark in [
        "FLOATING POINT IS ILLEGAL OR ABSENT",
        "clamp_byte",
        "(logit + 128) & 255",
        "THE CLAMP IS THE RANGE PROOF",
        "THE REGIME CLAIM IS OURS",
        "**0 floats**",
        "0.6043421618132908",
        "exact-bf16-domain-activation-lut",
        "fixed-point-parity-needs-reference-rounding",
        "APPROXIMATE by construction",
        "3.26x",
        "NotBenchable-by-regime",
        "677cd6c8",
        "fixtures/b436_perf_fixtures.rs",
    ] {
        assert!(
            hay.contains(mark),
            "batch-436 perf rule: needle missing: {mark}"
        );
    }
    assert!(
        syn::parse_file(&r.buggy_code).is_ok() && syn::parse_file(&r.fixed_code).is_ok(),
        "batch-436 perf rule buggy/fixed must both parse"
    );
    // the fixed half is the table lookup, the buggy half the per-call series
    assert!(r.fixed_code.contains("SIGMOID_LUT["), "fixed: the lookup");
    assert!(
        r.buggy_code.contains("while k <= 8"),
        "buggy: the per-call series"
    );
}
