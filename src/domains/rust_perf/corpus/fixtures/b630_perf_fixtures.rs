//! Batch 630 `rust_perf` fixture preflight — the xirtus wave-2 POOL tranche 2,
//! the foreplay-net io/netcode family seed (Plan 635 T6 pool clause /
//! Research 639 wave-2 addendum). Source: Foreplay @ `2df00741a6de`
//! (`foreplay-net` MPL-2.0; extracted per-file via `git show <pin>:<path>` —
//! the repo's docs/trajectories paths carry `:` and refuse Windows tree ops).
//! ORIGINAL MODELS ONLY (the transcription law — the source is never pasted).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b630_perf_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Arms:
//! - f630_c1 (baseline-delta-cross-cell-residual-prediction): the COHERENCE
//!   arm (a linear-ramp field across cells: the coherence bit fires, the
//!   residual never grows), the DIVERGENCE arm (a direction flip costs one
//!   residual and re-anchors), the BASELINE arm (the ACKed baseline replaces
//!   the previous-cell reference when present), the EXACT-REPEAT arm (same
//!   mask + same words = one bool), the ZIGZAG arm (small signed residuals
//!   compact; the decode mirrors the encode).
//! - f630_c2 (bitset-word-parallel-set-delta-interest): the DELTA-IDENTITY
//!   arm (the three relations exact over random curr/prev), the SLOT-REUSE
//!   arm (remove without clearing → 'stayed' — the hazard pinned), the
//!   ORACLE arm (raw-index vs NodeId mapping typed), the ZERO-ALLOC arm.
//! - f630_c3 (quantized-grid-change-gate): the GRID arm (inside any epsilon
//!   but straddling a code boundary → fires), the BUCKET arm (outside the
//!   epsilon but inside one bucket → holds), the REFUSE arm (both sides
//!   non-finite → no-change), the MIXED arm (one side refusing → a change),
//!   the AXIS arm (per-axis grids gate independently).

// ─────────────────────────────────────────────────────────────
// f630_c1 — the baseline-delta codec
// ─────────────────────────────────────────────────────────────

const N_LANES: usize = 4;

struct C1Codec {
    prev_lanes: [u32; N_LANES],
    prev_deltas: [i32; N_LANES],
    has_prev: bool,
    // the wire, modeled as counters the arms assert on
    coherence_bits: u32,
    residuals: Vec<i32>,
    raw_words: u32,
    repeat_bools: u32,
}

impl C1Codec {
    fn new() -> Self {
        Self {
            prev_lanes: [0; N_LANES],
            prev_deltas: [0; N_LANES],
            has_prev: false,
            coherence_bits: 0,
            residuals: Vec::new(),
            raw_words: 0,
            repeat_bools: 0,
        }
    }

    /// The ladder, modeled: reference = baseline else previous-cell lane;
    /// the coherence bit; else the second-order residual.
    fn write_cell(
        &mut self,
        words: [Option<u32>; N_LANES],
        baseline: Option<[u32; N_LANES]>,
        same_as_prev: bool,
    ) {
        if same_as_prev && self.has_prev {
            // the exact-repeat fast path: one bool
            self.repeat_bools += 1;
            return;
        }
        for (lane, word) in words.iter().enumerate() {
            if let Some(word) = word {
                let reference = baseline.map(|bw| bw[lane]).unwrap_or(self.prev_lanes[lane]);
                let d1 = word.wrapping_sub(reference) as i32;
                if d1 == self.prev_deltas[lane] {
                    self.coherence_bits += 1; // the coherence bit
                } else {
                    self.residuals.push(d1.wrapping_sub(self.prev_deltas[lane]));
                    self.prev_deltas[lane] = d1;
                    self.raw_words += 1;
                }
                self.prev_lanes[lane] = *word;
            }
        }
        self.has_prev = true;
    }
}

#[test]
fn f630_c1_coherent_ramp_coherence_bits_fire() {
    // a linear-ramp field: each cell's word grows by the same +8 per cell —
    // the first cell costs one residual, every later cell costs ONE BIT
    let mut c = C1Codec::new();
    let mut word = 1000_u32;
    c.write_cell([Some(word), None, None, None], None, false); // cell 0: residual 1000
    word = word.wrapping_add(8);
    c.write_cell([Some(word), None, None, None], None, false); // cell 1: residual 8
    assert_eq!(
        c.residuals.len(),
        2,
        "two cells establish the running delta"
    );
    for _ in 0..20 {
        word = word.wrapping_add(8);
        c.write_cell([Some(word), None, None, None], None, false);
    }
    assert_eq!(
        c.residuals.len(),
        2,
        "the coherent ramp cells never ship another residual"
    );
    assert!(
        c.coherence_bits >= 20,
        "the coherence bit fired for every ramp cell after the second"
    );
}

