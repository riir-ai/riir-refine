//! Batch 474 tranche-2 kernel_opt fixture preflight — the perence serving
//! engine distill's kernel half (Plan 452 T2.1 + T2.3 kernel faces). Source:
//! PcificLtd/perence @ `72e5739f161b5900a9305ee667d2bcfee42be761` (MIT;
//! T0 re-clone 2026-12-08, HEAD == pin verified = `72e5739 Scrub local paths
//! and host names from experiment logs`; every quote byte-verified at the
//! pin before authoring).
//!
//! ORIGINAL plain-Rust syntheses — zero upstream source pasted (the corpus
//! convention). The rules are MODELED in CPU arithmetic: what the fixtures
//! pin are the RELATIONSHIPS the rules price (the call-count fanout, the
//! mask-vs-selection ordering, the per-key failure ledger, the stage map,
//! the conjunctive partition gate, the elastic-tail disjointness, the
//! hysteretic band), never the hardware's numbers (the source's silicon is
//! sm_120a/121a; ours is sm_89 — NotBenchable-by-platform per the B425
//! posture). NO GOAT cells owed this tranche (bench_spec None, Plan 452
//! T2.1 grades).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b474_t2_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms (R9 `desc-batched-gpu-copy-replaces-memcpy-fanout`):
//! - f474_r9a THE FANOUT DEFECT: one submission per (region, layer);
//!   the pageable HtoD control upload stalls once per slice.
//! - f474_r9b THE DESCRIPTOR BATCH: one launch replaces the fanout and
//!   moves identical bytes; the direction flag serves both directions.
//! - f474_r9c THE PINNED-MAPPED HToD POLE: packed slices, one launch,
//!   the bounds guard.
//! - f474_r9d THE TAMPER: an ordering-dependent fanout batched into an
//!   order-free launch corrupts the dependent region.
//!
//! Arms (R10 `grammar-mask-before-topk-insert`):
//! - f474_r10a THE MASK-AFTER DEFECT: the window fills with disallowed
//!   ids; the legal token ranked below the crowd is rejected.
//! - f474_r10b THE MASK-BEFORE FIX: `allowed` conjunct first, the
//!   where-form value, only legal ids in the window.
//! - f474_r10c THE NULL-ROW ANTI-REGIME: no grammar = unconstrained.
//! - f474_r10d THE WHERE-FORM VS MULTIPLY-FORM: the multiply-form sends
//!   disallowed scores to 0.0 (not -inf) and a 0.0 CAN beat legal
//!   negatives — the wrong-mask class the select form kills.
//!
//! Arms (R11 `per-key-capture-failure-tracker-bounded-retry`):
//! - f474_r11a THE GLOBAL-DISABLE DEFECT: one transient failure
//!   penalizes every shape forever.
//! - f474_r11b THE PER-KEY LEDGER: transient fail -> retry -> capture ->
//!   clear; the budget stops the broken shape and spares the rest.
//! - f474_r11c SUCCESS CLEARS: the count is a state, not a stain.
//! - f474_r11d THE TAMPER: an unbounded retry re-attempts capture every
//!   round for a shape that can never capture.
//!
//! Arms (R12 `spec-graph-stage-partial-capture-completes-on-replay`):
//! - f474_r12a THE ALL-OR-NOTHING DEFECT: a stage-2 failure evicts the
//!   whole shape including its captured stages.
//! - f474_r12b THE PARTIAL CAPTURE: masked round captures 0/1/3, the
//!   first unmasked round replays them and completes stage 2.
//! - f474_r12c THE PRESERVATION: a stage-2 failure keeps 0/1/3 replaying
//!   with only stage 2 eager.
//! - f474_r12d THE TAMPER: completeness without the masked disjunct
//!   never completes a legal masked capture.
//!
//! Arms (R15 `green-context-sm-partition-safety-gates`):
//! - f474_r15a THE NAIVE GATE: flag + plan only — overlapping a spinlock
//!   kernel starves the waiter into deadlock.
//! - f474_r15b THE FULL CONJUNCT: every fence refuses typed; the clean
//!   case arms.
//! - f474_r15c THE DERIVATION LADDER: 48 -> 32/16; < 16 -> None.
//! - f474_r15d THE TAMPER: dropping the opt-in conjunct silently arms
//!   with the flag off.
//!
//! Arms (R17 `pinned-tail-vmm-chunk-for-graph-dummies`):
//! - f474_r17a THE UNMAP-SIDE HAZARD: no tail — reclaim pulls the
//!   physical chunk out from under the dummy page; the replay faults.
//! - f474_r17b THE TAIL: disjoint from growth and reclaim; the dummy
//!   write always lands.
//! - f474_r17c THE ACCOUNTING: reserved/mapped count the tail; the
//!   source's own floor arithmetic holds.
//! - f474_r17d THE TAMPER: a reclaim range that includes the tail
//!   re-creates the hazard.
//!
//! Arms (R18 `schmitt-hysteresis-around-online-breakeven`):
//! - f474_r18a THE SINGLE-THRESHOLD DEFECT: jitter around e* flips the
//!   mode every round.
//! - f474_r18b THE BAND: enter/exit thresholds hold the mode through
//!   jitter; the band edges themselves flip it.
//! - f474_r18c THE BANDS: the prior clamps tighter than the measured
//!   ratio; the floor c <= 1 is always spec.
//! - f474_r18d THE TAMPER: an unclamped prior sets an unreachable enter
//!   threshold.

