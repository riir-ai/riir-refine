//! Batch 467 `rust_perf` fixture preflight — the vLLM KV-offload distill
//! pool's Batch 7 (Plan 445; Research 478). Source: vllm-project/vllm @
//! `a43016526` (the verdict pin — T0 re-clone 2026-12-07: the live tip
//! has MOVED to `ea1e6f65f` (9 commits touching the distill surface) and
//! NONE of them touch the eight rules' quote sites (verified
//! per-function at the pin via `git show`), so the pin stays the quote
//! authority; blobless sparse clone; Apache-2.0). The batch: the Lane B
//! B− remainder eight — the commit-refusal fail-fast (R1), the
//! shared-prefix junction pin (R2), the partial-tail verified load set
//! (R3), the largest-stage shared chunk geometry (R4), the store
//! cursor's partial-acceptance resume (R5), the null placeholder's
//! preserved offsets (R6), the derived mapping's tiling certification
//! (R7), and the defer-only-on-viable-pending scan semantics (R8). ALL
//! suggestion-only `NotBenchable` — no GOAT cell owed by grade.
//!
//! Original plain-Rust synthesis — every LAW re-authored as a neutral
//! model, never upstream code, no external deps.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b467_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms (R1 `commit-refusal-fail-fast-recompute`):
//! - `f467_r1a` THE REFUSAL RECOMPUTES: one missing key → None → hits 0,
//!   no load prepared, the recompute flag set.
//! - `f467_r1b` THE EVERY-EXIT RELEASE: a dropped plan releases via the
//!   empty commit (the manager saw the release call).
//! - `f467_r1c` THE EMPTY-IS-RELEASE CONTRACT: an empty commit is the
//!   release (None), never an OK; a committed set is never empty.
//! - `f467_r1d` THE TAMPER: the partial-commit form waits (reports hits)
//!   on a set that cannot be served.
//!
//! Arms (R2 `shared-prefix-junction-pin`):
//! - `f467_r2a` THE ZERO-HIT PIN: a miss ending at a sparse cut pins the
//!   junction — the next lookup's recompute retains the state.
//! - `f467_r2b` THE MONOTONE: a lower external cut never lowers what the
//!   local prefix cache set.
//! - `f467_r2c` THE CONFIRMED-ONLY: a pending lookup carries no junction
//!   and pins nothing.
//! - `f467_r2d` THE TAMPER: the dropped-junction form never pins — the
//!   fork state is re-prefilled every revisit.
//!
//! Arms (R3 `partial-tail-hit-verified-load-set`):
//! - `f467_r3a` THE VERIFIED SET: tail + container resident → the hit.
//! - `f467_r3b` THE EVICTED CONTAINER: the container gone → 0, never a
//!   tail hit over a missing chunk.
//! - `f467_r3c` THE PENDING VIABILITY: a pending tail with no complete
//!   hit defers (None); a decided miss resolves 0 now.
//! - `f467_r3d` THE TAMPER: the tail-only form reports the boundary the
//!   load cannot serve.
//!
//! Arms (R4 `largest-stage-shared-chunk-geometry`):
//! - `f467_r4a` THE MAX PICKS LARGEST: mixed stages → the largest block
//!   size is the geometry.
//! - `f467_r4b` THE CONSUMERS AGREE: the scheduler's copy and every
//!   stage's worker derive identical chunk counts and rows.
//! - `f467_r4c` THE TAMPER: per-stage sizing desyncs — a small-block
//!   stage's chunk edge lands mid-row for the large stage.
//! - `f467_r4d` THE EQUAL STAGES: homogeneous stages keep the shared
//!   grid (the max is trivially every stage).
//!
//! Arms (R5 `store-cursor-partial-acceptance-resume`):
//! - `f467_r5a` THE CUT-AT-FIRST-DECLINED: a partial acceptance re-offers
//!   the declined prefix next step — nothing skipped.
//! - `f467_r5b` THE MONOTONE: a finish-time clamp never rewinds the
//!   cursor past stored chunks.
//! - `f467_r5c` THE FINISHED LOSS: a finished request's leftover is
//!   counted exactly once.
//! - `f467_r5d` THE TAMPER: the jump-to-range-end form silently skips
//!   the declined tail.
//!
//! Arms (R6 `positional-transfer-null-placeholder-preserves-offsets`):
//! - `f467_r6a` THE OFFSETS PRESERVED: a null placeholder keeps its slot;
//!   later blocks land at their logical offsets.
//! - `f467_r6b` THE FENCE EXCLUSION: the null is not a write candidate.
//! - `f467_r6c` THE REACHABLE-NULL REFUSAL: a null under the store mask
//!   refuses the chunk.
//! - `f467_r6d` THE TAMPER: the compacted form shifts a later write one
//!   slot down.
//!
//! Arms (R7 `derived-mapping-certified-by-tiling-assert`):
//! - `f467_r7a` THE CERTIFIED MAPPING: an exact-partition mapping passes
//!   the construction assert.
//! - `f467_r7b` THE OVERLAP REFUSES: two writers on one byte range panic
//!   the certification loudly.
//! - `f467_r7c` THE FALLBACK TILES TOO: the opaque fallback (page whole,
//!   one writer) passes the same predicate.
//! - `f467_r7d` THE TAMPER: a gap in the partition slips an uncertified
//!   mapping past a checker-less consumer.
//!
//! Arms (R8 `defer-only-on-viable-pending`):
//! - `f467_r8a` THE RETRY CONTINUES: a RETRY mid-scan keeps scanning —
//!   the async lookups for the rest get kicked.
//! - `f467_r8b` THE MISS STOPS NOW: a decided miss ends the scan at once.
//! - `f467_r8c` THE DEFERRAL IS NONE: a pending defers — never a partial
//!   count.
//! - `f467_r8d` THE TAMPER: the break-on-retry form never kicks the
//!   remaining keys (the starvation loop).

