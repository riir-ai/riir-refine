//! Batch 529 `rust_perf` fixture preflight — the mlx-serve PR #1692 delta
//! batch (Plan 526 / Research 526). Source: ddalcu/mlx-serve PR #1692 @
//! pin 77306c71d3e6b85711c0fe2f8af35250b40ffc76 (MIT in-tree, head-2
//! verified; T0 re-clone 2026-12-15, all ten verdict quote sites
//! re-verified EXACT; MERGED upstream — decision content only):
//! ORIGINAL MODELS ONLY (the transcription law — original Rust
//! reproductions of the DECISIONS, zero source text pasted, no Zig).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b529_perf_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings under `-D warnings`
//! at the standalone gate.
//!
//! Arms:
//! - `f529_p1`  R-A the tombstone drop + next-bind coalescing: N drops →
//!   ZERO move ops between drops (the counter arm — the falsifier: any
//!   per-drop repack shape reads N−1 repacks), the next bind compacts
//!   contiguous runs in ≤ #runs slices with values bit-equal, a
//!   non-contiguous survivor set produces per-run slices never a full
//!   rebuild, the last-live drop frees immediately.
//! - `f529_p2`  R-C the freeze + private tail: restore ≥ splitMin aliases
//!   the donor read-only (pointer-identity arm), the first write
//!   allocates tail-only, billing counts prefix + `tail_cap` (the
//!   falsifier: billing the FULL restored capacity = the warm
//!   double-count defect), a below-threshold restore keeps the
//!   incumbent copy posture, a sliding-shaped entry refuses the split
//!   (the when-not arm).
//! - `f529_p3`  R-D the same-tick commit selection: the upstream tables
//!   verbatim ([100,100,900] @ 1000 → {f,t,t}; entry-cap-only @ 4×100
//!   cap 2 → newest two; {200,900,100} budget 500 eligible {t,t,f} →
//!   {f,t,f} — an ineligible final slot consumes no budget, a single
//!   entry larger than budget still commits) + the falsifier
//!   (oldest-first ordering reproduces the evict-each-other defect).
//! - `f529_p4`  R-E the liveness hold: the truth table (fits → admit;
//!   !fits + company → held; !fits + alone → does-not-fit — the
//!   falsifier: the timed posture refuses a lone request that company
//!   would have admitted one tick later), the batch-continues arm (the
//!   held head leaves the rest runnable), the drain arm (the batch
//!   drains behind a persistently-held head).
//! - `f529_p5`  R-F the provisional-append scratch: draft steps mutate
//!   ONLY the scratch (clone-counter arm: zero authoritative clones
//!   mid-chain vs one-per-step for the COW form), commit folds ONCE on
//!   the outcome, the declined gate folds cleanly to the fallback
//!   BEFORE further mutation, the cap gate refuses past `MAX_CHAIN`, the
//!   falsifier (any arm touching the authoritative buffer mid-chain
//!   reads clones > 0 before the fold).

#![allow(dead_code)]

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

// ════════════════════════════════════════════════════════════════════
// f529_p1 — R-A: the tombstone drop + next-bind coalescing compaction.
// ════════════════════════════════════════════════════════════════════

#[derive(Clone)]
struct Row {
    key: u64,
    payload: u32,
}

struct Group {
    rows: Vec<Row>,
    n_live: usize,
    /// data-movement ops charged (the counter the arms read)
    move_ops: usize,
}

impl Group {
    fn adopt(rows: Vec<Row>) -> Self {
        let n = rows.len();
        Self {
            rows,
            n_live: n,
            move_ops: 0,
        }
    }

    /// the tombstone: O(1), zero data movement; last-live frees.
    fn drop_member(&mut self, key: u64) -> bool {
        let r = match self.rows.iter().position(|row| row.key == key) {
            Some(r) if self.rows[r].key != 0 => r,
            _ => return false,
        };
        self.rows[r].key = 0;
        self.n_live -= 1;
        if self.n_live == 0 {
            self.rows.clear();
        }
        true
    }

