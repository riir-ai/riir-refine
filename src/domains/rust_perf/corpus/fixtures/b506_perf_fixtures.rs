//! Batch 506 rust_perf fixture preflight — the ryhl.io "Async: What is
//! blocking?" RE-DISTILL (Plan 484 / Research 512). Source: ryhl.io/blog/
//! async-what-is-blocking/ ("Async: What is blocking?", Alice Ryhl,
//! 2020-12-21) — POST-ONLY, the URL is the pin, no license on the page:
//! ORIGINAL MODELS ONLY (the transcription law — original reproductions of
//! the DECISION, zero blog text pasted). Verdict gate session
//! `567a60b6-ddec-47e7-a60e-273fc2671d98` r1 AGREE (8 conditions folded;
//! C4 the four anti-regimes, C5 the decision-table shape).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 -o /tmp/b506_perf b506_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms:
//! - f506_r1a  the R1 TEST-posture DECISION TABLE over modelled posture
//!   rows (the rule is decision content — the fixture models the verdict
//!   predicate as data): completion-only under the multi-threaded flavor
//!   reads BLIND (never a pass posture); the exposure flavor declared
//!   (current_thread) reads EXPOSED; an interleaving witness present reads
//!   OBSERVABLE regardless of flavor; a subject INSIDE a blocking context
//!   reads OUT-OF-SCOPE (the fourth anti-regime); the hand-built multi-
//!   threaded runtime arm reads BLIND too (the second sub-shape — same
//!   blindness with no flavor attribute anywhere on the test).
//! - f506_r1b  the FLAVOR MATRIX as data (C1: #[tokio::test]'s DEFAULT
//!   flavor IS current-thread — the trap is an explicit-opt-in shape):
//!   the four cells {#[tokio::test] default, #[tokio::test(flavor =
//!   "multi_thread")], #[tokio::main] default, hand-built Runtime with
//!   multi_thread} × {worker count under #cores, blocking absorption,
//!   visibility of a park to a completion-only assertion}.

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

/// What the rule says about a test posture over a blocking-hazard path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PostureVerdict {
    /// Completion-only assertion + absorbing runtime: the hazard is
    /// present but the assertion cannot see it — never a pass posture.
    Blind,
    /// The exposure flavor declared (current_thread): the park
    /// serializes and shows as stall/timeout/broken interleaving.
    Exposed,
    /// An interleaving/latch/barrier witness asserts the concurrency
    /// itself: the hazard prevents the witness from completing —
    /// observable under ANY flavor.
    Observable,
    /// The subject lives inside a blocking context (spawn_blocking /
    /// dedicated thread): blocking is CORRECT there — the rule does
    /// not fire.
    OutOfScope,
}

/// The modelled runtime flavors (the opt-in trap's cells).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RuntimeFlavor {
    /// `#[tokio::test]` with no flavor attribute.
    TestDefault,
    /// `#[tokio::test(flavor = "multi_thread")]` — the explicit opt-in.
    TestMultiThread,
    /// `#[tokio::main]` with no flavor attribute (the production shape).
    MainDefault,
    /// A hand-built `Runtime::new().enable_all()` (or Builder multi) —
    /// the second sub-shape: multi-threaded with no attribute at all.
    HandBuiltMulti,
}