// ── R1 — the commit refusal fails fast to a recompute. ──────────────

#[derive(Clone, Copy, PartialEq, Debug)]
enum Res1 {
    Hit,
    #[allow(dead_code)] // the honest model's full class set
    Pending,
    #[allow(dead_code)]
    Miss,
}

struct Manager1 {
    resident: std::collections::HashMap<u64, Res1>,
    release_calls: std::cell::Cell<usize>,
}

impl Manager1 {
    fn commit_hits(&self, keys: &[u64]) -> Option<Vec<u64>> {
        if keys.is_empty() {
            self.release_calls.set(self.release_calls.get() + 1);
            return None; // the release, not a no-op
        }
        if keys
            .iter()
            .any(|k| self.resident.get(k) != Some(&Res1::Hit))
        {
            return None;
        }
        Some(keys.to_vec())
    }
}

struct Caller1<'a> {
    manager: &'a Manager1,
    prepared_load: Option<Vec<u64>>,
    recomputed: bool,
}

impl<'a> Caller1<'a> {
    fn take_hits(&mut self, keys: &[u64]) -> usize {
        match self.manager.commit_hits(keys) {
            None => {
                self.prepared_load = None;
                self.recomputed = true;
                0
            }
            Some(src) => {
                self.prepared_load = Some(src);
                keys.len()
            }
        }
    }
    fn plan_dropped(&mut self) {
        if self.prepared_load.take().is_some() {
            let _ = self.manager.commit_hits(&[]);
        }
    }
}

/// THE REFUSAL RECOMPUTES: one missing key → None → hits 0, no load
/// prepared, the recompute flag set.
#[test]
fn f467_r1a_refusal_recomputes_without_preparing_a_load() {
    let mgr = Manager1 {
        resident: [(1u64, Res1::Hit)].into_iter().collect(),
        release_calls: std::cell::Cell::new(0),
    };
    let mut c = Caller1 {
        manager: &mgr,
        prepared_load: None,
        recomputed: false,
    };
    let hits = c.take_hits(&[1, 2]); // 2 is missing
    assert_eq!(hits, 0);
    assert!(c.recomputed, "must recompute instead of waiting");
    assert!(c.prepared_load.is_none(), "never prepare a load on refusal");
}

/// THE EVERY-EXIT RELEASE: a dropped plan releases via the empty commit.
#[test]
fn f467_r1b_dropped_plan_releases_the_commit_on_every_exit_path() {
    let mgr = Manager1 {
        resident: [(1u64, Res1::Hit), (2u64, Res1::Hit)].into_iter().collect(),
        release_calls: std::cell::Cell::new(0),
    };
    let mut c = Caller1 {
        manager: &mgr,
        prepared_load: None,
        recomputed: false,
    };
    assert_eq!(c.take_hits(&[1, 2]), 2);
    c.plan_dropped(); // the core dropped the hit
    assert!(
        mgr.release_calls.get() == 1,
        "the empty commit must release the plan"
    );
    assert!(c.prepared_load.is_none());
}

/// THE EMPTY-IS-RELEASE CONTRACT: an empty commit is the release (None),
/// never an OK; a committed set is never empty.
#[test]
fn f467_r1c_empty_keys_is_the_release_never_an_ok() {
    let mgr = Manager1 {
        resident: [(1u64, Res1::Hit)].into_iter().collect(),
        release_calls: std::cell::Cell::new(0),
    };
    // An empty commit returns None (a committed set is never empty).
    assert_eq!(mgr.commit_hits(&[]), None);
    assert_eq!(mgr.release_calls.get(), 1, "handled as a release");
    // A refusal over real keys does NOT count as a release.
    let _ = mgr.commit_hits(&[9]);
    assert_eq!(mgr.release_calls.get(), 1);
}

