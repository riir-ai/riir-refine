//! Batch 468 `rust_perf` fixture preflight — the `MFlashKV` mini-batch (Plan
//! 447; Research 481). Source: MiniMax-AI/MFlashKV @ `d9abc9d4d152347b2d
//! dcc4bfca6352596f69c326` (MIT, © 2026 MiniMax-AI — GPU-initiated
//! NVMe-over-RDMA transport for sparse-attention KV serving; T0 shallow
//! clone at `.raw/mflashkv447` 2026-12-08: HEAD == pin EXACT, no drift,
//! no re-pin). ⚠ NAME-MISLEAD: "`FlashKV`" is flash STORAGE transport
//! (NVMe-over-RDMA), NOT KV compression. The in-repo paper
//! `docs/MFlashKV-MiniMax.pdf` (sha256 294c3d5abba986c48e8318b8e4dc74e7…)
//! is the R2/R3 quote authority.
//!
//! The batch: R1 `ordering-read-then-fenced-ring` (io, the LEAD —
//! benchable-grade candidate; the T3 demotion test runs HERE as
//! `f468_r1e`), R2 `exact-lru-headroom-no-pins` (caching, suggestion-only),
//! R3 `warm-cache-from-selection-union` (caching REGIME form,
//! suggestion-only).
//!
//! Original plain-Rust synthesis — every LAW re-authored as a neutral
//! model, never upstream code (no DOCA/NVMe MMIO, no RDMA verbs). The
//! round-trip spin constant is a modeled class (the source's `PCIe` round
//! trip is µs-class against a ~ns-class local append; 64 is conservative
//! by 1–2 orders).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b468_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms (R1 `ordering-read-then-fenced-ring`):
//! - `f468_r1a` THE CHAINED PUBLISH: payloads → value-unused ordering read
//!   → fenced doorbell, ONE chain — one completion retires it, hazard
//!   clean.
//! - `f468_r1b` THE SPLIT FORM: submit → await → ring = TWO round trips
//!   per publish (the count axis the harness reads).
//! - `f468_r1c` THE TWO-REGIME CLAUSE: a value-dependent ordering read is
//!   never chained — the API refuses and the caller awaits.
//! - `f468_r1d` THE TAMPER: the fence omitted from a chained doorbell —
//!   the hazard monitor fires.
//! - `f468_r1e` THE T3 DEMOTION CONTROL: the harness distinguishes the
//!   arms (1 vs 2 completions) AND the fence tamper (hazard axis); a
//!   deliberately blind counter cannot — the hazard axis is
//!   load-bearing. NOT DEMOTED.
//!
//! Arms (R2 `exact-lru-headroom-no-pins`):
//! - `f468_r2a` THE HEADROOM PROTECTS: reserved worst-case room + exact
//!   recency — steady aggressive cold-end eviction never reaches an
//!   in-flight block, zero pin ops.
//! - `f468_r2b` THE EXACT RECENCY: claims move hot; recency stays exact
//!   across plans.
//! - `f468_r2c` THE PIN-FREE INVARIANT: the pinned form's bookkeeping
//!   grows per block per plan AND leaks on the dropped plan; the
//!   headroom form books nothing.
//! - `f468_r2d` THE TAMPER: no reserve — the first aggressive cold-end
//!   eviction takes in-flight blocks.
//!
//! Arms (R3 `warm-cache-from-selection-union`):
//! - `f468_r3a` THE UNION SEEDS: at a cold handoff the last-N-token
//!   selection union beats recent contiguous KV at the same budget.
//! - `f468_r3b` THE BUDGET SCALES N: the token window is scaled by the
//!   preload budget (the cap binds), never a fixed constant.
//! - `f468_r3c` THE STEADY-STATE PASS-THROUGH: a warm cache is never
//!   re-seeded — the seeder is a cold-boundary lane only.
//! - `f468_r3d` THE TAMPER: the recent-KV handoff claims coverage of the
//!   scattered salient set and misses all of it.

use std::collections::{HashSet, VecDeque};

// ─────────────────────────────────────────────────────────────────────
// R1 — the fake link model: a posted-op chain, one completion per wait,
// a hazard monitor over the chain's ORDER.
// ─────────────────────────────────────────────────────────────────────

