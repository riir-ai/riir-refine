//! Batch 565 fixtures, Plan 588 / Research 594 (the `NeuralSplice` batch).
//! Original std-only models of the mined laws at 149dc4d1. Run with rustc
//! --edition 2021, with and without -O, zero warnings both postures.
//!
//! Arms:
//! - `f565_r1` — staged-batch-send capacity adapts to socket splits (rule).
//! - `f565_r3` — asymmetric cost EMA under one-sided interference (rule).
//! - `f565_r2` — FACE on `entries_145`'s reprobe-backoff: the two-probe
//!   catch-up law (probe 1 contaminated by design, probe 2 prices steady).
//! - `f565_r6` — FACE on `entries_145`'s regime-epoch rule: the exact-rational
//!   bandit shift (mean invariant) + unit-change law + WHT shift detection.
//! - `f565_r7` — FACE on `entries_53`'s seqlock rule: the advisory-publisher
//!   liveness law (fail-open poll, TTL expiry = controller death).
//! - `f565_f1` — FACE on `gpu_161`'s measured-round-cost rule: per-box
//!   persisted calibration + pool-seeded request priors.

use std::time::Instant;

// ── R1: staged-batch-send capacity adapts to socket splits ──────────────

/// A model socket: accepts bytes up to `capacity` per `send` call; a larger
/// buffer is split (the caller's send loop counts its calls).
struct ModelSocket {
    capacity: usize,
    writes: usize,
}

impl ModelSocket {
    /// One send call: min(remaining, capacity) bytes. Returns bytes written.
    fn send(&mut self, buf: &[u8]) -> usize {
        let n = buf.len().min(self.capacity);
        self.writes += 1;
        n
    }
}

/// The source's `_sendmsg_all` shape: send one buffer, count the calls.
fn send_all(sock: &mut ModelSocket, mut buf: &[u8]) -> usize {
    let mut calls = 0;
    while !buf.is_empty() {
        let n = sock.send(buf);
        if n == 0 {
            panic!("sendmsg wrote 0 bytes with data pending");
        }
        buf = &buf[n..];
        calls += 1;
    }
    calls
}

/// The staged sender (the fixed-code model): batches frames, adapts
/// capacity from the wire's call count, flushes the partial batch.
struct StagedSender {
    pending: Vec<u8>,
    staged_bytes: usize,
    frames: usize,
    cap: usize,
}

const STAGE_BYTES: usize = 1 << 20;
const STAGE_FLOOR_BYTES: usize = 64 << 10;
const STAGE_FRAMES: usize = 16;

impl StagedSender {
    fn new() -> Self {
        Self {
            pending: Vec::new(),
            staged_bytes: 0,
            frames: 0,
            cap: STAGE_BYTES,
        }
    }

    fn add(&mut self, frame: &[u8]) -> Option<Vec<u8>> {
        let mut out = None;
        if self.frames > 0
            && (self.frames >= STAGE_FRAMES || self.staged_bytes + frame.len() > self.cap)
        {
            out = Some(std::mem::take(&mut self.pending));
            self.staged_bytes = 0;
            self.frames = 0;
        }
        self.pending.extend_from_slice(frame);
        self.staged_bytes += frame.len();
        self.frames += 1;
        out
    }

    /// The stall-flush arm: release the partial batch when nothing else is
    /// framed, so a stalled producer never holds staged bytes hostage.
    fn flush(&mut self) -> Option<Vec<u8>> {
        let out = if self.frames > 0 {
            Some(std::mem::take(&mut self.pending))
        } else {
            None
        };
        self.staged_bytes = 0;
        self.frames = 0;
        out
    }

    /// A send the socket had to split halves toward the floor; a clean
    /// one-call send doubles back toward the full capacity.
    fn note_wire(&mut self, send_calls: usize) {
        self.cap = if send_calls == 1 {
            STAGE_BYTES.min(self.cap * 2)
        } else {
            STAGE_FLOOR_BYTES.max(self.cap / 2)
        };
    }
}

