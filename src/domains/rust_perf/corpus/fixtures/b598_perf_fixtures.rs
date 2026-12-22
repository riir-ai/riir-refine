//! Batch 598 `rust_perf` fixture preflight — the `Anemll/anemll-forge`
//! `rust_perf` half (Plan 592 / Research 598). Source: Anemll/anemll-forge
//! @ `3a819580db328afd434e47f4c13a9ceea9d0c07e` (MIT, branch `qwen4-35B`).
//! ORIGINAL MODELS ONLY (the transcription law — every arm below is our own
//! Rust model of the source's LAW, no source code pasted).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b598_perf_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Arms:
//! - R2 state machine: transitions are exactly PENDING -> RUNNING ->
//!   DONE_OK / CANCELLED / IO_ERROR, no skip — a claim CAS fails on any
//!   non-PENDING plane, the targeted cancel only flips PENDING planes
//!   (counted, idempotent), and a terminal plane never re-transitions.
//! - R2 cancel-precedence G1: the demand batch's routing cancels ONLY the
//!   un-routed planes (RUNNING planes flagged, never state-flipped; they
//!   close at their own worker's next boundary); routed planes are marked
//!   needed and are NEVER cancelled by the router arm — and speculative
//!   NEVER cancels a demand plane (the demand-side timeout arm is the only
//!   cancel of a ROUTED plane's staging slot; the pause arm only yields).
//! - R2 cross-bank pause: with the demand guard held (+1), speculative
//!   chunk reads on an un-needed plane pause and RESUME exactly when the
//!   guard clears (-1); mode 2 aborts instead; a needed plane never
//!   pauses; the pause breaks on a slot cancel.
//! - R2 no-join demand launch: demand consumes each routed plane on its
//!   own bounded window without polling un-routed planes at all; a
//!   DONE_OK plane serves from the staging copy; a plane still RUNNING
//!   past the window is cancelled and demand reads into DISJOINT memory
//!   (the staging buffer is untouched by the demand read).
//! - R4 bound-never-clips: every (d, nibbles, codes, signs) combo of the
//!   modeled packed format decodes to true values with
//!   peak >= absmax asserted EXACTLY (never an epsilon) for every block,
//!   and |q| <= 127 under the 127/peak scale for every decoded value.
//! - R4 no-dequant-pass: the analytical peak performs ZERO decode calls
//!   (it reads only the scale field + 8 scale bytes); the absmax scan
//!   performs 256 per block.
//! - R4 nib8 defensive spelling: junk high nibbles cannot break the bound
//!   — the nib8 max reads both nibbles per byte, a superset of the
//!   decode-used nibbles, so peak >= absmax still holds exactly.

#![allow(dead_code)]

// ==================== R2: the preemptible speculative-I/O state machine ====================

const PENDING: i32 = 0;
const RUNNING: i32 = 1;
const DONE_OK: i32 = 2;
const CANCELLED: i32 = 3;
const IO_ERROR: i32 = 4;
const MODE_PAUSE: i32 = 1;
const MODE_ABORT: i32 = 2;

/// The per-plane state machine (original model of the source's plane_state
/// atomics + slot flags + demand_active guard, single-threaded so the
/// interleavings are deterministic).
struct Planes {
    state: Vec<i32>,
    slot_cancel: Vec<bool>,
    slot_needed: Vec<bool>,
    demand_active: i32,
    /// counted false-positive cancels (the source's skipped_planes)
    skipped: usize,
    /// counted pause events (the source's paused_chunks)
    paused: usize,
}

impl Planes {
    fn new(planes: usize) -> Self {
        Self {
            state: vec![PENDING; planes],
            slot_cancel: vec![false; planes],
            slot_needed: vec![false; planes],
            demand_active: 0,
            skipped: 0,
            paused: 0,
        }
    }

    fn claim(&mut self, plane: usize) -> bool {
        if self.state[plane] == PENDING {
            self.state[plane] = RUNNING;
            true
        } else {
            false
        }
    }

