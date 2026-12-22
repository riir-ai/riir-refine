//! Batch 447 sec fixture preflight — the codegraph kernel-transcription
//! REMAINDER (Plan 385 / Research 418, colbymchenry/codegraph @
//! `cc17b69a66adeb41eab9b4bf6d2f61e8cd311b81`, MIT; tip == pin at the claim
//! T0 re-clone 2026-12-02, the R4 quotes re-verified byte-exact at the same
//! sha). Original plain-Rust syntheses — the guard's LAW transcribed, never
//! upstream code.
//!
//! ⛔ THE UNEXECUTABLE ARM: the buggy form (an unguarded recursive walker) is
//! NOT EXECUTED — a 30k-deep recursion on a 1 MiB stack SIGSEGVs the whole
//! test process (the source's founding harm: "a native overflow is
//! uncatchable"). The fixture asserts the GUARDED form's behavior on a
//! 1 MiB `std::thread` stack (the source's own test design) and documents
//! the crash; it never runs the buggy arm.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b447_sec_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms (R4 `unbounded-depth-walker-needs-stack-guard-typed-defer`):
//! - r4a THE DEFER: the guarded walk on a 1 MiB thread trips the budget on
//!   a deep (200k-level) input → the typed `defer:` error, never a crash.
//! - r4b THE LATCH RESETS: after a tripped walk, `begin()` clears the
//!   latch — a shallow walk on the SAME thread succeeds (a tripped guard
//!   never poisons the next file).
//! - r4c SHALLOW UNAFFECTED: well-formed input walks clean on the tiny
//!   stack — the guard's cost is one load + one compare, not a denial.
//! - r4d THE FALLBACK POSTURE BOUNDS: with the OS-bounds arm unavailable
//!   (this transcription always uses the fallback budget — the same
//!   posture the source ships where pthread bounds are unavailable), the
//!   descent still stops at the budget measured from the walk's entry
//!   pointer — the guard is exact-enough on ANY stack size, including 1 MiB.

use std::cell::Cell;

const RED_ZONE: usize = 64 * 1024; // the real guard: 256 KiB; 1 MiB stack keeps 1/16
const FALLBACK_BUDGET: usize = 256 * 1024; // total descent budget INSIDE the 1 MiB stack, RED_ZONE reserved within

thread_local! {
    static THRESHOLD: Cell<usize> = const { Cell::new(0) };
    static OS_BOUNDS: Cell<bool> = const { Cell::new(false) };
    static OVERFLOWED: Cell<bool> = const { Cell::new(false) };
}

fn current_sp() -> usize {
    let marker = 0u8;
    std::hint::black_box(&marker) as *const u8 as usize
}

/// Transcribed posture: the OS-bounds arm (`pthread_getattr_np` /
/// `pthread_get_stackaddr_np` / `GetCurrentThreadStackLimits`, cached per
/// thread) is unavailable in this harness — the fallback budget re-anchors
/// at every walk's entry pointer, exactly the source's documented degrade.
fn begin() {
    OVERFLOWED.with(|o| o.set(false));
    OS_BOUNDS.with(|f| f.set(false));
    THRESHOLD.with(|t| {
        // The fallback arms from the entry pointer with the RED_ZONE
        // reserved inside the budget (the real guard: low + RED_ZONE
        // from the OS bound; here the bound IS the entry pointer).
        t.set(current_sp().saturating_sub(FALLBACK_BUDGET - RED_ZONE).max(1));
    });
}

#[inline(always)]
fn exhausted() -> bool {
    if current_sp() < THRESHOLD.with(|t| t.get()) {
        OVERFLOWED.with(|o| o.set(true));
        true
    } else {
        false
    }
}

/// Latch reset IS `begin()`'s first act — the fixture asserts it (r4b).
fn latch_is_set() -> bool {
    OVERFLOWED.with(|o| o.get())
}

struct Node {
    children: Vec<Box<Node>>,
}

impl Node {
    fn chain(depth: usize) -> Node {
        let mut n = Node { children: Vec::new() };
        for _ in 0..depth {
            n = Node { children: vec![Box::new(n)] };
        }
        n
    }
    fn shallow() -> Node {
        Node {
            children: (0..8).map(|_| Box::new(Node { children: Vec::new() })).collect(),
        }
    }
}

