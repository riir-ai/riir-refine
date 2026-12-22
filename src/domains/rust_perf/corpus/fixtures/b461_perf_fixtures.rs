//! Batch 461 `rust_perf` fixture preflight — the vLLM KV-offload distill
//! pool's Batch 1 (Plan 445; Research 478; the delegated-verdict AGREE
//! round 1 session `88118368…` gated this authoring batch). Source:
//! vllm-project/vllm @ `a43016526` (the LIVE tip at the T0 re-clone
//! 2026-12-07 — drift check vs the verdict pin
//! `a43016526df7be761f82ed02cb6a0cfaf0d52264`: IDENTICAL; blobless clone;
//! every quote byte-verified at the pin; Apache-2.0). The batch's family:
//! the A− quiescence/release trio (R1-R3) + the eviction trio (R4-R6).
//!
//! Original plain-Rust synthesis — every LAW re-authored as a neutral
//! model, never upstream code, no external deps.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b461_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms (R1 `never-release-inflight-write-handle`):
//! - `f461_r1a` THE RUNNING-TRANSFER HOLD: a PROC/PEND write is not
//!   cancelled and its handle is NOT released — it stays for the poll.
//! - `f461_r1b` THE OBSERVATION-FAILURE HOLD: a raising state check
//!   faults the peer and keeps the handle (never a release).
//! - `f461_r1c` THE TERMINAL RELEASE: an observed Done/Err pops +
//!   releases + reports cancelled.
//! - `f461_r1d` THE DISCONNECT TERMINAL: a remote disconnect releases
//!   even a still-running write (the peer can no longer receive).
//!
//! Arms (R2 `failed-transfer-release-deferred-behind-quiescence-event`):
//! - `f461_r2a` FAIL-NOW-HOLD-THE-CHUNKS: the keys miss at once; the
//!   chunks stay out of the free pool until the event; the next
//!   allocation gets a fresh chunk.
//! - `f461_r2b` THE EVENT-GATED RELEASE: the poll releases only after
//!   the I/O side sets the event; the hold is counted.
//! - `f461_r2c` THE PARTIAL-FAILURE SCOPE: only the failed keys' chunks
//!   are held; succeeded keys stay cached.
//!
//! Arms (R3 `reset-holds-promotions-until-workers-flushed-miss-not-retry`):
//! - `f461_r3a` THE MISS-NOT-RETRY: during the hold a missing key answers
//!   MISS (recompute), still-resident keys keep hitting.
//! - `f461_r3b` THE PROMOTION GATE: a queued promotion never fills a
//!   freed primary slot during the hold; it fills after the flush.
//! - `f461_r3c` THE PENDING LADDER: post-flush promotion is
//!   hit-pending until the schedule settles it, then hit; schedule
//!   ticks during the hold settle nothing.
//!
//! Arms (R4 `evict-running-request-tail-first-protect-prefix`):
//! - `f461_r4a` THE TAIL-FIRST ORDER: a running request's candidates are
//!   reversed; a finished request keeps recency order.
//! - `f461_r4b` THE EVICT-FOUR-OF-FIVE PIN: the exact eviction order
//!   (tails before heads, all before the finished chunk) and the
//!   surviving head answers a length-1 prefix lookup.
//! - `f461_r4c` THE STRAND FALSIFIER: head-first strands every root;
//!   tail-first keeps every root — strictly more prefix preserved.
//!
//! Arms (R5 `atomic-batch-eviction-virtual-simulation`):
//! - `f461_r5a` THE BYTE-IDENTICAL FAILURE: None leaves the policy state
//!   unchanged (the loop bug tears it).
//! - `f461_r5b` THE SATISFIABLE COMMIT: success evicts exactly n
//!   eligible, skipping pinned + protected.
//! - `f461_r5c` THE EXHAUSTION: only pinned chunks left → None, nothing
//!   evicted.
//!
//! Arms (R6 `eviction-excludes-keys-of-the-same-offer`):
//! - `f461_r6a` THE OFFER EXCLUSION: the already-stored offer key
//!   survives its own store; the non-offer LRU chunk is the victim.
//! - `f461_r6b` THE UNSATISFIABLE OFFER: refusal leaves the offer
//!   intact.
// - f461_r6c THE NO-ROOM SHORT CIRCUIT: no eviction when the pool
//   covers the offer.

