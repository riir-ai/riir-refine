//! Batch 525 fixtures — the 12-14c staged pool remainder (`entries_gpu_204`)
//! + the delta-sweep staged pool (`entries_gpu_205`), `kernel_opt` half
//!   (Plan 501). ORIGINAL deterministic models of each rule's decision —
//!   never source text. Standalone: `rustc --edition 2021 --test
//!   b525_fixtures.rs` (debug AND `-C opt-level=3`), zero deps, zero warnings
//!   under `-D warnings` at the standalone gate; embedded in the corpus gates
//!   via the `tests.rs` include chain.
//!
//! F1 (SL-4, spec-round-cost-model-reads-its-timed-posture): the head cost
//!     reads the TIMED posture — the fixed block's resolved holds, never
//!     the asked budgets; a hold resolved to nothing prices 0, one holding
//!     block prices the measured 8.4 (the steps-x-depths control reads
//!     2.5), and lone rounds price from a one-slot window by rows while
//!     shared costs stay untouched.
//! F2 (SL-6, chunk-cut-invariant-kernel-choice-opt-in): the per-row kernels
//!     live behind an exact 0/1 opt-in — armed, every cut of a 40-row
//!     prompt is bit-identical (1-row chunks included); unarmed, the
//!     chunk-keyed fast path stays the incumbent and the cut still moves
//!     bits; junk env values refuse at startup; the window cap tightens,
//!     never widens.
//! F3 (SL-7, static-table-ceiling-falls-back-before-lookup): a 13-slot
//!     static table indexed by log2(size) refuses (None) BEFORE the lookup
//!     on both arms at the over-ceiling size; the standalone producer
//!     still serves it; below-ceiling sizes hit the table; a clamp answers
//!     a wrong slot's values and a per-arm guard leaves the routed hole.
//! F4 (SL-8 atom 1, l2-policy-fractional-constructors-cache-hint-load): the
//!     constructor is arch-gated (sm_80+ mints with the mandatory 1.0
//!     fraction operand recorded; older arch returns the typed zero), the
//!     16-byte hint load attaches the policy only when nonzero, and a
//!     nonzero mint without the operand is refused.
//! F5 (SL-8 atom 2, bulk-channel-fail-closed-no-launch-after-fault):
//!     usable() gates BEFORE plan/launch; a device/proxy error latches
//!     ProxyFailed (surviving a later-cleared word); abort/stopped is the
//!     final ChannelAborted; after any fault zero launches across four
//!     modeled collectives; empty calls are strict no-ops; the proxy stops
//!     queueing; fields default-initialize.
//! F6 (R1, kv-ring-growth-slack-with-branch-floor-and-scoped-retry):
//!     quarter-slack 1024-stepped growth capped at max_context, EXACT
//!     below the 32 branch floor (a 20-row need grows to 20, never 40),
//!     memory-refusal-scoped retry (submit/wait propagate), and a failed
//!     resize keeps the complete old ring.
//! F7 (R2, capability-reported-but-silently-wrong-gates-off): the narrow
//!     (driver, generation>>24) predicate gates BOTH the enable and the
//!     advertise site; the broken pair computes a silently wrong dot;
//!     healthy generations and drivers stay on the fast path.
//! F8 (R3, secondary-cost-tiebreak-variant-selection): equal primary bytes
//!     break on the recorded secondary (greater HVX-affine bytes wins) in
//!     both table orders; no tie means the primary decides; a full tie
//!     stays stable; the variant table carries fn pointers, not a bool.
//! F9 (R4, upload-stage-reuse-after-completion): recycle only on
//!     completed-or-error reader status (an in-flight stage never
//!     recycles — the torn-read class), zero-on-take, ONE combined cap
//!     over free+waiting with free-first-else-oldest eviction, and
//!     prompt-sized stages bypass the pool.

#![allow(dead_code)]
#![deny(warnings)]

// ─────────────────────────────── F1 (SL-4) ───────────────────────────────

const DEPTH_UNIT_MS: f64 = 1.25;

/// the measured holds table: (holding streams, block depth, ms).
const HOLD_TABLE: [(usize, usize, f64); 2] = [(1, 7, 8.4), (4, 7, 33.6)];

/// the asked-posture price: steps x depths.
fn head_cost_budget(depths: &[i64]) -> f64 {
    depths.iter().filter(|&&d| d > 0).map(|&d| d as f64 * DEPTH_UNIT_MS).sum()
}

/// the timed posture's price: one measured row per holding-stream count.
fn head_cost_timed(depths: &[i64]) -> f64 {
    let holds: usize = depths.iter().filter(|&&d| d > 0).count();
    if holds == 0 {
        return 0.0; // a hold resolved to nothing prices zero
    }
    for &(streams, _depth, ms) in HOLD_TABLE.iter() {
        if streams == holds {
            return ms;
        }
    }
    HOLD_TABLE[0].2 * holds as f64 / HOLD_TABLE[0].0 as f64
}

/// the selector: a timed fixed block with a measured holds table reads
/// the resolved holds; otherwise the budgets as before.
fn held_depths(fixed_block: bool, has_hold_costs: bool, asked: &[i64], held: &[i64]) -> Vec<i64> {
    if fixed_block && has_hold_costs {
        held.to_vec()
    } else {
        asked.to_vec()
    }
}

/// the depth rule's head cost: the selector decides which form reads.
fn head_cost(fixed_block: bool, has_hold_costs: bool, asked: &[i64], held: &[i64]) -> f64 {
    let depths = held_depths(fixed_block, has_hold_costs, asked, held);
    if fixed_block && has_hold_costs {
        head_cost_timed(&depths)
    } else {
        head_cost_budget(&depths)
    }
}

/// "linear between two, scaled by rows past the widest" — the one-slot
/// window prices lone rounds by rows.
fn lone_cost(timed_one_slot: &[f64], rows: usize) -> f64 {
    if rows == 0 {
        return 0.0;
    }
    if rows <= timed_one_slot.len() {
        return timed_one_slot[rows - 1];
    }
    let last = timed_one_slot[timed_one_slot.len() - 1];
    let prev = timed_one_slot[timed_one_slot.len() - 2];
    let per_row = (last - prev) / (timed_one_slot.len() - 1) as f64;
    last + per_row * (rows - timed_one_slot.len()) as f64
}

/// THE DEFECT: the lone round priced from the SHARED multi-slot table.
fn lone_cost_from_shared(shared: &[f64]) -> f64 {
    shared.iter().sum::<f64>() / shared.len().max(1) as f64
}

#[test]
fn f1_the_asked_arm_prices_phantom_steps() {
    // budgets {2,0}, the holds resolved to {0,0} (a copy ahead under
    // copy_first): the truth is 0 ms; the asked read is 2.5 — phantom
    // steps for a block that held nothing.
    let asked = head_cost_budget(&[2, 0]);
    assert!((asked - 2.5).abs() < 1e-9, "the asked read is {asked}");
    let timed = head_cost(true, true, &[2, 0], &[0, 0]);
    assert!((timed - 0.0).abs() < 1e-9, "the timed arm prices the resolved holds, got {timed}");
}

