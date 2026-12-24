//! Entries slice — Batch 565 (2026-12-21): the `joshuaswarren/neuralsplice`
//! mining batch (Plan 588 / Research 594 verdict YES B− corpus, gate session
//! `bfb63af5` r1 REVISE → r2 AGREE). TWO `rust_perf` rules + TWO count-neutral
//! faces folded on owners in the same commit:
//!
//! - `staged-batch-send-capacity-adapts-to-socket-split` (io) — THE LEAD,
//!   decision content: a wire sender batches frames into one contiguous
//!   staged buffer per send; a send the socket had to split halves the
//!   staged batch's byte capacity toward a floor, a clean one-call send
//!   doubles it back; the partial batch flushes when the producer stalls.
//! - `asymmetric-cost-ema-one-sided-interference-evidence` (measurement
//!   honesty) — the cleanest new atom: cost EMA updates ASYMMETRICALLY
//!   because interference only ever adds wall time.
//!
//! Faces (count-neutral, same commit):
//! - on `silent-measurement-expiry-reprobe-backoff` (`entries_145`) — the
//!   TWO-PROBE CATCH-UP law: the first re-probe round pays the drafter
//!   catch-up + verify-shape change BY DESIGN and never prices the depth;
//!   only the second round prices steady state.
//! - on `regime-epoch-invalidates-learned-prices` (`entries_145`) — the
//!   exact-rational bandit state (integer reward/mass/common denominator)
//!   whose regime-shift halving is exact by construction + the WHT butterfly
//!   as the DETECTION trigger beside the owner's epoch-ADVANCE mechanism.
//! - on `seqlock-copy-read-unlatched` (`entries_53`) — the advisory-publisher
//!   LIVENESS law: decode never waits on the controller; stale/torn/expired
//!   reads fall back to no-advice.
//! - on `measured-round-cost-spec-controller` (`entries_gpu_161`, kernel) —
//!   per-box persisted calibration + pool-seeded request priors.
//!
//! Source: `joshuaswarren/neuralsplice` @
//! `149dc4d12baaf737a668f14c3f8d82ac52e8380a` (Apache-2.0, v1.0.0). Every
//! quote byte-verified at the pin (`.raw/neuralsplice` re-clone this session,
//! HEAD == pin EXACT; removed at the landing commit). Fixtures:
//! `corpus/fixtures/b565_perf_fixtures.rs` — ORIGINAL models only, standalone
//! debug AND -O.
use crate::domains::rust_perf::PerfRule;

