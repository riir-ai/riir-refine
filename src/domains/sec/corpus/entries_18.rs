//! Entries slice 18 — Batch 558, the coldwave engine transcription sec
//! half (Plan 572 / Research 578): TWO suggest-only `Ffi` rules.
//!
//! R7a `flat-number-ffi-surface` — the foreign-FFI surface-shape design
//! law: a foreign library's shim takes numbers and arrays of numbers
//! (and opaque handles), so NO foreign structure is ever declared in
//! Rust; a #[repr(C)] struct mirror silently misreads when the foreign
//! side drifts (field insertion), the flat surface reads by declared
//! arity and refuses a mismatch loud.
//!
//! R7b `opaque-provenance-ffi-tile` — cross-FFI BYTES enter Rust only
//! through opaque provenance types the producer alone can construct:
//! the consumer trusts the bytes because only the producer wrote them
//! in the same program ("a tile is a type no other code can make or
//! change"); a raw-byte seam cannot tell baked from forged.)
//!
//! SOURCE: Coldwave-Engine/coldwave @
//! `3b7ef0aeff2dcfa2c81be47e9258709f6439642f` (v0.5.0 tip 2026-12-18;
//! Coldwave License = Apache-2.0 + no-game-engine-product clause —
//! transcription-only GO, ORIGINAL fixtures, decision content only,
//! outbound-PR empty by construction). Quotes verified verbatim at the
//! pin. DISCIPLINE.md §2: `unsafe is forbidden, with twelve named
//! exceptions`. `Box2D` shim: 'whose functions take numbers and arrays
//! of numbers, so no `Box2D` structure is ever declared in Rust'.
//! `Jolt` bargain: 'jolt.cpp is ours and takes numbers, arrays and a
//! handle Rust never looks into'. Tile law verbatim: 'a tile is a type
//! no other code can make or change' — the tile TYPE lives in
//! `frost_physics/src/recast.rs:62-64` (`pub(crate) struct
//! Tile(Vec<u8>)`, the doc 'One baked tile of a mesh: the bytes
//! `Detour` reads, as `vr_bake` wrote them'), NOT in ffi.rs — the
//! research note's
//! original cite was corrected at the reader sheet this session).
//! T0 re-clone `.raw/coldwave` HEAD == pin EXACT 2026-12-19 (this
//! lane). Fixtures: `../rust_perf/corpus/fixtures/b558_fixtures.rs`
//! (`f558_r7a_flat`: the struct mirror silently misreads the inserted
//! field, the flat surface reads v2 exactly and refuses a stale arity
//! loud; `f558_r7b_tile`: the raw seam accepts forged bytes, the opaque
//! type makes forgery outside the producer unrepresentable — the same
//! file carries the batch's other domains' arms). Detector none at
//! landing — the surface-shape and provenance laws are design-time
//! contracts a parse-only pass cannot bind (the B412 posture); the
//! corpus rows + fixtures are the authoritative model. Plan 572 /
//! Research 578. Batch 558.

use crate::domains::sec::{SecFamily, SecRule};

