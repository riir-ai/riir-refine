//! Batch 544 — the oxil distill `rust_perf` half (`entries_177`; Plan 520; Research 520
//! the controlling record, verdict gate `cb52cbc9` r1 REVISE → r2 AGREE at staging;
//! landing admission verdict session `6a3644e8` r1 AGREE — pre-registered set only,
//! the 16 T2 residue candidates staged to `.plans/542_oxil_t2_residue_staging.md`).
//! Source: zach0028/oxil @ `6d55885b5cc81beb4a5ec89e7634f7aef266ea13` (Apache-2.0,
//! in-tree license verified at T0 2026-12-14; re-verified at the authoring window —
//! the pin is an ANCESTOR of HEAD, 13 commits drifted, and of the authoring-relevant
//! files ONLY `kernels_hc_l8.cpp` moved; no rule here cites it, the drift is
//! harmless by record). R3 = the deferred-drafter-state-sync law (concurrency);
//! R4 = the content-zone bandwidth-invariant drafter-selection law (dispatch) +
//! the backoff-ladder FACE on `entries_145`. Both suggestion-only
//! NotBenchable-by-domain (Metal/Apple-Silicon serving-latency win metrics — the
//! dial9/Batch-136 annotation class, not a demotion; the GOAT criterion fails for
//! a DOMAIN reason). Dedup re-verified at the landing HEAD (T1, this batch):
//! {lazy sync, catch-up, deferred flush, tree concat, binary concat +
//! `entries_14/entries_08`} and {selection, bandit, backoff, invariant ratio +
//! `entries_145/entries_108/entries_14`} — the non-zero hits are different senses
//! (WAL catch-up cursors `entries_81/102/167`; thread backoff budgets
//! `entries_132/133/56`; page-boundary prose `gpu_183/203`), zero owners of THESE axes.
//! Fixtures: `b544_perf_fixtures.rs` (original Rust CPU twins — the fixture law;
//! no source text pasted; the fix spaces are the re-authored MECHANISMS).
//!
//! Faces this batch folds (count-neutral, on their OWNERS):
//! - F1 → `kernel_opt::pre-rotate-once-exploit-orthogonality` (`entries_gpu_01)`:
//!   the TQ4 KV-cache-side instance + the `TurboQuant` upstream cite + the Issue-1328
//!   demotion corroboration.
//! - F2 → sec `fp16-subnormal-product-power-of-two-rescale` (`entries_02)`: the
//!   bf16-scale-dtype axis instance (scale EXPONENT RANGE, adjudicated adjacent).
//! - F3 → `kernel_opt::verify-row-tiles-share-loaded-weight-panel` (`entries_gpu_04)`:
//!   the HC L=8 weight-outer decode instance.
//! - F4 → `silent-measurement-expiry-reprobe-backoff` (`entries_145)`: the drafter
//!   re-probe ladder 24→48→96→192 as the positive instance.
//! - T6 → the R2 adjudication recorded on `kernel_opt`'s certified-prefilter genus
//!   (face-or-nothing per the pre-registration; outcome: face with both halves
//!   folded as cites — see `entries_gpu_158`'s face note).

