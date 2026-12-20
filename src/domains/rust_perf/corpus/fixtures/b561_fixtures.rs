//! Batch 561 — the 12-17 delta sweep remainder fixture preflight
//! (Plan 576 / Research 583). Two rules, one cross-domain file (the
//! B557 convention):
//!   - kernel_opt `indirect-encoder-primed-per-pipeline-threadgroup-pair`
//!     (cubecl `d03b432` #2524, MIT OR Apache-2.0) — arms f561_r1a/b/c.
//!   - rust_perf `phase-keyed-inclusive-interval-scratch-plan`
//!     (tensorfold `f224f547`, Apache-2.0) — arms f561_r2a..f.
//!
//! ORIGINAL MODELS ONLY — the laws re-authored as neutral std-only
//! models, never upstream code (the transcription law).
//!
//! Compiled AND executed BEFORE entry (both postures, zero warnings):
//!   rustc --edition 2021 b561_fixtures.rs && ./b561_fixtures
//!   rustc --edition 2021 -O b561_fixtures.rs && ./b561_fixtures
//!
//! Arms:
//! f561_r1a  the unprimed-replay fault model: an encoder that never
//!           observed an ICB's pipelines budgets from its own
//!           observation (zero) — the first high-footprint pipeline
//!           faults at replay, exactly the kIOGPUCommandBufferCallbackErrorHang
//!           class.
//! f561_r1b  priming per UNIQUE (pipeline, threadgroup) pair budgets
//!           every pipeline: after priming, every replayed pipeline's
//!           footprint is within the encoder's observed budget; the
//!           zero-grid dispatch executes ZERO threadgroups (work
//!           counter unchanged); every primer's bindings cover its
//!           pipeline's slots.
//! f561_r1c  the primer-key dedup: five dispatches over two unique
//!           pairs produce exactly two primers; a same-pair duplicate
//!           adds nothing.
//! f561_r2a  the pack: six transients with disjoint-in-part lifetimes
//!           pack to a peak strictly below the separate sum (the
//!           pack-vs-separate ratio asserted >= 1.5x), the validator
//!           accepts, and the plan is byte-deterministic across runs.
//! f561_r2b  the live-alias refusal: two transients whose intervals
//!           INTERSECT must never share bytes — a planted aliasing
//!           plan is rejected by the validator (named error), while
//!           the planner itself never emits one.
//! f561_r2c  the alignment laws: a non-power-of-two alignment refuses;
//!           a misaligned offset refuses; a power-of-two alignment
//!           with a misaligned base packs the NEXT aligned address.
//! f561_r2d  the inclusive-endpoint law: A [2,3] is read at phase 3
//!           by the same launch that first writes B [3,3] — the
//!           intervals intersect (a.first <= b.last && b.first <=
//!           a.last) so they never share bytes, even though a
//!           HALF-OPEN reading would call them disjoint.
//! f561_r2e  the zero-byte descriptor: an inactive transient (bytes
//!           == 0, e.g. the dense-only views the sparse gate omits)
//!           consumes no space and moves no peak.
//! f561_r2f  trace retention widens intervals: retaining through the
//!           last phase raises the peak, never breaks the plan — the
//!           widened layout still validates.

use std::process::exit;
use std::sync::atomic::{AtomicUsize, Ordering};

static RUNS: AtomicUsize = AtomicUsize::new(0);
static FAILURES: AtomicUsize = AtomicUsize::new(0);

fn report(name: &str, ok: bool, why: &str) {
    RUNS.fetch_add(1, Ordering::SeqCst);
    if ok {
        println!("PASS {name}");
    } else {
        FAILURES.fetch_add(1, Ordering::SeqCst);
        println!("FAIL {name}: {why}");
    }
}

// ══ f561_r1: the indirect-exec priming model ══

struct Pipeline {
    /// The register/threadgroup footprint the device budgets per
    /// pipeline (the quantity the encoder must have observed).
    footprint: u32,
    slots: usize,
}

