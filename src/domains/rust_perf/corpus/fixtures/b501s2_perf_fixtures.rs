//! Batch 501 slice 2 `rust_perf` fixture preflight — the webgpu-virtual-
//! mesh transcription (Plan 479 / Research 507). Source: github.com/
//! ericflo/webgpu-virtual-mesh @ `563e2b04` (Apache-2.0; LICENSE
//! verified in-tree; quotes byte-verified at the clone 2026-12-12,
//! HEAD == pin EXACT; ORIGINAL MODELS ONLY — the transcription law:
//! original reproductions of the DECISION, zero source pasted).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 -o /tmp/b501s2_perf b501s2_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms:
//! - `f501s2_r1a`  the header-cost model: 18 streams x 85 B of dynamic
//!   table ≈ 1.5 KB per page vs the 42 B codebook-index record — the
//!   ratio, the byte math over a 1000-page asset (the static posture
//!   saves > 1 MB), and the cold single-page crossover honest (the
//!   dynamic twin is smaller for a one-page asset).
//! - `f501s2_r1b`  the two-regime gate: pages sampled around the
//!   training distribution keep the static codebook's escape rate
//!   low; a drifting distribution (mass shifting to an
//!   under-allocated symbol) drives the escape rate up ~10x and the
//!   per-page escapes grow across the drift — the honest boundary.
//! - `f501s2_r2a`  the coalescing model: the Skilling 3D Hilbert
//!   transform self-checked over the 8^3 cube (roundtrip both
//!   directions, bijection, every consecutive pair of ranks
//!   grid-adjacent), then a free-camera diagonal walk's frustum fetch
//!   sets merge into few contiguous rank runs under the Hilbert order
//!   vs the raster order — the source's RTT-adaptive gap bridging
//!   (README:92 '4-24 KB') modeled at the page-index scale (a gap of
//!   <= 4 pages merges into one Range request, BOTH orders under the
//!   SAME model): bridged totals 102 vs 193 and per-frustum max 8 vs
//!   13, the per-frustum count inside the source's cited 11–17
//!   ballpark.
//! - `f501s2_r2b`  the self-contained slice: slots sized in O(1) from
//!   the pre-declared decoded length BEFORE decode and decode fills
//!   exactly it; mutating every OTHER page leaves page k's decode
//!   unchanged; the planted cross-page-state decoder (page k's length
//!   read from page k-1's record) is caught by the independence
//!   oracle.
//! - `f501s2_r3a`  the exact subset: the planner admits exactly what
//!   lands (the in-flight reserve + the peeled dead subtree + the
//!   3.5x active swaps — 0 drops); the planted over-admitting
//!   headroom guess (evictor's bar, no reserve) approves 6 where only
//!   4 land — counted drops.
//! - `f501s2_r3b`  the stricter-thresholds asymmetry: the evictor
//!   reclaims slot X (age 3/load 4 flight, age 2/load 3 cut) while
//!   the admitter refuses to count it — both postures, the strictness
//!   invariant exhaustively over age x loadAge x posture; the
//!   per-block-size failure memo keeps a failed 5-block alloc from
//!   poisoning a 4-block request (the one-global-flag plant caught).
//! - `f501s2_r3c`  the posture table: the 2x2 fromPrevCam x isCut
//!   stale-mark pair, the one-step looser cut admit pair, and the
//!   1-wave teleport peel vs the per-level flight peel (a 3-level
//!   dead subtree: 3 waves flight, 1 wave cut).
//! - `f501s2_r4a`  the ping-pong model: a demand signal dipping every
//!   3rd frame over a stationary 24-frame window refetches the unit
//!   8x un-pinned; with the epoch pin exactly one fetch; the
//!   remove-the-pin mutation (stamp kept, guard removed) is caught by
//!   the fetch counter.
//! - `f501s2_r4b`  the epoch advance: the pin releases the moment the
//!   camera genuinely moves (notify → epoch++ → the pinned unit
//!   fetchable again — the pin is not a tombstone); the 24-frame
//!   defer ladder precedes the stamp (stamped at exactly defer 24,
//!   never earlier).
//! - `f501s2_r5a`  the ring model: ONE map begin per frame for the
//!   whole world vs N per-asset maps; the triple-buffer rotation
//!   0/1/2; the offset slices verified (each asset's req/use at its
//!   offsets); a mapping begun BEFORE the clear is discarded by the
//!   epoch check; the keep-the-stale-map plant caught.
//! - `f501s2_r5b`  the header-gated skip: an asset reporting zero
//!   missing groups skips the dead req copy (its region stays zero,
//!   the copied-words counter carries only the non-skipped assets);
//!   the always-copy plant caught copying the stale garbage.

#![allow(dead_code)]

use std::process::exit;

// ── R1: the static-codebook codec model ─────────────────────────────
mod codec_r1 {
    pub const SYMS: usize = 16;
    pub const TABLE_BYTES_PER_STREAM: usize = 85;
    pub const STREAMS_PER_PAGE: usize = 18;
    pub const PAGE_RECORD_HEADER: usize = 42;
    pub const PAYLOAD_BYTES: usize = 900;
    pub const CODEBOOK_BLOB: usize = 6144; // K codebooks shipped once

    /// the dynamic twin: every page carries 18 serialized tables
    pub fn dynamic_page_header(streams: usize, table_bytes: usize) -> usize {
        streams * table_bytes
    }

    pub fn dynamic_asset_bytes(pages: usize, header: usize) -> usize {
        pages * (header + PAYLOAD_BYTES)
    }

    /// the static posture: ONE codebook blob + a 42 B record per page
    pub fn static_asset_bytes(pages: usize, blob: usize, header: usize) -> usize {
        blob + pages * (header + PAYLOAD_BYTES)
    }

    /// the EM-trained static codebook: per-symbol slot allocation from
    /// the training distribution with 1.25x headroom
    pub struct Codebook {
        pub slots: [u32; SYMS],
    }

    pub fn train_codebook(global_freq: &[u32; SYMS]) -> Codebook {
        let mut cb = Codebook { slots: [0; SYMS] };
        for s in 0..SYMS {
            cb.slots[s] = ((u64::from(global_freq[s]) * 5) / 4) as u32 + 1;
        }
        cb
    }

    /// a page whose local distribution exceeds its slot allocation
    /// pays an escape per over-demanded symbol (the static table's
    /// miss — the honest boundary the drift arm prices)
    pub fn escapes(cb: &Codebook, page_freq: &[u32; SYMS]) -> u32 {
        let mut e = 0u32;
        for s in 0..SYMS {
            if page_freq[s] > cb.slots[s] {
                e += page_freq[s] - cb.slots[s];
            }
        }
        e
    }