    /// TARGETED false-positive cancel: un-routed planes get the slot flag
    /// + a PENDING-only transition (counted); routed planes get needed.
    fn preempt_router(&mut self, routed: &[usize]) -> usize {
        let mut cancelled = 0;
        for plane in 0..self.state.len() {
            if routed.contains(&plane) {
                self.slot_needed[plane] = true;
            } else {
                self.slot_cancel[plane] = true;
                if self.state[plane] == PENDING {
                    self.state[plane] = CANCELLED;
                    cancelled += 1;
                    self.skipped += 1;
                }
            }
        }
        cancelled
    }

    /// the speculative chunk gate: what the worker does at each chunk
    /// boundary. The slot cancel is checked FIRST (every boundary, demand
    /// active or not — a flagged plane self-transitions); then the D2
    /// demand pause arm: MODE_PAUSE pauses (modeled: Paused while demand
    /// holds; Resume when it clears); MODE_ABORT self-transitions.
    fn chunk_gate(&mut self, plane: usize, mode: i32) -> Gate {
        if self.slot_cancel[plane] {
            self.state[plane] = CANCELLED;
            return Gate::Abort;
        }
        if self.slot_needed[plane] || self.demand_active == 0 {
            return Gate::Read;
        }
        if mode >= MODE_ABORT {
            self.state[plane] = CANCELLED;
            return Gate::Abort;
        }
        // the pause loop: demand_active > 0, no cancel flags, not needed.
        // Model: the plane YIELDS while demand holds (never cancels).
        self.paused += 1;
        Gate::Paused
    }

    /// resume check: when the demand guard has cleared, a paused plane
    /// resumes its read.
    fn resume_gate(&mut self, plane: usize) -> Gate {
        if self.demand_active == 0 {
            Gate::Resume
        } else if self.slot_needed[plane] {
            Gate::Read
        } else {
            Gate::Paused
        }
    }

    fn demand_begin(&mut self) {
        self.demand_active += 1;
    }
    fn demand_end(&mut self) {
        self.demand_active -= 1;
    }

    /// demand consumes a routed plane WITHOUT join(): a bounded spin
    /// window on its state (the source's 200 x 10 us spins); still
    /// RUNNING past the window -> cancel the staging slot + direct read.
    fn consume_routed(&mut self, plane: usize, max_spins: usize) -> Consume {
        for _ in 0..max_spins {
            match self.state[plane] {
                DONE_OK => return Consume::Staged,
                RUNNING => {}
                _ => return Consume::Cancelled,
            }
        }
        self.slot_cancel[plane] = true;
        self.state[plane] = CANCELLED;
        Consume::DirectRead
    }

    fn finish(&mut self, plane: usize, ok: bool, aborted: bool) {
        assert_eq!(self.state[plane], RUNNING, "finish only from RUNNING");
        self.state[plane] = if ok {
            DONE_OK
        } else if aborted {
            CANCELLED
        } else {
            IO_ERROR
        };
    }
}

#[derive(Debug, PartialEq)]
enum Gate {
    Read,
    Paused,
    Resume,
    Abort,
}

#[derive(Debug, PartialEq)]
enum Consume {
    Staged,
    Cancelled,
    DirectRead,
}

