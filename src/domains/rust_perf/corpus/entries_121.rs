//! Batch 452 — the Rivet Actors transcription (Plan 439 / Research 472,
//! rivet-dev/rivet @ `e0c3f070e76b3553e96800d03b091fcec0c647cc`, Apache-2.0;
//! tip == pin at the claim T0 re-clone 2026-12-04 — HEAD == pin,
//! `rev-list` 0, NO two-pin diff owed; every quote byte-verified at the
//! same sha this session). The source: the Rivet game server platform —
//! virtual actors, an embedded-SQLite prefetch plane (a Linux-kernel
//! read-ahead port), durable state machines over foundationdb-style KV,
//! and an outbound trust boundary.
//!
//! This slice lands the verdict's five staged survivors (R5's
//! face-or-rule decided RULE at authoring — the three-phase durability
//! placement is a distinct law from B427's prepare/commit split, the
//! adjudication in-rule) + the F3 faces count-neutral on their owners;
//! F1/F2 are sec-side faces riding the same batch's sec slice:
//!
//! - R1 `adaptive-read-ahead-window-miss-driven-grow-shrink`
//!   (io, B+ BENCHABLE — the batch's GOAT LEAD: the model-FS
//!   page-fetch-count axis, the B440 precedent; pre-registered bars at
//!   the rule, the GOAT cell on a quiet rig with PROVENANCE)
//! - R2 `prefetch-metadata-persisted-inside-own-commits` (io,
//!   decision-content, NotBenchable-by-domain — the win is IO avoidance
//!   in a real commit stream)
//! - R3 `notify-enable-before-poll-race` (concurrency, content,
//!   NotBenchable-by-domain — race semantics, the B136 annotation class)
//! - R5 `durable-effect-three-phase-prepare-write-execute` (io,
//!   B−→B content, NotBenchable-by-domain — durability placement; the
//!   uncertain-commit retention arm is the decision content)
//!
//! Faces (count-neutral, landed IN THE NOTES of their owners in the same
//! commit, never as new `rule_ids`): F3a cross-volume cut coalescing →
//! `checkpoint-coalesce-rewrite-units-anti-oscillation-manifest-bound`
//! (`entries_101`) · F3b batched shard-event reply →
//! `group-flush-barrier-latch-skip-synced-segment-barrier`
//! (`entries_101`) · F3c range-whiteout coalesce second instance → the
//! same owner. F1 (`constant-time-secret-compare` digest-compare
//! positive instance) and F2 (the typed `AddressClass` table) ride the
//! sec slice's notes (`b452_sec_fixtures.rs` header + the owners' notes).
//!
//! Fixtures: `fixtures/b452_perf_fixtures.rs` (compiled AND executed at
//! debug AND -O before entry).

use crate::domains::rust_perf::PerfRule;
#[cfg(feature = "rust_perf_bench")]
use crate::domains::rust_perf::bench::BenchSpec;

/// R1's GOAT harness — the model-FS page-fetch-count axis (the B440
/// precedent: a deterministic op count as the deciding read; counts are
/// load-invariant by construction). Buggy arm: a FIXED-DISTANCE prefetch
/// fetches `N` pages past every miss's page — one stray miss pays the
/// whole distance; the adaptive arm fetches only what the miss PATTERN
/// asks for (window opens on two adjacent misses, doubles past the
/// prefetched edge, closes after two strays — the Rivet window laws,
/// ORIGINAL machinery here, the law cited to Rivet in the rule's notes).
#[cfg(feature = "rust_perf_bench")]
fn readahead_window_fetch_count_bench_spec() -> BenchSpec {
    BenchSpec {
        sizes: vec![64, 512, 4_096],
        harness: r#"
// The model counts PAGES FETCHED, not wall time — the win IS the
// count law. Stream: a sequential walk of `n` pages with `stray`
// non-adjacent misses injected every 32 pages (the pattern the
// kernel port exists for: a walk keeps missing at the prefetched
// edge, a stray continues no walk).
//
// Buggy arm: FIXED-DISTANCE prefetch — every miss (walk or stray)
// fetches `DIST` pages past its page. One stray costs DIST fetches
// of which at most one is ever used.
//
// Fixed arm: the adaptive window — opens on two adjacent misses
// (fetch WINDOW), doubles when the next miss lands just past the
// prefetched edge (fetch the doubled window), closes after two
// strays; a prefetch made for a walk covers the next walk miss
// FREE (the miss lands inside what was already fetched), so walk
// misses pay at most the first open and each doubling.
const DIST: usize = 16;
const WINDOW_INIT: usize = 16;
const WINDOW_MAX: usize = 256;
const STRAY_LIMIT: usize = 2;

pub fn make_input(n: usize) -> usize {
    n
}

pub fn run_buggy(input: &usize) {
    // fixed-distance: every miss fetches DIST pages
    let n = *input;
    let mut fetched = 0usize;
    let mut page = 1usize;
    let mut step = 0usize;
    while page <= n {
        // every page of the walk misses (nothing is prefetched ahead
        // with credit — the fixed arm re-fetches at every miss)
        fetched += DIST.min(n + 1 - page);
        page += 1;
        step += 1;
        if step % 32 == 0 {
            // one stray miss: pays the full distance again
            fetched += DIST;
        }
    }
    std::hint::black_box(fetched);
}

pub fn run_fixed(input: &usize) {
    // adaptive window over the same stream
    let n = *input;
    let mut fetched = 0usize;
    let mut window: Option<(usize, usize, usize)> = None; // (edge, size, dir)
    let mut last_miss: Option<usize> = None;
    let mut strays = 0usize;
    let mut page = 1usize;
    let mut step = 0usize;
    while page <= n {
        let pgno = page;
        let mut credit = 0usize; // pages this miss gets WITHOUT fetching
        if let Some((edge, _size, _dir)) = window {
            // a walk miss at/below the prefetched edge is covered free
            if pgno <= edge {
                credit = 1;
            }
        }
        if credit == 0 {
            let direction_continue = matches!(
                (last_miss, window),
                (Some(last), Some((edge, _s, 1))) if last + 1 == pgno && edge + 1 == pgno
            );
            let open_adjacent =
                matches!(last_miss, Some(last) if last + 1 == pgno);
            if direction_continue || (open_adjacent && window.is_some()) {
                // past the edge: double
                let (_edge, size, _) = window.expect("open");
                let new_size = (size * 2).min(WINDOW_MAX);
                fetched += new_size.min(n + 1 - pgno);
                window = Some((pgno + new_size, new_size, 1));
                strays = 0;
            } else if open_adjacent {
                // open the window
                fetched += WINDOW_INIT.min(n + 1 - pgno);
                window = Some((pgno + WINDOW_INIT, WINDOW_INIT, 1));
                strays = 0;
            } else {
                // stray: no fetch; the window closes after two
                strays += 1;
                if strays >= STRAY_LIMIT {
                    window = None;
                }
            }
        }
        last_miss = Some(pgno);
        page += 1;
        step += 1;
        if step % 32 == 0 {
            // stray (out of walk, counted the same law: no adjacency)
            strays += 1;
            if strays >= STRAY_LIMIT {
                window = None;
            }
            last_miss = Some(n + 1_000); // non-adjacent by construction
        }
    }
    std::hint::black_box(fetched);
}
"#
        .to_string(),
    }
}

