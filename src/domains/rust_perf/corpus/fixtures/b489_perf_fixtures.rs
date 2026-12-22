//! Batch 489 `rust_perf` fixture preflight — the forge v0.2.0 corpus batch
//! (Plan 468 / Research 501). Source: 0xtlt/forge @
//! `dd88c427c389355f21372f0a737e8c94f149fd22` (MIT OR Apache-2.0).
//! ORIGINAL MODELS ONLY — the transcription law: original reproductions
//! of the DECISION, zero source pasted. Per verdict-gate condition 3 the
//! R1 arms price the ADMISSION DECISION ONLY — the source's cross-process
//! plumbing (the memory table file, its lock, the markers) stays OUT.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b489_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms:
//! - `f489_r1a`  the falloff curve: at fixed available-memory tiers the
//!   cliff gate admits [14, 4, 1, 1, 1] concurrent 512 MiB jobs on a
//!   48 GiB / 14-slot machine and the falloff gate [14, 7, 4, 2, 1] — the
//!   source's measured tiers reproduced by an independent model; above
//!   the headroom the two gates agree (the falloff never admits fewer).
//! - `f489_r1b`  the falloff's safety invariants: monotone in available
//!   memory, never zero, and a BURST admitted below the headroom still
//!   fits above the critical floor once every admitted job reaches its
//!   estimate.
//! - `f489_r1c`  the forward-progress admit: with zero running jobs an
//!   oversized job is admitted (the gate without it deadlocks forever).
//! - `f489_r1d`  the claim anti-starvation law: a large job behind a stream
//!   of small ones never runs without a claim; after the starvation window
//!   its claim counts as running for LATER jobs, the small ones drain, and
//!   the large job runs.
//! - `f489_r1e`  the anti-regimes: a single-slot pool (the one-job sizing
//!   axis — `entries_05`'s) and an unconstrained-memory machine see the two
//!   gates IDENTICAL — the rule has nothing to decide there.
//! - `f489_r2a`  the power-source mode table as a pure decision fn: battery
//!   → half the performance cores at background `QoS`, one thread; AC
//!   desktop build → cores minus min(4, cores/4) (all cores when ≤ 4);
//!   AC front-end-only commands → every core; CI / headless → every core;
//!   `max` → every core; `eco` == battery on any power source.
//! - `f489_r2b`  the override precedence: the command-line flag, then the
//!   tool's own env var, then cargo's build.jobs, then the mode; an
//!   inherited jobserver means the count is never forwarded.
//! - `f489_r2c`  the machine-shared budget: two concurrent builds drawing
//!   from ONE machine slot pool never exceed it, while per-invocation
//!   budgets oversubscribe the machine 2x.

#![allow(dead_code)]

// ── R1: the admission decision ──────────────────────────────────────────
mod r1 {
    pub const MIB: u64 = 1 << 20;
    pub const GIB: u64 = 1 << 30;

    #[derive(Clone, Copy, Debug)]
    pub struct Policy {
        pub budget: u64,
        pub headroom: u64,
    }

    impl Policy {
        /// Headroom = max(15% of RAM, 1.5 GiB), capped at 40% of RAM; the
        /// budget is what is left. (The model's own constants — chosen to
        /// match the source's documented policy shape.)
        pub fn for_machine(total: u64) -> Policy {
            let pct = (total / 100) * 15;
            let headroom = pct.max(1536 * MIB).min(total / 100 * 40);
            Policy {
                budget: total.saturating_sub(headroom).max(1),
                headroom,
            }
        }

        /// The critical floor: below it, one job at a time.
        pub fn critical(&self) -> u64 {
            self.headroom / 3
        }

        /// THE DEFECT: the cliff. Below the headroom every job but the
        /// forward-progress one is refused.
        pub fn cliff_admits(&self, running: usize, reserved: u64, est: u64, avail: u64) -> bool {
            if running == 0 {
                return true;
            }
            if avail < self.headroom {
                return false;
            }
            reserved + est <= self.budget
        }

        /// THE FIX: the falloff. Below the headroom a job is admitted while
        /// it and the running ones, counted at their ESTIMATED peaks, fit
        /// above the critical floor.
        pub fn falloff_admits(&self, running: usize, reserved: u64, est: u64, avail: u64) -> bool {
            if running == 0 {
                return true;
            }
            let committed = reserved.saturating_add(est);
            if avail < self.headroom && committed > avail.saturating_sub(self.critical()) {
                return false;
            }
            committed <= self.budget
        }

