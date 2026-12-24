//! Batch 604 `rust_perf` fixture preflight — the trajectdb scoped distill
//! (Plan 597 / Research 602). Source: `future-agi/trajectdb` pin
//! `9b7ff1a96ddf279cfa58acbcebea02cca4e0d761` (Apache-2.0). ORIGINAL MODELS
//! ONLY (the transcription law — every arm below is our own Rust model of
//! the source's LAW; never translated source).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b604_perf_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Arms:
//! - R1 ring-dual-bound: over-byte evicts oldest; over-duration evicts
//!   stale — a low-rate stream does not pin stale frames forever.
//! - R1 clip-merge-priority: overlapping triggers capture ONCE (the merged
//!   clip carries the union and the better priority; frame count == union
//!   length); non-overlapping triggers stay separate clips.
//! - R1 policy-guards: an old policy version cannot re-arm (anti-rollback),
//!   a too-deep condition tree refuses at parse, a cooldown suppresses the
//!   immediate re-fire, the hourly rate limit caps a flapping rule.
//! - R1 tamper: capture-by-rebuffering duplicates overlapping frames —
//!   the defect class the merge law deletes (assert the fixed path
//!   duplicates nothing).
//! - R2 delta-sync: two replicas receiving the same records in DIFFERENT
//!   orders converge to identical trees; a re-sync after a merge computes
//!   an EMPTY delta; the tamper (seq-tail log) duplicates on replay.
//! - R3 iterative-guards: a 5000-deep chain refuses at the 1024 depth cap
//!   BEFORE any stack recursion, a cyclic chain refuses on the cycle set,
//!   AtTurn(N) returns only the leaf turns ≤ N, and the output cap trips
//!   typed.
//! - R4 zero-copy-fork: the fork's owned storage is the overlay alone
//!   (zero base bytes), nested forks chain ancestor pins, writes land in
//!   the overlay (cap refusing), the reserved name and branch cap refuse
//!   typed, reads fall through overlay-chain-to-base.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;

// ─────────────────────────────────────────────────────────────
// R1 — the dual-bounded observation ring
// ─────────────────────────────────────────────────────────────

const MAX_RING_BYTES: usize = 64;
const MAX_RING_DURATION_MS: i64 = 100;

#[derive(Clone)]
struct Frame {
    ts_ms: i64,
    bytes: usize,
}

struct Recorder {
    ring: VecDeque<Arc<Frame>>,
    ring_bytes: usize,
}

impl Recorder {
    fn new() -> Self {
        Self {
            ring: VecDeque::new(),
            ring_bytes: 0,
        }
    }

    fn observe(&mut self, ts_ms: i64, bytes: usize) {
        let f = Arc::new(Frame { ts_ms, bytes });
        self.ring.push_back(Arc::clone(&f));
        self.ring_bytes += bytes;
        self.evict(ts_ms);
    }

    fn evict(&mut self, newest_ts: i64) {
        let cutoff = newest_ts.saturating_sub(MAX_RING_DURATION_MS);
        while self.ring_bytes > MAX_RING_BYTES
            || self.ring.front().is_some_and(|f| f.ts_ms < cutoff)
        {
            match self.ring.pop_front() {
                Some(f) => self.ring_bytes -= f.bytes,
                None => break,
            }
        }
    }
}

#[test]
fn f604_r1_ring_dual_bound() {
    let mut r = Recorder::new();
    // burst: 8 frames of 10 bytes each — the byte bound evicts oldest first.
    for t in 0..8 {
        r.observe(t, 10);
    }
    assert_eq!(r.ring.len(), 6, "byte cap holds the newest 6 (64/10)");
    assert_eq!(r.ring.front().unwrap().ts_ms, 2, "oldest frames evicted");

    // low-rate stream: one tiny frame per 1000 ms — the DURATION bound is
    // what evicts here (a bytes-only bound would pin stale frames forever).
    let mut slow = Recorder::new();
    for i in 0..5 {
        slow.observe(i * 1000, 1);
    }
    assert_eq!(
        slow.ring.len(),
        1,
        "only the last frame is inside the horizon"
    );
    assert_eq!(slow.ring.front().unwrap().ts_ms, 4000);
}