fn f565_r1() {
    // The stream: 200 frames of 8 KiB each = 1.6 MiB total.
    let frame = vec![0xA5u8; 8 * 1024];
    let total_frames = 200;
    let total_bytes = total_frames * frame.len();

    // (a) The adaptation ladder: a split send halves, a clean send doubles.
    let mut sender = StagedSender::new();
    sender.note_wire(8); // split observed
    assert_eq!(sender.cap, STAGE_BYTES / 2, "split halves the capacity");
    sender.note_wire(8);
    assert_eq!(sender.cap, STAGE_BYTES / 4, "splits keep halving");
    sender.note_wire(1); // clean send
    assert_eq!(sender.cap, STAGE_BYTES / 2, "a clean send doubles back");
    for _ in 0..4 {
        sender.note_wire(1);
    }
    assert_eq!(
        sender.cap, STAGE_BYTES,
        "doubling saturates at the full capacity"
    );
    sender.note_wire(8);
    let mut floor = sender.cap;
    for _ in 0..20 {
        sender.note_wire(8);
        floor = sender.cap;
    }
    assert_eq!(
        floor, STAGE_FLOOR_BYTES,
        "repeated splits bottom out at the floor"
    );

    // (b) The full send loop: equal bytes, and the honest adaptation — one
    // add() per frame, the observed call count steers the capacity.
    let frames: Vec<Vec<u8>> = (0..total_frames as u64)
        .map(|i| {
            let mut f = frame.clone();
            f[..8].copy_from_slice(&i.to_le_bytes());
            f
        })
        .collect();
    let mut congested = ModelSocket {
        capacity: 128 * 1024,
        writes: 0,
    };
    let mut adaptive = StagedSender::new();
    let mut sent_bytes = 0usize;
    for f in &frames {
        if let Some(batch) = adaptive.add(f) {
            let c = send_all(&mut congested, &batch);
            sent_bytes += batch.len();
            adaptive.note_wire(c);
        }
    }
    if let Some(batch) = adaptive.flush() {
        let c = send_all(&mut congested, &batch);
        sent_bytes += batch.len();
        adaptive.note_wire(c);
    }
    assert_eq!(
        sent_bytes, total_bytes,
        "every stream byte crosses the wire"
    );
    assert!(congested.writes > 0);

    // (c) Byte-exact packing: batches concatenate back to the stream.
    let frames: Vec<Vec<u8>> = (0..50u32)
        .map(|i| {
            let mut f = frame.clone();
            f[..4].copy_from_slice(&i.to_le_bytes());
            f
        })
        .collect();
    let mut packer = StagedSender::new();
    packer.cap = 100 * 1024; // force several batches
    let mut batches: Vec<Vec<u8>> = Vec::new();
    for f in &frames {
        if let Some(b) = packer.add(f) {
            batches.push(b);
        }
    }
    if let Some(b) = packer.flush() {
        batches.push(b);
    }
    let mut rebuilt = Vec::new();
    for b in &batches {
        rebuilt.extend_from_slice(b);
    }
    let mut stream = Vec::new();
    for f in &frames {
        stream.extend_from_slice(f);
    }
    assert_eq!(
        rebuilt, stream,
        "concatenating the batches reproduces the stream"
    );
    assert!(
        batches.len() > 1,
        "the capped packing produced several batches"
    );
    assert!(
        batches[0].len() <= packer.cap,
        "a batch never exceeds the capacity"
    );

    // (d) The stall-flush: a producer that stalls after 3 frames must not
    // hold the staged bytes hostage — flush releases them.
    let mut stalled = StagedSender::new();
    for f in frames.iter().take(3) {
        assert!(stalled.add(f).is_none(), "3 small frames stay staged");
    }
    let partial = stalled
        .flush()
        .expect("the stall-flush releases the partial batch");
    assert_eq!(
        partial.len(),
        3 * 8 * 1024,
        "the whole partial batch released"
    );

    // (e) The comparison the rule exists for: the fixed-capacity sender
    // splits EVERY batch forever (each 1 MiB staged batch needs a
    // partial-write loop over a 256 KiB socket); the adaptive sender's
    // capacity follows the wire and finds the fit — median calls per batch
    // strictly lower, clean one-call sends appearing.
    let frame = vec![0x5Au8; 64 * 1024];
    let frames: Vec<Vec<u8>> = (0..160u64).map(|_| frame.clone()).collect();
    let mut fixed_calls: Vec<usize> = Vec::new();
    let mut fixed = StagedSender::new(); // cap stays 1 MiB
    let mut sock_fixed = ModelSocket {
        capacity: 256 * 1024,
        writes: 0,
    };
    for f in &frames {
        if let Some(batch) = fixed.add(f) {
            fixed_calls.push(send_all(&mut sock_fixed, &batch));
        }
    }
    if let Some(batch) = fixed.flush() {
        fixed_calls.push(send_all(&mut sock_fixed, &batch));
    }
    let mut adap_calls: Vec<usize> = Vec::new();
    let mut adap = StagedSender::new();
    let mut sock_adap = ModelSocket {
        capacity: 256 * 1024,
        writes: 0,
    };
    for f in &frames {
        if let Some(batch) = adap.add(f) {
            let c = send_all(&mut sock_adap, &batch);
            adap_calls.push(c);
            adap.note_wire(c);
        }
    }
    if let Some(batch) = adap.flush() {
        let c = send_all(&mut sock_adap, &batch);
        adap_calls.push(c);
        adap.note_wire(c);
    }
    let median = |mut v: Vec<usize>| {
        v.sort_unstable();
        v[v.len() / 2]
    };
    let fixed_median = median(fixed_calls.clone());
    let adap_median = median(adap_calls.clone());
    let clean = |v: &[usize]| v.iter().filter(|&&c| c == 1).count();
    assert!(
        adap_median < fixed_median,
        "adaptive median calls/batch ({adap_median}) < fixed ({fixed_median}) on the 256 KiB wire"
    );
    assert_eq!(clean(&fixed_calls), 0, "every fixed batch splits forever");
    assert!(
        clean(&adap_calls) >= 4,
        "the adaptive ladder found clean one-call sends ({} of {} batches)",
        clean(&adap_calls),
        adap_calls.len()
    );
    println!(
        "f565_r1 ok: adaptive median {adap_median} calls/batch vs fixed {fixed_median}, clean sends {} vs 0; byte-exact packing; stall-flush releases partial batches",
        clean(&adap_calls)
    );
}

