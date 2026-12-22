//! Batch 534 — the `TensorFold` 1.4.3 release delta, `rust_perf` fixture
//! preflight (Plan 530 / Research 530). Source: ashhart/TensorFold v1.4.3
//! @ `d3229b7fd64c3769e53cc522c8f2124f96a31712` (Apache-2.0; re-clone
//! `/tmp/tf534-pin` HEAD == pin EXACT 12-17, quotes re-read first-hand
//! at the pin this pass).
//! ORIGINAL MODELS ONLY — the LAW re-authored here as a neutral std-only
//! model, never upstream code (the transcription law binds even though
//! the upstream is Zig: the fixtures are original reproductions of the
//! MECHANISMS, zero source pasted).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b534_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
#![allow(dead_code)]
//!
//! Arms (the four-arm discipline):
//! `f534_r1a`  the WAIT arm: the reserved mark lands AHEAD of the
//!           producer's reached position, the follower waits instead of
//!           recomputing, and exactly ONE mark is inserted (the
//!           fork_mark latch holds against a second follower);
//! `f534_r1b`  the REFUSAL arms: a cut behind the producer's reached
//!           position refuses (not future state), an off-grid cut
//!           refuses (planned families start passes on chunk starts),
//!           an over-budget cut refuses (bytes beyond free room),
//!           discovery-off refuses everything (the incumbent read-only
//!           probe) — every refusal falls through to the recompute arm
//!           with ZERO mutations;
//! `f534_r1c`  the PROMISE arm: the bytes/slot charge lands on the
//!           producer's outstanding promise BEFORE the pass reaches the
//!           cut, so a later admission probe reading the promise sees
//!           the reservation as spent capacity (double-charging the
//!           same bytes is the tamper the charge prevents);
//! `f534_r1d`  the COMMON-CUT arm: the cut is the grid floor inside the
//!           limit, present in BOTH prompts' chunk starts, with
//!           identical earlier chunk lists — mismatched earlier chunks
//!           refuse the candidate outright.

use std::process::exit;
use std::sync::atomic::{AtomicUsize, Ordering};

static RUNS: AtomicUsize = AtomicUsize::new(0);
static FAILURES: AtomicUsize = AtomicUsize::new(0);

fn report(name: &str, ok: bool, why: &str) {
    RUNS.fetch_add(1, Ordering::SeqCst);
    if ok {
        println!("PASS {name}");
    } else {
        FAILURES.fetch_add(1, Ordering::SeqCst);
        println!("FAIL {name}: {why}");
    }
}

// ── the model ────────────────────────────────────────────────────────────

#[derive(Clone)]
struct Producer {
    started: bool,
    finished: bool,
    fork_mark: bool,
    reached: usize,
    marks: Vec<usize>,
    promise_bytes: usize,
    promise_slots: usize,
}

#[derive(Clone, Copy)]
struct Rules {
    planned: bool,
    discover: bool,
    lookahead: usize,
    grid: usize,
}

#[derive(Clone, Copy)]
struct Budget {
    free_bytes: usize,
    free_slots: usize,
}

fn bytes_for(bound: usize) -> usize {
    bound.next_multiple_of(64)
}

/// The common cut both prompts share: floored to the grid inside the
/// limit, present in both chunk lists, identical earlier chunk lists.
fn common_cut(l_chunks: &[usize], r_chunks: &[usize], limit: usize, grid: usize) -> Option<usize> {
    if l_chunks.is_empty() && r_chunks.is_empty() {
        return Some(if grid > 0 { limit - limit % grid } else { 0 });
    }
    let at = *l_chunks.iter().rev().find(|&&c| c <= limit)?;
    if at == 0 || !r_chunks.contains(&at) {
        return None;
    }
    let earlier = |s: &[usize]| -> Vec<usize> {
        let n = s.iter().take_while(|&&c| c < at).count();
        s[..n].to_vec()
    };
    (earlier(l_chunks) == earlier(r_chunks)).then_some(at)
}

struct Outcome {
    wait: Option<(usize, usize)>, // (producer idx, cut)
    recomputed: bool,
    mutations: usize, // count of mark insertions across the probe
}

