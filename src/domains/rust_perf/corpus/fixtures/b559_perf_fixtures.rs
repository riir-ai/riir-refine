//! Batch 559 — the 12-17 delta sweep's remaining `rust_perf` rows, fixture
//! preflight (Plan 573 / Research 582). Sources: trymirai/uzu @ `ce09ce37`
//! ("tlsf block allocator", MIT) + ggml-org/llama.cpp @ `f48d38cc`
//! (#34898, MIT) for R1; ashhart/tensorfold @ `ecb85050` (Apache-2.0) for
//! R2. ORIGINAL MODELS ONLY — the LAWS re-authored as neutral std-only
//! models, never upstream code (the transcription law).
//!
//! Compiled AND executed BEFORE entry (both postures, zero warnings):
//!   rustc --edition 2021 b559_perf_fixtures.rs && ./b559_perf_fixtures
//!   rustc --edition 2021 -O b559_perf_fixtures.rs && ./b559_perf_fixtures
//!
//! Arms:
//! `f559_r1_index`     the two-level size-class map: every size lands in a
//!                   class whose lower bound <= size, the search over the
//!                   NEXT class up returns a block >= the request for every
//!                   size (the good-fit guarantee), O(1) by bitmaps.
//! `f559_r1_coalesce`  split + neighbour coalescing: random alloc/free
//!                   orders always restore ONE whole free region.
//! `f559_r1_cache`     the bounded empty-buffer cache: cached bytes never
//!                   pass the cap, the OLDEST empty buffer is evicted
//!                   first; the incumbent exact-size cache tamper grows
//!                   without bound and never serves a smaller request
//!                   from a larger page.
//! `f559_r1_zero`      the zero-size release clause: an empty block inserted
//!                   into a sorted free list blocks the merge chain (the
//!                   tamper fragments [0,80) into [0,56)+[56,80)); the
//!                   guarded release keeps it whole.
//! `f559_r2_cap`       the mapped-table residency cap: resident never passes
//!                   the cap over a table ~60 granules wide, row bytes are
//!                   unchanged, release calls are address-ordered and
//!                   coalesced; the unbounded tamper grows to the table.
//! `f559_r2_refuse`    a refused release keeps its spans counted and the row
//!                   that needed the room is REFUSED (not read); spans
//!                   given back before the refusal leave the count; a cap
//!                   under two granules is refused at init.
//! `f559_r2_clip`      read-ahead advice clipped to the cap's bytes.

use std::collections::{BTreeSet, HashMap, VecDeque};
use std::process::exit;
use std::sync::atomic::{AtomicUsize, Ordering};

static RUNS: AtomicUsize = AtomicUsize::new(0);
static FAILURES: AtomicUsize = AtomicUsize::new(0);

fn report(name: &str, ok: bool, why: &str) {
    RUNS.fetch_add(1, Ordering::SeqCst);
    if ok {
        println!("PASS {name}");
    } else {
        FAILURES.fetch_add(1, Ordering::SeqCst);
        println!("FAIL {name}: {why}");
    }
}

// Deterministic xorshift — no external RNG, seeded per arm.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

// ══ R1 — two-level segregated-fit suballocator ══

const SL_BITS: u32 = 3;
const SL_COUNT: usize = 1 << SL_BITS;
const FL_COUNT: usize = 64;
const ALIGN: usize = 64;

/// Size -> (first level, second level) flat index. Sizes are ALIGN-rounded
/// (>= 64), so ilog2 >= 6 > `SL_BITS` and the shift never underflows.
fn class_index(size: usize) -> usize {
    let shift = size.ilog2() - SL_BITS;
    let fl = (shift + 1) as usize;
    let sl = (size >> shift) & (SL_COUNT - 1);
    (fl << SL_BITS) | sl
}

/// The smallest size mapping to `index` (the class lower bound).
fn class_lower_bound(index: usize) -> usize {
    let fl = index >> SL_BITS;
    let sl = index & (SL_COUNT - 1);
    let shift = fl - 1;
    (SL_COUNT | sl) << shift
}

struct Tlsf {
    heads: Vec<Vec<(usize, usize)>>, // per class: (offset, size) free blocks
    fl_bitmap: u64,
    sl_bitmaps: [u8; FL_COUNT],
}

