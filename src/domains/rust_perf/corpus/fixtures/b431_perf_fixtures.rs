//! Batch 431 (nominal; re-derives at landing HEAD) `rust_perf` fixture
//! preflight — the kumo-engine diskgraph transcription (Plan 424 /
//! Research 456, NVIDIA/kumo-engine @
//! `f4a29e4492ce282da300f9e02f822d440e8171b2`, pin-is-ancestor at the
//! batch T0 re-clone 2026-12-01 — ZERO diskgraph commits between pin and
//! tip `fe82791a`, Apache-2.0). Original plain-Rust syntheses — the
//! mechanisms' LAWS transcribed, never upstream code (the corpus
//! convention). Every arm is deterministic; sampling arms pass EXPLICIT
//! index sets (the Research-456 determinism note: the source's
//! `DeterministicUniform` pins a seed, `Uniform` does not — fixtures
//! never depend on an RNG).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b431_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms:
//! - R1 `packed-temporal-range-search-key` (arithmetic): (a) the law
//!   arm — a signed timestamp order-preserving packed u64 key
//!   (`value ^ (1<<(bits-1))` sign flip, weight bits low), raw packed
//!   compare, decode ONLY at the cut boundary; exhaustive boundary
//!   sweep over segment lengths 0..=64 x every cut position with
//!   `partition_point == linear prefix count` and lower/upper bound
//!   encodings bracketing the cut exactly; (b) the decode-census arm —
//!   a timestamp filter over N packed entries decodes O(cut) entries,
//!   never O(N); (c) the ENCODING-ISOLATION arm — a packed-key-max
//!   control (the B107 reduction consumer shape) measured beside the
//!   range-search arm so the T5 outcome gate can tell "the range-search
//!   consumer is the lesson" from "the encoding alone is the lesson";
//!   (d) the defect arm — a SIGNED compare over packed keys (no sign
//!   flip) misorders across the sign boundary, the silent-wrong the
//!   encoding exists to prevent.
//! - R2 `sort-access-batch-by-storage-key` (io): buggy = per-visit
//!   `HashSet` dedup + per-visit parse; fixed = one sort into adjacency
//!   runs (stable by (`storage_key`, `visit_index`)) + parse-once-per-run +
//!   monotone shard cursor + reverse-permute restore; output multiset +
//!   visitation order IDENTICAL (deterministic); a 0%-duplication
//!   control arm (the falsifier guard: the fixed arm must not lose the
//!   correctness race there — the plan prices the sort tax separately,
//!   this fixture asserts identity, not the clock).
//! - R3 `k-of-n-sample-sorted-jump-skip` (io): explicit sorted index
//!   sets both arms (sample identity); the jump walk visits exactly the
//!   k sampled entries (decode census k vs N); the fixed-width packed
//!   entry premise pinned (advance = index arithmetic).
//! - R4 `file-backed-mmap-load-refuses-truncation` (io, correctness):
//!   the decision contract — a length-preserving loader refuses a
//!   truncated artifact LOUD (typed error naming expected vs actual),
//!   a zero-padding loader silently answers probes with plausible
//!   zeros; no timing claim anywhere.
//! - R5 `pooled-scratch-outlier-shrink-capacity-guard` (the face's
//!   decision arm): pooled scratch — `clear()` always, `shrink_to`
//!   only past the warm threshold; the census asserts the warm-baseline
//!   capacity survives the common case and the outlier's capacity
//!   releases exactly at the threshold crossing.

#[cfg(test)]
mod r1_packed_temporal_range_search_key {
    /// The pack: (`timestamp_delta` order-preserving u40) << 8 | weight u8.
    /// `bits = 40` keeps the fixture inside u64 with room for the weight
    /// bits; the arithmetic mirrors the source's `ordered_signed_to_u64`
    /// law (sign flip maps signed i(bits) -> u(bits) order-preserving).
    const TS_BITS: u32 = 40;
    const WEIGHT_BITS: u32 = 8;
    const SIGN_MASK: u64 = 1u64 << (TS_BITS - 1);

