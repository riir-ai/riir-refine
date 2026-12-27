//! Batch 489 — the forge v0.2.0 corpus batch (Plan 468 / Research 501).
//! TWO rules, both build-scheduling decision content, suggestion-only
//! NotBenchable-by-domain:
//!
//! - `scheduler-memory-gate-smooth-falloff-above-critical-floor`
//!   (concurrency, B) — the memory-gated job admission whose concurrency
//!   falls SMOOTHLY with available memory instead of dropping to one job at
//!   the headroom, with the forward-progress admit and the claim
//!   anti-starvation law;
//! - `power-source-build-budget-machine-shared` (concurrency, B−) — the
//!   default parallelism keyed on the power source, the interactive-user
//!   reserve, the override precedence, and one machine-shared budget.
//!
//! Source: 0xtlt/forge @ `dd88c427c389355f21372f0a737e8c94f149fd22`
//! (dual MIT OR Apache-2.0), full-depth re-clone 2026-12-11 at T0, tip ==
//! pin EXACT (the Research-501 pin is the live tip; the prior-verdict pin
//! `ea9b8a3c` → tip window is 496 commits, read at T0 per gate condition
//! 2 — its non-codegen rows recorded as OWN pool rows in Research 501,
//! never merged here). Every quote re-verified at the pin (T0b).
//!
//! Fixture: `fixtures/b489_perf_fixtures.rs` (standalone-compiled AND
//! executed at debug AND -O before entry, 8/8 both).

#![allow(dead_code)]

use crate::domains::rust_perf::PerfRule;

