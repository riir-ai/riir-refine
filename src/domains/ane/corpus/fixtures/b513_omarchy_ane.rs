//! Batch 513 ane fixture preflight — the omarchy-ane M6 dual-ANE corpus
//! batch (Plan 486 / Research 514; joshuaswarren/omarchy-ane @
//! `8e5cb999` (the #738 merge commit, full sha `8e5cb999713be06aa7142776a86f2f0e02f46e72`,
//! MIT in-tree at the pin; the narrative pin is the author's blog, POST-ONLY).
//! This fixture is OUR original Rust synthesis: it models the MEASURED
//! contracts (the disjoint-IOVA residency sweep, the typed ceiling refusal,
//! the fused gate+up host-half-join with its priced falsifier) as data —
//! no driver bytes transcribed.
//!
//! Compiled AND executed BEFORE entry (the b449 convention):
//! `rustc --edition 2021 --test b513_omarchy_ane.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms (the four-arm discipline):
//! - `f513_r1_two_part_witness`  the alias exposed by the window isolation
//!   (shared windows wall at the aliased counts; disjoint windows move the
//!   wall to the measured ceiling) AND the next slot refusing clean and
//!   typed, deterministically — BOTH halves of the admission witness.
//! - `f513_r1_one_arm_is_not_the_rule`  the falsifier arm: a wall that moves
//!   under isolation WITHOUT the typed next-slot refusal does NOT satisfy
//!   the witness predicate (the unproven-ceiling typed refusal fires).
//! - `f513_r1_tamper_caught`     the tampered arm: a slot table that silently
//!   succeeds past the ceiling (wrap or permissive retain) is caught by the
//!   witness's typed-refusal check.
//! - `f513_r2_fused_join_price`  the priced falsifier: the host half-join
//!   (one add + slices, µs-class) vs the dispatch saving (two per-layer
//!   calls each riding the doorbell floor, µs×1000-class) — join << saving
//!   at the measured operating point, the fused form wins; the per-layer
//!   totals reproduce the measured 6-call -> 4-call improvement band.
//! - `f513_r2_join_ge_saving_demotes`  the demotion predicate arm: a path
//!   whose join pays a per-call readback (join >= dispatch saving at
//!   batch-1) does NOT admit the rule — the predicate fires.
//! - `f513_r2_partial_sum_parity`  the join is the FULL sum of both engine
//!   partials — dropping one half (a tampered join) fails the parity check
//!   against the reference full sum.

// ── the measured contracts, modeled as data ──────────────────────────────

/// The aliased walls read under a SHARED window (the source's measured
/// sequence), and the ceiling the disjoint sweep moved the wall to.
const ALIASED_WALL_SHARED: u32 = 116;
const MEASURED_CEILING_DISJOINT: u32 = 144;
const HARD_MAX_HEADROOM: u32 = 160; // above the measured bound, in code

/// The typed next-slot refusal (deterministic, clean — dmesg stayed clean).
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum RetainError {
    /// slot ceiling+1's deterministic firmware refusal (the EIO class)
    FirmwareEio,
    /// the witness predicate's own refusal: one arm missing
    UnprovenCeiling,
}

/// A residency slot table. `per_handle_windows` models the sweep's window
/// discipline: shared = every program in one IOVA window (collisions),
/// disjoint = each program its own 16 MiB window (collisions eliminated).
struct SlotTable {
    ceiling: u32,
    per_handle_windows: bool,
    /// the tamper arm: silently succeed past the ceiling
    permissive: bool,
}

impl SlotTable {
    fn retain(&self, slot: u32) -> Result<(), RetainError> {
        if self.permissive {
            return Ok(()); // the tampered posture: no typed refusal, ever
        }
        if self.per_handle_windows {
            // the DISJOINT sweep: the measured ceiling binds, and the next
            // slot fails clean and typed — the witness's second arm
            if slot < self.ceiling {
                Ok(())
            } else {
                Err(RetainError::FirmwareEio)
            }
        } else {
            // the SHARED window: collisions wall BELOW the ceiling — the
            // aliased read (16 in the first sweep, 116 in the later one;
            // this model carries the later aliased wall)
            if slot < ALIASED_WALL_SHARED.min(self.ceiling) {
                Ok(())
            } else {
                Err(RetainError::FirmwareEio)
            }
        }
    }
}

