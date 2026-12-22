//! Batch 554 — the 12-17 delta sweep's `rust_perf` pool head, fixture
//! preflight (Research 557). Sources: ml-explore/mlx @ `61e4d2d5` (#5143,
//! MIT) + `b8f99ef9` (#5138, MIT) at pin `807cf1d88`; vllm-project/vllm @
//! `150ddcc` (#67610, Apache-2.0) at pin `20c2094c5`. T0 reader sheets
//! `/tmp/b554-sheet-{mlx,vllm}.md`; quotes byte-verified at the pins.
//! ORIGINAL MODELS ONLY — the LAWS re-authored here as neutral std-only
//! models, never upstream code (the transcription law).
//!
//! Compiled AND executed BEFORE entry (both postures, zero warnings):
//!   rustc --edition 2021 b554_perf_fixtures.rs && ./b554_perf_fixtures
//!
//! Arms:
//! `f554_r1a`  R1's write-reach battery: thread B's cached copy misses the
//!           write until its NEXT read (lazy reach), the read returns the
//!           new value after the epoch check, the sweep-only tamper (a
//!           writer-side clear of its own arrays leaves B stale forever)
//!           is caught, a scoped override survives a foreign update, the
//!           unreached generation is never adopted.
//! `f554_r2a`  R2's stratified-denominator battery: short drafts make the
//!           global-denominator rates read low at depth, the reach-cohort
//!           rates read true, an unreached stratum is NaN/absent (never a
//!           fabricated 0), the well-formedness witness (per-pos sums to
//!           total; drafted >= accepted per pos), the global mean stays
//!           global, the old-form tamper reads the under-report.
//! `f554_r3a`  R3's snapshot-release battery: an insert arriving mid-sweep
//!           waits only for the snapshot (never for a slow per-set call),
//!           a change to one set does not wait for another set's slow
//!           call (the per-instance tier), snapshot members stay usable
//!           past the unlock (the ownership arm), the coarse-then-instance
//!           order holds, the whole-sweep-under-coarse-lock tamper blocks
//!           the unrelated insert.

use std::process::exit;
use std::sync::atomic::{AtomicUsize, Ordering};

static RUNS: AtomicUsize = AtomicUsize::new(0);
static FAILURES: AtomicUsize = AtomicUsize::new(0);

fn report(name: &str, ok: bool, why: &str) {
    RUNS.fetch_add(1, Ordering::SeqCst);
    if ok {
        println!("  ok  {name}");
    } else {
        FAILURES.fetch_add(1, Ordering::SeqCst);
        println!("FAIL  {name} — {why}");
    }
}

// ── R1: write-reach by generation ────────────────────────────────────
// The modeled cache: a global table under a lock + a monotone
// generation + per-thread caches carrying the generation they synced
// at. The "threads" here are two named caches (main + B) — the law is
// about which state each side can reach, not about OS scheduling.

struct R1ThreadCache {
    values: std::collections::HashMap<String, i64>,
    generation: u64,
    /// the authored scoped layer: survives foreign updates (the
    /// back-dict-only precision clause)
    scoped: std::collections::HashMap<String, i64>,
}

impl R1ThreadCache {
    fn new() -> Self {
        Self {
            values: std::collections::HashMap::new(),
            generation: 0,
            scoped: std::collections::HashMap::new(),
        }
    }
}

#[derive(Default)]
struct R1World {
    global: std::collections::HashMap<String, i64>,
    generation: u64,
}

impl R1World {
    /// the FIXED write: table + epoch bump. Nothing else reachable.
    fn update(&mut self, name: &str, val: i64) {
        self.global.insert(name.to_string(), val);
        self.generation += 1;
    }

    /// THE TAMPER: the incumbent shape — a write-path "clear" that
    /// empties only the arrays the writer can name (its own). The
    /// epoch never moves; thread B is unreachable.
    fn update_sweep_only(&mut self, own: &mut R1ThreadCache, name: &str, val: i64) {
        self.global.insert(name.to_string(), val);
        own.values.clear(); // the calling thread's fast copies only
    }
}