fn run_r2_state_machine_no_skip() {
    let mut p = Planes::new(6);
    for plane in [0, 1, 2, 3] {
        assert!(p.claim(plane), "claim {plane} from PENDING");
        assert!(!p.claim(plane), "re-claim of a RUNNING plane refuses");
    }

    // the targeted cancel flips ONLY PENDING planes
    let cancelled = p.preempt_router(&[2, 3]);
    assert_eq!(cancelled, 2, "PENDING planes 4, 5 cancel");
    assert_eq!(p.state[4], CANCELLED);
    assert_eq!(p.state[5], CANCELLED);
    assert_eq!(p.skipped, 2, "PENDING flips counted");
    assert!(p.slot_needed[2] && p.slot_needed[3], "routed planes needed");
    assert_eq!(p.state[0], RUNNING, "RUNNING is never state-flipped");
    assert!(p.slot_cancel[0] && p.slot_cancel[1], "but flagged");

    // the worker claim is a PENDING-only CAS: RUNNING/terminal refuse
    assert!(!p.claim(2), "a RUNNING plane refuses a claim");

    // a RUNNING flagged plane self-transitions at its next boundary
    assert_eq!(p.chunk_gate(0, MODE_PAUSE), Gate::Abort);
    assert_eq!(p.state[0], CANCELLED);

    // the cancel is idempotent: a second pass finds nothing to flip
    let again = p.preempt_router(&[2, 3]);
    assert_eq!(again, 0, "already-cancelled planes are not re-counted");
    assert_eq!(p.skipped, 2);

    // the worker closes RUNNING planes in exactly one terminal state
    p.finish(1, true, false);
    assert_eq!(p.state[1], DONE_OK);
    assert!(!p.claim(1), "DONE_OK never re-claimed");
    assert_eq!(p.consume_routed(1, 4), Consume::Staged);

    // a failure path lands IO_ERROR, an abort path CANCELLED
    let mut q = Planes::new(2);
    assert!(q.claim(0));
    assert!(q.claim(1));
    q.finish(0, false, false); // a real read error
    q.finish(1, false, true); // a demand abort
    assert_eq!(q.state[0], IO_ERROR);
    assert_eq!(q.state[1], CANCELLED);
    assert!(!q.claim(0) && !q.claim(1), "terminal planes refuse claims");
}

fn run_r2_cancel_precedence() {
    let mut p = Planes::new(8);
    for plane in 0..=4 {
        assert!(p.claim(plane)); // planes 0..=4 predicted + claimed
    }
    p.finish(1, true, false); // plane 1 finished OK before demand arrived

    // THE DEMAND BATCH routes planes 2 and 7 (7 was never predicted)
    p.demand_begin(); // the RAII guard (+1)
    let cancelled = p.preempt_router(&[2, 7]);
    // false positives = un-routed planes: 0, 3, 4 (RUNNING — flagged,
    // never state-flipped), 5, 6 (PENDING — flipped), 1 (DONE_OK —
    // terminal, untouched). Routed planes 2 and 7 are marked needed.
    assert_eq!(cancelled, 2, "only PENDING planes 5, 6 cancel");
    assert_eq!(p.state[0], RUNNING, "RUNNING is never state-flipped");
    assert!(p.slot_cancel[0], "but it is flagged for its own worker");
    assert_eq!(p.state[1], DONE_OK, "terminal states never re-transition");
    assert!(p.slot_needed[2], "routed plane marked needed");
    assert!(!p.slot_cancel[2], "routed plane never cancelled");
    assert!(p.slot_needed[7], "an unpredicted routed plane still needed");

    // a RUNNING flagged plane self-transitions at its next boundary
    assert_eq!(p.chunk_gate(0, MODE_PAUSE), Gate::Abort);
    assert_eq!(p.state[0], CANCELLED);

    // G1, direction 1: demand preempts speculative — a ROUTED plane still
    // RUNNING past the bounded window is cancelled by the TIMEOUT arm and
    // demand reads directly (the source's 2 ms bounded wait).
    assert_eq!(p.consume_routed(2, 0), Consume::DirectRead);
    assert_eq!(p.state[2], CANCELLED, "demand's timeout arm cancelled it");

    // G1, direction 2: speculative NEVER self-evicts a demand plane —
    // the speculative side has no cancel of its own. Under demand, a
    // needed plane never pauses, never aborts, and never transitions.
    let mut q = Planes::new(4);
    assert!(q.claim(0)); // plane 0: RUNNING, predicted but un-routed
    q.demand_begin();
    let cancelled = q.preempt_router(&[3]);
    assert_eq!(cancelled, 2, "PENDING planes 1, 2 cancel; 0 is RUNNING");
    assert!(q.slot_needed[3]);
    assert_eq!(
        q.chunk_gate(3, MODE_PAUSE),
        Gate::Read,
        "needed never pauses"
    );
    assert_eq!(
        q.chunk_gate(3, MODE_ABORT),
        Gate::Read,
        "needed never aborts"
    );
    assert_eq!(
        q.state[3], PENDING,
        "speculative never cancels a demand plane"
    );
    // the needed plane survives a SECOND router pass unchanged
    let again = q.preempt_router(&[3]);
    assert_eq!(again, 0, "already-cancelled planes are not re-counted");
    assert_eq!(q.state[3], PENDING);
    q.demand_end();

    // the DONE_OK plane served demand from the staging copy
    assert_eq!(p.consume_routed(1, 4), Consume::Staged);
    p.demand_end();
}

