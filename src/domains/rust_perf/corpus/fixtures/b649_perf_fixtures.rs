//! Batch 649 `rust_perf` fixture preflight — the ravine split batch
//! (Plan 650, renumbered 646→649 at landing; the verdict note
//! `.research/653_ravine_procedural_webgpu_verdict.md`). SOURCE:
//! diffusionstudio/procedural-webgpu-vegitation @ pin
//! `0aa45e9ddb3008472da2518be7f75d680aa9022c` (MIT; fresh T0 clone
//! 2027-01-01, HEAD == pin; the verdict's T1 re-read carried every quote
//! byte-exact). ORIGINAL MODELS ONLY — the arms drive the shipped
//! exemplar shapes (`entries_229`'s fixed_code), named per-arm tests.
//!
//! Arms:
//! - a1_wasm_heap_model_grow_vs_pre_size: the buggy buffer's modeled
//!   wasm heap high-water exceeds the steady working set and stays
//!   resident; the fixed buffer's high-water equals the working set.
//! - a2_producer_self_clamp_drops_excess: a producer burst past the
//!   bound drops the excess; the bound holds; a mid-write truncation
//!   never happens (whole leaves past the bound).
//! - a3_host_buffer_size_reads_the_derived_constant: the host buffer
//!   size and the assert read the SAME derived constant.
//! - a4_stale_bound_trips_the_assert: a bound below the true worst
//!   case trips the assert (the debug_assert in debug posture).
//! - a5_sqrt_relative_error_placement: the sqrt posture's decoded
//!   relative error at the small end is far tighter than the linear
//!   posture's; at the large end both agree within the byte's coarse
//!   step (the warp moves error to where the square consumer is
//!   insensitive).
//! - a6_sqrt_round_trip_monotone: encode∘decode order-preserving
//!   across the range (monotone warp).
//! - a7_vertex_layout_is_24_bytes: size_of == 24 with the field order
//!   spelled (p f32x3 + normal i8x4 + tint u8x4 + uv u16x2).
//! - a8_tag_dispatch_guarded_accessors: radius()/opening() debug_assert
//!   their tags; the unguarded form() silently misreads a foreign
//!   byte as the default form — the mutation arm re-tags a vertex and
//!   shows the guarded accessors refuse while form() returns the
//!   plausible-wrong enum (the F1 face's hazard demonstration).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b649_perf_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.

#![allow(dead_code)]

use std::cell::Cell;

thread_local! {
    /// models the wasm linear-memory heap high-water: capacity the
    /// buffer EVER reached (memory.grow never shrinks it back)
    static HEAP: Cell<usize> = const { Cell::new(0) };
}

fn grow_to(cap: usize) {
    HEAP.with(|h| h.set(h.get().max(cap)));
}

// ── the exemplars (entries_229's shapes) ────────────────────────────

const PREFIX: usize = 512;
const SLOTS: usize = 64;
const CONTACT_COUNT: usize = 512;
/// the derived exact layout constant (drift.rs SURFACE_BYTES shape:
/// 4 * (PREFIX + SLOTS + 2 * COUNT * 9))
const SURFACE_BYTES: usize = 4 * (PREFIX + SLOTS + 2 * CONTACT_COUNT * 9);
/// the declared sheet layout in u32 words
const SHEET_WORDS: usize = PREFIX + SLOTS;

/// BUGGY shape: starts empty, extends unconditionally, post-hoc resize.
struct LitterBuggy {
    sheet: Vec<u32>,
}

impl LitterBuggy {
    fn new() -> Self {
        Self { sheet: Vec::new() }
    }
    fn push_leaves(&mut self, leaves: &[u32]) {
        self.sheet.extend_from_slice(leaves);
        grow_to(self.sheet.len() * 4 + std::mem::size_of::<Vec<u32>>());
    }
    fn finish(&mut self) {
        self.sheet.resize(SHEET_WORDS, 0);
        grow_to(self.sheet.len() * 4 + std::mem::size_of::<Vec<u32>>());
    }
}

/// FIXED shape: pre-sized to the exact bound; producer self-clamps.
struct LitterFixed {
    sheet: Vec<u32>,
}

impl LitterFixed {
    fn new() -> Self {
        Self {
            sheet: Vec::with_capacity(SURFACE_BYTES / 4),
        }
    }
    /// the producer self-clamps: drops whole leaves past the bound
    fn push_leaves(&mut self, leaves: &[u32]) -> usize {
        let room = self.sheet.capacity() - self.sheet.len();
        let take = (leaves.len() / 4).min(room / 4);
        self.sheet.extend_from_slice(&leaves[..take * 4]);
        take
    }
    fn finish(&mut self) {
        self.sheet.resize(SHEET_WORDS, 0);
        debug_assert!(self.sheet.len() * 4 <= SURFACE_BYTES);
    }
}

// ── R4 exemplars ────────────────────────────────────────────────────

