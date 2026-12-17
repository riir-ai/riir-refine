//! Batch 547 — the oxil T2 residue pool's R-B row (`entries_180`; Plan 542
//! T3, the staging plan filed at the Batch 544 landing; claim `0341bc2de`).
//! Source: zach0028/oxil @ `6d55885b5cc81beb4a5ec89e7634f7aef266ea13`
//! (Apache-2.0, license verified at Plan 520's T0; re-read first-hand AT THE
//! PIN in a fresh clone this window — the tip has drifted +13 commits past
//! the pin, none of the cited lines moved). One rule: the capture-gating law
//! (dispatch, B−, the staging's own grade — an expensive side-output capture
//! chain is gated by the bounded consumer's RETENTION WINDOW, a capacity
//! predicate, not a consumer-set predicate; the `usize::MAX` default arm is
//! the law's own and the kin `gpu_04` does not carry it). Suggestion-only
//! NotBenchable-by-domain (serving-latency + draft-RAM win metrics on the
//! MLX/Metal host — the dial9/Batch-136 annotation class, not a demotion).
//! Zero-owner greps re-run at claim HEAD `0341bc2de`: {side-output, side
//! output, tap capture, capture-gated, capture gating, retention window,
//! trailing window, windowed capture, `tap_start`, draft RAM, never capture,
//! consumer retains, bounded consumer, total - capacity, loss-support,
//! "retention-window" (the hyphen variant — the r1 REVISE fold)}
//! — zero `rust_perf` rule owners on the CAPTURE-GATING axis; the THREE
//! non-zero hits are the adjacent axes adjudicated compose in-rule:
//! `entries_132`'s own dedup PROSE names "retention window" with no rule
//! behind it (its rule owns reaped-id memory); `entries_28` matches the
//! literal grep (its REGIME lists "retention windows") but owns the
//! REUSE-ADMISSION axis — when a saved windowed state may be REUSED,
//! the threshold re-derived from window semantics; THIS decides whether
//! the capture work runs at all (compose); `entries_131`'s
//! `staleness-scan-bounded-by-store-horizon` is the CLOSEST KIN (matched
//! only by the hyphen variant — the widened grep caught it): THAT clamps
//! a repeated per-step READ scan to the store horizon (a quadratic-term
//! deletion over growing state); THIS gates a one-pass side-output
//! PRODUCTION chain by the consumer capacity, and carries the `usize::MAX`
//! no-consumer default + the advance-without-append arm `entries_131`
//! has neither of (compose); `gpu_04` owns the `kernel_opt` consumer-SET
//! elision — the cite, never an owner.
//! Fixtures: `b547_perf_fixtures.rs` (original Rust CPU twins — no source
//! text pasted; the fix spaces are the re-authored MECHANISMS), compiled
//! AND executed standalone at debug AND -O before entry.