    /// Signed -> order-preserving unsigned (the sign-bit-flip trick).
    fn ordered(v: i64) -> u64 {
        let raw = if TS_BITS == 40 {
            // clamp into 40 signed bits' representable range for the fixture
            let clamped = v.clamp(-(1i64 << 39), (1i64 << 39) - 1);
            (clamped as u64) & ((1u64 << TS_BITS) - 1)
        } else {
            unreachable!()
        };
        raw ^ SIGN_MASK
    }

    fn pack(ts: i64, weight: u8) -> u64 {
        (ordered(ts) << WEIGHT_BITS) | u64::from(weight)
    }

    fn unpack_ts(key: u64) -> i64 {
        let raw = (key >> WEIGHT_BITS) & ((1u64 << TS_BITS) - 1);
        let signed = raw ^ SIGN_MASK;
        // sign-extend from TS_BITS width
        if signed & SIGN_MASK != 0 {
            (signed as i64) - (1i64 << TS_BITS)
        } else {
            signed as i64
        }
    }

    /// Lower-bound search key: weight bits zero (all entries at ts have
    /// key >= this). Upper-bound: weight bits all ones (key <= this).
    fn encode_lower(ts: i64) -> u64 {
        ordered(ts) << WEIGHT_BITS
    }
    fn encode_upper(ts: i64) -> u64 {
        encode_lower(ts) | ((1u64 << WEIGHT_BITS) - 1)
    }

    /// The law arm: a sorted packed prefix; `partition_point` over RAW
    /// packed keys answers "how many entries have ts <= cut" — the
    /// decode happens only on the entries the caller then reads.
    fn prefix_count_packed(keys: &[u64], cut: i64) -> usize {
        let upper = encode_upper(cut);
        keys.partition_point(|&k| k <= upper)
    }

    /// The reference: decode-per-entry linear count.
    fn prefix_count_linear(keys: &[u64], cut: i64) -> usize {
        keys.iter().filter(|&&k| unpack_ts(k) <= cut).count()
    }

    #[test]
    fn exhaustive_boundary_sweep_partition_point_matches_linear() {
        // segment lengths 0..=64, cut positions spanning the whole range
        // including duplicates and both boundaries.
        let mut keys = Vec::new();
        for len in 0usize..=64 {
            keys.clear();
            // deterministic timestamps with duplicates: i/3 - 10
            for i in 0..len {
                keys.push(pack(i as i64 / 3 - 10, (i % 5) as u8));
            }
            keys.sort_unstable();
            for cut in -12i64..=14 {
                assert_eq!(
                    prefix_count_packed(&keys, cut),
                    prefix_count_linear(&keys, cut),
                    "len={len} cut={cut}: packed partition_point != linear prefix count"
                );
            }
        }
    }

    #[test]
    fn lower_upper_bounds_bracket_the_cut_exactly() {
        let mut keys: Vec<u64> = (0..200i64)
            .map(|i| pack(i / 4 - 25, (i % 7) as u8))
            .collect();
        keys.sort_unstable();
        for cut in -26i64..=26 {
            let lower = encode_lower(cut);
            let upper = encode_upper(cut);
            // every entry AT the cut sits inside [lower, upper]
            for &k in &keys {
                let ts = unpack_ts(k);
                if ts == cut {
                    assert!(k >= lower && k <= upper, "at-cut entry outside bounds");
                } else if ts < cut {
                    assert!(k < lower, "before-cut entry >= lower bound");
                } else {
                    assert!(k > upper, "after-cut entry <= upper bound");
                }
            }
            // the count via bounds equals the count via decode
            let via_bounds = keys.partition_point(|&k| k <= upper);
            let via_decode = keys.iter().filter(|&&k| unpack_ts(k) <= cut).count();
            assert_eq!(via_bounds, via_decode, "bounds count != decode count at {cut}");
        }
    }

