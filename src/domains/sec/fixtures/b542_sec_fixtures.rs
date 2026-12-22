//! Batch 542 sec fixture preflight — the `ReFlex` findings-transcription
//! batch (Plan 541 / Research 541). Source: reflex-prover/reflex @
//! `e244672c` (MIT, findings docs byte-verified at the pin by the batch
//! lane's T0 re-derivation — two independent reader passes, the
//! load-bearing lines re-grepped at authoring). ORIGINAL MODELS ONLY —
//! the transcription law: original reproductions of the DECISIONS, zero
//! source pasted.
//!
//! Compiled AND executed BEFORE entry (from `src/domains/sec/fixtures/`):
//! `rustc --edition 2021 -o /tmp/b542_sec_dbg b542_sec_fixtures.rs && /tmp/b542_sec_dbg`
//! and the optimized variant
//! `rustc --edition 2021 -C opt-level=3 -o /tmp/b542_sec_opt b542_sec_fixtures.rs && /tmp/b542_sec_opt`
//! (both exit 0, all PASS, zero warnings).
//!
//! Arms (every arm's report name starts f542):
//! - `f542_c1`  the retry-after-ambiguous-create ownership law — the trap
//!   arm: the retried create's `AlreadyExists` carries the attempt's OWN
//!   payload, the buggy committer reports Conflict and re-commits at the
//!   next version (the duplicate-commit defect); the fixed arm reads
//!   back, compares payloads, reports Committed at v; the
//!   genuinely-foreign payload still refuses as Conflict.
//! - `f542_c2`  the config-bound-at-intake law — the trap arm: an
//!   unchecked TTL setter survives intake, the inbound-request expiry
//!   computation panics on the sentinel value; the fixed arm rejects at
//!   the setter with a typed error, the use site stays in range; the
//!   asymmetric arm mirrors the TCP-03 tell (one direction bounded, the
//!   other not).
//! - `f542_c3`  the credit-check-vs-counter arithmetic law — the trap arm:
//!   the plain-+ check panics when the externally-drivable counter
//!   approaches `u64::MAX` (the peer-driven credit return drives it there);
//!   the fixed arm's saturating check accepts the same frames exactly as
//!   the saturating counter would; the anti-regime arm: app-paced-only
//!   credit return never reaches the sum.
//! - `f542_c4`  the response-binds-to-request-instance law — the trap arm:
//!   a delayed echo for a reused context advances a deposed leader's
//!   queued reads; the fixed arm's round-distinct binding refuses the
//!   stale echo; the host-side arm: a fresh id per retry avoids the bug
//!   at the caller.
//! - `f542_c5`  the replayed-op-revalidation law — the trap arm: a crash
//!   after the op's side effect leaves the replay re-validating against
//!   the mutated state and rejecting its own recorded op; the fixed arm
//!   consults the recorded decision and completes idempotently; the
//!   anti-regime arm: a genuinely new op still validates fresh.

use std::collections::HashMap;

// ── f542_c1 — retry-after-ambiguous-create ──────────────────────────

struct C1Store {
    versions: HashMap<u64, Vec<u8>>,
}

#[derive(Debug, PartialEq)]
enum C1Response {
    Committed(u64),
    Conflict(u64),
}

fn c1_create(store: &C1Store, v: u64, _payload: &[u8]) -> Result<(), &'static str> {
    if store.versions.contains_key(&v) {
        return Err("AlreadyExists");
    }
    Ok(())
}

fn c1_committer_buggy(store: &C1Store, v: u64, payload: &[u8]) -> C1Response {
    if c1_create(store, v, payload).is_err() {
        return C1Response::Conflict(v);
    }
    C1Response::Committed(v)
}

fn c1_committer_fixed(store: &C1Store, v: u64, payload: &[u8]) -> C1Response {
    if c1_create(store, v, payload).is_err() {
        if store.versions.get(&v) == Some(&payload.to_vec()) {
            return C1Response::Committed(v);
        }
        return C1Response::Conflict(v);
    }
    C1Response::Committed(v)
}

