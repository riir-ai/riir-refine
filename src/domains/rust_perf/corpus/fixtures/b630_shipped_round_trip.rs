// THE SHIPPED-CODE ROUND TRIP — C1's fixed_code extracted verbatim from
// entries_221.rs at the landing commit, compiled with a stub Writer, and
// driven by the fixture. The r3 directive: the round trip tests THE SHIPPED
// SHAPE, never a parallel model.

// FIXED: the baseline-delta codec with cross-cell residual prediction —
// the COMPLETE per-cell wire order (compilable; the fixture drives an
// encode/decode round trip through this shape):
// (a) the mask-repeat bool: the cell's word mask identical to the
//     previous cell's ships ONE bool and skips the mask bits; otherwise
//     ONE bool + the 8 mask bits (the decoder cannot recover the lanes
//     without them);
// (b) the low-word form (mask & 0x7F): the exact-repeat bool — the mask
//     repeated AND every changed word identical to the previous cell's
//     ships ONE bool and skips the ladder; otherwise ONE bool + the
//     four-tier per-lane ladder below. prev_lanes updates on EVERY
//     changed-lane path (equal tier included); only prev_deltas is
//     tier-conditional;
// (c) w7 AFTER, its own epoch form: the high half compares target_epoch
//     (repeat-or-raw-16 on a match); on an epoch MISMATCH both halves
//     ship raw with no repeat bool; the low half repeats-or-ships-raw-16
//     against prev_w7_lo16. No baseline rung, no delta ladder.
// An exact repeat costs 2 bools (mask-repeat + word-repeat, plus w7's
// bits when 0x80 is set); a coherent lane costs 2 bools (the not-equal
// bit + the coherent bit); a change costs 2 bools + the ladder width.
fn write_cell_payloads(
    writer: &mut Writer,
    diffs: &[CellDiff],
    baseline: Option<&Field>,
    target_epoch: u16,
) -> Result<(), Err> {
    let mut prev_mask = 0u8;
    let mut prev_words = [0u32; 7];
    let mut prev_lanes = [0u16; 14];
    let mut prev_deltas = [0i16; 14]; // the source's own init (:751)
    let mut prev_w7_lo16 = 0u16;
    let mut has_prev = false;
    for d in diffs {
        // (a) the mask-repeat bool + the 8 mask bits
        if has_prev && d.word_mask == prev_mask {
            writer.write_bool(true)?;
        } else {
            writer.write_bool(false)?;
            writer.write_bits(u32::from(d.word_mask), 8)?;
        }
        // (b) the low-word form
        let low_mask = d.word_mask & 0x7F;
        if low_mask != 0 {
            let mut exact_repeat = has_prev && d.word_mask == prev_mask;
            if exact_repeat {
                let mut cursor = 0usize;
                for (w, &pw) in prev_words.iter().enumerate() {
                    if low_mask & (1u8 << w) != 0 {
                        if d.words[cursor] != pw {
                            exact_repeat = false;
                            break;
                        }
                        cursor += 1;
                    }
                }
            }
            if exact_repeat {
                writer.write_bool(true)?; // the word-repeat bool
            } else {
                writer.write_bool(false)?;
                let base_words = baseline.and_then(|f| f.get_cell(d.coord));
                let mut cursor = 0usize;
                for (w, pw_slot) in prev_words.iter_mut().enumerate() {
                    if low_mask & (1u8 << w) != 0 {
                        let word = d.words[cursor];
                        cursor += 1;
                        *pw_slot = word;
                        let lo = (word & 0xFFFF) as u16;
                        let hi = (word >> 16) as u16;
                        let ref_lo = base_words.map(|bw| bw[w][0]).unwrap_or(prev_lanes[w * 2]);
                        let ref_hi = base_words
                            .map(|bw| bw[w][1])
                            .unwrap_or(prev_lanes[w * 2 + 1]);
                        // the lo half: equal | coherent | residual
                        if lo == ref_lo {
                            writer.write_bool(false)?; // the equal bit
                        // prev_deltas untouched; prev_lanes STILL updates
                        } else {
                            writer.write_bool(true)?; // the not-equal bit
                            let d1 = lo.wrapping_sub(ref_lo) as i16;
                            if d1 == prev_deltas[w * 2] {
                                writer.write_bool(true)?; // the coherence bit
                            } else {
                                writer.write_bool(false)?;
                                // the width ladder: 2-bit tag + 4/6/10-bit
                                // signed, else raw 16
                                let residual = d1.wrapping_sub(prev_deltas[w * 2]);
                                if (-8..=7).contains(&residual) {
                                    writer.write_bits(0, 2)?;
                                    writer.write_signed_bits(residual as i32, 4)?;
                                } else if (-32..=31).contains(&residual) {
                                    writer.write_bits(1, 2)?;
                                    writer.write_signed_bits(residual as i32, 6)?;
                                } else if (-512..=511).contains(&residual) {
                                    writer.write_bits(2, 2)?;
                                    writer.write_signed_bits(residual as i32, 10)?;
                                } else {
                                    writer.write_bits(3, 2)?;
                                    writer.write_bits(u32::from(residual as u16), 16)?;
                                }
                            }
                            prev_deltas[w * 2] = d1;
                        }
                        prev_lanes[w * 2] = lo; // EVERY changed-lane path updates
                        // the hi half: the same ladder
                        if hi == ref_hi {
                            writer.write_bool(false)?;
                        } else {
                            writer.write_bool(true)?;
                            let d1 = hi.wrapping_sub(ref_hi) as i16;
                            if d1 == prev_deltas[w * 2 + 1] {
                                writer.write_bool(true)?;
                            } else {
                                writer.write_bool(false)?;
                                let residual = d1.wrapping_sub(prev_deltas[w * 2 + 1]);
                                if (-8..=7).contains(&residual) {
                                    writer.write_bits(0, 2)?;
                                    writer.write_signed_bits(residual as i32, 4)?;
                                } else if (-32..=31).contains(&residual) {
                                    writer.write_bits(1, 2)?;
                                    writer.write_signed_bits(residual as i32, 6)?;
                                } else if (-512..=511).contains(&residual) {
                                    writer.write_bits(2, 2)?;
                                    writer.write_signed_bits(residual as i32, 10)?;
                                } else {
                                    writer.write_bits(3, 2)?;
                                    writer.write_bits(u32::from(residual as u16), 16)?;
                                }
                            }
                            prev_deltas[w * 2 + 1] = d1;
                        }
                        prev_lanes[w * 2 + 1] = hi;
                    }
                }
            }
        }
        // (c) w7 AFTER, its own epoch form: the high half vs target_epoch
        // (repeat-or-raw-16); the low half repeat-or-raw-16. On an epoch
        // MISMATCH both halves ship raw with no repeat bool.
        if d.word_mask & 0x80 != 0 {
            let w7 = d.words[low_mask.count_ones() as usize];
            let (lo16, hi16) = ((w7 & 0xFFFF) as u16, (w7 >> 16) as u16);
            if hi16 == target_epoch {
                writer.write_bool(true)?;
                if has_prev && lo16 == prev_w7_lo16 {
                    writer.write_bool(true)?;
                } else {
                    writer.write_bool(false)?;
                    writer.write_bits(u32::from(lo16), 16)?;
                    prev_w7_lo16 = lo16;
                }
            } else {
                writer.write_bool(false)?;
                writer.write_bits(u32::from(lo16), 16)?;
                writer.write_bits(u32::from(hi16), 16)?;
                prev_w7_lo16 = lo16;
            }
        }
        prev_mask = d.word_mask;
        has_prev = true;
    }
    Ok(())
}

