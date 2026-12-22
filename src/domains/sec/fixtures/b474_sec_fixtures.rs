//! Batch 474 sec fixture preflight — the perence distill's tranche-1 sec
//! half (Plan 452 / Research 486). Source: PcificLtd/perence @
//! `72e5739f161b5900a9305ee667d2bcfee42be761` (MIT — Pcific Marketplaces
//! Ltd; the repo self-describes as under active architectural overhaul
//! until V12 is tagged, so the pin is load-bearing; T0 shallow clone
//! `.raw/perence` 2026-12-08, HEAD == pin VERIFIED; quotes byte-verified
//! at the pin: `crates/qwen4-cache/src/run_fence.rs` :1-14 the module
//! doc, :21-47 the ticket/admission/deletion/floor docs, :83-135
//! `admit/delete/admits/prune_expired`). Original plain-Rust synthesis —
//! the deletion-fence LAW re-authored as a neutral run-cache store
//! model, never upstream code, std spellings only, no external deps.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b474_sec_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms (R2 `deletion-fence-cache-commit-gate`):
//! - `f474_r2a` THE COMMIT-AFTER-DELETE WINDOW: the unfenced store's late
//!   commit RECREATES a deleted run; the fenced store refuses it (the
//!   ticket predates the deletion stamp).
//! - `f474_r2b` THE TOMBSTONE READ-FENCE: a newly admitted request of a
//!   deleted run is refused cache access for the window; after the
//!   window a NEW ticket commits while the old one never does.
//! - `f474_r2c` THE MONOTONIC FLOOR: pruning an expired tombstone folds
//!   its stamp into the floor — a ticket OLDER than the floor is refused
//!   (a lost save, never a resurrected run); a ticket at/above commits.
//! - `f474_r2d` THE TAMPER (the falsifier): a commit path that skips the
//!   fence re-check resurrects the deleted run while the gated path
//!   still refuses — pinning WHY the check is load-bearing (the check
//!   and the write are one critical section).
//! - `f474_r2e` TENANTS NEVER SHARE A RUN: a deletion fences only its own
//!   (tenant, run) — the other tenant's ticket commits untouched.

// ================================================================ the model
//
// A run-keyed cache store with THREE fence sites. `Fence` is the shared
// deletion record (in production one mutex covers it and every store
// consults it under the committing store's OWN lock, so the re-check
// and the write are one critical section); `Store` is one committing
// store. Ticks stand in for `Instant` so the arms stay deterministic.

use std::collections::HashMap;

/// Ticket an admission takes: the fence's deletion count at admit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Ticket(u64);

/// What `admit` decides for a request of (tenant, run).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Admission {
    /// The run is live; commits must present this ticket.
    Live(Ticket),
    /// The run was deleted within the tombstone window: serve it
    /// WITHOUT caches.
    Deleted,
}

/// One deletion record: the stamp + the tombstone window.
#[derive(Debug, Clone, Copy)]
struct Deletion {
    /// Generation the deletion advanced the fence to.
    stamp: u64,
    /// The tombstone lives until this tick (exclusive).
    tombstone_until_tick: u64,
}

/// The shared deletion fence: per-(tenant, run) deletion generations
/// plus their tombstones, with the monotonic floor over pruned stamps.
#[derive(Debug)]
struct Fence {
    /// Deletions so far; the generation a new admission receives.
    epoch: u64,
    /// Newest stamp pruned so far. A ticket older than it may predate a
    /// deletion whose record is gone — refused: a lost save, never a
    /// resurrected run.
    floor: u64,
    /// Per-(tenant, run) deletion records, stamped whether or not
    /// anything was stored yet.
    runs: HashMap<(String, String), Deletion>,
    /// The tombstone window (ticks): must cover the longest lifetime
    /// anything a run caches can have.
    tombstone_ticks: u64,
}

impl Fence {
    /// SITE 1 — admit: the tombstone arm while the window lives,
    /// otherwise a ticket for the request's later commits.
    fn admit(&self, tenant: &str, run: &str, now: u64) -> Admission {
        match self.runs.get(&(tenant.to_owned(), run.to_owned())) {
            Some(d) if d.tombstone_until_tick > now => Admission::Deleted,
            _ => Admission::Live(Ticket(self.epoch)),
        }
    }

    /// SITE 2 — delete: advance the epoch and STAMP the (tenant, run)
    /// (whether or not anything was stored yet), tombstoning it for the
    /// window.
    fn delete(&mut self, tenant: &str, run: &str, now: u64) {
        self.epoch += 1;
        let stamp = self.epoch;
        self.runs.insert(
            (tenant.to_owned(), run.to_owned()),
            Deletion {
                stamp,
                tombstone_until_tick: now + self.tombstone_ticks,
            },
        );
    }

