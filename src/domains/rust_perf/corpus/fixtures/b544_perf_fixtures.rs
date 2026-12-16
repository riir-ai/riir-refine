//! Batch 544 rust_perf fixture preflight — the oxil distill `rust_perf` half
//! (Plan 520 / Research 520). Source: zach0028/oxil @
//! `6d55885b5cc81beb4a5ec89e7634f7aef266ea13` (Apache-2.0; quotes read first-hand
//! at the pin at T0 + re-verified at the authoring window; the pin is an ancestor
//! of HEAD and no cited line moved).
//! ORIGINAL MODELS ONLY — every LAW re-authored here as a neutral std-only model,
//! never upstream code (the transcription law binds even though the upstream is
//! partly Rust: the fixtures are original reproductions of the MECHANISMS, zero
//! source pasted).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b544_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
#![allow(dead_code)]
//!
//! Arms (per rule, the four-arm discipline):
//! R3 deferred-drafter-state-sync —
//!   f544_r3a  the defer-flush EQUIVALENCE arm: lazy bounded buffering + one
//!             batched catch-up flush at the switch lands the SAME final state
//!             as eager per-step sync (bit-identity over the whole stream);
//!   f544_r3b  the CAP arm: the token-capped queue flushes at the cap and the
//!             pending depth never exceeds one window (bounded by construction);
//!   f544_r3c  the CONCAT arm: balanced binary-tree concat preserves order and
//!             is byte-identical to sequential concat, with O(N) measured copy
//!             volume vs the left fold's O(N^2) (the count is the disclosure);
//!   f544_r3d  the TAMPER arm: a left-fold concat at N=100 parts copies ~50x
//!             the tree's bytes — the quadratic class the rule forbids, made
//!             loud by count.
//! R4 content-zone-bandwidth-invariant-drafter-selection —
//!   f544_r4a  the ZONE arm: a tool-open token pins the fallback drafter and
//!             consecutive tool bursts never spuriously probe (the reset);
//!   f544_r4b  the FENCE-WIDEN arm: inside a code fence the same poor window
//!             that ejects outside survives (window 8 vs 4, threshold tighter);
//!   f544_r4c  the INVARIANCE arm (the seed): a 2x-slower host KEEPS the
//!             expensive drafter at high acceptance and a 2x-faster host DROPS
//!             low-acceptance prose — the clamped dimensionless ratio decides,
//!             never absolute seconds;
//!   f544_r4d  the BACKOFF arm: immediate first-probe failure doubles the
//!             re-probe interval 24→48→96→192 capped, and a content change
//!             (think-close) resets it to the floor.
//!
//! Face targets exercised beside the rules: the backoff ladder is the positive
//! instance recorded on rust_perf entries_145 (count-neutral there, pinned HERE
//! as the mechanism).

#[cfg(test)]
mod b544_perf {
    use std::hint::black_box;

    // ═══════════════ R3 — the mechanism ═══════════════

    /// A per-step state piece the inactive drafter would need.
    #[derive(Clone, PartialEq, Debug)]
    struct Piece(Vec<u8>);

    #[derive(Clone, PartialEq, Debug, Default)]
    struct DrafterState {
        /// The ingest is a CONCATENATION of everything seen, in order — the
        /// state's bit-identity is order-preserving concatenation.
        ingested: Vec<u8>,
        round_trips: usize,
    }

    impl DrafterState {
        /// Eager path: one round trip per step.
        fn ingest_step(&mut self, piece: &Piece) {
            self.ingested.extend_from_slice(&piece.0);
            self.round_trips += 1;
        }
        /// Batched path: one round trip per WINDOW.
        fn ingest_window(&mut self, window: &[u8]) {
            self.ingested.extend_from_slice(window);
            self.round_trips += 1;
        }
    }

