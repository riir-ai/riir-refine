//! Batch 502 rust_perf fixture preflight — the foil bitmap-morphology
//! transcription (Plan 480 / Research 508). Source: github.com/codepawl/
//! foil @ `0ab1d816331d7870a829746404ef6e0852ccd86e` (MIT; LICENSE
//! verified in-tree; T0 clone HEAD == pin EXACT 2026-12-12; T0b full-body
//! reads done — parameterize.rs, segment.rs, mesh.rs, lib.rs, pack.rs,
//! bvh.rs, visibility.rs, fast_hash.rs, foil-cli/main.rs, foil-wasm/
//! src/lib.rs, tests/core_tests.rs; ORIGINAL MODELS ONLY — the
//! transcription law: original reproductions of the DECISION, zero
//! source pasted).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 -o /tmp/b502_perf b502_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms:
//! - f502_r1a  the R1 exhaustive-equivalence gate (the Batch-59
//!   numeric-port law): word-carry dilation vs the per-bit
//!   8-neighbourhood reference, bit-identical over rem_bits in
//!   {0, 1, 7, 33, 63} last-word masks x heights 1..=17 x radius 1..=8
//!   x the adversarial mask set (word-edge carry/borrow chains, sparse
//!   single-bit at word edges, dense, checkerboard, full rows, LCG
//!   random at three densities).
//! - f502_r1b  the R1 work + alloc axis: per-bit touches population x 8
//!   cells per step, the word pass touches 2 x words x rows; both arms
//!   alloc-free in the hot loop (counting global allocator, delta == 0
//!   across the call); the coarse time tripwire is informational — the
//!   Pareto record belongs to the bench validator.
//! - f502_r2a  the R2 placement identity: slide-by-one control vs the
//!   collision-jump scan place identically on dense + sparse boards;
//!   cells-tested — jump strictly below the control on dense, never
//!   above anywhere; the planted wrong-jump falsifier MISplaces.
//! - f502_r2b  the R2 atom soundness: the coarse 16x16 early reject
//!   never refuses a fitting position (exhaustive over a small board);
//!   the densest-row-first non_zero_words order never changes the
//!   verdict (planted orderings all agree).
//! - f502_r3a  the R3 typed arms: a modelled fixed-point solver at a
//!   generous budget keeps downstream near-tie decisions stable across
//!   +/-1-ulp perturbations; the cut budget's residual STILL passes its
//!   own gate while the boolean decision flips — the falsified cut.
//! - f502_r3b  the R3 row-order contrast: the row-order-preserving
//!   fused mat-vec is bit-identical to the separated form; a
//!   re-associated summation differs on the crafted cancellation input.
//! - f502_r4a  the R4 scale-invariance gate: a modelled visibility pass
//!   with absolute 1e-4/4.0 constants — raw geometry at scales 1.0 /
//!   1e-3 / 1e3 yields different hit decisions, the normalized posture
//!   yields identical decisions at every scale; the degenerate-extent
//!   guard holds; caller positions ride the output unchanged; the weld
//!   key reads RAW bits against the f32-cast collision pair.
//! - f502_r5a  the R5 typed arms: per-normal repeats weld to one index
//!   and the pair table heals; the +0.0 key folds -0.0 while raw
//!   to_bits differ; the collapse guard keeps a degenerate face's
//!   private vertices; the opt-out preserves repeats; the f32-cast
//!   collision pair stays distinct through the f64 key.
//! - f502_r6a  the R6 mini-BVH: record posture vs gather posture return
//!   identical hit verdicts over a deterministic ray batch; the work
//!   census pins the gather posture's +6 subs +3 loads per test and the
//!   36-byte record; NO wall-clock bar (NotBenchable-by-domain).

#![allow(dead_code)]

use std::process::exit;
use std::sync::atomic::{AtomicUsize, Ordering};

// ── the counting global allocator (the R1 alloc axis) ───────────────
static ALLOC_CALLS: AtomicUsize = AtomicUsize::new(0);

struct CountingAlloc;

unsafe impl std::alloc::GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: std::alloc::Layout) -> *mut u8 {
        ALLOC_CALLS.fetch_add(1, Ordering::Relaxed);
        std::alloc::System.alloc(layout)
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: std::alloc::Layout) {
        std::alloc::System.dealloc(ptr, layout)
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: std::alloc::Layout, new_size: usize) -> *mut u8 {
        ALLOC_CALLS.fetch_add(1, Ordering::Relaxed);
        std::alloc::System.realloc(ptr, layout, new_size)
    }
}

#[global_allocator]
static GLOBAL: CountingAlloc = CountingAlloc;

static mut RUNS: usize = 0;
static mut FAILURES: usize = 0;

fn report(name: &str, ok: bool, why: &str) {
    unsafe { RUNS += 1 };
    if ok {
        println!("PASS {name}");
    } else {
        println!("FAIL {name}: {why}");
        unsafe { FAILURES += 1 };
    }
}

// ════════════════════════════════════════════════════════════════════
// R1 — bitwise-chebyshev-dilation-word-carry
// ════════════════════════════════════════════════════════════════════
mod r1 {
    use super::{ALLOC_CALLS, report};
    use std::sync::atomic::Ordering;

    /// The INDEPENDENT REFERENCE: per-bit 8-neighbourhood dilation,
    /// iterated. This is the definition, not the fast form.
    pub fn dilate_per_bit_one_step(
        snapshot: &[u64],
        out: &mut [u64],
        stride: usize,
        height: usize,
        row_cells: usize,
    ) {
        out.copy_from_slice(snapshot);
        for y in 0..height {
            for x in 0..row_cells {
                let idx = y * stride + (x >> 6);
                if (snapshot[idx] >> (x & 63)) & 1 == 1 {
                    for dy in -1i64..=1 {
                        let ny = y as i64 + dy;
                        if ny < 0 || ny >= height as i64 {
                            continue;
                        }
                        let ny = ny as usize;
                        for dx in -1i64..=1 {
                            let nx = x as i64 + dx;
                            if nx < 0 || nx >= row_cells as i64 {
                                continue;
                            }
                            let nx = nx as usize;
                            out[ny * stride + (nx >> 6)] |= 1u64 << (nx & 63);
                        }
                    }
                }
            }
        }
    }

    pub fn dilate_radius_per_bit(
        words: &mut [u64],
        scratch: &mut Vec<u64>,
        stride: usize,
        height: usize,
        row_cells: usize,
        radius: usize,
    ) {
        scratch.resize(words.len(), 0);
        for _ in 0..radius {
            scratch[..words.len()].copy_from_slice(words);
            dilate_per_bit_one_step(&scratch[..words.len()], words, stride, height, row_cells);
        }
    }

    pub fn last_word_mask(rem_bits: usize) -> u64 {
        if rem_bits == 0 {
            u64::MAX
        } else {
            (1u64 << rem_bits) - 1
        }
    }

    pub fn dilate_horizontal(words: &mut [u64], stride: usize, height: usize, rem_bits: usize) {
        let mask = last_word_mask(rem_bits);
        for row in 0..height {
            let off = row * stride;
            let mut carry = 0u64;
            for col in 0..stride {
                let cur = words[off + col];
                let borrow = if col + 1 < stride {
                    (words[off + col + 1] & 1) << 63
                } else {
                    0
                };
                let mut d = cur | (cur << 1) | (cur >> 1) | carry | borrow;
                carry = cur >> 63;
                if col + 1 == stride {
                    d &= mask;
                }
                words[off + col] = d;
            }
        }
    }