    /// SITE 3 — the commit gate: no deletion of the run happened after
    /// the ticket was admitted, and the ticket is not older than the
    /// pruned floor. The committing store calls this UNDER ITS OWN LOCK
    /// immediately before the write — the check and the write are one
    /// critical section; checking earlier is the defect.
    fn admits(&self, tenant: &str, run: &str, ticket: Ticket) -> bool {
        ticket.0 >= self.floor
            && self
                .runs
                .get(&(tenant.to_owned(), run.to_owned()))
                .is_none_or(|d| d.stamp <= ticket.0)
    }

    /// Drops expired tombstones; the floor absorbs their stamps so a
    /// pruned deletion keeps fencing the tickets it predates.
    fn prune_expired(&mut self, now: u64) -> usize {
        let before = self.runs.len();
        let mut floor = self.floor;
        self.runs.retain(|_, d| {
            let keep = d.tombstone_until_tick > now;
            if !keep {
                floor = floor.max(d.stamp);
            }
            keep
        });
        self.floor = floor;
        before - self.runs.len()
    }
}

/// One committing store: the fence re-check and the write are adjacent
/// inside `commit` (in production the store's own mutex guards both, so
/// the critical section is real).
#[derive(Debug)]
struct Store {
    fence: Fence,
    /// The cached runs.
    runs: HashMap<(String, String), String>,
}

impl Store {
    fn new(tombstone_ticks: u64) -> Self {
        Self {
            fence: Fence {
                epoch: 0,
                floor: 0,
                runs: HashMap::new(),
                tombstone_ticks,
            },
            runs: HashMap::new(),
        }
    }

    /// SITE 1.
    fn admit(&self, tenant: &str, run: &str, now: u64) -> Admission {
        self.fence.admit(tenant, run, now)
    }

    /// SITE 2 — stamp + tombstone, then evict what is stored at this
    /// instant.
    fn delete(&mut self, tenant: &str, run: &str, now: u64) {
        self.fence.delete(tenant, run, now);
        self.runs.remove(&(tenant.to_owned(), run.to_owned()));
    }

    /// The tombstone READ fence: a newly admitted request of a deleted
    /// run is refused cache access for the window.
    fn read_admitted(&self, admission: Admission, tenant: &str, run: &str) -> Option<String> {
        match admission {
            Admission::Deleted => None,
            Admission::Live(_) => self.runs.get(&(tenant.to_owned(), run.to_owned())).cloned(),
        }
    }

    /// SITE 3 — commit: re-check ticket vs stamp UNDER THE STORE'S OWN
    /// LOCK immediately before the write. A refusal is a LOST SAVE,
    /// never a resurrected run.
    fn commit(&mut self, tenant: &str, run: &str, ticket: Ticket, answer: String) -> bool {
        if !self.fence.admits(tenant, run, ticket) {
            return false;
        }
        self.runs
            .insert((tenant.to_owned(), run.to_owned()), answer);
        true
    }

    /// The TAMPER arm's helper: a commit path that SKIPS the re-check —
    /// present so the fixture can pin WHY the check is load-bearing.
    fn commit_ungated(&mut self, tenant: &str, run: &str, answer: String) {
        self.runs
            .insert((tenant.to_owned(), run.to_owned()), answer);
    }
}

// ================================================================ arms

/// The UNFENCED twin for arm a: admission carries no ticket, the commit
/// has no re-check, the read has no tombstone.
#[derive(Debug, Default)]
struct UnfencedStore {
    runs: HashMap<(String, String), String>,
}

impl UnfencedStore {
    /// No ticket: the admission decides nothing the commit can check.
    fn admit(&self, _tenant: &str, _run: &str) -> bool {
        true
    }

    fn read(&self, tenant: &str, run: &str) -> Option<String> {
        self.runs.get(&(tenant.to_owned(), run.to_owned())).cloned()
    }

    fn commit(&mut self, tenant: &str, run: &str, answer: String) {
        self.runs
            .insert((tenant.to_owned(), run.to_owned()), answer);
    }

    fn delete(&mut self, tenant: &str, run: &str) {
        self.runs.remove(&(tenant.to_owned(), run.to_owned()));
    }
}

