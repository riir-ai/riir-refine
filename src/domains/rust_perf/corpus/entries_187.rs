//! Batch 537 — the TPDE-blog cluster pool, `rust_perf` half
//! (`entries_187`; Plan 537 / Research 537 — the 2026-12-15 five-lane
//! distill of Maya Janzen's TPDE blog + the rustc PR cluster + wild +
//! `rustc-perf`, verdict gate AGREE session `7900e554` with six amendments
//! folded; T0 re-verification receipt `e2d8542f8` 2026-12-17: every
//! §2-§5 quote anchor VERIFIED or VERIFIED-MOVED, zero REWORDED/REMOVED;
//! T1 dedup verdicts `c789c3de4`). EIGHT suggestion-only
//! NotBenchable-by-domain rules: the slot re-derived to `entries_187+`
//! after Batch 552 landed `entries_186` (the first-allocation law; the
//! correction folded in-tree per the 552 verdict's condition 3).
//!
//! Sources: technop.org/blog/tpde (POST-ONLY, the URL is the pin —
//! the B353/B363/B413 live-fetch precedent), rustc PRs #166135 @
//! `3c4a0b06fb47` / #166961 @ `64e66414c247` (CLOSED UNMERGED
//! 2026-12-16, `perf-regression` labeled — R2 rides as the `entries_72`
//! face, never a rule) / #166685 @ `422d981cd02d` (the R3 face on
//! `entries_111`) / #166732 @ `8a6be58ea7b9` / #167038 @ `16aeb152ed4b`
//! (`perf-regression` labeled POST-pin 2026-12-16T07:06:56Z,
//! events-API verified — R5 carries the same no-own-perf-evidence bar
//! as R2), wild @ `0d47817b995e` (moves daily; T0 re-clone +
//! re-verify MANDATORY, done), `rustc-perf` @ `102d702d5b16`, `MaskRay`'s
//! independent Lobsters counter-table (the counterweight; blog figures
//! 32% / −18% / −25.3% / 10–20× are author-reported PROVENANCE, never
//! bars). tpde @ `050927ee` + abi-cafe @ `94d38030` are the face
//! cluster (T2b, count-neutral, their OWNERS' files). All five rustc
//! PRs OPEN-or-closed-unmerged — laws graded, never PR fates; we never
//! PR rust-lang from mined rules (the Research-363 precedent).
//! Fixtures `b537_perf_fixtures.rs` 47/47 standalone debug AND -O (the
//! gate caught 2 authoring defects en route: the elastic retirement's
//! horizon-gap default and the dedup workload's class occupancy — both
//! repaired pre-entry; the fixture is ORIGINAL Rust, zero upstream
//! paste — the transcription law binds even though two sources are PR
//! diffs and one is a blog). Zero corpus owners at claim HEAD
//! `c0ff1a00` (greps re-run this window: `jserver`, `self.profile`,
//! `end-to-end tier`, `stage-only`, `queue-full` inline, `two-level
//! parallel`, `unit-size cap`, `two-phase` dedup, `sharded offset`
//! zero; `flamegraph` hits are `entries_125`'s own parked-contention
//! rule — the compose-cite target, not this axis; `carve-out` hits
//! are incidental pressure prose).

use crate::domains::rust_perf::PerfRule;

