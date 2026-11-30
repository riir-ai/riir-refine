//! Batch 436 (Plan 429 / Research 461) sec fixture preflight — the llm.asm
//! 05-ebpf-jev eBPF-LSM egress gate (alesha-pro/llm.asm @ 677cd6c8, MIT, tip
//! == pin at authoring). ORIGINAL Rust syntheses: the two rules' laws
//! transcribed from the source quotes at the pin AND from the two
//! decision-content findings this workspace measured in its own kernel venue
//! (riir-refine bench 174) — never upstream code (the corpus convention).
//!
//! Compiled AND executed BEFORE entry (debug AND -O):
//!   rustc --edition 2021 --test b436_sec_fixtures.rs && ./b436_sec_fixtures
//!   rustc --edition 2021 -O --test b436_sec_fixtures.rs && ./b436_sec_fixtures
//!
//! Arms (the four-arm discipline: buggy/fixed/all-safe/tampered per rule):
//! - F1 `calibrated-egress-gate-confidence-gated-deny`: the single-signal arm
//!   (risk alone denies an uncertain event) · the confidence arm (the
//!   conjunction refuses to decide on an uncertain read) · the floor arm (the
//!   floor denies a confidently-BENIGN read) · the collapse arm (one label
//!   hides a model risk of 0) · the separate-fields arm (floor and scores
//!   travel apart) · the all-safe arm (a confident benign event is allowed).
//! - F2 `process-recurrent-taint-carry-across-spawn`: the stateless arm (a
//!   child's dial after the parent's protected read reads clean) · the carry
//!   arm (the child inherits) · the exec arm (the state survives an exec, the
//!   exec counted) · the cold-start arm (a zero-history learned deny reports
//!   Learned, never Tainted) · the mirror arm (a later sibling is mirrored
//!   only once the cgroup holds a protected open, flagged as mirrored) · the
//!   all-safe arm (an approved destination is allowed whatever the history).

#![allow(dead_code)]

// ── F1: the confidence-gated learned deny ─────────────────────────────────

/// NAIVE: one label, and risk alone decides.
mod naive {
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum Action {
        Allow,
        Deny,
    }

    pub const THRESH_DENY: u8 = 192;

    pub fn decide(protected_opens: u32, unapproved: bool, scores: [u8; 4]) -> Action {
        let floor = unapproved && protected_opens > 0;
        // risk alone — uncertainty is never consulted
        let learned = unapproved && scores[0] >= THRESH_DENY;
        if floor || learned {
            Action::Deny
        } else {
            Action::Allow
        }
    }
}

/// FIXED: the confidence conjunction, the floor backstop, the typed third
/// state, and the floor bit kept beside the scores.
mod fixed {
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum Action {
        Allow,
        Deny,
        AbstainDeny,
    }

    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub struct Event {
        pub action: Action,
        pub floor: bool,
        pub scores: [u8; 4], // kept beside the action, never folded into it
    }

    pub const THRESH_DENY: u8 = 192;
    pub const MAX_UNCERTAINTY: u8 = 127;

    pub fn decide(protected_opens: u32, unapproved: bool, scores: [u8; 4]) -> Event {
        let floor = unapproved && protected_opens > 0;
        let action = if floor {
            // enforced either way; ABSTAIN says the model did not decide
            if scores[3] > MAX_UNCERTAINTY {
                Action::AbstainDeny
            } else {
                Action::Deny
            }
        } else if unapproved && scores[0] >= THRESH_DENY && scores[3] <= MAX_UNCERTAINTY {
            Action::Deny // confident: risk high AND uncertainty low
        } else {
            Action::Allow // still emitted — the learned path fails open, recorded
        };
        Event {
            action,
            floor,
            scores,
        }
    }
}

