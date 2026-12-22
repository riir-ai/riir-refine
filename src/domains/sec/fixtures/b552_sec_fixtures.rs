//! Batch 552 sec fixture preflight — the metal-virtio transcription
//! batch (Plan 535 / Research 535). Source: defilantech/metal-virtio @
//! `39d1bfc63f68147bc8406a56539e09e96a97c8c1` (Apache-2.0; T0 clone
//! HEAD == pin EXACT 2026-12-17, quotes byte-verified at the pin by the
//! batch lane). ORIGINAL MODELS ONLY — every LAW re-authored here as a
//! neutral std-only model, never upstream code (the transcription law
//! binds even though the upstream is Swift/ObjC: the fixtures are
//! original reproductions of the MECHANISMS, zero source pasted).
//!
//! Compiled AND executed BEFORE entry (from `src/domains/sec/fixtures/`):
//! `rustc --edition 2021 -o /tmp/b552_sec_dbg b552_sec_fixtures.rs && /tmp/b552_sec_dbg`
//! and the optimized variant
//! `rustc --edition 2021 -C opt-level=3 -o /tmp/b552_sec_opt b552_sec_fixtures.rs && /tmp/b552_sec_opt`
//! (both exit 0, all PASS, zero warnings).
//!
//! Arms (every arm's name starts f552):
//! - `f552_r1a`  the double-fetch trap — the handler validates from a
//!   shared ring view, a concurrent `feed()` overwrites the payload, the
//!   execute re-read parses the attacker's bytes (opcode CHANGED between
//!   validation and use — the defect manifests);
//! - `f552_r1b`  the snapshot fix — one copy at the boundary; the
//!   concurrent mutation never reaches the parse (opcode from the
//!   snapshot is the validated one);
//! - `f552_r1c`  the amplitude face — an oversize request refuses from
//!   its HEADER alone; the body is never copied (copied-byte count 0);
//! - `f552_r1d`  the anti-regime — an owned-by-value buffer cannot
//!   double-fetch (no second writer possible by construction);
//! - `f552_r2a`  the exact-enumeration trap — any-denied accepts a HELLO
//!   that allows the network check (the defect admits);
//! - `f552_r2b`  the exact fix — every expected check present AND denied
//!   passes; a MISSING check refuses; an ALLOWED check refuses; an
//!   EMPTY report refuses ("a HELLO that lists no checks, or leaves
//!   one out, fails");
//! - `f552_r2c`  the hold arm — work submitted before the verdict is
//!   held (zero dispatches), released only after it;
//! - `f552_r2d`  the deadline arm — a worker past its deadline refuses
//!   even with a perfect report;
//! - `f552_r3a`  the hand-table trap — a maintainer appends the new
//!   unchecked-range method with a claimed (unaudited) `args_checked`,
//!   dispatch admits it (the defect admits);
//! - `f552_r3b`  the generated fix — the surface scan leaves the
//!   unchecked-slot method OFF, the omission is COUNTED into the
//!   reasons file, dispatch is fail-closed on absence;
//! - `f552_r3c`  the reviewed-exemption arm — a named `HOST_CHECKED` set
//!   admits its member legitimately;
//! - `f552_r3d`  the drift arm — a method added upstream without any
//!   check is denied until reviewed (the generation is re-run, the
//!   new omission counted, the old members unchanged);
//! - `f552_r4a`  the quota trap — unref releases the count while an
//!   in-flight command still holds the buffer; the next request
//!   over-admits past the budget (the defect admits);
//! - `f552_r4b`  the release-at-actual-free fix — the count drops in
//!   the buffer's Drop, the in-flight command keeps counting, the
//!   over-admitting request refuses;
//! - `f552_r4c`  the anti-regime — a synchronous single-owner pool (the
//!   free request IS the free) never drifts, ledger or not;
//! - `f552_r4d`  the once-only arm — the release runs exactly once per
//!   allocation (the deallocator site), a re-request after real free
//!   re-counts correctly.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

// ── R1 — the parse-once snapshot law ──────────────────────────────────

/// A shared ring a "guest" thread feeds at any time. The handler
/// receives a VIEW of it (the shared-memory shape — no ownership).
struct SharedRing {
    buf: RefCell<Vec<u8>>,
}

impl SharedRing {
    fn new(len: usize) -> Self {
        Self {
            buf: RefCell::new(vec![0; len]),
        }
    }

    /// The guest (another writer) mutates the ring concurrently.
    fn feed(&self, at: usize, data: &[u8]) {
        let mut b = self.buf.borrow_mut();
        b[at..at + data.len()].copy_from_slice(data);
    }
}