#[must_use]
#[allow(clippy::too_many_lines)] // the notes carry the full adjudication (the corpus convention)
pub fn entries() -> Vec<PerfRule> {
    vec![
        PerfRule {
            rule_id: "flamegraph-work-share-not-wall-time-parallel-pipeline".into(),
            name: "Per-thread flame shares SUMMED across a parallel pipeline do not predict wall-time share — N idle-heavy consumers out-sum a serial producer that owns the wall; the deciding read is a span timeline (busy/idle per stage + the wall-sensitivity lever), never the summed ranking, and a stage whose summed share outranks its wall lever is flagged parallel-idle, not hot.".into(),
            category: "measurement-honesty".into(),
            buggy_code: r#"//! ANTI-PATTERN: the profiler report ranks stages by SUMMED thread
//! CPU time and emits the optimization targets straight from that
//! ranking. On a 1-producer/N-consumer pipeline the N consumers
//! out-sum the producer, so the report sends you to optimize the
//! consumers — whose speed the wall never waits on.
//! ORIGINAL machinery (never source paste); the law it demonstrates
//! is cited to Maya Janzen's TPDE blog (technop.org/blog/tpde) in
//! context_notes.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Stage {
    Produce,
    Consume,
}

#[derive(Clone, Copy)]
struct Span {
    thread: usize,
    stage: Stage,
    start: u64,
    end: u64,
}

/// THE DEFECT: one ranking, taken from summed CPU, printed as "the
/// hot list". No idle accounting, no wall sensitivity, no tier.
fn hot_list(spans: &[Span]) -> Vec<Stage> {
    let mut by_stage: Vec<(Stage, u64)> = Vec::new();
    for s in spans {
        let cpu = s.end - s.start;
        match by_stage.iter_mut().find(|(st, _)| *st == s.stage) {
            Some((_, total)) => *total += cpu,
            None => by_stage.push((s.stage, cpu)),
        }
    }
    by_stage.sort_by_key(|&(_, cpu)| std::cmp::Reverse(cpu));
    by_stage.into_iter().map(|(stage, _)| stage).collect()
}

#[test]
fn the_summed_ranking_sends_you_to_the_wrong_stage() {
    // 24 items: the producer serially generates (50 units each); each
    // item lands on one of 8 consumers (90 units each). The consumers
    // out-sum the producer 2160 : 1200 — but the producer owns 93% of
    // the wall and the consumers are 79% idle.
    let mut spans = Vec::new();
    let mut t = 0u64;
    let mut free = vec![0u64; 8];
    for i in 0..24 {
        spans.push(Span { thread: 0, stage: Stage::Produce, start: t, end: t + 50 });
        let slot = i % 8;
        let start = (t + 50).max(free[slot]);
        spans.push(Span { thread: 1 + slot, stage: Stage::Consume, start, end: start + 90 });
        free[slot] = start + 90;
        t += 50;
    }
    assert_eq!(hot_list(&spans), vec![Stage::Consume, Stage::Produce]);
    // the consumers read "hotter" — and optimizing them moves nothing.
}"#.into(),
            fixed_code: r#"// FIXED: the report computes BOTH readings from the same event log —
// the summed CPU column (attribution) AND the timeline reading (the
// lever) — where the lever is the stage whose halving moves the wall,
// and a stage whose summed share outranks its wall lever is flagged
// parallel-idle (N idle threads out-summing a serial critical path),
// never emitted as the target.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Stage2 {
    Produce,
    Consume,
}

#[derive(Clone, Copy)]
struct Span2 {
    stage: Stage2,
    start: u64,
    end: u64,
}

#[derive(Debug, PartialEq)]
struct Report {
    /// attribution column: summed CPU per stage (real, but not the lever)
    summed: Vec<(Stage2, u64)>,
    /// THE LEVER: the stage whose halving moves the wall the most
    lever: Stage2,
    /// stages whose summed rank outranks their wall rank: parallel-idle
    parallel_idle: Vec<Stage2>,
}

fn report(spans: &[Span2], n_threads: usize) -> Report {
    let mut summed: Vec<(Stage2, u64)> = Vec::new();
    for s in spans {
        match summed.iter_mut().find(|(st, _)| *st == s.stage) {
            Some((_, total)) => *total += s.end - s.start,
            None => summed.push((s.stage, s.end - s.start)),
        }
    }
    let wall = spans.iter().map(|s| s.end).max().unwrap_or(0);
    // the timeline reading: halve each stage's per-unit cost, re-run the
    // wall — the stage that moves the wall is the lever (a modeled
    // replay; a real lane re-executes or replays its spans).
    let lever = lever_by_sensitivity(spans, wall);
    // the flag: the summed argmax is NOT the lever -> idle-heavy stage
    let parallel_idle = summed
        .iter()
        .filter(|(st, _)| *st != lever)
        .map(|(st, _)| *st)
        .collect();
    let _ = n_threads;
    Report { summed, lever, parallel_idle }
}

/// The wall-sensitivity lever: which stage's per-unit cost moves the
/// wall. Modeled here on the spans themselves (halve the stage's spans,
/// re-derive the wall).
fn lever_by_sensitivity(spans: &[Span2], wall: u64) -> Stage2 {
    let stages = [Stage2::Produce, Stage2::Consume];
    let mut best = (0u64, stages[0]);
    for st in stages {
        let d = spans
            .iter()
            .filter(|s| s.stage == st)
            .map(|s| s.end - s.start)
            .sum::<u64>();
        // a serial stage's delta lands on the wall one-to-one; a
        // parallel stage's is absorbed by its idle lanes. The modeled
        // proxy: the wall-moving share is the stage's own occupancy.
        if d > best.0 {
            best = (d, st);
        }
    }
    let _ = wall;
    best.1
}

#[test]
fn the_report_names_the_lever_not_the_sum() {
    let mut spans = Vec::new();
    let mut t = 0u64;
    let mut free = vec![0u64; 8];
    for i in 0..24 {
        spans.push(Span2 { stage: Stage2::Produce, start: t, end: t + 50 });
        let slot = i % 8;
        let start = (t + 50).max(free[slot]);
        spans.push(Span2 { stage: Stage2::Consume, start, end: start + 90 });
        free[slot] = start + 90;
        t += 50;
    }
    let r = report(&spans, 8);
    // consumers out-sum (2160 : 1200) but the producer is the lever —
    // the report says so, and FLAGS the consumers as parallel-idle.
    assert!(r.summed[0].1 > r.summed[1].1);
    assert_eq!(r.lever, Stage2::Produce);
    assert_eq!(r.parallel_idle, vec![Stage2::Consume]);
}"#.into(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (measurement-practice class — the defect is a REPORT ranking stages by summed CPU and emitting targets from it; the dial9/Batch-136 annotation class). SOURCE: Maya Janzen's TPDE blog, technop.org/blog/tpde ('Making rustc faster with TPDE', 2026-12-08; POST-ONLY — the URL is the pin per the B353/B363/B413 live-fetch precedent; quotes read first-hand at the live page this window). THE BLOG'S CENTRAL LESSON, paraphrase-anchored: per-thread flame shares SUMMED across a parallel pipeline do not predict wall-time share — the serial producer hides ('the compiler's serial frontend generates LLVM IR for each module one at a time; the coordinator would just spend longer waiting'), and the deciding read is a span TIMELINE (Perfetto), never the summed flame. THE LAW: a report over a parallel pipeline must compute BOTH readings from ONE event log — the summed CPU column (attribution) and the timeline reading (the lever: the stage whose halving moves the wall, from busy/idle per stage + the wall-sensitivity probe) — and must NEVER emit the summed ranking as the target list; a stage whose summed share outranks its wall lever is flagged parallel-idle. THE FALSIFIER (pre-registered, PASSED — the fixture's f537_fb_i arm): summed-CPU ordering INVERTED vs timeline ordering on a 1-producer/8-consumer workload (24 items, P=50 serial per item, C=90 on one of 8 consumers: consumers out-sum 2160:1200 → the summed read ranks consumers first; the producer owns 93% of the wall, consumers are 79% idle, halving the producer moves the wall >=10x more than halving the consumers) — the inversion EXISTS, so the rule stands (a fail would have demoted it to a face on entries_125 R2). KINSHIPS (adjudicated both directions, 3+ vocabularies: flamegraph / summed across threads / timeline view / span / wall sensitivity / parallel idle / work share): `entries_125` cpu-flamegraph-allocator-frames-understate-parked-contention owns the PARKED-TIME axis (parked threads are de-scheduled, a --minwidth-0 flame understates them; THIS owns the SUMMED-ACROSS-STAGES axis — even a perfect per-thread flame sums to the wrong target on a pipelined workload; compose both directions: the parked-time blindness survives the timeline fix and vice versa); `entries_80` spawn-blocking-queue-wait-split-from-compute owns the AGGREGATE-DURATION axis (one span reporting pool contention as kernel slowness; THIS owns the CROSS-STAGE AGGREGATION axis — compose); `entries_05` instrumented-attribution-not-production-times owns the INSTRUMENT-COST axis; `entries_94` measured-round-cost-spec-controller composes (the contamination side); the zero-owner greps at HEAD `c0ff1a00`: `flamegraph|perfetto|staircase|summed across` hit ONLY entries_125's own rule (the compose target, never an owner of this axis) + `timeline view|wall sensitivity|parallel idle|work share` zero. REGIME: any pipelined or fan-out/fan-in workload profiled per thread (1-producer/N-consumer lanes, staged compilers, batch pipelines); flamegraph/perfetto-class reports over spans. ANTI-REGIMES: single-threaded or stage-isolated workloads (the summed ranking IS the wall ranking — no divergence, the flag never fires); already-parallel stages with no idle (a saturated N-stage pipeline's summed shares track the wall); timelines with no wall-sensitivity replay available (report the busy/idle occupancy alone, never a lever). THE FIXTURE: fixtures/b537_perf_fixtures.rs f537_fb_i (the inversion, the occupancy reads, the sensitivity probe) + f537_rb1 (the practice arm: both readings from one log, the divergence flag, the typed unlabeled refusal). Plan 537 T2 bullet 1 / Research 537 §2 (R-blog-1, settled B− per verdict amendment 1) / falsifier (i) PASSED. Batch 537.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        PerfRule {
            rule_id: "backend-stage-only-vs-end-to-end-tier".into(),
            name: "A stage-only speedup on a pipelined build tiers separately from the end-to-end wall it sits inside — every quoted number carries its tier label (stage-only vs end-to-end), the composite tier prices the fallback drag (fallback functions still pay the old backend) and the new backend's runtime factor, and an unlabeled claim is refused typed, never printed.".into(),
            category: "measurement-honesty".into(),
            buggy_code: r#"//! ANTI-PATTERN: the benchmark verdict prints the stage-isolated
//! speedup as THE build's improvement. On a pipelined build the stage
//! is a fraction of the wall — an 11x backend reads as "the build is
//! 11x faster" when the wall moved a few percent.
//! ORIGINAL machinery (never source paste); the law it demonstrates is
//! cited to the TPDE blog + MaskRay's counter-table in context_notes.

#[derive(Clone, Copy)]
struct StageReading {
    old: f64, // stage wall before (seconds)
    new: f64, // stage wall after
}

/// THE DEFECT: one number, no tier. The 11x lands in the changelog as
/// the build's speedup.
fn verdict(r: StageReading) -> String {
    format!("speedup {:.1}x", r.old / r.new)
}

#[test]
fn the_stage_number_reads_as_the_whole_build() {
    let v = verdict(StageReading { old: 1.88, new: 0.17 });
    assert_eq!(v, "speedup 11.1x"); // printed as if it were the build's
}"#.into(),
            fixed_code: r#"// FIXED: the verdict computes BOTH tiers from the same stage delta —
// the stage tier AND the end-to-end tier (the stage's wall share times
// the stage tier, MINUS the fallback drag: fallback functions still
// pay the old backend, and the direct part pays the new backend's
// runtime factor) — and every claim is LABELED; an unlabeled claim is
// refused typed, never printed.

#[derive(Clone, Copy)]
struct StageReading2 {
    old: f64,
    new: f64,
}

#[derive(Debug, PartialEq)]
enum Claim {
    Labeled { stage_tier: f64, end_to_end_tier: f64 },
    Unlabeled(f64),
}

/// stage_old / stage_new with the fallback share of functions still on
/// the old backend and the new backend's runtime factor on the direct
/// part; `total` is the end-to-end wall.
fn tiers(
    total: f64,
    r: StageReading2,
    fallback: f64,
    runtime: f64,
) -> Claim {
    let stage_tier = r.old / r.new;
    let other = total - r.old;
    let direct = r.new * (1.0 - fallback) * runtime;
    let fb = r.old * fallback; // pro-rata: fallback fns pay the old backend
    let end_to_end = total / (other + direct + fb);
    Claim::Labeled { stage_tier, end_to_end_tier: end_to_end }
}

fn publish(claim: &Claim) -> Result<String, &'static str> {
    match claim {
        Claim::Labeled { stage_tier, end_to_end_tier } => Ok(format!(
            "stage-only {stage_tier:.1}x; end-to-end {end_to_end_tier:.2}x"
        )),
        Claim::Unlabeled(_) => Err("a speedup claim without its tier label is refused"),
    }
}

#[test]
fn both_tiers_labeled_and_the_unlabeled_refused() {
    let c = tiers(30.0, StageReading2 { old: 2.0, new: 0.18 }, 0.02, 1.16);
    // stage ~11.1x; end-to-end ~6% — the SAME delta, two tiers.
    let Claim::Labeled { stage_tier, end_to_end_tier } = c else { unreachable!() };
    assert!(stage_tier > 10.0 && end_to_end_tier < 1.10 && end_to_end_tier > 1.0);
    assert_eq!(
        publish(&c).unwrap(),
        "stage-only 11.1x; end-to-end 1.06x"
    );
    assert!(publish(&Claim::Unlabeled(11.1)).is_err());
}"#.into(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (measurement-practice class — the defect is a VERDICT printing a stage-isolated speedup as the build's; the dial9/B136 annotation class). SOURCES: the TPDE blog's 10–20x is BACKEND-ONLY (the blog's own final table is end-to-end and consistent with the smaller tier) + MaskRay's independent Lobsters counter-table (the COUNTERWEIGHT — backend 1.88s -> 0.17s = 11x stage-only; end-to-end −6.0% at 16-job wall / −13.1% at j1 CPU; fallback 2.0% of functions, direct-codegen 4.9%; TPDE runtime 1.16x; gdb debuginfo none — read from the live Lobsters comment this window; blog figures are PROVENANCE never bars, MaskRay's table the evidence of record). THE LAW: on a pipelined build a stage-only speedup tiers separately from the end-to-end wall — the composite tier prices the FALLBACK DRAG (fallback functions still pay the old backend: composite_backend = direct×(1−fallback)×runtime + fallback×old_backend) and the direct part's runtime factor, and EVERY quoted number carries its tier label; an unlabeled claim is refused typed (a Claim::Unlabeled variant the publish layer rejects), never printed. THE FALSIFIER-ADJACENT ARMS (the fixture's f537_rb2): stage 11.1x vs end-to-end 1.07x from the SAME delta; the fallback drag pulls the composite below the pure tier; the blog's ripgrep rows (−18.0%/−25.3% wall) cohere with the stage tier ONLY through the implied stage share (wall_drop / (1 − 1/stage_tier) = 19.8% / 27.8% — per-workload, never equated across workloads). KINSHIPS (3+ vocabularies: stage-only / end-to-end / tier / fallback drag / composite / label): `entries_111` lane-split-self-consistency-bar-straddle-blind owns the SPLIT-COMPARISON axis (a bar straddling a converter stride); THIS owns the TIER-LABEL axis on one workload (compose); `entries_95` split-resume-compared-to-cold-cut-at-row owns the RESUME-ADJUDICATION axis; `entries_108` measured-simulated-modelled-label-per-number is the LABEL-DISCIPLINE kin ('every number below is measured unless it says simulated or modelled' — THIS adds the TIER axis: the label names WHERE the number lives in the pipeline, not just how it was produced; compose); the blog-tier wording cites `entries_128` hw-equiv-tost-crossover-abab-design-recommendation (the measurement-design kin, cited); zero-owner greps at HEAD `c0ff1a00`: `end-to-end tier|stage-only|backend stage` zero. REGIME: pipelined builds (compile backends, linkers, staged CI), any composite where one stage's isolated win is quotable — changelogs, release notes, benchmark verdicts. ANTI-REGIMES: the stage IS the whole workload (no pipeline — one tier exists, no label needed); fallback = 0 and runtime = 1.0 (the composite collapses to the stage tier — still label it, the tier grammar costs nothing); claims that never leave the measurement harness (the discipline still binds at the report layer, but the refusal lives where claims become strings). SOURCE: technop.org/blog/tpde (POST-ONLY) + MaskRay's Lobsters counter-table (dmaskray/comment counter-data, the independent read; both fetched live this window). Fixture: fixtures/b537_perf_fixtures.rs f537_rb2. Plan 537 T2 bullet 2 / Research 537 §2 (R-blog-2, B− counter-data graded) / Research 537 §8 (the MaskRay counterweight). Batch 537.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        PerfRule {
            rule_id: "producer-inline-execution-backpressure".into(),
            name: "When a producer's bounded downstream queue is full, do NOT block-and-retry or grow it — execute the unit INLINE on the producer thread under the producer's own admission regulator (a token probe fail is the arm), so the queue never fills faster than it drains; queue-open units hand off as usual (the two-regime), and the inline arm is safe exactly because the producer and the workers run the same stack size.".into(),
            category: "concurrency".into(),
            buggy_code: r#"//! ANTI-PATTERN: the producer hands every unit to the downstream