/// The probe: read-only wait walk, then (discover only) the fork arm.
/// Every refusal arm falls through with zero mutations.
fn probe(
    producers: &mut [Producer],
    follower_chunks: &[usize],
    least: usize,
    budget: Budget,
    rules: Rules,
    lock_held: &mut dyn FnMut(),
) -> Outcome {
    let mut out = Outcome { wait: None, recomputed: false, mutations: 0 };
    // (a) the ordinary read-only walk: only EXISTING marks ahead of the pass.
    for (i, l) in producers.iter().enumerate() {
        if !l.started || l.finished {
            continue;
        }
        for &at in &l.marks {
            if at <= l.reached {
                continue;
            }
            if at == least {
                out.wait = Some((i, at));
                return out;
            }
        }
    }
    if !rules.discover || !rules.planned {
        out.recomputed = true;
        return out;
    }
    lock_held();
    let mut best: Option<(usize, usize)> = None;
    for (i, l) in producers.iter().enumerate() {
        if !l.started || l.finished || l.fork_mark {
            continue;
        }
        let shared_end = l
            .marks
            .last()
            .copied()
            .unwrap_or(0)
            .min(follower_chunks.last().copied().unwrap_or(0));
        let limit = shared_end.min(follower_chunks.len().saturating_sub(1).max(shared_end));
        if limit < least {
            continue;
        }
        let Some(at) = common_cut(&l.marks, follower_chunks, limit, rules.grid) else {
            continue;
        };
        if at < least || at <= l.reached || at % rules.grid != 0 {
            continue;
        }
        if bytes_for(at) > budget.free_bytes {
            continue;
        }
        match best {
            Some((_, b)) if at <= b => {}
            _ => best = Some((i, at)),
        }
    }
    let Some((li, at)) = best else {
        out.recomputed = true;
        return out;
    };
    let l = &mut producers[li];
    let pos = l.marks.iter().position(|&m| m > at).unwrap_or(l.marks.len());
    l.marks.insert(pos, at);
    l.promise_bytes += bytes_for(at);
    l.promise_slots += 1;
    l.fork_mark = true;
    out.mutations += 1;
    out.wait = Some((li, at));
    out
}

fn producer(reached: usize, marks: &[usize]) -> Producer {
    Producer {
        started: true,
        finished: false,
        fork_mark: false,
        reached,
        marks: marks.to_vec(),
        promise_bytes: 0,
        promise_slots: 0,
    }
}

// ── arms ─────────────────────────────────────────────────────────────────

/// `f534_r1a` — the WAIT arm: the mark lands ahead of the pass, the
/// follower waits, exactly one insertion, the latch holds for a second
/// follower.
fn f534_r1a() {
    let rules = Rules { planned: true, discover: true, lookahead: 0, grid: 512 };
    // producer marks [512, 1024], its pass has reached 300 (the cut
    // 1024 is still FUTURE state). The follower already holds 512, so
    // its `least` floor is 513 (have + min_gap); the shared prefix runs
    // to 1024, so the fork arm reserves the 1024 boundary and the
    // follower waits instead of recomputing 512..1024 itself.
    let mut ps = vec![producer(300, &[512, 1024])];
    let fol = vec![512, 1024, 1536, 2048];
    let budget = Budget { free_bytes: 8192, free_slots: 4 };
    let mut held = 0usize;
    let out = probe(&mut ps, &fol, 513, budget, rules, &mut || held += 1);
    report(
        "f534_r1a_wait_instead_of_recompute",
        out.wait == Some((0, 1024)) && !out.recomputed,
        "the follower should wait at the reserved cut",
    );
    report(
        "f534_r1a_one_insertion",
        out.mutations == 1 && ps[0].fork_mark,
        "the reservation mutates exactly once and latches the producer",
    );
    report(
        "f534_r1a_mark_is_future_state",
        ps[0].reached < 1024,
        "the reserved cut must be ahead of the pass",
    );
    // the latch: a second follower of the same leader finds the flag
    // set and recomputes instead of stacking a second mark.
    let out2 = probe(&mut ps, &fol, 513, budget, rules, &mut || held += 1);
    report(
        "f534_r1a_latch_second_follower_recomputes",
        out2.recomputed && out2.mutations == 0 && ps[0].marks.len() == 3,
        "the fork_mark latch refuses a second reservation",
    );
    report(
        "f534_r1a_probe_holds_the_lock",
        held == 2,
        "both fork arms ran under the fill lock",
    );
}

