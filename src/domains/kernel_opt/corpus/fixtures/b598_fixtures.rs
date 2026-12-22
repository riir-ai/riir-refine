//! Batch 598 kernel fixtures, Plan 592 / Research 598 (the anemll-forge
//! `qwen4-35B` kernel half). Original std-only models of the mined laws at
//! 3a819580 (branch qwen4-35B, MIT). Run with rustc --edition 2021, with
//! and without -O, zero warnings both postures.
//!
//! Arms:
//! - `f598_r1` — the VA-boundary guard band (rule): the placement
//!   classifier (crossing / guard-band / scope passthrough), the hold-
//!   and-realloc loop off a pinned crossing slot, the 16-try cap.
//! - `f598_r3` — the threadgroup scratch phase-reuse WAR race (rule):
//!   the adversarial-scheduler repro — the shared-scratch form reads an
//!   overwritten slot under the interleaving a missing interphase
//!   barrier allows; the split-scratch form answers bit-identically
//!   under every one of the 70 interleavings.
//! - `f598_r5` — the device-side draft-chain gate (rule): the two-stage
//!   margin threshold, the gate predicate, and the prefix-truncation
//!   law, modeled end to end against the host-checked twin.

// ── R1: the VA-boundary guard band ─────────────────────────────────────

const VA_BOUNDARY: u64 = 1 << 31; // 0x80000000
const K_GUARD: u64 = 32 << 20; // the 32 MiB guard band
const GUARD_SCOPE_MAX: u64 = 512 << 20; // spans >= 512 MiB: disclosed unguarded
const MAX_RELOCATE_TRIES: usize = 16;

/// the placement predicate: true when the span crosses or guards onto
/// a 2 GiB VA boundary.
fn span_near_2gb(a0: u64, len: usize) -> bool {
    if len == 0 || (len as u64) >= GUARD_SCOPE_MAX {
        return false; // len 0 vacuous; big spans OUT of scope (disclosed)
    }
    let a1 = a0 + (len as u64) - 1;
    if (a0 >> 31) != (a1 >> 31) {
        return true; // the span straddles a boundary
    }
    let lo = a0 & 0x7fff_ffff;
    let hi = a1 & 0x7fff_ffff;
    (lo < K_GUARD) || (hi > (VA_BOUNDARY - K_GUARD))
}

/// an allocation source the guard can drive: hand out addresses, and
/// HOLD the rejected ones (a held address stays live until scope end,
/// so the source can never re-hand it).
trait VaSource {
    fn alloc(&mut self) -> u64;
    fn hold(&mut self, addr: u64);
}

/// a cycling pool: freed addresses come back — exactly the allocator
/// behavior the pin defends against.
struct PoolAlloc {
    slots: [u64; 3],
    turn: usize,
    held: Vec<u64>,
    fresh: u64,
}

impl VaSource for PoolAlloc {
    fn alloc(&mut self) -> u64 {
        for _ in 0..self.slots.len() {
            let a = self.slots[self.turn];
            self.turn = (self.turn + 1) % self.slots.len();
            if !self.held.contains(&a) {
                return a;
            }
        }
        let fresh = self.fresh;
        self.fresh += 4096;
        fresh
    }

    fn hold(&mut self, addr: u64) {
        self.held.push(addr);
    }
}

/// an endless walker: fresh addresses forever, all inside the hi band.
struct WalkAlloc {
    next: u64,
    held: Vec<u64>,
}

impl VaSource for WalkAlloc {
    fn alloc(&mut self) -> u64 {
        let a = self.next;
        self.next += 4096;
        a
    }

    fn hold(&mut self, addr: u64) {
        self.held.push(addr);
    }
}

#[derive(Debug, PartialEq, Eq)]
struct GaveUp {
    tries: usize,
}

/// the guarded allocator: retry while the predicate refuses, pin each
/// rejection, cap the loop.
fn relocating_alloc(len: usize, src: &mut impl VaSource) -> Result<u64, GaveUp> {
    let mut tries = 0usize;
    while tries < MAX_RELOCATE_TRIES {
        let a = src.alloc();
        if !span_near_2gb(a, len) {
            return Ok(a);
        }
        src.hold(a); // pin until scope end
        tries += 1;
    }
    Err(GaveUp { tries })
}