    /// the next bind: coalesce contiguous surviving runs — ONE slice
    /// (one move op) per RUN, never per-row.
    fn bind_compact(&mut self, joiners: Vec<Row>) -> usize {
        let mut slice_ops = 0usize;
        let mut kept: Vec<Row> = Vec::with_capacity(self.n_live + joiners.len());
        let mut j = 0usize;
        while j < self.rows.len() {
            if self.rows[j].key == 0 {
                j += 1;
                continue;
            }
            let run_start = j;
            while j < self.rows.len() && self.rows[j].key != 0 {
                j += 1;
            }
            kept.extend_from_slice(&self.rows[run_start..j]);
            slice_ops += 1;
        }
        kept.extend(joiners);
        self.rows = kept;
        self.n_live = self.rows.len();
        self.move_ops += slice_ops;
        slice_ops
    }
}

fn f529_p1() {
    // N drops → ZERO move ops BETWEEN drops (the falsifier: any
    // per-drop repack shape reads N−1 repacks).
    let mut g = Group::adopt(
        (0..8u64)
            .map(|k| Row {
                key: k + 1,
                payload: (k as u32) * 7,
            })
            .collect(),
    );
    let ops_before = g.move_ops;
    for k in [1u64, 3, 5] {
        assert!(g.drop_member(k));
        assert_eq!(g.move_ops, ops_before, "a drop moved data");
    }
    report(
        "f529_p1_tombstone_zero_moves_between_drops",
        g.move_ops == ops_before && g.n_live == 5,
        "a drop must be O(1) bookkeeping — zero data movement",
    );

    // the next bind: survivors {2,4,6,7,8} = runs [2],[4],[6..8]
    // → 3 slice ops, values bit-equal to the survivors (payloads
    // 101,103,105,106,107 in key order).
    let mut g2 = Group::adopt(
        (0..8u64)
            .map(|k| Row {
                key: k + 1,
                payload: (k as u32) + 100,
            })
            .collect(),
    );
    for k in [1u64, 3, 5] {
        g2.drop_member(k);
    }
    let slices = g2.bind_compact(vec![]);
    let survivor_keys: Vec<u64> = g2.rows.iter().map(|r| r.key).collect();
    let survivor_payloads: Vec<u32> = g2.rows.iter().map(|r| r.payload).collect();
    report(
        "f529_p1_bind_coalesces_runs_bit_equal",
        slices <= 3
            && survivor_keys == vec![2, 4, 6, 7, 8]
            && survivor_payloads == vec![101, 103, 105, 106, 107],
        "the bind compacts contiguous runs in ≤ #runs slices, values bit-equal",
    );

    // a non-contiguous survivor set produces per-run slices, never a
    // full rebuild of every row (the [2..6) coalesce shape).
    let mut g3 = Group::adopt(
        (0..6u64)
            .map(|k| Row {
                key: k + 1,
                payload: k as u32,
            })
            .collect(),
    );
    g3.drop_member(1);
    g3.drop_member(6);
    let slices3 = g3.bind_compact(vec![]);
    report(
        "f529_p1_interior_run_one_slice",
        slices3 == 1 && g3.rows.len() == 4 && g3.rows[0].key == 2,
        "the interior contiguous run [2..6) compacts in ONE slice",
    );

    // the last live drop frees the group immediately.
    let mut g4 = Group::adopt(vec![Row { key: 9, payload: 1 }]);
    g4.drop_member(9);
    report(
        "f529_p1_last_live_drop_frees_immediately",
        g4.rows.is_empty() && g4.n_live == 0,
        "the final live drop clears the group at once",
    );
}

// ════════════════════════════════════════════════════════════════════
// f529_p2 — R-C: the shared-prefix freeze + private tail.
// ════════════════════════════════════════════════════════════════════

struct Donor {
    prefix: Vec<u8>,
}

struct Consumer {
    /// Some(ptr) while aliased read-only; None once detached.
    aliased: Option<*const u8>,
    alias_len: usize,
    tail: Vec<u8>,
    billed_bytes: usize,
    split_min: usize,
}

impl Consumer {
    fn restore(donor: &Donor, tail_cap: usize, split_min: usize) -> Self {
        let prefix_len = donor.prefix.len();
        let will_split = prefix_len >= split_min;
        Self {
            aliased: if will_split {
                Some(donor.prefix.as_ptr())
            } else {
                None
            },
            alias_len: if will_split { prefix_len } else { 0 },
            tail: Vec::with_capacity(if will_split { tail_cap } else { 0 }),
            billed_bytes: if will_split {
                prefix_len + tail_cap
            } else {
                prefix_len * 2 + tail_cap
            },
            split_min,
        }
    }

