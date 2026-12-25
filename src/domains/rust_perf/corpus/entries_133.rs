//! Batch 465 — the vLLM KV-offload distill pool, Batch 5 (Plan 445;
//! Research 478). EIGHT rules, `entries_133`, all from ONE source:
//!
//! vllm-project/vllm @ `a43016526` (the LIVE tip at the T0 re-clone
//! 2026-12-08 — drift check vs the verdict pin
//! `a43016526df7be761f82ed02cb6a0cfaf0d52264`: IDENTICAL, the tip has not
//! moved; blobless sparse clone; every quote byte-verified at the pin;
//! Apache-2.0).
//!
//! The B-tier remainders, ALL suggestion-only `NotBenchable` — no GOAT
//! cells owed by grade (asserted in the plan box; every axis here is a
//! correctness/liveness/measurement-honesty class the Pareto validator
//! cannot host, the dial9/136 annotation class). One candidate staged in
//! the plan box DIFFERED at T0 and is landed under its verified law, not
//! the hint's gloss: `close-fails-unresolved-probes-and-unsettled-loads`
//! (R3) — the substance (fail-and-report loud teardown, never silent
//! discard) is exact; the "(refuses)" reading is NOT in source — `close()`
//! never raises on unresolved work, it reports every fate in a typed
//! result. T0b read the upstream pinning tests for every rule (one+ per
//! rule; the read list + the honest no-test-found disclosures live in
//! the `context_notes`). NOTHING INVENTED — every quote read at the clone
//! at the pin (`.raw/vllm`).