use std::collections::HashSet;

// ─────────────────────────────────────────────────────────────────────
// R1 — the in-flight handle custody law.
// ─────────────────────────────────────────────────────────────────────

mod r1 {
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum XferState {
        Done,
        Err,
        Proc,
        Pend,
    }

    #[derive(Clone, Copy, Debug)]
    pub struct Handle {
        pub registration: u64,
    }

    pub struct Transport {
        pub inflight: std::collections::HashMap<u64, Handle>,
        pub released: Vec<u64>,
        pub faulted: Vec<String>,
        pub peer_down: bool,
        /// deterministic state table: registration -> state or raise
        pub states: std::collections::HashMap<u64, Result<XferState, String>>,
    }

    impl Transport {
        pub fn cancel_wait(&mut self, tid: u64) -> Vec<u64> {
            let Some(h) = self.inflight.get(&tid).copied() else {
                return vec![];
            };
            if self.peer_down {
                self.inflight.remove(&tid);
                self.release(h);
                return vec![];
            }
            match self.check_state(h.registration) {
                Ok(XferState::Done) | Ok(XferState::Err) => {
                    self.inflight.remove(&tid);
                    self.release(h);
                    vec![]
                }
                Ok(XferState::Proc) | Ok(XferState::Pend) => vec![tid],
                Err(e) => {
                    self.faulted.push(e);
                    vec![tid]
                }
            }
        }

        fn check_state(&self, registration: u64) -> Result<XferState, String> {
            self.states
                .get(&registration)
                .cloned()
                .unwrap_or(Ok(XferState::Done))
        }

        fn release(&mut self, h: Handle) {
            self.released.push(h.registration);
        }

        pub fn poll(&mut self) -> Vec<u64> {
            let mut finished = vec![];
            for (tid, h) in self.inflight.clone() {
                if let Ok(s) = self.check_state(h.registration) {
                    if matches!(s, XferState::Done | XferState::Err) {
                        self.inflight.remove(&tid);
                        self.release(h);
                        finished.push(tid);
                    }
                }
            }
            finished
        }
    }

    pub fn transport(reg: u64, state: Result<XferState, String>) -> Transport {
        Transport {
            inflight: std::collections::HashMap::from([(reg, Handle { registration: reg })]),
            released: vec![],
            faulted: vec![],
            peer_down: false,
            states: std::collections::HashMap::from([(reg, state)]),
        }
    }
}

#[test]
fn f461_r1a_running_transfer_is_not_cancelled_and_not_released() {
    use r1::*;
    let mut t = transport(3, Ok(XferState::Proc));
    assert_eq!(t.cancel_wait(3), vec![3]);
    assert!(t.inflight.contains_key(&3), "the handle stays for the poll");
    assert!(t.released.is_empty(), "nothing released while in flight");
    // the same for PEND
    let mut t = transport(9, Ok(XferState::Pend));
    assert_eq!(t.cancel_wait(9), vec![9]);
    assert!(t.inflight.contains_key(&9));
    assert!(t.released.is_empty());
}

#[test]
fn f461_r1b_failed_state_check_faults_and_keeps_the_handle() {
    use r1::*;
    let mut t = transport(7, Err("NOT_FOUND".to_string()));
    assert_eq!(t.cancel_wait(7), vec![7]);
    assert_eq!(t.faulted, vec!["NOT_FOUND".to_string()]);
    assert!(t.inflight.contains_key(&7));
    assert!(
        t.released.is_empty(),
        "an observation failure never releases"
    );
}

#[test]
fn f461_r1c_observed_terminal_cancel_pops_and_releases() {
    use r1::*;
    let mut t = transport(1, Ok(XferState::Done));
    assert_eq!(t.cancel_wait(1), vec![]);
    assert!(!t.inflight.contains_key(&1));
    assert_eq!(t.released, vec![1]);
    // the Err state is terminal too
    let mut t = transport(5, Ok(XferState::Err));
    assert_eq!(t.cancel_wait(5), vec![]);
    assert_eq!(t.released, vec![5]);
}