    pub struct Lcg(pub u64);

    impl Lcg {
        pub fn next(&mut self) -> u64 {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            self.0 >> 33
        }
        pub fn below(&mut self, n: u32) -> u32 {
            (self.next() % u64::from(n)) as u32
        }
    }
}

// ── R2: the Skilling 3D Hilbert transform + self-contained slice ────
mod hilbert_r2 {
    /// Skilling's transform — (x, y, z) -> distance along the 3D
    /// Hilbert curve (the galtay/hilbertcurve package's
    /// `distance_from_point`, n = 3: inverse-undo excess work, gray
    /// encode, MSB-first bit transpose). Self-checked exhaustively by
    /// `f501s2_r2a` before it prices anything.
    pub fn rank_of(p: u32, x: u32, y: u32, z: u32) -> u32 {
        let mut pt = [x, y, z];
        let m = 1u32 << (p - 1);
        // inverse undo excess work
        let mut q = m;
        while q > 1 {
            let pm = q - 1;
            for i in 0..3 {
                if pt[i] & q != 0 {
                    pt[0] ^= pm;
                } else {
                    let t = (pt[0] ^ pt[i]) & pm;
                    pt[0] ^= t;
                    pt[i] ^= t;
                }
            }
            q >>= 1;
        }
        // gray encode
        for i in 1..3 {
            pt[i] ^= pt[i - 1];
        }
        let mut t = 0u32;
        q = m;
        while q > 1 {
            if pt[2] & q != 0 {
                t ^= q - 1;
            }
            q >>= 1;
        }
        for v in pt.iter_mut() {
            *v ^= t;
        }
        // MSB-first bit transpose
        let mut h = 0u32;
        for i in 0..p {
            for j in 0..3 {
                let bit = (pt[j] >> (p - 1 - i)) & 1;
                h = (h << 1) | bit;
            }
        }
        h
    }

    /// the inverse: distance -> (x, y, z) (`point_from_distance`)
    pub fn point_of(p: u32, h: u32) -> [u32; 3] {
        let total = 3 * p;
        let mut x = [0u32; 3];
        for j in 0..3u32 {
            for i in 0..p {
                let bit = (h >> (total - 1 - (i * 3 + j))) & 1;
                x[j as usize] |= bit << (p - 1 - i);
            }
        }
        let z = 2u32 << (p - 1);
        // gray decode
        let t0 = x[2] >> 1;
        x[2] ^= x[1];
        x[1] ^= x[0];
        x[0] ^= t0;
        // undo excess work
        let mut q = 2u32;
        while q != z {
            let pm = q - 1;
            for i in (0..3).rev() {
                if x[i] & q != 0 {
                    x[0] ^= pm;
                } else {
                    let t = (x[0] ^ x[i]) & pm;
                    x[0] ^= t;
                    x[i] ^= t;
                }
            }
            q <<= 1;
        }
        x
    }

    /// the raster (row-major) control: rank = (x*side + y)*side + z
    pub fn raster_rank(side: u32, x: u32, y: u32, z: u32) -> u32 {
        (x * side + y) * side + z
    }

    /// the camera walk's fetch model, PER STEP: each camera step's
    /// Manhattan-radius ball is one frame's page set (one frustum); map
    /// to physical ranks, sort, dedup, and count MERGED contiguous
    /// runs — a gap of <= `bridge` pages merges into one Range request
    /// (the source's RTT-adaptive gap bridging, README:92 '4-24 KB',
    /// modeled at the page-index scale; both orders run under the
    /// SAME model). Returns (steps, total merged runs, max in any
    /// single frustum).
    pub fn walk_runs_per_step(
        order: impl Fn(u32, u32, u32) -> u32,
        side: u32,
        path: &[[u32; 3]],
        radius: u32,
        bridge: u32,
    ) -> (usize, usize, usize) {
        let r = radius as i32;
        let mut total_runs = 0usize;
        let mut max_runs = 0usize;
        for cam in path {
            let mut ranks: Vec<u32> = Vec::new();
            for dx in -r..=r {
                for dy in -r..=r {
                    for dz in -r..=r {
                        if dx.abs() + dy.abs() + dz.abs() > r {
                            continue;
                        }
                        let (x, y, z) = (
                            (cam[0] as i32 + dx) as u32,
                            (cam[1] as i32 + dy) as u32,
                            (cam[2] as i32 + dz) as u32,
                        );
                        if x < side && y < side && z < side {
                            ranks.push(order(x, y, z));
                        }
                    }
                }
            }
            ranks.sort_unstable();
            ranks.dedup();
            let mut runs = 0usize;
            let mut i = 0;
            while i < ranks.len() {
                // the bridged run: extend while the next rank is within
                // the bridge gap
                let mut j = i;
                while j + 1 < ranks.len() && ranks[j + 1] <= ranks[j] + bridge {
                    j += 1;
                }
                runs += 1;
                i = j + 1;
            }
            total_runs += runs;
            max_runs = max_runs.max(runs);
        }
        (path.len(), total_runs, max_runs)
    }

    /// the working set's band locality: the union of a sliding window
    /// of frusta, its rank SPAN vs its distinct count — measured for
    /// the record, NOT asserted: at the toy 8^3 scale the span axis is
    /// not robustly in the Hilbert's favor (the working set wraps a
    /// curve band boundary at wider windows), and the law the source
    /// claims is the REQUEST-COUNT coalescing, which the bridged-run
    /// arms carry
    #[allow(dead_code)]
    pub fn window_span(
        order: impl Fn(u32, u32, u32) -> u32,
        side: u32,
        path: &[[u32; 3]],
        radius: u32,
        window: usize,
    ) -> (u32, usize) {
        let r = radius as i32;
        let mut ranks: Vec<u32> = Vec::new();
        for cam in &path[path.len() - window..] {
            for dx in -r..=r {
                for dy in -r..=r {
                    for dz in -r..=r {
                        if dx.abs() + dy.abs() + dz.abs() > r {
                            continue;
                        }
                        let (x, y, z) = (
                            (cam[0] as i32 + dx) as u32,
                            (cam[1] as i32 + dy) as u32,
                            (cam[2] as i32 + dz) as u32,
                        );
                        if x < side && y < side && z < side {
                            ranks.push(order(x, y, z));
                        }
                    }
                }
            }
        }
        ranks.sort_unstable();
        ranks.dedup();
        let span = ranks[ranks.len() - 1] - ranks[0];
        (span, ranks.len())
    }
}

// ── R2b: the self-contained page-slice model ────────────────────────
mod slice_r2 {
    pub const CB_SEED: u8 = 0xa5;