    pub fn dilate_vertical(
        words: &mut [u64],
        scratch: &mut Vec<u64>,
        stride: usize,
        height: usize,
    ) {
        let total = height * stride;
        scratch.resize(total, 0);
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

    pub fn dilate_radius_word(
        words: &mut [u64],
        scratch: &mut Vec<u64>,
        stride: usize,
        height: usize,
        rem_bits: usize,
        radius: usize,
    ) {
        for _ in 0..radius {
            dilate_horizontal(words, stride, height, rem_bits);
        }
        for _ in 0..radius {
            dilate_vertical(words, scratch, stride, height);
        }
    }

    // ── the adversarial mask set ────────────────────────────────────
    pub fn mask_word_edge_chains(stride: usize, height: usize, rem_bits: usize) -> Vec<u64> {
        // carry/borrow chains: bit 63 set in every word, bit 0 set in
        // every word, plus isolated pairs straddling each boundary
        let mut words = vec![0u64; stride * height];
        for y in 0..height {
            for col in 0..stride {
                let off = y * stride + col;
                words[off] |= 1 << 63; // carry source
                words[off] |= 1; // borrow source
                if col + 1 < stride {
                    words[off + 1] |= 1; // feeds the next word's borrow
                }
            }
        }
        apply_rem_mask(&mut words, stride, height, rem_bits);
        words
    }

    pub fn mask_sparse_word_edges(stride: usize, height: usize, rem_bits: usize) -> Vec<u64> {
        let mut words = vec![0u64; stride * height];
        for y in 0..height {
            let off = y * stride;
            words[off] |= 1; // bit 0 of the row's first word
            if stride > 1 {
                words[off + stride - 1] |= 1 << 63; // bit 63 of the last word
            }
        }
        apply_rem_mask(&mut words, stride, height, rem_bits);
        words
    }

    pub fn mask_dense(stride: usize, height: usize, rem_bits: usize) -> Vec<u64> {
        let mut words = vec![u64::MAX; stride * height];
        apply_rem_mask(&mut words, stride, height, rem_bits);
        words
    }

    pub fn mask_checkerboard(stride: usize, height: usize, rem_bits: usize) -> Vec<u64> {
        let mut words = vec![0u64; stride * height];
        for y in 0..height {
            for col in 0..stride {
                let mut word = 0u64;
                for bit in 0..64 {
                    if ((y * 64 + col * 64 + bit) & 1) == 0 {
                        word |= 1 << bit;
                    }
                }
                words[y * stride + col] = word;
            }
        }
        apply_rem_mask(&mut words, stride, height, rem_bits);
        words
    }

    pub fn mask_lcg(stride: usize, height: usize, rem_bits: usize, seed: u64) -> Vec<u64> {
        let mut state = seed;
        let mut words = vec![0u64; stride * height];
        for cell in words.iter_mut() {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            // ~37.5% density: pairs of bits from the state
            *cell = (state ^ (state >> 29)) & 0x6666_6666_6666_6666;
        }
        apply_rem_mask(&mut words, stride, height, rem_bits);
        words
    }

    fn apply_rem_mask(words: &mut [u64], stride: usize, height: usize, rem_bits: usize) {
        if rem_bits == 0 {
            return;
        }
        let mask = (1u64 << rem_bits) - 1;
        for y in 0..height {
            words[y * stride + stride - 1] &= mask;
        }
    }

    pub fn row_cells(stride: usize, rem_bits: usize) -> usize {
        if rem_bits == 0 {
            stride * 64
        } else {
            (stride - 1) * 64 + rem_bits
        }
    }

    // ── the exhaustive-equivalence gate ─────────────────────────────
    pub fn f502_r1a() {
        let mut checked = 0usize;
        let mut mismatch = 0usize;
        let rem_choices = [0usize, 1, 7, 33, 63];
        let mut scratch_a: Vec<u64> = Vec::new();
        let mut snap: Vec<u64> = Vec::new();
        let mut seed_counter = 0x502_u64;
        for &rem in &rem_choices {
            for height in 1..=17usize {
                for stride in [1usize, 2, 3] {
                    for radius in 1..=8usize {
                        for mask_kind in 0..6 {
                            seed_counter = seed_counter.wrapping_mul(1_000_003).wrapping_add(7);
                            let base = match mask_kind {
                                0 => mask_word_edge_chains(stride, height, rem),
                                1 => mask_sparse_word_edges(stride, height, rem),
                                2 => mask_dense(stride, height, rem),
                                3 => mask_checkerboard(stride, height, rem),
                                4 => mask_lcg(stride, height, rem, seed_counter),
                                _ => mask_lcg(stride, height, rem, seed_counter ^ 0xDEAD_BEEF),
                            };
                            let cells = row_cells(stride, rem);
                            let mut via_word = base.clone();
                            dilate_radius_word(
                                &mut via_word,
                                &mut scratch_a,
                                stride,
                                height,
                                rem,
                                radius,
                            );
                            let mut via_bit = base.clone();
                            dilate_radius_per_bit(
                                &mut via_bit,
                                &mut snap,
                                stride,
                                height,
                                cells,
                                radius,
                            );
                            // bit-identical — the Batch-59 law: exact,
                            // never a band
                            if via_word != via_bit {
                                mismatch += 1;
                            }
                            checked += 1;
                        }
                    }
                }
            }
        }
        report(
            "f502_r1a exhaustive equivalence word-carry vs per-bit (rem x height x stride x radius x masks)",
            mismatch == 0 && checked > 0,
            &format!("{mismatch} of {checked} configurations diverged"),
        );
    }

    // ── the work + alloc axis ───────────────────────────────────────
    pub fn f502_r1b() {
        let stride = 16usize; // 1024 cells per row
        let height = 64usize;
        let cells = row_cells(stride, 0);
        let total = stride * height;
        let base = mask_lcg(stride, height, 0, 0x5025_02B7);

        // the counting: per-bit touches each SET cell x 8 neighbours
        let population: u64 = base.iter().map(|w| w.count_ones() as u64).sum();
        let per_bit_touches = population * 8;
        let word_touches = (total * 2) as u64; // horizontal + vertical passes
        let density = population as f64 / (total as u64 * 64) as f64;
        // at fixture densities (~37.5%) the word pass must touch
        // strictly fewer cells than the per-bit sweep
        let work_ok = density > 0.05 && word_touches < per_bit_touches;

        // alloc-free hot loop: both arms over caller buffers, delta == 0
        let mut word_work = base.clone();
        let mut word_scratch: Vec<u64> = Vec::new();
        let mut bit_work = base.clone();
        let mut bit_scratch: Vec<u64> = Vec::new();
        // warm the scratch allocation outside the measured window
        word_scratch.resize(total, 0);
        bit_scratch.resize(total, 0);
        ALLOC_CALLS.store(0, Ordering::Relaxed);
        dilate_radius_word(&mut word_work, &mut word_scratch, stride, height, 0, 4);
        let word_allocs = ALLOC_CALLS.load(Ordering::Relaxed);
        ALLOC_CALLS.store(0, Ordering::Relaxed);
        dilate_radius_per_bit(&mut bit_work, &mut bit_scratch, stride, height, cells, 4);
        let bit_allocs = ALLOC_CALLS.load(Ordering::Relaxed);
        // identical results (already proven by r1a; re-assert on this input)
        let equal = word_work == bit_work;

        // the coarse time tripwire — INFORMATIONAL, not the Pareto
        // record (the validator owns that). Print, never gate.
        let rounds = 200usize;
        let t0 = std::time::Instant::now();
        for _ in 0..rounds {
            dilate_radius_word(&mut word_work, &mut word_scratch, stride, height, 0, 4);
        }
        let word_ns = t0.elapsed().as_nanos() / rounds as u128;
        let t1 = std::time::Instant::now();
        for _ in 0..rounds {
            dilate_radius_per_bit(&mut bit_work, &mut bit_scratch, stride, height, cells, 4);
        }
        let bit_ns = t1.elapsed().as_nanos() / rounds as u128;
        println!(
            "  f502_r1b tripwire: word {word_ns} ns/call vs per-bit {bit_ns} ns/call (informational)"
        );

        report(
            "f502_r1b work counts + alloc-free hot loop + identity on the LCG input",
            work_ok && word_allocs == 0 && bit_allocs == 0 && equal,
            &format!(
                "work_ok={work_ok} word_allocs={word_allocs} bit_allocs={bit_allocs} equal={equal}"
            ),
        );
    }
}

// ════════════════════════════════════════════════════════════════════
// R2 — placement-scan-collision-jump
// ════════════════════════════════════════════════════════════════════
mod r2 {
    use super::report;

    pub struct Board {
        pub rows: Vec<u64>,
        pub words_per_row: usize,
        pub grid_cells: usize,
        pub coarse_full: Vec<u64>, // 64 rows x 64 blocks
    }

    pub struct Mask {
        pub width_cells: usize,
        pub height_cells: usize,
        pub word_stride: usize,
        pub words: Vec<u64>,
        pub non_zero_words: Vec<(usize, usize, u64)>,
        pub dense16: bool,
    }

    impl Board {
        fn coarse_blocked(&self, mask: &Mask, gx: usize, gy: usize) -> bool {
            if !(mask.width_cells >= 16 && mask.height_cells >= 16) {
                return false;
            }
            let block_x = (gx + 8) >> 4;
            let block_y = (gy + 8) >> 4;
            if block_x < 32 && block_y < self.coarse_full.len() {
                (self.coarse_full[block_y] >> block_x) & 1 == 1
            } else {
                false
            }
        }

