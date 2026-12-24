//! Batch 505 — the pdiffley tokio-vs-std-mutex `rust_perf` half (Plan 483 /
//! Research 511). ONE rule + TWO count-neutral faces on their OWNERS
//! (`entries_02` `tokio-guard-across-await` — the F1 deadlock-mechanism face;
//! `entries_83` `singleflight-identical-work-per-content-key` — the F2
//! refresh-id revalidation face; both appended in their own files). R1
//! `std-mutex-default-in-async-compile-enforced-guard-scope` (concurrency) —
//! the tokio family's lock-CHOICE member: default `std::sync::Mutex`
//! (or `parking_lot`) for shared async state so holding the guard across an
//! `.await` is a compile/lint ERROR (`await_holding_lock = "deny"` + the
//! incidental `!Send` bound) instead of a silent concurrency-serializing
//! hazard; `tokio::sync::Mutex` only where the guard MUST span the await
//! (request coalescing), and neither mutex where the section is long or
//! IO-bound (actor/channel or `spawn_blocking`).
//!
//! Source: `pdiffley.dev/blog/rust_tokio_vs_std_mutex` — "Rust Tokio Mutex
//! vs Std Mutex: It's not about performance" (Peter Diffley, 2026-12-10).
//! POST-ONLY: the URL is the pin (the dial9 / `entries_125` precedent); no
//! license on the page — short attributed quotes only, never pasted
//! wholesale; ORIGINAL fixtures only (the transcription law). The blog
//! live-fetches clean (verified at the verdict 2026-12-13, every section
//! read). Verdict gate session `1e46263c-81b4-40e8-a7a3-ca3ecc10f262`
//! round 1 AGREE (5 conditions folded at recording, all carried in-rule).
//!
//! Fixture: `fixtures/b505_perf_fixtures.rs` (standalone debug AND -O).

#![allow(dead_code)]

use crate::domains::rust_perf::PerfRule;

