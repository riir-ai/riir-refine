//! Batch 630 `rust_perf` fixture preflight — the xirtus wave-2 POOL tranche 2,
//! the foreplay-net io/netcode family seed (Plan 635 T6 pool clause /
//! Research 639 wave-2 addendum). Source: Foreplay @ `2df00741a6de`
//! (`foreplay-net` MPL-2.0; extracted per-file via `git show <pin>:<path>` —
//! the repo's docs/trajectories paths carry `:` and refuse Windows tree ops).
//! ORIGINAL MODELS ONLY (the transcription law — the source is never pasted).
//! r1 LESSON CARRIED: every model is derived FROM THE CALLED HELPER'S BODY
//! (`write_signed_delta`'s width ladder, `quantize_to_u32`'s clamp), never
//! from the cited function's name.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b630_perf_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Arms (r1 REVISE — verdict `2162dfe7`):
//! - f630_c1 (baseline-delta-cross-cell-residual-prediction): the COHERENCE
//!   arm (TWO seed cells establish the running delta, then the coherence
//!   tier fires per lane), the EQUAL-TIER arm (a lane equal to its reference
//!   ships one bool and the running delta SURVIVES), the LADDER arm
//!   (residuals land in the 4/6/10/16 arms per magnitude, the tags read
//!   back — the model re-derives write_signed_delta's body), the
//!   EXACT-REPEAT arm (same mask + same words = one bool, DETECTED by the
//!   codec, never passed in), the DIVERGENCE arm (a direction flip costs
//!   one residual + one re-anchor before the coherence resumes).
//! - f630_c2 (bitset-word-parallel-set-delta-interest): the DELTA-IDENTITY
//!   arm, the SLOT-REUSE arm (remove + reuse WITHOUT an empty frame → the
//!   next update REPORTS stayed and entered is EMPTY — the missed spawn),
//!   the ORACLE arm (raw-index vs NodeId mapping typed), the ZERO-ALLOC
//!   arm (the shared scratch consumed before the next observer).
//! - f630_c3 (quantized-grid-change-gate): the GRID arm (inside any epsilon
//!   but straddling a code MIDPOINT → fires), the BUCKET arm (outside the
//!   epsilon but inside one bucket → holds), the SATURATION arm (out-of-range
//!   CLAMPS to the end codes — 1.0 vs 5.0 is no-change, −5 vs 9 IS a change),
//!   the REFUSE arm (both sides non-finite → no-change), the MIXED arm (one
//!   side non-finite → a change), the AXIS arm (per-axis grids gate
//!   independently, the straddle on a true midpoint).

// ─────────────────────────────────────────────────────────────
// f630_c1 — the baseline-delta codec
// ─────────────────────────────────────────────────────────────

const N_LANES: usize = 4;

fn tag_width_of(delta: i16) -> (u32, usize) {
    if (-8..=7).contains(&delta) {
        (0, 4)
    } else if (-32..=31).contains(&delta) {
        (1, 6)
    } else if (-512..=511).contains(&delta) {
        (2, 10)
    } else {
        (3, 16)
    }
}

struct C1Codec {
    prev_lanes: [u16; N_LANES],
    prev_deltas: [i16; N_LANES],
    prev_mask: u8,
    prev_words: [u32; N_LANES],
    has_prev: bool,
    // the wire, modeled as counters the arms assert on
    equal_bools: u32,
    coherence_bools: u32,
    ladder_writes: Vec<(u32, usize, i16)>, // (tag, width, delta)
    repeat_bools: u32,
}

impl C1Codec {
    fn new() -> Self {
        Self {
            prev_lanes: [0; N_LANES],
            prev_deltas: [0; N_LANES],
            prev_mask: 0,
            prev_words: [0; N_LANES],
            has_prev: false,
            equal_bools: 0,
            coherence_bools: 0,
            ladder_writes: Vec::new(),
            repeat_bools: 0,
        }
    }

