//! Batch 509 — the ttsort constant-time SIMD sorting-network distill
//! `rust_perf` half (Plan 489 / Research 517).
//!
//! Source: sortforge/ttsort @ 394c4b6902bc0845b470ab8f4ca02950bbbcd4fe
//! (v0.1.0, MIT OR Apache-2.0; 3 days old at the verdict — the pin is
//! load-bearing; T0 re-clone HEAD == pin verified at the batch, every
//! quote below byte-verified with git grep at the pin).
//!
//! FIVE rules — R1 the A− GOAT lead (BENCHABLE, the three-arm
//! pre-registered cell + the scoping law in-rule), R2/R3 B+
//! (BENCHABLE-shaped cells), R4/R5 the B/B− set:
//! - R1 `branchless-minmax-compare-exchange-sorting-network` (simd) —
//!   the branchless min/max compare-exchange + fixed-count
//!   bitonic/odd-even networks, const-N monomorphization, the
//!   scoping law, and the domain faces folded in-rule (XOR sign-bit
//!   map, descending-via-sort+reverse, the involutive XOR transform;
//!   the zero-XOR Lang 3-stage merge, the L1-tiled strided merge and
//!   the vertical-transpose VPM as the large-N extension notes).
//! - R2 `bit-sliced-radix-select-median` (simd) — the 2-bit
//!   vector-accumulator and 4-bit minterm-popcnt schedules, the
//!   branchless winning-digit pick, no copy; the `SEL_4B_MIN_N`_*
//!   crossovers transcribed as REGIME DATA.
//! - R3 `float-total-order-precomputed-key-transform` (arithmetic) —
//!   the Herf/ttsort twiddle in the PRECOMPUTED-KEY form only; the
//!   `total_cmp` call-site boundary in-rule.
//! - R4 `oblivious-butterfly-compaction` (simd) — the butterfly
//!   threshold rule + the ascending set-bit decomposition; the
//!   crypto-shaped CT regime disclosed, the auto-vectorized branchy
//!   forms the honest incumbents on the plain-perf axis.
//! - R5 `streaming-topk-sorted-pow2-accumulator` (complexity) — the
//!   fixed sorted accumulator over the `BinaryHeap` incumbent; the
//!   vertical register-tier variant cited as the extension note.
//!
//! DROPPED at authoring (the honest grade, reasons recorded):
//! - KV packed (key,index) wider-int sort — the pack-composite-key
//!   axis is ALREADY face-recorded count-neutral on `entries_431`
//!   (B501-s2: the zero-GC packed single-key sort, ids recovered from
//!   the packed low bits); the float-key half is R3's rule; a second
//!   owner would double-record the axis (the B402 prior-coverage
//!   class).
//! - SAD epu8 byte-count — the fix-space is x86-intrinsic-bound
//!   (`_mm256_sad_epu8`); portable Rust's mark-sum auto-vectorizes
//!   comparably, so no portable decision content remains. The SIMD
//!   count axis is cited in R4's notes.
//!
//! T0 correction of record: the verdict's anchor cite for
//! `xform_u32_scalar` named `src/ttsort_kv.inc` — the git grep at the
//! pin locates it at `src/ttsort_select.inc:97` (the kv file carries
//! `kv_flip_f32_impl` + `pack32_scalar`; all three carry the same
//! twiddle family, every quote below is from the verified site).
//!
//! Fixture: `fixtures/b509_perf_fixtures.rs` (standalone debug AND -O,
//! 24 arms green at both postures; the R1 scoping table and the R4
//! competitor table are printed DISCLOSURES — the Pareto record
//! belongs to the bench validator + the plan-489 T8 GOAT cell).

#![allow(dead_code)]

use crate::domains::rust_perf::PerfRule;

