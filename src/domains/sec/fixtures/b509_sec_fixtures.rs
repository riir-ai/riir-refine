//! Batch 509 sec fixture preflight — the ct scalar-mask + secure-zero
//! laws (Plan 489 / Research 517, the T6 sec pair). Source:
//! github.com/sortforge/ttsort @ `394c4b6902bc0845b470ab8f4ca02950bbbcd4fe`
//! (v0.1.0, MIT OR Apache-2.0; quotes byte-verified at the pin by the
//! batch lane; ORIGINAL MODELS ONLY — the transcription law: original
//! reproductions of the DECISION, zero source pasted).
//!
//! Compiled AND executed BEFORE entry (from `src/domains/sec/fixtures/`):
//! `rustc --edition 2021 -o /tmp/b509_sec_dbg b509_sec_fixtures.rs && /tmp/b509_sec_dbg`
//! and the optimized variant
//! `rustc --edition 2021 -C opt-level=3 -o /tmp/b509_sec_opt b509_sec_fixtures.rs && /tmp/b509_sec_opt`
//! (both exit 0, all PASS, zero warnings). THE TWO-POSTURE RUN IS ITSELF
//! THE LAW'S VERIFICATION DISCIPLINE (r1): a mask/scrub fixture exercised
//! at one posture proves nothing about the other — the source tests under
//! both GCC and Clang for the same reason (AGENTS.md :43).
//!
//! Arms (every arm's report name starts f509):
//! - `f509_r1a`  the twiddle/mask MODEL arm — the naive spellings
//!   (`0-(v>>63)`, `!!mark` as `u32::from(x != 0)`) and the
//!   black_box-folded forms produce IDENTICAL mask/transform values
//!   (exhaustive u8 mark sweep + i64/u64 boundary arms). THE HAZARD IS
//!   CODEGEN-LEVEL: this fixture pins the MODEL discipline — that the
//!   opaque fold preserves semantics — never which instruction the
//!   backend picks (a portable binary cannot assert its own lowering).
//!   The flip/norm forms' identity relies on the blocker's runtime zero
//!   value, exactly as the source's own flip/norm forms rely on their
//!   zero-initialized, never-written volatile globals (verified at the
//!   pin: no store to `ttsort_optblocker_{32,64}` anywhere in src/).
//! - `f509_r1b`  the fold-through arm — the source's `ct_lt_u64` circuit
//!   (ttsort_internal.h:124-130) transcribed with the opaque value
//!   folded through every intermediate and cancelled at the return,
//!   equal to the plain comparison over a boundary sweep (a==b, a==b±1,
//!   MSB-set operands, extremes) plus a deterministic 10k-pair sweep.
//! - `f509_r1c`  the verification-setup arm — the source's dudect lesson
//!   (AGENTS.md :44): the branchless class-initialization form
//!   (`rand() & mask`) and the branchy setup form (`cls ? rand() : 0`)
//!   produce the same class VALUES; the branchy form's artifact is a
//!   TIMING artifact (the source's measured false `|t| > 4.5` class) —
//!   documented here, never measured (no timing claim of ours).
//! - `f509_r2a`  the scrub arm — `fill(0)` + the `black_box` barrier
//!   zeroes and the bytes read back zero AFTER the barrier point; the
//!   plain-fill arm asserts against a `black_boxed` SNAPSHOT (defined
//!   behavior only — whether a release build deletes the dead stores
//!   is codegen, documented in the arm, never asserted either way).
//! - `f509_r2b`  the volatile-loop honesty arm — the `write_volatile`
//!   byte-loop model ALSO zeroes correctly at both postures
//!   (correctness was never in question); THIS arm's comment carries
//!   the source's ~20% large-array-sort regression figure as THEIR x86
//!   provenance (AGENTS.md :45) — documented, never timed here,
//!   re-measure before any claim.

#![allow(dead_code)]

use std::hint::black_box;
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

