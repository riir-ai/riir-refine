//! Batch 464 — the vLLM KV-offload distill pool, Batch 4 (Plan 445;
//! Research 478; the delegated-verdict AGREE round 1 session
//! `88118368-86da-4d22-b0cd-a6a0b33ca909` recorded the YES B+ verdict and
//! staged the pool Batch 3 carried the benchable leads from). EIGHT rules,
//! `entries_132`, all from ONE source:
//!
//! vllm-project/vllm @ `a43016526` (the LIVE tip at the T0 re-clone
//! 2026-12-08 — drift check vs the verdict pin
//! `a43016526df7be761f82ed02cb6a0cfaf0d52264`: IDENTICAL, the tip has not
//! moved; blobless clone; every quote byte-verified at the pin;
//! Apache-2.0).
//!
//! The B+ tier remainders, ALL suggestion-only `NotBenchable` — no GOAT
//! cells owed by grade (asserted in the plan box; the research note's
//! 'bencheable foreground p99' parenthetical on R5 adjudicated
//! NotBenchable-by-domain at T1: the axis is a fairness/latency-tail
//! TRADE — the paced background batch's own completion gets LONGER, the
//! foreground's bounded — no single-axis validator hosts it, the
//! dial9/136 annotation class).
//!
//! R1 `creator-election-failure-cleanup-joiner-fail-fast` (io).
//! R2 `barrier-join-on-failure-peers-released-error-preserved`
//!     (concurrency).
//! R3 `shutdown-stops-driver-thread-before-tearing-driven-resources`
//!     (concurrency).
//! R4 `tier-poll-thread-bounded-lock-yield-never-exit` (concurrency).
//! R5 `background-registration-paced-by-own-duration` (concurrency).
//! R6 `reaped-id-retention-exceeds-peer-timeout` (concurrency).
//! R7 `withdrawn-supply-revoked-from-offer` (concurrency).
//! R8 `cancel-before-materialize-window` (concurrency).
//!
//! T1 dedup at live HEAD 2026-12-08, 3+ vocabularies, `rust_perf` +
//! `kernel_opt` + `sec`. R1 CLEAN (the exclusive-create hits are
//! `entries_56`'s NAME-RESERVATION axis [its anti-regime explicitly
//! distinguishes 'an `O_EXCL` lock file — the same side-effect shape on a
//! file' — cited] + `sec`'s `create_new` TOCTOU face [security axis]; the
//! nlink/dead-creator-detection vocabulary: zero owners). R2 CLEAN (the
//! 'barrier' hits are ALL other barrier senses — `entries_08`'s flush
//! barrier, `entries_101`/`entries_122`'s WAL durability barrier +
//! synced-latch, `entries_117`'s latch note — the RENDEZVOUS barrier
//! axis: zero owners; compose cites, never merges). R3 CLEAN (teardown-
//! order vocabulary zero owners; the `thread.join` hit is `entries_55`'s
//! child-pipe DEADLOCK axis [cited]; the drain-before-free ORDERING twin
//! is `kernel_opt` `gpu_111` [compose cite]). R4 CLEAN (the yield hits are
//! `entries_02`'s async-yield-point [cooperative executor fairness] +
//! `entries_86`'s adaptive-yield [poll-site budgeting] — the
//! LOCK-fairness release-then-reacquire axis: zero owners; bounded
//! try-lock + never-exit backoff: zero owners). R5 CLEAN
//! (`pace|paced|sleep.*own duration`: zero owners; the adjacent axes are
//! `entries_02`'s B224 consumer-park rider [wake-driven parking] +
//! `entries_110`'s caller-fairness [dispatch pick order] — both cited).
//! R6 CLEAN (`reaped|retention window|late fetch`: zero owners; the
//! tombstone hit is `entries_06`'s negative-cache face [cited — same
//! remember-the-miss shape, different retention law] + `entries_117`'s
//! idempotency-pin [the OPPOSITE release polarity, cited]). R7 CLEAN
//! (`withdraw|revoke|offer set`: zero owners; the drain hits are
//! `entries_102`'s checkpoint-drain [io axis]; the inflight-pin half
//! composes `entries_129` R1 [cited]). R8 CLEAN (`cancel +
//! materialize|maybe_cancel`: zero owners; the cancel hits are
//! `entries_06`'s oneshot face + `entries_129`'s wait-mode cancel
//! [same vllm family, the HANDLE-custody axis — cited, never merged]).
//!
//! T0b pinning-test reads (read BEFORE authoring, one+ per rule; the
//! creator-election + tier-poll/shutdown quartet were first read in the
//! Batch-3 window, re-verified this window). R1:
//! `test_multi_worker_race_exactly_one_creator`,
//! `test_ftruncate_failure_cleans_up_creator` ('A failed creator
//! ftruncate must close and unlink before re-raising'),
//! `test_wait_for_file_size_rejects_unlinked_file`,
//! `test_creator_memory_check_runs_only_for_creator`. R2:
//! `test_setup_failure_before_barrier_releases_peers` ('A worker that
//! dies before the rendezvous must still arrive at the barrier, or its
//! peers block in the collective until it times out'),
//! `test_barrier_release_failure_keeps_original_error` ('When releasing
//! the peers fails too, the setup error that explains the failure must be
//! the one that propagates'),
//! `test_mmap_failure_unlinks_creator_before_releasing_peers`. R3:
//! `test_shutdown_joins_the_control_thread_before_tier_teardown` ('The
//! thread drives tier transports, so it must be stopped first'),
//! `test_shutdown_tears_down_under_the_lock_when_the_thread_is_stuck`,
//! `test_shutdown_raises_when_the_caller_holds_the_lock` ('Skipping tier
//! teardown must not be silent'),
//! `test_control_thread_and_scheduler_never_overlap`. R4:
//! `test_failure_burst_does_not_stop_the_thread` ('The backoff budget is
//! time, not rounds'),
//! `test_sustained_failure_backs_off_but_keeps_serving` ('The backoff
//! path is non-terminal'). R5: `test_pin_mmap_region_paces_and_caps_chunks`
//! ('Paced pinning sleeps after each registration for pace x its
//! duration, and `max_chunk_bytes` caps chunks at whole rows'). R6:
//! `test_late_fetch_after_reap_fails_immediately` ('A fetch for a reaped
//! `kv_request_id` fails in one round trip'),
//! `test_decoder_fetch_is_rejected_for_skipped_prefill`,
//! `elapse_p2p_retention_window` (`tests/v1/kv_offload/conftest.py`). R7:
//! `test_drain_stores_keeps_inflight_pins_until_transport_finishes`
//! ('Drain fails queued jobs once, but cannot release slots read by a
//! WRITE'). R8: `test_finished_request_cancels_submitted_fs_promotion`,
//! `test_reset_cache_with_unmaterialized_fs_promotion`,
//! `test_shutdown_before_workers_ready_cancels_registration`.
//!
//! NO benchable rule — `bench_spec` is None on every row (T4 not owed by
//! grade). ALL carry full `context_notes`. Fixture arms EMBEDDED in
//! `fixed_code` AND the standalone preflight
//! `fixtures/b464_perf_fixtures.rs` executed BEFORE entry (debug AND -O,
//! zero warnings). NOTHING INVENTED — every quote read at the clone at
//! the pin (`.raw/vllm`).
use crate::domains::rust_perf::PerfRule;

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn b464_rules() -> Vec<PerfRule> {
    vec![
        // ── R1 — the creator-election failure-cleanup + joiner fail-fast
        // law. ──────────────────────────────────────────────────────────
        PerfRule {
            rule_id: "creator-election-failure-cleanup-joiner-fail-fast".to_string(),
            name: "the worker that won an exclusive-create election OWNS the failure path: any init failure unlinks the stub and closes the fd before re-raising, and the joiners' wait loop treats a vanished link (`nlink == 0`) as the creator's death — failing in one poll instead of spinning to the full timeout on a 0-byte stub".to_string(),
            category: "io".to_string(),
            buggy_code: r#"// THE DEFECT: the election winner's init can fail (sizing, mapping,
// free-space check) WITHOUT dropping the stub it created. The stub keeps
// its directory link, so a joiner's wait loop cannot tell a dead creator
// from a slow one — it spins to the full timeout on a 0-byte file, and a
// later process adopts the leftover stub as if it were healthy.
#![allow(dead_code)]

struct RegionStub {
    linked: bool,
    sized: bool,
    open: bool,
}

/// The election winner's init: open (exclusive) then size. The sizing
/// step can fail — and here the failure path leaves the stub linked.
fn creator_init_buggy(stub: &mut RegionStub) -> Result<(), &'static str> {
    stub.open = true;
    if !stub.sized {
        // The winner returns the error but never unlinks: the stub is a
        // live 0-byte file every joiner can still see and wait on.
        return Err("sizing failed");
    }
    Ok(())
}

/// The joiner's wait loop: polls the size only. A dead creator is
/// indistinguishable from a slow one, so the loop burns its whole cap.
fn joiner_wait_buggy(stub: &RegionStub, cap_iters: usize, waited: &mut usize) -> Result<(), &'static str> {
    for i in 0..cap_iters {
        if stub.sized {
            *waited = i;
            return Ok(());
        }
    }
    *waited = cap_iters;
    Err("timeout")
}
"#.to_string(),
            fixed_code: r#"// THE LAW: winning the election transfers ownership of the FAILURE path.
// The creator unlinks the stub and closes the fd before re-raising — the
// vanished link is the death signal — and the joiner's wait loop
// observes `nlink == 0` and fails in one poll with the creator-failure
// error instead of spinning to its timeout.
#![allow(dead_code)]

struct RegionStub {
    linked: bool,
    sized: bool,
    open: bool,
}

/// The election winner's init: the error path drops the stub FIRST.
fn creator_init_fixed(stub: &mut RegionStub) -> Result<(), &'static str> {
    stub.open = true;
    let outcome = if stub.sized {
        Ok(())
    } else {
        Err("sizing failed")
    };
    if outcome.is_err() {
        // THE LAW: 'any failure here must clean up so concurrent joiners
        // don't land on a 0-byte stub' — unlink (the link drop IS the
        // signal) then close, before re-raising.
        stub.linked = false;
        stub.open = false;
        return outcome;
    }
    Ok(())
}

