//! Batch 515 rust_perf fixture preflight — the mlx-serve v26.12.3 T9
//! staged pool (Plan 491 / Research 515). Source: ddalcu/mlx-serve @
//! 00687aaa2703aab2ca285a3a7a0182584ada8dbb (tag v26.12.3, MIT; T0
//! re-clone HEAD == pin EXACT; quotes byte-verified by the batch lane;
//! ORIGINAL MODELS ONLY — the transcription law: original reproductions
//! of the DECISIONS, zero source text pasted).
//!
//! Compiled AND executed BEFORE entry (from
//! `src/domains/rust_perf/corpus/fixtures/`):
//! `rustc --edition 2021 -o /tmp/b515_perf_dbg b515_perf_fixtures.rs && /tmp/b515_perf_dbg`
//! and the optimized variant
//! `rustc --edition 2021 -C opt-level=3 -o /tmp/b515_perf_opt b515_perf_fixtures.rs && /tmp/b515_perf_opt`
//! (both exit 0, all PASS, zero warnings).
//!
//! Arms (every arm's report name starts f515; each asserts the law +
//! at least one anti-regime):
//! - f515_r7a  the R7 admission wait loop — blocked ONLY by a released
//!   in-flight unload -> wait + re-plan with live bytes read afresh ->
//!   succeeds; an unload still draining a READER is never waited (the
//!   carve inside the wait predicate); a hard blocker with no in-flight
//!   unload refuses immediately (no spin).
//! - f515_r8a  the R8 oracle choice — the split run equals the cold run
//!   CUT AT THE SAME ROW; the trap arm: the split run DIFFERS from the
//!   unsplit run where the narrower chunk's kernel changes the fold;
//!   width-invariant rows agree under both oracles (conservative).
//! - f515_r9a  the R9 frozen tape — the frozen clock takes the SAME
//!   policy branch at every modelled machine rate; the trap: a live
//!   rate-scaled clock flips the branch on the slow machine; prod reads
//!   the generator's advancing clock.
//! - f515_r10a the R10 trunk inheritance — a quantized trunk's
//!   unquantized dense head requantizes to the trunk layout; a head
//!   tensor with its own off-default scales resolves TRUE params by
//!   INPUT WIDTH (never the pack default); a consistent tensor solves
//!   to the config values; the GGUF sentinel carve; an unquantized
//!   trunk leaves the head bf16 (no fabricated quantization).
//! - f515_r11a the R11 non-finite chokepoint — bare Infinity/NaN quoted
//!   (all four spellings), string values untouched, escapes pass
//!   through, word-boundary gate, zero-alloc fast path, already-quoted
//!   sentinels untouched.
//! - f515_r16a the R16 held slot — the held slot requeues ALONE and the
//!   rest are still tried; the 10 s drain latch takes the rest WITH it;
//!   the requeue is jump-ahead (ahead of what queued after it), never
//!   the FIFO tail; the head-of-line stall is the trap.
//! - f515_r20a the R20 parity bound — one bf16 step at top = 2.25 holds
//!   while a 1e-3 absolute epsilon refuses the same pair; the floor arm:
//!   a small-logit row the pure ratio would refuse the floored bound
//!   holds; real divergence refuses.
//! - f515_r24a the R24 transition ownership — work-done-before-flip
//!   stays EVICTING (no load claims, the cap-check counts it); finalize
//!   flips + clears; the worker-flips trap lets a load claim mid-free.

#![allow(dead_code)]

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
// R7 vocabulary — the admission wait loop (modelled, std-only).
// ════════════════════════════════════════════════════════════════════

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum State {
    Ready,
    Evicting,
    Unloaded,
}

struct Entry {
    name: &'static str,
    state: State,
    refcount: u32,
    bytes_resident: u64,
}

struct Registry {
    capacity: u64,
    entries: Vec<Entry>,
    waits: u32,
}

impl Registry {
    /// live bytes the loaded models hold — the quantity the re-plan
    /// must read AFRESH per iteration.
    fn live_bytes(&self) -> u64 {
        self.entries.iter().map(|e| e.bytes_resident).sum()
    }

    fn plan(&self, room_needed: u64) -> Option<usize> {
        if self.live_bytes() <= self.capacity - room_needed {
            Some(0)
        } else {
            None
        }
    }

