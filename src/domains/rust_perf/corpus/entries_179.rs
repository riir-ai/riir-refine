//! Batch 546 — the oxil T2 residue pool's R-A + R-C rows (`entries_179`; Plan 542
//! T2, the staging plan filed at the Batch 544 landing; claim `c0d2f097`). Source:
//! zach0028/oxil @ `6d55885b5cc81beb4a5ec89e7634f7aef266ea13` (Apache-2.0, license
//! verified at Plan 520's T0; re-read first-hand AT THE PIN in a fresh detached
//! clone this window — the tip has drifted +13 commits past the pin, none of the
//! cited lines moved). R1 = the commit-width law (concurrency, B−, the staging's
//! face-on-R3 candidate adjudicated RULE at authoring: the kinship note's own
//! `entries_177` text pre-declared both atoms as faces-on-R3 candidates and the
//! adjudication held them DISTINCT — R3 defers the INACTIVE side's state sync
//! (pays later, one batched flush), R1 truncates the ACTIVE side's commit width
//! (pays less, never); the stop boundary is shared, the mechanisms are opposite
//! directions). R2 = the skip-span window law (concurrency/correctness-bearing,
//! B− — adjudicated RULE on the same grounds: no deferral component, a positional
//! integrity law). Suggestion-only NotBenchable-by-domain both (serving-latency /
//! correctness win metrics on the accelerator host — the dial9/Batch-136
//! annotation class, not a demotion). Zero-owner greps re-run at claim HEAD
//! `c0d2f097`: {commit-width, emission-keyed, keep = emitted, truncate state
//! commit, commit keyed on consumer, rope gap, `advance_skip`, skipped prefix,
//! skip-span invalidate, window bridges} — zero rule owners; the non-zero hits
//! are adjacent axes, adjudicated compose (in-rule). The kinship note's
//! face-or-rule call is discharged HERE, per-row, at full attention. Fixtures:
//! `b546_perf_fixtures.rs` (original Rust CPU twins — no source text pasted; the
//! fix spaces are the re-authored MECHANISMS), compiled AND executed standalone
//! at debug AND -O before entry.