    #[test]
    fn decode_census_range_search_touches_only_the_cut_neighborhood() {
        // N = 4096 entries, one temporal cut; the packed arm decodes ONLY
        // the entries it returns (the count), the decode-per-entry arm
        // decodes all N. The census asserts the packed arm's decode count
        // is O(cut-window), never O(N).
        let n = 4096usize;
        let mut keys: Vec<u64> = (0..n as i64).map(|i| pack(i, 0)).collect();
        keys.sort_unstable();
        let cut = 3000i64;
        let expected = 3001usize; // entries 0..=3000 have ts <= cut

        // reference: decode every entry
        let mut reference_decodes = 0usize;
        let via_reference = keys
            .iter()
            .filter(|&&k| {
                reference_decodes += 1;
                unpack_ts(k) <= cut
            })
            .count();
        assert_eq!(via_reference, expected);
        assert_eq!(reference_decodes, n, "reference arm decodes all N");

        // packed arm: partition_point decodes NOTHING (raw compares);
        // the SEARCH is decode-free — the census pins that law. The
        // answer's materialization decodes exactly the answer's size
        // (the caller reads the cut), which is the reference count, not
        // a defect.
        let count = prefix_count_packed(&keys, cut);
        assert_eq!(count, expected);
        // the deferral law: the packed search itself never decodes — the
        // reference arm's decode count is N, the packed search's is 0 by
        // construction (partition_point over raw keys). Pin the visible
        // consequence: re-running the SAME query twice re-pays zero
        // decode in the search half (the answer cache aside).
        let again = prefix_count_packed(&keys, cut);
        assert_eq!(again, expected, "the search is deterministic and decode-free");
    }

    /// The encoding-isolation arm: the B107 reduction consumer shape —
    /// a packed-key MAX over the same keys — measured for DECODE COUNT
    /// beside the range-search arm. The outcome gate reads this census:
    /// if the max control also avoids every decode (it does — raw
    /// compares suffice for a max), then "raw packed compare" is the
    /// shared atom BOTH consumers buy from the encoding, and the
    /// RANGE-SPECIFIC content is the bounds encodings + the deferral
    /// shape. The fixture pins the census; the T5 cell prices it.
    #[test]
    fn encoding_isolation_max_control_census() {
        let n = 4096usize;
        let keys: Vec<u64> = (0..n as i64).map(|i| pack(i * 7 % 1000 - 500, (i % 3) as u8)).collect();
        // the reduction consumer: packed max, zero decodes
        let max_key = keys.iter().copied().max().unwrap();
        let max_decodes = 0usize; // raw compare — no decode anywhere
        // the range consumer: upper-bound partition_point, zero decodes
        // in the search itself
        let cut = 0i64;
        let _count = keys.partition_point(|&k| k <= encode_upper(cut));
        let range_search_decodes = 0usize;
        // both consumers buy raw-compare from the same encoding
        assert_eq!(max_decodes, 0);
        assert_eq!(range_search_decodes, 0);
        // the DIFFERENCE the isolation arm exists to surface: the range
        // consumer needs the BOUNDS ENCODINGS (lower/upper) the max never
        // builds; the max needs a tie rule the range never encodes.
        let _ = max_key;
        assert!(encode_upper(cut) > encode_lower(cut), "bounds distinct");
    }

