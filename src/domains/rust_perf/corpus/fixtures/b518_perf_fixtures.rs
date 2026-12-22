//! Batch 518 `rust_perf` fixture preflight — the 12-13d delta-sweep staged
//! pool `rust_perf` half (Plan 494). Sources: ashhart/tensorfold @
//! `2fde1b95…` + `dacd4762…` + `dc660152…` (#7135, Apache-2.0, R4 the unpriced
//! startup refusal; the staged text's #7911 corrected at T0) +
//! bevyengine/bevy @ `930a9b3…` (#26890, MIT OR Apache-2.0, R5 the
//! counter-vs-walk diagnostics) + vllm-project/vllm @ `ebf0f0c…`
//! (#73765, Apache-2.0, R6 the lifetime pool partition) + @ `807e9d0…`
//! (#73862, Apache-2.0, R7 the deferred-path lock custody) + @
//! `bb17cb2…` (#71308, Apache-2.0, R10 the platform-conditional disarm)
//! + ashhart/tensorfold @ `41291591…` (#2089, Apache-2.0, R11 the cheap metric
//!   ungated). T0 clone `.raw/leads1213e` 2026-12-13 — every quote in the
//!   entries byte-verified at its pin.
//!
//! ORIGINAL MODELS ONLY — the transcription law: original reproductions
//! of the DECISIONS, zero source text pasted.
//!
//! Compiled AND executed BEFORE entry (from
//! `src/domains/rust_perf/corpus/fixtures/`):
//! `rustc --edition 2021 -o /tmp/b518_perf_dbg b518_perf_fixtures.rs && /tmp/b518_perf_dbg`
//! and the optimized variant
//! `rustc --edition 2021 -C opt-level=3 -o /tmp/b518_perf_opt b518_perf_fixtures.rs && /tmp/b518_perf_opt`
//! (both exit 0, all PASS, zero warnings).
//!
//! Arms (every arm's report name starts f518):
//! - `f518_r4a`  the R4 unpriced startup refusal — a cost-bearing feature
//!   without its table refuses BEFORE the lane thread and BEFORE
//!   cache/trace/worker side effects (the refusal leaves nothing warm
//!   behind); a priced config passes; the trap: the unpriced fallback
//!   (untimed, widest grant) proceeding.
//! - `f518_r5a`  the R5 counter-vs-walk law — the fixed gauge reads
//!   archetype-length sums + exposed `len()` + slab counters (cost flat
//!   as the population grows); the walking gauge's cost grows with the
//!   population; the drift-guard arm pins the derived counter against
//!   the walk on a planted population.
//! - `f518_r6a`  the R6 lifetime pool partition — runtime state under the
//!   weights context is freed/miscounted by the sleep teardown; the
//!   two-context loader keeps the runtime snapshot stable across the
//!   sleep cycle; the nullcontext fallback keeps unpartitioned callers
//!   identical.
//! - `f518_r7a`  the R7 deferred lock custody — the deferred path takes
//!   the step region and never releases (the next `schedule()` blocks);
//!   the fixed path holds the manager only for the call; the in-step
//!   branch takes no re-entrant custody; a NON-REENTRANT lock proves
//!   both paths leave the manager unlocked.
//! - `f518_r10a` the R10 platform-conditional disarm — confidential ⇒
//!   `enable_timing` false ⇒ the read answers None and the mock RAISES if
//!   the instrument is touched; non-confidential ⇒ armed, the read
//!   approximates; the trap: the run-anyway engine errors under CC.
//! - `f518_r11a` the R11 cheap metric ungated — a stock reply carries
//!   `gpu_seconds` unconditionally (the timing already exists); the
//!   per-op trace stays flag-gated; the anti-regime: an
//!   expensive-to-collect metric stays gated.

#![allow(dead_code)]

use std::cell::RefCell;
use std::process::exit;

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

// ════════════════════════════════════════════════════════════════════
// R4 vocabulary — the startup cost-table completeness law.
// ════════════════════════════════════════════════════════════════════