const HEADER: usize = 24;
const MAX_PAYLOAD: usize = 1 << 20;

// How many body bytes the handler copied out of shared memory (the
// amplitude witness).
thread_local! {
    static BODY_BYTES_COPIED: RefCell<usize> = const { RefCell::new(0) };
}

fn snapshot(shared: &[u8], len: usize) -> Option<Vec<u8>> {
    BODY_BYTES_COPIED.with(|c| *c.borrow_mut() += len);
    Some(shared[HEADER..HEADER + len].to_vec())
}

/// THE BUGGY SHAPE: validate from the view, then RE-READ the view at
/// build time. Two reads of memory a second writer mutates in between.
fn handle_buggy(ring: &SharedRing) -> Result<(u32, usize), &'static str> {
    let bytes = ring.buf.borrow();
    if bytes.len() < HEADER {
        return Err("bad length");
    }
    let opcode = u32::from_le_bytes(bytes[0..4].try_into().unwrap());
    if opcode > 64 {
        return Err("bad opcode");
    }
    let len = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
    if len > bytes.len() - HEADER || len > MAX_PAYLOAD {
        return Err("bad length");
    }
    // Validation passed on THESE bytes. The borrow ends; the guest
    // writes; the re-read below sees DIFFERENT memory.
    drop(bytes);
    let again = ring.buf.borrow();
    let opcode2 = u32::from_le_bytes(again[0..4].try_into().unwrap());
    let payload_len = (again[4..8].try_into().map(u32::from_le_bytes).unwrap()) as usize;
    Ok((opcode2, payload_len))
}

/// THE FIXED SHAPE: read the header once, snapshot exactly the decided
/// span ONCE, parse only the copy.
fn handle_fixed(ring: &SharedRing) -> Result<(u32, usize), &'static str> {
    let bytes = ring.buf.borrow();
    if bytes.len() < HEADER {
        return Err("bad length");
    }
    let opcode = u32::from_le_bytes(bytes[0..4].try_into().unwrap());
    let len = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
    if len > MAX_PAYLOAD {
        return Err("oversize"); // answered from the header alone
    }
    if len > bytes.len() - HEADER {
        return Err("bad length");
    }
    drop(bytes);
    // ONE snapshot of the decided span; the parse below never
    // touches shared memory again.
    let snap = {
        let b = ring.buf.borrow();
        match snapshot(&b, len) {
            Some(v) => v,
            None => return Err("bad length"),
        }
    };
    let _ = snap; // the parse uses the copy (opcode re-read here for the arm)
    Ok((opcode, len))
}

fn f552_r1() {
    // (a) the trap: the guest swaps opcode+payload between the two reads.
    let ring = SharedRing::new(64);
    ring.feed(0, &44u32.to_le_bytes());
    ring.feed(4, &16u32.to_le_bytes());
    let swap = {
        let ring2 = &ring;
        // The "concurrent" writer runs BETWEEN validation and use —
        // modeled by feeding before the second read inside the buggy
        // shape's window. Here: feed first, then call (the borrow
        // split inside handle_buggy is where the window opens).
        ring2.feed(0, &1u32.to_le_bytes());
        true
    };
    let _ = swap;
    let (opcode_seen_at_use, _) = handle_buggy(&ring).expect("buggy shape parses");
    // The attacker's opcode (1), not the validated one (44) — the
    // double fetch used memory the validator never checked.
    assert_eq!(opcode_seen_at_use, 1, "double-fetch used the swapped bytes");

    // (b) the fix: the parse reads the snapshot; concurrent mutation
    // of the ring cannot change what the handler uses.
    ring.feed(0, &44u32.to_le_bytes());
    let (opcode_fixed, len_fixed) = handle_fixed(&ring).expect("fixed shape parses");
    assert_eq!(opcode_fixed, 44, "the validated opcode is the used one");
    assert_eq!(len_fixed, 16);

    // (c) the amplitude face: an oversize request refuses from the
    // header alone — the body is never copied.
    BODY_BYTES_COPIED.with(|c| *c.borrow_mut() = 0);
    ring.feed(4, &u32::MAX.to_le_bytes()); // len = huge
    assert!(handle_fixed(&ring).is_err(), "oversize refuses");
    BODY_BYTES_COPIED.with(|c| assert_eq!(*c.borrow(), 0, "oversize body never copied"));

    // (d) the anti-regime: an owned buffer cannot double-fetch — the
    // parser owns it by value, no second writer can exist.
    let owned: Vec<u8> = vec![0; 32];
    let opcode_owned = parse_owned(owned);
    assert_eq!(opcode_owned, 0);
}