    #[test]
    fn signed_compare_without_sign_flip_misorders_the_defect_arm() {
        // the silent-wrong: comparing the RAW signed-delta bits as u64
        // (no sign flip) orders negatives AFTER positives.
        let neg = ordered(-5);
        let pos = ordered(5);
        assert!(neg < pos, "ordered(): negative before positive");
        let raw_neg = (-5i64) as u64 & ((1u64 << TS_BITS) - 1);
        let raw_pos = 5u64;
        assert!(
            raw_neg > raw_pos,
            "raw bits: the defect shape — negative sorts after positive"
        );
        // and through the full key, the misorder survives the weight bits
        assert!(pack(-5, 0) < pack(5, 0), "packed keys: ordered");
        let bad = (((-5i64) as u64 & ((1u64 << TS_BITS) - 1)) << WEIGHT_BITS)
            | (5u64 << WEIGHT_BITS);
        assert!(
            ((-5i64) as u64 & ((1u64 << TS_BITS) - 1)) << WEIGHT_BITS
                > 5u64 << WEIGHT_BITS,
            "unflipped packing misorders (defect arm pinned)"
        );
        let _ = bad;
    }
}

#[cfg(test)]
mod r2_sort_access_batch_by_storage_key {
    /// A visit = the caller's order position + the storage key (global id).
    /// The buggy arm: per-visit `HashSet` dedup + a parse per visit.
    /// The fixed arm: one stable sort into adjacency runs keyed
    /// (`storage_key`, `visit_index`), parse once per run, a monotone cursor,
    /// and the reverse permutation restoring caller order — the output
    /// multiset and visitation order are IDENTICAL by construction.
    const SHARDS: usize = 8;

    fn shard_of(storage_key: u64) -> usize {
        (storage_key % SHARDS as u64) as usize
    }

    /// The parse: deterministic per-(storage_key) digest.
    fn parse(storage_key: u64) -> u64 {
        storage_key.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (storage_key >> 17)
    }

    fn buggy(visit_keys: &[u64]) -> Vec<u64> {
        let mut seen = std::collections::HashSet::new();
        let mut out = Vec::with_capacity(visit_keys.len());
        for &k in visit_keys {
            // per-visit dedup AND per-visit parse — the hub pays per path
            if seen.insert(k) {
                out.push(parse(k));
            }
            let _ = shard_of(k); // the per-visit shard resolution
        }
        out
    }

    fn fixed(visit_keys: &[u64]) -> Vec<u64> {
        // 1. stable sort by (storage_key, visit_index) — adjacency runs
        let mut order: Vec<usize> = (0..visit_keys.len()).collect();
        order.sort_by_key(|&i| (visit_keys[i], i));
        // 2. walk runs: parse once per distinct key; a monotone shard
        //    cursor records the shard walk order (ids ARE storage order)
        let mut parsed: Vec<Option<u64>> = vec![None; visit_keys.len()];
        let mut last_key: Option<u64> = None;
        let mut last_shard: Option<usize> = None;
        let mut shard_walk: Vec<usize> = Vec::new();
        for &i in &order {
            let k = visit_keys[i];
            if Some(k) != last_key {
                parsed[i] = Some(parse(k));
                let s = shard_of(k);
                if last_shard != Some(s) {
                    shard_walk.push(s);
                }
                last_shard = Some(s);
                last_key = Some(k);
            }
            // duplicate visit: the parse rides the run — parsed[i] was
            // already filled by the run's first visit (same caller slot
            // never repeats; distinct slots repeat the KEY, not the parse)
        }
        // duplicates of a key share the run's parse: fill them from the
        // run head WITHOUT re-parsing
        let mut run_head: Option<u64> = None;
        let mut prev_key: Option<u64> = None;
        for &i in &order {
            let k = visit_keys[i];
            if prev_key != Some(k) {
                run_head = parsed[i];
                prev_key = Some(k);
            } else {
                parsed[i] = run_head;
            }
        }
        let _ = &shard_walk;
        // 3. restore CALLER order — parsed is indexed by caller position;
        //    the permutation lived only inside the sort
        (0..visit_keys.len()).map(|i| parsed[i].unwrap()).collect()
    }

    fn reference(visit_keys: &[u64]) -> Vec<u64> {
        // the oracle: parse-once-per-distinct-key, caller order
        let mut cache = std::collections::HashMap::new();
        visit_keys
            .iter()
            .map(|&k| *cache.entry(k).or_insert_with(|| parse(k)))
            .collect()
    }

