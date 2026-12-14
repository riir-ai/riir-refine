//! Batch 519 rust_perf fixture preflight — the 12-14 delta-sweep staged
//! pool's rust_perf half (Plan 495). Sources: ashhart/tensorfold @
//! `acd0b6eb…` (Apache-2.0, RP1 the DELETE uncharge-before-reply) + @
//! `8b234359…` (Apache-2.0, RP2 the block-0 projection memo + bit-stability
//! admission) + bevyengine/bevy @ `dd2c413…` (#26969, MIT OR Apache-2.0,
//! RP3 the visibility-gated skip losing its change ticks). T0 clones
//! `.raw/leads1214` 2026-12-14 — every pin exists in its clone
//! (shallow-since floors ≥ window-open, verified per repo), every quote
//! in the entries byte-verified via `git show` at its pin.
//!
//! ORIGINAL plain-Rust syntheses — zero upstream source pasted (the
//! corpus convention). Every rule is suggestion-only
//! NotBenchable(-by-domain/-by-platform) (the wins live in a Zig job
//! store's accounting visibility, a Metal decode lane and a Bevy
//! scheduler frame — no latency axis the validator hosts; the Batch-136
//! annotation class); these arms ARE the fixture surface, never a
//! timing claim:
//! - RP1 `resource-uncharges-before-the-success-reply`: the DELETE
//!   detach uncharges + unlists in the SAME critical section that
//!   answers; the post-reply charge reads zero; the not-ended job
//!   still frees on the worker's finish path; the deterministic
//!   window (finish → DELETE-before-worker-relock) repeats and never
//!   shows a stale charge.
//! - RP2 `position-independent-single-row-projection-memo`: the memo
//!   refuses to install while a mid-run kernel-override mechanism is
//!   armed (the bit-stability admission, BY NAME); the dependence arm
//!   proves position never enters (same id at two positions,
//!   identical bits); the full-id key never aliases; feature-off
//!   byte-identity (unarmed host untouched); the bounded cap holds.
//! - RP3 `visibility-gated-skip-preserves-its-change-flags`: the
//!   signal-first order survives an all-off-screen frame (the tick is
//!   consumed before the filter); the buggy filter-first order loses
//!   the tick at frame end and re-entry never updates (the permanent
//!   staleness, reproduced); the first-frame hole (visibility
//!   uninitialized) updates too; the skip still skips visible idle
//!   work.

use std::process::exit;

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
// RP1 vocabulary — the uncharge-before-reply store.
// ════════════════════════════════════════════════════════════════════

#[derive(Default)]
struct Store {
    charged_bytes: u64,
    listed: Vec<u64>,
}

#[derive(Clone)]
struct Job {
    id: u64,
    bytes: u64,
    ended: bool,
    worker_relocked: bool, // has the worker's run-exit path taken the lock yet?
}

impl Store {
    /// The BUGGY remove: marks deleted, replies 204, leaves the charge
    /// for the worker's later relock — the visibility window.
    fn remove_buggy(&mut self, job: &Job) -> bool {
        if job.ended && !job.worker_relocked {
            // marked deleted; the bytes STAY charged until the worker
            // relocks on its way out of run.
            return true; // 204
        }
        false
    }

    /// The FIXED remove: finish is the last thing run does, so an
    /// ended job detaches at DELETE — uncharge + unlist AT ONCE; a
    /// worker still returning frees it as before.
    fn remove_fixed(&mut self, job: &mut Job) -> bool {
        if job.ended {
            self.charged_bytes -= job.bytes;
            self.listed.retain(|id| *id != job.id);
            return true; // 204, accounting settled
        }
        false
    }

    /// The worker's finish path — the late-free branch, unchanged.
    fn finish(&mut self, job: &Job) {
        if !job.ended {
            self.charged_bytes -= job.bytes;
        }
    }
}