#[test]
fn f630_c1_divergence_costs_one_residual_and_reanchors() {
    // a direction flip: the coherence bit misses ONCE (one residual), then
    // the running delta re-anchors and the coherence resumes
    let mut c = C1Codec::new();
    let mut word = 500_u32;
    c.write_cell([Some(word), None, None, None], None, false);
    word = word.wrapping_add(4);
    c.write_cell([Some(word), None, None, None], None, false); // the delta establishes
    let after_first = c.residuals.len(); // = 2
    for _ in 0..5 {
        word = word.wrapping_add(4); // coherent ramp
        c.write_cell([Some(word), None, None, None], None, false);
    }
    assert_eq!(c.residuals.len(), after_first, "the ramp is bit-only");
    word = word.wrapping_sub(40); // the direction flips hard
    c.write_cell([Some(word), None, None, None], None, false);
    assert_eq!(
        c.residuals.len(),
        after_first + 1,
        "the flip costs ONE residual"
    );
    assert!(
        c.residuals.last().unwrap() < &0,
        "the flip's residual is signed-negative"
    );
    // the reference SHIFTED: the first continued-ramp cell pays one more
    // residual (its d1 re-establishes against the absorbed flip delta),
    // then the +4 rate is coherent again
    word = word.wrapping_add(4);
    c.write_cell([Some(word), None, None, None], None, false);
    assert_eq!(
        c.residuals.len(),
        after_first + 2,
        "the shifted reference costs one re-anchor residual"
    );
    for _ in 0..3 {
        word = word.wrapping_add(4);
        c.write_cell([Some(word), None, None, None], None, false);
    }
    assert_eq!(
        c.residuals.len(),
        after_first + 2,
        "the coherence resumes at the new rate: no further residuals"
    );
}

#[test]
fn f630_c1_baseline_replaces_the_previous_cell_reference() {
    // with an ACKED baseline present, the reference is the BASELINE word —
    // not the previous cell's lane state: the deltas are measured from the
    // baseline and the coherence bit keys on delta-of-delta from there
    let mut c = C1Codec::new();
    c.write_cell([Some(100), None, None, None], None, false); // d1 = 100 vs lane 0
    c.write_cell([Some(108), None, None, None], None, false); // d1 = 8: residual, delta absorbs
    // prev_lanes[0] = 108, prev_deltas[0] = 8
    assert_eq!(c.prev_lanes[0], 108);
    // a baseline arrives for the next cell: word 110 vs baseline 104 ->
    // d1 = +6 regardless of the previous cell's lane (110); the running
    // delta was 8, so the residual is 6 - 8 = -2
    c.write_cell([Some(110), None, None, None], Some([104, 0, 0, 0]), false);
    assert_eq!(
        c.residuals.last().unwrap(),
        &-2,
        "the reference is the BASELINE (104)"
    );
    // the next cell, no baseline: word 118 vs the PREVIOUS CELL (110) ->
    // d1 = +8, the running delta is +6 (from the baseline cell) -> one
    // residual of +2, and the +8 absorbs — the ladder resumes on the
    // previous-cell rung with the delta re-established
    c.write_cell([Some(118), None, None, None], None, false);
    assert_eq!(
        c.residuals.last().unwrap(),
        &2,
        "the previous-cell rung resumes: one re-anchor residual"
    );
    // the next cell at the same +8 rate: coherent
    c.write_cell([Some(126), None, None, None], None, false);
    assert_eq!(c.coherence_bits, 1, "the +8 rate is coherent again");
}

#[test]
fn f630_c1_exact_repeat_is_one_bool() {
    let mut c = C1Codec::new();
    c.write_cell([Some(7), Some(9), None, None], None, false);
    let before = (
        c.repeat_bools,
        c.raw_words,
        c.coherence_bits,
        c.residuals.len(),
    );
    c.write_cell([Some(7), Some(9), None, None], None, true); // same mask + same words
    assert_eq!(c.repeat_bools, before.0 + 1, "the repeat ships ONE bool");
    assert_eq!(
        (c.raw_words, c.coherence_bits, c.residuals.len()),
        (before.1, before.2, before.3)
    );
}

#[test]
fn f630_c1_zigzag_compacts_and_decodes() {
    // the zigzag codec: sign to bit 0; small |v| → small u32; the decode
    // mirrors the encode exactly (the paired-walk law)
    let zz = |v: i32| ((v << 1) ^ (v >> 31)) as u32;
    let unzz = |z: u32| ((z >> 1) as i32) ^ (-((z & 1) as i32));
    for v in [
        0i32,
        1,
        -1,
        2,
        -2,
        127,
        -127,
        4096,
        -4096,
        i32::MAX / 2,
        -(i32::MAX / 2),
    ] {
        assert_eq!(unzz(zz(v)), v, "the decode mirrors the encode for {v}");
    }
    assert!(
        zz(0) == 0 && zz(1) == 2 && zz(-1) == 1,
        "small |v| compacts to a small code"
    );
    assert!(
        zz(-1) == 1 && zz(1) == 2,
        "the sign bit rides bit 0 (-1 -> 1, 1 -> 2)"
    );
}

