//! Batch 537 batch 2 — the TPDE-blog cluster pool's Linux-gated remainder,
//! `rust_perf` half (`entries_188`; Plan 537 / Research 537 §4 — W2 + W3,
//! deferred from batch 1 per the verdict's cap; batch 2 opened on batch 1
//! landing 8 >= 4). BOTH suggestion-only NotBenchable-by-PLATFORM (the win
//! metrics live on Linux hosts the macOS fleet cannot run — the verdict's
//! amendment 5: in-rule Linux-only regime gates, no Linux-runner cell).
//!
//! Sources: wild @ `0d47817b995e` (davidlattimore/wild, MIT OR Apache-2.0)
//! — CHANGELOG 0.11.0's 32-writer cap note (W2) + BENCHMARKING.md's
//! "Watch out for thermal throttling" section (W3), both re-read at the
//! pin this window; tip == pin, ZERO drift (rev-list 0 — the T0 receipt's
//! re-clone HEAD still stands). Quotes byte-verified: W2's cap sentence
//! (CHANGELOG, the 0.11.0 block) and W3's unchanged-ideal sentence +
//! `/sys/devices/system/cpu/cpu*/thermal_throttle/{package,core}_throttle_count`
//! paths + the `--warmup 2` / `--prepare "sleep 2"` companion atoms
//! (BENCHMARKING.md, the thermal section). Zero corpus owners at claim
//! HEAD `c49b80a3a` (greps re-run this window, 3+ vocabularies: W2 —
//! `per-inode|inode mutex|worker cap|thread cap|contention ceiling|pool
//! width` zero owners, the `32`-core hits are incidental prose
//! (`entries_06`'s spawn_blocking-ceiling note + tokio figures, neither a
//! cap law); W3 — `package_throttle|core_throttle|thermal_throttle|
//! counter delta|delta witness` zero owners, the `throttle` hits are the
//! kin axes (`entries_140`'s probe shape, `entries_106`'s power prose,
//! `entries_130`'s drop-rate sense, `gpu_36`'s GPU-clock rule) — none owns
//! the counter-delta axis). Fixtures: `b537_perf_fixtures.rs` extended
//! with `f537_w2` + `f537_w3` (the modeled contention inversion + the typed
//! run witness), executed standalone debug AND -O before entry.

use crate::domains::rust_perf::PerfRule;

