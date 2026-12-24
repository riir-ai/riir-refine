//! Batch 608 kernel fixture preflight — the mlx PR #5214 fused SDPA
//! backward transcription (Plan 601 / Research 606). Source:
//! ml-explore/mlx PR #5214 MERGED at `d21fc35` (head `12e5a80`), MIT —
//! decision content, outbound-PR N/A; the clone `.raw/mlx-pr5214`
//! checkout verified at the merge this batch, every quote byte-verified
//! at the pin. ORIGINAL MODELS ONLY (the transcription law — each arm
//! below is our own Rust model of the source's LAW; the source is
//! C++/Metal, these are Rust illustrations of the decisions, never
//! translated source; assert messages are original, no source strings).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b608_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Arms (one per authored row; the tamper arms where a tamper applies):
//! - f608_r1: the band-geometry arm — the O(1) skip predicate, the
//!   skip-ratio DIRECTION (smaller tiles relative to the band raise
//!   the skip ratio), the ≈half-window ladder's shape (floor, cap,
//!   doubling; the constant asserted as source-asserted, never as a
//!   measured optimum), geometry-beats-fixed-default on windowed
//!   feeds, the dense-mask anti-regime, and the FALSIFIER DISCLOSURE:
//!   the fixture measures the GEOMETRY decision (ratio as a function
//!   of tile size), never the skip predicate alone (the predicate is
//!   the measurement oracle — the analytic-band skip atom is owned
//!   elsewhere and cited, not re-owned).
//! - f608_r2: the default-freeze face arm — a config getter whose
//!   first lookup caches the fallback DEFAULT freezes a
//!   context-dependent default; the sentinel read + resolve-outside
//!   fix answers with the CURRENT context every call.
//! - f608_r3: the window-skip output arm — a key block fully skipped
//!   by the band carries garbage without the zero-fill and zero with
//!   it; the first-writer latch keys set-vs-add on the first EXECUTED
//!   tile, never on position (the position heuristic is exact only
//!   while the first executed tile is statically the first tile).

// ── f608_r1 models ──────────────────────────────────────────────────

/// A tile plan: one tile size for both the query and the key axis
/// (the source's block selector sizes both sides with one number).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct TilePlan {
    seq_len: usize,
    /// half-width: a query at `i` attends keys `|i - k| <= window`.
    window: usize,
    tile: usize,
}

impl TilePlan {
    fn n_tiles(&self) -> usize {
        (self.seq_len + self.tile - 1) / self.tile
    }

    /// A (query tile, key tile) pair is skippable when NO query in the
    /// tile attends ANY key in the tile — the nearest distance between
    /// the two row intervals exceeds the window half-width. O(1) from
    /// the corner positions alone.
    fn pair_skippable(&self, qi: usize, ki: usize) -> bool {
        let q0 = qi * self.tile;
        let q1 = (q0 + self.tile).min(self.seq_len) - 1;
        let k0 = ki * self.tile;
        let k1 = (k0 + self.tile).min(self.seq_len) - 1;
        k0 > q1 + self.window || q0 > k1 + self.window
    }

    /// Fraction of tile pairs the skip test eliminates (the idealized
    /// work model: every surviving pair costs the same tile compute;
    /// launch overheads are NOT modeled).
    fn skip_ratio(&self) -> f64 {
        let n = self.n_tiles();
        if n == 0 {
            return 0.0;
        }
        let mut skipped = 0usize;
        for qi in 0..n {
            for ki in 0..n {
                if self.pair_skippable(qi, ki) {
                    skipped += 1;
                }
            }
        }
        let total = n * n;
        f64::from(skipped as u32) / f64::from(total as u32)
    }
}

/// The band-derived tile ladder: a floor, a doubling climb toward the
/// cap, keyed on the window half-width. The ≈half-window target is the
/// source's ASSERTED heuristic — no tile-size sweep is claimed.
fn derive_default_block(window: usize, floor: usize, cap: usize) -> usize {
    if window == 0 {
        return cap;
    }
    let mut blk = floor;
    while blk < cap && blk * 2 <= window / 2 {
        blk *= 2;
    }
    blk
}

#[test]
fn f608_r1_oracle_classifies_band_membership() {
    // the oracle soundness arm: fully-inside never skips, far-outside
    // always skips, a STRADDLING tile never skips (a partially visible
    // key must still be computed).
    let plan = TilePlan {
        seq_len: 512,
        window: 16,
        tile: 32,
    };
    assert_eq!(plan.n_tiles(), 16);
    assert!(
        !plan.pair_skippable(8, 8),
        "same-index tiles overlap the band"
    );
    assert!(
        plan.pair_skippable(0, 15),
        "opposite ends are fully outside"
    );
    // straddle: query tile 1 spans rows 32..63; window 16 reaches
    // keys 16..79 — key tile 0 (rows 0..31) intersects that reach, so
    // the pair is NOT skippable even though most of the key tile is.
    assert!(
        !plan.pair_skippable(1, 0),
        "a straddling key tile must not be skipped"
    );
}

