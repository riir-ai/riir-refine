//! Entries slice 04 of 04 — rules 125–135 of 135 — moved VERBATIM from the
//! former corpus.rs monolith (2026-12-11 split, scripted by
//! `scripts/split_sec_corpus.py`). Append new batches to the
//! LAST slice or open a new one past ~1800 lines.

use crate::domains::sec::{SecFamily, SecRule};

/// Data table, not logic — grows with distillation batches.
#[allow(clippy::too_many_lines)]
pub(super) fn entries() -> Vec<SecRule> {
    vec![

        // ══ deletion-fence-cache-commit-gate (InputValidation; suggest-only; Batch 474) ══
        SecRule {
            rule_id: "deletion-fence-cache-commit-gate".to_string(),
            sec_concept: "a DELETE-ACKNOWLEDGED run's caches must never be RE-CREATED or RE-READ: a request is admitted, then generates, and only THEN does a background saver, a blind seal, or an index publish what it cached — so every async writer's COMMIT path needs a fence re-check at the write, never a check at admission alone. THE CLASS: a correctness-at-a-state-boundary law (the B423/B420 discipline class — an admission credential that went stale flows unchecked into a state-mutating sink); family InputValidation because the sink is the COMMIT and the credential is the pre-delete ticket, NOT crypto or secret-handling. SOURCE (PcificLtd/perence @ `72e5739f161b5900a9305ee667d2bcfee42be761`, MIT — Pcific Marketplaces Ltd; the repo self-describes as under active architectural overhaul until V12 is tagged, so the pin is load-bearing; T0 shallow clone `.raw/perence` 2026-12-08, HEAD == pin VERIFIED, quotes byte-verified at the pin): crates/qwen4-cache/src/run_fence.rs:1-2 verbatim — 'Run deletion fence: keeps work admitted before `DELETE /v1/cache/run/{id}` from writing the run's caches again after the deletion was acknowledged.' + :4-9 the window verbatim — 'A request is admitted, then generates, and only then does a background saver, a blind seal, or the vision index publish what it cached. A deletion that lands in between evicts what is stored at that instant, so a commit that follows it would recreate the run with a fresh lifetime. Every admission therefore takes a [`RunGeneration`] ticket, every deletion stamps its `(tenant, run)` with a newer generation (whether or not anything was stored yet), and every store checks the ticket against the stamp under its own lock just before it commits.' + :11-13 the read fence verbatim — 'The same record is the run's tombstone: for `tombstone_lifetime` after a deletion, newly admitted requests of the run are refused cache access, so nothing the run cached before the deletion is read again either.' + :45-47 the floor doc verbatim — 'Newest stamp pruned so far. A ticket older than it may predate a deletion whose record is gone, so it is refused (a lost save, never a resurrected run).' + :108-111 the ONE-CRITICAL-SECTION law verbatim — 'Call under the committing store's lock, after the store's own state is checked, so a deletion either precedes this check or evicts the committed entry afterwards.' THE ATOM — the THREE-SITE discipline: (1) TICKET-AT-ADMIT — `RunGeneration` is 'Ticket an admission takes: the fence's deletion count when the request was admitted' (`RunAdmission::Live(ticket)`; the other arm is the tombstone speaking: 'The run was deleted within the tombstone lifetime: serve the request without caches.'); (2) STAMP-AT-DELETE — the deletion advances the fence's epoch ('Number of deletions so far; the generation a new admission receives') and records `Deletion { stamp, tombstone_until }` where the stamp is 'Generation the deletion advanced the fence to' — stamped WHETHER OR NOT ANYTHING WAS STORED YET; (3) CHECK-AT-COMMIT — every committing store re-checks ticket vs stamp under ITS OWN LOCK immediately before the write (`ticket >= floor && no deletion of the run stamped after the ticket`); the check and the write are ONE critical section, and checking EARLIER is the defect — the source's gate answers only 'no deletion of the run happened after it was admitted'. TWO GUARDS ride the same record: the tombstone READ-fence (a newly admitted request of a deleted run is refused cache access for the window — `tombstone_lifetime` 'must cover the longest lifetime anything a run caches can have, so a tombstone outlives every copy the deletion could not reach') and the MONOTONIC FLOOR (pruning an expired tombstone folds its stamp into `floor` — the newest stamp pruned so far — so a ticket older than the floor predates a deletion whose record is gone and is REFUSED: a lost save, never a resurrected run; the floor is why tombstones can be PRUNED safely instead of kept forever). RUST SHAPE: `RunGeneration(u64)` ticket (PartialOrd — the floor comparison), `RunAdmission::{Live(ticket), Deleted}`, `Deletion { stamp, tombstone_until }`, `FenceState { epoch, floor, runs: HashMap<(tenant, run), Deletion> }` behind one mutex with poison-recovery ('Every mutation leaves the state consistent, so a panicked holder cannot corrupt it'), and the fence SHARED by the HTTP layer and every store ('Shared by the HTTP layer (admission and deletion) and every store that commits run-keyed state'). REGIME: multi-store caches keyed by a DELETABLE identity where async writers commit AFTER the delete can land (run caches, session stores, artifact indexes with revoke, checkpoint stores). ANTI-REGIMES: single-owner stores where the delete IS the write (no concurrent commit window to fence); fences checked at ADMISSION time only (the gap the source closes is COMMIT time — an admission-time check leaves the late-commit window open); generation tokens WITHOUT the tombstone (stale state is replaced, but deleted state can be RE-CREATED by a late commit with a fresh lifetime); tombstones kept forever (the floor exists so they can be pruned safely). ⛔ ADJUDICATION (both directions, in-rule): `generation-token-invalidates-stale-async-results` (rust_perf entries_130, B462) — Direction 1 COMPOSE: the token rule invalidates STALE RESULTS in flight (a late result for a deleted-and-recreated state is dropped as expected), but without a tombstone + commit-time re-check a post-delete commit can RE-CREATE the deleted identity with a fresh lifetime; the fence adds what the token lacks — deletion is a first-class STAMPED event with a read-fence window, and the gate sits at the WRITE under the store's lock, not at result application. Direction 2 COMPOSE: the fence's monotonic floor is the token rule's monotone-epoch law at the DELETION plane (bumping a key's token on recreation ≈ the fence's epoch advancing per deletion), but the fence's THIRD site — the tombstone READ-fence refusing even cache READS of the deleted run for `tombstone_lifetime` — is absent from the token rule (its stale results drop silently as expected, never refused-at-read for a window). Distinct rules, cite never merge. Also cited (live greps 2026-12-08, 3+ vocabularies `tombstone|generation token|deletion fence|monotonic floor|revoke` across sec + rust_perf + kernel_opt): `account-revival-tombstone-close-discipline` (sec, B424) owns the ledger-ACCOUNT tombstone lifecycle (a permanent nonzero magic distinct from every live magic) — THIS owns the cache-COMMIT fence over deletable identities; rust_perf B464 `reaped-id-retention-exceeds-peer-timeout` (entries_132) is the same BOUNDED-RETENTION-WINDOW discipline (remember only as long as a late arrival could still arrive, then prune — the fence's `tombstone_lifetime` + `prune_expired` at the cache plane) and B464 `withdrawn-supply-revoked-from-offer` (entries_132) the same late-arrival refusal class at the offer plane — adjacent planes, cite never merge. UPSTREAM: present at the pin — decision content (a from-scratch engine's own run-cache discipline, their design not a bug fix); the P113 fix-space check is N/A (never a PR lead). Suggest-only: the tombstone window and the destructive-delete set are the application's contract (the window is derived: 'Tombstones live as long as the longest blind run, [`MAX_RUN_TTL_SECS`]'). Detector: none at landing (the three-site placement is call-graph + concurrency knowledge; vocabulary-gated, deferred). Fixture: `fixtures/b474_sec_fixtures.rs` f474_r2a-r2e (the commit-after-delete window — the unfenced late commit recreates the run while the fenced one refuses with the ticket-vs-stamp mismatch; the tombstone read-fence; the monotonic floor after pruning; the tamper — a commit path that skips the re-check resurrects the deleted run, pinning WHY the check is load-bearing; tenants never share a run). Batch 474 / Plan 452 / Research 486 (perence @ 72e5739f, MIT — the fixture is an original synthesis, standalone-compiled AND executed). FACE (Batch 552, Plan 535 / Research 535 — the unlink-first reachability arm, count-neutral): defilantech/metal-virtio @ `39d1bfc6` (Apache-2.0; T0 clone HEAD == pin EXACT 2026-12-17, quotes byte-verified at the pin) — VirtioGPU.swift:281 verbatim: \"Out of the table first, so no new command can reference it. In-flight GPU work keeps its MTLBuffer alive (retained references). The pages are released when `res` goes away, which only happens once no guest mapping remains.\" — the UNLINK-FIRST arm of this rule's fence discipline at the resource plane: the table removal IS the fence (no NEW reference can form past it), in-flight work is the tombstone window (the retained pages outlive the handle exactly as `tombstone_until` outlives the delete), and the actual release is reachability-pinned (only when no guest mapping remains — the floor's \"ticket older than the floor predates a deletion\" arm at the mapping count). Compose never merge: THIS rule owns the commit-time fence over deletable cache identities; the face's arm owns the resource-handle table where unlink-first IS the fence and lifetime is mapping-pinned. Plan 535 / Research 535 / Batch 552.".to_string(),
            buggy_code: r#"// NAIVE: a run-keyed cache store whose DELETE evicts what is stored at
// that instant — and nothing else. A saver admitted before the delete
// commits AFTER it and recreates the run with a fresh lifetime; the
// read path has no tombstone, so the deleted run's caches are readable
// again the moment the late commit lands.
#![allow(dead_code)]

#[derive(Clone)]
struct CachedRun {
    answer: String,
}

struct RunCache {
    runs: std::collections::HashMap<(String, String), CachedRun>,
}

impl RunCache {
    // The admission decides nothing the commit can check later — no
    // ticket is taken, so there is nothing to re-check at commit time.
    fn admit(&self, _tenant: &str, _run: &str) {}

    fn read(&self, tenant: &str, run: &str) -> Option<String> {
        // THE DEFECT: no tombstone — a deleted run's caches are readable.
        self.runs
            .get(&(tenant.to_owned(), run.to_owned()))
            .map(|c| c.answer.clone())
    }

    // The background saver's commit: admitted at request time, called
    // after generation finished — possibly after a delete.
    fn commit(&mut self, tenant: &str, run: &str, answer: String) {
        // THE DEFECT: no fence re-check — the commit lands whatever the
        // admission decided, recreating a deleted run.
        self.runs.insert(
            (tenant.to_owned(), run.to_owned()),
            CachedRun { answer },
        );
    }

    // The DELETE: evicts what is stored at this instant, and that is
    // all it does — the late commit follows it.
    fn delete(&mut self, tenant: &str, run: &str) {
        self.runs.remove(&(tenant.to_owned(), run.to_owned()));
    }
}

#[test]
fn a_late_commit_recreates_a_deleted_run() {
    let mut cache = RunCache { runs: std::collections::HashMap::new() };
    cache.admit("acme", "r");
    cache.commit("acme", "r", "first".into()); // the saver's first save
    cache.delete("acme", "r"); // DELETE acknowledged: the run is gone
    cache.commit("acme", "r", "stale".into()); // the saver finishes late
    // The deleted run exists AGAIN with a fresh lifetime — and reads:
    assert_eq!(
        cache.read("acme", "r"),
        Some("stale".into()),
        "a commit admitted before the delete recreated the deleted run"
    );
}
"#.to_string(),
            fixed_code: r#"// FIXED: the three-site fence. Admit takes a TICKET (the fence's
// deletion count at admit) or the tombstone refusal; delete STAMPS the
// (tenant, run) with a newer generation — whether or not anything was
// stored yet — and tombstones it for the window; commit RE-CHECKS the
// ticket against the stamp UNDER THE STORE'S OWN LOCK immediately
// before the write (the check and the write are one critical section).
// The monotonic floor survives tombstone pruning, and the tombstone is
// the READ fence too.
#![allow(dead_code)]

use std::collections::HashMap;

/// Ticket an admission takes: the fence's deletion count at admit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Ticket(u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Admission {
    /// The run is live; commits must present this ticket.
    Live(Ticket),
    /// Deleted within the tombstone window: serve without caches.
    Deleted,
}

#[derive(Debug, Clone, Copy)]
struct Deletion {
    stamp: u64,
    tombstone_until_tick: u64,
}

#[derive(Debug)]
struct Fence {
    epoch: u64, // deletions so far; the generation a new admission receives
    floor: u64, // newest stamp pruned so far
    runs: HashMap<(String, String), Deletion>,
    tombstone_ticks: u64,
}

impl Fence {
    fn admit(&self, tenant: &str, run: &str, now: u64) -> Admission {
        match self.runs.get(&(tenant.to_owned(), run.to_owned())) {
            Some(d) if d.tombstone_until_tick > now => Admission::Deleted,
            _ => Admission::Live(Ticket(self.epoch)),
        }
    }

    fn delete(&mut self, tenant: &str, run: &str, now: u64) {
        self.epoch += 1;
        let stamp = self.epoch;
        self.runs.insert(
            (tenant.to_owned(), run.to_owned()),
            Deletion { stamp, tombstone_until_tick: now + self.tombstone_ticks },
        );
    }

    // SITE 3: call under the committing store's lock, after the store's
    // own state is checked — a deletion either precedes this check or
    // evicts the committed entry afterwards.
    fn admits(&self, tenant: &str, run: &str, ticket: Ticket) -> bool {
        ticket.0 >= self.floor
            && self
                .runs
                .get(&(tenant.to_owned(), run.to_owned()))
                .map_or(true, |d| d.stamp <= ticket.0)
    }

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

struct RunCache {
    fence: Fence, // shared with the HTTP layer in production
    runs: HashMap<(String, String), String>,
}

impl RunCache {
    // SITE 1 — admit: the ticket (or the tombstone refusal).
    fn admit(&self, tenant: &str, run: &str, now: u64) -> Admission {
        self.fence.admit(tenant, run, now)
    }

    // SITE 2 — delete: stamp + tombstone, then evict this instant.
    fn delete(&mut self, tenant: &str, run: &str, now: u64) {
        self.fence.delete(tenant, run, now);
        self.runs.remove(&(tenant.to_owned(), run.to_owned()));
    }

    // The tombstone READ fence: a newly admitted request of a deleted
    // run is refused cache access for the window.
    fn read_admitted(&self, admission: Admission, tenant: &str, run: &str) -> Option<String> {
        match admission {
            Admission::Deleted => None,
            Admission::Live(_) => {
                self.runs.get(&(tenant.to_owned(), run.to_owned())).cloned()
            }
        }
    }

    // SITE 3 — commit: re-check ticket vs stamp UNDER THE STORE'S OWN
    // LOCK immediately before the write; a refusal is a LOST SAVE.
    fn commit(&mut self, tenant: &str, run: &str, ticket: Ticket, answer: String) -> bool {
        if !self.fence.admits(tenant, run, ticket) {
            return false;
        }
        self.runs.insert((tenant.to_owned(), run.to_owned()), answer);
        true
    }
}

#[test]
fn the_fenced_store_refuses_the_late_commit_and_the_deleted_read() {
    let mut cache = RunCache {
        fence: Fence { epoch: 0, floor: 0, runs: HashMap::new(), tombstone_ticks: 10 },
        runs: HashMap::new(),
    };
    let ticket = match cache.admit("acme", "r", 0) {
        Admission::Live(t) => t,
        Admission::Deleted => panic!("live before any deletion"),
    };
    assert!(cache.commit("acme", "r", ticket, "first".into()));
    cache.delete("acme", "r", 1); // DELETE acknowledged
    // The late commit (admitted before, landing after) is REFUSED:
    assert!(!cache.commit("acme", "r", ticket, "stale".into()));
    // The tombstone read-fence refuses the deleted run's caches:
    assert_eq!(cache.admit("acme", "r", 2), Admission::Deleted);
    assert_eq!(cache.read_admitted(Admission::Deleted, "acme", "r"), None);
    // Pruning absorbs the stamp into the floor; the old ticket stays
    // refused even after the record is gone (a lost save, never a
    // resurrected run), while a NEW admission commits again:
    assert_eq!(cache.fence.prune_expired(11), 1);
    assert!(!cache.commit("acme", "r", ticket, "resurrected".into()));
    let fresh = match cache.admit("acme", "r", 11) {
        Admission::Live(t) => t,
        Admission::Deleted => panic!("the tombstone expired"),
    };
    assert!(cache.commit("acme", "r", fresh, "fresh".into()));
}
"#.to_string(),
            family: SecFamily::InputValidation,
        },

        // ══ histogram-bucket-bounds-monotonic-unvalidated (InputValidation; suggest-only; Batch 482) ══
        SecRule {
            rule_id: "histogram-bucket-bounds-monotonic-unvalidated".to_string(),
            sec_concept: "a metric CONSTRUCTOR whose semantic contract depends on INPUT ORDER must validate that order at construction — a histogram built from caller-supplied bucket bounds that are never checked for MONOTONICITY or DUPLICATES silently mis-classifies every later observation and emits a spec-invalid wire form downstream. Measured at prometheus/client_rust @ `d363408a0bb780765e9e9f32a75bba0c3e51500a` (dual Apache-2.0/MIT, v0.26.0, the canonical Rust Prometheus client; T0 shallow clone 2026-12-10, HEAD == pin, quotes byte-verified at the pin; UPSTREAM ABSENT — a clean open fix space, outbound-PR eligible, no PR act from this lane): `Histogram::new` filters non-finite bounds and appends `f64::INFINITY` but NEVER sorts, dedups, or asserts (no assert, no debug_assert; the docstring cites client_golang for the +Inf convention and says nothing about ordering). The harm is TWO-SIDED and both sides are silent: (1) `observe_classic` (src/metrics/histogram.rs:551-560) picks the bucket as `find(… upper_bound >= &v)` IN VEC ORDER — an unsorted input like [100.0, 10.0] classifies observe(50.0) into the 100.0 bucket (the first bound ≥ v in storage order), and every observation of [10.0, 100.0) values lands in the WRONG bucket; (2) `encode_histogram` (src/encoding/prometheus_text.rs:262-287) accumulates cumulative counts IN VEC ORDER and emits the `le` ladder in vec order — a non-ascending `le` sequence, which the Prometheus/OpenMetrics text formats REQUIRE ascending (a downstream cumulative-delta consumer derives NEGATIVE bucket counts). The harm scope is CALLER-SUPPLIED bounds only (verdict gate condition C2): the built-in helpers (`exponential_buckets`, `linear_buckets`) produce sorted output — the failure scenario is hand-built arrays/iterators, exactly the input a config file or user code supplies. The ecosystem contrast: client_golang documents and panics on non-increasing buckets (UNVERIFIED here — never the load-bearing citation; the ascending-`le` format requirement is). THE LAW: a constructor whose downstream semantics depend on input order validates that order at the boundary — refuse loud (typed error), or sort+dedup with the reorder DISCLOSED — never silent acceptance. Suggest-only: the fix must invent a validation arm the fn may not have (a Result path or an assert); sort-vs-refuse is the application's contract. Honest recall limits: constructors taking `impl IntoIterator<Item = f64>` bounds only; the generic-validator shapes (bounds flowing through a generic `IntoIterator`) resolve at the same construction site. REGIME: any metric/aggregate constructor whose encoder or classifier derives orderings from caller-supplied sequences (histogram bounds, bucket ladders, range partitions, axis breaks). ANTI-REGIMES: constructors that already sort/validate (client_golang's own; the corpus's `derived_property_validate` class — property OF DATA, not order of CONSTRUCTION INPUT); helpers with provably-sorted output; orders that are semantically free (insertion-order label sets — the exposition order is unconstrained there). DEDUP (live greps 2026-12-10 at landing HEAD, 3+ vocabularies, sec + rust_perf): `monotonic|ascending` → counter-epoch senses only (the nvdriver slot-token epoch, the deletion-floor — no bounds-order owner); `constructor.*valid|unvalidated constructor` → sec's constructor families own OTHER sinks (`length-prefix-validate-before-alloc` io alloc, `unvalidated-egress-url` egress, `untrusted-keyed-state-unbounded` state growth, `derived_property_validate` data properties) — zero bounds-monotonicity owner. UPSTREAM: ABSENT at the pin (verified in-source; the upstream state check per the P113 law — the client_golang contrast recorded as the ecosystem norm, unverified). Detector: none at landing (the harm needs the encode-side ORDER relation — a parse-only pass cannot prove a vec is consumed in order by a later encoder; vocabulary-gated, deferred). Fixture: fixtures/b482_sec_fixtures.rs f482_r2a-r2d (the sorted control, the mis-classification arm, the duplicate-bounds arm, the tamper — the downstream cumulative-delta consumer reads negative counts from the non-ascending ladder while the validated constructor refused up front). Plan 461 / Research 495 (gate session 8a075fb0 round-1 AGREE, condition C2 = this scope narrowing). Batch 482. FACE (Batch 580, Plan 579 / Research 585 — the wire resource-layout interval instance, count-neutral — cloudflareresearch/infire @ `eab00796` Apache-2.0): the same order-validation-at-construction law this rule owns, at a resource-ownership boundary (RDMA page exclusivity across ranks) instead of metric semantics. infire-server/src/disaggregated/lib.rs:276-283 verbatim: `ranges.push((start, end)); } ranges.sort_unstable_by_key(|&(start, _)| start); if ranges.windows(2).any(|pair| pair[0].1 > pair[1].0) { return Err(format!(\"destination rank {} page ranges overlap\", rank.rank)); }` — a wire-supplied manifest's per-rank page ranges are SORTED then windows(2)-checked for overlap and the overlap REFUSES the request by name; the caller-supplied interval set is validated for ordering + exclusivity before any byte moves. The derived-field half at :217-243: the destination descriptor's token counts + SHA256 digest are RECOMPUTED from the request's own prompt_tokens and compared — `destination.prompt_token_digest != prompt_token_digest(prompt_tokens)` refuses with \"destination prompt token digest does not match prefill request\" — the manifest's claimed numbers are never trusted, re-derived from the authoritative body. Quotes re-verified at the pin this session. Count-neutral.".to_string(),
            buggy_code: r"// NAIVE: the histogram constructor accepts any bounds the caller
// supplies — no monotonicity check, no duplicate check. The encoder
// later walks the buckets in storage order, so unsorted input
// mis-classifies observations AND emits a non-ascending `le` ladder
// (the Prometheus/OpenMetrics text formats require ascending `le`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RawBucket {
    pub upper_bound: f64,
}

#[derive(Debug)]
pub struct RawHistogram {
    buckets: Vec<(f64, u64)>, // (upper_bound, count) in CONSTRUCTION order
    sum: f64,
    count: u64,
}

impl RawHistogram {
    // The defect: no validation of `bounds` order or duplicates.
    pub fn new(bounds: &[f64]) -> Self {
        let mut buckets: Vec<(f64, u64)> = bounds
            .iter()
            .filter(|b| b.is_finite())
            .map(|b| (*b, 0))
            .collect();
        buckets.push((f64::INFINITY, 0));
        Self { buckets, sum: 0.0, count: 0 }
    }

    // First bound >= v in VEC ORDER — wrong bucket for unsorted input.
    pub fn observe(&mut self, v: f64) {
        self.sum += v;
        self.count += 1;
        if let Some((_, c)) = self.buckets.iter_mut().find(|(ub, _)| *ub >= v) {
            *c += 1;
        }
    }

    // Cumulative counts IN VEC ORDER — garbage ladder for unsorted input.
    pub fn cumulative_ladder(&self) -> Vec<(f64, u64)> {
        let mut cum = 0u64;
        self.buckets
            .iter()
            .map(|(ub, c)| {
                cum += c;
                (*ub, cum)
            })
            .collect()
    }
}

// The caller-supplied UNSORTED config (a config file, hand-built — the
// built-in helpers sort, caller input does not):
fn demo() {
    let mut h = RawHistogram::new(&[100.0, 10.0, 1.0]);
    h.observe(50.0); // lands in the 100.0 bucket — the FIRST bound >= 50 in vec order
    h.observe(5.0); // lands in the 100.0 bucket again (1.0 < 5.0 < 10.0 skipped)
    // ladder: [(100.0, 2), (10.0, 2), (1.0, 2), (inf, 2)] — counts correct only
    // by accident of the find(), but the LADDER is non-ascending (le 100, 10, 1):
    // every cumulative-delta consumer downstream derives bucket counts of ZERO
    // or negative from it, and scrapers reject the series.
}
".to_string(),
            fixed_code: r#"// FIXED: the constructor validates the order contract at the boundary —
// refuse loud with a typed error naming the offending pair (or sort +
// dedup with the reorder DISCLOSED — the application's contract; the
// refusal is the canonical shape here). The classifier and encoder may
// then RELY on ascending bounds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RawBucket {
    pub upper_bound: f64,
}

#[derive(Debug)]
pub struct RawHistogram {
    buckets: Vec<(f64, u64)>, // ascending, validated at construction
    sum: f64,
    count: u64,
}

#[derive(Debug, PartialEq)]
pub enum BoundsError {
    NotAscending { prev: f64, next: f64 },
    DuplicateBound(f64),
}

impl std::fmt::Display for BoundsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BoundsError::NotAscending { prev, next } => {
                write!(f, "bucket bounds must strictly ascend: {prev} followed by {next}")
            }
            BoundsError::DuplicateBound(b) => write!(f, "duplicate bucket bound {b}"),
        }
    }
}

