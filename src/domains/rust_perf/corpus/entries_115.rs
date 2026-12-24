//! Entries slice — Batch 431 (2026-12-01): the kumo-engine diskgraph
//! transcription (Plan 424, Research 456). FOUR own `rust_perf` rules
//! from NVIDIA/kumo-engine @
//! `f4a29e4492ce282da300f9e02f822d440e8171b2` (Apache-2.0; pin-is-ancestor
//! verified at the batch T0 re-clone 2026-12-01 — the tip `fe82791a` moved
//! but ZERO `packages/diskgraph` commits lie between pin and tip, every
//! quote re-verified at the working tree; 260+ commits, NVIDIA-backed,
//! "currently not accepting contributions" — decision content throughout,
//! the outbound-PR lane MOOT by the README's own words).
//!
//! The source is a 15-crate Rust serving core (`packages/diskgraph/`)
//! under a Python-first ML monorepo: mmap'd newest-first adjacency
//! segments, MPH pk→id maps, packed temporal sort keys, a multi-hop
//! sampler. Route: `rust_perf` (io / arithmetic / allocation / layout) —
//! NOT `kernel_opt` (host-side data infrastructure; the GPU training half
//! is Python/PyTorch).
//!
//! - R1 `packed-temporal-range-search-key` (arithmetic, BENCHABLE —
//!   the T5 outcome gate read the rule-with-cite branch: the GOAT cell's
//!   raw-scan control showed packed binary search beating a decode-free
//!   raw scan by 14x-1400x, so the lesson is the RANGE-SEARCH consumer
//!   (bounds encoding + `partition_point`), not the encoding alone).
//! - R2 `sort-access-batch-by-storage-key` (io, suggestion-only
//!   NotBenchable-by-domain — the falsifier fired honestly: the ALU-cost
//!   Rust proxy measured the sort+restore arm 2-3.4x SLOWER on the hub
//!   mix; the law's win condition is parse-cost-dominated io, the
//!   regime gate hardened per the plan's own clause).
//! - R3 `k-of-n-sample-sorted-jump-skip` (io, suggestion-only
//!   `NotBenchable` — wall secondary per the plan; the census is the
//!   decision content, the measured wall disclosed).
//! - R4 `file-backed-mmap-load-refuses-truncation` (io, suggestion-only,
//!   correctness axis — the silent-wrong class).
//!
//! R5 lands as the F-R5 FACE on `bounded-batch-buffer-pool` (`entries_06`);
//! R6 lands as the F-R6 FACE on the dist domain's
//! `cli-panic-unwind-tables` (the exit-code-classification rationale —
//! the dedup found the knob already advised; the second axis is the
//! rationale, not a new rule). F1-F4 land on their hosts in the same
//! landing commit (count-neutral).
//!
//! GOAT cells (measured 2026-12-01 amo, release, interleaved-A/B
//! medians, PROVENANCE power=AC Power load=0.54 swap=6804.25M
//! canary=skipped powermode=0(auto) ane=ok; concurrent consumers
//! disclosed: the riir-ai i1263 dist tail (GPU) + the sibling i066-jdi
//! laya harness (CPU) — CPU-only integer cells, interleaved pairs absorb
//! shared load; the harness lives at `.plans/b431_g2_preflight.rs`):
//! - R1: 55.2x / 566.9x / 4899.8x (packed range-search vs
//!   decode-per-entry at 1K/16K/262K); the G3 raw-scan control: packed
//!   beats a decode-free linear scan 13.7x / 145.7x / 1399.3x — the
//!   outcome gate fires RULE-WITH-CITE.
//! - R2: buggy/sorted = 0.506x (16K hub) / 0.295x (262K hub) / 29.1x at
//!   0% duplication — the sort tax inverts the ALU proxy; regime
//!   hardened to parse-cost-dominated io (the source's disk-segment
//!   premise).
//! - R3: jump vs full scan 1787x (n=262K, k=512); decode census k vs N
//!   pinned in the fixture.
//!
//! Fixtures: `corpus/fixtures/b431_perf_fixtures.rs` — 16/16 standalone
//! (rustc --edition 2021 --test) debug AND -O, zero warnings; the gate
//! caught seven authoring defects pre-entry (the cursor-consume
//! divergence, the sorted-order-instead-of-caller restore, the wrong
//! shard-cycle premise, the answer-materialization misread, two false
//! scatter contrasts).
//!
//! Round-1 verdict correction carried (session 1aa1bf22): R1's encoding
//! half is OWNED kernel-side (`packed-total-order-multi-field-argmax`
//! `gpu_20`, B107 + its sign-flip rider family B111/B293/B333) — R1 demoted
//! A−→B+ co-lead pre-staging, renamed from `order-preserving-packed-
//! sort-key`; the T0 re-dedup ADDED the rust_perf-side cousin
//! (`order-preserving-inline-key-encoding` `entries_52`, Batch 298, bbtree
//! — the comparison-window law whose FIXTURE machinery carries the same
//! sign-flip atom; cite-not-ride, the R1 rule's cite block names it).
use crate::domains::rust_perf::PerfRule;

/// Data table, not logic — grows with distillation batches.
#[cfg(feature = "rust_perf_bench")]
use crate::domains::rust_perf::bench::BenchSpec;