    pub struct Pages {
        pub bytes: Vec<u8>,
        pub off: Vec<usize>,
        pub len: Vec<usize>,
        pub decoded_len: Vec<usize>,
    }

    impl Pages {
        pub fn build(n: usize) -> Self {
            let mut bytes = Vec::new();
            let mut off = Vec::with_capacity(n);
            let mut len = Vec::with_capacity(n);
            let mut dl = Vec::with_capacity(n);
            for k in 0..n {
                let payload_len = 20 + k;
                off.push(bytes.len());
                // the record: [len0][payload...] — len0 distinct per page
                bytes.push((11 + k) as u8);
                for i in 0..payload_len {
                    bytes.push(((k * 7 + i * 13) & 0xff) as u8);
                }
                len.push(1 + payload_len);
                dl.push(24 + k); // decodedByteSize pre-declared
            }
            Self {
                bytes,
                off,
                len,
                decoded_len: dl,
            }
        }

        pub fn record(&self, k: usize) -> &[u8] {
            &self.bytes[self.off[k]..self.off[k] + self.len[k]]
        }
    }

    /// the honest self-contained decode: ONLY this page's bytes + the
    /// shared codebook fold
    pub fn decode_isolated(rec: &[u8], decoded_len: usize, cb: u8) -> Vec<u8> {
        let l0 = usize::from(rec[0]); // the page's OWN stream length
        let payload = &rec[1..];
        let mut out = Vec::with_capacity(decoded_len);
        for i in 0..decoded_len {
            out.push(payload[(i + l0) % payload.len()] ^ cb);
        }
        out
    }

    /// THE PLANT: a decoder carrying stream state across records —
    /// page k's first length read from page k-1's record
    pub fn decode_planted_cross_page(p: &Pages, k: usize, cb: u8) -> Vec<u8> {
        let prev_len0 = usize::from(p.record(k - 1)[0]);
        let rec = p.record(k);
        let payload = &rec[1..];
        let dl = p.decoded_len[k];
        let mut out = Vec::with_capacity(dl);
        for i in 0..dl {
            out.push(payload[(i + prev_len0) % payload.len()] ^ cb);
        }
        out
    }
}

// ── R3: the exact-capacity admission planner model ──────────────────
mod planner_r3 {
    pub struct Slot {
        pub prio: u32,
        pub age: u32,
        pub load_age: u32,
        pub dead_subtree: bool,
    }

    pub struct Pool {
        pub slots: Vec<Slot>,
        pub free: usize,
        pub in_flight: usize,
        pub margin: usize,
        pub is_cut: bool,
    }

    /// Eviction thresholds: cut (2, 3), flight (3, 4) — the shared-pool
    /// evict pair.
    pub fn evict_thresholds(is_cut: bool) -> (u32, u32) {
        if is_cut { (2, 3) } else { (3, 4) }
    }

    /// Admission thresholds: one step STRICTER — cut (3, 4), flight
    /// (4, 5).
    pub fn admit_thresholds(is_cut: bool) -> (u32, u32) {
        if is_cut { (3, 4) } else { (4, 5) }
    }

    /// The posture-conditional stale-mark pair (fromPrevCam x isCut).
    pub fn stale_mark(from_prev_cam: bool, is_cut: bool) -> (u32, u32) {
        match (from_prev_cam, is_cut) {
            (true, true) => (1, 1),
            (true, false) | (false, true) => (2, 3),
            (false, false) => (3, 4),
        }
    }

    impl Pool {
        fn evictable_at(&self, s: &Slot, thr: (u32, u32)) -> bool {
            s.age >= thr.0 && s.load_age >= thr.1
        }

        /// The EXACT subset of candidate ids that verifiably land:
        /// free slots + the peeled dead subtree + active swaps over
        /// the 3.5x bar − the in-flight reserve.
        pub fn plan_exact(&self, cands: &[(usize, u32)]) -> Vec<usize> {
            let mut free_budget = self.free;
            let rem = self.in_flight + self.margin; // in-flight capacity reserved
            let used = free_budget.min(rem);
            free_budget -= used;

            let thr = admit_thresholds(self.is_cut);
            let mut stale: Vec<usize> = self
                .slots
                .iter()
                .enumerate()
                .filter(|(_, s)| s.dead_subtree && self.evictable_at(s, thr))
                .map(|(i, _)| i)
                .collect();
            let mut active: Vec<u32> = self
                .slots
                .iter()
                .enumerate()
                .filter(|(_, s)| !s.dead_subtree && self.evictable_at(s, thr))
                .map(|(_, s)| s.prio)
                .collect();
            active.sort_unstable(); // cheapest victims first
            let mut ac = 0usize;

            let mut out = Vec::new();
            for (id, prio) in cands {
                if free_budget > 0 {
                    free_budget -= 1;
                    out.push(*id);
                    continue;
                }
                if !stale.is_empty() {
                    stale.pop();
                    out.push(*id);
                    continue;
                }
                if ac < active.len() && *prio * 10 > active[ac] * 35 {
                    ac += 1;
                    out.push(*id);
                    continue;
                }
                break;
            }
            out
        }

        /// THE PLANT (the over-admit twin): the loose headroom guess —
        /// free + every slot evictable by the EVICTOR's bar, in-flight
        /// never reserved, the 3.5x bar ignored.
        pub fn plan_optimistic(&self, cand_count: usize) -> usize {
            let thr = evict_thresholds(self.is_cut);
            let guess = self
                .slots
                .iter()
                .filter(|s| self.evictable_at(s, thr))
                .count();
            let headroom = self.free + guess;
            cand_count.min(headroom)
        }
    }

    /// The per-block-size failure memo: a failed 5-block alloc NEVER
    /// falsely rejects a 4-block page (memo keyed by BLOCK SIZE, the
    /// max failed priority at that size).
    pub struct Gate {
        pub failed_prio_by_blocks: std::collections::HashMap<usize, u32>,
    }

    impl Gate {
        pub fn try_alloc(&mut self, blocks: usize, prio: u32) -> bool {
            match self.failed_prio_by_blocks.get(&blocks) {
                Some(&fp) => prio > fp,
                None => true,
            }
        }
        pub fn note_failure(&mut self, blocks: usize, prio: u32) {
            let cur = self
                .failed_prio_by_blocks
                .get(&blocks)
                .copied()
                .unwrap_or(0);
            if prio > cur {
                self.failed_prio_by_blocks.insert(blocks, prio);
            }
        }
    }

    /// THE PLANT: one global failure flag poisoning every block size.
    pub struct GatePlanted {
        pub failed: bool,
    }

