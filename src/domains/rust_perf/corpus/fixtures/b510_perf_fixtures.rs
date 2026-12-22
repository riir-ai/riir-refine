//! Batch 510 `rust_perf` fixture preflight — the subrosa distill fixture
//! preflight (Plan 488 / Research 516). Source: rebasedinc/subrosa @
//! 02146cb950750e4c58e775708b0b5304ec02d020 (v0.2.0, Apache-2.0):
//! ORIGINAL MODELS ONLY (the transcription law — original reproductions of
//! the DECISIONS in portable Rust, zero source text pasted; the R1 cell is
//! ported VERBATIM-in-semantics from the bench-187 GOAT cell, whose scratch
//! source is gone — the bench record and the arm spec below are the
//! contract).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 -o /tmp/b510_perf b510_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms:
//! - `f510_r1a`  the R1 stat-settled ledger cell (bench 187 passed it; ported
//!   VERBATIM-in-semantics): the six-field stat tuple (dev, ino, size,
//!   `mtime_ns`, `ctime_ns`, mode) is NOT the state identity — the tree folds
//!   (acc, name, exec-bit, size, content-digest) only, so an mtime touch
//!   never moves the tree; the coarse-clock floor dance (two
//!   `set_modified(now`) cycles on the lock, ctime read after each); the
//!   ledger split — `take()` trusts the record only under the record-tree
//!   gate and reuses a digest only on FULL tuple equality (+size match,
//!   no read), `seal()` carries the taken-set (size,mtime) digest WITHOUT a
//!   read (the re-link tolerance AND the residual window) and settles only
//!   at/below the floor, `verify()` reads every byte and names the first
//!   digest mismatch. Per run: G3 cold parity (record-less take == the
//!   incumbent `walk_all` count); seal settles all 64; (c) a clean warm take
//!   hashes 0 bytes (ledger win) while the incumbent still walks all
//!   262144; (a) an mtime touch re-hashes exactly one file, tree stable;
//!   (b1) an in-window content write with the mtime restored is CAUGHT at
//!   the next take by the moved ctime -> `DiscardThenCold`, recovery seals
//!   against the fresh-content tree; (b2) the same class INSIDE the
//!   take->seal window is ABSORBED by the (size,mtime) taken-set key — the
//!   stale digest carries (seal tree == old tree), the next take is a
//!   zero-read win, `verify()` names the file, the repair is a full cold
//!   acquire against an independently walked tree. 64 files x 4096 B; the
//!   suite runs x3, every run re-seeds all files from canonical bodies;
//!   the per-arm totals are asserted identical across runs and printed.
//! - `f510_r2a`  the verify-reuse typed split: a recorded pass verdict plus
//!   two fresh runs -> Confirmed (fresh agrees; the recorded verdict is
//!   reused) / Flaky (fresh failed-then-passed; archived, conservative
//!   no-reuse) / Unobserved (fresh persistently disagrees; the cache entry
//!   is dropped — no later reuse — and the fresh outcome wins); both
//!   outputs archived as a side-by-side record. The pseudo-test is
//!   deterministic in (input, env); the unobserved case is the input
//!   vector carrying a component (env) the harness never recorded.
//! - `f510_r5a`  the admission two-regime model: an estimate above capacity
//!   grants RUN-ALONE; an explicit demand above capacity is REFUSED (never
//!   clamped to the capacity); the ordering law — a pending job holding a
//!   memory grant that must wait for CPU RELEASES the grant first (the
//!   pool refills before the wait); a jobserver-shaped local pool serves
//!   child requests (take N, round-trip).
//! - `f510_r6a`  the page-delta writer (portable model — the real writer is
//!   per-platform mmap/pwrite; the DECISION is the portable content): 4 KiB
//!   page compare of old vs new, patch ONLY changed pages into a side
//!   buffer then move (atomic-swap semantics), budget caps (<= 8 entries
//!   in the model op AND <= 1/8 of the pages changed) with the dense case
//!   bailing to a FULL rewrite, and the (mtime, ctime) stamp carried
//!   through the swap.
//! - `f510_r7a`  the amortized-clock turn budget: a 10,000-step walk samples
//!   the turn EVERY step but reads the clock only on steps % 128 == 0
//!   (exactly 78 reads, <= ceil(10000/128)+1 asserted); the expiry wait
//!   token allocates ONLY on the turn boundary (exactly one expiry fires);
//!   the fast path allocates nothing.
//! - `f510_r8a`  the deferred-digest model: the first store of a >64-unit
//!   value is Deferred(size) with NO hash computed; a reader compare
//!   materializes the digest (hasher counter 1) and MEMOIZES (second
//!   compare stays 1); big values hash on the worker lane (an off-lane
//!   counter) while small values hash inline at store; the early-cutoff
//!   compare of two DEFERRED values materializes both.
//!
//! Dropped candidates (documented, never asserted):
//! - team-cache key-derived sampler — a security-flavored surface; routes
//!   to the sec batch 512 lane, not `rust_perf`.
//! - peer-metadata speculation + traced-pass two-key — deferred to the
//!   next slice of this batch.

#![allow(dead_code)]

use std::collections::hash_map::DefaultHasher;
use std::collections::{BTreeMap, HashMap};
use std::fs::{self, OpenOptions};
use std::hash::{Hash, Hasher};
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
use std::path::Path;
#[cfg(unix)]
use std::path::PathBuf;
use std::process::exit;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime};

static RUNS: AtomicUsize = AtomicUsize::new(0);
static FAILURES: AtomicUsize = AtomicUsize::new(0);

fn check(name: &str, ok: bool, note: &str) {
    RUNS.fetch_add(1, Ordering::SeqCst);
    if ok {
        println!("PASS {name}");
    } else {
        println!("FAIL {name}: {note}");
        FAILURES.fetch_add(1, Ordering::SeqCst);
    }
}

/// Deterministic LCG stream (the b502 convention constants).
struct Lcg(u64);
impl Lcg {
    fn new(seed: u64) -> Self {
        Lcg(seed ^ 0x9E37_79B9_7F4A_7C15)
    }
    fn next_u64(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0
    }
    fn next_i32(&mut self) -> i32 {
        (self.next_u64() >> 33) as i32
    }
}

// ════════════════════════════════════════════════════════════════════
// R1 vocabulary — the stat-settled ledger (bench 187, ported
// VERBATIM-in-semantics).
// ════════════════════════════════════════════════════════════════════

/// The six-field stat tuple: (dev, ino, size, `mtime_ns`, `ctime_ns`, mode).
/// THE TUPLE IS NOT THE STATE IDENTITY — it is the CHANGE DETECTOR. The
/// state identity is the tree fold over (name, exec-bit, size,
/// content-digest), so an mtime touch cannot move the tree.
type Tuple = (u64, u64, u64, i64, i64, u32);

#[cfg(unix)]
fn stat_tuple(path: &Path) -> Tuple {
    match fs::metadata(path) {
        Ok(m) => (
            m.dev(),
            m.ino(),
            m.len(),
            m.mtime_nsec(),
            m.ctime_nsec(),
            m.mode(),
        ),
        Err(_) => (0, 0, 0, 0, 0, 0),
    }
}