use crate::domains::rust_perf::PerfRule;

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn entries() -> Vec<PerfRule> {
    vec![
        // ── R1 — commit-width-keyed-on-consumer-emission (the R-A row) ──
        PerfRule {
            rule_id: "commit-width-keyed-on-consumer-emission".to_string(),
            name: "a batched speculative producer keys its STATE-commit width on what the CONSUMER actually emitted, never on what verification accepted: stream the block to the consumer first, count the emitted prefix, and commit exactly `emitted + 1` rows — so a mid-block stop (EOS, client stop, buffer refusal) truncates the state commit instead of persisting rows the consumer will never read".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r#"// NAIVE: the state commit keys on VERIFICATION acceptance. The whole
// verified block is committed to the KV cache / state ledger before the
// consumer has spoken — so a stop at draft 2 of 8 persists six rows of
// cache writes, tap slices, and ledger appends that the next turn can
// never resume from (the session diverges at the stop point anyway).
let (accepted, bonus) = verify_chain(&drafts, &target)?;
for &d in &drafts[..accepted] {
    on_token(d)?;                    // consumer sees them one by one
}
on_token(bonus)?;
model.commit_state(&cache, accepted + 1)?;   // commits the FULL accepted
                                             // block even after a stop
"#.to_string(),
            fixed_code: r#"// FIXED: emit first, commit second, width = emitted + 1. The loop
// counts exactly how many rows the consumer accepted and stops at the
// first refusal; the commit then persists `emitted + 1` rows (the last
// one being the bonus/fix token that terminates the block), and the
// post-stop remainder is never written. The taps slice and the committed
// ledger ride the SAME width — one truncation, not three.
let (accepted, bonus) = verify_chain(&drafts, &target)?;
let mut stop = false;
let mut emitted = 0usize;
for &d in &drafts[..accepted] {
    if !on_token(d) {
        stop = true;
        break;
    }
    emitted += 1;
}
if !stop && !on_token(bonus) {
    stop = true;
}
let keep = emitted + 1;              // the commit width the consumer earned
model.commit_state(&cache, keep)?;   // truncated on a mid-block stop
ledger.extend(&rows[..keep]);
taps.slice_to(keep);
"#.to_string(),
            context_notes: Some("MECHANISM (serving/concurrency — speculative batch commit): a producer that verifies K candidates in one batched step then streams them to a consumer must ORDER the two halves so the consumer's emission decides the commit width. THE LAW: emit-then-commit, `keep = emitted + 1`, and every state write (KV rows, tap slices, ledger appends, ring entries) rides the SAME truncated width. THE EMISSION COUNT IS THE BUDGET: a mid-block stop at row i means the consumer saw i rows and the session's next turn branches at i+1 — committing rows past that point writes state the consumer can never resume from, and the write cost (cache rows + tap slice + ledger copy) scales with the whole verified block, not the emitted prefix. THE +1: the terminating row (bonus or fix token) is emitted whenever the loop did NOT stop, and it is the row the next turn continues from — hence `emitted + 1`, never `accepted + 1` and never `emitted`. THE STOP ARM IS THE PRODUCT: on a full-emit round the widths coincide (`keep == accepted + 1`) and the law is free; on a stop the law deletes the post-stop state work AND keeps the session aligned. THE TAPS RIDER: hidden-state taps sliced to the same width keep the auxiliary ring identical to the committed rows — a wider slice silently desynchronizes the ring from the cache. REGIME: batched speculative verify→emit loops (MTP / draft-block serving), any producer whose state commit follows a streamed emission the consumer can refuse mid-block. ANTI-REGIMES: a consumer that cannot stop mid-block (the widths always coincide — the law degenerates to `accepted + 1`, keep it simple); state writes whose cost is fixed regardless of width (nothing to truncate); a consumer whose refusal is transient (the rows may be re-emitted — that is a retry, re-verify, do not commit past the refusal). FACE-OR-RULE ADJUDICATION (the B544 verdict's condition 4, discharged): `entries_177` `deferred-drafter-state-sync` pre-declared this atom a face-on-R3 candidate; adjudicated RULE — R3 defers the INACTIVE drafter's state sync into bounded buffers and pays it later as one batched flush at switch/stop/cap; THIS truncates the ACTIVE side's commit width and never pays the discarded rows at all. Shared: the stop boundary. Opposite directions: defer-then-pay-once vs emit-then-commit-less. A face here would lose the commit-width law (the width arithmetic, the +1, the all-writes-ride-one-width rider) — none of which R3 carries. Suggestion-only NotBenchable-by-domain (serving-loop win metric on the accelerator host; the fixture prices the CPU-side twin). SOURCE: zach0028/oxil @ `6d55885b5cc81beb4a5ec89e7634f7aef266ea13` (Apache-2.0; quotes read first-hand at the pin; the pin is 13 commits behind tip, none of the cited lines moved). THE IN-SOURCE SITES (qwen4/dflash_decode.rs:155-177, the comment verbatim: 'Emit to `on_token` BEFORE committing so mid-block EOS/stop rolls back any post-EOS draft tokens and keeps `HotSession` 100% aligned for Turn 2 `hot_live`!' — then `let keep = emitted_drafts + 1; model.commit_verify_state(backend, target_cache, verify_state, keep)?; committed_tokens.extend_from_slice(&verify_toks[..keep]);` + the taps slice `backend.slice(&taps, &[0, 0, 0], &[1, to_i32(keep)?, tap_width])` riding the same width; the L1 variant qwen4/dflash_adaptive_l1.rs:133-162 carries the same law plus the stop-aware tap append — `if stop { append_context_hidden } else { append_context_hidden_lazy }` — the eager/lazy split keyed on the same stop flag). KINSHIPS (compose-cite, adjudicated both directions at claim HEAD): `entries_177` deferred-drafter-state-sync (above); entries_65 `token-batch-cursor-handover` (the staging plan's own named stop-boundary kin — THAT owns the DISPATCH amortization axis: the consumer is re-entered and the stop action re-checked per item vs per batch, and the `stop-after-consumed` abort applies at the BATCH boundary, leaving no state commit behind it; THIS owns what the honoured stop does to PERSISTED state — the commit width, the +1 resume row, the one-width rider across cache rows/ledger/taps; compose both directions: entries_65 fixes WHERE the stop is honoured and how often it is checked, THIS fixes how wide the resulting state commit is — a stream can carry both and neither covers the other's obligation); entries_174 write-locality-until-outcome (THAT relocates draft writes to scratch and folds once on the outcome — a WHERE-to-write law; THIS keys HOW MANY rows to write — adjacent, compose); entries_13 prompt-cache mid-chunk keep (THAT cuts a cache ENTRY at the resume-reachable prefix — a cross-turn cache economy; THIS truncates a within-round commit — different axis); entries_gpu_183 partial-accept state ring (adjacent scheduler plane — the verify-side state, compose). ZERO-OWNER GREPS at claim HEAD `c0d2f097`: {commit-width, commit_width, emission-keyed, consumer emission, keep = emitted, truncate state commit, commit keyed on consumer, emitted_drafts, stop-after-consumed, consumed prefix, token-batch} zero rule owners on the COMMIT-WIDTH axis (entries_65 owns the stop-at-batch-boundary DISPATCH axis, adjudicated compose above). Fixture: `b546_perf_fixtures.rs` f546_r1_* (the width arithmetic incl. the stop arm, the +1 pin, the all-writes-ride-one-width rider, the align tamper). Plan 542 / Batch 546.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R2 — position-carrying-windowed-cache-skip-span-invalidates-never-bridges (the R-C row) ──
        PerfRule {
            rule_id: "position-carrying-windowed-cache-skip-span-invalidates-never-bridges".to_string(),
            name: "an incremental cache whose rows carry GLOBAL positions must treat a skipped span as a hard boundary: when the producer advances past a span it will not append (a prefix skip, an out-of-window rewind), it clears the resident window and resets the resident length while ADVANCING the position counter — a live window never bridges the un-appended gap, because the cached rows' positional identity would disagree with every position after the skip".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r#"// NAIVE: the skip advances the position but keeps the window.
// The resident rows were appended at positions p0..p1; the next append
// lands at p0 + skip. Attention over (stale rows @ p0..p1, fresh rows @
// p0+skip..) reads positional encodings that disagree with the true
// sequence — every query after the skip scores against rows whose
// RoPE offset no longer matches their slot in the window.
fn skip_prefix(&mut self, skipped: usize) {
    self.seq_pos += skipped;        // the counter moves
    // the window stays: ctx_len rows of stale positional identity
}
"#.to_string(),
            fixed_code: r#"// FIXED: the skip invalidates. Zero skipped spans return early (the
// common no-op); a real skip clears EVERY layer's resident rows and
// resets the resident length, then advances the position counter — the
// next append starts a clean window at the post-skip position, so
// positional identity is coherent by construction.
fn skip_prefix(&mut self, skipped: usize) {
    if skipped == 0 {
        return;
    }
    for slot in &mut self.layers {
        slot.keys = None;
        slot.values = None;
    }
    self.ctx_len = 0;
    self.seq_pos = self.seq_pos.saturating_add(skipped);
}
"#.to_string(),
            context_notes: Some("MECHANISM (serving/concurrency — CORRECTNESS-bearing, the perf angle is the avoidance of a worse fallback): an incremental sliding-window cache keyed on global position serves attention over (resident rows, next appends). When the producer skips a span it will NOT append (a prompt prefix outside the window, a rewind-and-skip), the position counter must advance but the resident rows cannot stay: they were built at pre-skip positions, and attention after the skip would score fresh queries against rows whose positional encodings no longer match their window slots — silent quality corruption, never a crash. THE LAW: clear the resident window (every layer) + reset the resident length, THEN advance the counter; the next append starts a clean window at the post-skip position. THE ZERO ARM: `skipped == 0` returns before touching anything — the skip path must be free on the common no-op, or callers will stop calling it. THE SATURATING COUNTER: the position advance saturates (`saturating_add`) — a skip that would overflow ends the usable range rather than wrapping into stale identity. THE DOC RIDE-ALONG: the invalidation's contract ('the ring never bridges an un-appended RoPE gap') belongs IN the method doc, not a comment — the next reader must see why the window dies. REGIME: position-keyed incremental caches over a producer that can skip spans (sliding-window KV rings behind speculative verify, streaming attention windows, positional ring buffers fed by a skipping producer). ANTI-REGIMES: caches keyed on LOCAL offsets that move with the window (a skip re-bases the offset — no stale identity); producers that cannot skip (the path is dead); caches whose rows carry no positional encoding (content-only rings — nothing to invalidate). CORRECTNESS-FIRST POSTURE: the perf contribution is avoiding the two worse repairs — re-prefilling the whole post-skip span (paying the skip's compute twice) or appending gap-bridged rows and corrupting attention silently. NotBenchable-by-domain (a correctness law with a serving-latency angle; the dial9/Batch-136 annotation class). SOURCE: zach0028/oxil @ `6d55885b5cc81beb4a5ec89e7634f7aef266ea13` (Apache-2.0; quotes read first-hand at the pin). THE IN-SOURCE SITE (qwen4/dflash_config.rs:263-275, the doc verbatim: 'Advances `seq_pos` without appending KVs for prefix spans older than the sliding window.' / 'Clears any previously resident KV slices so the ring never bridges an un-appended `RoPE` gap.' — the body: the zero arm, the per-layer `slot.keys = None; slot.values = None;`, `self.ctx_len = 0;`, `self.seq_pos = self.seq_pos.saturating_add(skipped_tokens);`). KINSHIPS (compose-cite, adjudicated both directions at claim HEAD): `entries_20` prompt-cache-canonical-interval-keys (the STORED-STATE identity law — what a cache entry may claim to cover; THIS is the live-ring corollary — what a RESIDENT window may keep spanning — same identity discipline, different tier, compose); snapshot-state-kv-prefix-consistency (the stored-SNAPSHOT twin — a snapshot whose tokens stopped being a prefix of live state is invalid and dropped, never restored; THIS drops the resident window when the producer stops being contiguous — the same refuse-to-bridge discipline across tiers, cite); entries_131 stale-scan horizon clamp (a sliding-window scan bounded by a store horizon — a COST law on the same window shape; THIS is the identity law — adjacent, compose); entries_135 null-slot offset preservation (positional transfer geometry keeps holes — THAT preserves offsets across a transfer; THIS refuses to span a hole — the positional-geometry family's opposite arm, compose). ZERO-OWNER GREPS at claim HEAD `c0d2f097`: {rope gap, advance_skip, skipped prefix, skipped span, skip-span invalidate, window bridges, un-appended} zero rule owners; the non-zero hits (entries_131/135 sliding-window transfer geometry, gpu_126 pad contracts) adjudicated above. Fixture: `b546_perf_fixtures.rs` f546_r2_* (the clear-resident-keep-counter identity, the zero-arm no-op, the saturating advance, the bridge tamper). Plan 542 / Batch 546.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
