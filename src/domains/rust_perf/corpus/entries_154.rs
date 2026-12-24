//! Batch 499 — the `B497`/`B498` remainder pool slice, `rust_perf` half (Plan 476).
//! ONE rule from the 12-12 delta-sweep staged pool: `ggml-org/llama.cpp`
//! `2ce91a9` (#34398, merged, MIT). T0 clone `.raw/b499-llamacpp` 2026-12-12,
//! every quote byte-verified at the pin. ORIGINAL Rust CPU-twin fixtures
//! only; `NotBenchable-by-domain` (`bench_spec None`), no GOAT cell owed.
//! Fixture: `fixtures/b499_perf_fixtures.rs` (standalone debug AND -O).

#![allow(dead_code)]

use crate::domains::rust_perf::PerfRule;

// ── R1: the scheduler grows in place; policy keys recreation ────────────
//
// Fixture arms: f499_r1a grow-in-place keeps assignments (a tensor
// assigned to backend B before the growth still answers B after — the
// re-insertion law; the naive grow-and-reset twin loses it, shown +
// detected); f499_r2a the policy-vs-size reuse predicate (a grown
// max_nodes reuses; parallel / op_offload flips refuse); f499_r3a
// copies-not-kept (fresh copy slots after a no-reset growth while
// assignments survive; the stale-copy-reuse twin reds); f499_r4a
// half-full + sync (size == 2n keeps load ≤ 0.5 across repeated grows;
// a growth in flight synchronizes backends and leaves cur_copy alone).