fn f598_r1() {
    // (a) the classifier battery
    assert!(span_near_2gb(VA_BOUNDARY - 1024, 4096), "crossing refused");
    assert!(
        span_near_2gb(0x1_FFFF_FC00, 0x800),
        "second boundary refused"
    );
    assert!(span_near_2gb(0x7F00_0000, 0x00FF_FFF0), "hi band refused");
    assert!(span_near_2gb(0x0010_0000, 4096), "lo band refused");
    assert!(!span_near_2gb(0x1000_0000, 4096), "clean span accepted");
    assert!(!span_near_2gb(0x1000_0000, 0), "len 0 vacuous");

    // (b) the scope limit: a 600 MiB crossing span is DISCLOSED
    // unguarded, not vouched — the predicate declines to judge
    assert!(!span_near_2gb(VA_BOUNDARY - (1 << 20), 600 << 20));
    assert_eq!((VA_BOUNDARY - (1 << 20)) >> 31, 0);
    assert_eq!(VA_BOUNDARY >> 31, 1);

    // (c) relocation off a crossing slot; the pin holds
    let crossing = VA_BOUNDARY - 1024;
    let clean = VA_BOUNDARY + (32 << 20);
    let mut pool = PoolAlloc {
        slots: [crossing, clean, VA_BOUNDARY + (48 << 20)],
        turn: 0,
        held: Vec::new(),
        fresh: 0xF000_0000,
    };
    let placed = relocating_alloc(4096, &mut pool).expect("relocates");
    assert_eq!(placed, clean, "landed on the clean slot");
    assert_eq!(pool.held, vec![crossing], "the rejected buffer is pinned");
    for _ in 0..8 {
        assert_ne!(pool.alloc(), crossing, "held addresses are skipped");
    }

    // (d) the 16-try cap bounds a source that never leaves the band
    let mut walk = WalkAlloc {
        next: 0x7E00_0000,
        held: Vec::new(),
    };
    let out = relocating_alloc(4096, &mut walk);
    assert_eq!(
        out,
        Err(GaveUp {
            tries: MAX_RELOCATE_TRIES
        })
    );
    assert_eq!(walk.held.len(), MAX_RELOCATE_TRIES);

    println!(
        "f598_r1 ok: classifier 6/6, scope disclosed unguarded, relocation off the pinned crossing slot, cap {}",
        MAX_RELOCATE_TRIES
    );
}

// ── R3: the threadgroup scratch phase-reuse WAR race ───────────────────

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Step {
    WriteA(usize),
    FoldReadA(usize),
    WriteB(usize),
    FoldReadB(usize),
}

const LANES: usize = 4;
const G_EXP: u64 = 3;

fn phase_a_slot(lane: usize) -> u64 {
    10 * (lane as u64 + 1)
}

fn phase_b_slot(lane: usize) -> u64 {
    lane as u64 + 1
}

const CORRECT_FOLD_A: u64 = (10 + 20 + 30 + 40) * G_EXP;
const CORRECT_FOLD_B: u64 = 1 + 2 + 3 + 4;

/// the shared-scratch machine: ONE array backs both phases (the defect).
fn run_shared(steps: &[Step]) -> (u64, u64) {
    let mut scratch = [0u64; LANES];
    let mut fold_a = 0u64;
    let mut fold_b = 0u64;
    for s in steps {
        match *s {
            Step::WriteA(c) => scratch[c] = phase_a_slot(c),
            Step::WriteB(c) => scratch[c] = phase_b_slot(c),
            Step::FoldReadA(c) => fold_a = fold_a.wrapping_add(scratch[c] * G_EXP),
            Step::FoldReadB(c) => fold_b = fold_b.wrapping_add(scratch[c]),
        }
    }
    (fold_a, fold_b)
}

/// the split-scratch machine: each phase owns its plane (the fix).
fn run_split(steps: &[Step]) -> (u64, u64) {
    let mut tmp = [0u64; LANES];
    let mut out = [0u64; LANES];
    let mut fold_a = 0u64;
    let mut fold_b = 0u64;
    for s in steps {
        match *s {
            Step::WriteA(c) => tmp[c] = phase_a_slot(c),
            Step::WriteB(c) => out[c] = phase_b_slot(c),
            Step::FoldReadA(c) => fold_a = fold_a.wrapping_add(tmp[c] * G_EXP),
            Step::FoldReadB(c) => fold_b = fold_b.wrapping_add(out[c]),
        }
    }
    (fold_a, fold_b)
}

/// the schedule an interphase barrier guarantees.
fn barrier_schedule() -> Vec<Step> {
    let mut v = Vec::new();
    for c in 0..LANES {
        v.push(Step::WriteA(c));
    }
    for c in 0..LANES {
        v.push(Step::FoldReadA(c));
    }
    for c in 0..LANES {
        v.push(Step::WriteB(c));
    }
    for c in 0..LANES {
        v.push(Step::FoldReadB(c));
    }
    v
}