#[test]
fn f1_the_timed_arm_prices_one_block_not_two_steps() {
    // depths {2,0,0,0}: ONE holding stream -> the measured 8.4 row; the
    // steps-x-depths control reads 2.5. The two postures disagree.
    let timed = head_cost(true, true, &[2, 0, 0, 0], &[2, 0, 0, 0]);
    assert!((timed - 8.4).abs() < 1e-9, "the block priced {timed}, want the measured 8.4");
    let control = head_cost_budget(&[2, 0, 0, 0]);
    assert!((control - 2.5).abs() < 1e-9, "the steps-x-depths control is 2.5, got {control}");
    assert!((timed - control).abs() > 1.0, "the asked price diverges from the timed price");
}

#[test]
fn f1_the_zero_holds_control_keeps_the_incumbent_form() {
    // no measured holds table: the selector degrades to the budgets and
    // the incumbent steps-x-depths form answers (the 2.5 control).
    let got = head_cost(true, false, &[2, 0], &[0, 0]);
    assert!((got - 2.5).abs() < 1e-9, "the un-timed block keeps the control form, got {got}");
}

#[test]
fn f1_the_block_price_scales_with_holding_streams() {
    // the table prices per holding stream: two streams read twice the
    // one-stream row; the table's own 4-stream row answers four holds.
    let two = head_cost_timed(&[2, 2, 0, 0]);
    assert!((two - 16.8).abs() < 1e-9, "two streams priced {two}");
    let four = head_cost_timed(&[1, 1, 1, 1]);
    assert!((four - 33.6).abs() < 1e-9, "the 4-stream row answers four holds, got {four}");
}

#[test]
fn f1_lone_prices_from_the_one_slot_window_shared_untouched() {
    let window = [1.0, 2.5, 4.5, 7.0];
    let shared = vec![10.0f64, 20.0, 40.0, 80.0];
    let before = shared.clone();
    let at_four = lone_cost(&window, 4);
    assert!((at_four - 7.0).abs() < 1e-9, "rows 1..block read the one-slot window, got {at_four}");
    let past = lone_cost(&window, 6);
    assert!(past > 7.0, "rows past the widest scale, never wrap: {past}");
    assert_eq!(shared, before, "the shared costs the shared rounds keep are unchanged");
}

#[test]
fn f1_tamper_the_shared_table_misprices_the_lone_round() {
    // the anti-regime: charging a lone round the shared table's prices —
    // 37.5 where the timed one-slot window answers 7.0.
    let shared = [10.0f64, 20.0, 40.0, 80.0];
    let naive = lone_cost_from_shared(&shared);
    let timed = lone_cost(&[1.0, 2.5, 4.5, 7.0], 4);
    assert!((naive - 37.5).abs() < 1e-9, "the shared-table read is {naive}");
    assert!((naive - timed).abs() > 1.0, "the shared read diverges from the timed posture");
}

// ─────────────────────────────── F2 (SL-6) ───────────────────────────────

const TILE_ROWS: usize = 32; // the tile variant's tier boundary
const BLOCK_ROWS: usize = 64; // the chunking block

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct F2State(u32);

/// the tile variant rounds its carry ONCE PER CHUNK at the chunk
/// boundary (the chunk-carry rounding the cut oracle exists to catch) —
/// fast, and (unarmed) keyed on the CHUNK's row count.
const CARRY_EPS: f32 = 1.0 / 512.0; // 2^-9, exactly representable

fn tile_chunk(rows: &[f32], state: &mut F2State) {
    let mut carry = f32::from_bits(state.0);
    for &x in rows {
        carry += x * 0.5;
    }
    carry *= 1.0 + CARRY_EPS; // the chunk-carry rounding
    state.0 = carry.to_bits();
}

/// the per-row variant: one exact sequential fold — invariant to the cut
/// (chunking never reorders the adds).
fn per_row_chunk(rows: &[f32], state: &mut F2State) {
    let mut acc = f32::from_bits(state.0);
    for &x in rows {
        acc += x * 0.5;
    }
    state.0 = acc.to_bits();
}

fn f2_prompt(n: usize) -> Vec<f32> {
    (0..n).map(|i| ((i % 7) as f32) * 0.1).collect()
}

fn f2_run_cut(rows: &[f32], cuts: &[usize], armed: bool) -> F2State {
    let mut s = F2State(0);
    let mut off = 0;
    for &c in cuts {
        let chunk = &rows[off..off + c];
        if armed {
            per_row_chunk(chunk, &mut s);
        } else if chunk.len() >= TILE_ROWS {
            tile_chunk(chunk, &mut s);
        } else {
            per_row_chunk(chunk, &mut s);
        }
        off += c;
    }
    assert_eq!(off, rows.len(), "the cut covers the prompt");
    s
}

#[derive(Debug, PartialEq, Eq)]
enum F2EnvError {
    InvalidEnvironment,
}

/// the strict grammar: unset reads off (the default 0); exact "0"/"1"
/// parse; everything else refuses at startup by name.
fn f2_parse_flag(raw: Option<&str>) -> Result<bool, F2EnvError> {
    match raw {
        None | Some("0") => Ok(false),
        Some("1") => Ok(true),
        Some(_) => Err(F2EnvError::InvalidEnvironment),
    }
}

/// "the first of candidates (widest first) within cap": the armed tier
/// start clamped by max against the memory start — a larger start is a
/// SMALLER window, so the cap tightens, never widens.
fn f2_window_start(wide: bool, tier_start: usize, memory_start: usize) -> usize {
    if wide {
        memory_start.max(tier_start)
    } else {
        memory_start
    }
}

#[test]
fn f2_defect_the_cut_moves_the_bits() {
    // the SAME 40 rows: cut {32, 8} rounds the carry at row 32; cut
    // {8, 32} rounds it at row 8 — the bits differ, and nothing in the
    // unarmed path names it.
    let rows = f2_prompt(40);
    let a = f2_run_cut(&rows, &[32, 8], false);
    let b = f2_run_cut(&rows, &[8, 32], false);
    assert_ne!(a, b, "the same 40 rows, two cuts, different bits");
}

#[test]
fn f2_armed_gives_bit_identity_across_the_cuts() {
    let rows = f2_prompt(40);
    let whole = f2_run_cut(&rows, &[40], true);
    let cuts: [&[usize]; 10] = [
        &[1, 39],
        &[39, 1],
        &[16, 24],
        &[17, 23],
        &[2, 38],
        &[13, 14, 13],
        &[8, 8, 8, 8, 8],
        &[1, 2, 1, 36],
        &[20, 20],
        &[4, 36],
    ];
    for cuts in cuts {
        assert_eq!(f2_run_cut(&rows, cuts, true), whole, "cut {cuts:?} moved bits under the invariant");
    }
    let alone = vec![1usize; 40];
    assert_eq!(f2_run_cut(&rows, &alone, true), whole, "every row alone reads the same bits");
}

#[test]
fn f2_unarmed_is_the_incumbent_and_keeps_the_defect() {
    let rows = f2_prompt(40);
    // unarmed, {32, 8} takes the fast tile variant for the first chunk —
    // byte-identical to the incumbent fast path by construction...
    let cut = f2_run_cut(&rows, &[32, 8], false);
    let mut incumbent = F2State(0);
    tile_chunk(&rows[..32], &mut incumbent);
    per_row_chunk(&rows[32..], &mut incumbent);
    assert_eq!(cut, incumbent, "the unarmed path IS the incumbent fast path");
    // ...and the defect class still exists unarmed (the cut moves bits).
    let other = f2_run_cut(&rows, &[8, 32], false);
    assert_ne!(cut, other, "unarmed, the cut still moves the bits");
}