    impl GatePlanted {
        pub fn try_alloc(&mut self, _blocks: usize, _prio: u32) -> bool {
            !self.failed
        }
        pub fn note_failure(&mut self) {
            self.failed = true;
        }
    }

    /// the peel model: the flight posture peels 1 LOD/RTT level per
    /// wave; a camera cut/teleport admits the full evictable subtree
    /// in ONE wave
    pub fn peel_waves(subtree_depth: usize, is_cut: bool) -> usize {
        if is_cut { 1 } else { subtree_depth }
    }
}

// ── R4: the camera-epoch anti-ping-pong model ───────────────────────
mod epoch_r4 {
    pub const DEFER_LADDER: u32 = 24;

    pub struct Cache {
        pub camera_epoch: u32,
        pub evicted_at_epoch: Vec<u32>,
        pub resident: Vec<bool>,
        pub fetches: u32,
        pub defers: Vec<u32>,
        pub stamp_on_evict: bool,
        pub guard_refetch: bool,
    }

    impl Cache {
        pub fn new(pages: usize, stamp_on_evict: bool, guard_refetch: bool) -> Self {
            Self {
                camera_epoch: 1,
                evicted_at_epoch: vec![0; pages],
                resident: vec![false; pages],
                fetches: 0,
                defers: vec![0; pages],
                stamp_on_evict,
                guard_refetch,
            }
        }

        /// the genuine camera/LOD change: the epoch bumps, the pins
        /// release
        pub fn notify_camera_or_lod_changed(&mut self) {
            self.camera_epoch += 1;
        }

        pub fn tick(&mut self, pid: usize, demand_below_bar: bool, still_demanded: bool) {
            if demand_below_bar {
                if self.resident[pid] {
                    self.resident[pid] = false;
                    if self.stamp_on_evict {
                        self.evicted_at_epoch[pid] = self.camera_epoch;
                    }
                } else if still_demanded {
                    // the defer ladder precedes the stamp
                    let d = self.defers[pid];
                    if d < DEFER_LADDER {
                        self.defers[pid] = d + 1;
                    } else if self.stamp_on_evict {
                        self.evicted_at_epoch[pid] = self.camera_epoch;
                    }
                }
            } else if !self.resident[pid] {
                // the stationary anti-ping-pong guard: never re-fetch
                // a unit evicted during this camera epoch
                let pinned = self.guard_refetch && self.evicted_at_epoch[pid] == self.camera_epoch;
                if !pinned {
                    self.resident[pid] = true;
                    self.fetches += 1;
                }
            }
        }
    }
}

// ── R5: the coalesced readback feedback ring model ──────────────────
mod ring_r5 {
    pub const SLOT_COUNT: usize = 3;
    pub const STATS_WORDS: usize = 8; // 32 B stats header

    #[derive(Clone)]
    pub struct SliceLayout {
        pub stats_off: usize,
        pub req_off: usize,
        pub req_len: usize,
        pub use_off: usize,
        pub use_len: usize,
    }

    /// each asset's fields laid CONSECUTIVELY inside one slot buffer
    /// (stats 8 words | req | last-used), the whole world one buffer
    /// per slot — all offsets in WORDS (the buffer is u32 words; the
    /// stats header's 32 BYTES = 8 words)
    pub fn layouts_for(groups: &[usize], pages: usize) -> Vec<SliceLayout> {
        let mut out = Vec::new();
        let mut off = 0usize;
        for &g in groups {
            let req_len = g; // words: totalGroups * 4 bytes
            let use_len = pages; // words: totalPages * 4 bytes
            out.push(SliceLayout {
                stats_off: off,
                req_off: off + STATS_WORDS,
                req_len,
                use_off: off + STATS_WORDS + req_len,
                use_len,
            });
            off += STATS_WORDS + req_len + use_len;
        }
        out
    }

    pub enum SlotState {
        Idle,
        Mapping,
    }

    pub struct Slot {
        pub buf: Vec<u32>,
        pub state: SlotState,
        pub my_epoch: u64,
    }

    pub struct Ring {
        pub slots: Vec<Slot>,
        pub epoch: u64,
        pub layouts: Vec<SliceLayout>,
        /// ONE map begin per frame for the WHOLE world — the counter
        /// the IPC-count arms read
        pub maps_begun: u32,
        /// words the req copy moved — 0 for header-gated skips
        pub copied_req_words: u32,
        pub planted_keep_stale: bool,
        pub planted_always_copy: bool,
    }

    impl Ring {
        pub fn new(layouts: Vec<SliceLayout>, keep_stale: bool, always_copy: bool) -> Self {
            let total: usize = layouts.iter().map(|l| l.use_off + l.use_len).sum();
            Self {
                slots: (0..SLOT_COUNT)
                    .map(|_| Slot {
                        buf: vec![0; total],
                        state: SlotState::Idle,
                        my_epoch: 0,
                    })
                    .collect(),
                epoch: 0,
                layouts,
                maps_begun: 0,
                copied_req_words: 0,
                planted_keep_stale: keep_stale,
                planted_always_copy: always_copy,
            }
        }

        /// ONE encoder pass + ONE map begin for the whole world;
        /// returns the slot index. The req copy is header-gated per
        /// asset.
        pub fn encode_and_begin(
            &mut self,
            assets: &[(&[u32], &[u32], u32, &[u32])], // (stats, req, requested_pages, last_used)
        ) -> usize {
            let idx = self
                .slots
                .iter()
                .position(|s| matches!(s.state, SlotState::Idle))
                .expect("an idle slot");
            let my_epoch = self.epoch;
            self.maps_begun += 1; // ONE roundtrip for ALL assets
            let n = self.layouts.len().min(assets.len());
            for i in 0..n {
                let (stats, req, requested_pages, last_used) = assets[i];
                let (so, ro, rl, uo, ul) = {
                    let l = &self.layouts[i];
                    (l.stats_off, l.req_off, l.req_len, l.use_off, l.use_len)
                };
                let keep = self.planted_always_copy;
                let slot = &mut self.slots[idx];
                slot.buf[so..so + STATS_WORDS].copy_from_slice(&stats[..STATS_WORDS]);
                // header-gated skip: zero missing groups skips the dead copy
                if keep || requested_pages > 0 {
                    slot.buf[ro..ro + rl].copy_from_slice(&req[..rl]);
                    self.copied_req_words += rl as u32;
                }
                slot.buf[uo..uo + ul].copy_from_slice(&last_used[..ul]);
            }
            let slot = &mut self.slots[idx];
            slot.my_epoch = my_epoch;
            slot.state = SlotState::Mapping;
            idx
        }

        pub fn clear_latest(&mut self) {
            self.epoch += 1; // any mapping in flight is now stale
        }