use crate::domains::rust_perf::PerfRule;

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn entries() -> Vec<PerfRule> {
    vec![
        // ── R-B — side-output-capture-gated-on-consumer-retention-window ──
        PerfRule {
            rule_id: "side-output-capture-gated-on-consumer-retention-window".to_string(),
            name: "an expensive side-output capture chain (hidden-state taps, per-layer probe reads, probe materializations) extracted from a live forward pass ONLY for the producer must be gated by the bounded consumer's retention window: compute `tap_start = total - consumer_capacity` ONCE, check the predicate per chunk against the chunk's global END, and extract nothing for chunks that end at or before it — the consumer trims or never reads what was captured outside the window, so the capture work there is dead by construction; with NO bounded consumer the default is `usize::MAX` = \"never capture\", and a chunk that skips capture hands its span to the consumer as an ADVANCE (positions move, nothing appends)".to_string(),
            category: "dispatch".to_string(),
            buggy_code: r#"// NAIVE: the prefill loop extracts the target-layer taps on EVERY
// chunk. The consumer is a sliding-window ring that retains only the
// last `max_ctx` tokens — taps captured for earlier positions are
// trimmed at append (the ring slices off `total - max_ctx` before
// projecting) or never read at all. A 32K-token prefill into a 2K
// window pays the whole capture chain (per-layer tap extraction at
// every tap layer + the mixer pass + the concat) 32K positions worth
// to feed 2K retained rows: ~94% of the capture work is dead.
fn prefill(&self, tokens: &[TokenId], chunk: usize, ring: &mut Ring) -> Result<Tensor> {
    for c in tokens.chunks(chunk) {
        // extract ALWAYS: target-layer slices, mean-axis, mixer, concat
        let (h, taps) = self.forward_tapped(c, &self.tap_layers)?;
        if taps.is_empty() {
            ring.advance(c.len());
        } else {
            self.consumer_append(ring, &taps)?; // trims the pre-window head AFTER the work
        }
    }
    Ok(())
}
"#.to_string(),
            fixed_code: r#"// FIXED: the window start is computed ONCE from the consumer's own
// capacity bound; each chunk checks its global END against it and the
// capture chain runs only inside the retained window. No consumer =
// `usize::MAX` = never capture (a consumer that does not exist
// retains nothing). A skipped chunk still hands its span to the
// consumer as a position ADVANCE — the ring's positions stay
// contiguous in what it APPENDED (the skip-invalidate law owns what
// the advance does to resident state; this rule owns the gate).
fn prefill(&self, tokens: &[TokenId], chunk: usize, ring: Option<&mut Ring>) -> Result<Tensor> {
    let total = tokens.len();
    let tap_start = ring
        .as_ref()
        .map_or(usize::MAX, |r| total.saturating_sub(r.max_ctx()));
    let mut offset = 0usize;
    for c in tokens.chunks(chunk) {
        let end = offset + c.len();
        let need_taps = end > tap_start;
        if need_taps {
            let (h, taps) = self.forward_tapped(c, &self.tap_layers)?;
            if let Some(r) = ring.as_mut() {
                self.consumer_append(r, &taps)?;
            }
            return_ok(h);
        } else {
            let h = self.forward(c)?; // no tap layers, no mixer, no concat
            if let Some(r) = ring.as_mut() {
                r.advance_skipped(c.len()); // positions move, nothing appends
            }
            return_ok(h);
        }
        offset = end;
    }
    Ok(())
}
"#.to_string(),
            context_notes: Some("MECHANISM (serving/dispatch — expensive side-output capture gated on the consumer's retention bound): a forward pass that can extract expensive side outputs (hidden-state taps at target layers, probe reads, per-layer means, mixer passes, concat chains) for a CONSUMER whose capacity is bounded must gate the capture by the consumer's retention window, not run it unconditionally. THE PREDICATE: `tap_start = total - consumer_capacity`, computed ONCE per pass from the consumer's own capacity; per chunk, capture iff the chunk's global END is past `tap_start` (a chunk STRADDLING the boundary captures whole — the consumer trims its pre-window head at append, one slice, not per-position work). THE DEFAULT ARM: no bounded consumer => `usize::MAX` => never capture — the sentinel means \"nothing is retained\", never \"retain everything\"; an unbounded consumer's rows default-map to the same gate (map_or on None), so a caller that has not wired a consumer pays zero capture cost. THE ADVANCE ARM: a chunk that skips capture hands its span to the consumer as a position advance WITHOUT appending — the consumer's appended rows stay contiguous in position; what the advance does to RESIDENT state (clear the window, never bridge the gap) is the skip-span invalidate law's (entries_179, compose — that law owns the invalidation, this law owns the gate that creates the skip). THE ECONOMICS: the capture chain is per-tap-layer slice + mean + mixer + concat — O(total x tap_cost) run unconditionally vs O(capacity x tap_cost) gated; the consumer trims pre-window taps at append ANYWAY (the projection slices off `total - capacity` first), so ungated capture is dead work the consumer discards by construction. REGIME: serving prefill loops feeding bounded consumers (sliding-window draft rings, fixed-capacity probe buffers, windowed context caches); any side-output chain whose consumer trims to a capacity bound. ANTI-REGIMES: an unbounded consumer (it retains everything — capture all; the gate degenerates to always-on); consumers that read per-position taps streaming (no trim — the capture IS the read); captures cheaper than the predicate (a plain clone — gate cost >= saved work). KINSHIPS (compose-cite, adjudicated both directions at claim HEAD): `kernel_opt` gpu_04 `lm-head-loss-positions-only` (the staging's named kin — THAT owns the kernel_opt consumer-SET elision: positions outside the LOSS-SUPPORT SET never produce a loss term, so the vocab-head GEMV + readback + save is gated by a known-before-forward support set; THIS owns the rust_perf consumer-CAPACITY elision: the gate is a RETENTION BOUND on a serving consumer, not a loss-support set, the skipped work is a tap capture chain not a head GEMV, and the usize::MAX default arm is this law's own — gpu_04 has no consumer-absent arm; a serving stack can carry both: loss-support gates the training head, retention gates the serving taps, neither substitutes); `entries_179` position-carrying-windowed-cache-skip-span-invalidates-never-bridges (the skip arm's consumer-side twin — THAT owns what an un-appended span does to resident window state (clear + advance, never bridge); THIS owns the capture-gate that decides WHICH spans go un-appended; compose: the gate creates the skip, the invalidation makes the skip safe); `entries_132` reaped-id-retention-exceeds-peer-timeout (a retention bound on a REMEMBERED ID — that law sizes how long a reaped id stays remembered; THIS sizes WHICH positions get captured into a retained window — both are capacity-bounded retention decisions on serving state, different stores); `entries_131` staleness-scan-bounded-by-store-horizon (the CLOSEST KIN, the r1 REVISE fold — compose, adjudicated both directions: THAT clamps a repeated per-step READ scan to the store horizon — a quadratic-term deletion over growing state, every position a read the scanner can no longer act on; THIS gates a ONE-PASS side-output PRODUCTION chain by the consumer's capacity — the capture is produced once per chunk, never repeated per step, and the dead work is production+projection the consumer trims anyway; `entries_131` carries neither the usize::MAX no-consumer default arm nor the advance-without-append arm, THIS carries neither the per-step repetition nor the read-count instrument — a horizon-clamped scanner feeding a capture loop can carry both laws and neither covers the other's obligation); `entries_28` reuse-admission-threshold-must-equal-window-semantics (compose — THAT decides when a SAVED windowed state may be REUSED, the admission threshold re-derived from the window semantics; THIS decides whether the capture work runs at all — an admission law downstream of the retention window vs a production law upstream of it, compose); gpu_10 snapshot-guard (a consumer-SET walk guard — the set axis, cited never merged); entries_156 coalesced-readback-ring (batching the readback TRANSPORT — this elides the capture WORK; adjacent). ZERO-OWNER GREPS at claim HEAD `0341bc2de` (widened at pre-reg r1 REVISE per the reviewer's dedup re-run): {side-output, side output, tap capture, capture-gated, capture gating, retention window, \"retention-window\" (the hyphen variant — it catches entries_131 the space-only grep missed), trailing window, windowed capture, tap_start, draft RAM, never capture, consumer retains, bounded consumer, total - capacity} zero rust_perf rule owners on the CAPTURE-GATING axis; the THREE non-zero hits all adjudicated compose in the KINSHIPS block (entries_132's dedup PROSE names \"retention window\" with no rule behind it — its rule owns reaped-id memory; entries_28 matches the literal grep, owns the REUSE-ADMISSION axis; entries_131 is the closest kin, owns the per-step READ-scan clamp; gpu_04's \"loss positions\" is the kernel_opt consumer-SET axis, the compose-cite above). Suggestion-only NotBenchable-by-domain (serving-latency + draft-RAM win metrics on the MLX/Metal accelerator host; the fixture prices the CPU-side twin: capture-call counts, not wall-clock). SOURCE: zach0028/oxil @ `6d55885b5cc81beb4a5ec89e7634f7aef266ea13` (Apache-2.0; quotes read first-hand at the pin; the pin is 13 commits behind tip, none of the cited lines moved). THE IN-SOURCE SITES (qwen4/dflash_taps.rs:201-224, the doc verbatim: 'Prefills `tokens` in `chunk_size` steps, capturing `DFlash2` target taps ONLY for the trailing `<= sliding_window - block_size` tokens so long prefills stay `O(1)` in draft RAM.' — the predicate: `let tap_start_global = total.saturating_sub(ring.max_ctx_tokens());` then per chunk `let need_taps = end > tap_start_global;` gating `tap_ids` between `&dflash.config().target_layer_ids` and `&[]`, the untapped arm `ring.advance_skipped_prefix(end - offset)`; the delta-path twin qwen4/hot_session.rs:76-78: `let dflash_tap_start = dflash_ctx.as_ref().map_or(usize::MAX, |(_, r)| { total_tokens.saturating_sub(r.max_ctx_tokens()) });` — the usize::MAX default = no dflash consumer wired => never capture — and forward_delta_slice's `sub_end_global > *tap_start` per sub-step gate; the trimmed consumer side dflash.rs append_context_hidden_lazy: `let skip = n_total.saturating_sub(ring.max_ctx_tokens);` slices the taps BEFORE projection — captured-but-trimmed taps would have been dead at the projection too, the gate moves the elision to the extraction). Fixture: `b547_perf_fixtures.rs` f547_r1_* (the gate arm, the straddle arm, the usize::MAX default arm, the compose distinctness arm). Plan 542 / Batch 547.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