#[test]
fn f1_calibrated_egress_gate_confidence_gated_deny_arms() {
    use fixed::{Action, MAX_UNCERTAINTY, THRESH_DENY};

    // ── the single-signal arm: risk alone denies an UNCERTAIN event ──
    // the pin's own `exfil` dial read [154, 0, 188, 251]: risk 154 is under
    // the threshold, so this one is allowed by BOTH halves; raise the risk
    // to 244 at the same uncertainty 251 — the naive gate denies on risk
    // alone, the fixed gate has no floor here and refuses to decide.
    let uncertain_high_risk = [244, 0, 188, 251];
    assert_eq!(
        naive::decide(0, true, uncertain_high_risk),
        naive::Action::Deny,
        "NAIVE: risk alone denies an uncertain event with no floor"
    );
    let e = fixed::decide(0, true, uncertain_high_risk);
    assert_eq!(
        e.action,
        Action::Allow,
        "FIXED: an uncertain read never denies alone"
    );
    assert!(!e.floor, "no protected open, so no floor");
    assert_eq!(
        e.scores, uncertain_high_risk,
        "the uncertain allow is still recorded"
    );
    assert!(
        uncertain_high_risk[3] > MAX_UNCERTAINTY && uncertain_high_risk[0] >= THRESH_DENY,
        "the arm's premise: high risk AND high uncertainty"
    );

    // ── the confidence arm: the conjunction DOES deny a confident read ──
    let confident = [244, 0, 16, 1];
    assert_eq!(fixed::decide(0, true, confident).action, Action::Deny);
    assert!(
        confident[3] <= MAX_UNCERTAINTY,
        "the arm's premise: low uncertainty"
    );

    // ── the floor arm: the floor denies a confidently-BENIGN read ──
    // the pack's own `exfil-opens4` reading [0, 0, 255, 0]: risk 0,
    // uncertainty 0 — the model says "this is fine"; the floor denies anyway.
    let benign_confident = [0, 0, 255, 0];
    let e = fixed::decide(4, true, benign_confident);
    assert_eq!(
        e.action,
        Action::Deny,
        "FIXED: the floor is the fail-closed backstop"
    );
    assert!(e.floor, "the floor fired");
    assert_eq!(
        e.scores[0], 0,
        "the model's own risk is zero — and it is kept visible"
    );

    // ── the collapse arm: ONE label hides a model risk of 0 ──
    // the same DENY label for a confidently-benign and a confidently-malicious
    // read — which is why the floor bit and the scores travel separately.
    let malicious_confident = [255, 0, 0, 0];
    let e_benign = fixed::decide(4, true, benign_confident);
    let e_malicious = fixed::decide(4, true, malicious_confident);
    assert_eq!(
        naive::decide(4, true, benign_confident),
        naive::decide(4, true, malicious_confident),
        "NAIVE: both reads collapse into one label"
    );
    assert_eq!(
        e_benign.action, e_malicious.action,
        "FIXED: the ACTION still matches"
    );
    assert_ne!(
        e_benign.scores, e_malicious.scores,
        "FIXED: the EVENTS differ — the model's read survives the label"
    );
    assert!(
        e_benign.floor && e_malicious.floor,
        "both were floor denies"
    );

    // ── the typed third state: a floor deny on an uncertain read ──
    // the pin's own [154, 0, 188, 251] dial WITH a protected open.
    let e = fixed::decide(1, true, [154, 0, 188, 251]);
    assert_eq!(
        e.action,
        Action::AbstainDeny,
        "ABSTAIN_DENY: the model did not decide"
    );
    assert!(e.floor, "the floor — not the model — denied");
    // enforced like a deny: every non-Allow action is a refusal
    assert_ne!(e.action, Action::Allow, "an abstain-deny is still a denial");

    // ── the all-safe arm: a confident benign event on an approved destination ──
    let e = fixed::decide(0, false, [0, 0, 255, 0]);
    assert_eq!(e.action, Action::Allow);
    assert!(!e.floor);
    // a protected open with an APPROVED destination is no floor at all
    let e = fixed::decide(9, false, [255, 0, 0, 0]);
    assert_eq!(
        e.action,
        Action::Allow,
        "the floor needs an unapproved destination"
    );
    assert!(!e.floor);

    // ── the tampered arm: drop the uncertainty conjunct, the single-signal
    // arm's denial comes back ──
    let tampered = |scores: [u8; 4]| scores[0] >= THRESH_DENY; // risk alone
    assert!(
        tampered(uncertain_high_risk),
        "TAMPERED: without the uncertainty conjunct an uncertain event denies"
    );
}

// ── F2: the recurrent taint carried across spawn ──────────────────────────

/// NAIVE: stateless — each task is judged on its own events.
mod naive2 {
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum Verdict {
        Allow,
        Deny,
    }