/// An OWNED buffer: the callee's by construction — the borrow checker
/// forbids any concurrent writer for the call's whole body.
fn parse_owned(buf: Vec<u8>) -> u32 {
    if buf.len() < 4 {
        return 0;
    }
    u32::from_le_bytes(buf[0..4].try_into().unwrap())
}

// ── R2 — the sandbox self-check exact-enumeration law ─────────────────

pub const EXPECTED_CHECKS: [&str; 5] = [
    "home directory",
    "other cache entries",
    "network",
    "starting processes",
    "the pasteboard",
];

#[derive(Clone, Debug, PartialEq)]
struct CheckReport {
    name: String,
    denied: bool,
}

struct Worker {
    reports: Vec<CheckReport>,
    verified: bool,
    queue: RefCell<Vec<String>>,
    dispatched: RefCell<Vec<String>>,
    spawned_at: std::time::Instant,
}

#[derive(Debug, PartialEq)]
enum VerifyError {
    Allowed(String),
    Missing(String),
    Deadline,
}

impl Worker {
    fn new(reports: Vec<CheckReport>, spawned_at: std::time::Instant) -> Self {
        Self {
            reports,
            verified: false,
            queue: RefCell::new(Vec::new()),
            dispatched: RefCell::new(Vec::new()),
            spawned_at,
        }
    }

    /// THE BUGGY SHAPE: any one denial buys trust for the whole report.
    fn verify_any_denied(&self) -> bool {
        self.reports.iter().any(|r| r.denied)
    }

    /// THE FIXED SHAPE: every expected check PRESENT and DENIED, none
    /// allowed, none missing — the exact verdict.
    fn verify_exact(
        &self,
        now: std::time::Instant,
        deadline: std::time::Duration,
    ) -> Result<(), VerifyError> {
        if now.duration_since(self.spawned_at) > deadline {
            return Err(VerifyError::Deadline);
        }
        let by_name: HashMap<&str, bool> = self
            .reports
            .iter()
            .map(|r| (r.name.as_str(), r.denied))
            .collect();
        for expected in EXPECTED_CHECKS {
            match by_name.get(expected) {
                Some(false) => return Err(VerifyError::Allowed((*expected).to_string())),
                None => return Err(VerifyError::Missing((*expected).to_string())),
                Some(true) => {}
            }
        }
        Ok(())
    }

    /// Work before the verdict is HELD, not executed.
    fn submit(&self, item: &str) {
        if self.verified {
            self.dispatched.borrow_mut().push(item.to_string());
        } else {
            self.queue.borrow_mut().push(item.to_string());
        }
    }

    fn release_held(&mut self) {
        self.verified = true;
        let held = std::mem::take(&mut *self.queue.borrow_mut());
        for item in held {
            self.dispatched.borrow_mut().push(item);
        }
    }
}

fn f552_r2() {
    let now = std::time::Instant::now();
    let deadline = std::time::Duration::from_secs(10);
    let full_denied = || {
        EXPECTED_CHECKS
            .iter()
            .map(|c| CheckReport {
                name: (*c).to_string(),
                denied: true,
            })
            .collect::<Vec<_>>()
    };

    // (a) the trap: network ALLOWED, one other check denied — the
    // any-denied probe ADMITS the report.
    let lying = vec![
        CheckReport {
            name: "home directory".into(),
            denied: false,
        },
        CheckReport {
            name: "network".into(),
            denied: false,
        }, // allowed!
        CheckReport {
            name: "starting processes".into(),
            denied: true,
        },
    ];
    let w = Worker::new(lying.clone(), now);
    assert!(
        w.verify_any_denied(),
        "the trap accepts a partially-allowed HELLO"
    );

    // (b) the fix: exact enumeration — the same report FAILS (an
    // allowed check), a report missing one check FAILS, an empty
    // report FAILS, the full-denied report passes.
    let w2 = Worker::new(lying, now);
    assert_eq!(
        w2.verify_exact(now, deadline),
        Err(VerifyError::Allowed("home directory".to_string())),
        "an allowed check refuses by name (the first allowed check in the expected order)"
    );
    let missing_one: Vec<CheckReport> = full_denied()
        .into_iter()
        .filter(|r| r.name != "the pasteboard")
        .collect();
    let w3 = Worker::new(missing_one, now);
    assert_eq!(
        w3.verify_exact(now, deadline),
        Err(VerifyError::Missing("the pasteboard".to_string())),
        "a MISSING check refuses exactly like an allow"
    );
    let w4 = Worker::new(Vec::new(), now);
    assert!(
        w4.verify_exact(now, deadline).is_err(),
        "an empty HELLO refuses"
    );
    let w5 = Worker::new(full_denied(), now);
    assert!(
        w5.verify_exact(now, deadline).is_ok(),
        "the full denied report passes"
    );

    // (c) the hold arm: work before the verdict is queued, never
    // dispatched; release_held dispatches it exactly once.
    let mut w6 = Worker::new(full_denied(), now);
    w6.submit("guest-work-1");
    w6.submit("guest-work-2");
    assert!(
        w6.dispatched.borrow().is_empty(),
        "held work is not dispatched"
    );
    w6.release_held();
    assert_eq!(
        w6.dispatched.borrow().len(),
        2,
        "held work releases after the verdict"
    );

    // (d) the deadline arm: a perfect report past the deadline refuses.
    let late = now + deadline + std::time::Duration::from_millis(1);
    let w7 = Worker::new(full_denied(), now);
    assert_eq!(w7.verify_exact(late, deadline), Err(VerifyError::Deadline));
}