/// the read path: epoch check at entry (adopt + invalidate fast copies,
/// back-dict-shaped values only — the scoped layer survives), then the
/// normal read refills.
fn r1_get(world: &R1World, cache: &mut R1ThreadCache, name: &str) -> i64 {
    if cache.generation != world.generation {
        cache.generation = world.generation;
        cache.values.clear();
    }
    if let Some(v) = cache.scoped.get(name) {
        return *v;
    }
    if let Some(v) = cache.values.get(name) {
        return *v;
    }
    let v = world.global.get(name).copied().unwrap_or(-1);
    cache.values.insert(name.to_string(), v);
    v
}

fn f554_r1a() {
    let mut world = R1World::default();
    world.update("mode", 1);
    let mut main_t = R1ThreadCache::new();
    let mut b_t = R1ThreadCache::new();

    // Both threads read the key: both take fast copies at gen 1.
    let _ = r1_get(&world, &mut main_t, "mode");
    let b_first = r1_get(&world, &mut b_t, "mode");
    report(
        "f554_r1a_initial_read_1",
        b_first == 1,
        "the initial value reads 1 on both threads",
    );

    // The writer updates. The EPOCH moves; thread B's copies do not.
    world.update("mode", 2);
    report(
        "f554_r1a_epoch_moved_not_propagated",
        b_t.generation != world.generation,
        "a write reaches nothing but the table + the epoch",
    );

    // THE LAW: B's NEXT read self-invalidates and returns the new value.
    let b_after = r1_get(&world, &mut b_t, "mode");
    report(
        "f554_r1a_next_read_sees_new_value",
        b_after == 2,
        "lazy reach: the stale copy dies at B's own next read",
    );
    report(
        "f554_r1a_generation_adopted",
        b_t.generation == world.generation,
        "the refresh adopts the new generation once",
    );

    // THE TAMPER: the sweep-only write never bumps the epoch — B's copy
    // is unreachable from the writer, so B keeps serving the stale value
    // forever. This is the defect the rule fixes.
    let mut stale_world = R1World::default();
    stale_world.update("mode", 1);
    let mut main_s = R1ThreadCache::new();
    let mut b_s = R1ThreadCache::new();
    let _ = r1_get(&stale_world, &mut main_s, "mode");
    let _ = r1_get(&stale_world, &mut b_s, "mode");
    stale_world.update_sweep_only(&mut main_s, "mode", 9);
    report(
        "f554_r1a_sweep_only_tamper_stale_forever",
        r1_get(&stale_world, &mut b_s, "mode") == 1,
        "the writer-side clear cannot reach B: B serves the stale 1 forever",
    );

    // THE SCOPED-WINS CLAUSE: a scoped override on B survives a foreign
    // update (only the fast copies die at the epoch check).
    b_t.scoped.insert("mode".to_string(), 5);
    let mut world2 = R1World::default();
    world2.update("mode", 1);
    b_t.generation = 0; // force a refresh on next read
    report(
        "f554_r1a_scoped_wins_over_foreign_update",
        r1_get(&world2, &mut b_t, "mode") == 5,
        "the back-dict-only clear: the authored scoped value survives",
    );

    // No-notification honesty: the model has no channel — the only way
    // B learns of the write is its own read (already asserted above).
}

// ── R2: stratified rate denominators by reach cohort ─────────────────

#[derive(Default)]
struct R2Stats {
    /// draft ATTEMPTS (the position-0 cohort; the global denominators)
    num_drafts: u64,
    /// total draft TOKENS — the per-pos vector's grand total
    num_draft_tokens: u64,
    drafted_per_pos: [u64; 8],
    accepted_per_pos: [u64; 8],
}