impl RawHistogram {
    pub fn new(bounds: &[f64]) -> Result<Self, BoundsError> {
        let finite: Vec<f64> = bounds.iter().copied().filter(|b| b.is_finite()).collect();
        for pair in finite.windows(2) {
            let (prev, next) = (pair[0], pair[1]);
            if next < prev {
                return Err(BoundsError::NotAscending { prev, next });
            }
            if (next - prev).abs() == 0.0 || next == prev {
                return Err(BoundsError::DuplicateBound(prev));
            }
        }
        let mut buckets: Vec<(f64, u64)> = finite.into_iter().map(|b| (b, 0)).collect();
        buckets.push((f64::INFINITY, 0));
        Ok(Self { buckets, sum: 0.0, count: 0 })
    }

    pub fn observe(&mut self, v: f64) {
        self.sum += v;
        self.count += 1;
        if let Some((_, c)) = self.buckets.iter_mut().find(|(ub, _)| *ub >= v) {
            *c += 1;
        }
    }

    pub fn cumulative_ladder(&self) -> Vec<(f64, u64)> {
        let mut cum = 0u64;
        self.buckets
            .iter()
            .map(|(ub, c)| {
                cum += c;
                (*ub, cum)
            })
            .collect()
    }
}

// The unsorted config is REFUSED at construction, naming the pair:
fn demo() {
    assert_eq!(
        RawHistogram::new(&[100.0, 10.0, 1.0]),
        Err(BoundsError::NotAscending { prev: 100.0, next: 10.0 })
    );
    // The sorted config builds and every downstream consumer can rely on
    // the ascending ladder:
    let mut h = RawHistogram::new(&[1.0, 10.0, 100.0]).expect("sorted bounds");
    h.observe(50.0);
    h.observe(5.0);
    // ladder: [(1.0, 0), (10.0, 1), (100.0, 2), (inf, 2)] — ascending, and
    // the cumulative deltas recover the true per-bucket counts.
}
"#.to_string(),
            family: SecFamily::InputValidation,
        },

        // ══ load-path-per-component-trust-walk (InputValidation; suggest-only review-checklist grade; Batch 483) ══
        SecRule {
            rule_id: "load-path-per-component-trust-walk".to_string(),
            sec_concept: "a build tool's LOAD SITES — plugin/backend binaries, exec helpers, config anchors for persistent state — are a defender trust-ANCHOR surface: which paths get loaded for execution/config must be decided by a PER-COMPONENT trust walk that fails closed, never by an exists() check over a joined path (a world-writable intermediate, a sticky directory holding another user's symlink, a hard-linked config, or an uninspectable component all pass a naive resolve, and the tool then loads whatever a local attacker left there — the checked path is what gets loaded, never the asked path). SOURCE (Ataraxy-Labs/flint @ e68e3673b69486d32b3b265d0ca20d8edafbaf18, MIT, quotes verified at the pin 2026-12-10, HEAD == pin): crates/flint-tool/src/front.rs resolve_trusted (:1203-1287) inspects EVERY component of the path and of every link target met on the way — uid == euid or root (:1210), no world-writable unless sticky (:1212), no group-writable unless a trusted group (:1214); a symlink component is trusted ONLY when owned by euid/root ('Even in a sticky directory, another user can create a symlink pointing anywhere', :1259-1262); a 40-link hop cap (:1266); the fail-closed law verbatim (:1158-1159): 'Anything that cannot be inspected is untrusted. Load the returned path, not `path`: no one else can change what it leads to'. The backend gate rides the walk: load refuses unless it passes → fallback to LLVM + flint doctor FAIL, and FLINT_ALLOW_UNTRUSTED_BACKEND=1 is the EXPLICIT override with a warning (:1147, :1537-1539). The config anchor half (docs/security.md at the pin): the persistent store path lives exclusively in $FLINT_HOME/config.toml — repo-local/ancestor .flint/config.toml REFUSED for it (the named threat model: 'serving trojanized compiled outputs without invoking rustc'), a relative FLINT_HOME ignores the config (front.rs :2693), and the trusted-file battery gates the anchor (O_NOFOLLOW, regular file, nlink() == 1, euid owner, mode & 0o022 == 0 — failing any check ignores the file with a warning and falls back), written atomically through a 0600 temp + rename. REVIEW-CHECKLIST GRADE (gate r1 condition 3): the load-site pairing (a resolve feeding an exec/config consumer) is a design posture a parse-only pass cannot verify — the entry is the checklist a reviewer walks, never an emitted fix. REGIME: build tools loading plugins/backends, exec wrappers resolving helpers, config anchors for persistent state. ANTI-REGIMES: user-facing documents (never loaded for execution); paths inside an already-trusted sandbox (the walk is redundant there). DEDUP (T1 live greps 2026-12-10 at landing HEAD, 3+ vocabularies, sec + rust_perf: `per-component|trust walk|resolve_trusted|sticky|symlink owner|euid|0o022|nlink|world-writable|group-writable|trusted file battery|config anchor` — zero owner of the LOAD-trust-walk axis): the only sec 'per-component' hits are static-handler-serves-dotfiles' (B420) per-component DOTFILE-NAME law — name validation, never ownership/writability (adjacent, compose); rust_perf zero, its only nlink hit is entries_132's creator-death `nlink == 0` election law (a different axis); the single 'trusted file' line is a substring of 'untrusted FILE's' (a false positive, named not owned). Compose BOTH directions: `subprocess-argument-injection-pinned-flags` (B373 — the spawn-PIN axis; this is the load-path axis), `sqlite-store-path-nofollow-parent-resolve` (B415 — the parent-canonicalize pole; THIS is the stronger per-component pole), `package-source-redirection` (B423 — attacker-CONTENT detection; this is the defender's trust anchor). The agent-child B393 root-owned-script-dir face is RECORDED-in-plan (Research 439 / plan 404 T2) but its face text is ABSENT from the agent-child rule's in-corpus notes at this HEAD ('root-owned' greps zero) — disclosed as plan-recorded, distinct from this walk axis either way. Detector: none at landing (the walk needs the load-site pairing a parse-only pass cannot bind). Fixture: fixtures/b483_sec_fixtures.rs f483_r2a-r2d (the compliant chain loads the RESOLVED path, the world-writable non-sticky refusal with the override NOT set, the sticky-dir foreign-owned symlink refusal, the 41-hop cap + the uninspectable component — both fail closed). Plan 451 / Research 485 (gate session a0d03c57 AGREE-r1, condition 3 = the grade label). Batch 483. SECOND-INSTANCE FACE (Batch 489, Plan 468 / Research 501, count-neutral — 0xtlt/forge @ dd88c427c389355f21372f0a737e8c94f149fd22, MIT OR Apache-2.0, verified at the pin): forge's backend-plugin load runs the same per-component walk — crates/forge-tool/src/front.rs `resolve_trusted` (:1748, parameterized by a `trust::Writers` set), the explicit override `FORGE_ALLOW_UNTRUSTED_BACKEND` (:1695) and the refusal/warning pair (:2320-2322 'not loading it (set FORGE_ALLOW_UNTRUSTED_BACKEND=1 to load it anyway)'); the walk's trusted-group predicate there is namespace-GATED (gid 0 only under the identity gid_map) — that refinement is `userns-gid0-identity-map-trust` (Batch 489), which this rule's own `|gid| gid == 0` fixed-code predicate composes with on Linux. FACE (Batch 621, Plan 612 / Research 616, count-neutral — the SSSD-UNCONFIGURED trust-source probe, 0xtlt/forge v0.2.4 @ 8df6d5b6, #1585 d7760a6, quotes byte-verified at the pin by the research reader lanes): the trusted-group predicate's third state made EXPLICIT — when the trust SOURCE is unconfigured (no sssd.conf, empty conf.d, no nss socket, empty cache dir, the dirs exist, every path inspectable, none a symlink — trust.rs:153 the positive-inertness probe), the trusted-group check answers INERT (no trusted-group domain exists to grant trust) rather than UNKNOWN; any UNREADABLE probe element means IN USE and fails closed (trust.rs:83). The host's walk refuses uninspectable path components; the face adds the domain-level inertness probe — a component may be inspectable while the GROUP TRUST SOURCE itself is absent, and that absence is PROVABLE, never assumed. Compose: the per-component walk (host) + the trust-source probe (face) are two layers of the same fail-closed walk. Plan 612 / Research 616 / Batch 621.".to_string(),
            buggy_code: r#"// NAIVE: the build tool resolves its execution helper (a compiler
// plugin, a wrapper binary, a config anchor) by joining the name onto
// a directory and checking only that SOMETHING is there. Every
// component between the root and the file is trusted by omission — a
// world-writable intermediate directory, a sticky directory holding
// another user's symlink, or a link whose target the tool never
// resolves all pass, and the tool then loads whatever is at the end.
use std::path::{Path, PathBuf};

pub struct PluginLoader {
    pub plugin_dir: PathBuf,
}

impl PluginLoader {
    pub fn resolve_helper(&self, name: &str) -> Option<PathBuf> {
        let path = self.plugin_dir.join(name);
        // The ONLY gate: does something exist at the joined path?
        // Symlinks are followed blindly; the ownership and writability
        // of every component on the way are never inspected.
        if path.exists() {
            Some(path)
        } else {
            None
        }
    }

    // The load site trusts the joined path wholesale and hands the raw
    // bytes to the engine (in the real tool this is a dylib open, a
    // spawn, or a config parse — the sink is the same shape).
    pub fn load_for_execution(&self, name: &str) -> Result<String, String> {
        let path = self
            .resolve_helper(name)
            .ok_or_else(|| format!("helper {name} not found"))?;
        std::fs::read_to_string(&path)
            .map_err(|e| format!("cannot load {}: {e}", path.display()))
    }
}
"#.to_string(),
            fixed_code: r#"// FIXED: the per-component trust walk — every component of the path,
// and of every link target met on the way, is inspected in turn, and
// the caller loads the RESOLVED path, never the path it was asked
// about. euid is a PARAMETER (std has no geteuid — the source reads it
// through rustix/libc geteuid(3)); the trusted-group predicate is a
// parameter the same way. The explicit override (the exact literal the
// source arms on: FLINT_ALLOW_UNTRUSTED_BACKEND) bypasses the refusal
// ONLY with a warning; it is pinned as a const so the model stays
// self-contained.
use std::fs;
use std::path::{Component, Path, PathBuf};
// unix-only: the source's walk is #[cfg(unix)]
use std::os::unix::fs::MetadataExt;

const ALLOW_UNTRUSTED_BACKEND: bool = false;

fn check_component(
    p: &Path,
    md: &fs::Metadata,
    euid: u32,
    trusted_group: &dyn Fn(u32) -> bool,
) -> Result<(), String> {
    let mode = md.mode();
    let dir = md.is_dir();
    let sticky = dir && mode & 0o1000 != 0;
    let what = if dir { "the directory " } else { "" };
    if md.uid() != euid && md.uid() != 0 {
        Err(format!("{what}{} belongs to another user (uid {})", p.display(), md.uid()))
    } else if mode & 0o002 != 0 && !sticky {
        Err(format!("{what}{} is writable by every user (mode {:o})", p.display(), mode & 0o7777))
    } else if mode & 0o020 != 0 && !sticky && !trusted_group(md.gid()) {
        Err(format!("{what}{} is writable by a group other users can be in", p.display()))
    } else {
        Ok(())
    }
}

fn push_components(todo: &mut Vec<String>, p: &Path) {
    let parts: Vec<String> = p
        .components()
        .filter_map(|c| match c {
            Component::RootDir => Some(String::from("/")),
            Component::ParentDir => Some(String::from("..")),
            Component::Normal(name) => Some(name.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect();
    // What is left to walk, next component last.
    todo.extend(parts.into_iter().rev());
}

fn resolve_trusted(
    path: &Path,
    euid: u32,
    trusted_group: &dyn Fn(u32) -> bool,
) -> Result<PathBuf, String> {
    let inspect = |p: &Path| {
        fs::symlink_metadata(p)
            .map_err(|e| format!("cannot inspect {}: {e}", p.display()))
    };
    let abs = std::path::absolute(path)
        .map_err(|e| format!("cannot inspect {}: {e}", path.display()))?;
    let mut todo = Vec::new();
    push_components(&mut todo, &abs);
    let mut resolved = PathBuf::from("/");
    let mut links = 0usize;
    while let Some(part) = todo.pop() {
        if part == "/" {
            resolved = PathBuf::from("/");
            let md = inspect(&resolved)?;
            check_component(&resolved, &md, euid, trusted_group)?;
            continue;
        }
        if part == ".." {
            // `resolved` has no links left: its parent was checked on the way.
            resolved.pop();
            inspect(&resolved)?;
            continue;
        }
        let next = resolved.join(&part);
        let md = inspect(&next)?;
        if md.file_type().is_symlink() {
            // Even in a sticky directory, another user can create a
            // symlink pointing anywhere; only trust links owned by
            // this user or root.
            if md.uid() != euid && md.uid() != 0 {
                return Err(format!(
                    "symbolic link {} belongs to another user (uid {})",
                    next.display(),
                    md.uid()
                ));
            }
            links += 1;
            if links > 40 {
                return Err(format!("too many symbolic links in {}", path.display()));
            }
            let target = fs::read_link(&next)
                .map_err(|e| format!("cannot inspect {}: {e}", next.display()))?;
            push_components(&mut todo, &target);
            continue;
        }
        check_component(&next, &md, euid, trusted_group)?;
        if !md.is_dir() && !todo.is_empty() {
            return Err(format!("{} is not a directory", next.display()));
        }
        resolved = next;
    }
    let md = inspect(&resolved)?;
    if md.is_dir() {
        Err(format!("{} is not a regular file", resolved.display()))
    } else {
        Ok(resolved)
    }
}

// The load site: walk first, then load the RESOLVED path — never the
// asked path. The refusal is the default; the override bypasses it
// ONLY with the warning.
fn load_helper(dir: &Path, name: &str, euid: u32) -> Result<PathBuf, String> {
    let asked = dir.join(name);
    match resolve_trusted(&asked, euid, &|gid| gid == 0) {
        Ok(checked) => Ok(checked),
        Err(why) => {
            if ALLOW_UNTRUSTED_BACKEND {
                eprintln!("warning: {why}; loading it because the override is set");
                Ok(asked)
            } else {
                Err(format!("{why}: not loading it (set the override to load it anyway)"))
            }
        }
    }
}
"#.to_string(),
            family: SecFamily::InputValidation,
        },

        // ══ cache-hit-verifies-payload-quarantine-never-read (InputValidation; suggest-only review-checklist grade; Batch 483) ══
        SecRule {
            rule_id: "cache-hit-verifies-payload-quarantine-never-read".to_string(),
            sec_concept: "a shared cache's READ side is an integrity surface of its own: a store HIT restores bytes into a build/output directory, so the hit must verify EVERYTHING it restores before anything reaches that directory — a damaged or tampered entry COUNTS AS A MISS (the unit recomputes, never restores), damaged entries MOVE to a quarantine location (never deleted in place), the build path NEVER reads from quarantine, and gc drains quarantine by age. SOURCE (Ataraxy-Labs/flint docs/security.md @ e68e3673b69486d32b3b265d0ca20d8edafbaf18, MIT, quotes verified at the pin): 'A store hit checks everything it restores before anything reaches `target/`. A damaged or tampered entry counts as a miss, and the unit is compiled again. A missing or truncated file is also a miss, never an error'; verification failures and anything that does not belong in the layout (a symlink, a stray file) 'moves to `<store>/v1/quarantine`'; 'Builds never read from the quarantine. `flint store gc` empties it by age'; FLINT_STORE_VERIFY=1 runs the same check during builds (a failing entry is quarantined and reported). REVIEW-CHECKLIST GRADE (gate r1 condition 3): the posture spans the store's hit/verify/quarantine/gc surfaces — a design-review checklist, never an emitted fix. COMPOSE both directions: `untrusted-download-verify-then-atomic-install` (B345) is the INSTALL-side twin — pre-request metadata, pre-promote checksum, atomic rename, use-site re-verify — while THIS owns the READ-side per-hit posture of an already-installed store; `vanished-entry-tolerant-eviction-panic-else` (entries_69) is the classify-then-act kin (peer-caused tolerated, self-caused loud — the damaged entry's MISS is the same honest classification). DEDUP (T1 live greps 2026-12-10 at landing HEAD: `quarantine|verify-on-hit|cache poisoning|poisoned|payload verify|counts as a miss` — ZERO owner of the read-side hit-verify posture; sec 'quarantine' greps zero): entries_54's `refusal-quarantines-entry-transient-passes` classifies a refusal VERDICT (transient passes, refusal quarantines) — not a hit-verify before restore; entries_19's `fastest-of-n-dip-drift-retime-cost-table` is poisoned-COST-TABLE calibration (a different medium); entries_109's `pre-accept-rejection-restores-post-accept-failure-quarantines` quarantines on the REQUEST plane (a failed accept's restore/quarantine split, not a cache read); entries_75's `pack-store-gc-decides-by-recovered-index` is the startup-recovery gc axis. REGIME: shared build caches, artifact stores, warm-tier restores, multi-agent scratch stores. ANTI-REGIMES: single-process memoization (no concurrent writer to distrust); append-only content-addressed stores whose keys ARE the digests (the lookup IS the verify — B345's install-side axis already covers them); stores no concurrent process ever writes. Detector: none at landing (the posture spans hit/verify/quarantine/gc — a parse-only pass cannot bind the read path's exclusivity). Fixture: fixtures/b483_sec_fixtures.rs f483_r5a-r5c (verify-on-hit counts as a miss and the damaged bytes never reach the output dir, quarantine-not-delete with the read-path separation pinned, gc-by-age drains stale entries and keeps fresh ones). Plan 451 / Research 485 (gate session a0d03c57 AGREE-r1). Batch 483. SECOND-INSTANCE FACE (Batch 489, Plan 468 / Research 501, count-neutral — 0xtlt/forge @ dd88c427c389355f21372f0a737e8c94f149fd22, MIT OR Apache-2.0, the same build-tool class as flint, verified at the pin): crates/forge-tool/src/store.rs module doc (:22-27) 'every blob is named by the BLAKE3 digest of its content and every manifest records the digest and size of each output, so all reads are verified before anything reaches a target directory. `forge store verify` audits a whole store and moves damaged or tampered entries to `<store>/v2/quarantine`; with `FORGE_STORE_VERIFY=1` a build does the same for any entry that fails verification on read' + `copy_and_verify` (:1133-1135) 'Streams `from` into `to` while computing BLAKE3 in a single pass, verifying both exact length and digest before returning' — verify-on-hit + quarantine-not-delete, the restore copy and the verify fused into one pass.".to_string(),
            buggy_code: r#"// NAIVE: a key hit copies stored bytes straight into the build
// directory — no digest check, no quarantine. A damaged or tampered
// entry is restored as confidently as a good one, and the sweep that
// DOES notice tampering deletes the entry in place, destroying the
// evidence and any chance of triage.
use std::path::PathBuf;

// The store keys blobs by digest; this toy fold stands in for SHA-256.
fn digest(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325u64, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x100000001b3)
    })
}

pub struct NaiveCache {
    pub root: PathBuf,      // <store>/v1
    pub build_dir: PathBuf, // target/ — everything restored lands here
}

impl NaiveCache {
    fn blob(&self, key: &str) -> PathBuf {
        self.root.join("blobs").join(key)
    }

    // A hit: read the stored bytes and write them straight into the
    // build dir. The recorded digest is never consulted.
    pub fn restore_on_hit(&self, key: &str) -> Option<Vec<u8>> {
        let bytes = std::fs::read(self.blob(key)).ok()?;
        let _ = std::fs::write(self.build_dir.join(key), &bytes);
        Some(bytes)
    }

    // The sweep: tampering is noticed and the entry is DELETED in
    // place — no quarantine, no trace, the next gc has nothing to
    // explain.
    pub fn sweep_tampered(&self, key: &str, expected: u64) -> bool {
        let path = self.blob(key);
        match std::fs::read(&path) {
            Ok(bytes) if digest(&bytes) != expected => {
                let _ = std::fs::remove_file(&path);
                true
            }
            _ => false,
        }
    }
}
"#.to_string(),
            fixed_code: r#"// FIXED: the read-side integrity posture — a hit verifies BEFORE it
// restores; a damaged entry counts as a MISS (the unit recomputes,
// never restores); damaged entries MOVE to quarantine (never deleted
// in place); the build reader's only entry reads blobs/<key> and can
// never resolve into quarantine; gc drains quarantine by age. The
// digest here is a toy fold — the real store keys blobs by SHA-256;
// the LAW is verify-before-restore, not the hash.
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

fn digest(bytes: &[u8]) -> u64 {
    bytes
        .iter()
        .fold(0xcbf29ce484222325u64, |h, b| {
            (h ^ u64::from(*b)).wrapping_mul(0x100000001b3)
        })
}

pub enum Restore {
    Verified(Vec<u8>),
    Miss,
    DamagedQuarantined(String),
}

pub struct Store {
    pub root: PathBuf,      // <store>/v1 — blobs/ and quarantine/ live here
    pub build_dir: PathBuf, // target/ — the ONLY destination a restore writes
}

impl Store {
    fn blob(&self, key: &str) -> PathBuf {
        self.root.join("blobs").join(key)
    }

    // A hit: check EVERYTHING restored before anything reaches the
    // build dir. A missing or truncated file is also a miss, never an
    // error.
    pub fn hit(&self, key: &str, expected: u64) -> Restore {
        let bytes = match fs::read(self.blob(key)) {
            Ok(b) => b,
            Err(_) => return Restore::Miss,
        };
        if digest(&bytes) != expected {
            // Damaged: MOVE to quarantine, never delete — the evidence
            // survives for triage, the store stops serving it.
            let q = self.root.join("quarantine").join(key);
            let _ = fs::rename(self.blob(key), &q);
            Restore::DamagedQuarantined(q.display().to_string())
        } else {
            Restore::Verified(bytes)
        }
    }

    // The ONLY writer into the build dir, reached only on the Verified
    // arm — quarantined bytes never get here; a miss recomputes.
    pub fn restore(&self, key: &str, hit: Restore) -> Result<(), String> {
        match hit {
            Restore::Verified(bytes) => fs::write(self.build_dir.join(key), &bytes)
                .map_err(|e| format!("cannot restore {key}: {e}")),
            Restore::Miss => Err(format!("{key}: miss — recompute")),
            Restore::DamagedQuarantined(where_) => Err(format!(
                "{key}: miss — damaged entry quarantined at {where_}; recompute"
            )),
        }
    }

    // The build reader's ONLY entry into the store: blobs/<key> and
    // nothing else — no resolution step can land it in quarantine/.
    pub fn build_read(&self, key: &str) -> Option<Vec<u8>> {
        fs::read(self.blob(key)).ok()
    }

    // gc: quarantine empties by age; fresh entries stay for triage.
    pub fn gc_quarantine(&self, max_age: Duration, now: SystemTime) -> usize {
        let dir = self.root.join("quarantine");
        let mut drained = 0;
        let Ok(entries) = fs::read_dir(&dir) else { return 0 };
        for entry in entries.flatten() {
            let path = entry.path();
            let stale = fs::metadata(&path)
                .and_then(|m| m.modified())
                .ok()
                .and_then(|mtime| now.duration_since(mtime).ok())
                .is_some_and(|age| age > max_age);
            if stale && fs::remove_file(&path).is_ok() {
                drained += 1;
            }
        }
        drained
    }
}
"#.to_string(),
            family: SecFamily::InputValidation,
        },

        // ══ excluded-sumexp-complement-cancellation (Numerics; suggest-only; Batch 487) ══
        SecRule {
            rule_id: "excluded-sumexp-complement-cancellation".to_string(),
            sec_concept: "a FEATURE whose quantity of interest is the COMPLEMENT MASS \
(everything but the max — a spec-decode acceptance estimator's log-odds feature, an \
outlier score, a margin report) must compute the EXCLUDED sum directly; forming the \
full sum and subtracting the max's own e^(m-m) = 1 term afterwards is catastrophic \
cancellation — the complement mass is the whole quantity of interest, and it is gone \
as soon as it falls below an fp32 ulp of 1.0 (~6e-8), which a confident drafter \
reaches routinely. SOURCE (vllm-project/vllm @ 61968a50d578ba9078dcf036eaf16d688d10cc46, \
Apache-2.0, #65229, quotes byte-verified at the pin 2026-12-11, HEAD == pin): \
python vllm/v1/worker/gpu/spec_decode/acceptance_estimator.py `_max_and_excl_sumexp` \
docstring verbatim: 'Forming the full sum and subtracting the max's own e^(m-m) = 1 \
term afterwards is catastrophic cancellation: the complement mass is the whole \
quantity of interest, and it is gone as soon as it falls below an fp32 ulp of 1.0 \
(~6e-8), which a confident drafter reaches routinely.' THE TIE LAW (the direct form's \
second half, verbatim): 'Excluding by value zeroes every entry tied for the max, so \
add back all but one: the others are distinct tokens and belong to the complement.' \
THE PADDING ARM (verified at the pin, not in the staged row): 'An all--inf block \
(vocab padding) ties with itself throughout, leaving a spurious BLOCK_SIZE - 1 above; \
it holds no tokens, so it contributes none.' — the source arm is per-BLOCK inside a \
chunked reduction; in the single-pass ROW form (the fixture's shape) the same \
condition is a TYPED ABSTAIN (None), never +inf — maximal confidence on an empty \
row is the exact inversion the tie arm warns against. THE UPSTREAM FAILURE-MODE \
PROSE (the test battery, verified): dropping all k tied maxima 'reports a complement \
of 0 -- a one-hot row -- clamping the feature to +MAX_LOG_ODDS, i.e. maximal \
confidence for a maximally ambiguous row, the exact inversion of the truth.' ⛔ \
KINSHIP (compose, never merge — the cancellation genus, THREE directions): \
`softmax-onehot-collapse` + `neg-ln-softmax-prob` (Issue 185, arXiv:2610.31642) own \
the LOSS/GRADIENT side — `p_t - 1` after softmax and `-p[t].ln()` over a rounded \
row — whose repair is the same excluded-LSE technique; the naive estimator form here \
is `total - 1.0` on the PRE-normalize sum, a shape THEIR detectors never see; \
`kl-penalty-exp-minus-d-cancellation` (B366) is the expm1 cousin (e^d - d - 1); the \
two CLIFF SPELLINGS are the same physics from opposite sides and both are carried: \
Issue 185's margin cliff 24·ln2 ≈ 16.6 is where p rounds to 1.0 in the softmax form \
— THIS law's 'below an fp32 ulp of 1.0 (~6e-8)' is the same 2^-24 read from the sum \
side. NEW decision content no corpus rule owns: the TIE law (add back all but one — \
k-1 of k tied maxima belong to the complement), the PADDING arm (all--inf \
contributes none / abstains), and the estimator-side regime (the complement IS the \
reported quantity). REGIME: any complement/mass/off-max feature over logits — \
acceptance estimators, rejection samplers, confidence features, anomaly scores. \
ANTI-REGIMES: a full softmax FORWARD whose every consumer reads normalized \
probabilities (nothing cancels — the full sum is the denominator, never \
subtracted); f64 accumulators whose quantity of interest never approaches an ulp of \
1.0. Suggest-only: the feature's accumulator width, the tie reporting, and the \
abstain-vs-sentinel choice are the application's contract. Detector: none at \
landing (vocabulary-gated deferral — a sum accumulation feeding a `- 1.0` \
complement read; no proposer shipped with this batch). Fixture: \
`fixtures/b487_sec_fixtures.rs` f487_r1a-r1d (the naive form reads INFINITY — \
maximal confidence — on a tail mass of 1e-12, the direct form reads -ln(1e-12) \
exactly, the 3-way tie drops exactly one and keeps k-1 in the complement, the \
all--inf padding ABSTAINS). FACE (Batch 496, Plan 473 — the NaN-at-selection keep-vs-sanitize cluster, count-neutral): the same window's selection sites split on WHAT a NaN means at a selection, the keep-vs-sanitize split is decision content — llamacpp `10d4846a5` 'sanitize post-bias NaNs in MoE selection' (sanitize-then-select: a NaN gate output must not poison the routing pick), tensorfold `80e0fd72c` 'reject non-finite Flash Next row selections' (refuse-typed: the GPU row reduction carries top/log-sum/column bits and a non-finite one is error.ProposalNonfinite, with a failure-only dual-download diagnostic printing whether the input and the row were themselves finite), vllm `0f0b352dd` 'greedy_argmax: treat NaN as -inf on the torch fallback' (demote-to-minimum: a NaN candidate must never win the argmax), wgpu `4fe54b02` '[spv-out] Replace NaN cube sample coordinates with zero' (replace-at-consumer: the NaN coordinate is a lowering artifact, zero is the defined read) — CONTRAST cubecl `02fb15a3` 'monoid Max and Min keep NaN; strided fragment loads' (DELIBERATE KEEP: a reduction monoid that propagates NaN is the honest lattice element, so downstream guards decide — the sanitize sites above are guards at a selection seam, this is the plumbing that makes guarding possible; both poles compose: the sanitizer refuses, the keeper propagates). Plan 466 / Batch 487 (the 11-13 delta-sweep pool sec \
slice; the staged row's 'sum-of-expvents' vocabulary corrected to the source's \
`sumexp` at T0; verdict r1 REVISE folded — the detector claim dropped, the padding \
arm re-spelled as the abstain). FACE (Batch 497, Plan 474 — the estimator's NaN-exclusion atom, count-neutral): the complement-mass law's TRAINING half has an exclusion duty the accumulate-side must own — vllm-project/vllm `88e210375ec5` #68199 (Apache-2.0, merged main): a spec-decode acceptance estimator whose draft logits can be non-finite must (a) EXCLUDE the invalid rows from its training features entirely (`observed = req_mask & valid & (step <= num_accepted) & (step < num_admitted)` — a `valid` gate row on the accumulate kernel; the features never fold a non-finite input, they refuse to observe it) and (b) make the complement-sumexp's BLOCK MAX PROPAGATE NaN rather than silently drop it (`tl.max` takes no propagate_nan and drops NaN, hiding a NaN logit — the fix is `tl.maximum(a, b, propagate_nan=tl.PropagateNan.ALL)` inside the reduce); the shipped test is the diagnostic twin of this rule's own falsifier: fill the draft lm_head with NaN, assert the estimator's feature rows stay clean and the run falls back to confidence without training on the poison ('_invalidate_draft_logits' + 'test_adaptive_verification_ignores_invalid_draft_logits'). Compose: the keep-vs-sanitize split above is the SELECTION seam (a NaN must not win a pick), the excluded-sum law is the FEATURE seam (the complement read must not cancel), THIS is the ACCUMULATION seam (the trainer must neither observe a non-finite row nor let its max hide one) — three seams, one doctrine, none re-owned. vllm @ 88e210375ec5d9ec15e8f73c6b9d51ac8fa4a728 — vllm/v1/worker/gpu/spec_decode/acceptance_estimator.py (the valid gate + _max_with_nan) + tests/v1/spec_decode/test_acceptance_estimator.py (the NaN-fill battery). Quotes verbatim at the pin (T0 clone .raw/b497-vllm 2026-12-12, removed at the landing commit). FACE (Batch 561 - tracel-ai/cubecl @ 20a8b537f3c2fe5232e6813fc35d37edb97878c3 'feat(tile): fold a valueless logit a row into the online softmax's normalizer' #2515, MIT OR Apache-2.0, quotes byte-verified at the T0 clone .raw/b561-cubecl this lane; count-neutral - THIS rule owns the EXCLUDE-side pole, the face adds the COUNT-side pole - the GPU compute instance): a valueless logit row a later logsumexp must COUNT folds into the online softmax's running (max, sum) state - never skipped: `max' = max(max, sink); factor = exp(max - max'); sum' = sum*factor + exp(sink - max')` with the bound-safe property verbatim 'One of the two exponents is always zero, so neither overflows' (one of old max / sink IS the new max); 'a slice with nothing live yet takes the logit as its max and a sum of one'; 'A state kept under a probability scale stands for the same total as a plain one, so the fold needs nothing more' (the fold is scale-invariant); and across merged planes the fold counts EACH sink once - `twice_corrected_recip_sum` composes the merge correction and the fold correction, 'a merge's correction and a fold's, both owed by a sum taken before either.' Where the exclude-side computes the mass left OUT directly, the count-side folds the mass IN so a stored logsumexp counts it. Batch 561.".to_string(),
            buggy_code: "// NAIVE: the acceptance feature is -log of the complement mass (everything\n// but the max). Forming the full sum and subtracting the max's own unit\n// term cancels the complement away once it drops below an fp32 ulp of 1.0.\npub fn feature(logs: &[f32]) -> f32 {\n    let max = logs.iter().copied().fold(f32::NEG_INFINITY, f32::max);\n    let mut total = 0.0_f32;\n    for &z in logs {\n        total += (z - max).exp();\n    }\n    let complement = total - 1.0; // the max's own e^(m-m) term is 1.0\n    if complement <= 0.0 {\n        return f32::INFINITY; // a confident row reads maximal confidence\n    }\n    -complement.ln()\n}\n".to_string(),
            fixed_code: "// The EXCLUDED sum is computed directly, and excluding by VALUE zeroes\n// every entry tied for the max — add back all but one. A row that holds\n// NO tokens (all --inf padding) is a TYPED ABSTAIN (None): +inf would\n// read maximal confidence on empty input — the exact inversion the tie\n// arm warns against. (The source's arm is per-block inside a chunked\n// reduction; the row form is the row-equals-block case.)\npub fn feature(logs: &[f32]) -> Option<f32> {\n    let max = logs.iter().copied().fold(f32::NEG_INFINITY, f32::max);\n    if max == f32::NEG_INFINITY {\n        return None; // an all--inf padded block contributes none\n    }\n    let mut ties = 0_u32;\n    let mut excl = 0.0_f32;\n    for &z in logs {\n        if z == max {\n            ties += 1;\n        } else {\n            excl += (z - max).exp();\n        }\n    }\n    let complement = excl + (ties - 1) as f32; // add back all but one tie\n    Some(-complement.ln())\n}\n".to_string(),
            family: SecFamily::Numerics,
        },

        // ══ unix-socket-owner-only-three-layer (InputValidation; suggest-only; Batch 487) ══
        SecRule {
            rule_id: "unix-socket-owner-only-three-layer".to_string(),
            sec_concept: "a LOCAL UNIX SOCKET is owner-only in THREE layers, and \
socket permissions are a SECOND layer, never a substitute for the peer check: \
(1) refuse an EXISTING path — bind, never replace (an existing socket file is \
another server's or an attacker-planted one; removing and rebinding steals its \
identity); (2) refuse a PARENT DIRECTORY writable-by-others unless sticky — \
the exact mode gate `mode & 0o022 != 0 and mode & S.ISVTX == 0 → refuse`; \
(3) verify EACH PEER's uid (SO_PEERCRED on Linux, getpeereid on macOS) and close \
other-user connections — 'A Unix peer reads as loopback; its user is checked, \
as not every OS enforces the mode.' SOURCE (ashhart/TensorFold @ \
4be8a2658bb2157be343668685d5f372a176c768, Apache-2.0 [T0 license correction: \
Apache-2.0 since 0.6.0, e3ac0eaad — earlier fleet records said MIT], quotes \
byte-verified at the pin 2026-12-11): zig/src/server/listener.zig openUnix — \
the parent gate :53-55 ('if (@as(u32, @intCast(st.mode)) & 0o022 != 0 and \
@as(u32, @intCast(st.mode)) & c.S.ISVTX == 0) return error.ParentWritableByOthers;'), \
the bind refusal .ADDRINUSE => error.PathExists (a path already there is \
refused, never replaced), the mode-before-listen ordering :62-63 ('Set before \
listen: no one can connect while the socket still has the default mode.' — the \
chmod 0600 sits BETWEEN bind and listen, closing the default-mode connect \
window), the peer gate :96-102 (`if (peerUid(fd) == platform.c.geteuid())` \
else close + 'refused a Unix socket connection from another user'), peerUid \
:147-160 ('SO_PEERCRED on Linux, getpeereid on macOS; null when unknown'). \
TWO LOAD-BEARING ATOMS verified at the pin beyond the staged row: the \
CUSTODY law on teardown — close unlinks the path ONLY while it is still that \
file (a dev+ino comparison: `fileId(path)` recorded at bind, re-stat'd at \
close, unlink only on equality — a replaced path is never unlinked); the CLI \
law — --unix-socket refuses the --host/--port flags by name ('argument \
--unix-socket: not allowed with --host') and the serve line NAMES the socket \
('serving … on Unix socket <path>, /v1') so an operator can see which \
transport is live. The peerUid == null refusal is FAIL-CLOSED (unknown uid \
closes, never admits). THE STD-EXPRESSIBILITY NOTE (verdict r1): Rust std has NO `umask()` setter and \
`UnixListener::bind` is bind+listen in ONE call — the source's explicit \
chmod-BETWEEN-bind-and-listen needs raw libc (socket/bind/fchmod/listen) and is \
NOT expressible in std; the std-expressible arm is the 0700 runtime PARENT the \
server itself creates (the socket path is unreachable to others from birth), \
with the peer check still binding — the fixture carries that arm and says so, \
never pretending std reproduces the ordering. ⛔ COMPOSE \
both directions: `secret-file-create-without-0600` owns the FILE-mode layer \
alone (the same 0600 shape — HERE the mode is layer 2 of 3 and explicitly NOT \
sufficient: 'not every OS enforces the mode'); \
`browser-reachable-service-host-origin-rebinding-gate` (B329) owns INBOUND \
TCP host/origin gating — the unix-socket peer-uid layer is its local-IPC twin; \
`conditional-reuseaddr-after-liveness-probe` (B337) owns TAKEOVER detection on \
TCP — the refuse-existing-path layer is the unix-side refusal of the same \
identity-theft window; `agent-child-unsandboxed-account-authority` (B393) is \
the child-fence axis (confinement), not accept-time authz. The 12-02 pool's \
`bind-scope-dialed-address-not-every-interface` (B459) owns the TCP bind-SCOPE \
axis; THIS owns the unix-socket ownership chain (the DFS discovery \
peercred/getpeereid greps were ZERO at the 11-13 sweep and re-grepped zero at \
this landing HEAD). REGIME: local IPC servers — model/daemon sockets, \
agent-control endpoints, container-adjacent local APIs, build-tool control \
sockets. ANTI-REGIMES: abstract-namespace sockets (no filesystem path — \
layers 1-2 do not apply; the peer check still does); datagram sockets where \
the platform's peercred shape differs; sockets in a 0700 runtime dir whose \
parent chain the server itself created (layer 2 is satisfied by construction, \
the peer check still binds). Suggest-only: the uid source (geteuid vs an \
explicit owner) and the refusal-vs-continue policy are the application's. \
Detector: none at landing (the three layers span bind-time fs state and \
accept-time kernel queries a parse-only pass cannot bind; no proposer shipped \
with this batch). Fixture: `fixtures/b487_sec_fixtures.rs` f487_r2a-r2d (the \
naive remove-and-rebind steals the path, the writable-parent refusal with the \
sticky carve, the foreign-uid peer closed with the unknown-uid fail-closed \
arm, the dev+ino custody unlink). Plan 466 / Batch 487 (verdict r1 REVISE \
folded — the OnceLock deref repaired, the bind/listen gap stated honestly). FACE (Batch 612, Plan 607 / Research 612, count-neutral - the PORTABLE TOKEN-FILE variant; WhizzleWhizzle/whizzler @ `19d72905f85594e1dee2092823bd855f460a0a05` Apache-2.0, quotes byte-verified at the pin, T0 HEAD == pin EXACT): crates/whizzler-cargo-driver/src/pool/wire.rs:167-197 - the daemon listener is an owner-private AF_UNIX socket with a sibling `<sock>.token` file; the client reads the token and authenticates (`AUTH <token>` -> `READY` else PermissionDenied); the Windows twin is loopback TCP `127.0.0.1:<port>` with the SAME token handshake. The token is minted by the daemon (v2/crates/wz-mir/src/bin/whizzlerd_v2.rs:921-926, 32 CSPRNG bytes -> 64 hex, test `csprng_token_is_64_hex_and_non_repeating`) and published ATOMICALLY at mode 0600 (:4100-4135, temp + rename swap - a reader never sees a torn or partially-permissioned token). THE COMPOSITION beside this rule's law: the three-layer ownership chain (refuse-existing + parent gate + peer uid) stays the AUTHORITY layer; the token-file is the IDENTIFICATION layer on transports where the peer-credential query is unavailable (Windows loopback TCP has no SO_PEERCRED - the token is the peer check there, the same owner-only intent carried across the platform boundary). The driver-side `session::mint_token_hex` 64-bit token (session/mod.rs:171-179) is a SEPARATE prewarm/hotedit marker mint, NOT socket auth - do not conflate the two. Fixture: rust_perf fixtures/b612_perf_fixtures.rs f612_f2 (owner READY, foreign refused before the protocol, wrong token PermissionDenied, the 64-hex entropy class). Batch 612 / Plan 607 / Research 612.".to_string(),
            buggy_code: "use std::io::{Read, Write};\nuse std::os::unix::net::UnixListener;\n\n/// NAIVE: \"it is a local unix socket, everyone local is trusted.\" The\n/// path is replaced if present, the parent directory is never\n/// inspected, and any local process — any user — may connect and\n/// drive the endpoint.\npub fn serve(path: &str) -> std::io::Result<()> {\n    let _ = std::fs::remove_file(path); // clear any stale socket — identity theft\n    let listener = UnixListener::bind(path)?;\n    for stream in listener.incoming() {\n        let mut s = stream?;\n        let mut req = String::new();\n        s.read_to_string(&mut req)?;\n        s.write_all(b\"ok\\n\")?;\n    }\n    Ok(())\n}\n".to_string(),
            fixed_code: "use std::io::{ErrorKind, Read, Write};\nuse std::os::unix::net::UnixListener;\n\n/// Modeled owner (std has no geteuid — the real service reads it via\n/// libc `geteuid(3)`); the modeled peer uid arrives as a parameter.\nconst MODEL_EUID: u32 = 1000;\n\n/// Owner-only local IPC in three layers: refuse an existing path,\n/// refuse a parent writable-by-others unless sticky, verify each\n/// peer's uid. STD-EXPRESSIBILITY (the honest note): Rust std has no\n/// `umask()` setter and `bind` is bind+listen in one call, so the\n/// source's chmod-BETWEEN-bind-and-listen is NOT expressible in std —\n/// the std-expressible arm is the 0700 runtime PARENT (layer 2 plus\n/// creation rights: the socket file lands 0700-dir-protected from\n/// birth); the exact bind→fchmod→listen ordering needs raw libc\n/// (socket/bind/fchmod/listen). The peer check (layer 3) still binds\n/// regardless — it is the layer that never trusts the mode.\npub fn serve(parent_dir: &std::path::Path, name: &str, peer_uid: Option<u32>) -> std::io::Result<()> {\n    // layer 2 + the std mode arm: the parent SHOULD BE our 0700\n    // runtime dir (created by this service at startup) — the check\n    // below enforces only the source's writable/sticky gate; a stricter\n    // lane adds the 0700 + owner checks — others cannot even reach\n    // the socket path, and anything a user dropped in the dir is\n    // unreachable. The sticky/writable gate below is the check for a\n    // parent the server did NOT create.\n    {\n        use std::os::unix::fs::PermissionsExt;\n        let mode = std::fs::metadata(parent_dir)?.permissions().mode();\n        if mode & 0o022 != 0 && mode & 0o1000 == 0 {\n            return Err(std::io::Error::new(\n                ErrorKind::PermissionDenied,\n                \"parent writable by others and not sticky\",\n            ));\n        }\n    }\n    let path = parent_dir.join(name);\n    // layer 1: an existing path is refused, never replaced\n    let listener = match UnixListener::bind(&path) {\n        Ok(l) => l,\n        Err(e) if e.kind() == ErrorKind::AddrInUse => {\n            return Err(std::io::Error::new(ErrorKind::AlreadyExists, \"socket path exists\"));\n        }\n        Err(e) => return Err(e),\n    };\n    for stream in listener.incoming() {\n        let mut s = stream?;\n        // layer 3: other-user and UNKNOWN peers both close — fail closed\n        match peer_uid {\n            Some(uid) if uid == MODEL_EUID => {}\n            _ => continue,\n        }\n        let mut req = String::new();\n        s.read_to_string(&mut req)?;\n        s.write_all(b\"ok\\n\")?;\n    }\n    Ok(())\n}\n".to_string(),
            family: SecFamily::InputValidation,
        },

        // ══ warned-decode-second-fill-sentinel-agreement (InputValidation; suggest-only; Batch 487) ══
        SecRule {
            rule_id: "warned-decode-second-fill-sentinel-agreement".to_string(),
            sec_concept: "a DECODER that reports a fatal error as a WARNING when a \
warning came first must not have its warned output trusted: it can return success \
over rows it never wrote, and a caller reading a pre-fill pattern cannot tell \
partial output from real output. THE LAW: pre-fill the output buffer with a KNOWN \
pattern (zeros); on a warned decode, decode AGAIN into a second buffer filled with \
a DIFFERENT pattern (0xFF) and REFUSE unless the two passes agree byte-for-byte; \
clean decodes keep their bytes — no sentinel pass. SOURCE (ashhart/TensorFold @ \
a0da83b48a4b9198e31b5401276e736fd106deea, Apache-2.0 [T0 license correction: \
Apache-2.0 since 0.6.0, e3ac0eaad], commit message verbatim, quotes verified at \
the pin 2026-12-11): 'TurboJPEG reports a fatal error as a warning when a warning \
came first, so a decode could return success over rows libjpeg never wrote. \
Decode over zeros and, on a warned decode, again over 0xFF: refuse unless both \
agree. Clean decodes keep their bytes.' The mechanism at the pin \
(zig/src/core/picture/jpeg.zig decodeWithLimits → wroteAll): `@memset(out, 0x00)` \
BEFORE the decode (the sentinel needs a known fill — this half is LOAD-BEARING, \
never optional), `if (rc != 0 and error != err_warning) return error.Invalid` \
(unchanged), the warned arm calls `wroteAll` — a second buffer `@memset(again, \
0xFF)`, a second decode, then THE ORDER (pinned, verdict r1): a FATAL twin \
refuses outright, and the BYTE COMPARISON decides everything else — a warning \
twin does NOT refuse on its own; unwritten rows read their fills (0 vs 255), so \
ANY byte position the first decode failed to write makes the buffers disagree, \
and agreement proves every byte was written by both passes. ⛔ ADJUDICATION \
vs the verify-before-promote family: `untrusted-download-verify-then-atomic-install` \
(B345) verifies DOWNLOADED BYTES against a manifest digest BEFORE promotion — a \
provenance check on the artifact; THIS verifies a DECODE's COMPLETENESS by \
double-fill agreement — a self-consistency check on the decoder's own output \
(the artifact can be perfectly authentic and still decode partially; the digest \
cannot see unwritten rows). `untrusted-archive-extract-paths` owns the extracted \
PATH axis; `execution-artifact-trust-ladder` owns the EXECUTION axis — neither \
owns partial-write detection. `null-sentinel-companion-conjunction` and the \
poison-sentinel line own VALUE sentinels read back by the caller — THIS is a \
FILL-pattern differential, never read by the caller, consumed by the second \
pass. REGIME: any decoder whose failure taxonomy degrades fatal-to-warning on \
write-partial paths — image codecs (JPEG/TurboJPEG class), chunked binary \
readers that log-then-continue, streaming decoders whose last chunk can fail \
after a warning, video frame decoders. ANTI-REGIMES: decoders whose warned \
path is atomic (writes only on success — the fill cannot leak); decoders whose \
contract DEFINES warned output as acceptable (the consumer wants partial \
frames — disclosed degradation); cheap pure-compute decoders where a second \
pass doubles cost with no I/O half. Suggest-only: the sentinel patterns and \
the refuse-vs-retry-without-warning policy are the application's. Detector: \
none at landing (a decode/parse call whose warning-classified error feeds a \
success return over a pre-allocated buffer — vocabulary-gated deferral; no \
proposer shipped with this batch). Fixture: `fixtures/b487_sec_fixtures.rs` \
f487_r3a-r3d (the partial write leaks the fill and the second pass catches it, \
clean decode skips the sentinel, the twin's own fatal refuses outright, the \
no-prefill naive form cannot detect anything). Plan 466 / Batch 487 (verdict \
r1 REVISE folded — the wroteAll order now pinned in the rule text).".to_string(),
            buggy_code: "mod decoder {\n    #[derive(Debug)]\n    pub struct E;\n    impl E {\n        pub fn is_warning(&self) -> bool {\n            false\n        }\n    }\n    pub fn decompress(_data: &[u8], _pix: &mut [u8]) -> Result<(), E> {\n        Ok(())\n    }\n}\n\n/// NAIVE: a warned decode is accepted as-is. The codec reports a fatal\n/// error as a warning when a warning came first, so this returns success\n/// over rows the decoder never wrote — and the caller cannot tell.\npub fn decode(data: &[u8], w: usize, h: usize, pix: &mut [u8]) -> Result<(), String> {\n    let _ = (w, h);\n    // pix arrives with whatever the caller had in it — no known fill.\n    match decoder::decompress(data, pix) {\n        Ok(()) => Ok(()),\n        Err(e) if e.is_warning() => Ok(()), // the partial write sails through\n        Err(e) => Err(format!(\"{e:?}\")),\n    }\n}\n".to_string(),
            fixed_code: "mod decoder {\n    #[derive(Debug)]\n    pub struct E;\n    impl E {\n        pub fn is_warning(&self) -> bool {\n            false\n        }\n    }\n    pub fn decompress(_data: &[u8], _pix: &mut [u8]) -> Result<(), E> {\n        Ok(())\n    }\n}\n\n/// A warned decode is refused unless a second pass over a DIFFERENT\n/// fill agrees byte-for-byte. The zeros pre-fill is load-bearing: the\n/// sentinel needs a known pattern, and unwritten rows read as the fill.\n/// The twin MAY ALSO WARN (the codec's warned behavior is the same on\n/// both fills): only a FATAL twin refuses outright — the byte comparison\n/// decides everything else (the source's wroteAll order).\npub fn decode(data: &[u8], w: usize, h: usize, pix: &mut [u8]) -> Result<(), String> {\n    let _ = (w, h);\n    pix.fill(0x00); // the sentinel fill — never optional\n    match decoder::decompress(data, pix) {\n        Ok(()) => Ok(()), // clean decodes keep their bytes, no sentinel pass\n        Err(e) if e.is_warning() => {\n            let mut again = vec![0xFF_u8; pix.len()]; // the different fill\n            match decoder::decompress(data, &mut again) {\n                Err(e2) if !e2.is_warning() => Err(format!(\"{e2:?}\")),\n                _ if again != *pix => Err(String::from(\n                    \"warned decode disagrees with its 0xFF twin: rows never written\",\n                )),\n                _ => Ok(()), // both passes wrote every byte\n            }\n        }\n        Err(e) => Err(format!(\"{e:?}\")),\n    }\n}\n".to_string(),
            family: SecFamily::InputValidation,
        },

        // ══ upstream-path-value-validate-encode-before-request (InputValidation; suggest-only; Batch 488) ══
        SecRule {
            rule_id: "upstream-path-value-validate-encode-before-request".to_string(),
            sec_concept: "a CALLER-CONTROLLED VALUE interpolated into a FIXED TRUSTED HOST's URL \
path re-routes the request WITHIN that host — `..%2f` and `%2e%2e` walk to a different endpoint, \
`../../../etc/passwd` walks up, a probe becomes a JS-injection carrier — and the host allowlist \
cannot help, because the host never changes. The repair is per-path-slot validation BEFORE the \
request so a malicious or malformed argument costs the upstream nothing: a TYPE-SPECIFIC grammar \
validator per slot (semver the specimen — never one generic escape hatch), refuse `\"\"`/`.`/`..` \
even percent-encoded, encode the value as ONE segment, typed error with a TRUNCATED echo. SOURCE \
(joshrotenberg/cratesio-mcp @ `025b7bdf58398845b09ad6774fedf2bccc63f9bb`, dual MIT OR Apache-2.0, \
v0.7.0, T0 re-clone 2026-12-11, tip == pin VERIFIED, quotes byte-verified at the pin): \
src/client/validate.rs module header verbatim — 'Crate names, versions and other identifiers arrive \
from MCP callers and end up in crates.io and docs.rs URLs. Anything that is not a valid crate name or \
version is rejected here, before a request is made, so a malformed or malicious argument costs the \
upstream services nothing (#203). Free-form identifiers that have no stricter rule are percent-encoded \
as a single path segment, so they cannot add segments or escape their route.' — the whole law is the \
module's own opening paragraph. THE PARTS (all in validate.rs, byte-verified): `MAX_CRATE_NAME_LEN` \
64 + the per-rule rejections with reasons ('must start with an ASCII letter' / 'may only contain ASCII \
letters, digits, - and _'); `validate_version` = exact `semver::Version::parse` (requirement strings \
refused — see the untrusted-keyed-state-unbounded face for the cache-key half); `path_segment(what, \
v)` refuses the empty string, `.` and `..` BY VALUE ('which a URL parser treats as this segment and \
the parent segment even when percent-encoded') and percent-encodes every other byte via \
`encode_segment` (RFC 3986 unreserved + `:` `@` `+` literal); `MAX_ECHO_CHARS` 64 — 'How much of a \
rejected value an error message repeats' — the truncated echo with the ellipsis; `InvalidInput` \
per-slot variants (CrateName / Version / DocsRsVersion / SearchQuery / PathSegment) — the TYPED \
error half. THE PROBES LIST (the test battery `PROBES`, real docs.rs attack-log evidence — kept \
verbatim as provenance): '../../../etc/passwd', '..%2f..%2f..%2fetc%2fpasswd', \
'%2e%2e%2f%2e%2e%2f%2e%2e%2fetc%2fpasswd', '....//....//etc/passwd', '~/.ssh/id_rsa', \
'~/.aws/credentials', 'BEGIN RSA PRIVATE KEY', 'async (page) => { return cap_probe_ok; }', \
'/etc/passwd', '/proc/self/environ', '/windows/win.ini' — every one refused by the grammar, and \
`path_segments_reject_dot_segments` pins the encoded-escape refusal. THE VALIDATE-BEFORE-ORDERING: \
every client method validates at ENTRY (`crates.rs:37 let name = validate_crate_name(name)?` and \
~30 sites) — the fetch_changelog path composes `{name}/` prefixes only AFTER get_crate validated, \
so no unvalidated value ever reaches a URL. ⛔ THE B342 ADJUDICATION (both directions, in-rule, \
the T1 settle is executable): `unvalidated-egress-url` (B342) owns WHO PICKS THE DESTINATION HOST \
(SSRF; fix = host allowlist); R1 owns a trusted host's CALLER-CONTROLLED PATH SEGMENT, where the \
host allowlist cannot help (`..%2f` re-routes to a different endpoint ON the trusted host) — \
compose, never merge. The DETECTOR DOUBLE-FIRE settle (plan 467 T1, `b22f38c3`): \
`egress_url::is_interpolated_format` is a position-blind token check — ANY `{` placeholder fires — \
so `reqwest::get(format!(\"https://crates.io/api/v1/crates/{name}\"))` drew B342's host-allowlist \
advice on a host that is already fixed (wrong advice, a false-positive tax). The landed partition: \
a placeholder inside the AUTHORITY (`https://{host}/x`) or a URL-vocabulary parameter stays B342's; \
a placeholder only AFTER a complete literal authority is R1's and B342 stays silent — \
`egress_url::detect` and `upstream_path::detect` partition the space with no overlap and no gap, \
pinned by tests in both modules. THE GENERALIZATION (the reviewer's, gate condition): the grammar \
is PER SLOT — a crate-name slot wants the crates.io alphabet, a version slot wants exact semver, \
a slug slot wants its own; the rule is the discipline (validate per slot, refuse dot segments, \
encode one segment, truncate the echo), never one validator's spelling. REGIME: any upstream client \
whose URL paths carry caller-chosen identifiers (registry clients, REST wrappers, webhook builders, \
file/CDN fetchers with user keys). ANTI-REGIMES: URLs fully assembled from config/constant paths \
(nothing caller-controlled in the path); values already grammar-validated at an EARLIER boundary \
(validate-at-entry — the source's own posture; the fn-wide guard covers it); query-string values \
(the HTTP client percent-encodes query params — the path is the unencoded surface). Suggest-only: \
the per-slot grammar is the application's contract, never mechanical. Detector: \
`proposers::upstream_path` (free-fn egress sinks only — reqwest/ureq crate-prefix calls; \
client-method sinks stay the documented honest NO parse-only; the detected form is the \
format!-bound LOCAL, the direct inline format! argument in a vocabulary-less fn is the shared \
walker's pre-existing admission boundary, an honest NO for both policies, disclosed; the guard \
markers are PATH-GRAMMAR only — the host-side markers B342 carries are deliberately absent so a \
host allowlist alone never suppresses). Fixture: `fixtures/b488_sec_fixtures.rs` f488_r1a-r1d \
(the dot-segment re-route on the trusted host, the percent-encoded arms, the one-segment encode, \
the truncated typed echo). Plan 467 / Research 500 (verdict session `b1b350e1` round-1 AGREE — \
the B342 both-directions adjudication was the gate's own catch, folded as the partition). \
Batch 488.".to_string(),
            buggy_code: "pub fn crate_page(name: &str) -> Result<String, String> {\n    // The host is fixed and trusted; the caller's value rides the path.\n    let url = format!(\"https://crates.io/api/v1/crates/{name}\");\n    let resp = ureq::get(&url).call().map_err(|e| e.to_string())?;\n    resp.into_string().map_err(|e| e.to_string())\n}\n".to_string(),
            fixed_code: "pub fn crate_page(name: &str) -> Result<String, String> {\n    // Validate BEFORE the request: a malformed or malicious argument\n    // costs the upstream nothing.\n    let name = validate_crate_name(name)?;\n    let url = format!(\"https://crates.io/api/v1/crates/{name}\");\n    let resp = ureq::get(&url).call().map_err(|e| e.to_string())?;\n    resp.into_string().map_err(|e| e.to_string())\n}\n\nfn validate_crate_name(name: &str) -> Result<&str, String> {\n    // Per-slot grammar: non-empty, an ASCII letter first, then only the\n    // letters the slot declares. \"\" / \".\" / \"..\" and every percent-\n    // encoded escape fail the alphabet check outright.\n    let ok = !name.is_empty()\n        && name.len() <= 64\n        && name.chars().next().is_some_and(|c| c.is_ascii_alphabetic())\n        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');\n    if ok {\n        Ok(name)\n    } else {\n        // The echo is truncated so an adversarial value cannot bloat the error.\n        let mut echo: String = name.chars().take(64).collect();\n        if name.chars().count() > 64 {\n            echo.push('\u{2026}');\n        }\n        Err(format!(\"invalid crate name {echo:?}\"))\n    }\n}\n".to_string(),
            family: SecFamily::InputValidation,
        },

        // ══ middleware-shared-state-constructed-once (InputValidation; suggest-only; Batch 488) ══
        SecRule {
            rule_id: "middleware-shared-state-constructed-once".to_string(),
            sec_concept: "a STATEFUL CONTROL (rate limiter / bulkhead / cache / nonce set / strike \
counter / semaphore) constructed inside a PER-REQUEST path — a tower-style `Layer::layer` impl or a \
`Service::call` body — silently resets every call, so the control is present, compiling, and INERT: \
'every request met a full allowance and neither limit ever applied.' The failure mode is not a \
missing control but a control whose STATE never outlives the request that built it. SOURCE \
(joshrotenberg/cratesio-mcp @ `025b7bdf58398845b09ad6774fedf2bccc63f9bb`, dual MIT OR Apache-2.0, \
v0.7.0, T0 re-clone 2026-12-11, tip == pin VERIFIED, quotes byte-verified at the pin): \
src/middleware.rs:60-67 verbatim — 'Both are built with `build_with_handle`, never `build`. That is \
the only constructor that stores the limiter and the semaphore in the layer, so `layer()` clones a \
handle to one shared bucket. `build()` leaves each `layer()` call to construct its own, and \
tower-mcp's HTTP transport calls `layer()` once per request, so every request met a full allowance \
and neither limit ever applied (#213).' + :65-67 'The same trap caught the response cache in a \
different form, and it is why [`ClientThrottleLayer`] keeps its state in the layer too.' + the \
module-header pairing law :5-7 verbatim — 'a caller that applied [`response_cache`] on its own would \
ship an unprotected cache, which is the defect this module exists to prevent' (the cache + its \
correlation-id repair built and emitted TOGETHER as one stack). The TEST-ONLY broken shape survives \
in-source as `global_limits_unshared` `#[doc(hidden)]` — 'Exists only so the test that pins #213 \
can build the broken shape. Nothing else should call it.' THE THREE-PART LAW (generalized past \
tower): (1) STATE LIVES OUTSIDE THE PER-REQUEST PATH — held by the layer struct, `Arc`-cloned in \
`layer()`, never constructed inside it (ClientThrottleLayer's buckets field: 'The state lives in \
the layer and only the `Arc` is cloned here'); (2) THE ONCE-ONLY CONSTRUCTOR IS THE SHARED ONE — \
`build_with_handle` (or the framework's equivalent), never the per-call `build()`; (3) THE PAIR \
SHIPS AS ONE STACK — the cache + its correlation repair, the limiter + the bulkhead, emitted by \
one constructor so a half-shared config cannot happen. ⛔ ADJUDICATION (the verdict's gate \
condition, in-rule): `gateway-type-forces-security-check` owns a check callers can SKIP by \
constructing message types directly; THIS owns a check that RUNS but whose state resets per call \
— the control is reached on every request and is still inert. Adjacent, distinct — compose on a \
gateway that both force-constructs and per-request-builds. REGIME: tower-style middleware stacks \
whose transports rebuild per request (tower/tonic/axum layers, MCP/JSON-RPC transports, \
proxy hop stacks); any framework with a per-request layer()/middleware-factory hook. \
ANTI-REGIMES: frameworks whose layer() genuinely runs once at boot (the construction IS shared — \
the detector cannot prove call cadence, it proves the shape; review decides); stateless middleware \
(no per-request state to reset); boot-time constructors (`fn new` / `main` — the fix shape). \
Suggest-only: the repair is an architectural move (where the state lives, which constructor, what \
the pair is), never mechanical. Detector: `proposers::middleware_state` (a resilience-family \
vocabulary AND a construction spelling inside a method named `layer` or `call`; a clone-only \
layer and a read-only config body fire nothing; `#[cfg(test)]` mods skipped; a construction \
reached per request through a HELPER fn is not connected parse-only — the cross-fn limit). \
Fixture: `fixtures/b488_sec_fixtures.rs` f488_r2a-r2c (the per-request allowance resets — two \
requests each meet a full bucket; the shared-bucket form limits the second; the pair-as-one-stack \
constructor; the tamper's half-shared config). Plan 467 / Research 500 (verdict session \
`b1b350e1` round-1 AGREE — raised from C+ to B− at the gate). Batch 488.".to_string(),
            buggy_code: "use std::sync::{Arc, Mutex};\n\npub struct Limiter {\n    tokens: f64,\n}\n\nimpl Limiter {\n    fn new(capacity: f64) -> Self {\n        Self { tokens: capacity }\n    }\n    fn try_take(&mut self) -> bool {\n        if self.tokens >= 1.0 {\n            self.tokens -= 1.0;\n            true\n        } else {\n            false\n        }\n    }\n}\n\npub struct Svc<L> {\n    inner: L,\n}\n\n/// THE DEFECT: the limiter is built inside `layer()`, which the\n/// transport calls once per request — every request gets a fresh,\n/// full bucket and the limit never applies.\n#[derive(Clone)]\npub struct ThrottleLayer;\n\nimpl<L> ThrottleLayer {\n    pub fn layer(&self, inner: L) -> Svc<L> {\n        let limiter = Limiter::new(10.0); // fresh allowance per request\n        let _ = Arc::new(Mutex::new(limiter)); // dropped with the service\n        Svc { inner }\n    }\n}\n".to_string(),
            fixed_code: "use std::sync::{Arc, Mutex};\n\npub struct Limiter {\n    tokens: f64,\n}\n\nimpl Limiter {\n    fn new(capacity: f64) -> Self {\n        Self { tokens: capacity }\n    }\n    fn try_take(&mut self) -> bool {\n        if self.tokens >= 1.0 {\n            self.tokens -= 1.0;\n            true\n        } else {\n            false\n        }\n    }\n}\n\npub struct Svc<L> {\n    inner: L,\n    limiter: Arc<Mutex<Limiter>>,\n}\n\n/// The SHARED shape: the limiter is built ONCE at boot, held by the\n/// layer struct, and `layer()` only clones the Arc — every request\n/// draws from the same bucket, so the limit actually applies.\n#[derive(Clone)]\npub struct ThrottleLayer {\n    limiter: Arc<Mutex<Limiter>>,\n}\n\nimpl ThrottleLayer {\n    // Boot-time construction (the once-only constructor).\n    pub fn new(capacity: f64) -> Self {\n        Self {\n            limiter: Arc::new(Mutex::new(Limiter::new(capacity))),\n        }\n    }\n\n    pub fn layer<L>(&self, inner: L) -> Svc<L> {\n        Svc {\n            inner,\n            limiter: Arc::clone(&self.limiter), // the only thing layer() does\n        }\n    }\n}\n".to_string(),
            family: SecFamily::InputValidation,
        },

        // ══ shared-scheduler-state-files-private-heal-existing (InputValidation; suggest-only; Batch 489) ══
        SecRule {
            rule_id: "shared-scheduler-state-files-private-heal-existing".to_string(),
            sec_concept: "a tool's COORDINATION state on a shared machine — lock/slot files, \
the waiting/owner markers, the memory table, the per-build directories under the user's tool home — \
must be private FROM BIRTH (files 0600, directories 0700, the mode riding the create call) because \
an advisory lock needs only an OPEN file descriptor: a 0644 slot file is READABLE by every account, \
so any other account can open it read-only and `flock` it, and the user's builds then wait for a \
slot no process of theirs holds — a cross-account DoS on availability, not a confidentiality leak \
(readable == lockable). And because earlier versions already created those paths world-readable, \
the fix also HEALS the existing state: the tool's OWN state directory, when it is this user's and \
others can enter it, is tightened to 0700 in place, opened without following a link — while the \
user's home above it keeps whatever mode the user chose. SOURCE (0xtlt/forge @ \
dd88c427c389355f21372f0a737e8c94f149fd22, MIT OR Apache-2.0, full-depth re-clone 2026-12-11, tip == \
pin VERIFIED, quotes re-verified at the pin): #1145 (e13675dd, 2026-12-11) 'fix(security): private \
$FORGE_HOME and scheduler state' — the threat verbatim: 'every lock or state file (slots, waiting, \
builds.lock, owner, mem.lock, mem.mark, mem-state.tsv, mem-active/*, rss-weights.*) 0600. Another \
account could open a 0644 slot file and flock it, so builds waited for a slot no process of the user \
held. An existing $FORGE_HOME keeps its mode; an existing scheduler/ of the user's that others can \
enter is made 0700.' crates/forge-tool/src/scheduler.rs `open` (:69, the 0600 OpenOptionsExt::mode \
on the create), `write_private` (:79), `create_root` (:93) whose doc (:87-92) carries the heal law \
'The scheduler's own directory, which earlier versions created `0755`, is made `0700` again when it \
is the user's: its files were created readable by everybody, and whoever can open a slot file can \
lock it' — the heal opens the dir O_DIRECTORY|O_NOFOLLOW, checks uid == geteuid and mode & 0o077 != 0, \
then fchmods 0700 (the follow-up commit 'tighten root via fchmod'); per-build dirs via \
DirBuilderExt::mode(0o700); $FORGE_HOME/cache + index-cache created private 'so the home is 0700 \
whichever writer creates it first'. ⭐ FOLD-TO-FACE GATE (verdict-gate condition 1) ADJUDICATED — \
NOT FIRED: the rule's own axes are the coordination-file AVAILABILITY threat (the foreign flock) and \
the HEAL of existing permissive state; the fixture carries all three arms standalone (mode-at-creation; \
the foreign read-only fd taking the exclusive lock and the owner's try-lock reporting WouldBlock — a \
real flock on the real fs; the heal of the own 0755 dir with the home untouched, the foreign-uid \
decision, the planted-link non-follow). The WRITE MECHANICS are cited, never re-owned: the 0600-temp \
+ rename atomic write and the O_NOFOLLOW config open → `load-path-per-component-trust-walk` (B483); the \
parent-resolve no-follow pole → `sqlite-store-path-nofollow-parent-resolve` (B415); the \
exclusive-temp / close-before-rename discipline → the B414 face on rust_perf entries_56 \
`exclusive-mkdir-temp-resource-reservation`. COMPOSE BOTH DIRECTIONS (T1 dedup re-run at landing \
HEAD, 3+ vocabularies — `flock|lock file|slot file|0644|readable ... lock|another account`, \
`heal|tighten|chmod existing|0o077`, `0600|0700|OpenOptionsExt::mode|DirBuilderExt` — zero owner of \
the lockable-coordination-file or heal-existing axes): `secret-file-create-without-0600` owns the \
CONFIDENTIALITY of credential-named files (its vocabulary is secret/token/password; a slot lock \
holds no secret and its detector stays silent on it) — THIS is the same 0600 shape on the \
AVAILABILITY axis for files that hold no secret at all; `unix-socket-owner-only-three-layer` (B487) \
owns the socket ownership chain (refuse-existing + parent gate + peer uid) — a sibling local-IPC \
surface; `caller-exclusive-lock-asserted-never-taken` (rust_perf entries_96) is lock CUSTODY within \
one owner, not who may take the lock. REGIME: build tools, package managers, daemons and job pools \
that coordinate through lock/marker files under a per-user home on multi-user machines (shared \
servers, CI hosts with several service accounts, lab boxes). ANTI-REGIMES: single-account sandboxes \
/ containers with one uid (no other account to take the lock); locks DELIBERATELY shared across \
accounts (a group-owned system spool — the mode is then the policy, and the group is the trust \
decision); locks held on fds the tool opens BEFORE dropping privileges. Suggest-only: which files are \
coordination state, and whether to heal or refuse a permissive existing directory, are the tool's \
decisions. Detector: none at landing (the coordination-role of a file is not parse-only-provable — \
the create site alone cannot tell a slot lock from a log). Fixture: fixtures/b489_sec_fixtures.rs \
f489_r3a-r3c. Batch 489 / Plan 468 / Research 501 (verdict gate 2968a6a5 round-1 AGREE, condition 1 \
the fold gate — adjudicated rule).".to_string(),
            buggy_code: r#"use std::fs::{self, File, OpenOptions};
use std::path::Path;

// Slot locks under the tool's home: created by the umask (0644 typical),
// readable by every account on the machine — and flock needs only a read fd.
pub fn open_slot(dir: &Path, n: usize) -> std::io::Result<File> {
    fs::create_dir_all(dir)?;
    OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(dir.join(format!("slot-{n}.lock")))
}
"#.to_string(),
            fixed_code: r#"use std::fs::{self, File, OpenOptions};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::Path;

// Private from birth: the mode rides the create call (a umask can only
// clear bits), so no other account can even open a slot to lock it.
pub fn open_slot(dir: &Path, n: usize, euid: u32) -> std::io::Result<File> {
    fs::DirBuilder::new().recursive(true).mode(0o700).create(dir)?;
    heal_own_dir(dir, euid)?;
    OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .mode(0o600)
        .open(dir.join(format!("slot-{n}.lock")))
}

// Heal what an older version left behind: the tool's OWN state dir, only
// when it is this user's and others can enter it — never through a link,
// never the user's home above it.
fn heal_own_dir(dir: &Path, euid: u32) -> std::io::Result<()> {
    let md = fs::symlink_metadata(dir)?;
    if !md.file_type().is_symlink() && md.uid() == euid && md.mode() & 0o077 != 0 {
        fs::set_permissions(dir, fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}
"#.to_string(),
            family: SecFamily::InputValidation,
        },

        // ══ userns-gid0-identity-map-trust (InputValidation; suggest-only; Batch 489) ══
        SecRule {
            rule_id: "userns-gid0-identity-map-trust".to_string(),
            sec_concept: "a trust check that accepts writes by ROOT'S GROUP (`gid == 0`) — the \
group-writable clause of a load-path / config / plugin trust walk — is only sound in the INITIAL \
user namespace: inside a Linux user namespace (bubblewrap, Flatpak, toolbox, rootless containers) \
the group numbered 0 is whatever the namespace's gid_map takes from its PARENT — the user's own \
group under `unshare -Ur` (`0 1000 1`), the parent's 0 under a NESTED namespace (`0 0 1` — which a \
'does 0 map to 0' half-check mistakes for the host's root group), the parent's 0 relocated under \
Podman keep-id (`1001 0 1`) — and other users may be in that group. So trust gid 0 for writes ONLY \
when `/proc/self/gid_map` is EXACTLY the identity map (one range `0 0 4294967295`); any other map, \
an absent file or an unreadable/malformed one → no group is trusted for writes, gid 0 included \
(fail closed). The map must be read FIRST, before any early return of the trust computation, so no \
path returns a group set the namespace has not cleared. SOURCE (0xtlt/forge @ \
dd88c427c389355f21372f0a737e8c94f149fd22, MIT OR Apache-2.0, full-depth re-clone 2026-12-11, tip == \
pin VERIFIED, quotes re-verified at the pin): #1149 (b40a68ff, 2026-12-11) 'trust: trust gid 0 on \
Linux only when /proc/self/gid_map is the identity map (fixes nested user namespaces)' ('Supersedes \
#809, #962, #678'; the in-window precursor #720 2026-12-09 'trust private groups and user-namespace \
parents on Linux' is the same law's first half — read at T0, carried here, never a separate row). \
crates/forge-tool/src/trust.rs `identity` (:419-423) 'Is `map` (`/proc/self/uid_map` or `gid_map`) \
the initial user namespace's, every id itself? Not if it cannot be read.' + `strict_in` (:425-439) \
doc 'root's group may write only in the initial namespace, the one whose map is the identity. In any \
other the id numbered 0 is the group the map takes from the parent namespace: this user's own group \
under `unshare -Ur` (`0 1000 1`), and the parent's id 0, no longer root's, under `unshare -Ur \
unshare -Ur` (`0 0 1`) or Podman's `keep-id` (`1001 0 1`). Other users may be in that group. So no \
group may write there, nor when the map cannot be read.' + the read-first ordering (:140-141) 'Read \
first: every return below, the early ones included, must trust no group outside the initial user \
namespace.'; docs/security.md Backend trust: 'whenever `/proc/self/gid_map` is not the initial user \
namespace's identity map (`0 0 4294967295`), or cannot be read, no group is trusted for writes, gid 0 \
included.' COMPOSE BOTH DIRECTIONS (T1 dedup re-run at landing HEAD, 3+ vocabularies — \
`gid_map|uid_map|user namespace|userns|unshare`, `gid 0|gid == 0|root's group|wheel`, \
`overflowuid|keep-id|bubblewrap|rootless` — zero owner; the only `unshare` hits are unrelated \
'unshared' prose): THIS REFINES the trusted-group predicate of `load-path-per-component-trust-walk` \
(B483) — that rule's fixed walk passes `&|gid| gid == 0` as its trusted-group predicate, sound on \
macOS and in the initial namespace, unsound inside a user namespace; the walk stays B483's, the \
predicate's namespace gate is THIS rule (forge's backend-plugin trust check is B483's second instance, \
recorded there). `secret-file-create-without-0600` / `shared-scheduler-state-files-private-heal-existing` \
(this batch) are the WRITE side's modes — THIS is the READ side's trust in what others may have \
written. REGIME: Linux tools that decide whether to load/execute/trust a file by its owner and \
group-write bits (plugin/backend loaders, config anchors, private-tmp parents, store roots) and run \
inside sandboxes or rootless containers as often as on the host. ANTI-REGIMES: macOS / BSD (no user \
namespaces — gid 0 is root's group on every path; the check is identity by construction); tools that \
already refuse ALL group-writable components (nothing to gate); a trust decision delegated to the \
kernel (O_NOFOLLOW-only opens, fs-verity) that never reads group bits. Suggest-only: whether a \
non-identity namespace refuses or degrades (forge refuses group writes and keeps owner checks) is \
the tool's policy. Detector: none at landing (a `gid == 0` comparison is not parse-only-attributable \
to a trust decision). Fixture: fixtures/b489_sec_fixtures.rs f489_r4a-r4e. Batch 489 / Plan 468 / \
Research 501 (verdict gate 2968a6a5 round-1 AGREE).".to_string(),
            buggy_code: r"// The trust walk's group clause: root's group may write a component.
// Sound in the initial namespace — inside a user namespace gid 0 is
// whatever group the namespace's gid_map took from its parent.
pub fn trusted_group(gid: u32) -> bool {
    gid == 0
}

pub fn component_trusted(mode: u32, gid: u32) -> bool {
    let sticky = mode & 0o1000 != 0;
    if mode & 0o002 != 0 && !sticky {
        return false;
    }
    !(mode & 0o020 != 0 && !sticky && !trusted_group(gid))
}
".to_string(),
            fixed_code: r#"use std::fs;

/// The initial user namespace's map: ONE range, every id itself.
/// Unreadable or malformed is not the identity (fail closed).
fn identity(map: Option<&str>) -> bool {
    let Some(map) = map else { return false };
    let ranges: Option<Vec<[u64; 3]>> = map
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let v: Option<Vec<u64>> = l.split_whitespace().map(|f| f.parse().ok()).collect();
            v.and_then(|v| <[u64; 3]>::try_from(v).ok())
        })
        .collect();
    ranges.is_some_and(|r| r == [[0, 0, u64::from(u32::MAX)]])
}

/// Read the map FIRST — every later return must already be gated by it.
pub fn trusted_groups() -> Vec<u32> {
    let gid_map = fs::read_to_string("/proc/self/gid_map").ok();
    if cfg!(target_os = "linux") && !identity(gid_map.as_deref()) {
        return Vec::new(); // no group may write, gid 0 included
    }
    vec![0]
}

pub fn component_trusted(mode: u32, gid: u32, trusted: &[u32]) -> bool {
    let sticky = mode & 0o1000 != 0;
    if mode & 0o002 != 0 && !sticky {
        return false;
    }
    !(mode & 0o020 != 0 && !sticky && !trusted.contains(&gid))
}
"#.to_string(),
            family: SecFamily::InputValidation,
        },

        // ══ pool-tail-guard-deliberate-overread (UnsafeHygiene; suggest-only; Batch 501 slice 2) ══
        SecRule {
            rule_id: "pool-tail-guard-deliberate-overread".to_string(),
            sec_concept: "a deliberate overread past a buffer's LOGICAL end is UB in Rust unless the ALLOCATION guarantees the slack — so an overread-as-branch-elimination pattern (an unconditioned wide load at the last word, kept unconditional to drop a bounds branch from the hot loop) requires the allocator to OVER-ALLOCATE a named tail guard and the contract to be NAMED AT BOTH SITES: the allocation carries the guard bytes (+16 B for an unconditioned 64-bit load pair) and the reading side documents the guard it relies on — never an implicit assumption that the allocation happens to be large enough. THE SOURCE (ericflo/webgpu-virtual-mesh @ 563e2b04bdfeeb52ebbcc7da6d061f2a433a4167, Apache-2.0 — LICENSE verified in-tree at the T0; T0 clone .raw/webgpu-virtual-mesh 2026-12-12, HEAD == pin EXACT; two-lane reader verification, quotes byte-verified at the pin): shared-pool.ts:124-129 verbatim — '// +16B tail guard guarantees unconditional (wIdx, wIdx+1) 64-bit coalesced vector loads stay 100% in-bounds!' + 'size: this.budgetBytes + 16,' (the allocator site; duplicated at gpu-pool.ts:172-175 with the same comment); the reader site render_mesh.wgsl:72-75 — 'let wIdx = baseWord + (bitPos >> 5u);' / 'let w0 = pagePool[wIdx];' / 'let w1 = pagePool[wIdx + 1u];' (w1 read UNCONDITIONALLY even when bitPos's word pair is the buffer's last); the overread-as-branch-elimination motivation virtual_mesh_scene.wgsl:1201-1202 — '// bx <= 15, by <= 15 -> bx + by <= 30 <= 32 ALWAYS: single 64-bit load unpacks gx & gy unconditionally,' + '// +1 tail word unpacks gz ONLY when posBits > 32!' (pw1 at :1209 loaded unconditionally, the unpack gated). THE RUST PORTING HAZARD (why this is a sec rule, not a perf note): in TypeScript the read past logical length within the allocation returns slack; in Rust an out-of-bounds READ past the allocation is UNDEFINED BEHAVIOR — slice indexing panics (safe) and raw-pointer reads are UB (the UB class: reading allocated-but-never-written memory is fine for integers but the PATTERN is unbounded unless the allocation provably covers it). THE LAW FOR THE RUST SHAPE: (1) the allocation over-allocates by the guard the widest unconditional load needs (16 B for a 64-bit pair at the last word), (2) BOTH sites name the contract (the allocator's comment IS the contract; the reader's doc names the guard it relies on — the source names it at BOTH, the correctness is the pair, not either half), (3) the guard is counted IN the capacity arithmetic (budgetBytes + 16, not hidden in a rounding step where a resize would drop it), (4) debug builds may assert the true bound (index < logical_len + guard_words) so the invariant is checked where the cost is acceptable. ANTI-REGIMES: a bounded/index-checked read (no overread, no guard needed — the guard is FOR the unconditioned-load optimization, never a substitute for bounds checks on variable indexing); untrusted-input-driven offsets (the guard covers a PROVEN bound — bx + by <= 30 <= 32 — never an attacker-controlled index); a guard named at only ONE site (the other half drifts — a reader change widening the load past the guard is silent UB). Detector: none at landing (the pattern needs the allocator/reader pair knowledge; vocabulary-gated, deferred). Suggest-only: the guard width and the assert policy are the pipeline's contract. Fixture: fixtures/b501s2_sec_fixtures.rs (the guard pair — an over-allocating pool whose unconditioned last-word pair load stays in bounds, vs the planted undguarded reallocation where a resize drops the guard and the load is UB-shaped — caught by the bounds oracle; the single-site drift arm). Source: ericflo/webgpu-virtual-mesh @ 563e2b04 (Apache-2.0). Plan 479 / Research 507 (candidate 14, the sec glance graded RULE at authoring — the plan's drop-or-note conditional resolved RULE because the Rust-porting hazard is a real UB class the corpus's UnsafeHygiene family lacks). Batch 501 slice 2.".to_string(),
            buggy_code: r"// THE DEFECT: a pool whose allocation is sized to the LOGICAL
// budget, read through a raw window that loads the last word PAIR
// unconditionally (branch-free hot loop). The +1 load reads past
// the allocation when wIdx is the last word — UB-shaped in Rust.
#![allow(dead_code)]

struct PagePool {
    words: Vec<u32>, // sized exactly budget_words — no guard
}

impl PagePool {
    fn word_pair(&self, w_idx: usize) -> (u32, u32) {
        // w_idx may be the LAST word; w_idx + 1 is read unconditionally
        // to keep the hot loop branch-free. With no tail guard this is
        // an out-of-bounds read at the buffer's end.
        unsafe { (
            *self.words.as_ptr().add(w_idx),
            *self.words.as_ptr().add(w_idx + 1), // UB at the last word
        ) }
    }
}
".to_string(),
            fixed_code: r"// THE FIX: the allocation over-allocates a NAMED tail guard (16 B
// = one 64-bit pair) counted IN the capacity arithmetic, and BOTH
// sites carry the contract; debug asserts the true bound.
#![allow(dead_code)]

const TAIL_GUARD_WORDS: usize = 2; // one 64-bit pair: 16 B

struct PagePool {
    words: Vec<u32>,
    logical_words: usize,
}

impl PagePool {
    /// Allocator site: budget + TAIL_GUARD_WORDS — the guard is part
    /// of the allocation arithmetic, never a rounding accident.
    fn new(logical_words: usize) -> Self {
        Self {
            words: vec![0; logical_words + TAIL_GUARD_WORDS],
            logical_words: logical_words,
        }
    }

    /// Reader site: the unconditioned pair load RELIES ON the guard —
    /// named here, and debug-asserted so a reader-side widening past
    /// the guard fails loud instead of silently reading UB.
    fn word_pair(&self, w_idx: usize) -> (u32, u32) {
        debug_assert!(w_idx + 1 < self.logical_words + TAIL_GUARD_WORDS);
        unsafe { (
            *self.words.as_ptr().add(w_idx),
            *self.words.as_ptr().add(w_idx + 1),
        ) }
    }
}
".to_string(),
            family: SecFamily::UnsafeHygiene,
        },

    ]
}