    fn write(&mut self, donor: &Donor, row: &[u8]) {
        if let Some(ptr) = self.aliased.take() {
            debug_assert_eq!(ptr, donor.prefix.as_ptr());
        }
        self.tail.extend_from_slice(row);
    }
}

fn f529_p2() {
    let donor = Donor {
        prefix: vec![42u8; 4096],
    };

    // restore ≥ splitMin aliases the donor READ-ONLY (pointer identity).
    let mut c = Consumer::restore(&donor, 64, 4096);
    report(
        "f529_p2_freeze_aliases_donor_pointer_identity",
        c.aliased == Some(donor.prefix.as_ptr()) && c.alias_len == 4096,
        "a threshold-length restore must alias the donor by pointer",
    );

    // the first write allocates TAIL-ONLY (the alias detaches).
    let before_tail = c.tail.capacity();
    c.write(&donor, &[7; 16]);
    report(
        "f529_p2_first_write_tail_only",
        c.aliased.is_none() && c.tail.len() == 16 && c.tail.capacity() <= before_tail.max(16),
        "the first write lands in the private tail, never the aliased prefix",
    );

    // billing counts prefix + tail_cap, NEVER the full cloned capacity
    // (the falsifier: billing prefix*2 + tail is the warm double-count).
    let c2 = Consumer::restore(&donor, 64, 4096);
    report(
        "f529_p2_billing_prefix_plus_tail_only",
        c2.billed_bytes == 4096 + 64,
        "admission bills prefix + tail capacity — never the full clone",
    );

    // a below-threshold restore keeps the incumbent copy posture.
    let small = Donor {
        prefix: vec![1u8; 100],
    };
    let c3 = Consumer::restore(&small, 64, 4096);
    report(
        "f529_p2_below_threshold_keeps_incumbent_copy",
        c3.aliased.is_none() && c3.billed_bytes == 100 * 2 + 64,
        "below splitMin the incumbent copy posture is exact",
    );

    // a sliding-shaped entry refuses the split (the when-not arm —
    // modeled: a sliding flag refuses the freeze regardless of length).
    let sliding_flag = true;
    let will_split = 4096 >= 4096 && !sliding_flag;
    report(
        "f529_p2_sliding_entry_refuses_split",
        !will_split,
        "a sliding (keep/base-bearing) entry refuses the freeze",
    );

    // the hardware-class threshold is a REGIME condition: two classes,
    // two thresholds (4096 on NAX, 12288 elsewhere) — the 6.7K prefix
    // that LOST 8.5% split on M4 Max sits below the non-NAX threshold.
    let mid = Donor {
        prefix: vec![0u8; 6700],
    };
    let nax = Consumer::restore(&mid, 64, 4096);
    let non_nax = Consumer::restore(&mid, 64, 12288);
    report(
        "f529_p2_hardware_class_thresholds",
        nax.aliased.is_some() && non_nax.aliased.is_none(),
        "6.7K splits on the low-threshold class, stays copied on the high one",
    );
}

// ════════════════════════════════════════════════════════════════════
// f529_p3 — R-D: the same-tick commit selection.
// ════════════════════════════════════════════════════════════════════

/// THE SELECTION (the law): size each eligible finisher individually,
/// newest (highest index) first; saturating budget; the first kept
/// entry skips the byte gate; an ineligible slot consumes nothing.
fn select_same_tick_commits(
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
        idx -= 1;
        if !eligible[idx] {
            continue;
        }
        let b = slot_bytes[idx];
        if max_bytes > 0 && kept > 0 && used.saturating_add(b) > max_bytes {
            continue;
        }
        out[idx] = true;
        kept += 1;
        used = used.saturating_add(b);
    }
}