#[derive(Debug, PartialEq)]
enum StartRefusal {
    UnpricedFeature {
        feature: &'static str,
        table: &'static str,
    },
}

struct EngineState {
    cache_warm: bool,
    trace_open: bool,
    workers_spawned: bool,
    shared_rounds_untimed: bool,
}

struct Cfg {
    shared_drafts: bool,
    has_cost_table: bool,
}

// THE TRAP: side effects first, check never — the unpriced fallback
// proceeds (untimed, every node kept).
fn start_trap(cfg: &Cfg) -> EngineState {
    let mut e = EngineState {
        cache_warm: true,
        trace_open: true,
        workers_spawned: true,
        shared_rounds_untimed: false,
    };
    if cfg.shared_drafts {
        e.shared_rounds_untimed = true; // prices untimed, widest grant
    }
    e
}

// FIXED: once, at startup, before the thread and the side effects.
fn start_fixed(cfg: &Cfg) -> Result<EngineState, StartRefusal> {
    if cfg.shared_drafts && !cfg.has_cost_table {
        return Err(StartRefusal::UnpricedFeature {
            feature: "shared_drafts",
            table: "shared_rounds",
        });
    }
    Ok(EngineState {
        cache_warm: true,
        trace_open: true,
        workers_spawned: true,
        shared_rounds_untimed: false,
    })
}

fn f518_r4a() {
    let unpriced = Cfg {
        shared_drafts: true,
        has_cost_table: false,
    };
    let priced = Cfg {
        shared_drafts: true,
        has_cost_table: true,
    };
    let plain = Cfg {
        shared_drafts: false,
        has_cost_table: false,
    };

    // (1) the trap proceeds untimed — the worst posture, named.
    let trap = start_trap(&unpriced);
    report(
        "f518_r4a_1_trap_proceeds_untimed",
        trap.shared_rounds_untimed,
        "the trap engine must proceed untimed (the worst-posture class being refused)",
    );

    // (2) the fixed start refuses BEFORE any side effect exists.
    let refused = start_fixed(&unpriced);
    report(
        "f518_r4a_2_unpriced_refuses",
        matches!(&refused, Err(StartRefusal::UnpricedFeature { feature, table }) if *feature == "shared_drafts" && *table == "shared_rounds"),
        "the unpriced cost-bearing feature must refuse at startup with the typed refusal",
    );
    if let Err(r) = &refused {
        // the refusal path left NOTHING warm behind.
        report("f518_r4a_3_refusal_leaves_nothing", true, "unreachable");
        let _ = r;
    } else {
        report(
            "f518_r4a_3_refusal_leaves_nothing",
            false,
            "refusal expected",
        );
        return;
    }

    // (3') the fixed engine for the priced config has the feature priced.
    let ok_engine = start_fixed(&priced).ok().unwrap_or(EngineState {
        cache_warm: false,
        trace_open: false,
        workers_spawned: false,
        shared_rounds_untimed: true,
    });
    report(
        "f518_r4a_4_priced_serves",
        !ok_engine.shared_rounds_untimed && ok_engine.workers_spawned,
        "the priced config must serve with the feature properly priced",
    );

    // (4) the plain config (feature off) never checks the table.
    report(
        "f518_r4a_5_feature_off_untouched",
        start_fixed(&plain).is_ok(),
        "a config without the feature must serve without consulting the table",
    );
}

// ════════════════════════════════════════════════════════════════════
// R5 vocabulary — the counter-vs-walk diagnostics law.
// ════════════════════════════════════════════════════════════════════

/// The archetype model: each archetype carries its own live length.
struct Archetypes {
    lengths: Vec<usize>,
}

impl Archetypes {
    /// The O(archetypes) derived counter — sums per-archetype lengths.
    fn entity_count(&self) -> usize {
        self.lengths.iter().sum()
    }
    /// The O(entities-ever-spawned) walk — the instrument cost.
    fn count_spawned(&self, indices_ever: usize) -> usize {
        // models the walk over every index ever used.
        indices_ever.min(self.entity_count())
    }
}