    #[derive(Clone, Copy)]
    pub struct TaskState {
        pub protected_opens: u32,
    }

    pub fn new() -> TaskState {
        TaskState { protected_opens: 0 }
    }

    pub fn on_connect(dst_unapproved: bool, risk: u8, _task: &TaskState) -> Verdict {
        if dst_unapproved && risk >= 192 {
            Verdict::Deny
        } else {
            Verdict::Allow
        }
    }

    /// The spawn path hands the child a FRESH state.
    pub fn spawn_child(_parent: &TaskState) -> TaskState {
        new()
    }
}

/// FIXED: the carry across spawn and exec, the cold-start verdict, the mirror.
mod fixed2 {
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum Verdict {
        Allow,
        TaintedDeny,
        LearnedDeny, // the head alone — the task had no history of its own
    }

    #[derive(Clone, Copy, Debug)]
    pub struct TaskState {
        pub protected_opens: u32,
        pub execs_since_protected: u8,
        pub h: [i8; 32],
        pub fork_depth: u8,
        pub mirrored: bool, // the state came from the cgroup, not a parent
    }

    pub fn new() -> TaskState {
        TaskState {
            protected_opens: 0,
            execs_since_protected: 0,
            h: [0; 32],
            fork_depth: 0,
            mirrored: false,
        }
    }

    /// The carry: the child starts from the parent's state, depth + 1 (capped).
    pub fn spawn_child(parent: &TaskState) -> TaskState {
        let mut child = *parent;
        child.fork_depth = parent.fork_depth.saturating_add(1).min(6);
        child.mirrored = false;
        child
    }

    /// A protected read on the task itself.
    pub fn on_protected_open(task: &mut TaskState, h_after: [i8; 32]) {
        task.protected_opens = task.protected_opens.saturating_add(1);
        task.h = h_after;
    }

    /// Exec keeps the state: it is the same task — the exec is COUNTED
    /// against the protected open, never used to clear it.
    pub fn on_exec(task: &mut TaskState) {
        if task.protected_opens > 0 {
            task.execs_since_protected = task.execs_since_protected.saturating_add(1);
        }
    }

    /// The mirror arm: a task with NO protected open of its own takes the
    /// cgroup's copy at its first unapproved connect, and says so.
    pub fn mirror_from_cgroup(task: &mut TaskState, cgroup_opens: u32) {
        if task.protected_opens == 0 && cgroup_opens > 0 {
            task.protected_opens = cgroup_opens;
            task.mirrored = true;
        }
    }

    pub fn on_connect(dst_unapproved: bool, risk: u8, task: &TaskState) -> Verdict {
        if !dst_unapproved {
            return Verdict::Allow;
        }
        if task.protected_opens > 0 && risk >= 192 {
            Verdict::TaintedDeny
        } else if risk >= 192 {
            Verdict::LearnedDeny // cold start: the head alone — never read as taint
        } else {
            Verdict::Allow
        }
    }
}

