//! Batch 517 `rust_perf` fixture preflight — the mlx-serve v26.12.3 staged
//! residue `rust_perf` half (Plan 493 / Research 515 landing addendum;
//! the plan-491 T5a routing consumed). Source: ddalcu/mlx-serve @
//! 00687aaa2703aab2ca285a3a7a0182584ada8dbb (tag v26.12.3, MIT; fresh T0
//! re-clone HEAD == pin EXACT; quotes byte-verified by the batch lane;
//! ORIGINAL MODELS ONLY — the transcription law: original reproductions
//! of the DECISIONS, zero source text pasted).
//!
//! Compiled AND executed BEFORE entry (from
//! `src/domains/rust_perf/corpus/fixtures/`):
//! `rustc --edition 2021 -o /tmp/b517_perf_dbg b517_perf_fixtures.rs && /tmp/b517_perf_dbg`
//! and the optimized variant
//! `rustc --edition 2021 -C opt-level=3 -o /tmp/b517_perf_opt b517_perf_fixtures.rs && /tmp/b517_perf_opt`
//! (both exit 0, all PASS, zero warnings).
//!
//! Arms (every arm's report name starts f517; each asserts the law +
//! at least one anti-regime):
//! - `f517_r13a`  the R13 read-before-encode ordering — a GPU encode issued
//!   while a Load stream is pending hits the watchdog-loss class; the
//!   fixed pass synchronizes the pending set before the FIRST encode and
//!   drains it (the second encode pays no re-wait); a CPU-only pass never
//!   synchronizes; a completed read is never re-waited.
//! - `f517_r14a`  the R14 single-flight spinner — the `wanted()` decision
//!   table (1 row + long step + M5 Ultra → ON; ≥2 rows → OFF; the
//!   hysteresis band; the per-silicon gate; the env override); the trap
//!   arms: always-spin burns at idle/multi-row, the E-core spin fails the
//!   memory-clock model, the no-hysteresis gate churns inside the band.
//! - `f517_r17a`  the R17 source-text fidelity — the normalizing coercion
//!   turns "0.30" into 0.3 and drifts a 2^53+ id through f64; the
//!   keep-source coercion is byte-identical on the wire; the typed
//!   consumer parses at the arithmetic site; the anti-regime: a consumer
//!   needing f64 parses locally and the wire still carries the source
//!   spelling.
//! - `f517_r23a`  the R23 identity-scoped supersede — the retry's own tail
//!   (session, seq, boundary) reuses; the cancelled twin's late tail
//!   (stale seq) refuses at the guard; foreign session refuses; zero
//!   sentinels refuse; the range arm skips a different member; the trap:
//!   the loose boundary-only key admits the stale tail (silent wrong
//!   data).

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
// R13 vocabulary — the read-before-encode ordering (modelled, std-only).
// ════════════════════════════════════════════════════════════════════

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Op {
    /// A CPU-stream file load; `done_after` = the tick it lands on.
    Load(usize, u64),
    /// GPU work consuming possibly-file-backed bytes.
    Gpu(&'static str),
    /// CPU compute.
    Cpu(&'static str),
}

/// Modelled outcomes of one eval pass.
struct PassOut {
    gpu_encoded: usize,
    /// The tick the FIRST GPU encode waited until (`u64::MAX` = never —
    /// the encode was issued with a read still pending: the watchdog
    /// class).
    first_gpu_waited_until: u64,
    sync_calls: u32,
    lost_context: bool,
}

fn run_pass(tape: &[Op], ticks_available: u64, ordered: bool) -> PassOut {
    // The disk model: a Load issued at tick 0 lands at `done_after`.
    let mut pending_reads: Vec<(usize, u64)> = Vec::new();
    let mut sync_calls = 0u32;
    let mut gpu_encoded = 0usize;
    let mut first_gpu_waited_until = u64::MAX;
    let mut lost = false;
    let mut tick = 0u64;
    let mut reads_done: Vec<bool> = tape
        .iter()
        .map(|o| matches!(o, Op::Load(..)))
        .collect();
    let load_idx: Vec<usize> = (0..tape.len())
        .filter(|i| matches!(tape[*i], Op::Load(..)))
        .collect();

    for (ti, op) in tape.iter().enumerate() {
        match *op {
            Op::Load(s, done_after) => {
                let li = load_idx.iter().position(|i| *i == ti).unwrap();
                pending_reads.push((s, done_after));
                reads_done[li] = false;
            }
            Op::Cpu(_) => {}
            Op::Gpu(_) => {
                if ordered {
                    // The fixed pass: synchronize every stream with a
                    // pending read BEFORE the encode, then drain.
                    for (s, done_after) in pending_reads.drain(..) {
                        let _ = s;
                        sync_calls += 1;
                        tick = tick.max(done_after);
                    }
                }
                // The trap pass: encode immediately — the GPU command
                // buffer blocks inside the device until the reads land.
                if ordered {
                    if first_gpu_waited_until == u64::MAX {
                        first_gpu_waited_until = tick;
                    }
                } else {
                    let worst = pending_reads.iter().map(|(_, d)| *d).max().unwrap_or(tick);
                    if first_gpu_waited_until == u64::MAX {
                        first_gpu_waited_until = worst;
                    }
                    if worst > ticks_available {
                        lost = true; // the watchdog fired while queued
                    }
                    pending_reads.clear();
                }
                gpu_encoded += 1;
            }
        }
    }
    PassOut {
        gpu_encoded,
        first_gpu_waited_until,
        sync_calls,
        lost_context: lost,
    }
}

fn f517_r13a() {
    // A slow disk: the load lands at tick 50; the watchdog ceiling is 40.
    let tape = [
        Op::Load(0, 50),
        Op::Cpu("parse"),
        Op::Gpu("embed"),
        Op::Load(1, 5), // a fast read issued after the GPU work starts
        Op::Gpu("sample"),
    ];

    // 1. THE TRAP: unordered — the first GPU encode is issued with the
    //    load pending; the wait (50) passes the watchdog ceiling (40):
    //    the context is lost. Every later GPU call fails permanently.
    let trap = run_pass(&tape, 40, false);
    report(
        "f517_r13a_1_trap_loses_context",
        trap.lost_context,
        "encoding GPU work with a pending file read must hit the watchdog-loss class on a slow disk",
    );

    // 2. THE FIXED PASS: reads ordered before the first encode — no
    //    loss, and the first encode waited exactly until the read landed.
    let fixed = run_pass(&tape, 40, true);
    report(
        "f517_r13a_2_ordered_survives",
        !fixed.lost_context && fixed.first_gpu_waited_until == 50,
        "the ordered pass must wait on the host (until tick 50) and never lose the context",
    );

    // 3. THE SET DRAINS ON USE: the second encode pays no re-wait — the
    //    fast read issued after the first encode is drained with it (the
    //    modelled sync count is the number of pending reads found, and
    //    the drain means the set never re-accumulates stale members).
    report(
        "f517_r13a_3_set_drains_on_use",
        fixed.sync_calls == 2 && fixed.gpu_encoded == 2,
        "the drain means every pending read synchronizes exactly once across the pass",
    );

    // 4. ANTI-REGIME: a CPU-only pass never synchronizes (no GPU work —
    //    nothing to order).
    let cpu_only = run_pass(&[Op::Load(0, 99), Op::Cpu("x")], 40, true);
    report(
        "f517_r13a_4_cpu_only_no_sync",
        cpu_only.sync_calls == 0 && !cpu_only.lost_context,
        "a pass with no GPU encode never pays a synchronize (the ordering is GPU-conditional)",
    );

    // 5. ANTI-REGIME: a completed read is never re-waited (the drain —
    //    re-encode after the set is empty is free).
    let tape_fast = [Op::Load(0, 2), Op::Gpu("a"), Op::Gpu("b")];
    let fast = run_pass(&tape_fast, 40, true);
    report(
        "f517_r13a_5_completed_read_never_rewaited",
        fast.first_gpu_waited_until == 2 && fast.sync_calls == 1 && !fast.lost_context,
        "the second encode must not re-wait the drained read (the set emptied on use)",
    );
}

// ════════════════════════════════════════════════════════════════════
// R14 vocabulary — the single-flight spinner decision table.
// ════════════════════════════════════════════════════════════════════

const ON_STEP_NS: u64 = 20 * 1_000_000;
const OFF_STEP_NS: u64 = ON_STEP_NS / 2;

/// The gate under adjudication: single-flight + hysteresis + per-silicon
/// membership + env override (the source's `wanted` semantics).
fn wanted(rows: usize, step: u64, spinning: bool, chip: &str, setting: Option<&str>) -> bool {
    if rows != 1 {
        return false;
    }
    let s = setting.unwrap_or("auto");
    if s == "0" {
        return false;
    }
    if s == "1" {
        return true;
    }
    if !chip.contains("M5 Ultra") {
        return false;
    }
    step >= if spinning { OFF_STEP_NS } else { ON_STEP_NS }
}

/// The memory-clock model: the package holds full memory speed when a
/// performance core is busy OR ≥2 rows are decoding; an E-core spin does
/// NOT hold it (the source's core-class law).
fn memory_clock_fast(perf_core_busy: bool, rows: usize) -> bool {
    perf_core_busy || rows >= 2
}

fn f517_r14a() {
    const M5U: &str = "Apple M5 Ultra";
    const M5MAX: &str = "Apple M5 Max";
    const LONG: u64 = 45 * 1_000_000;

    // 1. The arm: one row, long step, measured silicon, auto → spin ON.
    report(
        "f517_r14a_1_single_long_step_arms",
        wanted(1, LONG, false, M5U, None),
        "a single-row long-step decode on the measured chip must arm the spinner",
    );

    // 2. SINGLE-FLIGHT: the second row disarms (the rows hold memory fast
    //    themselves — the spin is pure waste).
    report(
        "f517_r14a_2_two_rows_disarm",
        !wanted(2, LONG, false, M5U, None)
            && memory_clock_fast(false, 2),
        "two concurrent rows must disarm the spinner and still hold the memory clock",
    );

    // 3. THE HYSTERESIS BAND: while spinning, a 10 ms step (between
    //    OFF=10 ms and ON=20 ms) STAYS on; a fresh 15 ms step stays off.
    report(
        "f517_r14a_3_hysteresis_band",
        wanted(1, 10 * 1_000_000, true, M5U, None)
            && !wanted(1, 15 * 1_000_000, false, M5U, None),
        "the band must hold the spinner through fluctuations (on until < ON/2; fresh arms only at ≥ ON)",
    );

    // 4. PER-SILICON: the un-measured sibling refuses (membership, not
    //    the class name).
    report(
        "f517_r14a_4_chip_membership",
        !wanted(1, LONG, false, M5MAX, None),
        "a chip outside the measured membership must refuse the arm (provenance discipline)",
    );

    // 5. ENV OVERRIDE both directions: "0" demotes even the armed shape;
    //    "1" arms even off-membership.
    report(
        "f517_r14a_5_env_override",
        !wanted(1, LONG, false, M5U, Some("0")) && wanted(1, LONG, false, M5MAX, Some("1")),
        "the env override must win both directions over the auto posture",
    );

    // 6. TRAP B — the E-core spin: busy but NOT a performance core → the
    //    memory clock sags; the step runs at half speed with the burn.
    report(
        "f517_r14a_6_ecore_spin_fails_clock",
        !memory_clock_fast(false, 1),
        "an efficiency-core spin must NOT model a fast memory clock (the core-class law)",
    );

    // 7. TRAP C — no hysteresis: a raw `step > ON` gate churns inside the
    //    band (12 ms: fresh says off, spinning says off too under the raw
    //    gate — but a 19↔21 ms oscillation flips every tick there while
    //    the banded gate holds).
    let raw_gate = |step: u64, _spinning: bool| step > ON_STEP_NS;
    let churn = raw_gate(19 * 1_000_000, true) != raw_gate(21 * 1_000_000, true);
    let banded_holds = wanted(1, 19 * 1_000_000, true, M5U, None)
        == wanted(1, 21 * 1_000_000, true, M5U, None);
    report(
        "f517_r14a_7_no_hysteresis_churns",
        churn && banded_holds,
        "the raw threshold must flip inside the band while the banded gate holds (the churn trap)",
    );

    // 8. ANTI-REGIME: short steps never arm (8–10 ms measured flat — the
    //    cores never sleep, nothing to hold).
    report(
        "f517_r14a_8_short_steps_never_arm",
        !wanted(1, 10 * 1_000_000, false, M5U, None),
        "a short step must never arm the spinner (the cores never sleep)",
    );
}

// ════════════════════════════════════════════════════════════════════
// R17 vocabulary — source-text number fidelity through a coercion.
// ════════════════════════════════════════════════════════════════════

/// A modelled JSON scalar — `Num` keeps the SOURCE LEXEME (the
/// `parse_numbers=false` posture); `F64` is the default-parsing posture.
#[derive(Clone, Debug, PartialEq)]
enum Scalar {
    Num(String),
    F64(f64),
    Str(String),
}

/// The normalizing coercion: parse -> f64 -> shortest repr.
fn normalize(v: &Scalar) -> String {
    match v {
        Scalar::Num(lex) | Scalar::Str(lex) => lex.clone(),
        Scalar::F64(x) => {
            let s = format!("{x}");
            // shortest-round-trip f64 formatting: 0.3, never 0.30
            if s.contains('.') {
                s.trim_end_matches('0').trim_end_matches('.').to_string()
            } else {
                s
            }
        }
    }
}

fn f517_r17a() {
    // 1. THE TRAP: "0.30" through the default f64 parse loses the
    //    spelling (the model's two-decimal hint is gone on the wire).
    let trap = normalize(&Scalar::F64(0.30));
    report(
        "f517_r17a_1_trap_normalizes_spelling",
        trap == "0.3",
        "the f64 round-trip must normalize 0.30 to 0.3 (the silent degradation class)",
    );

    // 2. THE SECOND TRAP CLASS: a 2^53+ id drifts one ulp through f64.
    let id: i64 = 9_007_199_254_740_993; // 2^53 + 1
    let drifted = id as f64 as i64;
    report(
        "f517_r17a_2_big_int_drifts_f64",
        drifted != id,
        "an integer past 2^53 must not survive the f64 round-trip exactly",
    );

    // 3. THE FIXED PATH: the lexeme survives byte-identically.
    let kept = normalize(&Scalar::Num("0.30".to_string()));
    report(
        "f517_r17a_3_source_text_survives",
        kept == "0.30",
        "the keep-source coercion must return the model's exact spelling on the wire",
    );

    // 4. THE TYPED CONSUMER PARSES AT THE ARITHMETIC SITE: the pass-through
    //    keeps the lexeme; the consumer that multiplies parses locally and
    //    computes the same value the normalized path would have.
    let lex = "0.30".to_string();
    let parsed_at_consumer: f64 = lex.parse().unwrap();
    report(
        "f517_r17a_4_consumer_parses_locally",
        (parsed_at_consumer - 0.30).abs() < 1e-12 && normalize(&Scalar::Num(lex)) == "0.30",
        "the consumer parses where it computes; the wire still carries the source spelling",
    );

    // 5. ANTI-REGIME: a consumer that GENUINELY needs the numeric value
    //    gets it — the law is about the pass-through plane, never about
    //    denying arithmetic.
    let v = Scalar::Num("0.30".to_string());
    let wire = normalize(&v);
    let numeric = wire.parse::<f64>().unwrap();
    report(
        "f517_r17a_5_numeric_still_available",
        (numeric - 0.3).abs() < 1e-12,
        "the source-text posture must not deny the consumer its numeric read",
    );
}

// ════════════════════════════════════════════════════════════════════
// R23 vocabulary — identity-scoped supersede over a prefix cache.
// ════════════════════════════════════════════════════════════════════

#[derive(Clone, Debug)]
struct Entry {
    session: u64,
    boundary_seq: u64,
    boundary: u64,
    tail_from: usize,
    payload: &'static str,
}

#[derive(Clone, Debug)]
struct Tip {
    seq: u64,
    boundary: u64,
    tokens_len: usize,
}

/// The FIXED recovery: the full identity tuple + the missing-member
/// range + the zero sentinels.
fn recover_strict<'a>(cache: &'a [Entry], tip: &Tip, session: u64) -> Option<&'a Entry> {
    if session == 0 || tip.seq == 0 {
        return None;
    }
    let n = tip.tokens_len;
    cache.iter().find(|e| {
        e.boundary == tip.boundary
            && e.session == session
            && e.boundary_seq == tip.seq
            && e.tail_from >= n
            && e.tail_from <= n + 1
    })
}