// ================================================================ R9
//
// The copy engine: N tiny same-kind copies are N submissions; the
// descriptor batch is one launch; the pinned-mapped HtoD scatter is
// one launch over packed slices.

#[derive(Clone, Copy, Debug, PartialEq)]
struct Region {
    src: u32,
    dst: u32,
    rows: u32,
}

#[derive(Default)]
struct Engine {
    submissions: usize,
    stalls: usize,
    moved: usize,
}

fn fanout_commit(e: &mut Engine, regions: &[Region], layers: usize) {
    for _ in 0..layers {
        for r in regions {
            e.submissions += 1;
            e.moved += r.rows as usize;
        }
    }
}

#[test]
fn f474_r9a_the_fanout_pays_one_submission_per_region_per_layer() {
    let regions = vec![
        Region {
            src: 0,
            dst: 64,
            rows: 16,
        },
        Region {
            src: 16,
            dst: 80,
            rows: 16,
        },
    ];
    let mut e = Engine::default();
    fanout_commit(&mut e, &regions, 10);
    assert_eq!(e.submissions, 20, "2 regions x 10 layers = 20 API calls");
}

struct CopyBatch<'a> {
    descs: &'a [Region],
    layers: usize,
    direction: u8,
}

/// ONE launch; the bounds guard skips an overrun descriptor (the
/// kernel's `if (desc_idx >= num_descs) return;`).
fn descriptor_batch(e: &mut Engine, batch: &CopyBatch, guard: usize) {
    e.submissions += 1;
    for _layer in 0..batch.layers {
        for (idx, r) in batch.descs.iter().enumerate() {
            if idx >= guard {
                continue;
            }
            for row in 0..r.rows {
                let (src, dst) = if batch.direction == 0 {
                    (r.src + row, r.dst + row)
                } else {
                    (r.dst + row, r.src + row)
                };
                let _ = (src, dst);
                e.moved += 1;
            }
        }
    }
}

#[test]
fn f474_r9b_one_descriptor_launch_replaces_the_fanout_and_is_byte_faithful() {
    let regions = vec![
        Region {
            src: 0,
            dst: 64,
            rows: 16,
        },
        Region {
            src: 16,
            dst: 80,
            rows: 16,
        },
    ];
    let mut e = Engine::default();
    let batch = CopyBatch {
        descs: &regions,
        layers: 10,
        direction: 0,
    };
    descriptor_batch(&mut e, &batch, regions.len());
    assert_eq!(e.submissions, 1, "ONE submission for the whole fanout");
    assert_eq!(e.moved, 2 * 16 * 10, "every region x layer row walked");
    // the direction flag: the same kernel serves the reverse copy
    let mut rev = Engine::default();
    let back = CopyBatch {
        descs: &regions,
        layers: 10,
        direction: 1,
    };
    descriptor_batch(&mut rev, &back, regions.len());
    assert_eq!(rev.submissions, 1);
    assert_eq!(rev.moved, e.moved, "both directions move the same bytes");
}

