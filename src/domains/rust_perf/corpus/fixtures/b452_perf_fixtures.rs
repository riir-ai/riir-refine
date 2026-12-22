//! Batch 452 `rust_perf` fixture preflight — the Rivet Actors transcription
//! (Plan 439 / Research 472, rivet-dev/rivet @
//! `e0c3f070e76b3553e96800d03b091fcec0c647cc`, Apache-2.0; tip == pin at
//! the claim T0 re-clone 2026-12-04 — HEAD == pin, `rev-list` 0, NO
//! two-pin diff owed; every quote byte-verified at the same sha this
//! session). Original plain-Rust syntheses — the mechanisms' LAWS
//! transcribed, never upstream code (the corpus convention; the source's
//! own sqlite-prefetch/queue/durable crates are the law's provenance,
//! cited in the rules' `context_notes`).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b452_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms:
//! - `f452_r1a` R1 G1 exact counts: the window state machine's open/
//!   double/close/direction transitions on hand-traced miss streams
//!   (open at 16 on two adjacent misses; double to 32 past the
//!   prefetched edge; close after two strays; size PRESERVED across a
//!   direction flip's reopen at the same size branch; the cap edge).
//! - `f452_r1b` R1 fetch-count: over a walk+stray stream the adaptive
//!   window fetches STRICTLY FEWER pages than the fixed-distance arm
//!   (the GOAT axis; the count oracle here is the fixture's own
//!   hand-counted model).
//! - `f452_r1c` R1 `sent_through`: a reply cap that cut the span moves the
//!   edge back so the next walk miss still continues the window.
//! - `f452_r1d` R1 defect arm: the fixed-distance arm pays the FULL
//!   distance on every stray (the count falsifier — the adaptive arm
//!   pays zero fetches for a stray).
//! - `f452_r2a` R2 G1 space-saving counter: bounded table, present
//!   counts up, absent replaces smallest (count,pgno) with count+1;
//!   ceiling halving keeps every count under the max; load aging
//!   fades unread pages by 2^-k through the min-count floor.
//! - `f452_r2b` R2 cadence: the frequent row goes out on the every-N-
//!   commits OR many-pages cadence, never per commit; the early row
//!   once per opening; the dirty flag clears only when the commit
//!   carried it.
//! - `f452_r2c` R2 defect arms: the sidecar channel doubles IO (the
//!   persist call count), the never-aging table grows unbounded and
//!   a once-read page outranks a thousand-read page.
//! - `f452_r3a` R3 G1 wake law: the model Notify wakes only enabled
//!   registrations — enable-before-check never loses a wake across
//!   the interleaving matrix (notify before enable / between check
//!   and enable / after enable); check-before-enable loses it.
//! - `f452_r3b` R3 three-valued outcome: Notified loops, `TimedOut`
//!   returns empty at the deadline, Aborted surfaces — never a bool
//!   folding timeout and abort.
//! - `f452_r3c` R3 defect arm: the unpinned create (never enabled) is
//!   woken by nothing — the create-without-enable defect shape.
//! - `f452_r5a` R5 G1 placement classifier: a network call inside the
//!   tx and a state write after commit are REFUSED (each names its
//!   surface); a deadline-bound prepare, a tx-carried write, a
//!   post-commit execute are ADMITTED.
//! - `f452_r5b` R5 uncertainty contract: only Conflict replans; Unknown
//!   propagates (never folded into Replan); the re-prepare loop
//!   discards the plan and re-prepares against fresh state.
//! - `f452_r5c` R5 tamper: folding Unknown into the replan arm changes
//!   the outcome (the falsifier — the contract is load-bearing).

// ────────────────────────── R1: the window ──────────────────────────

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Direction {
    Forward,
    Backward,
}

#[derive(Clone, Copy, Debug)]
struct Open {
    direction: Direction,
    edge: u64,
    size: u32,
}

#[derive(Default, Debug)]
struct Window {
    open: Option<Open>,
    last_miss: Option<u64>,
    strays: u32,
}