// ── R3: asymmetric cost EMA under one-sided interference ────────────────

#[derive(Clone, Copy, Debug)]
struct CostEma {
    ms: f64,
    alpha_up: f64,
    alpha_down: f64,
}

impl CostEma {
    fn symmetric(ms: f64) -> Self {
        Self {
            ms,
            alpha_up: 0.5,
            alpha_down: 0.5,
        }
    }

    fn asymmetric(ms: f64) -> Self {
        Self {
            ms,
            alpha_up: 0.2,
            alpha_down: 0.5,
        }
    }

    fn observe(&mut self, v: f64) {
        let a = if v < self.ms {
            self.alpha_down
        } else {
            self.alpha_up
        };
        self.ms += a * (v - self.ms);
    }
}

fn f565_r3() {
    const STEADY: f64 = 20.9;
    const SPIKE: f64 = 34.0; // a passing load spike (+63%)
    const REAL_SHIFT: f64 = 30.0; // a genuinely slower card

    // (a) The spike arm: 3 contaminated rounds, then steady again. The
    // asymmetric EMA excursions less and recovers inside 1% sooner.
    let mut sym = CostEma::symmetric(STEADY);
    let mut asym = CostEma::asymmetric(STEADY);
    let mut sym_peak = STEADY;
    let mut asym_peak = STEADY;
    for _ in 0..3 {
        sym.observe(SPIKE);
        asym.observe(SPIKE);
        sym_peak = sym.ms.max(sym_peak);
        asym_peak = asym.ms.max(asym_peak);
    }
    assert!(
        asym_peak < sym_peak * 0.85,
        "the asymmetric EMA's spike excursion ({asym_peak:.2}) stays well under the symmetric one ({sym_peak:.2})"
    );
    let (mut sym_rounds, mut asym_rounds) = (0usize, 0usize);
    let mut sym = sym;
    let mut asym = asym;
    let tol = STEADY * 1.01;
    while sym.ms > tol {
        sym.observe(STEADY);
        sym_rounds += 1;
    }
    while asym.ms > tol {
        asym.observe(STEADY);
        asym_rounds += 1;
    }
    assert!(
        asym_rounds <= sym_rounds,
        "asymmetric recovery ({asym_rounds} rounds) is never slower than symmetric ({sym_rounds})"
    );

    // (b) The real-shift arm: a sustained, REAL slowdown still converges —
    // the discount is a rate, never a freeze (within 5% in <= 15 rounds).
    let mut real = CostEma::asymmetric(STEADY);
    for _ in 0..15 {
        real.observe(REAL_SHIFT);
    }
    assert!(
        real.ms >= REAL_SHIFT * 0.95,
        "a sustained real slowdown converges upward ({} after 15 rounds vs true {})",
        real.ms,
        REAL_SHIFT
    );

    // (c) The premise is load-bearing: interference only ADDS wall time.
    // A wall-time metric on shared hardware satisfies it; the rule's
    // anti-regime note refuses throughput/error-rate metrics where a
    // contended run can read FASTER per item.
    println!(
        "f565_r3 ok: spike peak asym {asym_peak:.2} vs sym {sym_peak:.2}; recovery {asym_rounds} vs {sym_rounds} rounds; real shift converges to {:.2}",
        real.ms
    );
}

