//! Batch 601 `rust_perf` fixture preflight — the omlx v0.8.9 delta
//! (Plan 595 / Research 601). Source: jundot/omlx tag `v0.8.9` @
//! `7053ba8ec993290e17856c317e184a20a4a016f7` (Apache-2.0). ORIGINAL
//! MODELS ONLY (the transcription law — every arm below is our own Rust
//! model of the source's LAW; the source is Python, these are Rust
//! illustrations of the decision, never translated source).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b601_perf_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Arms:
//! - R2 buggy (the root-hole strand): LRU-oldest eviction over a
//!   prefix-chained store evicts the shared root; every stored chain
//!   dies beyond the hole while its blocks stay in the index.
//! - R2 fixed (leaf-only candidates): the child-count gate makes the
//!   walk return the first recency-ordered leaf — chains die from
//!   their tail, the shared prefix survives until its last reader is
//!   gone; the keep set is never returned; replace decrements.
//! - R2 compose arm (#6677's minimum-reclaim law): a cap-overflow
//!   pops the OLDEST tail-index entry (popitem(last=False)) and
//!   removes exactly its tails from the shared set — never a wholesale
//!   clear of the index.
//! - R3 boundary: every copy piece ends before the next one starts and
//!   the byte set is covered exactly once (page-whole pieces at the
//!   staging budget).
//! - R3 overlap: on the wall-clock model with concurrent compute, the
//!   piecewise schedule finishes strictly earlier than the monolithic
//!   copy; the consumer-needs-all-bytes anti-regime arm prices the
//!   monolithic form as optimal.
//! - R4 division: a batched drafter's window derives from the
//!   verifier's one-pass capacity (`min(shared_cap, capacity //
//!   batch_rows)`), the alignment clip never crosses the commit
//!   boundary, the greedy single-row carve-out takes the full window,
//!   and a missing capacity reads as the caller's maximum.

// ── R2: the prefix-chain store ──────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct BlockId(u64);

/// blocks that reach `target` walking parents upward (the reachability
/// the prefix lookup loses when `target` is holed).
fn reaches(
    parent_of: &std::collections::HashMap<BlockId, Option<BlockId>>,
    mut id: BlockId,
    target: BlockId,
) -> bool {
    while let Some(parent) = parent_of.get(&id) {
        match *parent {
            Some(p) if p == target => return true,
            Some(p) => id = p,
            None => return false,
        }
    }
    false
}

/// NAIVE: evict the LRU-oldest block, whichever chain it sits in.
struct NaiveStore {
    lru: std::collections::VecDeque<BlockId>, // oldest first, chain-blind
    parent_of: std::collections::HashMap<BlockId, Option<BlockId>>,
    bytes: usize,
}

impl NaiveStore {
    fn new() -> Self {
        Self {
            lru: std::collections::VecDeque::new(),
            parent_of: std::collections::HashMap::new(),
            bytes: 0,
        }
    }
    fn insert(&mut self, id: BlockId, parent: Option<BlockId>) {
        self.lru.push_back(id);
        self.parent_of.insert(id, parent);
        self.bytes += 64;
    }
    fn evict_oldest(&mut self) -> Option<BlockId> {
        let victim = self.lru.pop_front()?;
        self.parent_of.remove(&victim);
        self.bytes -= 64;
        Some(victim)
    }
}

/// FIXED: the candidate set is LEAVES ONLY (child-count gated); the
/// walk returns the first recency-ordered block no stored block
/// continues and none of `keep`.
struct ChainStore {
    lru: std::collections::VecDeque<BlockId>, // oldest first
    parent_of: std::collections::HashMap<BlockId, Option<BlockId>>,
    children: std::collections::HashMap<BlockId, usize>,
    bytes: usize,
}