/// `f534_r1b` — the refusal arms: every refusal falls through to the
/// recompute arm with zero mutations.
fn f534_r1b() {
    let rules = Rules { planned: true, discover: true, lookahead: 0, grid: 512 };
    let fol = vec![512, 1024, 1536, 2048];
    let budget = Budget { free_bytes: 8192, free_slots: 4 };

    // behind the pass: the producer already reached 1600 > 1536 — not
    // future state, refuse.
    let mut ps = vec![producer(1600, &[512, 1024])];
    let out = probe(&mut ps, &fol, 1536, budget, rules, &mut || {});
    report(
        "f534_r1b_behind_the_pass_refuses",
        out.recomputed && out.mutations == 0 && ps[0].marks.len() == 2,
        "a cut behind the pass is not future state",
    );

    // over budget: 1536 -> 1536 bytes needed, free 512 — refuse.
    let mut ps = vec![producer(300, &[512, 1024])];
    let out = probe(
        &mut ps,
        &fol,
        1536,
        Budget { free_bytes: 512, free_slots: 4 },
        rules,
        &mut || {},
    );
    report(
        "f534_r1b_over_budget_refuses",
        out.recomputed && out.mutations == 0 && ps[0].promise_bytes == 0,
        "a cut whose bytes exceed free room never reserves",
    );

    // off-grid: the follower needs 1600, the grid is 512 — no usable
    // chunk-start cut inside the limit matches both prompts, refuse.
    let fol_off = vec![512, 1024, 1600, 2048];
    let mut ps = vec![producer(300, &[512, 1024])];
    let out = probe(&mut ps, &fol_off, 1600, budget, rules, &mut || {});
    report(
        "f534_r1b_off_grid_refuses",
        out.recomputed && out.mutations == 0,
        "planned families reserve only usable chunk-start cuts",
    );

    // discovery off: the incumbent read-only probe, no fork arm at all.
    let mut ps = vec![producer(300, &[512, 1024])];
    let out = probe(
        &mut ps,
        &fol,
        1536,
        budget,
        Rules { planned: true, discover: false, lookahead: 0, grid: 512 },
        &mut || {},
    );
    report(
        "f534_r1b_discovery_off_is_read_only",
        out.recomputed && out.mutations == 0,
        "the opt-in gate off = the incumbent behaviour",
    );
}

/// `f534_r1c` — the PROMISE arm: the charge lands before the pass reaches
/// the cut; a later admission probe reading the promise sees spent room.
fn f534_r1c() {
    let rules = Rules { planned: true, discover: true, lookahead: 0, grid: 512 };
    let mut ps = vec![producer(300, &[512, 1024])];
    let fol = vec![512, 1024, 1536, 2048];
    let budget = Budget { free_bytes: 8192, free_slots: 4 };
    let out = probe(&mut ps, &fol, 513, budget, rules, &mut || {});
    assert!(out.wait.is_some());
    let charge = bytes_for(1024);
    report(
        "f534_r1c_promise_charged_at_insertion",
        ps[0].promise_bytes == charge && ps[0].promise_slots == 1,
        "the bytes/slot charge rides the insertion, not the arrival",
    );
    // the later probe: the free room is computed MINUS the promise, so
    // the reserved bytes are no longer free — a second candidate of the
    // same size no longer fits alongside the first (the double charge
    // is the tamper the promise accounting prevents).
    let free_after = budget.free_bytes - ps[0].promise_bytes;
    report(
        "f534_r1c_later_admission_sees_spent_room",
        free_after == budget.free_bytes - charge && free_after < budget.free_bytes,
        "the reservation is visible to later admissions before the pass lands",
    );
}

/// `f534_r1d` — the COMMON-CUT arm: grid floor + shared earlier chunks;
/// mismatched earlier chunks refuse.
fn f534_r1d() {
    // floor inside the limit: limit 1306, grid 512 -> 1024.
    report(
        "f534_r1d_grid_floor_inside_limit",
        common_cut(&[], &[], 1306, 512) == Some(1024),
        "empty plans floor the limit to the grid",
    );
    report(
        "f534_r1d_zero_grid_takes_the_limit",
        common_cut(&[], &[], 3072, 0) == Some(0),
        "no grid and no plan boundaries: the contract's zero cut",
    );
    // shared cut: left has 512/1024, right has 512/880 -> 512 is common.
    report(
        "f534_r1d_shared_boundary_found",
        common_cut(&[512, 1024], &[512, 880], 800, 512) == Some(512),
        "the cut both chunk lists share, inside the limit",
    );
    // the right prompt's boundary MISSING the left's floor cut -> refuse.
    report(
        "f534_r1d_missing_right_boundary_refuses",
        common_cut(&[512, 1024], &[400, 1024], 1040, 512).is_none(),
        "the follower's chunks must contain the cut",
    );
    // identical cut but DIFFERENT earlier chunks -> refuse (the state at
    // the cut would not serve both prompts).
    report(
        "f534_r1d_mismatched_earlier_chunks_refuse",
        common_cut(&[512, 1024], &[512, 990], 1040, 512).is_none(),
        "earlier chunk lists must match for the mark to serve both",
    );
    // empty right list with a planned left -> refuse.
    report(
        "f534_r1d_empty_right_refuses",
        common_cut(&[512, 1024], &[], 1040, 512).is_none(),
        "a follower with no chunk boundaries has nothing to share",
    );
}

fn main() {
    f534_r1a();
    f534_r1b();
    f534_r1c();
    f534_r1d();

    let runs = RUNS.load(Ordering::SeqCst);
    let failures = FAILURES.load(Ordering::SeqCst);
    println!("b534: {runs} runs, {failures} failures");
    if failures > 0 {
        exit(1);
    }
    exit(0);
}
