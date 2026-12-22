//! Batch 483 `rust_perf` fixture preflight — the flint build-driver
//! distill (Plan 451 / Research 485). Source: Ataraxy-Labs/flint @
//! `e68e3673b69486d32b3b265d0ca20d8edafbaf18` (MIT, v0.1.3; T0 re-clone
//! 2026-12-10, HEAD == pin verified). ORIGINAL MODELS ONLY — every LAW
//! re-authored here as a neutral std-only model, never upstream code
//! (the transcription law binds even though the upstream IS Rust: the
//! fixtures are original reproductions of the MECHANISMS, zero source
//! pasted).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b483_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
#![allow(dead_code)]
//!
//! Arms (the four-arm discipline per rule):
//! - `f483_r1a`  exhaustive equivalence, IEEE: the bitwise model, the
//!   nibble-table model and the 256-entry byte-table model agree
//!   bit-identically across ALL 256 byte values × 256 initial states ×
//!   several message lengths (messages built programmatically), plus
//!   the known-answer anchor CRC-32("123456789") = 0xCBF43926.
//! - `f483_r1b`  the Castagnoli arm: the same equivalence sweep at
//!   `0x82F6_3B78` + the CRC-32C known answer 0xE3069283 for "123456789".
//! - `f483_r1c`  the second-index-from-original-state clause: the IEEE
//!   shortcut derived from the ORIGINAL state stays bit-identical; the
//!   shortcut applied to the WRONG state (the post-first-lookup state)
//!   and the shortcut applied to Castagnoli (the polynomial the source
//!   refuses via its `if poly == 0xedb8_8320` gate) both diverge on
//!   multi-lookup inputs — the clause is load-bearing, pinned.
//! - `f483_r1d`  the byte-input gate: a per-bit stream CRC (one bit at a
//!   time, the bit folded into the feedback) is handled correctly by
//!   the BITWISE form — it reproduces the byte-fed known answer — while
//!   the nibble rewrite applied per input element (a bit fed where a
//!   byte belongs) produces wrong digests. The gate is the rule's
//!   regime boundary.
//! - `f483_r1e`  the one-cache-line layout law: the 16-entry u32 table is
//!   exactly 64 bytes; the 256-entry byte table is 1024 bytes (16×).

// ── f483_r1 models ──────────────────────────────────────────────────────
mod r1 {
    // The source's pinned polynomial pair (the recognition admits ONLY
    // these two: `matches!(poly, 0xedb8_8320 | 0x82f6_3b78)`).
    pub const POLY_IEEE: u32 = 0xEDB8_8320;
    pub const POLY_CASTAGNOLI: u32 = 0x82F6_3B78;
    // The standard reflected-CRC driver constants (init/xorout live in
    // the CALLER, never in the per-byte step — both flint files model
    // only the step). The known-answer anchors below verify the
    // byte-XOR convention: state ^= byte before the eight steps.
    pub const INIT: u32 = 0xFFFF_FFFF;
    pub const XOROUT: u32 = 0xFFFF_FFFF;
    pub const IEEE_KNOWN_ANSWER: u32 = 0xCBF4_3926; // CRC-32("123456789")
    pub const CASTAGNOLI_KNOWN_ANSWER: u32 = 0xE306_9283; // CRC-32C("123456789")

    /// THE BITWISE MODEL (the incumbent — the shape flint-ir/crc.rs
    /// recognizes): per byte, XOR the byte into the running state, then
    /// EIGHT DEPENDENT steps, each consuming the previous step's state.
    pub fn step_byte_bitwise(state: u32, byte: u8, poly: u32) -> u32 {
        let mut s = state ^ u32::from(byte);
        let mut step = 0;
        while step < 8 {
            s = (s >> 1) ^ (poly & (s & 1).wrapping_neg());
            step += 1;
        }
        s
    }

    pub fn crc_raw_bitwise(poly: u32, init: u32, data: &[u8]) -> u32 {
        let mut s = init;
        for &b in data {
            s = step_byte_bitwise(s, b, poly);
        }
        s
    }

    pub fn crc_bitwise(poly: u32, data: &[u8]) -> u32 {
        crc_raw_bitwise(poly, INIT, data) ^ XOROUT
    }

