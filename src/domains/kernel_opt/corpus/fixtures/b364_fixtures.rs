//! Batch 364 kernel fixture preflight — the `InferenceForge` tranche (Plan 375,
//! Research 408; jcaip/sglang-fork PR3 `perf/mla-decode-split-floor` @
//! adc91c6, Apache-2.0; T0-diff read at the pin 2026-12-02).
//!
//! ORIGINAL plain-Rust reproduction — zero sglang/FlashInfer source pasted
//! (the corpus convention). The one rule is MODELED in CPU integer
//! arithmetic: what the fixtures pin are the RELATIONSHIPS the rule prices
//! (the never-lower floor descent, the K-tile normalization identity, the
//! workspace ladder cells, the two-regime boundary), never the hardware's
//! numbers (NotBenchable-by-domain; the µs witnesses stay out-of-tree
//! provenance — the PR states "Not run on this branch; no GPU was used").
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b364_fixtures.rs`
//! at debug AND -O.
//!
//! Arms (R1 batch-keyed-split-count-starves-long-request):
//! - buggy: occupancy-only keying hands every request of a bs-40 launch one
//!   CTA; the 900K request's serial scan IS the launch's wall time.
//! - fixed: the per-request floor from its own K-tile extent parallelizes
//!   the tail without touching the short requests' choice.
//! - never-lower: a floor at/below the natural count is a no-op; the
//!   workspace cap bounds every raise.
//! - ladder: the source's own cells — 8 fits to bs 74, 7 @ 75, 6 @ 96,
//!   bs 512 keeps 1 (test L608-626, cap modeled at 150 MiB which reproduces
//!   all four cells; VERIFY the exact cap constant against the diff at
//!   landing).
//! - refusal: uniform lengths + a natural count already >= the floor — the
//!   aggregate keying is correct and the floor MUST NOT claim a win.
//! - tamper A: a floor that LOWERS the natural choice is slower than doing
//!   nothing.
//! - tamper B: skipping the K-tile normalization returns unusable splits
//!   (empty partial groups — the `gpu_42` clamp class).

// -- the shared model ----------------------------------------------------

const NUM_SMS: usize = 148;
const K_TILE_TOKENS: usize = 128;
// cap modeled at 150 MiB — reproduces the source ladder cells exactly
const WORKSPACE_CAP_BYTES: usize = 150 * 1024 * 1024;
// `128 * (kv_lora_rank + 1) * 4` per (request, split), kv_lora_rank = 512
const WORKSPACE_PER_SPLIT_PER_REQ: usize = 128 * (512 + 1) * 4;

fn natural_split(batch: usize) -> usize {
    // FlashInfer: max(1, min(32, max_active_blocks // (2 * B)))
    (NUM_SMS / (2 * batch)).clamp(1, 32)
}

fn normalize(k_tiles: usize, wanted: usize) -> usize {
    // non-empty 128-token K tiles: ceil(k_tiles / ceil(k_tiles / wanted))
    k_tiles.div_ceil(k_tiles.div_ceil(wanted))
}

fn floor_split(natural: usize, k_tiles: usize, batch: usize, floor: usize) -> Option<usize> {
    if natural >= floor {
        return None; // never lowers
    }
    let mut wanted = floor;
    loop {
        let splits = normalize(k_tiles, wanted);
        if splits <= natural {
            return None; // normalization only shrinks; below natural = unreachable
        }
        if batch * WORKSPACE_PER_SPLIT_PER_REQ * splits <= WORKSPACE_CAP_BYTES {
            return Some(splits);
        }
        wanted -= 1;
        if wanted == natural {
            return None;
        }
    }
}

fn effective_split(natural: usize, k_tiles: usize, batch: usize, floor: usize) -> usize {
    floor_split(natural, k_tiles, batch, floor).unwrap_or(natural)
}

fn wall_time(k_tiles: &[usize], splits: impl Fn(usize) -> usize, us_per_tile: f64) -> f64 {
    k_tiles
        .iter()
        .map(|kt| (*kt as f64 / splits(*kt) as f64) * us_per_tile)
        .fold(f64::MIN, f64::max)
}

// the AgentX skewed shape: one 900K request, 39 at ~40K
fn skewed_batch() -> Vec<usize> {
    let mut v = vec![900_000 / K_TILE_TOKENS]; // 7032
    v.extend(std::iter::repeat(40_000 / K_TILE_TOKENS).take(39)); // 312
    v
}

// -- arms ----------------------------------------------------------------

#[test]
fn buggy_occupancy_keying_serializes_the_tail() {
    let batch = 40;
    let kts = skewed_batch();
    let natural = natural_split(batch);
    assert_eq!(natural, 1, "bs 40 collapses to one CTA per request");
    let wall = wall_time(&kts, |_| natural, 0.1);
    let tail_serial = (900_000 / K_TILE_TOKENS) as f64 * 0.1; // 7031 tiles
    assert!(
        (wall - tail_serial).abs() < 1e-9,
        "the longest request's serial scan IS the wall time"
    );
}

#[test]
fn fixed_floor_keys_on_the_request_extent() {
    let batch = 40;
    let kts = skewed_batch();
    let natural = natural_split(batch);
    let wall = wall_time(&kts, |kt| effective_split(natural, kt, batch, 8), 0.1);
    // tail: floor 8 over 7032 tiles fits the workspace -> 8 splits
    assert_eq!(floor_split(natural, 7032, batch, 8), Some(8));
    // short requests normalize to 8 as well (313 -> 8)
    assert_eq!(floor_split(natural, 312, batch, 8), Some(8));
    assert!(
        wall < 7032.0 * 0.1 / 4.0,
        "the tail parallelizes (>= 4x headroom over the serial form)"
    );
}

#[test]
fn never_lowers_and_the_cap_bounds_every_raise() {
    let batch = 9;
    let natural = natural_split(batch); // 148/18 = 8
    assert_eq!(natural, 8);
    assert_eq!(
        floor_split(natural, 7032, batch, 4),
        None,
        "floor < natural: no-op"
    );
    assert_eq!(
        floor_split(natural, 7032, batch, 8),
        None,
        "floor == natural: no-op"
    );
    // floor 12: the raise works — bs 9 x 12 splits = 28.4M fits the cap
    assert_eq!(floor_split(natural, 7032, batch, 12), Some(12));
    // floor 67: the cap caps the raise (9 x 67 = 158.3M > cap; 66 fits)
    assert_eq!(floor_split(natural, 7032, batch, 67), Some(66));
    assert_eq!(
        effective_split(natural, 7032, batch, 67),
        66,
        "capped above natural, below the requested floor"
    );
}

#[test]
fn workspace_ladder_reproduces_the_source_cells() {
    let kts = 7032;
    // 8 fits to bs 74
    assert_eq!(floor_split(natural_split(74), kts, 74, 8), Some(8));
    // 7 @ 75 (8 no longer fits)
    assert_eq!(floor_split(natural_split(75), kts, 75, 8), Some(7));
    // 6 @ 96
    assert_eq!(floor_split(natural_split(96), kts, 96, 8), Some(6));
    // bs 512 keeps 1 (even split-2 workspace exceeds the cap)
    assert_eq!(floor_split(natural_split(512), kts, 512, 8), None);
}

#[test]
fn refusal_uniform_lengths_aggregate_keying_correct() {
    let batch = 9;
    let natural = natural_split(batch); // 8
    let uniform = vec![16_usize; batch];
    let buggy = wall_time(&uniform, |_| natural, 0.1);
    let floored = wall_time(&uniform, |kt| effective_split(natural, kt, batch, 4), 0.1);
    assert!(
        (buggy - floored).abs() < 1e-9,
        "natural >= floor on every member: the floor must not claim a win"
    );
}

#[test]
fn tamper_a_lowering_the_natural_choice_is_slower() {
    let batch = 9;
    let natural = natural_split(batch); // 8
    let kts = 16;
    let honest = effective_split(natural, kts, batch, 4); // refused -> 8
    let tampered = 4_usize; // a floor that lowers instead of refusing
    assert!(
        (kts as f64 / tampered as f64) > (kts as f64 / honest as f64),
        "split 4 scans slower than the natural 8"
    );
}

#[test]
fn tamper_b_skipping_normalization_returns_unusable_splits() {
    let kts = 10;
    let unnormalized = 8_usize; // 8 splits over 10 tiles: 2 mostly-empty groups
    let normalized = normalize(kts, 8);
    assert_eq!(normalized, 5, "ceil(10 / ceil(10/8)) = 5 usable splits");
    assert!(
        unnormalized > kts / 2,
        "the unnormalized count leaves partial groups idle (the gpu_42 clamp class)"
    );
}