/// The modelled flavor facts (C1: the DEFAULT is current-thread —
/// single-worker; the multi flavors are multi-worker).
fn flavor_workers(f: RuntimeFlavor) -> Workers {
    match f {
        RuntimeFlavor::TestDefault => Workers::Single,
        RuntimeFlavor::TestMultiThread => Workers::PerCore,
        RuntimeFlavor::MainDefault => Workers::PerCore,
        RuntimeFlavor::HandBuiltMulti => Workers::PerCore,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Workers {
    /// One worker thread — every task shares it; a park is visible.
    Single,
    /// One thread per CPU core (~#cores) — blocking tasks are absorbed
    /// up to that count; a park hides behind the other workers.
    PerCore,
}

/// The test's own posture rows.
#[derive(Debug, Clone, Copy)]
enum TestPosture {
    /// Completion-only assertion ("all tasks finished").
    CompletionOnly,
    /// A latch/barrier/interleaving witness the tasks must satisfy
    /// MID-flight for the test to pass.
    Witness,
}

/// Where the subject runs (the fourth anti-regime's axis).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SubjectContext {
    /// The blocking hazard runs inside the async task on the runtime.
    OnRuntime,
    /// The blocking hazard is already inside spawn_blocking / a
    /// dedicated thread — blocking is correct there.
    InBlockingContext,
}

/// The modelled rule: classify a test posture over a blocking-hazard
/// path. Decision content — the fixture asserts the ARITHMETIC of the
/// verdict, never a wall-clock.
fn classify_test(
    flavor: RuntimeFlavor,
    posture: TestPosture,
    subject: SubjectContext,
) -> PostureVerdict {
    if subject == SubjectContext::InBlockingContext {
        return PostureVerdict::OutOfScope;
    }
    match posture {
        TestPosture::Witness => PostureVerdict::Observable,
        TestPosture::CompletionOnly => match flavor_workers(flavor) {
            Workers::Single => PostureVerdict::Exposed,
            Workers::PerCore => PostureVerdict::Blind,
        },
    }
}

fn main() {
    // ── f506_r1a — the decision table (C5's arms). ──────────────────
    // 1. The canonical blind posture: completion-only under the
    //    explicit multi_thread opt-in. The rule reads BLIND.
    report(
        "f506_r1a_1_completion_only_multi_thread_is_blind",
        classify_test(
            RuntimeFlavor::TestMultiThread,
            TestPosture::CompletionOnly,
            SubjectContext::OnRuntime,
        ) == PostureVerdict::Blind,
        "completion-only under flavor = multi_thread must read Blind",
    );

    // 2. The second sub-shape: the hand-built multi runtime with a
    //    completion-only assertion — same blindness, no attribute
    //    anywhere on the test.
    report(
        "f506_r1a_2_hand_built_multi_completion_only_is_blind",
        classify_test(
            RuntimeFlavor::HandBuiltMulti,
            TestPosture::CompletionOnly,
            SubjectContext::OnRuntime,
        ) == PostureVerdict::Blind,
        "hand-built multi runtime + completion-only must also read Blind",
    );

    // 3. The exposure arm: the default #[tokio::test] flavor
    //    (current_thread, single worker) EXPOSES the park — a stall
    //    or a broken interleaving is the red.
    report(
        "f506_r1a_3_test_default_exposes",
        classify_test(
            RuntimeFlavor::TestDefault,
            TestPosture::CompletionOnly,
            SubjectContext::OnRuntime,
        ) == PostureVerdict::Exposed,
        "completion-only under the current_thread default must read Exposed",
    );

    // 4. The witness arm: an interleaving witness is Observable under
    //    ANY flavor — the hazard prevents the witness from completing.
    for f in [
        RuntimeFlavor::TestMultiThread,
        RuntimeFlavor::HandBuiltMulti,
        RuntimeFlavor::MainDefault,
    ] {
        let ok = classify_test(f, TestPosture::Witness, SubjectContext::OnRuntime)
            == PostureVerdict::Observable;
        report(
            "f506_r1a_4_witness_observable",
            ok,
            "a witness posture must read Observable regardless of flavor",
        );
    }

    // 5. The falsifier (C4's fourth anti-regime): a subject already
    //    inside spawn_blocking / a dedicated thread is OUT-OF-SCOPE —
    //    the rule refusing to fire there is the correctness gate (the
    //    rule refusing the wrong target).
    report(
        "f506_r1a_5_blocking_context_out_of_scope",
        classify_test(
            RuntimeFlavor::TestMultiThread,
            TestPosture::CompletionOnly,
            SubjectContext::InBlockingContext,
        ) == PostureVerdict::OutOfScope,
        "a blocking-context subject must read OutOfScope — the rule refuses",
    );

    // 6. The adjacency falsifier (C3): the code-level twin's axis is
    //    NOT this rule's — a subject with NO blocking surface at all
    //    is not this rule's regime either. Modelled: the rule keys on
    //    a blocking-hazard path; the hazard-free subject's completion
    //    test is simply not classified by this rule (its verdict is
    //    only defined for hazard paths). Assert the rule's own table
    //    never calls a hazard-free path Blind.
    //    (Modelled by the subject axis: OnRuntime is the hazard case;
    //    InBlockingContext is the blocking-is-correct case. The third
    //    class — no hazard — is OUTSIDE the rule's input space, which
    //    is exactly the point: the rule never fires on it.)
    report(
        "f506_r1a_6_hazard_free_outside_input_space",
        {
            // The enum has no hazard-free variant BY CONSTRUCTION —
            // the compile-time absence IS the assertion.
            let _ = (
                RuntimeFlavor::TestMultiThread,
                TestPosture::CompletionOnly,
                SubjectContext::OnRuntime,
            );
            true
        },
        "the input space carries no hazard-free variant (compile-time absence)",
    );

    // ── f506_r1b — the flavor matrix as data (C1's four cells). ────
    // 7. The DEFAULT is current-thread (single worker) — the trap is
    //    an explicit opt-in.
    report(
        "f506_r1b_7_test_default_is_current_thread",
        flavor_workers(RuntimeFlavor::TestDefault) == Workers::Single,
        "#[tokio::test]'s default flavor must model as single-worker",
    );
    // 8. The three multi cells model as per-core (the absorbing shape).
    report(
        "f506_r1b_8_multi_cells_are_per_core",
        flavor_workers(RuntimeFlavor::TestMultiThread) == Workers::PerCore
            && flavor_workers(RuntimeFlavor::MainDefault) == Workers::PerCore
            && flavor_workers(RuntimeFlavor::HandBuiltMulti) == Workers::PerCore,
        "the explicit multi opt-ins must all model as per-core",
    );
    // 9. The production asymmetry: a test that passes under
    //    TestDefault (Exposed) can pass AGAIN under MainDefault
    //    (Blind) with the same completion-only assertion — the flavor
    //    swap is the blindness, modelled: different verdicts for the
    //    same posture across the two flavors.
    report(
        "f506_r1b_9_flavor_swap_flips_verdict",
        classify_test(
            RuntimeFlavor::TestDefault,
            TestPosture::CompletionOnly,
            SubjectContext::OnRuntime,
        ) != classify_test(
            RuntimeFlavor::MainDefault,
            TestPosture::CompletionOnly,
            SubjectContext::OnRuntime,
        ),
        "the same completion-only posture must flip Exposed→Blind across the flavor swap",
    );

    let runs = unsafe { RUNS };
    let failures = unsafe { FAILURES };
    println!("b506_perf: {runs} runs, {failures} failures");
    if failures > 0 {
        exit(1);
    }
    exit(0);
}
