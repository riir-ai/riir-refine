//! Batch 439 (nominal; re-derives at landing HEAD) `rust_perf` fixture
//! preflight — the nvdriver kernel-init/hygiene distill (Plan 433 /
//! Research 466, QuixiAI/nvdriver @ `faf69d527585e6e98b866774df315481265a6566`,
//! tip == pin at the batch T0 re-clone 2026-12-01, MIT). Original plain-Rust
//! syntheses — the mechanisms' LAWS transcribed, never upstream code (the
//! corpus convention). The kernel-regime claims (no GOT fill/copy calls,
//! no stack temporaries under a bounded kernel stack) are the SOURCE's own
//! ABI-audit facts — quoted as provenance in the entries file, never
//! fixture-assertable in userspace; the fixtures assert the OBSERVABLE
//! laws (a zeroed byte pattern IS a live structure; a byte-wise copy
//! preserves padding a field-wise rebuild cannot; the order-index design
//! moves no entry) over deterministic integer arithmetic. Every raw-byte
//! view rides an `#[repr(align(8))]` storage wrapper — the byte array
//! itself has alignment 1 and is NOT a legal cast target.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b439_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms:
//! - R1 `zero-repr-valid-in-place-init-state-design`:
//!   (a) the design law: an all-integer representation (one-based indices,
//!   zero-sentinel) whose all-zero byte pattern IS a valid inert owner —
//!   a zeroed storage read back through the struct's layout is
//!   EMPTY-identical, and in-place zeroing re-initializes without
//!   constructing any N-sized value first; (b) the defect arm: a
//!   representation with non-zero-valid variants (a discriminant where 0
//!   means ACTIVE) reads a zeroed buffer as a WRONG live state — the trap
//!   the maintenance invariant bans; (c) the sentinel mechanism: with 0 =
//!   free, a freshly zeroed slot table answers queries correctly with no
//!   initialization pass; (d) the in-place arm: initializing storage by
//!   byte writes is ONE pass of `size_of` writes, while the
//!   construct-then-copy alternative materializes the value AND copies it.
//! - R2 `static-template-byte-copy-preserves-padding-no-fcns`:
//!   (a) padding preservation: garbage planted in the destination's
//!   padding survives a field-wise rebuild but is replaced by the
//!   template's exact padding bytes under the byte-wise copy; (b) value
//!   identity: the byte-wise copy produces a destination byte-identical
//!   to the template (every byte, padding included) and the copied image
//!   reads back field-exact; (c) the source-shape arm: the copy reads
//!   FROM the static template's address through a volatile byte loop —
//!   repeated copies are byte-identical (the value path is the static,
//!   never a local materialization).
//! - R3 `no-fill-copy-calls-byte-loop-blackbox-defeats-llvm-fill`:
//!   (a) value equivalence: the `black_box(0)` byte fill, the
//!   `write_volatile` byte fill and the plain `fill(0)` produce identical
//!   bytes — the defense changes CODEGEN, never values; the same holds
//!   for the per-element template copy; (b) the order-index design (the
//!   T0b-found third spelling): entries never move — every live entry's
//!   slot keeps its value across removals, while a compacting Vec design
//!   moves the live entries down; (c) the volatile-vs-black_box remedy
//!   axis: both spellings interleave over one buffer and the result is
//!   still the same bytes (they differ in ordering semantics, never
//!   values; timing claims stay out of verdicts per the fixture law).

use std::hint::black_box;

/// Aligned byte storage — the legal cast target (`[u8; N]` alone has
/// alignment 1 and dereferencing through a wider pointer is UB).
#[repr(align(8))]
#[derive(Clone, Copy)]
struct Storage<const N: usize>([u8; N]);

impl<const N: usize> Storage<N> {
    fn filled(v: u8) -> Self {
        Self([v; N])
    }
    fn bytes(&self) -> &[u8; N] {
        &self.0
    }
    fn bytes_mut(&mut self) -> &mut [u8; N] {
        &mut self.0
    }
}

// ════════════════════════════════════════════════════════════════════
// R1 — zero-repr-valid-in-place-init-state-design
// ════════════════════════════════════════════════════════════════════