/// Data table, not logic — grows with distillation batches.
#[allow(clippy::too_many_lines)] // the corpus IS the data (the entries_16 posture)
pub(super) fn entries() -> Vec<SecRule> {
    vec![
        // ══ flat-number-ffi-surface (Ffi; suggest-only; Batch 558) ══
        SecRule {
            rule_id: "flat-number-ffi-surface".to_string(),
            sec_concept: "a foreign library's FFI surface takes NUMBERS and arrays of numbers \
(handles included), so no foreign structure is ever declared in Rust — a #[repr(C)] struct \
mirror silently misreads when the foreign side drifts (a field inserted mid-struct shifts every \
later read), while the flat surface reads by DECLARED ARITY, passes every field explicitly, and \
refuses a mismatched count loud. THE SOURCE (Coldwave-Engine/coldwave, Coldwave License @ pin \
`3b7ef0aeff2dcfa2c81be47e9258709f6439642f`; DISCIPLINE.md §2, the twelve named exceptions, \
verified at the pin): the `Box2D` bargain verbatim — 'That file calls one C file of ours, shim.c, \
whose functions take numbers and arrays of numbers, so no `Box2D` structure is ever declared in \
Rust'; the `Jolt` twin — 'jolt.cpp is ours and takes numbers, arrays and a handle Rust never looks \
into'; the shim's own header (frost_physics/src/ffi.rs:1-3) — 'This file is the crate's only \
unsafe: every function here is safe to call, and takes and returns plain numbers, so nothing of \
Box2D's is visible past it.' THE LAW: the struct mirror couples Rust's type layout to a foreign \
ABI the foreign side can change under it — drift is a SILENT misread (values land in the wrong \
fields), the flat surface makes the layout explicit at every call (arity + field order are \
caller-declared data), and an arity mismatch refuses instead of guessing. REGIME: any binding \
shim over a foreign library the team also owns or vendors (C/C++ engines, physics, codecs, \
navigation) where the ABI can drift across versions. ANTI-REGIMES: bindgen-generated mirrors \
regenerated IN THE SAME BUILD as the foreign headers (the generation step re-derives the layout, \
so drift is caught at compile time — the mirror is then a derived artifact, not a hand-held \
copy); frozen-ABI foreign libraries with a version contract; typed handles (the flat surface's \
own vocabulary). Rust shape: extern fns over scalars/arrays + a typed handle word; the arity \
check refuses loud before any read. Suggest-only (the surface is the design). Detector: none at \
landing (the mirror-vs-shape join needs build-graph history — the B412 posture). Fixture: \
`../rust_perf/corpus/fixtures/b558_fixtures.rs` f558_r7a_flat. Batch 558 / Plan 572 (Research \
578); coldwave @ `3b7ef0aeff2dcfa2c81be47e9258709f6439642f`. KINSHIPS: \
`out-param-manuallydrop-not-maybeuninit` (B325 — compose: THAT owns the init discipline when a \
struct out-param legitimately exists; THIS removes the struct surface at design time); \
`wire-decode-bounded-fieldwise-never-caller-pointer` (B439 — compose as the avoided consequence: \
the decode contract governs the sites where bytes DO cross; the flat surface is the sites where \
no structure ever does); `extern-fn-reference-param-to-pointer` (B325 — the param-type shape \
sibling); `arc-refcount-across-raw-boundary` (B325 — the custody regime over the handles the \
flat surface DOES pass)."
                .to_string(),
            buggy_code: r#"// BUGGY: the foreign struct is declared in Rust as a #[repr(C)]
// mirror. The foreign side ships v2 with a field INSERTED in the
// middle — the mirror reads v2 bytes through the v1 shape and
// silently gets the wrong values. ORIGINAL model; the law is cited
// to Coldwave-Engine/coldwave (DISCIPLINE.md §2) in sec_concept.
#![allow(dead_code)]

#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct ForeignMirrorV1 {
    a: u32,
    b: u32,
}

/// Foreign v2 bytes: [a=1, c=9, b=2] — `c` inserted between the mirror's fields.
fn foreign_v2_bytes() -> Vec<u8> {
    let mut b = Vec::new();
    b.extend_from_slice(&1u32.to_le_bytes());
    b.extend_from_slice(&9u32.to_le_bytes());
    b.extend_from_slice(&2u32.to_le_bytes());
    b
}

/// Reads v2 bytes through the v1 shape — every byte lands somewhere,
/// nothing checks that the shape is still true.
fn mirror_read(bytes: &[u8]) -> ForeignMirrorV1 {
    ForeignMirrorV1 {
        a: u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
        b: u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]),
    }
}

#[test]
fn the_mirror_silently_misreads_the_drifted_layout() {
    let m = mirror_read(&foreign_v2_bytes());
    assert_eq!(m.a, 1);
    assert_eq!(m.b, 9, "the mirror read the inserted field as b — silent wrong");
    assert_ne!(m.b, 2, "the real b is invisible to the mirror");
}
"#
            .to_string(),
            fixed_code: r#"// FIXED: the shim takes numbers by field — the caller passes the