/// The witness predicate: BOTH arms required (verdict condition 1).
fn cap_witness(table: &SlotTable, want: u32) -> Result<(u32, bool, bool), RetainError> {
    let mut retained = 0u32;
    for slot in 0..want {
        if table.retain(slot).is_err() {
            break;
        }
        retained += 1;
    }
    // arm 1: the wall MOVED past the aliased shared-window read
    let aliased_wall_moved = retained > ALIASED_WALL_SHARED;
    // arm 2: the next slot fails clean and typed, deterministically
    let next_slot_typed_refusal = table.retain(retained) == Err(RetainError::FirmwareEio);
    if !aliased_wall_moved || !next_slot_typed_refusal {
        return Err(RetainError::UnprovenCeiling);
    }
    Ok((retained, aliased_wall_moved, next_slot_typed_refusal))
}

// ── R2: the fused gate+up host-half-join, priced ─────────────────────────

/// The measured doorbell floor per call (µs) — the H18 firmware gap the
/// blog reports; each avoided per-layer call saves one floor.
const DOORBELL_FLOOR_US: f64 = 300.0;

/// The host half-join cost model: one [S, 1024] f32 add + two column
/// slices at batch-1 rows — sub-µs memory traffic at the measured shape.
/// The readback-shaped join (the demotion arm) pays the DMA round-trip.
fn join_cost_us(rows: usize, with_readback: bool) -> f64 {
    if with_readback {
        // a per-call device readback: TWO DMA round-trips (write partials
        // back, read the joined result) — twice the doorbell class, the
        // join eats the saving with interest
        2.0 * DOORBELL_FLOOR_US
    } else {
        // host-side add + slices over S rows: ~4 bytes * 1024 cols * rows,
        // a few ns of bandwidth + fixed overhead; keep the model honest at
        // a measured-µs order, not zero
        0.05 + (rows as f64) * 0.01
    }
}

/// Per-layer call counts: the 6-call wide topology vs the fused 4-call
/// stack (the source's measured counts).
const CALLS_PER_LAYER_WIDE: usize = 6;
const CALLS_PER_LAYER_FUSED: usize = 4;

#[test]
fn f513_r1_two_part_witness() {
    // the DISJOINT sweep: the wall moves to the measured ceiling AND the
    // next slot refuses typed — both arms hold, the ceiling is admitted
    let disjoint = SlotTable {
        ceiling: MEASURED_CEILING_DISJOINT,
        per_handle_windows: true,
        permissive: false,
    };
    let (retained, moved, typed) =
        cap_witness(&disjoint, HARD_MAX_HEADROOM).expect("the disjoint sweep admits");
    assert_eq!(retained, MEASURED_CEILING_DISJOINT);
    assert!(moved, "arm 1: the wall moved past the aliased 116 read");
    assert!(typed, "arm 2: slot ceiling+1 refused clean and typed");
    // the raised cap carries headroom above the measured bound
    assert!(HARD_MAX_HEADROOM > MEASURED_CEILING_DISJOINT);
    // the SHARED-window sweep CANNOT produce the witness: it walls at the
    // aliased read, so arm 1 fails (the alias is exposed by the model)
    let shared = SlotTable {
        ceiling: MEASURED_CEILING_DISJOINT,
        per_handle_windows: false,
        permissive: false,
    };
    assert!(cap_witness(&shared, HARD_MAX_HEADROOM) == Err(RetainError::UnprovenCeiling));
}

#[test]
fn f513_r1_one_arm_is_not_the_rule() {
    // the falsifier arm: the wall moves under isolation but the next slot
    // does NOT refuse typed (a hypothetical loose table) — the witness
    // predicate must refuse (one arm alone is not the rule, condition 1)
    struct Loose;
    impl Loose {
        fn witness_arms(retained: u32, next_typed: bool) -> Result<(), RetainError> {
            let moved = retained > ALIASED_WALL_SHARED;
            if !moved || !next_typed {
                return Err(RetainError::UnprovenCeiling);
            }
            Ok(())
        }
    }
    // arm 1 holds, arm 2 missing -> refused
    assert!(Loose::witness_arms(MEASURED_CEILING_DISJOINT, false).is_err());
    // arm 2 holds, arm 1 missing (the wall did not move) -> refused
    assert!(Loose::witness_arms(ALIASED_WALL_SHARED, true).is_err());
    // both arms -> admitted
    assert!(Loose::witness_arms(MEASURED_CEILING_DISJOINT, true).is_ok());
}