/// the schedule a MISSING interphase barrier allows: a phase-B write
/// lands BETWEEN the phase-A fold reads — slot 1's overwrite precedes
/// its read (WAR), while slots 2/3 still read their own truth (the
/// corruption is partial, exactly what a lost interleaving produces).
fn adversarial_schedule() -> Vec<Step> {
    let mut v = Vec::new();
    for c in 0..LANES {
        v.push(Step::WriteA(c));
    }
    v.push(Step::FoldReadA(0));
    v.push(Step::WriteB(1));
    v.push(Step::FoldReadA(1));
    v.push(Step::FoldReadA(2));
    v.push(Step::FoldReadA(3));
    v.push(Step::WriteB(0));
    v.push(Step::WriteB(2));
    v.push(Step::WriteB(3));
    for c in 0..LANES {
        v.push(Step::FoldReadB(c));
    }
    v
}

/// every merge of the ordered phase-A fold reads with the ordered
/// phase-B writes — C(8, 4) = 70 interleavings.
fn all_interleavings() -> Vec<Vec<Step>> {
    fn merge(reads: usize, writes: usize, acc: &mut Vec<Step>, out: &mut Vec<Vec<Step>>) {
        if reads == LANES && writes == LANES {
            let mut v = Vec::new();
            for c in 0..LANES {
                v.push(Step::WriteA(c));
            }
            v.extend(acc.iter().copied());
            for c in 0..LANES {
                v.push(Step::FoldReadB(c));
            }
            out.push(v);
            return;
        }
        if reads < LANES {
            acc.push(Step::FoldReadA(reads));
            merge(reads + 1, writes, acc, out);
            acc.pop();
        }
        if writes < LANES {
            acc.push(Step::WriteB(writes));
            merge(reads, writes + 1, acc, out);
            acc.pop();
        }
    }
    let mut acc = Vec::new();
    let mut out = Vec::new();
    merge(0, 0, &mut acc, &mut out);
    out
}

fn f598_r3() {
    // (a) correct under the barrier schedule (both postures)
    assert_eq!(
        run_shared(&barrier_schedule()),
        (CORRECT_FOLD_A, CORRECT_FOLD_B)
    );
    assert_eq!(
        run_split(&barrier_schedule()),
        (CORRECT_FOLD_A, CORRECT_FOLD_B)
    );

    // (b) the WAR corruption is DETERMINISTIC under the fixed
    // adversarial order: slot 1 overwritten (2) before the fold read
    // it (wanted 20)
    let (shared_a, shared_b) = run_shared(&adversarial_schedule());
    assert_eq!(shared_a, (10 + 2 + 30 + 40) * G_EXP);
    assert_ne!(shared_a, CORRECT_FOLD_A, "the overwritten-slot read fires");
    assert_eq!(shared_b, CORRECT_FOLD_B);

    // (c) the nondeterminism signature: the same code, two schedules,
    // two answers
    assert_ne!(run_shared(&barrier_schedule()).0, shared_a);

    // (d) the split form is bit-identical under EVERY interleaving
    let schedules = all_interleavings();
    assert_eq!(schedules.len(), 70, "C(8,4) interleavings enumerated");
    for s in &schedules {
        assert_eq!(
            run_split(s),
            (CORRECT_FOLD_A, CORRECT_FOLD_B),
            "a schedule diverged — the split leaks"
        );
    }

    println!(
        "f598_r3 ok: shared corrupts under the adversarial order ({} vs {}), split exact across all 70 interleavings",
        shared_a, CORRECT_FOLD_A
    );
}

// ── R5: the device-side draft-chain gate ───────────────────────────────

#[derive(Clone, Copy)]
struct ChainStep {
    margin: f32,
    tok: u32,
    workgroups: u32,
}

/// the two-stage threshold: the strict hi bar applies only from draft
/// step 3 on.
fn gate_need(next_step: u32, min_margin: f32, hi_margin: f32) -> f32 {
    if next_step >= 3 {
        hi_margin
    } else {
        min_margin
    }
}

/// the gate kernel's one line: pass iff the margin clears the
/// threshold AND the token is inside the draft vocabulary.
fn gate_pass(margin: f32, tok: u32, need: f32, vocab_rows: u32) -> bool {
    margin >= need && tok < vocab_rows
}