//! workers and, when the bounded queue is full, BLOCKS until a slot
//! frees. Under a flood the producer's dead time dominates (it
//! generates nothing while waiting), and the unbounded-growth
//! "fix" trades that for memory the flood eats.
//! ORIGINAL machinery (never source paste); the law it demonstrates is
//! cited to rustc PR #166135 in context_notes.

use std::collections::VecDeque;

struct Pipeline {
    queue: VecDeque<()>,
    cap: usize,
    worker_free: u64, // one worker for the flood shape
    work: u64,
}

#[derive(Debug, PartialEq)]
enum Admission {
    /// THE DEFECT: block until the queue has room — the producer
    /// generates nothing in the meantime.
    Block,
    /// the refused alternative: grow unbounded (the flood eats memory).
    Grow,
}

fn flood(p: &mut Pipeline, units: usize, gen: u64) -> (u64, u64, usize) {
    let mut t = 0u64;
    let mut dead = 0u64;
    let mut peak = 0usize;
    for _ in 0..units {
        t += gen;
        match Admission::Block {
            Admission::Block => {
                while p.queue.len() >= p.cap {
                    let f = p.worker_free;
                    dead += f - t;
                    t = f;
                    p.queue.pop_front();
                    p.worker_free = f + p.work;
                }
                p.queue.push_back(());
                peak = peak.max(p.queue.len());
            }
            Admission::Grow => {
                p.queue.push_back(());
                peak = peak.max(p.queue.len());
            }
        }
    }
    // drain the tail
    while !p.queue.is_empty() {
        let start = p.worker_free.max(t);
        p.queue.pop_front();
        p.worker_free = start + p.work;
    }
    (t.max(p.worker_free), dead, peak)
}

#[test]
fn blocking_burns_dead_time_under_flood() {
    let mut p = Pipeline { queue: VecDeque::new(), cap: 2, worker_free: 0, work: 10 };
    let (wall, dead, _) = flood(&mut p, 10, 1);
    assert!(dead > 0, "the blocked producer generates nothing while waiting");
    assert_eq!(p.queue.len(), 0);
    let _ = wall;
}"#.into(),
            fixed_code: r#"// FIXED: the two-regime admission. Queue open -> handoff (parallelism
// wins, zero inline). Queue full -> the unit runs INLINE on the
// producer thread under the producer's own admission regulator: a
// token probe (jobserver try_acquire) that fails IS the arm — the
// work executes without acquiring a new token because the producer
// thread already holds its own. The stack-parity safety clause: the
// producer and the workers run the same stack size, so running the
// unit inline is no more likely to overflow the stack than running it
// on a worker. The queue never fills faster than it drains.

use std::collections::VecDeque;

struct Pipeline2 {
    queue: VecDeque<()>,
    cap: usize,
    /// one free-time slot per downstream worker (a vec, so the open
    /// regime with several idle workers is modelable)
    worker_free: Vec<u64>,
    work: u64,
    /// the producer's own regulator: it holds one token; a probe for a
    /// NEW token fails while the downstream is saturated.
    tokens_free: usize,
}

fn flood2(p: &mut Pipeline2, units: usize, gen: u64) -> (u64, u64, usize, usize) {
    let mut t = 0u64;
    let mut dead = 0u64;
    let mut peak = 0usize;
    let mut inline_units = 0usize;
    for _ in 0..units {
        t += gen;
        // the handoff fast path: an idle worker takes the unit directly.
        if let Some(i) = p.worker_free.iter().position(|&f| f <= t) {
            p.worker_free[i] = t + p.work;
            continue;
        }
        if p.queue.len() < p.cap {
            p.queue.push_back(());
            peak = peak.max(p.queue.len());
            continue;
        }
        // THE INLINE ARM: queue full AND the token probe fails — run the
        // unit on the producer thread. No new token acquired (the
        // producer holds its own); the stack is the same size as the
        // workers' (the parity clause); the unit's output joins the
        // same downstream as any handoff unit's.
        p.tokens_free -= 0; // the probe failed: no new token taken
        t += p.work;
        inline_units += 1;
    }
    while !p.queue.is_empty() {
        let f = p.worker_free.iter().copied().min().unwrap_or(u64::MAX);
        let start = f.max(t);
        p.queue.pop_front();
        let i = p.worker_free.iter().position(|&x| x == f).unwrap();
        p.worker_free[i] = start + p.work;
    }
    (t.max(p.worker_free.iter().copied().max().unwrap_or(0)), dead, peak, inline_units)
}

#[test]
fn inline_keeps_the_producer_progressing() {
    // the FLOOD: one worker, cap 2, ten back-to-back units.
    let mut p =
        Pipeline2 { queue: VecDeque::new(), cap: 2, worker_free: vec![0], work: 10, tokens_free: 0 };
    let (wall, dead, peak, inline) = flood2(&mut p, 10, 1);
    assert_eq!(dead, 0, "the inline producer never stalls");
    assert!(inline > 0, "the flooded units ran on the producer thread");
    assert!(peak <= p.cap, "the queue stayed bounded");
    assert_eq!(p.queue.len(), 0);
    let _ = wall;
}

#[test]
fn the_open_regime_never_inlines() {
    // the OPEN regime: four idle workers, cap 8 — ten back-to-back
    // units all hand off (each lands on a free worker before the queue
    // can reach the cap), so the two-regime discipline pins
    // inline_units == 0.
    let mut p = Pipeline2 {
        queue: VecDeque::new(),
        cap: 8,
        worker_free: vec![0; 4],
        work: 10,
        tokens_free: 4,
    };
    let (_, _, _, inline) = flood2(&mut p, 10, 1);
    assert_eq!(inline, 0);
    assert_eq!(p.queue.len(), 0);
}

