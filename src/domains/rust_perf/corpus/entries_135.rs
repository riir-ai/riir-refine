//! Batch 467 — the vLLM KV-offload distill pool, Batch 7 (Plan 445;
//! Research 478). EIGHT rules, `entries_135`, all from ONE source:
//!
//! vllm-project/vllm @ `a43016526` (the verdict pin — T0 re-clone
//! 2026-12-07: the live tip has MOVED to `ea1e6f65f` (9 commits since the
//! pin touch the distill surface: NIXL router pairing, the sliding-window
//! reset refresh, ARC shared prefixes, the `mypy`→`ty` migration, the
//! the `canonical_kv` opt-ins, the `ROCm` padded-KV row pick, build-offload-keys-on-demand, the
//! V2 preemption drain) — and NONE of them touch the eight rules' quote
//! sites (verified per-function at the pin: the `scheduler.py`/`state.py`
//! hunks are the `_ChunkKeys` feature + `get_prefix_keys`, disjoint; the
//! `candidates.py` diff is the `offload_keys`-slice refactor whose
//! comments — the null law, the retry cut — are untouched byte-identical
//! at the pin per `git show`; the connector file gained only the
//! `canonical_kv` classmethod; `canonical_mapping.py`, `on_compute.py`,
//! `base.py`, `config.py` are unchanged at every quote site), so the pin
//! stays the quote authority; blobless sparse clone; every quote located
//! AND byte-verified AT THE PIN via `git show a43016526:…`; Apache-2.0.
//!
//! The Lane B B− remainder eight — the commit-refusal fail-fast (lead b,
//! `cc5f57ab4`), the shared-prefix junction pin (lead c, `1b7ddf0ef`),
//! the partial-tail verified load set (lead d, `22573dc98`), the
//! largest-stage shared chunk geometry (lead e, `b6fc21500`), the store
//! cursor's partial-acceptance resume, the null placeholder's preserved
//! offsets, the derived mapping's tiling certification, and the
//! defer-only-on-viable-pending scan semantics. ALL suggestion-only
//! `NotBenchable` — no GOAT cells owed by grade (asserted in the plan
//! box; every axis here is a policy/lifecycle/coordination class the
//! Pareto validator cannot host, the dial9/136 annotation class). One
//! count-neutral FACE carried in-notes: R3's `_chunks_being_loaded` gate
//! = the second engine of `entries_83` `singleflight-identical-work-per-
//! content-key` (the in-flight dedup, recorded on its owner, never a new
//! rule). T0b read the upstream pinning tests for every rule (one+ per
//! rule; the reads are named in each `context_notes`). NOTHING INVENTED
//! — every quote read at the clone at the pin (`.raw/vllm`).

use crate::domains::rust_perf::PerfRule;

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn b467_rules() -> Vec<PerfRule> {
    vec![
        // ── R1 — the commit refusal fails fast to a recompute. ───────────
        PerfRule {
            rule_id: "commit-refusal-fail-fast-recompute".to_string(),
            name: "an optimistic cache hit commits ALL-OR-NOTHING at the manager before any load is prepared — a refusal answers None and the caller RECOMPUTES (prefills) instead of waiting; the commit releases on EVERY exit path, including a core that drops the hit after the commit (an empty commit is the release)".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r#"// THE DEFECT: the lookup result is taken optimistically and the load
// is prepared against it; the manager's per-key commit is best-effort —
// it commits what it can, waits (or polls) for the rest, and never
// releases the reservation when the consumer's plan falls through. One
// missing key stalls the request behind an answer that may never come,
// and a dropped plan leaks the committed reservation.
#![allow(dead_code)]

use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq)]
enum Res { Hit, Pending, Miss }

struct ManagerBuggy {
    resident: HashMap<u64, Res>,
    /// keys this caller has reserved (never released).
    reserved: Vec<u64>,
}

impl ManagerBuggy {
    /// Partial commit: reserves every HIT key, returns the hit count;
    /// the caller then waits for the missing/pending remainder.
    fn commit(&mut self, keys: &[u64]) -> Option<usize> {
        let mut hits = 0;
        for k in keys {
            match self.resident.get(k) {
                Some(Res::Hit) => {
                    hits += 1;
                    self.reserved.push(*k);
                }
                _ => {} // skipped silently — the caller waits on it
            }
        }
        Some(hits)
    }
}

struct CallerBuggy<'a> {
    manager: &'a mut ManagerBuggy,
    prepared_load: Option<Vec<u64>>,
}

impl<'a> CallerBuggy<'a> {
    fn take_hits(&mut self, keys: &[u64]) -> usize {
        // Optimistic: prepare the load for the WHOLE set, then commit.
        let n = self.manager.commit(keys).unwrap_or(0);
        self.prepared_load = Some(keys.to_vec());
        n
    }
    /// The core drops the hit (its blocks went elsewhere) — nothing
    /// releases the reservation.
    fn plan_dropped(&mut self) {
        self.prepared_load = None;
    }
}

fn main() {}
"#
            .to_string(),
            fixed_code: r#"// THE LAW: 'Commit to reading `keys` after a converged `lookup`. … The
// caller commits only keys `lookup` reported HIT. … It records
// provenance and checks presence but reserves nothing, so a key can
// still be evicted before `prepare_load`. An empty `keys` releases the
// plan, so it must be handled as a release, not a no-op.' … 'None means
// the caller prefills; a committed set is never empty, so an empty
// `keys` returns None.' (base.py commit_hits doc). Caller side: 'Commit
// to the keys this load reads; None means they cannot all be served.' —
// 'Offloading manager refused to commit %d keys …; recomputing instead
// of waiting' (scheduler._commit_load). And on EVERY exit path: 'Core
// dropped the external hit after the connector committed it. Release
// whatever the commit took; a no-op if nothing was.' + `commit_hits(())`.
#![allow(dead_code)]

use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq)]
enum Res {
    Hit,
    Pending,
    Miss,
}

struct Manager {
    resident: HashMap<u64, Res>,
}

impl Manager {
    /// ALL-OR-NOTHING: None unless EVERY key is servable now. An empty
    /// set is the RELEASE (returns None — a committed set is never empty).
    fn commit_hits(&mut self, keys: &[u64]) -> Option<Vec<u64>> {
        if keys.is_empty() {
            return None; // the release, not a no-op
        }
        if keys
            .iter()
            .any(|k| self.resident.get(k) != Some(&Res::Hit))
        {
            return None; // the refusal: the caller recomputes
        }
        Some(keys.to_vec())
    }
}

struct Caller<'a> {
    manager: &'a mut Manager,
    committed: Option<Vec<u64>>,
    prepared_load: Option<Vec<u64>>,
    recomputed: bool,
}

impl<'a> Caller<'a> {
    fn take_hits(&mut self, keys: &[u64]) -> usize {
        match self.manager.commit_hits(keys) {
            None => {
                // Fail fast: recompute (prefill) instead of waiting.
                self.committed = None;
                self.prepared_load = None;
                self.recomputed = true;
                0
            }
            Some(sources) => {
                self.committed = Some(sources.clone());
                self.prepared_load = Some(sources);
                keys.len()
            }
        }
    }
    /// EVERY exit path releases the commit first.
    fn plan_dropped(&mut self) {
        if self.committed.take().is_some() {
            let _ = self.manager.commit_hits(&[]); // the release
        }
        self.prepared_load = None;
    }
}

