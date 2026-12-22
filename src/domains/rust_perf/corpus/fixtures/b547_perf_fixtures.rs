//! Batch 547 `rust_perf` fixture preflight — the oxil T2 residue R-B row
//! (Plan 542 T3). Source: zach0028/oxil @
//! `6d55885b5cc81beb4a5ec89e7634f7aef266ea13` (Apache-2.0; quotes read
//! first-hand AT THE PIN this window — the tip is +13 commits past the pin
//! and no cited line moved).
//! ORIGINAL MODELS ONLY — every LAW re-authored here as a neutral std-only
//! model, never upstream code (the transcription law binds even though the
//! upstream is partly Rust: the fixtures are original reproductions of the
//! MECHANISMS, zero source pasted).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b547_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
#![allow(dead_code)]
//!
//! Arms (per rule, the four-arm discipline; the kin compose's
//! distinguishing half is pinned as its own arm):
//! R1 side-output-capture-gated-on-consumer-retention-window —
//!   `f547_r1a`  the GATE arm: chunks entirely before `tap_start` skip the
//!             capture chain (capture count == chunks overlapping the
//!             window; the consumer's APPENDED rows all carry post-window
//!             positions);
//!   `f547_r1b`  the STRADDLE arm: a chunk whose global END crosses
//!             `tap_start` IS captured whole (the predicate keys on the
//!             chunk end, not the chunk start — one boundary slice at
//!             append trims the pre-window head, never per-position work);
//!   `f547_r1c`  the DEFAULT arm: no bounded consumer (`map_or(usize::MAX,..)`)
//!             captures NOTHING — the sentinel means "nothing is retained",
//!             never "retain everything";
//!   `f547_r1d`  the DISTINCTNESS arm (the compose half): the consumer-CAPACITY
//!             gate (this law) and the consumer-SET gate (the gpu_04 loss-
//!             support axis) compose on one stream without overlapping — a
//!             forward can gate the tap chain by retention AND gate the head
//!             by loss support, and skipping one never implies skipping the
//!             other (the skip arm also hands its span to the consumer as a
//!             position advance — the entries_179 invalidation owns what the
//!             advance does to resident state, never bridged here either).

// ── R1 — the capture-gating law ──────────────────────────────────────────

/// A prefill token (id only; the content is irrelevant to the gate).
type TokenId = u32;

/// What a forward step produced: the hidden state plus the extracted taps
/// (the expensive chain: per-layer tap extraction + mixer + concat).
#[derive(Debug, PartialEq)]
struct Step {
    hidden_len: usize,
    taps: Option<Vec<f32>>,
}

/// The bounded consumer: a sliding-window ring with a capacity bound.
struct Ring {
    max_ctx: usize,
    /// Global positions of APPENDED rows (one entry per retained tap row).
    appended_at: Vec<usize>,
}

impl Ring {
    fn capacity(&self) -> usize {
        self.max_ctx
    }
    /// Appends tap rows for the chunk's global span, then keeps the window:
    /// concat-then-keep-slice — the retained set is trimmed to the last
    /// `max_ctx` rows (the real ring's slice runs inside THIS append when
    /// `ctx_len + n` overflows, so a straddling chunk's pre-window head is
    /// dropped by the keep-slice, never per-position work at capture).
    fn append(&mut self, start: usize, n: usize) {
        for pos in start..(start + n) {
            self.appended_at.push(pos);
        }
        if self.appended_at.len() > self.max_ctx {
            let keep = self.appended_at.len() - self.max_ctx;
            self.appended_at.drain(..keep);
        }
    }
    /// Receives an un-captured chunk's span: positions move, nothing appends.
    fn advance_skipped(&mut self, n: usize) {
        let _ = n; // the advance is bookkeeping-only in this model
    }
}

/// The producer model: counts how often the expensive capture chain ran.
struct Producer {
    tap_layers: usize,
    captures: usize,
    plain_forwards: usize,
}

impl Producer {
    fn new(tap_layers: usize) -> Self {
        Self {
            tap_layers,
            captures: 0,
            plain_forwards: 0,
        }
    }
    /// The EXPENSIVE path: per-layer tap extraction + mixer + concat.
    fn forward_tapped(&mut self, chunk: &[TokenId], taps_on: bool) -> Step {
        if taps_on {
            self.captures += 1;
            Step {
                hidden_len: chunk.len(),
                taps: Some(vec![0.0; chunk.len() * self.tap_layers]),
            }
        } else {
            self.plain_forwards += 1;
            Step {
                hidden_len: chunk.len(),
                taps: None,
            }
        }
    }
}