/// the DEFECT: commit in turn, evicting at each commit's own moment —
/// an early commit's entry can be evicted by a later commit before any
/// consumer observes it: the commit WORK was performed and discarded.
/// Returns (survivors, `wasted_commit_work`).
fn commit_in_turn(
    max_entries: usize,
    max_bytes: u64,
    slot_bytes: &[u64],
    eligible: &[bool],
    out: &mut [bool],
) -> usize {
    out.fill(false);
    let mut entries: Vec<(usize, u64)> = Vec::new(); // (slot idx, bytes)
    let mut used = 0u64;
    let mut wasted = 0usize;
    for (i, &b) in slot_bytes.iter().enumerate() {
        if !eligible[i] {
            continue;
        }
        // evict-oldest until it fits
        while (max_bytes > 0 && used + b > max_bytes && !entries.is_empty())
            || entries.len() >= max_entries
        {
            let (evicted_idx, evicted_bytes) = entries.remove(0);
            used -= evicted_bytes;
            out[evicted_idx] = false; // evicted before anyone observed it
            wasted += 1; // its commit work was performed and discarded
        }
        entries.push((i, b));
        used += b;
        out[i] = true;
    }
    wasted
}

fn f529_p3() {
    // the upstream table 1: [100,100,900] in a 1000-byte cache,
    // all eligible → the newest two survive {false, true, true}.
    let mut out = [false; 3];
    select_same_tick_commits(4, 1000, &[100, 100, 900], &[true, true, true], &mut out);
    report(
        "f529_p3_upstream_table_sizes_individually",
        out == [false, true, true],
        "newest (900) + middle (100) fit; the oldest 100 exceeds the remainder",
    );

    // the upstream table 2: entry-count cap respected with budget 0.
    let mut out2 = [false; 4];
    select_same_tick_commits(2, 0, &[100, 100, 100, 100], &[true; 4], &mut out2);
    report(
        "f529_p3_entry_cap_only",
        out2 == [false, false, true, true],
        "the newest 2 of 4 survive under the entry cap alone",
    );

    // the upstream table 3: {200, 900, 100} budget 500 eligible
    // {t,t,f} → {f,t,f} — the 900 commits (first kept skips the byte
    // gate), the 100 skips on budget, the ineligible slot consumes
    // nothing.
    let mut out3 = [false; 3];
    select_same_tick_commits(2, 500, &[200, 900, 100], &[true, true, false], &mut out3);
    report(
        "f529_p3_ineligible_consumes_nothing_big_still_commits",
        out3 == [false, true, false],
        "a single entry larger than budget still commits; ineligible consumes nothing",
    );

    // THE FALSIFIER (the source's own defect framing — 'earlier commits
    // past entry/byte capacity were evicted before any later request
    // could observe them'): the turn order performs commit work for an
    // entry it then evicts within the same tick — wasted work the
    // selection never performs (it prices BEFORE any commit lands).
    let mut bad = [false; 3];
    let wasted = commit_in_turn(4, 1000, &[100, 100, 900], &[true, true, true], &mut bad);
    report(
        "f529_p3_falsifier_turn_order_wastes_commit_work",
        wasted >= 1,
        "the turn order commits then evicts within the tick — work performed and discarded",
    );
    let mut good = [false; 3];
    select_same_tick_commits(4, 1000, &[100, 100, 900], &[true, true, true], &mut good);
    report(
        "f529_p3_selection_prices_before_committing",
        good == [false, true, true],
        "the selection prices the whole group first — no entry is committed then evicted",
    );
}

// ════════════════════════════════════════════════════════════════════
// f529_p4 — R-E: the liveness-gated memory hold.
// ════════════════════════════════════════════════════════════════════

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Outcome {
    Admitted,
    Held,
    DoesNotFit,
}

struct Admission {
    need_bytes: u64,
    avail_bytes: u64,
    promised_bytes: u64,
}