        /// the map completion: a slot begun before the clear is unmap
        /// + discard — false means the stale mapping was discarded
        pub fn complete(&mut self, idx: usize) -> bool {
            let my_epoch = self.slots[idx].my_epoch;
            let stale = my_epoch != self.epoch;
            self.slots[idx].state = SlotState::Idle; // unmap either way
            if stale && !self.planted_keep_stale {
                return false; // discarded, never applied
            }
            true
        }
    }

    /// THE PER-ASSET TWIN: one mapAsync/unmap roundtrip PER ASSET per
    /// frame — N IPC hops where one would do.
    pub struct PerAssetReadback {
        pub maps_begun: u32,
    }

    impl PerAssetReadback {
        pub fn frame(&mut self, assets: usize) {
            self.maps_begun += assets as u32;
        }
    }
}

// ── arm harness ─────────────────────────────────────────────────────
static mut RUNS: usize = 0;
static mut FAILURES: usize = 0;

fn report(name: &str, ok: bool, why: &str) {
    unsafe { RUNS += 1 };
    if ok {
        println!("PASS {name}");
    } else {
        println!("FAIL {name}: {why}");
        unsafe { FAILURES += 1 };
    }
}

// ── arm 1a: the header-cost model ───────────────────────────────────
mod r1 {
    use super::codec_r1;
    use super::report;
    use std::hint::black_box;

    pub fn f501s2_r1a() {
        let streams = black_box(codec_r1::STREAMS_PER_PAGE);
        let table_b = black_box(codec_r1::TABLE_BYTES_PER_STREAM);
        let pages = black_box(1000usize);
        let blob = black_box(codec_r1::CODEBOOK_BLOB);

        let dyn_header = codec_r1::dynamic_page_header(streams, table_b); // 1530
        let static_header = codec_r1::PAGE_RECORD_HEADER; // 42
        let ratio = dyn_header / static_header; // 36x
        let dyn_total = codec_r1::dynamic_asset_bytes(pages, dyn_header);
        let stat_total = codec_r1::static_asset_bytes(pages, blob, static_header);
        let savings = dyn_total - stat_total;
        // the cold single-page boundary: the one-page asset pays the
        // whole codebook blob — the dynamic twin is smaller there
        let one_page_dyn = codec_r1::dynamic_asset_bytes(1, dyn_header);
        let one_page_stat = codec_r1::static_asset_bytes(1, blob, static_header);

        let ok = dyn_header == 1530
            && static_header == 42
            && ratio >= 30
            && savings > 1_000_000
            && one_page_dyn < one_page_stat;
        report(
            "f501s2_r1a the table header collapses 1530 B -> 42 B per page",
            ok,
            "the byte math diverged from the source's ~1.5 KB/packet -> 42 B/page",
        );
    }

    // ── arm 1b: the two-regime gate ─────────────────────────────────
    pub fn f501s2_r1b() {
        let seed = black_box(0x5012u64);
        let mut lcg = codec_r1::Lcg(seed);

        // the training distribution (the stationary mean the codebook
        // is EM-trained on ONCE)
        let base: [u32; codec_r1::SYMS] = [60, 20, 20, 15, 10, 5, 3, 2, 1, 1, 1, 1, 1, 1, 1, 1];
        let cb = codec_r1::train_codebook(&base);

        // the STABLE workload: pages sampled around the training
        // distribution — the static table's escapes stay rare
        let mut stable_escapes = 0u64;
        let mut stable_syms = 0u64;
        for _ in 0..200usize {
            let mut page = base;
            let a = lcg.below(codec_r1::SYMS as u32) as usize;
            let b = lcg.below(codec_r1::SYMS as u32) as usize;
            page[a] += lcg.below(4);
            page[b] += lcg.below(4);
            stable_escapes += u64::from(codec_r1::escapes(&cb, &page));
            stable_syms += page.iter().map(|&f| u64::from(f)).sum::<u64>();
        }
        let stable_rate = stable_escapes as f64 / stable_syms as f64;

        // the DRIFTING workload: mass shifts from symbol 0 to symbol 5
        // over 120 pages — the static table under-allocates symbol 5
        // and the escape cost grows with the drift
        let mut drift_escapes: Vec<u32> = Vec::new();
        let mut drift_syms = 0u64;
        for t in 0..120u32 {
            let w = f64::from(t) / 119.0;
            let mut page = base;
            page[0] = ((1.0 - w) * 60.0) as u32;
            page[5] = 5 + (w * 60.0) as u32;
            drift_escapes.push(codec_r1::escapes(&cb, &page));
            drift_syms += page.iter().map(|&f| u64::from(f)).sum::<u64>();
        }
        let drift_rate =
            drift_escapes.iter().map(|&e| u64::from(e)).sum::<u64>() as f64 / drift_syms as f64;
        let early = f64::from(drift_escapes[10]);
        let late = f64::from(drift_escapes[119]);

        // the honest boundary: stable stays low, drift rises ~10x, and
        // the per-page escapes grow across the drift
        let ok = stable_rate < 0.03
            && drift_rate > stable_rate * 5.0
            && late > early * 8.0
            && drift_escapes[119] > drift_escapes[0];
        report(
            "f501s2_r1b stable keeps the static table's escape rate low; drift breaks it",
            ok,
            "the two-regime boundary did not hold (stable rate or drift rise off-model)",
        );
    }
}

// ── arm 2a: the coalescing model ────────────────────────────────────
mod r2 {
    use super::hilbert_r2;
    use super::report;
    use std::hint::black_box;