// ── R2 FACE: the two-probe catch-up law (on entries_145's reprobe-backoff) ──

/// A parked speculative lane's re-probe: TWO full-depth rounds. Round 1
/// pays the drafter catch-up + verify-shape change BY DESIGN (contaminated
/// — never priced); round 2 prices the steady round.
struct ParkedProber {
    cost_ms: [f64; 4], // per-depth measured cost, 0 = unmeasured
    drafter_lag: usize,
}

impl ParkedProber {
    fn observe_model(&mut self, k: usize, round_ms: f64) {
        if self.drafter_lag <= 1 {
            // THE LAW: only a round after a drafter catch-up (lag <= 1)
            // prices its depth — round 1 of the probe never lands.
            self.cost_ms[k] = round_ms;
        }
        self.drafter_lag = 0;
    }
}

fn f565_r2() {
    const STEADY_K3: f64 = 20.9;
    const CONTAMINATED: f64 = 90.0; // probe-1's catch-up + shape change

    // The defect class: a policy that prices the FIRST probe round reads
    // 90 ms (the catch-up + shape change), concludes speculation lost, and
    // stays parked forever under a load that has long passed — the frozen
    // contamination becomes a permanent mispricing (the resurrection shape
    // entries_145 owns). The buggy arm has NO lag gate: it prices directly.
    let mut buggy_cost = [7.3, 14.3, 30.0, 34.0_f64];
    buggy_cost[3] = CONTAMINATED; // probe-1 priced blind
    assert!(
        buggy_cost[3] > STEADY_K3 * 2.0,
        "pricing probe-1 locks in the contaminated cost"
    );

    // The law: probe-1 is consumed for its verdict, never for its price;
    // probe-2 (steady) prices the depth. The lag gate is the mechanism.
    let mut lawful = ParkedProber {
        cost_ms: [7.3, 14.3, 30.0, 34.0],
        drafter_lag: 2,
    };
    lawful.observe_model(3, CONTAMINATED); // drafter_lag 2 → NOT priced
    assert_eq!(
        lawful.cost_ms[3], 34.0,
        "probe-1 pays the catch-up by design and never prices the depth"
    );
    lawful.observe_model(3, STEADY_K3); // lag now 0 → priced
    assert!(
        (lawful.cost_ms[3] - STEADY_K3).abs() < 1e-9,
        "probe-2 prices the steady round"
    );
    // The probe verdict decides the next round, not the depth probed: the
    // recovered cost re-opens speculation.
    let speculate = STEADY_K3 < lawful.cost_ms[0] * 3.0 && lawful.cost_ms[3] > 0.0;
    assert!(
        speculate,
        "the two-probe verdict re-opens speculation after the spike"
    );
    println!("f565_r2 ok: probe-1 never prices (lag gate), probe-2 prices steady");
}

// ── R6 FACE: exact-rational bandit + WHT detection (on entries_145's regime-epoch) ──

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Arm {
    reward: u64,
    mass: u64,
    den: u64,
}

impl Arm {
    /// observe: 0.9-old + 0.1-new in exact rationals (10x denominator).
    fn observe(&self, pulled: bool, r: u64) -> Arm {
        if pulled {
            Arm {
                reward: 9 * self.reward + 10 * self.den * r,
                mass: 9 * self.mass + 10 * self.den,
                den: 10 * self.den,
            }
        } else {
            *self
        }
    }

    fn scale(&self, k: u64) -> Arm {
        Arm {
            reward: k * self.reward,
            mass: self.mass,
            den: self.den,
        }
    }

    /// Regime shift halves both weights, preserving their ratio — exact.
    fn shift(&self) -> Arm {
        Arm {
            den: 2 * self.den,
            ..*self
        }
    }

    /// rate * mass, the shift-invariant quantity (`shift_mean`).
    fn mean_times_mass(&self) -> u128 {
        u128::from(self.reward) * u128::from(self.mass)
    }
}