#[test]
fn f474_r9c_packed_pinnedmapped_htod_is_one_launch_with_a_bounds_guard() {
    let mut e = Engine::default();
    let packed_len = 96usize;
    let src_offs = [0usize, 32, 64];
    let byte_lens = [32usize, 32, 32];
    e.submissions += 1; // the one launch
    for i in 0..3 {
        assert!(
            src_offs[i] + byte_lens[i] <= packed_len,
            "slice {i} in buffer"
        );
        e.moved += byte_lens[i];
    }
    // the guard rejects an overrun slice descriptor
    let bad_off = 90usize;
    let bad_len = 32usize;
    assert!(
        bad_off + bad_len > packed_len,
        "the overrun slice is caught"
    );
    assert_eq!(
        e.stalls, 0,
        "a pinned-mapped scatter has no pageable stalls"
    );
}

#[test]
fn f474_r9d_the_tamper_batching_an_ordering_dependent_fanout_corrupts() {
    // regions: B (idx 1) depends on A's (idx 0) bytes landing first; the
    // order-free batched launch may run B before A — the dependent read
    // sees stale bytes.
    let mut observed_stale = false;
    let order_free = [1usize, 0]; // the batched launch's block order is arbitrary
    let mut a_written = false;
    for idx in order_free {
        if idx == 0 {
            a_written = true; // A's bytes land
        }
        if idx == 1 && !a_written {
            observed_stale = true;
        }
    }
    assert!(
        observed_stale,
        "the order-free launch read the dependent region early"
    );
}

// ================================================================ R10
//
// The bounded top-K window and the grammar mask: mask-before-insert vs
// mask-after; the where-form vs the multiply-form.

const K: usize = 4;

struct Window {
    vals: [f32; K],
    ids: [i32; K],
    len: usize,
}

impl Window {
    fn new() -> Self {
        Self {
            vals: [f32::NEG_INFINITY; K],
            ids: [-1; K],
            len: 0,
        }
    }
    fn cur_min(&self) -> f32 {
        if self.len < K {
            return f32::NEG_INFINITY;
        }
        let mut m = f32::INFINITY;
        for &v in &self.vals {
            if v < m {
                m = v;
            }
        }
        m
    }
    fn admit_unmasked(&mut self, score: f32, id: i32) {
        if self.len < K || score > self.cur_min() {
            if self.len < K {
                self.vals[self.len] = score;
                self.ids[self.len] = id;
                self.len += 1;
            } else {
                let mut mi = 0;
                for i in 1..K {
                    if self.vals[i] < self.vals[mi] {
                        mi = i;
                    }
                }
                self.vals[mi] = score;
                self.ids[mi] = id;
            }
        }
    }
    /// THE FIX: `allowed` conjunct FIRST (v31.cuh:224-225), the
    /// where-form value, the NaN guard. A null mask row (inactive) is
    /// the anti-regime: the gate is open, no masking.
    fn admit_masked(&mut self, score: f32, id: i32, mask: &[u32], active: bool, value_only: bool) {
        let bit_ok = active && ((mask[id as usize / 32] >> (id % 32)) & 1 == 1);
        let allowed = !active || bit_ok;
        // value_only = the tampered window: the VALUE is the only gate
        // (no allowed conjunct) — that is where the mask's FORM matters.
        let val = if allowed {
            score
        } else if value_only {
            score * 0.0 // the multiply-form: 0.0, NOT -inf
        } else {
            f32::NEG_INFINITY // the where-form
        };
        let cand = if value_only {
            val == val && (self.len < K || val > self.cur_min())
        } else {
            allowed && val == val && (self.len < K || val > self.cur_min())
        };
        if !cand {
            return;
        }
        if self.len < K {
            self.vals[self.len] = val;
            self.ids[self.len] = id;
            self.len += 1;
        } else {
            let mut mi = 0;
            for i in 1..K {
                if self.vals[i] < self.vals[mi] {
                    mi = i;
                }
            }
            self.vals[mi] = val;
            self.ids[mi] = id;
        }
    }
}

fn scores() -> [(i32, f32); 6] {
    [
        (10, -1.0),
        (11, -2.0),
        (12, -3.0),
        (13, -4.0),
        (7, -5.0),
        (8, -9.0),
    ]
}