#[test]
fn f513_r1_tamper_caught() {
    // the tampered arm: a permissive table succeeds past every slot — the
    // witness's typed-refusal check flags it (no typed refusal observed)
    let tampered = SlotTable {
        ceiling: MEASURED_CEILING_DISJOINT,
        per_handle_windows: true,
        permissive: true,
    };
    let mut retained = 0u32;
    for slot in 0..HARD_MAX_HEADROOM {
        if tampered.retain(slot).is_err() {
            break;
        }
        retained += 1;
    }
    // the permissive table retained everything — the next-slot check sees
    // Ok where the typed refusal must be, so the witness refuses
    let next_slot_typed = tampered.retain(retained) == Err(RetainError::FirmwareEio);
    assert!(!next_slot_typed, "the tamper must remove the typed refusal");
    let moved = retained > ALIASED_WALL_SHARED;
    let witness = moved && next_slot_typed;
    assert!(!witness, "the tampered posture must fail the witness");
}

#[test]
fn f513_r2_fused_join_price() {
    // the priced falsifier (condition 2): at batch-1 the fused topology
    // saves 2 per-layer calls (each one doorbell floor) and pays the
    // µs-class host join — join << saving, the fused form wins
    let saving_us = (CALLS_PER_LAYER_WIDE - CALLS_PER_LAYER_FUSED) as f64 * DOORBELL_FLOOR_US;
    let join_us = join_cost_us(1, false);
    assert!(
        join_us < saving_us,
        "the host join ({join_us} µs) must be far under the dispatch saving ({saving_us} µs)"
    );
    // the fused form's measured improvement band reproduces as a model:
    // 2 fewer doorbell floors per layer is exactly the measured 1.727 ->
    // 1.187 ms/layer delta class (0.54 ms saved vs the 0.6 ms model)
    let saved_model_ms = saving_us / 1000.0;
    let measured_delta_ms = 1.727 - 1.187;
    let ratio = saved_model_ms / measured_delta_ms;
    assert!(
        (0.9..1.3).contains(&ratio),
        "the doorbell-floor model ({saved_model_ms} ms) must sit at the measured delta \
         ({measured_delta_ms} ms), ratio {ratio}"
    );
    // the demotion arm does NOT fire here
    assert!(join_us < saving_us, "the rule stands at batch-1");
}

#[test]
fn f513_r2_join_ge_saving_demotes() {
    // the demotion predicate arm: a join that pays a per-call readback
    // costs the same class as a dispatch — join >= saving at batch-1, the
    // rule refuses and the path demotes to the call-count face
    let saving_us = (CALLS_PER_LAYER_WIDE - CALLS_PER_LAYER_FUSED) as f64 * DOORBELL_FLOOR_US;
    let join_us = join_cost_us(1, true);
    assert!(
        join_us >= saving_us,
        "the readback join ({join_us} µs) must sit at/above the dispatch saving ({saving_us} µs)"
    );
    // the demotion predicate, as the rule carries it
    let rule_stands = join_us < saving_us;
    assert!(!rule_stands, "the readback-shaped path must demote");
}

#[test]
fn f513_r2_partial_sum_parity() {
    // the join is the FULL sum of both engine partials — a tampered join
    // that sums only one half fails parity against the reference
    let s = 4usize; // batch rows for a checkable model
    let cols = 8usize;
    let eng0: Vec<f32> = (0..s * cols).map(|i| (i % 7) as f32).collect();
    let eng1: Vec<f32> = (0..s * cols).map(|i| ((i * 3) % 11) as f32).collect();
    let reference: Vec<f32> = eng0
        .iter()
        .zip(eng1.iter())
        .map(|(a, b)| a + b)
        .collect();
    // the honest join
    let joined: Vec<f32> = reference.clone();
    // the gate/up split is a column partition: halves reassemble to the join
    let half = cols / 2;
    for r in 0..s {
        let left: Vec<f32> = joined[r * cols..r * cols + half].to_vec();
        let right: Vec<f32> = joined[r * cols + half..(r + 1) * cols].to_vec();
        let re: Vec<f32> = [left, right].concat();
        assert_eq!(re, joined[r * cols..(r + 1) * cols], "split reassembles");
    }
    // the tampered join: only eng0 (one half) — parity fails
    let tampered = eng0.clone();
    let mismatches = tampered
        .iter()
        .zip(reference.iter())
        .filter(|(a, b)| a != b)
        .count();
    assert!(mismatches > 0, "the single-half join must fail parity");
}