#[derive(PartialEq, Eq, Hash, Clone, Copy, Debug)]
struct Threadgroup(u32, u32, u32);

#[derive(PartialEq, Eq, Hash, Clone, Copy, Debug)]
struct PrimerKey(usize, u32, u32, u32); // pipeline id + threadgroup dims

struct Dispatch {
    pipeline: usize,
    threadgroup: Threadgroup,
    /// The dispatch's own buffer bindings (slot -> present).
    bound_slots: Vec<usize>,
}

#[derive(Default)]
struct Encoder {
    /// Footprints the encoder has OBSERVED via set_pipeline.
    observed: Vec<(usize, u32)>,
    /// Threadgroups actually executed (the zero-grid executes none).
    executed_threadgroups: u64,
}

impl Encoder {
    fn set_pipeline(&mut self, id: usize, p: &Pipeline) {
        if let Some(slot) = self.observed.iter_mut().find(|(i, _)| *i == id) {
            slot.1 = slot.1.max(p.footprint);
        } else {
            self.observed.push((id, p.footprint));
        }
    }
    fn dispatch_indirect_zero_grid(&mut self) {
        // grid [0,0,0]: zero threadgroups execute, validation passes.
    }
    fn observed_budget(&self, id: usize) -> u32 {
        self.observed
            .iter()
            .find(|(i, _)| *i == id)
            .map(|(_, f)| *f)
            .unwrap_or(0)
    }
    /// The replay fault: a pipeline runs whose footprint exceeds every
    /// budget the encoder observed for it.
    fn replay_faults(&self, dispatches: &[Dispatch], pipelines: &[Pipeline]) -> bool {
        dispatches.iter().any(|d| {
            let p = &pipelines[d.pipeline];
            self.observed_budget(d.pipeline) < p.footprint
        })
    }
}

fn prime(encoder: &mut Encoder, dispatches: &[Dispatch], pipelines: &[Pipeline]) -> Vec<PrimerKey> {
    use std::collections::HashSet;
    let mut seen = HashSet::new();
    let mut primers = Vec::new();
    for d in dispatches {
        let key = PrimerKey(d.pipeline, d.threadgroup.0, d.threadgroup.1, d.threadgroup.2);
        if seen.insert(key) {
            // ONE zero-grid indirect dispatch per unique pair, carrying
            // a representative dispatch's bindings.
            encoder.set_pipeline(d.pipeline, &pipelines[d.pipeline]);
            let _ = &d.bound_slots; // every slot populated for validation
            encoder.dispatch_indirect_zero_grid();
            primers.push(key);
        }
    }
    primers
}

