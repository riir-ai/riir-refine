//! Entries slice — Batch 601 (2026-12-23): the `jundot/omlx` `v0.8.9`
//! delta mining batch (Plan 595 / Research 601 — verdict YES B− corpus
//! delta, delegated-owner gate session `6bcf8e17` r1 AGREE). THE
//! `rust_perf` HALF: THREE rules:
//!
//! - `persistent-chain-store-evicts-leaves-child-count-gated`
//!   (caching) — a prefix-chain store's eviction candidates are LEAF
//!   blocks only (child-count-gated); evicting a block another stored
//!   chain continues strands everything beyond the hole at first-miss.
//! - `stream-copy-piecewise-ends-before-next-piece` (io) — split a
//!   stream copy into bounded pieces that each END before the next
//!   starts, so concurrent kernels get the copy engine between pieces.
//! - `copy-window-scales-with-verifier-capacity` (caching) — a
//!   batched copy-drafter's window is DERIVED from the verifier's
//!   one-pass capacity (divided across the batch rows, clipped to the
//!   commit alignment, bypassed on the greedy single-row carve-out),
//!   never a constant.
//!
//! Source: jundot/omlx tag `v0.8.9` =
//! `7053ba8ec993290e17856c317e184a20a4a016f7` (Apache-2.0; read-only
//! clone `.raw/omlx`, checkout verified at the pin this batch; the 6th
//! window on the family — prior coverage B84/B94/B114/B543). Every
//! quote byte-verified at the pin; every fix-shaped row is PRESENT at
//! the pin — decision content, never an outbound-PR lead. All rules
//! suggestion-only NotBenchable-by-domain (streamed-prefill wall clock
//! / cache metrics / drafter acceptance — the Batch-136 annotation
//! class). Fixtures: `corpus/fixtures/b601_perf_fixtures.rs` —
//! ORIGINAL models only, standalone debug AND -O. Dedup greps re-run
//! at authoring HEAD `9d98d539`; results recorded in-rule.
use crate::domains::rust_perf::PerfRule;