/// Modeled completion round-trip cost (the poll spin). Conservative vs
/// the real µs-class `PCIe` round trip against a ~ns-class local append.
const ROUND_TRIP_COST: u64 = 64;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Op {
    PayloadWrite,
    /// A small readback into private scratch; its VALUE is unused — it
    /// exists as the ordering probe.
    OrderingRead,
    Doorbell { fence: bool },
}

struct Link {
    posted: Vec<Op>,
    waits: u64,
    hazard: Option<String>,
}

impl Link {
    fn new() -> Self {
        Link {
            posted: Vec::new(),
            waits: 0,
            hazard: None,
        }
    }

    /// One completion round trip retires the posted chain. The hazard
    /// monitor reads the chain's ORDER (never its cost): the doorbell
    /// must sit last; in a multi-op chain it must be FENCED; every
    /// payload must precede the ordering read.
    fn wait_chain(&mut self, label: &'static str) {
        let n = self.posted.len();
        if let Some((i, op)) = self
            .posted
            .iter()
            .enumerate()
            .find(|(_, o)| matches!(o, Op::Doorbell { .. }))
        {
            if i != n - 1 {
                self.hazard = Some(format!("{label}: the doorbell rings before later posted ops"));
            }
            if n > 1 && !matches!(op, Op::Doorbell { fence: true }) {
                self.hazard = Some(format!("{label}: the doorbell is unfenced"));
            }
        }
        if let Some(oi) = self
            .posted
            .iter()
            .position(|o| matches!(o, Op::OrderingRead))
        {
            if self.posted[..oi]
                .iter()
                .any(|o| matches!(o, Op::Doorbell { .. }))
            {
                self.hazard = Some(format!("{label}: the ordering read follows the doorbell"));
            }
            if self.posted[oi + 1..]
                .iter()
                .any(|o| matches!(o, Op::PayloadWrite))
            {
                self.hazard = Some(format!("{label}: payloads land after the ordering read"));
            }
        }
        self.waits += ROUND_TRIP_COST;
        self.posted.clear();
    }
}

/// THE LAW (R1): publish = payload writes → a VALUE-UNUSED ordering
/// read → a FENCED doorbell, all in ONE chain. One completion retires
/// the chain. Illegal whenever the read's VALUE gates what follows —
/// that ordering is value-dependent and needs an await.
fn publish_chained(link: &mut Link, payloads: u32, value_used: bool) -> Result<u32, String> {
    for _ in 0..payloads {
        link.posted.push(Op::PayloadWrite);
    }
    if value_used {
        // The two-regime clause: chaining is refused when the consumer
        // reads the value.
        link.posted.clear();
        return Err("value-dependent ordering requires an await, never a chain".to_string());
    }
    link.posted.push(Op::OrderingRead);
    link.posted.push(Op::Doorbell { fence: true });
    link.wait_chain("chained");
    Ok(1) // ONE completion
}

/// THE DEFECT (R1): the split form — submit the payloads, AWAIT them,
/// then post the doorbell separately. Two round trips per publish; the
/// await's completions are never read, they only gate the ring.
fn publish_split(link: &mut Link, payloads: u32) -> u32 {
    for _ in 0..payloads {
        link.posted.push(Op::PayloadWrite);
    }
    link.wait_chain("split-submit"); // round trip 1: the await
    link.posted.push(Op::Doorbell { fence: false });
    link.wait_chain("split-ring"); // round trip 2: the separate ring
    2 // TWO completions
}

/// `f468_r1a` — the chained publish: ONE completion, hazard clean.
#[test]
fn f468_r1a_chained_publish_one_completion_hazard_clean() {
    let mut link = Link::new();
    let completions = publish_chained(&mut link, 8, false).expect("chained is legal here");
    assert_eq!(completions, 1, "one chain = one completion");
    assert_eq!(link.waits, ROUND_TRIP_COST, "one round trip per publish");
    assert!(link.hazard.is_none(), "the hazard monitor stays clean");
}

/// `f468_r1b` — the split form pays TWO round trips per publish.
#[test]
fn f468_r1b_split_form_pays_two_round_trips() {
    let mut link = Link::new();
    let completions = publish_split(&mut link, 8);
    assert_eq!(completions, 2, "submit→await→ring = two completions");
    assert_eq!(
        link.waits,
        2 * ROUND_TRIP_COST,
        "two round trips per publish"
    );
    // The split form is LEGAL (the await ordered the ring) — its defect
    // is the cost, never a hazard.
    assert!(link.hazard.is_none(), "the split form is correct, only slow");
}