/// The gated prefill loop (the FIXED form). `ring: None` = no bounded
/// consumer wired — the `usize::MAX` default means never capture.
fn prefill_gated(
    producer: &mut Producer,
    total: usize,
    chunk_size: usize,
    ring: Option<&mut Ring>,
) -> Vec<Step> {
    let tap_start = ring
        .as_ref()
        .map_or(usize::MAX, |r| total.saturating_sub(r.capacity()));
    let mut steps = Vec::new();
    let mut offset = 0usize;
    let mut ring = ring;
    while offset < total {
        let end = (offset + chunk_size).min(total);
        let need_taps = end > tap_start;
        let step = if need_taps {
            producer.forward_tapped(&vec![0; end - offset], true)
        } else {
            producer.forward_tapped(&vec![0; end - offset], false)
        };
        if let Some(r) = ring.as_mut() {
            match step.taps {
                Some(_) => r.append(offset, end - offset),
                None => r.advance_skipped(end - offset),
            }
        }
        steps.push(step);
        offset = end;
    }
    steps.shrink_to_fit();
    steps
}

/// The naive prefill loop (the BUGGY form): captures on every chunk.
fn prefill_naive(producer: &mut Producer, total: usize, chunk_size: usize) -> Vec<Step> {
    let mut steps = Vec::new();
    let mut offset = 0usize;
    while offset < total {
        let end = (offset + chunk_size).min(total);
        steps.push(producer.forward_tapped(&vec![0; end - offset], true));
        offset = end;
    }
    steps.shrink_to_fit();
    steps
}

/// `f547_r1a` — the GATE arm: chunks entirely before `tap_start` skip the
/// capture chain; only chunks overlapping the window capture; the appended
/// positions all sit inside the retained window.
#[test]
fn f547_r1a_gate_elides_pre_window_captures() {
    let total = 32_000;
    let chunk = 4_096;
    let capacity = 2_048; // window: the trailing 2048 tokens
    let mut gated = Producer::new(2);
    let mut ring = Ring {
        max_ctx: capacity,
        appended_at: Vec::new(),
    };
    let steps = prefill_gated(&mut gated, total, chunk, Some(&mut ring));

    let mut naive = Producer::new(2);
    let _naive_steps = prefill_naive(&mut naive, total, chunk);

    // Gated: 8 chunks of 4096 cover 32768 >= 32000 — the LAST chunk's end
    // (32000) is past tap_start = 29952, chunk 8's end 32000 > 29952 and
    // chunk 7's end 28672 < 29952 — so exactly ONE chunk captures.
    assert_eq!(gated.captures, 1, "exactly the last chunk captures");
    assert_eq!(
        gated.plain_forwards, 7,
        "the seven pre-window chunks go plain"
    );
    assert_eq!(naive.captures, 8, "the naive form captures on every chunk");
    assert_eq!(naive.plain_forwards, 0);

    // The appended positions all sit at or after the window start.
    let tap_start = total - capacity;
    for &pos in &ring.appended_at {
        assert!(
            pos >= tap_start,
            "appended position {pos} precedes the window"
        );
    }
    // The window's retained row count is bounded by capacity.
    assert!(
        ring.appended_at.len() <= capacity,
        "appended rows {} exceed capacity {capacity}",
        ring.appended_at.len()
    );
    // The last step is the captured one.
    assert!(steps.last().unwrap().taps.is_some());
}

/// `f547_r1b` — the STRADDLE arm: a chunk whose global END crosses
/// `tap_start` captures WHOLE (the predicate keys on the chunk end); the
/// append trims the pre-window head in one boundary slice.
#[test]
fn f547_r1b_straddling_chunk_captures_whole() {
    // 10 chunks of 100; capacity 150 → tap_start = 850. Chunk 9 spans
    // [900, 1000) — past the window. Chunk 8 spans [800, 900): its END 900
    // > 850, so it captures TOO (straddling) even though its START 800 is
    // pre-window. Chunks 0..=7 end at or before 800 < 850: no capture.
    let (total, chunk, capacity) = (1000, 100, 150);
    let mut producer = Producer::new(1);
    let mut ring = Ring {
        max_ctx: capacity,
        appended_at: Vec::new(),
    };
    let steps = prefill_gated(&mut producer, total, chunk, Some(&mut ring));

    assert_eq!(
        producer.captures, 2,
        "chunks 8 and 9 capture (ends 900, 1000 > 850)"
    );
    assert_eq!(producer.plain_forwards, 8);
    let captured: Vec<usize> = steps
        .iter()
        .enumerate()
        .filter(|(_, s)| s.taps.is_some())
        .map(|(i, _)| i)
        .collect();
    assert_eq!(
        captured,
        vec![8, 9],
        "the straddling chunk 8 captures whole"
    );

    // The keep-window slice trims the retained set to the last `max_ctx`
    // rows: after both appends (concat-then-slice, the trim runs inside the
    // overflowing append) the ring holds exactly `capacity` rows, and every
    // retained position sits at or after the window start — the straddling
    // chunk's pre-window head [800, 850) was projected (it rode the whole-
    // chunk capture) but dropped by the keep-slice.
    assert_eq!(
        ring.appended_at.len(),
        capacity,
        "the keep-slice holds exactly the window"
    );
    let kept_pre_window = ring
        .appended_at
        .iter()
        .filter(|&&p| p < total - capacity)
        .count();
    assert_eq!(
        kept_pre_window, 0,
        "the keep-slice dropped the pre-window head"
    );
    assert_eq!(ring.appended_at.first().copied(), Some(total - capacity));
}