    pub fn f501s2_r2a() {
        let side = black_box(8u32);
        let p = black_box(3u32);
        let n_cells = 1usize << (3 * p as usize); // 512

        // the curve's own soundness, self-checked before it prices
        // anything: roundtrip both directions, bijection, and every
        // consecutive pair of ranks lands on grid-adjacent cells
        let mut seen = vec![false; n_cells];
        let mut roundtrip_ok = true;
        let mut in_bounds = true;
        let mut adjacent = true;
        let mut prev: Option<[u32; 3]> = None;
        for r in 0..n_cells as u32 {
            let pt = hilbert_r2::point_of(p, r);
            let back = hilbert_r2::rank_of(p, pt[0], pt[1], pt[2]);
            if back != r {
                roundtrip_ok = false;
            }
            if pt[0] < side && pt[1] < side && pt[2] < side {
                seen[r as usize] = true;
            } else {
                in_bounds = false;
            }
            if let Some(q) = prev {
                let md = (pt[0] as i32 - q[0] as i32).abs()
                    + (pt[1] as i32 - q[1] as i32).abs()
                    + (pt[2] as i32 - q[2] as i32).abs();
                if md != 1 {
                    adjacent = false;
                }
            }
            prev = Some(pt);
        }
        let bijection = seen.iter().all(|&s| s);

        // the camera walk: a smooth diagonal path through the volume
        // (a free camera, not an axis-aligned sweep — the raster order
        // is ALIGNED with axis sweeps and would win there)
        let mut path: Vec<[u32; 3]> = Vec::new();
        for t in 0..16u32 {
            let tt = f64::from(t) / 15.0;
            path.push([
                (1.0 + 6.0 * tt) as u32,
                (1.0 + 5.5 * (tt * std::f64::consts::PI).sin().abs()) as u32,
                (6.0 - 4.5 * tt) as u32,
            ]);
        }
        let radius = black_box(2u32);
        // the source's RTT-adaptive gap bridging (README:92 '4-24 KB')
        // at the page-index scale; BOTH orders run under the SAME model
        let bridge = black_box(4u32);

        // the coalescing law, PER FRUSTUM and over a sliding 3-step
        // window (the active working set): the frustum's page set
        // merges into few contiguous rank runs under the Hilbert order
        // and scatters under the raster order — the source's cited
        // 11-17 contiguous Range requests is the per-frustum ballpark
        let (steps, h_total, h_max) = hilbert_r2::walk_runs_per_step(
            |x, y, z| hilbert_r2::rank_of(p, x, y, z),
            side,
            &path,
            radius,
            bridge,
        );
        let (_, r_total, r_max) = hilbert_r2::walk_runs_per_step(
            |x, y, z| hilbert_r2::raster_rank(side, x, y, z),
            side,
            &path,
            radius,
            bridge,
        );

        let ok = roundtrip_ok
            && in_bounds
            && bijection
            && adjacent
            && steps == 16
            && h_total < r_total
            && r_total >= h_total * 3 / 2
            && h_max < r_max
            && h_max <= 17;
        report(
            "f501s2_r2a the camera frustum coalesces under the Hilbert order",
            ok,
            &format!(
                "roundtrip={roundtrip_ok} bounds={in_bounds} bijective={bijection} adjacent={adjacent} steps={steps} bridged_total(h={h_total},r={r_total}) bridged_max(h={h_max},r={r_max})"
            ),
        );
    }

    // ── arm 2b: the self-contained slice ────────────────────────────
    pub fn f501s2_r2b() {
        let n = black_box(6usize);
        let cb = black_box(super::slice_r2::CB_SEED);
        let p = super::slice_r2::Pages::build(n);

        // O(1) slot sizing: the slot is sized from the pre-declared
        // decoded length BEFORE decode, and decode fills exactly it
        let mut sized_ok = true;
        for k in 0..n {
            let slot = vec![0u8; p.decoded_len[k]]; // sized BEFORE decode
            let out = super::slice_r2::decode_isolated(p.record(k), p.decoded_len[k], cb);
            sized_ok &= out.len() == slot.len();
        }

        // self-containment: mutating every OTHER page's record leaves
        // page k's decode unchanged
        let mut independence = true;
        for k in 0..n {
            let honest = super::slice_r2::decode_isolated(p.record(k), p.decoded_len[k], cb);
            let mut q = super::slice_r2::Pages::build(n);
            for other in 0..n {
                if other != k {
                    q.bytes[q.off[other]] ^= 0x7; // mutate the OTHER page's header
                }
            }
            independence &=
                super::slice_r2::decode_isolated(q.record(k), q.decoded_len[k], cb) == honest;
        }

        // THE PLANT (cross-page state): page k's length read from page
        // k-1's record — the independence oracle catches it
        let mut caught = false;
        for k in 1..n {
            let before = super::slice_r2::decode_planted_cross_page(&p, k, cb);
            let mut q = super::slice_r2::Pages::build(n);
            q.bytes[q.off[k - 1]] ^= 0x7;
            let after = super::slice_r2::decode_planted_cross_page(&q, k, cb);
            caught |= before != after;
        }

        let ok = sized_ok && independence && caught;
        report(
            "f501s2_r2b the slice decodes from its own bytes alone; the cross-page plant caught",
            ok,
            "the slot sizing, the independence, or the plant detection failed",
        );
    }
}

// ── arm 3a: the exact subset ────────────────────────────────────────
mod r3 {
    use super::planner_r3;
    use super::report;
    use std::hint::black_box;

    pub fn f501s2_r3a() {
        let free = black_box(2usize);
        let in_flight = black_box(1usize);
        let margin = black_box(1usize);
        let is_cut = black_box(false);
        let slots = vec![
            planner_r3::Slot {
                prio: 4,
                age: 10,
                load_age: 12,
                dead_subtree: false,
            },
            planner_r3::Slot {
                prio: 2,
                age: 10,
                load_age: 12,
                dead_subtree: false,
            },
            planner_r3::Slot {
                prio: 0,
                age: 10,
                load_age: 10,
                dead_subtree: true,
            },
            planner_r3::Slot {
                prio: 0,
                age: 10,
                load_age: 10,
                dead_subtree: true,
            },
            planner_r3::Slot {
                prio: 200,
                age: 1,
                load_age: 1,
                dead_subtree: false,
            },
            planner_r3::Slot {
                prio: 180,
                age: 2,
                load_age: 2,
                dead_subtree: false,
            },
        ];
        let pool = planner_r3::Pool {
            slots,
            free,
            in_flight,
            margin,
            is_cut,
        };
        let cands: Vec<(usize, u32)> = (0..10usize).map(|i| (i, 100 - i as u32 * 10)).collect();

        // the honest planner: the 2 free slots are reserved for the
        // in-flight wave; c0/c1 take the 2 peeled dead-subtree slots;
        // c2 (80) and c3 (70) clear the 3.5x bar over the 2 cheap
        // active victims (2, 4); c4 (60) has nowhere verified to land
        // — the plan stops there. 4 admits, 0 drops.
        let honest = pool.plan_exact(&cands);
        let expected = vec![0usize, 1, 2, 3];
        let landable = 4usize; // 2 stale slots + 2 active swaps
        let honest_drops = honest.len().saturating_sub(landable);

        // THE PLANT (the over-admit twin): the loose headroom guess
        // (the evictor's bar, no in-flight reserve) approves 6 where
        // only 4 land — counted drops.
        let planted_len = pool.plan_optimistic(cands.len());
        let planted_drops = planted_len.saturating_sub(landable);

        let ok = honest == expected && honest_drops == 0 && planted_len == 6 && planted_drops == 2;
        report(
            "f501s2_r3a the planner admits exactly what lands; the over-admit plant drops",
            ok,
            "the exact subset, the zero-drop guarantee, or the plant detection failed",
        );
    }