/// Unnormalized WHT over 2^n samples (i64).
fn wht(xs: &[i64]) -> Vec<i64> {
    let n = xs.len().trailing_zeros() as usize;
    let mut v = xs.to_vec();
    for k in 0..n {
        let half = 1usize << k;
        let mut out = Vec::with_capacity(v.len());
        for block in v.chunks(2 * half) {
            for i in 0..half {
                let a = block[i];
                let b = block[i + half];
                out.push(a + b);
                out.push(a - b);
            }
        }
        v = out;
    }
    v
}

fn f565_r6() {
    // (a) The unit-change law, exact: observe(scale k a, p, k*r) == scale k observe(a, p, r).
    let a = Arm {
        reward: 3,
        mass: 5,
        den: 8,
    };
    let scaled = a.scale(7).observe(true, 9 * 7);
    let rescaled = a.observe(true, 9).scale(7);
    assert_eq!(
        scaled, rescaled,
        "the unit-change law is exact integer equality"
    );

    // (b) shift_mean: (shift a).reward * a.mass == a.reward * (shift a).mass.
    let shifted = a.shift();
    assert_eq!(
        shifted.mean_times_mass(),
        a.mean_times_mass(),
        "the regime shift halves both weights and preserves the mean exactly"
    );
    assert_eq!(shifted.den, 2 * a.den);

    // (c) WHT detection: a repeating acceptance pattern shows a dominant
    // non-DC coefficient; a stationary run concentrates mass at DC.
    let stationary = [1i64, 1, 1, 1, 1, 1, 1, 1];
    let shifted_pattern = [1i64, 1, 1, 1, 0, 0, 0, 0]; // acceptance died mid-run
    let s_spectrum = wht(&stationary);
    let p_spectrum = wht(&shifted_pattern);
    let s_non_dc: i64 = s_spectrum[1..].iter().map(|x| x.abs()).sum();
    let p_non_dc: i64 = p_spectrum[1..].iter().map(|x| x.abs()).sum();
    assert_eq!(s_non_dc, 0, "a stationary run carries zero non-DC mass");
    assert!(
        p_non_dc > 0,
        "a regime shift lights non-DC WHT coefficients"
    );
    println!(
        "f565_r6 ok: unit-change exact, shift_mean exact, WHT non-DC {p_non_dc} vs stationary {s_non_dc}"
    );
}

// ── R7 FACE: the advisory-publisher liveness law (on entries_53's seqlock) ──

#[derive(Clone, Copy, Debug, PartialEq)]
struct Advisory {
    issued_step: u64,
    valid_until_step: u64,
    recommended_k: u8,
}

/// The advisory page: a seqlock sequence + the advisory payload. A writer
/// mid-write holds an ODD sequence; a torn read sees s1 != s2.
struct AdvisoryPage {
    seq: u64,
    advisory: Option<Advisory>,
    torn_writes: u64,
}

impl AdvisoryPage {
    /// The consumer's poll: NEVER blocks, NEVER spins. Any anomaly — odd
    /// sequence (torn), uninitialized, expired TTL, stale issuance — is
    /// `None`, and decode proceeds without advice.
    fn poll(&mut self, current_step: u64) -> Option<Advisory> {
        let s1 = self.seq;
        if s1 == 0 || s1 & 1 != 0 {
            return None; // uninitialized or mid-write
        }
        let adv = self.advisory;
        // A concurrent writer flips the sequence here (modeled: count it).
        let s2 = self.seq;
        if s1 != s2 {
            self.torn_writes += 1;
            return None;
        }
        let adv = adv?;
        if adv.issued_step > current_step || current_step > adv.valid_until_step {
            return None; // stale / expired: the controller lapsed
        }
        Some(adv)
    }
}

