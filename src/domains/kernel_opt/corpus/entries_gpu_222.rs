//! Entries slice — Batch 598 (2026-12-23): the `Anemll/anemll-forge`
//! `qwen4-35B` mining batch, `kernel_opt` half (Plan 592 / Research 598 —
//! verdict YES B− corpus, Claude gate session `cabddffb` r1 AGREE with
//! conditions, all folded). THREE rules — two fixture-bearing, one
//! illustrative:
//!
//! - `va-boundary-guard-band-buffer-placement` (memory access) — the
//!   2 GiB GPU-VA guard band, the crossing test, and the bounded
//!   hold-and-realloc loop.
//! - `threadgroup-scratch-phase-reuse-war-race` (compute) — the
//!   interphase scratch-WAR class; the split-scratch spelling preferred
//!   over the barrier arm.
//! - `indirect-dispatch-gate-stops-draft-chain-device-side` (dispatch)
//!   — the two-stage margin gate zeroing step k+1's indirect table.
//!
//! Source: `Anemll/anemll-forge` @
//! `3a819580db328afd434e47f4c13a9ceea9d0c07e` (branch `qwen4-35B`, MIT;
//! read-only clone `.raw/anemll-forge-q4`, removed at landing). Every
//! quote byte-verified at the pin; every fix-shaped row is PRESENT at
//! the pin — decision content, never an outbound-PR lead. Fixtures:
//! `corpus/fixtures/b598_fixtures.rs` — ORIGINAL models only,
//! standalone-compiled AND executed (debug AND -O, zero warnings). The
//! batch's four kernel faces are count-neutral folds on their owners
//! (B493, `gpu_158` certified prefilter, the fewrow family, the
//! gemv-prologue anti-face) and live in the same commit, not here.
//! Dedup greps re-run at authoring HEAD f53a9633; results recorded
//! in-rule.

use crate::domains::kernel_opt::corpus::KernelRule;

