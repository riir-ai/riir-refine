//! Batch 508 sec fixture preflight — the hangup-kills-process-group
//! law (Plan 487 / Research 515, R3). Source: github.com/ddalcu/mlx-serve
//! @ `00687aaa2703aab2ca285a3a7a0182584ada8dbb` (MIT; quotes byte-verified
//! at the pin by the batch orchestrator; ORIGINAL MODELS ONLY — the
//! transcription law: original reproductions of the DECISION, zero source
//! pasted).
//!
//! Compiled AND executed BEFORE entry (from `src/domains/sec/fixtures/`):
//! `rustc --edition 2021 -o /tmp/b508_sec b508_sec_fixtures.rs && /tmp/b508_sec`
//! and the -O variant
//! `rustc --edition 2021 -O -o /tmp/b508_sec b508_sec_fixtures.rs && /tmp/b508_sec`
//! (both exit 0, all PASS, zero warnings).
//!
//! Arms (every arm's report name starts f508_r3; the source's own
//! test-blindness lesson is load-bearing — f508_r3e):
//! - f508_r3a  the plain-kill arm — a teardown that kills the shell's PID
//!   only leaves the pipe-holding grandchild alive (the leak demonstrated);
//! - f508_r3b  the group-kill arm — the double-sided setpgid models as
//!   group membership, kill(-pid) takes the shell AND the grandchild, the
//!   loser-side setpgid is a no-op (first setter wins);
//! - f508_r3c  the race-window arm — a hangup inside the fork-to-setpgid
//!   window finds the child UNTRACKED (kill(-pid) reaches nothing); the
//!   parent-side setpgid closes the window, and descendants spawned after
//!   the closure die with the next hangup;
//! - f508_r3d  the escalation arm — TERM ignored by a trapping wrapper;
//!   the bounded wait (reap + kill(-pid, 0) group-empty probe) expires
//!   and KILL follows; the group empties;
//! - f508_r3e  the test-blindness arm — a checker asserting ONLY the shell
//!   pid passes while the grandchild leaks (the planted blind test green
//!   over a leak); the both-pids checker catches it (the law).

#![allow(dead_code)]

use std::process::exit;

static mut FAILURES: u32 = 0;
static mut RUNS: u32 = 0;

fn report(name: &str, ok: bool, detail: &str) {
    unsafe {
        RUNS += 1;
        if !ok {
            FAILURES += 1;
        }
    }
    println!("{name}: {}", if ok { "ok" } else { "FAILED" });
    if !ok {
        println!("  {detail}");
    }
}

// ── the model: an in-process process registry. `pgid: None` = the process
// never joined a group of its own (neither setpgid ran); a group's members
// are every proc whose pgid matches; a signal reaches either ONE pid
// (plain kill) or EVERY member of a group (kill(-pid)). TERM kills a
// normal process; a process with ignores_term survives TERM (a wrapper
// that traps it) and falls only to KILL. `reaped` models the waitpid
// drain: a dead proc becomes reaped at the next reap pass.

#[derive(Clone, Copy)]
struct Proc {
    pid: u64,
    pgid: Option<u64>,
    alive: bool,
    ignores_term: bool,
    reaped: bool,
}

struct Registry {
    procs: Vec<Proc>,
    next_pid: u64,
}

impl Registry {
    fn new() -> Self {
        Self {
            procs: Vec::new(),
            next_pid: 1000,
        }
    }

    /// A spawn with NO group discipline (the naive harness): pgid None.
    fn spawn_ungrouped(&mut self, ignores_term: bool) -> u64 {
        let pid = self.next_pid;
        self.next_pid += 1;
        self.procs.push(Proc {
            pid,
            pgid: None,
            alive: true,
            ignores_term,
            reaped: false,
        });
        pid
    }

    /// The CHILD's fork arm: setpgid(0, 0) — its own new group.
    fn spawn_self_setpgid(&mut self, ignores_term: bool) -> u64 {
        let pid = self.next_pid;
        self.next_pid += 1;
        self.procs.push(Proc {
            pid,
            pgid: Some(pid),
            alive: true,
            ignores_term,
            reaped: false,
        });
        pid
    }

    /// The PARENT's arm right after the fork: setpgid(pid, pid). Wins the
    /// race only when the child's own call has not landed (first setter
    /// wins; the loser's call fails harmlessly).
    fn parent_setpgid(&mut self, pid: u64) {
        if let Some(p) = self
            .procs
            .iter_mut()
            .find(|p| p.pid == pid && p.pgid.is_none())
        {
            p.pgid = Some(p.pid);
        }
    }

