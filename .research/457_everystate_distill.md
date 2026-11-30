# Research 457: mattzcarey/everystate — the Rust TLA+ model checker distill verdict

**Status:** LANDED 2026-11-30 as Batch 432 (Plan 425, katgpt-rs-21@amo; the landing commit is the arbiter) — 3 rules + 4 count-neutral faces; R3/R5/bag-merge DROPPED with reasons (yield table below). Prior: DISTILLED (verdict YES B− corpus / lane-intel MEDIUM / product-coverage NONE).

## Source + provenance

- URL: https://github.com/mattzcarey/everystate (v0.4.3, trending + changesets release lane, crates.io + npm + brew).
- **Pin: `68d7036b405b72bfd71b0f4d45f7a3c41982c61b`** (origin/main tip, shallow clone `.raw/everystate`, read 2026-11-30; clone removed at the verdict commit; re-clone at the pin for T0). **MIT**, LICENSE verified in-tree.
- 36 `.rs` files, ~32.1k lines. Release profile `opt-level = 3, lto = "fat", codegen-units = 1, panic = "abort"` + a dedicated `profiling` profile + `mimalloc` v2 default-features-off + BENCHMARK.md — the source benchmarks itself (cite).
- What it is: a **TLC-compatible TLA+ model checker in Rust, no Java**. Reads ordinary `.tla` + TLC `.cfg`, exhaustive BFS, safety + liveness + fairness + symmetry + VIEW/ALIAS, TLC-format output + exit codes (12 on invariant violation etc.), `-simulate` seeded random behaviours, **`-workers N` parallel search with results identical to one worker**, **`everystate conform`** (trace conformance: is a recorded log of the real system a behaviour of the spec?), a byte-identical PlusCal translator, one native binary or WASM. Conformance evidence: 122/122 tlaplus/Examples match, 384/414 TLC test-model match, 33/33 pstack byte-identical; 1.1–4.6× faster than single-worker Java TLC on their 12 benchmark models (source-reported on their box — provenance, never a bar).
- Provenance chain: a semantics port of Java TLC — `docs/TLC_NOTES.md` records TLC behavior read from its source with file+line; the code comments cite it as "TLC_NOTES". Rule candidates below carry their own upstream (TLC) provenance implicitly — the source IS the re-implementation.

## The surface (what each mechanism is)