use crate::domains::rust_perf::PerfRule;

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn entries() -> Vec<PerfRule> {
    vec![
        // ── R3 — deferred-drafter-state-sync (the B− lead) ──
        PerfRule {
            rule_id: "deferred-drafter-state-sync".to_string(),
            name: "a stream with TWO interchangeable accelerators syncs the INACTIVE one's state lazily: per-step state pieces queue in bounded per-drafter buffers (each capped in TOKENS, the shared unit of both cost and memory), and ONE batched catch-up flush drains a whole window at the switch point, the stop point, or the cap — never per step".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r#"// NAIVE: two drafters alternate on one stream; every step feeds BOTH
// state paths, so the inactive drafter pays a full ingest round trip per
// step while it emits nothing. Under 100+ steps the ingest count and the
// per-step concat copies dominate the drafter's own compute.
for tok in stream {
    let h = target.forward(tok)?;
    active.sync_state(h)?;            // the active drafter's state
    inactive.ingest(h)?;              // the inactive one pays EVERY step
    inactive.ingest_token(tok)?;
}
"#.to_string(),
            fixed_code: r#"// FIXED: defer the inactive side. Per step, PUSH the state pieces into
// bounded buffers; flush as ONE batched ingest only at (a) a drafter
// switch, (b) the stream's stop, or (c) a token cap. The flush re-joins
// the window with a BALANCED BINARY-TREE concat (pairwise halves at each
// level), never a left fold — 100+ parts cost O(N) copies, not O(N^2).
fn defer_or_flush(
    pending: &mut Vec<Piece>, pending_tokens: &mut usize, tok: Token, piece: Piece,
    switched: bool, stop: bool, cap_tokens: usize,
) -> Option<Flush> {
    pending.push(piece);
    *pending_tokens += tok.len();
    if switched || stop || *pending_tokens >= cap_tokens {
        let window = balanced_concat(pending); // pairwise tree, order preserved
        pending.clear();
        *pending_tokens = 0;
        return Some(Flush(window));
    }
    None
}

fn balanced_concat(parts: &[Vec<u8>]) -> Vec<u8> {
    let mut level: Vec<&[u8]> = parts.iter().map(|p| p.as_slice()).collect();
    while level.len() > 1 {
        let mut next = Vec::with_capacity(level.len().div_ceil(2));
        let mut it = level.into_iter();
        while let Some(a) = it.next() {
            match it.next() {
                Some(b) => {
                    let mut joined = a.to_vec();
                    joined.extend_from_slice(b);
                    next.push(joined);
                }
                None => next.push(a),
            }
        }
        level = next;
    }
    level.into_iter().next().unwrap_or_default().to_vec()
}
"#.to_string(),
            context_notes: Some("MECHANISM (serving/concurrency — mid-stream accelerator switching): one stream runs TWO interchangeable drafters (a block-diffusion drafter and a single-token drafter) and switches between them mid-generation on a content-zone policy. While drafter A is active, drafter B still needs every step's state (hidden states / KV taps) to stay catch-up-able — but B emits nothing, so paying B's ingest round trip PER STEP is pure overhead. THE LAW: defer the inactive side into per-drafter bounded buffers, flush as ONE batched catch-up ingest at the three trigger points (switch, stop, cap), and size the caps in TOKENS — the unit both the memory and the batched-ingest cost scale with — never in pieces. THE CONCAT HALF (rides this rule's notes, never its own rule): the flush re-joins the window with a balanced binary-tree pairwise reduction, not a left fold — a left fold copies part 1 once per level, O(N^2) bytes over 100+ deferred steps; the pairwise tree is O(N log N) copies at O(log N) depth and PRESERVES ORDER (left-to-right leaves), which bit-identity requires. TRIGGERS: switch (the just-deactivated side must be caught up before it can serve again), stop (session end flushes everything so the next turn starts consistent), cap (the token bound — 1024/512 in the source — bounds both the deferred memory and the single flush's latency). Regime: any stream with interchangeable consumers whose inactive state arrives per-step (multi-drafter speculative decoding, dual-model scoring, shadow-path sampling). ANTI-REGIMES: a single consumer (nothing to defer — sync directly); consumers whose ingest cannot batch (a per-piece API — the defer is unimplementable, say so); state whose ingest order affects the result ACROSS the switch boundary in a way the window order cannot reproduce (verify order-sensitivity first — the concat is order-preserving but the INGEST must treat the window as one contiguous span). Suggestion-only NotBenchable-by-domain: the win metric is serving-loop overhead on the accelerator host (round trips + concat copies), never a CPU-Pareto axis. SOURCE: zach0028/oxil @ `6d55885b5cc81beb4a5ec89e7634f7aef266ea13` (Apache-2.0, in-tree license verified at T0; quotes read first-hand at the pin; the pin is an ancestor of HEAD and no cited line moved). THE IN-SOURCE SITES (adaptive_policy.rs + adaptive_spec.rs): the caps verbatim — `pub(super) const MAX_DEFERRED_MTP_TOKENS: usize = 1_024;` (:31) / `pub(super) const MAX_DEFERRED_DFLASH_TOKENS: usize = 512;` (:33) — the queue struct `pub(super) struct DeferredSync {` (:226) with the batched flushes `flush_mtp`/`flush_dflash` (:243/:260) whose body is ONE concat + ONE ingest (`let cat = concat_seq_axis1(backend, &self.mtp_hiddens)?;` :253 → `mtp_state.ingest_prefill_substep(..., &cat, &self.mtp_tokens)?;` :254); the per-step defer pushes (adaptive_spec.rs:90-95 `deferred.dflash_taps.push(taps);` / `deferred.mtp_hiddens.push(h_out);` / `deferred.mtp_tokens.push(cur_tok);`); the three triggers in one predicate (adaptive_spec.rs:197-198 `if stop || switched || deferred.mtp_tokens.len() >= MAX_DEFERRED_MTP_TOKENS { deferred.flush_mtp(...)?; }`); the concat comment verbatim (adaptive_policy.rs:282 `// Balanced binary-tree reduction avoids O(N^2) copies when flushing 100+ deferred steps.`). KINSHIPS (compose-cite, adjudicated both directions at T1 HEAD): entries_14 `snapshot-seam-release` (TensorFold B200 — N streams share ONE drafter and release-at-handoff; THAT owns the release seam across streams, THIS owns the lazy catch-up of one stream's INACTIVE drafter — adjacent-DISTINCT); entries_08 `deferred-command-flush-hoist-out-of-batch-loop` (the batch-the-barrier family — THAT hoists device-command flushes out of a hot loop, THIS batches a state ingest at a serving-state boundary; the batch-the-work shape is shared, the surfaces disjoint); entries_02 buffer-reuse (cited). The T2 residue atoms `commit-width-keyed-on-consumer-emission` and the position-window skip-invalidate are the SAME drafter-state neighborhood — staged beside this rule in `.plans/542_oxil_t2_residue_staging.md` as faces-on-R3 candidates, never near-duplicate rules (the landing verdict's condition 4). Fixture: `b544_perf_fixtures.rs` (original CPU twins: the defer-flush equivalence bit-identity, the cap arm, the binary-tree vs left-fold copy count, the O(N^2) tamper). Plan 520 / Research 520 / Batch 544.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R4 — content-zone-bandwidth-invariant-drafter-selection ──
        PerfRule {
            rule_id: "content-zone-bandwidth-invariant-drafter-selection".to_string(),
            name: "a draft-accelerator selector keyed on CONTENT ZONES routes inside the zone data itself (a tool-call zone pins the fallback drafter; a code zone widens the evaluation window and tightens the switch threshold), and the switch compares DIMENSIONLESS throughput — accepted-length-per-second vs accepted-length-per-second, both arms measured on the SAME stream — with the cross-model time ratio CLAMPED to fixed bounds, so the policy fires on content shape, never on chip speed".to_string(),
            category: "dispatch".to_string(),
            buggy_code: r#"// NAIVE (two defects in one selector): the switch compares WALL seconds
// of accepted tokens per drafter — an absolute throughput — and the
// content zones are invisible to it. On a faster chip the expensive
// drafter always wins wall-time even on low-acceptance prose; inside a
// tool-call burst one bad evaluation window ejects it mid-burst.
fn pick(emitted: &[Tok], df_secs: f64, mtp_secs: f64) -> Drafter {
    if df_secs < mtp_secs { Drafter::Expensive } else { Drafter::Fallback }
    // no zone tracking; no window widening; no ratio clamp
}
"#.to_string(),
            fixed_code: r#"// FIXED: (1) zones track from the EMITTED tokens (a tool-open pin forces
// the fallback and the probe timer resets inside/around tool bursts; a
// code fence widens the evaluation window and tightens the threshold);
// (2) the switch compares dimensionless RATES: (emitted/steps)/secs per
// arm, with the cross-arm time ratio clamped to fixed bounds so a 2x
// slower or faster host cannot flip the decision — content shape decides.
const EVAL_WINDOW: usize = 4;
const CODE_EVAL_WINDOW: usize = 8;
const RATIO_BOUNDS: (f64, f64) = (1.4, 2.6);

fn observe(&mut self, emitted: &[Tok], step_secs: f64, mtp_ema_al: f64, mtp_ema_secs: f64) -> bool {
    for t in emitted { self.track_zone(*t); }          // tool pin + fence widen (below)
    self.win_steps += 1;
    self.win_toks += emitted.len();
    self.win_secs += step_secs;
    if self.win_steps >= if self.in_code { CODE_EVAL_WINDOW } else { EVAL_WINDOW } {
        let df_al = self.win_toks as f64 / self.win_steps as f64;
        let df_step = (self.win_secs / self.win_steps as f64).max(1e-6);
        let time_ratio = (df_step / mtp_ema_secs).clamp(RATIO_BOUNDS.0, RATIO_BOUNDS.1);
        let min_al = mtp_ema_al * time_ratio * self.threshold();
        self.reset_window();
        if df_al < min_al { self.switch_backoff(); return true; }
    }
    false
}
"#.to_string(),
            context_notes: Some("MECHANISM (dispatch — drafter selection policy): two properties make the selector robust. (1) CONTENT ZONES route: the emitted token stream is classified as it streams (a tool-call zone, a code-fence zone), and the zone state feeds three levers — a tool-call zone pins the fallback drafter outright (the low-acceptance-rate zone never justifies the expensive drafter; the probe timer RESETS inside and across parallel tool bursts so consecutive tool calls never trigger a spurious mid-burst probe of the expensive drafter), a code-fence zone widens the evaluation window (4→8 windows in the source) and tightens the switch threshold (0.90→0.80 ratio) so one hard line never ejects the drafter mid-block, and a think-close/code-open event resets the re-probe interval to its floor (content CHANGE re-probes immediately, elapsed quiet time backs off). (2) THE COMPARISON IS DIMENSIONLESS: the switch weighs accepted-length-per-second vs accepted-length-per-second — both arms measured on the same stream — with the cross-arm time ratio CLAMPED to fixed bounds (1.4, 2.6 in the source; the L1 fallback posture carries its own bounds 1.8, 4.0). The clamp is the load-bearing half: without it, absolute chip speed leaks into the decision (a 2x-faster host keeps the expensive drafter on low-acceptance prose because wall-time still wins; a 2x-slower host ejects it despite high acceptance). With the clamp, the policy is hardware-bandwidth-invariant BY CONSTRUCTION — the source's own test pins both arms: a 2x-slower chip keeps the expensive drafter at AL 4.5, a 2x-faster chip drops AL-2.0 prose. THE BACKOFF LADDER (24→48→96→192, doubling on immediate first-probe failure, capped, reset on content change) is a FACE on rust_perf `silent-measurement-expiry-reprobe-backoff` (entries_145, Batch 481) — x2-clamped re-probe with reset-on-stand is that law in the drafter surface, positive instance; folded THERE, count-neutral, never re-owned here. Regime: any selector choosing between a high-quality/high-cost and a cheap/degradable execution path on streaming content (drafter selection, decoder-tier routing, model-tier escalation). ANTI-REGIMES: single-path systems (nothing to select); selection whose arms cannot both be measured online (an offline benchmark decides — no EMA to feed); zones that require re-tokenization to detect (the zone must be readable from the emitted stream itself). Suggestion-only NotBenchable-by-domain (the win metric is decode throughput on the accelerator host under content shifts — no CPU-Pareto axis). SOURCE: zach0028/oxil @ `6d55885b5cc81beb4a5ec89e7634f7aef266ea13` (Apache-2.0, quotes read first-hand at the pin; ancestor-of-HEAD drift touches no cited line). THE IN-SOURCE SITES (adaptive_policy.rs): the zone levers — `DFLASH_EVAL_WINDOW` 4 / `DFLASH_CODE_EVAL_WINDOW` 8 (:24-27, `/// Wider evaluation window inside fenced code blocks so one hard line never ejects DFlash2.` :26), `MTP_REPROBE_MIN_INTERVAL` 24 / `MTP_REPROBE_MAX_INTERVAL` 192 (:28/:30), the dimensionless-ratio comment verbatim (:87-89 `// Hardware-agnostic prior: expected fallback accepted tokens/step (1 + acc or 1.0).` / `// Throughput comparison uses dimensionless (df_al / df_secs) vs (fb_al / fb_secs)` / `// so switching works identically on M1 Pro, loaded M1 Max, and M3 Ultra.`), the bounds `Self::with_fallback(first_tok, mtp_ema_al, DEFAULT_STEP_TIME_RATIO, (1.4, 2.6))` (:71), the tool-burst reset comment (:156-157 `// Reset probe timer inside/across parallel <tool_call>...</tool_call>\\n<tool_call>` / `// bursts so consecutive tool calls never trigger a spurious mid-burst DFlash2 probe.`), the clamp in the switch (`(df_step_secs / m).clamp(self.ratio_bounds.0, self.ratio_bounds.1)` then `let min_df_al = self.mtp_ema_al * time_ratio * ratio;` :141-145), the backoff (`(self.mtp_reprobe_interval.saturating_mul(2)).min(MTP_REPROBE_MAX_INTERVAL)` in `switch_to_mtp`), and the invariance test `adaptive_policy_is_hardware_bandwidth_invariant` (:364-379, both 2x arms as recorded). KINSHIPS: the specdec-gate family (gpu_161 R4/R5/R6 — acceptance-METRIC gates; THIS owns the SELECTION axis, compose-cite); entries_108 `prompt-class...` disclosure (prompt-class metadata, not stream-zone routing — distinct); entries_14 snapshot seam (state handoff, not selection — the R3 kinship carries that edge). The verdict session `6a3644e8` r1 AGREE (2026-12-17, the landing admission round): pre-registered set only; the 16 T2 residue candidates staged. Fixture: `b544_perf_fixtures.rs` (original CPU twins: the zone-transition state machine, the clamp arm, the bandwidth-invariance seed — 2x-slow keeps / 2x-fast drops — and the backoff ladder arm). Plan 520 / Research 520 / Batch 544.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
