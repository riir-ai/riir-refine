//! Entries slice — Batch 598 (2026-12-23): the `Anemll/anemll-forge` mining
//! batch at branch `qwen4-35B` (Plan 592 / Research 598 verdict YES B−
//! multi-domain, gate session `cabddffb` r1 AGREE w/ conditions, folded).
//! THE `rust_perf` HALF: TWO rules + THREE count-neutral faces folded on
//! owners in the same commit (face fold sites this batch:
//! `entries_141` + `entries_58` carry the `m4_i8_reserve` face,
//! `entries_121` the `NEXT_ADAPTIVE` face, `entries_165` the `SPIN_US` face):
//!
//! - `preemptible-speculative-io-demand-preempts-prefetch` (concurrency) —
//!   THE LEAD: the lock-free per-plane speculative-I/O state machine
//!   (0=PENDING, 1=RUNNING, `2=DONE_OK`, 3=CANCELLED/RECLAIMED, `4=IO_ERROR`)
//!   + targeted false-positive cancellation + demand launch without
//!     `join()` (2 ms bounded-wait fallback) + chunked speculative pread
//!     (128 KiB) + D2 cross-bank pause-and-resume.
//! - `analytical-peak-block-scale-skips-dequant-scan` (arithmetic) — the
//!   INT8 requant weight scale derived from the packed format's own
//!   analytical bound (scale field + packed scale nibbles), never a
//!   dequantize-plus-absmax scan; bounded by construction, never clips.
//!
//! Source: `Anemll/anemll-forge` @
//! `3a819580db328afd434e47f4c13a9ceea9d0c07e` (MIT, branch `qwen4-35B`,
//! 350-commit delta past the B376 pin `fe8de185`; read-only clone
//! `.raw/anemll-forge-q4`, removed at the landing commit). Every quote
//! byte-verified at the pin THIS batch. Fixtures:
//! `corpus/fixtures/b598_perf_fixtures.rs` — ORIGINAL models only,
//! standalone debug AND -O.
use crate::domains::rust_perf::PerfRule;