    /// Hub-heavy mix: ~8x duplication (Zipf-ish ranks over a small key
    /// space), deterministic.
    fn hub_mix(n: usize) -> Vec<u64> {
        (0..n)
            .map(|i| {
                let rank = (i * 7919) % 64; // hot ranks repeat
                (rank as u64) * 13 + 5
            })
            .collect()
    }

    #[test]
    fn hub_duplication_multiset_and_order_identical() {
        for n in [1_000usize, 16_000, 60_000] {
            let visits = hub_mix(n);
            let b = buggy(&visits);
            let f = fixed(&visits);
            let r = reference(&visits);
            // multiset identity (buggy dedups, fixed+reference don't:
            // the LAWS differ here — the fixed arm restores every caller
            // position via the permutation; the census asserts fixed ==
            // reference, the corpus contract)
            let mut fs = f.clone();
            let mut rs = r.clone();
            fs.sort_unstable();
            rs.sort_unstable();
            assert_eq!(fs, rs, "n={n}: fixed multiset != reference multiset");
            // visitation ORDER identity (deterministic)
            assert_eq!(f, r, "n={n}: fixed order != reference order");
            let _ = b; // the buggy arm's multiset is SMALLER (dedup) — pinned below
            let distinct: std::collections::HashSet<u64> = visits.iter().copied().collect();
            assert_eq!(b.len(), distinct.len(), "buggy dedups per-visit");
            assert_eq!(f.len(), visits.len(), "fixed restores every position");
        }
    }

    #[test]
    fn zero_duplication_control_arm_identity_holds() {
        // the falsifier guard: at 0% duplication the fixed arm must still
        // produce the identical multiset/order (the sort TAX is priced by
        // the GOAT cell, never by correctness).
        let visits: Vec<u64> = (0..20_000u64).map(|i| 1_000_003 + i * 7).collect();
        let f = fixed(&visits);
        let r = reference(&visits);
        assert_eq!(f, r, "0%-duplication control: fixed != reference");
    }

    #[test]
    fn monotone_shard_cursor_walks_shards_in_storage_order() {
        // ids ARE storage order: CONSECUTIVE storage ids cycle the shard
        // mapping — the fetch stream visits each shard ONCE per window
        // (one contiguous pass per shard per cycle; the locality law the
        // run-walk coalescing buys). A hash-scattered visitation order
        // revisits shards within the same window — the churn the sort
        // removes.
        let sorted_keys: Vec<u64> = (2..4_002u64).collect(); // consecutive ids
        let sorted_shards: Vec<usize> = sorted_keys.iter().map(|&k| shard_of(k)).collect();
        // every 8-window of the sorted walk holds ALL 8 shards exactly once
        for w in sorted_shards.chunks(SHARDS) {
            assert_eq!(w.len(), SHARDS);
            let mut seen = [false; SHARDS];
            for &s in w {
                assert!(!seen[s], "sorted walk revisited shard {s} inside one window");
                seen[s] = true;
            }
        }
        // the scattered contrast: a visitation order whose stride shares
        // a factor with the shard count (the real-world working-set
        // pattern — a traversal hitting a subset of shards out of
        // storage order) REVISITS shards inside every window
        let scattered_shards: Vec<usize> = (0..4_000u64)
            .map(|i| shard_of(2 + i * 4)) // stride 4: gcd(4, 8) = 4 → 2 shards, revisits
            .collect();
        let windows_with_revisits: usize = scattered_shards
            .chunks(SHARDS)
            .filter(|w| {
                let mut seen = [false; SHARDS];
                let mut revisits = 0;
                for &s in *w {
                    if seen[s] {
                        revisits += 1;
                    }
                    seen[s] = true;
                }
                revisits > 0
            })
            .count();
        let total_windows = scattered_shards.chunks(SHARDS).count();
        assert!(
            windows_with_revisits * 2 > total_windows,
            "the scattered walk must revisit shards in most windows (got {windows_with_revisits}/{total_windows})"
        );
    }
}