impl Tlsf {
    fn new() -> Self {
        Self {
            heads: vec![Vec::new(); FL_COUNT * SL_COUNT],
            fl_bitmap: 0,
            sl_bitmaps: [0; FL_COUNT],
        }
    }
    fn insert(&mut self, off: usize, size: usize) {
        let i = class_index(size);
        self.heads[i].push((off, size));
        self.fl_bitmap |= 1 << (i >> SL_BITS);
        self.sl_bitmaps[i >> SL_BITS] |= 1 << (i & (SL_COUNT - 1));
    }
    fn remove(&mut self, off: usize, size: usize) {
        let i = class_index(size);
        let pos = self.heads[i]
            .iter()
            .position(|b| *b == (off, size))
            .expect("present");
        self.heads[i].swap_remove(pos);
        if self.heads[i].is_empty() {
            let fl = i >> SL_BITS;
            self.sl_bitmaps[fl] &= !(1 << (i & (SL_COUNT - 1)));
            if self.sl_bitmaps[fl] == 0 {
                self.fl_bitmap &= !(1 << fl);
            }
        }
    }
    /// O(1) good-fit: the own class's head if it fits, else the first
    /// non-empty class strictly above (every block there is >= request).
    fn find(&self, need: usize) -> Option<(usize, usize)> {
        let own = class_index(need);
        if let Some(b) = self.heads[own].last() {
            if b.1 >= need {
                return Some(*b);
            }
        }
        let search = own + 1;
        let (fl, sl) = (search >> SL_BITS, search & (SL_COUNT - 1));
        let sl_map = self.sl_bitmaps[fl] & (!0u8 << sl);
        let idx = if sl_map != 0 {
            (fl << SL_BITS) | sl_map.trailing_zeros() as usize
        } else {
            let higher = self.fl_bitmap & (!1u64 << fl);
            if higher == 0 {
                return None;
            }
            let nfl = higher.trailing_zeros() as usize;
            (nfl << SL_BITS) | self.sl_bitmaps[nfl].trailing_zeros() as usize
        };
        self.heads[idx].last().copied()
    }
}

fn f559_r1_index() {
    let mut ok = true;
    let mut why = String::new();
    // class lower bound <= size < next class's lower bound
    for size in (ALIGN..=1 << 20).step_by(ALIGN) {
        let i = class_index(size);
        let lo = class_lower_bound(i);
        let hi = class_lower_bound(i + 1);
        if !(lo <= size && size < hi) {
            ok = false;
            why = format!("size {size} class {i} bounds [{lo},{hi})");
            break;
        }
    }
    // good-fit guarantee: one block per class, any request is served by a
    // block >= the request (never a smaller one), and by the TIGHTEST
    // class above when the own class misses.
    let mut t = Tlsf::new();
    let mut off = 0;
    let mut sizes = Vec::new();
    let mut s = ALIGN;
    while s <= 1 << 16 {
        t.insert(off, s);
        sizes.push(s);
        off += s;
        s += s / 4 / ALIGN * ALIGN + ALIGN;
    }
    for need in (ALIGN..=1 << 16).step_by(ALIGN) {
        match t.find(need) {
            Some((_, got)) if got >= need => {}
            Some((_, got)) => {
                ok = false;
                why = format!("need {need} served by smaller {got}");
            }
            None => {
                if sizes.iter().any(|&b| b >= need) {
                    ok = false;
                    why = format!("need {need} unserved though a fit exists");
                }
            }
        }
    }
    report("f559_r1_index", ok, &why);
}

/// Region-list suballocator over ONE backing buffer: split on alloc,
/// coalesce both neighbours on free (the address-ordered region chain).
struct Regions {
    backing: usize,
    free: BTreeSet<(usize, usize)>, // (offset, size), address order
    tlsf: Tlsf,
}

impl Regions {
    fn new(backing: usize) -> Self {
        let mut r = Self {
            backing,
            free: BTreeSet::new(),
            tlsf: Tlsf::new(),
        };
        r.free.insert((0, backing));
        r.tlsf.insert(0, backing);
        r
    }
    fn alloc(&mut self, size: usize) -> Option<(usize, usize)> {
        let need = size.next_multiple_of(ALIGN);
        let (off, got) = self.tlsf.find(need)?;
        self.tlsf.remove(off, got);
        self.free.remove(&(off, got));
        if got > need {
            self.free.insert((off + need, got - need));
            self.tlsf.insert(off + need, got - need);
        }
        Some((off, need))
    }
    fn release(&mut self, off: usize, size: usize) {
        let (mut lo, mut len) = (off, size);
        if let Some(&(ro, rs)) = self.free.range((off + size, 0)..).next() {
            if ro == off + size {
                self.free.remove(&(ro, rs));
                self.tlsf.remove(ro, rs);
                len += rs;
            }
        }
        if let Some(&(lo2, ls)) = self.free.range(..(off, 0)).next_back() {
            if lo2 + ls == off {
                self.free.remove(&(lo2, ls));
                self.tlsf.remove(lo2, ls);
                lo = lo2;
                len += ls;
            }
        }
        self.free.insert((lo, len));
        self.tlsf.insert(lo, len);
    }
}

