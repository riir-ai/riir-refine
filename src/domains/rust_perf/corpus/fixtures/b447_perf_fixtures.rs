//! Batch 447 rust_perf fixture preflight — the codegraph kernel-transcription
//! REMAINDER (Plan 385 / Research 418, colbymchenry/codegraph @
//! `cc17b69a66adeb41eab9b4bf6d2f61e8cd311b81`, MIT; tip == pin at the claim
//! T0 re-clone 2026-12-02 — rev-list pin..HEAD = 0, NO two-pin diff owed, the
//! R3 quotes re-verified byte-exact at the same sha). Original plain-Rust
//! syntheses — the mechanisms' LAWS transcribed, never upstream code.
//! Deterministic integer-arithmetic fixtures over an injected cgroup TABLE —
//! no real /sys/fs/cgroup, no wall clock.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b447_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms (R3 `memory-headroom-cgroup-honest-not-host-counter`):
//! - f447_r3a THE CREDIT-BACK FLIP (the rule's founding measured incident):
//!   one deterministic table — max 6 GB, current 5.97 GB of which 4.0 GB is
//!   `inactive_file` — the naive `max − current` arm reads 30 MiB of
//!   headroom and DISABLES the pool; the credited arm reads 4.03 GB and
//!   runs it. The pool-disabled-vs-enabled verdict flips on the credit.
//! - f447_r3b THE V1 SENTINEL: a v1 `limit_in_bytes` at the ~2^60 no-limit
//!   sentinel refuses as UNCONTAINED (falls through to the host arm);
//!   a real 7 GB v1 limit computes normally. Composition `min` — the
//!   cgroup headroom wins the min when it is the smaller number.
//! - f447_r3c THE CPU TERM: the host-count arm (8 cores) sizes 6 workers;
//!   the affinity-honest arm (2-CPU cpuset) sizes 2 — the same law the
//!   source's §7a.1 incident demonstrates (six ~1GB workers OOM-killed a
//!   7GB container); the floor-at-2 and cap-at-MAX clamp arms.
//!
//! NotBenchable-by-domain: the fixture is COUNTED, never timed — no timing
//! claim exists or is asserted.

use std::collections::BTreeMap;

/// Deterministic cgroup table — the fixture's fake /sys/fs/cgroup.
#[derive(Default, Clone)]
struct Cgroup {
    files: BTreeMap<&'static str, &'static str>,
}

impl Cgroup {
    fn v1(limit: Option<u64>, usage_gib: u64, inactive_file_gib: u64) -> Self {
        let limit_row = match limit {
            Some(b) => format!("{b}\n"),
            None => format!("{}\n", 1u64 << 62), // the ~2^60-class no-limit sentinel
        };
        Self {
            files: BTreeMap::from([
                (
                    "/sys/fs/cgroup/memory/memory.limit_in_bytes",
                    Box::leak(limit_row.into_boxed_str()) as &'static str,
                ),
                (
                    "/sys/fs/cgroup/memory/memory.usage_in_bytes",
                    Box::leak(format!("{}\n", usage_gib * 1024 * 1024 * 1024).into_boxed_str()) as &'static str,
                ),
                (
                    "/sys/fs/cgroup/memory/memory.stat",
                    Box::leak(
                        format!("inactive_file {}\n", inactive_file_gib * 1024 * 1024 * 1024)
                            .into_boxed_str(),
                    ) as &'static str,
                ),
            ]),
        }
    }

    fn read(&self, path: &str) -> Option<u64> {
        let raw = self.files.get(path)?.trim();
        if raw == "max" {
            return None;
        }
        raw.parse::<u64>().ok()
    }

    fn inactive_file(&self, stat_path: &str) -> u64 {
        let raw = match self.files.get(stat_path) {
            Some(r) => r,
            None => return 0,
        };
        raw.lines()
            .find_map(|l| l.strip_prefix("inactive_file ")?.trim().parse::<u64>().ok())
            .unwrap_or(0)
    }

    fn headroom(&self) -> Option<u64> {
        if let Some(max) = self.read("/sys/fs/cgroup/memory.max") {
            let current = self.read("/sys/fs/cgroup/memory.current").unwrap_or(0);
            let reclaimable = self.inactive_file("/sys/fs/cgroup/memory.stat");
            return Some(max.saturating_sub(current.saturating_sub(reclaimable)));
        }
        if let Some(limit) = self.read("/sys/fs/cgroup/memory/memory.limit_in_bytes") {
            if limit < (1u64 << 60) {
                let usage =
                    self.read("/sys/fs/cgroup/memory/memory.usage_in_bytes").unwrap_or(0);
                let reclaimable = self.inactive_file("/sys/fs/cgroup/memory/memory.stat");
                return Some(limit.saturating_sub(usage.saturating_sub(reclaimable)));
            }
        }
        None
    }
}

const GIB: u64 = 1024 * 1024 * 1024;

/// The NAIVE arm: `max − current` with no inactive_file credit.
fn naive_headroom_v2(c: &Cgroup) -> Option<u64> {
    let max = c.read("/sys/fs/cgroup/memory.max")?;
    let current = c.read("/sys/fs/cgroup/memory.current").unwrap_or(0);
    Some(max.saturating_sub(current))
}