/// Data table, not logic - grows with distillation batches.
#[allow(clippy::too_many_lines)]
pub(super) fn entries() -> Vec<PerfRule> {
    vec![
        // ── concurrency: demand preempts speculative I/O ────────────────
        // A per-plane state machine whose transitions ARE the preemption
        // contract: targeted cancel, no-join demand launch, pause-and-resume.
        PerfRule {
            rule_id: "preemptible-speculative-io-demand-preempts-prefetch"
                .to_string(),
            name: "a speculative expert-prefetch pipeline serving a demand-driven consumer runs a LOCK-FREE PER-PLANE state machine (0=PENDING, 1=RUNNING, 2=DONE_OK, 3=CANCELLED/RECLAIMED, 4=IO_ERROR) whose transitions carry the whole preemption contract: the demand batch's routing knowledge cancels TARGETED false-positive predictions the instant the router's misses are known (a PENDING-only CAS per plane — a RUNNING plane is never state-flipped, its worker observes the slot cancel flag at the next chunk boundary and self-transitions; matched planes are marked NEEDED and are never cancelled), demand launches WITHOUT joining the speculative workers (a ~2 ms bounded wait on each routed plane's staging copy, then a plane still RUNNING past the window is cancelled and demand reads into DISJOINT memory — never into a buffer a cancelled writer may still touch), speculative chunked reads PAUSE-AND-RESUME around demand misses on another bank (an atomic demand-active guard — the RAII +1/-1 — makes speculative reads on bank L+2 yield while demand misses on bank L execute, and resume when it clears: speculative yields, never cancels demand work — the cancel is one-directional), and every plane closes in exactly DONE_OK / CANCELLED / IO_ERROR with no skipped state".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r"// THE DEFECT (three shapes in one pipeline): (1) the speculative
// prefetch reads EVERY predicted plane to completion — when the demand
// batch's routing answer arrives, the false-positive predictions keep
// streaming: their whole read pays into a cache demand will never
// touch. (2) The demand path JOINS the prefetch workers before
// serving — the decode tail stalls behind the slowest in-flight
// speculative read (OS-throttled background I/O is the worst case).
// (3) The only cancel available is BANK-WIDE, and it kills the planes
// the demand batch actually needs — so the cancel stays OFF and the
// waste with it.
#![allow(dead_code)]

const PENDING: i32 = 0;
const RUNNING: i32 = 1;
const DONE_OK: i32 = 2;

struct PrefetcherBuggy {
    state: Vec<i32>,  // one state per plane, PENDING at arm
    cancel_all: bool, // the only cancel: bank-wide
}

impl PrefetcherBuggy {
    fn claim(&mut self, plane: usize) -> bool {
        if self.state[plane] == PENDING {
            self.state[plane] = RUNNING;
            true
        } else {
            false
        }
    }

    fn finish(&mut self, plane: usize, ok: bool) {
        if ok {
            self.state[plane] = DONE_OK;
        }
    }

    // THE DEFECT: demand cancels EVERYTHING (the routing answer is
    // discarded — the planes it needs included), then joins every
    // worker before serving. A needed plane restarted from scratch
    // costs more than never cancelling; so in practice the cancel is
    // never armed and every false positive pays its full read.
    fn serve_demand(&mut self, routed: &[usize]) -> bool {
        let _ = routed; // thrown away
        self.cancel_all = true;
        while self.state.iter().any(|&s| s == RUNNING) {
            // spin — the decode tail waits behind the slowest read
        }
        true
    }
}
"
            .to_string(),
            fixed_code: r"// THE LAW: the state machine's transitions ARE the preemption
// contract. (1) TARGETED false-positive cancel at demand-launch time —
// cancel ONLY the planes the demand batch did NOT route, via a
// PENDING-only CAS (idempotent; a RUNNING plane is never flipped, its
// worker sees the slot flag at the next chunk boundary); matched
// planes are marked NEEDED — demand wants their bytes. (2) Demand
// launches WITHOUT join(): a BOUNDED wait (~2 ms, the source's 200 x
// 10 us spins) per routed plane; still RUNNING past the window ->
// cancel that staging slot and read into DISJOINT memory. (3)
// Cross-bank PAUSE-AND-RESUME: an atomic demand-active guard (+1 on
// demand entry, -1 on drop); a speculative chunk read on an un-needed
// plane yields while demand misses execute and RESUMES when the guard
// clears — speculative yields, never cancels demand work. Transitions:
// PENDING -> RUNNING -> DONE_OK / CANCELLED / IO_ERROR, no skip.
#![allow(dead_code)]

const PENDING: i32 = 0;
const RUNNING: i32 = 1;
const DONE_OK: i32 = 2;
const CANCELLED: i32 = 3;
const IO_ERROR: i32 = 4;
const MODE_PAUSE: i32 = 1; // D2 pause-and-resume
const MODE_ABORT: i32 = 2; // abort at the chunk boundary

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

struct PrefetchPlanes {
    /// per-plane: 0=PENDING, 1=RUNNING, 2=DONE_OK, 3=CANCELLED/RECLAIMED,
    /// 4=IO_ERROR (the source's plane_state[], atomics in source)
    state: Vec<i32>,
    slot_cancel: Vec<bool>,
    slot_needed: Vec<bool>,
    /// demand-active guard count (the source's atomic demand_active)
    demand_active: i32,
}

impl PrefetchPlanes {
    fn new(planes: usize) -> Self {
        Self {
            state: vec![PENDING; planes],
            slot_cancel: vec![false; planes],
            slot_needed: vec![false; planes],
            demand_active: 0,
        }
    }

    /// worker claim: CAS PENDING -> RUNNING; false on any other state
    /// (no skip — a CANCELLED or finished plane is never claimed).
    fn claim(&mut self, plane: usize) -> bool {
        if self.state[plane] == PENDING {
            self.state[plane] = RUNNING;
            true
        } else {
            false
        }
    }

    /// TARGETED false-positive cancel (the source's preempt_router):
    /// the instant the demand batch's routing is known. Un-routed
    /// planes: slot flag + a PENDING-only transition to CANCELLED
    /// (idempotent, counted); routed planes: slot_needed — never
    /// cancelled. A bank-wide arm covers a batch outside this plane set.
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
                }
            }
        }
        cancelled
    }

    /// the speculative chunk loop's per-chunk gate: yield-or-abort while
    /// demand misses run on another bank. Mode 1 pauses and RESUMES;
    /// mode >= 2 aborts. A needed plane never pauses; the pause also
    /// breaks on slot cancel (the worker then self-transitions).
    fn chunk_gate(&mut self, plane: usize, mode: i32) -> Gate {
        if self.slot_needed[plane] || self.demand_active == 0 {
            return Gate::Read;
        }
        if mode >= MODE_ABORT {
            self.state[plane] = CANCELLED;
            return Gate::Abort;
        }
        while self.demand_active > 0
            && !self.slot_cancel[plane]
            && !self.slot_needed[plane]
        {
            // the pause: speculative yields, never cancels demand work
        }
        if self.slot_cancel[plane] {
            self.state[plane] = CANCELLED;
            return Gate::Abort;
        }
        Gate::Resume
    }

    /// the demand-side RAII guard: +1 on entry, -1 on drop; the pause
    /// loop reads it, so speculative resumes exactly when demand ends.
    fn demand_begin(&mut self) {
        self.demand_active += 1;
    }
    fn demand_end(&mut self) {
        self.demand_active -= 1;
    }

    /// demand consumes a routed plane WITHOUT join(): a BOUNDED wait on
    /// the staging copy; still RUNNING past the window -> cancel the
    /// staging slot (the plane self-transitions) and read into DISJOINT
    /// memory — never into a buffer a cancelled writer may still touch.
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

    /// the worker's terminal store: DONE_OK / CANCELLED / IO_ERROR —
    /// from RUNNING only, exactly one terminal state, no skip.
    fn finish(&mut self, plane: usize, ok: bool, aborted: bool) {
        debug_assert_eq!(self.state[plane], RUNNING);
        self.state[plane] = if ok {
            DONE_OK
        } else if aborted {
            CANCELLED
        } else {
            IO_ERROR
        };
    }
}
"
            .to_string(),
            context_notes: Some(r#"Grade B− decision content, suggestion-only NotBenchable-by-domain (the win metric is trunk I/O ms/cycle in an SSD-streaming MoE serving posture — source-measured −19.4% trunk I/O at bitwise token parity; no validator host expresses a trunk-I/O serving loop — the plan-592 T7 justification, never silicon-we-don't-hold: amo/bmo ARE Metal M5 Ultra; the fixture arms are the counted G1). SOURCE: Anemll/anemll-forge @ 3a819580db328afd434e47f4c13a9ceea9d0c07e (MIT, branch `qwen4-35B`, 350-commit delta past the B376 pin `fe8de185`; clone `.raw/anemll-forge-q4`, every quote byte-verified at the pin THIS batch). THE MECHANISM, verbatim at the pin (research/qwen4/m6_ane/q4_metal4_full.inc.mm): :794-796 the fields + the state comment — "// Lock-free early-preemption & chunked speculative I/O state (opt-in via Q4H_NEXT_PREEMPT):" over std::atomic next_task / bank_cancel / slot_cancel[capacity] / slot_needed[capacity] and "// 0=PENDING, 1=RUNNING, 2=DONE_OK, 3=CANCELLED/RECLAIMED, 4=IO_ERROR" on std::atomic<int> plane_state[capacity * 3]. THE TARGETED CANCEL :1023-1025 — "// Signal cancellation of false-positive predictions the instant router misses are known, before GPU encoding or demand I/O begins. Idempotent." then `void preempt_router(int il, const layer_exp_info &l, const Job *misses, int n)`; the body walks predicted slots: a plane whose expert IS in the misses gets `slot_needed[i].store(1, release)` (demand wants its bytes — never cancelled), an un-matched plane gets `slot_cancel[i].store(1, release)` + a PENDING-only CAS `plane_state[3*i+p].compare_exchange_strong(exp=0, 3, acq_rel)` with skipped_planes/saved_spec_bytes counters; the il != layer arm takes bank_cancel.store(1) (everything). THE WORKER: claim at :935-938 `compare_exchange_strong(exp=0, 1, acq_rel)` (PENDING -> RUNNING, no skip); a cancel observed at claim stores 3 directly (complete=false, skipped_planes++); the chunk loop :953-988 — per-chunk slot_cancel/bank_cancel check (abort: aborted = true, saved_spec_bytes += size - done, break), then the D2 PAUSE ARM :964-976 `if (!slot_needed[i].load(acquire) && demand_active.load(acquire) > 0)`: mode >= 2 aborts; mode 1 counts paused_chunks and pauses — `while (demand_active.load(acquire) > 0 && !slot_cancel[i].load(acquire) && !bank_cancel.load(acquire) && !slot_needed[i].load(acquire)) usleep(25); continue;` — the pause RESUMES (continue re-enters the loop, the read completes unless cancelled); then the CHUNKED READ `const size_t step = chunk ? std::min(chunk, size - done) : (size - done); ::pread(fd, dst + done, step, pos + off_t(done))` (chunk_bytes "0=whole plane, else 64K/128K/256K chunked pread" per :743; the default :10937 `pc.chunk_bytes = ck_env ? (size_t(std::clamp(atoi(ck_env), 0, 1024)) * 1024) : (wide_d2 ? (128 * 1024) : 0)`); the terminal store :988 `plane_state[task].store(ok ? 2 : (aborted ? 3 : 4), release)` — DONE_OK / CANCELLED / IO_ERROR, no skip. THE NO-JOIN DEMAND LAUNCH :1169-1171 the comment — "unpredicted & reclaimed demand preads immediately WITHOUT waiting on join()," / "copies completed predictions, helps PENDING planes of half-started true positives directly into slab_mem, and joins only at the end." — and load_preempt :1172-1180 the RAII guard `struct DemandGuard { std::atomic<int> *c; explicit DemandGuard(std::atomic<int> *p) : c(p) { if (c) c->fetch_add(1, std::memory_order_acq_rel); } ~DemandGuard() { if (c) c->fetch_sub(1, std::memory_order_release); } } guard(preempt ? &preempt->demand_active : nullptr);` over the atomic declared :746 `std::atomic<int> demand_active{0};`. THE 2 MS BOUNDED WAIT :1236-1243 — `while (st == 1 && spins < 200) { usleep(10); ++spins; ... }` then "// If still running after 2 ms (e.g. OS throttled background thread)," / "// cancel this staging slot and read directly into disjoint slab_mem" / "(never skip wait if vacant-borrowing into the same dst)." — slot_cancel.store(1) + ::pread into dst; the release order :1262 "// Release D2 pause before join() so other bank can resume while we reap." (demand_active.fetch_sub BEFORE the join — the other bank's speculative reads resume while this bank reaps). THE DIRECTIONALITY LAW: every cancel source is DEMAND-side (preempt_router, the timeout arm, bank_cancel); the speculative side has no cancel of its own — under demand it PAUSES (mode 1) and resumes, and a needed plane never even pauses. The expert_prefetch/README.md :339 lane summary corroborates verbatim: "M4NextReads adds a lock-free per-plane state machine (0=PENDING, 1=RUNNING, 2=DONE_OK, 3=CANCELLED, 4=IO_ERROR), targeted false-positive cancellation (preempt_router), immediate demand launch without waiting on join() (load_preempt, with a 2 ms bounded wait fallback on slow staging planes), chunked speculative pread (Q4H_NEXT_CHUNK_KB, default 128 KiB), and D2 cross-bank pause-and-resume (demand_active) so speculative reads on bank L+2 yield while demand misses on bank L execute." SOURCE-MEASURED (provenance, never a bar): −19.4% trunk I/O, 15/15 bitwise token parity (token_hash=32d08002dd963729), opt-in via Q4H_NEXT_PREEMPT=1. KINSHIP (per the plan-592 T1 rulings, adjudicated compose-never-merge): kernel gpu_91 `warm-background-pass-quiet-hold-yield-chunking-cut-invariance` — the WHOLE-PASS warm-yield law (hold the pass until quiet, drop before it touches the GPU) vs THIS's PER-PLANE cancel state machine — the same speculative-yields-to-demand instinct at different granularity; a warm pass composes with a prefetch pipeline (the pass-level hold decides whether speculative reads run at all, the plane machine decides how they stop). entries_121 `adaptive-read-ahead-window-miss-driven-grow-shrink` (B452 rivet, cousin read at T1, delta CONFIRMED) — the window GROW/SHRINK SIZING axis (how much to fetch per miss) vs THIS's CANCEL axis (whether an in-flight fetch finishes); compose (an adaptive window feeds the plane machine its planes). entries_121 `prefetch-metadata-persisted-inside-own-commits` (B495) — predictor STATE persistence (the plane machine consumes what such a predictor emits). kernel gpu_156 `speculative-expert-prefetch-prev-step-routing` — the fire-and-forget L2 speculative prefetch with NO cancel path ("a wrong guess costs bandwidth only"); THIS is the cancel-capable tier below it (host-SSD speculative I/O that CAN be stopped mid-flight). entries_129 `never-release-inflight-write-handle` — the opposite polarity at the release axis (a WRITE handle never releases before terminal evidence); THIS's cancel cannot release a RUNNING plane's state either (PENDING-only CAS; RUNNING closes by the worker itself) — the same custody reading, compose. entries_130/132 own offer-revocation and cancel-WINDOW classes (drain-supply withdrawal, cancel-before-materialization) — different planes, cited. DEDUP (re-run at authoring HEAD, 3+ vocabularies, recorded): grep `preempt|CANCELLED|demand_active` over src/domains/rust_perf/corpus → 20 hits, ALL unrelated classes read (yield-budget, oneshot requester-cancel, eviction running-request tail-first, drain-supply withdrawal, cancel-window-before-materialization, seqlock) — ZERO owner of a per-plane prefetch state machine or a targeted speculative-cancel axis; grep `pause.*resume|yield.*demand|speculative.*read|prefetch state machine` → zero owners (hits are the oxil deferred-drafter + scratch-commit serving shapes — no cancel/pause machine); the plan-592 T1 first-pass re-grep (landing HEAD 3f8185ca) found the same clean set. REGIME: any speculative prefetch pipeline serving a demand-driven consumer over slow storage (MoE expert-weight prefetch on SSD-streamed serving, model-weight streaming ahead of a demand reader, warm-up reads racing real misses). ANTI-REGIMES: demand that can tolerate full speculative completion (no latency budget — the machinery is dead weight); storage so fast the speculative reads are free (nothing to preempt); predictions always true (no false positives — the cancel never fires; keep the fire-and-forget tier instead); a single-bank layout with no cross-bank overlap (the D2 pause arm is dead; the cancel + bounded wait still earn their keep). UPSTREAM: present at the pin — their own landed design, decision content, never a PR. Fixture: corpus/fixtures/b598_perf_fixtures.rs f598_r2 (the state machine no-skip transitions; the cancel-precedence G1 — demand preempts speculative, speculative never self-evicts a demand plane, needed planes survive the router arm; the cross-bank pause-and-resume model; the no-join bounded-wait with disjoint-read fallback). Batch 598 / Plan 592 / Research 598."#.to_string()),
            // Not benchable: trunk-I/O serving metric — the counted
            // fixture arms are the executed evidence (plan-592 T7).
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── arithmetic: analytical peak scale skips the dequant scan ────
        // The requant scale derives from the packed format's own bound —
        // 8 nibble reads + one scale field, zero decode passes, never clips.
        PerfRule {
            rule_id: "analytical-peak-block-scale-skips-dequant-scan".to_string(),
            name: "a packed-quantized weight block's INT8 requant scale derives from the packed format's ANALYTICAL PEAK instead of a dequantize-plus-absmax scan: read the block's own scale field (d) and its packed scale nibbles, take the largest nibble m, and the peak is d × (0.5 + m) × the per-format bound factor (iq2_xxs-class: ×0.25 × 43.0; iq3_xxs: ×0.5 × 62.0; iq3_s: ×(1+2m) × 15.0; iq1_s/iq1_m: ×(2m+1) × 1.125) — the analytical peak is ≥ the true block absmax BY CONSTRUCTION (the decode factors into d × sub-block scale × a level bounded by the format constant), so the int8 scale 127/peak never clips any decoded value, and the derivation reads only the scale bytes (8 nibble reads + one f16 scale), never the 256 packed weights".to_string(),
            category: "arithmetic".to_string(),
            buggy_code: r"// THE DEFECT: the weight requant scale derives from a FULL DECODE
// PASS — every packed weight of the block is dequantized (grid lookup
// + multiplies) and absmax-scanned, just to learn one number (the
// peak). The scan runs inside the quantize pass of every prefill GEMM,
// per 256-weight block; the decoded values are needed nowhere else —
// the scan exists only to find a maximum the block's own scale field
// and packed scale nibbles already bound.
#![allow(dead_code)]

pub struct I8QBlock {
    pub d: f32,          // the block's own scale field
    pub scales: [u8; 8], // one packed scale nibble per sub-block (low nibble)
    pub qs: [u8; 64],    // the packed 2-bit codes (display only)
}

/// the naive oracle: dequantize every weight + absmax — 256 decode
/// calls per block, inside the GEMM's quantize pass, per block.
fn absmax_scale(b: &I8QBlock, decode_weight: impl Fn(usize) -> f32) -> f32 {
    let mut m = 0.0f32;
    for i in 0..256 {
        let v = decode_weight(i).abs();
        if v > m {
            m = v;
        }
    }
    if m > 0.0 { 127.0 / m } else { 0.0 }
}
"
            .to_string(),
            fixed_code: r"// THE LAW: the peak is DERIVED from the packed format's own bound —
// read the block's scale field d and its packed scale nibbles, take
// the largest nibble m, peak = d x (0.5 + m) x 0.25 x 43.0. The bound
// is >= the true absmax BY CONSTRUCTION (the decode factors into
// d x sub-block scale x a level bounded by the format's max constant),
// so the int8 scale 127/peak never clips, and the derivation reads 8
// scale bytes + one field — never the packed weights (zero decode
// passes; the nib8 spelling takes the max over BOTH nibbles of each
// byte, a defensive superset of the decode-used nibbles).
#![allow(dead_code)]

const LEVEL_MAX: f32 = 43.0; // the format's max |level| constant

pub struct I8QBlock {
    pub d: f32,
    pub scales: [u8; 8], // low nibble = sub-block i's scale nibble
    pub qs: [u8; 64],
}

impl I8QBlock {
    /// the analytical peak: ONLY the scale bytes are read — zero decode
    /// passes (the source's moe_peak / moe_peak_nib8).
    fn moe_peak(&self) -> f32 {
        let mut m = 0u32;
        for s in &self.scales {
            let s = *s as u32;
            m = m.max(s & 15).max(s >> 4);
        }
        self.d * (0.5 + m as f32) * 0.25 * LEVEL_MAX
    }

    /// the requant scale and its inverse, both from the peak
    /// (the source's `inv = pk > 0 ? 127.0f / pk : 0.0f` + sw = pk/127).
    fn requant_scale(&self) -> f32 {
        let pk = self.moe_peak();
        if pk > 0.0 { 127.0 / pk } else { 0.0 }
    }
}
"
            .to_string(),
            context_notes: Some(r#"Grade C+ decision content, suggestion-only NotBenchable-by-model (the cost lives inside a big GEMM's quantize pass — standalone the scan is microseconds, and the deciding metric is dequant-pass elimination inside a Metal MoE prefill kernel; the fixture's counted arms are the executable evidence — the plan-592 T7 axis). SOURCE: Anemll/anemll-forge @ 3a819580db328afd434e47f4c13a9ceea9d0c07e (MIT, branch `qwen4-35B`; clone `.raw/anemll-forge-q4`, every quote byte-verified at the pin THIS batch). THE LAW, verbatim at the pin (research/qwen4/m6_ane/q4_i8_prefill.metal): :46-47 the comment — "// INT8 experts for prefill (M6). Activations: one scale per row and NK inputs. Weights: decoded to INT8 with one scale per output row and 256-weight block, from the block's largest scale code." + :48 `inline float moe_peak(device const block_iq2_xxs *b) { uint m = 0; for (int i = 0; i < 8; ++i) m = max(m, uint(b->qs[4 * i + 3]) >> 12); return float(b->d) * (0.5f + float(m)) * 0.25f * 43.0f; }` — the peak reads ONLY the block's own scale field (d) + 8 packed scale nibbles; :49 the nib8 twin `inline float moe_peak_nib8(device const B *b) { uint m = 0; for (int i = 0; i < 8; ++i) { uint s = b->scales[i]; m = max(m, max(s & 15u, s >> 4)); } return float(b->d) * (0.5f + float(m)) * 0.25f * 43.0f; }` — the SAME factor, the max over BOTH nibbles of each scale byte (the defensive superset spelling); :50-54 the per-format dispatch — iq2_xs and iq2_s share nib8, iq3_xxs `float(b->d) * (0.5f + float(m)) * 0.5f * 62.0f`, iq3_s `float(b->d) * float(1 + 2 * m) * 15.0f`, iq1_s/iq1_m `float(2 * m + 1) * 1.125f` (iq1_m reassembles its f16 scale from 4-bit fields before the same form). THE CONSUMER :95-96 `const float pk = moe_peak(b), inv = pk > 0 ? 127.0f / pk : 0.0f;` then the requant `dst[i * 4 + j] = char4(rint(t[j] * s))` with `const half s = half(deq_fn(b, il0 + i, t) * inv)` and the dequant scale `sw[row] = pk / 127.0f` — int8 scale AND its inverse both derive from the peak; NO absmax pass exists in the weight path. THE CONTRAST THAT IS THE RULE'S BOUNDARY: the ACTIVATION quantizer i8_quant at :41-42 of the same file DOES absmax-scan (`const float4 t = abs(v[i]); m = max(m, max(max(t.x, t.y), max(t.z, t.w)));` + `m = simd_max(m)`) — activations arrive unquantized and carry no packed scale to read; weights carry one — the scan belongs to the side WITHOUT a packed bound, never to the side with one. THE BOUND BY CONSTRUCTION: the packed format's decode factors into d × sub-block scale × level with |level| ≤ the format's max constant (43.0 for the iq2_xxs-class grid), so peak = d × (0.5 + m_max) × 0.25 × 43.0 ≥ d × sub_scale(m_i) × |level_i| for every sub-block (the half-step (0.5+m) covers the scale table's own rounding with margin; IEEE round-to-nearest multiplication is monotone in both positive arguments, so the inequality is EXACT — never epsilon-based) — the int8 scale 127/peak can never clip any decoded value of the block, and the requant error is bounded by the same margin the bound carries (never a silent wrong-scale class: an exhausted grid corner only wastes range, it cannot overflow int8). KINSHIP (per the plan-592 T1 rulings, adjudicated compose-never-merge): kernel gpu_150 `batch-wide-column-tile-actmax-scale-pass` — ACTIVATION scales via a batch-wide absmax SWEEP (still a scan — activations carry no packed scale to read; the i8_quant contrast in-source is the same split); compose across a mixed graph (the sweep for activations, the analytical bound for weights) + kernel gpu_202 `adaptive-block-scale-evaluates-declared-candidates-by-mae` — MAE-minimizing divisor CANDIDATES (a quality-SEARCHED scale under a declared adaptive rule) vs THIS's never-clips bound DERIVED from the format (a quality-PRESERVING floor, no search); B409 `min-max-range-scale-asymmetric-block-codec` (kernel gpu_165) — the CODEC DESIGN axis (choosing a min/max asymmetric encoding at pack time) vs THIS's scale DERIVATION for requant of an existing packed codec at serving; B485 `scale-bias-pair-dedupe-u16-index-table` — metadata dedupe of repeated scale/bias pairs (a layout economy, not a derivation). DEDUP (re-run at authoring HEAD, 3+ vocabularies, recorded): grep `analytical peak|moe_peak|absmax.*scan|scale.*nibble` over src/domains/rust_perf/corpus → 3 hits, none an owner (entries_17's NEON codec — decode MECHANICS law, not scale derivation; entries_193's MITM — search algebra; unrelated); grep `requant|scale.*bound|peak.*scale` → no owner of the scale-from-packed-bound axis (entries_104's exact-accumulation bounds operand MANTISSAS for order-free summation — a different axis); the plan-592 T1 first-pass re-grep (landing HEAD 3f8185ca) named the same kins and found zero owners. REGIME: requantizing packed-quantized weights to a uniform int8 layout inside a GEMM's quantize pass; any scale derivation over a format whose decode factors into (block scale × sub-block scale × bounded level). ANTI-REGIMES: formats whose decode is NOT factored by a bounded level table (arbitrary per-element scales — no analytical bound exists, the scan is the only oracle); activation quantization (no packed scale to read — absmax is the oracle, the i8_quant contrast); a requant that WANTS the true absmax (a range-exhaustive repack chasing minimum quantization error rather than a never-clips floor — gpu_202's search, not this bound). UPSTREAM: present at the pin — their own landed kernel, decision content, never a PR. Fixture: corpus/fixtures/b598_perf_fixtures.rs f598_r4 (the packed-nibble enumeration — every (d, nibbles, codes, signs) combo decoded to true values with peak >= absmax asserted EXACTLY for every block + |q| <= 127 under 127/peak for every value + the decode-call counter 0 for the peak vs 256/block for the absmax scan + the nib8 defensive spelling vs the decode-used nibbles). Batch 598 / Plan 592 / Research 598."#.to_string()),
            // Not benchable: the cost lives inside a GEMM quantize pass —
            // the counted fixture arms are the executed evidence (T7).
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