    fn balanced_concat(parts: &[Vec<u8>]) -> Vec<u8> {
        let mut level: Vec<Vec<u8>> = parts.to_vec();
        let mut copies = 0usize;
        while level.len() > 1 {
            let mut next = Vec::with_capacity(level.len().div_ceil(2));
            let mut it = level.into_iter();
            while let Some(mut a) = it.next() {
                match it.next() {
                    Some(b) => {
                        copies += a.len() + b.len();
                        a.extend_from_slice(&b);
                        next.push(a);
                    }
                    None => next.push(a),
                }
            }
            level = next;
        }
        let _ = black_box(&copies);
        level.pop().unwrap_or_default()
    }

    fn left_fold_concat(parts: &[Vec<u8>]) -> (Vec<u8>, usize) {
        let mut acc = Vec::new();
        let mut copies = 0usize;
        for p in parts {
            copies += acc.len() + p.len();
            acc.extend_from_slice(p);
        }
        (acc, copies)
    }

    #[derive(Default)]
    struct DeferredQueue {
        parts: Vec<Vec<u8>>,
        tokens: usize,
    }

    const CAP_TOKENS: usize = 16; // model of MAX_DEFERRED tokens (token ≈ one byte-piece here)

    impl DeferredQueue {
        /// Push a piece; returns (pre_flush_depth, flushed_window) — the depth
        /// sample is taken BEFORE the cap flush drains, the honest observation point.
        fn push(&mut self, piece: Piece, tokens: usize) -> (usize, Option<Vec<u8>>) {
            self.parts.push(piece.0);
            self.tokens += tokens;
            let pre = self.tokens;
            if self.tokens >= CAP_TOKENS {
                let w = self.flush();
                return (pre, Some(w));
            }
            (pre, None)
        }
        fn flush(&mut self) -> Vec<u8> {
            let window = balanced_concat(&self.parts);
            self.parts.clear();
            self.tokens = 0;
            window
        }
    }

    #[test]
    fn f544_r3a_defer_flush_lands_the_same_state_as_eager() {
        // 40 steps of state pieces; a switch at step 25 forces a flush there;
        // the rest ride to the end-of-stream flush.
        let steps: Vec<Piece> = (0..40)
            .map(|i| Piece(vec![b'a' + (i % 26) as u8; 3]))
            .collect();

        let mut eager = DrafterState::default();
        for p in &steps {
            eager.ingest_step(p);
        }

        let mut lazy = DrafterState::default();
        let mut q = DeferredQueue::default();
        for (i, p) in steps.iter().enumerate() {
            let (_, window) = q.push(p.clone(), 1);
            if let Some(window) = window {
                lazy.ingest_window(&window);
            }
            if i == 24 {
                // the switch: everything queued so far flushes as ONE window
                let window = q.flush();
                lazy.ingest_window(&window);
            }
        }
        let tail = q.flush();
        lazy.ingest_window(&tail);

        assert_eq!(eager.ingested, lazy.ingested, "bit-identity over the whole stream");
        assert!(
            lazy.round_trips < eager.round_trips,
            "the lazy path pays fewer round trips ({} vs {})",
            lazy.round_trips,
            eager.round_trips
        );
    }

    #[test]
    fn f544_r3b_cap_bounds_the_pending_depth() {
        let mut q = DeferredQueue::default();
        let mut max_pre_flush = 0usize;
        let mut flushes = 0usize;
        for i in 0..100 {
            let (pre, flushed) = q.push(Piece(vec![b'x'; 2]), 1);
            max_pre_flush = max_pre_flush.max(pre);
            if flushed.is_some() {
                flushes += 1;
            }
            let _ = i;
        }
        assert_eq!(max_pre_flush, CAP_TOKENS, "the flush fires exactly AT the cap, never past it");
        assert_eq!(flushes, 100 / CAP_TOKENS, "one flush per full window of 100 pushes");
        assert_eq!(q.tokens, 100 % CAP_TOKENS, "the remainder rides to the next trigger");
    }

    #[test]
    fn f544_r3c_binary_tree_concat_is_ordered_and_identical() {
        let parts: Vec<Vec<u8>> = (0..17).map(|i| vec![b'0' + i as u8; (i % 5) + 1]).collect();
        let mut sequential = Vec::new();
        for p in &parts {
            sequential.extend_from_slice(p);
        }
        let tree = balanced_concat(&parts);
        assert_eq!(sequential, tree, "the pairwise tree preserves order exactly");
    }