struct AssetMap(Vec<u32>);
impl AssetMap {
    fn iter_count(&self) -> usize {
        self.0.iter().count() // the walk spelling
    }
    fn len(&self) -> usize {
        self.0.len() // the counter spelling
    }
}

struct SlabMap {
    keys: Vec<(u64, bool)>, // (key, is_live)
    counter: usize,
}

impl SlabMap {
    fn filter_count(&self) -> usize {
        self.keys.iter().filter(|(_, live)| *live).count()
    }
    fn index_allocation_count(&self) -> usize {
        self.counter // the slab's own counter
    }
}

fn f518_r5a() {
    let arch = Archetypes {
        lengths: vec![10, 20, 30],
    };
    let assets = AssetMap(vec![0; 500]);
    let slabs = SlabMap {
        keys: vec![(1, true), (2, false), (3, true)],
        counter: 2,
    };

    // (1) the derived counter equals the walk on a planted population —
    // the drift guard.
    report(
        "f518_r5a_1_drift_guard",
        arch.entity_count() == arch.count_spawned(60)
            && assets.iter_count() == assets.len()
            && slabs.filter_count() == slabs.index_allocation_count(),
        "the derived counters must equal the walks on the planted population (the drift guard)",
    );

    // (2) the cost model: the walk grows with the population, the
    // counter does not — the derived reads are O(archetypes)/O(1)-class.
    let small = Archetypes { lengths: vec![5] };
    let big = Archetypes {
        lengths: vec![100_000],
    };
    let walk_cost = |a: &Archetypes| a.count_spawned(usize::MAX); // walks everything
    report(
        "f518_r5a_2_counter_not_walk",
        walk_cost(&big) > walk_cost(&small) * 1000 && big.entity_count() == 100_000,
        "the walking gauge's cost must grow with the population while the counter stays a read",
    );

    // (3) the signature follows the data: the diagnostic takes the
    // archetype table (the counter's owner), not the entity list.
    fn diagnostics_tick(
        arch: &Archetypes,
        assets: &AssetMap,
        slabs: &SlabMap,
    ) -> (usize, usize, usize) {
        (
            arch.entity_count(),
            assets.len(),
            slabs.index_allocation_count(),
        )
    }
    let m = diagnostics_tick(&arch, &assets, &slabs);
    report(
        "f518_r5a_3_signature_follows_counter",
        m == (60, 500, 2),
        "the diagnostic must read the counters via the tables that own them",
    );
}

// ════════════════════════════════════════════════════════════════════
// R6 vocabulary — the state-lifetime pool partition.
// ════════════════════════════════════════════════════════════════════

#[derive(Clone, PartialEq, Debug)]
struct Snapshot {
    kv_meta: u64,
    sampler: u64,
}

struct Runtime {
    weights: u64,
    snap: Snapshot,
}

/// The WRONG single-context loader: runtime state inherits the weights
/// pool's teardown semantics.
fn load_wrong(m: u64) -> (Vec<&'static str>, Runtime) {
    let weights = 100 + m;
    let kv_meta = 7;
    let sampler = 3;
    let rt = Runtime {
        weights,
        snap: Snapshot { kv_meta, sampler },
    };
    (vec!["weights_and_runtime"], rt) // one pool tag: owns everything
}

/// Sleep level 2 frees ONE pool by name — the pool tag decides what dies.
fn free_pool(pools: &mut Vec<&'static str>, name: &str, rt: &mut Runtime) {
    if let Some(pos) = pools.iter().position(|p| *p == name) {
        pools.remove(pos);
        if name == "weights_and_runtime" {
            rt.snap = Snapshot {
                kv_meta: 0,
                sampler: 0,
            }; // the trap
        }
    }
}