impl R2Stats {
    /// a draft of length n counts n tokens, one at each of 0..n-1.
    fn log_step(&mut self, drafted: usize, accepted: usize) {
        self.num_drafts += 1;
        self.num_draft_tokens += drafted as u64;
        for slot in self.drafted_per_pos.iter_mut().take(drafted.min(8)) {
            *slot += 1;
        }
        for slot in self
            .accepted_per_pos
            .iter_mut()
            .take(accepted.min(drafted).min(8))
        {
            *slot += 1;
        }
    }

    /// THE OLD FORM (the tamper): one denominator — the draft count,
    /// the position-0 cohort — for every position.
    fn rates_global_denominator(&self) -> [f64; 8] {
        let mut rates = [0.0; 8];
        for (i, slot) in rates.iter_mut().enumerate() {
            *slot = self.accepted_per_pos[i] as f64 / self.num_drafts.max(1) as f64;
        }
        rates
    }

    /// THE LAW: divide by the reach cohort; unreached = None (NaN's
    /// typed stand-in — absence, never a fabricated 0).
    fn rates_by_reach(&self) -> [Option<f64>; 8] {
        let mut rates = [None; 8];
        for (i, slot) in rates.iter_mut().enumerate() {
            if self.drafted_per_pos[i] > 0 {
                *slot = Some(
                    self.accepted_per_pos[i] as f64 / self.drafted_per_pos[i] as f64,
                );
            }
        }
        rates
    }

    /// the well-formedness witness the e2e pins: the per-position
    /// vector splits the TOKEN total, and drafted >= accepted per pos.
    fn well_formed(&self) -> bool {
        let total: u64 = self.drafted_per_pos.iter().sum();
        total == self.num_draft_tokens
            && self
                .drafted_per_pos
                .iter()
                .zip(self.accepted_per_pos.iter())
                .all(|(d, a)| d >= a)
    }
}

fn f554_r2a() {
    // The reader sheet's own parametrized case: drafts [(3,2),(1,1)] and
    // [(1,1),(1,0)] — short drafts thin the population with depth.
    let mut s = R2Stats::default();
    s.log_step(3, 2);
    s.log_step(1, 1);
    s.log_step(1, 1);
    s.log_step(1, 0);

    report(
        "f554_r2a_well_formed",
        s.well_formed(),
        "sum(per_pos) == total and drafted >= accepted at every position",
    );

    let reach = s.rates_by_reach();
    // pos 0: all 4 drafts reached; accepted 3/4. pos 1: reached 3 (the
    // length-3 draft + the two length-1s count at 0 only — wait: a
    // draft of length 1 counts at position 0 ONLY. Reach at pos 1 is
    // the length-3 draft alone... recompute: lengths are 3,1,1,1 →
    // reach = [4, 1, 1→no] hmm: length-3 counts at 0,1,2. Lengths 1
    // count at 0. So reach = pos0:4, pos1:1, pos2:1, pos3+:0.
    report(
        "f554_r2a_reach_census_by_length",
        s.drafted_per_pos == [4, 1, 1, 0, 0, 0, 0, 0],
        "a draft of length n counts at 0..n-1 and no others",
    );
    // accepted: (3,2)→pos0,pos1; (1,1)→pos0; (1,1)→pos0; (1,0)→none.
    report(
        "f554_r2a_accepted_never_past_draft",
        s.accepted_per_pos == [3, 1, 0, 0, 0, 0, 0, 0],
        "accepted tokens stop at the draft's own length",
    );
    // THE LAW: pos 1 reads 1/1 = 1.0 over the reach cohort (1 draft
    // reached, 1 accepted); pos 2 reads 0/1 = 0.0 (measured — one draft
    // reached and its token was rejected); pos 3+ are ABSENT.
    match (reach[1], reach[2], reach[3]) {
        (Some(r1), Some(r2), None) => {
            report("f554_r2a_pos1_true_rate", r1 == 1.0, "1/1 over the reach cohort");
            report(
                "f554_r2a_pos2_measured_zero_is_real",
                r2 == 0.0,
                "a reached-and-rejected stratum IS a measured 0 — distinct from absence",
            );
            report(
                "f554_r2a_unreached_is_absent_not_zero",
                true,
                "no draft reached position 3 → NaN/absent, never a fabricated 0",
            );
        }
        _ => report(
            "f554_r2a_reach_shape",
            false,
            "the reach-cohort shape is wrong (an absent stratum read as present)",
        ),
    }

    // THE TAMPER: the global denominator reads pos 1 as 1/4 = 0.25 and
    // pos 2 as 0/4 — both under-reports of the truth (1.0 and a
    // measured 0.0 over their own cohorts).
    let old = s.rates_global_denominator();
    report(
        "f554_r2a_global_denominator_underreports_depth",
        old[1] < 1.0 && old[2] == 0.0,
        "the draft-count denominator dilutes every deeper stratum",
    );
    let r1_true = reach[1].unwrap_or(f64::NAN);
    report(
        "f554_r2a_cohort_rate_beats_global_at_depth",
        r1_true > old[1],
        "the reach-cohort rate at pos 1 (1.0) exceeds the global-denominator rate (0.25)",
    );

    // THE GLOBAL MEAN STAYS GLOBAL: mean accepted length = 1 +
    // accepted/drafts = 1 + 4/4 = 2.0 — the draft-ATTEMPT denominator
    // by design (the fix re-points only the per-position consumers).
    let accepted_total: u64 = s.accepted_per_pos.iter().sum();
    let mean_len = 1.0 + accepted_total as f64 / s.num_drafts as f64;
    report(
        "f554_r2a_global_mean_untouched",
        (mean_len - 2.0).abs() < 1e-9,
        "1 + 4/4 = 2.0 over the draft-ATTEMPT denominator — the global means keep num_drafts_total",
    );
}