#[test]
fn f2_env_parses_exact_zero_one_only() {
    assert_eq!(f2_parse_flag(None), Ok(false));
    assert_eq!(f2_parse_flag(Some("0")), Ok(false));
    assert_eq!(f2_parse_flag(Some("1")), Ok(true));
    for junk in ["", " ", "2", "true", "on", " 1", "1 ", "01"] {
        assert_eq!(
            f2_parse_flag(Some(junk)),
            Err(F2EnvError::InvalidEnvironment),
            "blank and junk refuse: {junk:?}"
        );
    }
}

#[test]
fn f2_window_cap_tightens_never_widens() {
    // the tier proposes a start INSIDE the memory posture: max keeps the
    // memory start (tighten only); a tier candidate beyond memory is
    // admitted, never undercut; unarmed, memory answers unchanged.
    assert_eq!(f2_window_start(true, 4, 8), 8);
    assert_eq!(f2_window_start(true, 16, 8), 16);
    assert_eq!(f2_window_start(false, 16, 8), 8);
}

// ─────────────────────────────── F3 (SL-7) ───────────────────────────────

/// the fused tables stop at 4096: 13 log2 slots (sizes 1..=4096).
const F3_SLOTS: usize = 13;
type F3Tables = [[u32; 4]; F3_SLOTS];

fn f3_slot(size: u32) -> usize {
    // the log2 index, unchecked: (bits-1 - leading_zeros)
    (u32::BITS - 1 - size.leading_zeros().min(u32::BITS - 1)) as usize
}

/// THE DEFECT: no bound before the indexed lookup — an 8192-point block
/// reads slot 13 of a 13-element array.
fn f3_lookup_naive(size: u32, tables: &F3Tables, e: usize) -> u32 {
    let b = f3_slot(size);
    tables[b][e % 4]
}

/// the guard BEFORE the site selection — one check covers both arms.
fn f3_lookup(size: u32, tables: &F3Tables, e: usize) -> Option<u32> {
    let b = f3_slot(size);
    if b >= F3_SLOTS {
        return None; // the over-ceiling size has no fused encoding
    }
    Some(tables[b][e % 4]) // the direct arm; the routed arm routes here
}

/// the routed (`MoE`) arm: the SAME guard covers it, never a per-arm guard.
fn f3_routed(size: u32, tables: &F3Tables, e: usize) -> Option<u32> {
    f3_lookup(size, tables, e)
}

/// THE DEFECT: a routed entry that skips the guard indexes the same
/// table — the per-arm-guard hole.
fn f3_routed_unguarded(size: u32, tables: &F3Tables, e: usize) -> u32 {
    f3_lookup_naive(size, tables, e)
}

/// the standalone producer still serves the over-ceiling size.
fn f3_standalone(size: u32) -> u32 {
    (size / 512).max(1)
}

fn f3_tables() -> F3Tables {
    core::array::from_fn(|i| [i as u32; 4])
}

#[test]
fn f3_the_over_ceiling_slot_is_out_of_range() {
    // slot_of(8192) == 13 — past the last valid index 12; slot_of(4096)
    // == 12 is in range (the tables serve it).
    assert_eq!(f3_slot(8192), 13);
    assert_eq!(f3_slot(4096), 12);
}

#[test]
fn f3_defect_the_naive_lookup_reads_oob_at_8192() {
    let tables = f3_tables();
    // the model panics where the kernel would read slot 13 of a
    // 13-element array.
    let boom = std::panic::catch_unwind(|| f3_lookup_naive(8192, &tables, 0));
    assert!(boom.is_err(), "the naive lookup must fail at the over-ceiling size");
}

#[test]
fn f3_fixed_refuses_null_on_both_arms() {
    let tables = f3_tables();
    assert_eq!(f3_lookup(8192, &tables, 0), None, "the direct arm refuses");
    assert_eq!(f3_routed(8192, &tables, 1), None, "the routed arm refuses");
}

#[test]
fn f3_below_ceiling_hits_the_table() {
    let tables = f3_tables();
    // 4096-point: slot 12, the tables' ceiling — a hit; the slots below
    // it too.
    assert_eq!(f3_lookup(4096, &tables, 2), Some(12));
    assert_eq!(f3_routed(1024, &tables, 0), Some(10));
    assert_eq!(f3_lookup(1, &tables, 3), Some(0));
}

#[test]
fn f3_the_producer_still_serves_the_over_ceiling_size() {
    // the refusal is the FUSED path's, never the op's: the standalone
    // producer answers the size the fused tables cannot.
    assert_eq!(f3_standalone(8192), 16);
    assert_eq!(f3_standalone(4096), 8);
}

#[test]
fn f3_tamper_the_clamp_would_answer_a_wrong_slot() {
    let tables = f3_tables();
    // clamping 13 into the table reads slot 12's values as slot 13's —
    // silently wrong; the guard returns None instead.
    let clamped = f3_slot(8192).min(F3_SLOTS - 1);
    assert_eq!(clamped, 12);
    assert_ne!(clamped, f3_slot(8192), "the clamp would misread slot 12's values as slot 13's");
    assert_eq!(f3_lookup(8192, &tables, 0), None, "the guard refuses, never clamps");
}

#[test]
fn f3_tamper_a_per_arm_guard_leaves_the_routed_hole() {
    let tables = f3_tables();
    let boom = std::panic::catch_unwind(|| f3_routed_unguarded(8192, &tables, 1));
    assert!(boom.is_err(), "the routed arm without the guard carries the same hole");
}

// ─────────────────────────────── F4 (SL-8 atom 1) ───────────────────────────────

/// the policy register: 0 is the typed no-policy value the load checks.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct F4Policy(u64);

const F4_EVICT_FIRST: u64 = 1;
const F4_EVICT_LAST: u64 = 2;
/// the fractional form's MANDATORY operand — part of the mint's contract.
const F4_FRACTION: f32 = 1.0;

/// the mint: `sm_80`+ records the fraction operand and returns the policy
/// bits; older arch returns the typed zero. A nonzero mint without the
/// fraction operand is refused.
fn f4_create_policy(arch_sm: u32, evict_last: bool, fraction: Option<f32>) -> Result<F4Policy, &'static str> {
    if arch_sm >= 800 {
        match fraction {
            Some(f) if (f - F4_FRACTION).abs() < f32::EPSILON => {
                let bits = if evict_last { F4_EVICT_LAST } else { F4_EVICT_FIRST };
                Ok(F4Policy(bits))
            }
            _ => Err("the fractional form requires its 1.0 operand"),
        }
    } else {
        Ok(F4Policy(0)) // the typed-zero else arm: no policy on older arch
    }
}

/// THE DEFECT: no arch gate — an older arch mints a policy where the
/// typed zero is the contract.
fn f4_create_policy_naive(evict_last: bool) -> F4Policy {
    F4Policy(if evict_last { F4_EVICT_LAST } else { F4_EVICT_FIRST })
}