// The corpus entry IS the payload (data, not logic) — the kernel build
// fn convention. The two fixture-bearing rules below compile under the
// G1 pair posture (ref at the crate root, opt inside the glob-importing
// module the harness wraps around it).
#[allow(clippy::too_many_lines)]
pub fn entries() -> Vec<KernelRule> {
    vec![
        // ── R1 — the 2 GiB GPU-VA guard band + the bounded relocation loop ──
        KernelRule {
            rule_id: "va-boundary-guard-band-buffer-placement".to_string(),
            gpu_concept: "MECHANISM (the 2 GiB GPU-VA guard-band buffer placement; category A — memory access): on Apple7-class GPUs an MPSMatrixMultiplication whose input/output MTLBuffer CROSSES or NEARS a 2 GiB GPU virtual-address boundary silently corrupts (NaNs) — the vendor driver accepts the placement and mis-executes it, the silent-wrong class with no error to catch. The law: every buffer bound for the matmul path is PLACED through a predicate before use, and the predicate's refusals trigger RE-ALLOCATION, not a check-and-continue. FOUR content halves, each load-bearing: (a) SCOPE — buffers len == 0 are vacuous and buffers len >= 512 MiB are OUT OF SCOPE, DISCLOSED unguarded (the source's own first line: 'if (len == 0 || len >= (512ULL << 20)) return false;' — the guard does not pretend to cover multi-hundred-MiB spans, and a caller must not read its silence as a clean bill); (b) the CROSSING test '(a0 >> 31) != (a1 >> 31)' — the span straddles a boundary (the shift reads the boundary REGION index, so every 2 GiB boundary in the VA space is covered, not just the first); (c) the GUARD BAND — '// Keep a 32 MiB guard band around every 2 GiB GPU VA boundary (Apple7 MPSMatrixMultiplication bug).' with kGuard = 32 MiB: masked offsets lo = a0 & 0x7fffffff, hi = a1 & 0x7fffffff, refuse when '(lo < kGuard) || (hi > (0x80000000ULL - kGuard))' — BOTH edges, because the bug is boundary-proximity, not crossing alone; (d) the REMEDY — the non-iOS arm ('#if !TARGET_OS_IPHONE') retries new allocations while the predicate refuses, HOLDING each rejected buffer in a scoped vector (a held address stays live until scope end, so the allocator cannot hand the same bad VA back and the loop cannot spin on it), CAPPED at 16 tries — best-effort placement: the post-cap buffer returns as allocated (the source does not fail-closed after the cap; the residual risk is the allocator handing sixteen consecutive bad spans, accepted). iOS keeps the predicate classification-only (no relocation loop — a different memory posture, disclosed by the ifdef). REGIME: Metal engines allocating matmul-consumed buffers on Apple7+ where multi-GiB VA spaces are reachable (resident-MoE engines, long-context KV). ANTI-REGIMES: buffers whose every consumer is our own kernels (no vendor matmul path — no VA hazard to guard); spans >= 512 MiB (out of scope — the predicate declines; do not widen the mask to pretend coverage); iOS builds (classification without the relocation arm); int32-offset slicing hazards (a DIFFERENT 2 GiB class — the arithmetic cast, not the VA placement). KINSHIP (do not double-count): 'ane-int8-matmul-shape-silent-wrong-gate' (ane corpus) is the silent-wrong family kin — THAT gate refuses what the driver accepts-but-mishandles at SHAPE; THIS is the PLACEMENT twin — refuse-and-relocate what the driver accepts-but-corrupts at VA layout; compose both directions (one engine can need both gates on different buffers). The corpus's other VA-adjacent rows — packed-address residency (gpu_134), mailbox-epoch VA recycling (gpu_148), packed-key argmax/topk '0x8000000' vocabulary (gpu_20) per plan 592 T1 — own different VA concerns, read and dismissed as non-owners. DEDUP (literal greps at authoring HEAD f53a9633, 3+ vocab variants): 'va.boundary|va-boundary|gpuAddress|guard.band|0x8000000' over kernel_opt corpus → 6 raw hits, ALL unrelated classes on read (residency declaration, mailbox epoch, packed-key selection, a provenance lock, a tests.rs fixture string) — zero owners of the VA-placement guard class; 'silent.wrong|silent nan' → the ane kin above only. NotBenchable-by-platform: correctness at vendor-driver VA layout — no validator host expresses the Apple7 matmul VA hazard; the fixture is a placement-refusal G1 (a pure classifier + the bounded-retry machine), never a latency bar; bench_spec: None. Suggestion-only. SOURCE: Anemll/anemll-forge @ 3a819580db328afd434e47f4c13a9ceea9d0c07e (branch qwen4-35B, MIT) — research/qwen4/m6_ane/q4_metal4_full.inc.mm:2576-2585 (m4_va_near_2gb: the 512 MiB scope line :2577, the kGuard 32 MiB constant + the Apple7 comment :2578-2579, the crossing test :2582, the masks + the refusal :2583-2585) + :2587-2600 (m4_alloc_metal_buf_no2g: the !TARGET_OS_IPHONE arm :2589, the held vector :2591 + the 16-try cap :2592-2597) + the second alloc site :4324-4334 (the mmap-purgeable path rides the same predicate + cap). UPSTREAM: present at the pin (their own v0.2.4 fix) — decision content, never a PR. Fixture: corpus/fixtures/b598_fixtures.rs f598_r1 (the placement-refusal battery: the six classifier arms incl. the out-of-scope passthrough, relocation off a crossing slot with the held pin, the 16-try cap). Ref shape: the naive allocate-then-use path (crossing and guard-band spans accepted silently) with its own tests proving the defect is detectable; opt shape: the predicate + hold-and-realloc machine, tests self-reading. Batch 598 / Plan 592 / Research 598.".to_string(),
            ref_shape: r#"// ref_shape: allocation takes whatever the allocator hands back and
// binds it straight into the matmul — nobody asks where the span
// landed in the GPU VA space. A buffer crossing (or sitting inside
// the guard band of) a 2 GiB boundary is accepted silently: the
// vendor driver corrupts the matmul (NaNs) and no error exists to
// catch. The model below pins the PLACEMENT, not the corruption: the
// tests prove the naive path accepts spans the guard law refuses.

#[derive(Debug)]
struct NaiveAlloc {
    next: u64,
    stride: u64,
}

impl NaiveAlloc {
    fn alloc(&mut self, _len: usize) -> u64 {
        let a = self.next;
        self.next += 4096 + self.stride;
        a
    }
}

/// the whole story: allocate, use. Two lines, zero questions.
fn naive_place(alloc: &mut NaiveAlloc, len: usize) -> u64 {
    alloc.alloc(len)
}

const VA_BOUNDARY: u64 = 1 << 31;

#[test]
fn naive_accepts_a_boundary_crossing_span() {
    let mut alloc = NaiveAlloc { next: VA_BOUNDARY - 1024, stride: 0 };
    let placed = naive_place(&mut alloc, 4096);
    assert_eq!(placed, VA_BOUNDARY - 1024);
    assert_ne!(
        placed >> 31,
        (placed + 4095) >> 31,
        "the span really crosses"
    );
}

#[test]
fn naive_accepts_a_guard_band_span_too() {
    // ends ~1 MiB below the boundary: inside any sane 32 MiB band, and
    // still handed straight to the compute path
    let mut alloc = NaiveAlloc { next: VA_BOUNDARY - (1 << 20), stride: 0 };
    let placed = naive_place(&mut alloc, 4096);
    assert_eq!(placed, VA_BOUNDARY - (1 << 20));
    let hi = (placed + 4095) & 0x7fff_ffff;
    assert!(hi > VA_BOUNDARY - (32 << 20), "within the 32 MiB band");
}
"#.to_string(),
            opt_pattern: r#"// opt_pattern: the same allocation guarded. The placement predicate
// classifies the span BEFORE use; the relocation loop HOLDs each
// rejected address so the allocator cannot hand it back; the retry is
// capped. Spans at or above 512 MiB are OUT of the guard's scope —
// the predicate declines to judge them (the disclosed scope limit,
// never a clean bill). Original Rust model of the in-source law; no
// GPU, no driver — the placement arithmetic is exact.

const VA_BOUNDARY: u64 = 1 << 31; // 0x80000000
const K_GUARD: u64 = 32 << 20; // the 32 MiB guard band
const GUARD_SCOPE_MAX: u64 = 512 << 20; // spans >= 512 MiB: disclosed unguarded
const MAX_RELOCATE_TRIES: usize = 16;

/// the placement predicate: true when the span crosses or guards onto
/// a 2 GiB VA boundary — such a buffer must not reach the matmul.
fn span_near_2gb(a0: u64, len: usize) -> bool {
    if len == 0 || (len as u64) >= GUARD_SCOPE_MAX {
        return false; // len 0 vacuous; big spans OUT of scope (disclosed)
    }
    let a1 = a0 + (len as u64) - 1;
    if (a0 >> 31) != (a1 >> 31) {
        return true; // the span straddles a boundary
    }
    let lo = a0 & 0x7fff_ffff;
    let hi = a1 & 0x7fff_ffff;
    (lo < K_GUARD) || (hi > (VA_BOUNDARY - K_GUARD))
}

/// an allocation source the guard can drive: hand out addresses, and
/// HOLD the rejected ones (a held address stays live until scope end,
/// so the source can never re-hand it — the pin that makes the retry
/// productive instead of a spin).
trait VaSource {
    fn alloc(&mut self) -> u64;
    fn hold(&mut self, addr: u64);
}

/// a cycling pool: freed addresses come back — exactly the allocator
/// behavior the pin defends against.
struct PoolAlloc {
    slots: [u64; 3],
    turn: usize,
    held: Vec<u64>,
    fresh: u64,
}

impl VaSource for PoolAlloc {
    fn alloc(&mut self) -> u64 {
        for _ in 0..self.slots.len() {
            let a = self.slots[self.turn];
            self.turn = (self.turn + 1) % self.slots.len();
            if !self.held.contains(&a) {
                return a;
            }
        }
        let fresh = self.fresh; // every slot held: fall through to a new region
        self.fresh += 4096;
        fresh
    }

    fn hold(&mut self, addr: u64) {
        self.held.push(addr);
    }
}

/// an endless walker: fresh addresses forever, all inside the hi band
/// (the exhaustion arm's source).
struct WalkAlloc {
    next: u64,
    held: Vec<u64>,
}

impl VaSource for WalkAlloc {
    fn alloc(&mut self) -> u64 {
        let a = self.next;
        self.next += 4096;
        a
    }

    fn hold(&mut self, addr: u64) {
        self.held.push(addr);
    }
}

#[derive(Debug, PartialEq, Eq)]
struct GaveUp {
    tries: usize,
}

/// the guarded allocator: retry while the predicate refuses, pin each
/// rejection, cap the loop — the bounded-retry shape of the source.
fn relocating_alloc(len: usize, src: &mut impl VaSource) -> Result<u64, GaveUp> {
    let mut tries = 0usize;
    while tries < MAX_RELOCATE_TRIES {
        let a = src.alloc();
        if !span_near_2gb(a, len) {
            return Ok(a);
        }
        src.hold(a); // pin until scope end
        tries += 1;
    }
    Err(GaveUp { tries })
}

#[test]
fn the_classifier_refuses_crossing_and_band_spans() {
    // crossing: the span straddles the 2 GiB boundary
    assert!(span_near_2gb(VA_BOUNDARY - 1024, 4096), "crossing refused");
    // a SECOND boundary: the shift reads the region index, so every
    // 2 GiB boundary in the VA space is covered, not just the first
    assert!(
        span_near_2gb(0x1_FFFF_FC00, 0x800),
        "second boundary refused"
    );
    // the hi band: ends inside the 32 MiB below the boundary, no crossing
    assert!(span_near_2gb(0x7F00_0000, 0x00FF_FFF0), "hi band refused");
    // the lo band: starts inside the 32 MiB above the region start
    assert!(span_near_2gb(0x0010_0000, 4096), "lo band refused");
    // a clean mid-region span passes
    assert!(!span_near_2gb(0x1000_0000, 4096), "clean span accepted");
    // len == 0: vacuous
    assert!(!span_near_2gb(0x1000_0000, 0), "len 0 vacuous");
}

#[test]
fn out_of_scope_spans_are_disclosed_unguarded_not_vouched() {
    // a 600 MiB span crossing the boundary: the predicate returns
    // FALSE — the guard's own scope limit (>= 512 MiB unguarded), NOT
    // a clean bill. Reading this false as safety is exactly the defect
    // the scope line exists to prevent.
    assert!(!span_near_2gb(VA_BOUNDARY - (1 << 20), 600 << 20));
    assert_eq!((VA_BOUNDARY - (1 << 20)) >> 31, 0, "starts below");
    assert_eq!(VA_BOUNDARY >> 31, 1, "the region above");
}

#[test]
fn held_pinning_relocates_off_a_crossing_slot() {
    let crossing = VA_BOUNDARY - 1024;
    let clean = VA_BOUNDARY + (32 << 20); // masked lo 0x02000000: outside the band
    let mut pool = PoolAlloc {
        slots: [crossing, clean, VA_BOUNDARY + (48 << 20)],
        turn: 0,
        held: Vec::new(),
        fresh: 0xF000_0000,
    };
    let placed = relocating_alloc(4096, &mut pool).expect("relocates");
    assert_eq!(placed, clean, "landed on the clean slot");
    assert_eq!(pool.held, vec![crossing], "the rejected buffer is pinned");
    // while the scope holds the pin, the pool never re-hands it
    for _ in 0..8 {
        assert_ne!(pool.alloc(), crossing, "held addresses are skipped");
    }
}

#[test]
fn the_retry_cap_bounds_the_relocation_loop() {
    // every address this source hands out walks the hi band: the
    // predicate refuses forever, the cap stops the loop
    let mut walk = WalkAlloc {
        next: 0x7E00_0000,
        held: Vec::new(),
    };
    let out = relocating_alloc(4096, &mut walk);
    assert_eq!(out, Err(GaveUp { tries: MAX_RELOCATE_TRIES }));
    assert_eq!(walk.held.len(), MAX_RELOCATE_TRIES, "every try pinned");
}
"#.to_string(),
        },
        // ── R3 — the interphase scratch-WAR race ──
        KernelRule {
            rule_id: "threadgroup-scratch-phase-reuse-war-race".to_string(),
            gpu_concept: "MECHANISM (threadgroup scratch reused across internal phases is a WAR race, not a tuning bug; category B — compute/ordering): a threadgroup/workgroup scratch array that phase 1 writes and a LATER phase of the same kernel body reads — with no barrier between the last phase-1 write and the first phase-2 read — is unordered in BOTH directions: RAW (the fold reads slots whose writers have not all landed) and WAR (a later phase's writes overwrite slots an earlier fold has not yet read). Metal runs threadgroups/lanes out of order, so the SAME binary answers DIFFERENTLY run to run — the defect manifests as decode NON-DETERMINISM (run-to-run logit drift), never a crash, and no single-run value test can catch it: each run computes a valid-looking forward. THE FIX has two spellings and the SPLIT is preferred: (a) SPLIT THE SCRATCH — one array per phase ('threadgroup float sh_tmp[4][32];' for the KV-mem fold phase, 'threadgroup float sh_out[4][32];' for the output phase — the source's own fixed form, two 128 B arrays at [4][32] f32) so the phases cannot alias at all: every interleaving the scheduler can exercise reads only the owning phase's plane, BY CONSTRUCTION, no barrier needed between the phases' arrays, zero measured speed cost; (b) the INTERPHASE BARRIER — one threadgroup_barrier between the last write sweep and the first read of a REUSED array (what the argmax kernel's second phase carries around its 'sh[tid] = r_up;' overwrite). Prefer the split where both fit: bytes are cheaper than a sync point, and the split also deletes the ordering ARGUMENT (the barrier spelling still needs the comment-discipline the back-edge twin teaches). THE DETERMINISM ARGUMENT IS THE TEETH: the class is proven by an adversarial-scheduling model — a step machine walking an explicit interleaving (the fixture) — never by a value test on one schedule. REGIME: a threadgroup scratch written by one phase and folded/read by another inside one kernel body — GDN recurrence folds (write sweep → cross-ck fold → output phase), argmax trees reused for a second reduction, attention combine stages; the source's shape is 4 ck planes × 32 lanes with the fold reading all four planes per lane. ANTI-REGIMES: each phase already owns its array (the split spelling's end state — nothing to fix); the reuse sits inside ONE phase behind its barrier (RAW covered); single-writer single-reader slots with no cross-lane reads (no shared edge); a HOST-planned scratch pool keyed by phase intervals (the host-side plane — kinship). KINSHIP (adjudicated RULE-STANDS at plan 592 T1, compose both directions): gpu_108 'loop-back-edge-scratch-war-trailing-warp-barrier' is the TWO-REGIME PAIR of the same scratch-WAR instinct — THAT owns the loop BACK-EDGE (iteration i's reads vs iteration i+1's overwrites of the same slots; the trailing barrier as the loop body's last statement), THIS owns the INTERPHASE reuse inside one loop body (phase-A fold vs phase-B writes; the barrier or the split between phases) — a kernel can carry both shapes and needs both orderings; neither subsumes the other. gpu_12 (async-MMA staged-tile overwrite) is a different reuse hazard — staged operands, cite distinct. rust_perf entries_194 'phase-keyed-inclusive-interval-scratch-plan' plans scratch on the HOST by inclusive execution-phase intervals before launch — a different plane (host allocation planning vs device-side phase ordering inside one kernel), compose. The barrier-family neighbors — B541 Lachesis arrive-semantics (fence/scope law above the scratch level), B430 barrier-scope, B558 R3 barrier-uniformity — own fence semantics, not the phase-reuse class. DEDUP (literal greps at authoring HEAD f53a9633, 3+ vocab variants): 'interphase|phase.reuse|sh_tmp|war race|write.after.read' over kernel_opt → the two adjacent readings on record, NEITHER an owner: gpu_112 'per-row-transcendental-hoist-not-per-element' says CROSS-PHASE REUSE for a compute-once VALUE hoist (row_exp_g filled once, consumed later — no ordering content), and gpu_05 'transient-spike-pins-persistent-scratch' owns a HOST-side CAPACITY watermark (a one-shot phase pinning a reused scratch's size — the capacity axis, not the WAR axis); 'write.after.read|back.edge' → gpu_108 only (the adjudicated back-edge pair); the mod.rs Batch-33 note is a dropped HOST-side trainer-scratch candidate — unrelated plane. NotBenchable-by-platform for latency (the win lives in device scheduling), BUT the semantics are host-reproducible, so the rule ships an EXECUTABLE determinism fixture — an adversarial-scheduling repro where the shared-scratch form reads an overwritten slot and the split form answers bit-identically under every interleaving — G1-class, counted (the plan's never-defer law: never a NotBenchable deferral); no wall-time claim; bench_spec: None. Suggestion-only. SOURCE: Anemll/anemll-forge @ 3a819580db328afd434e47f4c13a9ceea9d0c07e (branch qwen4-35B, MIT) — research/qwen4/m6_ane/q4_dense_kernels.metal:5101 (gdn_recur_norm_gate_kernel) + :5137-5138 (the SPLIT scratch: 'threadgroup float sh_tmp[4][32];' + 'threadgroup float sh_out[4][32];' — the fixed form at the pin; the research note's ~4470 pointer corrected to these lines, the 4470 region holds other kernels' device-buffer sh_out params) + :5185-5186 (the sh_tmp write + its barrier) + :5188 (the cross-ck fold read: 'float kv_mem = (sh_tmp[0][lane] + sh_tmp[1][lane] + sh_tmp[2][lane] + sh_tmp[3][lane]) * g_exp;') + :5203-5204 (the sh_out write + its barrier) + :5207 (the output fold read); the second site mtp_step_prep_gpu_kernel :4751 + :4765 (sh[256], sh2[256], shi[256]) + :4838-4839 (the phase-1 reuse write 'sh[tid] = r_up;' + ITS barrier — the v0.2.4 fix the pre-fix build lacked) + the sh[0] margin reads :4809/:4846 after the tree. UPSTREAM: fix sites PRESENT at the pin — decision content, never a PR. Fixture: corpus/fixtures/b598_fixtures.rs f598_r3 (the adversarial-scheduler repro: the fixed order that overwrites slot 1 before the fold reads it corrupts the shared form deterministically (300 vs 246), the split form answers (300, 10) under every one of the 70 interleavings + the canonical schedule; the same-binary-two-schedules-two-answers test carries the nondeterminism signature). Ref shape: the shared-scratch machine with its own tests (correct under the barrier schedule, corrupt under the adversarial one); opt shape: the split machine, tests self-reading. Batch 598 / Plan 592 / Research 598. FACE (Batch 609, count-neutral, the CONV-STATE COMPANION instance — Anemll/anemll-forge @ 2cddd10 branch qwen4-35B, MIT, commit `8e9f0a2`, clone checkout verified HEAD == pin EXACT THIS batch, quotes byte-verified): the split-scratch law at production scale — the fused GDN conv recurrence's companion kernel updates the state CONCURRENTLY with the dependent compute instead of serializing behind it: 'conv_state is read-only here; gdn_conv_update_bak_kernel updates conv_state/conv_bak concurrently with gdn_norm_gate.' (q4_dense_kernels.metal:5296, the comment IS the WAR contract) — the fused read path (gdn_conv_recur_fused_kernel, :5297) evaluates 4-tap conv1d+SiLU IN REGISTERS from qkvz_in against the READ-ONLY state while the bak kernel writes state/bak beside the norm gate; 30 full-GPU barriers + 30 buf_conv_out round-trips removed/cycle, +1.09–1.13% M5U, bit-exact. The same two-surface split (who reads the old phase vs who writes the new) this rule owns, instantiated as state rotation rather than scratch reuse. Batch 609 / Plan 602 / Research 607.".to_string(),
            ref_shape: r#"// ref_shape: ONE threadgroup array backs BOTH phases — the phase-A
// fold reads `scratch` and the phase-B writes overwrite the same
// slots, with NO barrier between the last phase-A write and the
// phase-B traffic. The scheduler may run a phase-B write between two
// phase-A fold reads: the fold reads an overwritten slot, and the
// same binary answers differently run to run. No threads spawn here —
// the interleaving is an explicit schedule, so the corruption is
// deterministic and assertable (the shape a missing interphase
// barrier admits).

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Step {
    WriteA(usize),
    FoldReadA(usize),
    WriteB(usize),
    FoldReadB(usize),
}

const LANES: usize = 4;
const G_EXP: u64 = 3;

fn phase_a_slot(lane: usize) -> u64 {
    10 * (lane as u64 + 1) // 10, 20, 30, 40
}

fn phase_b_slot(lane: usize) -> u64 {
    lane as u64 + 1 // 1, 2, 3, 4
}

const CORRECT_FOLD_A: u64 = (10 + 20 + 30 + 40) * G_EXP;
const CORRECT_FOLD_B: u64 = 1 + 2 + 3 + 4;

struct SharedMachine {
    scratch: [u64; LANES], // one array, two phases — the defect
}

fn run_shared(steps: &[Step]) -> (u64, u64) {
    let mut m = SharedMachine { scratch: [0; LANES] };
    let mut fold_a = 0u64;
    let mut fold_b = 0u64;
    for s in steps {
        match *s {
            Step::WriteA(c) => m.scratch[c] = phase_a_slot(c),
            Step::WriteB(c) => m.scratch[c] = phase_b_slot(c),
            Step::FoldReadA(c) => fold_a = fold_a.wrapping_add(m.scratch[c] * G_EXP),
            Step::FoldReadB(c) => fold_b = fold_b.wrapping_add(m.scratch[c]),
        }
    }
    (fold_a, fold_b)
}

/// the schedule an interphase barrier guarantees: all of phase A
/// (writes then fold), then all of phase B.
fn barrier_schedule() -> Vec<Step> {
    let mut v = Vec::new();
    for c in 0..LANES {
        v.push(Step::WriteA(c));
    }
    for c in 0..LANES {
        v.push(Step::FoldReadA(c));
    }
    for c in 0..LANES {
        v.push(Step::WriteB(c));
    }
    for c in 0..LANES {
        v.push(Step::FoldReadB(c));
    }
    v
}

/// the schedule a MISSING interphase barrier allows: a phase-B write
/// lands BETWEEN the phase-A fold reads — slot 1's overwrite precedes
/// its read (WAR), while slots 2/3 still read their own truth (the
/// corruption is partial, exactly what a lost interleaving produces).
fn adversarial_schedule() -> Vec<Step> {
    let mut v = Vec::new();
    for c in 0..LANES {
        v.push(Step::WriteA(c));
    }
    v.push(Step::FoldReadA(0));
    v.push(Step::WriteB(1));
    v.push(Step::FoldReadA(1));
    v.push(Step::FoldReadA(2));
    v.push(Step::FoldReadA(3));
    v.push(Step::WriteB(0));
    v.push(Step::WriteB(2));
    v.push(Step::WriteB(3));
    for c in 0..LANES {
        v.push(Step::FoldReadB(c));
    }
    v
}

#[test]
fn shared_scratch_answers_correctly_under_the_barrier_schedule() {
    assert_eq!(
        run_shared(&barrier_schedule()),
        (CORRECT_FOLD_A, CORRECT_FOLD_B)
    );
}

#[test]
fn shared_scratch_corrupts_under_the_adversarial_schedule() {
    let (fold_a, fold_b) = run_shared(&adversarial_schedule());
    // slot 1 was overwritten (2) before the fold read it (wanted 20):
    // the corrupted value is DETERMINISTIC under the fixed order
    assert_eq!(fold_a, (10 + 2 + 30 + 40) * G_EXP);
    assert_ne!(fold_a, CORRECT_FOLD_A, "the overwritten-slot read fires");
    assert_eq!(fold_b, CORRECT_FOLD_B, "phase B still folds its own truth");
}

#[test]
fn the_same_binary_two_schedules_two_answers() {
    // the nondeterminism signature: identical code, the schedule alone
    // decides the answer — a value test on ONE schedule cannot catch
    // the class.
    assert_ne!(
        run_shared(&barrier_schedule()).0,
        run_shared(&adversarial_schedule()).0
    );
}
"#.to_string(),
            opt_pattern: r#"// opt_pattern: the split — each phase owns its array (the tmp plane
// for the fold phase, the out plane for the output phase, the source's
// sh_tmp / sh_out shape): phase-B writes CANNOT touch phase-A data,
// so every interleaving the scheduler can exercise answers
// identically. No barrier needed between the phases' own arrays. The
// fixture sweeps ALL interleavings of the ordered phase-A fold reads
// with the ordered phase-B writes and asserts bit-identical results
// on every one.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Step {
    WriteA(usize),
    FoldReadA(usize),
    WriteB(usize),
    FoldReadB(usize),
}

const LANES: usize = 4;
const G_EXP: u64 = 3;

fn phase_a_slot(lane: usize) -> u64 {
    10 * (lane as u64 + 1)
}

fn phase_b_slot(lane: usize) -> u64 {
    lane as u64 + 1
}

const CORRECT_FOLD_A: u64 = (10 + 20 + 30 + 40) * G_EXP;
const CORRECT_FOLD_B: u64 = 1 + 2 + 3 + 4;

struct SplitMachine {
    tmp: [u64; LANES], // phase A only (the sh_tmp plane)
    out: [u64; LANES], // phase B only (the sh_out plane)
}

fn run_split(steps: &[Step]) -> (u64, u64) {
    let mut m = SplitMachine { tmp: [0; LANES], out: [0; LANES] };
    let mut fold_a = 0u64;
    let mut fold_b = 0u64;
    for s in steps {
        match *s {
            Step::WriteA(c) => m.tmp[c] = phase_a_slot(c),
            Step::WriteB(c) => m.out[c] = phase_b_slot(c),
            Step::FoldReadA(c) => fold_a = fold_a.wrapping_add(m.tmp[c] * G_EXP),
            Step::FoldReadB(c) => fold_b = fold_b.wrapping_add(m.out[c]),
        }
    }
    (fold_a, fold_b)
}

fn barrier_schedule() -> Vec<Step> {
    let mut v = Vec::new();
    for c in 0..LANES {
        v.push(Step::WriteA(c));
    }
    for c in 0..LANES {
        v.push(Step::FoldReadA(c));
    }
    for c in 0..LANES {
        v.push(Step::WriteB(c));
    }
    for c in 0..LANES {
        v.push(Step::FoldReadB(c));
    }
    v
}

fn adversarial_schedule() -> Vec<Step> {
    let mut v = Vec::new();
    for c in 0..LANES {
        v.push(Step::WriteA(c));
    }
    v.push(Step::WriteB(0));
    v.push(Step::FoldReadA(0));
    v.push(Step::WriteB(1));
    v.push(Step::FoldReadA(1));
    v.push(Step::WriteB(2));
    v.push(Step::FoldReadA(2));
    v.push(Step::WriteB(3));
    v.push(Step::FoldReadA(3));
    for c in 0..LANES {
        v.push(Step::FoldReadB(c));
    }
    v
}

/// stable step identity for position checks (the arms cannot derive
/// Ord on an enum with payloads without ceremony).
fn key(s: &Step) -> u8 {
    match *s {
        Step::WriteA(c) => c as u8,
        Step::FoldReadA(c) => 8 + c as u8,
        Step::WriteB(c) => 16 + c as u8,
        Step::FoldReadB(c) => 24 + c as u8,
    }
}

/// every merge of the ordered phase-A fold reads with the ordered
/// phase-B writes — C(8, 4) = 70 interleavings — each under the
/// canonical A-write prefix and B-fold suffix: the interleaving space
/// the scheduler could walk once the interphase barrier is gone.
fn all_interleavings() -> Vec<Vec<Step>> {
    fn merge(reads: usize, writes: usize, acc: &mut Vec<Step>, out: &mut Vec<Vec<Step>>) {
        if reads == LANES && writes == LANES {
            let mut v = Vec::new();
            for c in 0..LANES {
                v.push(Step::WriteA(c));
            }
            v.extend(acc.iter().copied());
            for c in 0..LANES {
                v.push(Step::FoldReadB(c));
            }
            out.push(v);
            return;
        }
        if reads < LANES {
            acc.push(Step::FoldReadA(reads));
            merge(reads + 1, writes, acc, out);
            acc.pop();
        }
        if writes < LANES {
            acc.push(Step::WriteB(writes));
            merge(reads, writes + 1, acc, out);
            acc.pop();
        }
    }
    let mut acc = Vec::new();
    let mut out = Vec::new();
    merge(0, 0, &mut acc, &mut out);
    out
}

#[test]
fn split_scratch_is_bit_identical_under_every_interleaving() {
    let schedules = all_interleavings();
    assert_eq!(schedules.len(), 70, "C(8,4) interleavings enumerated");
    for s in &schedules {
        assert_eq!(
            run_split(s),
            (CORRECT_FOLD_A, CORRECT_FOLD_B),
            "a schedule diverged — the split leaks"
        );
    }
    // the canonical schedule rides inside the sweep too, but assert it
    // by name: it is the barrier arm's semantics
    assert_eq!(
        run_split(&barrier_schedule()),
        (CORRECT_FOLD_A, CORRECT_FOLD_B)
    );
}

#[test]
fn the_adversarial_schedule_leaves_split_exact() {
    let sch = adversarial_schedule();
    // the schedule really is the hazard shape: a phase-B write lands
    // before the phase-A fold read of the same lane
    let wb1 = sch
        .iter()
        .position(|s| key(s) == key(&Step::WriteB(1)))
        .expect("schedule shape");
    let ra1 = sch
        .iter()
        .position(|s| key(s) == key(&Step::FoldReadA(1)))
        .expect("schedule shape");
    assert!(wb1 < ra1, "the overwrite precedes the read");
    assert_eq!(run_split(&sch), (CORRECT_FOLD_A, CORRECT_FOLD_B));
}
"#.to_string(),
        },
        // ── R5 — the device-side draft-chain gate (illustrative) ──
        KernelRule {
            rule_id: "indirect-dispatch-gate-stops-draft-chain-device-side".to_string(),
            gpu_concept: "MECHANISM (the device-side draft-chain gate; category D — dispatch): a multi-step speculative draft chain encoded as ONE command buffer through INDIRECT dispatch tables — every step's dispatch threadgroup counts recorded into a per-step 'full' table (3 u32 per slot, 64 slots: Q4_GATE_SLOTS * 3, gate_stride = Q4_GATE_SLOTS * 12 bytes) and every dispatch issued through a 'cond' twin the GPU can zero — so a whole draft step is SKIPPED without a CPU round trip ('Wraps a compute encoder so that every dispatch takes its size from a table the GPU can zero: a whole draft step is skipped without a CPU round trip. The sizes the encoded work asks for are recorded in full.' — the encoder wrapper's own comment). After step k's logits land, a 256-thread gate kernel (q4_mtp_gate) reads step k's top-1 margin + token and answers a TWO-STAGE threshold — 'need = (k + 1 >= 3) ? hi_margin : min_margin' (the strict hi bar applies only from draft step 3 on; the chain's head takes the loose bar) — plus the vocabulary bound ('tok < vocab_rows'); on PASS it copies the recorded sizes ('cond[i] = full[i]'), on FAIL it leaves cond zeroed (both tables pre-zeroed per step), and a zeroed indirect dispatch table dispatches ZERO threadgroups — the chain TRUNCATES ITSELF on the GPU. Step 0 always runs (its table copied verbatim before any gate). THE GATE'S OWN DISPATCH RIDES THE SAME GATED TABLE — a failed gate zeroes every downstream step AND gate: the truncation is total, not partial. THE HOST-SIDE TWIN is the contrast carried in the same source: the non-gated posture commits each step separately, WAITS, reads the margin on the CPU ('const float need = (k - 1 >= 3) ? hi_margin : min_margin;') and stops encoding — correct, one round-trip per step; the device gate moves the SAME decision one plane down (decision latency = one tiny kernel, not a GPU→CPU sync per step). KINSHIP (adjudicated in-rule at plan 592 T1 — the compose-never-merge is MANDATORY): gpu_184 'gpu-indirect-multi-token-dispatch-chain' owns the FIXED-CHAIN-LENGTH submission-count pricing (a chain of 1..=32 steps where EVERY chained token executes — how many replays one host submission carries and what the length costs, bubble amortization + the typed cap); THIS owns the DATA-DEPENDENT DEVICE-SIDE truncation (WHICH chained steps run at all — the chain shortens itself at a two-stage margin): fixed-length replay vs gate-adaptive truncation — a serving stack uses both (the fixed chain prices the submission, the gate trims the tail), never merge. gpu_86 'gpu-resident-control-loop-static-icb-replay' owns WHERE the control state lives (the control plane resident on the GPU under a static replay) — compose. gpu_161 specdec-gate family ('specdec-gate-metric-normalized-by-drafts-per-round' + 'specdec-gate-threshold-arch-normalized' + 'specdec-gate-sticky-decline-tail-match-re-enable') owns HOST-side per-request acceptance gates — THE contrast: same two-stage-threshold instinct, one plane down; cite as the plane the gate moved from. gpu_18 'indirect-device-dispatch-tile-map-moe' + gpu_194 'two-phase-pingpong-hiz-disocclusion-rescue' own device-derived indirect dispatch DIMENSIONS (the GPU computes HOW MANY threadgroups run); THIS zeroes WHETHER ANY run — compose. gpu_219 'indirect-encoder-primed-per-pipeline-threadgroup-pair' owns ICB priming (the priming law a gated indirect chain's replay surface must respect) — compose. REGIME: speculative-draft chains on command-buffer APIs with indirect dispatch (Metal), multi-step verify loops whose continuation is decided by a cheap device-readable statistic. ANTI-REGIMES: chains whose stop decision needs host state the device cannot read; a single-step draft (the gate's own dispatch buys nothing); APIs without indirect dispatch (the host-checked twin is the only posture); steps so cheap the gate kernel costs more than they save (the source's own prose-vs-code delta is the honest disclosure — the gate paid on their 248K-vocab MoE model). DEDUP (literal greps at authoring HEAD f53a9633, 3+ vocab variants): 'draft gate|mtp gate' → the gpu_161 HOST-side specdec-gate family only (the contrast kin, not an owner of device-side zeroing); 'indirect' → generic launch-shape and sizing mentions only (gpu_18/gpu_194 the sizing axis, gpu_219 priming, gpu_86 control-plane residency) — no device-side gate owner; 'dispatch table.*zero|zero.*indirect' → zero. NotBenchable-by-platform: Metal indirect dispatch + gated encoders are the substrate and the win is host round-trips eliminated (their M6 numbers — the gated loop prose cycle 24.1 → 23.2 ms, the host early-exit twin draft 9.0 → 5.2 ms — provenance, never bars); the corpus validator prices Rust CPU code, so the shapes below are ILLUSTRATIVE models of the decision + table semantics, never a latency bar; bench_spec: None. Suggestion-only. SOURCE: Anemll/anemll-forge @ 3a819580db328afd434e47f4c13a9ceea9d0c07e (branch qwen4-35B, MIT) — research/qwen4/m6_ane/q4_metal4_full.inc.mm:13764-13769 (the batch entry 'q4h_m4_hybrid_mtp_draft_batch(..., int max_drafts, float min_margin, float hi_margin, ...)' + 'runs all max_drafts steps of blk.40 back-to-back on GPU with ZERO inter-step CPU syncs') + :13887-13888 (the gated posture's arming condition + the counted 'bad' fallback that disables the gate for the session) + :13897-13898 (the per-step gate tables: 'gate_stride = (size_t)Q4_GATE_SLOTS * 12', both tables pre-zeroed) + :13904-13905 (the per-step bind: ge->cond / ge->full / ge->base) + :13916 (the HOST twin's two-stage threshold: 'const float need = (k - 1 >= 3) ? hi_margin : min_margin;') + :14052-14062 (the device gate encode: 'struct { uint32_t k, n, vocab_rows; float need; } g = { (uint32_t)k, Q4_GATE_SLOTS * 3, vocab_rows, (k + 1 >= 3) ? hi_margin : min_margin };' + the pso_mtp_gate dispatch + the step-0 verbatim copy) + :1707-1727 (the Q4GatedEncoder: sizes recorded in full, dispatches issued through cond, the 64-slot cap with the counted bad overflow) + :2118 ('pso_mtp_gate ... // GPU-side stop of the draft loop (Q4H_MTP_GATE)'); q4_dense_kernels.metal:1538-1545 (the kernel: '// Draft step k decides on the GPU whether step k+1 runs: its dispatch sizes are copied from `full` or stay zero.' + 'struct MtpGateArgs { uint k, n, vocab_rows; float need; };' + the one-line body 'if (i < a.n && margins[a.k] >= a.need && (uint)toks[a.k] < a.vocab_rows) cond[i] = full[i];'). UPSTREAM: present at the pin — decision content, never a PR. Refs: illustrative shapes only (the ref arm models the host-checked twin and the run-to-cap chain; the opt arm models the two-stage threshold, the gate predicate, and the copy-or-stay-zero table law). Batch 598 / Plan 592 / Research 598. FACE (Batch 609, count-neutral, the CYCLE-LEVEL GATE EXTENSION + the never-double-verify fallback — Anemll/anemll-forge @ 2cddd10 branch qwen4-35B, MIT, commits `9fa9ee4`/`db1a4c7`/`f8fe9e2`, clone checkout verified HEAD == pin EXACT THIS batch, quotes byte-verified): the same gated-table law ONE CYCLE UP, closing the pre-registered face-only outcome (Plan 602 T1: the T0 read found THIS rule covering the draft-step gate + the counted-bad session disable, so the delta closes faces-only). The v0.2.5 GPU chain (Q4H_GPU_CHAIN=1) extends the gate family from the draft chain to the FULL speculative cycle — verify→accept→rollback‖catchup→draft in ONE CPU wait: (a) the acceptance-count-BUCKETED catchup dispatches — the same cond/full gated tables keyed by a device-readable statistic that is no longer a draft margin but the ACCEPT COUNT: the 3-bucket Gated MTP KV Catchup 'exact sub=1, sub=2, or sub=T-1' (q4_metal4_full.inc.mm:14592 area, the encode_cu_bucket closure over Q4_GATE_SLOTS cond/full slots) — which bucket's dispatches run is decided by how many tokens the verify accepted; (b) the Wave-0 accept kernel (q4_verify_accept_chain_kernel, q4_dense_kernels.metal:10842) computing accept/reject + the DYNAMIC dispatch tables (PleArgs buffer 7 / GdnArgs buffer 8 / QsaFullArgs buffer 9 + the rb/cu/d0 cond pairs) on-device in ~27 µs — the gate kernel and the arg-table writers are the same plane; (c) the never-double-verify fallback — the gate_bad>0 arm (q4_metal4_full.inc.mm:14780-14789) waits the ALREADY-RUN verify ([cb_verify waitUntilCompleted]), consumes its am_out directly (out_tgt_preds[i] = am[i]), and finishes the cycle on CPU (finish_cycle_cpu_fallback()) — the verify is never re-run, the fallback only completes what the gate refused to chain; (d) the rb‖cb_post zero-shared-buffer overlap (~96%). Adjudication: same mechanism family (data-dependent truncation through GPU-zeroed dispatch tables), one cycle up — the law composes, the instance is the face. Batch 609 / Plan 602 / Research 607. FACE (count-neutral, the pure-scheduling second instance, Batch 623 / Plan 616 / Research 620 — permalloy @ 1f2713804, MIT): the draft chain writes the NEXT pass's grids from the kernel itself (zeroed-grid stop: grids[i] = more ? plan[i] : 0, draft_pick.metal:173-185; 'more = worth && !o.last && run >= o.chain' — no margin gate, the stop is the chain's own run-out), the host precomputing every pass's plan grids up front and dispatchFrom-ing GPU-side (model.zig:4683-4690/4717/4736) — beside this rule's threshold-gated form, the ungated scheduling twin. FACE (Batch 626, Plan 613 / Research 617 — the in-kernel EV cost-model predicate, count-neutral, CerebralCoding/refract @ 710fa4f3 Apache-2.0, quotes byte-verified at the pin 2026-12-28): beside THIS rule's device-side gate plumbing (which STOPS a chain and zeroes dead grids), the qwen3.8 MTP gate carries the V2 cost model IN-KERNEL — the keep/stop decision prices the next draft step's expected value directly: next_cum·p_next·cur_total_ms <= (1+acc)·delta_ms (qwen38_gdn.metal:12159-12173, the gated_v2 kernel qwen38_rescore_sort_sample_mtp_gated_v2_f32 at :12004; MtpGateV2Config at src/qwen38/drafter.zig:323) — a concentration-ladder n_eff (0.88→0.38 across steps) × EMA accepted rate × per-step decay feeds p_next, next_verify_delta_ms is the marginal verify latency (+1 draft token), and the gate stops when the marginal expected value of one more draft token goes negative; greedy sampling keeps the V1 threshold gating (min_cum_prob) unchanged. The gate is the same device-side no-host-round-trip law at the POLICY layer: the predicate runs inside the rescore kernel's simd-uniform epilogue and writes ctrl_buf — the host reads nothing per step. Count-neutral. FACE 2 (Batch 626, same plan — the hardware IndirectGate dispatch plumbing, engine #2 of THIS rule's law, count-neutral): the gate side (which dead steps' indirect grids get zeroed) moved INTO the Metal pipeline layer itself — src/metal/pipeline.zig:293-302 ComputeEncoder.setIndirectGate arms a shared u32[4]-slot grid buffer (slots_ptr [*][4]u32, start_slot + max_slots bounds-checked, error.PrivateBufferNotCpuAccessible on a non-CPU-accessible buffer), and the gate kernel zeroes dead steps' grids in one simd-strided pass (qwen38_gdn.metal:12186-12193: device uint4* ind4; start_slot = (step_idx+1)*slots_per_step; ind4[s] = uint4(0u, 0u, 0u, 0u)) — the stopped chain's later steps dispatch ZERO threadgroups through the same indirect args the live steps share, no host round trip, no second buffer. THIS rule's law instantiated on a second engine's plumbing; the u32[4] grid-slot shape is the new fact. Count-neutral.".to_string(),
            ref_shape: r"// ref_shape: the draft chain is host-driven — either re-encoded per
// step behind a GPU wait (one round-trip per step, the margin checked
// on the CPU between steps), or encoded wholesale and run to the cap
// with every step executing no matter what its predecessor's margin
// said. Either way the chain's length is fixed at submission time:
// the host cannot shorten it after encoding, so weak margins pay
// per-step CPU syncs or execute steps the gate would have refused.

struct DraftStep {
    margin: f32,
    tok: u32,
    workgroups: u32,
}

/// the host-checked twin: commit step k, WAIT, read the margin, and
/// only then decide whether step k+1 gets encoded — one CPU sync per
/// step, the two-stage threshold evaluated on the host.
fn run_chain_host_checked(
    steps: &[DraftStep],
    min_margin: f32,
    hi_margin: f32,
    vocab_rows: u32,
) -> usize {
    let mut encoded = 0usize;
    for k in 0..steps.len() {
        if k > 0 {
            let prev = &steps[k - 1];
            let need = if k >= 3 { hi_margin } else { min_margin };
            if prev.margin < need || prev.tok >= vocab_rows {
                break; // the host saw the margin only after the wait
            }
        }
        encoded += 1;
    }
    encoded
}

/// the other extreme: no gate at all — every encoded step executes to
/// the cap, weak margins and all.
fn run_chain_all_steps(steps: &[DraftStep]) -> usize {
    steps.iter().map(|s| s.workgroups).sum::<u32>() as usize
}
".to_string(),
            opt_pattern: r"// opt_pattern: ONE command buffer carries every step as an INDIRECT
// dispatch whose threadgroup counts come from a per-step table the
// GPU can zero. After step k's logits land, the gate kernel reads the
// top-1 margin + token, answers the two-stage threshold, and copies
// the recorded sizes into the live table or leaves it zeroed — a
// zeroed indirect table dispatches ZERO threadgroups, so the chain
// truncates itself on the GPU with no host round-trip. The gate
// kernel's own dispatch rides the same gated table, so a failed gate
// zeroes every downstream step AND gate: the truncation is total.
// Step 0 always runs (its table copied verbatim before any gate).

struct DraftStep {
    margin: f32,
    tok: u32,
    workgroups: u32,
}

struct MtpGateArgs {
    k: u32, // the step whose margin is being judged
    vocab_rows: u32,
    need: f32,
}

/// the two-stage threshold, device-side: the strict hi bar applies
/// only from draft step 3 on; the chain's head takes the loose bar.
fn gate_need(next_step: u32, min_margin: f32, hi_margin: f32) -> f32 {
    if next_step >= 3 {
        hi_margin
    } else {
        min_margin
    }
}

/// the gate kernel's one line: the copy happens only when the margin
/// clears the threshold AND the token is inside the draft vocabulary.
fn gate_pass(margin: f32, tok: u32, args: &MtpGateArgs) -> bool {
    margin >= args.need && tok < args.vocab_rows
}

/// the copy-or-stay-zero table law: `full` holds the recorded sizes,
/// `cond` starts zeroed; only a passing gate copies.
fn apply_gate(full: &[u32; 3], pass: bool, cond: &mut [u32; 3]) {
    if pass {
        *cond = *full;
    }
}

/// the gated chain: steps run only inside the prefix whose gates all
/// passed; everything downstream of the first failed gate — steps and
/// gates alike — stays zeroed. The executed count derives on the
/// device; the model walks the same prefix law.
fn run_chain_device_gated(
    steps: &[DraftStep],
    min_margin: f32,
    hi_margin: f32,
    vocab_rows: u32,
) -> (usize, usize) {
    let mut executed = 0usize;
    let mut zeroed = 0usize;
    let mut alive = true;
    for k in 0..steps.len() {
        if alive {
            executed += 1;
        } else {
            zeroed += 1;
        }
        if k + 1 < steps.len() {
            let s = &steps[k];
            let args = MtpGateArgs {
                k: k as u32,
                vocab_rows,
                need: gate_need(k as u32 + 1, min_margin, hi_margin),
            };
            alive = alive && gate_pass(s.margin, s.tok, &args);
        }
    }
    (executed, zeroed)
}
".to_string(),
        },
    ]
}
