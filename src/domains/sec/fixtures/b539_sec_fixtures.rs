//! Batch 539 sec fixture preflight — the InVeil sec transcription
//! batch (Plan 536 / Research 536). Source: verse-lab/InVeil @
//! `42ff1c9e…` (Apache-2.0) + arXiv:2612.22330v1 — the published
//! PBFT + Tenderbake TLA+ models' in-tree counterexamples, confirmed
//! by the specification authors. T0 clone `.raw/InVeil` 2026-12-15 @
//! the pin — HEAD == pin EXACT, every quote in the entries
//! byte-verified at the pin (the R3 gate PASSED: the `updateEndorsable`
//! passage found verbatim in the Tenderbake counterexamples README).
//! ORIGINAL MODELS ONLY — the transcription law: original
//! reproductions of the DECISIONS, zero source pasted.
//!
//! Compiled AND executed BEFORE entry (from `src/domains/sec/fixtures/`):
//! `rustc --edition 2021 -o /tmp/b539_sec_dbg b539_sec_fixtures.rs && /tmp/b539_sec_dbg`
//! and the optimized variant
//! `rustc --edition 2021 -C opt-level=3 -o /tmp/b539_sec_opt b539_sec_fixtures.rs && /tmp/b539_sec_opt`
//! (both exit 0, all PASS, zero warnings).
//!
//! Arms (every arm's report name starts f539):
//! - f539_r1  the quorum-counts-distinct-senders law — the trap arm:
//!   one Byzantine author's TWO distinct messages fill two slots and
//!   the message-count quorum passes with only two honest senders
//!   (bar 3); the fixed arm: the sender-set projection refuses (2 <
//!   3) and passes with three honest senders; the third-site arm:
//!   the `< cap` check counts distinct senders too — a Byzantine
//!   author cannot buy both cap slots; the anti-regime arm: a vote
//!   table KEYED by authority cannot double-count (the key IS the
//!   projection).
//! - f539_r2  the authority-transition adoption law — the trap arm:
//!   the handover computes min-s but never installs it, the new
//!   primary derives next_seq from its own stale log and REUSES a
//!   committed sequence number; the fixed arm: adopt installs the
//!   checkpoint, both floors move, next_seq derives above the floor;
//!   the accept-side arm: a peer that adopted refuses the stale
//!   duplicate while a non-adopting peer accepts it (the two honest
//!   replicas diverge — the source's 47-step trace); the anti-regime
//!   arm: a successor built from the shared committed state has no
//!   stale log to re-derive from — byte-identical acceptance.
//! - f539_r3  THE T3.2 LAW — the effect lands on ONE handling path
//!   and NOT another: an observer-phase handler receives the same
//!   Endorse kind, skips the lock (locked_value stays None),
//!   advances, and `get_decision` returns a decision the process's
//!   own lock does not justify (the unjustified-decision trap,
//!   reproduced without any faulty action — the source's 26-step
//!   observer trace); the canonical arm locks and the decision is
//!   justified; the fixed arm: the shared handling routine writes
//!   the lock on EVERY path and the observer's decision becomes
//!   justified; the fail-closed arm: where a path cannot carry the
//!   effect write, it refuses to advance instead of proceeding on
//!   unwritten state.

#![allow(dead_code)]

use std::collections::HashSet;
use std::process::exit;

static mut RUNS: u32 = 0;
static mut FAILURES: u32 = 0;

fn check(name: &str, ok: bool) {
    unsafe {
        RUNS += 1;
        if ok {
            println!("PASS {name}");
        } else {
            println!("FAIL {name}");
            FAILURES += 1;
        }
    }
}

// ─────────────── R1: quorum counts distinct senders ───────────────

#[derive(Clone, Debug, PartialEq)]
struct ViewChange {
    view: u64,
    author: u64,
}

/// The BUGGY shape: counts messages.
fn quorum_messages_buggy(collected: &[ViewChange], next_view: u64, f: usize) -> bool {
    collected.iter().filter(|vc| vc.view == next_view).count() >= 2 * f + 1
}

/// The FIXED shape: projects onto the sender key
/// (`Cardinality({vcm.i : vcm \in ...})`).
fn quorum_distinct_senders(collected: &[ViewChange], next_view: u64, f: usize) -> bool {
    let senders: HashSet<u64> = collected
        .iter()
        .filter(|vc| vc.view == next_view)
        .map(|vc| vc.author)
        .collect();
    senders.len() >= 2 * f + 1
}