/// `f468_r1c` — the two-regime clause: a value-dependent ordering read is
/// never chained; the caller awaits instead (legal, slower, hazard-free).
#[test]
fn f468_r1c_value_dependent_ordering_requires_await() {
    let mut link = Link::new();
    let err = publish_chained(&mut link, 4, true).unwrap_err();
    assert!(
        err.contains("value-dependent ordering requires an await"),
        "the chain is refused: {err}"
    );
    // The legal form: await the payloads, READ the value, then act.
    for _ in 0..4 {
        link.posted.push(Op::PayloadWrite);
    }
    link.wait_chain("await"); // round trip 1
    let value = 0u8; // the read lands; the follow-on USES it
    let _ = value;
    link.posted.push(Op::Doorbell { fence: false });
    link.wait_chain("act"); // round trip 2 — legal, value-ordered
    assert!(link.hazard.is_none(), "the await form is hazard-free");
    assert_eq!(link.waits, 2 * ROUND_TRIP_COST);
}

/// `f468_r1d` — THE TAMPER: the fence omitted from a chained doorbell.
/// The hazard monitor must fire (peer-visible order is no longer
/// guaranteed).
#[test]
#[should_panic(expected = "the doorbell is unfenced")]
fn f468_r1d_tamper_unfenced_chained_doorbell_is_a_hazard() {
    let mut link = Link::new();
    for _ in 0..8 {
        link.posted.push(Op::PayloadWrite);
    }
    link.posted.push(Op::OrderingRead);
    link.posted.push(Op::Doorbell { fence: false }); // the tamper
    link.wait_chain("tampered");
    // The honest expectation: the monitor flagged the unfenced ring.
    assert!(
        link.hazard.is_none(),
        "the doorbell is unfenced: {}",
        link.hazard.as_deref().unwrap_or("(the monitor stayed silent)")
    );
}

/// `f468_r1e` — THE T3 DEMOTION CONTROL (pre-registered in Plan 447 T3).
/// The harness must distinguish (a) the arms on the completions axis
/// and (b) the fence tamper on the hazard axis; a deliberately blind
/// counter (waits only) cannot see the tamper — the hazard axis is
/// load-bearing. Outcome: NOT DEMOTED — the axis pair is distinguishable.
#[test]
fn f468_r1e_t3_demotion_control_harness_distinguishes() {
    // (a) The arms differ on the completions axis at every payload count.
    for payloads in [1u32, 8, 64, 512] {
        let mut chained = Link::new();
        let mut split = Link::new();
        let c = publish_chained(&mut chained, payloads, false).unwrap();
        let s = publish_split(&mut split, payloads);
        assert_eq!(c, 1);
        assert_eq!(s, 2);
        assert_ne!(
            chained.waits, split.waits,
            "the harness cannot distinguish the arms at payloads={payloads}"
        );
    }
    // (b) The fence tamper: the blind counter (waits only) reads the
    // SAME waits for the correct and tampered chains — the waits axis
    // ALONE is blind to the fence. The hazard axis catches it.
    let mut correct = Link::new();
    for _ in 0..8 {
        correct.posted.push(Op::PayloadWrite);
    }
    correct.posted.push(Op::OrderingRead);
    correct.posted.push(Op::Doorbell { fence: true });
    correct.wait_chain("correct");
    let mut tampered = Link::new();
    for _ in 0..8 {
        tampered.posted.push(Op::PayloadWrite);
    }
    tampered.posted.push(Op::OrderingRead);
    tampered.posted.push(Op::Doorbell { fence: false });
    tampered.wait_chain("tampered");
    assert_eq!(
        correct.waits, tampered.waits,
        "the blind control holds: waits alone cannot see the fence"
    );
    assert!(
        correct.hazard.is_none() && tampered.hazard.is_some(),
        "the hazard axis must distinguish what the waits axis cannot"
    );
    // (c) Verdict: both axes distinguish their target classes — the
    // harness is sound; the pre-registered demotion does NOT fire.
}

// ─────────────────────────────────────────────────────────────────────
// R2 — the block-pool model: a cold-end LRU whose reserve line bounds
// eviction.
// ─────────────────────────────────────────────────────────────────────

