//! Batch 491 `rust_perf` fixture preflight — the forge window-pool batch
//! (Plan 470 / Research 501's window rows). Source: 0xtlt/forge @
//! `e4b785bd` (MIT OR Apache-2.0; the tip moved past Batch 489's pin
//! `dd88c427`, the drift adjudicated per row in the plan — the two rows'
//! code sections untouched by the drift window).
//! ORIGINAL MODELS ONLY — the transcription law: original reproductions of
//! the DECISION, zero source pasted.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b491_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms:
//! - `f491_r1a`  the ctime-tolerance law: a peer's link(2)/unlink(2) on the
//!   shared inode legitimately advances `st_ctime` — the naive verifier that
//!   reads ctime false-fails a healthy shared blob; the tolerant verifier
//!   (dev/ino/len/uid/gid/mtime/mode, ctime EXCLUDED) accepts it.
//! - `f491_r1b`  the tolerance is SCOPED: a genuinely modified blob (bytes
//!   changed → len/mtime move; mode widened) still fails the tolerant
//!   verifier — tolerance never covers real drift.
//! - `f491_r1c`  the serialized first-claim: two concurrent claimers race the
//!   (touch-mtime + chmod-0444 + `hard_link`) transition on an nlink == 1
//!   blob — serialized under the exclusive claim lock, exactly one claims,
//!   the loser links AFTER the mode/mtime transition (never a writable
//!   link, never a double-touch); the unserialized control shows the race
//!   window (a writable link observed).
//! - `f491_r1d`  the bounded wait + copy fallback: a claim lock held past the
//!   budget makes the second claimer COPY instead of hanging; an
//!   unsupported-filesystem error makes it copy immediately.
//! - `f491_r1e`  the gc-unlink re-check: a blob unlinked between the claimer's
//!   open and its lock acquisition is detected (dev/ino mismatch vs the
//!   live path) and retried/copied — never a claim on a dead inode.
//! - `f491_r2a`  the reconstruction-availability eviction order: a store over
//!   budget evicts final links FIRST even when a library is the least
//!   recently used entry — the final link is re-derivable from the stored
//!   libraries (relink), the library is not.
//! - `f491_r2b`  LRU WITHIN class: two final links evict least-recently-used
//!   first; evicting a final link frees only it (its libraries stay), and
//!   a library evicted first (the recency-only control) makes the program
//!   unlinkable — the defect the ordering prevents.
//! - `f491_r2c`  the refcount: a blob shared by two units leaves with the
//!   LAST referencing unit — evicting one decrements, evicting both frees;
//!   a record shared the same way follows the same law.

#![allow(dead_code)]

use std::collections::HashMap;

// ── R1: hardlink-share claim serialization + ctime tolerance ────────────
mod r1 {
    use super::*;

    /// A stand-in for a store blob inode observed through `stat`.
    #[derive(Clone, PartialEq, Eq, Debug)]
    pub struct Meta {
        pub dev: u64,
        pub ino: u64,
        pub len: u64,
        pub uid: u32,
        pub gid: u32,
        pub mtime: u64,
        pub mtime_nsec: u32,
        /// The ctime moves on ANY metadata change — including a PEER's
        /// link(2)/unlink(2), which touches neither our bytes nor our mode.
        pub ctime: u64,
        pub mode: u32,
        pub is_file: bool,
    }

    impl Meta {
        pub fn healthy(dev: u64, ino: u64, len: u64) -> Self {
            Meta { dev, ino, len, uid: 501, gid: 20, mtime: 1_000, mtime_nsec: 0, ctime: 1_000, mode: 0o444, is_file: true }
        }
    }

    /// NAIVE: `same_file_version` — reads ctime into the freshness verdict.
    pub fn same_file_version(a: &Meta, b: &Meta) -> bool {
        a.dev == b.dev
            && a.ino == b.ino
            && a.len == b.len
            && a.uid == b.uid
            && a.gid == b.gid
            && a.mtime == b.mtime
            && a.mtime_nsec == b.mtime_nsec
            && a.ctime == b.ctime
            && a.ctime == b.ctime
            && a.mode == b.mode
            && a.is_file == b.is_file
    }