    /// A descendant inherits the parent's group (fork keeps the pgid).
    fn spawn_descendant(&mut self, parent: u64, ignores_term: bool) -> u64 {
        let pgid = self
            .procs
            .iter()
            .find(|p| p.pid == parent)
            .and_then(|p| p.pgid);
        let pid = self.next_pid;
        self.next_pid += 1;
        self.procs.push(Proc {
            pid,
            pgid,
            alive: true,
            ignores_term,
            reaped: false,
        });
        pid
    }

    /// Plain kill: ONE pid, one signal — the tree is unseen.
    fn kill_pid(&mut self, pid: u64, sig_kill: bool) {
        if let Some(p) = self.procs.iter_mut().find(|p| p.pid == pid && p.alive) {
            if sig_kill || !p.ignores_term {
                p.alive = false;
            }
        }
    }

    /// kill(-pgid): EVERY member of the group gets the signal.
    fn kill_group(&mut self, leader: u64, sig_kill: bool) {
        let pgid = match self
            .procs
            .iter()
            .find(|p| p.pid == leader)
            .and_then(|p| p.pgid)
        {
            Some(g) => g,
            None => return, // no group: the negated-pid call reaches nothing
        };
        let targets: Vec<u64> = self
            .procs
            .iter()
            .filter(|p| p.pgid == Some(pgid) && p.alive)
            .map(|p| p.pid)
            .collect();
        for pid in targets {
            self.kill_pid(pid, sig_kill);
        }
    }

    /// The teardown's group-kill resolve: finds the leader's group and
    /// kills it; returns false when the leader is UNTRACKED (kill(-pid)
    /// would fail — the fork-to-setpgid race window).
    fn try_kill_group(&mut self, leader: u64, sig_kill: bool) -> bool {
        match self
            .procs
            .iter()
            .find(|p| p.pid == leader)
            .and_then(|p| p.pgid)
        {
            Some(pgid) => {
                self.kill_group(pgid, sig_kill);
                true
            }
            None => false,
        }
    }

    /// kill(-pgid, 0): the group-empty liveness probe (no signal).
    fn group_empty(&self, leader: u64) -> bool {
        let pgid = match self
            .procs
            .iter()
            .find(|p| p.pid == leader)
            .and_then(|p| p.pgid)
        {
            Some(g) => g,
            None => return false,
        };
        !self.procs.iter().any(|p| p.pgid == Some(pgid) && p.alive)
    }

    /// The waitpid drain: dead procs become reaped at the next pass.
    fn reap_all(&mut self) {
        for p in self.procs.iter_mut() {
            if !p.alive {
                p.reaped = true;
            }
        }
    }

    fn alive(&self, pid: u64) -> bool {
        self.procs.iter().any(|p| p.pid == pid && p.alive)
    }

    fn reaped(&self, pid: u64) -> bool {
        self.procs.iter().any(|p| p.pid == pid && p.reaped)
    }

    fn pgid_of(&self, pid: u64) -> Option<u64> {
        self.procs
            .iter()
            .find(|p| p.pid == pid)
            .and_then(|p| p.pgid)
    }
}