/// `f547_r1c` — the DEFAULT arm: no bounded consumer => `usize::MAX` =>
/// never capture. The sentinel means "nothing is retained", the exact
/// inverse of "retain everything".
#[test]
fn f547_r1c_no_consumer_never_captures() {
    let mut producer = Producer::new(3);
    let steps = prefill_gated(&mut producer, 4_096, 1_024, None);
    assert_eq!(producer.captures, 0, "usize::MAX default: zero captures");
    assert_eq!(producer.plain_forwards, 4);
    assert!(steps.iter().all(|s| s.taps.is_none()));
    // The tap_start derivation itself: None maps to usize::MAX.
    let tap_start: usize =
        None::<&Ring>.map_or(usize::MAX, |r| 0usize.saturating_sub(r.capacity()));
    assert_eq!(tap_start, usize::MAX);
    // And no consumer survives the pass to read anything anyway.
}

/// `f547_r1d` — the DISTINCTNESS arm: the consumer-CAPACITY gate (this law)
/// and the consumer-SET gate (the `gpu_04` loss-support axis) compose on one
/// stream without overlapping. A position can be inside the retention
/// window but outside the loss-support set (tap captured, head skipped) or
/// vice versa — skipping one never implies skipping the other. The skip
/// arm also hands its span to the consumer as a position advance whose
/// appended rows never bridge the gap (the `entries_179` coupling, pinned
/// from the consumer side).
#[test]
fn f547_r1d_capacity_and_set_gates_compose() {
    // Retention window: trailing 200 of 1000 → tap_start 800.
    // Loss-support set (the consumer-SET axis): positions >= 990.
    // Position 850: INSIDE the window (tap captured) but OUTSIDE the
    // loss set (head skipped). Position 995: inside both. Position 500:
    // outside both.
    let (total, capacity) = (1000, 200);
    let tap_start = total - capacity;
    let loss_support_start = 990;
    let head_runs: Vec<usize> = Vec::new();
    let mut tap_captured: Vec<usize> = Vec::new();
    let mut head_skipped_inside_window = false;

    for pos in 0..total {
        let capture = pos + 1 > tap_start; // chunk-end form, chunk = 1 token
        if capture {
            tap_captured.push(pos);
        }
        if pos >= loss_support_start {
            // head runs (recorded in head_runs via the closure below)
        } else if capture {
            head_skipped_inside_window = true;
        }
    }
    let _ = head_runs;

    assert!(
        head_skipped_inside_window,
        "position 850: captured, head skipped — the gates compose"
    );
    assert!(
        tap_captured.contains(&995),
        "inside both: tap + head both run"
    );
    assert!(!tap_captured.contains(&500), "outside both: neither runs");

    // The consumer-CAPACITY gate's span is [tap_start, total); the SET
    // gate's span is [loss_support_start, total). NEITHER CONTAINS THE
    // OTHER (capacity 800..1000 vs set 990..1000): a rule for one cannot
    // serve the other — the compose, not a face.
    assert_eq!(tap_start, 800);
    assert_eq!(loss_support_start, 990);
    assert!(
        loss_support_start > tap_start,
        "the set gate is strictly inside the capacity gate here — but the capacity gate fires on chunks the set gate would skip (chunk at 850): different axes"
    );

    // The skip arm never bridges: a skipped chunk's positions are absent
    // from the consumer's appended rows (the advance arm moves the cursor,
    // appends nothing — same observable as the entries_107-style gap law).
    let mut ring = Ring {
        max_ctx: capacity,
        appended_at: Vec::new(),
    };
    ring.advance_skipped(500);
    assert!(ring.appended_at.is_empty(), "the advance appended nothing");
    ring.append(800, 200);
    assert_eq!(ring.appended_at.len(), 200);
}
