//! Entries slice — Batch 610 (2026-12-24): the softspace-local-ai mining
//! batch (Plan 594 — Research 600 the controlling record, verdict AGREE
//! r1 via the fallback sub-agent reviewer session `4677fdf5-6ff1-4e9f-
//! 8866-09ade17c4918`; conditions C1–C4 folded into the plan as gates;
//! the authoring lane over the staged pool, the verdict NOT
//! re-litigated). Source: libdense/softspace-local-ai @ `7c6ca829d8a1
//! 88dabbc7380e729c5c8f4c10b011` (Apache-2.0, 2 commits, pseudonymous
//! "aquarius lab / merlin numa"; the marketing wrapper is heavy AI-slop
//! and every headline receipt is SELF-REPORTED — quarantined; the
//! grades rest ONLY on the code read, re-verified at the pin THIS
//! batch, HEAD == pin EXACT). Provenance caveats carried per rule.
//! TWO `rust_perf` rules here; the batch's kernel half (the D4 dual-shell
//! lattice KV pack) rides `entries_gpu_226`. Fixtures:
//! `corpus/fixtures/b610_perf_fixtures.rs` — ORIGINAL models only,
//! standalone debug AND -O. Dedup greps re-run at authoring HEAD
//! `e3f5172f` (the claim); results in-rule.

use crate::domains::rust_perf::PerfRule;

/// Data table, not logic - grows with distillation batches.
#[must_use]
pub fn entries() -> Vec<PerfRule> {
    vec![
        r1_involutory_xor_overlay_undo(),
        r2_iouring_registered_fixed_buffers(),
    ]
}

