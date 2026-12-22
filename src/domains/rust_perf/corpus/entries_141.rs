//! Batch 474 tranche 2 — the PcificLtd/perence serving-scheduler + cache
//! `rust_perf` half (Plan 452 T2.2 + the T2.3 face-or-rule adjudication;
//! Research 486). FOUR rules, `entries_141`, all from ONE source:
//!
//! github.com/PcificLtd/perence — the from-scratch Rust + CUDA serving
//! engine for Qwen4-35B-A3B-NVFP4 + `DFlash2` @ pin
//! `72e5739f161b5900a9305ee667d2bcfee42be761` (MIT — Pcific Marketplaces
//! Ltd; outbound-PR lane OPEN in principle, though this is a
//! from-scratch engine: the mined content is their own decisions, not
//! fix-shaped leads against a third party — the P113 fix-space check
//! mostly N/A; WIP-repo caveat: self-described "under active
//! architectural overhaul ... until V12 is tagged", so the PIN is
//! load-bearing; T0 shallow re-clone `.raw/perence` 2026-12-08, HEAD ==
//! pin VERIFIED by this lane — `72e5739 Scrub local paths and host
//! names from experiment logs` — before authoring).
//!
//! NO GOAT CELLS ARE OWED BY THIS TRANCHE: every rule here is
//! suggestion-only NotBenchable-by-domain (`bench_spec: None`) — the win
//! metrics live in a serving engine's queue/pool/pin-table behavior, not
//! on a time axis the corpus validator can host (the dial9/Batch-136
//! annotation class); the R14 demote clause was pre-registered and is
//! ADJUDICATED IN THE TRANCHE — see R14's notes.
//!
//! R13 `chunked-prefill-stall-isolation-cadence` (concurrency — the
//! serving-SCHEDULER family seed, corpus-ZERO before this batch): a
//! chunked prefill ages its (chunk-width, decode-ticks-between-chunks)
//! cadence on a measured ladder — small chunks interleaved often while
//! the ITL impact stays under the bar, widening as the prompt ages so
//! no long prompt can ever starve; background admissions gate on a
//! DECAYED stall-share EWMA (prefill stalls under a fixed share of
//! recent decode time) with a starvation-escape wait and a
//! once-per-tick cap.
//!
//! R14 `budgeted-queue-drain-min-one-floor` (io): a queue drain inside
//! a live-service tick carries a per-tick BUDGET with a min-1 progress
//! floor (`for _ in 0..budget.max(1)`), the budget TIME-DERIVED for
//! expensive items (remaining stall budget minus the fixed sweep floor,
//! divided by per-item cost, aligned and floored). The bare-if shape is
//! carried ONLY as the source's own failure witness, never the law.
//!
//! R16 `auto-prefix-pin-tenant-scoped-claims` (caching): a leading
//! system block is AUTO-DETECTED and pinned under a guard stack —
//! minimum prompt length, whole pages, image-token veto, a free-page
//! gate, per-run TTL claims (a run's re-claim replaces its own earlier
//! one), a length-prefixed tenant-tagged key domain with exact-token
//! verify, and a deletion generation stamped at admission so a run
//! deleted mid-prefill never pins.
//!
//! R17 `admission-completion-headroom-checked-not-reserved` (caching —
//! the Plan-452 T2.3 face-or-rule adjudication LANDED AS A RULE): an
//! admission checks that the pool can also hold a capped slice of the
//! request's ANSWER pages before it starts — the pages are checked, NOT
//! reserved (only the prompt pages leave the pool at admission). The
//! opposite polarity of `entries_58`'s write-path reserve law is the
//! deliberate design and is adjudicated in-rule both directions.
//!
//! NOTHING INVENTED — every quote re-read at the clone at the pin
//! `72e5739f` by this authoring lane (T0 duty), every corpus claim a
//! live grep recorded in the rule notes. The faces of this tranche ride
//! the owner rules' notes in their own files (`entries_15`, `entries_05`,
//! `entries_37`, `entries_119`, `entries_129`, `entries_133`, sec corpus) —
//! count-neutral, never a yield row.

use crate::domains::rust_perf::PerfRule;