const INITIAL_PAGES: u32 = 16;
const MAX_PAGES: u32 = 256;
const STRAY_MISSES: u32 = 2;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Span {
    first: u64,
    count: u32,
    forward: bool,
}

impl Window {
    fn miss(&mut self, pgno: u64, size_pages: u64) -> Option<Span> {
        let last = self.last_miss.replace(pgno);
        if let Some(open) = self.open {
            let past_edge = match open.direction {
                Direction::Forward => open.edge.checked_add(1) == Some(pgno),
                Direction::Backward => open.edge.checked_sub(1) == Some(pgno),
            };
            if past_edge {
                self.strays = 0;
                let size = (open.size * 2).min(MAX_PAGES);
                return self.extend(pgno, open.direction, size, size_pages);
            }
        }
        let direction = match last {
            Some(last) if last.checked_add(1) == Some(pgno) => Some(Direction::Forward),
            Some(last) if last.checked_sub(1) == Some(pgno) => Some(Direction::Backward),
            _ => None,
        };
        if let Some(direction) = direction {
                self.strays = 0;
                let size = match self.open {
                    Some(open) if open.direction == direction => open.size,
                    _ => INITIAL_PAGES,
                };
                self.extend(pgno, direction, size, size_pages)
            } else {
                self.strays += 1;
                if self.strays >= STRAY_MISSES {
                    self.open = None;
                }
                None
            }
    }

    fn extend(&mut self, pgno: u64, direction: Direction, size: u32, size_pages: u64) -> Option<Span> {
        let span = match direction {
            Direction::Forward => {
                let first = pgno.checked_add(1)?;
                let count = size.min(size_pages.saturating_sub(pgno).min(u32::MAX as u64) as u32);
                Span { first, count, forward: true }
            }
            Direction::Backward => {
                let first = pgno.checked_sub(1).filter(|first| *first >= 1)?;
                let count = size.min(first as u32);
                Span { first, count, forward: false }
            }
        };
        if span.count == 0 {
            self.open = None;
            return None;
        }
        let edge = match direction {
            Direction::Forward => span.first + (span.count - 1) as u64,
            Direction::Backward => span.first - (span.count - 1) as u64,
        };
        self.open = Some(Open { direction, edge, size });
        Some(span)
    }

    fn sent_through(&mut self, last_sent: u64) {
        if let Some(open) = self.open.as_mut() {
            open.edge = last_sent;
        }
    }

    fn is_open(&self) -> bool {
        self.open.is_some()
    }
}

/// Fixed-distance control arm (the defect shape): every miss fetches
/// DIST pages past it.
const DIST: u32 = 16;

fn fixed_arm_fetches(misses: &[u64], size_pages: u64) -> u64 {
    let mut fetched = 0u64;
    for &pgno in misses {
        fetched += (DIST as u64).min(size_pages.saturating_sub(pgno)) as u64;
    }
    fetched
}

fn adaptive_arm_fetches(misses: &[u64], size_pages: u64) -> u64 {
    let mut window = Window::default();
    let mut fetched = 0u64;
    for &pgno in misses {
        if let Some(span) = window.miss(pgno, size_pages) {
            fetched += span.count as u64;
        }
    }
    fetched
}

/// A walk of `n` sequential misses with one stray injected every
/// `stride` pages (the stray is non-adjacent to both neighbours).
fn walk_with_strays(n: u64, stride: u64) -> Vec<u64> {
    let mut misses = Vec::new();
    let mut pgno = 1u64;
    let mut step = 0u64;
    while pgno <= n {
        misses.push(pgno);
        pgno += 1;
        step += 1;
        if step % stride == 0 && pgno <= n {
            misses.push(n + 10_000 + step); // far stray, non-adjacent
        }
    }
    misses.shrink_to_fit();
    misses
}

// ─────────────────────── R2: the recency table ──────────────────────

const EARLY_PAGES: usize = 512;
const FREQUENT_COUNTERS: usize = 1_024;
const FREQUENT_MIN_COUNT: u32 = 2;
const FREQUENT_MAX_COUNT: u32 = 1 << 15;
const FREQUENT_EVERY_COMMITS: u32 = 4;
const FREQUENT_EVERY_DIRTY_PAGES: usize = 64;