/// "16-byte global load carrying an L2 cache policy when nonzero" — the
/// hint rides only a nonzero policy; the VALUE is bit-identical either
/// way (cache policy only, the bytes never move).
fn f4_load16(policy: F4Policy, v: [u32; 4]) -> ([u32; 4], bool) {
    (v, policy.0 != 0)
}

#[test]
fn f4_the_arch_gate_returns_the_typed_zero_on_old_arch() {
    assert_eq!(f4_create_policy(700, false, Some(F4_FRACTION)), Ok(F4Policy(0)));
    assert_eq!(f4_create_policy(700, true, Some(F4_FRACTION)), Ok(F4Policy(0)));
    assert_eq!(f4_create_policy(800, false, Some(F4_FRACTION)), Ok(F4Policy(F4_EVICT_FIRST)));
    assert_eq!(f4_create_policy(800, true, Some(F4_FRACTION)), Ok(F4Policy(F4_EVICT_LAST)));
    assert_eq!(f4_create_policy(900, true, Some(F4_FRACTION)), Ok(F4Policy(F4_EVICT_LAST)));
}

#[test]
fn f4_tamper_a_nonzero_mint_without_the_fraction_operand_is_refused() {
    // the createpolicy.fractional form REQUIRES the operand — the
    // fraction is the constructor's contract, not a tunable.
    assert_eq!(
        f4_create_policy(800, false, None),
        Err("the fractional form requires its 1.0 operand")
    );
    assert_eq!(
        f4_create_policy(800, true, Some(0.5)),
        Err("the fractional form requires its 1.0 operand")
    );
}

#[test]
fn f4_the_hint_load_checks_nonzero() {
    let modern = f4_create_policy(800, false, Some(F4_FRACTION)).expect("mint");
    let legacy = f4_create_policy(700, false, Some(F4_FRACTION)).expect("typed zero");
    let v = [1u32, 2, 3, 4];
    let (val, hinted) = f4_load16(modern, v);
    assert!(hinted, "a nonzero policy rides the hint");
    assert_eq!(val, v, "cache policy only — the value never moves");
    let (val0, hinted0) = f4_load16(legacy, v);
    assert!(!hinted0, "the typed zero rides NO hint");
    assert_eq!(val0, v);
}

#[test]
fn f4_defect_the_naive_mint_answers_old_arch() {
    // the ungated constructor mints where the typed 0 is the contract —
    // and the naive load attaches the nonsense policy anyway.
    let old_arch_mint = f4_create_policy_naive(true);
    assert_eq!(old_arch_mint, F4Policy(F4_EVICT_LAST), "minted where the typed zero is the contract");
    let (_, hinted) = f4_load16(old_arch_mint, [0; 4]);
    assert!(hinted, "the hint attached a policy that should not exist");
}

// ─────────────────────────────── F5 (SL-8 atom 2) ───────────────────────────────

#[derive(Debug, PartialEq, Eq)]
enum F5Refusal {
    /// the latch — a device/proxy error word latched failed.
    ProxyFailed,
    /// final — an abort word or a stopped proxy.
    ChannelAborted,
}

/// the shared control page: the device and the host proxy read the same
/// words (acquire loads / release stores in production; plain fields here).
#[derive(Default)]
struct F5Control {
    err_word: u32,
    proxy_word: u32,
    abort_word: u32,
}

/// every field default-initializes at allocation — no uninitialized
/// window on the shared page for the proxy to race.
#[derive(Default)]
struct F5Channel {
    page: F5Control,
    failed_latch: bool,
    running: bool,
    plans_built: usize,
    launches: usize,
}

impl F5Channel {
    /// "Whether work may still be issued: a device or proxy error latches
    /// failed; an abort or stopped proxy is final."
    fn usable(&mut self) -> Result<(), F5Refusal> {
        if self.page.err_word != 0 || self.page.proxy_word != 0 {
            self.failed_latch = true;
        }
        if self.failed_latch {
            return Err(F5Refusal::ProxyFailed);
        }
        if self.page.abort_word != 0 || !self.running {
            return Err(F5Refusal::ChannelAborted);
        }
        Ok(())
    }

    /// the fixed order: the gate runs BEFORE the plan is built or the
    /// kernel launched; empty calls are strict no-ops.
    fn run_collective(&mut self, shard_bytes: usize) -> Result<(), F5Refusal> {
        self.usable()?;
        if shard_bytes == 0 {
            return Ok(()); // zero-size requests are strict no-ops
        }
        self.plans_built += 1;
        self.launches += 1;
        Ok(())
    }

    /// THE DEFECT: plan + launch FIRST, the control page consulted after.
    fn run_collective_naive(&mut self, shard_bytes: usize) -> Result<(), F5Refusal> {
        self.plans_built += 1;
        if shard_bytes > 0 {
            self.launches += 1;
        }
        if self.page.err_word != 0 {
            return Err(F5Refusal::ProxyFailed);
        }
        Ok(())
    }

    /// the proxy loop checks abort BEFORE queueing more RDMA.
    fn proxy_step(&self, queued: &mut usize) -> bool {
        if self.page.abort_word != 0 {
            return false;
        }
        *queued += 1;
        true
    }