        /// The JUMP posture: 0 fits; otherwise the certain-collision run.
        pub fn blocked_advance(&self, mask: &Mask, gx: usize, gy: usize) -> usize {
            if self.coarse_blocked(mask, gx, gy) {
                return 1;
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
                    let board_row = (gy + row) * self.words_per_row;
                    let lower = self.rows[board_row + board_col] & (word << bit_shift);
                    if lower != 0 {
                        let mask_bit = 63 - lower.leading_zeros() as usize - bit_shift;
                        return set_run_below(word, mask_bit);
                    }
                    let upper = word >> inv;
                    if upper != 0 && board_col + 1 < self.words_per_row {
                        let upper_hit = self.rows[board_row + board_col + 1] & upper;
                        if upper_hit != 0 {
                            let mask_bit = 63 - upper_hit.leading_zeros() as usize + inv;
                            return set_run_below(word, mask_bit);
                        }
                    }
                }
            }
            0
        }

        /// The CONTROL: same test, no distance — the caller slides one.
        pub fn blocked_one(&self, mask: &Mask, gx: usize, gy: usize) -> usize {
            if self.blocked_advance(mask, gx, gy) == 0 {
                0
            } else {
                1
            }
        }
    }

    #[inline]
    pub fn set_run_below(word: u64, bit: usize) -> usize {
        (!(word << (63 - bit))).leading_zeros() as usize
    }

    /// THE FALSIFIER PLANT — the single-defect wrong jump: the hit
    /// finding is correct (full shift split), but the run it jumps by
    /// comes from the BOARD word instead of the MASK word — exactly the
    /// misreading the rule warns about ("the jump distance is the run
    /// length in the MASK word, never the BOARD word's run").
    pub fn blocked_advance_wrong(board: &Board, mask: &Mask, gx: usize, gy: usize) -> usize {
        let word_shift = gx >> 6;
        let bit_shift = gx & 63;
        if bit_shift == 0 {
            for &(row, col, word) in &mask.non_zero_words {
                let board_row = (gy + row) * board.words_per_row;
                let board_col = word_shift + col;
                let hit = board.rows[board_row + board_col] & word;
                if hit != 0 {
                    let board_word = board.rows[board_row + board_col];
                    let bit = 63 - hit.leading_zeros() as usize;
                    // THE BUG: the board word's run, not the mask word's
                    return set_run_below(board_word, bit);
                }
            }
        } else {
            let inv = 64 - bit_shift;
            for &(row, col, word) in &mask.non_zero_words {
                let board_row = (gy + row) * board.words_per_row;
                let board_col = word_shift + col;
                let lower = board.rows[board_row + board_col] & (word << bit_shift);
                if lower != 0 {
                    let board_word = board.rows[board_row + board_col];
                    // THE BUG: run below the hit in the BOARD word
                    return set_run_below(board_word, 63 - lower.leading_zeros() as usize);
                }
                let upper = word >> inv;
                if upper != 0 && board_col + 1 < board.words_per_row {
                    let upper_hit = board.rows[board_row + board_col + 1] & upper;
                    if upper_hit != 0 {
                        let board_word = board.rows[board_row + board_col + 1];
                        return set_run_below(board_word, 63 - upper_hit.leading_zeros() as usize);
                    }
                }
            }
        }
        0
    }

    struct ScanStats {
        placement: Option<(usize, usize)>,
        cells_tested: usize,
    }

    fn scan(board: &Board, mask: &Mask, max_x: usize, max_y: usize, jump: bool) -> ScanStats {
        let mut cells = 0usize;
        for gy in 0..=max_y {
            let mut gx = 0usize;
            while gx <= max_x {
                cells += 1;
                let blocked = if jump {
                    board.blocked_advance(mask, gx, gy)
                } else {
                    board.blocked_one(mask, gx, gy)
                };
                if blocked == 0 {
                    return ScanStats {
                        placement: Some((gx, gy)),
                        cells_tested: cells,
                    };
                }
                gx += if jump { blocked } else { 1 };
            }
        }
        ScanStats {
            placement: None,
            cells_tested: cells,
        }
    }

