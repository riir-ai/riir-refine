//! Batch 502 — the foil bitmap-morphology `rust_perf` half (Plan 480 /
//! Research 508). SIX rules + TWO count-neutral faces on their OWNERS
//! (`entries_101` `hasher-choice-by-key-provenance-not-habit` — the F1
//! face; `entries_06` `bounded-batch-buffer-pool` — the F2 face; both
//! appended in their own files). R1
//! `bitwise-chebyshev-dilation-word-carry` (arithmetic) — the GOAT
//! lead, benchable; R2 `placement-scan-collision-jump` (complexity) —
//! benchable-shaped; R3 `solver-budget-cut-jitters-downstream-decisions`
//! (measurement-honesty) — the measured-negative anchor, suggestion-only;
//! R4 `scale-normalize-before-absolute-geometry-constants`
//! (measurement-honesty) — suggestion-only; R5
//! `bit-equal-weld-before-topology` (layout) — suggestion-only, MAIN kin
//! `entries_126`; R6 `contiguous-leaf-precomputed-edge-bvh-record`
//! (layout) — suggestion-only, kin `kernel_opt` `entries_gpu_157`.
//! Source: github.com/codepawl/foil @
//! `0ab1d816331d7870a829746404ef6e0852ccd86e` (MIT, LICENSE verified
//! in-tree; T0 clone `.raw/foil` HEAD == pin EXACT 2026-12-12; T0b
//! full-body reads: parameterize.rs, segment.rs, mesh.rs, lib.rs,
//! pack.rs, bvh.rs, visibility.rs, `fast_hash.rs`, foil-cli/main.rs,
//! foil-wasm/src/lib.rs, `tests/core_tests.rs` — every quote below
//! byte-verified at the pin; ORIGINAL MODELS ONLY — the transcription
//! law: original reproductions of the DECISION, zero source pasted).
//! The raster/UI-render family extends: `entries_137` (blit) /
//! `entries_142` (tiny-skia) / `entries_143` (rxi-lite) / `entries_153`
//! (egui) SAMPLE from atlases; THIS batch owns the atlas-side sub-axis —
//! occupancy-bitmap morphology (R1) and placement packing (R2/R6) — and
//! joins the mesh-preprocessing row `entries_126` (R5's MAIN kin).
//! Fixture: `fixtures/b502_perf_fixtures.rs` (standalone debug AND -O).

#![allow(dead_code)]

use crate::domains::rust_perf::PerfRule;

// ── Batch 502: the foil six ─────────────────────────────────────────
//
// Fixture arms: f502_r1a the R1 exhaustive-equivalence gate (the
// Batch-59 numeric-port law: the word-carry dilation vs the per-bit
// 8-neighbourhood reference, bit-identical over rem_bits in {0, 1, 7,
// 33, 63} last-word masks, heights 1..=17, radius 1..=8, adversarial
// masks — word-edge carry/borrow chains, sparse single-bit, dense,
// checkerboard, full rows, LCG random at three densities); f502_r1b
// the R1 work + alloc axis (per-bit touches population x 8 cells per
// step, the word pass touches 2 x words x rows; both arms alloc-free
// in the hot loop with a counting global allocator; the coarse time
// tripwire disclosed as the fixture's — the Pareto record is the
// bench validator's); f502_r2a the R2 placement identity (slide-by-
// one control vs the collision-jump scan place identically on dense
// and sparse synthetic boards; the jump arm's cells-tested count is
// strictly below the control on dense boards, never above anywhere;
// the planted wrong-jump falsifier — jumping past the mask run's
// end — MISplaces, proving the run-length arithmetic load-bearing);
// f502_r2b the R2 atom soundness (the coarse 16x16 early reject
// never refuses a fitting position, exhaustively; the
// densest-row-first non_zero_words order never changes the verdict,
// over planted orderings); f502_r3a the R3 typed arms (a modelled
// fixed-point solver at a generous budget keeps downstream near-tie
// decisions stable across +/-1-ulp perturbations; the cut budget's
// residual STILL passes its own gate while the boolean decision
// flips — the falsified cut); f502_r3b the R3 row-order contrast
// (the fold that landed kept row order and is bit-identical to the
// separated form; a re-associated summation differs on the crafted
// cancellation input — the Issue-940 law embodied); f502_r4a the R4
// scale-invariance gate (a modelled visibility pass with absolute
// 1e-4 / 4.0 constants: raw geometry at scales 1.0 / 1e-3 / 1e3
// produces different hit decisions, the normalized posture produces
// identical decisions at every scale; caller positions ride the
// output unchanged; the weld key reads RAW bits — distinct f64
// positions stay distinct even when their f32 casts agree);
// f502_r5a the R5 typed arms (per-normal repeats weld to one index;
// the +0.0 key folds -0.0 into +0.0 while raw to_bits differ; the
// collapse guard keeps a degenerate face's private vertices; the
// opt-out preserves repeats; the f32-cast collision pair stays
// distinct through the f64 key); f502_r6a the R6 mini-BVH (record
// posture vs gather posture: identical hit verdicts over a
// deterministic ray batch, the gather posture pays +6 subs +3 loads
// per triangle test, the leaf record is 36 contiguous bytes — no
// wall-clock bar, NotBenchable-by-domain).