/// B509.
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn b509_rules() -> Vec<PerfRule> {
    vec![
        // ── R1 — the A− GOAT LEAD (dedup at landing HEAD `e6d6b9e08af6`:
        // `bitonic | sorting.network` ZERO hits in the rust_perf corpus;
        // the sole `compare.exchange` hit is entries_144's CAS-over-f64-bits
        // histogram — not sorting; the nine-rule sort family is all
        // call-site/key rules, none owns a network/compare-exchange
        // kernel; the kernel_opt GPU cousins are CITED NEVER RE-OWNED). ──
        PerfRule {
            rule_id: "branchless-minmax-compare-exchange-sorting-network".to_string(),
            name: "a small-N sort (fixed windows, median-of-k, draw-order, percentile filters, block-top picks) runs as a SORTING NETWORK of branchless min/max compare-exchanges — the compare-exchange is `(a.min(b), a.max(b))` (min/max IR ops, never a data-dependent branch + swap), the schedule is a bitonic / Batcher odd-even merge-exchange network with a FIXED data-independent comparison count (the direction test is index-driven `(i & k) == 0`, never value-driven), and at compile-time-known N the network monomorphizes + unrolls with no length dispatch — with the pre-registered SCOPING LAW: if the generic-slice `sort_unstable` arm ties and the const-N arm wins, the rule scopes to COMPILE-TIME-KNOWN N (the mechanism is monomorphization removing the length dispatch, never the network alone) and a blanket replace-sort-with-network is REFUSED; the honest incumbent is Rust ipnsort (`sort_unstable`), which already carries branchless small-sort networks — race it, never a naive insertion sort".to_string(),
            category: "simd".to_string(),
            buggy_code: r#"// THE BRANCHY COMPARE-EXCHANGE: the swap rides a data-dependent
// branch — mispredicted on random inputs (no predictor learns a
// random comparison), and the comparison count depends on the data
// (early exits, adaptive passes).
pub fn insertion_sort(x: &mut [i32]) {
    for i in 1..x.len() {
        let mut j = i;
        while j > 0 && x[j - 1] > x[j] {
            x.swap(j - 1, j); // data-dependent branch on EVERY compare
            j -= 1;
        }
    }
}

// The transposition pass: the same branchy compare, quadratic work.
pub fn odd_even_pass(x: &mut [i32]) {
    for i in (0..x.len() - 1).step_by(2) {
        if x[i] > x[i + 1] {
            x.swap(i, i + 1); // branchy: the predictor eats the random case
        }
    }
}

// A fixed window at a COMPILE-TIME-KNOWN N still pays the generic
// slice machinery — the length dispatch + comparator plumbing the
// monomorphized network removes.
pub fn window_median(buf: &mut [i32; 16]) -> i32 {
    buf.sort_unstable(); // generic machinery for a known N
    buf[8]
}
"#.to_string(),
            fixed_code: r#"// THE BRANCHLESS COMPARE-EXCHANGE: min/max IR ops — one fixed
// cost per exchange, no data-dependent branch on the comparison.
#[inline(always)]
fn cex(x: &mut [i32], i: usize, j: usize) {
    let lo = x[i].min(x[j]);
    let hi = x[i].max(x[j]);
    x[i] = lo;
    x[j] = hi;
}

// THE CONST-N NETWORK: a bitonic schedule of compare-exchanges with a
// fixed comparison count. At compile-time-known N every loop bound is
// const — the network monomorphizes + unrolls with no length
// dispatch. The direction test is INDEX-driven, never value-driven.
fn bitonic_sort<const N: usize>(a: &mut [i32; N], descending: bool) {
    debug_assert!(N.is_power_of_two());
    let mut k = 2;
    while k <= N {
        let mut j = k >> 1;
        while j > 0 {
            for i in 0..N {
                let l = i ^ j;
                if l > i {
                    let dir = ((i & k) == 0) != descending;
                    let lo = a[i].min(a[l]);
                    let hi = a[i].max(a[l]);
                    if dir { a[i] = lo; a[l] = hi; } else { a[i] = hi; a[l] = lo; }
                }
            }
            j >>= 1;
        }
        k <<= 1;
    }
}

// THE RUNTIME WRAPPER (arbitrary n): Batcher odd-even merge-exchange —
// `top` >= n/2 power-of-two pad, per-stage `(i & p) == r` exchange
// sets, the same branchless compare-exchange.
fn batcher_odd_even(x: &mut [i32]) {
    let n = x.len() as i64;
    if n < 2 { return; }
    let mut top: i64 = 1;
    while top < n - top { top += top; }
    let mut p = top;
    while p > 0 {
        let (mut q, mut r, mut d) = (top, 0i64, p);
        loop {
            let mut i: i64 = 0;
            while i < n - d {
                if (i & p) == r { cex(x, i as usize, (i + d) as usize); }
                i += 1;
            }
            if q == p { break; }
            d = q - p; q >>= 1; r = p;
        }
        p >>= 1;
    }
}

// DOMAIN FACES (folded, in-rule): unsigned keys map onto the signed
// network by the sign-bit XOR (pre/post); descending is sort +
// reverse (the ct_reverse face — never a mirrored network); a
// fixed-mask involutive XOR flips direction in O(n).
fn sort_u32_ascending(v: &mut [u32]) {
    for x in v.iter_mut() { *x ^= 0x8000_0000; }
    batcher_odd_even(unsafe { std::mem::transmute::<&mut [u32], &mut [i32]>(v) });
    for x in v.iter_mut() { *x ^= 0x8000_0000; }
}
fn descending(v: &mut [i32]) {
    batcher_odd_even(v);
    v.reverse(); // the ct_reverse face
}
"#.to_string(),
            context_notes: Some("GRADE: A− decision content, THE BATCH'S GOAT LEAD, BENCHABLE — MEASURED at the standalone fixture (the Batch-340 class: the b509 fixture priced the three-arm disclosure table at -O pre-entry — the ipnsort incumbent WON the portable-loop model, the compression risk disclosed; the validator cell + the plan-489 T8 GOAT cell price the real unrolled form, never asserted here) — integers bit-exact by construction. T8 CELL VERDICT (bmo exclusive, quiet-by-lane, M5 Ultra, 2026-12-13T19:26Z; G1+G-det PASS x5): ParetoDominated 1/5/0 vs the sort_unstable incumbent — the SCOPING LAW's refusal clause FIRED: the const-N arm is the one that lost, so the compile-time-known-N scope does NOT rescue the flagship and a blanket rule is REFUSED per the pre-registration; the rule STAYS as decision content carrying the measured negative (the ipnsort compression risk the verdict disclosed CONFIRMED at the real unrolled form); re-open = a class change in the incumbent's small-sort posture, never a re-tune, deterministic, and the pre-registered three-arm cell prices the claim (the arms + the scoping law are below; the source's own 2-3x figures are vs C++ std::sort/djbsort — PROVENANCE, never ours; the Rust-incumbent win is UNPROVEN until the cell runs — the disclosed compression risk is ipnsort). SOURCE: sortforge/ttsort @ 394c4b6902bc0845b470ab8f4ca02950bbbcd4fe (v0.1.0, MIT OR Apache-2.0, both license files in-tree; 3 days old at the verdict — the pin is load-bearing; T0 re-clone HEAD == pin verified at the batch, every quote byte-verified with git grep at the pin; formally verified kernels — Lean 4 proofs zero sorry + angr+Z3 binary verification of the compiled comparator DAGs + dudect + Valgrind CT taint). ANCHORS. src/ttsort_portable.c:1-5 (module doc, verbatim): 'Portable C99 fallback backend. Uses Batcher odd-even merge-exchange with branchless compare-exchange and a volatile barrier to stop compilers from reintroducing branches.' The branchless compare-exchange, src/ttsort_internal.h:213-222 (ttsort_ct_minmax16 portable arm, verbatim shape): 'uint32_t sa = ua ^ 0x8000u;' / 'uint32_t sb = ub ^ 0x8000u;' / 'uint32_t borrow = (sb - sa) >> 31;' / 'uint32_t mask = (0u - borrow) ^ ttsort_optblocker_32;' / 'uint32_t sw = (ua ^ ub) & mask;' — the swap rides ONE masked XOR pair, never a branch (the x86/aarch64 arms carry explicit cmovg/csel asm, :286-301/:316-329; the scalar masks exist so the portable posture stays branchless too). The Batcher stage condition, src/ttsort_portable.c:31 verbatim: 'if ((i & p) == r) ttsort_ct_minmax32(&x[i], &x[i + d]);' inside the `top` >= n/2 power-of-two pad (:25-26 'long long top = 1; while (top < n - top) top += top;'). The in-register SIMD network, src/ttsort_16.inc:79-83 (s16_lane_step, verbatim): '__m512i lo = _mm512_min_epi16(*v, p);' / '__m512i mx = _mm512_max_epi16(*v, p);' / '*v = _mm512_mask_mov_epi16(lo, hi, mx);' — the shuffle-permute copy supplies the partner lanes, the per-stage mask tables (0x66666666 / 0x3C3C3C3C / 0x5A5A5A5A / 0x0FF00FF0 / 0x33CC33CC / 0x55AA55AA / 0x00FFFF00 / 0x0F0FF0F0 / 0x3333CCCC / 0x5555AAAA, :96-113) pick which lane groups keep the max — 15 fully unrolled stages for 32 lanes, 'O(1) stack, zero malloc, 100% SIMD for all N' (:4). DOMAIN FACES (folded here, each byte-verified): the unsigned sign-bit map, src/ttsort_portable.c:42-47 — 'for (long long i = 0; i < n; i++) x[i] ^= 0x80000000u;' before AND after the signed sort (an involutive O(n) domain map, never a second network); descending, src/ttsort_portable.c:38-41 int32_down — 'ttsort_portable_int32(x, n); ct_reverse_i32(x, n);' (sort + reverse, the ct_reverse face :11-15); the involutive XOR direction transform, src/ttsort_16.inc:26-27 — 'Vectorized involutive 16-bit XOR transform for domain/direction mapping.' applied as xor 0xFFFF pre/post around the sort (int16_down :399-404). THE SCOPING LAW (pre-registered at the Research-517 gate, in-rule): the G2 cell is THREE arms — (a) generic slice sort_unstable, (b) const-N [T; N] network monomorphized + unrolled, (c) the runtime-length Batcher wrapper; if (a) ties and (b) wins the rule is 'compile-time-known-N network sort' — the mechanism is monomorphization removing the length branch, NEVER the network alone — and a blanket 'replace sort with a network' is REFUSED; if both tie on M-series the flagship lands DONE-NEGATIVE with the kernel_opt GPU-family citation and the batch proceeds on R2-R4. HONESTY CLAUSE (in-rule): Rust ipnsort (sort_unstable) already carries branchless small-sort networks — the cell races IT, never a naive insertion sort; the source's 2-3x figures are vs C++ std::sort/djbsort (provenance). SCOPE NOTE (their own honest self-limitation, README.md:22 verbatim): 'Past 16K-64K elements, single-threaded O(n log^2 n) networks fall behind data-dependent quicksort and radix sorts.' — the family scopes to small/mid N by construction; the large-N extension lives in the merge/layout notes below. EXTENSION NOTES (compose-cites, not owned here): the zero-XOR Lang 3-stage fixed-depth K-way merge (src/ttsort_merge.inc:2 'Shared zero-XOR Lang 3-stage arbitrary-N merge template.' + LM_3STAGE_CORE :11-23, K=4..8 in-register merge networks) is the merge axis beside the sort; the L1-tiled strided merge (src/ttsort_vpm.inc:84-90 'L1-tiled (s-outer, t-inner) streaming 4-way merge for large strides.' with tile = 2048/sizeof(T) :89) — the tiling axes are OWNED by weight-tile-consumption-order (entries_05), loop-order-innermost-contiguous (entries_03), bitplane-transpose-repeated-predicate-scan (entries_05) — compose face at most; the vertical-transpose sort layout (VPM, src/ttsort_vpm.inc — transpose N x W so each register holds a column, the vf4_4_reg carry-state 4-way periodic merge lags [0,1,0,1], the win at 256-65536) is THIS rule's large-N extension note, decide at a future batch. CT NOTE (one line — the sec-class sibling lane owns it): the constant-time property (no data-dependent branch on secret-derived values) is a correctness axis there, not this rule's perf claim; their own measured codegen pitfalls — AGENTS.md:43 'Clang cmov on scalar masks: Expressions like 0 - (v >> 63), -(int64_t)(a < b), or !!mark lower to cmov/cmovs under Clang and fail Valgrind CT taint.' and AGENTS.md:46 'Code-size cleanups regressing hot loops: ... adding noinline to hot merge helpers silently regressed AVX2 topk by 11-27%. Always A/B benchmark refactors, not just new optimizations.' — are the hygiene provenance. REGIME: small fixed-N sorts at compile-time-known N (windows, median-of-k, draw-order, percentile filters, block-top picks) on integers / bit-cast keys; the runtime Batcher wrapper for arbitrary small-to-mid n. ANTI-REGIMES: large N (past the 16K-64K honest scope networks lose to quicksort/radix — the scope note above); keys needing a rich comparator (the network needs a total order on machine words — comparator-rich sorts stay generic); generic call sites whose N is genuinely runtime-variable (the wrapper arm, never blanket-replace); a measured M-series tie (DONE-NEGATIVE per the law). ADJUDICATIONS both directions (dedup verified at landing HEAD `e6d6b9e08af6`): the rust_perf sort family — bsearch-sorted-slice (entries_01), sort-unstable, sort-by-key, sort-key-cache-precompute-out-of-lock, sorted-input-previous-row-fast-path, sort-key-lazy-when-comparisons-per-item-low (entries_103), sort-access-batch-by-storage-key, sort-key-fn-pointer-shared-instantiation, merge-returning-batch-sorted-into-aged-queue — ALL call-site/key-layout rules; NONE owns a compare-exchange kernel or a network schedule (this rule is the KERNEL beneath their call sites — compose, never conflict); sortedness-check-branchless-accumulate (entries_04) owns branchless VALIDATION accumulation (no swap, no network) — adjacent, distinct; histogram-observe-atomic-cells-cas-sum (entries_144) is the sole 'compare-exchange' grep hit and owns CAS-over-f64-bits metrics, not sorting — distinct; kernel_opt GPU cousins CITED NEVER RE-OWNED (CPU SIMD routes to rust_perf): cross-simd-bitonic-alternating-bank-exchange (entries_gpu_13 — the GPU bitonic finisher), radix-select-ordered-key-topk (entries_gpu_20), order-stable-topk-via-index-sort (entries_gpu_03 — the CPU index-sort shape appears there as a GPU rule's baseline, not a rust_perf rule), topk-select-nth-over-full-vocab-sort (entries_gpu_05, same), packed-total-order-multi-field-argmax (entries_gpu_20); the sec corpus's CT surfaces (cmov/zeroize) are the sibling lane's. GREPS run at landing HEAD: 'bitonic|sorting.network' in the rust_perf corpus ZERO hits; 'compare.exchange' the entries_144 hit only; 'ipnsort|small-sort' zero. UPSTREAM: present at the pin (their landed form — never a PR; the landed forms are the mined decision content). Fixture b509_perf f509_r1a_1..7 (the correctness battery: bit-exact const-N networks N in 2..=256 and the runtime Batcher wrapper n 1..=64 + boundaries vs the std sort oracle over shuffled / heavy-dup / presorted / reversed / all-equal / extremes inputs; descending == sort+reverse; the XOR sign-bit map; the involutive XOR direction face) + f509_r1a_8 (the THREE-arm scoping table printed as DISCLOSURE at -O — sort_unstable vs const-N network vs runtime wrapper at N in {8,16,32,64,256}; the measured disclosure on amo showed the ipnsort incumbent WINNING the portable-loop model at every size — the compression risk the verdict disclosed, priced for the bench validator + the plan-489 T8 GOAT cell, never asserted here). Plan 489 / Research 517. Batch 509.".to_string()),
            // BENCHABLE: the three-arm cell (a/b/c) pre-registered.
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: Some(r1_network_bench_spec()),
        },
        // ── R2 — bit-sliced select. ──────────────────────────────────
        PerfRule {
            rule_id: "bit-sliced-radix-select-median".to_string(),
            name: "the k-th smallest element / median over a large array is answered BIT-SLICED without sorting or copying — per 2- or 4-bit digit pass, either accumulate element-vs-pivot compare counts in vector lanes (the 2-bit schedule: three pivots t1<t2<t3 per pass, one digit of the answer per pass, 16 passes for u32) or pack 64 elements' prefix-match and nibble-bit planes into u64 words and popcount the 16 minterm buckets (the 4-bit schedule, 8 passes for u32), then pick the winning digit BRANCHLESSLY from the cumulative counts — no input copy, O(bits x n / lanes), and the schedule choice is the measured crossover (the SEL_4B_MIN_N_* table transcribed as regime data, never our bars)".to_string(),
            category: "simd".to_string(),
            buggy_code: r#"// THE SORT-THEN-INDEX POSTURE: the whole array is sorted to answer
// one rank — O(n log n) work plus a full copy the caller never
// needed, and the median helper pays it on every call.
pub fn kth_smallest(x: &[u32], k: usize) -> u32 {
    let mut v = x.to_vec(); // the copy the select exists to avoid
    v.sort_unstable();      // O(n log n) for ONE rank
    v[k]
}

pub fn median(x: &[u32]) -> u32 {
    let mut v = x.to_vec();
    v.sort_unstable();
    v[x.len() / 2] // the whole sort, again, for the middle rank
}
"#.to_string(),
            fixed_code: r#"// THE BIT-SLICED SELECT: the answer is built digit by digit, MSB
// first, from rank counts — the array is read, never sorted, never
// copied. 2-bit schedule (16 passes for u32): three pivots per pass,
// the winning 2-bit digit is how many pivot counts are <= the rank.
pub fn kth_smallest_bit2(x: &[u32], k: usize) -> u32 {
    let target = k as u64;
    let mut prefix: u32 = 0;
    for shift in (0..16u32).rev().map(|i| i * 2) {
        let (t1, t2, t3) = (
            prefix | (1u32 << shift),
            prefix | (2u32 << shift),
            prefix | (3u32 << shift),
        );
        let (mut c1, mut c2, mut c3) = (0u64, 0u64, 0u64);
        for &u in x {
            c1 += (u < t1) as u64;
            c2 += (u < t2) as u64;
            c3 += (u < t3) as u64;
        }
        let digit = (target >= c1) as u64 + (target >= c2) as u64 + (target >= c3) as u64;
        prefix |= (digit as u32) << shift;
    }
    prefix
}

// 4-bit schedule (8 passes): pack 64 elements' prefix-match plane
// (eq) and nibble-bit planes (b0..b3) into u64 words, partition the
// still-matching lanes into 16 minterms by nibble, popcount into
// bucket counts, then pick the winning nibble branchlessly from the
// cumulative counts.
fn minterm_accum(eq: u64, b0: u64, b1: u64, b2: u64, b3: u64, cnt: &mut [u64; 16]) {
    let (e0, e1) = (eq & !b3, eq & b3);
    let (q0, q1, q2, q3) = (e0 & !b2, e0 & b2, e1 & !b2, e1 & b2);
    let (o0, o1, o2, o3) = (q0 & !b1, q0 & b1, q1 & !b1, q1 & b1);
    let (o4, o5, o6, o7) = (q2 & !b1, q2 & b1, q3 & !b1, q3 & b1);
    for d in 0..8usize {
        let o = [o0, o1, o2, o3, o4, o5, o6, o7][d];
        cnt[2 * d] += (o & !b0).count_ones() as u64;
        cnt[2 * d + 1] += (o & b0).count_ones() as u64;
    }
}

fn pick_nibble(cnt: &[u64; 16], rem_k: &mut u64) -> u64 {
    let rk = *rem_k;
    let (mut cum, mut win_d, mut win_cum) = (0u64, 0u64, 0u64);
    for d in 0..16u64 {
        let next = cum + cnt[d as usize];
        let hit = ((rk >= cum) as u64) & ((rk < next) as u64); // the ct_ge/ct_lt pair
        let mask = hit.wrapping_neg();
        win_d |= d & mask;
        win_cum |= cum & mask;
        cum = next;
    }
    *rem_k = rk - win_cum;
    win_d
}
"#.to_string(),
            context_notes: Some("GRADE: B+ decision content, BENCHABLE — MEASURED at the standalone fixture (the Batch-340 class: the b509 fixture ran the exactness battery at both postures pre-entry; the validator cell + the plan-489 T8 GOAT cell price the Pareto verdict at the landing, never asserted here) — the pre-registered cell is the sort-then-index oracle at large N. T8 CELL VERDICT (same posture): Mixed 1/2/1 — the crossover IS the regime data the rule already carries; stays annotated decision content (below); bit-exact vs the oracle by construction; the win axis is O(bits x n) digit passes with NO copy vs O(n log n) + a full copy. SOURCE: sortforge/ttsort @ 394c4b6902bc0845b470ab8f4ca02950bbbcd4fe (v0.1.0, MIT OR Apache-2.0; pin load-bearing; T0 re-clone HEAD == pin verified at the batch, quotes byte-verified). ANCHORS. src/ttsort_select.inc:1-9 (module doc, verbatim): 'SIMD bit-sliced constant-time selection (select / median) for 16/32/64-bit types.' + 'Two pass schedules (no input copy, no malloc, PROT_NONE-safe tails):' + '- 2-bit (4-way) vector compare (8 passes 16b / 16 passes 32b / 32 passes 64b)' + '- 4-bit (16-way) bit-sliced 64-element popcnt (8 passes 32b / 16 passes 64b)'. THE 2-BIT SCHEDULE, :181 ('/* 2-bit (4-way) vector-accumulator 32-bit selection (16 passes). */') — per pass three pivots t1 = prefix | (1<<shift), t2, t3, counts c1/c2/c3 of elements below each (the transformed-key form rides xform_u32_scalar :260), then the digit (:265-268 verbatim shape): 'uint64_t digit = ttsort_ct_ge_u64(target, c1)' / '+ ttsort_ct_ge_u64(target, c2)' / '+ ttsort_ct_ge_u64(target, c3);' / 'prefix |= (uint32_t)(digit << shift);' — the rank target stays CONSTANT across passes (the global less-than counts make the refinement implicit). THE 4-BIT SCHEDULE, :273 ('/* 4-bit (16-way) bit-sliced 32-bit selection (8 passes). */'): 64 elements per block pack the prefix-match plane 'eq' and the nibble-bit planes b0..b3 (:295-308), and :54 names the accumulator — '/* Accumulate 64-element bit-sliced 4-bit minterms into cnt[0..15] with zero secret indexing. */' — the body (:57-68) partitions by nibble through the eq/b-plane AND-mask tree (e0 = eq & !b3 ... o7 = q3 & b1, then 16 (o & ~b0)/(o & b0) popcounts). THE WINNING-DIGIT PICK, :76-92 ('/* Constant-time winning nibble selection from cnt[0..15] for remaining rank rem_k. */') — the cumulative straddle, :84 verbatim: 'uint64_t hit = ttsort_ct_ge_u64(rk, cum) & ttsort_ct_lt_u64(rk, next_cum);' then win_d |= d & (0-hit ^ optblocker) — branchless in the rank; the 4-bit schedule updates rem_k = rk - win_cum (:90) while the 2-bit keeps its constant target (both correct by construction — the fixture asserts both). THE CROSSOVER IS MEASURED REGIME DATA (:22 verbatim): 'Empirical crossover N where 4-bit bit-sliced beats 2-bit accumulator.' — SEL_4B_MIN_N_32/64 per backend (:24-34): avx512 262144/65536, avx2 2^22/2^22, neon 65536/32768, portable 0x7FFFFFFFFFFFFFFF (i64::MAX — the portable backend NEVER takes the 4-bit lane); the dispatch (:393) 'if (n >= SEL_4B_MIN_N_32) return SEL_FN(select32_4b)(...)' — TRANSCRIBED AS REGIME DATA, never our bars (our cell runs the portable 2-bit arm). REGIME: median/k-th/percentile/quantile over large arrays where one rank is wanted (streaming medians, sampling thresholds, pivot selection, rank filters); u32/u64 keys — floats ride the twiddle (R3 compose) or the flip form. ANTI-REGIMES: small N (the sort-then-index oracle wins there — the crossover table IS that regime); the whole array needed sorted (a select does not sort); rank k moving per call over the same array with no reuse barrier (the passes are per-call — a maintained order may win); keys wider than the lane budget (128-bit keys need a different schedule). ADJUDICATIONS both directions (dedup verified at landing HEAD `e6d6b9e08af6`): the kernel_opt GPU cousins CITED NEVER RE-OWNED — radix-select-ordered-key-topk (entries_gpu_20) is the GPU multi-threadgroup radix SELECT with cross-threadgroup merge; THIS is the CPU bit-sliced lane select (no partitions, no device atomics) — compose on a serving stack, distinct mechanisms; topk-select-nth-over-full-vocab-sort (entries_gpu_05) owns CPU select_nth partition + K-prefix sort — a PARTITION mechanism, not digit passes, distinct; order-stable-topk-via-index-sort (entries_gpu_03) same class; entries_04 sortedness-check-branchless-accumulate owns branchless VALIDATION (no rank, no buckets) — distinct; entries_144's popcnt-family is metrics — distinct. GREPS run at landing HEAD: 'minterm' ZERO owners in any corpus; 'butterfly compaction|ORCompact|sad_epu8' zero; 'select.*median|kth' zero in rust_perf. UPSTREAM: present at the pin (their landed form — never a PR). Fixture b509_perf f509_r2a_1..3 (the exactness battery: the 2-bit schedule exhaustive over every k for n <= 48 across random/all-equal/ascending/descending/dup inputs; the 4-bit minterm schedule exact across the 64-lane block boundaries n in 1..=64 + 65/66/127/128/129/200/517; both schedules agree with each other AND the sort-then-index oracle on n in {1000, 4096, 9001} across sampled ranks) + f509_r2a_4 (the SEL_4B_MIN_N_* table printed as TRANSCRIBED REGIME DATA; the portable-never-4-bit constant asserted as a source fact). Plan 489 / Research 517. Batch 509.".to_string()),
            // BENCHABLE: vs the sort-then-index oracle at large N.
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: Some(r2_bit_sliced_select_bench_spec()),
        },
        // ── R3 — the float total-order precomputed-key twiddle. ──────
        PerfRule {
            rule_id: "float-total-order-precomputed-key-transform".to_string(),
            name: "a float total order is materialized as a PRECOMPUTED INTEGER KEY, never a call-site comparator — the twiddle maps the IEEE-754 total order (-NaN < -inf < negatives < -0 < +0 < positives < +inf < +NaN, payload-ordered) onto an integer order (sign bit set -> flip ALL bits, sign clear -> flip the sign bit: `u ^ (((0 - (u >> 31)) & fmask) | xmask)`; the involution form flips only the low 31 bits so the order reads through a SIGNED integer compare), transform ONCE at ingest, then sort/select/compact/radix on the integers, inverting on read — the boundary is decision content: new ONLY in the precomputed-key form; a call-site `f32::total_cmp` comparator is std's own landed decision, never this rule".to_string(),
            category: "arithmetic".to_string(),
            buggy_code: r#"// THE CALL-SITE COMPARATOR POSTURE: every comparison re-derives
// the total order through the comparator — correct and legal (the
// one-off sort is std's own landed decision), but the comparator
// path forfeits the integer-key lanes downstream: no radix digits,
// no bit-sliced selects, no packed-key sorts, no butterfly
// compaction — every later pass re-pays the comparator.
rows.sort_by(|a, b| a.score.total_cmp(&b.score));
let top = &rows[0]; // ...and every consumer touches floats again
"#.to_string(),
            fixed_code: r#"// THE PRECOMPUTED-KEY POSTURE: twiddle once at ingest — the keys
// are plain u32 from then on; the inverse runs only on read-back.
#[inline(always)]
fn total_order_key(u: u32) -> u32 {
    // sign set -> flip ALL bits; sign clear -> flip the sign bit.
    // (fmask = !0 for floats, xmask = 0x8000_0000; the identity mode
    // is fmask = 0.)
    let m = (u >> 31).wrapping_neg();
    u ^ (m | 0x8000_0000)
}
#[inline(always)]
fn total_order_key_inverse(o: u32) -> u32 {
    let m = (o >> 31).wrapping_sub(1); // o sign set -> flip sign; clear -> flip all
    o ^ (m | 0x8000_0000)
}

// INGEST: transform once — the integer domain owns everything after.
let keys: Vec<u32> = rows
    .iter()
    .map(|r| total_order_key(r.score.to_bits()))
    .collect();
keys.sort_unstable();          // integer machinery from here on
// radix digits / bit-sliced selects / packed-key sorts / butterfly
// compaction all consume `keys` directly (R2/R4 compose).
let best = f32::from_bits(total_order_key_inverse(keys[0])); // read-back only
"#.to_string(),
            context_notes: Some("GRADE: B+ decision content, BENCHABLE — MEASURED at the standalone fixture (the Batch-340 class: the b509 fixture ran the exhaustive all-bit-patterns twiddle involution + the boundary battery at both postures pre-entry; the validator cell prices the Pareto verdict at the landing, never asserted here) T8 CELL VERDICT (same posture): ParetoDominant 5/0/0 vs BinaryHeap — GOAT PASS. — the pre-registered cell is the comparator call-site sort vs transform-once + integer sort (+ the honest inverse round-trip; the keys-stay-integer regime skips the inverse, a further win NOT priced). SOURCE: sortforge/ttsort @ 394c4b6902bc0845b470ab8f4ca02950bbbcd4fe (v0.1.0, MIT OR Apache-2.0; pin load-bearing; T0 re-clone HEAD == pin verified at the batch, quotes byte-verified). PROVENANCE: Michael Herf's radix tricks (the float-twiddle lineage, named in Research 517). ANCHORS. The general form, src/ttsort_select.inc:95-99 (T0 CORRECTION of record: the verdict's cite said ttsort_kv.inc — T8 CELL VERDICT (same posture): ParetoDominant 4/0/0 + the alloc axis 1->0 (65536->0 bytes) — the pre-registered pair (total_cmp call-site vs precomputed keys) GOAT PASS. the git grep locates it HERE; the comment verbatim): '/* 32-bit key transforms (mode: 0=i32, 1=u32, 2=f32). */' + 'return v ^ ((((0u - (v >> 31)) ^ ttsort_optblocker_32) & fmask) | xmask);' with the mode masks at :276-277 verbatim: 'uint32_t xmask = (mode == 1) ? 0u : 0x80000000u;' / 'uint32_t fmask = (mode == 2) ? 0xFFFFFFFFu : 0u;' — u32 keys pass through (xmask=fmask=0), i32 keys take the sign flip (xmask only), f32 keys take the full twiddle (both masks). The involution form, src/ttsort_internal.h:163-166 (ttsort_flip_f32_u32, verbatim): 'uint32_t mask = (0u - (u >> 31)) ^ ttsort_optblocker_32;' / 'return u ^ (mask >> 1);' — sign set -> flip the LOW 31 bits, sign clear -> unchanged: the same map f32::total_cmp applies before its integer compare (the fixture proves the equivalence), consumed pre/post around a SIGNED sort (src/ttsort_portable.c:52-57, float32 verbatim shape: 'ttsort_flip_f32_scalar(x, 0, n);' / 'ttsort_portable_int32((int32_t *)x, n);' / 'ttsort_flip_f32_scalar(x, 0, n);'). The unsigned-key form with its inverse, src/ttsort_internal.h:173-186 — 'return u ^ (mask | 0x80000000u);' (ttsort_f32_to_ord_u32) and the inverse 'uint32_t mask = ((o >> 31) - 1u) ^ ttsort_optblocker_32;' (ttsort_ord_u32_to_f32): sign set -> flip all, sign clear -> flip sign — the Herf classic; u64 twins at :168-171/:188-194, the fused-at-load vector forms in ttsort_select.inc/load_u32_v512_flt. THE PACK FUSION (the ingest-and-pack instance), src/ttsort_kv.inc:712-715 (pack32_scalar, verbatim shape): 'uint32_t m = ((0u - (ku >> 31)) ^ ttsort_optblocker_32) >> 1;' / 'ku ^= m & fmask;' / 'uint64_t p = ((uint64_t)ku << 32) | (uint64_t)vu;' — the twiddle rides the (key, index) pack (the pack axis itself is entries_431's B501-s2 face, compose). THE ORDER CONTRACT: the twiddle is order-preserving on the FULL IEEE-754 total order including -0 < +0 and payload-ordered NaNs on both signs — exactly f32::total_cmp's order (the fixture proves it over the boundary lattice: both signs x all 256 exponents x mantissas {0, 1, quiet-bit, max}, plus LCG samples; + the exhaustive all-2^32 involution arm). THE BOUNDARY (decision content, pre-registered at the gate): NEW ONLY in the precomputed-key form — transform once at ingest, downstream passes consume integers; a call-site `f32::total_cmp` comparator for a one-off sort is std's own landed decision and is NEVER this rule's finding (the buggy arm exists to price the pair, not to call total_cmp wrong). THE -0.0 BOUNDARY VARIANT (compose-cite, both directions): kernel_opt entries_gpu_20's cub-twiddle rider (Batch 251) normalizes -0.0 to +0.0 BEFORE the twiddle — verbatim from its record: 'u = u == 0x80000000u ? 0u : u; // -0.0 sorts as +0.0' — a TOPK tie-contract choice (equal keys keep column order), NOT a total-order claim; THIS rule's total-order form DISTINGUISHES -0 < +0 (matching IEEE totalOrder / total_cmp) — the two are boundary-distinct, compose on a topk that needs cub semantics by adding the normalize at pack time, never merge. REGIME: float scores feeding order-bearing machinery — ranking layers, percentile/median selects (R2 compose), key-value sorts, dedup/compact passes, radix buckets, packed (score, index) keys; ingest-time transform + integer consumption. ANTI-REGIMES: a one-off sort with no downstream integer consumption (the call-site comparator IS the right shape — the boundary); keys already integers (no transform owed); a partial order (NaN-free floats where plain `<` suffices — the twiddle still works but buys nothing over the default float sort's NaN placement, price it); heterogeneous comparators (the twiddle is a TOTAL order on bits — custom equivalence classes need the comparator). ADJUDICATIONS both directions (dedup verified at landing HEAD `e6d6b9e08af6`): order-preserving-inline-key-encoding (entries_52) EXPLICITLY DISCLAIMS this axis — its name field verbatim: 'floats without the sign-bit remap - a wrong encoding is silently wrong ... must stay on the full compare' — THIS rule IS that remap: entries_52's anti-regime names THIS rule as its completion (compose BOTH directions: a bbtree node over float keys takes the twiddle for its windows; this rule's integer keys take entries_52's window law); packed-temporal-range-search-key (entries_431) owns the RANGE-SEARCH consumer of packed keys and its B501-s2 face owns the pack-composite-key axis (the KV candidate dropped here per prior coverage) — THIS owns the FLOAT-KEY half of the pack (compose); gpu_20's cub-twiddle rider — the -0.0-normalizing topk variant, boundary-distinct (above); entries_10's total_cmp use is a comparator CALL SITE for medians-of-rounds — exactly the boundary's std-decision class, cited not violated. GREPS run at landing HEAD: 'twiddle' ZERO owners in the rust_perf corpus; 'total_cmp' hits are comparator call sites (the boundary class); 'total.order' zero owners. UPSTREAM: present at the pin (their landed form — never a PR). Fixture b509_perf f509_r3a_1..6 (involution over the boundary lattice + LCG sample AND the exhaustive all-2^32 bit-pattern involution; half-space disjointness; the Herf/flip identity under the +2^31 bias; sorted order == f32::total_cmp over the boundary lattice incl. ±0.0/±inf/±NaN payloads; the inverse round-trip) + f509_r3a_7 (THE BOUNDARY ARM: buggy = the total_cmp-comparator call-site sort, fixed = keys precomputed once + integer sort + inverse on read — equal sequences over distinct-bit inputs). Plan 489 / Research 517. Batch 509.".to_string()),
            // BENCHABLE: comparator call-site vs precomputed-key pair.
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: Some(r3_float_twiddle_bench_spec()),
        },
        // ── R4 — oblivious butterfly compaction. ─────────────────────
        PerfRule {
            rule_id: "oblivious-butterfly-compaction".to_string(),
            name: "an in-place compaction of marked elements to the front (filter/partition) runs as an OBLIVIOUS butterfly — the marked-count prefix feeds the threshold rule `swap = (i >= (p_M & (d - 1))) ^ ((p_M >> s) & 1)` whose masked compare-swaps rearrange each power-of-two block so the marked run lands at the front in STABLE original order, and an ascending set-bit decomposition handles arbitrary N with zero padding, zero recursion, zero division, O(1) space — the value the branchless masked form buys is OBLIVIOUSNESS (the swap pattern derives from the mark COUNT, never from a mark's value or position): with secret-derived marks a branchy filter leaks the mark vector through its data-dependent stores, and there the butterfly grades suggestion-only (a correctness axis, not perf); on the plain-perf regime the auto-vectorized branchy forms are the honest incumbents and this cell prices them".to_string(),
            category: "simd".to_string(),
            buggy_code: r#"// THE DATA-DEPENDENT FILTER: the store pattern follows the marks.
// Branchy push spills and re-grows; retain/filter auto-vectorizes
// the scan but the STORE ADDRESSES remain mark-derived — with
// secret-derived marks both leak which elements were kept through
// the cache/store pattern, and the count itself rides a branch.
pub fn keep_marked(x: &[u32], marks: &[bool], out: &mut Vec<u32>) {
    out.clear();
    for (i, &v) in x.iter().enumerate() {
        if marks[i] {
            out.push(v); // store pattern == the marks
        }
    }
}
"#.to_string(),
            fixed_code: r#"// THE OBLIVIOUS BUTTERFLY: the swap schedule derives from the mark
// COUNT prefix alone — every address is touched every stage, the
// count reads off the front after log2(size) passes.
#[inline(always)]
fn cswap_masked(x: &mut [u32], i: usize, j: usize, sw: u64) {
    let mask = ((sw & 1) as u32).wrapping_neg(); // 0 or !0 — never a branch
    let d = (x[i] ^ x[j]) & mask;
    x[i] ^= d;
    x[j] ^= d;
}
#[inline(always)]
fn ct_ge(i: u64, thr: u64) -> u64 {
    1 ^ (i.wrapping_sub(thr) >> 63) // borrow form, equality included
}

/// Pow2 block: the marked run lands at x[0..marked] in stable order.
/// `p` is caller-owned scratch (len >= size + 1), held across calls.
fn compact_pow2(x: &mut [u32], marks: &[u8], z: u64, p: &mut [u64]) -> u64 {
    let size = x.len();
    p[0] = z;
    for i in 0..size {
        p[i + 1] = p[i] + (marks[i] != 0) as u64;
    }
    let (mut s, mut d) = (0u32, 1usize);
    while d < size {
        let step = d << 1;
        let mut b = 0;
        while b < size {
            let pm = p[b + d];
            let thr = pm & (d as u64 - 1); // the butterfly threshold
            let flip = (pm >> s) & 1;      // the parity flip
            for i in 0..d {
                let sw = ct_ge(i as u64, thr) ^ flip;
                cswap_masked(x, b + i, b + d + i, sw);
            }
            b += step;
        }
        d <<= 1;
        s += 1;
    }
    p[size] - z
}

/// Arbitrary N: ascending set-bit decomposition — each pow2 block
/// compacts in place (z = the running count mapped block-local), then
/// the outer pass merges the block's marked run into the accumulated
/// prefix. Stable marked order, zero padding, O(1) extra space.
fn compact_any(x: &mut [u32], marks: &[u8], p: &mut [u64]) -> u64 {
    let n = x.len() as i64;
    let (mut rem, mut l, mut ml) = (n as u64, 0i64, 0u64);
    while rem > 0 {
        let size = (rem & rem.wrapping_neg()) as i64;
        let z = ml.wrapping_sub(l as u64) & (size as u64 - 1);
        let mr = compact_pow2(
            &mut x[l as usize..(l + size) as usize],
            &marks[l as usize..(l + size) as usize],
            z,
            p,
        );
        if l > 0 {
            for i in 0..l as usize {
                let sw = ct_ge(i as u64, ml);
                cswap_masked(x, i, size as usize + i, sw);
            }
        }
        l += size;
        ml += mr;
        rem &= rem - 1;
    }
    ml
}
"#.to_string(),
            context_notes: Some("GRADE: B decision content, BENCHABLE — MEASURED at the standalone fixture (the Batch-340 class: the b509 fixture priced the butterfly-vs-push-vs-retain competitor table at -O pre-entry — the branchy push WON the plain axis, the disclosure carried; the value axis is obliviousness over secret-derived marks, priced by the validator cell at the landing) T8 CELL VERDICT (same posture): ParetoDominated 0/4/0 vs branchy push + auto-vectorized retain — the plain-axis disclosure CONFIRMED; the rule stays decision-content (the value axis is obliviousness over secret-derived marks, a correctness axis, not wall-clock), demoted from any perf-advice claim per the ungoat law. — the pre-registered cell prices the plain-perf axis (branchy push vs the butterfly; the auto-vectorized retain arm is the honest incumbent disclosed beside it), and the CT axis is IN-RULE as the decision content: with SECRET-DERIVED marks the branchy/retain forms are disqualified for CORRECTNESS (timing/cache leakage), where this rule grades suggestion-only (obliviousness bought, speed not claimed). THE MEASURED DISCLOSURE (b509 fixture f509_r4a_4 at -O on amo, printed never asserted): branchy push WINS the plain axis at every probed n (35-1507 ns/op vs the butterfly's 183-14462) — the perf claim is NOT a default win on this box; the rule lands priced-for-the-validator with that disclosure standing. SOURCE: sortforge/ttsort @ 394c4b6902bc0845b470ab8f4ca02950bbbcd4fe (v0.1.0, MIT OR Apache-2.0; pin load-bearing; T0 re-clone HEAD == pin verified at the batch, quotes byte-verified). ANCHORS. src/ttsort_compact.inc:1-8 (module doc, verbatim): 'Vertical SIMD oblivious tight compaction (ORCompact).' + 'Butterfly threshold rule:' + 'swap(B, s, i) = (i >= (p_M & (d - 1))) ^ ((p_M >> s) & 1)' + 'Iterative ascending set-bit decomposition handles arbitrary N with zero padding, zero recursion, zero div, O(1) space, and stable marked order.' THE POW2 CORE, :72-93 (CMP_POW2_SMALL_SCALAR, verbatim shape): 'P[0] = (z);' / 'P[i + 1] = P[i] + (uint64_t)ttsort_ct_norm_mark((marks)[i]);' then per stage 'uint64_t pM = P[b + d];' / 'uint64_t thr = pM & (uint64_t)(d - 1);' / 'T flip = (T)((pM >> s) & 1ULL);' / 'T sw = (T)ttsort_ct_ge_u64((uint64_t)i, thr) ^ flip;' / 'CSWAP_FN(&(x)[b + i], &(x)[b + d + i], sw);' — the masked compare-swap, :58-64 (cswap_u32, verbatim): 'uint32_t mask = (0u - sw) ^ ttsort_optblocker_32;' / 'uint32_t d = (*a ^ *b) & mask;' / '*a ^= d;' / '*b ^= d;' — one masked XOR pair, never a branch. THE ARBITRARY-N DECOMPOSITION, :121-136 (CMP_ASC_DECOMP): blocks processed front-to-back in ascending set-bit sizes ('long long size = (long long)(rem & (0ULL - rem));'), the block-local count offset 'uint64_t z = (mL - (uint64_t)l) & (uint64_t)(size - 1);' (:127), then the merge ('if (l > 0) { OUTER_CALL; }') rides cmp_outer_u32 (:139-141 doc verbatim): 'Vertical SIMD outer swap pass: for i in [0, len), cswap(a[i], b[i], (i >= thr) ^ flip).' with the scalar tail :195-197: 'uint32_t sw = (uint32_t)ttsort_ct_ge_u64((uint64_t)i, thr) ^ (flip & 1u);' — the fixture reproduces the decomposition + merge exactly and asserts it against a retain reference over n in 1..=64 + 65/100/255/256/257/1000 (the T0 anchor set; the Lean-verified decomposition is transcribed, not re-derived). THE SIMD COUNT AXIS (cited, not owned — the dropped SAD row's home): cmp_sum_marks (:26-55) counts normalized marks through '_mm256_andnot_si256(_mm256_cmpeq_epi8(m, zero), ones)' then '_mm256_sad_epu8(norm, zero)' (:33/:36) — the x86-intrinsic-bound byte-sum; portable Rust mark sums auto-vectorize comparably, so the axis stays a cite here (the drop reason is in the file header). REGIME: in-place marked compaction/partition where the mark vector is or may be sensitive (secret-derived predicates, credential filtering, oblivious subroutines) OR where a stable in-place partition with a count-returning contract is wanted; the CT regime grades suggestion-only on correctness, the plain-perf regime is priced by the cell. ANTI-REGIMES: non-sensitive marks on the plain-perf axis (branchy push / retain win — the measured disclosure above); a stable ORDERED output that must keep unmarked elements ordered too (the butterfly only stabilizes the marked run); tiny arrays (the stage machinery dwarfs a branchy filter); streaming marks (the decomposition is a whole-array pass). ADJUDICATIONS both directions (dedup verified at landing HEAD `e6d6b9e08af6`): dual-reduction-shared-butterfly-ladder (entries_13) and avx2-tiled-accumulator-butterfly-epilogue (entries_34) own REDUCTION/GEMM butterflies (associative folds, not element swaps) — distinct both directions; sortedness-check-branchless-accumulate (entries_04) owns branchless VALIDATION — distinct; entries_06 bounded-batch-buffer-pool owns the scratch-reuse discipline this rule's caller-owned `p` obeys (compose); the sec corpus's secret-zeroize/cmov surfaces are the sibling lane (compose on a CT kernel that both compacts and zeroes). GREPS run at landing HEAD: 'ORCompact|butterfly compaction|oblivious.*compact' ZERO owners in any corpus; 'sad_epu8' zero. UPSTREAM: present at the pin (their landed form — never a PR). Fixture b509_perf f509_r4a_1..3 (the pow2 butterfly: stable marked order + exact count + front-segment equality vs a retain reference over sizes 1..=64 x random densities; the arbitrary-N set-bit decomposition over n in 1..=64 + boundaries incl. 1000; the adversarial mark patterns all/none/single-first/single-last/alternating/sparse) + f509_r4a_4 (the competitor table printed as DISCLOSURE: branchy push vs retain vs butterfly at n in {64, 256, 1024, 4096}; the CT-regime note). Plan 489 / Research 517. Batch 509.".to_string()),
            // BENCHABLE: branchy push vs the butterfly (plain-perf axis).
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: Some(r4_butterfly_compact_bench_spec()),
        },
        // ── R5 — streaming top-k sorted pow2 accumulator. ────────────
        PerfRule {
            rule_id: "streaming-topk-sorted-pow2-accumulator".to_string(),
            name: "streaming top-k over a long input keeps a FIXED power-of-two accumulator of B >= k slots that STAYS SORTED ASCENDING instead of a heap — each incoming block of B is sorted DESCENDING so one elementwise min-merge against the opposite-sorted accumulator keeps the B smallest of the union in a single pass (the opposite-order pairing identity), the accumulator re-sorts ascending, n <= 2B answers by one full sort, the tail block pads with the max value — no heap sift, no per-element branchy push/pop, k read straight off the sorted prefix".to_string(),
            category: "complexity".to_string(),
            buggy_code: r#"// THE HEAP POSTURE: per-element sift-up/sift-down with branchy
// compares, and the drain needs its own sort to emit ascending.
pub fn top_k(x: &[i32], k: usize) -> Vec<i32> {
    let mut heap = std::collections::BinaryHeap::with_capacity(k);
    for &v in x {
        heap.push(v);
        if heap.len() > k {
            heap.pop(); // sift per element — branchy on every level
        }
    }
    let mut v: Vec<i32> = heap.into_vec();
    v.sort_unstable(); // the heap emits unordered
    v
}
"#.to_string(),
            fixed_code: r#"// THE SORTED POW2 ACCUMULATOR: B = pow2 >= k (>= 8); the
// accumulator holds the B smallest SO FAR, ascending; each block of
// B sorts descending, one elementwise min against the opposite-
// sorted block keeps the B smallest of the union, re-sort ascending.
fn topk_pow2_accumulator(x: &[i32], k: usize, out: &mut [i32]) {
    let mut b = 8usize;
    while b < k {
        b <<= 1;
    }
    if x.len() <= 2 * b {
        let mut tmp: Vec<i32> = x.to_vec();
        tmp.sort_unstable(); // the n <= 2B fast path: one full sort
        out[..k].copy_from_slice(&tmp[..k]);
        return;
    }
    let mut acc: Vec<i32> = x[..b].to_vec();
    acc.sort_unstable();
    let mut blk = vec![0i32; b]; // caller-reusable in the hot posture
    let mut pos = b;
    while pos + b <= x.len() {
        blk.copy_from_slice(&x[pos..pos + b]);
        blk.sort_unstable_by(|a, b| b.cmp(a)); // DESC: the pairing half
        for i in 0..b {
            acc[i] = acc[i].min(blk[i]); // min(asc[i], desc[i]) = lower half
        }
        acc.sort_unstable();
        pos += b;
    }
    if pos < x.len() {
        let rem = x.len() - pos;
        blk[..rem].copy_from_slice(&x[pos..]);
        for v in blk[rem..].iter_mut() {
            *v = i32::MAX; // the max-value pad
        }
        blk.sort_unstable_by(|a, b| b.cmp(a));
        for i in 0..b {
            acc[i] = acc[i].min(blk[i]);
        }
        acc.sort_unstable();
    }
    out[..k].copy_from_slice(&acc[..k]); // k read off the sorted prefix
}
"#.to_string(),
            context_notes: Some("GRADE: B− decision content, BENCHABLE — MEASURED at the standalone fixture (the Batch-340 class: the b509 fixture priced the accumulator-vs-BinaryHeap-vs-full-sort grid at -O pre-entry; the validator cell prices the Pareto verdict at the landing, never asserted here) — the pre-registered cell races the BinaryHeap incumbent (the heap is DECENT; the expected margin is modest — graded accordingly). SOURCE: sortforge/ttsort @ 394c4b6902bc0845b470ab8f4ca02950bbbcd4fe (v0.1.0, MIT OR Apache-2.0; pin load-bearing; T0 re-clone HEAD == pin verified at the batch, quotes byte-verified). ANCHORS. src/ttsort_topk.inc:1 ('/* Shared constant-time streaming top-k template. */'); the accumulator sizing, :17-21 verbatim shape: 'TOPK_TY stack_buf[2 * TOPK_STACK_MAX_B];' / 'uint64_t Bu = 8ULL;' / 'while (Bu < (uint64_t)k) {' ... 'Bu <<= 1;' — B grows pow2 from 8 past k; the fast path, :24-31: 'if (!ov && n <= 2 * B) {' ... 'TOPK_SORT_FULL(tmp, n);' ... 'for (long long i = 0; i < k; i++) out[i] = TOPK_OUT_ELEM(tmp[i], xormask);' — n <= 2B answers by one full sort; the streaming loop, :50-58 verbatim shape: per block 'TOPK_SORT_POW2_DESC;' / 'TOPK_MERGE_MIN;' / 'TOPK_MERGE_POW2_ASC;' — the merge-min def (src/ttsort_portable.c:118 verbatim): '#define TOPK_MERGE_MIN      for (long long i = 0; i < B; i++) ttsort_ct_minmax32(&acc[i], &blk[i]);' — the elementwise branchless min/max against the opposite-sorted block (acc ascending, blk descending: the pairing identity puts the B smallest of the union into acc; the fixture proves the identity against full-sort AND heap references); the tail, :59-66: the remainder padded with 'blk[i] = TOPK_MAX;' (:62) before the same merge — the fixture exercises n = 3B+7. THE VERTICAL VARIANT (extension note, not owned): src/ttsort_topk_vec.inc:2 ('Shared constant-time vertical streaming top-k template.') + the register-tier cores (:319 '/* S_8(16) and Sort_16 register-tier cores. */', TOPK_REGS_32 :15, the fused Sort_16 + acc-min + in-register V_16 at 17 live regs / 32 stack ops) — the in-register k <= 16 tier for SIMD backends; the portable rule stands without it, cite at a future batch if a Rust register-tier consumer appears. REGIME: streaming/approximate-ordered top-k over long inputs where k << n and the output wants SORTED ASCENDING anyway (sampling floors, threshold candidates, ranking cut-offs); block-structured inputs (the merge is per-B-block). ANTI-REGIMES: k near n (the fast path's full sort is the answer — and the rule says so); a live priority queue with interleaved pops (the accumulator answers batch top-k, not an incremental heap's workload); unsorted output wanted (the ascending invariant is free here but a plain selection may undercut); tiny n. ADJUDICATIONS both directions (dedup verified at landing HEAD `e6d6b9e08af6`): order-stable-topk-via-index-sort (entries_gpu_03) and topk-select-nth-over-full-vocab-sort (entries_gpu_05) — CPU shapes recorded as GPU-rule baselines, NEVER rust_perf rules — cited; radix-select-ordered-key-topk (entries_gpu_20) the packed-key select family — cited; entries_121's space-saving top-K counter is an APPROXIMATE frequency counter (counts, not values) — distinct; the BinaryHeap incumbent is the cell's opponent, never a rule. GREPS run at landing HEAD: 'binaryheap|top-k' in the rust_perf corpus — no accumulator/heap-choice owner (entries_05's argmax/top-k gate rule is a numeric-regression INSTRUMENT, distinct). UPSTREAM: present at the pin (their landed form — never a PR). Fixture b509_perf f509_r5a_1..3 (the (k, n) grid k in {1,3,8,9,16,17,32,64} x n in {k, k+1, 2B-1, 2B, 2B+1, 999, 4096} x four data postures vs the full-sort-truncate reference AND the BinaryHeap arm; the fast-path boundary n = 2B and the max-padded tail n = 3B+7 as named arms). Plan 489 / Research 517. Batch 509.".to_string()),
            // BENCHABLE: BinaryHeap incumbent vs the accumulator.
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: Some(r5_topk_accumulator_bench_spec()),
        },
    ]
}

