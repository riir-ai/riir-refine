//! Entries slice — Batch 630 (2026-12-29): the xirtus wave-2 POOL tranche 2 —
//! the foreplay-net io/netcode family seed (Plan 635 T6 pool clause /
//! Research 639 wave-2 addendum the controlling record — gate session
//! `0ffc63e0` r2 AGREE; ledger `.issues/314` §"Wave-2 pool + faces"). Lease:
//! plan 635 (the Claimed line after the 629 fold), zed-d6e9c056@4090 epoch
//! 1798500842.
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
//! byte-verified at the pin (gait.rs:302-315 `settles` — the verbatim law
//! "A long step is taken in short ones: in one piece it would swing wider
//! each time, in a small animal already at 60 steps a second", the
//! `parts = (w * dt / 0.3).ceil().clamp(1.0, 64.0)` rate-derived count;
//! avbd.rs:2132-2160 the `lambda += penalty * err` + `penalty * beta.min(k_max)`
//! dual-ascent escalation with the residual-shrink skip — both zero-owner at
//! landing HEAD; the research row's "3 instances" for N5 did NOT re-verify:
//! gait.rs is ONE mechanism site with 5 call sites, wiggy's `sub_n` is
//! config-passed not rate-derived, crowd has none — the analyst-reported
//! count corrected at T0), never a silent skip — they ride the next pool
//! tranche. All three rules here `NotBenchable`-by-domain (wire-byte and
//! set-delta decisions the validator prices neither; the Batch-136
//! annotation class) — the fixture arms model each law's DECISION.
//! Dedup greps at landing HEAD (`rust_perf` 800 + `kernel_opt` 1303, hits READ):
//! zigzag/baseline-delta/cross-cell = zero owners (the hits are GDN
//! state-rollback and quantization-horizon laws — different domains
//! entirely); bitset/set-delta interest = zero owners (`gpu_04`'s hit is a
//! sign-matrix packing mention); quantized change gate = zero owners (the
//! hits are quantize-staging mechanics); substep/rate-derived = zero owners
//! (`entries_177`'s hit is the `ingest_prefill_substep` API name — different
//! sense); dual-ascent/adaptive-penalty/AVBD = ZERO hits corpus-wide.
//! Fixture preflight: `corpus/fixtures/b630_perf_fixtures.rs`, debug AND -O,
//! zero warnings.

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
        name: "a per-cell field sync that ships every cell's words raw pays the full word width per cell every frame — encode each cell as the delta against its ACKED baseline word (falling back to the previous cell's lane state in the same frame when no baseline has landed), carry a per-lane running delta so the SECOND-order residual (this delta minus the previous cell's delta of the same lane) rides the wire instead, and gate the residual with a same-value bool so coherent cells cost one bit and a divergence costs one signed zigzag residual".to_string(),
        category: "allocation".to_string(),
        buggy_code: r#"// NAIVE: every cell's changed words ship at FULL width every frame —
// a 14-lane field of u32 words costs 32 bits per changed word per cell,
// and a coherent field (neighbouring cells drifting the same direction)
// pays the same as an incoherent one: the wire cannot tell "more of the
// same" from "something new".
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
        fixed_code: r#"// FIXED: the baseline-delta codec with cross-cell residual prediction.
