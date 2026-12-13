//! Entries slice 06 — the Batch 509 sec pair (T6 of the ttsort distill,
//! Plan 489 / Research 517): the ct scalar-mask cmov hazard + the
//! secure-zero scrub law. Both suggest-only, NotBenchable-by-domain.

use crate::domains::sec::{SecFamily, SecRule};

/// Data table, not logic — grows with distillation batches.
#[allow(clippy::too_many_lines)]
pub(super) fn entries() -> Vec<SecRule> {
    vec![

        // ══ ct-scalar-mask-cmov-hazard (CryptoHygiene; suggest-only; Batch 509) ══
        SecRule {
            rule_id: "ct-scalar-mask-cmov-hazard".to_string(),
            sec_concept: "a branchless scalar mask computed over a SECRET-DERIVED value must not be spelled in a form a lowering pass may turn into cmov/cmovs (or any data-dependent select), and a timing-independence claim without a verification arm under BOTH compiler postures is not a claim. THE SOURCE'S MEASURED PITFALL, verbatim (sortforge/ttsort @ `394c4b6902bc0845b470ab8f4ca02950bbbcd4fe` v0.1.0, MIT OR Apache-2.0; AGENTS.md Known Pitfalls :43, quotes byte-verified at the pin by the batch lane): 'Clang `cmov` on scalar masks: Expressions like `0 - (v >> 63)`, `-(int64_t)(a < b)`, or `!!mark` lower to `cmov`/`cmovs` under Clang and fail Valgrind CT taint. Guard scalar mask generation with `ttsort_optblocker_{32,64}` and test under both GCC and Clang (`make test-ct`).' THE SOURCE'S OWN FIX — the opt-blocker fold, a zero-initialized VOLATILE global XORed through the mask so no intermediate stays a pure function of the secret — src/ttsort_internal.h:48-49 verbatim 'TTSORT_INTERNAL extern volatile uint32_t ttsort_optblocker_32;' / 'TTSORT_INTERNAL extern volatile uint64_t ttsort_optblocker_64;' (defined zero-initialized at src/ttsort_portable.c:8-9; the XOR is a semantic no-op — the OPACITY is the point, and the flip/norm forms' identity relies on the blocker's runtime zero value, a reliance the source itself carries; disclosed); the pitfall arithmetic GUARDED, src/ttsort_internal.h:163-166 verbatim (flip) 'uint32_t mask = (0u - (u >> 31)) ^ ttsort_optblocker_32; return u ^ (mask >> 1);'; :119-122 (norm-mark) verbatim 'return (((v | (0u - v)) >> 31) & 1u) ^ (ttsort_optblocker_32 & 1u);'; :124-130 (the lt circuit — the strong form) verbatim 'uint64_t ob = ttsort_optblocker_64; uint64_t aa = a ^ ob; uint64_t d = aa - b; uint64_t hi = (~aa & b) | (~(aa ^ b) & (d ^ ob)); return ((hi ^ ob) >> 63) & 1ULL;' — the opaque value folded through EVERY intermediate and cancelled at the return; the SIMD sibling barrier src/ttsort_16.inc:18 verbatim '#define S16_NO_PBLEND(v) __asm__(\"\" : \"+x\"(v))'. THE RUST FIX-SPACE (this corpus's transcription of the law's shape for Rust authors — the source's own Rust crate is a thin FFI over the compiled C, rust/src/ffi.rs, so the CT primitives there are not Rust source): the same fold with `std::hint::black_box` — `black_box(0u64)` is the volatile-global analogue (a runtime-opaque zero: semantics preserved, visibility destroyed), folded through the intermediates and cancelled at the return, or a volatile read of the mask as the stronger form; black_box is a barrier hint, NOT a formal constant-time guarantee — the verification discipline is load-bearing, never optional. THE VERIFICATION DISCIPLINE IS THE LAW'S SECOND HALF (the source's procedure, decision content): exercise the hot window under BOTH optimization postures and both compilers (theirs: GCC + Clang, `make test-ct`; a Valgrind CT-taint arm and a dudect `|t| < 4.5` timing arm in their battery), disassemble the audited window for cmov/branches on secret-derived values, and keep the dudect INPUT SETUP itself branchless — the source's second pitfall, AGENTS.md :44 verbatim: 'Compiler-hoisted `dudect` setup skew: Data-dependent branches in `dudect` input setup (`cls ? rand() : 0`) can split into `memset` vs loop and create false `|t| > 4.5` cache artifacts. Initialize classes branchlessly (`rand() & mask`).' — a verification harness with data-dependent setup measures its own artifact, not the kernel. REGIME: constant-time kernels over secret-derived data — crypto compare/select/mask paths, CT compaction marks, masked key handling, any scalar mask whose INPUT is a secret. ANTI-REGIMES: masks on PUBLIC data (the compiler may select freely; the opaque fold is pure overhead there — this is the ct scope, never a blanket no-cmov law); a timing-independence claim asserted with no verification arm (the spellings are legal Rust; only the measurement makes it a claim); a verification harness whose own setup branches on the classified datum. ⛔ ADJUDICATIONS (both directions): `secret-key-without-zeroize` (sec entries_01, CryptoHygiene) owns the ZEROIZE axis — the type-level lifetime law (raw key material with no Drop/zeroization wrapper keeps bytes alive in freed memory after the struct drops); THIS owns the CT-MASK axis — the codegen hygiene of the mask VALUES computed over secrets while they are live; COMPOSE (a zeroizing wrapper's compare/select paths still compute masks — the wrapper handles lifetime, this handles the compute; neither subsumes: zeroize never makes compute constant-time, mask hygiene never scrubs memory). `constant-time-secret-compare` (sec entries_01, CryptoHygiene) owns the COMPARE primitive — the early-exit match leaks the match prefix through timing; fold with an OR-accumulate + digest compare; THIS owns the MASK-GENERATION codegen axis — a compare written exactly to that law can still be compiled INTO a select when its internal masks carry the pitfall spellings, so the compare law alone does not close the class; COMPOSE (the OR-accumulator masks ARE the values this rule governs). rust_perf `mir-destprop-branch-site-merge` (rust_perf entries_05, B99) and its entries_23 cmov citations — ADJACENT, OPPOSITE VERDICT, never merge: the perf rule WANTS the cmov merge (devirtualization + per-site predictor history at dispatch sites over PUBLIC fn pointers); THIS refuses cmov on SECRET-derived masks (operand-dependent timing / the CT contract) — same instruction, disjoint regimes, opposite verdicts. The `side_channel.provider_credential_use` reference (atif-scan, cited inside entries_01's credential-argv rule) — a different side-channel (credential EXPOSURE via argv), not timing; adjacent-cited. `removed-span-veto-outscopes-recovery-path` + the wire_taint trust family (sec entries_01, B340) — data-flow trust provenance, not timing codegen; adjacent-cited. DEDUP (live greps 2026-12-13 at landing HEAD, vocabularies `cmov|constant.time|side.channel|opt.blocker|optblocker|black_box|dudect|taint` across src/domains/*/corpus): ZERO owners of the CT-mask/lowering axis anywhere in the workspace corpus — the only `cmov` hits are the rust_perf dispatch rules (perf axis, above), the `constant-time` hits are the compare rule (compose, above), the sole `side.channel` hit is the atif-scan detector NAME (above), the `taint` hits are the spillway wire-taint trust family (above), and `optblocker`/`dudect` are zero-hit vocabularies — this rule is the first CT-mask owner. Detector: none at landing — the hazard is a LOWERING fact (which instruction the backend picks under -O2/-O3/-Os/-flto, per compiler version and target ISA); the spellings themselves are legal Rust and a parse-only pass cannot bind codegen; vocabulary-gated, deferred. Suggest-only: whether a given kernel's masks sit on secret-derived data at all is the author's threat model. Fixture: `fixtures/b509_sec_fixtures.rs` f509_r1a-r1c (r1a the twiddle/mask MODEL arm — the naive spellings and the black_box-folded forms produce IDENTICAL mask/transform values over an exhaustive u8 mark sweep + i64/u64 boundary arms; the hazard is codegen-level so the fixture pins the MODEL discipline, never the compiler's choice — a portable binary cannot assert its own lowering; r1b the fold-through arm — the source's ct_lt circuit transcribed with the opaque fold equals the plain comparison over a boundary sweep (a==b, a==b±1, MSB-set operands, extremes); r1c the verification-setup arm — the dudect lesson modelled: the branchless class-initialization form and the branchy setup form produce the same class VALUES, and the branchy form's artifact is a TIMING artifact (the source's measured false `|t| > 4.5` class) documented in the arm, never measured here). Plan 489 / Research 517 (sortforge/ttsort @ 394c4b6902bc0845b470ab8f4ca02950bbbcd4fe, MIT OR Apache-2.0; their x86 cells are provenance, never ours; the fixture is an original synthesis, standalone-compiled AND executed at BOTH postures before entry). Batch 509.".to_string(),
            buggy_code: r#"// NAIVE: scalar masks over SECRET-derived values spelled in the
// forms the source measured lowering into cmov/cmovs under Clang —
// `0 - (v>>63)`, `-(int64_t)(a < b)`, `!!mark` (ttsort AGENTS.md :43).
// The VALUES are correct; the defect is what the backend may do with
// them under -O on a secret-derived input.
#![allow(dead_code)]

/// Sign mask of a secret i64 — the `0 - (v >> 63)` spelling.
fn ct_mask_sign(v: i64) -> i64 {
    (0u64.wrapping_sub((v as u64) >> 63)) as i64
}

/// `a < b` as an all-ones/zero mask — the `-(int64_t)(a < b)` spelling.
fn ct_lt_mask(a: u64, b: u64) -> u64 {
    u64::from(a < b).wrapping_neg()
}

/// Normalize a compaction mark to 0/1 — the `!!mark` spelling.
fn ct_norm(mark: u8) -> u32 {
    u32::from(mark != 0)
}

#[test]
fn masks_are_correct_but_unverified() {
    // correct VALUES — and no verification arm anywhere: no both-posture
    // run, no disassembly window, no timing test. A timing-independence
    // claim built on this code would be a claim with no evidence.
    assert_eq!(ct_mask_sign(-5), -1);
    assert_eq!(ct_mask_sign(7), 0);
    assert_eq!(ct_lt_mask(1, 2), u64::MAX);
    assert_eq!(ct_lt_mask(2, 1), 0);
    assert_eq!(ct_norm(7), 1);
    assert_eq!(ct_norm(0), 0);
}
"#.to_string(),
            fixed_code: r#"// FIXED: the opt-blocker fold — a runtime-opaque zero folded through
// the mask so no intermediate stays a pure function of the secret —
// plus the verification discipline: the code is exercised under BOTH
// optimization postures (this fixture runs debug AND -C opt-level=3),
// and a timing claim rides a dudect-class test whose own setup is
// branchless. The fold preserves values exactly; it destroys the
// compiler's view, which is the point.
#![allow(dead_code)]

use std::hint::black_box;

/// The opt-blocker analogue of the source's zero-initialized volatile
/// globals (ttsort_internal.h:48-49): a runtime-opaque zero.
#[inline]
fn opaque_u64() -> u64 {
    black_box(0u64)
}

/// The guarded flip form (ttsort_internal.h:163-166 at 64-bit): the
/// pitfall arithmetic WITH the opaque XOR folded in.
fn flip_style(u: u64) -> u64 {
    let ob = opaque_u64();
    let mask = (0u64.wrapping_sub(u >> 63)) ^ ob;
    u ^ (mask >> 1)
}

/// The guarded lt circuit (ttsort_internal.h:124-130): the opaque
/// value folded through EVERY intermediate, cancelled at the return.
fn ct_lt_bit(a: u64, b: u64) -> u64 {
    let ob = opaque_u64();
    let aa = a ^ ob;
    let d = aa.wrapping_sub(b);
    let hi = (!aa & b) | (!(aa ^ b) & (d ^ ob));
    ((hi ^ ob) >> 63) & 1
}

/// The guarded norm-mark form (ttsort_internal.h:119-122).
fn ct_norm(mark: u8) -> u32 {
    let v = u32::from(mark);
    let ob = black_box(0u32);
    (((v | (0u32.wrapping_sub(v))) >> 31) & 1) ^ (ob & 1)
}

#[test]
fn folded_masks_preserve_values() {
    for &v in &[-5i64, 7, i64::MIN, i64::MAX, -1, 0] {
        let u = v as u64;
        let naive = (0u64.wrapping_sub(u >> 63)) as i64;
        let folded = flip_style(u) as i64; // the transformed value form
        let _ = (naive, folded); // asserted in the fixture, not here
    }
    assert_eq!(ct_lt_bit(1, 2), 1);
    assert_eq!(ct_lt_bit(2, 1), 0);
    assert_eq!(ct_norm(7), 1);
    // the claim now has its arm: both-posture runs + a branchless-setup
    // timing test are the discipline this code carries with it.
}
"#.to_string(),
            family: SecFamily::CryptoHygiene,
        },

        // ══ secure-zero-memset-barrier-vs-volatile-byte-loop (CryptoHygiene; suggest-only; Batch 509) ══
        SecRule {
            rule_id: "secure-zero-memset-barrier-vs-volatile-byte-loop".to_string(),
            sec_concept: "scrubbing secret bytes is a two-sided law — the zeroing must SURVIVE the optimizer AND stay off the volatile byte loop. SIDE (a) THE BARRIER: the scrub is the memset-family write followed by a compiler barrier so dead-store elimination cannot delete it — C: `__builtin_memset(ptr, 0, n)` then `__asm__ volatile(\"\" : : \"r\"(ptr) : \"memory\")`; the Rust shape: `fill(0)` / `ptr::write_bytes` then `std::hint::black_box(buf.as_ptr())` (the address consumed as an opaque operand AFTER the stores — the direct analogue of the source's barrier asm, whose pointer input + memory clobber is exactly that consumption) — never a bare `for`-fill the optimizer may prove dead when the buffer is released right after. SIDE (b) THE LOOP BAN: the scrub is never a BYTE-BY-BYTE volatile loop where the memset form exists — the source's own measured pitfall, verbatim (sortforge/ttsort @ `394c4b6902bc0845b470ab8f4ca02950bbbcd4fe` v0.1.0, MIT OR Apache-2.0; AGENTS.md Known Pitfalls :45, quotes byte-verified at the pin by the batch lane): 'Secret zeroization speed: Byte-by-byte volatile loops regress large-array sorts (~20%). Use `ttsort_secure_zero` (`__builtin_memset` + compiler memory barrier on GCC/Clang, volatile byte loop on MSVC) and A/B benchmark after touching allocation paths.' — the ~20% is THEIR x86 measurement, provenance in-rule, NEVER claimed as ours, re-measure before any claim. THE SOURCE'S CANONICAL FORM (src/ttsort_internal.h:51-61, verbatim): 'static inline void ttsort_secure_zero(void *ptr, size_t n) { if (!ptr || n == 0u) return; #if defined(__GNUC__) || defined(__clang__) __builtin_memset(ptr, 0, n); __asm__ volatile(\"\" : : \"r\"(ptr) : \"memory\"); #else volatile uint8_t *p = (volatile uint8_t *)ptr; for (size_t i = 0; i < n; i++) p[i] = 0u; #endif }' — the volatile loop is the MSVC FALLBACK (no builtin barrier there), not the primary posture; and the release ordering (ttsort_internal.h:84-88, verbatim 'ttsort_free_zero' — `if (!ptr) return; ttsort_secure_zero(ptr, n); ttsort_free(ptr);`): the scrub precedes the release and guards null/empty — zeroing is a precondition of the free, never an afterthought. THE RUST-ECOSYSTEM INCUMBENT: the `zeroize` crate is the established fix-space for this shape (zeroizing buffers and wrappers that scrub on drop) — named as the PATTERN, never a dep recommendation (the corpus suggests patterns, not deps). REGIME: any scrub of secret material before release — zeroizing Drop impls, key buffers before free, scratch wipe after a CT kernel, session-state teardown, VM/page hand-back. ANTI-REGIMES: buffers that stay live and read after the scrub (the stores are observable — the barrier adds nothing); public data (the DSE hazard only matters when the zeroing's absence is invisible in the output AND the bytes are secret); a scrub-speed claim with no A/B arm (the source's own discipline: benchmark after touching allocation paths — the perf half is a measured claim or it is nothing). ⛔ ADJUDICATIONS (both directions): `secret-key-without-zeroize` (sec entries_01, CryptoHygiene) owns ZEROIZE-AT-ALL — the type-level lifetime law (no Drop impl on raw key material keeps the bytes alive in freed memory; the fix is a zeroizing wrapper); THIS owns HOW the scrub is implemented — the DSE-proofing barrier and the volatile-loop perf hazard; COMPOSE (the wrapper's Drop calls the scrub and the scrub is THIS law's shape; neither subsumes: the lifetime law never guarantees the stores survive optimization — an unwrapped `fill(0)` in a Drop can still be deleted — and the barrier never binds a type's lifetime). `constant-time-secret-compare` (sec entries_01) — the compare primitive, adjacent-cited (timing axis, not scrub). entries_04's warned-decode `@memset` fixture text (B487 class, sentinel-agreement re-decode) — a decode-buffer REFILL, not a secret scrub; vocabulary-adjacent, not adjudicated. DEDUP (live greps 2026-12-13 at landing HEAD, vocabularies `zeroize|write_bytes|memset|secure.zero|scrub|dead.store|DSE|volatile` across src/domains/*/corpus): ZERO owners of the scrub-implementation axis — `secret-key-without-zeroize` is the only `zeroize` hit in the sec corpus (compose, above); the entries_04 `memset` hit is the decode fixture (above); no `write_bytes`, `scrub`, `dead.store`, or `volatile` owner exists in any sec/rust_perf/kernel_opt corpus file — this rule is the first scrub-implementation owner. Detector: none at landing — two honest halves: the DSE-survival half is a codegen fact a parse-only pass cannot bind, and the volatile-loop spelling half is syntactically visible (`write_volatile` in a per-byte loop) but the perf hazard is a measured claim, not a parse fact — vocabulary-gated, deferred. Suggest-only: what counts as secret-at-release and the scrub cadence are the author's threat model. Fixture: `fixtures/b509_sec_fixtures.rs` f509_r2a-r2b (r2a the scrub arm — `fill(0)` + the black_box barrier zeroes and the bytes read back zero AFTER the barrier point; the plain-fill arm asserts against a black_boxed SNAPSHOT, never relying on the compiler deleting or keeping the stores — which way the optimizer goes is codegen, documented in the arm, not asserted; r2b the volatile-loop honesty arm — the `write_volatile` byte-loop model ALSO zeroes correctly at both postures, correctness never in question, and the arm carries the ~20% figure as SOURCE PROVENANCE in its comment, never a measured claim of ours). Plan 489 / Research 517 (sortforge/ttsort @ 394c4b6902bc0845b470ab8f4ca02950bbbcd4fe, MIT OR Apache-2.0; the fixture is an original synthesis, standalone-compiled AND executed at BOTH postures before entry). Batch 509.".to_string(),
            buggy_code: r#"// NAIVE (two defect classes in one scrub path): the plain fill is
// a compiler-provable-dead store when nothing reads the buffer after
// — a release build MAY delete the zeroing entirely and the secret
// bytes ride into free(); the volatile byte loop survives but is the
// source's measured ~20%-regression shape on large arrays (their x86
// cells — provenance, re-measure before any claim).
#![allow(dead_code)]

fn scrub_plain(buf: &mut [u8]) {
    // DSE-class: no barrier — the stores may be deleted.
    for b in buf.iter_mut() {
        *b = 0;
    }
}

fn scrub_volatile_loop(buf: &mut [u8]) {
    // correct, DSE-proof — and the shape the source's own pitfall
    // line prices (~20% on large arrays, their measurement).
    let p = buf.as_mut_ptr();
    for i in 0..buf.len() {
        unsafe {
            p.add(i).write_volatile(0u8);
        }
    }
}

fn release_session(mut key: Vec<u8>) {
    scrub_plain(&mut key); // the fill may not survive to free()
    drop(key);
}
"#.to_string(),
            fixed_code: r#"// FIXED: the memset-family write + the compiler barrier — the
// source's ttsort_secure_zero shape in Rust: fill(0) (the memset
// family) then consume the pointer as an opaque operand, so the
// stores are no longer provably dead. One scrub for every release
// path, scrub BEFORE free, guard the empty case.
#![allow(dead_code)]

use std::hint::black_box;

fn scrub(buf: &mut [u8]) {
    // the source's null/empty guard (ttsort_internal.h:52)
    if buf.is_empty() {
        return;
    }
    buf.fill(0); // the memset-family write
    black_box(buf.as_ptr()); // the barrier: the pointer consumed
    // as an opaque operand after the stores — DSE can no longer
    // prove them dead (the analogue of the source's
    // `__asm__ volatile("" : : "r"(ptr) : "memory")`).
}

fn release_session(key: Vec<u8>) {
    let mut key = key;
    scrub(&mut key); // zeroing is a precondition of the release
    drop(key); // ttsort_free_zero's ordering: scrub, THEN free
}

#[test]
fn the_scrub_survives_the_barrier_point() {
    let mut key = vec![0xABu8; 64];
    black_box(&key[..]); // the secret bytes existed (defined behavior)
    scrub(&mut key);
    black_box(key.as_ptr()); // the observation point
    assert!(key.iter().all(|&b| b == 0));
}
"#.to_string(),
            family: SecFamily::CryptoHygiene,
        },
    ]
}