#[test]
fn f608_r1_smaller_tiles_relative_to_band_raise_the_skip_ratio() {
    // the DIRECTION arm (the verdict's pre-registered bar): at a fixed
    // windowed feed the skip ratio falls monotonically as the tile
    // grows past the band — measured, never assumed. The 1/2-window
    // constant itself is NOT pinned: no optimality claim anywhere.
    let w = 16usize;
    let ratios: Vec<f64> = [8usize, 16, 32, 64, 128]
        .iter()
        .map(|&s| {
            TilePlan {
                seq_len: 512,
                window: w,
                tile: s,
            }
            .skip_ratio()
        })
        .collect();
    for pair in ratios.windows(2) {
        assert!(
            pair[0] > pair[1],
            "skip ratio must fall as the tile grows: {ratios:?}"
        );
    }
    assert!(
        ratios[0] > 2.0 * ratios[4],
        "the ends must separate: {ratios:?}"
    );
}

#[test]
fn f608_r1_ladder_shape_floor_cap_doubling() {
    // the ladder's SHAPE: floor for narrow windows, doubling toward the
    // cap for wide ones, the cap for the no-window default. The cells
    // pin the shape (floor/cap/doubling), not an optimum.
    assert_eq!(
        derive_default_block(0, 256, 1024),
        1024,
        "no window: the hardware default"
    );
    assert_eq!(
        derive_default_block(256, 256, 1024),
        256,
        "narrow window: the floor"
    );
    assert_eq!(derive_default_block(512, 256, 1024), 256);
    assert_eq!(derive_default_block(1024, 256, 1024), 512);
    assert_eq!(
        derive_default_block(2048, 256, 1024),
        1024,
        "wide window: the cap"
    );
    assert_eq!(derive_default_block(8192, 256, 1024), 1024, "capped");
}

#[test]
fn f608_r1_band_derived_geometry_beats_the_fixed_default_on_windowed_work() {
    // on a long windowed feed the band-derived tile visits a far
    // smaller fraction of the pair grid than the fixed hardware
    // default — the coupling the geometry decision prices.
    let long = 4096usize;
    let w = 64usize;
    let derived = derive_default_block(w, 256, 1024);
    let plan_band = TilePlan {
        seq_len: long,
        window: w,
        tile: derived,
    };
    let plan_fixed = TilePlan {
        seq_len: long,
        window: w,
        tile: 1024,
    };
    let band_ratio = plan_band.skip_ratio();
    let fixed_ratio = plan_fixed.skip_ratio();
    assert!(
        band_ratio > fixed_ratio + 0.25,
        "band-derived {band_ratio} must clearly beat fixed {fixed_ratio}"
    );
    // and the direction the ladder trades on: an even smaller tile
    // (below the band) still skips MORE pairs on this idealized model
    // — the 1/2-window constant buys the launch-overhead balance, not
    // a higher skip ratio. Asserted as DIRECTION only.
    let finer = TilePlan {
        seq_len: long,
        window: w,
        tile: w / 4,
    };
    assert!(finer.skip_ratio() > plan_fixed.skip_ratio());
}

#[test]
fn f608_r1_dense_mask_is_the_anti_regime() {
    // without band structure the skip test has nothing to eliminate:
    // every tile pair survives at every size, so geometry-from-band is
    // a no-op there (the coupling needs the mask's shape).
    let dense = 512usize;
    for s in [8usize, 32, 128] {
        let plan = TilePlan {
            seq_len: dense,
            window: dense,
            tile: s,
        };
        assert!(
            (plan.skip_ratio() - 0.0).abs() < 1e-12,
            "dense feed must not skip at tile {s}"
        );
    }
}

// ── f608_r2 models (the entries_127 face) ───────────────────────────

/// A config getter whose first lookup per key is cached — whatever the
/// first call produced is promoted, INCLUDING the fallback default it
/// answered with. A default that varies by call context is frozen at
/// the first context.
struct FreezingConfig {
    stored: std::cell::RefCell<std::collections::HashMap<&'static str, i64>>,
}

impl FreezingConfig {
    fn new() -> Self {
        Self {
            stored: std::cell::RefCell::new(std::collections::HashMap::new()),
        }
    }

    /// the hazard: the fallback default rides into the cache on the
    /// first miss.
    fn get(&self, key: &'static str, default: i64) -> i64 {
        let mut map = self.stored.borrow_mut();
        *map.entry(key).or_insert(default)
    }

    /// the fix shape: read a FIXED sentinel, resolve the
    /// context-dependent default OUTSIDE the getter.
    fn get_resolved(&self, key: &'static str, resolve: impl Fn() -> i64) -> i64 {
        let raw = *self.stored.borrow_mut().entry(key).or_insert(0);
        if raw <= 0 { resolve() } else { raw }
    }

