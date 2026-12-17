// Batch 432 — the everystate distill (Plan 425 / Research 457,
// mattzcarey/everystate @ `68d7036b405b72bfd71b0f4d45f7a3c41982c61b`, MIT,
// LICENSE verified in-tree; the verdict pin UNMOVED at the T0 re-clone
// 2026-11-30 — origin/main tip == pin; every quote below byte-verified at
// the pin, line-wrapped comment text joined with single spaces). THREE
// rules: the deterministic-parallel-search contract (the LEAD, concurrency)
// + the sound read-set-delta cache admission (caching) + the T0b census
// addition, the measured per-unit cache trial (caching, compile.rs). ALL
// suggestion-only NotBenchable-by-domain — the dial9/B136 annotation class,
// the verdict's own gate (criterion 1 fails for DOMAIN reasons: the win
// metric is identical-results throughput on a canonical-order state-space
// search, and a cache whose benefit is a per-workload measurement; the
// PerfBenchValidator prices code deltas, not search or admission
// contracts). Fixtures `fixtures/b432_perf_fixtures.rs` 12/12 standalone
// debug AND -O, zero warnings (the gate caught TWO arm defects: the R2
// key hash `mix(r0, r1)` keyed on r0 ^ r1 alone and collided (1,2) with
// (2,1) — repaired to a sequential one-word-at-a-time fold, the source's
// own `h0 = mix(h0, w)` shape; the budget arm's two entries shared one
// direct-mapped slot so the second REPLACED rather than overflowed —
// distinct slots now asserted).
//
// Dedup re-verified at landing HEAD `85c263e6` (both vocabularies,
// per-rule over rust_perf + kernel_opt + sec): R1 — the kernel_opt
// ordered-merge family (gpu_99 tree-attention-partial-share-tail-walk-
// ordered-merge + strided-interleave-split-ordered-merge-serial-reference,
// gpu_125 stream-k-tail-sequenced-deterministic-lockword-reuse) owns the
// REDUCTION merge ORDER (bit-identical numerics at merge boundaries), a
// different axis; gpu_04 `collect-then-resolve-snapshot-batch` owns the
// two-phase frozen-snapshot-then-fixed-order-resolve law for a game tick —
// R1's frozen-read-phase / single-writer half (F1) is credited to it in-rule
// as compose-not-merge, R1 owns the impure-detection + exact-position
// sequential takeover + three-strike escalation + first-occurrence id
// canonicalization of a TRAVERSAL; entries_14 `concurrent-round-parity-
// solo-equal` (N batched GPU requests equal their solo replies) is kin on
// the "N-way equals 1-way" promise, a batch-composition axis. R2 — the
// cache family (entries_06 negative-cache-tombstone, entries_27
// cache-write-admission-requires-restoring-consumer, entries_66
// single-entry-last-key memo, entries_29 range-table-page-memoization):
// none owns read-set-keyed delta entries + full re-comparison on a
// hash-located hit; `hash only` / `read set` / `direct-mapped` zero
// owners. N1 — entries_10 `whole-round-in-situ-adoption-trial` owns the
// interleaved whole-round ADOPTION of a kernel variant (a one-shot pick);
// N1 owns the ONLINE per-unit cache on/off lifecycle (warm-up kill, SE
// thresholds, clamp, re-trial + backoff) — compose-not-merge, in-rule.
//
// Faces folded count-neutral: F1 (frozen read phase, single writer) + the
// intern.rs id-assignment instance + the compile.rs fallback-to-reference
// instance all ride R1; F2 (the 1 GB stack thread + the stack-address
// guard) rides entries_51's explicit-stack rule. DROPPED at authoring
// (recorded in Research 457): R3 splitmix64 seeded RNG (owned — gpu_03
// counter-derived-seed-stateless-noise already carries a splitmix64 face,
// Batch 418), R5 the Cell<u64> 0-sentinel fingerprint memo (ambient — the
// cached-hash-on-immutable-value idiom, no bounded fix-space), the
// stdlib.rs bag_merge few-against-many binary-search switch (ambient
// galloping-merge idiom).

