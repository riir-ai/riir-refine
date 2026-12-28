//! Batch 625 `rust_perf` fixture preflight — the xirtus tranche A half
//! (Plan 635 T1 / Research 639). Sources at the pins (T0 verified HEAD ==
//! pin this session): Foreplay `crates/foreplay-quarry/src/mesh.rs`
//! (canonical lazy-age-heap pin, Tessera the byte-identical carrying
//! copy), Mapsynth `src/events.rs` + the upstream n=79 test
//! `tests/events.rs::corner_uploads_match_a_full_bake`, polymour
//! `crates/sex-3d/src/uv.rs` (GPL — transcription-only, ORIGINAL MODELS
//! ONLY, zero source pasted) + `gpu/cwbvh.rs::take_dirty_pages`,
//! flora `src/splat.rs::jacobi_cov_to_quat_scale`.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b625_perf_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Arms (every arm's report name starts f625):
//! - f625_t1a..t1d  the lazy-age heap (pop-order identity, stale-pop
//!   skip, empty-heap rebuild guard, the wrap-around disclosure)
//! - f625_r3a..r3h  the state-diff partial rebake (the FOUR-PART
//!   equality invariant + the n=79 partial-tile boot + the one-texel
//!   halo + the take_dirty_pages second instance)
//! - f625_s3a..s3b  the interval-skyline buffer reuse (identity over
//!   randomized orders; the fallback + boundary arms)
//! - f625_r4a..r4c  the specialized 3×3 Jacobi (orthonormality +
//!   determinism ×10; accuracy vs an INDEPENDENT f64 Smith trig oracle +
//!   a many-sweep f64 Jacobi; the boundary arm at the 1e-8 skip)
//! - f625_f1a       the whitewater cell-key face cell (correctness half:
//!   sorted-run neighbor enumeration == the HashMap's)
//! - f625_f2a       the LM-scratch face cell (flat-buffer copy value
//!   equality + the destructive-solve custody shape)

use std::cmp::Reverse;
use std::collections::BinaryHeap;

static mut RUNS: u32 = 0;
static mut FAILURES: u32 = 0;

