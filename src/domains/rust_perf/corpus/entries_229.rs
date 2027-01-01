//! Entries slice 229 — Batch 649 (Plan 650, renumbered 646→649 at landing:
//! the plan's title had allocated "Batch 646", which the mr-boxington
//! landing [Plan 652, `entries_227`] already took 2026-12-29; the batch
//! numbering is global and monotonic).
//!
//! The ravine (`diffusionstudio/procedural-webgpu-vegitation`) split
//! batch's `rust_perf` half — TWO rules: R3 `wasm-arena-pre-size-exact-bound`
//! (allocation; the wasm linear-memory form of the exact-bound buffer) and
//! R4 `sqrt-domain-packed-channel-quantize` (layout; the perceptual-warp
//! quantization) with F1 (the tag-dispatched fourth byte) folded as a
//! count-neutral FACE on R4.
//!
//! The shader half (`two-phase-wrapped-advection` and
//! `analytic-cubic-bspline-two-linear-taps`) rides `shader_perf/corpus.rs`;
//! the kernel faces (`entries_gpu_208` parcel-splat instance,
//! `entries_gpu_148` log-spaced-bin instance) and the `entries_143`
//! clamp-pole face ride their owners; C1/C2 adjudicated to faces at T2
//! (deltas thin — the plan's conditional bar).
//!
//! SOURCE: `github.com/diffusionstudio/procedural-webgpu-vegitation` at
//! PIN `0aa45e9ddb3008472da2518be7f75d680aa9022c` (MIT; fresh T0 clone on
//! amo 2027-01-01, `rev-parse HEAD` == pin EXACT; the verdict's T1 re-read
//! 2026-12-30 [zed-amo-i650] carried every quote byte-exact at the pin and
//! this batch re-verified the quoted sites before authoring). Verdict: YES
//! B− (`.research/653_ravine_procedural_webgpu_verdict.md`, gate session
//! `688e9629-6efd-4702-8caf-f32a46160d4f`).
//!
//! Dedup greps re-run at landing HEAD `8450d2ba`: the wasm-never-shrinks
//! axis has ZERO owners (`entries_06`'s bounded-pool family and its
//! Batch-550 vegetation face are the compose targets, `entries_01`
//! vec-with-capacity the generic axis); the sqrt-domain quantize axis has
//! ZERO owners (`entries_220` f64-interior, `entries_126` morton,
//! `entries_153` scale-normalize are adjacent — none quantizes in a warped
//! domain); `advection | two-phase | b-spline.*tap | cubic.*reconstruction`
//! zero hits in `shader_perf`. Suggestion-only, `bench_spec: None` for both
//! rules (R3's win metric is the wasm heap high-water —
//! NotBenchable-by-platform; R4's win metric is quantization-error
//! placement — NotBenchable-by-domain). Fixture preflight:
//! `corpus/fixtures/b649_perf_fixtures.rs`, standalone-compiled and
//! executed debug AND -O, zero warnings.

use crate::domains::rust_perf::PerfRule;

pub(super) fn entries() -> Vec<PerfRule> {
    vec![
        wasm_arena_pre_size_exact_bound(),
        sqrt_domain_packed_channel_quantize(),
    ]
}