/// The naive CPU arm: workers from the HOST core count.
fn naive_cpu_workers(host_cores: usize) -> usize {
    host_cores.saturating_sub(2).max(2)
}

/// The honest CPU arm: the affinity-honest counter, minus the main
/// thread, floored at 2, capped at the pool max (the source's formula).
fn honest_cpu_workers(available_parallelism: usize, pool_max: usize) -> usize {
    available_parallelism
        .saturating_sub(1)
        .max(2)
        .min(pool_max)
}

fn pool_from_budget(workers: usize, budget: u64, per_worker: u64) -> usize {
    if budget > workers as u64 * per_worker {
        workers
    } else {
        0
    }
}

#[test]
fn f447_r3a_credit_back_flips_the_pool_verdict() {
    // The founding measured incident's shape: a 6 GiB cap, 5970 MiB current,
    // 4096 MiB of it reclaimable page cache after a bulk parse.
    let cur = 5_970u64 * 1024 * 1024;
    let cache = 4_096u64 * 1024 * 1024;
    let anon = cur - cache;
    let c = Cgroup {
        files: BTreeMap::from([
            (
                "/sys/fs/cgroup/memory.max",
                Box::leak(format!("{}\n", 6 * GIB).into_boxed_str()) as &'static str,
            ),
            (
                "/sys/fs/cgroup/memory.current",
                Box::leak(format!("{}\n", cur).into_boxed_str()) as &'static str,
            ),
            (
                "/sys/fs/cgroup/memory.stat",
                Box::leak(format!("anon {anon}\ninactive_file {cache}\n").into_boxed_str()) as &'static str,
            ),
        ]),
    };
    let naive = naive_headroom_v2(&c).expect("v2 present");
    let credited = c.headroom().expect("v2 present");
    // NAIVE: 6144 − 5970 = 174 MiB — the pool needs 2 GiB×2 workers: DISABLED.
    // CREDITED: 6144 − (5970 − 4096) = 4270 MiB — the pool RUNS.
    assert_eq!(naive, 174 * 1024 * 1024, "naive arm = max − current");
    assert_eq!(
        credited,
        6 * GIB - (cur - cache),
        "credited arm credits inactive_file back"
    );
    let per_worker = 1024u64 * 1024 * 1024;
    assert_eq!(
        pool_from_budget(2, naive, per_worker),
        0,
        "the naive read silently DISABLES the pool (the source's founding incident)"
    );
    assert_eq!(
        pool_from_budget(2, credited, per_worker),
        2,
        "the credited read runs the pool"
    );
}

#[test]
fn f447_r3b_v1_sentinel_and_min_composition() {
    // The v1 no-limit sentinel (~2^60 class) refuses as UNCONTAINED.
    let uncontained = Cgroup::v1(None, 2, 1);
    assert_eq!(uncontained.headroom(), None, "sentinel = uncontained");
    // A real 7GB v1 limit computes with the same credit-back law.
    let contained = Cgroup::v1(Some(7 * GIB), 6, 4);
    assert_eq!(
        contained.headroom(),
        Some(7 * GIB - (6 * GIB - 4 * GIB)),
        "v1 limit − usage + inactive_file credit"
    );
    // Composition: the budget is min(host_free, cgroup) — the cgroup
    // wins when it is the smaller number.
    let cgroup_headroom = contained.headroom().unwrap();
    let host_free = 64 * GIB;
    let budget = host_free.min(cgroup_headroom);
    assert_eq!(budget, cgroup_headroom, "min(host_free, cgroup)");
    let host_free_small = 2 * GIB;
    assert_eq!(
        host_free_small.min(cgroup_headroom),
        host_free_small,
        "the host arm wins when IT is smaller"
    );
}

#[test]
fn f447_r3c_cpu_term_affinity_honest_vs_host_count() {
    // THE DEFECT: host cores ignore the cpuset — an 8-core host sizes 6
    // workers under a 2-CPU quota (the oom_kill=5 shape).
    assert_eq!(naive_cpu_workers(8), 6, "host-count arm sizes 6 in a 2-cpu world");
    // THE FIX: the affinity-honest counter (what available_parallelism
    // reports under the cpuset) sizes 2.
    assert_eq!(honest_cpu_workers(2, 4), 2, "affinity-honest arm sizes 2");
    // The floor-at-2 and cap-at-pool_max clamps.
    assert_eq!(honest_cpu_workers(1, 4), 2, "floored at 2");
    assert_eq!(honest_cpu_workers(64, 4), 4, "capped at the pool max");
    // The memory term gates the same way under both arms — the honest
    // arm's workers fit the container, the host-count arm's do not:
    // the oom incident's arithmetic: 6 workers × 1 GiB = 6 GiB against
    // a 7 GiB cap whose post-cache headroom is 5 GiB — the host-count
    // pool EXCEEDS the budget and gets gated to 0 by the memory term
    // (and OOM-killed when concurrency lets them peak); the honest
    // arm's 2 workers fit.
    let budget7 = 5 * GIB; // 7 GiB cap − (6 GiB current − 4 GiB cache)
    assert_eq!(
        pool_from_budget(naive_cpu_workers(8), budget7, GIB),
        0,
        "the host-count pool exceeds the container's real headroom — gated"
    );
    assert_eq!(
        pool_from_budget(honest_cpu_workers(2, 4), budget7, GIB),
        2,
        "the honest arm's pool fits"
    );
}