    /// failProxy arms both refusals together: the proxy error word, the
    /// abort word, and the latch.
    fn fail_proxy(&mut self) {
        self.page.proxy_word = 1;
        self.page.abort_word = 1;
        self.failed_latch = true;
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum F5Collective {
    AllGather,
    AllReduce,
    Broadcast,
    ReduceScatter,
}

const F5_COLLECTIVES: [F5Collective; 4] = [
    F5Collective::AllGather,
    F5Collective::AllReduce,
    F5Collective::Broadcast,
    F5Collective::ReduceScatter,
];

#[test]
fn f5_defect_the_faulted_round_still_launched() {
    let mut ch = F5Channel::default();
    ch.running = true;
    ch.page.err_word = 1; // the device already faulted
    let _ = ch.run_collective_naive(4096);
    assert_eq!(ch.launches, 1, "the kernel launched before the gate ran");
    assert_eq!(ch.plans_built, 1, "the plan was built for a faulted round");
}

#[test]
fn f5_nothing_launches_after_any_fault_across_four_collectives() {
    // the four-fault x four-collective sweep: every fault refuses and
    // NOTHING launches.
    for fault in 0..4u8 {
        let mut ch = F5Channel::default();
        ch.running = true;
        match fault {
            0 => ch.page.abort_word = 1,  // abort
            1 => ch.running = false,      // stopped proxy
            2 => ch.page.err_word = 1,    // device error
            _ => ch.page.proxy_word = 1,  // proxy error
        }
        for c in F5_COLLECTIVES {
            let got = ch.run_collective(4096);
            assert!(got.is_err(), "{c:?} issued on fault {fault}");
        }
        assert_eq!(ch.plans_built, 0, "no plan built after fault {fault}");
        assert_eq!(ch.launches, 0, "nothing launched after fault {fault}");
    }
}

#[test]
fn f5_the_latch_survives_the_word_later_clearing() {
    let mut ch = F5Channel::default();
    ch.running = true;
    ch.page.err_word = 1;
    assert_eq!(ch.usable(), Err(F5Refusal::ProxyFailed));
    ch.page.err_word = 0; // the error word later clears — the LATCH does not
    assert_eq!(ch.usable(), Err(F5Refusal::ProxyFailed));
    // the word-only form reads the word each time and forgets the fault.
    let mut naive = F5Channel::default();
    naive.running = true;
    naive.page.err_word = 1;
    assert!(naive.run_collective_naive(4096).is_err());
    naive.page.err_word = 0;
    assert!(naive.run_collective_naive(4096).is_ok(), "the word-only form un-latched the failure");
}

#[test]
fn f5_abort_and_stopped_are_the_final_refusal() {
    let mut ch = F5Channel::default();
    ch.running = true;
    ch.page.abort_word = 1;
    assert_eq!(ch.usable(), Err(F5Refusal::ChannelAborted));
    // a stopped proxy is the same final refusal (running defaults false).
    let mut stopped = F5Channel::default();
    assert_eq!(stopped.usable(), Err(F5Refusal::ChannelAborted));
}

#[test]
fn f5_empty_calls_are_strict_no_ops() {
    let mut ch = F5Channel::default();
    ch.running = true;
    ch.run_collective(0).expect("an empty call succeeds");
    assert_eq!(ch.plans_built, 0, "zero-size requests are strict no-ops");
    assert_eq!(ch.launches, 0);
    // the defect: the naive path still walks the plan for zero bytes.
    let mut naive = F5Channel::default();
    naive.running = true;
    let _ = naive.run_collective_naive(0);
    assert_eq!(naive.plans_built, 1, "the naive path built a plan for zero bytes");
}

#[test]
fn f5_the_proxy_stops_queueing_after_a_fault() {
    let mut ch = F5Channel::default();
    ch.running = true;
    let mut queued = 0;
    assert!(ch.proxy_step(&mut queued));
    ch.fail_proxy(); // proxy word + abort word + the latch, together
    assert!(!ch.proxy_step(&mut queued), "the proxy queues no further RDMA");
    assert_eq!(queued, 1);
    // and the launch side refuses with the proxy fault armed:
    assert!(ch.run_collective(4096).is_err());
    assert_eq!(ch.launches, 0);
}

#[test]
fn f5_fields_default_initialize_at_allocation() {
    let ch = F5Channel::default();
    assert_eq!(ch.page.err_word, 0);
    assert_eq!(ch.page.proxy_word, 0);
    assert_eq!(ch.page.abort_word, 0);
    assert!(!ch.failed_latch);
    assert!(!ch.running, "a default channel is a stopped proxy — final");
}

// ─────────────────────────────── F6 (R1) ───────────────────────────────

/// the kernels branch on ring >= 16 and >= 32 — the highest floor.
const F6_FLOOR: u64 = 32;
const F6_STEP: u64 = 1024;

/// "a quarter over the old ring (at least `need_pos`) in 1024-row steps,
/// capped at `max_context`" — exact below the branch floor.
fn f6_ring_for(need_pos: u64, ring: u64, max_context: u64) -> u64 {
    if need_pos < F6_FLOOR {
        return need_pos; // exact: same slots, same order for the small reads
    }
    let grown = need_pos.max(ring + ring / 4);
    let stepped = (grown + F6_STEP - 1) / F6_STEP * F6_STEP;
    need_pos.max(stepped.min(max_context))
}

/// the consumer's branch: slot stride (and read order) changes at 32.
fn f6_read_slot(ring: u64, key: u64) -> u64 {
    if ring >= 32 {
        (key * 7) % ring
    } else {
        key % ring
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum F6ResizeError {
    BudgetDenied, // memory refusal — retries at exact size
    AllocFailed,  // memory refusal — retries at exact size
    SubmitFailed, // propagates — never retried
    WaitFailed,   // propagates — never retried
}

fn f6_is_memory_refusal(e: F6ResizeError) -> bool {
    matches!(e, F6ResizeError::BudgetDenied | F6ResizeError::AllocFailed)
}

/// phase 1: budget + allocations only — no queue work.
fn f6_reserve(budget_ok: bool, alloc_ok: bool, reserves: &mut u32) -> Result<u64, F6ResizeError> {
    *reserves += 1;
    if !budget_ok {
        return Err(F6ResizeError::BudgetDenied);
    }
    if !alloc_ok {
        return Err(F6ResizeError::AllocFailed);
    }
    Ok(1)
}

/// phase 2: copy + wait + swap; submit/wait errors propagate.
fn f6_move_rows(submit_err: bool, wait_err: bool) -> Result<(), F6ResizeError> {
    if submit_err {
        return Err(F6ResizeError::SubmitFailed);
    }
    if wait_err {
        return Err(F6ResizeError::WaitFailed);
    }
    Ok(())
}

/// the grow call: scoped retry, reserve BEFORE copy, atomic on failure —
/// the swap happens only after the copy's wait, so a failed resize keeps
/// the complete old ring.
fn f6_grow(
    ring: &mut u64,
    need_pos: u64,
    max_context: u64,
    budget_ok: bool,
    alloc_ok: bool,
    submit_err: bool,
    wait_err: bool,
    reserves: &mut u32,
) -> Result<u64, F6ResizeError> {
    let mut new_ring = f6_ring_for(need_pos, *ring, max_context);
    let reserved = match f6_reserve(budget_ok, alloc_ok, reserves) {
        Ok(b) => b,
        Err(err) => {
            if new_ring == need_pos || !f6_is_memory_refusal(err) {
                return Err(err);
            }
            new_ring = need_pos; // exact-size retry, once
            f6_reserve(budget_ok, alloc_ok, reserves)?
        }
    };
    f6_move_rows(submit_err, wait_err)?;
    *ring = new_ring;
    Ok(reserved)
}

/// THE DEFECT: the retry is unscoped — any failure retries, including a
/// copy failure that already reached the queue (re-submitted work), and
/// the swap happens despite the failed copy (the torn state).
fn f6_grow_unscoped(ring: &mut u64, need_pos: u64, max_context: u64, submit_err: bool, attempts: &mut u32) -> Result<u64, F6ResizeError> {
    let new_ring = f6_ring_for(need_pos, *ring, max_context);
    *attempts += 1; // the reserve
    if f6_move_rows(submit_err, false).is_err() {
        *attempts += 1; // re-reserves and re-submits after the queue
        f6_move_rows(false, false)?;
    }
    *ring = new_ring;
    Ok(1)
}

#[test]
fn f6_defect_slack_growth_flips_the_branch_mid_stream() {
    // doubling a 20-row ring to 40 crosses the >= 32 branch: the same
    // key reads a different slot in a different order.
    assert_eq!(f6_read_slot(20, 5), 5);
    assert_eq!(f6_read_slot(40, 5), 35);
    assert_ne!(f6_read_slot(20, 5), f6_read_slot(40, 5), "the branch flipped under the ring");
}

#[test]
fn f6_exact_below_the_named_floors_never_40() {
    // a 20-row need_pos grows to exactly 20 — never 40 — so the small
    // reads keep their slots and their order.
    let grown = f6_ring_for(20, 16, 4096);
    assert_eq!(grown, 20, "no slack below the highest branch floor");
    assert_ne!(grown, 40);
    assert_eq!(f6_read_slot(grown, 5), f6_read_slot(16, 5), "the read identity holds below the floor");
}

#[test]
fn f6_quarter_slack_steps_above_the_floor_and_the_cap_governs() {
    // above the floor: quarter slack in 1024-row steps...
    assert_eq!(f6_ring_for(1000, 32, 4096), 1024);
    assert_eq!(f6_ring_for(300, 64, 4096), 1024, "max(300, 64 + 16) steps to 1024");
    // ...and the cap governs the slack while the need itself wins.
    assert_eq!(f6_ring_for(4096, 4000, 4096), 4096);
    assert_eq!(f6_ring_for(5000, 4000, 4096), 5000, "need_pos is never undercut even past the cap");
}

#[test]
fn f6_the_retry_is_scoped_to_memory_refusals() {
    // a budget denial on a SLACK ring (1024 != 1000) retries once at
    // exact size — reserves counts two attempts — and a failed resize
    // keeps the complete old ring (atomic).
    let mut ring = 32u64;
    let mut reserves = 0;
    let r = f6_grow(&mut ring, 1000, 4096, false, true, false, false, &mut reserves);
    assert_eq!(r, Err(F6ResizeError::BudgetDenied));
    assert_eq!(reserves, 2, "the memory refusal retried exactly once, at exact size");
    assert_eq!(ring, 32, "a failed resize keeps the complete old ring");
    // a submit error propagates — no retry after queue submission.
    let mut reserves2 = 0;
    let r2 = f6_grow(&mut ring, 1000, 4096, true, true, true, false, &mut reserves2);
    assert_eq!(r2, Err(F6ResizeError::SubmitFailed));
    assert_eq!(reserves2, 1, "no retry after queue submission");
    // a wait error propagates the same way.
    let mut reserves3 = 0;
    let r3 = f6_grow(&mut ring, 1000, 4096, true, true, false, true, &mut reserves3);
    assert_eq!(r3, Err(F6ResizeError::WaitFailed));
    assert_eq!(reserves3, 1);
    assert_eq!(ring, 32);
}

#[test]
fn f6_an_exact_ring_never_retries() {
    // need below the floor: new_ring == need_pos — the retry cannot fire.
    let mut ring = 16u64;
    let mut reserves = 0;
    let r = f6_grow(&mut ring, 20, 4096, false, true, false, false, &mut reserves);
    assert_eq!(r, Err(F6ResizeError::BudgetDenied));
    assert_eq!(reserves, 1, "an exact ring returns the refusal — no retry");
    assert_eq!(ring, 16, "the old ring is complete");
}

#[test]
fn f6_tamper_the_unscoped_retry_resubmits_after_submission() {
    // the defect shape: a copy failure that already reached the queue is
    // retried — the work re-submits (double-work), the unscoped form even
    // reports success, and the ring swapped despite the failed copy.
    let mut ring = 32u64;
    let mut attempts = 0;
    let r = f6_grow_unscoped(&mut ring, 1000, 4096, true, &mut attempts);
    assert!(r.is_ok(), "the unscoped retry 'recovered' by re-submitting");
    assert_eq!(attempts, 2, "the unscoped retry re-submitted after the queue");
    assert_eq!(ring, 1024, "the unscoped form swapped the ring despite the failed copy");
    // the fixed grow: one reserve, the submit error propagates, no retry.
    let mut ring2 = 32u64;
    let mut reserves = 0;
    let r2 = f6_grow(&mut ring2, 1000, 4096, true, true, true, false, &mut reserves);
    assert_eq!(r2, Err(F6ResizeError::SubmitFailed));
    assert_eq!(reserves, 1, "no retry after queue submission");
    assert!(!f6_is_memory_refusal(F6ResizeError::SubmitFailed), "submit errors are not memory refusals");
}

// ─────────────────────────────── F7 (R2) ───────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum F7Driver {
    MesaTurnip,
    Freedreno,
    Other,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct F7Device {
    driver: F7Driver,
    device_id: u32,
}

impl F7Device {
    /// the generation decode: the top byte of the deviceID.
    fn generation(self) -> u32 {
        self.device_id >> 24
    }
}

/// "Turnip on Adreno 6xx gives wrong results for the integer dot product"
/// — TODO: remove once fixed upstream. The predicate is NARROW: driver
/// equality AND the generation decode.
fn f7_integer_dot_broken(d: F7Device) -> bool {
    d.driver == F7Driver::MesaTurnip && d.generation() == 6
}

/// the query result — the driver reports the capability for everything.
fn f7_reported(_d: F7Device) -> bool {
    true
}

/// reported && !measured-broken — the enable-site AND.
fn f7_integer_dot_usable(d: F7Device) -> bool {
    f7_reported(d) && !f7_integer_dot_broken(d)
}

fn f7_reference_dot(a: &[i8], b: &[u8]) -> i32 {
    a.iter().zip(b).map(|(x, y)| i32::from(*x) * i32::from(*y)).sum()
}

/// the hardware path: correct everywhere except the broken pair, where
/// the driver computes a silently wrong result (the sign drops).
fn f7_hardware_dot(a: &[i8], b: &[u8], d: F7Device) -> i32 {
    if f7_integer_dot_broken(d) {
        a.iter().zip(b).map(|(x, y)| i32::from(x.wrapping_abs()) * i32::from(*y)).sum()
    } else {
        f7_reference_dot(a, b)
    }
}

/// the ungated dispatcher: trusts the report alone.
fn f7_dispatch_trusting(d: F7Device) -> &'static str {
    if f7_reported(d) {
        "mmq-sudot"
    } else {
        "generic"
    }
}

/// the gated dispatcher: reported && !measured-broken.
fn f7_dispatch(d: F7Device) -> &'static str {
    if f7_integer_dot_usable(d) {
        "mmq-sudot"
    } else {
        "generic"
    }
}

/// the advertise site gated the SAME way — what is advertised is what
/// runs.
fn f7_advertise(d: F7Device) -> Vec<&'static str> {
    let mut caps = vec!["fp16"];
    if f7_integer_dot_usable(d) {
        caps.push("integer_dot");
    }
    caps
}

#[test]
fn f7_defect_trusting_the_report_is_silently_wrong() {
    let broken = F7Device { driver: F7Driver::MesaTurnip, device_id: 0x0603_0051 };
    let a = [1i8, -1, 1];
    let b = [2u8, 3, 4];
    // the report alone selects the fast path; the driver computes the
    // wrong dot — no error, wrong numbers.
    assert_eq!(f7_dispatch_trusting(broken), "mmq-sudot", "the report alone is trusted");
    let got = f7_hardware_dot(&a, &b, broken);
    let want = f7_reference_dot(&a, &b);
    assert_eq!(want, 3);
    assert_eq!(got, 9, "the wrong dot: the sign dropped, no error raised");
    assert_ne!(got, want);
    // the report-only advertise lists the capability while it computes
    // wrong — advertised-but-wrong is a lie to every downstream roster.
    let mut caps = vec!["fp16"];
    if f7_reported(broken) {
        caps.push("integer_dot");
    }
    assert!(caps.contains(&"integer_dot"), "advertised while silently wrong");
}

#[test]
fn f7_the_broken_pair_gates_off_both_sites() {
    let broken = F7Device { driver: F7Driver::MesaTurnip, device_id: 0x0603_0051 };
    assert_eq!(f7_dispatch(broken), "generic", "the enable site gated off");
    assert!(!f7_advertise(broken).contains(&"integer_dot"), "the advertise site gated the same way");
    // the generic path answers the reference — the fast path lies here.
    let a = [1i8, -1, 1];
    let b = [2u8, 3, 4];
    assert_ne!(f7_reference_dot(&a, &b), f7_hardware_dot(&a, &b, broken));
}

#[test]
fn f7_the_narrow_predicate_keeps_healthy_devices_on() {
    let a = [1i8, -2, 3];
    let b = [4u8, 5, 6];
    let sweep = [
        F7Device { driver: F7Driver::MesaTurnip, device_id: 0x0703_0051 }, // same driver, next gen
        F7Device { driver: F7Driver::Freedreno, device_id: 0x0603_0051 },  // same gen, healthy driver
        F7Device { driver: F7Driver::Other, device_id: 0x0603_0051 },
    ];
    for d in sweep {
        assert!(!f7_integer_dot_broken(d), "{d:?} is not the broken pair");
        assert_eq!(f7_dispatch(d), "mmq-sudot", "{d:?} keeps the fast path");
        assert!(f7_advertise(d).contains(&"integer_dot"), "{d:?} is advertised and usable — no lie");
        assert_eq!(f7_hardware_dot(&a, &b, d), f7_reference_dot(&a, &b), "{d:?} computes correctly");
    }
}

#[test]
fn f7_the_generation_decode_is_the_top_byte() {
    let six = F7Device { driver: F7Driver::MesaTurnip, device_id: 0x0603_0051 };
    let seven = F7Device { driver: F7Driver::MesaTurnip, device_id: 0x0703_0051 };
    assert_eq!(six.generation(), 6);
    assert_eq!(seven.generation(), 7);
    assert!(f7_integer_dot_broken(six));
    assert!(!f7_integer_dot_broken(seven));
}

// ─────────────────────────────── F8 (R3) ───────────────────────────────

#[derive(Clone, Copy, Debug)]
struct F8Variant {
    name: &'static str,
    raw_bytes: usize, // the primary cost metric
    hvx_bytes: usize, // the secondary: HVX-aligned bytes the unit runs
}

/// "`raw_bytes` == `max_raw_bytes` && `hvx_raw_bytes` > `max_hvx_raw_bytes`" —
/// the recorded tiebreak: greater secondary wins; a strict primary win
/// replaces.
fn f8_select(cands: &[F8Variant]) -> &F8Variant {
    let mut best = 0usize;
    for i in 1..cands.len() {
        if cands[i].raw_bytes > cands[best].raw_bytes
            || (cands[i].raw_bytes == cands[best].raw_bytes && cands[i].hvx_bytes > cands[best].hvx_bytes)
        {
            best = i;
        }
    }
    &cands[best]
}

/// THE DEFECT: primary only — the tie falls to first-seen order.
fn f8_select_naive(cands: &[F8Variant]) -> &F8Variant {
    let mut best = 0usize;
    for i in 1..cands.len() {
        if cands[i].raw_bytes > cands[best].raw_bytes {
            best = i;
        }
    }
    &cands[best]
}

type F8VecDot = fn(&[i8], &[i8]) -> i32;

/// the variant table carries the set explicitly (fn pointers, not a
/// stored bool flag).
struct F8MatmulCtx {
    vec_dot_32x1: F8VecDot,
}

fn f8_vec_dot(a: &[i8], b: &[i8]) -> i32 {
    a.iter().zip(b).map(|(x, y)| i32::from(*x) * i32::from(*y)).sum()
}

fn f8_vec_dot_packed(a: &[i8], b: &[i8]) -> i32 {
    f8_vec_dot(a, b) + 7 // a distinct fn pointer
}

fn f8_build_ctx(packed: bool) -> F8MatmulCtx {
    F8MatmulCtx { vec_dot_32x1: if packed { f8_vec_dot_packed } else { f8_vec_dot } }
}

#[test]
fn f8_defect_first_seen_order_decides_the_tie() {
    let table = [
        F8Variant { name: "tile2048", raw_bytes: 2048, hvx_bytes: 2048 },
        F8Variant { name: "tile4096", raw_bytes: 2048, hvx_bytes: 4096 },
    ];
    assert_eq!(
        f8_select_naive(&table).name,
        "tile2048",
        "the tie fell to table order — the enumeration order wearing a decision's clothes"
    );
}

#[test]
fn f8_the_tie_resolves_to_the_greater_secondary() {
    // equal raw bytes: the greater HVX-affine bytes win — in both table
    // orders (order independence is the proof it is not first-seen).
    let a = [
        F8Variant { name: "small", raw_bytes: 2048, hvx_bytes: 2048 },
        F8Variant { name: "wide", raw_bytes: 2048, hvx_bytes: 4096 },
    ];
    let b = [
        F8Variant { name: "wide", raw_bytes: 2048, hvx_bytes: 4096 },
        F8Variant { name: "small", raw_bytes: 2048, hvx_bytes: 2048 },
    ];
    assert_eq!(f8_select(&a).name, "wide", "greater hvx bytes wins the recorded tie");
    assert_eq!(f8_select(&b).name, "wide", "the recorded direction is order-independent");
}

#[test]
fn f8_no_tie_the_primary_decides() {
    let table = [
        F8Variant { name: "more_secondary", raw_bytes: 1024, hvx_bytes: 99_999 },
        F8Variant { name: "more_primary", raw_bytes: 2048, hvx_bytes: 0 },
    ];
    assert_eq!(f8_select(&table).name, "more_primary", "the primary metric dominates");
}

#[test]
fn f8_a_full_tie_stays_stable() {
    // both metrics equal: the strict > comparisons keep the incumbent —
    // the selection is still deterministic (each site pins its own).
    let table = [
        F8Variant { name: "first", raw_bytes: 2048, hvx_bytes: 2048 },
        F8Variant { name: "twin", raw_bytes: 2048, hvx_bytes: 2048 },
    ];
    assert_eq!(f8_select(&table).name, "first");
}

#[test]
fn f8_the_variant_table_carries_fn_pointers_not_flags() {
    let packed_ctx = f8_build_ctx(true);
    let plain_ctx = f8_build_ctx(false);
    let x = [3i8, 4];
    assert_eq!((packed_ctx.vec_dot_32x1)(&x, &x), f8_vec_dot_packed(&x, &x));
    assert_eq!((plain_ctx.vec_dot_32x1)(&x, &x), f8_vec_dot(&x, &x));
    assert_ne!(
        (packed_ctx.vec_dot_32x1)(&x, &x),
        (plain_ctx.vec_dot_32x1)(&x, &x),
        "the table selects functions, not a stored bool"
    );
}

// ─────────────────────────────── F9 (R4) ───────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum F9ReaderStatus {
    /// a blit may still read the stage.
    InFlight,
    /// completed-or-error releases.
    Completed,
    Faulted,
}