// ───── the stub surface the body compiles against ─────

#[derive(Default)]
struct Writer {
    bools: Vec<bool>,
    bits: Vec<(u32, u32)>,   // (value, width)
    signed: Vec<(i32, u32)>, // (value, width)
}

impl Writer {
    fn write_bool(&mut self, b: bool) -> Result<(), Err> {
        self.bools.push(b);
        Ok(())
    }
    fn write_bits(&mut self, v: u32, width: u32) -> Result<(), Err> {
        self.bits.push((v, width));
        Ok(())
    }
    fn write_signed_bits(&mut self, v: i32, width: u32) -> Result<(), Err> {
        // the wire carries the width-truncated two's-complement field
        let mask = if width >= 32 {
            u32::MAX
        } else {
            (1u32 << width) - 1
        };
        self.signed.push(((v as u32 & mask) as i32, width));
        Ok(())
    }
}

#[derive(Clone, Copy)]
struct Err;

struct CellDiff {
    word_mask: u8,
    words: Vec<u32>,
    coord: u8,
}

impl CellDiff {
    fn new(mask: u8, words: Vec<u32>) -> Self {
        Self {
            word_mask: mask,
            words,
            coord: 0,
        }
    }

    // the harness helper: arm the baseline consult for this cell's coord
    fn with_coord(mut self, coord: u8) -> Self {
        self.coord = coord;
        self
    }
}