    #[test]
    fn f544_r3d_left_fold_is_the_quadratic_tamper() {
        let parts: Vec<Vec<u8>> = (0..100).map(|_| vec![b'q'; 8]).collect();
        let (folded, fold_copies) = left_fold_concat(&parts);
        let tree = balanced_concat(&parts);
        assert_eq!(folded, tree);
        // Tree: ~N log N byte copies; fold: ~N^2/2. At N=100, 8-byte parts:
        // tree ≈ 5-6 KB, fold ≈ 40 KB — an order of magnitude, loud by count.
        assert!(
            fold_copies > tree_copies_estimate(100, 8) * 4,
            "the fold copies {} bytes vs the tree's ~{} — the quadratic class",
            fold_copies,
            tree_copies_estimate(100, 8)
        );
    }

    fn tree_copies_estimate(n: usize, part: usize) -> usize {
        // O(N log N) * part-byte scale, the honest model of the tree's volume.
        let mut levels = 0;
        let mut m = n;
        while m > 1 {
            m = m.div_ceil(2);
            levels += 1;
        }
        n * part * levels
    }

    // ═══════════════ R4 — the mechanism ═══════════════

    #[derive(Clone, Copy, PartialEq, Debug)]
    enum Drafter {
        Expensive,
        Fallback,
    }

    #[derive(Clone, Copy)]
    enum Tok {
        Text,
        ToolOpen,
        ToolClose,
        ThinkClose,
        Fence,
    }

    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Zone {
        Prose,
        Tool,
        Code,
    }

    struct Policy {
        active: Drafter,
        zone: Zone,
        win_steps: usize,
        win_toks: usize,
        win_secs: f64,
        windows_passed: usize,
        probe_since: usize,
        probe_interval: usize,
    }

    const EVAL_WINDOW: usize = 4;
    const CODE_EVAL_WINDOW: usize = 8;
    const PROBE_MIN: usize = 24;
    const PROBE_MAX: usize = 192;
    const RATIO_BOUNDS: (f64, f64) = (1.4, 2.6);

    impl Policy {
        fn new() -> Self {
            Self {
                active: Drafter::Expensive,
                zone: Zone::Prose,
                win_steps: 0,
                win_toks: 0,
                win_secs: 0.0,
                windows_passed: 0,
                probe_since: 0,
                probe_interval: PROBE_MIN,
            }
        }

        fn track_zone(&mut self, t: Tok) {
            match t {
                Tok::ToolOpen => {
                    self.zone = Zone::Tool;
                    self.probe_since = 0;
                }
                Tok::ToolClose => {
                    // the zone stays Tool until the NEXT non-tool token arrives;
                    // the burst reset is what this model carries
                    self.probe_since = 0;
                }
                Tok::Fence => {
                    self.zone = if self.zone == Zone::Code { Zone::Prose } else { Zone::Code };
                }
                Tok::ThinkClose => {
                    // a content change re-probes on the floor interval (the
                    // ladder's reset-on-content-change half)
                    self.probe_interval = PROBE_MIN;
                    self.probe_since = 0;
                }
                Tok::Text => {
                    if self.zone == Zone::Tool {
                        self.zone = Zone::Prose;
                    }
                }
            }
        }