    /// The ladder, modeled per the four tiers IN ORDER. The mask and the
    /// words drive the exact-repeat DETECTION (never a passed-in flag).
    fn write_cell(&mut self, word_mask: u8, words: &[u32], baseline: Option<[u16; N_LANES]>) {
        // tier 0: the exact-repeat fast path (detected, never passed in)
        if self.has_prev && word_mask == self.prev_mask {
            let mut same = true;
            let mut cursor = 0usize;
            for w in 0..N_LANES {
                if word_mask & (1 << w) != 0 {
                    if words[cursor] != self.prev_words[w] {
                        same = false;
                        break;
                    }
                    cursor += 1;
                }
            }
            if same {
                self.repeat_bools += 1;
                return;
            }
        }
        let mut cursor = 0usize;
        for w in 0..N_LANES {
            if word_mask & (1 << w) != 0 {
                let word = words[cursor];
                cursor += 1;
                self.prev_words[w] = word;
                let half = (word & 0xFFFF) as u16; // the low lane half only (modeled)
                let reference = baseline.map(|bw| bw[w]).unwrap_or(self.prev_lanes[w]);
                if half == reference {
                    // tier 1: the equal bit, the running delta LEFT UNTOUCHED
                    self.equal_bools += 1;
                } else {
                    let d1 = half.wrapping_sub(reference) as i16;
                    if d1 == self.prev_deltas[w] {
                        // tier 2: the coherence bit
                        self.coherence_bools += 1;
                    } else {
                        // tier 3: the second-order residual through the ladder
                        let residual = d1.wrapping_sub(self.prev_deltas[w]);
                        let (tag, width) = tag_width_of(residual);
                        self.ladder_writes.push((tag, width, residual));
                    }
                    self.prev_deltas[w] = d1;
                }
                self.prev_lanes[w] = half;
            }
        }
        self.prev_mask = word_mask;
        self.has_prev = true;
    }
}

#[test]
fn f630_c1_coherent_ramp_coherence_tier_fires() {
    // a linear-ramp field: each cell's half grows by the same +8. TWO cells
    // establish the running delta (each costs one residual through the
    // ladder), every later cell costs ONE coherence bool
    let mut c = C1Codec::new();
    let mut word = 1000_u32;
    c.write_cell(0b0001, &[word], None); // cell 0: residual (1000 → raw 16 arm)
    word = word.wrapping_add(8);
    c.write_cell(0b0001, &[word], None); // cell 1: residual 8 (the 4-bit arm)
    assert_eq!(
        c.ladder_writes.len(),
        2,
        "two cells establish the running delta"
    );
    for _ in 0..20 {
        word = word.wrapping_add(8);
        c.write_cell(0b0001, &[word], None);
    }
    assert_eq!(
        c.ladder_writes.len(),
        2,
        "the coherent ramp never ships another residual"
    );
    assert!(
        c.coherence_bools >= 20,
        "the coherence tier fired per ramp cell"
    );
}

#[test]
fn f630_c1_equal_tier_preserves_the_running_delta() {
    // a lane equal to its reference ships ONE bool and the running delta is
    // LEFT UNTOUCHED — the next coherent lane still fires the coherence tier
    let mut c = C1Codec::new();
    let mut word = 100_u32;
    c.write_cell(0b0001, &[word], None); // residual (d1 = 100)
    word = word.wrapping_add(8);
    c.write_cell(0b0001, &[word], None); // residual (d1 = 8), the delta absorbs
    // the next cell CHANGES LANE 1 (the mask widens) while lane 0's half
    // equals its reference — the mask differs so the exact-repeat fast path
    // does not fire, and lane 0 rides the EQUAL tier
    c.write_cell(0b0011, &[word, 55], None);
    assert_eq!(
        c.equal_bools, 1,
        "the equal tier fired for the unchanged lane"
    );
    assert_eq!(c.coherence_bools, 0, "no coherence bit for the equal tier");
    assert_eq!(
        c.prev_deltas[0], 8,
        "the running delta SURVIVED the equal tier"
    );
    // the ramp resumes: the coherence tier fires (the delta is still 8)
    word = word.wrapping_add(8);
    c.write_cell(0b0001, &[word], None);
    assert_eq!(
        c.coherence_bools, 1,
        "the anchor survived: the coherence fires"
    );
}

