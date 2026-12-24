//! Batch 545 — the oxil T2 residue pool's head row (`entries_178`; Plan 542 T1,
//! the staging plan filed at the Batch 544 landing). Source: zach0028/oxil @
//! `6d55885b5cc81beb4a5ec89e7634f7aef266ea13` (Apache-2.0, license verified at
//! Plan 520's T0 2026-12-14; re-read first-hand AT THE PIN in a fresh detached
//! worktree this window — the tip has drifted past the 13-commit ancestor state
//! the 544 landing disclosed, and no cited line moved at the pin). R1 = the
//! busy-actor deferral law (concurrency, B+ per the staging readers, pre-registration
//! verdict session `71ccee6b` r1 REVISE → amended and accepted for authoring — the
//! three fixes folded in-rule: the boundary's TWO triggers, the Soft-only post-reclaim
//! re-stamp, the `entries_58` compose row). Suggestion-only NotBenchable-by-domain
//! (the win metric is serving latency under memory pressure on the accelerator
//! host — the dial9/Batch-136 annotation class, not a demotion). Dedup greps
//! re-run at claim HEAD `7146760a8`: {`reclaim_pending`, job boundary, job-boundary,
//! synchronous recovery, inline recovery, reclaim at boundary, defer reclaim} zero
//! owners; the two non-zero hits are different senses (sec `entries_01`'s removed-span
//! recovery-path veto; `entries_86`'s spawn-per-actor anti-regime prose). The
//! companion atom (the enqueue-staleness axis) is the FACE on `entries_141`
//! `admission-completion-headroom-checked-not-reserved` — count-neutral, folded
//! THERE, never re-owned here. Fixtures: `b545_perf_fixtures.rs` (original Rust
//! CPU twins — no source text pasted; the fix spaces are the re-authored
//! MECHANISMS), compiled AND executed standalone at debug AND -O before entry.