// ── the R1 bench spec: the THREE-ARM scoping cell (a/b/c). ──────────
#[cfg(feature = "rust_perf_bench")]
#[allow(clippy::too_many_lines)] // harness data table, not logic
fn r1_network_bench_spec() -> crate::domains::rust_perf::bench::BenchSpec {
    crate::domains::rust_perf::bench::BenchSpec {
        sizes: vec![8, 16, 32, 64, 128, 256],
        harness: r"
// The compare-exchange network axis (Plan 489 T2/T8, the
// pre-registered shape): buggy = the generic slice `sort_unstable`
// (arm (a) — the honest incumbent: Rust ipnsort already carries
// branchless small-sort networks); fixed = the const-N bitonic
// network through the monomorphized dispatch (arm (b)); the
// runtime-length Batcher wrapper (arm (c)) is priced in the b509
// fixture's disclosure table, not here — this spec prices the
// pre-registered decision pair. EQUIVALENCE lives in the corpus
// fixture (f509_r1a_1..7, bit-exact vs the std sort oracle over the
// adversarial corpus); this spec prices per-call wall only.
// THE SCOPING LAW (pre-registered): if (a) ties and (b) wins, the
// rule scopes to compile-time-known N — a blanket rule is refused;
// if (a) wins outright the flagship demotes per the law.
pub struct Input {
    n: usize,
    src: Vec<i32>,
    a_scratch: std::cell::RefCell<Vec<i32>>,
    b_scratch: std::cell::RefCell<Vec<i32>>,
}

pub fn make_input(n: usize) -> Input {
    // deterministic LCG, ~full-range i32 with planted extremes
    let mut s: u64 = 0x9E37_79B9_7F4A_7C15 ^ n as u64;
    let mut src = Vec::with_capacity(n);
    for i in 0..n {
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let mut v = (s >> 33) as i32;
        if i == 0 { v = i32::MIN; }
        if i == n - 1 { v = i32::MAX; }
        src.push(v);
    }
    Input {
        n,
        src,
        a_scratch: std::cell::RefCell::new(vec![0; n]),
        b_scratch: std::cell::RefCell::new(vec![0; n]),
    }
}

#[inline(always)]
fn bitonic_sort<const N: usize>(a: &mut [i32; N]) {
    let mut k = 2usize;
    while k <= N {
        let mut j = k >> 1;
        while j > 0 {
            for i in 0..N {
                let l = i ^ j;
                if l > i {
                    let dir = (i & k) == 0;
                    let lo = a[i].min(a[l]);
                    let hi = a[i].max(a[l]);
                    if dir { a[i] = lo; a[l] = hi; } else { a[i] = hi; a[l] = lo; }
                }
            }
            j >>= 1;
        }
        k <<= 1;
    }
}

pub fn run_buggy(input: &Input) {
    let n = input.n;
    let mut scr = input.a_scratch.borrow_mut();
    scr[..n].copy_from_slice(&input.src);
    scr[..n].sort_unstable(); // arm (a): the generic slice machinery
    std::hint::black_box(scr[0]);
}

pub fn run_fixed(input: &Input) {
    let n = input.n;
    let mut scr = input.b_scratch.borrow_mut();
    scr[..n].copy_from_slice(&input.src);
    // arm (b): the monomorphized network — the dispatch on the
    // compile-time-known sizes IS the rule's consumption shape.
    match n {
        8 => {
            let mut a = [0i32; 8];
            a.copy_from_slice(&scr[..8]);
            bitonic_sort::<8>(&mut a);
            std::hint::black_box(a[0]);
        }
        16 => {
            let mut a = [0i32; 16];
            a.copy_from_slice(&scr[..16]);
            bitonic_sort::<16>(&mut a);
            std::hint::black_box(a[0]);
        }
        32 => {
            let mut a = [0i32; 32];
            a.copy_from_slice(&scr[..32]);
            bitonic_sort::<32>(&mut a);
            std::hint::black_box(a[0]);
        }
        64 => {
            let mut a = [0i32; 64];
            a.copy_from_slice(&scr[..64]);
            bitonic_sort::<64>(&mut a);
            std::hint::black_box(a[0]);
        }
        128 => {
            let mut a = [0i32; 128];
            a.copy_from_slice(&scr[..128]);
            bitonic_sort::<128>(&mut a);
            std::hint::black_box(a[0]);
        }
        _ => {
            let mut a = [0i32; 256];
            a.copy_from_slice(&scr[..256]);
            bitonic_sort::<256>(&mut a);
            std::hint::black_box(a[0]);
        }
    }
}
"
        .to_string(),
    }
}