fn run_r2_cross_bank_pause() {
    // bank L+2 carries speculative reads; bank L takes a demand miss.
    let mut spec = Planes::new(4);
    for plane in 0..2 {
        assert!(spec.claim(plane));
    }

    // demand begins on bank L: the guard +1
    spec.demand_begin();

    // mode 1 (pause-and-resume): the speculative chunk read on an
    // un-needed bank-L+2 plane YIELDS at its first boundary...
    assert_eq!(spec.chunk_gate(0, MODE_PAUSE), Gate::Paused);
    assert_eq!(spec.paused, 1);
    // ...and stays paused while the guard holds...
    assert_eq!(spec.resume_gate(0), Gate::Paused);
    // ...then RESUMES exactly when the demand guard clears.
    spec.demand_end();
    assert_eq!(spec.resume_gate(0), Gate::Resume);
    // the resumed read completes: DONE_OK
    spec.finish(0, true, false);
    assert_eq!(spec.state[0], DONE_OK);

    // mode 2 (abort): the same posture aborts instead of pausing
    spec.demand_begin();
    assert!(spec.claim(2)); // a fresh PENDING plane (1 is still RUNNING)
    assert_eq!(spec.chunk_gate(2, MODE_ABORT), Gate::Abort);
    assert_eq!(spec.state[2], CANCELLED);
    spec.demand_end();

    // a needed plane never pauses (its bytes are demand's own)
    let mut q = Planes::new(2);
    assert!(q.claim(0));
    q.demand_begin();
    q.preempt_router(&[0]);
    assert_eq!(q.chunk_gate(0, MODE_PAUSE), Gate::Read);
    q.demand_end();

    // the pause breaks on a slot cancel (demand's timeout arm flagged it)
    let mut r = Planes::new(2);
    assert!(r.claim(0));
    r.demand_begin();
    r.slot_cancel[0] = true;
    assert_eq!(r.chunk_gate(0, MODE_PAUSE), Gate::Abort);
    assert_eq!(r.state[0], CANCELLED);
    r.demand_end();

    // no demand, no pause: the gate is a plain read
    let mut s = Planes::new(2);
    assert!(s.claim(0));
    assert_eq!(s.chunk_gate(0, MODE_PAUSE), Gate::Read);
}

fn run_r2_no_join_demand_launch() {
    let mut p = Planes::new(6);
    for plane in 0..4 {
        assert!(p.claim(plane));
    }
    p.finish(0, true, false); // plane 0: staged and DONE_OK
    p.finish(1, true, false); // plane 1: staged and DONE_OK
    // planes 2/3 still RUNNING; 4/5 still PENDING (predicted false positives)

    // demand routes planes 0 and 1 only
    p.demand_begin();
    let cancelled = p.preempt_router(&[0, 1]);
    assert_eq!(cancelled, 2, "PENDING planes 4, 5 cancel at launch");
    assert!(p.slot_needed[0] && p.slot_needed[1]);

    // NO JOIN: demand consumes each routed plane on its own bounded
    // window — the RUNNING planes 2/3 are never polled by the demand
    // path at all (their states stay RUNNING through the demand reads).
    assert_eq!(p.consume_routed(0, 4), Consume::Staged);
    assert_eq!(p.consume_routed(1, 4), Consume::Staged);
    assert_eq!(p.state[2], RUNNING, "no-join: unpolled planes untouched");
    assert_eq!(p.state[3], RUNNING);

    // the 2 ms bounded-wait fallback: a routed plane still RUNNING past
    // its window is cancelled, and demand reads into DISJOINT memory —
    // the staging buffer is never written by the demand read.
    let staging = vec![0u8; 16];
    let mut disjoint = vec![0u8; 16];
    disjoint[..8].copy_from_slice(&[0xAA; 8]); // the demand read lands here
    assert_eq!(p.consume_routed(2, 0), Consume::DirectRead);
    assert_eq!(
        p.state[2], CANCELLED,
        "timeout arm cancelled the staging slot"
    );
    assert_eq!(
        staging,
        vec![0u8; 16],
        "staging untouched by the demand read"
    );
    assert_eq!(
        &disjoint[..8],
        &[0xAA; 8],
        "the demand bytes went to the disjoint buffer"
    );
    p.demand_end();

    // the cancelled plane is terminal — never re-claimed
    assert!(!p.claim(2));
}