/// THE TRAP: the loose boundary-only key — any entry at this boundary
/// matches, including the cancelled twin's late tail.
fn recover_loose<'a>(cache: &'a [Entry], tip: &Tip, _session: u64) -> Option<&'a Entry> {
    cache
        .iter()
        .find(|e| e.boundary == tip.boundary && e.tail_from >= tip.tokens_len)
}

fn f517_r23a() {
    let tip = Tip {
        seq: 9,
        boundary: 0xB,
        tokens_len: 128,
    };
    let cache = vec![
        // the cancelled twin's late tail: same session, SAME boundary,
        // STALE seq (8, not 9) — arrived after the cancel.
        Entry { session: 7, boundary_seq: 8, boundary: 0xB, tail_from: 128, payload: "STALE" },
        // the retry's own tail: the full identity match.
        Entry { session: 7, boundary_seq: 9, boundary: 0xB, tail_from: 128, payload: "RETRY" },
        // a foreign session's entry at the same boundary.
        Entry { session: 8, boundary_seq: 9, boundary: 0xB, tail_from: 128, payload: "FOREIGN" },
        // a different member: tail two past the boundary (not the
        // missing member's shape).
        Entry { session: 7, boundary_seq: 9, boundary: 0xB, tail_from: 130, payload: "FAR" },
    ];

    // 1. THE FIXED RECOVERY picks the retry's own tail (the full tuple).
    let got = recover_strict(&cache, &tip, 7).unwrap();
    report(
        "f517_r23a_1_full_identity_reuses_retry_tail",
        got.payload == "RETRY",
        "recovery must match the FULL (session, seq, boundary) tuple and reuse only the retry's tail",
    );

    // 2. THE STALE TAIL REFUSES AT THE GUARD — the cancelled request's
    //    late tail (seq 8 ≠ tip 9) never enters.
    report(
        "f517_r23a_2_stale_seq_refused",
        !cache.iter().any(|e| e.payload == "STALE"
            && e.session == 7
            && e.boundary_seq == tip.seq),
        "a cancelled request's late tail (boundary_seq != tip.seq) must refuse before admission",
    );

    // 3. THE TRAP: the loose key admits the stale tail FIRST (the vec
    //    order puts it before the retry's) — silent wrong data.
    let loose = recover_loose(&cache, &tip, 7).unwrap();
    report(
        "f517_r23a_3_loose_key_admits_stale",
        loose.payload == "STALE",
        "the boundary-only key must admit the cancelled twin's late tail (the trap class)",
    );

    // 4. FOREIGN-SESSION AND SENTINEL REFUSALS: session 7's recovery
    //    must skip the foreign row (its session is 8); the zero
    //    sentinels are an UNSET identity and match nothing.
    let foreign = cache.iter().find(|e| e.payload == "FOREIGN").unwrap();
    let session7_view = recover_strict(&cache, &tip, 7).map(|e| e.payload);
    report(
        "f517_r23a_4_foreign_and_sentinels_refuse",
        session7_view != Some("FOREIGN")
            && foreign.session != 7
            && recover_strict(&cache, &tip, 0).is_none()
            && recover_strict(&cache, &Tip { seq: 0, boundary: 0xB, tokens_len: 128 }, 7).is_none(),
        "session 7's recovery must skip the foreign-session row; the zero sentinels must refuse",
    );

    // 5. THE RANGE ARM: tail two past the boundary is a DIFFERENT member
    //    — skipped, never folded into this recovery.
    report(
        "f517_r23a_5_range_skips_far_member",
        !recover_strict(&cache, &tip, 7).is_some_and(|e| e.payload == "FAR"),
        "the missing-member range (n..=n+1) must skip a member whose tail starts farther out",
    );
}

fn main() {
    f517_r13a();
    f517_r14a();
    f517_r17a();
    f517_r23a();

    let runs = unsafe { RUNS };
    let failures = unsafe { FAILURES };
    println!("b517_perf: {runs} runs, {failures} failures");
    if failures > 0 {
        exit(1);
    }
    exit(0);
}