// ── the R2 bench spec: vs the sort-then-index oracle at large N. ────
#[cfg(feature = "rust_perf_bench")]
fn r2_bit_sliced_select_bench_spec() -> crate::domains::rust_perf::bench::BenchSpec {
    crate::domains::rust_perf::bench::BenchSpec {
        sizes: vec![1024, 4096, 16384, 65536],
        harness: r"
// The bit-sliced select axis (Plan 489 T3, the pre-registered
// shape): buggy = sort-then-index (the clone + the full sort);
// fixed = the portable 2-bit schedule (16 digit passes, three
// pivots each — the portable backend's standing arm; the 4-bit
// schedule only wins past the transcribed SEL_4B_MIN_N_32/64
// crossovers, regime data not ours). EQUIVALENCE lives in the
// corpus fixture (f509_r2a_1..3, exact k-th vs the oracle over
// exhaustive small-n k and large-n samples); this spec prices
// per-call wall. Alloc axis: fixed reads the input in place (the
// no-copy law IS the rule), buggy pays the clone — the honest
// incumbent cost.
pub struct Input {
    k: usize,
    src: Vec<u32>,
    scratch: std::cell::RefCell<Vec<u32>>,
}

pub fn make_input(n: usize) -> Input {
    let mut s: u64 = 0x9E37_79B9_7F4A_7C15 ^ n as u64;
    let mut src = Vec::with_capacity(n);
    for _ in 0..n {
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        src.push((s >> 33) as u32);
    }
    Input {
        k: n / 2, // the median rank
        src,
        scratch: std::cell::RefCell::new(vec![0; n]),
    }
}

fn kth_bit2(x: &[u32], k: usize) -> u32 {
    let target = k as u64;
    let mut prefix: u32 = 0;
    for shift in (0..16u32).rev().map(|i| i * 2) {
        let (t1, t2, t3) = (
            prefix | (1u32 << shift),
            prefix | (2u32 << shift),
            prefix | (3u32 << shift),
        );
        let (mut c1, mut c2, mut c3) = (0u64, 0u64, 0u64);
        for &u in x {
            c1 += (u < t1) as u64;
            c2 += (u < t2) as u64;
            c3 += (u < t3) as u64;
        }
        let digit = (target >= c1) as u64 + (target >= c2) as u64 + (target >= c3) as u64;
        prefix |= (digit as u32) << shift;
    }
    prefix
}

pub fn run_buggy(input: &Input) {
    let mut scr = input.scratch.borrow_mut();
    scr.copy_from_slice(&input.src);
    scr.sort_unstable();
    std::hint::black_box(scr[input.k]);
}

pub fn run_fixed(input: &Input) {
    let v = kth_bit2(&input.src, input.k);
    std::hint::black_box(v);
}
"
        .to_string(),
    }
}

