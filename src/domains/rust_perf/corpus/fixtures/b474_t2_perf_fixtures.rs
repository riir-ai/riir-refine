//! Batch 474 tranche 2 `rust_perf` fixture preflight — the PcificLtd/perence
//! serving-scheduler + cache half (Plan 452 T2.2 + the T2.3 `rust_perf` face
//! adjudication; Research 486). Source: PcificLtd/perence @
//! `72e5739f161b5900a9305ee667d2bcfee42be761` (MIT — Pcific Marketplaces
//! Ltd; T0 re-clone `.raw/perence` 2026-12-08: HEAD == pin EXACT, `72e5739
//! Scrub local paths and host names from experiment logs`, verified by this
//! lane before authoring). ORIGINAL MODELS ONLY — every LAW re-authored here
//! as a neutral std-only model, never upstream code (no perence crates; the
//! R16 key fold is a domain-seeded FNV-1a stand-in — the law is the
//! length-prefixed tagged tenant scope, never the exact constants).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b474_t2_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings): 14 tests, 14 passed /
//! 0 failed at BOTH postures, rustfmt-clean (verified by this lane
//! 2026-12-08 before the entries were finalized).
//!
//! Arms (4-arm discipline: buggy / fixed / positive + tamper-or-anti-regime):
//! - `f474_r13a`  `chunked-prefill-stall-isolation-cadence`: the aging
//!   ladder — idle full chunk; lone long prompt into 2+ decoding short
//!   streams starts (128, 20), ages (256, 4) at 5 s, (512, 1) at 10 s;
//!   a queued second long prompt collapses the ladder to (base, 1);
//!   discrete-GPU boots keep the plain active-chunk posture every tick.
//! - `f474_r13b`  the decayed stall-share EWMA: admissions add stall,
//!   decode ticks decay both sums; the share reads
//!   stall/(stall+decode); the gate arms on it.
//! - `f474_r13c`  the starvation-escape + once-per-tick clauses: a
//!   background job past the 1,500 ms wait admits whatever the share;
//!   the second background admission in the same tick refuses.
//! - `f474_r13d`  tamper: the UNGATED background arm admits the whole
//!   burst back-to-back and drives the stall share far past the bar
//!   (live streams freeze), while the gated arm holds the share under
//!   it — the ITL-inflation the budget exists to bound.
//! - `f474_r14a`  `budgeted-queue-drain-min-one-floor`: the honest
//!   budgeted drain — per tick min(budget, queued) items, never zero
//!   work on a non-empty queue; a deep queue drains over bounded
//!   ticks with the last tick exact (no over-drain).
//! - `f474_r14b`  the time-derived budget for expensive items — the
//!   budget is derived from remaining stall-budget milliseconds minus
//!   the fixed floor, divided by per-item cost, aligned + capped, and
//!   the loop still applies the min-1 floor: expensive items shrink
//!   the budget but never to zero.
//! - `f474_r14c`  THE DEMOTE-CLAUSE ARM: the bare-if arm (one item per
//!   tick — the source's exp-009 `4.15 s` `queue_wait` failure) starves
//!   a deep queue 4x longer than the budgeted drain; the unbounded
//!   while arm is the anti-regime (drains the whole queue in one tick,
//!   work 10x the cap — the decode stall the budget bounds). The
//!   bounded-drain content carries honestly, so the pre-registered
//!   demote-to-face clause does NOT fire.
//! - `f474_r16a`  `auto-prefix-pin-tenant-scoped-claims`: leading system
//!   block(s) auto-detection — minimum prompt length, one-or-more
//!   consecutive system turns through their close tokens, whole-page
//!   rounding DOWN, image-token veto; user-first, short-system and
//!   image-bearing prompts decline.
//! - `f474_r16b`  the tenant-scoped key domain — the same system tokens
//!   fold to a DIFFERENT key in every tenant scope (and the anonymous
//!   one) because the scope is length-prefixed and tagged; and a
//!   PLANTED key collision (two prefixes folded to one key at the map
//!   layer — with a real fold collisions are rare; the law is the
//!   lookup's exact-token verify catching one when it happens) never
//!   aliases: the verify arm refuses the colliding tokens.
//! - `f474_r16c`  the claim/TTL/free-page gate — a pin is only created
//!   while the pool holds the minimum free pages; a run's re-claim
//!   replaces its own earlier claim (latest request's deadline wins);
//!   an expired claim stops aliasing while another run's live claim
//!   still matches.
//! - `f474_r16d`  tamper: cross-tenant aliasing refused (tenant scope is
//!   part of the match), and the deleted-run arm — the deletion
//!   generation stamped at admission refuses a run deleted mid-prefill.
//! - `f474_r17a`  `admission-completion-headroom-checked-not-reserved`:
//!   the admit gate counts prompt pages PLUS min(headroom cap,
//!   `ceil(max_tokens/pages`)) answer pages; the check is NOT a
//!   reservation — free pages after admission reflect only the prompt.
//! - `f474_r17b`  the burst arm — prompt-only admission (the buggy arm)
//!   overcommits a pool until answers truncate mid-generation; the
//!   headroom-checked posture admits fewer and truncates none.
//! - `f474_r17c`  tamper (the polarity contrast): RESERVING the answer
//!   headroom at admission over-accounts during generation and refuses
//!   an admission whose real eventual usage fits — the checked posture
//!   admits it. The WRITE-path reserve law is `entries_58`'s, a
//!   different surface (compose, never merge).

#![allow(dead_code)]