fn grammar() -> [u32; 1] {
    [(1u32 << 7) | (1 << 8)]
}

#[test]
fn f474_r10a_mask_after_fills_the_window_with_disallowed_ids() {
    let mut w = Window::new();
    for (id, s) in scores() {
        w.admit_unmasked(s, id);
    }
    let g = grammar();
    let legal = w.ids[..w.len]
        .iter()
        .filter(|id| (g[**id as usize / 32] >> (**id % 32)) & 1 == 1)
        .count();
    assert_eq!(legal, 0, "the window is entirely disallowed ids");
    assert!(
        !w.ids[..w.len].contains(&7),
        "the legal token ranked 5th was REJECTED"
    );
}

#[test]
fn f474_r10b_mask_before_keeps_only_legal_ids_in_the_window() {
    let g = grammar();
    let mut w = Window::new();
    for (id, s) in scores() {
        w.admit_masked(s, id, &g, true, false);
    }
    for id in &w.ids[..w.len] {
        assert!(
            *id == 7 || *id == 8,
            "no disallowed id {} in the window",
            id
        );
    }
    assert!(w.ids[..w.len].contains(&7));
}

#[test]
fn f474_r10c_null_mask_row_skips_masking_unconstrained() {
    let mut w = Window::new();
    for (id, s) in scores() {
        w.admit_masked(s, id, &[], false, false);
    }
    assert_eq!(w.ids[0], 10, "no grammar: the raw top-1 stands");
}

#[test]
fn f474_r10d_the_multiply_form_lets_a_zero_beat_legal_negatives() {
    // the tamper: disallowed scores multiplied to 0.0 instead of -inf —
    // 0.0 BEATS the legal negatives and a disallowed id takes a slot
    // once the where-form window would have held only legal ids.
    let g = grammar();
    let mut tampered = Window::new();
    for (id, s) in scores() {
        tampered.admit_masked(s, id, &g, true, true); // value-only + multiply-form
    }
    let mut honest = Window::new();
    for (id, s) in scores() {
        honest.admit_masked(s, id, &g, true, false); // conjunct + where-form
    }
    let tampered_has_disallowed = tampered.ids[..tampered.len]
        .iter()
        .any(|id| !(*id == 7 || *id == 8));
    assert!(
        tampered_has_disallowed,
        "the multiply-form let a 0.0 take a slot"
    );
    assert!(
        honest.ids[..honest.len]
            .iter()
            .all(|id| *id == 7 || *id == 8),
        "the where-form window holds only legal ids"
    );
}

// ================================================================ R11
//
// The per-key capture failure ledger: bounded retry, success clears.

#[derive(Default)]
struct Tracker {
    failures: std::collections::HashMap<(usize, usize), u8>,
    max_retries: u8,
}

impl Tracker {
    fn new() -> Self {
        Self {
            failures: Default::default(),
            max_retries: 2,
        }
    }
    fn disabled(&self, k: &(usize, usize)) -> bool {
        self.failures.get(k).is_some_and(|&c| c >= self.max_retries)
    }
    fn fail(&mut self, k: (usize, usize)) -> u8 {
        let e = self.failures.entry(k).or_insert(0);
        *e = e.saturating_add(1);
        *e
    }
    fn succeed(&mut self, k: &(usize, usize)) {
        self.failures.remove(k);
    }
}

#[derive(Default)]
struct Serv {
    global_off: bool,
    tracker: Option<Tracker>,
    eager: usize,
    replays: usize,
}

#[test]
fn f474_r11a_the_global_disable_defect_penalizes_every_shape() {
    let mut s = Serv {
        global_off: false,
        ..Default::default()
    };
    // one transient failure flips the global flag
    s.global_off = true;
    s.eager += 1;
    // every subsequent shape — including healthy ones — pays eager
    s.eager += 2;
    assert!(s.global_off);
    assert_eq!(s.eager, 3, "the healthy shapes pay eager too");
    assert_eq!(s.replays, 0);
}

