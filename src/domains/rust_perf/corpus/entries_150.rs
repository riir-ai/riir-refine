//! Batch 491 — the forge window-pool batch (Plan 470 / Research 501's
//! window rows w1-w5, filed unclaimed by Batch 489).
//! TWO rules, both build-store decision content, suggestion-only
//! NotBenchable-by-domain:
//!
//! - `hardlink-share-claim-serialized-and-ctime-tolerant` (io, B−) — the
//!   two laws of a store blob shared by hardlink across concurrent
//!   consumers: the first-claim transition serialized under an exclusive
//!   bounded flock with a copy fallback, and the integrity re-check that
//!   tolerates peer ctime movement;
//! - `gc-evicts-reconstructable-first-by-reconstruction-availability`
//!   (caching, B−) — a size-bounded gc over artifacts that differ in how
//!   they can be re-derived evicts first what the retained set can
//!   re-derive, each class in LRU within itself.
//!
//! THREE count-neutral faces landed on their OWNERS (see each rule's
//! notes below for the face text): w1's cross-process single-flight on
//! `entries_83` R2; w4's no-digest completeness on `entries_70` B345; w5's
//! `CPU-time`/`Ir`/`statistical-gate` remedy on `entries_79`'s two rules.
//!
//! Source: 0xtlt/forge @ `e4b785bd` (dual MIT OR Apache-2.0), full clone
//! 2026-12-11 at T0; the tip moved past Batch 489's pin `dd88c427` (25+
//! commits), the drift adjudicated per row — both rules' code sections
//! untouched by the drift window. Every quote read at `e4b785bd`.
//!
//! Fixture: `fixtures/b491_perf_fixtures.rs` (standalone-compiled AND
//! executed at debug AND -O before entry, 9/9 both).

#![allow(dead_code)]

use crate::domains::rust_perf::PerfRule;

