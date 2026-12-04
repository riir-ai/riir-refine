//! Entries slice — Batch 453 (2026-12-04): the workerd / Durable Objects
//! transcription (Plan 438, Research 471; cloudflare/workerd @
//! `2358d16361402f5f378d05940fdda4a46e5e8df7`, Apache-2.0; tip == pin at the
//! T0 re-clone 2026-12-04 — `rev-list --count pin..origin/main` = 0, NO
//! two-pin diff owed; the doc quotes re-fetched at mine time the same day —
//! the rules page URL moved `best-practices/rules/` →
//! `best-practices/rules-of-durable-objects/` and R1's anchor quote is
//! still verbatim there). The corpus's FIRST Cloudflare-Workers/actors
//! family: workerd is the runtime IMPLEMENTING the DO semantics the docs
//! describe — the docs are the decision-content primary (versioned by
//! compatibility date), the pinned source confirms the mechanisms
//! (`actor-sqlite.h` L52-58: implicit transactions coalesce await-free
//! writes into one atomic write; `io-gate.h` InputGate/OutputGate; the
//! hibernation refactor in-flight behind autogate EW-10817).
//! RESUME PROVENANCE: authored by amo-idle-438-t0 (the T2 staging, its
//! lease folded claimed-but-stopped), landed by zed-3054d07a@amo — the
//! slice renumbered 121→122 vs the landed Batch-452 Rivet slice that took
//! `entries_121` upstream while this WIP sat unpushed on the amo checkout.
//!
//! - R1 `await-boundary-breaks-write-coalescing-window`
//!   (io — the suspension point is the implicit atomicity delimiter:
//!   storage writes batched into ONE atomic implicit transaction until an
//!   `await` inside the span commits a partial batch; suggestion-only
//!   NotBenchable-by-domain, atomicity class)
//! - R2 `idle-detector-renewed-by-outbound-traffic-never-expires`
//!   (concurrency — an idle/eviction clock renewed by SERVICING OUTBOUND
//!   traffic never expires a dead client population; renewal keys on
//!   inbound/client-originated activity; suggestion-only `NotBenchable`,
//!   liveness/cost class)
//!
//! R3 (`hibernation-wake-runs-constructor-keep-wake-minimal`) decided FACE
//! at authoring: the constructor-rebuild law is real (the docs' own "Minimize
//! work in the constructor when using hibernation") but its Rust shape is
//! design discipline the corpus's hot-swap lanes already own — `entries_86`
//! `inline-actor-futures-pool-not-spawn-per-actor` owns the pool/respawn
//! shape (memory released at idle), the instinct A2 epoch-swap law owns
//! monotonic whole-artifact wake, freeze/thaw owns rebuild-from-durable;
//! a fourth restatement adds no fix-space. Recorded here + in the research
//! note's T2 row, count-neutral, never re-landed without a new source.
//!
//! F1 (the hosted-actor wedge face) folded count-neutral onto
//! `deadline-enforcer-runs-out-of-process` (`entries_117`) in the same
//! commit.
//!
//! ALL suggestion-only `NotBenchable` `bench_spec: None` (the win metrics
//! are atomicity + liveness/cost, never latency).

use crate::domains::rust_perf::PerfRule;