// ── R3: snapshot under the coarse lock, slow work per-instance ───────

use std::sync::Arc;
use std::sync::Mutex;
use std::time::{Duration, Instant};

struct R3Set {
    size: Mutex<usize>,
}

struct R3Sets {
    sets: Vec<Arc<R3Set>>,
    mtx: Mutex<()>,
}

impl R3Sets {
    /// the snapshot: cheap, bounded, under the coarse lock.
    fn snapshot_nonempty(&self) -> Vec<Arc<R3Set>> {
        let _g = self.mtx.lock().unwrap();
        self.sets
            .iter()
            .filter(|s| *s.size.lock().unwrap() != 0)
            .cloned()
            .collect()
    }
}

/// the slow call — modeled with a real (short) sleep so the lock
/// accounting is wall-clock honest, not simulated.
fn r3_slow_call(s: &R3Set) {
    let _guard = s.size.lock().unwrap();
    std::thread::sleep(Duration::from_millis(8));
}

/// THE FIXED SHAPE: snapshot → unlock → per-instance slow work.
fn r3_refresh(sets: &R3Sets) -> Duration {
    let snapshot = sets.snapshot_nonempty(); // coarse lock released here
    let t0 = Instant::now();
    for s in &snapshot {
        r3_slow_call(s); // per-instance lock inside
    }
    t0.elapsed()
}

/// THE TAMPER: the whole sweep under the coarse lock — the shape the
/// rule refuses.
fn r3_refresh_wedged(sets: &R3Sets) -> Duration {
    let _g = sets.mtx.lock().unwrap();
    let t0 = Instant::now();
    for s in &sets.sets {
        let _inner = s.size.lock().unwrap();
        std::thread::sleep(Duration::from_millis(8));
    }
    t0.elapsed()
}