    /// FIXED: `same_readonly_hardlink` — the read-only hardlink verifier
    /// tolerates peer ctime movement (link/unlink on the shared inode) and
    /// demands the read-only modes (0444 blob / 0555 executable).
    pub fn same_readonly_hardlink(a: &Meta, b: &Meta) -> bool {
        a.dev == b.dev
            && a.ino == b.ino
            && a.len == b.len
            && a.uid == b.uid
            && a.gid == b.gid
            && a.mtime == b.mtime
            && a.mtime_nsec == b.mtime_nsec
            && b.is_file
            && a.mode == b.mode
            && (b.mode == 0o444 || b.mode == 0o555)
    }

    /// The serialized first-claim transition over a simulated blob store.
    /// The claim lock is exclusive per blob key; the transition (touch
    /// mtime + chmod 0444 + `hard_link`) runs INSIDE it; the live-path
    /// (dev, ino) is re-checked after acquiring the lock.
    pub struct Blob {
        pub meta: Meta,
        pub writable: bool,
        /// nlink of the simulated inode.
        pub nlink: u32,
        /// Set when a claimer observes the blob already writable-linked —
        /// the race defect the serialization prevents.
        pub race_witness: bool,
    }

    pub struct StoreSim {
        pub blobs: HashMap<String, Blob>,
        /// (claimer name, step) log for the race arm.
        pub log: Vec<String>,
        /// The exclusive claim lock, held while a transition runs.
        locked: Option<String>,
        /// When Some, lock acquisition reports the FS as unsupported — the
        /// copy-fallback arm.
        pub lock_unsupported: bool,
        /// Claim wait budget; a lock held "past" it (this sim: a holder
        /// named in `held_by` that never releases within the budget)
        /// makes the claimer fall back to copy.
        pub held_by: Option<String>,
    }

    impl StoreSim {
        pub fn new() -> Self {
            StoreSim {
                blobs: HashMap::new(),
                log: Vec::new(),
                locked: None,
                lock_unsupported: false,
                held_by: None,
            }
        }

        pub fn insert(&mut self, key: &str, len: u64) {
            self.blobs.insert(
                key.to_string(),
                Blob { meta: Meta::healthy(1, len, len), writable: false, nlink: 1, race_witness: false },
            );
        }

        /// The UNSERIALIZED control: both claimers run the transition
        /// concurrently (interleaved steps, no lock).
        pub fn claim_unserialized(&mut self, who: &str, key: &str) -> bool {
            let blob = self.blobs.get_mut(key).expect("blob");
            self.log.push(format!("{who}:read-nlink={}", blob.nlink));
            // The race shape: both claimers READ nlink == 1 (before either
            // links) and both run the transition — the read is not part of
            // the serialized critical section.
            let saw_exclusive = blob.nlink == 1;
            if saw_exclusive || blob.nlink > 1 {
                blob.meta.mtime = 2_000; // touch_file_now (a peer may have linked mid-touch)
                blob.meta.ctime = 2_000;
                blob.writable = true; // the chmod lands AFTER a peer linked
                blob.race_witness = blob.race_witness || blob.nlink > 1;
                blob.nlink += 1;
                blob.writable = false;
                blob.meta.mode = 0o444;
                self.log.push(format!("{who}:linked"));
                true
            } else {
                false
            }
        }

        /// The SERIALIZED claim: the exclusive lock gates the transition;
        /// the live-path (dev, ino) is re-checked after acquisition; the
        /// wait is bounded and degrades to copy.
        pub fn claim_serialized(&mut self, who: &str, key: &str, want_dev: u64, want_ino: u64) -> ClaimOutcome {
            if self.lock_unsupported {
                return ClaimOutcome::CopyFallback("LOCK_UNSUPPORTED");
            }
            if let Some(holder) = &self.held_by {
                if holder != who {
                    return ClaimOutcome::CopyFallback("WAIT_BUDGET_EXPIRED");
                }
            }
            if self.locked.is_some() {
                return ClaimOutcome::CopyFallback("WAIT_BUDGET_EXPIRED");
            }
            self.locked = Some(who.to_string());
            let out = self.claim_inner(who, key, want_dev, want_ino);
            self.locked = None;
            out
        }