/// Data table, not logic - grows with distillation batches.
#[allow(clippy::too_many_lines)]
pub(super) fn entries() -> Vec<PerfRule> {
    vec![
        // ── caching: the leaf-only candidate set for a prefix-chain store ──
        PerfRule {
            rule_id: "persistent-chain-store-evicts-leaves-child-count-gated".to_string(),
            name: "an LRU-evicted store whose keys form PREFIX CHAINS (each block's identity derived from its parent's, so a consumer's match starts at the root and stops at the first missing link) gates its eviction candidates by CHILD COUNT: the walk over the recency order returns the first block no stored block continues (the `_children` counter incremented on insert, decremented on remove/replace), because evicting a block another stored chain continues silently strands that chain beyond the hole — every later block of it becomes unreachable at the parent's first-miss while its bytes and its budget entry stay — so a chain dies from its TAIL and a pinned set is never returned; the naive oldest-first eviction breaks stored chains from the middle and the wholesale clear-on-cap throws away every survivor to reclaim one entry's worth of bytes".to_string(),
            category: "caching".to_string(),
            buggy_code: r#"// NAIVE: evict the LRU-oldest block, whichever chain it sits in.
// The store holds two chains that share the root: A -> B -> C and
// A -> B' -> C'. The root went oldest (nothing read it since the
// branches diverged), so the naive walk hands it back — and BOTH
// chains lose everything beyond the hole: a lookup matching A then
// missing at the NEXT link can never reach C or C', while C and C'
// still sit in the index charging their bytes to the budget.
#![allow(dead_code)]

use std::collections::{HashMap, VecDeque};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct BlockId(u64);

struct NaiveStore {
    lru: VecDeque<BlockId>, // oldest first, no structure awareness
    index: HashMap<BlockId, Option<BlockId>>, // id -> parent
    bytes: usize,
    cap: usize,
}

impl NaiveStore {
    fn evict_one(&mut self) -> Option<BlockId> {
        loop {
            let victim = *self.lru.front()?; // oldest, chain-blind
            self.lru.pop_front();
            self.bytes -= 64;
            return Some(victim); // may be any block's parent
        }
    }
}

// after evicting the root, lookups can never match past it:
// match(root) hits, match(child) misses — C and C' are dead weight
fn unreachable_after_root_hole(store: &NaiveStore, root: BlockId) -> usize {
    // every block whose parent chain passes through the evicted root
    store
        .index
        .iter()
        .filter(|(id, _)| **id != root && reaches(store, **id, root))
        .count()
}

fn reaches(store: &NaiveStore, mut id: BlockId, target: BlockId) -> bool {
    while let Some(parent) = store.index.get(&id) {
        if *parent == Some(target) {
            return true;
        }
        match parent {
            Some(p) => id = *p,
            None => return false,
        }
    }
    false
}
"#.to_string(),
            fixed_code: r#"// FIXED: the candidate set is LEAVES ONLY — a child-count map
// incremented on insert, decremented on remove/replace; the eviction
// walk returns the first recency-ordered block with count 0 (and not
// pinned), so a chain dies from its tail and every shared prefix
// survives until its LAST reader is gone. The bytes stay reachable
// while anything continues them.
#![allow(dead_code)]

use std::collections::{HashMap, VecDeque};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct BlockId(u64);

struct ChainStore {
    lru: VecDeque<BlockId>, // oldest first
    index: HashMap<BlockId, Option<BlockId>>, // id -> parent
    children: HashMap<BlockId, usize>, // parent -> live children
    pinned: Vec<BlockId>,
    bytes: usize,
    cap: usize,
}

impl ChainStore {
    fn insert(&mut self, id: BlockId, parent: Option<BlockId>) {
        self.index.insert(id, parent);
        self.lru.push_back(id);
        if let Some(p) = parent {
            *self.children.entry(p).or_insert(0) += 1;
        }
        self.bytes += 64;
    }

    fn evict_leaf(&mut self, keep: &[BlockId]) -> Option<BlockId> {
        for id in &self.lru {
            if keep.contains(id) || self.children.contains_key(id) {
                continue; // pinned, or another stored chain continues it
            }
            let id = *id;
            self.lru.retain(|b| *b != id);
            if let Some(parent) = self.index.remove(&id) {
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
            return Some(id); // a leaf: nothing beyond it is lost
        }
        None
    }
}

// the tail dies first: evicting leaves repeatedly removes C then C'
// then B/B' — the shared root A survives until nothing continues it
"#.to_string(),
            context_notes: Some(r"Grade B− decision content, suggestion-only NotBenchable-by-domain — the win metric is the serving-cache hit rate / reclaimed-bytes-per-eviction under prefix-lookup traffic (source-reported, cross-silicon provenance never a bar); no validator host prices it (the Batch-136 annotation class, bench_spec None; the fixture arms are the counted G1). SOURCE: jundot/omlx tag v0.8.9 @ 7053ba8ec993290e17856c317e184a20a4a016f7 (Apache-2.0; clone `.raw/omlx`, checkout verified at the pin THIS batch) — omlx/cache/paged_ssd_cache.py: `lru_leaf` (…/paged_ssd_cache.py:1415-1424) verbatim 'Least recently used block that no indexed block continues.' + 'A prefix match starts at the root and stops at the first miss, so a chain is evicted from its tail. A block in ``keep`` is never returned.' — the walk `for block_hash in self._lru: if block_hash not in keep and block_hash not in self._children: return …` IS the child-count gate over the recency order; `_children: Counter[bytes | None]` (:1294) incremented on insert (:1321 `self._children[metadata.parent_hash] += 1`), decremented in `_drop_child` (:1328-1330) on remove/replace. THE EVICTION LOOP `_evict_tracked_until_size` (:5317-5356) takes `self._directory_index.lru_leaf(keep)` per round beside the sidecar `lru_entry`, ordered by last_access — a leaf-only candidate set walked in recency order. THE DEFECT SHAPE (the naive side): any oldest-first eviction over a prefix-chained store can return a block another stored chain continues; the consumer's prefix match stops at the first miss, so everything beyond the hole is unreachable while it still charges the budget — the loss is silent (no error; just dead bytes and lost hits). THE COMPOSE CITE (the store's own cap-overflow fix, #6677 = commit 7f2e355c 'fix(cache): evict oldest tail-index parent instead of clearing all (#6677)'): the tail-index overflow path replaced the wholesale `self._tail_index.clear()` + `self._shared_tails.clear()` with `_, evicted = self._tail_index.popitem(last=False)` + `self._shared_tails.difference_update(evicted)` plus `self._tail_index.move_to_end(parent_hash)` on touch — the clear-all-vs-evict-oldest-entry axis at the SAME store family (one entry reclaimed per overflow instead of every entry); the compose law: reclaim the MINIMUM that restores the invariant, never reset the shared structure wholesale. REGIME: any recency-evicted store whose keys form chains looked up by prefix-walk (paged KV/prefix caches keyed by chained content hashes, trie-shaped dedup stores, versioned blob chains where a child names its parent). ANTI-REGIMES: flat key-value stores with no chain semantics (any LRU victim is as good as any other — the child map is pure overhead); stores whose consumers scan the whole index rather than walking from a root (a hole costs one lookup, not a subtree); single-chain stores (the only leaf IS the tail — the gate is vacuous); stores where eviction NEVER runs under live readers (cold archival compaction can walk freely). ⛔ KINSHIP (all adjudicated in-rule, compose-never-merge): (1) entries_129 `evict-running-request-tail-first-protect-prefix` — THAT owns the PER-REQUEST eviction ORDER under pressure (a live request's chunks go tail-first so the running request keeps its prefix); THIS owns the SHARED-STORE candidate SET (which blocks are evictable AT ALL, child-count-gated, across all stored chains) — an eviction policy can carry both (order within the leaf set, set integrity across chains); neither owns the other's axis. (2) entries_133 `two-class-eviction-unleased-before-leased` — THAT splits candidates by RETENTION CLASS (unleased index drained before leased, read-leased never a candidate); THIS splits by STRUCTURE (leaf vs continued) — the two gates compose on the same walk (a leaf that is also unleased and unpinned is the ideal victim). (3) entries_99 `cache-restore-adopt-or-drop-whole-entry` — THAT owns restore-side all-or-nothing of an artifact SET; THIS owns the eviction-side structural integrity of a chain — different phases of the same family, cite. (4) the #6677 compose cite above is the store's own second law (minimum reclaim), carried as the in-rule compose not a separate rule. DEDUP (re-run at authoring HEAD 9d98d539, 3+ vocabularies): grep `lru_leaf|leaf block|child.count|_children` over src/domains → ZERO owners (entries_66's 'child records' prose is the last-key memo, unrelated); grep `chain evict|prefix chain|evict.*tail|tail-first` → entries_129 R4 (the per-request order) + entries_133 (the class split) only; grep `wholesale.*clear|clear.*all.*evict|popitem` → ZERO owners of the minimum-reclaim axis; the reviewer's independent wide re-greps concurred at the verdict. UPSTREAM: present at the pin (their own landed machinery) — decision content, never a PR. Fixture: corpus/fixtures/b601_perf_fixtures.rs f601_r2 (the root-hole strand arm: naive evicts the shared root and both chains die beyond it while the fixed form's first evictions are the leaves; the pinned-keep arm; the replace-decrement arm; the cap-overflow compose arm: popitem-oldest + difference_update reclaims one parent's tails, never clears the index). Batch 601 / Plan 595 / Research 601.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── io: piecewise stream copies that end before the next starts ──
        PerfRule {
            rule_id: "stream-copy-piecewise-ends-before-next-piece".to_string(),
            name: "a host-to-device stream copy that runs beside concurrent kernels is shaped as BOUNDED PIECES that each END before the next one starts — the piece size is capped by the staging block budget per piece (`size = min(remaining, READ_BYTES − page_skip)`, the page-skip split so every piece is page-backed whole), the copies are submitted per piece and the consumer waits per piece — so the copy engine yields the link between pieces and the kernels queued meanwhile run inside the gaps, instead of one long copy holding the link until it finishes and starving every kernel behind it".to_string(),
            category: "io".to_string(),
            buggy_code: r#"// NAIVE: one copy of the whole tensor holds the link; every kernel
// queued meanwhile waits for ALL of it. The compute queue is idle for
// the whole transfer even though it only needs the FIRST rows.
#![allow(dead_code)]

struct FakeGpu {
    link_bytes_per_tick: usize,
    copy_ticks: usize, // busy until the whole copy lands
    kernel_ticks: usize,
}

impl FakeGpu {
    /// one monolithic copy: the link is busy for the whole tensor
    fn copy_whole_then_run(&self, tensor_bytes: usize, kernels: usize) -> usize {
        let copy = tensor_bytes.div_ceil(self.link_bytes_per_tick);
        let run = kernels * self.kernel_ticks;
        copy + run // strictly serial: the kernels start only at the end
    }
}
"#.to_string(),
            fixed_code: r#"// FIXED: the copy is split into bounded pieces that each END before
// the next starts (piece size = min(remaining, BUDGET − page_skip),
// page-aligned whole), submitted per piece — the link frees between
// pieces and the queued kernels run in the gaps. Same bytes, same
// order; the wall drops to the interleaved schedule.
#![allow(dead_code)]

struct Piece {
    start: usize, // absolute byte offset, ascending
    len: usize,   // <= BUDGET; ends before the next piece starts
}

const BUDGET: usize = 8 << 20; // the staging block's read budget
const PAGE: usize = 4096;

/// the piece layout: every piece ends at or before the next one starts
fn pieces(tensor_bytes: usize) -> Vec<Piece> {
    let mut out = Vec::new();
    let mut done = 0;
    while done < tensor_bytes {
        let skip = (done) % PAGE;
        let len = (tensor_bytes - done).min(BUDGET - skip);
        out.push(Piece {
            start: done - skip,
            len: len + skip,
        });
        done += len;
    }
    out
}

fn interleaved_wall(
    link_bytes_per_tick: usize,
    kernel_ticks: usize,
    kernels: usize,
    tensor_bytes: usize,
) -> usize {
    let ps = pieces(tensor_bytes);
    let mut link = 0;
    let mut ready_at = 0; // the first piece lands after its own copy
    for (i, p) in ps.iter().enumerate() {
        link += p.len.div_ceil(link_bytes_per_tick);
        if i == 0 {
            ready_at = link; // kernels can start once piece 0 ends
        }
    }
    let compute = ready_at + kernels * kernel_ticks;
    link.max(compute) // copy and compute overlap after the first piece
}
"#.to_string(),
            context_notes: Some(r"Grade B− decision content, suggestion-only NotBenchable-by-domain — the win metric is the streamed-prefill wall clock beside concurrent kernels (source-reported; the compute/transfer overlap is hardware-scheduling behavior no CPU validator can price); bench_spec None, the fixture arms are the counted G1 (the overlap model + the boundary property are deterministic). SOURCE: jundot/omlx tag v0.8.9 @ 7053ba8ec993290e17856c317e184a20a4a016f7 (Apache-2.0; clone `.raw/omlx`, checkout verified at the pin THIS batch) — apps/omlx-cuda-helper/omlx_cuda_helper/streaming.py: the `LayerStream` docstring (:128-136) verbatim 'Every copy to the GPU is one small piece that ends before the next one starts: longer ones hold up the kernels that run meanwhile.' THE CODE BOUND (confirmed at T0 — the verdict's reviewer confirmed the docstring only): `_Layout.__init__` (:46-66) builds the piece list per tensor — `while done < tensor.nbytes: skip = (tensor.offset + done) % _PAGE; size = min(tensor.nbytes - done, checkpoint.READ_BYTES - skip); … pieces.append(_Piece(fd, page, skip, size, …))` (:56-62) — the cap is the staging block's read budget `READ_BYTES = 8 << 20` (checkpoint.py:25) MINUS the page skip, so every piece is page-backed whole and ends before the next begins; `_read_piece`/`_copy`/`_read_and_copy` (:262-306) submit and complete PER PIECE (`for piece, read in itertools.zip_longest(pieces, reads): … self._driver.copy(gpu + piece.on_gpu, host, piece.size)`); the compute side consumes the gaps (`run_group`'s in_turn walk interleaves layer forwards with the copy futures). THE LAW: the piece budget is the STAGING BLOCK's capacity per copy (not a magic constant) and the pieces are page-whole (the page-skip subtraction keeps every DMA page-backed), so the consumer can wait per piece and the link frees between pieces. THE TWO-REGIME PAIR (the transfer-shaping family's THIRD regime, adjudicated in-rule both directions): entries_131 `copy-plan-coalesces-contiguous-regions` owns the BULK regime — many fragments to one op per contiguous chain (per-op submission overhead dominates; fewer, bigger ops win); entries_108 `io-completion-batch-padded-to-interrupt-threshold` (the B427 R13) owns the BATCH-UP regime — pad steady io to the device's coalescing threshold so the completion trips the interrupt not the timer; THIS owns the CONCURRENT-COMPUTE regime — the copy shares the link with kernels that wait on its HEAD, so bounded pieces that end before the next starts buy overlap (fewer-bigger would STARVE the kernels; the regimes are keyed by what else waits on the transfer: nothing → coalesce; a completion-counter device → pad; concurrent compute → piece). A transfer can cross regimes by phase (prefill bulk → decode piecewise); the predicate is the concurrent-compute consumer, not the medium. REGIME: host-to-device (or cross-device) copies whose consumer kernels can start on the first piece (layer-streamed serving, staged uploads feeding pipelined compute, log/BLOB streaming beside ingestion). ANTI-REGIMES: copies whose consumer needs ALL bytes before the first op (no overlap to buy — one op is optimal, the coalesce regime); per-piece submission overhead that exceeds the overlap gained (tiny pieces on a high-latency link — keep pieces at the staging budget, never shrink to slices); DMA engines without per-piece completion (a fire-and-forget bulk pipe cannot yield mid-copy); transfers already overlapped by double-buffering at the application layer (the pieces add bookkeeping, not overlap). ⛔ KINSHIP: the two-regime pair above (compose both directions, never merge — the regime predicate decides); entries_02 reuse-allocation-clear (the staging block's own reuse is entries-family shape, cite); kernel `bytes-in-flight-concurrency-not-prefetch-ahead` (gpu_159 R3) prices concurrency by BYTES IN FLIGHT on the device side — THIS is the host-side copy-shaping counterpart (the piece count IS the in-flight granularity), cite. DEDUP (re-run at authoring HEAD 9d98d539, 3+ vocabularies): grep `piecewise|piece.*copy|ends before the next|split.*transfer` → ZERO owners (entries_142's 'piecewise arms' is the powf fidelity band, unrelated; entries_131 the coalesce owner confirmed); grep `concurrent kernels|overlap copy|copy engine|staging budget` → kernel copy-engine prose only (gpu_85's dispatch-boundary note is fusion, not copy shaping); grep `READ_BYTES|page.*skip|page-backed` → ZERO owners. UPSTREAM: present at the pin — decision content, never a PR. Fixture: corpus/fixtures/b601_perf_fixtures.rs f601_r3 (the boundary arm: every piece ends before the next starts and the byte set is exactly covered once; the overlap arm: the piecewise schedule finishes K kernels strictly earlier than the monolithic copy on the same budget model; the consumer-needs-all-bytes anti-regime arm: monolithic wins when the first op needs the whole tensor). Batch 601 / Plan 595 / Research 601.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── caching: the copy-draft window derived from the verifier's capacity ──
        PerfRule {
            rule_id: "copy-window-scales-with-verifier-capacity".to_string(),
            name: "a batched copy-drafter derives its proposal window from the CONSUMER's one-pass capacity, never a constant: the verifier's single-pass row limit is divided across the batch's live rows (`rows = min(shared_cap, capacity // batch_rows)` — a shared budget cap so one wide row set cannot starve the rest), the window is clipped to the request's COMMIT ALIGNMENT (`rows = min(rows, align − committed % align)` — a draft that would cross the commit boundary materializes tokens the block contract cannot accept), and the greedy single-row posture BYPASSES the division entirely (one row, greedy sampling: the full copy is free of the multi-row split and gets the maximum window); the naive fixed-window form either over-runs the verifier's pass width (split/spill on every draft for every row) or under-fills the greedy case (a constant tuned for the batch starves the single-row fast path)".to_string(),
            category: "caching".to_string(),
            buggy_code: r#"// NAIVE: the copy window is a CONSTANT tuned for the common batch —
// the wide verifier splits into two passes on every multi-row draft,
// and the single-row greedy path (which could take the whole window)
// is capped at the same constant.
#![allow(dead_code)]

const FIXED_WINDOW: usize = 8;

struct Request {
    batch_rows: usize,
    committed: usize,
    greedy: bool,
}

fn naive_window(req: &Request) -> usize {
    let _ = (req.batch_rows, req.committed, req.greedy);
    FIXED_WINDOW // blind to the consumer's capacity and the alignment
}
"#.to_string(),
            fixed_code: r#"// FIXED: the window is DERIVED from the verifier's one-pass capacity:
// divided across the batch rows, clipped to the commit alignment, and
// bypassed entirely on the greedy single-row carve-out.
#![allow(dead_code)]

const SHARED_CAP: usize = 32; // the shared budget across batch rows
const MIN_WINDOW: usize = 4;

struct Request<'a> {
    batch_rows: usize,
    committed: usize,
    greedy: bool,
    align: &'a dyn Fn() -> usize, // the model's commit alignment, 0 = none
    capacity: &'a dyn Fn() -> Option<usize>, // the verifier's one-pass rows
}

fn widest_copy(req: &Request) -> usize {
    let cap = match (req.capacity)() {
        Some(c) => c,
        None => return usize::MAX, // no recorded limit: the caller's max
    };
    if req.batch_rows == 1 && req.greedy {
        return usize::MAX; // the carve-out: greedy single row takes it all
    }
    let mut rows = if req.batch_rows > 1 {
        (cap / req.batch_rows).min(SHARED_CAP) // divide first, then the shared cap
    } else {
        cap
    };
    let align = (req.align)();
    if align > 0 {
        rows = rows.min(align - req.committed % align);
    }
    usize::MAX.max(MIN_WINDOW).min(rows) // never below the floor
}
"#.to_string(),
            context_notes: Some(r#"Grade B− decision content, suggestion-only NotBenchable-by-domain — the win metric is the drafter's acceptance rate / tokens-per-verify-pass under a batched copy-drafting workload (source-reported; no validator host prices it, the Batch-136 annotation class, bench_spec None; the fixture arms are the counted G1). SOURCE: jundot/omlx tag v0.8.9 @ 7053ba8ec993290e17856c317e184a20a4a016f7 (Apache-2.0; clone `.raw/omlx`, checkout verified at the pin THIS batch) — omlx/patches/mlx_lm_mtp/batch_generator.py `_widest_copy` (:5204-5214, PR #6161's landed form): `rows = _wide_copy_rows(gen_batch.model)` (the verifier's one-pass capacity, `_omlx_mtp_wide_copy_rows`), `if rows is None or (state.batch_rows == 1 and _is_greedy(gen_batch)): return _context_copy.MAX_COPY` (the greedy single-row carve-out), `if state.batch_rows > 1: rows = min(_SHARED_COPY_ROWS, rows // state.batch_rows)` (:5209 — the shared budget cap `_SHARED_COPY_ROWS = 32` at :5177 and the capacity division), `align = int(getattr(gen_batch.model, \"_omlx_mtp_commit_align\", 0) or 0); rows = min(rows, align - committed % align)` (:5211-5213 — the commit-alignment clip), `return max(_context_copy.MAX_COPY, rows - 1)`. THE EXACTNESS LAW rides the same seam and is NOT this rule's content (it is the host's, cited): `_context_copy_drafts`' docstring — 'Greedy acceptance is exact token equality against the target's own argmax; sampled acceptance treats the copy as a draft distribution with all its mass on the copied token (``_copy_draft_q``), so the Leviathan/Chen rule keeps the sampled distribution exact.' — the window SIZE never touches correctness; only throughput. THE PRE-REGISTERED FACE FALLBACK DID NOT FIRE (the T0 read): B427 `copy-drafts-verified-never-trusted-single-request-steps` (entries_gpu_173) owns the TRUST axis (drafts verified as any draft; the entry-token gate; the layout replay) and its WIDTH ADAPTATION clause is ACCEPTANCE-HISTORY-keyed ('every copy in a row that was not accepted whole doubles the match the next one needs; a copy accepted whole resets it') — and B427 SCOPES copy windows to single-request steps ('a copy window is only used in a step that holds ONE request'); #6161's coupling is the MULTI-ROW posture B427 deliberately excluded, keyed on the CONSUMER's capacity (acceptance history is not an input here). `verify-width-named-scalars-supported-width-list` (entries_gpu_161) owns the VERIFIER-side supported-width table — THIS is the DRAFTER-side derivation from that capacity; they compose (the drafter reads the verifier's table, the table stays the authority). The commit-alignment clip composes with the block-alignment family (the block contract decides where commits may land; the window simply refuses to cross). REGIME: any speculative/copy drafting whose proposals are consumed by a capacity-bounded verifier, batched over rows with a shared proposal budget, where commits must land on an alignment boundary. ANTI-REGIMES: single-row sampling verifiers with no pass-width limit (the carve-out arm — no division exists); drafters whose consumer verifies per-token with unbounded width (no coupling to derive from); windows whose cost is dominated by draft-model compute rather than verify width (size from the drafter's own economics — a different law). ⛔ KINSHIP (all in-rule): B427 (the trust + single-request pole, compose — THIS the batched counterpart), entries_gpu_161 verify-width (the capacity authority, compose), the alignment families (block contracts, cite). DEDUP (re-run at authoring HEAD 9d98d539, 3+ vocabularies): grep `copy window|widest|window.*capacity|rows // batch|commit align` → ZERO rust_perf owners (B427 + verify-width confirmed the adjacent owners, read and dismissed above); grep `shared budget|greedy carve` → ZERO. UPSTREAM: present at the pin (their landed #6161) — decision content, never a PR. Fixture: corpus/fixtures/b601_perf_fixtures.rs f601_r4 (the division arm: a 4-row batch on a 16-row verifier gets 4, capped at the shared budget; the alignment arm: a window never crosses the commit boundary — committed 3, align 8 → clipped to 5; the carve-out arm: greedy single-row returns the full copy; the no-capacity arm: None reads as the caller's maximum). Batch 601 / Plan 595 / Research 601."#.to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