// ---------------------------------------------------------------------------
// R1 — involutory-xor-overlay-undo (verdict B−/C+ on its own; the reviewer's
// condition C1 shapes the citation: the UNMOUNT-XOR half only)
// ---------------------------------------------------------------------------
#[must_use]
#[allow(clippy::too_many_lines)] // the concept carries the full adjudication (the corpus convention)
fn r1_involutory_xor_overlay_undo() -> PerfRule {
    PerfRule {
        rule_id: "involutory-xor-overlay-undo".to_string(),
        name: "an overlay's undo is an involutory XOR — mount applies delta as payload ^= delta, unmount re-applies the SAME delta (A ^ B ^ B == A, memcmp-verified), N composable overlays stack on one shared base in O(base + Σδ) bytes-touched instead of O(N × base) snapshot copies; the delta≈base single overlay is the named anti-regime where the memcpy checkpoint wins".to_string(),
        category: "allocation".to_string(),
        buggy_code: r"// An overlay system (adapter hot-swap, feature flags, draft-model
// mounts) undoes each overlay by RESTORING A FULL SNAPSHOT of the
// base taken at mount time. Every mount costs a full base-sized copy
// held forever; every unmount copies the base BACK; N stacked
// overlays either forbid stacking or serialize through N full-size
// backups.
struct OverlayMount {
    backup: Vec<u8>, // FULL base-sized copy, held for the overlay's life
}

fn mount(base: &mut [u8], delta: &[u8]) -> OverlayMount {
    let backup = base.to_vec(); // O(base) bytes — the undo debt
    for (b, d) in base.iter_mut().zip(delta) { *b = *d; }
    OverlayMount { backup }
}

fn unmount(base: &mut [u8], m: &OverlayMount) {
    base.copy_from_slice(&m.backup); // O(base) bytes AGAIN on undo
}".to_string(),
        fixed_code: r"// The undo is an INVOLUTION: mount XORs the delta in, unmount XORs
// the SAME delta out. A ^ B ^ B == A — no backup of the base is kept,
// the delta buffer IS the undo record, and N overlays compose because
// XOR is associative and order-independent per word: unwinding in any
// order restores the base bit-exactly (verify with memcmp == 0).
struct XorOverlay {
    delta: Vec<u8>, // O(delta), not O(base)
}

fn mount(base: &mut [u8], delta: &[u8]) -> XorOverlay {
    for (b, d) in base.iter_mut().zip(delta) { *b ^= *d; }
    XorOverlay { delta: delta.to_vec() }
}

fn unmount(base: &mut [u8], m: &XorOverlay) {
    for (b, d) in base.iter_mut().zip(&m.delta) { *b ^= *d; } // same delta
}

fn two_regime_honesty(base: &[u8], delta: &[u8]) -> bool {
    // THE TWO-REGIME HONESTY (disclosed, never hidden): one overlay whose
    // delta is ~= the whole base LOSES to the memcpy checkpoint — XOR is
    // 2 reads + 1 write per word vs the copy's 1 read + 1 write. The win
    // needs delta << base (the delta alone is the O(undo) record) or N > 1
    // composable overlays on one shared base (O(base + Σδ) vs O(N × base)).
    delta.len() * 10 < base.len()
}".to_string(),
        context_notes: Some(r"Grade B−/C+ on its own (the reviewer's own note), suggestion-only NotBenchable-by-domain (the win metric is bytes-touched on a CUDA overlay mount/unmount — the rust_perf_bench validator prices neither; bench_spec None). SOURCE: libdense/softspace-local-ai @ 7c6ca829d8a188dabbc7380e729c5c8f4c10b011 (Apache-2.0; 2 commits, pseudonymous; T0 re-clone THIS batch HEAD == pin EXACT, quotes byte-verified at the pin). C1 (reviewer condition, HONORED — the citation shape): the source tree witnesses ONLY the unmount-XOR half — `kernel_mlora_n5_xor_u32` (engines/qwen4_1t/hwm1_n2_mlora.cuh:141-149, payload ^= delta per word) + `unmount_n5_xor` (:498-513, the SAME delta buffer re-applied, `site_nonzero_mask` cleared) with the involutory comment verbatim :141 'Involutory XOR swap in VRAM for bit-exact N5 unwind (`A ^ B ^ B == A`, memcmp == 0)' — while the MOUNT side is a full-copy `cudaMemcpy` of the payload as the delta 'against a zero base' (:483-490: `cudaMemcpyAsync(d_xor_backup, d_payload, ...)` D2D after the H2D payload copy) and `d_xor_backup` is allocated FULL-SIZE (`ensure_vram`, :445-452: one `cudaMalloc` of `alloc_b` for both). The tree therefore demonstrates the degenerate delta≈base instance — which is this rule's OWN named anti-regime — never an O(delta) mount into a live base; the delta≪base / N-overlay two-regime below is the DISTILLED GENERALIZATION, carried as generalization, never as a demonstrated mechanism, and the zero-base + O(base)-storage disclosure rides in-rule wherever the rule is served. THE LAW (two-regime, honestly framed): an undo that must restore bit-exact state is either (a) a SNAPSHOT (copy the base out at mount, copy it back at undo — O(base) at mount AND at undo, order-independent for free) or (b) an INVOLUTORY DELTA (apply delta on mount, re-apply the same delta on undo — O(delta) when delta ≪ base, composable across N overlays on one shared base at O(base + Σδ) total vs O(N × base) snapshots, per-word order-independent because XOR is associative + commutative + self-inverse; verification is `memcmp == 0` against the pristine base after the unwind). The regimes meet where delta ≈ base on a single overlay: XOR touches 2R+1W per word vs the copy's 1R+1W — the checkpoint WINS there, and the source's own code is that losing instance. The rule arms when ANY of: delta ≪ base (the delta alone is the undo record — no second base-sized buffer ever exists), or N > 1 overlays must stack and unwind on one shared base (each snapshot copy would pin another full base), or the undo path is hot and the delta is sparse. REGIME: adapter/overlay hot-swap over a shared weight or state base (LoRA-class overlays, feature-flag toggles, draft-model mounts), specdec rollback windows over a shared KV/state base, config overlays over a base config. ANTI-REGIMES: single overlay with delta ≈ base (memcpy checkpoint wins — the disclosed pole); state that cannot express as word-XOR (floats with NaN payloads aside — bit patterns XOR fine, but any semantic invariant over the bytes that XOR breaks must refuse the transform); undo that must restore a CHECKPOINT FROM AN EARLIER EPOCH rather than the immediate base (multi-generation rewind is the journal family's axis, not an involution). COMPOSE-CITES (adjudicated in-rule, never merge): `lazy-rollback-journaled-window-replay` (entries_gpu_152) owns the JOURNAL+REPLAY pole (defer state writes, replay a window — the opposite mechanism for the same undo need; compose on the specdec rollback surface); `capacity-gated-exact-undo-loud-degrade` (rust_perf) owns the AVAILABILITY axis (whether undo exists at all under a budget — THIS owns the undo MECHANISM once it exists); `append-cache-rewind-overwrite-in-place` owns the pointer-rewind pole; `chunk-boundary-state-checkpoint-bitwise-backward` + `mtp-ring-rebase-covers-rollback-window` own the training-checkpoint/specdec-window axes (adjacent genera, cited not owners); `rollback-snapshot-covers-all-mutable-state` owns snapshot COMPLETENESS (which state must the undo cover — orthogonal to HOW). DEDUP (re-run at authoring HEAD e3f5172f, 3+ vocabularies over src/): grep 'involutory|xor-rollback|A ^ B ^ B|xor_undo|delta.*undo' over all domains' rule_id/name/context lines → ZERO owners (the xor hits are sec's masking families + kernel arithmetic rules, different senses); grep 'rollback|rewind|undo' → the enumerated adjacent genera above, all adjudicated different axes; grep 'snapshot|backup' → completeness/allocation families, none an involution mechanism. UPSTREAM: the unmount half PRESENT at the pin (their landed mechanism), the mount half ABSENT as O(delta) (their code is the zero-base full-copy) — decision content only; the source is C11/CUDA, never a PR surface. FIXTURE: corpus/fixtures/b610_perf_fixtures.rs f610_r1 (bytes-touched + op-count axes, deterministic interleaved arms: delta≪base → XOR wins both axes; N=4 composable overlays on one shared base → O(base+Σδ) vs 4×base snapshots; the delta≈base arm EXPECTED to favor memcpy — disclosed, not hidden; unwind order-independence + memcmp==0 verification). Batch 610 / Plan 594 / Research 600.".to_string()),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}

// ---------------------------------------------------------------------------
// R2 — iouring-registered-fixed-buffers-unprivileged (decision content,
// NotBenchable-by-platform — Linux-only surface, the B446 annotation class)
// ---------------------------------------------------------------------------
#[must_use]
fn r2_iouring_registered_fixed_buffers() -> PerfRule {
    PerfRule {
        rule_id: "iouring-registered-fixed-buffers-unprivileged".to_string(),
        name: "io_uring READ_FIXED needs IORING_REGISTER_BUFFERS, and unprivileged registration succeeds only under the RLIMIT_MEMLOCK pin budget — size a SMALL fixed slab set (aligned, zeroed, deliberately under the default 8 MiB RLIMIT_MEMLOCK), register once, fall back to plain READ per request when the registration was refused or the index is out of the fixed set".to_string(),
        category: "io".to_string(),
        buggy_code: r#"// io_uring reads into freshly allocated per-request buffers with
// plain IORING_OP_READ: the kernel pins/unpins the user pages on
// EVERY I/O, and a later attempt to switch to READ_FIXED registers
// the whole multi-GiB arena — the registration fails with EPERM/
// ENOMEM on the stock 8 MiB RLIMIT_MEMLOCK, so the code falls back
// to the pinned-per-I/O path forever and calls io_uring "slow".
fn wire_ring(arena_bytes: usize) -> bool {
    let arena = alloc_arena(arena_bytes); // GiB-class
    // registration of the whole arena:
    //   EPERM — RLIMIT_MEMLOCK is 8 MiB by default
    let registered = register_buffers(ring, &arena).is_ok();
    registered
}

fn submit_read(sqe: &mut Sqe, dst: &Buf, registered: bool) {
    if registered {
        sqe.opcode = IORING_OP_READ_FIXED; // never reached on stock limits
    } else {
        sqe.opcode = IORING_OP_READ; // kernel pins dst's pages every I/O
    }
    sqe.addr = dst.as_ptr();
}"#.to_string(),
        fixed_code: r"// A SMALL aligned fixed slab set — sized so the ONE-TIME
// IORING_REGISTER_BUFFERS succeeds unprivileged (total strictly
// under the default RLIMIT_MEMLOCK) — carries the hot reads at zero
// per-I/O page pinning; oversized/cold buffers keep the plain READ
// path per request. Registration failure is not an error: it demotes
// the ring to the plain path and the workload still runs.
const SLOTS: usize = 4;
const CHUNK: usize = 1 << 20; // 4 MiB total < 8 MiB default RLIMIT_MEMLOCK

struct FixedRing {
    slabs: [usize; SLOTS], // page-aligned slab bases (modeled)
    registered: bool,
}

fn new_ring(register: impl Fn(&[usize]) -> bool) -> FixedRing {
    let mut slabs = [0usize; SLOTS];
    let mut ok = true;
    for s in &mut slabs {
        // page-aligned, zeroed, bounded — the set is the registration unit
        *s = aligned_alloc(4096, CHUNK);
        ok &= *s != 0;
    }
    let registered = ok && register(&slabs);
    FixedRing { slabs, registered }
}

fn submit_read(m: &FixedRing, sqe: &mut Sqe, buf_idx: i32) {
    if m.registered && buf_idx >= 0 && (buf_idx as usize) < SLOTS {
        sqe.opcode = IORING_OP_READ_FIXED;
        sqe.buf_index = buf_idx as u16; // kernel writes into the registered slab
        sqe.addr = m.slabs[buf_idx as usize];
    } else {
        sqe.opcode = IORING_OP_READ; // graceful plain-READ fallback
        sqe.addr = dst_ptr();
    }
}".to_string(),
        context_notes: Some(r"SUGGESTION-ONLY NotBenchable-by-platform (Linux-only surface — io_uring does not exist on macOS/Windows; the B446 precedent for the annotation class; bench_spec None). SOURCE: libdense/softspace-local-ai @ 7c6ca829d8a188dabbc7380e729c5c8f4c10b011 (Apache-2.0; T0 re-clone THIS batch HEAD == pin EXACT, quotes byte-verified at the pin; the file is C — the fixture is our own Rust model of the LAW, no C transcribed). THE SOURCE MECHANISM (engines/jolt_dsv41/dsv41_iouring_merlin.c:113-185, read at the pin): the setup comment verbatim :113-115 'Register 4 x 1 MiB = 4 MiB fixed buffers (strictly <= 8 MiB default RLIMIT_MEMLOCK!) so IORING_OP_READ_FIXED (fixed_bufs == 1) succeeds on standard unprivileged Linux hosts!' — `posix_memalign(&slab, 4096, CHUNK)` per slot, zeroed, gathered into `struct iovec iovs[]`, ONE `sys_io_uring_register(ring_fd, IORING_REGISTER_BUFFERS, iovs, SLOTS)`; on success `fixed_bufs_registered = 1`; the generic registration path (`dsv41_iou_register_buffers`, :136-153) refuses a SECOND registration when the fixed set exists and the submit path (`dsv41_iou_prep_read`, :155-185) picks `IORING_OP_READ_FIXED` + `sqe->buf_index` ONLY when `fixed_bufs_registered && buf_idx >= 0 && buf_idx < SLOTS`, else `IORING_OP_READ` with the caller's pointer — the graceful plain-READ fallback is per-REQUEST, never a boot failure. THE LAW: `IORING_OP_READ_FIXED` eliminates per-I/O page pinning (the kernel skips get_user_pages on every submission) but REQUIRES the destination to be a REGISTERED buffer, registration is charged against RLIMIT_MEMLOCK, and the stock limit is 8 MiB — so an unprivileged process that registers its whole arena fails and stays on the pinned path forever. The fix is a SIZING decision, not a flag: keep the registered set SMALL (aligned, zeroed, MiB-class, total strictly under the limit), route the hot reads through it by slot index, and treat a refused registration as a POSTURE (plain READ per request), never an error. RUST SHAPE (tokio-uring/monoio/glommio or raw liburing bindings): a fixed slab pool with page-aligned zeroed slots, one register call at ring build, a per-request branch on (registered, slot-in-range) — the same shape the source spells in C. REGIME: high-IOPS file/stream readers on Linux where per-I/O pinning is the measured cost (model-weight streaming, log tailing, chunked uploads). ANTI-REGIMES: macOS/Windows (no io_uring); GiB-class working sets that genuinely need the whole arena resident (raise RLIMIT_MEMLOCK deliberately instead — that is an operator act, not a library default); a workload whose reads are one-shot into scattered buffers (registration buys nothing without slot reuse). io_uring FAMILY: member 2 of the family — `sq-overflow-lane-drains-before-next-submit` (entries_136) owns the SQ-overflow/drain axis, cited never merged; the coverage pool records tokio-uring, monoio, glommio as future distill leads (coverage never inflates the grade). DEDUP (re-run at authoring HEAD e3f5172f, 3+ vocabularies): grep 'IORING_REGISTER_BUFFERS|READ_FIXED|fixed_buf|io_uring' over all domains' rule_id/name lines → entries_136 only (the overflow law — different axis); the sec hits (entries_15/11) name io_uring buffers only as RETENTION-surface examples, not registration sizing; grep 'memlock|pinned pages' → zero owners. UPSTREAM: PRESENT at the pin (their landed sizing) — decision content, never a PR. FIXTURE: corpus/fixtures/b610_perf_fixtures.rs f610_r2 (decision-content fixture, NO timing claim: the sizing law — a 4 MiB aligned set registers under the modeled 8 MiB limit, a GiB arena refuses and DEMOTES to the plain path with the workload still running; the per-request fallback branch; the second-registration refusal). Batch 610 / Plan 594 / Research 600.".to_string()),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}