#[test]
fn f630_c1_ladder_arms_explicit() {
    // explicit magnitudes through the four arms
    let mut c = C1Codec::new();
    c.write_cell(0b0001, &[5], None); // d1 = 5 → residual 5 (raw 16? no: the FIRST delta = 5, tag 0, width 4)
    assert_eq!(
        c.ladder_writes[0].0, 0,
        "the small first delta rides the 4-bit arm"
    );
    assert_eq!(c.ladder_writes[0].1, 4);
    let mut c2 = C1Codec::new();
    c2.write_cell(0b0001, &[100], None); // d1 = 100 → the 6-bit arm? 100 > 31 → the 10-bit arm
    assert_eq!(c2.ladder_writes[0].0, 2, "100 lands in the 10-bit arm");
    assert_eq!(c2.ladder_writes[0].1, 10);
    let mut c3 = C1Codec::new();
    c3.write_cell(0b0001, &[20_000], None); // d1 = 20000 → the raw 16 arm
    assert_eq!(c3.ladder_writes[0].0, 3, "20000 lands in the raw-16 arm");
    assert_eq!(c3.ladder_writes[0].1, 16);
}

#[test]
fn f630_c1_exact_repeat_detected_not_passed() {
    // the exact-repeat fast path is DETECTED by the codec from the mask +
    // the words (never passed in): the same mask + the same words = one bool
    let mut c = C1Codec::new();
    c.write_cell(0b0011, &[7, 9], None); // the anchor cell (2 residuals)
    let before = c.repeat_bools;
    c.write_cell(0b0011, &[7, 9], None); // identical: the fast path
    assert_eq!(c.repeat_bools, before + 1, "the repeat ships ONE bool");
    assert_eq!(c.ladder_writes.len(), 2, "nothing else ships");
    // a DIFFERENT word at the same mask does NOT repeat
    c.write_cell(0b0011, &[7, 11], None);
    assert_eq!(c.repeat_bools, before + 1, "no repeat for the changed word");
    assert!(
        c.ladder_writes.len() > 2,
        "the changed word shipped a residual"
    );
}

#[test]
fn f630_c1_divergence_costs_one_residual_plus_reanchor() {
    // a direction flip: the flip costs ONE residual, the shifted reference
    // costs ONE re-anchor residual, then the coherence resumes at the new rate
    let mut c = C1Codec::new();
    let mut word = 500_u32;
    c.write_cell(0b0001, &[word], None);
    word = word.wrapping_add(4);
    c.write_cell(0b0001, &[word], None); // the delta establishes (residuals: 2)
    let after_seed = c.ladder_writes.len();
    for _ in 0..5 {
        word = word.wrapping_add(4);
        c.write_cell(0b0001, &[word], None);
    }
    assert_eq!(c.ladder_writes.len(), after_seed, "the ramp is bit-only");
    word = word.wrapping_sub(40); // the direction flips hard
    c.write_cell(0b0001, &[word], None);
    assert_eq!(
        c.ladder_writes.len(),
        after_seed + 1,
        "the flip costs ONE residual"
    );
    assert!(
        c.ladder_writes.last().unwrap().2 < 0,
        "the flip's residual is signed-negative"
    );
    word = word.wrapping_add(4);
    c.write_cell(0b0001, &[word], None);
    assert_eq!(
        c.ladder_writes.len(),
        after_seed + 2,
        "the shifted reference costs one re-anchor"
    );
    for _ in 0..3 {
        word = word.wrapping_add(4);
        c.write_cell(0b0001, &[word], None);
    }
    assert_eq!(
        c.ladder_writes.len(),
        after_seed + 2,
        "the coherence resumes at the new rate"
    );
}

// ─────────────────────────────────────────────────────────────
// f630_c2 — the bitset word-parallel set-delta
// ─────────────────────────────────────────────────────────────

struct Interest {
    word_count: usize,
    // SHARED SCRATCH (r1: only prev is per observer)
    curr: Vec<u64>,
    entered: Vec<u64>,
    stayed: Vec<u64>,
    exited: Vec<u64>,
    // PER OBSERVER (modeled as one observer's slice here)
    prev: Vec<u64>,
}