/// The joiner's wait loop: the link observation makes the death loud.
fn joiner_wait_fixed(stub: &RegionStub, cap_iters: usize, waited: &mut usize) -> Result<(), &'static str> {
    for i in 0..cap_iters {
        if stub.sized {
            *waited = i;
            return Ok(());
        }
        if !stub.linked {
            // The creator cleaned up: fail fast, never spin.
            *waited = i;
            return Err("creator failed during initialization");
        }
    }
    *waited = cap_iters;
    Err("timeout")
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (correctness/coordination class — the defect is joiners spinning to a timeout on a dead creator's stub, never a hot-loop latency; the dial9/Batch-136 annotation class). SOURCE: vllm-project/vllm @ a43016526 (the LIVE tip at the T0 re-clone 2026-12-08 — drift check vs the verdict pin a43016526df7be761f82ed02cb6a0cfaf0d52264: IDENTICAL; blobless clone; every quote byte-verified at the pin; Apache-2.0). THE LAW, verbatim at the pin (vllm/v1/kv_offload/cpu/shared_offload_region.py:244-247, the creator branch comment): 'Creator path. We won O_EXCL, so we own the file: any / failure here must clean up so concurrent joiners don't / land on a 0-byte stub and spin in _wait_for_file_size / for the full 30 s timeout.' The JOINER half (shared_offload_region.py:66-70, inside _wait_for_file_size — docstring :61 'Spin-wait until the file reaches expected_size (creator truncated it).'): `if os.fstat(fd).st_nlink == 0: raise RuntimeError('Shared offload region creator failed during initialization.')` — checked EVERY poll before the deadline, so the cleanup and the detection are ONE law in two halves. The cleanup block (:313-325, the `except Exception:` arm): the creator unlinks (`self._creator` gate), closes the mmap (suppressing BufferError — 'The prefault traceback may retain an exported buffer') and the fd, then JOINS the remaining barriers (R2's half), then `raise` re-raises the ORIGINAL. THE ATOM: an exclusive-create election makes the winner the only party that can clean the stub deterministically — a winner that leaks its stub turns its own failure into every joiner's worst-case wait (the 30 s timeout per joiner), and the stub outlives the process for a LATER opener to adopt; the directory link is the cheapest liveness channel the parties already share. RUST SHAPE: creator init whose error arm drops the link + closes the fd before `return Err`, and a joiner loop that checks the link each poll. REGIME: any exclusive-create election over a shared file/dir whose init has fallible steps between create and ready (shared mmap regions, single-writer lockfiles with payload, leader-elected sockets/pipes, first-opener-wins caches). ANTI-REGIMES: creation without fallible init between create and use (nothing to clean — a plain exclusive create IS the ready state); a joiner that can verify readiness through the payload itself (the stub is never observable); single-party init (no election, no joiners). DEDUP (live greps at HEAD 2026-12-08, 3+ vocabularies, rust_perf + kernel_opt + sec): the nlink/dead-creator-detection vocabulary has ZERO owners; the exclusive-create hits are `entries_56`'s exclusive-mkdir NAME-RESERVATION axis (its own anti-regime names 'an O_EXCL lock file — the same side-effect shape on a file' as a DISTINGUISHED mechanism — compose cite: that rule owns what makes a name a reservation, THIS owns the winner's failure duties) and sec's predictable-temp-dir create_new face (the TOCTOU/security axis, never a cleanup law); the 'joiner' word hits are b438's late-joiner fixture prose (batching, unrelated). T0b PINNING TESTS (read before authoring; first read in the Batch-3 window, re-verified this window): tests/v1/kv_offload/cpu/test_shared_offload_region.py — test_multi_worker_race_exactly_one_creator ('When N threads race to create the same region, exactly one becomes creator': 8 racers, len(creators) == 1), test_ftruncate_failure_cleans_up_creator ('A failed creator ftruncate must close and unlink before re-raising': unlink + close asserted called once each with the winner's fd), test_wait_for_file_size_rejects_unlinked_file ('creator failed' RuntimeError raised on an unlinked fd before any timeout), test_creator_memory_check_runs_only_for_creator (the creator-only hook gate). UPSTREAM: present at the pin — the source's own landed decision, decision content only, never a PR. Fixture: b464_perf_fixtures.rs f464_r1a-r1d (the election race, the creator-failure cleanup, the joiner fail-fast, the no-cleanup tamper). Plan 445 (the vLLM KV-offload distill pool, Batch 4 — the B+ tier remainders) / Research 478. Batch 464.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R2 — the barrier-join-on-failure law. ──────────────────────
        PerfRule {
            rule_id: "barrier-join-on-failure-peers-released-error-preserved".to_string(),
            name: "a participant that fails setup must still join the rendezvous barriers it owes — peers waiting in the collective are released instead of blocking to its timeout — and a barrier failure during that release is logged, never substituted for the original setup error".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r#"// THE DEFECT (two halves, one missing law): a participant whose setup
// fails returns immediately WITHOUT joining the barrier passes its peers
// are parked at — every peer blocks until the collective times out. And
// when the failure path DOES try to release them, a barrier error is
// propagated AS the result, replacing the setup error that explains what
// actually went wrong.
#![allow(dead_code)]

fn setup_buggy(
    fail: bool,
    remaining_passes: usize,
    barrier: &mut dyn FnMut() -> Result<(), &'static str>,
    peers_released: &mut usize,
) -> Result<(), &'static str> {
    if fail {
        // Dies BEFORE the rendezvous: the parked peers are never released.
        return Err("setup failed");
    }
    for _ in 0..remaining_passes {
        barrier()?;
    }
    *peers_released += remaining_passes;
    Ok(())
}

/// The half-hearted variant: releases the peers but lets a barrier error
/// replace the setup error — the report names the wrong failure.
fn setup_halfhearted(
    fail: bool,
    remaining_passes: usize,
    barrier: &mut dyn FnMut() -> Result<(), &'static str>,
) -> Result<(), &'static str> {
    if fail {
        let _ = barrier();
        return barrier(); // the barrier's error wins; 'setup failed' is lost
    }
    for _ in 0..remaining_passes {
        barrier()?;
    }
    Ok(())
}
"#.to_string(),
            fixed_code: r#"// THE LAW: on any setup failure, join the REMAINING barrier passes (the
// counter the success path would have consumed) so the parked peers
// return now; each barrier error during that release is counted and
// logged — never substituted — and the ORIGINAL setup error propagates.
#![allow(dead_code)]

fn setup_fixed(
    fail: bool,
    mut remaining_passes: usize,
    barrier: &mut dyn FnMut() -> Result<(), &'static str>,
    peers_released: &mut usize,
    barrier_failures_logged: &mut usize,
) -> Result<(), &'static str> {
    let mut setup_err: Option<&'static str> = None;
    if fail {
        setup_err = Some("setup failed");
    } else {
        // The success path consumes its passes; a pass failing HERE is a
        // setup failure like any other and the release arm below runs.
        for _ in 0..remaining_passes {
            match barrier() {
                Ok(()) => *peers_released += 1,
                Err(e) => {
                    setup_err = Some(e);
                    break;
                }
            }
        }
    }
    if let Some(e) = setup_err {
        // THE LAW: 'Join remaining barriers so peers do not wait until the
        // collective times out. A barrier failure must not replace the
        // setup error.'
        for _ in 0..remaining_passes {
            match barrier() {
                Ok(()) => *peers_released += 1,
                Err(_) => *barrier_failures_logged += 1, // logged, never raised
            }
        }
        return Err(e); // the error that explains the failure propagates
    }
    Ok(())
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (liveness + diagnosability class — the defect is peers blocked to a collective timeout and a mis-attributed error, never a hot-loop latency; the dial9/Batch-136 annotation class). SOURCE: vllm-project/vllm @ a43016526 (the LIVE tip at the T0 re-clone 2026-12-08 — IDENTICAL to the verdict pin a43016526df7be761f82ed02cb6a0cfaf0d52264; every quote byte-verified at the pin; Apache-2.0). THE LAW, verbatim at the pin (vllm/v1/kv_offload/cpu/shared_offload_region.py:325-334, the failure arm's comment + warning): 'Join remaining barriers so peers do not wait until the collective / times out. A barrier failure must not replace the setup error.' + the code shape — a barriers_remaining counter (`2 if populate_shard is not None else 1`, decremented at each successful pass so a mid-way failure releases only what still owes) joined in the `except Exception:` arm, each pass `try: barrier() except Exception: logger.warning('Failed to release peers waiting at the mmap barrier', exc_info=True)`, then `raise` re-raises the ORIGINAL. The same-source creator branch (R1) supplies the death signal that makes the release observable. THE ATOM: a collective rendezvous turns one party's failure into EVERY party's worst-case wait unless the failed party discharges its remaining passes; and a release-path error is DIAGNOSTIC NOISE — substituting it for the setup error hides the cause the operator needs (the release failure is itself logged with exc_info, visible but never load-bearing). RUST SHAPE: an errors-while-releasing ladder — join the owed passes, count barrier failures beside the release, return the setup error. REGIME: any barrier/rendezvous/join-point protocol with fallible setup before the collective (shared-region init across workers, phased startup with ready-barriers, multi-party handshake ladders, shutdown sequences ending in a final barrier). ANTI-REGIMES: barriers whose peers carry their own timeout with real progress on expiry (the release is redundant — say so); single-party collectives (nothing parked); protocols where joining after failure is UNSAFE (the other arm cannot proceed without this party's data — the abort must be signalled through the protocol's own failure channel instead, and the rule does not apply). DEDUP (live greps at HEAD 2026-12-08, 3+ vocabularies, rust_perf + kernel_opt + sec): the rendezvous-barrier vocabulary has ZERO owners — every corpus 'barrier' hit is a DIFFERENT barrier sense read and ruled distinct: entries_08 deferred-command flush barrier (a per-iteration sync hoist), entries_101/entries_122 WAL durability barrier + synced-latch (redundant-fsync elimination), entries_117's note naming entries_101 (the latch), entries_48 prose ('barriers to load elimination', a paper quote) — compose cites, never merges; the error-preservation half's vocabulary ('must not replace|setup error|original error propagates') zero owners (the nearest neighbor is the sec probe-unknown-tri-state class — typed UNKNOWN states, not release-path error discipline). T0b PINNING TESTS (read before authoring): tests/v1/kv_offload/cpu/test_shared_offload_region.py — test_setup_failure_before_barrier_releases_peers ('A worker that dies before the rendezvous must still arrive at the barrier, or its peers block in the collective until it times out': barrier.call_count == remaining across every failure phase, populate_shard included), test_barrier_release_failure_keeps_original_error ('When releasing the peers fails too, the setup error that explains the failure must be the one that propagates': pytest.raises(RuntimeError, match='setup failed') while the barrier raises TimeoutError), test_mmap_failure_unlinks_creator_before_releasing_peers. UPSTREAM: present at the pin — decision content only, never a PR. Fixture: b464_perf_fixtures.rs f464_r2a-r2c (the failure-joins-remaining release, the error preservation, the two tamper halves). Plan 445 (the vLLM KV-offload distill pool, Batch 4 — the B+ tier remainders) / Research 478. Batch 464.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R3 — the shutdown-ordering law. ────────────────────────────
        PerfRule {
            rule_id: "shutdown-stops-driver-thread-before-tearing-driven-resources".to_string(),
            name: "shutdown stops and joins the thread that DRIVES a resource before tearing that resource down — a thread that will not exit forces the teardown UNDER the manager lock (no mid-round), an unavailable lock raises instead of silently skipping, and a failed secondary's shutdown preserves the primary it may still be using".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r#"// THE DEFECT: shutdown tears the driven resources down while the driver
// thread is still running its round against them (a torn-down transport
// under a live round can crash the process rather than raise); a caller
// holding the non-reentrant lock gets a SILENT SKIP (the tiers leak); and
// a failed secondary's shutdown still tears the primary the tier may be
// using.
#![allow(dead_code)]

struct ManagerBuggy {
    thread_alive: bool,
    lock_free: bool,
    tiers_torn: bool,
    primary_torn: bool,
    secondary_error: Option<&'static str>,
}

fn shutdown_buggy(m: &mut ManagerBuggy) {
    // Order ignored: the thread may be mid-round against the transports.
    if !m.lock_free {
        // THE SILENT SKIP: the caller holds the lock, so the tiers are
        // never torn down — and nothing surfaces.
        return;
    }
    m.tiers_torn = true;
    if m.secondary_error.is_some() {
        // The primary is torn even though a secondary may still use it.
        m.primary_torn = true;
    } else {
        m.primary_torn = true;
    }
    let _ = m.thread_alive;
}
"#.to_string(),
            fixed_code: r#"// THE LAW: stop + join the driver thread FIRST; if it will not exit,
// acquire the manager lock (bounded) and tear down UNDER it so no live
// round is in flight; if the lock is unavailable, RAISE — skipping the
// teardown silently would leak the primary; and collect every secondary's
// shutdown error, raising it only after all secondaries had their
// attempt — the primary is torn ONLY when every secondary shut down
// clean (a failed tier may still use it).
#![allow(dead_code)]

struct ManagerFixed {
    thread_alive: bool,
    thread_stuck: bool,
    caller_holds_lock: bool,
    tiers_torn: bool,
    primary_torn: bool,
    secondary_error: Option<&'static str>,
}

fn shutdown_fixed(m: &mut ManagerFixed) -> Result<(), &'static str> {
    // 1. Stop + join the driver thread (the bounded stop the thread's own
    //    wait loop answers; the join timeout is the shutdown budget).
    m.thread_alive = false;
    if m.thread_stuck {
        // 2. The thread ignores the stop: hold the lock across the
        //    teardown so it cannot be mid-round. The lock is not
        //    reentrant — a caller holding it can only time out, and that
        //    refusal must SURFACE, never skip silently.
        if m.caller_holds_lock {
            return Err("shutdown must be called without holding the lock; secondary tiers were not shut down");
        }
        m.tiers_torn = true;
    } else {
        m.tiers_torn = true;
    }
    // 3. Every secondary gets its attempt; the error is collected, not
    //    raised mid-loop. The primary is torn ONLY after a clean sweep.
    if m.secondary_error.is_some() {
        return Err(m.secondary_error.unwrap());
    }
    m.primary_torn = true;
    Ok(())
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (correctness/liveness class — the defects are a process-level crash under a torn-down transport, a silent tier leak, and a primary torn under a still-using secondary; never a latency; the dial9/Batch-136 annotation class). SOURCE: vllm-project/vllm @ a43016526 (the LIVE tip at the T0 re-clone 2026-12-08 — IDENTICAL to the verdict pin; every quote byte-verified at the pin; Apache-2.0). THE LAW, verbatim at the pin (vllm/v1/kv_offload/tiering/manager.py:1809-1815, the shutdown() doc): 'Stops the tier-poll thread first: it drives tier transports, and / tearing one down underneath it (closing a socket, destroying a ZMQ / context) can take the process down rather than raise. If the thread / will not exit, hold the manager lock across tier teardown so it cannot / be mid-round, and raise if even that is unavailable -- tearing a tier / down under a live round risks a crash, and skipping it silently would / leak the primary's shared memory region.' The helper's own doc (:551-553): 'Must run before any tier teardown: the thread drives tier transports, / and closing one underneath it can crash the process rather than raise.' The lock contract (:1817-1821): 'Unlike every other manager method, call this WITHOUT holding / self.lock: it takes the lock itself, which is not reentrant, and the / tier-poll thread needs the lock free to notice the stop request / and exit. A caller that does hold it only gets the RuntimeError above, / after waiting out the timeout.' The primary-preservation ladder (_shutdown_tiers :1837-1855): every secondary tier gets its shutdown attempt, the first error collected and raised AFTER the loop ('preserve the primary mmap because a failed tier may still use it'), and `self.primary_tier.shutdown()` runs only when no secondary failed. THE ATOM: teardown ORDER follows the dependency arrow — a consumer (the driver thread) must be stopped and observed stopped before its driven resources (transports, contexts) are destroyed, because the destroy is process-fatal there, not an exception; the lock escalation is the fallback that makes 'cannot stop' still safe, and the caller-holds-lock refusal exists because skipping the teardown silently converts a shutdown bug into a resource leak nobody sees. RUST SHAPE: stop → bounded join → alive? { bounded lock acquire → tear under it → release } : tear free; a typed refusal when the caller holds the non-reentrant lock; the secondary-error ladder gating the primary. REGIME: any manager owning a background thread that drives closable resources (transport/socket drivers, ZMQ/queue contexts, device streams, polling loops over registrars). ANTI-REGIMES: resources whose teardown is thread-safe by contract (destroy-under-live-round raises cleanly — the order is still GOOD practice but not load-bearing); shutdown paths with no background driver (a plain Drop order); protocols where the thread is the OWNER of the resource and tears it itself in its exit path (then shutdown only signals — different shape). DEDUP (live greps at HEAD 2026-12-08, 3+ vocabularies, rust_perf + kernel_opt + sec): the teardown-ORDER vocabulary ('stops.*before.*tearing|tearing.*underneath|driver thread|shutdown order') has ZERO owners; the thread.join hit is entries_55 child-exchange-concurrent-bounded-drain (the CHILD-PIPE drain/deadlock axis at spawn-exchange — cited, a different teardown hazard); the ordering twin on the device side is kernel_opt gpu_111 drain-device-work-before-free (the DEVICE-side drain-before-free — compose cite, the HOST-side thread/resources instance is unowned); the silent-skip refusal's nearest neighbor is sec's probe-unknown-tri-state (typed refusals over silent negatives — the same fail-loud doctrine at a different sink). T0b PINNING TESTS (read before authoring; first read in the Batch-3 window, re-verified this window): tests/v1/kv_offload/tiering/test_tier_poll_thread.py — test_shutdown_joins_the_control_thread_before_tier_teardown ('The thread drives tier transports, so it must be stopped first. Closing a transport under a running round can take the process down rather than raise': tier.shutdown_saw_live_thread is False), test_shutdown_tears_down_under_the_lock_when_the_thread_is_stuck (the wedged-thread ladder: teardown under the lock, 'lock leaked by shutdown' assert), test_shutdown_raises_when_the_caller_holds_the_lock ('Skipping tier teardown must not be silent. The lock is not reentrant, so a caller that wraps shutdown() in it can only time out; that has to surface instead of leaking the tiers'), test_control_thread_and_scheduler_never_overlap. UPSTREAM: present at the pin — decision content only, never a PR. Fixture: b464_perf_fixtures.rs f464_r3a-r3d (the order pin, the stuck-thread ladder, the caller-holds refusal, the secondary-error preservation). Plan 445 (the vLLM KV-offload distill pool, Batch 4 — the B+ tier remainders) / Research 478. Batch 464.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R4 — the tier-poll thread's bounded-lock + yield + never-exit
        // law. ──────────────────────────────────────────────────────────
        PerfRule {
            rule_id: "tier-poll-thread-bounded-lock-yield-never-exit".to_string(),
            name: "a background poll thread takes its manager lock with a bounded timeout (never a blocking acquire), always releases in a finally, waits an interval AFTER release — not before re-acquire — so an unfair lock cannot starve the scheduler thread past one round, and failure backoff is a TIME budget that never exits the thread".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r#"// THE DEFECT (three halves): the poll loop BLOCKS on the manager lock
// (an indefinite acquire parks the poller behind one long round); it
// re-acquires immediately after release, so an unfair lock lets the
// poller starve the scheduler thread (the release-then-reacquire loop
// wins every hand-off); and a run of round failures EXITS the thread —
// an idle engine has nothing to wake it, so peers stop being served.
#![allow(dead_code)]

#[derive(Default)]
struct PollerBuggy {
    acquired: bool,
    rounds: usize,
    exited: bool,
}

fn tick_buggy(p: &mut PollerBuggy, lock_free: bool, round_fails_left: usize) {
    // Blocking acquire: no deadline, the poller parks indefinitely.
    if !lock_free {
        p.acquired = false;
        return;
    }
    p.acquired = true;
    p.rounds += 1;
    // Release then IMMEDIATELY re-acquire next tick: the unfair-lock
    // starvation window (the scheduler thread waits indefinitely).
    p.acquired = false;
    // THE EXIT DEFECT: a failure budget in ROUNDS — a few hundred fast
    // failing rounds exhaust it and the thread is gone for good.
    if p.rounds > 200 && round_fails_left > 0 {
        p.exited = true;
    }
}
"#.to_string(),
            fixed_code: r#"// THE LAW: a bounded acquire (miss = a stall-warning path, the loop
// CONTINUES), the release in a finally, the wait AFTER release (the
// pause is what bounds the scheduler thread's wait to one round), and a
// TIME-based backoff (never rounds) that NEVER exits — the thread keeps
// retrying so peers are served while the engine is idle, and resumes the
// normal interval once a round succeeds.
#![allow(dead_code)]

#[derive(Default)]
struct PollerFixed {
    rounds: usize,
    backoff_rounds: usize,
    exited: bool,
    stall_warnings: usize,
}

/// One poll tick. `lock_deadline_ticks` models the bounded acquire; the
/// caller's `clock_ticks` advances a monotonic stand-in per call.
fn tick_fixed(
    p: &mut PollerFixed,
    lock_free: bool,
    round_result: Result<(), &'static str>,
    interval_ticks: usize,
    stalled_ticks: usize,
    stall_warn_at: usize,
    backoff_after_ticks: usize,
    failing_since_ticks: Option<usize>,
    now_ticks: usize,
) {
    if !lock_free {
        // THE BOUNDED ACQUIRE: the attempt had a deadline (modeled by the
        // caller handing us lock_free only after it); a miss is a stall
        // warning on a stride, never a park, never an exit.
        if stalled_ticks > stall_warn_at {
            p.stall_warnings += 1;
        }
        return;
    }
    p.rounds += 1;
    match round_result {
        Ok(()) => {
            // A clean round clears the failure run AND the backoff: the
            // normal interval resumes (the pinned test's resume arm).
            p.backoff_rounds = 0;
        }
        Err(_) => {
            // THE TIME BUDGET: back off after continuous failure measured
            // in ticks, never in rounds — and never exit.
            if let Some(since) = failing_since_ticks {
                if now_ticks - since >= backoff_after_ticks {
                    p.backoff_rounds += interval_ticks.max(1);
                }
            }
        }
    }
    // THE YIELD AFTER RELEASE: the wait lands here, before the next
    // acquire — an unfair lock hands the lock to the scheduler thread.
    let _ = interval_ticks; // the pause the caller's loop sleeps
    // The ONLY exit is the stop signal — failures never set `exited`.
    p.exited = false;
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (liveness/fairness class — the defects are an indefinite lock park, a starvation window, and a permanently-exited poll thread leaving peers unserved; the deciding metrics are wait bounds and thread liveness, no validator hosts them; the dial9/136 annotation class, the Batch-136 dial9 annotation). SOURCE: vllm-project/vllm @ a43016526 (the LIVE tip at the T0 re-clone 2026-12-08 — IDENTICAL to the verdict pin; every quote byte-verified at the pin; Apache-2.0). THE LAW, verbatim at the pin (vllm/v1/kv_offload/tiering/manager.py:633-636, the poll loop's comment): 'Yield unconditionally, and only after release(). Python locks are / not fair, so a release-then-reacquire loop could starve the / scheduler thread; this pause is what bounds its wait to one round.' The bounded acquire (:577): `if not self._lock.acquire(timeout=_TIER_POLL_LOCK_TIMEOUT_S):` (_TIER_POLL_LOCK_TIMEOUT_S = 1.0, manager.py:79) — the miss path warns on a stride (:581-585): 'KV offload tier-poll thread has not acquired the manager lock for %.0fs; peer requests are only being served at engine-step boundaries.' The release is unconditional (:631 `finally: self._lock.release()`), the wait follows it (:637 `self._tier_poll_stop.wait(self._tier_poll_interval_s)`). The backoff constants (:83-85): 'Back off after this much continuous failure (time, not rounds, so a brief / fault doesn't trip it). Never exit: an idle engine would leave peers unserved.' (_TIER_POLL_BACK_OFF_AFTER_S = 30.0, _TIER_POLL_BACKOFF_S = 1.0, floor max(interval, 1.0s)); the backing-off log (:620-627): 'KV offload tier-poll thread backing off to %.1fs after %.0fs of consecutive failures; it keeps retrying so peers are still served while the engine is idle.' Failure logs rate-limited (_TIER_POLL_ERROR_LOG_INTERVAL_S = 30.0; traceback on the first failure, a summary after). THE ATOM: three hazards share one loop — an unbounded acquire turns a long round into a poller outage; an unfair lock turns release-then-reacquire into starvation of the OTHER party (the yield-after-release is the hand-off that bounds it); and a rounds-based failure budget kills a thread whose job is to survive faults (time is the budget, the stop signal the only exit). RUST SHAPE: try-lock-with-deadline → release-in-finally → wait-after-release → time-keyed backoff, `exited` settable only by the stop signal. REGIME: any background poll/service loop taking a shared lock (heartbeat pollers, tier/control-plane rounds, metrics flushers, watchdog loops). ANTI-REGIMES: a loop with its OWN dedicated lock (no other party to starve — but the never-exit law still holds); a fair lock (the explicit yield is redundant there — say so; the bounded acquire and never-exit laws do not depend on fairness); loops whose failure IS the stop condition by contract (a one-shot initializer). DEDUP (live greps at HEAD 2026-12-08, 3+ vocabularies, rust_perf + kernel_opt + sec): the yield hits are entries_02 async-yield-point (COOPERATIVE executor fairness inside a long async fn — compose cite, the lock-fairness axis is unowned) + entries_86 adaptive-yield-consecutive-ready (poll-site yield budgeting at a live arm — cited) + entries_110 caller-fair-round-robin-dispatch (a scheduler's PICK order across callers — distinct axis); 'bounded lock|try_lock timeout|never exit|backoff.*time' ZERO owners (the backoff word hits are entries_41 watchdog deadlines + entries_56 timer generations + entries_129/130 prose — none owns a poll thread's failure budget). T0b PINNING TESTS (read before authoring; first read in the Batch-3 window, re-verified this window): tests/v1/kv_offload/tiering/test_tier_poll_thread.py — test_failure_burst_does_not_stop_the_thread ('The backoff budget is time, not rounds. At a 1 ms interval, a few hundred failing rounds take well under a second; a fault that short must not turn the tier-poll thread off for good': 300 failing rounds, the thread recovers), test_sustained_failure_backs_off_but_keeps_serving ('The backoff path is non-terminal: an idle engine parks, so a thread that exited after sustained failure would leave peers unserved with nothing to wake the engine. It must back off and keep retrying, then resume the normal interval once a round succeeds'), test_control_thread_and_scheduler_never_overlap (the lock excludes the scheduler's rounds). UPSTREAM: present at the pin — decision content only, never a PR. Fixture: b464_perf_fixtures.rs f464_r4a-r4d (the bounded acquire + stall stride, the yield-after-release hand-off, the time-budget backoff + resume, the exiting-thread tamper). Plan 445 (the vLLM KV-offload distill pool, Batch 4 — the B+ tier remainders) / Research 478. Batch 464.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R5 — the paced background registration law. ────────────────
        PerfRule {
            rule_id: "background-registration-paced-by-own-duration".to_string(),
            name: "a background batch loop that holds a contended driver lock per op paces itself by each op's OWN measured duration — after each success it sleeps pace × that op's duration — so foreground callers sharing the lock keep a bounded wait while the batch runs; a failed or stopped chunk rolls back every prior registration in reverse".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r#"// THE DEFECT: the background registration loop issues its driver calls
// back-to-back. Each call holds the driver lock, so a foreground thread
// making its own driver call queues behind the whole batch — its wait
// grows with the BATCH, not with one op, and serving stalls while the
// background work runs.
#![allow(dead_code)]

struct RegistrarBuggy {
    registered: Vec<usize>,
    failed_at: Option<usize>,
}

/// One registration "call": holds the contended lock for `hold` ticks.
fn register_op_buggy(reg: &mut RegistrarBuggy, chunks: &[usize], hold: usize, fg: &mut usize) {
    for (i, chunk) in chunks.iter().enumerate() {
        // The foreground thread waits while we hold the lock: back-to-back
        // ops accumulate its debt (fg units grow with the batch position).
        *fg += hold;
        reg.registered.push(*chunk);
        let _ = i;
    }
}
"#.to_string(),
            fixed_code: r#"// THE LAW: pace the batch by each op's own duration — measure t0 before
// the driver call, and after a SUCCESS sleep pace × (now - t0). The
// foreground's wait is bounded to one op's hold per op. A failed chunk
// (or a should_stop trip) rolls back every registered chunk IN REVERSE,
// leaving neither a pending error nor a partly pinned region.
#![allow(dead_code)]

struct RegistrarFixed {
    registered: Vec<usize>,
    unregistered: Vec<usize>,
}

fn register_op_fixed(
    reg: &mut RegistrarFixed,
    chunks: &[usize],
    hold: usize,
    pace: usize,
    should_stop: bool,
    fg: &mut usize,
    sleeps: &mut Vec<usize>,
) {
    for chunk in chunks {
        if should_stop {
            break;
        }
        // t0: the op's own measured duration starts here.
        let t0 = *fg;
        // the driver call: holds the lock for `hold` ticks
        *fg += hold;
        reg.registered.push(*chunk);
        // THE LAW: sleep pace × the op's own duration after a success —
        // the modeled clock reads fg, so the sleep is hold × pace ticks.
        let duration = *fg - t0;
        sleeps.push(duration * pace);
        *fg += duration * pace; // the modeled sleep advances the clock
    }
    if should_stop {
        // THE ROLLBACK: same helper discipline — a stopped or failed chunk
        // leaves no partly pinned region; unwind in reverse order.
        while let Some(r) = reg.registered.pop() {
            reg.unregistered.push(r);
        }
    }
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (fairness/latency-tail TRADE class — the axis is the foreground p99 under a contended driver lock: the paced batch's own completion gets LONGER by construction, the foreground's bounded — the source explicitly pays background time for foreground latency, so no single-axis wall/alloc validator hosts it; the dial9/136 annotation class, the Batch-136 dial9 annotation). SOURCE: vllm-project/vllm @ a43016526 (the LIVE tip at the T0 re-clone 2026-12-08 — IDENTICAL to the verdict pin; every quote byte-verified at the pin; Apache-2.0). THE LAW, verbatim at the pin (vllm/v1/kv_offload/cpu/worker.py:190-193, the pin_mmap_region doc): 'pace > 0 sleeps that multiple of each registration's duration after it: / back-to-back registrations hold a CUDA driver lock that starves other / threads' CUDA calls, which stalls serving while this runs in the background.' The mechanism (:231-242): `t0 = time.monotonic()` before the call; after a SUCCESS `if pace > 0: time.sleep((time.monotonic() - t0) * pace)` — the pace multiplies the op's OWN measured duration, so a slow op slows the cadence proportionally (a fast op pays almost nothing). The default (worker.py:759): `pin_pace: float = 2.0` — k = 2. The background framing (worker.py:763-765): 'defer_host_setup leaves pre-faulting and pinning mmap_region to start_deferred_setup(); ... pin_pace paces its pinning.' The stop/rollback half (:227-256): 'Register, drain and roll back through the same helper, so a failed chunk leaves neither a pending error nor a partly pinned region' — the should_stop check rides the SAME loop tick as the registration (t0 captured before the check so a stopped tick still paces nothing), and failure/stopped unwinds `for registered in reversed(addresses): registrar.unregister_host(registered)`. THE ATOM: a background batch whose every op holds a lock other parties need is a self-scheduled outage — pacing by the op's own duration converts the batch from a lock monopoly into a measured-duty-cycle scheduler (pace k gives the foreground k of every 1+k units of lock time); the pause is measured, not fixed, so it tracks the workload. RUST SHAPE: per-op Instant capture → success → thread::sleep(Duration from elapsed × pace) → failure/stop → reversed unregister. REGIME: any background batch of driver/registrar calls sharing a contended lock with a serving path (CUDA host-registration loops, device memory pinning, bulk handle registration, firmware batch programming). ANTI-REGIMES: background work on a PRIVATE lock (nothing to starve — pace = 0 is the honest posture, the source's own `pace: float = 0.0` default at the helper level); ops that do NOT hold a shared lock (the pacing is pure delay); interactive/foreground batches (the user already serializes their own ops). DEDUP (live greps at HEAD 2026-12-08, 3+ vocabularies, rust_perf + kernel_opt + sec): the paced/pacing vocabulary has ZERO owners (`pace|paced|sleep.*own duration|driver lock`); the adjacent idle-loop axes are entries_02's B224 consumer-park rider (cubecl's park-with-producer-unpark + timeout-as-watchdog — a WAKE-driven idle discipline, not a measured-duty-cycle batch — compose cite) and entries_110 caller-fair-round-robin-dispatch (a scheduler's pick order across callers — the fairness family, distinct axis); the contended-lock allocation nondeterminism precedent (ALLOC_AXIS_EXEMPT, bench.rs) is measurement intel, not an owner. T0b PINNING TESTS (read before authoring): tests/v1/kv_offload/cpu/test_shared_offload_region.py test_pin_mmap_region_paces_and_caps_chunks ('Paced pinning sleeps after each registration for pace x its duration, and max_chunk_bytes caps chunks at whole rows': a fake monotonic clock, sleeps == [0.002] * 5 at pace 2.0 with per-op duration 0.001 — the sleep is exactly pace × the op's own measured duration), plus the chunk-cap and worker_slot_only arms in the same file. UPSTREAM: present at the pin — decision content only, never a PR. Fixture: b464_perf_fixtures.rs f464_r5a-r5c (the pacing law on a modeled clock, the stop rollback, the back-to-back tamper's foreground debt). Plan 445 (the vLLM KV-offload distill pool, Batch 4 — the B+ tier remainders) / Research 478. Batch 464.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R6 — the reaped-id retention law. ──────────────────────────
        PerfRule {
            rule_id: "reaped-id-retention-exceeds-peer-timeout".to_string(),
            name: "a reaped request id is remembered for longer than the peer's own load timeout — a fetch or a fresh store for a reaped id is rejected in one tick instead of parking slots nobody can fetch — and the retention entries expire lazily once no peer could still be waiting".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r#"// THE DEFECT: the reap forgets the id immediately. A late fetch for it
// looks like a normal miss — the consumer parks until ITS OWN load
// timeout, then takes the abort path — and a late re-store re-parks
// primary-tier slots on blocks nobody can ever fetch.
#![allow(dead_code)]

use std::collections::HashMap;

struct ProducerBuggy {
    live: HashMap<String, Vec<usize>>,
    parked_slots: usize,
    consumer_timeout_ticks: usize,
}

fn reap_buggy(p: &mut ProducerBuggy, id: &str) {
    p.live.remove(id); // the id is gone: no memory of the reap
}

/// A late fetch: matches nothing, so the consumer stalls to its timeout.
fn on_fetch_buggy(p: &mut ProducerBuggy, id: &str) -> &'static str {
    if p.live.contains_key(id) {
        return "transfer";
    }
    p.parked_slots += 2; // slots pinned for nobody, for a full timeout
    let _ = p.consumer_timeout_ticks;
    "stall-to-consumer-timeout"
}

/// A late re-store: parks again on a reaped id.
fn submit_store_buggy(p: &mut ProducerBuggy, id: &str) -> &'static str {
    if !p.live.contains_key(id) {
        p.live.insert(id.to_string(), vec![0, 1]);
        p.parked_slots += 2;
    }
    "parked"
}
"#.to_string(),
            fixed_code: r#"// THE LAW: the reap records the id into a retention table stamped with
// the reap time; the retention constant EXCEEDS the consumer's load
// timeout (past it the consumer has already given up on its own, so
// there is nobody left to reject). Within the window: a fresh store for
// the id fails WITHOUT parking; a late fetch finalizes NOW with a typed
// failure (the consumer falls back this tick, no abort needed); the id
// stays deliberately unbound so later stores keep taking the reject
// path. Entries expire lazily at now - retention.
#![allow(dead_code)]

use std::collections::HashMap;

const RETENTION_TICKS: usize = 60; // > the consumer's load timeout
const CONSUMER_TIMEOUT_TICKS: usize = 40;

struct ProducerFixed {
    live: HashMap<String, Vec<usize>>,
    reaped: HashMap<String, usize>, // id → reap tick
    parked_slots: usize,
    now: usize,
}

fn reap_fixed(p: &mut ProducerFixed, id: &str) {
    p.live.remove(id);
    p.reaped.insert(id.to_string(), p.now);
}

fn submit_store_fixed(p: &mut ProducerFixed, id: &str) -> &'static str {
    if p.reaped.contains_key(id) {
        // THE LAW: 'Parking more would pin primary-tier slots for another
        // full timeout on blocks nobody can fetch, so fail the job now.'
        return "failed-without-parking";
    }
    if !p.live.contains_key(id) {
        p.live.insert(id.to_string(), vec![0, 1]);
        p.parked_slots += 2;
    }
    "parked"
}

fn on_fetch_fixed(p: &mut ProducerFixed, id: &str) -> &'static str {
    if p.live.contains_key(id) {
        return "transfer";
    }
    if p.reaped.contains_key(id) {
        // Finalize now: 'the peer gets the typed failure on this tick and
        // falls back to local prefill, instead of parking until its own
        // load timeout expires.' The id stays unbound.
        return "finalized-failed-this-tick";
    }
    p.parked_slots += 2;
    let _ = CONSUMER_TIMEOUT_TICKS;
    "stall-to-consumer-timeout"
}

fn prune_fixed(p: &mut ProducerFixed) {
    // THE LAZY EXPIRY: entries whose consumer can no longer be waiting
    // are dropped on the sweep — id reuse becomes legal again.
    let deadline = p.now.saturating_sub(RETENTION_TICKS);
    p.reaped.retain(|_, reaped_at| *reaped_at > deadline);
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (liveness/protocol class — the defects are a consumer stalled to its own load timeout plus primary slots pinned on blocks nobody can fetch; never a hot-loop latency; the dial9/Batch-136 annotation class). SOURCE: vllm-project/vllm @ a43016526 (the LIVE tip at the T0 re-clone 2026-12-08 — IDENTICAL to the verdict pin; every quote byte-verified at the pin; Apache-2.0). THE LAW, verbatim at the pin (vllm/v1/kv_offload/tiering/p2p/manager.py:60-65): 'How long a reaped kv_request_id is remembered so a fetch that arrives / after the reap can be rejected immediately. Must exceed the consumer's / longer load timeout (session.client._PD_LOAD_TIMEOUT_S): past that the / consumer has already given up on its own, so there is nobody left to reject.' + `_REAPED_ID_RETENTION_S = 60.0` (:66). The store side (:619-634): 'This id's earlier batches were already reaped, so the consumer has / either given up or will be rejected by the fetch path. Parking more / would pin primary-tier slots for another full timeout on blocks / nobody can fetch, so fail the job now — a prefill that outran the / timeout falls back to local recompute on the decoder either way.' The fetch side (:1283-1292): 'This id's blocks were already reaped, so no / submit_store will ever satisfy the demand on_fetch / just recorded. Finalize the round now: the peer gets / TransferDoneMsg(success=False) on this tick and falls / back to local prefill, instead of parking until its / own load timeout expires. The id is deliberately left / unbound so any later submit_store keeps taking the / reject path.' The expiry (:1126-1128): 'Also expires `_reaped_stores` entries whose consumer can no longer / be waiting, which is why this runs before the empty check below.' — pruned at `now - _REAPED_ID_RETENTION_S` (:1131). THE ATOM: after a reap, the id's only honest answer is NO — but the peers that saw the id before the reap can still ask for a bounded window (their own timeout); remembering the id longer than that window converts both late arrivals (fetch + re-store) into one-tick typed refusals, and the retention BOUND is what keeps the table from growing forever (past the peer timeout a rejection has no recipient). RUST SHAPE: a reaped-id table stamped at reap; store/fetch paths consult it BEFORE parking; retention constant > peer timeout; a lazy sweep pruning at now - retention. REGIME: any request-id protocol where a producer reaps state a consumer still addresses by id (KV-transfer request ids, job-id handoffs, session resumption tokens, queue dedupe keys). ANTI-REGIMES: protocols without late arrivals (synchronous request/response — nothing to retain); ids the consumer can never observe post-reap (no shared namespace); retention without a bound (the same table becomes a leak — the constant MUST be tied to the peer timeout). DEDUP (live greps at HEAD 2026-12-08, 3+ vocabularies, rust_perf + kernel_opt + sec): 'reaped|retention window|late fetch|reject immediately' ZERO owners; the tombstone hit is entries_06's negative-cache face (solana accounts-db — repeated misses cost a map hit: a remember-the-miss shape whose law is INDEFINITE while the key stays absent — THIS retains only as long as a peer could still be waiting, a bounded window with a peer-timeout derivation; compose cite both directions); entries_117 idempotency-pin-released-on-route-failure is the OPPOSITE polarity (release the routing pin on failure BECAUSE the retry routes elsewhere and nothing is in flight — THIS retains the id BECAUSE a late peer can still arrive holding it; the deciding axis is whether a late arrival holding the old key can still ask). T0b PINNING TESTS (read before authoring): tests/v1/kv_offload/tiering/p2p/test_manager.py test_late_fetch_after_reap_fails_immediately ('A fetch for a reaped kv_request_id fails in one round trip. The producer drops parked blocks once unbound_store_timeout_s expires. A consumer whose fetch arrives after that must learn on the next tick via TransferDoneMsg(success=False) — not stall for _PD_LOAD_TIMEOUT_S and then take the abort path'), test_decoder_fetch_is_rejected_for_skipped_prefill (skipped prefills enter the same rejection window — elapse_p2p_retention_window in tests/v1/kv_offload/conftest.py:18 advances past _REAPED_ID_RETENTION_S + 1). UPSTREAM: present at the pin — decision content only, never a PR. Fixture: b464_perf_fixtures.rs f464_r6a-r6d (the retention window + no-repark, the one-tick late-fetch finalize, the lazy expiry, the short-retention tamper). Plan 445 (the vLLM KV-offload distill pool, Batch 4 — the B+ tier remainders) / Research 478. Batch 464.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R7 — the withdrawn-supply revocation law. ──────────────────
        PerfRule {
            rule_id: "withdrawn-supply-revoked-from-offer".to_string(),
            name: "withdrawing supply revokes it from the OFFER — the advertised available set is cleared, unwritten round jobs fail once, the round itself is kept for its late fetch (which now fails immediately against the empty offer) — and in-flight WRITE pins are never released by the drain".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r#"// THE DEFECT: the drain fails the queued jobs but leaves the advertised
// offer intact. A fetch that arrives after the withdrawal still MATCHES
// the stale offer, gets submitted against blocks nobody will write, and
// stalls to the consumer's load timeout — the offer promised bytes the
// supplier has already given up on.
#![allow(dead_code)]

use std::collections::HashSet;

struct RoundBuggy {
    available: HashSet<&'static str>, // the advertised offer
    finishing: bool,
    inflight: usize,
    demand_received: bool,
    stalled_ticks: usize,
}

fn drain_buggy(r: &mut RoundBuggy) {
    // Queued jobs fail... but the OFFER survives the drain.
    r.finishing = true;
    let _ = r.inflight;
    let _ = r.demand_received;
    // r.available NOT cleared — the stale offer keeps matching demand.
}

fn on_fetch_buggy(r: &mut RoundBuggy, demand: &[&'static str]) -> &'static str {
    let served = demand.iter().all(|k| r.available.contains(k));
    if served && !r.finishing {
        return "transfer";
    }
    if served {
        // The stale offer matched: the consumer parks until its timeout.
        r.stalled_ticks += 40;
        return "stall-to-load-timeout";
    }
    "mismatch"
}
"#.to_string(),
            fixed_code: r#"// THE LAW: the drain REVOKES the supply — clears the advertised set,
// marks the round finishing, fails the unwritten round jobs — and keeps
// the (now empty) round for its late fetch, which fails immediately
// against the withdrawn offer. An in-flight WRITE keeps its pins until
// the transport finishes: the drain cannot release slots a WRITE reads.
#![allow(dead_code)]

use std::collections::HashSet;

struct RoundFixed {
    available: HashSet<&'static str>, // the advertised offer
    finishing: bool,
    inflight: usize,
    demand_received: bool,
    unwritten_failed: usize,
    stalled_ticks: usize,
}

fn drain_fixed(r: &mut RoundFixed) {
    // 'Withdraw supply, keeping empty lookup rounds for their late fetch.'
    r.available.clear(); // THE REVOCATION
    r.finishing = true;
    r.unwritten_failed += 1; // unwritten round jobs fail ONCE
    if r.inflight == 0 && r.demand_received {
        // nothing in flight and demand already answered: finalize now
        r.unwritten_failed += 0; // (the finalize is the caller's ledger)
    }
    // The round itself is NOT removed: the late fetch needs it to resolve.
}

fn on_fetch_fixed(r: &mut RoundFixed, demand: &[&'static str]) -> &'static str {
    let served = demand.iter().all(|k| r.available.contains(k));
    if served && !r.finishing {
        return "transfer";
    }
    if r.finishing && r.available.is_empty() {
        // THE FAST FAIL: 'a symmetric round's supply always precedes its
        // fetch, so unmatched demand is unservable — fail now, not at the
        // load timeout.'
        return "failed-immediately";
    }
    if served {
        r.stalled_ticks += 40;
        return "stall-to-load-timeout";
    }
    "mismatch"
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (protocol/liveness class — the defect is a consumer matched onto a stale offer and parked to its load timeout against blocks nobody will write; never a hot-loop latency; the dial9/Batch-136 annotation class). SOURCE: vllm-project/vllm @ a43016526 (the LIVE tip at the T0 re-clone 2026-12-08 — IDENTICAL to the verdict pin; every quote byte-verified at the pin; Apache-2.0). THE LAW, verbatim at the pin (vllm/v1/kv_offload/tiering/p2p/session/server.py:793, the drain_stores doc): 'Withdraw supply, keeping empty lookup rounds for their late fetch.' The body (:796-807): `rnd.available.clear()` (the revocation), `rnd.finishing = True`, `self._pending_store_results.extend(self._fail_unwritten_round_jobs(rnd))` (unwritten jobs fail once), and `if not rnd.inflight and (rnd.demand_received or not rnd.lookup_supplied): self._finalize_cancelled(kv_request_id, round_key)` — the round object SURVIVES so a late fetch resolves against it instead of hitting unknown-round state. The consumer half (server.py:418-430, on_fetch): 'A symmetric round's supply always precedes its fetch, so / unmatched demand is unservable — fail now, not at the load / timeout.' + the warning 'fetch kv_request_id=%s round=%s demanded %d blocks but %d have no pinned supply; failing fetch immediately' + `self._finalize_outbound(kv_request_id, round_seq, success=False)`. THE ATOM: an offer is a promise with a lifetime — withdrawing the supply without revoking the advertisement leaves a promise the supplier cannot keep, and the protocol's demand matcher will honor the stale promise by parking the consumer for a full load timeout on bytes that will never land; the empty round is kept precisely so that late demand gets a TYPED immediate refusal (the alternative — dropping the round — turns the same fetch into unknown-round noise). The in-flight carve-out is the custody law: a WRITE already reading the slots is not cancellable by a drain (compose: entries_129 R1 never-release-inflight-write-handle — the same source, the HANDLE axis; THIS owns the OFFER axis). RUST SHAPE: drain clears the offered set + marks finishing + fails unwritten once; the fetch path fast-fails on a finished round with an empty offer; inflight pins untouched. REGIME: any advertised-supply protocol with drainable producers (KV-block offers, cache-advertisement tables, queue capacity promises, service-discovery announcements being withdrawn). ANTI-REGIMES: offers with no demand-matching consumer (nothing to revoke for); withdrawals where the consumer polls a liveness signal anyway (the stale offer is never matched — say so); supply that cannot go stale (immutable published data). DEDUP (live greps at HEAD 2026-12-08, 3+ vocabularies, rust_perf + kernel_opt + sec): 'withdraw|revoke|advertised offer|available.clear' ZERO owners; the drain hits are entries_102's checkpoint-drain window (io axis) + entries_55's child-drain (spawn pipes) — neither is an offer-revocation law; the inflight-pin half composes entries_129 R1 never-release-inflight-write-handle (cited in-rule, never merged); entries_06's oneshot-cancel face is the adjacent protocol-finalization hygiene (receiver-drop = normal cancellation — compose). T0b PINNING TESTS (read before authoring): tests/v1/kv_offload/tiering/p2p/test_sessions.py test_drain_stores_keeps_inflight_pins_until_transport_finishes ('Drain fails queued jobs once, but cannot release slots read by a WRITE': the queued job fails at the first drain, the inflight job's result waits for the transport's poll, and the drain is idempotent — second call returns empty), plus the drain_stores/finalize arms at test_sessions.py:4481-4583. UPSTREAM: present at the pin — decision content only, never a PR. Fixture: b464_perf_fixtures.rs f464_r7a-r7d (the revocation, the round-kept late fetch, the inflight-pin carve-out, the stale-offer tamper). Plan 445 (the vLLM KV-offload distill pool, Batch 4 — the B+ tier remainders) / Research 478. Batch 464.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R8 — the cancel-before-materialize window law. ─────────────
        PerfRule {
            rule_id: "cancel-before-materialize-window".to_string(),
            name: "a job cancel is honored ONLY in the pre-materialization window — cancellation denies materialization (the allocation never runs), a cancel arriving after materialization is refused (the job runs to completion and its keys stay registered), and a finished request's queued-but-unmaterialized promotions are dropped outright".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r#"// THE DEFECT: cancel flips the flag unconditionally — even AFTER the job
// materialized (the allocation already spent). The manager's bookkeeping
// then removes the job's keys from the inflight set while the job keeps
// running and writing: the set loses a live writer's keys, and a
// cancelled-but-materialized job still consumed its allocation.
#![allow(dead_code)]

use std::collections::HashSet;

struct JobBuggy {
    cancelled: bool,
    materialized: bool,
    alloc_calls: usize,
}

fn maybe_cancel_buggy(j: &mut JobBuggy) -> bool {
    // No window check: post-materialization cancels "succeed" too.
    j.cancelled = true;
    true
}

fn materialize_buggy(j: &mut JobBuggy) -> bool {
    // Cancelled jobs are not denied materialization: the allocation runs
    // for a job the bookkeeping already wrote off.
    j.materialized = true;
    j.alloc_calls += 1;
    true
}

/// The caller's bookkeeping: removes keys it believes are cancelled.
fn drop_keys_buggy(inflight: &mut HashSet<&'static str>, keys: &[&'static str]) {
    for k in keys {
        inflight.remove(k);
    }
}
"#.to_string(),
            fixed_code: r#"// THE LAW: cancel is honored ONLY before materialization — 'Cancel if
// not already materialized. Cancellation denies job materialization. Run
// under manager lock.' A cancelled job's materialize() refuses (the
// allocation never runs); a cancel arriving past the window returns
// false (the job runs to completion, its keys stay registered); the
// caller asserts the invariant ('Cancellation prevents materialization')
// before touching the inflight-keys bookkeeping.
#![allow(dead_code)]

use std::collections::HashSet;

struct JobFixed {
    cancelled: bool,
    materialized: bool,
    alloc_calls: usize,
}

fn maybe_cancel_fixed(j: &mut JobFixed) -> bool {
    // THE WINDOW: already cancelled, or already materialized -> refused.
    if j.cancelled || j.materialized {
        return false;
    }
    j.cancelled = true;
    true
}

fn materialize_fixed(j: &mut JobFixed) -> bool {
    if j.cancelled {
        // 'Cancellation denies job materialization' — no allocation runs.
        return false;
    }
    j.materialized = true;
    j.alloc_calls += 1;
    true
}

/// The caller: only a pre-materialization cancel may drop the keys.
fn drop_keys_fixed(
    j: &JobFixed,
    inflight: &mut HashSet<&'static str>,
    keys: &[&'static str],
) -> bool {
    // THE ASSERT (the source's own): 'Cancellation prevents materialization.
    // Safe to update inflight promotion keys book-keeping.'
    if !(j.cancelled && !j.materialized) {
        return false; // a post-window cancel never touches the bookkeeping
    }
    for k in keys {
        inflight.remove(k);
    }
    true
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (correctness/bookkeeping class — the defects are a lost live-writer key registration and an allocation spent on a job already written off; never a latency; the dial9/Batch-136 annotation class). SOURCE: vllm-project/vllm @ a43016526 (the LIVE tip at the T0 re-clone 2026-12-08 — IDENTICAL to the verdict pin; every quote byte-verified at the pin; Apache-2.0). THE LAW, verbatim at the pin (vllm/v1/kv_offload/tiering/manager.py:185-191, the TieringTransferJob::maybe_cancel doc + body): 'Cancel if not already materialized. Cancellation denies job / materialization. Run under manager lock.' — `if self._is_cancelled or self.is_materialized(): return False; self._is_cancelled = True; return True`. The denied side (:196-209, materialize): `if self.is_cancelled: return False` BEFORE `alloc = self._alloc_fn(self.requested_keys, self.req_context)` — a cancelled job never runs the allocation, and the once-only asserts ('materialized more than once' / alloc_failed) keep the window one-shot. The manager caller (:1533-1538): `if transfer_job.maybe_cancel(): assert not transfer_job.is_materialized()` + '# Cancellation prevents materialization. Safe to update / # inflight promotion keys book-keeping.' — the assert IS the law's enforcement: only a pre-window cancel may release the keys from the inflight bookkeeping. The request-level sweep (_cancel_request_promotions :1541-1545): 'Stop a finished request's promotions before they materialize. / Drops queued (not yet submitted) promotions and cancels / unmaterialized in-flight promotion jobs.' The drain contract (tiering/base.py:529-531) is the window's boundary face: 'Queued (not-yet-started) transfers may be cancelled, but their / failure result must still appear in get_finished_jobs().' THE ATOM: lazy materialization splits a job's life into two regimes with opposite cancel semantics — pre-window, a cancel is FREE (it denies the allocation that would otherwise run) and must also REMOVE the key bookkeeping (nothing will write); post-window, the allocation is spent and the job must run to completion (a cancel that flips the flag anyway desynchronizes the inflight-keys set from the live writers — exactly what the source's own assert pins). RUST SHAPE: maybe_cancel refuses past the window; materialize refuses cancelled; the caller's key-release gated on cancelled && !materialized. REGIME: any lazily-materialized job graph with cancellable requests (promotion/load jobs, lazy allocation plans, queued builds, deferred commits). ANTI-REGIMES: eagerly-materialized jobs (the window is empty — cancel is either fully safe or fully unsafe, no split); cancellations whose bookkeeping is derived at completion time (nothing to desynchronize); jobs where post-materialization abort is genuinely safe AND reclaims the allocation (a different, richer mechanism — the rule does not apply). DEDUP (live greps at HEAD 2026-12-08, 3+ vocabularies, rust_perf + kernel_opt + sec): the cancel + materialize vocabulary has ZERO owners ('maybe_cancel|cancel.*window|deny.*materialization'); the cancel hits are entries_06's oneshot face (receiver-drop = normal cancellation — send-side hygiene, cited) and entries_129's wait-mode cancel law (the SAME vllm family — the HANDLE-custody axis over in-flight WRITES; THIS owns the MATERIALIZE-DEFERRAL axis over not-yet-allocated jobs — adjacent mechanisms in one family, compose cite never merge); the lazy-allocation adjacency is entries_58's reserve-then-commit capacity accounting (the ALLOCATION-budget axis — compose). T0b PINNING TESTS (read before authoring): tests/v1/kv_offload/tiering/test_tiering_offloading.py test_finished_request_cancels_submitted_fs_promotion ('req2's queued promotion is dropped outright': _pending_load_submissions empty, _inflight_promotion_keys empty, _jobs empty after the wait), test_reset_cache_with_unmaterialized_fs_promotion (a reset arriving while a promotion is queued but unmaterialized completes), test_shutdown_before_workers_ready_cancels_registration (worker registration cancelled pre-ready). UPSTREAM: present at the pin — decision content only, never a PR. Fixture: b464_perf_fixtures.rs f464_r8a-r8d (the window pin, the past-window refusal, the queued-drop sweep, the post-window tamper's desynced bookkeeping). Plan 445 (the vLLM KV-offload distill pool, Batch 4 — the B+ tier remainders) / Research 478. Batch 464. RIDER (Batch 481 / Plan 460 / Research 494 — magnitudedev/magnitude @ `328b2962` Apache-2.0, count-neutral, quotes byte-verified at the pin — the TAKE-OF-PIECES WINDOW, the same cancel-window law keyed on a different completion primitive): the expert-read lane's cancel act keys on the first WORKER TAKE of the read's pieces, not on an allocation — verbatim (inference/engine/executor/src/experts/interest.rs:74-76, the module doc): 'A read cancels only if no piece of it has begun: cancelling the unstarted pieces of a begun read fails the whole expert after its begun bytes were read, wasting them.' The begun flag's definition site (:361-364, the `Read::Reading` variant doc): 'Its read ahead is queued or running; `begun` once any piece has been taken by a worker.' The dispatch match (:3058-3059) is the window in two arms: `(Read::Reading { begun: false }, None) => Act::Cancel` vs `(Read::Reading { begun: true }, None) => Act::Keep` — past the take-window a re-plan keeps the in-flight read instead of cancelling it. Pinned upstream by interest.rs:3595 `a_passed_read_cancels_only_while_no_piece_has_begun`. THE COMPOSITION: this host owns the materialize-deferral window (the allocation is the spent resource a late cancel desynchronizes); the magnitude twin owns the byte-consumption window (the begun bytes are the spent resource — a cancel after the first worker take wastes them AND fails the expert, so the act ladder refuses). The deciding axis is WHICH DEFERRAL the job carries — allocation-pending (this rule) vs pieces-in-flight (the twin) — the window opens at the first IRREVERSIBLE spend either way. Compose, never merge. Batch 481 rider.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