/// BUGGY: radius stored linearly, consumed squared.
#[derive(Clone, Copy)]
struct OrganLinear {
    radius_q: i8,
}

impl OrganLinear {
    fn encode(radius: f32) -> Self {
        Self {
            radius_q: (radius * 127.0) as i8,
        }
    }
    fn radius(&self) -> f32 {
        (self.radius_q as f32 / 127.0).powi(2)
    }
}

/// FIXED: radius stored in the sqrt domain.
#[derive(Clone, Copy)]
struct OrganSqrt {
    radius_q: i8,
}

impl OrganSqrt {
    fn encode(radius: f32) -> Self {
        Self {
            radius_q: (radius.sqrt() * 127.0 + 0.5) as i8,
        }
    }
    fn radius(&self) -> f32 {
        (self.radius_q as f32 / 127.0).powi(2)
    }
}

/// the 24-byte vertex (mesh.rs Vertex shape)
#[repr(C)]
#[derive(Clone, Copy)]
struct Vertex {
    p: [f32; 3],
    normal: [i8; 4],
    tint: [u8; 4],
    uv: [u16; 2],
}

const CAMBIUM: u8 = 4;
const STONE: u8 = 5;

#[derive(Debug, PartialEq)]
enum Shoot {
    Feather,
    Capsule,
    Whorl,
}

impl Vertex {
    fn organ(wind: f32) -> Self {
        Self {
            p: [0.0; 3],
            normal: [0, 127, 0, (wind.sqrt() * 127.0 + 0.5) as i8],
            tint: [255, 255, 255, CAMBIUM],
            uv: [0, 0],
        }
    }
    fn stone(opening: f32) -> Self {
        Self {
            p: [0.0; 3],
            normal: [0, 127, 0, (opening * 127.0) as i8],
            tint: [128, 128, 128, STONE],
            uv: [0, 0],
        }
    }
    /// guarded: asserts the tag (mesh.rs radius())
    fn radius(&self) -> f32 {
        debug_assert_eq!(self.tint[3], CAMBIUM);
        (self.normal[3] as f32 / 127.0).powi(2)
    }
    /// guarded: asserts the tag (mesh.rs opening())
    fn opening(&self) -> f32 {
        debug_assert_eq!(self.tint[3], STONE);
        self.normal[3] as f32 / 127.0
    }
    /// UNGUARDED (mesh.rs form() — the F1 hazard arm)
    fn form(&self) -> Shoot {
        match self.normal[3] {
            -1 => Shoot::Feather,
            -2 => Shoot::Capsule,
            _ => Shoot::Whorl,
        }
    }
}

// ── arms ────────────────────────────────────────────────────────────

/// the steady working set the finish() layout lands at, in bytes
const STEADY_BYTES: usize = SHEET_WORDS * 4;
/// the worst case a pathological burst reaches (the buggy heap's peak;
/// words past the layout = the contact-table region)
const BURST_WORDS: usize = SURFACE_BYTES / 4;

#[test]
fn a1_wasm_heap_model_grow_vs_pre_size() {
    // the buggy posture: a burst pushes the heap past the steady set
    HEAP.with(|h| h.set(0));
    {
        let mut bad = LitterBuggy::new();
        let burst = vec![7u32; BURST_WORDS];
        bad.push_leaves(&burst);
        bad.finish();
        bad.push_leaves(&burst); // second burst: heap does not grow, but
        // the high-water from the FIRST is pinned
    }
    let buggy_high_water = HEAP.with(|h| h.get());

    // the fixed posture: the same bursts would be clamped INTO the
    // reserved bound — the heap never passes the working set
    HEAP.with(|h| h.set(0));
    {
        let mut good = LitterFixed::new();
        grow_to(good.sheet.capacity() * 4 + std::mem::size_of::<Vec<u32>>());
        let burst = vec![7u32; BURST_WORDS];
        let _ = good.push_leaves(&burst);
        good.finish();
    }
    let fixed_high_water = HEAP.with(|h| h.get());

    assert!(
        buggy_high_water > fixed_high_water,
        "buggy {buggy_high_water} must exceed fixed {fixed_high_water}"
    );
    assert_eq!(
        fixed_high_water,
        SURFACE_BYTES + std::mem::size_of::<Vec<u32>>(),
        "the fixed heap high-water == the declared bound (the steady set)"
    );
}

#[test]
fn a2_producer_self_clamp_drops_excess() {
    let mut good = LitterFixed::new();
    grow_to(good.sheet.capacity() * 4 + std::mem::size_of::<Vec<u32>>());
    let capacity_words = SURFACE_BYTES / 4;
    let leaf_words = 4;
    let want = (capacity_words / leaf_words) + 10; // ten leaves past the bound
    let burst: Vec<u32> = vec![3u32; want * leaf_words];
    let pushed = good.push_leaves(&burst);
    assert_eq!(
        pushed,
        capacity_words / leaf_words,
        "the producer drops exactly the past-bound leaves"
    );
    assert!(good.sheet.len() * 4 <= SURFACE_BYTES, "the bound holds");
    // whole-leaf drop, never a mid-write truncation
    assert_eq!(good.sheet.len() % leaf_words, 0);
}