/// Data table, not logic — grows with distillation batches.
#[cfg(feature = "rust_perf_bench")]
fn packed_range_search_bench_spec() -> BenchSpec {
    BenchSpec {
        sizes: vec![1_000, 16_000, 262_144],
        harness: r#"
// R1 harness: packed range-search vs decode-per-entry. The packed arm
// signs the timestamp order-preserving (`raw ^ (1<<(bits-1))`), packs
// (ts_u40 << 8) | weight_u8, and answers every cut with ONE raw-key
// partition_point; the decode arm decodes EVERY entry it compares.
const TS_BITS: u32 = 40;
const WEIGHT_BITS: u32 = 8;
const SIGN_MASK: u64 = 1u64 << (TS_BITS - 1);

#[inline]
fn ordered(v: i64) -> u64 {
    let clamped = v.clamp(-(1i64 << 39), (1i64 << 39) - 1);
    ((clamped as u64) & ((1u64 << TS_BITS) - 1)) ^ SIGN_MASK
}
#[inline]
fn pack(ts: i64, weight: u8) -> u64 {
    (ordered(ts) << WEIGHT_BITS) | weight as u64
}
#[inline]
fn unpack_ts(key: u64) -> i64 {
    let raw = (key >> WEIGHT_BITS) & ((1u64 << TS_BITS) - 1);
    let signed = raw ^ SIGN_MASK;
    if signed & SIGN_MASK != 0 {
        (signed as i64) - (1i64 << TS_BITS)
    } else {
        signed as i64
    }
}
#[inline]
fn encode_upper(ts: i64) -> u64 {
    (ordered(ts) << WEIGHT_BITS) | ((1u64 << WEIGHT_BITS) - 1)
}

pub fn make_input(n: usize) -> Vec<u64> {
    // the temporal segment: duplicated timestamps (i/3), weights cycling
    let mut keys: Vec<u64> = (0..n as i64)
        .map(|i| pack(i / 3 - (n as i64 / 6), (i % 5) as u8))
        .collect();
    keys.sort_unstable();
    keys
}

pub fn run_buggy(keys: &[u64]) {
    // decode-per-entry: every comparison pays the unpack
    let mut acc = 0usize;
    for j in 0..64 {
        let cut = (j as i64 - 32) * (keys.len() as i64 / 40);
        acc += keys.iter().filter(|&&k| unpack_ts(k) <= cut).count();
    }
    std::hint::black_box(acc);
}

pub fn run_fixed(keys: &[u64]) {
    // packed range-search: one raw-key partition_point per cut
    let mut acc = 0usize;
    for j in 0..64 {
        let cut = (j as i64 - 32) * (keys.len() as i64 / 40);
        acc += keys.partition_point(|&k| k <= encode_upper(cut));
    }
    std::hint::black_box(acc);
}
"#
        .to_string(),
    }
}