/// the device-gated chain: steps run only inside the prefix whose
/// gates all passed (a zeroed table dispatches zero threadgroups; the
/// gate kernel's own dispatch rides the same table, so the
/// truncation is total).
fn run_device_gated(
    steps: &[ChainStep],
    min_margin: f32,
    hi_margin: f32,
    vocab_rows: u32,
) -> (usize, usize) {
    let mut executed = 0usize;
    let mut zeroed = 0usize;
    let mut alive = true;
    for k in 0..steps.len() {
        if alive {
            executed += 1;
        } else {
            zeroed += 1;
        }
        if k + 1 < steps.len() {
            let s = &steps[k];
            alive = alive
                && gate_pass(
                    s.margin,
                    s.tok,
                    gate_need(k as u32 + 1, min_margin, hi_margin),
                    vocab_rows,
                );
        }
    }
    (executed, zeroed)
}

/// the host-checked twin: commit, WAIT, read the margin, decide — one
/// round-trip per step, the same prefix law on the host.
fn run_host_checked(
    steps: &[ChainStep],
    min_margin: f32,
    hi_margin: f32,
    vocab_rows: u32,
) -> usize {
    let mut encoded = 0usize;
    for k in 0..steps.len() {
        if k > 0 {
            let prev = &steps[k - 1];
            let need = gate_need(k as u32, min_margin, hi_margin);
            if !gate_pass(prev.margin, prev.tok, need, vocab_rows) {
                break;
            }
        }
        encoded += 1;
    }
    encoded
}

fn f598_r5() {
    // a 7-step chain: strong head (loose bar), a step-2 margin that
    // clears the loose bar but NOT the hi bar that gates step 3+.
    let steps = [
        ChainStep {
            margin: 4.0,
            tok: 10,
            workgroups: 8,
        },
        ChainStep {
            margin: 3.5,
            tok: 11,
            workgroups: 8,
        },
        ChainStep {
            margin: 2.0,
            tok: 12,
            workgroups: 8,
        }, // passes min, fails hi
        ChainStep {
            margin: 3.0,
            tok: 13,
            workgroups: 8,
        },
        ChainStep {
            margin: 3.0,
            tok: 14,
            workgroups: 8,
        },
        ChainStep {
            margin: 3.0,
            tok: 15,
            workgroups: 8,
        },
        ChainStep {
            margin: 3.0,
            tok: 16,
            workgroups: 8,
        },
    ];
    let min_margin = 1.5f32;
    let hi_margin = 2.5f32;
    let vocab_rows = 1000u32;

    // (a) the two-stage threshold: step 2 judged at the loose bar,
    // step 3+ at the hi bar
    assert_eq!(gate_need(2, min_margin, hi_margin), min_margin);
    assert_eq!(gate_need(3, min_margin, hi_margin), hi_margin);
    assert!(gate_pass(2.0, 12, min_margin, vocab_rows));
    assert!(
        !gate_pass(2.0, 12, hi_margin, vocab_rows),
        "the hi bar refuses"
    );

    // (b) the gate truncates the chain: steps 0..2 execute (step 2's
    // margin passes the loose bar that judged it, but its own gate for
    // step 3 is judged at the hi bar and fails), steps 3..6 stay zeroed
    let (executed, zeroed) = run_device_gated(&steps, min_margin, hi_margin, vocab_rows);
    assert_eq!(executed, 3, "the prefix through the last passing gate");
    assert_eq!(zeroed, 4, "everything downstream of the failed gate");
    assert_eq!(executed + zeroed, steps.len());

    // (c) the device gate reproduces the host-checked twin's executed
    // set — same decision, zero round-trips
    let host = run_host_checked(&steps, min_margin, hi_margin, vocab_rows);
    assert_eq!(host, executed, "same prefix, no per-step sync");

    // the work axis: the skipped steps' encoded threadgroups are the
    // waste the gate removes (they were paid unconditionally before)
    let executed_wg: u32 = steps[..executed].iter().map(|s| s.workgroups).sum();
    let skipped_wg: u32 = steps[executed..].iter().map(|s| s.workgroups).sum();
    assert_eq!(executed_wg, 24);
    assert_eq!(skipped_wg, 32);

    // (d) the vocabulary bound is part of the gate: an out-of-range
    // token refuses even with a strong margin
    let mut oob = steps.clone();
    oob[0].tok = 2000;
    let (executed_oob, zeroed_oob) = run_device_gated(&oob, min_margin, hi_margin, vocab_rows);
    assert_eq!(executed_oob, 1, "step 0 runs, its gate refuses the chain");
    assert_eq!(zeroed_oob, 6);

    println!(
        "f598_r5 ok: two-stage threshold pinned, gated prefix {executed}/{}, host twin agrees, vocab bound refuses",
        steps.len()
    );
}

fn main() {
    f598_r1();
    f598_r3();
    f598_r5();
    println!("Batch 598 kernel passed R1, R3, R5");
}