// Per lane (each cell's changed word vs its reference):
// 1. the reference = the ACKed BASELINE word when one has landed,
//    else the PREVIOUS CELL's lane state in the same frame (the
//    per-lane `prev` state persists across the diffs loop — it is the
//    previous CELL, never the previous tick);
// 2. the first-order delta d1 = word.wrapping_sub(reference);
// 3. if d1 equals the lane's running delta (prev_deltas[lane]) the
//    wire carries ONE BOOL (the coherence bit — the next cell drifted
//    exactly like the last);
// 4. else the wire carries the SECOND-ORDER residual
//    (d1 - prev_deltas[lane]) as a signed zigzag, and the running
//    delta absorbs d1.
// A same-mask-same-words cell repeats with ONE bool (the exact-repeat
// fast path). Coherent cells cost bits; divergence costs one residual.
fn write_cell_payloads(
    writer: &mut Writer,
    diffs: &[CellDiff],
    baseline: Option<&Field>,
) -> Result<(), Err> {
    let mut prev_lanes = [0u32; 14]; // per-lane: the previous CELL's word
    let mut prev_deltas = [0i32; 14]; // per-lane: the previous CELL's delta
    let mut has_prev = false;
    for d in diffs {
        let base_words = baseline.and_then(|f| f.get_cell(d.coord));
        for (lane, word) in d.changed_words() {
            let reference = base_words
                .map(|bw| bw[lane])
                .unwrap_or(prev_lanes[lane]); // no baseline yet: the previous CELL
            let d1 = word.wrapping_sub(reference) as i32;
            if d1 == prev_deltas[lane] {
                writer.write_bool(true)?; // the coherence bit: same delta as last cell
            } else {
                writer.write_bool(false)?;
                let residual = d1.wrapping_sub(prev_deltas[lane]);
                write_zigzag(writer, residual)?; // the second-order residual
                prev_deltas[lane] = d1;
            }
            prev_lanes[lane] = word;
        }
        has_prev = true;
    }
    let _ = has_prev;
    Ok(())
}
"#
        .to_string(),
        context_notes: Some("Grade B− — NotBenchable-by-domain (the validator prices neither a wire-byte axis nor a codec round-trip on a foreign netcode; the decision content is the REFERENCE-LADDER + COHERENCE-BIT encoding law). ⛔ THE LAW (crates/foreplay-net/src/causal_delta_sync.rs:743-876 `write_cell_word_payloads` + the zigzag codec :1061-1071, byte-verified at the pin 2df00741a6de via per-file extraction — the repo's docs/trajectories paths carry `:` and refuse every Windows tree operation, the extraction method disclosed). THE REFERENCE LADDER (the load-bearing half, byte-verified): `let ref_lo = base_words.map(|bw| (bw[w] & 0xFFFF) as u16).unwrap_or(prev_lanes[w * 2]);` — the reference for each changed word is the ACKED BASELINE word when the baseline field has landed for this cell, ELSE the per-lane `prev_lanes` state — and THE GATE r1 CORRECTION IS THE LAW: `prev_lanes`/`prev_deltas` are declared BEFORE the diffs loop and persist across it, so the no-baseline fallback is the PREVIOUS CELL in the same frame, never the previous tick — 'temporal inertia'/'velocity continuity' framings are STRICKEN (the gate's own rename). THE THREE-TIER EMISSION per changed word: (1) the coherence bit — `if d1 == prev_deltas[lo_idx] { write_bool(true) }` — the cell's first-order delta EQUALS the previous cell's delta of the same lane: the wire carries one bool, the decoder replays the running delta; (2) else the SECOND-ORDER residual — `write_signed_delta(writer, d1.wrapping_sub(prev_deltas[lo_idx]))` — the zigzag-coded difference OF the deltas, and `prev_deltas[lo_idx] = d1` absorbs it; (3) the equality-with-reference bool — `if lo == ref_lo { write_bool(false) }` skips the delta entirely when the word matches its reference. THE EXACT-REPEAT FAST PATH (byte-verified): a cell whose word_mask AND words are identical to the previous cell's ships ONE `write_bool(true)` — `let mut exact_repeat = has_prev_cell && d.word_mask == prev_word_mask;` + the word-by-word check. THE EPOCH WORD (w7): the high half compares against `target_epoch` and the low half rides the same prev/repeat ladder. THE ZIGZAG (the wire form, :1061-1071): `let zz = ((v << 1) ^ (v >> 31)) as u32; writer.write_compact_u32(zz)` — the sign bit moved to bit 0 so small-magnitude signed residuals compact to one byte. WHY CROSS-CELL (not temporal): neighbouring cells of a spatially coherent field drift the same direction in the same frame — the per-cell delta is nearly constant ACROSS cells, so the second-order residual is near-zero and the coherence bit fires; a per-tick reference would instead encode each cell's own drift, which is nowhere near as compressible. THE REGIME: per-cell/per-entity field sync over a spatially coherent grid (world-state replication, tile fields, chunk diffs). ANTI-REGIMES: incoherent cells (the residuals cost MORE than raw words — the source's own anti-regime; the encoder must measure the coherent fraction before arming); cells with no baseline AND no predecessor (the ladder has no rung — ship raw); high-entropy fields (the coherence bit never fires and the bool is pure overhead). THE DECODER SYMMETRY: `read_cell_word_payloads` mirrors the ladder bit-for-bit — the codec's correctness is the paired-walk, and a change to either side without the other is a silent corruption. DEDUP (greps at landing HEAD, hits READ): zero owners — the first member of a new io/netcode family (the research verdict); the hits are GDN state-rollback laws (gpu_08's delta-rule recurrences — a different domain entirely), quantization-horizon gates (gpu_08's lossy-offload boundary — a different axis), and incidental word matches. THE FAMILY SEED: C2 (the bitset interest) and C3 (the quantized gate) are the siblings landed this batch; the corpus's io/netcode surface was EMPTY before. FIXTURES ORIGINAL (f630_c1: the coherence arm [a linear-ramp field across cells: the coherence bit fires, the residual never grows], the divergence arm [a direction flip costs one residual and re-anchors], the baseline arm [the ACKed baseline replaces the previous-cell reference when present], the exact-repeat arm [same mask + same words = one bool], the zigzag arm [small signed residuals compact; the decode mirrors the encode]). CITE: xirtus/Foreplay @ 2df00741a6de -- crates/foreplay-net/src/causal_delta_sync.rs:743-876 (the codec ladder) + :1061-1071 (the zigzag), MPL-2.0. Batch 630 / Plan 635 T6 pool clause / Research 639 wave-2 addendum.".to_string()),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}