struct Field {
    cell: Option<(u8, [[u16; 2]; 7])>,
}

impl Field {
    // the ACKED-baseline rung: the baseline field entry the caller arms for
    // one coord (the real protocol: both codec sides hold the acked field)
    fn get_cell(&self, coord: u8) -> Option<[[u16; 2]; 7]> {
        match &self.cell {
            Some((c, t)) if *c == coord => Some(*t),
            _ => None,
        }
    }
}

// the decode: the mirrored walk over the Writer's recorded ops,
// rebuilding the lane halves + the w7 halves
struct Decoder {
    prev_mask: u8,
    prev_lanes: [u16; 14],
    prev_deltas: [i16; 14],
    prev_w7_lo16: u16,
    has_prev: bool,
}

impl Decoder {
    fn new() -> Self {
        Self {
            prev_mask: 0,
            prev_lanes: [0; 14],
            prev_deltas: [0; 14],
            prev_w7_lo16: 0,
            has_prev: false,
        }
    }

    /// decode one cell from the op stream; returns (mask, lanes, w7_lo, w7_hi)
    /// `baseline` mirrors the encoder's ACKED-baseline rung for THIS cell
    /// (the real decoder holds the acked field state)
    fn decode_cell(
        &mut self,
        bools: &mut std::vec::IntoIter<bool>,
        bits: &mut std::vec::IntoIter<(u32, u32)>,
        signed: &mut std::vec::IntoIter<(i32, u32)>,
        baseline: Option<[[u16; 2]; 7]>,
        w7_present: bool,
        target_epoch: u16,
    ) -> (u8, [u16; 14], Option<(u16, u16)>) {
        // (a) the mask: the repeat bool ships ALWAYS (the encoder's shape)
        let mask_repeat = bools.next().unwrap();
        let mask = if self.has_prev && mask_repeat {
            self.prev_mask
        } else {
            let (v, w) = bits.next().unwrap();
            assert_eq!(w, 8, "the mask bits ride at width 8");
            v as u8
        };
        let low_mask = mask & 0x7F;
        let mut lanes = self.prev_lanes;
        // (b) the low-word form
        if low_mask != 0 {
            // the word-repeat bool SHIPS whenever low_mask != 0 (the
            // encoder's exact-repeat arm writes false into the words_diff
            // arm too — the write is unconditional at this level)
            let repeat = bools.next().unwrap();
            if !repeat {
                let mut cursor = 0usize;
                for w in 0..7usize {
                    if low_mask & (1u8 << w) != 0 {
                        // the changed word: decode both halves — the reference
                        // mirrors the encoder's rung (the baseline half when
                        // this cell's baseline landed, else prev_lanes)
                        let ref_lo = baseline
                            .map(|bw| bw[w][0])
                            .unwrap_or(self.prev_lanes[w * 2]);
                        let ref_hi = baseline
                            .map(|bw| bw[w][1])
                            .unwrap_or(self.prev_lanes[w * 2 + 1]);
                        for (half_idx, ref_half) in [(w * 2, ref_lo), (w * 2 + 1, ref_hi)] {
                            // the bool POLARITY (the encoder's): true = NOT-equal,
                            // false = equal (the equal branch ships write_bool(false))
                            let not_equal = bools.next().unwrap();
                            if not_equal {
                                let coherent = bools.next().unwrap();
                                let d1 = if coherent {
                                    self.prev_deltas[half_idx]
                                } else {
                                    // the width ladder: the 2-bit tag from bits,
                                    // then the payload — SIGNED bits for the 4/6/10
                                    // arms, UNSIGNED bits for the raw-16 arm
                                    let (tag, tw) = bits.next().unwrap();
                                    assert_eq!(tw, 2, "the ladder tag rides at width 2");
                                    let residual: i16 = match tag {
                                        // the sign-extension: shift-left then
                                        // arithmetic shift-right back (the reviewer's
                                        // form) — the (v & mask) as i8 casts truncate,
                                        // never sign-extend past 8 bits
                                        0 => {
                                            let (v, w) = signed.next().unwrap();
                                            assert_eq!(w, 4);
                                            ((v << 28) >> 28) as i16
                                        }
                                        1 => {
                                            let (v, w) = signed.next().unwrap();
                                            assert_eq!(w, 6);
                                            ((v << 26) >> 26) as i16
                                        }
                                        2 => {
                                            let (v, w) = signed.next().unwrap();
                                            assert_eq!(w, 10);
                                            ((v << 22) >> 22) as i16
                                        }
                                        _ => {
                                            let (v, w) = bits.next().unwrap();
                                            assert_eq!(w, 16);
                                            (v & 0xFFFF) as u16 as i16
                                        }
                                    };
                                    residual.wrapping_add(self.prev_deltas[half_idx])
                                };
                                lanes[half_idx] = ref_half.wrapping_add(d1 as u16);
                                self.prev_deltas[half_idx] = d1;
                            } else {
                                // the equal tier: the lane half IS the
                                // reference — the baseline half when this
                                // cell's baseline landed, else prev_lanes
                                // (never assume the init carries it: with
                                // the baseline rung the reference is NOT
                                // prev_lanes)
                                lanes[half_idx] = ref_half;
                            }
                        }
                        cursor += 1;
                        let _ = cursor;
                    }
                }
            }
        }
        self.prev_lanes = lanes;
        // (c) w7
        let mut w7 = None;
        if w7_present {
            let epoch_match = bools.next().unwrap();
            if epoch_match {
                let lo_repeat = bools.next().unwrap();
                let lo16 = if lo_repeat {
                    self.prev_w7_lo16
                } else {
                    let (v, w) = bits.next().unwrap();
                    assert_eq!(w, 16);
                    v as u16
                };
                self.prev_w7_lo16 = lo16;
                w7 = Some((lo16, target_epoch));
            } else {
                let (lo_v, lw) = bits.next().unwrap();
                assert_eq!(lw, 16);
                let (hi_v, hw) = bits.next().unwrap();
                assert_eq!(hw, 16);
                let lo16 = lo_v as u16;
                self.prev_w7_lo16 = lo16;
                w7 = Some((lo16, hi_v as u16));
            }
        }
        self.prev_mask = mask;
        self.has_prev = true;
        (mask, lanes, w7)
    }
}