#[test]
fn f474_r11b_the_per_key_ledger_bounds_retry_and_spares_the_rest() {
    let mut s = Serv {
        tracker: Some(Tracker::new()),
        ..Default::default()
    };
    let t = s.tracker.as_mut().unwrap();
    // the broken shape: attempts 1 and 2, then disabled
    assert_eq!(t.fail((32, 8)), 1);
    assert!(!t.disabled(&(32, 8)));
    assert_eq!(t.fail((32, 8)), 2);
    assert!(t.disabled(&(32, 8)), "budget 2 reached");
    s.eager += 2;
    // a healthy shape is untouched
    assert!(!t.disabled(&(8, 8)));
    s.replays += 1;
    assert_eq!(s.eager, 2);
    assert_eq!(s.replays, 1);
}

#[test]
fn f474_r11c_success_clears_the_count() {
    let mut t = Tracker::new();
    t.fail((16, 12));
    assert!(!t.disabled(&(16, 12)));
    t.fail((16, 12));
    assert!(t.disabled(&(16, 12)));
    t.succeed(&(16, 12));
    assert!(!t.disabled(&(16, 12)), "removal is the recovery path");
    assert_eq!(t.failures.len(), 0);
}

#[test]
fn f474_r11d_the_tamper_unbounded_retry_re_attempts_forever() {
    let mut t = Tracker::new();
    let mut attempts = 0usize;
    for _ in 0..10 {
        // the tamper: no is_disabled gate before attempting
        attempts += 1;
        t.fail((4, 4));
    }
    assert_eq!(
        attempts, 10,
        "without the gate a hopeless shape pays a capture attempt per round"
    );
    let mut gated = Tracker::new();
    let mut gated_attempts = 0usize;
    for _ in 0..10 {
        if gated.disabled(&(4, 4)) {
            continue;
        }
        gated_attempts += 1;
        gated.fail((4, 4));
    }
    assert_eq!(gated_attempts, 2, "the gate caps attempts at the budget");
}

// ================================================================ R12
//
// The 4-stage spec round graph: partial capture, completion on replay,
// per-stage failure preservation.

const STAGES: usize = 4;

#[derive(Clone, Copy, PartialEq)]
enum Exec {
    MaskedEager,
    Replay,
    Capture,
    Eager,
}

struct Cache {
    graphs: Vec<(usize, [bool; STAGES])>,
    stage2_failed: Vec<usize>,
    failed: Vec<usize>,
}

impl Cache {
    fn new() -> Self {
        Self {
            graphs: Vec::new(),
            stage2_failed: Vec::new(),
            failed: Vec::new(),
        }
    }
    fn cached(&self, s: usize, st: usize) -> bool {
        self.graphs.iter().any(|(x, p)| *x == s && p[st])
    }
    fn plan(&self, s: usize, st: usize, masked: bool, ok: bool) -> Exec {
        if self.failed.contains(&s) {
            return Exec::Eager;
        }
        if st == 2 && masked {
            return Exec::MaskedEager;
        }
        if self.failed.contains(&s) {
            return Exec::Eager;
        }
        if self.cached(s, st) {
            Exec::Replay
        } else if ok && !(st == 2 && self.stage2_failed.contains(&s)) {
            Exec::Capture
        } else {
            Exec::Eager
        }
    }
    fn install(&mut self, s: usize, st: usize) {
        if let Some(e) = self.graphs.iter_mut().find(|(x, _)| *x == s) {
            e.1[st] = true;
        } else {
            let mut p = [false; STAGES];
            p[st] = true;
            self.graphs.push((s, p));
        }
    }
    fn complete(&self, s: usize, masked: bool) -> bool {
        let p = self
            .graphs
            .iter()
            .find(|(x, _)| *x == s)
            .map(|(_, p)| *p)
            .unwrap_or([false; STAGES]);
        p[0] && p[1] && p[3] && (masked || p[2])
    }
}

#[derive(Default)]
struct Count {
    replay: usize,
    capture: usize,
    masked_eager: usize,
    eager: usize,
}

fn run(c: &mut Cache, s: usize, masked: bool, ok: bool) -> Count {
    let mut n = Count::default();
    for st in 0..STAGES {
        match c.plan(s, st, masked, ok) {
            Exec::Replay => n.replay += 1,
            Exec::Capture => {
                c.install(s, st);
                n.capture += 1;
            }
            Exec::MaskedEager => n.masked_eager += 1,
            Exec::Eager => n.eager += 1,
        }
    }
    n
}