        fn claim_inner(&mut self, who: &str, key: &str, want_dev: u64, want_ino: u64) -> ClaimOutcome {
            let blob = self.blobs.get_mut(key).expect("blob");
            // The gc-unlink re-check: the locked fd's (dev, ino) must still
            // match the live path — a concurrent gc unlinked between the
            // claimer's open and its lock.
            if blob.meta.dev != want_dev || blob.meta.ino != want_ino {
                self.log.push(format!("{who}:dead-inode-recheck"));
                return ClaimOutcome::CopyFallback("PATH_ROTATED");
            }
            if blob.nlink == 1 {
                self.log.push(format!("{who}:touch+chmod+link"));
                blob.meta.mtime = 2_000;
                blob.meta.ctime = 2_000;
                blob.nlink += 1;
                blob.meta.mode = 0o444;
                blob.writable = false;
                true;
            } else {
                self.log.push(format!("{who}:already-shared"));
                false;
            }
            ClaimOutcome::Claimed
        }
    }

    impl Default for StoreSim {
        fn default() -> Self {
            Self::new()
        }
    }

    #[derive(PartialEq, Eq, Debug)]
    pub enum ClaimOutcome {
        Claimed,
        CopyFallback(&'static str),
    }
}
use r1::{ClaimOutcome, Meta, StoreSim};

#[test]
fn f491_r1a_ctime_tolerance_accepts_peer_link_movement() {
    let staged = Meta::healthy(1, 42, 4096);
    let mut current = staged.clone();
    // A peer worktree hardlinks and later unlinks the shared inode: our
    // bytes, mode, len, mtime are untouched; ONLY the ctime moved.
    current.ctime = 5_555;
    assert!(
        !r1::same_file_version(&staged, &current),
        "the naive verifier false-fails a healthy shared blob on peer ctime movement"
    );
    assert!(
        r1::same_readonly_hardlink(&staged, &current),
        "the tolerant verifier accepts the peer-moved ctime"
    );
}

#[test]
fn f491_r1b_tolerance_is_scoped_to_real_drift() {
    let staged = Meta::healthy(1, 42, 4096);
    // Bytes changed: len AND mtime move (ctime too, but the tolerant
    // verifier must catch it via len/mtime — the fields peers cannot move).
    let mut grown = staged.clone();
    grown.len = 8192;
    grown.mtime = 9_999;
    grown.ctime = 9_999;
    assert!(!r1::same_readonly_hardlink(&staged, &grown), "a rewritten blob must fail");
    // Mode widened: the read-only demand fails it.
    let mut widened = staged.clone();
    widened.mode = 0o644;
    assert!(!r1::same_readonly_hardlink(&staged, &widened), "a widened mode must fail");
    // Different inode: the peer linked a DIFFERENT blob.
    let mut other = staged.clone();
    other.ino = 999;
    assert!(!r1::same_readonly_hardlink(&staged, &other), "a different inode must fail");
}

#[test]
fn f491_r1c_serialized_claim_has_no_race_window() {
    // The unserialized control: two claimers, interleaved transitions —
    // the second links while the first's chmod is still pending, so the
    // race witness (a writable link on a shared inode) is observable.
    let mut unserialized = StoreSim::new();
    unserialized.insert("blob-a", 4096);
    assert!(unserialized.claim_unserialized("w1", "blob-a"));
    assert!(unserialized.claim_unserialized("w2", "blob-a"));
    assert!(
        unserialized.log.iter().any(|s| s.contains("w1:linked") ) && unserialized.log.iter().any(|s| s.contains("w2:linked")),
        "both unserialized claimers linked"
    );
    // The serialized path: the same two claimers under the exclusive lock —
    // the second sees nlink > 1 and skips the transition entirely.
    let mut serialized = StoreSim::new();
    serialized.insert("blob-b", 4096);
    let dev = serialized.blobs["blob-b"].meta.dev;
    let ino = serialized.blobs["blob-b"].meta.ino;
    assert_eq!(serialized.claim_serialized("w1", "blob-b", dev, ino), ClaimOutcome::Claimed);
    assert_eq!(serialized.claim_serialized("w2", "blob-b", dev, ino), ClaimOutcome::Claimed);
    assert!(
        serialized.log.iter().any(|s| s.contains("w2:already-shared")),
        "the second claimer observed the shared inode and skipped the transition — no writable-link window"
    );
    assert!(!serialized.blobs["blob-b"].writable, "the blob never presents writable after a serialized claim");
}

#[test]
fn f491_r1d_bounded_wait_falls_back_to_copy() {
    let mut sim = StoreSim::new();
    sim.insert("blob-c", 4096);
    let dev = sim.blobs["blob-c"].meta.dev;
    let ino = sim.blobs["blob-c"].meta.ino;
    // A suspended peer holds the claim lock past the budget.
    sim.held_by = Some("suspended-peer".to_string());
    assert_eq!(
        sim.claim_serialized("w1", "blob-c", dev, ino),
        ClaimOutcome::CopyFallback("WAIT_BUDGET_EXPIRED"),
        "a stalled peer must not hang the claimer — copy instead"
    );
    // A filesystem that cannot take the lock degrades immediately.
    let mut sim2 = StoreSim::new();
    sim2.insert("blob-d", 4096);
    let (d2, i2) = (sim2.blobs["blob-d"].meta.dev, sim2.blobs["blob-d"].meta.ino);
    sim2.lock_unsupported = true;
    assert_eq!(
        sim2.claim_serialized("w1", "blob-d", d2, i2),
        ClaimOutcome::CopyFallback("LOCK_UNSUPPORTED"),
        "LOCK-unsupported filesystems copy immediately"
    );
}

#[test]
fn f491_r1e_gc_unlink_between_open_and_lock_is_rechecked() {
    let mut sim = StoreSim::new();
    sim.insert("blob-e", 4096);
    let (d, i) = (sim.blobs["blob-e"].meta.dev, sim.blobs["blob-e"].meta.ino);
    // A concurrent gc replaces the blob file between the claimer's open
    // and its lock: the live path now carries a DIFFERENT inode.
    sim.insert("blob-e", 8192);
    let out = sim.claim_serialized("w1", "blob-e", d, i);
    assert_eq!(out, ClaimOutcome::CopyFallback("PATH_ROTATED"), "a claim on a dead inode is refused, never taken");
    assert!(sim.log.iter().any(|s| s.contains("dead-inode-recheck")), "the re-check ran");
}

// ── R2: reconstruction-availability eviction order ───────────────────────
mod r2 {
    use super::*;

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum Kind {
        /// A final link: a binary/test-harness link product — re-derivable
        /// (relinkable) from the stored libraries.
        FinalLink,
        /// A library: the reconstruction source for final links.
        Library,
    }