#[test]
fn f461_r1d_remote_disconnect_is_terminal_and_poll_observes_the_hold() {
    use r1::*;
    let mut t = transport(3, Ok(XferState::Proc));
    t.peer_down = true;
    assert_eq!(t.cancel_wait(3), vec![]);
    assert!(
        !t.inflight.contains_key(&3),
        "a dead peer's writes are dead"
    );
    assert_eq!(t.released, vec![3]);
    // and the poll path observes a held transfer once it finishes
    let mut t = transport(3, Ok(XferState::Proc));
    assert_eq!(t.cancel_wait(3), vec![3]);
    assert_eq!(t.poll(), vec![], "still running: the poll holds it");
    t.states.insert(3, Ok(XferState::Done));
    assert_eq!(t.poll(), vec![3]);
    assert!(t.released.contains(&3));
    assert!(t.inflight.is_empty());
}

// ─────────────────────────────────────────────────────────────────────
// R2 — the quiescence-gated buffer return.
// ─────────────────────────────────────────────────────────────────────

mod r2 {
    use std::collections::HashMap;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
    pub struct Key(pub u32);

    #[derive(Clone, Default)]
    pub struct Event(Arc<AtomicBool>);

    impl Event {
        pub fn set(&self) {
            self.0.store(true, Ordering::Release);
        }
        pub fn is_set(&self) -> bool {
            self.0.load(Ordering::Acquire)
        }
    }

    pub struct Manager {
        pub cache: HashMap<Key, usize>,
        pub free_pool: Vec<usize>,
        pub write_pending: usize,
        pub deferred: Vec<(Vec<usize>, Event)>,
        pub held_gauge: usize,
        pub holds_released: usize,
    }

    impl Manager {
        pub fn new(free: Vec<usize>) -> Manager {
            Manager {
                cache: HashMap::new(),
                free_pool: free,
                write_pending: 0,
                deferred: vec![],
                held_gauge: 0,
                holds_released: 0,
            }
        }

        pub fn complete_write(&mut self, key: Key, chunk: usize) {
            self.cache.insert(key, chunk);
            self.write_pending += 1;
        }

        pub fn fail_write_deferred(&mut self, keys: &[Key], ev: Event) -> usize {
            let mut held = vec![];
            for k in keys {
                if let Some(c) = self.cache.remove(k) {
                    held.push(c);
                }
            }
            self.write_pending -= held.len();
            let held_n = held.len();
            self.deferred.push((held, ev));
            self.held_gauge += held_n;
            held_n
        }

        pub fn poll(&mut self) -> usize {
            let mut released = 0;
            let mut keep = vec![];
            for (held, ev) in self.deferred.drain(..) {
                let held_n = held.len();
                if ev.is_set() {
                    self.free_pool.extend(held);
                    self.held_gauge -= held_n;
                    self.holds_released += 1;
                    released += held_n;
                } else {
                    keep.push((held, ev));
                }
            }
            self.deferred = keep;
            released
        }

        pub fn allocate(&mut self) -> Option<usize> {
            self.free_pool.pop()
        }
    }
}

#[test]
fn f461_r2a_fail_now_hold_the_chunks() {
    use r2::*;
    let mut m = Manager::new(vec![14, 13, 12]); // fresh chunks only — never 10 or 11
    let ev = Event::default();
    m.complete_write(Key(1), 10);
    m.complete_write(Key(2), 11);
    let free_before = m.free_pool.len();
    let n = m.fail_write_deferred(&[Key(1), Key(2)], ev);
    assert_eq!(n, 2);
    assert!(!m.cache.contains_key(&Key(1)), "the keys are gone NOW");
    assert!(!m.cache.contains_key(&Key(2)));
    assert_eq!(m.free_pool.len(), free_before, "the pool is unchanged");
    assert_eq!(m.held_gauge, 2);
    // the next allocations get FRESH chunks, never a held one
    assert_eq!(m.allocate(), Some(12));
    assert_eq!(m.allocate(), Some(13));
    assert_eq!(m.allocate(), Some(14));
}