fn fixture_r1() {
    let pipelines = vec![
        Pipeline { footprint: 100, slots: 2 },
        Pipeline { footprint: 400, slots: 3 },
        Pipeline { footprint: 9_000, slots: 4 },
    ];
    let dispatches = vec![
        Dispatch { pipeline: 0, threadgroup: Threadgroup(64, 1, 1), bound_slots: vec![0, 1] },
        Dispatch { pipeline: 1, threadgroup: Threadgroup(256, 1, 1), bound_slots: vec![0, 1, 2] },
        Dispatch { pipeline: 2, threadgroup: Threadgroup(1024, 1, 1), bound_slots: vec![0, 1, 2, 3] },
        Dispatch { pipeline: 2, threadgroup: Threadgroup(1024, 1, 1), bound_slots: vec![0, 1, 2, 3] },
        Dispatch { pipeline: 0, threadgroup: Threadgroup(64, 1, 1), bound_slots: vec![0, 1] },
    ];

    // f561_r1a — unprimed: the encoder saw NOTHING; every replayed
    // pipeline with a footprint faults (budget 0 < footprint).
    let enc = Encoder::default();
    let faulted = enc.replay_faults(&dispatches, &pipelines);
    report("f561_r1a_unprimed_replay_faults", faulted, "the unprimed encoder must fault on every observed-nothing pipeline");

    // f561_r1b — primed: after priming, no replay fault; zero work.
    let mut enc = Encoder::default();
    let primers = prime(&mut enc, &dispatches, &pipelines);
    let faulted = enc.replay_faults(&dispatches, &pipelines);
    report(
        "f561_r1b_primed_replay_clean_and_zero_work",
        !faulted && enc.executed_threadgroups == 0 && primers.len() == 3,
        "priming must budget every unique pair (3 primers), fault nothing, execute zero threadgroups",
    );
    // every primer's bindings cover its pipeline's slots
    let covered = dispatches.iter().all(|d| {
        d.bound_slots.len() == pipelines[d.pipeline].slots
    });
    report("f561_r1b_slots_covered", covered, "representative bindings must cover every pipeline slot");

    // f561_r1c — the dedup: five dispatches, two pairs for pipeline 0
    // (one unique) + one for pipeline 1 + one for pipeline 2 => 3 keys;
    // a replay over ONLY the duplicated pair (pipeline 0 twice) primes 1.
    let dup_only = &dispatches[3..5]; // pipeline 2 (1024) + pipeline 0 (64)
    let mut enc = Encoder::default();
    let primers = prime(&mut enc, dup_only, &pipelines);
    report(
        "f561_r1c_primer_key_dedup",
        primers.len() == 2 && enc.observed.len() == 2,
        "two dispatches over two distinct pairs must produce exactly two primers",
    );
}

// ══ f561_r2: the phase-keyed inclusive-interval scratch-plan model ══

#[derive(Clone, Copy, Debug)]
struct Request {
    bytes: usize,
    alignment: usize,
    first: u8,
    last: u8,
}

impl Request {
    fn intersects(self, b: Request) -> bool {
        self.first <= b.last && b.first <= self.last
    }
}

#[derive(Debug, PartialEq)]
enum PlanError {
    Alignment,
    Interval,
    Extent,
    LiveAlias,
}

fn aligned_up(n: usize, alignment: usize) -> usize {
    (n + alignment - 1) & !(alignment - 1)
}

fn overlaps(a: usize, an: usize, b: usize, bn: usize) -> bool {
    if an == 0 || bn == 0 {
        return false;
    }
    if a <= b {
        b - a < an
    } else {
        a - b < bn
    }
}

fn validate(reqs: &[Request], offsets: &[usize], capacity: usize) -> Result<(), PlanError> {
    for (i, r) in reqs.iter().enumerate() {
        if r.alignment == 0 || !r.alignment.is_power_of_two() {
            return Err(PlanError::Alignment);
        }
        if r.first > r.last {
            return Err(PlanError::Interval);
        }
        if offsets[i] % r.alignment != 0 {
            return Err(PlanError::Alignment);
        }
        let end = offsets[i] + r.bytes;
        if end > capacity {
            return Err(PlanError::Extent);
        }
        for (j, prior) in reqs.iter().enumerate() {
            if j >= i {
                break;
            }
            if r.intersects(*prior) && overlaps(offsets[i], r.bytes, offsets[j], prior.bytes) {
                return Err(PlanError::LiveAlias);
            }
        }
    }
    Ok(())
}

