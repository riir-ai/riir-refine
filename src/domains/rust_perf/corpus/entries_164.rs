//! Batch 515 — the mlx-serve v26.12.3 T9 staged pool `rust_perf` half (`entries_164`; 163 taken by the landed Batch 514 subrosa slice-2)
//! (Plan 491 / Research 515).
//!
//! Source: ddalcu/mlx-serve @ 00687aaa2703aab2ca285a3a7a0182584ada8dbb
//! (tag v26.12.3, MIT; delta window 96311b26..00687aa; T0 re-clone HEAD
//! == pin EXACT; per-row re-verification 37 VERIFIED / 3 DRIFTED / 0
//! GONE — the drift re-anchors recorded in the plan).
//!
//! EIGHT rules, all decision-content/suggestion-only
//! Not-benchable-by-domain (`bench_spec` unset — liveness, fairness,
//! oracle-choice and layout-consistency wins, no latency axis the
//! validator hosts; the dial9/Batch-136 annotation class):
//! - R7 `load-waits-out-unload-in-flight` (concurrency, B+ — the
//!   liveness law) — the admission wait loop waits ONLY on an unload
//!   that has released its readers; the exception is CARVED INSIDE the
//!   wait predicate, never beside it.
//! - R8 `split-resume-compared-to-cold-cut-at-row` (measurement-
//!   honesty, B+) — the resumed/split path adjudicates against a cold
//!   run CUT AT THE SAME ROW, never the unsplit run.
//! - R9 `policy-clock-frozen-in-tests-generator-clock-in-prod`
//!   (measurement-honesty, B+) — a policy that learns from round times
//!   reads the generator's clock in prod and decodes on a FROZEN clock
//!   in tape tests.
//! - R10 `dense-head-requantized-to-trunk-layout` (layout, B+) — a
//!   quantized trunk's sub-models inherit per-tensor quantization at
//!   load; the per-tensor resolve is keyed by the INPUT WIDTH.
//! - R11 `config-json-nonfinite-quote-chokepoint` (io, B+) — every
//!   config reader sanitizes bare non-finite floats through ONE
//!   string-aware, word-boundary-gated chokepoint.
//! - R16 `held-slot-returns-to-pending-batch-continues` (concurrency,
//!   B — the scheduler law) — head-of-line removal + bounded
//!   starvation in ONE predicate; the requeue is jump-ahead, not FIFO.
//! - R20 `batched-parity-bound-in-logit-dtype-steps` (measurement-
//!   honesty, B− — the numerics-adjacent test law) — a batched-vs-solo
//!   parity bound is a RATIO to the top logit in steps of the logits'
//!   own dtype, with the @max(1, top) floor carried.
//! - R24 `evicting-until-finalize` (concurrency, B−) — the worker does
//!   the work, the LOCK OWNER publishes the state flip.
//!
//! Fixture: `fixtures/b515_perf_fixtures.rs` (standalone debug AND -O).

#![allow(dead_code)]

use crate::domains::rust_perf::PerfRule;