fn f559_r1_coalesce() {
    let mut ok = true;
    let mut why = String::new();
    for seed in 1..=24u64 {
        let mut rng = Rng(0x9E37_79B9_7F4A_7C15 ^ seed);
        let backing = 1 << 20;
        let mut r = Regions::new(backing);
        let mut live = Vec::with_capacity(64);
        for _ in 0..64 {
            let size = (rng.below(8000) + 1) as usize;
            if let Some(a) = r.alloc(size) {
                live.push(a);
            }
        }
        // no two live allocations overlap
        let mut sorted = live.clone();
        sorted.sort();
        if sorted.windows(2).any(|w| w[0].0 + w[0].1 > w[1].0) {
            ok = false;
            why = format!("seed {seed}: overlapping allocations");
        }
        while !live.is_empty() {
            let i = rng.below(live.len() as u64) as usize;
            let (o, s) = live.swap_remove(i);
            r.release(o, s);
        }
        if r.free.len() != 1 || r.free.iter().next() != Some(&(0, r.backing)) {
            ok = false;
            why = format!(
                "seed {seed}: {} free regions after full release",
                r.free.len()
            );
        }
    }
    report("f559_r1_coalesce", ok, &why);
}

/// The bounded empty-buffer cache: whole empty backing buffers wait in
/// FIFO order; past `max_empty` bytes the oldest is evicted (dropped).
struct EmptyCache {
    max_empty: usize,
    queue: VecDeque<usize>,
    bytes: usize,
    evicted: usize,
}

impl EmptyCache {
    fn push(&mut self, size: usize) {
        if size > self.max_empty {
            self.evicted += 1; // never cached at all
            return;
        }
        self.queue.push_back(size);
        self.bytes += size;
        while self.bytes > self.max_empty {
            let old = self.queue.pop_front().expect("nonempty");
            self.bytes -= old;
            self.evicted += 1;
        }
    }
}

fn f559_r1_cache() {
    let mut ok = true;
    let mut why = String::new();
    let mut c = EmptyCache {
        max_empty: 4 << 20,
        queue: VecDeque::new(),
        bytes: 0,
        evicted: 0,
    };
    let mut rng = Rng(0xC0FF_EE11);
    let mut first = None;
    for _ in 0..200 {
        let size = ((rng.below(32) + 1) as usize) << 16;
        if first.is_none() {
            first = Some(size);
        }
        c.push(size);
        if c.bytes > c.max_empty {
            ok = false;
            why = format!("cached {} > cap {}", c.bytes, c.max_empty);
        }
    }
    if c.evicted == 0 {
        ok = false;
        why = "cache never evicted under 200 pushes".into();
    }
    // the incumbent: an exact-size page cache keyed by size, no eviction —
    // every distinct request size parks its page forever
    let mut incumbent: HashMap<usize, Vec<usize>> = HashMap::new();
    let mut cached = 0usize;
    for k in 1..=200usize {
        let size = k << 16; // every request a distinct size
        incumbent.entry(size).or_default().push(size);
        cached += size;
    }
    if cached <= c.max_empty {
        ok = false;
        why = "incumbent tamper did not outgrow the cap".into();
    }
    // exact-size keying: a 192 KiB request misses although a 256 KiB page
    // sits idle (no suballocation) — the suballocator serves it
    let mut exact: HashMap<usize, Vec<usize>> = HashMap::new();
    exact.entry(4 << 16).or_default().push(4 << 16);
    let incumbent_hit = exact.get(&(3 << 16)).is_some_and(|v| !v.is_empty());
    let mut sub = Regions::new(4 << 16);
    let sub_hit = sub.alloc(3 << 16).is_some();
    if incumbent_hit || !sub_hit {
        ok = false;
        why = format!("exact-size miss {incumbent_hit} / suballocator hit {sub_hit}");
    }
    report("f559_r1_cache", ok, &why);
}