/// THE TAMPER: the partial-commit form waits (reports hits) on a set
/// that cannot be served.
#[test]
#[should_panic(expected = "partial commit served a set with a missing key")]
fn f467_r1d_tamper_partial_commit_waits_on_an_unservable_set() {
    let resident: std::collections::HashMap<u64, Res1> = [(1u64, Res1::Hit)].into_iter().collect();
    // The buggy form: commit what it can, report the hits.
    let keys: &[u64] = &[1, 2];
    let hits: usize = keys
        .iter()
        .filter(|k| resident.get(*k) == Some(&Res1::Hit))
        .count();
    assert_eq!(hits, 1);
    // The honest model refuses the whole set — the tamper's report of a
    // hit over an unservable set is the defect, so the assertion the
    // fixed form would make must fail here.
    assert!(
        keys.iter().all(|k| resident.get(k) == Some(&Res1::Hit)),
        "partial commit served a set with a missing key"
    );
}

// ── R2 — the shared-prefix junction pin. ────────────────────────────

struct Request2 {
    num_computed_tokens: usize,
    shared_prefix_boundary: usize,
}

struct Outcome2 {
    num_hit_tokens: usize,
    junction_boundary: Option<usize>,
}

fn pin_junction(req: &mut Request2, boundary: usize, num_hit_tokens: usize) {
    if boundary <= req.num_computed_tokens + num_hit_tokens {
        return;
    }
    if boundary > req.shared_prefix_boundary {
        req.shared_prefix_boundary = boundary;
    }
}

fn on_lookup2(req: &mut Request2, out: &Outcome2) {
    if let Some(b) = out.junction_boundary {
        pin_junction(req, b, out.num_hit_tokens);
    }
}

/// THE ZERO-HIT PIN: a miss ending at a sparse cut pins the junction.
#[test]
fn f467_r2a_zero_hit_miss_at_a_sparse_cut_still_pins_the_junction() {
    let mut req = Request2 {
        num_computed_tokens: 0,
        shared_prefix_boundary: 0,
    };
    let out = Outcome2 {
        num_hit_tokens: 0,
        junction_boundary: Some(16), // the sparse cut
    };
    on_lookup2(&mut req, &out);
    assert_eq!(
        req.shared_prefix_boundary, 16,
        "zero cannot pin a junction — but a confirmed cut can"
    );
}

/// THE MONOTONE: a lower external cut never lowers what the local set.
#[test]
fn f467_r2b_a_lower_cut_never_lowers_the_local_boundary() {
    let mut req = Request2 {
        num_computed_tokens: 0,
        shared_prefix_boundary: 24, // e.g. the local prefix cache set it
    };
    let out = Outcome2 {
        num_hit_tokens: 0,
        junction_boundary: Some(16),
    };
    on_lookup2(&mut req, &out);
    assert_eq!(req.shared_prefix_boundary, 24, "never lower a junction");
}

/// THE CONFIRMED-ONLY: a pending lookup carries no junction, pins
/// nothing.
#[test]
fn f467_r2c_a_pending_lookup_never_pins() {
    let mut req = Request2 {
        num_computed_tokens: 0,
        shared_prefix_boundary: 0,
    };
    // The pending outcome: no confirmed junction boundary.
    let out = Outcome2 {
        num_hit_tokens: 0,
        junction_boundary: None,
    };
    on_lookup2(&mut req, &out);
    assert_eq!(req.shared_prefix_boundary, 0);
}

/// THE TAMPER: the dropped-junction form never pins — the fork state is
/// re-prefilled every revisit (the heal never happens).
#[test]
#[should_panic(expected = "dropped junction: the fork state never heals")]
fn f467_r2d_tamper_dropped_junction_never_heals_the_fork() {
    let mut req = Request2 {
        num_computed_tokens: 0,
        shared_prefix_boundary: 0,
    };
    let out = Outcome2 {
        num_hit_tokens: 0,
        junction_boundary: Some(16),
    };
    // The buggy form ignores the junction entirely.
    if out.num_hit_tokens > 0 {
        req.shared_prefix_boundary = 16;
    }
    // The fixed form must have pinned it for the recompute to retain.
    assert!(
        req.shared_prefix_boundary == 16,
        "dropped junction: the fork state never heals"
    );
}

