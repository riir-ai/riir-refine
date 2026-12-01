// Batch 439 — the nvdriver kernel-init/hygiene distill, rust_perf member
// (Plan 433 / Research 466, QuixiAI/nvdriver @
// `faf69d527585e6e98b866774df315481265a6566`, MIT, tip == PIN at the batch
// T0 re-clone 2026-12-01; every quote below read at the pin). THREE rules:
// the zero-valid in-place init state design (the family's design law, with
// its maintenance invariant) + the static-template byte copy that preserves
// padding and builds no temporaries (the non-zero-template arm) + the
// no-fill/no-copy-CALLS discipline where `black_box` on the stored value
// defeats LLVM's fill/copy pattern recognition (the anti-memset-device,
// carrying the T0b-found third spelling — the order-index design where the
// entries never move at all). The batch's faces (F1 the eligibility-skip
// round-robin instance) are count-neutral on their owner; F2 (bitfield
// debug_assert, weak), F3 (Bindings::validate, domain-specific) and F5
// (the compiled-artifact ABI audit — detection runs on the .o, not the
// .rs; no source-level fix space) are recorded as honest drops; F4 (the
// epoch checked-add overflow → typed Capacity) rides the sec R4 rule.
//
// Dedup re-verified at landing HEAD (4+ vocabularies per candidate, every
// hit read): R1 vs `vec-macro-zero-fill` (the FILL-CALL rewrite — opposite
// polarity: that rule removes wasted zeroing, THIS DESIGNS so that
// zeroing IS initialization), vs kernel_opt B407
// `output-buffer-prezero-when-kernel-writes-all-rows` (prezero-then-
// overwrite waste — opposite polarity again), vs rust_perf B356
// `dense-id-domain-hashmap-to-slot-array` (container CHOICE, not
// representation design), vs entries_06's stack-buffer sizing (a buffer
// SIZE decision, not a state REPRESENTATION) — no design-law owner; R2 vs
// sec B325-adjacent `out-param-manuallydrop-not-maybeuninit` (the
// caller-INIT contract — R2 is the producer-side twin, in-rule note) and
// sec B353 `invariant-panic-exposed`'s MaybeUninit buffers (the
// SAFETY axis — uninit under an armed destructor; R2 is the LAYOUT axis,
// padding preservation — compose, never own); R3 vs the hot-byval/memcpy
// call-boundary family (entries_18's kinship line: THOSE own aggregate
// moves ACROSS a call boundary; THIS owns the regime where the CALL
// ITSELF cannot exist) — no kernel-regime owner anywhere; the kernel_opt
// volatile hits (entries_gpu_01/12) are GPU-kernel inter-thread
// visibility, a different plane. The B418 mantissa-bound / entries_88
// reference-round family is float-domain exactness, unrelated.