use crate::domains::rust_perf::PerfRule;

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn b465_rules() -> Vec<PerfRule> {
    vec![
        // ── R1 — the stalled-transfer peer fault + retain-everything law. ─
        PerfRule {
            rule_id: "stalled-transfer-faults-peer-releases-nothing".to_string(),
            name: "an in-flight write that outlives the stall timeout faults the PEER once — typed, sticky, gating all new writes to it — and the local side releases NOTHING: the transfer and its pins are retained across teardown until the transport reports the transfer stopped or a counted hold cap expires loud".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r#"// THE DEFECT: the stall detector treats the timeout as terminal — it
// faults the peer AND frees the transfer's buffers/slots in the same
// step. But a timeout is not evidence the WRITE stopped: the bytes may
// still be landing into memory that is now being reused (the measured
// incident #59790 — a WRITE kept landing after the remote agent was
// removed while its handle already raised). The freed slot hands a live
// writer a destination someone else now owns.
#![allow(dead_code)]

use std::collections::BTreeMap;

struct PeerLinkBuggy {
    stall_timeout_ticks: u64,
    now: u64,
    peer_fault: Option<String>,
    transfers: BTreeMap<u64, TransferBuggy>,
    free_slots: Vec<u64>, // slots ready for reuse
}

struct TransferBuggy {
    id: u64,
    slot: u64,
    submitted_at: u64,
    state: StateBuggy,
}

#[derive(PartialEq, Clone, Copy)]
enum StateBuggy {
    Inflight,
    Done,
}

impl PeerLinkBuggy {
    fn poll(&mut self) {
        let timed_out: Vec<u64> = self
            .transfers
            .values()
            .filter(|t| {
                t.state == StateBuggy::Inflight
                    && self.now - t.submitted_at > self.stall_timeout_ticks
            })
            .map(|t| t.id)
            .collect();
        for tid in timed_out {
            self.peer_fault.get_or_insert_with(|| format!("transfer {tid} stalled"));
            // THE DEFECT: timeout treated as terminal — the slot is freed
            // even though nothing proved the WRITE stopped landing.
            if let Some(t) = self.transfers.remove(&tid) {
                self.free_slots.push(t.slot);
            }
        }
    }

    fn allocate(&mut self) -> Option<u64> {
        self.free_slots.pop()
    }
}
"#.to_string(),
            fixed_code: r#"// THE LAW: 'Fault the peer once a transfer outlives the stall timeout.
// An RDMA WRITE posted to a live NIC completes or errors within
// milliseconds; one NIXL still reports PROC/PEND long after points at
// a wedged lane or endpoint, which nothing else would ever surface.
// The fault stops new WRITEs to this peer and ends the session, but
// releases nothing: the transfer and its pins are retained across
// teardown until the transport reports it stopped.' The fault lands in
// the same poll that would serve a new fetch; a WRITE the transport
// reports done in that very poll completes and does NOT fault.
#![allow(dead_code)]

use std::collections::BTreeMap;

#[derive(PartialEq, Clone, Copy)]
enum State {
    Inflight,
    Done,
    Stopped,
}

#[derive(Clone, Copy)]
struct Transfer {
    id: u64,
    slot: u64,
    submitted_at: u64,
    state: State,
}

struct PeerLinkFixed {
    stall_timeout_ticks: u64,
    now: u64,
    peer_fault: Option<String>,
    transfers: BTreeMap<u64, Transfer>,
    retained: BTreeMap<u64, u64>, // tid -> pinned store job (released NOTHING)
    cancelled: Vec<(u64, &'static str)>,
    poll_retired: Vec<u64>,       // tids the transport reports stopped
}

impl PeerLinkFixed {
    fn poll(&mut self) {
        // completions first: a done-in-this-poll transfer is NOT stalled.
        let done: Vec<u64> = self
            .transfers
            .values()
            .filter(|t| t.state == State::Inflight && self.now >= t.submitted_at)
            .map(|t| t.id)
            .collect();
        for tid in done {
            if let Some(t) = self.transfers.get_mut(&tid) {
                t.state = State::Done;
            }
        }
        if self.peer_fault.is_some() {
            return; // the fault stops new WRITEs; release stays transport-gated
        }
        let stalled = self
            .transfers
            .values()
            .filter(|t| t.state == State::Inflight)
            .copied()
            .min_by_key(|t| t.submitted_at);
        if let Some(t) = stalled {
            if self.now - t.submitted_at > self.stall_timeout_ticks {
                self.peer_fault =
                    Some(format!("transfer stalled for {}s", (self.now - t.submitted_at) / 10));
                // THE RETAIN: nothing is released. Cancel in wait mode; the
                // transfer and its store-job pin stay across teardown.
                self.cancelled.push((t.id, "wait"));
                self.retained.insert(t.id, t.slot);
            }
        }
        // release ONLY what the transport reports stopped (poll_retired),
        // or a counted hold cap expiry (logged loud, counted) — never the
        // timeout itself.
        for tid in self.poll_retired.clone() {
            if let Some(t) = self.transfers.remove(&tid) {
                self.retained.remove(&tid);
                let _ = t.slot; // slot reusable NOW: the transport said stopped
            }
        }
    }

    fn can_serve_new_write(&self) -> bool {
        self.peer_fault.is_none()
    }
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (correctness/custody class — the defect is a live writer handed a reused destination; never a hot-loop latency; the dial9/Batch-136 annotation class). SOURCE: vllm-project/vllm @ a43016526 (the LIVE tip at the T0 re-clone 2026-12-08 — IDENTICAL to the verdict pin; every quote byte-verified at the pin; Apache-2.0). THE LAW, verbatim at the pin (vllm/v1/kv_offload/tiering/p2p/session/server.py:1298-1305, _check_stalled_transfers doc): 'Fault the peer once a transfer outlives the stall timeout. / An RDMA WRITE posted to a live NIC completes or errors within / milliseconds; one NIXL still reports PROC/PEND long after points at / a wedged lane or endpoint, which nothing else would ever surface. / The fault stops new WRITEs to this peer and ends the session, but / releases nothing: the transfer and its pins are retained across / teardown until the transport reports it stopped.' The retention law's evidence is measured in-source (tiering/p2p/data/nixl.py:92-96): 'about the WRITE itself; #59790 measured a WRITE that kept landing after / `remove_remote_agent` while its handle raised `nixlNotFoundError`. / Such a transfer stays inflight, so its pins and the peer's destination / blocks are not reused under it.' The disconnect ladder names the wait's futility (session.py:520-521): 'A stalled transfer would never drain, and teardown retains / whatever is still running, so waiting buys nothing.' — disconnect is immediate when stalled (else a bounded 10 s drain), and the hold itself is bounded: a 30 s retention cap whose expiry is COUNTED and logged ERROR (never a silent force-release). The stall timeout is env-tunable (vllm/envs.py:263 VLLM_P2P_TRANSFER_STALL_TIMEOUT_S = 20.0); 0 disables the detector. THE ATOM: a timeout is evidence the lane WEDGED, never evidence the WRITE stopped — the two need opposite responses (peer fault = stop offering it work; retain = keep trusting the bytes still in flight), and collapsing them turns a liveness repair into a data-corruption bug (the freed slot is a live writer's destination). Release is a TRANSPORT-TERMINAL event (poll_retired) or a counted cap expiry, never a timer verdict. RUST SHAPE: the stall check reads the OLDEST inflight transfer's age; the fault is typed + sticky and gates new writes in the same poll; cancel is wait-mode; the retained map holds tid -> pinned job; only poll-observed terminal states release. REGIME: RMA/GPU-write transports with async completion (RDMA writes, io_uring, CUDA copies, any fire-and-forget DMA), peer sessions with per-transfer pins. ANTI-REGIMES: transports whose timeout IS a kernel completion guarantee (acked protocols — release at once is correct there); a proven-terminal failure (remote disconnect observed — the release path applies); zero-capability detectors (the stall probe disabled = the env's 0). DEDUP (live greps at HEAD 2026-12-08, 3+ vocabularies, rust_perf + kernel_opt + sec): 'stall timeout|fault the peer|transfer stalled' ZERO owners; 'faulted_peers' hits are entries_129 R1's own state Vec (the HANDLE-custody axis — THIS owns the TIMEOUT-DETECTOR axis over the same family; compose cite never merge); the retain-on-failure adjacency is entries_129 R3 failed-transfer-release-deferred-behind-quiescence-event (the FAILURE axis behind a quiescence event — THIS the STALL axis behind a transport-terminal poll; both are never-release laws keyed by different evidence classes) + entries_130 R7 ack-only-after-writes-cannot-land (the ACK gate — same source family); entries_06's Nagle stall is a per-exchange latency axis (unrelated). T0b PINNING TESTS (read before authoring): tests/v1/kv_offload/tiering/p2p/test_sessions.py — test_transfer_under_stall_timeout_keeps_session (:4407, sub-timeout age keeps the session alive + peer_fault None), test_transfer_done_in_same_poll_is_not_stalled (:4415, docstring 'A WRITE past the stall timeout that the transport reports done in this very poll completes; it does not fault the peer'), test_stalled_transfer_faults_peer_without_releasing (:4426, docstring 'A WRITE past the stall timeout faults the peer at once (no drain wait), and close() retains it with its store job still pinned' — asserts data_plane_fault.startswith(\"transfer stalled for\"), retained == {tid: frozenset({1})}, the store NOT failed, the transfer still in the transport, cancel modes all 'wait'), test_stalled_peer_gets_no_new_writes (:4445, the fault lands in the same poll that would serve a new fetch — no second transfer), test_stall_timeout_zero_disables (:4456). UPSTREAM: present at the pin — decision content only, never a PR. Fixture: b465_perf_fixtures.rs f465_r1a-r1d (the done-in-same-poll completion, the fault + no-new-writes gate, the close-time retain with pinned store job, the tamper's freed-slot live-writer corruption). Plan 445 (the vLLM KV-offload distill pool, Batch 5 — the B-tier remainders) / Research 478. Batch 465. RIDER (Batch 474 T2 / Plan 452 / Research 486 face 11 — the IMMEDIATE TWO-SIDED RELEASE contrast, PcificLtd/perence @ 72e5739f161b5900a9305ee667d2bcfee42be761, MIT, crates/qwen4-rdma/src/queues.rs, quotes verified at the pin): the staged queue's Stage-1 bootstrap `bootstrap_next` releases on EVERY partial-failure arm BOTH SIDES at once — the local side `release_prefill_resources` (radix un-pin + KV-page release + SSM-slot release, fn at :142) AND the peer side `decode.abort_pending_transfer(&req.request_id)` (five arms :197/:212/:224/:237/:250); the source's own test `partial_rdma_write_failure_releases_prefill_kv_and_ssm_resources` (:1371) pins the contract. THE CONTRAST IS THE CONTENT (the third release policy of this family): perence releases IMMEDIATELY because its failure arms are LOCAL-RESOURCE failures (radix pin, pool allocation) that fire BEFORE any bytes are in flight — the peer holds only a preallocation, so abort-at-once is safe; THIS rule retains because a STALL is not evidence the write stopped (the bytes may still be landing); entries_129 R2 (failed-transfer-release-deferred-behind-quiescence-event) retains until the I/O's own event. The deciding axis across all three: what EVIDENCE the failure carries about in-flight side effects — local-allocation failure (nothing in flight: release both sides now), I/O failure (the write may own the buffer: defer behind the event), stall-with-no-completion (the write may live: retain to transport-terminal). Compose, never merge. Plan 452 T2.3 / Research 486 face 11. Batch 474 T2 rider. FACE (Batch 580, Plan 579 / Research 585 — the abort-before-release escalation instance, count-neutral — cloudflareresearch/infire @ `eab00796` Apache-2.0): release NOTHING on an unprovable drain state — the escalation tier beside this rule's counted hold. infire-server/src/disaggregated/mooncake.rs:205-213 verbatim: `fn abort_on_unresolved_transfer(request_id: &str, error: mooncake::MooncakeError) -> ! { eprintln!(\"Mooncake transfer {request_id} cannot be proven drained: {error}; aborting to avoid releasing cache pages\"); // Returning could release source pages while RDMA may still read them. // Aborting avoids the worker park that would deadlock manager shutdown. std::process::abort() }` — when the transfer cannot be proven terminal the process ABORTS rather than returning: a return would drop into the release path and free source pages an in-flight RDMA read may still touch, and the abort also avoids the worker-park deadlock in manager shutdown. The same release-nothing law this rule owns, at the process-abort escalation tier (their fault tier is a hard abort; this rule's tier is the counted hold — the tier choice is per-system, the never-release invariant is shared). The sibling abort sites carry the same invariant at the unregister/stop paths: :82-85 \"Mooncake failed to unregister cache arena rank {}: {error}; aborting before CUDA allocation release\" and :139-144 \"Mooncake worker did not stop within 300 seconds; aborting before CUDA allocation release\" / \"Mooncake worker panicked; aborting before CUDA allocation release\". Quotes re-verified at the pin this session. Count-neutral.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R2 — the send-failure peer-death transition law. ─────────────
        PerfRule {
            rule_id: "send-failure-marks-dead-not-swallowed".to_string(),
            name: "a peer send failure is a peer-DEATH transition — typed, first-cause sticky, observed by the manager's reaper — that fails every in-flight lookup/load toward the dead peer, never log-and-continue: a swallowed send leaves the session alive, never reaped, and the consumer's lookups return RETRY until the consumer's own timeout".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r#"// THE DEFECT: the send is wrapped in a swallow — one warning line, the
// message dropped, the session stays "alive". Nothing transitions: the
// reaper never observes the death, in-flight lookups toward the peer
// keep returning RETRY, and every consumer parks until its OWN load
// timeout on an answer that can never arrive.
#![allow(dead_code)]

use std::collections::BTreeMap;

struct SessionBuggy {
    alive: bool,
    inflight: BTreeMap<u64, InflightBuggy>,
    warnings: Vec<String>,
}

struct InflightBuggy {
    req: &'static str,
    retries: u64,
}

impl SessionBuggy {
    fn send(&mut self, msg: &str) {
        let result = transport_send(msg);
        if result.is_err() {
            // THE SWALLOW: log + drop. The session keeps its liveness; the
            // failure never becomes a state transition.
            self.warnings.push(format!("send failed: {msg}"));
        }
    }

    fn lookup(&mut self, job: u64) -> &'static str {
        let i = self.inflight.get_mut(&job).expect("job");
        i.retries += 1;
        "RETRY" // forever, until the consumer's own timeout
    }
}

fn transport_send(_msg: &str) -> Result<(), &'static str> {
    Err("broken pipe")
}
"#.to_string(),
            fixed_code: r#"// THE LAW: 'A send failure means the connection is broken. Swallowing it
// silently strands every in-flight lookup/load toward this peer: the
// session stays alive, is never reaped, and the consumer's lookup()
// keeps returning RETRY until the HTTP client times out. Mark the
// connection dead so the manager reaps the session on its next poll and
// surfaces the stranded work as failures.' The death cause is sticky
// (the FIRST cause recorded wins) and the transport itself never
// blocks: a full send queue RAISES so the caller transitions instead
// of stalling while holding the manager lock.
#![allow(dead_code)]

use std::collections::BTreeMap;

struct SessionFixed {
    alive: bool,
    death_reason: Option<String>,
    inflight: BTreeMap<u64, &'static str>,
}

impl SessionFixed {
    fn send(&mut self, msg: &str) {
        if transport_send(msg).is_err() {
            // THE TRANSITION: typed, sticky, idempotent.
            self.mark_dead(&format!("send of {msg} failed"));
        }
    }

    fn mark_dead(&mut self, reason: &str) {
        if self.death_reason.is_none() {
            self.death_reason = Some(reason.to_string()); // first cause wins
        }
        self.alive = false; // liveness only — close stays a separate act
    }

    /// The manager's reaper consumes the dead mark and fails the
    /// stranded work TYPED (one round trip, never RETRY-forever).
    fn reap(&mut self) -> Vec<(u64, &'static str)> {
        if self.alive {
            return Vec::new();
        }
        let failed: Vec<(u64, &'static str)> = self
            .inflight
            .iter()
            .map(|(job, req)| (*job, *req))
            .collect();
        self.inflight.clear();
        failed
    }

    fn lookup(&mut self, job: u64) -> &'static str {
        if !self.alive {
            return "FAILED"; // the consumer sees the failure immediately
        }
        let _ = self.inflight.get(&job);
        "PENDING"
    }
}

fn transport_send(_msg: &str) -> Result<(), &'static str> {
    Err("broken pipe")
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (liveness/correctness class — the defect is consumers parked to their own timeout on an answer that can never arrive; never a hot-loop latency; the dial9/Batch-136 annotation class). SOURCE: vllm-project/vllm @ a43016526 (the LIVE tip at the T0 re-clone 2026-12-08 — IDENTICAL to the verdict pin; every quote byte-verified at the pin; Apache-2.0). THE LAW, verbatim at the pin (vllm/v1/kv_offload/tiering/p2p/session/session.py:807-813, the _do_send except arm): 'A send failure means the connection is broken. Swallowing it / silently strands every in-flight lookup/load toward this peer: / the session stays alive, is never reaped, and the consumer's / lookup() keeps returning RETRY until the HTTP client times out. / Mark the connection dead so the manager reaps the session on / its next poll and surfaces the stranded work as failures.' + :819 `self._mark_dead(f\"send of {msg.get(TYPE_KEY)} failed\")`. The transport half is the fail-loud contract (tiering/p2p/control/zmq.py:98-104): 'Never blocks: callers hold the tiering manager lock. Raises / ConnectionError once _SNDHWM messages are queued for the peer, so the / owning session marks the connection dead instead of stalling.' The death cause is STICKY first-cause (`_death_reason` set only `if self._death_reason is None`), liveness-only (mark_dead cannot turn close() into a no-op — `_dead` and `_closed` are deliberately distinct 'so mark_dead() cannot turn close() into a no-op and leak'), and the same mark drives the OTHER fault lanes (block-length mismatch, config-fingerprint mismatch, hash-seed mismatch, disconnect). THE ATOM: a message-level failure on a STATEFUL peer channel is not noise to log — it is the peer's health signal, and the response must be a state transition (typed dead + reaper-visible + stranded work failed typed) rather than a dropped message with intact liveness; the alternative failure mode is every consumer discovering the death independently at its own timeout (N parked consumers instead of one typed failure fan-out). RUST SHAPE: send returns Result; the failure arm calls mark_dead(reason); the reason is sticky-first-cause; a reaper sweep fails all in-flight work addressed to the peer in one pass; the transport raises on would-block instead of blocking a lock-holding caller. REGIME: stateful peer sessions over queues/sockets (control planes, replication links, KV-transfer peers, service meshes) where a send failure implies link death. ANTI-REGIMES: stateless datagram paths (per-message loss is normal — retry, never a death transition); send failures retryable in-band against a known-live peer (bounded retry + backoff first); lossy-by-design channels. DEDUP (live greps at HEAD 2026-12-08, 3+ vocabularies, rust_perf + kernel_opt + sec): 'mark dead|fail_send|raising send|send of .* failed' ZERO owners; the swallow hits are entries_69's arm-B (eviction-ledger classification — the PEER-VS-SELF error-KIND axis; THIS is a peer-DEATH TRANSITION on any send exception — adjacent genus, compose cite); entries_132 R6 reaped-id-retention-exceeds-peer-timeout is the REAPER's other half (the late-fetch refusals after the reap — cited, same lifecycle); entries_132 R3's shutdown refusal loudness is the silent-skip hazard class (cited). T0b PINNING TESTS (read before authoring): tests/v1/kv_offload/tiering/p2p/test_sessions.py — test_send_failure_marks_connection_dead (docstring 'A raising send must mark the connection dead, not silently drop the message — otherwise the session lingers alive, is never reaped, and in-flight lookups/loads toward the dead peer hang forever'), test_failed_ack_send_marks_connection_dead (:524, the ack-send raise with deferred registration), test_duplicate_connect_during_registration_is_rejected (:533, the same transition for protocol violations), test_death_reasons (:4459, sticky cause progression 'control connection lost' -> 'peer disconnected'), the zmq HWM contract at tiering/p2p/control/zmq.py:98-104. UPSTREAM: present at the pin — decision content only, never a PR. Fixture: b465_perf_fixtures.rs f465_r2a-r2d (the raise -> dead transition + sticky cause, the reaper's one-pass typed failures, the would-block-raises transport contract, the tamper's RETRY-forever strand). Plan 445 (the vLLM KV-offload distill pool, Batch 5 — the B-tier remainders) / Research 478. Batch 465. FACE (Batch 563, Plan 577 / Research 584, count-neutral - the payload-recovery rider): ugoa/monet @ 0e2dd7d4678cc07591e4df4b06577a2293e5603b (MIT, clone .raw/monet) recovers the PAYLOAD from the send failure before treating the worker as dead - the round-robin dispatch (acceptor.rs:283-292 verbatim: \"Sends the connection to the workers in turn. A worker that has stopped is dropped from the list, and the next one gets the connection.\" with the send-arm shape whose Err arm takes the stream BACK OUT of the error and hands it to the next worker) - the dead-marking half is this rule law (a failed send marks the receiver dead and it leaves the list), the recovery half is the rider: the ERROR CARRIES the undelivered value (into_inner posture), so the failure costs zero redelivery work for the payload - a send API whose error swallows the value forces the caller to re-produce it. Compose, never merge.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R3 — the teardown fail-and-report law (the DIFFERS candidate,
        //    landed under its verified mechanism: close() never refuses —
        //    it reports every in-flight fate in a typed teardown result). ─
        PerfRule {
            rule_id: "close-fails-unresolved-probes-and-unsettled-loads".to_string(),
            name: "a session close() NEVER refuses or silently discards — it walks every tracked request and returns a typed teardown report (failed_jobs, failed_req_ids for UNRESOLVED probes, failed_stores, retained transfers), sets each failed item's deferred release AT the close point, and surfaces every deliberate discard with its reason — so the consumer's lookup observes a typed failure instead of waiting on an answer that can never arrive".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r#"// THE DEFECT: close() drops the session's bookkeeping without walking
// it. In-flight loads vanish without a failed result (the consumer's
// wait never resolves); probes that never got an answer are simply
// gone (the consumer's lookup defers forever); and the whole teardown
// is silent — nothing tells the manager which work died with the
// session, so the stranded work is discovered one timeout at a time.
#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};

struct SessionBuggy {
    loads: BTreeMap<u64, LoadBuggy>,
    probes: BTreeMap<&'static str, ProbeBuggy>,
    stores: BTreeMap<u64, bool>, // job -> still pinned
}

struct LoadBuggy {
    req: &'static str,
    released: bool,
}

struct ProbeBuggy {
    resolved: Option<bool>,
}

impl SessionBuggy {
    fn close_buggy(self) -> &'static str {
        // THE SILENT DROP: everything is discarded, nothing reported.
        let _ = self.loads;
        let _ = self.probes;
        let _ = self.stores;
        "closed"
    }

    fn lookup_after_close(&self, _req: &str) -> &'static str {
        // The consumer's question: was my probe answered? The bookkeeping
        // is gone, so the caller cannot distinguish answered from dead.
        "DEFER" // defers forever on the dead peer
    }
}
"#.to_string(),
            fixed_code: r#"// THE LAW: 'failed_jobs: client load job_ids to fail. failed_req_ids:
// client kv_request_ids to fail — in-flight loads plus requests with an
// unresolved symmetric-P2P probe toward the now-dead peer. The manager
// fails these so the consumer's lookup() falls back to local prefill
// instead of deferring forever on an answer that can never arrive.'
// Resolved probes are NOT reported (their answer is in). Every failed
// load's deferred release is set at the close point ('The end of the
// session is the release point for every load already reported failed'),
// results never collected still owe their job an outcome, and a WRITE
// that may still be landing is retained, never released. Even a
// deliberate discard at process shutdown carries its reason.
#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};

struct CloseReport {
    failed_jobs: Vec<u64>,
    failed_req_ids: Vec<&'static str>,
    failed_stores: Vec<u64>,
    retained: BTreeMap<u64, u64>, // tid -> pinned store job
}

struct SessionFixed {
    loads: BTreeMap<u64, Load>,
    probes: BTreeMap<&'static str, bool>, // req -> resolved?
    stores: BTreeMap<u64, bool>,          // job -> still pinned by a WRITE
    transfers_running: BTreeSet<u64>,
    miss_feed: Vec<&'static str>,         // what lookup() will observe
}

struct Load {
    req: &'static str,
}

impl SessionFixed {
    fn close(&mut self) -> CloseReport {
        let mut report = CloseReport {
            failed_jobs: Vec::new(),
            failed_req_ids: Vec::new(),
            failed_stores: Vec::new(),
            retained: BTreeMap::new(),
        };
        // 'Results never collected still owe their job an outcome.'
        for (job, load) in &self.loads {
            report.failed_jobs.push(*job);
            if !report.failed_req_ids.contains(&load.req) {
                report.failed_req_ids.push(load.req);
            }
            self.miss_feed.push(load.req); // lookup() observes the failure
        }
        for (req, resolved) in &self.probes {
            // resolved probes are NOT reported: their answer is in.
            if !resolved && !report.failed_req_ids.contains(req) {
                report.failed_req_ids.push(*req);
                self.miss_feed.push(*req);
            }
        }
        for (job, pinned) in &self.stores {
            if !*pinned {
                report.failed_stores.push(*job);
            }
            // a pinned store's WRITE may still land: RETAINED, never released
        }
        for tid in &self.transfers_running {
            report
                .retained
                .entry(*tid)
                .or_insert(0);
        }
        self.loads.clear();
        self.probes.clear();
        report
    }

    fn lookup_after_close(&self, req: &str) -> &'static str {
        if self.miss_feed.contains(&req) {
            "FAILED" // typed failure -> the consumer falls back, never defers
        } else {
            "ANSWERED"
        }
    }
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (liveness/teardown class — the defect is consumers deferring forever on dead-session answers; never a hot-loop latency; the dial9/Batch-136 annotation class). SOURCE: vllm-project/vllm @ a43016526 (the LIVE tip at the T0 re-clone 2026-12-08 — IDENTICAL to the verdict pin; every quote byte-verified at the pin; Apache-2.0). T0 VERDICT DISCLOSURE: the plan box staged this candidate with a '(refuses)' gloss that is NOT in source — close() never raises on unresolved work; the VERIFIED law is fail-and-report loud, landed under the verified mechanism (the coined id keeps the verdict's name; the gloss correction is this rule's first disclosure). THE LAW, verbatim at the pin (vllm/v1/kv_offload/tiering/p2p/session/session.py:414-418, the SessionCloseResult doc): 'failed_jobs: client load job_ids to fail. / failed_req_ids: client kv_request_ids to fail — in-flight loads plus / requests with an unresolved symmetric-P2P probe toward the / now-dead peer. The manager fails these so the consumer's lookup() / falls back to local prefill instead of deferring forever on an / answer that can never arrive.' The release point (client.py:684-688): 'A request is failed if it has a load in flight (its job fails) or / holds an unresolved symmetric-P2P probe (its lookup() would defer / forever on an answer that can never arrive). See `ClientCloseResult`. / The end of the session is the release point for every load already / reported failed: their deferred releases are set here.' + client.py:690-699: '# Results never collected still owe their job an outcome.' The retained-WRITE half (test_sessions.py:3672-3675, test_close_retains_running_transfer doc): 'close() must not release a WRITE that may still be landing. / It cancels in wait mode; a transfer still running is reported as / retained with its store job, which stays pinned, and only the jobs / no transfer reads are returned as failed.' Even the deliberate discard is NAMED (tiering/p2p/manager.py:1325-1328): '# Orphan ctxs from close() are intentionally dropped: the manager is / # being torn down' — and a graceful drain path (_drain_inflight_for_shutdown) is the sibling for shutdown ORDER, not a substitute for the failure report. THE ATOM: teardown is a decision point for every in-flight item — each one gets a TYPED fate (failed + released / failed + retained / answered / deliberately-discarded-with-reason), because the consumer's next question (lookup) must observe that fate instead of waiting on a channel nobody will ever signal; a silent close defers the death discovery to every consumer's own timeout, one at a time. RUST SHAPE: close() returns a typed report struct; the failed sets drive a miss feed the lookup path reads; deferred releases are SET at close (never later); retained entries keep their pins; deliberate discards carry their reason in-comment. REGIME: peer sessions, connection pools, job runners — any teardown over in-flight work whose consumers wait on answers. ANTI-REGIMES: teardowns whose consumers poll a liveness signal anyway (the stale answer is never waited on — say so); refuse-until-drained barriers (a DIFFERENT mechanism — the source explicitly abandons pending registration: 'nothing will ack this peer now'); ownerless fire-and-forget work (nothing waits on it). DEDUP (live greps at HEAD 2026-12-08, 3+ vocabularies, rust_perf + kernel_opt + sec): 'failed_jobs|teardown report|close.*unresolved probe' ZERO owners; entries_132 R3 shutdown-stops-driver-thread-before-tearing-driven-resources owns the shutdown ORDER axis (stop the driver thread first — cited, same repo; THIS owns the FATE-REPORT axis over the same teardown seam); sec probe-unknown-tri-state owns the TYPED-VERDICT axis over security probes (Confirmed/Refused/Unknown — the unresolved-probe arm is teardown's twin; compose cite); sec ambiguous-outcome-staging-retention owns retain-on-ambiguity (opposite trigger — ambiguity retains, a dead session FAILS; cited); entries_129 R1/R3 own the retained-WRITE half (compose). T0b PINNING TESTS (read before authoring): tests/v1/kv_offload/tiering/p2p/test_sessions.py — test_close_returns_pending_loads_and_stores (:3666, failed_jobs {1,2} + failed_req_ids {req-1,req-2} + failed_stores {10}), test_close_retains_running_transfer (:3678, the retained-WRITE law + wait-mode cancel + only unpinned jobs failed), test_close_releases_stopped_transfer (:3701, a stopped transfer is released not retained), test_close_surfaces_inflight_lookups (:3729, docstring 'close() reports kv_request_ids whose symmetric-P2P probe is still unresolved; resolved probes are not reported (their answer is in)'), test_close_returns_open_batch_ctxs_as_failed_serves (:2040), the SessionCloseResult doc at session.py:99-106. UPSTREAM: present at the pin — decision content only, never a PR. Fixture: b465_perf_fixtures.rs f465_r3a-r3d (the typed report with resolved-probes excluded, the retained WRITE + released stopped, the lookup-observes-failure feed, the tamper's silent-drop defers-forever). Plan 445 (the vLLM KV-offload distill pool, Batch 5 — the B-tier remainders) / Research 478. Batch 465.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R4 — the poll-completions-before-decide law. ──────────────────
        PerfRule {
            rule_id: "poll-completions-before-lookup-or-eviction".to_string(),
            name: "every decision path that reads residency or evictability drains the completion queue FIRST — lookup polls before scoring (a finished promotion reads HIT, not stale HIT_PENDING/MISS) and the eviction decision polls UNCONDITIONALLY, deliberately bypassing the once-per-step gate that an earlier lookup in the same step would otherwise leave set (the in-source comment names that exact regression)".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r#"// THE DEFECT: the eviction decision reuses the lookup's once-per-step
// gate. The gate was already set by this step's first lookup, so the
// eviction path skips the poll — it scores eviction against ref_counts
// that completed cascade/promotion jobs still hold, and against keys
// whose promotion finished (the chunk is now a HIT) but still reads as
// MISS. The freshest completions never reach the decision.
#![allow(dead_code)]

use std::collections::BTreeMap;

struct TierBuggy {
    completed: Vec<u64>, // finished job ids not yet drained
    processed_this_step: bool,
    ref_cnt: BTreeMap<u64, i64>,
    step_ended: bool,
}

impl TierBuggy {
    fn lookup(&mut self, key: u64) -> &'static str {
        self.maybe_process(); // gated: at most once per step
        if self.ref_cnt.contains_key(&key) {
            "HIT"
        } else {
            "MISS"
        }
    }

    fn maybe_process(&mut self) {
        if self.processed_this_step {
            return; // the once-per-step gate
        }
        self.processed_this_step = true;
        self.drain();
    }

    /// THE EVICTION PATH — reuses the same gated poll.
    fn evict_candidate(&mut self) -> Option<u64> {
        self.maybe_process(); // THE DEFECT: the gate was set by lookup()
        self.ref_cnt
            .iter()
            .find(|(_, &c)| c == 0)
            .map(|(&k, _)| k)
    }

    fn drain(&mut self) {
        for job in self.completed.drain(..) {
            *self.ref_cnt.entry(job).or_insert(0) -= 1;
        }
    }

    fn on_step_end(&mut self) {
        self.processed_this_step = false;
        self.step_ended = true;
    }
}
"#.to_string(),
            fixed_code: r#"// THE LAW: 'CRITICAL: This method polls for finished jobs FIRST to
// ensure that any completed async transfers have their ref_cnt
// decremented before the primary tier makes eviction decisions.' — and
// the eviction path's poll is UNCONDITIONAL, in-source: '# Unconditional,
// not _maybe_process_finished_jobs(): eviction must see the freshest
// completions, and on_schedule_end now runs at the very end of the step,
// so the once-per-step gate would otherwise still be set by this step's
// first lookup() and skip the poll.' Lookup keeps the once-per-step gate
// ('Poll first so a promotion that finished since the last call is
// already reflected as HIT (not stale HIT_PENDING/MISS) below, and so
// chunks freed by cascade or promotion completions are evictable in
// time for a promotion this lookup may initiate'); an on_step_end
// catch-all is the backstop.
#![allow(dead_code)]

use std::collections::BTreeMap;

struct TierFixed {
    completed: Vec<u64>,
    processed_this_step: bool,
    ref_cnt: BTreeMap<u64, i64>,
}

impl TierFixed {
    fn lookup(&mut self, key: u64) -> &'static str {
        self.maybe_process(); // gated: at most once per step
        if self.ref_cnt.contains_key(&key) {
            "HIT"
        } else {
            "MISS"
        }
    }

    fn maybe_process(&mut self) {
        if self.processed_this_step {
            return;
        }
        self.processed_this_step = true;
        self.drain();
    }

    /// THE EVICTION PATH: the poll is UNCONDITIONAL — never the gate.
    fn evict_candidate(&mut self) -> Option<u64> {
        self.drain(); // eviction must see the freshest completions
        self.ref_cnt
            .iter()
            .find(|(_, &c)| c == 0)
            .map(|(&k, _)| k)
    }

    fn drain(&mut self) {
        for job in self.completed.drain(..) {
            *self.ref_cnt.entry(job).or_insert(0) -= 1;
        }
    }

    fn on_step_end(&mut self) {
        self.processed_this_step = false;
        self.drain(); // the catch-all backstop
    }
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (decision-freshness class — the defect is an eviction decision scored against stale ref_counts/residency; never a hot-loop latency; the dial9/Batch-136 annotation class). SOURCE: vllm-project/vllm @ a43016526 (the LIVE tip at the T0 re-clone 2026-12-08 — IDENTICAL to the verdict pin; every quote byte-verified at the pin; Apache-2.0). THE LAW, verbatim at the pin (vllm/v1/kv_offload/tiering/manager.py:1249-1251, prepare_store's Step 1): 'CRITICAL: This method polls for finished jobs FIRST to ensure that any / completed async transfers have their ref_cnt decremented before the / primary tier makes eviction decisions.' The unconditional arm IS the decision content (manager.py:1276-1279): '# Unconditional, not _maybe_process_finished_jobs(): eviction must see / # the freshest completions, and on_schedule_end now runs at the very end / # of the step, so the once-per-step gate would otherwise still be set by / # this step's first lookup() and skip the poll.' The lookup half (manager.py:927-931): '# Poll first so a promotion that finished since the last call is / # already reflected as HIT (not stale HIT_PENDING/MISS) below, and / # so chunks freed by cascade or promotion completions are evictable / # in time for a promotion this lookup may initiate.' The gate itself (manager.py:697-707): 'Poll secondary tiers for completed jobs (at most once per step). / Guarded by _processed_jobs_this_step: the first call in an engine step / does the actual polling; subsequent calls are no-ops. The flag is reset / in on_schedule_end() at the end of each step.' — the algorithm doc (:906-910) names the poll as step 1 of EVERY lookup: '1. Process any completed async jobs first. 2. Query primary tier — short-circuit on hit or in-flight. 3. On primary miss, query secondary tiers — stop on first hit and initiate promotion.' The backstop (:1615): an on_step_end poll 'guarantees jobs are processed even on steps where' no decision path ran. THE ATOM: completed async transfers CHANGE the decision inputs two ways — cascade completions decrement ref_cnt (a chunk is evictable again) and promotion completions flip a not-ready chunk to HIT (ref_cnt −1 -> 0, evictable for the first time) — so any decision reading evictability or residency without draining answers a question about last step's world; the gate is a THROUGHPUT optimization for repeated reads, and the bug class is promoting the gate onto the write-side decision (the in-source comment is literally a regression warning naming that edit). RUST SHAPE: lookup/claim/commit poll-first through the idempotent once-per-tick gate; the eviction-sizing path drains UNCONDITIONALLY per call; a tick-end catch-all drains whatever no decision touched; the gate flag resets at the tick boundary and is never consulted by the eviction path. REGIME: decision paths over async-completed shared state (transfer completions, job results, cache fills — any scorer/evictor/admitter reading counters that completions mutate). ANTI-REGIMES: a pushed completion model (callback/waker drives the decider — poll-first is a wasted sweep); decisions that are pure functions of already-resolved state (no completion mutates their inputs); a dedicated completion thread holding the decision lock (no staleness window exists). DEDUP (live greps at HEAD 2026-12-08, 3+ vocabularies, rust_perf + kernel_opt + sec): 'poll first|fresh completions|process_finished' ZERO owners outside this family's landed rules; the drain-order adjacencies are entries_118 sq-overflow-lane-drains-before-next-submit (the io SQ drain-before-submit axis — compose cite) and entries_81 wal-watermark-pinned-before-snapshot (the read-ORDER invariant — the capture-before-pin twin); entries_132 R4 tier-poll-thread is the OFF-THREAD poller's fairness axis (cited, same source family). T0b PINNING TESTS (read before authoring): tests/v1/kv_offload/tiering/test_tiering_offloading.py:1059-1085 — the per-step gate block ('End of step 1: _maybe_process_finished_jobs() was already called by prepare_store() above (setting the per-step flag), so on_schedule_end() does NOT poll get_finished_jobs() again — cascade completions remain unprocessed until the next step' + 'End of step 2: flag was reset, so _maybe_process_finished_jobs() runs and processes the cascade completions (complete_read -> ref_cnt--)'), test_lookup_from_primary (:1090), the manager's own CRITICAL + unconditional comments (quoted above, read at the pin). UPSTREAM: present at the pin — decision content only, never a PR. Fixture: b465_perf_fixtures.rs f465_r4a-r4d (the lookup poll-first HIT flip, the unconditional eviction poll past a set gate, the gate still holding for repeated lookups, the tamper's stale-evictable-set eviction). Plan 445 (the vLLM KV-offload distill pool, Batch 5 — the B-tier remainders) / Research 478. Batch 465.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R5 — the type-driven multiprocess metric merge law. ───────────
        PerfRule {
            rule_id: "gauge-multiprocess-mostrecent-not-sum".to_string(),
            name: "a cross-process metric merge is TYPE-DRIVEN — counters SUM per label-tuple, snapshot GAUGES take the latest value per label-tuple (a sum of queue depths or in-flight counts fabricates a number no process ever observed) — and the gauge kind is decided at the metric's BIRTH in the self-describing payload, never inferred by name at merge time".to_string(),
            category: "measurement-honesty".to_string(),
            buggy_code: r#"// THE DEFECT: the merger folds every numeric field with `+=`. Counters
// aggregate correctly, but snapshot gauges (queue depth, in-flight
// transfers, the store-latency EMA) are LEVELS — each worker published
// the level it observed, and summing them produces a value no process
// ever observed: 8 workers each holding depth 3 report "depth 24".
#![allow(dead_code)]

use std::collections::BTreeMap;

type Labels = &'static str;

#[derive(Default)]
struct MergedBuggy {
    values: BTreeMap<Labels, f64>,
}

impl MergedBuggy {
    /// THE BLANKET FOLD: one `+=` for everything.
    fn merge(&mut self, snap: &BTreeMap<Labels, f64>) {
        for (k, &v) in snap {
            *self.values.entry(k).or_insert(0.0) += v;
        }
    }

    fn get(&self, k: Labels) -> f64 {
        self.values.get(k).copied().unwrap_or(0.0)
    }
}

/// Eight workers each observed queue depth 3.0.
fn worker_snapshot() -> BTreeMap<Labels, f64> {
    BTreeMap::from([("kv_offload_queue_depth", 3.0)])
}
"#.to_string(),
            fixed_code: r#"// THE LAW: 'Counter values are aggregated by summing per-label-tuple,
// gauge values use the latest snapshot per-label-tuple, and histogram
// values are lists of ...' — the payload carries each metric's kind so
// the merger arms on it: the counter arm sums, the gauge arm OVERWRITES
// with the incoming snapshot (no `+`). The kind is decided at the
// metric's birth, never inferred by name at merge.
#![allow(dead_code)]

use std::collections::BTreeMap;

type Labels = &'static str;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Counter,
    Gauge,
}

#[derive(Default)]
struct MergedFixed {
    values: BTreeMap<Labels, f64>,
    kinds: BTreeMap<Labels, Kind>,
}

impl MergedFixed {
    fn register(&mut self, k: Labels, kind: Kind) {
        // THE BIRTH: the kind is a property of the metric, declared once.
        self.kinds.insert(k, kind);
    }

    fn merge(&mut self, snap: &BTreeMap<Labels, f64>) {
        for (k, &v) in snap {
            let slot = self.values.entry(k).or_insert(0.0);
            match self.kinds.get(k).copied().unwrap_or(Kind::Counter) {
                // counters sum per label-tuple
                Kind::Counter => *slot += v,
                // gauges take the LATEST snapshot: overwrite, never add
                Kind::Gauge => *slot = v,
            }
        }
    }

    fn get(&self, k: Labels) -> f64 {
        self.values.get(k).copied().unwrap_or(0.0)
    }
}

fn worker_snapshot() -> BTreeMap<Labels, f64> {
    BTreeMap::from([("kv_offload_queue_depth", 3.0)])
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (measurement-honesty class — the defect is a published number no process ever observed; the validator has no host for a truthfulness axis; the dial9/Batch-136 annotation class). SOURCE: vllm-project/vllm @ a43016526 (the LIVE tip at the T0 re-clone 2026-12-08 — IDENTICAL to the verdict pin; every quote byte-verified at the pin; Apache-2.0). THE LAW, verbatim at the pin (vllm/distributed/kv_transfer/kv_connector/v1/offloading/metrics.py:207-209, the payload doc): 'Counter values are aggregated by summing per-label-tuple, gauge values / use the latest snapshot per-label-tuple, and histogram values are lists of' — and the two arms (metrics.py:276-283): the counter arm sums (`current_label_values.get(labelvalues, 0) + value`) while 'elif type_str == _MetricType.GAUGE: ... current_label_values[labelvalues] = value' — plain overwrite, no `+`. Each worker publishes a SELF-DESCRIBING snapshot (per-metric _MetricType carried in the payload), the merge direction pinned in-comment (metrics.py:250-251: 'The scheduler payload merges into the worker payload'), and INFO rows ride per-process (metrics.py:213: 'the scheduler sends once per process'). The gauge class is real upstream: the per-tier BACKPRESSURE_STORE_LATENCY_EMA gauge (tiering/metrics.py:208) and the active-job/primary-usage gauges (test_metrics.py:272) are levels, not accumulations. THE ATOM: a multiprocess aggregate must answer 'what does the system look like NOW' (gauges: any worker's latest level) or 'how much happened' (counters: the sum of everyone's increments) — the two questions have opposite merge operators, and a blanket fold answers the second question about a first-question metric: eight workers each holding queue depth 3 publish 'depth 24', a number no process ever observed; the fix is the KIND at the metric's birth (a self-describing payload), because name-based inference at merge cannot distinguish a depth gauge from a bytes counter and silently mis-arms one of the two operators. RUST SHAPE: a MetricKind enum (Counter/Gauge/Histogram) carried with every series and registered at the metric's birth; the merge matches on kind (counter +=, gauge = incoming, histogram extend); no blanket fold over map values. REGIME: multiprocess/multi-writer metric aggregation (serving fleets, shard dashboards, per-worker stats frames). ANTI-REGIMES: genuine monotone accumulators still sum (counters, histograms — the rule never touches them); a metric that is a per-worker-dimension shard (bytes per tier label) legitimately sums by its label design; rates-over-an-interval may need the sum-then-divide-by-window shape — decide at birth, never at merge; single-process metrics have no merge at all. DEDUP (live greps at HEAD 2026-12-08, 3+ vocabularies, rust_perf + kernel_opt + sec): 'gauge.*sum|sum.*gauge|most recent.*not' ZERO owners; entries_100 sampled-gauge-extremum-between-sparse-exports owns the SAMPLING-WINDOW axis (last/min/max per export window, the empty-window fallback — cited; THIS owns the MERGE-OPERATOR axis across processes); entries_125's notes defer to entries_100 on the export axis (same deference recorded); entries_80 latency-histogram-split-on-structural-populations owns the POPULATION axis (histograms split by structure — cited); entries_84 token-count-from-authoritative-counter-not-stream-chunks owns the UNIT-AUTHORITY axis (the counter is the authoritative source — cited; THIS owns the merge operator over typed snapshots). T0b PINNING TESTS (read before authoring): tests/v1/kv_offload/tiering/test_metrics.py — test_tiering_metrics_tracker_reports_active_job_and_primary_usage_gauges (:272, the gauge-shaped tracker metrics) + test_tiering_metrics_tracker_records_finished_job_metrics (:159); HONEST DISCLOSURE: the aggregate() arms' own in-tree test was NOT located this window (the merge lives connector-side; the tracker-side gauge tests are the read witnesses) — the law's quotes are the docstring + the two arms themselves, byte-verified at the pin. UPSTREAM: present at the pin — decision content only, never a PR. Fixture: b465_perf_fixtures.rs f465_r5a-r5d (the typed merge pin, the 8-worker gauge fabrication observable, the birth-typing vs name-inference arm, the tamper's blanket-sum misreport). Plan 445 (the vLLM KV-offload distill pool, Batch 5 — the B-tier remainders) / Research 478. Batch 465.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R6 — the size-normalized pressure watermark law. ──────────────
        PerfRule {
            rule_id: "size-normalized-latency-watermarks".to_string(),
            name: "a pressure watermark on transfer latency is measured in the WORK UNIT — seconds per MiB folded into the EMA before any threshold comparison, with the watermark constants in the identical unit and measured provenance for their presets — never raw seconds, where a 1 GiB store and a 1 MiB store score as different systems for the same throughput".to_string(),
            category: "measurement-honesty".to_string(),
            buggy_code: r#"// THE DEFECT: the pressure detector feeds the EMA the raw elapsed
// seconds and compares a raw-seconds watermark. A 1 GiB store to fast
// local media (0.2 s) trips "high latency" while a 1 MiB store to a
// congested network (0.05 s) reads healthy — the metric measures HOW
// BIG the work was, not HOW FAST the medium is, so the drop policy
// sheds stores for the wrong reason.
#![allow(dead_code)]

const MIB: f64 = 1024.0 * 1024.0;
const HIGH_WATER_S: f64 = 0.1; // raw seconds — the unit mismatch

struct DetectorBuggy {
    ema: f64,
}

impl DetectorBuggy {
    fn on_store_completed(&mut self, elapsed_s: f64, _num_bytes: usize) {
        // THE DEFECT: raw seconds — size is the signal, not speed.
        self.ema = 0.85 * self.ema + 0.15 * elapsed_s;
    }

    fn under_pressure(&self) -> bool {
        self.ema > HIGH_WATER_S
    }
}
"#.to_string(),
            fixed_code: r"// THE LAW: 'The EMA tracks seconds per megabyte (s/MiB) so that the
// metric is comparable regardless of how many blocks are in a job or
// how large each block is. Water marks are in the same unit.' The
// sample is normalized BEFORE the fold; the watermarks are preset per
// medium with measured provenance; failure-induced pressure injects a
// saturation multiple so the drop policy sheds until idle decay lets
// a probe through.
#![allow(dead_code)]

const MIB: f64 = 1024.0 * 1024.0;
// 'Default water marks are derived from fio benchmarks on the WDC H100
// cluster. Two presets are provided:' — LOCAL (fast NVMe) and NETWORK
// (CephFS/obj), selected by tier + locality.
const LOCAL_HIGH_WATER_S_PER_MIB: f64 = 0.010;
const NETWORK_HIGH_WATER_S_PER_MIB: f64 = 0.050;

struct DetectorFixed {
    high_water_s_per_mib: f64,
    ema_s_per_mib: f64,
}

impl DetectorFixed {
    fn on_store_completed(&mut self, elapsed_s: f64, num_bytes: usize) {
        // THE NORMALIZATION: the sample enters the EMA in s/MiB.
        let s_per_mib = elapsed_s / (num_bytes as f64 / MIB);
        self.ema_s_per_mib = 0.85 * self.ema_s_per_mib + 0.15 * s_per_mib;
    }

    fn under_pressure(&self) -> bool {
        self.ema_s_per_mib > self.high_water_s_per_mib
    }
}

fn detector_for(local: bool) -> DetectorFixed {
    DetectorFixed {
        high_water_s_per_mib: if local {
            LOCAL_HIGH_WATER_S_PER_MIB
        } else {
            NETWORK_HIGH_WATER_S_PER_MIB
        },
        ema_s_per_mib: 0.0,
    }
}
".to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (measurement-honesty class — the defect is a pressure signal that measures work SIZE instead of medium SPEED, shedding stores for the wrong reason; the dial9/Batch-136 annotation class). SOURCE: vllm-project/vllm @ a43016526 (the LIVE tip at the T0 re-clone 2026-12-08 — IDENTICAL to the verdict pin; every quote byte-verified at the pin; Apache-2.0). THE LAW, verbatim at the pin (vllm/v1/kv_offload/tiering/backpressure.py:190-194, EMABackpressureDetector doc): 'EMA of store latency normalized by transfer size. / The EMA tracks seconds per megabyte (s/MiB) so that the metric is / comparable regardless of how many blocks are in a job or how large / each block is. Water marks are in the same unit.' The math (:341-343): `s_per_mib = elapsed_s / (num_bytes / self._MIB)` folded at α=0.15 with a 10-sample warmup mean seed. The presets are MEASURED, not guessed (:196-197): 'Default water marks are derived from fio benchmarks on the WDC H100 / cluster. Two presets are provided:' — LOCAL ≈ NVMe 5 GB/s (high 0.010 / low 0.002, constants at :249-251) and NETWORK (CephFS/obj, or locality REMOTE on any tier) ≈ 1.5 GB/s (high 0.050 / low 0.010, :252-253), selected by `default_config(tier_type, locality)`. Failure-induced pressure raises the EMA to high × 4.0 so the drop policy sheds stores until idle decay lets a probe through (the entries_130 R1 injection axis). THE ATOM: a threshold is only a decision signal if its sample is expressed per unit of work — raw seconds confound the medium's speed with the job's size (a big store to a FAST medium trips while a small store to a SLOW medium passes, and the drop policy sheds exactly backwards); the unit discipline extends to the constants (a raw-seconds constant silently compared against an s/MiB EMA never trips, the tamper arm) and to the presets' provenance (measured per medium, selected by tier + locality — never one global constant). RUST SHAPE: normalize BEFORE the fold (`elapsed_s / (bytes / MIB)`); carry the unit in the constant names (_s_per_mib); select the preset by medium class; keep the hysteresis band two-sided (high trips, low clears). REGIME: backpressure/ shedding policies over variable-size transfer work (KV stores, uploads, compaction flushes, replication batches). ANTI-REGIMES: fixed-size work items (a tick, a fixed 4 KiB page — dividing by a constant re-scales both sides, no information gained); a latency HISTOGRAM for reporting (percentiles in raw seconds are the reader's question — normalization applies to the pressure-DECISION signal, not every measurement); deadlines that are wall-clock contracts by design (a hard per-request budget is not a pressure signal). DEDUP (live greps at HEAD 2026-12-08, 3+ vocabularies, rust_perf + kernel_opt + sec): 'watermark|s_per_mib|per MiB' — the watermark hits are entries_06's freelist watermark (O(1) slot moves — a different sense entirely) and flush-batching prose; ZERO owner of the unit-normalized pressure watermark. Compose cites: entries_130 R1 failure-pressure-ema-injection-probe-store-recovery (the SAME detector — the failure-INJECTION axis; THIS owns the UNIT axis) + entries_130 R3 idle-decay-half-life-lazy-on-read (the DECAY axis of the same detector) + entries_99 calibration-band-two-sided-straddles-one-zero-cv-frozen-clock (the two-sided band shape) + entries_21's thermal hysteresis band (the box-state ceiling sibling, cited in its own rider). T0b PINNING TESTS (read before authoring): tests/v1/kv_offload/tiering/test_backpressure.py — test_fs_gets_local_watermarks (:146) + test_obj_gets_network_watermarks (:151) + test_p2p_gets_local_watermarks (:156) + test_fs_with_remote_locality_gets_network_watermarks (:161, the locality override) + TestIdleDecay (test_ema_decays_while_under_pressure :196 — '~2.05 half-lives -> EMA * 0.24, well below low water' + test_ema_stays_pressured_if_not_enough_decay :208 + test_no_decay_before_warmup + test_no_decay_applied_during_new_sample 'on_store_completed applies the new sample directly without idle decay'). UPSTREAM: present at the pin — decision content only, never a PR. Fixture: b465_perf_fixtures.rs f465_r6a-r6d (the size-normalized scoring parity, the per-medium preset selection, the hysteresis + injection band, the tamper's unit-mismatched constant that never trips). Plan 445 (the vLLM KV-offload distill pool, Batch 5 — the B-tier remainders) / Research 478. Batch 465.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R7 — the admission-tracker cap self-protection law. ───────────
        PerfRule {
            rule_id: "admission-tracker-cap-evicts-unprotected-first-else-skips".to_string(),
            name: "a bounded admission tracker at cap evicts only the OLDEST UNPROTECTED entry — protected meaning the current offer's own already-tracked keys, classified once per batch and decremented as it pops — and when nothing is unprotected it SKIPS tracking the new key (the store proceeds; only tracker membership is refused), never evicting the very candidates its own admission decision depends on".to_string(),
            category: "caching".to_string(),
            buggy_code: r"// THE DEFECT: the tracker's cap eviction is blind to the current
// offer. At cap, admitting a new key pops the OLDEST entry — which can
// be one of the very keys this offer is deciding on: the counter that
// was about to cross the threshold is gone, the key's count restarts
// from 1, and a hot key hovering at the admission bar never crosses it
// because every re-offer evicts its own state first.
#![allow(dead_code)]

use std::collections::BTreeMap;

struct TrackerBuggy {
    counts: BTreeMap<u64, u64>, // insertion-ordered stand-in
    cap: usize,
}

impl TrackerBuggy {
    /// THE BLIND CAP: pops the oldest entry regardless of who it is.
    fn record(&mut self, keys: &[u64]) {
        for &key in keys {
            if !self.counts.contains_key(&key) && self.counts.len() >= self.cap {
                if let Some(oldest) = self
                    .counts
                    .keys()
                    .next()
                    .copied()
                {
                    self.counts.remove(&oldest); // may be THIS offer's key
                }
            }
            *self.counts.entry(key).or_insert(0) += 1;
        }
    }

    fn count(&self, key: u64) -> u64 {
        self.counts.get(&key).copied().unwrap_or(0)
    }
}
".to_string(),
            fixed_code: r#"// THE LAW: 'Record an offer without evicting its tracked candidates.'
// The current batch's keys are classified protected once (they sit at
// the LRU tail after the touch), num_unprotected is computed once and
// decremented as it pops, and at cap with nothing unprotected the new
// key is simply not tracked — the admission skips, it never evicts its
// own decision's candidates. (Here "protected" is OFFER-SCOPED: the
// current offer's own already-tracked keys, not a general pin.)
#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};

struct TrackerFixed {
    counts: BTreeMap<u64, u64>, // LRU-ordered stand-in (touch moves to tail)
    cap: usize,
    skipped: u64,
}

impl TrackerFixed {
    fn record(&mut self, keys: &[u64]) {
        // touch + classify: every already-tracked key of this offer moves
        // to the tail; the set is the offer's protection scope.
        let mut protected: BTreeSet<u64> = BTreeSet::new();
        for &key in keys {
            if self.counts.contains_key(&key) {
                protected.insert(key);
                self.touch(key);
            }
        }
        let mut num_unprotected = self.counts.len() - protected.len();
        for &key in keys {
            if self.counts.contains_key(&key) {
                continue;
            }
            if self.counts.len() >= self.cap {
                if num_unprotected == 0 {
                    // THE SKIP: nothing unprotected — do not track the new
                    // key; the store proceeds untracked, the skip is counted.
                    self.skipped += 1;
                    continue;
                }
                if let Some(oldest) = self.counts.keys().next().copied() {
                    self.counts.remove(&oldest); // guaranteed unprotected
                    num_unprotected -= 1;
                }
            }
            self.counts.insert(key, 1);
        }
    }

    fn touch(&mut self, key: u64) {
        if let Some(c) = self.counts.remove(&key) {
            self.counts.insert(key, c); // BTreeMap order reset = the LRU touch
        }
    }

    fn count(&self, key: u64) -> u64 {
        self.counts.get(&key).copied().unwrap_or(0)
    }
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (admission-policy class — the defect is a hot key hovering at the admission bar that never crosses it because every re-offer evicts its own state first; the dial9/Batch-136 annotation class). SOURCE: vllm-project/vllm @ a43016526 (the LIVE tip at the T0 re-clone 2026-12-08 — IDENTICAL to the verdict pin; every quote byte-verified at the pin; Apache-2.0). THE LAW, verbatim at the pin (vllm/v1/kv_offload/cpu/manager.py:152-178, _record_accesses): 'Record an offer without evicting its tracked candidates. / Keys in `counted` were counted by an earlier offer of the same request: / they stay tracked but don't count again.' — the body (:169-178): `num_unprotected = len(self.counts) - len(protected)` then per new key: `if len(self.counts) >= self.max_tracker_size: if num_unprotected == 0: continue; self.counts.popitem(last=False); num_unprotected -= 1` then `self.counts[key] = 1`. The tracker is the store_threshold admission filter's `counts` (an LRU-OrderedDict capped at max_tracker_size 64_000, built only at store_threshold >= 2 — threshold 1 pays nothing; the construction comment: 'It is ordered so can evict the LRU entry in O(1)'). T0 GLOSS CORRECTION (carried from verification): the candidate name's '(unleased/unpinned)' reading is WRONG — 'protected' here means the CURRENT OFFER's own already-tracked keys (the admission decision's own candidates), NOT a general pin/lease; the rule is landed under the verified gloss. The cap's guarantee is structural: every protected key sits at the dict tail after the move_to_end touch, so popitem(last=False) can only hit an unprotected entry while num_unprotected > 0 — and the O(1) shape is load-bearing (the counter computed once per batch, decremented as it pops, never a scan). THE ATOM: an admission tracker's cap eviction must not consume the very state the in-flight admission decision reads — the offer's own keys are classified before any pop, the pop is guaranteed-unprotected by the touch-to-tail invariant, and the nothing-unprotected arm SKIPS (counted, the store proceeds untracked) rather than self-evicting; the same discipline keeps the eviction bounded per batch (num_unprotected decrements). RUST SHAPE: classify the batch once into a protected set; running num_unprotected; pop from the front only while > 0; the skip arm counts and declines tracking only. REGIME: bounded frequency/admission trackers keyed by content (store-threshold filters, intent trackers, seen-sets with caps). ANTI-REGIMES: a true LRU CACHE where evicting the hot entry IS the policy (protection would defeat the cache); unbounded trackers (no cap, no conflict); contexts where protection cannot be classified cheaply (an O(n) protection scan at cap costs more than the skip); a tracker that doubles as the eviction pool (here the tracker is a frequency counter, separate from the chunk cache). DEDUP (live greps at HEAD 2026-12-08, 3+ vocabularies, rust_perf + kernel_opt + sec): 'admission tracker|unprotected|max_tracker' — the unprotected hit is kernel_opt gpu_10 decayed-frequency-eviction-recency-tiebreak-route-protection (the hot-cache EVICTION policy's route-protection exclusion — the victim-SELECTION cousin over a different structure; compose cite never merge); entries_117 idempotency-pin-released-on-route-failure carries the FIFO-capped pin map ('while len(self.sticky) > 100000: popitem(last=False)' — the cap axis WITHOUT the protection classification; compose cite); entries_70 slow-consumer-latest-value-single-slot owns the bounded-slot SKIP axis (cited); entries_129 eviction-excludes-keys-of-the-same-offer is the eviction-side twin (the offer's keys never its eviction VICTIMS — cited, same source family, opposite side of the admission/eviction seam). T0b PINNING TESTS (read before authoring): tests/v1/kv_offload/cpu/test_manager.py — test_store_threshold_counts_a_key_once_per_request (:1741, the counting unit the tracker serves — full body read: warm-up offers, the preempted request's re-offers never re-count, counts[cold] == 1, the skip counted in stats, another request's offer counts), test_store_threshold_does_not_count_retries_of_a_failed_offer (:1699), test_store_threshold_counts_again_for_a_reused_request_id (:1781), test_store_threshold_does_not_hide_ready_reuse (:1644); HONEST DISCLOSURE: the cap arms' own in-tree test was not located this window — the law's quotes are the docstring + the loop itself, byte-verified at the pin, and the counting-side tests are the read witnesses. UPSTREAM: present at the pin — decision content only, never a PR. Fixture: b465_perf_fixtures.rs f465_r7a-r7d (the protected-eviction pin, the all-protected skip counted, the bounded pop count, the tamper's self-evicted hot key that never crosses the bar). Plan 445 (the vLLM KV-offload distill pool, Batch 5 — the B-tier remainders) / Research 478. Batch 465. RIDER (Batch 474 T2 / Plan 452 / Research 486 face 14 — the EVICT-BEFORE-INSERT peak-residency timing axis, PcificLtd/perence @ 72e5739f161b5900a9305ee667d2bcfee42be761, MIT, crates/qwen4-server/src/gpu_engine.rs, quotes verified at the pin): `lru_evict_before_insert` (:1897-1911) evicts the LRU key BEFORE capturing/uploading the new graph — doc verbatim: '/// Evicts the least-recently-used key from `lru` BEFORE capturing/uploading a new graph when / /// `key` is absent and the cache is already at `cap`, so memory-constrained cards never / /// transiently hold `cap + 1` instantiated graphs.' (the fn guards `cap == 0 || lru.contains(&key) || lru.len() < cap -> None`, else `pop_front`). THE FACE: THIS rule owns WHICH candidates an at-cap admission may evict (unprotected first, else skip); perence owns WHEN the eviction runs relative to the INSERT (before the new artifact is instantiated, never after — the peak-residency axis: evict-after means the new graph exists while the victim still does, cap+1 live at once, and on a memory-constrained card that transient IS the OOM). Compose: the victim-CLASS scan runs first (this rule), the evict-before-instantiate ordering wraps the insert (the face). Count-neutral. Plan 452 T2.3 / Research 486 face 14. Batch 474 T2 rider.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R8 — the two-class eviction scan law. ─────────────────────────
        PerfRule {
            rule_id: "two-class-eviction-unleased-before-leased".to_string(),
            name: "an evictable pool with retention leases scans in TWO CLASSES — the unretained index to exhaustion before the retained index, each class in its own recency order — and a read-leased chunk (ref_cnt > 0) is NEVER a candidate at all: the caller refuses typed when the class counts cannot cover the request, never dipping into pinned chunks".to_string(),
            category: "caching".to_string(),
            buggy_code: r"// THE DEFECT: one flat LRU over all chunks, retention ignored. The
// scan hits a read-leased chunk (an active reader holds it) and evicts
// it anyway; and when the request could be met from unretained chunks,
// retained ones die first because they happen to be older in the flat
// order — the lease class the policy promises to protect is consulted
// as if it were ordinary recency.
#![allow(dead_code)]

use std::collections::VecDeque;

struct CacheBuggy {
    order: VecDeque<u64>, // one flat recency order
    leased: std::collections::BTreeSet<u64>, // read-leased chunks
    pinned: std::collections::BTreeSet<u64>, // ref_cnt > 0
}

impl CacheBuggy {
    /// THE FLAT SCAN: one order, no classes, leases ignored.
    fn evict(&mut self, n: usize) -> Vec<u64> {
        let mut evicted = Vec::new();
        while evicted.len() < n {
            let Some(&victim) = self.order.front() else {
                break;
            };
            self.order.pop_front();
            // THE DEFECT: leased and even pinned chunks evicted like any
            // other — an active reader's chunk disappears.
            self.leased.remove(&victim);
            self.pinned.remove(&victim);
            evicted.push(victim);
        }
        evicted
    }
}
".to_string(),
            fixed_code: r"// THE LAW: 'Eviction takes unretained chunks before retained chunks,
// in increasing (rank, key) order within each class. Recency can be
// updated while pinned; ...' — two indexes, class 0 drained to
// exhaustion before class 1 ('Built-in policies prefer eligible
// non-retained chunks, falling back to eligible retained chunks if
// needed'); ARC runs the same two-pass loop explicitly ('Revisit the
// retained chunks skipped on the first pass'). Under both, a
// read-leased chunk (ref_cnt > 0) is outside the eviction universe
// entirely (assert ref_cnt == 0 in the selection), and the caller
// refuses typed when the counts cannot cover the request — never
// dips into pinned chunks.
#![allow(dead_code)]

use std::collections::{BTreeSet, VecDeque};

struct CacheFixed {
    class0: VecDeque<u64>, // unretained, own recency order
    class1: VecDeque<u64>, // retained-but-evictable, own recency order
    pinned: BTreeSet<u64>, // ref_cnt > 0: never candidates
}

impl CacheFixed {
    fn evict(&mut self, n: usize) -> Option<Vec<u64>> {
        // the typed refusal: only unpinned chunks are in the universe.
        let available = self.class0.len() + self.class1.len();
        if n > available {
            return None; // 'Eviction will fail.' — the caller refuses
        }
        let mut evicted = Vec::with_capacity(n);
        // class 0 to exhaustion first, then class 1 (the fallback).
        for class in [&mut self.class0, &mut self.class1] {
            while evicted.len() < n {
                let Some(&victim) = class.front() else {
                    break;
                };
                class.pop_front();
                debug_assert!(!self.pinned.contains(&victim));
                evicted.push(victim);
            }
            if evicted.len() >= n {
                break;
            }
        }
        Some(evicted)
    }
}
".to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (policy/classification class — the defect is an active reader's chunk evicted and a request met from the wrong class first; the dial9/Batch-136 annotation class). SOURCE: vllm-project/vllm @ a43016526 (the LIVE tip at the T0 re-clone 2026-12-08 — IDENTICAL to the verdict pin; every quote byte-verified at the pin; Apache-2.0). THE LAW, verbatim at the pin (vllm/v1/kv_offload/cpu/policies/lru.py:140-141, the class docstring): 'Eviction takes unretained chunks before retained chunks, in increasing / (rank, key) order within each class. Recency can be updated while pinned; ...' — the structure is literal (lru.py:162): `self._indexes = (_EvictionIndex(), _EvictionIndex())  # unretained, retained` and the scan (:200-201 _iter_evictable) chains class 0 then class 1; the contract (cpu/policies/base.py:138-139): 'Built-in policies prefer eligible non-retained chunks, falling back / to eligible retained chunks if needed'; ARC's explicit two-pass (:280-282): `for retained in (False, True):` + '# Revisit the retained chunks skipped on the first pass.' Retention leases are the hint layer (cpu/retention.py:26: 'Applies `cpu.retain` / `cpu.release` KV hints as best-effort leases'; chunk.retained is lease_cnt > 0, leases sweep-expire), and the HARD layer beneath both classes is the ref_cnt universe exclusion: the selection loop asserts `self.chunks[key].ref_cnt == 0`, and the manager refuses the whole store typed (`return None`, manager.py:447 '# Eviction will fail.') when `num_chunks_to_evict > self._num_evictable_cache_chunks`. THE ATOM: retention leases are a SOFT class (evict-last-but-evictable — the scan drains class 0 to exhaustion before touching class 1, each class in its own recency order), while a read lease (ref_cnt > 0) is a HARD exclusion (never a candidate in either class, and a request the classes cannot cover is REFUSED typed, never satisfied by dipping into pinned chunks) — collapsing the soft two-class order into one flat LRU, or treating the hard exclusion as a third pass, both break a live reader. RUST SHAPE: two indexes keyed by class, scanned class-0-to-exhaustion then class-1; the selection asserts ref_cnt == 0; insufficient class counts return a typed None/refusal. REGIME: caches with lease/retention layers over an evictable pool (KV prefix caches, page caches with pin counts, object caches with soft TTL holds). ANTI-REGIMES: a single structure keyed by (class, rank) that already encodes the priority (two parallel indexes are overhead at small cache sizes); caches without a retention layer (plain LRU — no classes to scan); hard-pinned chunks as a THIRD scan pass (they are a refusal case, not a class). DEDUP (live greps at HEAD 2026-12-08, 3+ vocabularies, rust_perf + kernel_opt + sec): 'two-class|unleased|unretained' ZERO owners outside this family; entries_129 evict-running-request-tail-first-protect-prefix is the SAME source file's ordering axis (the per-request tail-first rank within the candidate stream — its docstring quote INCLUDES the two-class sentence, but its rule owns request-age/reversed-slot ORDER; THIS owns the CLASS-SCAN structure + the ref_cnt hard exclusion; adjacent mechanisms in one family, compose cite never merge) + entries_129 eviction-excludes-keys-of-the-same-offer (the offer-exclusion axis) + entries_35 slru (the probation/protected DEMOTION axis over cache-level tiers — cited; THIS is the retention-lease class scan) + kernel_opt gpu_10 decayed-frequency-eviction-recency-tiebreak-route-protection (the route-protection victim exclusion — cited). T0b PINNING TESTS (read before authoring): tests/v1/kv_offload/cpu/test_retention.py — test_retained_evicted_last_and_still_evictable (:234, 'Whole cache retained: stores still succeed by evicting a retained chunk' — the class-1 fallback pinned for both lru and arc) + test_release_applies_in_on_new_request (:272) + test_lease_expires_before_eviction_without_schedule_end (:314); tests/v1/kv_offload/cpu/policies/test_lru.py — test_lru_eviction_matches_heap_reference (:261, the class-ordered scan vs the reference heap) + test_lru_failed_eviction_keeps_the_index_unchanged (:417, the failed-eviction index integrity) + test_lru_negative_eviction_count_keeps_entries (:457). UPSTREAM: present at the pin — decision content only, never a PR. Fixture: b465_perf_fixtures.rs f465_r8a-r8d (the class-order pin, the retained fallback, the pinned refusal, the tamper's evicted live-reader chunk). Plan 445 (the vLLM KV-offload distill pool, Batch 5 — the B-tier remainders) / Research 478. Batch 465. RIDER (Batch 504 external instance, tensorfold @ bd80c7c0adb25d503508121a76aa28585beed62a 'cache: select backed victims through normal and decayed policy order', Apache-2.0, quotes byte-verified at the pin 2026-12-13): the eligibility-predicate form of the class scan as the law's second instance — a caller-side admission filter (the cache-elastic shed lane's `backed()` predicate wrapped as `Eligibility { ctx, allows }`) threads BOTH policy orders: `victimEligible(s, skip, prompt, born, own_only, .{ .ctx = r, .allows = eligible })` runs the native ladder's scan WITH the filter inline (`if (eligibility) |filter| if (!filter.allows(filter.ctx, e)) continue;` inside mainIn) and the decayed twin (`prompt_cache_decay.zig` `victimEligible`, the same filter line) — the predicate walks THROUGH ineligible entries in policy order, so an unbacked best cannot hide a backed candidate behind it; the in-source test name is the law verbatim: 'cache pool: unbacked first victim cannot hide backed capacity under either policy' — over `Policy{.main, .decayed_resume}` × `backed_second{false, true}` (both policy orders, both orderings of the backed entry). Where the owner rule's classes are unretained-vs-leased, THIS face's classes are eligible-vs-ineligible under the caller's predicate — the same through-scan discipline (a class-filtered victim selection must keep the policy order within the admissible subset, never pre-filter into a different order). Count-neutral face, Batch 504 / Plan 482 (the 12-13 staged-leads slice). FACE (Batch 604 / Plan 597 / Research 602 — the PRIORITY-CLASS instance, count-neutral — future-agi/trajectdb @ `9b7ff1a96ddf279cfa58acbcebea02cca4e0d761` Apache-2.0, clone `.raw/trajectdb` checked out at the pin THIS batch, quotes byte-verified): the same eviction-CLASS law with the class axis swapped — lease-class vs PRIORITY-class. trajectdb's edge upload queue (src/edge_flight_recorder.rs module doc verbatim): 'Ordered by `(priority ASC, triggered_at_ms DESC, clip_id ASC)` with byte-budgeted draining (`drain_upload_batch`), idempotent `ack_uploaded(clip_id)`, duplicate rejection, and strict low-priority-first eviction so P0 safety clips are never displaced by noisy P3 telemetry.' The queue drains byte-budgeted, acks idempotently, rejects duplicates, and evicts STRICTLY from the LOW-priority end — a burst of P3 telemetry can never displace a retained P0 safety clip, exactly this rule's never-displace-the-protected-class invariant with PRIORITY (safety tier) where THIS rule uses LEASE (in-flight custody); entries_106 `admission-completion-headroom-checked-not-reserved` composes as the admission-side twin (the queue's drain budget checks what will verifiably land, never reserves it). Compose, never merge — different class axes over the same bounded-queue family. Batch 604 / Plan 597 / Research 602.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