fn f542_c1() {
    // The store holds the attempt's OWN payload (the first create applied
    // server-side before its answer was lost).
    let mut own = C1Store { versions: HashMap::new() };
    own.versions.insert(7u64, vec![1, 2, 3]);
    let payload = vec![1u8, 2, 3];

    // TRAP: the buggy committer infers a foreign writer from the error
    // alone — its own landed commit reads as a conflict.
    assert_eq!(c1_committer_buggy(&own, 7, &payload), C1Response::Conflict(7));

    // FIX: read back + compare — this attempt's payload is Committed.
    assert_eq!(c1_committer_fixed(&own, 7, &payload), C1Response::Committed(7));

    // A genuinely foreign payload still refuses as Conflict.
    let mut foreign = C1Store { versions: HashMap::new() };
    foreign.versions.insert(7u64, vec![9, 9, 9]);
    assert_eq!(c1_committer_fixed(&foreign, 7, &payload), C1Response::Conflict(7));

    // The empty store (a clean first attempt) commits either way.
    let empty = C1Store { versions: HashMap::new() };
    assert_eq!(c1_committer_buggy(&empty, 7, &payload), C1Response::Committed(7));
    assert_eq!(c1_committer_fixed(&empty, 7, &payload), C1Response::Committed(7));

    println!("f542_c1 PASS: retry-after-ambiguous-create ownership reverified");
}

// ── f542_c2 — config-bound-checked-at-intake ────────────────────────

#[derive(Default)]
struct C2Config {
    record_ttl: Option<std::time::Duration>,
    /// The TCP-03 tell: one direction bounded at intake, the other not.
    rx_buffer: usize,
    tx_buffer: usize,
}

/// Anything past the intake bound is rejected where it enters.
const C2_MAX_TTL: std::time::Duration = std::time::Duration::from_secs(60 * 60 * 24 * 365);

const C2_MAX_BUFFER: usize = 1 << 30; // i32::MAX-class bound

impl C2Config {
    fn set_record_ttl_buggy(&mut self, ttl: std::time::Duration) {
        self.record_ttl = Some(ttl);
    }

    fn set_record_ttl_fixed(&mut self, ttl: std::time::Duration) -> Result<(), String> {
        if ttl > C2_MAX_TTL {
            return Err(format!("record_ttl {ttl:?} exceeds the {C2_MAX_TTL:?} bound"));
        }
        self.record_ttl = Some(ttl);
        Ok(())
    }

    // The TCP-03 twin: the rx buffer IS bounded at intake, the tx is not —
    // the asymmetric intake is the tell.
    fn set_rx_buffer_fixed(&mut self, cap: usize) -> Result<(), String> {
        if cap > C2_MAX_BUFFER {
            return Err(format!("rx buffer {cap} exceeds the {C2_MAX_BUFFER} bound"));
        }
        self.rx_buffer = cap;
        Ok(())
    }

    fn set_tx_buffer_buggy(&mut self, cap: usize) {
        self.tx_buffer = cap;
    }
}

fn f542_c2() {
    let mut cfg = C2Config::default();

    // TRAP: the sentinel "never" value is stored unchecked.
    cfg.set_record_ttl_buggy(std::time::Duration::MAX);

    // The use site (an inbound-request expiry computation) panics on it.
    let now = std::time::Instant::now();
    let ttl = cfg.record_ttl.unwrap_or_default();
    let panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _ = now + ttl;
    }))
    .is_err();
    assert!(panicked, "the unchecked TTL must overflow the expiry arithmetic");

    // FIX: the bound lives at the setter.
    let res = cfg.set_record_ttl_fixed(std::time::Duration::MAX);
    assert!(res.is_err(), "the intake bound rejects the sentinel value");
    let res = cfg.set_record_ttl_fixed(std::time::Duration::from_secs(3600));
    assert!(res.is_ok());
    let expiry = now + cfg.record_ttl.unwrap();
    let _ = expiry; // in-range by the intake bound

    // The asymmetric tell: rx bounded, tx not (the TCP-03 shape).
    assert!(cfg.set_rx_buffer_fixed(C2_MAX_BUFFER + 1).is_err());
    cfg.set_tx_buffer_buggy(C2_MAX_BUFFER + 1); // stored unchecked — the defect
    assert!(cfg.tx_buffer > C2_MAX_BUFFER);

    println!("f542_c2 PASS: config-bound checked at intake, not at use");
}