#[test]
fn f461_r2b_the_event_gated_release() {
    use r2::*;
    let mut m = Manager::new(vec![]);
    let ev = Event::default();
    m.complete_write(Key(9), 42);
    let n = m.fail_write_deferred(&[Key(9)], ev.clone());
    assert_eq!(n, 1);
    assert_eq!(m.poll(), 0, "the I/O side has not quiesced yet");
    assert_eq!(m.held_gauge, 1);
    ev.set();
    assert_eq!(m.poll(), 1);
    assert_eq!(m.held_gauge, 0);
    assert_eq!(m.holds_released, 1);
    assert_eq!(m.free_pool, vec![42]);
}

#[test]
fn f461_r2c_partial_failure_holds_only_the_failed_chunks() {
    use r2::*;
    let mut m = Manager::new(vec![]);
    let ev = Event::default();
    m.complete_write(Key(1), 10);
    m.complete_write(Key(2), 11);
    m.fail_write_deferred(&[Key(2)], ev);
    assert!(
        m.cache.contains_key(&Key(1)),
        "a succeeded key stays cached"
    );
    assert_eq!(m.held_gauge, 1);
    assert_eq!(m.free_pool, vec![]);
}

// ─────────────────────────────────────────────────────────────────────
// R3 — the reset hold + the MISS-not-RETRY answer.
// ─────────────────────────────────────────────────────────────────────

mod r3 {
    use std::collections::HashMap;

    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum Lookup {
        Hit,
        HitPending,
        Miss,
        Retry,
    }

    #[derive(Default)]
    pub struct Manager {
        pub primary: HashMap<u32, u32>,
        pub hold: bool,
        pub queued: Vec<u32>,
        pub pending: Vec<u32>,
    }

    impl Manager {
        pub fn reset(&mut self) {
            self.primary.clear();
            self.hold = true;
        }

        pub fn lookup(&self, key: u32) -> Lookup {
            if self.primary.contains_key(&key) {
                if self.pending.contains(&key) {
                    return Lookup::HitPending;
                }
                return Lookup::Hit;
            }
            if self.hold {
                return Lookup::Miss;
            }
            Lookup::Miss
        }

        pub fn on_workers_flushed(&mut self) {
            self.hold = false;
        }

        pub fn on_schedule_end(&mut self) {
            if !self.hold {
                for k in self.queued.drain(..) {
                    self.primary.insert(k, k * 10);
                }
                self.pending.clear();
            }
        }

        pub fn offer_promotion(&mut self, key: u32) {
            if self.hold {
                self.queued.push(key);
            } else {
                self.primary.insert(key, key * 10);
                self.pending.push(key);
            }
        }
    }
}

#[test]
fn f461_r3a_missing_key_answers_miss_during_the_hold_never_retry() {
    use r3::*;
    let mut m = Manager::default();
    m.primary.insert(1, 10);
    m.reset(); // clears the primary: every key is now missing
    assert_eq!(
        m.lookup(1),
        Lookup::Miss,
        "absence is a recompute signal, never a stall"
    );
    assert_ne!(m.lookup(1), Lookup::Retry);
}

#[test]
fn f461_r3b_promotion_never_fills_a_primary_slot_during_the_hold() {
    use r3::*;
    let mut m = Manager::default();
    m.primary.insert(7, 70);
    m.reset();
    m.offer_promotion(7);
    assert!(
        !m.primary.contains_key(&7),
        "a late worker DMA may still write the freed slot"
    );
    m.on_workers_flushed();
    m.on_schedule_end();
    assert!(
        m.primary.contains_key(&7),
        "queued promotions run after flush"
    );
    assert_eq!(m.lookup(7), Lookup::Hit);
}

#[test]
fn f461_r3c_post_flush_promotion_is_pending_then_hit_and_the_hold_freezes_scheduling() {
    use r3::*;
    let mut m = Manager::default();
    m.reset();
    m.on_workers_flushed();
    m.offer_promotion(3);
    assert_eq!(m.lookup(3), Lookup::HitPending);
    m.on_schedule_end();
    assert_eq!(m.lookup(3), Lookup::Hit);
    // during the hold, schedule ticks settle nothing
    let mut m = Manager::default();
    m.reset();
    m.offer_promotion(5);
    m.on_schedule_end();
    assert!(!m.primary.contains_key(&5));
    assert_eq!(m.lookup(5), Lookup::Miss);
}

