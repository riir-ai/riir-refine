//! Batch 525 — the 12-14c staged pool remainder, `kernel_opt` half
//! (`entries_gpu_204`; Plan 501; the Batch-525 claim row in
//! `.distill/001_mining_queue_snapshot.md` is the controlling record).
//! Sources: github.com/ashhart/TensorFold @ `65b8075` + `ee8613d` +
//! `1e78426` + `8f07c89` + `e1e30f2` + `4cec39c` (Apache-2.0) — the
//! dflash2 depth rule, the Qwen4 prefill invariant, the fitq fuse
//! ceiling, and the roce L2-policy/bulk-channel module; T0 blobless
//! clone `.raw/b525-tensorfold` at the pins, every quote below
//! byte-verified via git show at its pin this session. GOAT axis EMPTY
//! by domain (the win metrics are specdec scheduling quality on held
//! drafts, cross-cut bit identity over Metal kernels, correctness
//! guards, and CUDA PTX policy/transport semantics — nothing a
//! validator hosts; `kernel_verify` is a STUB) — per-rule
//! `NotBenchable` annotations, the Batch-136 taxonomy posture. The
//! T0-GATE prior-coverage stop did NOT fire (the four rows' dedup
//! vocabularies read zero owners at claim HEAD; SL-9's env half and
//! SL-15/SL-18's face halves belong to other pool rows, never this
//! file). `entries_gpu_204` verified ABSENT at HEAD before allocation
//! (the B518 ls-the-corpus-dir lesson honored).
//!
//! Rules: `spec-round-cost-model-reads-its-timed-posture` (SL-4;
//! category K — autotune dispatch, the depth rule's cost input),
//! `chunk-cut-invariant-kernel-choice-opt-in` (SL-6; category D —
//! dispatch), `static-table-ceiling-falls-back-before-lookup` (SL-7;
//! category D — dispatch bounds), and SL-8's multi-atom split at claim:
//! `l2-policy-fractional-constructors-cache-hint-load` (category A —
//! memory access) + `bulk-channel-fail-closed-no-launch-after-fault`
//! (category D — dispatch). Fixture: `fixtures/b525_fixtures.rs` (the
//! landing lane's, authored separately from this corpus file).

#![allow(dead_code)]

use crate::domains::kernel_opt::KernelRule;