#[must_use]
#[allow(clippy::too_many_lines)] // the notes carry the full adjudication (the corpus convention)
pub fn entries() -> Vec<PerfRule> {
    vec![
        PerfRule {
            rule_id: "pool-width-caps-at-kernel-contention-ceiling".into(),
            name: "A worker pool whose work serializes on a shared kernel-side lock (a per-inode mutex behind one output file) has a contention ceiling past which added threads REDUCE throughput — the pool caps its width at min(cores, ceiling) keyed on the CONTENTION SURFACE (what shared object the work writes), keeps the cap an explicit override-able default, and never derives width from core count alone.".into(),
            category: "concurrency".into(),
            buggy_code: r#"//! ANTI-PATTERN: the writer pool sizes itself on the CPU count alone.
//! On a 64-core Linux host a linker that spins 64 writer threads onto
//! ONE output file pays a per-inode kernel mutex on every chunk — past
//! the contention ceiling the added threads queue on the lock instead of
//! adding parallelism, and throughput DROPS below the 32-writer shape.
//! The sizing input is the wrong axis: cores measure CPU parallelism,
//! not contention on the shared output object.
//! ORIGINAL machinery (never source paste); the law it demonstrates is
//! cited to wild's CHANGELOG 0.11.0 in context_notes.

struct OutputChunk {
    offset: u64,
    bytes: Vec<u8>,
}

/// THE DEFECT: width = cores, keyed on nothing about what the work
/// contends on. On the 64-core host this returns 64 — the lock-queue
/// regime.
fn writer_thread_count() -> usize {
    std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(8)
}

/// Spawns `writer_thread_count()` workers that all append into the same
/// output file. Past the ceiling each extra worker spends its time
/// waiting for the kernel's per-inode lock.
fn write_output(chunks: &[OutputChunk]) -> usize {
    let width = writer_thread_count();
    let per_worker = chunks.len() / width.max(1);
    per_worker
}
"#.into(),
            fixed_code: r#"// optimized: the width selector consults the CONTENTION SURFACE —
// what shared kernel object the work serializes on decides the ceiling —
// and keeps the cap an explicit, override-able default (never a silent
// clamp: an operator who measured their filesystem can exceed it).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ContentionSurface {
    /// Work writes many chunks into ONE output file: a per-inode kernel
    /// mutex serializes them (the Linux regime), so past the ceiling
    /// each added thread queues on the lock and slows the others.
    SharedOutputFile,
    /// Work is CPU-bound or each thread owns its own file/stream: no
    /// shared per-object lock — width = cores is correct.
    DisjointPerStream,
}

/// The ceiling is the SURFACE's, not the machine's: a declared
/// contention limit for the shared-object class. The 32-writer regime is
/// the per-inode-locked output file's Linux figure; a surface with no
/// shared lock has no ceiling.
fn contention_ceiling(surface: ContentionSurface) -> Option<usize> {
    match surface {
        ContentionSurface::SharedOutputFile => Some(32),
        ContentionSurface::DisjointPerStream => None,
    }
}

/// min(cores, ceiling), override-able — the default is a default, never
/// a silent clamp.
fn writer_thread_count(
    surface: ContentionSurface,
    override_width: Option<usize>,
) -> usize {
    if let Some(w) = override_width {
        return w.max(1);
    }
    let cores = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4);
    match contention_ceiling(surface) {
        Some(ceiling) => cores.min(ceiling),
        None => cores,
    }
}

fn write_output(chunks: &[OutputChunk], surface: ContentionSurface) -> usize {
    let width = writer_thread_count(surface, None);
    let per_worker = chunks.len() / width.max(1);
    per_worker
}
"#.into(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-platform (concurrency-lane class — the win metric is link-wall throughput on a Linux filesystem; the macOS fleet cannot run the cell — the dial9/B136 annotation class with the verdict's platform gate, amendment 5). SOURCE: wild (davidlattimore/wild) CHANGELOG 0.11.0 @ `0d47817b995e`, read at the pin this window (tip == pin, rev-list 0 — zero drift): 'We now cap the number of threads to at most 32 unless overridden by --threads. This avoids bad performance that occurs with larger numbers of threads due to contention on a Linux per-inode mutex.' THE LAW: a worker pool whose work serializes on a SHARED KERNEL-SIDE LOCK (a per-inode mutex behind one output file) has a contention CEILING — past it each added thread queues on the lock instead of adding parallelism and THROUGHPUT DROPS (the inversion — the fixture's modeled cell) — so the pool caps its width at min(cores, ceiling) keyed on the CONTENTION SURFACE (what shared object the work writes), keeps the cap an explicit OVERRIDE-ABLE default (--threads), and never derives width from core count alone (cores measure CPU parallelism, not contention on the shared output object). THE PLATFORM GATE IS THE REGIME: the per-inode-mutex contention class is the source's NAMED Linux behavior — other platforms/filesystems do not expose the same per-object mutex (APFS/NTFS locking differs), so the rule ships decision content under a Linux regime gate, never a cross-platform constant. KINSHIPS (adjudicated both directions, 3+ vocabularies: worker cap / contention ceiling / pool width / per-inode mutex / thread cap / kernel lock): `entries_110` per-length-thread-pool-selection owns the WORK-LENGTH axis (pool-per-length-band; its Batch-527 face names the DRAM-bandwidth ceiling as the mechanism for a default cap at 8 — a HARDWARE-bus ceiling); THIS owns the KERNEL-LOCK ceiling axis (what shared kernel object the work serializes on decides the cap — the DRAM instance rides 110's face, the per-inode instance is this rule's own; compose — the same family of non-core sizing inputs, different ceiling authorities); `entries_110`'s over-threading corollary (E-core straggle: threads past the fast unit export work to slow units) is the HARDWARE analog of the same inversion — the kernel-lock ceiling is the SOFTWARE-lock analog, cite; `entries_06` dynamic-work-parallelism-ladder owns the PER-ITEM/batch-size gates (should_parallelize per work item; the Batch-537 `>= 8` batch gate the second instance) — work-SIZE gates vs a CONTENTION CEILING on a shared object, compose; `entries_72` thread-spawn-per-call-pool-reuse owns the SPAWN/formation axis (reuse vs per-call spawn — THIS presumes the pool exists and caps its WIDTH); `entries_02` channel-send-batching-unpark owns the SEND-side saturation answer (compose — different saturation plane). Zero corpus owners at claim HEAD `c49b80a3a` (greps re-run this window: `per-inode|inode mutex|worker cap|thread cap|contention ceiling|pool width` zero owners; the `32` hits are incidental prose — entries_06's 32-core spawn_blocking-ceiling note and tokio figures, neither a cap law). REGIME: Linux hosts where a many-threaded writer pushes ONE shared output object with per-object kernel locking (linkers packing one binary, archive builders, log aggregation into one file, WAL writers); high-core boxes bind the cap exactly there (32 binds on 64+ cores, never on 4). ANTI-REGIMES: CPU-bound work or per-stream output (the DisjointPerStream surface — width = cores is correct, the cap must NOT fire); an already-serialized writer (one thread owns the file — width never touches the lock); a workload where the override IS the answer (an operator who measured their filesystem hands --threads 64: the default is a default, never a silent clamp). SOURCE: wild CHANGELOG 0.11.0 (Apache-2.0; @ davidlattimore/wild, pin `0d47817b995e`, re-read at the pin this window, tip == pin). UPSTREAM-ABSENT: the mechanism is wild's own shipped default — laws graded, never PR fates; we never PR from mined rules (the Research-363 precedent). Fixture: fixtures/b537_perf_fixtures.rs f537_w2 (the modeled inversion: contended-surface 64-writer throughput < 32-writer; the disjoint surface uncapped; the small box min-bound; the override beats the cap; the cores-only tamper reads the inversion). Plan 537 T2 batch 2 (W2) / Research 537 §4 (W2, B−, NotBenchable-by-platform on macOS — verdict amendment 5). Batch 537 batch 2.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        PerfRule {
            rule_id: "thermal-throttle-counter-delta-witness".into(),
            name: "A timing benchmark witnesses its measured window with the kernel's thermal-throttle counters read BEFORE and AFTER — any increase in package_throttle_count/core_throttle_count means the CPUs throttled mid-run and the window is INVALID (discard, cool, re-run, never report with a caveat); an unreadable counter is a typed ABSENT witness, never silently clean, and warmup runs sit outside the bracket.".into(),
            category: "measurement-honesty".into(),
            buggy_code: r#"//! ANTI-PATTERN: the harness reads no thermal state. A run on a hot
//! machine throttles mid-benchmark — the kernel's throttle counters
//! climb, the timings inflate — and the harness prints the slowed
//! median as a real number with nothing to witness the machine's state
//! across the window. A throttled run is indistinguishable from a
//! clean one.
//! ORIGINAL machinery (never source paste); the law it demonstrates is
//! cited to wild's BENCHMARKING.md in context_notes.

struct BenchResult {
    median_ns: u64,
}

/// THE DEFECT: nothing is read before or after the measured window —
/// the machine's thermal state across the run is unwitnessed.
fn run_bench(iterations: &[u64]) -> BenchResult {
    let mut samples: Vec<u64> = iterations.to_vec();
    samples.sort_unstable();
    BenchResult {
        median_ns: samples[samples.len() / 2],
    }
}
"#.into(),
            fixed_code: r#"// optimized: a typed run witness brackets the MEASURED window with the
// kernel's thermal-throttle counters — delta 0 is clean, ANY increase
// discards the run (cool, re-run), an unreadable counter is an ABSENT
// witness (typed, disclosed — never folded into clean), and warmup runs
// sit outside the bracket (their heat is the warmup discard's job).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ThrottleCounters {
    package_throttle_count: u64,
    core_throttle_count: u64,
}