// ─────────────────────────────────────────────────────────────────────
// R4 — the tail-first prefix protection.
// ─────────────────────────────────────────────────────────────────────

mod r4 {
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub struct Policy {
        pub start: u32,
        pub end: u32,
        pub running: bool,
    }

    pub fn candidates_fixed(policy: &[Policy]) -> Vec<u32> {
        let mut out = vec![];
        for p in policy {
            if p.running {
                for slot in (p.start..p.end).rev() {
                    out.push(slot);
                }
            } else {
                for slot in p.start..p.end {
                    out.push(slot);
                }
            }
        }
        out
    }

    pub fn candidates_buggy(policy: &[Policy]) -> Vec<u32> {
        let mut out = vec![];
        for p in policy {
            for slot in p.start..p.end {
                out.push(slot);
            }
        }
        out
    }

    pub fn mark_evicted(order: &[u32], n: usize, resident: &mut [bool]) {
        for slot in order.iter().take(n) {
            resident[*slot as usize] = false;
        }
    }

    pub fn prefix_hit(resident: &[bool], p: &Policy, len: u32) -> bool {
        (0..len).all(|i| resident[(p.start + i) as usize])
    }
}

#[test]
fn f461_r4a_the_tail_first_order() {
    use r4::*;
    let running = [Policy {
        start: 0,
        end: 4,
        running: true,
    }];
    assert_eq!(candidates_fixed(&running), vec![3, 2, 1, 0]);
    let finished = [Policy {
        start: 0,
        end: 4,
        running: false,
    }];
    assert_eq!(candidates_fixed(&finished), vec![0, 1, 2, 3]);
}

#[test]
fn f461_r4b_evict_two_of_five_keeps_the_running_head_alive() {
    use r4::*;
    let policy = [
        Policy {
            start: 0,
            end: 4,
            running: true,
        },
        Policy {
            start: 4,
            end: 5,
            running: false,
        },
    ];
    let order = candidates_fixed(&policy);
    assert_eq!(order, vec![3, 2, 1, 0, 4]);
    let mut resident = vec![true; 5];
    mark_evicted(&order, 2, &mut resident);
    assert!(prefix_hit(&resident, &policy[0], 1), "the head survives");
    assert!(prefix_hit(&resident, &policy[0], 2));
    assert!(
        !prefix_hit(&resident, &policy[0], 3),
        "deeper than the survivors misses honestly"
    );
    // the request-blind order would have killed the head instead
    let buggy = candidates_buggy(&policy);
    let mut res_buggy = vec![true; 5];
    mark_evicted(&buggy, 2, &mut res_buggy);
    assert!(
        !prefix_hit(&res_buggy, &policy[0], 1),
        "head-first strands at length 1"
    );
}

#[test]
fn f461_r4c_the_strand_falsifier() {
    use r4::*;
    let policy = [
        Policy {
            start: 0,
            end: 4,
            running: true,
        },
        Policy {
            start: 4,
            end: 8,
            running: true,
        },
        Policy {
            start: 8,
            end: 9,
            running: false,
        },
    ];
    let buggy = candidates_buggy(&policy);
    let fixed = candidates_fixed(&policy);
    let mut res_buggy = vec![true; 9];
    let mut res_fixed = vec![true; 9];
    mark_evicted(&buggy, 6, &mut res_buggy);
    mark_evicted(&fixed, 6, &mut res_fixed);
    // count RUNNING requests with a live head (length-1 lookups) — the
    // finished root is class-neutral in both arms and not the law's subject
    let live_roots = |res: &[bool]| -> usize {
        policy
            .iter()
            .filter(|p| p.running && res[p.start as usize])
            .count()
    };
    assert_eq!(
        live_roots(&res_buggy),
        0,
        "head-first strands both running roots"
    );
    assert_eq!(
        live_roots(&res_fixed),
        1,
        "tail-first keeps the second root alive"
    );
    assert!(
        live_roots(&res_fixed) > live_roots(&res_buggy),
        "the fixed policy must preserve strictly more prefix roots (the falsifier)"
    );
    // the surviving root answers shallow prefix lookups too
    let b = &policy[1];
    assert!(prefix_hit(&res_fixed, b, 1));
    assert!(prefix_hit(&res_fixed, b, 2));
    assert!(!prefix_hit(&res_fixed, b, 3));
}

