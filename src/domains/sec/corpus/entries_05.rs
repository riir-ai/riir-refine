//! Entries slice 05 — appended batches past the monolith split (the
//! `entries_04` header's append-to-LAST-slice rule; this file is the new
//! last slice). First entry: Batch 508's sec half — one rule (R3), the
//! mlx-serve v26.12.3 delta (Plan 487 / Research 515).

use crate::domains::sec::{SecFamily, SecRule};

/// Data table, not logic — grows with distillation batches.
#[allow(clippy::too_many_lines)]
pub(super) fn entries() -> Vec<SecRule> {
    vec![

        // ══ hangup-kills-process-group-not-only-shell (ProcessState; suggest-only; Batch 508) ══
        SecRule {
            rule_id: "hangup-kills-process-group-not-only-shell".to_string(),
            sec_concept: "a harness that hangs up a spawned shell — session end, timeout, teardown — must kill the WHOLE PROCESS GROUP (the negated-pid call `kill(-pid)`), never only the shell's pid: pipe-holding grandchildren survive a plain kill(shell) and LEAK — they inherit the harness's stdout/stderr/stdin and hold them open past the teardown (the classic `sleep 60` straggler keeping a log pipe, a CI lane or a PTY alive after the session ended). THE GROUP IS ESTABLISHED DOUBLE-SIDED: the child calls setpgid(0, 0) in its own fork arm AND the parent calls setpgid(pid, pid) immediately after the fork — the RACE-WINDOW arm: a hangup landing between fork and the child's own setpgid would otherwise find no group; the parent-side call is what closes the window (first setter wins, the loser's call fails harmlessly — both sides attempting IS the discipline). THE KILL ESCALATES: TERM to the group, then a BOUNDED wait (500 ms class, polled in ~20 ms steps) that reaps and probes the group empty (`kill(-pid, 0)` — signal 0 is a liveness probe, nothing delivered), then KILL to the group when the bound expires — TERM alone never empties a group whose wrapper traps it. THE SOURCE (ddalcu/mlx-serve @ `00687aaa2703aab2ca285a3a7a0182584ada8dbb`, MIT; src/host/sandbox/vz_agent.zig, quotes byte-verified at the pin by the batch orchestrator): :424 verbatim — `_ = c.setpgid(0, 0); // its own group, which a hangup kills whole (killChild)` + :434 verbatim — `_ = c.setpgid(pid, pid); // also here, so a hangup right after the fork finds the group` + killChild :359-369 verbatim — `_ = c.kill(-pid, SIGTERM);` then the bounded wait `while (waited_us < 500_000) : (waited_us += 20_000) { if (c.waitpid(pid, &status, WNOHANG) != 0 and c.kill(-pid, 0) != 0) return; _ = c.usleep(20_000); }` then `_ = c.kill(-pid, SIGKILL);` — reap + group-empty probe inside the bound, KILL past it. THE RUST FIX-SPACE (the source names the posture itself — 'the bounded::output process-group posture is the house fix'): `std::process` has NO group kill; the portable fix is libc setpgid + kill(-pid) over the libc/nix crates, or `std::os::unix::process::CommandExt::process_group` (nightly-only — disclose the instability, never let it be the only path). THE TEST-BLINDNESS LESSON (load-bearing, carried): the source's grandchild test (vz_agent.zig:975-995) asserts BOTH the shell pid AND the grandchild are gone within 2 s (`while ((c.kill(pid, 0) == 0 or c.kill(grandchild, 0) == 0) and waited_us < 2_000_000)` then both expect non-zero from kill) — the OLD test checked only the shell pid and PASSED while leaking `sleep 60`; any fixture or regression test for this class asserts the GRANDCHILD, never only the direct child. REGIME: any harness/orchestrator that spawns shells or shell wrappers with children of their own and tears them down on hangup/timeout/session end — agent harnesses, job runners, PTY session owners, CI lane runners, dev-server supervisors. ANTI-REGIMES: the child is known childless (a direct exec, no shell wrapper — plain kill + waitpid is complete, the group adds nothing); a cgroup/namespace teardown already sweeps descendants (the sweep is delegated — systemd-run, container teardown, a sandbox with its own reaper); group isolation is NOT established (the child still shares the harness's own group — killing the group would take the harness and its co-tenants down; the double-sided setpgid is the PRECONDITION that makes the group kill safe, never an afterthought). ⛔ ADJUDICATIONS (both directions, re-grepped at landing HEAD): the Tsuki FACE (sec entries_02, the atlas pair, Batch 490 / Plan 469 / Research 502, count-neutral) — Direction 1: the face NAMES this atom unowned — 'the kill hits the DIRECT child only — pipe-holding grandchildren keep read_to_end and can hang the join past the deadline (no process-group kill, the bounded::output process-group posture is the house fix)' — THIS rule IS that house fix as a standing law; the face stays count-neutral on its host, its text unchanged, the atom moves from cited-gap to owned here (cite both directions, never merge). Direction 2: THIS composes with the face's host — the atlas verifier's bounded-drain exchange is the IO half of a spawned-child teardown, the group kill the PROCESS half; a harness that does both drains the pipes AND sweeps the group. `child-exchange-concurrent-bounded-drain` (rust_perf entries_90, B373, io) — Direction 1 COMPOSE: its kill-on-first-pipe-failure + Drop guard kill+wait hits the DIRECT child; on a shell with descendants that law alone leaves the grandchildren holding the pipes — THIS supplies the group sweep the drain law's single kill lacks. Direction 2 DISTINCT AXIS: the drain law owns the exchange's deadlock/OOM (who reads, how much); THIS owns descendant survival past teardown — compose on a harness that does both, never merge. `agent-child-unsandboxed-account-authority` (B393, sec InputValidation) — owns the FENCE axis (what the child is GRANTED at spawn: scope, egress, scratch); THIS owns the TEARDOWN axis (what dies when the session ends) — compose on an agent harness: the fence scopes the child's reach, the group kill sweeps what the child spawned when the harness hangs up. `deletion-fence-cache-commit-gate` + family (B474) — UNRELATED (a cache-COMMIT fence over deletable identities, not process teardown; the family name merely shares teardown-adjacent vocabulary). Adjacent-cited, not adjudicated: rust_perf entries_132 `shutdown-stops-driver-thread-before-tearing-driven-resources` owns THREAD/resource teardown ORDER (stop the driver before destroying what it drives) — the descendant sweep is process-tree membership, a different mechanism. DEDUP (live greps 2026-12-13, 3+ vocabularies `setpgid|killpg|process.group|hangup|SIGHUP|negated pid|kill(-pid` across all domains — sec + rust_perf + kernel_opt + shader_perf + ane + rustc_errors): ZERO owners — the only hits are the count-web pin comments (not rules) and the Tsuki face's own cite above. Detector: none at landing (the spawn-shape + teardown-path reach is a control-flow/runtime fact a parse-only pass cannot bind; vocabulary-gated, deferred). Suggest-only: the escalation window, the wait bound and whether the child is group-isolated are the harness's contract. Fixture: `fixtures/b508_sec_fixtures.rs` f508_r3a-f508_r3e (the plain-kill arm — the pipe-holding grandchild survives a pid-only kill, the leak demonstrated; the group-kill arm — double-sided setpgid modelled as group membership, kill(-pid) takes shell AND grandchild, the loser-side setpgid a no-op; the race-window arm — a hangup inside the fork-to-setpgid window finds the child UNTRACKED, the parent-side call closes it, descendants spawned after the closure die with the next hangup; the escalation arm — TERM ignored by a trapping wrapper, the bounded wait expires, KILL empties the group, the dead grandchild reaped while the ignoring shell was not; the test-blindness arm — a shell-only checker passes over the leak, the both-pids checker catches it, the source's own lesson). Plan 487 / Research 515 (the mlx-serve v26.12.3 delta — ddalcu/mlx-serve @ 00687aaa2703aab2ca285a3a7a0182584ada8dbb, MIT; the fixture is an original synthesis, standalone-compiled AND executed before entry). Batch 508. FACE (Batch 552, Plan 535 / Research 535 — the pid-recycle arm, count-neutral, face-only per the verdict gate): defilantech/metal-virtio @ `39d1bfc6` (Apache-2.0; T0 clone HEAD == pin EXACT 2026-12-17, quotes byte-verified at the pin) — ExecutorProcess.swift:47-49 verbatim: \"Collecting the process: every waitpid and kill goes through `reapLock`, and kill only runs while the process has not been collected, so it can never reach a recycled pid\" + :329 `if exitStatus == nil { kill(pid, SIGKILL) }  // not collected yet: pid is still this process` — the lifetime-ORDERING arm this rule's group semantics do NOT own: the kill is serialized against reap under one lock and gated on the un-collected state, so a SIGKILL can never land on a pid the OS already handed to a new process. FACE ONLY (the verdict gate's call): Rust std's `Child::kill`/`wait` already block the recycled-pid race inside std — a standalone rule would grade thin; this note records the source's explicit two-part discipline (lock + uncollected gate) for harnesses that drop BELOW std (raw pid FFI, spawn bridges). Compose with the group law: the negated-pid kill for the TREE, the reapLock+exitStatus gate for the PID. Plan 535 / Research 535 / Batch 552. FACE (Batch 621, Plan 612 / Research 616, count-neutral — the SUSPENDED JOB-OBJECT instance, the Windows plane, 0xtlt/forge v0.2.4 @ 8df6d5b6, #1670 7cc2bd0, quotes byte-verified at the pin by the research reader lanes): the teardown law's second OS — a Job Object with kill-on-close assigned while the child is STILL SUSPENDED (the tree captured before its first instruction), and a child created DURING termination can join the job late (child_job.rs:122) and is still swept; the PID-reuse identity guard verbatim (child_job.rs:174) 'A PID could have been reused. Never wait on an unrelated process.'; demote-by-step-kind — shared linker servers are RELEASED from the kill set (a pooled server outliving the build is a feature, not a leak). ADJUDICATION: the host owns the POSIX group semantics (double-sided setpgid + kill(-pid) + the bounded escalation); the face owns the Windows Job-Object equivalence (kill-on-close as the group sweep, the suspension-window assignment, the identity guard, the demote carve-out) — the same teardown law's other OS plane, compose not merge. Plan 612 / Research 616 / Batch 621." FACE (count-neutral, the exit-path law, Batch 623 / Plan 616 / Research 620 — permalloy @ 1f2713804, MIT): the exit path must not depend on the FAILING component — the save-on-exit path runs WITHOUT the failing GPU (ByCpu loads wide without the device, state.zig:1304-1316), spoiled slots skip with the previous file kept ('What the slot holds stays as it is, whatever comes of it. Nothing may run on the GPU in the slot, and the GPU is not used: it may be failing.', :1382-1389), and 5 CONSECUTIVE GPU errors exit EX_TEMPFAIL 75 typed — reset on any good reply, only GPU errors count (api.zig:862-880, _exit at :409-414) — the process-exit lifecycle beside this rule's group-kill law.".to_string(),
            buggy_code: r#"// NAIVE: the teardown kills the shell's PID only. The shell spawned
// a grandchild (sleep 60) that inherited the harness's pipes; the
// plain kill never reaches it, so it survives the hangup holding the
// pipes open.
#![allow(dead_code)]

#[derive(Clone, Copy)]
struct Proc {
    pid: u64,
    parent: Option<u64>,
    alive: bool,
}

struct Registry {
    procs: Vec<Proc>,
}

impl Registry {
    fn spawn(&mut self, parent: Option<u64>) -> u64 {
        let pid = 1000 + self.procs.len() as u64;
        self.procs.push(Proc { pid, parent, alive: true });
        pid
    }

    fn kill_pid(&mut self, pid: u64) {
        // THE DEFECT: one pid, one signal — the process tree is unseen.
        if let Some(p) = self.procs.iter_mut().find(|p| p.pid == pid) {
            p.alive = false;
        }
    }

    fn alive(&self, pid: u64) -> bool {
        self.procs.iter().any(|p| p.pid == pid && p.alive)
    }
}

#[test]
fn a_plain_kill_leaks_the_grandchild() {
    let mut r = Registry { procs: Vec::new() };
    let _harness = r.spawn(None);
    let shell = r.spawn(None); // NO group established — neither setpgid ran
    let grandchild = r.spawn(Some(shell)); // sleep 60, holds the pipes

    r.kill_pid(shell); // the hangup: kill the shell, only the shell

    assert!(!r.alive(shell), "the shell itself died");
    assert!(r.alive(grandchild), "the grandchild leaked, pipes held open");
}
"#.to_string(),
            fixed_code: r#"// FIXED: the group is established DOUBLE-SIDED (the child's fork arm
// setpgid(0, 0) AND the parent's setpgid(pid, pid) right after the
// fork — first setter wins, the loser's call is a harmless no-op), and
// the teardown kills the GROUP: TERM -> bounded wait (reap +
// kill(-pid, 0) group-empty probe) -> KILL. The grandchild dies with
// the shell.
#![allow(dead_code)]

#[derive(Clone, Copy)]
struct Proc {
    pid: u64,
    pgid: Option<u64>, // the process group it belongs to (None = untracked)
    parent: Option<u64>,
    alive: bool,
    ignores_term: bool, // a wrapper that traps TERM until KILL
}

struct Registry {
    procs: Vec<Proc>,
}

impl Registry {
    fn spawn(&mut self, parent: Option<u64>, self_setpgid: bool) -> u64 {
        let pid = 2000 + self.procs.len() as u64;
        let pgid = if self_setpgid { Some(pid) } else { None };
        self.procs.push(Proc { pid, pgid, parent, alive: true, ignores_term: false });
        pid
    }

    // the parent's fork-window arm: setpgid(pid, pid). Fires only when
    // the child's own call has not landed — first setter wins.
    fn parent_setpgid(&mut self, pid: u64) {
        if let Some(p) = self.procs.iter_mut().find(|p| p.pid == pid && p.pgid.is_none()) {
            p.pgid = Some(p.pid);
        }
    }

    // a descendant inherits the group (fork keeps the pgid)
    fn spawn_descendant(&mut self, parent: u64) -> u64 {
        let pgid = self.procs.iter().find(|p| p.pid == parent).and_then(|p| p.pgid);
        let pid = 2000 + self.procs.len() as u64;
        self.procs.push(Proc { pid, pgid, parent: Some(parent), alive: true, ignores_term: false });
        pid
    }

    fn kill_pid(&mut self, pid: u64, kill: bool) {
        if let Some(p) = self.procs.iter_mut().find(|p| p.pid == pid && p.alive) {
            if kill || !p.ignores_term {
                p.alive = false;
            }
        }
    }

    // kill(-pgid): every member of the group gets the signal
    fn kill_group(&mut self, leader: u64, kill: bool) {
        let pgid = match self.procs.iter().find(|p| p.pid == leader).and_then(|p| p.pgid) {
            Some(g) => g,
            None => return, // kill(-pid) finds no group
        };
        let targets: Vec<u64> = self
            .procs
            .iter()
            .filter(|p| p.pgid == Some(pgid) && p.alive)
            .map(|p| p.pid)
            .collect();
        for pid in targets {
            self.kill_pid(pid, kill);
        }
    }

    // kill(-pid, 0): the group-empty liveness probe
    fn group_empty(&self, leader: u64) -> bool {
        let pgid = match self.procs.iter().find(|p| p.pid == leader).and_then(|p| p.pgid) {
            Some(g) => g,
            None => return false,
        };
        !self.procs.iter().any(|p| p.pgid == Some(pgid) && p.alive)
    }

    fn alive(&self, pid: u64) -> bool {
        self.procs.iter().any(|p| p.pid == pid && p.alive)
    }
}

#[test]
fn the_group_kill_takes_the_grandchild_with_the_shell() {
    let mut r = Registry { procs: Vec::new() };
    let _harness = r.spawn(None, false); // the harness stays OUTSIDE the group
    let shell = r.spawn(None, true); // setpgid(0, 0) in the fork arm
    r.parent_setpgid(shell); // setpgid(pid, pid): no-op — the child won the race
    let grandchild = r.spawn_descendant(shell); // sleep 60, inherits the group

    r.kill_group(shell, false); // the hangup: TERM to the whole group

    assert!(!r.alive(grandchild), "the grandchild died with the shell");
    assert!(r.group_empty(shell), "the whole group gone, not just the shell");
}
"#.to_string(),
            family: SecFamily::ProcessState,
        },
    ]
}