// ── the R3 bench spec: comparator call-site vs precomputed keys. ────
#[cfg(feature = "rust_perf_bench")]
fn r3_float_twiddle_bench_spec() -> crate::domains::rust_perf::bench::BenchSpec {
    crate::domains::rust_perf::bench::BenchSpec {
        sizes: vec![256, 1024, 4096, 16384],
        harness: r"
// The float total-order key axis (Plan 489 T4, the pre-registered
// shape): buggy = the f32::total_cmp comparator call-site sort;
// fixed = the twiddle keys precomputed ONCE (the ingest cost
// INCLUDED in the timed path) + the integer sort + the inverse on
// read (the honest round trip — the keys-stay-integer regime skips
// the inverse, a further win NOT priced). EQUIVALENCE lives in the
// corpus fixture (f509_r3a_4 + f509_r3a_7: the Herf order ==
// total_cmp over the boundary lattice incl. ±0.0/±inf/±NaN, equal
// sequences over distinct-bit inputs); this spec prices per-call
// wall. Both arms allocate one working Vec per call (symmetric).
pub struct Input {
    bits: Vec<u32>,
    f_scratch: std::cell::RefCell<Vec<f32>>,
    k_scratch: std::cell::RefCell<Vec<u32>>,
}

pub fn make_input(n: usize) -> Input {
    let mut s: u64 = 0x9E37_79B9_7F4A_7C15 ^ n as u64;
    let mut bits = Vec::with_capacity(n);
    for _ in 0..n {
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        bits.push((s >> 33) as u32); // raw float bits (NaNs included)
    }
    Input {
        bits,
        f_scratch: std::cell::RefCell::new(Vec::with_capacity(n)),
        k_scratch: std::cell::RefCell::new(Vec::with_capacity(n)),
    }
}

#[inline(always)]
fn herf(u: u32) -> u32 {
    let m = (u >> 31).wrapping_neg();
    u ^ (m | 0x8000_0000)
}
#[inline(always)]
fn unherf(o: u32) -> u32 {
    let m = (o >> 31).wrapping_sub(1);
    o ^ (m | 0x8000_0000)
}

pub fn run_buggy(input: &Input) {
    let mut scr = input.f_scratch.borrow_mut();
    scr.clear();
    scr.extend(input.bits.iter().map(|&b| f32::from_bits(b)));
    scr.sort_by(f32::total_cmp); // the call-site comparator
    std::hint::black_box(scr[0]);
}

pub fn run_fixed(input: &Input) {
    let mut scr = input.k_scratch.borrow_mut();
    scr.clear();
    scr.extend(input.bits.iter().map(|&b| herf(b))); // transform once
    scr.sort_unstable();                             // integer machinery
    std::hint::black_box(f32::from_bits(unherf(scr[0]))); // read-back
}
"
        .to_string(),
    }
}