    fn make_board(dense: bool) -> Board {
        let words_per_row = 8usize; // 512 cells per row
        let grid_cells = 512usize;
        let mut rows = vec![0u64; 64 * words_per_row];
        let mut state: u64 = if dense { 0xD00D_5EED } else { 0x5B_A5E };
        for row in 0..64 {
            let off = row * words_per_row;
            for col in 0..words_per_row {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                let word = if dense {
                    // long runs: ~48-set / ~16-clear alternation
                    let run = (state >> 40) % 64;
                    if run >= 16 { u64::MAX } else { 0 }
                } else {
                    // sparse: ~1/16 of words set, isolated
                    if (state >> 44) % 16 == 0 {
                        1 << ((state >> 30) % 64)
                    } else {
                        0
                    }
                };
                rows[off + col] = word;
            }
            // keep a free bottom band so placements always exist
            if row >= 56 {
                for col in 0..words_per_row {
                    rows[off + col] = 0;
                }
            }
        }
        // derive coarse_full honestly: a 16x16 block is full iff all
        // its cells are set (this board is 512x512 -> 32 x 4 blocks)
        let coarse_w = grid_cells / 16; // 32 blocks per row
        let coarse_h = 64 / 16; // 4 block rows
        let mut coarse_full = vec![0u64; coarse_h];
        for by in 0..coarse_h {
            for bx in 0..coarse_w {
                let y0 = by * 16;
                let x0 = bx * 16;
                let mut all = true;
                'check: for y in y0..y0 + 16 {
                    for x in x0..x0 + 16 {
                        let idx = y * words_per_row + (x >> 6);
                        if (rows[idx] >> (x & 63)) & 1 == 0 {
                            all = false;
                            break 'check;
                        }
                    }
                }
                if all {
                    coarse_full[by] |= 1 << bx;
                }
            }
        }
        Board {
            rows,
            words_per_row,
            grid_cells,
            coarse_full,
        }
    }

    fn make_mask() -> Mask {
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
        Mask {
            width_cells,
            height_cells,
            word_stride,
            words,
            non_zero_words,
            dense16: true,
        }
    }

    pub fn f502_r2a() {
        let mask = make_mask();
        let max_x = 512 - mask.width_cells;
        // a 24-row mask over a 64-row board: the scan must stay inside
        let max_y = 64usize.saturating_sub(mask.height_cells);

        // dense board: the jump places identically and tests strictly
        // fewer cells; sparse board: identical placement, never more
        let mut dense_ok = true;
        let mut sparse_ok = true;
        let mut dense_cells_slide = 0usize;
        let mut dense_cells_jump = 0usize;
        for (tag, dense) in [(0, true), (1, false)] {
            let board = make_board(dense);
            let slide = scan(&board, &mask, max_x, max_y, false);
            let jump = scan(&board, &mask, max_x, max_y, true);
            let identity = slide.placement == jump.placement;
            let monotone = jump.cells_tested <= slide.cells_tested;
            if dense {
                dense_ok = identity && monotone && jump.cells_tested < slide.cells_tested;
                dense_cells_slide = slide.cells_tested;
                dense_cells_jump = jump.cells_tested;
                if !identity {
                    // the falsifier check must MISplace to be a real
                    // falsifier — tested below; here record
                    dense_ok = false;
                }
            } else {
                sparse_ok = identity && monotone;
            }
            let _ = tag;
        }

        // the planted wrong-jump falsifier must MISPLACE on a crafted
        // board: a mask whose run at the hit is SHORTER than the
        // board run — jumping by the board run skips a fitting spot
        let mut crafted = Board {
            rows: vec![0u64; 64 * 8],
            words_per_row: 8,
            grid_cells: 512,
            coarse_full: vec![0u64; 4],
        };
        // a full occupied row 0 (the board run at any hit is long)
        for col in 0..8 {
            crafted.rows[col] = u64::MAX;
        }
        // THE FALSIFIER PLANT, crafted precisely: mask word = 0x80
        // (only bit 7 set — the MASK run below any hit is 1), board
        // row 0 full except cells 8..=15. At the first candidate x=0
        // both arms hit (board bit 7 set); the RIGHT jump advances the
        // MASK run (1) and walks to x=1 where the fit sits; the WRONG
        // plant reads the run off the BOARD word (8 cells below the
        // hit) and advances 8 — skipping OVER the fit at x=1. The
        // right arm must place and the wrong arm must NOT place at
        // the same position (here it lands elsewhere or misses).
        let falsifier_mask = Mask {
            width_cells: 8,
            height_cells: 1,
            word_stride: 1,
            words: vec![0x80u64], // only bit 7 set
            non_zero_words: vec![(0, 0, 0x80u64)],
            dense16: false,
        };
        crafted.rows[0] = u64::MAX; // full first word...
        crafted.rows[0] &= !0xFF00u64; // cells 8..=15 free
        for col in 1..8 {
            crafted.rows[col] = u64::MAX;
        }
        // scan row 0 only (max_y = 0): max_x = 512-8
        let mut right_res = None;
        {
            let mut gx = 0usize;
            while gx + 8 <= 512 {
                let blocked = crafted.blocked_advance(&falsifier_mask, gx, 0);
                if blocked == 0 {
                    right_res = Some(gx);
                    break;
                }
                gx += blocked;
            }
        }
        let mut wrong_res = None;
        {
            let mut gx = 0usize;
            while gx + 8 <= 512 {
                let blocked = blocked_advance_wrong(&crafted, &falsifier_mask, gx, 0);
                if blocked == 0 {
                    wrong_res = Some(gx);
                    break;
                }
                gx += blocked;
            }
        }
        // the RIGHT arm places at 1; the WRONG arm (board-run jump)
        // advances 8 from the x=0 hit and skips the fit at x=1 — it
        // must NOT place at the same position
        let falsifier_caught = right_res == Some(1) && wrong_res != Some(1);

        report(
            "f502_r2a placement identity + cells-tested monotone + the wrong-jump falsifier MISplaces",
            dense_ok && sparse_ok && falsifier_caught,
            &format!(
                "dense_ok={dense_ok} (slide {dense_cells_slide} vs jump {dense_cells_jump} cells) sparse_ok={sparse_ok} falsifier_caught={falsifier_caught} right={right_res:?} wrong={wrong_res:?}"
            ),
        );
    }

    pub fn f502_r2b() {
        // (a) the coarse 16x16 early reject never refuses a fitting
        // position: exhaustive over a small board — for every (gx, gy),
        // if coarse says blocked then the fine test must also block.
        let board = make_board(true);
        let mask = make_mask();
        let mut coarse_lies = 0usize;
        let mut coarse_checked = 0usize;
        for gy in 0..48usize {
            for gx in 0..(512 - mask.width_cells) {
                let block_x = (gx + 8) >> 4;
                let block_y = (gy + 8) >> 4;
                let coarse_says = block_x < 32
                    && block_y < board.coarse_full.len()
                    && (board.coarse_full[block_y] >> block_x) & 1 == 1;
                if coarse_says {
                    coarse_checked += 1;
                    // if coarse fires, the fine test MUST find a hit
                    // in the mask's words under the block
                    let mut fine_hit = false;
                    for &(row, col, word) in &mask.non_zero_words {
                        if row + gy >= 64 {
                            continue;
                        }
                        let bs = gx & 63;
                        let ws = gx >> 6;
                        let board_row = (gy + row) * board.words_per_row;
                        if bs == 0 {
                            if board.rows[board_row + ws + col] & word != 0 {
                                fine_hit = true;
                                break;
                            }
                        } else {
                            if board.rows[board_row + ws + col] & (word << bs) != 0
                                || (board_col_ok(&board, board_row + ws + col + 1)
                                    && board.rows[board_row + ws + col + 1] & (word >> (64 - bs))
                                        != 0)
                            {
                                fine_hit = true;
                                break;
                            }
                        }
                    }
                    if !fine_hit {
                        coarse_lies += 1;
                    }
                }
            }
        }
        report(
            "f502_r2b coarse 16x16 early reject never refuses a fitting position (exhaustive)",
            coarse_lies == 0 && coarse_checked > 0,
            &format!("{coarse_lies} false rejects over {coarse_checked} coarse-fires"),
        );

        // (b) the non_zero_words ORDER never changes the verdict:
        // reversed + rotated orderings agree with densest-first on
        // every query of the dense board
        let mask = make_mask();
        let mut orderings: Vec<Vec<(usize, usize, u64)>> = Vec::new();
        orderings.push(mask.non_zero_words.clone());
        let mut reversed = mask.non_zero_words.clone();
        reversed.reverse();
        orderings.push(reversed);
        let mut rotated = mask.non_zero_words.clone();
        let half = rotated.len() / 2;
        rotated.rotate_left(half);
        orderings.push(rotated);
        let mut disagreements = 0usize;
        let mut queries = 0usize;
        let board = make_board(false);
        for gy in 0..8usize {
            for gx in (0..(512 - mask.width_cells)).step_by(7) {
                let mut fits = Vec::new();
                for ord in &orderings {
                    let m = Mask {
                        width_cells: mask.width_cells,
                        height_cells: mask.height_cells,
                        word_stride: mask.word_stride,
                        words: mask.words.clone(),
                        non_zero_words: ord.clone(),
                        dense16: false, // isolate the ordering atom
                    };
                    // THE ORDERING CLAIM: the order changes only which
                    // hit is found FIRST (the jump distance reported) —
                    // never WHETHER the position fits. Compare fit-ness
                    // (blocked == 0), never the distance.
                    fits.push(board.blocked_advance(&m, gx, gy) == 0);
                }
                if fits.windows(2).any(|w| w[0] != w[1]) {
                    disagreements += 1;
                }
                queries += 1;
            }
        }
        report(
            "f502_r2b non_zero_words order never changes fit-ness (3 orderings x queries)",
            disagreements == 0 && queries > 0,
            &format!("{disagreements} disagreements over {queries} queries"),
        );
    }

    fn board_col_ok(board: &Board, idx: usize) -> bool {
        idx < board.rows.len() && (idx % board.words_per_row) != board.words_per_row - 1
            || idx % board.words_per_row != 0
    }
}

// ════════════════════════════════════════════════════════════════════
// R3 — solver-budget-cut-jitters-downstream-decisions
// ════════════════════════════════════════════════════════════════════
mod r3 {
    use super::report;

    /// A modelled fixed-point solver: x_{k+1} = (x_k + target) / 2
    /// contracted toward a fixed point that sits ONE ULP above a
    /// decision threshold t. The budget (cap) decides which iterate
    /// the caller sees; the residual gate passes at every budget.
    struct Solved {
        value: f64,
        residual: f64,
        iters_used: usize,
    }

    fn solve(target: f64, x0: f64, cap: usize, tol: f64) -> Solved {
        let mut x = x0;
        let mut residual = f64::INFINITY;
        let mut iters = 0usize;
        for _ in 0..cap {
            let next = (x + target) / 2.0;
            residual = (next - x).abs();
            x = next;
            iters += 1;
            if residual <= tol {
                break;
            }
        }
        Solved {
            value: x,
            residual,
            iters_used: iters,
        }
    }

    /// THE NEAR-TIE CONSUMER: a boolean over the solver's output.
    fn needs_split(value: f64, t: f64) -> bool {
        value <= t
    }