// declared arity and the values; the layout is never overlaid. A v2
// buffer reads correctly; a mismatched count refuses loud.
#![allow(dead_code)]

/// Flat read: arity declared, fields passed explicitly, mismatch refuses.
fn flat_read(bytes: &[u8], n_fields: usize) -> Result<Vec<u32>, String> {
    if bytes.len() != n_fields * 4 {
        return Err(format!(
            "field count {n_fields} does not match the buffer of {} bytes; \
             nothing was read",
            bytes.len()
        ));
    }
    let mut fields = Vec::with_capacity(n_fields);
    for f in 0..n_fields {
        let o = f * 4;
        fields.push(u32::from_le_bytes([bytes[o], bytes[o + 1], bytes[o + 2], bytes[o + 3]]));
    }
    Ok(fields)
}

#[test]
fn the_flat_surface_reads_v2_exactly_and_refuses_a_stale_arity() {
    let mut v2 = Vec::new();
    v2.extend_from_slice(&1u32.to_le_bytes());
    v2.extend_from_slice(&9u32.to_le_bytes());
    v2.extend_from_slice(&2u32.to_le_bytes());
    assert_eq!(flat_read(&v2, 3).expect("v2 at its own arity"), vec![1, 9, 2]);
    let err = flat_read(&v2, 2).expect_err("stale arity refuses loud");
    assert!(err.contains("does not match"));
    // And the v1 buffer reads identically through the same surface.
    let mut v1 = Vec::new();
    v1.extend_from_slice(&1u32.to_le_bytes());
    v1.extend_from_slice(&2u32.to_le_bytes());
    assert_eq!(flat_read(&v1, 2).expect("v1"), vec![1, 2]);
}
"#
            .to_string(),
            family: SecFamily::Ffi,
        },
        // ══ opaque-provenance-ffi-tile (Ffi; suggest-only; Batch 558) ══
        SecRule {
            rule_id: "opaque-provenance-ffi-tile".to_string(),
            sec_concept: "cross-FFI BYTES enter Rust only through an opaque provenance type the \
producer alone can construct — the consumer trusts the bytes because only the producer wrote \
them in the same program, never because a check found something in them. THE SOURCE \
(Coldwave-Engine/coldwave, Coldwave License @ pin `3b7ef0aeff2dcfa2c81be47e9258709f6439642f`; \
DISCIPLINE.md §2 + frost_physics/src/recast.rs, verified at the pin): the tile law verbatim — \
'Detour trusts a tile's bytes, so the file hands it only bytes `Recast` wrote in the same program: \
a tile is a type no other code can make or change'; the type itself — `pub(crate) struct \
Tile(Vec<u8>)` with the doc 'One baked tile of a mesh: the bytes `Detour` reads, as `vr_bake` \
wrote them'; the only constructor is the bake path ('A Tile can only be made by bake, from \
bytes vr_bake wrote'), and the SAFETY comment at the FFI call binds the passed bytes to what \
the C++ side copies. THE LAW: provenance is enforced by the TYPE SYSTEM at construction time — \
the opaque struct's fields are private and no public constructor takes raw bytes, so a forged \
payload is unrepresentable at the consumer's signature; a raw-byte seam (the consumer takes \
&[u8]) cannot tell baked from forged and accepts anything. ADJACENT-DISTINCT COMPOSE \
(`wire-decode-bounded-fieldwise-never-caller-pointer`, B439): provenance-at-construction vs \
verify-at-decode — an opaque tile's payload that is STILL untrusted gets fieldwise-decoded under \
that rule; the two stack, never merge (the tile law buys trust for Detour's internal reads, not \
for foreign-hostile input). REGIME: any two-crate / two-language seam where one side BAKES \
structured bytes for the other to consume (navigation tiles, compiled artifacts, shader \
binaries, baked meshes). ANTI-REGIMES: bytes arriving from outside the trust boundary (use the \
decode-time rule — verify, never trust); a single-crate module where privacy is trivially \
auditable anyway (the law degenerates to normal encapsulation). Rust shape: the opaque struct \
with private fields + the single producer constructor + the consumer taking the opaque type. \
Suggest-only. Detector: none at landing (the construction-graph provenance needs cross-module \
history — the B412 posture). Fixture: `../rust_perf/corpus/fixtures/b558_fixtures.rs` \
f558_r7b_tile. Batch 558 / Plan 572 (Research 578); coldwave @ \
`3b7ef0aeff2dcfa2c81be47e9258709f6439642f`. KINSHIPS: `slot-token-serial-epoch-stale-foreign-\
refusal` (B439 — the token-PROVENANCE genus for HANDLES: issuance-bound tokens with \
Foreign/Stale refusals are the release-time sibling; THIS is the construction-time bytes axis); \
`arc-refcount-across-raw-boundary` (B325 — custody regimes, distinct); \
`wire-decode-bounded-fieldwise-never-caller-pointer` (B439 — the decode-time twin, adjacent-\
distinct compose above); `untrusted-download-verify-then-atomic-install` (B345 — the network-\
ingress pole, always verify-side)."
                .to_string(),
            buggy_code: r"// BUGGY: the raw-byte seam. Any caller can hand-craft bytes and the
// consumer cannot tell them from baked ones — a forged payload is
// accepted silently (here: a forged checksum the producer never
// wrote reads as valid). ORIGINAL model; the law is cited to
// Coldwave-Engine/coldwave (recast.rs / DISCIPLINE.md §2) in
// sec_concept.
#![allow(dead_code)]

/// The consumer takes raw bytes — provenance unknown, trust assumed.
fn consume_tile_bytes(bytes: &[u8]) -> u32 {
    bytes.iter().map(|b| u32::from(*b)).sum()
}

/// The producer's bake — but the seam cannot tell its output from any
/// other byte vector.
fn bake_payload(payload: &[u8]) -> Vec<u8> {
    payload.to_vec()
}

#[test]
fn the_raw_seam_cannot_tell_baked_from_forged() {
    let baked = bake_payload(&[7, 8, 9]);
    let forged = [1u8, 1, 1]; // an attacker's payload, never baked
    // Both pass the seam identically — nothing in the type or the
    // check separates producer bytes from attacker bytes.
    assert_eq!(consume_tile_bytes(&baked), consume_tile_bytes(&forged));
}
"
            .to_string(),
            fixed_code: r"// FIXED: the opaque provenance type — the struct's fields are private,
// the only constructor is the producer's bake, and the consumer's
// parameter is the opaque type. Forgery outside the producer is
// unrepresentable: there is no construction path from raw bytes to
// the type (the compile-time wall; the module privacy is the proof).
#![allow(dead_code)]

mod nav {
    /// One baked tile: the bytes the consumer reads, as the producer
    /// wrote them. Private fields — no public constructor, no mutators.
    pub struct Tile {
        counts: [u32; 2],
        payload: Vec<u8>,
    }

    /// The producer: bake writes the counts and the payload together —
    /// the ONLY way a Tile comes to exist.
    pub fn bake(payload: &[u8]) -> Tile {
        Tile {
            counts: [payload.len() as u32, payload.iter().map(|b| u32::from(*b)).sum()],
            payload: payload.to_vec(),
        }
    }

    /// The consumer trusts the tile because of WHERE it came from —
    /// only the producer could have made one, in the same program.
    pub fn consume_sum(tile: &Tile) -> u32 {
        debug_assert_eq!(tile.counts[0], tile.payload.len() as u32);
        tile.counts[1]
    }
}

#[test]
fn forgery_outside_the_producer_is_unrepresentable() {
    let tile = nav::bake(&[7, 8, 9]);
    assert_eq!(nav::consume_sum(&tile), 24);
    // The compile-time wall (documented; it does not compile):
    // let forged = nav::Tile { counts: [3, 3], payload: vec![1, 1, 1] };
    //   ^^^ error[E0616]: field `counts` of struct `Tile` is private
    // The only Tiles that exist are the ones bake made.
    assert_eq!(nav::consume_sum(&nav::bake(&[1, 1, 1])), 3);
}
"
            .to_string(),
            family: SecFamily::Ffi,
        },
    ]
}