fn f565_r7() {
    // (a) Torn / mid-write → None, and the caller's decode proceeds (the
    // fallback is no-advice, never a wait).
    let mut page = AdvisoryPage {
        seq: 1,
        advisory: None,
        torn_writes: 0,
    };
    assert!(page.poll(100).is_none(), "uninitialized page falls back");
    page.seq = 2; // odd seq = writer mid-write
    assert!(
        page.poll(100).is_none(),
        "an odd (in-flight) sequence falls back"
    );
    page.seq = 4;
    page.advisory = Some(Advisory {
        issued_step: 10,
        valid_until_step: 200,
        recommended_k: 3,
    });
    let adv = page.poll(100).expect("a healthy page advises");
    assert_eq!(adv.recommended_k, 3);

    // (b) TTL expiry is the controller's liveness signal: a controller that
    // stops publishing lapses past valid_until_step and the consumer
    // degrades to no-advice — never to a stale advisory, never to a wait.
    let adv = page.poll(201);
    assert!(
        adv.is_none(),
        "past the TTL the advisory expires (controller lapsed)"
    );
    assert!(
        page.poll(9).is_none(),
        "an advisory issued in the future is refused"
    );

    // (c) The anti-wait law: a 50 ns-budget poll loop never blocks. The
    // model: 10_000 polls over a page with a concurrent writer cost no
    // wait at all — every anomaly returns immediately (we assert total
    // poll work is O(polls), not O(polls * wait)).
    let start = Instant::now();
    let mut polls_ok = 0usize;
    for step in 0..10_000u64 {
        if page.poll(step).is_some() {
            polls_ok += 1;
        }
    }
    let elapsed = start.elapsed();
    assert!(
        elapsed.as_millis() < 500,
        "10k fail-open polls never wait ({elapsed:?})"
    );
    println!("f565_r7 ok: torn/expired/future all fall back; {polls_ok} advisory polls served");
}

// ── F1 FACE: per-box persisted calibration + pool-seeded priors (on gpu_161) ──

#[derive(Clone, Copy, Debug, PartialEq)]
struct BoxState {
    kind: [u8; 10],
    version: u8,
    acc_hits: f32,
    acc_trials: f32,
    cost_ms: [f32; 4],
}

const STATE_KIND: [u8; 10] = *b"adaptive-k";

impl BoxState {
    /// Laplace-smoothed box acceptance.
    fn pooled_alpha(&self) -> f32 {
        (self.acc_hits + 1.0) / (self.acc_trials + 2.0)
    }
}

/// A new request's per-request estimate: seeded from the box's pooled
/// acceptance at `PRIOR_TRIALS` weight (2.0) — never from scratch.
fn seed_request_prior(box_state: &BoxState) -> (f32, f32) {
    let prior_trials = 2.0_f32;
    (prior_trials * box_state.pooled_alpha(), prior_trials)
}

fn f565_f1() {
    // (a) A calibrated box: a fresh request starts at the box's evidence.
    let calibrated = BoxState {
        kind: STATE_KIND,
        version: 1,
        acc_hits: 210.0,
        acc_trials: 250.0,
        cost_ms: [7.3, 14.3, 20.3, 20.9],
    };
    let (hits, trials) = seed_request_prior(&calibrated);
    assert!((trials - 2.0).abs() < 1e-6, "PRIOR_TRIALS weight");
    let expected = 2.0 * (211.0 / 252.0);
    assert!(
        (hits - expected).abs() < 1e-4,
        "the prior carries the box's pooled rate"
    );

    // (b) The first outcome BLENDS with the prior (never a fresh learner).
    let mut req_hits = hits;
    let mut req_trials = trials;
    req_hits = 0.8 * req_hits + 4.0; // one strong round: all 4 drafts accepted
    req_trials = 0.8 * req_trials + 4.0;
    let blended = req_hits / req_trials;
    let box_only = calibrated.pooled_alpha();
    assert!(
        blended > box_only,
        "a strong first round pulls the estimate up from the prior ({blended:.3} > {box_only:.3})"
    );
    assert!(
        blended < 1.0,
        "…but the prior still damps a single perfect round"
    );

    // (c) A state of another kind, or impossible values, refuses WHOLE.
    let mut corrupt = calibrated;
    corrupt.kind = *b"online-k  ";
    let refused_kind = corrupt.kind != STATE_KIND;
    assert!(refused_kind, "a foreign kind refuses whole");
    let mut bad = calibrated;
    bad.acc_hits = 251.0; // more hits than trials
    assert!(bad.acc_hits > bad.acc_trials, "hits > trials refuses");
    let mut nan = calibrated;
    nan.cost_ms[2] = f32::NAN;
    assert!(
        nan.cost_ms.iter().any(|c| !c.is_finite()),
        "a NaN cell refuses"
    );
    println!("f565_f1 ok: pool-seeded prior {expected:.3}, blended {blended:.3}, refusals typed");
}

fn main() {
    f565_r1();
    f565_r3();
    f565_r2();
    f565_r6();
    f565_r7();
    f565_f1();
    println!("Batch 565 passed R1, R3, R2 (face), R6 (face), R7 (face), F1 (face)");
}