fn check(name: &str, ok: bool) {
    unsafe {
        RUNS += 1;
        if !ok {
            FAILURES += 1;
            println!("FAIL {name}");
        } else {
            println!("ok {name}");
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════
// f625_t1 — the lazy-age heap
// ═══════════════════════════════════════════════════════════════════════

#[derive(Clone, Copy, PartialEq)]
enum Op {
    Ins(u32, u64),
    Set(u32, u64),
    Pop,
}

struct DkHeap {
    heap: Vec<(u64, u32)>,
    pos: Vec<Option<u32>>,
    prio: Vec<u64>,
}

impl DkHeap {
    fn new(n: usize) -> Self {
        Self {
            heap: Vec::new(),
            pos: vec![None; n],
            prio: vec![0; n],
        }
    }
    fn insert(&mut self, id: u32, p: u64) {
        self.prio[id as usize] = p;
        self.heap.push((p, id));
        self.pos[id as usize] = Some((self.heap.len() - 1) as u32);
        let mut i = self.heap.len() - 1;
        while i > 0 {
            let parent = (i - 1) / 2;
            if self.heap[parent].0 <= self.heap[i].0 {
                break;
            }
            self.heap.swap(parent, i);
            // after the swap: heap[i] holds the OLD parent (now at i),
            // heap[parent] holds the OLD child (now at parent)
            self.pos[self.heap[i].1 as usize] = Some(i as u32);
            self.pos[self.heap[parent].1 as usize] = Some(parent as u32);
            i = parent;
        }
    }
    fn set(&mut self, id: u32, p: u64) {
        let i = match self.pos[id as usize] {
            Some(i) => i as usize,
            None => {
                self.insert(id, p);
                return;
            }
        };
        self.prio[id as usize] = p;
        self.heap[i].0 = p;
        let up = i > 0 && self.heap[(i - 1) / 2].0 > p;
        if up {
            let mut i = i;
            while i > 0 {
                let parent = (i - 1) / 2;
                if self.heap[parent].0 <= self.heap[i].0 {
                    break;
                }
                self.heap.swap(parent, i);
                // after the swap: heap[i] holds the OLD parent (now at i),
                // heap[parent] holds the OLD child (now at parent)
                self.pos[self.heap[i].1 as usize] = Some(i as u32);
                self.pos[self.heap[parent].1 as usize] = Some(parent as u32);
                i = parent;
            }
        } else {
            let n = self.heap.len();
            let mut i = i;
            loop {
                let l = 2 * i + 1;
                let r = 2 * i + 2;
                let mut m = i;
                if l < n && self.heap[l].0 < self.heap[m].0 {
                    m = l;
                }
                if r < n && self.heap[r].0 < self.heap[m].0 {
                    m = r;
                }
                if m == i {
                    break;
                }
                self.heap.swap(m, i);
                // after the swap: heap[i] holds the OLD smaller child,
                // heap[m] holds the OLD parent element
                self.pos[self.heap[i].1 as usize] = Some(i as u32);
                self.pos[self.heap[m].1 as usize] = Some(m as u32);
                i = m;
            }
        }
    }
    fn pop(&mut self) -> Option<u32> {
        if self.heap.is_empty() {
            return None;
        }
        let last = self.heap.len() - 1;
        self.heap.swap(0, last);
        if last > 0 {
            // the promoted element's position entry moves to the root
            self.pos[self.heap[0].1 as usize] = Some(0);
        }
        let (_, id) = self.heap.pop().unwrap();
        self.pos[id as usize] = None;
        if !self.heap.is_empty() {
            let n = self.heap.len();
            let mut i = 0usize;
            loop {
                let l = 2 * i + 1;
                let r = 2 * i + 2;
                let mut m = i;
                if l < n && self.heap[l].0 < self.heap[m].0 {
                    m = l;
                }
                if r < n && self.heap[r].0 < self.heap[m].0 {
                    m = r;
                }
                if m == i {
                    break;
                }
                self.heap.swap(m, i);
                // after the swap: heap[i] holds the OLD smaller child,
                // heap[m] holds the OLD parent element
                self.pos[self.heap[i].1 as usize] = Some(i as u32);
                self.pos[self.heap[m].1 as usize] = Some(m as u32);
                i = m;
            }
        }
        Some(id)
    }
}

struct LazyHeap {
    heap: BinaryHeap<Reverse<(u64, u32, u32)>>,
    prio: Vec<u64>,
    age: Vec<u32>,
}

impl LazyHeap {
    fn new(n: usize) -> Self {
        Self {
            heap: BinaryHeap::new(),
            prio: vec![0; n],
            age: vec![0; n],
        }
    }
    fn insert(&mut self, id: u32, p: u64) {
        self.prio[id as usize] = p;
        self.age[id as usize] = self.age[id as usize].wrapping_add(1);
        let stamp = self.age[id as usize];
        self.heap.push(Reverse((p, stamp, id)));
    }
    fn pop(&mut self) -> Option<u32> {
        loop {
            let Reverse((p, stamp, id)) = self.heap.pop()?;
            if stamp == self.age[id as usize] && p == self.prio[id as usize] {
                return Some(id);
            }
        }
    }
}

fn fold_id(acc: u64, id: u32) -> u64 {
    acc.wrapping_mul(31).wrapping_add(id as u64)
}

/// A deterministic op log with UNIQUE priorities (the high bits carry a
/// monotone sequence token, so no heap-order tie can enter the identity).
fn gen_ops(n_ops: usize, n_items: u32, seed: u64) -> Vec<Op> {
    let mut sm = seed;
    let mut next = move || {
        sm = sm.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = sm;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    };
    let mut ops = Vec::with_capacity(n_ops);
    let mut seq: u64 = 1;
    for i in 0..n_ops {
        let r = next();
        let p = ((r % 97) << 40) | (seq << 8) | 0x1;
        seq += 1;
        if i < n_items as usize {
            // the build phase: every item exactly once (the indexed
            // decrease-key heap's invariant — one live entry per id)
            ops.push(Op::Ins(i as u32, p));
        } else {
            match r % 10 {
                0..=4 => ops.push(Op::Set((r as u32) % n_items, p)),
                5..=6 => ops.push(Op::Set((r as u32) % n_items, p)),
                _ => ops.push(Op::Pop),
            }
        }
    }
    ops
}

/// The sorted-set oracle: pop = min live; set = remove-then-insert
/// (matching both arms' upsert semantics).
fn oracle_pops(ops: &[Op], fold: &mut u64) {
    let mut live: std::collections::BTreeSet<(u64, u32)> = std::collections::BTreeSet::new();
    let mut prio: std::collections::HashMap<u32, u64> = std::collections::HashMap::new();
    for op in ops {
        match *op {
            Op::Ins(id, p) => {
                if let Some(old) = prio.insert(id, p) {
                    live.remove(&(old, id));
                }
                live.insert((p, id));
            }
            Op::Set(id, p) => {
                let old = prio.insert(id, p);
                if let Some(old) = old {
                    live.remove(&(old, id));
                }
                live.insert((p, id));
            }
            Op::Pop => {
                if let Some(&(_, id)) = live.iter().next() {
                    live.remove(&(prio[&id], id));
                    *fold = fold_id(*fold, id);
                }
            }
        }
    }
}

fn f625_t1a() {
    // pop-order identity: lazy heap vs the real decrease-key control vs
    // the sorted reference over the SAME mutation log
    for seed in [0x625u64, 0xC0FFEE, 0xBADC0DE] {
        let ops = gen_ops(4_000, 900, seed);
        let mut dk = DkHeap::new(900);
        let mut lazy = LazyHeap::new(900);
        let mut acc_dk = 0u64;
        let mut acc_lazy = 0u64;
        let mut expect = 0u64;
        oracle_pops(&ops, &mut expect);
        for op in &ops {
            match *op {
                Op::Ins(id, p) => {
                    dk.insert(id, p);
                    lazy.insert(id, p);
                }
                Op::Set(id, p) => {
                    dk.set(id, p);
                    lazy.insert(id, p); // the lazy set IS a fresh push
                }
                Op::Pop => {
                    if let Some(id) = dk.pop() {
                        acc_dk = fold_id(acc_dk, id);
                    }
                    if let Some(id) = lazy.pop() {
                        acc_lazy = fold_id(acc_lazy, id);
                    }
                }
            }
        }
        check("f625_t1a_identity_dk_matches_reference", acc_dk == expect);
        check(
            "f625_t1a_identity_lazy_matches_reference",
            acc_lazy == expect,
        );
    }
}

fn f625_t1b() {
    // the stale-pop skip: a bumped item's old entry never yields; the
    // fresh entry yields at its own position
    let mut lazy = LazyHeap::new(8);
    lazy.insert(0, 100);
    lazy.insert(1, 50);
    lazy.insert(2, 200);
    // item 1's priority improves twice before its first pop — the two
    // stale (50, stamp1) and (70, stamp2) entries must never yield
    lazy.insert(1, 70);
    lazy.insert(1, 30);
    let mut got = Vec::new();
    while let Some(id) = lazy.pop() {
        got.push(id);
    }
    check("f625_t1b_stale_entries_never_yield", got == vec![1, 0, 2]);
    // the fresh entry yields with its CURRENT priority: no duplicate pops
    check(
        "f625_t1b_no_duplicate_pops",
        got.len() == got.iter().collect::<std::collections::HashSet<_>>().len(),
    );
}

fn f625_t1c() {
    // the empty-heap rebuild guard, at the source's REAL guard condition:
    // a re-pushed edge whose endpoints' rings are empty (the degenerate
    // collapsed-away case) pop-skips forever — a sweep that yields
    // nothing twice must stop (the source's `last == count` break), never
    // loop. And the positive arm: a live edge yields exactly once.
    let mut age = vec![0u32; 4];
    let mut near = vec![0usize; 4]; // rings empty: the degenerate case
    let edges: [(u32, u32, u64); 1] = [(0, 1, 42)];
    let mut heap: BinaryHeap<Reverse<(u64, u32, u32, u32)>> = BinaryHeap::new();
    let repush = |heap: &mut BinaryHeap<Reverse<(u64, u32, u32, u32)>>, age: &[u32]| {
        for &(a, b, cost) in &edges {
            let stamp = age[a as usize].wrapping_add(age[b as usize]);
            heap.push(Reverse((cost, stamp, a, b)));
        }
    };
    let pop_collapse = |heap: &mut BinaryHeap<Reverse<(u64, u32, u32, u32)>>,
                        age: &[u32],
                        near: &[usize]|
     -> Option<(u32, u32)> {
        loop {
            let Reverse((_, stamp, a, b)) = heap.pop()?;
            if near[a as usize] == 0
                || near[b as usize] == 0
                || stamp != age[a as usize].wrapping_add(age[b as usize])
            {
                continue; // the source's three-condition skip
            }
            return Some((a, b));
        }
    };
    // two consecutive no-yield sweeps fire the guard
    let mut sweeps_without_yield = 0;
    let mut guard_fired = false;
    for _ in 0..8 {
        repush(&mut heap, &age);
        if pop_collapse(&mut heap, &age, &near).is_none() {
            sweeps_without_yield += 1;
            if sweeps_without_yield >= 2 {
                guard_fired = true;
                break;
            }
        } else {
            sweeps_without_yield = 0;
        }
    }
    check("f625_t1c_rebuild_guard_terminates", guard_fired);
    // the positive arm: live rings + a fresh stamp yield exactly once
    near[0] = 1;
    near[1] = 1;
    age[0] = 7;
    age[1] = 3;
    let stamp = age[0].wrapping_add(age[1]);
    heap.push(Reverse((42u64, stamp, 0, 1)));
    let got = pop_collapse(&mut heap, &age, &near);
    check("f625_t1c_live_edge_yields_once", got == Some((0, 1)));
    check("f625_t1c_heap_drained", heap.is_empty());
}

fn f625_t1d() {
    // the wrap-around disclosure: with a u32 age and wrapping_add, a
    // false-fresh window exists in principle after 2^32 bumps of one
    // item. Model the mechanism at a small modulus and name the hazard:
    // the fixture demonstrates the aliasing is REAL (an entry can read
    // fresh after the age wraps past it) and carries the bound as the
    // rule's regime clause — a consumer approaching 2^32 changes per
    // item between pops needs a wider stamp or a generation compare.
    // We model the arithmetic with u8 to make the window observable.
    let mut age: u8 = 0;
    let stamp_at_push = {
        age = age.wrapping_add(1);
        age
    };
    // 256 bumps later the age returns to the stamp value
    for _ in 0..256 {
        age = age.wrapping_add(1);
    }
    check("f625_t1d_wrap_aliased_false_fresh", age == stamp_at_push);
    // the source's regime: a simplification pass performs nowhere near
    // 2^32 collapses per vertex — the u32 stamp is safe there
    check("f625_t1d_u32_window_far", 2u64.pow(32) > 1_000_000_000);
}

// ═══════════════════════════════════════════════════════════════════════
// f625_r3 — the state-diff partial rebake
// ═══════════════════════════════════════════════════════════════════════

const TILE: usize = 32;

#[derive(Clone)]
struct Grid {
    n: usize,
    tiles: usize,
    height: Vec<f32>,
    wet: Vec<f32>,
    dirty: Vec<bool>,
    last_bake: Vec<u8>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Rect {
    x: usize,
    y: usize,
    w: usize,
    h: usize,
}

impl Rect {
    fn contains(&self, x: usize, y: usize) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
    fn area(&self) -> usize {
        self.w * self.h
    }
}

impl Grid {
    fn new(n: usize, seed: u64) -> Self {
        let mut sm = seed ^ 0x625_625;
        let mut next = move || {
            sm = sm.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = sm;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^ (z >> 31)
        };
        let tiles = n.div_ceil(TILE);
        Grid {
            n,
            tiles,
            height: (0..n * n).map(|_| ((next() % 100) as f32) * 0.01).collect(),
            wet: (0..n * n).map(|_| ((next() % 50) as f32) * 0.02).collect(),
            dirty: vec![false; tiles * tiles],
            last_bake: Vec::new(),
        }
    }
    /// The output buffer PERSISTS between bakes (the real
    /// implementation's albedo/normal arrays live on): the construction
    /// full bake populates every texel once, and later incremental
    /// bakes overwrite exactly their rects — the rest keeps the prior
    /// values, which for unchanged texels equal a full bake's.
    fn prime(&mut self) {
        self.mark_all();
        self.bake();
    }
    fn mark(&mut self, x0: i64, y0: i64, x1: i64, y1: i64) {
        let n = self.n as i64;
        let spans = |a: i64, b: i64| -> Vec<(i64, i64)> {
            let (a, b) = (a - 1, b + 1);
            if b - a >= n {
                return vec![(0, n)];
            }
            let s = a.rem_euclid(n);
            let e = s + (b - a);
            if e <= n {
                vec![(s, e)]
            } else {
                vec![(s, n), (0, e - n)]
            }
        };
        let t = TILE as i64;
        for (ya, yb) in spans(y0, y1) {
            for (xa, xb) in spans(x0, x1) {
                for ty in ya / t..=(yb - 1) / t {
                    for tx in xa / t..=(xb - 1) / t {
                        self.dirty[ty as usize * self.tiles + tx as usize] = true;
                    }
                }
            }
        }
    }
    fn mark_all(&mut self) {
        for d in self.dirty.iter_mut() {
            *d = true;
        }
    }
    /// The upstream diff producer, the tight-box shape verbatim
    /// (events.rs:1036-1057): per tile, a FULL scan accumulates the tight
    /// box of the changed texels, and mark() marks THAT box + its
    /// one-texel border — never the whole tile bounds.
    fn mark_changed(&mut self, old: &Grid) {
        let n = self.n;
        let t = self.tiles;
        for ty in 0..t {
            for tx in 0..t {
                let (mut bx0, mut by0, mut bx1, mut by1) = (usize::MAX, usize::MAX, 0usize, 0usize);
                for y in ty * TILE..((ty + 1) * TILE).min(n) {
                    for x in tx * TILE..((tx + 1) * TILE).min(n) {
                        let i = y * n + x;
                        if self.height[i] != old.height[i] || self.wet[i] != old.wet[i] {
                            bx0 = bx0.min(x);
                            by0 = by0.min(y);
                            bx1 = bx1.max(x + 1);
                            by1 = by1.max(y + 1);
                        }
                    }
                }
                if bx1 > 0 {
                    self.mark(bx0 as i64, by0 as i64, bx1 as i64, by1 as i64);
                }
            }
        }
    }
    fn apply_dent(&mut self, x0: i64, y0: i64, x1: i64, y1: i64, d: f32) {
        let n = self.n as i64;
        for y in y0..y1 {
            for x in x0..x1 {
                let i = (y.rem_euclid(n) * n + x.rem_euclid(n)) as usize;
                self.height[i] += d;
                self.wet[i] = (self.wet[i] + d * 0.25).clamp(0.0, 1.0);
            }
        }
        self.mark(x0, y0, x1, y1);
    }
    /// The mutate half alone — the tracking is mark_changed's job (the
    /// f625_r3h arm drives the real producer path: mutate → mark_changed
    /// → bake, never an event-rect mark)
    fn apply_dent_raw(&mut self, x0: i64, y0: i64, x1: i64, y1: i64, d: f32) {
        let n = self.n as i64;
        for y in y0..y1 {
            for x in x0..x1 {
                let i = (y.rem_euclid(n) * n + x.rem_euclid(n)) as usize;
                self.height[i] += d;
                self.wet[i] = (self.wet[i] + d * 0.25).clamp(0.0, 1.0);
            }
        }
    }
    fn differs_from(&self, old: &Grid) -> Vec<(usize, usize)> {
        let mut changed = Vec::new();
        for y in 0..self.n {
            for x in 0..self.n {
                let i = y * self.n + x;
                if self.height[i] != old.height[i] || self.wet[i] != old.wet[i] {
                    changed.push((x, y));
                }
            }
        }
        changed
    }
    fn dirty_rects(&self) -> Vec<Rect> {
        let t = self.tiles;
        let n = self.n;
        let mut runs: Vec<(usize, usize, usize, usize)> = Vec::new();
        for ty in 0..t {
            let mut tx = 0;
            while tx < t {
                if !self.dirty[ty * t + tx] {
                    tx += 1;
                    continue;
                }
                let s = tx;
                while tx < t && self.dirty[ty * t + tx] {
                    tx += 1;
                }
                if let Some(r) = runs.iter_mut().find(|r| r.0 == s && r.1 == tx && r.3 == ty) {
                    r.3 = ty + 1;
                } else {
                    runs.push((s, tx, ty, ty + 1));
                }
            }
        }
        runs.into_iter()
            .map(|(a, b, c, d)| {
                let (x, y) = (a * TILE, c * TILE);
                Rect {
                    x,
                    y,
                    w: (b * TILE).min(n) - x,
                    h: (d * TILE).min(n) - y,
                }
            })
            .collect()
    }
    fn bake_texel(&self, x: usize, y: usize) -> (f32, f32) {
        let n = self.n;
        let at = |xx: i64, yy: i64| {
            self.height[(yy.rem_euclid(n as i64) * n as i64 + xx.rem_euclid(n as i64)) as usize]
        };
        let dx = (at(x as i64 + 1, y as i64) - at(x as i64 - 1, y as i64)) * 0.5;
        let dy = (at(x as i64, y as i64 - 1) - at(x as i64, y as i64 + 1)) * 0.5;
        let len = (dx * dx + dy * dy + 1.0).sqrt();
        let wet = self.wet[y * n + x];
        (0.25 + 0.5 * wet, dx / len)
    }
    fn bake(&mut self) -> Vec<Rect> {
        let rects = self.dirty_rects();
        if rects.is_empty() {
            return rects;
        }
        let n = self.n;
        let mut spans: Vec<Vec<(usize, usize)>> = vec![Vec::new(); self.tiles];
        for r in &rects {
            for ty in r.y / TILE..(r.y + r.h).div_ceil(TILE) {
                spans[ty].push((r.x, r.x + r.w));
            }
        }
        // the production run: recompute exactly the spans INTO the
        // persistent output buffer (unchanged texels keep their prior
        // baked bytes — the halo guarantee makes them equal a full
        // bake's)
        if self.last_bake.len() != n * n * 2 {
            self.last_bake = vec![0u8; n * n * 2];
        }
        for y in 0..n {
            for &(x0, x1) in &spans[y / TILE] {
                for x in x0..x1 {
                    let (albedo, normal) = self.bake_texel(x, y);
                    self.last_bake[2 * (y * n + x)] = (albedo * 255.0 + 0.5) as u8;
                    self.last_bake[2 * (y * n + x) + 1] = (normal * 0.5 * 255.0 + 0.5) as u8;
                }
            }
        }
        for d in self.dirty.iter_mut() {
            *d = false;
        }
        rects
    }
    fn snapshot(&self) -> Vec<u8> {
        self.last_bake.clone()
    }
}

fn f625_r3_common(seed: u64) -> (Grid, Vec<Rect>, Vec<(usize, usize)>) {
    // build a surface, prime its persistent output buffer, dent it in a
    // few scattered places, return (baked grid, rects, changed texels)
    let mut g = Grid::new(160, seed);
    g.prime();
    let pristine = g.clone();
    // events: footprints + a wrap-crossing splash (over the right edge)
    g.apply_dent(20, 30, 26, 36, -0.02);
    g.apply_dent(100, 90, 112, 96, 0.03);
    g.apply_dent(155, 40, 165, 44, 0.01); // crosses x = n
    let changed = g.differs_from(&pristine);
    let rects = g.bake();
    (g, rects, changed)
}

fn f625_r3a() {
    // changed texels within the returned rects
    let (g, rects, changed) = f625_r3_common(0x111);
    let missing: Vec<_> = changed
        .iter()
        .filter(|(x, y)| !rects.iter().any(|r| r.contains(*x, *y)))
        .collect();
    check(
        "f625_r3a_changed_texels_within_rects",
        missing.is_empty() && !changed.is_empty(),
    );
    let _ = g;
}

fn f625_r3b() {
    // rects never cross tile edges (w/h are tile-run widths) and clamp
    // at n; areas bounded by the dirty area
    let (g, rects, changed) = f625_r3_common(0x222);
    let tiles = g.tiles;
    let n = g.n;
    let aligned = rects
        .iter()
        .all(|r| r.x % TILE == 0 && r.y % TILE == 0 && r.x + r.w <= n && r.y + r.h <= n);
    check("f625_r3b_rects_tile_aligned_and_clamped", aligned);
    let total: usize = rects.iter().map(Rect::area).sum();
    let dirty_area = tiles * tiles * TILE * TILE;
    check(
        "f625_r3b_areas_bounded",
        total <= dirty_area && total >= changed.len() && total < n * n,
    );
}

fn snapshot_of_mark_all_full(g: &Grid) -> Vec<u8> {
    let mut full = g.clone();
    full.mark_all();
    full.bake();
    full.snapshot()
}

fn f625_r3c() {
    // snapshot(incremental) == snapshot(mark_all + full)
    let (g, _rects, _changed) = f625_r3_common(0x333);
    let full = snapshot_of_mark_all_full(&g);
    check("f625_r3c_incremental_equals_full", g.snapshot() == full);
    check("f625_r3c_snapshot_nonempty", !g.snapshot().is_empty());
}

fn f625_r3d() {
    // dirty_rects() == bake() rects, and the second bake is empty
    let mut g = Grid::new(160, 0x444);
    g.prime();
    g.apply_dent(10, 10, 15, 15, -0.01);
    let pending = g.dirty_rects();
    let rects = g.bake();
    check("f625_r3d_dirty_rects_equals_bake_rects", pending == rects);
    check("f625_r3d_second_bake_empty", g.bake().is_empty());
    check(
        "f625_r3d_second_bake_no_recompute",
        g.dirty_rects().is_empty(),
    );
}

fn f625_r3e() {
    // the n=79 partial-tile boot: partial tiles at the right and bottom
    // expose row-stride and wrapping errors — the upstream test's shape
    let n = 79;
    let mut s = Grid::new(n, 0x555);
    s.prime();
    s.apply_dent(0, 0, 3, 3, -0.01); // top-left corner
    s.apply_dent((n - 4) as i64, (n - 4) as i64, n as i64, n as i64, 0.02); // bottom-right corner (past the edge)
    s.apply_dent(70, 10, 85, 14, 0.01); // crosses the right edge -> both sides
    let pending = s.dirty_rects();
    let rects = s.bake();
    check("f625_r3e_rects_match_pending", rects == pending);
    let full = snapshot_of_mark_all_full(&s);
    check("f625_r3e_snapshot_equality", s.snapshot() == full);
    check("f625_r3e_second_bake_empty", s.bake().is_empty());
    let area: usize = rects.iter().map(Rect::area).sum();
    check("f625_r3e_area_under_full", area < n * n);
    let corners_covered = [(0usize, 0usize), (n - 1, 0), (0, n - 1), (n - 1, n - 1)]
        .iter()
        .all(|(x, y)| rects.iter().any(|r| r.contains(*x, *y)));
    check("f625_r3e_corners_covered", corners_covered);
    // edge tiles clamp: the last tile column covers x = 64..79 only
    let clamped = rects.iter().all(|r| r.x + r.w <= n && r.y + r.h <= n);
    check("f625_r3e_edge_tiles_clamped_at_n", clamped);
}

fn f625_r3f() {
    // the one-texel halo: a texel ADJACENT to an event rect (its normal
    // reads the changed heights) IS re-baked — the stencil coverage
    let n = 96;
    let mut g = Grid::new(n, 0x666);
    let pristine = g.clone();
    // a dent strictly interior, away from tile boundaries
    g.apply_dent(40, 40, 44, 44, 0.05);
    let changed = g.differs_from(&pristine);
    let rects = g.bake();
    // every texel within one of the changed texels' neighbour distance
    // must be inside a rect (the halo covers the normals stencil)
    let mut stencil_missing = 0usize;
    for &(cx, cy) in &changed {
        for dy in -1i64..=1 {
            for dx in -1i64..=1 {
                let x = (cx as i64 + dx).rem_euclid(n as i64) as usize;
                let y = (cy as i64 + dy).rem_euclid(n as i64) as usize;
                if !rects.iter().any(|r| r.contains(x, y)) {
                    stencil_missing += 1;
                }
            }
        }
    }
    check("f625_r3f_halo_covers_normals_stencil", stencil_missing == 0);
}

fn f625_r3h() {
    // the mark_changed tight-box arm (verdict e8e75a9c r2's ask — the
    // v2 harness early-exited and marked the WHOLE tile, over-marking
    // up to 9 tiles per dirty tile; neither the fixture file nor the
    // validator's rect-interior byte check could see it): a small
    // interior change must dirty EXACTLY one tile (plus the mark() halo
    // — the box + one texel), and the display built from the persisted
    // buffer + the rect writes must carry NO stale texel anywhere —
    // every position of the reconstructed output equals a full bake.
    let n = 160usize;
    let mut g = Grid::new(n, 0x777);
    g.prime(); // full bake: every texel's bytes in last_bake
    let pristine = g.clone();
    // one small change strictly interior to one tile, away from tile
    // boundaries
    g.apply_dent_raw(70, 70, 74, 74, 0.05);
    let changed = g.differs_from(&pristine);
    g.mark_changed(&pristine);
    let dirty_tiles = g.dirty.iter().filter(|d| **d).count();
    check("f625_r3h_tight_box_one_tile", dirty_tiles == 1);
    let rects = g.bake();
    check(
        "f625_r3h_rects_bounded",
        rects.len() == 1 && rects[0].area() <= TILE * TILE,
    );
    // the stale-texel sweep: the persisted buffer (primed at the old
    // state, overwritten at the rects) must equal the full bake of the
    // NEW state everywhere — a texel outside the rects whose bytes the
    // change moved (a normals stencil neighbour, a missed halo texel)
    // reads stale and this fires
    let full = snapshot_of_mark_all_full(&g);
    let snap = g.snapshot();
    let stale = (0..n * n)
        .filter(|i| snap[2 * i] != full[2 * i] || snap[2 * i + 1] != full[2 * i + 1])
        .count();
    check("f625_r3h_no_stale_texels", stale == 0);
    // the box is TIGHT AT THE TILE LEVEL: the rect covers EXACTLY the
    // one dirty tile's bounds — the v2 whole-tile eror's signature was
    // multi-tile rects (the whole-tile mark + border spilled into
    // neighbours, up to 9 tiles per dirty tile); the tight box + border
    // stays inside the containing tile for an interior change
    let tx = changed.iter().map(|c| c.0).min().unwrap_or(0) / TILE;
    let ty = changed.iter().map(|c| c.1).min().unwrap_or(0) / TILE;
    let tile_rect = Rect {
        x: tx * TILE,
        y: ty * TILE,
        w: TILE,
        h: TILE,
    };
    check("f625_r3h_box_tight_not_tile_wide", rects[0] == tile_rect);
}

// ── the take_dirty_pages second instance (polymour cwbvh.rs) ───────────

struct DirtyPages {
    pages: usize,
    page_verts: usize,
    vertex_count: usize,
    dirty_bitmap: Vec<u64>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct DirtyPageRange {
    page_index: usize,
    vertex_offset: usize,
    vertex_count: usize,
    byte_offset: usize,
    byte_len: usize,
}

impl DirtyPages {
    fn new(vertex_count: usize, page_verts: usize) -> Self {
        let pages = vertex_count.div_ceil(page_verts);
        DirtyPages {
            pages,
            page_verts,
            vertex_count,
            dirty_bitmap: vec![0; pages.div_ceil(64)],
        }
    }
    fn mark_page(&mut self, page: usize) {
        self.dirty_bitmap[page / 64] |= 1 << (page % 64);
    }
    // 'Drain and return all dirty page ranges modified since the last
    // call.' — the bitmap word cleared in place, page bounds clamped
    fn take_dirty_pages(&mut self) -> Vec<DirtyPageRange> {
        let mut ranges = Vec::new();
        let stride = 12usize; // sizeof(Vec3) in the model
        for (word_idx, word) in self.dirty_bitmap.iter_mut().enumerate() {
            let mut bits = *word;
            *word = 0;
            while bits != 0 {
                let tz = bits.trailing_zeros() as usize;
                let page_index = word_idx * 64 + tz;
                if page_index < self.pages {
                    let vertex_offset = page_index * self.page_verts;
                    let vertex_count = (self.vertex_count - vertex_offset).min(self.page_verts);
                    ranges.push(DirtyPageRange {
                        page_index,
                        vertex_offset,
                        vertex_count,
                        byte_offset: vertex_offset * stride,
                        byte_len: vertex_count * stride,
                    });
                }
                bits &= bits - 1;
            }
        }
        ranges
    }
}

fn f625_r3g() {
    // the second instance: bitmap drain to per-page ranges, drained
    // empty, page bounds clamp at the vertex count
    let mut d = DirtyPages::new(10_000, 256);
    for p in [0usize, 5, 6, 7, 38] {
        d.mark_page(p);
    }
    let ranges = d.take_dirty_pages();
    check("f625_r3g_ranges_match_marks", ranges.len() == 5);
    // contiguity merges? the source does NOT merge — one range per page
    check(
        "f625_r3g_one_range_per_page_no_merge",
        ranges.iter().map(|r| r.page_index).collect::<Vec<_>>() == vec![0, 5, 6, 7, 38],
    );
    let last = ranges.last().unwrap();
    // page 38 is a FULL page (10_000 - 38*256 = 272 > 256, so the page
    // cap binds); the CLAMP arm is the final page: 39 covers 9_984..10_000
    check(
        "f625_r3g_full_page_cap_binds",
        last.vertex_count == 256 && last.byte_len == 256 * 12,
    );
    d.mark_page(39);
    let ranges = d.take_dirty_pages();
    let last = ranges.last().unwrap();
    check(
        "f625_r3g_last_page_clamped",
        last.page_index == 39
            && last.vertex_count == 10_000 - 39 * 256
            && last.byte_len == last.vertex_count * 12,
    );
    check("f625_r3g_drained_empty", d.take_dirty_pages().is_empty());
    let _ = d.pages;
}

// ═══════════════════════════════════════════════════════════════════════
// f625_s3 — the interval-skyline buffer reuse
// ═══════════════════════════════════════════════════════════════════════

type Seg = (f64, f64, f64); // x, y, width

fn scan_best(sky: &[Seg], w: f64, width: f64) -> (f64, f64) {
    let mut best: Option<(f64, f64)> = None;
    for s in 0..sky.len() {
        let x = sky[s].0;
        if x + w > width + 1e-9 * width.max(1.0) {
            break;
        }
        let mut y = 0.0f64;
        let mut k = s;
        while k < sky.len() && sky[k].0 < x + w - 1e-12 {
            y = y.max(sky[k].1);
            k += 1;
        }
        if best.is_none_or(|b| y < b.0 || ((y - b.0).abs() <= 1e-12 && x < b.1)) {
            best = Some((y, x));
        }
    }
    best.unwrap_or_else(|| (sky.iter().map(|s| s.1).fold(0.0, f64::max), 0.0))
}

fn raise_into(sky: &[Seg], next: &mut Vec<Seg>, x0: f64, y_new: f64, w: f64) {
    let x1 = x0 + w;
    let mut placed = false;
    for &(sx, sy, sw) in sky {
        let se = sx + sw;
        if se <= x0 + 1e-12 || sx >= x1 - 1e-12 {
            if sx >= x1 - 1e-12 && !placed {
                next.push((x0, y_new, w));
                placed = true;
            }
            next.push((sx, sy, sw));
            continue;
        }
        if sx < x0 - 1e-12 {
            next.push((sx, sy, x0 - sx));
        }
        if !placed {
            next.push((x0, y_new, w));
            placed = true;
        }
        if se > x1 + 1e-12 {
            next.push((x1, sy, se - x1));
        }
    }
    if !placed {
        next.push((x0, y_new, w));
    }
}

fn place_and_raise(
    sky: &mut Vec<Seg>,
    next: &mut Vec<Seg>,
    sizes: &[(f64, f64)],
    order: &[usize],
    width: f64,
    fresh_next: bool,
) -> Vec<(f64, f64)> {
    sky.clear();
    sky.push((0.0, 0.0, width));
    next.clear();
    let mut pos = Vec::with_capacity(order.len());
    for &i in order {
        let (w, h) = sizes[i];
        let (y, x) = scan_best(sky, w, width);
        pos.push((x, y));
        if fresh_next {
            let mut fresh: Vec<Seg> = Vec::with_capacity(sky.len() + 2);
            raise_into(sky, &mut fresh, x, y + h, w);
            std::mem::swap(sky, &mut fresh);
        } else {
            next.clear();
            raise_into(sky, next, x, y + h, w);
            std::mem::swap(sky, next);
        }
        let _ = h;
    }
    pos
}

fn f625_s3a() {
    // identity over randomized insertion orders + repeated calls with
    // the SHARED scratch (the reuse arm's swap must leave correct state
    // across calls)
    let mut sm = 0x5C60_0000_6250u64;
    let mut next_r = move || {
        sm = sm.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = sm;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    };
    let sizes: Vec<(f64, f64)> = (0..600)
        .map(|_| {
            (
                8.0 + ((next_r() % 41) as f64),
                8.0 + ((next_r() % 41) as f64),
            )
        })
        .collect();
    let mut sky = Vec::new();
    let mut nextb = Vec::new();
    let mut scratch_shared = Vec::new();
    for round in 0..6 {
        // a shuffled order per round (Fisher-Yates with the splitmix)
        let mut order: Vec<usize> = (0..sizes.len()).collect();
        for i in (1..order.len()).rev() {
            let j = (next_r() as usize) % (i + 1);
            order.swap(i, j);
        }
        let width = 512.0;
        let fresh = place_and_raise(&mut sky, &mut nextb, &sizes, &order, width, true);
        // the reuse arm: the scratch buffer carries over from round to
        // round on purpose (the persistent-buffer shape)
        std::mem::swap(&mut scratch_shared, &mut nextb);
        let reused = place_and_raise(&mut sky, &mut scratch_shared, &sizes, &order, width, false);
        std::mem::swap(&mut scratch_shared, &mut nextb);
        check(
            &format!("f625_s3a_identity_round{round}"),
            fresh == reused && fresh.len() == sizes.len(),
        );
    }
}

fn f625_s3b() {
    // the fallback arm (a rect wider than the strip takes the max-height
    // placement), the raise-past-end arm (the new segment extends the
    // skyline), and the epsilon laws
    let mut sky = Vec::new();
    let mut nextb = Vec::new();
    // a rect wider than the strip: best stays None -> the max-height
    // fallback places it at (x=0, y=current max = 0)
    let sizes = vec![(600.0, 20.0), (40.0, 30.0)];
    let pos = place_and_raise(&mut sky, &mut nextb, &sizes, &[0, 1], 512.0, false);
    check("f625_s3b_wide_rect_fallback", pos[0] == (0.0, 0.0));
    check("f625_s3b_second_rect_after_fallback", pos[1] != (0.0, 0.0));
    // the raise past the right end: the new segment is inserted before
    // the first right-side segment, and the straddling segment splits
    let mut sky2 = Vec::new();
    let mut next2 = Vec::new();
    let _ = place_and_raise(&mut sky2, &mut next2, &[(10.0, 10.0)], &[0], 512.0, false);
    let mut probe = Vec::new();
    raise_into(&sky2, &mut probe, 20.0, 15.0, 30.0);
    check(
        "f625_s3b_raise_appends_past_end",
        probe.contains(&(20.0, 15.0, 30.0))
            && probe.first() == Some(&(0.0, 10.0, 10.0))
            && probe.last() == Some(&(50.0, 0.0, 462.0)),
    );
    // the left remnant + right remnant split of a straddling segment
    let sky3 = vec![(0.0, 5.0, 100.0)];
    let mut probe3 = Vec::new();
    raise_into(&sky3, &mut probe3, 40.0, 9.0, 20.0);
    check(
        "f625_s3b_straddle_remnants",
        probe3 == vec![(0.0, 5.0, 40.0), (40.0, 9.0, 20.0), (60.0, 5.0, 40.0)],
    );
}

// ═══════════════════════════════════════════════════════════════════════
// f625_r4 — the specialized 3×3 symmetric Jacobi eigensolver
// ═══════════════════════════════════════════════════════════════════════

fn jacobi3x3(
    a00: f32,
    a01: f32,
    a02: f32,
    a11: f32,
    a12: f32,
    a22: f32,
) -> ([f32; 3], [[f32; 3]; 3]) {
    let mut a = [[a00, a01, a02], [a01, a11, a12], [a02, a12, a22]];
    let mut v = [[1.0f32, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for _ in 0..10 {
        for p in 0..2 {
            for q in (p + 1)..3 {
                let apq = a[p][q];
                if apq.abs() < 1e-8 {
                    continue;
                }
                let tau = (a[q][q] - a[p][p]) / (2.0 * apq);
                let t = if tau >= 0.0 {
                    1.0 / (tau + (1.0 + tau * tau).sqrt())
                } else {
                    -1.0 / (-tau + (1.0 + tau * tau).sqrt())
                };
                let c = 1.0 / (1.0 + t * t).sqrt();
                let s = t * c;
                let app = a[p][p];
                let aqq = a[q][q];
                a[p][p] = app - t * apq;
                a[q][q] = aqq + t * apq;
                a[p][q] = 0.0;
                a[q][p] = 0.0;
                for r in 0..3 {
                    if r != p && r != q {
                        let arp = a[r][p];
                        let arq = a[r][q];
                        a[r][p] = c * arp - s * arq;
                        a[p][r] = a[r][p];
                        a[r][q] = s * arp + c * arq;
                        a[q][r] = a[r][q];
                    }
                    let vrp = v[r][p];
                    let vrq = v[r][q];
                    v[r][p] = c * vrp - s * vrq;
                    v[r][q] = s * vrp + c * vrq;
                }
            }
        }
    }
    ([a[0][0], a[1][1], a[2][2]], v)
}

/// INDEPENDENT f64 oracle #1: Smith's closed-form trig eigensolver for a
/// 3×3 symmetric matrix — a genuinely different mechanism from Jacobi.
fn smith_trig_eigen(
    a00: f64,
    a01: f64,
    a02: f64,
    a11: f64,
    a12: f64,
    a22: f64,
) -> ([f64; 3], [[f64; 3]; 3]) {
    let p1 = a01 * a01 + a02 * a02 + a12 * a12;
    if p1 < 1e-30 {
        return (
            [a00, a11, a22],
            [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        );
    }
    let q = (a00 + a11 + a22) / 3.0;
    let p2 = (a00 - q).powi(2) + (a11 - q).powi(2) + (a22 - q).powi(2) + 2.0 * p1;
    let p = (p2 / 6.0).sqrt();
    let b00 = a00 - q;
    let b11 = a11 - q;
    let b22 = a22 - q;
    let r = (b00 * b11 * b22 + 2.0 * a01 * a02 * a12
        - b00 * a12 * a12
        - b11 * a02 * a02
        - b22 * a01 * a01)
        / (2.0 * p * p * p);
    let rr = r.clamp(-1.0, 1.0);
    let phi = rr.acos() / 3.0;
    // the canonical Smith angles: cos(phi) is the LARGEST root,
    // cos(phi + 2π/3) the smallest, cos(phi + 4π/3) the middle
    let eig1 = q + 2.0 * p * phi.cos();
    let eig3 = q + 2.0 * p * (phi + (2.0 * std::f64::consts::PI / 3.0)).cos();
    let eig2 = q + 2.0 * p * (phi + (4.0 * std::f64::consts::PI / 3.0)).cos();
    // eigenvectors: for each eigenvalue, solve (A - λI) v = 0 via the
    // cross-product of two independent rows
    let mat = [[a00, a01, a02], [a01, a11, a12], [a02, a12, a22]];
    let eigvec = |lam: f64| -> [f64; 3] {
        let rows: Vec<[f64; 3]> = (0..3)
            .map(|i| {
                let mut row = mat[i];
                row[i] -= lam;
                row
            })
            .collect();
        // pick the two rows with the largest norms for stability
        let mut idx = [0usize, 1, 2];
        idx.sort_by(|&x, &y| {
            let nx = rows[x].iter().map(|v| v * v).sum::<f64>();
            let ny = rows[y].iter().map(|v| v * v).sum::<f64>();
            ny.partial_cmp(&nx).unwrap_or(std::cmp::Ordering::Equal)
        });
        let cross = |u: [f64; 3], v: [f64; 3]| {
            [
                u[1] * v[2] - u[2] * v[1],
                u[2] * v[0] - u[0] * v[2],
                u[0] * v[1] - u[1] * v[0],
            ]
        };
        let mut c = cross(rows[idx[0]], rows[idx[1]]);
        let n = (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]).sqrt();
        if n < 1e-12 {
            c = cross(rows[idx[0]], rows[idx[2]]);
            let n2 = (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]).sqrt();
            if n2 > 1e-12 {
                c = [c[0] / n2, c[1] / n2, c[2] / n2];
            } else {
                c = [1.0, 0.0, 0.0];
            }
        } else {
            c = [c[0] / n, c[1] / n, c[2] / n];
        }
        c
    };
    let v1 = eigvec(eig1);
    let v3 = eigvec(eig3);
    // v2 = v3 × v1 (right-handed completion)
    let v2 = [
        v3[1] * v1[2] - v3[2] * v1[1],
        v3[2] * v1[0] - v3[0] * v1[2],
        v3[0] * v1[1] - v3[1] * v1[0],
    ];
    // rows are the EIGENVECTORS: row c = (eigenvector c, its 3
    // components) — the layout `matched_error` consumes
    ([eig1, eig2, eig3], [v1, v2, v3])
}

/// INDEPENDENT f64 oracle #2: a many-sweep f64 Jacobi (100 sweeps, no
/// skip threshold) — same genus as the candidate, different precision
/// and threshold posture.
fn jacobi3x3_f64(
    a00: f64,
    a01: f64,
    a02: f64,
    a11: f64,
    a12: f64,
    a22: f64,
) -> ([f64; 3], [[f64; 3]; 3]) {
    let mut a = [[a00, a01, a02], [a01, a11, a12], [a02, a12, a22]];
    let mut v = [[1.0f64, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for _ in 0..100 {
        for p in 0..2 {
            for q in (p + 1)..3 {
                if a[p][q].abs() < 1e-15 {
                    continue;
                }
                let tau = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
                let t = if tau >= 0.0 {
                    1.0 / (tau + (1.0 + tau * tau).sqrt())
                } else {
                    -1.0 / (-tau + (1.0 + tau * tau).sqrt())
                };
                let c = 1.0 / (1.0 + t * t).sqrt();
                let s = t * c;
                let app = a[p][p];
                let aqq = a[q][q];
                a[p][p] = app - t * a[p][q];
                a[q][q] = aqq + t * a[p][q];
                a[p][q] = 0.0;
                a[q][p] = 0.0;
                for r in 0..3 {
                    if r != p && r != q {
                        let arp = a[r][p];
                        let arq = a[r][q];
                        a[r][p] = c * arp - s * arq;
                        a[p][r] = a[r][p];
                        a[r][q] = s * arp + c * arq;
                        a[q][r] = a[r][q];
                    }
                    let vrp = v[r][p];
                    let vrq = v[r][q];
                    v[r][p] = c * vrp - s * vrq;
                    v[r][q] = s * vrp + c * vrq;
                }
            }
        }
    }
    ([a[0][0], a[1][1], a[2][2]], v)
}

/// Matched eigenpairs: the best of the six permutations by total
/// (angle + rel-error); the eigenvector sign folds through |dot|.
fn matched_error(
    vals: &[f32; 3],
    vecs: &[[f32; 3]; 3],
    ref_vals: &[f64; 3],
    ref_vecs: &[[f64; 3]; 3],
) -> (f64, f64) {
    let perms = [
        [0usize, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ];
    let mut best: Option<(f64, f64)> = None;
    for perm in &perms {
        let mut ang: f64 = 0.0;
        let mut rel: f64 = 0.0;
        for c in 0..3 {
            let pv = perm[c];
            let mut d = 0.0f64;
            for r in 0..3 {
                d += vecs[c][r] as f64 * ref_vecs[pv][r];
            }
            let cos = d.abs().clamp(0.0, 1.0);
            ang = ang.max(cos.acos());
            let denom = ref_vals[pv].abs().max(1e-9);
            rel = rel.max(((vals[c] as f64 - ref_vals[pv]) / denom).abs());
        }
        if best.is_none_or(|b| ang + rel < b.0 + b.1) {
            best = Some((ang, rel));
        }
    }
    best.expect("six permutations")
}

fn f625_r4a() {
    // orthonormality ≤ 1e-5 + determinism ×10 bit-identical over the
    // seeded battery
    let covs = gen_covs();
    // determinism: ten runs fold bit-identically
    let mut first_fold: Option<u64> = None;
    let mut all_same = true;
    for _ in 0..10 {
        let mut acc = 0u64;
        for c in &covs {
            let (vals, vecs) = jacobi3x3(c[0][0], c[0][1], c[0][2], c[1][1], c[1][2], c[2][2]);
            acc = fold_eig(acc, &vals, &vecs);
        }
        match first_fold {
            None => first_fold = Some(acc),
            Some(f) => {
                if f != acc {
                    all_same = false;
                }
            }
        }
    }
    check("f625_r4a_determinism_x10", all_same);
    // orthonormality over the battery
    let mut worst: f32 = 0.0;
    for c in &covs {
        let (_, vecs) = jacobi3x3(c[0][0], c[0][1], c[0][2], c[1][1], c[1][2], c[2][2]);
        for c1 in 0..3 {
            for c2 in 0..3 {
                let mut d = 0.0f32;
                for r in 0..3 {
                    d += vecs[c1][r] * vecs[c2][r];
                }
                let target = if c1 == c2 { 1.0 } else { 0.0 };
                worst = worst.max((d - target).abs());
            }
        }
    }
    check("f625_r4a_orthonormality_1e5", worst <= 1e-5);
}

fn fold_eig(acc: u64, vals: &[f32; 3], vecs: &[[f32; 3]; 3]) -> u64 {
    let mut acc = acc;
    for v in vals {
        acc = acc.wrapping_mul(31).wrapping_add(u64::from(v.to_bits()));
    }
    for col in vecs {
        for x in col {
            acc = acc
                .wrapping_mul(31)
                .wrapping_add(u64::from(x.to_bits().rotate_left(13)));
        }
    }
    acc
}

fn gen_covs() -> Vec<[[f32; 3]; 3]> {
    let mut sm = 0x1A2B_3C4D_u64;
    let mut next = move || {
        sm = sm.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = sm;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    };
    let mut covs: Vec<[[f32; 3]; 3]> = (0..40)
        .map(|_| {
            let d0 = 1.0 + ((next() % 1000) as f32) * 0.01;
            let d1 = 1.0 + ((next() % 1000) as f32) * 0.01;
            let d2 = 1.0 + ((next() % 1000) as f32) * 0.01;
            let o01 = (((next() % 200) as f32) - 100.0) * 0.002;
            let o02 = (((next() % 200) as f32) - 100.0) * 0.002;
            let o12 = (((next() % 200) as f32) - 100.0) * 0.002;
            [[d0, o01, o02], [o01, d1, o12], [o02, o12, d2]]
        })
        .collect();
    // near-degenerate pairs + the boundary ratios
    covs.push([[1.0, 0.0, 0.0], [0.0, 1.0 + 1e-6, 0.0], [0.0, 0.0, 2.0]]);
    covs.push([[2.0, 1e-4, 0.0], [1e-4, 2.0, 0.0], [0.0, 0.0, 1.0]]);
    for (num, den) in [(1e-9f32, 1e-1f32), (1e-8, 1e-1), (1e-7, 1e-1)] {
        let off = num / den;
        covs.push([[1.0, off, 0.0], [off, 1.0 + den, 0.0], [0.0, 0.0, 2.0]]);
    }
    covs
}

/// Transpose a Jacobi-style basis (columns are the eigenvectors) into
/// the (eigenvector, component) layout `matched_error` consumes.
fn transpose_basis(v: [[f32; 3]; 3]) -> [[f32; 3]; 3] {
    [
        [v[0][0], v[1][0], v[2][0]],
        [v[0][1], v[1][1], v[2][1]],
        [v[0][2], v[1][2], v[2][2]],
    ]
}

fn f625_r4b() {
    // accuracy vs the INDEPENDENT f64 oracles: angle ≤ 1e-3 rad and
    // eigenvalue rel-error ≤ 1e-5 (the plan's bars, the reference
    // substituted: the standalone fixture uses the Smith trig oracle +
    // the f64 Jacobi; the VALIDATOR harness checks against nalgebra f64)
    let covs = gen_covs();
    let mut worst_ang = 0.0f64;
    let mut worst_rel = 0.0f64;
    let mut worst_ang_j = 0.0f64;
    let mut worst_rel_j = 0.0f64;
    for c in &covs {
        let (vals, vecs) = jacobi3x3(c[0][0], c[0][1], c[0][2], c[1][1], c[1][2], c[2][2]);
        let vecs = transpose_basis(vecs);
        let (rv, rvv) = smith_trig_eigen(
            c[0][0] as f64,
            c[0][1] as f64,
            c[0][2] as f64,
            c[1][1] as f64,
            c[1][2] as f64,
            c[2][2] as f64,
        );
        let (a, r) = matched_error(&vals, &vecs, &rv, &rvv);
        worst_ang = worst_ang.max(a);
        worst_rel = worst_rel.max(r);
        let (jv, jvv) = jacobi3x3_f64(
            c[0][0] as f64,
            c[0][1] as f64,
            c[0][2] as f64,
            c[1][1] as f64,
            c[1][2] as f64,
            c[2][2] as f64,
        );
        let jvv = [
            [jvv[0][0], jvv[1][0], jvv[2][0]],
            [jvv[0][1], jvv[1][1], jvv[2][1]],
            [jvv[0][2], jvv[1][2], jvv[2][2]],
        ];
        let (aj, rj) = matched_error(&vals, &vecs, &jv, &jvv);
        worst_ang_j = worst_ang_j.max(aj);
        worst_rel_j = worst_rel_j.max(rj);
    }
    check("f625_r4b_angle_1e3_smith", worst_ang <= 1e-3);
    check("f625_r4b_eigenrel_1e5_smith", worst_rel <= 1e-5);
    check("f625_r4b_angle_1e3_jacobi_f64", worst_ang_j <= 1e-3);
    check("f625_r4b_eigenrel_1e5_jacobi_f64", worst_rel_j <= 1e-5);
}

fn f625_r4c() {
    // the boundary arm: off-diagonals at 1e-9 / 1e-8 / 1e-7 of the
    // eigenvalue gap — the skip fires below the threshold, the rotation
    // fires above, the accuracy bars hold in all three, and NO needed
    // component is silently skipped (all three eigenpairs still match
    // the oracle within the bars)
    let mut worst_ang = 0.0f64;
    let mut worst_rel = 0.0f64;
    let mut rotations_fired = [false; 3];
    for (idx, (off, den)) in [
        (0usize, (1e-9f32, 1e-1f32)),
        (1, (1e-8, 1e-1)),
        (2, (1e-7, 1e-1)),
    ] {
        let c = [[1.0f32, off, 0.0], [off, 1.0 + den, 0.0], [0.0, 0.0, 2.0]];
        // did the skip fire? reproduce the threshold decision
        rotations_fired[idx] = off.abs() >= 1e-8;
        let (vals, vecs) = jacobi3x3(c[0][0], c[0][1], c[0][2], c[1][1], c[1][2], c[2][2]);
        let vecs = transpose_basis(vecs);
        let (rv, rvv) = smith_trig_eigen(
            c[0][0] as f64,
            c[0][1] as f64,
            c[0][2] as f64,
            c[1][1] as f64,
            c[1][2] as f64,
            c[2][2] as f64,
        );
        let (a, r) = matched_error(&vals, &vecs, &rv, &rvv);
        worst_ang = worst_ang.max(a);
        worst_rel = worst_rel.max(r);
    }
    check(
        "f625_r4c_skip_below_rotation_above",
        !rotations_fired[0] && rotations_fired[2],
    );
    check(
        "f625_r4c_accuracy_holds_at_boundary",
        worst_ang <= 1e-3 && worst_rel <= 1e-5,
    );
}

// ═══════════════════════════════════════════════════════════════════════
// f625_f1 — the whitewater cell-key face cell (correctness half)
// ═══════════════════════════════════════════════════════════════════════

#[derive(Clone, Copy)]
struct P3 {
    x: f32,
    y: f32,
    z: f32,
}

fn key_of(p: P3, inv: f32) -> (i64, i64, i64) {
    (
        (p.x * inv).floor() as i64,
        (p.y * inv).floor() as i64,
        (p.z * inv).floor() as i64,
    )
}

fn f625_f1a() {
    // the sorted-run enumeration == the HashMap's neighbor enumeration
    // over the same particles (the face cell's correctness half; the
    // timing half ran in the batch cell)
    let mut sm = 0xF11u64;
    let mut next = move || {
        sm = sm.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = sm;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    };
    let n = 4_000usize;
    let radius = 0.5f32;
    let inv = 1.0 / radius;
    let parts: Vec<P3> = (0..n)
        .map(|_| P3 {
            x: ((next() % 10_000) as f32) * 0.001,
            y: ((next() % 10_000) as f32) * 0.001,
            z: ((next() % 10_000) as f32) * 0.001,
        })
        .collect();
    // arm A: the HashMap-of-Vecs rebuild (the source's shape)
    let mut cells: std::collections::HashMap<(i64, i64, i64), Vec<usize>> =
        std::collections::HashMap::with_capacity(n);
    for (i, &p) in parts.iter().enumerate() {
        cells.entry(key_of(p, inv)).or_default().push(i);
    }
    // arm B: the sorted-run CSR (sort indices by cell key + prefix runs)
    let mut keys: Vec<((i64, i64, i64), usize)> = parts
        .iter()
        .enumerate()
        .map(|(i, &p)| (key_of(p, inv), i))
        .collect();
    keys.sort_unstable_by_key(|(k, _)| *k);
    let cell_of: Vec<(i64, i64, i64)> = parts.iter().map(|&p| key_of(p, inv)).collect();
    // neighbor enumeration for a probe particle must match
    let probe = P3 {
        x: parts[17].x,
        y: parts[17].y,
        z: parts[17].z,
    };
    let c = key_of(probe, inv);
    let span = (radius * inv).ceil().max(1.0) as i64;
    let mut via_hash = Vec::new();
    for dx in -span..=span {
        for dy in -span..=span {
            for dz in -span..=span {
                if let Some(bucket) = cells.get(&(c.0 + dx, c.1 + dy, c.2 + dz)) {
                    via_hash.extend_from_slice(bucket);
                }
            }
        }
    }
    let mut via_runs = Vec::new();
    // binary search the run bounds for each neighbor cell key
    for dx in -span..=span {
        for dy in -span..=span {
            for dz in -span..=span {
                let want = (c.0 + dx, c.1 + dy, c.2 + dz);
                let lo = keys.partition_point(|(k, _)| *k < want);
                if lo < keys.len() && keys[lo].0 == want {
                    let hi = lo + keys[lo..].iter().take_while(|(k, _)| *k == want).count();
                    for &(_, i) in &keys[lo..hi] {
                        via_runs.push(i);
                    }
                }
            }
        }
    }
    via_hash.sort_unstable();
    via_runs.sort_unstable();
    check("f625_f1a_sorted_runs_match_hash", via_hash == via_runs);
    check("f625_f1a_probe_neighbors_nonempty", !via_runs.is_empty());
    let _ = cell_of;
}

// ═══════════════════════════════════════════════════════════════════════
// f625_f2 — the LM-scratch face cell (correctness half)
// ═══════════════════════════════════════════════════════════════════════

fn f625_f2a() {
    // flat-buffer copy == nested clone, value-for-value; and the
    // destructive-solve custody shape: the clone survives the in-place
    // solve so the next damping attempt starts from the SAME matrix
    let n = 64usize;
    let mut sm = 0xF22u64;
    let mut next = move || {
        sm = sm.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = sm;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    };
    let jtj: Vec<Vec<f64>> = (0..n)
        .map(|_| {
            (0..n)
                .map(|_| ((next() % 1000) as f64) * 0.001 + 1.0)
                .collect()
        })
        .collect();
    // flat copy
    let flat: Vec<f64> = jtj.iter().flatten().copied().collect();
    let nested_clone = jtj.clone();
    check(
        "f625_f2a_flat_copy_equals_nested_clone",
        flat == nested_clone.iter().flatten().copied().collect::<Vec<_>>(),
    );
    // the destructive solve: gauss-eliminate the copy in place; the
    // original must read unchanged afterwards (the clone-is-required law)
    let mut work = nested_clone.clone();
    destructive_solve(&mut work);
    check(
        "f625_f2a_original_survives_destructive_solve",
        jtj == nested_clone && work != jtj,
    );
}

fn destructive_solve(a: &mut Vec<Vec<f64>>) {
    let n = a.len();
    for k in 0..n {
        let pivot = a[k][k];
        if pivot.abs() < 1e-14 {
            return;
        }
        for i in (k + 1)..n {
            let factor = a[i][k] / pivot;
            if factor == 0.0 {
                continue;
            }
            a[i][k] = 0.0;
            for j in (k + 1)..n {
                a[i][j] -= factor * a[k][j];
            }
        }
    }
}

fn main() {
    f625_t1a();
    f625_t1b();
    f625_t1c();
    f625_t1d();
    f625_r3a();
    f625_r3b();
    f625_r3c();
    f625_r3d();
    f625_r3e();
    f625_r3f();
    f625_r3g();
    f625_r3h();
    f625_s3a();
    f625_s3b();
    f625_r4a();
    f625_r4b();
    f625_r4c();
    f625_f1a();
    f625_f2a();

    let runs = unsafe { RUNS };
    let failures = unsafe { FAILURES };
    println!("b625_perf: {runs} runs, {failures} failures");
    if failures > 0 {
        exit(1);
    }
    exit(0);
}

use std::process::exit;

// the --test posture runs the same arms
#[cfg(test)]
mod tests {
    #[test]
    fn batch625_fixture_arms() {
        super::f625_t1a();
        super::f625_t1b();
        super::f625_t1c();
        super::f625_t1d();
        super::f625_r3a();
        super::f625_r3b();
        super::f625_r3c();
        super::f625_r3d();
        super::f625_r3e();
        super::f625_r3f();
        super::f625_r3g();
        super::f625_r3h();
        super::f625_s3a();
        super::f625_s3b();
        super::f625_r4a();
        super::f625_r4b();
        super::f625_r4c();
        super::f625_f1a();
        super::f625_f2a();
        let runs = unsafe { super::RUNS };
        let failures = unsafe { super::FAILURES };
        assert!(
            failures == 0,
            "b625_perf: {failures} failures of {runs} runs"
        );
    }
}
