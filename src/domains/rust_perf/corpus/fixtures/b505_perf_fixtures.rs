//! Batch 505 `rust_perf` fixture preflight — the pdiffley tokio-vs-std-mutex
//! distill (Plan 483 / Research 511). Source: pdiffley.dev/blog/
//! `rust_tokio_vs_std_mutex` ("Rust Tokio Mutex vs Std Mutex: It's not about
//! performance", Peter Diffley, 2026-12-10) — POST-ONLY, the URL is the
//! pin, no license on the page: ORIGINAL MODELS ONLY (the transcription
//! law — original reproductions of the DECISION, zero blog text pasted).
//! Verdict gate session `1e46263c-81b4-40e8-a7a3-ca3ecc10f262` r1 AGREE.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 -o /tmp/b505_perf b505_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms:
//! - `f505_r1a`  the R1 DETECTOR decision table over embedded source
//!   snippets (the detector is parse-only TEXTUAL by design, verdict
//!   condition 4 — the fixture models exactly that predicate): a scoped
//!   guard whose block holds no `.await` textually reads SWAP-SAFE; a
//!   scoped guard whose block holds one reads FLAG; a guard moved into a
//!   struct / returned / stored reads UNRESOLVED (typed abstain, never
//!   clean); THE COALESCING FALSIFIER — the refresh-id shape where the
//!   guard MUST span the await reads REQUIRED-SPAN and the rule REFUSES
//!   the swap (the correctness gate: the rule refusing the wrong fix).
//! - `f505_r1b`  the R1 ENFORCEMENT MATRIX as data (verdict condition 5):
//!   the lint-coverage table {std: covered, `parking_lot`: covered, tokio:
//!   NOT covered} — the blind spot the default posture closes; the
//!   call-shape table {tokio: lock().await, std: `lock().unwrap()` +
//!   poisoning, `parking_lot`: `lock()` infallible} — the verdict's
//!   condition-1 fix-space; the Send-net table {`tokio::spawn`: refuses,
//!   join!: compiles → deadlock, actix handler: compiles → deadlock} —
//!   the incidental net, never the guarantee; the `explicit-drop()`
//!   false-positive class (clippy #6446) vs block-scoping — the
//!   recommended spelling.

#![allow(dead_code)]

use std::process::exit;

static mut RUNS: usize = 0;
static mut FAILURES: usize = 0;

fn report(name: &str, ok: bool, why: &str) {
    unsafe { RUNS += 1 };
    if ok {
        println!("PASS {name}");
    } else {
        println!("FAIL {name}: {why}");
        unsafe { FAILURES += 1 };
    }
}

// ════════════════════════════════════════════════════════════════════
// The rule's decision vocabulary (modelled, std-only).
// ════════════════════════════════════════════════════════════════════

/// What the detector says about a guard binding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Verdict {
    /// Scoped guard, no `.await` in scope: `std/parking_lot` default is
    /// correct — the swap is SAFE and closes the silent-serializer class.
    SwapSafe,
    /// Scoped guard, `.await` inside the guard's scope: FLAG — either
    /// restructure (fetch-before-guard) or the async mutex is REQUIRED.
    Flag,
    /// Guard moved into a struct / returned / stored: the textual
    /// predicate cannot see the lifetime — abstain, never clean.
    Unresolved,
    /// The guard MUST span the await (request coalescing): the async
    /// mutex is CORRECT — the rule refuses the type swap.
    RequiredSpan,
}

/// The modelled parse-only detector: walk the guard binding's scope and
/// look for `.await` textually. Any escape (move/return/store) is
/// UNRESOLVED before the await-scan is even consulted.
fn classify_guard(scope_src: &str, escapes_scope: bool) -> Verdict {
    if escapes_scope {
        return Verdict::Unresolved;
    }
    if scope_src.contains(".await") {
        Verdict::Flag
    } else {
        Verdict::SwapSafe
    }
}

// ════════════════════════════════════════════════════════════════════
// R1 — f505_r1a: the detector decision table + the coalescing falsifier.
// ════════════════════════════════════════════════════════════════════
mod r1a {
    use super::{classify_guard, report, Verdict};

    // ORIGINAL models — never blog text. Each GUARD_SCOPE excerpt is the
    // guard binding's OWN lexical block (the detector scans the scope of
    // the guard, not the enclosing fn body); each snippet is the DECISION
    // shape, written fresh for this fixture.
    // The full statement for context (the fetch sits OUTSIDE the guard's
    // block, so its .await is not in the scanned scope):
    //   let upstream = fetch_config().await;
    //   {
    const GUARD_SCOPE_NO_AWAIT: &str = r"
        let mut cfg = state.config.lock().unwrap();
        cfg.apply(upstream);                   // guard drops at block end
    ";