/// B505.
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn b505_rules() -> Vec<PerfRule> {
    vec![
        // ── R1 — the lock-CHOICE axis (zero owner at dedup; the verdict's
        // whole point). Compose, never merge, with tokio-guard-across-await
        // (entries_02): THAT owns the guard-LIFETIME axis (fix the AWAIT
        // shape when the type is already async or the guard does not need to
        // span); THIS owns the lock-TYPE-choice axis (swap the type when the
        // guard never needs to span). ────
        PerfRule {
            rule_id: "std-mutex-default-in-async-compile-enforced-guard-scope".to_string(),
            name: "async shared state → default std/parking_lot Mutex so lock-over-await is a compile/lint error; tokio::sync::Mutex only where the guard MUST span the await".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r#"// THE HAZARD POSTURE: a tokio::sync::Mutex picked by default for
// shared state. The async lock's guard is Send, so holding it across
// an .await compiles EVERYWHERE — including where it silently
// serializes every other requester for the whole await duration.
pub struct AppState {
    // chosen because "async context, async lock" felt natural
    config: tokio::sync::Mutex<Config>,
}

async fn reload(state: &AppState) {
    let mut cfg = state.config.lock().await;
    let upstream = fetch_config().await; // guard spans the await:
    cfg.apply(upstream);                 // every other locker waits
}                                        // for THIS fetch, serialized"#
                .to_string(),
            fixed_code: r#"// THE DEFAULT POSTURE: std::sync::Mutex (or parking_lot) for state
// whose guard never spans an await. The !Send guard + `await_holding_lock`
// turn a lock-over-await from a silent hazard into a compile/lint ERROR —
// the mistake is caught AT the mistake, not in production.
pub struct AppState {
    // std under the async runtime is fine for short, non-awaiting sections
    config: std::sync::Mutex<Config>,
}

async fn reload(state: &AppState) {
    // fetch OUTSIDE the lock — the guard's scope contains no .await
    let upstream = fetch_config().await;
    let mut cfg = state.config.lock().unwrap(); // std lock(): Result —
    cfg.apply(upstream); // poisoning is the trade-off (see notes); the
} // guard drops at scope end, before any await

// WHERE THE ASYNC MUTEX IS ACTUALLY RIGHT — the guard MUST span the
// await (request coalescing: exactly one caller fetches, the rest
// await the same refresh):
//   let mut fresh = state.refresh.lock().await;   // tokio::sync::Mutex —
//   if fresh.generation == observed_generation { return clone(&fresh); }
//   let upstream = fetch_config().await;          // the REQUIRED span
//   *fresh = Fresh::new(upstream);
// AND WHERE NEITHER MUTEX IS RIGHT — long or IO-bound sections (a DB
// connection behind a lock): std blocks the worker thread, async
// serializes everything — use an actor/channel or spawn_blocking."#
                .to_string(),
            context_notes: Some("GRADE: decision content, suggestion-only NotBenchable-by-domain — the win metric is ENFORCEMENT CORRECTNESS (a deadlock/serialization class no microbench hosts; the dial9/Batch-136 annotation class). The blog's own numbers (std 3 ns vs tokio 18 ns per lock, the author's unspecified laptop — provenance, never bars) are carried as the honest NOT-PERF evidence: the choice axis is explicitly not a perf claim. SOURCE: pdiffley.dev/blog/rust_tokio_vs_std_mutex, \"Rust Tokio Mutex vs Std Mutex: It's not about performance\" (Peter Diffley, 2026-12-10), POST-ONLY — the URL is the pin, no license on the page (short attributed quotes only; never pasted wholesale), live-fetch re-verified 2026-12-13 at the verdict. THE PINNED CLAIM (attributed): default to std::sync::Mutex for shared async state NOT for the ~6x lower lock cost but because the std/parking_lot guard is !Send + lint-covered, so holding a lock across an .await is a compile/lint error (await_holding_lock = \"deny\" on stable) instead of a silent concurrency-serializing hazard. THE TWO-REGIME + THE THIRD CASE (verdict condition 2, the anti-regime — \"std is always the default\" never overclaims): (a) guard NEVER spans await → std/parking_lot default — the hazard class becomes a compile/lint error; (b) guard MUST span await (request coalescing — the refresh-JWKS shape: read the generation under the sync lock, take the ASYNC lock, re-check the generation, fetch, update, bump) → tokio::sync::Mutex is CORRECT, the rule refuses the swap (the fixture's falsifier arm); (c) long critical sections / IO-bound shared resources (a DB connection behind a lock) are wrong under BOTH mutexes — std blocks the worker thread, async serializes everything — the answer is an actor/channel or spawn_blocking (the tokio tutorial's own shared-state chapter makes the same point). FIX-SPACE (verdict condition 1): the type swap changes the CALL SHAPE — tokio lock().await → std lock().unwrap() (the poisoning trade-off: std::sync::Mutex lock() returns Result, a panicked holder poisons; unwrap()/expect() or handle PoisonError deliberately — parking_lot's lock() is infallible, no poisoning, one fewer decision) + the guard re-scoped so it drops before the await. DETECTOR (verdict condition 4, decidable not weak): for a SCOPED guard, \"the guard binding's scope contains no .await textually\" is a sound parse-only predicate; guards moved into a struct / returned / stored are UNRESOLVED — abstain typed, never read as clean. ENFORCEMENT FACTS (verdict condition 5): clippy's await_holding_lock is suspicious-group WARN-BY-DEFAULT — the deny needs the [lints.clippy] table (`[lints.clippy] await_holding_lock = \"deny\"`); it covers std::sync AND parking_lot sync guards ONLY (verified vs the clippy lint docs 2026-12-13 — the Why-is-this-bad section names both; async-aware locks tokio/async-lock are outside it — exactly the blind spot this rule's default posture closes); the !Send compile error fires ONLY where a Send future is required (tokio::spawn, an axum Handler) and is the BACKUP NET, never the guarantee — tokio::join! and actix handlers do not require Send, so the guard-across-await compiles THERE and deadlocks at runtime (the F1 face on entries_02 tokio-guard-across-await carries the deadlock mechanism). FALSE-POSITIVE CLASS: the explicit-drop() pattern (clippy #6446) — drop the guard by hand then await reads as held-to-the-lint; the recommended spelling (the blog and clippy agree) is BLOCK-SCOPING the guard so it ends lexically before the await. must_not_suspend is nightly-only (D3 annotation, folded here). KINSHIP (compose-cites, never merge): tokio-guard-across-await (entries_02) owns the guard-LIFETIME axis — fix the AWAIT shape when the type is already async or the guard does not need to span (fetch-before-guard); THIS owns the lock-TYPE-choice axis — swap the TYPE when the guard never needs to span; a finding can need both halves in sequence (fetch-first, then type-swap the residual). blocking-sleep-in-async (entries_06) owns the worker-BLOCKING sibling; the third case (long/IO-bound) routes there (spawn_blocking/actor). The contention-elimination rules (papaya-lockfree, mutex-to-atomic, cache-line-block-partitioned-lock) own the HOT-PATH axis — different trigger, no overlap (the dedup greps: mutex choice / std-vs-tokio / tokio::sync::Mutex spelling / Send-guard enforcement — zero owner on the choice axis at HEAD 2026-12-13). REGIME: every tokio consumer's first shared-state decision (axum/hyper/sqlx/reqwest services — the entries_125 named-home posture; no measured incident in the fleet, so this ships as the named check, never a filing). ANTI-REGIMES: regime (b) — the guard genuinely must span (coalescing; the falsifier arm refuses); regime (c) — neither mutex fits, restructure instead of swapping; guard state that is itself async (a Mutex<Connection> where Connection::call is async — the type swap cannot make the span short; that is regime (c) in disguise). UPSTREAM: n/a — blog decision content, no fix space. Fixture b505_perf_fixtures f505_r1a (the detector's decision table: scoped-guard-no-await → SWAP-SAFE; scoped-guard-with-await → FLAG; moved/returned/stored → UNRESOLVED abstain, never clean; the coalescing falsifier → the rule REFUSES the swap) + f505_r1b (the enforcement matrix as data: the lint-coverage table {std: covered, parking_lot: covered, tokio: NOT covered}, the call-shape table {tokio: lock().await, std: lock().unwrap() poisoning, parking_lot: lock() infallible}, the Send-net table {tokio::spawn: error, join!: compiles → deadlock, actix handler: compiles → deadlock}, the explicit-drop false-positive arm vs block-scoping). Plan 483 / Research 511, verdict session 1e46263c-81b4-40e8-a7a3-ca3ecc10f262 r1 AGREE. Batch 505.".to_string()),
            // Not benchable: enforcement-correctness metric.
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
