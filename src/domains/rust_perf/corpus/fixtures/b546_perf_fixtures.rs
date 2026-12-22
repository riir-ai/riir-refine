//! Batch 546 `rust_perf` fixture preflight — the oxil T2 residue R-A + R-C rows
//! (Plan 542 T2). Source: zach0028/oxil @
//! `6d55885b5cc81beb4a5ec89e7634f7aef266ea13` (Apache-2.0; quotes read
//! first-hand AT THE PIN this window — the tip is +13 commits past the pin and
//! no cited line moved).
//! ORIGINAL MODELS ONLY — every LAW re-authored here as a neutral std-only
//! model, never upstream code (the transcription law binds even though the
//! upstream is partly Rust: the fixtures are original reproductions of the
//! MECHANISMS, zero source pasted).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b546_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
#![allow(dead_code)]
//!
//! Arms (per rule, the four-arm discipline; the face-or-rule adjudication's
//! distinguishing half is pinned as its own arm):
//! R1 commit-width-keyed-on-consumer-emission —
//!   `f546_r1a`  the WIDTH arm: a full-emit round commits `accepted + 1`
//!             (emitted == accepted, the widths coincide, the law is free);
//!   `f546_r1b`  the STOP arm: a consumer refusal mid-block truncates the
//!             commit to `emitted + 1` — cache rows, ledger appends, and
//!             the taps slice ALL ride the same width (all-writes-ride-
//!             one-width), and the post-stop rows are never written;
//!   `f546_r1c`  the PLUS-ONE arm: the terminating row is the next turn's
//!             resume point — a commit of exactly `emitted` (no +1)
//!             desyncs the next turn's branch position (the align tamper);
//!   `f546_r1d`  the DISTINCTNESS arm (the face-or-rule half): the R3-style
//!             DEFER law (pay-later flush) and THIS law (pay-less commit)
//!             compose without overlapping — a stop consumes BOTH laws on
//!             the same stream and the state work is the deferred flush
//!             for the inactive side + the truncated commit for the
//!             active side, never one substituted for the other.
//! R2 position-carrying-windowed-cache-skip-span-invalidates-never-bridges —
//!   `f546_r2a`  the INVALIDATE arm: a skipped span clears every layer's
//!             resident rows and resets the resident length while the
//!             position counter ADVANCES — a post-skip append starts a
//!             clean window whose positional identity is coherent;
//!   `f546_r2b`  the ZERO arm: `skipped == 0` touches nothing (no clears,
//!             no counter move) — the skip path is free on the no-op;
//!   `f546_r2c`  the SATURATING arm: an overflowing skip saturates the
//!             counter instead of wrapping into stale identity;
//!   `f546_r2d`  the BRIDGE tamper: keeping the window across a skip
//!             (the naive form) leaves resident rows whose positional
//!             identity disagrees with the post-skip positions — the
//!             coherence check FAILS on the tampered form (the defect
//!             is silent corruption, pinned as observable incoherence).

use std::num::Saturating;

// ── R1 — the commit-width law ────────────────────────────────────────────

/// One batched verify step's outcome: the accepted draft ids plus the
/// terminating row (bonus/fix).
struct VerifyBlock {
    drafts: Vec<u32>,
    bonus: u32,
}

/// The consumer: emits token by token; `false` = the refusal (stop).
type OnToken<'a> = dyn FnMut(u32) -> bool + 'a;

/// The state side: every write class records the width it wrote at.
#[derive(Default, Debug, PartialEq, Eq)]
struct StateWrites {
    cache_rows: Vec<u32>,
    ledger: Vec<u32>,
    taps_width: Option<usize>,
}

impl StateWrites {
    fn commit(&mut self, rows: &[u32], keep: usize) {
        self.cache_rows = rows[..keep].to_vec();
        self.ledger = rows[..keep].to_vec();
        self.taps_width = Some(keep);
    }
}

/// The FIXED mechanism: emit first, commit second, width = emitted + 1.
fn emit_then_commit(
    block: &VerifyBlock,
    on_token: &mut OnToken<'_>,
    writes: &mut StateWrites,
) -> (usize, bool) {
    let all_rows: Vec<u32> = block
        .drafts
        .iter()
        .copied()
        .chain(std::iter::once(block.bonus))
        .collect();
    let accepted = block.drafts.len();
    let mut stop = false;
    let mut emitted = 0usize;
    for &d in &block.drafts[..accepted] {
        if !on_token(d) {
            stop = true;
            break;
        }
        emitted += 1;
    }
    if !stop && !on_token(block.bonus) {
        stop = true;
    }
    let keep = emitted + 1;
    writes.commit(&all_rows, keep);
    (keep, stop)
}

/// The NAIVE mechanism: commit keyed on verification acceptance, emission
/// after — a stop still persists the whole accepted block.
fn commit_then_emit(
    block: &VerifyBlock,
    on_token: &mut OnToken<'_>,
    writes: &mut StateWrites,
) -> (usize, bool) {
    let all_rows: Vec<u32> = block
        .drafts
        .iter()
        .copied()
        .chain(std::iter::once(block.bonus))
        .collect();
    let accepted = block.drafts.len();
    let keep = accepted + 1;
    writes.commit(&all_rows, keep);
    let mut stop = false;
    for &d in &block.drafts[..accepted] {
        if !on_token(d) {
            stop = true;
            break;
        }
    }
    (keep, stop)
}

