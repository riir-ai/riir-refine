//! Batch 439 (nominal; re-derives at landing HEAD) sec fixture preflight —
//! the nvdriver kernel-init/hygiene distill (Plan 433 / Research 466,
//! QuixiAI/nvdriver @ `faf69d527585e6e98b866774df315481265a6566`, tip ==
//! pin at the batch T0 re-clone 2026-12-01, MIT). Original plain-Rust
//! syntheses — the mechanisms' LAWS transcribed, never upstream code (the
//! corpus convention). Deterministic integer arithmetic only — no wall
//! clock, no RNG in verdicts, no UB (the buggy arms demonstrate the
//! HAZARD structurally: mis-acceptances, would-touch arithmetic, poisoned
//! generations — never an actual out-of-bounds read).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b439_sec_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms:
//! - R4 `slot-token-serial-epoch-stale-foreign-refusal`:
//!   (a) the stale arm (the bug): a release-by-identity registry without
//!   the epoch binding ACCEPTS a token from a previous epoch after the
//!   slot was freed and re-issued — the wrong live owner is released;
//!   (b) the fixed refusals: a foreign-namespace token returns
//!   (Foreign, token) with the token RETAINED; a stale serial (the slot
//!   was re-issued between) returns (Stale, token); an out-of-bounds
//!   slot refuses; (c) the epoch arm: two registries hold distinct
//!   namespaces from one atomic counter; a cross-release refuses
//!   Foreign; (d) the exhaustion arm (F4's micro-face): the serial at
//!   `u64::MAX` refuses with typed Capacity — never a wrap; the epoch
//!   counter's checked update refuses the same way.
//! - R5 `device-live-resource-no-freeing-drop-quiescence-close`:
//!   (a) the WHEN-TO-LEAK arm (the law): a device-live resource with NO
//!   freeing Drop retains the backing after the handle drops (the
//!   deferred device callback still reads it CLEAN), and the explicit
//!   quiescence close is what releases it; (b) the freeing-Drop hazard
//!   (the bug): the same resource WITH a freeing Drop frees on scope
//!   exit and the deferred callback then reads a POISONED slot — the
//!   use-after-free the law prevents; (c) the unpublished-rollback arm:
//!   Drop rolls back only UNPUBLISHED reservations (a published one is
//!   retained); (d) the blocking-close arm: forgotten cleanup BLOCKS
//!   namespace close (typed refusal) until the explicit release lands.
//! - R6 `wire-decode-bounded-fieldwise-never-caller-pointer`:
//!   (a) the cast arm (the bug): a struct-ptr decode of an untrusted
//!   buffer trusts the LAYOUT — a field moved by a version bump decodes
//!   plausible garbage; the same path's would-touch arithmetic reads
//!   `size_of` bytes regardless of the buffer's length (the OOB hazard,
//!   demonstrated WITHOUT an actual OOB read); (b) the fixed decode:
//!   exact-length check (short/long refuse typed), fieldwise
//!   `from_le_bytes` (byte-exact), pointer-shaped fields stay opaque
//!   integers (a handle decodes as a number; the FIXED arm carries no
//!   unsafe — asserted by the arm's own body); (c) the round-trip arm:
//!   encode(decode(x)) == x and encode writes exactly SIZE bytes over a
//!   deterministic corpus; (d) the padding arm: the wire size (fields
//!   only, 12) is SMALLER than the repr(C) size (16) — the fixed decode
//!   refuses a 12-byte buffer only when SIZE says 12, never reads
//!   padding the wire never carried.

use std::hint::black_box;

// ════════════════════════════════════════════════════════════════════
// R4 — slot-token-serial-epoch-stale-foreign-refusal
// ════════════════════════════════════════════════════════════════════

/// The buggy registry: release BY INDEX, no epoch, no serial — a token
/// from a previous epoch releases whatever lives there NOW.
#[derive(Default)]
struct NaiveRegistry {
    live: [bool; 4],
}

impl NaiveRegistry {
    fn alloc(&mut self) -> usize {
        let i = self.live.iter().position(|l| !*l).expect("cap");
        self.live[i] = true;
        i
    }
    fn release(&mut self, idx: usize) {
        self.live[idx] = false; // no questions asked
    }
}

/// The fixed registry: the token binds (namespace epoch, serial, slot);
/// release refuses Foreign (wrong epoch) and Stale (serial superseded),
/// returning the token so the caller keeps custody.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Token {
    namespace: u64,
    serial: u64,
    slot: u16,
}