// ── R3 — the partial-tail hit verifies the whole load set. ──────────

#[derive(Clone, Copy, PartialEq, Debug)]
enum Res3 {
    Hit,
    Pending,
    Miss,
}

struct Manager3 {
    resident: std::collections::HashMap<u64, Res3>,
    lookups: std::cell::Cell<usize>,
}

impl Manager3 {
    fn lookup(&self, k: u64) -> Res3 {
        self.lookups.set(self.lookups.get() + 1);
        *self.resident.get(&k).unwrap_or(&Res3::Miss)
    }
}

/// Returns (boundary, pending). The container (the bridge chunk the
/// tail's load also reads) is looked up ONCE, only if needed.
fn fine_hit3(mgr: &Manager3, container: u64, tail: u64) -> (usize, bool) {
    match mgr.lookup(container) {
        Res3::Miss => return (0, false), // the container is gone
        Res3::Pending => return (0, true),
        Res3::Hit => {}
    }
    match mgr.lookup(tail) {
        Res3::Miss => (0, false),
        Res3::Pending => (0, true),
        Res3::Hit => (28, false), // every key verified
    }
}

/// THE VERIFIED SET: tail + container resident → the hit.
#[test]
fn f467_r3a_verified_set_reports_the_hit() {
    let mgr = Manager3 {
        resident: [(10u64, Res3::Hit), (11u64, Res3::Hit)]
            .into_iter()
            .collect(),
        lookups: std::cell::Cell::new(0),
    };
    let (boundary, pending) = fine_hit3(&mgr, 10, 11);
    assert_eq!((boundary, pending), (28, false));
    assert_eq!(mgr.lookups.get(), 2, "each key looked up once");
}

/// THE EVICTED CONTAINER: the container gone → 0, never a tail hit over
/// a missing chunk.
#[test]
fn f467_r3b_evicted_container_answers_zero_not_a_tail_hit() {
    let mgr = Manager3 {
        resident: [(11u64, Res3::Hit)].into_iter().collect(), // tail only
        lookups: std::cell::Cell::new(0),
    };
    let (boundary, pending) = fine_hit3(&mgr, 10, 11);
    assert_eq!((boundary, pending), (0, false));
    assert_eq!(
        mgr.lookups.get(),
        1,
        "the missing container stops before the tail lookup"
    );
}

/// THE PENDING VIABILITY: a pending defers only while viable.
#[test]
fn f467_r3c_pending_defers_only_while_viable_miss_resolves_now() {
    let pending_mgr = Manager3 {
        resident: [(10u64, Res3::Hit), (11u64, Res3::Pending)]
            .into_iter()
            .collect(),
        lookups: std::cell::Cell::new(0),
    };
    let (b, p) = fine_hit3(&pending_mgr, 10, 11);
    assert_eq!((b, p), (0, true), "a pending defers");
    let miss_mgr = Manager3 {
        resident: [(10u64, Res3::Hit), (11u64, Res3::Miss)]
            .into_iter()
            .collect(),
        lookups: std::cell::Cell::new(0),
    };
    let (b, p) = fine_hit3(&miss_mgr, 10, 11);
    assert_eq!((b, p), (0, false), "a decided miss resolves 0 now");
}

/// THE TAMPER: the tail-only form reports the boundary the load cannot
/// serve.
#[test]
#[should_panic(expected = "reported a tail the load cannot serve")]
fn f467_r3d_tamper_tail_only_report_requests_a_missing_chunk() {
    let resident: std::collections::HashMap<u64, Res3> = [(11u64, Res3::Hit)].into_iter().collect();
    // The buggy form: the tail hits, report 28 — the container (10) is
    // never checked.
    if resident.get(&11) == Some(&Res3::Hit) {
        // The honest model requires the container resident too.
        assert!(
            resident.get(&10) == Some(&Res3::Hit),
            "reported a tail the load cannot serve"
        );
    }
}

// ── R4 — the largest-stage shared chunk geometry. ───────────────────

#[derive(Clone, Copy)]
struct Stage4 {
    bytes_per_block: usize,
}

fn shared_geometry4(stages: &[Stage4]) -> usize {
    stages
        .iter()
        .map(|s| s.bytes_per_block)
        .max()
        .expect("at least one stage")
}

fn rows_per_chunk4(region_bytes: usize, stages: &[Stage4]) -> usize {
    (region_bytes / shared_geometry4(stages)).max(1)
}