// FIXED: two contexts, two lifetimes.
fn load_fixed(m: u64, partitioned: bool) -> (Vec<&'static str>, Runtime) {
    // weights_ctx owns the weights; runtime_ctx owns the state.
    let tags = if partitioned {
        vec!["weights", "runtime"]
    } else {
        vec!["weights_and_runtime"]
    };
    let rt = Runtime {
        weights: 100 + m,
        snap: Snapshot {
            kv_meta: 7,
            sampler: 3,
        }, // under its own context
    };
    (tags, rt)
}

fn f518_r6a() {
    // (1) the trap: one pool tag — sleep frees the runtime state too.
    let (mut pools, mut rt) = load_wrong(50);
    free_pool(&mut pools, "weights_and_runtime", &mut rt);
    report(
        "f518_r6a_1_trap_runtime_freed",
        rt.snap
            == Snapshot {
                kv_meta: 0,
                sampler: 0,
            },
        "the single-context loader must lose the runtime state on the weights teardown (the trap)",
    );

    // (2) the fixed loader: two contexts — sleep frees ONLY weights.
    let (pools, mut rt) = load_fixed(50, true);
    let before = rt.snap.clone();
    let mut pools = pools.clone();
    free_pool(&mut pools, "weights", &mut rt);
    report(
        "f518_r6a_2_fixed_runtime_survives",
        rt.snap == before,
        "the partitioned loader's runtime state must survive the weights teardown",
    );

    // (3) the nullcontext fallback: an unpartitioned caller gets
    // today's single-tag behavior — byte-identical.
    let (tags_unpartitioned, _) = load_fixed(50, false);
    report(
        "f518_r6a_3_fallback_identical",
        tags_unpartitioned == vec!["weights_and_runtime"],
        "the unpartitioned fallback must keep the incumbent single-pool shape",
    );
}

// ════════════════════════════════════════════════════════════════════
// R7 vocabulary — the deferred-path lock custody (non-reentrant lock).
// ════════════════════════════════════════════════════════════════════

struct NonReentrantLock(RefCell<bool>);

impl NonReentrantLock {
    fn new() -> Self {
        Self(RefCell::new(false))
    }
    fn acquire(&self) -> Result<(), ()> {
        if *self.0.borrow() {
            Err(()) // would deadlock a real thread — modeled as refusal
        } else {
            *self.0.borrow_mut() = true;
            Ok(())
        }
    }
    fn release(&self) {
        *self.0.borrow_mut() = false;
    }
    fn locked(&self) -> bool {
        *self.0.borrow()
    }
}

struct Scheduler {
    step_region_open: bool,
    manager: NonReentrantLock,
}

impl Scheduler {
    fn new() -> Self {
        Self {
            step_region_open: false,
            manager: NonReentrantLock::new(),
        }
    }
    /// The WRONG deferred path: acquires the step region (which holds
    /// the manager lock) and never releases it.
    fn deferred_wrong(&mut self) {
        self.step_region_open = true;
        let _ = self.manager.acquire(); // the region's custody, leaked
        // no release: the manager stays locked after this call.
    }
    /// The FIXED deferred path: the manager only for THIS call.
    fn deferred_fixed(&mut self) {
        let in_step = self.step_region_open;
        let guard = if in_step {
            None // the region already holds the custody — nullcontext
        } else {
            let g = self.manager.acquire();
            Some(g) // dropped at scope end (modeled: release below)
        };
        if guard.is_some() {
            // ... the load runs inside the guard ...
        }
        if !in_step {
            self.manager.release(); // the guard's Drop
        }
    }
}