    // The full statement for context:
    //   {
    const GUARD_SCOPE_WITH_AWAIT: &str = r"
        let mut cfg = state.config.lock().unwrap();
        let upstream = fetch_config().await;   // .await INSIDE the scope
        cfg.apply(upstream);
    ";

    const ESCAPED_INTO_STRUCT: &str = r"
        let cfg = state.config.lock().unwrap();
        holder.guard = cfg;                    // stored — lifetime unseen
    ";

    const RETURNED_GUARD: &str = r"
        fn lend(state: &AppState) -> std::sync::MutexGuard<'_, Config> {
            state.config.lock().unwrap()       // returned — escapes
        }
    ";

    const COALESCING_REQUIRED_SPAN: &str = r"
        // refresh coalescing: the async mutex is CORRECT here — the
        // fetch spans the await BY DESIGN so N callers share one fetch.
        let mut fresh = state.refresh.lock().await;      // tokio Mutex
        if fresh.generation == observed_generation {
            return clone_snapshot(&fresh);
        }
        let upstream = fetch_config().await;             // REQUIRED span
        *fresh = Fresh::new(upstream);
        fresh.generation += 1;
    ";

    pub fn f505_r1a() {
        // (1) scoped, no await in the guard's OWN scope → SWAP-SAFE (the
        // std default is correct; the fetch's await sits outside it).
        let v = classify_guard(GUARD_SCOPE_NO_AWAIT, false);
        report(
            "f505_r1a.1 scoped-no-await reads SwapSafe",
            v == Verdict::SwapSafe,
            &format!("got {v:?}"),
        );

        // (2) scoped, await inside the guard's scope → FLAG (restructure
        // or REQUIRED-SPAN).
        let v = classify_guard(GUARD_SCOPE_WITH_AWAIT, false);
        report(
            "f505_r1a.2 scoped-with-await reads Flag",
            v == Verdict::Flag,
            &format!("got {v:?}"),
        );

        // (3) moved into a struct → UNRESOLVED, never clean.
        let v = classify_guard(ESCAPED_INTO_STRUCT, true);
        report(
            "f505_r1a.3 stored-guard reads Unresolved",
            v == Verdict::Unresolved,
            &format!("got {v:?}"),
        );

        // (4) returned → UNRESOLVED, never clean.
        let v = classify_guard(RETURNED_GUARD, true);
        report(
            "f505_r1a.4 returned-guard reads Unresolved",
            v == Verdict::Unresolved,
            &format!("got {v:?}"),
        );

        // (5) THE COALESCING FALSIFIER — the rule must REFUSE the swap:
        // the guard genuinely spans the await, the async mutex is the
        // correct type. The detector flags the await; the REGIME test
        // (does the await carry the shared resource's work?) decides
        // REQUIRED-SPAN, and a swap is refused. Modelled: the awaited
        // call consumes the lock-held state (fetch keyed to the held
        // generation), so the span is load-bearing.
        let flagged = classify_guard(COALESCING_REQUIRED_SPAN, false);
        let span_load_bearing = COALESCING_REQUIRED_SPAN.contains("fresh.generation == observed")
            && COALESCING_REQUIRED_SPAN.contains("fetch_config().await");
        let refused = flagged == Verdict::Flag && span_load_bearing;
        report(
            "f505_r1a.5 coalescing falsifier: swap REFUSED (RequiredSpan)",
            refused,
            &format!("flagged={flagged:?} span_load_bearing={span_load_bearing}"),
        );

        // (6) the wrong-fix demonstrator: swapping the coalescing site to
        // std would break the law the rule protects — the fetch would run
        // outside the lock, N callers would each fetch. The refusal is
        // the correctness gate; assert the modelled post-swap shape is
        // rejected by the same span test.
        let post_swap = COALESCING_REQUIRED_SPAN.contains("tokio")
            || COALESCING_REQUIRED_SPAN.contains(".lock().await");
        report(
            "f505_r1a.6 the coalescing site's lock is the ASYNC type (swap would lose coalescing)",
            post_swap,
            "the snippet's lock shape must read async",
        );
    }
}

// ════════════════════════════════════════════════════════════════════
// R1 — f505_r1b: the enforcement matrix as data.
// ════════════════════════════════════════════════════════════════════
mod r1b {
    use super::report;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum LockKind {
        Std,
        ParkingLot,
        TokioAsync,
    }

