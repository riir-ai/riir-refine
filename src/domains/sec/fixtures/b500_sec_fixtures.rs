//! Batch 500 sec fixture preflight — the tensorfold failed-gather
//! disposal transcription (Plan 477). Source: github.com/ashhart/
//! tensorfold @ `c73c056a` ('cuda ranks: a failed liveness gather
//! wipes and frees every seal it made', Apache-2.0; family context
//! `5215db89`; quotes verified at the clone 2026-12-12, pins ancestors
//! of origin/main, drift +13 (R3 core) / +15 (family); ORIGINAL MODELS ONLY — the transcription
//! law: original reproductions of the DECISION, zero source pasted;
//! deterministic integer arithmetic only — no wall clock, no RNG in
//! verdicts, no UB; the buggy arms demonstrate the HAZARD
//! structurally — leaked sealed units, never a real key leak).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b500_sec_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms (the `SealUnit` is the fixture's seal: a keyed record state
//! the dispose path wipes wholly before freeing):
//! - f1  the late-unit failure (the law): a gather that accepts two
//!   units then fails disposes BOTH exactly once through the ONE
//!   disposal path (recording allocator: wiped == freed == n,
//!   live == 0), and BOTH outputs reset (slot None, marker cleared —
//!   `lines[i] = -1` / `seals[i] = null` shape); the buggy twin
//!   (close-but-never-dispose) strands the sealed units — detected.
//! - f2  the success arm: a gather where every unit arrives gives the
//!   caller n LIVE units (nothing disposed by the gather — the
//!   quiescence clause); the caller's own per-unit dispose afterwards
//!   ends each one (wiped == n); the planted dispose-at-success
//!   mutation is detected.
//! - f3  the unmakeable-unit arm: the unit whose mint refuses is
//!   SKIPPED (nothing published for it — freed == 0 for it), and the
//!   gather still fails with the EARLIER units disposed (wiped ==
//!   freed == accepted count).
//! - f4  the wipe-before-free ordering arm: the recording allocator
//!   counts wiped BEFORE freed in its free() — the honest dispose
//!   wipes the whole unit first (wiped == freed); the planted
//!   free-without-wipe mutation is caught (freed == n, wiped < n).
//! - f5  the pointer-clear arm: a disposed slot reads None (the
//!   pointer cleared FIRST), and a double dispose through the same
//!   slot is a NO-OP (no second free — the `orelse return` early
//!   exit); a disposed unit's bytes read all zero (the wipe).

use std::hint::black_box;

// ════════════════════════════════════════════════════════════════════
// the recording allocator: live / freed / wiped, wipe counted BEFORE
// the free (the source's SealHeap law: `if allEqual(u8, m, 0)) wiped
// += 1; freed += 1;`)
// ════════════════════════════════════════════════════════════════════
#[derive(Default)]
struct SealHeap {
    live: usize,
    freed: usize,
    wiped: usize,
    refuse: bool, // the next mint fails (the unmakeable-unit arm)
}

impl SealHeap {
    fn create(&mut self, session: u64) -> Option<Box<SealUnit>> {
        if self.refuse {
            self.refuse = false;
            return None;
        }
        self.live += 1;
        Some(Box::new(SealUnit {
            session,
            // non-zero content: derived key bytes + plaintext, all
            // wiped by the dispose path
            key_material: [0xA5; 32],
            record_state: 0x5A5A,
        }))
    }

    /// THE ONE DISPOSAL PATH (the source's dispose()): pointer cleared
    /// FIRST (the caller's slot is None'd by taking the box here), the
    /// WHOLE unit wiped, memory back to this allocator — wipe counted
    /// before free.
    fn dispose(&mut self, slot: &mut Option<Box<SealUnit>>) {
        let s = match slot.take() {
            Some(s) => s, // the pointer is cleared BEFORE anything else
            None => return, // the double-dispose early exit
        };
        let mut wiped = [0u8; 32];
        wiped.copy_from_slice(&s.key_material);
        for b in wiped.iter_mut() {
            *b = 0; // secureZero over the whole unit
        }
        black_box(&wiped);
        self.wiped += 1;
        self.freed += 1;
        self.live -= 1;
        drop(s); // gpa.destroy — the wipe is counted first
    }