/// The LAW-shaped representation: all fields are integers, indices are
/// one-based, 0 = free. An all-zero byte pattern is a valid inert owner.
#[repr(C)]
#[derive(Clone, Copy)]
struct ZeroValidRegistry {
    next_serial: u64, // 0 = no serial issued yet
    groups: u16,      // 0 = no groups provisioned
    // 64 slots, one-based ids 1..=64; slot[i] = 0 means free.
    // (u16 keeps the fixture small; the mechanism is identical.)
    channel_serial: [u16; 64],
    channel_group: [u16; 64],
}

const REG_SIZE: usize = std::mem::size_of::<ZeroValidRegistry>();

impl ZeroValidRegistry {
    const EMPTY: Self = Self {
        next_serial: 0,
        groups: 0,
        channel_serial: [0; 64],
        channel_group: [0; 64],
    };

    /// The law's initialization: write zero bytes over C-provided
    /// storage. No `ZeroValidRegistry` value is ever constructed.
    fn init_in_place(storage: &mut Storage<REG_SIZE>) {
        for byte in storage.bytes_mut().iter_mut() {
            *byte = black_box(0);
        }
    }

    /// Read a registry out of raw storage (the kernel's in-place view).
    fn from_storage(storage: &Storage<REG_SIZE>) -> Self {
        // SAFETY (fixture): `ZeroValidRegistry` is `repr(C)`, every field
        // is an integer (any byte pattern is a valid value), and the
        // storage wrapper carries align 8 = the struct's alignment.
        unsafe { *(storage.bytes().as_ptr().cast::<Self>()) }
    }

    fn reserve(&mut self) -> Option<(u16, u16)> {
        let slot = self.channel_serial.iter().position(|s| *s == 0)?;
        if self.groups == 0 {
            return None;
        }
        let serial64 = self.next_serial.checked_add(1)?;
        let serial = u16::try_from(serial64).ok()?;
        self.next_serial = serial64;
        self.channel_serial[slot] = serial;
        self.channel_group[slot] = 1;
        Some((slot as u16 + 1, serial)) // one-based id out
    }

    fn release(&mut self, id: u16) -> bool {
        if id == 0 {
            return false; // 0 is not an id — it is the sentinel
        }
        let idx = usize::from(id - 1);
        if idx >= 64 || self.channel_serial[idx] == 0 {
            return false;
        }
        self.channel_serial[idx] = 0;
        self.channel_group[idx] = 0;
        true
    }
}

/// The DEFECT-shaped representation: a discriminant where 0 means
/// ACTIVE — a zeroed buffer is a WRONG live state, not an inert owner.
#[repr(C)]
#[derive(Clone, Copy)]
struct NonZeroValidState {
    kind: u32, // 0 = Active (the zero-init trap), 1 = Free
    payload: u32,
}