#[derive(Default)]
struct EpochRegistry {
    namespace: u64,
    next_serial: u64,
    serials: [u64; 4],
}

#[derive(Debug, PartialEq, Eq)]
enum ReleaseErr {
    Foreign(Token),
    Stale(Token),
    Capacity,
}

impl EpochRegistry {
    fn initialize(&mut self, namespace: &mut u64) -> Result<(), ReleaseErr> {
        // the atomic-counter shape (single-threaded fixture: the caller
        // carries the shared counter; exhaustion is typed, never a wrap)
        let next = namespace.checked_add(1).ok_or(ReleaseErr::Capacity)?;
        *namespace = next;
        self.namespace = next;
        self.next_serial = 1;
        Ok(())
    }
    fn alloc(&mut self) -> Result<Token, ReleaseErr> {
        let slot = self
            .serials
            .iter()
            .position(|s| *s == 0)
            .ok_or(ReleaseErr::Capacity)?;
        let serial = self
            .next_serial
            .checked_add(1)
            .ok_or(ReleaseErr::Capacity)?;
        self.next_serial = serial;
        self.serials[slot] = serial;
        Ok(Token {
            namespace: self.namespace,
            serial,
            slot: slot as u16,
        })
    }
    fn release(&mut self, t: Token) -> Result<(), ReleaseErr> {
        if t.namespace != self.namespace {
            return Err(ReleaseErr::Foreign(t)); // token RETAINED in the error
        }
        let idx = usize::from(t.slot);
        if idx >= 4 || self.serials[idx] != t.serial {
            return Err(ReleaseErr::Stale(t));
        }
        self.serials[idx] = 0;
        Ok(())
    }
    fn reissue(&mut self) -> Result<Token, ReleaseErr> {
        self.alloc()
    }
}

fn r4() {
    // (a) the stale arm: the naive registry accepts a token from the
    // previous epoch and releases the WRONG live owner.
    let mut naive = NaiveRegistry::default();
    let a = naive.alloc(); // owner A at 0
    let b = naive.alloc(); // owner B at 1
    naive.release(a); // A releases 0 — by index, no questions
    let c = naive.alloc(); // C re-issues 0
    naive.release(a); // A's STALE release-by-index kills C's slot
    assert!(!naive.live[c], "the naive registry freed C's live slot");
    assert!(naive.live[b], "an unrelated slot stands (scope pin)");

    // (b) the fixed refusals.
    let mut counter: u64 = 0;
    let mut reg = EpochRegistry::default();
    reg.initialize(&mut counter).expect("init");
    let t1 = reg.alloc().expect("t1"); // slot 0
    let t2 = reg.alloc().expect("t2"); // slot 1
    assert_eq!((t1.slot, t2.slot), (0, 1));
    reg.release(t1).expect("release t1");
    let t3 = reg.reissue().expect("reissue"); // slot 0 again, NEW serial
    assert_eq!(t3.slot, 0);
    // releasing the SUPERSEDED token t1 → Stale, token returned
    match reg.release(t1) {
        Err(ReleaseErr::Stale(returned)) => {
            assert_eq!(returned, t1, "the refusal carries the token");
            assert!(
                reg.serials[0] != 0,
                "the LIVE owner (t3) stands — nothing was released"
            );
        }
        other => panic!("expected Stale, got {other:?}"),
    }
    // an out-of-bounds slot refuses (no panic, typed)
    let oob = Token {
        namespace: reg.namespace,
        serial: 999,
        slot: 77,
    };
    assert!(matches!(reg.release(oob), Err(ReleaseErr::Stale(_))));
    // t2 and t3 remain live
    assert!(reg.serials[1] != 0 && reg.serials[0] != 0);

    // (c) the epoch arm: ONE shared counter backs both registries (the
    // source's single atomic), so the namespaces are DISTINCT; a
    // cross-release refuses Foreign and keeps the token.
    let mut other = EpochRegistry::default();
    other.initialize(&mut counter).expect("init other");
    assert_ne!(
        reg.namespace, other.namespace,
        "distinct epochs from one counter"
    );
    match other.release(t2) {
        Err(ReleaseErr::Foreign(returned)) => {
            assert_eq!(returned, t2);
            assert!(reg.serials[1] != 0, "the true owner stands");
        }
        other2 => panic!("expected Foreign, got {other2:?}"),
    }

    // (d) the exhaustion arm (F4's micro-face): serial at u64::MAX
    // refuses typed Capacity — never a wrap.
    let mut full = EpochRegistry {
        namespace: 5,
        next_serial: u64::MAX,
        serials: [0; 4],
    };
    assert_eq!(full.alloc(), Err(ReleaseErr::Capacity));
    // the epoch counter's checked update refuses the same way
    let mut at_max: u64 = u64::MAX;
    let mut fresh = EpochRegistry::default();
    assert_eq!(fresh.initialize(&mut at_max), Err(ReleaseErr::Capacity));
}