// ── R1: the hardlink-share claim ────────────────────────────────────────
//
// Fixture arms: f491_r1a the peer-ctime acceptance vs the naive verifier's
// false failure; f491_r1b the tolerance scoped (len/mtime/mode/inode drift
// still fails); f491_r1c the serialized claim vs the unserialized race
// window; f491_r1d the bounded wait + copy fallback; f491_r1e the
// gc-unlink re-check between open and lock.
//
// ── R2: the reconstruction-availability gc order ─────────────────────────
//
// Fixture arms: f491_r2a the final-link-first order against an older
// library; f491_r2b LRU within class + the recency-only control's
// unlinkable program; f491_r2c the shared blob leaving with the last
// referrer; the tamper arm pins the ctime exclusion load-bearing.
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn b491_rules() -> Vec<PerfRule> {
    vec![
        PerfRule {
            rule_id: "hardlink-share-claim-serialized-and-ctime-tolerant".to_string(),
            name: "A store blob shared by hardlink across concurrent consumers carries TWO laws: (1) the first-claim transition (touch mtime + chmod read-only + hard_link) is serialized under an exclusive flock on the blob descriptor — re-checking (dev, ino) against the live path after acquiring (a concurrent gc may unlink between open and lock), bounded wait, falling back to COPY on timeout or a LOCK-unsupported filesystem, never hanging and never linking a still-writable blob; (2) peer link(2)/unlink(2) on the shared inode legitimately advance st_ctime, so an integrity re-check of a read-only hardlink compares dev/ino/len/uid/gid/mtime/mode and IGNORES ctime — never read a metadata field peers are licensed to mutate into a freshness verdict".to_string(),
            category: "io".to_string(),
            buggy_code: r#"// NAIVE: concurrent restores of one store blob race the claim
// transition, and the re-verification reads ctime.

fn claim_and_verify(blob: &Path, staged: &Metadata) -> io::Result<()> {
    let md = fs::metadata(blob)?;
    if md.metadata().len() == staged.len() {
        // two processes can be here together on nlink == 1:
        touch_file_now(blob)?; // both mutate mtime on a shared inode
        set_permissions(blob, 0o444)?; // one links while the other's chmod is pending
        hard_link(blob, dest)?;
    }
    // re-verify: reads ctime — but a PEER's link/unlink on this inode
    // legitimately advanced it, so a healthy shared blob reads as "changed".
    let cur = fs::symlink_metadata(blob)?;
    if cur.len() == staged.len() && cur.ctime() == staged.ctime() {
        Ok(())
    } else {
        Err(io::Error::new(io::ErrorKind::InvalidData, "staged output changed"))
    }
}
"#
            .to_string(),
            fixed_code: r"// FIXED: the claim is serialized under an exclusive bounded lock with
// a live-path re-check and a copy fallback; the verification tolerates
// peer ctime movement.

fn try_lock_bounded(file: &fs::File, timeout: Duration) -> bool {
    let deadline = Instant::now() + timeout;
    let mut backoff = Duration::from_millis(1);
    loop {
        match file.try_lock() {
            Ok(()) => return true,
            Err(TryLockError::WouldBlock) => {
                if Instant::now() >= deadline {
                    return false;
                }
                sleep(backoff.min(deadline - Instant::now()));
                backoff = (backoff * 2).min(Duration::from_millis(20));
            }
            Err(_) => return false,
        }
    }
}

fn claim(blob: &Path, staged: &Metadata, dest: &Path) -> Option<()> {
    let file = open_regular(blob).ok()?;
    if !try_lock_bounded(&file, Duration::from_secs(2)) {
        return None; // caller falls back to copying
    }
    // the locked fd's inode must still be the live path's inode — a
    // concurrent gc may have unlinked between our open and our lock.
    let fd_md = file.metadata().ok()?;
    let p_md = fs::symlink_metadata(blob).ok()?;
    if (p_md.dev(), p_md.ino()) != (fd_md.dev(), fd_md.ino()) {
        return None;
    }
    let md = fd_md;
    if md.len() != staged.len() {
        return None;
    }
    // only the nlink == 1 holder transitions; peer claimers find it shared.
    if md.nlink() == 1 {
        touch_file_now(blob).ok()?;
        set_permissions(blob, 0o444).ok()?;
    }
    hard_link(blob, dest).ok()?;
    Some(())
}

fn same_readonly_hardlink(a: &Metadata, b: &Metadata) -> bool {
    a.dev() == b.dev()
        && a.ino() == b.ino()
        && a.len() == b.len()
        && a.uid() == b.uid()
        && a.gid() == b.gid()
        && a.mtime() == b.mtime()
        && a.mtime_nsec() == b.mtime_nsec()
        && b.is_file()
        && (b.permissions().mode() & 0o333) == 0
    // st_ctime deliberately NOT compared: peers' link/unlink move it.
}
"
            .to_string(),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
            context_notes: Some(r#"Grade B− — NotBenchable-by-domain (the deciding metric is a race-free restore + no false InvalidData under concurrency — correctness, no clock the validator can price; the dial9/Batch-136 annotation class). SOURCE (0xtlt/forge @ `e4b785bd` MIT OR Apache-2.0, the batch pin; commit `08b530a0` fix(store): prevent concurrent hardlink restore ctime/mtime races (#783); quotes byte-read at the pin). THE TWO RACES THE COMMIT NAMES (message verbatim): "1. Multiple waiters observed nlink == 1 simultaneously and raced on touch_file_now (mutating mtime/ctime) and set_permissions(0o444) after another waiter had already linked the inode." and "2. Both try_stage_hardlink and StagedOutput::publish_with_metadata checked same_file_version (which requires unchanged st_ctime), even though POSIX link(2) and unlink(2) on peer worktrees legitimately advance st_ctime on the shared read-only inode." THE REPAIR, verbatim: "Serialize the nlink == 1 mtime/mode transition and hard_link under an exclusive flock on the blob descriptor (re-checking live path dev/ino), and verify read-only hardlinked staging files with same_readonly_hardlink (matching dev, ino, len, mtime, regular file, and 0o333 == 0 while tolerating peer st_ctime updates and omitting the ctime-sensitive stamp when ctime moved)." THE LOCK'S BOUNDED WAIT, verbatim (store.rs): "Any process holding a read-only descriptor to a hardlink of the blob (or a suspended forge process) could otherwise stall restores indefinitely. On timeout — or on filesystems that reject LOCK_EX on O_RDONLY descriptors (such as Linux NFS or illumos/Solaris) — returns None so the caller safely falls back to copying." THE RE-CHECK, verbatim (try_inflight_lock): "Verify our locked fd still refers to the live path on disk in case a concurrent Store::gc unlinked it right between open and try_lock." THE GENERAL LAW (this rule's axis): (a) a shared blob's FIRST-CLAIM transition is a critical section — the nlink == 1 read, the mtime touch, the mode narrowing and the link must run under one exclusive lock, because every step after a peer's link is a mutation of a SHARED inode; (b) a freshness verdict over a shared inode must never read a field peers are licensed to move — st_ctime moves on link/unlink by POSIX, so the read-only-hardlink verifier compares the fields only a WRITER moves (len, mtime, mode, ownership, identity) and omits ctime; (c) every serialization degrades bounded — a suspended peer or an unsupported FS yields a copy, never a hang. ADJUDICATION (dedup at landing HEAD, 3+ vocabularies: ctime|hard_link|nlink|flock|claim): `restore-via-cow-clone-not-copy` (entries_83) owns the RESTORE-LADDER strategy (reflink→hardlink→copy) and its exclusive-carrier nlink == 1 pre-check + nlink == 2 TOCTOU post-check — THAT is the choice-of-strategy axis with a mutation-coupling gate; THIS owns the transition SERIALIZATION + the ctime-tolerant VERIFICATION once the hardlink rung is chosen (compose, never merge — its exclusive-carrier gate is the pre-check this rule's lock protects); `clone-eligible-only-when-checkout-writes-identical-bytes` (entries_116) owns the ADMISSION contract (which entries a fast path may stand in for, incl. the B483 mutation-tool face) — a different plane; `creator-election-failure-cleanup-joiner-fail-fast` (entries_132) owns exclusive-create ELECTION failure paths — the nlink == 0 death detection, not the claim transition; `pinned-entry-tombstone-freed-at-last-unpin` (entries_36) is refcount lifetime, not fs metadata. REGIME: any content-addressed store whose blobs are hardlink-shared across concurrent consumers/workscreens (compiler caches, build stores, artifact mirrors) on Unix-class filesystems. ANTI-REGIMES: reflink/CoW restores (no shared inode, no ctime coupling — entries_83's ladder prefers them); single-consumer stores (the lock is overhead); blobs mutated after restore (the hardlink rung is forbidden outright — entries_83's anti-regime). UPSTREAM: present at the pin. Fixture: `corpus/fixtures/b491_perf_fixtures.rs` f491_r1a-r1e (peer-ctime acceptance vs the naive verifier; tolerance scoped to real drift; serialized claim vs the unserialized race window; bounded wait + copy fallback; the gc-unlink re-check) + the tamper arm pinning the ctime exclusion load-bearing. Plan 470 / Research 501 (the window rows). Batch 491."#.to_string()),
        },
        PerfRule {
            rule_id: "gc-evicts-reconstructable-first-by-reconstruction-availability".to_string(),
            name: "A size-bounded GC over artifacts that differ in how they can be re-derived evicts first what the RETAINED set can still re-derive — the final links a later build relinks from the stored libraries go before the libraries themselves — each class in LRU order within itself; recency alone never orders a store whose entries differ in reconstruction availability; a blob or record shared by units leaves with the LAST referencing unit (refcount), and the sweep stops the moment the budget is met".to_string(),
            category: "caching".to_string(),
            buggy_code: r"// NAIVE: a size-bounded store gc ordered purely by recency.

fn gc_to_limit(entries: &mut Vec<Entry>, max: u64) {
    let mut total = entries.iter().map(|e| e.bytes).sum::<u64>();
    entries.sort_by_key(|e| e.mtime); // oldest first — nothing else
    let mut keep = Vec::new();
    for e in entries.drain(..) {
        if total <= max {
            keep.push(e);
            continue;
        }
        total -= e.bytes; // a least-recently-used LIBRARY can go before a
                          // fresher final link — and the program the final
                          // link stands for becomes unlinkable.
    }
    *entries = keep;
}
"
            .to_string(),
            fixed_code: r"// FIXED: class-ordered by reconstruction availability, LRU within class.

#[derive(Clone, Copy, PartialEq)]
enum Kind { FinalLink, Reconstructable }

fn gc_to_limit(entries: &mut Vec<Entry>, max: u64) {
    let mut total = entries.iter().map(|e| e.bytes).sum::<u64>();
    // Final links first (a later ask relinks them from the stored
    // libraries), then the rest — LRU within each class.
    entries.sort_by_key(|e| (!matches!(e.kind, Kind::FinalLink), e.mtime));
    let mut keep = Vec::new();
    for e in entries.drain(..) {
        if total <= max {
            keep.push(e);
            continue;
        }
        total -= e.bytes;
    }
    *entries = keep;
}
// Shared blobs leave with the last referencing unit: refcounts
// decrement per unit eviction, the blob's bytes reclaim at 0.
"
            .to_string(),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
            context_notes: Some(r#"Grade B− — NotBenchable-by-domain (the win metric is post-gc PRODUCIBILITY — every program in the store still relinkable at the same footprint — a cache-economics property no single-run harness prices; the dial9/Batch-136 annotation class). SOURCE (0xtlt/forge @ `e4b785bd` MIT OR Apache-2.0, the batch pin; commit `9f63cb54` perf(store): evict final links before libraries in forge store gc --max-size (#657); quotes byte-read at the pin). THE LAW, verbatim (store.rs gc doc): "Above max_bytes, final links (Manifest::final_link) go first, least recently used first, then the other units, whole-program objects and quarantined files in one least-recently-used order." THE RATIONALE, verbatim (the eviction loop): "Evict final links first, then the other units and whole-program objects in the same LRU order. A program a later build asks for again is linked from the libraries still stored." THE MARK, verbatim (Manifest.final_link): "The unit links something no crate is built on (a binary, test harness, example, benchmark, cdylib or staticlib), which --max-size evicts before the libraries builds reuse. Written as a final-link line only when set, so a library's manifest reads the same as before the mark existed, and one without it (every older manifest) is a library." THE CLASS-ORDER LOOP: kept.sort_by_key(|e| (!e.final_link, e.mtime)) — a composite key: class availability FIRST, recency SECOND within the class; the while total > max loop stops at the budget. THE REFCOUNT HALF: shared blobs and key records are counted per referencing unit; evicting a unit decrements; "a successfully evicted unit has no live references to trace", and the blob's bytes reclaim only when the LAST referrer leaves. THE GENERAL LAW (this rule's axis): when a bounded store holds artifacts at DIFFERENT reconstruction depths (products derivable from retained sources vs the sources themselves), the eviction order keys on reconstruction availability — evict what the survivors can re-derive, keep the derivation sources longest — never pure recency, which spends the budget on a source and strands every product that needs it. ADJUDICATION (dedup at landing HEAD, 3+ vocabularies: evict|reconstruct|rebuild cost|final link|lru order): `prefix-eviction-value-cost-per-page` (entries_140) owns VALUE-DENSITY ordering (score = value/pages, min-by) — a cost-normalization key, not availability; compose-cite (both keys are "recency is not the only eviction key" instances, the key differs); `evict-running-request-tail-first-protect-prefix` (entries_129) + `admission-tracker-cap-evicts-unprotected-first-else-skips` + `two-class-eviction-unleased-before-leased` (entries_133) own PROTECTION/LEASE-CLASS ordering — the class SPLIT shape is shared, the class KEY differs (lease/protection vs derivability); `atomic-batch-eviction-virtual-simulation` (entries_129) owns all-or-nothing satisfiability — compose; `cold-l3-evict-min-of-n` (entries_10) is hardware-cache policy; `cache-reuse-assertion-gated-on-eviction-counter` (entries_40) owns the reuse-assertion gate; `gc` mentions in entries_58/69/75/81 own cache MANAGEMENT (reserve/backfill/GC-by-recovered-index) — never the eviction ORDER by derivability (grep verified: `reconstruct|rebuild.?cost` zero owners). REGIME: any size-bounded store holding multi-level artifacts (build caches: final links over libraries; package caches: wheels over sources; asset pipelines: baked outputs over authored inputs) where a later consumer can re-derive the evicted class from the retained one. ANTI-REGIMES: flat stores (all entries the same depth — pure LRU is already optimal); products whose re-derivation is MORE expensive than keeping both (the availability key must pair with the cost asymmetry — here relink << recompile); stores where the "sources" are themselves bounded hot (the class split must follow the real derivation DAG, not a guess). UPSTREAM: present at the pin. Fixture: `corpus/fixtures/b491_perf_fixtures.rs` f491_r2a-r2c (final-link-first against an older library; LRU within class + the recency-only control's stranded program; the shared blob leaving with the last referrer). Plan 470 / Research 501 (the window rows). Batch 491. FACE (Batch 621, Plan 612 / Research 616, count-neutral — the CACHE-DOCTOR authority instance, 0xtlt/forge v0.2.4 @ 8df6d5b6, #1768 2f5fac1, quotes byte-verified at the pin by the research reader lanes): the removal AUTHORITY for a gc pass moves from heuristics to a receipt — the doctor's removal decision derives from a BLAKE3 receipt bound to the directory+child inodes ('A copied receipt is useless', cache_disk.rs:475), so a stale or copied receipt cannot authorize deleting bytes a live program still owns; PROTECTION-FIRST — live locks, hard-linked debugger targets, unknown second references and a failed liveness SEARCH all PROTECT (fail-closed, 'budget unmet: protected data remains', cache_disk.rs:1284); concurrent doctors take TURNS and RE-MEASURE before reporting unmet (:1151). ADJUDICATION: the host owns the eviction ORDER by reconstruction availability (final links first, LRU within class); the face owns the removal AUTHORITY + protection semantics of one gc pass (who may delete, what is exempt) — the order law composes INSIDE the authority's allowed set, never merged. Plan 612 / Research 616 / Batch 621."#.to_string()),
        },
    ]
}
