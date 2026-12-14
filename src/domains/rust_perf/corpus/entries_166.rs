//! Batch 518 — the 12-13d delta-sweep staged pool `rust_perf` half
//! (`entries_166`; Plan 494; the snapshot §"STAGED LEADS ADDENDUM —
//! 12-13d" consumed: the `rust_perf` pool R4–R7 PLUS the sec pool's two
//! measurement rows R10/R11 RE-ROUTED here at authoring, disclosed).
//!
//! THE RE-ROUTE (the one deviation from the staged routing, disclosed
//! in-rule + plan + snapshot): R10 `instrument-disarm-under-platform-
//! failure-mode` and R11 `cheap-metric-ungated-from-profile-flag` were
//! staged under "sec pool (1 B+ + measurement rows)" but carry NO trust
//! boundary — R10 DISARMS an instrument (it reduces information; there
//! is no oracle leak, no fail-open), R11 is pure observability truth.
//! The corpus's measurement-honesty lane lives in `rust_perf` (the B515
//! `split-resume-compared-to-cold-cut-at-row` / B510
//! `verify-reuse-flaky-vs-unobserved-typing` precedents); sec's
//! measurement-adjacent borrowings (timing-oracle-record-loopback,
//! probe-unknown-tri-state) were rules where the measurement IS a trust
//! surface (a hit/miss latency oracle; a security verdict's tri-state).
//! These two are not. Category `measurement-honesty`, suggestion-only,
//! `NotBenchable` — the routing lands honestly, never by staging inertia.
//!
//! Sources: ashhart/tensorfold @ `2fde1b95…` + `dacd4762…` + `dc660152…`
//! (#7135 — THE STAGING DRIFT CORRECTED: the staged text typed #7911;
//! the commit body says #7135 — Apache-2.0, R4) + @ `41291591…` (#2089, Apache-2.0,
//! R11) + vllm-project/vllm @ `ebf0f0c…` (#73765, Apache-2.0, R6) +
//! @ `807e9d0…` (#73862, Apache-2.0, R7) + @ `bb17cb2…` (#71308,
//! Apache-2.0, R10) + bevyengine/bevy @ `930a9b3…` (#26890, MIT OR
//! Apache-2.0, R5). T0 re-clone `.raw/leads1213e` 2026-12-13 — all five
//! pins checked out EXACT; every quote below byte-verified at its pin
//! via `git show`/grep in the clone (9/9 rules VERIFIED / 0 DRIFTED /
//! 0 GONE). NOTHING INVENTED: ORIGINAL Rust fixtures only (the
//! transcription law). Fixture: `fixtures/b518_perf_fixtures.rs`
//! (standalone debug AND -O).

#![allow(dead_code)]

use crate::domains::rust_perf::PerfRule;