/// THE MAX PICKS LARGEST: mixed stages → the largest block size.
#[test]
fn f467_r4a_the_max_picks_the_largest_stage() {
    let stages = [
        Stage4 {
            bytes_per_block: 512,
        },
        Stage4 {
            bytes_per_block: 2048,
        },
    ];
    assert_eq!(shared_geometry4(&stages), 2048);
    let stages = [
        Stage4 {
            bytes_per_block: 4096,
        },
        Stage4 {
            bytes_per_block: 1024,
        },
    ];
    assert_eq!(shared_geometry4(&stages), 4096);
}

/// THE CONSUMERS AGREE: the scheduler's copy and every stage's worker
/// derive identical chunk counts and rows.
#[test]
fn f467_r4b_every_consumer_derives_the_same_grid() {
    let stages = [
        Stage4 {
            bytes_per_block: 512,
        },
        Stage4 {
            bytes_per_block: 2048,
        },
        Stage4 {
            bytes_per_block: 1024,
        },
    ];
    let region = 1usize << 20;
    // Each consumer "holds a copy of one stage's config" but derives
    // from the SHARED geometry.
    let grids: Vec<usize> = stages
        .iter()
        .map(|_| rows_per_chunk4(region, &stages))
        .collect();
    assert!(grids.windows(2).all(|w| w[0] == w[1]));
    assert_eq!(grids[0], region / 2048);
}

/// THE TAMPER: per-stage sizing desyncs — a small-block stage's chunk
/// edge lands mid-row for the large stage.
#[test]
#[should_panic(expected = "per-stage geometry desynced the shared grid")]
fn f467_r4c_tamper_per_stage_sizing_desyncs_the_grid() {
    let stages = [
        Stage4 {
            bytes_per_block: 512,
        },
        Stage4 {
            bytes_per_block: 2048,
        },
    ];
    let region = 1usize << 20;
    let per_stage_rows: Vec<usize> = stages
        .iter()
        .map(|s| (region / s.bytes_per_block).max(1))
        .collect();
    // The fixed form: one shared grid.
    let shared = rows_per_chunk4(region, &stages);
    assert!(
        per_stage_rows.windows(2).all(|w| w[0] == w[1]) && per_stage_rows[0] == shared,
        "per-stage geometry desynced the shared grid"
    );
}

/// THE EQUAL STAGES: homogeneous stages keep the shared grid.
#[test]
fn f467_r4d_equal_stages_share_the_trivial_grid() {
    let stages = [
        Stage4 {
            bytes_per_block: 1024,
        },
        Stage4 {
            bytes_per_block: 1024,
        },
    ];
    assert_eq!(shared_geometry4(&stages), 1024);
    assert_eq!(rows_per_chunk4(4096, &stages), 4);
}

// ── R5 — the store cursor's partial-acceptance resume. ──────────────

struct Output5 {
    stored_keys: Vec<u64>,
    keys_to_retry: Vec<u64>,
}

fn prepare_store5(capacity: &mut usize, keys: &[u64]) -> Output5 {
    let take = (*capacity).min(keys.len());
    *capacity -= take;
    Output5 {
        stored_keys: keys[..take].to_vec(),
        keys_to_retry: keys[take..].to_vec(),
    }
}

fn advance5(cursor: &mut usize, range_end: usize, finish_clamp_horizon: usize) {
    let storable = range_end.min(finish_clamp_horizon);
    *cursor = (*cursor).max(storable);
}

/// The ONLY legal dip: the finish-tail's aligned segment, taken via an
/// explicit `min()` against the tail start (never a silent rewind).
fn first_live5(cursor: usize, tail_start: Option<usize>) -> usize {
    match tail_start {
        None => cursor,
        Some(t) => cursor.min(t),
    }
}

/// The carve-out is exercised: below the cursor at finish, above when
/// no tail exists.
#[test]
fn f467_r5b2_first_live_dips_only_for_the_finish_tail() {
    assert_eq!(first_live5(4, None), 4);
    assert_eq!(first_live5(4, Some(2)), 2, "the tail may start below");
    assert_eq!(first_live5(1, Some(2)), 1, "never above the cursor");
}

/// THE CUT-AT-FIRST-DECLINED: a partial acceptance re-offers the
/// declined prefix next step — nothing skipped.
#[test]
fn f467_r5a_partial_acceptance_cuts_at_the_first_declined_chunk() {
    let mut capacity = 2usize;
    let keys: Vec<u64> = (0..5).collect();
    let out = prepare_store5(&mut capacity, &keys);
    assert_eq!(out.stored_keys, vec![0, 1]);
    assert_eq!(out.keys_to_retry, vec![2, 3, 4]);
    // The next step re-offers from the cut: the cursor advanced to 2.
    let mut cursor = 0usize;
    advance5(&mut cursor, out.stored_keys.len(), usize::MAX);
    assert_eq!(cursor, 2, "the cursor sits at the first declined chunk");
}