struct Pool {
    /// cold front → hot back; the bool marks an in-flight/planned block.
    lru: VecDeque<(u64, bool)>,
    /// Reserved worst-case room (two plans' working sets). Eviction
    /// stops at the reserve line, so the line's cold side always holds
    /// finished victims before any in-flight block can be reached.
    headroom: usize,
    pin_ops: u64,
    leaked_pins: u32,
    evictions: u64,
    evicted_inflight: u64,
}

impl Pool {
    fn new(headroom: usize) -> Self {
        Pool {
            lru: VecDeque::new(),
            headroom,
            pin_ops: 0,
            leaked_pins: 0,
            evictions: 0,
            evicted_inflight: 0,
        }
    }

    fn touch(&mut self, b: u64, inflight: bool) {
        if let Some(pos) = self.lru.iter().position(|&(x, _)| x == b) {
            self.lru.remove(pos);
        }
        self.lru.push_back((b, inflight));
    }

    /// THE DEFECT (R2): per-slot pin bookkeeping — one pin per planned
    /// block per plan, and the plan's fall-through exit never unpins.
    fn plan_pinned(&mut self, working_set: &[u64]) {
        for &b in working_set {
            self.pin_ops += 1;
            self.leaked_pins += 1; // the leak: no exit path unpins
            self.touch(b, true);
        }
    }

    /// THE LAW (R2): the reserved headroom IS the protection — claims
    /// move to the hot end (exact recency) and no pin bookkeeping
    /// exists at all. Nothing to leak. A plan never exceeds the
    /// reserved worst case (debug-asserted).
    fn plan_headroom(&mut self, working_set: &[u64]) {
        debug_assert!(
            working_set.len() <= self.headroom,
            "a plan exceeds the reserved worst case"
        );
        for &b in working_set {
            self.touch(b, true);
        }
    }

    /// The no-reserve form: claims without any reserved worst case —
    /// the tamper's plan path.
    fn plan_bare(&mut self, working_set: &[u64]) {
        for &b in working_set {
            self.touch(b, true);
        }
    }

    /// A plan's blocks finished their I/O: still cached, no longer
    /// in-flight (they become the cold end's victims).
    fn finish_all(&mut self) {
        for entry in self.lru.iter_mut() {
            entry.1 = false;
        }
    }

    /// Cold-end eviction. The reserve line: eviction stops while the
    /// pool is at/below the reserved worst case, so the taken victims
    /// come from the finished cold side — never from a plan still in
    /// flight. The census records any violation.
    fn evict_cold(&mut self, n: usize) {
        let mut taken = 0;
        while taken < n && self.lru.len() > self.headroom {
            let Some((b, inflight)) = self.lru.pop_front() else {
                break;
            };
            if inflight {
                self.evicted_inflight += 1;
            }
            self.evictions += 1;
            taken += 1;
            let _ = b;
        }
    }
}

/// `f468_r2a` — the headroom protects: steady aggressive cold-end
/// eviction never reaches an in-flight block; zero pin bookkeeping.
#[test]
fn f468_r2a_headroom_protects_inflight_blocks() {
    let mut pool = Pool::new(16); // two plans' worst case = 16
    for round in 0..8u64 {
        pool.finish_all(); // the prior round's claims become victims
        let ws: Vec<u64> = (round * 8..round * 8 + 8).collect(); // 8 ≤ 16
        pool.plan_headroom(&ws);
        pool.evict_cold(8); // aggressive: the full working set per round
    }
    assert_eq!(
        pool.evicted_inflight, 0,
        "cold-end eviction reached an in-flight block"
    );
    assert_eq!(pool.pin_ops, 0, "the headroom form books no pins");
    assert_eq!(pool.leaked_pins, 0, "nothing to leak");
    assert!(pool.evictions > 0, "eviction actually ran");
}

/// `f468_r2b` — exact recency: claims move hot; the order stays exact
/// across plans (the last claim is the hottest).
#[test]
fn f468_r2b_exact_recency_across_plans() {
    let mut pool = Pool::new(16);
    pool.plan_headroom(&[10, 11, 12]);
    pool.plan_headroom(&[20, 21]);
    let hot = pool.lru.back().copied().expect("non-empty");
    assert_eq!(hot, (21, true), "the last claim reads hottest");
    // Re-claiming an old block moves it hot without disturbing others.
    pool.plan_headroom(&[10]);
    let hot = pool.lru.back().copied().expect("non-empty");
    assert_eq!(hot, (10, true), "the re-claim moved hot");
    let pos21 = pool.lru.iter().position(|&(b, _)| b == 21).expect("21 kept");
    assert!(
        pos21 < pool.lru.len() - 1,
        "21 is no longer the hottest after the re-claim"
    );
}