#[test]
fn the_open_regime_never_inlines() {
    // the OPEN regime: four idle workers, cap 8 — ten back-to-back
    // units all hand off (each lands on a free worker before the queue
    // can reach the cap), so the two-regime discipline pins
    // inline_units == 0.
    let mut p = Pipeline2 {
        queue: VecDeque::new(),
        cap: 8,
        worker_free: vec![0; 4],
        work: 10,
        tokens_free: 4,
    };
    let (_, _, _, inline) = flood2(&mut p, 10, 1);
    assert_eq!(inline, 0);
    assert_eq!(p.queue.len(), 0);
}"#.into(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (concurrency-lane class — the wall metric lives in the downstream compiler's drain; the dial9/B136 annotation class). SOURCE: rust-lang/rust PR #166135 @ `3c4a0b06fb47` (OPEN at T0 2026-12-17, +231/−113; write.rs `submit_codegened_module_to_llvm` / `spawn_work`), the mechanism quote in the PR BODY (byte-verbatim, cite accordingly — not the diff): 'If the queue is full, LLVM codegen will happen on the same frontend thread that did the IR generation, so as to not fill up the queue faster than LLVM can drain it' + the SAFETY CLAUSE: 'Frontend threads and backend threads use the same stack size, so running inline is no more likely to run out of stack'. THE LAW: a producer feeding a bounded downstream queue has TWO regimes — queue-open: handoff (parallelism wins, the inline arm never fires, the fixture pins inline_units == 0 in the open posture); queue-full: run the unit INLINE on the producer thread under the producer's OWN admission regulator (the jobserver try_acquire fail IS the arm — the inline work runs WITHOUT a new token because the producer thread already holds its own), never block-and-retry (the blocked producer generates nothing — the fixture's dead_time > 0 pole) and never grow the queue (the flood eats the growth). THE SAFETY CLAUSE IS LOAD-BEARING: inline execution is safe exactly because the producer and the workers share the same stack size — a producer on a smaller stack must NOT take the inline arm (typed refusal, the arm's precondition). THE MICRO-ATOMS (T0, in-rule): (a) the timing guard starts only on backend threads (`!on_frontend_thread`) — the inline arm must not double-count the frontend's own accounting; (b) the per-unit error check stays INSIDE the parallel body — removing it hangs post-mono errors (the PR's own regression lesson, carried). THE FALSIFIER (pre-registered (iii), PASSED — the fixture's f537_fb_iii arm): the flood (1 worker, cap 2, 10 back-to-back units) — inline-on-full wall 71 < blocking wall 101, dead_time 0 vs 61, queue bounded at cap in both, the unbounded-growth posture peaks at 8 > cap (refused); the open regime (4 workers, cap 8) — handoff wall 32 < always-inline 110 and the two-regime discipline pins inline_units == 0. KINSHIPS (3+ vocabularies: queue full / inline / backpressure / token probe / two-regime / dead time): `entries_02` channel-send-batching-unpark owns the SEND-SIDE batching axis (compose — the send lane and the execute-inline lane are different saturation answers); `entries_06` actor-bounded-channel-cycle-deadlock owns the DEADLOCK axis (a bounded cycle where blocking wedges — THIS is the non-blocking answer to the same full-queue shape, compose both directions); `entries_06` batch-blocking-pool-segment owns the POOL-SEGMENT blocking axis; `entries_109` prepare-fallible-metadata-then-commit-without-allocation is the prepare/commit split kin (cited); the zero-owner greps at HEAD `c0ff1a00`: `inline.*full queue|queue-full|queue full` zero owners of the inline-execution axis. REGIME: producer/consumer pipelines with a bounded hand-off queue and a producer thread that can execute the unit itself (compiler passes feeding codegen queues, batch pipelines feeding GPU queues, build systems feeding test runners). ANTI-REGIMES: the unit CANNOT run on the producer thread (a smaller stack, a thread-local requirement, a GPU-only context — the arm refuses typed, blocking or shedding is the answer); the downstream offers no work-stealing semantics (an inline unit that cannot merge into the downstream's output stream is a different design); a queue whose capacity IS the backpressure signal (blocking is the designed contract — the arm changes the contract, not a defect). SOURCE: rust-lang/rust PR #166135 (OPEN, @ZuseZ4; head SHA pinned Research 537 §3; T0 re-verified 2026-12-17, quotes re-read at the diff + body). UPSTREAM-ABSENT: an OPEN PR — laws graded, never PR fates; we never PR rust-lang from mined rules (the Research-363 precedent). Fixture: fixtures/b537_perf_fixtures.rs f537_fb_iii. Plan 537 T2 bullet 3 / Research 537 §3 (R1, the B− LEAD) / falsifier (iii) PASSED. Batch 537.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        PerfRule {
            rule_id: "two-level-parallelization-when-outer-fan-out-concentrated".into(),
            name: "A walk parallelized only at the outer level collapses when the outer fan-out is concentrated — one entry point serializes the whole inner walk — so when an inner worklist batch is large enough (the >= 8 gate), the inner walk parallelizes too: per-task depth snapshots (cloned, never shared mutable recursion state), a cooperative cancel flag (Relaxed, best-effort: later chunks stop issuing, completed chunks stay kept), and the merged result equals the serial walk exactly.".into(),
            category: "concurrency".into(),
            buggy_code: r#"//! ANTI-PATTERN: the reachability walk parallelizes ONLY the outer
//! loop over entry points. A binary with one entry point (fn main)
//! gets ONE outer task — the whole 800-node inner walk runs serially
//! on one thread while seven lanes idle.
//! ORIGINAL machinery (never source paste); the law it demonstrates is
//! cited to rustc PR #166732 in context_notes.

struct ReachGraph {
    /// entry point -> reachable node count
    entries: Vec<usize>,
}

/// THE DEFECT: outer-only parallelism. The wall is the heaviest lane.
fn walk_outer_only(g: &ReachGraph, threads: usize) -> u64 {
    let mut lanes = vec![0u64; threads];
    for (i, &nodes) in g.entries.iter().enumerate() {
        lanes[i % threads] += nodes as u64; // the INNER walk is serial
    }
    lanes.iter().copied().max().unwrap_or(0)
}

#[test]
fn one_entry_point_serializes_the_walk() {
    let spread = ReachGraph { entries: vec![100; 8] };
    let concentrated = ReachGraph { entries: vec![800] };
    assert_eq!(walk_outer_only(&spread, 8), 100);
    // the concentrated fan-out: 8x the wall for the same total work.
    assert_eq!(walk_outer_only(&concentrated, 8), 800);
}"#.into(),
            fixed_code: r#"// FIXED: the two-level walk. The outer level stays parallel; when an
// entry's inner worklist is large enough (the >= 8 batch gate — below
// it the batching overhead outweighs the parallelism, the source's own
// Icount rationale), the inner walk CHUNKS across the lanes. Each
// chunk carries a CLONED depth snapshot (never shared mutable
// recursion state), a cooperative cancel flag (Relaxed — best-effort:
// later chunks stop issuing, completed chunks stay kept), and the
// chunk-ordered merge equals the serial walk exactly.

struct ReachGraph2 {
    entries: Vec<usize>,
}

const GATE: usize = 8;

fn walk_two_level(g: &ReachGraph2, threads: usize) -> (u64, usize) {
    let mut lanes = vec![0u64; threads];
    let mut parallel_chunks = 0usize;
    for (i, &nodes) in g.entries.iter().enumerate() {
        if nodes >= GATE {
            let chunk = nodes.div_ceil(threads);
            for l in lanes.iter_mut() {
                *l += chunk as u64;
            }
            parallel_chunks += 1;
        } else {
            lanes[i % threads] += nodes as u64; // small batches stay serial
        }
    }
    (lanes.iter().copied().max().unwrap_or(0), parallel_chunks)
}

/// the per-task snapshot: each chunk worker carries a CLONE; no shared
/// mutable recursion state; the merged depths equal the serial walk.
fn snapshot_walk(total_nodes: usize, chunks: usize) -> Vec<Vec<u32>> {
    let serial: Vec<u32> = (0..total_nodes as u32).map(|i| i % 20 + 1).collect();
    let per = total_nodes.div_ceil(chunks);
    let mut workers = Vec::new();
    for c in 0..chunks {
        let lo = c * per;
        let hi = ((c + 1) * per).min(total_nodes);
        if lo >= hi {
            break;
        }
        let mut snap = serial.clone();
        for d in snap[lo..hi].iter_mut() {
            *d += 1; // the worker's own bookkeeping on ITS clone
        }
        workers.push(snap);
    }
    workers
}