#[derive(Clone, Debug)]
struct F9Stage {
    bytes: Vec<u8>,
    status: F9ReaderStatus,
}

/// "Larger stages (prompt-sized) are released after their blit as before,
/// so they never stay resident." — 1 MiB per stage.
const F9_MOST_BYTES: usize = 1 << 20;
/// "Stages held at once, waiting and free together" — ONE combined cap.
const F9_MOST_HELD: usize = 64;

#[derive(Default)]
struct F9Pool {
    free: Vec<F9Stage>,
    waiting: Vec<F9Stage>, // oldest first, readers retained
}

impl F9Pool {
    fn put(&mut self, s: F9Stage) {
        if s.bytes.len() > F9_MOST_BYTES {
            return; // prompt-sized: bypass, never resident
        }
        // evict BEFORE storing (the source's own shape: the cap is the
        // store's precondition), so residency never exceeds the cap.
        if self.held() >= F9_MOST_HELD {
            if !self.free.is_empty() {
                // a free stage has no reader — it is released before any
                // stage a blit may still read (the smallest free one).
                let i = self
                    .free
                    .iter()
                    .enumerate()
                    .min_by_key(|(_, st)| st.bytes.len())
                    .map(|(i, _)| i)
                    .expect("free checked non-empty");
                self.free.remove(i);
            } else {
                self.waiting.remove(0); // else the oldest waiting one
            }
        }
        self.waiting.push(s);
    }