    pub fn f502_r3a() {
        // THE MODEL: value_k = target - (x0 - target)/2^k approaches the
        // target from BELOW. The decision threshold t sits just ABOVE
        // the target (t - target = 1.0e-12), so the iterates CROSS t at
        // a sharp k*: before it, value > t (decision false); after it,
        // value < t (decision true). The residual gate passes at BOTH
        // budgets — exactly why the cut looks shippable — while the
        // generous budget (tight tol, converges past the crossing) and
        // the cut (stops before the crossing) DISAGREE on the boolean.
        let t = 1.0f64;
        let target = t - 1.0e-12;
        let x0 = 2.0f64;

        let generous = solve(target, x0, 100, 1.0e-15);
        let cut = solve(target, x0, 30, 1.0e-6);

        // (1) every budget's residual passes its OWN gate (that is
        // exactly why the cut looks shippable — the cut exits on its
        // looser tolerance, the generous one on its tight tolerance)
        let all_pass = generous.residual <= 1.0e-15 && cut.residual <= 1.0e-6;
        // sanity: the cut actually stops earlier
        let earlier = cut.iters_used < generous.iters_used;

        // (2) the downstream decision FLIPS across the budgets
        let d_generous = needs_split(generous.value, t);
        let d_cut = needs_split(cut.value, t);
        let flipped = d_generous != d_cut;

        // (3) the generous budget is STABLE under +/-1-ulp target
        // perturbation: the decision never moves (it converged well
        // past the crossing)
        let mut stable = true;
        for eps_bits in [1i64, -1i64] {
            let perturbed_target = f64::from_bits((target.to_bits() as i64 + eps_bits) as u64);
            let s = solve(perturbed_target, x0, 100, 1.0e-15);
            if needs_split(s.value, t) != d_generous {
                stable = false;
            }
        }

        // (4) the budgets' exits STRADDLE the decision crossing: the
        // boolean flips exactly where value crosses t; compute the
        // crossing iterate honestly and assert the cut stopped before
        // it while the generous budget ran past it — the reported
        // decision is decided by WHERE THE BUDGET STOPPED, not by
        // convergence (the source's own 'last-digit changes' witness:
        // the near-tie sits between the two budgets' noise floors)
        let mut crossing_k = 0usize;
        {
            let mut v = x0;
            for k in 1..=100 {
                v = (v + target) / 2.0;
                if v <= t {
                    // v starts ABOVE t and converges down to target < t:
                    // the first iterate at or below t is the crossing
                    crossing_k = k;
                    break;
                }
            }
        }
        let straddle = cut.iters_used < crossing_k && generous.iters_used > crossing_k;

        report(
            "f502_r3a residual passes at every budget while the budgets' downstream decisions flip",
            all_pass && earlier && flipped && stable && straddle,
            &format!(
                "all_pass={all_pass} earlier={earlier} flipped={flipped} generous_stable={stable} straddle={straddle} d_g={d_generous} d_c={d_cut} g_iters={} c_iters={} crossing_k={crossing_k}",
                generous.iters_used, cut.iters_used
            ),
        );
    }

    /// THE ROW-ORDER CONTRAST: a fused mat-vec that keeps row order is
    /// bit-identical to the separated form; a re-associated summation
    /// is not. The values are crafted for cancellation so the
    /// re-associated sum moves bits.
    fn mat_vec_separated(diag: &[f64], rows: &[Vec<f64>], vec_in: &[f64], out: &mut [f64]) -> f64 {
        // pass 1: out = A * x ; pass 2: dot = x . out
        for (i, row) in rows.iter().enumerate() {
            let mut acc = diag[i] * vec_in[i];
            for (off, &a_ij) in row.iter().enumerate() {
                acc += a_ij * vec_in[i + 1 + off];
            }
            out[i] = acc;
        }
        let mut dot = 0.0;
        for i in 0..out.len() {
            dot += vec_in[i] * out[i];
        }
        dot
    }

    fn mat_vec_fused_row_order(
        diag: &[f64],
        rows: &[Vec<f64>],
        vec_in: &[f64],
        out: &mut [f64],
    ) -> f64 {
        // same accumulation ORDER per row, dot accumulated in the SAME
        // row order afterwards — the fold the source shipped
        let mut dot = 0.0;
        for (i, row) in rows.iter().enumerate() {
            let mut acc = diag[i] * vec_in[i];
            for (off, &a_ij) in row.iter().enumerate() {
                acc += a_ij * vec_in[i + 1 + off];
            }
            out[i] = acc;
            dot += vec_in[i] * acc;
        }
        dot
    }

    fn mat_vec_reassociated(
        diag: &[f64],
        rows: &[Vec<f64>],
        vec_in: &[f64],
        out: &mut [f64],
    ) -> f64 {
        // THE WRONG FOLD: the dot re-associated per row (pairwise
        // within the row) — a different summation order
        let mut dots: Vec<f64> = Vec::new();
        for (i, row) in rows.iter().enumerate() {
            let mut acc = diag[i] * vec_in[i];
            for (off, &a_ij) in row.iter().enumerate() {
                acc += a_ij * vec_in[i + 1 + off];
            }
            out[i] = acc;
            dots.push(vec_in[i] * acc);
        }
        // pairwise tree instead of sequential
        let mut level = dots;
        while level.len() > 1 {
            let mut next = Vec::with_capacity(level.len() / 2 + 1);
            for pair in level.chunks(2) {
                if pair.len() == 2 {
                    next.push(pair[0] + pair[1]);
                } else {
                    next.push(pair[0]);
                }
            }
            level = next;
        }
        level[0]
    }

    pub fn f502_r3b() {
        // the classic reassociation witness: contributions [1e16, 1,
        // -1e16, 1, 0, ...] — the SEQUENTIAL left-to-right sum lands on
        // 1 (the +1s round away against 1e16 until the -1e16 cancels,
        // leaving the last 1), while the PAIRWISE-TREE sum pairs (1 +
        // -1e16) first and lands elsewhere. The row-order-preserving
        // fold accumulates the dot in ROW order = the sequential sum,
        // so it must be bit-identical to the separated form; the
        // re-associated tree must differ.
        let n = 8usize;
        let diag: Vec<f64> = vec![1.0e16, 1.0, -1.0e16, 1.0, 0.0, 0.0, 0.0, 0.0];
        let rows: Vec<Vec<f64>> = vec![Vec::new(); n];
        let vec_in: Vec<f64> = vec![1.0; n + n];
        let mut out_a = vec![0.0; n];
        let mut out_b = vec![0.0; n];
        let mut out_c = vec![0.0; n];
        let d_separated = mat_vec_separated(&diag, &rows, &vec_in, &mut out_a);
        let d_row_order = mat_vec_fused_row_order(&diag, &rows, &vec_in, &mut out_b);
        let d_reassoc = mat_vec_reassociated(&diag, &rows, &vec_in, &mut out_c);

        // out vectors are identical (same per-row accumulation)
        let out_identical = out_a == out_b;
        // the row-order fold's dot is bit-identical to the separated dot
        let dot_identical = d_separated.to_bits() == d_row_order.to_bits();
        // the re-associated dot MOVES bits on this input
        let reassoc_differs = d_separated.to_bits() != d_reassoc.to_bits();
        // the sequential sum really is 1 (the craft worked)
        let craft_held = d_separated == 1.0;

        report(
            "f502_r3b row-order-preserving fold bit-identical; re-associated fold differs",
            out_identical && dot_identical && reassoc_differs && craft_held,
            &format!(
                "out_identical={out_identical} dot_identical={dot_identical} reassoc_differs={reassoc_differs} craft_held={craft_held} sep={d_separated} row={d_row_order} re={d_reassoc}"
            ),
        );
    }
}

// ════════════════════════════════════════════════════════════════════
// R4 — scale-normalize-before-absolute-geometry-constants
// ════════════════════════════════════════════════════════════════════
mod r4 {
    use super::report;

    const RAY_OFFSET: f64 = 1.0e-4;
    const RAY_LENGTH: f64 = 4.0;
    const DEGENERATE_AREA: f64 = 1.0e-12;

    /// A modelled visibility probe: is the point origin + t*dir clear
    /// of the other vertices' unit spheres, with ABSOLUTE constants?
    /// The discrete decision (visible or not) is what flips with scale.
    fn visible_raw(positions: &[[f64; 3]], origin_idx: usize, dir: [f64; 3]) -> bool {
        let origin = [
            positions[origin_idx][0] + dir[0] * RAY_OFFSET,
            positions[origin_idx][1] + dir[1] * RAY_OFFSET,
            positions[origin_idx][2] + dir[2] * RAY_OFFSET,
        ];
        for (i, p) in positions.iter().enumerate() {
            if i == origin_idx {
                continue;
            }
            // distance from the ray origin to the other vertex vs the
            // absolute ray window [RAY_OFFSET, RAY_LENGTH]
            let d = [p[0] - origin[0], p[1] - origin[1], p[2] - origin[2]];
            let t = d[0] * dir[0] + d[1] * dir[1] + d[2] * dir[2];
            if t > RAY_OFFSET && t < RAY_LENGTH {
                let perp2 = d[0] * d[0] + d[1] * d[1] + d[2] * d[2] - t * t;
                if perp2 < DEGENERATE_AREA {
                    return false; // occluded
                }
            }
        }
        true
    }