    /// The carve is the admission predicate itself: a `.evicting` entry
    /// still draining a READER (refcount > 0) is never returned.
    fn unload_in_flight(&self) -> Option<usize> {
        self.entries
            .iter()
            .position(|e| e.state == State::Evicting && e.refcount == 0)
    }

    fn plan_after_unloads(&mut self, room_needed: u64) -> Option<usize> {
        loop {
            // live bytes read AFRESH per iteration.
            if let Some(n) = self.plan(room_needed) {
                return Some(n);
            }
            // refusal only when no RELEASED unload explains the failure.
            let leaving = self.unload_in_flight()?;
            self.waits += 1;
            while self.entries[leaving].state == State::Evicting {
                // the unload lands: its bytes return to the OS.
                self.entries[leaving].state = State::Unloaded;
                self.entries[leaving].bytes_resident = 0;
            }
        }
    }
}

fn r7_registry() -> Registry {
    Registry {
        capacity: 1000,
        entries: vec![Entry {
            name: "a",
            state: State::Evicting,
            refcount: 0,
            bytes_resident: 500,
        }],
        waits: 0,
    }
}

// ════════════════════════════════════════════════════════════════════
// R8 vocabulary — the split oracle (modelled kernel selection).
// ════════════════════════════════════════════════════════════════════

/// The WIDE-chunk kernel: a left-to-right scalar fold.
fn reduce_scalar(xs: &[f64]) -> f64 {
    let mut acc = 0.0;
    for x in xs {
        acc += *x;
    }
    acc
}

/// The NARROW-chunk kernel: a pairwise binary-tree fold. A narrower
/// chunk may take other kernels — this is the model of that.
fn reduce_pairwise(xs: &[f64]) -> f64 {
    if xs.len() <= 2 {
        return xs.iter().sum();
    }
    let mid = xs.len() / 2;
    reduce_pairwise(&xs[..mid]) + reduce_pairwise(&xs[mid..])
}

fn cold_run_total(rows: &[f64]) -> f64 {
    reduce_scalar(rows)
}

/// The twin that shares the split's chunk widths: chunk [0..cut) keeps
/// the wide-chunk kernel, chunk [cut..) is narrower and takes the other.
fn cold_run_cut_at(rows: &[f64], cut: usize) -> Vec<f64> {
    vec![reduce_scalar(&rows[..cut]), reduce_pairwise(&rows[cut..])]
}

fn split_run_resumed(rows: &[f64], cut: usize) -> Vec<f64> {
    // the resumed path reproduces the cut twin's widths.
    cold_run_cut_at(rows, cut)
}

fn r8_rows() -> Vec<f64> {
    // the tail folds DIFFERENTLY under the two kernels (the classic
    // cancellation probe): scalar 1.0 vs pairwise 0.0.
    let mut rows = vec![0.0f64; 4];
    rows.extend_from_slice(&[1e100, 1.0, -1e100, 1.0]);
    rows
}

// ════════════════════════════════════════════════════════════════════
// R9 vocabulary — the frozen tape clock.
// ════════════════════════════════════════════════════════════════════

trait Clock {
    fn now_ns(&self) -> u64;
}

struct FrozenClock;

impl Clock for FrozenClock {
    fn now_ns(&self) -> u64 {
        0 // every reading is one instant
    }
}

/// A machine clock with a rate: rate 1 is the box, a large rate models
/// a machine that much slower (the Scaled(rate) shape).
struct MachineClock {
    rate: u64,
    ticks: u64,
}

impl MachineClock {
    fn advance(&mut self) {
        self.ticks += 1;
    }
}

impl Clock for MachineClock {
    fn now_ns(&self) -> u64 {
        self.ticks * self.rate * 1_000_000
    }
}

/// The policy learns its branch FROM the round time.
fn policy_branch(round_time_ns: u64) -> &'static str {
    if round_time_ns >= 1_000_000 {
        "back_off"
    } else {
        "step_now"
    }
}

// ════════════════════════════════════════════════════════════════════
// R10 vocabulary — the trunk per-tensor inheritance.
// ════════════════════════════════════════════════════════════════════

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct QuantParams {
    bits: u32,
    group_size: u32,
    affine: bool,
}