#[test]
fn f546_r1a_full_emit_widths_coincide() {
    let block = VerifyBlock {
        drafts: vec![10, 11, 12, 13],
        bonus: 99,
    };
    let mut writes = StateWrites::default();
    let mut seen = Vec::new();
    let (keep, stop) = emit_then_commit(
        &block,
        &mut |t| {
            seen.push(t);
            true
        },
        &mut writes,
    );
    // full emit: emitted == accepted == 4, so keep == accepted + 1 == 5
    assert_eq!(emitted_width(&seen), 5);
    assert_eq!(keep, 5);
    assert!(!stop);
    assert_eq!(writes.cache_rows.len(), 5);
    assert_eq!(writes.taps_width, Some(5));
}

fn emitted_width(seen: &[u32]) -> usize {
    seen.len()
}

#[test]
fn f546_r1b_stop_truncates_every_write_class() {
    let block = VerifyBlock {
        drafts: vec![10, 11, 12, 13],
        bonus: 99,
    };
    let mut writes = StateWrites::default();
    let mut budget = 2usize; // the consumer refuses at the third call
    let (keep, stop) = emit_then_commit(
        &block,
        &mut |_| {
            if budget == 0 {
                return false;
            }
            budget -= 1;
            true
        },
        &mut writes,
    );
    assert!(stop);
    // emitted = 2 (rows 10, 11), so keep = 3 — the commit rides the SAME
    // width on every write class
    assert_eq!(keep, 3);
    assert_eq!(writes.cache_rows, vec![10, 11, 12]);
    assert_eq!(writes.ledger, vec![10, 11, 12]);
    assert_eq!(writes.taps_width, Some(3));
    // the post-stop rows (13, 99) were never written
    assert!(!writes.cache_rows.contains(&13));
    assert!(!writes.cache_rows.contains(&99));
    // the NAIVE form persists the whole accepted block past the stop
    let mut naive = StateWrites::default();
    let mut budget = 2usize;
    let (naive_keep, _) = commit_then_emit(
        &block,
        &mut |_| {
            if budget == 0 {
                return false;
            }
            budget -= 1;
            true
        },
        &mut naive,
    );
    assert_eq!(naive_keep, 5);
    assert_eq!(naive.cache_rows.len(), 5);
    assert!(naive.cache_rows.contains(&13));
    assert!(naive.cache_rows.contains(&99));
}

#[test]
fn f546_r1c_plus_one_is_the_resume_point() {
    // the terminating row is the next turn's branch position: committing
    // exactly `emitted` (no +1) desyncs the next turn's expected position
    let block = VerifyBlock {
        drafts: vec![10, 11, 12],
        bonus: 99,
    };
    let mut writes = StateWrites::default();
    let (keep, _) = emit_then_commit(&block, &mut |_| true, &mut writes);
    assert_eq!(keep, 4);
    assert_eq!(writes.cache_rows.last(), Some(&99));
    // the tamper: commit `emitted` rows only — the last committed row is
    // the last EMITTED draft, and the next turn's resume expects the
    // bonus row's position
    let mut tampered = StateWrites::default();
    tampered.commit(&[10, 11, 12, 99], 3);
    assert_eq!(tampered.cache_rows.last(), Some(&12));
    assert_ne!(tampered.cache_rows.last(), writes.cache_rows.last());
}

/// The R3-style DEFER law (pay-later flush for the inactive side) as a
/// neutral twin: deferred pieces flush as one batch at the stop.
#[derive(Default)]
struct DeferredSide {
    pieces: Vec<u32>,
    flushed: Option<usize>,
}

impl DeferredSide {
    fn push(&mut self, p: u32) {
        self.pieces.push(p);
    }
    fn flush(&mut self) {
        self.flushed = Some(self.pieces.len());
        self.pieces.clear();
    }
}

#[test]
fn f546_r1d_truncate_and_defer_compose_never_substitute() {
    // one stream, one stop: the ACTIVE side truncates its commit (this
    // law) while the INACTIVE side flushes its deferred pieces (R3's
    // law) — two distinct write classes, both consumed at the same stop,
    // neither covering the other's obligation
    let block = VerifyBlock {
        drafts: vec![10, 11, 12, 13],
        bonus: 99,
    };
    let mut writes = StateWrites::default();
    let mut inactive = DeferredSide::default();
    let mut budget = 2usize;
    let (keep, stop) = emit_then_commit(
        &block,
        &mut |_| {
            if budget == 0 {
                return false; // the refused step emits nothing — no piece
            }
            budget -= 1;
            inactive.push(0); // the inactive side ingests each EMITTED step
            true
        },
        &mut writes,
    );
    assert!(stop);
    assert_eq!(keep, 3); // active side: truncated commit (this law)
    inactive.flush();
    assert_eq!(inactive.flushed, Some(2)); // inactive side: flush-all (R3)
    // the substitution tamper: an R3 flush does NOT satisfy the active
    // side's width obligation — it covers the emitted steps only, never
    // the terminating row the commit width carries
    assert_eq!(keep, inactive.flushed.unwrap() + 1);
    assert_ne!(writes.taps_width, inactive.flushed);
}