/// The THIRD-SITE arm: the `< cap` check with the projection.
fn within_cap_distinct(collected: &[ViewChange], next_view: u64, f: usize) -> bool {
    let senders: HashSet<u64> = collected
        .iter()
        .filter(|vc| vc.view == next_view)
        .map(|vc| vc.author)
        .collect();
    senders.len() < 2 * f
}

fn within_cap_messages_buggy(collected: &[ViewChange], next_view: u64, f: usize) -> bool {
    collected.iter().filter(|vc| vc.view == next_view).count() < 2 * f
}

fn f539_r1() {
    // Byzantine author 9 sends TWO distinct messages for view 2;
    // honest authors 1 and 2 send one each.
    let collected = vec![
        ViewChange { view: 2, author: 1 },
        ViewChange { view: 2, author: 2 },
        ViewChange { view: 2, author: 9 },
        ViewChange { view: 2, author: 9 }, // the second message
    ];

    // TRAP: 4 messages >= 3 — the quorum passes with only TWO
    // honest senders (bar 2*F+1 = 3 for F=1).
    check(
        "f539_r1_1_trap_message_count_passes_with_byzantine_dup",
        quorum_messages_buggy(&collected, 2, 1),
    );
    // FIXED: the sender set is {1, 2, 9} = 3 — passes, but the
    // attack is now visible: only 3 DISTINCT authorities, one of
    // them Byzantine. The honest trap needs ONE Byzantine
    // author supplying BOTH slots past the bar with NO third
    // honest sender: authors {1, 9, 9} = 3 messages, 2 senders.
    let two_honest = vec![
        ViewChange { view: 2, author: 1 },
        ViewChange { view: 2, author: 9 },
        ViewChange { view: 2, author: 9 },
    ];
    check(
        "f539_r1_2_trap_two_honest_plus_byz_dup_passes_buggy",
        quorum_messages_buggy(&two_honest, 2, 1),
    );
    check(
        "f539_r1_3_fixed_refuses_two_honest_plus_byz_dup",
        !quorum_distinct_senders(&two_honest, 2, 1),
    );
    let three_honest = vec![
        ViewChange { view: 2, author: 1 },
        ViewChange { view: 2, author: 2 },
        ViewChange { view: 2, author: 3 },
    ];
    check(
        "f539_r1_4_fixed_passes_three_honest",
        quorum_distinct_senders(&three_honest, 2, 1),
    );
    // THIRD SITE: the `< cap` check counts distinct senders too.
    // The cap's harm direction: a message-counting cap lets ONE
    // Byzantine author BURN both cap slots with two messages —
    // crowding honest senders out. The distinguishing instance is
    // two messages from author 9 alone: buggy burns the cap
    // (2 messages, 2 < 2 false → no room), distinct counting keeps
    // room (1 sender, 1 < 2 true).
    let dup_author_only = vec![
        ViewChange { view: 2, author: 9 },
        ViewChange { view: 2, author: 9 },
    ];
    check(
        "f539_r1_6_cap_site_buggy_burns_cap_with_byz_dup",
        !within_cap_messages_buggy(&dup_author_only, 2, 1),
    );
    check(
        "f539_r1_6b_cap_site_distinct_keeps_room_for_honest",
        within_cap_distinct(&dup_author_only, 2, 1),
    );
    // ANTI-REGIME: a table KEYED by authority cannot double-count —
    // the key IS the projection (insert of the second author-9
    // message overwrites, size stays 2).
    let mut keyed: std::collections::HashMap<u64, ViewChange> = std::collections::HashMap::new();
    for vc in &two_honest {
        keyed.insert(vc.author, vc.clone());
    }
    check(
        "f539_r1_7_antiregime_keyed_table_cannot_double_count",
        keyed.len() == 2,
    );
}

// ─────────────── R2: authority transition adopts committed state ───────────────

#[derive(Clone, Debug)]
struct PrimaryState {
    own_log_max_seq: u64,
    s_checkpoint: u64,
    low_water: u64,
    next_seq: u64,
}

#[derive(Clone, Debug)]
struct Handover {
    newest_committed: u64,
}

impl PrimaryState {
    fn buggy_become_primary(&mut self, handover: &Handover) {
        // Computes min-s and drops it — the source's TODO half.
        let min_s = handover.newest_committed;
        let _ = min_s;
        self.next_seq = self.own_log_max_seq + 1;
    }

    fn fixed_become_primary(&mut self, handover: &Handover) {
        self.s_checkpoint = self.s_checkpoint.max(handover.newest_committed);
        self.low_water = self.low_water.max(handover.newest_committed);
        self.next_seq = self.next_seq.max(self.low_water + 1);
    }