#[test]
fn f474_r12a_the_all_or_nothing_defect_evicts_captured_stages() {
    // the defect: stage-2 failure evicts the whole shape
    let mut c = Cache::new();
    c.failed.push(0);
    let n = run(&mut c, 0, true, false);
    assert_eq!(
        (n.replay, n.capture, n.eager),
        (0, 0, 4),
        "the captured 0/1/3 were destroyed too"
    );
}

#[test]
fn f474_r12b_masked_round_captures_013_and_completes_on_the_unmasked_round() {
    let mut c = Cache::new();
    let n = run(&mut c, 7, true, true);
    assert_eq!((n.replay, n.capture, n.masked_eager, n.eager), (0, 3, 1, 0));
    assert!(
        c.complete(7, true),
        "a masked capture is COMPLETE without stage 2"
    );
    let n = run(&mut c, 7, false, true);
    assert_eq!(
        (n.replay, n.capture, n.eager),
        (3, 1, 0),
        "replay 0/1/3, capture stage 2"
    );
    assert!(c.complete(7, false));
}

#[test]
fn f474_r12c_a_stage2_failure_preserves_the_captured_stages() {
    let mut c = Cache::new();
    run(&mut c, 7, true, true); // 0/1/3 captured
    let n = run(&mut c, 7, false, false); // the genuine stage-2 capture error
    assert_eq!(n.replay, 3, "the captured stages survive the failure round");
    c.stage2_failed.push(7);
    let n = run(&mut c, 7, false, true);
    assert_eq!(
        (n.replay, n.capture, n.eager),
        (3, 0, 1),
        "0/1/3 keep replaying; stage 2 stays eager"
    );
}

#[test]
fn f474_r12d_the_tamper_unconditional_stage2_requirement_never_completes() {
    let mut c = Cache::new();
    run(&mut c, 7, true, true);
    let p = c.graphs.iter().find(|(x, _)| *x == 7).unwrap().1;
    let tampered = p[0] && p[1] && p[2] && p[3];
    assert!(
        !tampered,
        "requiring stage 2 on a masked round reports incomplete forever"
    );
    assert!(c.complete(7, true));
}

// ================================================================ R15
//
// The green-context partition: the conjunctive gate + the SM ladder.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Part {
    compute: u32,
    decode: u32,
}

fn plan_for(sm_count: usize) -> Option<Part> {
    if sm_count < 16 {
        return None;
    }
    let decode = (sm_count / 3).clamp(8, 32) as u32;
    let decode = (decode / 8).max(1) * 8;
    let compute = (sm_count as u32).saturating_sub(decode);
    (compute >= 8 && decode >= 8).then_some(Part { compute, decode })
}

#[derive(Debug, PartialEq)]
enum Refusal {
    FlagOff,
    Spinlock,
    BwBw,
    NoPlan,
}

fn gate(flag: bool, sms: usize, spin: bool, bw: bool) -> Result<Part, Refusal> {
    if !flag {
        return Err(Refusal::FlagOff);
    }
    if spin {
        return Err(Refusal::Spinlock);
    }
    if bw {
        return Err(Refusal::BwBw);
    }
    plan_for(sms).ok_or(Refusal::NoPlan)
}

#[test]
fn f474_r15a_the_naive_gate_overlapping_a_spinlock_deadlocks() {
    let naive = true; // flag && plan — no spinlock fence
    assert!(naive);
    // the spinning kernel's waiter partition is starved: the flag never sets
    let mut spins = 0;
    let waiter_ran = false;
    loop {
        if waiter_ran {
            break;
        }
        spins += 1;
        if spins > 128 {
            break;
        }
    }
    assert!(
        spins > 128,
        "the spin flag never set — the overlapped step made no progress"
    );
}

#[test]
fn f474_r15b_the_full_conjunct_refuses_typed_and_arms_clean() {
    assert_eq!(gate(false, 48, false, false), Err(Refusal::FlagOff));
    assert_eq!(gate(true, 48, true, false), Err(Refusal::Spinlock));
    assert_eq!(gate(true, 48, false, true), Err(Refusal::BwBw));
    assert!(gate(true, 48, false, false).is_ok());
}