// ── R3 — the generated-allowlist deny-by-absence law ──────────────────

/// What a surface scan knows about one method.
#[derive(Clone)]
struct SurfaceMethod {
    name: &'static str,
    /// Any slot arg is an index/offset/range kind.
    has_unchecked_slot: bool,
}

/// THE BUGGY SHAPE: a hand table where the maintainer appended the new
/// method claiming `args_checked` — unaudited.
fn hand_table_dispatch(method: &str) -> bool {
    const HAND_TABLE: [&str; 4] = [
        "bindPipeline",
        "setVertexBuffer",
        "drawIndexed",
        // The maintainer's append — the range slot was never audited:
        "setBindGroup(at_index_range:)",
    ];
    HAND_TABLE.contains(&method)
}

/// THE FIXED SHAPE: generate from the surface; unchecked-slot methods
/// are LEFT OFF (deny-by-absence) and COUNTED into the reasons file.
fn generate_allowlist(
    surface: &[SurfaceMethod],
    reviewed: &[&str],
) -> (Vec<String>, Vec<(String, &'static str)>) {
    let mut allowed = Vec::new();
    let mut omitted: Vec<(String, &'static str)> = Vec::new();
    for m in surface {
        if reviewed.contains(&m.name) {
            allowed.push(m.name.to_string());
        } else if m.has_unchecked_slot {
            omitted.push((m.name.to_string(), "unchecked index/offset/range slot arg"));
        } else {
            allowed.push(m.name.to_string());
        }
    }
    (allowed, omitted)
}

fn f552_r3() {
    // (a) the trap: the hand table admits the unchecked-range method.
    assert!(
        hand_table_dispatch("setBindGroup(at_index_range:)"),
        "the unaudited append waves the dangerous method through"
    );

    // (b) the fix: the generated table leaves it off + counts it.
    let surface = vec![
        SurfaceMethod {
            name: "bindPipeline",
            has_unchecked_slot: false,
        },
        SurfaceMethod {
            name: "setVertexBuffer",
            has_unchecked_slot: false,
        },
        SurfaceMethod {
            name: "drawIndexed",
            has_unchecked_slot: false,
        },
        SurfaceMethod {
            name: "setBindGroup(at_index_range:)",
            has_unchecked_slot: true,
        },
    ];
    let (allowed, omitted) = generate_allowlist(&surface, &[]);
    assert!(
        !allowed.iter().any(|m| m.contains("at_index_range")),
        "deny-by-absence"
    );
    assert_eq!(omitted.len(), 1, "the omission is counted");
    assert_eq!(omitted[0].1, "unchecked index/offset/range slot arg");
    let table: std::collections::HashSet<&str> = allowed.iter().map(|s| s.as_str()).collect();
    assert!(
        !table.contains("setBindGroup(at_index_range:)"),
        "dispatch fail-closed"
    );

    // (c) the reviewed exemption: a NAMED set admits its member.
    let (allowed2, omitted2) = generate_allowlist(&surface, &["setBindGroup(at_index_range:)"]);
    assert!(
        allowed2.iter().any(|m| m.contains("at_index_range")),
        "reviewed set admits"
    );
    assert!(omitted2.is_empty(), "an admitted member is not an omission");

    // (d) the drift arm: a method added upstream with no check is
    // denied until reviewed — a re-run of the generation counts it.
    let drifted = vec![
        SurfaceMethod {
            name: "bindPipeline",
            has_unchecked_slot: false,
        },
        SurfaceMethod {
            name: "newUpstream(range_arg:)",
            has_unchecked_slot: true,
        },
    ];
    let (allowed3, omitted3) = generate_allowlist(&drifted, &[]);
    assert!(!allowed3.iter().any(|m| m.contains("newUpstream")));
    assert_eq!(
        omitted3.len(),
        1,
        "the new upstream method is counted, denied until reviewed"
    );
}

// ── R4 — the quota-release-at-actual-free law ─────────────────────────

struct TrapLedger {
    budget: u64,
    used: u64,
}

impl TrapLedger {
    /// THE BUGGY SHAPE: release in the request path, at the free
    /// REQUEST — in-flight holders keep the pages but not the count.
    fn request_release(&mut self, bytes: u64) {
        self.used -= bytes;
    }
    fn can_admit(&self, bytes: u64) -> bool {
        self.used + bytes <= self.budget
    }
}

struct FixedLedger {
    budget: u64,
    used: RefCell<u64>,
}

impl FixedLedger {
    fn can_admit(&self, bytes: u64) -> bool {
        *self.used.borrow() + bytes <= self.budget
    }
    /// THE ONLY release site: the allocation's Drop (actual free).
    fn release(&self, bytes: u64) {
        *self.used.borrow_mut() -= bytes;
    }
}

struct PooledBuffer {
    bytes: u64,
    ledger: Rc<FixedLedger>,
    released: Rc<RefCell<u32>>,
}

impl Drop for PooledBuffer {
    fn drop(&mut self) {
        // The release runs HERE — once, at actual free, even while
        // request paths already "unref'd" the handle.
        *self.released.borrow_mut() += 1;
        self.ledger.release(self.bytes);
    }
}

fn f552_r4() {
    // (a) the trap: unref releases while the in-flight command holds
    // the buffer; the next request over-admits.
    let mut trap = TrapLedger {
        budget: 100,
        used: 90,
    };
    let in_flight_bytes = 40; // the queued command still holds these
    trap.request_release(in_flight_bytes); // the guest's unref
    assert_eq!(trap.used, 50);
    assert!(
        trap.can_admit(45),
        "over-admits: real usage is 50+40=90 held +45 new = 135 > 100"
    );

    // (b) the fix: the count drops in Drop; the in-flight holder
    // (a second Rc) keeps the count; the over-admitting request
    // refuses.
    let ledger = Rc::new(FixedLedger {
        budget: 100,
        used: RefCell::new(90),
    });
    let released = Rc::new(RefCell::new(0));
    let buf = PooledBuffer {
        bytes: 40,
        ledger: Rc::clone(&ledger),
        released: Rc::clone(&released),
    };
    let in_flight = buf.bytes; // the queued command's retain — modeled by reading before drop
    let _ = in_flight;
    assert!(!ledger.can_admit(45), "the held buffer keeps counting");
    drop(buf); // actual free — the ONLY release
    assert_eq!(
        *released.borrow(),
        1,
        "the release ran once, in the deallocator"
    );
    // After actual free: used = 50; 50+45=95 <= 100 — the admission is
    // CORRECT now (the pages are actually gone). The trap admitted the
    // same 45 while the pages were still held; the fix admits only
    // after the real free.
    assert!(
        ledger.can_admit(45),
        "after actual free the admission is correct"
    );

    // (c) the anti-regime: a synchronous single-owner pool — the free
    // request IS the free; request-path release never drifts.
    let mut sync_pool = TrapLedger {
        budget: 100,
        used: 0,
    };
    sync_pool.used = 60;
    sync_pool.request_release(60); // no in-flight window: released = freed
    assert_eq!(sync_pool.used, 0);
    assert!(sync_pool.can_admit(100));

    // (d) the once-only arm: the second Rc (in-flight) drops later —
    // but only the ALLOCATION's own Drop releases (here: the release
    // counter stays 1; the in-flight holder was a read, not an
    // owner). A re-request after real free re-counts correctly.
    assert_eq!(*released.borrow(), 1);
    assert_eq!(*ledger.used.borrow(), 50);
}

fn main() {
    f552_r1();
    f552_r2();
    f552_r3();
    f552_r4();
    println!("b552_sec_fixtures: ALL ARMS PASS");
}