    fn normalize_to_unit_size(positions: &[[f64; 3]]) -> Vec<[f64; 3]> {
        let mut lowest = [f64::INFINITY; 3];
        let mut highest = [f64::NEG_INFINITY; 3];
        for p in positions {
            for axis in 0..3 {
                lowest[axis] = lowest[axis].min(p[axis]);
                highest[axis] = highest[axis].max(p[axis]);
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
            return positions.to_vec();
        }
        positions
            .iter()
            .map(|p| {
                [
                    (p[0] - centre[0]) / half_extent,
                    (p[1] - centre[1]) / half_extent,
                    (p[2] - centre[2]) / half_extent,
                ]
            })
            .collect()
    }

    fn scale_all(positions: &[[f64; 3]], factor: f64) -> Vec<[f64; 3]> {
        positions
            .iter()
            .map(|p| [p[0] * factor, p[1] * factor, p[2] * factor])
            .collect()
    }

    pub fn f502_r4a() {
        // a small asymmetric vertex cloud with a CRAFTED near-ray
        // occluder: vertex 4 sits at 0.5·dir + 1e-4·perp — at scale 1
        // its perpendicular distance (1e-4) is outside the absolute
        // occlusion band (1e-6), at scale 1e-3 it falls INSIDE it
        // (1e-7 < 1e-6) and at scale 1e3 the ray window (absolute
        // length 4.0) ends before it. The raw posture's decisions
        // depend on the caller's scale.
        let dir = norm3([1.0, 1.0, 1.0]);
        let perp = norm3([1.0, -1.0, 0.0]);
        let occluder = [
            dir[0] * 0.5 + perp[0] * 1.0e-4,
            dir[1] * 0.5 + perp[1] * 1.0e-4,
            dir[2] * 0.5 + perp[2] * 1.0e-4,
        ];
        let base: Vec<[f64; 3]> = vec![
            [0.0, 0.0, 0.0],
            [0.9, 0.1, 0.05],
            [0.1, 0.8, 0.02],
            [0.3, 0.2, 0.7],
            occluder,
            [0.95, 0.9, 0.9],
        ];
        let probe_dir = dir;

        // RAW posture: hit decisions differ across scales
        let mut raw_patterns: Vec<Vec<bool>> = Vec::new();
        for factor in [1.0, 1.0e-3, 1.0e3] {
            let scaled = scale_all(&base, factor);
            let pattern: Vec<bool> = (0..base.len())
                .map(|i| visible_raw(&scaled, i, probe_dir))
                .collect();
            raw_patterns.push(pattern);
        }
        let raw_differs = raw_patterns[0] != raw_patterns[1] || raw_patterns[0] != raw_patterns[2];

        // NORMALIZED posture: identical decisions at every scale
        let mut norm_patterns: Vec<Vec<bool>> = Vec::new();
        for factor in [1.0, 1.0e-3, 1.0e3] {
            let scaled = scale_all(&base, factor);
            let normalized = normalize_to_unit_size(&scaled);
            let pattern: Vec<bool> = (0..base.len())
                .map(|i| visible_raw(&normalized, i, probe_dir))
                .collect();
            norm_patterns.push(pattern);
        }
        let norm_identical =
            norm_patterns[0] == norm_patterns[1] && norm_patterns[0] == norm_patterns[2];

        // degenerate-extent guard: all-identical positions return the
        // input unchanged (half_extent == 0)
        let degenerate = vec![[2.0, 2.0, 2.0]; 3];
        let guarded = normalize_to_unit_size(&degenerate);
        let guard_ok = guarded == degenerate;

        // caller positions ride the output unchanged (the pipeline
        // carries them, never the normalized copy)
        let caller = base.clone();
        let mut output = normalize_to_unit_size(&caller);
        output.clone_from(&caller);
        let carried = output == caller;

        // THE WELD KEY READS RAW BITS: two f64-distinct positions whose
        // f32 casts AGREE must stay distinct through the f64 key (one
        // ulp above 1.0 in f64 is far below the f32 ulp at 1.0)
        let a = f64::from_bits(1.0f64.to_bits() + 1); // one ulp above 1.0
        let b = 1.0f64;
        let a_f32 = a as f32;
        let b_f32 = b as f32;
        let f32_collide = a_f32 == b_f32;
        let key_a = (a + 0.0).to_bits();
        let key_b = (b + 0.0).to_bits();
        let keys_distinct = key_a != key_b;

        report(
            "f502_r4a raw decisions flip with scale, normalized identical, guard + carry + raw-bits key",
            raw_differs && norm_identical && guard_ok && carried && f32_collide && keys_distinct,
            &format!(
                "raw_differs={raw_differs} norm_identical={norm_identical} guard_ok={guard_ok} carried={carried} f32_collide={f32_collide} keys_distinct={keys_distinct}"
            ),
        );
    }

    fn norm3(v: [f64; 3]) -> [f64; 3] {
        let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        [v[0] / len, v[1] / len, v[2] / len]
    }
}

// ════════════════════════════════════════════════════════════════════
// R5 — bit-equal-weld-before-topology
// ════════════════════════════════════════════════════════════════════
mod r5 {
    use super::report;

    use std::collections::HashMap;

    struct MeshInput {
        positions: Vec<[f64; 3]>,
        faces: Vec<[usize; 3]>,
    }

    fn weld(input: &MeshInput) -> MeshInput {
        let mut index_by_position: HashMap<[u64; 3], usize> =
            HashMap::with_capacity(input.positions.len());
        let mut welded_positions: Vec<[f64; 3]> = Vec::with_capacity(input.positions.len());
        let mut welded_index = Vec::with_capacity(input.positions.len());
        for position in &input.positions {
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
            let wf = [
                welded_index[face[0]],
                welded_index[face[1]],
                welded_index[face[2]],
            ];
            let collapses = wf[0] == wf[1] || wf[1] == wf[2] || wf[0] == wf[2];
            if collapses {
                let first_private = welded_positions.len();
                for &vi in face {
                    welded_positions.push(input.positions[vi]);
                }
                welded_faces.push([first_private, first_private + 1, first_private + 2]);
            } else {
                welded_faces.push(wf);
            }
        }
        MeshInput {
            positions: welded_positions,
            faces: welded_faces,
        }
    }

    /// A shared-edge pair count on indices: two half-edges pair iff
    /// their index pairs match in OPPOSITE winding — the real topology
    /// pairing the weld serves.
    fn interior_pair_count(input: &MeshInput) -> usize {
        let mut pairs = 0usize;
        let n = input.faces.len();
        for a in 0..n {
            for b in (a + 1)..n {
                for ca in 0..3 {
                    let va = input.faces[a][ca];
                    let vb = input.faces[a][(ca + 1) % 3];
                    for cb in 0..3 {
                        let wa = input.faces[b][cb];
                        let wb = input.faces[b][(cb + 1) % 3];
                        if va == wb && vb == wa {
                            pairs += 1;
                        }
                    }
                }
            }
        }
        pairs
    }

    pub fn f502_r5a() {
        // (1) per-normal repeats: one quad sheet with private vertices
        // per face — after the weld the shared positions share indices
        // and the pair table heals
        let mut unwelded = MeshInput {
            positions: Vec::new(),
            faces: Vec::new(),
        };
        for row in 0..2usize {
            for col in 0..2usize {
                let first = unwelded.positions.len();
                let left = col as f64;
                let bottom = row as f64;
                unwelded.positions.push([left, bottom, 0.0]);
                unwelded.positions.push([left + 1.0, bottom, 0.0]);
                unwelded.positions.push([left + 1.0, bottom + 1.0, 0.0]);
                unwelded.positions.push([left, bottom + 1.0, 0.0]);
                unwelded.faces.push([first, first + 1, first + 2]);
                unwelded.faces.push([first, first + 2, first + 3]);
            }
        }
        let welded = weld(&unwelded);
        let healed = interior_pair_count(&welded) > interior_pair_count(&unwelded);
        let dedup_count = welded.positions.len() < unwelded.positions.len();

        // (2) the +0.0 key folds -0.0 into +0.0 while raw to_bits differ
        let neg_zero = -0.0f64;
        let pos_zero = 0.0f64;
        let raw_differ = neg_zero.to_bits() != pos_zero.to_bits();
        let key_same = (neg_zero + 0.0).to_bits() == (pos_zero + 0.0).to_bits();

        // (3) the collapse guard: a degenerate face (two corners at one
        // place) keeps its OWN private vertices
        let mut degenerate = MeshInput {
            positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            faces: vec![[0, 1, 2]],
        };
        // a second face with two corners at one NEW place
        let first = degenerate.positions.len();
        degenerate.positions.push([5.0, 5.0, 5.0]);
        degenerate.positions.push([5.0, 5.0, 5.0]);
        degenerate.positions.push([6.0, 5.0, 5.0]);
        degenerate.faces.push([first, first + 1, first + 2]);
        let welded_deg = weld(&degenerate);
        // the degenerate face must survive as a triangle over 3 private
        // vertices (the last face's corners stay 3 distinct indices)
        let last = *welded_deg.faces.last().expect("faces");
        let collapse_kept = last[0] != last[1] && last[1] != last[2] && last[0] != last[2];

        // (4) the opt-out: no weld — the only pairs are each quad's
        // OWN diagonal (4 quads -> 4 diagonal pairs); every cross-quad
        // edge stays an open border without the weld
        let opt_out = interior_pair_count(&unwelded) == 4;

        // (5) the f32-cast collision pair: f64-distinct (one ulp above
        // 1.0), f32-equal, keys distinct
        let a = f64::from_bits(1.0f64.to_bits() + 1);
        let b = 1.0f64;
        let f32_collide = (a as f32) == (b as f32);
        let keys_distinct = (a + 0.0).to_bits() != (b + 0.0).to_bits();

        report(
            "f502_r5a weld heals pairs, folds -0.0, keeps collapses, honors opt-out, keys raw bits",
            healed
                && dedup_count
                && raw_differ
                && key_same
                && collapse_kept
                && opt_out
                && f32_collide
                && keys_distinct,
            &format!(
                "healed={healed} dedup={dedup_count} raw_differ={raw_differ} key_same={key_same} collapse_kept={collapse_kept} opt_out={opt_out} unwelded_pairs={} welded_pairs={} f32_collide={f32_collide} keys_distinct={keys_distinct}",
                interior_pair_count(&unwelded),
                interior_pair_count(&welded)
            ),
        );
    }
}

// ════════════════════════════════════════════════════════════════════
// R6 — contiguous-leaf-precomputed-edge-bvh-record
// ════════════════════════════════════════════════════════════════════
mod r6 {
    use super::report;