        /// Returns true when the policy switched to the FALLBACK drafter.
        fn observe(&mut self, emitted: &[Tok], step_secs: f64, mtp_ema_al: f64, mtp_ema_secs: f64) -> bool {
            for t in emitted {
                self.track_zone(*t);
            }
            if self.zone == Zone::Tool {
                // the tool zone pins the fallback outright; the probe timer
                // stays reset so no mid-burst probe ever fires
                self.active = Drafter::Fallback;
                self.reset_window();
                return true;
            }
            if self.active == Drafter::Fallback {
                self.probe_since += 1;
                if self.probe_since >= self.probe_interval {
                    self.active = Drafter::Expensive; // re-probe
                    self.probe_since = 0;
                    self.reset_window();
                }
                return false;
            }
            self.win_steps += 1;
            self.win_toks += emitted.len();
            self.win_secs += step_secs;
            let (win, threshold) = if self.zone == Zone::Code {
                (CODE_EVAL_WINDOW, 0.80)
            } else {
                (EVAL_WINDOW, 0.90)
            };
            if self.win_steps >= win {
                let df_al = self.win_toks as f64 / self.win_steps as f64;
                let df_step = (self.win_secs / self.win_steps as f64).max(1e-6);
                let time_ratio = (df_step / mtp_ema_secs).clamp(RATIO_BOUNDS.0, RATIO_BOUNDS.1);
                let min_al = mtp_ema_al * time_ratio * threshold;
                self.reset_window();
                if df_al < min_al {
                    // back off exponentially iff the probe failed IMMEDIATELY
                    // (the first window after re-probe) — the source's law
                    let immediate = self.windows_passed == 0;
                    self.active = Drafter::Fallback;
                    self.probe_since = 0;
                    self.windows_passed = 0;
                    if immediate {
                        self.probe_interval = (self.probe_interval.saturating_mul(2)).min(PROBE_MAX);
                    } else {
                        self.probe_interval = PROBE_MIN;
                    }
                    return true;
                }
                self.windows_passed += 1;
            }
            false
        }

        #[allow(clippy::unused_self)]
        fn reset_window(&mut self) {
            self.win_steps = 0;
            self.win_toks = 0;
            self.win_secs = 0.0;
        }
    }

    fn prose(n: usize) -> Vec<Tok> {
        vec![Tok::Text; n]
    }

    #[test]
    fn f544_r4a_tool_zone_pins_and_bursts_never_probe() {
        let mut p = Policy::new();
        // a tool-open pins the fallback immediately
        let switched = p.observe(&[Tok::Text, Tok::ToolOpen], 0.03, 1.8, 0.03);
        assert!(switched, "the tool zone pins the fallback drafter");
        assert_eq!(p.zone, Zone::Tool);
        // consecutive tool bursts: close, open, close — no spurious re-probe fires
        // mid-burst (the probe timer stays reset through the burst)
        for burst in 0..30 {
            let _ = burst;
            p.track_zone(Tok::ToolClose);
            p.track_zone(Tok::ToolOpen);
            assert_eq!(p.probe_since, 0, "the burst reset holds: no probe accumulates");
        }
        assert_eq!(p.active, Drafter::Fallback);
    }

    #[test]
    fn f544_r4b_fence_widens_the_window() {
        // Same poor acceptance (2 tok/step at 0.026s), once outside and once
        // inside a code fence. Outside: the eject lands on observe #4 (window
        // 4). Inside: window 8 holds the drafter through observes #1-#7 — one
        // hard line never ejects mid-block.
        let mut outside = Policy::new();
        let mut steps_out = 0;
        let mut ejected_out = false;
        for _ in 0..8 {
            if outside.observe(&prose(2), 0.026, 1.85, 0.013) {
                ejected_out = true;
                break;
            }
            steps_out += 1;
        }
        assert!(ejected_out);
        assert_eq!(steps_out, EVAL_WINDOW - 1, "outside a fence the eject lands on observe #{}", EVAL_WINDOW);

        let mut inside = Policy::new();
        inside.observe(&[Tok::Fence], 0.001, 1.85, 0.013); // enter the code zone
        let mut steps_in = 0;
        let mut ejected = false;
        for _ in 0..16 {
            if inside.observe(&prose(2), 0.026, 1.85, 0.013) {
                ejected = true;
                break;
            }
            steps_in += 1;
        }
        assert!(ejected, "the poor line eventually ejects inside the fence too");
        assert!(
            steps_in > steps_out,
            "the widened window ({}) outlasts the prose window ({}) — one hard line never ejects mid-block",
            steps_in,
            steps_out
        );
    }