    // ── arm 3b: the stricter-thresholds asymmetry + the memo ────────
    pub fn f501s2_r3b() {
        // the asymmetry: the SAME page state — the evictor reclaims,
        // the admitter refuses to count (one step stricter, both
        // postures)
        let flight_page = (3u32, 4u32); // (age, load_age)
        let (ea_f, el_f) = planner_r3::evict_thresholds(false);
        let (aa_f, al_f) = planner_r3::admit_thresholds(false);
        let evictor_reclaims = flight_page.0 >= ea_f && flight_page.1 >= el_f;
        let admitter_counts = flight_page.0 >= aa_f && flight_page.1 >= al_f;

        let cut_page = (2u32, 3u32);
        let (ea_c, el_c) = planner_r3::evict_thresholds(true);
        let (aa_c, al_c) = planner_r3::admit_thresholds(true);
        let evictor_reclaims_cut = cut_page.0 >= ea_c && cut_page.1 >= el_c;
        let admitter_counts_cut = cut_page.0 >= aa_c && cut_page.1 >= al_c;

        // the strictness invariant holds EXHAUSTIVELY: anything the
        // ADMITTER would count, the evictor would also reclaim
        let mut invariant = true;
        for age in 0..7u32 {
            for load in 0..7u32 {
                for &cut in &[false, true] {
                    let (eva, evl) = planner_r3::evict_thresholds(cut);
                    let (ada, adl) = planner_r3::admit_thresholds(cut);
                    let by_admit = age >= ada && load >= adl;
                    let by_evict = age >= eva && load >= evl;
                    if by_admit && !by_evict {
                        invariant = false;
                    }
                }
            }
        }

        // the per-block-size failure memo: a failed 5-block alloc
        // NEVER falsely rejects a 4-block page
        let mut gate = planner_r3::Gate {
            failed_prio_by_blocks: std::collections::HashMap::new(),
        };
        gate.try_alloc(5, 50); // the 5-block alloc at prio 50
        gate.note_failure(5, 50);
        let smaller_allowed = gate.try_alloc(4, 50); // NOT poisoned
        let same_size_refused = !gate.try_alloc(5, 30); // memoized for its size
        let higher_allowed = gate.try_alloc(5, 60); // above the failed bar

        // THE PLANT (one global flag): poisons the 4-block request too
        let mut pgate = planner_r3::GatePlanted { failed: false };
        pgate.try_alloc(5, 50);
        pgate.note_failure();
        let planted_poisons = !pgate.try_alloc(4, 50);

        let ok = evictor_reclaims
            && !admitter_counts
            && evictor_reclaims_cut
            && !admitter_counts_cut
            && invariant
            && smaller_allowed
            && same_size_refused
            && higher_allowed
            && planted_poisons;
        report(
            "f501s2_r3b admission stricter than eviction; the failure memo is per-block-size",
            ok,
            "the asymmetry, the exhaustive invariant, or the memo behavior failed",
        );
    }

    // ── arm 3c: the posture table ───────────────────────────────────
    pub fn f501s2_r3c() {
        // the posture-conditional threshold table (fromPrevCam x isCut)
        let table_ok = planner_r3::stale_mark(false, false) == (3, 4)
            && planner_r3::stale_mark(false, true) == (2, 3)
            && planner_r3::stale_mark(true, false) == (2, 3)
            && planner_r3::stale_mark(true, true) == (1, 1);

        // the admit pair shifts one step looser at the cut posture
        let pairs_ok = planner_r3::admit_thresholds(true) == (3, 4)
            && planner_r3::admit_thresholds(false) == (4, 5)
            && planner_r3::evict_thresholds(true) == (2, 3)
            && planner_r3::evict_thresholds(false) == (3, 4);

        // the 1-wave peel: teleports admit the full evictable subtree
        // in one wave; the flight posture peels 1 LOD/RTT level per wave
        let depth = black_box(3usize);
        let flight_waves = planner_r3::peel_waves(depth, false);
        let cut_waves = planner_r3::peel_waves(depth, true);
        let peel_ok = flight_waves == 3 && cut_waves == 1;

        let ok = table_ok && pairs_ok && peel_ok;
        report(
            "f501s2_r3c the 2x2 posture table and the 1-wave teleport peel",
            ok,
            "the posture-conditional thresholds or the peel-wave model failed",
        );
    }
}

// ── arm 4a: the ping-pong model ─────────────────────────────────────
mod r4 {
    use super::epoch_r4;
    use super::report;
    use std::hint::black_box;

    pub fn f501s2_r4a() {
        let frames = black_box(24u32);
        let mut unpinned = epoch_r4::Cache::new(1, false, false);
        let mut honest = epoch_r4::Cache::new(1, true, true);
        // THE PLANT (remove-the-pin): the stamp kept, the guard removed
        let mut plant = epoch_r4::Cache::new(1, true, false);
        for f in 0..frames {
            let below = f % 3 == 2; // the demand signal dips every 3rd frame
            unpinned.tick(0, below, true);
            honest.tick(0, below, true);
            plant.tick(0, below, true);
        }
        let ok = unpinned.fetches >= 6 && plant.fetches == unpinned.fetches && honest.fetches == 1;
        report(
            "f501s2_r4a one fetch per epoch under the pin; the oscillation refetches un-pinned",
            ok,
            "the pin did not collapse the ping-pong, or the plant was not caught",
        );
    }

    // ── arm 4b: the epoch advance + the defer ladder ────────────────
    pub fn f501s2_r4b() {
        // the epoch advance: the pin releases the moment the camera
        // genuinely moves — the pin is not a tombstone
        let mut c = epoch_r4::Cache::new(1, true, true);
        c.resident[0] = true;
        c.tick(0, true, true); // evicted + stamped (epoch 1)
        c.tick(0, false, true); // refused — the same epoch
        let refused_in_epoch = !c.resident[0];
        c.notify_camera_or_lod_changed(); // the genuine camera move
        c.tick(0, false, true);
        let refetched_after_bump = c.resident[0] && c.fetches == 1;

        // the bounded defer ladder precedes the stamp: a
        // pending-install page still demanded while the wave is full
        // defers 24 frames, then the rejection is stamped — never
        // earlier
        let mut d = epoch_r4::Cache::new(1, true, true);
        let mut stamped_at: Option<u32> = None;
        for t in 0..26u32 {
            d.tick(0, true, true);
            if d.evicted_at_epoch[0] == d.camera_epoch {
                stamped_at = Some(t);
                break;
            }
        }
        let ladder_ok = stamped_at == Some(24);

        let ok = refused_in_epoch && refetched_after_bump && ladder_ok;
        report(
            "f501s2_r4b the pin releases on the epoch advance; the ladder precedes the stamp",
            ok,
            "the epoch release, or the 24-frame ladder timing, failed",
        );
    }
}

