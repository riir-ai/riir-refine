# 511 — pdiffley.dev tokio-vs-std-mutex blog distill

**Status:** RECORD — Batch 505 landed 2026-12-13 (zed-4e2f98ca@amo, amo idle lane; R1 = `entries_158` `std-mutex-default-in-async-compile-enforced-guard-scope`, the F1/F2 faces landed on entries_02/entries_83, rust_perf 622 → 623; fixtures b505_perf 17/17 standalone debug AND -O; all five verdict-gate conditions carried in-rule; the landing verdict round appended below). STATUS UPDATE 2026-12-13 (zed@m3, Batch 506): this note's follow-up-pool clause ("Alice Ryhl blocking-in-async + the tokio shared-state tutorial + mini-redis") was TITLE-LEVEL naming — Batch 506's T1 dedup proved the pool EXHAUSTED (ryhl.io mined at Research 180/Batch 153; the coop-yield blog = tokio.rs/blog/2020-04-preemption already cited; the tutorial consumed in entries_158's decision content; mini-redis the entries_06 canonical-instance cite). Correction of record: Research 512.
**Date:** 2026-12-13 (live-fetch re-verified same day)
**Session:** zed@m3, epoch 1797150k; verdict gate session `1e46263c-81b4-40e8-a7a3-ca3ecc10f262` round 1 **AGREE** (5 conditions folded at recording — see §Conditions).
**Queue slot:** nominal Batch 505 (re-derives at landing per the snapshot convention). Plan: `.plans/483_pdiffley_tokio_mutex_choice_batch.md` (plan-first, unclaimed).

## Source

`https://pdiffley.dev/blog/rust_tokio_vs_std_mutex` — "Rust Tokio Mutex vs Std Mutex: It's not about performance" (Peter Diffley, 2026-12-10). **POST-ONLY**: the URL is the pin (the dial9 / entries_125 precedent); there is no repo, no sha, no license line on the page — the house post-only law applies: short attributed quotes only, never pasted wholesale, corpus fixtures are ORIGINAL Rust reproductions.

The blog live-fetches clean (2026-12-13). Content verified: the mutex-choice argument, the 3ns/18ns microbenchmark, the sqlx client-map lock-over-await example, the current-thread `join!` deadlock, the `Send`/future desugar mechanics, the `await_holding_lock = "deny"` + `must_not_suspend` posture, and the refresh-JWKS request-coalescing example. Nothing unread — every section of the page was read at the verdict.

## The pinned claim (one sentence)

In async Rust, default to `std::sync::Mutex` for shared state NOT for the ~6x lower lock cost (3 ns vs 18 ns — the blog's own evidence the perf axis is negligible at handler scale) but because the std/parking_lot guard is `!Send` + lint-covered, so holding a lock across an `.await` is a compile/lint ERROR (`await_holding_lock = "deny"` on stable, `must_not_suspend` on nightly) instead of a silent concurrency-serializing hazard; `tokio::sync::Mutex` is correct only where holding across await is REQUIRED (request coalescing), and where neither mutex is right (long/IO-bound sections) the answer is an actor/channel or `spawn_blocking`.

## Verdict

**YES B− corpus (thin-yield caveat stated) / lane intel NONE / product coverage YES — extends the tokio family on the zero-owner lock-CHOICE axis / procedure YES (amend rust-developer §3).**

Route `rust_perf` (concurrency). The tempting-wrong domain is none — this is host-side async discipline, never kernel_opt; the tempting-wrong corpus-mate is `tokio-guard-across-await` (see Dedup).

### Dedup evidence (greps at HEAD 2026-12-13, 3+ vocabularies per axis)

| Vocabulary pair | Result |
|---|---|
| `tokio-guard-across-await` / `await_holding_lock` / `must_not_suspend` | `tokio-guard-across-await` EXISTS (entries_02) and owns the guard-LIFETIME axis — it cites the lint in its own notes. `await_holding_lock`/`must_not_suspend` appear ONLY in entries_02 + entries_08 notes. |
| `std::sync::Mutex` / `async mutex` / `mutex choice` / `std mutex` | Only incidental contention-rule hits: `papaya-lockfree`, `mutex-to-atomic`, `cache-line-block-partitioned-lock`, `partitioned-mut-slices-zero-sync`, `histogram-observe-atomic-cells-cas-sum` — all contention-elimination, NONE is a lock-TYPE-choice rule. Zero owner on the choice axis. |
| `singleflight` / coalescing vocabularies | `singleflight-identical-work-per-content-key` EXISTS (entries_83, Batch 368 kache). |
| `blocking-sleep-in-async` / worker-blocking vocabularies | EXISTS (entries_06). |

**Positive instances recorded as the gate working, never grade penalties:**
- **D1 (DROP as rule):** the blog's sqlx `client_map` example (guard held across the DB query, serializing every request) is a POSITIVE INSTANCE of `tokio-guard-across-await` — the fix shape is identical (fetch the client, drop the guard, then await). The blog even footnotes that an RwLock would fit better.
- **D2 (DROP):** the 3 ns / 18 ns microbenchmark — not a rule; it is R1's honest evidence that the choice axis is not a perf claim (folded into R1's notes).
- **D3 (DROP as rule):** the `must_not_suspend` nightly feature — lint-posture detail, folded into R1's notes + the procedure amend.

### Ranked candidates

| # | Candidate | Source section | Grade | Notes |
|---|---|---|---|---|
| R1 | `std-mutex-default-in-async-compile-enforced-guard-scope` (working id; final id at authoring) | "Std Mutex vs Tokio Mutex" + "Making the std mutex a bit better" | **B− decision content, suggestion-only NotBenchable-by-domain** | The lock-CHOICE axis (zero owner — the verdict's whole point). Two-regime: guard MUST span await (async mutex necessary — the coalescing case) vs guard NEVER spans await (std/parking_lot default — the hazard becomes a compile/lint error). Fix = type swap + the lock-call shape change (`lock().await` → `lock().unwrap()` std / `lock()` parking_lot; the poisoning trade-off recorded in-rule). DETECTOR (verdict condition 4): for a SCOPED guard, "the guard binding's scope contains no `.await` textually" is a sound parse-only predicate; guards moved/returned/stored in a struct → UNRESOLVED, abstain typed, never read as clean. Enforcement facts in-rule (condition 5): `await_holding_lock` is suspicious-group **warn-by-default** (the deny needs the `[lints.clippy]` table), it covers **std + parking_lot** guards only (verified against clippy docs 2026-12-13 — see Conditions #3), async-aware locks are outside it; the `!Send` compile error fires ONLY where a `Send` future is required (`tokio::spawn`, axum `Handler`) and is incidental, never the guarantee. The blog's own numbers (std 3 ns vs tokio 18 ns) carried as decision content proving the axis is NOT perf. UPSTREAM: n/a (blog decision content, no fix space). |
| F1 | FACE on `tokio-guard-across-await` (entries_02) | "What could go wrong" (single-thread deadlock) + "A quick peek under the hood" | count-neutral | The current_thread-runtime + `tokio::join!` deadlock mechanism: join! does not require `Send`, actix handlers do not require `Send`, so the guard-across-await compiles THERE and deadlocks at runtime (future_a parks holding the guard; future_b blocks the only worker; future_a has no thread to release). Also the mechanism note: async fn desugars to a future state machine; values alive across an await are stored IN the future; the `!Send` guard makes the whole future `!Send` — which is WHY the error appears at the distant spawn/Handler site, never at the await. Compose, never a new rule. |
| F2 | FACE on `singleflight-identical-work-per-content-key` (entries_83) | "Tokio's mutex is still useful!" (JWKS refresh) | count-neutral | The refresh-id coalescing variant: read the refresh id under the std lock → acquire the ASYNC lock → re-read the id under the std lock → early-return if it changed (someone else refreshed while we waited) → else fetch + update + bump the id. The id-marker REVALIDATION-AFTER-ACQUIRE arm of the singleflight genus (same shape as entries_83's follower-wakes-to-leader-result, with an id check replacing the result read). Compose, never a new rule. |
| D1 | sqlx client-map example | "What could go wrong" | DROP (positive instance) | See Dedup. |
| D2 | 3 ns / 18 ns microbench | "How slow is slow?" | DROP | See Dedup. |
| D3 | `must_not_suspend` nightly | "Making the std mutex a bit better" | DROP (annotation) | See Dedup. |

### Lane intel

**NONE.** No open workspace lane maps: no mutex-choice issue exists in any sibling `.issues/`, and the league is GPU-only (the guard-lifetime family has never had a lane). The fleet's tokio services (mmorpg-remake authority/relay fan-out, the reflex/instinct serve edges) are the named home population per the entries_125 precedent — no measured incident exists, so this ships as the named check, never a filing.

### Product coverage

**YES.** The tokio family (tokio-guard-across-await, adaptive-yield-consecutive-ready, blocking-sleep-in-async, tcp-nodelay, cross-thread-free-allocator-contention, bounded-channel-backpressure, batch-blocking-pool-segment, async-yield-point, singleflight-adjacent) gains its **lock-CHOICE** member — the decision every tokio consumer (axum/hyper/sqlx/reqwest users) makes first. Follow-up pool for the family (with the accumulation clause — pool sources read before the batch window fold into the same batch):
- Alice Ryhl, "Blocking in async Rust" (the tokio blog post + the 2024 talk) — the definitive blocking-in-async source.
- The tokio tutorial's shared-state chapter (the RwLock-vs-Mutex discussion; also the source of the reviewer's condition-2 point).
- mini-redis (the canonical worked tokio service).

**Procedure axis:** YES — amend-first. The standing home is `katgpt-rs/.agents/skills/rust-developer/SKILL.md` §3 Concurrency (currently two bullets: papaya, atomic ordering). The amend adds the mutex-choice convention + the 3-step deny procedure: (1) add `[lints.clippy] await_holding_lock = "deny"` to Cargo.toml (the lint is warn-by-default in the suspicious group — condition 5), (2) run `cargo clippy`, (3) scope each finding's guard so it drops before the await; the gate that fails = the clippy run exit-nonzero while any guard-across-await remains. Dedup vs standing skills checked: optimize-rust owns the rayon-Mutex CONTENTION axis and the papaya checklist — a different trigger (hot-loop contention vs async guard discipline), no overlap; rust-developer §3 had no mutex-choice bullet. The amend is committed in the same unit as the queue line, session id `1e46263c-81b4-40e8-a7a3-ca3ecc10f262` recorded beside the provenance.

## Conditions folded at recording (from the gate, round 1)

1. **"Guard usage unchanged" is wrong.** The type swap changes the call shape (`.lock().await` → `.lock().unwrap()` std / `.lock()` parking_lot) and introduces the poisoning question; R1's fix-space and notes carry the poisoning trade-off.
2. **The third case:** long critical sections / IO-bound shared resources (a DB connection behind a lock) are wrong under BOTH mutexes — std blocks the worker thread, async serializes everything; the answer is an actor/channel or `spawn_blocking`. R1 carries this as its anti-regime so "std is always the default" never overclaims (the tokio tutorial makes the same point).
3. **entries_02's note carried a factual error — CORRECTED at recording.** It said clippy's `await_holding_lock` "covers std sync guards only". Verified against the clippy lint docs (fetched 2026-12-13): the "Why is this bad?" section names `std::sync` **and `parking_lot`** as the non-async-aware mutex types the lint covers; only async-aware locks (tokio/async-lock) are outside it. The one-string correction landed in the same commit as this note; it STRENGTHENS R1 — parking_lot is equally compile/lint-enforced, so the rule's default posture names std OR parking_lot.
4. **Detector is decidable, not weak.** "Guard binding's scope contains no `.await` textually" is a sound parse-only predicate for scoped guards — shipped as R1's detector; moved/returned/stored guards are UNRESOLVED (typed abstain), never clean.
5. **Enforcement spelling.** `await_holding_lock` is warning-by-default (suspicious group) — the deny needs the `[lints.clippy]` table; the `!Send` error fires only where Send is required (spawn/Handler) and is incidental; the clippy lint is the guarantee, the Send bound the backup net.

## GOAT / bench posture

No benchable candidate: the win metric is enforcement correctness (a deadlock or serialization class the validator cannot host) — the NotBenchable-by-domain annotation class (dial9 / Batch 136 / entries_02 precedent). No GOAT cells owed; the corpus rule lands suggestion-only decision content with its context_notes carrying the regime conditions. Falsifier for R1 at authoring: a fixture where the async mutex is REQUIRED (coalescing) must NOT swap — the rule refusing the wrong fix is the correctness gate.

## Yield estimate

1 rule + 2 faces after ~50% coordinator falsification (stated thin; the YES carries on the zero-owner axis + product coverage, the client_rust B482 rationale).

## Honest caveats

- POST-ONLY source: no license on the page — short attributed quotes only; never paste blog text into fixtures.
- The blog's axum-specific compile error is framework-dependent (actix/join! dodge it) — the rule is scoped to the MECHANISM (Send bound + lint deny), never "axum will catch it".
- `must_not_suspend` is nightly-only and its/`await_holding_lock`'s known false-positive class is the explicit-`drop()` pattern (#6446) — the blog and clippy both recommend block-scoping over explicit drop; carried in R1's notes.
- The 3 ns/18 ns numbers are the author's laptop (unspecified silicon) — provenance, never bars; they are carried only as the honest "not perf" evidence.

## Queue slot

Nominal Batch 505; plan `.plans/483_pdiffley_tokio_mutex_choice_batch.md` carries the authoring tasks (dedup re-verification at landing HEAD, R1 entry + ORIGINAL fixture with the no-swap-required coalescing falsifier, the two count-neutral faces on their owners, standing gates + count web, research note → RECORD). Nothing claimed yet — the plan is UNCLAIMED at recording.

## Landing (Batch 505, 2026-12-13, zed-4e2f98ca@amo)

R1 landed as `entries_158` `std-mutex-default-in-async-compile-enforced-guard-scope` (concurrency, suggestion-only, `bench_spec: None`, NotBenchable-by-domain) with ALL five verdict-gate conditions in-rule: (1) the poisoning trade-off in the fix-space (std lock().unwrap() vs parking_lot infallible); (2) the third case as the anti-regime (long/IO-bound → actor/channel/spawn_blocking); (3) the detector spelled parse-only-textual with UNRESOLVED typed abstain for moved/returned/stored guards; (4) the enforcement facts in-rule (warn-by-default suspicious → deny needs `[lints.clippy]`; std+parking_lot coverage per the clippy docs verified 2026-12-13; the !Send error incidental, fires only where Send is required); (5) the blog's 3 ns/18 ns numbers carried as the honest not-perf evidence. F1 (deadlock mechanism: current_thread + join! + the Send/desugar distant-error note) on `tokio-guard-across-await` (entries_02); F2 (the refresh-id revalidation-after-acquire arm) on `singleflight-identical-work-per-content-key` (entries_83) — both count-neutral in-notes. Fixture `b505_perf_fixtures` f505_r1a (the detector decision table incl. the COALESCING FALSIFIER — the rule refusing the swap is the correctness gate) + f505_r1b (the enforcement matrix as data), ORIGINAL models, standalone debug AND -O 17/17. En-route: the fixture gate caught the guard-scope-vs-enclosing-block defect (the detector scans the GUARD's own scope, not the enclosing fn body — fixed pre-entry). During landing the notes line was converted from a raw-string form to the corpus's normal escaped-string form — the trigger was an unbalanced `Some(` paren in the authoring scaffold (rustc's "unclosed delimiter" was CORRECT; no compiler quirk exists — the false lexing-quirk record first written here was struck at the landing verdict r1, session `5a96143b`, and this sentence is the correction of record). Gates: rust_perf corpus 456/0, full default lib 4183/0, clippy `-D` clean on every touched surface (the ONE residual too_many_lines in entries_gpu_186 verified pre-existing under stash — the 511 commit's own disclosure), fmt clean, pins_manifest --write (rust_perf 622 → 623, total 2189 → 2190), count web one-landing (mod.rs header + tests chains ×7 + health_views ×2 + README + .docs/11_domains + AGENTS §Role). The rust-developer §3 procedure amend landed with the recording unit (katgpt-rs) — verified standing.
