//! Batch 529 — the mlx-serve PR #1692 delta batch `rust_perf` half
//! (`entries_174`; Plan 526 / Research 526, verdict gate session
//! `d98839be-7891-4e6f-b9be-d709d90e5fef` r1 REVISE, corrections folded —
//! the T1 named reads are the gate's amendment mechanism and ALL fired:
//! E re-promoted to a rule per its pre-registered trigger (the source's
//! own test pins the liveness law "alone: never waits, or it waits
//! forever"), F's rule-vs-face read CLEARED (`gpu_60` owns the
//! allocation-init axis; F owns write-locality-until-outcome), and I's
//! face-or-drop read found the consumer axis ALREADY OWNED by
//! `joined-projection-in-place-stride-consumption` (`entries_gpu_97`, B242)
//! — I lands as a count-neutral face there, never a rule here. The
//! disclosed yield delta vs the gate's pinned 3–4 rules: the T1
//! conditionals E + F both fired, so 5 rules land (A/C/D/E/F); faces
//! G/H/I ride their owners in `entries_gpu_148` / `entries_gpu_126` /
//! `entries_gpu_97` (count-neutral), J is the annotation note here.
//!
//! Source: ddalcu/mlx-serve PR #1692 @ pin
//! `77306c71d3e6b85711c0fe2f8af35250b40ffc76` (PR head via
//! `pull/1692/head`; merge commit `20c93352b763986b8a0401b96743b9f99750e2ba`,
//! MERGED 2026-12-12; **MIT in-tree, head-2 verified at the pin**) — the
//! family's 14th mlx-serve window (B379/402/417/432/437/445/491/493/506/
//! 508/514/515/517) and the FIRST post-tag delta (the PR base `3594ad5`
//! is ahead of the standing v26.12.3 pin `00687aa`). T0 re-clone at the
//! pin 2026-12-15 (amo), all ten verdict quote sites re-verified EXACT:
//! `ssmTombstoneRow` / `ssmRepackField` (engines/mlx/ssm/group.zig:521/:380),
//! `selectSameTickCommits` (engines/mlx/batching/tick.zig:319) +
//! `commitSlotEligible` (commit.zig:146) + `finishSlotWithCommit`
//! (finish.zig:192), `MIN_SPLIT_PREFIX_NON_NAX` + the "8.5% slower split"
//! comment (sdk/kv/cache.zig:124-125), `QSA_NAX_RANGE_MIN_KV: c_int =
//! 32768` (`plugins/qwen4_exp/qsa/gather.zig:485`), `PrefillHeldForMemory`
//! (engines/mlx/prefill.zig:532 + step.zig:128), `moeBatchedRoutePack`
//! (`sdk/blocks/moe/verify_kernels.zig`:255), `recurFold` +
//! `JoinedDecode` (sdk/blocks/gdn/decode.zig:269/:315), the "avoid MLX
//! copy-on-write" draft-scratch comment (`plugins/qwen4_exp/mtp.zig`:598),
//! and the patch-4 negative (`qsa_decode_parts_shared_slots.metal` ABSENT
//! — 0 files; `attendSharedSlots` 0 sites).
//!
//! FIVE rules, all B− suggestion-only NotBenchable-by-domain
//! (serving-economy/host-orchestration laws — no CPU validator host
//! prices them; the dial9/Batch-136 annotation split):
//! - R-A `tombstone-o1-drop-next-bind-coalescing-compaction`
//!   (concurrency/layout) — a drop from a persistent merged group is an
//!   O(1) tombstone; the NEXT bind compacts all drops/joiners in one
//!   pass; contiguous surviving runs coalesce into single range slices.
//! - R-C `shared-prefix-freeze-read-only-private-tail-hardware-threshold`
//!   (caching/layout) — a restored shared prefix ≥ the hardware-class
//!   threshold freezes READ-ONLY (the consumer aliases the donor buffer
//!   by pointer); writes go to a small private tail; admission bills
//!   prefix + tail capacity, never the full COW copy.
//! - R-D `same-tick-commit-selection-newest-to-oldest-individually-sized`
//!   (caching/admission) — N same-tick finishers are sized each
//!   individually from NEWEST to OLDEST so a large newest commit never
//!   evicts smaller still-fitting ones.
//! - R-E `memory-hold-liveness-gated-refuse-when-nothing-live`
//!   (concurrency) — a memory-blocked admission holds-and-requeues only
//!   while live company exists; ALONE it proceeds-or-refuses (the hold
//!   is keyed on LIVENESS, never a timed window).
//! - R-F `provisional-append-scratch-commit-on-outcome` (caching) —
//!   speculative appends accumulate in bounded scratch beside a FROZEN
//!   authoritative buffer; commit folds on the outcome; a declined arm
//!   folds the scratch cleanly into the fallback BEFORE further
//!   mutation.
//!
//! J ANNOTATION (the within-PR negative, recorded HERE per the plan,
//! never a face): the 11-slot shared-slots batched decode kernel
//! (~700 lines of kernel + contract + `KVView` plumbing) LANDED in PR
//! commit 1 and was DELETED in commit 4 — "measured within noise of the
//! per-slot two-segment path on both M4 Max and M5 Ultra" (the pin's
//! HEAD commit message, byte-verified: "qsa: drop the shared-slots
//! decode kernel, fold two-segment getters into a flag"; the kernel
//! file and every `attendSharedSlots` site ABSENT in the final tree —
//! 0 files / 0 sites at T0). The PR body names #1668/#1686/#1687/#1688
//! closed as no-gain/regressive and footnotes honest MTP per-round
//! −8.9%/−9.8% regressions at 256K/512K. Ship-your-own-negative
//! discipline: a within-series measured negative REMOVES the machinery
//! instead of leaving it demoted — the second data point for the
//! shared-slots class (riir-infer 1253 T5.4/T5.5 closed-negative is
//! the first).
//!
//! Dedup re-verified at claim HEAD `fea9902f` (T2, 3+ vocabularies per
//! rule — tombstone/compaction/coalescing, range-split/partition/partial,
//! split-prefix/freeze/read-only-segment, commit-selection/same-tick/
//! newest-first, hold/liveness/admission-wait, scratch/provisional/
//! retain-until-outcome): zero owners on every landed axis; the nearest
//! hits adjudicated adjacent in-rule (`entries_36` pinned-entry tombstone,
//! `gpu_86` two-knob split-attention + `gpu_185` launch-order permutation,
//! `entries_81` base+overlay + `entries_89/91` snapshot validity,
//! `entries_58/93/118` commit accounting/pricing/batching, `entries_41`
//! shortfall rider + `entries_45` refusal-cause retry, sec `entries_11`
//! retain-until-confirmed + `entries_163` provisional-invalidation).
//!
//! Fixture: `fixtures/b529_perf_fixtures.rs` (compiled AND executed
//! standalone, debug AND -O, BEFORE entry).