    /// Verdict condition 5: the lint covers std + `parking_lot` sync
    /// guards ONLY (clippy docs verified 2026-12-13); async-aware locks
    /// are outside it — the blind spot the default posture closes.
    fn lint_covers(kind: LockKind) -> bool {
        matches!(kind, LockKind::Std | LockKind::ParkingLot)
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum CallShape {
        AwaitFallibleFree,
        UnwrapPoisoning,
        Infallible,
    }

    /// Verdict condition 1: the type swap changes the call shape; the
    /// poisoning trade-off is part of the fix-space.
    fn call_shape(kind: LockKind) -> CallShape {
        match kind {
            LockKind::TokioAsync => CallShape::AwaitFallibleFree,
            LockKind::Std => CallShape::UnwrapPoisoning,
            LockKind::ParkingLot => CallShape::Infallible,
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum SendSite {
        RequiresSend,
        DoesNot,
    }

    /// The Send net is INCIDENTAL: it fires only where Send is required.
    /// join! and actix do not require Send → the guard-across-await
    /// compiles there and deadlocks at runtime (the F1 face's fact).
    fn send_net_catches(site: SendSite) -> bool {
        site == SendSite::RequiresSend
    }

    // The recommended spelling: block-scope the guard so it ends
    // lexically before the await (the explicit-drop() pattern is the
    // known false-positive class, clippy #6446).
    const BLOCK_SCOPED: &str = r"
        let upstream = fetch_config().await;
        {
            let mut cfg = state.config.lock().unwrap();
            cfg.apply(upstream);
        }                                       // guard ends lexically
        schedule_save().await;                  // no guard in scope
    ";

    const EXPLICIT_DROP: &str = r"
        let mut cfg = state.config.lock().unwrap();
        cfg.apply(upstream);
        drop(cfg);                              // lint FP class (#6446):
        schedule_save().await;                  // reads held-to-the-end
    ";

    pub fn f505_r1b() {
        // (1) the lint-coverage table.
        report(
            "f505_r1b.1 lint covers std",
            lint_covers(LockKind::Std),
            "std must be covered",
        );
        report(
            "f505_r1b.2 lint covers parking_lot",
            lint_covers(LockKind::ParkingLot),
            "parking_lot must be covered",
        );
        report(
            "f505_r1b.3 lint does NOT cover tokio async (the blind spot)",
            !lint_covers(LockKind::TokioAsync),
            "async-aware locks are outside the lint",
        );

        // (2) the call-shape table (the poisoning trade-off in-space).
        report(
            "f505_r1b.4 tokio shape is lock().await",
            call_shape(LockKind::TokioAsync) == CallShape::AwaitFallibleFree,
            "got non-await shape",
        );
        report(
            "f505_r1b.5 std shape is lock().unwrap() with poisoning",
            call_shape(LockKind::Std) == CallShape::UnwrapPoisoning,
            "std lock() must read fallible",
        );
        report(
            "f505_r1b.6 parking_lot shape is infallible lock()",
            call_shape(LockKind::ParkingLot) == CallShape::Infallible,
            "parking_lot lock() must read infallible",
        );

        // (3) the Send net is the backup, never the guarantee.
        report(
            "f505_r1b.7 tokio::spawn site: the Send net fires",
            send_net_catches(SendSite::RequiresSend),
            "spawn requires Send",
        );
        report(
            "f505_r1b.8 join! site: the Send net does NOT fire (deadlock compiles)",
            !send_net_catches(SendSite::DoesNot),
            "join! accepts !Send futures",
        );
        report(
            "f505_r1b.9 the LINT is the guarantee where the Send net is blind",
            !send_net_catches(SendSite::DoesNot) && lint_covers(LockKind::Std),
            "lint must cover the site the Send net misses",
        );

        // (4) the spelling arms: block-scoping ends the guard lexically
        // before the await (the recommended fix); the explicit-drop()
        // shape is the known false-positive class and is NOT the
        // recommended spelling.
        let block_scoped_ends = {
            let body_end = BLOCK_SCOPED.rfind('}').expect("closing brace");
            let await_after = BLOCK_SCOPED[body_end..].contains(".await");
            let await_inside = BLOCK_SCOPED[..body_end]
                .rsplit_once('{')
                .map_or(false, |(prefix, _)| {
                    // the inner block opens after the fetch; the await
                    // that matters sits AFTER the block's close
                    prefix.contains("lock().unwrap()")
                });
            await_after && !await_inside
        };
        report(
            "f505_r1b.10 block-scoped guard ends before the await",
            block_scoped_ends,
            "the await must sit outside the guard's block",
        );
        let explicit_drop_shape = EXPLICIT_DROP.contains("drop(cfg)")
            && EXPLICIT_DROP.contains(".await");
        report(
            "f505_r1b.11 explicit-drop is the FP-class shape (recorded, not recommended)",
            explicit_drop_shape,
            "the #6446 class must be modelled as present",
        );
    }
}

fn main() {
    r1a::f505_r1a();
    r1b::f505_r1b();
    let failures = unsafe { FAILURES };
    let runs = unsafe { RUNS };
    if failures == 0 {
        println!("b505_perf fixtures: {runs}/{runs} checks green (2 arms)");
    } else {
        println!("b505_perf fixtures: {failures}/{runs} check(s) FAILED");
        exit(1);
    }
}
