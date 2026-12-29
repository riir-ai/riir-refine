//! Entries slice — Batch 630 (2026-12-29): the xirtus wave-2 POOL tranche 2 —
//! the foreplay-net io/netcode family seed (`rust_perf` half) (Plan 635 T6
//! pool clause / Research 639 wave-2 addendum the controlling record — gate
//! session `0ffc63e0` r2 AGREE; ledger `.issues/314` §"Wave-2 pool + faces").
//! Lease: plan 635 (the Claimed line after the 629 fold), zed-d6e9c056@4090
//! epoch 1798500842.
//! Sources: Foreplay @ `2df00741a6de` (the per-crate split — the mined crate
//! `foreplay-net` is **MPL-2.0**, verified in its Cargo.toml at the pin; T0
//! extraction: the repo carries `docs/trajectories/` paths with `:` in the
//! filenames — invalid on Windows, so every tree operation (checkout,
//! archive, sparse-checkout) refuses; the anchors were extracted per-file
//! via `git show <pin>:<path>`, which bypasses the tree scan). THREE rules —
//! the corpus's FIRST io/netcode family (the research verdict: "first member
//! of a new `rust_perf` io/netcode family seed"). The tranche's other two
//! candidates (genny N5 rate-derived substeps + foreplay-physics N1 AVBD
//! adaptive-penalty dual ascent) are STAGED WITH T0 RECEIPTS — both anchors
//! byte-verified at the pin (gait.rs:310-320 `settles` — the verbatim law
//! "A long step is taken in short ones: in one piece it would swing wider
//! each time, in a small animal already at 60 steps a second", the
//! `parts = (w * dt / 0.3).ceil().clamp(1.0, 64.0)` rate-derived count; the
//! free fn has THREE call sites (:1277, :1379, :1453) beside the same-named
//! method (:1372) — the research row's "3 instances" and its ":302-315" cite
//! both corrected at T0/r1; avbd.rs:2132-2160 the `lambda += penalty * err` +
//! `penalty * beta.min(k_max)` dual-ascent escalation with the residual-shrink
//! skip — both zero-owner at landing HEAD), never a silent skip — they ride
//! the next pool tranche. All three rules here `NotBenchable`-by-domain
//! (wire-byte and set-delta decisions the validator prices neither; the
//! Batch-136 annotation class) — the fixture arms model each law's DECISION,
//! derived from the CALLED HELPER'S BODY (the r1 lesson: the first draft's
//! fixtures modeled the author's assumptions and could not catch the codec's
//! real wire form). Dedup greps at landing HEAD (`rust_perf` 800 +
//! `kernel_opt` 1303, hits READ): zigzag/baseline-delta/cross-cell = zero
//! owners (the hits are GDN state-rollback and quantization-horizon laws —
//! different domains entirely); bitset/set-delta interest = zero owners
//! (`gpu_04`'s hit is a sign-matrix packing mention); quantized change gate =
//! zero owners (the hits are quantize-staging mechanics); substep/rate-
//! derived = zero owners (`entries_177`'s hit is the `ingest_prefill_substep`
//! API name — different sense); dual-ascent/adaptive-penalty/AVBD = ZERO hits
//! corpus-wide. Fixture preflight:
//! `corpus/fixtures/b630_perf_fixtures.rs`, debug AND -O, zero warnings.
//! r1 REVISE (verdict session `2162dfe7`): C1's residual codec re-anchored on
//! `write_signed_delta` (the 2-bit tag + 4/6/10-bit signed or raw-16 payload
//! — NOT the zigzag; `write_zigzag_i32` serves only coordinates/chunks), the
//! first tier (word == reference ships one bool, the running delta untouched)
//! restored, the bool-cost arithmetic corrected (a coherent lane = 2 bools;
//! an exact repeat = 2 bools; the 14 lanes are u16 HALVES of 7 words; w7 has
//! its own repeat-or-raw-16 form with no baseline rung), the exact-repeat
//! path IMPLEMENTED in `fixed_code`; C3's quantizer corrected (out-of-range
//! CLAMPS via the ratio clamp — only non-finite refuses; quats also refuse
//! near-zero length), the gate named against `baseline.last_sent`; C2's
//! hazard restated (the next update REPORTS the false stayed and suppresses
//! the new occupant's entered — it does not self-heal; the remedies named)
//! and its memory shape corrected (only `prev_bits` is per observer; the
//! rest is shared scratch consumed before the next observer's update; the
//! ops are AND and AND-NOT).