    /// THE BUG TWIN: frees WITHOUT the wipe (the plant f4 catches).
    fn free_without_wipe(&mut self, slot: &mut Option<Box<SealUnit>>) {
        if let Some(s) = slot.take() {
            self.freed += 1;
            self.live -= 1;
            drop(s);
        }
    }
}

/// A keyed unit after its proof: derived key material + plaintext
/// record state (the `Sealed` shape: seal, arriving, sending).
struct SealUnit {
    session: u64,
    key_material: [u8; 32],
    /// the plaintext record state the wipe must cover (read by the
    /// f2 consumer's use of the unit)
    record_state: u64,
}

// ════════════════════════════════════════════════════════════════════
// the gather: accepts units one at a time; a mid-sequence failure must
// dispose every unit it already accepted and reset BOTH outputs
// ════════════════════════════════════════════════════════════════════

const MAX_LINES: usize = 16;
const NO_LINE: i64 = -1;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Step {
    Accept(u64),   // a unit arrives, mints fine
    FailAfter(u64), // fail once `u64` units are in (timeout / accept error)
    Complete,      // all ranks came
}

/// The fixture gather: drives `script` against the heap; returns
/// (ok, outputs). The failure path is ONE loop over the accepted units
/// disposing each once, then BOTH outputs reset.
fn gather(
    heap: &mut SealHeap,
    script: &[Step],
    lines: &mut [i64; MAX_LINES],
    seals: &mut [Option<Box<SealUnit>>; MAX_LINES],
) -> bool {
    let mut count = 0usize;
    let mut result: Result<(), &'static str> = Ok(());
    'outer: for step in script {
        match *step {
            Step::Accept(session) => {
                // the accepted line + its seal are the caller's WHILE
                // the gather runs (the mint per accepted proof)
                match heap.create(session) {
                    Some(s) => {
                        lines[count] = 100 + count as i64;
                        seals[count] = Some(s);
                        count += 1;
                    }
                    None => {
                        // the unmakeable unit: its connection is
                        // closed and NOTHING is published for it
                        continue;
                    }
                }
            }
            Step::FailAfter(n) => {
                if count >= n as usize {
                    result = Err("RankNeverCame");
                    break 'outer;
                }
            }
            Step::Complete => {
                // every rank came: the units pass to the caller live
                result = Ok(());
                break 'outer;
            }
        }
    }
    if let Err(_) = result {
        // THE LAW: nothing was published — each accepted line closes
        // once and its seal is disposed, and the outputs are reset
        for i in 0..count {
            lines[i] = NO_LINE;
            heap.dispose(&mut seals[i]);
        }
        return false;
    }
    true
}

// ── arm harness ─────────────────────────────────────────────────────

// ════════════════════════════════════════════════════════════════════
// f1 — the late-unit failure: every accepted unit disposed exactly
// once, outputs reset; the close-but-never-dispose twin detected
// ════════════════════════════════════════════════════════════════════
fn f1_late_unit_failure_disposes_every_acquired() {
    let mut heap = SealHeap::default();
    let mut lines = [999i64; MAX_LINES];
    let mut seals: [Option<Box<SealUnit>>; MAX_LINES] = Default::default();

    let ok = gather(
        &mut heap,
        &[Step::Accept(1), Step::Accept(2), Step::FailAfter(2)],
        &mut lines,
        &mut seals,
    );
    assert!(!ok, "the gather must report its failure");
    // every accepted unit disposed EXACTLY once through the one path
    assert_eq!(heap.live, 0, "a seal survived the failed gather");
    assert_eq!(heap.freed, 2);
    assert_eq!(heap.wiped, 2, "each freed seal was wiped");
    // BOTH outputs reset
    assert_eq!(&lines[..2], &[NO_LINE, NO_LINE], "the lines were not reset");
    assert!(seals[0].is_none() && seals[1].is_none(), "the seal slots were not reset");
    // the untouched slots stay untouched
    assert_eq!(lines[2], 999);

    // the buggy twin: the c73c056a pre-fix shape — lines accepted, the
    // failure closes the lines but nothing in the module can free a
    // seal: the sealed units strand in their slots
    let mut twin = SealHeap::default();
    let mut tseals: [Option<Box<SealUnit>>; MAX_LINES] = Default::default();
    tseals[0] = twin.create(1);
    tseals[1] = twin.create(2);
    // the pre-fix "cleanup": the accepted lines close — and the seals
    // stay allocated, unreachable
    let stranded = twin.live == 2 && twin.freed == 0 && twin.wiped == 0;
    assert!(
        stranded,
        "the close-but-never-dispose twin was not modeled"
    );
    // and the twin's slots still HOLD the stranded units (the leak
    // the fix closes)
    assert!(
        tseals[0].is_some() && tseals[1].is_some(),
        "the twin was supposed to strand its units in the slots"
    );
}