// ── the opt-blocker analogue: the source guards its masks with
// zero-initialized volatile globals (ttsort_internal.h:48-49, defined
// at ttsort_portable.c:8-9). The Rust model folds a runtime-opaque
// zero — semantics preserved, visibility destroyed.

#[inline]
fn opaque_u64() -> u64 {
    black_box(0u64)
}

#[inline]
fn opaque_u32() -> u32 {
    black_box(0u32)
}

// ── the NAIVE spellings (the source's measured pitfall forms,
// AGENTS.md :43 — `0 - (v >> 63)`, `-(int64_t)(a < b)`, `!!mark`).

fn naive_sign_mask_u64(u: u64) -> u64 {
    u.wrapping_shr(63).wrapping_neg() // 0 - (u >> 63)
}

fn naive_lt_mask_u64(a: u64, b: u64) -> u64 {
    u64::from(a < b).wrapping_neg() // -(i64)(a < b) as a mask
}

fn naive_norm_mark(mark: u8) -> u32 {
    u32::from(mark != 0) // !!mark
}

fn naive_flip(u: u64) -> u64 {
    u ^ (naive_sign_mask_u64(u) >> 1) // u ^ ((0 - (u>>63)) >> 1)
}

// ── the FOLDED forms (the law's fix vocabulary — the opaque value
// folded in; the flip/norm forms follow the source's own shapes,
// ttsort_internal.h:163-166 and :119-122, whose identity relies on
// the blocker's zero value exactly as the source's does).

fn folded_norm_mark(mark: u8) -> u32 {
    let v = u32::from(mark);
    let ob = opaque_u32();
    (((v | (0u32.wrapping_sub(v))) >> 31) & 1) ^ (ob & 1)
}

fn folded_flip(u: u64) -> u64 {
    let ob = opaque_u64();
    let mask = (0u64.wrapping_sub(u >> 63)) ^ ob;
    u ^ (mask >> 1)
}

// ── the fold-through circuit (the strong form): the source's
// ct_lt_u64 verbatim in Rust shape — the opaque value rides every
// intermediate and is cancelled at the return.

fn ct_lt_bit(a: u64, b: u64) -> u64 {
    let ob = opaque_u64();
    let aa = a ^ ob;
    let d = aa.wrapping_sub(b);
    let hi = (!aa & b) | (!(aa ^ b) & (d ^ ob));
    ((hi ^ ob) >> 63) & 1
}

// ── the scrub forms (r2): the fixed shape is the source's
// ttsort_secure_zero — memset-family write + compiler barrier
// (ttsort_internal.h:51-61); the plain fill is the DSE class; the
// volatile byte loop is the source's MSVC fallback (:57-59), correct
// but the shape their :45 pitfall line prices.

fn scrub_fixed(buf: &mut [u8]) {
    if buf.is_empty() {
        return; // the source's null/empty guard (:52)
    }
    buf.fill(0); // the memset-family write
    let _ = black_box(buf.as_ptr()); // the barrier: the pointer consumed
    // as an opaque operand after the stores — DSE can no longer prove
    // them dead (the analogue of
    // `__asm__ volatile("" : : "r"(ptr) : "memory")`).
}

fn scrub_plain(buf: &mut [u8]) {
    // THE DSE CLASS: a bare fill with no barrier. When nothing reads
    // the buffer afterward a release build MAY delete these stores
    // entirely — that is a codegen fact, DOCUMENTED here, never
    // asserted either way (the arm's assert reads the buffer back
    // through forced observation points, so it relies only on defined
    // behavior, never on the deletion happening or not happening).
    for b in buf.iter_mut() {
        *b = 0;
    }
}