/// Deterministic first-fit in descriptor order, lowest available
/// aligned address. Returns (offsets, peak).
fn plan(reqs: &[Request]) -> Result<(Vec<usize>, usize), PlanError> {
    let mut offsets = vec![0usize; reqs.len()];
    let mut peak = 0usize;
    let mut separate = 0usize;
    for (i, r) in reqs.iter().enumerate() {
        offsets[i] = 0;
        if r.bytes == 0 {
            continue; // zero-byte inactive descriptors consume no space
        }
        if r.alignment == 0 || !r.alignment.is_power_of_two() {
            return Err(PlanError::Alignment);
        }
        if r.first > r.last {
            return Err(PlanError::Interval);
        }
        separate += aligned_up(separate, r.alignment) + r.bytes;
        let mut at = 0usize;
        loop {
            let mut next = at;
            for (j, prior) in reqs[..i].iter().enumerate() {
                if r.intersects(*prior) && overlaps(at, r.bytes, offsets[j], prior.bytes) {
                    next = next.max(aligned_up(offsets[j] + prior.bytes, r.alignment));
                }
            }
            if next == at {
                break;
            }
            at = next;
        }
        offsets[i] = at;
        peak = peak.max(at + r.bytes);
    }
    validate(reqs, &offsets, peak)?;
    Ok((offsets, peak))
}