#[allow(clippy::too_many_lines)] // data table: four rules' full context_notes
pub fn b474_t2_rules() -> Vec<PerfRule> {
    vec![
        // ── R13 — the chunked-prefill stall-isolation cadence (the
        // serving-scheduler family seed). ──────────────────────────────
        PerfRule {
            rule_id: "chunked-prefill-stall-isolation-cadence".to_string(),
            name: "a chunked prefill running beside live decode streams → an AGING cadence over (chunk-width, decode-ticks-between-chunks) — start small and interleaved (a 128-token chunk every 20 decode ticks, an ITL impact bounded at ~+20% on the short streams), then widen on a measured ladder as the prompt ages (256×4 at 5 s, the widest 1:1 at 10 s) so no long prompt can ever starve; a second queued long prompt collapses the ladder to full chunks 1:1 (the burst posture); and every BACKGROUND admission gates on a DECAYED stall-share EWMA — prefill stalls under a fixed share (~35%) of recent decode time, at most one background admission per tick, with a starvation-escape wait that admits a long-waiting job whatever the share".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r"// THE DEFECT: the background prefill runs ungated beside live
// decode — every queued prompt prefills back-to-back at full width
// whenever a slot frees, so a burst of prefills freezes every live
// stream for the whole burst (the stall share pins near 1.0), and a
// long prompt either prefills at full width (a seconds-long stall on
// every short stream) or never progresses at all (starvation).
#![allow(dead_code)]

#[derive(Clone, Copy, PartialEq)]
enum Priority {
    Interactive,
    Background,
}

fn chunk_width() -> usize {
    2048 // always full width
}

/// THE DEFECT: no stall budget — a background job admits whenever the
/// queue has it, however hot the decode streams' stall share is.
fn admits_ungated(priority: Priority, background_admitted_this_tick: usize) -> bool {
    let _ = background_admitted_this_tick;
    true == (priority == Priority::Background) || priority == Priority::Interactive
}

/// THE DEFECT: a fixed cadence — the long prompt waits for a full-width
/// chunk that never comes while short streams decode, or stalls them all.
fn cadence_fixed(_waited_ms: f64) -> (usize, usize) {
    (2048, 1)
}"
                .to_string(),
            fixed_code: r"// THE LAW: the cadence AGES on a measured ladder and every
// background admission gates on a decayed stall-share EWMA with a
// starvation escape and a once-per-tick cap. Small chunks interleaved
// often while the ITL impact stays under the bar; wider and rarer as
// the prompt ages so it cannot starve; a queued second long prompt
// collapses the ladder to the burst posture; interactive always admits.
#![allow(dead_code)]

const BASE_CHUNK: usize = 2048;
const MIN_CHUNK_FLOOR: usize = 64;
const AGE_MS_SLOW: f64 = 5_000.0;
const AGE_MS_FAST: f64 = 10_000.0;
const STALL_SHARE_MAX: f64 = 0.35;
const STALL_ESCAPE_WAIT_MS: f64 = 1_500.0;
const STALL_DECAY: f64 = 0.9;

#[derive(Clone, Copy, PartialEq)]
enum Priority {
    Interactive,
    Background,
}

/// The aging ladder: (chunk_tokens, decode_ticks_per_chunk).
fn cadence(
    decoding: usize,
    pending_long_count: usize,
    base_chunk: usize,
    unified_memory: bool,
    waited_ms: f64,
) -> (usize, usize) {
    if decoding == 0 {
        return (base_chunk.max(MIN_CHUNK_FLOOR), 1);
    }
    if !unified_memory {
        return (1024usize.max(MIN_CHUNK_FLOOR), 1); // discrete: active chunk every tick
    }
    if pending_long_count >= 1 {
        return (base_chunk.max(256), 1); // burst posture: full chunks 1:1
    }
    if decoding >= 2 {
        if waited_ms >= AGE_MS_FAST {
            (512usize.min(base_chunk.max(256)), 1)
        } else if waited_ms >= AGE_MS_SLOW {
            (256, 4)
        } else {
            (128, 20)
        }
    } else {
        (256, 4)
    }
}

/// The rolling stall share: admissions record stall ms, decode ticks
/// decay BOTH sums; the share is stall / (stall + decode), 0 before any.
#[derive(Default)]
struct StallBudget {
    recent_stall_ms: f64,
    recent_decode_ms: f64,
}

impl StallBudget {
    fn record_stall(&mut self, ms: f64) {
        self.recent_stall_ms += ms;
    }

    fn record_decode_tick(&mut self, ms: f64) {
        self.recent_stall_ms *= STALL_DECAY;
        self.recent_decode_ms = self.recent_decode_ms * STALL_DECAY + ms;
    }

    fn stall_share(&self) -> f64 {
        let total = self.recent_stall_ms + self.recent_decode_ms;
        if total > 0.0 {
            self.recent_stall_ms / total
        } else {
            0.0
        }
    }
}

/// The admission gate: interactive always; background at most once per
/// tick and only under the stall-share bar OR past the escape wait.
fn stall_budget_admits(
    priority: Priority,
    stall_share: f64,
    waited_ms: f64,
    background_admitted_this_tick: usize,
) -> bool {
    priority == Priority::Interactive
        || (background_admitted_this_tick == 0
            && (stall_share < STALL_SHARE_MAX || waited_ms >= STALL_ESCAPE_WAIT_MS))
}"
                .to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain — the win metric (worst-case ITL / stall share under load) lives in a serving engine's admission queue, not on a time axis the corpus validator can host; the source's own head-to-head row is the evidence of record, quoted below. THE SERVING-SCHEDULER FAMILY SEED: the corpus had ZERO chunked-prefill / stall-isolation owners before this batch (Research 486; re-verified by this lane's greps, below). SOURCE: PcificLtd/perence @ 72e5739f161b5900a9305ee667d2bcfee42be761 (MIT — Pcific Marketplaces Ltd; T0 shallow re-clone .raw/perence 2026-12-08, HEAD == pin VERIFIED by this lane — '72e5739 Scrub local paths and host names from experiment logs'; WIP-repo caveat: 'under active architectural overhaul ... until V12 is tagged' — mining re-clones AT the pin). THE LAW, verbatim at the pin (crates/qwen4-server/src/gpu_engine.rs): the ladder doc at :1838-1841 — '/// - Unified-memory GB10 with a lone long prompt arriving into `decoding >= 2` active short streams: / ///   starts at `128`-token chunks every `20` decode ticks (`<= +20%` ITL impact on short streams), / ///   then ages to `(256, 4)` after `5,000 ms` and `(512, 1)` after `10,000 ms` so no long prompt / ///   can ever starve.' — implemented by `resolve_chunked_prefill_cadence` (:1842) with the burst collapse at `pending_long_count >= 1` ('Unified-memory GB10 with multiple long prompts queued ... full `base_chunk` (`2048`-token) chunks `1:1` to halve weight-streaming overhead and slash TTFT', doc :1835-1837), the discrete-GPU pass-through (`if !unified_memory { return (resolve_active_prefill_chunk(...), 1) }`), and the idle return `(base_chunk.max(64), 1)`. The admission constants (:4037-4043): `pub const STALL_BUDGET_MAX_SHARE: f64 = 0.35;` ('Background admissions while slots decode wait until prefill stalls are below this share of recent decode time.'), `pub const STALL_BUDGET_MAX_WAIT_MS: f64 = 1500.0;` ('A background job that waited this long is admitted whatever the stall share (no starvation).'), `const STALL_SHARE_DECAY: f64 = 0.9;` ('Per-tick decay of the rolling stall / decode times: an event 10 ticks old weighs `0.35`.'). The gate fn (:4049-4057, verbatim body): `priority == ...::Interactive || (background_admitted_this_tick == 0 && (stall_share < STALL_BUDGET_MAX_SHARE || waited_ms >= STALL_BUDGET_MAX_WAIT_MS))` under the doc 'A `Background` job is admitted at most once per decode tick, and only while prefill stalls take under [`STALL_BUDGET_MAX_SHARE`] of recent decode time or once it has waited [`STALL_BUDGET_MAX_WAIT_MS`]: a burst of 32 background prefills would otherwise freeze every live stream for the whole burst.' The EWMA (:4758-4776): `record_decode_stall(ms)` adds to `recent_stall_ms`; `record_decode_tick(ms)` does `self.recent_stall_ms *= STALL_SHARE_DECAY; self.recent_decode_ms = self.recent_decode_ms * STALL_SHARE_DECAY + ms;`; `recent_stall_share()` reads `recent_stall_ms / (recent_stall_ms + recent_decode_ms)` ('Share of recent wall time live streams spent waiting on prefills (`0` before any)'). The consumption site (:7313-7317): the admission loop reads `waited = waiting_since.get(&job.job_id)...` and calls `stall_budget_admits(priority, sched.recent_stall_share(), waited, background_admitted)` — a refusal pushes the job back and breaks the tick. The interleaved admission budget above it (:4838-4860 `admit_chunked_prefill_budget_with_limit`): 'oldest first while their prompts sum to at most one prefill chunk (always at least one, so a long prompt still progresses)' — the pacing half that pairs with this gate. The first-chunk-cadence comment (:7331-7332): 'The first chunk follows the same cadence as every later one: its width, and the decode ticks the live streams get before the second chunk.' THE H2H WITNESS (their own published row, quoted for evidence of the win class): experiments/INDEX.md exp-046 (:63), 'Mixed short+4K max ITL: Perence `143.8 ms` vs Basalt `1,360.1 ms` (`9.46x`)' — the stall-isolation cadence is one of the mechanisms behind that row (the engine publishes losses on other rows of the same table — long uncached prefill — the evidence is honest, not curated). THE ATOM: a prefill running beside decode is a latency SCHEDULING problem, not a throughput one — the cadence must spend the decode budget in small measured slices (bounded ITL impact per slice) while a measured aging ladder guarantees the long prompt cannot starve (widen on age, never a fixed patience counter), and the background admission gate prices each slice against the DECAYED stall share of recent decode time so a burst cannot pin the share near 1.0; the decay (0.9 per tick) makes the gate react to RECENT stalls, not a lifetime average. RUST SHAPE: a pure cadence fn over (decoding, pending_long_count, base_chunk, unified_memory, waited_ms) -> (chunk, ticks_per_chunk); an EWMA pair with per-tick decay; a gate fn with the once-per-tick counter; the admission loop consuming all three. REGIME: any prefill/ingest/batch job interleaved with live latency-critical streams under one compute budget (serving engines, embedding re-indexers, video transcode queues feeding live playback). ANTI-REGIMES: batch-only systems (no live streams — run full chunks, the cadence is inert); discrete high-bandwidth GPUs where the stall per chunk is small enough to run full chunks (the source's own discrete posture — measure, never assume); workloads where prefill cannot be chunked at all (atomic jobs need the escape-wait clause alone). DEDUP (live greps at HEAD 2026-12-08, 3+ vocabularies, rust_perf + kernel_opt): 'chunked.prefill' hits are kernel_opt entries_gpu_08 (a ref_shape comment about chunked-prefill residual tails) and entries_gpu_20 (a fixed token chunk per command buffer — GPU command-buffer CHUNKING, a dispatch axis) — ZERO owners of the stall-isolation CADENCE; 'stall.budget|stall.share|stall.isolation|ITL' ZERO owners (the 'stall' hits are Nagle-stall latency prose and transfer-stall custody, different senses); 'interleaved admission|admission cadence|aging ladder' ZERO owners. The serving-SCHEDULER subfamily (chunked prefill cadence, budgeted drain, admission headroom, prefix pin) was named corpus-ZERO by Research 486 and is seeded by this batch's R13/R14/R16/R17 — each its own axis, composed never merged. UPSTREAM: PRESENT at the pin — the engine's own landed decision, decision content, never a PR lead. Fixture: b474_t2_perf_fixtures.rs f474_r13a-r13d (the aging ladder, the EWMA decay + share read, the starvation escape + once-per-tick, the ungated-burst tamper crossing the bar). Plan 452 / Research 486. Batch 474.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R14 — the budgeted queue drain with the min-1 floor. ───────
        PerfRule {
            rule_id: "budgeted-queue-drain-min-one-floor".to_string(),
            name: "a work queue drained inside a tick that also owes latency to something else (live streams, a deadline loop) → drain at most a per-tick BUDGET with the loop spelled `for _ in 0..budget.max(1)` so a non-empty queue ALWAYS progresses at least one item, the budget TIME-DERIVED for expensive items (remaining stall budget minus the fixed sweep floor, divided by per-item cost, aligned down and floored), and never the bare-if shape (one item per tick) nor the unbounded while (drain until empty): the first starves the queue, the second starves the tick's other tenant".to_string(),
            category: "io".to_string(),
            buggy_code: r"// THE DEFECT (both poles): the bare-if drain pops exactly ONE item
// per tick — a deep queue waits depth ticks (the source's exp-009
// measured `4.15 s` of queue_wait from exactly this shape); the
// unbounded while pops until empty — one fat burst starves the tick's
// other tenant (live decode) for the whole drain. And a budget formula
// that can return 0 on a non-empty queue stalls the queue forever.
#![allow(dead_code)]

fn drain_bare_if(queue: &mut std::collections::VecDeque<u32>) -> usize {
    if let Some(item) = queue.pop_front() {
        std::hint::black_box(item);
        1
    } else {
        0
    }
}

fn drain_unbounded(queue: &mut std::collections::VecDeque<u32>) -> usize {
    let mut n = 0;
    while let Some(item) = queue.pop_front() {
        std::hint::black_box(item);
        n += 1;
    }
    n
}

/// THE DEFECT: a budget estimate that can floor to zero.
fn budget_can_be_zero(available_ms: f64, floor_ms: f64, per_item_ms: f64) -> usize {
    ((available_ms - floor_ms).max(0.0) / per_item_ms).floor() as usize
}"
                .to_string(),
            fixed_code: r"// THE LAW: the loop spells the floor — `for _ in 0..budget.max(1)` —
// so a computed budget of 0 still grants one item of progress; the
// budget itself is TIME-DERIVED for expensive items (what fits in the
// remaining stall budget after the fixed sweep floor, per-item cost,
// aligned and capped); the drain stops at the queue's end.
#![allow(dead_code)]

const DRAIN_CAP: usize = 4;

fn budgeted_drain(queue: &mut std::collections::VecDeque<u32>, budget: usize) -> usize {
    let mut drained = 0usize;
    for _ in 0..budget.max(1) {
        match queue.pop_front() {
            Some(item) => {
                std::hint::black_box(item);
                drained += 1;
            }
            None => break,
        }
    }
    drained
}

/// The time-derived budget: remaining stall budget minus the fixed
/// sweep floor, divided by per-item cost, aligned down to a step and
/// clamped; the CALLER still applies the min-1 floor at the loop.
fn budget_from_time(
    available_ms: f64,
    floor_ms: f64,
    per_item_ms: f64,
    align: usize,
    cap: usize,
) -> usize {
    let avail = (available_ms - floor_ms).max(0.0);
    let raw = (avail / per_item_ms.max(1e-9)).floor() as usize;
    ((raw / align.max(1)) * align.max(1)).clamp(1, cap.max(1))
}"
                .to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (queue-shape decision content — the win is queue_wait under load, not a validator-hostable time axis; the dial9/Batch-136 annotation class). GENERICITY DISCLOSED per the plan: the transcribable content is the per-tick BUDGET + the min-1 progress floor + the time-derived budget for expensive items — NEVER a bare while-vs-if pedantry; the bare-if is the source's own failure witness, carried only as the anti-regime. SOURCE: PcificLtd/perence @ 72e5739f161b5900a9305ee667d2bcfee42be761 (MIT; T0 re-clone verified HEAD == pin by this lane; WIP caveat until V12). THE LAW, verbatim at the pin: the loop at crates/qwen4-server/src/gpu_engine.rs:7273 — `for _ in 0..budget.max(1) {` — inside the interleaved admission block whose comment (:7256-7258) reads 'Interleaved admission: at most about one prefill chunk of prompts per decode round, / within the stall budget while slots decode. Skip new admissions when we already ran a / background chunk this tick so active decode slots always get a turn next.' The budget comes from `sched.admit_chunked_prefill_budget_with_limit(decoding_at_start, &order, admit_limit).min(backend.max_new_admits_per_tick(decoding_at_start))` (:7268-7271); the budget fn (:4838-4860) counts 'oldest first while their prompts sum to at most one prefill chunk (always at least one, so a long prompt still progresses)' — the min-1 intent stated in ITS doc too; the loop body breaks on an empty queue (`let Some(job) = take_next_concurrent_job_srpt_lpm(...) else { break; }`) and on the just-started-decoding guard. The TIME-DERIVED budget for expensive items: crates/qwen4-server/src/adaptive_ecu.rs:311-344 `plan_prefill_chunk` — doc 'Computes stall-budget prefill chunk size `P` (multiple of 16, clamped `[256, 4096]`) and whether prefill rows may piggyback onto the current decode step without crossing `B_cliff`.' — the body: `let avail_ms = (stall_budget_ms - self.full_sweep_floor_ms - kv_overhead_ms).max(0.0); let raw_rows = (avail_ms / self.prefill_ms_per_tok).floor() as usize; let aligned = ((raw_rows / 16) * 16).clamp(256, cap.max(256));` — the stall budget spent down to the fixed sweep floor, divided by per-token cost, aligned to 16, clamped; plus the piggyback arm when decode is already past the direct-MoE cliff ('adding prefill rows pays only the compute slope ... instead of triggering a 2.3x cliff'). THE FAILURE WITNESS (their own experiment log, byte-verified): experiments/INDEX.md exp-009 row (line 24), the lessons cell verbatim: '`if` instead of `while` queue drain caused `4.15 s` `queue_wait_us`, and unchunked Interactive 3.5K prefill caused `990 ms` mixed ITL spike!' — the bare-if pole measured on hardware; the unbounded pole is the ITL spike the stall budget exists to bound (R13's law). THE ATOM: a drain inside a shared tick is a BUDGET problem with a PROGRESS floor — the budget bounds what one tick spends (the other tenant keeps its slice), the floor guarantees the queue cannot stall (a computed budget of 0 still grants one item), and the floor must ride the LOOP (`budget.max(1)` at the iteration count), never inside the estimate where it can be argued away. RUST SHAPE: `for _ in 0..budget.max(1)` over a pop-front with an empty-queue break; the budget a pure fn of (available_ms, fixed_floor_ms, per_item_ms, align, cap). REGIME: admission queues, job queues, event pumps — any drain sharing a tick with latency-owing work. ANTI-REGIMES: dedicated-worker queues (no other tenant — drain unbounded, it is just throughput); single-item semantically (the queue IS the pacing); budgets so large the cap never binds (the floor still applies — keep it). DEDUP (live greps at HEAD 2026-12-08, 3+ vocabularies, rust_perf + kernel_opt + sec): the three named owners own the OTHER axes, composed both directions — `sq-overflow-lane-drains-before-next-submit` (entries_118, B446) owns the DRAIN-BEFORE-NEXT-SUBMIT ORDER axis (when to drain relative to new submissions + the in-flight accounting; THIS owns HOW MUCH per tick — compose: an SQ lane drains a bounded budget before re-arming, neither law implies the other); `await-boundary-breaks-write-coalescing-window` (entries_122, B452) owns the ATOMICITY-WINDOW axis (what one write span covers across a suspension; THIS owns the tick's work allowance — compose: a budgeted drain between awaits is exactly that window's shape, the budget is the addition); `streaming-first-chunk-emits-before-the-batch-threshold` (entries_128, B460) owns the HEAD-vs-STEADY axis (the first item emits by position, steady chunks keep the batch; THIS generalizes 'the head never waits for the batch' into the min-1 floor + the tick budget — compose). 'budget.max|per.tick budget|drain budget|min.one progress' ZERO owners at HEAD. UPSTREAM: PRESENT at the pin, decision content, never a PR lead. THE PRE-REGISTERED DEMOTE-TO-FACE CLAUSE (Research 486 honest caveat 4, gate round 1 endorsement): demote R14 to a rider face if the fixture cannot carry the bounded-drain content honestly — ADJUDICATED BY THIS LANE: THE RULE STANDS, the clause does NOT fire — b474_t2_perf_fixtures.rs carries the budget + min-1 floor (f474_r14a), the time-derived expensive-item budget (f474_r14b), and the two poles as the anti-regime arms only (f474_r14c: bare-if starves a 40-deep queue 4x the budgeted drain; unbounded-while drains 10x the cap in one tick), so the law is bounded, law-shaped content, never loop-shape pedantry. Plan 452 / Research 486. Batch 474. FACE (Batch 580, Plan 579 / Research 585 — the snapshot-bounded drain instance, count-neutral — cloudflareresearch/infire @ `eab00796` Apache-2.0): infire-server/src/batcher.rs:478-493 verbatim: `fn drain_control(&mut self) { // Snapshot depth so sustained control traffic cannot starve GPU work.` then `let queued = receiver.len(); for _ in 0..queued { ... let Ok(command) = receiver.try_recv() else { break; }; self.handle_control(command); } }` — the control channel is drained at most `receiver.len()` commands per tick, the length SNAPSHOTTED before the loop: control traffic arriving DURING the drain waits for the next tick, so sustained control load cannot starve the batch-build/GPU work. The bound complement of this rule's min-one floor: the floor guarantees the drain makes progress, the snapshot cap guarantees the tick terminates. Quotes re-verified at the pin this session. Count-neutral.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R16 — the auto-detected tenant-scoped prefix pin. ──────────
        PerfRule {
            rule_id: "auto-prefix-pin-tenant-scoped-claims".to_string(),
            name: "a prompt cache that pins a leading system block for reuse → AUTO-DETECT the block (minimum prompt length, one-or-more consecutive system turns through their close tokens, whole-page rounding DOWN, an image-token veto) and pin it under a guard stack: a free-page gate so pinning only happens while the pool has room to spare, per-run TTL CLAIMS where a run's re-claim replaces its own earlier deadline, a length-prefixed tenant-TAGGED key domain so the same system text never aliases across tenants (the anonymous scope its own key), an EXACT-TOKEN verify on every lookup so a key collision never aliases, and a deletion generation STAMPED AT ADMISSION so a run deleted mid-prefill never pins — with the read/CoW-share right separated from the write/pin right".to_string(),
            category: "caching".to_string(),
            buggy_code: r"// THE DEFECT: the system prefix is pinned globally — the first
// request's system text lands in the cache under a bare token hash,
// any later request with the same hash aliases it: another TENANT's
// request reads it (cross-tenant leak), a request whose tokens merely
// hash-collide reads the wrong pages (silent corruption), a deleted
// run's snapshot stays pinned forever, and pinning runs even when the
// pool is nearly full — evicting live streams' pages to keep a
// system prompt warm.
#![allow(dead_code)]

use std::collections::HashMap;

struct CacheBuggy {
    pins: HashMap<u64, Vec<i32>>,
}

impl CacheBuggy {
    fn pin(&mut self, tokens: &[i32]) {
        let key = fold_tokens(tokens);
        self.pins.entry(key).or_insert_with(|| tokens.to_vec());
    }

    fn lookup(&self, tokens: &[i32]) -> bool {
        self.pins.contains_key(&fold_tokens(tokens))
    }
}

fn fold_tokens(tokens: &[i32]) -> u64 {
    tokens.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, t| {
        (h ^ (*t as u64)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

/// THE DEFECT: pin admission ignores the pool's room.
fn pin_admitted_buggy(_free_pages: usize) -> bool {
    true
}
"
                .to_string(),
            fixed_code: r"// THE LAW: the leading system block is auto-detected and pinned under
// a guard stack — free-page gate, per-run TTL claims (re-claim
// replaces), a length-prefixed tenant-tagged key domain (the anonymous
// scope its own key), an exact-token verify on every lookup, and a
// deletion generation stamped at admission.
#![allow(dead_code)]

const PAGE_TOKENS: usize = 16;
const AUTO_MIN_PROMPT_TOKENS: usize = 512;
const AUTO_MIN_BLOCK_TOKENS: usize = 256;
const IM_START: i32 = 1;
const IM_END: i32 = 2;
const IMAGE_PAD: i32 = 3;
const MIN_FREE_PAGES: usize = 2048;

/// Rows of `prompt`'s leading system block(s): minimum prompt length,
/// consecutive system turns through their close tokens, whole pages,
/// image tokens veto.
fn auto_system_prefix_tokens(prompt: &[i32], system_role: &[i32]) -> Option<usize> {
    if system_role.is_empty() || prompt.len() < AUTO_MIN_PROMPT_TOKENS {
        return None;
    }
    let mut pos = 0usize;
    let mut last_block_end = 0usize;
    while pos < prompt.len() {
        if last_block_end > 0 && prompt[pos] != IM_START {
            if pos + 1 < prompt.len() && prompt[pos + 1] == IM_START {
                pos += 1;
            } else {
                break;
            }
        }
        let role_end = pos + 1 + system_role.len();
        if prompt.get(pos) != Some(&IM_START)
            || prompt.get(pos + 1..role_end) != Some(system_role)
        {
            break;
        }
        let rel_end = prompt[role_end..].iter().position(|&t| t == IM_END)?;
        last_block_end = role_end + rel_end + 1;
        pos = last_block_end;
    }
    if last_block_end == 0 {
        return None;
    }
    let tokens = last_block_end / PAGE_TOKENS * PAGE_TOKENS;
    (last_block_end >= AUTO_MIN_BLOCK_TOKENS
        && tokens < prompt.len()
        && !prompt[..tokens].contains(&IMAGE_PAD))
        .then_some(tokens)
}

/// Key: the tenant scope is LENGTH-PREFIXED and TAGGED before the
/// tokens — the same text folds to a different key per scope.
fn auto_prefix_key(tenant: Option<&str>, prefix: &[i32]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325 ^ 0x5359_5350_5245_4649;
    let fold = |b: u8, h: &mut u64| {
        *h ^= u64::from(b);
        *h = h.wrapping_mul(0x0000_0100_0000_01b3);
    };
    match tenant {
        None => fold(0, &mut h),
        Some(t) => {
            fold(1, &mut h);
            for b in (t.len() as u64).to_le_bytes() {
                fold(b, &mut h);
            }
            for b in t.as_bytes() {
                fold(*b, &mut h);
            }
        }
    }
    for t in prefix {
        for b in t.to_le_bytes() {
            fold(b, &mut h);
        }
    }
    h
}

#[derive(Clone)]
struct Claim {
    run_id: Option<u32>,
    expires_at: u64,
}

struct AutoPin {
    tenant: Option<String>,
    tokens: Vec<i32>,
    claims: Vec<Claim>,
    /// The deletion generation STAMPED AT ADMISSION: a run deleted
    /// mid-prefill (its live generation advanced) never pins.
    run_generation: u64,
}

impl AutoPin {
    fn matches(&self, tenant: Option<&str>, tokens: &[i32], now: u64) -> bool {
        self.tenant.as_deref() == tenant
            && self.tokens == tokens
            && self.claims.iter().any(|c| c.expires_at > now)
    }

    fn claim(&mut self, run_id: Option<u32>, now: u64, ttl: u64) {
        let expires_at = now + ttl;
        match self.claims.iter_mut().find(|c| c.run_id == run_id) {
            Some(c) => c.expires_at = expires_at,
            None => self.claims.push(Claim { run_id, expires_at }),
        }
    }
}

/// The pin admission gate: room to spare + pin right + not deleted.
fn pin_admitted(
    free_pages: usize,
    allow_pin: bool,
    hint_generation: u64,
    run_live_generation: u64,
) -> bool {
    allow_pin && free_pages >= MIN_FREE_PAGES && hint_generation == run_live_generation
}
"
                .to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (cache-policy decision content — the win is recompute avoided per tenant under a correctness envelope; no validator-hostable time axis). SOURCE: PcificLtd/perence @ 72e5739f161b5900a9305ee667d2bcfee42be761 (MIT; T0 re-clone verified HEAD == pin by this lane; WIP caveat until V12). THE LAW, verbatim at the pin (crates/qwen4-server/src/gpu_engine.rs): the constants — `pub const AUTO_PREFIX_MIN_PROMPT_TOKENS: usize = 512;` ('Shortest prompt whose leading system block is pinned automatically.', :4141), `pub const AUTO_PREFIX_MIN_TOKENS: usize = 256;` ('Shortest leading system block (through its `<|im_end|>`) pinned automatically.', :4143), `pub const AUTO_PREFIX_PIN_MIN_FREE_PAGES: usize = 2048;` ('Free KV pages the pool must still hold for a request to pin its system prefix.', :4145). The detector (:4148-4190 `auto_system_prefix_tokens`), doc verbatim: 'Rows of `prompt`'s leading `system` block(s) worth pinning: the prompt holds at least [`AUTO_PREFIX_MIN_PROMPT_TOKENS`], opens with one or more consecutive `<|im_start|>` + `system_role` turns (including Qwen4's prepended reasoning-effort system block), and their combined closing `<|im_end|>` covers at least [`AUTO_PREFIX_MIN_TOKENS`] rows; rounded down to whole 16-token pages so later requests alias it without a boundary copy. Image tokens inside it rule it out. `None` otherwise.' The key domain (:4192-4206 `auto_system_prefix_key`), doc verbatim: 'Shared-prefix key of an automatically pinned prefix: FNV-1a over its tenant scope and then its tokens, in a domain of its own so it never equals an L1 snapshot key of the same tokens. / The scope is length-prefixed and tagged, so the same system prompt gets a different key in / every tenant and in the anonymous scope. The pin still verifies owner and exact tokens.' — the body folds `[tag, (len,) tenant...] then tokens` (tag 0 = anonymous, 1 = tenant) from the domain-seeded state `0xcbf29ce484222325 ^ 0x5359535052454649`. The verify is IN the owner match (`AutoPinOwner::matches`, :4081-4085): `self.tenant == hint.tenant && *self.prefix == *hint.prefix && self.claims.iter().any(|c| c.expires_at > now)` — tenant, EXACT tokens, and a live claim. The claims (:4087-4100): `claim()` doc 'Adds the claim of `hint`'s run until `now + hint.ttl`, replacing that run's earlier one / (a run's claim lasts until its latest request's deadline).' — `match self.claims.iter_mut().find(|c| c.run_id == hint.run_id) { Some(c) => c.expires_at = expires_at, None => self.claims.push(...) }`; `PrefixClaim { run_id: Option<String>, expires_at: Instant }`. The deletion generation (AutoPrefixHint field doc, :4124): '/// Deletion generation stamped at admission, so a run deleted mid-prefill never pins.' The pin admission site (:6479-6484), comment verbatim: 'The first request with this system prefix pins it while the pool has room to spare, / unless it is read-only / final_turn (`!allow_pin`) or its run was deleted after admission.' — gated on `h.allow_pin && backend.auto_prefix_admitted(&h) && sched.free_kv_pages() >= AUTO_PREFIX_PIN_MIN_FREE_PAGES`. The read/write split (:4208-4231): `auto_prefix_read_allowed` — 'Whether a request may read/CoW-share an existing system prefix pin (separate from write/pin permission): not ZDR and not blind-key encrypted. Read-only (`cache-write: false`) and `final_turn: true` requests still read existing Auto-L1 and CoW pins.'; `auto_prefix_pin_allowed` — 'not ZDR, not blind-key encrypted, has a positive cache lifetime with cache writes enabled, and is not the final turn.' LINE-NUMBER DISCLOSURES (this lane's byte-verification vs the Research-486 citations): auto_system_prefix_key sits at :4192 (Research cited :4191), auto_prefix_read_allowed at :4206-4208 (Research cited :4205-4207), the RDMA failure arms in the same source sit at queues.rs:197-250 (Research cited :197-236) — one- to two-line drifts, disclosed, the quoted text itself VERIFIED. THE ATOM: a shared prefix pin is a TENANT-SCOPED LEASE, not a global cache row — the key domain must make cross-tenant collision impossible by construction (length-prefixed tagged scope BEFORE the tokens), the exact-token verify must make a same-key collision harmless (a lookup compares tokens, never trusts the hash alone), the TTL claims must die with the run that owes them (re-claim replaces the run's own deadline; the latest request's deadline wins), the free-page gate must refuse to spend the pool's slack on pinning, and the admission-stamped deletion generation closes the race where a run is deleted between admission and pin. RUST SHAPE: the detector (Option<usize> over the prompt walk), the key fold over the tagged scope, the owner struct with claims + generation, the admission gate over (free_pages, allow_pin, hint_generation, live_generation), the read/write split fns. REGIME: multi-tenant prompt caches, system-prompt reuse, agent-session caches with per-run lifetimes. ANTI-REGIMES: single-tenant embedded inference (no tenant axis — the scope tag is still cheap insurance, keep it); caches whose keys are the full prompt (no prefix structure to pin); explicit user-managed pins (auto-detection inert — the guard stack still applies). DEDUP (live greps at HEAD 2026-12-08, 3+ vocabularies, rust_perf + kernel_opt + sec): `shared-prefix-junction-pin` (entries_135, B467) owns the JUNCTION-PINNING-FOR-RECOMPUTE-RETENTION axis — a sparse-group cut of an external hit PINS the boundary where the hit ended so the recompute retains the sparse state at the fork (confirmed-only, monotone, fires at zero hits) — ADJUDICATED BOTH DIRECTIONS: that rule pins WHERE a hit ended to make the NEXT recompute retain state; THIS rule decides WHICH prompt block gets pinned AT ALL (auto-detection), WHO may alias it (tenant scope + exact-token verify), FOR HOW LONG (per-run TTL claims), and UNDER WHAT BUDGET (free-page gate + deletion generation) — compose (a perence-style auto pin protects exactly the junctions the entries_135 law marks; neither implies the other); the 'prefix pin' test-comment hits at HEAD are kernel_opt rider annotations ('rider-tolerant prefix pin'), not rules; 'tenant.scope|system prefix|prefix claim|auto.pin' ZERO owners. UPSTREAM: PRESENT at the pin, decision content, never a PR lead. Fixture: b474_t2_perf_fixtures.rs f474_r16a-r16d (the auto-detection incl. the two-turn block + the vetoes, the tenant-scoped key domain + the planted-collision verify, the claims/TTL/free-page gate, the cross-tenant + deleted-run tampers). Plan 452 / Research 486. Batch 474.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R17 — the admission completion headroom (the T2.3
        // face-or-rule adjudication: RULE). ─────────────────────────────
        PerfRule {
            rule_id: "admission-completion-headroom-checked-not-reserved".to_string(),
            name: "an admission into a paged pool whose requests keep GROWING after they start (answers, results, sessions) → admit only while the pool can also hold a CAPPED SLICE of the request's future growth — min(headroom cap, ceil(expected_growth / page)) pages beyond the prompt — the pages CHECKED, never RESERVED: only the prompt pages leave the pool at admission, so concurrent admissions keep their slack spendable; pair the check with the per-tick admission budget (pacing), because an unreserved check bounds each admission while the budget paces the burst".to_string(),
            category: "caching".to_string(),
            buggy_code: r"// THE DEFECT (prompt-only admission): a request starts whenever its
// PROMPT fits. A burst of long-prompt/huge-max_tokens requests fills
// the pool with prompts and leaves no room for the answers — the
// generation truncates mid-stream (mid-JSON in the source's words).
#![allow(dead_code)]

const KV_PAGE_TOKENS: usize = 16;

fn admits_prompt_only(pool_free: usize, prompt_tokens: usize, _max_tokens: usize) -> bool {
    pool_free >= prompt_tokens.div_ceil(KV_PAGE_TOKENS)
}

/// THE DEFECT (the other pole): RESERVING the headroom deducts the full
/// capped answer allowance at admission, over-accounting for the whole
/// generation window and refusing admissions whose real eventual usage
/// would have fit.
fn admit_reserving(pool_free: &mut usize, prompt_tokens: usize, max_tokens: usize) -> bool {
    let headroom = max_tokens.div_ceil(KV_PAGE_TOKENS).min(256); // reserved, not checked
    let need = prompt_tokens.div_ceil(KV_PAGE_TOKENS) + headroom;
    if *pool_free >= need {
        *pool_free -= need;
        true
    } else {
        false
    }
}"
                .to_string(),
            fixed_code: r"// THE LAW: the headroom is CHECKED at admission, never reserved — the
// prompt pages leave the pool, the answer headroom stays spendable;
// the check pairs with the per-tick admission budget that paces the
// burst while live answers grow into real pages.
#![allow(dead_code)]

const KV_PAGE_TOKENS: usize = 16;
const ADMISSION_OUTPUT_HEADROOM_MAX_PAGES: usize = 256;

/// Pages an admission must find free: its prompt pages plus the capped
/// answer headroom. The pages are checked, not reserved.
fn admission_pages_needed(prompt_tokens: usize, max_tokens: usize) -> usize {
    prompt_tokens
        .div_ceil(KV_PAGE_TOKENS)
        .saturating_add(max_tokens.div_ceil(KV_PAGE_TOKENS).min(ADMISSION_OUTPUT_HEADROOM_MAX_PAGES))
}

fn admits_checked(pool_free: usize, prompt_tokens: usize, max_tokens: usize) -> bool {
    pool_free >= admission_pages_needed(prompt_tokens, max_tokens)
}

/// Admission: only the prompt pages leave the pool.
fn admit(pool_free: &mut usize, prompt_tokens: usize, max_tokens: usize) -> bool {
    if admits_checked(*pool_free, prompt_tokens, max_tokens) {
        *pool_free -= prompt_tokens.div_ceil(KV_PAGE_TOKENS);
        true
    } else {
        false
    }
}"
                .to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (pool-admission decision content — the win is truncation-free completion under bursts, no validator-hostable time axis). FACE-OR-RULE ADJUDICATION (Plan 452 T2.3) LANDED AS A RULE — R17, the fourth entry of this file: entries_58 `reserve-then-commit-capacity-accounting` (B324) owns the WRITE-PATH RESERVATION axis — a byte-budgeted store that inserts first and evicts after holds MORE than its budget between the insert and the sweep, so the WRITE reserves the advertised size before it lands and re-measures at commit; THIS owns the ADMISSION-PATH COMPLETION-HEADROOM axis — the request has not started yet, its future growth is estimated and CHECKED against the pool, and the polarity is the deliberate opposite ('checked, not reserved') because the two surfaces differ in kind: a store insert is fine-grained and racing (the reserve must be atomic against the sweep), an admission is coarse-grained and PACED (the per-tick admission budget is the burst bound, and reserving at admission would over-account the whole generation window — the fixture's tamper arm shows the reserve posture refusing a request whose real eventual usage fit). ADJUDICATION BOTH DIRECTIONS: a write-path insert SHOULD reserve (entries_58) and an admission SHOULD check (this rule) — neither law transfers to the other surface; the shared atom is only 'account capacity against the failure you can have at this step' (entries_58: over-budget between insert and sweep; R17: answers truncated mid-generation). SOURCE: PcificLtd/perence @ 72e5739f161b5900a9305ee667d2bcfee42be761 (MIT; T0 re-clone verified HEAD == pin by this lane; WIP caveat until V12). THE LAW, verbatim at the pin (crates/qwen4-server/src/gpu_engine.rs:4021-4033): the constant doc — '/// Most output pages an admission must find free beyond its prompt pages: a request may only / /// start when the pool can also hold `min(256, ceil(max_tokens / 16))` pages of its answer, so a / /// burst of admissions cannot fill the pool and cut answers off mid-JSON. The pages are checked, / /// not reserved.' — `pub const ADMISSION_OUTPUT_HEADROOM_MAX_PAGES: usize = 256;`; the fn `admission_kv_pages_needed(private_prompt_pages, max_tokens) -> usize` = `private_prompt_pages + max_tokens.div_ceil(KV_PAGE_TOKENS).min(ADMISSION_OUTPUT_HEADROOM_MAX_PAGES)`; doc: 'Free KV pages an admission needs: its `private_prompt_pages` plus the output headroom of [`ADMISSION_OUTPUT_HEADROOM_MAX_PAGES`].' THE PACING PAIR (the law does not stand alone): the per-tick admission budget `admit_chunked_prefill_budget_with_limit` (:4838-4860, 'oldest first while their prompts sum to at most one prefill chunk (always at least one, so a long prompt still progresses)') paces admissions across ticks so live answers' real page allocations free up between waves; the headroom check bounds each admission, the budget paces the burst — both in the same admission loop (:7268-7273). THE ATOM: an admission that counts only the prompt promises the pool work it may not be able to finish — the capped slice (min(cap, ceil(max_tokens / page))) prices the future growth WITHOUT spending it, keeping concurrent admissions' slack liquid; the cap is the honesty device (a request with max_tokens 1M does not get to demand a million pages of headroom — it stakes the same capped share as any other). RUST SHAPE: a pure needed-pages fn + an admission gate; answers allocate real pool pages as they generate (the free count reads them), completions release prompt + answer. REGIME: paged pools whose tenants grow after admission (KV serving, session stores, result buffers, plan caches with unbudgeted output). ANTI-REGIMES: fixed-size tenants (no growth — plain capacity check); writes into a byte-budgeted store (entries_58's surface — reserve there, do not check); pools with a hard completion guarantee (preempt + resume instead — the check is still worth keeping as the fast path). DEDUP (live greps at HEAD 2026-12-08, 3+ vocabularies, rust_perf + kernel_opt): entries_58 owns the write-path reserve (adjudicated above, both directions); `prefault-admission-keyed-to-ram-headroom` (entries_05, B139) owns the HOST-RAM prefault admission axis (admit a whole-file WILLNEED by measured RAM headroom — a one-shot resource commit, not a per-tenant growth slice; compose); 'completion headroom|answer pages|admission.*headroom' ZERO owners beyond those. UPSTREAM: PRESENT at the pin, decision content, never a PR lead. Fixture: b474_t2_perf_fixtures.rs f474_r17a-r17c (the checked-not-reserved accounting, the ungated-burst truncation vs the paced+checked zero-truncation simulation over the real pool, the reserve-posture tamper refusing a fitting admission). Plan 452 / Research 486. Batch 474. FACE (Batch 598, Plan 592 / Research 598, count-neutral — the reserve-THEN-checked-fallback instance): Anemll/anemll-forge @ `3a819580db328afd434e47f4c13a9ceea9d0c07e` (MIT, branch `qwen4-35B`, quotes byte-verified at the pin THIS batch) lands the same capacity-failure family at the ALLOCATION surface: research/qwen4/m6_ane/q4_metal4_full.inc.mm:2643-2644 the pre-checked reserve — `static inline bool m4_i8_reserve(id<MTLDevice> dev, id<MTLBuffer> __strong &b, size_t n) { if (!b || b.length < n) b = m4_alloc_metal_buf_no2g(dev, n, MTLResourceStorageModePrivate); return b != nil; }` — allocate only when the buffer is missing or too small, the nil return IS the check; the consumer gate :4057-4058 `const bool use_i8_moe = packed && m4_i8_moe(s, eng, il) && m4_i8_reserve(eng->dev, s->buf_i8_moe, i8_need);` then `const uint32_t group_size = packed ? (use_i8_moe ? 128 : 64) : 32;` — a FAILED reserve falls to the group_size=64 FP16 packed-MoE tier, never aborts (M6_C_OPTIMIZE.md:73 verbatim: 'Pre-checked `m4_i8_reserve` cleanly falls back to `group_size = 64` FP16 packed MoE under memory pressure (never `abort()`).'). THE DELTA beside this rule's checked-not-reserved admission: where a reserve can FAIL on a hard allocation boundary (GPU memory under pressure), the failure routes to a TYPED DEGRADED TIER — correctness-preserving, selected by the same expression that armed the fast tier — instead of refusing the op or aborting; the tier switch IS the count. Compose, never merge: the admission still checks (this rule), the write-path store still reserves (entries_58), and a reserve failure degrades rather than dies (this face). Batch 598 / Plan 592 / Research 598, count-neutral.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