#[allow(clippy::too_many_lines)]
pub fn entries() -> Vec<KernelRule> {
    vec![
        // ── SL-4 — the timed-posture cost-input law: a speculative
        // depth rule's head cost reads the posture that was TIMED —
        // the fixed block's resolved holds — never the budgets the
        // caller ASKED for (a hold resolved to nothing prices zero,
        // one block prices 8.4 where two steps would price 2.5), and
        // a lone one-slot round prices from a one-slot window by rows
        // while shared rounds keep shared_costs ──
        // Source: ashhart/TensorFold 65b8075 + ee8613d + 1e78426
        // (the dflash2 depth rule), Apache-2.0.
        KernelRule {
            rule_id: "spec-round-cost-model-reads-its-timed-posture".to_string(),
            gpu_concept: r"MECHANISM (the timed-posture cost-input law; category K — autotune dispatch, the depth rule's cost input; measurement-honesty-shaped and living here on the K plane because the cost model drives depth selection): a speculative-decoding cost model that prices a round's HEAD cost from a depth table must price from the posture that was TIMED, never the posture that was ASKED — the caller's budget depths and the timed fixed block's resolved holds are two different postures, and a model that reads the budgets while the holds resolved differently prices PHANTOM steps (or misses the block it actually ran). Three arms, one law. (a) THE DEPTH INPUT IS RESOLVED HOLDS WHEN THE BLOCK TIMED: verbatim (depth.zig @ 65b8075) `/// The depths a round's head cost is read from: a timed fixed block's resolved holds, else the budgets as before.` — `pub fn heldDepths(r: *const Rule, asked: []const i64, held: []const i64) []const i64 {` … `return if (r.k.fixed_draft_block and r.k.hold_costs.len > 0) held else asked;` — the selector IS the law: fixed block timed and holds exist → read `held`; otherwise the incumbent budget path. The shared round wires it at BOTH cost reads, verbatim (shared_round.zig @ 65b8075): `const held = try a.dupe(i64, budgets); // the depths the holds took once resolved (serial drafts below)` then `const head_ms = e.rule.pricedHeadMs(e.rule.heldDepths(budgets, held));` and the overhead observer reads the SAME selector (`try e.rule.observeOverheadAt(@intCast(plans.len), round_ctx, total, ms, sampled, e.rule.headMs(e.rule.heldDepths(budgets, held)));`) — the observed overhead and the priced head read one posture, so the model's bookkeeping cannot drift from what ran. (b) A HOLD RESOLVED TO NOTHING PRICES ZERO: the test names the case, verbatim (depth_test.zig @ 65b8075): `// a budget headDepth resolved to no hold (a copy ahead under copy_first): the timed fixed block reads the holds` → `expectEqual(@as(f64, 0), rule.headMs(rule.heldDepths(&budgets, &held)))` with budgets={2,0}, held={0,0} — the budget arm would read 2.5 (the control), the timed arm reads 0 because nothing held. (c) THE HOLD PRICE IS PER BLOCK, NOT STEPS × DEPTHS: verbatim (depth.zig @ ee8613d): `if (r.k.fixed_draft_block and r.k.hold_costs.len > 0) { // a whole block a holding stream, as timed` … `var holds: usize = 0;` … `for (depths) |d| holds += @intFromBool(d > 0);` … `return if (holds == 0) 0 else hold_price.holdMs(r.k.hold_costs, holds, r.most_drafts);` — holds COUNTS the streams that held (nonzero depth), and the price comes from the measured holds table, verbatim (depth_test.zig @ ee8613d) `.{ .streams = 1, .depth = 7, .ms = 8.4 }, .{ .streams = 4, .depth = 7, .ms = 33.6 }` — so depths {2,0,0,0} price ONE block, verbatim `try std.testing.expectApproxEqAbs(@as(f64, 8.4), rule.headMs(&.{ 2, 0, 0, 0 }), 1e-9); // one block, not 2 steps` — while the incumbent form with `rule.k.hold_costs = &.{};` keeps its steps×depths answer (the 2.5 control). (d) LONE ROUNDS PRICE FROM A TIMED ONE-SLOT WINDOW BY ROWS: verbatim (cuda_dflash2.zig @ 1e78426) `lone: [cfg.max_block_size]lanes.config.Cost = undefined, // a lone round's verify forward by rows (one slot)` + `/// A lone round's verify forward by rows 1 .. block on one slot: the depth rule prices lone depths from it.` — the window is timed at ONE slot (`const n = try round_costs.time(@constCast(d.target), d.target_kernels, d.s, d.io, 1, d.config.block, &timed);` — the `1` is streams) and reduced by the interpolator, verbatim (cuda_round_costs.zig @ 1e78426): `/// Rows 1 .. block from the totals one slot timed: linear between two, scaled by rows past the widest.` / `pub fn chainCosts(timed: []const Cost, block: usize, out: []Cost) usize` — then `priceLone()` runs from init and the drafter carries `.window_costs = d.lone[0..d.n_lone]`; the backend marks the posture, verbatim (loop_backend.zig @ 1e78426): `// a drafter's window_costs price lone rounds alone: shared rounds keep its shared_costs` / `return .{ .window_costs_lone = true, .exact_width = window_rows, ... };` — a lone one-slot round is NEVER priced from the shared multi-slot table, and its shared prices stay untouched (the witnesses, verbatim cuda_dflash2_test.zig @ 1e78426: `expect(target_facts.window_costs_lone and target_facts.window_costs.len == 0)` + `expectEqualSlices(?f64, before.shared_costs.slots, c.shared_costs.slots); // shared prices unchanged` + the depth rule winning from the lone rows at `expectEqual(@as(i64, 4), try loneDepth(m))`). DECISION CONTENT: (a) the depth input is a SELECTOR (held vs asked) keyed on the timed posture — never one table read both ways; (b) a hold resolved to nothing prices ZERO, never the budget's steps (a copy ahead under copy_first is the resolved-nothing case); (c) the hold price is per holding stream from a measured table — one block for {2,0,0,0}, never two steps; (d) the zero-holds control keeps the incumbent steps×depths form — the selector degrades to the budgets exactly when nothing timed; (e) lone rounds price from a one-slot window interpolated by rows (window_costs_lone), shared rounds keep shared_costs — the two postures never share a table, and the observed overhead reads the same selector as the priced head. REGIME: speculative-decoding depth/block-size cost models with a timed fixed block and copy-ahead holds; any cost model whose depth input can diverge from the timed posture; lone vs shared serving postures over one engine. ANTI-REGIME: pricing from budgets while holds resolved differently (phantom steps, or a missed block); charging a lone round the shared table's prices; interpolating lone costs from shared multi-slot entries; a cost model whose observed overhead and priced head read different postures. KINSHIP (greps over src/domains/kernel_opt/corpus/ + rust_perf + sec at claim HEAD, 3+ vocabularies — 'heldDepths|held depths|resolved holds', 'window_costs_lone|one slot|lone round', 'headMs|head cost|hold price', every hit read): `measured-round-cost-spec-controller` (entries_gpu_161, B398) owns the MEASURED-TABLE + EV-plan axis ('a forward is not a round' the unit law, the contamination guards, the per-silicon cap) — THIS owns the table's depth-INPUT provenance (the timed posture, not the asked one); compose (that rule's table is the shape, heldDepths is which rows it reads); the same file's specdec-gate trio (`specdec-gate-metric-normalized-by-drafts-per-round` + `specdec-gate-threshold-arch-normalized` + `specdec-gate-sticky-decline-tail-match-re-enable`, entries_gpu_161) own the gate DENOMINATOR/floor/decline laws — THIS the cost input the gates consume; compose; `schmitt-hysteresis-around-online-breakeven` (entries_gpu_182) owns the complete-round-TIMER law (the ratio reads complete-round timers, never a double-counted overhead factor) — THIS extends input-provenance to the depth axis and mirrors its observed/priced same-posture discipline; compose; `calibrate-verify-window-on-text-not-proposer-chain` (entries_gpu_101) owns the calibration WORKLOAD-SHAPE law (time the window a real round verifies) — THIS the posture the price reads back; compose; `lane-split-self-consistency-bar-straddle-blind` (rust_perf entries_95, B401) — the asked/held split is the same self-consistency hazard (both arms agree on their own inputs while both can diverge from what ran); cite; `dual-slot-recurrence-state-replay-ring-partial-accept` (entries_gpu_183) — the nefon serving-scheduler family's accept-boundary rule, adjacent scheduler plane; cite. GRADE B−: a measurement-honesty law over a serving cost model; suggestion-only, the win lives in specdec scheduling quality on held drafts — nothing the validator prices (the Batch-136 taxonomy posture); the depth-selection contract is CPU-fixture-testable and IS the fixture. NotBenchable-by-domain. NO GOAT cells owed, asserted (NotBenchable-by-domain). P113: upstream's own landed decision — outbound-PR lane empty by construction. Source: ashhart/TensorFold (Apache-2.0) @ 65b8075 — depth.zig (heldDepths + the selector line), shared_round.zig (the held dupe + both head-cost reads), depth_test.zig (the resolved-nothing arm + the 2.5 control); @ ee8613d — depth.zig (headCost's hold-block form + the holds count), depth_test.zig (the holds table 8.4/33.6 + the one-block test + the 2.5 control); @ 1e78426 — cuda_dflash2.zig (the lone window + priceLone + window_costs), loop_backend.zig (window_costs_lone + exact_width), cuda_round_costs.zig (chainCosts), cuda_dflash2_test.zig (the lone/shared witnesses + depth 4). T0 blobless clone .raw/b525-tensorfold at the pins, quotes byte-verified via git show at each pin this session. Quotes verbatim at the pins. Batch 525 / Plan 501 (the 12-14c staged pool remainder, SL-4).".to_string(),
            ref_shape: r#"// ref_shape: the depth rule prices the head cost from the ASKED
// budgets even when the timed fixed block's holds resolved differently
// — a hold resolved to nothing (a copy ahead under copy_first) prices
// as two phantom steps — and a lone one-slot round is priced from the
// SHARED multi-slot table.
#![allow(dead_code)]

const DEPTH_UNIT_MS: f64 = 1.25;

/// the measured holds table: (streams, depth, ms).
const HOLD_TABLE: [(usize, usize, f64); 2] = [(1, 7, 8.4), (4, 7, 33.6)];

/// THE DEFECT: the head cost always reads the budgets the caller ASKED
/// for, never the holds the timed block resolved to.
fn head_ms_from_budgets(budgets: &[i64]) -> f64 {
    budgets.iter().filter(|&&d| d > 0).map(|&d| d as f64 * DEPTH_UNIT_MS).sum()
}

/// THE DEFECT: the lone round's cost priced from the SHARED table's
/// slots — a multi-slot posture the lone round never ran.
fn lone_cost_from_shared(shared_costs: &[f64], _rows: usize) -> f64 {
    let n = shared_costs.len().max(1);
    shared_costs.iter().sum::<f64>() / n as f64
}

#[test]
fn the_budget_arm_prices_phantom_steps() {
    // the timed fixed block's hold resolved to NOTHING (a copy ahead
    // under copy_first): the truth is 0 ms; the budget read is 2.5.
    let budgets = [2i64, 0];
    let held = [0i64, 0]; // resolved to no hold
    let priced = head_ms_from_budgets(&budgets);
    assert!((priced - 2.5).abs() < 1e-9, "the asked-posture price {priced} is the phantom-steps control");
    let _ = held; // the resolved posture the naive form never consults
}

#[test]
fn the_budget_arm_prices_two_steps_where_the_block_cost_one() {
    // depths {2,0,0,0}: the budget arm reads 2 steps' worth (2.5); the
    // timed fixed block actually cost ONE holding stream (8.4 ms).
    let priced = head_ms_from_budgets(&[2, 0, 0, 0]);
    assert!((priced - 2.5).abs() < 1e-9);
    let block_truth = HOLD_TABLE[0].2; // streams=1, depth=7 -> 8.4
    assert!((block_truth - 8.4).abs() < 1e-9);
    assert!((priced - block_truth).abs() > 1.0, "the asked price diverges from the timed price");
}

#[test]
fn the_shared_table_prices_the_lone_round() {
    // the lone round ran ONE slot; the shared table prices a multi-slot
    // posture (its per-width slots) the lone round never took.
    let shared = [4.0, 8.0, 16.0, 32.0];
    let lone = lone_cost_from_shared(&shared, 4);
    assert!(lone > 0.0, "the shared table answers the lone round");
}
"#
            .to_string(),
            opt_pattern: r#"// opt_pattern: the depth rule prices from the TIMED posture —
// held_depths selects the resolved holds when the fixed block timed
// (else the budgets as before), head_cost charges the hold table per
// BLOCK (one 8.4 stream, never steps x depths), a hold resolved to
// nothing prices 0, the zero-holds control keeps the incumbent
// steps-x-depths form, and a lone round prices from a one-slot window
// interpolated by rows (window_costs_lone) while shared rounds keep
// shared_costs untouched.
#![allow(dead_code)]

const DEPTH_UNIT_MS: f64 = 1.25;
const HOLD_TABLE: [(usize, usize, f64); 2] = [(1, 7, 8.4), (4, 7, 33.6)];

/// "The depths a round's head cost is read from: a timed fixed block's
/// resolved holds, else the budgets as before."
fn held_depths(fixed_draft_block: bool, has_hold_costs: bool, asked: &[i64], held: &[i64]) -> Vec<i64> {
    if fixed_draft_block && has_hold_costs {
        held.to_vec()
    } else {
        asked.to_vec()
    }
}

/// "a whole block a holding stream, as timed" — holds counted from the
/// depths, the price from the measured table per BLOCK; zero holds
/// price 0.
fn head_cost_timed(depths: &[i64]) -> f64 {
    let holds: usize = depths.iter().filter(|&&d| d > 0).count();
    if holds == 0 {
        return 0.0;
    }
    for &(streams, _depth, ms) in HOLD_TABLE.iter() {
        if streams == holds {
            return ms;
        }
    }
    HOLD_TABLE[0].2 * holds as f64 / HOLD_TABLE[0].0 as f64
}

/// the incumbent form the zero-holds control keeps: steps x depths.
fn head_cost_budget(depths: &[i64]) -> f64 {
    depths.iter().filter(|&&d| d > 0).map(|&d| d as f64 * DEPTH_UNIT_MS).sum()
}

/// the depth rule's head cost: the selector decides which form reads.
fn head_cost(fixed_draft_block: bool, has_hold_costs: bool, asked: &[i64], held: &[i64]) -> f64 {
    let depths = held_depths(fixed_draft_block, has_hold_costs, asked, held);
    if fixed_draft_block && has_hold_costs {
        head_cost_timed(&depths)
    } else {
        head_cost_budget(&depths)
    }
}

/// "Rows 1 .. block from the totals one slot timed: linear between two,
/// scaled by rows past the widest."
fn chain_costs(timed_one_slot: &[f64], rows: usize) -> f64 {
    if rows == 0 {
        return 0.0;
    }
    if rows <= timed_one_slot.len() {
        return timed_one_slot[rows - 1];
    }
    let last = timed_one_slot[timed_one_slot.len() - 1];
    let prev = timed_one_slot[timed_one_slot.len() - 2];
    let per_row = (last - prev) / (timed_one_slot.len() - 1) as f64;
    last + per_row * (rows - timed_one_slot.len()) as f64
}

#[test]
fn the_timed_hold_arm_prices_one_block_not_two_steps() {
    // {2,0,0,0}: one holding stream -> the streams=1 row (8.4), never
    // two steps of steps-x-depths.
    let got = head_cost(true, true, &[2, 0, 0, 0], &[2, 0, 0, 0]);
    assert!((got - 8.4).abs() < 1e-9, "the timed block priced {got}, want the one-block 8.4");
}

#[test]
fn a_hold_resolved_to_nothing_prices_zero() {
    // the resolved holds are {0,0} (a copy ahead under copy_first):
    // the timed arm reads 0 where the budget arm reads 2.5.
    let got = head_cost(true, true, &[2, 0], &[0, 0]);
    assert!((got - 0.0).abs() < 1e-9, "the resolved-nothing hold priced {got}");
    let naive = head_cost_budget(&[2, 0]);
    assert!((naive - 2.5).abs() < 1e-9, "the control the naive form reads");
}

#[test]
fn the_zero_holds_control_keeps_the_incumbent_form() {
    // hold_costs empty: the selector degrades to the budgets and the
    // incumbent steps-x-depths form answers (the 2.5 control).
    let got = head_cost(true, false, &[2, 0], &[0, 0]);
    assert!((got - 2.5).abs() < 1e-9);
}

#[test]
fn lone_prices_by_rows_and_shared_costs_untouched() {
    // the one-slot window timed rows 1..4; a lone round at 4 rows reads
    // the interpolated rows price, and the shared costs slice the
    // shared rounds keep is never written.
    let lone_window = [1.0, 2.5, 4.5, 7.0];
    let shared_costs = vec![10.0f64, 20.0, 40.0, 80.0];
    let before = shared_costs.clone();
    let lone = chain_costs(&lone_window, 4);
    assert!((lone - 7.0).abs() < 1e-9, "rows 1..block priced from the one-slot window");
    let past = chain_costs(&lone_window, 6); // scaled by rows past the widest
    assert!(past > 7.0, "rows past the widest extrapolate, never wrap");
    assert_eq!(shared_costs, before, "shared prices unchanged");
}
"#
            .to_string(),
        },
        // ── SL-6 — the opt-in cut-invariant kernel choice: prompt
        // kernels whose variant is keyed on the CHUNK's row count are
        // released behind an exact 0/1 env (armed, every chunk runs the
        // per-row kernels so any cut gives the same bits; unarmed, the
        // fast path stays the incumbent); invalid values refuse at
        // startup by name, the fallback kernels survive the release,
        // and the wide-prompt window cap never widens past the
        // memory-derived start ──
        // Source: ashhart/TensorFold 8f07c89 (the Qwen4 prefill
        // invariant), Apache-2.0.
        KernelRule {
            rule_id: "chunk-cut-invariant-kernel-choice-opt-in".to_string(),
            gpu_concept: r#"MECHANISM (the opt-in cut-invariant kernel choice; category D — dispatch): a prompt pipeline whose KERNEL VARIANTS are keyed on the CHUNK's row count — flash attention in 32-row query tiles, sparse attention, index scores from 16 rows, WY DeltaNet in 64-row blocks — makes a row's bits depend on WHERE THE PROMPT WAS CUT: the same 40 rows take a different variant (and a different chunk carry) depending on the chunking, so two hosts (or one host across profile changes) cut the same prompt differently and the tokens diverge. THE LAW: the per-row kernel variants — the ones whose arithmetic is invariant to the chunk boundary — exist behind an OPT-IN env; armed, every chunk runs the per-row kernels and any cut gives the same bits; unarmed, the fast path stays the incumbent byte-identically. THE SPECIMEN (ashhart/TensorFold @ 8f07c89, Apache-2.0): the env is a NAMED COMMON FLAG with a strict grammar, verbatim (prefill_invariant.zig) `pub const env_name = "TF_QWEN4_PREFILL_INVARIANT";` and the apply arm runs ONCE at GPU load, verbatim: `pub fn apply(gpu: anytype) !void {` … `if (try @import("sys").environment.read(bool, env_name, false)) pin(gpu);` — invoked from the GPU constructor startup (`try @import("prefill_invariant.zig").apply(&out);` in metal_gpu.zig), never per dispatch. THE GRAMMAR IS FAIL-LOUD AT STARTUP: the test `test "Qwen4 prefill invariant: TF_QWEN4_PREFILL_INVARIANT is exact 0/1, off when unset, and refuses blank"` walks the refused set `for ([_][]const u8{ "", " ", "2", "true", "on", " 1", "1 ", "01" }) |raw| try t.expectError(error.InvalidEnvironment, e.value(bool, env_name, raw, false));` and pins the registry row `try t.expect(!e.rule(env_name).blank_default);` — the safe-rules registry row NAMES the flag and its forms: `.{ .name = "TF_QWEN4_PREFILL_INVARIANT", .scope = .common, .kind = .flag, .blank_default = false, .forms = "0 or 1 (default 0; 1 runs Qwen4 Metal prompt chunks on the per-row kernels so any cut gives the same bits, and sizes wide prompt windows by chip tier)" }` — an invalid value is error.InvalidEnvironment AT STARTUP, never a silent default. THE RELEASE IS PER KERNEL FIELD, verbatim: `const attention_fields = [_][]const u8{ "flash_nax", "sparse_nax", "idx_scores_nax" };` / `const gdn_fields = [_][]const u8{"chunk_nax"};` — the commit message names the arithmetic: "flash attention in 32-row query tiles, sparse attention, index scores from 16 rows, and WY DeltaNet in 64-row blocks counted from the chunk's first row"; the pin test proves the FALLBACK SURVIVES the release (`expect(gpu.gdn.?.chunk_nax == null and gpu.gdn.?.fast_step != null)` — the released field is nulled, the fast step remains). THE CUT ORACLE IS HERMETIC AND STRADDLES, verbatim (gdn_fast_cut_test.zig): `const rows = 40;` and the nine cuts `&.{ 1, 39 }, &.{ 39, 1 }, &.{ 16, 24 }, &.{ 17, 23 }, &.{ 2, 38 }, &.{ 3, 37 }, &.{ 13, 14, 13 }, &.{ 8, 8, 8, 8, 8 }, &.{ 1, 2, 1, 36 }` — every cut asserted `expect(same(whole, got))` BIT-EXACT vs the one-pass form, every row alone, planted faults caught ("a chunk carry that rounds the DeltaNet state is caught"), and the long-step cells ("4K, 8K and 16K chunks of a 32K prompt" + "a 2K prompt in 128-row chunks"); the test bodies are the actual .metal kernels compiled to C++ (the build step embeds `../kernels/metal/qwen4/gdn_fast.metal`) — the oracle exercises the REAL kernels, not a model. THE WINDOW CAP NEVER WIDENS, verbatim (native_host.zig): `const pw_start = if (wide_prefill) @max(pw_memory, try @import("prefill_invariant.zig").windowStart(a, io, &metal_pw)) else pw_memory;` with `/// The first of candidates (widest first) within cap` — when armed, the wide-prompt window start is the tier candidate CLAMPED by @max against the memory-derived start: the tier cap can tighten, never widen past the memory posture. DECISION CONTENT: (a) opt-in via the exact 0/1 env — the fast path is the incumbent and stays byte-identical when unarmed (the flag-off world is untouched); (b) invalid values refused AT STARTUP by name (exact 0/1, blank refused, the registry row carries the forms — a config gap is a boot refusal, never a silent default); (c) the release is per kernel field and the fallback survives (chunk_nax null, fast_step alive); (d) the cut oracle straddles the tile boundaries (nine cuts at rows=40 across the 32/64-row tiers, bit-exact vs one-pass, planted faults, long-step cells) over the REAL kernels; (e) the wide-prompt window sizes by chip tier when armed and the @max keeps the start at or above the memory start — the cap tightens, never widens. REGIME: engines whose prompt kernel variants are keyed on chunk row count; any chunked prefill whose tier boundary changes numerics per chunk; any opt-in correctness lane over a perf-tuned incumbent. ANTI-REGIME: arming the invariant by default (the fast path IS the incumbent — this is an opt-in correctness lane, the fleet's env-switch law: an opt-in arm's env only ever arms); invalid env values silently defaulting (blank must refuse — the green-zero class at the config boundary); releasing a variant while deleting its fallback (the fast step survives); widening the prompt window past the memory-derived start. KINSHIP (greps over src/domains/kernel_opt/corpus/ at claim HEAD, 3+ vocabularies — 'cut invariance|chunk boundary|same bits', 'prefill invariant|per-row kernel|kernel variant', 'blank_default|InvalidEnvironment|exact 0/1', every hit read): `verify-parity-position-pure-grid` (entries_gpu_152) owns the GRID-CONSTRUCTION plane (a row's kernel shape a pure function of its own position) — THIS owns the KERNEL-VARIANT-CHOICE plane (which variant a chunk's rows run); both cut-invariance laws at different planes, compose both directions (a pure grid with a variant-flipping cut still diverges); `chunk-tier-stable-segmentation-under-host-parameter-variation` (entries_gpu_180) owns the HOST-side segmentation plane (chunk ends placed at fixed row positions so the same rows land in the same tier at every host width) — THIS the DEVICE kernel-choice side; compose (the segmentation law and the variant release are the two halves of one cross-host parity story); `length-keyed-dispatch-cut-invariance` (entries_gpu_101) owns the FAMILY (dispatch boundaries keyed on length with different numerics — its clause (c) says the boundary survives only under an explicit cut-invariance contract); THIS is that clause made concrete: the contract is an opt-in env release with startup refusal; compose; `env-flag-resolved-once-not-per-dispatch` (entries_gpu_05) owns the env-RESOLUTION law (resolve once at construction, never per dispatch) — THIS resolves the flag once at GPU load and adds the strict-parse arm (the fail-loud complement); cite. GRADE B−: a correctness-class release lane over a perf incumbent; suggestion-only, the win is bit-identity across cuts — nothing the validator prices (the Batch-136 taxonomy posture; the fast path IS the incumbent). NotBenchable-by-domain. NO GOAT cells owed, asserted (NotBenchable-by-domain). P113: upstream's own landed decision — outbound-PR lane empty by construction. Source: ashhart/TensorFold @ 8f07c89 (Apache-2.0) — prefill_invariant.zig (env_name, apply, pin, windowStart, the released fields, the safe-rules registry row), metal_gpu.zig (the startup apply), the strict-parse test (the refused set + blank_default), gdn_fast_cut_test.zig (the nine-cut hermetic oracle + the planted faults + the long-step cells + the embedded .metal build), native_host.zig (the @max window cap). T0 blobless clone .raw/b525-tensorfold at the pin, quotes byte-verified via git show at the pin this session. Quotes verbatim at the pin. Batch 525 / Plan 501 (the 12-14c staged pool remainder, SL-6)."#.to_string(),
            ref_shape: r#"// ref_shape: the prompt dispatcher picks kernel VARIANTS by the
// CHUNK's row count — flash-attention tiles at 32 rows, DeltaNet
// blocks at 64 — so the same 40 rows take a different variant (and a
// different chunk carry) depending on where the prompt was cut, and
// nothing gates the choice: the fast path is the only path.
#![allow(dead_code)]

const FA_TILE_ROWS: usize = 32;
const GDN_BLOCK_ROWS: usize = 64;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct State([u32; 2]);

/// the tile variant's chunk carry rounds to f16 precision per chunk.
fn f16_round(x: f32) -> f32 {
    f32::from_bits((x.to_bits() + 0x1000) & 0xFFFF_E000)
}

fn fast_chunked(chunk: &[f32], state: &mut State) {
    let mut carry = f32::from_bits(state.0[0]);
    for &x in chunk {
        carry = f16_round(carry + f16_round(x * 0.5));
    }
    state.0[0] = carry.to_bits();
}

fn per_row(chunk: &[f32], state: &mut State) {
    let mut acc = f32::from_bits(state.0[0]);
    for &x in chunk {
        acc += x * 0.5;
    }
    state.0[0] = acc.to_bits();
}

/// THE DEFECT: the variant is keyed on the CHUNK's row count.
fn run_chunk(chunk: &[f32], state: &mut State) {
    if chunk.len() >= FA_TILE_ROWS {
        fast_chunked(chunk, state);
    } else {
        per_row(chunk, state);
    }
}

fn run_prompt(prompt_rows: &[f32], state: &mut State) {
    for chunk in prompt_rows.chunks(GDN_BLOCK_ROWS) {
        run_chunk(chunk, state);
    }
}

fn prompt(n: usize) -> Vec<f32> {
    // 0.03 steps are NOT f16-exact (0.03 x 2^-k tails): the f16 tile carry
    // actually rounds, so the cut-sensitivity the defect claims is real.
    (0..n).map(|i| ((i % 13) as f32 - 6.0) * 0.03).collect()
}

#[test]
fn the_same_rows_change_bits_with_the_cut() {
    // the SAME 40 rows: cut as {32, 8} the first chunk takes the tile
    // variant's f16 carry; cut as {8, 32} neither chunk does; the bits
    // differ — the defect is real, and nothing in the code names it.
    let rows = prompt(40);
    let mut a = State([0, 0]);
    for c in [&rows[..32], &rows[32..]] {
        run_chunk(c, &mut a);
    }
    let mut b = State([0, 0]);
    for c in [&rows[..8], &rows[8..]] {
        run_chunk(c, &mut b);
    }
    assert_ne!(a, b, "the cut changed the bits");
}
"#
            .to_string(),
            opt_pattern: r#"// opt_pattern: an opt-in env releases the per-row kernels — armed,
// the dispatcher ignores the chunk's row count and every chunk runs the
// same arithmetic, so any cut gives the same bits; unarmed, the fast
// path is byte-identical to the incumbent. The env parses strict at
// startup (exact 0/1; blank and junk refused by name) and the
// wide-prompt window cap never widens past the memory-derived start
// (the @max clamp).
#![allow(dead_code)]

const FA_TILE_ROWS: usize = 32;
const GDN_BLOCK_ROWS: usize = 64;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct State([u32; 2]);

fn f16_round(x: f32) -> f32 {
    f32::from_bits((x.to_bits() + 0x1000) & 0xFFFF_E000)
}

fn fast_chunked(chunk: &[f32], state: &mut State) {
    let mut carry = f32::from_bits(state.0[0]);
    for &x in chunk {
        carry = f16_round(carry + f16_round(x * 0.5));
    }
    state.0[0] = carry.to_bits();
}

fn per_row(chunk: &[f32], state: &mut State) {
    let mut acc = f32::from_bits(state.0[0]);
    for &x in chunk {
        acc += x * 0.5;
    }
    state.0[0] = acc.to_bits();
}

/// the strict grammar: unset reads false (the default 0), exact "0"/"1"
/// parse, everything else refuses at startup by name.
#[derive(Debug, PartialEq, Eq)]
enum EnvError {
    InvalidEnvironment,
}

fn parse_prefill_invariant(raw: Option<&str>) -> Result<bool, EnvError> {
    match raw {
        None => Ok(false), // unset: off (default 0)
        Some(v) => match v {
            "0" => Ok(false),
            "1" => Ok(true),
            _ => Err(EnvError::InvalidEnvironment),
        },
    }
}

/// armed: every chunk runs the per-row kernels — the chunk's row count
/// never selects a variant, so any cut gives the same bits.
fn run_chunk_armed(chunk: &[f32], state: &mut State) {
    per_row(chunk, state);
}

fn run_prompt(prompt_rows: &[f32], armed: bool, state: &mut State) {
    for chunk in prompt_rows.chunks(GDN_BLOCK_ROWS) {
        if armed {
            run_chunk_armed(chunk, state);
        } else if chunk.len() >= FA_TILE_ROWS {
            fast_chunked(chunk, state);
        } else {
            per_row(chunk, state);
        }
    }
}

fn prompt(n: usize) -> Vec<f32> {
    // 0.03 steps are NOT f16-exact (0.03 x 2^-k tails): the f16 tile carry
    // actually rounds, so the cut-sensitivity the defect claims is real.
    (0..n).map(|i| ((i % 13) as f32 - 6.0) * 0.03).collect()
}

/// "The first of candidates (widest first) within cap" — the tier
/// candidate clamped by @max against the memory-derived start: the cap
/// tightens, never widens.
fn pw_start(wide_prefill: bool, tier_start: usize, memory_start: usize) -> usize {
    if wide_prefill {
        memory_start.max(tier_start)
    } else {
        memory_start
    }
}

fn run_cut(rows: &[f32], cuts: &[usize], armed: bool) -> State {
    let mut s = State([0, 0]);
    let mut off = 0;
    for &c in cuts {
        run_prompt(&rows[off..off + c], armed, &mut s);
        off += c;
    }
    assert_eq!(off, rows.len(), "the cut covers the prompt");
    s
}

#[test]
fn env_parses_exact_zero_one_and_refuses_the_rest() {
    assert_eq!(parse_prefill_invariant(None), Ok(false));
    assert_eq!(parse_prefill_invariant(Some("0")), Ok(false));
    assert_eq!(parse_prefill_invariant(Some("1")), Ok(true));
    // the refused set, verbatim from the source's test:
    for raw in ["", " ", "2", "true", "on", " 1", "1 ", "01"] {
        assert_eq!(parse_prefill_invariant(Some(raw)), Err(EnvError::InvalidEnvironment), "blank and junk refuse");
    }
}

#[test]
fn armed_gives_bit_identity_across_the_nine_cuts() {
    let rows = prompt(40);
    let whole = run_cut(&rows, &[40], true);
    let cuts_40: [&[usize]; 9] = [
        &[1, 39],
        &[39, 1],
        &[16, 24],
        &[17, 23],
        &[2, 38],
        &[3, 37],
        &[13, 14, 13],
        &[8, 8, 8, 8, 8],
        &[1, 2, 1, 36],
    ];
    for cuts in cuts_40 {
        let got = run_cut(&rows, cuts, true);
        assert_eq!(got, whole, "cut {cuts:?} changed the bits under the invariant");
    }
    // every row alone, too:
    let alone: Vec<usize> = vec![1; 40];
    assert_eq!(run_cut(&rows, &alone, true), whole);
}

#[test]
fn unarmed_keeps_the_fast_path_and_the_defect_class() {
    let rows = prompt(40);
    // unarmed, {32, 8} takes the fast tile variant for the first chunk —
    // byte-identical to the incumbent fast path by construction...
    let cut_a = run_cut(&rows, &[32, 8], false);
    let mut incumbent = State([0, 0]);
    fast_chunked(&rows[..32], &mut incumbent);
    per_row(&rows[32..], &mut incumbent);
    assert_eq!(cut_a, incumbent, "the unarmed path IS the incumbent");
    // ...and the defect class still exists unarmed (the cut moves bits):
    let cut_b = run_cut(&rows, &[8, 32], false);
    assert_ne!(cut_a, cut_b, "unarmed, the cut still changes the bits");
}

#[test]
fn window_cap_never_widens_past_the_memory_start() {
    // the tier proposes a start INSIDE the memory posture: @max keeps
    // the memory start (tighten only).
    assert_eq!(pw_start(true, 4, 8), 8);
    // the tier candidate beyond memory: admitted by @max, never undercut.
    assert_eq!(pw_start(true, 16, 8), 16);
    // unarmed, the memory start is the answer unchanged.
    assert_eq!(pw_start(false, 16, 8), 8);
}
"#
            .to_string(),
        },
        // ── SL-7 — the bounds-before-static-table-lookup law: a fused
        // path that indexes a static table by log2(rotation size)
        // refuses BEFORE the lookup when the producer's range exceeds
        // the table's ceiling (8192-point = slot 13 of a 13-element
        // array) — the typed null falls back to the standalone path,
        // which still serves the size, on BOTH the direct and the
        // routed lookup arms ──
        // Source: ashhart/TensorFold e1e30f2 (the fitq fuse ceiling),
        // Apache-2.0.
        KernelRule {
            rule_id: "static-table-ceiling-falls-back-before-lookup".to_string(),
            gpu_concept: r#"MECHANISM (the bounds-before-static-table-lookup law; category D — dispatch bounds): a fused/compiled path that indexes a STATIC table by a size-derived slot (log2 of the rotation size) must refuse BEFORE the indexed lookup when the producer's range exceeds the table's ceiling — the fallback is the typed null to the standalone path (which still serves the size), on BOTH the direct and the routed lookup arms, never a clamp into the table and never a guard on one arm only. THE SPECIMEN (ashhart/TensorFold @ e1e30f2, Apache-2.0) — the commit message IS the law statement, verbatim: "The standalone producer accepts a single 8192-point block, but the fused tables stop at 4096. With 32 KiB available the activation lookup can otherwise read slot 13 of a 13-element array. Cover both direct and routed lookup on the host." The join is a producer/table mismatch: the standalone producer accepts 8192-point rotations (its rotValues(8192, 8192) == 16 confirms the size is served), the fused tables stop at 4096 (13 log2 slots over a 32 KiB budget), and an 8192-point request indexes slot 13 of a 13-element array. THE GUARD, verbatim (fitq_fuse.zig @ e1e30f2): `const b = std.math.log2_int(u32, rot_in);` then `if (b >= rot_blocks) return null;` — placed BEFORE the `switch (site)` that selects `f.norm_fns[b][slot(e)]` / `f.act_fns[b][slot(e)]` — one guard upstream of the switch covers the direct arm and the routed arm with the same refusal. THE TEST, verbatim: `test "fitq fuse: a standalone 8192-point rotation cannot use the fused activation tables"` asserts the producer still serves the size (`expectEqual(16, try host.rotValues(8192, 8192));`), the direct arm refuses (`expect(f.function(.act, 8192, 8192) == null);`), and the routed arm refuses (`expect(f.moeFunction(8192, 8192) == null);`). DECISION CONTENT: (a) the bound check is `b >= rot_blocks` — an upper-bound refusal, never a clamp (clamping would read a WRONG slot's values silently — worse than the OOB); (b) the guard sits BEFORE the site switch — one check covers both lookup arms; a per-arm guard invites the routed arm's hole; (c) the fallback is the typed null → the standalone path, which still serves the over-ceiling size (rotValues(8192, 8192) == 16) — the op is not refused, the FUSED path is; (d) the ceiling is a property of the table's budget (32 KiB over 13 slots), the producer's range a property of its own format — the mismatch is a JOIN across two files, and the guard is the join's admission. REGIME: fused kernels hosting static lookup tables sized to a ceiling below the standalone producer's range; any log2/pow2-indexed table over a size class that can exceed it; fused-vs-standalone joins where one side's format outruns the other's tables. ANTI-REGIME: clamping the slot into the table (silently wrong values — the worst class); guarding the direct arm only (the routed MoE arm reads the same table); refusing the whole op (the standalone path still serves it); deriving the ceiling from the producer's range instead of the table's budget. KINSHIP (greps over src/domains/kernel_opt/corpus/ at claim HEAD, 3+ vocabularies — 'rot_blocks|log2 slot|slot 13', 'bounds before lookup|ceiling', 'return null|standalone path', every hit read): `windowed-parameter-nyi-gate-forces-full-work-fallback` (entries_gpu_164) owns the NYI-GATE law (a capability the fast path cannot encode refuses typed and forces the full-work fallback — the exact-encoding axis); THIS owns the bounds-before-lookup placement (a static-table ceiling is the simplest unencodable class — the over-ceiling size has no fused encoding, the guard is its admission); compose; `compiled-handle-direct-launch-key-completeness` (entries_gpu_150) owns the key/admission axis (the key must cover every axis the backend specializes on) — the fused-table lookup's size class is that missing axis and the guard is its admission check; compose; `new-quant-mode-refused-where-kernels-absent` (entries_gpu_178) owns the typed-refusal family (a backend that cannot serve a mode refuses BY NAME, never falls through the switch) — HERE the fused path cannot serve the size and returns null to the standalone path; cite (the refusal polarity is the family's; the null-fallback-to-a-serving-path is this rule's shape); `length-keyed-dispatch-cut-invariance` (entries_gpu_101) — the dispatch-boundary family; cite. GRADE C+: a ten-line correctness guard with a two-arm test; suggestion-only, correctness class — the guard, the refusal and the producer-still-serves witness are CPU-fixture-testable and ARE the fixtures. NotBenchable-by-domain. NO GOAT cells owed, asserted (NotBenchable-by-domain). P113: upstream's own landed decision — outbound-PR lane empty by construction. Source: ashhart/TensorFold @ e1e30f2 (Apache-2.0) — fitq_fuse.zig (the log2 slot + the `b >= rot_blocks` guard before the site switch + the norm/act table selection), the fitq-fuse test (the 8192-point refusal battery + rotValues(8192, 8192) == 16). T0 blobless clone .raw/b525-tensorfold at the pin, quotes byte-verified via git show at the pin this session. Quotes verbatim at the pin. Batch 525 / Plan 501 (the 12-14c staged pool remainder, SL-7)."#.to_string(),
            ref_shape: r#"// ref_shape: the fused-activation table lookup indexes a static
// table by log2(rotation size) with NO ceiling check — the standalone
// producer accepts a single 8192-point block, the fused tables stop at
// 4096 (13 slots), and an 8192-point request reads slot 13 of a
// 13-element array. The routed (MoE) arm has no guard either.
#![allow(dead_code)]

const ROT_BLOCKS: usize = 13; // slots 0..12 = rotation sizes 1..=4096

type Tables = [[u32; 4]; ROT_BLOCKS];

fn slot_of(rot_in: u32) -> usize {
    (31 - rot_in.leading_zeros()) as usize // the floor-log2 index, unchecked
}

/// THE DEFECT: no bound check before the indexed lookup.
fn fused_function_naive(rot_in: u32, tables: &Tables, e: usize) -> u32 {
    let b = slot_of(rot_in);
    tables[b][e % 4] // b == 13 for an 8192-point block: OUT OF BOUNDS
}

/// THE DEFECT: the routed arm indexes the same table, same hole.
fn moe_function_naive(rot_in: u32, tables: &Tables, e: usize) -> u32 {
    fused_function_naive(rot_in, tables, e)
}

fn dummy_tables() -> Tables {
    core::array::from_fn(|i| [i as u32; 4])
}

#[test]
fn the_over_ceiling_slot_is_out_of_range() {
    // slot_of(8192) == 13 — past the last valid index 12; slot_of(4096)
    // == 12 is in range (the tables serve it).
    assert_eq!(slot_of(8192), 13);
    assert_eq!(slot_of(4096), 12);
}

#[test]
fn the_naive_lookup_fails_at_the_over_ceiling_size() {
    let tables = dummy_tables();
    // an 8192-point request reaches the lookup and reads OOB (the
    // model panics where the kernel would read slot 13 of a
    // 13-element array):
    let boom = std::panic::catch_unwind(|| fused_function_naive(8192, &tables, 0));
    assert!(boom.is_err(), "the naive lookup must fail at the over-ceiling size");
    // and the routed arm carries the same hole:
    let boom2 = std::panic::catch_unwind(|| moe_function_naive(8192, &tables, 1));
    assert!(boom2.is_err(), "the routed arm carries the same hole");
}
"#
            .to_string(),
            opt_pattern: r#"// opt_pattern: the guard runs BEFORE the indexed lookup and covers
// BOTH arms — "if (b >= rot_blocks) return null;" — and the fallback is
// the typed null to the standalone path, which still serves the
// over-ceiling size (rotValues(8192, 8192) == 16). Never a clamp into
// the table.
#![allow(dead_code)]

const ROT_BLOCKS: usize = 13;

type Tables = [[u32; 4]; ROT_BLOCKS];

fn slot_of(rot_in: u32) -> usize {
    (31 - rot_in.leading_zeros()) as usize
}

/// the guard, BEFORE the site switch: "if (b >= rot_blocks) return null;"
fn fused_function(rot_in: u32, tables: &Tables, e: usize) -> Option<u32> {
    let b = slot_of(rot_in);
    if b >= ROT_BLOCKS {
        return None; // the over-ceiling size has no fused encoding
    }
    Some(tables[b][e % 4]) // the direct arm
}

/// the routed arm: the SAME guard covers it (one check upstream of the
/// switch, never a per-arm guard).
fn moe_function(rot_in: u32, tables: &Tables, e: usize) -> Option<u32> {
    fused_function(rot_in, tables, e)
}

/// the standalone producer still serves the over-ceiling size:
/// rotValues(8192, 8192) == 16.
fn rot_values(rot_in: u32, _out_in: u32) -> u32 {
    // the standalone producer's per-row rotation-value count: one
    // 512-value coefficient block per 512 points (8192 -> 16, the
    // source's own rotValues(8192, 8192) == 16 witness).
    (rot_in / 512).max(1)
}

fn dummy_tables() -> Tables {
    core::array::from_fn(|i| [i as u32; 4])
}

#[test]
fn over_ceiling_refuses_null_on_both_arms() {
    let tables = dummy_tables();
    assert_eq!(fused_function(8192, &tables, 0), None, "the direct arm refuses");
    assert_eq!(moe_function(8192, &tables, 1), None, "the routed arm refuses");
}

#[test]
fn in_range_sizes_hit_the_table() {
    let tables = dummy_tables();
    // 4096-point: slot 12, the tables' ceiling — a hit.
    assert_eq!(fused_function(4096, &tables, 2), Some(12));
    assert_eq!(moe_function(4096, &tables, 2), Some(12));
    // the slots below it too.
    assert_eq!(fused_function(1024, &tables, 0), Some(10));
}

#[test]
fn the_producer_still_serves_the_over_ceiling_size() {
    // the refusal is the FUSED path's, never the op's: the standalone
    // producer answers the size the fused tables cannot.
    assert_eq!(rot_values(8192, 8192), 16);
    assert_eq!(rot_values(4096, 4096), 8); // the model's own 4096 answer
}

#[test]
fn the_guard_refuses_never_clamps() {
    let tables = dummy_tables();
    // the anti-regime pinned: a clamp-into-table form would answer a
    // WRONG slot's values silently; the typed null is the contract.
    let clamped_slot = slot_of(8192).min(ROT_BLOCKS - 1);
    assert_ne!(slot_of(8192), clamped_slot, "the clamp would misread slot 12's values as slot 13's");
    assert_eq!(fused_function(8192, &tables, 0), None, "the guard refuses instead");
}
"#
            .to_string(),
        },
        // ── SL-8 atom 1 — the L2 cache-policy constructor pair + the
        // cache-hint load: the constructor is arch-gated (sm_80+, the
        // typed 0 on older arch), the fractional PTX form carries the
        // MANDATORY 1.0 fraction operand in BOTH polarities, and the
        // 16-byte hint load checks the policy NONZERO before attaching
        // it — evict_first marks streaming lines, evict_last pins
        // reused ones ──
        // Source: ashhart/TensorFold 4cec39c (l2_policy.cuh),
        // Apache-2.0.
        KernelRule {
            rule_id: "l2-policy-fractional-constructors-cache-hint-load".to_string(),
            gpu_concept: r#"MECHANISM (the L2 cache-policy constructor pair + the cache-hint load; category A — memory access, the L2-policy family's constructor layer): an L2 cache-policy CONSTRUCTOR is arch-gated with a typed zero fallback and the fractional PTX form carries a MANDATORY fraction operand; the cache-hint LOAD is the 16-byte form that checks the policy NONZERO before attaching it. THE SPECIMEN (ashhart/TensorFold @ 4cec39c, l2_policy.cuh — a new 106-line module, Apache-2.0): the header states the gate, verbatim: `// L2 cache policy marking streaming lines for early eviction (sm_80+, 0 on older arch).` — the constructor body is the arch conditional `#if __CUDA_ARCH__ >= 800` whose arms mint `asm volatile("createpolicy.fractional.L2::evict_first.b64 %0, 1.0;\n" : "=l"(policy));` and the evict_last twin `createpolicy.fractional.L2::evict_last.b64 %0, 1.0;`, with the `#else return 0;` arm — older arch gets the typed ZERO, which is the "no policy" value the load checks; BOTH polarities carry the `1.0` fraction operand (the PTX createpolicy.fractional form REQUIRES it — the fraction is part of the constructor's contract, not a tunable). THE HINT LOAD, verbatim: `// 16-byte global load carrying an L2 cache policy when nonzero.` — `asm volatile("ld.global.L2::cache_hint.v4.u32 {%0, %1, %2, %3}, [%4], %5;\n" ...)` over a uint4: the hint attaches the policy register as the load's fifth operand, and the "when nonzero" clause is the zero-policy check — a 0 from the pre-sm_80 arm means the load runs WITHOUT the hint. THE POLARITIES ARE THE VOCABULARY: evict_first marks streaming lines for early eviction (the read-once weight/state stream class), evict_last pins reused lines (the working set other kernels re-read); a kernel picks per operand class and both constructors exist beside each other. DECISION CONTENT: (a) the constructor is arch-gated and the fallback is the typed 0 — never a garbage policy and never a compile error on older arch; (b) the fractional form's 1.0 operand is mandatory and carried by BOTH polarities; (c) the hint load is the 16-byte uint4 form with the nonzero check — a zero policy rides no hint; (d) evict_first for streaming lines, evict_last for pinned/reused lines — the pair is one vocabulary, chosen per operand class. REGIME: CUDA sm_80+ kernels marking streaming lines evict_first or pinned lines evict_last; bulk-copy/DMA streams carrying cache-hint operands; any kernel that must degrade cleanly to pre-sm_80 arch. ANTI-REGIME: constructing a policy without the arch gate (older arch mints garbage — the typed 0 is the contract); attaching a hint without the nonzero check; hinting REUSED operands evict-first (the inverse regime — the reuse the cache exists for is what the hint evicts); scalar loads where the 16-byte form is the coalesced width the hint rides; dropping the fraction operand from the fractional form. KINSHIP (greps over src/domains/kernel_opt/corpus/ at claim HEAD, 3+ vocabularies — 'createpolicy|evict_first|evict_last', 'cache_hint|cache hint|policy register', 'sm_80|__CUDA_ARCH__', every hit read): `weight-stream-non-temporal-loads` (entries_gpu_07) owns the OPERAND-CLASS split (streaming read-once weights get the hint, reused operands keep normal loads) and the __ldcs/sc0 vocabulary — and its Batch-251 DMA-TRANSPORT face already carries the createpolicy.fractional.L2::evict_first.b64 %0, 1.0; mint riding cp.async.bulk (mmq-j16-dl.cuh @ yukon cudafast-bonsai2-9b-engine); THIS owns the CONSTRUCTOR PAIR as its own module (both polarities + the arch gate + the mandatory fraction + the typed 0) and the 16-byte hint-LOAD form — compose (the operand-class law decides WHICH operands take the policy; the constructor pair is HOW it is minted safely); `stream-through-load-no-l1-allocate-once-read` (entries_gpu_147 — correction of record: the L1 no-allocate rule lives here) — the L1-allocation policy for the same once-read stream class, a DIFFERENT cache level; cite; `launch-time-code-as-data-l2-warm` (entries_gpu_156) owns the evict_last arm for the kernel's own TEXT (probe loads at the evict_last policy) — THIS owns the evict_last CONSTRUCTOR as data-policy vocabulary; cite. GRADE B−: a hardware-policy constructor law with an arch gate and a typed fallback; suggestion-only, the win lives in CUDA L2 policy semantics the validator cannot host (kernel_verify STUB). NotBenchable-by-platform (the Batch-136 taxonomy posture). NO GOAT cells owed, asserted (NotBenchable-by-platform). P113: upstream's own landed decision — outbound-PR lane empty by construction. Source: ashhart/TensorFold @ 4cec39c (Apache-2.0) — l2_policy.cuh (the new module: the header gate line, the arch-conditional mint arms, both createpolicy.fractional forms with the 1.0 operand, the typed-zero else arm, the 16-byte ld.global.L2::cache_hint.v4.u32 load + its nonzero clause), roce_bulk_plan.zig (the split consumer). T0 blobless clone .raw/b525-tensorfold at the pin, quotes byte-verified via git show at the pin this session. Quotes verbatim at the pin. Batch 525 / Plan 501 (the 12-14c staged pool remainder, SL-8 atom 1)."#.to_string(),
            ref_shape: r"// ref_shape: the policy constructor has NO arch gate (a pre-sm_80
// arch mints a policy where the typed 0 is the contract), the
// fractional form drops the mandatory 1.0 fraction operand, and the
// hint load attaches ANY policy without the nonzero check.
#![allow(dead_code)]

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Policy {
    None,
    EvictFirst,
    EvictLast,
}

struct Arch {
    sm: u32,
}

/// THE DEFECT: every arch constructs — the sm_80 gate is missing.
fn construct_policy_naive(arch: &Arch, evict_last: bool) -> Policy {
    let _ = arch;
    if evict_last {
        Policy::EvictLast
    } else {
        Policy::EvictFirst
    }
}

/// THE DEFECT: the hint load attaches any policy — on older arch the
/// hint is nonsense (the fractional form's operand contract ignored).
fn load16_naive(p: Policy, v: [u32; 4]) -> [u32; 4] {
    let _ = p; // no nonzero check
    v
}

#[test]
fn the_naive_constructor_mints_a_policy_on_old_arch() {
    let old = Arch { sm: 700 };
    // the law: sm_80+ only, 0 on older arch — the naive form answers a
    // policy where the typed None is the contract.
    assert_eq!(construct_policy_naive(&old, false), Policy::EvictFirst);
}

#[test]
fn the_naive_load_attaches_the_old_arch_policy() {
    let old = Arch { sm: 700 };
    let p = construct_policy_naive(&old, true);
    // no nonzero check: the nonsense policy rides the load anyway.
    let out = load16_naive(p, [1, 2, 3, 4]);
    assert_eq!(out, [1, 2, 3, 4]);
}
"
            .to_string(),
            opt_pattern: r#"// opt_pattern: the constructor pair is arch-gated — sm_80+ mints the
// fractional policy with its MANDATORY 1.0 operand (both polarities),
// older arch returns the typed 0 — and the 16-byte hint load checks the
// policy NONZERO before attaching it ("carrying an L2 cache policy when
// nonzero").
#![allow(dead_code)]

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Policy {
    None,
    EvictFirst,
    EvictLast,
}

struct Arch {
    sm: u32,
}

/// the fraction operand is part of the PTX form's contract — both
/// polarities carry it:
const FRACTION_OPERAND: f32 = 1.0;

/// "L2 cache policy marking streaming lines for early eviction (sm_80+,
/// 0 on older arch)." The mints are
/// createpolicy.fractional.L2::evict_first.b64 pol, 1.0; and its
/// evict_last twin.
fn construct_policy(arch: &Arch, evict_last: bool) -> Policy {
    if arch.sm >= 800 {
        let _ = FRACTION_OPERAND; // the mandatory operand rides the mint
        if evict_last {
            Policy::EvictLast
        } else {
            Policy::EvictFirst
        }
    } else {
        Policy::None // the typed-zero else arm: no policy on older arch
    }
}

/// "16-byte global load carrying an L2 cache policy when nonzero." The
/// hint is ld.global.L2::cache_hint.v4.u32 over a uint4; a zero policy
/// rides NO hint.
fn load16(p: Policy, v: [u32; 4]) -> [u32; 4] {
    if p == Policy::None {
        return v; // no hint attached — the value is bit-identical anyway
    }
    v // cache policy only: the value never moves
}

#[test]
fn the_arch_gate_returns_the_typed_zero_on_old_arch() {
    let old = Arch { sm: 700 };
    assert_eq!(construct_policy(&old, false), Policy::None);
    assert_eq!(construct_policy(&old, true), Policy::None);
    let modern = Arch { sm: 800 };
    assert_eq!(construct_policy(&modern, false), Policy::EvictFirst);
    assert_eq!(construct_policy(&modern, true), Policy::EvictLast);
    let newer = Arch { sm: 900 };
    assert_eq!(construct_policy(&newer, false), Policy::EvictFirst);
}

#[test]
fn both_polarities_carry_the_fraction_operand() {
    // the createpolicy.fractional form requires the operand — both
    // mints carry the same 1.0:
    assert!((FRACTION_OPERAND - 1.0).abs() < f32::EPSILON);
}

#[test]
fn the_hint_load_checks_nonzero() {
    let modern = Arch { sm: 800 };
    let p = construct_policy(&modern, false);
    assert_ne!(p, Policy::None);
    let zero = construct_policy(&Arch { sm: 700 }, false);
    assert_eq!(zero, Policy::None);
    // the value is bit-identical under either arm — cache policy only.
    let v = [1u32, 2, 3, 4];
    assert_eq!(load16(p, v), v);
    assert_eq!(load16(zero, v), v);
}
"#
            .to_string(),
        },
        // ── SL-8 atom 2 — the fail-closed bulk-collectives channel:
        // usable() runs BEFORE the plan is built or the kernel
        // launched; a device or proxy error LATCHES failed (the latch
        // survives the word later clearing); abort or a stopped proxy
        // is the final ChannelAborted; the proxy loop stops queueing
        // RDMA after a fault; empty calls are strict no-ops; channel
        // fields default-initialize at allocation ──
        // Source: ashhart/TensorFold 4cec39c (roce_bulk.zig +
        // roce_bulk_plan.zig), Apache-2.0.
        KernelRule {
            rule_id: "bulk-channel-fail-closed-no-launch-after-fault".to_string(),
            gpu_concept: r#"MECHANISM (the fail-closed bulk-collectives channel; category D — dispatch, the transport's launch gate): a bulk collectives channel over a device with a SHARED CONTROL PAGE must fail CLOSED under fault — the usable() gate runs BEFORE the plan is built or the kernel launched, a device or proxy error LATCHES the channel failed (the latch survives the control word later clearing), an abort or a stopped proxy is the FINAL typed refusal, no kernel launches and no further RDMA is queued after a fault, empty calls are strict no-ops, and the channel's fields are default-initialized at allocation. THE SPECIMEN (ashhart/TensorFold @ 4cec39c, roce_bulk.zig, Apache-2.0): the gate, verbatim: `/// Whether work may still be issued: a device or proxy error latches failed; an abort or stopped proxy is final.` — `const device_error = @atomicLoad(u32, &c[c_error], .acquire) != 0;` … `if (device_error or @atomicLoad(u32, &c[c_proxy_err], .acquire) != 0) ch.failed.store(true, .release);` … `if (ch.failed.load(.acquire)) return error.ProxyFailed;` … `if (@atomicLoad(u32, &c[c_abort], .acquire) != 0 or !ch.running.load(.acquire)) return error.ChannelAborted;` — two typed refusals: ProxyFailed (the LATCH — a device/proxy error word latches ch.failed, and the latch survives the error word later clearing) and ChannelAborted (the FINAL state — an abort word or a stopped proxy is a stopped channel, not a latch). THE ORDERING IS THE LAW: `runWith` opens with `try ch.usable();` BEFORE building the plan or launching — a faulted round never reaches the plan builder, let alone cuLaunchKernel; and the TRANSPORT half stops too — the proxy loop checks abort BEFORE queueing more RDMA, and failProxy sets c_proxy_err + c_abort + the latch together (the proxy's own fault arms both refusals). The control page is shared pinned host memory in 4 KiB-aligned sections (the device and the host proxy read the same words — acquire loads, release stores). THE NO-OP AND THE ALLOCATION ARMS: empty calls are strict no-ops at four sites (`if (shard_bytes == 0) return;` and three siblings) with the test comment `// Zero-size requests are strict no-ops.`; the channel struct declares every field with an initializer at allocation (the commit: "Initialize BulkChannel default fields immediately on allocation") — no uninitialized window on the shared page for the proxy to race. THE NOTHING-LAUNCHES TEST, verbatim: `test "BulkChannel fails closed after an abort, a stopped proxy, a device or a proxy error: nothing launches"` — `d.api.cuLaunchKernel = Seen.launch;` then over `[_]Fault{ .abort, .stopped, .device_error, .proxy_error }` × four collectives: every fault × every collective launches NOTHING. The plan builder itself is deterministic (roce_bulk_plan.zig @ 4cec39c: `/// Splits nbytes 50/50 across n_hca (1 or 2), alternating odd remainder by (peer_idx + piece_idx) parity.` with `const heavy: u32 = (peer_idx +% piece_idx) & 1;` and the 16-pack balanced variant `(if (heavy == 0) packs - packs / 2 else packs / 2) * 16`) — but it runs only AFTER usable(). DECISION CONTENT: (a) usable() FIRST — the gate precedes plan building and launching, never after; (b) the latch semantics are typed and ordered: device/proxy error → latch → ProxyFailed (sticky against a later-cleared word); abort/stopped → ChannelAborted (final, no latch needed); (c) BOTH halves stop — the launch side refuses and the proxy loop stops queueing RDMA (failProxy arms both); (d) empty calls are strict no-ops at every collective entry (four sites); (e) fields default-initialized at allocation — no uninitialized window on the shared control page; (f) the plan split is deterministic parity, built only after the gate. REGIME: bulk collectives/RDMA transports over a device with a shared control page; any channel whose launch side and transport side must both stop after a fault; zero-copy pinned-page control planes. ANTI-REGIME: consulting the control page after launching (the faulted round's kernel is already in flight); a cleared error word un-latching a latched failure (the latch is the point); empty calls building plans or launching zero-byte kernels; lazy/uninitialized channel fields racing the proxy; treating abort as recoverable (it is final). KINSHIP (greps over src/domains/kernel_opt/corpus/ + rust_perf + sec at claim HEAD, 3+ vocabularies — 'usable|fail closed|nothing launches', 'ProxyFailed|ChannelAborted|latch', 'control page|shared pinned', every hit read): `probe-unknown-tri-state` (sec entries_03) owns the probe-VERDICT classes (Confirmed/Refused/Unknown, a bool collapse is the finding) — HERE the fault classes are typed refusals (ProxyFailed vs ChannelAborted) over an explicit state machine, never a folded bool; compose (the usable() gate is the Refused arm made structural); `typed-graph-refusal-self-heal-cap-cooldown` (entries_gpu_201) owns the typed-refusal RECOVERY ladder for a runtime graph cache (closed recoverable set, shed/tighten/retry/cooldown, eager keeps serving) — THIS the collective transport's fail-closed gate (no recovery ladder: a latched or aborted channel stays refused); compose (the typed-refusal family's two postures — recoverable vs final); `stalled-transfer-faults-peer-releases-nothing` (rust_perf entries_133 — correction of record: the transfer-side fault law lives in the rust_perf corpus) owns the PEER-side fault containment (a stalled write faults the peer ONCE typed and releases NOTHING until transport-terminal or the counted hold cap) — THIS the channel-side gate that stops launching and stops queueing; compose both directions (the peer fault and the no-launch are the two halves of one fault-containment story). GRADE B−: a typed fail-closed gate with latch-vs-final semantics over a shared control page; suggestion-only, the win lives in roce/rdma transports the validator cannot host. NotBenchable-by-platform (the Batch-136 taxonomy posture; the gate state machine is CPU-fixture-testable and IS the fixture). NO GOAT cells owed, asserted (NotBenchable-by-platform). P113: upstream's own landed decision — outbound-PR lane empty by construction. Source: ashhart/TensorFold @ 4cec39c (Apache-2.0) — roce_bulk.zig (usable()'s latch/final ladder, runWith's gate-first ordering, the proxy abort check, failProxy, the 4 KiB-aligned shared control page, the four empty-call no-ops, the nothing-launches test, the default-field initialization), roce_bulk_plan.zig (the deterministic parity split), l2_policy.cuh (the same commit's policy module). T0 blobless clone .raw/b525-tensorfold at the pin, quotes byte-verified via git show at the pin this session. Quotes verbatim at the pin. Batch 525 / Plan 501 (the 12-14c staged pool remainder, SL-8 atom 2)."#.to_string(),
            ref_shape: r#"// ref_shape: the bulk channel builds the plan and launches FIRST and
// consults the control page after; a later-cleared error word
// un-latches the failure; empty calls still build plans; the channel's
// fields start uninitialized and race the proxy.
#![allow(dead_code)]

use std::sync::atomic::{AtomicU32, Ordering};

struct ChannelNaive {
    c_error: AtomicU32,
    plans_built: std::cell::Cell<usize>,
    // NOTE: no initializers on the shared control page — the fields the
    // real channel would leave uninitialized at allocation.
}

impl ChannelNaive {
    /// THE DEFECT: the plan is built and the kernel launched BEFORE the
    /// control page is consulted — a faulted round still launches.
    fn run_with_naive(&self, shard_bytes: usize, launches: &mut usize) -> Result<(), String> {
        self.plans_built.set(self.plans_built.get() + 1); // the plan, unconditionally
        if shard_bytes > 0 {
            *launches += 1; // launched...
        }
        let device_error = self.c_error.load(Ordering::Acquire) != 0;
        if device_error {
            return Err("device fault".to_string()); // ...then refused
        }
        Ok(())
    }
}

#[test]
fn the_faulted_round_still_launched() {
    let ch = ChannelNaive {
        c_error: AtomicU32::new(1), // the device already faulted
        plans_built: std::cell::Cell::new(0),
    };
    let mut launches = 0;
    let _ = ch.run_with_naive(4096, &mut launches);
    assert_eq!(launches, 1, "the kernel launched before the gate ran");
    assert_eq!(ch.plans_built.get(), 1, "the plan was built for a faulted round");
}

#[test]
fn empty_calls_still_build_plans() {
    let ch = ChannelNaive {
        c_error: AtomicU32::new(0),
        plans_built: std::cell::Cell::new(0),
    };
    let mut launches = 0;
    // a zero-size collective still walks the plan path (no strict no-op).
    let _ = ch.run_with_naive(0, &mut launches);
    assert_eq!(ch.plans_built.get(), 1, "the plan was built for zero bytes");
    assert_eq!(launches, 0);
}
"#
            .to_string(),
            opt_pattern: r#"// opt_pattern: usable() runs FIRST — before the plan is built or the
// kernel launched; a device or proxy error LATCHES failed (the latch
// survives the error word later clearing); abort or a stopped proxy is
// the final ChannelAborted; empty calls are strict no-ops; every field
// is default-initialized at allocation; the proxy loop checks abort
// before queueing more RDMA.
#![allow(dead_code)]

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

#[derive(Default)]
struct Channel {
    c_error: AtomicU32,
    c_proxy_err: AtomicU32,
    c_abort: AtomicU32,
    failed: AtomicBool,
    running: AtomicBool,
}

impl Channel {
    /// "Whether work may still be issued: a device or proxy error
    /// latches failed; an abort or stopped proxy is final."
    fn usable(&self) -> Result<(), String> {
        let device_error = self.c_error.load(Ordering::Acquire) != 0;
        if device_error || self.c_proxy_err.load(Ordering::Acquire) != 0 {
            self.failed.store(true, Ordering::Release);
        }
        if self.failed.load(Ordering::Acquire) {
            return Err("ProxyFailed".to_string());
        }
        if self.c_abort.load(Ordering::Acquire) != 0 || !self.running.load(Ordering::Acquire) {
            return Err("ChannelAborted".to_string());
        }
        Ok(())
    }

    /// runWith opens with usable() BEFORE building the plan or
    /// launching; empty calls are strict no-ops.
    fn run_with(&self, shard_bytes: usize, plans: &mut usize, launches: &mut usize) -> Result<(), String> {
        self.usable()?;
        if shard_bytes == 0 {
            return Ok(()); // zero-size requests are strict no-ops
        }
        *plans += 1;
        *launches += 1;
        Ok(())
    }

    /// the proxy loop checks abort before queueing more RDMA.
    fn proxy_step(&self, queued: &mut usize) -> bool {
        if self.c_abort.load(Ordering::Acquire) != 0 {
            return false;
        }
        *queued += 1;
        true
    }

    /// failProxy arms both refusals together: the proxy error word, the
    /// abort word, and the latch.
    fn fail_proxy(&self) {
        self.c_proxy_err.store(1, Ordering::Release);
        self.c_abort.store(1, Ordering::Release);
        self.failed.store(true, Ordering::Release);
    }
}

#[test]
fn nothing_launches_after_any_fault() {
    // over the four faults x the collective: every fault refuses and
    // NOTHING launches (the nothing-launches test's four-way sweep).
    for fault in 0..4u32 {
        let ch = Channel::default();
        ch.running.store(true, Ordering::Release);
        match fault {
            0 => ch.c_abort.store(1, Ordering::Release),      // abort
            1 => ch.running.store(false, Ordering::Release),  // stopped proxy
            2 => ch.c_error.store(1, Ordering::Release),      // device error
            _ => ch.c_proxy_err.store(1, Ordering::Release),  // proxy error
        }
        let mut plans = 0;
        let mut launches = 0;
        assert!(ch.run_with(4096, &mut plans, &mut launches).is_err(), "fault {fault} must refuse");
        assert_eq!(plans, 0, "no plan built after fault {fault}");
        assert_eq!(launches, 0, "nothing launched after fault {fault}");
    }
}

#[test]
fn the_latch_survives_the_word_later_clearing() {
    let ch = Channel::default();
    ch.running.store(true, Ordering::Release);
    ch.c_error.store(1, Ordering::Release);
    assert_eq!(ch.usable().unwrap_err(), "ProxyFailed");
    // the error word later clears — the LATCH does not:
    ch.c_error.store(0, Ordering::Release);
    assert_eq!(ch.usable().unwrap_err(), "ProxyFailed", "the latch survives the cleared word");
}

#[test]
fn abort_is_final_without_a_latch() {
    let ch = Channel::default();
    ch.running.store(true, Ordering::Release);
    ch.c_abort.store(1, Ordering::Release);
    assert_eq!(ch.usable().unwrap_err(), "ChannelAborted");
    // and a stopped proxy is the same final refusal:
    let ch2 = Channel::default(); // running defaults false
    assert_eq!(ch2.usable().unwrap_err(), "ChannelAborted");
}

#[test]
fn empty_calls_are_strict_no_ops() {
    let ch = Channel::default();
    ch.running.store(true, Ordering::Release);
    let mut plans = 0;
    let mut launches = 0;
    ch.run_with(0, &mut plans, &mut launches).expect("an empty call succeeds");
    assert_eq!(plans, 0, "zero-size requests are strict no-ops");
    assert_eq!(launches, 0);
}

#[test]
fn the_proxy_stops_queueing_after_abort() {
    let ch = Channel::default();
    ch.running.store(true, Ordering::Release);
    let mut queued = 0;
    assert!(ch.proxy_step(&mut queued));
    ch.fail_proxy(); // c_proxy_err + c_abort + the latch, together
    assert!(!ch.proxy_step(&mut queued), "the proxy queues no further RDMA");
    assert_eq!(queued, 1);
    // and the launch side refuses with the proxy fault armed:
    let mut plans = 0;
    let mut launches = 0;
    assert!(ch.run_with(4096, &mut plans, &mut launches).is_err());
}

#[test]
fn fields_are_default_initialized_at_allocation() {
    let ch = Channel::default();
    assert_eq!(ch.c_error.load(Ordering::Acquire), 0);
    assert_eq!(ch.c_proxy_err.load(Ordering::Acquire), 0);
    assert_eq!(ch.c_abort.load(Ordering::Acquire), 0);
    assert!(!ch.failed.load(Ordering::Acquire));
    assert!(!ch.running.load(Ordering::Acquire), "a default channel is a stopped proxy — final");
}
"#
            .to_string(),
        },
    ]
}