fn scrub_volatile_loop(buf: &mut [u8]) {
    // THE PROVENANCE ARM: correct and DSE-proof by construction (every
    // store is volatile), and the shape the source's own pitfall line
    // prices — AGENTS.md :45 verbatim: "Byte-by-byte volatile loops
    // regress large-array sorts (~20%)." That ~20% is THEIR x86
    // measurement, carried as source provenance, never claimed as ours;
    // re-measure before any claim. This arm asserts correctness only.
    let p = buf.as_mut_ptr();
    for i in 0..buf.len() {
        unsafe {
            p.add(i).write_volatile(0u8);
        }
    }
}

// ── the dudect setup models (r1c): the source's second pitfall
// (AGENTS.md :44) — a verification harness whose input setup branches
// on the classified datum measures its own artifact.

fn setup_branchy(cls: bool, rand: u64) -> u64 {
    // the artifact-creating shape (`cls ? rand() : 0`): the data-
    // dependent branch can split into memset-vs-loop and create FALSE
    // timing artifacts — the source's measured false `|t| > 4.5` class.
    // A TIMING artifact — documented, never measured here.
    if cls { rand } else { 0 }
}

fn setup_branchless(cls: bool, rand: u64) -> u64 {
    // the source's remedy (`rand() & mask`): same values, branchless.
    let m = u64::from(cls).wrapping_neg();
    rand & m
}

// ── a tiny deterministic generator for the r1b sweep (std-only).

struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0
    }
}

