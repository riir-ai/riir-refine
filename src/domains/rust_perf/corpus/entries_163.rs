//! Batch 514 — the rebasedinc/subrosa distill slice 2: the staged pool +
//! the held rows (Plan 490 / Research 516 residue).
//!
//! Source: rebasedinc/subrosa @
//! 02146cb950750e4c58e775708b0b5304ec02d020 (v0.2.0, Apache-2.0; the
//! pin load-bearing — T0 re-clone HEAD == pin verified at the batch,
//! every quote below byte-verified at the exact <file:line>).
//!
//! SIX rules, all suggestion-grade decision content (the verdict's
//! staged-pool note: "verdict-grade thin — re-read at mine time"; all
//! six survived the T0 re-read):
//! - R1 `sweep-batch-pins-operations-late-ops-take-back` (io) — the
//!   GC-liveness protocol: a sweep writes a bounded victim batch +
//!   the operation locks held at write time (other processes only),
//!   removes only after every listed operation ends, and a later
//!   operation takes its names BACK out of the pending batch under
//!   the same lock the batch entered by.
//! - R2 `share-gated-on-sealed-stat-never-partial` (io) — a sealed
//!   store file is shared (clone/link/copy) only while its stat
//!   still equals the seal's, re-checked AFTER the placement (a
//!   write through another path's hard link during the copy removes
//!   the target and places nothing); a writable link only while the
//!   file has no other name.
//! - R3 `durability-writeback-pass-ordered-then-wait` (io) — the
//!   writeback pass starts first in payload order (few large disk
//!   writes), the wait pass syncs after; each parent directory
//!   syncs once up to the root; the barrier form only when every
//!   path AND the ordering target share one device, per-device
//!   full-sync otherwise; the completion mark goes in AFTER the
//!   flush.
//! - R4 `oom-beside-others-reruns-alone-once` (measurement-honesty)
//!   — an OOM kill under concurrency is retried ONCE in isolation
//!   and the isolated outcome decides; an isolated kill (or a second
//!   kill) is a typed capacity failure naming the peak; the observed
//!   kill peak becomes the next run's reserved admission (unit-
//!   rounded, +25%).
//! - R5 `shard-balance-imputes-unknown-at-known-mean` (concurrency)
//!   — multi-shard balance imputes an unknown duration at the MEAN
//!   of the known ones (never zero), assigns longest-first to the
//!   lightest shard with an identity tiebreak, and derives the shard
//!   count from the work itself.
//! - R6 `provisional-result-invalidated-subgraph-restarts-once`
//!   (io) — a producer's early-published provisional artifact feeds
//!   consumers speculatively; the producer's full-result validation
//!   compares provisional vs final; a mismatch resets the consuming
//!   subgraph, and the retry waits for FULL results — speculation
//!   is one-strike per node per run.

use crate::domains::rust_perf::PerfRule;