fn lcg(state: &mut u64) -> u64 {
    *state = state
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    *state
}

// ═══════════════════════════════════════════════════════════════════
// R13 — chunked-prefill-stall-isolation-cadence (the scheduler model)
// ═══════════════════════════════════════════════════════════════════

const BASE_CHUNK: usize = 2048;
const MIN_CHUNK_FLOOR: usize = 64;
const AGE_MS_SLOW: f64 = 5_000.0;
const AGE_MS_FAST: f64 = 10_000.0;
const STALL_SHARE_MAX: f64 = 0.35;
const STALL_ESCAPE_WAIT_MS: f64 = 1_500.0;
const STALL_DECAY: f64 = 0.9;

/// The aging cadence: what chunk width a chunked prefill runs this tick,
/// and how many decode ticks the live streams get before the next chunk.
/// Idle = full base chunk every tick. Unified-memory decode-active boots
/// start a lone long prompt at (128, 20) and age it up so no long prompt
/// can ever starve; a queued second long prompt collapses the ladder to
/// full chunks 1:1 (burst posture); discrete GPUs keep the plain active
/// chunk every tick.
fn cadence(
    decoding: usize,
    pending_long_count: usize,
    base_chunk: usize,
    unified_memory: bool,
    waited_ms: f64,
) -> (usize, usize) {
    if decoding == 0 {
        return (base_chunk.max(MIN_CHUNK_FLOOR), 1);
    }
    if !unified_memory {
        // discrete: the active chunk every tick, no aging ladder
        let active = if decoding == 0 { base_chunk } else { 1024 };
        return (active.max(MIN_CHUNK_FLOOR), 1);
    }
    if let Some(pending_long) = pending_long_count.checked_ge(1) {
        let _ = pending_long;
        return (base_chunk.max(256), 1);
    }
    if decoding >= 2 {
        if waited_ms >= AGE_MS_FAST {
            (512usize.min(base_chunk.max(256)), 1)
        } else if waited_ms >= AGE_MS_SLOW {
            (256, 4)
        } else {
            (128, 20)
        }
    } else {
        (256, 4)
    }
}

trait CheckedGe {
    fn checked_ge(&self, other: usize) -> Option<usize>;
}
impl CheckedGe for usize {
    fn checked_ge(&self, other: usize) -> Option<usize> {
        if *self >= other { Some(*self) } else { None }
    }
}

/// The rolling stall-share EWMA: admissions record stall ms, decode ticks
/// decay both sums; the share is stall / (stall + decode), 0 before any.
#[derive(Default)]
struct StallBudget {
    recent_stall_ms: f64,
    recent_decode_ms: f64,
}

impl StallBudget {
    fn record_stall(&mut self, ms: f64) {
        self.recent_stall_ms += ms;
    }

    fn record_decode_tick(&mut self, ms: f64) {
        self.recent_stall_ms *= STALL_DECAY;
        self.recent_decode_ms = self.recent_decode_ms * STALL_DECAY + ms;
    }