use crate::domains::rust_perf::PerfRule;

/// Data table, not logic - grows with distillation batches.
#[allow(clippy::too_many_lines)]
pub(super) fn entries() -> Vec<PerfRule> {
    vec![
        baseline_delta_cross_cell_residual_prediction(),
        bitset_word_parallel_set_delta_interest(),
        quantized_grid_change_gate(),
    ]
}

/// C1 — the baseline-delta codec with cross-cell residual prediction
/// (foreplay-net `write_cell_word_payloads`).
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
fn baseline_delta_cross_cell_residual_prediction() -> PerfRule {
    PerfRule {
        rule_id: "baseline-delta-cross-cell-residual-prediction".to_string(),
        name: "a per-cell field sync that ships every cell's words raw pays the full word width per cell every frame — encode each 16-bit lane half as the delta against its ACKED baseline half (falling back to the previous cell's lane state in the same frame when no baseline has landed), carry a per-lane running delta so a lane whose delta repeats the previous cell's ships ONE coherence bool, a lane equal to its reference ships one equal bool with the running delta untouched, and a real change ships the second-order residual through a 2-bit-tagged width-ladder (4/6/10-bit signed, else raw 16)".to_string(),
        category: "allocation".to_string(),
        buggy_code: r#"// NAIVE: every cell's changed words ship at FULL width every frame —
// a 7-word field (14 u16 lane halves) costs 16 bits per changed half
// per cell, and a coherent field (neighbouring cells drifting the same
// direction) pays the same as an incoherent one: the wire cannot tell
// "more of the same" from "something new".
fn write_cell_payloads(writer: &mut Writer, diffs: &[CellDiff]) -> Result<(), Err> {
    for d in diffs {
        for w in d.changed_words() {
            writer.write_bits(w.value, 32)?; // full width, every cell, every frame
        }
    }
    Ok(())
}
"#
        .to_string(),
        fixed_code: r#"// FIXED: the baseline-delta codec with cross-cell residual prediction —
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
                        let ref_lo = base_words
                            .map(|bw| bw[w][0])
                            .unwrap_or(prev_lanes[w * 2]);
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
"#
        .to_string(),
        context_notes: Some("Grade B− — NotBenchable-by-domain (the validator prices neither a wire-byte axis nor a codec round-trip on a foreign netcode; the decision content is the REFERENCE-LADDER + COHERENCE-BIT encoding law). ⛔ THE LAW (crates/foreplay-net/src/causal_delta_sync.rs:743-876 `write_cell_word_payloads`, byte-verified at the pin 2df00741a6de via per-file extraction — the repo's docs/trajectories paths carry `:` and refuse every Windows tree operation, the extraction method disclosed). THE FIELD SHAPE: 7 words per cell, each word splitting into TWO 16-bit lane halves — 14 lanes total (the per-lane arrays are u16/i16 halves, never u32 words). THE REFERENCE LADDER (the load-bearing half, byte-verified): `let ref_lo = base_words.map(|bw| (bw[w] & 0xFFFF) as u16).unwrap_or(prev_lanes[w * 2]);` — the reference for each changed half is the ACKED BASELINE half when the baseline field has landed for this cell, ELSE the per-lane `prev_lanes` state — and THE GATE r1 CORRECTION IS THE LAW: `prev_lanes`/`prev_deltas` are declared BEFORE the diffs loop and persist across it, so the no-baseline fallback is the PREVIOUS CELL in the same frame, never the previous tick — 'temporal inertia'/'velocity continuity' framings are STRICKEN (the gate's own rename). THE FOUR TIERS per changed half, IN ORDER (r1: the first draft dropped tier 1 — an unchanged lane then cost a residual AND lost its anchor): (0) THE EXACT-REPEAT FORM — the mask-repeat bool FIRST (the mask identical to the previous cell's ships one bool and skips the 8 mask bits; otherwise one bool + the 8 mask bits — the decoder cannot recover the lanes without them), then the word-repeat check (`let mut exact_repeat = has_prev_cell && d.word_mask == prev_word_mask;` + the word-by-word check) ships its own bool when the words also match; (1) THE EQUAL TIER — `if lo == ref_lo { write_bool(false) }`: the half equals its reference, ONE bool, and the running delta is LEFT UNTOUCHED (the anchor survives — the source skips the delta computation entirely for this half); (2) THE COHERENCE TIER — `if d1 == prev_deltas[lo_idx] { write_bool(true) }`: the half's first-order delta EQUALS the previous cell's delta of the same lane, ONE bool; (3) THE RESIDUAL TIER — `write_signed_delta(writer, d1.wrapping_sub(prev_deltas[lo_idx]))` and `prev_deltas[lo_idx] = d1` absorbs it. THE RESIDUAL CODEC IS NOT ZIGZAG (r1: the first draft named zigzag — the research row's paired :1061-1071 anchor seeded the error; `write_zigzag_i32` serves only coordinates/chunk deltas): `write_signed_delta` (causal_delta_sync.rs:1008-1020) is a 2-BIT-TAGGED WIDTH LADDER — 4-bit signed for −8..7, 6-bit for −32..31, 10-bit for −512..511, else RAW 16 bits — and 'compact to one byte' was wrong twice (the ladder's cheapest arm is 6 bits; even `write_compact_u32` costs at least 10). THE BOOL-COST ARITHMETIC (r1): a coherent lane costs 2 bools (the not-equal bit, then the coherent bit); a change costs 2 bools + the ladder width; an EXACT REPEAT costs 2 bools (the mask-repeat + the word-repeat — r1 said 1, wrong: the mask-repeat bool always ships) plus the 8 mask bits whenever the mask differs; w7 (the 8th word, the epoch word) is written AFTER the low-word form (never inside it) with its own form: the high half compares `target_epoch` (on a match: repeat-or-raw-16; on a MISMATCH both halves ship raw with no repeat bool), the low half repeats-or-ships-raw-16 against `prev_w7_lo16` — no baseline rung, no delta ladder. WHY CROSS-CELL (not temporal): neighbouring cells of a spatially coherent field drift the same direction in the same frame — the per-cell delta is nearly constant ACROSS cells, so the coherence tier fires; a per-tick reference would encode each cell's own drift, which is nowhere near as compressible. THE REGIME: per-cell/per-entity field sync over a spatially coherent grid (world-state replication, tile fields, chunk diffs). ANTI-REGIMES: incoherent cells (the residuals cost more than raw halves — the author's inference, marked: no in-source anti-regime prose was found at the pin); cells with no baseline AND no predecessor (the ladder has no rung — ship raw); high-entropy fields (the coherence tier never fires and the not-equal bools are pure overhead). THE DECODER SYMMETRY: `read_cell_word_payloads` mirrors the ladder bit-for-bit — the codec's correctness is the paired-walk, and a change to either side without the other is a silent corruption. DEDUP (greps at landing HEAD, hits READ): zero owners — the first member of a new io/netcode family (the research verdict); the hits are GDN state-rollback laws (gpu_08's delta-rule recurrences — a different domain entirely), quantization-horizon gates (gpu_08's lossy-offload boundary — a different axis), and incidental word matches. THE FAMILY SEED: C2 (the bitset interest) and C3 (the quantized gate) are the siblings landed this batch. FIXTURES ORIGINAL, DERIVED FROM THE CALLED HELPER'S BODY (r1: the first draft's fixtures modeled the author's assumptions — the width-ladder and the tiers were inferred, not read; the r2 models re-derive from `write_signed_delta`'s body and the four-tier order) (f630_c1: the coherence arm [a linear-ramp field across cells: TWO seed cells establish the running delta, then the coherence tier fires per lane], the equal-tier arm [a lane equal to its reference ships one bool and the running delta survives — the next coherent lane still fires], the ladder arm [residuals land in the 4/6/10/16 arms per magnitude, the tags read back], the exact-repeat arm [same mask + same words = the mask-repeat + word-repeat bools, detected by the codec not passed in], the shipped-body round-trip arm [the extracted fixed_code compiled with a stub Writer, a 4-cell stream with a mask change + an epoch match + an epoch mismatch + an exact-repeat-with-w7 decoded to the source field], the divergence arm [a direction flip costs one residual + one re-anchor before the coherence resumes]). CITE: xirtus/Foreplay @ 2df00741a6de -- crates/foreplay-net/src/causal_delta_sync.rs:743-876 (the codec ladder) + :1008-1020 (`write_signed_delta`, the width ladder) — r1 correction: the residual codec is the ladder, never the zigzag (zigzag serves coordinates/chunks only), MPL-2.0. Batch 630 r1 REVISE (verdict 2162dfe7: the codec name, the dropped first tier, the bit costs, the lane shape, and the fixture model all corrected). Batch 630 / Plan 635 T6 pool clause / Research 639 wave-2 addendum.".to_string()),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}

/// C2 — the bitset word-parallel set-delta interest (foreplay-net relay).
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
fn bitset_word_parallel_set_delta_interest() -> PerfRule {
    PerfRule {
        rule_id: "bitset-word-parallel-set-delta-interest".to_string(),
        name: "an observer's visibility delta computed with per-entity set operations (a BTreeSet difference-intersection-difference per observer per frame, three owning Vecs out) allocates and walks a tree per set op — fill ONE shared curr bitset from the spatial-hash walk, derive entered = curr & !prev, stayed = curr & prev, exited = prev & !curr word-parallel into shared scratch (AND and AND-NOT, no other ops), commit curr into the observer's OWN prev_bits slice, and hand the consumer a borrowed zero-alloc view of the scratch — with the two oracle hazards carried: the raw-index-vs-NodeId mapping is the consumer's job, and a removed-and-reused slot's stale prev bit makes the next update REPORT the new occupant as stayed (suppressing its entered) until it leaves".to_string(),
        category: "allocation".to_string(),
        buggy_code: r#"// NAIVE (an illustrative form — the source itself borrows prev through
// entry().or_default() and never clones): the visibility delta computed
// with ALLOCATING SET OPS per
// observer per frame — the reference form: one BTreeSet rebuilt per
// observer plus three fresh Vecs for entered/stayed/exited, every set
// op walking the tree and every returned row owning its allocation.
fn visibility_delta(&mut self, peer: PeerId) -> Delta {
    let current: BTreeSet<NodeId> = self.query_visible(peer); // rebuilt per frame
    let prev = self.prev.get(&peer).cloned().unwrap_or_default();
    let entered: Vec<NodeId> = current.difference(&prev).copied().collect();
    let stayed: Vec<NodeId> = current.intersection(&prev).copied().collect();
    let exited: Vec<NodeId> = prev.difference(&current).copied().collect();
    self.prev.insert(peer, current);
    Delta { entered, stayed, exited } // three owned Vecs, per observer, per frame
}
"#
        .to_string(),
        fixed_code: r#"// FIXED: the word-parallel bitset form. ONLY prev_bits is per observer
// (players * word_count); curr/entered/stayed/exited are SHARED SCRATCH —
// each view must be consumed before the next observer's update. Curr
// fills from the spatial-hash walk (the bit keyed on the entity's RAW
// SLOT INDEX); the three delta words are AND and AND-NOT; the consumer
// reads the borrowed view.
// THE HAZARDS ARE THE CONTRACT (both verified in-source):
// 1. the bitset keys on the entity's raw slot index — the consumer's
//    own state keys on NodeId; the mapping is the consumer's job, and
//    a consumer that treats the bit index as a NodeId reads the WRONG
//    entity (the oracle mismatch);
// 2. remove_entity does NOT clear the removed slot's bit in any
//    observer's prev_bits — the next update_observer REPORTS the
//    freed-and-reused slot as STAYED (curr & prev both set), which
//    SUPPRESSES the new occupant's entered: the consumer misses the
//    spawn entirely while the new occupant stays visible — the state
//    does NOT self-heal until the occupant leaves (its exit fires once
//    the real prev is rebuilt). Remedies: clear the bit across all
//    observers on removal, generation-tag the slots, or defer slot
//    reuse until every observer has updated.
fn update_observer(&mut self, player: usize, pos: [f32; 3]) -> DeltaView<'_> {
    self.curr_bits.fill(0);
    // ... the spatial-hash walk over the view-distance chunks: for each
    //     entity in range: self.curr_bits[idx >> 6] |= 1u64 << (idx & 63)
    let base = player * self.word_count;
    for w in 0..self.word_count {
        let curr = self.curr_bits[w];
        let prev = self.prev_bits[base + w];
        self.entered_bits[w] = curr & !prev;
        self.stayed_bits[w] = curr & prev;
        self.exited_bits[w] = prev & !curr;
        self.prev_bits[base + w] = curr;
    }
    DeltaView { // borrowed: zero heap allocations, per observer, per frame
        entered: &self.entered_bits,
        stayed: &self.stayed_bits,
        exited: &self.exited_bits,
    }
}
"#
        .to_string(),
        context_notes: Some("Grade B− — NotBenchable-by-domain (the validator prices neither an observer-count allocation axis nor a set-op walk on a foreign relay; the decision content is the WORD-PARALLEL SET-DELTA law + the two oracle hazards, both verified in-source). ⛔ THE LAW (crates/foreplay-net/src/relay.rs:903-975 `update_observer` + the delta view :536-560, byte-verified at the pin 2df00741a6de): the visibility delta is THREE WORD-PARALLEL BITWISE OPS — `self.entered_bits[w] = curr & !prev; self.stayed_bits[w] = curr & prev; self.exited_bits[w] = prev & !curr; self.prev_bits[base + w] = curr;` (relay.rs:955-959) — AND and AND-NOT only, no OR/XOR anywhere (r1: the first draft's name said AND/OR/XOR — wrong). THE MEMORY SHAPE (r1: the first draft said 'one bitset triple per observer' — WRONG): ONLY `prev_bits` is per observer (`prev_bits: Vec<u64>` sized `players * word_count`, :749); `curr_bits`/`entered_bits`/`stayed_bits`/`exited_bits` are SHARED SCRATCH — the borrowed view must be consumed BEFORE the next observer's `update_observer` call overwrites it (the source's own doc: 'Borrowed zero-allocation visibility delta', :536 — the borrow lifetime is exactly this constraint). THE CURR FILL: the spatial-hash walk (the intrusive chains — cell_heads/entity_next, the pre-allocated grid the struct declares 'Pre-allocated intrusive spatial hash grid') sets bits by the entity's RAW SLOT INDEX (`self.curr_bits[idx >> 6] |= 1u64 << (idx & 63)`). THE REFERENCE FORM (what this replaces): the per-set build at :457-482 (an illustrative naive form — the source itself borrows prev through `entry().or_default()` and never clones) — `let entered: Vec<NodeId> = current.difference(prev).copied().collect();` ×3 — the research's alloc census: ONE set + three Vecs PER OBSERVER PER FRAME. THE HAZARDS ARE THE CONTRACT (the gate's r1 notes, both verified; r1 restated the second — the first draft's 'until the next update overwrites it' was BACKWARDS): (1) THE ORACLE MISMATCH — the bitset keys on the raw slot index, the consumer-facing rows on NodeId; a consumer keying its own per-entity state by NodeId while reading the bit index reads the WRONG entity — the mapping layer is the consumer's job and the rule names it; (2) THE SLOT-REUSE FALSE-STAYED — `remove_entity` (:881-889) unlinks the entity and flips `entity_active` but does NOT clear the slot's bit in any observer's `prev_bits` (only `clear_observer`, the per-OBSERVER disconnect path, clears — :893-899); on the next `update_observer` after a removal-AND-reuse WITHOUT an intervening empty frame, the new occupant's bit lands in curr AND the stale bit sits in prev → the delta REPORTS the new occupant as STAYED (`curr & prev` both set) → its ENTERED never fires → THE CONSUMER MISSES THE SPAWN while the occupant stays visible — the state does NOT self-heal (it corrects only when the occupant leaves, its exit firing once against the rebuilt prev); the named remedies: clear the bit across all observers on removal, generation-tag the slots, or defer slot reuse until every observer has updated — the fixture's slot-reuse arm pins the missed-spawn shape. WHY WORD-PARALLEL: the three set relations are ONE pass of AND/AND-NOT over u64 words — 64 entities per op vs a tree-walk per entity; the per-observer state is ONE prev slice (warm), and the borrow means the consumer's iteration is allocation-free too. THE REGIME: per-observer visibility/interest deltas over large entity populations with chunked spatial locality (AOI replication, subscription lattices, presence sets), single-threaded per-frame consumption (the shared scratch demands it). ANTI-REGIMES: concurrent multi-observer updates (the shared scratch serializes them — per-observer scratch would be the price); tiny entity counts (the bitset's fixed word_count per observer costs more than a 3-element set — the crossover is ~the word width); consumers that need the rows SORTED (the bitset yields index order — a NodeId-sorted consumer pays a sort the set form gave free); sparse populations over a huge index space (the word_count scales with max_entities, not visible count). DEDUP (greps at landing HEAD, hits READ): zero owners — the corpus's set-delta surface was EMPTY; gpu_04's bitset mention is a sign-matrix packing note (different axis); the AOI/interest family (riir-ai's aoi lanes) is a CONSUMER class, never a corpus rule. FIXTURES ORIGINAL, DERIVED FROM THE CALLED HELPER'S BODY (f630_c2: the delta-identity arm [the three relations exact over a curr/prev pair], the slot-reuse arm [remove + reuse WITHOUT an empty frame → the next update reports STAYED and the entered row is EMPTY — the missed spawn pinned], the oracle arm [the raw-index vs NodeId mapping typed], the zero-alloc arm [the borrowed view: no heap op per frame, the shared scratch consumed before the next observer]). CITE: xirtus/Foreplay @ 2df00741a6de -- crates/foreplay-net/src/relay.rs:903-975 (update_observer: the walk + the three ops + the prev commit) + :536-560 (the borrowed delta view + the identity doc) + :881-889 (remove_entity — the no-clear hazard) + :893-899 (clear_observer — the per-observer clear that IS implemented) + :749 (the per-observer prev sizing), MPL-2.0. Batch 630 r1 REVISE (verdict 2162dfe7: the hazard direction, the memory shape, and the op set corrected). Batch 630 / Plan 635 T6 pool clause / Research 639 wave-2 addendum.".to_string()),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}

/// C3 — the quantized-grid change gate (`foreplay-net` `godot_multiplayer`).
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
fn quantized_grid_change_gate() -> PerfRule {
    PerfRule {
        rule_id: "quantized-grid-change-gate".to_string(),
        name: "a replication change-gate that compares source values in the full-precision domain sends updates for changes the wire cannot represent and suppresses ones it can — compare both sides AGAINST THE BASELINE LAST SENT (not the previous tick) after quantizing to the wire's own grid (the same min/max/bits quantize_to_u32 per property, per axis for vectors, per pack form for quats; out-of-range input CLAMPS to the end codes, only non-finite refuses), so a delta that quantizes to the same code is not a change and a real change is never suppressed by a tolerance that outlives the grid".to_string(),
        category: "complexity".to_string(),
        buggy_code: r#"// NAIVE: the replication gate compares the SOURCE values with a
// full-precision epsilon — a f64 tolerance decides what ships. Two
// failures: (1) values that differ INSIDE the tolerance but quantize to
// DIFFERENT wire codes ship nothing while the wire would have moved
// (a suppressed real change — the client snaps later); (2) values that
// differ outside the tolerance but quantize to the SAME code ship
// updates the decoder cannot distinguish (wasted wire).
fn property_changed(a: &Value, b: &Value, eps: f64) -> bool {
    (a.as_f64() - b.as_f64()).abs() > eps // the tolerance decides, not the wire
}
"#
        .to_string(),
        fixed_code: r#"// FIXED: the gate compares IN THE WIRE'S DOMAIN, against the baseline
// last sent. Quantize both sides to the property's own grid (min/max/bits
// per property, per axis for vectors, per pack form for quats) and compare
// the CODES. Out-of-range input CLAMPS to the end codes (the ratio clamps
// to [0,1] — the source's own quantize_to_u32); only non-finite refuses
// (None). A delta that quantizes to the same code is not a change; a code
// change is a real change, whatever the f64 epsilon says.
fn quantized_values_equal(quant: Quant, a: &Value, b: &Value) -> bool {
    match (quant, a, b) {
        (Quant::Float { min, max, bits }, Value::F64(fa), Value::F64(fb)) => {
            quantize_to_u32(*fa, min, max, bits).ok() == quantize_to_u32(*fb, min, max, bits).ok()
        }
        (Quant::Vec3 { min, max, bits_per_axis }, Value::Vec3(va), Value::Vec3(vb)) => {
            (0..3).all(|i| {
                quantize_to_u32(va[i].into(), min[i], max[i], bits_per_axis).ok()
                    == quantize_to_u32(vb[i].into(), min[i], max[i], bits_per_axis).ok()
            })
        }
        (Quant::Smallest3Quat48, Value::Quat(qa), Value::Quat(qb)) => {
            pack_quat_smallest_three_48(*qa).ok() == pack_quat_smallest_three_48(*qb).ok()
        }
        _ => a == b,
    }
}
// ... called against baseline.last_sent per property — NOT the previous
// tick's value: comparing against the previous tick lets slow drift go
// unsent forever (each frame's delta is inside the grid, but the
// accumulated drift from the last-SENT value is a real client error).
"#
        .to_string(),
        context_notes: Some("Grade C+ — NotBenchable-by-domain, suggestion-only decision content (the validator prices neither a wire-suppression axis nor a replication gate on a foreign netcode; the research verdict's own grade, carried). ⛔ THE LAW (crates/foreplay-net/src/godot_multiplayer.rs:1323-1350 `quantized_values_equal`, byte-verified at the pin 2df00741a6de): the change gate compares BOTH SIDES AFTER quantization to the property's own wire grid — `quantize_to_u32(*fa, min, max, bits).ok() == quantize_to_u32(*fb, min, max, bits).ok()` for scalars, per-axis for Vec3 (`(0..3).all(...)`, each axis its own min/max/bits), pack-form for quats (`pack_quat_smallest_three_48(*qa).ok() == ...`), and the catch-all falls back to plain equality for non-quantized properties. THE QUANTIZER'S REFUSAL DOMAIN (r1: the first draft said out-of-range refuses — WRONG, the fixture's out-of-range arms passed by coincidence): `quantize_to_u32` (godot_multiplayer.rs:1232-1242) errors ONLY on non-finite input (`if !val.is_finite() { return Err(NonFiniteFloat) }`); everything else runs `let t = ((val - lo) / (hi - lo)).clamp(0.0, 1.0);` — OUT-OF-RANGE VALUES CLAMP to the end codes (1.0 vs 5.0 on a [0,1] 8-bit grid reads 255 == 255: no change; −5 vs 9 reads 0 vs 255: a change), and the clamp is the source's own saturation posture — the gate's contract must match it. THE QUAT FORM: `pack_quat_smallest_three_48` additionally refuses near-zero-length quaternions (the normalisation divides by the quaternion's length; a degenerate quat has no honest length to normalise by). THE COMPARISON TARGET (r1 correction): the caller compares against `baseline.last_sent` per property (the caller near :1774) — NEVER the previous tick's value: comparing per-tick lets slow drift go unsent forever (each frame's delta inside the grid while the accumulated drift from the last-SENT value is a real client error); the gate's premise is 'will the transmitted code differ from what the client already holds'. THE `.ok()` LADDER: quantize_to_u32 returns a Result — non-finite refuses (.ok() → None) and None == None is TRUE (both sides refusing read as no-change — a pair of garbage inputs never spawns updates) while None == Some(c) is a change (one side representable, the other not). WHY THE GRID (not a tolerance): the tolerance is a full-precision fiction the wire does not honor — the decoder receives quantized codes, so the ONLY decision content is 'will the transmitted code differ'; a source delta inside any f64 epsilon but straddling a quantize boundary IS a visible client move and must ship; a delta outside every epsilon but inside one code bucket IS invisible and must not. THE REGIME: replication/property-sync change gates whose wire format is quantized (per-property min/max/bits grids, packed quaternion forms), compared against the last-SENT baseline per property. ANTI-REGIMES: full-precision wires (compare raw — the grid adds nothing); encoders whose quantization is stateful/delta-coded across frames (the gate must share the encoder's state — a per-frame grid gate would mis-fire); properties with per-recipient grids (the gate is per-property-config, keyed on the SAME config the encoder uses). THE ADJACENT FAMILY: the quantize-staging mechanics (B20, kernel_opt) own HOW the quantize work executes; the placement rules own WHERE lossy stages sit; THIS rule owns the COMPARISON DOMAIN of a change gate — compose-cite, never merge. DEDUP (greps at landing HEAD, hits READ): zero owners — the change-gate-on-quantized-grid axis is empty; the quantize hits are staging-mechanics rules. FIXTURES ORIGINAL, DERIVED FROM THE CALLED HELPER'S BODY (r1: the first draft's quantize model refused out-of-range — the r2 model clamps, per the source's own `.clamp(0.0, 1.0)`; the straddle arms moved to the TRUE rounding midpoints) (f630_c3: the grid arm [a delta inside any sane epsilon but straddling a code midpoint → the gate fires], the bucket arm [a delta outside the epsilon but inside one bucket → the gate holds], the saturation arm [out-of-range CLAMPS to the end codes — 1.0 vs 5.0 is no-change, −5 vs 9 IS a change], the refuse arm [both sides non-finite → no-change], the mixed arm [one side non-finite → a change], the axis arm [per-axis grids gate independently, the straddle on a true midpoint]). CITE: xirtus/Foreplay @ 2df00741a6de -- crates/foreplay-net/src/godot_multiplayer.rs:1323-1350 (the gate + the three grid forms + the catch-all) + :1232-1242 (quantize_to_u32: the non-finite refusal + the clamp saturation), MPL-2.0. Batch 630 r1 REVISE (verdict 2162dfe7: the refusal domain, the comparison target, and the fixture model corrected). Batch 630 / Plan 635 T6 pool clause / Research 639 wave-2 addendum.".to_string()),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}