fn main() {
    // ── f508_r3a: the plain-kill arm — the hangup kills the shell's PID
    // only; the pipe-holding grandchild survives (the leak demonstrated).
    {
        let mut r = Registry::new();
        let _harness = r.spawn_ungrouped(false);
        let shell = r.spawn_ungrouped(false); // the naive spawn: no setpgid anywhere
        let grandchild = r.spawn_descendant(shell, false); // sleep 60, holds the pipes

        r.kill_pid(shell, false); // the hangup: kill the shell, only the shell

        let shell_dead = !r.alive(shell);
        let grandchild_leaked = r.alive(grandchild);
        report(
            "f508_r3a the plain kill takes the shell only; the pipe-holding grandchild leaks",
            shell_dead && grandchild_leaked,
            "the pid-only kill did not demonstrate the leak (the model is broken)",
        );
    }

    // ── f508_r3b: the group-kill arm — the double-sided setpgid models as
    // group membership; kill(-pid) takes the shell AND the grandchild; the
    // loser-side setpgid is a no-op (first setter wins).
    {
        let mut r = Registry::new();
        let shell = r.spawn_self_setpgid(false); // the child's fork arm: setpgid(0, 0)
        let before = r.pgid_of(shell);
        r.parent_setpgid(shell); // the parent's arm right after the fork
        let loser_noop = r.pgid_of(shell) == before; // the child won: unchanged
        let grandchild = r.spawn_descendant(shell, false); // inherits the group
        let same_group = r.pgid_of(grandchild) == before;

        r.kill_group(shell, false); // the hangup: TERM to the whole group
        r.reap_all();

        let swept = !r.alive(shell) && !r.alive(grandchild) && r.group_empty(shell);
        report(
            "f508_r3b the double-sided setpgid + kill(-pid) takes the shell AND the grandchild",
            loser_noop && same_group && swept,
            "the group kill missed a member, or the loser-side setpgid changed the group",
        );
    }

    // ── f508_r3c: the race-window arm — a hangup inside the
    // fork-to-setpgid window finds the child UNTRACKED (kill(-pid)
    // reaches nothing); the parent-side setpgid closes the window, and
    // descendants spawned after the closure die with the next hangup.
    {
        let mut r = Registry::new();
        let shell = r.spawn_ungrouped(false); // fork returned; the child's setpgid(0, 0) is still in flight

        // phase 1: the hangup fires INSIDE the window — the group kill
        // finds no group, the child is untracked, it survives.
        let window_reached = r.try_kill_group(shell, false);
        let window_leaked = !window_reached && r.alive(shell);

        // phase 2: the parent-side setpgid lands — the window closes. The
        // SAME hangup now finds the group and kills the shell.
        r.parent_setpgid(shell);
        let closed_reached = r.try_kill_group(shell, false);
        let window_closed = closed_reached && !r.alive(shell);

        // phase 3: descendants spawned AFTER the closure inherit the group
        // and die with the next hangup — the closure protects them too.
        let grandchild = r.spawn_descendant(shell, false);
        let late_reached = r.try_kill_group(shell, false);
        let descendants_covered = late_reached && !r.alive(grandchild) && r.group_empty(shell);

        report(
            "f508_r3c the parent-side setpgid closes the fork-to-setpgid race window",
            window_leaked && window_closed && descendants_covered,
            "the window did not leak, or the parent-side setpgid did not close it",
        );
    }

    // ── f508_r3d: the escalation arm — TERM ignored by a trapping
    // wrapper; the bounded wait (reap + kill(-pid, 0) group-empty probe)
    // expires and KILL follows; the group empties.
    {
        let mut r = Registry::new();
        let shell = r.spawn_self_setpgid(true); // a wrapper that TRAPS TERM
        let grandchild = r.spawn_descendant(shell, false); // a normal child
        let pgid = shell; // the group id == the leader's pid

        r.kill_group(pgid, false); // TERM to the group
        // TERM killed the normal grandchild; the trapping shell survived.
        let term_insufficient = r.alive(shell) && !r.alive(grandchild);
        r.reap_all();
        // the grandchild reaped while the ignoring shell was not
        let drain_honest = r.reaped(grandchild) && !r.reaped(shell);

        // the bounded wait: the 500 ms class at ~20 ms steps, modelled
        // as ticks — reap + kill(-pid, 0) group-empty probe per step.
        const WAIT_BOUND_TICKS: u32 = 25;
        let mut ticks = 0;
        while ticks < WAIT_BOUND_TICKS {
            if r.group_empty(pgid) {
                break;
            }
            ticks += 1; // one 20 ms step; the shell still holds
        }
        let bound_expired = ticks == WAIT_BOUND_TICKS && !r.group_empty(pgid);

        r.kill_group(pgid, true); // KILL to the group
        r.reap_all();
        let kill_emptied = r.group_empty(pgid) && !r.alive(shell) && !r.alive(grandchild);
        let shell_reaped = r.reaped(shell);

        report(
            "f508_r3d TERM ignored falls to KILL after the bounded wait; the group empties",
            term_insufficient && drain_honest && bound_expired && kill_emptied && shell_reaped,
            "the escalation ladder did not empty the group inside the bound",
        );
    }

    // ── f508_r3e: the test-blindness arm — a checker asserting ONLY the
    // shell pid passes while the grandchild leaks (the planted blind test
    // green over a leak); the both-pids checker catches it (the law —
    // the source's own regression lesson, vz_agent.zig:975-995).
    {
        let mut r = Registry::new();
        let _harness = r.spawn_ungrouped(false);
        let shell = r.spawn_ungrouped(false); // the naive spawn: no group
        let grandchild = r.spawn_descendant(shell, false); // sleep 60, holds the pipes
        r.kill_pid(shell, true); // the plain teardown, KILL for certainty

        // the BLIND checker asserts only the shell: it PASSES...
        let blind_checker_passes = !r.alive(shell);
        // ...while the grandchild leaks under it.
        let blind_leaked = r.alive(grandchild);
        // the BOTH-PIDS checker (the law): catches the leak.
        let both_checker_catches = !(!r.alive(shell) && !r.alive(grandchild));

        report(
            "f508_r3e the shell-only checker is green over a leak; the both-pids checker catches it",
            blind_checker_passes && blind_leaked && both_checker_catches,
            "the blind checker did not pass over the leak, or the both-pids checker missed it",
        );
    }

    let failures = unsafe { FAILURES };
    let runs = unsafe { RUNS };
    if failures == 0 {
        println!("b508_sec fixtures: {runs}/{runs} checks green (5 arms)");
    } else {
        println!("b508_sec fixtures: {failures}/{runs} check(s) FAILED");
        exit(1);
    }
}
