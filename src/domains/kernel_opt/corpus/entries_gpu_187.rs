//! Batch 493 (nominal 484 at claim; numbered at landing) — the top-k
//! cluster slice A of the 11-13 delta-sweep pool (Plan 463 / Research
//! 499). Sources: ggml-org/llama.cpp @ `57d04820` (#31084, MIT) and
//! ashhart/tensorfold @ `6a62797e` (Apache-2.0); the pool's lead row
//! (uzu `f271cdf` #1102, MIT) adjudicated COUNT-NEUTRAL at T1 — see
//! the Batch-484 rider on `radix-select-ordered-key-topk`
//! (`entries_gpu_20`) rather than a third file here. T0 fresh clones
//! `.raw/b484/{llamacpp,tensorfold,uzu}` 2026-12-10, every staged
//! quote byte-verified at its pin by this lane (the commit bodies
//! carry the staged quotes VERBATIM; the llamacpp staged body-quote
//! sits in the commit body's tail, past the PR bullet history);
//! clones removed at the landing commit.
//!
//! TWO rules, ONE count-neutral rider:
//! - R2 `deterministic-scan-tie-rank-replaces-atomic-compaction`
//!   (llamacpp): the gather/emit pass that compacts top-k survivors
//!   through atomic counters makes BOTH the tied order AND the tie
//!   SUBSET scheduling-dependent — the deterministic form counts
//!   ties in the selection pass (reusing the last histogram), ranks
//!   every kept element through exclusive scans, and writes each
//!   exactly once in column order; byte-identical across runs AND
//!   measured faster (the determinism is not paid for).
//! - R3 `block-bounded-topk-prune-max-vs-kth-vector-compare`
//!   (tensorfold): a full selection whose insertion walk is the hot
//!   path blocks 32 keys at a time — one `@reduce(.Max)`-class
//!   vector compare of the block's largest key against the k-th
//!   skips the whole block, and the whole-row non-finite validation
//!   runs BEFORE the skip so a NaN/−Inf inside a skipped block is
//!   still refused (the planted test pins exactly that).
//! - RIDER (count-neutral, lands on `entries_gpu_20`'s radix rule):
//!   uzu `f271cdf` — the T1 adjudication found the staged row's
//!   mechanism OWNED (B115's single-threadgroup two-8-bit-histogram
//!   select + B427's counting form); uzu's instance deltas (the
//!   threadgroup-prefix-sum k-th refinement, the packed
//!   `winner_orders` tie order, the optional unsorted arm) land as
//!   rider text on the owning rule.
//!
//! Decision-content grade throughout: the llamacpp commit CARRIES an
//! in-commit perf claim ("reducing top-k times by ~20-45% on M5
//! Ultra" — body verbatim), but the Rust corpus cannot price a GPU
//! simdgroup-scan arm, and the determinism half is the portable
//! decision content — NotBenchable-by-platform, honestly; the
//! tensorfold commit ships no timing (its own doc says the bounded
//! top-k "walked all 248,320 logits one at a time" — the skip is a
//! correctness-preserving work cut, the win upstream-provenance).
//! No GOAT cells owed (asserted — the Batch-485/471 validator-axis
//! disclosure). Plan 463 / Research 499. Batch 493.