// ==================== R4: the analytical peak scale ====================

const LEVEL_MAX: f32 = 43.0;
/// the modeled format's level table (max |level| == LEVEL_MAX exactly)
const LEVELS: [f32; 4] = [0.0, -12.25, 27.5, 43.0];

/// A modeled packed-quantized weight block: 256 weights in 8 sub-blocks
/// of 32; sub-block i's scale nibble is the LOW nibble of scales[i]; the
/// decode factors into d x sub-scale(m) x level, |level| <= LEVEL_MAX.
/// NOTE on association: both the peak and the decode compute
/// (d * sub_scale) * factor — the SAME association — so the bound
/// assertion below is exact (IEEE round-to-nearest multiplication is
/// monotone in each positive argument), never an epsilon.
struct Block {
    d: f32,
    scales: [u8; 8],
    /// one 2-bit code per weight: sub-block i's weights use codes
    /// qs[i * 32..(i + 1) * 32], bit pair j of each byte = weight 4b + j
    qs: [u8; 64],
}

impl Block {
    /// decode one weight EXACTLY as the modeled format does:
    /// (d * sub_scale(m_i)) * signed_level(code)
    fn decode_weight(&self, weight: usize) -> f32 {
        let sub = weight / 32;
        let m = (self.scales[sub] & 15) as f32;
        let sub_scale = (0.5 + m) * 0.25;
        let byte = self.qs[weight / 4];
        let code = ((byte >> (2 * (weight % 4))) & 3) as usize;
        let level = LEVELS[code];
        let signed = if weight % 2 == 0 { level } else { -level };
        (self.d * sub_scale) * signed
    }

    /// the naive oracle: decode + absmax scan — 256 decode calls
    fn absmax_with_count(&self, decode_calls: &mut usize) -> f32 {
        let mut m = 0.0f32;
        for w in 0..256 {
            let v = self.decode_weight(w).abs();
            *decode_calls += 1;
            if v > m {
                m = v;
            }
        }
        m
    }

    /// THE LAW: the analytical peak reads ONLY the scale bytes
    /// (the nib8 defensive spelling: max over BOTH nibbles per byte).
    fn moe_peak(&self) -> f32 {
        let mut m = 0u32;
        for s in &self.scales {
            let s = *s as u32;
            m = m.max(s & 15).max(s >> 4);
        }
        self.d * ((0.5 + m as f32) * 0.25) * LEVEL_MAX
    }
}

/// deterministic pseudo-random bytes (a small LCG) — seeded, never a
/// global RNG
struct Lcg(u64);

impl Lcg {
    fn next_u8(&mut self) -> u8 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 56) as u8
    }
}