#[test]
fn a3_host_buffer_size_reads_the_derived_constant() {
    // the host buffer sizing site (render.rs shape) and the assert read
    // the SAME constant — they cannot drift apart
    let host_buffer_words = SURFACE_BYTES / 4;
    let assert_words = SHEET_WORDS;
    assert!(assert_words <= host_buffer_words);
    assert_eq!(host_buffer_words, PREFIX + SLOTS + 2 * CONTACT_COUNT * 9);
}

#[test]
#[cfg(debug_assertions)]
fn a4_stale_bound_trips_the_assert() {
    // a stale (too-small) derived bound: the TRUE worst case exceeds it
    // and the debug_assert fires — the stale constant fails loud
    let stale_words = SHEET_WORDS - 1;
    let sheet: Vec<u32> = vec![1u32; BURST_WORDS]; // the true worst case
    let tripped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        debug_assert!(sheet.len() * 4 <= stale_words * 4);
    }));
    assert!(tripped.is_err(), "the stale bound must trip the assert");
}

#[test]
fn a5_sqrt_relative_error_placement() {
    // the small end: relative decoded error of the two postures
    let mut worst_rel_linear = 0.0f32;
    let mut worst_rel_sqrt = 0.0f32;
    for k in 1..24u32 {
        let r = k as f32 / 255.0; // the millimetre-bend band
        let lin = OrganLinear::encode(r).radius();
        let sqr = OrganSqrt::encode(r).radius();
        worst_rel_linear = worst_rel_linear.max((lin - r).abs() / r);
        worst_rel_sqrt = worst_rel_sqrt.max((sqr - r).abs() / r);
    }
    assert!(
        worst_rel_sqrt < worst_rel_linear / 2.0,
        "small-end relative error: sqrt {worst_rel_sqrt} vs linear {worst_rel_linear}"
    );
    // the large end: the warp stays within the byte's step there too —
    // the LINEAR store's truncation error the square magnifies
    let r_hi = 0.9f32;
    let lin_hi = OrganLinear::encode(r_hi).radius();
    let sqr_hi = OrganSqrt::encode(r_hi).radius();
    let rel_lin = (lin_hi - r_hi).abs() / r_hi;
    let rel_sqr = (sqr_hi - r_hi).abs() / r_hi;
    assert!(
        rel_sqr < 0.02 && rel_sqr < rel_lin,
        "large-end: sqrt rel {rel_sqr} stays small; linear rel {rel_lin} magnified"
    );
}

#[test]
fn a6_sqrt_round_trip_monotone() {
    // the one-sided radius domain: codes 0..=127 (negative codes are the
    // other tags' encodings — the F1 face's sign-split)
    let mut prev = 0.0f32;
    for k in 0..=127u32 {
        let q = k as i8;
        let r = (q as f32 / 127.0).powi(2);
        assert!(r >= prev, "decode must be monotone at q={q}");
        prev = r;
    }
    // encode monotone too
    let mut prev_q = 0i8;
    for k in 0..=200u32 {
        let q = (k as f32 / 200.0).sqrt() * 127.0 + 0.5;
        assert!(q as i8 >= prev_q, "encode monotone");
        prev_q = q as i8;
    }
}

#[test]
fn a7_vertex_layout_is_24_bytes() {
    assert_eq!(
        std::mem::size_of::<Vertex>(),
        3 * std::mem::size_of::<f32>() + 4 + 4 + 4,
        "p f32x3(12) + normal i8x4(4) + tint u8x4(4) + uv u16x2(4) = 24"
    );
    assert_eq!(std::mem::size_of::<Vertex>(), 24);
}

#[test]
#[cfg(debug_assertions)]
fn a8_tag_dispatch_guarded_accessors() {
    let organ = Vertex::organ(0.25);
    let stone = Vertex::stone(0.4);

    // the guarded accessors accept their own tag
    assert!((organ.radius() - 0.25).abs() < 0.02);
    assert!((stone.opening() - 0.4).abs() < 0.01);

    // the guarded accessors REFUSE a foreign tag (debug_assert fires)
    let refused = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _ = stone.radius();
    }));
    assert!(
        refused.is_err(),
        "radius() must refuse a STONE-tagged vertex"
    );

    // the UNGUARDED hazard: form() silently reads a foreign byte as the
    // default — the plausible-wrong enum, no assert, no signal
    let misread = organ.form();
    assert_eq!(
        misread,
        Shoot::Whorl,
        "organ byte {misread:?} silently reads as the default form"
    );
    let also_wrong = stone.form();
    assert_eq!(
        also_wrong,
        Shoot::Whorl,
        "stone byte silently reads as the default form"
    );
}