impl Interest {
    fn new(max_entities: usize) -> Self {
        let wc = (max_entities + 63) / 64;
        Self {
            word_count: wc,
            curr: vec![0; wc],
            entered: vec![0; wc],
            stayed: vec![0; wc],
            exited: vec![0; wc],
            prev: vec![0; wc],
        }
    }

    fn mark(&mut self, idx: usize) {
        self.curr[idx >> 6] |= 1u64 << (idx & 63);
    }

    /// the three word-parallel ops (AND and AND-NOT only) + the prev commit
    fn update(&mut self) {
        for w in 0..self.word_count {
            let curr = self.curr[w];
            let prev = self.prev[w];
            self.entered[w] = curr & !prev;
            self.stayed[w] = curr & prev;
            self.exited[w] = prev & !curr;
            self.prev[w] = curr;
        }
    }

    /// the removal path: does NOT clear the slot's prev bit (the source's law)
    fn remove_entity_no_clear(&mut self, _idx: usize) {
        // unlink + entity_active = false — prev_bits untouched
    }
}

fn bits_of(v: &[u64]) -> Vec<usize> {
    v.iter()
        .enumerate()
        .flat_map(|(w, word)| {
            (0..64)
                .filter(move |&b| word & (1u64 << b) != 0)
                .map(move |b| w * 64 + b)
        })
        .collect()
}

#[test]
fn f630_c2_delta_identity_exact() {
    // the three relations exact over a curr/prev pair (AND and AND-NOT only)
    let mut i = Interest::new(200);
    for idx in [3, 17, 64, 199] {
        i.mark(idx); // curr: 3 stays, 17/64/199 enter; 65/130 are NOT in curr
    }
    // seed prev with a different set
    i.prev[0] |= 1 << 3; // 3: stays
    i.prev[1] |= 1 << 1; // 65: exits (not in curr)
    i.prev[2] |= 1 << 2; // 130: exits (not in curr)
    i.update();
    let entered = bits_of(&i.entered);
    let stayed = bits_of(&i.stayed);
    let exited = bits_of(&i.exited);
    assert_eq!(entered, vec![17, 64, 199], "entered = curr & !prev");
    assert_eq!(stayed, vec![3], "stayed = curr & prev");
    assert_eq!(exited, vec![65, 130], "exited = prev & !curr");
}

#[test]
fn f630_c2_slot_reuse_reports_stayed_misses_entered() {
    // THE HAZARD (r1 restated): remove + reuse WITHOUT an intervening empty
    // frame — the next update REPORTS the new occupant as STAYED (curr & prev
    // both set) and its ENTERED never fires: the consumer MISSES THE SPAWN.
    // The state does not self-heal until the occupant leaves.
    let mut i = Interest::new(128);
    i.mark(10);
    i.update(); // prev: bit 10 (the old occupant)
    i.remove_entity_no_clear(10); // removed: prev untouched (the source's law)
    i.mark(10); // the slot REUSED by a new occupant, visible immediately
    i.update();
    let stayed = bits_of(&i.stayed);
    let entered = bits_of(&i.entered);
    assert!(
        stayed.contains(&10),
        "the new occupant REPORTS as stayed (the stale prev bit)"
    );
    assert!(
        !entered.contains(&10),
        "the new occupant's entered NEVER fires — the spawn is missed"
    );
    // the non-self-healing half: while the occupant stays visible, every
    // further update keeps reporting stayed (never entered)
    for _ in 0..3 {
        i.curr.iter_mut().for_each(|w| *w = 0);
        i.mark(10);
        i.update();
    }
    assert!(
        bits_of(&i.stayed).contains(&10) && !bits_of(&i.entered).contains(&10),
        "the missed-spawn state persists while the occupant stays visible"
    );
}

#[test]
fn f630_c2_oracle_mapping_is_the_consumers_job() {
    // the bitset keys on the RAW SLOT INDEX; the consumer's own state keys
    // on NodeId — the arm types the mismatch: reading bit index b as
    // NodeId b is wrong when the mapping is not identity
    let node_of_slot: [usize; 4] = [900, 17, 3, 42]; // slot -> NodeId (NOT identity)
    let mut i = Interest::new(4);
    i.mark(2); // slot 2 visible
    i.update();
    let entered_slots = bits_of(&i.entered);
    assert_eq!(entered_slots, vec![2]);
    let entered_nodes: Vec<usize> = entered_slots.iter().map(|&s| node_of_slot[s]).collect();
    assert_eq!(
        entered_nodes,
        vec![3],
        "the consumer maps slot -> NodeId itself"
    );
    assert_ne!(
        entered_nodes, entered_slots,
        "the identity reading would be WRONG"
    );
}