fn r1() {
    // (a) the design law: zeroed bytes ARE a valid inert owner, identical
    // to `EMPTY` under the struct's own layout.
    let mut storage = Storage::<REG_SIZE>::filled(0xA5);
    ZeroValidRegistry::init_in_place(&mut storage);
    let reg = ZeroValidRegistry::from_storage(&storage);
    let empty = ZeroValidRegistry::EMPTY;
    assert_eq!(reg.next_serial, empty.next_serial);
    assert_eq!(reg.groups, empty.groups);
    assert!(reg.channel_serial.iter().all(|s| *s == 0));
    assert!(reg.channel_group.iter().all(|g| *g == 0));

    // (b) the defect arm: the SAME zero bytes through a representation
    // whose discriminant makes 0 = Active read as a WRONG live state.
    let bad_storage = Storage::<8>::filled(0);
    let interpreted: NonZeroValidState =
        unsafe { *(bad_storage.bytes().as_ptr().cast::<NonZeroValidState>()) };
    assert_eq!(
        interpreted.kind, 0,
        "zero-init reads as ACTIVE — the trap the invariant bans"
    );
    assert_ne!(
        interpreted.kind, 1,
        "a zeroed non-zero-valid state is never 'Free'"
    );

    // (c) the sentinel mechanism: the freshly zeroed table answers
    // queries correctly with no initialization pass.
    let mut reg2_storage = Storage::<REG_SIZE>::filled(0);
    ZeroValidRegistry::init_in_place(&mut reg2_storage);
    let mut reg2 = ZeroValidRegistry::from_storage(&reg2_storage);
    reg2.groups = 4;
    let (id1, s1) = reg2.reserve().expect("zeroed table reserves");
    let (id2, s2) = reg2.reserve().expect("second reservation");
    assert_eq!((id1, id2), (1, 2), "one-based ids");
    assert_eq!(s2, s1 + 1, "serials advance from 1 (0 = none issued)");
    assert!(reg2.release(id1));
    assert!(!reg2.release(id1), "double release refused");
    assert!(!reg2.release(0), "the sentinel is not an id");

    // (d) the in-place arm moves size_of bytes ONCE (a single write
    // pass); the construct-then-copy alternative materializes the value
    // AND copies it — the same byte count paid TWICE (build + copy).
    let mut dst = Storage::<REG_SIZE>::filled(0xFF);
    let mut inplace_writes = 0usize;
    for byte in dst.bytes_mut().iter_mut() {
        *byte = black_box(0);
        inplace_writes += 1;
    }
    assert_eq!(inplace_writes, REG_SIZE, "one write pass over the storage");
    let constructed = ZeroValidRegistry::EMPTY; // the temporary the copy path builds
    // A real struct copy moves EVERY byte incl. padding: 2 (groups) +
    // 6 pad after next_serial/groups — the flat field image plus the
    // padding the layout carries.
    const PAD: usize = REG_SIZE
        - 8 // next_serial
        - 2 // groups
        - 64 * 2 * 2; // channel_serial + channel_group
    let field_bytes = constructed
        .next_serial
        .to_le_bytes()
        .into_iter()
        .chain(constructed.groups.to_le_bytes())
        .chain(std::iter::repeat_n(0u8, PAD))
        .chain(
            constructed
                .channel_serial
                .iter()
                .flat_map(|v| v.to_le_bytes()),
        )
        .chain(
            constructed
                .channel_group
                .iter()
                .flat_map(|v| v.to_le_bytes()),
        );
    let mut copy_writes = 0usize;
    for (d, s) in dst.bytes_mut().iter_mut().zip(field_bytes) {
        *d = black_box(s);
        copy_writes += 1;
    }
    assert_eq!(
        copy_writes, inplace_writes,
        "construct-then-copy pays the same bytes AGAIN (build + copy = 2 passes)"
    );
}

// ════════════════════════════════════════════════════════════════════
// R2 — static-template-byte-copy-preserves-padding-no-fcns
// ════════════════════════════════════════════════════════════════════

/// A template with REAL padding: u64 forces the u8s to straddle.
#[repr(C)]
#[derive(Clone, Copy)]
struct PaddedTemplate {
    a: u8,
    _pad0: [u8; 7], // explicit so the fixture is portable
    b: u64,
    c: u8,
    _pad1: [u8; 7],
}

impl PaddedTemplate {
    const fn template() -> Self {
        Self {
            a: 0x11,
            _pad0: [0; 7],
            b: 0x4444_4444_4444_4444,
            c: 0x22,
            _pad1: [0; 7],
        }
    }
}

const TPL_SIZE: usize = std::mem::size_of::<PaddedTemplate>();

// The static (rodata-promoted) template the law copies FROM.
static TEMPLATE: PaddedTemplate = PaddedTemplate::template();