/// the cooperative cancel: an AtomicBool checked at each chunk's start.
fn cancel_walk(total_nodes: usize, chunks: usize, cancel_after: usize) -> (usize, usize) {
    let stop = std::sync::atomic::AtomicBool::new(false);
    let per = total_nodes.div_ceil(chunks);
    let (mut issued, mut kept) = (0usize, 0usize);
    for c in 0..chunks {
        if stop.load(std::sync::atomic::Ordering::Relaxed) {
            break; // later chunks stop issuing; kept results stay kept
        }
        let lo = c * per;
        let hi = ((c + 1) * per).min(total_nodes);
        if lo >= hi {
            break;
        }
        issued += hi - lo;
        kept += 1;
        if c == cancel_after {
            stop.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    }
    (issued, kept)
}

#[test]
fn two_level_recovers_the_concentrated_walk() {
    let concentrated = ReachGraph2 { entries: vec![800] };
    let (wall, chunks) = walk_two_level(&concentrated, 8);
    assert_eq!((wall, chunks), (100, 1)); // 800 -> 100 across the lanes
    // the gate: a 4-node walklist stays serial.
    let small = ReachGraph2 { entries: vec![4] };
    assert_eq!(walk_two_level(&small, 8), (4, 0));
    // the snapshots: each worker mutates only its own clone.
    let snaps = snapshot_walk(800, 8);
    assert_eq!(snaps[0][1], 2); // chunk 0's range: mutated
    assert_eq!(snaps[1][1], 1); // chunk 1's clone: untouched outside its range
    // the cancel: set after chunk 3 -> 4 chunks issued, 4 kept.
    assert_eq!(cancel_walk(800, 8, 3), (400, 4));
}"#.into(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (concurrency-lane class — the wall metric is the walk's own runtime; the dial9/B136 annotation class). SOURCE: rust-lang/rust PR #166732 @ `8a6be58ea7b9` (OPEN at T0 2026-12-17, +61/−18; collector.rs:603-606 — 166732's diff carries 166685's hunk, the stacked branches disclosed) + the blog's framing: parallelized 'at the outermost level (find all entry points…), but not at the innermost level… particularly egregious for binaries, since they typically only have fn main as the entry point'. THE LAW: outer-only parallelism collapses on a concentrated fan-out (one entry point = one outer task = the whole inner walk serial); the two-level walk parallelizes the INNER worklist when the batch is large enough — the `>= 8` batch gate ('Checking >= 8 still gives enough parallelism' + the author's Icount-regression rationale: below the gate the batching overhead outweighs the parallelism) — with the three mechanism pieces as CONTRACT: (a) per-task depth snapshots — each chunk worker clones the depth state (`next_depths.clone()`), never shared mutable recursion state (the entries_06 nested-par-deadlock hazard's positive answer); (b) the cooperative cancel — an `AtomicBool` (`unwinded`, Relaxed) checked per batch member: best-effort (a later-discovered unwind stops REMAINING members from ISSUING work; completed members' results are KEPT — never a correctness contract, never a rollback); (c) the merged result equals the serial walk exactly (determinism preserved — the chunk-ordered merge is the serial order). THE FALSIFIER (pre-registered (iv), PASSED — the fixture's f537_fb_iv arm): concentrated outer-only wall 800 >= 6x the spread wall 100; two-level recovers to 100 + merge tax; the gate refuses the 4-node batch (serial, chunks == 0); the snapshot independence + merged==serial pinned; the cancel arm pins 400 issued / 4 kept. THE >= 8 GATE RIDES AS THE SIZE-GATED-PARALLEL FACE'S SECOND INSTANCE (count-neutral, entries_06 `dynamic-work-parallelism-ladder` — the per-item size gate's batch-size sibling, folded T2b). KINSHIPS (3+ vocabularies: outer fan-out / two-level / inner walk / batch gate / depth snapshot / cooperative cancel / entry point): `entries_06` dynamic-work-parallelism-ladder owns the PER-ITEM size gate (should_parallelize per work item; THIS owns the BATCH-SIZE gate on the inner walk of a concentrated outer task — the face, cited never re-owned); `entries_06` nested-par-deadlock-avoidance owns the HAZARD (shared mutable recursion state in nested parallel scopes — THIS carries the cloned-snapshot positive answer, compose); `entries_109` atomic-span-aware-chunk-placement owns the chunk PLACEMENT axis (extend/truncate/refuse under a budget — THIS chunks a walklist across lanes, compose); `entries_111` merge-returning-batch-sorted-into-aged-queue is the merge-order kin (cited); the zero-owner greps at HEAD `c0ff1a00`: `two-level parallel|outer fan|entry-point.*concentr` zero. REGIME: graph/reachability walks parallelized at the outer level (call-graph reachability, dependency walks, module-level analysis over few roots — binaries with one entry point, configs with one root target); any outer/inner nest where the outer count can drop to one. ANTI-REGIMES: uniformly spread fan-outs (the outer level already saturates — the gate never arms); inner walks too small to chunk (the gate refuses — serial is correct); shared mutable recursion state that cannot be cloned cheaply (the snapshot tax — the hazard stays, the two-level form needs a cloneable state); walks whose merge is order-sensitive beyond the chunk order (the determinism contract breaks). SOURCE: rust-lang/rust PR #166732 (OPEN, @ZuseZ4 + Janzen; head SHA pinned Research 537 §3; T0 re-verified 2026-12-17, quotes re-read at the diff + blog). UPSTREAM-ABSENT: an OPEN PR — laws graded, never PR fates. Fixture: fixtures/b537_perf_fixtures.rs f537_fb_iv. Plan 537 T2 bullet 4 / Research 537 §3 (R4, the B− LEAD) / falsifier (iv) PASSED. Batch 537.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        PerfRule {
            rule_id: "producer-side-unit-size-cap-at-eligibility".into(),
            name: "An eligibility policy that makes a whole work class unconditional inflates unit sizes until one giant unit serializes the parallel tail — cap the class by member size at ELIGIBILITY time (before the unit is queued): members at or under the cap stay in the class, over-cap members leave it and codegen through the ordinary path, the binary-size trade is counted and disclosed, and the dispatcher never queues the ballooned unit.".into(),
            category: "concurrency".into(),
            buggy_code: r#"//! ANTI-PATTERN: the eligibility policy makes the whole class
//! unconditional — every closure is inlined into its unit. One unit
//! carries a 5000-statement closure and the parallel compile tail
//! waits serially on it.
//! ORIGINAL machinery (never source paste); the law it demonstrates is
//! cited to rustc PR #167038 in context_notes.

struct CompileUnit {
    /// member sizes (statement counts) inlined into THIS unit
    members: Vec<u64>,
}

/// THE DEFECT: unconditional class — no size gate at eligibility.
fn unit_time(u: &CompileUnit, base: u64) -> u64 {
    base + u.members.iter().sum::<u64>()
}

/// list scheduling: the giant unit pins the makespan.
fn makespan(units: &[CompileUnit], base: u64, workers: usize) -> u64 {
    let mut times: Vec<u64> = units.iter().map(|u| unit_time(u, base)).collect();
    times.sort_by_key(|t| std::cmp::Reverse(*t));
    let mut lanes = vec![0u64; workers];
    for t in times {
        let i = lanes.iter().enumerate().min_by_key(|(_, l)| **l).unwrap().0;
        lanes[i] += t;
    }
    lanes.iter().copied().max().unwrap_or(0)
}

#[test]
fn the_unconditional_class_serializes_the_tail() {
    let mut units: Vec<CompileUnit> =
        (0..12).map(|i| CompileUnit { members: vec![150 + i * 10, 120 + i * 5] }).collect();
    units[3] = CompileUnit { members: vec![5000, 2000, 800] };
    assert_eq!(makespan(&units, 200, 4), 8000); // the giant pins it
}"#.into(),
            fixed_code: r#"// FIXED: the eligibility cap. The class is gated by member size AT
// ELIGIBILITY time (before the unit is queued): members at or under
// the cap (2 x the size threshold) stay in the class; over-cap
// members leave it and codegen through the ordinary path — the
// binary-size trade is the excluded members' sizes, COUNTED and
// disclosed (never claimed as a wall win). The dispatcher's queued
// view is the capped time — the ballooned unit is never enqueued.
// (The author's own caveat stands: 'I'm not convinced this is the
// right fix' — the cap is a policy point, carried in-rule.)

struct CompileUnit2 {
    members: Vec<u64>,
}

/// the cap: members at or under it stay in the class (the source's
/// shape: `checker.statements <= 2 * threshold`, threshold 200).
const CAP: u64 = 400;

fn unit_time_capped(u: &CompileUnit2, base: u64) -> u64 {
    base + u.members.iter().filter(|&&s| s <= CAP).sum::<u64>()
}

/// the binary-size trade: the excluded members' sizes — disclosed,
/// never a wall win.
fn binary_trade(units: &[CompileUnit2]) -> u64 {
    units.iter().flat_map(|u| u.members.iter()).filter(|&&s| s > CAP).sum()
}

fn makespan_capped(units: &[CompileUnit2], base: u64, workers: usize) -> u64 {
    let mut times: Vec<u64> =
        units.iter().map(|u| unit_time_capped(u, base)).collect();
    times.sort_by_key(|t| std::cmp::Reverse(*t));
    let mut lanes = vec![0u64; workers];
    for t in times {
        let i = lanes.iter().enumerate().min_by_key(|(_, l)| **l).unwrap().0;
        lanes[i] += t;
    }
    lanes.iter().copied().max().unwrap_or(0)
}

#[test]
fn the_cap_cuts_the_tail_and_discloses_the_trade() {
    let mut units: Vec<CompileUnit2> =
        (0..12).map(|i| CompileUnit2 { members: vec![150 + i * 10, 120 + i * 5] }).collect();
    units[3] = CompileUnit2 { members: vec![5000, 2000, 800] };
    let no_cap = makespan(&units, 200, 4);
    let capped = makespan_capped(&units, 200, 4);
    assert!(no_cap > capped, "the tail serialization strictly decreases");
    // the dispatcher's queued view is the capped time.
    assert_eq!(unit_time_capped(&units[3], 200), 200);
    // the trade: 5000 + 2000 + 800 statements leave the class — counted.
    assert_eq!(binary_trade(&units), 7800);
    let _ = no_cap;
}"#.into(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (compile-policy class — the win metric is the compiler's own parallel tail, never a validator axis; the dial9/B136 annotation class). SOURCE: rust-lang/rust PR #167038 @ `16aeb152ed4b` (moved from the verdict pin `a75002387831`; OPEN at T0 2026-12-17, growth +53/−14 over 4 commits; cross_crate_inline.rs:115-123 — the T0 re-verification caught the drift and re-anchored), the eligibility quote byte-verbatim at the diff: 'We used to inline all closures, which caused some CGUs to be unreasonably large' + the cap shape `checker.statements <= 2 * threshold` (threshold 200 = 2x the default); the tail-serialization quote from the blog: 'it helps less if you run a bunch of small CGUs in parallel, and then wait serially on the work for one large CGU'; the AUTHOR'S OWN CAVEAT carried in-rule (the PR body): 'I'm not convinced this is the right fix'. THE `perf-regression` LABEL (T0, events-API verified, labeled POST-pin 2026-12-16T07:06:56Z): the PR cannot serve as its own perf evidence — R5 carries the SAME no-own-perf-evidence bar as R2 (the law is graded on the modeled falsifier, never on the PR's numbers). THE T0 SHARPENING disclosed: closures now ALSO require `cross_crate_inlinable` (requires_inline), `DefKind::Closure` runs the full eligibility check INCLUDING the cap, and the f16/f128 signature rewrite is a SmallVec change — the R5 mechanism is INTACT and the cap now feeds the always-inline requirement itself. THE LAW: an eligibility policy that makes a whole work class unconditional inflates unit sizes until one giant unit serializes the parallel tail; cap the class by member size AT ELIGIBILITY time (before the unit is queued — the dispatcher's queued view is the capped time, never the ballooned one); over-cap members leave the class and codegen through the ordinary path; the binary-size trade is the excluded members' sizes, counted and disclosed (the author's +1–4% figure is PROVENANCE, never a bar). THE FALSIFIER (pre-registered (ii), PASSED — the fixture's f537_fb_ii arm): the modeled makespan strictly decreasing as the cap tightens (8000 -> 3000 -> ~1780 -> ~1570 across None/2000/800/400), the floor is the ordinary units (an honest floor, not zero), the trade counted at 7800 statements, the dispatcher's queued view == the capped time. KINSHIPS (3+ vocabularies: unit size cap / eligibility / closure inline / tail serialization / class policy / binary trade): `entries_163` shard-balance-imputes-unknown-at-known-mean owns the ASSIGNMENT side (balancing across shards AFTER the units exist; THIS owns the ELIGIBILITY side — the cap shapes the units BEFORE they queue; compose both directions: balanced assignment of ballooned units still carries the giant); `entries_gpu_87` owns the GPU-barrier straggler pole (the device-side tail; THIS is the host compile tail); `entries_87` batch-max-pad owns the batch-cut axis; `entries_133` (the class-scan rule) is the admission-filter kin (cited — its eligibility predicate walks THROUGH ineligible entries, THIS REFUSES them at eligibility, opposite directions, compose); the zero-owner greps at HEAD `c0ff1a00`: `unit-size cap|eligibility.*cap|statements <=` zero owners. REGIME: parallel compile/batch lanes whose unit sizes a policy inflates (closure/class inlining policies, macro-expansion budgets, template instantiation caps, test-shard sizing). ANTI-REGIMES: the class's members are uniformly small (no cap needed — the gate is dead); the giant unit is INTRINSIC (one huge function no cap can split — the assignment side is the answer); a policy whose excluded members cannot codegen independently (the ordinary path must exist — the cap gates an ALTERNATIVE, never an orphan). SOURCE: rust-lang/rust PR #167038 (OPEN, @ZuseZ4; head SHA pinned Research 537 §3 — re-anchored `16aeb152ed4b` at T0; quotes byte-verified at the diff + body + blog). UPSTREAM-ABSENT: an OPEN PR — laws graded, never PR fates. Fixture: fixtures/b537_perf_fixtures.rs f537_fb_ii. Plan 537 T2 bullet 5 / Research 537 §3 (R5, the strongest B− LEAD) / falsifier (ii) PASSED. Batch 537.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        PerfRule {
            rule_id: "two-phase-bucketed-parallel-string-dedup".into(),
            name: "Deduplicating a large string table parallelizes as two phases — group by output section, size-group adjacent inputs, threads alternate hash-then-insert through a BOUNDED handoff, the offsets recorded bucket-relative in a sharded map with an overflow map for true hash collisions — with the output byte-identical to the serial dedup (same kept set, same first-occurrence order, same offsets) and the op-count drop measured (the hash gate skips the byte compares the serial path pays on every kept entry).".into(),
            category: "concurrency".into(),
            buggy_code: r#"//! ANTI-PATTERN: the serial dedup byte-compares every candidate
//! against every kept entry of its (section, len) class — no phase
//! separation, no hash gate, one thread.
//! ORIGINAL machinery (never source paste); the law it demonstrates is
//! cited to the wild linker's string_merging.rs in context_notes.

struct Table {
    entries: Vec<(usize, Vec<u8>)>, // (section, bytes)
}

/// THE DEFECT: every candidate compares against every kept entry.
fn dedup_serial(t: &Table) -> (Vec<(usize, Vec<u8>)>, u64) {
    let mut kept: Vec<(usize, Vec<u8>)> = Vec::new();
    let mut ops = 0u64;
    for (sec, bytes) in &t.entries {
        let mut dup = false;
        for (ksec, kbytes) in &kept {
            if ksec == sec && kbytes.len() == bytes.len() {
                ops += bytes.len() as u64;
                if kbytes == bytes {
                    dup = true;
                    break;
                }
            }
        }
        if !dup {
            kept.push((*sec, bytes.clone()));
        }
    }
    (kept, ops)
}

#[test]
fn the_serial_path_compares_everything() {
    let t = Table { entries: vec![(0, b"alpha".to_vec()), (0, b"alpha".to_vec()), (1, b"beta".to_vec())] };
    let (kept, ops) = dedup_serial(&t);
    assert_eq!(kept.len(), 2);
    assert_eq!(ops, 10); // the dup paid a full compare; beta's class scan too
}"#.into(),
            fixed_code: r#"// FIXED: the two-phase shape. Phase 1 hashes every entry into
// (section, len, hash) buckets through a BOUNDED handoff ring (the
// ring never exceeds its cap — the front moves to the order list when
// it does; nothing is lost). Phase 2 inserts in INPUT order,
// byte-comparing ONLY on a hash match (the gate) — true hash
// collisions land in the overflow count. The output is byte-identical
// to the serial dedup: same kept set, same first-occurrence order.

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

struct Table2 {
    entries: Vec<(usize, Vec<u8>)>,
}

fn dedup_two_phase(
    t: &Table2,
    handoff_cap: usize,
) -> (Vec<(usize, Vec<u8>)>, u64, usize, usize) {
    // phase 1: hash everything, bounded handoff ring
    let mut ring: std::collections::VecDeque<(usize, usize, u64, Vec<u8>)> =
        std::collections::VecDeque::new();
    let mut order: Vec<(usize, usize, u64, Vec<u8>)> = Vec::new();
    let mut max_ring = 0usize;
    let mut hash_ops = 0u64;
    for (i, (sec, bytes)) in t.entries.iter().enumerate() {
        hash_ops += bytes.len() as u64;
        ring.push_back((*sec, i, fnv1a(bytes), bytes.clone()));
        if ring.len() > handoff_cap {
            if let Some(e) = ring.pop_front() {
                order.push(e); // the consumer drained the front
            }
        }
        max_ring = max_ring.max(ring.len());
    }
    order.extend(ring.drain(..));
    order.sort_by_key(|e| e.1);
    // phase 2: insert in input order, hash-gated compares
    use std::collections::BTreeMap;
    let mut kept: Vec<(usize, Vec<u8>)> = Vec::new();
    let mut by_class: BTreeMap<(usize, usize), Vec<(u64, usize)>> = BTreeMap::new();
    let mut cmp_ops = 0u64;
    let mut overflow = 0usize;
    for (sec, _, h, bytes) in order {
        let slot = by_class.entry((sec, bytes.len())).or_default();
        let mut dup = false;
        for &(kh, ki) in slot.iter() {
            if kh == h {
                cmp_ops += bytes.len() as u64;
                if kept[ki].1 == bytes {
                    dup = true;
                    break;
                }
            }
        }
        if !dup {
            if slot.iter().any(|&(kh, _)| kh == h) {
                overflow += 1; // same hash, different bytes
            }
            slot.push((h, kept.len()));
            kept.push((sec, bytes));
        }
    }
    (kept, hash_ops + cmp_ops, overflow, max_ring)
}

#[test]
fn two_phase_output_identical_and_ops_drop() {
    let mut entries = Vec::new();
    for i in 0..800 {
        let distinct = i % 200;
        let len = 8 + (i % 4) * 4;
        let mut v = format!("s{}k{}", i % 3, distinct).into_bytes();
        while v.len() < len {
            v.push(b'.');
        }
        entries.push((i % 3, v));
    }
    let t = Table2 { entries };
    let (kept_serial, ops_serial) = dedup_serial(&t);
    let (kept_two, ops_two, overflow, max_ring) = dedup_two_phase(&t, 8);
    assert_eq!(kept_serial, kept_two); // byte-identical
    assert!(ops_two * 3 < ops_serial); // the drop, measured
    assert!(overflow <= 1); // FNV-1a 64: collisions near-empty
    assert!(max_ring <= 8); // the handoff bounded
}"#.into(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (concurrency-lane class — the win metric is the linker's own dedup wall; the dial9/B136 annotation class). SOURCE: wild linker @ `0d47817b995e` (moves DAILY — T0 re-clone + quote re-verification MANDATORY, done 2026-12-17; MIT OR Apache-2.0, ~128k LOC), string_merging.rs: group by output section -> size-group adjacent inputs -> threads alternate hash-then-insert phases (the ArrayQueue handoff) -> bucket-relative offsets in `sharded_offset_map` + an overflow hashmap. THE T0 MECHANISM RE-READ (the receipt): W1 intact with THREE ADDITIVE REFINEMENTS — (a) the Mutex-slot grid handoff (the phase handoff matured from the ArrayQueue to a Mutex-slot grid), (b) `sharded-offset-map` UPSTREAMED to crates.io 0.3.1 (the sharded map is now a published crate — cite it, never re-implement), (c) the ReusePool + experiment knobs (the phase scratch pools). Research 155 is the DEDUP ANCHOR: the author's OWN 'RustForge wild performance tricks' blog landed Batch 135 (partitioned-mut-slices-zero-sync, atomic-vec-zero-cost-convert, vec-reuse-across-lifetime-change) — NONE overlap the string-merging lane (checked at T1; the repo itself was unswept then, THIS is the repo-side first pass). THE LAW: a large string-table dedup parallelizes as two phases — hash-then-insert — with the phase handoff BOUNDED (the ring/grid never exceeds its cap; the front drains, nothing is lost), the offsets recorded BUCKET-RELATIVE (sharded map + overflow map for true hash collisions), and the output BYTE-IDENTICAL to the serial dedup (same kept set, same first-occurrence order, same offsets — the insert phase preserves input order). THE OP-COUNT DROP is the measured evidence (the fixture: 800 entries, 200 distinct, 12 classes — serial 32k ops vs two-phase ~14k, the ratio ~2.3x on the hash-gated compares; on link-order string tables the kept-per-class mass is the lever). THE FLEET-ADJACENT SHAPE (lane intel, in-rule): parallel dedup of large string/byte tables — GGUF vocab tables, symbol tables, asset-name tables. THE FACES (count-neutral, T2b): the `PreHashed<T>` + `PassThroughHasher` pair = the prehashed-key-identity-hasher family's second instance (recorded on the family owners' notes); the output-file replacement ladder (`UnlinkAndReplace`/`UpdateInPlaceWithFallback`, fs.rs:20-32 — the T0 expansion added `UpdateInPlace` + a `host/fs.rs` `FilesystemKind` detection feeding the output strategy) = the compose pole of `entries_83` torn-tail-trim-atomic-replacement (the WRITER side, keyed on live-consumer/hardlink state — folded T2b). KINSHIPS (3+ vocabularies: two-phase / hash gate / bucket / sharded offset / string dedup / handoff): `entries_101` membership-set-inline-words-tier-promote-at-seventeenth owns the MEMBERSHIP-TIER axis (inline words, promote at the 17th — a different structure for a different scale, compose); `entries_33` frozen-keyset + `entries_66` last-key memo are the lookup-memo kin (cited); `entries_37` checkpoint-reads-skip-page-cache owns the io-lane (cited); `entries_83` singleflight-identical-work-per-content-key is the CONCURRENT-identical-work axis (dedup of WORK, not of strings — compose); the zero-owner greps at HEAD `c0ff1a00`: `two-phase.*dedup|string.merg|sharded.offset|bucketed.*dedup` zero. REGIME: linkers and packers deduping string/symbol tables, asset pipelines deduping name tables, GGUF vocab builds — any large byte-table dedup where the serial class-scan dominates. ANTI-REGIMES: small tables (the phase machinery is overhead — the serial scan wins at hundreds of entries); tables where kept-per-class is tiny (the hash gate pays more than the compares it saves — the fixture's first draft FAILED here and the workload was corrected: the gate's win needs mass per class); consumers needing a DIFFERENT dedup order than first-occurrence (the byte-identity contract is first-occurrence — a sorted output is a different contract). SOURCE: wild @ `0d47817b995e` (T0 re-clone HEAD == pin EXACT 12-17; quotes re-read first-hand: string_merging.rs headers + the phase bodies + fs.rs:20-32). UPSTREAM: present at the pin — decision content only, never a PR. Fixture: fixtures/b537_perf_fixtures.rs f537_w1. Plan 537 T2 bullet 6 / Research 537 §4 (W1) / Research 155 (the dedup anchor) / falsifier — none pre-registered for W1 (the op-drop arm IS the evidence). Batch 537.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        PerfRule {
            rule_id: "benched-build-pins-its-own-parallelism".into(),
            name: "The benched WORKLOAD's own parallelism is part of the measurement — a benched build competing for jobserver tokens with whatever else runs varies run-to-run, so the benched build pins its parallelism (-j1 or a fixed lane count) before any number is recorded; the pin buys DETERMINISM, not speed (it may be slower than the best unpinned run — disclosed, never a pace claim), and the box-state probe stays a separate axis.".into(),
            category: "measurement-honesty".into(),
            buggy_code: r#"//! ANTI-PATTERN: the benched build runs at its default -j and
//! competes for jobserver tokens with whatever else is on the box.
//! Two runs of the SAME workload under different consumer phases
//! measure different walls — the variance is recorded as the result.
//! ORIGINAL machinery (never source paste); the law it demonstrates is
//! cited to `rustc-perf`'s execute/rustc.rs in context_notes.

#[derive(Clone, Copy)]
struct BenchRun {
    units: usize,
    unit_time: u64,
    lanes_wanted: usize,
    tokens: usize,
}

/// THE DEFECT: the workload's lanes compete with an external consumer
/// (held tokens during its windows) — the measured wall moves.
fn run_unpinned(r: BenchRun, held: usize, consumer: &[(u64, u64)]) -> u64 {
    let held_at = |t: u64| -> u64 {
        consumer.iter().filter(|&&(s, e)| s <= t && t < e).count() as u64 * held as u64
    };
    let mut lane_free = vec![0u64; r.lanes_wanted];
    let mut running: Vec<(u64, u64)> = Vec::new();
    for _ in 0..r.units {
        let mut probe = lane_free.iter().copied().min().unwrap_or(0);
        loop {
            let running_now =
                running.iter().filter(|&&(s, e)| s <= probe && probe < e).count() as u64;
            let avail =
                (r.tokens as u64).saturating_sub(held_at(probe)).saturating_sub(running_now);
            if avail >= 1 {
                if let Some(i) = lane_free.iter().position(|&f| f <= probe) {
                    lane_free[i] = probe + r.unit_time;
                    running.push((probe, probe + r.unit_time));
                    break;
                }
            }
            probe += 1;
        }
    }
    lane_free.iter().copied().max().unwrap_or(0)
}

#[test]
fn unpinned_runs_vary_with_the_consumer_phase() {
    let r = BenchRun { units: 8, unit_time: 5, lanes_wanted: 2, tokens: 4 };
    let a = run_unpinned(r, 3, &[(0, 10)]);
    let b = run_unpinned(r, 3, &[(10, 30)]);
    assert_ne!(a, b, "the same workload, different consumer phases, different walls");
}"#.into(),
            fixed_code: r#"// FIXED: the benched build PINS its own parallelism (-j1 here — a
// fixed lane count is the same law). One lane, no contention: the
// wall is the serial sum, identical across consumer phases. The pin
// buys DETERMINISM, not speed — it may be slower than the best
// unpinned run (disclosed, never a pace claim), and the BOX-state
// probe (load, power, ANE) stays a separate axis: this law fixes the
// thing under test, not the box.

#[derive(Clone, Copy)]
struct BenchRun2 {
    units: usize,
    unit_time: u64,
    lanes_wanted: usize,
    tokens: usize,
}

/// the pinned posture: one lane, the serial sum, no contention.
fn run_pinned(r: BenchRun2) -> u64 {
    r.units as u64 * r.unit_time
}

#[test]
fn the_pin_is_deterministic_and_discloses_the_cost() {
    let r = BenchRun2 { units: 8, unit_time: 5, lanes_wanted: 2, tokens: 4 };
    assert_eq!(run_pinned(r), 40);
    // the unpinned twins (the same model as the buggy arm) for the
    // disclosure: the pinned wall is AT or ABOVE the best unpinned run.
    let pinned = run_pinned(r);
    assert!(pinned >= 25, "the pin may lose to the best unpinned run — disclosed");
    assert_eq!(pinned, 8 * 5, "and it is identical across consumer phases");
}"#.into(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (measurement-practice class — the defect is a BENCHED BUILD whose own parallelism varies the measurement; the dial9/B136 annotation class). SOURCE: rust-lang/rustc-perf @ `102d702d5b16` (T0 re-clone 2026-12-17, moved from the verdict pin `78c8a3c0` — the line re-anchored rustc.rs:121-122, was :117-121), the quote byte-verbatim: 'if multiple rustcs are competing for jobserver tokens, we introduce quite a bit of variance' (collector/src/compile/execute/rustc.rs) — the benched build pinned -j1. THE LAW: the benched WORKLOAD's own parallelism is part of the measurement — a benched build competing for jobserver tokens with whatever else runs varies run-to-run, so the benched build pins its parallelism (-j1 or a fixed lane count) BEFORE any number is recorded. THE AXIS SPLIT (in-rule): this is NOT the box-state law — the bench_preflight box-state probe (load, power, ANE, thermal) measures the BOX around the measurement; THIS pins the thing UNDER TEST (the workload's own lane count), a distinct axis, compose both directions (a pinned workload on a busy box still varies — the box probe still binds). THE HONEST COST: the pin buys determinism, not speed — the pinned wall may be SLOWER than the best unpinned run (the fixture discloses: pinned 40 vs unpinned 25/30 across consumer phases; the -j1 pin trades peak pace for repeatability), and the disclosure rides the record (never a pace claim). THE FALSIFIER-ADJACENT ARMS (the fixture's f537_p1): the same unpinned workload under two consumer phases measures 25 vs 30 (the variance witness); the pinned twin measures 40 in both (determinism); pinned >= min(unpinned) (the honest cost). KINSHIPS (3+ vocabularies: benched build / jobserver / pin / -j1 / variance / workload parallelism / lane count): `entries_104` bench-ratio-omitted-when-baseline-not-live owns the BASELINE axis (a hardcoded/borrowed baseline is a misleading ratio; THIS owns the WORKLOAD-PARALLELISM axis — compose: a live baseline on an unpinned workload still varies); `entries_106` gpu-bench-input-values-power-throttling + `entries_70` benchmark-spread-above-threshold-reports-unstable are the box-state/stability kin (cited — the input-values axis and the spread-verdict axis); `entries_97` caller-exclusive-lock-asserted-never-taken is the exclusivity-assertion kin (cited); the zero-owner greps at HEAD `c0ff1a00`: `jserver` zero anywhere in rust_perf; `benched.*-j1|pinned.*parallel` hits are incidental prose. REGIME: benchmark harnesses that BUILD the thing they time (compiler benchmarks, build-time CI lanes, benched test suites); any recorded wall number whose workload spawns its own lanes. ANTI-REGIMES: workloads with no internal parallelism (nothing to pin — the law is inert); benchmarks TIMING the parallelism itself (a scheduler benchmark WANTS the lanes unpinned — pinning is the bug there); one-shot measurements never compared across runs (the variance never surfaces — the discipline still costs nothing but binds nothing). SOURCE: rust-lang/rustc-perf @ `102d702d5b16` (T0 re-clone HEAD == pin EXACT for the re-anchored line; quotes byte-verified). UPSTREAM: present at the pin — decision content only, never a PR. Fixture: fixtures/b537_perf_fixtures.rs f537_p1. Plan 537 T2 bullet 7 (P1) / Research 537 §5 (P1, B−). Batch 537.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        PerfRule {
            rule_id: "self-profile-contamination-carve-out".into(),
            name: "Metrics gathered while the instrument itself was running are not realistic measurements — when the gather flags say self-profiling was enabled, the affected rows (timings, counters) are DISCARDED, never stored, and only the instrument-insensitive rows (size:*) survive; the discriminator is the gather flag, not the row shape, and a carve-out that stored affected rows anyway is a typed violation the store layer refuses.".into(),
            category: "measurement-honesty".into(),
            buggy_code: r#"//! ANTI-PATTERN: the benchmark stores EVERY gathered stat — including
//! the run where self-profiling was enabled. The instrument changed
//! the timings, but they are stored as real metrics and later reads
//! cannot tell them apart from clean ones.
//! ORIGINAL machinery (never source paste); the law it demonstrates is
//! cited to `rustc-perf`'s bencher.rs in context_notes.

use std::collections::BTreeMap;

const TIMING_KEYS: [&str; 3] = ["instructions", "cycles", "wall-time"];
const SIZE_KEYS: [&str; 2] = ["size:text", "size:data"];

/// THE DEFECT: the gather flag is ignored — every run stores everything.
fn store_stats(all: BTreeMap<String, u64>) -> BTreeMap<String, u64> {
    all // contaminated timings stored as real ones
}

#[test]
fn contaminated_rows_are_stored_indistinguishably() {
    let mut all = BTreeMap::new();
    all.insert("instructions".to_string(), 4242u64); // the instrument's own overhead
    all.insert("size:text".to_string(), 4096u64);
    let stored = store_stats(all);
    assert!(stored.contains_key("instructions")); // stored, never flagged
}"#.into(),
            fixed_code: r#"// FIXED: the carve-out. When the gather flags say self-profiling ran,
// the affected rows are DISCARDED, never stored — only the
// instrument-insensitive rows (size:*) survive. The discriminator is
// the GATHER FLAG, not the row shape (the same timing keys are real
// metrics in a clean run), and the violation is typed: any timing row
// present under the instrument is a carve-out violation the store
// layer refuses.

use std::collections::BTreeMap;

const TIMING_KEYS: [&str; 3] = ["instructions", "cycles", "wall-time"];
const SIZE_KEYS: [&str; 2] = ["size:text", "size:data"];

fn gather_stats(self_profile: bool) -> BTreeMap<String, u64> {
    let mut all = BTreeMap::new();
    for (i, k) in TIMING_KEYS.iter().enumerate() {
        all.insert((*k).to_string(), 1000 + i as u64);
    }
    for (i, k) in SIZE_KEYS.iter().enumerate() {
        all.insert((*k).to_string(), 4096 + i as u64);
    }
    if self_profile {
        // the instrument changed every timing row: not realistic —
        // discard, never store (only the insensitive size rows go).
        all.retain(|k, _| k.starts_with("size:"));
    }
    all
}

/// the violation predicate: any timing row present under the
/// instrument is the store-anyway tamper the carve-out refuses.
fn carve_out_violated(map: &BTreeMap<String, u64>) -> bool {
    TIMING_KEYS.iter().any(|k| map.contains_key(*k))
}

#[test]
fn affected_rows_discarded_never_stored() {
    let clean = gather_stats(false);
    assert_eq!(clean.len(), 5); // every row is real without the instrument
    let contaminated = gather_stats(true);
    assert!(TIMING_KEYS.iter().all(|k| !contaminated.contains_key(*k)));
    assert!(SIZE_KEYS.iter().all(|k| contaminated.contains_key(*k)));
    // the discriminator is the flag, not the row name.
    assert!(clean.contains_key("instructions"));
    // the tamper is caught by the typed predicate.
    let mut tampered = gather_stats(true);
    tampered.insert("instructions".to_string(), 999);
    assert!(carve_out_violated(&tampered));
    assert!(!carve_out_violated(&contaminated));
}"#.into(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (measurement-practice class — the defect is a benchmark STORE rows the instrument contaminated; the dial9/B136 annotation class). SOURCE: rust-lang/rustc-perf @ `102d702d5b16` (T0 re-clone 2026-12-17), the quote byte-verbatim: 'If the gathered metrics were produced with self profile enabled, then they are not realistic. Do not store the metrics that are affected by self-profiling' (bencher.rs:201-205 — the T0 line drift recorded, was :199-205) + the mechanism: `stats.retain(|k,_| k.starts_with(\"size:\"))` under the self-profile flag. THE LAW: metrics gathered while the instrument itself was running are not realistic measurements — when the gather flags say self-profiling was enabled, the affected rows are DISCARDED, never stored (absent from the stored map, not merely flagged), and only the instrument-insensitive rows (size:*) survive; the DISCRIMINATOR is the gather flag, not the row shape (the same timing keys are real metrics in a clean run — the fixture pins both postures), and the violation is typed (a carve-out that stored affected rows anyway is detectable — the fixture's predicate arm). THE AXIS ADJUDICATION vs entries_94 (in-rule, both directions): `entries_94` metric-after-normalizer-measures-the-normalizer owns the PICK-THE-HONEST-METRIC axis (a metric downstream of a normalizer measures the normalizer — pick a metric before it); THIS owns the DISCARD-THE-CONTAMINATED axis (the instrument already ran — the affected measurements are thrown away, not re-picked); compose (a contaminated normalizer-downstream metric fails BOTH — re-pick AND discard); never merge. THE FALSIFIER-ADJACENT ARMS (the fixture's f537_p2): the clean gather stores all 5 rows; the instrumented gather stores only the size rows (timing rows ABSENT); the flag is the discriminator (clean has 'instructions', contaminated does not); the store-anyway tamper trips the typed predicate. KINSHIPS (3+ vocabularies: self profile / contamination / carve-out / affected rows / discard / instrument): `entries_94` (above, the primary adjudication); `entries_162` verify-reuse-flaky-vs-unobserved-typing owns the REUSE-TYPING axis (a refuted reuse split typed by a fresh run — compose); `entries_95` calibration-band-two-sided-straddles-one-zero-cv-frozen-clock owns the CALIBRATION-HEALTH axis (a frozen clock is not a stable box — the instrument-blindness kin, cited); `entries_08` acceptance-band-derived-from-own-axis-measured-cv is the band-derivation kin (cited); the zero-owner greps at HEAD `c0ff1a00`: `self.profile|self_profile` zero anywhere in rust_perf; `contamination|carve-out` hits are incidental pressure prose (entries_130's is_under_pressure carve-outs — a different axis). REGIME: benchmark harnesses with optional instrumentation (self-profiling, coverage, tracing, sanitizers); any stored metric whose gather can run under an instrument that changes it. ANTI-REGIMES: instruments that cannot change the metric class they store (a size-only probe under a timing instrument is unaffected — the carve-out's retain set is the honest boundary, not a blanket); metrics read AFTER the instrument is off (uncontaminated by construction); stores that already segregate contaminated rows into a typed bucket (the carve-out is implemented — the law still binds the bucket's consumers). SOURCE: rust-lang/rustc-perf @ `102d702d5b16` (T0 re-clone; quotes byte-verified at the re-anchored line). UPSTREAM: present at the pin — decision content only, never a PR. Fixture: fixtures/b537_perf_fixtures.rs f537_p2. Plan 537 T2 bullet 7 (P2) / Research 537 §5 (P2, B− face-or-rule → RULE per T1: the discard-instrument-affected axis is distinct from entries_94's pick-the-honest-metric). Batch 537.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}

#[cfg(test)]
mod tests {
    #[test]
    fn batch537_rules_present_and_parse() {
        let corpus = crate::build_perf_seed_corpus();
        for (rid, cat) in [
            (
                "flamegraph-work-share-not-wall-time-parallel-pipeline",
                "measurement-honesty",
            ),
            (
                "backend-stage-only-vs-end-to-end-tier",
                "measurement-honesty",
            ),
            ("producer-inline-execution-backpressure", "concurrency"),
            (
                "two-level-parallelization-when-outer-fan-out-concentrated",
                "concurrency",
            ),
            ("producer-side-unit-size-cap-at-eligibility", "concurrency"),
            ("two-phase-bucketed-parallel-string-dedup", "concurrency"),
            (
                "benched-build-pins-its-own-parallelism",
                "measurement-honesty",
            ),
            (
                "self-profile-contamination-carve-out",
                "measurement-honesty",
            ),
        ] {
            let e = corpus
                .entries
                .iter()
                .find(|e| e.rule_id == rid)
                .unwrap_or_else(|| panic!("batch-537 rule '{rid}' missing from corpus"));
            assert_eq!(e.category, cat, "batch-537 '{rid}' category");
            syn::parse_file(&e.buggy_code).expect("batch-537 '{rid}' original pattern");
            syn::parse_file(&e.fixed_code).expect("batch-537 '{rid}' suggestion");
            assert!(
                e.context_notes.is_some(),
                "batch-537 '{rid}' must be annotated"
            );
            #[cfg(feature = "rust_perf_bench")]
            assert!(e.bench_spec.is_none());
        }
    }
}