#[test]
fn f630_c2_shared_scratch_consumed_before_next_observer() {
    // the memory shape (r1): only prev is per observer — curr/entered/stayed/
    // exited are SHARED SCRATCH, so the view must be consumed before the next
    // observer's update overwrites it. The arm pins: observer B's update
    // clobbers the scratch observer A is reading.
    let mut i = Interest::new(64);
    i.mark(5);
    i.update(); // observer A: the view now holds entered = {5}
    let a_entered = bits_of(&i.entered); // consumed BEFORE B's update
    assert_eq!(a_entered, vec![5]);
    // observer B (modeled as the same scratch, a different visible set)
    i.curr.iter_mut().for_each(|w| *w = 0);
    i.mark(9);
    i.update(); // B's update overwrites the shared scratch
    let after_b = bits_of(&i.entered);
    assert_eq!(
        after_b,
        vec![9],
        "B's update clobbered A's scratch — consume first"
    );
    // the zero-alloc half: the buffers are the same allocations across frames
    let ptrs = (i.curr.as_ptr(), i.entered.as_ptr(), i.prev.as_ptr());
    for _ in 0..50 {
        i.curr.iter_mut().for_each(|w| *w = 0);
        i.mark(5);
        i.update();
    }
    assert_eq!(
        ptrs,
        (i.curr.as_ptr(), i.entered.as_ptr(), i.prev.as_ptr()),
        "no reallocation across 50 frames"
    );
}

// ─────────────────────────────────────────────────────────────
// f630_c3 — the quantized-grid change gate
// ─────────────────────────────────────────────────────────────

/// THE CALLED HELPER'S BODY, re-derived: `quantize_to_u32`
/// (godot_multiplayer.rs:1232-1242) — non-finite refuses; OUT-OF-RANGE
/// CLAMPS (the ratio clamps to [0,1]); the code = round(t * max_q).
fn quantize(v: f64, min: f64, max: f64, bits: u32) -> Option<u32> {
    if !v.is_finite() {
        return None; // the ONLY refusal (non-finite)
    }
    let max_q = (1u64 << bits) - 1;
    let lo = min;
    let hi = max.max(lo + 1e-6);
    let t = ((v - lo) / (hi - lo)).clamp(0.0, 1.0); // out-of-range CLAMPS
    Some((t * max_q as f64).round() as u32)
}

/// the gate: compare IN THE WIRE'S DOMAIN
fn gate_equal(quant: (f64, f64, u32), a: Option<f64>, b: Option<f64>) -> bool {
    let qa = a.and_then(|v| quantize(v, quant.0, quant.1, quant.2));
    let qb = b.and_then(|v| quantize(v, quant.0, quant.1, quant.2));
    qa == qb
}

#[test]
fn f630_c3_grid_straddle_fires_despite_small_epsilon() {
    // a delta INSIDE any sane f64 epsilon but straddling a quantize ROUNDING
    // MIDPOINT: the gate FIRES (the client would visibly move)
    let q = (0.0_f64, 1.0_f64, 8_u32); // 255 steps
    // the rounding midpoint between codes 100 and 101: t = 100.5/255
    let boundary = 100.5_f64 / 255.0;
    let a = boundary - 1e-9;
    let b = boundary + 1e-9;
    assert!((a - b).abs() < 1e-6, "the pair is inside a tiny epsilon");
    assert!(
        !gate_equal(q, Some(a), Some(b)),
        "the pair straddles a code midpoint: the gate fires — the wire WILL move"
    );
}