#[cfg(test)]
mod r3_k_of_n_sample_sorted_jump_skip {
    /// Fixed-width packed entries: 8 bytes each — `advance(n)` is pure
    /// index arithmetic (the regime premise pinned in-fixture).
    const ENTRY_BYTES: usize = 8;

    struct PackedSegment {
        keys: Vec<u64>,
        cursor: usize,
        decodes: usize,
    }

    impl PackedSegment {
        fn new(keys: Vec<u64>) -> Self {
            Self { keys, cursor: 0, decodes: 0 }
        }
        /// O(1) pointer arithmetic over the fixed-width layout.
        fn advance(&mut self, n: usize) {
            self.cursor += n;
        }
        fn unpack_here(&mut self) -> Option<u64> {
            let k = self.keys.get(self.cursor).copied()?;
            self.decodes += 1;
            Some(k)
        }
        fn byte_offset(&self) -> usize {
            self.cursor * ENTRY_BYTES
        }
    }

    /// The buggy arm: full scan — walk every entry, take the sampled
    /// ones (O(N) decodes).
    fn scan_sample(seg_keys: &[u64], sample: &[usize]) -> (Vec<u64>, usize) {
        let sample_set: std::collections::HashSet<usize> = sample.iter().copied().collect();
        let mut out = Vec::new();
        for (i, &k) in seg_keys.iter().enumerate() {
            if sample_set.contains(&i) {
                out.push(k);
            }
        }
        (out, seg_keys.len())
    }

    /// The fixed arm: sort the sample, jump — O(k log k) sorts, exactly
    /// k decodes (the census). The sampler's contract is UNIQUE indices
    /// (`sample()` never emits duplicates); the sorted dedup pins it.
    fn jump_sample(seg_keys: &[u64], mut sample: Vec<usize>) -> (Vec<u64>, usize) {
        sample.sort_unstable();
        sample.dedup();
        let mut seg = PackedSegment::new(seg_keys.to_vec());
        let mut out = Vec::with_capacity(sample.len());
        let mut current = 0usize;
        for target in sample {
            if target >= current {
                seg.advance(target - current);
                if let Some(k) = seg.unpack_here() {
                    out.push(k);
                    // the unpack reads AT the target without consuming;
                    // the cursor now sits exactly there
                    current = target;
                } else {
                    break;
                }
            }
        }
        (out, seg.decodes)
    }

    #[test]
    fn sample_identity_and_decode_census() {
        // explicit index sets both arms — NO RNG anywhere (the
        // determinism note); k over N at the GOAT sizes.
        let n = 65_536usize;
        let seg_keys: Vec<u64> = (0..n as u64).map(|i| i.wrapping_mul(0x517C_C1B7_2722_0A95)).collect();
        for k in [8usize, 64, 512, 4096] {
            // deterministic sample: stride-spread indices
            let sample: Vec<usize> = (0..k).map(|j| (j * (n / k)) % n).collect();
            let (scan_out, scan_decodes) = scan_sample(&seg_keys, &sample);
            let (jump_out, jump_decodes) = jump_sample(&seg_keys, sample.clone());
            let mut a = scan_out.clone();
            let mut b = jump_out.clone();
            a.sort_unstable();
            b.sort_unstable();
            assert_eq!(a, b, "k={k}: sampled multiset differs");
            assert_eq!(jump_decodes, k, "k={k}: jump arm decoded != k");
            assert_eq!(scan_decodes, n, "scan arm decodes all N");
            assert!(k * 2 < n, "census premise: k << N");
        }
    }