// ── the R4 bench spec: branchy push vs the butterfly. ───────────────
#[cfg(feature = "rust_perf_bench")]
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
fn r4_butterfly_compact_bench_spec() -> crate::domains::rust_perf::bench::BenchSpec {
    crate::domains::rust_perf::bench::BenchSpec {
        sizes: vec![64, 256, 1024, 4096],
        harness: r"
// The oblivious compaction axis (Plan 489 T5, the pre-registered
// shape): buggy = the branchy push filter (the plain-perf incumbent
// shape; the auto-vectorized retain arm is priced in the b509
// fixture's disclosure table); fixed = the butterfly compaction
// (the ascending set-bit decomposition). The measured DISCLOSURE
// (b509 fixture f509_r4a_4, -O on amo) shows the branchy forms
// WINNING the plain axis — the butterfly's value axis is
// OBLIVIOUSNESS with secret-derived marks (correctness there, not
// perf); this spec prices the plain axis honestly. EQUIVALENCE
// lives in the corpus fixture (f509_r4a_1..3: stable marked order,
// exact count, front-segment equality vs a retain reference).
// Alloc axis: both arms write into caller-owned scratches (the
// butterfly's prefix scratch is held in the Input — the source's
// own P-array discipline).
pub struct Input {
    src: Vec<u32>,
    marks: Vec<u8>,
    push_scratch: std::cell::RefCell<Vec<u32>>,
    buf_scratch: std::cell::RefCell<Vec<u32>>,
    p_scratch: std::cell::RefCell<Vec<u64>>,
}

pub fn make_input(n: usize) -> Input {
    let mut s: u64 = 0x9E37_79B9_7F4A_7C15 ^ n as u64;
    let mut src = Vec::with_capacity(n);
    let mut marks = Vec::with_capacity(n);
    for _ in 0..n {
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        src.push((s >> 33) as u32);
        marks.push((s >> 31 & 1) as u8); // ~50% density, deterministic
    }
    Input {
        src,
        marks,
        push_scratch: std::cell::RefCell::new(Vec::with_capacity(n)),
        buf_scratch: std::cell::RefCell::new(vec![0; n]),
        p_scratch: std::cell::RefCell::new(vec![0; n.next_power_of_two() + 1]),
    }
}

#[inline(always)]
fn ct_ge(i: u64, thr: u64) -> u64 {
    1 ^ (i.wrapping_sub(thr) >> 63)
}

#[inline(always)]
fn cswap(x: &mut [u32], i: usize, j: usize, sw: u64) {
    let mask = ((sw & 1) as u32).wrapping_neg();
    let d = (x[i] ^ x[j]) & mask;
    x[i] ^= d;
    x[j] ^= d;
}

fn compact_pow2(x: &mut [u32], marks: &[u8], z: u64, p: &mut [u64]) -> u64 {
    let size = x.len();
    p[0] = z;
    for i in 0..size {
        p[i + 1] = p[i] + (marks[i] != 0) as u64;
    }
    let (mut s, mut d) = (0u32, 1usize);
    while d < size {
        let step = d << 1;
        let mut b = 0usize;
        while b < size {
            let pm = p[b + d];
            let thr = pm & (d as u64 - 1);
            let flip = (pm >> s) & 1;
            for i in 0..d {
                let sw = ct_ge(i as u64, thr) ^ flip;
                cswap(x, b + i, b + d + i, sw);
            }
            b += step;
        }
        d <<= 1;
        s += 1;
    }
    p[size] - z
}

pub fn run_buggy(input: &Input) {
    let mut out = input.push_scratch.borrow_mut();
    out.clear();
    for (i, &v) in input.src.iter().enumerate() {
        if input.marks[i] != 0 {
            out.push(v);
        }
    }
    std::hint::black_box(out.first().copied());
}

pub fn run_fixed(input: &Input) {
    let mut buf = input.buf_scratch.borrow_mut();
    let mut p = input.p_scratch.borrow_mut();
    buf.copy_from_slice(&input.src);
    let n = input.src.len() as i64;
    let (mut rem, mut l, mut ml) = (n as u64, 0i64, 0u64);
    while rem > 0 {
        let size = (rem & rem.wrapping_neg()) as i64;
        let z = ml.wrapping_sub(l as u64) & (size as u64 - 1);
        let mr = compact_pow2(
            &mut buf[l as usize..(l + size) as usize],
            &input.marks[l as usize..(l + size) as usize],
            z,
            &mut p,
        );
        if l > 0 {
            for i in 0..l as usize {
                let sw = ct_ge(i as u64, ml);
                cswap(&mut buf, i, size as usize + i, sw);
            }
        }
        l += size;
        ml += mr;
        rem &= rem - 1;
    }
    std::hint::black_box(ml);
}
"
        .to_string(),
    }
}