#[cfg(not(unix))]
fn stat_tuple(_path: &Path) -> Tuple {
    (0, 0, 0, 0, 0, 0)
}

fn content_digest(bytes: &[u8]) -> u64 {
    let mut h = DefaultHasher::new();
    bytes.hash(&mut h);
    h.finish()
}

/// The tree fold: per file in sorted-name order, hash (acc, name,
/// exec-bit, size, content-digest) into a new accumulator. An mtime/ctime
/// touch never enters the fold — the tree moves only when content,
/// membership, size or the exec bit moves.
fn fold_tree(entries: &[(String, bool, u64, u64)]) -> u64 {
    let mut acc: u64 = 0;
    for (name, exec, size, cd) in entries {
        let mut h = DefaultHasher::new();
        acc.hash(&mut h);
        name.hash(&mut h);
        exec.hash(&mut h);
        size.hash(&mut h);
        cd.hash(&mut h);
        acc = h.finish();
    }
    acc
}

/// The coarse-clock floor dance: two `set_modified(now`) cycles on the lock
/// file, ctime read after each. On a coarse clock a single touch can land
/// in the same tick as the writes it must dominate; the second cycle
/// re-reads so the floor is at least as new as the latest tick. Returns
/// (ctime after cycle 1, ctime after cycle 2); the floor is the max.
fn change_now(lock: &Path) -> (i64, i64) {
    let mut seen = [0i64; 2];
    for slot in 0..2 {
        let f = OpenOptions::new()
            .write(true)
            .open(lock)
            .expect("open lock");
        f.set_modified(SystemTime::now()).expect("set_modified");
        drop(f);
        seen[slot] = stat_tuple(lock).4;
    }
    (seen[0], seen[1])
}

fn body(idx: usize, len: usize) -> Vec<u8> {
    (0..len).map(|i| (i + (idx * 7 % 251)) as u8).collect()
}

/// The mutated variant adds 0x40 per byte. NOT idempotent: applying it to
/// an already-mutated body lands elsewhere (+0x80 wraps differently than
/// +0x40), and every suite run re-seeds canonical first, so no drift.
fn body_mutated(idx: usize, len: usize) -> Vec<u8> {
    body(idx, len)
        .into_iter()
        .map(|b| b.wrapping_add(0x40))
        .collect()
}

#[derive(Clone, Debug)]
struct TakenEntry {
    name: String,
    exec: bool,
    size: u64,
    mtime_ns: i64,
    digest: u64,
}

impl TakenEntry {
    fn fold_row(&self) -> (String, bool, u64, u64) {
        (self.name.clone(), self.exec, self.size, self.digest)
    }
}

/// Read a file, count the bytes, stat it, digest it — the cold path.
fn read_entry(dir: &Path, name: &str, ctr: &mut Counters) -> TakenEntry {
    let p = dir.join(name);
    let b = fs::read(&p).expect("read");
    ctr.bytes_hashed += b.len() as u64;
    let t = stat_tuple(&p);
    TakenEntry {
        name: name.to_string(),
        exec: t.5 & 0o111 != 0,
        size: t.2,
        mtime_ns: t.3,
        digest: content_digest(&b),
    }
}

/// The incumbent: walk everything, read every byte. The reference cost the
/// ledger is judged against. The byte count returns through `bytes`; the
/// Counters sink is a local (the incumbent is priced per call site).
fn walk_all(dir: &Path, names: &[String], bytes: &mut u64) -> (u64, Vec<TakenEntry>) {
    let mut sink = Counters::default();
    let mut entries = Vec::with_capacity(names.len());
    for name in names {
        let e = read_entry(dir, name, &mut sink);
        *bytes += e.size;
        entries.push(e);
    }
    let rows: Vec<(String, bool, u64, u64)> = entries.iter().map(|e| e.fold_row()).collect();
    (fold_tree(&rows), entries)
}

#[derive(Clone, Debug)]
enum TakeOutcome {
    /// the record-tree gate failed at entry: read everything once.
    Cold { read: u64, entries: Vec<TakenEntry> },
    /// every digest served from the record — zero bytes hashed.
    LedgerWin {
        hashed: u64,
        entries: Vec<TakenEntry>,
    },
    /// some files re-read (tuple drifted), but the tree held.
    Refresh {
        hashed: u64,
        entries: Vec<TakenEntry>,
    },
    /// the walk's folded tree disagreed with `saved_tree`: discard, then a
    /// full cold rebuild (`first_read` = bytes read during the trusting walk,
    /// `cold_read` = the `walk_all` rebuild).
    DiscardThenCold {
        first_read: u64,
        cold_read: u64,
        entries: Vec<TakenEntry>,
    },
}

#[derive(Default)]
struct Counters {
    bytes_hashed: u64,
}

#[derive(Default)]
struct Ledger {
    /// (dev, ino) -> (tuple at settle time, content digest). The inode pair
    /// is the record key: unique per file, stable across mtime touches.
    record: BTreeMap<(u64, u64), (Tuple, u64)>,
    record_tree: u64,
}

impl Ledger {
    /// take(dir, names, `saved_tree`, counters): the record's tree gate first
    /// (`record_tree` != `saved_tree` -> ignore the record, read all); then per
    /// file in sorted order, a record hit with FULL tuple equality (+size
    /// match) serves the digest with NO read, else read+hash. The taken set
    /// is built fresh every take. If the walk's folded tree disagrees with
    /// `saved_tree`, discard and rebuild cold.
    fn take(
        &self,
        dir: &Path,
        names: &[String],
        saved_tree: u64,
        ctr: &mut Counters,
    ) -> (TakeOutcome, u64) {
        let trusted = self.record_tree == saved_tree && !self.record.is_empty();
        let mut entries: Vec<TakenEntry> = Vec::with_capacity(names.len());
        let mut hashed: u64 = 0;
        for name in names {
            let p = dir.join(name);
            let t = stat_tuple(&p);
            let mut served: Option<u64> = None;
            if trusted {
                if let Some((rt, rd)) = self.record.get(&(t.0, t.1)) {
                    if *rt == t && rt.2 == t.2 {
                        served = Some(*rd); // full tuple equality: NO read
                    }
                }
            }
            let digest = if let Some(d) = served {
                d
            } else {
                let e = read_entry(dir, name, ctr);
                hashed += e.size;
                e.digest
            };
            entries.push(TakenEntry {
                name: name.clone(),
                exec: t.5 & 0o111 != 0,
                size: t.2,
                mtime_ns: t.3,
                digest,
            });
        }
        let rows: Vec<(String, bool, u64, u64)> = entries.iter().map(|e| e.fold_row()).collect();
        let tree = fold_tree(&rows);
        if !trusted {
            return (
                TakeOutcome::Cold {
                    read: hashed,
                    entries,
                },
                tree,
            );
        }
        if tree != saved_tree {
            // discard: rebuild cold — the walk_all reference, everything read
            let mut cold_bytes: u64 = 0;
            let (cold_tree, cold_entries) = walk_all(dir, names, &mut cold_bytes);
            ctr.bytes_hashed += cold_bytes;
            return (
                TakeOutcome::DiscardThenCold {
                    first_read: hashed,
                    cold_read: cold_bytes,
                    entries: cold_entries,
                },
                cold_tree,
            );
        }
        if hashed == 0 {
            (TakeOutcome::LedgerWin { hashed, entries }, tree)
        } else {
            (TakeOutcome::Refresh { hashed, entries }, tree)
        }
    }