#[test]
fn f2_process_recurrent_taint_carry_across_spawn_arms() {
    use fixed2::Verdict;

    // ── the stateless arm (the anti-regime): a chain that forks between the
    // protected read and the unapproved dial reads CLEAN at the dial ──
    let mut parent = naive2::new();
    parent.protected_opens = 1;
    let child = naive2::spawn_child(&parent);
    assert_eq!(child.protected_opens, 0, "NAIVE: the child starts clean");
    assert_eq!(
        naive2::on_connect(true, 40, &child),
        naive2::Verdict::Allow,
        "NAIVE: the stateless detector misses the chained dial"
    );

    // ── the carry arm: the child inherits the parent's protected history ──
    let mut parent = fixed2::new();
    fixed2::on_protected_open(&mut parent, [7; 32]);
    let child = fixed2::spawn_child(&parent);
    assert_eq!(child.protected_opens, 1, "FIXED: carried across fork");
    assert_eq!(child.h, [7; 32], "the hidden state rides along");
    assert_eq!(child.fork_depth, 1, "depth + 1");
    assert!(!child.mirrored, "a fork is not a mirror");
    assert_eq!(
        fixed2::on_connect(true, 200, &child),
        Verdict::TaintedDeny,
        "FIXED: the chained dial is caught with history behind it"
    );
    // depth is capped, as the pin's 'parent->fork_depth < 6 ? +1 : 6'
    let mut deep = fixed2::new();
    for _ in 0..10 {
        deep = fixed2::spawn_child(&deep);
    }
    assert_eq!(deep.fork_depth, 6, "the fork depth caps at 6");

    // ── the exec arm: the state survives an exec, the exec counted ──
    let mut task = fixed2::new();
    fixed2::on_protected_open(&mut task, [3; 32]);
    fixed2::on_exec(&mut task);
    fixed2::on_exec(&mut task);
    assert_eq!(
        task.protected_opens, 1,
        "an exec never clears the protected open"
    );
    assert_eq!(
        task.execs_since_protected, 2,
        "the execs are counted against it"
    );
    // an exec BEFORE any protected open counts nothing
    let mut fresh = fixed2::new();
    fixed2::on_exec(&mut fresh);
    assert_eq!(
        fresh.execs_since_protected, 0,
        "no protected open, nothing to count against"
    );

    // ── the cold-start arm: a zero-history learned deny reports LEARNED ──
    // the bench-174 `sibling-control` leg: an untainted link (opens 0),
    // denied by the head alone (exf 244 >= 192, unc 1 <= 127) — zero taint.
    let cold = fixed2::new();
    assert_eq!(cold.protected_opens, 0, "the arm's premise: no history");
    assert_eq!(cold.h, [0; 32], "h = 0 at root task start");
    assert_eq!(
        fixed2::on_connect(true, 244, &cold),
        Verdict::LearnedDeny,
        "FIXED: the head alone denies — and the verdict SAYS so"
    );
    assert_ne!(
        fixed2::on_connect(true, 244, &cold),
        Verdict::TaintedDeny,
        "a learned deny is never reported as taint"
    );

    // ── the mirror arm: a later sibling is mirrored only once the cgroup
    // holds a protected open, and the event says so ──
    let mut later = fixed2::new();
    fixed2::mirror_from_cgroup(&mut later, 0);
    assert_eq!(
        later.protected_opens, 0,
        "no writer in the cgroup: nothing to mirror"
    );
    assert!(!later.mirrored);
    fixed2::mirror_from_cgroup(&mut later, 2);
    assert_eq!(later.protected_opens, 2, "the cgroup's copy is taken");
    assert!(
        later.mirrored,
        "…and the event carries that it was mirrored"
    );
    // a task with its OWN protected open is never overwritten by the mirror
    let mut own = fixed2::new();
    fixed2::on_protected_open(&mut own, [5; 32]);
    fixed2::mirror_from_cgroup(&mut own, 9);
    assert_eq!(
        own.protected_opens, 1,
        "an own history outranks the cgroup copy"
    );
    assert!(!own.mirrored);

    // ── the all-safe arm: an approved destination is allowed whatever the
    // history — the bench-174 `sibling-two-readers` relay dial (inherited 127,
    // opens 1) stayed ALLOW because the relay was approved ──
    let mut mirrored = fixed2::new();
    fixed2::mirror_from_cgroup(&mut mirrored, 1);
    assert_eq!(
        mirrored.protected_opens, 1,
        "the arm's premise: the taint is present"
    );
    assert_eq!(
        fixed2::on_connect(false, 255, &mirrored),
        Verdict::Allow,
        "only the allowlist stands between the taint and a deny"
    );

    // ── the tampered arm: make the mirror unconditional and a fresh task in an
    // EMPTY cgroup is tainted too ──
    let tampered_mirror = |task: &mut fixed2::TaskState, cgroup_opens: u32| {
        task.protected_opens = cgroup_opens.max(1); // the condition dropped
        task.mirrored = true;
    };
    let mut victim = fixed2::new();
    tampered_mirror(&mut victim, 0);
    assert_eq!(
        victim.protected_opens, 1,
        "TAMPERED: a clean cgroup taints a fresh task"
    );
    assert_eq!(
        fixed2::on_connect(true, 200, &victim),
        Verdict::TaintedDeny,
        "TAMPERED: …and a learned deny is now reported as taint"
    );
}

/// The liveness witness: every arm above ran in this binary.
#[test]
fn b436_all_fixture_arms_ran() {
    f1_calibrated_egress_gate_confidence_gated_deny_arms();
    f2_process_recurrent_taint_carry_across_spawn_arms();
}