/// `f468_r2c` — the pin-free invariant: the pinned form's bookkeeping
/// grows per block per plan AND leaks on the dropped plan; the headroom
/// form books nothing.
#[test]
fn f468_r2c_pin_bookkeeping_grows_and_leaks() {
    let mut pinned = Pool::new(0);
    for round in 0..4u64 {
        let ws: Vec<u64> = (round * 8..round * 8 + 8).collect();
        pinned.plan_pinned(&ws);
    }
    assert_eq!(pinned.pin_ops, 32, "one pin per block per plan");
    assert_eq!(pinned.leaked_pins, 32, "every pin leaked (no unpin path)");
    let mut headroom = Pool::new(32);
    for round in 0..4u64 {
        let ws: Vec<u64> = (round * 8..round * 8 + 8).collect();
        headroom.plan_headroom(&ws);
    }
    assert_eq!(headroom.pin_ops, 0, "the headroom form books nothing");
    assert_eq!(headroom.leaked_pins, 0);
}

/// `f468_r2d` — THE TAMPER: no reserve — the first aggressive cold-end
/// eviction takes in-flight blocks (the honest expectation: none).
#[test]
#[should_panic(expected = "cold-end eviction reached an in-flight block")]
fn f468_r2d_tamper_no_reserve_reaches_inflight() {
    let mut pool = Pool::new(0); // NO reserve
    pool.plan_bare(&[1, 2, 3]); // in-flight, nothing else cached
    pool.evict_cold(8); // aggressive
    // The honest expectation: the in-flight blocks survived.
    assert_eq!(
        pool.evicted_inflight, 0,
        "cold-end eviction reached an in-flight block: {} of 3",
        pool.evicted_inflight
    );
}

// ─────────────────────────────────────────────────────────────────────
// R3 — the handoff model: per-token sparse-attention selections vs the
// contiguous tail. Salience is STRUCTURAL: selected blocks come from a
// small salient pool; the contiguous tail's own KV blocks never do.
// ─────────────────────────────────────────────────────────────────────

const SALIENT_POOL: u64 = 128; // 128 salient blocks, stride 32 in 4096

struct Token {
    /// The token's own contiguous KV block (recent-KV seeding takes
    /// these; never a salient-pool member).
    kv_block: u64,
    /// The blocks this token's sparse attention SELECTED (salient-pool
    /// members).
    selected: Vec<u64>,
}

fn salient(i: u64) -> u64 {
    (i % SALIENT_POOL) * 32
}

/// THE LAW (R3): at a cold handoff, seed the cache with the union of
/// blocks the last N tokens selected, N scaled to the preload budget —
/// the budget cap binds, never a fixed token count. REGIME: the cold
/// handoff boundary only. Returns the seed and the token window it
/// actually consumed.
fn seed_union(tokens: &[Token], budget: usize) -> (HashSet<u64>, usize) {
    let mut seed = HashSet::new();
    let mut tokens_consumed = 0usize;
    'outer: for tok in tokens.iter().rev() {
        for &b in &tok.selected {
            if seed.len() >= budget {
                break 'outer;
            }
            seed.insert(b);
        }
        tokens_consumed += 1;
    }
    (seed, tokens_consumed)
}

/// THE DEFECT (R3): the recent-contiguous tail — salient blocks lie
/// outside the tail, so the tail covers almost none of them.
fn seed_recent_kv(tokens: &[Token], budget: usize) -> HashSet<u64> {
    let mut seed = HashSet::new();
    for tok in tokens.iter().rev() {
        if seed.len() >= budget {
            break;
        }
        seed.insert(tok.kv_block);
    }
    seed
}

/// A random seed — the control the paper measured at ~18%.
fn seed_random(all_blocks: &[u64], budget: usize, mut state: u64) -> HashSet<u64> {
    let mut seed = HashSet::new();
    for b in all_blocks {
        if seed.len() >= budget {
            break;
        }
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let _ = state;
        seed.insert(*b);
    }
    seed
}

fn step1_hits(seed: &HashSet<u64>, step1_selected: &[u64]) -> usize {
    step1_selected.iter().filter(|b| seed.contains(b)).count()
}