// ─────────────────────────────────────────────────────────────
// R1 — clip capture with merge + priority promotion
// ─────────────────────────────────────────────────────────────

struct Clip {
    lo: i64,
    hi: i64,
    priority: u8,
    frames: Vec<Arc<Frame>>,
}

fn merge_into(clips: &mut Vec<Clip>, lo: i64, hi: i64, priority: u8, ring: &[Arc<Frame>]) {
    if let Some(c) = clips.iter_mut().find(|c| lo <= c.hi && hi >= c.lo) {
        // the merged window is the UNION: widen, promote, and absorb the
        // new window's frames — zero duplication (one copy per frame).
        c.lo = c.lo.min(lo);
        c.hi = c.hi.max(hi);
        c.priority = c.priority.min(priority); // lower number = higher priority
        for f in ring.iter().filter(|f| f.ts_ms >= lo && f.ts_ms <= hi) {
            if !c.frames.iter().any(|e| e.ts_ms == f.ts_ms) {
                c.frames.push(Arc::clone(f));
            }
        }
        return;
    }
    let frames = ring
        .iter()
        .filter(|f| f.ts_ms >= lo && f.ts_ms <= hi)
        .cloned()
        .collect();
    clips.push(Clip {
        lo,
        hi,
        priority,
        frames,
    });
}

#[test]
fn f604_r1_clip_merge_priority() {
    let mut ring = VecDeque::new();
    for t in 0..=10 {
        ring.push_back(Arc::new(Frame { ts_ms: t, bytes: 1 }));
    }
    let ring: Vec<Arc<Frame>> = ring.into();

    let mut clips: Vec<Clip> = Vec::new();
    // two triggers whose windows overlap: [2,5] (P3) and [4,8] (P0)
    merge_into(&mut clips, 2, 5, 3, &ring);
    merge_into(&mut clips, 4, 8, 0, &ring);

    assert_eq!(clips.len(), 1, "overlapping windows merge into ONE clip");
    let c = &clips[0];
    assert_eq!((c.lo, c.hi), (2, 8), "the merged window is the union");
    assert_eq!(c.priority, 0, "P0 owns the merged clip");
    assert_eq!(
        c.frames.len(),
        7,
        "zero frame duplication: one copy per frame in the union"
    );

    // a non-overlapping trigger stays its own clip
    merge_into(&mut clips, 20, 22, 1, &ring);
    assert_eq!(clips.len(), 2);
}

/// The DEFECT class: each trigger re-buffers its own copy of the window.
fn capture_by_rebuffer(ring: &[Arc<Frame>], windows: &[(i64, i64)]) -> Vec<Arc<Frame>> {
    let mut out = Vec::new();
    for (lo, hi) in windows {
        for f in ring.iter().filter(|f| f.ts_ms >= *lo && f.ts_ms <= *hi) {
            out.push(Arc::clone(f)); // duplicates every shared frame
        }
    }
    out
}

#[test]
fn f604_r1_tamper_rebuffer_duplicates() {
    let ring: Vec<Arc<Frame>> = (0..=10)
        .map(|t| Arc::new(Frame { ts_ms: t, bytes: 1 }))
        .collect();
    let windows = [(2, 5), (4, 8)];

    // the naive path duplicates the overlap [4,5]
    let naive = capture_by_rebuffer(&ring, &windows);
    assert_eq!(naive.len(), 9, "4 + 5 frames, the overlap carried twice");

    // the merge law yields exactly the union once
    let mut clips: Vec<Clip> = Vec::new();
    for (lo, hi) in windows {
        merge_into(&mut clips, lo, hi, 0, &ring);
    }
    assert_eq!(clips[0].frames.len(), 7);
}

// ─────────────────────────────────────────────────────────────
// R1 — the versioned trigger policy guards
// ─────────────────────────────────────────────────────────────