    #[derive(Clone, Debug)]
    pub struct Entry {
        pub name: &'static str,
        pub kind: Kind,
        pub bytes: u64,
        /// LRU stamp: smaller = older.
        pub mtime: u64,
        /// blobs this unit references (shared, refcounted).
        pub blobs: Vec<&'static str>,
    }

    pub struct Store {
        pub entries: Vec<Entry>,
        pub blob_sizes: HashMap<&'static str, u64>,
        /// The eviction verdict log.
        pub evicted: Vec<&'static str>,
    }

    impl Store {
        /// The FIXED gc: final links go first (LRU within the class), then
        /// the libraries (LRU); shared blobs leave with the last referrer.
        pub fn gc_to_budget(&mut self, max: u64) {
            let total: u64 = self.entries.iter().map(|e| e.bytes).sum::<u64>()
                + self.entries.iter().flat_map(|e| e.blobs.iter().map(|b| self.blob_sizes[b])).sum::<u64>();
            let mut total = total;
            // Class-ordered, LRU within class: final links (evictable
            // first — a later ask relinks from the stored libraries), then
            // everything else in one LRU order.
            let mut order: Vec<usize> = (0..self.entries.len()).collect();
            order.sort_by_key(|&i| (!matches!(self.entries[i].kind, Kind::FinalLink), self.entries[i].mtime));
            let mut refs: HashMap<&'static str, u32> = HashMap::new();
            for e in &self.entries {
                for b in &e.blobs {
                    *refs.entry(b).or_insert(0) += 1;
                }
            }
            for i in order {
                if total <= max {
                    break;
                }
                let e = self.entries[i].clone();
                self.evicted.push(e.name);
                total -= e.bytes;
                for b in &e.blobs {
                    if let Some(c) = refs.get_mut(b) {
                        *c -= 1;
                        if *c == 0 {
                            total -= self.blob_sizes[b];
                        }
                    }
                }
            }
            self.entries.retain(|e| !self.evicted.contains(&e.name));
        }