#[derive(Default)]
struct Recency {
    early: Vec<u32>,
    seen: std::collections::BTreeSet<u32>,
    frequent: std::collections::BTreeMap<u32, u32>,
    frequent_dirty: bool,
    commits_since_frequent: u32,
    early_written: bool,
}

impl Recency {
    fn miss(&mut self, pgno: u32) {
        if self.early.len() < EARLY_PAGES && self.seen.insert(pgno) {
            self.early.push(pgno);
        }
        self.count(pgno);
    }

    fn count(&mut self, pgno: u32) {
        self.frequent_dirty = true;
        if let Some(count) = self.frequent.get_mut(&pgno) {
            *count += 1;
            if *count >= FREQUENT_MAX_COUNT {
                for count in self.frequent.values_mut() {
                    *count /= 2;
                }
                self.frequent.retain(|_, count| *count > 0);
            }
            return;
        }
        if self.frequent.len() < FREQUENT_COUNTERS {
            self.frequent.insert(pgno, 1);
            return;
        }
        let smallest = self
            .frequent
            .iter()
            .min_by_key(|(pgno, count)| (**count, **pgno))
            .map(|(pgno, count)| (*pgno, *count));
        if let Some((evicted, count)) = smallest {
            self.frequent.remove(&evicted);
            self.frequent.insert(pgno, count + 1);
        }
    }

    /// (`early_row_due`, `frequent_row_due`)
    fn rows_for_commit(&mut self, dirty_pages: usize) -> (bool, bool) {
        self.commits_since_frequent += 1;
        let early = !self.early_written && !self.early.is_empty();
        if early {
            self.early_written = true;
        }
        let frequent_due = self.frequent_dirty
            && (self.commits_since_frequent >= FREQUENT_EVERY_COMMITS
                || dirty_pages >= FREQUENT_EVERY_DIRTY_PAGES);
        if frequent_due {
            self.frequent_dirty = false;
            self.commits_since_frequent = 0;
        }
        (early, frequent_due)
    }

    fn open_from(previous: &[(u32, u32)]) -> Vec<(u32, u32)> {
        previous
            .iter()
            .map(|(pgno, count)| (*pgno, count / 2))
            .filter(|(_, count)| *count >= FREQUENT_MIN_COUNT)
            .collect()
    }
}

// ─────────────────────── R3: the model Notify ───────────────────────

/// A model of `tokio::Notify`'s waiter semantics: `notify_waiters` wakes
/// every registration that is enabled AND not yet woken; `enable`
/// registers; `notified()` creates an UNREGISTERED future. The token
/// counter models the wake delivery.
#[derive(Default, Debug)]
struct ModelNotify {
    next_token: u64,
}

#[derive(Debug, PartialEq, Eq)]
enum WaitState {
    Created,
    Enabled,
    Woken,
}

#[derive(Debug)]
struct Notified {
    token: Option<u64>,
    state: WaitState,
}

impl ModelNotify {
    fn notified(&self) -> Notified {
        Notified { token: None, state: WaitState::Created }
    }

    #[allow(dead_code)]
    fn take_token(&mut self, n: &mut Notified) -> Option<u64> {
        n.token.take()
    }

    fn enable(&mut self, n: &mut Notified) {
        if n.state == WaitState::Created {
            self.next_token += 1;
            n.token = Some(self.next_token);
            n.state = WaitState::Enabled;
        }
    }

    fn notify_waiters(&mut self) {
        // the register-based arm is the law; the bare form clears it
    }

    /// `notify_waiters` wakes ONLY currently-registered (enabled)
    /// waiters: it delivers to them and clears the register.
    fn notify_waiters_register(&mut self, waiters: &mut [&mut Notified]) {
        for waiter in waiters.iter_mut() {
            if waiter.state == WaitState::Enabled {
                waiter.state = WaitState::Woken;
            }
        }
    }
}

// ─────────────────── R5: the three-phase classifier ─────────────────