    /// THE NIBBLE-TABLE BUILDER (the fix's table): four feedback steps
    /// per entry — the source's entry loop
    /// `n = (n >> 1) ^ (poly & 0u32.wrapping_sub(n & 1))` — 16 entries
    /// of u32 = 64 bytes = ONE cache line.
    pub const fn nibble_table(poly: u32) -> [u32; 16] {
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

    /// THE 256-ENTRY BYTE TABLE (the classic form — the cell's third
    /// arm): eight feedback steps per entry, 1024 bytes.
    pub const fn byte_table(poly: u32) -> [u32; 256] {
        let mut table = [0u32; 256];
        let mut n = 0usize;
        while n < 256 {
            let mut v = n as u32;
            let mut step = 0;
            while step < 8 {
                v = (v >> 1) ^ (poly & 0u32.wrapping_sub(v & 1));
                step += 1;
            }
            table[n] = v;
            n += 1;
        }
        table
    }

    pub const T4_IEEE: [u32; 16] = nibble_table(POLY_IEEE);
    pub const T4_CASTAGNOLI: [u32; 16] = nibble_table(POLY_CASTAGNOLI);
    pub const T256_IEEE: [u32; 256] = byte_table(POLY_IEEE);
    pub const T256_CASTAGNOLI: [u32; 256] = byte_table(POLY_CASTAGNOLI);

    /// THE NIBBLE-TABLE MODEL (the fix): one byte = two nibble
    /// half-steps, s' = (s >> 4) ^ T4[s & 15]. For IEEE the SECOND
    /// index is derived from the ORIGINAL state —
    /// ((state << 2) ^ (state >> 4)) & 15 — because T4[i]'s low nibble
    /// is (i << 2) & 15 for that polynomial, so both table loads issue
    /// together instead of serializing on the first lookup's result.
    /// Every other polynomial keeps the sequential index (the source
    /// computes the shortcut ONLY for `0xEDB8_8320`).
    pub fn step_byte_nibble(state: u32, byte: u8, ieee: bool) -> u32 {
        let table: &[u32; 16] = if ieee { &T4_IEEE } else { &T4_CASTAGNOLI };
        let original = state ^ u32::from(byte);
        // half-step 1: the index from the current (post-byte-xor) state
        let s1 = (original >> 4) ^ table[(original & 0xF) as usize];
        // half-step 2: IEEE from the ORIGINAL state; else sequential
        let idx2 = if ieee {
            ((original << 2) ^ (original >> 4)) & 0xF
        } else {
            s1 & 0xF
        };
        (s1 >> 4) ^ table[idx2 as usize]
    }

    pub fn crc_raw_nibble(init: u32, data: &[u8], ieee: bool) -> u32 {
        let mut s = init;
        for &b in data {
            s = step_byte_nibble(s, b, ieee);
        }
        s
    }

    pub fn crc_nibble(poly: u32, data: &[u8]) -> u32 {
        let ieee = poly == POLY_IEEE;
        crc_raw_nibble(INIT, data, ieee) ^ XOROUT
    }

    /// THE 256-ENTRY BYTE-TABLE MODEL (the classic form): one lookup
    /// per byte, s' = (s >> 8) ^ T256[(s ^ byte) & 0xFF].
    pub fn step_byte_table256(state: u32, byte: u8, ieee: bool) -> u32 {
        let table: &[u32; 256] = if ieee { &T256_IEEE } else { &T256_CASTAGNOLI };
        (state >> 8) ^ table[((state ^ u32::from(byte)) & 0xFF) as usize]
    }

    pub fn crc_raw_table256(init: u32, data: &[u8], ieee: bool) -> u32 {
        let mut s = init;
        for &b in data {
            s = step_byte_table256(s, b, ieee);
        }
        s
    }

    pub fn crc_table256(poly: u32, data: &[u8]) -> u32 {
        let ieee = poly == POLY_IEEE;
        crc_raw_table256(INIT, data, ieee) ^ XOROUT
    }

    /// THE TAMPER (r1c arm 1): the IEEE shortcut derived from the WRONG
    /// state — the post-first-lookup state instead of the original.
    pub fn step_byte_nibble_wrong_state(state: u32, byte: u8) -> u32 {
        let original = state ^ u32::from(byte);
        let s1 = (original >> 4) ^ T4_IEEE[(original & 0xF) as usize];
        let idx2 = ((s1 << 2) ^ (s1 >> 4)) & 0xF; // WRONG: derived from s1
        (s1 >> 4) ^ T4_IEEE[idx2 as usize]
    }

    pub fn crc_raw_nibble_wrong_state(init: u32, data: &[u8]) -> u32 {
        let mut s = init;
        for &b in data {
            s = step_byte_nibble_wrong_state(s, b);
        }
        s
    }

    /// THE TAMPER (r1c arm 2): the IEEE-only shortcut applied to
    /// Castagnoli — the polynomial whose T4 low-nibble identity does
    /// NOT hold (the source refuses this via its `if poly == 0xedb8_8320`
    /// gate; tampering past the gate is the divergence pinned here).
    pub fn step_byte_nibble_ieee_shortcut_on_castagnoli(state: u32, byte: u8) -> u32 {
        let original = state ^ u32::from(byte);
        let s1 = (original >> 4) ^ T4_CASTAGNOLI[(original & 0xF) as usize];
        let idx2 = ((original << 2) ^ (original >> 4)) & 0xF; // IEEE-only identity
        (s1 >> 4) ^ T4_CASTAGNOLI[idx2 as usize]
    }

    pub fn crc_raw_nibble_ieee_shortcut_on_castagnoli(init: u32, data: &[u8]) -> u32 {
        let mut s = init;
        for &b in data {
            s = step_byte_nibble_ieee_shortcut_on_castagnoli(s, b);
        }
        s
    }

    /// THE BIT-STREAM CALLER (r1d — the regime boundary): one BIT at a
    /// time, the bit folded into the FEEDBACK (fb = lsb ^ bit), ONE
    /// step per input element. The BITWISE form handles this correctly.
    pub fn crc_bits_bitwise(poly: u32, bits: &[u8]) -> u32 {
        let mut s = INIT;
        for &b in bits {
            debug_assert!(b <= 1, "a bit-stream element is 0 or 1");
            let fb = (s & 1) ^ u32::from(b);
            s = (s >> 1) ^ (poly & fb.wrapping_neg());
        }
        s ^ XOROUT
    }

    /// THE MISAPPLIED REWRITE (r1d): the nibble form consumes a WHOLE
    /// byte per call — applied to the bit-at-a-time caller it treats
    /// every input element as a byte (state ^= bit, then two lookups =
    /// eight steps' worth per ONE input bit) and the digests diverge.
    /// This is exactly the caller class the byte-input gate refuses to
    /// rewrite — the gate is the regime boundary, and crossing it is
    /// wrong, not just slow.
    pub fn crc_bits_nibble_misapplied(ieee: bool, bits: &[u8]) -> u32 {
        let mut s = INIT;
        for &b in bits {
            debug_assert!(b <= 1, "a bit-stream element is 0 or 1");
            s = step_byte_nibble(s, b, ieee); // a bit fed where a byte belongs
        }
        s ^ XOROUT
    }

    /// The bits of a byte slice, LSB first (the bit-serial caller's
    /// input shape).
    pub fn bits_of(data: &[u8]) -> Vec<u8> {
        data.iter()
            .flat_map(|b| (0..8).map(move |i| (b >> i) & 1))
            .collect()
    }
}

// ── f483_r1a — exhaustive equivalence, IEEE + the known answer ──────────
#[test]
fn f483_r1a_exhaustive_equivalence_ieee() {
    use r1::*;

    // The known-answer anchor FIRST (the T0 kill-gate): the standard
    // reflected IEEE driver — init 0xFFFF_FFFF, the byte XORed into the
    // low bits, xorout 0xFFFF_FFFF — must reproduce CRC-32("123456789")
    // = 0xCBF43926 in ALL THREE models. The flint loop itself is
    // convention-neutral (init/xorout are driver-side); the byte gate's
    // `acc ^ uext(byte)` shape matches the standard byte-XOR convention,
    // and this anchor is the verification — never fudged.
    assert_eq!(crc_bitwise(POLY_IEEE, b"123456789"), IEEE_KNOWN_ANSWER);
    assert_eq!(crc_nibble(POLY_IEEE, b"123456789"), IEEE_KNOWN_ANSWER);
    assert_eq!(crc_table256(POLY_IEEE, b"123456789"), IEEE_KNOWN_ANSWER);

    // The exhaustive sweep: ALL 256 byte values × 256 distinct initial
    // states × several message lengths, messages built
    // programmatically so every byte value leads every length. Raw
    // (pre-xorout) states compared — the strictest form of the claim.
    let lens = [0usize, 1, 2, 7, 16, 64];
    for &len in &lens {
        for seed in 0..256u32 {
            let init = seed.wrapping_mul(0x9E37_79B9).rotate_left(16);
            for b in 0..=255u8 {
                let msg: Vec<u8> = (0..len)
                    .map(|i| b.wrapping_add((i as u8).wrapping_mul(157)))
                    .collect();
                let bitwise = crc_raw_bitwise(POLY_IEEE, init, &msg);
                assert_eq!(
                    crc_raw_nibble(init, &msg, true),
                    bitwise,
                    "nibble != bitwise (len {len}, seed {seed}, lead byte {b})"
                );
                assert_eq!(
                    crc_raw_table256(init, &msg, true),
                    bitwise,
                    "byte-table != bitwise (len {len}, seed {seed}, lead byte {b})"
                );
            }
        }
    }
}

// ── f483_r1b — the Castagnoli arm ───────────────────────────────────────
#[test]
fn f483_r1b_exhaustive_equivalence_castagnoli() {
    use r1::*;

    // The CRC-32C known answer (same driver convention, Castagnoli poly).
    assert_eq!(
        crc_bitwise(POLY_CASTAGNOLI, b"123456789"),
        CASTAGNOLI_KNOWN_ANSWER
    );
    assert_eq!(
        crc_nibble(POLY_CASTAGNOLI, b"123456789"),
        CASTAGNOLI_KNOWN_ANSWER
    );
    assert_eq!(
        crc_table256(POLY_CASTAGNOLI, b"123456789"),
        CASTAGNOLI_KNOWN_ANSWER
    );

    // The same exhaustive sweep at 0x82F6_3B78 — the nibble model here
    // uses the SEQUENTIAL second index (the source's `else None`
    // branch: the IEEE shortcut is refused for this polynomial).
    let lens = [0usize, 1, 2, 7, 16, 64];
    for &len in &lens {
        for seed in 0..256u32 {
            let init = seed.wrapping_mul(0x9E37_79B9).rotate_left(16);
            for b in 0..=255u8 {
                let msg: Vec<u8> = (0..len)
                    .map(|i| b.wrapping_add((i as u8).wrapping_mul(157)))
                    .collect();
                let bitwise = crc_raw_bitwise(POLY_CASTAGNOLI, init, &msg);
                assert_eq!(
                    crc_raw_nibble(init, &msg, false),
                    bitwise,
                    "nibble != bitwise (Castagnoli, len {len}, seed {seed}, lead byte {b})"
                );
                assert_eq!(
                    crc_raw_table256(init, &msg, false),
                    bitwise,
                    "byte-table != bitwise (Castagnoli, len {len}, seed {seed}, lead byte {b})"
                );
            }
        }
    }
}

// ── f483_r1c — the second-index-from-original-state clause ──────────────
#[test]
fn f483_r1c_second_index_from_original_state_is_load_bearing() {
    use r1::*;

    // Multi-lookup inputs (len ≥ 2): the correct IEEE derivation from
    // the ORIGINAL state stays bit-identical to the bitwise reference,
    // while BOTH tampers diverge on the overwhelming majority of inputs
    // (a count floor, not a hand-picked case — measured here, then
    // pinned).
    let lens = [2usize, 5, 16];
    let mut correct_checked = 0usize;
    let mut wrong_state_diverged = 0usize;
    let mut wrong_poly_diverged = 0usize;
    let mut castagnoli_checked = 0usize;
    for &len in &lens {
        for seed in 0..64u32 {
            let init = seed.wrapping_mul(0x9E37_79B9).rotate_left(16);
            for b in 0..=255u8 {
                let msg: Vec<u8> = (0..len)
                    .map(|i| b.wrapping_add((i as u8).wrapping_mul(157)))
                    .collect();

                // IEEE: correct == bitwise; tampers diverge.
                let reference = crc_raw_bitwise(POLY_IEEE, init, &msg);
                assert_eq!(
                    crc_raw_nibble(init, &msg, true),
                    reference,
                    "the correct original-state derivation must be bit-identical"
                );
                correct_checked += 1;
                if crc_raw_nibble_wrong_state(init, &msg) != reference {
                    wrong_state_diverged += 1;
                }

                // Castagnoli: the sequential form is correct; the
                // IEEE shortcut (the polynomial the source's gate
                // refuses) diverges.
                let reference_c = crc_raw_bitwise(POLY_CASTAGNOLI, init, &msg);
                assert_eq!(
                    crc_raw_nibble(init, &msg, false),
                    reference_c,
                    "the sequential second index must be bit-identical (Castagnoli)"
                );
                castagnoli_checked += 1;
                if crc_raw_nibble_ieee_shortcut_on_castagnoli(init, &msg) != reference_c {
                    wrong_poly_diverged += 1;
                }
            }
        }
    }

    // The clause is LOAD-BEARING: the wrong-state shortcut and the
    // wrong-poly shortcut each diverge on at least three quarters of
    // the inputs (measured floor — the residual is the coincidental
    // low-nibble agreement, not correctness of the tamper).
    assert!(
        wrong_state_diverged * 4 >= correct_checked * 3,
        "the wrong-state tamper diverged on only {wrong_state_diverged}/{correct_checked} inputs"
    );
    assert!(
        wrong_poly_diverged * 4 >= castagnoli_checked * 3,
        "the wrong-poly tamper diverged on only {wrong_poly_diverged}/{castagnoli_checked} inputs"
    );
}

// ── f483_r1d — the byte-input gate (the regime boundary) ────────────────
#[test]
fn f483_r1d_bit_stream_caller_keeps_the_bitwise_form() {
    use r1::*;

    // The bit-serial model is a CORRECT bit-granularity CRC: over the
    // bits of the known-answer message it reproduces the byte-fed
    // digest (the per-byte pre-XOR form and the LSB-first bit-serial
    // form are the same linear map — pinned, not assumed).
    let bits = bits_of(b"123456789");
    assert_eq!(bits.len(), 72);
    assert_eq!(crc_bits_bitwise(POLY_IEEE, &bits), IEEE_KNOWN_ANSWER);
    assert_eq!(
        crc_bits_bitwise(POLY_CASTAGNOLI, &bits),
        CASTAGNOLI_KNOWN_ANSWER
    );

    // The nibble rewrite consumes a WHOLE byte per call. Applied to the
    // bit-at-a-time caller it misreads every element as a byte and the
    // digests DIVERGE — this is the caller class the byte-input gate
    // refuses to rewrite ("only introduce a lookup when a byte feeds
    // the running checksum"). The gate is the regime boundary: a
    // non-byte-fed checksum KEEPS the bitwise form.
    for ieee in [true, false] {
        let misapplied = crc_bits_nibble_misapplied(ieee, &bits);
        let correct = crc_bits_bitwise(if ieee { POLY_IEEE } else { POLY_CASTAGNOLI }, &bits);
        assert_ne!(
            misapplied, correct,
            "the nibble rewrite must diverge on the bit-stream caller (ieee={ieee})"
        );
    }

    // A shorter stream diverges too — the wrongness is not a
    // long-message artifact.
    let short = bits_of(b"ab");
    for ieee in [true, false] {
        let misapplied = crc_bits_nibble_misapplied(ieee, &short);
        let correct = crc_bits_bitwise(if ieee { POLY_IEEE } else { POLY_CASTAGNOLI }, &short);
        assert_ne!(misapplied, correct, "short-stream divergence (ieee={ieee})");
    }
}

// ── f483_r1e — the one-cache-line layout law ────────────────────────────
#[test]
fn f483_r1e_one_cache_line_layout_law() {
    use r1::*;

    // 16 × u32 = 64 bytes: every entry in the same cache line (the
    // source's `define_data(id, 64, ...)` — the "Keep every entry in
    // the same 64-byte cache line" law, pinned as a memory-layout fact).
    assert_eq!(std::mem::size_of_val(&T4_IEEE), 64);
    assert_eq!(std::mem::size_of_val(&T4_CASTAGNOLI), 64);

    // The classic 256-entry byte table is 1024 bytes — 16× the nibble
    // table, four cache lines instead of one. The nibble table buys the
    // two-lookup form at one-sixteenth the footprint.
    assert_eq!(std::mem::size_of_val(&T256_IEEE), 1024);
    assert_eq!(std::mem::size_of_val(&T256_CASTAGNOLI), 1024);
    assert_eq!(
        std::mem::size_of_val(&T256_IEEE),
        16 * std::mem::size_of_val(&T4_IEEE),
        "the 256-entry table is 16× the nibble table"
    );
}