// ── R1: the memory gate's smooth falloff ────────────────────────────────
//
// Fixture arms: f489_r1a the cliff [14,4,1,1,1] vs falloff [14,7,4,2,1]
// tiers (an independent model reproducing the source's measured tiers);
// f489_r1b monotone / never-zero / burst-above-critical-floor; f489_r1c the
// forward-progress admit vs the deadlock shape; f489_r1d the claim
// anti-starvation (starves without, runs within window+drain with);
// f489_r1e the anti-regimes (single-slot pool, unconstrained memory — the
// two gates identical).
//
// ── R2: the power-source build budget ───────────────────────────────────
//
// Fixture arms: f489_r2a the mode table as a pure decision fn; f489_r2b the
// override precedence + the inherited-jobserver no-forward; f489_r2c the
// machine-shared pool (per-invocation budgets oversubscribe 2x).
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn b489_rules() -> Vec<PerfRule> {
    vec![
        PerfRule {
            rule_id: "scheduler-memory-gate-smooth-falloff-above-critical-floor".to_string(),
            name: "a memory-gated scheduler admitting CONCURRENT heavy jobs (compiler invocations, build steps, worker-pool tasks) must not CLIFF to one job the moment available memory dips below its safety headroom — below the headroom, admit a job while it and the running ones, each counted at its ESTIMATED peak (the live reading only shows what they use now), still fit above a critical floor (a third of the headroom); concurrency then falls smoothly with memory and reaches one only below the floor; always admit when nothing runs (forward progress — an oversized job on a small machine can never deadlock); and let a job that has waited past a starvation window CLAIM its place so later jobs count it as running and a stream of small jobs cannot keep a large one out".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r"// THE CLIFF: below the headroom, every job but the first is refused —
// a loaded machine (other apps, file cache) runs ONE compiler at a time
// even when several would fit, and nothing says why.
pub struct MemoryPolicy {
    pub budget: u64,
    pub headroom: u64,
}

impl MemoryPolicy {
    pub fn admits(&self, running: usize, reserved: u64, est: u64, available: u64) -> bool {
        if running == 0 {
            return true;
        }
        if available < self.headroom {
            return false; // the cliff
        }
        reserved + est <= self.budget
    }
}

// The waiter: polls until admitted, in arrival order of LOOKS, so small
// jobs that arrive later keep slipping into every gap a large job needs.
pub fn wait_for_memory(policy: &MemoryPolicy, est: u64, snapshot: impl Fn() -> (usize, u64, u64)) {
    loop {
        let (running, reserved, available) = snapshot();
        if policy.admits(running, reserved, est, available) {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}
".to_string(),
            fixed_code: r"use std::time::{Duration, Instant};

pub struct MemoryPolicy {
    pub budget: u64,
    pub headroom: u64,
}

/// How long a waiter waits before it claims its place.
const STARVING: Duration = Duration::from_secs(3);

impl MemoryPolicy {
    /// Below this much available memory, one job at a time.
    pub fn critical(&self) -> u64 {
        self.headroom / 3
    }

    /// Forward progress: nothing running ALWAYS admits. Above the headroom
    /// only the budget limits; below it, the running jobs count at their
    /// ESTIMATES and the new job is admitted while all of them still fit
    /// above the critical floor — the count falls smoothly with memory.
    pub fn admits(&self, running: usize, reserved: u64, est: u64, available: u64) -> bool {
        if running == 0 {
            return true;
        }
        let committed = reserved.saturating_add(est);
        if available < self.headroom
            && committed > available.saturating_sub(self.critical())
        {
            return false;
        }
        committed <= self.budget
    }
}

/// `ahead`: the estimate of the oldest live CLAIM queued before this job
/// (0 when none) — it counts as running for every later job.
pub fn wait_for_memory(
    policy: &MemoryPolicy,
    est: u64,
    snapshot: impl Fn() -> (usize, u64, u64, u64),
    claim: impl Fn(),
) {
    let since = Instant::now();
    let mut claimed = false;
    loop {
        let (running, reserved, available, ahead) = snapshot();
        let ahead = if claimed { 0 } else { ahead }; // never count yourself
        if policy.admits(running, reserved + ahead, est, available) {
            return;
        }
        if !claimed && since.elapsed() >= STARVING {
            claim(); // later jobs now count this one as running
            claimed = true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}
".to_string(),
            context_notes: Some("Grade B, suggestion-only NotBenchable-by-domain (the win is scheduler WALL-FAIRNESS on a loaded box — the dial9/136 annotation class: the axis is jobs-admitted-at-a-memory-level and starvation-freedom, both asserted deterministically by the fixture, never a microbench ratio). SOURCE (0xtlt/forge @ dd88c427c389355f21372f0a737e8c94f149fd22, MIT OR Apache-2.0, full-depth re-clone 2026-12-11, tip == pin EXACT; quotes re-verified at the pin, T0b): #1138 (63bcae27, 2026-12-10) 'fix(scheduler): lower the rustc count gradually when memory is low' — the measured motive verbatim: 'an audit on an M4 Pro (14 cores, 48 GB) measured 2.6x to 2.9x the wall time, and nothing said why'; the tiers verbatim: '512 MiB crates on 48 GiB with 24/9/6/4/2 GiB available run 14/7/4/2/1 at once, against 14/4/1/1/1'; 'Above the headroom nothing changes, so the gate never admits fewer jobs than before.' crates/forge-tool/src/scheduler.rs `MemoryPolicy::critical_bytes` (:835) doc 'Below this much available memory, one job runs at a time: a third of the headroom (5% of RAM on most machines)'; `refusal` (:852) doc :841-851 '**Forward-progress guarantee**: whenever `active_jobs == 0`, the job is admitted, so a large crate on a small machine can never deadlock' + 'The number of jobs then falls smoothly with available memory, down to one below the critical floor, instead of dropping to one at the headroom'; the headroom policy `from_snapshot` (:809-817 — max(15%, 1.5 GiB) capped at 40% of RAM); `STARVING` (:645-648, 3 s) 'How long a job waits for memory before it goes ahead of the jobs that came after it, so that small ones cannot keep a large one out'; the commit's claim law 'One that waited 3 s claims its place (a `claim` line in `mem-state.tsv`): later jobs count the oldest claim as running, so small crates cannot keep a large one out' + the self-count fix 'It now never counts its own entry, and counts only a claim that comes before its own'; the in-source pin `memory_gate_degrades_gradually_instead_of_dropping_to_one_rustc` (:3033-3049, asserts [14, 7, 4, 2, 1]). ⭐ GATE CONDITION 3 HONORED: the rule prices the ADMISSION DECISION ONLY (cliff vs falloff, the zero-jobs admit, the claim) — forge's cross-process plumbing (the mem-state.tsv table, mem.lock/mem.mark flock protocol, marker sweeps, the 750 ms lock timeout) stays OUT; it is the source's own concurrency engineering, not this law. RIDER (measurement-honesty, in-rule): the commit's 'Silence' fix — a job held back >= 1 s writes a `memwait` line and the build prints one note naming the limit that held it back (available memory vs the budget) and its knob: a throttle that never says why reads as a slow toolchain. REGIME: build schedulers / job pools / CI runners admitting CONCURRENT heavy jobs under a memory budget on a box other processes share. ANTI-REGIMES: single-job sizing (one admission decision, no concurrency curve — `prefault-admission-keyed-to-ram-headroom`, entries_05, owns it); unlimited-memory schedulers (available never dips under the headroom — the two gates are identical, fixture arm f489_r1e); hard real-time pools where a refused job must fail fast rather than wait. COMPOSE BOTH DIRECTIONS (T1 dedup re-run at landing HEAD, 3+ vocabularies — `smooth falloff|falls smoothly|critical floor|critical_bytes`, `forward progress|active_jobs == 0|never deadlock`, `anti-starv|claims its place|STARVING`, `memory gate|memory budget ... concurren|jobs`, `headroom ... job|worker|admit` — zero owner of the concurrency-falloff axis): `prefault-admission-keyed-to-ram-headroom` (entries_05) owns ONE job's sizing admission against RAM headroom — THIS owns the multi-job concurrency curve under the same headroom (the two compose: a sizing gate per job, this curve across jobs); `memory-headroom-cgroup-honest-not-host-counter` (entries_119) owns WHICH counter reads available memory (cgroup-honest, reclaimable cache credited) — THIS consumes an honest reading and decides the curve; #1138's macOS available-memory fix (free + the larger of inactive+speculative vs file-backed+purgeable, because 'a Mac with 18 GB of file cache could read 4 GB available') is that rule's axis, recorded here as its second-instance note, never re-owned; `caller-exclusive-lock-asserted-never-taken` (entries_96) is the lock-custody axis, cited only because the source's plumbing uses flock — not this law. Fixture: fixtures/b489_perf_fixtures.rs f489_r1a-r1e. Batch 489 / Plan 468 / Research 501 (verdict gate 2968a6a5 round-1 AGREE, condition 3 folded). FACE (Batch 515 / Plan 491 / Research 515, count-neutral face on scheduler-memory-gate-smooth-falloff-above-critical-floor — the KERNEL-PRESSURE FSM instance, ddalcu/mlx-serve @ 00687aa MIT, quotes byte-verified at the pin): the same smooth gate driven by the KERNEL pressure level instead of a free-memory reading — a u2 gauge (normal/warning/critical) FSM where a WORSE level re-clamps every budget immediately and easing back requires the level to hold 30 s (BETTER_HOLD_MS; critical applies at once) and is GROW-ONLY (the revise skips any budget that would shrink, because the free figure lags an unload's freed pages): 'a worse level re-clamps every budget as a load does, a better one may raise them again' (src/engines/mlx/cache/budget.zig:86-101 the doc + followMemoryPressure; the PressureGauge FSM src/host/gpu_thread/scheduler.zig:63-135), and the test sentence verbatim: 'Easing back to normal requires 30 s and is grow-only (raises 100 -> 200 MB, never shrinks 600 -> 200 MB).' (budget.zig:856 in the :837-875 pressure battery). The NEW atom this host family lacks: the idle-tenant reclaim — budgets are clamped against free memory only at load/unload, so another process taking that memory later moves nothing here and the pressure level is the ONLY signal that notices ('another app taking that memory later moves nothing here', :86-87); the idle loop parks on the gauge (1 s while high or settling, else 5 s) so an idle tenant stealing memory is re-clamped against without a poll. Compose: the host owns the concurrency curve under one reading; the face the hysteresis + monotone-easing state machine and the re-arm cadence that keeps an idle gate honest. FACE (Batch 621, Plan 612 / Research 616, count-neutral — the SLOT-DIVISION second instance, 0xtlt/forge v0.2.4 @ 8df6d5b6, #1728 db9cb54, quotes byte-verified at the pin by the research reader lanes): the same scheduler one window later adds the heavy-slot division tier beside the falloff curve — the slot-division ladder (scheduler.rs:630-634): HEAVY_SLOT_BYTES 12 GiB, a x2 peak-spike reserve on the running sum, floor 2, the 35% cliff — with the idle forward-progress admit this rule already carries. NEW rider content recorded, never re-owned: the waits-by-cause diagnostics split (the memwait audit line now names WHY a job waited), so the gate's decisions stay auditable without re-deriving them from wall time. Compose: the host owns the admission CURVE under one memory reading; the face re-instances the curve's heavy-job tier at 12 GiB granularity inside the same gate. Plan 612 / Research 616 / Batch 621.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        PerfRule {
            rule_id: "power-source-build-budget-machine-shared".to_string(),
            name: "a build tool's DEFAULT parallelism is a decision about the machine, not a constant: on battery run half the performance cores at a background QoS with one thread per job; on AC at an interactive desktop leave min(4, cores/4) cores to the user (none on 4-core hosts) for codegen-heavy builds and take every core for short front-end-only commands; in CI or a headless box/container take every core (the runtime already bounds the container); an explicit user count (flag, then the tool's env var, then the build system's own config) always wins and is never forwarded past an inherited jobserver; and the budget is ONE per machine, shared by every concurrent invocation, never per invocation".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r#"// A fixed default: every invocation takes every core, on any power
// source, and each concurrent build sizes itself as if alone.
pub fn default_jobs() -> usize {
    std::thread::available_parallelism().map_or(1, |n| n.get())
}

pub fn spawn_build(jobs_flag: Option<usize>) -> std::process::Command {
    let jobs = jobs_flag.unwrap_or_else(default_jobs);
    let mut cmd = std::process::Command::new("cargo");
    cmd.arg("build").arg("-j").arg(jobs.to_string());
    cmd // two builds at once run 2x the cores; a laptop on battery runs hot
}
"#.to_string(),
            fixed_code: r"#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Auto,
    Eco,
    Max,
}

pub struct Machine {
    pub on_battery: bool,
    pub ci: bool,
    pub headless: bool,
    pub cores: usize,
    pub perf_cores: usize,
}

pub struct Budget {
    pub jobs: usize,
    pub threads: usize,
    pub background: bool,
}

const RESERVED_CORES: usize = 4;

pub fn budget(mode: Mode, frontend_only: bool, m: &Machine) -> Budget {
    let cores = m.cores.max(1);
    let all = Budget { jobs: cores, threads: cores.min(4), background: false };
    match mode {
        Mode::Max => all,
        Mode::Auto if m.ci || (!m.on_battery && m.headless) => all,
        Mode::Auto if !m.on_battery => {
            if frontend_only {
                all
            } else {
                let keep = if cores <= 4 { 0 } else { (cores / 4).min(RESERVED_CORES) };
                let jobs = (cores - keep).max(1);
                Budget { jobs, threads: jobs.min(2), background: false }
            }
        }
        Mode::Auto | Mode::Eco => Budget {
            jobs: (m.perf_cores / 2).max(1),
            threads: 1,
            background: true, // e.g. a utility-QoS clamp on macOS
        },
    }
}

/// The user's number wins: flag, then the tool's env var, then the build
/// system's own config; never forward a count past an inherited jobserver.
pub fn jobs(flag: Option<usize>, tool_env: Option<usize>, build_cfg: Option<usize>,
            jobserver: bool, mode_jobs: usize) -> (usize, bool) {
    let (n, forward) = match (flag, tool_env, build_cfg) {
        (Some(n), _, _) => (n, false),
        (None, Some(n), _) => (n, true),
        (None, None, Some(n)) => (n, false),
        (None, None, None) => (mode_jobs, true),
    };
    (n, forward && !jobserver)
}
// …and the budget's slots live in ONE machine-wide pool every concurrent
// invocation draws from (a lock-file slot directory under the tool's home).
".to_string(),
            context_notes: Some("Grade B−, suggestion-only NotBenchable-by-domain (the axis is energy/thermal and interactive responsiveness on a shared machine — a decision table, asserted by the fixture, never a microbench ratio). SOURCE (0xtlt/forge @ dd88c427c389355f21372f0a737e8c94f149fd22, MIT OR Apache-2.0, full-depth re-clone 2026-12-11, tip == pin EXACT; quotes re-verified at the pin, T0b; the prior-verdict pool row (a) carried, confirmed live at v0.2.0): crates/forge-tool/src/power.rs module doc :1-12 — the mode table ('`eco`, or `auto` on battery | half the P-cores | 1 | utility'; '`auto` on AC (`build`/`test`, desktop or WSL) | cores − min(4, cores/4) (all cores if ≤ 4)'; '`auto` on AC (`check`/`clippy`/`doc`, desktop or WSL) | every core'; '`max`, or `auto` in CI / headless Linux (incl. containers) on AC | every core') + the override line verbatim '`-j` on the command line, `FORGE_JOBS`, `CARGO_BUILD_JOBS` and cargo's `build.jobs` replace the first' + the machine-shared line verbatim 'The machine's budget, which every `forge` build shares, is in `scheduler.rs`.'; `RESERVED_CORES = 4` (:19); `Budget::of_for` (:386-410) incl. 'Reserve up to RESERVED_CORES proportionally on larger hosts so 2-4 core desktop/WSL hosts are never throttled to -j 1' (:402-403) and the front-end note 'short bursts without heavy backend codegen' (:396); the headless-container law (:86-92) 'already have their CPU budget bounded by the container runtime/cgroups (reflected in `std::thread::available_parallelism`), so reserving cores again inside a headless container would under-use its allocation compared to Cargo'; `JobSettings::jobserver` doc (:432-433) 'Cargo is given a jobserver from outside (`make`, a build script): it ignores `-j`, with a warning'; `Jobs::choose` (:447) the precedence; `clamped` (:522) the macOS `taskpolicy -c utility` QoS clamp; battery detection per OS — IOKit power-source then `pmset -g batt` on macOS, /sys/class/power_supply on Linux (a 'Device'-scope battery such as a mouse's never counts), GetSystemPowerStatus on Windows (an unknown AC line counts as mains). The window rows #351 (2026-12-07, Windows battery + P-cores) and #593 (2026-12-08, full core budget in headless Linux containers) are THIS table's own history — read at T0, carried here, never separate rows. REGIME: build tools, test runners and job pools whose default parallelism runs on developer laptops AND CI. ANTI-REGIMES: dedicated build servers / CI (the table already takes every core there — the rule degenerates to 'use all'); an inherited jobserver (the parent owns the count — never forward); deadline-bound jobs that must finish fast on battery (the user's `max` override is the escape, and the override precedence is half the law). COMPOSE (T1 dedup re-run at landing HEAD, 3+ vocabularies — `on_battery|battery|power source|AC power`, `QoS|taskpolicy|utility quality|P-cores|p_cores`, `-j|CARGO_BUILD_JOBS|jobserver` — zero owner of a power-source admission key: every battery/AC hit in the corpus is bench PROVENANCE discipline or test-battery prose): `thermal-hysteresis-band-pacing-chunk-placement` (entries_21) owns TEMPERATURE-keyed pacing — THIS keys the job budget on the power SOURCE (sibling energy axes, compose); `memory-headroom-cgroup-honest-not-host-counter` (entries_119) owns the cpuset-honest `available_parallelism()` reading this table consumes; `scheduler-memory-gate-smooth-falloff-above-critical-floor` (this batch, R1) is the memory leg of the same machine-shared budget. Fixture: fixtures/b489_perf_fixtures.rs f489_r2a-r2c. Batch 489 / Plan 468 / Research 501 (verdict gate 2968a6a5 round-1 AGREE).".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