        /// A gate WITHOUT the forward-progress clause (the deadlock shape).
        pub fn no_progress_admits(&self, reserved: u64, est: u64) -> bool {
            reserved + est <= self.budget
        }
    }

    /// Steady state: `free` is what the machine had before the jobs; each
    /// admitted job then uses its estimate, so the live reading shrinks.
    pub fn steady(
        gate: impl Fn(usize, u64, u64, u64) -> bool,
        slots: usize,
        est: u64,
        free: u64,
    ) -> usize {
        (0..slots)
            .take_while(|&k| {
                let reserved = k as u64 * est;
                gate(k, reserved, est, free.saturating_sub(reserved))
            })
            .count()
    }

    /// Burst: jobs admitted at once, before any of them allocates.
    pub fn burst(
        gate: impl Fn(usize, u64, u64, u64) -> bool,
        slots: usize,
        est: u64,
        free: u64,
    ) -> usize {
        (0..slots)
            .take_while(|&k| gate(k, k as u64 * est, est, free))
            .count()
    }
}

#[test]
fn f489_r1a_falloff_vs_cliff_tiers() {
    use r1::*;
    let p = Policy::for_machine(48 * GIB);
    let (slots, est) = (14, 512 * MIB);
    let tiers = [24 * GIB, 9 * GIB, 6 * GIB, 4 * GIB, 2 * GIB];
    let cliff: Vec<usize> = tiers
        .iter()
        .map(|&f| steady(|k, r, e, a| p.cliff_admits(k, r, e, a), slots, est, f))
        .collect();
    let falloff: Vec<usize> = tiers
        .iter()
        .map(|&f| steady(|k, r, e, a| p.falloff_admits(k, r, e, a), slots, est, f))
        .collect();
    assert_eq!(cliff, [14, 4, 1, 1, 1], "the cliff's tiers");
    assert_eq!(falloff, [14, 7, 4, 2, 1], "the falloff's tiers");
    // Above the headroom the two gates agree; the falloff never admits
    // fewer jobs than the cliff anywhere on the sweep.
    for g in 0..=32u64 {
        let f = g * GIB;
        let c = steady(|k, r, e, a| p.cliff_admits(k, r, e, a), slots, est, f);
        let s = steady(|k, r, e, a| p.falloff_admits(k, r, e, a), slots, est, f);
        assert!(s >= c, "falloff {s} < cliff {c} at {g} GiB");
        if f >= p.headroom + slots as u64 * est {
            assert_eq!(s, c, "above the headroom the gates must agree at {g} GiB");
        }
    }
}

#[test]
fn f489_r1b_falloff_invariants() {
    use r1::*;
    let p = Policy::for_machine(48 * GIB);
    let (slots, est) = (14, 512 * MIB);
    let gate = |k, r, e, a| p.falloff_admits(k, r, e, a);
    let mut prev = 0;
    for mib in (0..=24 * 1024).step_by(256) {
        let free = mib as u64 * MIB;
        let s = steady(gate, slots, est, free);
        let b = burst(gate, slots, est, free);
        assert!(
            s >= 1 && b >= 1,
            "never zero (forward progress) at {mib} MiB"
        );
        assert!(s >= prev, "more memory never means fewer jobs ({mib} MiB)");
        prev = s;
        // A burst admitted below the headroom fits above the critical
        // floor once every admitted job reaches its estimate.
        if b > 1 && free < p.headroom {
            assert!(
                free - b as u64 * est >= p.critical(),
                "{b} jobs admitted at {mib} MiB break the critical floor"
            );
        }
    }
}

#[test]
fn f489_r1c_forward_progress_admit() {
    use r1::*;
    // A small machine and a crate whose estimate exceeds the whole budget.
    let p = Policy::for_machine(2 * GIB);
    let huge = 3 * GIB;
    assert!(
        p.falloff_admits(0, 0, huge, 64 * MIB),
        "zero running: admitted"
    );
    assert!(
        p.cliff_admits(0, 0, huge, 64 * MIB),
        "both gates carry the clause"
    );
    // Without the clause the job never fits: the build deadlocks.
    assert!(!p.no_progress_admits(0, huge), "the deadlock shape");
    // With one job running, the oversized one waits (the clause is ONLY
    // for the empty machine).
    assert!(!p.falloff_admits(1, 256 * MIB, huge, 64 * MIB));
}