const MAX_CONDITION_DEPTH: usize = 8;
const MAX_POLICY_RULES: usize = 512;
const COOLDOWN_MS: i64 = 5_000;
const RATE_LIMIT_PER_HOUR: usize = 3;

struct TriggerPolicy {
    version: u32,
    // depth of the AND/OR condition tree per rule
    rule_depths: Vec<usize>,
}

fn apply_policy(current: u32, incoming: &TriggerPolicy) -> Result<(), String> {
    if incoming.version <= current {
        return Err("policy version rollback refused".into());
    }
    if incoming.rule_depths.len() > MAX_POLICY_RULES {
        return Err("too many rules".into());
    }
    if incoming
        .rule_depths
        .iter()
        .any(|d| *d > MAX_CONDITION_DEPTH)
    {
        return Err("condition tree depth cap exceeded".into());
    }
    Ok(())
}

struct TriggerState {
    last_fired_ms: HashMap<&'static str, i64>,
    hour_window: Vec<i64>,
}

impl TriggerState {
    fn admit(&mut self, rule: &'static str, now_ms: i64) -> bool {
        if let Some(t) = self.last_fired_ms.get(rule) {
            if now_ms - *t < COOLDOWN_MS {
                return false; // cooldown suppresses the re-fire
            }
        }
        self.hour_window.retain(|t| now_ms - *t < 3_600_000);
        if self.hour_window.len() >= RATE_LIMIT_PER_HOUR {
            return false; // the hourly cap starves a flapping rule
        }
        self.last_fired_ms.insert(rule, now_ms);
        self.hour_window.push(now_ms);
        true
    }
}

#[test]
fn f604_r1_policy_guards() {
    // anti-rollback: an old version cannot re-arm a retired trigger
    let v3 = TriggerPolicy {
        version: 3,
        rule_depths: vec![2],
    };
    let stale = TriggerPolicy {
        version: 2,
        rule_depths: vec![2],
    };
    assert!(apply_policy(0, &v3).is_ok());
    assert_eq!(
        apply_policy(3, &stale).unwrap_err(),
        "policy version rollback refused"
    );

    // depth cap: a 9-deep condition tree refuses at parse
    let deep = TriggerPolicy {
        version: 4,
        rule_depths: vec![MAX_CONDITION_DEPTH + 1],
    };
    assert_eq!(
        apply_policy(3, &deep).unwrap_err(),
        "condition tree depth cap exceeded"
    );

    // cooldown + hourly rate limit
    let mut st = TriggerState {
        last_fired_ms: HashMap::new(),
        hour_window: Vec::new(),
    };
    assert!(st.admit("ttc", 1_000));
    assert!(!st.admit("ttc", 2_000), "cooldown suppresses the re-fire");
    assert!(st.admit("ttc", 7_000), "past the cooldown it arms again");
    assert!(!st.admit("ttc", 8_000), "still inside the cooldown");
    assert!(st.admit("ttc", 13_000), "third shot inside the hour");
    assert!(
        !st.admit("ttc", 19_000),
        "the hourly rate limit caps the flapping rule"
    );
}

// ─────────────────────────────────────────────────────────────
// R2 — history-independent delta sync
// ─────────────────────────────────────────────────────────────

fn hash_record(payload: &str) -> u64 {
    payload.bytes().fold(0xcbf29ce484222325u64, |h, b| {
        (h ^ b as u64).wrapping_mul(0x100000001b3)
    })
}

#[derive(Default, Clone, PartialEq, Eq, Debug)]
struct SyncTree {
    entries: HashMap<String, (u64, String)>,
}

impl SyncTree {
    fn put(&mut self, ns: &str, id: &str, payload: &str) {
        self.entries.insert(
            format!("{ns}{id}"),
            (hash_record(payload), payload.to_string()),
        );
    }

    fn index_of(&self) -> HashMap<String, u64> {
        self.entries
            .iter()
            .map(|(k, (h, _))| (k.clone(), *h))
            .collect()
    }