#[test]
fn f630_c3_bucket_holds_despite_large_epsilon() {
    // a delta OUTSIDE a large epsilon but inside one code bucket: the gate
    // HOLDS (the decoder cannot distinguish the codes)
    let q = (0.0_f64, 1.0_f64, 8_u32);
    let a = 0.50_f64;
    let b = 0.50_f64 + 0.002; // ~half a code width — outside a 1e-3 epsilon
    assert!((a - b).abs() > 1e-3, "the pair is outside a 1e-3 epsilon");
    assert!(
        gate_equal(q, Some(a), Some(b)),
        "the pair is inside one code bucket: the gate holds — no wasted update"
    );
}

#[test]
fn f630_c3_saturation_out_of_range_clamps() {
    // THE SATURATION LAW (r1): out-of-range values CLAMP to the end codes
    // (the ratio clamps to [0,1]) — they do NOT refuse. 1.0 vs 5.0 on a
    // [0,1] 8-bit grid: 255 == 255, no change. −5 vs 9: 0 vs 255, a change.
    let q = (0.0_f64, 1.0_f64, 8_u32);
    assert_eq!(quantize(1.0, q.0, q.1, q.2), Some(255));
    assert_eq!(
        quantize(5.0, q.0, q.1, q.2),
        Some(255),
        "5.0 clamps to the top code"
    );
    assert!(
        gate_equal(q, Some(1.0), Some(5.0)),
        "two clamped-to-top values: no change"
    );
    assert_eq!(
        quantize(-5.0, q.0, q.1, q.2),
        Some(0),
        "−5 clamps to the bottom code"
    );
    assert_eq!(quantize(9.0, q.0, q.1, q.2), Some(255));
    assert!(
        !gate_equal(q, Some(-5.0), Some(9.0)),
        "bottom-clamped vs top-clamped IS a change"
    );
}

#[test]
fn f630_c3_both_refusing_reads_no_change() {
    // BOTH sides non-finite: .ok() → None on both — None == None is true:
    // the gate reads NO-CHANGE (a garbage pair never spawns an update storm)
    let q = (0.0_f64, 1.0_f64, 8_u32);
    assert!(gate_equal(q, Some(f64::NAN), Some(f64::NAN)));
    assert!(gate_equal(q, Some(f64::INFINITY), Some(f64::NEG_INFINITY)));
}

#[test]
fn f630_c3_one_refusing_side_is_a_change() {
    // one side non-finite (refuses), the other representable: the codes
    // differ (None vs Some) — the gate reads a CHANGE
    let q = (0.0_f64, 1.0_f64, 8_u32);
    assert!(!gate_equal(q, Some(0.5), Some(f64::NAN)));
    assert!(!gate_equal(q, Some(f64::NAN), Some(0.5)));
}

#[test]
fn f630_c3_per_axis_grids_gate_independently() {
    // the Vec3 form: each axis its own grid, the gate is per-axis ALL —
    // one axis straddling fires the whole property
    let qa = (0.0_f64, 1.0_f64, 4_u32); // 15 steps: code width ~0.0667
    let qb = (0.0_f64, 100.0_f64, 4_u32); // a different axis grid: ~6.67-wide buckets
    // axis 0 straddles its rounding midpoint (t = 8.5/15); axis 1 is static
    let boundary = 8.5_f64 / 15.0;
    let a2 = [boundary - 1e-6, 50.0];
    let b2 = [boundary + 1e-6, 50.0];
    let axis0_fired = !gate_equal(qa, Some(a2[0]), Some(b2[0]));
    let axis1_held = gate_equal(qb, Some(a2[1]), Some(b2[1]));
    assert!(axis0_fired, "axis 0 straddles a code midpoint: fires");
    assert!(axis1_held, "axis 1 is static: holds");
    // the property's gate is per-axis ALL: one axis firing fires the property
    let property_fired =
        !gate_equal(qa, Some(a2[0]), Some(b2[0])) || !gate_equal(qb, Some(a2[1]), Some(b2[1]));
    assert!(
        property_fired,
        "one axis straddling fires the whole property"
    );
    // and a LARGE delta inside ITS bucket does NOT fire that axis (4.0 is
    // inside one ~6.67-wide bucket; 50 sits off the tie)
    let held = gate_equal(qb, Some(50.1), Some(54.0));
    assert!(
        held,
        "the coarse axis's in-bucket delta holds — even at ~3.9"
    );
}