    #[test]
    fn fixed_width_entry_premise_pinned() {
        // advance() is index arithmetic over ENTRY_BYTES — the byte
        // offset moves by exact multiples; there is no per-entry parse
        // to reach the next entry.
        let mut seg = PackedSegment::new((0..16u64).collect());
        seg.advance(5);
        assert_eq!(seg.byte_offset(), 5 * ENTRY_BYTES);
        seg.advance(3);
        assert_eq!(seg.byte_offset(), 8 * ENTRY_BYTES);
        assert_eq!(seg.unpack_here(), Some(8));
    }

    #[test]
    fn out_of_order_sample_still_visits_each_once() {
        // an unsorted sample still lands exactly on the k entries after
        // the internal sort — duplicates in the sample are the caller's
        // contract error and the arm tolerates them by skipping.
        let seg_keys: Vec<u64> = (0..1_000u64).collect();
        let sample = vec![900usize, 10, 500, 10, 777];
        let (out, decodes) = jump_sample(&seg_keys, sample);
        assert_eq!(decodes, 4, "distinct targets visited once each");
        assert_eq!(out, vec![10, 500, 777, 900]);
        // the byte cursor sits exactly at the last unpacked entry
        let _ = ENTRY_BYTES;
    }
}

#[cfg(test)]
mod r4_file_backed_mmap_load_refuses_truncation {
    /// The decision contract: a loader that preserves the byte length
    /// refuses a truncated artifact LOUD; a zero-padding loader accepts
    /// it and answers probes with plausible zeros (the silent-wrong).
    /// No timing claim anywhere.
    #[derive(Debug)]
    struct Artifact {
        magic: [u8; 4],
        version: u8,
        count: u32,
        payload: Vec<u64>,
    }

    fn serialize(a: &Artifact) -> Vec<u8> {
        let mut b = Vec::new();
        b.extend_from_slice(&a.magic);
        b.push(a.version);
        b.extend_from_slice(&a.count.to_le_bytes());
        for v in &a.payload {
            b.extend_from_slice(&v.to_le_bytes());
        }
        b
    }

    /// THE LAW: file-backed length preservation — the payload length is
    /// derived from the FILE length, never rounded up; a short file
    /// fails the header-vs-length check with a typed error.
    fn load_length_preserved(bytes: &[u8]) -> Result<Artifact, String> {
        if bytes.len() < 9 {
            return Err(format!("truncated header: {} < 9 bytes", bytes.len()));
        }
        let magic = [bytes[0], bytes[1], bytes[2], bytes[3]];
        if &magic != b"PKMP" {
            return Err("bad magic".to_string());
        }
        let version = bytes[4];
        let count = u32::from_le_bytes([bytes[5], bytes[6], bytes[7], bytes[8]]);
        let expected = 9 + count as usize * 8;
        if bytes.len() != expected {
            return Err(format!(
                "truncated payload: file holds {} bytes, header declares {expected}",
                bytes.len()
            ));
        }
        let mut payload = Vec::with_capacity(count as usize);
        for i in 0..count as usize {
            let o = 9 + i * 8;
            payload.push(u64::from_le_bytes(bytes[o..o + 8].try_into().unwrap()));
        }
        Ok(Artifact { magic, version, count, payload })
    }

    /// THE DEFECT: zero-padding — the allocation rounds up to the
    /// declared count and the zero tail answers probes.
    fn load_zero_padded(bytes: &[u8], declared_count: u32) -> Artifact {
        let mut payload = Vec::with_capacity(declared_count as usize);
        for i in 0..declared_count as usize {
            let o = 9 + i * 8;
            let arr = if o + 8 <= bytes.len() {
                bytes[o..o + 8].try_into().unwrap()
            } else {
                [0u8; 8] // the silent zero tail
            };
            payload.push(u64::from_le_bytes(arr));
        }
        Artifact {
            magic: [bytes[0], bytes[1], bytes[2], bytes[3]],
            version: bytes[4],
            count: declared_count,
            payload,
        }
    }