use crate::domains::rust_perf::PerfRule;

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn b529_rules() -> Vec<PerfRule> {
    vec![
        // ── R-A — the tombstone drop + next-bind coalescing compaction. ─
        PerfRule {
            rule_id: "tombstone-o1-drop-next-bind-coalescing-compaction".to_string(),
            name: "a drop from a persistent merged group is an O(1) TOMBSTONE (clear the key, decrement the live count — zero data movement, zero downstream ops per drop), the NEXT bind compacts ALL accumulated drops and joiners in ONE pass (leavers exported, survivors kept), and the compaction coalesces each run of CONTIGUOUS surviving rows into a single range slice so a rebuild reads ≤ one slice per run per field, never one copy per row — a per-drop repack is O(N²) over a batch leaving one at a time; the last live drop frees the group immediately".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r"// buggy_code: every drop REBUILDS the whole group — the merged
// rows are concatenated from the remaining membership one at a
// time (N GPU concats per drop), so a batch of N requests leaving
// one per tick costs N+(N-1)+... full repacks of the shrinking
// remainder.
#![allow(dead_code)]

#[derive(Clone)]
pub struct Row {
    pub key: u64,
    pub payload: Vec<u8>,
}

pub struct Group {
    pub rows: Vec<Row>,
    /// ops charged per data movement (the counter the test reads)
    pub move_ops: usize,
}

impl Group {
    pub fn adopt(rows: Vec<Row>) -> Self {
        Self { rows, move_ops: 0 }
    }

    /// THE DEFECT: a drop = one full repack of the remainder — every
    /// surviving row is copied anew (a per-drop O(N) rebuild; over a
    /// batch leaving one at a time the total is O(N²)).
    pub fn drop_member(&mut self, key: u64) {
        let survivors: Vec<Row> = self
            .rows
            .iter()
            .filter(|r| r.key != key)
            .cloned()
            .collect();
        self.move_ops += survivors.len(); // every survivor moved AGAIN
        self.rows = survivors;
    }
}
".to_string(),
            fixed_code: r"// fixed_code: the tombstone + next-bind coalescing compaction —
// a drop is O(1) bookkeeping (key = 0, n_live -= 1, ZERO data
// movement); the NEXT bind (the next time the group's membership
// changes) compacts all drops/joiners in ONE pass, and contiguous
// surviving runs coalesce into single range slices (a copy of a
// contiguous run is one memcpy-shaped op, not per-row copies).
#![allow(dead_code)]

#[derive(Clone)]
pub struct Row {
    pub key: u64,
    pub payload: Vec<u8>,
}

pub struct Group {
    pub rows: Vec<Row>,
    /// keys[r] == 0 marks a tombstoned row (never rescanned per drop)
    pub n_live: usize,
    /// ops charged per data movement (the counter the test reads)
    pub move_ops: usize,
    /// drops accumulated since the last compaction (the bind reads it)
    pub pending_drops: usize,
}

impl Group {
    pub fn adopt(rows: Vec<Row>) -> Self {
        let n = rows.len();
        Self {
            rows,
            n_live: n,
            move_ops: 0,
            pending_drops: 0,
        }
    }

    /// THE LAW: the drop is a tombstone — O(1), no data movement, no
    /// per-drop repack. The LAST live drop frees the group at once.
    pub fn drop_member(&mut self, key: u64) -> bool {
        let r = match self.rows.iter().position(|row| row.key == key) {
            Some(r) if self.rows[r].key != 0 => r,
            _ => return false,
        };
        self.rows[r].key = 0;
        self.n_live -= 1;
        self.pending_drops += 1;
        if self.n_live == 0 {
            self.rows.clear(); // freed immediately
            self.pending_drops = 0;
        }
        true
    }

    /// THE NEXT BIND compacts all drops + joiners in ONE pass and
    /// coalesces each contiguous surviving run into a single slice.
    /// Returns (per-field slice ops). Between binds the cost is zero.
    pub fn bind_compact(&mut self, joiners: Vec<Row>) -> usize {
        let mut slice_ops = 0usize;
        let mut kept: Vec<Row> = Vec::with_capacity(self.n_live + joiners.len());
        let mut j = 0usize;
        while j < self.rows.len() {
            if self.rows[j].key == 0 {
                j += 1;
                continue;
            }
            // a run of contiguous survivors: ONE slice (one move op),
            // never per-row copies
            let run_start = j;
            while j < self.rows.len() && self.rows[j].key != 0 {
                j += 1;
            }
            kept.extend_from_slice(&self.rows[run_start..j]);
            slice_ops += 1; // one range slice per RUN
        }
        kept.extend(joiners);
        self.rows = kept;
        self.n_live = self.rows.len();
        self.move_ops += slice_ops;
        self.pending_drops = 0;
        slice_ops
    }
}
".to_string(),
            context_notes: Some("GRADE B− suggestion-only, NotBenchable-by-domain (the defect is a GPU-concat economy over a merged serving-group; the fixture models the ledger CPU-side and prices the SHAPE — the counter arms, never a latency bar). SOURCE: ddalcu/mlx-serve PR #1692 @ pin 77306c71d3e6b85711c0fe2f8af35250b40ffc76 (MIT in-tree, head-2 verified at the pin; T0 re-clone 2026-12-15, quotes byte-verified). THE LAW (engines/mlx/ssm/group.zig, verbatim at the pin): ssmTombstoneRow's own doc (:519-521) — 'Tombstones row `r` in O(1) without repacking the remaining members; the next `ssmBindTickState` compacts all drops/releases and joiners in one pass, and dropping the final live member frees the group immediately.' The body is the O(1) claim made code (:521-528): `group.keys[r] = 0; group.gens[r] = 0; group.member_entries[r] = &.{}; group.n_live -= 1; if (group.n_live == 0) group.clear();` — zero GPU ops per drop, test-pinned upstream (the op-counter arm). THE COALESCING (ssmRepackField :380-421): the rebuild walks the membership ONCE — `if (old_rows[j]) |run_start| { var run_end = run_start + 1; ... while (j < members.len) : (j += 1) { const next_old = old_rows[j] orelse break; if (next_old != run_end) break; run_end += 1; } const view = try ssmRowRangeView(s, old_arr, run_start, run_end); ... }` — each contiguous surviving run is ONE range view (ssmRowRangeView :107, the from..to slice), joiners contribute their own arrays, and `if (n_parts == 1)` returns the single part without a concat (≤ #runs concat parts per layer field; the test comment at :1653: 'Next bind compacts contiguous survivors [2..6) in one slice without losing values.'). THE BIND (ssmBindTickState :563-586): a matching live group returns its layers UNCHANGED (`return .{ .merged = group.layers, .owned = false };`) — compaction fires only when membership actually changed (leavers exported via ssmExportRow first so a failed repack can never re-adopt them :431-441; the descriptor + kinds duped BEFORE anything old is freed, the errdefer exports every surviving row). THE DEFECT (the pre-PR shape, the research note's A): a drop was a full repack of the remaining membership — O(N²) over a batch leaving one at a time, N GPU concats per drop. DEDUP (T2 re-verified, 3+ vocabularies): tombstone owners are sec B424 account-revival-tombstone-close-discipline (ledger CLOSE discipline, not compaction), entries_06 batch-local-memoization-negative-cache-tombstone (a NEGATIVE-result memo tombstone), entries_36 pinned-entry-tombstone-freed-at-last-unpin (THE nearest cousin — its delta note is OWED and carried here: entries_36's tombstone defers a FREE until the last holder unpins, a lifetime law; THIS defers COMPACTION until the next bind and coalesces contiguous runs, a layout/rebuild-economy law — different tombstone duty, compose); compaction owners are streaming-boundary laws (entries_06 compaction-reserve-before-prompt-build + compaction-tail-boundary-prefers-complete-turn), entries_170 nested-monotone-watermark (the KV-compaction frontier), entries_161 oblivious-butterfly-compaction (the arithmetic network) — none owns O(1)-drop + deferred-coalescing rebuild. REGIME: persistent merged groups (pooled serving state, session tables, ring memberships) whose members leave one at a time while the rest keep serving. ANTI-REGIME: groups where every bind follows a drop (the deferred compaction never amortizes — rebuild inline); membership whose survivors are never contiguous (the coalescing degenerates to per-row slices — still O(N) per bind, the tombstone half alone still wins); a consumer that reads tombstoned rows (the key-0 sentinel must hide them at EVERY read, not just the bind). UPSTREAM: present at pin (P113 — decision content only, never outbound-PR). Fixture: fixtures/b529_perf_fixtures.rs f529_p1_* — N drops → zero move ops BETWEEN drops (the counter arm), the next bind compacts contiguous runs in ≤ #runs slices with values bit-equal, the falsifier (any per-drop repack shape reads N−1 repacks), last-live drop frees immediately, a non-contiguous survivor set produces per-run slices never a full rebuild. Plan 526 / Research 526 / Batch 529.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R-C — the shared-prefix freeze + private tail. ────────────
        PerfRule {
            rule_id: "shared-prefix-freeze-read-only-private-tail-hardware-threshold".to_string(),
            name: "a restored shared prefix at or above a HARDWARE-CLASS threshold freezes READ-ONLY instead of copying: the consumer aliases the donor's buffer by pointer (pointer-identity is the pin), the first write allocates a small PRIVATE TAIL (a reservation must not bloat the tail), the per-consumer view is prefix + tail served together (a lazy concat node keeps unaware callers correct and is never evaluated when segment-aware readers consume the segments), structural ops flatten, and admission bills prefix + tail capacity — never the full restored capacity (billing the whole thing invents a copy and double-counts warm memory). The threshold is a measured regime condition per hardware class, never one constant".to_string(),
            category: "caching".to_string(),
            buggy_code: r"// buggy_code: a warm restore COPIES the whole shared prefix into
// the consumer's own buffers (a full COW clone), and admission
// bills the clone's FULL capacity again — warm memory is
// double-counted and the copy is the cost the share was meant to
// avoid.
#![allow(dead_code)]

pub struct Segment {
    pub bytes: Vec<u8>,
}

pub struct Donor {
    pub prefix: Segment,
}

pub struct Consumer {
    /// the restore CLONED the donor's prefix (a full copy)
    pub own: Segment,
    pub tail: Vec<u8>,
    /// the admission bill charged: the FULL cloned capacity
    pub billed_bytes: usize,
}

impl Consumer {
    pub fn restore_naive(donor: &Donor, tail_cap: usize) -> Self {
        let own = Segment {
            bytes: donor.prefix.bytes.clone(), // the FULL copy
        };
        Self {
            billed_bytes: own.bytes.len() + tail_cap, // the clone billed whole
            own,
            tail: Vec::with_capacity(tail_cap),
        }
    }
}
".to_string(),
            fixed_code: r"// fixed_code: the freeze + private tail — a restored prefix at or
// above the hardware-class threshold aliases the DONOR's buffer by
// pointer (read-only; pointer identity is the pin); the first write
// allocates a SMALL private tail; the admission bill counts
// prefix_len + tail_cap (the prefix is already inside active
// memory — billing it again invents a copy).
#![allow(dead_code)]

pub struct Segment {
    pub bytes: Vec<u8>,
}

pub struct Donor {
    pub prefix: Segment,
}

pub struct Consumer {
    /// ALIASED (borrowed, not owned) while read-only: None once the
    /// first write froze the tail and detached the alias.
    pub aliased: Option<*const u8>,
    pub alias_len: usize,
    pub tail: Vec<u8>,
    /// the admission bill charged: prefix + tail capacity ONLY
    pub billed_bytes: usize,
    /// the hardware-class threshold (4096 on NAX, 12288 elsewhere —
    /// measured regime conditions, never one constant)
    pub split_min: usize,
}

impl Consumer {
    pub fn restore(donor: &Donor, tail_cap: usize, split_min: usize) -> Self {
        let prefix_len = donor.prefix.bytes.len();
        let will_split = prefix_len >= split_min;
        Self {
            aliased: if will_split {
                Some(donor.prefix.bytes.as_ptr()) // pointer identity
            } else {
                None // below the threshold: the incumbent copy is exact
            },
            alias_len: if will_split { prefix_len } else { 0 },
            tail: Vec::with_capacity(if will_split { tail_cap } else { 0 }),
            billed_bytes: if will_split {
                prefix_len + tail_cap // prefix + tail, never the full clone
            } else {
                prefix_len * 2 + tail_cap // the incumbent copy posture
            },
        }
    }

    /// The first write: allocate TAIL-ONLY (never touch the aliased
    /// prefix) and detach the alias.
    pub fn write(&mut self, donor: &Donor, row: &[u8]) {
        if let Some(ptr) = self.aliased.take() {
            debug_assert_eq!(ptr, donor.prefix.bytes.as_ptr()); // the pin
        }
        self.tail.extend_from_slice(row); // tail-only
    }

    /// The per-consumer view: prefix + tail served together (here a
    /// copy — a segment-aware reader consumes the two segments
    /// directly and never builds this).
    pub fn view(&self, donor: &Donor) -> Vec<u8> {
        match self.aliased {
            Some(_) => {
                let mut v = Vec::with_capacity(self.alias_len + self.tail.len());
                unsafe {
                    v.extend_from_slice(std::slice::from_raw_parts(
                        self.aliased.unwrap(),
                        self.alias_len,
                    ));
                }
                v.extend_from_slice(&self.tail);
                v
            }
            None => {
                let mut v = donor.prefix.bytes.clone();
                v.extend_from_slice(&self.tail);
                v
            }
        }
    }
}
".to_string(),
            context_notes: Some("GRADE B− suggestion-only, NotBenchable-by-domain (a serving-KV memory-layout economy; the fixture models the freeze/tail ledger CPU-side and pins the BILLING and POINTER-IDENTITY arms — shape, never a latency bar). SOURCE: ddalcu/mlx-serve PR #1692 @ pin 77306c71d3e6b85711c0fe2f8af35250b40ffc76 (MIT in-tree; T0 re-clone 2026-12-15, quotes byte-verified). THE THRESHOLDS ARE MEASURED REGIME CONDITIONS (sdk/kv/cache.zig :121-128, verbatim): `MIN_SPLIT_PREFIX: usize = 4096` and — :124 verbatim — 'Without NAX the per-step prefix+tail read costs more than the copy it saves on a short prefix: on M4 Max, 16 slots over a 6.7K-token shared prefix decoded 8.5% slower split, while 13.4K and up came out ahead.' `MIN_SPLIT_PREFIX_NON_NAX: usize = 12288`; `splitPrefixMin(nax)` picks per hardware class — the hardware-class threshold law IS the rule's regime condition. THE FREEZE (the update-time block :885-910, verbatim gate): `if (entry.prefix_len == 0 and self.split_prefix_enabled and entry.shared_view and entry.initialized and entry.keep == 0 and entry.base == 0 and max_seq == 0 and entry.offset >= self.splitMin())` — the entry's keys/values are MOVED into prefix_keys/prefix_values (the donor buffer kept, zero copy), slice views built, `entry.keys = mlx.mlx_array_new()` reset so the next write lands in a PRIVATE TAIL; the restore path aliases (`dst.shared_view = true; dst.shared_rows = ...` :280/:359) and the first append detaches via `cowAffineBuffers` ONLY when a grow is not already happening (:733-737). THE REFUSAL GUARD (willSplitSharedPrefix :186-199, verbatim): `if (e.keep > 0 or e.base > 0) return false;` — sliding-ring entries (keep/base nonzero) refuse the split (their structural rows would be dropped); the admission probe reads it (:461) and bills `if (will_split) @max(residentCapacityTokens, full_prompt.len) else residentCapacityTokens` (:468/:558) — the Probe doc (:451-453) names the law: 'The prefix the hot cache restored and the capacity its buffers hold: already inside active memory, so billing them again invents a copy.' THE TAIL ECONOMY (:917-941): tail rows + new_len drive the tail grow (`tail_needed`), the lazy-concat fallback (:1003-1039) serves unaware callers — verbatim :1004-1005: 'MLX never evaluates these nodes when two-segment QSA kernels read `prefix_k/v` + `tail_k/v`' — and structural ops flatten via flattenSplitEntry (:1038-1068, a concat into owned buffers, prefix_len reset). THE PR'S MEASURED PROVENANCE (self-reported, ABBA 4-boot, the research note): warm prompt_ms −83.4%, peak GPU −38.1 GB at 128K C=16 — the warm double-count defect the billing half fixes. DEDUP (T2 re-verified): entries_81 frozen-artifact-plus-delta-tail-overlay is the nearest cousin (base-epoch artifact + bounded tail overlay + movable pointer) — its delta note is OWED and carried here: entries_81 caches a PRODUCED artifact and composes freshness (an invalidation/read-freshness law); THIS freezes a RESTORED SHARED PREFIX at a measured hardware threshold with pointer-identity aliasing + tail-only writes + admission billing (a memory-LAYOUT law) — compose; entries_89 snapshot-state-kv-prefix-consistency-drop-invalid + hybrid-state-prefix-snapshot-reuse own SNAPSHOT VALIDITY/REUSE (is the snapshot still a prefix — a consistency law), entries_83 page-delta object sharing (page-granular delta at publish), entries_116 hardlink-share-claim (filesystem share) — different axes, compose; prefix-cache owners entries_13/109 own entry keys and publication hints, not restore layout. REGIME: restored shared state (prompt/KV prefixes, session context) consumed read-only by many holders with bounded per-holder writes, on hosts where the alias beats the copy at a MEASURED length. ANTI-REGIME: holders whose writes routinely rewrite the prefix (the tail grows into the copy the freeze avoided — bill and refuse); thresholds below the measured class crossover (the source's own −8.5% negative at 6.7K on M4 Max is the anti-regime datum — the split LOST); consumers needing a single contiguous owned buffer for every read (the flatten is paid per structural op — thrash). UPSTREAM: present at pin (MERGED — decision content only). Fixture: fixtures/b529_perf_fixtures.rs f529_p2_* — the freeze/tail ledger: restore ≥ splitMin aliases read-only (pointer-identity arm), first write allocates tail-only, billing counts prefix + tail_cap, the falsifier (billing the FULL restored capacity = the warm double-count defect), below-threshold restores keep the incumbent copy, sliding-entry refusal carried as the when-not arm. Plan 526 / Research 526 / Batch 529.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R-D — the same-tick commit selection. ─────────────────────
        PerfRule {
            rule_id: "same-tick-commit-selection-newest-to-oldest-individually-sized".to_string(),
            name: "when many slots finish on ONE tick against a capacity-bounded cache, committing each in turn lets earlier commits evict later still-fitting ones (a large early commit consumes the budget before a small newer one is priced) — the selection sizes each eligible finisher individually from NEWEST to OLDEST (entry cap + byte budget with saturating add; a single entry larger than the budget still commits; an ineligible final slot consumes no budget) so small newer entries survive beside one large older one".to_string(),
            category: "caching".to_string(),
            buggy_code: r"// buggy_code: the finishers commit IN TURN — each commit evicts
// to make room at its own moment, so an earlier (older) large
// commit fills the cache and the later (newer) small commits evict
// it and each other; over one tick the group converges to
// whoever ran first, not whoever fits.
#![allow(dead_code)]

#[derive(Clone, Copy)]
pub struct Finisher {
    pub bytes: u64,
    pub eligible: bool,
}

pub struct Cache {
    pub max_entries: usize,
    pub max_bytes: u64,
    pub entries: Vec<u64>,
    pub used: u64,
}

impl Cache {
    fn evict_for(&mut self, need: u64) {
        while (self.used + need > self.max_bytes && !self.entries.is_empty())
            || self.entries.len() >= self.max_entries
        {
            self.used -= self.entries.remove(0); // oldest out
        }
    }

    /// commit in turn: each finisher evicts AT ITS OWN MOMENT.
    pub fn commit_in_turn(&mut self, finishers: &[Finisher]) -> usize {
        let mut committed = 0;
        for f in finishers {
            if !f.eligible {
                continue;
            }
            if f.bytes > self.max_bytes {
                self.evict_for(f.bytes); // a big one wipes the small ones
            }
            self.evict_for(f.bytes);
            self.entries.push(f.bytes);
            self.used += f.bytes;
            committed += 1;
        }
        committed
    }
}
".to_string(),
            fixed_code: r"// fixed_code: the SELECTION — the same-tick finishers are priced
// together, each sized individually, NEWEST to OLDEST (index
// descending): a large newest commit takes the budget it needs and
// smaller still-fitting newer ones keep their places; an
// ineligible final slot consumes no budget; a single entry larger
// than the byte budget still commits (the entry cap is the bound
// that matters for it).
#![allow(dead_code)]

/// THE SELECTION (pure — the caller applies it): sizes each
/// eligible finisher individually, newest (highest index) first.
pub fn select_same_tick_commits(
    max_entries: usize,
    max_bytes: u64,
    slot_bytes: &[u64],
    eligible: &[bool],
    out: &mut [bool],
) {
    out.fill(false);
    if max_entries == 0 {
        return;
    }
    let mut kept = 0usize;
    let mut used = 0u64;
    let mut idx = slot_bytes.len();
    while idx > 0 && kept < max_entries {
        idx -= 1; // NEWEST to OLDEST
        if !eligible[idx] {
            continue;
        }
        let b = slot_bytes[idx];
        if max_bytes > 0 && kept > 0 && used.saturating_add(b) > max_bytes {
            continue; // priced individually — smaller newer ones already kept
        }
        out[idx] = true;
        kept += 1;
        used = used.saturating_add(b);
    }
}
".to_string(),
            context_notes: Some("GRADE B− suggestion-only, NotBenchable-by-domain (a host-side admission-selection law; the fixture = the upstream test's own tables — the upstream arms are the falsifiers). SOURCE: ddalcu/mlx-serve PR #1692 @ pin 77306c71d3e6b85711c0fe2f8af35250b40ffc76 (MIT in-tree; T0 re-clone 2026-12-15, quotes byte-verified). THE LAW (engines/mlx/batching/tick.zig :317-319, the doc verbatim): 'Select which same-tick finishers survive in a RAM-only hot cache without immediately evicting each other, sizing each eligible slot individually from newest to oldest.' The body (:319-337) is the loop: `var idx = slot_bytes.len; while (idx > 0 and kept < max_entries) { idx -= 1; if (!eligible[idx]) continue; const b = slot_bytes[idx]; if (max_kv_bytes > 0 and kept > 0 and used_bytes +| b > max_kv_bytes) continue; out[idx] = true; kept += 1; used_bytes +|= b; }` — saturating add throughout; the FIRST kept entry skips the byte gate (`kept > 0`), so a single entry larger than the budget still commits; an ineligible slot never consumes. THE CALL SITE (:279-301): `do_commit` defaults TRUE, and only when n_fin > 1 against a RAM-only cache (disk == null) does the selection run — `eligible[idx] = commitSlotEligible(f.slot)` (commit.zig :146-153, the shared predicate so both call sites agree), `slot_bytes` = residentBytes + SSM entry bytes, then `finishSlotWithCommit(sch, f.slot, f.reason, do_commit[idx])` — the commit decision is made ONCE for the group, never per-commit eviction. THE UPSTREAM TEST IS THE FIXTURE (tick.zig :336-350, the tables verbatim): '[100, 100, 900] in a 1000-byte cache: newest (900) + middle (100) fit; oldest (100) exceeds 1000' → {false, true, true}; 'Entry-count cap respected even when byte budget is unlimited' → the newest 2 of 4; 'Ineligible final slot does not consume budget; a single entry larger than budget still commits' → {200, 900, 100} budget 500, eligible {t, t, f} → {false, true, false} (the 900 commits first as newest-eligible, the 100 skips on budget, the ineligible slot consumes nothing). THE DEFECT (the pre-PR shape): committing each finisher in turn evicted to fit AT EACH MOMENT — the research note's framing: 'earlier commits past entry/byte capacity were evicted before any later request could observe them.' DEDUP (T2 re-verified): entries_58 reserve-then-commit-capacity-accounting owns ONE insert's reserve-then-remeasure accounting (the budget held between insert and sweep — the capacity-accounting axis, compose); entries_93 prefix-commit-priced-worthiness-typed-outcome (its delta note is OWED and carried here: entries_93 prices a SINGLE commit's worthiness at the commit sink — a per-commit yield floor; THIS selects AMONG N simultaneous same-tick finishers — a selection law over the group — compose); entries_118 mvcc-group-commit-coordinator-batches-concurrent-committers owns the COMMITS-BATCHING axis (the coordinator batches concurrent committers into one group sync — transport/durability, not cache admission); sec entries_04 deletion-fence is a deletion gate; 'same-tick|finisher|newest-first' greps zero owners. REGIME: N producers finishing simultaneously into one capacity-bounded cache where commit order is otherwise arrival order. ANTI-REGIME: caches with room for every finisher (the selection is a no-op — keep the incumbent turn order); finishers whose worth differs beyond size (a worthiness price composes FIRST — price the pool, then select); a cache whose eviction is free (no cost to evict-then-restore). UPSTREAM: present at pin. Fixture: fixtures/b529_perf_fixtures.rs f529_p3_* — the upstream tables verbatim (the three arms above) + the falsifier (oldest-first ordering reproduces the evict-each-other defect: the 100-byte oldest commits first, the 900 newest misses the budget). Plan 526 / Research 526 / Batch 529.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R-E — the liveness-gated memory hold. ─────────────────────
        PerfRule {
            rule_id: "memory-hold-liveness-gated-refuse-when-nothing-live".to_string(),
            name: "a memory-blocked admission HOLDS and requeues only while live company exists (a decoding peer, a media job's reserve — anyone whose completion returns memory), and proceeds-or-refuses ALONE: alone it never waits ('or it waits forever' — the source's own test names the law), the structural refusal is a named client error, never the resource latch; the hold is keyed on LIVENESS (peers exist = someone can free), never a timed window, a held slot goes back to the queue ahead of fresh arrivals and does not block its batch (the rest are still tried, each billed on its own), and a slot held past the batch's drain budget takes the rest of its batch back so neither side starves; admission bills need + admitted-promises + reserves + sibling margin against LIVE memory".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r"// buggy_code: the blocked admission REFUSES on a timer (a bounded
// window polls, then the refusal stands) and the refusal names the
// resource latch — a request that could run alone right now is
// refused beside a peer that finishes in 1 ms, and once held it
// BLOCKS its whole batch behind it.
#![allow(dead_code)]

pub const WINDOW_MS: u64 = 30;

pub struct Admission {
    pub need_bytes: u64,
    pub avail_bytes: u64,
}

#[derive(PartialEq, Eq, Debug)]
pub enum Outcome {
    Admitted,
    /// the timed window expired: the refusal names the latch
    Refused,
}

impl Admission {
    /// the timed-window posture: poll for WINDOW_MS, then refuse —
    /// with or without company.
    pub fn decide_timed(&self, company_live: bool, waited_ms: u64) -> Outcome {
        if self.need_bytes <= self.avail_bytes {
            return Outcome::Admitted;
        }
        if waited_ms < WINDOW_MS {
            return Outcome::Refused; // refuse BEFORE the window stands
        }
        Outcome::Refused // the window expired: the latch is named
        // ...and company_live is never read: a peer that would
        // free the memory in 1 ms is ignored.
        #![allow(unused_variables)]
    }
}

/// the held slot blocks its batch: the rest never get tried.
pub fn run_batch_blocked(batch_needs: &[u64], avail: u64) -> Vec<bool> {
    let mut ran = Vec::with_capacity(batch_needs.len());
    let mut left = avail;
    for need in batch_needs {
        if *need <= left {
            left -= *need;
            ran.push(true);
        } else {
            ran.push(false);
            break; // everything behind waits for the blocked head
        }
    }
    ran.resize(batch_needs.len(), false);
    ran
}
".to_string(),
            fixed_code: r#"// fixed_code: the LIVENESS hold — hold-and-requeue only while live
// company exists; ALONE the request proceeds-or-refuses (the
// structural refusal names the request, not the latch); the held
// slot returns to the queue and the REST of its batch is still
// tried, each slot billed on its own; a slot held past the drain
// budget takes the rest of its batch back (neither side starves).
#![allow(dead_code)]

pub struct Admission {
    pub need_bytes: u64,
    pub avail_bytes: u64,
    /// other admitted requests' outstanding promises + reserves +
    /// the sibling margin (all billed against live memory)
    pub promised_bytes: u64,
}

#[derive(PartialEq, Eq, Debug)]
pub enum Outcome {
    Admitted,
    /// held beside company: requeue, retry next tick
    Held,
    /// ALONE and still short: structural — this machine cannot hold
    /// the request; the refusal names the request (a client error),
    /// never the resource latch
    DoesNotFit,
}

impl Admission {
    /// THE LAW (the truth table IS the law): !fits and company -> held;
    /// !fits and alone -> does_not_fit ("alone: never waits, or it
    /// waits forever"); fits -> admitted.
    pub fn decide(&self, company_live: bool) -> Outcome {
        let fits = self.need_bytes + self.promised_bytes <= self.avail_bytes;
        if fits {
            Outcome::Admitted
        } else if company_live {
            Outcome::Held
        } else {
            Outcome::DoesNotFit
        }
    }
}

/// the held slot does not block its batch: the rest are still tried,
/// each billed on its own; the held slot requeues ahead of fresh
/// arrivals. A slot held past `drain_budget_ticks` takes the REST of
/// its batch back with it (the batch cannot outpace its held head).
pub fn run_batch(batch_needs: &[u64], avail: u64, drain_budget: usize) -> (Vec<bool>, usize) {
    let mut ran = Vec::with_capacity(batch_needs.len());
    let mut left = avail;
    let mut held_ticks = 0usize;
    let mut drain_at = usize::MAX;
    for (i, need) in batch_needs.iter().enumerate() {
        if *need <= left {
            left -= *need;
            ran.push(true);
        } else {
            // hold: the rest are STILL TRIED (no break — the loop
            // continues, each slot priced on its own)
            ran.push(false);
            held_ticks += 1;
            if held_ticks == 1 {
                drain_at = i + drain_budget;
            }
            if i >= drain_at {
                // drain: the rest go back with the held head
                for _ in (i + 1)..batch_needs.len() {
                    ran.push(false);
                }
                break;
            }
        }
    }
    ran.resize(batch_needs.len(), false);
    (ran, held_ticks)
}
"#.to_string(),
            context_notes: Some("GRADE B− suggestion-only, NotBenchable-by-domain (a serving-admission pacing law over live memory; the fixture pins the truth table + the batch-continues arm — shape, never a latency bar). SOURCE: ddalcu/mlx-serve PR #1692 @ pin 77306c71d3e6b85711c0fe2f8af35250b40ffc76 (MIT in-tree; T0 re-clone 2026-12-15, quotes byte-verified). THE LAW IS THE SOURCE'S OWN TEST (batching/verdict.zig :232-234 + the test :249-254, verbatim): `pub fn holdsForMemory(fits: bool, live_company: bool) bool { return !fits and live_company; }` and the test's own comment — 'a prefill that does not fit waits only while another request is live'; `try testing.expect(!holdsForMemory(false, false)); // alone: never waits, or it waits forever` — THE LIVENESS LAW TEST-PINNED IN-SOURCE, the gate's pre-registered re-promote trigger CONFIRMED. THE ADMISSION BILL (admission/pending.zig :17-45, verbatim): `const bill = numbers_fn(cfg, slot.full_prompt.len, slot.max_tokens, slot.cache.config, slot.enable_mtp); const active_now = system.memoryNow().active; const fits = admissionFits(bill[0], bill[1], sch.promise_ledger.outstanding(active_now), sch.gen_reserve_bytes, live);` and admissionFits (:239-243) bills need +| promised +| gen_reserve +| margin against avail — 'Metal OOM is uncatchable, so a media step's transients are billed before chat may take them' (the margin comment); the admitted slot PROMISES its bill (`sch.promise_ledger.admit(bill[0], active_now)` :31-33, released at finish) so a later admission sees the earlier promises. THE RUN-TIME ARM (prefill.zig :526-545, verbatim): the LRU evict runs first, then `const live_peers = scheduler_mod.liveDecodingCount(sch) + @intFromBool(sch.boundary_outer != null) + ...; if (live_peers > 0) { ... log.info(\"[admission] held: {d} tokens do not fit beside {d} live request(s); waiting for next wave\\n\", ...); return error.PrefillHeldForMemory; }` and ALONE: `log.warn(\"[scheduler] prefill refused: {d} tokens do not fit even with an empty hot cache\\n\", ...)` + `return error.PrefillDoesNotFit;` — the named-400 comment (:541-543) verbatim: 'Not `error.OutOfMemory` (the MLX latch's name, a 503): this is a request the machine cannot hold, a named 400.' THE HELD-SLOT LIFECYCLE (step.zig :128-136 + :306-316): the held slot's cache is emptied, its gen deinit'd, `.held` returned; the batch loop (:306-313) requeues it ahead of what was queued (`sch.pending.insertSlice(at, back)` at `run.n_held`), and the DRAIN bound (:183-185, verbatim): 'A slot held `drain_after_ns` takes the rest back with it, so it cannot be starved' — `const drain = slot.held_sw.?.read() >= run.drain_after_ns; const back = if (drain) batch[pi..] else batch[pi .. pi + 1];`. THE BATCH-CONTINUES LAW (the test :726+, verbatim): 'a slot held for memory does not hold back the rest of its batch — Bar: a held warm request goes back to `pending`; the slot behind it that fits is still prefilled'; admitPendingTick's doc (:60-63): 'Non-exclusive candidates always admit — no head-of-line blocking behind a held exclusive request.' THE WAVE CAP (step.zig :335-345): `COLD_PREFILL_TICK_CAP = 16` — 'so cold long prompts stay wave-paced ... instead of overcommitting memory across 64 cold prompts' (an ambient constant of the wave pacing, recorded as context never the law). DEDUP (T2 re-verified, the T1(a) reads): entries_41 refusal-wait-keyed-on-shortfall-returning-transfer + its TRANSIENT-SHORTFALL rider own the WAIT-KEYING axis — its rider waits a BOUNDED ANNOUNCED WINDOW for an EXTERNAL transient (macOS returning a just-exited process's memory in ~0.25-0.5 s, 1 s poll × 30 s ceiling) before the refusal stands; THIS holds UNBOUNDED on an INTERNAL liveness condition (peer completion releases memory — the wait agent is another request, not a clock) and refuses on the STRUCTURAL condition (alone = no wait could ever help); the delta note is carried on entries_41's rider as a count-neutral face this batch (compose: the rider keys WAIT on which shortfall returns; E keys HOLD on whether ANY releaser lives); entries_45 in-use-state-retry-keyed-on-refusal-cause owns the RETRY-CAUSE axis (one retry under the serving mark for HostPressure — a retry law, not a hold law), admission-tests-the-bound owns the SOLO-BOUND test axis (compose); sec conditional-reuseaddr-after-liveness-probe is a bind-surface probe (different liveness, compose cite); 'liveness|hold|nothing live' greps zero owners on the memory plane. REGIME: memory-blocked admissions over shared serving capacity where the blocker is another request's residency. ANTI-REGIME: blockers with no live releaser AND no clock (a leak — refuse now, the hold can never end); timed transients with a KNOWN bounded recovery (the entries_41 rider's OS-return window — poll THAT); admission where the held slot's batch must stay ordered behind it (the drain arm is the wrong shape). UPSTREAM: present at pin. Fixture: fixtures/b529_perf_fixtures.rs f529_p4_* — the truth table (fits→admit; !fits+company→held; !fits+alone→does-not-fit, the falsifier: the timed posture refuses a lone request that company would have admitted one tick later), the batch-continues arm (the held head leaves the rest runnable), the drain arm (the batch drains behind a persistently-held head). Plan 526 / Research 526 / Batch 529.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R-F — the provisional-append scratch, commit-on-outcome. ──
        PerfRule {
            rule_id: "provisional-append-scratch-commit-on-outcome".to_string(),
            name: "a speculative producer's appends accumulate in bounded SCRATCH beside the authoritative buffer, which stays FROZEN for the whole chain (a per-step append into it would clone it per step); the attention/read path consumes authoritative + scratch as segments; the commit folds the scratch in ONLY on the outcome (acceptance or chain end), and an arm that declines AFTER scratch accumulated folds what it holds cleanly into the authoritative-append fallback BEFORE further mutation — the fail-closed gate battery is checked BEFORE any arm runs, so a missed gate never fails the request".to_string(),
            category: "caching".to_string(),
            buggy_code: r"// buggy_code: each speculative step APPENDS into the authoritative
// buffer — the copy-on-write store clones the whole buffer per
// step, and a chain that rejects its drafts must UNWIND the
// appends one by one (or worse, keeps them and corrupts the
// committed history).
#![allow(dead_code)]

pub struct Log {
    pub committed: Vec<u32>,
    /// the COW store clones `committed` on every append
    pub clone_count: usize,
}

pub struct Chain<'a> {
    pub log: &'a mut Log,
}

impl<'a> Chain<'a> {
    /// every draft step appends INTO the authoritative log.
    pub fn step_bad(&mut self, draft: u32) {
        self.log.clone_count += 1; // COW clone per step
        self.log.committed.push(draft);
    }

    /// the rejection unwinds — O(rejected) clones already paid, and
    /// the unwind must find exactly what this chain appended.
    pub fn reject_bad(&mut self, drafted: usize) {
        let keep = self.log.committed.len() - drafted;
        self.log.committed.truncate(keep);
    }
}
".to_string(),
            fixed_code: r"// fixed_code: the scratch ledger — the authoritative log stays
// FROZEN for the whole chain; drafts accumulate in a bounded
// scratch (checked against the cap BEFORE the step runs); the read
// path consumes committed + scratch as segments; commit folds the
// scratch ONCE on the outcome; a declined arm folds what it holds
// into the authoritative-append fallback BEFORE further mutation.
#![allow(dead_code)]

pub const MAX_CHAIN: usize = 16;

pub struct Log {
    pub committed: Vec<u32>,
    pub clone_count: usize,
}

pub struct Chain<'a> {
    pub log: &'a mut Log,
    /// the bounded scratch: drafts live HERE, never in the log
    pub scratch: Vec<u32>,
}

impl<'a> Chain<'a> {
    /// the gate battery runs BEFORE the arm — a chain past the cap
    /// declines cleanly (the caller keeps the fallback path).
    pub fn gate(&self) -> Result<(), Declined> {
        if self.scratch.len() >= MAX_CHAIN {
            return Err(Declined::CapReached);
        }
        Ok(())
    }

    /// the draft step mutates ONLY the scratch — zero clones.
    pub fn step(&mut self, draft: u32) -> Result<(), Declined> {
        self.gate()?;
        self.scratch.push(draft);
        Ok(())
    }

    /// the read path: committed + scratch as segments (no fold).
    pub fn view(&self) -> impl Iterator<Item = u32> + '_ {
        self.log
            .committed
            .iter()
            .chain(self.scratch.iter())
            .copied()
    }

    /// the commit: fold ONCE on the outcome — one append, zero clones.
    pub fn commit(&mut self) {
        let drafted = self.scratch.len();
        if drafted > 0 {
            self.log.clone_count += 1; // the ONE fold
            self.log.committed.extend(self.scratch.drain(..));
        }
    }

    /// the DECLINED arm: fold what accumulated into the
    /// authoritative-append fallback BEFORE further mutation — the
    /// clean fallback, never a failed request.
    pub fn fold_to_fallback(&mut self) -> usize {
        let drafted = self.scratch.len();
        if drafted > 0 {
            self.log.clone_count += 1;
            self.log.committed.extend(self.scratch.drain(..));
        }
        drafted
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Declined {
    CapReached,
}
".to_string(),
            context_notes: Some("GRADE B− suggestion-only, NotBenchable-by-domain (a speculative-serving scratch economy; the fixture models the ledger CPU-side and pins the frozen-authoritative + fold-on-outcome arms — shape, never a latency bar). SOURCE: ddalcu/mlx-serve PR #1692 @ pin 77306c71d3e6b85711c0fe2f8af35250b40ffc76 (MIT in-tree; T0 re-clone 2026-12-15, quotes byte-verified). THE LAW (plugins/qwen4_exp/mtp.zig :598-601, the field doc VERBATIM): 'Draft K/V scratch rows `[1, hk, 0..m, 256]` accumulated across placed draft steps so draft steps keep `live.cache` read-only and avoid MLX copy-on-write cloning of the MTP head KV cache per step.' THE SCRATCH ACCUMULATE (trunk/attn.zig :334-363): when the scratch arm is active the cache is read via `denseView` (read-only — the cache's step NEVER moves during the chain :1076-1083, `p.draft_len += seq_len` in the scratch arm vs `qwen4MtpAdvance(live.cache, ...)` in the else arms) and the draft rows CONCAT into hp.draft_k/draft_v — 'Swap both only after both concats succeed so errdefer never double-frees hp.draft_k.' (:358-359). THE READ PATH (qsa/sparse_attn.zig :796-808): the attention consumes authoritative + scratch as SEGMENTS — `attendPlacedDraft(s, q_rope, kv_view.k, kv_view.v, hp.draft_k, hp.draft_v, blocks, ...)` (the two-segment split-prefix variant likewise). THE GATE BATTERY (mtp.zig :1012-1021, eleven clauses, verbatim shape): `scratch_enabled and !live.cache.config.isQuant() and seq_len == 1 and live.cache.entries[li].initialized and cfg.head_dim == 256 and cfg.indexer_compress_ratio > 0 and @rem(64, cfg.indexer_compress_ratio) == 0 and block_topk >= 8 and @as(c_int, @intCast(live.seq_offset.*)) == p.dead_end and p.dead_end >= budget + ratio and p.draft_len < MAX_PLACED_PAST_DEAD and live.entry.qsa_pooled.ctx != null and qsaSelectKernelEnabled() and mlx.streamIsGpu(self.s)` — MAX_PLACED_PAST_DEAD = 16 (sparse_block/decode.zig :16) is the scratch bound. THE CLEAN FALLBACK (mtp.zig :1040-1057, the comment VERBATIM): 'Scratch declined before mutating cache/aux_state: fall back cleanly to the cache-append arm so a missed gate never fails the request' — the declined arm folds the accumulated draft_k/draft_v into `live.cache.update(li, p.draft_k, p.draft_v, ...)` + advance + clear, THEN retries through the fallback attention. THE OUTCOME FOLD: the chain's commit truncates/advances the committed set at the round boundary (the upstream test :1654 pins `place.draft_len == 3` across a 3-step chain, and the truncation test :1661: 'truncating to the live end after placed drafts leaves the committed head unchanged'). THE BIT-EXACTNESS BAR (the research note's falsifier): the fold is bit-exact vs the cache-append arm across 3 steps at two base lengths — the scratch form is a RELOCATION of the same writes, never a reordering. DEDUP (T2 re-verified; T1(f) read CLEARED): gpu_60 kv-first-append-unzeroed-alloc-offset-gated-tail owns the ALLOCATION-INIT axis (the first append allocates AND writes in one launch, the tail structurally unreachable — a per-append economy on the SAME buffer); F owns WRITE-LOCALITY-UNTIL-OUTCOME (the authoritative buffer frozen, drafts relocated to bounded scratch, the fold deferred to the outcome) — different axes, compose cite carried; sec entries_11 submission-outcome-unknown-retains-operands-until-confirmed owns the RETAIN-UNTIL-CONFIRMED axis (ownership records + deferred frees on unconfirmed submissions — a lifetime law; compose, the GPU-scratch relocation is distinct); entries_163 provisional-result-invalidated-subgraph-restarts-once owns the INVALIDATION axis (a provisional artifact under validation resets the consumer); entries_10 unproved-completion-poisons-and-retains (poison+retain, compose). 'scratch|provisional|commit-on-outcome' greps zero owners on the append plane. REGIME: speculative/multi-step producers appending to a shared authoritative store where per-step appends pay a copy-on-write or clone tax (KV caches, WAL drafts, plan buffers). ANTI-REGIME: single-step producers (the scratch is a relocation with no tax to avoid); stores whose append is genuinely free (in-place ring append — gpu_60's own axis); chains whose scratch would exceed the bound (the cap is the gate — refuse to the fallback BEFORE accumulating). UPSTREAM: present at pin. Fixture: fixtures/b529_perf_fixtures.rs f529_p5_* — the scratch ledger: draft steps mutate ONLY the scratch (clone-counter arm: the authoritative log clones ZERO times mid-chain vs one-per-step for the buggy form), commit folds ONCE on the outcome, the declined gate folds cleanly to the fallback BEFORE further mutation, the cap gate refuses past MAX_CHAIN, the falsifier (any arm that touches the authoritative buffer mid-chain reads clones > 0 before the fold). Plan 526 / Research 526 / Batch 529.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