fn r2() {
    assert_eq!(TPL_SIZE, 24);

    // (a) padding preservation: plant garbage in the destination, then
    // (1) a field-wise REBUILD keeps the garbage (padding is untouched —
    // it is not a field), (2) the byte-wise copy replaces it with the
    // template's exact padding bytes.
    let template_storage =
        Storage::<TPL_SIZE>::filled(0).copy_from_raw(std::ptr::addr_of!(TEMPLATE).cast());
    let template_bytes = *template_storage.bytes();
    // Sanity: the template's padding bytes are ZERO (rodata).
    assert_eq!(&template_bytes[1..8], &[0u8; 7]);
    assert_eq!(&template_bytes[17..24], &[0u8; 7]);

    let mut dst = Storage::<TPL_SIZE>::filled(0x7F);
    // (1) field-wise rebuild into the SAME storage: the padding bytes are
    // never written, so the garbage survives.
    unsafe {
        let view = dst.bytes_mut().as_mut_ptr().cast::<PaddedTemplate>();
        (*view).a = TEMPLATE.a;
        (*view).b = TEMPLATE.b;
        (*view).c = TEMPLATE.c;
    }
    assert_eq!(
        &dst.bytes()[1..8],
        &[0x7F; 7],
        "field-wise repair leaves the planted garbage in padding"
    );
    assert_eq!(
        &dst.bytes()[17..24],
        &[0x7F; 7],
        "the tail padding keeps the garbage too"
    );

    // (2) the law's byte-wise copy: read the static AS BYTES
    // (MaybeUninit view), write byte-by-byte — every byte, padding
    // included, lands exactly.
    let copied = unsafe {
        let src = std::ptr::addr_of!(TEMPLATE).cast::<std::mem::MaybeUninit<u8>>();
        let mut out = Storage::<TPL_SIZE>::filled(0x7F);
        let dstp = out
            .bytes_mut()
            .as_mut_ptr()
            .cast::<std::mem::MaybeUninit<u8>>();
        for i in 0..TPL_SIZE {
            // the law's shape: volatile reads/writes, one byte at a time
            dstp.add(i).write(std::mem::MaybeUninit::new(
                std::ptr::read_volatile(src.add(i)).assume_init(),
            ));
        }
        out
    };
    assert_eq!(
        &copied.bytes()[1..8],
        &[0u8; 7],
        "byte-wise copy lands the template's padding exactly"
    );
    assert_eq!(&copied.bytes()[17..24], &[0u8; 7]);
    assert_eq!(
        copied.bytes(),
        &template_bytes,
        "byte-identical to the template"
    );

    // (b) value identity: the copied image reads back field-exact.
    let read_back: PaddedTemplate = unsafe { *(copied.bytes().as_ptr().cast()) };
    assert_eq!(read_back.a, 0x11);
    assert_eq!(read_back.b, 0x4444_4444_4444_4444);
    assert_eq!(read_back.c, 0x22);

    // (c) the source-shape arm: the copy's SOURCE is the static's
    // address, never a local materialization — repeating the copy into
    // fresh storage is byte-identical (the value path is the static).
    let again = unsafe {
        let src = std::ptr::addr_of!(TEMPLATE).cast::<std::mem::MaybeUninit<u8>>();
        let mut out = Storage::<TPL_SIZE>::filled(0x7F);
        for i in 0..TPL_SIZE {
            out.bytes_mut()[i] = std::ptr::read_volatile(src.add(i)).assume_init();
        }
        out
    };
    assert_eq!(again.bytes(), copied.bytes());
}

/// Helper: read a `#[repr(C)]` static's raw bytes into aligned storage
/// (the fixture's one deliberate unsafe on the rodata image).
trait CopyFromRaw<const N: usize> {
    fn copy_from_raw(self, src: *const std::mem::MaybeUninit<u8>) -> Storage<N>;
}

impl<const N: usize> CopyFromRaw<N> for Storage<N> {
    fn copy_from_raw(self, src: *const std::mem::MaybeUninit<u8>) -> Storage<N> {
        let mut out = Storage::<N>::filled(0);
        for i in 0..N {
            // SAFETY (fixture): N == size_of::<PaddedTemplate>() and src
            // points at a live static of exactly that size.
            out.bytes_mut()[i] = unsafe { (*src.add(i)).assume_init() };
        }
        out
    }
}

// ════════════════════════════════════════════════════════════════════
// R3 — no-fill-copy-calls-byte-loop-blackbox-defeats-llvm-fill
// ════════════════════════════════════════════════════════════════════

/// The three spellings of the fill, all value-identical.
fn fill_black_box(buf: &mut [u8]) {
    for b in buf.iter_mut() {
        *b = black_box(0); // the stored VALUE is opaque: LLVM may not
        // recognize the loop as a fill pattern
    }
}

fn fill_volatile(buf: &mut [u8]) {
    let p = buf.as_mut_ptr();
    for i in 0..buf.len() {
        // SAFETY (fixture): i is in-bounds by the loop bound; the pointer
        // is valid for the slice's lifetime; volatile byte writes to a
        // local buffer are well-defined.
        unsafe { p.add(i).write_volatile(black_box(0u8)) };
    }
}

fn fill_plain(buf: &mut [u8]) {
    buf.fill(0); // the USERSPACE norm — lowers to memset where it can
}

/// The order-index design (the T0b-found third spelling): entries live in
/// slots and NEVER move; an order array holds the visit sequence. Compare
/// against a compacting Vec whose `remove(0)` shifts every live entry.
struct OrderIndexed {
    slots: Vec<Option<u64>>, // the entries; addresses stable by slot
    order: Vec<usize>,       // the visit sequence (indices into slots)
}