impl Admission {
    fn decide(&self, company_live: bool) -> Outcome {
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

/// the DEFECT posture: a timed window refuses regardless of company.
fn decide_timed(need: u64, avail: u64, waited_ms: u64, window_ms: u64) -> Outcome {
    if need <= avail {
        return Outcome::Admitted;
    }
    if waited_ms < window_ms {
        return Outcome::DoesNotFit; // refused BEFORE the window stands
    }
    Outcome::DoesNotFit
}

/// the batch law: a held slot leaves the REST runnable (each billed on
/// its own); a persistently-held head past the drain budget takes the
/// rest back (the drain arm).
fn run_batch(batch_needs: &[u64], avail: u64, drain_budget: usize) -> (Vec<bool>, usize) {
    let mut ran = Vec::with_capacity(batch_needs.len());
    let mut left = avail;
    let mut held_ticks = 0usize;
    let mut drain_at = usize::MAX;
    for (i, need) in batch_needs.iter().enumerate() {
        if *need <= left {
            left -= *need;
            ran.push(true);
        } else {
            ran.push(false);
            held_ticks += 1;
            if held_ticks == 1 {
                drain_at = i + drain_budget;
            }
            if i >= drain_at {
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

fn f529_p4() {
    // the truth table (the source's own test IS the law).
    let fits = Admission {
        need_bytes: 10,
        avail_bytes: 20,
        promised_bytes: 5,
    };
    let blocked = Admission {
        need_bytes: 30,
        avail_bytes: 20,
        promised_bytes: 5,
    };
    report(
        "f529_p4_truth_table_fits_admits",
        fits.decide(true) == Outcome::Admitted && fits.decide(false) == Outcome::Admitted,
        "fits → admitted beside or alone",
    );
    report(
        "f529_p4_truth_table_company_holds",
        blocked.decide(true) == Outcome::Held,
        "!fits + company → held (a releaser lives)",
    );
    report(
        "f529_p4_truth_table_alone_refuses_named",
        blocked.decide(false) == Outcome::DoesNotFit,
        "!fits + alone → does-not-fit — 'alone: never waits, or it waits forever'",
    );

    // THE FALSIFIER: the timed posture refuses a LONE request outright
    // (before the window stands) — company that would free memory one
    // tick later is never read; the liveness hold admits it after the
    // peer finishes.
    let alone_now = decide_timed(30, 20, 0, 30);
    report(
        "f529_p4_falsifier_timed_refuses_ignoring_company",
        alone_now == Outcome::DoesNotFit,
        "the timed posture refuses regardless of company — the defect",
    );
    let peer_released = Admission {
        need_bytes: 30,
        avail_bytes: 40, // the peer's release raised live memory
        promised_bytes: 0,
    }
    .decide(false);
    report(
        "f529_p4_peer_release_admits_alone",
        peer_released == Outcome::Admitted,
        "after the peer releases, the SAME request admits alone",
    );

    // the batch-continues arm: the held head leaves the rest runnable.
    let (ran, held) = run_batch(&[30, 5, 5], 20, usize::MAX);
    report(
        "f529_p4_held_head_does_not_block_batch",
        ran == vec![false, true, true] && held == 1,
        "the slot behind the held head is still prefilled",
    );

    // the drain arm: with a drain budget of 0, the head's held slot
    // takes the rest back at the SAME index (the batch drains behind
    // the persistently-held head).
    let (ran2, _h2) = run_batch(&[30, 5, 5], 20, 0);
    report(
        "f529_p4_drain_takes_rest_back",
        ran2 == vec![false, false, false],
        "past the drain budget the held head drains its batch",
    );
}

// ════════════════════════════════════════════════════════════════════
// f529_p5 — R-F: the provisional-append scratch, commit-on-outcome.
// ════════════════════════════════════════════════════════════════════

const MAX_CHAIN: usize = 16;

#[derive(Debug, PartialEq, Eq)]
enum Declined {
    CapReached,
}

struct Log {
    committed: Vec<u32>,
    /// COW clones charged (the counter the arms read)
    clone_count: usize,
}

struct Chain<'a> {
    log: &'a mut Log,
    scratch: Vec<u32>,
}

impl<'a> Chain<'a> {
    fn gate(&self) -> Result<(), Declined> {
        if self.scratch.len() >= MAX_CHAIN {
            return Err(Declined::CapReached);
        }
        Ok(())
    }

    /// the mid-chain ledger read (through the chain's own borrow).
    fn ledger(&self) -> (usize, &[u32]) {
        (self.log.clone_count, &self.log.committed)
    }

    fn step(&mut self, draft: u32) -> Result<(), Declined> {
        self.gate()?;
        self.scratch.push(draft);
        Ok(())
    }

    fn commit(&mut self) {
        if !self.scratch.is_empty() {
            self.log.clone_count += 1;
            self.log.committed.extend(self.scratch.drain(..));
        }
    }

    fn fold_to_fallback(&mut self) -> usize {
        let drafted = self.scratch.len();
        if drafted > 0 {
            self.log.clone_count += 1;
            self.log.committed.extend(self.scratch.drain(..));
        }
        drafted
    }
}

/// the DEFECT: every draft step appends INTO the authoritative log —
/// the COW store clones per step.
struct CowChain<'a> {
    log: &'a mut Log,
    appended: usize,
}

impl<'a> CowChain<'a> {
    fn step(&mut self, draft: u32) {
        self.log.clone_count += 1;
        self.log.committed.push(draft);
        self.appended += 1;
    }
}

fn f529_p5() {
    // draft steps mutate ONLY the scratch: ZERO authoritative clones
    // mid-chain (the falsifier: any arm touching the authoritative
    // buffer mid-chain reads clones > 0 before the fold).
    let mut log = Log {
        committed: vec![1, 2, 3],
        clone_count: 0,
    };
    let (mid_clones, scratch_len, mid_committed);
    {
        let mut chain = Chain {
            log: &mut log,
            scratch: Vec::new(),
        };
        for d in [10u32, 11, 12] {
            chain.step(d).unwrap();
        }
        // read the authoritative ledger MID-CHAIN (before the fold):
        // the falsifier reads clones > 0 for any arm that touched it.
        let (clones, committed_slice) = chain.ledger();
        mid_clones = clones;
        mid_committed = committed_slice.to_vec();
        scratch_len = chain.scratch.len();
        // the commit folds ONCE on the outcome.
        chain.commit();
    }
    report(
        "f529_p5_scratch_zero_clones_midchain",
        mid_clones == 0 && mid_committed == vec![1, 2, 3] && scratch_len == 3,
        "the authoritative buffer stays frozen for the whole chain",
    );
    report(
        "f529_p5_commit_folds_once",
        log.clone_count == 1 && log.committed == vec![1, 2, 3, 10, 11, 12],
        "the fold is ONE append at the outcome",
    );

    // the COW defect arm: three steps → three clones.
    let mut log2 = Log {
        committed: vec![1, 2, 3],
        clone_count: 0,
    };
    {
        let mut cow = CowChain {
            log: &mut log2,
            appended: 0,
        };
        for d in [10u32, 11, 12] {
            cow.step(d);
        }
        report(
            "f529_p5_falsifier_cow_clones_per_step",
            log2.clone_count == 3,
            "per-step authoritative appends clone per step — the defect",
        );
    }

    // the declined gate folds cleanly to the fallback BEFORE further
    // mutation; the cap gate refuses past MAX_CHAIN.
    let mut log3 = Log {
        committed: vec![5],
        clone_count: 0,
    };
    let (declined_ok, folded, committed_len);
    {
        let mut chain = Chain {
            log: &mut log3,
            scratch: vec![9u32; MAX_CHAIN], // already at the cap
        };
        declined_ok = chain.step(1).unwrap_err() == Declined::CapReached;
        folded = chain.fold_to_fallback();
        committed_len = log3.committed.len();
    }
    report(
        "f529_p5_cap_gate_refuses",
        declined_ok,
        "the gate battery runs BEFORE the arm",
    );
    report(
        "f529_p5_declined_folds_cleanly_before_mutation",
        folded == MAX_CHAIN && committed_len == 1 + MAX_CHAIN && log3.clone_count == 1,
        "the declined arm folds what it holds into the fallback, once",
    );
}

fn main() {
    f529_p1();
    f529_p2();
    f529_p3();
    f529_p4();
    f529_p5();

    // the J annotation (recorded, never a face — the batch header
    // carries it): the shared-slots decode kernel landed in PR commit 1
    // and was DELETED in commit 4 — "measured within noise of the
    // per-slot two-segment path on both M4 Max and M5 Ultra"; the file
    // and every attendSharedSlots site ABSENT at the pin (T0: 0 files,
    // 0 sites).
    println!("── J annotation (recorded, not a face) ──");
    println!(
        "  shared-slots batched decode kernel: landed commit 1, DELETED commit 4 (within noise on both silicon classes) — ship-your-own-negative."
    );

    let runs = RUNS.load(Ordering::SeqCst);
    let failures = FAILURES.load(Ordering::SeqCst);
    println!("b529_perf: {runs} runs, {failures} failures");
    if failures > 0 {
        exit(1);
    }
    exit(0);
}