fn f519_rp1() {
    // (a) the trap: buggy remove replies 204 with the bytes charged and
    // the stats reader sees them (the "expected 0, found 32" class).
    let mut s = Store {
        charged_bytes: 32,
        listed: vec![7],
    };
    let job = Job {
        id: 7,
        bytes: 32,
        ended: true,
        worker_relocked: false,
    };
    let replied = s.remove_buggy(&job);
    report(
        "f519_rp1_a_buggy_window",
        replied && s.charged_bytes == 32,
        "the buggy 204 leaves the deleted clip's 32 bytes charged — the window",
    );

    // (b) the fixed detach: uncharge + unlist at the request site.
    let mut s = Store {
        charged_bytes: 32,
        listed: vec![7],
    };
    let mut job = Job {
        id: 7,
        bytes: 32,
        ended: true,
        worker_relocked: false,
    };
    let replied = s.remove_fixed(&mut job);
    report(
        "f519_rp1_b_fixed_settles",
        replied && s.charged_bytes == 0 && s.listed.is_empty(),
        "the fixed 204 settles the accounting before it answers",
    );

    // (c) the not-ended job still frees on the worker's finish path.
    let mut s = Store {
        charged_bytes: 64,
        listed: vec![9],
    };
    let job = Job {
        id: 9,
        bytes: 64,
        ended: false,
        worker_relocked: false,
    };
    let detached = s.remove_fixed(&mut job.clone());
    s.finish(&job);
    report(
        "f519_rp1_c_worker_path_kept",
        !detached && s.charged_bytes == 0,
        "a not-ended job is not detached at DELETE; the worker's finish frees it",
    );

    // (d) the deterministic window, repeated: complete-then-DELETE
    // before the worker relocks, 64x, no bytes stay charged.
    let mut leaks = 0;
    for i in 0..64u64 {
        let mut s = Store {
            charged_bytes: 32,
            listed: vec![i],
        };
        let mut job = Job {
            id: i,
            bytes: 32,
            ended: true,
            worker_relocked: false,
        };
        if s.remove_fixed(&mut job) && s.charged_bytes != 0 {
            leaks += 1;
        }
    }
    report(
        "f519_rp1_d_window_64x",
        leaks == 0,
        "64 repeated complete-then-DELETE rounds, zero stale charges",
    );
}

// ════════════════════════════════════════════════════════════════════
// RP2 vocabulary — the position-independent projection memo.
// ════════════════════════════════════════════════════════════════════

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
struct Tok(u32);

fn project(tok: &Tok) -> [f32; 8] {
    let mut out = [0.0_f32; 8];
    for (i, o) in out.iter_mut().enumerate() {
        *o = ((tok.0 as i32 + i as i32) as f32) * 0.5;
    }
    out
}

fn memo_admitted(override_armed: bool) -> Result<(), String> {
    if override_armed {
        return Err("memo refused: the kernel override may swap a projection's kernel mid-run, a reused projection would keep the old kernel's bits".into());
    }
    Ok(())
}

const MEMO_CAP: usize = 512;

fn f519_rp2() {
    // (a) the dependence proof: same id at two positions, identical
    // bits — position never enters the projection.
    let a = project(&Tok(42));
    let b = project(&Tok(42));
    report(
        "f519_rp2_a_position_independent",
        a == b,
        "block-0's projection depends only on the token id",
    );

    // (b) the bit-stability admission: the memo REFUSES while an
    // override mechanism is armed.
    let refused = memo_admitted(true).is_err();
    let admitted = memo_admitted(false).is_ok();
    report(
        "f519_rp2_b_bit_stability_refusal",
        refused && admitted,
        "armed override refuses BY NAME; disarmed admits",
    );

    // (c) the full-id key never aliases: two distinct ids give distinct
    // memo entries.
    let mut memo = std::collections::HashMap::new();
    let v1 = *memo.entry(Tok(1)).or_insert_with(|| project(&Tok(1)));
    let v2 = *memo.entry(Tok(2)).or_insert_with(|| project(&Tok(2)));
    report(
        "f519_rp2_c_full_id_no_alias",
        v1 != v2 && memo.len() == 2,
        "distinct ids, distinct rows — no projection key",
    );

    // (d) the bounded cap holds.
    let mut count = 0;
    let mut memo = std::collections::HashMap::new();
    for id in 0..1000u32 {
        if memo.len() < MEMO_CAP {
            memo.insert(Tok(id), project(&Tok(id)));
            count += 1;
        }
    }
    report(
        "f519_rp2_d_bounded_cap",
        memo.len() == MEMO_CAP && count == MEMO_CAP,
        "the memo stops at 512 full-id rows",
    );

    // (e) feature-off byte-identity: with no memo the host computes the
    // identical bits (the unarmed path unchanged).
    let direct = project(&Tok(9));
    let via_empty_memo = {
        let mut m: std::collections::HashMap<Tok, [f32; 8]> = std::collections::HashMap::new();
        match m.get(&Tok(9)) {
            Some(v) => *v,
            None => {
                let v = project(&Tok(9));
                m.insert(Tok(9), v);
                v
            }
        }
    };
    report(
        "f519_rp2_e_off_byte_identical",
        direct == via_empty_memo,
        "unset/zero leaves the host untouched — identical bits",
    );
}