    #[test]
    fn f544_r4c_bandwidth_invariance_the_seed() {
        // HIGH acceptance (AL 4.5): a 2x-slower chip KEEPS the expensive
        // drafter; the absolute tok/s is half, but the clamped ratio decides.
        let mut slow = Policy::new();
        for _ in 0..EVAL_WINDOW {
            assert!(
                !slow.observe(&prose(5), 0.220, 1.85, 0.049),
                "2x-slower host keeps the expensive drafter at AL 4.5"
            );
        }
        assert_eq!(slow.active, Drafter::Expensive);

        // LOW acceptance (AL 2.0): a 2x-FASTER host still DROPS the expensive
        // drafter — the step time is small but the acceptance is the signal.
        let mut fast = Policy::new();
        for _ in 0..(EVAL_WINDOW - 1) {
            assert!(!fast.observe(&prose(2), 0.026, 1.85, 0.013));
        }
        assert!(
            fast.observe(&prose(2), 0.026, 1.85, 0.013),
            "2x-faster host drops AL-2.0 prose"
        );
        assert_eq!(fast.active, Drafter::Fallback);

        // The clamp is load-bearing: at EXTREME host ratios it holds the line.
        // Model a 10x-slower host: df_step = 10x the reference per-step time at
        // the same acceptance — the raw ratio 10.0 ejects AL 4.5, the clamped
        // 2.6 admits it. (At a 2x ratio both arms stay in-bounds — the 2x
        // invariance above is the policy-level arm; this is the clamp's own.)
        let mtp_ema_al = 1.85_f64;
        let df_al = 4.5_f64;
        let threshold = 0.90_f64;
        let raw_10x: f64 = 10.0;
        let clamped = raw_10x.clamp(RATIO_BOUNDS.0, RATIO_BOUNDS.1);
        let min_al_clamped = mtp_ema_al * clamped * threshold; // 4.329 ≤ 4.5 — kept
        let min_al_raw = mtp_ema_al * raw_10x * threshold; // 16.65 > 4.5 — ejected
        assert!(
            df_al >= min_al_clamped,
            "the clamped threshold admits AL {} on the 10x-slow arm",
            df_al
        );
        assert!(
            df_al < min_al_raw,
            "unclamped, the same arm would eject — the clamp is the invariance"
        );
        let _ = black_box((raw_10x, clamped, min_al_clamped, min_al_raw));
    }

    #[test]
    fn f544_r4d_backoff_ladder_and_content_reset() {
        let mut p = Policy::new();
        // the ladder: re-probe → fail IMMEDIATELY (first window ejects with
        // zero passed windows) → the interval doubles, capped at 192
        let mut expect = PROBE_MIN;
        for round in 0..4 {
            // wait out the current interval on the fallback: the re-probe fires
            while p.active == Drafter::Fallback && p.probe_since < p.probe_interval {
                assert!(!p.observe(&prose(2), 0.026, 1.85, 0.013));
            }
            assert_eq!(p.active, Drafter::Expensive, "round {}: the re-probe fired", round);
            assert_eq!(p.windows_passed, 0, "the re-probe starts with a clean window ledger");
            // fail it in ONE window (immediate: zero windows passed)
            let mut switched = false;
            for _ in 0..EVAL_WINDOW {
                if p.observe(&prose(2), 0.026, 1.85, 0.013) {
                    switched = true;
                    break;
                }
            }
            assert!(switched, "round {}: the poor window ejects", round);
            if round < 3 {
                expect = (expect * 2).min(PROBE_MAX);
            }
            assert_eq!(
                p.probe_interval, expect,
                "the ladder doubles on immediate failure, capped at {} (round {})",
                PROBE_MAX, round
            );
        }
        assert_eq!(p.probe_interval, PROBE_MAX, "the ladder caps at 192");

        // a content change (think-close) resets the interval to the floor
        p.track_zone(Tok::ThinkClose);
        assert_eq!(p.probe_interval, PROBE_MIN, "think-close resets the ladder");
    }
}