#[allow(clippy::too_many_lines)]
pub(super) fn b452_rules() -> Vec<PerfRule> {
    vec![
        // ── R1: adaptive-read-ahead-window-miss-driven-grow-shrink ──────
        PerfRule {
            rule_id: "adaptive-read-ahead-window-miss-driven-grow-shrink".to_string(),
            name: "a prefetcher serving a consumer it cannot see (a server prefetching pages for a client's SQLite, a daemon warming pages for a reader whose buffer it never observes) sizes its read-ahead window from the MISS PATTERN, never a fixed distance: the window OPENS on two adjacent misses, DOUBLES each time the next miss lands just past what it prefetched (a walk keeps missing at the far edge — the kernel's async read-ahead marker), CLOSES after two misses that continue no walk, tracks direction (forward/backward) so a walk in either direction keeps its credit, and moves its edge back to the last page the reply actually carried when a cap cut it short — a fixed distance pays its whole span for every stray miss; the adaptive law bounds waste at the stray-detection latency".to_string(),
            category: "io".to_string(),
            buggy_code: r"// NAIVE: a fixed-distance prefetcher — every miss (walk or stray)
// fetches the same DIST pages past it. A server prefetching pages
// for a client it cannot see pays the whole distance for every
// stray miss (one page of DIST is used; DIST-1 are waste), and a
// growing walk never gets a bigger window, so long walks pay a
// fetch round-trip per DIST pages they could have covered free.
const DIST: u32 = 16;

#[derive(Default)]
struct FixedPrefetcher {
    last_miss: Option<u32>,
}

impl FixedPrefetcher {
    /// THE DEFECT: the fetch plan is a function of ONE miss, never
    /// of the pattern — a stray (a random read) costs the full
    /// distance, a sustained walk never earns a wider window, and
    /// nothing distinguishes the two futures.
    fn miss(&mut self, pgno: u32, size_pages: u32) -> Option<(u32, u32)> {
        let _ = self.last_miss.replace(pgno);
        let count = DIST.min(size_pages.saturating_sub(pgno));
        (count > 0).then(|| (pgno + 1, count))
    }
}
".to_string(),
            fixed_code: r"// OPT: the kernel read-ahead state machine, ported to a misses-only
// view (original machinery; the LAW cited to Rivet's window.rs —
// their own comment names the kernel async read-ahead marker):
// OPEN on two adjacent misses; DOUBLE when the next miss lands just
// past the prefetched edge; CLOSE after two strays; track
// direction; move the edge back to the last page actually sent
// when a reply cap cut the span short. A walk's later misses are
// FREE (they land inside what was prefetched); a stray costs one
// counter bump, never a fetch.
const INITIAL_PAGES: u32 = 16;
const MAX_PAGES: u32 = 256;
const STRAY_MISSES: u32 = 2;

#[derive(Clone, Copy, PartialEq)]
enum Direction { Forward, Backward }

#[derive(Clone, Copy)]
struct Open { direction: Direction, edge: u32, size: u32 }

#[derive(Default)]
struct Window {
    open: Option<Open>,
    last_miss: Option<u32>,
    strays: u32,
}

impl Window {
    /// Feeds a miss; returns the span to prefetch past it, if any.
    fn miss(&mut self, pgno: u32, size_pages: u32) -> Option<(u32, u32, bool)> {
        let last = self.last_miss.replace(pgno);
        if let Some(open) = self.open {
            let past_edge = match open.direction {
                Direction::Forward => open.edge.checked_add(1) == Some(pgno),
                Direction::Backward => open.edge.checked_sub(1) == Some(pgno),
            };
            if past_edge {
                // the walk continued through what we prefetched —
                // double the window and extend past the new miss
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
        match direction {
            Some(direction) => {
                self.strays = 0;
                let size = match self.open {
                    Some(open) if open.direction == direction => open.size,
                    _ => INITIAL_PAGES,
                };
                self.extend(pgno, direction, size, size_pages)
            }
            None => {
                self.strays += 1;
                if self.strays >= STRAY_MISSES {
                    self.open = None;
                }
                None
            }
        }
    }

    fn extend(&mut self, pgno: u32, direction: Direction, size: u32, size_pages: u32)
        -> Option<(u32, u32, bool)>
    {
        let (first, count, forward) = match direction {
            Direction::Forward => {
                let first = pgno.checked_add(1)?;
                (first, size.min(size_pages.saturating_sub(pgno)), true)
            }
            Direction::Backward => {
                let first = pgno.checked_sub(1).filter(|first| *first >= 1)?;
                (first, size.min(first), false)
            }
        };
        if count == 0 {
            self.open = None;
            return None;
        }
        let edge = match direction {
            Direction::Forward => first + count - 1,
            Direction::Backward => first - (count - 1),
        };
        self.open = Some(Open { direction, edge, size });
        Some((first, count, forward))
    }

    /// A reply cap cut the span short — move the edge back so the
    /// next miss past what was SENT continues the walk (never
    /// stranded outside a window that thinks it is ahead).
    fn sent_through(&mut self, last_sent: u32) {
        if let Some(open) = self.open.as_mut() {
            open.edge = last_sent;
        }
    }
}
".to_string(),
            context_notes: Some(
                "THE LAW, verbatim at the pin (rivet-dev/rivet @ e0c3f070e76b3553e96800d03b091fcec0c647cc, Apache-2.0, tip == pin at the claim T0 2026-12-04, rev-list 0, every quote byte-verified): engine/packages/sqlite-prefetch/src/window.rs:1-7 the module doc: 'The contiguous read-ahead window, as a kernel's: it opens on two adjacent misses, doubles each time the next miss lands just past what it prefetched, and closes after two misses that continue no walk. It follows walks in either direction.' + ':5-7 the kernel marker: \"The server sees misses only, so the window cannot see SQLite consume it. It does not need to: a walk that keeps going misses exactly at the window's far edge, as the kernel's async read-ahead marker does.\"'; the constants :10-14 INITIAL_PAGES 16 / MAX_PAGES 256 ('1 MiB of 4 KiB pages') / STRAY_MISSES 2; :57-92 miss() — past_edge (open.edge ± 1 == pgno) doubles ((open.size * 2).min(MAX_PAGES)), two adjacent misses open at the SAME size if the direction is unchanged (open.size preserved across a stray pair) else INITIAL_PAGES, two strays close (self.open = None); :136-140 sent_through 'Moves the window's edge back to the last page the reply actually carried, when the reply cap cut the window short, so the next miss past what was sent continues the walk.' — the cap-aware edge (a span the reply could not carry must not leave the window THINKING it is ahead of the walk). UPSTREAM lineage (their own naming): a Linux-kernel read-ahead port — the kernel design (ra_start/ra_size, the page_cache_readahead state machine: start on two misses, size-doubling on sequential hits at the async marker, thrash/stray shutdown) is R1's upstream cite if the batch needs the deeper variant set; the DIFFERENTIATOR their port proves: the state machine is sound on a MISSES-ONLY view — the consumer's hits are unobservable and the laws do not need them. GRADE: B+ BENCHABLE — the model-FS page-fetch-count axis, the B440 clone-directory-whole-when-every-entry-qualifies precedent (a deterministic op count as the deciding read; counts are load-invariant by construction): replay synthetic miss streams (pure sequential / sequential + strays / random) through fixed-distance vs the adaptive window, count pages fetched; G1 exact-count fixture-pinned; magnitude real (fixed-N wastes O(N) fetches per stray: one stray costs the full DIST every time, the adaptive law costs one counter bump and closes after two). PRE-REGISTERED BARS (before the cell): G2 pass = the adaptive arm's fetch count ≤ the fixed arm's at EVERY swept size on the walk+stray stream, with the ratio widening as n grows (fixed pays DIST per stray × n/32 strays + DIST per walk page; adaptive pays ≤ WINDOW_INIT per walk opening + doublings capped by the walk length — at n ≥ 512 the adaptive count is ≤ 1/4 of fixed); a G2 cell where the fixed arm ties or beats the adaptive on the STRAY-DOMINATED control stream is the honest Mixed (disclosed, never hidden) — the law's regime IS walk-dominated streams. DECISION CONTENT: their landed implementation, never a PR lead (outbound-PR empty by construction). DEDUP (re-run at landing HEAD, vocabularies read.ahead|readahead / miss.pattern|window.sizing / prefetch|span): kernel_opt B123 batch-pool-read-makes-serial-readahead-redundant owns the POOL-DELETES-A-READAHEAD-HINT axis (a batching read pool makes the hint redundant — a deletion law, not a sizing law), compose not merge; entries_15 madv-random-gathering-readers owns the MAPPING-POLICY axis (kernel read-ahead EVICTS useful pages under MADV_RANDOM — a policy law about the kernel's own window, never about building one), compose; entries_54's read-ahead mention is state cleanup on eviction (the refusal-quarantines family) — not a sizing owner. Zero owner of the miss-pattern-driven window-sizing law. REGIME: any prefetcher whose consumer is unobservable (a server preloading pages for a client's embedded DB, a daemon warming a cache for readers whose buffer it never sees, a storage node prefetching for a walk-shaped access trace); the two-stray close + the doubling cap are the tuning surface (their constants are disclosed, never a bar). ANTI-REGIMES: consumers whose access pattern IS observable (predict from the query, not the misses); single-shot random reads (no walk to track — the window never opens, the state machine is dead weight); workloads where the prefetch round-trip is free (fetch cost ~0 — sizing buys nothing). Fixture: fixtures/b452_perf_fixtures.rs F-R1 (the exact-count window state machine — open/double/close/direction/cap-edge arms + the stray-pays-full-distance defect arm + the fixed-size-after-stray-pair credit arm + the tamper; standalone debug AND -O). Batch 452 / Plan 439 / Research 472. FACE (Batch 598, Plan 592 / Research 598, count-neutral — the EMA PAUSE/ENGAGE LADDER instance, Anemll/anemll-forge @ `3a819580db328afd434e47f4c13a9ceea9d0c07e` MIT, branch `qwen4-35B`, quotes byte-verified at the pin THIS batch): the same prefetcher family's other axis — whether the window state machine should run AT ALL — is a miss-rate EMA gate with hysteresis + cold-init: research/qwen4/expert_prefetch/README.md:363 verbatim — 'Adaptive miss-rate gate (`Q4H_NEXT_ADAPTIVE=1` default in chat): tracks rolling per-layer `n_misses` EMA (initialized to `4.0` so cold turns engage immediately); pauses `m4_encode_next_route` + planning when `ema < 1.75` (`SLRU >= 92%`), and re-engages immediately when `ema > 2.15` or `n_misses >= 4`.' — pause below 1.75, re-engage above 2.15 (the hysteresis band), cold-init 4.0 engages on the FIRST turn (no warm-up dead zone), and a hard floor (`n_misses >= 4`) re-engages past the band. THE MECHANISM DELTA named: the owner SIZES the window (grow/shrink the fetch span from the miss pattern); the face PAUSES/ENGAGES the whole predictor (whether the miss-driven machinery runs at all — a gating ladder over the same miss-rate signal, with the cold-init arm the owner lacks). Compose, never merge — a serving lane carries both: the window sizes each fetch, the gate decides whether the prefetcher spends cycles at all. Batch 598 / Plan 592, count-neutral.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: Some(readahead_window_fetch_count_bench_spec()),
        },
        // ── R2: prefetch-metadata-persisted-inside-own-commits ───────────
        PerfRule {
            rule_id: "prefetch-metadata-persisted-inside-own-commits".to_string(),
            name: "a predictor's state (which pages an opening reads first, which pages are read most often) persists as ROWS OF THE STORE'S OWN MAIN FILE written inside commits the store makes anyway — zero extra IO: the early table records this opening's misses in order behind a byte cap and a time-bounded phase, the frequent table is a space-saving top-K counter (a present page counts up; an absent one replaces the smallest counter with that counter's value plus one) with an AGING rule — counts halve at load (so a page unread for k openings fades by 2^-k) and halve-all when one counter hits the ceiling (so the table keeps adapting) with a min-count floor (a page must be read at least twice to persist) — and the rider rows go out on a cadence (every N commits, or a commit of many pages), never per commit".to_string(),
            category: "io".to_string(),
            buggy_code: r"// NAIVE 1: the predictor keeps its own sidecar file — every update
// opens, writes and syncs a SECOND file: 2x the IO, and a crash
// between the main commit and the sidecar write desyncs them.
//
// NAIVE 2: the predictor persists per update with no aging — the
// table only grows; pages an opening read once in its first minute
// are prefetched forever, and a page read 10,000 times and a page
// read once carry the same weight.
struct PrefetchMeta {
    hot: std::collections::HashMap<u32, u32>,
}

impl PrefetchMeta {
    /// THE DEFECT: its own IO channel + an unbounded, never-aging table.
    fn persist(&self, path: &str) -> std::io::Result<()> {
        let mut f = std::fs::File::create(path)?;
        for (pgno, count) in &self.hot {
            std::io::Write::write_all(&mut f, &pgno.to_le_bytes())?;
            std::io::Write::write_all(&mut f, &count.to_le_bytes())?;
        }
        f.sync_all()
    }

    fn note(&mut self, pgno: u32) {
        *self.hot.entry(pgno).or_insert(0) += 1; // never halves, never evicts
    }
}
".to_string(),
            fixed_code: r"// OPT: the metadata rides the store's OWN commits as extra rows —
// zero extra IO — and the table keeps itself honest with three
// bounded-growth laws (original machinery; the LAW cited to Rivet's
// recency.rs): EARLY = this opening's misses in order behind a cap
// (and the previous list's pages it did NOT miss — likely buffer-
// served — cut to the cap); FREQUENT = a space-saving counter
// (present counts up; absent replaces the smallest counter with
// that counter's value + 1) that HALVES ALL COUNTS when one hits
// the ceiling and HALVES AT LOAD (a page unread for k openings
// fades by 2^-k), persisting only pages read at least twice; the
// rider goes out on a CADENCE (every N commits, or a commit of
// many pages), never per commit.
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
    commits_since: u32,
}

impl Recency {
    fn miss(&mut self, pgno: u32) {
        if self.early.len() < EARLY_PAGES && self.seen.insert(pgno) {
            self.early.push(pgno);
        }
        self.count(pgno);
    }

    /// Space-saving top-K: a present page counts up; an absent one
    /// replaces the smallest counter with that counter's value + 1.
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

    /// The rider rows a commit carries: the early row once per
    /// opening, the frequent row on the cadence — written by the
    /// SAME commit that writes the data, never a second channel.
    fn rows_for_commit(&mut self, dirty_pages: usize) -> (bool, bool) {
        self.commits_since += 1;
        let early = !self.early.is_empty();
        let frequent_due = self.frequent_dirty
            && (self.commits_since >= FREQUENT_EVERY_COMMITS
                || dirty_pages >= FREQUENT_EVERY_DIRTY_PAGES);
        if frequent_due {
            self.frequent_dirty = false;
            self.commits_since = 0;
        }
        (early, frequent_due)
    }

    /// Load-time aging: counts halve, so a page unread for k
    /// openings fades by 2^-k; below the min-count floor it is gone.
    fn open_from(previous: &[(u32, u32)]) -> Vec<(u32, u32)> {
        previous
            .iter()
            .map(|(pgno, count)| (*pgno, count / 2))
            .filter(|(_, count)| *count >= FREQUENT_MIN_COUNT)
            .collect()
    }
}
".to_string(),
            context_notes: Some(
                "THE LAW, verbatim at the pin (rivet-dev/rivet @ e0c3f070e…, Apache-2.0, tip == pin at the claim T0 2026-12-04): engine/packages/sqlite-prefetch/src/recency.rs:1-2 'Recency: the pages an opening reads first, for the next wake, and the pages read most often across openings, for steady state. Both persist as rows of `main.db-prefetch`, written inside commits the database makes anyway.' — the rider is IN the main file's own commit stream, not a sidecar. THE THREE BOUNDED-GROWTH LAWS: (a) EARLY (:25-27 the cap 512 = 2 MiB, :28 the 1 s phase) — this opening's misses IN ORDER (:95-103 miss: `early_set.insert` dedup, push until the cap ends the phase) + the previous list's pages this opening did NOT miss (doc :4-6: 'the early list is this opening's misses in order followed by the previous list's pages it did not miss, which are likely the ones the buffer served, cut to EARLY_PAGES') — the merged-early carryover is the predictor's memory ACROSS openings. (b) FREQUENT = a SPACE-SAVING TOP-K COUNTER (:128-149 count: present counts up; absent replaces the smallest counter — min_by_key (count, pgno) — with that counter's value + 1; the table is bounded at FREQUENT_COUNTERS 1_024 forever); the aging rules that keep it adapting: AT LOAD (:75-79 open: 'halving the frequent counts so a page unread for k openings fades by 2^-k' — count/2, filter below the floor out) and AT THE CEILING (:32 FREQUENT_MAX_COUNT = 1 << 15; :115-122 count: on reaching the ceiling EVERY count halves, zeros dropped — :117-121); the persistence floor (:31 FREQUENT_MIN_COUNT = 2 — 'A frequent page is persisted only once read at least this often', :154/:212). (c) THE CADENCE (:34-35 FREQUENT_EVERY_COMMITS 4 / FREQUENT_EVERY_DIRTY_PAGES 64; :178-189 rows_for_commit: the frequent row rides 'every this-many commits, or a commit of many pages', the early row once per opening at its first commit — never per commit, never a separate channel; :196-203 committed() clears the dirty flags only when the durable commit CARRIED the rows). GRADE: decision-content io, suggestion-only NotBenchable-by-domain (the win is IO avoidance measured in a real commit stream — a validator cannot host a commit scheduler; the B136/dial9 annotation class). DEDUP (re-run at landing HEAD): entries_81 wal-watermark-pinned-before-snapshot owns the READ-ORDER of watermark vs snapshot pinning — different axis (when to read, not where state rides), compose; entries_101 checkpoint-coalesce-rewrite-units owns checkpoint CONTENT selection — THIS owns where PREDICTOR state rides, compose; entries_102 wal-bulk-write-defers-auto-checkpoint owns checkpoint TIMING under bulk load — compose (the rider cadence is a commit-scheduling choice INSIDE the store's own commits, never a checkpoint decision); the cache-restore family (entries_99 cache-restore-adopt-or-drop-whole-entry) owns restore-time integrity of a saved artifact set — THIS owns the WRITE-side placement of predictor rows; zero owner of the ride-own-commits + aging-counter pair (hitchhik|inside.*commit → 0 hits at landing HEAD). REGIME: any predictor/summary state that wants durability without its own IO channel (prefetch hints, read recency, bloom-filter seeds, adaptive-join statistics) over a store whose commits are the natural write boundary. ANTI-REGIMES: state too large for its rider rows (a 2 MiB table inside every commit IS the bulk-write problem — entries_102's valve governs); stores without a commit boundary (an append-only log is already the row); state needing strict consistency with data (a predictor is advisory — never ride a fact the reader must see). UPSTREAM: their landed implementation (outbound-PR empty). Fixture: fixtures/b452_perf_fixtures.rs F-R2 (the space-saving counter's bounded-table + ceiling-halving + load-aging arms, the cadence arm, the min-count floor arm, the defect arms — sidecar IO + never-aging growth — and the tamper). Batch 452 / Plan 439 / Research 472.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R3: notify-enable-before-poll-race ──────────────────────────
        PerfRule {
            rule_id: "notify-enable-before-poll-race".to_string(),
            name: "a waiter on tokio::Notify must CREATE and ENABLE the Notified future BEFORE checking the shared state it waits on — a notification arriving between the check and the await is lost forever if registration happens after (notify_waiters wakes only the futures ALREADY enabled), so the loop is: notified() → pin → enable() → try the batched receive → only then await the enabled future with a deadline; the batched receive returns on ANY message (count 1 maxes the batch, a deadline bounds the loop) and the wait outcome is three-valued — Notified loops, TimedOut returns empty, Aborted surfaces the shutdown — never a bool that folds timeout and abort".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r"// NAIVE: check the queue first, then register for the wake —
// the notification that lands between the two is GONE (the
// producer's notify_waiters() wakes only futures already
// enabled; this one does not exist yet), and the waiter sleeps
// past a message that arrived while it was checking.
async fn next_message(queue: &Queue) -> Option<Message> {
    if let Some(m) = queue.try_receive() {
        return Some(m);
    }
    // THE DEFECT: registration happens AFTER the check — the
    // window between try_receive() and notified().await loses
    // every notify_waiters() in it.
    queue.notified().await;
    queue.try_receive()
}

// worse: awaiting without pinning — notified() futures must be
// pinned before enable/poll.
async fn next_message_unpinned(queue: &Queue) -> Option<Message> {
    let notified = queue.notified(); // unpinned local
    tokio::pin!(notified);
    notified.as_mut().enable();
    if let Some(m) = queue.try_receive() {
        return Some(m); // enabled future dropped silently: fine here,
                        // but the enabling was wasted — and in the
                        // loop shape below the reorder loses wakes
    }
    notified.await;
    queue.try_receive()
}
".to_string(),
            fixed_code: r"// OPT: enable BEFORE the check (original machinery; the LAW
// cited to Rivet's queue.rs next_batch — and it is the tokio
// Notify docs' own documented pattern): create, pin, enable,
// THEN try the (batched) receive; on empty, await the enabled
// future under the deadline; the outcome is three-valued.
use std::time::{Duration, Instant};

enum WaitOutcome { Notified, TimedOut, Aborted }

async fn next_batch(
    queue: &Queue,
    count: usize,
    timeout: Option<Duration>,
    shutdown: &Shutdown,
) -> Vec<Message> {
    let deadline = timeout.map(|t| Instant::now() + t);
    loop {
        // 1. register BEFORE any check — a notify in the window
        //    below lands ON this future, not in a void.
        let notified = queue.notified();
        tokio::pin!(notified);
        notified.as_mut().enable();
        // 2. try the batched receive (the enable is a no-op cost
        //    when a message is already there)
        let messages = queue.try_receive_batch(count);
        if !messages.is_empty() {
            return messages;
        }
        // 3. deadline arithmetic BEFORE the await
        let remaining = deadline
            .map(|d| d.saturating_duration_since(Instant::now()));
        if matches!(remaining, Some(t) if t.is_zero()) {
            return Vec::new();
        }
        // 4. await the ALREADY-ENABLED future
        match wait(queue, notified, remaining, shutdown).await {
            WaitOutcome::Notified => continue,
            WaitOutcome::TimedOut => return Vec::new(),
            WaitOutcome::Aborted => return Vec::new(),
        }
    }
}
".to_string(),
            context_notes: Some(
                "THE LAW, verbatim at the pin (rivet-dev/rivet @ e0c3f070e…, Apache-2.0, tip == pin at the claim T0): rivetkit-rust/packages/rivetkit-core/src/actor/queue.rs — the producer side :351 `self.0.queue_notify.notify_waiters();` after the enqueue + depth metrics; the consumer side :384-386 next_batch's loop head: `let notified = self.0.queue_notify.notified(); tokio::pin!(notified); notified.as_mut().enable();` — registration BEFORE `let messages = self.try_receive_batch(...)` (:387-391), the deadline computed BEFORE the await (:393-396 'remaining_timeout … is_zero() → return'), the wait under an ActiveQueueWaitGuard (:398-399) with the THREE-VALUED outcome :406-409 `WaitOutcome::{Notified, TimedOut, Aborted}` — Notified loops (continue), TimedOut returns empty, Aborted surfaces the actor shutdown as a typed error; the same shape in wait_for_names (:441-446). THE RACE (why the order is load-bearing): `notify_waiters()` wakes ONLY futures that have been polled since their last wake — i.e. ENABLED ones; a `Notified` created after the check is a DIFFERENT future from the state read, and a notification between the check and its enable is delivered to nobody (the tokio Notify docs name enable()-before-check as THE pattern; the future is also drop-safe — an enabled future dropped still keeps the permit, but a never-enabled one keeps nothing). GRADE: decision-content concurrency, suggestion-only NotBenchable-by-domain (race semantics — the Batch-136 annotation class; no validator hosts a lost-wakeup window). DEDUP (re-run at landing HEAD): entries_86 closed-channel-select-arm-gate owns the CHANNEL-CLOSED arm lifecycle in a select loop (a closed channel is ALWAYS READY — gate the arm) — different primitive (mpsc closedness, not Notify registration order), compose (both are wake-economics); entries_72's inline-actor-futures-pool + steal-batch own the POOL/wake-scheduling shape, not the registration order; kernel gpu_170 flag-write-completion-reactor + wake-without-complete-fault-resolves-at-waiter-poll own the DRIVER-completion reactor/waker ownership plane — the app-side tokio law is unowned (Notify|notified greps: Condvar notify_all fixtures only, entries_72/entries_22). REGIME: any tokio::Notify wait loop (queue consumers, cache-invalidations, shutdown latches) — and by translation any check-then-wait pair where the wake primitive only reaches already-registered waiters. ANTI-REGIMES: channels with built-in lost-wake safety (mpsc/oneshot carry permits — the select-arm gate owns their lifecycle); a Notify used with notify_one AND a consumer that never drops enabled futures un-consumed (the permit model already covers one-shot); single-threaded polling (no race window). Fixture: fixtures/b452_perf_fixtures.rs F-R3 (a model Notify: notify_waiters wakes enabled-and-unwoken registrations only — the enable-before-check loop never loses a wake across the interleaving matrix, the check-before-enable loop loses it; the three-valued outcome; the unpinned-create defect arm; the tamper). Batch 452 / Plan 439 / Research 472.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R5: durable-effect-three-phase-prepare-write-execute ────────
        PerfRule {
            rule_id: "durable-effect-three-phase-prepare-write-execute".to_string(),
            name: "a durable state machine places EVERY effect on one of three surfaces, each with its own contract: `prepare` runs BEFORE the transition, idempotent-by-rerun (the runner may discard the plan and call it again against fresh state after an uncertain commit), may do IO but BOUNDED by a deadline because every event of the machine waits behind it; `write` runs INSIDE the transition's transaction — local operations only, no network, no other volume, nothing the transaction cannot carry, so the write is durable exactly when the state is; `execute` runs AFTER the commit (spawn async work through the runner so its duration and result are recorded) — and the commit boundary carries the uncertainty contract: only an ADMITTED conflict may replan; a commit whose outcome is unknown (timed out) may still land and must RETAIN that unknown outcome, never silently retry over it".to_string(),
            category: "io".to_string(),
            buggy_code: r"// NAIVE 1: effects run wherever convenient — a remote read inside
// the transaction (the tx holds locks across a network hop; every
// other writer of the machine stalls behind it), a state write
// AFTER commit (not durable with the state: a crash between them
// leaves state that references nothing).
//
// NAIVE 2: an uncertain commit retried blind — the timeout that
// gave up may STILL LAND, and the retry replans over a state the
// first attempt is about to overwrite.
async fn handle(event: Event) -> Result<State> {
    let mut tx = db.begin().await?;
    let remote = fetch_dependency(&event).await?; // network INSIDE the tx
    let state = transition(&db.state, &event, remote);
    db.write(&mut tx, &state)?;
    db.commit(tx).await?;                          // may time out...
    spawn_side_effect(&state);                      // ...then this runs anyway
    Ok(state)
}

async fn handle_retry(event: Event) -> Result<State> {
    loop {
        match handle(event.clone()).await {
            Ok(s) => return Ok(s),
            Err(Timeout) => continue, // THE DEFECT: the timed-out
                                      // commit may still land; the
                                      // retry's plan is stale but the
                                      // unknown outcome was discarded
        }
    }
}
".to_string(),
            fixed_code: r#"// OPT: the three surfaces, each with its contract (original
// machinery; the LAW cited to Rivet's state-machine-durable
// runner/executor), and the uncertainty contract on the boundary:
// only an admitted CONFLICT may replan; an unknown outcome is
// retained — the runner loops by DISCARDING ITS OWN PLAN and
// re-preparing against fresh state, never by assuming the last
// attempt failed.
use std::time::Duration;

struct Preparation;

trait Effects: Send + Sync {
    /// BEFORE the transition: repeatable (the runner may discard the
    /// plan and call again on fresh state), may do IO, DEADLINE-BOUND
    /// (every event of the machine waits behind it).
    fn prepare(&self, state: &State, event: &Event, deadline: Duration)
        -> impl Future<Output = Result<Preparation>> + Send;
    /// INSIDE the transition's tx: local ops only — durable exactly
    /// when the state is. Nothing the tx cannot carry.
    fn write(&self, effect: WriteEffect, tx: &mut Tx) -> Result<()>;
    /// AFTER the commit: async work through the runner (duration +
    /// result recorded).
    fn execute(&self, effect: Effect, ctx: &Ctx);
}

enum Attempt { Committed(State), Replan }

async fn process(effects: &impl Effects, event: Event) -> Result<State> {
    loop {
        let attempt = attempt_once(effects, &event).await?;
        match attempt {
            Attempt::Committed(state) => return Ok(state),
            // ONLY an unadmitted conflict is safe to replan. A
            // timed-out commit may still land and must retain its
            // unknown outcome — never retried over, never folded
            // into "failed, try again".
            Attempt::Replan => {}
        }
    }
}

async fn attempt_once(effects: &impl Effects, event: &Event) -> Result<Attempt> {
    let prep = effects.prepare(&read_state()?, event, Duration::from_millis(50)).await?;
    let (mut tx, state) = begin_with_lock()?;
    let next = transition(&state, event, &prep);
    for w in next.writes() {
        effects.write(w, &mut tx)?;   // local, tx-carried only
    }
    match commit(tx).await? {
        Commit::Ok => {
            for e in next.effects() {
                effects.execute(e, &ctx()); // post-commit, recorded
            }
            Ok(Attempt::Committed(next.into_state()))
        }
        Commit::Conflict => Ok(Attempt::Replan), // admitted: replan safe
        // Commit::Unknown => propagate the UNKNOWN — never a blind retry
        Commit::Unknown(e) => Err(e.into()),
    }
}
"#.to_string(),
            context_notes: Some(
                "THE LAW, verbatim at the pin (rivet-dev/rivet @ e0c3f070e…, Apache-2.0, tip == pin at the claim T0): engine/packages/state-machine-durable/src/executor.rs:14-22 prepare: 'Runs before each transition with the machine's current state and the event about to be applied … The machine is locked against other handlers, but an earlier uncertain commit may still land. The runner then discards the plan and calls `prepare` again against fresh state, so preparation must be safe to repeat. No transaction is open; it may do I/O such as a read of another volume. An error fails the event without applying it … Bound any I/O with a deadline: every event of the machine waits behind it.'; :36-40 write: 'Applies a write effect inside the transition's transaction, before it commits, so the write is durable exactly when the state is. Only local operations on `tx` belong here: no network, no other volume, nothing the transaction cannot carry.'; :42-44 execute: 'Runs after the transition commits. Spawn async work through `ctx.spawn` so its duration and result are recorded.' THE UNCERTAINTY CONTRACT, runner.rs:83-87: 'Only an unadmitted conflict is safe to replan. A timed-out commit may still land and must retain its unknown outcome. KvHandle keeps the command's original deadline and authority across these attempts.' + :423 `Err(CommitError::Conflict) => return Ok(Attempt::Replan)` (Conflict replans; every other error propagates — an Unknown outcome never folds into Replan) + :33-34/86-87 `Attempt::{Committed, Replan}` (Replan loops by DISCARDING the plan, re-reading fresh state, re-preparing — the idempotent-prepare law is what makes the loop sound) + :108-112 the snapshot re-validation ('an earlier commit whose outcome was unknown may still land. Validate this snapshot again in the write transaction') + :314-315 `if !machine.validate_plan(&mut tx)? { return Ok(Attempt::Replan); }` + the unchanged-batch commit skip (:264-273: a batch that leaves stored state byte-identical with no write/timer/durable effect commits NOTHING and runs only its nondurable effects). GRADE: decision-content io, suggestion-only NotBenchable-by-domain (durability placement — a validator cannot host a transactional KV; the B136 annotation class). FACE-OR-RULE DECIDED AT AUTHORING (per the plan): RULE, not a face — entries_109 prepare-fallible-metadata-then-commit-without-allocation (B427 resin) owns the PREPARE/COMMIT SPLIT for a POOL RESERVATION (every fallible step into prepared metadata, the publish allocates nothing) — the fallibility-ORDER axis inside one phase. THIS owns the THREE-SURFACE PLACEMENT ACROSS the durability boundary (what belongs before/in/after the tx — IO deadlines, tx-carried-only, post-commit spawn) PLUS the uncertainty contract (only Conflict replans; Unknown is retained; the re-prepare loop is what makes the discard sound) — resin's rule has no post-commit surface and no unknown-outcome arm; distinct law, adjudicated in-rule both directions (compose: a pool reservation inside such a machine is a prepare-phase effect obeying BOTH the no-allocation publish law and the deadline bound). DEDUP: entries_81 wal-watermark-pinned-before-snapshot owns read-ORDER pinning (a different boundary question); entries_101 group-flush-barrier-latch owns flush BATCHING barriers; sec's transactional-family rules own wire/validation surfaces; the KV write-path batcher family (gpu_162/B400 version-snapshot-reader) owns the reader/publisher edge of a versioned store — none owns effect PLACEMENT across the tx. REGIME: durable state machines over transactional KV (virtual actors, workflow engines, outbox patterns); any effect family a designer scatters across call sites. ANTI-REGIMES: single-surface stores (no tx — prepare/execute collapse); effects that ARE the state (a pure reducer has no surfaces); fire-and-forget sinks with no durability requirement. UPSTREAM: their landed implementation (outbound-PR empty). Fixture: fixtures/b452_perf_fixtures.rs F-R5 (the placement classifier — network-in-tx and write-after-commit defect arms refused, the repeatable-prepare + deadline arm, the Conflict-replans/Unknown-retained contract arms, the re-prepare-discard loop, the tamper). Batch 452 / Plan 439 / Research 472.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