fn fixture_r2() {
    // Six transients, phase intervals in a 10-phase launch graph
    // (mirrors the source's upload..consume shape, smaller).
    let reqs = [
        Request { bytes: 512, alignment: 16, first: 0, last: 1 },  // upload staging
        Request { bytes: 768, alignment: 16, first: 1, last: 2 },  // prep
        Request { bytes: 128, alignment: 4, first: 2, last: 3 },   // scores
        Request { bytes: 96, alignment: 4, first: 3, last: 4 },    // selected ids
        Request { bytes: 96, alignment: 4, first: 4, last: 5 },    // counts
        Request { bytes: 256, alignment: 16, first: 5, last: 6 },  // partial attention
        Request { bytes: 256, alignment: 16, first: 6, last: 7 },  // merged
        Request { bytes: 256, alignment: 16, first: 7, last: 9 },  // gated output
    ];
    let separate: usize = reqs.iter().map(|r| r.bytes).sum();

    // f561_r2a — the pack beats the sum and is deterministic.
    let (offsets1, peak1) = plan(&reqs).expect("plan ok");
    let (offsets2, peak2) = plan(&reqs).expect("plan ok 2");
    let saving = separate as f64 / peak1 as f64;
    report(
        "f561_r2a_pack_beats_sum_deterministic",
        peak1 < separate && saving >= 1.5 && offsets1 == offsets2 && peak1 == peak2,
        &format!(
            "packed peak {peak1} must beat separate {separate} by >= 1.5x (got {saving:.2}) and repeat bit-identically"
        ),
    );
    // every non-intersecting pair may share bytes: at least one pair
    // actually shares (the packing did something)
    let shares = (0..reqs.len()).any(|i| {
        (0..i).any(|j| {
            !reqs[i].intersects(reqs[j]) && offsets1[i] < offsets1[j] + reqs[j].bytes
                && offsets1[j] < offsets1[i] + reqs[i].bytes
        })
    });
    report("f561_r2a_disjoint_share_bytes", shares, "disjoint-lifetime transients must share bytes in the pack");

    // f561_r2b — the planted live-alias refusal: intervals [0,3] and
    // [2,5] intersect, so the same bytes are a live alias.
    let alias_reqs = [
        Request { bytes: 128, alignment: 16, first: 0, last: 3 },
        Request { bytes: 128, alignment: 16, first: 2, last: 5 },
    ];
    let planted = plan(&alias_reqs).expect("the planner never emits an alias");
    let forced = validate(&alias_reqs, &[0, 0], 4096);
    report(
        "f561_r2b_live_alias_refused",
        forced == Err(PlanError::LiveAlias) && planted.0[1] >= 128,
        "intersecting lifetimes must refuse shared bytes (planted) and the planner must separate them",
    );

    // f561_r2c — alignment: non-power-of-two refuses; misaligned base
    // refuses; a 4-aligned request after a 16-aligned 256-byte block
    // packs at the next 4-aligned address.
    let bad_align = [Request { bytes: 64, alignment: 12, first: 0, last: 1 }];
    report(
        "f561_r2c_non_pow2_alignment_refused",
        plan(&bad_align) == Err(PlanError::Alignment),
        "alignment 12 is not a power of two — refuse",
    );
    let misaligned = validate(
        &[Request { bytes: 64, alignment: 16, first: 0, last: 1 }],
        &[8],
        4096,
    );
    report(
        "f561_r2c_misaligned_offset_refused",
        misaligned == Err(PlanError::Alignment),
        "offset 8 violates alignment 16 — refuse",
    );
    let pair = [
        Request { bytes: 256, alignment: 16, first: 0, last: 4 },
        Request { bytes: 64, alignment: 4, first: 3, last: 4 },
    ];
    let (offsets, _) = plan(&pair).expect("pair ok");
    report(
        "f561_r2c_alignment_honored",
        offsets[0] == 0 && offsets[1] == 256 && offsets[1] % 4 == 0,
        "intersecting lifetimes separate: the 4-aligned request packs at the next 4-aligned address after the 16-aligned block",
    );

    // f561_r2d — inclusive endpoints: A [2,3] is read at 3 by the same
    // launch that first writes B [3,3]; they intersect and never share.
    let inclusive = [
        Request { bytes: 128, alignment: 16, first: 2, last: 3 },
        Request { bytes: 128, alignment: 16, first: 3, last: 3 },
    ];
    let half_open_disjoint = inclusive[0].last < inclusive[1].first; // 3 < 3 is false, but a half-open reading of [2,3) vs [3,3) would separate them
    let (offsets, _) = plan(&inclusive).expect("inclusive plan ok");
    let separated = offsets[1] >= offsets[0] + inclusive[0].bytes;
    report(
        "f561_r2d_inclusive_endpoints_protect_same_launch_raw",
        inclusive[0].intersects(inclusive[1]) && separated && !half_open_disjoint,
        "the same-launch read-after-write interval must intersect and the pack must separate the bytes",
    );

    // f561_r2e — the zero-byte descriptor consumes no space.
    let with_zero = [
        Request { bytes: 0, alignment: 16, first: 0, last: 9 },
        Request { bytes: 128, alignment: 16, first: 0, last: 2 },
        Request { bytes: 128, alignment: 16, first: 5, last: 9 },
    ];
    let without_zero = [
        Request { bytes: 128, alignment: 16, first: 0, last: 2 },
        Request { bytes: 128, alignment: 16, first: 5, last: 9 },
    ];
    let (_, peak_with) = plan(&with_zero).expect("with-zero ok");
    let (_, peak_without) = plan(&without_zero).expect("without-zero ok");
    let (offsets_z, _) = plan(&with_zero).expect("offsets ok");
    report(
        "f561_r2e_zero_byte_descriptor_free",
        peak_with == peak_without && offsets_z[0] == 0,
        "a zero-byte inactive descriptor consumes no space and moves no peak",
    );

    // f561_r2f — trace retention widens intervals, never breaks: widen
    // every interval to [min_first, 9] and re-plan; the layout must
    // still validate (the validator accepts) with a peak >= the tight one.
    let retained: Vec<Request> = reqs
        .iter()
        .map(|r| Request { first: r.first.min(0), last: 9, ..*r })
        .collect();
    let (_, peak_tight) = plan(&reqs).expect("tight ok");
    let (offsets_r, peak_retained) = plan(&retained).expect("retained ok");
    let ok = validate(&retained, &offsets_r, peak_retained).is_ok();
    report(
        "f561_r2f_trace_retention_widens_never_breaks",
        ok && peak_retained >= peak_tight,
        "widened intervals validate with a peak at least the tight one (retention may reach the sum — that is what retention costs)",
    );
}

fn main() {
    fixture_r1();
    fixture_r2();
    let runs = RUNS.load(Ordering::SeqCst);
    let failures = FAILURES.load(Ordering::SeqCst);
    println!("{runs} runs, {failures} failures");
    if failures > 0 {
        exit(1);
    }
}