#[test]
fn f474_r2a_the_commit_after_delete_window() {
    // BUGGY: the late commit (admitted before the delete, landing after
    // it) RECREATES the deleted run with a fresh lifetime.
    let mut s = UnfencedStore::default();
    assert!(s.admit("acme", "r"));
    s.commit("acme", "r", "first".to_string()); // the saver's first save
    s.delete("acme", "r"); // DELETE acknowledged: evicts what is stored
    assert_eq!(s.read("acme", "r"), None, "the delete evicted the run");
    s.commit("acme", "r", "stale".to_string()); // the saver finishes LATE
    assert_eq!(
        s.read("acme", "r"),
        Some("stale".to_string()),
        "the unfenced commit recreated the deleted run"
    );

    // FIXED: the same window with the fence — the ticket predates the
    // deletion stamp, so the commit is refused.
    let mut f = Store::new(10);
    let Admission::Live(t) = f.admit("acme", "r", 0) else {
        panic!("the run is live before any deletion");
    };
    assert!(f.commit("acme", "r", t, "first".to_string()));
    f.delete("acme", "r", 1); // DELETE acknowledged
    assert!(
        !f.commit("acme", "r", t, "stale".to_string()),
        "the ticket predates the deletion stamp — refused"
    );
    assert_eq!(
        f.read_admitted(f.admit("acme", "r", 2), "acme", "r"),
        None,
        "the tombstone hides the deleted run's caches"
    );
}

#[test]
fn f474_r2b_the_tombstone_read_fence() {
    let mut f = Store::new(10);
    let Admission::Live(t) = f.admit("acme", "r", 0) else {
        panic!("the run is live before any deletion");
    };
    assert!(f.commit("acme", "r", t, "cached".to_string()));
    f.delete("acme", "r", 1);
    // A NEWLY admitted request of the deleted run is refused cache
    // access while the tombstone lives:
    assert_eq!(f.admit("acme", "r", 2), Admission::Deleted);
    assert_eq!(
        f.read_admitted(Admission::Deleted, "acme", "r"),
        None,
        "nothing the run cached before the deletion is read again"
    );
    // After the window a new admission is live again — and its NEW
    // ticket commits while the old one never does:
    let Admission::Live(t2) = f.admit("acme", "r", 11) else {
        panic!("the tombstone expired at tick 11");
    };
    assert_ne!(t, t2, "a new admission takes a new ticket");
    assert!(f.commit("acme", "r", t2, "fresh".to_string()));
    assert!(
        !f.commit("acme", "r", t, "stale".to_string()),
        "the deletion stamps newer than the old ticket — it never commits"
    );
    assert_eq!(
        f.read_admitted(f.admit("acme", "r", 11), "acme", "r"),
        Some("fresh".to_string())
    );
}

#[test]
fn f474_r2c_the_monotonic_floor_survives_pruning() {
    let mut f = Store::new(10);
    let Admission::Live(old) = f.admit("acme", "r", 0) else {
        panic!("live");
    };
    f.delete("acme", "r", 1); // stamp 1, tombstone until tick 11
    assert_eq!(f.fence.prune_expired(5), 0, "the tombstone still lives");
    assert_eq!(
        f.fence.prune_expired(11),
        1,
        "the expired tombstone is pruned"
    );
    // The record is GONE — but the floor absorbed its stamp (1), so the
    // ticket from BEFORE the deletion is refused: a lost save, never a
    // resurrected run.
    assert!(f.fence.floor >= 1, "the floor absorbed the pruned stamp");
    assert!(
        !f.commit("acme", "r", old, "resurrected".to_string()),
        "a ticket older than the floor predates a deletion whose record is gone"
    );
    // A ticket at/above the floor (taken AFTER the deletion) commits:
    let Admission::Live(newer) = f.admit("acme", "r", 11) else {
        panic!("live after the window");
    };
    assert!(f.commit("acme", "r", newer, "fresh".to_string()));
}

#[test]
fn f474_r2d_tamper_a_commit_without_the_recheck_resurrects() {
    let mut f = Store::new(10);
    let Admission::Live(t) = f.admit("acme", "r", 0) else {
        panic!("live");
    };
    assert!(f.commit("acme", "r", t, "first".to_string()));
    f.delete("acme", "r", 1);
    // The falsifier: skip `admits` and write directly — the deleted run
    // is RESURRECTED, which is exactly what the check prevents:
    f.commit_ungated("acme", "r", "resurrected".to_string());
    assert!(
        !f.commit("acme", "r", t, "again".to_string()),
        "the gated path still refuses — only the ungated bypass landed"
    );
    assert_eq!(
        f.read_admitted(f.admit("acme", "r", 11), "acme", "r"),
        Some("resurrected".to_string()),
        "the ungated commit recreated the deleted run — the re-check is \
         load-bearing, and it must sit INSIDE the commit's critical section"
    );
}

#[test]
fn f474_r2e_tenants_never_share_a_run() {
    let mut f = Store::new(10);
    let Admission::Live(acme) = f.admit("acme", "r", 0) else {
        panic!("live");
    };
    let Admission::Live(globex) = f.admit("globex", "r", 0) else {
        panic!("live");
    };
    f.delete("acme", "r", 1); // deletes acme's run, nothing else
    assert!(!f.commit("acme", "r", acme, "stale".to_string()));
    assert!(
        f.commit("globex", "r", globex, "fine".to_string()),
        "the other tenant's ticket is untouched — (tenant, run) is the key"
    );
}