- **`src/par.rs`** — deterministic parallel BFS: values/AST/evaluator are single-threaded (`Rc`, `Cell`), so **workers share nothing but bytes** — every worker builds its own model copy, states cross threads serialized, string/model-value ids process-wide via `intern`. Level-synchronized: workers take chunks of the level, compute successors/constraints/fingerprints exactly as the sequential loop, look up the fingerprint set (**frozen while the workers run**), report per-state candidates in successor order; **the main thread merges in state order** — first occurrence of a fingerprint gets the next state id, so ids/parents/counts/depth/graph are identical to a one-worker run. Order-dependent operators (Print, TLCSet/TLCGet registers, RandomElement, IOUtils, new strings): the worker reports the position and stops; **"the workers never print, write or decide anything"**; the level merges up to that state and the sequential search takes over from exactly there; **"the third time the search stays sequential and says so"**. Chunk sizing `(n / (workers * 8)).clamp(1, 256)`; atomic-`next` work distribution; reports `sort_by_key(start)` before the merge.
- **`src/stepcache.rs`** — a bounded direct-mapped cache of compiled local steps: entry = (unit, bound values, **reads with their values**, successors as per-variable deltas); **"a hit compares the unit, the bound values and every read in full (the hash only finds the entry)"**; **"nothing is stored for an evaluation that failed, used the tree-walker (whose reads are not noted), or whose changes could not be expressed"**; fixed slot count, newer replaces older, per-entry byte charge + table budget (default 32 MB), oversized entries refused.
- **`src/intern.rs`** — two interners (names arbitrary-order; strings first-seen order reproducing TLC's id assignment). Process-wide string table behind a Mutex with **per-thread front caches — "so the lock is taken once per string and thread"**; only the main thread inserts.
- **`src/value.rs`** — `Value` enum (Rc'd Tuple/Record/Set/Fcn), **per-value lazy fingerprint cache `h: Cell<u64>` (0 = not computed yet)** on the shared immutable values; canonical forms (domain 1..n ⇒ Tuple, all-string domain ⇒ Record); sorted-vector explicit sets.
- **`src/simulate.rs`** — **splitmix64 seeded RNG: "small, seedable and identical on every target"** (no OS randomness so the WASM build behaves the same); every run prints its seed, `-seed` reproduces exactly; clock-derived seeds bounded to survive i32.
- **`src/main.rs` + `eval.rs`** — the checker runs on a **1 GB stack thread** (deeply recursive TLA+ recurses in the evaluator); `eval::check_stack` turns exhaustion into TLC's typed stack-overflow message; per-thread leaked thread-local evaluator.
- **`src/checker.rs`** — `FpSet`: open-addressed linear-probe fingerprint→id set, parallel `keys`/`ids` `Vec<u64>`/`Vec<u32>`, **fp==0 remapped to `0x9E3779B97F4A7C15`** (golden-ratio sentinel), grow at 50% load, power-of-two mask.
- **`src/conform.rs`** — hand-rolled JSON reader for untrusted trace files; `value(depth)` carries a **depth-256 guard** ("JSON is nested too deeply") — a positive instance of the recursive-parser depth-limit class.
- `src/parser.rs` — **AST nodes leaked `&'static`** (one-shot immutable tree, no Rc overhead); `src/pcal/` — the PlusCal translator ported class-by-class for byte-identical output.

## Ranked candidates

| # | pattern | source | grade | notes |
|---|---|---|---|---|
| R1 | `parallel-results-identical-ordered-merge-impure-fallback` (concurrency) | `src/par.rs` | **B+/A− LEAD** | The full deterministic-parallel-traversal contract, three laws in one rule: (a) workers compute + report bytes, ONE writer merges in canonical (state) order so ids/counts/depth/graph equal the 1-worker run; (b) any op whose effect depends on exploration order aborts the parallel path AT that state — the sequential loop resumes from exactly there, level completes in sequential order, fresh workers take the next level; (c) after three impure fallbacks stay sequential permanently AND SAY SO. Rust shape: mpsc chunk reports + `sort_by_key(start)` + atomic stop position + sequential takeover. |
| R2 | `sound-cache-admission-read-set-delta` (caching) | `src/stepcache.rs` | B− | Cache admission requires the effect fully expressible as deltas over a noted read-set; hit soundness = full re-comparison of unit + bounds + every read (the hash only locates); failed/unexpressible/tree-walker evaluations store nothing; byte-budget admission per entry. |
| R3 | `portable-seeded-rng-no-os-randomness` (caching/determinism) | `src/simulate.rs` | C+ (face-or-drop) | splitmix64, "identical on every target", printed seed reproduces the run; the law: any path whose behavior must be reproducible (simulation, sampling, fixture data) takes a seeded PRNG, never OS randomness. |
| R4 | `intern-per-thread-front-cache` (concurrency) | `src/intern.rs` | C+ (face-or-drop) | Thread-local front cache before the Mutex'd global intern table — the lock once per string per thread; main-thread-only insertion keeps first-seen ids deterministic. |
| R5 | `lazy-fingerprint-cache-zero-sentinel-shared-values` (caching) | `src/value.rs` | C+ (face-or-drop) | `Cell<u64>` memo (0 = uncomputed) on Rc-shared immutable values — fingerprint computed once per structural value, amortized across every state that contains it. |
| F1 | face on R1: `frozen-read-phase-single-writer-merge` | `par.rs` | face | The fingerprint set is FROZEN for the whole worker phase; writes happen only at the main-thread merge. The read-snapshot/single-writer axis of R1 — fold, never re-state. |
| F2 | face on deep-recursion | `main.rs` + `eval.rs` | face | 1 GB stack thread + explicit exhaustion check producing a typed message — the big-stack-admission pole vs entries_51's bounded-depth-refusal axis; adjacent, compose-not-merge. |
| P1 | positive instance (no rule) | `conform.rs` | — | Hand-rolled JSON parser with an explicit depth-256 guard — the depth-limit class (entries_51 family) applied correctly at an untrusted-input seam; cite, never re-grade. |

DROPS (recorded): `FpSet` open-addressed set + 0-sentinel remap (ambient, textbook); chunk sizing `workers * 8` oversubscription (ambient tuning); leaked `&'static` AST arena (idiomatic one-shot-parser pattern, no bounded fix-space); mimalloc swap (config choice, dist-adjacent); tshash (compat reproduction of a prior engine, zero transferable content); the TLC output/-tool/-dump compatibility layer (product surface, not a pattern); PlusCal translator (domain port, not Rust-shaped decision content).

## Dedup evidence (greps at the corpus, both vocabularies)

- R1: `deterministic.parallel|ordered.merge|identical results|sequential fallback|level.synchron|canonical order` — kernel_opt hits are the REDUCTION merge-order family (tree-attention-partial-share-tail-walk-ordered-merge, strided-interleave-split-ordered-merge-serial-reference, bit-exact-dispatch-fusion-boundary-emulation — bit-identical NUMERICS at merge boundaries, a different axis); rust_perf concurrency family (papaya-lockfree, mutex-to-atomic, bounded-channel-backpressure, channel-send-batching-unpark, dynamic-work-parallelism-ladder, sender-per-work-item-terminates-channel, cache-line-block-partitioned-lock, parallel-disjoint-pread) — zero owners of the traversal-canonical-merge + impure-fallback contract. R1 cites the kernel_opt family as kin (compose-not-merge: reductions own merge ORDER; R1 owns traversal STATE-ID canonicalization + impure detection).
- R2: `hash only|verify.*hash|full equality|cache soundness|direct.mapped` + the cache family (`batch-local-memoization-negative-cache-tombstone`, `prompt-cache-*`, `sort-key-cache-precompute-out-of-lock`, entries_38's hash-consed DNF memo over node pairs) — none owns the read-set-delta admission + full-re-comparison hit contract. Zero hits both vocabularies.
- R3: `splitmix|seeded rng|reproducible.*seed` — zero corpus owners (seeded LCGs appear only inside FIXTURE data generators, never as a rule).
- R4/R5: `intern` (only fxhashmap's hasher-provenance kin, different axis), `fingerprint` (zero), `0.*not computed` sentinel memo (zero).
- Workspace prior art: grep across `*/.research/` + `*/.plans/` — `everystate` zero hits; `TLA+` hits are the FV-culture line (katgpt-rs Research 292 neuro-symbolic FV gap, riir-ai 024, riir-chain 004 LatCal Lean guide, riir-refine Research 193 verus) — related CULTURE, no prior distill of this source or of TLA+ tooling.

## GOAT adjudication (the two-class split)

Strongest candidate R1: criterion 1 **fails for a DOMAIN reason** — the win metric is identical-results throughput on a canonical-order state-space traversal; the microbench validator cannot host an honest BFS-search fixture (a synthetic mini-search would measure the fixture, not the mechanism), so *no* rule from this class Pareto-benches → per-rule ANNOTATION (`NotBenchable-by-domain`, `bench_spec: None`, the dial9/136 class), never a demotion. Criteria 2–4 PASS: exact semantics (the fallback protocol is precisely specified — resume-from-exact-state, three-strike escalation), magnitude story (N-worker throughput on the search phase at byte-identical output; the honesty is the product), deterministic (that is the entire point). Grade on decision content × novelty × dedup clearance × yield → YES per the Batch-136/dial9 precedent.

## Lane intel (MEDIUM)

1. **TLA+ model checking = the dynamic-property complement to the workspace's Lean static-proof culture.** The .proofs/ instances prove static invariants (fixed-point bounds, monotonicity, replay-once); TLA+ model checking finds DYNAMIC counterexamples — liveness, fairness, deadlock, lost-update traces — on the same state machines. Named candidate surfaces (lane owners decide, never this verdict): riir-chain QuePaxa control-plane lanes (plan 071 — the deadline-expiry timeout-tyranny instance is exactly a liveness property), quorum-commit determinism (Plan 008), replay protection (Issue 025 T11), slashing monotonicity; the LatCal fixed-point round-trip as a Safety invariant. everystate is the practical adoption candidate: one native binary, deterministic seeded simulation, TLC-compatible output (machine-checkable), MIT, `conform` = check a REAL-system log against the spec (maps onto chain replay/audit lanes). Candidate riir-chain issue — NOT filed from this session (the lean-svm/Kani precedent, 2026-11-26).
2. **Determinism-law reference design.** katgpt-rs Issue 940 pins synced f32 reductions to a pinned order + tie rule; everystate's `par.rs` is a complete reference implementation of the same contract one level up — "parallel results identical to sequential, state for state" for a whole SEARCH — cite-able as prior art for any future parallel replay/sync lane. No code movement.
3. NOT transferable: TLC output compatibility, PlusCal translator, WASM host layer, the conformance CLI plumbing (product surfaces of their binary).

## Product coverage

NONE/additive — the patterns live in std (`std::thread`, `mpsc`, atomics, `Cell`) + mimalloc; no tokio/rayon/bevy/serde family angle. The concurrency rules fire at std-threads consumers broadly (weak positive), no famous-lib family is seeded.

## Honest caveats + unread-at-verdict

- v0.4.3, fast-moving (changesets + weekly releases), solo maintainer — quotes re-verified at mine-time T0 per the standing discipline; the pin is load-bearing.
- The 1.1–4.6× league numbers are source-reported on their hardware vs Java TLC — provenance, never a bar; no re-bench owed by this verdict.
- Unread at verdict (re-read at mine time): `eval.rs`, `compile.rs`, `liveness.rs`, `stdlib.rs`, `community.rs`, `pprint.rs` bodies (~20k of the 32k lines; the read set was the mechanism files + ARCHITECTURE.md + headers of the rest). None of the ranked candidates cites an unread file.
- Yield estimate: **1–2 rules (R1 lead + R2 likely; R3–R5 decided face-or-drop at authoring) + 2–4 faces** after the ~50% coordinator falsification.

## Queue slot

Nominal **Batch 432**, plan **425** (`.plans/425_everystate_rust_perf_batch.md`, staged UNCLAIMED — fired on owner go or the next idle batch window; batch number re-derives at landing HEAD per the B417 precedent). T0 re-clones `.raw/everystate` at the pin above.

## Landing (Batch 432, Plan 425, 2026-11-30)

T0: re-cloned `.raw/everystate` at the pin; origin/main tip == pin `68d7036b405b` (UNMOVED). Every quoted span in the landed rule bodies byte-verified at the pin (41/41 in entries_111 + the 7 in the entries_51 face, comment-wrapped text joined with single spaces). T0b census over `eval.rs`/`compile.rs`/`liveness.rs`/`stdlib.rs`/`community.rs`: ONE new rule (`compile.rs` unit_run, the measured per-unit cache trial) + ONE new face (the `compile.rs` module-doc fast-path-is-pure fallback); `liveness.rs`/`community.rs` carry no perf decision content (TLC-port semantics); the `stdlib.rs` bag_merge few-against-many binary-search switch is the ambient galloping-merge idiom (DROP).

| # | candidate | landed as | slot | reason |
|---|---|---|---|---|
| R1 | parallel-results-identical-ordered-merge-impure-fallback | RULE (concurrency, LEAD) | entries_111 #1 | unowned: impure detection + exact-position sequential takeover + three-strike escalation + first-occurrence id canonicalization; kernel_opt gpu_04 collect-then-resolve-snapshot-batch surfaced at T1 as the owner of the frozen-snapshot two-phase half — credited in-rule compose-not-merge (the falsifier's fold-on-owner clause applied to that half only; the rest has no owner) |
| R2 | sound-cache-admission-read-set-delta | RULE (caching) | entries_111 #2 | falsifier NOT fired: the fixture separates the read-set axis from HashMap Eq (read-set-keyed > 4900/5000 hits vs 0 for a full-state map) |
| N1 | cache-pays-measured-per-unit-interleaved-trial | RULE (caching, T0b) | entries_111 #3 | kin entries_10 whole-round-in-situ-adoption-trial (one-shot adoption) — compose-not-merge; the online per-unit lifecycle is unowned |
| F1 | frozen-read-phase-single-writer-merge | FACE in R1 | — | as planned |
| R4 | intern-per-thread-front-cache | FACE in R1 | — | its load-bearing half is R1's impure law applied to id minting (workers never mint a global id); the front cache itself is the ambient thread-local-before-lock idiom |
| N2 | compile.rs fast path discarded + re-run on failure; effectful actions never compiled | FACE in R1 | — | the same purity law one layer down |
| F2 | 1 GB stack thread + stack-address guard | FACE on entries_51 recursive-input-walk-explicit-stack-indices-not-copies | — | the size-and-guard pole beside the flatten pole; conform.rs depth-256 cited as P1 there |
| R3 | portable-seeded-rng-no-os-randomness | DROP | — | owned: kernel_opt gpu_03 counter-derived-seed-stateless-noise already carries a splitmix64 face (Batch 418) |
| R5 | lazy-fingerprint-cache-zero-sentinel | DROP | — | ambient cached-hash-on-immutable-value idiom, no bounded fix-space |

Yield 3 rules + 4 faces (floor 1 + 2: MET). Fixtures `src/domains/rust_perf/corpus/fixtures/b432_perf_fixtures.rs` 12/12 standalone debug AND -O, zero warnings; the gate caught two arm defects (an XOR-keyed locator collision in R2's own fixture, and a budget arm whose entries shared a direct-mapped slot). Batch number: nominal 432 was first allocated by this verdict (48f723e1) and this is the first landing — it keeps 432; Plan 428 (open-daytona, also nominal 432) re-derives at its landing HEAD.

## Summary

**Verdict: YES B− corpus (rust_perf — concurrency + caching; nominal Batch 432) / lane-intel MEDIUM (TLA+-as-dynamic-FV for riir-chain's consensus lanes + the determinism-law reference design) / product-coverage NONE.** everystate is a disciplined, self-benchmarked Rust TLA+ model checker whose crown jewel for the corpus is `par.rs`'s deterministic-parallel-search contract (ordered merge + impure-op fallback + three-strike sequential escalation) — a concurrency law the corpus does not own — plus a sound-cache-admission caching law (`stepcache.rs`) and three C+ face-class laws. The tool itself is ALSO the named adoption candidate for the workspace's FV culture: TLA+ model checking covers the dynamic properties (liveness/fairness/deadlock) the Lean `.proofs/` static invariants do not, with `conform` checking real-system logs against specs — a riir-chain lane-owner call, not filed from this session.