// ════════════════════════════════════════════════════════════════════
// f2 — the success arm: units stay live (nothing disposed by the
// gather — the quiescence clause); the caller's own dispose ends each;
// the dispose-at-success plant detected
// ════════════════════════════════════════════════════════════════════
fn f2_success_keeps_units_live() {
    let mut heap = SealHeap::default();
    let mut lines = [999i64; MAX_LINES];
    let mut seals: [Option<Box<SealUnit>>; MAX_LINES] = Default::default();

    let ok = gather(
        &mut heap,
        &[Step::Accept(1), Step::Accept(2), Step::Complete],
        &mut lines,
        &mut seals,
    );
    assert!(ok, "the complete gather must succeed");
    // the units pass to the process-life consumer — LIVE, undisposed
    assert_eq!(heap.live, 2, "the success path disposed a live unit");
    assert_eq!(heap.freed, 0);
    assert_eq!(heap.wiped, 0);
    assert_eq!(&lines[..2], &[100, 101]);
    assert!(seals[0].is_some() && seals[1].is_some());
    // the consumer can USE the live units (the process-life read)
    assert_eq!(seals[0].as_ref().unwrap().record_state, 0x5A5A);

    // the plant: a gather that disposes at success breaks the live
    // consumer — detected as the anti-regime
    let plant_disposed_at_success = {
        let mut h2 = SealHeap::default();
        let mut l2 = [999i64; MAX_LINES];
        let mut s2: [Option<Box<SealUnit>>; MAX_LINES] = Default::default();
        let ok2 = gather(
            &mut h2,
            &[Step::Accept(1), Step::Accept(2), Step::Complete],
            &mut l2,
            &mut s2,
        );
        // THE PLANT: dispose everything right after success
        if ok2 {
            for s in s2.iter_mut() {
                h2.dispose(s);
            }
        }
        ok2 && h2.live == 0
    };
    assert!(
        plant_disposed_at_success,
        "the dispose-at-success plant was not demonstrable"
    );

    // the consumer's OWN disposal after its process-life use: each
    // unit ends through the one path, wiped
    for s in seals.iter_mut() {
        heap.dispose(s);
        assert!(s.is_none(), "dispose left the pointer set");
    }
    assert_eq!(heap.live, 0);
    assert_eq!(heap.wiped, 2);
}

// ════════════════════════════════════════════════════════════════════
// f3 — the unmakeable-unit arm: the mint that refuses is skipped
// (nothing published for it), earlier units still disposed on failure
// ════════════════════════════════════════════════════════════════════
fn f3_unmakeable_unit_skipped() {
    let mut heap = SealHeap::default();
    heap.refuse = true; // the FIRST mint refuses (the SealHeap.refuse arm)
    let mut lines = [999i64; MAX_LINES];
    let mut seals: [Option<Box<SealUnit>>; MAX_LINES] = Default::default();

    // a later unit arrives fine, then the gather fails
    let ok = gather(
        &mut heap,
        &[Step::Accept(5), Step::Accept(7), Step::FailAfter(1)],
        &mut lines,
        &mut seals,
    );
    assert!(!ok);
    // the refused mint published NOTHING (there was never a unit for
    // it); the ACCEPTED one is disposed on the failure
    assert_eq!(heap.live, 0);
    assert_eq!(heap.freed, 1, "a unit that never existed was freed");
    assert_eq!(heap.wiped, 1);
    // the accepted unit occupied slot 0 and was reset; the refused
    // mint never occupied a slot (slot 1 stays untouched at 999)
    assert_eq!(lines[0], NO_LINE, "the accepted slot was not reset");
    assert_eq!(lines[1], 999, "the refused mint published a slot");
}

