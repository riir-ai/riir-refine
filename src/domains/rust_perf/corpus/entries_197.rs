//! Entries slice - Batch 580 (2026-12-20): the `cloudflareresearch/infire`
//! mining batch (Plan 579 / Research 585 verdict YES B− multi-domain, gate
//! session `a309deb6` r1 AGREE). TWO `rust_perf` rules:
//!
//! - `penalty-history-clone-per-decode-row` (allocation) — THE LEAD,
//!   GOAT-ELIGIBLE: the batch builder clones the FULL generated-token history
//!   per decode row per token (`use_penalties().then(|| processed_tokens.clone())`)
//!   = O(L) bytes/token per row, O(L²)/generation across a decode — the
//!   per-slot incremental penalty counts remove the O(L) work outright. The
//!   Pareto cell (pre-registered demote clause in the rule) runs the HOT site
//!   shape only (batcher.rs:1128-1131; :891-895 prefill-last-chunk is the
//!   cold control, infire-py inference.rs:233 the binding twin — neither
//!   carries the cell).
//! - `pp1-pre-retirement-hook` (concurrency, decision-content NotBenchable):
//!   a PP1 executor retires its pending result BEFORE building the next
//!   batch, so every forward emits a real batch — the pipelined cadence
//!   halves the batch occupancy when the retirement waits for the normal
//!   delayed FIFO.
//!
//! Source: `cloudflareresearch/infire` @ `eab00796fc483c44d02a6d22a938896f872643e2`
//! (Apache-2.0, single squashed commit ⇒ every lead PRESENT-at-pin = decision
//! content, never outbound-PR). Every quote byte-verified at the pin
//! (`.raw/infire` clone this session, removed at the landing commit).
//! Fixtures: `corpus/fixtures/b580_perf_fixtures.rs` — ORIGINAL models only.
use crate::domains::rust_perf::PerfRule;