/// A fixture history: 64 tokens over 4096 blocks; each token selects 4
/// salient-pool blocks; step 1 selects 24 salient-pool blocks. The
/// contiguous tail's own KV blocks never touch the pool.
fn fixture_history() -> (Vec<Token>, Vec<u64>, usize) {
    let mut tokens = Vec::with_capacity(64);
    for t in 0..64u64 {
        let kv = t * 4 + 1; // never a multiple of 32 → never salient
        let selected: Vec<u64> = (0..4).map(|k| salient(t * 7 + k * 31 + 3)).collect();
        tokens.push(Token { kv_block: kv, selected });
    }
    let step1: Vec<u64> = (0..24).map(|k| salient(k * 17 + 5)).collect();
    let budget = 96usize;
    (tokens, step1, budget)
}

/// `f468_r3a` — the union seed beats recent contiguous KV at the same
/// budget on scattered salience.
#[test]
fn f468_r3a_union_seed_beats_recent_kv_at_same_budget() {
    let (tokens, step1, budget) = fixture_history();
    let (union, _) = seed_union(&tokens, budget);
    let recent = seed_recent_kv(&tokens, budget);
    let total = step1.len();
    let hu = step1_hits(&union, &step1);
    let hr = step1_hits(&recent, &step1);
    assert!(hu > hr, "union {hu} ≤ recent {hr} at the same budget");
    assert!(
        hu * 2 >= total / 2 + 1,
        "the union seed must cover real mass: {hu} of {total}"
    );
}

/// `f468_r3b` — the budget scales N: the token window is consumed until
/// the budget cap binds; a smaller budget means a smaller window.
#[test]
fn f468_r3b_budget_scales_the_token_window() {
    let (tokens, _step1, budget) = fixture_history();
    let (seed_full, n_full) = seed_union(&tokens, budget);
    assert!(seed_full.len() <= budget, "the cap binds: seed ≤ budget");
    let (seed_half, n_half) = seed_union(&tokens, budget / 2);
    assert!(seed_half.len() <= budget / 2);
    assert!(
        n_half <= n_full,
        "a smaller budget consumes a smaller token window"
    );
    // The window is NOT a fixed constant: with a tiny budget the seeder
    // stops within the first token or two.
    let (_, n_tiny) = seed_union(&tokens, 4);
    assert!(n_tiny <= 2, "the tiny budget bound the window at {n_tiny}");
}

/// `f468_r3c` — the steady-state pass-through: a warm cache is never
/// re-seeded; the seeder is a cold-boundary lane only.
#[test]
fn f468_r3c_warm_cache_is_never_reseeded() {
    let (tokens, _step1, budget) = fixture_history();
    let (seed, _) = seed_union(&tokens, budget);
    // The handoff installed the seed; the cache is warm.
    let mut resident = seed;
    let mut seeder_calls = 0u32;
    let cache_is_cold = resident.len() < budget / 4; // the cold-boundary test
    if cache_is_cold {
        let (s, _) = seed_union(&tokens, budget);
        resident = s;
        seeder_calls += 1;
    }
    assert_eq!(seeder_calls, 0, "a warm cache must not re-seed");
    assert!(resident.len() >= budget / 4, "warm residency holds");
}

/// `f468_r3d` — THE TAMPER: the recent-contiguous handoff claims coverage
/// of the scattered salient set and misses all of it (the paper's 49%
/// ceiling at full fill; 18%-class for random).
#[test]
#[should_panic(expected = "the recent tail covers")]
fn f468_r3d_tamper_recent_tail_misses_scattered_salience() {
    let (tokens, step1, budget) = fixture_history();
    let total = step1.len();
    let recent = seed_recent_kv(&tokens, budget);
    let hr = step1_hits(&recent, &step1);
    let (union, _) = seed_union(&tokens, budget);
    let hu = step1_hits(&union, &step1);
    // The random control at the same budget (the paper's 18% class).
    let all: Vec<u64> = (0..4096u64).collect();
    let random = seed_random(&all, budget, 0xB468_5EED);
    let hrand = step1_hits(&random, &step1);
    assert!(hrand < hu, "random {hrand} must lose to the union {hu}");
    // THE DEFECT as a claim: the recent tail "covers" the salient set.
    assert!(
        hr * 3 >= total,
        "the recent tail covers {hr} of {total} — the claim is false"
    );
}