/// B499 R1.
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn b499_rules() -> Vec<PerfRule> {
    vec![
        PerfRule {
            rule_id: "scheduler-grows-in-place-policy-keys-recreation".to_string(),
            name: "a graph scheduler whose capacity inputs are graph-size-shaped GROWS IN PLACE when a graph has more nodes than its current size — the tables (hash set, backend-id arrays, context buffer) are re-allocated at twice the graph size (twice keeps the hash table at most half full) and the live entries are re-inserted WITH their backend assignments and copy flags, instead of asserting on capacity or forcing the consumer to replace the scheduler wholesale; the consumer's reuse predicate keys on POLICY (parallel, op_offload) only — the sizing input (max_nodes) never forces recreation, it only sizes a new scheduler".to_string(),
            category: "allocation".to_string(),
            buggy_code: r#"// The scheduler is sized once at creation. When a bigger graph
// arrives the consumer's reuse predicate refuses (the sizing input
// participates in it), so the caller REPLACES the scheduler
// wholesale — the compute buffers and every backend assignment die
// with the old scheduler — and the ggml-side "grow" path either
// asserts on capacity or recreates the hash table EMPTY.
#![allow(dead_code)]

pub type TensorId = u64;
pub type BackendId = i32; // -1 = unassigned

#[derive(Clone)]
pub struct SchedParams {
    pub max_nodes: usize,
    pub parallel: bool,
    pub op_offload: bool,
}

#[derive(Clone)]
pub struct Scheduler {
    pub params: SchedParams,
    pub table: Vec<Option<(TensorId, BackendId, bool)>>,
    pub compute_buffer_bytes: usize,
}

impl Scheduler {
    pub fn new(p: &SchedParams) -> Self {
        let n = p.max_nodes.max(1);
        Self {
            params: p.clone(),
            table: vec![None; n],
            compute_buffer_bytes: n * 64,
        }
    }

    // THE DEFECT: the sizing input takes part in the reuse decision —
    // a graph bigger than the current scheduler's max_nodes refuses
    // reuse, and the caller rebuilds from scratch.
    pub fn can_reuse(&self, new: &SchedParams) -> bool {
        new.parallel == self.params.parallel
            && new.op_offload == self.params.op_offload
            && new.max_nodes <= self.params.max_nodes
    }

    pub fn set_backend(&mut self, t: TensorId, b: BackendId) {
        let slot = (t as usize) % self.table.len();
        self.table[slot] = Some((t, b, false));
    }

    pub fn backend_of(&self, t: TensorId) -> Option<BackendId> {
        let slot = (t as usize) % self.table.len();
        self.table[slot].filter(|e| e.0 == t).map(|e| e.1)
    }

    // THE DEFECT (the naive "grow"): recreate the tables EMPTY —
    // every backend assignment made while the graph was built is
    // wiped, with the copies and the old compute buffer.
    pub fn grow_naive(&mut self, n_nodes: usize) {
        self.table = vec![None; n_nodes];
        self.params.max_nodes = n_nodes;
        self.compute_buffer_bytes = n_nodes * 64;
    }
}

// the consumer: no reuse -> wholesale recreation (old buffers + old
// assignments die together)
pub fn sched_new_or_reuse(cur: Option<&Scheduler>, new: &SchedParams) -> Scheduler {
    match cur {
        Some(s) if s.can_reuse(new) => s.clone(),
        _ => Scheduler::new(new),
    }
}"#.to_string(),
            fixed_code: r#"// The scheduler GROWS IN PLACE: fitting a bigger graph synchronizes
// the backends (the previous graph may still use the context buffer)
// WITHOUT disturbing the copy cursor, then re-allocates the tables at
// TWICE the graph size — twice keeps the hash table at most half
// full — and re-inserts every live entry WITH its backend id and copy
// flag. The split copies are NOT kept: they lived in the context
// buffer, which is freed here. The reuse predicate keys on POLICY
// only — size never forces recreation.
#![allow(dead_code)]

pub type TensorId = u64;
pub type BackendId = i32; // -1 = unassigned

#[derive(Clone, Copy)]
pub struct Entry {
    pub tensor: TensorId,
    pub backend_id: BackendId,
    pub requires_copy: bool,
}

#[derive(Clone)]
pub struct SchedParams {
    pub max_nodes: usize,
    pub parallel: bool,
    pub op_offload: bool,
}

pub struct Scheduler {
    pub params: SchedParams, // max_nodes is the INITIAL sizing only
    pub table: Vec<Option<Entry>>,
    pub live: usize,
    pub copies: Vec<Option<TensorId>>, // split copies — NOT kept across growth
    pub context_buffer_freed: u32,
    pub backend_syncs: u32,
    pub cur_copy: usize, // the copy cursor: a growth never touches it
    pub compute_buffer_bytes: usize,
}

impl Scheduler {
    pub fn new(p: &SchedParams) -> Self {
        let n = p.max_nodes.max(1);
        Self {
            params: p.clone(),
            table: vec![None; n],
            live: 0,
            copies: vec![None; n],
            context_buffer_freed: 0,
            backend_syncs: 0,
            cur_copy: 0,
            compute_buffer_bytes: n * 64,
        }
    }

    // THE FIX: policy keys recreation; the sizing input never does —
    // a scheduler grows to fit larger graphs, max_nodes only sizes a
    // new one.
    pub fn can_reuse(&self, new: &SchedParams) -> bool {
        new.parallel == self.params.parallel && new.op_offload == self.params.op_offload
    }

    // fit_graph: no-op while the graph fits; otherwise synchronize the
    // backends WITHOUT the full synchronize (the copy cursor stays)
    // and grow to twice the size.
    pub fn fit_graph(&mut self, n_nodes: usize) {
        if self.table.len() >= n_nodes {
            return;
        }
        self.backend_syncs += 1; // per-backend synchronize, modeled
        self.set_graph_size(n_nodes * 2);
    }

    // THE FIX: grow the tables and re-insert the live entries WITH
    // their backend ids and copy flags; the copies are fresh — the old
    // ones dangled with the context buffer freed below.
    pub fn set_graph_size(&mut self, n: usize) {
        let mut grown = vec![None; n];
        for e in self.table.iter().flatten() {
            let mut k = (e.tensor as usize) % n;
            while grown[k].is_some() {
                k = (k + 1) % n;
            }
            grown[k] = Some(*e);
        }
        self.live = grown.iter().filter(|s| s.is_some()).count();
        self.table = grown;
        self.copies = vec![None; n]; // fresh: copies are not kept
        self.context_buffer_freed += 1;
        self.compute_buffer_bytes = n * 64;
    }

    fn insert(&mut self, e: Entry) {
        let n = self.table.len();
        let mut k = (e.tensor as usize) % n;
        while self.table[k].is_some() {
            k = (k + 1) % n;
        }
        self.table[k] = Some(e);
        self.live += 1;
    }

    pub fn set_backend(&mut self, t: TensorId, b: BackendId) {
        self.insert(Entry { tensor: t, backend_id: b, requires_copy: false });
    }

    pub fn mark_requires_copy(&mut self, t: TensorId) {
        let n = self.table.len();
        let mut k = (t as usize) % n;
        while let Some(e) = self.table[k] {
            if e.tensor == t {
                self.table[k] = Some(Entry { requires_copy: true, ..e });
                return;
            }
            k = (k + 1) % n;
        }
    }

    pub fn backend_of(&self, t: TensorId) -> Option<BackendId> {
        let n = self.table.len();
        let mut k = (t as usize) % n;
        for _ in 0..n {
            match self.table[k] {
                Some(e) if e.tensor == t => return Some(e.backend_id),
                Some(_) => k = (k + 1) % n,
                None => return None,
            }
        }
        None
    }

    pub fn requires_copy_of(&self, t: TensorId) -> Option<bool> {
        let n = self.table.len();
        let mut k = (t as usize) % n;
        for _ in 0..n {
            match self.table[k] {
                Some(e) if e.tensor == t => return Some(e.requires_copy),
                Some(_) => k = (k + 1) % n,
                None => return None,
            }
        }
        None
    }
}"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (the deciding metrics are upstream scheduler setup/teardown cost + kept-buffer allocation avoidance; no fixture prices ggml wall-clock; all arms CPU-testable as identity/state assertions — the B182/186 corpus-only class, the dial9/Batch-136 annotation class, not a demotion). SOURCE: ggml-org/llama.cpp @ 2ce91a907516f72be176f3bd9eb39a578b033060 #34398 (MIT, merged, ancestor of HEAD, drift +8; T0 clone .raw/b499-llamacpp 2026-12-12, every quote byte-verified at the pin). THE LAW, verbatim at the pin (the commit body): 'ggml_backend_sched_reserve, _reserve_size and _alloc_graph grow the tables of the scheduler (hash set, backend ids, context buffer) when a graph has more nodes than its current size, instead of asserting. The backend ids of the previous graph are kept.' + 'llama_context no longer replaces its scheduler when max_nodes grows, only when parallel or op_offload change, so the compute buffers are kept across a graph size change.' + the assignment half: 'Growing the scheduler recreated its hash table and reset it, which lost the backends assigned while the graph was built (for example the attention on the CPU with -nkvo, or the MoE cache lookups on the device). The tensors already in the table are now inserted into the grown one with their backend, copies and copy flags.' (the in-code comment carries the honest qualification: 'the tensors already in the hash table keep their backend assignment (e.g. ggml_backend_sched_set_tensor_backend) and the backend ids of the previous graph are kept' / 'the tensor copies are not kept, the ones created by the split live in the context buffer freed below'). THE HALF-FULL GROWTH, verbatim (the in-code comment at ggml_backend_sched_fit_graph): '// twice the size keeps the hash table at most half full, as the hash table of a graph' — fit_graph grows to 2n when the graph does not fit. THE REUSE-PREDICATE HALF, verbatim (ggml-backend.h): '// graph_size is the initial number of graph nodes, the scheduler grows to fit larger graphs' + (llama-context.h, the comment swap): 'a scheduler grows to fit larger graphs, max_nodes only sizes a new one' REPLACING 'a scheduler can serve any graph of up to max_nodes nodes' — the dropped clause is `&& max_nodes <= other.max_nodes` from can_reuse (the use site is `params.can_reuse(sched_params_cur)`, the NEW graph's params against the CURRENT scheduler's, so a bigger graph refused reuse and sched_new rebuilt the scheduler wholesale). THE HONEST MECHANISM QUALIFICATION: the scheduler OBJECT survives and its assignments survive, but the tables are re-allocated — the hash set is rebuilt WITH re-insertion of the live entries carrying backend_ids AND requires_copy; the id arrays are realloc'd; hv_tensor_copies is fresh (memset 0 — copies NOT kept); the context buffer is freed + remalloc'd. THE SYNC-HALF, verbatim (the in-code comment): '// the previous graph may still use the split inputs in the context buffer' / '// synchronize without ggml_backend_sched_synchronize to avoid changing cur_copy' — a growth without reset synchronizes each backend directly so cur_copy survives. ALL THREE former `GGML_ASSERT(hash_set.size >= n_nodes + n_leafs)` asserts (sched_reserve_size, sched_reserve, sched_alloc_graph) are replaced by ggml_backend_sched_fit_graph calls; the removed FIXME ('// FIXME: needs to be size*2 to account for leafs (do it in graph_split instead)') is the removed worst-case-sizing note — growth at fit time replaces worst-case sizing. THE UPSTREAM TEST IS IN-SOURCE: test_sched_grow_graph_size (tests/test-alloc.cpp) grows 16 -> big -> huge without reset and asserts the assigned backend survives (ggml_backend_sched_get_tensor_backend(sched, assigned) == backends[0]). KINSHIP (compose-cites, never merge): entries_14 `graph-pool-handle-fresh-per-generation` (TensorFold B200) is the RECREATE-MANDATORY pole of the identity axis — captured-graph worlds where baked addresses make growth a recreation (a dropped generation's pool handle must die with it); THIS is the grow-in-place pole — mutable-table worlds where the object and its assignments survive a capacity change; cite BOTH directions, compose both directions (the discriminator: are live addresses baked into captured state?). entries_130 `generation-token-invalidates-stale-async-results` (vllm B462) is the consumer-side identity-token half — a stale-generation result drops; HERE the same identity principle at the sizing seam: the policy key (parallel, op_offload) is the identity that gates reuse, size is not. entries_109 `epoch-guarded-selection-identity` (resin B400) cites the queue-order snapshot contract — selection identity guarded by an epoch; adjacent axis (act-time identity vs allocation-time identity), cited never merged. entries_06 `bounded-batch-buffer-pool` (agave B147) is pool-level RECYCLE of live buffers — THIS is growth-on-capacity-exceeded of scheduler tables (no pool, no recycle contract), cited. entries_58 `reserve-then-commit-capacity-accounting` (sccache B324) is the admission-side capacity-accounting cousin — reserves priced before commit; HERE the growth is a fit-time decision on a live scheduler, cited. REGIME: multi-table schedulers/planners whose capacity inputs are graph-size-shaped (graph schedulers, batch planners, split allocators) where assignments made during construction must survive a capacity change. ANTI-REGIMES: captured-graph/baked-address worlds where growth MUST recreate (the entries_14 pole — the old generation's handle dies with it); single-table hash maps with no assignment payload (a plain HashMap::reserve already does this — the rule is about the MULTI-table scheduler whose naive grow loses CROSS-table assignments); worlds where the sizing input is genuinely a POLICY (a config change legitimately rebuilds — only size-as-capacity is the anti-pattern). UPSTREAM: present at the pin (their landed decision). Fixture b499_perf_fixtures f499_r1a/r2a/r3a/r4a. Source: ggml-org/llama.cpp @ 2ce91a907516f72be176f3bd9eb39a578b033060 #34398 (MIT — the repo license re-verified at T0), ggml/src/ggml-backend.cpp + ggml/include/ggml-backend.h + src/llama-context.h + tests/test-alloc.cpp. Plan 476 / the 12-12 delta-sweep staged pool (rust_perf row). Batch 499.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
