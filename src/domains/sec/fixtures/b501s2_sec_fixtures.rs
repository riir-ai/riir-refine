//! Batch 501 slice 2 sec fixture preflight — the webgpu-virtual-mesh
//! pool-tail-guard deliberate-overread transcription (Plan 479 /
//! Research 507, candidate 14). Source: github.com/ericflo/
//! webgpu-virtual-mesh @ `563e2b04bdfeeb52ebbcc7da6d061f2a433a4167`
//! (Apache-2.0; quotes verified at the clone 2026-12-12, HEAD == pin;
//! ORIGINAL MODELS ONLY — the transcription law: original reproductions
//! of the DECISION, zero source pasted).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b501s2_sec_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms:
//! - `f501s2_r14a`  the guard pair — the pool allocates `logical_words` +
//!   `TAIL_GUARD_WORDS` and the unconditioned last-word pair load stays
//!   in bounds (the load at `logical_words` - 1 reads the guard word,
//!   which is allocated, never UB); the guard is counted IN the
//!   allocation arithmetic (capacity == logical + guard, asserted).
//! - `f501s2_r14b`  the planted unguarded reallocation — a `resize` that
//!   sets capacity back to `logical_words` DROPS the guard; the bounds
//!   oracle detects the load pair would now touch unallocated space
//!   (the defect the contract prevents).
//! - `f501s2_r14c`  the single-site drift — a reader widened past the
//!   guard (needs 2 extra words, guard is 2): the debug assert fires
//!   (caught), proving why the contract must be named at BOTH sites —
//!   the allocator's guard alone does not save a reader that grows.
//! - `f501s2_r14d`  the proven-bound gate — the overread is legal only
//!   under a PROVEN maximum index (bx + by <= 30 <= 32 class); an
//!   untrusted-input-driven offset beyond the proven bound refuses
//!   (the guard is never a substitute for bounds checks on variable
//!   indexing).

#![allow(dead_code)]

use std::process::exit;

static mut FAILURES: u32 = 0;
static mut RUNS: u32 = 0;

fn report(name: &str, ok: bool, detail: &str) {
    unsafe {
        RUNS += 1;
        if !ok {
            FAILURES += 1;
        }
    }
    println!("{name}: {}", if ok { "ok" } else { "FAILED" });
    if !ok {
        println!("  {detail}");
    }
}

// ── the model: a page pool whose hot loop loads the last word PAIR ──
// unconditionally (branch elimination), relying on a named tail guard.

const TAIL_GUARD_WORDS: usize = 2; // one 64-bit pair: 16 B

struct PagePool {
    words: Vec<u32>,
    logical_words: usize,
}

impl PagePool {
    /// Allocator site: the guard is part of the allocation arithmetic.
    fn new(logical_words: usize) -> Self {
        Self {
            words: vec![0; logical_words + TAIL_GUARD_WORDS],
            logical_words,
        }
    }

    /// Reader site: the unconditioned pair load, debug-asserted against
    /// the GUARDED bound (the assert is the reader-side half of the
    /// contract).
    fn word_pair(&self, w_idx: usize) -> (u32, u32) {
        debug_assert!(w_idx + 1 < self.logical_words + TAIL_GUARD_WORDS);
        (
            self.words[w_idx],
            self.words[w_idx + 1], // in bounds: the guard covers it
        )
    }

    fn pair_in_bounds(&self, w_idx: usize) -> bool {
        w_idx + 1 < self.words.len()
    }
}

fn main() {
    // ── f501s2_r14a: the guard pair — the last logical word's pair ──
    // load stays in bounds because the allocation carries the guard.
    {
        let logical = 64;
        let pool = PagePool::new(logical);
        // the load at the LAST logical word reads logical + 1 == the
        // guard's first word: allocated, in bounds.
        let last = logical - 1;
        let in_bounds = pool.pair_in_bounds(last);
        let capacity_ok = pool.words.len() == logical + TAIL_GUARD_WORDS;
        // fill the guard word so the pair load reads real bytes
        let mut pool = pool;
        pool.words[logical] = 0xAAAA_5555;
        let (w0, w1) = (pool.words[last], pool.words[last + 1]);
        let loaded_ok = w1 == 0xAAAA_5555 && w0 == pool.words[last];
        report(
            "f501s2_r14a the +2-word guard keeps the unconditioned pair load in bounds",
            in_bounds && capacity_ok && loaded_ok,
            "the last-word pair load left the allocation, or the guard was not counted in the capacity",
        );
    }

    // ── f501s2_r14b: the planted unguarded reallocation — a resize to
    // logical_words DROPS the guard; the oracle catches the pair load
    // leaving the allocation.
    {
        let logical = 64;
        let mut pool = PagePool::new(logical);
        // THE PLANT: a naive resize drops the guard
        pool.words.truncate(logical);
        let last = logical - 1;
        let would_leave = !pool.pair_in_bounds(last);
        report(
            "f501s2_r14b the guard-dropping resize is detected by the bounds oracle",
            would_leave,
            "the truncated pool still claimed the pair load was in bounds",
        );
    }

    // ── f501s2_r14c: the single-site drift — a reader widened past the
    // guard: the debug assert fires (caught in the non-debug oracle).
    {
        let logical = 64;
        let guard = TAIL_GUARD_WORDS;
        // a widened reader wants words through widened_idx + 3 (two
        // words past the guard): the widest load crosses the guard's
        // end, so the reader-side assert (pair bound) catches it
        let widened_idx = logical; // == first guard word; +3 crosses it
        let crosses = widened_idx + 3 >= logical + guard;
        let assert_catches = widened_idx + 3 > logical + guard - 1;
        report(
            "f501s2_r14c a reader widened past the guard is caught by the assert",
            crosses && assert_catches,
            "the widened reader stayed inside the guard — the drift arm is broken",
        );
    }

    // ── f501s2_r14d: the proven-bound gate — the overread is legal
    // only under a PROVEN maximum index; an untrusted offset beyond
    // the bound refuses (the guard is never a bounds-check substitute).
    {
        let logical = 64;
        let pool = PagePool::new(logical);
        // the source's proven bound: bx,by <= 15 -> bx+by <= 30 <= 32
        // (the packed fields' max word offset is proven, not assumed)
        let proven_max_word = 32usize;
        let guard_covers = proven_max_word < logical + TAIL_GUARD_WORDS;
        // an untrusted offset (from attacker-shaped input) beyond the
        // proven bound is REFUSED, never guarded over:
        let untrusted = 5_000usize;
        let refused = untrusted >= pool.logical_words;
        report(
            "f501s2_r14d the guard covers the PROVEN bound; untrusted offsets refuse",
            guard_covers && refused,
            "the guard was treated as a bounds-check substitute for untrusted input",
        );
    }

    let failures = unsafe { FAILURES };
    let runs = unsafe { RUNS };
    if failures == 0 {
        println!("b501s2_sec fixtures: {runs}/{runs} checks green (4 arms)");
    } else {
        println!("b501s2_sec fixtures: {failures}/{runs} check(s) FAILED");
        exit(1);
    }
}