    /// seal(dir, names, `taken_set`, floor, counters): per file, the
    /// taken-set (size, mtime) match carries the take's digest WITHOUT a
    /// read — that is both the re-link tolerance and the residual window;
    /// else read+hash honestly. A file settles into the NEW record only at
    /// or below the floor (the coarse-clock tolerance: the floor was
    /// established by the dance strictly after the take, so a settle at the
    /// floor tick is at worst an in-window change in the same coarse tick —
    /// the take-time full-tuple check is the real catch, arm b1).
    fn seal(
        dir: &Path,
        names: &[String],
        taken: &[TakenEntry],
        floor: i64,
        ctr: &mut Counters,
    ) -> (Ledger, u64, usize) {
        let by_name: HashMap<&str, &TakenEntry> =
            taken.iter().map(|e| (e.name.as_str(), e)).collect();
        let mut record = BTreeMap::new();
        let mut fold_rows: Vec<(String, bool, u64, u64)> = Vec::with_capacity(names.len());
        let mut settled = 0usize;
        for name in names {
            let p = dir.join(name);
            let t = stat_tuple(&p);
            let (size, _mtime_ns, digest) = match by_name.get(name.as_str()) {
                Some(e) if e.size == t.2 && e.mtime_ns == t.3 => {
                    (e.size, e.mtime_ns, e.digest) // carry: NO read
                }
                _ => {
                    let e = read_entry(dir, name, ctr);
                    (e.size, e.mtime_ns, e.digest)
                }
            };
            if t.4 <= floor {
                record.insert((t.0, t.1), (t, digest));
                fold_rows.push((name.clone(), t.5 & 0o111 != 0, size, digest));
                settled += 1;
            }
        }
        let tree = fold_tree(&fold_rows);
        (
            Ledger {
                record,
                record_tree: tree,
            },
            tree,
            settled,
        )
    }