// ── arm 5a: the ring model ──────────────────────────────────────────
mod r5 {
    use super::report;
    use super::ring_r5;
    use std::hint::black_box;

    pub fn f501s2_r5a() {
        let groups = black_box(vec![4usize, 5, 6, 7]);
        let pages = black_box(8usize);
        let layouts = ring_r5::layouts_for(&groups, pages);

        // asset i: an 8-word stats header (requested_pages at word 5),
        // a garbage req buffer, a last-used table. Asset 0 reports
        // zero missing groups.
        let stats0 = [1u32, 2, 3, 4, 5, 0, 6, 0];
        let stats1 = [1u32, 2, 3, 4, 5, 9, 6, 0];
        let stats2 = [1u32, 2, 3, 4, 5, 7, 6, 0];
        let stats3 = [1u32, 2, 3, 4, 5, 11, 6, 0];
        let req: Vec<Vec<u32>> = (0..4usize)
            .map(|i| (0..groups[i]).map(|j| (100 + i * 10 + j) as u32).collect())
            .collect();
        let use_w: Vec<Vec<u32>> = (0..4usize)
            .map(|i| (0..pages).map(|j| (i * 8 + j) as u32).collect())
            .collect();
        let assets = [
            (&stats0[..], &req[0][..], 0u32, &use_w[0][..]),
            (&stats1[..], &req[1][..], 9u32, &use_w[1][..]),
            (&stats2[..], &req[2][..], 7u32, &use_w[2][..]),
            (&stats3[..], &req[3][..], 11u32, &use_w[3][..]),
        ];

        // the honest ring: ONE map begin per frame for the whole world
        let mut ring = ring_r5::Ring::new(layouts.clone(), false, false);
        let s0 = ring.encode_and_begin(&assets);
        let one_map = ring.maps_begun == 1;
        let s1 = ring.encode_and_begin(&assets);
        let s2 = ring.encode_and_begin(&assets);
        let rotation_ok = (s0, s1, s2) == (0, 1, 2);

        // the offset slices: asset 2's req and use land at its offsets
        let l2 = &layouts[2];
        let req2_region = &ring.slots[s0].buf[l2.req_off..l2.req_off + l2.req_len];
        let use2_region = &ring.slots[s0].buf[l2.use_off..l2.use_off + l2.use_len];
        let off_ok = req2_region == &req[2][..] && use2_region == &use_w[2][..];

        // the per-asset twin: one map PER ASSET per frame
        let mut per_asset = ring_r5::PerAssetReadback { maps_begun: 0 };
        per_asset.frame(assets.len());
        let per_asset_maps = per_asset.maps_begun; // 4 vs 1

        // the epoch drop: a mapping begun BEFORE the clear is
        // discarded, never applied
        ring.clear_latest();
        let applied = ring.complete(s0); // false = discarded

        // THE PLANT (keep-the-stale-map): the stale mapping lands
        let mut plant = ring_r5::Ring::new(layouts.clone(), true, false);
        let ps = plant.encode_and_begin(&assets);
        plant.clear_latest();
        let plant_applied = plant.complete(ps); // true — caught

        let ok =
            one_map && rotation_ok && off_ok && per_asset_maps == 4 && !applied && plant_applied;
        report(
            "f501s2_r5a ONE map per frame for the whole world; the stale mapping discarded",
            ok,
            "the map count, the rotation, the offsets, or the epoch drop failed",
        );
    }

    // ── arm 5b: the header-gated skip ───────────────────────────────
    pub fn f501s2_r5b() {
        let groups = black_box(vec![4usize, 5, 6, 7]);
        let pages = black_box(8usize);
        let layouts = ring_r5::layouts_for(&groups, pages);

        // asset 0 reports ZERO missing groups while its req buffer
        // still holds stale garbage — the honest ring SKIPS the dead
        // copy; the plant copies the garbage
        let stats0 = [1u32, 2, 3, 4, 5, 0, 6, 0];
        let stats1 = [1u32, 2, 3, 4, 5, 9, 6, 0];
        let req0: Vec<u32> = (0..4).map(|j| (0xf0 + j) as u32).collect();
        let req1: Vec<u32> = (0..5).map(|j| (0xa0 + j) as u32).collect();
        let use_w: Vec<Vec<u32>> = (0..2usize)
            .map(|i| (0..pages).map(|j| (i * 8 + j) as u32).collect())
            .collect();
        let assets = [
            (&stats0[..], &req0[..], 0u32, &use_w[0][..]),
            (&stats1[..], &req1[..], 9u32, &use_w[1][..]),
        ];

        let mut ring = ring_r5::Ring::new(layouts.clone(), false, false);
        let s = ring.encode_and_begin(&assets);
        let l0 = &layouts[0];
        let l1 = &layouts[1];
        let req0_region = &ring.slots[s].buf[l0.req_off..l0.req_off + l0.req_len];
        let req1_region = &ring.slots[s].buf[l1.req_off..l1.req_off + l1.req_len];
        let skip_ok = req0_region.iter().all(|&w| w == 0) && req1_region == &req1[..];
        let copied_ok = ring.copied_req_words == l1.req_len as u32; // only asset 1's

        // THE PLANT (always-copy): the dead zero-array copy runs
        let mut plant = ring_r5::Ring::new(layouts.clone(), false, true);
        let ps = plant.encode_and_begin(&assets);
        let req0_planted = &plant.slots[ps].buf[l0.req_off..l0.req_off + l0.req_len];
        let plant_copied = req0_planted == &req0[..] && plant.copied_req_words > l1.req_len as u32;

        let ok = skip_ok && copied_ok && plant_copied;
        report(
            "f501s2_r5b zero missing groups skips the dead req copy",
            ok,
            "the header gate did not skip, or the always-copy plant was not caught",
        );
    }
}

fn main() {
    r1::f501s2_r1a();
    r1::f501s2_r1b();
    r2::f501s2_r2a();
    r2::f501s2_r2b();
    r3::f501s2_r3a();
    r3::f501s2_r3b();
    r3::f501s2_r3c();
    r4::f501s2_r4a();
    r4::f501s2_r4b();
    r5::f501s2_r5a();
    r5::f501s2_r5b();
    let failures = unsafe { FAILURES };
    let runs = unsafe { RUNS };
    if failures == 0 {
        println!("b501s2_perf fixtures: {runs}/{runs} checks green (11 arms)");
    } else {
        println!("b501s2_perf fixtures: {failures}/{runs} check(s) FAILED");
        exit(1);
    }
}