    fn delta_vs(&self, peer_index: &HashMap<String, u64>) -> Vec<(String, String)> {
        let mut d: Vec<(String, String)> = self
            .entries
            .iter()
            .filter(|(k, (h, _))| peer_index.get(k.as_str()).copied() != Some(*h))
            .map(|(k, (_, p))| (k.clone(), p.clone()))
            .collect();
        d.sort();
        d
    }

    fn apply(&mut self, delta: &[(String, String)]) {
        for (k, p) in delta {
            let h = hash_record(p);
            if self.entries.get(k).map(|(eh, _)| *eh) != Some(h) {
                self.entries.insert(k.clone(), (h, p.clone()));
            }
        }
    }
}

/// The DEFECT class: seq-tail sync — its delta depends on receive history.
#[derive(Default, Clone, PartialEq, Eq, Debug)]
struct SeqLog {
    events: Vec<(u64, String)>,
}

impl SeqLog {
    fn apply(&mut self, delta: &[(u64, String)]) {
        self.events.extend_from_slice(delta); // duplicates on re-sync
    }
}

#[test]
fn f604_r2_delta_sync() {
    let mut a = SyncTree::default();
    let mut b = SyncTree::default();

    // both sides eventually hold the same four records; A learned them in
    // one order, B in the reverse order (receive history differs).
    let rows = [
        ("cturn:", "t1", "alpha"),
        ("cturn:", "t2", "beta"),
        ("cedge:", "e1", "a->b"),
        ("cedge:", "e2", "b->c"),
    ];
    for (ns, id, p) in rows {
        a.put(ns, id, p);
    }
    for (ns, id, p) in rows.iter().rev() {
        b.put(ns, id, p);
    }

    // deltas computed from the peer's (key, hash) index converge both ways
    let d_a = b.delta_vs(&a.index_of());
    let d_b = a.delta_vs(&b.index_of());
    assert!(
        d_a.is_empty() && d_b.is_empty(),
        "same content = empty delta"
    );

    // a genuinely missing record flows to the peer — under any history
    let mut c = SyncTree::default();
    c.put("cturn:", "t9", "gamma");
    let d = c.delta_vs(&a.index_of());
    assert_eq!(d.len(), 1);
    let mut peer = SyncTree::default();
    peer.apply(&d);
    assert_eq!(peer, c, "converged after one delta");

    // re-sync after the merge computes an EMPTY delta (idempotent)
    assert!(c.delta_vs(&peer.index_of()).is_empty());

    // the tamper: seq-tail sync duplicates on replay
    let mut log = SeqLog::default();
    let delta = vec![(1u64, "op".to_string())];
    log.apply(&delta);
    log.apply(&delta); // the same sync shipped twice
    assert_eq!(log.events.len(), 2, "the history-dependent log duplicated");
}

// ─────────────────────────────────────────────────────────────
// R3 — the iterative compaction-chain rehydration
// ─────────────────────────────────────────────────────────────

const MAX_CHAIN_DEPTH: usize = 1024;
const MAX_REHYDRATED_TURNS: usize = 262_144;

#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    ExactLlmView,
    FullLossless,
    AtTurn(usize),
}

struct Ledger {
    // compacted_range -> (summary, parent_range)
    edges: HashMap<(usize, usize), (String, (usize, usize))>,
}

impl Ledger {
    fn rehydrate(
        &self,
        range: (usize, usize),
        view: View,
        out: &mut Vec<String>,
    ) -> Result<(), String> {
        let (mut cursor, mut depth, mut seen) = (range, 0usize, HashSet::new());
        let stop_at = match view {
            View::AtTurn(n) => Some(n),
            _ => None,
        };
        loop {
            if !seen.insert(cursor) {
                return Err("compaction chain cycle".into());
            }
            if depth >= MAX_CHAIN_DEPTH {
                return Err("compaction chain depth exceeded".into());
            }
            if out.len() >= MAX_REHYDRATED_TURNS {
                return Err("rehydrated-turn cap exceeded".into());
            }
            match self.edges.get(&cursor) {
                Some((summary, parent)) => {
                    // AtTurn(N): the first range STARTING past N ends the
                    // walk — its content and everything after stays
                    // compacted away.
                    if stop_at.is_some_and(|n| cursor.0 > n) {
                        return Ok(());
                    }
                    out.push(summary.clone());
                    cursor = *parent;
                    depth += 1;
                }
                None => {
                    out.push(format!("turn {}", cursor.0));
                    return Ok(());
                }
            }
        }
    }
}