fn main() {
    // ── f509_r1a: the twiddle/mask MODEL arm — the naive spellings and
    // the black_box-folded forms produce IDENTICAL values. The hazard is
    // codegen-level (which lowering the backend picks under -O2/-O3 is a
    // compiler fact); this arm pins the MODEL discipline only — a
    // portable binary cannot assert its own lowering, and the arm does
    // not try.
    {
        // exhaustive u8 mark sweep (the norm-mark form)
        let norm_ok = (0..=u8::MAX).all(|m| naive_norm_mark(m) == folded_norm_mark(m));
        // i64/u64 boundary arms (the sign-mask + flip forms)
        let bounds = [
            0u64,
            1,
            (1u64 << 63) - 1,
            1u64 << 63,
            1u64 << 63 | 1,
            u64::MAX - 1,
            u64::MAX,
        ];
        let flip_ok = bounds.iter().all(|&u| naive_flip(u) == folded_flip(u));
        let sign_ok = bounds.iter().all(|&u| {
            naive_sign_mask_u64(u) == {
                let ob = opaque_u64();
                let mask = (0u64.wrapping_sub(u >> 63)) ^ ob;
                mask ^ ob
            }
        });
        report(
            "f509_r1a naive vs black_box-folded mask forms: identical values (256-mark sweep + boundaries)",
            norm_ok && flip_ok && sign_ok,
            "the opaque fold changed a mask value (the model is broken)",
        );
    }

    // ── f509_r1b: the fold-through arm — the source's ct_lt circuit
    // equals the plain comparison over boundaries + a deterministic
    // 10k-pair sweep.
    {
        let pairs = [
            (0u64, 0u64),
            (0, 1),
            (1, 0),
            (1, 1),
            (u64::MAX, u64::MAX),
            (u64::MAX, u64::MAX - 1),
            (u64::MAX - 1, u64::MAX),
            (u64::MAX, 0),
            (0, u64::MAX),
            (1u64 << 63, (1u64 << 63) - 1),
            ((1u64 << 63) - 1, 1u64 << 63),
            (1u64 << 63, 0),
            (0, 1u64 << 63),
        ];
        let bounds_ok = pairs
            .iter()
            .all(|&(a, b)| ct_lt_bit(a, b) == u64::from(a < b));
        let mut rng = Lcg(0x509_5EED_C0DE_F00Du64);
        let sweep_ok = (0..10_000).all(|_| {
            let a = rng.next();
            let b = rng.next();
            ct_lt_bit(a, b) == u64::from(a < b)
        });
        // the broadcast form (the `-(i64)(a<b)` mask spelling) too
        let mask_ok = pairs
            .iter()
            .all(|&(a, b)| ct_lt_bit(a, b).wrapping_neg() == naive_lt_mask_u64(a, b));
        report(
            "f509_r1b the opaque fold-through ct_lt circuit equals the plain comparison (13 boundaries + 10k pairs)",
            bounds_ok && sweep_ok && mask_ok,
            "the folded circuit diverged from the plain comparison",
        );
    }

    // ── f509_r1c: the verification-setup arm — branchless vs branchy
    // dudect class setup produce the same VALUES; the branchy form's
    // defect is a TIMING artifact (the source's false `|t| > 4.5`
    // class), documented in the models above, never measured here.
    {
        let rands = [0u64, 1, 0xDEAD_BEEF, u64::MAX, 0xA5A5_A5A5_5A5A_5A5Au64];
        let mut same = true;
        for &cls in &[false, true] {
            for &r in &rands {
                if setup_branchy(cls, r) != setup_branchless(cls, r) {
                    same = false;
                }
            }
        }
        report(
            "f509_r1c branchless class setup == branchy setup on values; the branchy artifact is timing-only (documented)",
            same,
            "the two setup forms disagreed on values (the model is broken)",
        );
    }

    // ── f509_r2a: the scrub arm — fill(0) + the black_box barrier
    // zeroes and reads back zero AFTER the barrier point; the plain-fill
    // twin asserts the same defined behavior (a black_boxed snapshot
    // before, a forced observation after) — never relying on the
    // compiler deleting or keeping its stores.
    {
        let mut key = vec![0xABu8; 64];
        let _pre = black_box(key.as_ptr()); // the secret existed
        scrub_fixed(&mut key);
        let _post = black_box(key.as_ptr()); // the observation point
        let fixed_zeroed = key.iter().all(|&b| b == 0);

        let mut plain = vec![0xCDu8; 64];
        let _pre_plain = black_box(plain.as_ptr()); // snapshot discipline:
        // the fill-in is not provably dead, and the assert below never
        // depends on which way DSE went.
        scrub_plain(&mut plain);
        let _post_plain = black_box(plain.as_ptr());
        let plain_zeroed = plain.iter().all(|&b| b == 0);

        // the empty guard (the source's `if (!ptr || n == 0u) return;`)
        let mut none: [u8; 0] = [];
        scrub_fixed(&mut none);
        let guard_ok = none.is_empty();

        report(
            "f509_r2a fill(0)+barrier zeroes past the barrier point; the plain fill zeroes under forced observation; empty guard holds",
            fixed_zeroed && plain_zeroed && guard_ok,
            "the scrub did not zero past its barrier point, or the guard panicked",
        );
    }

    // ── f509_r2b: the volatile-loop honesty arm — the byte loop zeroes
    // correctly at both postures (correctness was never in question);
    // the ~20% figure is the SOURCE'S x86 provenance (AGENTS.md :45),
    // carried in the model's comment, never timed here.
    {
        let mut key = vec![0x5Au8; 256];
        let _pre = black_box(key.as_ptr());
        scrub_volatile_loop(&mut key);
        let _post = black_box(key.as_ptr());
        let volatile_zeroed = key.iter().all(|&b| b == 0);
        let mut none: [u8; 0] = [];
        scrub_volatile_loop(&mut none);
        let guard_ok = none.is_empty();
        report(
            "f509_r2b the volatile byte loop zeroes correctly at both postures (perf = source provenance, not ours)",
            volatile_zeroed && guard_ok,
            "the volatile loop model failed to zero (the model is broken)",
        );
    }

    let failures = unsafe { FAILURES };
    let runs = unsafe { RUNS };
    if failures == 0 {
        println!("b509_sec fixtures: {runs}/{runs} checks green (5 arms)");
    } else {
        println!("b509_sec fixtures: {failures}/{runs} check(s) FAILED");
        exit(1);
    }
}
