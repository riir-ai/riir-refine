//! Batch 499 — the B497/B498 remainder pool slice, rule half (Plan
//! 476). THREE rules from the 12-12 delta-sweep staged pool
//! (`.distill/001_mining_queue_snapshot.md`): vllm 6f7845a9+595f3236 /
//! tensorfold ec584914+ab441877+035a78e7 / uzu 858e82a. T0 clones
//! `.raw/b499-*` 2026-12-12, all pins ancestor-verified (vllm merged
//! into main; drifts +32/+24/+15), licenses verified (Apache-2.0 ×2 /
//! MIT). EVERY quote byte-verified at the pin; TWO staged-quote
//! corrections carried (R1's 9-15 rows is the title band not a code
//! bound — census-gated <= 33; R3's clamp is 5..=16 — the body's
//! 8..16 superseded by the folded follow-up). NOTHING INVENTED:
//! ORIGINAL Rust CPU-twin fixtures only (the transcription law) — all
//! three rules NotBenchable-by-platform, no GOAT cells owed
//! (asserted). Fixture: `fixtures/b499_fixtures.rs` (standalone debug
//! AND -O).

#![allow(dead_code)]

use crate::domains::kernel_opt::KernelRule;

#[allow(clippy::too_many_lines)]
pub fn entries() -> Vec<KernelRule> {
    vec![
        // ── Dispatch — a clustered top-k variant is admitted past its
        // fixed fast arm ONLY by a measured occupancy census, cached
        // per (device, TopK, dtype) as count + 1, refusing WITHOUT
        // caching on probe error; the correctness twin pins the
        // cluster sync discipline ──
        // Source: vllm-project/vllm @ 6f7845a9 (#70394, merged) +
        // 595f3236 (#73607, merged), Apache-2.0.
        KernelRule {
            rule_id: "cooperative-topk-cluster-occupancy-admission".to_string(),
            gpu_concept: "MECHANISM (the cluster-occupancy census admission law for the cooperative top-k kernel; category Dispatch — launch admission): a clustered variant of the fused top-k activation reduction — ONE 8-CTA thread-block cluster per row on SM90+ parts (the cluster splits one row's reduction across 8 CTAs with a fixed in-cluster role partition) — is admitted for row counts beyond its fixed fast arm ONLY BY A MEASURED OCCUPANCY CENSUS, never by a static capability check. The host probes the EXACT kernel with cudaOccupancyMaxActiveClusters at its real smem footprint and cluster shape, caches the answer per (device, TopK, dtype), and takes the CS8 form only when all of the batch's row clusters co-reside in one wave: 'Use CS8 when all row clusters can reside on the device together' (vllm #70394 @ 6f7845a9, Apache-2.0, merged). The cache and its encoding are the source's own: 'Co-resident 8-CTA clusters per (device, TopK, dtype), cached as count + 1' — count + 1 so a stored 0 means NOT QUERIED; the fit predicate is cs8_clusters_fit == rows <= census, and the merged dispatch reads `num_rows <= 33 && cs8_clusters_fit(...)`. THE STAGED-QUOTE CORRECTION THIS RULE CARRIES: the '9-15 rows' figure is the PR TITLE band, never a code bound — the census decides per device (a small-smem part or a wide TopK can census below 9; a large part fits 33), so quoting the band as a dispatch bound is wrong at both edges. ERROR PATH: any cudaOccupancyMaxActiveClusters failure answers the smaller-cluster form WITHOUT caching — a transient probe error must never poison the (device, TopK, dtype) key, so the next dispatch re-queries and a later good probe populates the key. CORRECTNESS TWIN (vllm #73607 @ 595f3236, merged — the sync discipline the clustered form must keep or the fast arm reads garbage): the cluster's cross-CTA waits are ALL-THREAD ACQUIRE mbarrier waits — never lane-0 + __syncwarp, which synchronizes execution but not TMA write-visibility (the async proxy's writes are not ordered by an execution-only barrier); the cross-proxy handoff publishes with fence_proxy_async(space_shared) BEFORE the handoff barrier arrives; and barrier INITIALIZATION enumerates the [pass][stage] slots — never a flattened prefix that leaves the later pass's stage barriers uninitialized (a consumer waiting an uninitialized barrier reads an undefined phase). DECISION CONTENT: the enforcement site is the host dispatch (form choice per batch), the probe runs ONCE per (device, TopK, dtype) per process, and every refusal falls back to the incumbent smaller-cluster form unchanged — the census never touches the fallback's bytes. REGIME: SM90+ parts running the clustered top-k at decode batch sizes near the census boundary, where the CS8 form's wider per-row parallelism pays only while the whole batch's clusters co-reside in one wave. ANTI-REGIME: pre-SM90 (no clusters — the variant is not built); probe-error keys (smaller-cluster form, uncached); row counts past the merged <= 33 band (the incumbent tiled form regardless of census). KINSHIP (compose-cite, never merge/re-own): occupancy-keyed-value-split-register-budget-ladder (gpu_94, B425) is the SM-ARITHMETIC admission genus — a launch budget derived from register/smem shape; THIS is the measured-probe pole (cudaOccupancyMaxActiveClusters answers what arithmetic cannot), compose both directions; cluster-dims-strands-remainder-SMs (gpu_172, B425) owns the cluster LAUNCH GEOMETRY hazard (fixed cluster dims strand the DSMEM-unwired SMs) — THIS admits per device so the cluster form never launches where it would strand, compose; the gpu_07 row (in-cluster role partition) owns the INSIDE-CLUSTER execution shape this admission gates — compose; radix-select-ordered-key-topk (gpu_20, B107) + the gpu_142 row own the top-k SELECTION machinery this kernel serves (the cluster splits the reduction those rules made deterministic) — compose; gpu_09 + gpu_102 carry the CO-RESIDENCY PHRASING class (occupancy/wave-fit phrasing without a runtime probe) — phrasing kinship, never a mechanism re-own. Grade B−. NotBenchable-by-platform: cluster launch does not exist on sm_89 or Metal, and the corpus validator prices CPU ns/iter + allocs — an occupancy-census admission has no CPU-benchable axis (the Batch-485/493/496 validator-axis disclosure posture); NO GOAT cells owed, asserted (the plan pre-registered none; the taxonomy read re-asserts it). P113: merged upstream — decision content, never a PR (both commits verified merged into vllm main). Source: vllm-project/vllm @ 6f7845a9 (#70394) — the CS8 clustered top-k dispatch + its occupancy census + cs8_clusters_fit; the correctness twin @ 595f3236 (#73607) — the cluster sync fixes over the same kernels; both Apache-2.0; T0 clone .raw/b499-vllm 2026-12-12, pin ancestor-verified (drift +32), quotes byte-verified at the pin, clone removed at the landing commit. Quotes verbatim at the pin. Batch 499 / Plan 476.".to_string(),
            ref_shape: r"// ref_shape: the clustered top-k variant is admitted on a STATIC
// capability check — sm >= 90 means thread-block clusters exist, so
// EVERY row count takes the 8-CTA cluster form with no occupancy
// census. On a part where 8-CTA clusters do not all co-reside in one
// wave (a smaller smem budget, a wider TopK, another dtype), rows
// beyond the real census serialize into partial waves — exactly the
// slow path the census exists to avoid — and the launch shape is a
// guess, never a measurement.
#![allow(dead_code)]

pub struct StaticCaps {
    pub sm_major: u32,
}

impl StaticCaps {
    // capability != occupancy: clusters existing says nothing about
    // how many co-reside.
    pub fn use_cs8(&self, _rows: i32) -> bool {
        self.sm_major >= 90
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum TopkForm {
    Cs8Cluster,     // one 8-CTA cluster per row
    SmallerCluster, // the form the census would have chosen
}

pub fn dispatch_static(caps: &StaticCaps, rows: i32) -> TopkForm {
    if caps.use_cs8(rows) {
        TopkForm::Cs8Cluster
    } else {
        TopkForm::SmallerCluster
    }
}

pub struct WaveCensus {
    // never measured in this shape: one guess for the whole device.
    pub co_resident_clusters: i32,
}

pub fn rows_in_one_wave(census: &WaveCensus, rows: i32) -> bool {
    rows <= census.co_resident_clusters
}
"
            .to_string(),
            opt_pattern: r"// opt_pattern: admission is a MEASURED occupancy census —
// cudaOccupancyMaxActiveClusters probed on the exact kernel at its
// real smem/cluster shape, cached per (device, TopK, dtype) as
// count + 1 (a stored 0 = the not-queried sentinel); the CS8 form is
// taken only when ALL of the batch's row clusters co-reside in one
// wave, and a probe error refuses WITHOUT caching so a transient
// failure never poisons the key. The merged dispatch is
// num_rows <= 33 && cs8_clusters_fit(...) — the census decides per
// device.
#![allow(dead_code)]

use std::sync::atomic::{AtomicI32, Ordering};

pub const MAX_DEVICES: usize = 64;
pub const COMBOS: usize = 6; // TopK x dtype key slots

pub struct ClusterCensusCache {
    slots: [[AtomicI32; COMBOS]; MAX_DEVICES],
}

#[derive(Clone, Copy, Debug)]
pub enum Probe {
    Ok(i32), // co-resident 8-CTA clusters
    Err,     // any cudaOccupancyMaxActiveClusters failure
}

impl ClusterCensusCache {
    pub fn new() -> Self {
        Self {
            slots: std::array::from_fn(|_| std::array::from_fn(|_| AtomicI32::new(0))),
        }
    }

    // cs8_clusters_fit: rows <= the cached census; the probe runs ONCE
    // per (device, combo) — count + 1 keeps 0 as the sentinel; the
    // error arm refuses and leaves the slot at 0 (re-queried later).
    pub fn clusters_fit(
        &self,
        device: usize,
        combo: usize,
        rows: i32,
        probe: &mut dyn FnMut() -> Probe,
    ) -> bool {
        let slot = &self.slots[device][combo];
        let mut cached = slot.load(Ordering::Relaxed);
        if cached == 0 {
            match probe() {
                Probe::Ok(census) => {
                    slot.store(census + 1, Ordering::Relaxed);
                    cached = census + 1;
                }
                Probe::Err => return false, // refuse; DO NOT cache the error
            }
        }
        rows <= cached - 1
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum TopkForm {
    Cs8Cluster,
    SmallerCluster,
}

pub fn dispatch_form(
    cache: &ClusterCensusCache,
    device: usize,
    combo: usize,
    num_rows: i32,
    probe: &mut dyn FnMut() -> Probe,
) -> TopkForm {
    if num_rows <= 33 && cache.clusters_fit(device, combo, num_rows, probe) {
        TopkForm::Cs8Cluster
    } else {
        TopkForm::SmallerCluster
    }
}
"
            .to_string(),
        },
        // ── MemoryAccess — a weight-only projection's per-lane
        // byte-granular loads re-express the IDENTICAL arithmetic over
        // quad vector word loads; the fold tree is remapped so bits
        // are identical by construction, and the regime carve keys on
        // the WHOLE projection's row count ──
        // Source: ashhart/tensorfold @ ec584914 + ab441877 +
        // 035a78e7, Apache-2.0.
        KernelRule {
            rule_id: "wide-load-weight-only-projection".to_string(),
            gpu_concept: "MECHANISM (the wide-load weight-only projection law; category MemoryAccess — load granularity): a weight-only projection (x resident, w streamed) whose lanes pay PER-LANE BYTE-GRANULAR LOADS — 1-2 bytes per weight, one lane load per element — is re-expressed over QUAD VECTOR WORD LOADS with bit-identical results: a 4-lane quad owns one weight group and loads 8-element chunks as words PER FORMAT (x always 16-byte words; w 16/8/4 bytes by element size — the TF_WIDE_WORDS macro: count == 4 -> 16B / count == 2 -> 8B / else 4B), and the SIMD fold tree is REMAPPED, not re-derived: the tree's offsets 16 and 8 become cross-quad shuffle_xor 2 and 1, and offsets 4, 2 and 1 run in registers, always with the lane's own value on the left — 'Every virtual lane performs the same FMAs on the same pairs in the same k order as tf_wo_partial.' (commit body ec584914), 'Group partials are added to the total in group order.' — every lane's partial stream is the scalar kernel's stream, so the bits are identical BY CONSTRUCTION, never by tolerance. ADMISSION: 'K % 8 == 0 and 16-byte aligned x and w, so each chunk is whole and its words are aligned' — a ragged tail chunk would re-derive the order, so it refuses to the scalar lane. ENV LAW: TF_QWEN4_METAL_PROJECTION=scalar demotes to the per-lane scalar path; 'unset or blank keeps the default, and every other value is refused at Metal startup' — no silent aliasing of junk settings, a typed refusal BEFORE any encode. THE ADOPTION ARC IS THE DECISION CONTENT (three commits, one law): ec584914 landed the wide path; ab441877 flipped it default at every row count; 035a78e7 RE-CARVED it to rows 1..=4 — 'Use the whole projection's row count so a short tail of a large prompt keeps main's tiled dispatch': the posture keys on the WHOLE projection's row count, never the chunk's, so a 1-row tail chunk of a 129-row projection stays tiled (the whole-projection count is what the tiled schedule was tuned on). REGIME: small-row weight-only projections on Metal (rows 1-4 — the few-row regime where load issue, not arithmetic, is the wall) with K % 8 == 0 and 16-byte aligned operands. ANTI-REGIME: the byte-in-flight ceiling regime (gpu_159 — where widening loses by the occupancy trade; compose both directions); rows >= 5 (the tiled incumbent); ragged K or unaligned operands (the scalar lane); any non-default non-scalar env value (refused loud). KINSHIP (compose-cite, never merge/re-own): bytes-in-flight-concurrency-not-prefetch-ahead (gpu_159, B379) is the ADJACENT-ANTI — the ceiling regime where widening loses; THIS owns the below-ceiling small-row regime; compose both directions; the gpu_01 + gpu_09 rows own the shuffle/butterfly mechanics and the bit-identity fold-order contract this remap must preserve — compose; rust_perf entries_138 simd-u16-div255-shift-add (the quad-vector class) + entries_04 unaligned-word-load (the load-count genus) — sibling vocabulary across domains, compose; fewrow-mma-fragment-matvec-silicon-tiered-dispatch (gpu_119, B409) owns the few-row regime pole — compose. Grade B+ (staged B — the T0 found the mechanism AND the adoption arc complete, but ZERO quoted numbers in-source: the win metric is Metal GPU load issue and the commits carry no timings, so the honest hold keeps the staged grade rather than manufacturing a number). NotBenchable-by-platform: the win is Metal GPU load issue; the corpus validator prices CPU ns/iter + allocs and cannot price a load-count change on a GPU (the Batch-475 scalar-u16-lanes precedent is the taxonomy owner; the Batch-485/493/496 validator-axis disclosure posture); NO GOAT cells owed, asserted — the bit-identity CPU fixture IS the falsifier (a wrong tree breaks bit equality at the fixture, the only honest CPU-side claim). The deciding Metal cell is TRACKED as .issues/279 (the B499 Metal-cell tracked unblock — a bmo/amo idle-window bench re-prices this grade; until that cell runs, the grade stands honest-not-benchmarked, never benchmarked-by-proxy). P113: merged upstream — decision content, never a PR (all three commits verified merged into tensorfold main). Source: ashhart/tensorfold @ ec584914 + ab441877 + 035a78e7 (one 3-commit arc: body + default flip + regime keep), Apache-2.0 — the Metal weight-only projection dispatch, TF_WIDE_WORDS, the TF_QWEN4_METAL_PROJECTION seam; T0 clone .raw/b499-tensorfold 2026-12-12, pins ancestor-verified (drift +24), quotes byte-verified at the pin, clone removed at the landing commit. Quotes verbatim at the pin. Batch 499 / Plan 476. ENV-LAW CORROBORATION FACE (Batch 518 / Plan 494, count-neutral - four more instances this window, all verified at THIS batch T0 via git show, Apache-2.0): tensorfold @ c8f3ddd4 (the strict DFlash2 flag: exactly 0 or 1, blank and malformed values refused at startup by name) + @ 0631267f (TF_EXL3_PREFILL_TENSOROPS took empty or whitespace-only text as unset, so a malformed setting quietly kept the default path - its rule now refuses blank text at startup and in the reader; 0 and 1 are unchanged) + @ a050845f (TF_QWEN35_CUDA_TAIL: the strict forms row + the blank_default = false contract) + @ 2e334aad (the TF_DFLASH2_PRUNED_VOCAB cap-keyed admission with the strict env row).".to_string(),
            ref_shape: r"// ref_shape: every virtual lane of the weight-only projection
// loads its weights ONE ELEMENT AT A TIME — byte-granular per-lane
// loads (1-2 bytes per weight, a lane load per element) — so a
// K-element row costs K tiny loads per operand regardless of element
// size, and the lane folds its partials without any word-load reuse.
#![allow(dead_code)]

pub struct LaneLoadCensus {
    pub element_loads: usize, // the cost axis: one load per element
}

// one lane, one row: the w elements (u16 here) are indexed one by
// one, 2 bytes per load, in k order.
pub fn scalar_row_dot(x: &[f32], w: &[u16]) -> (f32, LaneLoadCensus) {
    let mut acc = 0.0f32;
    let mut loads = LaneLoadCensus { element_loads: 0 };
    for k in 0..x.len() {
        let prod = x[k] * f32::from(w[k]);
        loads.element_loads += 1; // one tiny load per weight
        acc += prod;
    }
    (acc, loads)
}
"
            .to_string(),
            opt_pattern: r#"// opt_pattern: the IDENTICAL arithmetic re-expressed over quad
// vector word loads — a 4-lane quad owns one weight group and loads
// 8-element chunks as words PER FORMAT (x always 16-byte; w 16/8/4
// bytes by element size — TF_WIDE_WORDS: count == 4 -> 16B / count ==
// 2 -> 8B / else 4B), with the fold tree REMAPPED so every virtual
// lane performs the same FMAs on the same pairs in the same k order
// (cross-quad shuffle_xor 2 then 1; offsets 4, 2, 1 in registers,
// own value left; group partials in group order) — bits identical by
// construction. Admission: K % 8 == 0, 16-byte aligned x and w, and
// rows 1..=4 keyed on the WHOLE projection's row count.
#![allow(dead_code)]

pub const QUAD: usize = 4; // lanes per quad; one quad owns one weight group

// TF_WIDE_WORDS: the word byte count per weight format.
pub fn wide_words(w_elem_bytes: usize) -> usize {
    match w_elem_bytes {
        4 => 16,
        2 => 8,
        _ => 4,
    }
}

// word-granular row fold: the quad loads its 8-element chunk as whole
// words; lane l owns elements 2l, 2l+1 and walks them in k order —
// the same pair FMAs the scalar lane walked, same tree, same bits.
pub fn quad_row_fold(x: &[f32], w: &[u16]) -> f32 {
    let chunks = x.len() / 8;
    let mut lane_tot = [0.0f32; QUAD];
    for c in 0..chunks {
        let b = c * 8;
        for l in 0..QUAD {
            let i0 = b + 2 * l;
            let pair = x[i0] * f32::from(w[i0]) + x[i0 + 1] * f32::from(w[i0 + 1]);
            lane_tot[l] += pair; // group partials in group order
        }
    }
    // the tree's offsets 16 and 8 became shuffle_xor 2 and 1
    let a0 = lane_tot[0] + lane_tot[2];
    let a1 = lane_tot[1] + lane_tot[3];
    a0 + a1 // shuffle_xor 1, own value left
}

pub struct WideAdmission {
    pub projection_rows: i64, // the WHOLE projection's row count
    pub k: usize,
    pub aligned16: bool,
}

pub fn wide_admits(a: &WideAdmission) -> bool {
    a.k % 8 == 0 && a.aligned16 && a.projection_rows >= 1 && a.projection_rows <= 4
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum WordSetting {
    Wide,
    Scalar,
}

pub fn parse_word_setting(env: Option<&str>) -> Result<WordSetting, String> {
    match env {
        // unset or blank keeps the default
        None | Some("") => Ok(WordSetting::Wide),
        Some("scalar") => Ok(WordSetting::Scalar),
        // every other value is refused at Metal startup
        Some(other) => Err(format!(
            "TF_QWEN4_METAL_PROJECTION={other}: refused at Metal startup"
        )),
    }
}
"#
            .to_string(),
        },
        // ── Compute — the top-k merge's O(k^2) winners-ahead ranking
        // loop becomes a bitonic sort over the already-packed
        // total-order key; order-equivalent by construction, ties stay
        // lowest-column-first, zero padding sorts last, and the host
        // slice count is two threadgroups per core clamped 5..=16 ──
        // Source: trymirai/uzu @ 858e82a (#1416, merged), MIT.
        KernelRule {
            rule_id: "topk-merge-bitonic-replaces-quadratic-ranking".to_string(),
            gpu_concept: "MECHANISM (the bitonic top-k merge law; category Compute — selection merge): the sorted top-k emit that ranked its k collected winners with a nested O(k^2) winners-ahead counting loop (for each winner, count the strictly greater keys, place at that rank — k^2 comparisons per merge per decode step) is replaced by a BITONIC SORT over the ALREADY-PACKED total-order key — score in the high half, INVERTED slot in the low half (HALF_MASK - slot) — zero-padded to the power-of-two threadgroup width, exchanging through simd shuffle below SIMD width and a double-buffered threadgroup exchange above (the dead radix histograms reused as the exchange buffer), lanes < k emitting by decoding the sorted key's slot field. ORDER-EQUIVALENT BY CONSTRUCTION: the slot-in-low-half makes all k encoded keys distinct, so the descending sort position IS the winners-ahead count — no counting loop needed; 'Low half is HALF_MASK - slot, so equal keys sort by ascending slot (column order).' keeps the tie contract (lowest column first); padding 0 sorts last ('// Bitonic sort, one uint per thread, descending in lid; exact for distinct values, zero padding ends up last.', uzu #1416 @ 858e82a, MIT, merged, ancestor of tag 0.7.14). MEASURED (upstream, M5 Max): '- Merge: bitonic sort replaces O(k²) ranking', '- Merge 22.2 → 7.5 µs', '- Slice 31.0 → 23.2 µs (M5 Max, batch 8)', '- M5 10-core: up to −28 % at batch 16/32'. THE THREE STATIC REGIME GUARDS ship as compile-time asserts in the kernel: the threadgroup width is a power of two; k <= the threadgroup width; 2 * threadgroup fits the histogram space (the exchange reuses that scratch — '// The histograms are dead here; the sort uses them as its double-buffered exchange.'). THE COMPANION HOST AXIS: the slice count is two threadgroups per core clamped 5..=16 so the slice launch fits one wave (no 42-slices-on-40-cores partial-second-wave tail) and the merge input stays bounded at 16k (slices * k <= 16k); THE STAGED-QUOTE CORRECTION THIS RULE CARRIES: the commit BODY's first pass said 8..16, but the folded follow-up landed 5..=16 — carry 5..=16 as authoritative and cite the body value as superseded. DECISION CONTENT: the enforcement site is the kernel's merge phase (the sort replaces the ranking loop) + the host slice formula; the packed-key encoding is unchanged — only the ranking mechanism under it moves. REGIME: sorted top-k emits whose k winners are already collected into packed total-order keys at the decode merge phase, threadgroup widths a power of two, k <= TG. ANTI-REGIME: k > TG (the static guard refuses); non-power-of-two threadgroup (the static guard refuses); keys not already packed with the inverted-slot low half (the order-equivalence argument needs the total-order key); histogram scratch smaller than 2 * TG. KINSHIP (compose-cite, never merge/re-own): cross-simd-bitonic-alternating-bank-exchange (gpu_13, B337) owns the exchange's BARRIER DISCIPLINE (the alternating bank-exchange network's sync shape) — THIS owns the merge-phase ranking replacement and is the simpler instance of the same exchange mechanisms; compose; radix-select-ordered-key-topk (gpu_20, B107) owns the packed-key radix-select this kernel's slice phase feeds, and its B493 rider (deterministic-scan-tie-rank-replaces-atomic-compaction, gpu_187) annotates the winners_ahead mechanism THIS replaces — the rider annotation rides with this landing, compose; register-width-topk (gpu_64) + group-limited-selection-typed-route-refusals-sass-identity (gpu_189, B496) are the top-k family neighbors (the register-resident and group-limited selection poles) — compose, family mapping not mechanism overlap. Grade B. NotBenchable-by-platform: the quoted numbers are M5-class Metal timings and the corpus validator prices CPU ns/iter + allocs (the Batch-493/496 family precedent, the validator-axis disclosure posture); NO GOAT cells owed, asserted — the CPU fixture pins order-equivalence, the tie contract, zero-padding and the host formula, never a timing claim. The deciding Metal cell is TRACKED as .issues/279 (the B499 Metal-cell tracked unblock — a bmo/amo idle-window bench re-prices this grade; until that cell runs, the grade stands honest-not-benchmarked, never benchmarked-by-proxy). P113: merged upstream — decision content, never a PR (858e82a verified merged, an ancestor of tag 0.7.14). Source: trymirai/uzu @ 858e82a (#1416, merged) — the top-k Metal kernel merge phase + the host slice retune; MIT; T0 clone .raw/b499-uzu 2026-12-12, pin ancestor-verified of tag 0.7.14 (drift +15), quotes byte-verified at the pin, clone removed at the landing commit. Quotes verbatim at the pin. Batch 499 / Plan 476. FACE (Batch 626, Plan 613 / Research 617 — the fused-stats bitonic, the Issue-940 tie-rule instance, count-neutral, refract @ 710fa4f3): the qwen3.8 decode head merges THIS rule's bitonic top-k with the FULL-VOCAB stats in the SAME reduction — qwen38_gdn.metal:9209 q38_bitonic_sort_256 (in-threadgroup, K capped 64→128), :9550 qwen38_topk_splitv_stats_stage1_f32 whose header names the fusion ('Split-V GPU Top-K + Full-Vocab sum_exp(inv_temp * (z - max_z))'), penalties applied GPU-side; barriers only at j>=64/k>64, simdgroup_barrier below. The tie rule is pinned first-index, verbatim :9226: 'const bool v1_better = (v1 > v0) || (v1 == v0 && id1 < id0);' — the Issue-940 first-index face, load-bearing because the consumer reads the sorted order. The host twin (hybrid_photon.zig:3906-3908: 'Single-token decode with GPU Bitonic Split-V Top-K + full-vocab sum_exp (and optional GPU penalties). Eliminates ~1 MB/step CPU FP32 logit scans on non-greedy single-stream decode!'). Count-neutral.".to_string(),
            ref_shape: r"// ref_shape: the sorted top-k emit ranks its k collected winners
// with a nested O(k^2) winners-ahead counting loop — for each
// winner, count how many other winners carry a strictly greater
// packed key, then place it at that rank. k^2 comparisons per merge,
// every decode step.
#![allow(dead_code)]

pub const HALF_BITS: u32 = 16;
pub const HALF_MASK: u32 = 0xFFFF;

pub fn pack(score: u16, slot: u16) -> u32 {
    ((score as u32) << HALF_BITS) | (HALF_MASK - slot as u32)
}

// O(k^2): the rank of winner i is the count of winners ahead of it;
// the packed keys are distinct, so one winner per rank.
pub fn winners_ahead_emit(keys: &[u32], k: usize) -> Vec<u32> {
    let mut ranked = vec![0u32; k];
    for &ki in keys.iter().take(k) {
        let mut ahead = 0usize;
        for &kj in keys.iter().take(k) {
            ahead += (kj > ki) as usize;
        }
        ranked[ahead] = ki;
    }
    ranked
}

pub fn unpack_slot(key: u32) -> u16 {
    (HALF_MASK - (key & HALF_MASK)) as u16
}
"
            .to_string(),
            opt_pattern: r#"// opt_pattern: the same emit becomes a BITONIC SORT over the
// already-packed total-order key — zero-padded to the power-of-two
// threadgroup width, simd-shuffle exchanges below SIMD width and a
// double-buffered threadgroup exchange above (the dead radix
// histograms reused as the exchange buffer); lanes < k emit by
// decoding the sorted key's slot field. Order-equivalent by
// construction: the slot-in-low-half makes all k keys distinct, so
// the descending sort position IS the winners-ahead count; ties stay
// lowest-column-first; zero padding sorts last.
#![allow(dead_code)]

pub const TG: usize = 128; // power-of-two threadgroup width
pub const TOPK: usize = 64;
pub const SIMD_WIDTH: usize = 32; // shuffle below this, TG exchange above
pub const HIST_SPACE: usize = 256; // 2 * TG fits the histogram space

const _: () = assert!(TG.is_power_of_two(), "threadgroup width must be a power of two");
const _: () = assert!(TOPK <= TG, "k must fit the threadgroup");
const _: () = assert!(2 * TG <= HIST_SPACE, "2*TG must fit the histogram space");

pub const HALF_BITS: u32 = 16;
pub const HALF_MASK: u32 = 0xFFFF;

pub fn unpack_slot(key: u32) -> u16 {
    (HALF_MASK - (key & HALF_MASK)) as u16
}

// one uint per thread, descending in lid; exact for distinct values,
// zero padding ends up last. Below SIMD_WIDTH the exchange is a simd
// shuffle; above it the double-buffered threadgroup exchange (in
// this CPU twin, the same compare-exchange over a buffer swap).
pub fn bitonic_desc(a: &mut [u32]) {
    debug_assert!(a.len().is_power_of_two());
    let n = a.len();
    let mut k = 2usize;
    while k <= n {
        let mut j = k / 2;
        while j >= 1 {
            for i in 0..n {
                let partner = i ^ j;
                if partner > i {
                    let descending = (i & k) == 0;
                    let swap = if descending { a[i] < a[partner] } else { a[i] > a[partner] };
                    if swap {
                        a.swap(i, partner);
                    }
                }
            }
            j /= 2;
        }
        k *= 2;
    }
}

pub fn merge_emit(packed: &[u32], k: usize) -> Vec<u16> {
    debug_assert!(k <= TG);
    let mut padded = vec![0u32; TG]; // zero padding ends up last
    padded[..k].copy_from_slice(&packed[..k]);
    // the histograms are dead here; the sort uses them as its
    // double-buffered exchange (2*TG == the histogram space).
    bitonic_desc(&mut padded);
    padded[..k].iter().map(|&key| unpack_slot(key)).collect()
}

// host axis: two threadgroups per core clamped 5..=16 (the folded
// follow-up; the body's first-pass 8..16 superseded), >= 2k columns
// per slice, and slices * k <= 16k bounds the merge input.
pub fn host_slices(cores: usize, rows: usize, columns: usize, k: usize) -> usize {
    let by_cores = (2 * cores / rows.max(1)).max(5).min(16);
    by_cores.min(columns / (2 * k)).max(1)
}
"#
            .to_string(),
        },
    ]
}