// ── R2 — the skip-span window law ────────────────────────────────────────

#[derive(Default)]
struct Slot {
    keys: Option<Vec<u32>>,
    values: Option<Vec<u32>>,
}

#[derive(Default)]
struct PosWindow {
    layers: Vec<Slot>,
    ctx_len: usize,
    seq_pos: Saturating<usize>,
}

impl PosWindow {
    fn new(layers: usize) -> Self {
        PosWindow {
            layers: (0..layers).map(|_| Slot::default()).collect(),
            ctx_len: 0,
            seq_pos: Saturating(0),
        }
    }
    fn append(&mut self, tok: u32) {
        let pos = self.seq_pos.0 as u32;
        for slot in &mut self.layers {
            slot.keys.get_or_insert_with(Vec::new).push(tok);
            slot.values.get_or_insert_with(Vec::new).push(pos);
        }
        self.ctx_len += 1; // resident TOKENS (shared across layers)
        self.seq_pos += 1; // the counter names the NEXT append position
    }
    /// the FIXED mechanism: zero skipped returns early; a real skip
    /// clears every layer's resident rows + resets the resident length,
    /// THEN advances the (saturating) position counter.
    fn skip_prefix(&mut self, skipped: usize) {
        if skipped == 0 {
            return;
        }
        for slot in &mut self.layers {
            slot.keys = None;
            slot.values = None;
        }
        self.ctx_len = 0;
        self.seq_pos += skipped;
    }
    /// positional coherence: every resident row's recorded position must
    /// match the window slot it occupies relative to the CURRENT counter
    /// (no un-appended gap bridged).
    fn coherent(&self) -> bool {
        for slot in &self.layers {
            if let Some(pos) = slot.values.as_ref() {
                for (i, p) in pos.iter().enumerate() {
                    let p_usize = *p as usize;
                    // a row appended at position p must satisfy
                    // seq_pos - ctx_len <= p < seq_pos (it lives inside
                    // the current window, not behind a skipped span)
                    if !(self.seq_pos.0 >= self.ctx_len
                        && p_usize + self.ctx_len >= self.seq_pos.0
                        && p_usize < self.seq_pos.0)
                    {
                        return false;
                    }
                    let _ = i;
                }
            }
        }
        true
    }
}

#[test]
fn f546_r2a_skip_clears_and_advances() {
    let mut w = PosWindow::new(2);
    for tok in [5u32, 6, 7] {
        w.append(tok);
    }
    assert_eq!(w.ctx_len, 3);
    assert!(w.coherent());
    w.skip_prefix(10); // positions 3..13 skipped, appends resume at 13
    // every layer cleared, resident length reset, counter advanced
    assert!(
        w.layers
            .iter()
            .all(|s| s.keys.is_none() && s.values.is_none())
    );
    assert_eq!(w.ctx_len, 0);
    assert_eq!(w.seq_pos.0, 13);
    // the post-skip append starts a clean window at the post-skip pos
    w.append(8);
    assert_eq!(w.ctx_len, 1);
    assert!(w.coherent());
}

#[test]
fn f546_r2b_zero_skip_is_a_free_no_op() {
    let mut w = PosWindow::new(2);
    w.append(5);
    w.skip_prefix(0);
    // nothing cleared, counter unmoved (still at 1: one append done)
    assert!(w.layers[0].keys.is_some());
    assert!(w.layers[1].keys.is_some());
    assert_eq!(w.ctx_len, 1);
    assert_eq!(w.seq_pos.0, 1);
}

#[test]
fn f546_r2c_overflowing_skip_saturates() {
    let mut w = PosWindow::new(1);
    w.seq_pos += usize::MAX - 3;
    w.skip_prefix(10); // would wrap; saturates at usize::MAX
    assert_eq!(w.seq_pos.0, usize::MAX);
    // the cache is empty either way (cleared), so no stale identity rides
    // the wrapped counter — the saturation is the guard for the COUNTER
    assert!(w.layers[0].keys.is_none());
}

#[test]
fn f546_r2d_keeping_the_window_bridges_the_gap() {
    // the NAIVE form: the counter moves, the window stays — the resident
    // rows' recorded positions fall OUTSIDE the current window and the
    // coherence check fails (silent corruption, observable)
    let mut w = PosWindow::new(1);
    for tok in [5u32, 6, 7] {
        w.append(tok);
    }
    // naive skip: advance the counter only
    w.seq_pos += 10;
    // ctx_len is still 3 with rows at positions 0..3 behind a skipped gap
    assert_eq!(w.ctx_len, 3);
    assert!(!w.coherent(), "the tampered form bridges the gap");
    // the fixed form on the same state: clear + reset, coherence restored
    w.skip_prefix(1); // a real skip clears
    assert!(w.coherent());
}