#[allow(clippy::too_many_lines)] // the two rules' full context_notes — the corpus convention (entries_117/118/121 the same shape)
pub(super) fn entries() -> Vec<PerfRule> {
    vec![
        // ── R1: await-boundary-breaks-write-coalescing-window ────────────
        PerfRule {
            rule_id: "await-boundary-breaks-write-coalescing-window".to_string(),
            name: "a write path whose store coalesces await-free writes into ONE implicit atomic transaction treats every `await` INSIDE the write span as the commit delimiter: a mid-batch await hands the scheduler a window in which the store commits (or can commit) the prefix — the debit lands, the credit is lost on a later failure; the fix hoists the await OUT of the span (compute all reads first, then issue the whole batch await-free) or wraps the batch in an explicit transaction when the store offers one".to_string(),
            category: "io".to_string(),
            buggy_code: r#"//! ANTI-PATTERN: the await between the writes forks the implicit
//! transaction — the prefix commits alone.
//!
//! ORIGINAL machinery (never source paste); the law it demonstrates is
//! cited to the Cloudflare DO docs + workerd in the rule's context_notes.

pub struct Ledger {
    committed: Vec<u64>,
    pending: Vec<u64>,
}

impl Ledger {
    /// THE DEFECT: the `flush_between` await sits INSIDE the write span.
    /// The store (any implicit-transaction coalescer) commits the debit
    /// at the await boundary; a failure in the credit arm leaves the
    /// ledger half-written.
    pub async fn transfer(&mut self, debit: u64, credit: u64) -> Result<(), String> {
        self.pending.push(debit);
        // THE SUSPENSION POINT: the implicit atomicity delimiter. The
        // await-free prefix (the debit) becomes one committed transaction;
        // everything after the await is a SECOND transaction.
        if self.flush_between().await.is_err() {
            // the debit already committed — this arm cannot undo it
            return Err("io error mid-transfer".into());
        }
        self.pending.push(credit);
        self.commit_pending();
        Ok(())
    }

    async fn flush_between(&self) -> Result<(), String> {
        // stand-in for any non-storage await inside the span (a read
        // refresh, a remote lookup, a lock acquisition)
        if self.pending.len() > 1 << 20 {
            return Err("span too large".into());
        }
        Ok(())
    }

    fn commit_pending(&mut self) {
        self.committed.append(&mut self.pending);
    }
}
"#
            .to_string(),
            fixed_code: r#"//! THE LAW: reads and non-store awaits happen BEFORE the span; the
//! write batch is issued await-free so the store coalesces it into ONE
//! implicit atomic transaction (or an explicit transaction when the
//! store offers one).
//!
//! ORIGINAL machinery; the law is cited to the Cloudflare DO docs +
//! workerd in the rule's context_notes.

pub struct Ledger {
    committed: Vec<u64>,
    pending: Vec<u64>,
}

impl Ledger {
    /// THE FIX: every await runs before the writes; the two writes land
    /// in ONE await-free span and commit (or roll back) together.
    pub async fn transfer(&mut self, debit: u64, credit: u64) -> Result<(), String> {
        // all awaits OUTSIDE the span: the read refresh can fail before
        // anything is written
        self.preflight().await?;
        // THE AWAIT-FREE SPAN: one implicit atomic transaction
        self.pending.push(debit);
        self.pending.push(credit);
        self.commit_pending();
        Ok(())
    }

    async fn preflight(&self) -> Result<(), String> {
        if self.committed.len() > 1 << 20 {
            return Err("ledger full".into());
        }
        Ok(())
    }

    fn commit_pending(&mut self) {
        self.committed.append(&mut self.pending);
    }
}

#[test]
fn the_await_free_span_commits_whole_or_neither() {
    let mut ok = Ledger { committed: vec![], pending: vec![] };
    ok.transfer(10, 20).now_or_never().unwrap().unwrap();
    assert_eq!(ok.committed, vec![10, 20], "both writes in one commit");

    // the fixed preflight failure path commits NOTHING
    let mut full = Ledger { committed: vec![0; 1 << 20], pending: vec![] };
    assert!(full.transfer(10, 20).now_or_never().unwrap().is_err());
    assert!(full.pending.is_empty(), "no prefix committed on failure");
}
"#
            .to_string(),
            context_notes: Some(
                "SUGGESTION-ONLY NotBenchable-by-domain (atomicity class — the win is a partial-write defect that never exists, never a latency; the dial9/Batch-136 annotation class, never the pattern-weak one). THE DOCS LAW, verbatim at the re-fetch 2026-12-04 (developers.cloudflare.com/durable-objects/best-practices/rules-of-durable-objects/ — the URL MOVED from best-practices/rules/, 404 at mine time; quote still verbatim): 'Multiple storage writes without intervening `await` calls are automatically batched into a single atomic implicit transaction'; the page's own bad example: '🔴 Bad: await on KV operations breaks coalescing ... If the next write fails, the debit already committed!'. THE SOURCE MECHANISM, verbatim at the pin (cloudflare/workerd @ 2358d16361402f5f378d05940fdda4a46e5e8df7, Apache-2.0; tip == pin at T0, rev-list 0): src/workerd/io/actor-sqlite.h L52-55 — 'arranging to honor the output gate, that is, any writes to the database which occur without any `await`s in between will automatically be combined into a single atomic write. This is accomplished using transactions. In addition to ensuring atomicity, this tends to improve performance, as SQLite is able to coalesce writes across statements that modify the same page.' + the blockTransaction doc L76-78: 'extending the transaction lifetime may mean that several independent events get coalesced into a single transaction that normally wouldn't. That's fine, as long as the output gate stays closed until the commit actually happens.' THE ATOM: the suspension point is the IMPLICIT atomicity delimiter — no begin/commit exists in the user's code; batching is delimited by awaits, so an await inside the span is a commit boundary the author did not choose. RUST SHAPE: batch the commit inside one await-free span; hoist reads/non-store awaits before it; use the explicit transaction API when the store offers one (workerd's own blockTransaction extends an implicit txn ONLY under an output/input gate — the gate discipline, never a bare mid-span await). REGIME: keyed stores/durable logs whose commit coalesces across an await-free span (DO storage, WAL batchers, write-behind queues, actor mailboxes flushing to disk). ANTI-REGIMES: stores with ONLY explicit transactions (begin/commit own the boundary; the await is inert there); stores that commit every write individually (nothing coalesces, the rule buys atomicity framing only where the store coalesces); spans with NO awaits (already atomic). DEDUP (live greps at HEAD 2026-12-04, 3+ vocabularies): `checkpoint-coalesce-rewrite-units-anti-oscillation-manifest-bound` (B365, entries_81) owns COALESCE-REWRITE UNITS at checkpoint time — the window CONTENT, not the await delimiter; `group-flush-barrier-latch-skip-synced-segment-barrier` (B414, entries_101) owns redundant-barrier ELIMINATION within one flush group; `mvcc-group-commit-coordinator-batches-concurrent-committers` (B446, entries_118) owns cross-THREAD committer COORDINATION (a coordinator exists there; here the store does the batching and the USER code holds the only lever — where the awaits sit); `deferred-command-flush-hoist-out-of-batch-loop` (entries_08) owns single-writer LOOP hoisting; `reserve-then-commit-capacity-accounting` (entries_58) owns CAPACITY. The await-boundary-as-delimiter framing: 0 owners (`await.*boundary|await boundary|await.*transaction|implicit.*atomic` greps). HOME POSITIVE INSTANCE (decision content, never the only evidence): riir-ai mirror_queue's keyed coalescing — OUR queue coalesces by key, the law is the store-side delimiter the caller must respect. Fixture: b453_perf_fixtures.rs f453_r1a-r1c (one-commit identity + the await-forks-prefix census + the partial-failure rollback arm). Plan 438 / Research 471. Batch 453."
                    .to_string(),
            ),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R2: idle-detector-renewed-by-outbound-traffic-never-expires ──
        PerfRule {
            rule_id: "idle-detector-renewed-by-outbound-traffic-never-expires".to_string(),
            name: "an idle/eviction clock must renew on INBOUND (client-originated) activity only: a clock renewed by SERVICING OUTBOUND traffic — periodic pushes, keepalive writes, relay frames the server emits, `inflightRequests` the server itself keeps non-zero — never expires a dead client population, because the server's own work reads as activity forever; the fix feeds the clock from inbound events (a client request, a received frame, an ack) and lets silence expire the entry".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r#"//! ANTI-PATTERN: the idle clock renews on the server's OWN outbound
//! work — a dead client population is never expired because the
//! periodic push keeps reading as activity.
//!
//! ORIGINAL machinery (never source paste); the law it demonstrates is
//! cited to @cloudflare/containers + our idle.mjs incident in the
//! rule's context_notes.

pub struct ClientEntry {
    last_activity_tick: u64,
    outbound_queue: Vec<String>,
    dead: bool,
}

pub struct Registry {
    tick: u64,
    idle_expiry_ticks: u64,
    clients: Vec<ClientEntry>,
}

impl Registry {
    /// THE DEFECT: the outbound pump renews `last_activity_tick` — the
    /// server's own periodic push IS the renewal.
    pub fn pump_outbound(&mut self, idx: usize) {
        let c = &mut self.clients[idx];
        if let Some(frame) = c.outbound_queue.pop() {
            // THE DEFECT: renewing on OUR OWN send
            c.last_activity_tick = self.tick;
            let _ = frame; // ship it (the client may be long gone)
        }
    }

    /// never fires for a pumped client, however dead
    pub fn expire_idle(&mut self) {
        for c in &mut self.clients {
            if self.tick - c.last_activity_tick > self.idle_expiry_ticks {
                c.dead = true;
            }
        }
        self.tick += 1;
    }
}
"#
            .to_string(),
            fixed_code: r#"//! THE LAW: renewal keys on INBOUND events only; outbound servicing
//! is not activity. The periodic push rides its own budget/queue —
//! it never touches the idle clock.
//!
//! ORIGINAL machinery; the law is cited to @cloudflare/containers +
//! our idle.mjs incident in the rule's context_notes.

pub struct ClientEntry {
    last_inbound_tick: u64,
    outbound_queue: Vec<String>,
    dead: bool,
}

pub struct Registry {
    tick: u64,
    idle_expiry_ticks: u64,
    clients: Vec<ClientEntry>,
}

impl Registry {
    /// the ONLY renewal site: a client-originated event
    pub fn on_client_frame(&mut self, idx: usize) {
        self.clients[idx].last_inbound_tick = self.tick;
    }

    /// THE FIX: the outbound pump does NOT renew — it ships or drops
    pub fn pump_outbound(&mut self, idx: usize) {
        if self.clients[idx].dead {
            self.clients[idx].outbound_queue.clear(); // stop serving the dead
            return;
        }
        self.clients[idx].outbound_queue.pop();
    }

    pub fn expire_idle(&mut self) {
        for c in &mut self.clients {
            if self.tick - c.last_inbound_tick > self.idle_expiry_ticks {
                c.dead = true;
            }
        }
        self.tick += 1;
    }
}

#[test]
fn a_dead_population_expires_under_inbound_only_renewal() {
    let mut r = Registry { tick: 0, idle_expiry_ticks: 10, clients: vec![ClientEntry { last_inbound_tick: 0, outbound_queue: vec!["f".into(); 64], dead: false }] };
    for _ in 0..64 {
        r.pump_outbound(0); // the server keeps pushing — outbound renewal defect lives here
        r.expire_idle();
    }
    assert!(r.clients[0].dead, "silence expired the entry despite 64 outbound pushes");
}

#[test]
fn an_inbound_event_still_renews() {
    let mut r = Registry { tick: 0, idle_expiry_ticks: 10, clients: vec![ClientEntry { last_inbound_tick: 0, outbound_queue: vec![].into(), dead: false }] };
    r.tick = 8;
    r.on_client_frame(0); // the live client speaks
    r.expire_idle();
    assert!(!r.clients[0].dead, "inbound activity renewed the clock");
}
"#
            .to_string(),
            context_notes: Some(
                "SUGGESTION-ONLY NotBenchable-by-domain (liveness/cost class — the win is a billable-idle defect and an eviction that never fires, never a latency; the dial9/Batch-136 annotation class). THE PLATFORM LAW (fetched live 2026-12-04; @cloudflare/containers `sleepAfterMs` / `isActivityExpired()` renews while `inflightRequests > 0`, and the WS proxy renews on container→client sends): an idle clock renewed by the SERVER's own servicing never expires a dead client population. THE HOME INCIDENT (the positive instance, our own record — cited as the class, never the only evidence): seal-edge-worker idle.mjs, riir-dapps issue 105 A7/A8 — 'devnet awake every minute for 24 h with zero `/ws` requests': the outbound keepalive/pump renewed the activity window, the container billed awake for a day with nobody home; the fix keyed the clock on inbound frames. RUST SHAPE: idle/LRU/eviction clocks fed only by inbound events — client requests, received frames, client acks; periodic outbound pushes ride their own budget/queue and never touch the clock. THE ATOM: renewal must be EVIDENCE THE CLIENT IS ALIVE (it sent something), never evidence WE ARE BUSY. REGIME: relay slow-client eviction windows, connection idle timeouts, container/actor sleep clocks, cache entry TTLs refreshed by a background writer, session GC. ANTI-REGIMES: clocks that SHOULD renew on outbound — a ping/pong keepalive where the outbound IS solicited by an inbound ping (the inbound ping is the renewal; the pong is its receipt); leases renewed by WORK PROGRESS the peer asked for (a long download the client polls IS inbound); clocks whose expiry means 'we are done', not 'the peer is gone' (a job queue idles fine while the worker drains). DEDUP (live greps at HEAD 2026-12-04, 3+ vocabularies): `renew.*outbound|self.?renew|renewed.by|inbound.*activity|activity.*expire` = 0 owners on the self-renewal axis; the eviction families own CAPACITY and SHAPE, not the clock's renewal SOURCE — `vanished-entry-tolerant-eviction` (B343/entries_69, peer-caused vs self-caused CLASSIFICATION after eviction), `writeclass-share-partition-inflight-writes` (B345/entries_74, in-flight budget partition), `slow-consumer-latest-value-single-slot` (B345/entries_70, the queue shape), `deadline-enforcer-runs-out-of-process` (B441/entries_117, WHERE the monitor runs), `enforcement-effect-latch-blocks-retrigger-until-release` (B441/entries_117, the latch), `inline-actor-futures-pool-not-spawn-per-actor` (B372/entries_86, respawn-on-input releases idle memory — the POOL side of idleness). The renewal-source axis is unowned. Fixture: b453_perf_fixtures.rs f453_r2a-r2b (the dead-population expiry + the inbound-still-renews anti-regime guard). Plan 438 / Research 471. Batch 453."
                    .to_string(),
            ),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