// ════════════════════════════════════════════════════════════════════
// R5 — device-live-resource-no-freeing-drop-quiescence-close
// ════════════════════════════════════════════════════════════════════

/// A simulated device page table: slots hold generations; the "device"
/// reads them at arbitrary later times (the deferred callback).
#[derive(Default)]
struct Device {
    backing: Vec<Option<u64>>, // Some(gen) = live entry
}

impl Device {
    fn read_slot(&self, slot: usize) -> Result<u64, &'static str> {
        self.backing.get(slot).copied().flatten().ok_or("UNMAPPED")
    }
}

/// The LAW shape: NO freeing Drop. Dropping the handle retains the
/// backing; the explicit quiescence close releases it.
struct LawHandle<'d> {
    device: &'d Device,
    slot: usize,
    gen: u64,
}

impl LawHandle<'_> {
    /// The explicit close: only legal at quiescence (the caller's duty —
    /// the fixture's quiescence is the deferred callback having drained).
    /// Takes the slot the handle stood for; the handle's own borrow has
    /// ended (the law: the close is the OWNER's act, not the handle's).
    fn quiescence_close(slot: usize, device: &mut Device) {
        device.backing[slot] = None; // released EXPLICITLY
    }
}

/// The BUG shape: a freeing Drop frees while a deferred callback is still
/// in flight.
struct FreeingHandle<'d> {
    device: &'d mut Device,
    slot: usize,
    gen: u64,
}

impl Drop for FreeingHandle<'_> {
    fn drop(&mut self) {
        self.device.backing[self.slot] = None; // frees LIVE device memory
    }
}

fn r5() {
    // (a) the WHEN-TO-LEAK arm: the handle drops, the backing RETAINS,
    // the deferred callback reads clean; the explicit close releases.
    let device = Device {
        backing: vec![Some(7), None],
    };
    let (gen, live_before) = {
        let h = LawHandle {
            device: &device,
            slot: 0,
            gen: 7,
        };
        let live = h
            .device
            .read_slot(h.slot)
            .expect("the slot the handle stands for");
        assert_eq!(live, h.gen, "the handle's fields read live before the drop");
        (h.gen, live)
    }; // the handle is gone — the law keeps the backing
    assert_eq!(
        device.read_slot(0),
        Ok(7),
        "no freeing Drop: the resource RETAINS"
    );
    assert_eq!(gen, live_before);
    // the deferred callback drains (the fixture's quiescence), THEN the
    // explicit close releases.
    let mut device_mut = device;
    LawHandle::quiescence_close(0, &mut device_mut);
    assert_eq!(
        device_mut.read_slot(0),
        Err("UNMAPPED"),
        "explicit close released"
    );

    // (b) the freeing-Drop hazard: the deferred callback then reads a
    // POISONED slot — the use-after-free the law prevents (deterministic
    // simulation: the freed slot's generation is consumed).
    let mut device2 = Device {
        backing: vec![Some(9), None],
    };
    let slot = 0;
    {
        let fh = FreeingHandle {
            device: &mut device2,
            slot,
            gen: 9,
        };
        assert_eq!(
            fh.device.read_slot(fh.slot),
            Ok(fh.gen),
            "live before the free"
        );
    } // Drop frees here
    // the in-flight callback now touches the freed slot:
    let read = device2.read_slot(slot);
    assert_eq!(
        read,
        Err("UNMAPPED"),
        "the deferred callback hits the freed slot"
    );
    // The HAZARD in a real device is worse than UNMAPPED: the freed
    // memory is REUSABLE — a subsequent allocation lands in the slot the
    // callback still trusts (its generation check passes against the NEW
    // occupant's data or, worse, the stale pointer is writable). The
    // law: there is intentionally no freeing Drop — loss of the handle
    // retains, explicit close remains required.
    device2.backing[slot] = Some(0xDEAD); // the slot is REISSUED
    assert_eq!(
        device2.read_slot(slot),
        Ok(0xDEAD),
        "reissued into the freed slot"
    );

    // (c) the unpublished-rollback arm: Drop rolls back only UNPUBLISHED
    // reservations; a published one is retained by the same law.
    #[derive(Default)]
    struct ReservationLedger {
        published: Vec<u64>,
        unpublished: Vec<u64>,
    }
    struct Reservation<'l> {
        ledger: &'l mut ReservationLedger,
        id: u64,
        gpu_visible: bool,
    }
    impl Drop for Reservation<'_> {
        fn drop(&mut self) {
            if !self.gpu_visible {
                // roll back only the unpublished reservation
                self.ledger.unpublished.retain(|v| *v != self.id);
                self.ledger.unpublished.push(ROLLED_BACK);
            } // published: retained — no freeing on drop
        }
    }
    const ROLLED_BACK: u64 = 0xFFFF;
    let mut ledger = ReservationLedger::default();
    let pub_id = 100;
    let unpub_id = 200;
    ledger.published.push(pub_id);
    ledger.unpublished.push(unpub_id);
    {
        let _keep = Reservation {
            ledger: &mut ledger,
            id: pub_id,
            gpu_visible: true,
        };
    }
    {
        let _rolls = Reservation {
            ledger: &mut ledger,
            id: unpub_id,
            gpu_visible: false,
        };
    }
    assert!(
        ledger.published.contains(&pub_id),
        "published reservation RETAINED through drop"
    );
    assert!(
        ledger.unpublished.contains(&ROLLED_BACK),
        "unpublished reservation rolled back"
    );

    // (d) the blocking-close arm: forgotten cleanup BLOCKS the namespace
    // close (typed refusal) until the explicit release lands — blocking,
    // never silent reuse.
    #[derive(Default)]
    struct Namespace {
        retained: Vec<u64>,
        closed: bool,
    }
    impl Namespace {
        fn try_close(&mut self) -> Result<(), &'static str> {
            if !self.retained.is_empty() {
                return Err("BLOCKED: live references retain the namespace");
            }
            self.closed = true;
            Ok(())
        }
        fn release(&mut self, id: u64) {
            self.retained.retain(|v| *v != id);
        }
    }
    let mut ns = Namespace {
        retained: vec![42],
        closed: false,
    };
    assert_eq!(
        ns.try_close(),
        Err("BLOCKED: live references retain the namespace"),
        "forgotten cleanup blocks the close"
    );
    ns.release(42); // the explicit release the caller owed
    assert_eq!(ns.try_close(), Ok(()));
    assert!(ns.closed);
}