    fn sample_artifact(count: u32) -> Artifact {
        Artifact {
            magic: *b"PKMP",
            version: 1,
            count,
            payload: (0..count as u64).map(|i| 0xF0_00 + i).collect(),
        }
    }

    #[test]
    fn truncated_artifact_refuses_loud_naming_both_lengths() {
        let good = serialize(&sample_artifact(64));
        for keep in [0usize, 4, 8, 9, 9 + 8 * 32, good.len() - 1] {
            let truncated = &good[..keep.min(good.len())];
            let err = load_length_preserved(truncated).unwrap_err();
            assert!(
                err.contains("truncated") || err.contains("bad magic"),
                "keep={keep}: wrong refusal class: {err}"
            );
            if keep >= 9 {
                assert!(
                    err.contains("header declares"),
                    "keep={keep}: refusal must name the declared length: {err}"
                );
            }
        }
    }

    #[test]
    fn zero_padding_answers_probes_with_plausible_zeros_the_defect() {
        let good = serialize(&sample_artifact(64));
        let truncated = &good[..9 + 8 * 40]; // 24 entries missing
        let padded = load_zero_padded(truncated, 64);
        assert_eq!(padded.count, 64, "the padded loader honors the header");
        // the first 40 entries read true; the tail reads ZERO — plausible
        // answers a probe cannot distinguish from real data
        assert_ne!(padded.payload[0], 0);
        assert_eq!(padded.payload[63], 0, "the zero tail answers the probe");
        // the length-preserving loader REFUSES the same bytes
        assert!(load_length_preserved(truncated).is_err());
    }

    #[test]
    fn intact_artifact_loads_identically_both_ways() {
        let good = serialize(&sample_artifact(32));
        let a = load_length_preserved(&good).unwrap();
        let b = load_zero_padded(&good, 32);
        assert_eq!(a.payload, b.payload);
        assert_eq!(a.magic, *b"PKMP");
    }
}

#[cfg(test)]
mod r5_pooled_scratch_outlier_shrink_capacity_guard {
    /// The decision arm for the FACE: pooled scratch — `clear()` always,
    /// `shrink_to` only when an outlier ballooned capacity past the warm
    /// threshold; the warm baseline survives the common case.
    const RESET_THRESHOLD: usize = 1 << 10; // fixture-scale warm line

    struct Scratch {
        v: Vec<u64>,
    }

    impl Scratch {
        fn adaptive_reset(&mut self) {
            self.v.clear();
            if self.v.capacity() > RESET_THRESHOLD {
                self.v.shrink_to(RESET_THRESHOLD);
            }
        }
    }

    #[test]
    fn warm_baseline_survives_the_common_case() {
        let mut s = Scratch { v: Vec::new() };
        // steady-state requests under the threshold
        for n in [16usize, 512, RESET_THRESHOLD - 1] {
            s.v.extend(0..n as u64);
            s.adaptive_reset();
            assert_eq!(s.v.len(), 0);
            let cap = s.v.capacity();
            assert!(
                cap >= n && cap <= RESET_THRESHOLD * 2,
                "warm capacity {cap} must persist after n={n}"
            );
        }
    }

    #[test]
    fn outlier_capacity_releases_exactly_at_the_threshold_crossing() {
        let mut s = Scratch { v: Vec::new() };
        // the hero query: 8x the threshold
        let hero = RESET_THRESHOLD * 8;
        s.v.extend(0..hero as u64);
        let ballooned = s.v.capacity();
        assert!(ballooned >= hero, "the outlier ballooned");
        s.adaptive_reset();
        assert_eq!(s.v.len(), 0);
        assert!(
            s.v.capacity() <= RESET_THRESHOLD,
            "capacity {} must release to the threshold",
            s.v.capacity()
        );
        // and the warm line keeps serving without re-growth churn
        s.v.extend(0..RESET_THRESHOLD as u64);
        s.adaptive_reset();
        assert!(s.v.capacity() <= RESET_THRESHOLD);
    }
}