/// THE MONOTONE: a finish-time clamp never rewinds past stored chunks.
#[test]
fn f467_r5b_the_finish_clamp_never_rewinds_the_cursor() {
    let mut cursor = 4usize;
    // The finish-time clamp lowers the storable horizon below the
    // cursor (some chunks were already stored).
    advance5(&mut cursor, 6, 3);
    assert_eq!(cursor, 4, "max(): the index must not move back");
    // Forward progress still works.
    advance5(&mut cursor, 6, 6);
    assert_eq!(cursor, 6);
}

/// THE FINISHED LOSS: a finished request's leftover is counted once.
#[test]
fn f467_r5c_a_finished_request_leftover_is_counted_once() {
    let mut capacity = 2usize;
    let keys: Vec<u64> = (0..5).collect();
    let out = prepare_store5(&mut capacity, &keys);
    let mut allocation_failures = 0usize;
    // A finished request is never re-offered: its leftover is a loss.
    let finished = true;
    if finished && !out.keys_to_retry.is_empty() {
        allocation_failures += 1;
    }
    assert_eq!(allocation_failures, 1);
}

/// THE TAMPER: the jump-to-range-end form silently skips the declined
/// tail.
#[test]
#[should_panic(expected = "declined chunks were skipped, never re-offered")]
fn f467_r5d_tamper_jumping_the_cursor_skips_declined_chunks() {
    let mut capacity = 2usize;
    let keys: Vec<u64> = (0..5).collect();
    let out = prepare_store5(&mut capacity, &keys);
    // The buggy form: advance to the FULL range end on any acceptance
    // (a fresh cursor overwritten — the skipped-declines defect).
    let cursor = keys.len();
    // The fixed form: the cursor must sit at the first declined chunk
    // so the tail re-offers next step.
    assert!(
        cursor == out.stored_keys.len(),
        "declined chunks were skipped, never re-offered"
    );
}

// ── R6 — the null placeholder's preserved offsets. ──────────────────

struct Transfer6 {
    /// Positional: nulls stay as 0 placeholders.
    block_ids: Vec<u64>,
    /// The write-candidate fence set: nulls EXCLUDED.
    write_candidates: Vec<u64>,
}

fn build6(slots: &[u64]) -> Transfer6 {
    let write_candidates: Vec<u64> = slots.iter().copied().filter(|b| *b != 0).collect();
    Transfer6 {
        block_ids: slots.to_vec(),
        write_candidates,
    }
}

fn chunk_store_ok6(block_ids: &[u64], reachable: &[bool]) -> bool {
    block_ids
        .iter()
        .zip(reachable.iter())
        .all(|(b, r)| *b != 0 || !*r)
}

/// THE OFFSETS PRESERVED: a null placeholder keeps its slot; later
/// blocks land at their logical offsets.
#[test]
fn f467_r6a_a_null_placeholder_keeps_every_later_offset() {
    let t = build6(&[7, 0, 9, 11]);
    assert_eq!(t.block_ids, vec![7, 0, 9, 11], "nulls stay in position");
    assert_eq!(t.block_ids[3], 11, "block 3's offset is untouched");
}

/// THE FENCE EXCLUSION: the null is not a write candidate.
#[test]
fn f467_r6b_null_slots_are_excluded_from_the_fence_set() {
    let t = build6(&[7, 0, 9, 11]);
    assert_eq!(t.write_candidates, vec![7, 9, 11]);
    assert!(!t.write_candidates.contains(&0));
}

/// THE REACHABLE-NULL REFUSAL: a null under the store mask refuses the
/// chunk.
#[test]
fn f467_r6c_a_reachable_null_refuses_the_chunk() {
    // Chunk blocks: [5, 0, 6]; the null is reachable under the mask.
    assert!(!chunk_store_ok6(&[5, 0, 6], &[true, true, true]));
    // An UNREACHABLE null is a plain skip — the chunk stores.
    assert!(chunk_store_ok6(&[5, 0, 6], &[true, false, true]));
    // No nulls at all: fine.
    assert!(chunk_store_ok6(&[5, 1, 6], &[true, true, true]));
}

/// THE TAMPER: the compacted form shifts a later write one slot down.
#[test]
#[should_panic(expected = "compaction shifted block 2's bytes onto slot 1")]
fn f467_r6d_tamper_compaction_shifts_later_writes() {
    let slots = [7u64, 0, 9];
    // The buggy form compacts: [7, 9] — block 2 (id 9) now lands at
    // position 1, which slot 1's consumer reads as block 1. The honest
    // model keeps the null placeholder in position 1, so block 2 sits at
    // POSITION 2.
    let compacted: Vec<u64> = slots.iter().copied().filter(|b| *b != 0).collect();
    let shifted_position = compacted
        .iter()
        .position(|b| *b == 9)
        .expect("block 2 present");
    assert_eq!(shifted_position, 1, "the compacted form moved block 2 up");
    let honest_position = slots.iter().position(|b| *b == 9).unwrap();
    assert_eq!(honest_position, 2, "the positional form holds the offset");
    assert!(
        shifted_position == honest_position,
        "compaction shifted block 2's bytes onto slot 1"
    );
}