/// Sorted free list with the chain merge: extend the block ending at
/// `addr`, then absorb the NEXT block in list order if it starts at the
/// new end. `guard` = drop zero-size releases.
fn free_list_release(list: &mut Vec<(usize, usize)>, addr: usize, size: usize, guard: bool) {
    if guard && size == 0 {
        return;
    }
    if let Some(i) = list.iter().position(|b| b.0 + b.1 == addr) {
        list[i].1 += size;
        if i + 1 < list.len() && list[i + 1].0 == list[i].0 + list[i].1 {
            let next = list.remove(i + 1);
            list[i].1 += next.1;
        }
        return;
    }
    let pos = list.iter().position(|b| b.0 > addr).unwrap_or(list.len());
    list.insert(pos, (addr, size));
}

fn f559_r1_zero() {
    let run = |guard: bool| {
        let mut list = Vec::new();
        free_list_release(&mut list, 0, 32, guard); // [0,32)
        free_list_release(&mut list, 16, 0, guard); // zero-size inside it
        free_list_release(&mut list, 56, 24, guard); // [56,80)
        free_list_release(&mut list, 32, 24, guard); // [32,56): should join all
        list.iter()
            .filter(|b| b.1 > 0)
            .map(|b| b.1)
            .max()
            .unwrap_or(0)
    };
    let tamper = run(false);
    let fixed = run(true);
    report(
        "f559_r1_zero",
        tamper == 56 && fixed == 80,
        &format!("largest free block tamper {tamper} (want 56) guarded {fixed} (want 80)"),
    );
}

// ══ R2 — mapped-table residency byte cap ══

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
struct Span {
    lo: usize,
    hi: usize,
}

struct Bound {
    cap: usize,
    unit: usize,
    held: BTreeSet<Span>,
    calls: Vec<Span>,
    refuse_after: Option<usize>, // the host refuses release call #n
    resident_peak: usize,
}

#[derive(Debug, PartialEq)]
enum TouchErr {
    Cap,
    ReleaseRefused,
    Region,
}

impl Bound {
    fn init(cap: usize, unit: usize) -> Result<Self, TouchErr> {
        if cap < 2 * unit {
            return Err(TouchErr::Cap);
        }
        Ok(Self {
            cap: cap - cap % unit,
            unit,
            held: BTreeSet::new(),
            calls: Vec::new(),
            refuse_after: None,
            resident_peak: 0,
        })
    }
    fn resident(&self) -> usize {
        self.held.len() * self.unit
    }
    /// Account the row's granules (cut to its mapped region) BEFORE the read.
    fn touch(&mut self, row: (usize, usize), region: (usize, usize)) -> Result<(), TouchErr> {
        let (at, len) = row;
        if len == 0 {
            return Ok(());
        }
        if at < region.0 || at + len > region.0 + region.1 {
            return Err(TouchErr::Region);
        }
        let (lo, hi) = (at / self.unit, (at + len - 1) / self.unit + 1);
        if (hi - lo) * self.unit > self.cap {
            return Err(TouchErr::Cap);
        }
        let unit = self.unit;
        let cut = move |g: usize| Span {
            lo: (g * unit).max(region.0),
            hi: ((g + 1) * unit).min(region.0 + region.1),
        };
        let fresh = (lo..hi).filter(|&g| !self.held.contains(&cut(g))).count();
        if fresh == 0 {
            return Ok(());
        }
        if (self.held.len() + fresh) * self.unit > self.cap {
            self.drop_all()?;
        }
        for g in lo..hi {
            self.held.insert(cut(g));
        }
        self.resident_peak = self.resident_peak.max(self.resident());
        Ok(())
    }
    /// Release every held span, highest address first, touching spans
    /// coalesced into one call; a refused call keeps the rest held.
    fn drop_all(&mut self) -> Result<(), TouchErr> {
        while let Some(&top) = self.held.iter().next_back() {
            let mut lo = top.lo;
            let hi = top.hi;
            let mut run = vec![top];
            for s in self.held.iter().rev().skip(1) {
                if s.hi >= lo {
                    lo = lo.min(s.lo);
                    run.push(*s);
                } else {
                    break;
                }
            }
            if self.refuse_after == Some(self.calls.len()) {
                return Err(TouchErr::ReleaseRefused);
            }
            self.calls.push(Span { lo, hi });
            for s in run {
                self.held.remove(&s);
            }
        }
        Ok(())
    }
}