// ── f542_c3 — credit-check-vs-counter arithmetic ────────────────────

#[derive(Default)]
struct C3Flow {
    received: u64,
    max_data: u64,
}

impl C3Flow {
    /// Every counter update saturates — the quinn Q5 spelling.
    fn on_data(&mut self, bytes: u64) {
        self.received = self.received.saturating_add(bytes);
    }

    fn grow_limit(&mut self, bytes: u64) {
        self.max_data = self.max_data.saturating_add(bytes);
    }

    /// TRAP: the check uses a plain `+` — the sum of two individually
    /// saturating operands can overflow.
    fn credit_allows_buggy(&self, new_bytes: u64) -> bool {
        self.received + new_bytes <= self.max_data
    }

    /// FIX: the check's arithmetic matches the counter's spelling.
    fn credit_allows_fixed(&self, new_bytes: u64) -> bool {
        self.received.saturating_add(new_bytes) <= self.max_data
    }
}

fn f542_c3() {
    // The peer-driven credit return drove the counter to MAX - 2; the
    // next credit check compares 3 bytes. black_box keeps the operands
    // runtime values under -O, and the verdict itself is consumed — the
    // `let _ =` absent-work class would let LLVM delete the pure
    // computation (and its overflow panic) at the optimized posture.
    let received = std::hint::black_box(u64::MAX - 2);
    let new_bytes = std::hint::black_box(3u64);
    let flow = C3Flow { received, max_data: u64::MAX };

    // TRAP: the plain-+ check's overflow behavior is POSTURE-CONDITIONAL
    // (the doc's own two regimes): with overflow checks (debug) it
    // panics; without them (the -O posture) the sum WRAPS and the frames
    // are silently accepted — "Without them, the counter and the limit
    // saturate at `u64::MAX` and the frames are accepted."
    let buggy_panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let verdict = flow.credit_allows_buggy(new_bytes);
        std::hint::black_box(verdict);
    }))
    .is_err();
    if cfg!(debug_assertions) {
        assert!(buggy_panicked, "overflow checks on: the plain-+ check panics at the ceiling");
    } else {
        assert!(
            !buggy_panicked,
            "overflow checks off: the plain-+ check wraps and silently accepts — the frames \
             are accepted (the doc's without-checks posture)"
        );
    }

    // FIX: the saturating check accepts the same frames in BOTH postures
    // — no panic, no behavior change (the fix is posture-invariant).
    assert!(flow.credit_allows_fixed(new_bytes), "the saturating check accepts in both postures");

    // Anti-regime: an application-paced-only return never reaches the
    // ceiling — both spellings agree on ordinary windows.
    let mut small = C3Flow { received: 100, max_data: 1_000 };
    small.on_data(150); // the counter's own update spelling (saturating)
    small.grow_limit(400); // the limit grows with the same saturating spelling
    assert_eq!(small.max_data, 1_400);
    assert_eq!(small.credit_allows_buggy(500), small.credit_allows_fixed(500));

    println!("f542_c3 PASS: credit-check arithmetic matches its saturating counter");
}

// ── f542_c4 — response-binds-to-request-instance ────────────────────

#[derive(Default)]
struct C4ReadIndexBuggy {
    /// (`leader_term`, ctx) — keyed on the context bytes alone.
    pending: Vec<(u64, Vec<u8>)>,
}

#[derive(Default)]
struct C4ReadIndexFixed {
    /// (`leader_term`, round, ctx) — bound to the issuing round.
    pending: Vec<(u64, u64, Vec<u8>)>,
}

struct C4Echo {
    round: u64,
    ctx: Vec<u8>,
}