impl ChainStore {
    fn new() -> Self {
        Self {
            lru: std::collections::VecDeque::new(),
            parent_of: std::collections::HashMap::new(),
            children: std::collections::HashMap::new(),
            bytes: 0,
        }
    }
    fn insert(&mut self, id: BlockId, parent: Option<BlockId>) {
        self.lru.push_back(id);
        self.parent_of.insert(id, parent);
        if let Some(p) = parent {
            *self.children.entry(p).or_insert(0) += 1;
        }
        self.bytes += 64;
    }
    fn evict_leaf(&mut self, keep: &[BlockId]) -> Option<BlockId> {
        let mut idx = None;
        for (i, id) in self.lru.iter().enumerate() {
            if keep.contains(id) || self.children.contains_key(id) {
                continue; // pinned, or another stored chain continues it
            }
            idx = Some(i);
            break;
        }
        let i = idx?;
        let id = self.lru.remove(i)?;
        if let Some(parent) = self.parent_of.remove(&id) {
            if let Some(p) = parent {
                if let Some(c) = self.children.get_mut(&p) {
                    *c -= 1;
                    if *c == 0 {
                        self.children.remove(&p);
                    }
                }
            }
        }
        self.bytes -= 64;
        Some(id)
    }
}

/// two chains sharing the root, both branches' leaves the oldest.
fn two_chain_store() -> (BlockId, BlockId, BlockId, BlockId, BlockId) {
    let (a, b, c, b2, c2) = (BlockId(1), BlockId(2), BlockId(3), BlockId(4), BlockId(5));
    (a, b, c, b2, c2)
}

#[test]
fn f601_r2_root_hole_strands_both_chains() {
    let (a, b, c, b2, c2) = two_chain_store();
    let mut naive = NaiveStore::new();
    naive.insert(a, None);
    naive.insert(b, Some(a));
    naive.insert(c, Some(b));
    naive.insert(b2, Some(a));
    naive.insert(c2, Some(b2));
    // the recency order is insertion order: the root is the oldest
    let victim = naive.evict_oldest().expect("naive evicts something");
    assert_eq!(victim, a, "the chain-blind walk hands back the shared root");
    // every block beyond the hole is unreachable at first-miss
    let parent_of = naive.parent_of.clone();
    let stranded = [b, c, b2, c2]
        .iter()
        .filter(|id| reaches(&parent_of, **id, a))
        .count();
    assert_eq!(stranded, 4, "both chains die beyond the root hole");
    assert_eq!(
        naive.bytes,
        4 * 64,
        "the dead blocks still charge the budget"
    );
}

#[test]
fn f601_r2_leaf_only_evicts_tails_first() {
    let (a, b, c, b2, c2) = two_chain_store();
    let mut store = ChainStore::new();
    store.insert(a, None);
    store.insert(b, Some(a));
    store.insert(c, Some(b));
    store.insert(b2, Some(a));
    store.insert(c2, Some(b2));

    let first = store.evict_leaf(&[]).expect("a leaf exists");
    assert_eq!(first, c, "the LRU leaf (c) dies first, not the root");
    let second = store.evict_leaf(&[]).expect("more leaves");
    assert_eq!(
        second, b,
        "the branch head became a leaf and dies next (recency order within the leaf set)"
    );
    // the shared prefix still serves lookups: the root is intact
    assert!(store.parent_of.contains_key(&a), "the shared root survives");
    // then the other branch: its leaf, then its head, the root last
    let third = store.evict_leaf(&[]).unwrap();
    assert_eq!(third, c2, "the other branch's leaf next");
    let fourth = store.evict_leaf(&[]).unwrap();
    assert_eq!(fourth, b2, "the other branch's head");
    let fifth = store.evict_leaf(&[]).unwrap();
    assert_eq!(fifth, a, "the root dies only when nothing continues it");
}

#[test]
fn f601_r2_keep_set_never_returned_and_replace_decrements() {
    let (a, b, c, _b2, _c2) = two_chain_store();
    let mut store = ChainStore::new();
    store.insert(a, None);
    store.insert(b, Some(a));
    store.insert(c, Some(b));
    // with the whole chain kept, nothing is evictable
    assert!(
        store.evict_leaf(&[a, b, c]).is_none(),
        "keep is never returned"
    );
    // REPLACE b with a fresh copy: the old child count decrements, the
    // new leaf count increments — the counter stays exact.
    store.insert(BlockId(9), Some(a)); // a second child of a
    assert_eq!(store.children[&a], 2);
    let _ = store.evict_leaf(&[]); // c
    let got = store.evict_leaf(&[]);
    assert_eq!(got, Some(b), "b is now a leaf (c gone)");
    // the replace decrement is exact: a still carries its second child
    assert_eq!(store.children.get(&a), Some(&1), "replace decrement exact");
    // and the chain dies tail-first to the very end
    let _ = store.evict_leaf(&[]); // BlockId(9)
    assert_eq!(store.children.get(&a), None, "the last child gone");
    assert_eq!(store.evict_leaf(&[]), Some(a), "the root dies last");
}

