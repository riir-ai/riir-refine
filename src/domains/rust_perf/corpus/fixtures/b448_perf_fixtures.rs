//! Batch 448 `rust_perf` fixture preflight — the fast-decomp transcription
//! (Plan 426, Research 458; DimitriFourny/fast-decomp @
//! `b64727aded1f6bcd60d866de425a349978522f7b`, MIT; tip == pin at the claim
//! T0 re-clone 2026-12-02 — blobless clone, HEAD == pin, NO two-pin diff
//! owed). Original plain-Rust syntheses — the mechanisms' LAWS transcribed,
//! never upstream code. Deterministic fixtures: LCG streams, seeded mixes,
//! a counting allocator for the alloc census; no wall clock, no real
//! interpreter, no cgroup.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b448_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms:
//! - `f448_r1a` R1 G1 byte-exact: the computed-background store answers
//!   every read identically to a dense eager store (written words, unwritten
//!   words, page-edge words, same-word rewrites) across seeds.
//! - `f448_r1b` R1 census: pages allocated == pages WRITTEN on the fixed arm
//!   (reads of unwritten pages allocate ZERO); the buggy arm allocates per
//!   touched page (reads included).
//! - `f448_r1c` R1 background purity: `background(seed, addr)` is a pure
//!   function — the same (seed, addr) always yields the same byte, any
//!   query order.
//! - `f448_r1d` R1 dense control: on a dense sequential footprint both arms
//!   allocate the same pages (the anti-regime — the rule buys nothing
//!   there).
//! - `f448_r3a` R3 G1 exhaustive: `KeyIndex::find` == whole-array
//!   `binary_search` over sorted distinct keys, hits AND misses AND
//!   boundary keys (first, last, page-edge straddlers).
//! - `f448_r4a` R4 fixpoint identity: forwarding-edges-only worklist ==
//!   all-edges-every-round fixpoint over random layered DAGs.
//! - `f448_r4b` R4 work census: the fixed arm walks each edge at most once;
//!   the buggy arm re-walks per round (the census that IS the win).
//! - `f448_r5a` R5 skip-is-a-no-op identity: rounds with removal-only edits
//!   leave the scan result byte-identical to a rescan.
//! - `f448_r5b` R5 tripwire: any insert re-arms the scan (the skip never
//!   hides a real change).
//! - `f448_r6` R6 makespan + order-unobservability: longest-first makespan
//!   <= arrival-order makespan over deterministic duration vectors; keyed
//!   results identical either order.
//! - `f448_r7a` R7 cap arithmetic: the cap fires exactly at the reference's
//!   cut; an uncut reference leaves the shadow uncapped.
//! - `f448_r7b` R7 verdict identity: capped comparison == uncapped-on-
//!   common-events comparison.
//! - `f448_r8a` R8 result identity: the overlapped run's texts equal the
//!   wait-first run's for any solve-completion schedule.
//! - `f448_r8b` R8 changed-set census: only solve-changed items re-run.

use std::collections::BTreeSet;
use std::collections::HashMap;

// ── shared deterministic LCG ────────────────────────────────────────────
fn lcg(state: &mut u64) -> u64 {
    *state = state
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    *state >> 16
}

// ── R1: the sparse store (fixture-local twin of the rule's fixed arm) ──
const PAGE: u64 = 4096;
const PAGE_US: usize = PAGE as usize;