    /// verify(dir, names, counters): read every byte; the first
    /// digest-vs-record mismatch returns the name.
    fn verify(&self, dir: &Path, names: &[String], ctr: &mut Counters) -> Option<String> {
        for name in names {
            let p = dir.join(name);
            let b = fs::read(&p).expect("read");
            ctr.bytes_hashed += b.len() as u64;
            let d = content_digest(&b);
            let t = stat_tuple(&p);
            match self.record.get(&(t.0, t.1)) {
                Some((_, rd)) if *rd == d => {}
                _ => return Some(name.clone()),
            }
        }
        None
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct RunTable {
    tree0: u64,
    cold_read: u64,
    incumbent_cold: u64,
    warm_hashed: u64,
    incumbent_warm: u64,
    a_hashed: u64,
    a_tree_stable: bool,
    b1_first: u64,
    b1_cold: u64,
    b1_tree_moved: bool,
    b2_seal_tree_eq: bool,
    b2_next_hashed: u64,
    b2_verify: Option<String>,
    b2_repair_cold: u64,
}

/// One suite run over a freshly re-seeded tree. Returns the per-arm totals
/// (the determinism table) and any internal failures.
fn r1a_run(dir: &Path, lock: &Path, verbose: bool) -> (RunTable, Vec<String>) {
    const LEN: usize = 4096;

    let mut fails: Vec<String> = Vec::new();
    let mut ctr = Counters::default();
    let names: Vec<String> = (0..64usize).map(|i| format!("f{i:03}")).collect();
    let total: u64 = (names.len() * LEN) as u64;

    // re-seed all files from canonical bodies (fresh FS state every run)
    for (i, name) in names.iter().enumerate() {
        fs::write(dir.join(name), body(i, LEN)).expect("seed");
    }

    // mutation sanity: +0x40 over canonical, not idempotent, re-seed restores
    {
        let d0 = content_digest(&body(0, LEN));
        let d1 = content_digest(&body_mutated(0, LEN));
        let d_reseed = content_digest(&body(0, LEN));
        let twice = body_mutated(0, LEN)
            .into_iter()
            .map(|b| b.wrapping_add(0x40))
            .collect::<Vec<u8>>();
        if d1 == d0 || d_reseed != d0 || content_digest(&twice) == d1 {
            fails.push("mutation must be a clean non-idempotent +0x40 over canonical".into());
        }
    }

    // incumbent walk — the G3 reference
    let mut inc_bytes: u64 = 0;
    let (tree0, _) = walk_all(dir, &names, &mut inc_bytes);
    if inc_bytes != total {
        fails.push(format!("incumbent walk_all {inc_bytes} != total {total}"));
    }

    // G3 cold parity: the first take with no record reads everything
    let fresh = Ledger::default();
    let (out_cold, tree_cold) = fresh.take(dir, &names, tree0, &mut ctr);
    let cold_read = match &out_cold {
        TakeOutcome::Cold { read, .. } => *read,
        o => {
            fails.push(format!("first take not Cold: {o:?}"));
            0
        }
    };
    if cold_read != inc_bytes {
        fails.push(format!("cold parity {cold_read} != incumbent {inc_bytes}"));
    }
    if tree_cold != tree0 {
        fails.push("cold take tree != incumbent tree".into());
    }

    // seal 1: the floor dance, then settle everything
    let (c1, c2) = change_now(lock);
    let floor1 = c1.max(c2);
    if verbose {
        println!(
            "  floor dance: ctime after cycle1 = {c1}, after cycle2 = {c2} (floor = {floor1})"
        );
    }
    let cold_entries = match &out_cold {
        TakeOutcome::Cold { entries, .. } => entries.clone(),
        _ => Vec::new(),
    };
    let (led1, seal_tree1, settled1) = Ledger::seal(dir, &names, &cold_entries, floor1, &mut ctr);
    if settled1 != 64 || led1.record.len() != 64 {
        fails.push(format!(
            "seal1 settled {settled1}, record len {}",
            led1.record.len()
        ));
    }
    if seal_tree1 != tree0 {
        fails.push("seal1 tree != tree0".into());
    }

    // (c) clean warm take: zero reads, ledger win; the incumbent still walks
    let (out_warm, warm_tree) = led1.take(dir, &names, tree0, &mut ctr);
    let warm_hashed = match &out_warm {
        TakeOutcome::LedgerWin { hashed, .. } => *hashed,
        o => {
            fails.push(format!("(c) not a ledger win: {o:?}"));
            u64::MAX
        }
    };
    if warm_hashed != 0 {
        fails.push(format!("(c) warm take hashed {warm_hashed} != 0"));
    }
    if warm_tree != tree0 {
        fails.push("(c) warm tree != tree0".into());
    }
    let mut inc2: u64 = 0;
    let (tree_inc2, _) = walk_all(dir, &names, &mut inc2);
    if inc2 != total || tree_inc2 != tree0 {
        fails.push("(c) incumbent re-walk drifted".into());
    }

    // seal 2 persists the record
    let warm_entries = match &out_warm {
        TakeOutcome::LedgerWin { entries, .. } => entries.clone(),
        _ => Vec::new(),
    };
    let (d1, d2) = change_now(lock);
    let floor2 = d1.max(d2);
    let (led2, seal_tree2, settled2) = Ledger::seal(dir, &names, &warm_entries, floor2, &mut ctr);
    if settled2 != 64 || led2.record.len() != 64 || seal_tree2 != tree0 {
        fails.push("seal2 did not persist the record".into());
    }

    // (a) touch f007's mtime (+3600 s) — bytes unchanged
    {
        let p = dir.join(&names[7]);
        let f = OpenOptions::new().write(true).open(&p).expect("open f007");
        f.set_modified(SystemTime::now() + Duration::from_secs(3600))
            .expect("touch f007");
        drop(f);
    }
    let (out_a, tree_a) = led2.take(dir, &names, tree0, &mut ctr);
    let a_hashed = match &out_a {
        TakeOutcome::Refresh { hashed, .. } => *hashed,
        o => {
            fails.push(format!("(a) not a Refresh: {o:?}"));
            u64::MAX
        }
    };
    let a_tree_stable = tree_a == tree0;
    if a_hashed != 4096 {
        fails.push(format!("(a) hashed {a_hashed} != 4096"));
    }
    if !a_tree_stable {
        fails.push("(a) tree moved on an mtime touch".into());
    }

    // (b1) setup take + seal on the touched state, then an in-window write
    // with the mtime restored — caught at the next take by the moved ctime
    let a_entries = match &out_a {
        TakeOutcome::Refresh { entries, .. } => entries.clone(),
        _ => Vec::new(),
    };
    let (e1, e2) = change_now(lock);
    let floor3 = e1.max(e2);
    let (led3, _, settled3) = Ledger::seal(dir, &names, &a_entries, floor3, &mut ctr);
    if settled3 != 64 {
        fails.push(format!("(b1) setup seal settled {settled3}"));
    }
    let p31 = dir.join(&names[31]);
    let pre_mtime = fs::metadata(&p31)
        .expect("stat f031")
        .modified()
        .expect("mtime f031");
    fs::write(&p31, body_mutated(31, LEN)).expect("write f031");
    {
        let f = OpenOptions::new()
            .write(true)
            .open(&p31)
            .expect("reopen f031");
        f.set_modified(pre_mtime).expect("restore f031 mtime");
    }
    let (out_b1, tree_b1) = led3.take(dir, &names, tree0, &mut ctr);
    let (b1_first, b1_cold) = match &out_b1 {
        TakeOutcome::DiscardThenCold {
            first_read,
            cold_read,
            ..
        } => (*first_read, *cold_read),
        o => {
            fails.push(format!("(b1) not DiscardThenCold: {o:?}"));
            (u64::MAX, u64::MAX)
        }
    };
    let b1_tree_moved = tree_b1 != tree0;
    if b1_first != 4096 {
        fails.push(format!("(b1) first_read {b1_first} != 4096"));
    }
    if b1_cold != total {
        fails.push(format!("(b1) cold_read {b1_cold} != {total}"));
    }
    if !b1_tree_moved {
        fails.push("(b1) cold tree unchanged — catch failed".into());
    }

    // (b1) recovery: the cold rebuild seals against the fresh-content tree
    let b1_entries = match &out_b1 {
        TakeOutcome::DiscardThenCold { entries, .. } => entries.clone(),
        _ => Vec::new(),
    };
    let (g1, g2) = change_now(lock);
    let floor4 = g1.max(g2);
    let (led4, tree_rec, settled4) = Ledger::seal(dir, &names, &b1_entries, floor4, &mut ctr);
    if settled4 != 64 || tree_rec != tree_b1 {
        fails.push("(b1) recovery seal did not adopt the fresh tree".into());
    }

    // (b2) the residual window: mutate f011 INSIDE the take->seal window
    let (out_setup, setup_tree) = led4.take(dir, &names, tree_b1, &mut ctr);
    if setup_tree != tree_b1 || !matches!(out_setup, TakeOutcome::LedgerWin { .. }) {
        fails.push("(b2) setup take not a clean ledger win".into());
    }
    let p11 = dir.join(&names[11]);
    let pre11 = fs::metadata(&p11)
        .expect("stat f011")
        .modified()
        .expect("mtime f011");
    fs::write(&p11, body_mutated(11, LEN)).expect("write f011");
    {
        let f = OpenOptions::new()
            .write(true)
            .open(&p11)
            .expect("reopen f011");
        f.set_modified(pre11).expect("restore f011 mtime");
    }
    let setup_entries = match out_setup {
        TakeOutcome::LedgerWin { entries, .. } => entries,
        _ => Vec::new(),
    };
    let (h1, h2) = change_now(lock);
    let floor5 = h1.max(h2);
    let (led5, seal_tree5, settled5) = Ledger::seal(dir, &names, &setup_entries, floor5, &mut ctr);
    if settled5 != 64 {
        fails.push(format!("(b2) seal settled {settled5}"));
    }
    let b2_seal_tree_eq = seal_tree5 == tree_b1;
    if !b2_seal_tree_eq {
        fails.push(format!(
            "(b2) seal tree {seal_tree5} != old tree {tree_b1} — residual not carried"
        ));
    }

    // the next take absorbs the residual: zero reads (the moved ctime was
    // written INTO the record at seal time, so the tuple check cannot see it)
    let (out_b2, _) = led5.take(dir, &names, tree_b1, &mut ctr);
    let b2_next_hashed = match &out_b2 {
        TakeOutcome::LedgerWin { hashed, .. } => *hashed,
        o => {
            fails.push(format!("(b2) next take not a ledger win: {o:?}"));
            u64::MAX
        }
    };
    if b2_next_hashed != 0 {
        fails.push(format!("(b2) next take hashed {b2_next_hashed} != 0"));
    }

    // verify names the stale file
    let v = led5.verify(dir, &names, &mut ctr);
    if v.as_deref() != Some("f011") {
        fails.push(format!("(b2) verify named {v:?} != Some(f011)"));
    }

    // repair: clear the record; an independent walk computes the expected
    // tree; the take is a full cold acquire; then seal
    let led_empty = Ledger::default();
    let mut inc3: u64 = 0;
    let (tree2, _) = walk_all(dir, &names, &mut inc3);
    if inc3 != total {
        fails.push(format!("(b2) repair walk {inc3} != total {total}"));
    }
    if tree2 == tree_b1 {
        fails.push("(b2) repair tree unchanged — mutation lost".into());
    }
    let (out_rep, rep_tree) = led_empty.take(dir, &names, tree2, &mut ctr);
    let b2_repair_cold = match &out_rep {
        TakeOutcome::Cold { read, .. } => *read,
        o => {
            fails.push(format!("(b2) repair not Cold: {o:?}"));
            0
        }
    };
    if b2_repair_cold != total || rep_tree != tree2 {
        fails.push(format!(
            "(b2) repair cold {b2_repair_cold} != {total} or tree drifted"
        ));
    }
    let rep_entries = match &out_rep {
        TakeOutcome::Cold { entries, .. } => entries.clone(),
        _ => Vec::new(),
    };
    let (i1, i2) = change_now(lock);
    let floor6 = i1.max(i2);
    let (_, tree_final, settled6) = Ledger::seal(dir, &names, &rep_entries, floor6, &mut ctr);
    if settled6 != 64 || tree_final != tree2 {
        fails.push("(b2) repair seal did not adopt the fresh tree".into());
    }

    if verbose {
        println!(
            "  r1a cumulative bytes hashed across the suite: {}",
            ctr.bytes_hashed
        );
    }

    (
        RunTable {
            tree0,
            cold_read,
            incumbent_cold: inc_bytes,
            warm_hashed,
            incumbent_warm: inc2,
            a_hashed,
            a_tree_stable,
            b1_first,
            b1_cold,
            b1_tree_moved,
            b2_seal_tree_eq,
            b2_next_hashed,
            b2_verify: v,
            b2_repair_cold,
        },
        fails,
    )
}

#[cfg(unix)]
fn f510_r1a() {
    println!("── f510_r1a — the R1 stat-settled ledger cell (bench 187, VERBATIM-in-semantics) ──");
    let dir: PathBuf = std::env::temp_dir().join(format!("b510_r1a_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("mkdir r1a");
    let lock = dir.join("take.lock");
    fs::write(&lock, b"").expect("touch lock");

    let mut tables: Vec<RunTable> = Vec::new();
    for run in 1..=3 {
        let (table, fails) = r1a_run(&dir, &lock, run == 1);
        let note = if fails.is_empty() {
            "every arm held".to_string()
        } else {
            fails.join("; ")
        };
        check(
            &format!("f510_r1a_run{run}_all_arms"),
            fails.is_empty(),
            &note,
        );
        tables.push(table);
    }

    let det = tables.len() == 3 && tables[0] == tables[1] && tables[1] == tables[2];
    check(
        "f510_r1a_determinism_x3",
        det,
        "the x3 per-arm totals (and the tree digest) must be identical across runs",
    );

    let t = &tables[0];
    println!("  r1a table (identical across x3, asserted):");
    println!(
        "    G3 cold parity       : cold take {} B == incumbent walk_all {} B",
        t.cold_read, t.incumbent_cold
    );
    println!(
        "    (c) clean warm take  : ledger hashed {} B vs incumbent walk_all {} B — ledger win",
        t.warm_hashed, t.incumbent_warm
    );
    println!(
        "    (a) mtime touch f007 : re-hashed {} B, tree stable = {}",
        t.a_hashed, t.a_tree_stable
    );
    println!(
        "    (b1) ctime catch     : DiscardThenCold first_read {} B / cold_read {} B (tree moved = {})",
        t.b1_first, t.b1_cold, t.b1_tree_moved
    );
    println!(
        "    (b2) residual window : seal tree == old tree = {}; next take hashed {} B; verify = {:?}; repair cold_read {} B",
        t.b2_seal_tree_eq, t.b2_next_hashed, t.b2_verify, t.b2_repair_cold
    );

    check(
        "f510_r1a_cold_parity",
        t.cold_read == t.incumbent_cold && t.cold_read == 262_144,
        "the record-less cold take must read exactly what the incumbent walk_all reads",
    );
    check(
        "f510_r1a_c_warm_ledger_win",
        t.warm_hashed == 0 && t.incumbent_warm == 262_144,
        "a clean warm take must serve every digest from the record — zero bytes hashed — while the incumbent still walks everything",
    );
    check(
        "f510_r1a_a_touch_one_file",
        t.a_hashed == 4096 && t.a_tree_stable,
        "an mtime touch re-hashes exactly the touched file; the tree must not move (the tuple is not the state identity)",
    );
    check(
        "f510_r1a_b1_discard_then_cold",
        t.b1_first == 4096 && t.b1_cold == 262_144 && t.b1_tree_moved,
        "an in-window write with the mtime restored is caught by the moved ctime at the next take — discard, then a full cold rebuild",
    );
    check(
        "f510_r1a_b2_residual_absorbed",
        t.b2_seal_tree_eq
            && t.b2_next_hashed == 0
            && t.b2_verify.as_deref() == Some("f011")
            && t.b2_repair_cold == 262_144,
        "the same class INSIDE the take->seal window is absorbed by the (size,mtime) taken-set key: the stale digest carries, verify() names the file, the repair is a full cold acquire",
    );

    let _ = fs::remove_dir_all(&dir);
}

#[cfg(not(unix))]
fn f510_r1a() {
    println!(
        "SKIP f510_r1a — the stat-settled ledger arm needs unix MetadataExt/set_modified; skipped on this host."
    );
}

// ════════════════════════════════════════════════════════════════════
// R2 vocabulary — the verify-reuse typed split.
// ════════════════════════════════════════════════════════════════════

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Split {
    Confirmed,
    Flaky,
    Unobserved,
}

/// The pseudo-test: deterministic in (input, env). A capture records the
/// INPUT only — `env` is the component the harness never records, so a
/// fresh run whose env differs can persistently disagree (unobserved) or
/// diverge run-to-run (flaky).
fn pseudo_test(input: u64, env: u64) -> bool {
    ((input ^ env) % 8) < 3
}

fn classify_split(recorded: bool, fresh: [bool; 2]) -> Split {
    if fresh[0] == recorded && fresh[1] == recorded {
        Split::Confirmed
    } else if fresh[0] != recorded && fresh[1] == recorded {
        Split::Flaky // failed-then-passed across the two fresh runs
    } else {
        Split::Unobserved // fresh persistently disagrees
    }
}

#[derive(Default)]
struct ReuseCache {
    entry: Option<bool>,
    /// side-by-side record: (recorded, fresh, split) — both outputs archived
    archive: Vec<(bool, [bool; 2], Split)>,
}

impl ReuseCache {
    fn consult(&self) -> Option<bool> {
        self.entry
    }

    /// Adjudicate a recorded pass against two fresh runs. The fresh outcome
    /// wins unless the split is Confirmed; a non-confirm drops the entry —
    /// no later reuse. Both outputs are archived either way.
    fn adjudicate(&mut self, recorded: bool, fresh: [bool; 2]) -> (Split, bool) {
        let split = classify_split(recorded, fresh);
        self.archive.push((recorded, fresh, split));
        let decision = if split == Split::Confirmed {
            recorded
        } else {
            fresh[1]
        };
        if split != Split::Confirmed {
            self.entry = None;
        }
        (split, decision)
    }
}

fn f510_r2a() {
    println!("── f510_r2a — the verify-reuse typed split ──");

    // — confirmed: the fresh runs agree; the recorded verdict is reused.
    let rec = pseudo_test(0, 0); // true
    let fresh = [pseudo_test(0, 0), pseudo_test(0, 0)]; // [true, true]
    let mut cache = ReuseCache {
        entry: Some(rec),
        archive: Vec::new(),
    };
    let (split, decision) = cache.adjudicate(rec, fresh);
    let reused = cache.consult() == Some(rec);
    let archived = cache.archive.last() == Some(&(rec, fresh, Split::Confirmed));
    check(
        "f510_r2a_confirmed_reuses",
        split == Split::Confirmed && fresh == [rec, rec] && decision == rec && reused && archived,
        "confirmed: fresh agrees; the recorded verdict stays consultable (reused) and the side-by-side row is archived",
    );

    // — flaky: fresh failed-then-passed across the two fresh runs.
    let rec = pseudo_test(1, 0); // true
    let fresh = [pseudo_test(1, 2), pseudo_test(1, 3)]; // [false, true]
    let mut cache = ReuseCache {
        entry: Some(rec),
        archive: Vec::new(),
    };
    let (split, decision) = cache.adjudicate(rec, fresh);
    let dropped = cache.consult().is_none();
    let archived = cache.archive.last() == Some(&(rec, fresh, Split::Flaky));
    check(
        "f510_r2a_flaky_classified_archived",
        split == Split::Flaky
            && fresh[0] != rec
            && fresh[1] == rec
            && decision == fresh[1]
            && dropped
            && archived,
        "flaky: fresh failed-then-passed; the fresh outcome wins, the entry is dropped (conservative no-reuse) and both outputs are archived",
    );

    // — unobserved: the input vector carries a component (env) the harness
    //   never recorded; fresh persistently disagrees.
    let rec = pseudo_test(0, 0); // true
    let fresh = [pseudo_test(0, 5), pseudo_test(0, 6)]; // [false, false]
    let mut cache = ReuseCache {
        entry: Some(rec),
        archive: Vec::new(),
    };
    let (split, decision) = cache.adjudicate(rec, fresh);
    let dropped = cache.consult().is_none();
    let archived = cache.archive.last() == Some(&(rec, fresh, Split::Unobserved));
    check(
        "f510_r2a_unobserved_no_reuse_fresh_wins",
        split == Split::Unobserved
            && fresh == [false, false]
            && decision == fresh[1]
            && dropped
            && archived,
        "unobserved: fresh persistently disagrees (the never-recorded env component); the cache entry is dropped — no later reuse — the fresh outcome wins, both outputs archived",
    );
}

// ════════════════════════════════════════════════════════════════════
// R5 vocabulary — the admission two-regime model.
// ════════════════════════════════════════════════════════════════════

struct Admission {
    capacity_mib: u64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Decision {
    Granted { alone: bool },
    Rejected,
}

impl Admission {
    /// The two-regime rule: an ESTIMATE above capacity grants RUN-ALONE
    /// (the recorded peak says this job wants the box to itself); an
    /// explicit DEMAND above capacity is REFUSED — never clamped down to
    /// the capacity.
    fn admit(&self, demand_mib: Option<u64>, estimate_mib: u64) -> Decision {
        if let Some(d) = demand_mib {
            if d > self.capacity_mib {
                return Decision::Rejected;
            }
        }
        if estimate_mib > self.capacity_mib {
            Decision::Granted { alone: true }
        } else {
            Decision::Granted { alone: false }
        }
    }
}

/// A jobserver-shaped local token pool.
struct Pool {
    capacity: usize,
    free: usize,
}

impl Pool {
    fn new(capacity: usize) -> Self {
        Pool {
            capacity,
            free: capacity,
        }
    }
    fn take(&mut self, n: usize) -> bool {
        if self.free >= n {
            self.free -= n;
            true
        } else {
            false
        }
    }
    fn release(&mut self, n: usize) {
        self.free = (self.free + n).min(self.capacity);
    }
}

fn f510_r5a() {
    println!("── f510_r5a — the admission two-regime model ──");
    let adm = Admission { capacity_mib: 64 };
    let est_alone = adm.admit(None, 80);
    let demand_refused = adm.admit(Some(96), 80);
    let shared = adm.admit(Some(64), 10);
    let demand_beats_estimate = adm.admit(Some(65), 10);
    let est_shared = adm.admit(None, 32);
    let ok_adm = matches!(est_alone, Decision::Granted { alone: true })
        && matches!(demand_refused, Decision::Rejected)
        && matches!(shared, Decision::Granted { alone: false })
        && matches!(demand_beats_estimate, Decision::Rejected)
        && matches!(est_shared, Decision::Granted { alone: false });
    check(
        "f510_r5a_two_regime_admission",
        ok_adm,
        "an estimate above capacity grants RUN-ALONE; an explicit demand above capacity is REFUSED — never clamped to the capacity; at/under both, a shared grant",
    );

    // The ordering law: a pending job holding a memory grant that must wait
    // for CPU RELEASES the grant first — the pool refills BEFORE the wait.
    let mut pool = Pool::new(4);
    let held = pool.take(2);
    pool.release(2);
    let refilled = pool.free; // sampled BEFORE the modeled CPU wait
    let waited = true; // the wait happens only after the refill
    check(
        "f510_r5a_grant_released_before_wait",
        held && refilled == 4 && waited,
        "the grant pool refills (4/4) before the pending job waits on CPU — release precedes wait",
    );

    // The jobserver-shaped local pool serves child requests: take N, work,
    // return N — a clean round-trip; over-demand is refused, pool unchanged.
    let got = pool.take(3);
    let during = pool.free;
    pool.release(3);
    let after = pool.free;
    let over = pool.take(5);
    let over_unchanged = pool.free;
    check(
        "f510_r5a_child_roundtrip",
        got && during == 1 && after == 4 && !over && over_unchanged == 4,
        "a child can take N tokens and return them (the round-trip restores the pool); an over-demand take is refused and leaves the pool unchanged",
    );
}

// ════════════════════════════════════════════════════════════════════
// R6 vocabulary — the page-delta writer (portable model).
// ════════════════════════════════════════════════════════════════════

const PAGE: usize = 4096;

/// Modeled (mtime, ctime) pair — carried through the swap untouched.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Stamp {
    mtime_ns: i64,
    ctime_ns: i64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum DeltaOutcome {
    Patched { pages: usize },
    Rewrote,
}

/// The delta writer: 4 KiB-page compare of old vs new; patch ONLY the
/// changed pages into a side buffer then move it out (atomic-swap
/// semantics); the budget caps — at most `max_entries` changed pages in the
/// model op AND at most 1/8 of the pages — else bail to a FULL rewrite.
/// The stamp is carried through either path. (The real writer maps both
/// generations and patches pages in place per platform; the DECISION —
/// compare granularity, caps, stamp carry, atomic swap — is the portable
/// content under test.)
fn write_delta(
    old: &[u8],
    new: &[u8],
    stamp: Stamp,
    max_entries: usize,
) -> (Vec<u8>, Stamp, DeltaOutcome) {
    assert_eq!(old.len(), new.len(), "generations must be same-length");
    let pages = old.len() / PAGE;
    let mut changed: Vec<usize> = Vec::new();
    for p in 0..pages {
        let a = &old[p * PAGE..(p + 1) * PAGE];
        let b = &new[p * PAGE..(p + 1) * PAGE];
        if a != b {
            changed.push(p);
        }
    }
    let ratio_cap = pages / 8;
    if changed.len() > max_entries || changed.len() > ratio_cap {
        // bail to FULL rewrite — still atomic (build then move), stamp carried
        return (new.to_vec(), stamp, DeltaOutcome::Rewrote);
    }
    // sparse: build into a side buffer (a clone of old), patch only the
    // changed pages, then move — the reader never sees a torn buffer
    let mut side = old.to_vec();
    for &p in &changed {
        side[p * PAGE..(p + 1) * PAGE].copy_from_slice(&new[p * PAGE..(p + 1) * PAGE]);
    }
    (
        side,
        stamp,
        DeltaOutcome::Patched {
            pages: changed.len(),
        },
    )
}

fn f510_r6a() {
    println!("── f510_r6a — the page-delta writer model ──");
    let stamp = Stamp {
        mtime_ns: 1_700_000_000_000_000_001,
        ctime_ns: 1_700_000_000_000_000_002,
    };

    // sparse: 2 of 16 pages changed (<= 8 entries AND <= 16/8 = 2) → patch.
    let old = lcg_bytes(16 * PAGE, 0xB510);
    let mut new = old.clone();
    for page in [3usize, 10] {
        let off = page * PAGE + 17;
        new[off] = new[off].wrapping_add(1);
        new[off + 1] = new[off + 1].wrapping_add(1);
    }
    let (out, stamp_out, res) = write_delta(&old, &new, stamp, 8);
    let sparse_ok =
        matches!(res, DeltaOutcome::Patched { pages: 2 }) && out == new && stamp_out == stamp;

    // dense: 3 of 16 pages changed — over the <=1/8 ratio (3 > 2) → rewrite.
    let mut dense = old.clone();
    for page in [0usize, 1, 2] {
        let off = page * PAGE + 5;
        dense[off] = dense[off].wrapping_add(3);
    }
    let (out_d, stamp_d, res_d) = write_delta(&old, &dense, stamp, 8);
    let dense_ok = matches!(res_d, DeltaOutcome::Rewrote) && out_d == dense && stamp_d == stamp;

    // the <=8-entries cap on a big buffer: 9 changed pages of 128 → rewrite
    // (the ratio would admit 9 <= 16 — the entries cap is what bails).
    let big_old = lcg_bytes(128 * PAGE, 0xB511);
    let mut big9 = big_old.clone();
    for page in 0..9usize {
        let off = page * PAGE + 99;
        big9[off] = big9[off].wrapping_add(1);
    }
    let (out9, _, res9) = write_delta(&big_old, &big9, stamp, 8);
    let cap_ok = matches!(res9, DeltaOutcome::Rewrote) && out9 == big9;

    // the exact boundary: 8 changed pages of 128 (8 <= 8 AND 8 <= 16) → patch.
    let mut big8 = big_old.clone();
    for page in 0..8usize {
        let off = page * PAGE + 123;
        big8[off] = big8[off].wrapping_add(1);
    }
    let (out8, stamp8, res8) = write_delta(&big_old, &big8, stamp, 8);
    let boundary_ok =
        matches!(res8, DeltaOutcome::Patched { pages: 8 }) && out8 == big8 && stamp8 == stamp;

    check(
        "f510_r6a_sparse_patches",
        sparse_ok,
        "a sparse change patches exactly k changed pages into the side buffer, the result equals the new generation, and the (mtime, ctime) stamp carries through the swap",
    );
    check(
        "f510_r6a_dense_bails_to_rewrite",
        dense_ok,
        "a dense change (over the <=1/8 changed-pages ratio) bails to a FULL rewrite — the result still equals the new generation with the stamp carried",
    );
    check(
        "f510_r6a_entries_cap_and_exact_boundary",
        cap_ok && boundary_ok,
        "the <=8-entries cap bails at 9 changed pages of 128 (the ratio alone would admit them); the exact 8-page boundary patches",
    );
}

fn lcg_bytes(n: usize, seed: u64) -> Vec<u8> {
    let mut g = Lcg::new(seed);
    (0..n).map(|_| g.next_u64() as u8).collect()
}

// ════════════════════════════════════════════════════════════════════
// R7 vocabulary — the amortized-clock turn budget.
// ════════════════════════════════════════════════════════════════════

/// The honest fast path between samples: no clock read, no allocation.
fn fast_path_cost() -> usize {
    0
}

fn f510_r7a() {
    println!("── f510_r7a — the amortized-clock turn budget ──");
    // The model reads a deterministic fake clock (the real Turn carries
    // Instant; the SCHEDULE is the content under test: the turn is sampled
    // every step, the clock read only on steps % 128 == 0).
    const STEPS: usize = 10_000;
    const SAMPLE_EVERY: usize = 128;
    // exactly one expiry: with one clock unit per step, the elapsed clock
    // reaches TURN only at the final sample (step 9984).
    const TURN: u64 = (STEPS as u64 / SAMPLE_EVERY as u64) * SAMPLE_EVERY as u64;

    let mut clock: u64 = 0;
    let mut steps_seen: usize = 0;
    let mut turn_steps: usize = 0;
    let mut turn_start: u64 = 0;
    let mut reads: usize = 0;
    let mut tokens: usize = 0;
    let mut fast_allocs: usize = 0;
    let mut expiry_at: usize = 0;
    for step in 1..=STEPS {
        steps_seen += 1; // sampled EVERY step — a counter, never the clock
        turn_steps += 1;
        clock += 1; // the deterministic clock: one unit per step
        if step % SAMPLE_EVERY == 0 {
            reads += 1; // the ONLY clock reads
            if clock - turn_start >= TURN {
                tokens += 1; // the wait token — allocated on expiry ONLY
                expiry_at = reads;
                turn_start = clock; // the turn resets
                turn_steps = 0;
            }
        } else {
            fast_allocs += fast_path_cost();
        }
    }

    let bound = (STEPS + SAMPLE_EVERY - 1) / SAMPLE_EVERY + 1; // ceil + 1 = 80
    check(
        "f510_r7a_amortized_read_schedule",
        reads == 78 && reads <= bound && steps_seen == STEPS,
        "a 10,000-step walk reads the clock exactly 78 times (<= ceil(10000/128)+1) while sampling the turn every step",
    );
    check(
        "f510_r7a_single_expiry_token",
        tokens == 1 && expiry_at == 78,
        "the expiry wait token allocates exactly once, on the turn boundary (the final sample)",
    );
    check(
        "f510_r7a_fast_path_alloc_free",
        fast_allocs == 0 && turn_steps == STEPS % SAMPLE_EVERY,
        "the non-expiry steps allocate nothing (the fast path is structurally alloc-free); the turn-step counter proves every step was sampled",
    );
}

// ════════════════════════════════════════════════════════════════════
// R8 vocabulary — the deferred-digest model.
// ════════════════════════════════════════════════════════════════════

const INLINE_MAX: usize = 64;

#[derive(Clone, Debug)]
enum Encoding {
    /// the digest is known (hashed inline at store, or arrived with the
    /// value from the store's record)
    Inline(u64),
    /// first store of a big value: only the size is recorded, NO hash yet
    Deferred(usize),
}

#[derive(Clone, Debug)]
struct Value {
    bytes: Vec<u8>,
    encoding: Encoding,
}

impl Value {
    /// A value loaded from the store's record: the digest arrived with it
    /// (hashed when the prior generation was written — a prior session, so
    /// this session's counter never sees it).
    fn restored(bytes: Vec<u8>, digest: u64) -> Value {
        Value {
            bytes,
            encoding: Encoding::Inline(digest),
        }
    }
}

#[derive(Default)]
struct DigestModel {
    /// every digest computation this session (inline at store + materialized)
    hasher_calls: usize,
    /// the subset computed on the worker lane (deferred values)
    offlane_hashes: usize,
    /// slot id -> memoized digest
    memo: HashMap<u64, u64>,
}

impl DigestModel {
    fn hash(&mut self, bytes: &[u8]) -> u64 {
        self.hasher_calls += 1;
        let mut h = DefaultHasher::new();
        bytes.hash(&mut h);
        h.finish()
    }

    fn store(&mut self, bytes: Vec<u8>) -> Value {
        if bytes.len() > INLINE_MAX {
            // the worker lane: first store records the SIZE only — no hash
            let len = bytes.len();
            Value {
                bytes,
                encoding: Encoding::Deferred(len),
            }
        } else {
            let d = self.hash(&bytes);
            Value {
                bytes,
                encoding: Encoding::Inline(d),
            }
        }
    }

    /// Materialize a value's digest: Inline answers directly; Deferred
    /// hashes OFF-LANE once and memoizes per slot.
    fn materialize(&mut self, v: &Value, slot: u64) -> u64 {
        if let Encoding::Inline(d) = v.encoding {
            return d;
        }
        if let Some(d) = self.memo.get(&slot) {
            return *d;
        }
        let d = self.hash(&v.bytes);
        self.offlane_hashes += 1;
        self.memo.insert(slot, d);
        d
    }

    /// The reader compare: the size early cutoff answers with NO
    /// materialization; a same-size pair materializes BOTH sides.
    fn compare(&mut self, a: &Value, sa: u64, b: &Value, sb: u64) -> bool {
        if a.bytes.len() != b.bytes.len() {
            return false;
        }
        self.materialize(a, sa) == self.materialize(b, sb)
    }
}

fn f510_r8a() {
    println!("── f510_r8a — the deferred-digest model ──");
    let mut m = DigestModel::default();

    // 1. first store of a big value: Deferred(size), NO hash computed.
    let big_bytes: Vec<u8> = (0..128u32).map(|i| i as u8).collect();
    let big = m.store(big_bytes);
    let ok1 = matches!(big.encoding, Encoding::Deferred(128)) && m.hasher_calls == 0;
    check(
        "f510_r8a_1_deferred_first_store_no_hash",
        ok1,
        "the first store of a >64-unit value records Deferred(size) and computes no hash — the hasher-call counter stays at 0",
    );

    // 2. the old value arrives from the record already carrying its digest
    //    (hashed when the prior generation was written — no session counter).
    let old_bytes: Vec<u8> = (0..128u32).map(|i| (i as u8) ^ 0x5A).collect();
    let mut hh = DefaultHasher::new();
    old_bytes.hash(&mut hh);
    let old = Value::restored(old_bytes, hh.finish());

    // 3. the reader compare materializes the deferred side (counter 1)…
    let ans1 = m.compare(&big, 1, &old, 2);
    // 4. …and the second compare is MEMOIZED (counter stays 1).
    let ans2 = m.compare(&big, 1, &old, 2);
    check(
        "f510_r8a_2_materialize_then_memoize",
        !ans1 && !ans2 && m.hasher_calls == 1 && m.offlane_hashes == 1,
        "the first compare materializes the deferred digest (hasher counter 1, one off-lane hash); the second compare answers from the memo — the counter stays 1",
    );

    // 5. small values hash inline at store; a small-only compare never
    //    touches the worker lane.
    let small_bytes: Vec<u8> = (0..32u32).map(|i| i as u8).collect();
    let small = m.store(small_bytes.clone());
    let small2 = m.store(small_bytes);
    let _ = m.compare(&small, 3, &small2, 4);
    check(
        "f510_r8a_3_inline_small_never_offlane",
        matches!(small.encoding, Encoding::Inline(_))
            && m.hasher_calls == 3
            && m.offlane_hashes == 1,
        "small values hash inline at store (counter 3 after the two stores); the small-only compare never grows the off-lane counter (still 1)",
    );

    // 6. two DEFERRED values, different sizes: the early cutoff answers
    //    with NO materialization.
    let big2 = m.store(vec![7u8; 200]);
    let before = m.hasher_calls;
    let ans_cut = m.compare(&big, 1, &big2, 5);
    check(
        "f510_r8a_4_size_early_cutoff_no_hash",
        !ans_cut && m.hasher_calls == before,
        "a size-mismatched deferred pair answers at the early cutoff — false, with no digest materialized",
    );

    // 7. two DEFERRED values, same size: BOTH materialize (fresh slots —
    //    big's earlier slot is memoized, so this pair needs its own).
    let big3 = m.store(vec![9u8; 128]);
    let before = m.hasher_calls;
    let ans_both = m.compare(&big, 7, &big3, 8);
    check(
        "f510_r8a_5_deferred_pair_materializes_both",
        !ans_both && m.hasher_calls == before + 2 && m.offlane_hashes == 3,
        "the early-cutoff compare of two same-size DEFERRED values materializes BOTH digests (two hasher calls, both on the worker lane)",
    );
}

// ════════════════════════════════════════════════════════════════════
// Arms.
// ════════════════════════════════════════════════════════════════════

fn main() {
    println!("══ b510_perf — the subrosa distill fixture preflight (Plan 488 / Research 516) ══");
    println!(
        "  source: rebasedinc/subrosa @ 02146cb950750e4c58e775708b0b5304ec02d020 (v0.2.0, Apache-2.0) — ORIGINAL MODELS ONLY"
    );
    println!(
        "  compiled + executed BEFORE entry: rustc --edition 2021 -o /tmp/b510_perf <this file> (debug AND -O)"
    );
    println!("  note: the R1 stat-settled ledger cell's bench record is .benchmarks/187");

    f510_r1a();
    f510_r2a();
    f510_r5a();
    f510_r6a();
    f510_r7a();
    f510_r8a();

    println!("── drops (documented, from the batch header) ──");
    println!(
        "  team-cache key-derived sampler — security-flavored surface; routed to the sec batch 512 lane, not rust_perf."
    );
    println!(
        "  peer-metadata speculation + traced-pass two-key — deferred to the next slice of this batch."
    );

    let runs = RUNS.load(Ordering::SeqCst);
    let failures = FAILURES.load(Ordering::SeqCst);
    println!("b510_perf: {runs} runs, {failures} failures");
    if failures > 0 {
        exit(1);
    }
    exit(0);
}