/// B502.
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn b502_rules() -> Vec<PerfRule> {
    vec![
        // ── R1 — the GOAT lead: the word-carry Chebyshev dilation. ────
        PerfRule {
            rule_id: "bitwise-chebyshev-dilation-word-carry".to_string(),
            name: "an occupancy-bitmap Chebyshev dilation (grow every set cell by one cell of margin, radius = iterations) run per BIT — every set cell re-ORs its 8-neighbourhood through scattered read-modify-write cell accesses per radius step → the word-carry separable passes: the horizontal pass ORs whole WORDS (`cur | cur<<1 | cur>>1 | carry | borrow`) with the cross-word carry (`cur>>63`) and borrow (`(next&1)<<63`) plumbing and the last word masked to the row's real width, the vertical pass ORs the three adjacent ROWS through one reused scratch, radius = iterations — bit-identical by OR algebra (OR is associative and commutative and a square neighbourhood is the Minkowski sum of a horizontal and a vertical segment, so the separable passes compose to exactly the per-bit 8-neighbourhood, never a band)".to_string(),
            category: "arithmetic".to_string(),
            buggy_code: r#"// THE NAIVE POSTURE: exact Chebyshev dilation one CELL at a
// time — every radius step walks every set bit and re-ORs its
// 8-neighbourhood through scattered read-modify-write accesses.
// Correct (it IS the definition), but the work scales with the
// POPULATION times 8 and every touch is a cell-granular load/OR/
// store on packed words.
pub struct Bitmap {
    /// words per row (64 cells per word)
    pub word_stride: usize,
    pub height_rows: usize,
    pub words: Vec<u64>,
    /// cells actually represented in the last word of each row
    pub rem_bits: usize,
}

impl Bitmap {
    #[inline]
    fn get(&self, x: usize, y: usize) -> bool {
        (self.words[y * self.word_stride + (x >> 6)] >> (x & 63)) & 1 == 1
    }

    #[inline]
    fn set(&mut self, x: usize, y: usize) {
        self.words[y * self.word_stride + (x >> 6)] |= 1u64 << (x & 63);
    }

    /// One radius step of the per-bit 8-neighbourhood dilation.
    pub fn dilate_one_step_per_bit(&self, snapshot: &[u64], out: &mut Self) {
        out.words.copy_from_slice(snapshot);
        for y in 0..self.height_rows {
            for x in 0..self.row_cells() {
                if (snapshot[y * self.word_stride + (x >> 6)] >> (x & 63)) & 1 == 1 {
                    for dy in -1i64..=1 {
                        for dx in -1i64..=1 {
                            let nx = x as i64 + dx;
                            let ny = y as i64 + dy;
                            if nx >= 0 && ny >= 0 {
                                let (nx, ny) = (nx as usize, ny as usize);
                                if nx < self.row_cells() && ny < self.height_rows {
                                    out.set(nx, ny);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    pub fn row_cells(&self) -> usize {
        self.word_stride * 64 - (64 - self.rem_bits) % 64
    }
}
"#.to_string(),
            fixed_code: r#"// THE WORD-CARRY POSTURE: the same exact dilation as two
// separable passes. Horizontal: whole-word ORs — cur<<1|cur>>1 are
// the in-word neighbours, carry brings the previous word's bit 63
// across the boundary, borrow brings the next word's bit 0 across,
// and the last word is masked to the row's real width so no phantom
// cell is ever set. Vertical: OR the three adjacent rows through
// ONE reused scratch (the caller owns it; it is resized once and
// reused for every step). Radius = iterations. Bit-identical to the
// per-bit reference: OR is associative and commutative and the
// separable passes compose to the square neighbourhood exactly.
pub struct Bitmap {
    pub word_stride: usize,
    pub height_rows: usize,
    pub words: Vec<u64>,
    pub rem_bits: usize,
}

/// mask for the last word of a row: rem_bits == 0 means the row is
/// whole words (mask = all ones)
#[inline]
fn last_word_mask(rem_bits: usize) -> u64 {
    if rem_bits == 0 { u64::MAX } else { (1u64 << rem_bits) - 1 }
}

/// One horizontal step over every row in place.
pub fn dilate_horizontal(words: &mut [u64], word_stride: usize, height_rows: usize, rem_bits: usize) {
    let mask = last_word_mask(rem_bits);
    for row in 0..height_rows {
        let off = row * word_stride;
        let mut carry = 0u64;
        for col in 0..word_stride {
            let cur = words[off + col];
            let borrow = if col + 1 < word_stride {
                (words[off + col + 1] & 1) << 63
            } else {
                0
            };
            let mut dilated = cur | (cur << 1) | (cur >> 1) | carry | borrow;
            carry = cur >> 63;
            if col + 1 == word_stride {
                dilated &= mask;
            }
            words[off + col] = dilated;
        }
    }
}

/// One vertical step: OR the three adjacent rows via the reused scratch.
pub fn dilate_vertical(words: &mut [u64], scratch: &mut Vec<u64>, word_stride: usize, height_rows: usize) {
    let total = height_rows * word_stride;
    scratch.resize(total, 0);
    scratch[..total].copy_from_slice(&words[..total]);
    for row in 0..height_rows {
        let off = row * word_stride;
        for col in 0..word_stride {
            let mut combined = scratch[off + col];
            if row > 0 {
                combined |= scratch[off - word_stride + col];
            }
            if row + 1 < height_rows {
                combined |= scratch[off + word_stride + col];
            }
            words[off + col] = combined;
        }
    }
}

/// Radius r: r horizontal steps then r vertical steps (the axes
/// commute, so the interleave is free — the source picks this order).
pub fn dilate_radius(bitmap: &mut Bitmap, scratch: &mut Vec<u64>, radius: usize) {
    for _ in 0..radius {
        dilate_horizontal(&mut bitmap.words, bitmap.word_stride, bitmap.height_rows, bitmap.rem_bits);
    }
    for _ in 0..radius {
        dilate_vertical(&mut bitmap.words, scratch, bitmap.word_stride, bitmap.height_rows);
    }
}
"#.to_string(),
            context_notes: Some("GRADE: BENCHABLE — the batch's GOAT lead; the pre-registered gate is the Batch-59 exhaustive-equivalence fixture (f502_r1a, the per-bit 8-neighbourhood as the independent reference — bit-identical, never a band) + the rust_perf_bench validator Pareto with OUR bars (the source-reported numbers below are the AUTHOR'S own decision rows, never quoted as ours). SOURCE: codepawl/foil @ `0ab1d816331d7870a829746404ef6e0852ccd86e` (MIT — LICENSE verified in-tree; T0 clone HEAD == pin EXACT 2026-12-12), crates/foil-core/src/pack.rs:791-841, the step comment verbatim: 'Exact 64-bit bitwise Chebyshev dilation of radius `half_margin`: horizontal then vertical passes.' The horizontal pass body (pack.rs:810-815, verbatim shape): 'let dilated = current_word | (current_word << 1) | (current_word >> 1) | prev_carry | next_borrow;' with 'prev_carry = current_word >> 63;' and the borrow read 'next_borrow = if word_col + 1 < word_stride { (words[row_off + word_col + 1] & 1) << 63 } else { 0 };'; the last-word mask (pack.rs:792-797): 'let rem_bits = width_cells & 63; let last_word_mask = if rem_bits == 0 { u64::MAX } else { (1u64 << rem_bits) - 1 };' applied only on the final word (pack.rs:816-819). The vertical pass ORs the three adjacent rows through the reused scratch (pack.rs:825-841); the scratch is a caller-owned &mut Vec resized once (pack.rs:709 the parameter, pack.rs:825 the one resize) — the reuse law is entries_06 bounded-batch-buffer-pool's, the F2 face records it there. THE MECHANISM IS EXACT, NOT APPROXIMATE: a Chebyshev ball of radius r is the Minkowski sum of r horizontal segments and r vertical segments, and OR-dilation composes over Minkowski sums, so r horizontal + r vertical passes = the per-bit 8-neighbourhood iterated r times, bit-identical on every input — the fixture sweeps the boundary arms precisely because the composition is exact only when the carry/borrow plumbing and the last-word mask are right (a dropped carry leaks a 1-cell gap at every word edge; a missing mask sets phantom cells past the row end). NO REDUCTION HAZARD (the Issue-940 determinism law, checked at authoring): there is no floating-point or order-dependent reduction anywhere in the pass — OR is associative and commutative and both passes are deterministic single-writer sweeps, so bit-identity holds by algebra, not by a pinned fold order; the source's own per-row popcount census (pack.rs:848-868) stays in its original loop order. SOURCE-REPORTED EVIDENCE (decisions.tsv, the author's own kept rows — v0.3c 'Exact 64-bit bitwise u64 dilation + outer/inner early-exit in find_fit', kept: total run 1017.1 ms -> 645.8 ms with 0.00% overlap and 0 flips held on all 12 meshes, 'rocker_arm 1.34s vs 3.00s, fandisk_noisy_soup 0.57s vs 1.57s'; the pack stage's later v0.5c row shows the packer family's cumulative 'pack=491.2ms' -> 'pack=311.9ms' — the dilation is the v0.3c step's share). KINSHIP (compose-cites, never merge): the raster/UI-render family — entries_137 (blit fixed-point ramp) / entries_142 (tiny-skia tile cull) / entries_143 (rxi-lite dirty rect) / entries_153 (egui prerasterized disc) all CONSUME atlases; THIS rule and R2 own the atlas-side sub-axis the family extends with — occupancy-bitmap morphology + placement packing; kernel_opt entries_gpu_167 'dilation-base-table-tap-odometer' is CONV dilation (a tap-index precompute for a weighted kernel — a different operator entirely; the vocabulary collision is the trap, cite both directions); entries_01 precompute-table + entries_142's tier poles are the const-table genus — this rule's win is whole-word ALU shape, not a table. REGIME: occupancy/coverage bitmaps at word granularity grown by a square neighbourhood — atlas/texture packers, collision and coverage grids, cellular-automata and morphology passes, spread/flood preprocessing; margin radii in the 1..8 class (each radius step is O(words), so radius multiplies a LINEAR pass, never a quadratic one). ANTI-REGIMES: non-separable structuring elements (an arbitrary kernel cannot decompose into horizontal+vertical OR passes — per-bit is the honest form); tiny masks where the setup (scratch resize, mask derivation) dominates; consumers that need per-cell indices of newly-grown cells (the word pass gives the bitmap, not the frontier order). UPSTREAM: present at the pin (their landed decision — decisions.tsv v0.3c kept; outbound-PR N/A, the fix is theirs). Fixture b502_perf_fixtures f502_r1a (the exhaustive-equivalence gate: rem_bits in {0, 1, 7, 33, 63} last-word masks x heights 1..=17 x radius 1..=8 x the adversarial mask set — word-edge carry/borrow chains, sparse single-bit at word edges, dense, checkerboard, full rows, LCG random at three densities — bit-identical every arm) + f502_r1b (the work + alloc axis: per-bit touches population x 8 cells per step vs the word pass's 2 x words x rows; both arms alloc-free in the hot loop under a counting global allocator; the coarse time tripwire is the fixture's disclosure — the Pareto record belongs to the bench validator). Plan 480 / Research 508. Batch 502.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: Some(r1_dilation_word_carry_bench_spec()),
        },
        // ── R2 — the placement-scan collision jump. ─────────────────────
        PerfRule {
            rule_id: "placement-scan-collision-jump".to_string(),
            name: "an atlas-placement scan that slides ONE cell past every collision — the probe loop advances a single candidate column and re-runs the whole mask test even when the colliding board word guarantees a long run of further collisions → the collision-jump scan: one colliding board cell prices its own skip distance — the run of set MASK cells ending at the hit bit (`(!(word << (63 - bit))).leading_zeros()`) must all still cover the hit cell as the candidate advances, so the scan jumps that many cells in one step — with the in-rule atoms: a coarse 16x16-block occupancy early reject for masks at least 16x16, the non-zero mask words enumerated once sorted densest-row-first so the common reject is the first row tested, and a scanline (row-span) rasterizer replacing the bounding-box rasterizer when the mask is built. Placement choice is unchanged — the jump skips only positions already certain to fail".to_string(),
            category: "complexity".to_string(),
            buggy_code: r#"// THE SLIDE-BY-ONE POSTURE: on a collision advance one cell and
// re-test everything. Correct placement (first fit), but a dense
// board makes the probe crawl: a single occupied word under a wide
// mask costs dozens of full mask tests that were all certain to
// fail from the one hit.
pub struct Board {
    /// rows * words_per_row occupancy words
    pub rows: Vec<u64>,
    pub words_per_row: usize,
}

pub struct Mask {
    pub width_cells: usize,
    pub height_cells: usize,
    pub words: Vec<u64>,
    pub word_stride: usize,
}

impl Board {
    /// 0 = the mask fits at (gx, gy); 1 = blocked (this shape
    /// carries no distance — the caller slides one cell).
    pub fn blocked(&self, mask: &Mask, gx: usize, gy: usize) -> usize {
        let word_shift = gx >> 6;
        let bit_shift = gx & 63;
        for row in 0..mask.height_cells {
            for col in 0..mask.word_stride {
                let word = mask.words[row * mask.word_stride + col];
                if word == 0 {
                    continue;
                }
                let board_row = (gy + row) * self.words_per_row;
                if bit_shift == 0 {
                    if self.rows[board_row + word_shift + col] & word != 0 {
                        return 1;
                    }
                } else {
                    if self.rows[board_row + word_shift + col] & (word << bit_shift) != 0 {
                        return 1;
                    }
                    let upper = word >> (64 - bit_shift);
                    if upper != 0
                        && word_shift + col + 1 < self.words_per_row
                        && self.rows[board_row + word_shift + col + 1] & upper != 0
                    {
                        return 1;
                    }
                }
            }
        }
        0
    }
}

/// THE DEFECT: `gx += 1` — whatever the collision guaranteed.
pub fn find_placement_slide_one(
    board: &Board,
    mask: &Mask,
    max_x: usize,
    max_y: usize,
) -> Option<(usize, usize)> {
    for gy in 0..=max_y {
        let mut gx = 0usize;
        while gx <= max_x {
            if board.blocked(mask, gx, gy) == 0 {
                return Some((gx, gy));
            }
            gx += 1;
        }
    }
    None
}
"#.to_string(),
            fixed_code: r#"// THE COLLISION-JUMP POSTURE: the same scan, but a hit prices its
// own skip. The run of set MASK cells ending at the hit bit keeps
// covering the hit board cell while gx advances under them, so the
// scan jumps that run's length in one step. The first fit found is
// IDENTICAL — the jump only skips positions already certain to fail.
pub struct Board {
    pub rows: Vec<u64>,
    pub words_per_row: usize,
    /// coarse 16x16-block occupancy: bit bx of row by set iff every
    /// cell of block (bx, by) is occupied (the early-reject atom)
    pub coarse_full: Vec<u64>,
}

pub struct Mask {
    pub width_cells: usize,
    pub height_cells: usize,
    pub words: Vec<u64>,
    pub word_stride: usize,
    /// non-zero (row, col, word) entries, densest row first, so the
    /// common reject is the first row tested
    pub non_zero_words: Vec<(usize, usize, u64)>,
    /// coarse 16x16-block occupancy: bit bx of row by is set iff
    /// every cell of block (bx, by) is occupied
    pub coarse_full: Vec<u64>,
}

/// Length of the run of set bits in `word` that ends at `bit` and
/// extends toward bit 0.
#[inline]
fn set_run_below(word: u64, bit: usize) -> usize {
    (!(word << (63 - bit))).leading_zeros() as usize
}

impl Board {
    /// 0 = fits; otherwise how many cells to the right are certain
    /// to collide as well.
    pub fn blocked_advance(&self, mask: &Mask, gx: usize, gy: usize) -> usize {
        if mask.width_cells >= 16 && mask.height_cells >= 16 {
            let block_x = (gx + 8) >> 4;
            let block_y = (gy + 8) >> 4;
            if block_x < 64 && block_y < 64 && (self.block_row(mask, block_y) >> block_x) & 1 == 1 {
                return 1;
            }
        }
        let word_shift = gx >> 6;
        let bit_shift = gx & 63;
        if bit_shift == 0 {
            for &(row, col, word) in &mask.non_zero_words {
                let hit = self.rows[(gy + row) * self.words_per_row + word_shift + col] & word;
                if hit != 0 {
                    return set_run_below(word, 63 - hit.leading_zeros() as usize);
                }
            }
        } else {
            let inv = 64 - bit_shift;
            for &(row, col, word) in &mask.non_zero_words {
                let board_col = word_shift + col;
                let lower_hit = self.rows[(gy + row) * self.words_per_row + board_col] & (word << bit_shift);
                if lower_hit != 0 {
                    let mask_bit = 63 - lower_hit.leading_zeros() as usize - bit_shift;
                    return set_run_below(word, mask_bit);
                }
                let upper = word >> inv;
                if upper != 0 && board_col + 1 < self.words_per_row {
                    let upper_hit = self.rows[(gy + row) * self.words_per_row + board_col + 1] & upper;
                    if upper_hit != 0 {
                        let mask_bit = 63 - upper_hit.leading_zeros() as usize + inv;
                        return set_run_below(word, mask_bit);
                    }
                }
            }
        }
        0
    }

    fn block_row(&self, _mask: &Mask, block_y: usize) -> u64 {
        self.coarse_full[block_y.min(self.coarse_full.len() - 1)]
    }
}

pub fn find_placement_jump(
    board: &Board,
    mask: &Mask,
    max_x: usize,
    max_y: usize,
) -> Option<(usize, usize)> {
    for gy in 0..=max_y {
        let mut gx = 0usize;
        while gx <= max_x {
            let blocked = board.blocked_advance(mask, gx, gy);
            if blocked == 0 {
                return Some((gx, gy));
            }
            gx += blocked;
        }
    }
    None
}
"#.to_string(),
            context_notes: Some("GRADE: BENCHABLE-shaped — the pre-registered axis is CELLS TESTED (deterministic, load-invariant: the jump arm must place identically to the slide-by-one control and test strictly fewer cells on dense boards, never more anywhere) + the bench validator's time axis; the falsifier is the naive control itself. SOURCE: codepawl/foil @ `0ab1d816331d7870a829746404ef6e0852ccd86e` (MIT — LICENSE verified in-tree; T0 clone HEAD == pin EXACT 2026-12-12), crates/foil-core/src/pack.rs:118-175. The jump's contract, verbatim (pack.rs:118-122): 'Returns 0 when the mask fits at `(gx, gy)`. Otherwise returns how many cells to the right are certain to collide as well, so the caller can jump past them.' + 'The jump comes from one colliding board cell: while the mask keeps a set cell over it, the placement stays blocked, so the run of set mask cells left of the hit can be skipped.' The run-length arithmetic, verbatim (pack.rs:171-175): 'Length of the run of set bits in `word` that ends at `bit` and extends toward bit 0.' + 'fn set_run_below(word: u64, bit: usize) -> usize { (!(word << (63 - bit))).leading_zeros() as usize }'. THE SOUNDNESS CONDITION IS THE DECISION CONTENT: the jump distance is the run length in the MASK word (the cells of the mask that still hang over the hit), never the BOARD word's run — a wrong-jump arm (jumping past the board run, or past the whole mask width) MISplaces on boards the fixture plants for exactly that; the hit bit is found by leading_zeros on the AND, the mask bit is re-derived through the shift split (the bit_shift==0 fast path and the split lower/upper path pack.rs:139-166). THE IN-RULE ATOMS (folded, never separate rules): (a) the coarse 16x16-block early reject (pack.rs:125-134) fires only for masks at least 16x16 and never refuses a fitting position — the fixture proves it exhaustively on a small board; (b) the mask's non-zero words enumerated once, sorted densest-row-first (pack.rs:17 field doc verbatim: 'Non-zero `(row, word_col, word)` entries sorted with densest rows first for fast early-reject.') — order changes only the hit speed, never the verdict (the fixture pins order-independence over planted orderings); (c) the scanline row-span rasterizer the masks are BUILT with (pack.rs:761-763 verbatim: 'Each barycentric weight is linear along a row, so the cells that pass the coverage test form one span. Solve for its ends instead of testing every cell of the bounding box.'); (d) the probe-cell single-bit word skip in the caller loop (pack.rs:557-572: a probe cell hit advances by `(!shifted).trailing_zeros()` — the occupied run behind the probe). SOURCE-REPORTED EVIDENCE (decisions.tsv, the author's own kept rows — v0.7 kept: '152.6 G instructions single-thread native and 31.8 s WASM CPU on 12 meshes, after 89.9 G (-41%) and 18.4 s (-42%)' with '12-mesh output byte-identical on native and WASM'; v0.5c kept: 'pack=491.2ms' -> 'pack=311.9ms', 'ogre pack 1245->544ms'). KINSHIP (compose-cites, never merge): the raster/UI-render family — entries_137/142/143/153 sample or cull ATLAS CONTENT; THIS rule packs INTO the atlas, the family's placement sub-axis (the verdict's family-extends framing); entries_143's dirty-rect and entries_142's bounds cull are the spatial-REJECT genus on the render side (compose); entries_03 bitset-pop-lowest owns popcount-order iteration of a set, not placement scanning; no corpus owner of rect-placement scanning (the verdict's skyline|guilloti|placement greps zero). REGIME: occupancy-bitmap placement — atlas packers, sprite/texture packers, shelf and skyline packers' bitmap variants, broad-phase grids placing probes. ANTI-REGIMES: sparse boards where collisions are rare (the jump arithmetic rides every hit for nothing — the two-regime boundary the fixture pins: dense boards pay, sparse ties); non-bitmap placement (rectangle lists with interval trees own their own skip structure); masks thinner than a word with rare hits (the run-length plumbing costs more than the slide). UPSTREAM: present at the pin (their landed decision — decisions.tsv v0.7 + v0.5c kept; outbound-PR N/A). Fixture b502_perf_fixtures f502_r2a (placement identity: slide-by-one control vs jump scan place identically over dense + sparse synthetic boards; cells-tested counts — jump strictly below the control on dense, never above; the planted wrong-jump falsifier MISplaces) + f502_r2b (the coarse-reject soundness exhaustive + the non_zero_words order-independence). Plan 480 / Research 508. Batch 502.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: Some(r2_placement_jump_bench_spec()),
        },
        // ── R3 — the measured-negative anchor: the budget cut. ──────────
        PerfRule {
            rule_id: "solver-budget-cut-jitters-downstream-decisions".to_string(),
            name: "an iterative-solver budget cut (lower the iteration cap or loosen the tolerance) validated only by the solver's OWN residual — the residual passes at the new budget while the consumers downstream branch on NEAR-TIE comparisons over the solver's output (a boolean overlap flag, a `mean_a <= mean_b` polygon assignment, a threshold compare), so last-digit solver noise flips whole discrete decisions and the output-quality metrics swing harder than the budget saved → the incumbent budget stands unless a downstream decision-stability census (re-run the pipeline across budget perturbations, count decision flips, not residual passes) proves the discrete stream steady — a MEASURED NEGATIVE: the source tried the cut twice and reverted it twice".to_string(),
            category: "measurement-honesty".to_string(),
            buggy_code: r#"// THE BUDGET-CUT POSTURE: the cap and tolerance look like pure
// tunables — the solver's own gate (residual <= tol) still passes,
// the stage time drops, so ship it. What the gate does NOT see: the
// consumers downstream branch on near-ties over the solver's output,
// and a cheaper solve moves those last digits.
pub struct SolveBudget {
    pub max_iters: usize,
    pub tol: f64,
}

/// Converged-ish: the residual gate passes at every budget below.
fn solve(fields: &mut [f64], adj: &[Vec<(usize, f64)>], budget: &SolveBudget) -> f64 {
    let mut residual_sq;
    let mut iter = 0usize;
    loop {
        residual_sq = step(fields, adj);
        iter += 1;
        if residual_sq <= budget.tol * budget.tol || iter >= budget.max_iters {
            break;
        }
    }
    residual_sq
}

/// one solver sweep (the modelled seam)
fn step(_fields: &mut [f64], _adj: &[Vec<(usize, f64)>]) -> f64 {
    0.0
}

/// THE DOWNSTREAM CONSUMER the budget never sees: a yes/no branch on
/// the solver's output sitting at a near-tie.
fn needs_split(mean_a: f64, mean_b: f64) -> bool {
    mean_a <= mean_b
}
"#.to_string(),
            fixed_code: r#"// THE INCUMBENT-BUDGET POSTURE: the generous budget is not waste —
// it is the noise floor the downstream discrete stream was tuned
// against. Any budget change passes the SAME census before it ships:
// re-run the pipeline across the perturbation class (budget steps,
// last-ulp input jitter), count DISCRETE decision flips downstream,
// and refuse the cut while the flip count moves.
#[derive(Clone, Copy)]
pub struct SolveBudget {
    pub max_iters: usize,
    pub tol: f64,
}

pub struct StabilityCensus {
    pub budgets: Vec<SolveBudget>,
    pub decisions_flipped: usize,
    pub residual_passed_every_budget: bool,
}

/// The census the cut must pass: perturb, re-solve, count flips.
pub fn census_budget_cut(
    base: &[f64],
    adj: &[Vec<(usize, f64)>],
    candidates: &[SolveBudget],
    incumbent: &SolveBudget,
) -> StabilityCensus {
    let mut flipped = 0usize;
    let mut all_passed = true;
    let baseline = run_pipeline(base, adj, incumbent);
    for budget in candidates {
        for eps in [0.0, 1.0e-9, -1.0e-9] {
            let perturbed: Vec<f64> = base.iter().map(|v| v + eps).collect();
            let candidate_out = run_pipeline(&perturbed, adj, budget);
            if !candidate_out.residual_passed {
                all_passed = false;
            }
            // THE METRIC IS THE DECISION STREAM, not the residual.
            if candidate_out.discrete_decisions != baseline.discrete_decisions {
                flipped += 1;
            }
        }
    }
    StabilityCensus {
        budgets: candidates.to_vec(),
        decisions_flipped: flipped,
        residual_passed_every_budget: all_passed,
    }
}

pub struct PipelineOut {
    pub residual_passed: bool,
    pub discrete_decisions: Vec<bool>,
}

fn run_pipeline(_base: &[f64], _adj: &[Vec<(usize, f64)>], _budget: &SolveBudget) -> PipelineOut {
    // modelled seam: solve + the near-tie consumers
    PipelineOut { residual_passed: true, discrete_decisions: Vec::new() }
}

fn step(_fields: &mut [f64], _adj: &[Vec<(usize, f64)>]) -> f64 {
    0.0
}
"#.to_string(),
            context_notes: Some("THE MEASURED NEGATIVE ANCHOR — suggestion-only, NotBenchable-by-domain (the deciding axis is downstream decision stability across budget perturbations on real workloads; no microbench hosts it; the author REVERTED this optimization twice — the corpus's honest reverted-row class). SOURCE: codepawl/foil @ `0ab1d816331d7870a829746404ef6e0852ccd86e` (MIT — LICENSE verified in-tree; T0 clone HEAD == pin EXACT 2026-12-12), the author's own decisions.tsv, verbatim — v0.7b REVERTED ('Lower the SLIM PCG cap (50, 30) or tolerance (1e-3)', why column: 'PCG hits its 100-iteration cap on most solves and is about 60% of the remaining cost'; result column: 'cap 30 cuts instructions 31% but results jump with solver noise: rocker_arm pack 72.7% becomes 59.1% (cap 50), 64.1% (cap 30) and 27.4% (tol 1e-3), mean pack 60.2% to 62.3%; split and pack decisions are sensitive to last-digit changes') and v0.8b REVERTED ('Pick the split seeds of a chart from the faces whose outlines overlap'; why column: 'A chart splits on a yes or no overlap flag, so a 1e-7 jitter changes rocker_arm from 6 to 20 charts'; result column: 'p95 stretch 2.67 to 2.10 but the chart count tripled (rocker_arm median 27, max 97) reverted'). The INCUMBENT budget stands in-source at the pin: crates/foil-core/src/parameterize.rs:549-558 — the block-Jacobi PCG called with the literal cap '100' and tolerance '1e-6' (solve_block_jacobi_pcg_csr(&diag_blocks, &row_offsets, &col_indices, &off_blocks, &rhs, uvs, 100, 1e-6, &mut scratch)) and the scalar Tutte init at '400, 1e-9' (parameterize.rs:913-914). THE DOWNSTREAM NEAR-TIE SITES (all in-source at the pin): the boolean defect flag (parameterize.rs:1115-1116): 'let has_flipped = ... any(|(face, frame)| frame.area_3d > 1e-12 && signed_uv_area(&uvs, *face) <= 1e-10);' + 'let has_defects = has_flipped || boundary_self_intersects(&uvs, &disk.boundary_loop);' — a yes/no overlap flag over solver-produced UVs; the split decision riding it (parameterize.rs:62-67: needs_split = depth < max_depth && faces >= 4 && (has_defects || (faces >= 24 && (p95 > config.sd_limit || mean > 3.2)))); the polygon assignment tie (parameterize.rs:185): 'let target_vec = if mean_da <= mean_db { &mut part_a } else { &mut part_b };'. THE LAW: a solver budget is not a free tunable when any consumer branches on near-ties — the residual gate certifies the SOLVE, never the DISCRETE STREAM the solve feeds; the cut must pass a decision-stability census (perturb, count flips) or stand down. THE POSITIVE CONTRAST LANDED IN THE SAME SOURCE (the Issue-940 fold-order note embodied, the fold that DID ship): v0.7's 'PCG dot products folded into existing passes' kept bit-identity by construction — the fused mat-vec's own comment (parameterize.rs:696-697, verbatim): 'Every sum keeps the row order of the separate loops it replaced, so results stay bit-identical.' — a transformation that preserves the output's bits exactly is safe for near-tie consumers (the decision stream cannot move); a transformation that moves the last digits (the budget cut) moves every near-tie branch with it. The two halves compose into one law: CHANGE THE NOISE FLOOR AND YOU CHANGE THE DECISIONS — either keep the bits (order-preserving folds) or census the decisions (budget cuts). KINSHIP: entries_05's bench-ratio jitter note ('the ratio jitters with box state, the verdict does not') is the MEASUREMENT-noise sibling — this rule is the DECISION-noise consumer side; entries_79 wall-clock / entries_84 counter-authority own instrument honesty — this owns DOWNSTREAM-CONSUMER honesty; entries_130 size-normalized-latency-watermarks (normalize before thresholds) is the threshold-side sibling (compose); the sequential_ab_timing law (the workspace's A/B doctrine) prices the MEASUREMENT posture — this prices the CONSUMER posture, cite both directions. REGIME: iterative solvers (PCG, Jacobi, Gauss-Seidel, optimization loops) feeding discrete decisions — chart splits, seed picks, classification flips, retry verdicts, bin assignments. ANTI-REGIMES: consumers that are continuous or tolerance-banded by design (a downstream smoother absorbs last-digit noise — measure, do not assume either way); solvers whose output IS the product (no discrete consumer — the cut is then purely a wall/quality trade to price normally); cuts that keep bit-identity by construction (the v0.7 fold class — always safe for this hazard, still needs the usual correctness gates). UPSTREAM: n/a — the source REVERTED it; the rule is the author's own negative finding, decision content, never a PR lead. Fixture b502_perf_fixtures f502_r3a (the typed arms: a modelled fixed-point solver at a generous budget keeps downstream near-tie decisions stable across +/-1-ulp perturbations; the cut budget's residual STILL passes its own gate while the boolean flips — the falsified cut) + f502_r3b (the row-order contrast: the row-order-preserving fused mat-vec is bit-identical to the separated form; a re-associated summation differs on the crafted cancellation input). Plan 480 / Research 508. Batch 502.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R4 — scale-normalize before absolute constants. ─────────────
        PerfRule {
            rule_id: "scale-normalize-before-absolute-geometry-constants".to_string(),
            name: "a geometry pipeline carrying ABSOLUTE constants (ray offsets, ray lengths, degenerate-area cutoffs) run on raw caller-scale coordinates — the same shape at one scale gets different seams, hit patterns and chart counts than the same shape at another, because 1e-4 is a different fraction of a millimetre mesh than of a metre mesh → normalize the input to a canonical scale FIRST (bounding-box centre + unit bounding radius, with the overflow-safe divide-by-half-extent-first order), run every absolute-constant pass on the normalized copy, and carry the CALLER's coordinates through to the output unchanged (UV/analysis work is scale-free — never emit the normalized geometry); weld bit-equal positions BEFORE the normalize, on the raw bits (identity decisions read raw coordinates, never scaled ones)".to_string(),
            category: "measurement-honesty".to_string(),
            buggy_code: r#"// THE RAW-SCALE POSTURE: absolute constants against raw
// coordinates. The constants are tuned for unit-scale meshes — at
// caller scale 0.001 the ray offset overshoots the surface, at
// scale 1000 every degenerate cutoff fires — and the SAME SHAPE
// unwraps differently at every scale.
pub const RAY_OFFSET: f64 = 1.0e-4;
pub const RAY_LENGTH: f64 = 4.0;
pub const DEGENERATE_AREA: f64 = 1.0e-12;

pub struct Mesh {
    pub positions: Vec<[f64; 3]>,
    pub faces: Vec<[usize; 3]>,
}

/// The visibility probe: one ray per edge, absolute offset/length.
pub fn edge_visible(mesh: &Mesh, edge_mid: [f64; 3], edge_normal: [f64; 3], dir: [f64; 3]) -> bool {
    let origin = [
        edge_mid[0] + edge_normal[0] * RAY_OFFSET,
        edge_mid[1] + edge_normal[1] * RAY_OFFSET,
        edge_mid[2] + edge_normal[2] * RAY_OFFSET,
    ];
    // occlusion query over [RAY_OFFSET, RAY_LENGTH] — the absolute
    // window is the defect: at scale 1e-3 the whole mesh sits inside
    // one offset step; at scale 1e3 the ray dies before the far side.
    cast_ray(&origin, &dir, RAY_OFFSET as f32, RAY_LENGTH as f32, mesh)
}

fn cast_ray(
    _origin: &[f64; 3],
    _dir: &[f64; 3],
    _t_min: f32,
    _t_max: f32,
    _mesh: &Mesh,
) -> bool {
    false
}
"#.to_string(),
            fixed_code: r#"// THE NORMALIZED POSTURE: canonical scale first, caller geometry
// preserved. The absolute constants stay absolute — they are now
// fractions of a UNIT-radius shape, identical for every caller
// scale. UV/analysis output carries the caller's positions back
// unchanged.
pub const RAY_OFFSET: f64 = 1.0e-4;
pub const RAY_LENGTH: f64 = 4.0;
pub const DEGENERATE_AREA: f64 = 1.0e-12;

pub struct Mesh {
    pub positions: Vec<[f64; 3]>,
    pub faces: Vec<[usize; 3]>,
}

/// Returns the working copy at unit bounding radius around the box
/// centre. Dividing by the half extent FIRST keeps the distance
/// below sqrt(3), so the radius computation cannot overflow.
pub fn normalize_to_unit_size(mesh: &Mesh) -> Mesh {
    let mut lowest = [f64::INFINITY; 3];
    let mut highest = [f64::NEG_INFINITY; 3];
    for face in &mesh.faces {
        for &vi in face {
            for axis in 0..3 {
                lowest[axis] = lowest[axis].min(mesh.positions[vi][axis]);
                highest[axis] = highest[axis].max(mesh.positions[vi][axis]);
            }
        }
    }
    let centre = [
        0.5 * (lowest[0] + highest[0]),
        0.5 * (lowest[1] + highest[1]),
        0.5 * (lowest[2] + highest[2]),
    ];
    let half_extent = (0..3)
        .map(|axis| 0.5 * (highest[axis] - lowest[axis]))
        .fold(0.0_f64, f64::max);
    if !(half_extent > 0.0 && half_extent.is_finite()) {
        return Mesh { positions: mesh.positions.clone(), faces: mesh.faces.clone() };
    }
    let mut out = mesh.clone();
    for position in &mut out.positions {
        for axis in 0..3 {
            position[axis] = (position[axis] - centre[axis]) / half_extent;
        }
    }
    // (a production posture scales once more by the farthest
    // vertex's radius so the unit bound is exact; the constant
    // stays absolute either way)
    out
}

/// The caller's geometry rides the output unchanged — UV work is
/// scale-free, so the normalized copy is INTERNAL ONLY.
pub fn carry_caller_positions(out: &mut Mesh, caller: &Mesh) {
    out.positions.clone_from(&caller.positions);
    out.faces.clone_from(&caller.faces);
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY, NotBenchable-by-domain (the deciding axis is DECISION EQUALITY across caller scales — chart counts, hit patterns, seam placement — a workload-level determinism claim, not a wall-clock win; the source's own numbers are quality metrics). SOURCE: codepawl/foil @ `0ab1d816331d7870a829746404ef6e0852ccd86e` (MIT — LICENSE verified in-tree; T0 clone HEAD == pin EXACT 2026-12-12), crates/foil-core/src/lib.rs:143-198. The law, verbatim (lib.rs:146-148, the normalize doc): 'The pipeline has absolute tolerances (ray offsets, degenerate-area cutoffs), so without this the same shape in millimetres and in metres gets different seams. UVs do not depend on the size of the mesh, so the caller's positions go back into the output unchanged.' The overflow-safe order, verbatim (lib.rs:173): 'Dividing by the half extent first keeps the distance below sqrt(3), so it cannot overflow.' THE ABSOLUTE CONSTANTS the normalization serves (in-source at the pin): crates/foil-core/src/visibility.rs:34 — 'let origin = add3(edge.midpoint, scale3(normal, 1e-4));' and visibility.rs:44 — 'if !bvh.intersects_any(origin_f32, dir_f32, 1e-4_f32, 4.0_f32)' (the f32 cast at the BVH boundary is its own precision cliff — the normalization is what keeps every caller scale in the constants' designed band). THE IN-SOURCE TEST WITNESS (crates/foil-core/tests/core_tests.rs:429-453, the pin's own regression test 'size_and_place_of_the_mesh_do_not_change_the_charts', verbatim comment): 'Rounding in the scale step can move a seam by a few edges on a mesh this regular, so the count may differ by a chart or two. Before normalization the 0.001 case went from 14 charts to 25.' — with the asserted band (allowed_drift = max(count/4, 2)) and the output-preservation assert ('the output must carry the caller's positions, not the normalized ones'). THE WELD-ORDER ATOM (lib.rs:268, verbatim): 'Weld on the input coordinates: scaling can round two distinct places to one.' — identity decisions read RAW bits; the weld runs BEFORE the normalize in the pipeline (lib.rs:269-273), and the f32 cast at the BVH boundary (bvh.rs:244 to_f32_point) is the merge class the raw-bits weld guards: f64-distinct positions whose f32 casts agree must stay distinct through the weld key. SOURCE-REPORTED EVIDENCE (decisions.tsv v0.8, kept, verbatim): 'Scale each mesh to radius 1 around its box centre before the unwrap' / why: 'Ray offset 1e-4 and ray length 4.0 are absolute, so the same shape at another size got other charts' / result: 'torus at scale 0.001 went from 25 charts to 14, same as scale 1; over 12 meshes and 9 variants the worst pack rose from 36.3% to 57.5% and the worst p95 stretch fell from 3.05 to 2.24'. KINSHIP (compose-cites, never merge): entries_130 'size-normalized-latency-watermarks' is the threshold-side twin (normalize the QUANTITY before absolute watermark thresholds; THIS normalizes the GEOMETRY before absolute space constants — the same law on a different axis); entries_79/entries_84 own instrument honesty (the measurement instrument's floor) — THIS owns input-side determinism (the pipeline's floor); the raster/UI-render family entries_137/142/143/153 all ASSUME bounded input coordinates (their raster pipelines are already in pixel space) — this rule is the input-side law that PUTS a pipeline into that posture; entries_126 morton presort owns geometry ORDER (locality), never scale — distinct axis. REGIME: geometry pipelines with any absolute constant — visibility/occlusion queries, epsilon-offset ray casts, degenerate cutoffs, snapping tolerances, physics broad-phase cells — over caller-scaled input (CAD imports, art pipelines, multi-unit sources). ANTI-REGIMES: pipelines whose constants are already relative (k-sigma, fraction-of-bounds); consumers that need raw scale (physics solvers calibrated in caller units — normalize a COPY, never the working state); meshes with no extent (the guard returns the input unchanged — the fixture plants it). UPSTREAM: present at the pin (their landed decision — decisions.tsv v0.8 kept; outbound-PR N/A). Fixture b502_perf_fixtures f502_r4a (the scale-invariance gate: a modelled visibility pass with absolute 1e-4/4.0 constants — raw geometry at scales 1.0/1e-3/1e3 yields different hit decisions, the normalized posture yields identical decisions at every scale, the degenerate-extent guard holds, caller positions ride the output unchanged, and the weld key reads raw bits against the f32-cast collision pair). Plan 480 / Research 508. Batch 502.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R5 — bit-equal weld before topology. ────────────────────────
        PerfRule {
            rule_id: "bit-equal-weld-before-topology".to_string(),
            name: "a mesh pipeline whose topology passes (edge pairing, boundary detection, seam scoring, chart growth) run on vertex INDICES over geometry the exporter wrote with one vertex PER ATTRIBUTE WEDGE — the same position repeated per normal or UV island reads as separate vertices, so every repeat reads as an open border and the mesh fragments into one chart per polygon → weld BIT-EQUAL positions into one vertex index BEFORE any topology-keyed pass: hash the raw position BITS as the key (with `+ 0.0` folding -0.0 into +0.0 so the two zero spellings compare as one place), keep a would-collapse face's private vertices, and carry an explicit opt-out for intentional splits; weld on the RAW coordinates before any scaling pass (identity decisions read raw bits)".to_string(),
            category: "layout".to_string(),
            buggy_code: r#"// THE UNWELDED POSTURE: topology straight over exporter indices.
// The exporter wrote one vertex per wedge — position duplicated for
// every normal/UV — so the edge table sees open borders everywhere
// and every topology pass (pairing, seam scoring, chart growth)
// fragments on repeats that are the same place.
pub struct MeshInput {
    pub positions: Vec<[f64; 3]>,
    pub faces: Vec<[usize; 3]>,
}

/// Edge pairing on RAW indices: two half-edges pair only when their
/// vertex INDICES match — a wedge repeat breaks every pair.
pub fn pair_faces(mesh: &MeshInput) -> usize {
    let mut pairs = 0usize;
    for (face_a, tri_a) in mesh.faces.iter().enumerate() {
        for corner_a in 0..3 {
            let va = tri_a[corner_a];
            let vb = tri_a[(corner_a + 1) % 3];
            for (face_b, tri_b) in mesh.faces.iter().enumerate() {
                if face_b <= face_a {
                    continue;
                }
                for corner_b in 0..3 {
                    let wb = tri_b[corner_b];
                    let wa = tri_b[(corner_b + 1) % 3];
                    // THE DEFECT: index equality — wedge repeats of
                    // one place never match here.
                    if va == wa && vb == wb {
                        pairs += 1;
                    }
                }
            }
        }
    }
    pairs
}
"#.to_string(),
            fixed_code: r#"// THE WELDED POSTURE: bit-equal positions share one index before
// any topology pass runs. The key is the RAW position bits, with
// +0.0 folding -0.0 into +0.0; a face that would collapse keeps
// its own private vertices; the caller can opt out to keep
// intentional splits.
use std::collections::HashMap;

pub struct MeshInput {
    pub positions: Vec<[f64; 3]>,
    pub faces: Vec<[usize; 3]>,
}

pub fn weld_coincident_positions(input: &MeshInput) -> MeshInput {
    let mut index_by_position: HashMap<[u64; 3], usize> =
        HashMap::with_capacity(input.positions.len());
    let mut welded_positions: Vec<[f64; 3]> = Vec::with_capacity(input.positions.len());
    let mut welded_index = Vec::with_capacity(input.positions.len());
    for position in &input.positions {
        // Adding 0.0 turns -0.0 into 0.0, so the two compare as
        // one place; the key is the RAW bits otherwise.
        let key = [
            (position[0] + 0.0).to_bits(),
            (position[1] + 0.0).to_bits(),
            (position[2] + 0.0).to_bits(),
        ];
        let next_index = welded_positions.len();
        let index = *index_by_position.entry(key).or_insert(next_index);
        if index == next_index {
            welded_positions.push(*position);
        }
        welded_index.push(index);
    }
    if welded_positions.len() == input.positions.len() {
        return MeshInput {
            positions: input.positions.clone(),
            faces: input.faces.clone(),
        };
    }

    let mut welded_faces = Vec::with_capacity(input.faces.len());
    for face in &input.faces {
        let welded_face = [welded_index[face[0]], welded_index[face[1]], welded_index[face[2]]];
        let collapses = welded_face[0] == welded_face[1]
            || welded_face[1] == welded_face[2]
            || welded_face[0] == welded_face[2];
        if collapses {
            // A face that would collapse keeps its OWN vertices.
            let first_private = welded_positions.len();
            for &vi in face {
                welded_positions.push(input.positions[vi]);
            }
            welded_faces.push([first_private, first_private + 1, first_private + 2]);
        } else {
            welded_faces.push(welded_face);
        }
    }
    MeshInput { positions: welded_positions, faces: welded_faces }
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY, NotBenchable-by-domain (the deciding axis is chart-count/fragmentation quality on real exports — a workload claim; the wall cost of the weld is one hash pass and never the point). SOURCE: codepawl/foil @ `0ab1d816331d7870a829746404ef6e0852ccd86e` (MIT — LICENSE verified in-tree; T0 clone HEAD == pin EXACT 2026-12-12), crates/foil-core/src/lib.rs:200-256. The law, verbatim (lib.rs:202-204, the weld doc): 'Exported meshes often repeat a vertex once per normal or per old UV island. Without welding every repeat reads as an open border, so a model can fall apart into one chart per polygon. A face that would collapse (two corners at one place) keeps its own vertices.' The zero fold, verbatim (lib.rs:211): 'Adding 0.0 turns -0.0 into 0.0, so the two compare as one place.' The key shape (lib.rs:212-216): '[(position[0] + 0.0).to_bits(), (position[1] + 0.0).to_bits(), (position[2] + 0.0).to_bits()]'. THE ORDERING LAW, verbatim (lib.rs:268): 'Weld on the input coordinates: scaling can round two distinct places to one.' — the weld runs BEFORE the normalize in the pipeline (lib.rs:269-273: normalize_to_unit_size(&weld_coincident_positions(input))); identity decisions read raw bits (see R4's f32-cast merge class). THE OPT-OUT is config, verbatim (lib.rs:44-47): 'Treat vertices at exactly the same place as one vertex. Turn it off to keep every repeated vertex as a border.' (default ON, lib.rs:50-52 default_weld_positions -> true). THE IN-SOURCE TEST WITNESSES (crates/foil-core/tests/core_tests.rs at the pin): 'repeated_vertices_at_one_place_are_welded_into_one_chart' (:493-508 — a quad sheet with private vertices welds to exactly 1 chart, unwelded is exactly 36) and 'welding_keeps_a_face_whose_corners_share_one_place' (:510-521 — the collapse guard keeps a degenerate face's private vertices and the output stays finite). SOURCE-REPORTED EVIDENCE (decisions.tsv v0.8a, kept, verbatim): 'Join vertices with bit-equal positions before the unwrap, with weld_positions to turn it off' / why: 'Exporters repeat a vertex for each normal or UV, and each repeat became a seam' / result: 'robot_expressive 1993 charts to 433, sample_model 537 to 494, fishing_boat 88 to 45; pack fell on spot (65.4% to 48.9%) and fishing_boat (62.2% to 44.2%) because larger charts pack worse kept' — THE HONEST TRADE carried in-rule: fewer charts is not always a better PACK (bigger charts leave looser atlas fits); the metric to read is the task's (fragmentation vs atlas efficiency). KINSHIP (the verdict's lines, compose-cites, never merge): MAIN = entries_126 'spatial-morton-presort-before-vertex-optimization' (the geometry pre-pass BEFORE a downstream mesh pass — the locality-ORDERING axis; THIS is the identity-CANONICALIZATION axis; different fix, same slot in the pipeline, cite both directions); GENUS = entries_20 'prompt-cache-canonical-interval-keys' (canonical-key genus, cache-hit surface) + entries_31 canonical-set-guarded-rebuild + entries_01 dedupe-hashset-vs-vec + entries_66 skewed-payload-intern (the canonical/intern family, none owns weld-before-topology); THE CONTRAST (found at the T0b full-body read, recorded because it is the trap): entries_126 'simplify-locks-seam-border-vertices' uses the word 'weld' for the OPPOSITE hazard — an unlocked collapse ACROSS a UV/normal seam welds two attribute WEDGES of one position into one and cracks the seam. The two laws compose, not collide: entries_126's seam model KEEPS wedge vertices distinct at one position for render-facing topologies; THIS rule welds BIT-EQUAL positions only in position-only pipelines whose output re-creates per-corner attributes from the caller's mesh (the source's UV output is per-face-corner indices over the CALLER's positions — the weld never reaches the exported attributes). REGIME: position-only geometry pipelines over exporter output — UV unwrapping, collision proxies, decimation inputs, adjacency builds. ANTI-REGIMES: attribute-carrying topologies consumed AS-IS (wedge repeats are DATA there — entries_126's lattice governs; welding cracks the seams); intentional splits the caller wants (the opt-out is part of the contract, not an apology); geometry with tolerance-scale coincidence wanted as one vertex (bit-equal is EXACT — a tolerance weld is a different, fuzzier contract). UPSTREAM: present at the pin (their landed decision — decisions.tsv v0.8a kept; outbound-PR N/A). Fixture b502_perf_fixtures f502_r5a (the typed arms: per-normal repeats weld to one index and the pair table heals; the +0.0 key folds -0.0 while raw to_bits differ; the collapse guard keeps a degenerate face's private vertices; the opt-out preserves repeats; the f32-cast collision pair stays distinct through the f64 key). Plan 480 / Research 508. Batch 502.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R6 — the contiguous leaf record. ────────────────────────────
        PerfRule {
            rule_id: "contiguous-leaf-precomputed-edge-bvh-record".to_string(),
            name: "a BVH whose leaf tests gather the triangle per ray — three position loads through an index indirection plus two edge subtractions computed inside every ray-triangle test — re-derived for every ray that reaches the leaf → the contiguous precomputed leaf record: one fixed-layout struct per triangle (`vertex_a`, `edge_ab`, `edge_ac` — the two edges subtracted ONCE at build) stored leaf-ordered so a leaf's triangles are one contiguous slab each test reads straight through, with front-to-back AABB child push ordering (the nearer child pushed last so it pops first). The win axis is per-test work + leaf locality — decision content, NOT a wall-clock claim (the source's own visibility-stage time was flat)".to_string(),
            category: "layout".to_string(),
            buggy_code: r#"// THE GATHER POSTURE: leaves hold vertex INDICES; every
// ray-triangle test re-loads the three positions through the
// indirection and re-subtracts the two edges the last test already
// computed.
#[derive(Clone, Copy)]
pub struct BvhNode {
    pub bounds_min: [f32; 3],
    pub bounds_max: [f32; 3],
    pub left: u32,
    pub right: u32,
    pub start: u32,
    pub count: u32,
}

pub struct TriangleBvh {
    pub nodes: Vec<BvhNode>,
    /// vertex indices, leaf-ordered
    pub order: Vec<[u32; 3]>,
    pub positions: Vec<[f32; 3]>,
}

pub fn ray_hits_triangle_gather(
    origin: [f32; 3],
    direction: [f32; 3],
    tri_idx: [u32; 3],
    positions: &[[f32; 3]],
    t_min: f32,
    t_max: f32,
) -> bool {
    // THE DEFECT: 3 scattered loads + 2 subtractions PER TEST —
    // every ray reaching this leaf pays them again.
    let a = positions[tri_idx[0] as usize];
    let b = positions[tri_idx[1] as usize];
    let c = positions[tri_idx[2] as usize];
    let edge_ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let edge_ac = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let _ = (origin, direction, edge_ab, edge_ac, t_min, t_max);
    false
}
"#.to_string(),
            fixed_code: r#"// THE RECORD POSTURE: one contiguous fixed-layout struct per
// triangle, built once — the edges are subtracted at BUILD time and
// the leaf slab is one linear read per test.
#[derive(Clone, Copy)]
pub struct BvhNode {
    pub bounds_min: [f32; 3],
    pub bounds_max: [f32; 3],
    pub left: u32,
    pub right: u32,
    pub start: u32,
    pub count: u32,
}

/// THE RECORD: 9 contiguous f32 = 36 bytes, one linear read per test.
#[derive(Debug, Clone, Copy)]
pub struct BvhTriangle {
    pub vertex_a: [f32; 3],
    pub edge_ab: [f32; 3],
    pub edge_ac: [f32; 3],
}

pub struct TriangleBvh {
    pub nodes: Vec<BvhNode>,
    /// leaf-ordered records: a leaf's triangles are one slab
    pub triangles: Vec<BvhTriangle>,
}

pub fn ray_hits_triangle_record(
    origin: [f32; 3],
    direction: [f32; 3],
    triangle: BvhTriangle,
    t_min: f32,
    t_max: f32,
) -> bool {
    // edges arrive precomputed — the per-test work is the test only
    let p_vec = cross3(direction, triangle.edge_ac);
    let determinant = dot3(triangle.edge_ab, p_vec);
    if determinant.abs() < 1.0e-8 {
        return false;
    }
    let inv_det = 1.0 / determinant;
    let t_vec = [origin[0] - triangle.vertex_a[0], origin[1] - triangle.vertex_a[1], origin[2] - triangle.vertex_a[2]];
    let bary_u = dot3(t_vec, p_vec) * inv_det;
    if !(0.0..=1.0).contains(&bary_u) {
        return false;
    }
    let q_vec = cross3(t_vec, triangle.edge_ab);
    let bary_v = dot3(direction, q_vec) * inv_det;
    if bary_v < 0.0 || bary_u + bary_v > 1.0 {
        return false;
    }
    let hit_t = dot3(triangle.edge_ac, q_vec) * inv_det;
    hit_t > t_min && hit_t < t_max
}

#[inline]
fn dot3(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[inline]
fn cross3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY, NotBenchable-by-domain (the deciding axis is per-test memory traffic + build-vs-test work distribution over real ray batches — a layout claim; the source's own cell could NOT attribute a wall win to the ray loop, and this rule refuses to carry one). SOURCE: codepawl/foil @ `0ab1d816331d7870a829746404ef6e0852ccd86e` (MIT — LICENSE verified in-tree; T0 clone HEAD == pin EXACT 2026-12-12), crates/foil-core/src/bvh.rs. The record, verbatim (bvh.rs:13-18): 'struct BvhTriangle { vertex_a: [f32; 3], edge_ab: [f32; 3], edge_ac: [f32; 3] }' — the edges subtracted once at build (bvh.rs:52-56: 'edge_ab: sub3_f32(point_b, point_a)' + 'edge_ac: sub3_f32(point_c, point_a)'), the records stored LEAF-ORDERED (bvh.rs:66-69 reorders raw triangles into tri_order) so each leaf test reads one contiguous slab (bvh.rs:190-193: 'for triangle in &self.triangles[start..end] { if ray_hits_triangle_f32(origin, direction, *triangle, t_min, t_max) { return true; } }') and the test body (bvh.rs:297-322) reads vertex_a/edge_ab/edge_ac straight from the record — no indirection, no per-test subtraction. THE FRONT-TO-BACK PUSH (bvh.rs:216-226): both children's AABB hit distances computed, the NEARER child pushed LAST so the stack pops it first — early exits cut the farther subtree; the author's decision row names it (decisions.tsv v0.5a: 'Contiguous f32 leaf-ordered BvhTriangle + precomputed edge1/edge2 + front-to-back AABB child push'). THE HONEST CAVEAT IS LOAD-BEARING (read at the T0b full-body read, from the author's own evidence columns): the v0.5a kept row reads 'before ... time=746.0ms (vis=14.8ms)' -> 'after ... time=659.5ms (vis=14.9ms, identical UV metrics, total -11.6% in run_bench)' — the VISIBILITY STAGE TIME WAS FLAT (14.8 -> 14.9 ms) while the TOTAL run moved -11.6%; the per-ray wall claim is NOT carried (the total delta spans the whole bench pass and cannot be attributed to the ray loop), so the rule ships as DECISION CONTENT: the per-test work cut (3 scattered loads + 2 subtractions per test -> the test alone), the 36-byte contiguous leaf record, and the leaf-ordered slab are the mechanism, priced honestly as traffic/layout, never as wall-clock. KINSHIP (compose-cites, never merge): kernel_opt entries_gpu_157 owns the GPU-traversal surface (sah-tree-depth-bounded-by-traversal-stack + refit-slack-loose-tree-vs-rebuild — the ThreeRT wgpu-RT batch; traversal DEPTH/REBUILD policy on the GPU; THIS owns the CPU leaf-record LAYOUT — different layer, cite both directions; the verdict's kin line named entries_gpu_158, the file-number correction is recorded here: the batch's file is entries_gpu_157.rs); entries_126 'pipeline-order-cache-before-fetch-reorder' is the fetch-ORDER genus (cache before fetch vs fetch-into-records — compose); entries_01 precompute-table + entries_142's poles are the build-once genus — this rule's atoms are per-RECORD precompute + slab locality, not tables. REGIME: CPU ray queries over static geometry — visibility probes, occlusion and hit tests, shadow queries, any BVH whose triangles do not move between rays. ANTI-REGIMES: deforming meshes (edges recompute per frame — the build-once premise dies; weigh per-frame build cost); leaves of 1-2 triangles with cold caches (the record is 36 bytes vs 12 for indices — the slab win needs leaves of a few records); GPU traversal (the kernel surface has its own layout family — entries_gpu_157's). UPSTREAM: present at the pin (their landed decision — decisions.tsv v0.5a kept; outbound-PR N/A). Fixture b502_perf_fixtures f502_r6a (the mini-BVH: record posture vs gather posture return identical hit verdicts over a deterministic ray batch — the edges are computed identically so the tests are bit-identical — and the work census pins the gather posture's +6 subs +3 loads per test and the 36-byte record; NO wall-clock bar). Plan 480 / Research 508. Batch 502.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}

// ── the R1 bench spec: the word-carry dilation axis. ────────────
#[cfg(feature = "rust_perf_bench")]
#[allow(clippy::too_many_lines)] // harness data table, not logic
fn r1_dilation_word_carry_bench_spec() -> crate::domains::rust_perf::bench::BenchSpec {
    crate::domains::rust_perf::bench::BenchSpec {
        sizes: vec![64, 256, 1024, 4096],
        harness: r#"
// The occupancy-bitmap Chebyshev dilation axis (Plan 480 T3, the
// pre-registered shape): buggy = the per-bit 8-neighbourhood
// reference; fixed = the word-carry separable passes. EQUIVALENCE
// lives in the corpus fixture (f502_r1a, exhaustive per the
// Batch-59 numeric-port law); this spec prices per-call wall only.
// Alloc-free by construction: every buffer is caller-owned and
// held in the Input (the scratch reuse IS the fixed posture; the
// per-bit arm gets its own snapshot buffer so the comparison is
// work-shape, not allocator shape). No floating point, no
// reduction — the Issue-940 fold-order law is satisfied exactly
// (OR is associative and commutative; the passes are deterministic
// single-writer sweeps).
pub struct Input {
    word_stride: usize, // words per row (64 cells per word)
    height_rows: usize, // = n, the swept size
    radius: usize,
    src: Vec<u64>,
    per_bit_work: std::cell::RefCell<Vec<u64>>,
    per_bit_snap: std::cell::RefCell<Vec<u64>>,
    word_work: std::cell::RefCell<Vec<u64>>,
    word_scratch: std::cell::RefCell<Vec<u64>>,
}

pub fn make_input(n: usize) -> Input {
    let word_stride = 16usize; // 1024 cells per row
    let height_rows = n.max(8);
    let total = word_stride * height_rows;
    // deterministic LCG mask ~40% density with planted word-edge
    // bits so the carry/borrow chains are always exercised
    let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut src = Vec::with_capacity(total);
    for row in 0..height_rows {
        for col in 0..word_stride {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let mut word = state & 0x5555_5555_5555_5555;
            word |= 1; // bit 0 set: the borrow source
            word |= 1 << 63; // bit 63 set: the carry source
            let _ = row;
            src.push(word);
        }
    }
    let radius = 4usize;
    Input {
        word_stride,
        height_rows,
        radius,
        src,
        per_bit_work: std::cell::RefCell::new(vec![0; total]),
        per_bit_snap: std::cell::RefCell::new(vec![0; total]),
        word_work: std::cell::RefCell::new(vec![0; total]),
        word_scratch: std::cell::RefCell::new(vec![0; total]),
    }
}

fn row_cells(word_stride: usize) -> usize {
    word_stride * 64
}

pub fn run_buggy(input: &Input) {
    let stride = input.word_stride;
    let height = input.height_rows;
    let mut work = input.per_bit_work.borrow_mut();
    let mut snap = input.per_bit_snap.borrow_mut();
    work.copy_from_slice(&input.src);
    for _ in 0..input.radius {
        snap.copy_from_slice(&work);
        for y in 0..height {
            for x in 0..row_cells(stride) {
                let idx = y * stride + (x >> 6);
                if (snap[idx] >> (x & 63)) & 1 == 1 {
                    for dy in -1i64..=1 {
                        let ny = y as i64 + dy;
                        if ny < 0 || ny >= height as i64 {
                            continue;
                        }
                        let ny = ny as usize;
                        for dx in -1i64..=1 {
                            let nx = x as i64 + dx;
                            if nx < 0 || nx >= row_cells(stride) as i64 {
                                continue;
                            }
                            let nx = nx as usize;
                            work[ny * stride + (nx >> 6)] |= 1u64 << (nx & 63);
                        }
                    }
                }
            }
        }
    }
    std::hint::black_box(work[0]);
}

pub fn dilate_horizontal(words: &mut [u64], stride: usize, height: usize) {
    for row in 0..height {
        let off = row * stride;
        let mut carry = 0u64;
        for col in 0..stride {
            let cur = words[off + col];
            let borrow = if col + 1 < stride { (words[off + col + 1] & 1) << 63 } else { 0 };
            let mut d = cur | (cur << 1) | (cur >> 1) | carry | borrow;
            carry = cur >> 63;
            if col + 1 == stride {
                d &= u64::MAX; // stride*64 cells: the row is whole words
            }
            words[off + col] = d;
        }
    }
}

pub fn dilate_vertical(words: &mut [u64], scratch: &mut [u64], stride: usize, height: usize) {
    let total = height * stride;
    scratch[..total].copy_from_slice(&words[..total]);
    for row in 0..height {
        let off = row * stride;
        for col in 0..stride {
            let mut combined = scratch[off + col];
            if row > 0 {
                combined |= scratch[off - stride + col];
            }
            if row + 1 < height {
                combined |= scratch[off + stride + col];
            }
            words[off + col] = combined;
        }
    }
}

pub fn run_fixed(input: &Input) {
    let stride = input.word_stride;
    let height = input.height_rows;
    let mut work = input.word_work.borrow_mut();
    let mut scratch = input.word_scratch.borrow_mut();
    work.copy_from_slice(&input.src);
    for _ in 0..input.radius {
        dilate_horizontal(&mut work, stride, height);
    }
    for _ in 0..input.radius {
        dilate_vertical(&mut work, &mut scratch, stride, height);
    }
    std::hint::black_box(work[0]);
}
"#
        .to_string(),
    }
}

// ── the R2 bench spec: the placement-scan jump axis. ────────────
#[cfg(feature = "rust_perf_bench")]
#[allow(clippy::too_many_lines)] // harness data table, not logic
fn r2_placement_jump_bench_spec() -> crate::domains::rust_perf::bench::BenchSpec {
    crate::domains::rust_perf::bench::BenchSpec {
        sizes: vec![32, 128, 512, 2048],
        harness: r#"
// The placement-scan axis (Plan 480 T3, the pre-registered shape):
// buggy = the slide-by-one probe scan; fixed = the collision-jump
// scan. PLACEMENT IDENTITY + the cells-tested axis live in the
// corpus fixture (f502_r2a/f502_r2b); this spec prices per-call
// wall only, on a DENSE board (long occupied runs — the regime
// where the jump pays; the sparse regime ties and the fixture pins
// that boundary). Alloc-free by construction: the board, the mask
// set, and the placements output are all caller-owned Input state.
pub struct Input {
    board: Vec<u64>,          // 64x64 words = 4096x4096 cells
    words_per_row: usize,     // 64
    max_dim_cells: usize,     // 4096
    masks: Vec<TestMask>,     // the placement queue
    placements_out: std::cell::RefCell<Vec<(u32, u32)>>,
}

pub struct TestMask {
    width_cells: usize,
    height_cells: usize,
    word_stride: usize,
    words: Vec<u64>,
    non_zero_words: Vec<(usize, usize, u64)>,
}

pub fn make_input(n: usize) -> Input {
    let words_per_row = 64usize; // 4096 cells per row
    let cells = words_per_row * 64;
    // deterministic dense board: ~70% occupancy in long runs (the
    // jump's paying regime), built from an LCG so every run of the
    // spec sees the same board
    let mut state: u64 = 0xC0FF_EE12_3456_789A;
    // 64 dense rows + the free region the gy<=512 scan cap can reach
    // (512 scan rows + the 24-row mask height); rows past 64 stay
    // zero = free, so every query finds a fit and the slide-by-one
    // control pays the walk through the dense region every time.
    let board_rows = 576usize;
    let mut board = vec![0u64; board_rows * words_per_row];
    for row in 0..64 {
        let off = row * words_per_row;
        for col in 0..words_per_row {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            // long horizontal runs: keep runs of ~48 set cells
            let run = (state >> 40) % 64;
            let mut word = if run >= 32 { u64::MAX } else { 0 };
            word &= 0x0000_FFFF_FFFF_FFFF | (0xFFFF << ((state >> 20) % 32));
            board[off + col] = word;
        }
        // guarantee a free bottom band so placements always exist
        if row >= 56 {
            for col in 0..words_per_row {
                board[off + col] = 0;
            }
        }
    }
    // the mask queue: n placement queries with one 40x24-ish mask
    let mut masks = Vec::with_capacity(n.max(1));
    let width_cells = 40usize;
    let height_cells = 24usize;
    let word_stride = width_cells.div_ceil(64);
    let mut words = vec![0u64; word_stride * height_cells];
    for row in 0..height_cells {
        for col in 0..width_cells {
            words[row * word_stride + (col >> 6)] |= 1u64 << (col & 63);
        }
    }
    let mut non_zero_words = Vec::new();
    for row in 0..height_cells {
        for col in 0..word_stride {
            let word = words[row * word_stride + col];
            if word != 0 {
                non_zero_words.push((row, col, word));
            }
        }
    }
    for _ in 0..n.max(1) {
        masks.push(TestMask {
            width_cells,
            height_cells,
            word_stride,
            words: words.clone(),
            non_zero_words: non_zero_words.clone(),
        });
    }
    Input {
        board,
        words_per_row,
        max_dim_cells: cells / 64 * 64,
        masks,
        placements_out: std::cell::RefCell::new(Vec::with_capacity(n.max(1))),
    }
}

impl Input {
    fn board_blocked(&self, mask: &TestMask, gx: usize, gy: usize) -> usize {
        let word_shift = gx >> 6;
        let bit_shift = gx & 63;
        if bit_shift == 0 {
            for &(row, col, word) in &mask.non_zero_words {
                let board_row = (gy + row) * self.words_per_row;
                let hit = self.board[board_row + word_shift + col] & word;
                if hit != 0 {
                    return set_run_below(word, 63 - hit.leading_zeros() as usize);
                }
            }
        } else {
            let inv = 64 - bit_shift;
            for &(row, col, word) in &mask.non_zero_words {
                let board_col = word_shift + col;
                let board_row = (gy + row) * self.words_per_row;
                let lower = self.board[board_row + board_col] & (word << bit_shift);
                if lower != 0 {
                    let mask_bit = 63 - lower.leading_zeros() as usize - bit_shift;
                    return set_run_below(word, mask_bit);
                }
                let upper = word >> inv;
                if upper != 0 && board_col + 1 < self.words_per_row {
                    let upper_hit = self.board[board_row + board_col + 1] & upper;
                    if upper_hit != 0 {
                        let mask_bit = 63 - upper_hit.leading_zeros() as usize + inv;
                        return set_run_below(word, mask_bit);
                    }
                }
            }
        }
        0
    }

    /// the control: blocked() returns only 0/1 — the caller slides one
    fn board_blocked_one(&self, mask: &TestMask, gx: usize, gy: usize) -> usize {
        if self.board_blocked(mask, gx, gy) == 0 { 0 } else { 1 }
    }
}

#[inline]
fn set_run_below(word: u64, bit: usize) -> usize {
    (!(word << (63 - bit))).leading_zeros() as usize
}

pub fn run_buggy(input: &Input) {
    let mut out = input.placements_out.borrow_mut();
    out.clear();
    let max_x = input.max_dim_cells - input.masks[0].width_cells;
    let max_y = input.max_dim_cells - input.masks[0].height_cells;
    for mask in &input.masks {
        let mut found = None;
        'outer: for gy in 0..=max_y.min(512) {
            let mut gx = 0usize;
            while gx <= max_x {
                if input.board_blocked_one(mask, gx, gy) == 0 {
                    found = Some((gx, gy));
                    break 'outer;
                }
                gx += 1;
            }
        }
        out.push(found.map_or((u32::MAX, u32::MAX), |(x, y)| (x as u32, y as u32)));
    }
    std::hint::black_box(out.len());
}

pub fn run_fixed(input: &Input) {
    let mut out = input.placements_out.borrow_mut();
    out.clear();
    let max_x = input.max_dim_cells - input.masks[0].width_cells;
    let max_y = input.max_dim_cells - input.masks[0].height_cells;
    for mask in &input.masks {
        let mut found = None;
        'outer: for gy in 0..=max_y.min(512) {
            let mut gx = 0usize;
            while gx <= max_x {
                let blocked = input.board_blocked(mask, gx, gy);
                if blocked == 0 {
                    found = Some((gx, gy));
                    break 'outer;
                }
                gx += blocked;
            }
        }
        out.push(found.map_or((u32::MAX, u32::MAX), |(x, y)| (x as u32, y as u32)));
    }
    std::hint::black_box(out.len());
}
"#
        .to_string(),
    }
}