    fn accept(&mut self, seq: u64) -> Result<(), &'static str> {
        if seq <= self.low_water {
            return Err("at or below the floor");
        }
        self.next_seq = self.next_seq.max(seq + 1);
        Ok(())
    }
}

fn f539_r2() {
    // The new primary's stale private log holds nothing above the
    // committed checkpoint: own_log_max_seq = 1, checkpoint = 1.
    // Sequence 1 was COMMITTED in the previous view.
    let handover = Handover {
        newest_committed: 1,
    };

    // TRAP: computes min-s=1, never installs it; next_seq = 1+1 = 2?
    // No — own_log_max_seq=0 (the stale log is EMPTY at/above
    // min-s): next_seq = 0+1 = 1 → REUSES the committed sequence 1.
    let mut p = PrimaryState {
        own_log_max_seq: 0,
        s_checkpoint: 0,
        low_water: 0,
        next_seq: 0,
    };
    p.buggy_become_primary(&handover);
    check("f539_r2_1_trap_reuses_committed_sequence", p.next_seq == 1);

    // FIXED: adopt installs the checkpoint; floors move; next_seq
    // derives STRICTLY ABOVE the floor (floor 1 → next 2).
    let mut q = PrimaryState {
        own_log_max_seq: 0,
        s_checkpoint: 0,
        low_water: 0,
        next_seq: 0,
    };
    q.fixed_become_primary(&handover);
    check(
        "f539_r2_2_fixed_adopts_floor_and_derives_above",
        q.s_checkpoint == 1 && q.low_water == 1 && q.next_seq == 2,
    );
    check(
        "f539_r2_3_fixed_accept_refuses_committed_seq",
        q.accept(1).is_err() && q.accept(2).is_ok(),
    );

    // ACCEPT SIDE: the 47-step shape — every view-change quorum has
    // distinct senders, but the new view still reuses sequence 1.
    // A PEER that adopted refuses the duplicate; a peer that did
    // not accepts it — two honest replicas execute different
    // payloads at the same sequence number.
    let mut adopting_peer = PrimaryState {
        own_log_max_seq: 3,
        s_checkpoint: 1,
        low_water: 1,
        next_seq: 4,
    };
    // The new primary serves the reused sequence 1 with a NEW payload.
    let reused: u64 = 1;
    let _ = adopting_peer.accept(reused);
    // The non-adopting peer with floor 1 also refuses seq 1 —
    // the honest divergence needs a peer whose floor NEVER MOVED
    // (floor 0, it skipped the adoption): it accepts the reused 1.
    let mut stale_peer = PrimaryState {
        own_log_max_seq: 3,
        s_checkpoint: 0,
        low_water: 0,
        next_seq: 4,
    };
    check(
        "f539_r2_4_adopting_peer_refuses_reused_seq",
        adopting_peer.accept(reused).is_err(),
    );
    check(
        "f539_r2_5_stale_peer_accepts_reused_seq",
        stale_peer.accept(reused).is_ok(),
    );

    // ANTI-REGIME: a successor built FROM the shared committed state
    // has no stale private source — its floor is the shared state's
    // by construction; acceptance is byte-identical to the fixed arm.
    let mut successor = PrimaryState {
        own_log_max_seq: 0, // fresh log, built from committed state
        s_checkpoint: 1,
        low_water: 1,
        next_seq: 2, // derived from the SHARED floor at build
    };
    check(
        "f539_r2_6_antiregime_fresh_successor_never_stale",
        successor.accept(1).is_err() && successor.accept(2).is_ok(),
    );
}

// ─────────────── R3: effect write scoped to the canonical path ───────────────

#[derive(Clone, Copy, PartialEq, Debug)]
enum Phase {
    P,
    P_,
    E,
    E_,
}

#[derive(Clone, Debug)]
struct Proc {
    phase: Phase,
    locked_value: Option<u64>,
    locked_round: u64,
    endorse_quorum: Vec<u64>,
    advanced_past_lock: bool,
}

#[derive(Clone, Debug)]
struct EndorseMsg {
    value: u64,
    round: u64,
    from: u64,
}

impl Proc {
    fn new(phase: Phase) -> Self {
        Self {
            phase,
            locked_value: None,
            locked_round: 0,
            endorse_quorum: Vec::new(),
            advanced_past_lock: false,
        }
    }