/// R3 — the wasm linear-memory exact-bound form.
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
fn wasm_arena_pre_size_exact_bound() -> PerfRule {
    PerfRule {
        rule_id: "wasm-arena-pre-size-exact-bound".to_string(),
        name: "under wasm linear memory — where `memory.grow` never shrinks, so the heap high-water IS the resident footprint — every arena/sheet/film buffer is PRE-SIZED to its exact declared bound at construction and the producer SELF-CLAMPS (`count.min(bound - len)`, `resize(exact, 0)` after the variable-length extend) so the buffer never grows past the bound: dead backing blocks between a grown-from-small buffer's high-water and the working set are permanent there, and the bound is a test-asserted contract (`debug_assert!(len * 4 <= SURFACE_BYTES)`), not a hint".to_string(),
        category: "allocation".to_string(),
        buggy_code: r#"// BUGGY: the sheets start small and grow. On native targets the
// allocator returns the freed pages, so the transient peaks cost
// little; under wasm linear memory every growth EXTENDS the heap
// permanently (memory.grow never shrinks), so a buffer that grew to
// its worst case once pins those pages for the process lifetime --
// the delta between the high-water and the steady working set is
// dead, resident, forever. Nothing bounds the growth either: the
// producer appends unconditionally.
#![allow(dead_code)]

const PREFIX: usize = 512;
const SLOTS: usize = 64;
const SURFACE_BYTES: usize = 4 * (PREFIX + SLOTS + 512);

struct Litter {
    sheet: Vec<u32>,
}

impl Litter {
    fn new() -> Self {
        // grows from 0: the heap learns the worst case the hard way
        Self { sheet: Vec::new() }
    }

    fn push_leaves(&mut self, leaves: &[u32]) {
        self.sheet.extend_from_slice(leaves);
    }

    fn finish(&mut self) {
        // post-hoc resize may SHRINK the logical length but the
        // capacity the extends already bought stays resident
        self.sheet.resize(PREFIX + SLOTS, 0);
    }

    fn bound_ok(&self) -> bool {
        self.sheet.len() * 4 <= SURFACE_BYTES
    }
}
"#
        .to_string(),
        fixed_code: r#"// FIXED: pre-size to the EXACT declared bound at construction; the
// variable-length extend happens INSIDE the reserved space, the fill
// resize lands at the exact layout, and the producer SELF-CLAMPS its
// per-call count so the bound can never be exceeded (a count the
// bound cannot take is dropped, never grown into). The bound is
// asserted at the end of every build and pinned by a test, so a stale
// constant fails loud instead of either leaking (bound too small,
// debug_assert fires) or wasting (bound too large, dead pages).
#![allow(dead_code)]

const PREFIX: usize = 512;
const SLOTS: usize = 64;
const SURFACE_BYTES: usize = 4 * (PREFIX + SLOTS + 512);

struct Litter {
    sheet: Vec<u32>,
}

impl Litter {
    fn new() -> Self {
        // the exact BOUND reserved ONCE at construction (the full
        // sheet: layout words + the contact-table region)
        Self {
            sheet: Vec::with_capacity(SURFACE_BYTES / 4),
        }
    }

    /// the producer self-clamps: drops what the bound cannot take
    fn push_leaves(&mut self, leaves: &[u32]) {
        let room = self.sheet.capacity() - self.sheet.len();
        self.sheet.extend_from_slice(&leaves[..leaves.len().min(room)]);
    }

    fn finish(&mut self) {
        self.sheet.resize(PREFIX + SLOTS, 0);
        debug_assert!(self.sheet.len() * 4 <= SURFACE_BYTES);
    }

    fn bound_ok(&self) -> bool {
        self.sheet.len() * 4 <= SURFACE_BYTES
    }
}
"#
        .to_string(),
        context_notes: Some("Grade B− suggestion-only, NotBenchable-by-platform (the win metric is the wasm heap high-water vs the steady working set — no native validator hosts linear-memory economics; the fixture models the grow-vs-never-shrink behavior). SOURCE: diffusionstudio/procedural-webgpu-vegitation (\"ravine\") @ `0aa45e9ddb3008472da2518be7f75d680aa9022c` (MIT; fresh T0 clone 2027-01-01, HEAD == pin; the verdict's T1 re-read carried every quote byte-exact). THE LAW, atom by atom: (1) the platform premise — wasm linear memory grows in pages via memory.grow and NEVER shrinks; a buffer that grew once to its worst case pins those pages for the process lifetime, so the delta between the high-water and the steady working set is dead resident bytes (the native allocator returns them — this is the platform-specific urgency, the narrow form the plan pinned); (2) the pre-size form — `Vec::with_capacity(SURFACE_BYTES / 4)` at construction (drift.rs:18,23 `contact_sheet`: 'let mut sheet = Vec::with_capacity(SURFACE_BYTES / 4);' where SURFACE_BYTES is the DERIVED exact layout constant, drift.rs:23 `pub const SURFACE_BYTES: usize = 4 * (PREFIX + SLOTS + 2 * COUNT * 9);`) and `Vec::with_capacity(LIMIT)` (lens.rs:59, the Port::default drops vec); (3) the producer SELF-CLAMP — the variable-length producer drops what the bound cannot take instead of growing into it: lens.rs:67 verbatim 'for _ in 0..count.min(LIMIT - self.drops.len())' (the scatter loop bound is the remaining room), and the post-extend fill resize lands at the exact layout (`sheet.resize(PREFIX + SLOTS, 0)` — drift.rs:40; resize may SHRINK the logical length but the pre-sized capacity means the extends never bought new pages); (4) the bound is a CONTRACT asserted at every build — drift.rs:47 `debug_assert!(sheet.len() * 4 <= SURFACE_BYTES);` — and pinned by the buffer-cap tests (tests.rs:648/684/704 the three 256 MiB caps: mesh verts × stride, index slices, the roots table — every GPU-visible buffer asserted under the platform bound, never trusted); (5) the render-side buffers size FROM THE SAME CONSTANTS: render.rs:1452 litter buffer `size: crate::drift::SURFACE_BYTES as u64`, render.rs:1507 film buffer `size: (6 * crate::lens::LIMIT * std::mem::size_of::<Vertex>()) as u64` — host and GPU declarations cannot drift apart because both spell the constant. THE STALE-CONSTANT ANTI-REGIME (load-bearing): a hard-coded bound goes stale — the source derives every bound from its layout constants (PREFIX+SLOTS+COUNT arithmetic, LIMIT × 6 × 24 B vertex) and ASSERTS; a port that spells a magic number either wastes pages or trips the assert; the rule requires the derived-constant + assertion pair. DECISION CONTENT: pre-size at CONSTRUCTION (first activation — the first use still pays, but once, exactly); self-clamp at the PRODUCER (the drop is at the count level, never a mid-write truncation — the lens scatter skips whole leaves past the bound); derive the bound from the LAYOUT constants (never a magic number); assert + test the bound (the debug_assert AND the 256 MiB caps are the pair). KINSHIPS (both directions, re-grepped at landing HEAD `8450d2ba`): compose `bounded-batch-buffer-pool` (entries_06 — the retention-cap pool family; its Batch-550 vegetation face ['allocate on first activation and retain bounded storage across restarts', worlds/landscape-engine/docs/vegetation-performance.md] is the LAZY-ACTIVATION twin: that face decides WHEN the first allocation happens, THIS rule decides the SIZE the first allocation takes — compose, never merge); the generic `vec-with-capacity` (entries_01) owns the with_capacity habit across the corpus — the NARROW wasm-never-shrinks justification is what this rule adds, not the habit; compose `frame-command-arena-overflow-typed-grow-not-silent-drop` (entries_143 — the OPPOSITE pole of the fixed-arena axis: that rule GROWS the arena with a typed event when the worst case was under-declared, THIS rule pre-sizes so the grow arm never fires — the two-regime pair, the clamp pole cited both directions; the C2 face on entries_143 carries the GPU side); `wal-bulk-write-defers-auto-checkpoint-growth-keyed-valve` (entries_39 — growth-KEYED checkpoint policy, a different growth axis); distinct from `reserve-then-commit-capacity-accounting` (entries_58 — admission accounting over reservations, not construction-time sizing); distinct from `restore-via-cow-clone-not-copy` (entries_83 — the restore ladder). REGIME: wasm32 targets (web demos, browser-hosted sims, emscripten-class embeds) with arena/sheet/film buffers of DECLARED layout — anything where the heap high-water is the footprint; native targets keep the rule as a peak-footprint discipline but lose the never-shrinks urgency (anti-regime: a native-only hot loop where allocator reuse makes the pre-sizing dead weight; an UNBOUNDED producer with no declared bound — nothing to pre-size, the rule needs the constant). Fixture: `fixtures/b649_perf_fixtures.rs` (a1 the grow-vs-pre-size heap-model arm: the buggy buffer's modeled heap high-water exceeds the steady set and stays, the fixed buffer's high-water equals the working set; a2 the self-clamp arm: a producer burst past the bound drops whole leaves, the bound holds, no mid-write truncation; a3 the derived-constant arm: host buffer size == the same constant the assert reads; a4 the stale-bound mutation arm: a bound below the true worst case trips the assert). Plan 650 (batch renumbered 646→649 at landing — the title's 646 was the mr-boxington landing's number) / Research 653 (verdict, gate session `688e9629-6efd-4702-8caf-f32a46160d4f`). Batch 649.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
    }
}

/// R4 — the perceptual-warp quantization (the sqrt-domain packed channel),
/// with F1 (the tag-dispatched fourth byte) folded as a count-neutral face.
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
fn sqrt_domain_packed_channel_quantize() -> PerfRule {
    PerfRule {
        rule_id: "sqrt-domain-packed-channel-quantize".to_string(),
        name: "quantize a non-uniformly-scaled scalar in a MONOTONE WARP that flattens the consumer's sensitivity — the packed channel stores sqrt(value) (encode `(wind.sqrt() * 127. + 0.5) as i8`) and the accessor decodes with the square (`(self.normal[3] as f32 / 127.).powi(2)`): uniform i8 steps in the sqrt domain land fine steps at the small-value end where the decoded square is exact and coarse steps at the large end where the consumer's own squaring makes it insensitive — the same byte carries millimetre organ bends and the full excursion of a palm leaf".to_string(),
        category: "layout".to_string(),
        buggy_code: r#"// BUGGY: the bend radius is quantized LINEARLY into the i8 channel
// but CONSUMED as a square (the mesh displacement scales with r^2).
// Linear steps spend the byte's resolution uniformly in r, so the
// small radii -- the millimetre bends of twigs and leaf stalks --
// get exactly the same absolute step as the full palm-leaf
// excursion, and after the square the decoded value's RELATIVE
// error is smallest exactly where it matters least.
#![allow(dead_code)]

#[derive(Clone, Copy)]
struct Organ {
    /// r stored linearly, scaled to the byte
    radius_q: i8,
}

impl Organ {
    fn encode(radius: f32) -> Self {
        Self { radius_q: (radius * 127.0) as i8 }
    }
    /// the mesh reads r^2 (displacement scales with the square)
    fn radius(&self) -> f32 {
        (self.radius_q as f32 / 127.0).powi(2)
    }
}
"#
        .to_string(),
        fixed_code: r#"// FIXED: store the SQRT. Encode (wind.sqrt() * 127. + 0.5) as i8
// and decode (q / 127).powi(2): the byte's uniform steps now live in
// the sqrt domain, so small radii get proportionally finer absolute
// steps in r, and the square at decode undoes the warp exactly.
// The +0.5 rounds-to-nearest on the encode side. The vertex stays
// 24 bytes (p f32x3 + normal i8x4 + tint u8x4 + uv u16x2) -- the
// warp buys precision INSIDE the byte, never a wider field.
#![allow(dead_code)]

#[derive(Clone, Copy)]
struct Organ {
    /// sqrt(r) stored, scaled to the byte
    radius_q: i8,
}

impl Organ {
    fn encode(radius: f32) -> Self {
        Self { radius_q: (radius.sqrt() * 127.0 + 0.5) as i8 }
    }
    /// the mesh reads r^2; the warp makes the byte's steps uniform
    /// where the square is consumed
    fn radius(&self) -> f32 {
        (self.radius_q as f32 / 127.0).powi(2)
    }
}
"#
        .to_string(),
        context_notes: Some("Grade B− suggestion-only, NotBenchable-by-domain (the win metric is quantization-ERROR PLACEMENT across the value range — a precision/quality axis no wall-clock validator hosts; the fixture measures relative decoded error at small vs large values, both postures). SOURCE: diffusionstudio/procedural-webgpu-vegitation (\"ravine\") @ `0aa45e9ddb3008472da2518be7f75d680aa9022c` (MIT; fresh T0 clone 2027-01-01, HEAD == pin; quotes re-verified before authoring). THE LAW, atom by atom: (1) the consumer-sensitivity premise — the packed value is consumed NON-LINEARLY (the organ-bend radius drives mesh displacement as r², mesh.rs:95 `(self.normal[3] as f32 / 127.).powi(2)`), so uniform steps in the RAW domain are wasted at the insensitive end and starved at the sensitive end; (2) the warp — the ENCODE applies the consumer's inverse: `(wind.sqrt() * 127. + 0.5) as i8` (mesh.rs:64), storing sqrt(r) so the byte's 128 positive steps are uniform in sqrt-space; (3) the decode is the consumer's own non-linearity — `.powi(2)` at the accessor (mesh.rs:95) undoes the warp EXACTLY (the round-trip r → √r → byte → r̂ has bounded relative error uniform across the range, vs the linear form whose absolute error is uniform and whose relative error concentrates at the small end); (4) the encode +0.5 is round-to-nearest before the integer cast; (5) THE VERTEX LAYOUT is 24 BYTES (mesh.rs:46-53 `#[repr(C)]` Vertex: p [f32;3] + normal [i8;4] + tint [u8;4] + uv [u16;2] = 12+4+4+4) — never say 16; the warp buys precision INSIDE the existing byte, never a wider field; (6) the in-source reason verbatim (mesh.rs:62-63): 'Preserve millimetre bends on small organs using the same byte as the full excursion of a palm leaf.' — the SAME byte must carry 3 mm twig bends and a palm leaf's full excursion; linear encoding gives the twig the same absolute step as the leaf; sqrt encoding gives the twig proportionally fine steps. THE WARP FAMILY (one law, many monotone consumers): the sqrt warp serves a squaring consumer; the log warp serves multiplicative sensitivity (the log-spaced depth-bin key of the batch's kernel face — `4095.-694.*log2(1.+dist/0.14)` — bins distances so bin width ≪ resolved-bubble radius near the lens; compose-cite, same flattened-sensitivity law on the binning axis); the choice of warp = the consumer's own transfer function inverted. DECISION CONTENT: read the CONSUMER first (the warp is the consumer's inverse — no consumer non-linearity, no warp); monotone warp only (ordering and zero preserved — a warp that folds the domain breaks comparisons); round-to-nearest at the encode (+0.5); the decode is the CONSUMer's existing non-linearity, never an extra warp added at read time. ANTI-REGIMES: consumers that read the RAW value linearly (no non-linearity to flatten — the encode cost buys nothing); signed ranges (sqrt is one-sided — the source's other channels handle signs by tag-dispatch, see the F1 face); arithmetic SUMS over decoded values (per-value relative error is fine, but accumulated sums over many warped values compound warp error — quantify before adopting); precision-critical exactness contracts (this is a perceptual placement law, never a bit-exactness device — the exactness family [gpu_56/gpu_48 pin-order, gpu_32 reference-rounding] owns that axis and this rule does not touch it). KINSHIPS (re-grepped at landing HEAD `8450d2ba`): compose `dvec3-interior-f32-boundary-projection` (entries_220 — precision bought exactly where the drift matters, f64 interior vs f32 boundary: the same spend-precision-where-consumed law on the ARITHMETIC axis, this rule on the STORAGE axis); compose `simplify-locks-seam-border-vertices` family layout rules and `opaque-call-out-of-line-protects-caller-hot-state` (entries_126/entries_103 — layout/order axes, distinct); `scale-normalize-before-absolute-geometry-constants` (entries_153 — input canonicalization, not quantization); the quantization-exactness family (kernel_opt gpu_56/gpu_48/gpu_32 — float→int EXACTNESS contracts, a different goal than error PLACEMENT); FACE (count-neutral, folded HERE — the tag-dispatched fourth byte): the same fourth normal byte is TAG-DISPATCHED by the material byte tint[3] (mesh.rs:88-110): CAMBIUM organs read it as the sqrt-domain radius (the `junction()` form negates the ABSOLUTE value — `-self.normal[3].abs()` — spending the sign bit as an at-a-fork flag while preserving the magnitude), STONE reads it as the fracture `opening()` (linear domain — stone has no square consumer), and the two shoot forms OCCUPY THE NEGATIVE RANGE as an enum (`shoot()` stores `-(form as i8)`; `form()` matches -1/-2 with `_ => Shoot::Whorl`). THE GUARD CONTRACT: `radius()`, `opening()` and `junction()` each carry `debug_assert_eq!(self.tint[3], <their tag>)` — the accessor refuses to read another tag's encoding as if its own; `shoot()`/`form()` are the UNGUARDED-accessor hazard (no assert — `form()`'s match `_` arm silently reads any other tag's byte as Whorl): a port that re-tags materials without re-checking the accessors reads the wrong domain's encoding as a plausible value, silently. The face's law: one byte, many meanings, EVERY accessor asserts its tag (the debug_assert-per-accessor pair is the guard; the unguarded pair is the anti-regime demonstration). Fixture: `fixtures/b649_perf_fixtures.rs` (a1 the relative-error-placement arm: the sqrt posture's decoded relative error at the small end ≪ the linear posture's — and at the large end the warp stays within the byte's step too, the linear store's own truncation error the square MAGNIFIES there; a2 the round-trip monotonicity arm: encode∘decode order-preserving across the one-sided range; a3 the 24-byte layout arm: size_of::<Vertex>() == 24 with the field order spelled; a4 the F1 tag arm: radius()/opening() debug_assert their tags, the unguarded form() silently misreads a foreign byte — the mutation arm re-tags a vertex and shows the guarded accessors refuse while form() returns the plausible-wrong enum). Plan 650 (batch renumbered 646→649 at landing) / Research 653. Batch 649.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
    }
}