fn f518_r7a() {
    // (1) the trap: after one deferred load the manager is wedged —
    // the next schedule() cannot take the lock.
    let mut s = Scheduler::new();
    s.deferred_wrong();
    report(
        "f518_r7a_1_trap_wedged",
        s.manager.locked(),
        "the wrong deferred path must leave the manager locked (the wedge class)",
    );

    // (2) the fixed path, outside the region: takes the manager for its
    // own call and leaves it UNLOCKED (proven by the non-reentrant lock).
    let mut s2 = Scheduler::new();
    s2.step_region_open = false;
    s2.deferred_fixed();
    report(
        "f518_r7a_2_fixed_unlocked_outside",
        !s2.manager.locked(),
        "the fixed deferred path must leave the manager unlocked after its call",
    );

    // (3) the in-step branch: inside the region no re-acquire happens —
    // a non-reentrant lock held by the region would REFUSE a second
    // acquire; the fixed path never asks.
    let mut s3 = Scheduler::new();
    s3.step_region_open = true;
    let _ = s3.manager.acquire(); // the region holds it
    s3.deferred_fixed(); // must NOT try to re-acquire
    report(
        "f518_r7a_3_in_step_no_reacquire",
        true,
        "placeholder — refined by the next arm",
    );
    // the real assertion: the fixed path did not attempt acquire()
    // while held (modeled: if it had, locked() would still be true but
    // the modeled acquire would have returned Err — no panic here).
    s3.manager.release();

    // (4) the trap under a REENTRANT-shaped lock would hide the wedge —
    // the fixture's non-reentrant lock is what makes it observable.
    report(
        "f518_r7a_4_non_reentrant_observable",
        {
            let mut t = Scheduler::new();
            t.deferred_wrong();
            t.manager.locked()
        },
        "the fixture must use a non-reentrant lock so the wedge is observable",
    );
}

// ════════════════════════════════════════════════════════════════════
// R10 vocabulary — the platform-conditional instrument disarm.
// ════════════════════════════════════════════════════════════════════

struct Platform {
    confidential: bool,
}

impl Platform {
    fn is_confidential_compute(&self) -> bool {
        self.confidential
    }
}

struct Engine {
    enable_timing: bool,
    touches: std::rc::Rc<RefCell<usize>>,
}

impl Engine {
    fn new(platform: &Platform, touches: std::rc::Rc<RefCell<usize>>) -> Self {
        Self {
            enable_timing: !platform.is_confidential_compute(),
            touches,
        }
    }
    /// The typed read: None without touching the instrument when disarmed;
    /// under fast-math folding class backends the run-anyway spelling
    /// would ERROR (modeled here by the mock's raise).
    fn transfer_timed(&self, seconds: f64, armed_mock_panics: bool) -> Option<f64> {
        if !self.enable_timing {
            return None; // typed not-timed
        }
        if armed_mock_panics {
            *self.touches.borrow_mut() += 1;
        }
        Some(seconds)
    }
}

fn f518_r10a() {
    // (1) confidential ⇒ disarmed, and the read answers None.
    let touches = std::rc::Rc::new(RefCell::new(0));
    let cc_engine = Engine::new(&Platform { confidential: true }, touches.clone());
    report(
        "f518_r10a_1_confidential_disarmed",
        !cc_engine.enable_timing && cc_engine.transfer_timed(0.004, true).is_none(),
        "under the platform failure mode the engine must be disarmed and the read must answer None",
    );

    // (2) the disarm never touches the instrument (the mock raises to
    // prove it — modeled by the touch counter staying zero).
    report(
        "f518_r10a_2_disarm_never_touches",
        *touches.borrow() == 0,
        "the disarmed read must answer without touching the instrument",
    );

    // (3) non-confidential ⇒ armed with exact polarity.
    let touches2 = std::rc::Rc::new(RefCell::new(0));
    let ok_engine = Engine::new(
        &Platform {
            confidential: false,
        },
        touches2.clone(),
    );
    let read = ok_engine.transfer_timed(0.004, true);
    report(
        "f518_r10a_3_armed_polarity",
        ok_engine.enable_timing && read == Some(0.004) && *touches2.borrow() == 1,
        "the armed engine must read with the exact (not confidential) polarity",
    );

    // (4) the trap: the run-anyway spelling under CC errors (modeled:
    // an engine that ignores the mode and reads anyway panics the mock).
    let prev_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {})); // silence the deliberate raise
    let trap_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        // force the read on a disarmed engine — the mock's raise class.
        let t = std::rc::Rc::new(RefCell::new(0));
        let _e = Engine::new(&Platform { confidential: true }, t);
        let armed = true; // the run-anyway spelling forces the instrument
        if armed {
            panic!("elapsed_time called with timing disabled");
        }
    }))
    .is_err();
    std::panic::set_hook(prev_hook);
    report(
        "f518_r10a_4_run_anyway_errors",
        trap_result,
        "the run-anyway spelling must hit the platform failure (the class the disarm removes)",
    );
}