fn f554_r3a() {
    let world: R3Sets = R3Sets {
        sets: vec![
            Arc::new(R3Set { size: Mutex::new(10) }),
            Arc::new(R3Set { size: Mutex::new(0) }),
            Arc::new(R3Set { size: Mutex::new(7) }),
        ],
        mtx: Mutex::new(()),
    };

    // THE SNAPSHOT FILTER: only non-empty sets enter the work set.
    let snap = world.snapshot_nonempty();
    report(
        "f554_r3a_snapshot_filters_nonempty",
        snap.len() == 2,
        "the empty set is skipped — same filter as the source",
    );

    // THE LIVENESS LAW: an unrelated insert arriving MID-SWEEP waits
    // only for the snapshot (cheap), never for a slow per-set call.
    // Measured with real threads on the real locks.
    let w = Arc::new(R3Sets {
        sets: (0..3).map(|_| Arc::new(R3Set { size: Mutex::new(5) })).collect(),
        mtx: Mutex::new(()),
    });
    let w2 = Arc::clone(&w);
    let handle = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(2)); // land mid-sweep
        let t0 = Instant::now();
        let _g = w2.mtx.lock().unwrap();
        t0.elapsed()
    });
    let swept = r3_refresh(&w);
    let insert_wait = handle.join().unwrap();
    report(
        "f554_r3a_insert_waits_snapshot_not_sweep",
        insert_wait < swept,
        "the coarse lock frees for the slow work: insert wait < sweep wall",
    );

    // THE PER-INSTANCE TIER: a change to set 1 does not wait for set 0's
    // slow call (its own mutex is free).
    let w3 = Arc::new(R3Sets {
        sets: (0..2).map(|_| Arc::new(R3Set { size: Mutex::new(5) })).collect(),
        mtx: Mutex::new(()),
    });
    let set1 = Arc::clone(&w3.sets[1]);
    let handle = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(2)); // land inside set 0's slow call
        let t0 = Instant::now();
        let _g = set1.size.lock().unwrap();
        t0.elapsed()
    });
    let _ = r3_refresh(&w3);
    let set1_wait = handle.join().unwrap();
    report(
        "f554_r3a_other_set_usable_during_slow_call",
        set1_wait < Duration::from_millis(8),
        "only a change to THAT ONE SET waits for its slow call",
    );

    // THE OWNERSHIP ARM: snapshot members stay usable past the unlock
    // even when the registry itself moves — the shared handles keep the
    // SetInners alive independent of the coarse guard's lifetime.
    let snap_owned = world.snapshot_nonempty();
    let world_sets_snapshot = world.sets.len();
    let mut world = world; // move the registry away; the snapshot holds
    world.sets.clear();
    report(
        "f554_r3a_snapshot_survives_registry_move",
        snap_owned.len() == 2
            && snap_owned.iter().all(|s| *s.size.lock().unwrap() == 10 || *s.size.lock().unwrap() == 7)
            && world_sets_snapshot == 3,
        "the shared handles keep snapshot members alive past the unlock",
    );

    // THE TAMPER: the wedged shape — the unrelated insert waits for the
    // WHOLE sweep (every slow call) instead of the snapshot alone.
    let w4 = Arc::new(R3Sets {
        sets: (0..3).map(|_| Arc::new(R3Set { size: Mutex::new(5) })).collect(),
        mtx: Mutex::new(()),
    });
    let w4b = Arc::clone(&w4);
    let handle = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(2));
        let t0 = Instant::now();
        let _g = w4b.mtx.lock().unwrap();
        t0.elapsed()
    });
    let wedged = r3_refresh_wedged(&w4);
    let wedged_wait = handle.join().unwrap();
    // robust against scheduler jitter: the insert landed ~2 ms into a
    // ~24 ms sweep, so it MUST wait past one full slow call (8 ms) —
    // the fixed shape's insert waited less than the sweep wall instead.
    report(
        "f554_r3a_wedged_tamper_blocks_insert",
        wedged >= Duration::from_millis(24)
            && wedged_wait > Duration::from_millis(8),
        "the whole-sweep-under-coarse-lock shape holds the insert past one full slow call",
    );
}

fn main() {
    f554_r1a();
    f554_r2a();
    f554_r3a();

    let runs = RUNS.load(Ordering::SeqCst);
    let failures = FAILURES.load(Ordering::SeqCst);
    println!("b554: {runs} runs, {failures} failures");
    if failures > 0 {
        exit(1);
    }
    exit(0);
}