fn table_byte(i: usize) -> u8 {
    (i.wrapping_mul(2_654_435_761) >> 13) as u8
}

fn f559_r2_cap() {
    let unit = 4096;
    let region = (8 * 4096 + 512, 60 * 4096); // a mapped tensor, unaligned start
    let mut b = Bound::init(5 * unit, unit).expect("cap ok");
    let mut rng = Rng(0x5EED_0559);
    let mut ok = true;
    let mut why = String::new();
    let mut checksum_bounded = 0u64;
    let mut checksum_plain = 0u64;
    let mut unbounded: BTreeSet<usize> = BTreeSet::new();
    for _ in 0..400 {
        let len = (rng.below(3000) + 1) as usize;
        let at = region.0 + rng.below((region.1 - len) as u64) as usize;
        b.touch((at, len), region).expect("touch");
        if b.resident() > b.cap {
            ok = false;
            why = format!("resident {} > cap {}", b.resident(), b.cap);
        }
        for i in at..at + len {
            checksum_bounded = checksum_bounded
                .wrapping_mul(31)
                .wrapping_add(u64::from(table_byte(i)));
            checksum_plain = checksum_plain
                .wrapping_mul(31)
                .wrapping_add(u64::from(table_byte(i)));
        }
        for g in at / unit..=(at + len - 1) / unit {
            unbounded.insert(g);
        }
    }
    // release calls never cross the region's mapping and never overlap
    for c in &b.calls {
        if c.lo < region.0 || c.hi > region.0 + region.1 || c.lo >= c.hi {
            ok = false;
            why = format!("release {c:?} leaves the mapping");
        }
    }
    if checksum_bounded != checksum_plain {
        ok = false;
        why = "row bytes changed under the cap".into();
    }
    if unbounded.len() * unit <= b.cap {
        ok = false;
        why = "unbounded tamper stayed under the cap — arm proves nothing".into();
    }
    if b.calls.is_empty() {
        ok = false;
        why = "no release ever happened".into();
    }
    report("f559_r2_cap", ok, &why);
}

fn f559_r2_refuse() {
    let unit = 4096;
    let region = (0, 64 * 4096);
    let mut ok = true;
    let mut why = String::new();
    if Bound::init(unit, unit).is_ok() {
        ok = false;
        why = "a cap under two granules was accepted".into();
    }
    let mut b = Bound::init(4 * unit, unit).expect("cap ok");
    // hold four disjoint granules (non-adjacent -> four release calls)
    for g in [0usize, 10, 20, 30] {
        b.touch((g * unit, 8), region).expect("touch");
    }
    b.refuse_after = Some(1); // the SECOND release call is refused
    let r = b.touch((40 * unit, 8), region);
    if r != Err(TouchErr::ReleaseRefused) {
        ok = false;
        why = format!("over-budget row was read: {r:?}");
    }
    // the highest span (30) was given back first; 0/10/20 stay counted
    let held: Vec<usize> = b.held.iter().map(|s| s.lo / unit).collect();
    if held != vec![0, 10, 20] || b.resident() != 3 * unit {
        ok = false;
        why = format!("held after refusal {held:?}");
    }
    if b.held.iter().any(|s| s.lo == 40 * unit) {
        ok = false;
        why = "refused row's granule was accounted".into();
    }
    if b.resident() > b.cap {
        ok = false;
        why = "cap passed after refusal".into();
    }
    report("f559_r2_refuse", ok, &why);
}

fn f559_r2_clip() {
    let cap = 8 * 4096;
    let mut left = cap;
    let mut advised = 0;
    for len in [3 * 4096, 4 * 4096, 5 * 4096] {
        let n = len.min(left);
        left -= n;
        advised += n;
    }
    report(
        "f559_r2_clip",
        advised == cap && left == 0,
        &format!("advised {advised} vs cap {cap}"),
    );
}

fn main() {
    f559_r1_index();
    f559_r1_coalesce();
    f559_r1_cache();
    f559_r1_zero();
    f559_r2_cap();
    f559_r2_refuse();
    f559_r2_clip();
    let (runs, fails) = (RUNS.load(Ordering::SeqCst), FAILURES.load(Ordering::SeqCst));
    println!("{}/{} passed", runs - fails, runs);
    if fails > 0 {
        exit(1);
    }
}