/// B515 (`entries_164`).
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn b515_rules() -> Vec<PerfRule> {
    vec![
        // ── R7 — the liveness law (zero corpus owner at dedup: greps
        // unload.in.flight / waits…unload / evicting…wait /
        // planEvictionsAfter hit NOTHING in rust_perf). KIN: compose
        // readiness-wait-liveness-first-deadline-bounded (B412
        // entries_99) both directions — that owns the wait loop's SHAPE
        // (liveness first, deadline-bounded), THIS owns the
        // WAIT-WORTHINESS predicate (which blocker the loop may wait
        // on) + the fresh-read re-plan. ──
        PerfRule {
            rule_id: "load-waits-out-unload-in-flight".to_string(),
            name: "an admission plan that fails ONLY because a model is on its way out waits for that unload to land and plans again with live bytes read afresh — and the liveness exception is CARVED INSIDE the wait predicate: an unload still draining a READER (refcount > 0) is never waited, because that reader may be the caller's own request".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r"// THE BESIDE-THE-LOOP TRAP: the liveness exception is checked
// BESIDE the wait loop (a one-shot pre-filter at entry) instead of
// carved INSIDE the wait predicate — a model whose reader departs
// AFTER entry is invisible to the filter, and the loop waits on an
// unload that may be draining the caller's own request (self-deadlock).
fn admission_blocked_only_by_inflight_unload(reg: &Registry) -> bool {
    // one-shot scan at entry: anything still draining a reader is
    // excluded... but a reader that leaves LATER is never re-examined.
    let blockers: Vec<&Entry> = reg
        .entries()
        .filter(|e| e.blocks() && !(e.state == State::Evicting && e.refcount > 0))
        .collect();
    !blockers.is_empty()
}

// THE STALE-READ TRAP: the re-plan reuses the FIRST live-bytes
// reading — the unload it just waited on freed memory the stale
// number cannot see, so the loop re-refuses what a fresh read would
// admit (and spins until some unrelated tick re-reads).
fn replan_with_stale_bytes(reg: &Registry) -> Option<usize> {
    let live = reg.live_bytes(); // read ONCE, outside the loop
    loop {
        if let Some(n) = reg.plan(live) {
            return Some(n);
        }
        reg.wait_for_unload_to_land(); // the freed bytes never reach `live`
    }
}

// THE SPIN TRAP: the loop waits on ANY in-flight teardown — including
// one still serving a reader — so a plan that cannot proceed for an
// unrelated reason (a hard cap, a bad id) spins forever beside the
// wait it never should have entered."
                .to_string(),
            fixed_code: r"// THE FIXED POSTURE: the carve lives INSIDE the wait predicate; the
// re-plan reads live bytes AFRESH; refusal only when no RELEASED
// unload explains the failure.
fn unload_in_flight(reg: &Registry) -> Option<&Entry> {
    // the carve is the admission predicate itself: a `.evicting` entry
    // still draining a READER (refcount > 0) is never returned — that
    // reader may be the caller's own request, and waiting on it is a
    // self-deadlock. Only a released unload (refcount == 0) is waited.
    reg.entries()
        .find(|e| e.state == State::Evicting && e.refcount == 0)
}

fn plan_after_unloads(reg: &Registry) -> Option<usize> {
    loop {
        // live bytes read AFRESH per iteration: the unload this loop
        // waited on just freed memory the previous reading cannot see.
        if let Some(n) = reg.plan(reg.live_bytes()) {
            return Some(n);
        }
        // refusal only when NO released unload explains the failure —
        // a blocker that is not a released unload refuses immediately,
        // never spins.
        let leaving = unload_in_flight(reg)?;
        reg.wait_while(|| leaving.state == State::Evicting);
    }
}"
                .to_string(),
            context_notes: Some("GRADE: B+ decision content, suggestion-only NotBenchable-by-domain — the win metric is LIVENESS (an admission that must wait out an in-flight unload instead of refusing 503, without ever self-deadlocking on the caller's own reader), no latency axis the validator hosts; the dial9/Batch-136 annotation class. SOURCE: ddalcu/mlx-serve @ 00687aaa2703aab2ca285a3a7a0182584ada8dbb (tag v26.12.3, MIT; delta window 96311b26..00687aa; T0 re-clone HEAD == pin EXACT). Anchor src/host/registry/registry.zig:1269-1271 docstring — attributed verbatim: \"/// `planEvictionsLocked`, but a plan that only fails for a model already on its way out waits for that unload to land and plans again, with `live_bytes` read afresh. An unload still draining a reader is not waited for: that reader may be the caller's own request.\" Body :1272-1277 (planEvictionsAfterUnloadsLocked): `while (true) { if (self.planEvictionsLocked(exclude_id, out, live_bytes())) |n| return n; const leaving = self.unloadInFlightLocked() orelse return null; while (leaving.state == .evicting) self.state_cond.waitUncancelable(self.io, &self.mutex); }` — live_bytes() is the ARGUMENT evaluated inside the loop, read afresh per re-plan; `orelse return null` is the refuse-when-nothing-explains arm. The carve :1280-1286 (unloadInFlightLocked): `if (entry.state == .evicting and entry.refcount.load(.acquire) == 0) return entry;` — an `.evicting` entry with refcount > 0 never comes back, so the wait loop STRUCTURALLY cannot wait on a model still draining a reader. Test :2453 \"planEvictions: an unload still waiting on a reader is not waited for\". THE LAW: (a) THE CARVE IS INSIDE THE WAIT PREDICATE, never beside it — the liveness exception (an unload still draining a reader) is enforced by the in-flight finder's own admission test, so every wait iteration re-derives it; a beside-the-loop pre-filter goes stale the moment a reader departs after entry. (b) FRESH-READ RE-PLAN — the contested quantity (live bytes) is re-read per iteration; the unload the loop waited on freed memory a stale reading cannot see. (c) REFUSAL ONLY WHEN NOTHING EXPLAINS — a plan failing for any reason other than a released in-flight unload refuses immediately, never spins. REGIME: capacity/registry admission gated by an async teardown (eviction, GC, connection drain, cache flush in flight). ANTI-REGIMES: the blocker is not an in-flight teardown (refuse immediately — no unbounded spin); the draining teardown still holds a reader (never waited — that reader may be the caller's own request, a self-deadlock); the teardown cannot complete (an unbounded wait needs its own watchdog — out of scope, the source's wait is bounded by the unload landing). ADJUDICATIONS both directions (dedup verified at landing HEAD): readiness-wait-liveness-first-deadline-bounded (B412 entries_99) owns the WAIT LOOP'S SHAPE — liveness checked FIRST each iteration (a child that exited before it was healthy is named and exits in ONE poll), the whole wait deadline-bounded; THIS owns the WAIT-WORTHINESS PREDICATE (which blocker the loop may wait on: an unload that has released its readers, never one still draining) + the fresh-read re-plan — a boot/teardown waiter composes both (liveness-first + deadline-bounded AND wait-only-on-released-unloads); the fresh-read half is the opposite pole of the entries_66 single-slot memo (a read-stable-window memo) — cited, different axis. GREPS run (zero corpus owners): unload.in.flight / waits…unload / evicting…wait / planEvictionsAfter over the rust_perf corpus — zero. UPSTREAM: n/a — v26.12.3 tagged release. Fixture b515_perf f515_r7a (decision table: blocked ONLY by a released in-flight unload -> wait + re-plan with fresh bytes -> succeeds, waits counted; an unload still draining a reader -> refused with ZERO waits (the carve); a hard blocker with no in-flight unload -> immediate refusal, no spin; the fresh-read witness: the freed bytes are visible on the re-plan). Plan 491 / Research 515. Batch 515.".to_string()),
            // Not benchable: liveness metric.
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R8 — the oracle-choice law (greps cold…cut / cut.at.row /
        // resume…compare / split…oracle hit only entries_37's unrelated
        // "cold cuts for resume" prompt-state note). KIN (verdict
        // amendment 1, re-adjudicated at T1): COMPOSE-EXPECTED with
        // lane-split-self-consistency-bar-straddle-blind (B401
        // entries_95) — oracle-choice vs stride-straddle axes, taken
        // IN-RULE below. ──
        PerfRule {
            rule_id: "split-resume-compared-to-cold-cut-at-row".to_string(),
            name: "a resumed/split path is adjudicated against a cold run CUT AT THE SAME ROW, never the unsplit run — the split changes chunk width and a narrower chunk may take other kernels, so the oracle CHOICE is part of the test's correctness, not a harness detail".to_string(),
            category: "measurement-honesty".to_string(),
            buggy_code: r"// THE WRONG-ORACLE TRAP: the resumed/split path is adjudicated
// against the UNSPLIT run — the split narrows a chunk, a narrower
// chunk may take other kernels, so the comparison fails (or worse,
// passes for the wrong reason) on a kernel-selection change the
// split ITSELF caused.
#[test]
fn resumed_matches_the_total_run() {
    let rows: Vec<f64> = gen_rows(32);
    let split = split_run_at(&rows, 24); // chunk [0..24) | [24..32)
    let total = cold_run(&rows);         // one chunk [0..32)
    assert_eq!(total, split); // WRONG oracle: chunk-width-dependent kernels
}

// THE ORACLE-FREE TRAP: the split path is only SELF-compared (run it
// twice, or replay the same split) — a self-comparison can never see
// a kernel-selection change at the cut, so the test verifies the
// replay, not the math."
                .to_string(),
            fixed_code: r#"// THE FIXED POSTURE: the split run is adjudicated against a COLD
// run CUT AT THE SAME ROW — the twin that shares the split's chunk
// widths. Record the oracle CHOICE beside the assertion.
#[test]
fn resumed_matches_a_cold_run_cut_at_the_row() {
    let rows: Vec<f64> = gen_rows(32);
    let split = split_run_at(&rows, 24);
    // a cold run cut where the split cut: chunk [0..24) keeps the
    // wide-chunk kernel, chunk [24..) is narrower and may take other
    // kernels — this is the only twin that shares the split's widths.
    let cold_cut = cold_run(&rows[..24])
        .into_iter()
        .chain(cold_run(&rows[24..]))
        .collect::<Vec<_>>();
    // ORACLE: cold-cut-at-row — "same total run" is never the oracle
    // for a split path.
    assert_eq!(cold_cut, split);
}"#
                .to_string(),
            context_notes: Some("GRADE: B+ decision content, suggestion-only NotBenchable-by-domain — the win metric is TEST-ORACLE HONESTY (a split path adjudicated against the twin that shares its kernel-selection widths), no latency axis the validator hosts. SOURCE: ddalcu/mlx-serve @ 00687aaa2703aab2ca285a3a7a0182584ada8dbb (tag v26.12.3, MIT; delta window 96311b26..00687aa; T0 re-clone HEAD == pin EXACT). Anchor src/plugins/deepseek_v41/proof_test.zig:548 — attributed verbatim: \"// A snap point splits its chunk, and a narrower chunk may take other kernels: compare to a cold run cut there too.\" Context :549-553: the test compares the split chunk's output against `coldSplitAt(files, w, &p, 24)` — a cold run CUT AT THE SAME ROW — never the unsplit run. THE LAW: a resumed/split path is adjudicated against a cold run CUT AT THE SAME ROW. The split changes chunk width; a narrower chunk may take other kernels (different matmul kernels at different widths, different fold orders at different tile sizes), so \"same total run\" is the WRONG oracle — it fails on clean rows whose only difference is the kernel selection the split itself caused, or (worse) passes while the split changed the math. The oracle CHOICE is part of the test's correctness: record it beside the assertion. REGIME: any resume/split/continuation path with width- or shape-dependent kernel/codegen selection (checkpoint resume, chunked prefill, incremental compile, stream mid-join, batch-split matmul). ANTI-REGIMES: kernel selection provably width-invariant at the cut (bit-identical at any cut — the cold-cut oracle is still the honest form, it simply agrees with the unsplit twin); no split exists (single-path, no oracle split to choose); the subject is the REPLAY itself (a determinism test — self-comparison is the point there, not here). ADJUDICATIONS both directions (verdict amendment 1 kin, re-adjudicated at T1, COMPOSE-EXPECTED taken in-rule): lane-split-self-consistency-bar-straddle-blind (B401 entries_95) owns the STRIDE-STRADDLE blindness axis — a structural split whose pieces cross an alignment stride passes every self-consistency comparison while the converter corrupts exactly the boundary class the stride discriminates, and its bar needs an ABSOLUTE leg (each piece vs the unsplit source converted alone); THIS owns the ORACLE-CHOICE axis — which twin the split run is compared AGAINST (a cold run cut at the same row, never the unsplit total), because kernel selection differs at the split. The two laws agree a self-comparison can be blind but bind DIFFERENT defects: entries_95 binds the pieces' absolute comparison at a stride boundary; THIS binds the pair-comparison's twin choice. A lane that both splits and converts composes both: cold-cut-at-row for the pair read + the absolute leg for the boundary class. GREPS run (zero corpus owners): cold…cut / cut.at.row / resume…compare / split…oracle — only entries_37's unrelated \"cold cuts for resume\" prompt-state note (a save-location law, not a test oracle). UPSTREAM: n/a — v26.12.3 tagged release. Fixture b515_perf f515_r8a (decision table: split vs cold-cut-at-row EQUAL (the required oracle); the trap arm: split vs the UNSPLIT run DIFFERS on rows where the narrower chunk's kernel changes the fold (the wrong oracle fires); the width-invariant arm: rows where the cut provably cannot change kernel selection — both oracles agree, the law is conservative never wrong). Plan 491 / Research 515. Batch 515.".to_string()),
            // Not benchable: test-oracle honesty.
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R9 — the test-tape clock law (greps frozen.clock /
        // Scaled(0) / tape…clock / policy.clock hit only entries_133's
        // unrelated pressure-signal note). KIN: COMPOSE
        // measured-round-cost-spec-controller (B398 entries_94) both
        // directions — that owns the CHOOSER's clock-freeness, THIS
        // owns the TEST TAPE's frozen clock. ──
        PerfRule {
            rule_id: "policy-clock-frozen-in-tests-generator-clock-in-prod".to_string(),
            name: "a policy that learns from round times reads the GENERATOR's clock in production and decodes on a FROZEN clock in tape tests (every reading one instant) so the learned branch is machine/load-independent — and a rate-scaled clock models a slower machine without changing what the policy computes".to_string(),
            category: "measurement-honesty".to_string(),
            buggy_code: r#"// THE LIVE-CLOCK TAPE TRAP: the tape test's decode reads the
// host's real clock — a policy that learns from round times (a
// drafting backoff, a cost EMA) takes DIFFERENT branches on a fast
// box than a slow/loaded one, so the "same tape" replays
// differently per machine and the assertion flakes.
#[test]
fn backoff_ladder_replays_the_tape() {
    let mut policy = Backoff::default();
    for (round, expected) in tape() {
        let now = std::time::Instant::now(); // the machine's clock
        let branch = policy.step(round, now);
        assert_eq!(expected, branch); // flakes on a loaded box
    }
}

// THE RATE-CONFUSED TRAP: the rate-scaled clock (a slower-machine
// model) is used IN the tape assertion instead of the frozen one —
// the test now depends on the chosen rate's arithmetic, not the
// policy's branch logic."#
                .to_string(),
            fixed_code: r"// THE FIXED POSTURE: the tape's decode runs on a FROZEN clock —
// every reading one instant — so a policy that learns from round
// times takes the same branch on every machine and load. Production
// keeps the generator's clock; the rate-scaled clock exists to model
// a slower machine, never to run the tape.
struct FrozenClock;
impl Clock for FrozenClock {
    fn now_ns(&self) -> u64 {
        0 // every reading is one instant
    }
}

#[test]
fn backoff_ladder_replays_the_tape_on_a_frozen_clock() {
    let mut policy = Backoff::default();
    let clock = FrozenClock; // the tape's clock, not the machine's
    for (round, expected) in tape() {
        let branch = policy.step(round, clock.now_ns());
        assert_eq!(expected, branch); // machine/load-independent
    }
}

// Production: the SAME policy reads the generator's real clock —
// the frozen clock is a test-only Io.
fn serve(policy: &mut Backoff, generator: &GeneratorClock) {
    let _ = policy.step(current_round(), generator.now_ns());
}"
                .to_string(),
            context_notes: Some("GRADE: B+ decision content, suggestion-only NotBenchable-by-domain — the win metric is TAPE REPLAYABILITY (a learned-branch test that takes the same branch on every machine and load), no latency axis the validator hosts. SOURCE: ddalcu/mlx-serve @ 00687aaa2703aab2ca285a3a7a0182584ada8dbb (tag v26.12.3, MIT; delta window 96311b26..00687aa; T0 re-clone HEAD == pin EXACT). Anchors src/sdk/testing/clock.zig:5-6 docstring — attributed verbatim: \"/// The clock a decode a test compares against a tape runs on: every reading is one instant, so a policy that learns from round times (DSpark's drafting backoff, MTP's cost EMAs) takes the same branch on every machine and load.\" + :7 `pub const Frozen = Scaled(0);` + the Scaled doc :9-10 verbatim: \"/// `base` with its clocks read `rate` times as fast as the machine's: 0 freezes them; a large rate is a machine that much slower. Keep the value in place while its `io()` is in use: the `Io` points at its table.\" THE LAW: a policy that LEARNS FROM ROUND TIMES (backoff ladders, cost EMAs of round cost) runs on TWO clocks by construction: production reads the GENERATOR's real clock; the TAPE test's decode reads a FROZEN clock — every reading one instant — so the learned branch is machine/load-independent and the recorded tape stays replayable on any box. The rate-scaled clock (`Scaled(rate)`: a large rate IS a machine that much slower) models slower machines WITHOUT changing what the policy computes; it is a test instrument beside the frozen clock, never the tape's clock itself. REGIME: any policy that adapts on elapsed-time reads (backoff, round-cost EMA, debounce) with a recorded-tape or golden-branch test. ANTI-REGIMES: the policy never reads a clock (pure — no frozen clock needed); the test compares wall-clock LATENCY (a timing bench — the clock is the subject under test, never frozen); the source's own carve: the policy's EMAs legitimately read clocks IN-REQUEST — that is the chooser's axis (compose below), not the tape's. ADJUDICATIONS both directions (dedup verified at landing HEAD): measured-round-cost-spec-controller (B398 entries_94) owns the CHOOSER's clock-freeness — the spec/controller decision reads no wall clock in-request and its measured-round-cost table is captured, never sampled live; THIS owns the TEST TAPE's frozen clock — the replay's decode runs on an instant clock so the learned branch is machine-independent. A serving policy composes both: no clock in the decide path (entries_94) AND tape tests on the frozen clock (THIS). Distinct from measured-resident-clamped-at-static-bill (B508 entries_160) — a billing clamp, not a clock. GREPS run (zero corpus owners): frozen.clock / Scaled(0) / tape…clock / policy.clock over the rust_perf corpus — only entries_133's unrelated pressure-signal measurement note. UPSTREAM: n/a — v26.12.3 tagged release. Fixture b515_perf f515_r9a (decision table: the frozen clock takes the SAME branch at every modelled machine rate 1x/8x/64x (tape replayable); the trap arm: the same tape decode on a live rate-scaled clock takes the OTHER branch on the slow-machine rate (the flake the law exists to prevent); the prod arm: the generator's clock reads advancing (non-zero) values — the frozen clock is test-only). Plan 491 / Research 515. Batch 515.".to_string()),
            // Not benchable: tape-replayability metric.
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R10 — the load-time layout-inheritance law (greps
        // requantiz / trunk…head / quantParamsHinted / per.tensor…quant
        // / dtype.story hit NOTHING in rust_perf). KIN: compose-cite
        // kernel_opt constant-materializes-in-activation-dtype (B398) +
        // kernel_opt quant-block-keyed-index-space (B322), both
        // adjacent-distinct, in-rule below. ──
        PerfRule {
            rule_id: "dense-head-requantized-to-trunk-layout".to_string(),
            name: "a quantized trunk's sub-models inherit the trunk's PER-TENSOR quantization at load — an unquantized dense head is requantized in place to the trunk layout (one serving path, one dtype story), and the per-tensor resolve is keyed by the scales array with the INPUT WIDTH pinning an override's geometry, never the pack default blindly".to_string(),
            category: "layout".to_string(),
            buggy_code: r"// THE PACK-DEFAULT TRAP: a sub-model tensor is resolved from the
// PACK default (bits / group_size from config) with no per-tensor
// solve — a head quantized off the default (MTP sidecars mix
// gs 128/64/32 over a gs-64 trunk) reads the WRONG kernel geometry
// or dies at shape check on the first request.
fn head_quant_params(pack: &PackConfig, _head: &Tensor) -> QuantParams {
    QuantParams {
        bits: pack.quant_bits,           // the pack default, blind
        group_size: pack.quant_group_size,
        mode: pack.quant_mode,
    }
}

// THE MIXED-PATH TRAP: a head whose file shipped RAW (no .scales)
// beside a quantized trunk stays bf16 — the draft path mixes
// quantized trunk reads with a bf16 head per round: two serving
// paths, two dtype stories, and the per-round draft reads are no
// longer bandwidth-matched.
fn load_head(_trunk: &Trunk, head: &mut Tensor) {
    // do nothing: the head keeps whatever dtype its file shipped
}"
                .to_string(),
            fixed_code: r"// THE FIXED POSTURE: per-tensor inheritance + geometry-keyed
// resolution. (a) a quantized trunk's unquantized dense head is
// REQUANTIZED IN PLACE to the trunk layout at load; (b) a per-tensor
// resolve is keyed by the scales array with the INPUT WIDTH pinning
// an override's geometry — a hinted tensor whose geometry
// contradicts the config's group size resolves to its TRUE params;
// consistent tensors solve to the config values anyway.
fn requantize_dense_head_to_trunk(trunk: &Trunk, head: &mut Tensor, bits: u32, gs: u32) {
    for proj in head.projections_mut() {
        // per-tensor check: does the TRUNK's corresponding tensor
        // carry .scales? only then is the head requantized — an
        // unquantized trunk leaves the dense head bf16 (no fabricated
        // quantization).
        if trunk.corresponding_tensor(proj).has_scales() && proj.scales.is_none() {
            proj.requantize_in_place(bits, gs, Mode::Affine);
        }
    }
}

fn head_quant_params(head: &Tensor, in_dim: u32, pack: &PackConfig) -> QuantParams {
    match head.scales_kind() {
        // geometry-keyed: (w_cols * 32) / in_dim bits, in_dim / s_cols
        // gs — the input width, never the pack default, decides.
        ScalesKind::Uint8 => solve_from_geometry(head, in_dim, pack),
        // GGUF sentinel scales carry no geometry — the pack default is
        // the only answer there.
        ScalesKind::GgufSentinel => pack.default_params(),
        ScalesKind::None => pack.default_params(),
    }
}"
                .to_string(),
            context_notes: Some("GRADE: B+ decision content, suggestion-only NotBenchable-by-domain — the win metric is LOAD-TIME LAYOUT CONSISTENCY (one serving path, one dtype story for a quantized trunk's sub-models), no latency axis the validator hosts. SOURCE: ddalcu/mlx-serve @ 00687aaa2703aab2ca285a3a7a0182584ada8dbb (tag v26.12.3, MIT; delta window 96311b26..00687aa; T0 re-clone HEAD == pin EXACT). Anchors: src/plugins/qwen4_exp/mtp.zig:183-186 docstring — attributed verbatim: \"/// Requantize an unquantized dense BF16 MTP head's projections in place to `(bits, gs, \"affine\")` whenever the trunk's corresponding tensor carries `.scales`. 2-D projections ride `mtp.requantizeRows`; 3-D expert banks (`[E, out, in]`) quantize along the last axis.\" + the load-site comment :306-309 verbatim: \"// A quantized trunk can ship an unquantized dense BF16 MTP head (no `.scales` on the head's attention weights, e.g. raw HF MTP shard copied beside quantized trunk shards). Requantize it to the trunk's affine width at load so per-round draft reads stay bandwidth-matched.\" + src/plugins/qwen4_exp/trunk/linear.zig:63-64 — attributed verbatim: \"/// Per-weight (bits, group_size, mode), cached by the scales array; `in_dim` pins an override's geometry.\" + src/sdk/quant/params.zig:151 (computeQuantParams takes in_dim: ?u32) + the :184-186 comment verbatim: \"// Exact per-weight solve when the caller knows the input dim — a hinted tensor whose geometry contradicts the config's group size (MTP sidecars mix gs 128/64/32 over a gs-64 trunk) resolves to its TRUE params. Consistent tensors solve to the config values anyway.\" THE LAW: a quantized trunk's SUB-MODELS (draft heads, speculative sidecars, adapter branches) inherit the trunk's PER-TENSOR quantization at load: (a) a head tensor lacking `.scales` while the trunk's corresponding tensor carries them is requantized IN PLACE to the trunk layout at load — one serving path, one dtype story; never a mixed quantized-trunk/bf16-head decode path (the per-round draft reads stay bandwidth-matched); (b) the per-tensor resolution is GEOMETRY-keyed, cached by the scales array, with the INPUT WIDTH (in_dim) pinning an override's geometry — a hinted tensor whose geometry contradicts the pack default resolves to its TRUE params; consistent tensors solve to the config values anyway. The one default-only carve: GGUF sentinel scales (a bool-dtype scale is the ggml type sentinel) carry no geometry — the pack default is the only answer there. REGIME: model packs with sub-models (draft heads, speculative sidecars, adapters, mixture branches) where the trunk is quantized and the sub-model's files may be raw/unquantized or quantized off the pack default. ANTI-REGIMES: the trunk is unquantized (the dense head stays bf16 — no fabricated quantization); the head's tensor carries its own `.scales` (per-tensor inheritance — its own params win, resolved by its own geometry, which may legitimately differ from the trunk's); GGUF sentinel scales (the default-only carve). ADJUDICATIONS both directions (dedup verified at landing HEAD): kernel_opt constant-materializes-in-activation-dtype (B398) owns the dtype a CONSTANT materializes in at RUNTIME (the activation-dtype axis); THIS owns the LOAD-TIME layout inheritance a sub-model takes FROM its trunk (per-tensor scales presence + geometry-keyed resolution) — different plane (runtime materialization vs load-time inheritance), compose on a server doing both; kernel_opt quant-block-keyed-index-space (B322 gpu_146) owns the tile lattice derived FROM a quant format's own index space — adjacent-distinct (format-internal indexing vs sub-model inheritance from the trunk), cited. GREPS run (zero corpus owners): requantiz / trunk…head / quantParamsHinted / per.tensor…quant / dtype.story over the rust_perf corpus — zero. UPSTREAM: n/a — v26.12.3 tagged release. Fixture b515_perf f515_r10a (decision table: quantized trunk + head tensor with NO scales -> requantized to the trunk layout (one dtype story); a head tensor WITH its own off-default scales -> its TRUE geometry-keyed params (16, 256), never the pack default (4, 64); a consistent tensor -> solves to the config values anyway; the GGUF sentinel carve -> the pack default; the anti-regime: an UNQUANTIZED trunk leaves the dense head bf16 — no fabricated quantization). Plan 491 / Research 515. Batch 515.".to_string()),
            // Not benchable: layout-consistency metric.
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R11 — the parse-side finite-preservation law (greps
        // nonfinite / quote…infinity / bare…NaN / json…sanitiz hit only
        // sec entries_04's NaN-at-selection cluster — kernel numerics,
        // different surface — and entries_85's unrelated GOAT note).
        // No corpus owner of the chokepoint; sec
        // marker-compensation-gated cited adjacent. ──
        PerfRule {
            rule_id: "config-json-nonfinite-quote-chokepoint".to_string(),
            name: "every reader of a config written by a producer that may emit non-finite floats sanitizes through ONE chokepoint BEFORE parse — string-aware (tokens inside strings untouched, escapes pass through), word-boundary-gated (a bare token must be bounded by non-word chars), with a zero-alloc fast path when neither token appears anywhere".to_string(),
            category: "io".to_string(),
            buggy_code: r#"// THE BARE-TOKEN TRAP: the config reader parses the producer's
// text directly — Python's json.dump writes non-finite floats as
// bare Infinity / -Infinity / NaN (which strict JSON rejects), so a
// model config carrying [0.0, Infinity] is an unparseable config and
// the boot dies on the first read.
fn parse_config(text: &str) -> Result<Config, Error> {
    let v: serde_json::Value = serde_json::from_str(text)?; // bare NaN dies here
    Ok(Config::from(v))
}

// THE SCATTERED-SANITIZER TRAP: each call site patches its own copy
// — one site quotes NaN but not -NaN, another rewrites tokens
// INSIDE strings (a value legitimately spelled "Infinity" gets
// quoted twice), a third has no fast path and pays the rewrite on
// every clean config."#
                .to_string(),
            fixed_code: r#"// THE FIXED POSTURE: ONE sanitizing chokepoint before parse —
// string-aware, word-boundary-gated, zero-alloc fast path.
fn parse_config(text: &str) -> Result<Config, Error> {
    let v: serde_json::Value =
        serde_json::from_str(quote_nonfinite_if_needed(text).as_ref())?;
    Ok(Config::from(v))
}

fn quote_nonfinite_if_needed(text: &str) -> std::borrow::Cow<'_, str> {
    // fast path: neither token appearing anywhere -> text unchanged,
    // zero alloc (a clean config costs two substring scans).
    if !text.contains("Infinity") && !text.contains("NaN") {
        return std::borrow::Cow::Borrowed(text);
    }
    std::borrow::Cow::Owned(quote_nonfinite(text))
}

fn quote_nonfinite(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut in_string = false;
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i];
        if in_string {
            if c == b'\\' && i + 1 < bytes.len() {
                out.push_str(&text[i..i + 2]); // escapes pass through
                i += 2;
                continue;
            }
            if c == b'"' {
                in_string = false;
            }
        } else if c == b'"' {
            in_string = true;
        } else if i == 0 || !is_word_char(bytes[i - 1]) {
            if let Some(n) = match_nonfinite(&text[i..]) {
                // word-boundary gate: the token must be bounded by
                // non-word chars on BOTH sides.
                if i + n == bytes.len() || !is_word_char(bytes[i + n]) {
                    out.push('"');
                    out.push_str(&text[i..i + n]);
                    out.push('"');
                    i += n;
                    continue;
                }
            }
        }
        out.push(text[i..].chars().next().unwrap());
        i += text[i..].chars().next().unwrap().len_utf8();
    }
    out
}

fn is_word_char(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

fn match_nonfinite(rest: &str) -> Option<usize> {
    let bytes = rest.as_bytes();
    let start = usize::from(bytes.first() == Some(&b'-'));
    for word in ["Infinity", "NaN"] {
        if rest[start..].starts_with(word) {
            return Some(start + word.len());
        }
    }
    None
}"#
                .to_string(),
            context_notes: Some("GRADE: B+ decision content, suggestion-only NotBenchable-by-domain — the win metric is PARSE-SIDE FINITE PRESERVATION (a config a strict parser must reject becomes parseable through one auditable chokepoint), no latency axis the validator hosts. SOURCE: ddalcu/mlx-serve @ 00687aaa2703aab2ca285a3a7a0182584ada8dbb (tag v26.12.3, MIT; delta window 96311b26..00687aa; T0 re-clone HEAD == pin EXACT). Anchors: src/sdk/util/json_text.zig:53-55 docstring — attributed verbatim: \"/// Python's `json.dump` writes non-finite floats as bare `Infinity`, `-Infinity`, or `NaN`, which JSON rejects (e.g., mlx-lm's Nemotron-H configs carry `\"time_step_limit\": [0.0, Infinity]`): a copy of `text` with each bare token outside a string quoted (`\"Infinity\"`, `\"-Infinity\"`, `\"NaN\"`, `\"-NaN\"`). Caller frees.\" + :87-89 (parseValue): \"/// Sanitizes bare non-finite floats (`Infinity`, `-Infinity`, `NaN`, `-NaN`) and parses `text` into `arena`.\" — the chokepoint sits BETWEEN the raw text and the parser. The fast path :93-97 (quoteNonFiniteIfNeeded): attributed verbatim \"/// Fast-path sanitizer into `arena`: returns `text` unchanged when neither `Infinity` nor `NaN` appears anywhere in it, otherwise allocates a sanitized copy via `quoteNonFinite`.\" / `if (std.mem.indexOf(u8, text, \"Infinity\") == null and std.mem.indexOf(u8, text, \"NaN\") == null) return text;`. The string-aware scan (in_string tracking with escape pass-through :59-73) + the word-boundary gates :71-73: `} else if (i == 0 or !isWordChar(text[i - 1])) {` / `if (matchNonFinite(text[i..])) |n| {` / `if (i + n == text.len or !isWordChar(text[i + n])) {`. THE LAW: EVERY reader of a producer's config sanitizes through ONE chokepoint BEFORE parse: (a) STRING-AWARE — tokens inside strings are never touched, escapes pass through as two bytes; (b) WORD-BOUNDARY-GATED — a bare token must be preceded AND followed by non-word chars, so a key spelled InfinityTime never quotes; (c) ZERO-ALLOC FAST PATH — neither Infinity nor NaN appearing anywhere returns the text unchanged (a clean config costs two substring scans); (d) the four spellings (Infinity / -Infinity / NaN / -NaN) all quoted. The chokepoint sits at the parse seam: the parser never sees a token it must reject, and call sites never grow per-site regexes with per-site string-blindness. REGIME: any JSON config/policy ingested from a Python-written producer (HF configs, notebook exports, tool outputs). ANTI-REGIMES: the producer never emits bare non-finites (validated upstream — the chokepoint is still the right default and the fast path shows it costs two scans); the value is INTENDED as a sentinel string (already quoted — untouched by the string-aware gate); binary formats (no bare-token class); strict producers that already refuse non-finite emission (fix the producer, keep the chokepoint for defense). ADJUDICATIONS both directions (dedup verified at landing HEAD): no corpus owner of the parse-side non-finite chokepoint — GREPS nonfinite / quote…infinity / bare…NaN / json…sanitiz hit only sec entries_04's NaN-at-selection keep-vs-sanitize cluster (a kernel-side numerics keep/sanitize choice at selection, not a parse chokepoint) and entries_85's unrelated GOAT note; cite sec marker-compensation-gated-on-verified-strip-pipeline (B460) adjacent — a config-DECLARED rewrite admitted only under a verified decode pipeline vs THIS a parse-side sanitization that is itself the verified pipeline; different axis (decode compensation vs parse sanitization), compose-cite. UPSTREAM: n/a — v26.12.3 tagged release. Fixture b515_perf f515_r11a (decision table: [0.0, Infinity] -> the bare token quoted, parses; -NaN / -Infinity quoted; a string VALUE containing Infinity untouched + escapes pass through; word-boundary arm: InfinityTime untouched, a standalone NaN key quoted; the fast path: clean text returned Borrowed unchanged (zero alloc); the anti-regime: already-quoted sentinel strings untouched). Plan 491 / Research 515. Batch 515. FACE (Batch 605, Plan 600 / Research 605 — the WRITER-side pole, count-neutral): tellus-rs/tellus @ `f89d6a3cd0e6b7e71493a195ce81420cb6ba08a7` (Apache-2.0; T0 clone HEAD == pin EXACT 2026-12-24, quotes byte-verified) — tellus/src/persistence/codec.rs:302-316 the `Finite<T>` SerializeMap/SerializeSeq wrappers (within the cited 294-315 range) + the law quote at :73 verbatim: 'serde_json writes a non-finite float as `null`, which no float decodes from!' + the twin docstring :631 — the ENCODE-side pole of this rule's chokepoint: the reader-side chokepoint (THIS rule) sanitizes a producer's bare tokens before parse; the writer-side arm refuses to EMIT a non-finite float at ANY position of a self-describing value — a serializer that would write `null` for NaN (serde_json's documented behavior) corrupts the field silently (the round trip loses the value and the type), so the finite check wraps the value at the Serialize seam and refuses loud instead of emitting a null no float can decode from. Compose never merge: THIS rule owns the READER chokepoint (quote bare tokens before parse); the face owns the WRITER refusal (never emit non-finite where null is the lossy fallback) — the two poles of one non-finite-at-the-JSON-seam law, compose both directions. Batch 605.".to_string()),
            // Not benchable: parse-preservation metric.
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R16 — the scheduler law (greps held.slot / drain.after /
        // head.of.line / back.to.pending / requeue hit only entries_109
        // — the aged-queue family, adjudicated compose below; cite
        // entries_110 caller-fair-round-robin adjacent). IN-RULE per
        // T0: the requeue is JUMP-AHEAD, not FIFO — the fairness shape
        // is stated. ──
        PerfRule {
            rule_id: "held-slot-returns-to-pending-batch-continues".to_string(),
            name: "a memory-held slot requeues instead of stalling its batch — head-of-line removal + bounded starvation in ONE predicate: the held slot alone returns to pending and the rest are still tried, a hold past the drain latch (10 s) takes the rest back WITH it, and the requeue is JUMP-AHEAD not FIFO (ahead of what was queued after it, the index clamped)".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r"// THE HEAD-OF-LINE TRAP: a memory-held slot pins its batch — the
// held slot ends the pass and the slots behind it are never tried
// this tick, so one cold-prompt hold stalls every batchmate (and a
// hold that never resolves starves them forever; the measured defect
// re-queued everyone every tick).
fn prefill_batch(batch: &mut Vec<Slot>) -> bool {
    for slot in batch.iter_mut() {
        match admit(slot) {
            Outcome::Held => {
                return false; // the hold ENDS the pass — head-of-line stall
            }
            Outcome::Admitted => {}
        }
    }
    true
}

// THE FIFO-TAIL TRAP: the held slot requeues at the BACK of pending
// behind arrivals that queued after it — the slot loses its place
// relative to the batch it arrived with (an unfair demotion), and
// nothing bounds how long its batchmates wait behind a permanent
// hold."
                .to_string(),
            fixed_code: r"// THE FIXED POSTURE: head-of-line removal + bounded starvation in
// ONE predicate. The held slot requeues ALONE (jump-ahead, not
// FIFO-tail) and the rest are still tried; a hold past the drain
// latch takes the rest back WITH it.
const HELD_DRAIN_AFTER_NS: u64 = 10_000_000_000; // 10 s: the hold latch

fn prefill_batch(batch: &mut Vec<Slot>, pending: &mut Vec<Slot>) -> bool {
    let mut ran = false;
    let mut pi = 0;
    let mut n_held = 0usize; // held slots requeued this tick — the
                             // jump-ahead position
    while pi < batch.len() {
        match admit(&mut batch[pi]) {
            Outcome::Admitted => {
                ran = true;
                pi += 1; // the rest are still tried
            }
            Outcome::Held => {
                let drain = batch[pi].held_for_ns() >= HELD_DRAIN_AFTER_NS;
                // back = the held slot ALONE, or WITH the rest when the
                // latch fires (the live set drains, so the hold cannot
                // starve its batchmates).
                let back: Vec<Slot> = if drain {
                    batch.split_off(pi)
                } else {
                    vec![batch.remove(pi)]
                };
                // JUMP-AHEAD, not FIFO: ahead of what was queued after
                // it, in batch order; the index is clamped because an
                // earlier held slot may have left pending since (its
                // client went, or a boundary admitted it).
                let at = n_held.min(pending.len());
                n_held += back.len();
                pending.splice(at..at, back);
                ran = true;
                if drain {
                    break;
                }
                // pi stays: the next slot (was behind the held one)
                // is still tried this pass.
            }
        }
    }
    ran
}"
                .to_string(),
            context_notes: Some("GRADE: B decision content, suggestion-only NotBenchable-by-domain — the win metric is SCHEDULING FAIRNESS/LIVENESS (one held slot must not pin its batch, and a permanent hold cannot starve its batchmates), no latency axis the validator hosts. SOURCE: ddalcu/mlx-serve @ 00687aaa2703aab2ca285a3a7a0182584ada8dbb (tag v26.12.3, MIT; delta window 96311b26..00687aa; T0 re-clone HEAD == pin EXACT). Anchors: src/engines/mlx/step.zig:180-181 — attributed verbatim: \"/// A slot held this long stops what would start beside it: the live set drains and it runs.\" / `const HELD_DRAIN_AFTER_NS: u64 = 10 * std.time.ns_per_s;` + the prefillBatch docstring :184-186 verbatim: \"/// A slot held for memory goes back to `pending` and the rest are still tried: each is billed on its own, and the batch is sorted by uncached tail while the bill is cold. A slot held `drain_after_ns` takes the rest back with it, so it cannot be starved.\" + the .held arm :308-313: `const drain = slot.held_sw.?.read() >= run.drain_after_ns;` / the requeue comment :310-311 verbatim: \"// Back to `pending` ahead of what was queued, in batch order. An earlier held slot may have left `pending` since (its client went, or a boundary admitted it), so the index is clamped.\" / :313 `const back = if (drain) batch[pi..] else batch[pi .. pi + 1];` / :315 `const at = @min(run.n_held, sch.pending.items.len);`. THE LAW: head-of-line removal + bounded starvation in ONE predicate: (a) a memory-held prefill slot REQUEUES (goes back to pending) instead of stalling its batch — the REST of the batch is still tried this tick, each slot billed on its own; (b) the anti-starvation latch: a hold past drain_after_ns (10 s) takes the rest of the batch back WITH it (the live set drains, so a permanently-held slot cannot starve its batchmates forever); (c) FAIRNESS SHAPE (the T0 falsifier carried, stated in-rule): the requeue is JUMP-AHEAD, not FIFO — the held slot re-enters pending AHEAD of what was queued after it (the insert index clamped because an earlier held slot may have left pending since), so a slot keeps its place relative to the batch it arrived with rather than demoting to the tail behind later arrivals. REGIME: batch schedulers with resource-dependent admission (memory-held, quota-held, budget-held units) that must not let one held unit pin the batch. ANTI-REGIMES: the hold is the admission DECISION (a refused slot stays refused — no requeue theater around a genuine refusal); single-unit batches (nothing beside it to continue); the hold resolves within the tick (no requeue needed — the hold is shorter than the pass); the latch drained the live set (the pass ends — continuing would re-admit what the drain just yielded). ADJUDICATIONS both directions (dedup verified at landing HEAD): merge-returning-batch-sorted-into-aged-queue (B426 entries_109) owns the RETURN path's SORT law — returning rows are sorted and merged in order (stable left-preference, O(k log k + n)) once a returning batch re-enters a queue; THIS owns the REQUEUE-TRIGGER + fairness-shape law — a HELD unit requeues ALONE, jump-ahead, with the drain latch taking the rest. A scheduler composes both: held units requeue jump-ahead (THIS) and the returning rows merge sorted (entries_109). Cited adjacent: caller-fair-round-robin-dispatch (B429 entries_110) — the caller-fairness DISPATCH-order law; adjacent (dispatch order vs requeue shape), never merged. GREPS run (zero corpus owners): held.slot / drain.after / head.of.line / back.to.pending / requeue — only entries_109's aged-queue family (adjudicated above). UPSTREAM: n/a — v26.12.3 tagged release; the #1399 held-slot starvation defect is the in-source lineage. Fixture b515_perf f515_r16a (decision table: a held slot alone requeues and the rest are STILL TRIED this pass; the drain latch: a hold past 10 s takes the rest back WITH it and the pass ends; jump-ahead: the requeued slot lands AHEAD of what queued after it, never the FIFO tail; the anti-regime: the head-of-line stall version returns immediately and the batchmates are never tried — the trap the law exists to prevent). Plan 491 / Research 515. Batch 515.".to_string()),
            // Not benchable: fairness/liveness metric.
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R20 — the numerics-adjacent test law (greps batched…parity
        // / top logit / dtype…step / absolute epsilon / 2^-6 hit
        // NOTHING in rust_perf). KIN (research row 20): COMPOSE-NEVER-
        // MERGE with kernel_opt bit-equal-fusion-mirrors-reference-
        // reduction-regime (B242) — the bounded tier beside the
        // bit-equal tier, taken IN-RULE below. THE @max(1, top) FLOOR
        // CARRIED IN-RULE PER T0. ──
        PerfRule {
            rule_id: "batched-parity-bound-in-logit-dtype-steps".to_string(),
            name: "a batched-vs-solo parity bound is a RATIO to the row's top logit in steps of the logits' own dtype, never an absolute epsilon — and the implemented form carries the @max(1, top) floor, so on small-logit rows the bound holds at the ABSOLUTE 2^-6 instead of collapsing tighter as top shrinks (carry the floor, never overstate tightness)".to_string(),
            category: "measurement-honesty".to_string(),
            buggy_code: r"// THE ABSOLUTE-EPSILON TRAP: the batched-vs-solo parity check uses
// a fixed absolute tolerance — the logits are bf16, so ONE rounding
// step at a top logit near 2.25 is 0.015625 and a 1e-3 absolute
// epsilon REFUSES bit-clean rows (one row and two rows take
// different matmul kernels: not to the bit).
fn batched_matches_solo(batched: &[f32], solo: &[f32]) -> bool {
    batched
        .iter()
        .zip(solo)
        .all(|(a, b)| (a - b).abs() <= 1e-3) // fails on clean bf16 rows
}

// THE UNGUARDED-RATIO TRAP: the ratio bound without the floor
// collapses tighter as the row's top logit shrinks — small-logit
// rows get a bound below the dtype's own step and flake on rows
// that never diverged.
fn batched_matches_solo_ratio(batched: &[f32], solo: &[f32]) -> bool {
    let top = solo.iter().fold(0.0f32, |m, w| m.max(w.abs()));
    batched
        .iter()
        .zip(solo)
        .all(|(a, b)| (a - b).abs() <= 2f32.powi(-6) * top)
}"
                .to_string(),
            fixed_code: r"// THE FIXED POSTURE: the bound is a RATIO to the row's top logit in
// steps of the logits' own dtype, with the @max(1, top) floor
// carried — on small-logit rows the bound holds at the ABSOLUTE
// 2^-6 (the floor keeps the multiplier's operand at >= 1) instead of
// collapsing below the dtype's step as top -> 0.
fn batched_matches_solo(batched: &[f32], solo: &[f32]) -> bool {
    let mut top: f32 = 0.0;
    let mut diff: f32 = 0.0;
    for (w, x) in solo.iter().zip(batched) {
        top = top.max(w.abs()); // the twin's own magnitude sets the scale
        diff = diff.max((w - x).abs());
    }
    // 2^-6 * max(1, top): the floor is part of the bound — never
    // quote the ratio alone (it overstates tightness on small rows).
    diff <= 2f32.powi(-6) * 1f32.max(top)
}

#[test]
fn batched_row_holds_to_dtype_steps_of_its_solo_twin() {
    let solo = [2.25f32, -1.0, 0.5, -2.0];
    let mut batched = solo;
    batched[0] += 0.015625; // one bf16 step at top = 2.25
    assert!(batched_matches_solo(&batched, &solo));
}"
                .to_string(),
            context_notes: Some("GRADE: B− decision content, suggestion-only NotBenchable-by-domain — the win metric is TEST-BOUND HONESTY (a parity band that neither refuses clean dtype-coarse rows nor hides real divergence), no latency axis the validator hosts. SOURCE: ddalcu/mlx-serve @ 00687aaa2703aab2ca285a3a7a0182584ada8dbb (tag v26.12.3, MIT; delta window 96311b26..00687aa; T0 re-clone HEAD == pin EXACT). Anchors: src/plugins/gemma3/proof_test.zig:300-303 docstring — attributed verbatim: \"/// `expectBatched` where no tape recorded batched rows. A slot's batched row depends on its own state alone: slot A stepped beside B and its copy beside C (other tokens, same length) give bit-equal rows. Each batched row, the padded companions' too, holds to 2^-6 of the top logit of its twin decoding alone (two bf16 steps of it): one row and two rows take different matmul kernels, so not to the bit, and the logits are bf16, so one rounding apart is a step.\" + the implemented bound :360: `if (!(diff <= 0x1p-6 * @max(1, top))) {` with top/diff accumulated :353-358 (`top = @max(top, @abs(w)); diff = @max(diff, @abs(w - x));`). THE LAW: (a) the bound is a RATIO to the row's top logit in steps of the logits' OWN dtype — `diff <= 2^-6 * top`; an absolute epsilon neither passes clean rows (bf16 ULP at 2.25 = 0.015625 makes 1e-3 absolute fail on bit-clean rows) nor scales with the row it guards; (b) THE FLOOR (the T0 falsifier carried in-rule): the implemented form carries `@max(1, top)` — the multiplier's operand never drops below 1, so on small-logit rows the bound holds at the ABSOLUTE 2^-6 (= 1/64) instead of collapsing tighter as top -> 0; carry the floor verbatim, never overstate tightness by quoting the ratio alone; (c) WHY dtype steps: one row and two rows take different matmul kernels, so not to the bit, and the logits are bf16, so one rounding apart is a step — the band is measured in the units the output actually quantizes to. REGIME: batched-vs-unbatched parity tests over floating outputs with a coarse dtype (bf16/f16 logits, batched attention rows, chunked kernel outputs). ANTI-REGIMES: bit-equality is achievable (same kernel both postures — assert bits, never a band); the dtype is f64/f32 with one-ULP goals (a tighter pin than the band; the band is for dtype-coarse outputs); the bound guards security-relevant equality (constant-time — a band is the wrong instrument there); a tape RECORDED the batched rows (compare against the tape, not a band — the source's expectBatchedAsSolo is explicitly the no-tape path). ADJUDICATIONS both directions (research row 20, dedup verified at landing HEAD): kernel_opt bit-equal-fusion-mirrors-reference-reduction-regime (B242) owns the BIT-EQUAL tier — a fused kernel mirrors the reference reduction so equality is to the bit, regime-gated; THIS owns the BOUNDED tier beside it — postures that provably cannot be bit-equal (different matmul kernels at different batch widths) get a dtype-step-aware band, never an absolute epsilon. COMPOSE-NEVER-MERGE: a lane composes both (bit-equal where the reduction is mirrorable, the band where the kernel differs); merging them would either demote the band to bit-equality (false refusals on clean rows) or loosen the bit tier to a band (real divergence hidden). GREPS run (zero corpus owners): batched…parity / top logit / dtype…step / absolute epsilon / 2^-6 over the rust_perf corpus — zero. UPSTREAM: n/a — v26.12.3 tagged release. Fixture b515_perf f515_r20a (decision table: a bit-clean pair holds; one bf16 step at top = 2.25 (diff 0.015625) holds while a 1e-3 absolute epsilon refuses the SAME pair (the trap); the floor arm: a small-logit row (top = 0.25) with absolute drift 0.01 — the pure-ratio bound (0.0039) would refuse, the floored bound (2^-6 * 1 = 0.015625) holds; a real divergence (diff beyond the bound) refuses). Plan 491 / Research 515. Batch 515.".to_string()),
            // Not benchable: test-bound honesty.
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R24 — the transition-ownership law (greps finalize…evict /
        // evicting…until / state…flip / countLoaded hit NOTHING in
        // rust_perf). KIN: compose evict-running-request-tail-first-
        // protect-prefix (B492 entries_129) both directions — that
        // owns the eviction ORDER law, THIS the completion-visibility
        // law; cite sec device-live-resource-no-freeing-drop-quiescence-
        // close (B439) adjacent. ──
        PerfRule {
            rule_id: "evicting-until-finalize".to_string(),
            name: "an async teardown splits transition ownership — the worker does the work (frees the memory), the LOCK OWNER publishes the state flip under the mutex — so between work-done and flip-published the model stays EVICTING: no load claims its slot early, the cap-check still counts it (.ready or .evicting), and the error-name clear rides the flip FACE (count-neutral, the stream instance, Batch 623 / Plan 616 / Research 620 — permalloy @ 1f2713804, MIT): SSE hold-until-forward-confirmed — 'What an event stream sends waits here for `flush` once `hold` was called: none of it is out while the forward it came from may still turn out to have failed' (http.zig:65-67); the OOM arm kills the CONNECTION ('Out of memory: a stream with an event missing would be a wrong one' → dead, :217-220); Run.close confirms every forward before the held tokens go out (api.zig:1048-1053) — the mirror law on the SSE plane beside this rule's eviction latch.".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r"// THE WORKER-FLIPS TRAP: the unload worker publishes the state
// flip the moment its free() returns — a load that arrives between
// work-done and accounting-settle claims the slot while the memory
// is still mid-free (double-booked), and the failure string from the
// previous state lingers because the clear lives somewhere else.
impl Worker {
    fn unload(&self, m: &Model) {
        m.free_memory();                    // the work
        let mut st = self.state.lock();
        st.insert(m.id, State::Unloaded);   // the worker ALSO publishes
    }                                       // — outside the lock owner's view
}

fn try_begin_load(reg: &Registry, id: &str) -> bool {
    // treats anything not-Ready as claimable: an EVICTING slot (work
    // done, flip not yet published, slot not yet free) is claimed early.
    reg.state_of(id) != State::Ready
}

fn count_loaded(reg: &Registry) -> u32 {
    // the cap-check counts only `.ready` — an in-flight eviction's
    // slot looks FREE to the cap check while its memory is still
    // settling: the next load overcommits.
    reg.states().filter(|s| **s == State::Ready).count() as u32
}"
                .to_string(),
            fixed_code: r"// THE FIXED POSTURE: transition-ownership split — the worker does
// the WORK, the LOCK OWNER publishes the STATE flip. Between
// work-done and flip-published the model stays EVICTING: no load
// claims the slot early, the cap-check still counts it, and the
// error-name clear rides the flip (scoped to the transition).
impl Worker {
    fn unload(&self, m: &Model) {
        m.free_memory(); // the work only — no state written here
    }
}

impl Registry {
    /// LOCK OWNER: finalize the eviction after the worker's unload
    /// landed. Flips evicting -> unloaded; the error-name clear
    /// RIDES the flip, scoped to the transition.
    fn finalize_eviction(&self, m: &Model) {
        let mut st = self.state.lock();
        st.insert(m.id, State::Unloaded);
        st.set_error(m.id, None);
    }

    /// The cap-check counts READY or EVICTING: an in-flight eviction
    /// still occupies its slot until the flip publishes.
    fn count_loaded(&self) -> u32 {
        self.states()
            .filter(|s| matches!(s, State::Ready | State::Evicting))
            .count() as u32
    }

    fn try_begin_load(&self, id: &str) -> bool {
        // claimable ONLY after the flip — never mid-eviction.
        self.state_of(id) == State::Unloaded
    }
}"
                .to_string(),
            context_notes: Some("GRADE: B− decision content, suggestion-only NotBenchable-by-domain — the win metric is COMPLETION VISIBILITY (no load claims a slot whose memory is mid-free; the cap-check never undercounts during an in-flight eviction), no latency axis the validator hosts. SOURCE: ddalcu/mlx-serve @ 00687aaa2703aab2ca285a3a7a0182584ada8dbb (tag v26.12.3, MIT; delta window 96311b26..00687aa; T0 re-clone HEAD == pin EXACT). Anchors: src/host/registry/registry.zig:988-991 docstring — attributed verbatim: \"/// Phase D: finalize an eviction after `unloadResident()` has been called on the inference thread. Caller holds `mutex`. Updates the summed-bytes accounting and flips state to `.unloaded`.\" + :990 `pub fn finalizeEvictionLocked` with the flip :998-999 (`entry.state = .unloaded; entry.error_name = null;`) — the error-name clear RIDES the flip, scoped to the transition. The verbatim test :1970: `test \"ModelRegistry: an unloading model stays evicting until finalizeEvictionLocked, so no load claims it early\"` — body: markEvictingLocked -> unloadResident() -> still LoadState.evicting -> tryBeginLoadLocked REFUSED -> finalizeEvictionLocked -> unloaded -> tryBeginLoad succeeds. The cap-check :1004-1013 (countLoadedLocked) counts `.ready or .evicting` — the slot is not free until the lock owner says so. THE LAW: transition-ownership split on an async teardown: the WORKER does the work (unloadResident frees the memory), the LOCK OWNER publishes the state flip (finalize under the mutex). Between work-done and flip-published the model stays `.evicting`: (a) no load claims its slot early (tryBeginLoad refuses on `.evicting`); (b) the cap-check still counts it (.ready or .evicting — the slot is occupied until the flip); (c) the error-name clear rides the flip — scoped to the transition, never a separate clear that can leave a stale failure string on a fresh state. REGIME: any state machine where an async worker completes work and a lock-owning coordinator publishes the state (eviction, connection teardown, cache invalidation, shard retirement). ANTI-REGIMES: single-threaded state machine (no worker/lock split — flip inline); the worker IS the lock owner at completion (flip inline under its own lock); the intermediate state must be observable as WORK-DONE (an observability lane reading a done-but-unpublished state — out of scope; the state deliberately says evicting). ADJUDICATIONS both directions (dedup verified at landing HEAD): evict-running-request-tail-first-protect-prefix (B492 entries_129) owns the eviction ORDER law — tail-first, prefix-protected, the per-position registry + the release law on remove/promote/evict/clear; THIS owns the eviction COMPLETION-VISIBILITY law — the state flip's ownership + the until-finalize refusal window. An eviction plane composes both (which order to evict + who publishes the flip). Cited adjacent: device-live-resource-no-freeing-drop-quiescence-close (B439 sec) — the WHEN-TO-LEAK axis (no freeing Drop on device-live resources, explicit close at quiescence); adjacent (both split who-works from who-publishes, different surface: resource Drop vs state flip), compose-cite never merged. GREPS run (zero corpus owners): finalize…evict / evicting…until / state…flip / countLoaded over the rust_perf corpus — zero. UPSTREAM: n/a — v26.12.3 tagged release. Fixture b515_perf f515_r24a (decision table: work-done-before-flip -> state still Evicting, try_begin_load refuses, count_loaded still counts 1; finalize -> Unloaded + error cleared, try_begin_load succeeds, count_loaded 0; the anti-regime: the worker-flips trap lets a load claim a slot whose bytes are still accounted (mid-free) — the hazard the ownership split exists to prevent). Plan 491 / Research 515. Batch 515.".to_string()),
            // Not benchable: completion-visibility metric.
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
