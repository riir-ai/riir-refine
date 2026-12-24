//! Batch 559 — the 12-17 delta sweep's remaining `rust_perf` rows
//! (`entries_192`; Plan 573 / Research 582 — the two-level segregated-fit
//! suballocator with its bounded empty-buffer cache, and the mapped-table
//! residency byte cap). Sources: trymirai/uzu @ `ce09ce37` ("tlsf block
//! allocator", 2026-12-15, MIT) + ggml-org/llama.cpp @ `f48d38cc`
//! (#34898, 2026-12-17, MIT) for R1; ashhart/tensorfold @ `ecb85050`
//! ("qwen4 cuda: an opt-in byte cap for the host residency of PLE table
//! reads", 2026-12-16, Apache-2.0) for R2. T0 blobless clones
//! `.raw/b559-{uzu,llama.cpp,tensorfold}` 2026-12-19 (this lane), every
//! lead commit body + diff read first-hand. Fixtures:
//! `fixtures/b559_perf_fixtures.rs` — 7 arms standalone-compiled AND
//! executed at debug AND -O, zero warnings (the pre-flight caught one
//! authoring defect: the incumbent-cache tamper's distinct sizes summed
//! UNDER the cap, so the arm proved nothing — sizes re-scaled to 64 KiB
//! steps). The batch's two count-neutral faces live on their kernel
//! owners: `warm-background-pass-quiet-hold-yield-chunking-cut-invariance`
//! (`gpu_91`, tensorfold `e70cacde`) and
//! `per-generation-plan-table-unmeasured-generation-fallback` (`gpu_98`, uzu
//! `59e2a0a`).

use crate::domains::rust_perf::PerfRule;