// ── R7 — the derived mapping certified by a tiling assert. ──────────

fn is_exact_partition7(mut intervals: Vec<(usize, usize)>, size: usize) -> bool {
    intervals.sort_unstable();
    !intervals.is_empty()
        && intervals[0].0 == 0
        && intervals.last().unwrap().1 == size
        && intervals.windows(2).all(|w| w[0].1 == w[1].0)
}

#[derive(Clone, Copy)]
struct Run7 {
    offset: usize,
    len: usize,
}

#[derive(Clone, Copy)]
struct Mapping7 {
    runs: [Run7; 1],
    local_page: usize,
    opaque_fallback: bool,
}

fn verify_tiling7(per_rank: &[Mapping7], canonical_size: usize) {
    for m in per_rank {
        // Local runs are local-page relative (each rank's own view).
        let local: Vec<(usize, usize)> = m
            .runs
            .iter()
            .map(|r| {
                let base = if m.opaque_fallback { 0 } else { r.offset };
                (base % m.local_page, (base % m.local_page) + r.len)
            })
            .collect();
        assert!(
            is_exact_partition7(local, m.local_page),
            "runs do not cover the local page"
        );
    }
    let stored: Vec<(usize, usize)> = per_rank
        .iter()
        .flat_map(|m| m.runs.iter().map(|r| (r.offset, r.offset + r.len)))
        .collect();
    assert!(
        is_exact_partition7(stored, canonical_size),
        "writers do not tile the canonical page"
    );
}

/// THE CERTIFIED MAPPING: an exact-partition mapping passes.
#[test]
fn f467_r7a_an_exact_partition_passes_certification() {
    // 4 ranks x page 1024, canonical 4096: each rank's page whole at a
    // worker-exclusive offset — the opaque fallback shape tiles.
    let per_rank: Vec<Mapping7> = (0..4usize)
        .map(|r| Mapping7 {
            runs: [Run7 {
                offset: r * 1024,
                len: 1024,
            }],
            local_page: 1024,
            opaque_fallback: true,
        })
        .collect();
    verify_tiling7(&per_rank, 4096);
}

/// THE OVERLAP REFUSES: two writers on one byte range panic loudly.
#[test]
#[should_panic(expected = "runs do not cover the local page")]
fn f467_r7b_overlapping_writers_refuse_loudly() {
    let per_rank = vec![
        Mapping7 {
            runs: [Run7 {
                offset: 0,
                len: 1024,
            }],
            local_page: 1024,
            opaque_fallback: false,
        },
        // Rank 1 overlaps rank 0 AND leaves a gap at the top.
        Mapping7 {
            runs: [Run7 {
                offset: 512,
                len: 1024,
            }],
            local_page: 1024,
            opaque_fallback: false,
        },
    ];
    // Local-page halves do not tile a 1024 page; the LOCAL leg must
    // also fire loud (a wrong run len corrupts the rank's own page).
    verify_tiling7(&per_rank, 4096);
}

/// THE FALLBACK TILES TOO: the opaque fallback (page whole, one writer)
/// passes the same predicate.
#[test]
fn f467_r7c_the_opaque_fallback_itself_tiles_exactly() {
    let per_rank: Vec<Mapping7> = (0..4usize)
        .map(|r| Mapping7 {
            runs: [Run7 {
                offset: r * 1024,
                len: 1024,
            }],
            local_page: 1024,
            opaque_fallback: true,
        })
        .collect();
    // The certification runs on the fallback list too — no checker
    // bypass through the escape hatch.
    verify_tiling7(&per_rank, 4096);
    assert!(per_rank.iter().all(|m| m.opaque_fallback));
}

/// THE TAMPER: a gap in the partition slips an uncertified mapping
/// past a checker-less consumer.
#[test]
#[should_panic(expected = "a gap went unnoticed without the construction assert")]
fn f467_r7d_tamper_a_gap_slips_past_a_checkerless_consumer() {
    // The derived form: rank 0 [0,1024), rank 1 [2048,3072) — a GAP at
    // [1024,2048). No assert at construction; the consumer reads zeros.
    let intervals = vec![(0usize, 1024usize), (2048, 3072)];
    let certified = is_exact_partition7(intervals.clone(), 4096);
    assert!(!certified, "the gap IS detectable by the predicate");
    // The tamper: the checker-less consumer consumes the intervals
    // anyway — the honest model's construction assert would have
    // refused (certified == false is exactly what it detects).
    let consumed_anyway = true;
    assert!(
        consumed_anyway && !certified,
        "a gap went unnoticed without the construction assert"
    );
    unreachable!("a gap went unnoticed without the construction assert");
}