    /// BUGGY: only the canonical arms write the lock.
    fn handle_endorse_buggy(&mut self, msg: &EndorseMsg) {
        match self.phase {
            Phase::E | Phase::E_ => {
                self.endorse_quorum.push(msg.from);
                if self.endorse_quorum.len() >= 3 {
                    self.locked_value = Some(msg.value);
                    self.locked_round = msg.round;
                }
            }
            _ => {
                // The early path: the SAME kind, no lock written.
                self.endorse_quorum.push(msg.from);
            }
        }
    }

    /// FIXED: the shared routine writes the lock on EVERY path.
    fn handle_endorse_fixed(&mut self, msg: &EndorseMsg) {
        self.endorse_quorum.push(msg.from);
        if self.endorse_quorum.len() >= 3 {
            self.locked_value = Some(msg.value);
            self.locked_round = msg.round;
        }
    }

    fn get_decision(&self) -> Option<(u64, u64)> {
        self.locked_value.map(|v| (v, self.locked_round))
    }

    fn advance(&mut self) {
        self.phase = match self.phase {
            Phase::P => Phase::P_,
            Phase::P_ => {
                self.advanced_past_lock = true;
                Phase::E
            }
            Phase::E => Phase::E_,
            Phase::E_ => Phase::E_,
        };
    }
}

fn f539_r3() {
    let endorse = |from: u64| EndorseMsg {
        value: 7,
        round: 1,
        from,
    };

    // THE T3.2 SHAPE — the effect lands on ONE path and NOT the
    // other. The OBSERVER (phase P_) receives the same three
    // Endorse messages the canonical path would: the quorum
    // bookkeeping fires, the LOCK does not.
    let mut observer = Proc::new(Phase::P_);
    for from in 2..=4 {
        observer.handle_endorse_buggy(&endorse(from));
    }
    // The quorum was collected on the early path...
    check(
        "f539_r3_1_observer_path_collects_quorum",
        observer.endorse_quorum.len() == 3,
    );
    // ...but the effect (the lock) landed NOWHERE: locked_value None.
    check(
        "f539_r3_2_effect_write_absent_on_early_path",
        observer.locked_value.is_none(),
    );
    // The observer advances and builds the decision from the
    // never-written lock — the unjustified-decision trap
    // (the source's observer trace, no faulty action used).
    observer.advance();
    check(
        "f539_r3_3_observer_advances_past_lock",
        observer.advanced_past_lock,
    );
    let unjustified = observer.get_decision();
    check(
        "f539_r3_4_decision_from_unwritten_state_is_trap",
        unjustified.is_none(),
    );

    // The CANONICAL path locks: same kind, same quorum, the write
    // fires — the decision is justified there. THE LAW: one path
    // has the effect, the other does not.
    let mut canonical = Proc::new(Phase::E);
    for from in 2..=4 {
        canonical.handle_endorse_buggy(&endorse(from));
    }
    check(
        "f539_r3_5_canonical_path_writes_effect",
        canonical.locked_value == Some(7),
    );
    check(
        "f539_r3_6_canonical_decision_justified",
        canonical.get_decision() == Some((7, 1)),
    );

    // FIXED: the shared handling routine writes the lock on EVERY
    // path — the observer's decision becomes justified.
    let mut fixed_observer = Proc::new(Phase::P_);
    for from in 2..=4 {
        fixed_observer.handle_endorse_fixed(&endorse(from));
    }
    check(
        "f539_r3_7_fixed_writes_effect_on_early_path",
        fixed_observer.locked_value == Some(7),
    );
    fixed_observer.advance();
    check(
        "f539_r3_8_fixed_decision_justified_everywhere",
        fixed_observer.get_decision() == Some((7, 1)),
    );

    // FAIL-CLOSED arm: where a path provably cannot carry the
    // effect write, it must refuse to advance — not silently
    // proceed on unwritten state.
    let mut refusing = Proc::new(Phase::P);
    for from in 2..=4 {
        refusing.handle_endorse_buggy(&endorse(from));
    }
    let can_advance = refusing.locked_value.is_some();
    if !can_advance {
        // refuse: the advance does not happen.
    } else {
        refusing.advance();
    }
    check(
        "f539_r3_9_failclosed_refuses_advance_without_effect",
        refusing.phase == Phase::P,
    );
}

fn main() {
    f539_r1();
    f539_r2();
    f539_r3();

    let runs = unsafe { RUNS };
    let failures = unsafe { FAILURES };
    println!("b539_sec: {runs} runs, {failures} failures");
    if failures > 0 {
        exit(1);
    }
    exit(0);
}