mod claim {
    /// A tick-driven model of the admission queue. `budget` units; jobs
    /// carry an estimate and a duration. A waiter that has waited
    /// `starving` ticks takes a CLAIM: later jobs count it as running.
    #[derive(Clone, Copy)]
    struct Job {
        est: u64,
        left: u32,
    }

    /// Returns the tick the large job started, or None within `horizon`.
    pub fn run(claims: bool, starving: u32, horizon: u32) -> Option<u32> {
        let budget = 10u64;
        let large_est = 8u64;
        // The large job arrives into a busy machine: six small jobs are
        // already running (three finishing next tick, three the tick after).
        let mut running: Vec<Job> = (0..6)
            .map(|i| Job {
                est: 1,
                left: 2 + (i % 2),
            })
            .collect();
        let mut large_wait = 0u32;
        for tick in 0..horizon {
            running.iter_mut().for_each(|j| j.left -= 1);
            running.retain(|j| j.left > 0);
            let reserved: u64 = running.iter().map(|j| j.est).sum();
            // The large job looks first (it arrived first).
            if running.is_empty() || reserved + large_est <= budget {
                return Some(tick);
            }
            large_wait += 1;
            let claimed = claims && large_wait >= starving;
            // Three small jobs arrive every tick, each 1 unit for 2 ticks.
            for _ in 0..3 {
                let reserved: u64 = running.iter().map(|j| j.est).sum();
                let ahead = if claimed { large_est } else { 0 };
                if reserved + ahead + 1 <= budget {
                    running.push(Job { est: 1, left: 2 });
                }
            }
        }
        None
    }
}

#[test]
fn f489_r1d_claim_anti_starvation() {
    // Without claims the small stream keeps the large job out forever.
    assert_eq!(claim::run(false, 3, 500), None, "the large job starves");
    // With a claim after the starvation window, the small jobs drain and
    // the large job runs within the window plus one drain period.
    let started = claim::run(true, 3, 500).expect("the claim lets it run");
    assert!(started <= 3 + 2 + 1, "started at tick {started}");
}

#[test]
fn f489_r1e_anti_regimes() {
    use r1::*;
    let p = Policy::for_machine(48 * GIB);
    let est = 512 * MIB;
    // Single-slot pool: one job at a time either way (the sizing axis,
    // never the concurrency axis).
    for g in 0..=24u64 {
        let f = g * GIB;
        let c = steady(|k, r, e, a| p.cliff_admits(k, r, e, a), 1, est, f);
        let s = steady(|k, r, e, a| p.falloff_admits(k, r, e, a), 1, est, f);
        assert_eq!((c, s), (1, 1));
    }
    // Unconstrained memory: available never drops below the headroom, so
    // only the budget limits and the gates agree.
    let roomy = 1024 * GIB;
    let c = steady(|k, r, e, a| p.cliff_admits(k, r, e, a), 14, est, roomy);
    let s = steady(|k, r, e, a| p.falloff_admits(k, r, e, a), 14, est, roomy);
    assert_eq!(c, s);
}

// ── R2: the power-source build budget ───────────────────────────────────
mod r2 {
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Mode {
        Auto,
        Eco,
        Max,
    }

    #[derive(Clone, Copy)]
    pub struct Machine {
        pub on_battery: bool,
        pub ci: bool,
        pub headless: bool,
        pub cores: usize,
        pub perf_cores: usize,
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct Budget {
        pub jobs: usize,
        pub threads: usize,
        pub background: bool,
    }

    const RESERVED: usize = 4;

    fn all(cores: usize) -> Budget {
        Budget {
            jobs: cores,
            threads: cores.min(4),
            background: false,
        }
    }

    pub fn budget(mode: Mode, frontend_only: bool, m: Machine) -> Budget {
        let cores = m.cores.max(1);
        match mode {
            Mode::Max => all(cores),
            Mode::Auto if m.ci || (!m.on_battery && m.headless) => all(cores),
            Mode::Auto if !m.on_battery => {
                if frontend_only {
                    Budget {
                        jobs: cores,
                        threads: cores.min(4),
                        background: false,
                    }
                } else {
                    let keep = if cores <= 4 {
                        0
                    } else {
                        (cores / 4).min(RESERVED)
                    };
                    let jobs = (cores - keep).max(1);
                    Budget {
                        jobs,
                        threads: jobs.min(2),
                        background: false,
                    }
                }
            }
            Mode::Auto | Mode::Eco => Budget {
                jobs: (m.perf_cores / 2).max(1),
                threads: 1,
                background: true,
            },
        }
    }