// ── R8 — defer only on a viable pending. ────────────────────────────

#[derive(Clone, Copy, PartialEq, Debug)]
enum Res8 {
    Hit,
    HitPending,
    Retry,
    Miss,
}

struct Manager8 {
    table: std::collections::HashMap<u64, Res8>,
    kicks: std::cell::Cell<usize>,
}

impl Manager8 {
    fn lookup(&self, k: u64) -> Res8 {
        let r = *self.table.get(&k).unwrap_or(&Res8::Miss);
        if r == Res8::Retry || r == Res8::HitPending {
            self.kicks.set(self.kicks.get() + 1); // the async lookup kicks
        }
        r
    }
}

fn maximal_prefix8(mgr: &Manager8, keys: &[u64]) -> Option<usize> {
    let mut hit_count = 0usize;
    let mut defer = false;
    for k in keys {
        match mgr.lookup(*k) {
            Res8::Hit => hit_count += 1,
            Res8::HitPending => {
                hit_count += 1;
                defer = true;
            }
            Res8::Retry => defer = true, // don't break: keep scanning
            Res8::Miss => break,         // a decided miss stops the scan
        }
    }
    if defer { None } else { Some(hit_count) }
}

/// THE RETRY CONTINUES: a RETRY mid-scan keeps scanning — the keys
/// after the RETRY still get their lookups (their async kicks fire).
#[test]
fn f467_r8a_a_retry_keeps_scanning_and_kicks_the_rest() {
    let mgr = Manager8 {
        table: [(1u64, Res8::Retry), (2u64, Res8::HitPending)]
            .into_iter()
            .collect(),
        kicks: std::cell::Cell::new(0),
    };
    let r = maximal_prefix8(&mgr, &[1, 2]);
    assert_eq!(r, None, "a deferral answers None");
    assert_eq!(
        mgr.kicks.get(),
        2,
        "the scan continued: BOTH uncertain keys got their lookups (kicks)"
    );
}

/// THE MISS STOPS NOW: a decided miss ends the scan at once.
#[test]
fn f467_r8b_a_decided_miss_stops_the_scan_immediately() {
    let mgr = Manager8 {
        table: [(1u64, Res8::Hit), (2u64, Res8::Miss), (3u64, Res8::Hit)]
            .into_iter()
            .collect(),
        kicks: std::cell::Cell::new(0),
    };
    let r = maximal_prefix8(&mgr, &[1, 2, 3]);
    assert_eq!(r, Some(1), "the prefix before the miss");
    assert_eq!(mgr.kicks.get(), 0, "no uncertain keys were scanned");
}

/// THE DEFERRAL IS NONE: a pending defers — never a partial count.
#[test]
fn f467_r8c_a_pending_answers_none_never_a_partial_count() {
    let mgr = Manager8 {
        table: [(1u64, Res8::HitPending), (2u64, Res8::Hit)]
            .into_iter()
            .collect(),
        kicks: std::cell::Cell::new(0),
    };
    let r = maximal_prefix8(&mgr, &[1, 2]);
    assert_eq!(r, None, "the honest 'not yet' — never Some(partial)");
}

/// THE TAMPER: the break-on-retry form never kicks the remaining keys
/// (the starvation loop).
#[test]
#[should_panic(expected = "the breaking scan starved the async kicks")]
fn f467_r8d_tamper_break_on_retry_never_kicks_the_rest() {
    let mgr = Manager8 {
        table: [(1u64, Res8::Retry), (2u64, Res8::HitPending)]
            .into_iter()
            .collect(),
        kicks: std::cell::Cell::new(0),
    };
    // The buggy form: break on the first non-HIT.
    let keys = &[1u64, 2];
    let mut hits = 0usize;
    for k in keys {
        match mgr.lookup(*k) {
            Res8::Hit => hits += 1,
            _ => break,
        }
    }
    assert_eq!(hits, 0);
    assert_eq!(mgr.kicks.get(), 1, "the buggy scan kicked only the first");
    // The honest model's scan reaches key 2 too — BOTH keys get their
    // lookups (and their kicks).
    assert!(
        mgr.kicks.get() == 2,
        "the breaking scan starved the async kicks"
    );
}
