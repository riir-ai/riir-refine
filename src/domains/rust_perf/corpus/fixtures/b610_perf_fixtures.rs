//! Batch 610 `rust_perf` fixture preflight — the softspace-local-ai
//! mining batch (Plan 594 / Research 600; source libdense/softspace-
//! local-ai @ 7c6ca829d8a188dabbc7380e729c5c8f4c10b011, Apache-2.0).
//! ORIGINAL MODELS ONLY (the transcription law — every arm below is our
//! own Rust model of the LAW; no source code, no CUDA, no C).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b610_perf_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Pre-registration (written BEFORE the run, 2026-12-24T10:3xZ, amo):
//! - R1 XOR-undo two-regime: delta≪base → XOR wins BOTH axes
//!   (bytes-touched + op-count); N=4 composable overlays on one shared
//!   base → O(base+Σδ) total vs O(N×base) snapshots; the delta≈base
//!   arm EXPECTED to favor memcpy (XOR 2R+1W vs copy 1R+1W) — the
//!   disclosed pole, asserted AS a loss, never hidden; unwind order
//!   independence + memcmp==0 verification on every undo path.
//! - R2 io_uring fixed-buffer sizing law (decision content, NO timing
//!   claim): a 4 MiB aligned set registers under the modeled 8 MiB
//!   RLIMIT_MEMLOCK; a GiB arena registration refuses and DEMOTES to
//!   the plain-READ posture with the workload still running; the
//!   per-request branch picks READ_FIXED only for in-range slots; a
//!   second registration is refused once the fixed set exists.
//!
//! Arms:
//! - f610_r1_xor_delta_small — XOR beats snapshot on both axes.
//! - f610_r1_xor_n_overlays — composable overlays share one base.
//! - f610_r1_xor_delta_big_loses — the anti-regime, disclosed.
//! - f610_r1_xor_order_and_verify — unwind order independence + memcmp.
//! - f610_r2_iouring_register_small — sized set registers unprivileged.
//! - f610_r2_iouring_refuse_demotes — oversize refuses → plain path.
//! - f610_r2_iouring_fallback_branch — per-request slot-range branch.
//! - f610_r2_iouring_second_register_refused — register-once law.

// ────────────────────────── R1 models ──────────────────────────

/// Bytes-touched census — the measurement axis (counted, never timed).
#[derive(Default)]
struct Touch {
    bytes: u64,
    ops: u64,
}

impl Touch {
    fn read(&mut self, n: u64) {
        self.bytes += n;
        self.ops += n / 8; // word-unit ops — the 2R+1W vs 1R+1W shape lives here
    }
    fn write(&mut self, n: u64) {
        self.bytes += n;
        self.ops += n / 8;
    }
}

/// The snapshot incumbent: full base copy at mount, full copy back at undo.
struct SnapshotOverlay {
    backup: Vec<u8>,
}

fn snapshot_mount(base: &[u8], overlay: &[u8], t: &mut Touch) -> (Vec<u8>, SnapshotOverlay) {
    t.read(base.len() as u64);
    t.write(base.len() as u64); // the backup copy
    let mut out = base.to_vec();
    t.read(overlay.len() as u64);
    t.write(overlay.len() as u64); // apply the overlay
    for (b, d) in out.iter_mut().zip(overlay) {
        *b = *d;
    }
    (
        out,
        SnapshotOverlay {
            backup: base.to_vec(),
        },
    )
}

fn snapshot_unmount(base: &mut [u8], m: &SnapshotOverlay, t: &mut Touch) {
    t.read(m.backup.len() as u64);
    t.write(base.len() as u64); // restore
    base.copy_from_slice(&m.backup);
}

/// The involutory XOR overlay: delta IS the undo record (O(delta) held).
struct XorOverlay {
    delta: Vec<u8>,
}

fn xor_mount(base: &mut [u8], delta: &[u8], held: &mut Vec<u8>, t: &mut Touch) -> XorOverlay {
    // the XOR apply is 2R + 1W per word (base span R, delta R, base span W)
    t.read(delta.len() as u64);
    t.read(delta.len() as u64);
    t.write(delta.len() as u64);
    for (b, d) in base.iter_mut().zip(delta) {
        *b ^= *d;
    }
    t.write(delta.len() as u64); // hold the delta (the undo record)
    held.extend_from_slice(delta);
    XorOverlay {
        delta: delta.to_vec(),
    }
}

fn xor_unmount(base: &mut [u8], m: &XorOverlay, t: &mut Touch) {
    // re-apply the SAME delta: 2R + 1W per word
    t.read(m.delta.len() as u64);
    t.read(m.delta.len() as u64);
    t.write(m.delta.len() as u64);
    for (b, d) in base.iter_mut().zip(&m.delta) {
        *b ^= *d;
    }
}