fn main() {}
"#
            .to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (coordination/latency class — the defect is a request stalled behind a set that cannot all be served plus a leaked reservation on a dropped plan; the dial9/Batch-136 annotation class). SOURCE: vllm-project/vllm @ a43016526 (the verdict pin; T0 re-clone 2026-12-07: the live tip has MOVED to ea1e6f65f — 9 commits touching the distill surface (NIXL pairing, SWA reset refresh, ARC shared prefixes, mypy→ty, canonical_kv opt-ins, ROCm padded rows, build-keys-on-demand, V2 preemption drain) — and NONE touch this rule's quote sites (verified per-function at the pin; drift disclosed in the entries header); every quote byte-verified AT THE PIN via git show; Apache-2.0). THE LAW, verbatim at the pin: base.py:413-433 commit_hits doc — 'Commit to reading `keys` after a converged `lookup`. … An empty `keys` releases the plan, so it must be handled as a release, not a no-op. … None means the caller prefills; a committed set is never empty, so an empty `keys` returns None.'; scheduler.py:1125-1133 — '# Commit to the keys this load reads; None means they cannot all be served.' + the literal refusal log 'Offloading manager refused to commit %d keys …; recomputing instead of waiting' + `req_status.load_sources = {}` + return 0; scheduler.py:1310-1313 — '# Core dropped the external hit after the connector committed it. / # Release whatever the commit took; a no-op if nothing was.' + `self.manager.commit_hits((), req_status.req_context)`. THE ATOM: an optimistic HIT is a CLAIM, not a guarantee — the all-or-nothing commit converts 'some keys went missing since the lookup' from a WAIT (unbounded, the remainder may never arrive) into a bounded RECOMPUTE (prefill, the always-available fallback); and because the commit took provenance/presence state, a consumer plan that falls through MUST release it on every exit path — the empty commit is that release's literal form (`commit_hits(())`), which is why the contract makes 'an empty keys' the release rather than a no-op. RUST SHAPE: commit_hits returns Option (None = refuse-or-release); the caller maps None → recompute + clear load state; the drop path releases via the same empty commit before clearing. REGIME: optimistic cache hits committed against a shared tier before load scheduling (KV prefix hits, page-cache reservations, any lookup-then-commit protocol over evictable state). ANTI-REGIMES: commits whose keys are pinned on commit (cannot be evicted — no refusal class); single-key commits (all-or-nothing degenerates to the key's own state). DEDUP (live greps at HEAD 2026-12-07, 3+ vocabularies, rust_perf + kernel_opt + sec): 'commit_hits|converged lookup|recomputing instead' ZERO owners; entries_99 prepare-fallible-metadata-then-commit is the COMPOSE (that owns the plan/commit SPLIT inside one producer call — fallible metadata then a committing step; THIS owns the CALLER-side all-or-nothing refusal contract over an already-converged lookup + the release-on-every-exit incl. the dropped-hit empty commit — different halves of one protocol, compose cite never merge); entries_93 prefix-commit-priced-worthiness is the commit-time WORTHINESS floor (cited — the commit prices whether the content is worth keeping, not whether it can all be served); entries_129 R1 never-release-inflight-write-handle is the WRITE-custody polarity (never release what a transfer may still write — THIS releases what a plan no longer reads; adjacent, cited). T0b PINNING TESTS (read before authoring): tests/v1/kv_offload/cpu/test_manager.py test_commit_hits_refuses_a_missing_key_and_reports_host (:308-320 — 'The CPU manager reserves nothing: it refuses a set with a missing key and reports every committed key as a host hit'; `commit_hits([stored, missing]) is None` + `commit_hits([]) is None`); tests/v1/kv_connector/unit/offloading_connector/test_scheduler.py test_commit_refusal_prefills_without_preparing_a_load (:2165-2174 — refusal → (0, False), `load_sources == {}`), test_zero_external_tokens_releases_plan_without_prepare_load (:2280-2298 — 'No hits means no load: release the commit, never prepare a load'; `commit_hits.assert_called_once_with((), req_status.req_context)` + `prepare_load.assert_not_called()`), test_commit_map_becomes_the_load_sources (:2266-2276 — the returned mapping IS the provenance). UPSTREAM: present at the pin — decision content only, never a PR. Fixture: b467_perf_fixtures.rs f467_r1a-r1d (refusal→recompute-no-load, the dropped-hit release on every exit path, the empty-keys-is-release contract, the tamper's wait-on-missing + leaked reservation). Plan 445 (the vLLM KV-offload distill pool, Batch 7 — the Lane B B− remainder) / Research 478. Batch 467. RIDER (Batch 507 external instance, vllm-project/vllm @ fbf80a62a7 #73351 '[Bugfix][KV Offload] Release prior pending commit when lookup returns zero hits', Apache-2.0, quotes byte-verified at the pin 2026-12-13, face-or-thin DECIDED FACE at authoring — the release contract is this rule's, fbf80a6 is the second exit-path instance + the release-path test matrix): the zero-hit-after-DEFERRED-commit release arm — the lookup's zero-hit fall-through now releases the prior committed plan before returning: `if num_hit_tokens == 0: self._release_plan(req_status)`, with the NEW shared helper `def _release_plan(...) -> None: \"\"\"Release any prior committed load plan for this request.\"\"\" if req_status.load_sources: self.manager.commit_hits((), req_status.make_req_context()); req_status.load_sources = {}; req_status.partial_tail_boundary = None` — and the CORE-DROPPED-HIT release path this rule already owns now SHARES the helper (the inline `commit_hits(()) + load_sources = {}` deduped into it), so the release is ONE mechanism across exit paths. The 159-line test battery is exactly the release-path matrix the landed rule's T0b named as its future gap: `test_zero_hit_after_deferred_commit_releases_pins` (\"A zero-hit lookup after a deferred commit releases committed pins.\" — the deferred commit pins k0/k1/k2 while k2 is pending; failing k0 turns the next lookup zero-hit; the release empties load_sources) + test_skip_reading_after_deferred_commit_releases_commit + test_empty_commit_keys_after_deferred_commit_releases_commit + test_cold_zero_hit_and_deferred_none_preserve_commit_contract. Count-neutral face, Batch 507 / Plan 485 (the 12-13c delta-sweep staged rows).".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R2 — the shared-prefix junction pin. ─────────────────────────
        PerfRule {
            rule_id: "shared-prefix-junction-pin".to_string(),
            name: "a sparse-group cut of an external cache hit PINS the shared-prefix junction — the boundary where a sliding-window/recurrent group's hit ended — so the recompute RETAINS and re-offloads the sparse state at that fork point; the pin is confirmed-only (a pending lookup never pins — zero cannot pin), monotone (never lowered past what the local prefix cache already set), fires even at a ZERO hit, and a refused commit pins the junction the load would have covered".to_string(),
            category: "caching".to_string(),
            buggy_code: r#"// THE DEFECT: when an external cache hit ends because a sparse group
// (sliding window / recurrent state) has no stored state at the cut,
// the junction boundary is NOT recorded on the request. The recompute
// that follows starts from the raw prompt: its sliding-window blocks
// fall out of retention at the fork, and the recurrent state at the
// boundary is never re-offloaded — the next revisit of the same prefix
// misses again, re-prefilling and re-storing from scratch every time.
#![allow(dead_code)]

struct RequestBuggy {
    prompt_tokens: usize,
    /// The shared-prefix junction (never written on an external hit).
    shared_prefix_boundary: usize,
}

struct LookupOutcomeBuggy {
    /// tokens served from the external hit (0 when it missed).
    num_hit_tokens: usize,
    /// where the hit ended because a sparse group cut it.
    junction_boundary: Option<usize>,
}

fn on_lookup_buggy(req: &mut RequestBuggy, out: LookupOutcomeBuggy) {
    // Hits advance the boundary only when there was a hit.
    if out.num_hit_tokens > 0 {
        req.shared_prefix_boundary = req.prompt_tokens;
    }
    // out.junction_boundary is dropped on the floor.
}

fn main() {}
"#
            .to_string(),
            fixed_code: r#"// THE LAW: 'Pin a shared-prefix junction where a sparse group cut the
// hit, as `get_computed_blocks` does for a local hit, so the recompute
// retains the sliding-window/Mamba state at the full-attention hit
// boundary.' + 'Never lower a junction the local prefix cache already
// set.' (scheduler._maybe_register_shared_prefix_junction). Confirmed-
// only: 'Zero cannot pin a junction, so a later confirmed hit may
// replace it.' (_lookup_complete_chunks). Refusal arm: 'A refused
// commit recomputes the hit, so pin the junction the load would have
// covered.' (_pin_junction_for_recompute). Instance twin: 'Pin the
// junction where a sparse group cut the CPU hit, matching local lookup
// so recomputation retains and offloads state at the fork point.'
#![allow(dead_code)]

struct Request {
    prompt_tokens: usize,
    /// Monotone: the highest junction any lookup or the local prefix
    /// cache has justified.
    shared_prefix_boundary: usize,
}

struct LookupOutcome {
    num_hit_tokens: usize,
    /// Some(b) only when a CONFIRMED hit ended at a sparse-group cut b.
    junction_boundary: Option<usize>,
}

fn pin_junction(req: &mut Request, boundary: usize, num_hit_tokens: usize) {
    if boundary <= req.prompt_tokens.saturating_sub(num_hit_tokens) {
        return; // not past the converged hit — nothing to pin
    }
    // Never lower a junction the local prefix cache already set.
    if boundary > req.shared_prefix_boundary {
        req.shared_prefix_boundary = boundary;
    }
}

fn on_lookup(req: &mut Request, out: LookupOutcome) {
    // Confirmed-only: a pending lookup reports None/junction None and
    // never pins — zero cannot pin a junction.
    if let Some(b) = out.junction_boundary {
        // Fires at a zero hit too: the cut still justifies the fork.
        pin_junction(req, b, out.num_hit_tokens);
    }
}

/// A refused commit recomputes the hit — pin what the load would have
/// covered so the recompute retains the state at the fork.
fn on_commit_refused(req: &mut Request, junction_boundary: Option<usize>) {
    if let Some(b) = junction_boundary {
        pin_junction(req, b, 0);
    }
}

fn main() {}
"#
            .to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (retention/lifecycle class — the defect is a recompute losing sparse state at a fork so every revisit re-prefills; the dial9/Batch-136 annotation class). SOURCE: vllm-project/vllm @ a43016526 (the verdict pin; T0 re-clone 2026-12-07 drift to ea1e6f65f disclosed in the entries header — none of the 9 surface commits touch this rule's quote sites, verified per-function at the pin; every quote byte-verified AT THE PIN; Apache-2.0). THE LAW, verbatim at the pin: scheduler.py:989-1002 — 'Pin a shared-prefix junction where a sparse group cut the hit, as `get_computed_blocks` does for a local hit, so the recompute retains the sliding-window/Mamba state at the full-attention hit boundary.' + 'Never lower a junction the local prefix cache already set.' + the monotone literal `if boundary > request.shared_prefix_boundary: request.shared_prefix_boundary = boundary`; scheduler.py:707 — 'Zero cannot pin a junction, so a later confirmed hit may replace it.'; scheduler.py:1004-1010 — 'A refused commit recomputes the hit, so pin the junction the load would have covered.' (`_pin_junction_for_recompute`, wired into the commit-refusal path); scheduler.py:843-847 — the lookup wires `junction_boundary = full_attention_hit_boundary` then registers it; the SimpleCPUOffload instance twin, simple_kv_offload/manager.py:415-423 — 'Pin the junction where a sparse group cut the CPU hit, matching local lookup so recomputation retains and offloads state at the fork point.' + `junction = num_computed_tokens + hit_length + num_uncached`. THE ATOM: a hybrid-prefix cache has TWO kinds of boundary — full-attention hits (hash-addressed, self-healing) and sparse-group state (sliding window / recurrent) that exists only where it was stored; when an external hit ends at a sparse cut, the boundary is the ONLY record of where the fork sits — without the pin the recompute's own retention machinery starts from zero and never re-offloads the state, so the SAME prefix re-prefills forever (a per-revisit tax); confirmed-only + monotone keep the pin honest: a pending lookup must not plant a boundary a later miss would have to retract, and a lower external cut must not erase what the local prefix cache already justified. RUST SHAPE: one register fn (skip at/below the converged hit, max-only advance); the lookup and the commit-refusal path both call it (the refusal passes zero hits — the fire-at-zero-hit arm). REGIME: hybrid caches mixing prefix-hash hits with position-pinned sparse state (sliding-window attention, streaming/recurrent state, paged overlays). ANTI-REGIMES: uniform caches where every chunk is hash-addressed (no sparse cut exists — nothing to pin); consumers that recompute from a checkpoint store (the boundary is already durable). DEDUP (live greps at HEAD 2026-12-07, 3+ vocabularies, rust_perf + kernel_opt + sec): 'junction|shared_prefix_boundary|sparse group cut' ZERO owners (the hits: entries_45's 'junctions and checkpoints stay optional' is a retry-POLICY note on a different axis; entries_87's 'conjunction' is lexical; tests_05's prose mention is the entry_45 quote); entries_89 snapshot-state-kv-prefix-consistency-drop-invalid is the VALIDITY-SET publication twin (a stored snapshot announcing its validity vs THIS pinning where a recompute must retain state — both boundary-honesty laws, compose cite); gpu_65 checkpoint mechanics (device-side, different axis, cited). T0b PINNING TESTS (read before authoring): tests/v1/kv_connector/unit/offloading_connector/test_scheduler.py — test_sparse_group_miss_registers_shared_prefix_junction (:1542-1573, 'The connector must pin a junction at 16 so the recompute retains and offloads the Mamba state there; the next revisit then hits the shared prefix' — the ZERO-hit fire + the re-offload loop), test_shared_prefix_junction_is_not_lowered (:1576-1584, 'e.g. a longer junction from the local prefix cache'), test_pending_attention_outside_hit_keeps_shared_prefix_junction (:1587-1635, 'A pending chunk outside the converged hit must not hide the junction'), test_unconfirmed_attention_does_not_register_junction (:1638-1670, 'Another attention group cannot confirm a pending prefix on its behalf'), test_refused_commit_registers_shared_prefix_junction (:1673-1685, 'A refused commit recomputes the hit, so it pins the junction a load would have made unnecessary'), test_no_shared_prefix_junction_when_sparse_group_hits (:1688-1696 — the contrast: no cut, no pin); tests/v1/simple_kv_offload/test_scheduler.py test_cpu_shared_prefix_hit_pins_junction (:3876, 'A fork sharing a CPU-only prefix past the last Mamba state heals'). UPSTREAM: present at the pin — decision content only, never a PR. Fixture: b467_perf_fixtures.rs f467_r2a-r2d (the zero-hit pin + heal, the monotone never-lower, the confirmed-only contrast, the tamper's dropped junction = permanent re-prefill). Plan 445 (the vLLM KV-offload distill pool, Batch 7 — the Lane B B− remainder) / Research 478. Batch 467.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R3 — the partial-tail hit verifies the whole load set. ──────
        PerfRule {
            rule_id: "partial-tail-hit-verified-load-set".to_string(),
            name: "a fine-grained (sub-chunk) cache hit is reported only when the ENTIRE load key-set it would read is resident — anchored on the resident base, an evicted container answers 0 (never a hit that makes the load request a missing chunk); the bridge coarse-chunk the tail also reads is looked up ONCE, only if needed; a pending lookup defers only while still viable, and the published event covers only the verified prefix".to_string(),
            category: "caching".to_string(),
            buggy_code: r#"// THE DEFECT: the tail key is resident in one tier, so a fine hit is
// reported at the tail boundary — but the COARSE chunk that boundary's
// load also reads (the containing block, evicted earlier) is never
// checked. The load then requests a chunk the manager cannot serve:
// the transfer fails at the backend, the request stalls, and the
// published event has already advertised a prefix that was never fully
// verified.
#![allow(dead_code)]

#[derive(Clone, Copy, PartialEq)]
enum Res { Hit, Pending, Miss }

struct ManagerBuggy {
    resident: std::collections::HashMap<u64, Res>,
}

impl ManagerBuggy {
    fn lookup(&self, k: u64) -> Res {
        *self.resident.get(&k).unwrap_or(&Res::Miss)
    }
}

/// Reports the fine boundary when the TAIL key hits — the container
/// chunk the load also reads is never verified.
fn fine_hit_buggy(mgr: &ManagerBuggy, tail_key: u64, container: u64) -> Option<usize> {
    match mgr.lookup(tail_key) {
        Res::Hit => Some(28), // the tail boundary, unverified set
        Res::Pending => None, // deferred
        Res::Miss => Some(0),
    }
}

fn main() {}
"#
            .to_string(),
            fixed_code: r#"// THE LAW: '`hit` is True only if every key is ready. `pending` is True
// if no required key missed and a required key or bridge chunk is not
// ready yet.' (scheduler._lookup_partial_tail doc). The anchor: 'A
// recurrent group holds state only at a producer's tail, so the
// full-attention prefix, not the complete hit, bounds the search.'
// The bridge: 'A boundary past the block of anchor_boundary also loads
// that block's complete chunk. Look it up once, and only if it is
// needed.' The viability: `if pending and complete_hit == 0: return
// None`. And the failure mode named by the pinning test: 'Tail keys
// resident but the chunk [0,16) was evicted: reporting the tail would
// make the load request a missing chunk.'
#![allow(dead_code)]

use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq)]
enum Res {
    Hit,
    Pending,
    Miss,
}

struct Manager {
    resident: HashMap<u64, Res>,
}

impl Manager {
    fn lookup(&self, k: u64) -> Res {
        *self.resident.get(&k).unwrap_or(&Res::Miss)
    }
}

/// Returns (hit_boundary, pending). hit at `b` only when EVERY key the
/// b-boundary load reads is resident now.
fn fine_hit(
    mgr: &Manager,
    base_key: u64,
    container_key: u64,
    tail_key: u64,
) -> (Option<usize>, bool) {
    // The bridge container is looked up ONCE, only if the candidate
    // boundary would load it.
    let mut pending = false;
    match mgr.lookup(container_key) {
        Res::Miss => return (Some(0), false), // the container is gone: no tail
        Res::Pending => pending = true,
        Res::Hit => {}
    }
    let mut boundary_pending = pending;
    match mgr.lookup(tail_key) {
        Res::Miss => return (Some(0), false), // a decided miss resolves NOW
        Res::Pending => boundary_pending = true,
        Res::Hit => {}
    }
    if boundary_pending {
        // Defer only while viable: pending with no complete hit yet.
        return (None, true);
    }
    (Some(28), false) // every key verified
}

fn main() {}
"#
            .to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (hit-integrity/coordination class — the defect is a hit reported over a load set that cannot be served, stalling the request at the backend after the scheduler already trusted the hit; the dial9/Batch-136 annotation class). SOURCE: vllm-project/vllm @ a43016526 (the verdict pin; T0 re-clone 2026-12-07 drift to ea1e6f65f disclosed in the entries header — none of the 9 surface commits touch this rule's quote sites, verified per-function at the pin; every quote byte-verified AT THE PIN; Apache-2.0). THE LAW, verbatim at the pin: scheduler.py:953-965 _lookup_partial_tail doc — 'Look up every key a partial-tail hit at `boundary` loads. … Returns `(hit, pending)`. `hit` is True only if every key is ready. `pending` is True if no required key missed and a required key or bridge chunk is not ready yet.'; scheduler.py:866-868 — 'A recurrent group holds state only at a producer's tail, so the full-attention prefix, not the complete hit, bounds the search.' (the anchor law) + :868 `anchor_boundary = max(complete_boundary, full_attention_hit_boundary or 0)`; scheduler.py:902-908 — 'A boundary past the block of anchor_boundary also loads that block's complete chunk. Look it up once, and only if it is needed.' + `unconfirmed_bridge_keys`; scheduler.py:949-950 — `if pending and complete_hit == 0: return None` (defer only while viable); the in-flight gate `_chunks_being_loaded` (scheduler.py:413 `self._chunks_being_loaded: set[OffloadKey] | None` + :1439-1440 `if self._chunks_being_loaded is not None and not sync_load: self._chunks_being_loaded.update(keys_to_load)` — synced loads never hold back others, :1463-1464 'Sync-load keys are not held back for other requests'). FACE (count-neutral, recorded on its OWNER): `_chunks_being_loaded` is the SECOND ENGINE of entries_83 singleflight-identical-work-per-content-key — a set-keyed gate so a chunk already in flight is never transferred twice (the delay-duplicate test pins it); compose cite, never a new rule. THE ATOM: a fine hit is a REPORT, and every downstream consumer schedules a load against the reported boundary — if ANY key that boundary's load reads (the tail keys AND the containing coarse chunk AND the recurrent state's anchor base) is not resident, the report converts a cache miss into a MID-FLIGHT transfer failure: the scheduler committed to the hit, the backend cannot serve it, the request stalls; verifying the whole key-set before reporting converts the same event into an honest 0 (recompute) or a deferral (retry when the pending lands). RUST SHAPE: one verify fn over the would-read key list — any MISS → boundary 0 now; any PENDING → defer (None) only when no complete hit backs it; the bridge chunk looked up once, memoized, only when the candidate boundary loads it. REGIME: sub-chunk cache hits over layered stores (fine-tail hits over coarse chunks, partial-block reads over paged tiers, any hit granularity finer than the load granularity). ANTI-REGIMES: hit granularity == load granularity (the complete-chunk lookup already verifies the set); tiers where the fine read is self-contained (no container dependency). DEDUP (live greps at HEAD 2026-12-07, 3+ vocabularies, rust_perf + kernel_opt + sec): 'verified load set|resident base|anchor boundary|every key is ready' ZERO owners; entries_134 partial-batch-keeps-loaded-prefix-reports-succeeded-count is the STORE-side twin (a batched load stopping at the first bad block, keeping the prefix — compose cite: THAT reports what DID load, THIS refuses to report a hit that cannot fully load); entries_83 singleflight (the `_chunks_being_loaded` FACE owner — cited); entries_80 tolerated-tail-taxonomy (the durability tail, different axis, cited); entries_130 R6 lookup-pending-deadline-force-miss (the DEADLINE axis — a pending aggregate bounded by time; THIS the per-boundary VIABILITY semantics — a pending boundary defers only while the complete hit behind it stays viable; compose cite). T0b PINNING TESTS (read before authoring): tests/v1/kv_connector/unit/offloading_connector/test_scheduler.py — test_partial_lookup_requires_resident_full_attention_prefix (:2302-2310, 'Tail keys resident but the chunk [0,16) was evicted: reporting the tail would make the load request a missing chunk'), test_partial_lookup_anchor_loads_only_verified_chunks (:2202-2228 — the load's src keys are exactly the verified set), test_partial_lookup_returns_zero_without_stored_tail (:2232-2238), test_partial_lookup_anchors_on_full_attention_prefix (:2190-2198, 'No recurrent state at the chunk boundary 16, the common case: the search must still find the tail at 28 from the full-attention prefix alone'), test_partial_lookup_defers_only_for_viable_pending_boundary (:2248-2262 — parametrized RETRY/HIT_PENDING × required HIT/MISS: deferral only when the required boundary is viable), test_partial_lookup_delays_duplicate_inflight_load (:1394-1430, the singleflight face), test_sync_partial_tail_load_targets_hashed_blocks (:1433-1464 — 'Sync-load keys are not held back for other requests' + `assert not scheduler._chunks_being_loaded`). UPSTREAM: present at the pin — decision content only, never a PR. Fixture: b467_perf_fixtures.rs f467_r3a-r3d (the verified-set hit, the evicted-container→0, the bridge looked-up-once + deferral viability, the tamper's tail-over-missing-chunk report). Plan 445 (the vLLM KV-offload distill pool, Batch 7 — the Lane B B− remainder) / Research 478. Batch 467.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R4 — the largest-stage shared chunk geometry. ────────────────
        PerfRule {
            rule_id: "largest-stage-shared-chunk-geometry".to_string(),
            name: "a transfer space shared by N pipeline stages is keyed on the LARGEST stage's per-block bytes — one chunk geometry so the scheduler (which holds one stage's config copy) and the workers of EVERY stage derive identical chunk counts and row layouts; sizing per stage desyncs the row grid across consumers of the same region".to_string(),
            category: "layout".to_string(),
            buggy_code: r#"// THE DEFECT: each pipeline stage sizes its host-resident chunks from
// ITS OWN per-block bytes. Stage A (small blocks) packs more rows per
// chunk than stage B (large blocks) into the SAME shared offload
// region. The scheduler, holding stage 0's config, computes chunk
// boundaries and row layouts that disagree with stage B's workers —
// rows straddle chunk edges, transfers read/write the wrong slices,
// and every consumer derives a different chunk count from one region.
#![allow(dead_code)]

struct StageCfg {
    bytes_per_block: usize,
}

/// Per-stage sizing: each stage derives its own chunk geometry.
fn chunks_for_buggy(total_bytes: usize, stage: &StageCfg) -> (usize, usize) {
    let rows_per_chunk = (total_bytes / 8).max(1) / stage.bytes_per_block.max(1);
    let row_stride = stage.bytes_per_block;
    (rows_per_chunk, row_stride)
}

fn main() {}
"#
            .to_string(),
            fixed_code: r#"// THE LAW: 'CPU bytes reserved for each worker per block, the same on
// every pipeline stage: the largest stage's KV bytes per block.'
// (OffloadingConfig.worker_kv_bytes_per_block). 'The scheduler and
// every worker size CPU chunks by the pipeline stage with the largest
// blocks, so their chunk counts and row layouts match.'
// (offloading/config.py build). The canonical side takes the same max:
// _canonical_block_sizes 'Canonical CPU bytes per device block for
// each tensor … `canonical_bytes_per_block[ref.tensor_idx] = max(...)`'
// + `assert all(size > 0 ...)`.
#![allow(dead_code)]

struct StageCfg {
    bytes_per_block: usize,
}

/// ONE geometry for the shared region: keyed on the largest stage's
/// per-block bytes; every consumer derives the same rows.
fn shared_geometry(stages: &[StageCfg]) -> (usize, usize) {
    let bytes_per_block = stages
        .iter()
        .map(|s| s.bytes_per_block)
        .max()
        .expect("at least one stage");
    let row_stride = bytes_per_block;
    let rows_per_chunk = (1usize << 30) / row_stride; // the region's budget
    (rows_per_chunk, row_stride)
}

/// The scheduler and every stage worker call THIS — same inputs, same
/// grid, regardless of which stage's config copy they hold.
fn chunks_for(total_bytes: usize, stages: &[StageCfg]) -> (usize, usize) {
    let (_, row_stride) = shared_geometry(stages);
    let rows_per_chunk = (total_bytes / row_stride).max(1);
    (rows_per_chunk, row_stride)
}

fn main() {}
"#
            .to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (layout-consistency class — the defect is per-stage chunk geometry desyncing the shared region's row grid across consumers; the dial9/Batch-136 annotation class). SOURCE: vllm-project/vllm @ a43016526 (the verdict pin; T0 re-clone 2026-12-07 drift to ea1e6f65f disclosed in the entries header — none of the 9 surface commits touch this rule's quote sites; every quote byte-verified AT THE PIN; Apache-2.0; the rule = lead (e), commit b6fc21500 '[Bugfix][KV Offloading] Size CPU offload chunks by the largest pipeline stage (#69348)'). THE LAW, verbatim at the pin: vllm/v1/kv_offload/config.py:120-122 — '# CPU bytes reserved for each worker per block, the same on every pipeline / # stage: the largest stage's KV bytes per block.' / `worker_kv_bytes_per_block: int`; vllm/distributed/kv_transfer/kv_connector/v1/offloading/config.py:172-177 — '# The scheduler and every worker size CPU chunks by the pipeline stage / # with the largest blocks, so their chunk counts and row layouts match.' + the literal `worker_kv_bytes_per_block = max((stage.bytes_per_block for stage in kv_cache_config.pipeline_stages), default=worker_kv_bytes_per_block)`; vllm/v1/kv_offload/cpu/worker.py:158-172 _canonical_block_sizes — 'Canonical CPU bytes per device block for each tensor, taken from the refs' mappings. Requires every ref to carry a mapping.' + `canonical_bytes_per_block[ref.tensor_idx] = max(...)` + `assert all(size > 0 for size in canonical_bytes_per_block)`. THE ATOM: a region shared by N stages has ONE physical row grid; geometry is a CONSENSUS input, not a per-consumer derivation — when each stage derives chunks from its own bytes, the stage with smaller blocks computes more rows per chunk and the row boundary lands mid-slice for the larger stage's workers (transfers straddle, counts disagree); keying the single geometry on the MAX makes the largest stage's rows the unit everyone shares (smaller stages waste slack within their rows — the priced cost, disclosed upstream by the same fix — in exchange for one consistent grid). RUST SHAPE: one geometry fn taking ALL stages (or a precomputed max), consumers derive counts/rows only from it. REGIME: transfer/register spaces shared across heterogeneous producers (pipeline stages, shard groups, NUMA cells — any region whose consumers hold different per-unit sizes). ANTI-REGIMES: per-stage private regions (no shared grid to desync); homogeneous stages (the max is trivially every stage). DEDUP (live greps at HEAD 2026-12-07, 3+ vocabularies, rust_perf + kernel_opt + sec): 'largest stage|bytes_per_block|shared chunk geometry' ZERO owners (entries_gpu_01's tiling hits are kernel tile-shape choice — a different surface); entries_126 pipeline-order-cache-before-fetch-reorder is the ORDER axis (cited); entries_131 copy-plan-coalesces-contiguous-regions is the same vllm tree's transfer-OP axis (cited). T0b PINNING TESTS (read before authoring): tests/v1/kv_connector/unit/offloading_connector/test_config.py test_pipeline_stages_size_cpu_chunks_alike (:524-543, parametrized (3,5)/(5,3) — 'The scheduler, which holds a copy of stage 0's config, and the workers of every stage reserve CPU space per block for the stage with the largest blocks, so they agree on the number of chunks and the row layout'; asserts every stage's built config carries `worker_kv_bytes_per_block == largest`), :357-358 (the scheduler/worker equality pin), :498 (`worker_kv_bytes_per_block == 16`). UPSTREAM: present at the pin — decision content only, never a PR. Fixture: b467_perf_fixtures.rs f467_r4a-r4d (the max-picks-largest, the consumers-agree-across-stages, the tamper's per-stage desync straddling a row, the equal-stages stable grid). Plan 445 (the vLLM KV-offload distill pool, Batch 7 — the Lane B B− remainder) / Research 478. Batch 467.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R5 — the store cursor's partial-acceptance resume. ──────────
        PerfRule {
            rule_id: "store-cursor-partial-acceptance-resume".to_string(),
            name: "a store pipeline's progress cursor advances only over ACCEPTED chunks — a partial acceptance cuts each group's offered range at its FIRST declined chunk (offered again on the next step, never skipped), the cursor never moves backwards (a max() fold — the finish-time clamp may lower the horizon but the index must not rewind past stored chunks; the only legal dip is the finish-tail's aligned segment re-read through an explicit min() carve-out), and a finished request is never re-offered: its leftover is a counted loss".to_string(),
            category: "io".to_string(),
            buggy_code: r#"// THE DEFECT: the store cursor advances to the END of the offered
// range whenever the manager accepts ANY of it — the declined tail is
// silently skipped, never re-offered. Worse, when a finish-time clamp
// lowers the horizon the cursor REWINDS, re-offering chunks already
// stored (duplicate stores) — and a finished request's cursor keeps
// advancing past chunks the manager declined, so their loss is never
// recorded.
#![allow(dead_code)]

struct ManagerBuggy {
    capacity: usize,
    stored: Vec<u64>,
}

impl ManagerBuggy {
    /// Accepts a leading prefix; reports the declined tail.
    fn prepare_store(&mut self, keys: &[u64]) -> (Vec<u64>, Vec<u64>) {
        let take = self.capacity.min(keys.len());
        let (ok, retry): (Vec<u64>, Vec<u64>) =
            keys.split_at(take).0.to_vec().into_iter().partition(|_| true);
        let _ = retry;
        (keys[..take].to_vec(), keys[take..].to_vec())
    }
    fn complete(&mut self, keys: &[u64]) {
        self.stored.extend_from_slice(keys);
        self.capacity = self.capacity.saturating_sub(keys.len());
    }
}

/// The buggy cursor: jumps to the range end on ANY acceptance; rewinds
/// on a clamped horizon.
fn advance_buggy(cursor: &mut usize, offered: usize, horizon: usize) {
    *cursor = offered; // declines skipped, never re-offered
    if horizon < *cursor {
        *cursor = horizon; // rewind past stored chunks
    }
}

fn main() {}
"#
            .to_string(),
            fixed_code: r#"// THE LAW: 'req_id -> per group, the index of the next chunk to
// offer.' (on_compute._next_stored_chunk_idxs). The cut: 'Each group's
// range ends at its first chunk to retry, which is offered again on
// the next step.' (build_store_jobs). The monotone fold: 'max(): the
// finish-time clamp can lower num_offloadable_tokens, and the index
// must not move back past chunks already stored.' (_advance_stored_idx).
// The carve-out: 'The final SWA tail at finish can start below the
// stored progress.' -> `min(next_idxs[config_group_idx], tail_start)`
// (first_live_chunk_idx). The loss: 'A finished request is not offered
// again, so its leftover is a loss.' (the allocation-failure record).
#![allow(dead_code)]

struct Manager {
    capacity: usize,
    stored: Vec<u64>,
}

/// Accepts a leading prefix; reports the declined tail.
struct StoreOutput {
    stored_keys: Vec<u64>,
    keys_to_retry: Vec<u64>,
}

impl Manager {
    fn prepare_store(&mut self, keys: &[u64]) -> StoreOutput {
        let take = self.capacity.min(keys.len());
        StoreOutput {
            stored_keys: keys[..take].to_vec(),
            keys_to_retry: keys[take..].to_vec(),
        }
    }
    fn complete(&mut self, keys: &[u64]) {
        self.stored.extend_from_slice(keys);
        self.capacity = self.capacity.saturating_sub(keys.len());
    }
}

/// The cursor: max() over accepted progress — never rewinds; the
/// range cuts at the FIRST declined chunk so it re-offers next step.
fn advance(cursor: &mut usize, range_end: usize, finish_clamp_horizon: usize) {
    let storable = range_end.min(finish_clamp_horizon);
    *cursor = (*cursor).max(storable); // monotone over stored progress
}

/// The ONLY legal dip: the finish-tail's aligned segment, taken via an
/// explicit min() against the tail start (never a silent rewind).
fn first_live(cursor: usize, tail_start: Option<usize>) -> usize {
    match tail_start {
        None => cursor,
        Some(t) => cursor.min(t),
    }
}

fn main() {}
"#
            .to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (store-progress/loss-accounting class — the defects are silently-skipped declined chunks, rewinds re-storing stored content, and unrecorded finished-request losses; the dial9/Batch-136 annotation class). SOURCE: vllm-project/vllm @ a43016526 (the verdict pin; T0 re-clone 2026-12-07 drift to ea1e6f65f disclosed in the entries header — none of the 9 surface commits touch this rule's quote sites (on_compute.py is not in the pin..HEAD diff); every quote byte-verified AT THE PIN; Apache-2.0). THE LAW, verbatim at the pin (vllm/distributed/kv_transfer/kv_connector/v1/offloading/store_triggers/on_compute.py): :49-50 — '# req_id -> per group, the index of the next chunk to offer.' / `self._next_stored_chunk_idxs: dict[ReqId, list[int]]`; :115-122 — '# max(): the finish-time clamp can lower num_offloadable_tokens, and / # the index must not move back past chunks already stored.' / `next_idxs[config_group_idx] = max(next_idxs[config_group_idx], req_status.storable_chunks(...))`; :160-162 — '# Each group's range ends at its first chunk to retry, which is / # offered again on the next step.' + the cut literal `group_store_ranges[config_group_idx] = (start_chunk_idx, min(end_chunk_idx, chunk_idx))` + the two asserts ('The keys to retry are not each group's offered keys from its cut', 'A key is both stored and retried'); :91-97 — '# The final SWA tail at finish can start below the stored progress.' / `return min(next_idxs[config_group_idx], tail_start)` (the single legal dip, explicit); :185-187 — 'if req.is_finished(): logger.warning(...); sink.record_allocation_failure()' (the finished loss is a counted metric). THE ATOM: a store cursor is PROGRESS — every advance must be backed by an acceptance, every decline must stay in the offered window (the content is computed and perishable: skipping a declined chunk loses it forever), and a horizon clamp must never rewind stored progress (a re-offer of stored chunks is a duplicate store — wasted transfer + possible stale overwrite); the carve-out is explicit because it is NOT progress — the finish-tail's aligned segment re-reads from below the cursor through its own min(), and a finished request's leftovers convert to a counted allocation-failure (the honest loss) rather than a silent skip. RUST SHAPE: cursor advance = max(cursor, storable_end); range cut = min(end, first_retry_idx); the tail carve-out = min(cursor, tail_start) at the LIVE-CHUNK read, never at the cursor; the finished path records the loss. REGIME: streaming store pipelines with bounded sinks (KV offload stores, log shipping, replication queues — any accept/retry stream with a perishable source). ANTI-REGIMES: idempotent re-storable sinks where duplicates are free (the rewind cost vanishes — but the skip loss remains); sources that regenerate on demand (nothing is perishable; drop the cursor). DEDUP (live greps at HEAD 2026-12-07, 3+ vocabularies, rust_perf + kernel_opt + sec): 'store cursor|partial acceptance|first declined|next_stored_chunk' ZERO owners; entries_134 R7 transient-source-store-single-shot is the POLARITY twin (a CoW hand-off store fires ONCE and is never re-offered — the durable-source cursor re-offer is the contrast arm it names; compose cite); entries_134 R3 partial-batch-keeps-loaded-prefix is the LOAD-side partial-acceptance (keep the loaded prefix, recompute only the failed tail — compose cite: same partial-acceptance shape, load vs store); entries_133 R7 admission-tracker-cap-evicts-unprotected-first-else-skips is the admission-cap axis (cited); entries_117 idempotency-pin (the retry-window axis, cited). T0b PINNING TESTS (read before authoring): tests/v1/kv_connector/unit/offloading_connector/test_scheduler.py — test_store_beyond_manager_capacity_continues_on_later_steps (:2839-2864, 'A request with more unstored chunks than the manager can hold is still offloaded: the manager takes what fits and later steps offer the rest. A step on which nothing fits is not a failure while the request runs.' + `assert not reduced.get(ALLOCATION_FAILURE)`), test_chunks_left_unstored_by_a_finished_request_are_reported (:2868-2884, 'A finished request is not offered again, so its leftover is a loss' + `== 1`), test_partially_stored_handoff_is_reported (:2887+, 'A hand-off is offered once, so keys the manager leaves are a loss'), test_scheduler_reports_allocation_failure (:2808-2822, the Two-attempts counting), test_final_swa_tail_store_skips_reused_blocks (:1067-1091, 'At finish, the final SWA tail of a short segment is stored again from the segment start, below the stored progress … The tail store must not copy that request's KV'), test_single_block_window_retries_last_store (:4294-4315), test_swa_retry_keeps_internal_null_block_in_store_spec (:4318-4360 — the retried store keeps its null placeholder, see R6). UPSTREAM: present at the pin — decision content only, never a PR. Fixture: b467_perf_fixtures.rs f467_r5a-r5d (the cut-at-first-declined resume, the monotone no-rewind, the finished loss counted once, the tamper's skipped-declines losing chunks). Plan 445 (the vLLM KV-offload distill pool, Batch 7 — the Lane B B− remainder) / Research 478. Batch 467.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R6 — the null placeholder's preserved offsets. ───────────────
        PerfRule {
            rule_id: "positional-transfer-null-placeholder-preserves-offsets".to_string(),
            name: "a null slot (a sliding-window/Skip block with no storage) rides a positional transfer as a COPY-SAFE ZEROED PLACEHOLDER — it keeps its logical offset so later blocks' offsets never shift, it is EXCLUDED from the liveness fences (a null slot is not a write candidate), and a reachable null REFUSES the chunk on the store side (a null a load would read leaves part of the chunk unwritten)".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r#"// THE DEFECT: transfer specs are built by COMPACTING the block list —
// null slots are dropped so no wasted copy is issued. But the spec is
// positional: dropping a null shifts every later block's offset one
// slot down, so the consumer writes block N's bytes where block N-1
// belongs. The null also gets added to the fence set (it IS in the
// destination list), so live blocks sharing the chunk stay fenced
// longer than needed.
#![allow(dead_code)]

#[derive(Clone, Copy, PartialEq)]
struct Slot {
    block_id: u64,
}

struct TransferBuggy {
    /// Compacted: nulls removed, offsets shifted.
    block_ids: Vec<u64>,
    fenced: Vec<u64>,
}

fn build_buggy(slots: &[Slot]) -> TransferBuggy {
    let block_ids: Vec<u64> = slots
        .iter()
        .map(|s| s.block_id)
        .filter(|b| *b != 0) // null dropped — offsets shift
        .collect();
    TransferBuggy {
        fenced: block_ids.clone(), // nulls already gone, but if they
        // were kept they'd be fenced — either way the fence set is wrong.
        block_ids,
    }
}

fn main() {}
"#
            .to_string(),
            fixed_code: r#"// THE LAW: 'Null slots preserve transfer offsets and are excluded
// from fences.' + `self._current_batch_write_candidate_block_ids.update(
//     bid for bid in dst_block_ids if bid != 0)` (scheduler). The
// zeroing stream keeps the placeholder copy-safe: `scheduler_output.
// new_block_ids_to_zero`. The store side refuses a reachable null:
// 'A reachable null block would leave part of the chunk unwritten.'
// + the skip literal (candidates.py).
#![allow(dead_code)]

#[derive(Clone, Copy, PartialEq)]
struct Slot {
    block_id: u64,
}

struct Transfer {
    /// Positional: nulls stay as 0 placeholders — offsets preserved.
    block_ids: Vec<u64>,
    /// The write-candidate fence set: nulls EXCLUDED.
    write_candidates: Vec<u64>,
}

fn build(slots: &[Slot]) -> Transfer {
    let block_ids: Vec<u64> = slots.iter().map(|s| s.block_id).collect();
    let write_candidates: Vec<u64> =
        block_ids.iter().copied().filter(|b| *b != 0).collect();
    Transfer {
        block_ids,
        write_candidates,
    }
}

/// The store side: any REACHABLE null inside the chunk refuses it.
fn chunk_store_ok(block_ids: &[u64], reachable: &[bool]) -> bool {
    block_ids
        .iter()
        .zip(reachable.iter())
        .all(|(b, r)| *b != 0 || !*r)
}

fn main() {}
"#
            .to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (transfer-geometry/fence class — the defect is offset-shifted transfers writing block N's bytes into block N-1's slot, plus over-broad fencing; the dial9/Batch-136 annotation class). SOURCE: vllm-project/vllm @ a43016526 (the verdict pin; T0 re-clone 2026-12-07 drift to ea1e6f65f disclosed in the entries header — none of the 9 surface commits touch this rule's quote sites (the scheduler.py pin..HEAD hunks are the _ChunkKeys feature, disjoint; candidates.py's refactor leaves the null law byte-identical at the pin); every quote byte-verified AT THE PIN; Apache-2.0). THE LAW, verbatim at the pin: scheduler.py:1415-1418 — '# Null slots preserve transfer offsets and are excluded from fences.' / `self._current_batch_write_candidate_block_ids.update(bid for bid in dst_block_ids if bid != 0)`; scheduler.py:1305-1309 — the same `if block.block_id != 0` filter on the prefix path; scheduler.py:1483-1484 — `scheduler_output.new_block_ids_to_zero` feeds the zeroing stream (the placeholder's copy-safe precondition); scheduler.py:1493-1501 — '# Zero out stale block_ids in sliding window groups' pending-store / # positions.' (the maintenance half: stale entries are zeroed back to null); store_triggers/candidates.py:189-196 — '# A reachable null block would leave part of the chunk unwritten.' / `if any(group_state.block_ids[chunk_start + b] == 0 and (block_mask is None or block_mask[...]) for b in range(blocks_per_chunk)): continue`; :132-133 — '# A block_id of 0 means either a sliding window / SSM skip / # or a stale entry that was zeroed out — skip it either way.'. THE ATOM: a positional transfer spec's correctness lives in OFFSETS — a null slot is 'no storage', not 'no position': compacting it out renumbers every later block and the consumer writes the shifted bytes into the wrong slots (silent corruption, far from the cause); the placeholder stays (zeroed via the to-zero stream, so a stray copy is copy-safe) while the FENCE set filters it out (a null is not a write candidate — fencing it would over-broaden the exclusion and stall live work); the store side closes the loop — a null a load would READ (reachable under the mask) refuses the chunk, because part of the chunk would be unwritten. RUST SHAPE: keep the full positional vec; filter nulls only into the fence set; the store-side refusal walks (block, reachability) pairs. REGIME: positional transfer specs over slot-indexed storage with skippable slots (paged caches, ring buffers, chunk tables with holes). ANTI-REGIMES: named/addressed transfers (offsets are explicit per block — compaction is safe); slots that cannot be null (no skip class). DEDUP (live greps at HEAD 2026-12-07, 3+ vocabularies, rust_perf + kernel_opt + sec): 'null placeholder|preserves offsets|null slot' — entries_128 store-fence-keys-on-write-candidate-superset is the FENCE-family owner (its own clause 'the null slot is not a block' — THIS owns the OFFSET-preservation + fence-EXCLUSION arm of the same fence family, compose cite never merge); entries_134 R9 store-excludes-undecided-final-sample-block is the store-BOUNDARY axis (cited); entries_126 pipeline-order (unrelated axis). T0b PINNING TESTS (read before authoring): tests/v1/kv_connector/unit/offloading_connector/test_scheduler.py — test_sliding_window_chunk_with_null_block_is_not_stored (:4243-4291, the docstring 'B's GPU hit leaves sliding-window block 0 null, inside chunk 0' — the chunk is refused at store), test_swa_retry_keeps_internal_null_block_in_store_spec (:4318-4360 — 'assert state.block_ids[6] == 0' AND the retried store's src_spec still carries the full positional block list incl. the null: `job.src_spec.block_ids.tolist() == state.block_ids[:9]` — offsets preserved through the retry), test_partial_lookup_anchor_loads_only_verified_chunks (:2202-2228 — the dst block list keeps the null slot's position: dst_spec.block_ids [31, 32, 41] over groups sized 2/1, the is_null block NOT loaded but its offset held). UPSTREAM: present at the pin — decision content only, never a PR. Fixture: b467_perf_fixtures.rs f467_r6a-r6d (the offsets preserved through a null, the fence exclusion, the reachable-null store refusal, the tamper's compaction shifting a later write). Plan 445 (the vLLM KV-offload distill pool, Batch 7 — the Lane B B− remainder) / Research 478. Batch 467.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R7 — the derived mapping certified by a tiling assert. ─────
        PerfRule {
            rule_id: "derived-mapping-certified-by-tiling-assert".to_string(),
            name: "a parallelism-derived byte mapping is CERTIFIED AT CONSTRUCTION by an exact-partition predicate — the elected writers of a canonical page must tile it exactly once, and each rank's runs must cover exactly its local page; a layer the derivation cannot certify takes an OPAQUE FAIL-CLOSED fallback mapping (the page whole at a worker-exclusive offset, one writer, never marked parallelism-agnostic) — and the fallback itself is certified by the same assert".to_string(),
            category: "layout".to_string(),
            buggy_code: r#"// THE DEFECT: the per-rank byte mapping is derived from the
// parallelism config and USED directly — no construction-time proof
// that the writers tile the canonical page exactly once. An interleave
// or stride bug overlaps two writers on one byte range (the store
// races) or leaves a gap (a consumer reads zeros); the failure
// surfaces as corrupted far-away bytes, never at the derivation site.
#![allow(dead_code)]

#[derive(Clone, Copy)]
struct Run {
    offset: usize,
    len: usize,
}

struct MappingBuggy {
    runs: Vec<Run>,
}

/// Derived and consumed directly — nothing proves the runs partition
/// [0, size) exactly once.
fn derive_buggy(size: usize, interleave: usize, ranks: usize) -> Vec<MappingBuggy> {
    (0..ranks)
        .map(|r| MappingBuggy {
            runs: vec![Run {
                offset: r * interleave, // wrong stride: overlaps + gaps
                len: size / 2,
            }],
        })
        .collect()
}

fn main() {}
"#
            .to_string(),
            fixed_code: r#"// THE LAW: 'Whichever ranks a block elects as writers must tile the
// canonical page exactly once, and each rank's runs must cover exactly
// its local page.' (_verify_tiling). '_is_exact_partition: starts at
// 0, ends at size, adjacent runs abut.' The fail-closed arm:
// 'Uncertifiable layers get an opaque fallback mapping (fail closed).'
// — 'Fallback: place the worker's page whole at a worker-exclusive
// offset.' (one writer, never parallelism-agnostic) — and the
// fallback IS certified: `_verify_tiling(layer_name, per_rank)` runs
// on the fallback list too.
#![allow(dead_code)]

#[derive(Clone, Copy)]
struct Run {
    offset: usize,
    len: usize,
}

fn is_exact_partition(mut intervals: Vec<(usize, usize)>, size: usize) -> bool {
    intervals.sort_unstable();
    !intervals.is_empty()
        && intervals[0].0 == 0
        && intervals.last().unwrap().1 == size
        && intervals
            .windows(2)
            .all(|w| w[0].1 == w[1].0)
}

struct Mapping {
    runs: Vec<Run>,
    local_page: usize,
    opaque_fallback: bool,
}

/// Certify at construction: loud assert, never a silent consumer read.
fn verify_tiling(per_rank: &[Mapping], canonical_size: usize) {
    for m in per_rank {
        let local: Vec<(usize, usize)> =
            m.runs.iter().map(|r| (r.offset, r.offset + r.len)).collect();
        assert!(
            is_exact_partition(local, m.local_page),
            "runs do not cover the local page"
        );
    }
    // The single-writer opaque fallback tiles the canonical page too.
    let stored: Vec<(usize, usize)> = per_rank
        .iter()
        .filter(|m| !m.opaque_fallback)
        .flat_map(|m| m.runs.iter().map(|r| (r.offset, r.offset + r.len)))
        .collect();
    assert!(
        is_exact_partition(stored, canonical_size),
        "writers do not tile the canonical page"
    );
}

fn main() {}
"#
            .to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (layout-certification class — the defect is a derived mapping consumed without a construction-time exact-partition proof, surfacing as far-away byte corruption; the dial9/Batch-136 annotation class). SOURCE: vllm-project/vllm @ a43016526 (the verdict pin; T0 re-clone 2026-12-07 drift to ea1e6f65f disclosed in the entries header — canonical_mapping.py is NOT in the pin..HEAD diff at all (zero commits touch it); every quote byte-verified AT THE PIN; Apache-2.0). THE LAW, verbatim at the pin (vllm/distributed/kv_transfer/kv_connector/v1/offloading/canonical_mapping.py): :9 — 'Uncertifiable layers get an opaque fallback mapping (fail closed).'; :361-367 _is_exact_partition — `intervals[0][0] == 0 and intervals[-1][1] == size and all(a[1] == b[0] for a, b in zip(intervals, intervals[1:]))`; :370-391 _verify_tiling — 'Whichever ranks a block elects as writers must tile the canonical page exactly once, and each rank's runs must cover exactly its local page.' + the two assert pairs (`runs do not cover the local page of layer {layer_name}` / `writers of block {block_id} do not tile the canonical page of layer {layer_name}`); :333-347 _opaque_fallback_mapping — 'Fallback: place the worker's page whole at a worker-exclusive offset.' (`num_writers=1`, `parallelism_agnostic=False`); :443-451 — the un-certifiable path builds the fallback list for every rank then calls `_verify_tiling(layer_name, per_rank)` ANYWAY (the fallback is certified by the same predicate, test-pinned). THE ATOM: a mapping derived from parallelism arithmetic (TP×PCP grids, interleaves, strides) is a CLAIM about byte coverage; the claim is cheap to CHECK at construction and expensive to debug at consumption — one exact-partition assert converts an overlap/gap bug from far-away corruption into a named, located refusal; the fail-closed fallback is the honest degenerate (page whole at a worker-exclusive offset, one writer, never claiming portability), and certifying the fallback TOO proves the checker covers every path (the checker is never bypassed by the escape hatch). RUST SHAPE: an is_exact_partition helper (sorted intervals, start 0, end size, adjacent abut) + a construction-time assert fn over per-rank mappings + the fallback constructor + the certify-the-fallback-too wiring. REGIME: derived byte layouts consumed by concurrent writers (sharded caches, interleaved KV pages, rank-split regions, struct-of-planes overlays). ANTI-REGIMES: hand-authored mappings reviewed once (the derivation risk is absent); single-writer layouts (the partition is trivially the page — the assert still costs nothing, keep it). DEDUP (live greps at HEAD 2026-12-07, 3+ vocabularies, rust_perf + kernel_opt + sec): 'exact partition|verify.*tiling|certified by tiling|opaque fallback' ZERO owners (entries_131 copy-plan-coalesces-contiguous-regions is the SAME FILE's transfer-op axis (its _coalesce_runs — cited, different mechanism); gpu_01's tiling hits are kernel tile-shape choice — unrelated); entries_126 R3 simplify-locks-seam-border is the correctness-lattice kin in another domain (cited). T0b PINNING TESTS (read before authoring): tests/v1/kv_connector/unit/offloading_connector/test_canonical_mapping.py — test_all_ranks_tile_canonical_page (:291-296, every rank form through _verify_tiling), test_opaque_fallback_places_page_whole (:546-551, 'assert mapping.canonical_page_size_bytes == 4096; assert not mapping.parallelism_agnostic; _verify_tiling(opaque, [_opaque_fallback_mapping(1024, 4, r) for r in range(4)])' — the fallback itself tiles exactly), test_config.py test_canonical_layout_gate (:1240) + test_uncertifiable_canonical_layout_resets_replication (:1252, the uncertifiable layer resets the replication claim). UPSTREAM: present at the pin — decision content only, never a PR. Fixture: b467_perf_fixtures.rs f467_r7a-r7d (the certified mapping passes, the overlapping-writers loud assert, the fallback tiles exactly too, the tamper's gap slipping an uncertified mapping through). Plan 445 (the vLLM KV-offload distill pool, Batch 7 — the Lane B B− remainder) / Research 478. Batch 467.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R8 — defer only on a viable pending. ────────────────────────
        PerfRule {
            rule_id: "defer-only-on-viable-pending".to_string(),
            name: "a scan over lookup classes has PER-CLASS semantics — HIT advances the hit count, PENDING/RETRY defer-and-CONTINUE (keep scanning so the backend kicks its async lookups, until a decided miss), and a decided MISS stops the scan and resolves immediately; a deferral answers 'not yet' (None), never a partial count, and a pending behind a complete zero-hit is only viable while nothing has decided against it".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r#"// THE DEFECT 1: the scan BREAKS on the first RETRY — the backend
// never gets the chance to kick the async lookups for the remaining
// keys, so the next pass re-scans from the start and the request
// starves behind work that a single continued scan would have started.
// THE DEFECT 2: a HIT_PENDING is treated as a MISS — the partial hit
// already found is thrown away (a partial count returned instead of
// the honest 'not yet').
#![allow(dead_code)]

#[derive(Clone, Copy, PartialEq)]
enum Res { Hit, Pending, Retry, Miss }

struct ManagerBuggy {
    table: std::collections::HashMap<u64, Res>,
    kicked: std::cell::Cell<usize>,
}

impl ManagerBuggy {
    fn lookup(&self, k: u64) -> Res {
        let r = *self.table.get(&k).unwrap_or(&Res::Miss);
        if r == Res::Retry || r == Res::Pending {
            self.kicked.set(self.kicked.get() + 1); // async lookup kicked
        }
        r
    }
}

/// Buggy: break on the first non-HIT; report a partial count.
fn maximal_prefix_buggy(mgr: &ManagerBuggy, keys: &[u64]) -> Option<usize> {
    let mut hits = 0;
    for k in keys {
        match mgr.lookup(*k) {
            Res::Hit => hits += 1,
            _ => break, // pending/retry never scanned past; miss conflated
        }
    }
    Some(hits)
}

fn main() {}
"#
            .to_string(),
            fixed_code: r#"// THE LAW: 'Don't break: keep scanning to let manager kick off
// async lookups (until a miss is detected).' (RETRY arm) —
// `case LookupResult.MISS: break` — 'return hit_count if not
// defer_lookup else None' (scheduler._maximal_prefix_lookup). The
// classes: base.py lookup doc — 'HIT if the block is offloaded and
// ready, MISS if not found, HIT_PENDING if found but not yet
// readable, or RETRY if the lookup should be retried later.' The
// viability arm: `if pending and complete_hit == 0: return None`.
#![allow(dead_code)]

#[derive(Clone, Copy, PartialEq)]
enum Res {
    Hit,
    HitPending,
    Retry,
    Miss,
}

struct Manager {
    table: std::collections::HashMap<u64, Res>,
    kicked: std::cell::Cell<usize>,
}

impl Manager {
    fn lookup(&self, k: u64) -> Res {
        let r = *self.table.get(&k).unwrap_or(&Res::Miss);
        if r == Res::Retry || r == Res::HitPending {
            self.kicked.set(self.kicked.get() + 1);
        }
        r
    }
}

/// The law: HIT advances; PENDING/RETRY defer-and-continue (the async
/// lookups get kicked by the continued scan); MISS stops NOW.
fn maximal_prefix(mgr: &Manager, keys: &[u64]) -> Option<usize> {
    let mut hit_count = 0usize;
    let mut defer = false;
    for k in keys {
        match mgr.lookup(*k) {
            Res::Hit | Res::HitPending => {
                let is_pending = mgr.lookup(*k) == Res::HitPending;
                hit_count += 1;
                defer |= is_pending;
            }
            Res::Retry => defer = true, // don't break: keep scanning
            Res::Miss => break,        // a decided miss stops the scan
        }
    }
    if defer {
        None // the honest 'not yet' — never a partial count
    } else {
        Some(hit_count)
    }
}

fn main() {}
"#
            .to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (scan-semantics/liveness class — the defects are an async-kick starvation behind a breaking scan and a partial count masking a deferral; the dial9/Batch-136 annotation class). SOURCE: vllm-project/vllm @ a43016526 (the verdict pin; T0 re-clone 2026-12-07 drift to ea1e6f65f disclosed in the entries header — none of the 9 surface commits touch this rule's quote sites, verified per-function at the pin; every quote byte-verified AT THE PIN; Apache-2.0). THE LAW, verbatim at the pin: scheduler.py:561-579 _maximal_prefix_lookup — `case LookupResult.HIT | LookupResult.HIT_PENDING:` records + counts (+ `defer_lookup |= result is LookupResult.HIT_PENDING`), `case LookupResult.RETRY: / # Don't break: keep scanning to let manager kick off / # async lookups (until a miss is detected). / defer_lookup = True`, `case LookupResult.MISS: break`, `return hit_count if not defer_lookup else None`; scheduler.py:600-618 _sliding_window_lookup — '# Block is in cache, just not readable yet — counts / # as hit for the consecutive streak. Don't break: / # keep scanning to let manager kick off async lookups.' + the RETRY arm resets the streak AND keeps scanning ('Block location uncertain — does not count as hit') + the MISS arm resets; base.py:394-406 — 'HIT if the block is offloaded and ready, MISS if not found, HIT_PENDING if found but not yet readable, or RETRY if the lookup should be retried later.'; scheduler.py:949-950 — `if pending and complete_hit == 0: return None` (the viability arm: a pending defers only while a complete hit might still back it). THE ATOM: an async lookup manager KICKS work as a side effect of being asked — a scan that breaks on the first uncertain class never asks the remaining keys, so their kicks never fire and the next pass re-scans from the start (a starvation loop); the four classes are not two (hit/miss): PENDING is 'yes, but later' and RETRY is 'ask again' — both must CONTINUE the scan while only a decided MISS stops it; and the deferral's answer is the honest None (the caller retries), never a partial count (which the scheduler would act on as a real hit — a smaller-but-wrong prefix). RUST SHAPE: match with per-class arms; the defer flag ORs across PENDING/RETRY; None over partial counts; the viability arm folds pending with a zero complete-hit into None. REGIME: scans over async-resolving keys (prefix-cache lookups, lazy-load tables, any kicked-backend probe stream). ANTI-REGIMES: fully synchronous managers (PENDING/RETRY never occur — the classes collapse); scans where asking has no side effect (the kick half vanishes; the miss-stops half still holds). DEDUP (live greps at HEAD 2026-12-07, 3+ vocabularies, rust_perf + kernel_opt + sec): 'viable pending|defer-only|defer-and-continue|lookup class scan' ZERO owners; entries_130 R6 lookup-pending-deadline-force-miss-fall-forward is the DEADLINE axis (a pending AGGREGATE bounded by time — force-miss the stragglers; THIS the per-key SCAN semantics — compose cite); entries_132 R4 tier-poll-thread-bounded-lock-yield-never-exit is the never-exit poll twin (cited); entries_109 epoch-guarded-selection (unrelated axis). T0b PINNING TESTS (read before authoring): tests/v1/kv_connector/unit/offloading_connector/test_scheduler.py — TestMaximalPrefixLookup: test_retry_defers (:4640-4659, `call_count == 2` — the scan continued past the RETRY and KICKED the second key), test_retry_after_hit_defers (:4654), test_hit_pending_does_not_stop_scan (:4699-4708, 'HIT_PENDING defers but does not break — scan continues until miss' + `call_count == 2`), test_retry_stops_at_miss (:4690-4698, 'RETRY is treated as hit for iteration, but miss stops the scan' + `call_count == 2`); TestSlidingWindowLookup: test_pending_chunk_behind_gap_does_not_defer (:4729+, 'A pending suffix too short for the window cannot improve the hit'), test_retry_defers (:4782), test_retry_with_full_window_still_defers (:4788, 'Even if a real window is found after a RETRY, result is deferred.'); the tail-level viability: test_partial_lookup_defers_only_for_viable_pending_boundary (:2248-2262). UPSTREAM: present at the pin — decision content only, never a PR. Fixture: b467_perf_fixtures.rs f467_r8a-r8d (retry-continue kicks the rest, the miss stops now, the deferral answers None not a partial count, the tamper's break-on-retry starving the kicks). Plan 445 (the vLLM KV-offload distill pool, Batch 7 — the Lane B B− remainder) / Research 478. Batch 467.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
