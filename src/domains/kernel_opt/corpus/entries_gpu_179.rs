//! Batch 364 — the `InferenceForge` `kernel_opt` tranche (Plan 375 / Research 408;
//! `jcaip/sglang-fork` @ `adc91c6` (PR3, the R1 source) — a fork of
//! `sgl-project/sglang`, LICENSE Apache-2.0 inherited, re-verified in-tree at
//! the pin; the T0-diff read completed 2026-12-02, all lines cited below read
//! at the pin). ONE rule — R1 `batch-keyed-split-count-starves-long-request`
//! (category D — dispatch / decode-attention). PROVENANCE CAVEAT carried
//! in-rule: all three `InferenceForge` PRs state "Not run on this branch; no
//! GPU was used" — the witness numbers are out-of-tree measurements,
//! decision content only. R2 and R3 were adjudicated FACE at T3/T4
//! (count-neutral faces riding `first-order-affine-recurrence-associative-scan`
//! [`gpu_07`] and `precompute-chain-fused-intermediates-never-materialized`
//! [`gpu_112`] — the face texts live in the plan's T3/T4 rows
//! and land in the same commit on their owner entries).
//!
//! ALL NotBenchable-by-domain (the dial9 domain-reason class: the witness is
//! `FlashInfer` `CuTe DSL` MLA decode on B300-class NVIDIA silicon serving the
//! `AgentX` skewed-batch shape; the corpus hosts no CUDA MLA decode kernel and
//! `kernel_verify` is a STUB — the split-count floor, the workspace ladder,
//! the K-tile normalization identity and the two-regime boundary are
//! CPU-testable and ARE the fixtures).
//!
//! Fixture arms EMBEDDED in `opt_pattern` (the cascade-green posture) AND
//! the standalone preflight `fixtures/b364_fixtures.rs` executed BEFORE
//! entry (debug AND -O). NOTHING INVENTED — every quote read at the clone
//! at the pin (`.raw/i375-sglangfork`).
use crate::domains::kernel_opt::KernelRule;

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn entries() -> Vec<KernelRule> {
    vec![
        // -- D: dispatch -- the per-request parallel decomposition of a
        // batched decode-attention launch keys on the REQUEST's context
        // length, never the batch's aggregate occupancy: a split COUNT
        // derived from occupancy arithmetic collapses to one CTA per
        // request exactly where the tail is longest. --
        KernelRule {
            rule_id: "batch-keyed-split-count-starves-long-request".to_string(),
            gpu_concept: "MECHANISM (split-count keying; category D - dispatch / decode-attention). THE LAW: when a batched decode-attention kernel decomposes each request's KV scan into parallel partials, the per-request split COUNT keys on the REQUEST's own context length (its K-tile count) - never on the batch's aggregate occupancy (SM count // batch size). Occupancy keying picks ONE split count per launch from how many requests share the launch: at large batches it collapses every request to a single CTA, and the launch's wall time becomes the LONGEST request's serial scan - the heterogeneous batch is starved by its own headcount. THE SOURCE (jcaip/sglang-fork PR3 `perf/mla-decode-split-floor` @ adc91c6, Apache-2.0 - the InferenceForge fix 1; the T0-diff read at the pin): THE DEFECT, the fixer's own docstring, pr3 L90-92, verbatim - \"picks one split count per launch from occupancy only (about `num_sms // (2 * batch_size)`), so at larger batches every request runs on a single CTA and the longest request sets the whole launch's time\"; the incumbent formula, FlashInfer 0.7.3 `_get_split_kv_and_workspace_size`, pr3 L568-574 (the unit-test sizer mirror) - `split = max(1, min(32, max_active_blocks // (2 * B)))` normalized to non-empty 128-token K tiles `ceil(k_tiles / ceil(k_tiles / split))`, workspace `B * 128 * split * (kv_lora_rank + 1) * 4` (0 at split 1) - the count is a pure function of the BATCH. THE FIX: opt-in env `SGLANG_CUTEDSL_MLA_DECODE_MIN_KV_SPLITS` (default 0 off, range [0, 48], boot `ValueError` out-of-range, L140-145) names a split-count FLOOR; `floor_cutedsl_mla_decode_kv_splits` (L76-131) takes FlashInfer's natural choice FIRST and NEVER LOWERS it (`natural >= floor -> None`, L109-110), then descends the K-tile-normalized wanted count `splits = ceil(k_tiles / ceil(k_tiles / wanted))` (normalization only SHRINKS - `splits <= natural -> None`), skipping `ValueError` candidates, and the first count whose workspace fits the 150 MB buffer wins (L111-131); the result is cached per `(batch_size, num_heads, max_seq_len)` (L178) - note the key carries max_seq_len: the per-(batch, extent) shape, not per-request identity. THE GATE: plain q_len-1 decode only - skip-softmax and DCP variants keep FlashInfer's own error paths (L163-191, test L670-682); PDL preserved on the explicit call (L240). THE WORKSPACE LADDER is the capacity side: 8 splits fit to batch 74, 7 at 75, 6 at 96, batch 512 keeps 1 (test L608-626) - the floor can only spend workspace, never exceed it. THE WITNESS (out-of-tree measured, provenance): the skewed AgentX shape - one 900K-token request beside 35 at 40K-200K and 4 padded length-1 rows (the PR's own fixture, test L386-422) - the 900K request's decode split step 522 -> 126 us (4.1x) in the PR microbench, 417 vs 55 us under load; the batch aggregate's one-CTA-per-request collapse is exactly what the floor removes. NUMERICS: NOT bit-exact and the fix does not claim to be - split-KV changes the softmax reduction order, 0.7-1.3e-3 max abs, the same scale as FlashInfer's own split-2 (real-kernel bars out < 4e-3 / LSE < 1e-4, L294-297 + L496-497) - which is WHY the floor is opt-in. TWO-REGIME: uniform-length batches (the occupancy heuristic's home ground - equal k_tiles make the batch-keyed count near-optimal for every member; the refusal arm pins this) vs mixed-length agent traffic (long-tail requests beside short ones: occupancy keying serializes the tail, extent keying parallelizes it). THE PROVENANCE CAVEAT every consumer carries: the PR states \"Not run on this branch; no GPU was used\" - the blog/PR numbers come from out-of-tree versions (decision content, never a bar). MANDATORY ADJUDICATIONS (the T1 widened set, both directions each): `kv-split-decode-underfill-per-slot-validity` (gpu_42) is the CLOSEST kin - same mechanism site (decode-attention KV-axis split, unnormalized partial (m, l, acc), merge-pass normalization, no-empty-splits clamp), OPPOSITE trigger direction (grid-width underfill at M <= 8 vs THIS's split-count collapse at bs >= 40); the axis is grid-SHAPE admission vs split-COUNT keying; this rule's workspace cap inherits gpu_42's clamp shape. `split-k-two-pass-attention-decode-long-context` (gpu_18) + its Batch-142 emmy rider (occupancy deficit as TRIGGER - CTA count under SM count) - gpu_18 keys the ROUTE switch (two-pass vs one-pass) on per-request EXTENT (the exact 32768 crossover); the rider reads WHEN to fire; THIS keys the COUNT DERIVATION on the request's extent - route vs count, compose never merge. `work-splitting-requires-work-shape-homogeneity` (gpu_75) - anti-regime kin: its block-cost homogeneity guard exists so stream-K work stays even; THIS's heterogeneous-batch regime is where that guard is VIOLATED - the cross-reference runs both directions (a heterogeneous batch needs per-request splitting THAT MUCH MORE, and uniform batches make aggregate keying correct). `splitk-tier-ladder-per-tier-ceiling-min-partition-inputs` (gpu_117) - a per-TILE grid ladder (tier ceilings, min-partition inputs on one tile's work) vs THIS's per-REQUEST row-work decomposition: the ladder prices one tile's partition count, this prices one request's split count inside a batched launch. gpu_102's chunk-WIDTH rider - a numerics-coupled width axis (chunk size changes the recurrence math) vs THIS's parallelism axis (split count changes only the reduction ORDER, bounded by the partial-merge contract). Cite-level (no adjudication owed): `row-parallelism-ladder-split-vs-pack` (warp-level row split keyed on row-count-vs-capacity - a count axis orthogonal to extent keying). REGIME: batched decode-attention (or any per-request KV-scan) launches whose split/scheduling constant is derived from launch-wide occupancy arithmetic while request extents vary. ANTI-REGIME: uniform-length batches (the aggregate keying is correct there - the refusal arm); single-request launches (no batch to aggregate over); route-switch keying already on extent (gpu_18's form). GREP EVIDENCE (the T1 re-greps at landing HEAD, 3+ vocabularies): `num_sms|batch.?size.?keyed|aggregate.?occupanc|occupancy.?only|per.?request.?split` -> ZERO owners of the decode-attention split-COUNT-on-occupancy keying (hits are the headroom capacity predicate, the co-residency barrier, the warps-per-row ladder, the splitk-width need gate - none carries the heterogeneous-batch starvation regime); the four-rule adjudication set above is the complete constellation. NotBenchable-by-domain (the dial9 domain-reason class; kernel_verify is a STUB - the floor descent, the workspace ladder, the K-tile normalization identity and the two-regime boundary are CPU-testable and ARE the fixtures; the us witnesses stay source-reported provenance). P113: every fix-shaped surface is the PR's own landed decision at the pin - outbound-PR surface EMPTY by construction (the fork's own branch carries it). Source: jcaip/sglang-fork PR3 @ adc91c6 (Apache-2.0, LICENSE verified in-tree). Batch 364 / Plan 375 / Research 408. FACE (Batch 561 - ggml-org/llama.cpp @ 622b7215475570b353851d3792e893f6656daabe 'cuda : widen MoE MMQ tiles on Blackwell' #34769, MIT, quotes byte-verified at the T0 clone this lane; count-neutral - the per-unit-sizing LAW stays this rule's, the face adds the ARCH-CONDITIONAL TILE-WIDTH-MINIMUM instance): the per-expert average token count is the sizing key - `ncols_opt = (ne12*n_expert_used + ne02 - 1) / ne02` (the in-source comment: 'Each expert only sees ne12*n_expert_used/ne02 tokens on average') - and when it under-fills the tile the tile WIDENS arch-conditionally: Blackwell-only, Q4_K/Q5_K, ncols_opt <= 16 → `ncols_opt = ncols_opt <= 8 ? 16 : 32`. Where this rule keys a SPLIT COUNT on the request's own K extent, the face keys a TILE WIDTH on the expert's own average work - both refuse aggregate/occupancy keying; the arch gate (GGML_CUDA_CC_BLACKWELL) and the dtype gate (Q4_K/Q5_K) ride the same per-unit sizing axis. Batch 561.".to_string(),
            ref_shape: r"// ref_shape: the split count is derived from launch-wide occupancy —
// ONE count for every request in the batch, a pure function of the batch.
// At bs = 40 the occupancy arithmetic hands every request one CTA; the 900K
// request scans its 7,032 K-tiles serially while the 39 short requests
// finish and idle. The launch's wall time is the tail request's serial scan.
#![allow(dead_code)]

const NUM_SMS: usize = 148;

fn natural_split_kv_count(batch: usize) -> usize {
    // occupancy-only: `num_sms // (2 * batch)`, one count per LAUNCH
    (NUM_SMS / (2 * batch)).clamp(1, 32)
}

fn split_for_request(_k_tiles: usize, batch: usize) -> usize {
    // BUG: the request's own extent never enters the derivation
    natural_split_kv_count(batch)
}

pub fn decode_wall_time(k_tiles: &[usize], batch: usize, us_per_tile: f64) -> f64 {
    // the longest request sets the whole launch's time
    let split = split_for_request(k_tiles[0], batch);
    k_tiles
        .iter()
        .map(|kt| (*kt as f64 / split as f64) * us_per_tile)
        .fold(f64::MIN, f64::max)
}"
            .to_string(),
            opt_pattern: r#"// opt_pattern: the floor keys on the REQUEST's extent and only ever
// RAISES the natural choice; the workspace ladder caps what the floor can
// spend; uniform batches keep the aggregate keying (the refusal arm). The
// fixture arms are the descent identity, the never-lower law, the ladder,
// and the two-regime boundary.
#![allow(dead_code)]

const NUM_SMS: usize = 148;
const WORKSPACE_CAP_BYTES: usize = 150 * 1024 * 1024; // the PR’s own WORKSPACE_BYTES (test L326: DEFAULT_WORKSPACE_SIZE_MB)
const WORKSPACE_PER_SPLIT_PER_REQ_BYTES: usize = 128 * (512 + 1) * 4;

pub fn floor_split_for_request(
    natural: usize,
    k_tiles: usize,
    batch: usize,
    floor: usize,
) -> Option<usize> {
    // natural >= floor -> None: the natural choice is NEVER lowered
    if natural >= floor {
        return None;
    }
    let mut wanted = floor;
    loop {
        // K-tile normalization: the usable count only shrinks
        let splits = k_tiles.div_ceil(k_tiles.div_ceil(wanted));
        if splits <= natural {
            return None; // normalization collapsed below natural — floor unreachable
        }
        let fits = batch * WORKSPACE_PER_SPLIT_PER_REQ_BYTES * splits
            <= WORKSPACE_CAP_BYTES;
        if fits {
            return Some(splits);
        }
        wanted -= 1;
        if wanted == natural {
            return None;
        }
    }
}

pub fn decode_wall_time_floored(
    k_tiles: &[usize],
    batch: usize,
    us_per_tile: f64,
    floor: usize,
) -> f64 {
    let natural = (NUM_SMS / (2 * batch)).clamp(1, 32);
    k_tiles
        .iter()
        .map(|kt| {
            let effective = floor_split_for_request(natural, *kt, batch, floor)
                .unwrap_or(natural);
            (*kt as f64 / effective as f64) * us_per_tile
        })
        .fold(f64::MIN, f64::max)
}

pub fn uniform_batch_refusal(k_tiles: &[usize]) -> bool {
    // ANTI-REGIME: uniform extents — every member has the same k_tiles, so
    // the batch-keyed count is per-request optimal already; the floor is a
    // no-op and MUST NOT claim a win.
    let first = k_tiles[0];
    k_tiles.iter().all(|kt| *kt == first)
}

// -- the embedded fixture arms (the cascade-green posture) --

#[test]
fn occupancy_keying_serializes_the_tail_and_the_floor_fixes_it() {
    // buggy pole: bs 40 -> natural 1 -> the 900K request (7032 tiles) scans
    // serially and IS the launch's wall time.
    let batch = 40;
    let natural = (NUM_SMS / (2 * batch)).clamp(1, 32);
    assert_eq!(natural, 1, "bs 40 collapses to one CTA per request");
    let tail_tiles = 900_000 / 128;
    let serial = (tail_tiles as f64) * 0.1;
    let wall_buggy = {
        // the buggy form: every request gets the batch's one count
        let kts = [tail_tiles, 312, 312];
        kts.iter()
            .map(|kt| (*kt as f64 / natural as f64) * 0.1)
            .fold(f64::MIN, f64::max)
    };
    assert!((wall_buggy - serial).abs() < 1e-9, "the longest request IS the wall time");
    // fixed pole: floor 8 keys on each request's own extent
    let floored = decode_wall_time_floored(&[tail_tiles, 312, 312], batch, 0.1, 8);
    assert!(
        floored < serial / 4.0,
        "the tail parallelizes: {floored} vs serial {serial}"
    );
}

#[test]
fn the_floor_never_lowers_and_the_cap_bounds_every_raise() {
    let batch = 9;
    let natural = (NUM_SMS / (2 * batch)).clamp(1, 32); // 148/18 = 8
    assert_eq!(natural, 8);
    // floor at/below natural: a no-op (the refusal arm's core identity)
    assert_eq!(floor_split_for_request(natural, 7032, batch, 4), None);
    assert_eq!(floor_split_for_request(natural, 7032, batch, 8), None);
    // a raise that fits
    assert_eq!(floor_split_for_request(natural, 7032, batch, 12), Some(12));
    // a raise the cap caps (9 x 67 exceeds 150 MB; 66 fits)
    assert_eq!(floor_split_for_request(natural, 7032, batch, 67), Some(66));
}

#[test]
fn the_workspace_ladder_reproduces_the_source_cells() {
    let kts = 7032;
    let nat = |b: usize| (NUM_SMS / (2 * b)).clamp(1, 32);
    assert_eq!(floor_split_for_request(nat(74), kts, 74, 8), Some(8));
    assert_eq!(floor_split_for_request(nat(75), kts, 75, 8), Some(7));
    assert_eq!(floor_split_for_request(nat(96), kts, 96, 8), Some(6));
    assert_eq!(
        floor_split_for_request(nat(512), kts, 512, 8),
        None,
        "bs 512: not even split-2 fits the 150 MB workspace"
    );
}

#[test]
fn uniform_lengths_refuse_the_floor_no_win_claimed() {
    let batch = 9;
    let natural = (NUM_SMS / (2 * batch)).clamp(1, 32); // 8
    let uniform: [usize; 9] = [16; 9];
    let floored = decode_wall_time_floored(&uniform, batch, 0.1, 4);
    let natural_wall = {
        uniform
            .iter()
            .map(|kt| (*kt as f64 / natural as f64) * 0.1)
            .fold(f64::MIN, f64::max)
    };
    assert!(
        (floored - natural_wall).abs() < 1e-9,
        "natural >= floor on every member: the aggregate keying is correct"
    );
    assert!(uniform_batch_refusal(&uniform));
    let mixed = [7032_usize, 16, 16];
    assert!(!uniform_batch_refusal(&mixed));
}

#[test]
fn skipping_k_tile_normalization_returns_unusable_splits() {
    // the tamper arm: 10 tiles cannot serve 8 splits (2 mostly-empty groups —
    // the gpu_42 no-empty-splits clamp class); the normalized count is 5.
    let kts = 10_usize;
    let wanted = 8_usize;
    let normalized = kts.div_ceil(kts.div_ceil(wanted));
    assert_eq!(normalized, 5, "ceil(10 / ceil(10/8)) = 5 usable splits");
    assert!(
        wanted > kts / 2,
        "the unnormalized count leaves partial groups idle"
    );
}"#
            .to_string(),
        },
    ]
}