impl ThrottleCounters {
    /// Linux: /sys/devices/system/cpu/cpu*/thermal_throttle/
    /// {package,core}_throttle_count — MONOTONE kernel counters.
    /// Off-Linux (macOS, masked sysfs, some containers) the path is
    /// absent and this returns None: the witness is MISSING, never
    /// silently clean.
    fn sample() -> Option<Self> {
        None // the sysfs read lives at the harness's platform seam
    }

    /// The window delta over BOTH monotone counters. Any increase means
    /// the CPUs throttled inside the window.
    fn delta_since(&self, before: &Self) -> u64 {
        self.package_throttle_count
            .saturating_sub(before.package_throttle_count)
            .saturating_add(self.core_throttle_count.saturating_sub(before.core_throttle_count))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WitnessedRun {
    /// Counters read, delta 0: reportable as a clean number.
    Clean(u64),
    /// Counters read, any increase: the window is INVALID — the run is
    /// DISCARDED (cool down, re-run), never reported with a caveat.
    ThrottledDiscarded(u64),
    /// Counters unreadable: the number may print but MUST carry the
    /// `thermal witness: absent` disclosure — never a bare clean claim.
    AbsentWitness(u64),
}

fn run_bench_witnessed(measured: &[u64]) -> WitnessedRun {
    // warmup runs happen BEFORE the bracket — their heat lands outside
    // the witnessed window.
    let before = ThrottleCounters::sample();
    let mut samples: Vec<u64> = measured.to_vec();
    samples.sort_unstable();
    let median = samples[samples.len() / 2];
    let after = ThrottleCounters::sample();
    match (before, after) {
        (Some(b), Some(a)) => {
            let delta = a.delta_since(&b);
            if delta == 0 {
                WitnessedRun::Clean(median)
            } else {
                WitnessedRun::ThrottledDiscarded(delta)
            }
        }
        _ => WitnessedRun::AbsentWitness(median),
    }
}

/// The report layer: only a Clean run prints a bare number. The tamper
/// predicate catches a layer that reported a discarded run anyway.
fn may_report_clean(run: &WitnessedRun) -> bool {
    matches!(run, WitnessedRun::Clean(_))
}
"#.into(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-platform (measurement-honesty class — the win metric is benchmark-validity on a Linux host whose CPUs can throttle; the macOS fleet has no such counter — the dial9/B136 annotation class with the verdict's platform gate, amendment 5). SOURCE: wild BENCHMARKING.md '### Watch out for thermal throttling' @ `0d47817b995e` (:172-190 at the pin), read at the pin this window (tip == pin, rev-list 0 — zero drift): 'You can check for throttle events by looking for increases in `/sys/devices/system/cpu/cpu*/thermal_throttle/package_throttle_count` and `/sys/devices/system/cpu/cpu*/thermal_throttle/core_throttle_count` between when you start the benchmark and when you finish. Ideally, these should be unchanged.' + the example's hyperfine `--warmup 2` and the cooling arm (`--prepare \"sleep 2\"`, fans to maximum). THE LAW: a timing harness witnesses its MEASURED WINDOW with the kernel's thermal-throttle counters — read the MONOTONE counters BEFORE and AFTER the window; ANY increase means the CPUs throttled mid-run and the timings are inconsistent, so the run is INVALID (discard, cool, re-run) — never reported with a caveat; an UNREADABLE counter is a typed ABSENT witness (the report discloses `thermal witness: absent`, never a bare clean claim); and warmup iterations sit OUTSIDE the bracket (their heat is the warmup discard's job — the witness reads the MEASURED window only). The delta is a run-validity WITNESS over a window, not a per-sample metric and not an ambient-state snapshot. KINSHIPS (adjudicated both directions, 3+ vocabularies: thermal throttle / throttle counter / package_throttle / run witness / delta witness / warmup discard): gpu_36 (kernel_opt) owns the GPU SM-CLOCK axis (clock sampled as evidence, the clock_range health pin — 682→810 = clock noise vs 2445 flat = clean; a FREQUENCY read during the window) — THIS owns the CPU THROTTLE-COUNTER axis (a monotone COUNT bracketing the window; compose — the same clock-state-as-validity law over a different counter, medium and platform); `entries_140` throttle-probe-tri-state-never-silent-zero owns the PROBE-SHAPE axis (Parsed/NotSupported/ProbeFailed over a throttle reading; the collapsed zero fabricates health) — THIS adopts that shape at the witness level (Absent IS the typed not-probed state) and owns the DELTA-WITNESS axis (a nonzero delta on a READ counter invalidates the run — entries_140 owns what a probe failure must never become, this owns what a real reading must do; compose both directions — a witness adopting the tri-state still answers entries_140's question and vice versa); `entries_79` wall-clock-ungated-shared-ci-noise-floor's Batch-369 rider owns the END-OF-RUN VOID POLICY ('Record the state at the end of each run, and void the run if it changed' — the ambient-state arm; bench_preflight gates at START, the rider gates at END) — THIS is the THERMAL-COUNTER INSTRUMENT of that policy (which counter, how to read, the typed absent state, the discard-then-cool remedy ladder; compose — the policy without an instrument, the instrument without a policy); `entries_79`'s warmup rider owns the COLD-RAMP discard half (JIT/cold-boot ramp: 'Discard cold first runs') — THIS's warmup atom is the THERMAL ramp (the same discard shape, a different ramp reason; the fixture pins the two windows distinct); entries_106 (rust_perf) owns the INPUT-VALUES power axis (bit-flip density moves clocks — what you benchmark changes the machine); THIS owns the MACHINE-STATE axis (the machine's heat state during the window invalidates what you measured). Zero corpus owners at claim HEAD `c49b80a3a` (greps re-run this window: `package_throttle|core_throttle|thermal_throttle|counter delta|delta witness` zero owners; the `throttle` hits are the kin axes above — entries_140's probe shape, entries_106's power prose, entries_130's ThrottledDropPolicy drop-rate sense, entries_99/70 stability prose — none owns the counter-delta axis). REGIME: timing benchmarks on Linux hosts where CPU frequency scaling/thermal throttling is possible (laptops, fanless minis, loaded rack nodes); harness-level run-validity witnesses (before/after brackets); long or multi-minute suites where heat accumulates. ANTI-REGIMES: GPU benchmarks (gpu_36's clock_range is the analogous witness there); counters architecturally absent (container/VM/masked sysfs — Absent typed, the disclosure survives, never a fabricated clean); a bench farm with active cooling per run (the witness stays as the tripwire, the remedy ladder is overkill). SOURCE: wild BENCHMARKING.md (Apache-2.0; @ davidlattimore/wild, pin `0d47817b995e`, re-read at the pin this window, tip == pin). UPSTREAM-ABSENT: the discipline is wild's own benchmark doc — laws graded, never PR fates. Fixture: fixtures/b537_perf_fixtures.rs f537_w3 (clean delta 0 reports; throttled delta 3 discards the run, the report-anyway tamper caught; the absent witness typed, never folded into clean; the warmup-window exclusion: heat landed in warmup reads clean, throttling INSIDE the measured window is caught). Plan 537 T2 batch 2 (W3) / Research 537 §4 (W3, B− measurement-honesty, Linux-only — verdict amendment 5). Batch 537 batch 2.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