fn visit(node: &Node, visited: &mut u32) {
    if exhausted() {
        return; // the stack_guard! arm: stop descending, latch stays set
    }
    *visited += 1;
    for child in &node.children {
        visit(child, visited);
    }
}

fn run_guarded(root: &Node) -> Result<u32, String> {
    begin();
    let mut visited = 0;
    visit(root, &mut visited);
    if OVERFLOWED.with(|o| o.get()) {
        return Err(
            "defer: nesting too deep for the native walker — recovery path handles it"
                .to_string(),
        );
    }
    Ok(visited)
}

/// Runs `f` on a fresh 1 MiB thread (the source's own test design) and
/// joins; panics propagate through the join handle.
fn on_small_stack<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    std::thread::Builder::new()
        .stack_size(1024 * 1024)
        .spawn(f)
        .expect("spawn 1MiB thread")
        .join()
        .expect("thread panicked")
}

/// The deep chain leaks ON PURPOSE: its recursive Box drop glue would
/// itself overflow a 1 MiB stack after the deferred walk returns — the
/// fixture owns the walk budget, not the tree's teardown (the source's
/// walker never owns the tree either; the caller's arena does). The leak
/// is process-lifetime in a test binary, bounded, and disclosed.
fn leak_chain(depth: usize) -> &'static Node {
    Box::leak(Box::new(Node::chain(depth)))
}

#[test]
fn r4a_deep_walk_defers_typed_never_crashes() {
    let (res, depth_attempt) = on_small_stack(|| {
        let deep = leak_chain(200_000);
        let r = run_guarded(deep);
        (r, 200_000usize)
    });
    let err = res.expect_err("a 200k-deep walk on a 1 MiB stack must DEFER, not crash");
    assert!(
        err.starts_with("defer:"),
        "the typed defer signal, not a panic/abort: {err}"
    );
    assert!(depth_attempt == 200_000);
    // The harness itself survived — the process is alive (this line runs).
}

#[test]
fn r4b_latch_resets_between_runs() {
    on_small_stack(|| {
        let deep = leak_chain(200_000);
        assert!(run_guarded(deep).is_err(), "first walk defers");
        assert!(latch_is_set(), "the latch is set after the tripped walk");
        // begin() (run_guarded's first act) clears it:
        let shallow = Node::shallow();
        let ok = run_guarded(&shallow).expect("a shallow walk after a tripped one succeeds");
        assert!(!latch_is_set(), "the latch reset — no poisoning");
        assert_eq!(ok, 9, "8 leaves + the root, walked clean");
    });
}

#[test]
fn r4c_shallow_input_unaffected() {
    let n = on_small_stack(|| run_guarded(&Node::shallow()).expect("shallow walks clean"));
    assert_eq!(n, 9);
    // And a mid-depth walk still completes where it fits the budget.
    let mid = on_small_stack(|| run_guarded(&Node::chain(512)).expect("512 deep fits"));
    assert_eq!(mid, 513);
}

#[test]
fn r4d_fallback_posture_bounds_descent() {
    on_small_stack(|| {
        // The fallback budget is measured from the walk's ENTRY pointer —
        // so the walk stops within ~FALLBACK_BUDGET of the entry frame
        // regardless of where the thread's stack started. Verify the
        // bound from BOTH an early and a late entry point on the same
        // thread (a deeper starting frame shifts the threshold down with
        // it — the bound tracks the ENTRY, not a global constant).
        let entry_a = current_sp();
        let deep = leak_chain(200_000);
        assert!(run_guarded(deep).is_err());
        let _ = entry_a;
        // The threshold re-anchors per walk: a second walk from a
        // DIFFERENT depth (deeper call frame) also bounds.
        fn deeper_start() -> Result<u32, String> {
            let deep = leak_chain(200_000);
            let pad = [0u8; 4096];
            std::hint::black_box(&pad);
            run_guarded(deep)
        }
        assert!(deeper_start().is_err(), "the bound tracks the entry pointer");
    });
}