use crate::KernelRule;

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn entries() -> Vec<KernelRule> {
    vec![
        // -- determinism: the atomic-compaction gather makes the tied
        // order (and the tie subset) scheduling-dependent; the scan
        // rank form is byte-identical across runs AND faster. --
        KernelRule {
            rule_id: "deterministic-scan-tie-rank-replaces-atomic-compaction"
                .to_string(),
            gpu_concept: "MECHANISM (deterministic tie-rank compaction for top-k selection; category D — the dispatch/selection-emit lane, beside the radix-select family): a selection pass that finds the threshold (radix histograms / bucket scans) but EMITS survivors through atomic-counter compaction (`atomicAdd(&greater_count)`, `atomicAdd(&equal_count)`) makes the output SCHEDULING-DEPENDENT twice over — the tied candidates at the threshold land in arrival order (not column order), and when ties outnumber the remaining slots WHICH ties survive depends on thread scheduling too. The deterministic form: count each thread's strict-above and tied elements over a CONTIGUOUS chunk (warp-contiguous layout, stride-lane reads), rank every kept element through EXCLUSIVE SCAN bases (per-warp totals parked in the now-unused histogram bins / a `warp_ties[]` shared array, first-warp `simd_prefix_exclusive_sum` computes each warp's base), then write each kept element EXACTLY ONCE at its column-order rank — ballot + popcount of lower lanes (`tie_pos = pos + popc(ties & ((1 << lane) - 1))`) or lane-major ranks — so the result is byte-identical across runs and across replays. THE TIE-SUBSET HALF IS LOAD-BEARING, not a nicety: with more tied candidates than remaining slots, the kept subset must be the LOWEST columns (stable-sort semantics) — the Metal form states it as its own regime (`if (tie_total <= top_k - above_total)` direct lane-major writes, else a per-step cross-lane scan ranking ties in column order), the CUDA form rides the per-block tie counts of the LAST histogram pass (the histogram already counted each block's ties in the threshold bin — the counting pass is REUSED, never re-run) plus the warp-serial prefix. THE COUNTERS DIE: `equal_count` leaves the state struct, the separate counter-reset kernel launch disappears, and the emit pass reads the selection pass's own histograms — one fewer launch per row chunk. THE CONTIGUITY IS PART OF THE LAW: the strided `col += blocks_per_row * BLOCK_SIZE` walk becomes whole-tile contiguous ranges per block (`block_cols`), so the per-thread chunk counts are cheap prefix bases, not scattered reads; the state is `alignas(128)` so different rows' (now fewer) gather atomics never share a cache line. THE VERIFICATION DISCIPLINE RIDES THE SAME COMMIT: the backend test harness gains a `deterministic(backend)` virtual + a SECOND graph-copy byte-compare (`same_output`) — a determinism claim is asserted by replaying the same graph twice, never by inspection. THE PERF CLAIM IS UPSTREAM PROVENANCE, NEVER A BAR HERE: 'Replace the two atomic compaction loops with a deterministic scheme ... reducing top-k times by ~20-45% on M5 Ultra' (commit body verbatim, ggml-org/llama.cpp @ 57d04820 #31084) — the determinism is NOT paid for (the atomic version's contention and the reset launch were the cost), but the Rust corpus cannot price a GPU simdgroup-scan arm; the DECISION CONTENT is portable: the determinism contract, the tie-subset rule, the reused-histogram counting, the exclusive-scan ranking. ADJUDICATIONS (in-rule): the gpu_20 radix-select family (B107/B115/B251/B427 + the Batch-484 rider) owns the SELECTION threshold machinery — how the k-th and its bucket are FOUND (packed ordered keys, two 8-bit histogram passes, bitmap suffix counts); THIS owns the EMIT half — how the kept elements are WRITTEN once the threshold is known — the two compose (their own source keeps both halves in one kernel), never merge; order-stable-topk-via-index-sort (B32c) and topk-select-nth-over-full-vocab-sort (B43) are CPU sort/partition forms with payload movement — different mechanism class, the scan-rank law is what they cannot express (a stable emit with zero payload movement and no sort); the Issue-940 determinism doctrine is the WHY (any pick crossing a sync/replay boundary pins its reduction order and tie rule) — this rule is that doctrine's kernel-emit instance, the tie rule it pins is FIRST-INDEX/COLUMN-ORDER and the subset rule is LOWEST-COLUMNS-WIN; Issue-940's f32-reduction carve-out is about REDUCTION order — this is SELECTION order, the sibling law, same doctrine different axis. REGIME: selection/emit passes feeding byte-replay, greedy decode, quorum-synced or test-compared outputs (determinism required AND the emit pass is hot); a threshold-finding pass already exists. ANTI-REGIME: an unconsumed, never-compared selection (the atomics are fine there — the law's own honest boundary); payloads so small the scan overhead dominates (upstream ships a size router; the k<=128 iterative-argmax lane coexists); quoting the 20-45% figure as a portable bar (box/compiler provenance). GRADE: NotBenchable-by-platform — the win needs the GPU emit pass; the fixture pins the portable half (differential determinism + tie-subset + column-order + the reused-counting contract) as a CPU model. Fixture f493_r2 — the CPU-twin model, disclosed: a strided-atomic emit twin vs a chunked scan-rank twin over planted ties, asserting byte-identical replays, the lowest-columns subset under tie pressure, and write-once (no duplicate indices). FACE (Batch 496, Plan 473 — the deterministic tie-selection cross-repo cluster, count-neutral): the same window's sources pin their OWN tie rules at each site, the Issue-940 doctrine corroborated across four repos — uzu `f271cdf` #1102 'ties go to the lowest column' (already carried as the entries_gpu_20 radix-select rider, B493), tensorfold `71db94b9f` 'a planted control for the tie rule (the highest lane among equal groups), red on the tie rows' (LANE-level highest, a review commit whose whole body is the tie rule), and tensorfold `b9adcc3b7` '(lower group on ties)' (GROUP-level lowest, the group-limited-selection-typed-route-refusals-sass-identity rule, entries_gpu_189) — tensorfold itself carries TWO documented tie rules at different levels (lane-highest, group-lowest); the doctrine is not 'pick one rule' but 'each site pins its own, and the pin is load-bearing wherever the pick crosses a sync/replay boundary'. Plan 463 / Research 499 R2. Batch 493. FACE (Batch 580, Plan 579 / Research 585 — cloudflareresearch/infire @ eab00796, Apache-2.0 — the warp-topk tie pin instance, count-neutral): the router's warp-per-row sigmoid top-k pins the same total-order tie law across TWO implementations — inference.cu:4834-4839 verbatim: 'Warp-per-row sigmoid top-k for decode batches (no histogram): each lane owns NUM_EXPERTS/32 experts in registers and runs TOP_K rounds of warp-argmax (5 butterfly shuffles each). The block-wide kernel's per-warp merge + serial thread-0 combine costs ~9us at n=1; this is ~1.5-2us. Bit-identical selection: same sigmoid/bias math, same (rank desc, expert asc) tie-break, same normalization order.' — the (rank desc, expert asc) total-order tie pin held bit-identical across the block-wide kernel AND the warp-per-row kernel (two implementations, one tie law — the Issue-940 law corroborated); the register-resident lane ownership is the scan-free form of this rule's rank law — the winner-invalidation clause (inference.cu:4896-4897, verbatim): 'Winner lane invalidates its entry (compile-time unrolled compare: dynamic register indexing would demote rank[] to local memory).' Quotes re-verified at the pin this session. Count-neutral. FACE (Batch 598, Plan 592 / Research 598 — Anemll/anemll-forge @ 3a819580 (branch qwen4-35B, MIT), count-neutral — the sorted-gather mechanism, the THIRD spelling of the selection-order law beside scan-rank counting (this rule) and the packed-key family): the QSA sparse-attention block selection's unsorted arm appended its 512 blocks through 'atomic_fetch_add_explicit(&out_pos, 1u, memory_order_relaxed)' — thread-FINISH order — so 'logits past position 2,048 changed from run to run (KL 0.001 - 0.006)' (M6_C_OPTIMIZE.md Kept row); the Q4H_QSA_SORTED arm (default-on resident Macs, max_ctx <= 131072, 'block lists in a fixed order: repeatable output') marks candidates into sel/tie threadgroup BITMAPS and the finish closure emits 'every block in sel, then the first rem blocks in tie, ascending' — canonical ascending-index emission with the tie-subset rule (lowest indices win the remaining slots) carried BY CONSTRUCTION, no counting scan, no payload sort; 'Now byte-identical over 3 launches, 2 texts, INT8 on and off; same speed' — the determinism free. The same commit fixed the missing m4_conc_barrier after the index q_proj (the RAW edge beside the ordering fix). Source: research/qwen4/m6_ane/q4_metal4_full.inc.mm:8892-8893 (the env + the gate) + q4_dense_kernels.metal:8655 (qsa_index_select_batch_m3u_t<DEC, SORTED>) + :8931-8932 (the mark/finish ascending arm) vs :8934-8950 (the atomic append it replaces) + :8952-8959 (the four instantiations); M6_C_OPTIMIZE.md §4 + the Kept row. Quotes byte-verified at the pin. Batch 598, count-neutral. FACE (Batch 628d — Plan 635 T5 / Research 639, count-neutral — eris @ `0b5ffbd644d1` MPL-2.0, foreplay-eris/src/living/mind.rs:819-821 + the whim fn :1202-1209, quotes byte-verified at the pin 2026-12-29; the inference CORRECTED at verdict 71294e91 r1 — this is a PREFERENCE PERTURBATION on every candidate, never a tie-only nudge): the CPU-side DAILY VARIATION half beside this rule's tied-order law — the social-visit pick compares candidates through '(a.like + self.whim(id, a.who)).total_cmp(&(b.like + self.whim(id, b.who)))' (:820-821) where 'fn whim' (:1202-1209) folds id ^ other·31 ^ (now/DAY)·101 through an integer avalanche ('.wrapping_mul(2_654_435_761) >> 22) as f32 / 1024.0 * 0.5'). THE HONEST SHAPE (corrected): the jitter is added to EVERY candidate's like over the eligible set (the filter is like > 0.25), and its [0, 0.5) span is comparable to the like span itself — on a given day it genuinely REORDERS preferences (a 0.3-like + 0.49-whim candidate beats a 0.75-like + 0.01-whim one); it is a deterministic per-day preference perturbation derived from the candidate identities, NOT a tie-break. What it still honors of this rule's law: for a FIXED day the comparator outcome is a pure function of the candidate identities (id, other, like) — the same population same-day always compares the same way, no mutable RNG state threaded or replayed; and the day term rotates the perturbation daily so no ordering pins forever. THE RESIDUAL TIE (disclosed): whim has only 1024 levels and `max_by` returns the LAST maximum on an exact-equal sum, so a residual tie falls to storage order — full order-independence would need a final id key; the sim accepts the residual tie (the storage order is allowed to call that coin). Compose, never merge: the deterministic-scan law owns the EMIT order under equal keys (the kernel form removes the scheduler from the tie order); this face owns a SELECTION comparator whose PERTURBATION is derived rather than random — the derived-vs-threaded-RNG half, with the residual-tie fallthrough named. FACE ×2 (Batch 628f — Plan 635 T6 / Research 639, count-neutral — rockforge @ `432a41dfc682` per-file licenses (runtime MPL), source/crates/foreplay-terrain/src/rockforge/bound_cave.rs:736-746 (`point_key` + `crossing`) + :441-445 (the seam-edge tuple) + :691 (the column sort) + :858-884 (the Builder vertex map) + :449 (the interval sort), quotes byte-verified at the pin 2026-12-29; T0b — the vertex map is `HashMap<[u32; 3], u32>` keyed on the bit-key, `edges.insert(edge)` reads a duplicate as a topology REFUSAL ('RockForge cave terrain seam topology is incompatible'), and `intervals.sort_unstable_by(|a, b| a[0].total_cmp(&b[0]))` (:449) sorts the seam intervals under the same total-order doctrine): (1) THE BIT-KEY ORDER-CANONICALIZATION half — `point_key(p: Vec3) -> [u32; 3]` = `p.to_array().map(|n| if n == 0.0 { 0 } else { n.to_bits() })` is a bit-exact total order over positions (the `n == 0.0 → 0` fold makes ±0.0 ONE key — a float compare cannot: −0.0 and +0.0 differ in raw u32 order while equal in value), and the cave-mesher canonicalizes its PROCESSING ORDER through it at three sites: `crossing()` orders its two endpoints `if point_key(a.p) <= point_key(b.p)` so the SAME unordered edge pair yields the same processed order regardless of which side the caller handed first (:743-746); the column sort `indices.sort_unstable_by_key(|&column| point_key(columns[column][0].p))` (:691) gives each prism a POSITION-BASED column order — the prism's upper/lower layer pairs (:692-694) then split its quad side faces along the SAME diagonal everywhere, and neighbouring prisms sharing corners share the sorted order, so the shared side face of two adjacent prisms splits along the same diagonal (a corner-order-dependent split would tear the surface along prism boundaries); the seam-edge identity is a SORTED TUPLE of the two endpoint bit-keys (`let mut edge = [point_key(a), point_key(b)]; edge.sort_unstable(); edges.insert(edge)` :441-444) so edge (a,b) and (b,a) collapse to ONE key and a duplicate insert is the topology error, never a missed duplicate. This is the scan-tie law's INPUT-CANONICALIZATION arm: the emit order this rule pins is reachable only when the operands' order is itself a function of the VALUES — the bit-key makes arrival order disappear before any emit/compare runs. (2) THE BIT-KEY IDENTITY half — the same point_key wearing the MAP-KEY role: the Builder's vertex dedup `*self.vertices.entry(point_key(point)).or_insert_with(|| { ... positions_m.push(point.to_array()); index })` (:878-884) — bit-exact float identity: two vertices dedup iff their components' BITS match after the ±0.0 fold; float EQUALITY cannot do this job as a map key (f32 has no Eq — and conceptually −0.0 == +0.0 compares true, while NaN != NaN means an equality-keyed map never dedups anything) — it is a RAW `to_bits` key WITHOUT the fold that would split −0.0 from +0.0 (duplicated shared geometry); the bit-key makes zeros dedup (the fold collapses them) and distinct-NaN-payloads stay distinct vertices (bit patterns differ → distinct keys, honest for a mesher). Compose: the entries_191 canonicalization hashes STATE (its ±0.0 fold serves a checksum), this dedups GEOMETRY (its fold serves an identity key) — the same fold, the same determinism doctrine, different structures; the scan-tie law owns the emit order, this face's two halves are its input-canonicalization and identity arms.".to_string(),
            ref_shape: r"// ref_shape: the selection found the threshold; the EMIT pass
// compacts survivors through atomic counters — the tied order (and
// with more ties than slots, WHICH ties survive) depends on thread
// scheduling. Two runs of the same input can disagree byte-wise.
fn emit_atomic_compaction(
    keys: &[u32],      // ordered keys, ascending = score order
    threshold: u32,
    rank: usize,       // slots left for ties (k - above_total)
    k: usize,
    dst: &mut [Option<usize>], // len k
    greater: &mut u32, // shared atomic counters
    equal: &mut u32,
    strided: impl Fn(usize) -> Option<usize>, // scheduling-visible visit order
) {
    dst.iter_mut().for_each(|d| *d = None);
    let mut col = 0usize;
    while let Some(i) = strided(col) {
        col += 1;
        let key = keys[i];
        if key > threshold {
            // arrival order — NOT column order
            let pos = *greater;
            *greater += 1;
            dst[pos as usize] = Some(i);
        } else if key == threshold {
            let pos = *equal;
            *equal += 1;
            if (pos as usize) < rank {
                // arrival order decides WHICH ties survive
                dst[k - rank + pos as usize] = Some(i);
            }
        }
    }
}
".to_string(),
            opt_pattern: r"// optimized: ties COUNTED per contiguous chunk, ranked by
// exclusive-scan bases, written exactly once in column order.
// Byte-identical across runs and across replays.
fn emit_scan_rank(
    keys: &[u32],
    threshold: u32,
    rank: usize,
    k: usize,
    dst: &mut [Option<usize>], // len k
    chunks: usize,             // the thread/warp count of the model
) {
    dst.iter_mut().for_each(|d| *d = None);
    let n = keys.len();
    let chunk_len = n.div_ceil(chunks);
    // pass 1 (per chunk): count above + ties in MY contiguous range
    let mut above = vec![0u32; chunks];
    let mut ties = vec![0u32; chunks];
    for c in 0..chunks {
        let (lo, hi) = (c * chunk_len, ((c + 1) * chunk_len).min(n));
        for i in lo..hi {
            if keys[i] > threshold {
                above[c] += 1;
            } else if keys[i] == threshold {
                ties[c] += 1;
            }
        }
    }
    // pass 2 (once): exclusive-scan the per-chunk totals into bases
    let mut base_above = [0u32; 64];
    let mut base_ties = [0u32; 64];
    for c in 1..chunks {
        base_above[c] = base_above[c - 1] + above[c - 1];
        base_ties[c] = base_ties[c - 1] + ties[c - 1];
    }
    let above_total: u32 = base_above[chunks - 1] + above[chunks - 1];
    let _ = above_total;
    // pass 3 (per chunk): each kept element writes ONCE at its rank;
    // ties fill [k - rank, k) in column order — lowest columns win.
    for c in 0..chunks {
        let (lo, hi) = (c * chunk_len, ((c + 1) * chunk_len).min(n));
        let mut na = 0u32;
        let mut nt = 0u32;
        for i in lo..hi {
            let key = keys[i];
            if key > threshold {
                dst[(base_above[c] + na) as usize] = Some(i);
                na += 1;
            } else if key == threshold {
                let tie_pos = base_ties[c] + nt;
                if (tie_pos as usize) < rank {
                    dst[k - rank + tie_pos as usize] = Some(i);
                }
                nt += 1;
            }
        }
    }
}
".to_string(),
        },

        // -- work cut: a selection's insertion walk skips whole blocks
        // whose largest key cannot beat the k-th — one vector compare
        // — with the whole-row non-finite validation BEFORE the skip.
        // --
        KernelRule {
            rule_id: "block-bounded-topk-prune-max-vs-kth-vector-compare".to_string(),
            gpu_concept: "MECHANISM (block-bounded top-k pruning on one vector compare; category D — the selection work-cut lane): a streaming top-k whose per-element cost is an INSERTION walk (compare-shift loop against the current k-th) pays the full walk for every key that cannot enter — the fix blocks the row (a SIMD-width window, 32 lanes in the source), keys the block once (`@reduce(.Max)`-class vector max of the block's ordered keys), and SKIPS the whole block's insertion walk with ONE compare against the k-th selected key (`filled == k and block_max <= selected[k-1].key → continue`) — the selection stays EQUAL to the scalar walk because a block whose largest key cannot beat the k-th cannot change any slot (insertion order, ties included: the tie rule 'insert after equal keys so ties keep id order' is preserved by skipping only blocks that provably cannot insert). THE CORRECTNESS HALF IS LOAD-BEARING AND ORDERED: the whole-row NON-FINITE validation runs BEFORE the skip — every block's exponent pattern is checked (`row & 0x7f80 == 0x7f80` any-lane reduce in the source) so a NaN/−Inf sitting inside a block the skip would bypass is STILL REFUSED; the source ships the planted test for exactly this ('a non-finite word inside a block the selection skips is still refused' — −inf planted in the third block while k filled in the first). The skip arm is GATED on the selection being FULL (`filled == k`): before the k-th exists every block must walk (there is nothing to compare against). The ORDERED-KEY domain is the enabler: the keys are a total-order transform of the values (BF16 twiddle in the source — the sign-bit flip that makes u16 integer order == numeric order, with −0 normalized to the 0x8000 sentinel), so one integer max is the block's true numeric max and `<=` against the k-th key is exact — no epsilon, no float compare hazards; the source's own test sweeps 'every finite word and both zeros' for the key transform. THE TAIL IS SCALAR: the final partial block (row length not a multiple of the block width) walks element-wise — the vector code stays in-bounds, never masks a speculative over-read. THE EVIDENCE BATTERY IS THE PORTABLE HALF: a 400-row differential test (seeded PRNG) compares the blocked selection against the SCALAR WALK IT REPLACES over ties, both zeros, grammar masks, ragged tails, NaN and −inf; the narrow-value arm ('eight adjacent words: k-th keys and block maxima often differ by one') stress-tests the skip predicate at its knife edge; planted controls (skip one key too eagerly; check finiteness AFTER the skip) both red. PERF PROVENANCE, NEVER A BAR: the source ships no timing — the work cut is structural (each skipped block saves 32 insertion walks at one vector compare; the win scales with how full the selection gets early and how clustered the large keys are — the source's own host test plants 'big values late in the row, so early blocks are full and later skipped', the favorable regime, as a test case, disclosed as a test-arm choice not a benchmark); the bounded top-k sits behind every sampled row ('Metal 27B verify, and the Qwen 3.5/3.6 CUDA engine through the shared draw' — body verbatim, ashhart/tensorfold @ 6a62797e). ADJUDICATIONS (in-rule): exact-lower-bound-prune-includes-blend-radius (shader_perf B374) owns the SHADER-domain prune-by-lower-bound (raymarch blend radius — different domain, same skip-on-bound shape — cite kin, compose never merge); swa-evicted-prefix-tile-analytic-skip (gpu_133) owns the ATTENTION-side analytic skip (its skip predicate is eviction geometry, not a selection threshold); sentinel-id-skip-shrinks-work-set-zero-unowned-rows (gpu_127) owns the sentinel/zero-row work-shrink; ascii-run-swar-block-skip (B243, rust_perf) owns the TEXT-domain block skip (dispatch-domain kin only — the shared idea 'skip a whole run on one vector classify' at a different data domain); the gpu_20 radix family owns the SELECTION side this prune composes WITH (a radix select's threshold pass could feed this prune's k-th — compose at the consumer, this rule needs only 'a full k-th exists'); sampled-topk stands apart (no threshold, no prune arm). REGIME: streaming/insertion-style top-k over rows of ordered keys (sampling draws, verify windows, candidate ranking) where the insertion walk is the hot path and outputs are compared or replayed; block width = the platform SIMD width. ANTI-REGIME: heap/partial-sort selectors (the walk is not per-element linear — prune the heap instead); selections whose k-th is unavailable (k > row — the gate is `filled == k`, never assumed); moving the non-finite check after the skip (the planted red — validation is per-block, before the bypass); masking speculative over-reads past the row end (the tail walks scalar). GRADE: NotBenchable-by-platform — the vector max is the GPU/SIMD arm; the fixture pins the portable half (skip-predicate equivalence vs the scalar walk, the finiteness-before-skip refusal, the knife-edge block maxima, the planted controls) as a CPU model. Fixture f493_r3 — the CPU-twin model, disclosed: blocked-skip selection vs scalar walk over planted ties/zeros/tails/NaN, the skipped-block refusal arm, and the not-full gate arm. Plan 463 / Research 499 R3. Batch 493.".to_string(),
            ref_shape: r"// ref_shape: the insertion walk is the hot path — every key of
// every block pays the compare-shift walk even when the block
// cannot possibly enter (its largest key is below the k-th).
fn select_walk_all(key_of: &[u16], k: usize, selected: &mut Vec<(u16, usize)>) -> Result<(), SelectError> {
    selected.clear();
    for (id, &word) in key_of.iter().enumerate() {
        // whole-row validation as it walks
        if is_nonfinite(word) {
            return Err(SelectError::Nonfinite);
        }
        let rank = ordered_key(word);
        if selected.len() == k && rank <= selected[k - 1].0 {
            continue;
        }
        // the insertion walk — paid for every considerate key
        let at = selected.len().min(k - 1);
        let mut slot = at;
        while slot > 0 && rank > selected[slot - 1].0 {
            slot -= 1;
        }
        selected.insert(slot, (rank, id));
        if selected.len() > k {
            selected.pop();
        }
    }
    Ok(())
}
".to_string(),
            opt_pattern: r"// optimized: block the row; ONE vector max of the block's
// ordered keys vs the k-th skips the whole block's walk. The
// non-finite validation runs BEFORE the skip — a NaN/-inf inside
// a skipped block is still refused. The tail block walks scalar.
const BLOCK: usize = 32;

fn select_block_skip(
    key_of: &[u16], k: usize, selected: &mut Vec<(u16, usize)>,
) -> Result<(), SelectError> {
    selected.clear();
    let mut at = 0usize;
    while at + BLOCK <= key_of.len() {
        let block = &key_of[at..at + BLOCK];
        // validation BEFORE the skip — never moved after it
        if block.iter().any(|&w| is_nonfinite(w)) {
            return Err(SelectError::Nonfinite);
        }
        if selected.len() == k {
            let block_max = block.iter().copied().max().unwrap_or(0);
            if block_max <= selected[k - 1].0 {
                at += BLOCK; // one compare replaces 32 walks
                continue;
            }
        }
        for (off, &word) in block.iter().enumerate() {
            consider(selected, k, ordered_key(word), at + off)?;
        }
        at += BLOCK;
    }
    // tail: scalar walk, in-bounds, validated as it goes
    for (id, &word) in key_of[at..].iter().enumerate() {
        if is_nonfinite(word) {
            return Err(SelectError::Nonfinite);
        }
        consider(selected, k, ordered_key(word), at + id)?;
    }
    Ok(())
}

fn consider(
    selected: &mut Vec<(u16, usize)>, k: usize, rank: u16, id: usize,
) -> Result<(), SelectError> {
    if selected.len() == k && rank <= selected[k - 1].0 {
        return Ok(());
    }
    let mut slot = selected.len().min(k - 1);
    while slot > 0 && rank > selected[slot - 1].0 {
        slot -= 1;
    }
    selected.insert(slot, (rank, id));
    if selected.len() > k {
        selected.pop();
    }
    Ok(())
}

fn is_nonfinite(word: u16) -> bool {
    word & 0x7f80 == 0x7f80 // exponent all ones: NaN or ±Inf
}

fn ordered_key(word: u16) -> u16 {
    // f16/bf16 twiddle: sign flip makes u16 order == numeric order
    if word & 0x7fff == 0 {
        return 0x8000; // -0/+0 share a key
    }
    word ^ (if word & 0x8000 == 0 { 0x8000 } else { 0xffff })
}
".to_string(),
        },
    ]
}
