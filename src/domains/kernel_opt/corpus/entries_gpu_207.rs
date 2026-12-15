//! Batch 529 — the mlx-serve PR #1692 delta batch `kernel_opt` half
//! (`entries_gpu_207`; Plan 526 / Research 526, verdict gate session
//! `d98839be-7891-4e6f-b9be-d709d90e5fef` r1 REVISE, corrections folded;
//! the T1 named reads are the gate's amendment mechanism — the F
//! rule-vs-face read CLEARED to `rust_perf` (`entries_174` R-F, the
//! allocation-init axis it was read against is `gpu_60`'s), and the I
//! face-or-drop read found the consumer axis ALREADY OWNED by
//! `joined-projection-in-place-stride-consumption` (`entries_gpu_97`,
//! B242) — I lands as a count-neutral face THERE this batch, never a
//! rule here). Source: ddalcu/mlx-serve PR #1692 @ pin
//! `77306c71d3e6b85711c0fe2f8af35250b40ffc76` (PR head via
//! `pull/1692/head`; merge commit `20c93352b763986b8a0401b96743b9f99750e2ba`,
//! MERGED 2026-12-12; MIT in-tree). T0 re-clone at the pin 2026-12-15,
//! all ten verdict quote sites re-verified EXACT.
//!
//! ONE rule — R-B `kv-address-range-partition-slab-resident-grid`
//! (MemoryAccess/Dispatch, NotBenchable-by-platform: M5 NAX `min_gen` 17,
//! the win metric lives in Apple's SLC hierarchy) — plus the G/H faces
//! (count-neutral riders on their owners `entries_gpu_148` /
//! `entries_gpu_126`, the face text lives there, never here) and the J
//! annotation (recorded in `entries_174`'s header, the `rust_perf` half).
//!
//! Fixture: `fixtures/b529_fixtures.rs` (compiled AND executed
//! standalone, debug AND -O, BEFORE entry).