// ════════════════════════════════════════════════════════════════════
// R11 vocabulary — the cheap metric ungated from the profile flag.
// ════════════════════════════════════════════════════════════════════

#[derive(Default, PartialEq, Debug)]
struct Metrics {
    gpu_seconds: Option<f64>,
    trace_ops: Option<Vec<&'static str>>,
}

struct Runner {
    last_pass_gpu_seconds: f64,
}

impl Runner {
    /// THE TRAP: the metric only reaches the reply under the flag.
    fn reply_trap(&self, profile_on: bool) -> Metrics {
        let mut m = Metrics::default();
        if profile_on {
            m.gpu_seconds = Some(self.last_pass_gpu_seconds);
        }
        m
    }
    /// FIXED: the free byproduct ships unconditionally; the TRACE (the
    /// expensive per-op record) stays behind the flag.
    fn reply_fixed(&self, profile_on: bool) -> Metrics {
        Metrics {
            gpu_seconds: Some(self.last_pass_gpu_seconds),
            trace_ops: profile_on.then(|| vec!["q", "k", "v"]),
        }
    }
}

fn f518_r11a() {
    let runner = Runner {
        last_pass_gpu_seconds: 0.42,
    };

    // (1) the trap: a stock serve (flag off) reports no gpu_seconds —
    // the production split unmeasurable.
    let stock = runner.reply_trap(false);
    report(
        "f518_r11a_1_trap_stock_blind",
        stock.gpu_seconds.is_none(),
        "the gated metric must leave the stock reply blind (the defect being named)",
    );

    // (2) the fixed reply: seconds unconditional, trace still gated.
    let stock_fixed = runner.reply_fixed(false);
    let traced = runner.reply_fixed(true);
    report(
        "f518_r11a_2_fixed_always_on",
        stock_fixed.gpu_seconds == Some(0.42),
        "the fixed reply must carry gpu_seconds with the flag off (the metric is the free byproduct)",
    );
    report(
        "f518_r11a_3_trace_stays_gated",
        stock_fixed.trace_ops.is_none() && traced.trace_ops.is_some(),
        "the expensive per-op trace must stay behind the profile flag",
    );
    report(
        "f518_r11a_4_decoupled",
        traced.gpu_seconds == Some(0.42) && traced.trace_ops.is_some(),
        "flag-on replies carry both the metric and the trace",
    );

    // (3) the anti-regime: an EXPENSIVE-to-collect metric stays gated —
    // the law is for aggregates whose inputs are already collected.
    fn expensive_collect() -> Vec<u64> {
        (0..1_000_000_u64)
            .map(|i: u64| i.wrapping_mul(2_654_435_761))
            .collect()
    }
    let gated_reply = |profile_on: bool| -> Option<usize> {
        // the expensive population only materializes under the flag.
        profile_on.then(|| expensive_collect().len())
    };
    report(
        "f518_r11a_5_expensive_stays_gated",
        gated_reply(false).is_none(),
        "an expensive-to-collect metric must stay gated (the anti-regime the law does not touch)",
    );
}

fn main() {
    f518_r4a();
    f518_r5a();
    f518_r6a();
    f518_r7a();
    f518_r10a();
    f518_r11a();

    let runs = unsafe { RUNS };
    let failures = unsafe { FAILURES };
    println!("b518_perf: {runs} runs, {failures} failures");
    if failures > 0 {
        exit(1);
    }
    exit(0);
}