// ════════════════════════════════════════════════════════════════════
// R6 — wire-decode-bounded-fieldwise-never-caller-pointer
// ════════════════════════════════════════════════════════════════════

/// The wire: four fields, 12 bytes ON THE WIRE.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Packet {
    dom: u32,
    bus: u8,
    slot: u8,
    handle: u16, // pointer-SHAPED on the device — an opaque integer here
}

impl Packet {
    const SIZE: usize = 12;
    fn encode(&self, bytes: &mut [u8]) -> Result<(), &'static str> {
        if bytes.len() != Self::SIZE {
            return Err("length");
        }
        bytes[0..4].copy_from_slice(&self.dom.to_le_bytes());
        bytes[4] = self.bus;
        bytes[5] = self.slot;
        bytes[6..8].copy_from_slice(&self.handle.to_le_bytes());
        bytes[8..12].copy_from_slice(&0u32.to_le_bytes()); // reserved
        Ok(())
    }
    fn decode(bytes: &[u8]) -> Result<Self, &'static str> {
        if bytes.len() != Self::SIZE {
            return Err("length"); // the exact-length gate
        }
        let dom = u32::from_le_bytes(bytes[0..4].try_into().unwrap());
        let bus = bytes[4];
        let slot = bytes[5];
        let handle = u16::from_le_bytes(bytes[6..8].try_into().unwrap());
        Ok(Self {
            dom,
            bus,
            slot,
            handle,
        })
    }
}

/// The buggy decode: a struct-ptr cast. The struct's repr(C) image is 16
/// bytes (handle got widened) and the cast reads `size_of` bytes with no
/// length question.
#[repr(C)]
#[derive(Clone, Copy)]
struct CastPacket {
    dom: u32,
    bus: u8,
    slot: u8,
    handle: u32, // widened by a "version bump"
    _pad: [u8; 4],
}