fn main() {
    // THE ROUND TRIP: encode through the shipped body, decode from the stream
    let mut w = Writer::default();
    let target_epoch = 42u16;

    // the stream: cell 0 (lane 0 + w7, epoch match), cell 1 (the mask changes
    // to lane 1 + w7 epoch match, the same lo → the w7 repeat), cell 2 (the
    // same mask, both lanes, w7 epoch MISMATCH), cell 3 (the same mask + the
    // same low words = the low-word EXACT REPEAT, carrying a w7-ONLY change
    // that rides the w7 block — the exact-repeat check covers the low words
    // only, so the w7 change does NOT break the repeat)
    let cells = vec![
        CellDiff::new(0x81, vec![700]),
        CellDiff::new(0x82, vec![708]),
        CellDiff::new(0x82, vec![708, 716]),
        CellDiff::new(0x82, vec![708, 716]),
    ];
    // the w7 words ride at the position after the low words: cell i's words
    // must carry the w7 word when 0x80 is set — the source reads w7 at
    // low_mask.count_ones(): the word list carries low words THEN w7.
    // the word lists: the mask's changed word positions drive the order —
    // [changed low words in mask order..., w7 when 0x80]
    let word_lists = vec![
        vec![700u32, (1000 | (42u32 << 16))], // cell 0: mask 0x81 = word 0 = 700; w7 (lo 1000, hi 42 = the match)
        vec![708u32, (1000 | (42u32 << 16))], // cell 1: mask 0x82 = word 1 = 708; w7 (the same lo → the repeat)
        vec![716u32, (2000 | (7u32 << 16))], // cell 2: mask 0x82 = word 1 = 716; w7 (lo 2000, hi 7 = the MISMATCH)
        vec![716u32, (2500 | (9u32 << 16))], // cell 3: the same mask + the same low word → the low-word exact repeat fires (word-repeat = true); the w7-ONLY change (lo 2500, hi 9) rides the w7 block (the MISMATCH: both halves raw)
    ];
    for (i, (cell, words)) in cells.iter().zip(word_lists.iter()).enumerate() {
        let mut d = CellDiff::new(cell.word_mask, words.clone());
        d.word_mask = cell.word_mask;
        let _ = &mut d;
        // the body's per-cell call: write_cell_payloads takes the WHOLE diff
        // list — the round trip calls it once per cell with a 1-cell list
        // (the state carries across the calls via the caller's locals... the
        // shipped body owns its state per CALL, so the stream encodes as
        // FOUR calls with the state carried by the caller's prev_* — the
        // body's own locals reset per call. THE SOURCE'S SHAPE: one call
        // over the whole diff list. Encode as ONE call over all four cells.)
        let _ = i;
    }
    // ONE call over the whole stream (the source's shape):
    let diffs: Vec<CellDiff> = cells
        .iter()
        .zip(word_lists.iter())
        .map(|(c, w)| CellDiff::new(c.word_mask, w.clone()))
        .collect();
    let _ = write_cell_payloads(&mut w, &diffs, None, target_epoch);

    println!("bits={:?}", w.bits);
    println!("bools={:?}", w.bools);
    // DECODE from the stream
    let mut bools = w.bools.clone().into_iter();
    let mut bits = w.bits.clone().into_iter();
    let mut signed = w.signed.clone().into_iter();
    let mut dec = Decoder::new();
    let w7_present = [true, true, true, true];
    let mut decoded_lanes: Vec<[u16; 14]> = Vec::new();
    let mut decoded_w7: Vec<Option<(u16, u16)>> = Vec::new();
    for ci in 0..4 {
        let (mask, lanes, w7) = dec.decode_cell(
            &mut bools,
            &mut bits,
            &mut signed,
            None,
            w7_present[ci],
            target_epoch,
        );
        decoded_lanes.push(lanes);
        decoded_w7.push(w7);
        let _ = mask;
    }

    // THE ROUND-TRIP ASSERTS (word w's lane halves live at lanes[2w] / [2w+1])
    // cell 0: mask 0x81 = word 0: lo half (lanes[0]) = 700
    assert_eq!(decoded_lanes[0][0], 700, "cell 0 word 0 lo half");
    // cell 1: mask 0x82 = word 1: lo half (lanes[2]) = 708; the mask CHANGED
    assert_eq!(
        decoded_lanes[1][2], 708,
        "cell 1 word 1 lo half (the mask changed)"
    );
    assert_eq!(
        decoded_lanes[1][0], 700,
        "cell 1 word 0 lo half held (the prev_lanes state)"
    );
    // cell 2: word 1 = 716 (the rate cell)
    assert_eq!(decoded_lanes[2][2], 716, "cell 2 word 1 lo half");
    // cell 3 (the exact repeat): the state unchanged
    assert_eq!(
        decoded_lanes[3][2], 716,
        "cell 3 word 1 lo half (the repeat)"
    );
    // w7: cell 0 (1000, 42 = the epoch match), cell 1 (1000 repeated),
    // cell 2 (2000, 7 = the MISMATCH — both halves raw), cell 3 (the w7-only
    // change: the w7 block STILL runs — it sits outside the exact-repeat skip)
    assert_eq!(
        decoded_w7[0],
        Some((1000, 42)),
        "cell 0 w7 (the epoch match)"
    );
    assert_eq!(
        decoded_w7[1],
        Some((1000, 42)),
        "cell 1 w7 (the lo repeated)"
    );
    assert_eq!(
        decoded_w7[2],
        Some((2000, 7)),
        "cell 2 w7 (the epoch MISMATCH: both raw)"
    );
    // cell 3 (the REAL w7-only change): the low-word exact repeat fires
    // (word-repeat = true — the check walks the low_mask positions only) but
    // the w7 block STILL runs and ships the change — the epoch mismatch
    // here ships both halves raw — the assert pins exactly that shape
    assert_eq!(
        decoded_w7[3],
        Some((2500, 9)),
        "cell 3 (the w7-only change rides the low-word exact repeat): the w7 block runs regardless"
    );
    // the w7-only-change class: the exact-repeat check covers ONLY the low
    // words (the word-by-word check walks the low_mask positions; bit 7 /
    // w7 is never in it) — a w7-only change under an otherwise identical
    // cell STILL fires the low-word exact repeat (word-repeat = true), and
    // the w7 block then ships the change in its own form (cell 3's shape)
    println!("the C1 shipped-body round trip: 4 cells OK");
}