    fn set(&self, key: &'static str, value: i64) {
        self.stored.borrow_mut().insert(key, value);
    }
}

#[test]
fn f608_r2_variable_default_freezes_at_first_read() {
    // the hazard arm: the block-size default depends on the feed's
    // window; a getter that caches the fallback pins the FIRST feed's
    // value forever.
    let cfg = FreezingConfig::new();
    let first = cfg.get("blk", 256); // feed A: window-derived 256
    assert_eq!(first, 256);
    let second = cfg.get("blk", 1024); // feed B: window-derived 1024
    assert_eq!(
        second, 256,
        "the second context must not see its own default"
    );
}

#[test]
fn f608_r2_sentinel_read_resolves_the_default_outside() {
    // the fix arm: the sentinel (0 = unset) is the only thing the
    // cache can hold from a miss; the context-dependent default is
    // resolved fresh on every call.
    let cfg = FreezingConfig::new();
    let a = cfg.get_resolved("blk", || 256);
    let b = cfg.get_resolved("blk", || 1024);
    assert_eq!((a, b), (256, 1024), "each context resolves its own default");
    // an explicit operator override passes through both shapes.
    cfg.set("blk", 128);
    assert_eq!(cfg.get_resolved("blk", || 9999), 128);
    assert_eq!(cfg.get("blk", 7777), 128);
}

// ── f608_r3 models (the gpu_127 face) ───────────────────────────────

/// A backward pass over a banded attention: dK/dV accumulate per key
/// block over the query tiles that see it. A window can exclude EVERY
/// query tile from an edge key block — that block's output row is
/// written by nobody.
/// `init` models the caller's buffer contents when the pass does not
/// zero the skipped rows first.
fn key_block_outputs(with_fill: bool, init: i64, skipped: &[usize]) -> Vec<i64> {
    let mut out = vec![init; 8];
    if with_fill {
        for &b in skipped {
            out[b] = 0;
        }
    }
    // the pass writes only the blocks some query tile reaches:
    out[1] = 11;
    out[4] = 44;
    out
}

/// dQ accumulates per query tile across the key tiles executed for
/// it. Once skipping exists, the first EXECUTED tile of a query tile
/// is dynamic — the set-vs-add reducer key must be a latch over what
/// actually ran, never the tile's position.
/// Returns (latch result, position-keyed result) given the fresh
/// buffer garbage the reduce writes into.
fn reduce_dq(executed: &[usize], contributions: &[i64], garbage: i64) -> (i64, i64) {
    // latch: the first executed tile SETS (overwrites the garbage),
    // the rest ADD.
    let mut latch = garbage;
    for (i, &t) in executed.iter().enumerate() {
        let _ = t;
        if i == 0 {
            latch = contributions[0];
        } else {
            latch += contributions[i];
        }
    }
    // position-keyed: SET only when the executed tile is tile 0.
    let mut position = garbage;
    for (i, &t) in executed.iter().enumerate() {
        if t == 0 {
            position = contributions[i];
        } else {
            position += contributions[i];
        }
    }
    (latch, position)
}

#[test]
fn f608_r3_skipped_key_block_is_garbage_without_the_zero_fill() {
    // edge key blocks 0 and 7 are fully outside the band: without the
    // fill their rows keep the caller's bytes; with it they start at
    // zero — the rows nobody writes are zeros, never stale memory.
    let skips = [0usize, 7];
    let with = key_block_outputs(true, -999, &skips);
    let without = key_block_outputs(false, -999, &skips);
    assert_eq!(with[0], 0, "filled skipped row must be zero");
    assert_eq!(with[7], 0);
    assert_eq!(
        without[0], -999,
        "unfilled skipped row keeps the caller's bytes"
    );
    // the written rows are identical in both postures.
    assert_eq!(with[1], 11);
    assert_eq!(without[4], 44);
}

#[test]
fn f608_r3_first_executed_tile_is_dynamic_once_skipping_exists() {
    // the window executed key tiles 2..5 for this query tile (0 and 1
    // skipped): the latch SETS at tile 2 — the first tile that RAN —
    // and the sum is the contributions over what executed.
    let (latch, position) = reduce_dq(&[2, 3, 4], &[20, 20, 20], -1);
    assert_eq!(latch, 60, "latch: set at the first executed, add the rest");
    assert_eq!(
        position,
        -1 + 60,
        "position-keyed never saw tile 0: the adds land on garbage"
    );
    // without a window the first executed tile IS tile 0 and both
    // spellings agree — the heuristic was exact exactly while the
    // first write was static.
    let (latch0, position0) = reduce_dq(&[0, 1, 2], &[5, 6, 7], -1);
    assert_eq!(latch0, 18);
    assert_eq!(
        position0, 18,
        "no skipping: the position heuristic is exact"
    );
}