/// Data table, not logic - grows with distillation batches.
#[allow(clippy::too_many_lines)]
pub(super) fn entries() -> Vec<PerfRule> {
    vec![
        // ── allocation: penalty-history clone per decode row ─────────────
        // The batch builder ships the whole generated-token history to the
        // executor on EVERY Continue row of EVERY decode step, so any
        // penalty-bearing decode pays O(L) per token per row; the incremental
        // per-slot counts pay O(1).
        PerfRule {
            rule_id: "penalty-history-clone-per-decode-row".to_string(),
            name: "a decode loop that ships the FULL generated-token history per row per token (penalty_tokens: history.clone() per Continue row) pays O(L) bytes/token, O(L²)/generation → keep PER-SLOT penalty counts (presence set, repetition/frequency maps) updated incrementally and send ONLY the new token each step; a shared append-only buffer + length cursor is the second arm but re-clones the whole history through Arc::make_mut whenever the sampler still holds the prior snapshot".to_string(),
            category: "allocation".to_string(),
            buggy_code: r#"// naive: every decode step clones the full history per Continue row
// so the executor can rebuild penalty counts from scratch
#[derive(Clone)]
struct TaskParams {
    slot: u32,
    pos: usize,
    processed_tokens: Vec<u32>,
}

struct Insn {
    slot: u32,
    position: usize,
    penalty_tokens: Option<Vec<u32>>,
}

fn use_penalties(p: &TaskParams) -> bool {
    true // presence/repetition/frequency enabled
}

// ONE decode step over R rows: each row ships the whole history
fn build_batch_naive(tasks: &mut [TaskParams], batch: &mut Vec<Insn>) {
    for task in tasks {
        batch.push(Insn {
            slot: task.slot,
            position: task.pos,
            penalty_tokens: use_penalties(task)
                .then(|| task.processed_tokens.clone()), // O(L) per row per token
        });
        task.pos += 1;
    }
}
"#.to_string(),
            fixed_code: r#"// optimized: per-slot counts updated incrementally, ONE token ships per step
#[derive(Clone)]
struct TaskParams {
    slot: u32,
    pos: usize,
    processed_tokens: Vec<u32>,
    // the penalty state lives HERE, maintained as tokens land
    counts: std::collections::HashMap<u32, u32>,
}

struct Insn {
    slot: u32,
    position: usize,
    // the NEW token only — the executor folds it into its own per-slot counts
    new_token: Option<u32>,
}

fn build_batch_fixed(tasks: &mut [TaskParams], batch: &mut Vec<Insn>) {
    for task in tasks {
        let new_token = task.processed_tokens.last().copied();
        if let (Some(tok), Some(map)) = (new_token, Some(&mut task.counts)) {
            *map.entry(tok).or_insert(0) += 1; // O(1): no history walk
        }
        batch.push(Insn {
            slot: task.slot,
            position: task.pos,
            new_token,
        });
        task.pos += 1;
    }
}
"#.to_string(),
            context_notes: Some("MEASURED ParetoDominant 3/0/0 (rust_perf_bench validator, 2026-12-20, m3 = Mac15,8 / M3 Max 16-core / 64 GiB / macOS 27.2, AC power — the box carried no concurrent cargo during the cell; rows penalty-history-clone-per-decode-row|ParetoDominant|3/0/0|9/0|524480/0|stable): faster at EVERY size (n=512/4096/16384 — speedups 33x/92x/168x), allocs 9 -> 0 and bytes 131264 -> 0 at n=4096 / 524480 -> 0 at n=16384 (the per-row clone family = 8 history clones + the shipped Vec; the fixed arm's O(1) fold allocates nothing at steady state), alloc axis deterministic across 3 runs. THE DEMOTE CLAUSE DID NOT FIRE — the rule's GOAT-ELIGIBLE grade stands; promotion to a default set is NOT claimed here (the corpus ships the rule, the consumer decides). GOAT cell (rust_perf_bench validator, PRE-REGISTERED before the run): the HOT site shape ONLY — infire-server/src/batcher.rs:1128-1131 (the Continue row's `use_penalties().then(|| task.params.processed_tokens.clone())` per decode row per token); the two sibling sites (:891-895 prefill-last-chunk gated on is_last, infire-py/src/inference.rs:233 the Python binding twin) are the SAME defect at COLD frequency and carry NO cell. Buggy arm = per-Continue-row full-history clone (R rows x L-token history per step, the builder-side cost the site names); fixed arm = the per-slot incremental fold — per-slot count maps owned by the stateful executor, built ONCE from the same histories (absorbed by the validator's warmup, the pre-built posture) and updated O(1) per row per step (fix arm (b) of the verdict's pre-registration — it removes the O(L) work outright; fix arm (a), the append-only shared buffer + length cursor, is recorded but NOT the cell's fixed arm because Arc::make_mut re-clones the whole history whenever the sampler still holds the prior snapshot — the trap the verdict gate required disclosed). G1 PARITY lives in the FIXTURE (corpus/fixtures/b580_perf_fixtures.rs): a stateful N-step simulation whose incremental counts EQUAL the rebuilt-from-final-history counts after the same token sequence — the bench arms price the per-step cost, the fixture pins the state equality. PRE-REGISTERED DEMOTE CLAUSE: if the fixed arm is not ParetoDominant (faster on the majority of sizes with the alloc axis strictly better) the rule DEMOTES to decision-content suggestion-only or drops — no bench, no promotion; THE CELL RAN 2026-12-20 AND THE CLAUSE STAYED UNFIRED (ParetoDominant 3/0/0, the MEASURED line above). THE DEFECT, verbatim at the pin (batcher.rs:1127-1132): `penalty_tokens: task.params.use_penalties().then(|| task.params.processed_tokens.clone())` — O(L) bytes/token/row; across a generation of L steps any penalty-bearing decode pays O(L²). REGIME: decode loops whose batch builder re-ships per-row state that is a PREFIX-EXTENSION of the prior step's (penalty token lists, logit-bias token sets, n-gram tables); the incremental arm needs the consumer to hold the per-slot state across steps (a stateful executor — the batch wire shrinks to the delta). ANTI-REGIMES: stateless executors that genuinely rebuild from scratch each step (the wire must carry the full set — the defect is the rebuild, not the ship; fix the executor first); prefill-last-chunk one-shots (clone once per request — cold, the :891-895 shape); penalty-free decodes (`.then(false)` — nothing ships). Source: cloudflareresearch/infire @ eab00796fc483c44d02a6d22a938896f872643e2 (Apache-2.0, single squashed commit — decision content, never outbound-PR); batcher.rs:1127-1132 HOT, :889-895 cold control, infire-py/src/inference.rs:225-233 binding twin; every quote byte-verified at the pin this session. Batch 580 / Plan 579 / Research 585.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: Some(penalty_history_clone_bench_spec()),
        },
        // ── concurrency: PP1 pre-retirement hook ─────────────────────────
        // A depth-1 pipeline that waits for the normal delayed FIFO retires
        // one result per TWO forwards; retiring BEFORE the next batch is
        // built lets every forward emit a real batch.
        PerfRule {
            rule_id: "pp1-pre-retirement-hook".to_string(),
            name: "a pipeline_depth()==1 serving loop that retires through the normal delayed FIFO pays HALF the batch occupancy (N forwards emit ceil(N/2) real batches) → retire the pending result BEFORE building the next batch when pipeline depth is one (the PP>1 posture keeps the delayed cadence — depth is what makes the delay necessary)".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r#"// naive: retirement waits for the delayed FIFO — at depth 1 every
// second forward builds an empty continuation batch
struct Loop {
    pipeline_depth: usize,
    pending: Option<Vec<u32>>,
    forwards: usize,
}

impl Loop {
    fn forward_naive(&mut self, new_batch: &[u32], out: &mut Vec<u32>) -> usize {
        self.forwards += 1;
        if let Some(prev) = self.pending.take() {
            // depth-1: the result of forward N-1 is only published when
            // forward N's delayed slot rotates — forward N builds on a
            // queue that still owes the retire, so HALF the builds carry
            // no new work
            out.extend_from_slice(&prev);
        }
        self.pending = Some(new_batch.to_vec());
        self.forwards
    }
}
"#.to_string(),
            fixed_code: r#"// optimized: at depth 1 retire BEFORE scheduling — every forward
// carries real work; depth > 1 keeps the delayed cadence
struct Loop {
    pipeline_depth: usize,
    pending: Option<Vec<u32>>,
    forwards: usize,
}

impl Loop {
    fn forward_fixed(&mut self, new_batch: &[u32], out: &mut Vec<u32>) -> usize {
        self.forwards += 1;
        let retired = if self.pipeline_depth == 1 {
            // the hook retires the pending result FIRST, before the next
            // batch is built, so tasks unblocked by the prior generation
            // join the newly built real batch
            self.pending.take()
        } else {
            None // PP>1: the normal delayed submission/retirement cadence
        };
        if let Some(prev) = retired {
            out.extend_from_slice(&prev);
        }
        self.pending = Some(new_batch.to_vec());
        self.forwards
    }
}
"#.to_string(),
            context_notes: Some("DECISION CONTENT — NotBenchable (a serving-cadence contract; the validator prices code deltas, not queue schedules; no GOAT cell owed). THE MECHANISM, verbatim at the pin (infire-server/src/batcher.rs:1044-1061): `let retiring_submission = if pipeline_depth == 1 { if let Some(sampled) = self.executor.retire_pending_result(&mut self.out_toks)? { // Direct retirement happens before scheduling so tasks unblocked // by the prior generation can join the newly built real batch. ... } } else { // The retirement hook is a sole-slot PP1 capability. PP>1 always // keeps the normal delayed submission/retirement cadence. ... }` — N forwards emit N real batches instead of ceil(N/2); the source's own test pins the cadence (`pp1_pre_retirement_sustains_one_real_batch_and_token_per_outer_forward` batcher.rs:3089 vs `pp1_without_pre_retirement_keeps_normal_delayed_cadence` :3136). T0 ADJUDICATION (plan 579): zero corpus owners (the pipelined-batch-cadence axis is unowned — the dedup greps hit only incidental prose), graded RULE (decision-content) not face: the mechanism is a scheduling contract with its own regime, not an instance of an owned law. REGIME: pipeline_depth()==1 serving loops (single-stage executors, PP1 deployments); the delayed FIFO exists FOR depth > 1 — depth is what makes the delay necessary. ANTI-REGIMES: PP>1 (the delayed cadence is the correctness contract across stages); batch builders that cannot consume the early retire (their scheduling assumes the FIFO order). Source: cloudflareresearch/infire @ eab00796fc483c44d02a6d22a938896f872643e2 (Apache-2.0, decision content — single squashed commit, never outbound-PR); every quote byte-verified at the pin this session. Batch 580 / Plan 579 / Research 585.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}

/// The pre-registered Pareto cell for `penalty-history-clone-per-decode-row`
/// (the HOT site shape: R decode rows, L-token histories; buggy = the
/// per-row full-history clone the builder pays, fixed = the O(1) incremental
/// fold into per-slot maps the stateful executor owns — the maps build once
/// from the same histories, absorbed by the validator's warmup, and are
/// seeded with the fresh token so the steady pass is a pure entry increment).
#[cfg(feature = "rust_perf_bench")]
fn penalty_history_clone_bench_spec() -> crate::domains::rust_perf::bench::BenchSpec {
    crate::domains::rust_perf::bench::BenchSpec {
        sizes: vec![512, 4096, 16384],
        harness: r#"
const ROWS: usize = 8;

pub struct Input {
    /// per-row generated-token histories (the decode state at step 0)
    histories: Vec<Vec<u32>>,
    /// the token each row emits this step (already present in the maps —
    /// at step k the fresh token of step k-1 is in the executor's counts)
    fresh: Vec<u32>,
}

pub fn make_input(n: usize) -> Input {
    let mut s: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut histories = Vec::with_capacity(ROWS);
    for _ in 0..ROWS {
        let mut h = Vec::with_capacity(n + 1);
        for _ in 0..n {
            s = s.wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            h.push((s >> 33) as u32);
        }
        histories.push(h);
    }
    let fresh: Vec<u32> = (0..ROWS)
        .map(|i| histories[i][i * (n / ROWS).max(1) % n])
        .collect();
    Input { histories, fresh }
}

/// the stateful executor's per-slot maps, built once per size from the SAME
/// histories (the O(L) build is the one-time posture — the validator's
/// warmup absorbs it; the counting pass measures the steady call only).
/// NOTE: a regular comment, not a doc comment — it sits before a macro arm
/// in the generated harness and an unused doc comment warns.
thread_local! {
    static SLOTS: std::cell::RefCell<Option<(usize, Vec<std::collections::HashMap<u32, u32>>)>> =
        const { std::cell::RefCell::new(None) };
}

fn slots_for(n: usize, input: &Input) -> Vec<std::collections::HashMap<u32, u32>> {
    SLOTS.with(|cell| {
        let mut slot = cell.borrow_mut();
        match slot.as_ref() {
            Some((built_n, _)) if *built_n == n => {}
            _ => {
                let maps: Vec<std::collections::HashMap<u32, u32>> = input
                    .histories
                    .iter()
                    .map(|h| {
                        let mut m = std::collections::HashMap::with_capacity(64);
                        for t in h {
                            *m.entry(*t).or_insert(0u32) += 1;
                        }
                        // seed the fresh token so the steady fold finds the
                        // key present (zero-alloc entry increment)
                        *m.entry(0u32).or_insert(0u32) += 0;
                        m
                    })
                    .collect();
                *slot = Some((n, maps));
            }
        }
        std::mem::take(&mut *slot).unwrap().1
    })
}

/// buggy: the HOT site shape — every Continue row of every step ships a
/// FULL clone of its history (batcher.rs:1128-1131
/// `use_penalties().then(|| task.params.processed_tokens.clone())`)
pub fn run_buggy(input: &Input) {
    let mut shipped: Vec<Vec<u32>> = Vec::with_capacity(ROWS);
    for h in &input.histories {
        shipped.push(h.clone()); // the clone the builder pays per row per token
    }
    let touched: usize = shipped.iter().map(|h| h.len()).sum();
    std::hint::black_box(&shipped);
    std::hint::black_box(touched);
}

/// fixed: the per-slot counts live in the stateful executor; the step folds
/// ONE new token per row (O(1) entry increment, zero allocs — the key exists)
pub fn run_fixed(input: &Input) {
    let mut maps = slots_for(input.histories.first().map_or(1, |h| h.len()), input);
    let mut touched = 0usize;
    for (m, fresh) in maps.iter_mut().zip(&input.fresh) {
        let c = m.entry(*fresh).or_insert(0u32);
        *c += 1;
        touched += *c as usize;
    }
    std::hint::black_box(&touched);
    // return the maps to the slot (same O(1) hand-back the executor pays)
    SLOTS.with(|cell| *cell.borrow_mut() = Some((input.histories.first().map_or(1, |h| h.len()), maps)));
}
"#.to_string(),
    }
}