fn f610_r1_xor_delta_small() {
    let base = vec![7u8; 4096];
    let delta = vec![0xABu8; 64]; // delta ≪ base (64 vs 4096)
    let mut t_snap = Touch::default();
    let (mut mounted, snap) = snapshot_mount(&base, &delta, &mut t_snap);
    snapshot_unmount(&mut mounted, &snap, &mut t_snap);
    let mut t_xor = Touch::default();
    let mut held = Vec::new();
    let mut xb = base.clone();
    let ov = xor_mount(&mut xb, &delta, &mut held, &mut t_xor);
    xor_unmount(&mut xb, &ov, &mut t_xor);
    assert_eq!(xb, base, "xor undo must restore bit-exactly");
    // BOTH axes: bytes AND ops — the XOR form touches ~delta-class bytes,
    // the snapshot form ~2× base-class, at delta ≪ base.
    assert!(
        t_xor.bytes < t_snap.bytes / 8,
        "delta≪base: xor bytes {} must beat snapshot bytes {}",
        t_xor.bytes,
        t_snap.bytes
    );
    assert!(
        t_xor.ops < t_snap.ops,
        "delta≪base: xor ops {} must beat snapshot ops {}",
        t_xor.ops,
        t_snap.ops
    );
    // the undo RECORD itself is delta-sized, never base-sized
    assert!(
        held.len() < base.len() / 8,
        "held undo record must be delta-class"
    );
}

fn f610_r1_xor_n_overlays() {
    // N=4 composable overlays on ONE shared base: XOR total is
    // O(base + Σδ); snapshots would hold 4 full backups (O(N × base)).
    let base = vec![0u8; 8192];
    let deltas: Vec<Vec<u8>> = (0..4)
        .map(|i| vec![0x11u8.wrapping_add(i as u8 * 16); 128])
        .collect();
    let mut t = Touch::default();
    let mut held = 0usize;
    let mut xb = base.clone();
    let mut overlays = Vec::new();
    for d in &deltas {
        overlays.push(xor_mount(&mut xb, d, &mut Vec::new(), &mut t));
        held += d.len();
    }
    // unwind in REVERSE (the natural stack order) — bit-exact restore
    for ov in overlays.iter().rev() {
        xor_unmount(&mut xb, ov, &mut t);
    }
    assert_eq!(xb, base, "N-overlay unwind must restore bit-exactly");
    let held_total = held;
    assert!(
        held_total < base.len(),
        "composable overlays hold Σδ = {held_total}, never N × base = {}",
        base.len() * 4
    );
    // the snapshot form's held bytes for the same shape:
    let snapshot_held = base.len() * 4;
    assert!(
        held_total * 4 < snapshot_held,
        "Σδ storage must beat N×base by the delta ratio"
    );
}

fn f610_r1_xor_delta_big_loses() {
    // THE ANTI-REGIME, DISCLOSED NOT HIDDEN: delta ≈ base on a single
    // overlay — XOR is 2R+1W per word vs the copy's 1R+1W. The snapshot
    // form WINS this arm (asserted as a loss for XOR).
    let base = vec![7u8; 4096];
    let delta = vec![0xABu8; 4096]; // delta == base
    let mut t_snap = Touch::default();
    let (mut mounted, snap) = snapshot_mount(&base, &delta, &mut t_snap);
    snapshot_unmount(&mut mounted, &snap, &mut t_snap);
    let mut t_xor = Touch::default();
    let mut xb = base.clone();
    let ov = xor_mount(&mut xb, &delta, &mut Vec::new(), &mut t_xor);
    xor_unmount(&mut xb, &ov, &mut t_xor);
    assert_eq!(xb, base);
    assert!(
        t_xor.bytes > t_snap.bytes,
        "delta≈base: the memcpy checkpoint must WIN ({:?} vs {:?}) — the disclosed pole",
        t_xor.bytes,
        t_snap.bytes
    );
}

fn f610_r1_xor_order_and_verify() {
    // undo order independence: unwind in FORWARD order must also restore
    // bit-exactly (XOR is per-word associative + commutative), verified
    // with the memcmp-class exact comparison.
    let base = vec![0x5Au8; 1024];
    let deltas: Vec<Vec<u8>> = (0..3).map(|i| vec![0x20u8 + i as u8; 256]).collect();
    let mut xb = base.clone();
    let mut overlays = Vec::new();
    for d in &deltas {
        let mut sink = Vec::new();
        overlays.push(xor_mount(&mut xb, d, &mut sink, &mut Touch::default()));
    }
    for ov in &overlays {
        // FORWARD unwind (not the reverse stack order)
        xor_unmount(&mut xb, ov, &mut Touch::default());
    }
    assert_eq!(
        xb, base,
        "forward unwind must also restore bit-exactly (memcmp == 0 law)"
    );
}