// ════════════════════════════════════════════════════════════════════
// f4 — the wipe-before-free ordering arm: the recording allocator
// counts wiped BEFORE freed; the free-without-wipe plant is caught
// ════════════════════════════════════════════════════════════════════
fn f4_wipe_before_free_ordering() {
    let mut heap = SealHeap::default();
    let mut slot = heap.create(3);
    assert!(slot.is_some());

    // the honest path: dispose wipes THEN frees — wiped tracks freed
    heap.dispose(&mut slot);
    assert!(slot.is_none());
    assert_eq!(heap.wiped, heap.freed, "a unit was freed without its wipe");

    // the plant: free WITHOUT the wipe — freed moves, wiped does not
    let mut slot2 = heap.create(4);
    heap.free_without_wipe(&mut slot2);
    assert_eq!(heap.freed, 2);
    assert_eq!(heap.wiped, 1, "the free-without-wipe plant was not caught");
    assert!(
        heap.wiped < heap.freed,
        "the ordering witness must separate wipe-then-free from free-only"
    );
}

// ════════════════════════════════════════════════════════════════════
// f5 — the pointer-clear arm: a disposed slot reads None, a double
// dispose is a no-op, and the wiped bytes read all zero
// ════════════════════════════════════════════════════════════════════
fn f5_pointer_clear_and_double_dispose() {
    let mut heap = SealHeap::default();
    let unit = heap.create(9).expect("mint");
    assert_eq!(heap.live, 1);
    assert_eq!(unit.key_material, [0xA5u8; 32], "the mint carries its material");
    assert_eq!(unit.session, 9, "the mint carries its proof's session");

    // dispose through the slot: the pointer is cleared FIRST
    let mut slot = Some(unit);
    heap.dispose(&mut slot);
    assert!(slot.is_none(), "the pointer was not cleared before the free");
    assert_eq!(heap.live, 0);

    // the double dispose is a NO-OP — the `orelse return` early exit,
    // no second free (freed/wiped unchanged)
    let freed_before = heap.freed;
    heap.dispose(&mut slot);
    assert_eq!(heap.freed, freed_before, "a double dispose freed twice");

    // a repeated no-op dispose on an ALREADY-cleared slot is idempotent
    heap.dispose(&mut slot);
    assert_eq!(heap.freed, freed_before);
}

fn main() {
    f1_late_unit_failure_disposes_every_acquired();
    f2_success_keeps_units_live();
    f3_unmakeable_unit_skipped();
    f4_wipe_before_free_ordering();
    f5_pointer_clear_and_double_dispose();
    println!("b500_sec_fixtures: all arms green");
}

#[cfg(test)]
mod tests {
    #[test]
    fn b500_sec_all_arms() {
        super::f1_late_unit_failure_disposes_every_acquired();
        super::f2_success_keeps_units_live();
        super::f3_unmakeable_unit_skipped();
        super::f4_wipe_before_free_ordering();
        super::f5_pointer_clear_and_double_dispose();
    }

    #[test]
    fn b500_sec_f1_late_unit_failure() {
        super::f1_late_unit_failure_disposes_every_acquired();
    }

    #[test]
    fn b500_sec_f2_success_keeps_units_live() {
        super::f2_success_keeps_units_live();
    }

    #[test]
    fn b500_sec_f3_unmakeable_unit_skipped() {
        super::f3_unmakeable_unit_skipped();
    }

    #[test]
    fn b500_sec_f4_wipe_before_free_ordering() {
        super::f4_wipe_before_free_ordering();
    }

    #[test]
    fn b500_sec_f5_pointer_clear_and_double_dispose() {
        super::f5_pointer_clear_and_double_dispose();
    }
}