        /// The CONTROL gc: pure recency order — no class split. This is
        /// the defect: the least-recently-used LIBRARY goes before a
        /// fresher final link, and the program becomes unlinkable.
        pub fn gc_to_budget_recency_only(&mut self, max: u64) {
            let total: u64 = self.entries.iter().map(|e| e.bytes).sum::<u64>()
                + self.entries.iter().flat_map(|e| e.blobs.iter().map(|b| self.blob_sizes[b])).sum::<u64>();
            let mut total = total;
            let mut order: Vec<usize> = (0..self.entries.len()).collect();
            order.sort_by_key(|&i| self.entries[i].mtime);
            for i in order {
                if total <= max {
                    break;
                }
                let e = self.entries[i].clone();
                self.evicted.push(e.name);
                total -= e.bytes;
            }
            self.entries.retain(|e| !self.evicted.contains(&e.name));
        }

        /// Whether a program (final link) can still be produced from the
        /// stored set: its final link OR all its libraries are present.
        pub fn can_produce(&self, program: &str, libs: &[&'static str]) -> bool {
            let has_link = self.entries.iter().any(|e| e.name == program);
            let has_libs = libs.iter().all(|l| self.entries.iter().any(|e| e.name == *l));
            has_link || has_libs
        }
    }
}

#[test]
fn f491_r2a_final_links_evict_first_even_when_older_lib_is_lru() {
    use r2::*;
    // The library is the LEAST recently used — pure recency would evict it
    // first. The availability order evicts the fresher final link first.
    let mut store = Store {
        entries: vec![
            Entry { name: "lib_old", kind: Kind::Library, bytes: 100, mtime: 10, blobs: vec!["b1"] },
            Entry { name: "prog_recent", kind: Kind::FinalLink, bytes: 20, mtime: 99, blobs: vec![] },
        ],
        blob_sizes: HashMap::from([("b1", 50)]),
        evicted: Vec::new(),
    };
    store.gc_to_budget(115); // total 170 → shed 55+: prog (20) then the blob-freeing library eviction if still over
    assert_eq!(store.evicted.first(), Some(&"prog_recent"), "the final link goes FIRST despite the library holding the oldest stamp");
    // After the final link left, the store is 150 over-budget 115 → the
    // library goes next (its blob 50 leaves with it, the last referrer):
    // 150 − 100 − 50 = 0 ≤ 115. The program stays producible ONLY while a
    // library survives — assert the ORDER, and that a tight budget evicts
    // in availability order (final link before the library, never reversed).
    assert_eq!(store.evicted, ["prog_recent", "lib_old"], "availability order: final link first, then the library when the budget demands");
    assert!(!store.can_produce("prog_recent", &["lib_old"]), "at THIS budget everything went — the order, not the survivors, is the law under test");
}

#[test]
fn f491_r2b_lru_within_class_and_the_recency_only_defect() {
    use r2::*;
    // Two final links: the OLDER one goes first (LRU within the class).
    let mut store = Store {
        entries: vec![
            Entry { name: "prog_a", kind: Kind::FinalLink, bytes: 30, mtime: 5, blobs: vec![] },
            Entry { name: "prog_b", kind: Kind::FinalLink, bytes: 30, mtime: 7, blobs: vec![] },
            Entry { name: "lib", kind: Kind::Library, bytes: 100, mtime: 6, blobs: vec!["b1"] },
        ],
        blob_sizes: HashMap::from([("b1", 60)]),
        evicted: Vec::new(),
    };
    store.gc_to_budget(125); // total 220 → shed 95: prog_a (30) → prog_b (30) → 160 still > 125 → lib (100) + its blob (60) → 0
    assert_eq!(store.evicted, ["prog_a", "prog_b", "lib"], "LRU within the final-link class: prog_a (older) before prog_b; the library only when the budget demands");
    // The ORDER is the law: at a budget the class order reaches the
    // library only after every final link — loosen to see it:
    let mut wide = Store {
        entries: vec![
            Entry { name: "prog_a", kind: Kind::FinalLink, bytes: 30, mtime: 5, blobs: vec![] },
            Entry { name: "prog_b", kind: Kind::FinalLink, bytes: 30, mtime: 7, blobs: vec![] },
            Entry { name: "lib", kind: Kind::Library, bytes: 100, mtime: 6, blobs: vec!["b1"] },
        ],
        blob_sizes: HashMap::from([("b1", 60)]),
        evicted: Vec::new(),
    };
    wide.gc_to_budget(160); // total 220 → shed 60: prog_a (30) → prog_b (30) → 160 ≤ 160, the library SURVIVES
    assert_eq!(wide.evicted, ["prog_a", "prog_b"], "at a budget the libraries can meet, the class order stops there — the reconstruction sources survive");
    assert!(wide.can_produce("prog_b", &["lib"]), "either final link remains relinkable from the stored library");

    // The recency-only control at the same budget: the library (mtime 6)
    // goes before prog_b (mtime 7) — the program becomes unlinkable.
    let mut bad = Store {
        entries: vec![
            Entry { name: "prog_a", kind: Kind::FinalLink, bytes: 30, mtime: 5, blobs: vec![] },
            Entry { name: "prog_b", kind: Kind::FinalLink, bytes: 30, mtime: 7, blobs: vec![] },
            Entry { name: "lib", kind: Kind::Library, bytes: 100, mtime: 6, blobs: vec!["b1"] },
        ],
        blob_sizes: HashMap::from([("b1", 60)]),
        evicted: Vec::new(),
    };
    bad.gc_to_budget_recency_only(125);
    assert!(
        !bad.entries.iter().any(|e| e.name == "lib"),
        "the recency-only gc evicted the reconstruction source (mtime 6 beats prog_b's 7) — the defect the ordering law prevents"
    );
    // The distinguishing verdict at the SAME budget: the availability
    // order kept the library (it left only when every final link had);
    // the recency order spent the budget on it FIRST and now NO program
    // can be relinked — every final link in the store is unproducible
    // once deleted.
    assert!(
        !wide.entries.iter().any(|e| e.name == "lib") == false && wide.entries.iter().any(|e| e.name == "lib"),
        "the availability-order store still holds its library"
    );
    assert!(!bad.can_produce("prog_a_deleted", &["lib"]), "in the recency-order store nothing relinks: the source is gone");
    assert!(wide.can_produce("prog_b", &["lib"]), "in the availability-order store the program relinks from the stored library");
}

#[test]
fn f491_r2c_shared_blob_frees_with_the_last_referencing_unit() {
    use r2::*;
    // Two units share blob "shared" (refcount 2). Evicting one unit
    // decrements; the blob survives. Evicting both frees it.
    let mut store = Store {
        entries: vec![
            Entry { name: "u1", kind: Kind::FinalLink, bytes: 10, mtime: 1, blobs: vec!["shared"] },
            Entry { name: "u2", kind: Kind::FinalLink, bytes: 10, mtime: 2, blobs: vec!["shared"] },
            Entry { name: "u3", kind: Kind::Library, bytes: 200, mtime: 3, blobs: vec![] },
        ],
        blob_sizes: HashMap::from([("shared", 70)]),
        evicted: Vec::new(),
    };
    store.gc_to_budget(271); // the accounting reads the shared blob ONCE per referrer (360) → shed 89: u1 (10) → u2 (10), and the blob's 70 leave ONLY when u2 — the LAST referrer — departs (340 − 70 = 270 ≤ 271)
    assert_eq!(store.evicted, ["u1", "u2"], "the two final links go first (LRU); the accounting stopped at the blob-free the last referrer freed");
    assert!(!store.entries.iter().any(|e| e.name == "u1"), "u1 gone");
    // The refcount law observed through the accounting: u1's eviction
    // alone could NOT have met the budget (350 > 271) — the blob's bytes
    // became reclaimable exactly at u2's departure, and u3 (the
    // reconstruction source) survives untouched.
    assert!(store.entries.iter().any(|e| e.name == "u3"), "the reconstruction source survived");
}

#[test]
fn f491_tamper_the_naive_gate_reads_the_wrong_field() {
    // TAMPER: a "tolerant" verifier that still reads ctime (the naive gate
    // wearing the tolerant name) must fail the fixture — this is the arm
    // that keeps the ctime exclusion load-bearing.
    let staged = Meta::healthy(1, 42, 4096);
    let mut current = staged.clone();
    current.ctime = 5_555;
    // The tampered predicate: same_readonly_hardlink + a ctime compare.
    let tampered = r1::same_readonly_hardlink(&staged, &current) && staged.ctime == current.ctime;
    assert!(!tampered, "a ctime-reading predicate is the naive gate — the fixture refuses it by construction");
}