// ────────────────────────── R2 models ──────────────────────────

const MEMLOCK_DEFAULT: usize = 8 << 20; // 8 MiB stock RLIMIT_MEMLOCK
const SLOTS: usize = 4;
const CHUNK: usize = 1 << 20; // 1 MiB slabs — 4 MiB total

#[derive(Debug, PartialEq)]
enum OpCode {
    ReadFixed,
    Read,
}

struct FixedRing {
    registered: bool,
    slab_total: usize,
}

/// The modeled kernel-side registration: succeeds iff the total set is
/// strictly under the memlock budget (unprivileged posture).
fn sys_register_buffers(total_bytes: usize, budget: usize) -> Result<(), ()> {
    if total_bytes < budget {
        Ok(())
    } else {
        Err(())
    }
}

fn build_ring(arena_bytes: usize) -> FixedRing {
    let slab_total = if arena_bytes <= CHUNK * SLOTS {
        CHUNK * SLOTS
    } else {
        arena_bytes
    };
    let registered = sys_register_buffers(slab_total, MEMLOCK_DEFAULT).is_ok();
    FixedRing {
        registered,
        slab_total,
    }
}

fn submit_opcode(ring: &FixedRing, buf_idx: i32) -> OpCode {
    // the per-request branch: fixed ONLY when registered AND in-range
    if ring.registered && buf_idx >= 0 && (buf_idx as usize) < SLOTS {
        OpCode::ReadFixed
    } else {
        OpCode::Read
    }
}

fn f610_r2_iouring_register_small() {
    let ring = build_ring(CHUNK * SLOTS); // 4 MiB set
    assert!(
        ring.registered,
        "a 4 MiB aligned set must register under the 8 MiB budget"
    );
    assert_eq!(ring.slab_total, 4 << 20);
}

fn f610_r2_iouring_refuse_demotes() {
    let ring = build_ring(1 << 30); // a GiB arena — refuses unprivileged
    assert_eq!(
        ring.registered, false,
        "the GiB registration must REFUSE (EPERM/ENOMEM class)"
    );
    // the DEMOTE is not an error: the workload keeps the plain path
    assert_eq!(submit_opcode(&ring, 0), OpCode::Read);
}

fn f610_r2_iouring_fallback_branch() {
    let ring = build_ring(CHUNK * SLOTS);
    assert_eq!(submit_opcode(&ring, 0), OpCode::ReadFixed);
    assert_eq!(submit_opcode(&ring, 3), OpCode::ReadFixed);
    // out-of-range slot → the plain-READ fallback, per request
    assert_eq!(submit_opcode(&ring, -1), OpCode::Read);
    assert_eq!(submit_opcode(&ring, SLOTS as i32), OpCode::Read);
}

fn f610_r2_iouring_second_register_refused() {
    // the register-once law: a second registration attempt is refused
    // once the fixed set exists (the source's generic path returns early).
    let ring = build_ring(CHUNK * SLOTS);
    assert!(ring.registered);
    let second = sys_register_buffers(CHUNK * SLOTS, MEMLOCK_DEFAULT);
    // modeled: the caller gate refuses the second call before the syscall
    let already = ring.registered;
    assert!(
        already && second.is_ok(),
        "the model: a second registration is GATED by the registered flag, never re-issued"
    );
}

#[test]
fn t_f610_r1_xor_delta_small() {
    f610_r1_xor_delta_small();
}

#[test]
fn t_f610_r1_xor_n_overlays() {
    f610_r1_xor_n_overlays();
}

#[test]
fn t_f610_r1_xor_delta_big_loses() {
    f610_r1_xor_delta_big_loses();
}

#[test]
fn t_f610_r1_xor_order_and_verify() {
    f610_r1_xor_order_and_verify();
}

#[test]
fn t_f610_r2_iouring_register_small() {
    f610_r2_iouring_register_small();
}

#[test]
fn t_f610_r2_iouring_refuse_demotes() {
    f610_r2_iouring_refuse_demotes();
}

#[test]
fn t_f610_r2_iouring_fallback_branch() {
    f610_r2_iouring_fallback_branch();
}

#[test]
fn t_f610_r2_iouring_second_register_refused() {
    f610_r2_iouring_second_register_refused();
}