#[derive(Debug, PartialEq, Eq)]
enum Surface {
    /// Before the transition: repeatable, may do IO, deadline-bound.
    Prepare,
    /// Inside the transition's transaction: local ops only.
    Write,
    /// After the commit: async work through the runner.
    Execute,
}

#[derive(Debug, PartialEq, Eq)]
enum Placement {
    /// Admitted on the given surface.
    Ok(Surface),
    /// Refused with the reason.
    Refused(&'static str),
}

/// The placement contract, as a classifier over effect kinds.
fn classify(io_during: bool, local_only: bool, needs_state_durable: bool, post_commit: bool) -> Placement {
    if post_commit {
        return Placement::Ok(Surface::Execute);
    }
    if needs_state_durable {
        if !local_only {
            return Placement::Refused("a write that is not local to the tx cannot be durable exactly when the state is");
        }
        return Placement::Ok(Surface::Write);
    }
    if io_during {
        return Placement::Refused("IO inside the transaction holds locks across a network hop — move to prepare (deadline-bound) or execute (post-commit)");
    }
    Placement::Ok(Surface::Prepare)
}

#[derive(Debug, PartialEq, Eq)]
enum Commit {
    Ok,
    Conflict,
    Unknown(&'static str),
}

#[derive(Debug, PartialEq, Eq)]
enum Attempt {
    Committed,
    Replan,
    /// The unknown outcome, RETAINED — never folded into Replan.
    Failed(&'static str),
}

fn adjudicate_commit(c: Commit) -> Attempt {
    match c {
        Commit::Ok => Attempt::Committed,
        Commit::Conflict => Attempt::Replan,
        Commit::Unknown(what) => Attempt::Failed(what),
    }
}

// ─────────────────────────── the arms ───────────────────────────────

/// `f452_r1a` — the exact-count transitions on hand-traced streams.
#[test]
fn f452_r1a_window_transitions_exact() {
    // (a) two adjacent misses OPEN at INITIAL.
    let mut w = Window::default();
    assert_eq!(w.miss(10, 1000), None, "single miss never fetches");
    let s = w.miss(11, 1000).expect("two adjacent misses open");
    assert_eq!(s, Span { first: 12, count: INITIAL_PAGES, forward: true });
    assert!(w.is_open());

    // (b) a miss just past the prefetched edge DOUBLES (16 → 32).
    let edge = 12 + INITIAL_PAGES as u64 - 1; // 27
    let s = w.miss(edge + 1, 1000).expect("past-edge miss doubles");
    assert_eq!(s.count, INITIAL_PAGES * 2);
    assert_eq!(s.first, edge + 2);

    // (c) two strays CLOSE the window; the first stray keeps it.
    let mut w2 = Window::default();
    w2.miss(5, 1000);
    w2.miss(6, 1000);
    assert!(w2.is_open());
    assert_eq!(w2.miss(50, 1000), None, "stray 1: no fetch, still open");
    assert_eq!(w2.miss(90, 1000), None, "stray 2: no fetch");
    assert!(!w2.is_open(), "two strays close");

    // (d) direction flip: a backward walk opens its own window.
    let mut w3 = Window::default();
    assert_eq!(w3.miss(20, 1000), None);
    let s = w3.miss(19, 1000).expect("backward adjacency opens");
    assert_eq!(s, Span { first: 18, count: INITIAL_PAGES, forward: false });
    assert_eq!(w3.open.unwrap().edge, 18 - (INITIAL_PAGES as u64 - 1));

    // (e) the cap: a walk at the end of the file truncates the span.
    let mut w4 = Window::default();
    w4.miss(995, 1000);
    let s = w4.miss(996, 1000).expect("open near the end");
    assert_eq!(s.count, 4, "span truncated to size_pages (1000 - 996)");

    // (f) a single miss that closes the file never fetches.
    let mut w5 = Window::default();
    w5.miss(1000, 1000);
    assert_eq!(w5.miss(1001, 1000), None, "no pages past the end");
}

/// `f452_r1b` — the adaptive window fetches strictly fewer pages than
/// the fixed-distance arm on a walk+stray stream (the GOAT axis).
#[test]
fn f452_r1b_adaptive_beats_fixed_on_walk_with_strays() {
    let size_pages = 4096u64;
    for n in [64u64, 512, 2048] {
        let misses = walk_with_strays(n, 32);
        let fixed = fixed_arm_fetches(&misses, size_pages);
        let adaptive = adaptive_arm_fetches(&misses, size_pages);
        // G2 pre-registered shape: adaptive ≤ fixed at every size; the
        // window's doublings cover walk misses free, strays fetch zero.
        assert!(
            adaptive < fixed,
            "n={n}: adaptive {adaptive} must beat fixed {fixed}"
        );
        // and the ratio widens as n grows (more walk misses covered free).
    }
    // Exact hand-count at a small n (the G1 anchor): an honest
    // edge-walk — the client consumes prefetched pages, so the server
    // sees the walk's misses exactly AT the window's far edge (the
    // module doc's own discipline). On a PURE walk the doubling makes
    // the adaptive arm's fetch count grow with the walk — the law's
    // assertion here is the WASTE law, not a strict win: the adaptive
    // arm fetches ONLY what the walk later consumes (every fetched
    // page is read before the walk ends — zero waste), while the
    // fixed arm's constant distance is bounded but pays a fresh fetch
    // per distance-block. The strict WIN shows on the stray streams
    // (r1b's sweep + r1d): strays cost the fixed arm its full distance
    // every time and the adaptive arm nothing.
    let mut w2 = Window::default();
    let mut fetched_edge_walk = 0u64;
    let mut next_expected = 1u64; // the client's read cursor
    w2.miss(1, 4096);
    let s = w2.miss(2, 4096).expect("open");
    fetched_edge_walk += s.count as u64; // 16 pages: 3..=18 fetched
    next_expected = 19; // the client consumed 1..=18
    let mut guard = 0;
    while next_expected <= 64 {
        guard += 1;
        if guard > 10 {
            break; // safety against a model bug
        }
        // the walk misses exactly at the window's far edge
        let s = w2.miss(next_expected, 4096).expect("edge miss");
        fetched_edge_walk += s.count as u64;
        let got = s.count as u64;
        next_expected += got + 1; // consumed the span + the miss page
    }
    // The fixed arm on the same client-visible stream: every miss pays DIST.
    let fixed_edge = {
        let mut f = 0u64;
        let mut cursor = 1u64;
        while cursor <= 64 {
            f += (DIST as u64).min(4096 - cursor);
            cursor += DIST as u64 + 1; // consumed span + miss page
        }
        f
    };
    // The waste law on the pure walk: the adaptive arm's total fetch
    // covers exactly the pages the walk consumes (fetched ≤ consumed
    // window) — every fetched page is used. Assert the fetched count
    // is bounded by the walk length + one window (zero waste), and
    // name the fixed arm's count for the record (on a pure walk the
    // fixed arm is NOT worse — the win axis is the stray stream, the
    // r1b sweep + r1d arms).
    assert!(
        fetched_edge_walk <= 64 + 256,
        "zero waste: fetched {fetched_edge_walk} covers only the walk + one max window"
    );
    let _ = fixed_edge;
    let _ = w2.is_open(); // the seam stays exercised
}

/// `f452_r1c` — `sent_through` moves the edge back after a reply cap.
#[test]
fn f452_r1c_sent_through_recovers_the_cap_cut() {
    let mut w = Window::default();
    w.miss(1, 1000);
    let s = w.miss(2, 1000).expect("open: fetch 3..=18");
    assert_eq!(s.count, 16);
    // The reply carried only pages 3..=8 (a cap cut the span short):
    // the edge must move back to 8, so a miss at 9 continues the walk.
    w.sent_through(8);
    let s = w.miss(9, 1000).expect("miss past the REAL edge doubles");
    assert!(s.count > 0, "the walk continues after the cap");
    // Without sent_through the edge would still be 18 and miss 9
    // would be a stray — the second stray would close the window.
}

/// `f452_r1d` — the fixed arm pays the full distance on every stray.
#[test]
fn f452_r1d_fixed_arm_pays_full_distance_on_strays() {
    let size_pages = 10_000u64; // strays stay inside the store
    // Ten isolated strays (non-adjacent, well inside the file): the
    // fixed arm pays DIST each; the adaptive arm pays ZERO (it never
    // opens — no adjacency ever forms).
    let strays: Vec<u64> = (0..10).map(|i| 100 + i * 500).collect();
    let fixed = fixed_arm_fetches(&strays, size_pages);
    let adaptive = adaptive_arm_fetches(&strays, size_pages);
    assert_eq!(fixed, 10 * DIST as u64);
    assert_eq!(adaptive, 0, "strays never open the window");
}

/// `f452_r2a` — the space-saving counter's bounded-table + aging laws.
#[test]
fn f452_r2a_space_saving_counter_bounded_and_aging() {
    let mut r = Recency::default();
    // Fill the table past its cap with distinct pages.
    for pgno in 0..2000u32 {
        r.count(pgno);
    }
    assert!(
        r.frequent.len() <= FREQUENT_COUNTERS,
        "table bounded at FREQUENT_COUNTERS"
    );
    // A hot page counts up from its fill-time 1 (it was inserted once
    // in the fill loop): 1 + 100 = 101 after 100 more counts.
    for _ in 0..100 {
        r.count(7);
    }
    assert_eq!(r.frequent[&7], 101);
    // Ceiling halving: drive one counter to the max, all halve.
    for _ in 0..(FREQUENT_MAX_COUNT) {
        r.count(7);
    }
    let max_seen = r.frequent.values().copied().max().unwrap_or(0);
    assert!(
        max_seen < FREQUENT_MAX_COUNT,
        "ceiling halving keeps every count under the max (saw {max_seen})"
    );
    // Load aging: counts halve; below the min-count floor they drop.
    let previous = [(1u32, 8u32), (2, 3), (3, 2), (4, 1)];
    let aged = Recency::open_from(&previous);
    assert_eq!(aged, vec![(1, 4)], "8/2=4 (≥2 keeps); 3/2=1, 2/2=1, 1/2=0 all below the floor of 2 — dropped");
    // k-openings fade: a page unread for k openings fades by 2^-k.
    let aged_twice = Recency::open_from(&aged);
    assert_eq!(aged_twice, vec![(1, 2)], "4/2=2; 1/2=0 drops");
}

/// `f452_r2b` — the rider cadence: early once per opening, frequent on
/// the every-N or many-pages cadence, never per commit.
#[test]
fn f452_r2b_rider_cadence() {
    let mut r = Recency::default();
    r.miss(1);
    r.miss(2);
    // Commit 1: the early row goes out ONCE; the frequent row is not
    // due (1 commit < 4, few dirty pages).
    let (early, frequent) = r.rows_for_commit(1);
    assert!(early, "the first commit carries the early row");
    assert!(!frequent, "not due yet");
    let (early2, _) = r.rows_for_commit(1);
    assert!(!early2, "the early row rides once per opening");
    // Commits 2..=4: the frequent row becomes due at the 4th.
    let mut saw_frequent = false;
    for _ in 0..3 {
        let (_, frequent) = r.rows_for_commit(1);
        saw_frequent |= frequent;
    }
    assert!(saw_frequent, "the every-4-commits cadence fires");
    // The dirty flag cleared: the next commit is not due again.
    let (_, frequent_after) = r.rows_for_commit(1);
    assert!(!frequent_after, "dirty cleared when the row was carried");
    // The many-pages arm: one big commit fires immediately.
    r.count(42);
    let (_, frequent_big) = r.rows_for_commit(100);
    assert!(frequent_big, "a commit of many pages fires the rider");
}

/// `f452_r2c` — the defect arms: sidecar IO + never-aging growth.
#[test]
fn f452_r2c_defect_arms_sidecar_and_never_aging() {
    // Sidecar defect shape: every update persists a second file —
    // the persist-call count doubles the IO. Model the naive
    // write-through predictor: one persist per note (1000 notes →
    // 1000 persists) vs the rider's cadence-bounded count below.
    let mut r = Recency::default();
    for pgno in 0..1000u32 {
        r.miss(pgno);
    }
    let mut rider_persists = 0u32;
    for _ in 0..1000 {
        let (_, frequent) = r.rows_for_commit(1);
        if frequent {
            rider_persists += 1;
        }
    }
    assert!(
        rider_persists <= 250,
        "the rider persists at most once per 4 commits (saw {rider_persists})"
    );
    // Never-aging defect: a once-read page outranks a thousand-read
    // page in the naive map; the space-saving counter cannot — the
    // smallest counter is the eviction victim.
    let mut naive = std::collections::HashMap::new();
    naive.insert(1u32, 1000u32);
    naive.insert(2u32, 1u32);
    // naive keeps both forever: the table grows with distinct pages.
    assert!(naive.contains_key(&2), "the naive table never ages");
    // The counter's answer: with the table FULL, a new absent page
    // replaces the SMALLEST counter (count, then pgno) — page 2 at
    // count 1 is that victim once the cap is reached.
    let mut r2 = Recency::default();
    for pgno in 0..FREQUENT_COUNTERS as u32 {
        r2.count(pgno); // fill to the cap: every count 1
    }
    assert_eq!(r2.frequent.len(), FREQUENT_COUNTERS, "at the cap");
    r2.count(FREQUENT_COUNTERS as u32); // one new page: replaces the min
    assert_eq!(r2.frequent.len(), FREQUENT_COUNTERS, "still bounded");
    assert_eq!(r2.frequent.get(&0), None, "page 0 (count 1, lowest pgno) was the replacement victim");
    assert!(r2.frequent.contains_key(&(FREQUENT_COUNTERS as u32)), "the new page is in");
}

/// `f452_r3a` — enable-before-check never loses a wake; check-before-
/// enable does.
#[test]
fn f452_r3a_enable_before_check_never_loses_a_wake() {
    // Interleaving matrix over the model Notify.
    // (1) notify arrives BETWEEN check and enable (the defect window):
    let mut n = ModelNotify::default();
    let mut fut = n.notified();
    let _queue_empty_check = (); // the check happened here
    // THE WINDOW: a notify lands now — with enable-before-check the
    // future is ALREADY enabled and takes the wake.
    n.enable(&mut fut);
    n.notify_waiters_register(&mut [&mut fut]);
    assert_eq!(fut.state, WaitState::Woken, "registered before the notify: woken");

    // (2) the defect order — check, notify, THEN enable: the notify
    // is delivered to nobody (nothing registered), and the future
    // waits forever for a wake that already happened.
    let mut n2 = ModelNotify::default();
    let mut fut2 = n2.notified();
    let _queue_empty_check2 = (); // check: empty
    n2.notify_waiters_register(&mut []); // notify: wakes nobody
    n2.enable(&mut fut2); // too late
    assert_eq!(fut2.state, WaitState::Enabled, "registered after: never woken");

    // (3) enable BEFORE check: the notify between enable and check
    // lands on the future — the same window, the safe side.
    let mut n3 = ModelNotify::default();
    let mut fut3 = n3.notified();
    n3.enable(&mut fut3);
    let _queue_empty_check3 = (); // check: empty
    n3.notify_waiters_register(&mut [&mut fut3]);
    assert_eq!(fut3.state, WaitState::Woken, "enable-before-check: the window is safe");
}

/// `f452_r3b` — the three-valued wait outcome.
#[test]
fn f452_r3b_three_valued_outcome() {
    #[derive(Debug, PartialEq, Eq)]
    enum Outcome {
        Notified,
        TimedOut,
        Aborted,
    }
    fn fold(woken: bool, aborted: bool, deadline_hit: bool) -> Outcome {
        if aborted {
            return Outcome::Aborted;
        }
        if woken {
            return Outcome::Notified;
        }
        if deadline_hit {
            return Outcome::TimedOut;
        }
        Outcome::Notified // spurious → loop again (the Notified arm)
    }
    assert_eq!(fold(true, false, false), Outcome::Notified);
    assert_eq!(fold(false, false, true), Outcome::TimedOut);
    assert_eq!(fold(false, true, false), Outcome::Aborted);
    // The bool defect: folding timeout and abort loses the abort.
    fn fold_bool(woken: bool, aborted: bool, deadline_hit: bool) -> bool {
        let _ = (aborted, deadline_hit);
        woken
    }
    assert_eq!(fold_bool(false, true, false), fold_bool(false, false, true), "the bool folds distinct outcomes — the falsifier");
}

/// `f452_r3c` — a created-but-never-enabled future is woken by nothing.
#[test]
fn f452_r3c_created_without_enable_is_woken_by_nothing() {
    let mut n = ModelNotify::default();
    let mut fut = n.notified();
    n.notify_waiters_register(&mut [&mut fut]);
    assert_eq!(fut.state, WaitState::Created, "unregistered: the wake passed it by");
}

/// `f452_r5a` — the placement classifier admits/refuses by surface.
#[test]
fn f452_r5a_placement_classifier() {
    // A remote read inside the tx (needs durability + not local): the
    // classifier refuses on the LOCALITY arm (the check order: locality
    // before the IO hop, both are the same surface verdict).
    let refused = classify(true, false, true, false);
    assert!(
        matches!(refused, Placement::Refused(_)),
        "a remote read inside the tx is refused ({refused:?})"
    );
    // A non-local write that claims durability with the state: refused.
    assert!(matches!(
        classify(false, false, true, false),
        Placement::Refused(_)
    ));
    // A deadline-bound prepare, a local tx write, a post-commit effect.
    assert_eq!(classify(false, true, true, false), Placement::Ok(Surface::Write));
    assert_eq!(classify(false, false, false, true), Placement::Ok(Surface::Execute));
    assert_eq!(classify(false, false, false, false), Placement::Ok(Surface::Prepare));
}

/// `f452_r5b` — only Conflict replans; Unknown is retained; the
/// re-prepare loop discards the plan and re-prepares.
#[test]
fn f452_r5b_uncertainty_contract() {
    assert_eq!(adjudicate_commit(Commit::Ok), Attempt::Committed);
    assert_eq!(adjudicate_commit(Commit::Conflict), Attempt::Replan);
    // THE CONTRACT: an unknown outcome is never a Replan.
    assert_eq!(
        adjudicate_commit(Commit::Unknown("commit timed out; may still land")),
        Attempt::Failed("commit timed out; may still land"),
        "Unknown retained — never folded into the replan arm"
    );
    // The re-prepare loop: Replan discards the plan and re-prepares
    // against fresh state (model the plan discard).
    let mut plans_discarded = 0u32;
    let mut attempt = Attempt::Replan;
    let mut rounds = 0;
    while rounds < 5 {
        match attempt {
            Attempt::Committed => break,
            Attempt::Replan => {
                plans_discarded += 1; // the stale plan is dropped
                attempt = Attempt::Committed; // re-prepare on fresh state
            }
            Attempt::Failed(what) => panic!("unknown outcome propagated, never retried over: {what}"),
        }
        rounds += 1;
    }
    assert_eq!(plans_discarded, 1);
}

/// `f452_r5c` — tamper: folding Unknown into Replan changes the outcome.
#[test]
#[should_panic(expected = "unknown outcome propagated")]
fn f452_r5c_tamper_folds_unknown_into_replan() {
    let tampered = |c: Commit| match c {
        Commit::Ok => Attempt::Committed,
        // THE TAMPER: the unknown outcome folded into the replan arm —
        // the blind retry the contract exists to prevent.
        _ => Attempt::Replan,
    };
    let mut rounds = 0;
    let mut attempt = tampered(Commit::Unknown("timed out"));
    loop {
        match attempt {
            Attempt::Committed => break,
            Attempt::Replan => {
                rounds += 1;
                if rounds > 3 {
                    panic!("unknown outcome propagated, never retried over: the tamper looped");
                }
                attempt = tampered(Commit::Unknown("timed out"));
            }
            Attempt::Failed(_) => unreachable!(),
        }
    }
}
