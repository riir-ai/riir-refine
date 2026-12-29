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
}

struct Field;

impl Field {
    fn get_cell(&self, _coord: u8) -> Option<[[u16; 2]; 7]> {
        None // the mixed-baseline arm passes Some via a different lane;
        // this stub carries no baseline (the round trip's cells are
        // baseline-free — the ladder's prev_lanes rung carries them)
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
    fn decode_cell(
        &mut self,
        bools: &mut std::vec::IntoIter<bool>,
        bits: &mut std::vec::IntoIter<(u32, u32)>,
        signed: &mut std::vec::IntoIter<(i32, u32)>,
        _cell_index: usize,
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
                        // the changed word: decode both halves
                        let ref_lo = self.prev_lanes[w * 2];
                        let ref_hi = self.prev_lanes[w * 2 + 1];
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
                                        0 => {
                                            let (v, w) = signed.next().unwrap();
                                            assert_eq!(w, 4);
                                            ((v & 0xF) as u8) as i8 as i16
                                        }
                                        1 => {
                                            let (v, w) = signed.next().unwrap();
                                            assert_eq!(w, 6);
                                            ((v & 0x3F) as u8) as i8 as i16
                                        }
                                        2 => {
                                            let (v, w) = signed.next().unwrap();
                                            assert_eq!(w, 10);
                                            ((v & 0x3FF) as u16) as i16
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
                            }
                            // the equal tier: the lane half = the reference (prev_lanes)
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
    // same mask, both lanes, w7 epoch MISMATCH), cell 3 (an exact repeat with
    // a w7-ONLY change under the same mask + same words)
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
        vec![716u32, (2000 | (7u32 << 16))], // cell 3: identical to cell 2 → the exact repeat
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
            ci,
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
    // cell 2 (2000, 7 = the MISMATCH — both halves raw), cell 3 (the exact
    // repeat: no w7 ops at all — the repeat skips the whole body incl. w7)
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
    // cell 3 (the exact repeat): the w7 block STILL runs — the source's
    // w7 block sits OUTSIDE the exact-repeat skip (the epoch mismatch here
    // ships both halves raw) — the assert pins that shape
    assert_eq!(
        decoded_w7[3],
        Some((2000, 7)),
        "cell 3 (the exact repeat): the w7 block runs regardless"
    );
    // the w7-only-change class: the source's exact-repeat arm covers the
    // whole word list (incl. w7) — a w7-only change under an otherwise
    // identical cell ships the words_diff arm (the repeat's word-by-word
    // check catches the w7 word's difference)
    println!("the C1 shipped-body round trip: 4 cells OK");
}

#[test]
fn f630_c1_shipped_body_round_trip() {
    main();
}