fn cast_decode(bytes: &[u8]) -> CastPacket {
    // THE BUG SHAPE: no length check, layout trusted, fields read by
    // OFFSET (the fixture reads offsets off the repr(C) layout instead of
    // dereferencing a short buffer — the hazard is demonstrated by
    // arithmetic, never by an actual OOB read).
    let would_touch = std::mem::size_of::<CastPacket>();
    let _ = black_box(would_touch); // the cast touches this many bytes
    CastPacket {
        dom: u32::from_le_bytes(bytes[0..4].try_into().unwrap()),
        bus: bytes[4],
        slot: bytes[5],
        handle: u32::from_le_bytes(bytes[6..10].try_into().unwrap()),
        _pad: [0; 4],
    }
}

fn r6() {
    // (a) the cast arm: the widened handle reads the RESERVED bytes as
    // its high half — plausible garbage from a version drift; and the
    // would-touch arithmetic shows the OOB hazard on a short buffer.
    let mut wire = [0u8; 12];
    let pkt = Packet {
        dom: 5,
        bus: 2,
        slot: 9,
        handle: 0xBEEF,
    };
    pkt.encode(&mut wire).expect("encode");
    // the sender's reserved half carries junk (the wire beyond SIZE is
    // unvalidated by the cast — it reads whatever is there):
    let mut padded_wire = wire;
    padded_wire[8..12].copy_from_slice(&[0xAA, 0xBB, 0xCC, 0xDD]);
    let cast = cast_decode(&padded_wire);
    assert_eq!(cast.dom, 5);
    assert_eq!(cast.bus, 2);
    assert_eq!(cast.slot, 9);
    assert_ne!(
        cast.handle,
        u32::from(pkt.handle),
        "the widened field read the reserved half — layout drift garbage"
    );
    // the FIXED decode of the same bytes ignores the half it does not
    // own and returns the fields exactly:
    assert_eq!(
        Packet::decode(&padded_wire),
        Ok(pkt),
        "fixed decode owns SIZE bytes only"
    );
    // the OOB hazard, structurally: the cast path touches size_of bytes
    // even when the caller sent SIZE bytes (12 < 16).
    let would_touch = std::mem::size_of::<CastPacket>();
    assert!(
        would_touch > Packet::SIZE,
        "the cast would read {would_touch} bytes from a {}-byte buffer",
        Packet::SIZE
    );

    // (b) the fixed decode: exact-length gate, fieldwise, opaque handle.
    let decoded = Packet::decode(&wire).expect("fixed decode");
    assert_eq!(decoded, pkt, "fieldwise decode is byte-exact");
    assert!(matches!(Packet::decode(&wire[..11]), Err("length")));
    assert!(matches!(Packet::decode(&wire[..5]), Err("length")));
    let mut long = [0u8; 13];
    long[..12].copy_from_slice(&wire);
    assert!(matches!(Packet::decode(&long), Err("length")));
    // pointer-shaped fields stay OPAQUE integers: the handle is a u16
    // number — the fixed arm NEVER forms a pointer from it (no unsafe,
    // no deref; the value rides as an id).
    assert_eq!(decoded.handle, 0xBEEF);

    // (c) the round-trip arm: encode(decode(x)) == x, exact SIZE writes.
    let mut seed: u64 = 0x5EED_4339;
    for i in 0..64 {
        seed = seed.wrapping_add(0x9E37_79B9_7F4A_7C15).rotate_left(7) ^ seed.rotate_right(13);
        let p = Packet {
            dom: (seed >> 32) as u32,
            bus: (seed >> 24) as u8,
            slot: (seed >> 16) as u8,
            handle: (seed >> 8) as u16,
        };
        let mut buf = [0u8; 12];
        p.encode(&mut buf).expect("rt encode");
        let back = Packet::decode(&buf).expect("rt decode");
        assert_eq!(back, p, "round-trip {i}");
        // the encode wrote EXACTLY the SIZE bytes (reserved stayed 0)
        assert_eq!(&buf[8..12], &[0, 0, 0, 0]);
    }

    // (d) the padding arm: the wire size (fields only, 12) is smaller
    // than the repr(C) image (16 with the widened field) — the fixed
    // decode's contract is the WIRE'S SIZE, never size_of.
    assert_eq!(Packet::SIZE, 12);
    assert_eq!(std::mem::size_of::<CastPacket>(), 16);
    assert!(
        Packet::SIZE < std::mem::size_of::<CastPacket>(),
        "the wire contract is the fields' SIZE, not the host layout"
    );
}

fn main() {
    r4();
    r5();
    r6();
    println!("b439_sec_fixtures: all arms green");
}

#[cfg(test)]
mod tests {
    #[test]
    fn b439_sec_all_arms() {
        super::r4();
        super::r5();
        super::r6();
    }
}