#[test]
fn f604_r3_iterative_guards() {
    let mut ledger = Ledger {
        edges: HashMap::new(),
    };
    // a DEEP chain: (k, k+1) compacts onto (k+1, k+2), 5000 levels —
    // past the 1024 guard the walk refuses BEFORE any stack recursion.
    for k in 0..5000usize {
        ledger
            .edges
            .insert((k, k + 1), (format!("sum {}", k), (k + 1, k + 2)));
    }
    let mut out = Vec::new();
    assert_eq!(
        ledger
            .rehydrate((0, 1), View::FullLossless, &mut out)
            .unwrap_err(),
        "compaction chain depth exceeded"
    );

    // a CYCLIC chain refuses on the cycle set
    let mut cyclic = Ledger {
        edges: HashMap::new(),
    };
    cyclic.edges.insert((0, 1), ("s0".into(), (1, 2)));
    cyclic.edges.insert((1, 2), ("s1".into(), (0, 1))); // points back
    let mut out = Vec::new();
    assert_eq!(
        cyclic
            .rehydrate((0, 1), View::FullLossless, &mut out)
            .unwrap_err(),
        "compaction chain cycle"
    );

    // AtTurn(N) cuts at the FIRST range that crosses N: summaries entirely
    // inside N stay compacted (kept as-is); nothing past N expands.
    let mut small = Ledger {
        edges: HashMap::new(),
    };
    small.edges.insert((0, 2), ("sum 0-2".into(), (2, 4)));
    small.edges.insert((2, 4), ("sum 2-4".into(), (4, 6)));
    small.edges.insert((4, 6), ("sum 4-6".into(), (6, 8)));
    small.edges.insert((6, 8), ("sum 6-8".into(), (8, 10)));

    let mut at5 = Vec::new();
    small.rehydrate((0, 2), View::AtTurn(5), &mut at5).unwrap();
    assert_eq!(
        at5,
        vec!["sum 0-2", "sum 2-4", "sum 4-6"],
        "the range crossing turn 5 ends the walk"
    );

    // FullLossless expands the whole chain to the base turn
    let mut full = Vec::new();
    small
        .rehydrate((0, 2), View::FullLossless, &mut full)
        .unwrap();
    assert_eq!(
        full,
        vec!["sum 0-2", "sum 2-4", "sum 4-6", "sum 6-8", "turn 8"]
    );

    // AtTurn(past-the-end) == the lossless walk (nothing crosses the cut)
    let mut at20 = Vec::new();
    small
        .rehydrate((0, 2), View::AtTurn(20), &mut at20)
        .unwrap();
    assert_eq!(at20, full);

    // ExactLlmView serves the same walk in the exact mode (same shape here)
    let mut exact = Vec::new();
    small
        .rehydrate((0, 2), View::ExactLlmView, &mut exact)
        .unwrap();
    assert_eq!(exact, full);
}

// ─────────────────────────────────────────────────────────────
// R4 — the zero-copy branch fork
// ─────────────────────────────────────────────────────────────

const MAX_OVERLAY_ROWS: usize = 4; // fixture-sized
const MAX_BRANCHES: usize = 3; // fixture-sized

#[derive(Default)]
struct Base {
    segments: HashMap<String, Vec<u8>>,
}

struct Branch<'a> {
    name: String,
    parent: Option<&'a Branch<'a>>,
    pinned_base: &'a Base,
    overlay: HashMap<String, Vec<u8>>,
}