#[allow(clippy::too_many_lines)]
pub(super) fn entries() -> Vec<PerfRule> {
    vec![
        // ── R1: the packed temporal range-search key (arithmetic) ──────
        PerfRule {
            rule_id: "packed-temporal-range-search-key".to_string(),
            name: "for range search over a sorted temporal prefix, pack each record's signed timestamp into an order-preserving unsigned key (the sign-bit flip `value ^ (1<<(bits-1))` maps signed order to unsigned order) with the residual weight bits packed LOW, then answer every temporal cut with ONE raw-key binary search: `encode_lower` (weight bits 0) and `encode_upper` (weight bits all ones) bracket the cut exactly, `partition_point` runs over the RAW packed keys — no decode anywhere in the search — and the decode is deferred to the boundary where the caller materializes the answer's records".to_string(),
            category: "arithmetic".to_string(),
            buggy_code: r#"//! ANTI-PATTERN: a temporal filter over a sorted segment that decodes
//! every record it compares — the per-compare unpack multiplies the
//! search cost by the decode cost, and the compare cannot use the raw
//! bytes because the signed bits misorder across the sign boundary
//! (negative deltas sort AFTER positives as raw unsigned).
//!
//! ORIGINAL machinery (never source paste); the law it demonstrates is
//! cited to kumo-engine in the rule's context_notes.

/// a packed record: raw signed-delta bits (NO sign flip — the defect)
/// in the high 40 bits, weight in the low 8.
#[derive(Clone, Copy)]
pub struct RawRecord(pub u64);

/// the decode: sign-extend + anchor arithmetic per comparison
#[inline]
fn decode_ts(rec: RawRecord) -> i64 {
    let raw = rec.0 >> 8;
    // the raw bits are the signed delta's two's complement truncated —
    // every compare pays this reconstruction
    let sign_extended = ((raw << 24) as i64) >> 24;
    sign_extended
}

/// the filter: linear walk, decode per record
pub fn count_at_or_before(records: &[RawRecord], cut: i64) -> usize {
    records
        .iter()
        .take_while(|r| decode_ts(**r) <= cut)
        .count()
}

/// the bounds are DERIVED per cut by decoding a probe record
pub fn find_cut(records: &[RawRecord], cut: i64) -> usize {
    let mut lo = 0usize;
    let mut hi = records.len();
    while lo < hi {
        let mid = (lo + hi) / 2;
        if decode_ts(records[mid]) <= cut {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    lo
}
"#
            .to_string(),
            fixed_code: r#"//! THE LAW: sign-flip once at pack time, then raw packed compares —
//! `value ^ (1<<(bits-1))` maps signed i(bits) order onto unsigned
//! order, so the packed keys sort correctly AS INTEGERS and every cut
//! is one `partition_point` with zero decodes; lower/upper bound keys
//! (weight bits 0 / all-ones) bracket the cut exactly; decode happens
//! only on the materialized answer.

/// the order-preserving pack: signed delta -> unsigned, weight low
#[inline]
pub fn pack_key(ts: i64, weight: u8) -> u64 {
    let ts_bits: u32 = 40;
    let raw = ((ts as u64) & ((1u64 << ts_bits) - 1)) ^ (1u64 << (ts_bits - 1));
    (raw << 8) | weight as u64
}

/// the bound keys: weight bits 0 (>=) / all ones (<=)
#[inline]
pub fn encode_lower(ts: i64) -> u64 {
    pack_key(ts, 0) & !0xFF
}
#[inline]
pub fn encode_upper(ts: i64) -> u64 {
    pack_key(ts, 0) | 0xFF
}

/// the cut: ONE raw-key binary search — the search never decodes
pub fn count_at_or_before_packed(keys: &[u64], cut: i64) -> usize {
    keys.partition_point(|&k| k <= encode_upper(cut))
}

/// decode deferred to the boundary: only the answer's records unpack
pub fn materialize(keys: &[u64], cut: i64, mut on_record: impl FnMut(i64)) {
    let count = count_at_or_before_packed(keys, cut);
    for &k in &keys[..count] {
        let raw = (k >> 8) ^ (1u64 << 39);
        let ts = (((raw << 24) as i64) >> 24) as i64;
        on_record(ts);
    }
}

#[test]
fn packed_law_identity() {
    let keys: Vec<u64> = (0..500i64).map(|i| pack_key(i / 3 - 80, (i % 5) as u8)).collect();
    let mut sorted = keys.clone();
    sorted.sort_unstable();
    for cut in -85..=85 {
        let packed = count_at_or_before_packed(&sorted, cut);
        let decoded = sorted.iter().filter(|&&k| {
            let raw = (k >> 8) ^ (1u64 << 39);
            (((raw << 24) as i64) >> 24) <= cut
        }).count();
        assert_eq!(packed, decoded, "cut={cut}");
    }
}
"#
            .to_string(),
            context_notes: Some(
                "THE LAW, verbatim at the pin (NVIDIA/kumo-engine @ `f4a29e4492ce282da300f9e02f822d440e8171b2`, Apache-2.0; packages/diskgraph/diskgraph-core/src/sortkey.rs:194-201 `ordered_signed_to_u64` doc — 'Encode a signed integer into an unsigned integer that preserves sort order. This is the encoding half of the sign-bit-flip trick: `value ^ (1 << (bits - 1))` maps signed i(bits) → u(bits) such that smaller signed values map to smaller unsigned values.'; sortkey.rs:283-307 `encode_lower`/`encode_upper` — 'Encode a timestamp as a lower-bound sort key (weight bits = 0). Suitable for binary search: all edges at this timestamp have sort_key >= result.' / 'Encode as upper-bound sort key (all weight bits set). All edges at this timestamp have sort_key <= result.'; diskgraph-engine/src/engine.rs:2686-2690 the consumer — `unpacker.partition_point(|key| dec.decode(key).0.is_some_and(|ts| ts > anch)); unpacker.advance(newer);`; diskgraph-engine/src/edge_unpacker.rs:88-90 — 'Number of leading entries whose sort key satisfies `pred`, which must be true on a prefix and false after it. Entry 0 is checked first, so an empty prefix only touches the front of the segment.'). MEASURED (GOAT cell 2026-12-01, amo release, interleaved-A/B medians, PROVENANCE power=AC Power load=0.54 swap=6804.25M canary=skipped powermode=0(auto) ane=ok, concurrent consumers disclosed: the riir-ai i1263 dist tail GPU job + the sibling i066-jdi laya harness — CPU-only integer cells, interleaved pairs absorb shared load; harness `.plans/b431_g2_preflight.rs`): packed range-search vs decode-per-entry 55.2x / 566.9x / 4899.8x at 1K/16K/262K on the 64-cut range mix — ParetoDominant margins at every size (the benchable lead); the G3 raw-scan control (linear scan over RAW packed keys — decode-free, search-free) read 13.7x / 145.7x / 1399.3x — the packed arm beats even the raw scan, so the lesson is NOT the encoding alone. THE OUTCOME GATE (pre-registered Plan 424 T5, round-1 correction): fired RULE-WITH-CITE — the falsifiers (a) decode-vs-compare tie and (b) the encoding-is-the-whole-lesson outcome both MISSED; the range-search consumer (bounds encodings + partition_point deferral) is the owned content. THE CITATIONS (the cite-not-ride block the T5 gate demanded): (1) kernel_opt `packed-total-order-multi-field-argmax` (gpu_20, B107) + its sign-flip rider family (B111 coarse key, B293 atomic-max face, B333 cross-rank exchange) — the REDUCTION consumers: one value, one max comparison, a tie rule inside the key; (2) rust_perf `order-preserving-inline-key-encoding` (entries_52, Batch 298, bbtree) — the COMPARISON-WINDOW cousin: windows beside tree keys for integer-first compare, tie-rate regime, whose FIXTURE machinery carries the same sign-flip atom ('Signed integers ride the sign-bit flip (x ^ (1<<63), big-endian, zero-padded)') — found at the T0 re-dedup (the round-1 name-scoped-grep lesson, the B293 class); (3) `sort-key-lazy-when-comparisons-per-item-low` (entries_103, Batch 416, coreutils) — the MATERIALIZATION-TIMING axis (when to build the key at all), compose never merge; (4) `bsearch-sorted-slice` — the unpacked sorted-slice rung, R1 is the packed-key bounds layer beneath it. THIS rule owns the RANGE-SEARCH consumer: lower/upper bound encodings for binary-search cuts, partition_point over the packed prefix, decode deferred to the boundary. REGIME: sorted temporal/event segments answered by many cuts (point-in-time filters, validity windows, log ranges) where the key is (signed-monotone field, residual weight); the pack is once at write time. ANTI-REGIMES: single-scan reads (no cuts to answer — the bounds buy nothing); keys needing whole-record compares per step (the window law entries_52 owns that regime); floating-point timestamps without a fixed-point rescale (the sign-flip needs an integer field — the source rescales to anchor+step first, sortkey.rs `ts_anchor`/`ts_step`). UPSTREAM: present at the pin by construction (their landed decision; 'currently not accepting contributions' — decision content only). Fixture: `corpus/fixtures/b431_perf_fixtures.rs` F-R1 (the exhaustive boundary sweep 0..=64 lengths x every cut, the bounds-bracket arm, the decode census, the encoding-isolation max control, the signed-compare defect arm; standalone debug AND -O). Batch 431 / Plan 424 / Research 456. FACE (Batch 501 slice 2, Plan 479 / Research 507, count-neutral — the packed single-key sort, ericflo/webgpu-virtual-mesh @ `563e2b04bdfeeb52ebbcc7da6d061f2a433a4167` Apache-2.0, quotes byte-verified at the T0 clone 2026-12-12): the ZERO-GC PACKED SINGLE-KEY SORT — shared-pool.ts:1047-1048 '// Zero-GC packed Float64 key: prio(28) * 256 + blocks(8) -> native V8 C++ sort!' + 'activePacked[activeCount++] = s.pagePriority[e.pageId] * 256 + (e.numBlocks & 255);'; the stale-arm twin shared-pool.ts:384-385 'Camera- & LOD-Tiered Stale LRU in exact 51-bit Float64 key:' / 'tier(3) * 2^48 + invAge(16) * 2^32 + prioHi(16) * 2^16 + id(16)' (sortEntriesNative sorts the scratch Float64Array NATIVELY, ids recovered from the packed low bits). CITATION CORRECTION: the batch notes' gpu-pool.ts:385-400 cite is the shared-pool twin — the tier(3) comment lives at shared-pool.ts:385; gpu-pool.ts carries only the scalar pagePriority push (activeEvictablePrios.push(this.pagePriority[pid]), :388). THE AXIS: the owner packs a TEMPORAL RANGE key for search; the face adds the SORT-KEY half — a composite ordering key packed into ONE native number (priority + block-count fields bit-packed) so the sort is a native keyless sort with zero closure/compare allocations. Compose, never merge. Batch 501 slice 2. Batch 562 (huggingface/tokenizers a2b5980, tk-encode/src/models/bpe/tables.rs lines 18–44) packs the unsigned merge rank above a safety bit and a 30-bit product ID. Unsigned order compares distinct ranks first. For a queue ordered by position on ties, mask away the entire low half before adding the position. Preserve the no-merge sentinel as the worst rank."
            .to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: Some(packed_range_search_bench_spec()),
        },
        // ── R2: sort the access batch by storage key (io) ──────────────
        PerfRule {
            rule_id: "sort-access-batch-by-storage-key".to_string(),
            name: "when a batch of access requests touches overlapping stored records (hub nodes reached by many paths, hot keys hit by many callers), sort the batch by STORAGE KEY once and walk it in sorted runs — each physical record parses ONCE per layer, the fetch stream runs sequentially over the storage order (ids ARE storage order), and a reverse permutation (`take_indices`) restores the caller's order at materialization; pin the visitation determinism with a STABLE sort on (storage_key, arrival_index) so a hub reached via multiple paths visits in one order every time".to_string(),
            category: "io".to_string(),
            buggy_code: r#"//! ANTI-PATTERN: per-visit dedup + per-visit parse — every path into a
//! hub node re-parses the stored record (or re-hashes it into a per-visit
//! set), and the fetch order scatters over the storage layout.
//!
//! ORIGINAL machinery (never source paste); the law it demonstrates is
//! cited to kumo-engine in the rule's context_notes.

pub struct RecordStore {
    /// segments keyed by storage id (ids are storage order)
    segments: Vec<Vec<u64>>,
}

impl RecordStore {
    /// THE DEFECT: called once per PATH ARRIVAL — a hub with 8 inbound
    /// paths parses (or hash-looks-up) 8 times, and the arrival order
    /// scatters across segments.
    pub fn parse_per_visit(&self, storage_id: u64) -> u64 {
        let seg = &self.segments[(storage_id % 8) as usize];
        // the parse: a scan of the segment's records for this id
        seg.iter()
            .find(|&&r| r == storage_id)
            .copied()
            .expect("id present")
    }
}

/// the scattered visitor: arrival order, per-visit parse, no dedup
pub fn gather_arrival_order(
    store: &RecordStore,
    arrivals: &[u64],
) -> Vec<u64> {
    arrivals.iter().map(|&id| store.parse_per_visit(id)).collect()
}
"#
            .to_string(),
            fixed_code: r#"//! THE LAW: one stable sort by (storage_id, arrival_index), parse once
//! per RUN, a sequential fetch stream, and the reverse permutation
//! restoring caller order. The parse-per-KEY cost collapses to once;
//! the fetch order follows storage order.
//!
//! ORIGINAL machinery; the law is cited to kumo-engine in the rule's
//! context_notes.

pub struct RecordStore {
    segments: Vec<Vec<u64>>,
}

impl RecordStore {
    fn parse(&self, storage_id: u64) -> u64 {
        let seg = &self.segments[(storage_id % 8) as usize];
        seg.iter().find(|&&r| r == storage_id).copied().expect("id present")
    }
}

/// THE FIXED VISITOR: sort once, run-parse, restore caller order.
/// Deterministic: the stable (id, arrival_index) key pins hub order.
pub fn gather_sorted(
    store: &RecordStore,
    arrivals: &[u64],
) -> Vec<u64> {
    // 1. the batch: stable sort by (storage_id, arrival_index)
    let mut order: Vec<u32> = (0..arrivals.len() as u32).collect();
    order.sort_by_key(|&i| (arrivals[i as usize], i));

    // 2. walk runs — parse once per distinct id; ids ARE storage order
    //    so the fetch stream runs sequentially (one shard pass per run)
    let mut parsed = vec![0u64; arrivals.len()];
    let mut last_id: Option<u64> = None;
    let mut last_val = 0u64;
    for &i in &order {
        let id = arrivals[i as usize];
        if Some(id) != last_id {
            last_val = store.parse(id);
            last_id = Some(id);
        }
        parsed[i as usize] = last_val;
    }

    // 3. the permutation already lived in `parsed`'s caller indexing —
    //    caller order restored by construction
    parsed
}

#[test]
fn sorted_runs_parse_once_and_restore_caller_order() {
    let store = RecordStore {
        segments: (0..8)
            .map(|s| ((s..600).step_by(8).collect::<Vec<u64>>()))
            .collect(),
    };
    // a hub-heavy arrival list: ids repeat across callers
    let arrivals: Vec<u64> = (0..2000u64).map(|i| (i * 7919) % 600).collect();
    let out = gather_sorted(&store, &arrivals);
    // identity: every caller position holds the parse of ITS id
    for (pos, &id) in arrivals.iter().enumerate() {
        assert_eq!(out[pos], store.parse(id), "pos={pos}");
    }
    // determinism: a shuffled arrival list yields the same per-position
    // answers as the sorted order of the SAME list
    let mut shuffled = arrivals.clone();
    shuffled.reverse();
    let out2 = gather_sorted(&store, &shuffled);
    for (pos, &id) in shuffled.iter().enumerate() {
        assert_eq!(out2[pos], store.parse(id), "shuffled pos={pos}");
    }
}
"#
            .to_string(),
            context_notes: Some(
                "Grade B — suggestion-only NotBenchable-by-domain AFTER THE PRE-REGISTERED FALSIFIER FIRED (the landing keeps the measured cell, never silently ships; Plan 424 T5's own hardening clause). SOURCE (NVIDIA/kumo-engine @ `f4a29e4492ce282da300f9e02f822d440e8171b2`, Apache-2.0): diskgraph-engine/src/engine.rs:2490-2523 the fused fetch — the dedup map ('`dedup_map.entry(global_id).or_insert_with(...)`' building `unique_ids_unsorted` + `take_indices`), '// 2. Sort Unique IDs for Sequential Disk I/O' ('`sorted_pairs.sort_unstable_by_key(|x| x.0)`'), the reverse map ('`old_to_new[old_idx as usize] = new_idx as u32`'), '// 4. Update take_indices to point to the new sorted positions'; engine.rs:3034-3036 the hub dedup verbatim — 'STABLE SORT: Sort by global_id, then seed_index to ensure deterministic visitation order even for hub nodes reached via multiple paths.' (`shard_nodes.sort_by(|a, b| { a.global_id.cmp(&b.global_id).then(a.seed_index.cmp(&b.seed_index)) })`); OPTIMIZATION.md §1 — 'Adjacency lists for high-indegree nodes should be accessed exactly once per layer... By processing frontier nodes in sorted order, we detect duplicate visits to the same physical node (\"hubs\") and reuse the open file views and parsed segments'; §2 — 'The kernel parses all relation segments (counts and offsets) once per node visit.' MEASURED (the same GOAT cell as R1, box state there): the ALU-cost Rust proxy measured buggy/sorted = 0.506x (16K hub mix) / 0.295x (262K hub mix) — the sort+permutation arm SLOWER than per-visit hash dedup when the parse is a cheap hash — and 29.1x at 0% duplication (the sort tax alone). THE FALSIFIER READ (honest both directions): the law's win condition is PARSE-COST-DOMINATED io — the source's parse is a disk-segment read + varint header decode per PHYSICAL node (µs-ms each, and the open file view amortizes across the run), where one parse saved repays thousands of sort compares; in an ALU-proxy translation the parse collapses to a multiply-xor and the sort tax wins. THE REGIME GATE HARDENED (per Plan 424 T5's pre-registered clause 'at 0% duplication the fixed arm must not lose >5% else the regime gate hardens to a minimum-duplication floor'): fire this rule ONLY where the per-record parse is storage-bound (a disk/mmap/network read, a deserialization pass, an index seek) AND the batch carries real duplication (the hub mix); where parses are ALU-cheap, the per-visit hash dedup IS the right shape (the buggy arm of the fixture is the correct design in that regime — disclosed in-rule, never a misfire). The fixture's identity laws (run-parse-once + caller-order restore + deterministic hub order) hold at every parse cost — the benchability is what the regime gates. ADJUDICATIONS: distinct-from kernel_opt `sort-consumer-routes-by-physical-slot` (B94 — a vendor GATHER's physical-order permutation contract on device; THIS is the CPU batch-coalescing law over mmap storage, cite never merge); distinct-from `counting-sort-route-permute-one-kernel` (B335 — grouped-tile row permute on device); kin `stat-once-per-path-consumers-share-the-result` (entries_103, Batch 416 — the same parse-once-share law at the filesystem-stat sink; THIS owns the sorted-BATCH form over storage ids); kin `banded-launch-order-shares-weight-tiles` (GPU L2 tile sharing — the same sorted-order amortization on a different substrate, cite only). REGIME: batch access to storage-backed records with hub-heavy duplication and a parse cost measured in bytes-moved (graph adjacency, index shards, log segments, catalog pages). ANTI-REGIME: ALU-cheap parses (hash the id, dedup in a set — the fixture's buggy arm); unique-key batches at any parse cost (nothing coalesces). UPSTREAM: present at the pin by construction (their landed decision; contributions closed). RIDER (Batch 554 / Research 557 — vllm-project/vllm @ `6b5f943` \"[Perf][Core][KV Connector] Sort allocated KV blocks in ascending order when KV connector is enabled (#74129)\", Apache-2.0; T0 reader sheet `/tmp/b554-sheet-vllm.md` at pin `20c2094c5`): the SECOND INSTANCE — the KV-block pool's allocation handoff. The sort site (`vllm/v1/core/block_pool.py:745-748`, verbatim): \"# Return blocks in ascending block_id order so P/D KV transfers coalesce contiguous (+1, +1) ranges without changing evicted victims.\" + `if len(ret) > 1: ret.sort(key=_GET_BLOCK_ID)` — the handoff to the P/D KV-transfer plane coalesces the new blocks' KV moves into contiguous +1 ranges. THE NEW CLAUSES vs this rule: (a) SORT THE OUTPUT AT HANDOFF, NEVER THE PRODUCER'S SELECTION ORDER — the sort runs AFTER `popleft_n` (victim selection) and after the cache-eviction/ref_cnt loop, so the LRU-eviction order that picked the victims is preserved and only the HANDOFF order is sorted (the before-state was queue order — the removed test comment said exactly that: \"# This block ID order also checks the eviction order.\"); the test now asserts the eviction order EXPLICITLY at `manager.free(req2)` (`[5, 4, 6, 7, 8, 9, 10, 3, 2, 1]`) and the allocation order flips to ascending `[1..10]` — victims unchanged, handoff sorted, the two pinned separately (the falsifier discipline this rule's own regime gate uses). (b) THE UNCONDITIONAL POSTURE is a cost-class note: the title says \"when KV connector is enabled\" but the CODE has no connector gate — every multi-block allocation sorts (4-line change); the sorted list is a step's new blocks (tiny) so the tax is negligible, but the title-vs-code drift is the honest disclosure. THIS rule's io regime (parse-cost-dominated storage batches) is untouched — the vllm instance is the RPC-COALESCING face of the same law: sort the batch by its storage key at the seam where the batch crosses to the transfer plane. Batch 554 rider / Research 557 (the sweep-staged cite \"entries_166\" corrected — this file is the owner). Batch 431 / Plan 424 / Research 456."
            .to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R3: k-of-n sample by sorted index jumps (io) ───────────────
        PerfRule {
            rule_id: "k-of-n-sample-sorted-jump-skip".to_string(),
            name: "to sample k of N records from a segment whose entries sit at FIXED-WIDTH strides, generate the k sample indices, sort them once, and WALK the segment by index jumps — `advance(target - current)` is O(1) pointer arithmetic over the fixed stride, so the walk touches exactly the k sampled entries (k decodes) instead of scanning all N; the sample indices are UNIQUE by the sampler's contract, and the sorted walk preserves the segment's key order in the output".to_string(),
            category: "io".to_string(),
            buggy_code: r#"//! ANTI-PATTERN: reservoir-scan sampling — take k of N by walking ALL
//! N entries (every one decoded/parsed) and keeping the sampled ones.
//!
//! ORIGINAL machinery; the law is cited to kumo-engine in the rule's
//! context_notes.

/// full scan: every entry pays a decode, k survive
pub fn sample_by_scan(seg: &[u64], sample_set: &[usize]) -> Vec<u64> {
    let set: std::collections::HashSet<usize> = sample_set.iter().copied().collect();
    seg.iter()
        .enumerate()
        .filter(|(i, _)| set.contains(i))
        .map(|(_, &k)| k)
        .collect()
}
"#
            .to_string(),
            fixed_code: r#"//! THE LAW: sort the k indices once, jump — O(k log k) sort, exactly
//! k touches. `advance(n)` rides the FIXED-WIDTH stride (the regime
//! premise): index arithmetic, never a per-entry parse to reach the
//! next candidate.
//!
//! ORIGINAL machinery; the law is cited to kumo-engine in the rule's
//! context_notes.

const ENTRY_BYTES: usize = 8; // the fixed stride

/// byte offset of entry `i` — the O(1) premise pinned
#[inline]
fn offset(i: usize) -> usize {
    i * ENTRY_BYTES
}

/// sorted jump: touch exactly the k sampled entries
pub fn sample_by_jump(seg: &[u64], mut sample: Vec<usize>) -> Vec<u64> {
    sample.sort_unstable();
    sample.dedup(); // the sampler's contract is unique indices
    let mut out = Vec::with_capacity(sample.len());
    let mut current = 0usize;
    for t in sample {
        if t >= current && t < seg.len() {
            // advance(target - current): the fixed-width stride makes
            // this pointer arithmetic — offset(t) - offset(current)
            let _skip_bytes = offset(t) - offset(current);
            out.push(seg[t]);
            current = t;
        }
    }
    out
}

#[test]
fn jump_touches_exactly_k() {
    let seg: Vec<u64> = (0..4096u64).map(|i| i * 7 + 1).collect();
    let sample: Vec<usize> = (0..32).map(|j| j * 128).collect();
    let out = sample_by_jump(&seg, sample);
    assert_eq!(out.len(), 32);
    assert_eq!(out[0], seg[0]);
    assert_eq!(out[31], seg[3968]);
    // identity with the scan oracle
    let oracle: Vec<u64> = (0..32).map(|j| seg[j * 128]).collect();
    assert_eq!(out, oracle);
}
"#
            .to_string(),
            context_notes: Some(
                "Grade B+ — suggestion-only NotBenchable (the wall is SECONDARY per Plan 424 T5's own pre-registration: 'G1 sample-identity · G2 decode census k vs N; wall secondary (memory-traffic mechanism)' — the decision content is the census + the fixed-stride premise, the bench validator's microbench cannot express the mmap-segment walk the law serves). SOURCE (NVIDIA/kumo-engine @ `f4a29e4492ce282da300f9e02f822d440e8171b2`, Apache-2.0): diskgraph-engine/src/engine.rs:2848-2867 the jump walk — '`let mut sorted_indices = self.uniform_indices(node, rel_id, &fanout_spec.mode, edge_count, k); sorted_indices.sort_unstable();`' then per target '`let to_skip = target_idx - current_pos; if to_skip > 0 { unpacker.advance(to_skip); } ... if unpacker.unpack_batch(dst_scratch, key_scratch) > 0 { on_edge(dst_scratch[0])?; current_pos = target_idx + 1; }`'; engine.rs:2897-2913 `uniform_indices` — 'use rand::seq::index::sample' with the seeded ChaCha8 arm ('rand_chacha::ChaCha8Rng::seed_from_u64(rng_seed)') and the random-seed arm — the determinism note the fixture carries (explicit index sets, never an RNG in tests); OPTIMIZATION.md §3 verbatim — 'Implemented a jump-based sampling algorithm. For fanout k and degree N, the engine generates and sorts k random indices upfront, then uses `EdgeUnpacker::advance` to skip directly to target edges. Complexity is reduced from O(N) to O(k log k).'; diskgraph-engine/README.md — 'Uses a \"Sorted Index Jump\" algorithm (Algorithm L variant) to sample k neighbors from a degree N node in O(k log k) time, bypassing the O(N) scan of standard reservoir sampling'; edge_unpacker.rs `partition_point`/`advance` the O(1) fixed-stride premise. MEASURED (the R1 GOAT cell, same box state): jump vs full scan 1787.7x at n=262K k=512 — disclosed as motivation, never a bench bar. THE PREMISE IS THE RULE: `advance` is O(1) ONLY over fixed-width packed entries (the source's 8/16-byte edge records); over variable-length records the jump degrades to a scan and reservoir-class sampling is fine. THE DETERMINISM LAW carried in-rule: the seeded arm (ChaCha8 keyed by (seed, relation, mode)) makes the sample REPRODUCIBLE per (node, relation) — the random arm is explicitly non-deterministic; any fixture or replay test pins EXPLICIT index sets, never an RNG. ADJUDICATIONS: distinct-from kernel_opt sampling-family rules (grep 'reservoir|sample|fanout|jump' cross-domain at the landing HEAD = zero owners — this is the corpus's FIRST k-of-n sampling law); kin the R1 rule beside it in this batch (same segment substrate, the cut axis vs the sample axis — compose on one segment reader, never merge). REGIME: uniform k-of-N sampling over fixed-width stride storage (packed edge segments, column-fixed record files, audio/video frame indices, RING BUFFERS with stride-stable slots). ANTI-REGIME: variable-length records (advance is a parse — the premise dies); k approaching N (sort the indices costs more than the scan); weighted sampling (the uniform law does not carry weights). UPSTREAM: present at the pin by construction (their landed decision; contributions closed). Batch 431 / Plan 424 / Research 456."
            .to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R4: file-backed mmap load refuses truncation (io) ──────────
        PerfRule {
            rule_id: "file-backed-mmap-load-refuses-truncation".to_string(),
            name: "when loading a persisted immutable artifact (a hash table, an index, a frozen shard), prefer the FILE-BACKED mmap load over the rounded/zero-padding allocation helper: the mmap preserves the file's exact length so an incomplete payload FAILS deserialization, while the zero-padding helper accepts a truncated file and the zero tail answers later probes with plausible-looking zeros — pair the length preservation with explicit magic + version + count header checks so the refusal names expected vs actual".to_string(),
            category: "io".to_string(),
            buggy_code: r#"//! ANTI-PATTERN: the zero-padding load — the allocation rounds up to
//! the header's declared count and the zero tail answers probes.
//!
//! ORIGINAL machinery; the law is cited to kumo-engine in the rule's
//! context_notes.

pub struct HashFile {
    count: u32,
    slots: Vec<u64>,
}

/// the padding loader: trusts the header, zero-fills the gap
pub fn load_padded(bytes: &[u8]) -> HashFile {
    let count = u32::from_le_bytes(bytes[0..4].try_into().unwrap());
    let mut slots = Vec::with_capacity(count as usize);
    for i in 0..count as usize {
        let o = 4 + i * 8;
        let arr = if o + 8 <= bytes.len() {
            bytes[o..o + 8].try_into().unwrap()
        } else {
            [0u8; 8] // the silent zero tail — the defect
        };
        slots.push(u64::from_le_bytes(arr));
    }
    HashFile { count, slots }
}

/// probes LOOK correct on the truncated file — the empties read zero
pub fn probe(f: &HashFile, h: u64) -> Option<u64> {
    let slot = f.slots[(h % f.count as u64) as usize];
    if slot == 0 {
        None
    } else {
        Some(slot)
    }
}
"#
            .to_string(),
            fixed_code: r#"//! THE LAW: the length is the FILE's length — a payload derived from
//! the byte count cannot disagree with the header without refusing,
//! and the refusal names both numbers.
//!
//! ORIGINAL machinery; the law is cited to kumo-engine in the rule's
//! context_notes.

pub struct HashFile {
    count: u32,
    slots: Vec<u64>,
}

/// the length-preserving loader: header-vs-length check FIRST
pub fn load_checked(bytes: &[u8]) -> Result<HashFile, String> {
    if bytes.len() < 4 {
        return Err(format!("truncated header: {} < 4 bytes", bytes.len()));
    }
    let count = u32::from_le_bytes(bytes[0..4].try_into().unwrap());
    let expected = 4 + count as usize * 8;
    if bytes.len() != expected {
        return Err(format!(
            "truncated payload: file holds {} bytes, header declares {expected}",
            bytes.len()
        ));
    }
    let mut slots = Vec::with_capacity(count as usize);
    for i in 0..count as usize {
        let o = 4 + i * 8;
        slots.push(u64::from_le_bytes(bytes[o..o + 8].try_into().unwrap()));
    }
    Ok(HashFile { count, slots })
}

#[test]
fn truncation_refuses_and_names_both_lengths() {
    let good = load_checked(&{
        let mut b = 32u32.to_le_bytes().to_vec();
        b.extend(std::iter::repeat(0xABu8).take(32 * 8));
        b
    })
    .unwrap();
    assert_eq!(good.count, 32);
    let short = &{
        let mut b = 32u32.to_le_bytes().to_vec();
        b.extend(std::iter::repeat(0xABu8).take(24 * 8)); // 8 slots short
        b
    };
    let err = load_checked(short).unwrap_err();
    assert!(err.contains("header declares 264"), "{err}");
}
"#
            .to_string(),
            context_notes: Some(
                "Grade B — suggestion-only NotBenchable (correctness axis — the silent-wrong class: the deciding metric is a truncated artifact answering probes with plausible zeros vs a typed refusal — no clock claim, the validator cannot price a refusal). SOURCE (NVIDIA/kumo-engine @ `f4a29e4492ce282da300f9e02f822d440e8171b2`, Apache-2.0): diskgraph/diskgraph-index/src/pkmap.rs:225-228 verbatim — 'File-backed mmap preserves the exact length; load_mmap zero-pads its allocation and can accept truncated hash payloads.'; diskgraph/diskgraph-ptrhash/README.md:43-47 (the same law upstream-of-the-fork) — 'Use epserde\\'s file-backed `mmap()` for immutable hash files. The `load_mmap()` and `load_mem()` helpers round their buffers up and zero-fill the extra bytes, which can hide truncation of the pilots array. File-backed mapping preserves the actual file length, so incomplete payloads fail deserialization.' MECHANISM: the zero tail is not random corruption — it is PLAUSIBLE data (empty slots, zero weights, sentinel-adjacent values), so the defect surfaces as quietly-wrong answers long after the load; the mmap load makes the file length the payload length, so the header-vs-length check is a compare, and the refusal names expected vs actual. ADJUDICATIONS (the three integrity halves — compose, never merge): `torn-tail-trim-atomic-replacement-never-truncate-in-place` (entries_101, Batch 414 — the WRITE half: a torn tail is trimmed atomically, never truncated in place; THIS is the LOAD half: the reader refuses the short file instead of padding it); `untrusted-download-verify-then-atomic-install` (B345 — the NETWORK half: verify-then-promote before the install; THIS is the local-artifact load seam); `driver-pipeline-cache-sealed-adapter-keyed` (entries_78, Batch 362 — the seal + identity law over the cached artifact; compose: the seal refuses the foreign file, the length check refuses the short one). REGIME: persisted immutable artifacts loaded by byte length (hash tables, indexes, frozen shards, MPHF pilots, columnar footers). ANTI-REGIME: formats whose zero tail is STRUCTURAL (sparse encodings where absent == zero by contract — there the padding is the format); streams with explicit terminator framing (length is derived per-frame, not per-file). UPSTREAM: present at the pin by construction (their landed decision; contributions closed). Fixture: b431_perf_fixtures.rs F-R4 (the decision contract: truncated refuses naming both lengths, the padded loader answers the probe with the zero tail, the intact artifact loads identically both ways — no timing claim). Batch 431 / Plan 424 / Research 456. FACE (Batch 515 / Plan 491 / Research 515, count-neutral face on file-backed-mmap-load-refuses-truncation — the NO-PAGE-CACHE sibling instance, ddalcu/mlx-serve @ 00687aa MIT, quotes byte-verified at the pin): the same refuse-at-open law on the UNCACHED read path — a no-page-cache weight reader validates the 8-byte header length AND every tensor data_offsets end against the file size at OPEN, before any tensor read: checkRanges walks the parsed header, takes max(data_offsets[1]), and refuses error.TruncatedShard naming the file with expected-vs-actual bytes ('its header needs {d} B, the file has {d} B') — src/sdk/weights/nocache_reader.zig:46-47 the doc ('a truncated or partly copied shard fails its load, naming the file, instead of panicking on a short read when a tensor is read') + :48-67 the walk. The mmap rule preserves length so deserialization fails; the no-page-cache reader has no mapping to inherit the length from, so it owes the SAME check explicitly — the host law's refusal shape (named, expected-vs-actual, at open) carried to the reader that bypasses the page cache."
            .to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