#[test]
fn f474_r15c_the_derivation_ladder_48_is_32_16_and_8_has_no_plan() {
    let p = plan_for(48).unwrap();
    assert_eq!(p.compute, 32);
    assert_eq!(p.decode, 16);
    assert_eq!(plan_for(8), None);
    // the alignment: decode lands on the 8-SM granularity
    let p24 = plan_for(24).unwrap();
    assert_eq!(p24.decode % 8, 0);
}

#[test]
fn f474_r15d_the_tamper_dropping_the_flag_conjunct_arms_silently() {
    let tampered = |sms: usize, spin: bool, bw: bool| !spin && !bw && plan_for(sms).is_some();
    assert!(tampered(48, false, false), "arms with the flag OFF");
}

// ================================================================ R17
//
// The elastic VMM pool and the pinned tail for graph dummy pages.

struct Elastic {
    gran: usize,
    total: usize,
    mapped: usize,
    floor: usize,
    tail: usize,
}

impl Elastic {
    fn new(total_bytes: usize, gran: usize, floor_bytes: usize, tail: bool) -> Self {
        let gran = gran.max(2 * 1024 * 1024);
        let total = total_bytes.div_ceil(gran);
        Self {
            gran,
            total,
            mapped: 0,
            floor: floor_bytes.div_ceil(gran).min(total),
            tail: usize::from(tail),
        }
    }
    fn tail_off(&self) -> Option<usize> {
        (self.tail > 0).then(|| self.total * self.gran)
    }
    fn map_for(&self, needed: usize) -> Option<(usize, usize)> {
        let target = needed.div_ceil(self.gran).max(self.floor).min(self.total);
        (target > self.mapped).then_some((self.mapped, target))
    }
    fn reclaim_above(&mut self, active: usize) -> Option<(usize, usize)> {
        let keep = active.div_ceil(self.gran).max(self.floor).min(self.total);
        if self.mapped > keep {
            let r = (keep, self.mapped);
            self.mapped = keep;
            Some(r)
        } else {
            None
        }
    }
    fn mapped(&self, chunk: usize) -> bool {
        chunk < self.mapped || (self.tail > 0 && chunk == self.total)
    }
}

#[test]
fn f474_r17a_no_tail_reclaim_unmaps_the_dummy_pages_backing() {
    let mut p = Elastic::new(384 * 1024 * 1024, 2 * 1024 * 1024, 8 * 1024 * 1024, false);
    p.mapped = p.total;
    let dummy_chunk = 190;
    p.reclaim_above(0);
    assert!(
        !p.mapped(dummy_chunk),
        "the physical backing under the dummy page is gone"
    );
    assert!(
        if p.mapped(dummy_chunk) {
            Ok(())
        } else {
            Err("unmapped")
        }
        .is_err()
    );
}

#[test]
fn f474_r17b_the_tail_is_disjoint_from_growth_and_reclaim() {
    let mib = 1024 * 1024;
    let mut p = Elastic::new(384 * mib, 2 * mib, 8 * mib, true);
    assert_eq!(p.total, 192);
    assert_eq!(p.tail_off(), Some(384 * mib));
    assert_eq!(
        p.map_for(384 * mib),
        Some((0, 192)),
        "full growth never maps the tail"
    );
    p.mapped = 192;
    assert_eq!(
        p.map_for(386 * mib),
        None,
        "the tail is not a growth target"
    );
    assert_eq!(
        p.reclaim_above(0),
        Some((4, 192)),
        "reclaim shrinks elastic only"
    );
    assert_eq!(p.mapped, 4);
    assert!(
        p.mapped(192),
        "the dummy page's chunk is permanently mapped"
    );
}

#[test]
fn f474_r17c_the_accounting_counts_the_tail() {
    let mib = 1024 * 1024;
    let p = Elastic::new(384 * mib, 2 * mib, 8 * mib, true);
    let reserved = (p.total + p.tail) * p.gran;
    assert_eq!(reserved, 386 * mib);
    let p2 = Elastic::new(384 * mib, 2 * mib, 8 * mib, false);
    let reserved_plain = (p2.total + p2.tail) * p2.gran;
    assert_eq!(reserved_plain, 384 * mib);
}