#[test]
fn f630_c1_shipped_body_negative_residuals_and_tiers() {
    // THE r4 CELLS (rebuilt to the verdict 9fc8545d's spec — the landed
    // draft's residuals were -64/-320/-270, ALL through the 10-bit arm, and
    // its coherent/baseline cells were punted with a disclosure): the
    // reviewer's three 2-cell rows (cell 0 establishes the running delta,
    // cell 1 moves the half DOWN so the residual goes NEGATIVE), a coherent
    // cell, a non-zero high half, and a Some(baseline) cell through the
    // shipped body — every narrow arm's sign-extension verified per the
    // decoded values + the signed stream's recorded widths.
    let mut w = Writer::default();
    let target_epoch = 42u16;

    // row 1 (the reviewer's): lo half 8 → 13 — d1 5, residual 5 - 8 = -3
    // (the 4-bit arm, NEGATIVE); the same cells carry row 2: hi 28 → 36 —
    // d1 8, residual 8 - 28 = -20 (the 6-bit arm, NEGATIVE) and the
    // non-zero high half
    // row 3: lo half 300 → 310 — d1 10, residual 10 - 300 = -290 (the
    // 10-bit arm, NEGATIVE)
    // the coherence cell: lo 320 — d1 10 == the running delta 10 (one bool,
    // no ladder)
    // the baseline cell: word 0 = (20 | 40<<16) against the ACKED baseline
    // [20, 40] — both halves EQUAL THEIR BASELINE REFS (one bool each; the
    // prev_lanes hold 13/36, so without the rung each half would ride the
    // not-equal + ladder shape instead)
    let diffs = vec![
        CellDiff::new(0x01, vec![8 | (28 << 16)]), // S1a: establishes word 0 (lo res 8, hi res 28 — both 6-bit)
        CellDiff::new(0x01, vec![13 | (36 << 16)]), // S1b: rows 1+2 (res -3, 4-bit / res -20, 6-bit) + the non-zero hi
        CellDiff::new(0x02, vec![300]), // S2a: establishes word 1 (res 300, the 10-bit arm)
        CellDiff::new(0x02, vec![310]), // S2b: row 3 (res -290, the 10-bit arm)
        CellDiff::new(0x02, vec![320]), // S2c: the COHERENCE tier (d1 10 == 10)
        CellDiff::new(0x01, vec![20 | (40 << 16)]).with_coord(1), // S3: the BASELINE rung (equal via the baseline)
        CellDiff::new(0x01, vec![20 | (40 << 16)]).with_coord(1), // D: the exact repeat
        CellDiff::new(0x01, vec![20 | (44 << 16)]).with_coord(1), // E: lo equal vs prev_lanes; hi res -4 (the 4-bit arm)
    ];
    // the ACKED baseline the body consults for the coord-1 cells (S3/D/E);
    // the harness decoder mirrors the same rung for those cells
    let baseline_table: [[u16; 2]; 7] = {
        let mut t = [[0u16; 2]; 7];
        t[0] = [20, 40];
        t
    };
    let field = Field {
        cell: Some((1, baseline_table)),
    };
    let _ = write_cell_payloads(&mut w, &diffs, Some(&field), target_epoch);
    // the ladder arms the stream actually rode (the recorded widths pin
    // them — the reviewer's rows land exactly where their magnitudes name)
    let widths: Vec<u32> = w.signed.iter().map(|(_, wd)| *wd).collect();
    assert_eq!(
        widths,
        vec![6, 6, 4, 6, 10, 10, 4],
        "the arms: S1a lo/hi 6-bit, row 1 4-bit, row 2 6-bit, S2a/S2b 10-bit, E hi 4-bit"
    );

    // DECODE — the coord-1 cells (S3/D/E) carry the same ACKED baseline the
    // encoder consulted (the real decoder holds the acked field state)
    let coords = [0u8, 0, 0, 0, 0, 1, 1, 1];
    let mut bools = w.bools.clone().into_iter();
    let mut bits = w.bits.clone().into_iter();
    let mut signed = w.signed.clone().into_iter();
    let mut dec = Decoder::new();
    let mut decoded: Vec<[u16; 14]> = Vec::new();
    for ci in 0..8 {
        let base = if coords[ci] == 1 {
            Some(baseline_table)
        } else {
            None
        };
        let (_mask, lanes, _w7) = dec.decode_cell(
            &mut bools,
            &mut bits,
            &mut signed,
            base,
            false,
            target_epoch,
        );
        decoded.push(lanes);
    }
    // the stream must be fully consumed (no desync)
    assert!(bools.next().is_none(), "the bools stream fully consumed");
    assert!(bits.next().is_none(), "the bits stream fully consumed");
    assert!(signed.next().is_none(), "the signed stream fully consumed");

    // THE ASSERTS (word w's lane halves live at lanes[2w] / [2w+1])
    // S1a: word 0 established (lo 8, hi 28)
    assert_eq!(decoded[0][0], 8, "S1a lo 8 (the establishing cell)");
    assert_eq!(decoded[0][1], 28, "S1a hi 28");
    // S1b: rows 1+2 + the non-zero high half
    assert_eq!(
        decoded[1][0], 13,
        "row 1: lo 8→13, residual 5-8 = -3 through the 4-bit arm (sign-extended)"
    );
    assert_eq!(
        decoded[1][1], 36,
        "row 2: hi 28→36, residual 8-28 = -20 through the 6-bit arm (sign-extended); the non-zero high half"
    );
    // S2a: word 1 established
    assert_eq!(
        decoded[2][2], 300,
        "S2a word 1 lo 300 (residual 300, the 10-bit arm)"
    );
    // S2b: row 3
    assert_eq!(
        decoded[3][2], 310,
        "row 3: lo 300→310, residual 10-300 = -290 through the 10-bit arm (sign-extended)"
    );
    // S2c: the coherence tier
    assert_eq!(
        decoded[4][2], 320,
        "the coherence tier: d1 10 == the running delta 10 — one bool, no ladder"
    );
    // S3: the baseline rung — both halves equal their BASELINE refs (the
    // prev_lanes held 13/36, so a prev_lanes-referenced decode reads 13/36
    // and fails these)
    assert_eq!(
        decoded[5][0], 20,
        "the baseline rung: lo 20 equal via the BASELINE ref (prev_lanes held 13)"
    );
    assert_eq!(
        decoded[5][1], 40,
        "the baseline rung: hi 40 equal via the BASELINE ref (prev_lanes held 36)"
    );
    // D: the exact repeat — the state unchanged
    assert_eq!(decoded[6][0], 20, "D the exact repeat holds lo");
    assert_eq!(decoded[6][1], 40, "D the exact repeat holds hi");
    // E: lo equal (the baseline ref == prev_lanes here, both 20); hi d1 4,
    // residual -4 (the 4-bit arm)
    assert_eq!(decoded[7][0], 20, "E lo 20 (the equal tier)");
    assert_eq!(
        decoded[7][1], 44,
        "E hi 44 (d1 4, residual 4-8 = -4 through the 4-bit arm, sign-extended)"
    );
}

#[test]
fn f630_c1_shipped_body_round_trip() {
    main();
}
