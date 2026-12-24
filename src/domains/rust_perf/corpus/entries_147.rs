//! Batch 483 — the flint build-driver distill (Plan 451 / Research 485).
//! ONE rule, `bitwise-crc-loop-to-nibble-table` (arithmetic, B-grade
//! BENCHABLE-shaped — the four-arm cell pre-registered per Research 485
//! §Why B−, the fold-to-C+ clause armed), from ONE source:
//!
//! `Ataraxy-Labs/flint` @ `e68e3673b69486d32b3b265d0ca20d8edafbaf18`
//! (MIT, v0.1.3; T0 re-clone 2026-12-10, HEAD == pin verified; every
//! quote byte-verified at the pin — 100% PASS, 2 cosmetic cite
//! corrections folded, the flint-opt one in-rule). The verdict gate
//! (session `a0d03c57-d3bd-4988-ac03-a307d7e1b3e1`, round-1 AGREE,
//! 2026-12-08, 4 conditions all folded): the crc32fast REFERENCE arm in
//! the pre-registered cell; R6 dropped to annotation AN6; R2/R5 labeled
//! review-checklist grade (they land in the sec corpus — the sec half
//! of this batch is another lane's surface); the lane-intel row
//! date-stamped. ONE count-neutral face on `entries_116` (the R4
//! cow-admission mutation-tool clause). Fixture: `b483_perf_fixtures.rs`
//! (standalone-compiled AND executed at debug AND -O before entry, 5/5
//! green).

#![allow(dead_code)]

use crate::domains::rust_perf::PerfRule;