// ── the R5 bench spec: BinaryHeap incumbent vs the accumulator. ─────
#[cfg(feature = "rust_perf_bench")]
fn r5_topk_accumulator_bench_spec() -> crate::domains::rust_perf::bench::BenchSpec {
    crate::domains::rust_perf::bench::BenchSpec {
        sizes: vec![64, 256, 1024, 4096, 16384],
        harness: r"
// The streaming top-k axis (Plan 489 T5, the pre-registered shape):
// buggy = the BinaryHeap incumbent (push, pop-when-over, drain +
// sort); fixed = the sorted pow2 accumulator (B = 16 >= k, block-
// sorted-descending merge-min, the n <= 2B fast path, the max-pad
// tail). k is FIXED at 16 (the accumulator sizing is the rule's
// content; k sweeps live in the corpus fixture's grid). EQUIVALENCE
// lives in the corpus fixture (f509_r5a_1..3 vs full-sort and heap
// references over the (k, n) grid); this spec prices per-call wall.
// Alloc axis: both arms use caller-owned scratches; the heap's
// with_capacity is outside the timed path on both postures.
pub struct Input {
    k: usize,
    src: Vec<i32>,
    heap_scratch: std::cell::RefCell<Vec<i32>>,
    acc_scratch: std::cell::RefCell<Vec<i32>>,
}

pub fn make_input(n: usize) -> Input {
    let mut s: u64 = 0x9E37_79B9_7F4A_7C15 ^ n as u64;
    let mut src = Vec::with_capacity(n);
    for _ in 0..n {
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        src.push((s >> 33) as i32);
    }
    Input {
        k: 16,
        src,
        heap_scratch: std::cell::RefCell::new(Vec::with_capacity(16)),
        acc_scratch: std::cell::RefCell::new(vec![0; 16]),
    }
}

pub fn run_buggy(input: &Input) {
    let k = input.k;
    let mut heap = std::collections::BinaryHeap::with_capacity(k);
    for &v in &input.src {
        heap.push(v);
        if heap.len() > k {
            heap.pop();
        }
    }
    let mut out = input.heap_scratch.borrow_mut();
    out.clear();
    out.extend(heap.into_vec());
    out.sort_unstable();
    std::hint::black_box(out[0]);
}

pub fn run_fixed(input: &Input) {
    let k = input.k;
    let b = 16usize; // pow2 >= k
    let mut out = input.acc_scratch.borrow_mut();
    if input.src.len() <= 2 * b {
        let mut tmp: Vec<i32> = input.src.to_vec();
        tmp.sort_unstable();
        out[..k].copy_from_slice(&tmp[..k]);
        std::hint::black_box(out[0]);
        return;
    }
    let mut acc: Vec<i32> = input.src[..b].to_vec();
    acc.sort_unstable();
    let mut blk = vec![0i32; b];
    let mut pos = b;
    while pos + b <= input.src.len() {
        blk.copy_from_slice(&input.src[pos..pos + b]);
        blk.sort_unstable_by(|a, b| b.cmp(a));
        for i in 0..b {
            acc[i] = acc[i].min(blk[i]);
        }
        acc.sort_unstable();
        pos += b;
    }
    if pos < input.src.len() {
        let rem = input.src.len() - pos;
        blk[..rem].copy_from_slice(&input.src[pos..]);
        for v in blk[rem..].iter_mut() {
            *v = i32::MAX;
        }
        blk.sort_unstable_by(|a, b| b.cmp(a));
        for i in 0..b {
            acc[i] = acc[i].min(blk[i]);
        }
        acc.sort_unstable();
    }
    out[..k].copy_from_slice(&acc[..k]);
    std::hint::black_box(out[0]);
}
"
        .to_string(),
    }
}