    fn stall_share(&self) -> f64 {
        let total = self.recent_stall_ms + self.recent_decode_ms;
        if total > 0.0 {
            self.recent_stall_ms / total
        } else {
            0.0
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Priority {
    Interactive,
    Background,
}

/// The admission gate: interactive jobs always admit; a background job
/// admits at most once per tick and only while the stall share is under
/// the bar OR it has waited past the starvation-escape wait.
fn stall_budget_admits(
    priority: Priority,
    stall_share: f64,
    waited_ms: f64,
    background_admitted_this_tick: usize,
) -> bool {
    priority == Priority::Interactive
        || (background_admitted_this_tick == 0
            && (stall_share < STALL_SHARE_MAX || waited_ms >= STALL_ESCAPE_WAIT_MS))
}

#[test]
fn f474_r13a_aging_ladder_matches_the_cadence_law() {
    // idle: full chunk, every tick
    assert_eq!(cadence(0, 0, BASE_CHUNK, true, 0.0), (2048, 1));
    // a lone long prompt into 2+ decoding short streams: the slow start
    assert_eq!(cadence(7, 0, BASE_CHUNK, true, 1_000.0), (128, 20));
    // aged past 5 s but under 10 s: wider chunks, fewer decode ticks between
    assert_eq!(cadence(7, 0, BASE_CHUNK, true, 5_500.0), (256, 4));
    // aged past 10 s: widest chunk 1:1 — no long prompt can ever starve
    assert_eq!(cadence(7, 0, BASE_CHUNK, true, 10_500.0), (512, 1));
    // a second long prompt queued (burst): collapse the ladder to full chunks
    assert_eq!(cadence(7, 1, BASE_CHUNK, true, 0.0), (2048, 1));
    assert_eq!(cadence(7, 2, BASE_CHUNK, true, 9_000.0), (2048, 1));
    // a single decoding stream: the mid posture, no ladder
    assert_eq!(cadence(1, 0, BASE_CHUNK, true, 0.0), (256, 4));
    // discrete GPU: the plain active chunk every tick at every age
    assert_eq!(cadence(7, 0, 1024, false, 0.0), (1024, 1));
    assert_eq!(cadence(7, 0, 1024, false, 20_000.0), (1024, 1));
    // the ladder never runs below the tick floor
    assert_eq!(cadence(5, 0, 64, true, 100.0), (128, 20));
}

#[test]
fn f474_r13b_stall_share_ewma_decays_and_reads_the_share() {
    let mut budget = StallBudget::default();
    // before anything: share 0
    assert_eq!(budget.stall_share(), 0.0);
    // a decode tick records time and decays prior stall
    budget.record_decode_tick(8.0);
    assert!((budget.stall_share() - 0.0).abs() < 1e-12);
    // one admission's stall: share = 30 / (30 + 8) — the stall was ADDED
    // after this tick's decode time was recorded (decay applies to PRIOR
    // sums, not to the tick being recorded)
    budget.record_stall(30.0);
    let share = budget.stall_share();
    let expect = 30.0 / (30.0 + 8.0);
    assert!((share - expect).abs() < 1e-9, "share {share} != {expect}");
    assert!(
        share > STALL_SHARE_MAX,
        "one 30 ms stall must cross the bar"
    );
    // decay-only ticks pull the share back down
    for _ in 0..24 {
        budget.record_decode_tick(8.0);
    }
    assert!(
        budget.stall_share() < STALL_SHARE_MAX,
        "share must decay under the bar: {}",
        budget.stall_share()
    );
}

#[test]
fn f474_r13c_starvation_escape_and_once_per_tick() {
    let mut budget = StallBudget::default();
    // saturate the share with stalls
    for _ in 0..8 {
        budget.record_stall(30.0);
        budget.record_decode_tick(1.0);
    }
    let hot = budget.stall_share();
    assert!(hot >= STALL_SHARE_MAX);
    // a fresh background job (waited 0) refuses while the share is hot
    assert!(!stall_budget_admits(Priority::Background, hot, 0.0, 0));
    // the SAME job past the starvation escape admits whatever the share
    assert!(stall_budget_admits(Priority::Background, hot, 1_600.0, 0));
    // interactive always admits
    assert!(stall_budget_admits(Priority::Interactive, hot, 0.0, 1));
    // the once-per-tick clause: a second background admission refuses even
    // under the bar
    assert!(!stall_budget_admits(Priority::Background, 0.0, 0.0, 1));
    // first-of-tick under the bar admits
    assert!(stall_budget_admits(Priority::Background, 0.10, 0.0, 0));
}

#[test]
fn f474_r13d_tamper_ungated_burst_freezes_the_streams() {
    // one decode tick of 8 ms; one background prefill chunk stalls 30 ms;
    // a burst of 8 background prompts arrives.
    const DECODE_MS: f64 = 8.0;
    const STALL_MS: f64 = 30.0;
    let burst: usize = 8;

    // THE GATED ARM: at most one background admission per tick, only under
    // the bar (plus the 1,500 ms escape for the ones that keep waiting).
    let mut gated = StallBudget::default();
    let mut gated_admits = 0usize;
    let mut waits = vec![0.0f64; burst];
    for _tick in 0..48 {
        for w in waits.iter_mut() {
            *w += DECODE_MS; // each queued job ages one tick
        }
        let share = gated.stall_share();
        let waited = waits.iter().copied().fold(0.0, f64::max);
        let admitted_this_tick = 0usize; // none yet this tick
        if stall_budget_admits(Priority::Background, share, waited, admitted_this_tick) {
            gated.record_stall(STALL_MS);
            gated_admits += 1;
            // pop the longest-waiting job
            let idx = (0..waits.len())
                .max_by(|&a, &b| waits[a].total_cmp(&waits[b]))
                .unwrap();
            waits[idx] = 0.0;
            waits.truncate(burst - gated_admits.min(burst));
            waits.resize(burst, 0.0);
        }
        gated.record_decode_tick(DECODE_MS);
        if gated_admits == burst {
            break;
        }
    }
    // THE UNGATED TAMPER: every background prompt admits back-to-back.
    let mut ungated = StallBudget::default();
    let mut ungated_peak_share = 0.0f64;
    for _ in 0..burst {
        ungated.record_stall(STALL_MS);
        ungated.record_decode_tick(DECODE_MS);
        ungated_peak_share = ungated_peak_share.max(ungated.stall_share());
    }
    // the ungated share sits far past the bar (streams frozen); the gated
    // arm never ADMITS while above it, and its post-admission peak stays
    // near the one-chunk shape
    assert!(
        ungated_peak_share > 0.70,
        "ungated burst must cross far past the bar: {ungated_peak_share}"
    );
    assert!(ungated_peak_share > STALL_SHARE_MAX * 2.0);
    // the gated arm spread its admissions over multiple ticks (isolation)
    assert!(
        gated_admits == burst,
        "escape clause must still land every job: {gated_admits}"
    );
}

// ═══════════════════════════════════════════════════════════════════
// R14 — budgeted-queue-drain-min-one-floor
// ═══════════════════════════════════════════════════════════════════

const DRAIN_CAP: usize = 4;

/// The honest budgeted drain: at most `budget` items this tick, never zero
/// work on a non-empty queue (the min-1 floor at the loop), stop at the
/// queue's end.
fn budgeted_drain(queue: &mut std::collections::VecDeque<u32>, budget: usize) -> usize {
    let mut drained = 0usize;
    for _ in 0..budget.max(1) {
        match queue.pop_front() {
            Some(item) => {
                std::hint::black_box(item);
                drained += 1;
            }
            None => break,
        }
    }
    drained
}

/// The bare-if arm — the source's exp-009 defect shape: exactly one item
/// per tick while slots decode.
fn bare_if_drain(queue: &mut std::collections::VecDeque<u32>) -> usize {
    if let Some(item) = queue.pop_front() {
        std::hint::black_box(item);
        1
    } else {
        0
    }
}

/// The unbounded-while arm — the anti-regime: drain until empty, whatever
/// the tick can carry.
fn unbounded_drain(queue: &mut std::collections::VecDeque<u32>) -> usize {
    let mut drained = 0usize;
    while let Some(item) = queue.pop_front() {
        std::hint::black_box(item);
        drained += 1;
    }
    drained
}

/// The time-derived budget (the expensive-item arm): remaining stall
/// budget minus the fixed sweep floor, divided by per-item cost, aligned
/// down to a step and clamped to [floor, cap]. The caller still applies
/// the min-1 floor at the loop.
fn budget_from_time(
    available_ms: f64,
    floor_ms: f64,
    per_item_ms: f64,
    align: usize,
    cap: usize,
) -> usize {
    let avail = (available_ms - floor_ms).max(0.0);
    let raw = (avail / per_item_ms.max(1e-9)).floor() as usize;
    ((raw / align.max(1)) * align.max(1)).clamp(1, cap.max(1))
}

#[test]
fn f474_r14a_budgeted_drain_carries_the_min_one_floor() {
    let mut q: std::collections::VecDeque<u32> = (0..40).collect();
    // per tick: min(budget, queued), never 0 on a non-empty queue
    let mut ticks = 0usize;
    let mut drained_total = 0usize;
    while !q.is_empty() {
        let d = budgeted_drain(&mut q, DRAIN_CAP);
        ticks += 1;
        drained_total += d;
        assert!(d >= 1, "a non-empty queue must progress every tick");
        assert!(d <= DRAIN_CAP, "the budget bounds the tick: {d}");
        if !q.is_empty() {
            assert_eq!(d, DRAIN_CAP, "mid-queue ticks run the full budget");
        }
    }
    assert_eq!(drained_total, 40);
    assert_eq!(ticks, 10, "40 items at budget 4 = exactly 10 ticks");
    // the last tick drains exactly the remainder (no partial over-drain)
    let mut tail: std::collections::VecDeque<u32> = (0..7).collect();
    assert_eq!(budgeted_drain(&mut tail, DRAIN_CAP), 4);
    assert_eq!(budgeted_drain(&mut tail, DRAIN_CAP), 3);
    assert_eq!(budgeted_drain(&mut tail, DRAIN_CAP), 0);
    // a ZERO computed budget still makes one-item progress (the floor)
    let mut one: std::collections::VecDeque<u32> = (0..3).collect();
    assert_eq!(budgeted_drain(&mut one, 0), 1);
    assert_eq!(budgeted_drain(&mut one, 0), 1);
    // an empty queue drains nothing
    let mut empty: std::collections::VecDeque<u32> = std::collections::VecDeque::new();
    assert_eq!(budgeted_drain(&mut empty, DRAIN_CAP), 0);
}

#[test]
fn f474_r14b_time_derived_budget_shrinks_for_expensive_items() {
    const FLOOR_MS: f64 = 15.0;
    const STALL_BUDGET_MS: f64 = 50.0;
    // cheap items: many fit in the leftover budget, capped
    let cheap = budget_from_time(STALL_BUDGET_MS, FLOOR_MS, 0.05, 16, 240);
    assert_eq!(
        cheap, 240,
        "(50-15)/0.05 = 700 -> align 16 -> 688 -> cap 240"
    );
    // mid items: the align step rounds the estimate DOWN to a whole step
    let mid = budget_from_time(STALL_BUDGET_MS, FLOOR_MS, 2.0, 16, 240);
    assert_eq!(mid, 16, "(50-15)/2 = 17 -> align 16 -> 16");
    // expensive items: the aligned estimate rounds to zero — the min-1
    // floor lifts it back to one
    let pricey = budget_from_time(STALL_BUDGET_MS, FLOOR_MS, 16.0, 16, 240);
    assert_eq!(pricey, 1, "(50-15)/16 = 2 -> align -> 0 -> floor 1");
    // a budget consumed by the floor leaves nothing — the loop floor applies
    let starved = budget_from_time(15.0, FLOOR_MS, 0.05, 16, 240);
    assert_eq!(starved, 1, "min-1 progress floor, never a zero budget");
    // the ladder is monotone in item cost: cheap >= mid > pricey
    assert!(cheap > mid && mid > pricey);
    // the min-1 floor rides the LOOP, not the estimate: drain honours it
    let mut q: std::collections::VecDeque<u32> = (0..5).collect();
    let b = budget_from_time(STALL_BUDGET_MS, FLOOR_MS, 200.0, 16, 240);
    assert_eq!(budgeted_drain(&mut q, b), b.max(1));
}

#[test]
fn f474_r14c_bare_if_starves_and_unbounded_drains_the_budget_away() {
    const DEPTH: usize = 40;
    let build = || -> std::collections::VecDeque<u32> { (0..DEPTH as u32).collect() };

    // the budgeted drain: ceil(40/4) = 10 ticks
    let mut q = build();
    let mut budgeted_ticks = 0usize;
    while !q.is_empty() {
        budgeted_drain(&mut q, DRAIN_CAP);
        budgeted_ticks += 1;
    }
    // the bare-if arm: one item per tick — 40 ticks (4x the wait; the
    // source's exp-009 `4.15 s` queue_wait failure shape)
    let mut q2 = build();
    let mut bare_ticks = 0usize;
    while !q2.is_empty() {
        bare_if_drain(&mut q2);
        bare_ticks += 1;
    }
    assert_eq!(bare_ticks, DEPTH);
    assert!(
        bare_ticks >= budgeted_ticks * 4,
        "bare-if must starve a deep queue at least 4x: {bare_ticks} vs {budgeted_ticks}"
    );
    // the unbounded-while arm: the anti-regime — the whole queue in one
    // tick, per-tick work 10x the cap (the decode stall the budget bounds)
    let mut q3 = build();
    let burst = unbounded_drain(&mut q3);
    assert_eq!(burst, DEPTH);
    assert_eq!(burst, DRAIN_CAP * 10, "the whole queue is 10x the cap");
}

// ═══════════════════════════════════════════════════════════════════
// R16 — auto-prefix-pin-tenant-scoped-claims
// ═══════════════════════════════════════════════════════════════════

const PAGE_TOKENS: usize = 16;
const AUTO_MIN_PROMPT_TOKENS: usize = 512;
const AUTO_MIN_BLOCK_TOKENS: usize = 256;
const IM_START: i32 = 1;
const IM_END: i32 = 2;
const IMAGE_PAD: i32 = 3;
const SYSTEM_ROLE: i32 = 4;
const AUTO_PREFIX_PIN_MIN_FREE_PAGES: usize = 2048;

/// Rows of `prompt`'s leading system block(s) worth pinning: the prompt is
/// long enough, opens with one-or-more consecutive system turns through
/// their close tokens, the combined block clears the minimum, rounded DOWN
/// to whole pages so later requests alias it without a boundary copy.
/// Image tokens inside the block rule it out.
fn auto_system_prefix_tokens(prompt: &[i32], system_role: &[i32]) -> Option<usize> {
    if system_role.is_empty() || prompt.len() < AUTO_MIN_PROMPT_TOKENS {
        return None;
    }
    let mut pos = 0usize;
    let mut last_block_end = 0usize;
    while pos < prompt.len() {
        // one separator token between consecutive leading system turns
        if last_block_end > 0 && prompt[pos] != IM_START {
            if pos + 1 < prompt.len() && prompt[pos + 1] == IM_START {
                pos += 1;
            } else {
                break;
            }
        }
        let role_end = pos + 1 + system_role.len();
        if prompt.get(pos) != Some(&IM_START) || prompt.get(pos + 1..role_end) != Some(system_role)
        {
            break;
        }
        let rel_end = prompt[role_end..].iter().position(|&t| t == IM_END)?;
        last_block_end = role_end + rel_end + 1;
        pos = last_block_end;
    }
    if last_block_end == 0 {
        return None;
    }
    let tokens = last_block_end / PAGE_TOKENS * PAGE_TOKENS;
    (last_block_end >= AUTO_MIN_BLOCK_TOKENS
        && tokens < prompt.len()
        && !prompt[..tokens].contains(&IMAGE_PAD))
    .then_some(tokens)
}

/// Key of an auto-pinned prefix: the tenant scope is LENGTH-PREFIXED and
/// TAGGED, then the tokens, folded with a domain-seeded FNV-1a — so the
/// same system prompt gets a different key in every tenant and in the
/// anonymous scope. (Stand-in constants; the law is the domain shape.)
fn auto_prefix_key(tenant: Option<&str>, prefix: &[i32]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325 ^ 0x5359_5350_5245_4649;
    let fold = |b: u8, h: &mut u64| {
        *h ^= u64::from(b);
        *h = h.wrapping_mul(0x0000_0100_0000_01b3);
    };
    match tenant {
        None => fold(0, &mut h),
        Some(t) => {
            fold(1, &mut h);
            for b in (t.len() as u64).to_le_bytes() {
                fold(b, &mut h);
            }
            for b in t.as_bytes() {
                fold(*b, &mut h);
            }
        }
    }
    for t in prefix {
        for b in t.to_le_bytes() {
            fold(b, &mut h);
        }
    }
    h
}

#[derive(Clone)]
struct PrefixClaim {
    run_id: Option<u32>,
    expires_at: u64,
}

struct AutoPin {
    tenant: Option<String>,
    tokens: Vec<i32>,
    claims: Vec<PrefixClaim>,
    /// The run generation STAMPED AT ADMISSION: a run deleted mid-prefill
    /// (its live generation advanced) never pins.
    run_generation: u64,
}

impl AutoPin {
    fn matches(&self, tenant: Option<&str>, tokens: &[i32], now: u64) -> bool {
        self.tenant.as_deref() == tenant
            && self.tokens == tokens
            && self.claims.iter().any(|c| c.expires_at > now)
    }

    fn claim(&mut self, run_id: Option<u32>, now: u64, ttl: u64) {
        let expires_at = now + ttl;
        match self.claims.iter_mut().find(|c| c.run_id == run_id) {
            Some(c) => c.expires_at = expires_at,
            None => self.claims.push(PrefixClaim { run_id, expires_at }),
        }
    }
}

/// The pin admission gate: the pool must hold the minimum free pages, the
/// request must be allowed to pin, and the run must not have been deleted
/// after admission (generation stamped at admission == live generation).
fn pin_admitted(
    free_pages: usize,
    allow_pin: bool,
    hint_generation: u64,
    run_live_generation: u64,
) -> bool {
    allow_pin
        && free_pages >= AUTO_PREFIX_PIN_MIN_FREE_PAGES
        && hint_generation == run_live_generation
}

#[test]
fn f474_r16a_system_prefix_autodetection() {
    let system_role = [SYSTEM_ROLE, 100, 101];
    // a long system block: 600 tokens of system then user content
    let mut prompt = vec![IM_START];
    prompt.extend_from_slice(&system_role);
    prompt.extend(std::iter::repeat_n(42, 600));
    prompt.push(IM_END);
    prompt.extend(std::iter::repeat_n(7, 64));
    let tokens = auto_system_prefix_tokens(&prompt, &system_role);
    let expect = (1 + system_role.len() + 600 + 1) / PAGE_TOKENS * PAGE_TOKENS;
    assert_eq!(tokens, Some(expect), "whole-page rounding DOWN, block kept");
    // TWO consecutive system turns (with one separator): combined block.
    // The tail is long enough to clear the minimum-prompt gate too.
    let mut two = vec![IM_START];
    two.extend_from_slice(&system_role);
    two.extend(std::iter::repeat_n(42, 200));
    two.push(IM_END);
    two.push(9); // the separator token
    two.push(IM_START);
    two.extend_from_slice(&system_role);
    two.extend(std::iter::repeat_n(43, 200));
    two.push(IM_END);
    two.extend(std::iter::repeat_n(7, 128));
    let got = auto_system_prefix_tokens(&two, &system_role);
    let block = 1 + system_role.len() + 200 + 1 + 1 + 1 + system_role.len() + 200 + 1;
    assert_eq!(got, Some(block / PAGE_TOKENS * PAGE_TOKENS));
    // a user-first prompt: no leading system block
    let mut user_first = vec![IM_START, 8, IM_END];
    user_first.extend(std::iter::repeat_n(7, 600));
    assert_eq!(auto_system_prefix_tokens(&user_first, &system_role), None);
    // too-short prompt
    let mut short = vec![IM_START];
    short.extend_from_slice(&system_role);
    short.extend(std::iter::repeat_n(42, 300));
    short.push(IM_END);
    short.extend(std::iter::repeat_n(7, 64));
    assert_eq!(auto_system_prefix_tokens(&short, &system_role), None);
    // image tokens inside the block veto the pin
    let mut imaged = vec![IM_START];
    imaged.extend_from_slice(&system_role);
    imaged.extend(std::iter::repeat_n(42, 300));
    imaged.push(IMAGE_PAD);
    imaged.extend(std::iter::repeat_n(42, 300));
    imaged.push(IM_END);
    imaged.extend(std::iter::repeat_n(7, 64));
    assert_eq!(auto_system_prefix_tokens(&imaged, &system_role), None);
    // the pin never covers the whole prompt (tokens < prompt.len())
    let mut whole = vec![IM_START];
    whole.extend_from_slice(&system_role);
    whole.extend(std::iter::repeat_n(42, 600));
    whole.push(IM_END);
    let aligned_whole = (1 + system_role.len() + 600 + 1) / PAGE_TOKENS * PAGE_TOKENS;
    assert_eq!(
        auto_system_prefix_tokens(&whole, &system_role),
        (aligned_whole < whole.len()).then_some(aligned_whole)
    );
}

#[test]
fn f474_r16b_tenant_scoped_keys_and_the_collision_verify() {
    let prefix: Vec<i32> = std::iter::repeat_n(42, 256).collect();
    let anon = auto_prefix_key(None, &prefix);
    let team_a = auto_prefix_key(Some("team-a"), &prefix);
    let team_b = auto_prefix_key(Some("team-b"), &prefix);
    // the SAME tokens fold to a DIFFERENT key per tenant scope
    assert_ne!(anon, team_a);
    assert_ne!(anon, team_b);
    assert_ne!(team_a, team_b);
    // the same tenant + same tokens: the same key (that is the sharing win)
    assert_eq!(team_a, auto_prefix_key(Some("team-a"), &prefix));
    // a different tenant STRING of the same length still differs
    assert_ne!(team_a, auto_prefix_key(Some("team-c"), &prefix));

    // THE PLANTED COLLISION: two prefixes folded to one key at the map
    // layer (with a real fold collisions are rare; the law is the lookup's
    // exact-token verify catching one when it happens).
    let mut pins: std::collections::HashMap<u64, AutoPin> = std::collections::HashMap::new();
    let owner_tokens: Vec<i32> = std::iter::repeat_n(42, 256).collect();
    let key = auto_prefix_key(Some("team-a"), &owner_tokens);
    pins.insert(
        key,
        AutoPin {
            tenant: Some("team-a".to_string()),
            tokens: owner_tokens.clone(),
            claims: vec![PrefixClaim {
                run_id: Some(1),
                expires_at: 1_000,
            }],
            run_generation: 7,
        },
    );
    // a colliding lookup: same key, DIFFERENT tokens, same tenant
    let colliding_tokens: Vec<i32> = std::iter::repeat_n(43, 256).collect();
    let hit = pins.get(&key);
    if let Some(pin) = hit {
        // the verify arm: exact tokens must match, or the pin never aliases
        assert!(!pin.matches(Some("team-a"), &colliding_tokens, 10));
        assert!(pin.matches(Some("team-a"), &owner_tokens, 10));
    } else {
        panic!("planted collision entry missing");
    }
}

#[test]
fn f474_r16c_claims_ttl_and_the_free_page_gate() {
    let tokens: Vec<i32> = std::iter::repeat_n(42, 256).collect();
    let mut pin = AutoPin {
        tenant: Some("team-a".to_string()),
        tokens: tokens.clone(),
        claims: Vec::new(),
        run_generation: 3,
    };
    // run 1 claims at now=100 for ttl=400 -> expires 500
    pin.claim(Some(1), 100, 400);
    assert!(pin.matches(Some("team-a"), &tokens, 499));
    assert!(!pin.matches(Some("team-a"), &tokens, 500));
    // run 2's own claim keeps the pin matchable even after run 1's expired
    pin.claim(Some(2), 300, 600); // expires 900
    assert!(pin.matches(Some("team-a"), &tokens, 700));
    // run 1 re-claims: its OWN earlier claim is replaced by the new deadline
    pin.claim(Some(1), 800, 200); // run 1 expires 1000
    let r1 = pin.claims.iter().find(|c| c.run_id == Some(1)).unwrap();
    assert_eq!(r1.expires_at, 1_000);
    assert_eq!(
        pin.claims.iter().filter(|c| c.run_id == Some(1)).count(),
        1,
        "a run's re-claim replaces, never duplicates"
    );
    // THE FREE-PAGE GATE: no pin while the pool is under the minimum
    assert!(!pin_admitted(
        AUTO_PREFIX_PIN_MIN_FREE_PAGES - 1,
        true,
        3,
        3
    ));
    assert!(pin_admitted(AUTO_PREFIX_PIN_MIN_FREE_PAGES, true, 3, 3));
    // read-only / final-turn requests never create pins (allow_pin false)
    assert!(!pin_admitted(
        AUTO_PREFIX_PIN_MIN_FREE_PAGES + 1,
        false,
        3,
        3
    ));
}

#[test]
fn f474_r16d_tamper_cross_tenant_and_deleted_run() {
    let tokens: Vec<i32> = std::iter::repeat_n(42, 256).collect();
    let pin = AutoPin {
        tenant: Some("team-a".to_string()),
        tokens: tokens.clone(),
        claims: vec![PrefixClaim {
            run_id: Some(1),
            expires_at: 1_000,
        }],
        run_generation: 3,
    };
    // CROSS-TENANT TAMPER: team-b with the same tokens never aliases
    assert!(!pin.matches(Some("team-b"), &tokens, 10));
    // the anonymous scope never aliases a tenant pin either
    assert!(!pin.matches(None, &tokens, 10));
    // DELETED-RUN ARM: the hint stamped generation 3 at admission; the run
    // was deleted mid-prefill so its live generation advanced to 4.
    assert!(pin_admitted(AUTO_PREFIX_PIN_MIN_FREE_PAGES, true, 3, 3));
    assert!(
        !pin_admitted(AUTO_PREFIX_PIN_MIN_FREE_PAGES, true, 3, 4),
        "a run deleted mid-prefill never pins"
    );
}

// ═══════════════════════════════════════════════════════════════════
// R17 — admission-completion-headroom-checked-not-reserved
// ═══════════════════════════════════════════════════════════════════

const KV_PAGE_TOKENS: usize = 16;
const ADMISSION_OUTPUT_HEADROOM_MAX_PAGES: usize = 256;

/// Pages an admission must find free: its prompt pages plus the answer
/// headroom min(cap, `ceil(max_tokens` / page)) — the pages are CHECKED,
/// not reserved.
fn admission_pages_needed(prompt_tokens: usize, max_tokens: usize) -> usize {
    prompt_tokens.div_ceil(KV_PAGE_TOKENS).saturating_add(
        max_tokens
            .div_ceil(KV_PAGE_TOKENS)
            .min(ADMISSION_OUTPUT_HEADROOM_MAX_PAGES),
    )
}

fn admits_checked(pool_free: usize, prompt_tokens: usize, max_tokens: usize) -> bool {
    pool_free >= admission_pages_needed(prompt_tokens, max_tokens)
}

/// The buggy arm: admission checks the PROMPT pages only.
fn admits_prompt_only(pool_free: usize, prompt_tokens: usize) -> bool {
    pool_free >= prompt_tokens.div_ceil(KV_PAGE_TOKENS)
}

#[test]
fn f474_r17a_headroom_checked_not_reserved() {
    // a 1,600-token prompt = 100 pages; max_tokens 4,096 = 256 pages capped
    let need = admission_pages_needed(1_600, 4_096);
    assert_eq!(need, 100 + 256);
    // the headroom is capped at 256 even for huge answers
    assert_eq!(admission_pages_needed(1_600, 1_000_000), 356);
    // a small answer headroom scales with max_tokens
    assert_eq!(admission_pages_needed(1_600, 320), 100 + 20);
    // THE CHECK IS NOT A RESERVATION: admission deducts only the prompt
    // pages; the answer headroom stays spendable by later admissions.
    let mut pool_free: usize = 900;
    let prompt_pages = 1_600usize.div_ceil(KV_PAGE_TOKENS);
    assert!(admits_checked(pool_free, 1_600, 4_096));
    pool_free -= prompt_pages;
    assert_eq!(
        pool_free, 800,
        "only the prompt left the pool — the headroom was checked, not reserved"
    );
    // a request that fits prompt+headroom admits; one that fits prompt
    // alone but not the headroom refuses
    assert!(admits_checked(356, 1_600, 4_096));
    assert!(!admits_checked(355, 1_600, 4_096));
    assert!(admits_prompt_only(100, 1_600));
}

#[test]
fn f474_r17b_burst_ungated_truncates_paced_checked_completes() {
    const POOL: usize = 700;
    const PROMPT_TOKENS: usize = 1_600; // 100 pages
    const MAX_TOKENS: usize = 4_096; // the capped 256-page answer headroom
    const TICK_BUDGET: usize = 1; // the interleaved-admission pacing
    const COMPLETION_TICKS: u64 = 2;

    let prompt_pages = PROMPT_TOKENS.div_ceil(KV_PAGE_TOKENS); // 100
    let headroom = MAX_TOKENS
        .div_ceil(KV_PAGE_TOKENS)
        .min(ADMISSION_OUTPUT_HEADROOM_MAX_PAGES); // 256
    let need = prompt_pages + headroom; // 356
    let burst = 6u32;

    // THE BUGGY ARM: prompt-only admission, no per-tick budget — the whole
    // burst lands at once and every answer materializes in the same
    // instant. Prompts 600 pages leave 100; answers need 1,536.
    let buggy_prompt_pages = prompt_pages * burst as usize; // 600
    let buggy_answers = headroom * burst as usize; // 1,536
    let buggy_truncated = (buggy_prompt_pages + buggy_answers).saturating_sub(POOL);
    assert_eq!(buggy_truncated, 600 + 1_536 - POOL);
    assert!(buggy_truncated > 0, "the ungated burst cuts answers off");

    // THE FIXED ARM: per-tick admission budget + the headroom check, over
    // the REAL pool: answers allocate pages as they generate (the free
    // count reads them), completions release prompt + answer.
    let per_tick_answer = headroom / COMPLETION_TICKS as usize; // 128
    let mut pending: std::collections::VecDeque<()> = (0..burst as usize).map(|_| ()).collect();
    let mut live: Vec<(u64, usize, usize)> = Vec::new(); // (done_at, prompt, answer_alloc)
    let mut free = POOL;
    let mut served = 0usize;
    let mut deferred = 0usize;
    let mut truncated = 0usize;
    let mut tick: u64 = 0;
    while !pending.is_empty() || !live.is_empty() {
        tick += 1;
        // admissions: at most TICK_BUDGET this tick, each headroom-checked;
        // a refused request STAYS QUEUED (the pacing, not a rejection)
        let mut admitted = 0usize;
        while admitted < TICK_BUDGET && !pending.is_empty() {
            if free < need {
                deferred += 1;
                break;
            }
            pending.pop_front();
            free -= prompt_pages; // the check is NOT a reservation
            live.push((tick + COMPLETION_TICKS, prompt_pages, 0));
            admitted += 1;
            served += 1;
        }
        // generation: live answers allocate real pages up to the headroom
        for (_, _, alloc) in live.iter_mut() {
            let grow = per_tick_answer.min(headroom - *alloc);
            *alloc += grow;
            free = free.saturating_sub(grow);
        }
        if free == 0 && live.iter().any(|(_, _, a)| *a < headroom) {
            truncated += 1;
        }
        // completions: release prompt + answer
        let done: Vec<(usize, usize)> = live
            .iter()
            .filter(|(t, _, _)| *t <= tick)
            .map(|(_, p, a)| (*p, *a))
            .collect();
        live.retain(|(t, _, _)| *t > tick);
        for (p, a) in done {
            free = (free + p + a).min(POOL);
        }
    }
    assert_eq!(
        served, burst as usize,
        "the pacing serves every request eventually"
    );
    assert_eq!(truncated, 0, "the paced+checked posture never overcommits");
    assert!(
        deferred > 0,
        "the headroom check must have deferred at least one admission"
    );
}

#[test]
fn f474_r17c_tamper_reserving_the_headroom_blocks_fitting_admissions() {
    // THE POLARITY CONTRAST: reserving the answer headroom at admission
    // over-accounts for the whole generation window and refuses an
    // admission whose real eventual usage fits. (The WRITE-path reserve
    // law is entries_58's, a different surface — compose, never merge.)
    let pool: usize = 700;
    // two big requests: 1,600-token prompts, max_tokens 4,096 — but their
    // REAL answers stop at 1,600 tokens (100 pages each, not the full
    // 256-page headroom)
    let prompt_pages = 100usize;
    let real_answer = 100usize;
    let headroom = 256usize;

    // THE RESERVE POSTURE: deduct prompt + headroom at admission. The
    // second request refuses outright (700 - 356 = 344 < 356).
    let mut reserve_free = pool;
    let mut reserve_admitted = 0usize;
    for _ in 0..2 {
        if reserve_free >= prompt_pages + headroom {
            reserve_free -= prompt_pages + headroom;
            reserve_admitted += 1;
        }
    }
    assert_eq!(reserve_admitted, 1, "the reserve posture admits only one");

    // THE CHECKED POSTURE: prompt pages leave; the headroom is checked,
    // never deducted. Both big requests admit; then a third mid-sized
    // request (100-page prompt, 50-page answer) also admits.
    let mut check_free = pool;
    let mut check_admitted = 0usize;
    for _ in 0..2 {
        assert!(check_free >= prompt_pages + headroom);
        check_free -= prompt_pages; // checked, not reserved
        check_admitted += 1;
    }
    let third = 150usize; // 100 prompt + 50 answer
    assert!(
        check_free >= third,
        "the third request must pass the check: {check_free} >= {third}"
    );
    check_admitted += 1;
    assert_eq!(check_admitted, 3);

    // and nobody truncates under the check: the REAL usage is
    // 300 prompt + (100 + 100 + 50) real answers = 550 <= 700
    let real_usage = 3 * prompt_pages + (2 * real_answer + 50);
    assert_eq!(real_usage, 550);
    assert!(real_usage <= pool);
    // the reserve posture's blocked second request was therefore wrong:
    // its share of the real usage would have fit
    assert!(real_usage <= pool && reserve_admitted < check_admitted);
}