use crate::domains::rust_perf::PerfRule;

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn b439_rules() -> Vec<PerfRule> {
    vec![
        // ── R1: zero-valid in-place init state design (the family's design law) ──
        PerfRule {
            rule_id: "zero-repr-valid-in-place-init-state-design".to_string(),
            name: "a state structure that a kernel or allocator initializes IN PLACE designs its representation so an all-zero byte pattern IS a valid inert owner — all fields integers, indices one-based with zero as the free-sentinel, `EMPTY` const-constructible — so a zeroed allocation is a live structure and initialization is one write pass, never a large stack temporary followed by a copy; a representation with non-zero-valid variants (a discriminant where 0 means Active, an Option that means something) silently breaks this contract, and the maintenance invariant says so AT the struct: add one and you own the initialization rewrite".to_string(),
            category: "layout".to_string(),
            buggy_code: r#"// A registry whose representation carries non-zero-valid
// variants: an Option-ish discriminant where 0 means ACTIVE.
// It cannot be zero-initialized in place — a zeroed byte
// pattern is a WRONG live state — so the constructor builds a
// full 26-KiB value on the stack (or worse, Vec::new + push)
// and copies it into the C-provided storage: the same bytes
// paid twice, a stack frame the kernel budget does not have.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registry {
    next_serial: Option<u64>, // None = fresh — 0 does NOT mean free
    groups: Option<u16>,
    channel_serial: Vec<Option<u64>>, // heap-allocated, moves on clone
    channel_group: Vec<Option<u16>>,
    // ... a 26-KiB aggregate of options and boxed tables
}

pub unsafe extern "C" fn registry_init(storage: *mut u8) -> i32 {
    let value = Registry {
        next_serial: None,
        groups: None,
        channel_serial: vec![None; 512], // heap + a temp to move
        channel_group: vec![None; 512],
    };
    // copy the constructed value over the caller's storage
    std::ptr::copy_nonoverlapping(
        (&value as *const Registry).cast::<u8>(),
        storage,
        std::mem::size_of::<Registry>(),
    );
    std::mem::forget(value);
    0
}
"#.to_string(),
            fixed_code: r#"// FIXED: the representation IS the initialization contract.
// All fields are integers; indices are ONE-BASED with 0 as the
// free-sentinel; `EMPTY` is const; and an all-zero byte pattern
// is a valid inert owner — so C-provided storage initializes IN
// PLACE, one write pass, no temporary, no heap, no copy pass.
//
// The maintenance invariant rides the struct (the law's own
// words, verbatim at the pin — QuixiAI/nvdriver @ faf69d52,
// MIT, kernel/lib.rs:180-181): "Device is an EventTable made of
// zero-valid numeric/bool fields. Do not add non-zero-valid
// variants here without changing this in-place initialization."
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registry {
    next_serial: u64, // 0 = none issued yet (the serials start at 1)
    groups: u16,      // 0 = no groups provisioned
    channel_serial: [u64; 512], // slot[i] == 0 means FREE (ids are 1..=N)
    channel_group: [u64; 512],
}

impl Registry {
    pub const EMPTY: Self = Self {
        next_serial: 0,
        groups: 0,
        channel_serial: [0; 512],
        channel_group: [0; 512],
    };
}

pub unsafe extern "C" fn registry_init(storage: *mut u8) -> i32 {
    // one write pass over the storage; no Registry value is built
    for i in 0..std::mem::size_of::<Registry>() {
        storage.add(i).write_volatile(0);
    }
    0 // the zeroed storage IS a live, empty registry
}

fn reserve(reg: &mut Registry) -> Option<u64> {
    let slot = reg.channel_serial.iter().position(|s| *s == 0)?;
    let serial = reg.next_serial.checked_add(1)?;
    reg.next_serial = serial;
    reg.channel_serial[slot] = serial;
    Some(serial)
}
"#.to_string(),
            context_notes: Some("THE LAW, verbatim at the pin (QuixiAI/nvdriver @ `faf69d527585e6e98b866774df315481265a6566`, MIT — a clean-room Rust NVIDIA kernel driver; batch T0 re-clone, tip == pin 2026-12-01; transcription-only): (1) src/fifo/ids.rs:14-15 — 'All fields are integers: an all-zero representation is a valid inert owner. /// Kernel allocation may initialize in place without a large stack temporary.' (2) src/fifo/deadline.rs:16-17 — 'Slot positions are one-based; zero means no queued entry. /// The zero representation is inert and permits in-place kernel allocation.' (+ :1-2 'Storage is provisioned by the FIFO owner before publication. Queue operations allocate nothing in IRQ.') (3) THE MAINTENANCE INVARIANT, kernel/lib.rs:180-181 — 'Device is an EventTable made of zero-valid numeric/bool fields. Do not add // non-zero-valid variants here without changing this in-place initialization.' — enforced by `nv_rs_device_init` zeroing byte-by-byte `write_volatile` over C-provided storage. THE MECHANISM: one-based indices + the zero-sentinel make EMPTY const-constructible AND make a zeroed allocation a live structure — the sentinel IS the zero value. THE MAINTENANCE HALF is load-bearing: the contract is one `Option` away from silently breaking — a zeroed buffer still compiles, still runs, and reads as a WRONG live state (the discriminant says Active); the invariant comment pins the coupling at the struct so the next variant-adder inherits the initialization rewrite. ⛔ ADJUDICATIONS: `vec-macro-zero-fill` (proposers) is the FILL-CALL rewrite — opposite polarity, that rule removes wasted zeroing, THIS DESIGNS so zeroing IS initialization (compose: a zero-valid representation is what makes the wasted zeroing WORTH it); kernel_opt B407 `output-buffer-prezero-when-kernel-writes-all-rows` — prezero-then-overwrite waste, opposite polarity again; B356 `dense-id-domain-hashmap-to-slot-array` — container CHOICE for dense ids, not the REPRESENTATION contract (compose on an id-table); entries_06 stack-buffer sizing — a buffer SIZE decision, not a state representation; sec B353 `unsafe-invariant-panic-exposed` — the uninit-buffer SAFETY axis (a zero-valid repr also fixes the uninit-read class, cite in-rule). REGIME: kernel/no_std modules, allocator/C-FFI storage handoffs, embedded HALs — anywhere storage arrives zeroed or is initialized by byte writes and the type must agree with that. ANTI-REGIME: types whose domain genuinely needs a non-zero-valid discriminant (an enum whose variants are the protocol); there the law says MAKE IT EXPLICIT and carry the invariant comment, not force the representation. NotBenchable-by-domain (the win metric — no stack temporary under a bounded kernel stack, no heap in the init path — lives in a regime the validator cannot host; the userspace analog pays the same two-pass shape but the magnitudes are box-dependent). Fixture: fixtures/b439_perf_fixtures.rs R1 (the zeroed-storage-reads-EMPTY arm; the discriminant-trap arm; the one-based sentinel arm; the two-pass construct-then-copy census). Batch 439 / Plan 433 / Research 466.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },

        // ── R2: static-template byte copy preserves padding, no temporaries ──
        PerfRule {
            rule_id: "static-template-byte-copy-preserves-padding-no-fcns".to_string(),
            name: "a non-zero-default state image initializes C-provided or mapped storage from ONE static template copied as raw MaybeUninit bytes — a volatile byte loop that preserves the template's PADDING exactly (a field-wise rebuild cannot: padding is invisible to field assignment, so whatever garbage was in the destination's padding stays), builds no large automatic struct temporary on the stack, and emits no memcpy/memset library call — the template lives in rodata, the copy moves bytes, never values".to_string(),
            category: "layout".to_string(),
            buggy_code: r#"// A protocol file state initialized field-by-field from a
// default — or worse, by assigning a whole default VALUE:
// (1) the padding bytes are NOT written by field assignment,
// so garbage in the destination's padding survives (a
// struct-copy assignment MAY overwrite them or not — the
// compiler picks per target; your byte image is unspecified);
// (2) the default value materializes on the stack (a large
// automatic temporary) and the assignment may lower to a
// memcpy CALL — a GOT-relocated string.h symbol the kernel
// build cannot link.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct FileState {
    magic: u64,
    kind: u8,     // + 7 bytes padding
    flags: u16,   // + 6 bytes padding
    handle: u64,
    version: u8,  // + 7 bytes padding
}

pub unsafe extern "C" fn file_open(dst: *mut FileState) -> i32 {
    // whole-value assignment: padding unspecified, a temporary,
    // possibly a memcpy call
    *dst = FileState {
        magic: 0x4614_4C45,
        kind: 1,
        flags: 0x0007,
        handle: 0,
        version: 2,
    };
    0
}
"#.to_string(),
            fixed_code: r#"// FIXED: ONE static template (rodata), copied as raw
// MaybeUninit bytes through a volatile byte loop — padding
// lands exactly as the template carries it, no temporary is
// built, no fill/copy library call is emitted.
//
// The law's own words, verbatim at the pin (QuixiAI/nvdriver @
// faf69d52, MIT, kernel/lib.rs:192-193): "Static valid template
// copied as MaybeUninit bytes preserves padding and // avoids
// large automatic File temporaries/GOT memcpy calls in kernel
// code."
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FileState {
    magic: u64,
    kind: u8,
    flags: u16,
    handle: u64,
    version: u8,
    _pad: [u8; 20], // EXPLICIT: the image the template must preserve
}

static EMPTY_FILE: FileState = FileState {
    magic: 0x4614_4C45,
    kind: 1,
    flags: 0x0007,
    handle: 0,
    version: 2,
    _pad: [0; 20],
};

pub unsafe extern "C" fn file_open(dst: *mut FileState) -> i32 {
    let src = std::ptr::addr_of!(EMPTY_FILE).cast::<core::mem::MaybeUninit<u8>>();
    let dst_bytes = dst.cast::<core::mem::MaybeUninit<u8>>();
    for i in 0..std::mem::size_of::<FileState>() {
        dst_bytes.add(i).write(core::ptr::read_volatile(src.add(i)));
    }
    0 // every byte — padding included — is the template's byte
}
"#.to_string(),
            context_notes: Some("THE LAW, verbatim at the pin (QuixiAI/nvdriver @ `faf69d527585e6e98b866774df315481265a6566`, MIT, kernel/lib.rs:192-193, the `nv_rs_file_open` site): 'Static valid template copied as MaybeUninit bytes preserves padding and // avoids large automatic File temporaries/GOT memcpy calls in kernel code.' — `static EMPTY_FILE` copied as raw bytes byte-by-byte volatile into C-provided storage. THREE CLAIMS, ONE MECHANISM: (a) PADDING — a field-wise rebuild writes named fields only; the destination's padding keeps whatever was there, and a whole-value assignment's padding treatment is compiler's-choice (unspecified per target) — the byte-wise copy is the ONLY path whose destination byte image is fully specified; (b) NO TEMPORARY — the value never materializes on the stack (rodata is read through its address); (c) NO CALL — a byte loop the optimizer cannot prove is a pattern stays inlined (see the sibling rule `no-fill-copy-calls-byte-loop-blackbox-defeats-llvm-fill` for the call-suppression mechanics — R2 is the NON-ZERO-TEMPLATE arm of that family, R1 its all-zero arm). THE EXPLICIT-PAD CLAUSE is the maintenance twin of R1's invariant: the template's `_pad` is a named field so the image is stable across compiler versions — an implicit-pad repr(C) struct changes its image when a field widens, and the template silently re-pads. ⛔ ADJUDICATIONS: sec B325-adjacent `out-param-manuallydrop-not-maybeuninit` — the CALLER-INIT contract (an out-param the callee initializes must be MaybeUninit, not ManuallyDrop); R2 is the PRODUCER-side twin (the callee-side initialization law) — compose on an FFI init boundary, never merge; sec B353 `unsafe-invariant-panic-exposed` — the uninit-buffer SAFETY axis (MaybeUninit under an armed destructor); R2 is the LAYOUT axis — cite, distinct; `vec-macro-zero-fill` — the fill-call rewrite for dynamic buffers, opposite direction (R2's source is a STATIC, never a heap temp). REGIME: kernel/no_std modules, device bring-up tables, protocol state images, embedded init. ANTI-REGIME: a dynamic buffer (build the value and move it — the usual userspace answer is FINE there; clippy `manual_memcpy` fires the other direction in userspace). NotBenchable-by-domain (the win metric — specified padding + no GOT call + no stack temporary — is the source's own ABI-audit fact; in userspace the intrinsic copy is FASTER, the regime inverts). Fixture: fixtures/b439_perf_fixtures.rs R2 (the garbage-padding-survives-fieldwise arm; the byte-identical-to-template arm; the static-source repeat-copy arm). Batch 439 / Plan 433 / Research 466.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },

        // ── R3: no fill/copy CALLS — black_box defeats LLVM's fill/copy recognition ──
        PerfRule {
            rule_id: "no-fill-copy-calls-byte-loop-blackbox-defeats-llvm-fill".to_string(),
            name: "in a module that cannot call the compiler's fill and copy routines (a no_std kernel build whose ABI audit bans GOT-relocated string.h symbols), a plain zero-fill or template copy LOWERS to a memset/memcpy CALL — so the byte loop stores its value through `black_box` (an opaque stored value defeats LLVM's fill/copy pattern recognition and keeps the loop inlined), or writes through `write_volatile` (ordering-semantics-carrying, when the bytes are also device-visible); and where the copy exists only because data MOVES, the design itself is the third remedy — stable slots plus a separate order array so the entries never move and there is no copy to suppress".to_string(),
            category: "layout".to_string(),
            buggy_code: r#"// A kernel-module byte-init written in the userspace idiom:
// the optimizer recognizes the loop as a fill and lowers it to
// a memset CALL — a GOT-relocated string.h symbol the kernel
// ABI audit bans ("no memcpy/memset threshold overrides").
// Same for the N-slot template copy: recognized, lowered, a
// memcpy CALL. And the GpuTable design that keeps a live Vec
// sorted: every insert/remove memmoves the tail — copies the
// design itself keeps creating.
pub unsafe extern "C" fn bringup(storage: *mut u8, len: usize) -> i32 {
    let bytes = std::slice::from_raw_parts_mut(storage, len);
    bytes.fill(0); // LOWERS TO memset — the audit fails here
    0
}

pub unsafe extern "C" fn qmd_init(words: &mut [u32; 64]) {
    for w in words.iter_mut() {
        *w = 0; // recognized fill → memset CALL at -O2
    }
}

pub struct GpuTable {
    gpus: Vec<Gpu>, // live entries kept adjacent: every removal SHIFTS
    order: Vec<u8>, // ...and the shift is a memmove CALL
}
impl GpuTable {
    pub fn remove(&mut self, i: usize) {
        self.gpus.remove(i); // memmoves the tail — the copy the design created
    }
}
"#.to_string(),
            fixed_code: r#"// FIXED, three remedies for one law. (1) black_box on the
// STORED VALUE defeats LLVM's fill/copy pattern recognition —
// the loop stays inlined, no call. (2) write_volatile when the
// bytes are also device-visible (ordering semantics black_box
// does not carry — the narrower tool when only call-suppression
// is wanted is black_box). (3) where the copy exists because
// data MOVES, remove the movement: stable slots + an order
// array — nothing ever memmoves.
//
// The law's own words, verbatim at the pin (QuixiAI/nvdriver @
// faf69d52, MIT): nvdec_bringup.rs:241-242 — "Byte by byte
// through opaque values: the compiler's fill and copy //
// routines cannot be called from this module."
// system_platform.rs:47 — "Field initialization avoids a large
// temporary kernel-stack object." dma.rs:193-194 — "Construct
// each field directly in its destination, rather than //
// copying a complete N-slot constant/temporary through a
// Result." rmapi/system.rs:45-47 — "The entries themselves
// never move: copying them is lowered to memcpy calls, which
// the kernel // build of this crate cannot link."
pub unsafe extern "C" fn bringup(storage: *mut u8, len: usize) -> i32 {
    let bytes = std::slice::from_raw_parts_mut(storage, len);
    for b in bytes.iter_mut() {
        *b = core::hint::black_box(0); // opaque value: NO fill call
    }
    0
}

pub unsafe extern "C" fn qmd_init(words: &mut [u32; 64]) {
    for w in words.iter_mut() {
        *w = core::hint::black_box(0); // the QMD words stay inline
    }
}

pub struct GpuTable {
    gpus: [Option<Gpu>; MAX_GPUS], // stable slots: entries NEVER move
    order: [u8; MAX_GPUS],         // the visit sequence — a perm, no copy
}
impl GpuTable {
    pub fn remove(&mut self, slot: usize) {
        self.gpus[slot] = None; // clear the slot; the ORDER array skips it
        if let Some(p) = self.order.iter().position(|s| usize::from(*s) == slot) {
            self.order.remove(p); // u8s shift — bytes, never Gpus
        }
    }
}
"#.to_string(),
            context_notes: Some("THE LAW, verbatim at the pin (QuixiAI/nvdriver @ `faf69d527585e6e98b866774df315481265a6566`, MIT; SIX sites + the T0b residue — tip == pin at the batch T0 2026-12-01): (1) kernel/nvdec_bringup.rs:241-242 — 'Byte by byte through opaque values: the compiler's fill and copy // routines cannot be called from this module.' + `core::array::from_fn(|_| black_box(0))`; (2) kernel/system_platform.rs:47 — 'Field initialization avoids a large temporary kernel-stack object.' over a `black_box(0)` byte loop; (3) src/compute/gv100.rs write_qmd — `*word = black_box(0)` into the `[u32; 64]` launch descriptor; (4) kernel/bar2_tables.rs — `write(black_box(Slot::empty()))` loops; (5) src/dma.rs:193-194 — 'Construct each field directly in its destination, rather than // copying a complete N-slot constant/temporary through a Result.' + `array::from_fn(|_| black_box(Slot::EMPTY))`; (6) T0b residue, rmapi/cache.rs:53-54 — 'Fields are written in place and bytes are moved one at a time: the // kernel build of this crate must not call `memcpy` or `memset`.' THE MECHANISM (verified across the sites): `black_box` on the stored VALUE defeats LLVM's fill/copy pattern recognition — otherwise the byte-zero loop becomes a `memset` CALL and the template copy a `memcpy` CALL, both GOT-relocated `string.h` symbols their kernel ABI audit bans ('no memcpy/memset threshold overrides', tools/check_native_codegen.py; the audit's own honest caveat in their scope strings: 'Fixed per-function stack check is not a full call-chain bound'). `write_volatile` byte loops (kernel/lib.rs, pmu_bringup, uvm_interface_ffi) are the SECOND spelling — the repo uses both, inconsistently; THE REMEDY AXIS is decision content: volatile carries ORDERING semantics (program-order observable stores — right when the bytes are device-visible MMIO), black_box is the NARROWER tool (opacity to the optimizer only — right when only call-suppression is wanted); both value-identical. THE THIRD SPELLING (the T0b find, rmapi/system.rs:45-47, the GpuTable) — 'The entries themselves never move: copying them is lowered to memcpy calls, which the kernel // build of this crate cannot link.' — a slot array + a separate `order: [u8; N]` permutation so the LIVE entries never move and there is no copy to suppress; the design remedy outranks the suppression remedy when the data is bigger than a byte. ⛔ REGIME GATE IS LOAD-BEARING: in USERSPACE the intrinsics are FASTER (the validator's host IS userspace — a naive bench here measures the anti-regime and 'disproves' the rule; clippy `manual_memcpy` fires the opposite direction) — the rule fires only in a no-call regime: a no_std/kernel build under a GOT/ABI audit, a module the linker cannot give string.h, an embedded image without a libc. Never a default suggestion outside that vocabulary. ⛔ ADJUDICATIONS: the hot-byval/memcpy call-boundary family (entries_18's kinship line) owns aggregate moves ACROSS a call boundary — THIS owns the regime where the CALL ITSELF cannot exist (compose on an FFI boundary); kernel_opt volatile hits entries_gpu_01/12 — GPU-kernel inter-thread VISIBILITY, a different plane, cite; `vec-macro-zero-fill` — the USERSPACE fill rewrite, the anti-regime twin (cite in-rule as the regime splitter); R1/R2 are the family's design arms (zero-valid reprs, static templates) — THIS is the suppression-and-design arm. NotBenchable-by-domain (the win metric — an ABI audit passing — is a no_std/linker fact; the userspace regime inverts). Fixture: fixtures/b439_perf_fixtures.rs R3 (value-equivalence across the three fill spellings; the black_box-carried template copy; the order-index never-moves arm with the compacting-Vec control; the interleaved volatile+black_box arm). Batch 439 / Plan 433 / Research 466.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}

// ── F1 (count-neutral face on entries_110's `caller-fair-round-robin-
// dispatch`): `src/fifo/timeslice.rs:221-237` `select_round_robin` — a
// fixed-array cursor `(i+1) % count` with per-member eligibility skip and
// a `limit == 1` early-out — the plain-cursor instance of the fairness
// family (one 32-bit cursor, no per-caller bookkeeping). Read at the pin.
// ── F2 (recorded DROP, weak standalone): `compute/gv100.rs field()` — a
// bitfield-pack `debug_assert!(value & !mask == 0)`; the GOOD-practice
// instance of the packed-field family's bug axis (B339's
// `packed-field-silent-overflow-wrong-key`); no host rule wants the
// assert-only shape — recorded, not landed.
// ── F3 (recorded DROP, domain-specific): `compute/gv100.rs
// Bindings::validate` — 4-KiB alignment + VA-width + disjointness +
// reserved-window checks; no generic fix space beyond "validate handles
// before use" (already the family's law).
// ── F5 (recorded DROP, no source fix space): the compiled-artifact ABI
// audit (`tools/check_native_codegen.py` + `kernel/codegen_audit.rs`
// compile-only roots) — detection runs on the `.o`, not the `.rs`;
// checklist material for boundary-guard, recorded in the plan.