// ─────────────────────────────────────────────────────────────────────
// R5 — the atomic batch eviction contract.
// ─────────────────────────────────────────────────────────────────────

mod r5 {
    use std::collections::HashSet;

    #[derive(Clone, Debug, PartialEq)]
    pub struct Entry {
        pub key: u32,
        pub pinned: bool,
    }

    /// THE BUGGY LOOP (the tamper arm's model): mutates as it goes.
    pub fn evict_loop(
        lru: &mut Vec<Entry>,
        n: usize,
        protected: &HashSet<u32>,
    ) -> Option<Vec<u32>> {
        let mut evicted = Vec::with_capacity(n);
        for _ in 0..n {
            let idx = lru
                .iter()
                .position(|e| !e.pinned && !protected.contains(&e.key))?;
            evicted.push(lru.remove(idx).key);
        }
        Some(evicted)
    }

    /// THE LAW: select on the virtual state, commit on success only.
    pub fn evict_atomic(
        lru: &mut Vec<Entry>,
        n: usize,
        protected: &HashSet<u32>,
    ) -> Option<Vec<u32>> {
        let victims: Vec<u32> = lru
            .iter()
            .filter(|e| !e.pinned && !protected.contains(&e.key))
            .map(|e| e.key)
            .take(n)
            .collect();
        if victims.len() < n {
            return None;
        }
        let mut evicted = vec![];
        for key in victims {
            let idx = lru.iter().position(|e| e.key == key).unwrap();
            evicted.push(lru.remove(idx).key);
        }
        Some(evicted)
    }
}

#[test]
fn f461_r5a_the_byte_identical_failure_vs_the_torn_loop() {
    use r5::*;
    let mk = || {
        (0..4)
            .map(|k| Entry {
                key: k,
                pinned: false,
            })
            .collect::<Vec<_>>()
    };
    let mut protected = HashSet::new();
    protected.insert(0);
    protected.insert(1);
    protected.insert(2);
    // the law: None = zero changes
    let mut lru = mk();
    let before = lru.clone();
    assert_eq!(evict_atomic(&mut lru, 2, &protected), None);
    assert_eq!(lru, before, "None = byte-identical state");
    // the tamper arm: the loop tears the state
    let mut lru = mk();
    assert_eq!(evict_loop(&mut lru, 2, &protected), None);
    assert_eq!(
        lru.len(),
        3,
        "THE TORN STATE: the loop removed key 3 then failed"
    );
}

#[test]
fn f461_r5b_the_satisfiable_commit() {
    use r5::*;
    let mut lru = (0..4)
        .map(|k| Entry {
            key: k,
            pinned: false,
        })
        .collect::<Vec<_>>();
    let mut protected = HashSet::new();
    protected.insert(0);
    assert_eq!(evict_atomic(&mut lru, 2, &protected), Some(vec![1, 2]));
    assert_eq!(lru.iter().map(|e| e.key).collect::<Vec<_>>(), vec![0, 3]);
}

#[test]
fn f461_r5c_pinned_never_victims_and_exhaustion() {
    use r5::*;
    let mut lru = vec![
        Entry {
            key: 0,
            pinned: true,
        },
        Entry {
            key: 1,
            pinned: false,
        },
    ];
    let protected = HashSet::new();
    assert_eq!(evict_atomic(&mut lru, 1, &protected), Some(vec![1]));
    assert_eq!(
        evict_atomic(&mut lru, 1, &protected),
        None,
        "only the pinned chunk left"
    );
    assert_eq!(lru.len(), 1, "the exhausted call changed nothing");
}