    /// The precedence: flag, then the tool's env var, then cargo's
    /// build.jobs, then the mode. Returns (count, forward-to-cargo).
    pub fn jobs(
        flag: Option<usize>,
        tool_env: Option<usize>,
        cargo_cfg: Option<usize>,
        jobserver: bool,
        mode_jobs: usize,
    ) -> (usize, bool) {
        let (count, forward) = match (flag, tool_env, cargo_cfg) {
            (Some(n), _, _) => (n, false), // cargo reads its own flag
            (None, Some(n), _) => (n, true),
            (None, None, Some(n)) => (n, false), // cargo reads its own config
            (None, None, None) => (mode_jobs, true),
        };
        (count, forward && !jobserver)
    }

    /// Concurrent builds drawing from one budget: total running jobs.
    pub fn concurrent_running(
        builds: usize,
        per_build: usize,
        shared_pool: Option<usize>,
    ) -> usize {
        let want = builds * per_build;
        match shared_pool {
            Some(pool) => want.min(pool),
            None => want,
        }
    }
}

#[test]
fn f489_r2a_mode_table() {
    use r2::*;
    let laptop = Machine {
        on_battery: false,
        ci: false,
        headless: false,
        cores: 14,
        perf_cores: 10,
    };
    let battery = Machine {
        on_battery: true,
        ..laptop
    };
    // Battery: half the performance cores, background QoS, one thread.
    assert_eq!(
        budget(Mode::Auto, false, battery),
        Budget {
            jobs: 5,
            threads: 1,
            background: true
        }
    );
    // Eco == battery on any power source.
    assert_eq!(
        budget(Mode::Eco, false, laptop),
        budget(Mode::Auto, false, battery)
    );
    // AC desktop build: 14 - min(4, 14/4 = 3) = 11.
    assert_eq!(budget(Mode::Auto, false, laptop).jobs, 11);
    // A 4-core desktop is never throttled.
    let small = Machine {
        cores: 4,
        perf_cores: 4,
        ..laptop
    };
    assert_eq!(budget(Mode::Auto, false, small).jobs, 4);
    // AC front-end-only command: every core.
    assert_eq!(budget(Mode::Auto, true, laptop).jobs, 14);
    // CI and headless: every core; max: every core even on battery.
    let ci = Machine { ci: true, ..laptop };
    let server = Machine {
        headless: true,
        cores: 32,
        perf_cores: 32,
        ..laptop
    };
    assert_eq!(budget(Mode::Auto, false, ci).jobs, 14);
    assert_eq!(budget(Mode::Auto, false, server).jobs, 32);
    assert_eq!(
        budget(Mode::Max, false, battery),
        Budget {
            jobs: 14,
            threads: 4,
            background: false
        }
    );
    // A one-P-core battery box still gets one job (never zero).
    let tiny = Machine {
        on_battery: true,
        cores: 2,
        perf_cores: 1,
        ..laptop
    };
    assert_eq!(budget(Mode::Auto, false, tiny).jobs, 1);
}

#[test]
fn f489_r2b_override_precedence() {
    use r2::*;
    assert_eq!(jobs(Some(3), Some(6), Some(9), false, 5), (3, false));
    assert_eq!(jobs(None, Some(6), Some(9), false, 5), (6, true));
    assert_eq!(jobs(None, None, Some(9), false, 5), (9, false));
    assert_eq!(jobs(None, None, None, false, 5), (5, true));
    // An inherited jobserver: cargo ignores -j, so never forward it.
    assert_eq!(jobs(None, Some(6), None, true, 5), (6, false));
    assert_eq!(jobs(None, None, None, true, 5), (5, false));
}

#[test]
fn f489_r2c_machine_shared_budget() {
    use r2::*;
    let per_build = 11;
    // Two concurrent builds with per-invocation budgets oversubscribe the
    // 14-core machine (22 jobs); one machine pool caps them at 14.
    assert_eq!(concurrent_running(2, per_build, None), 22);
    assert_eq!(concurrent_running(2, per_build, Some(14)), 14);
    assert!(concurrent_running(3, per_build, Some(14)) <= 14);
}