// ── R1: the byte-fed reflected CRC bitwise loop is a nibble table ──────
//
// Fixture arms (b483_perf_fixtures.rs): (a) f483_r1a the exhaustive
// IEEE equivalence — bitwise / nibble / 256-entry byte-table models
// bit-identical across ALL 256 byte values × 256 initial states ×
// several message lengths + the known-answer anchor CRC-32("123456789")
// = 0xCBF43926; (b) f483_r1b the Castagnoli arm at 0x82F6_3B78 + the
// CRC-32C anchor 0xE3069283; (c) f483_r1c the second-index clause —
// the correct original-state derivation bit-identical, the wrong-state
// and wrong-poly tampers diverge (99.8% / 99.9% measured, floor-pinned);
// (d) f483_r1d the byte-input gate — the bit-stream caller keeps the
// bitwise form, the misapplied rewrite diverges; (e) f483_r1e the
// one-cache-line layout law — 64 B nibble table vs 1024 B byte table.
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn b483_rules() -> Vec<PerfRule> {
    vec![
        PerfRule {
            rule_id: "bitwise-crc-loop-to-nibble-table".to_string(),
            name: "a byte-fed reflected CRC checksum running the bitwise 8-step loop is a 16-entry nibble table = 64 bytes = ONE cache line, two lookups per byte, exact integer semantics bit-identical — never the dependent shift/xor chain per byte".to_string(),
            category: "arithmetic".to_string(),
            buggy_code: r#"// THE INCUMBENT SHAPE (flint's flint-ir/src/crc.rs recognizes exactly
// this per-byte loop — transcribed as a neutral model, the
// transcription law: original reproduction of the MECHANISM, zero
// source pasted): a byte-fed reflected CRC. Per input byte, XOR the
// byte into the running state (the byte-input gate's shape: only a
// caller whose checksum element is a BYTE qualifies), then EIGHT
// DEPENDENT steps, each consuming the PREVIOUS step's state.
const POLY_IEEE: u32 = 0xEDB8_8320; // reflected IEEE (zlib crc32)
const POLY_CASTAGNOLI: u32 = 0x82F6_3B78; // reflected Castagnoli (CRC-32C)

pub fn crc32_bitwise(poly: u32, data: &[u8]) -> u32 {
    let mut state: u32 = 0xFFFF_FFFF;
    for &byte in data {
        // The byte-input gate's shape: a byte feeds the running checksum.
        state ^= u32::from(byte);
        let mut step = 0;
        while step < 8 {
            // EIGHT DEPENDENT shift/xor/and/neg per byte — each step's
            // feedback reads the previous step's LSB, so the chain
            // cannot overlap or vectorize, and the compiler cannot
            // synthesize the data table this loop is equivalent to.
            state = (state >> 1) ^ (poly & (state & 1).wrapping_neg());
            step += 1;
        }
    }
    state ^ 0xFFFF_FFFF
}
"#.to_string(),
            fixed_code: r#"// FIXED (flint's flint-opt/src/crc.rs folds the recognized loop to
// exactly this — transcribed as a neutral model): a 16-entry nibble
// table built from the polynomial — the source's entry loop
// `n = (n >> 1) ^ (poly & 0u32.wrapping_sub(n & 1))` four times per
// entry — 16 × 4 bytes = 64 bytes = ONE cache line, and TWO lookups
// per byte instead of eight dependent shifts. Exact integer semantics:
// every digest is bit-identical to the bitwise loop (fixture-pinned
// exhaustively, both polynomials).
const POLY_IEEE: u32 = 0xEDB8_8320;
const POLY_CASTAGNOLI: u32 = 0x82F6_3B78;

const fn nibble_table(poly: u32) -> [u32; 16] {
    let mut table = [0u32; 16];
    let mut n = 0usize;
    while n < 16 {
        let mut v = n as u32;
        let mut step = 0;
        while step < 4 {
            v = (v >> 1) ^ (poly & 0u32.wrapping_sub(v & 1));
            step += 1;
        }
        table[n] = v;
        n += 1;
    }
    table
}

static T4_IEEE: [u32; 16] = nibble_table(POLY_IEEE);
static T4_CASTAGNOLI: [u32; 16] = nibble_table(POLY_CASTAGNOLI);

pub fn crc32_nibble_table(poly: u32, data: &[u8]) -> u32 {
    let (ieee, table): (bool, &[u32; 16]) = match poly {
        POLY_IEEE => (true, &T4_IEEE),
        POLY_CASTAGNOLI => (false, &T4_CASTAGNOLI),
        _ => panic!("model covers the two recognized polynomials only"),
    };
    let mut state: u32 = 0xFFFF_FFFF;
    for &byte in data {
        // The same byte-input gate as the bitwise form.
        state ^= u32::from(byte);
        let original = state;
        // Half-step 1: s' = (s >> 4) ^ table[s & 15].
        state = (state >> 4) ^ table[(state & 0xF) as usize];
        // Half-step 2. For IEEE the SECOND index is derived from the
        // ORIGINAL state — ((state << 2) ^ (state >> 4)) & 15 — because
        // table[i]'s low nibble is (i << 2) & 15 for that polynomial,
        // so both table loads issue together instead of serializing on
        // the first lookup's result. Every other polynomial keeps the
        // sequential index (the source computes the shortcut ONLY for
        // 0xEDB8_8320).
        let idx2 = if ieee {
            ((original << 2) ^ (original >> 4)) & 0xF
        } else {
            state & 0xF
        };
        state = (state >> 4) ^ table[idx2 as usize];
    }
    state ^ 0xFFFF_FFFF
}
"#.to_string(),
            context_notes: Some("GRADE: BENCHABLE (win-or-tie vs bitwise at every n measured — .benchmarks/181, five verdict-stable release runs; the fold-to-C+ clause NOT fired); bench_spec None with the disclosure (the pre-registered cell carries the crc32fast EXTERNAL reference — a crate-API dependency is the field's own external-runtime class, the Batch-471 validator-axis pattern: the validator cannot link a crate the consumer may not take, so the CELL is the measured record and the spec stays None). THE TWO-REGIME SHAPE (the corpus's favorite — the bitwise loop the trigger, the table the fix): a byte-fed reflected CRC running the per-byte bitwise 8-step loop is a 16-entry nibble table — 16 × 4 bytes = 64 bytes = ONE cache line, TWO lookups per byte instead of EIGHT DEPENDENT shift/xor/and/neg steps (each step's feedback reads the PREVIOUS step's LSB, so the chain cannot overlap, vectorize, or parallelize; the rewrite is 1–2 L1 loads + shifts). Exact integer semantics — every digest bit-identical (the fixture pins the equivalence exhaustively: all 256 byte values × 256 initial states × several message lengths, BOTH polynomials, plus the known-answer anchors CRC-32(\"123456789\") = 0xCBF43926 / CRC-32C = 0xE3069283). ⚠ LLVM CANNOT SYNTHESIZE DATA TABLES — the loop survives -O3 everywhere; this is not a missed-optimization bug, the dependency chain is real work the compiler cannot see around. crc32fast's tables exist only when the caller goes THROUGH the crate — the hit surface of THIS rule is the hand-rolled checksum that never took the dependency. SOURCE: Ataraxy-Labs/flint @ e68e3673b69486d32b3b265d0ca20d8edafbaf18 (MIT, v0.1.3; T0 re-clone 2026-12-10, HEAD == pin verified; every quote byte-verified at the pin — 100% PASS, the second-index comment cite corrected at T0 to crc.rs(flint-opt):68-70 and folded here). THE RECOGNIZED SHAPE (flint-ir/src/crc.rs — the pass's recognizer, the mechanism the fix consumes): 'Recover the accumulator before eight steps of `(s >> 1) ^ (poly & -(s & 1))`' (crc.rs:4), polynomials pinned `matches!(poly, 0xedb8_8320 | 0x82f6_3b78)` (crc.rs:35) — IEEE (zlib crc32) / Castagnoli (CRC-32C); THE GATE: 'Only introduce a lookup when a byte feeds the running checksum' (flint-opt/src/crc.rs:9 — byte_input checks the accumulator is `acc ^ uext(byte)`). THE FIX (flint-opt/src/crc.rs): 'Fold eight reflected CRC feedback steps over a byte to two nibble lookups. A 16-entry table occupies 64 bytes.' (:1-2); the table built from the polynomial, entry loop `n = (n >> 1) ^ (poly & 0u32.wrapping_sub(n & 1))` four times (:22-25), 'Keep every entry in the same 64-byte cache line' (:28-29, define_data(id, 64, ...)); one step is s' = (s >> 4) ^ table[s & 15], and 'For IEEE, the low nibble of table[i] is (i << 2) & 15. Compute the second index from the original state so the loads can issue together.' (:68-70) — the shortcut ((state << 2) ^ (state >> 4)) & 15 computed ONCE from the ORIGINAL state (:71-78), the `if poly == 0xedb8_8320` gate refusing it for Castagnoli, whose T4 low-nibble identity does NOT hold (fixture-pinned: the shortcut past the gate diverges on 99.9% of multi-lookup inputs — the gate is load-bearing, and Castagnoli keeps the sequential index, which IS bit-identical). THE PRE-REGISTERED FOUR-ARM CELL (r1 condition 1, Research 485): bitwise loop / nibble table / 256-entry byte table / crc32fast REFERENCE; sweep-first exhaustive equivalence vs the naive loop at every byte value, both polynomials (the fixture's r1a/r1b are the sweep half — the anchor cells); n = 1K/16K/262K; win-or-tie required vs the bitwise arm; the crc32fast margin DISCLOSED HONESTLY — the rule claims a NO-DEP fix, not a beat-the-crate claim; the fold-to-C+ clause ARMED per Research 485 §Why B− if the table arms lose the Pareto bars. <<CELL-RESULT-PENDING — filled from the T3 cell before the landing commit>> DECLINING-FREQUENCY CAVEAT (in-rule, honest): modern code calls crc32fast (or a hardware-CRC32C intrinsic) — the hit surface is the HAND-ROLLED checksum: file formats, save games, network protocols, telemetry frames that never took the dependency; the rule prices the no-dep fix for that caller class, never a general 'use this instead of crc32fast'. REGIME: byte-fed reflected CRC-32/32C checksums (the two recognized polynomials — the recognition pins exactly `0xedb8_8320 | 0x82f6_3b78`); messages long enough that the per-byte saving dominates; the table is const-built so there is no runtime build cost to amortize. ANTI-REGIMES: NON-byte-fed checksums KEEP the bitwise form — the byte-input gate is the regime boundary and crossing it is WRONG, not just slow (the fixture's r1d pins the bit-stream divergence: a bit fed where a byte belongs produces wrong digests); hardware-CRC32C-intrinsic callers (crc32q/PCLMULQDQ/ARMv8 CRC — the intrinsic beats any scalar table); non-reflected (MSB-first) polynomial forms — the recognition is the reflected loop specifically. ADJUDICATIONS (T1 re-verification 2026-12-10 at landing HEAD, 3+ vocabularies, rust_perf + kernel_opt + sec + ane): `crc32|crc table|nibble|0xEDB88320|reflected polynomial` → ZERO owner — entries_01 `precompute-table` is the GENERIC memoization rule (any computed-per-call value; no equivalence contract, no loop-recognition trigger — compose, never merge); entries_03/138 are the arithmetic family's powf/div255 rules (no CRC content); entries_05 mentions CRC only inside a constant-folding note; entries_101's `crc_ok` is a fixture helper for the WAL-tolerance rule (integrity, not speed); entries_85 hex-encode-lut and the kernel nibble DEQUANT tables (fp4/int4 GPU) are unrelated table shapes. B560 FACE (the GF(2) delta-shift basis — count-neutral, compose-never-merge, from alesha-pro/weird-silicon 04-lazarus-crc @ 063d4e43 MIT, Plan 574 / Research 579): a CRC DELTA composes across an arbitrary fixed suffix through 32 per-bit basis rows (basis[b] = the shift operator applied to the single bit, the crc32_combine algebra), so a candidate's contribution to a whole-file checksum collapses from a full re-hash to a hole-local CRC + <=32 XORs — the DELTA-ALGEBRA axis beside THIS rule's computation-speed axis (the nibble table speeds the crc32 CALL; the basis removes whole-file calls from a target search entirely); the search-algebra consumer rule is `composable-target-search-meets-in-middle-hash-join` (entries_193, B560 — compose, never merge), the verified raw-space form probe-pinned at the b560 fixtures. UPSTREAM: present-at-pin (the pass IS their authored form — the fast tables shipped in their own optimizer; decision content, never a PR lead — outbound-PR NA). Detector: none at landing (the trigger is the REFLECTED-LOOP + BYTE-GATE shape contract — recognizing the 8-step chain and its byte feed needs dataflow analysis a parse-only pass cannot bind; vocabulary-gated, deferred). Fixture: b483_perf_fixtures.rs f483_r1a-r1e (the exhaustive IEEE equivalence + known-answer anchor; the Castagnoli arm + CRC-32C anchor; the second-index clause — correct bit-identical, the wrong-state + wrong-poly tampers diverge at 99.8%/99.9% measured, floor-pinned; the byte-input gate — the bit-stream caller keeps the bitwise form [the bit-serial form pinned as the same linear map as the byte-fed form], the misapplied rewrite diverges; the one-cache-line layout law — 64 B vs 1024 B). Standalone-compiled AND executed at debug AND -O before entry, 5/5 green, zero warnings. Plan 451 / Research 485 (verdict gate r1 session a0d03c57 AGREE, 4 conditions folded). Batch 483.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