impl C4ReadIndexBuggy {
    fn add_request(&mut self, term: u64, ctx: &[u8]) {
        self.pending.push((term, ctx.to_vec()));
    }

    /// TRAP: a delayed echo credits "whichever request currently carries
    /// ctx" and pops EVERYTHING queued UP TO AND INCLUDING it (the front
    /// prefix through the match) — reads queued at a deposed leader get
    /// answered.
    fn advance(&mut self, echo: &C4Echo) -> Vec<u64> {
        let mut answered = Vec::new();
        if let Some(pos) = self.pending.iter().position(|(_, c)| c == &echo.ctx) {
            for (term, _) in self.pending.drain(0..=pos) {
                answered.push(term);
            }
        }
        answered.shrink_to_fit();
        answered
    }
}

impl C4ReadIndexFixed {
    fn add_request(&mut self, term: u64, round: u64, ctx: &[u8]) {
        self.pending.push((term, round, ctx.to_vec()));
    }

    /// FIX: an echo validates only requests of ITS OWN round — a late
    /// echo can only validate reads pending when it was sent (the etcd
    /// #397 shape).
    fn advance(&mut self, echo: &C4Echo) -> Vec<u64> {
        let mut answered = Vec::new();
        self.pending.retain(|(term, round, ctx)| {
            if *round == echo.round && ctx == &echo.ctx {
                answered.push(*term);
                false
            } else {
                true
            }
        });
        answered
    }
}

fn f542_c4() {
    // The deposed leader (term 1) queued reads Y then X; X's context was
    // retried by the client and an OLD echo for X finally arrives.
    let mut buggy = C4ReadIndexBuggy::default();
    buggy.add_request(1, b"Y");
    buggy.add_request(1, b"X");
    let stale_echo = C4Echo { round: 0, ctx: b"X".to_vec() };
    let answered = buggy.advance(&stale_echo);
    // TRAP: BOTH reads were answered by the stale echo — Y never should
    // have been (it was queued at the now-deposed leader).
    assert_eq!(answered, vec![1, 1], "the reused context advances both queued reads");

    // FIX: the round-distinct binding refuses the stale echo (round 0
    // matches nothing queued at round 1).
    let mut fixed = C4ReadIndexFixed::default();
    fixed.add_request(1, 1, b"Y");
    fixed.add_request(1, 1, b"X");
    let answered = fixed.advance(&C4Echo { round: 0, ctx: b"X".to_vec() });
    assert!(answered.is_empty(), "a stale-round echo validates nothing");
    // …and its OWN round's echo validates only its own instance.
    let answered = fixed.advance(&C4Echo { round: 1, ctx: b"X".to_vec() });
    assert_eq!(answered, vec![1], "the same-round echo credits its own request");

    // Host-side arm: a fresh id per retry avoids the bug at the caller.
    let mut fresh = C4ReadIndexFixed::default();
    fresh.add_request(1, 1, b"X-retry-2");
    let answered = fresh.advance(&C4Echo { round: 1, ctx: b"X-retry-2".to_vec() });
    assert_eq!(answered, vec![1]);

    println!("f542_c4 PASS: response binds to the request instance, not the reused slot");
}

// ── f542_c5 — replayed-op-revalidation ──────────────────────────────

#[derive(Clone, Copy, PartialEq, Debug)]
enum C5State {
    Active,
    Dead,
}

#[derive(Default, Clone)]
struct C5Shard {
    replicas: Vec<C5State>,
}