use super::KernelRule;

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn entries() -> Vec<KernelRule> {
    vec![
        // ── R-B — the KV-address-range SLC partition. ─────────────────
        KernelRule {
            rule_id: "kv-address-range-partition-slab-resident-grid".to_string(),
            gpu_concept: r"MECHANISM (partition a long-context paired attention prefill by KV ADDRESS RANGE so every active threadgroup stays inside one cache-resident slab; category A — memory access, the partition-AXIS-CHOICE law beside gpu_86's two-knob structure): a single-pass attention walk over a KV working set larger than the slice cache (SLC) streams every KV line from DRAM once per query group. The law: partition the KV walk by ADDRESS RANGE — NSPLIT slices over the block universe per slice, each slice computing unnormalized f32 partials plus (max, sum) online-softmax statistics, a vectorized combine kernel merging the partials at the end — and ORDER THE GRID so all slices of one query group are adjacent in schedule (the 1D grid orders kvh → slice → query pair), making the concurrently-resident threadgroups share one SLC-resident KV address slab instead of striding the whole KV space in parallel. THE SPECIMEN (ddalcu/mlx-serve PR #1692 @ 77306c71, MIT in-tree, T0 re-clone 2026-12-15 quotes byte-verified; plugins/qwen4_exp/qsa/gather.zig): `qsaNaxRangeSplitCount` (:487-491) engages the arm only when `paired and q_len >= QSA_NAX_RANGE_MIN_Q (512) and kv_len >= QSA_NAX_RANGE_MIN_KV (32768)` — and the threshold constant's own comment (:483-485) is the regime law VERBATIM: 'Minimum KV length before SLC range-slicing engages: below 32K (~32 MB per KV head) the working set already fits in SLC and single-pass `msv_qsa_nax_precise` stays untouched (avoiding both extra transient memory and softmax reordering on <=32K prompts).' `R=4` 'keeps each slice inside M5's SLC while balancing skewed real-world picks' (:479-481). THE LAUNCH (:572-576): `set_grid(r_cfg, h_kv * nsplit * nq_grp * 32, 2, qs[0])` with threadgroup (32, 2, 1) — the slice index is the FASTEST grid axis after the head, so the concurrent threadgroups of one query group walk the SAME slice's KV slab together; the partials are per-slice f32 `pacc [.., nsplit*256]` + `pml [.., nsplit*2]` (:553-555), and the COMBINE (:584-613) is a separate vectorized kernel over (pacc, pml) — the softmax reordering is CONTAINED: single-pass stays bit-path when below the threshold, the split path's reordering is the split path's own. THE PROBE LATCH (:170, `qsa_nax_range_failed` shared cell): a first-eval mismatch/non-finite latches the whole range arm OFF (separate from the single-pass NAX latch — the two arms fail independently), and the transient bytes are billed to admission (`qsaNaxRangeTransientBytes` :187-191, probe-only reads). MEASURED (source self-reported, provenance never a bar): +1.2–4.3% at 128K–1M cold prefill. THE PARTITION EXACTNESS (the fixture's falsifier bars): the range arithmetic partitions [0, tot_blk) exactly — no overlap, no gap at every NSPLIT boundary; empty slices are legal and carry (-inf, 0) partials that the combine ignores. DEDUP (T2 re-verified, 3+ vocabularies — range-split/partition/slice-combine/SLC): gpu_86 attention-partition-two-knob-shared-partial-workspace owns the TWO-KNOB structure (tile size = staging footprint vs partition size = partial count, partials carry online-softmax stats, final reduction to a common max — THE PARTIAL-FORMAT AXIS is its; THIS owns the partition-AXIS choice: the slice boundary is the KV ADDRESS RANGE, chosen so each partition is CACHE-RESIDENT, plus the grid ORDER that co-schedules a group's slices and the measured ≥32K engage threshold — compose cite carried); gpu_185 banded-launch-order-shares-weight-tiles (its delta note is OWED and carried here: gpu_185 PERMUTES launch order BIT-IDENTICALLY — a schedule-only change, the output bytes never move; B PARTITIONS THE WORK by address range with a softmax-reordering combine — the split path's bits differ from single-pass by construction; permutation vs partition, distinct) ; gpu_185's own rule body also owns the generic launch-order-as-pure-permutation law; split-reduction owners (gpu_01 split-reduction-scalar-prepass, gpu_06 row-dot-split-inner-axis-block-reduce) own the REDUCTION-SPLIT mechanics at fixed shapes — neither keys the split on cache residency; entries_gpu_95 partial-softmax-l-zero-empty-split-skip-flag owns the empty-partials skip flag (compose cite: the empty-slice (-inf, 0) arm is its flag's shape); attention-partition two-knob's workspace law and gpu_04's kv-window families are adjacent memory-access axes. The SCHEME is NAX-gated upstream (M5-class, min_gen 17) — the LAW transfers to any attention/prefill walk whose KV working set overflows a cache tier: partition by address range at the measured per-tier threshold, co-schedule a group's partitions, combine at the end, latch off on first mismatch, bill the transients. NotBenchable here (Apple-silicon SLC hierarchy; no CPU validator host prices the slab-residency win — the dial9/Batch-136 annotation class). REGIME: long-context prefill whose KV working set per head exceeds a cache tier (SLC/L2) — the per-head KV bytes are the measured threshold's unit (~32 MB per KV head at 32K). ANTI-REGIME: working sets already inside the tier (the source's own below-32K arm — the split pays transient memory AND softmax reordering for nothing); short prompts (MIN_Q 512); decode (the paired prefill gate); hardware without a shared slab tier between L1 and DRAM (the partition buys no co-residency). UPSTREAM: present at pin (MERGED — decision content only, never outbound-PR). Source: ddalcu/mlx-serve @ 77306c71 — gather.zig :479-491 (the thresholds + the regime comment), :538-613 (qsaNaxRangeSplit: the grid order + the partials + the combine), :170 (the failed latch), :187-191 (the transient billing); qsa_nax.metal QSA_NAX_RANGE_SPLIT + qsa_nax_range_combine.metal (the kernel pair). Batch 529 / Plan 526 / Research 526.".to_string(),
            ref_shape: r"// naive: ONE pass over the whole KV space per query group — every
// concurrently-resident threadgroup strides the FULL KV working set,
// so each KV line streams from DRAM once per group (nothing stays
// cache-resident), and the walk engages at every length because
// there is no threshold to refuse it.
fn prefill_naive(
    q: &[f32],
    kv: &[f32], // the whole KV working set, kv_len rows
    kv_len: usize,
    q_groups: usize,
    out: &mut [f32],
) {
    for g in 0..q_groups {
        for r in 0..256 {
            let mut acc = 0.0f32;
            // every group walks the ENTIRE KV span — the concurrently
            // resident groups stride different rows of the same lines
            for t in 0..kv_len {
                acc += q[g * 256 + r] * kv[t * 256 + r];
            }
            out[g * 256 + r] = acc;
        }
    }
}
".to_string(),
            opt_pattern: r#"// optimized: partition the KV walk by ADDRESS RANGE (NSPLIT=4
// slices over the block universe), each slice producing unnormalized
// f32 partials + (max, sum); the grid orders group -> slice so the
// concurrently-resident threadgroups of one group share one
// slab-resident KV span; a vectorized combine merges the partials.
// The engage threshold is the MEASURED regime condition: below it
// the working set already fits the tier and single-pass stays
// untouched (the source's own below-32K arm).
const NSPLIT: usize = 4;
const MIN_KV_FOR_SPLIT: usize = 32768; // ~32 MB per KV head
const MIN_Q_FOR_SPLIT: usize = 512;

struct Partials {
    /// per-slice unnormalized sums [group][slice][row]
    acc: Vec<Vec<Vec<f32>>>,
    /// per-slice (max, sum) statistics [group][slice]
    ml: Vec<(f32, f32)>,
}

fn split_count(q_len: usize, kv_len: usize) -> usize {
    if q_len < MIN_Q_FOR_SPLIT || kv_len < MIN_KV_FOR_SPLIT {
        1 // below the measured threshold: single-pass stays untouched
    } else {
        NSPLIT
    }
}

/// the range arithmetic partitions [0, kv_len) exactly — no overlap,
/// no gap; an empty slice carries (-inf, 0) and the combine ignores it.
fn slice_bounds(kv_len: usize, nsplit: usize) -> Vec<(usize, usize)> {
    let per = kv_len.div_ceil(nsplit);
    (0..nsplit)
        .map(|s| {
            let lo = s * per;
            let hi = lo.max(kv_len.min((s + 1) * per));
            (lo, hi)
        })
        .collect()
}

fn prefill_slab_partitioned(
    q: &[f32],
    kv: &[f32],
    kv_len: usize,
    q_groups: usize,
    out: &mut [f32],
) -> Option<Partials> {
    let nsplit = split_count(q_groups * 256, kv_len);
    if nsplit == 1 {
        return None; // the single-pass path, untouched (no reordering)
    }
    let bounds = slice_bounds(kv_len, nsplit);
    // exactness: the slices tile [0, kv_len) with no overlap/gap
    let mut cursor = 0usize;
    for (lo, hi) in &bounds {
        assert_eq!(*lo, cursor, "gap/overlap at a slice boundary");
        cursor = *hi;
    }
    assert_eq!(cursor, kv_len, "the slices must cover the whole span");

    let mut p = Partials {
        acc: vec![vec![vec![0.0f32; 256]; nsplit]; q_groups],
        ml: vec![(f32::NEG_INFINITY, 0.0f32); q_groups * nsplit],
    };
    // the grid ORDER is the co-residency law: group -> slice is the
    // schedule order, so one group's slices run adjacent in time and
    // share the slab (modeled flat: group-major, slice-minor).
    for g in 0..q_groups {
        for (s, (lo, hi)) in bounds.iter().enumerate() {
            if lo >= hi {
                continue; // an empty slice: (-inf, 0), combine ignores
            }
            for r in 0..256 {
                let mut acc = 0.0f32;
                for t in *lo..*hi {
                    acc += q[g * 256 + r] * kv[t * 256 + r];
                }
                p.acc[g][s][r] = acc;
            }
            p.ml[g * nsplit + s] = (0.0, *hi as f32 - *lo as f32);
        }
    }
    Some(p) // the caller's combine kernel merges (acc, ml) per group
}
"#.to_string(),
        },
    ]
}