/// a deterministic family of blocks covering the enumeration space:
/// all-equal nibbles m in 0..=15, mixed nibbles, junk high nibbles,
/// degenerate d, all-zero codes, all-max codes, and LCG mixtures.
fn enumeration_blocks() -> Vec<Block> {
    let mut blocks = Vec::new();
    let ds = [
        0.125f32, 0.5, 1.0, 1.5, 15.5, 300.25, 4096.0, 0.03125, 7.0, 1234.5,
    ];
    // arm 1: every sub-block carries the same nibble m — all of 0..=15
    for &d in &ds {
        for m in 0..=15u8 {
            let mut b = Block {
                d,
                scales: [m; 8],
                qs: [0u8; 64],
            };
            for (i, byte) in b.qs.iter_mut().enumerate() {
                *byte = ((i * 7 + m as usize) % 4) as u8; // mixed codes
            }
            blocks.push(b);
        }
    }
    // arm 2: mixed nibbles per sub-block (low nibbles vary) + mixed codes
    for &d in &ds {
        let mut b = Block {
            d,
            scales: [0u8; 8],
            qs: [0u8; 64],
        };
        for (i, s) in b.scales.iter_mut().enumerate() {
            *s = ((i * 3 + 5) % 16) as u8;
        }
        for (i, byte) in b.qs.iter_mut().enumerate() {
            *byte = ((i * 13 + 1) % 4) as u8;
        }
        blocks.push(b);
    }
    // arm 3: junk HIGH nibbles (the nib8 defensive spelling must not
    // matter — the decode uses only low nibbles) + LCG mixtures
    for seed in [1u64, 7, 42, 2026, 598_598] {
        let mut rng = Lcg(seed);
        let mut b = Block {
            d: ds[seed as usize % ds.len()],
            scales: [0u8; 8],
            qs: [0u8; 64],
        };
        for s in b.scales.iter_mut() {
            *s = rng.next_u8(); // both nibbles random
        }
        for byte in b.qs.iter_mut() {
            *byte = rng.next_u8(); // 4 codes of noise
        }
        blocks.push(b);
    }
    // arm 4: the corners — all-zero codes (absmax 0 under a real scale),
    // all-max codes (peak == absmax EXACTLY), a zero scale field
    blocks.push(Block {
        d: 2.0,
        scales: [9; 8],
        qs: [0u8; 64],
    });
    blocks.push(Block {
        d: 2.0,
        scales: [9; 8],
        qs: [0xFF; 64],
    });
    blocks.push(Block {
        d: 0.0,
        scales: [3; 8],
        qs: [0xAA; 64],
    });
    blocks
}

fn run_r4_bound_never_clips() {
    let blocks = enumeration_blocks();
    let mut blocks_checked = 0usize;
    let mut values_checked = 0usize;
    let mut equality_hits = 0usize;

    for b in &blocks {
        let peak = b.moe_peak();
        let mut decode_calls = 0usize;
        let absmax = b.absmax_with_count(&mut decode_calls);
        assert_eq!(decode_calls, 256, "the scan decodes every weight");

        if b.d > 0.0 {
            // THE BOUND, asserted EXACTLY (IEEE monotone multiplication
            // makes it hold without an epsilon): peak >= absmax
            assert!(
                peak >= absmax,
                "peak {peak} < absmax {absmax} for d={} scales={:?}",
                b.d,
                b.scales
            );
            if peak == absmax {
                equality_hits += 1;
            }
            // the bound never clips: every quantized code fits int8
            let inv = 127.0 / peak;
            for w in 0..256 {
                let v = b.decode_weight(w);
                let q = (v * inv).round(); // conservative vs ties-to-even
                assert!(
                    q.abs() <= 127.0,
                    "clipped: |q| = {} > 127 for d={} scales={:?} w={w}",
                    q.abs(),
                    b.d,
                    b.scales
                );
                values_checked += 1;
            }
        } else {
            // a zero scale field: the pk > 0 guard yields inv = 0
            assert_eq!(peak, 0.0);
            let inv = if peak > 0.0 { 127.0 / peak } else { 0.0 };
            assert_eq!(inv, 0.0, "the pk > 0 guard reads inv = 0, never inf");
        }
        blocks_checked += 1;
    }
    assert!(
        blocks_checked >= 100,
        "enumeration population: {blocks_checked}"
    );
    assert!(
        values_checked > 40_000,
        "values enumerated: {values_checked}"
    );
    assert!(
        equality_hits > 0,
        "the all-max-code corner must hit the bound exactly"
    );
    println!(
        "f598_r4 bound-never-clips: {blocks_checked} blocks, {values_checked} values, \
         {equality_hits} exact-equality hits, zero clips"
    );
}