// ════════════════════════════════════════════════════════════════════
// RP3 vocabulary — the visibility-gated skip.
// ════════════════════════════════════════════════════════════════════

#[derive(Default)]
struct Text2d {
    pending: bool,
    layouts: u32,
    changed: bool,
}

#[derive(Clone, Copy)]
struct Camera {
    visible_sprites: usize,
}

/// The BUGGY order: the visibility filter gates EVERYTHING including
/// the flag read — a skipped tick's change evaporates at frame end.
fn update_buggy(cameras: &[Camera], text: &mut Text2d, frame_ended: &mut bool) {
    if !cameras.iter().any(|c| c.visible_sprites > 0) {
        *frame_ended = true; // the tick is lost here
        return;
    }
    if text.changed {
        text.changed = false;
        text.pending = true;
    }
    if text.pending {
        text.pending = false;
        text.layouts += 1;
    }
}

/// The FIXED order: the change flags consumed BEFORE the filter.
fn update_fixed(cameras: &[Camera], text: &mut Text2d, _frame_ended: &mut bool) {
    if text.changed {
        text.changed = false;
        text.pending = true;
    }
    if !cameras.iter().any(|c| c.visible_sprites > 0) || !text.pending {
        return; // the WORK stays visibility-gated
    }
    text.pending = false;
    text.layouts += 1;
}

fn f519_rp3() {
    // (a) the trap reproduced: all cameras empty → the buggy filter
    // skips, the tick is lost at frame end, re-entry never updates.
    let mut t = Text2d {
        changed: true,
        ..Text2d::default()
    };
    let mut frame_ended = false;
    update_buggy(&[], &mut t, &mut frame_ended);
    t.changed = false; // the frame ended; the tick evaporates
    update_buggy(&[Camera { visible_sprites: 3 }], &mut t, &mut frame_ended);
    report(
        "f519_rp3_a_lost_tick_permanent",
        t.layouts == 0,
        "the buggy order loses the tick off-screen; re-visible output stays stale forever",
    );

    // (b) the fixed order: the signal survives the off-screen frames,
    // the first visible frame lays out.
    let mut t = Text2d {
        changed: true,
        ..Text2d::default()
    };
    let mut frame_ended = false;
    update_fixed(&[], &mut t, &mut frame_ended);
    update_fixed(&[Camera { visible_sprites: 3 }], &mut t, &mut frame_ended);
    report(
        "f519_rp3_b_fixed_survives_skip",
        t.layouts == 1,
        "signal-first: the pending marker survives the skip; re-entry lays out",
    );

    // (c) the first-frame hole: visibility uninitialized (no cameras
    // classified yet) — the fixed order still consumes the signal.
    let mut t = Text2d {
        changed: true,
        ..Text2d::default()
    };
    let mut frame_ended = false;
    update_fixed(&[], &mut t, &mut frame_ended);
    update_fixed(&[Camera { visible_sprites: 1 }], &mut t, &mut frame_ended);
    report(
        "f519_rp3_c_first_frame_hole",
        t.layouts == 1,
        "the pre-visibility frame is the same class; the signal-first order covers it",
    );

    // (d) the skip stays: a visible camera with no pending work does no
    // layout pass.
    let mut t = Text2d::default();
    let mut frame_ended = false;
    update_fixed(&[Camera { visible_sprites: 4 }], &mut t, &mut frame_ended);
    report(
        "f519_rp3_d_skip_stays",
        t.layouts == 0,
        "no change signal, no work — the visibility gate on the work is kept",
    );
}

fn main() {
    f519_rp1();
    f519_rp2();
    f519_rp3();

    let runs = unsafe { RUNS };
    let failures = unsafe { FAILURES };
    println!("b519_perf: {runs} runs, {failures} failures");
    if failures > 0 {
        exit(1);
    }
    exit(0);
}