use crate::domains::rust_perf::PerfRule;

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn entries() -> Vec<PerfRule> {
    vec![
        // ── R1 — busy-actor-defers-synchronous-recovery-to-job-boundary (the B+ head) ──
        PerfRule {
            rule_id: "busy-actor-defers-synchronous-recovery-to-job-boundary".to_string(),
            name: "a serialized single-writer actor runs synchronous recovery (memory reclamation, cache maintenance) inline ONLY when it has no queued work; under queued work it DEFERS via a sticky once-consumed flag — stamp on pressure, admit on CURRENT measurements, and consume the flag exactly once at the next job boundary (`swap(false)`) where the recovery runs serialized with the job — while the idle case may run inline under a bounded timeout whose expiry re-stamps the flag and falls back to admission on pre-recovery numbers".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r#"// NAIVE: the admission path BLOCKS on recovery. Under Hard pressure with
// jobs already queued, every new admission synchronously drives a full
// reclaim (cache wipes, tier drains) while the actor's queue backs up
// behind it — and two admissions racing the same pressure can both run
// the full reclaim, paying the warm-cache wipe twice for one crisis.
async fn admit(&self, req: Req) -> Result<Slot, Error> {
    let level = self.pressure();
    if level != Ok {
        self.reclaim_all().await;   // INLINE, under queued work: the
    }                               // queue starves behind the sweep
    self.check_admission()
}
"#.to_string(),
            fixed_code: r#"// FIXED: the actor defers. Pressure STAMPS a sticky flag and the
// admission answers from the numbers already in hand — no inline sweep
// while work is queued. The flag is consumed EXACTLY ONCE at the next
// job boundary (`swap(false)`), where the recovery runs serialized with
// that job's own execution. Only an IDLE actor (no queued jobs) may run
// the recovery inline, and even then under a bounded timeout whose
// expiry re-stamps the flag and falls back to admission on the
// pre-recovery numbers. The boundary has TWO triggers: the stamped flag
// OR live pressure at the boundary — either runs the recovery there.
const RECOVERY_TIMEOUT: Duration = Duration::from_millis(500);

fn admit_or_defer(&self, req: Req) -> Result<Slot, Error> {
    let (gpu, phys) = (self.gpu_active(), self.phys_footprint());
    match self.pressure_level(gpu, phys) {
        Ok_ => Ok(self.admit()),
        Soft => {
            self.recovery_pending.store(true, Release);
            Ok(self.admit())
        }
        Hard if self.queued_jobs() > 0 => {
            self.recovery_pending.store(true, Release);
            self.check_admission(gpu, phys) // current numbers; may refuse
        }
        Hard => {
            match self.inline_recovery_bounded(RECOVERY_TIMEOUT) {
                Some((gpu_after, phys_after)) => {
                    let level_after = self.pressure_level_at(gpu_after, phys_after);
                    if level_after == Soft {
                        self.recovery_pending.store(true, Release);
                    }
                    self.check_admission(gpu_after, phys_after)
                }
                Err(_timeout) => {
                    self.recovery_pending.store(true, Release);
                    self.check_admission(gpu, phys) // pre-recovery numbers
                }
            }
        }
    }
}

fn run_job(&mut self, job: Job) {
    let pending = self.recovery_pending.swap(false, AcqRel);
    let pre_level = self.pressure_level_now();
    if pending || pre_level != Ok_ {
        let _ = self.recovery(pre_level == Hard); // fire-and-forget at the
    }                                             // boundary; consumed once
    self.execute(job);
}
"#.to_string(),
            context_notes: Some("MECHANISM (concurrency — the serialized actor's recovery-placement law): THREE clauses compose. (1) THE DEFERRAL: a serialized single-writer actor (one `blocking_recv` loop owning all world-mutating work) must not run synchronous recovery inline while admitted or queued work exists — the queue starves behind the sweep and two pressure-triggered admissions can each pay the full warm-cache wipe for one crisis. Pressure STAMPS a sticky flag (`store(true, Release)`) and the admission answers from CURRENT measurements; the flag is consumed EXACTLY ONCE at the next job boundary via `swap(false, AcqRel)` — double-stamping between boundaries still consumes one recovery at the next boundary (swap-once), and a boundary with a CLEAR flag runs nothing unless (2) fires. (2) THE BOUNDARY HAS TWO TRIGGERS: `pending || pre_level != Ok` — the stamped flag OR live pressure (Soft or Hard) at the boundary head both run the recovery there, serialized with the job's own execution; a clear flag over Ok pressure runs nothing. Boundary recovery is fire-and-forget (`let _ =`): a failed recovery is NOT retried and the flag is already consumed — the next boundary's live-pressure trigger is the retry path, which is why trigger (2) exists. (3) THE IDLE CARVE-OUT: with NO queued work the actor may run the recovery inline (there is no queue to starve), under a bounded timeout (the source's constant is 500 ms — provenance, never a bar); a timeout expiry RE-STAMPS the flag and falls back to admission on the PRE-recovery numbers; a completed inline recovery re-stamps ONLY when the post-recovery read is still Soft (a Hard post-recovery read does NOT re-stamp — admission decides on the post-recovery numbers directly). In ALL branches the admission verdict answers from measurements read at the decision point — a Hard-with-queue arrival answers `check_admission` on the numbers read BEFORE any recovery, and that answer can refuse. The companion atom (the enqueue path re-evaluates pressure and re-checks admission on FRESH measurements after the upstream media-predecode staging wait) is the FACE on rust_perf `admission-completion-headroom-checked-not-reserved` (entries_141) — folded THERE, count-neutral. Regime: serialized-actor serving engines — a single-writer loop over queued jobs whose admission shares a memory budget with the jobs' own execution (inference engines, request schedulers, job systems with reclamation). ANTI-REGIMES: actors without queued work (nothing to defer past — the idle-inline carve-out IS the law's own answer); recovery that cannot survive waiting one job (hard OOM eviction ordered by the allocator — but note the source's own idle branch, the carve-out is IN the law); concurrent worker pools where a job boundary is not a total order (the sticky flag assumes ONE consumer site; fan it out per-worker or route recovery through the same single writer). DISTINCT-FROM (compose both directions): entries_132 `cancel-before-materialize-window` — THAT law pins WHEN a cancel is honored (only in its pre-materialization window), a deferral-shaped state machine on the CANCEL axis; THIS law pins WHEN recovery runs (boundary vs inline) on the MAINTENANCE axis; a system can carry both (a cancel denied in the deferral window, a recovery deferred past it). sec `deletion-fence-cache-commit-gate` (entries_04, Batch 474) — the commit-point re-check half (a state credential re-checked AT the sink, never at admission alone) is the COMPANION face's kin: the fresh-measurement contract is that discipline on the ADMISSION side; cited, never re-owned here. rust_perf entries_58 `reserve-then-commit-capacity-accounting` — compose: THAT rule re-measures what was WRITTEN at the commit point (the size the commit actually produced, the concurrent-admission race on a stale resident total in its Batch-398 face); THIS rule's companion face re-measures the ENVIRONMENT (pressure) before an admission DECISION after a wait the actor does not control — written-state accounting vs environment re-read, the two halves of commit-point freshness. Suggestion-only NotBenchable-by-domain (the win metric is serving tail latency and queue starvation under memory pressure on the accelerator host — no CPU-Pareto axis prices a scheduling policy; the dial9/Batch-136 annotation class, not a demotion). SOURCE: zach0028/oxil @ `6d55885b5cc81beb4a5ec89e7634f7aef266ea13` (Apache-2.0, quotes read first-hand AT THE PIN this window; the tip has drifted past the pin, no cited line moved). THE IN-SOURCE SITES (crates/oxil-engine/src/worker.rs): `HARD_RECLAIM_TIMEOUT` 500 ms (:34), `admit_or_reclaim_async` (:192-229 — the Ok/Soft/Hard ladder, the `queued_chats > 0` gate :200-204, the inline reclaim + `timeout(HARD_RECLAIM_TIMEOUT, reply_rx)` :210-217, the Soft-only post-reclaim re-stamp :215-217, the timeout re-stamp + pre-recovery-numbers fallback :219-222), `enqueue_chat`'s fresh re-evaluation + `check_admission` after the staging wait (:237-241), and the boundary consumption `let pending = rt.reclaim_pending.swap(false, Ordering::AcqRel); if pending || pre_level != MemoryPressureLevel::Ok { let _ = reclaim_memory(rt, pre_level == MemoryPressureLevel::Hard, has_req_media, 0); }` (:336-338) at the head of each job. KINSHIPS: entries_132 `cancel-before-materialize-window` (the deferral genus, compose — see DISTINCT-FROM); entries_141 (the FACE host — the check-vs-reserve axis is the host's, the staleness axis is the face's); entries_58 (compose, the written-state half of commit-point freshness); sec entries_04 deletion-fence (compose, the commit-point re-check discipline); sec entries_01 removed-span veto and entries_86's spawn-per-actor anti-regime prose are the two dedup hits, both different senses. Pre-registration verdict session `71ccee6b` r1 REVISE (2026-12-17): the reviewer verified the pin reads first-hand and demanded the three fixes folded above — the two-trigger boundary (t1b narrowed + the live-pressure sub-arm), the Soft-only re-stamp (law text + t1c both cases), the entries_58 compose row. Fixture: `b545_perf_fixtures.rs` (original CPU twins: the defer arm, the swap-once + live-pressure arm, the idle-inline + timeout-re-arm + Soft-only re-stamp arm, the enqueue-staleness arm). Plan 542 T1 / Batch 545.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