/// Data table, not logic - grows with distillation batches.
#[allow(clippy::too_many_lines)]
pub(super) fn entries() -> Vec<PerfRule> {
    vec![
        // ── io: staged-batch-send capacity adapts to socket splits ──────
        // One send call per batch instead of one per frame, and the batch's
        // byte capacity follows the wire's drain rate: a split send halves
        // toward the floor, a clean send doubles back.
        PerfRule {
            rule_id: "staged-batch-send-capacity-adapts-to-socket-split".to_string(),
            name: "a wire sender that batches frames into one contiguous staged buffer per send call must ADAPT the batch's byte capacity to the socket's observed drain rate — a send the socket had to split (its buffer filled; the send loop needed more than one call) halves the staged capacity toward a fixed floor, a clean one-call send doubles it back toward the full capacity, and the partial batch flushes whenever no further frame arrives so a stalled producer never holds staged bytes hostage; the packing stays order-exact (concatenating the batches reproduces the stream's bytes)".to_string(),
            category: "io".to_string(),
            buggy_code: r#"// THE DEFECT: the sender stages frames into one contiguous buffer
// per batch, but the batch's byte capacity is a FIXED constant. On a
// congested wire every staged batch exceeds the socket buffer, so every
// send splits — the fixed capacity now costs a partial-write loop per
// batch forever, and the fixed size keeps stalling the sender's ring
// while the wire drains at a fraction of the capacity. Shrinking or
// growing the capacity is never tried: the split count is observed (the
// send loop counts its calls) and thrown away.
#![allow(dead_code)]

const STAGE_BYTES: usize = 1 << 20;
const STAGE_FRAMES: usize = 16;

pub struct StagedSenderBuggy {
    pending: Vec<u8>,
    staged_bytes: usize,
    frames: usize,
}

impl StagedSenderBuggy {
    pub fn new() -> Self {
        Self { pending: Vec::new(), staged_bytes: 0, frames: 0 }
    }

    /// Add one frame's bytes; flush a full batch if any.
    pub fn add(&mut self, frame: &[u8]) -> Option<Vec<u8>> {
        let mut out = None;
        if self.frames >= STAGE_FRAMES
            || self.staged_bytes + frame.len() > STAGE_BYTES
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

    /// The wire's own observation: how many send calls the last batch took.
    /// 1 is a clean send; more is a split. Discarded — capacity never moves.
    pub fn note_wire(&mut self, _send_calls: usize) {}
}
"#.to_string(),
            fixed_code: r#"// THE LAW: the wire's drain rate is OBSERVED (the send-call count per
// batch: 1 = clean, >1 = the socket split it) and fed back into the
// staging capacity — a split halves toward the floor, a clean send
// doubles back toward the full capacity. The partial batch flushes when
// nothing else is framed, so a stalled producer never holds staged
// bytes hostage. The packing is a pure grouping: batches in order,
// concatenation reproduces the stream byte-exactly.
#![allow(dead_code)]

const STAGE_BYTES: usize = 1 << 20;
const STAGE_FLOOR_BYTES: usize = 64 << 10;
const STAGE_FRAMES: usize = 16;

pub struct StagedSender {
    pending: Vec<u8>,
    staged_bytes: usize,
    frames: usize,
    /// The shared capacity cell (the wire thread adapts it; the packer reads).
    cap: usize,
}

impl StagedSender {
    pub fn new() -> Self {
        Self { pending: Vec::new(), staged_bytes: 0, frames: 0, cap: STAGE_BYTES }
    }

    pub fn add(&mut self, frame: &[u8]) -> Option<Vec<u8>> {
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

    /// The partial batch, if any — called whenever no further frame is
    /// framed so the wire never sits idle holding staged bytes.
    pub fn flush(&mut self) -> Option<Vec<u8>> {
        let out = if self.frames > 0 { Some(std::mem::take(&mut self.pending)) } else { None };
        self.staged_bytes = 0;
        self.frames = 0;
        out
    }

    /// Adapt capacity from the wire's observation: a send the socket had
    /// to split halves toward the floor; a clean one-call send doubles
    /// back toward the full capacity.
    pub fn note_wire(&mut self, send_calls: usize) {
        self.cap = if send_calls == 1 {
            (STAGE_BYTES).min(self.cap * 2)
        } else {
            STAGE_FLOOR_BYTES.max(self.cap / 2)
        };
    }
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain — the PRE-REGISTERED validator question was: can `rust_perf_bench` host a MODEL-SOCKET send-call-count axis (batches sent per fixed byte stream under a capacity-limited sink)? It cannot: the validator prices ns/iter + alloc counts on plain CPU work, and the deciding metric here is SEND-CALL COUNT on a congested wire (the B458 two-metric validator-fallback precedent — the fixture is the executed evidence). SOURCE: joshuaswarren/neuralsplice @ 149dc4d12 (Apache-2.0) xkv-bridge/xkv/transport.py, the module doc verbatim (lines 6-8): 'The sender stages finished frames into one contiguous buffer per batch before the write, so a steady stream costs one send call per batch instead of one per frame, and the batch's byte capacity follows the wire's drain rate.' The adapter, verbatim (lines 45-49): 'Adaptive backpressure: a send the socket had to split (its buffer filled) halves the staged batch's bytes toward the floor; a clean one-call send grows them back toward the full capacity.' — `min(STAGE_BYTES, cap * 2) if calls == 1 else max(STAGE_FLOOR_BYTES, cap // 2)`; STAGE_BYTES 1<<20, STAGE_FLOOR_BYTES 64<<10, STAGE_FRAMES 16. The call counter (lines 317-327): '_sendmsg_all … returns the send calls used (1 is a clean send)' counting sendmsg partial writes. The stall-flush (line 155): 'nothing else framed; don't hold the wire idle' — 'a partial batch is flushed whenever no further frame is framed, so a stalled producer never holds staged bytes hostage' (lines 118-120). THE SUPPORTING MACHINERY rides the same design (decision context, not separate rules): a CRC thread pool beside the socket (zlib/socket release the GIL, so the sender CRCs later frames while earlier ones are on the wire; CRC_THREADS 4), seq-ordered gather (the verifier's pending deque pops results in ARRIVAL ORDER so 'the first mismatch reported is the earliest corrupt frame'), and bounded rings (framed ring 2×CRC_THREADS, staged ring 4). DEDUP (literal greps with recorded results, T1 at authoring HEAD 6467c594): `grep -rn -i 'coalesc|staged send' src/domains/` → 333 loose hits, ALL GPU memory-access coalescing (unrelated); narrowed `grep -rn -i 'staged send|staged-batch|staged batch' src/domains/` → 3 hits: tests_03.rs:303 + entries_06.rs:186 (Research-162 narrative comments) + entries_65.rs:49 (`token-batch-cursor-handover` — a CONSUMER dispatch-batching law over token views, not a socket-send capacity adaptation) — zero owners of the adaptive send-capacity axis; B500 `streaming-first-chunk-emits-before-the-batch-threshold` owns the EMISSION-THRESHOLD axis (a uniform batch threshold adds its full window to head latency; the stream-head emission split) — compose, never merge (the source's own fix line is quoted in B500's rule; THIS owns the CAPACITY-FEEDBACK atom: the split count steering the batch size); entries_06 `is_write_vectored` owns capability ANNOUNCEMENT. REGIME: any framed stream sender over a socket/stream sink whose buffer can fill (KV transfer bridges, log shippers, wire protocols with per-frame overhead). ANTI-REGIMES: sinks that never split (a loopback pipe with a huge buffer — the adapter is dead weight, though it never harms: capacity stays at max); latency-bound single-frame sends where one frame per send IS the contract (a request/response RPC — batching changes the wire semantics, not just the call count); producers that never stall (the flush arm is dead). UPSTREAM: present at the pin — their own design, decision content, never a PR. Fixture: corpus/fixtures/b565_perf_fixtures.rs f565_r1 (split halves toward floor / clean doubles toward max / stall-flush releases the partial batch / byte-exact packing). Batch 565 / Plan 588 / Research 594.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── measurement-honesty: asymmetric cost EMA ────────────────────
        // Interference only ever adds wall time, so a faster round is
        // stronger evidence than a slower one: DOWN 0.5, UP 0.2.
        PerfRule {
            rule_id: "asymmetric-cost-ema-one-sided-interference-evidence".to_string(),
            name: "a cost (or latency) EMA tracking a measured round time under load interference must update ASYMMETRICALLY: a FASTER observation is stronger evidence than a slower one (interference only ever ADDS wall time — a slowdown may be someone else's load, a speedup cannot be), so the downward weight exceeds the upward one (source: COST_EMA_UP 0.2 / COST_EMA_DOWN 0.5) — a passing load spike ratchets the estimate up only weakly and the post-spike rounds pull it back quickly, while a REAL sustained shift still converges (the discount is a rate, never a freeze)".to_string(),
            category: "measurement-honesty".to_string(),
            buggy_code: r#"// THE DEFECT: the round-cost EMA updates SYMMETRICALLY (0.5 up /
// 0.5 down). A passing load spike moves the estimate as hard as a
// real change, so three contaminated rounds cost the policy ~55% of
// the way to the spike's value — and the recovery takes just as long,
// keeping a productive depth (or request, or route) priced out for
// the whole excursion. The measured premise — interference only ever
// adds wall time — is never used: both directions are treated as
// equally trustworthy evidence.
#![allow(dead_code)]

#[derive(Clone, Copy, Debug)]
struct CostEmaBuggy {
    ms: f64,
    alpha_up: f64,
    alpha_down: f64,
}

impl CostEmaBuggy {
    fn observe(&mut self, v: f64) {
        let a = if v < self.ms { self.alpha_down } else { self.alpha_up };
        self.ms += a * (v - self.ms);
    }
}
"#.to_string(),
            fixed_code: r#"// THE LAW: the EMA's update weight depends on the DIRECTION, derived
// from the one-sided premise — interference only ever adds wall time,
// so a faster round is stronger evidence than a slower one: DOWN 0.5
// (believe improvements quickly), UP 0.2 (discount regressions — they
// may be someone else's load). The asymmetry is a RATE, never a
// freeze: a genuinely sustained slowdown still converges upward.
#![allow(dead_code)]

#[derive(Clone, Copy, Debug)]
struct CostEma {
    ms: f64,
    /// Faster observations carry more evidence (interference is additive).
    alpha_up: f64,
    alpha_down: f64,
}

impl CostEma {
    fn new(ms: f64) -> Self {
        Self { ms, alpha_up: 0.2, alpha_down: 0.5 }
    }

    fn observe(&mut self, v: f64) {
        let a = if v < self.ms { self.alpha_down } else { self.alpha_up };
        self.ms += a * (v - self.ms);
    }
}
"#.to_string(),
            context_notes: Some("Grade B− decision content, suggestion-only NotBenchable-by-domain (the dial9/136 measurement-honesty annotation class — the win is a shorter mispricing window, no validator-priced axis). SOURCE: joshuaswarren/neuralsplice @ 149dc4d12 (Apache-2.0) layer-splice/native/splice-core/src/adaptive_k.zig, the constant block verbatim (lines 29-31): '/// Interference only ever adds wall time, so a faster round is stronger evidence than a slower one. const COST_EMA_UP: f32 = 0.2; const COST_EMA_DOWN: f32 = 0.5;' The fold, verbatim (lines 309-311): 'fn ema(slot: *f32, v: f32) void { slot.* = if (slot.* <= 0) v else slot.* + (if (v < slot.*) COST_EMA_DOWN else COST_EMA_UP) * (v - slot.*); }' — DOWN fires when v < the current estimate (a faster round), UP when v >= it. The premise's CONSUMER is the load-spike law (their own test name, line 419): 'a round cost learned under a passing load spike cannot keep a productive request parked' — and the REAL-shift control (line 479): 'a depth priced during a slowdown is re-priced and wins again' (a real slowdown still converges: 0.2 per round compounds — ~5% residual after 14 rounds). MEASURED SPREAD (fixture f565_r3): 3 spike rounds at 1.63× steady cost — the asymmetric EMA's peak excursion is ~81% of the symmetric one's and it returns inside 1% of steady ~1 round sooner; the sustained-real-shift arm converges within 5% in ≤15 rounds. DEDUP (literal grep with recorded result, T1): `grep -rn -i 'asymmetric.*ema|one.sided|one-sided' src/domains/` → 16 hits, every one a DIFFERENT axis: entries_99's two-sided calibration band (health-band shape vs update-WEIGHT direction), entries_140's TOST one-sided tests (equivalence design), shader_perf's one-sided branch-sample rewrite (uniformity), gpu_159's one-sided precision recovery (Dekker limbs), gpu_129's one-sidedly-wrong wall — zero owners of the asymmetric cost-EMA-update axis. KINSHIP (compose-cites): B481/entries_145 `silent-measurement-expiry-reprobe-backoff` (the expiry/backoff ladder around the SAME class of contaminated cost reads — the probe hygiene pole; THIS owns the per-observation WEIGHT asymmetry inside a healthy table); entries_99 `calibration-band-two-sided-straddles-one-zero-cv-frozen-clock` (two-sided ACCEPTANCE bands vs one-sided EVIDENCE weights — compose both directions); B366 `decay-gate-precision-collapse-low-precision` (precision axis, not evidence axis). REGIME: any cost/latency EMA feeding an admission, depth, width or routing decision on a SHARED box (serving controllers, scheduler probes, placement EMAs). ANTI-REGIMES: measurements where interference is SYMMETRIC (a wall-clock on an isolated benchmark box — a faster read is just as suspicious as a slower one; the asymmetry would chase a fake improvement); costs where DOWN readings are systematically untrustworthy (a warmed cache making every early read fast — gate the premise, don't invert it); counter/derivative state where direction carries no evidence semantics. THE PREMISE IS LOAD-BEARING AND MUST BE CHECKED PER SURFACE: 'interference only adds' holds for WALL-TIME measurements on shared hardware, never for throughput or error-rate metrics (a contended writer can make a batch FASTER in wall time per item). UPSTREAM: present at the pin — decision content, never a PR. Fixture: corpus/fixtures/b565_perf_fixtures.rs f565_r3 (spike excursion + recovery race vs symmetric; sustained-real-shift convergence; the premise-disclosure comment). Batch 565 / Plan 588 / Research 594.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