    /// "Oldest first, stages whose reader finished go free; the first
    /// unfinished reader stops the scan (FIFO order)."
    fn sweep(&mut self) {
        let mut done = 0;
        while done < self.waiting.len() {
            match self.waiting[done].status {
                F9ReaderStatus::Completed | F9ReaderStatus::Faulted => done += 1,
                F9ReaderStatus::InFlight => break,
            }
        }
        self.free.extend(self.waiting.drain(..done));
    }

    /// "A stage of at least n bytes whose first n bytes are zero" — both
    /// arms (recycled and fresh).
    fn take(&mut self, want: usize) -> F9Stage {
        self.sweep();
        let want = want.min(F9_MOST_BYTES);
        match self.free.pop() {
            Some(mut s) => {
                for b in s.bytes.iter_mut().take(want) {
                    *b = 0;
                }
                s
            }
            None => F9Stage { bytes: vec![0; want], status: F9ReaderStatus::Completed },
        }
    }

    fn held(&self) -> usize {
        self.free.len() + self.waiting.len()
    }
}

/// THE DEFECT: recycle at submit — no reader check; two per-list caps
/// double the residency.
const F9_LIST_CAP: usize = 64;

#[derive(Default)]
struct F9NaivePool {
    free: Vec<F9Stage>,
    waiting: Vec<F9Stage>,
}