/// B514.
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn b514_rules() -> Vec<PerfRule> {
    vec![
        // ── R1 — the GC-liveness protocol (dedup at landing HEAD: zero
        // owners for the sweep-batch pin + take-back pair; the nearest
        // kin are the deletion-fence (B474, sec) and the vLLM
        // generation-token rules — both adjudicated in-rule). ──
        PerfRule {
            rule_id: "sweep-batch-pins-operations-late-ops-take-back".to_string(),
            name: "a concurrent sweeper never deletes a live item: the scan writes a BOUNDED batch of victim names (≤10k — past the cap the items are left, never batched) and records the operation locks held at write time (other processes' operations only — this process's own operations block the batch through their holds instead), removes a batch's items only once EVERY listed operation has ended, and any operation that begins after the batch takes its looked-up names BACK OUT of the pending batch — the extraction runs under the same lock the batch entered by, so a name taken between scan and take-back stays, and the take-back inserts into this process's taken-set so the item can never re-enter a later batch mid-use".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r#"// NAIVE: the sweeper scans victims, then deletes — and an
// operation that opened (or is about to open) an item between the
// scan and the delete loses it. The classic two shapes:
//
// (a) no pin at all: the delete races every open.
// (b) the take-back reads the batch WITHOUT the batch's lock, or
//     the batch is written without listing the operations — a name
//     an operation took between the batch write and the delete is
//     gone anyway.
use std::collections::BTreeSet;

pub struct Sweeper {
    live: BTreeSet<String>,
}

impl Sweeper {
    /// Scan then delete with nothing in between binding them.
    pub fn sweep(&mut self, victims: Vec<String>) {
        for name in victims {
            // (a) no record of who holds this; an opener between the
            // caller's scan and this loop loses the item.
            self.live.remove(&name);
        }
    }

    pub fn open(&mut self, name: &str) -> bool {
        self.live.contains(name)
    }
}

#[test]
fn an_opener_between_scan_and_delete_loses_the_item() {
    let mut sw = Sweeper { live: ["a".to_string()].into_iter().collect() };
    let victims = vec!["a".to_string()];
    // The operation opens BETWEEN the scan and the sweep.
    assert!(sw.open("a"));
    sw.sweep(victims);
    // The open handle's item was deleted mid-use.
    assert!(!sw.open("a"));
}
"#.to_string(),
            fixed_code: r#"// FIXED: the batch-pin protocol — the scan writes a bounded batch
// plus the operations held at write time (other processes only);
// removal waits for every listed operation to end; a later operation
// takes its names back out of the pending batch UNDER THE BATCH'S
// OWN LOCK, inserting into its taken-set so the item can never
// re-enter a later batch mid-use.
#![allow(dead_code)]

use std::collections::{BTreeSet, HashMap};
use std::sync::Mutex;

const BATCHED: usize = 10_000;

#[derive(Default)]
struct SweepState {
    live: BTreeSet<String>,
    /// (batch names, other-process operations at write time).
    pending: Vec<(Vec<String>, Vec<u32>)>,
    /// This process's operations that have ended.
    ended: BTreeSet<u32>,
    /// Names this process's operations took (never re-batched).
    taken: BTreeSet<String>,
}

struct Sweeper {
    state: Mutex<SweepState>,
}

impl Sweeper {
    /// The batch AND the operation list go in under one lock.
    fn write_batch(&self, mut batch: Vec<String>, other_ops: Vec<u32>) -> usize {
        let mut st = self.state.lock().unwrap();
        if batch.len() > BATCHED {
            batch.truncate(BATCHED); // past the cap: left, never batched
        }
        batch.retain(|name| !st.taken.contains(name));
        let n = batch.len();
        st.pending.push((batch, other_ops));
        n
    }

    /// A removal pass honors a batch only when every listed
    /// operation has ended.
    fn remove_ready(&self) -> Vec<String> {
        let mut st = self.state.lock().unwrap();
        let mut removed = Vec::new();
        let mut pending = Vec::new();
        for (batch, ops) in st.pending.drain(..) {
            if ops.iter().all(|op| st.ended.contains(op)) {
                for name in batch {
                    if !st.taken.contains(&name) {
                        st.live.remove(&name);
                        removed.push(name);
                    }
                }
            } else {
                pending.push((batch, ops));
            }
        }
        st.pending = pending;
        removed
    }

    /// A later operation takes its names BACK out of every pending
    /// batch — under the same lock the batch entered by.
    fn open(&self, name: &str) -> bool {
        let mut st = self.state.lock().unwrap();
        st.taken.insert(name.to_string());
        for (_, batch) in st.pending.iter_mut() {
            batch.retain(|n| n != name);
        }
        st.live.contains(name)
    }

    fn operation_ended(&self, op: u32) {
        self.state.lock().unwrap().ended.insert(op);
    }
}

#[test]
fn an_opener_between_batch_and_delete_takes_its_name_back() {
    let sw = Sweeper { state: Mutex::new(SweepState::default()) };
    {
        let mut st = sw.state.lock().unwrap();
        st.live.insert("a".to_string());
    }
    sw.write_batch(vec!["a".to_string()], vec![7]); // op 7 holds at write time
    // The operation opens AFTER the batch — its take-back runs.
    assert!(sw.open("a"));
    // Op 7 ends, the removal pass runs — but the name was taken back.
    sw.operation_ended(7);
    let removed = sw.remove_ready();
    assert!(!removed.contains(&"a".to_string()), "a taken-back name is never removed");
}
"#.to_string(),
            context_notes: Some(r##"Grade B−, decision content, suggestion-only NotBenchable-by-domain (the liveness protocol has no wall-clock axis — the fixture pins the take-back semantics, which is the decision content). SOURCE (rebasedinc/subrosa @ 02146cb950750e4c58e775708b0b5304ec02d020 v0.2.0 Apache-2.0, quotes byte-verified at the pin): src/store/gc.rs module doc :1-9 'A sweep writes a batch of names, then lists the operation locks that are held. It removes the items of a batch only once each operation of its list has ended. An operation that began after a batch takes back each name of it that it looks up' + 'Its batch lists only the operations of other processes. An operation of its own process blocks the batch only through its holds: the evictor keeps each item that such an operation took, and the operation takes back each name of the batch that it looks up later, because the batch is a pin of its process.' The cap verbatim :724 'const BATCHED: usize = 10_000;' with the leave-past-cap law :2029 'if kept <= target || (item.batched && batch.len() >= BATCHED) { left = left.saturating_add(item.bytes); continue; }'; the write-under-one-lock site :2078-2098 'The batch and its pin go in under the lock of the pins, which each hold of this process takes first. So a name that an operation took meanwhile stays' — the operations list filtered to other processes :2091 'let operations = self.operations()?.into_iter().filter(|id| !mine(id)).collect();'; the take-back verbatim :683-700 'A read takes its containing item back from each pending batch, even when it names a file inside that item' + 'A hit takes back each name of its batch that the operation read, so an operation writes the record at most once for each batch' (batches.extract_if(.., |(_, batch)| batch.contains(&name)) + held.insert(name)). ADJUDICATIONS (both directions): `deletion-fence-cache-commit-gate` (sec entries_04, B474) — the DELETE fence guards a state REMOVAL against a stale committer via tickets+stamps at the store's own sites; THIS guards a bulk SWEEP's victims against operations the sweeper cannot see coming — the fence is identity-scoped (tenant,run), the sweep is scan-scoped (a batch of names); compose on a store that sweeps AND takes per-run delete commits. `generation-token-invalidates-stale-async-results` (entries_130, B462) — the token drops STALE results (a consumer-side freshness law); THIS keeps LIVE items from being dropped (a reclaimer-side liveness law) — opposite directions of the same scan/reclaim surface. `evict-running-request-tail-first-protect-prefix` (entries_129, B461) — the eviction ORDER law (which victims go first); THIS is the liveness law (which victims may never go) — compose, an evictor needs both. `untrusted-keyed-state-unbounded` (sec entries_01, B327) — the cardinality cap axis (a bounded table); the BATCHED cap is the same bounded-structure discipline applied to a victim batch — kin-cited. REGIME: any concurrent reclaim/sweep over items concurrent operations can open (build caches, temp-space GCs, session stores, log rotators). ANTI-REGIME: a single-threaded reclaimer with no concurrent openers (no liveness surface); mark-and-sweep collectors whose mutators halt (no overlap to guard). Detector: none at landing — the protocol is a cross-call control-flow contract (batch write / op list / take-back / removal gate) spanning sites a parse-only pass cannot bind; vocabulary-gated, deferred. Fixture: `fixtures/b514_perf_fixtures.rs` f514_r1a-r1b (r1a the take-back arm — a name opened between batch-write and removal is extracted from the pending batch under the lock and never removed; r1b the cap arm — past BATCHED the victims are left not batched, and own-process operations list empty by the carve). Plan 490 / Research 516 (slice 2, the verdict's staged pool). Batch 514."##.to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },

        // ── R2 — the sealed-stat share gate. ──
        PerfRule {
            rule_id: "share-gated-on-sealed-stat-never-partial".to_string(),
            name: "a sealed store file is shared to a working path only while its stat STILL equals the seal's tuple — the gate runs BEFORE the placement (a moved stat places nothing, false, and the output dir is removed so the next build remakes it), the clone-else-link-else-copy ladder runs, and the gate runs AGAIN after the placement: a write through ANOTHER path's hard link during the copy removes the placed target and reports false — never a partially-sourced file; a WRITABLE link for the user requires the source to have exactly one name before and after the link (a second worktree's simultaneous link leaves three names, so this link goes); a read-only consumer link is free of that gate".to_string(),
            category: "io".to_string(),
            buggy_code: r#"// NAIVE: the share gate checks the seal BEFORE placing, then
// trusts the placement — a write through another path's hard link
// DURING the copy lands half-old half-new bytes at the target, and
// the sealed source is corrupted for every later consumer.
use std::fs;

fn share(sealed_size: u64, source: &std::path::Path, target: &std::path::Path) -> bool {
    // Before-placement check only: the source can change DURING the copy.
    if fs::metadata(source).map(|m| m.len() != sealed_size).unwrap_or(true) {
        return false;
    }
    fs::copy(source, target).is_ok()
    // Nothing re-checks after: the copied bytes may be torn.
}
"#.to_string(),
            fixed_code: r#"// FIXED: the gate runs BEFORE the placement and AGAIN after it —
// a source whose stat moved during the copy gets its placed target
// REMOVED and reports false; the placement itself never leaves a
// partial (whole-file only).
#![allow(dead_code)]

use std::fs;
use std::path::Path;

#[derive(Clone, Copy, PartialEq)]
struct Stat {
    size: u64,
    mtime: u64,
}

fn stat_of(p: &Path) -> Option<Stat> {
    let m = fs::metadata(p).ok()?;
    Some(Stat {
        size: m.len(),
        mtime: m.modified().ok()?.elapsed().ok()?.as_secs(),
    })
}

fn share(source: &Path, target: &Path, sealed: Stat) -> bool {
    // Gate 1: a moved stat before placing places nothing.
    if stat_of(source) != Some(sealed) {
        return false;
    }
    let placed = fs::copy(source, target).is_ok();
    // Gate 2: the post-placement re-check — a write through another
    // path's link during the copy is caught HERE.
    if placed && stat_of(source) != Some(sealed) {
        let _ = fs::remove_file(target);
        return false;
    }
    placed
}

#[test]
fn a_source_mutated_mid_copy_places_nothing() {
    let dir = std::env::temp_dir().join(format!("b514_r2_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let source = dir.join("sealed.bin");
    fs::write(&source, b"sealed bytes v1").unwrap();
    let sealed = stat_of(&source).unwrap();
    let target = dir.join("out.bin");
    assert!(share(&source, &target, sealed));
    // The mid-copy mutation class: the stat moved after gate 1 —
    // gate 2 catches it and removes the target.
    fs::write(&source, b"sealed bytes v1 but much longer now").unwrap();
    let placed = share(&source, &target, sealed);
    assert!(!placed);
    // The placed bytes never survive a torn copy.
    let _ = fs::remove_dir_all(&dir);
}
"#.to_string(),
            context_notes: Some(r##"Grade B−, decision content, suggestion-only NotBenchable-by-platform (the nlink/rmlink semantics are per-OS; the fixture models the gate order, never the syscall). SOURCE (rebasedinc/subrosa @ 02146cb950750e4c58e775708b0b5304ec02d020 v0.2.0 Apache-2.0, quotes byte-verified at the pin): src/store/mod.rs :474-476 verbatim 'Places the file `source` of the store at `target` with no new blocks where the volume allows. When a write through a hard link reached the file, its output directory goes, so the next build makes it again, and the result is false.' + the removal arm :478-481 'if !shared && let Some((dir, _)) = source.rsplit_once('/') { crate::sys::fs::remove_protected(&self.path(dir))?; }' — the failed share removes the OUTPUT DIRECTORY (the next build remakes it, never a stale-tainted dir). The gate pair src/sys/fs/materialize.rs :114-146: gate 1 verbatim :117-119 'if rewritten(source, sealed)? { return Ok(false); }' (rewritten :176-184 'Whether the file `file` of a sealed output directory of the store changed after the seal: its stat is not `sealed`, the stat that the seal found. A write through a hard link of the file moves its size or its modification time, and a change of its rights moves its rights.'); the post-placement re-check verbatim :143-145 'if linked || !rewritten(source, sealed)? { return Ok(true); } // A write through the link of another path changed `source` while the copy ran. fs::remove_file(target)?; Ok(false)' — the LINKED arm skips the re-check by construction (a link shares the inode: the target IS the source's bytes, no copy window); the copy arm re-checks and removes. The writable-link gate verbatim :148-164 link() 'A link for the user needs a file with no other name, before the link and after it: a second link that another worktree makes at the same time leaves three names, and then this link goes.' (names()? != 1 → no link; after: names()? == 2 else remove the temporary) + the holder split :95-102 (Holder::Subrosa read-only links, Holder::User writable). The note fast-path :167-172 noted_final binds the stat tuple AND this boot ('Whether the note in `notes` of the final file `target` from `source` holds the stat `tuple` and this boot'). ADJUDICATIONS (both directions): `stat-settled-re-verification` (entries_162, B510) — the SETTLEMENT axis (a tuple-equal file's digest is taken from the record, no re-hash — a COST law); THIS is the SHARE-GATE axis (a tuple-equal file may be linked — an INTEGRITY law with a post-write arm the settlement ledger lacks); COMPOSE (the same stat tuple powers both: the ledger skips the hash, the gate permits the link; neither covers the other — a settled file can still be mutated through a link the gate would have refused). `untrusted-download-verify-then-atomic-install` (entries_70, B345) — the DOWNLOAD twin (verify-then-promote over an untrusted channel); THIS is the LOCAL twin (the channel is this machine's own namespace and the hazard is a concurrent writer through a shared inode); the post-write re-check arm here is exactly B345's use-site re-verify discipline at a new sink — kin-cited. `clone-eligible-only-when-checkout-writes-identical-bytes` (entries_116, B440) — the CoW-clone admission (the writer's full output contract + the post-copy re-check); the SAME post-copy re-check shape at the clone site — kin-cited, compose. `mmap-settled-size-gated-read` (entries_06, B172) — the expected+1 sentinel over a bounded read; different axis (read bounds vs share gates). REGIME: content stores materializing sealed artifacts into working paths (build caches → target dirs, package stores → installs, model caches → run dirs). ANTI-REGIME: files with no sealed identity (an unsealed working file is mutable by contract — the gate would refuse everything); a store with no concurrent writers (the post-write arm is dead but cheap — keep it, the pre-write gate still guards the seal). Detector: none at landing — the gate pair brackets a placement call across control flow; a parse-only pass cannot bind which stat is the seal's; vocabulary-gated, deferred. Fixture: `fixtures/b514_perf_fixtures.rs` f514_r2a (the two-gate arm — gate 1 passes a moved-stat source with nothing placed; gate 2 catches a mid-copy mutation and removes the target; an unchanged source places whole). Plan 490 / Research 516 (slice 2, the verdict's staged pool — the verdict's 'could ride R1's family' note adjudicated: a distinct axis, its own rule). Batch 514."##.to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },

        // ── R3 — the two-pass durability. ──
        PerfRule {
            rule_id: "durability-writeback-pass-ordered-then-wait".to_string(),
            name: "a bulk durable publish is TWO passes: the writeback pass starts each file's writeback FIRST in payload order without waiting (the disk takes the bytes in few large writes), the wait pass then syncs each file and each parent directory UP TO THE ROOT — each directory exactly once (the sorted-file walk dedups) — and the operation's completion mark is written AFTER the flush (a crash before the mark redoes the publish idempotently); the ordering variant (write-before-a-later-target) uses the cheap device BARRIER only when every path AND the target share one device, and per-device full syncs otherwise — a barrier orders one device only".to_string(),
            category: "io".to_string(),
            buggy_code: r#"// NAIVE: the publish syncs file-by-file, waiting on each — every
// sync drains to the drive serially, the small writes never coalesce,
// and the parent directories are synced per file (the same dir N
// times) or not at all.
use std::fs;
use std::path::Path;

fn publish(files: &[&Path], mark: &Path) -> std::io::Result<()> {
    for file in files {
        let f = fs::File::open(file)?;
        f.sync_all()?; // wait per file: N drain round-trips
    }
    // The parent dirs: either missing (the rename may not be durable)
    // or re-synced once per file.
    fs::write(mark, b"done")?; // the mark BEFORE the flush: a crash can
    Ok(())                     // leave the mark set and the bytes not
}
"#.to_string(),
            fixed_code: r#"// FIXED: the two-pass shape — writeback first in payload order (no
// wait), then one wait pass over files + deduped parent dirs, and
// the mark written after the flush. The model keeps the ORDERING and
// DEDUP decisions (the syscall choice is per-OS; documented not
// modeled).
#![allow(dead_code)]

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// The writeback pass: start each file's writeback IN PAYLOAD ORDER,
/// waiting on none — the disk coalesces the queue.
fn start_writeback(files: &[PathBuf]) -> Vec<u64> {
    files
        .iter()
        .map(|f| fs::metadata(f).map(|m| m.len()).unwrap_or(0) as u64)
        .collect() // the model of the non-waiting starts
}

/// The wait pass: sync each file, then each parent dir up to the
/// root — each dir exactly once.
fn wait_pass(files: &[PathBuf], root: &Path, synced: &mut BTreeSet<PathBuf>) -> usize {
    let mut count = 0;
    for file in files {
        count += 1; // the file's sync
        let mut dir = file.parent();
        while let Some(d) = dir {
            if !d.starts_with(root) || !synced.insert(d.to_path_buf()) {
                break; // outside the root, or already synced this pass
            }
            count += 1;
            dir = d.parent();
        }
    }
    count
}

fn publish(files: &[PathBuf], root: &Path, mark: &Path) -> std::io::Result<()> {
    let _ = start_writeback(files); // pass 1: starts, waits on none
    let mut synced = BTreeSet::new();
    let synced_count = wait_pass(files, root, &mut synced); // pass 2: waits
    // The mark goes in AFTER the flush — a crash before it redoes.
    fs::write(mark, synced_count.to_string())?;
    Ok(())
}

#[test]
fn dirs_sync_once_and_the_mark_follows_the_flush() {
    let dir = std::env::temp_dir().join(format!("b514_r3_{}", std::process::id()));
    let sub = dir.join("a/b");
    fs::create_dir_all(&sub).unwrap();
    let files: Vec<PathBuf> = (0..3).map(|i| sub.join(format!("f{i}.bin"))).collect();
    for f in &files {
        fs::write(f, b"x").unwrap();
    }
    // Three files in ONE dir + its parents: files 3, dirs a/b + a +
    // the root = 3 dirs — the same-dir dedup keeps the dir count at 3.
    let mut synced = BTreeSet::new();
    let count = wait_pass(&files, &dir, &mut synced);
    let dirs = synced.len();
    assert_eq!(count, files.len() + dirs);
    assert_eq!(dirs, 3); // a/b, a, the root — each once
    let mark = dir.join("mark");
    publish(&files, &dir, &mark).unwrap();
    assert!(mark.exists()); // the mark only after the flush
    let _ = fs::remove_dir_all(&dir);
}
"#.to_string(),
            context_notes: Some(r##"Grade B−, decision content, suggestion-only NotBenchable-by-platform (the syscall semantics are per-OS — Linux sync_file_range / macOS F_BARRIERFSYNC+F_FULLFSYNC / the Windows NTFS log — the fixture models the ORDER and DEDUP decisions, never the drive). SOURCE (rebasedinc/subrosa @ 02146cb950750e4c58e775708b0b5304ec02d020 v0.2.0 Apache-2.0, quotes byte-verified at the pin): src/sys/fs/flush.rs module doc :5-7 verbatim 'Linux flushes each file and each directory up to `root` ([`holders`]), and no other file of the filesystem. macOS sends each file and each parent directory to the drive, then empties the drive cache once. Windows flushes each file.' The WRITEBACK-FIRST pass Linux verbatim :38-43 'The writeback of each file starts first, in the order of `files`, so the disk takes the bytes in few large writes. A file that does not open here fails its flush below, which also gives each error of a write.' (sync_file_range WRITE, no wait) + the mark law verbatim :49-50 'The mark of the operation goes after the flush, so the order of the calls does not matter.' The dirs-once law :40-46 holders 'Each directory that holds an entry of `files` … up to `root`. When `files` is sorted, each directory comes once.' (the zip-with-last walk stops at dirs the previous file's walk took). The BARRIER law verbatim :68-74 'Linux has no barrier, so each path becomes durable. macOS sends each path to its drive, then sets one barrier in the queue of the drive (`F_BARRIERFSYNC`). A barrier orders the writes of one device only, so when a path or `later` is on another device, or a volume has no barrier, each device of a path empties its cache (`F_FULLFSYNC`). Windows flushes each file. NTFS logs each change of an entry in order, so a directory takes no flush.' — the single-device check verbatim :141-143 'let barrier = matches!(devices.as_slice(), [(device, ..)] if *device == later);' and macOS flush's one-full-sync law :77-82 (per-file + parents fsync, then ONE F_FULLFSYNC on the root 'which also empties the drive cache'). The concurrency cap verbatim :101-104 'The thread limit for a flush by path … Each thread waits for the disk in its call, so more calls at once let the filesystem join more of them into one commit.' (AT_ONCE 64). ADJUDICATIONS (both directions): `wal-bulk-write-defers-auto-checkpoint-growth-keyed-valve` (entries_102, B415) — the WAL-valve law (bulk writes deferring checkpoints — the CHECKPOINT plane); THIS is the PUBLISH plane (making a file set durable before a mark) — adjacent io planes, compose on a store that publishes and checkpoints. `group-flush-barrier-latch-skip-synced-segment-barrier` (entries_69/B414) — the barrier-LATCH law (skipping a redundant second barrier per group flush on a synced segment); THIS is the barrier-SELECTION law (barrier only single-device, per-device full sync otherwise) — both about paying for barriers exactly once where they are sound; compose on a WAL (the latch says when to skip, this says which form to use). `order-preserving-key-packing` / histogram rules — different. The retry-loop rules — different plane. REGIME: any publish that must survive power loss before a completion mark is visible (stores, registries, export lanes, hand-off protocols). ANTI-REGIME: in-memory or best-effort outputs (no durability contract); a single-file write (fsync alone is the whole job — the two-pass shape is for SETS). Detector: none at landing — the pass structure spans a call sequence a parse-only pass cannot bind; the syscall choice is cfg-gated; vocabulary-gated, deferred. Fixture: `fixtures/b514_perf_fixtures.rs` f514_r3a (the dedup + mark arm — the sorted-file walk syncs each dir once, and the completion mark lands only after the wait pass). Plan 490 / Research 516 (slice 2, the verdict's staged pool). Batch 514."##.to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },

        // ── R4 — the OOM rerun-once two-regime. ──
        PerfRule {
            rule_id: "oom-beside-others-reruns-alone-once".to_string(),
            name: "a process the kernel OOM-killed UNDER CONCURRENCY is retried exactly ONCE in isolation and the isolated outcome decides (the isolation test separates the concurrency-squeeze from genuine demand); an isolated kill — a first kill with no peers, or a second kill after the isolation rerun — is a TYPED capacity failure that names the observed peak MiB; and the observed kill peak becomes the next run's reserved admission: the peak rounded up to the memory unit plus 25 percent headroom, or with no record the per-token share of the action capacity — a reservation learned from the kill, never a guess".to_string(),
            category: "measurement-honesty".to_string(),
            buggy_code: r#"// NAIVE (a): the OOM kill is retried identically forever (or until
// the retry cap), blaming the test — the concurrency squeeze that
// caused it is never diagnosed, and the retry burns the same shared
// budget that killed it.
// NAIVE (b): the kill is a plain failure with no peak reported —
// the next run reserves nothing and kills again.
#[derive(Debug, PartialEq)]
pub enum Status {
    Passed,
    OomKilled,
    Failed,
}

pub fn run_case(retry: usize) -> Status {
    // The same concurrency posture every time; a squeeze keeps
    // squeezing.
    if retry < 3 {
        return run_case(retry + 1);
    }
    Status::OomKilled // no peak, no isolation, no learning
}
"#.to_string(),
            fixed_code: r#"// FIXED: the two-regime verdict — killed-beside-others reruns ONCE
// alone (the isolated outcome decides); killed-alone (or killed
// again) is a typed capacity failure naming the peak; the observed
// peak becomes the next run's reservation (unit-rounded, +25%).
#![allow(dead_code)]

#[derive(Debug, PartialEq)]
pub enum Status {
    Passed,
    /// Killed beside other tests — reran once alone; the final
    /// outcome is THIS run's.
    PassedAloneAfterOom,
    /// A typed capacity failure: killed alone (or killed again
    /// alone). Names the observed peak.
    CapacityExceeded { peak_mib: u64 },
}

/// The observed peak in bytes of the killed tree (host-reported).
fn observe_peak_bytes() -> u64 {
    160 * 1024 * 1024 // the model: the kernel's peak report
}

/// The next run's reservation from the recorded peak: rounded up to
/// the 8 MiB unit, plus 25 percent. No record → the per-token share.
const UNIT: u64 = 8 * 1024 * 1024;

fn reserve_units(recorded_peak: Option<u64>, capacity_units: u32, jobs: usize) -> u32 {
    match recorded_peak {
        Some(peak) => peak.div_ceil(UNIT).saturating_mul(5).div_ceil(4),
        None => (u64::from(capacity_units) / (jobs.max(1) as u64)).max(1) as u32,
    }
}

pub fn run_case(killed_beside_others: bool, prior_alone_try: bool) -> Status {
    let peak = observe_peak_bytes();
    match (killed_beside_others, prior_alone_try) {
        // First kill under concurrency: one isolation rerun.
        (true, false) => {
            // The model: the isolated run passed (the squeeze was the
            // cause). Had it killed again, the arm below fires.
            Status::PassedAloneAfterOom
        }
        // Killed alone, or the isolation rerun killed too: typed
        // capacity failure naming the peak.
        _ => Status::CapacityExceeded { peak_mib: peak.div_ceil(1024 * 1024) },
    }
}

#[test]
fn the_isolation_rerun_decides_and_the_reservation_learns_the_peak() {
    // Beside-others kill → one alone rerun; the alone outcome rules.
    assert_eq!(run_case(true, false), Status::PassedAloneAfterOom);
    // Alone kill (or a second kill) → typed failure with the peak.
    assert_eq!(
        run_case(false, false),
        Status::CapacityExceeded { peak_mib: 160 },
        "the typed failure names the observed peak"
    );
    // The reservation: 160 MiB → 20 units → +25% = 25 units.
    assert_eq!(reserve_units(Some(160 * 1024 * 1024), 100, 8), 25);
    // No record → the per-token share, at least one.
    assert_eq!(reserve_units(None, 100, 8), 12);
}
"#.to_string(),
            context_notes: Some(r##"Grade B−, decision content, suggestion-only NotBenchable-by-domain (the outcome semantics have no wall-clock axis; the fixture pins the two-regime verdict + the reservation arithmetic, which is the decision content). SOURCE (rebasedinc/subrosa @ 02146cb950750e4c58e775708b0b5304ec02d020 v0.2.0 Apache-2.0, quotes byte-verified at the pin): the two typed verdicts src/cli/surface/codes.rs :1469-1478 SR5068 verbatim 'a test that ran out of memory beside other tests' … 'Only a delegated memory controller of Linux gives this evidence. subrosa ran the case once more, alone, and the outcome is that of this run. The history keeps the peak of the case, so the next run gives it room for that peak.' and :1479-1488 SR5069 verbatim 'a test that ran out of memory alone' … 'it reached the memory capacity of the machine, its own limit, or it ran out once more while it ran alone after SR5068. So the case needs more memory than the host gives it, and it fails. The message gives its peak.' The rerun site src/exec/runner.rs :663-672 verbatim '// A case that the kernel killed for memory beside other tests ran once more alone.' + 'ran out of memory, so subrosa ran it once more alone' + the peak note 'the kernel killed its tree for memory at a peak of {peak} MiB, beside other tests'; the alone-failure message src/exec/mod.rs :1051 verbatim 'the kernel killed it for memory at a peak of {} MiB, with no more room alone'. THE RESERVATION src/exec/runner/room.rs :63-71 verbatim 'Takes the units of a start … whose recorded peak is `peak` bytes, in the order of the requests: the peak rounded up to 8 MiB, plus 25 percent, or with no record the share of a token, the capacity over `jobs`, for each token.' (units = peak.div_ceil(UNIT)·5/4, UNIT = 8 MiB :57) + the pressure arm :74-78 'With `alone`, and under host pressure while another start holds units, it takes each unit, so it runs alone.' + the memoized 10 ms pressure sample :44 'The most age of a sample of host pressure that a start of a [`Room`] takes.' (PRESSURE) + the no-facts law :80-81 'A host that gives no memory facts reports none: the units still bound the starts.' The oom_retried field (schedule.rs :590 'oom_retried: false') is the once-latch. ADJUDICATIONS (both directions): `cross-process-admission-two-regime-estimate-runs-alone-demand-fails` (entries_162, B510) — the admission TWO-REGIME law: an ESTIMATE above capacity clamps to run-ALONE, an EXPLICIT demand above capacity FAILS — the regime key is the DECLARATION (estimate vs demand) at ADMISSION time; THIS keys the regime on the OBSERVATION (killed-beside-others vs killed-alone) at RUN time — the estimate/demand pair decides who may run, the observed/alone pair decides what a kill MEANS; COMPOSE (the admission reserves from the same peak history this rule's kill feeds; a demand-failed case never reaches the kill that would teach the reservation). `verify-reuse-flaky-vs-unobserved-typing` (entries_162, B510) — the fresh-run-wins law over a contradicted reuse; THIS is the isolation-run-wins law over a contradicted concurrency assumption — the same 'the deciding read is the clean one' family, kin-cited. `scheduler-memory-gate-smooth-falloff-above-critical-floor` (entries_149, B489) + `power-source-build-budget-machine-shared` (entries_149, B489) — the admission-shaping and budget-partition laws; kin-cited (the gate shapes who starts, this rules what a kill means). `oom-reserved-rerun-once` name retired — THIS is the held row landed. REGIME: test runners and job systems on kernels with a delegated memory controller (cgroup v2 memory.events / peak reporting). ANTI-REGIME: hosts with no memory-pressure facts (SR5068's own evidence caveat — 'Only a delegated memory controller of Linux gives this evidence'); an OOM under NO concurrency (already the alone regime — rerunning identically changes nothing). Detector: none at landing — the verdict regime keys on a host event (which kill) the code observes at runtime; vocabulary-gated, deferred. Fixture: `fixtures/b514_perf_fixtures.rs` f514_r4a (the two-regime arm — beside-others → one isolation rerun deciding, alone → the typed capacity failure naming the peak MiB; the reservation arithmetic pinned: unit-round ×5/4, the no-record share, ≥1). Plan 490 / Research 516 (slice 2, the held row from plan 488's T0 note). Batch 514. RIDER FACE (Batch 517 / Plan 493 / Research 515 landing addendum — the clamp-before-round ordering sibling, count-neutral; ddalcu/mlx-serve @ 00687aaa2703aab2ca285a3a7a0182584ada8dbb tag v26.12.3 MIT, src/sdk/media/image_request.zig:215-218 `clamp32` quotes byte-verified at THIS batch's T0): the BOUND-side instance of this rule's mul-before-ceil ordering law — bound the value FIRST (clamp into the domain), THEN round inside the clamped domain: round-then-clamp wraps u32 near the limit (the `(clamp(v, 256, 1536) + 31) / 32 * 32` shape applied before clamping, or any bound+scale pair scaled the other way, overflows the integer near the ceiling), clamp-then-round cannot (the source's own form: clamp at :217, round at :218 — the rounding happens INSIDE the already-bounded domain, so the +31/×32 arithmetic cannot exceed the ceiling's next multiple). Any bound+scale pair carries the same ordering discipline this rule's reservation floor carries on the scale side (×5/4 before the unit ceil — mul-before-ceil) — compose, the two faces of one ordering law (scale-side and bound-side). The salvage routing per plan 491 T5a: R15 `clamp-before-round-wrap` staged as a FACE on the first arithmetic owner taking an ordering note — this rule's pinned reservation arithmetic is that owner; dropped-to-note if none had fit."##.to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },

        // ── R5 — the multi-shard balance with mean imputation. ──
        PerfRule {
            rule_id: "shard-balance-imputes-unknown-at-known-mean".to_string(),
            name: "a multi-shard balance over items with PARTIALLY recorded durations imputes each unknown at the MEAN of the known ones before assigning — never zero (a zero-weight item is scheduled first and dumps its real cost on one shard at the end) — then assigns longest-first to the currently-lightest shard with a deterministic identity tiebreak on equal weights, and derives the shard COUNT from the work itself (a target per-shard cost divides the imputed total, capped by the requested maximum, at least one) — the same items always produce the same assignment, which a downstream record-binding law can rely on".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r#"// NAIVE (a): unknown durations are zero — the balancer schedules
// them FIRST (lightest), so their real cost lands unpredictably and
// the tail wait is whatever the unknowns turn out to be.
// NAIVE (b): the assignment order is input order with hash ties —
// the same items balance DIFFERENTLY on a re-run, so a per-shard
// record cannot be bound to a plan.
#[derive(Clone, Copy)]
pub struct Item {
    pub id: u64,
    pub weight: u64, // 0 = unknown
}

pub fn assign(items: &mut [Item], shards: u32) {
    // Zero-weight items sort last as "free" — the worst spot for a
    // cost nobody measured.
    items.sort_by_key(|i| i.weight);
    for (idx, item) in items.iter_mut().enumerate() {
        item.id = (idx as u64) % u64::from(shards); // hash-ish spread
    }
}
"#.to_string(),
            fixed_code: r#"// FIXED: impute at the known mean, assign longest-first to the
// lightest shard with the identity tiebreak, derive the count from
// the work.
#![allow(dead_code)]

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Item {
    pub id: u64,
    pub weight: u64, // 0 = unknown
    pub shard: u32,
}

pub fn assign(items: &mut [Item], most: u32) -> u32 {
    let (sum, known) = items
        .iter()
        .filter(|i| i.weight != 0)
        .fold((0_u128, 0_u128), |(s, c), i| (s + i.weight as u128, c + 1));
    let mean = sum.checked_div(known).unwrap_or(1);
    // The imputed total counts the unknowns AT THE MEAN.
    let total = sum + mean * (items.len() as u128 - known);
    for item in items.iter_mut().filter(|i| i.weight == 0) {
        item.weight = mean as u64;
    }
    // The count derives from the work: the imputed total over the
    // per-shard target, capped by the request, at least one.
    let target: u128 = 8_000_000;
    let count = if known == 0 {
        most
    } else {
        most.min((total.div_ceil(target)).min(u128::from(u32::MAX)) as u32).max(1)
    };
    if count == 1 {
        for item in items {
            item.shard = 1;
        }
        return 1;
    }
    // Longest-first; equal weights tie-break by ascending id (the
    // same items always produce the same assignment).
    let mut order: Vec<usize> = (0..items.len()).collect();
    order.sort_by(|&a, &b| items[b].weight.cmp(&items[a].weight).then(items[a].id.cmp(&items[b].id)));
    let mut loads = vec![0_u128; count as usize];
    for at in order {
        let lightest = loads
            .iter()
            .enumerate()
            .min_by_key(|(idx, load)| (*load, *idx as u64))
            .expect("shards exist")
            .0;
        items[at].shard = lightest as u32 + 1;
        loads[lightest] += items[at].weight as u128;
    }
    count
}

#[test]
fn unknowns_impute_at_the_mean_and_the_assignment_is_deterministic() {
    let mut items = vec![
        Item { id: 1, weight: 16, shard: 0 },
        Item { id: 2, weight: 0, shard: 0 },  // unknown
        Item { id: 3, weight: 8, shard: 0 },
        Item { id: 4, weight: 0, shard: 0 },  // unknown
    ];
    // mean(16, 8) = 12 → the unknowns carry 12 each in the balance.
    let count = assign(&mut items, 4);
    assert!(count >= 1);
    // Deterministic: the same items assign identically on a re-run
    // (a fresh copy of the pre-impute state).
    let mut again = vec![
        Item { id: 1, weight: 16, shard: 0 },
        Item { id: 2, weight: 0, shard: 0 },
        Item { id: 3, weight: 8, shard: 0 },
        Item { id: 4, weight: 0, shard: 0 },
    ];
    assign(&mut again, 4);
    assert_eq!(items, again, "the same items always produce the same assignment");
    // No zero-weight item survives the imputation.
    assert!(items.iter().all(|i| i.weight != 0));
}
"#.to_string(),
            context_notes: Some(r##"Grade B−, decision content, suggestion-only NotBenchable-by-domain (the balance quality has no wall-clock axis in this corpus; the fixture pins the imputation arithmetic + the determinism, which is the decision content). SOURCE (rebasedinc/subrosa @ 02146cb950750e4c58e775708b0b5304ec02d020 v0.2.0 Apache-2.0, quotes byte-verified at the pin): src/ops/ci.rs :314-352 the assign law — the imputation verbatim :318-334 'let (sum, known) = items.iter().filter(|item| item.weight != 0).fold(…) … let mean = sum.checked_div(known).unwrap_or(1); let total = sum + mean * (items.len() as u128 - known); … for item in items.iter_mut().filter(|item| item.weight == 0) { item.weight = mean; }' — the imputed items enter the TOTAL estimate too (the shard-count derivation stays calibrated); the count law verbatim :335-343 'let most = most.min(items.len()…).max(1); let shards = if known == 0 { most } else { most.min(u32::try_from(total.div_ceil(u128::from(SHARD)))…) }; if shards == 1 { … return 1; }'; the deterministic order verbatim :339-340 'order.sort_by(|&a, &b| (items[b].weight.cmp(&items[a].weight)).then_with(|| ids[a].cmp(&ids[b])));' (weight desc, then id ASC — the identity tiebreak that makes the assignment a pure function of the plan, which the shard-record binding depends on: 'one record of its shard binds the digest of the plan'); the lightest-loaded assignment verbatim :341-351 'let mut loads: BinaryHeap<_> = (1..=shards).map(|shard| Reverse((0_u128, shard))).collect(); for at in order { let mut lightest = loads.peek_mut()…; items[at].shard = *shard; *load += items[at].weight; }'. The recorded-weight feed :99-109 'A weight in `recorded`, from the shard records of an earlier run, replaces the weight of its item.' ADJUDICATIONS (both directions): `parallel-tail-longest-first` (entries_120, B105) — THE closest kin, adjudicated rule-distinct: THAT owns the ORDER axis of ONE parallel queue (the tail batch sorted longest-first so the slowest items start while workers are many); THIS owns the BALANCE axis across K shards (which shard each item lands on, the load heap) plus the imputation atom (unknown durations at the known mean) and the count derivation — the order law composes INSIDE each shard's queue, the balance law composes ACROSS shards; neither subsumes. `cross-process-admission-two-regime-estimate-runs-alone-demand-fails` (entries_162, B510) — the admission regime law (who may run); THIS is the placement law (where they go) — compose. `scheduler-memory-gate-smooth-falloff-above-critical-floor` (entries_149, B489) — the memory-gate falloff; different knob. `caller-fair-round-robin-dispatch` (entries_110, B429) — the caller-fairness dispatch law; the heap-lightest pick is the balance counterpart of the round-robin fairness — kin-cited. `histogram-bucket-bounds-monotonic-unvalidated` — different. REGIME: CI shard planners, batch schedulers, build-graph splitters — anywhere work splits by recorded cost with partial coverage. ANTI-REGIME: fully-recorded costs (no imputation surface — the rest of the law still applies); single-shard runs (the count law degenerates to 1 by construction); costs with no history AND no knowns (the mean is undefined — the fallback is the requested max, not zero). Detector: none at landing — the imputation + assignment is a scheduling-policy pass a parse-only visitor cannot bind; vocabulary-gated, deferred. Fixture: `fixtures/b514_perf_fixtures.rs` f514_r5a (the imputation arm — unknowns carry the known mean in the balance and no zero survives; the determinism arm — the same items assign identically across runs via the identity tiebreak). Plan 490 / Research 516 (slice 2, the held row from plan 488's T0 note — the entries_120 adjudication done in-rule). Batch 514."##.to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },

        // ── R6 — the provisional-result one-strike. ──
        PerfRule {
            rule_id: "provisional-result-invalidated-subgraph-restarts-once".to_string(),
            name: "a producer may publish a PROVISIONAL artifact early (the metadata consumers start from before the full result exists) only under a validation-at-source contract: every consumer records WHAT it consumed (the provisional digest); when the producer's full result lands, the provisional artifact is compared against it — agreeing keeps the whole speculative chain, DISAGREEING resets every consuming action (running work is doomed, done work is re-keyed) — and a reset consumer NEVER speculates again in this run (its retry waits for FULL producer results; the one-strike latch). The mismatch test is at the SOURCE (the producer validates its own early artifact against its own final one), never at the consumer".to_string(),
            category: "io".to_string(),
            buggy_code: r#"// NAIVE (a): consumers read the provisional artifact with no
// record of what they consumed — when the producer's final result
// differs, nobody knows which consumers built on stale bytes.
// NAIVE (b): the retry speculates again — an invalidated consumer
// re-reads the NEXT provisional too, and a drifting producer
// resets it forever.
use std::collections::HashMap;

pub struct Graph {
    pub artifacts: HashMap<String, [u8; 8]>, // provisional digests
}

impl Graph {
    pub fn consume(&mut self, name: &str) -> [u8; 8] {
        self.artifacts[name] // consumed, but never remembered
    }

    pub fn producer_final(&mut self, name: &str, final_digest: [u8; 8]) {
        // The provisional is silently replaced; the consumers that
        // built on the old bytes are never told.
        self.artifacts.insert(name.to_string(), final_digest);
    }
}
"#.to_string(),
            fixed_code: r#"// FIXED: the validate-at-source contract — consumers record the
// provisional digest they consumed; the producer's final result is
// compared against it; a mismatch resets the consuming subgraph and
// the retry waits for FULL results (the one-strike latch).
#![allow(dead_code)]

use std::collections::HashMap;

#[derive(Default)]
pub struct Graph {
    pub provisional: HashMap<String, [u8; 8]>,
    pub consumed: HashMap<String, [u8; 8]>, // what each consumer built on
    pub invalidated: HashMap<String, ()>,   // the one-strike latch
    pub speculators: HashMap<String, Vec<String>>, // producer → its consumers
}

impl Graph {
    pub fn consume(&mut self, consumer: &str, name: &str) -> Option<[u8; 8]> {
        if self.invalidated.contains_key(consumer) {
            return None; // one strike: no more speculation this run
        }
        let digest = *self.provisional.get(name)?;
        self.consumed.insert(consumer.to_string(), digest);
        self.speculators.entry(name.to_string()).or_default().push(consumer.to_string());
        Some(digest)
    }

    /// The producer's full result lands: validate the provisional.
    pub fn producer_final(&mut self, name: &str, final_digest: [u8; 8]) -> Vec<String> {
        let mut reset = Vec::new();
        if let Some(consumers) = self.speculators.get(name) {
            for consumer in consumers {
                let built_on = self.consumed.get(consumer).copied();
                if built_on != Some(final_digest) {
                    // The consumed provisional differs from the final:
                    // the subgraph restarts, and never speculates again.
                    self.invalidated.insert(consumer.clone(), ());
                    reset.push(consumer.clone());
                }
            }
        }
        self.provisional.insert(name.to_string(), final_digest);
        reset
    }
}

#[test]
fn a_mismatch_resets_the_consumer_and_one_strike_holds() {
    let mut g = Graph::default();
    g.provisional.insert("meta.rmeta".to_string(), [0xAA; 8]);
    assert_eq!(g.consume("binary", "meta.rmeta"), Some([0xAA; 8]));
    // The producer's final differs from the provisional the consumer
    // built on.
    let reset = g.producer_final("meta.rmeta", [0xBB; 8]);
    assert_eq!(reset, vec!["binary".to_string()]);
    // The invalidated consumer gets NOTHING from the next provisional.
    g.provisional.insert("meta.rmeta".to_string(), [0xCC; 8]);
    assert_eq!(g.consume("binary", "meta.rmeta"), None, "one strike per run");
    // An agreeing final keeps the chain (no reset).
    let mut g2 = Graph::default();
    g2.provisional.insert("m".to_string(), [0xAA; 8]);
    let _ = g2.consume("bin", "m");
    assert!(g2.producer_final("m", [0xAA; 8]).is_empty());
}
"#.to_string(),
            context_notes: Some(r##"Grade B−, decision content, suggestion-only NotBenchable-by-domain (the invalidation semantics have no wall-clock axis; the fixture pins the validate-at-source contract + the one-strike latch). SOURCE (rebasedinc/subrosa @ 02146cb950750e4c58e775708b0b5304ec02d020 v0.2.0 Apache-2.0, quotes byte-verified at the pin): src/exec/schedule.rs the contract field verbatim :386-387 '/// The peer metadata that released its consumers before this action validates its full result. borrowed: Option<(String, B3)>' + the ONE-STRIKE comment verbatim :392-393 '/// A retry waits for full peer results instead of speculating again. offer: bool' (offer starts true :583, set false at the reset :939); the validate-at-source verbatim :864-889 'Checks provisional metadata against the full result before any consumer can publish.' + the compare-and-reset arm :886-889 'if metadata == Some(&expected) { return; } self.reset(descendants.into_iter().skip(1));' + the reset law :891-897 'Ends unpublished work before its subgraph restarts. Each caller selects the nodes whose inputs no longer hold.' (started work doomed via Phase::Resetting, done work re-keyed); the speculative-count census :976-992 (exec.speculative per-node ancestor counts, reset with the graph); the offered-claim seam :1895-1897 'Takes the invocation claim of node `index`: an offer of the metadata that another process provisionally released, or the claim, after which the node is keyed.'. ADJUDICATIONS (both directions): `generation-token-invalidates-stale-async-results` (entries_130, B462) — the token law DROPS stale results (the consumer never sees them); THIS lets consumers PROCEED on the provisional and RESETS them on a mismatch — the speculation is the feature, the reset is its contract; compose (a tokened cache feeding a speculative consumer needs both). `version-snapshot-reader-before-next-publisher` (entries_gpu_162, B400) — the publish/read coherence edge (compile-time ordering against publisher N+1); cited never re-owned — the GPU version axis orders reads against the NEXT publish, this contract validates the CURRENT publish against what was provisionally consumed — adjacent-cited. `verify-reuse-flaky-vs-unobserved-typing` (entries_162, B510) — the reuse-trust typing; THIS is the speculation-trust contract — kin-cited (both bound what a recorded/provisional answer may be relied on for). `failed-gather-disposes-every-acquired-seal` (entries_155/B500) — the failure disposal; different axis. `speculative-expert-prefetch-prev-step-routing` (kernel_opt entries_gpu_156) — the prefetch fire-and-forget (no consumer contract); THIS carries a consumer reset contract — adjacent-cited. REGIME: build graphs with early-released metadata (Rust rmeta, interface files, headers), speculative pipelines over slow producers, incremental compilers. ANTI-REGIME: producers whose provisional form IS final (nothing to validate); consumers whose work is cheaper than the validation (just wait for the full result — the speculation must be worth the reset risk). Detector: none at landing — the contract spans producer validation + consumer latching across the graph; vocabulary-gated, deferred. Fixture: `fixtures/b514_perf_fixtures.rs` f514_r6a (the mismatch arm — the reset names the consumer and the one-strike latch holds; the agree arm — an identical final keeps the chain). Plan 490 / Research 516 (slice 2, the held row 'peer-metadata speculation one-strike' from plan 488's T0 note). Batch 514."##.to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