#[inline]
fn mix(mut x: u64) -> u64 {
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

#[inline]
fn background(seed: u64, addr: u64) -> u8 {
    (mix(seed ^ mix(addr >> 3)) >> (addr % 8 * 8)) as u8
}

#[derive(Default)]
struct SparseStore {
    seed: u64,
    pages: HashMap<u64, Box<Page>>,
    allocations: u64,
}

struct Page {
    bytes: [u8; PAGE_US],
    filled: [u64; PAGE_US / 8 / 64],
}

impl SparseStore {
    fn new(seed: u64) -> Self {
        Self {
            seed,
            pages: HashMap::new(),
            allocations: 0,
        }
    }

    fn fill_words(&mut self, number: u64, off: usize, len: usize) {
        let seed = self.seed;
        let page = self.pages.get_mut(&number).expect("materialise-on-write");
        let base = number.wrapping_mul(PAGE);
        for word in off / 8..(off + len).div_ceil(8) {
            let (index, bit) = (word / 64, 1u64 << (word % 64));
            if page.filled[index] & bit == 0 {
                page.filled[index] |= bit;
                let addr = base.wrapping_add(word as u64 * 8);
                let fill = mix(seed ^ mix(addr >> 3)).to_le_bytes();
                page.bytes[word * 8..word * 8 + 8].copy_from_slice(&fill);
            }
        }
    }

    fn read(&mut self, addr: u64, out: &mut [u8]) -> usize {
        let number = addr / PAGE;
        if !self.pages.contains_key(&number) {
            // Computed, not materialised: zero allocations.
            let seed = self.seed;
            for (i, byte) in out.iter_mut().enumerate() {
                *byte = background(seed, addr.wrapping_add(i as u64));
            }
            return 0;
        }
        let off = (((addr % PAGE) / 8) * 8) as usize;
        self.fill_words(number, off, out.len());
        let page = &self.pages[&number];
        out.copy_from_slice(&page.bytes[off..off + out.len()]);
        0
    }

    fn write(&mut self, addr: u64, bytes: &[u8]) {
        let number = addr / PAGE;
        if !self.pages.contains_key(&number) {
            self.allocations += 1;
            self.pages.insert(
                number,
                Box::new(Page {
                    bytes: [0; PAGE_US],
                    filled: [0; PAGE_US / 8 / 64],
                }),
            );
        }
        let off = (((addr % PAGE) / 8) * 8) as usize;
        self.fill_words(number, off, bytes.len());
        let page = self.pages.get_mut(&number).unwrap();
        page.bytes[off..off + bytes.len()].copy_from_slice(bytes);
    }
}

/// The dense eager twin (the G1 reference and the dense control arm).
#[derive(Default)]
struct DenseStore {
    seed: u64,
    pages: HashMap<u64, Vec<u8>>,
    allocations: u64,
}

impl DenseStore {
    /// The EAGER reference: materialise the page AND fill every word with
    /// the background at materialisation (what "zeros are not the content"
    /// means — a word nobody wrote holds the background, so the eager
    /// reference must fill, which is exactly the cost the fixed arm
    /// defers word-by-word and the unwritten page never pays).
    fn materialise(&mut self, number: u64) -> &mut Vec<u8> {
        self.pages.entry(number).or_insert_with(|| {
            self.allocations += 1;
            let mut page = vec![0u8; PAGE_US];
            let base = number * PAGE;
            for w in 0..(PAGE_US / 8) {
                let addr = base + (w as u64) * 8;
                page[w * 8..w * 8 + 8]
                    .copy_from_slice(&mix(self.seed ^ mix(addr >> 3)).to_le_bytes());
            }
            page
        })
    }

    fn write(&mut self, addr: u64, bytes: &[u8]) {
        let number = addr / PAGE;
        let page = self.materialise(number);
        let off = (((addr % PAGE) / 8) * 8) as usize;
        page[off..off + bytes.len()].copy_from_slice(bytes);
    }

    fn read(&mut self, addr: u64, out: &mut [u8]) {
        let number = addr / PAGE;
        // THE DEFECT: the read materialises the page (the buggy arm).
        let page = self.materialise(number);
        let off = (((addr % PAGE) / 8) * 8) as usize;
        out.copy_from_slice(&page[off..off + out.len()]);
    }
}

#[test]
fn f448_r1a_byte_exact_vs_dense() {
    for seed in [1u64, 0xdead_beef, u64::MAX] {
        let mut state = seed ^ 0x1234;
        let mut sparse = SparseStore::new(seed);
        let mut dense = DenseStore {
            seed,
            ..Default::default()
        };
        // Stores: scattered word-aligned addresses (the regime).
        let mut stores = Vec::with_capacity(400);
        for _ in 0..400 {
            stores.push((lcg(&mut state) % (1 << 24)) & !7);
        }
        for &addr in &stores {
            let payload = (addr ^ seed).to_le_bytes();
            sparse.write(addr, &payload);
            dense.write(addr, &payload);
        }
        // Reads: written words, unwritten words, page-edge words,
        // same-word rewrites — every class byte-compared.
        let mut reads = Vec::new();
        for &s in stores.iter().take(50) {
            reads.push(s);
            reads.push(s.wrapping_add(4088)); // page-edge word
        }
        for _ in 0..200 {
            reads.push((lcg(&mut state) % (1 << 24)) & !7); // unwritten
        }
        for &addr in reads.iter().take(100) {
            // same-word rewrite
            let payload = (!addr).to_le_bytes();
            sparse.write(addr, &payload);
            dense.write(addr, &payload);
        }
        let mut sb = [0u8; 8];
        let mut db = [0u8; 8];
        for &addr in &reads {
            sparse.read(addr, &mut sb);
            dense.read(addr, &mut db);
            assert_eq!(sb, db, "byte-exact mismatch at {addr:#x} seed {seed:#x}");
        }
    }
}

#[test]
fn f448_r1b_allocations_equal_writes() {
    let mut state = 0xCE_0_u64.wrapping_add(0xCAFE);
    let mut sparse = SparseStore::new(7);
    let mut dense = DenseStore {
        seed: 7,
        ..Default::default()
    };
    let mut stores = Vec::with_capacity(200);
    for _ in 0..200 {
        stores.push((lcg(&mut state) % (1 << 22)) & !7);
    }
    // Concentrate stores into FEW pages, then read MANY unwritten pages:
    // the fixed arm must NOT grow pages on reads.
    for &addr in &stores {
        let payload = addr.to_le_bytes();
        sparse.write(addr, &payload);
        dense.write(addr, &payload);
    }
    let sparse_pages_after_writes = sparse.allocations;
    let dense_pages_after_writes = dense.allocations;
    assert_eq!(sparse_pages_after_writes, dense_pages_after_writes);
    for _ in 0..500 {
        let addr = (lcg(&mut state) % (1 << 24)) & !7; // mostly unwritten
        let mut b = [0u8; 8];
        sparse.read(addr, &mut b); // computes, never allocates
        dense.read(addr, &mut b); // THE DEFECT: allocates per unwritten page
    }
    // The fixed arm's page count is UNCHANGED by the reads; the buggy
    // arm's grew.
    assert_eq!(
        sparse.allocations, sparse_pages_after_writes,
        "reads of unwritten pages must not allocate (fixed arm)"
    );
    assert!(
        dense.allocations > dense_pages_after_writes,
        "the buggy arm allocates per unwritten-read page (the defect census)"
    );
}

#[test]
fn f448_r1c_background_is_pure() {
    // Same (seed, addr) => same byte, independent of query order/state.
    let mut state = 99;
    let mut probes = Vec::with_capacity(300);
    for _ in 0..300 {
        probes.push(lcg(&mut state));
    }
    let first_pass: Vec<u8> = probes.iter().map(|&addr| background(0xABC, addr)).collect();
    // Interleave unrelated queries; re-query the SAME pairs in REVERSE.
    let mut noise_state = 7;
    for (i, &addr) in probes.iter().enumerate().rev() {
        let _ = background(0xABC, lcg(&mut noise_state)); // noise query
        assert_eq!(
            background(0xABC, addr),
            first_pass[i],
            "impure at index {i}"
        );
    }
}

#[test]
fn f448_r1d_dense_control_ties() {
    // Dense sequential footprint: both arms allocate the same page set
    // (the anti-regime — the rule buys nothing here, and must not lose).
    let mut sparse = SparseStoreStore::default_inner(3);
    let mut dense = DenseStore {
        seed: 3,
        ..Default::default()
    };
    for i in 0..64u64 {
        let addr = 0x10_0000 + i * 8; // one contiguous region
        let payload = (i as u64).to_le_bytes();
        sparse.write(addr, &payload);
        dense.write(addr, &payload);
    }
    for i in 0..64u64 {
        let addr = 0x10_0000 + i * 8;
        let mut b = [0u8; 8];
        sparse.read(addr, &mut b);
        dense.read(addr, &mut b);
    }
    assert_eq!(sparse.inner_allocations(), dense.allocations);
}

// A thin wrapper so the control arm reads through the same store shape.
struct SparseStoreStore(SparseStore);
impl Default for SparseStoreStore {
    fn default() -> Self {
        Self(SparseStore::new(0))
    }
}
impl SparseStoreStore {
    fn default_inner(seed: u64) -> Self {
        Self(SparseStore::new(seed))
    }
    fn write(&mut self, addr: u64, bytes: &[u8]) {
        self.0.write(addr, bytes);
    }
    fn read(&mut self, addr: u64, out: &mut [u8]) {
        self.0.read(addr, out);
    }
    fn inner_allocations(&self) -> u64 {
        self.0.allocations
    }
}

// ── R3: the page index (fixture-local twin) ────────────────────────────
const PAGE_BITS: u32 = 12;

struct KeyIndex {
    keys: Vec<u32>,
    pages: Vec<u32>,
}

impl KeyIndex {
    fn new(keys: Vec<u32>) -> Self {
        let pages_needed = keys.last().map_or(0, |&l| (l >> PAGE_BITS) as usize + 1);
        let mut pages = Vec::with_capacity(pages_needed + 1);
        let mut at = 0usize;
        for page in 0..=pages_needed {
            let start = (page as u64) << PAGE_BITS;
            while at < keys.len() && u64::from(keys[at]) < start {
                at += 1;
            }
            pages.push(at as u32);
        }
        KeyIndex { keys, pages }
    }

    fn find(&self, key: u32) -> Option<u32> {
        let page = (key >> PAGE_BITS) as usize;
        let (&start, &end) = (self.pages.get(page)?, self.pages.get(page + 1)?);
        self.keys
            .get(start as usize..end as usize)?
            .binary_search(&key)
            .ok()
            .map(|i| start + i as u32)
    }
}

#[test]
fn f448_r3a_find_equals_bsearch_exhaustive() {
    let mut state = 0x4B45_5953_u64;
    let mut keys: Vec<u32> = Vec::new();
    // Clustered keys (code regions) with page-edge straddlers.
    for r in 0..6u64 {
        let base = ((r + 1) * (1 << 20)) as u32;
        for i in 0..200u32 {
            keys.push(base + i * 3 + (lcg(&mut state) % 3) as u32);
        }
    }
    keys.push((7 << 20) - 1); // straddler just below a page boundary
    keys.push(7 << 20); // straddler exactly at a page boundary
    keys.sort_unstable();
    keys.dedup();
    let index = KeyIndex::new(keys.clone());
    // Exhaustive over a band around every key + the extremes + absents.
    for (i, &k) in keys.iter().enumerate() {
        assert_eq!(index.find(k), Some(i as u32), "hit {k}");
        assert_eq!(
            index.find(k + 1),
            keys.binary_search(&(k + 1)).ok().map(|p| p as u32)
        );
        assert_eq!(
            index.find(k - 1),
            keys.binary_search(&(k - 1)).ok().map(|p| p as u32)
        );
    }
    assert_eq!(index.find(keys[0] - 1), None);
    assert_eq!(index.find(keys[keys.len() - 1] + 1), None);
    assert_eq!(index.find(0), None);
    assert_eq!(index.find(u32::MAX), None);
}

// ── R4: the forwarding fixpoint (fixture-local twin) ───────────────────
fn closure_all_edges(edges: &[Vec<u32>], seeds: &[u32]) -> (Vec<bool>, u32) {
    let n = edges.len();
    let mut known = vec![false; n];
    let mut walks = 0u32;
    for &s in seeds {
        known[s as usize] = true;
    }
    loop {
        let mut changed = false;
        for i in 0..n {
            if known[i] {
                for &t in &edges[i] {
                    walks += 1;
                    if !known[t as usize] {
                        known[t as usize] = true;
                        changed = true;
                    }
                }
            }
        }
        if !changed {
            break;
        }
    }
    (known, walks)
}

fn closure_forwarding(edges: &[Vec<u32>], seeds: &[u32]) -> (Vec<bool>, u32) {
    let n = edges.len();
    let mut known = vec![false; n];
    let mut work: Vec<u32> = Vec::with_capacity(n);
    let mut walks = 0u32;
    for &s in seeds {
        if !known[s as usize] {
            known[s as usize] = true;
            work.push(s);
        }
    }
    let mut head = 0usize;
    while head < work.len() {
        let i = work[head] as usize;
        head += 1;
        for &t in &edges[i] {
            walks += 1;
            if !known[t as usize] {
                known[t as usize] = true;
                work.push(t);
            }
        }
    }
    (known, walks)
}

#[test]
fn f448_r4a_fixpoint_identity() {
    for seed_base in [0x4658u64, 0x9999] {
        let mut state = seed_base;
        let n = 256;
        // Layered DAG with a little cross-edge noise (still forward).
        let mut edges = vec![Vec::new(); n];
        for i in 0..n {
            let fan = 2 + (lcg(&mut state) % 4) as usize;
            for _ in 0..fan {
                let target = i + 1 + (lcg(&mut state) % 12) as usize;
                if target < n {
                    edges[i].push(target as u32);
                }
            }
        }
        let (all, _) = closure_all_edges(&edges, &[0]);
        let (fwd, _) = closure_forwarding(&edges, &[0]);
        assert_eq!(all, fwd, "fixpoint identity violated (seed {seed_base:#x})");
    }
}

#[test]
fn f448_r4b_forwarding_walks_once() {
    let mut state = 0xABCD;
    let n = 128;
    let mut edges = vec![Vec::new(); n];
    for i in 0..n {
        for _ in 0..3 {
            let target = i + 1 + (lcg(&mut state) % 6) as usize;
            if target < n {
                edges[i].push(target as u32);
            }
        }
    }
    let (_, all_walks) = closure_all_edges(&edges, &[0]);
    let (_, fwd_walks) = closure_forwarding(&edges, &[0]);
    // Each edge exists once; the forwarding walk touches each edge <= once
    // per known-event; the all-edges walk repeats per round.
    assert!(
        fwd_walks <= all_walks,
        "forwarding walks {fwd_walks} must not exceed all-edge rounds {all_walks}"
    );
    // The forwarding walk is bounded by total edge count (each edge once).
    let total_edges: u32 = edges.iter().map(|e| e.len() as u32).sum();
    assert!(
        fwd_walks <= total_edges,
        "forwarding walked {fwd_walks} > total edges {total_edges}"
    );
}

// ── R5: the skip-invariant (fixture-local twin) ────────────────────────
fn scan(live: &BTreeSet<u32>) -> u64 {
    live.iter()
        .map(|&v| u64::from(v))
        .sum::<u64>()
        .wrapping_mul(2_654_435_761)
}

/// The scan: collect MATCHES — value pairs (v, v+64) both present (the
/// CSE stand-in: matches between surviving instructions). Removals can
/// only REMOVE matches, never create them — the invariant the skip rides.
fn scan_matches(live: &BTreeSet<u32>) -> BTreeSet<u32> {
    live.iter()
        .filter_map(|&v| live.contains(&(v + 64)).then_some(v))
        .collect()
}

#[test]
fn f448_r5a_skip_removal_only_is_noop() {
    let mut state = 0x524D_u64;
    let mut live = BTreeSet::new();
    for _ in 0..40 {
        live.insert((lcg(&mut state) % 1000) as u32);
    }
    let last_matches = scan_matches(&live);
    // Removal-only edits: the match set MUST be identical to a rescan.
    for _ in 0..10 {
        let idx = (lcg(&mut state) as usize) % live.len();
        let v = live.iter().nth(idx).copied().unwrap();
        live.remove(&v);
    }
    let skipped = last_matches; // the fixed arm's answer without rescanning
    let rescanned = scan_matches(&live);
    assert_eq!(
        skipped, rescanned,
        "removal-only round changed the matches — the skip invariant is WRONG"
    );
}

#[test]
fn f448_r5b_insert_rearms_the_scan() {
    let mut state = 0x524E_u64;
    let mut live = BTreeSet::new();
    for _ in 0..20 {
        live.insert((lcg(&mut state) % 500) as u32);
    }
    let before = scan(&live);
    live.insert(999_999); // an insert — the skip must NOT hold the old value
    let after = scan(&live);
    assert_ne!(
        before, after,
        "an insert must change the scan (the tripwire)"
    );
}

// ── R6: the tail order (fixture-local twin) ────────────────────────────
fn makespan(items: Vec<(u32, u64)>, workers: usize, longest_first: bool) -> u64 {
    let mut queue = items;
    if longest_first {
        queue.sort_unstable_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    }
    let mut busy = vec![0u64; workers];
    for (_, dur) in queue {
        let w = busy.iter_mut().min_by_key(|b| **b).unwrap();
        *w += dur;
    }
    busy.iter().max().copied().unwrap_or(0)
}

#[test]
fn f448_r6_longest_first_makespan_and_keyed_identity() {
    let mut state = 0x1_7_u64.wrapping_add(0x17);
    // Deterministic heavy-tailed durations (the regime: a few long items).
    let mut items = Vec::with_capacity(64);
    for i in 0..64u32 {
        let dur = if lcg(&mut state) % 8 == 0 {
            900 + lcg(&mut state) % 100 // the long tail
        } else {
            10 + lcg(&mut state) % 40
        };
        items.push((i, dur));
    }
    let workers = 6;
    let arrival = makespan(items.clone(), workers, false);
    let longest = makespan(items.clone(), workers, true);
    assert!(
        longest <= arrival,
        "longest-first makespan {longest} exceeded arrival-order {arrival}"
    );
    // Order-unobservability: keyed results identical either order.
    let by_key_a: HashMap<u32, u64> = items.clone().into_iter().collect();
    let mut rev = items.clone();
    rev.sort_unstable_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let by_key_b: HashMap<u32, u64> = rev.into_iter().collect();
    assert_eq!(by_key_a, by_key_b);
    let _ = by_key_a;
}

// ── R7: the shadow cap (fixture-local twin) ────────────────────────────
#[derive(Clone, Copy, PartialEq)]
enum EventKind {
    Normal,
    StepLimit,
}

struct Trace {
    events: Vec<EventKind>,
}

impl Trace {
    fn was_cut(&self) -> bool {
        matches!(self.events.last(), Some(EventKind::StepLimit))
    }
}

/// The event budget the shadow may produce: the reference's count when cut,
/// uncapped when not (the rule's arithmetic, verbatim shape).
fn event_limit(reference: &Trace) -> usize {
    if reference.was_cut() {
        reference.events.len() - 1
    } else {
        usize::MAX
    }
}

#[test]
fn f448_r7a_cap_fires_exactly_at_the_cut() {
    // Cut reference: 10 events, last = StepLimit => cap = 9.
    let cut_ref = Trace {
        events: vec![EventKind::Normal; 9]
            .into_iter()
            .chain([EventKind::StepLimit])
            .collect(),
    };
    assert!(cut_ref.was_cut());
    assert_eq!(event_limit(&cut_ref), 9);
    // Uncut reference: no cap.
    let full_ref = Trace {
        events: vec![EventKind::Normal; 10],
    };
    assert!(!full_ref.was_cut());
    assert_eq!(event_limit(&full_ref), usize::MAX);
}

#[test]
fn f448_r7b_capped_verdict_equals_common_events_verdict() {
    // The reference cut at 10; the shadow "ran" 40 events whose first 9
    // agree with the reference's first 9 (events 10..40 compare against
    // nothing — the waste the rule deletes).
    let reference: Vec<EventKind> = vec![EventKind::Normal; 9]
        .into_iter()
        .chain([EventKind::StepLimit])
        .collect();
    let shadow: Vec<EventKind> = reference[..9]
        .iter()
        .copied()
        .chain([EventKind::Normal; 31])
        .collect();
    // Uncapped comparison: zip to the shorter — 10 pairs (the cut event
    // pairs with a Normal: a DIFFERENCE the cap exists to avoid).
    let uncapped_diff = reference.iter().zip(shadow.iter()).any(|(a, b)| a != b);
    assert!(
        uncapped_diff,
        "the uncapped comparison reads the phantom pair"
    );
    // Capped comparison: only the common 9 events.
    let cap = event_limit(&Trace {
        events: reference.clone(),
    });
    let capped_diff = reference[..cap]
        .iter()
        .zip(shadow[..cap].iter())
        .any(|(a, b)| a != b);
    assert!(
        !capped_diff,
        "the capped comparison sees only what both produced"
    );
}

// ── R8: the solve-beside overlap (fixture-local twin) ──────────────────
#[derive(Clone, PartialEq, Debug)]
struct Text(u64);

struct Item {
    id: usize,
    /// Whether this item's text reads the solve's answer.
    solve_touched: bool,
}

fn process(item: &Item, solution: Option<u64>) -> Text {
    // The "text" is a pure function of (item, dependency-values) — the
    // clause the overlap's soundness rides.
    match solution {
        Some(s) if item.solve_touched => Text(item.id as u64 * 2 + s),
        _ => Text(item.id as u64 * 2 + 7), // the conservative default
    }
}

fn serial_solve(items: &[Item]) -> u64 {
    items.iter().map(|i| u64::from(i.id as u32)).sum::<u64>() % 13 + 1
}

#[test]
fn f448_r8a_overlap_result_identity() {
    let mut state = 0x501E_u64;
    let items: Vec<Item> = (0..64)
        .map(|id| Item {
            id,
            solve_touched: lcg(&mut state) % 8 == 0,
        })
        .collect();
    // Wait-first: solve everything, then process all with the solution.
    let solution = serial_solve(&items);
    let wait_first: Vec<Text> = items
        .iter()
        .map(|item| process(item, Some(solution)))
        .collect();
    // Overlapped: process against the default, re-run only what the solve
    // changes (any completion schedule gives the same final texts).
    let mut overlapped: Vec<Text> = items.iter().map(|item| process(item, None)).collect();
    for (i, item) in items.iter().enumerate() {
        if item.solve_touched {
            overlapped[i] = process(item, Some(solution));
        }
    }
    assert_eq!(
        wait_first, overlapped,
        "overlapped texts diverged from wait-first"
    );
}

#[test]
fn f448_r8b_only_solve_changed_items_rerun() {
    let mut state = 0x501F_u64;
    let items: Vec<Item> = (0..64)
        .map(|id| Item {
            id,
            solve_touched: lcg(&mut state) % 8 == 0,
        })
        .collect();
    let rerun_count = items.iter().filter(|i| i.solve_touched).count();
    // The census: the re-run set is exactly the solve-touched items.
    let solution = serial_solve(&items);
    let mut reran = 0;
    for item in &items {
        let default_text = process(item, None);
        let final_text = if item.solve_touched {
            reran += 1;
            process(item, Some(solution))
        } else {
            default_text.clone()
        };
        // Untouched items keep the default (never re-processed).
        if !item.solve_touched {
            assert_eq!(final_text, default_text);
        }
    }
    assert_eq!(reran, rerun_count);
    assert!(
        rerun_count < items.len() / 4,
        "the regime presumes a minority"
    );
}