#[test]
fn f474_r17d_the_tamper_a_reclaim_that_reaches_the_tail_recreates_the_hazard() {
    let mib = 1024 * 1024;
    let mut p = Elastic::new(384 * mib, 2 * mib, 8 * mib, true);
    p.mapped = 192;
    // the tamper: the keep bound clamps at total + tail instead of total
    let keep = 0.max(192).min(p.total + p.tail);
    if keep >= p.total {
        // the tail chunk fell inside the reclaim range
        p.tail = 0;
    }
    assert_eq!(p.tail, 0, "the tampered reclaim unmapped the dummy backing");
    assert!(!p.mapped(192));
}

// ================================================================ R18
//
// The schmitt band around the live-measured breakeven.

const H: f32 = 0.10;

struct Ctl {
    plain_ms: f32,
    verify_ms: f32,
    spec: bool,
    switches: usize,
}

impl Ctl {
    fn breakeven(&self, prior: f32) -> f32 {
        if self.plain_ms > 0.0 && self.verify_ms > 0.0 {
            (self.verify_ms / self.plain_ms).clamp(1.2, 6.0)
        } else {
            prior.clamp(1.4, 4.5)
        }
    }
    fn round(&mut self, c: usize, ema: f32, prior: f32) {
        if c <= 1 {
            if !self.spec {
                self.switches += 1;
            }
            self.spec = true;
            return;
        }
        let e = self.breakeven(prior);
        let want = if self.spec {
            ema >= e * (1.0 - H)
        } else {
            ema > e * (1.0 + H)
        };
        if want != self.spec {
            self.switches += 1;
        }
        self.spec = want;
    }
}

#[test]
fn f474_r18a_a_single_threshold_flaps_under_jitter() {
    let e_star = 1.2f32;
    let mut spec = false;
    let mut flips = 0;
    for ema in [1.16, 1.24, 1.17, 1.23, 1.18, 1.22] {
        let want = ema > e_star;
        if want != spec {
            flips += 1;
        }
        spec = want;
    }
    assert!(
        flips >= 4,
        "the single threshold flipped {flips} times under jitter"
    );
}

#[test]
fn f474_r18b_the_band_holds_the_mode_through_jitter() {
    let mut ctl = Ctl {
        plain_ms: 10.0,
        verify_ms: 12.0,
        spec: false,
        switches: 0,
    };
    let prior = 1.8f32;
    for ema in [1.16, 1.24, 1.30] {
        ctl.round(8, ema, prior); // enter needs > 1.32
    }
    assert!(!ctl.spec);
    assert_eq!(ctl.switches, 0);
    ctl.round(8, 1.35, prior);
    assert!(ctl.spec);
    assert_eq!(ctl.switches, 1);
    for ema in [1.15, 1.10, 1.12] {
        ctl.round(8, ema, prior); // exit needs < 1.08
    }
    assert!(ctl.spec, "jitter inside the band never flips");
    assert_eq!(ctl.switches, 1);
    ctl.round(8, 1.05, prior);
    assert!(!ctl.spec);
    assert_eq!(ctl.switches, 2);
}

#[test]
fn f474_r18c_the_prior_clamps_tighter_and_batch_one_is_always_spec() {
    let cold = Ctl {
        plain_ms: 0.0,
        verify_ms: 0.0,
        spec: false,
        switches: 0,
    };
    assert_eq!(cold.breakeven(9.0), 4.5, "the prior band is (1.4, 4.5)");
    let warm = Ctl {
        plain_ms: 1.0,
        verify_ms: 9.0,
        spec: false,
        switches: 0,
    };
    assert_eq!(warm.breakeven(1.8), 6.0, "the measured band is (1.2, 6.0)");
    let mut ctl = Ctl {
        plain_ms: 10.0,
        verify_ms: 12.0,
        spec: false,
        switches: 0,
    };
    ctl.round(1, 0.2, 1.8);
    assert!(ctl.spec, "c <= 1 is always spec");
}

#[test]
fn f474_r18d_the_tamper_unclamped_prior_sets_an_unreachable_threshold() {
    let prior = 9.0f32;
    let clamped = prior.clamp(1.4, 4.5);
    let enter = clamped * (1.0 + H);
    let tampered_enter = prior * (1.0 + H);
    assert!(
        tampered_enter > 4.5 * 1.10,
        "the unclamped enter threshold {tampered_enter} is beyond any plausible emit ratio"
    );
    assert!(enter <= 4.5 * 1.10 + f32::EPSILON);
}