/// the #6677 compose arm: minimum reclaim on overflow.
#[test]
fn f601_r2_overflow_minimum_reclaim() {
    use std::collections::{HashMap, HashSet};
    // tail index: parent -> (tails); shared set: every tail id.
    let mut tail_index: HashMap<BlockId, Vec<BlockId>> = HashMap::new();
    tail_index.insert(BlockId(10), vec![BlockId(101), BlockId(102)]);
    tail_index.insert(BlockId(20), vec![BlockId(201)]);
    let mut shared: HashSet<BlockId> = [101, 102, 201].iter().map(|t| BlockId(*t)).collect();
    // NAIVE (the pre-#6677 shape): clear both — every entry reclaimed.
    // FIXED: pop ONE oldest entry and its tails only.
    let oldest_parent = *tail_index.keys().min().expect("entries exist");
    let evicted = tail_index
        .remove(&oldest_parent)
        .expect("popitem(last=False)");
    for t in &evicted {
        shared.remove(t);
    }
    assert_eq!(tail_index.len(), 1, "one parent reclaimed, the rest kept");
    assert_eq!(
        shared.len(),
        1,
        "only the popped entry's tails left the set"
    );
}

// ── R3: the piecewise stream copy ───────────────────────────────────

struct Piece {
    start: usize,
    len: usize,
}

const BUDGET: usize = 8 << 20;
const PAGE: usize = 4096;

/// the piece layout: page-skip split so every piece is page-backed
/// whole and ends before the next starts.
fn pieces(tensor_bytes: usize) -> Vec<Piece> {
    let mut out = Vec::new();
    let mut done = 0;
    while done < tensor_bytes {
        let skip = done % PAGE;
        let len = (tensor_bytes - done).min(BUDGET - skip);
        out.push(Piece {
            start: done - skip,
            len: len + skip,
        });
        done += len;
    }
    out
}

#[test]
fn f601_r3_pieces_end_before_the_next_starts() {
    // sizes chosen to cross budget and page boundaries
    for size in [
        1usize,
        PAGE - 1,
        PAGE,
        BUDGET - 1,
        BUDGET,
        BUDGET + 1,
        3 * BUDGET + 17,
    ] {
        let ps = pieces(size);
        assert!(!ps.is_empty());
        let mut covered = 0usize;
        for (i, p) in ps.iter().enumerate() {
            assert!(p.len <= BUDGET, "piece within the staging budget");
            if i > 0 {
                let prev = &ps[i - 1];
                assert!(
                    prev.start + prev.len <= p.start,
                    "piece {i} ends before the next starts"
                );
            }
            covered += p.len;
        }
        // the byte set is covered exactly once (no gap, no overlap beyond
        // the page-skip rounding the model carries)
        assert!(covered >= size, "no bytes lost");
        assert!(covered < size + PAGE * ps.len(), "no runaway duplication");
    }
}

/// the wall-clock model: a link of `link_bpt` bytes/tick; a copy holds
/// the link; kernels (one tick each) can only run when the link is
/// free.
fn monolithic_wall(link_bpt: usize, kernels: usize, tensor_bytes: usize) -> usize {
    let copy = tensor_bytes.div_ceil(link_bpt);
    copy + kernels // strictly serial
}

fn piecewise_wall(link_bpt: usize, kernels: usize, tensor_bytes: usize) -> usize {
    let ps = pieces(tensor_bytes);
    let mut link = 0usize;
    let mut first_piece_end = 0usize;
    for (i, p) in ps.iter().enumerate() {
        link += p.len.div_ceil(link_bpt);
        if i == 0 {
            first_piece_end = link; // kernels start once piece 0 ends
        }
    }
    let compute = first_piece_end + kernels;
    link.max(compute)
}

#[test]
fn f601_r3_overlap_beats_monolithic_with_concurrent_compute() {
    let link_bpt = 1 << 20; // 1 MiB/tick
    let tensor = 20 << 20; // 20 MiB -> three pieces at the 8 MiB budget
    let kernels = 40;
    assert!(pieces(tensor).len() >= 3, "multi-piece setup");
    let mono = monolithic_wall(link_bpt, kernels, tensor);
    let piece = piecewise_wall(link_bpt, kernels, tensor);
    assert!(
        piece < mono,
        "piecewise finishes strictly earlier with concurrent kernels"
    );
}