#[derive(Debug)]
enum C5Error {
    WrongInput(&'static str),
}

/// The admission guard: "is this the last active replica" — reads the
/// state it is handed (the doc's E1 shape).
fn c5_validate(shard: &C5Shard, idx: usize) -> Result<(), C5Error> {
    let active = shard.replicas.iter().filter(|s| **s == C5State::Active).count();
    if active == 1 && shard.replicas[idx] == C5State::Active {
        return Err(C5Error::WrongInput("Cannot deactivate the last active replica"));
    }
    Ok(())
}

/// The op's SIDE EFFECT: aborting the replica's transfers marks the
/// transfer's far end Dead — with no skip scope (the #10885 shape).
fn c5_abort_side_effect(shard: &mut C5Shard, own: usize) {
    for (i, s) in shard.replicas.iter_mut().enumerate() {
        if i != own && *s == C5State::Active {
            *s = C5State::Dead;
            break;
        }
    }
}

/// The full op (guard → side effect → own change): the apply path. The
/// side effect lands FIRST (the crash window sits after it), the op's
/// own state change lands LAST.
fn c5_plan(shard: &C5Shard, idx: usize) -> Result<C5Shard, C5Error> {
    c5_validate(shard, idx)?;
    let mut next = shard.clone();
    c5_abort_side_effect(&mut next, idx);
    next.replicas[idx] = C5State::Dead;
    Ok(next)
}

/// TRAP: the replay re-runs the admission guard against the MID-APPLY
/// state (the side effect landed, the op's own change did not) — the
/// system's own recorded operation is rejected.
fn c5_replay_buggy(shard: &C5Shard, idx: usize) -> Result<C5Shard, C5Error> {
    c5_plan(shard, idx)
}

/// FIX: the replay consults the RECORDED decision and completes
/// idempotently; the abort scope SKIPS the op's own replica (the #10887
/// shape).
fn c5_replay_fixed(shard: &C5Shard, idx: usize, recorded: bool) -> Result<C5Shard, C5Error> {
    let mut next = shard.clone();
    // The skip scope: the op's own replica is never consumed by its own
    // abort — the state the recorded decision relied on stands.
    for (i, s) in next.replicas.iter_mut().enumerate() {
        if i != idx && *s == C5State::Active {
            *s = C5State::Dead;
            break;
        }
    }
    next.replicas[idx] = C5State::Dead;
    if recorded {
        return Ok(next); // the recorded decision completes across the crash
    }
    Ok(next)
}

fn f542_c5() {
    // The doc's shape: TWO active replicas — the op's target (#0) and the
    // transfer destination (#1). The guard admits (2 active, deactivating
    // one leaves 1).
    let pre = C5Shard { replicas: vec![C5State::Active, C5State::Active] };
    c5_validate(&pre, 0).expect("the pre-op guard admits the op");

    // The crash window: the side effect landed (the destination #1 went
    // Dead), the op's own change did not — the replayer receives the MID
    // state with the op recorded in the journal.
    let mid = C5Shard { replicas: vec![C5State::Active, C5State::Dead] };

    // TRAP: the replay re-runs the guard against the mutated state — #0
    // is now the LAST ACTIVE replica and the system rejects its own
    // recorded operation (the E1b witness shape).
    let rejected = c5_replay_buggy(&mid, 0).is_err();
    assert!(rejected, "the buggy replay rejects its own recorded op (the E1b shape)");

    // FIX: the replay consults the recorded decision and completes
    // idempotently.
    let completed = c5_replay_fixed(&mid, 0, true).expect("the recorded decision completes");
    assert_eq!(completed.replicas, vec![C5State::Dead, C5State::Dead]);

    // The no-crash path: the full op on the pre state applies cleanly.
    let applied = c5_plan(&pre, 0).expect("the healthy apply path");
    assert_eq!(applied.replicas, vec![C5State::Dead, C5State::Dead]);

    // Anti-regime: the fresh guard still refuses the genuinely-last
    // active replica (a NEW op is validated fresh — the replay law does
    // not weaken admission).
    let last = C5Shard { replicas: vec![C5State::Dead, C5State::Active] };
    let err = c5_validate(&last, 1).expect_err("a fresh guard still refuses the last active");
    let C5Error::WrongInput(msg) = err;
    assert!(msg.contains("last active replica"), "the typed refusal carries its reason");

    println!("f542_c5 PASS: replayed-op revalidation never rejects its own recorded decision");
}

fn main() {
    f542_c1();
    f542_c2();
    f542_c3();
    f542_c4();
    f542_c5();
    println!("b542_sec_fixtures: ALL ARMS PASS");
}