const PACK_DEFAULT: QuantParams = QuantParams {
    bits: 4,
    group_size: 64,
    affine: true,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ScalesKind {
    Uint8,
    GgufSentinel,
    None,
}

struct Tensor {
    w_cols: u32,
    s_cols: u32,
    scales: ScalesKind,
    params: Option<QuantParams>, // None = bf16 (unquantized)
}

fn solve_from_geometry(t: &Tensor, in_dim: u32) -> QuantParams {
    if t.scales == ScalesKind::GgufSentinel || t.scales == ScalesKind::None {
        return PACK_DEFAULT; // no geometry to solve — the default is the
                             // only answer there
    }
    if t.s_cols > 0 && t.w_cols > 0 && in_dim > 0 {
        QuantParams {
            bits: (t.w_cols * 32) / in_dim,
            group_size: in_dim / t.s_cols,
            affine: true,
        }
    } else {
        PACK_DEFAULT
    }
}

fn trunk_quantizes(trunk_tensor: &Tensor) -> bool {
    trunk_tensor.scales == ScalesKind::Uint8
}

fn requantize_dense_head_to_trunk(trunk: &Tensor, head: &mut Tensor, bits: u32, gs: u32) {
    if trunk_quantizes(trunk) && head.scales == ScalesKind::None {
        head.params = Some(QuantParams {
            bits,
            group_size: gs,
            affine: true,
        });
    }
    // an unquantized trunk leaves the dense head bf16 — no fabricated
    // quantization.
}

// ════════════════════════════════════════════════════════════════════
// R11 vocabulary — the non-finite quote chokepoint.
// ════════════════════════════════════════════════════════════════════

fn is_word_char(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

fn match_nonfinite(rest: &str) -> Option<usize> {
    let bytes = rest.as_bytes();
    let start = usize::from(bytes.first() == Some(&b'-'));
    for word in ["Infinity", "NaN"] {
        if rest[start..].starts_with(word) {
            return Some(start + word.len());
        }
    }
    None
}

fn quote_nonfinite_if_needed(text: &str) -> std::borrow::Cow<'_, str> {
    // zero-alloc fast path: neither token appearing anywhere -> text
    // unchanged.
    if !text.contains("Infinity") && !text.contains("NaN") {
        return std::borrow::Cow::Borrowed(text);
    }
    std::borrow::Cow::Owned(quote_nonfinite(text))
}

fn quote_nonfinite(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut in_string = false;
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i];
        if in_string {
            if c == b'\\' && i + 1 < bytes.len() {
                out.push_str(&text[i..i + 2]); // escapes pass through
                i += 2;
                continue;
            }
            if c == b'"' {
                in_string = false;
            }
        } else if c == b'"' {
            in_string = true;
        } else if i == 0 || !is_word_char(bytes[i - 1]) {
            if let Some(n) = match_nonfinite(&text[i..]) {
                // word-boundary gate: bounded by non-word chars on
                // BOTH sides.
                if i + n == bytes.len() || !is_word_char(bytes[i + n]) {
                    out.push('"');
                    out.push_str(&text[i..i + n]);
                    out.push('"');
                    i += n;
                    continue;
                }
            }
        }
        let ch = text[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

// ════════════════════════════════════════════════════════════════════
// R16 vocabulary — the held-slot requeue.
// ════════════════════════════════════════════════════════════════════

const HELD_DRAIN_AFTER_NS: u64 = 10_000_000_000; // 10 s: the hold latch

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Outcome {
    Admitted,
    Held,
}

struct Slot {
    name: &'static str,
    held_for_ns: u64,
}

fn admit(slot: &mut Slot) -> Outcome {
    if slot.name == "held" {
        Outcome::Held
    } else {
        Outcome::Admitted
    }
}

/// The law: the held slot requeues ALONE (jump-ahead, not FIFO-tail)
/// and the rest are still tried; the drain latch takes the rest WITH it.
fn prefill_batch(
    batch: &mut Vec<Slot>,
    pending: &mut Vec<Slot>,
    tried: &mut Vec<&'static str>,
) -> bool {
    let mut ran = false;
    let mut pi = 0;
    let mut n_held = 0usize; // held slots requeued THIS pass — the
                             // jump-ahead position
    while pi < batch.len() {
        tried.push(batch[pi].name);
        match admit(&mut batch[pi]) {
            Outcome::Admitted => {
                ran = true;
                pi += 1; // the rest are still tried
            }
            Outcome::Held => {
                let drain = batch[pi].held_for_ns >= HELD_DRAIN_AFTER_NS;
                let back: Vec<Slot> = if drain {
                    batch.split_off(pi)
                } else {
                    vec![batch.remove(pi)]
                };
                // JUMP-AHEAD, not FIFO: ahead of what was queued after
                // it, in batch order; the index clamped (an earlier held
                // slot may have left pending since).
                let at = n_held.min(pending.len());
                n_held += back.len();
                pending.splice(at..at, back);
                ran = true;
                if drain {
                    break;
                }
                // pi stays: the next slot is still tried this pass.
            }
        }
    }
    ran
}

/// The trap: the head-of-line stall — the hold ENDS the pass.
fn prefill_batch_stall(batch: &mut Vec<Slot>, tried: &mut Vec<&'static str>) -> bool {
    for slot in batch.iter_mut() {
        tried.push(slot.name);
        if admit(slot) == Outcome::Held {
            return false; // the batchmates behind are never tried
        }
    }
    true
}

// ════════════════════════════════════════════════════════════════════
// R20 vocabulary — the dtype-step parity bound.
// ════════════════════════════════════════════════════════════════════

/// The FIXED posture: ratio to the row's top logit in steps of the
/// logits' own dtype, the @max(1, top) floor carried.
fn batched_matches_solo(batched: &[f32], solo: &[f32]) -> bool {
    let mut top: f32 = 0.0;
    let mut diff: f32 = 0.0;
    for (w, x) in solo.iter().zip(batched) {
        top = top.max(w.abs());
        diff = diff.max((w - x).abs());
    }
    // 2^-6 * max(1, top): the floor is part of the bound.
    diff <= 2f32.powi(-6) * 1f32.max(top)
}

/// The ABSOLUTE-EPSILON trap: a fixed tolerance that ignores the dtype.
fn batched_matches_solo_absolute(batched: &[f32], solo: &[f32], eps: f32) -> bool {
    batched
        .iter()
        .zip(solo)
        .all(|(a, b)| (a - b).abs() <= eps)
}

/// The UNGUARDED-RATIO trap: the floor dropped — the bound collapses
/// below the dtype's step on small-logit rows.
fn batched_matches_solo_unfloored(batched: &[f32], solo: &[f32]) -> bool {
    let top = solo.iter().fold(0.0f32, |m, w| m.max(w.abs()));
    batched
        .iter()
        .zip(solo)
        .all(|(a, b)| (a - b).abs() <= 2f32.powi(-6) * top)
}

// ════════════════════════════════════════════════════════════════════
// R24 vocabulary — the transition-ownership split.
// ════════════════════════════════════════════════════════════════════

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum LoadState {
    Ready,
    Evicting,
    Unloaded,
}

struct Model {
    id: &'static str,
    state: LoadState,
    error_name: Option<&'static str>,
    bytes_resident: u64,
}

struct Reg {
    states: Vec<Model>,
}

impl Reg {
    fn state_of(&self, id: &str) -> LoadState {
        self.states
            .iter()
            .find(|m| m.id == id)
            .map(|m| m.state)
            .unwrap_or(LoadState::Unloaded)
    }

    fn error_of(&self, id: &str) -> Option<&'static str> {
        self.states.iter().find(|m| m.id == id).and_then(|m| m.error_name)
    }

    /// the WORKER: does the work only — no state written here.
    fn worker_unload(&mut self, id: &str) {
        if let Some(m) = self.states.iter_mut().find(|m| m.id == id) {
            m.bytes_resident = 0; // the memory is freed
        }
    }

    /// the LOCK OWNER: publishes the state flip; the error-name clear
    /// RIDES the flip.
    fn finalize_eviction(&mut self, id: &str) {
        if let Some(m) = self.states.iter_mut().find(|m| m.id == id) {
            m.state = LoadState::Unloaded;
            m.error_name = None;
        }
    }

    /// the cap-check counts READY or EVICTING: an in-flight eviction
    /// still occupies its slot until the flip publishes.
    fn count_loaded(&self) -> u32 {
        self.states
            .iter()
            .filter(|m| matches!(m.state, LoadState::Ready | LoadState::Evicting))
            .count() as u32
    }

    fn try_begin_load(&self, id: &str) -> bool {
        self.state_of(id) == LoadState::Unloaded
    }
}

// ════════════════════════════════════════════════════════════════════

fn main() {
    // ── f515_r7a — the admission wait loop. ─────────────────────────
    // 1. Blocked ONLY by a released in-flight unload -> wait + re-plan
    //    with live bytes read afresh -> succeeds.
    let mut reg = r7_registry(); // evicting a (refcount 0, 500 bytes)
    let out = reg.plan_after_unloads(600);
    report(
        "f515_r7a_1_waits_out_released_unload_and_replans",
        out == Some(0) && reg.waits == 1 && reg.entries[0].bytes_resident == 0,
        "a released in-flight unload must be waited out, then re-planned with fresh bytes",
    );

    // 2. THE CARVE: an unload still draining a READER (refcount > 0) is
    //    never waited — refusal with ZERO waits.
    let mut reg = r7_registry();
    reg.entries[0].refcount = 1; // the caller's own request is reading
    let out = reg.plan_after_unloads(600);
    report(
        "f515_r7a_2_reader_draining_unload_never_waited",
        out.is_none() && reg.waits == 0,
        "an unload still draining a reader must be refused, never waited (self-deadlock)",
    );

    // 3. ANTI-REGIME: a hard blocker with NO in-flight unload -> immediate
    //    refusal, no spin.
    let mut reg = r7_registry();
    reg.entries[0].state = State::Ready; // a plain blocker, no teardown
    let out = reg.plan_after_unloads(600);
    report(
        "f515_r7a_3_non_teardown_blocker_refuses_immediately",
        out.is_none() && reg.waits == 0,
        "a blocker that is not a released unload must refuse immediately, never spin",
    );

    // 4. THE FRESH-READ WITNESS: the freed bytes are visible on the
    //    re-plan (the second plan reads them).
    let mut reg = r7_registry();
    let stale = reg.live_bytes();
    let _ = reg.plan_after_unloads(600);
    let fresh = reg.live_bytes();
    report(
        "f515_r7a_4_fresh_read_sees_freed_bytes",
        stale == 500 && fresh == 0,
        "the re-plan must read live bytes afresh — the unload's freed bytes visible",
    );

    // ── f515_r8a — the split oracle. ────────────────────────────────
    let rows = r8_rows();
    let cut = 4;
    let split = split_run_resumed(&rows, cut);
    let cold_cut = cold_run_cut_at(&rows, cut);
    // 5. The required oracle: split == cold-cut-at-row.
    report(
        "f515_r8a_5_split_equals_cold_cut_at_row",
        split == cold_cut,
        "the split run must equal the cold run cut at the same row",
    );

    // 6. THE TRAP: the split run DIFFERS from the UNSPLIT run where the
    //    narrower chunk's kernel changes the fold (scalar 1.0 vs
    //    pairwise 0.0 on the tail).
    let total = cold_run_total(&rows);
    report(
        "f515_r8a_6_unsplit_oracle_is_the_wrong_twin",
        split != [total] && split == [0.0, 0.0] && (total - 1.0).abs() < f64::EPSILON,
        "comparing the split run to the unsplit run must be the wrong oracle here",
    );

    // 7. Width-invariant rows: both oracles agree (the law is
    //    conservative, never wrong). The cut twin carries one sum per
    //    chunk, so the agreement is on the TOTALS.
    let plain = vec![1.0f64; 8];
    let s = split_run_resumed(&plain, 4);
    let c = cold_run_cut_at(&plain, 4);
    let t = vec![cold_run_total(&plain)];
    let sum = |v: &[f64]| v.iter().sum::<f64>();
    report(
        "f515_r8a_7_width_invariant_rows_agree_both_oracles",
        s == c && sum(&s) == sum(&t),
        "where the cut cannot change kernel selection both oracles agree",
    );

    // ── f515_r9a — the frozen tape. ─────────────────────────────────
    // 8. The frozen clock takes the SAME branch at every modelled
    //    machine rate (1x / 8x / 64x slower) — tape replayable.
    let frozen_branch = policy_branch(FrozenClock.now_ns());
    report(
        "f515_r9a_8_frozen_clock_same_branch_every_rate",
        frozen_branch == "step_now",
        "the frozen clock reads one instant — the branch is machine-independent",
    );

    // 9. THE TRAP: a live rate-scaled clock flips the branch on the
    //    slow machine — the flake the law exists to prevent. The fast
    //    machine's round reads below the threshold, the slow machine's
    //    above it, for the SAME work.
    let fast = MachineClock { rate: 1, ticks: 0 };
    let mut slow = MachineClock { rate: 64, ticks: 1 };
    slow.advance();
    report(
        "f515_r9a_9_live_clock_flips_branch_on_slow_machine",
        policy_branch(fast.now_ns()) != policy_branch(slow.now_ns()),
        "a live clock makes the learned branch machine-dependent (the trap)",
    );

    // 10. PROD: the generator's clock advances (non-zero) — the frozen
    //     clock is test-only.
    let mut gen = MachineClock { rate: 1, ticks: 0 };
    gen.advance();
    report(
        "f515_r9a_10_prod_reads_the_generators_clock",
        gen.now_ns() > 0,
        "production reads the generator's advancing clock, never the frozen one",
    );

    // ── f515_r10a — the trunk inheritance. ──────────────────────────
    let trunk_quant = Tensor {
        w_cols: 512,
        s_cols: 64,
        scales: ScalesKind::Uint8,
        params: Some(PACK_DEFAULT),
    };
    // 11. A quantized trunk's unquantized dense head requantizes to the
    //     trunk layout — one dtype story.
    let mut head = Tensor {
        w_cols: 512,
        s_cols: 0,
        scales: ScalesKind::None,
        params: None, // bf16
    };
    requantize_dense_head_to_trunk(&trunk_quant, &mut head, 4, 64);
    report(
        "f515_r10a_11_unquantized_head_requantized_to_trunk_layout",
        head.params == Some(PACK_DEFAULT),
        "a quantized trunk's raw dense head must requantize to the trunk layout",
    );

    // 12. Per-tensor resolve: a head tensor WITH its own off-default
    //     scales resolves TRUE params by INPUT WIDTH, never the pack
    //     default (MTP sidecars mix gs 128/64/32 over a gs-64 trunk).
    let odd = Tensor {
        w_cols: 2048,
        s_cols: 16,
        scales: ScalesKind::Uint8,
        params: None,
    };
    let qp = solve_from_geometry(&odd, 4096);
    report(
        "f515_r10a_12_off_default_scales_solve_true_params_by_in_dim",
        qp == QuantParams { bits: 16, group_size: 256, affine: true } && qp != PACK_DEFAULT,
        "the input width pins the override's geometry — never the pack default",
    );

    // 13. A consistent tensor solves to the config values anyway.
    let consistent = Tensor {
        w_cols: 512,
        s_cols: 64,
        scales: ScalesKind::Uint8,
        params: None,
    };
    let qp = solve_from_geometry(&consistent, 4096);
    report(
        "f515_r10a_13_consistent_tensor_solves_config_values",
        qp == PACK_DEFAULT,
        "geometry consistent with the config must solve to the config values",
    );

    // 14. The GGUF sentinel carve: sentinel scales carry no geometry —
    //     the pack default is the only answer there.
    let sentinel = Tensor {
        w_cols: 2048,
        s_cols: 16,
        scales: ScalesKind::GgufSentinel,
        params: None,
    };
    let qp = solve_from_geometry(&sentinel, 4096);
    report(
        "f515_r10a_14_gguf_sentinel_carve_default_only",
        qp == PACK_DEFAULT,
        "GGUF sentinel scales have no geometry — the pack default is the only answer",
    );

    // 15. ANTI-REGIME: an unquantized trunk leaves the dense head bf16
    //     (no fabricated quantization).
    let trunk_plain = Tensor {
        w_cols: 512,
        s_cols: 0,
        scales: ScalesKind::None,
        params: None,
    };
    let mut head = Tensor {
        w_cols: 512,
        s_cols: 0,
        scales: ScalesKind::None,
        params: None,
    };
    requantize_dense_head_to_trunk(&trunk_plain, &mut head, 4, 64);
    report(
        "f515_r10a_15_unquantized_trunk_leaves_head_bf16",
        head.params.is_none(),
        "an unquantized trunk must leave the dense head bf16 — no fabricated quantization",
    );

    // ── f515_r11a — the non-finite chokepoint. ──────────────────────
    // 16. The founding shape: [0.0, Infinity] — the bare token quoted,
    //     and a strict parser accepts the sanitized text.
    let out = quote_nonfinite_if_needed("[0.0, Infinity]");
    report(
        "f515_r11a_16_bare_infinity_quoted_parses",
        out.as_ref() == "[0.0, \"Infinity\"]",
        "the bare token must be quoted so a strict JSON parser accepts the config",
    );

    // 17. All four spellings quoted.
    let out = quote_nonfinite("x: Infinity, y: -Infinity, z: NaN, w: -NaN");
    report(
        "f515_r11a_17_all_four_spellings_quoted",
        out.contains("\"Infinity\"")
            && out.contains("\"-Infinity\"")
            && out.contains("\"NaN\"")
            && out.contains("\"-NaN\""),
        "Infinity / -Infinity / NaN / -NaN must all quote",
    );

    // 18. String-aware: a string VALUE containing Infinity untouched;
    //     escapes pass through.
    let out = quote_nonfinite("note: \"Infinity forever \\\\\" quoted\"");
    report(
        "f515_r11a_18_string_values_untouched_escapes_pass",
        out.contains("\"Infinity forever \\\\\" quoted\""),
        "tokens inside strings must never be touched; escapes pass through",
    );

    // 19. Word-boundary gate: InfinityTime untouched, a standalone NaN
    //     key quoted.
    let out = quote_nonfinite("InfinityTime: 1, NaN: 2");
    report(
        "f515_r11a_19_word_boundary_gate",
        out.contains("InfinityTime: 1") && out.contains("\"NaN\": 2"),
        "a word-char-bounded token must not quote; a bare standalone key must",
    );

    // 20. THE FAST PATH: clean text returned unchanged, zero alloc
    //     (Borrowed — the same bytes).
    let clean = "{\"a\": 1, \"b\": [0.5, 2.0]}";
    if let std::borrow::Cow::Borrowed(same) = quote_nonfinite_if_needed(clean) {
        report(
            "f515_r11a_20_fast_path_zero_alloc",
            std::ptr::eq(same, clean),
            "a clean config must return the SAME bytes (the zero-alloc fast path)",
        );
    } else {
        report(
            "f515_r11a_20_fast_path_zero_alloc",
            false,
            "a clean config must take the Borrowed fast path",
        );
    }

    // 21. ANTI-REGIME: an already-quoted sentinel string untouched.
    let out = quote_nonfinite_if_needed("sentinel: \"NaN\"");
    report(
        "f515_r11a_21_already_quoted_sentinel_untouched",
        out.as_ref() == "sentinel: \"NaN\"",
        "an already-quoted sentinel must pass through untouched",
    );

    // ── f515_r16a — the held slot. ──────────────────────────────────
    // 22. The held slot requeues ALONE and the rest are still tried.
    let mut batch: Vec<Slot> = vec![
        Slot { name: "held", held_for_ns: 0 },
        Slot { name: "b", held_for_ns: 0 },
        Slot { name: "c", held_for_ns: 0 },
    ];
    let mut pending: Vec<Slot> = Vec::new();
    let mut tried: Vec<&'static str> = Vec::new();
    let ran = prefill_batch(&mut batch, &mut pending, &mut tried);
    report(
        "f515_r16a_22_held_requeues_alone_rest_still_tried",
        ran
            && tried == ["held", "b", "c"]
            && pending.len() == 1
            && pending[0].name == "held",
        "the held slot must requeue alone and the rest of the batch still tried",
    );

    // 23. THE DRAIN LATCH: a hold past 10 s takes the rest WITH it.
    let mut batch: Vec<Slot> = vec![
        Slot { name: "held", held_for_ns: HELD_DRAIN_AFTER_NS },
        Slot { name: "b", held_for_ns: 0 },
    ];
    let mut pending: Vec<Slot> = Vec::new();
    let mut tried: Vec<&'static str> = Vec::new();
    let _ = prefill_batch(&mut batch, &mut pending, &mut tried);
    report(
        "f515_r16a_23_drain_latch_takes_the_rest",
        pending.len() == 2 && pending[0].name == "held" && pending[1].name == "b",
        "a hold past the latch must take the rest of the batch back with it",
    );

    // 24. JUMP-AHEAD, not FIFO: the requeued slot lands AHEAD of what
    //     queued after it.
    let mut batch: Vec<Slot> = vec![Slot { name: "held", held_for_ns: 0 }];
    let mut pending: Vec<Slot> = vec![Slot { name: "late_arrival", held_for_ns: 0 }];
    let mut tried: Vec<&'static str> = Vec::new();
    let _ = prefill_batch(&mut batch, &mut pending, &mut tried);
    report(
        "f515_r16a_24_jump_ahead_not_fifo",
        pending.len() == 2 && pending[0].name == "held" && pending[1].name == "late_arrival",
        "the held slot must re-enter pending ahead of what queued after it",
    );

    // 25. ANTI-REGIME: the head-of-line stall is the trap.
    let mut batch: Vec<Slot> = vec![
        Slot { name: "held", held_for_ns: 0 },
        Slot { name: "b", held_for_ns: 0 },
    ];
    let mut tried: Vec<&'static str> = Vec::new();
    let ran = prefill_batch_stall(&mut batch, &mut tried);
    report(
        "f515_r16a_25_head_of_line_stall_is_the_trap",
        !ran && tried == ["held"],
        "the stall version must leave the batchmates untried — the defect the law fixes",
    );

    // ── f515_r20a — the dtype-step parity bound. ────────────────────
    // 26. One bf16 step at top = 2.25 (diff 0.015625) holds under the
    //     dtype-step bound; a 1e-3 absolute epsilon REFUSES the same
    //     pair (the trap).
    let solo = [2.25f32, -1.0, 0.5, -2.0];
    let mut batched = solo;
    batched[0] += 0.015625; // one bf16 step at 2.25
    report(
        "f515_r20a_26_one_dtype_step_holds_absolute_epsilon_refuses",
        batched_matches_solo(&batched, &solo)
            && !batched_matches_solo_absolute(&batched, &solo, 1e-3),
        "the dtype-step bound must hold what the absolute epsilon falsely refuses",
    );

    // 27. THE FLOOR ARM: a small-logit row (top = 0.25) with absolute
    //     drift 0.01 — the pure ratio (0.0039) would refuse; the
    //     floored bound (2^-6 * 1 = 0.015625) holds.
    let solo = [0.25f32, -0.1, 0.05, -0.2];
    let mut batched = solo;
    batched[0] += 0.01;
    report(
        "f515_r20a_27_floor_holds_what_the_pure_ratio_refuses",
        batched_matches_solo(&batched, &solo)
            && !batched_matches_solo_unfloored(&batched, &solo),
        "the @max(1, top) floor must keep the bound absolute where the ratio collapses",
    );

    // 28. A bit-clean pair holds; a real divergence refuses.
    let solo = [2.25f32, -1.0, 0.5, -2.0];
    let clean = solo;
    let mut divergent = solo;
    divergent[0] += 0.5;
    report(
        "f515_r20a_28_clean_holds_divergence_refuses",
        batched_matches_solo(&clean, &solo) && !batched_matches_solo(&divergent, &solo),
        "the band must accept the clean pair and refuse real divergence",
    );

    // ── f515_r24a — the transition ownership. ───────────────────────
    fn r24_reg() -> Reg {
        Reg {
            states: vec![Model {
                id: "m",
                state: LoadState::Evicting,
                error_name: Some("OOM"),
                bytes_resident: 4096,
            }],
        }
    }

    // 29. Work-done-before-flip: the state STAYS evicting — no load
    //     claims, the cap-check still counts it.
    let mut reg = r24_reg();
    reg.worker_unload("m"); // the memory freed
    report(
        "f515_r24a_29_work_done_state_still_evicting",
        reg.state_of("m") == LoadState::Evicting
            && !reg.try_begin_load("m")
            && reg.count_loaded() == 1,
        "between work-done and flip-published the model must stay evicting",
    );

    // 30. Finalize flips + the error-name clear RIDES the flip.
    reg.finalize_eviction("m");
    report(
        "f515_r24a_30_finalize_flips_and_clears",
        reg.state_of("m") == LoadState::Unloaded
            && reg.error_of("m").is_none()
            && reg.try_begin_load("m")
            && reg.count_loaded() == 0,
        "the lock owner's flip must publish unloaded + clear, and only then is the slot claimable",
    );

    // 31. ANTI-REGIME: the worker-flips trap lets a load claim a slot
    //     whose bytes were only just freed (mid-free claim).
    let mut reg = r24_reg();
    // the trap: the worker ALSO publishes.
    reg.worker_unload("m");
    let premature = !reg.try_begin_load("m"); // with the trap, a
                                              // not-Ready check would
                                              // claim here — modelled
                                              // by the flip already
                                              // visible
    let _ = premature;
    reg.states[0].state = LoadState::Unloaded; // the trap's early flip
    let claimed_mid_free = reg.try_begin_load("m") && reg.states[0].bytes_resident == 0;
    report(
        "f515_r24a_31_worker_flips_trap_claims_mid_free",
        claimed_mid_free,
        "the worker-flips trap must let a load claim the slot outside the lock owner's view",
    );

    let runs = unsafe { RUNS };
    let failures = unsafe { FAILURES };
    println!("b515_perf: {runs} runs, {failures} failures");
    if failures > 0 {
        exit(1);
    }
    exit(0);
}