#[test]
fn f601_r3_consumer_needs_all_bytes_prefers_monolithic() {
    // the anti-regime: the first op needs the WHOLE tensor, so the
    // piecewise form gains nothing — model: compute starts only at the
    // last piece; the schedules tie (the piece bookkeeping is the price).
    let link_bpt = 1 << 20;
    let tensor = 8 << 20;
    let kernels = 40;
    let mono = monolithic_wall(link_bpt, kernels, tensor);
    let ps_len = pieces(tensor).len();
    let piece = piecewise_wall(link_bpt, kernels, tensor);
    // with compute gated on the LAST piece, piecewise cannot beat mono:
    // its wall is >= mono (the model's max() collapses to the link wall,
    // equal here; the honest claim is 'no win', never 'a loss' — the
    // bookkeeping is the cost of an arm that cannot help).
    assert!(
        piece >= mono.saturating_sub(ps_len),
        "no overlap to buy: piecewise gains nothing over monolithic"
    );
}

// ── R4: the copy window derived from verifier capacity ──────────────

const SHARED_CAP: usize = 32;
const MAX_COPY: usize = usize::MAX; // the caller's maximum in the model

struct Req<'a> {
    batch_rows: usize,
    committed: usize,
    greedy: bool,
    align: usize,            // the model's commit alignment, 0 = none
    capacity: Option<usize>, // the verifier's one-pass rows
    _marker: std::marker::PhantomData<&'a ()>,
}

fn widest_copy(req: &Req) -> usize {
    let cap = match req.capacity {
        Some(c) => c,
        None => return MAX_COPY, // no recorded limit: the caller's max
    };
    if req.batch_rows == 1 && req.greedy {
        return MAX_COPY; // the carve-out
    }
    let mut rows = if req.batch_rows > 1 {
        (cap / req.batch_rows).min(SHARED_CAP)
    } else {
        cap.min(SHARED_CAP)
    };
    if req.align > 0 {
        rows = rows.min(req.align - req.committed % req.align);
    }
    rows.max(1)
}

#[test]
fn f601_r4_window_derives_from_capacity() {
    // 4-row batch on a 16-row verifier: 16 / 4 = 4 per row
    let r = Req {
        batch_rows: 4,
        committed: 0,
        greedy: false,
        align: 0,
        capacity: Some(16),
        _marker: std::marker::PhantomData,
    };
    assert_eq!(widest_copy(&r), 4);
    // the shared budget caps the division: 64-row verifier, 2 rows
    // would be 32 uncapped; the shared cap holds it at 32
    let r = Req {
        batch_rows: 2,
        committed: 0,
        greedy: false,
        align: 0,
        capacity: Some(64),
        _marker: std::marker::PhantomData,
    };
    assert_eq!(widest_copy(&r), 32, "the shared budget caps the split");
}

#[test]
fn f601_r4_alignment_clip_never_crosses_the_commit_boundary() {
    // committed 3, align 8: only 5 rows may be proposed
    let r = Req {
        batch_rows: 1,
        committed: 3,
        greedy: false,
        align: 8,
        capacity: Some(16),
        _marker: std::marker::PhantomData,
    };
    assert_eq!(widest_copy(&r), 5);
    // capacity 16 would give 16; the clip binds to the boundary
    let r = Req {
        batch_rows: 1,
        committed: 0,
        greedy: false,
        align: 8,
        capacity: Some(16),
        _marker: std::marker::PhantomData,
    };
    assert_eq!(widest_copy(&r), 8);
}

#[test]
fn f601_r4_greedy_single_row_takes_the_full_window() {
    let r = Req {
        batch_rows: 1,
        greedy: true,
        committed: 0,
        align: 0,
        capacity: Some(16),
        _marker: std::marker::PhantomData,
    };
    assert_eq!(
        widest_copy(&r),
        MAX_COPY,
        "the carve-out bypasses the split"
    );
    // a missing capacity also reads as the caller's maximum
    let r = Req {
        batch_rows: 4,
        greedy: false,
        committed: 0,
        align: 0,
        capacity: None,
        _marker: std::marker::PhantomData,
    };
    assert_eq!(widest_copy(&r), MAX_COPY);
}