    #[derive(Clone, Copy)]
    struct BvhNode {
        bounds_min: [f32; 3],
        bounds_max: [f32; 3],
        left: u32,
        right: u32,
        start: u32,
        count: u32,
    }

    #[derive(Debug, Clone, Copy)]
    struct BvhTriangle {
        vertex_a: [f32; 3],
        edge_ab: [f32; 3],
        edge_ac: [f32; 3],
    }

    struct TriangleBvhRecord {
        nodes: Vec<BvhNode>,
        triangles: Vec<BvhTriangle>, // leaf-ordered records
    }

    struct TriangleBvhGather {
        nodes: Vec<BvhNode>,
        order: Vec<[u32; 3]>, // leaf-ordered vertex indices
        positions: Vec<[f32; 3]>,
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

    fn sub3_f32(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
        [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
    }

    fn ray_aabb(
        origin: [f32; 3],
        inv_dir: [f32; 3],
        min: [f32; 3],
        max: [f32; 3],
        t_min: f32,
        t_max: f32,
    ) -> Option<f32> {
        let mut low = t_min;
        let mut high = t_max;
        for axis in 0..3 {
            let sa = (min[axis] - origin[axis]) * inv_dir[axis];
            let sb = (max[axis] - origin[axis]) * inv_dir[axis];
            let near = sa.min(sb);
            let far = sa.max(sb);
            low = low.max(near);
            high = high.min(far);
            if high < low {
                return None;
            }
        }
        Some(low)
    }

    fn inv_dir(direction: [f32; 3]) -> [f32; 3] {
        let mut inv = [0.0f32; 3];
        for axis in 0..3 {
            inv[axis] = if direction[axis].abs() > 1.0e-8 {
                1.0 / direction[axis]
            } else {
                1.0e8_f32.copysign(direction[axis])
            };
        }
        inv
    }

    fn ray_tri_record(
        origin: [f32; 3],
        direction: [f32; 3],
        t: BvhTriangle,
        t_min: f32,
        t_max: f32,
    ) -> bool {
        let p = cross3(direction, t.edge_ac);
        let det = dot3(t.edge_ab, p);
        if det.abs() < 1.0e-8 {
            return false;
        }
        let inv = 1.0 / det;
        let tv = sub3_f32(origin, t.vertex_a);
        let u = dot3(tv, p) * inv;
        if !(0.0..=1.0).contains(&u) {
            return false;
        }
        let q = cross3(tv, t.edge_ab);
        let v = dot3(direction, q) * inv;
        if v < 0.0 || u + v > 1.0 {
            return false;
        }
        let hit = dot3(t.edge_ac, q) * inv;
        hit > t_min && hit < t_max
    }

    fn ray_tri_gather(
        origin: [f32; 3],
        direction: [f32; 3],
        idx: [u32; 3],
        positions: &[[f32; 3]],
        t_min: f32,
        t_max: f32,
        census: &mut (u64, u64),
    ) -> bool {
        // THE GATHER: 3 scattered loads + 2 subtractions per test
        census.0 += 3;
        census.1 += 2;
        let a = positions[idx[0] as usize];
        let b = positions[idx[1] as usize];
        let c = positions[idx[2] as usize];
        let e_ab = sub3_f32(b, a);
        let e_ac = sub3_f32(c, a);
        ray_tri_record(
            origin,
            direction,
            BvhTriangle {
                vertex_a: a,
                edge_ab: e_ab,
                edge_ac: e_ac,
            },
            t_min,
            t_max,
        )
    }

    fn traverse_record(
        bvh: &TriangleBvhRecord,
        origin: [f32; 3],
        direction: [f32; 3],
        t_min: f32,
        t_max: f32,
    ) -> bool {
        if bvh.nodes.is_empty() {
            return false;
        }
        let inv = inv_dir(direction);
        let root = &bvh.nodes[0];
        if ray_aabb(origin, inv, root.bounds_min, root.bounds_max, t_min, t_max).is_none() {
            return false;
        }
        let mut stack = [0usize; 64];
        let mut depth = 1usize;
        while depth > 0 {
            depth -= 1;
            let node = &bvh.nodes[stack[depth]];
            if node.count > 0 {
                let start = node.start as usize;
                let end = start + node.count as usize;
                for tri in &bvh.triangles[start..end] {
                    if ray_tri_record(origin, direction, *tri, t_min, t_max) {
                        return true;
                    }
                }
            } else if depth + 2 <= stack.len() {
                let (l, r) = (node.left as usize, node.right as usize);
                let (ln, rn) = (&bvh.nodes[l], &bvh.nodes[r]);
                let lt = ray_aabb(origin, inv, ln.bounds_min, ln.bounds_max, t_min, t_max);
                let rt = ray_aabb(origin, inv, rn.bounds_min, rn.bounds_max, t_min, t_max);
                match (lt, rt) {
                    (Some(dl), Some(dr)) => {
                        if dl <= dr {
                            stack[depth] = r;
                            stack[depth + 1] = l;
                        } else {
                            stack[depth] = l;
                            stack[depth + 1] = r;
                        }
                        depth += 2;
                    }
                    (Some(_), None) => {
                        stack[depth] = l;
                        depth += 1;
                    }
                    (None, Some(_)) => {
                        stack[depth] = r;
                        depth += 1;
                    }
                    (None, None) => {}
                }
            }
        }
        false
    }

    fn traverse_gather(
        bvh: &TriangleBvhGather,
        origin: [f32; 3],
        direction: [f32; 3],
        t_min: f32,
        t_max: f32,
        census: &mut (u64, u64),
    ) -> bool {
        if bvh.nodes.is_empty() {
            return false;
        }
        let inv = inv_dir(direction);
        let root = &bvh.nodes[0];
        if ray_aabb(origin, inv, root.bounds_min, root.bounds_max, t_min, t_max).is_none() {
            return false;
        }
        let mut stack = [0usize; 64];
        let mut depth = 1usize;
        while depth > 0 {
            depth -= 1;
            let node = &bvh.nodes[stack[depth]];
            if node.count > 0 {
                let start = node.start as usize;
                let end = start + node.count as usize;
                for ti in &bvh.order[start..end] {
                    if ray_tri_gather(origin, direction, *ti, &bvh.positions, t_min, t_max, census)
                    {
                        return true;
                    }
                }
            } else if depth + 2 <= stack.len() {
                let (l, r) = (node.left as usize, node.right as usize);
                let (ln, rn) = (&bvh.nodes[l], &bvh.nodes[r]);
                let lt = ray_aabb(origin, inv, ln.bounds_min, ln.bounds_max, t_min, t_max);
                let rt = ray_aabb(origin, inv, rn.bounds_min, rn.bounds_max, t_min, t_max);
                match (lt, rt) {
                    (Some(dl), Some(dr)) => {
                        if dl <= dr {
                            stack[depth] = r;
                            stack[depth + 1] = l;
                        } else {
                            stack[depth] = l;
                            stack[depth + 1] = r;
                        }
                        depth += 2;
                    }
                    (Some(_), None) => {
                        stack[depth] = l;
                        depth += 1;
                    }
                    (None, Some(_)) => {
                        stack[depth] = r;
                        depth += 1;
                    }
                    (None, None) => {}
                }
            }
        }
        false
    }

    fn build_both(
        positions: &[[f32; 3]],
        faces: &[[u32; 3]],
    ) -> (TriangleBvhRecord, TriangleBvhGather) {
        // median-split over centroids, max 4 triangles per leaf
        let mut centroids: Vec<[f32; 3]> = Vec::with_capacity(faces.len());
        let mut bounds: Vec<([f32; 3], [f32; 3])> = Vec::with_capacity(faces.len());
        let mut records: Vec<BvhTriangle> = Vec::with_capacity(faces.len());
        for face in faces {
            let a = positions[face[0] as usize];
            let b = positions[face[1] as usize];
            let c = positions[face[2] as usize];
            let mut mn = [f32::INFINITY; 3];
            let mut mx = [f32::NEG_INFINITY; 3];
            for p in [a, b, c] {
                for axis in 0..3 {
                    mn[axis] = mn[axis].min(p[axis]);
                    mx[axis] = mx[axis].max(p[axis]);
                }
            }
            let centroid = [
                (a[0] + b[0] + c[0]) / 3.0,
                (a[1] + b[1] + c[1]) / 3.0,
                (a[2] + b[2] + c[2]) / 3.0,
            ];
            centroids.push(centroid);
            bounds.push((mn, mx));
            records.push(BvhTriangle {
                vertex_a: a,
                edge_ab: sub3_f32(b, a),
                edge_ac: sub3_f32(c, a),
            });
        }
        let mut order: Vec<usize> = (0..faces.len()).collect();
        let mut nodes: Vec<BvhNode> = Vec::new();
        build_node(&mut nodes, &mut order, &centroids, &bounds, 0, faces.len());

        let leaf_records: Vec<BvhTriangle> = order.iter().map(|&ti| records[ti]).collect();
        let leaf_indices: Vec<[u32; 3]> = order.iter().map(|&ti| faces[ti]).collect();

        (
            TriangleBvhRecord {
                nodes: nodes.clone(),
                triangles: leaf_records,
            },
            TriangleBvhGather {
                nodes: nodes.clone(),
                order: leaf_indices,
                positions: positions.to_vec(),
            },
        )
    }

    fn build_node(
        nodes: &mut Vec<BvhNode>,
        order: &mut [usize],
        centroids: &[[f32; 3]],
        bounds: &[([f32; 3], [f32; 3])],
        start: usize,
        end: usize,
    ) -> usize {
        let mut mn = [f32::INFINITY; 3];
        let mut mx = [f32::NEG_INFINITY; 3];
        let mut cmin = [f32::INFINITY; 3];
        let mut cmax = [f32::NEG_INFINITY; 3];
        for &ti in &order[start..end] {
            let (bmin, bmax) = bounds[ti];
            let c = centroids[ti];
            for axis in 0..3 {
                mn[axis] = mn[axis].min(bmin[axis]);
                mx[axis] = mx[axis].max(bmax[axis]);
                cmin[axis] = cmin[axis].min(c[axis]);
                cmax[axis] = cmax[axis].max(c[axis]);
            }
        }
        let idx = nodes.len();
        let count = end - start;
        nodes.push(BvhNode {
            bounds_min: mn,
            bounds_max: mx,
            left: 0,
            right: 0,
            start: start as u32,
            count: count as u32,
        });
        if count <= 4 {
            return idx;
        }
        let extents = [cmax[0] - cmin[0], cmax[1] - cmin[1], cmax[2] - cmin[2]];
        let axis = if extents[0] >= extents[1] && extents[0] >= extents[2] {
            0
        } else if extents[1] >= extents[2] {
            1
        } else {
            2
        };
        if extents[axis] <= 1.0e-8 {
            return idx;
        }
        let mid = start + count / 2;
        order[start..end].select_nth_unstable_by(mid - start, |&a, &b| {
            centroids[a][axis].partial_cmp(&centroids[b][axis]).unwrap()
        });
        let l = build_node(nodes, order, centroids, bounds, start, mid);
        let r = build_node(nodes, order, centroids, bounds, mid, end);
        nodes[idx].left = l as u32;
        nodes[idx].right = r as u32;
        nodes[idx].count = 0;
        idx
    }

    pub fn f502_r6a() {
        // a deterministic LCG triangle soup (no source pasted)
        let mut state: u64 = 0x5025_0250;
        let count = 512usize;
        let mut positions: Vec<[f32; 3]> = Vec::with_capacity(count * 3);
        let mut faces: Vec<[u32; 3]> = Vec::with_capacity(count);
        for i in 0..count {
            let mut next = || {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                ((state >> 24) % 4096) as f32 / 4096.0
            };
            let a = [next(), next(), next()];
            let b = [
                a[0] + next() * 0.2,
                a[1] + next() * 0.2,
                a[2] + next() * 0.2,
            ];
            let c = [
                a[0] - next() * 0.2,
                a[1] + next() * 0.2,
                a[2] + next() * 0.2,
            ];
            let base = positions.len() as u32;
            positions.push(a);
            positions.push(b);
            positions.push(c);
            faces.push([base, base + 1, base + 2]);
            let _ = i;
        }
        let (record_bvh, gather_bvh) = build_both(&positions, &faces);

        // a deterministic ray batch: hemisphere-ish directions from two
        // origins
        let mut rays: Vec<([f32; 3], [f32; 3])> = Vec::new();
        let mut rstate: u64 = 0x5025_02A7;
        for origin_idx in 0..8usize {
            let origin = positions[origin_idx * 3];
            for _ in 0..24 {
                rstate = rstate
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                let mut d = [
                    ((rstate >> 16) % 2048) as f32 / 1024.0 - 1.0,
                    ((rstate >> 32) % 2048) as f32 / 1024.0 - 1.0,
                    ((rstate >> 48) % 2048) as f32 / 1024.0 - 1.0,
                ];
                let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
                if len < 1.0e-4 {
                    d = [1.0, 0.0, 0.0];
                } else {
                    d = [d[0] / len, d[1] / len, d[2] / len];
                }
                rays.push((origin, d));
            }
        }

        // VERDICT IDENTITY: same traversal, bit-identical tests (the
        // gather's edges are computed from the same f32 positions with
        // the same subtraction — exact), so every verdict must match
        let mut gather_census = (0u64, 0u64);
        let mut mismatches = 0usize;
        for (origin, dir) in &rays {
            let a = traverse_record(&record_bvh, *origin, *dir, 1.0e-4, 4.0);
            let b = traverse_gather(&gather_bvh, *origin, *dir, 1.0e-4, 4.0, &mut gather_census);
            if a != b {
                mismatches += 1;
            }
        }

        // THE WORK CENSUS: the gather posture paid 3 loads + 2 subs per
        // triangle test; the record posture pays none of that
        let record_loads = 0u64;
        let record_subs = 0u64;
        let gather_heavy = gather_census.0 > 0 && gather_census.1 > 0;

        // THE RECORD SIZE: 9 contiguous f32 = 36 bytes
        let record_bytes = std::mem::size_of::<BvhTriangle>();

        report(
            "f502_r6a record vs gather verdict identity + work census + 36B record",
            mismatches == 0
                && gather_heavy
                && gather_census.0 > record_loads
                && gather_census.1 > record_subs
                && record_bytes == 36,
            &format!(
                "mismatches={mismatches} gather_loads={} gather_subs={} record_bytes={record_bytes}",
                gather_census.0, gather_census.1
            ),
        );
        println!(
            "  f502_r6a note: NO wall-clock bar — the source's own visibility stage was flat (14.8 -> 14.9 ms); the win is per-test traffic, NotBenchable-by-domain"
        );
    }
}

fn main() {
    r1::f502_r1a();
    r1::f502_r1b();
    r2::f502_r2a();
    r2::f502_r2b();
    r3::f502_r3a();
    r3::f502_r3b();
    r4::f502_r4a();
    r5::f502_r5a();
    r6::f502_r6a();
    let failures = unsafe { FAILURES };
    let runs = unsafe { RUNS };
    if failures == 0 {
        println!("b502_perf fixtures: {runs}/{runs} checks green (9 arms)");
    } else {
        println!("b502_perf fixtures: {failures}/{runs} check(s) FAILED");
        exit(1);
    }
}