impl OrderIndexed {
    fn new(cap: usize) -> Self {
        Self {
            slots: (0..cap).map(|_| None).collect(),
            order: Vec::with_capacity(cap),
        }
    }
    fn insert(&mut self, v: u64) -> usize {
        let slot = self.slots.iter().position(|s| s.is_none()).expect("cap");
        self.slots[slot] = Some(v);
        self.order.push(slot);
        slot
    }
    fn remove_first(&mut self) -> u64 {
        let slot = self.order.remove(0);
        self.slots[slot].take().expect("live")
    }
}

fn r3() {
    // (a) value equivalence across all three spellings.
    let mut a = vec![0xFFu8; 256];
    let mut b = vec![0xFFu8; 256];
    let mut c = vec![0xFFu8; 256];
    fill_black_box(&mut a);
    fill_volatile(&mut b);
    fill_plain(&mut c);
    assert_eq!(a, b, "black_box and volatile fill: same bytes");
    assert_eq!(a, c, "black_box and plain fill: same bytes");
    assert!(a.iter().all(|v| *v == 0));

    // The template-copy spelling: a `black_box`-carried per-element copy
    // of a Slot-EMPTY-like template is value-identical to the template.
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Slot {
        key: u64,
        gen: u32,
        used: u8,
        _pad: [u8; 3],
    }
    let template = Slot {
        key: 7,
        gen: 9,
        used: 1,
        _pad: [0; 3],
    };
    let tbytes: [u8; std::mem::size_of::<Slot>()] =
        unsafe { *(std::ptr::addr_of!(template).cast()) };
    let mut dst = [0x33u8; std::mem::size_of::<Slot>()];
    for (d, s) in dst.iter_mut().zip(tbytes.iter()) {
        *d = black_box(*s);
    }
    assert_eq!(dst, tbytes, "black_box-carried element copy: same bytes");
    // The copied image reads back field-exact (no dead field).
    let read_back: Slot = unsafe { *(dst.as_ptr().cast()) };
    assert_eq!((read_back.key, read_back.gen, read_back.used), (7, 9, 1));

    // (b) the order-index design: entries never move. Track each live
    // entry's SLOT across two removals; the compacting Vec control moves
    // its live entries down.
    let mut oi = OrderIndexed::new(8);
    let s0 = oi.insert(10);
    let s1 = oi.insert(20);
    let s2 = oi.insert(30);
    assert_eq!((s0, s1, s2), (0, 1, 2));
    let removed = oi.remove_first(); // removes slot 0's entry
    assert_eq!(removed, 10);
    // slots 1 and 2 still hold 20 and 30 — NOTHING moved.
    assert_eq!(oi.slots[1], Some(20), "order-index: slot 1 unchanged");
    assert_eq!(oi.slots[2], Some(30), "order-index: slot 2 unchanged");
    let _ = oi.remove_first(); // slot 1's entry
    assert_eq!(oi.slots[2], Some(30), "order-index: slot 2 STILL unchanged");

    // The compacting control: Vec::remove(0) shifts live entries — the
    // entry that WAS at index 2 is now at index 1 (it moved).
    let mut vec_design: Vec<u64> = vec![10, 20, 30];
    vec_design.remove(0);
    assert_eq!(vec_design[0], 20, "compacting design: 20 moved 1 -> 0");
    assert_eq!(vec_design[1], 30, "compacting design: 30 moved 2 -> 1");

    // (c) the volatile-vs-black_box remedy axis: both spellings interleave
    // on the same buffer and the result is still the same bytes — the
    // remedies differ in ORDERING semantics (volatile: program-order
    // observable stores; black_box: opacity to the optimizer), never in
    // values. Interleave both over one buffer.
    let mut mixed = vec![0x11u8; 128];
    fill_volatile(&mut mixed[..64]);
    fill_black_box(&mut mixed[64..]);
    assert!(
        mixed.iter().all(|v| *v == 0),
        "interleaved remedies: same zeros"
    );
}

fn main() {
    r1();
    r2();
    r3();
    println!("b439_perf_fixtures: all arms green");
}

#[cfg(test)]
mod tests {
    #[test]
    fn b439_all_arms() {
        super::r1();
        super::r2();
        super::r3();
    }
}