/// B518 (`entries_166`).
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn b518_rules() -> Vec<PerfRule> {
    vec![
        // ── R4 — the startup cost-table completeness law (zero corpus
        // owner at dedup: greps cost.table / unpriced / priced.*startup /
        // refuse.*cost hit NOTHING in rust_perf; B274 admission-before-
        // work owns the per-REQUEST guard, B444 R1 the KERNEL enumeration
        // — THIS is PRICING coverage). ──
        PerfRule {
            rule_id: "unpriced-cost-bearing-feature-refuses-serve".to_string(),
            name: "a served engine refuses at STARTUP when a cost-bearing feature has no cost table — the check runs once before the lane thread spawns, the refusal is RECORDED before cache/trace/worker side effects, and the fallback posture is refused because it is the WORST one (a feature that prices untimed keeps every node it is offered — the widest grant, served slower than no drafts at all)".to_string(),
            category: "measurement-honesty".to_string(),
            buggy_code: r#"// THE WORST-POSTURE FALLBACK: a head drafts shared rounds with no
// shared-round cost table. Nothing refuses — the head prices its
// drafts UNTIMED and the scheduler, seeing no cost, keeps every node
// it is offered. The grant is the widest possible, the service is
// slower than if the drafts did not exist, and nothing records why.
fn start_engine(cfg: &Config) -> Engine {
    let mut engine = init_engine(cfg);
    // side effects first, check never: cache warmed, trace opened,
    // workers spawned — all BEFORE anyone notices the table is missing.
    engine.warm_cache();
    engine.open_trace();
    engine.spawn_workers();
    if cfg.feature("shared_drafts").is_some() {
        // a missing table just... proceeds. Untimed. Every node kept.
        engine.shared_rounds = SharedRounds::untimed();
    }
    engine
}
"#
            .to_string(),
            fixed_code: r#"// FIXED: the check runs ONCE in start(), BEFORE the lane thread
// spawns and BEFORE the side effects; the refusal is RECORDED (a
// caller inspecting the engine sees the typed refusal, not silence);
// the feature without its cost table refuses to serve — fail-closed,
// never the unpriced fallback.
fn start_engine(cfg: &Config) -> Result<Engine, StartRefusal> {
    // (a) once, at startup, before the thread and the side effects.
    if cfg.feature("shared_drafts").is_some() && cfg.cost_table("shared_rounds").is_none() {
        // (b) record BEFORE cache/trace/worker side effects exist.
        return Err(StartRefusal::UnpricedFeature {
            feature: "shared_drafts",
            table: "shared_rounds",
        });
    }
    let mut engine = init_engine(cfg);
    engine.warm_cache();
    engine.open_trace();
    engine.spawn_workers();
    Ok(engine)
}

#[derive(Debug)]
enum StartRefusal {
    UnpricedFeature { feature: &'static str, table: &'static str },
}
"#
            .to_string(),
            context_notes: Some("GRADE: B− decision content, suggestion-only NotBenchable-by-domain — the win metric is a startup REFUSAL replacing a permanently-worse serving posture (untimed + widest grant), no latency axis the validator hosts; the dial9/Batch-136 annotation class. SOURCE: ashhart/tensorfold @ 2fde1b95 (the refusal) + dacd4762 (the ordering) + dc660152 (the pricing/assert arms), PR #7135 — THE STAGING DRIFT CORRECTED IN-RULE: the staged text typed #7911, the commit bodies say #7135 (verified at THIS batch's T0, .raw/leads1213e/tensorfold @ a9e419cc, Apache-2.0). 2fde1b95 body attributed verbatim: \"LaneHost.start checks the served config once before the lane thread spawns: a head drafting shared rounds with no shared-round cost table prices untimed and keeps every node it is offered — the widest grant, served slower than no drafts at all (#7135). Every family row in the audit now passes the check; Parse and Flash Next HIP facts assert it.\" dacd4762 title: \"lanes: record startup refusal before cache, trace and worker side effects\" (the ordering law — the +98-line lane_start_host.zig diff at the pin). dc660152 title: \"lanes: price recording targets and assert unpriced shared startup refusal\" (the assert arms). THE LAW: (a) COST-BEARING ⇒ PRICED — a feature whose enablement changes how work is priced/distributed must carry its cost table at serve time; (b) THE CHECK IS STARTUP-ONCE, PRE-THREAD, PRE-SIDE-EFFECT — before the lane thread spawns and before cache/trace/worker state exists, so the refusal never leaves partial state behind; (c) THE REFUSAL IS RECORDED — a typed, inspectable refusal, never a silent proceed; (d) THE FALLBACK IS THE WORST POSTURE, SO IT REFUSES — untimed pricing keeps every node (the widest grant, slower than the feature off): there is no graceful degradation to fall back TO, so missing coverage is fail-closed. REGIME: serving engines with cost-based scheduling (draft/speculation budgets, expert routing prices, admission weights), any feature whose scheduler behavior keys on a cost table. ANTI-REGIMES: features with a genuinely safe fallback (cost tables advisory — degrade to default pricing loudly and say so; that is the lossy-degrade-not-guess shape, a different law); per-request pricing checks (the request-time guard is B274's admission-before-work — THIS is the startup CONFIG-completeness keyed on table presence); kernel enumeration completeness (B444 R1's triad — which kernels exist; THIS which prices exist). ADJUDICATIONS both directions (dedup verified at THIS batch's HEAD, 3+ vocabularies: cost.table / unpriced / priced.*startup / refuse.*serve — zero owners in rust_perf): `kernel_opt::admission-before-work` (B274) owns per-REQUEST expensive-path guards — THIS the startup config-completeness; compose (the startup check admits the config, the per-request guard admits the work); `kernel_opt::new-quant-mode-refused-where-kernels-absent` (B444 R1) owns dispatch completeness keyed on KERNEL enumeration — THIS keyed on PRICING coverage — the same completeness family, different key; `entries_58` reserve-then-commit-capacity-accounting owns ALLOCATION capacity accounting — THIS cost accounting (the reserve is bytes, the cost table is scheduler prices — different ledgers, compose); `entries_136` refusal-before-side-effects family owns the ORDERING axis — dacd4762 IS that family's startup-refusal instance and carries as R4's own ordering clause (the face rides in-rule, no separate edit — tensorfold @ 3fd2dd5c \"refuse optional Metal readout capture before owner mutation\" is the same ordering's optional-capture instance, cited). UPSTREAM: the source's own landed fix at the pin — decision content, PR-eligible upstream in principle, not filed here. Fixture: fixtures/b518_perf_fixtures.rs f518_r4a (the trap: an unpriced feature proceeding untimed with side effects already spawned; the fixed start refuses BEFORE cache/trace/workers and records the typed refusal; the pricing-complete config passes; the ordering arm asserts a refusal never leaves a warmed cache). Plan 494 (the 12-13d delta-sweep staged pool) / Batch 518.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R5 — the diagnostic-reads-counters law (zero corpus owner at
        // dedup: greps count_spawned / diagnostic.*walk / entity_count hit
        // NOTHING in rust_perf; entries_01/144 own bucket LOOKUPS at
        // observe time — THIS the SAMPLE-time read cost). ──
        PerfRule {
            rule_id: "diagnostic-reads-o1-counters-not-walks".to_string(),
            name: "a per-sample diagnostic must not WALK the population it measures — entities().count_spawned() (an O(n) walk over every entity index ever used) becomes an O(archetypes) sum of per-archetype lengths, iter().count() over an asset map becomes the map's len(), a key-filter-count becomes the owning slab's direct counter — the metrics path is hot-path cost on every sample, and the walk is the sample".to_string(),
            category: "measurement-honesty".to_string(),
            buggy_code: r#"// THE WALKING DIAGNOSTIC: every diagnostics tick, the system counts
// its populations by WALKING them. The EntityCount plugin visits
// every entity index ever used (freed ids included); the Mesh
// Allocator plugin filters-counts its slab key map; the RenderAsset
// plugins iterate the whole asset map. The instrument costs O(n) per
// sample — on a hot frame, the measurement is part of the load.
fn diagnostics_tick(world: &World, assets: &AssetMap, slabs: &SlabMap) -> Metrics {
    Metrics {
        // O(entities-ever-spawned): walks every index ever handed out.
        entities: world.entities().count_spawned(),
        // O(allocation-keys): filters and counts the key map.
        mesh_allocations: slabs.keys().filter(|k| k.is_live()).count(),
        // O(assets): full iteration to reach len().
        render_assets: assets.iter().count(),
    }
}
"#
            .to_string(),
            fixed_code: r#"// FIXED: each population carries its own O(1)-class counter and the
// diagnostic READS it — archetypes sum their own lengths (one pass
// over archetypes, not entities), the slab map exposes a counter, the
// asset map exposes len(). An existing test pins the archetype sum
// against the walk so the counters cannot drift.
fn diagnostics_tick(world: &World, assets: &AssetMap, slabs: &SlabMap) -> Metrics {
    Metrics {
        // O(archetypes): each archetype knows its own length.
        entities: world.archetypes().entity_count(),
        // O(1)-class: the slab map's own counter.
        mesh_allocations: slabs.index_allocation_count(),
        // O(1): the map's length.
        render_assets: assets.len(),
    }
}

// Drift guard: an existing test asserts the archetype sum matches
// the walk (count_spawned) — the counter is pinned, not assumed.
"#
            .to_string(),
            context_notes: Some("GRADE: B− face-or-rule DECIDED RULE at authoring, suggestion-only NotBenchable-by-domain (the win metric is DIAGNOSTIC OVERHEAD — the gauge's own sample cost, no validator axis; the dial9/Batch-136 annotation class; the counter-vs-walk law is a named, repeatable sampling contract with three distinct derived forms — archetype-length sums, exposed len(), slab counters — and the drift-guard clause; a face on the histogram families would lose the derived-forms analysis). SOURCE: bevyengine/bevy @ 930a9b3 \"Quick (micro) perf wins on some diagnostic plugins. (#26890)\", MIT OR Apache-2.0 — body attributed verbatim: \"Several diagnostics recount a whole collection every frame: EntityCountDiagnosticsPlugin visits every entity index ever used; MeshAllocatorDiagnosticPlugin visits every mesh allocation key; RenderAssetDiagnosticPlugin and ErasedRenderAssetDiagnosticPlugin visit every asset. The render ones run during extraction.\" The fix arms, verbatim: \"entities: new `Archetypes::entity_count` sums the archetype lengths.\" + \"`World::entity_count` uses it too (and so does `World::summarize`), and `diagnostic_system` now takes `&Archetypes` instead of `&Entities`\" + \"meshes: `MeshAllocator::index_allocation_count` sums over the index slabs\" + \"render assets: use the map's length, through new `len` and `is_empty` on `RenderAssets` and `ErasedRenderAssets`\" — and the drift guard: \"the benchmark asserted that the archetype sum matches `count_spawned`\". THE LAW: (a) THE SAMPLE IS THE COST SITE — a diagnostic sampled per frame pays its read cost per frame; the read must be O(counter), never O(population); (b) DERIVE THE COUNTER, DON'T CACHE THE WALK — the fix sums per-archetype lengths (the archetype IS the count structure) and exposes len()/slab counters, not a periodically-refreshed snapshot (a snapshot is a different staleness bug); (c) THE SIGNATURE FOLLOWS THE DATA — diagnostic_system takes &Archetypes not &Entities: the type system carries what the counter reads; (d) DRIFT GUARD — an existing test/bench asserts the derived counter equals the walk, so the O(1) form cannot silently diverge from the truth it replaced. REGIME: per-frame/per-tick diagnostics and metrics over ECS worlds, asset maps, slab allocators, cache tables; any gauge sampled at hot-path cadence. ANTI-REGIMES: cold-path diagnostics (a debug dump sampled once has no hot cost — still fine to derive, never load-bearing); populations with no maintained counter (building one just for the gauge is the fix-space, but the rule binds the READ spelling at the sample site); the histogram families' bucket LOOKUPS at observe time (entries_01/144 — a different axis: WHERE the observation lands, not what the sample reads). ADJUDICATIONS both directions (dedup verified at THIS batch's HEAD, 3+ vocabularies: count_spawned / diagnostic.*walk / entity_count / iter().count — zero owners in rust_perf): the histogram families (entries_01 bounds-pinned thresholds + entries_144) own bucket lookups at OBSERVE time — THIS the SAMPLE-time read cost of the gauge itself — compose (a histogram whose observe is O(1) can still be sampled by a gauge that walks); `entries_144` counter-authority owns UNIT/noise authority of counters — the authority axis, distinct from the read-cost axis; the kernel census-feed faces (gpu_141's census notes) own DEVICE-side census feeds — THIS the host-side counter-vs-walk law; `entries_165` (B517) load-waits/unload arms own admission reads — different surface. UPSTREAM: merged in bevy master at the pin (PR #26890) — decision content, never a PR. Fixture: fixtures/b518_perf_fixtures.rs f518_r5a (the trap: a gauge whose tick walks n indices — the per-tick cost grows with population; the fixed gauge reads archetype-length sums + exposed len() + slab counters; the drift-guard arm asserts the derived counter equals the walk on a planted population). Plan 494 / Batch 518.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R6 — the state-lifetime pool partition law (zero corpus owner
        // at dedup: greps weights_ctx / runtime_ctx / lifetime.*pool hit
        // NOTHING in rust_perf; B355 fixed-ratio owns boot-RATIO
        // partitioning, B439 the WHEN-TO-LEAK pole). ──
        PerfRule {
            rule_id: "state-lifetime-pool-partition".to_string(),
            name: "state with a different free-lifetime than a pool must be allocated under its OWN allocation context, never the pool whose teardown a mode triggers — weights load under the weights context, post-load runtime state under the runtime context, so a mode that frees the weights pool (sleep/discard) frees only what the weights lifetime owns and the runtime state survives with its accounting intact".to_string(),
            category: "allocation".to_string(),
            buggy_code: r#"// THE LEAKED LIFETIME: weights and post-load runtime state allocate
// inside ONE memory-profiler context tagged 'weights'. Sleep level-2
// frees the weights pool — and the runtime state (KV meta, sampler
// scratch, batch buffers) allocated inside that context is freed or
// miscounted WITH it: wake_up restores weights, the runtime state is
// gone or its accounting double-frees.
fn load_model(m: &Model) -> Runtime {
    profiler.tag("weights", |p| {
        let weights = p.alloc(weights_bytes(m));
        // WRONG: runtime state allocated in the SAME context — it
        // inherits the weights pool's teardown semantics.
        let kv_meta = p.alloc(kv_meta_bytes(m));
        let sampler = p.alloc(sampler_bytes());
        Runtime { weights, kv_meta, sampler }
    })
}

fn sleep_level2(rt: &mut Runtime) {
    free_pool("weights"); // takes kv_meta + sampler with it
}
"#
            .to_string(),
            fixed_code: r#"// FIXED: two contexts, two lifetimes — load_weights runs under the
// weights context, _init_runtime_state under the runtime context;
// each allocation is tagged by the lifetime that owns its free.
// Sleep frees the weights pool; the runtime pool survives (and the
// test asserts the runtime snapshot is unchanged across a sleep
// cycle). Absent contexts fall back to a no-op context so callers
// that do not partition keep today's behavior.
fn load_model(m: &Model, weights_ctx: &mut Ctx, runtime_ctx: &mut Ctx) -> Runtime {
    let weights = weights_ctx.tagged("weights", |p| p.alloc(weights_bytes(m)));
    let (kv_meta, sampler) = runtime_ctx.tagged("runtime", |p| {
        (p.alloc(kv_meta_bytes(m)), p.alloc(sampler_bytes()))
    });
    Runtime { weights, kv_meta, sampler }
}

fn sleep_level2(rt: &mut Runtime) {
    free_pool("weights"); // only the weights lifetime
    // rt.kv_meta + rt.sampler untouched — assertable.
}
"#
            .to_string(),
            context_notes: Some("GRADE: B− decision content, suggestion-only NotBenchable-by-domain — the win metric is CORRECTNESS of a power-management lifecycle (runtime state survives a weights-discard sleep; the memory accounting matches the lifetimes), no latency axis the validator hosts; the dial9/Batch-136 annotation class. SOURCE: vllm-project/vllm @ ebf0f0c \"[Bugfix][SleepMode] Isolate post-load runtime state from 'weights' memory pool (#73765)\", Apache-2.0 — the diff at the pin (vllm/v1/worker/gpu/model_runner.py): `weights_allocation_context: AbstractContextManager | None = None` + `runtime_allocation_context: AbstractContextManager | None = None` parameters; `weights_ctx = weights_allocation_context or nullcontext()` wrapping the weights load with DeviceMemoryProfiler; `runtime_ctx = runtime_allocation_context or nullcontext()` wrapping the split-out `self._init_runtime_state(...)`; and the test docstring, verbatim: \"Post-load runtime tensors live in the 'runtime' pool, not 'weights', so level-2 sleep and weight discard never clear them.\" plus `test_load_model_isolates_weights_and_runtime_contexts` + `test_deep_sleep_isolates_runtime_state` (wake_up(tags=[\"weights\"]) + reload_weights, then `assert after_sleep_snapshot == before_snapshot`). THE LAW: (a) THE CONTEXT IS THE LIFETIME — allocation contexts that tag/free as a pool define what a teardown takes; state with a different free point allocates under its own context; (b) THE SPLIT IS THE FIX SHAPE — split the monolithic loader (weights vs _init_runtime_state) and thread two context parameters; (c) THE NO-OP FALLBACK PRESERVES CALLERS — `or nullcontext()` keeps unpartitioned callers byte-identical (the context is an opt-in refinement, never a behavior change for callers that don't partition); (d) THE TEST IS THE SLEEP CYCLE — assert the runtime snapshot is unchanged across sleep(free weights pool) → wake → reload. REGIME: memory pools with mode-triggered teardowns (sleep/discard/evict modes), allocator-context tagging (DeviceMemoryProfiler-class), KV-meta/sampler/batch runtime state beside model weights, cache pools with per-class eviction. ANTI-REGIMES: single-lifetime pools (everything freed together — one context is correct); boot-RATIO partitioning of ONE budget (B355 fixed-ratio-pool-partition-strands-demand — how much of the budget each class gets; THIS what gets freed together); pool-return TIMING under I/O quiescence (entries_129 deferred-release — when to give memory back; THIS which context owns the free); the WHEN-TO-LEAK pole (B439 device-live-resource-no-freeing-drop — deliberate retention to quiescence; compose: the runtime context's state is exactly the deliberate-retention class whose free point is mode-driven). ADJUDICATIONS both directions (dedup verified at THIS batch's HEAD, 3+ vocabularies: weights_ctx / runtime_ctx / lifetime.*pool / sleep.*free — zero owners in rust_perf): `entries_73/75` fixed-ratio-pool-partition-strands-demand owns boot-RATIO partitioning — compose (the ratio sizes the classes; the context decides the lifetimes); `entries_129` evict-running-request-tail-first + deferred-release owns eviction TIMING — distinct axis; `sec::device-live-resource-no-freeing-drop-quiescence-close` (B439) owns the deliberate-retention lifecycle — compose. UPSTREAM: merged vllm master at the pin — decision content, never a PR. Fixture: fixtures/b518_perf_fixtures.rs f518_r6a (the trap: runtime state allocated in the weights context is freed/miscounted by sleep; the fixed two-context loader keeps the runtime snapshot stable across the sleep cycle; the nullcontext fallback keeps unpartitioned callers identical). Plan 494 / Batch 518.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R7 — the deferred-path lock custody law (zero corpus owner at
        // dedup: greps deferred.*lock / nullcontext.*lock / update_from_output
        // hit NOTHING in rust_perf; B500 owns FAILURE-path disposal, B461
        // the release-nothing pole, B419 the wait budget). ──
        PerfRule {
            rule_id: "deferred-path-lock-custody-scoped-to-call".to_string(),
            name: "a deferred/async entry point that runs OUTSIDE the region owning a lock holds that lock only for its own call — `nullcontext() if in_step else manager.lock` — never the owning region's full guard (the old path acquired the step region, which holds the manager lock, and never released it: one deferred load wedged the manager for every later step)".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r#"// THE WEDGED MANAGER: the step region holds the manager lock for the
// whole scheduling pass. The deferred async load path, issued from
// update_from_output() (OUTSIDE schedule()), also acquires the step
// region — and exits without releasing: the manager stays locked
// after the first deferred load, and every later step deadlocks.
fn update_from_output(&mut self, out: &Output) {
    // WRONG: takes the WHOLE step region for a one-call need —
    // and the region's guard is never dropped on this path.
    let _region = self.step_region();
    self.load_async(&out.deferred)?;
    // no release: the region (and its manager lock) stays held.
}

fn schedule(&mut self) {
    let _region = self.step_region(); // blocks forever after a defer
    self.plan_step();
}
"#
            .to_string(),
            fixed_code: r#"// FIXED: the deferred path holds the manager lock ONLY for its own
// call — inside the step region it already holds the lock (nullcontext,
// no re-acquire), outside it takes the manager lock directly and drops
// it at scope end. The step region is never acquired on this path.
fn update_from_output(&mut self, out: &Output) {
    let in_step = self._step_region.is_some();
    // only OUR call's custody: no region acquisition, no leak.
    let _guard = if in_step {
        None // already inside the region — the lock is held by it
    } else {
        Some(self.manager.lock())
    };
    self.load_async(&out.deferred)?;
    // _guard drops here — the manager unlocks on this path.
}

fn schedule(&mut self) {
    let _region = self.step_region(); // proceeds: the defer released
    self.plan_step();
}
"#
            .to_string(),
            context_notes: Some("GRADE: B− decision content, suggestion-only NotBenchable-by-domain — the win metric is LIVENESS (the manager survives a deferred load; the failure class is a permanent wedge, not a slowdown), no latency axis the validator hosts; the dial9/Batch-136 annotation class. SOURCE: vllm-project/vllm @ 807e9d0 \"[Bugfix][KV Offload] Don't leave the manager locked after a deferred async load (#73862)\", Apache-2.0 — the diff at the pin (vllm/v1/kv_connector/v1/offloading/scheduler.py), verbatim: `in_step = self._step_region is not None` + `with nullcontext() if in_step else self.manager.lock:`; and the test docstring, verbatim: \"A deferred async load is issued from update_from_output(), outside schedule(); it must hold the manager only for the call\" — with the _LockedCPUOffloadingManager fixture wrapping a real NON-REENTRANT threading.Lock and the asserts `assert not manager.lock.locked()` on both paths (the trap: a reentrant-lock-shaped manager masks the bug — the test swaps in a non-reentrant lock to make the wedge observable). THE LAW: (a) CUSTODY FOLLOWS THE CALL, NOT THE REGION — an entry point outside the owning region takes exactly the lock its own call needs and drops it at scope end; (b) THE IN-STEP BRANCH IS nullcontext — when the caller is already inside the region, re-acquiring is either redundant (reentrant) or a deadlock (non-reentrant); the branch spells 'the custody is already held' instead; (c) THE TEST MUST USE A NON-REENTRANT LOCK — a reentrant manager cannot observe the wedge class (the fixture's whole point); (d) THE DEFERRED PATH NEVER ACQUIRES THE REGION — the step region is the scheduling pass's custody, not a general-purpose lock. REGIME: deferred/async entry points beside a locked scheduling region (KV-offload managers, transfer schedulers, background flushers, callback-driven loads). ANTI-REGIMES: failure-path DISPOSAL of acquired units (sec failed-gather-disposes-every-acquired-seal B500 — what to do with what you HOLD when the call fails; THIS whether the call holds the manager at all); release-NOTHING-in-flight (never-release-inflight-write-handle B461 — the write-custody polarity for IN-FLIGHT transfers; THIS the never-owned lock); wait-site budgets (bounded-inline-spin-before-completion-registration B419 — how long to spin at a wait; THIS the custody shape around the call). ADJUDICATIONS both directions (dedup verified at THIS batch's HEAD, 3+ vocabularies: deferred.*lock / nullcontext.*lock / manager.*wedge / update_from_output — zero owners in rust_perf): `sec::failed-gather-disposes-every-acquired-seal` (B500) FAILURE-path disposal — compose (the disposal law governs what a failing call releases; the custody law governs what it takes); `entries_129` never-release-inflight-write-handle the opposite custody pole for owned transfers — cited; `entries_84`-era bounded-inline-spin (B419) the wait budget — distinct axis; `entries_130` generation-token invalidation owns stale-async-result DROPS — the result side, distinct from the lock side. UPSTREAM: merged vllm master at the pin — decision content, never a PR. Fixture: fixtures/b518_perf_fixtures.rs f518_r7a (the trap: the deferred path takes the region and never releases — the next schedule() blocks; the fixed path holds the manager only for the call, the in-step branch takes no re-entrant custody, and the non-reentrant-lock fixture proves both paths leave the manager unlocked). Plan 494 / Batch 518.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R10 — the platform-conditional instrument disarm (RE-ROUTED
        // from the staged sec pool at authoring — measurement-honesty has
        // no trust boundary; the disclosure rides the file header). ──
        PerfRule {
            rule_id: "instrument-disarm-under-platform-failure-mode".to_string(),
            name: "a timing instrument the platform makes FAIL under a mode is DISARMED there (typed not-timed), never run-anyway — `enable_timing = not confidential_computing()`: under NVIDIA Confidential Computing CUDA event timing errors, so events are created without timing and elapsed_seconds() answers None without touching them; the typed None is the measurement's answer, not a suppressed error".to_string(),
            category: "measurement-honesty".to_string(),
            buggy_code: r#"// THE RUN-ANYWAY INSTRUMENT: timing is configured unconditionally.
// Under Confidential Computing the platform rejects event timing —
// every enable_timing event errors, the transfer path dies or the
// errors are swallowed and the numbers are lies.
fn new_engine(platform: &Platform) -> Engine {
    Engine {
        // always on: the platform mode is never consulted.
        enable_timing: true,
    }
}

fn transfer_timed(e: &Engine, ev: &Events) -> Option<f64> {
    // under CC this ERRORS (or worse, is swallowed into garbage).
    Some(ev.elapsed_seconds())
}
"#
            .to_string(),
            fixed_code: r#"// FIXED: the platform mode DISARMS the instrument at construction —
// enable_timing = not confidential; events are created WITHOUT
// timing under CC, and elapsed_seconds() answers None without
// touching untimed events. The None is the typed answer: not-timed,
// by the platform's law, not a swallowed failure.
fn new_engine(platform: &Platform) -> Engine {
    Engine {
        enable_timing: !platform.is_confidential_computing(),
    }
}

fn transfer_timed(e: &Engine, ev: &Events) -> Option<f64> {
    if !e.enable_timing {
        return None; // typed not-timed — never run-anyway
    }
    Some(ev.elapsed_seconds())
}

// The test pins both directions: enable_timing is exactly
// (not confidential), created events carry enable_timing as
// configured, and the disabled path answers None without ever
// calling elapsed_time (the mock RAISES if it is touched).
"#
            .to_string(),
            context_notes: Some("GRADE: B− decision content, suggestion-only NotBenchable-by-domain (measurement-honesty; re-routed from the staged sec pool at authoring — the disclosure rides the file header; the win is an instrument that answers typed-not-timed instead of erroring or lying, no latency axis). SOURCE: vllm-project/vllm @ bb17cb2 \"[KV offload] Don't time CPU offload transfers under Confidential Computing (#71308)\", Apache-2.0 — verified at THIS batch's T0 (.raw/leads1213e/vllm): the test docstring verbatim: \"Event timing fails under NVIDIA Confidential Computing, so transfers are not timed there.\" — `platform.is_confidential_compute.return_value = confidential` + `assert engine.config.enable_timing is not confidential` (the exact-polarity pin) + the mock `def elapsed_time(self, other) -> float: if not enable_timing: raise AssertionError(\"elapsed_time called with timing disabled\")` + `expected = pytest.approx(0.004) if enable_timing else None` (the disabled read answers None). THE LAW: (a) THE PLATFORM MODE IS CONSTRUCTED-IN — enable_timing is derived from the platform probe at engine construction (`is not confidential`, exact polarity); (b) DISARM IS TYPED — the disabled instrument answers None (not-timed), never a swallowed error or a fabricated number; (c) THE UNTIMED PATH NEVER TOUCHES THE INSTRUMENT — elapsed_seconds() on untimed events answers without calling them (the mock raises to prove it); (d) THE TEST PINS BOTH DIRECTIONS — armed: events created with timing and the read approximates; disarmed: None and zero instrument touches. REGIME: CUDA-event-class timing under platform modes that restrict it (Confidential Computing, MIG partitions, restricted drivers), transfer/latency instrumentation, benchmark harnesses on capability-restricted hosts. ANTI-REGIMES: instruments that must stay armed with a degraded accuracy mode (the lossy-degrade-not-guess shape — degrade LOUDLY and say so; THIS the case where the platform makes the instrument FAIL outright, so disarm is the only honest posture); probe TRI-STATE verdicts on security decisions (sec probe-unknown-tri-state B422 — Confirmed/Refused/Unknown with fail-closed; THIS a measurement instrument's disarm — no verdict to fail closed, a typed None to answer); platform-locked thermal posture (B517 R14 single-flight-decode-spin — the platform ENABLES a lever per silicon; THIS the platform DISABLES an instrument per mode); comparator pricing (aa-control-prices-the-fidelity-instrument B177 — the A/A control prices the instrument's fidelity; compose: an armed-but-lying instrument is what the aa-control catches, the disarm prevents the armed-but-ERRORING half). ADJUDICATIONS both directions (dedup verified at THIS batch's HEAD, 3+ vocabularies: confidential.*timing / enable_timing / instrument.*disarm / elapsed.*None — zero owners in rust_perf): `sec::probe-unknown-tri-state` (B422) owns the tri-state VERDICT vocabulary — THIS the platform-conditional disarm of the instrument itself — compose (the probe decides the platform fact, the disarm is the instrument's response); B517's `single-flight-decode-spin-holds-memory-clock` the platform-ENABLED pole — cited; `aa-control-prices-the-fidelity-instrument` (B177) the comparator pricing — compose-cited; `benchmark-input-distribution-realism` (B408) the input axis of measurement honesty — distinct. UPSTREAM: merged vllm master at the pin — decision content, never a PR. Fixture: fixtures/b518_perf_fixtures.rs f518_r10a (the platform-mock table: confidential ⇒ enable_timing false ⇒ the read answers None and the mock raises if touched; non-confidential ⇒ armed, the read approximates; the trap: the run-anyway engine errors or lies under CC). Plan 494 / Batch 518 (the re-route disclosed in the file header + plan).".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R11 — the cheap-metric-ungated law (RE-ROUTED from the staged
        // sec pool at authoring — measurement-honesty has no trust
        // boundary; the disclosure rides the file header). ──
        PerfRule {
            rule_id: "cheap-metric-ungated-from-profile-flag".to_string(),
            name: "a metric producible cheaply at runtime must not ride the debug/profile flag — the runner already times every committed command buffer, so the GPU-busy seconds are one sum away: charge the last pass's seconds UNCONDITIONALLY and let charge() deliver them whether or not a trace is enabled — production observability is always-on, the TRACE is what stays gated".to_string(),
            category: "measurement-honesty".to_string(),
            buggy_code: r#"// THE GATED METRIC: the runner times every command buffer it commits
// (the timing is free — it already happens for scheduling). But the
// gpu_seconds counter only reaches a reply while the profile flag is
// attached — a stock serve reports no gpu_seconds, and the GPU-busy
// vs decode-wall split is unmeasurable where it matters: production.
fn reply_metrics(&self, profile_on: bool) -> Metrics {
    let mut m = Metrics::default();
    if profile_on {
        // only reachable with the trace flag attached — stock serves
        // never see this number.
        m.gpu_seconds = self.last_pass_gpu_seconds;
    }
    m
}
"#
            .to_string(),
            fixed_code: r#"// FIXED: charge the last pass's seconds UNCONDITIONALLY — the timing
// already exists (every committed buffer is timed for scheduling);
// the metric is one sum away and costs nothing to include. charge()
// delivers it whether or not the trace is enabled. The TRACE (the
// expensive per-op record) stays behind the profile flag — the metric
// and the trace are decoupled.
fn reply_metrics(&self, _profile_on: bool) -> Metrics {
    let mut m = Metrics::default();
    // always: the timing already happened for scheduling; the metric
    // is the free byproduct, included in every reply.
    m.gpu_seconds = self.last_pass_gpu_seconds;
    m
}

fn maybe_trace(&self, profile_on: bool) -> Option<Trace> {
    // the TRACE is the gated surface — per-op records stay opt-in.
    profile_on.then(|| self.build_trace())
}
"#
            .to_string(),
            context_notes: Some("GRADE: B− decision content, suggestion-only NotBenchable-by-domain (measurement-honesty; re-routed from the staged sec pool at authoring — the disclosure rides the file header; the win is production observability, no latency axis). SOURCE: ashhart/tensorfold @ 41291591 \"qwen27 Metal: charge each pass's GPU-busy seconds without a profile trace\" (#2089), Apache-2.0 — body attributed verbatim: \"The runner already times every committed command buffer; the count only reached a reply while TF_Q27_PROFILE was attached, so a stock serve reported no gpu_seconds. Charge the last pass's seconds unconditionally and let charge() deliver them whether or not a trace is enabled, so the GPU-busy vs decode-wall split is measurable in production.\" THE LAW: (a) THE FREE BYPRODUCT IS ALWAYS SHIPPED — a metric whose inputs are already collected (timing for scheduling) must reach the reply unconditionally; gating it behind the profile flag hides production's only view of the split; (b) METRIC ≠ TRACE — the cheap aggregate flows always; the EXPENSIVE per-op record stays opt-in behind the flag: the decoupling is the fix, not 'ungate everything'; (c) THE DELIVERY SITE CARRIES THE LAW — charge() delivers whether or not a trace is enabled (the deliver path, not the collect path, was the gate). REGIME: GPU-busy/wall-clock splits, cache-hit counters, admission/drop counters — any aggregate whose inputs a hot path already collects, currently delivered only under a debug flag. ANTI-REGIMES: metrics whose collection itself is expensive (per-op traces, heap profiles — those stay gated; THIS the rule for aggregates already paid for); the house DrainCensus pattern (report-only always-on — the POSITIVE instance of this same law, compose-cite); the served-artifact timing ORACLE (sec timing-oracle-record-loopback-by-default B402 — a persistent artifact whose hit/miss moves latency is a SECRET-adjacent surface; THIS an aggregate with no oracle shape, no trust boundary — the re-route's reason); noop-config-option-refused-by-name (B412/B515) — a flag that gates nothing vs a flag that gates what production needs: different defects. ADJUDICATIONS both directions (dedup verified at THIS batch's HEAD, 3+ vocabularies: gpu_seconds / profile.*gated / metric.*flag / always.on.*metric — zero owners in rust_perf): the riir-net DrainCensus pattern (report-only always-on census) is the HOUSE instance of the same law — compose-cite; `sec::timing-oracle-record-loopback-by-default` (B402) the served-artifact cousin — distinct axis (oracle-leak vs observability), the re-route rationale; `sec::noop-config-option-refused-by-name` (B515) the dead-flag law — distinct; `probe-unknown-tri-state` (B422) composes on the probe vocabulary. UPSTREAM: the source's own landed fix at the pin (Refs #2089) — decision content, PR-eligible upstream in principle, not filed here. Fixture: fixtures/b518_perf_fixtures.rs f518_r11a (the trap: a stock serve's reply carries no gpu_seconds — the production split unmeasurable; the fixed reply carries the seconds unconditionally while the per-op trace stays flag-gated; the anti-regime arm: an expensive-to-collect metric STAYS gated). Plan 494 / Batch 518 (the re-route disclosed in the file header + plan).".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