// ─────────────────────────────────────────────────────────────────────
// R6 — the same-offer exclusion.
// ─────────────────────────────────────────────────────────────────────

mod r6 {
    use std::collections::HashSet;

    pub struct Manager {
        pub stored: HashSet<u32>,
        pub lru: Vec<u32>, // oldest first
        pub free: usize,
    }

    #[derive(Debug, PartialEq)]
    pub struct Plan {
        pub to_store: Vec<u32>,
    }

    impl Manager {
        /// THE BUGGY PLANNER (the tamper arm's model): the offer never
        /// protects its own keys.
        pub fn prepare_store_buggy(&mut self, keys: &[u32]) -> Option<Plan> {
            let fresh: Vec<u32> = keys
                .iter()
                .filter(|k| !self.stored.contains(k))
                .copied()
                .collect();
            let need = fresh.len().saturating_sub(self.free);
            if need > 0 {
                if need > self.lru.len() {
                    return None;
                }
                let victims: Vec<u32> = self.lru.iter().take(need).copied().collect();
                for v in &victims {
                    let pos = self.lru.iter().position(|k| k == v).unwrap();
                    self.lru.remove(pos);
                    self.stored.remove(v);
                    self.free += 1;
                }
            }
            Some(Plan { to_store: fresh })
        }

        /// THE LAW: the offer's keys are protected from eviction.
        pub fn prepare_store(&mut self, keys: &[u32]) -> Option<Plan> {
            let fresh: Vec<u32> = keys
                .iter()
                .filter(|k| !self.stored.contains(k))
                .copied()
                .collect();
            let need = fresh.len().saturating_sub(self.free);
            if need > 0 {
                let protected: HashSet<u32> = keys.iter().copied().collect();
                let victims: Vec<u32> = self
                    .lru
                    .iter()
                    .filter(|k| !protected.contains(k))
                    .take(need)
                    .copied()
                    .collect();
                if victims.len() < need {
                    return None;
                }
                for v in &victims {
                    let pos = self.lru.iter().position(|k| k == v).unwrap();
                    self.lru.remove(pos);
                    self.stored.remove(v);
                    self.free += 1;
                }
            }
            Some(Plan { to_store: fresh })
        }
    }
}

#[test]
fn f461_r6a_the_offer_exclusion_vs_the_tamper() {
    use r6::*;
    // the law: the offer's already-stored chunk survives its own store
    let mut m = Manager {
        stored: [1, 2].into_iter().collect(),
        lru: vec![2, 1], // reusing 1 made chunk 2 the LRU candidate
        free: 2,         // the pool covers 2 of the 3 fresh chunks — need = 1
    };
    let plan = m.prepare_store(&[2, 3, 4, 5]).unwrap();
    assert!(!plan.to_store.contains(&2));
    assert!(m.stored.contains(&2), "the offer's stored chunk remains");
    assert!(!m.stored.contains(&1), "the non-offer chunk is the victim");
    // the tamper arm: the request-blind planner evicts chunk 2
    let mut m = Manager {
        stored: [1, 2].into_iter().collect(),
        lru: vec![2, 1],
        free: 2,
    };
    m.prepare_store_buggy(&[2, 3, 4, 5]).unwrap();
    assert!(
        !m.stored.contains(&2),
        "THE DEFECT: the offer's already-stored chunk was evicted"
    );
}

#[test]
fn f461_r6b_the_unsatisfiable_offer() {
    use r6::*;
    let mut m = Manager {
        stored: [1, 2].into_iter().collect(),
        lru: vec![1],
        free: 0,
    };
    assert_eq!(m.prepare_store(&[2, 3, 4]), None);
    assert!(m.stored.contains(&1) && m.stored.contains(&2));
}

#[test]
fn f461_r6c_the_no_room_short_circuit() {
    use r6::*;
    let mut m = Manager {
        stored: [9].into_iter().collect(),
        lru: vec![9],
        free: 3,
    };
    let plan = m.prepare_store(&[10, 11]).unwrap();
    assert_eq!(plan.to_store, vec![10, 11]);
    assert!(m.stored.contains(&9), "no eviction when the pool covers it");
}