/// C2 — the bitset word-parallel set-delta interest (foreplay-net relay).
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
fn bitset_word_parallel_set_delta_interest() -> PerfRule {
    PerfRule {
        rule_id: "bitset-word-parallel-set-delta-interest".to_string(),
        name: "an observer's visibility delta computed with per-entity set operations (a BTreeSet/HashSet difference-intersection-difference per observer per frame) allocates and walks a tree per set op — pre-allocate ONE 64-bit-word bitset triple per observer (entered = curr & !prev, stayed = curr & prev, exited = prev & !curr in word-parallel AND/OR/XOR), fill curr from the spatial hash walk, and hand the consumer a borrowed zero-alloc view — while carrying the two oracle hazards the raw-index keying creates (NodeId vs slot index; a removed entity's stale prev bit)".to_string(),
        category: "allocation".to_string(),
        buggy_code: r#"// NAIVE: the visibility delta is computed with ALLOCATING SET OPS per
// observer per frame — the reference form: one BTreeSet (or HashSet)
// rebuilt per observer plus three fresh Vecs for entered/stayed/exited,
// every set op walking the tree and every returned row owning its
// allocation.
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
        fixed_code: r#"// FIXED: the word-parallel bitset triple, pre-allocated per observer,
// borrowed out zero-alloc. Curr fills from the spatial-hash walk (the
// bit keyed on the entity's RAW SLOT INDEX); the three delta words are
// pure bitwise ops; the consumer reads the borrowed view.
// THE HAZARDS ARE THE CONTRACT (both verified in-source):
// 1. the bitset keys on the entity's raw slot index — the consumer's
//    own state keys on NodeId; the mapping is the consumer's job, and
//    a consumer that treats the bit index as a NodeId reads the WRONG
//    entity (the oracle mismatch);
// 2. remove_entity does NOT clear the removed slot's bit in any
//    observer's prev_bits — a freed-and-reused index reads "stayed"
//    for every observer that saw the old occupant until the next
//    update_observer overwrites it (the slot-reuse hazard).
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
        context_notes: Some("Grade B− — NotBenchable-by-domain (the validator prices neither an observer-count allocation axis nor a set-op walk on a foreign relay; the decision content is the WORD-PARALLEL SET-DELTA law + the two oracle hazards, both verified in-source). ⛔ THE LAW (crates/foreplay-net/src/relay.rs:903-975 `update_observer` + the delta view :536-560, byte-verified at the pin 2df00741a6de): the visibility delta is THREE WORD-PARALLEL BITWISE OPS over pre-allocated per-observer bitsets — `self.entered_bits[w] = curr & !prev; self.stayed_bits[w] = curr & prev; self.exited_bits[w] = prev & !curr; self.prev_bits[base + w] = curr;` (relay.rs:955-959) — the doc comment names the identity verbatim: 'entered = curr & !prev', 'stayed = curr & prev', 'exited = prev & !curr' (:539-541); the view is BORROWED ('Borrowed zero-allocation visibility delta', :536) — the consumer reads `&[u64]` word slices, no per-frame heap allocation anywhere. THE CURR FILL: the spatial-hash walk (the intrusive chains — cell_heads/entity_next, the pre-allocated grid the struct declares 'Pre-allocated intrusive spatial hash grid') sets bits by the entity's RAW SLOT INDEX (`self.curr_bits[idx >> 6] |= 1u64 << (idx & 63)`). THE REFERENCE FORM (what this replaces): the HashSet build at :457-482 — `let entered: Vec<NodeId> = current.difference(prev).copied().collect();` ×3 with the cloned prev set — the research's alloc census: ONE BTreeSet + three Vecs PER OBSERVER PER FRAME. THE HAZARDS ARE THE CONTRACT (the gate's r1 notes, both verified): (1) THE ORACLE MISMATCH — the bitset keys on the raw slot index, the consumer-facing rows on NodeId; a consumer keying its own per-entity state by NodeId while reading the bit index reads the WRONG entity — the mapping layer is the consumer's job and the rule names it; (2) THE SLOT-REUSE STALENESS — `remove_entity` (:881-889) unlinks the entity and flips `entity_active` but does NOT clear the slot's bit in any observer's `prev_bits` (only `clear_observer`, the per-OBSERVER disconnect path, clears — :893-899); a freed-and-reused index reads 'stayed' for every observer that saw the old occupant until the next update overwrites it — the fixture's slot-reuse arm pins it. WHY WORD-PARALLEL: the three set relations are ONE pass of AND/AND-NOT/OR over u64 words — 64 entities per op vs a tree-walk per entity; the bitset stays warm (pre-allocated once per observer) and the borrow means the consumer's iteration is allocation-free too. THE REGIME: per-observer visibility/interest deltas over large entity populations with chunked spatial locality (AOI replication, subscription lattices, presence sets). ANTI-REGIMES: tiny entity counts (the bitset's fixed word_count per observer costs more than a 3-element set — the crossover is ~the word width); consumers that need the rows SORTED (the bitset yields index order — a NodeId-sorted consumer pays a sort the set form gave free); sparse populations over a huge index space (the word_count scales with max_entities, not visible count — a sparse fill walks dead words). DEDUP (greps at landing HEAD, hits READ): zero owners — the corpus's set-delta surface was EMPTY; gpu_04's bitset mention is a sign-matrix packing note (different axis); the AOI/interest family (riir-ai's aoi lanes) is a CONSUMER class, never a corpus rule. FIXTURES ORIGINAL (f630_c2: the delta-identity arm [the three relations exact over random curr/prev], the slot-reuse arm [remove without clearing → the next update reads 'stayed' — the hazard pinned], the oracle arm [the raw-index vs NodeId mapping is the consumer's — a mismatching consumer reads the wrong entity, typed in the arm], the zero-alloc arm [the borrowed view: no heap op per frame]). CITE: xirtus/Foreplay @ 2df00741a6de -- crates/foreplay-net/src/relay.rs:903-975 (update_observer: the walk + the three ops + the prev commit) + :536-560 (the borrowed delta view + the identity doc) + :881-889 (remove_entity — the no-clear hazard) + :893-899 (clear_observer — the per-observer clear that IS implemented), MPL-2.0. Batch 630 / Plan 635 T6 pool clause / Research 639 wave-2 addendum.".to_string()),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}

/// C3 — the quantized-grid change gate (`foreplay-net` `godot_multiplayer`).
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
fn quantized_grid_change_gate() -> PerfRule {
    PerfRule {
        rule_id: "quantized-grid-change-gate".to_string(),
        name: "a replication change-gate that compares source values in the full-precision domain sends updates for changes the wire cannot represent — compare both sides AFTER quantizing to the wire's own grid (the same min/max/bits quantize_to_u32 per property, per axis for vectors, per pack form for quats), so a delta that quantizes to the same code is not a change and a real change is never suppressed by a tolerance that outlives the grid".to_string(),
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
        fixed_code: r#"// FIXED: the gate compares IN THE WIRE'S DOMAIN — quantize both sides
// to the property's own grid (min/max/bits per property, per axis for
// vectors, per pack form for quats) and compare the CODES. A delta that
// quantizes to the same code is not a change; a code change is a real
// change, whatever the f64 epsilon says.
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
"#
        .to_string(),
        context_notes: Some("Grade C+ — NotBenchable-by-domain, suggestion-only decision content (the validator prices neither a wire-suppression axis nor a replication gate on a foreign netcode; the research verdict's own grade, carried). ⛔ THE LAW (crates/foreplay-net/src/godot_multiplayer.rs:1323-1350 `quantized_values_equal`, byte-verified at the pin 2df00741a6de): the change gate compares BOTH SIDES AFTER quantization to the property's own wire grid — `quantize_to_u32(*fa, min, max, bits).ok() == quantize_to_u32(*fb, min, max, bits).ok()` for scalars, per-axis for Vec3 (`(0..3).all(...)`, each axis its own min/max/bits), pack-form for quats (`pack_quat_smallest_three_48(*qa).ok() == ...`), and the catch-all falls back to plain equality for non-quantized properties. THE `.ok()` LADDER IS THE LAW: quantize_to_u32 returns a Result — an out-of-range or non-finite value refuses (.ok() → None) and None == None is TRUE (both sides refusing read as no-change — a pair of garbage inputs never spawns updates) while None == Some(c) is a change (one side representable, the other not — the wire moved). WHY THE GRID (not a tolerance): the tolerance is a full-precision fiction the wire does not honor — the decoder receives quantized codes, so the ONLY decision content is 'will the transmitted code differ'; a source delta inside any f64 epsilon but straddling a quantize boundary IS a visible client move and must ship; a delta outside every epsilon but inside one code bucket IS invisible and must not. THE REGIME: replication/property-sync change gates whose wire format is quantized (per-property min/max/bits grids, packed quaternion forms). ANTI-REGIMES: full-precision wires (compare raw — the grid adds nothing); encoders whose quantization is stateful/delta-coded across frames (the gate must share the encoder's state — a per-frame grid gate would mis-fire); properties with per-recipient grids (the gate is per-property-config, keyed on the SAME config the encoder uses). THE ADJACENT FAMILY: the quantize-staging mechanics (B20, kernel_opt) own HOW the quantize work executes; the placement rules own WHERE lossy stages sit; THIS rule owns the COMPARISON DOMAIN of a change gate — compose-cite, never merge. DEDUP (greps at landing HEAD, hits READ): zero owners — the change-gate-on-quantized-grid axis is empty; the quantize hits are staging-mechanics rules. FIXTURES ORIGINAL (f630_c3: the grid arm [a delta inside any sane epsilon but straddling a code boundary → the gate fires], the bucket arm [a delta outside the epsilon but inside one bucket → the gate holds], the refuse arm [both sides non-finite → no-change, not a storm], the mixed arm [one side refusing → a change], the axis arm [per-axis grids gate independently]). CITE: xirtus/Foreplay @ 2df00741a6de -- crates/foreplay-net/src/godot_multiplayer.rs:1323-1350 (the gate + the three grid forms + the catch-all), MPL-2.0. Batch 630 / Plan 635 T6 pool clause / Research 639 wave-2 addendum.".to_string()),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}