impl F9NaivePool {
    fn submit(&mut self, s: F9Stage) {
        if self.free.len() >= F9_LIST_CAP {
            self.free.remove(0);
        }
        self.free.push(s); // straight back to free — nothing checked
    }

    fn take(&mut self) -> F9Stage {
        self.free
            .pop()
            .unwrap_or_else(|| F9Stage { bytes: vec![0; 8], status: F9ReaderStatus::Completed })
    }

    fn held(&self) -> usize {
        self.free.len() + self.waiting.len()
    }
}

#[test]
fn f9_defect_the_submitted_stage_is_reused_under_a_live_blit() {
    let mut pool = F9NaivePool::default();
    pool.submit(F9Stage { bytes: vec![7; 8], status: F9ReaderStatus::InFlight });
    let reused = pool.take();
    assert_eq!(
        reused.status,
        F9ReaderStatus::InFlight,
        "handed out under an in-flight blit — the torn-read class"
    );
}

#[test]
fn f9_defect_two_per_list_caps_hold_twice_the_budget() {
    let mut pool = F9NaivePool::default();
    for i in 0..(F9_LIST_CAP * 2) {
        let stage = F9Stage { bytes: vec![i as u8; 8], status: F9ReaderStatus::Completed };
        if i < F9_LIST_CAP {
            pool.submit(stage);
        } else {
            pool.waiting.push(stage); // the second list grows to its own cap
        }
    }
    assert_eq!(pool.held(), 128, "64 + 64 across two lists — the total doubled the budget");
}

#[test]
fn f9_reuse_is_gated_on_reader_completion() {
    let mut pool = F9Pool::default();
    pool.put(F9Stage { bytes: vec![9; 8], status: F9ReaderStatus::InFlight });
    pool.sweep();
    assert_eq!(pool.free.len(), 0, "an in-flight reader releases nothing");
    let fresh = pool.take(4);
    assert_eq!(fresh.bytes.len(), 4, "the pool minted fresh instead of recycling");
    assert!(fresh.bytes.iter().all(|&b| b == 0), "the fresh stage is zeroed too");
    pool.waiting[0].status = F9ReaderStatus::Completed;
    pool.sweep();
    assert_eq!(pool.free.len(), 1);
    let recycled = pool.take(4);
    assert!(recycled.bytes[0..4].iter().all(|&b| b == 0), "the recycled stage is zeroed on take");
}

#[test]
fn f9_faulted_also_releases_and_the_first_unfinished_stops_the_scan() {
    let mut pool = F9Pool::default();
    pool.put(F9Stage { bytes: vec![1; 8], status: F9ReaderStatus::Completed });
    pool.put(F9Stage { bytes: vec![2; 8], status: F9ReaderStatus::InFlight });
    pool.put(F9Stage { bytes: vec![3; 8], status: F9ReaderStatus::Faulted });
    pool.sweep();
    assert_eq!(pool.free.len(), 1, "only the leading completed stage released");
    assert_eq!(pool.waiting.len(), 2, "the first unfinished reader stopped the FIFO scan");
    assert_eq!(pool.waiting[0].status, F9ReaderStatus::InFlight);
    assert_eq!(pool.waiting[1].status, F9ReaderStatus::Faulted, "a later finished reader stays behind the fence");
}

#[test]
fn f9_one_combined_cap_with_free_then_oldest_eviction() {
    let mut pool = F9Pool::default();
    for i in 0..F9_MOST_HELD {
        pool.put(F9Stage { bytes: vec![i as u8; 8], status: F9ReaderStatus::InFlight });
    }
    assert_eq!(pool.held(), F9_MOST_HELD);
    // no free member: the oldest waiting one goes.
    pool.put(F9Stage { bytes: vec![0; 8], status: F9ReaderStatus::InFlight });
    assert_eq!(pool.held(), F9_MOST_HELD, "the oldest waiting stage was evicted at the cap");
    // a free member exists: it goes first — no reader attached.
    pool.waiting[0].status = F9ReaderStatus::Completed;
    pool.sweep();
    assert_eq!(pool.free.len(), 1);
    pool.put(F9Stage { bytes: vec![0; 8], status: F9ReaderStatus::InFlight });
    assert_eq!(pool.held(), F9_MOST_HELD, "the free stage was released first");
    assert_eq!(pool.free.len(), 0);
}

#[test]
fn f9_prompt_sized_stages_bypass_the_pool() {
    let mut pool = F9Pool::default();
    pool.put(F9Stage { bytes: vec![0; F9_MOST_BYTES + 1], status: F9ReaderStatus::Completed });
    assert_eq!(pool.held(), 0, "larger stages never stay resident");
}