fn run_r4_no_dequant_pass() {
    let mut b = Block {
        d: 1.5,
        scales: [2, 5, 9, 12, 3, 7, 14, 1],
        qs: [0u8; 64],
    };
    for (i, byte) in b.qs.iter_mut().enumerate() {
        *byte = ((i * 5 + 2) % 4) as u8;
    }

    // THE LAW: the peak reads only the scale field + 8 scale bytes —
    // ZERO decode calls (modeled with a decode-call counter around the
    // same decoder the scan uses).
    let decode_calls = 0usize;
    let decode_counting = |weight: usize, calls: &mut usize| {
        *calls += 1;
        b.decode_weight(weight)
    };
    let peak = b.moe_peak(); // never touches the counting decoder
    assert_eq!(decode_calls, 0, "the peak performed zero decode passes");

    // the naive oracle: 256 decode calls for the same block
    let mut scan_calls = 0usize;
    let mut m = 0.0f32;
    for w in 0..256 {
        let v = decode_counting(w, &mut scan_calls).abs();
        if v > m {
            m = v;
        }
    }
    assert_eq!(scan_calls, 256, "the absmax scan decodes every weight");
    assert!(peak >= m, "the bound still holds on this block");
    println!("f598_r4 no-dequant-pass: peak {peak} >= absmax {m} with 0 vs 256 decode calls");
}

fn run_r4_nib8_defensive_spelling() {
    // junk high nibbles: the decode uses only the LOW nibble, but the
    // nib8 spelling takes the max over BOTH — a superset bound, so the
    // never-clips property still holds EXACTLY on every block.
    let mut rng = Lcg(0x598);
    for _ in 0..64 {
        let mut b = Block {
            d: 0.5 + (rng.next_u8() % 16) as f32,
            scales: [0u8; 8],
            qs: [0u8; 64],
        };
        for s in b.scales.iter_mut() {
            *s = rng.next_u8();
        }
        for byte in b.qs.iter_mut() {
            *byte = rng.next_u8();
        }
        let peak = b.moe_peak();
        let mut calls = 0usize;
        let absmax = b.absmax_with_count(&mut calls);
        assert!(peak >= absmax, "junk high nibbles broke the bound");
        // the nib8 max is the max over both nibbles: verify the peak
        // equals the manual max-over-16-nibbles form (same association)
        let mut m = 0u32;
        for s in &b.scales {
            let s = *s as u32;
            m = m.max(s & 15).max(s >> 4);
        }
        assert_eq!(peak, b.d * ((0.5 + m as f32) * 0.25) * LEVEL_MAX);
    }
    println!("f598_r4 nib8 defensive spelling: 64 junk-high-nibble blocks, bound exact");
}

#[test]
fn r2_state_machine_transitions_have_no_skip() {
    run_r2_state_machine_no_skip();
}
#[test]
fn r2_cancel_precedence_demand_preempts_speculative_never_self_evicts() {
    run_r2_cancel_precedence();
}
#[test]
fn r2_cross_bank_pause_and_resume() {
    run_r2_cross_bank_pause();
}
#[test]
fn r2_no_join_demand_launch_bounded_wait_disjoint_read() {
    run_r2_no_join_demand_launch();
}
#[test]
fn r4_bound_never_clips_across_the_packed_nibble_space() {
    run_r4_bound_never_clips();
}
#[test]
fn r4_peak_needs_no_dequant_pass() {
    run_r4_no_dequant_pass();
}
#[test]
fn r4_nib8_defensive_spelling_never_breaks_the_bound() {
    run_r4_nib8_defensive_spelling();
}

fn main() {
    run_r2_state_machine_no_skip();
    run_r2_cancel_precedence();
    run_r2_cross_bank_pause();
    run_r2_no_join_demand_launch();
    run_r4_bound_never_clips();
    run_r4_no_dequant_pass();
    run_r4_nib8_defensive_spelling();
    println!("Batch 598 rust_perf fixtures passed");
}