impl<'a> Branch<'a> {
    /// `owned_bytes` is what the fork allocated: the overlay alone.
    fn fork<'b>(&'b self, name: &str) -> Result<Branch<'b>, String> {
        if name == "main" {
            return Err("cannot create reserved root branch 'main'".into());
        }
        if self.overlay.len() >= MAX_OVERLAY_ROWS {
            return Err("branch overlay cap reached".into());
        }
        Ok(Branch {
            name: name.to_string(),
            parent: Some(self),
            pinned_base: self.pinned_base,
            overlay: HashMap::new(),
        })
    }

    fn write(&mut self, key: &str, value: Vec<u8>) -> Result<(), String> {
        if self.overlay.len() >= MAX_OVERLAY_ROWS {
            return Err("overlay row cap reached".into());
        }
        self.overlay.insert(key.to_string(), value);
        Ok(())
    }

    /// O(|base| + |overlay|) read: own overlay, then the ancestor chain,
    /// then the pinned base.
    fn read(&self, key: &str) -> Option<&[u8]> {
        if let Some(v) = self.overlay.get(key) {
            return Some(&v[..]);
        }
        let mut cur = self.parent;
        while let Some(b) = cur {
            if let Some(v) = b.overlay.get(key) {
                return Some(&v[..]);
            }
            cur = b.parent;
        }
        self.pinned_base.segments.get(key).map(|v| &v[..])
    }
}

struct Registry<'a> {
    branches: HashMap<String, &'a Branch<'a>>,
}

impl<'a> Registry<'a> {
    fn register(&mut self, b: &'a Branch<'a>) -> Result<(), String> {
        if self.branches.len() >= MAX_BRANCHES {
            return Err("branch limit reached; drop unused branches first".into());
        }
        self.branches.insert(b.name.clone(), b);
        Ok(())
    }
}

#[test]
fn f604_r4_zero_copy_fork() {
    let mut base = Base::default();
    base.segments.insert("hero".into(), vec![1, 2, 3]);
    base.segments.insert("quest".into(), vec![4, 5]);

    let main = Branch {
        name: "main".into(),
        parent: None,
        pinned_base: &base,
        overlay: HashMap::new(),
    };

    // the fork's OWN storage starts empty: zero base bytes copied
    let mut exp_a = main.fork("exp-a").unwrap();
    assert_eq!(exp_a.overlay.len(), 0);

    // reads fall through to the pinned base
    assert_eq!(exp_a.read("hero"), Some(&[1u8, 2, 3][..]));

    // writes land ONLY in the overlay; the base is untouched
    exp_a.write("hero", vec![9]).unwrap();
    assert_eq!(exp_a.read("hero"), Some(&[9u8][..]));
    assert_eq!(base.segments["hero"], vec![1, 2, 3], "base never mutated");

    // nested fork chains the ancestor pin: the child sees the parent's
    // overlay rows and the base past them (scoped: the child borrows the
    // parent immutably for its lifetime)
    {
        let exp_a_v2 = exp_a.fork("exp-a-v2").unwrap();
        assert_eq!(exp_a_v2.read("hero"), Some(&[9u8][..]));
        assert_eq!(exp_a_v2.read("quest"), Some(&[4u8, 5][..]));
    }

    // the reserved root name refuses
    let Err(reserved) = main.fork("main") else {
        panic!("the reserved root name must refuse");
    };
    assert_eq!(reserved, "cannot create reserved root branch 'main'");

    // the overlay cap refuses typed (hero already occupies one row)
    for i in 0..MAX_OVERLAY_ROWS - 1 {
        exp_a.write(&format!("k{i}"), vec![i as u8]).unwrap();
    }
    assert_eq!(exp_a.overlay.len(), MAX_OVERLAY_ROWS);
    assert_eq!(
        exp_a.write("one-more", vec![0]).unwrap_err(),
        "overlay row cap reached"
    );

    // the registry cap refuses typed
    let mut reg = Registry {
        branches: HashMap::new(),
    };
    reg.register(&main).unwrap();
    reg.register(&exp_a).unwrap();
    let exp_b = main.fork("exp-b").unwrap();
    reg.register(&exp_b).unwrap();
    let exp_c = main.fork("exp-c").unwrap();
    let Err(cap) = reg.register(&exp_c) else {
        panic!("the branch cap must refuse");
    };
    assert_eq!(cap, "branch limit reached; drop unused branches first");
}