use crate::domains::rust_perf::PerfRule;

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn b432_rules() -> Vec<PerfRule> {
    vec![
        // ── #1: deterministic parallel search (the LEAD) ──
        PerfRule {
            rule_id: "parallel-results-identical-ordered-merge-impure-fallback".to_string(),
            name: "a parallel traversal whose output must equal the one-worker run (ids, parents, counts, depth, graph — state for state) is level-synchronised: workers expand chunks against a set FROZEN for the whole phase and only REPORT bytes, per state and in successor order; ONE writer merges the reports sorted by chunk start, so the first occurrence gets the next id exactly as the sequential loop assigns it; any operation whose effect depends on exploration order (print, a register, random choice, I/O, a new interned id) makes the worker report the POSITION and stop (an atomic fetch_min on the stop index) — the level is merged up to that state and the sequential loop takes over from EXACTLY there, finishes the level in sequential order, and the next level goes to FRESH workers; the third such fallback keeps the search sequential for good AND SAYS SO".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r#"// Workers insert into a shared map as they go: the
// state SET is right, but ids/parents follow the
// thread schedule, and a worker that prints emits the
// log in its own order — two runs, two answers.
fn level_parallel(frontier: &[State], seen: &Mutex<HashMap<Fp, u32>>, out: &Mutex<Vec<State>>) {
    frontier.par_iter().for_each(|s| {
        for t in successors(s) {
            let mut seen = seen.lock().unwrap();
            if !seen.contains_key(&t.fp()) {
                let mut out = out.lock().unwrap();
                seen.insert(t.fp(), out.len() as u32); // arrival-order id
                out.push(t);
            }
        }
        if s.has_print() { println!("{s}"); } // order-dependent effect
    });
}
"#.to_string(),
            fixed_code: r#"// Workers read a FROZEN set and report; one writer
// merges in state order; an order-dependent op stops
// the parallel path AT that state.
fn level(ck: &mut Checker, frontier: Arc<Vec<State>>, chunk: usize) -> bool {
    let fps = Arc::new(std::mem::take(&mut ck.fps)); // nobody writes
    let next = AtomicUsize::new(0);
    let stop = AtomicUsize::new(usize::MAX);
    let mut chunks = run_workers(&frontier, &fps, &next, &stop, chunk);
    // worker side, per state i: if impure { stop.fetch_min(i); report; break }
    chunks.sort_by_key(|c| c.start);
    ck.fps = Arc::try_unwrap(fps).unwrap();
    let p = stop.load(Relaxed).min(frontier.len());
    for c in chunks.iter().filter(|c| c.start < p) {
        for (k, cands) in c.cands.iter().take(p - c.start).enumerate() {
            for t in cands {
                ck.insert_first_occurrence(c.start + k, t); // next id
            }
        }
    }
    if p < frontier.len() {
        ck.expand_sequential_from(p); // finishes the level in order
        ck.strikes += 1;
        if ck.strikes >= 3 {
            ck.workers_off("order-dependent operator"); // and says so
        }
    }
    true
}
"#.to_string(),
            context_notes: Some("NotBenchable-by-domain (the win metric is N-worker throughput on a canonical-order state-space search at byte-identical output; a synthetic mini-search would measure the fixture, not the mechanism — the dial9/B136 class; the source reports 1.1-4.6x faster than single-worker Java TLC on their 12 benchmark models, THEIR box — provenance, never a bar). THE CONTRACT, verbatim at the pin (mattzcarey/everystate @ 68d7036b405b, src/par.rs module doc, MIT): 'Values, the syntax tree and the evaluator are single-threaded (`Rc`, `Cell`), so the workers share nothing but bytes: every worker thread builds its own copy of the model, and states cross threads in a serialized form'; 'The search stays level-synchronised and its result is the one of the sequential search, state for state'; the workers 'look the fingerprints up in the fingerprint set (frozen while the workers run)' and 'report, per state and in successor order, the candidates for new states'; 'The main thread merges the reports in state order: the first occurrence of a fingerprint gets the next state id, as in the sequential search, so ids, parents, counts, depth and the state graph are identical to a one-worker run.' THE IMPURE FALLBACK: 'When a worker meets a violation, an error, a deadlock, or an operator whose effect depends on the order of exploration (Print, TLCSet, TLCGet of a register or a statistic, RandomElement, I/O, a string that does not exist yet ...), it reports the position of that state and stops; the workers never print, write or decide anything. The level is merged up to that state and the sequential loop of `Checker::search` takes over from exactly there' — 'After an order-dependent operator it finishes the level, so that every such effect happens in the sequential order, and the next level goes to (fresh) workers again; the third time the search stays sequential and says so.' The stop index is an atomic MIN ('job.stop.fetch_min(i, Ordering::Relaxed)'); the reports are sorted before the merge ('chunks.sort_by_key(|c| c.start)'); the merge walks 'everything before the first state a worker stopped at' and asserts contiguity ('parallel search: a part of the level is missing'). Why FRESH workers (strike()): 'They are replaced, because the abandoned evaluation may have left something behind in their evaluators. The third time is the last.' — 'if self.strikes >= 3 { return self.give_up(ck, events, why); }', and give_up says so: 'The search continues with 1 worker instead of {}: {}.' Chunking: '(n / (self.cfg.workers * 8)).clamp(1, 256)' with an atomic next-chunk counter (ambient tuning, cited not ruled). FACE F1 — the frozen-read-phase / single-writer half: 'the workers read the fingerprint set while they run; nobody writes' — the set is std::mem::swap-ped into the shared RwLock for the phase and back out for the merge; the writes happen only at the main-thread merge (compose-not-merge with kernel_opt gpu_04 collect-then-resolve-snapshot-batch, the owner of the two-phase frozen-snapshot law for a game tick). FACE — the id-assignment instance (src/intern.rs): 'ids are positions in first-seen order and are the same in every thread, so that value order and fingerprints agree between parallel workers. Only the main thread adds strings; every thread keeps a cache in front of the table, so the lock is taken once per string and thread.' — a worker meeting a NEW string must not pick its global position: 'A worker must not decide the position of a new string in the global order: the state being evaluated goes back to the sequential search, which interns the string in its turn. Until then the worker computes with a private id.' (worker_impure, PROVISIONAL ids at 0x4000_0000) — the impure law applied to id minting. FACE — the fast-path-is-pure instance (src/compile.rs module doc): 'The compiled code only has to be right when it succeeds. If it fails in any way, what it produced for the action (or invariant) is discarded and the tree-walker evaluates it again from the start, so error messages, locations and precedence are the tree-walker's by construction. For that to be sound, an action that may reach an operator with an effect (printing, TLCSet, random choice, I/O, a new string) is not compiled at all.' — the same rule one layer down: a fast path that may be discarded and re-run must never carry an effect. ⛔ ADJUDICATIONS: distinct-from the kernel_opt REDUCTION merge-order family (gpu_99 tree-attention-partial-share-tail-walk-ordered-merge / strided-interleave-split-ordered-merge-serial-reference, gpu_125 stream-k-tail-sequenced-deterministic-lockword-reuse — bit-identical numerics at merge boundaries; R1 owns traversal STATE-ID canonicalization + impure detection; compose never merge); kin to entries_14 concurrent-round-parity-solo-equal (the N-way-equals-solo promise on batched GPU decode — a batch-composition axis). REGIME: parallel BFS/DFS/worklist traversals whose ids, order or side effects are observable (model checkers, deterministic replay, build graphs, sync/quorum lanes — the katgpt-rs Issue 940 determinism law one level up). ANTI-REGIME: traversals whose result is a SET with no observable order and no effects (plain reachability) — the ordered merge is then pure overhead. Fixture: fixtures/b432_perf_fixtures.rs r1_* (the arrival-order merge keeps the set and breaks ids/parents; 4 real workers byte-identical at chunk 1/7/64/256 x3; the effect log in sequential order; the third strike stays sequential with the note). Batch 432 / Plan 425 / Research 457. FACE (Batch 537, Plan 537 / Research 537 §3, count-neutral — the PROJECTION pole, rustc PR #166685 @ 422d981cd02d, +4/−8): a read-only parallel projection (par_map over mono_items yielding (item, symbol_name)) feeding a SEQUENTIAL deterministic fold (symbols.sort_by_key untouched — the sort IS the determinism point) is this rule's map-then-aggregate pole carried to its simplest shape: the parallel half computes VALUES, the serial half imposes ORDER, and the merge IS the sort. T1's dedup verdict confirmed the face (no genuinely-uncovered axis: the level-synchronised ordered-merge + impure-fallback law owns the map-then-sort pole; a pure projection has no impure axis and the sequential fold is the trivially-ordered merge). Cite, never merge.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── #2: sound read-set-delta cache admission ──
        PerfRule {
            rule_id: "sound-cache-admission-read-set-delta".to_string(),
            name: "a cache of a computation over a large state keys an entry on what the computation READ (the unit, its bound values, and each read location with its value), stores the result as DELTAS against the parent, and applies them to each new parent — so states that differ only outside the read set share one entry; a hit is sound only after comparing the unit, the bound values and EVERY read in full (the hash only finds the slot); and admission refuses whatever cannot be reproduced: a failed evaluation, one whose reads were not recorded (the reference path), or one whose change cannot be expressed as a delta stores nothing, and an entry over a per-entry cap or the table byte budget is not stored".to_string(),
            category: "caching".to_string(),
            buggy_code: r#"// Keyed on the WHOLE state: two states that differ in
// a variable the step never reads never share an entry
// (zero hits on a real search). And the direct-mapped
// probe trusts a hash match — a collision returns
// another state's successors.
fn step(cache: &mut Table, s: &State) -> Vec<State> {
    let h = hash(s);
    if let Some(e) = cache.get(h) {   // slot hash == h
        return e.succs.clone();       // trusted, never compared
    }
    let succs = eval(s);
    cache.put(h, Entry { succs: succs.clone() });
    succs
}
"#.to_string(),
            fixed_code: r#"// Keyed on the READ SET; deltas applied to the new
// parent; the hit re-compares every read; a failure or an
// unrecorded/unexpressible evaluation stores nothing.
fn step(cache: &mut Table, unit: u32, s: &State) -> Result<Vec<State>, E> {
    let h = locate(unit, s); // finds the slot, proves nothing
    if let Some(e) = cache.get(h) {
        if e.unit == unit && e.reads.iter().all(|(loc, v)| s.at(loc) == *v) {
            return Ok(e.deltas.iter().map(|d| s.apply(d)).collect());
        }
    }
    let rec = eval_recording(unit, s)?;           // Err: nothing stored
    let succs = rec.succs(s);
    if let Some(entry) = rec.into_entry() {       // None: tree-walker used
        if entry.bytes() <= 4 * 1024 {            // or a change not expressible
            cache.put_within_budget(h, entry);    // the table budget refuses too
        }
    }
    Ok(succs)
}
"#.to_string(),
            context_notes: Some("NotBenchable-by-domain (the deciding metric is per-state expansion time on a real model search; the validator has no state-space host). THE LAW, verbatim at the pin (mattzcarey/everystate @ 68d7036b405b, src/stepcache.rs module doc, MIT): 'When a unit is evaluated the compiled code notes what it reads of the current state: a whole variable, one element `f[k]`, or whether a value is in a set / bag variable. The unit's result is a list of successors, each given per variable as a value or as a change to the parent's value' — 'An entry holds (unit, bound values, reads with their values, successors); a later state in which every read has the same value gets the successors by applying the changes.' SOUNDNESS: 'a hit compares the unit, the bound values and every read in full (the hash only finds the entry). Nothing is stored for an evaluation that failed, used the tree-walker (whose reads are not noted), or whose changes could not be expressed.' MEMORY: 'one table of a fixed number of slots, direct-mapped, a newer entry replaces the older one in its slot. Every entry is charged its own size plus the size of every value it holds, and an entry that would take the table over its budget (EVERYSTATE_STEP_CACHE_MB, default 32) is not stored'; Table::put — 'no entry may take more than a small share of the table, and the total stays within the budget' ('if size > 4 * 1024 || self.used - old + size > self.budget'); the slot stores the full 64-bit hash and get() matches 'Some(b) if b.0 == h' — locating only, the read comparison (`holds`) decides. The comparator takes the cheap path first ('(Value::Tuple(x), Value::Tuple(y)) if Rc::ptr_eq(x, y) => true' before the structural val_eq) — the sharing a delta entry creates (successors built from one entry share their new values with the parent) makes pointer equality the common case. Symbolic values are priced out of admission ('a symbolic set: not something to keep in an entry' — vsize returns usize::MAX / 4). The fixture defect is this rule hazard in miniature: a locator hash that folds two read words with one XOR-ing mix keyed on r0 ^ r1 and collided (1,2) with (2,1) — fold one word at a time (the source shape 'h0 = sc_::mix(h0, w)' per bound value). ⛔ ADJUDICATIONS: distinct-from entries_06 batch-local-memoization-negative-cache-tombstone (caching MISSES of a backend query — the opposite admission pole: here failures are NEVER cached), entries_27 cache-write-admission-requires-restoring-consumer (admission keyed on a future CONSUMER; here on REPRODUCIBILITY of the entry), entries_66 single-entry-last-key-lookup-cache-hash-avoidance (a one-slot full-key memo; here the key is the read SET, not the input), entries_29 range-table-page-memoization (a static predicate table). REGIME: memoizing a step function over a wide state where each step reads a small, recordable slice (model checkers, incremental evaluators, rule engines, simulation steps). ANTI-REGIME: computations whose reads cannot be recorded (opaque calls) or whose result does not decompose into per-location deltas — admission then refuses everything and the cache is pure overhead (the N1 trial below turns it off). Fixture: fixtures/b432_perf_fixtures.rs r2_* (read-set keyed hits > 4900/5000 with each delta applied to ITS OWN parent where the full-state HashMap gets 0 hits; a planted collision — trust-the-hash returns a wrong successor, the re-comparison refuses and recomputes; a failed eval stores nothing; the budget and the 4 KiB cap refuse). Batch 432 / Plan 425 / Research 457.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── #3: the measured per-unit cache trial (T0b, compile.rs) ──
        PerfRule {
            rule_id: "cache-pays-measured-per-unit-interleaved-trial".to_string(),
            name: "whether a cache pays is MEASURED per cached unit, not assumed, and measured on the whole per-item work (a hit saves time downstream of the unit too — shared values, hashing, memory): after a short warm-up (nothing storable in 32 evaluations, or still mostly missing after 256 lookups, turns it off without a trial) each unit goes on an INTERLEAVED trial — every item is taken with or without the cache by a hash of its sequence number, the time to the next item is added to that side's mean, outliers clamped to 8x the running mean — and the unit gets the cache when the cached mean is lower by 2.5 standard errors (looked at every 256 items from 512 per side), loses it when higher by as much or higher at all past 1024 per side; a kept cache is re-tried after a long run or a hit-rate drop, a refused one waits a doubling backoff".to_string(),
            category: "caching".to_string(),
            buggy_code: r#"// The cache is ON because caching is faster — or the
// decision is a one-shot sequential A/B (first N items
// off, next N on) that attributes any drift (a growing
// set, a warming box) to the cache.
fn unit_run(stat: &mut UnitStat, cx: &Cx) -> R<()> {
    if stat.count < 4096 {
        stat.off_side.add(time(|| eval(cx)));      // first window: off
    } else if stat.count < 8192 {
        stat.on_side.add(time(|| eval_cached(cx))); // second window: on
    }
    stat.count += 1;
    if stat.on_side.mean() < stat.off_side.mean() { eval_cached(cx) } else { eval(cx) }
}
"#.to_string(),
            fixed_code: r#"// Interleaved by a hash of the item number; decided on
// standard errors; outliers clamped; re-tried.
fn sample(stat: &UnitStat, dt: f64) {
    let (a, b) = (&stat.acc[0], &stat.acc[1]);
    let total = a.n + b.n;
    // one descheduled sample must not decide
    let x = if total >= 32 { dt.min(8.0 * (a.sum + b.sum) / total as f64) } else { dt };
    stat.acc[stat.arm as usize].add(x);
    let least = a.n.min(b.n);
    if least < 512 || (total + 1) % 256 != 0 { return; }
    let se = (a.var_mean() + b.var_mean()).sqrt();
    let d = b.mean() - a.mean();
    if d < -2.5 * se || (least >= 4096 && d < -se) {
        stat.enter(On);
    } else if d > 2.5 * se || least >= 4096 || (least >= 1024 && d > 0.0) {
        stat.turn_off(d > 3.0 * se && d > 0.05 * a.mean()); // far: longer backoff
    }
}
// per item: arm = (mix(item_no, SALT) >> 17) & 1 == 1 — the SAME arm
// for every unit on trial, so co-tried units are judged on their joint effect
"#.to_string(),
            context_notes: Some("NotBenchable-by-domain (the deciding metric is the per-state expansion time of a live search; the decision IS a measurement protocol, which the validator cannot host). THE PROTOCOL, verbatim at the pin (mattzcarey/everystate @ 68d7036b405b, src/compile.rs unit_run, MIT): 'Whether the cache pays is measured, not assumed, and measured on the whole work per state rather than on the unit alone (a successor built from an entry shares its new values with its parent and with the other successors built from that entry, which saves time after the unit, in fingerprinting and in memory). After a warm-up the unit goes on trial: each state expanded is taken with or without the cache, by a hash of its number, and the time from that expansion to the next is added to the one or the other mean of every unit on trial evaluated in it' — 'The choice is the same for all units on trial, so units that are tried together are judged together, on their joint effect (the effect of one unit alone is often too small to tell from noise in a reasonable time, while twenty such effects add up). A unit gets the cache when the mean with it is lower by 2.5 standard errors (looked at every 256 states from 512 per side on), or by one standard error after 4096 states per side; the trial ends without the cache when the mean with it is higher by as much, or higher at all past 1024 states per side (a trial costs time too). A unit that has the cache goes on trial again after a million evaluations (or 16 times the length of its last trial, if that is more), or when 4096 evaluations missed more than one time in five, and keeps it unless that trial goes against it; a unit that does not pay is evaluated without the cache for as long, longer when it fails again (up to 4 million evaluations; at once 4 million when it is far from paying).' The warm-up kills: 'nothing could be stored in 32 evaluations (the tree-walker was needed, or the key is too large): no entry will ever be found' and 'a table that is still mostly missing after 256 lookups is not going to pay'. The clamp (UnitStat::sample): '(one descheduled sample, or one that grew the fingerprint set, must not decide)' — 'dt.min(8.0 * (a.sum.get() + b.sum.get()) / total as f64)' once 32 samples exist. The arm: '(sc_::mix(e, 0x7A11) >> 17) & 1 == 1' per expansion number. The incumbent asymmetry: '(a unit that had the cache keeps it unless the trial goes against it)' — at the 4096 end an incumbent keeps it unless d >= one SE. The backoff (turn_off): '(self.penalty.get() * 2).clamp(1 << 18, 1 << 22)', 1 << 22 at once when 'd > 3.0 * se && d > 0.05 * plain'. A test escape hatch keeps the measurement honest to debug: 'EVERYSTATE_STEP_CACHE=always (for testing): every unit uses the cache, whether or not it pays'. No clock, no trial: 'No clock in WebAssembly; the step cache is off there.' ⛔ ADJUDICATIONS: compose-not-merge with entries_10 whole-round-in-situ-adoption-trial (the interleaved whole-round ADOPTION of a kernel variant, a one-shot pick with median rules — this rule is the ONLINE per-unit lifecycle: warm-up kill, SE-scaled verdicts, outlier clamp, incumbent hysteresis, re-trial and doubling backoff; both share the whole-workload metric + interleaving, the katgpt-rs sequential-AB law); pairs with sound-cache-admission-read-set-delta (that rule decides which ENTRIES are sound; this one decides whether a unit's cache is worth having at all). REGIME: optional caches/memo layers in a long-running loop whose hit value varies per call site or per workload (step caches, per-rule memo tables, JIT-tier promotion). ANTI-REGIME: short runs that never reach 512 samples per side (the trial never decides; pick statically), and caches whose benefit is not timing (correctness or bounded-memory caches). Fixture: fixtures/b432_perf_fixtures.rs n1_* (a paying unit turns ON and a costing unit OFF; under a cost DRIFT the sequential off-then-on trial turns a paying cache OFF where the interleaved arm keeps it; one 1e7 descheduled sample does not flip the verdict through the 8x clamp while the unclamped mean flips; the warm-up kills). Batch 432 / Plan 425 / Research 457.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