#[must_use]
#[allow(clippy::too_many_lines)] // the notes carry the full adjudication (the corpus convention)
pub fn entries() -> Vec<PerfRule> {
    vec![
        // ══ two-level-segregated-fit-suballocator-bounded-empty-cache ══
        PerfRule {
            rule_id: "two-level-segregated-fit-suballocator-bounded-empty-cache".into(),
            name: "a device-buffer cache keyed by EXACT size (one parked page per distinct request size, never split, never evicted) grows without bound and misses every request a larger idle page could serve — suballocate from backing buffers through a two-level segregated free list (O(1) good-fit by two bitmaps + trailing_zeros, split the trailing remainder, coalesce both address neighbours on free), cache WHOLE empty backing buffers under a byte cap with oldest-first eviction dropped after the lock, and never let a zero-size block into the free list".into(),
            category: "allocation".into(),
            buggy_code: r#"//! ANTI-PATTERN: the page cache keys on the EXACT request size.
//! Every distinct size parks its page forever (no eviction), and a
//! 192 KiB request misses while a 256 KiB page sits idle (no split).
//! ORIGINAL model; the law is cited to trymirai/uzu ce09ce37 in
//! context_notes.
use std::collections::HashMap;

struct PageCache {
    min_page: usize,
    cache: HashMap<usize, Vec<Vec<u8>>>,
}

impl PageCache {
    fn allocate(&mut self, size: usize) -> Vec<u8> {
        let key = size.max(self.min_page);
        match self.cache.get_mut(&key).and_then(Vec::pop) {
            Some(page) => page,
            None => vec![0; key], // upstream allocation
        }
    }
    fn free(&mut self, page: Vec<u8>) {
        // parked forever: nothing bounds the cached bytes
        self.cache.entry(page.len()).or_default().push(page);
    }
}

#[test]
fn distinct_sizes_grow_unbounded_and_miss_larger_pages() {
    let mut c = PageCache { min_page: 64, cache: HashMap::new() };
    for k in 1..=64usize {
        let p = c.allocate(k << 16);
        c.free(p);
    }
    let cached: usize = c.cache.values().flatten().map(Vec::len).sum();
    assert!(cached > 64 << 20); // > 64 MiB idle, every page a different size
    assert!(c.cache.get(&(3 << 16)).is_some_and(|v| v.len() == 1));
}
"#
            .into(),
            fixed_code: r#"// optimized: suballocate. Sizes round to the region alignment; a
// two-level class index (first level = power of two, second level = 8
// linear steps inside it) maps a size to one free list, and two bitmaps
// find the first non-empty list at or above it in O(1):
// - own class head if it fits, else the next class UP (every block
//   there is >= the request — good-fit, never first-fit scanning);
// - split the trailing remainder back into its class;
// - free coalesces BOTH address neighbours, and a region that becomes a
//   whole empty backing buffer goes to a FIFO cache bounded by
//   max_empty_bytes — the oldest is evicted, and evicted buffers are
//   dropped AFTER the lock is released;
// - a zero-size request is refused at allocate (and a zero-size release
//   is a no-op): an empty block inside a free run blocks its merge chain.
const SL_BITS: u32 = 3;
const SL_COUNT: usize = 1 << SL_BITS;
const ALIGN: usize = 64;

fn class_index(size: usize) -> usize {
    // size >= ALIGN, so ilog2 >= 6 > SL_BITS
    let shift = size.ilog2() - SL_BITS;
    let fl = (shift + 1) as usize;
    let sl = (size >> shift) & (SL_COUNT - 1);
    (fl << SL_BITS) | sl
}

struct Bitmaps {
    fl: u64,
    sl: [u8; 64],
}

impl Bitmaps {
    fn mark(&mut self, class: usize) {
        self.fl |= 1 << (class >> SL_BITS);
        self.sl[class >> SL_BITS] |= 1 << (class & (SL_COUNT - 1));
    }
    /// The first non-empty class strictly above `class`, in O(1).
    fn next_up(&self, class: usize) -> Option<usize> {
        let s = class + 1;
        let (fl, sl) = (s >> SL_BITS, s & (SL_COUNT - 1));
        let row = self.sl[fl] & (!0u8 << sl);
        if row != 0 {
            return Some((fl << SL_BITS) | row.trailing_zeros() as usize);
        }
        let higher = self.fl & (!1u64 << fl);
        if higher == 0 {
            return None;
        }
        let nfl = higher.trailing_zeros() as usize;
        Some((nfl << SL_BITS) | self.sl[nfl].trailing_zeros() as usize)
    }
}

fn aligned(size: usize) -> Option<usize> {
    if size == 0 {
        return None; // refused: a zero-size block never enters the lists
    }
    Some(size.next_multiple_of(ALIGN))
}

#[test]
fn next_class_up_always_fits() {
    let mut b = Bitmaps { fl: 0, sl: [0; 64] };
    b.mark(class_index(256 << 10));
    let need = aligned(3 << 16).unwrap();
    let got = b.next_up(class_index(need)).unwrap();
    assert_eq!(got, class_index(256 << 10)); // the idle 256 KiB serves 192 KiB
    assert_eq!(aligned(0), None);
}
"#
            .into(),
            context_notes: Some("SUGGESTION-ONLY, NotBenchable-by-domain (an allocator-design law: the win is BOUNDED idle memory + reuse across sizes, decided by the fixture-falsification path; a microbench of one alloc/free pair measures nothing about growth — the dial9/Batch-136 annotation class). SOURCE (T0 2026-12-19, blobless clone `.raw/b559-uzu`, commit body + full diff read first-hand): trymirai/uzu @ `ce09ce37402a92875ba91471b86e4df6cecfe2c2` \"tlsf block allocator\" (MIT in-tree; body is the subject only). THE BEFORE-STATE (the deleted `allocator/block.rs`, verbatim): '// TODO: this is a stub, real block allocator should suballocate from large pages' — `cache: Mutex<HashMap<usize, Vec<T>>>` keyed on `size.max(min_page_size)`, free pushes the page back under its exact size and NOTHING ever evicts. THE AFTER-STATE (`allocator/block/allocator.rs`, 388 lines): REGION_ALIGNMENT 64; SECOND_LEVEL_INDEX_BITS 3 (8 linear steps per power of two), FIRST_LEVEL_COUNT 64; `free_list_index(size)` = `step_shift = ilog2(size) - 3; fl = step_shift + 1; sl = (size >> step_shift) & 7`; `find_free_region` checks the OWN list head first (`if regions[own_head].size >= needed`), else searches from `own + 1` by `second_level_bitmaps[fl] & (!0u8 << sl)` then `first_level_bitmap & (!1u64 << fl)` + `trailing_zeros` — O(1) good-fit; `split_trailing_free_space` re-links the remainder; `free` merges the right then the left neighbour through the per-backing-buffer prev/next chain (index-linked lists with a DUMMY_REGION sentinel at slot 0, recycled region slots); a region that becomes a whole backing buffer joins an LRU empty list — buffers <= `min_backing_buffer_size` stay in the free lists, larger ones are cached WHOLE and reused only on an EXACT size match (`take_cached_region` walks the empty list for `size == needed_size` when the request exceeds the min size — large buffers are never split); `cached_empty_bytes` is bounded by `max_empty_bytes` — the oldest is evicted (`next_empty_backing_buffer` of the sentinel), a buffer larger than the cap is never cached at all; the evicted `Arc<T>`s are collected and dropped after `drop(state)` (the device release runs OUTSIDE the allocator lock). `allocate` asserts `size > 0`. THE ZERO-SIZE CLAUSE (second source): ggml-org/llama.cpp @ `f48d38cc2985ac28cab5e6414623ddaedcee496d` \"ggml-alloc : don't insert zero-size blocks into the free list (#34898)\" (MIT) — `ggml_dyn_tallocr_free_bytes` returns early on `size == 0`, verbatim: 'a zero-size alloc takes no space; an empty block inserted inside a free block would stop it from merging with its neighbours'; the added `test_free_zero_size` frees a zero-size tensor at an address inside the free block [0,32) and asserts the allocation total stays <= 136 after the neighbours should have merged. The two engines guard the SAME invariant from both poles (uzu refuses at allocate, ggml no-ops at release) — one law, folded here as a clause rather than a thin standalone row (the staged B− thin read). KINSHIPS (adjudicated at claim HEAD `1e8194c0`, 3+ vocabularies: tlsf / segregated / size-class / free-list / suballocat / best-fit / exact-size cache / empty backing buffer): ZERO corpus owners of the allocator-structure law (`tlsf|segregated` = 0 hits; the `size-class-keyed-reader-cap-bimodal-reads` row is an io read-cap, not an allocator). Adjacent, compose never merge: `bulk-owner-page-backed-scoped-allocator` (entries_160) owns WHICH allocator a bulk transient routes to (page-backed so free returns pages to the host) — THIS owns the suballocator's internal structure and its idle bound; `hazard-tracked-aliasing-scratch-allocator` (gpu_18) owns scratch aliasing by hazard tracking; `launch-cost-scales-with-allocation-count-pack-one-arena` owns packing many small allocations into one arena (the count axis) — THIS the reuse-across-sizes + bounded-idle axis; the retention families (gpu_70 deferred-block-release / gpu_111 copy-source quarantine) own WHEN a block may be reused — compose (a TLSF free must still honour a pending GPU reader). REGIME: device/host buffer pools serving variable-size requests over a long-lived process (inference engines, GPU scratch, per-request staging) where idle bytes are a cost and request sizes are not a handful of fixed classes. ANTI-REGIMES: a small fixed set of request sizes (an exact-size free list per class IS the right structure — TLSF's second level buys nothing); allocations whose lifetime ends together (an arena/bump reset beats any free list); pools whose upstream allocation is already cheap and idle bytes are free (the cache cap is the point — without memory pressure the stub is merely wasteful). UPSTREAM-ABSENT: both are the sources' own landed fixes — decision content, never a PR. Fixture: `fixtures/b559_perf_fixtures.rs` f559_r1_index (class bounds hold for every aligned size to 1 MiB; the next-class-up search never serves a smaller block and never misses an existing fit) + f559_r1_coalesce (24 seeded random alloc/free orders over a 1 MiB backing buffer, no overlap, full release restores ONE whole region) + f559_r1_cache (cached bytes never pass the cap, eviction fires; the exact-size tamper outgrows the cap and misses a 192 KiB request beside an idle 256 KiB page the suballocator serves) + f559_r1_zero (the sorted-list chain merge: the empty block fragments [0,80) into 56+24, the guarded release keeps 80). Plan 573 / Research 582. Batch 559.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ══ mapped-table-residency-byte-cap-refuse-on-failed-release ══
        PerfRule {
            rule_id: "mapped-table-residency-byte-cap-refuse-on-failed-release".into(),
            name: "random row reads from a memory-mapped table larger than RAM leave every touched page resident, so the process's share of the table only grows — account each row's pages in fault-around-wide granules (cut to the row's own mapping) BEFORE the read, give every held span back with madvise(MADV_DONTNEED) when the next row would pass a byte cap, and when the host refuses a release keep those spans counted and REFUSE the row by name rather than read it over the cap".into(),
            category: "io".into(),
            buggy_code: r#"//! ANTI-PATTERN: rows are read straight out of the mapping. Every page
//! a lookup touches stays mapped in the process, so over a long serve
//! the resident share of a table bigger than RAM grows toward the whole
//! table — nothing bounds it, and read-ahead advice widens it further.
//! ORIGINAL model; the law is cited to ashhart/tensorfold ecb85050 in
//! context_notes.
use std::collections::BTreeSet;

const GRANULE: usize = 64 * 1024;

fn read_row(resident: &mut BTreeSet<usize>, at: usize, len: usize) {
    for g in at / GRANULE..=(at + len - 1) / GRANULE {
        resident.insert(g); // faulted in, never given back
    }
}

#[test]
fn resident_share_only_grows() {
    let mut resident = BTreeSet::new();
    let table = 4096 * GRANULE; // 256 MiB of rows
    let mut at = 7;
    for _ in 0..10_000 {
        read_row(&mut resident, at % (table - 512), 512);
        at = at.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
    }
    assert!(resident.len() * GRANULE > table / 2);
}
"#
            .into(),
            fixed_code: r#"// optimized: a byte cap over the granules row reads keep resident.
// - granule = max(page, 64 KiB): at least the kernel's fault-around
//   width, so no faulted page escapes the count;
// - each granule is CUT to the pages of the mapping that holds the row,
//   so a release never leaves that mapping;
// - accounting runs BEFORE the read; when the fresh granules would pass
//   the cap, every held span is released (MADV_DONTNEED on a read-only
//   file mapping: a later read faults the same bytes back — rows, order
//   and outputs unchanged), highest address first, touching spans in
//   one call;
// - a refused release keeps its spans HELD and counted (the held set
//   stays an address prefix), and the row that needed the room is
//   refused by name, never read over the cap;
// - a cap under two granules is refused at init; read-ahead advice is
//   clipped to the cap's bytes.
use std::collections::BTreeSet;

#[derive(Debug, PartialEq)]
enum Refused {
    Release,
}

struct Bound {
    cap: usize,
    unit: usize,
    held: BTreeSet<(usize, usize)>,
}

impl Bound {
    fn touch(
        &mut self,
        lo: usize,
        hi: usize,
        mut release: impl FnMut(usize, usize) -> bool,
    ) -> Result<(), Refused> {
        let fresh = (lo..hi).filter(|g| !self.held.contains(&(g * self.unit, (g + 1) * self.unit))).count();
        if (self.held.len() + fresh) * self.unit > self.cap {
            while let Some(&(slo, shi)) = self.held.iter().next_back() {
                if !release(slo, shi - slo) {
                    return Err(Refused::Release); // spans stay counted
                }
                self.held.remove(&(slo, shi));
            }
        }
        for g in lo..hi {
            self.held.insert((g * self.unit, (g + 1) * self.unit));
        }
        Ok(())
    }
}

#[test]
fn cap_holds_and_refusal_refuses_the_row() {
    let mut b = Bound { cap: 4 * 4096, unit: 4096, held: BTreeSet::new() };
    for g in [0, 10, 20, 30] {
        b.touch(g, g + 1, |_, _| true).unwrap();
    }
    let mut calls = 0;
    let r = b.touch(40, 41, |_, _| {
        calls += 1;
        calls == 1 // the host refuses the second release
    });
    assert_eq!(r, Err(Refused::Release));
    assert_eq!(b.held.len(), 3); // 30 given back, 0/10/20 still counted
    assert!(b.held.len() * b.unit <= b.cap);
}
"#
            .into(),
            context_notes: Some("SUGGESTION-ONLY, NotBenchable-by-domain (a memory-bound law — the win metric is a RESIDENT-BYTES ceiling under unbounded random reads, decided by the fixture-falsification path; a latency bench measures the wrong axis — the dial9/Batch-136 annotation class). SOURCE (T0 2026-12-19, blobless clone `.raw/b559-tensorfold`, commit body + `ple_bound.zig` read first-hand): ashhart/tensorfold @ `ecb85050ad66eca23a5fcbf2f73b6732007e1ed8` \"qwen4 cuda: an opt-in byte cap for the host residency of PLE table reads\" (Apache-2.0 in-tree; Fixes #6570). THE PROBLEM, verbatim: 'Every page a prefill window or a session touches stays mapped in the process, so on a 32 GiB host the resident share of a table larger than RAM only grows. Nothing bounded it.' THE LAW, verbatim (commit body): 'Before each row is read, its stored range is accounted in 64 KiB granules (the kernel's fault-around width), each cut to the pages of the mapped tensor that holds the row. When the next row would pass the cap, every held span is given back with madvise(MADV_DONTNEED) in address order. A release never leaves the tensor's own mapping. A later read faults the same stored bytes in again, so the rows, their order and the tokens are unchanged.' + 'A release the host refuses keeps its spans held and counted. The row that needed the room is refused by name and not read, so the cap is never passed; spans given back before the refusal leave the count.' + 'TF_PLE_READAHEAD advice for a window is clipped to the cap's bytes.' + 'The bound is created before the GPU load and handed to the loaded owner only once both exist, so a failure in either never leaves the other's resources behind.' + 'Combinations that cannot hold the cap are refused by name: lazy maps, EXL3 checkpoints, MLX or NVFP4 tables with no mapped row range, and builds other than Linux. None of these is read unbounded.' THE MECHANISM AT THE PIN (`ple_bound.zig`): `granule() = @max(pageSize(), 64 * 1024)`; `Bound.init` refuses `cap < 2 * unit` and floors the cap to whole granules; `touch` returns early on `row.len == 0`, refuses a row outside its region (`Qwen4PleHostRegion`) and a single row wider than the cap, counts only FRESH granules, calls `drop()` when `(held + fresh) * unit > cap`; `drop` sorts held spans HIGHEST address first ('so the spans still held after a refused release are a prefix the map can keep'), coalesces touching spans into one release call, and its `defer` shrinks the held map to the un-released prefix so a refusal mid-way frees only the spans actually given back; `Clip` decrements a per-window budget of `cap` bytes across advise calls; `Stats` keeps resident/peak/released/releases/advised. Opt-in env `TF_QWEN4_PLE_HOST_MIB` (0..1048576; unset/0 = the untouched path; on a shared-memory GPU the cap leaves the device's admission room). KINSHIPS (adjudicated at claim HEAD `1e8194c0`, 3+ vocabularies: madvise / DONTNEED / resident / residency cap / page cache / mmap / fault-around): `madvise-random-for-key-gather-tables` owns the ACCESS-PATTERN hint for gathers (MADV_RANDOM to stop read-ahead waste) — THIS owns the RESIDENCY CEILING (compose: random advice + a cap is the full gather-table posture); `checkpoint-reads-skip-page-cache-with-refusal-fallback` (entries_37) owns one-shot checkpoint LOADS bypassing the page cache — THIS the steady-state serve of a table read forever by row; the kernel `gpu_47` unified-memory face owns a ONE-SHOT fadvise(DONTNEED) sweep after a load completes — THIS a continuous cap enforced per row; the entries_05 WILLNEED prefault admission row owns admitting a prefault by RAM total — compose (both clip advice to what memory can hold); `residency-hold-gated-ram-fraction-not-working-set` and `metal-keepalive-residency-unwire` own GPU residency sets — a different plane. The `prefault contract is residency not content` row (entries_131) is the WRITE-side mirror (a prefault on a shared mapping must preserve bytes) — THIS is only legal because the mapping is READ-ONLY and file-backed: DONTNEED on an anonymous or private-written mapping DISCARDS data. REGIME: serving processes that random-read rows from mapped tables larger than (or a large share of) host RAM — embedding/n-gram/PLE tables, KG adjacency blobs, mmap'd vector indexes — where the process must coexist with a GPU or other tenants under a memory budget. ANTI-REGIMES: anonymous or written private mappings (DONTNEED zeroes/discards — the law requires read-only file-backed pages); tables that fit comfortably (the kernel's own reclaim is free and the accounting is overhead); hot sets larger than the cap (every row re-faults — the cap trades RSS for I/O, size it from the working set, and the stats exist to read that trade); platforms without a reliable release call (refuse the setting by name, as the source does — never read unbounded silently). UPSTREAM-ABSENT: the source's own landed fix — decision content, never a PR. Fixture: `fixtures/b559_perf_fixtures.rs` f559_r2_cap (400 seeded rows over a 60-granule mapping with an unaligned start: resident never passes the cap, row bytes unchanged, every release inside the mapping; the unbounded tamper outgrows the cap) + f559_r2_refuse (a refused SECOND release: the highest span was given back, the rest stay counted, the over-budget row is never accounted or read; a one-granule cap refused at init) + f559_r2_clip (advice clipped to exactly the cap's bytes). Plan 573 / Research 582. Batch 559.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