// ─────────────────────────────────────────────────────────────
// f630_c2 — the bitset word-parallel set-delta
// ─────────────────────────────────────────────────────────────

struct Interest {
    word_count: usize,
    curr: Vec<u64>,
    entered: Vec<u64>,
    stayed: Vec<u64>,
    exited: Vec<u64>,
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

    /// the three word-parallel ops + the prev commit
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
    // the three relations exact over a random-ish curr/prev
    let mut i = Interest::new(200);
    for idx in [3, 17, 64, 199] {
        i.mark(idx); // curr: 3 stays, 17/64/199 enter; 65/130 are NOT in curr
    }
    // seed prev with a different set
    i.prev[0] |= 1 << 3; // 3: stays
    i.prev[1] |= 1 << 1; // 65: exits
    i.prev[2] |= 1 << 2; // 130: exits
    i.update();
    let entered = bits_of(&i.entered);
    let stayed = bits_of(&i.stayed);
    let exited = bits_of(&i.exited);
    assert_eq!(entered, vec![17, 64, 199], "entered = curr & !prev");
    assert_eq!(stayed, vec![3], "stayed = curr & prev");
    assert_eq!(exited, vec![65, 130], "exited = prev & !curr");
}

#[test]
fn f630_c2_slot_reuse_reads_stayed_the_hazard_pinned() {
    // THE HAZARD: remove_entity does not clear the slot's prev bit — a
    // freed-and-reused index reads 'stayed' for observers that saw the
    // old occupant
    let mut i = Interest::new(128);
    i.mark(10); // entity 10 visible
    i.update(); // prev now carries bit 10
    // the entity at slot 10 is removed (no prev clear — the source's law)
    i.curr = vec![0; i.word_count]; // it is gone from curr...
    i.update(); // ...so it reads EXITED (correct for the removal frame)
    assert!(
        bits_of(&i.exited).contains(&10),
        "the removal surfaces as exited"
    );
    // the slot is REUSED by a new entity; the new entity is visible
    i.mark(10);
    i.update(); // prev still carries bit 10 from two frames ago? No — the
    // last update committed curr (0) into prev, so the reuse reads ENTERED.
    // THE TRUE HAZARD SHAPE: the reuse WITHOUT an intervening empty frame —
    // the removed entity's prev bit survives when the observer's update
    // does not run between removal and reuse
    let mut j = Interest::new(128);
    j.mark(10);
    j.update(); // prev: bit 10
    // the entity is removed AND the slot reused immediately; the new
    // occupant is visible; the observer's next update runs
    j.curr = vec![0; j.word_count];
    j.mark(10); // the new occupant
    j.update();
    assert!(
        bits_of(&j.stayed).contains(&10),
        "the reused slot reads STAYED — the new occupant inherits the old occupant's prev bit (the hazard)"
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
fn f630_c2_zero_alloc_per_frame() {
    // the modeled shape allocates NOTHING per frame: the vectors are
    // pre-allocated at construction and reused in place — the pointers
    // captured before the loop are the SAME allocations after it
    let mut i = Interest::new(64);
    let (c_ptr, e_ptr, s_ptr, x_ptr, p_ptr) = (
        i.curr.as_ptr(),
        i.entered.as_ptr(),
        i.stayed.as_ptr(),
        i.exited.as_ptr(),
        i.prev.as_ptr(),
    );
    for _ in 0..100 {
        i.curr.iter_mut().for_each(|w| *w = 0);
        i.mark(5);
        i.update();
    }
    assert_eq!(
        (c_ptr, e_ptr, s_ptr, x_ptr, p_ptr),
        (
            i.curr.as_ptr(),
            i.entered.as_ptr(),
            i.stayed.as_ptr(),
            i.exited.as_ptr(),
            i.prev.as_ptr()
        ),
        "no reallocation across 100 frames — the buffers are the same allocations"
    );
}

// ─────────────────────────────────────────────────────────────
// f630_c3 — the quantized-grid change gate
// ─────────────────────────────────────────────────────────────

/// the wire quantizer: f64 → u32 code on the [min, max] grid at `bits`
/// width (None = not representable — out of range or non-finite)
fn quantize(v: f64, min: f64, max: f64, bits: u32) -> Option<u32> {
    if !v.is_finite() || v < min || v > max {
        return None;
    }
    let steps = (1u64 << bits) - 1;
    let t = (v - min) / (max - min);
    Some((t * steps as f64).round() as u32)
}

/// the gate: compare IN THE WIRE'S DOMAIN
fn gate_equal(quant: (f64, f64, u32), a: Option<f64>, b: Option<f64>) -> bool {
    let qa = a.and_then(|v| quantize(v, quant.0, quant.1, quant.2));
    let qb = b.and_then(|v| quantize(v, quant.0, quant.1, quant.2));
    qa == qb
}

#[test]
fn f630_c3_grid_straddle_fires_despite_small_epsilon() {
    // a delta INSIDE any sane f64 epsilon but straddling a quantize code
    // boundary: the gate FIRES (the client would visibly move)
    let q = (0.0_f64, 1.0_f64, 8_u32); // 255 steps: code width ~0.0039
    // the rounding midpoint between codes 100 and 101: t = 100.5/255
    let boundary = 100.5_f64 / 255.0;
    let a = boundary - 1e-9; // inside any sane epsilon of b
    let b = boundary + 1e-9;
    assert!((a - b).abs() < 1e-6, "the pair is inside a tiny epsilon");
    assert!(
        !gate_equal(q, Some(a), Some(b)),
        "the pair straddles a code boundary: the gate fires — the wire WILL move"
    );
}

#[test]
fn f630_c3_bucket_holds_despite_large_epsilon() {
    // a delta OUTSIDE a large epsilon but inside one code bucket: the gate
    // HOLDS (the decoder cannot distinguish the codes)
    let q = (0.0_f64, 1.0_f64, 8_u32);
    let a = 0.50_f64;
    let b = 0.50_f64 + 0.002; // ~half a code width — outside a 1e-4 epsilon
    assert!((a - b).abs() > 1e-3, "the pair is outside a 1e-3 epsilon");
    assert!(
        gate_equal(q, Some(a), Some(b)),
        "the pair is inside one code bucket: the gate holds — no wasted update"
    );
}

#[test]
fn f630_c3_both_refusing_reads_no_change() {
    // BOTH sides non-finite (or out of range): .ok() → None on both —
    // None == None is true: the gate reads NO-CHANGE (a garbage pair
    // never spawns an update storm)
    let q = (0.0_f64, 1.0_f64, 8_u32);
    assert!(
        gate_equal(q, Some(f64::NAN), Some(f64::NAN)),
        "two refusing sides read as no-change"
    );
    assert!(
        gate_equal(q, Some(-5.0), Some(-9.0)),
        "two out-of-range sides read as no-change"
    );
}

#[test]
fn f630_c3_one_refusing_side_is_a_change() {
    // one side representable, the other not: the codes differ (Some vs
    // None) — the gate reads a CHANGE
    let q = (0.0_f64, 1.0_f64, 8_u32);
    assert!(
        !gate_equal(q, Some(0.5), Some(f64::NAN)),
        "Some vs None is a change"
    );
    assert!(
        !gate_equal(q, Some(0.5), Some(5.0)),
        "in-range vs out-of-range is a change"
    );
}

#[test]
fn f630_c3_per_axis_grids_gate_independently() {
    // the Vec3 form: each axis its own grid, the gate is per-axis ALL —
    // one axis straddling fires the whole property
    let qa = (0.0_f64, 1.0_f64, 4_u32); // 15 steps: code width ~0.0667
    let qb = (0.0_f64, 100.0_f64, 4_u32); // a different axis grid: 25-wide buckets
    // axis 0 straddles its rounding midpoint (t = 8.5/15); axis 1 is static
    let boundary = 8.5_f64 / 15.0;
    let a2 = [boundary - 1e-6, 50.0];
    let b2 = [boundary + 1e-6, 50.0];
    let axis0_fired = !gate_equal(qa, Some(a2[0]), Some(b2[0]));
    let axis1_held = gate_equal(qb, Some(a2[1]), Some(b2[1]));
    assert!(axis0_fired, "axis 0 straddles a code boundary: fires");
    assert!(axis1_held, "axis 1 is static: holds");
    // the property's gate is per-axis ALL: one axis firing fires the property
    let property_fired =
        !gate_equal(qa, Some(a2[0]), Some(b2[0])) || !gate_equal(qb, Some(a2[1]), Some(b2[1]));
    assert!(
        property_fired,
        "one axis straddling fires the whole property"
    );
    // and a LARGE delta inside ITS bucket does NOT fire that axis
    let held = gate_equal(qb, Some(50.0), Some(54.0)); // 4.0 inside one 25-wide bucket
    assert!(
        held,
        "the coarse axis's in-bucket delta holds - even at 4.0"
    );
}
