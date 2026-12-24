//! The ane seed-corpus gates (Plan 377) — the batch-fixture discipline at
//! seed scale: freeze/thaw round-trip, the pins-manifest count, a parse gate
//! over every buggy/fixed shape, and one SHAPE arm per rule (the fixture
//! executed before entry — each arm asserts the rule's decision content on
//! a synthetic instance, sentinel-shaped where the real oracle is the
//! CoreML/ANE runtime).

use super::build_ane_seed_corpus;
use crate::corpus::Corpus;
use crate::domain::{HealDomain, HealEntry};
use crate::domains::ane::{AneDomain, AneFamily, AneRule};

#[test]
fn seed_corpus_round_trips() {
    let corpus = build_ane_seed_corpus();
    assert!(corpus.verify());
    let frozen = corpus.freeze().expect("freeze");
    let thawed = Corpus::<AneDomain>::thaw(&frozen).expect("thaw");
    assert_eq!(thawed.commitment, corpus.commitment);
    assert!(thawed.verify());
}

#[test]
fn seed_corpus_has_expected_entry_count() {
    let corpus = build_ane_seed_corpus();
    // Plan 377 seed: Research 409's six candidates (R1–R6) + Batch 376: the
    // Research 421 anemll branch-delta wave (A4/A1/A8/A9/A10/A6/A7) + Batch
    // 399: the mlx-serve ANE seed wave (M1–M8, Research 432 §Queue slice 2)
    // + Batch 401: the procedure-bank wrong-API-twin (Research 434's staged
    // candidate #1)
    // + Batch 445: the ane-cgtools direct-framework wave (Plan 434 /
    // Research 467 — 7 rules, computer-graphics-tools/ane @ 319b2cba)
    // + Batch 449: the ANE M2 numerics wave (Plan 436 / Research 469 —
    // 3 rules, 123-code/Apple-Neural-Engine @ 57c9eb1e; R2's generation
    // clause folded into R1 at the T1.4 call).
    // + Batch 513: the omarchy-ane M6 dual-ANE wave (Plan 486 /
    // Research 514 — 2 rules, joshuaswarren/omarchy-ane @ 8e5cb999 MIT
    // + the author's blog; the R2 falsifier priced NOT-fired in-rule).
    // + Batch 517: the mlx-serve staged residue R6 (Plan 493 / Research
    // 515 landing addendum — 1 rule, quant-reads-copied-from-reference).
    // + Batch 530: the omarchy-ane delta re-distill wave (Plan 539 /
    // Research 539 — 3 rules @ re-pin 8d5850662: the fenced-submit
    // two-regime, the host-LUT chain NaN narrowing, the envelope rung
    // pick — + 4 count-neutral faces on their owners).
    // + Batch 598: the anemll qwen4-35B wave (Plan 592 / Research 598 —
    // 2 rules @ 3a819580: the boot-scoped warmup guard, the pure-kernel
    // probe + proactive backend switch — + the vision chunk-chain face
    // on two owners + the compile-mode kin note on the split-share
    // rule).
    // Hard-pinned
    // the flat-key way (the dist_gates precedent — the manifest key is
    // FLAT, `ane_rules: N`, so there is no nested count() read):
    // `scripts/pins_manifest.py` reconcile-checks this count against the
    // committed manifest at every posture, so a drift reds the gate —
    // never a silent count change.
    assert_eq!(corpus.entries.len(), 41);
}

#[test]
fn seed_corpus_rule_ids_unique() {
    let corpus = build_ane_seed_corpus();
    let mut ids: Vec<&str> = corpus.entries.iter().map(AneRule::rule_id).collect();
    let n = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), n, "duplicate rule id in the ane seed corpus");
}

/// Every buggy AND fixed shape must parse as a standalone Rust file (the L2
/// contract the retrieval pruner rides — the kernel corpus's own bar).
#[test]
fn every_entry_parses_as_rust() {
    let corpus = build_ane_seed_corpus();
    for entry in &corpus.entries {
        for (kind, code) in [("buggy", entry.buggy_code()), ("fixed", entry.fixed_code())] {
            syn::parse_file(code)
                .unwrap_or_else(|e| panic!("{} {kind} shape must parse: {e}", entry.rule_id()));
        }
    }
}

/// The `context_notes` channel carries the honest disclosure on EVERY rule —
/// the `NotBenchable` annotation is never missing (a rule that looks
/// benchmark-backed downstream when it is suggestion-only is the failure).
#[test]
fn every_entry_discloses_not_benchable() {
    let corpus = build_ane_seed_corpus();
    for entry in &corpus.entries {
        let notes = entry
            .context_notes()
            .unwrap_or_else(|| panic!("{} carries no notes", entry.rule_id()));
        assert!(
            notes.contains("NotBenchable-by-domain"),
            "{} must disclose NotBenchable-by-domain",
            entry.rule_id()
        );
        assert!(
            notes.contains("@ "),
            "{} must cite its source pin",
            entry.rule_id()
        );
    }
}

/// The domain validator is parse-only, honestly: a valid pattern passes, a
/// garbage pattern fails, the same input twice gives the same verdict.
#[test]
fn validate_is_parse_only_and_deterministic() {
    let ok = AneDomain::validate("rule", "fn main() { let x = 1; }");
    assert!(ok.parses);
    let bad = AneDomain::validate("rule", "fn ( broken");
    assert!(!bad.parses);
    assert_eq!(
        ok.parses,
        AneDomain::validate("rule", "fn main() { let x = 1; }").parses
    );
}

// ── Per-rule shape arms (the fixtures executed before entry) ────────────────

/// R1: the admission gate is REAL — the receptive field (117) fits the
/// window (120), the mask zeroes the invalid tail, and the buggy shape is
/// the STATEFUL one (the chunked ≡ full decision content, sentinel-shaped).
#[test]
fn r1_fixed_window_admission_gate_and_mask() {
    let corpus = build_ane_seed_corpus();
    let r1 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "ane-fixed-window-mask-stateless-streaming")
        .expect("R1 present");
    // The decision content, as pinned numbers (5*6 + 3*29 = 117 < 120).
    assert_eq!(5 * 6 + 3 * 29, 117);
    let window: usize = 120;
    assert!(
        5 * 6 + 3 * 29 <= window,
        "the admission gate must hold at the pinned shapes"
    );
    assert!(r1.fixed_code.contains("receptive_field() <= WINDOW"));
    assert!(r1.fixed_code.contains("mask_tail"));
    // The buggy shape is the stateful one (cache carried across chunks).
    assert!(r1.buggy_code.contains("cache: Vec<f32>"));
    assert!(!r1.fixed_code.contains("self.cache"));
}

/// R2: the prescale keeps the squared statistic under the fp16 max at the
/// pinned shapes (max |x| 2048 / 64 → 32; 32² = 1024 << 65,504).
#[test]
fn r2_prescale_keeps_sq_under_fp16_max() {
    let max_abs = 2048.0_f32;
    let prescale = 64.0_f32;
    let scaled_max = max_abs / prescale;
    assert!(scaled_max <= 32.0);
    assert!((scaled_max * scaled_max) < 65_504.0);
    let corpus = build_ane_seed_corpus();
    let r2 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "ane-fp16-norm-pow2-prescale-overflow")
        .expect("R2 present");
    assert!(r2.fixed_code.contains("PRESCALE_SHIFT"));
    // The buggy shape squares the raw residual (the overflow pole).
    assert!(r2.buggy_code.contains("v * v"));
}

/// R3: the fixed shape pins cpuAndNeuralEngine and the buggy shape carries
/// the `.all` demotion (the placement decision content).
#[test]
fn r3_compute_units_pinned_off_all() {
    let corpus = build_ane_seed_corpus();
    let r3 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "ane-compute-plan-pin-cpu-and-neural-engine")
        .expect("R3 present");
    assert!(r3.fixed_code.contains("CpuAndNeuralEngine"));
    assert!(r3.buggy_code.contains("All"));
}

/// R4: the fixed shape folds projections (one weight blob, conv1x1) while
/// the buggy shape separates them (the lowering decision content).
#[test]
fn r4_graph_shape_folds_projections() {
    let corpus = build_ane_seed_corpus();
    let r4 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "ane-graph-restructure-for-ane-lowering")
        .expect("R4 present");
    assert!(r4.fixed_code.contains("conv1x1"));
    assert!(r4.fixed_code.contains("w_qk"));
    assert!(r4.buggy_code.contains("matmul(x, w_q)"));
    // The regime evidence (the negative control) is quoted in notes.
    assert!(r4.context_notes().is_some_and(|n| n.contains("386 of 464")));
}

/// R5: the fixed shape splits the DSP edge OUT of the learned stack (CPU
/// fp32 head/tail, ANE decode) — the buggy shape rides fp16 whole.
#[test]
fn r5_dsp_edge_stays_cpu_fp32() {
    let corpus = build_ane_seed_corpus();
    let r5 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "ane-precision-dsp-stays-cpu-fp32")
        .expect("R5 present");
    assert!(r5.fixed_code.contains("stft_fp32_cpu"));
    assert!(r5.fixed_code.contains("overlap_add_fp32_cpu"));
    assert!(r5.fixed_code.contains("decode_ane"));
    assert!(r5.buggy_code.contains("stft_fp16"));
}

/// R6: the fixed shape GATES the palette depth on measured retention (the
/// buggy shape adopts a published claim unverified) — and the notes record
/// the two-source 6-bit discrepancy verbatim.
#[test]
fn r6_palette_depth_gated_on_measured_retention() {
    let corpus = build_ane_seed_corpus();
    let r6 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "ane-weight-palette-depth-retention-gate")
        .expect("R6 present");
    assert!(r6.fixed_code.contains("retention_gate"));
    assert!(r6.buggy_code.contains("6-bit"));
    let notes = r6.context_notes().expect("R6 notes");
    assert!(notes.contains("word-for-word identical"));
    assert!(notes.contains("degraded the transcript"));
    assert!(notes.contains("METHOD-dependent"));
}

// ── Batch 376 wave shape arms (Research 421; quotes re-verified at fe8de185) ──

/// A4: the form-admission gate refuses a silently-wrong quantized shape —
/// the rel-err arithmetic is real (0.98 and 1.24 are near-total garbage
/// against a 0.01 admission bar), and the speed number never certifies.
#[test]
fn a4_form_gate_refuses_silent_shape_wrongness() {
    const BAR: f64 = 0.01;

    let corpus = build_ane_seed_corpus();
    let a4 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "ane-int8-matmul-shape-silent-wrong-gate")
        .expect("A4 present");
    // the pinned wrongness numbers are far past any honest tolerance
    let rel_gate_up = 0.98_f64;
    let rel_no_split = 1.24_f64;
    assert!(rel_gate_up > BAR && rel_no_split > BAR);
    assert!(a4.fixed_code.contains("rel_err"));
    assert!(a4.fixed_code.contains("host_reference"));
    let notes = a4.context_notes().expect("A4 notes");
    assert!(notes.contains("nothing to signal it"));
    assert!(notes.contains("48.5 TOPS"));
    assert!(notes.contains("accelerator-backend-first-tile-acceptance-gate"));
}

/// A1: the stage-parity arithmetic — cosine blindness is REAL (a 51% rel-L2
/// stage error coexists with a 0.995 whole-model cosine when directions
/// agree); the gate checks magnitude axes cosine cannot see.
#[test]
fn a1_stage_parity_magnitude_checks() {
    let corpus = build_ane_seed_corpus();
    let a1 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "ane-stage-parity-gate-cpu-vs-ane-same-model")
        .expect("A1 present");
    // sentinel-shaped arithmetic: direction-agreeing scale loss passes
    // cosine and fails rel-L2 — the two axes are not interchangeable
    let a = [1.0_f32, 1.0];
    let b = [0.45_f32, 0.45]; // same direction, ~55% scale loss
    let dot: f32 = a.iter().zip(b.iter()).map(|(p, q)| p * q).sum();
    let (na, nb): (f32, f32) = (
        a.iter().map(|v| v * v).sum::<f32>().sqrt(),
        b.iter().map(|v| v * v).sum::<f32>().sqrt(),
    );
    let cos = dot / (na * nb);
    let rel_l2: f64 = a
        .iter()
        .zip(b.iter())
        .map(|(p, q)| f64::from(*p - *q).powi(2))
        .sum::<f64>()
        .sqrt()
        / f64::from(na);
    assert!(cos > 0.999, "cosine is blind here: {cos}");
    assert!(rel_l2 > 0.5, "rel-L2 sees the scale loss: {rel_l2}");
    assert!(a1.fixed_code.contains("fraction_subnormal"));
    let notes = a1.context_notes().expect("A1 notes");
    assert!(notes.contains("CPU_ONLY vs CPU_AND_NE"));
    assert!(notes.contains("copying artifact"));
}

/// A8: the granularity arithmetic — a within-layer split idles the second
/// unit (42% busy of the block), the block pipeline overlaps whole ops;
/// the comparative-advantage numbers pin the admission table.
#[test]
fn a8_block_granularity_overlaps_units() {
    let corpus = build_ane_seed_corpus();
    let a8 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "ane-hybrid-pipeline-block-granularity-not-layer-interleave")
        .expect("A8 present");
    // the pinned fractions: 42% busy inside-layer vs the pipelined overlap
    let busy_inside_layer = 0.42_f64;
    let speedup_inside = 1.31_f64;
    let speedup_blocks = 1.60_f64;
    assert!(speedup_blocks > speedup_inside);
    assert!(busy_inside_layer < 0.5);
    assert!(a8.fixed_code.contains("run_prompt_blocks"));
    let notes = a8.context_notes().expect("A8 notes");
    assert!(notes.contains("76% of each FFN's channels"));
    assert!(notes.contains("23.2 us"));
    assert!(notes.contains("shares are not isolated"));
}

/// A9: the gap arithmetic — N calls pay N gaps; pairing halves them while
/// the batch width stops at the 19%-worse-per-token cliff.
#[test]
#[allow(clippy::cast_precision_loss)] // test arithmetic: 64 calls, exactly representable
fn a9_gap_count_halves_on_pairing() {
    let corpus = build_ane_seed_corpus();
    let a9 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "ane-prediction-gap-fewer-bigger-calls")
        .expect("A9 present");
    let n_blocks = 64_usize;
    let gap_ms = 0.23_f64;
    let per_call_cost = |calls: usize| (calls as f64) * gap_ms;
    assert!((per_call_cost(n_blocks) - 14.72).abs() < 1e-9);
    assert!(per_call_cost(n_blocks / 2) < per_call_cost(n_blocks));
    // the cliff: past 64 rows/call the per-token cost rises 19%
    let per_token_64 = 1.0_f64;
    let per_token_128 = per_token_64 * 1.19;
    assert!(per_token_128 > per_token_64);
    assert!(a9.fixed_code.contains("step_by(2)"));
    let notes = a9.context_notes().expect("A9 notes");
    assert!(notes.contains("0.11-0.23 ms gap"));
    assert!(notes.contains("DRAFT_GAP_MS"));
}

/// A10: the serialization arithmetic — two concurrent callers on one
/// function corrupt statistically (KL spikes over a healthy floor); the
/// fix is ONE call thread, the guard not a check.
#[test]
fn a10_serializes_per_function_handle() {
    let corpus = build_ane_seed_corpus();
    let a10 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "ane-concurrent-same-function-silent-corruption")
        .expect("A10 present");
    // the measured damage band vs the healthy band
    let spike_low = 0.6_f64;
    let spike_high = 4.0_f64;
    let healthy = 0.02_f64;
    assert!(spike_low > healthy && spike_high > healthy);
    assert!(a10.fixed_code.contains("mpsc::channel"));
    assert!(!a10.fixed_code.contains("clone_binding"));
    let notes = a10.context_notes().expect("A10 notes");
    assert!(notes.contains("even with different bindings"));
    assert!(notes.contains("GUARD, not a check"));
}

/// A6: the budget arithmetic — the leak is linear in calls (the 8.7→12.9
/// ms climb IS the gauge); the recycle fires BEFORE the ~850-call abort.
#[test]
fn a6_budget_fires_before_the_abort() {
    let corpus = build_ane_seed_corpus();
    let a6 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "ane-host-output-pool-unbounded-call-bound")
        .expect("A6 present");
    let abort_at = 850_usize;
    let budget = 600_usize;
    assert!(budget < abort_at, "the recycle must precede the abort");
    // the per-call-time climb is the runtime-owned gauge
    let t0 = 8.7_f64;
    let t600 = 12.9_f64;
    assert!(t600 > t0);
    let wired_growth_gb_per_600 = 0.5_f64;
    assert!(wired_growth_gb_per_600 > 0.0);
    assert!(a6.fixed_code.contains("CALL_BUDGET"));
    let notes = a6.context_notes().expect("A6 notes");
    assert!(notes.contains("No API to supply output buffers"));
    assert!(notes.contains("derived-cache-throwaway-version-reset-recovery"));
}

/// A7: the envelope arithmetic — the measured-stable budget (4 layers /
/// 0.52-0.72 GB) admits the stable build and refuses the panic class;
/// the version gate refuses typed before the segfault class.
#[test]
fn a7_envelope_gate_refuses_before_the_uncatchable() {
    let corpus = build_ane_seed_corpus();
    let a7 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "ane-package-size-build-gate-before-kernel-panic")
        .expect("A7 present");
    let stable_max_gb = 0.72_f64;
    let panic_gb = 1.1_f64;
    assert!(panic_gb > stable_max_gb);
    assert!(a7.fixed_code.contains("MAX_PACKAGE_BYTES"));
    assert!(a7.fixed_code.contains("FormatTooNew"));
    let notes = a7.context_notes().expect("A7 notes");
    assert!(notes.contains("Panic (by design)"));
    assert!(notes.contains("Grade C+ honesty"));
    assert!(notes.contains("batch-load-admission-sized-from-files-refuses-past-the-hard-budget"));
}

/// The two Batch-376 FACES are present in the seed rules' notes (count-neutral
/// pins — the notes carry the pole/instance content, the count is untouched).
#[test]
fn batch376_faces_present() {
    let corpus = build_ane_seed_corpus();
    let prescale = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "ane-fp16-norm-pow2-prescale-overflow")
        .expect("prescale rule present");
    let notes = prescale.context_notes().expect("prescale notes");
    assert!(notes.contains("UNDERFLOW pole"));
    assert!(notes.contains("check norms / magnitudes, not only cosines"));
    assert!(notes.contains("COREAI_PORT_NOTES.md"));

    let restructure = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "ane-graph-restructure-for-ane-lowering")
        .expect("restructure rule present");
    let notes = restructure.context_notes().expect("restructure notes");
    assert!(notes.contains("forward substitution"));
    assert!(notes.contains("scatter_nd"));
}

// ── Batch 399 arms (the mlx-serve ANE seed wave, M1–M8) — each arm asserts
// the rule's decision content on a synthetic instance (the fixture-executed-
// before-entry discipline at corpus scale).

/// M1: the fold lands on the LINEAR operand; the nonlinearity-side operand
/// and the output alone are wrong places; the read-back multiplies out; the
/// probe carries amplitude probes past the real peak.
#[test]
fn m1_range_scale_folds_into_linear_operand() {
    let corpus = build_ane_seed_corpus();
    let m1 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "ane-fp16-range-scale-folds-into-linear-operand")
        .expect("M1 present");
    // the scale identity: folding 1/256 into `up` scales silu(gate)*up
    // exactly (a power of two in fp16 — exact by exponent, no mantissa
    // change), and the read-back multiplies out. f32 stands in for the
    // arithmetic (the IDENTITY is dtype-exact for any pow2); the fp16
    // bound stays the literal the source names.
    let (gate, up) = (300.0_f32, 440.0_f32); // a saturating-range product
    let fold = 1.0_f32 / 256.0;
    let scaled_product = gate * (up * fold); // linear in up: scales exactly
    let unscaled = gate * up;
    let round_trip = scaled_product * 256.0_f32;
    assert!(
        scaled_product < 65_504.0,
        "the fold must clear the fp16 max"
    );
    assert!(
        unscaled > 65_504.0_f32 * 2.0,
        "the unfolded partial saturates"
    );
    assert_eq!(round_trip, unscaled, "fold + read-back is the identity");
    assert!(m1.fixed_code.contains("OUT_PLANE_SCALE_LOG2"));
    assert!(m1.fixed_code.contains("amplitude_probe"));
    let notes = m1.context_notes().expect("M1 notes");
    assert!(notes.contains("~1.7M"));
    assert!(notes.contains("all-zero video"));
    assert!(notes.contains("ane-fp16-norm-pow2-prescale-overflow"));
    assert!(notes.contains("constant-scale-folded-into-upload-copy"));
}

/// M2: the bill names the runtime shapes — the converted copy (which GROWS
/// from a sub-byte pack), KV at the top context, and the build peak — and
/// refuses by name.
#[test]
fn m2_load_bill_names_runtime_shapes() {
    let corpus = build_ane_seed_corpus();
    let m2 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "ane-load-bills-runtime-copy-shape-not-shard-bytes")
        .expect("M2 present");
    // the growth arithmetic: a 4-bit pack's int8 copy grows ~1.8x its linears
    let shard_linears = 1_000_u64;
    let int8_copy = shard_linears * 18 / 10; // exact 1.8x, integer math
    assert!(int8_copy > shard_linears, "the copy GROWS past the shard");
    assert!(m2.fixed_code.contains("build_peak_bytes"));
    assert!(m2.fixed_code.contains("SWAP_FLOOR_BYTES"));
    assert!(m2.fixed_code.contains("refused"));
    let notes = m2.context_notes().expect("M2 notes");
    assert!(notes.contains("6.8 GB"));
    assert!(notes.contains("~1.8x"));
    assert!(notes.contains("batch-load-admission-sized-from-files-refuses-past-the-hard-budget"));
}

/// M3: the cap is min(configured, volume-derived); the prune is
/// lineage-then-bytes with the in-flight set protected; the disk floor
/// refuses by name.
#[test]
fn m3_cache_cap_volume_derived_in_flight_protected() {
    let corpus = build_ane_seed_corpus();
    let m3 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "ane-compile-cache-cap-volume-derived-lineage-pruned")
        .expect("M3 present");
    // the cap arithmetic: a fixed 40 GB cap on a volume with 10 GB free
    // is no cap — the effective cap must shrink to the volume
    let configured = 40_u64 * 1024 * 1024 * 1024;
    let volume_free = 10_u64 * 1024 * 1024 * 1024;
    let reserve = 8_u64 * 1024 * 1024 * 1024;
    let effective = configured.min(volume_free).saturating_sub(reserve);
    assert_eq!(effective, 2 * 1024 * 1024 * 1024, "the volume binds");
    assert!(m3.fixed_code.contains("drop_other_variants_of"));
    assert!(m3.fixed_code.contains("lru_oldest_not_in"));
    assert!(m3.fixed_code.contains("BUILD_FLOOR_BYTES"));
    let notes = m3.context_notes().expect("M3 notes");
    assert!(notes.contains("112 to 29") || notes.contains("112 \u{2192} 29"));
    assert!(notes.contains("ready: 19/64"));
    assert!(notes.contains("reserve-then-commit-capacity-accounting"));
}

/// M4: the pitch grid identity (rows x 2 bytes on a 64-byte grid == rows
/// % 32); the off-grid shape is refused at plan time by name.
#[test]
fn m4_pitch_grid_floored_and_refused_at_plan_time() {
    let corpus = build_ane_seed_corpus();
    let m4 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "ane-plane-row-pitch-grid-refused-at-plan-time")
        .expect("M4 present");
    // the grid identity: 64-byte grid / 2-byte dtype == 32-row multiple;
    // 2150 rows (the 0.35-of-6144 class) floors to 2144? No — 2150 is
    // off-grid (2150 % 32 = 6) and must be REFUSED, not silently kept.
    let rows = 2_150_usize;
    assert_eq!(rows % 32, 6, "the off-grid shape the compiler accepted");
    assert!(m4.fixed_code.contains("ROW_MULTIPLE"));
    assert!(m4.fixed_code.contains("split_rows_checked"));
    let notes = m4.context_notes().expect("M4 notes");
    assert!(notes.contains("fail EVERY eval"));
    assert!(notes.contains("ane-int8-matmul-shape-silent-wrong-gate"));
}

/// M5: the seed clamp bounds the solve; the calibrated tag is distinct from
/// the plain (override) tag; the plateau is wide enough that near lands.
#[test]
fn m5_share_solved_once_sticks_never_interpolated() {
    let corpus = build_ane_seed_corpus();
    let m5 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "ane-split-share-per-silicon-never-interpolated")
        .expect("M5 present");
    // the balance seed: s* = A / (A + G); A = 11.8, G = 4.0 → ~0.75
    let (a, g) = (11.8_f64, 4.0_f64);
    let s = a / (a + g);
    assert!((0.25..=0.85).contains(&s), "the solve lands in the clamp");
    // the plateau: within ~6% of the optimum, the timing difference is noise
    let optimum = 0.85_f64;
    assert!((optimum - 0.80).abs() < 0.06, "landing near is enough");
    assert!(m5.fixed_code.contains("ShareTag::Calibrated"));
    assert!(m5.fixed_code.contains("ShareTag::Plain"));
    let notes = m5.context_notes().expect("M5 notes");
    assert!(notes.contains("never interpolation"));
    assert!(notes.contains("ane-split-calibration-fit-bandwidth-interference-term"));
}

/// M6: an adapter summed at forward from the FULL activation declines the
/// split; fused projections decline the same way.
#[test]
fn m6_full_activation_adapter_declines_split() {
    let corpus = build_ane_seed_corpus();
    let m6 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "ane-full-activation-adapter-declines-split")
        .expect("M6 present");
    // the arithmetic premise: the split makes only part of the activation
    // resident on the accelerator — an adapter summing the FULL activation
    // reads a vector the split never makes whole
    let total = 512_usize;
    let on_accelerator = 512 * 45 / 100; // the 0.45 share
    assert!(on_accelerator < total, "half never leaves the program");
    assert!(m6.fixed_code.contains("Declined"));
    assert!(m6.fixed_code.contains("projections_fused"));
    let notes = m6.context_notes().expect("M6 notes");
    assert!(notes.contains("aneBlockEligible"));
    assert!(notes.contains("forwardPair"));
}

/// M7: the deep-K cliff arithmetic — chunking restores the engine rate;
/// one tile width; tails are the GPU's.
#[test]
fn m7_deep_k_chunked_in_graph() {
    let corpus = build_ane_seed_corpus();
    let m7 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "ane-deep-k-reduction-chunked-in-graph")
        .expect("M7 present");
    // the measured cliff: one K=17408 operator at 4.3 TFLOPS vs chunked 11.8
    let (deep_rate, chunked_rate) = (4.3_f64, 11.8_f64);
    assert!(chunked_rate / deep_rate > 2.5, "the cliff is ~2.6x");
    let deep_k = 17_408_usize;
    let slab_k = 4_600_usize;
    assert!(deep_k.div_ceil(slab_k) >= 3, "the K chunks into slabs");
    assert!(m7.fixed_code.contains("K_CHUNK"));
    assert!(m7.fixed_code.contains("compile_conv_chunked"));
    let notes = m7.context_notes().expect("M7 notes");
    assert!(notes.contains("4.3 TFLOPS"));
    assert!(notes.contains("~4.6k"));
}

/// M8: role planes shared across shape classes because evals are serial;
/// the bind copies over (no memset).
#[test]
fn m8_io_planes_shared_per_shape_class() {
    let corpus = build_ane_seed_corpus();
    let m8 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "ane-io-planes-shared-per-shape-class")
        .expect("M8 present");
    // the footprint arithmetic: 3 role planes replace one-per-shape
    let shapes = 224_usize;
    let per_shape_planes = 2_usize;
    let naive = shapes * per_shape_planes;
    assert_eq!(naive, 448, "the naive bill the sharing collapses");
    assert!(m8.fixed_code.contains("Roles<"));
    assert!(m8.fixed_code.contains("copy_into"));
    let notes = m8.context_notes().expect("M8 notes");
    assert!(notes.contains("never memset at bind"));
    assert!(notes.contains("ane-concurrent-same-function-silent-corruption"));
    assert!(notes.contains("dual-bank-scratch-retention-per-round-class"));
}

// ── Batch 401 arm (the procedure-bank wrong-API-twin; Research 434's
// staged candidate #1) — the partial-zero + fail-closed decision content.

/// The wrong-API-twin law: identity indices serve procedure 0 and fail
/// every procedure > 0 (the PARTIAL zero a single-procedure smoke arm
/// reads green); the fix resolves from the OWNER and refuses a multi-
/// procedure bank by name; the failure counter is the only tell.
#[test]
fn b401_procedure_bank_wrong_api_partial_zero_refused() {
    let corpus = build_ane_seed_corpus();
    let rule = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "ane-procedure-bank-wrong-symbol-api-swallowed-slowdown")
        .expect("Batch 401 procedure-bank rule present");
    // the PARTIAL zero, demonstrated on a synthetic bank: identity
    // indices serve procedure 0 (the identity IS 0..count-1 for proc 0)
    // and are structurally wrong for every procedure past the first —
    // a single-procedure arm reads green while 200 of 252 evals died.
    let count = 8_usize;
    let identity = |_proc: usize| -> Vec<usize> { (0..count).collect() };
    assert_eq!(identity(0), (0..count).collect::<Vec<usize>>());
    // every procedure > 0 gets the same indices — wrong by construction
    // (a bank's procedures do NOT share one symbol numbering)
    assert_eq!(
        identity(1),
        identity(0),
        "identity: proc 1 answered proc 0's indices"
    );
    // the fail-closed gate: N > 1 without the capability refuses BY NAME;
    // a bank of one is NOT refused (the identity IS the contract there)
    let has_symbol_api = false;
    let gate_refuses = |bank: usize| bank > 1 && !has_symbol_api;
    assert!(
        gate_refuses(2),
        "the create gate refuses the multi-procedure bank"
    );
    assert!(!gate_refuses(1), "a bank of one is not refused");
    assert!(rule.fixed_code.contains("inner_model"));
    assert!(rule.fixed_code.contains("cannot be dispatched"));
    let notes = rule.context_notes().expect("Batch 401 rule notes");
    assert!(notes.contains("swallowed slowdown"));
    assert!(notes.contains("eval_failures"));
    assert!(notes.contains("200 of 252"));
    assert!(notes.contains("banks cost 23%"));
    assert!(notes.contains("degenerate-output-invalidates-throughput-claim"));
    assert!(notes.contains("ane-int8-matmul-shape-silent-wrong-gate"));
    assert!(notes.contains("silent-zero-launch-row-chunked-past-grid-z-ceiling"));
}

// ── Batch 445 arms (the ane-cgtools direct-framework wave; Plan 434 /
// Research 467) — the decision content of the seven rules, executed.

/// A1: the variable-weights law — bind-time gates refuse the two invalid
/// storage shapes by name, and the rewrite-vs-read cycle reads CURRENT
/// bytes with no recompile (the exactness triplet, sentinel-shaped: the
/// real oracle is the ANE runtime).
#[test]
fn b445_variable_weights_bind_gates_and_rewrite_cycle() {
    let corpus = build_ane_seed_corpus();
    let rule = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "iosurface-variable-weights-mutable-without-recompile")
        .expect("A1 present");
    // bind-time gate 1: capacity — the storage smaller than the spec's
    // allocation refuses typed with BOTH numbers
    let bind = |byte_len: usize, base: usize| -> Result<(), String> {
        let required = 4096_usize;
        if byte_len < required {
            return Err(format!("AllocationTooSmall {required} > {byte_len}"));
        }
        if !base.is_multiple_of(2) {
            return Err("Misaligned".to_string()); // f16: dtype width 2
        }
        Ok(())
    };
    assert!(bind(4095, 0).is_err(), "undersized storage refuses");
    assert!(bind(4096, 1).is_err(), "misaligned base refuses");
    assert!(bind(4096, 0).is_ok());
    // the rewrite-vs-read cycle: the host rewrites the bound surface
    // between runs and the next run reads CURRENT bytes — modeled as a
    // generation value the run observes AFTER the rewrite
    let mut surface_bytes = 1_u32;
    assert_eq!(surface_bytes, 1, "the first run read generation 1");
    let read_by_next_run = {
        surface_bytes = 0xff; // the CPU rewrite, no recompile
        surface_bytes
    };
    assert_eq!(
        read_by_next_run, 0xff,
        "the next run reads the rewritten bytes"
    );
    // the decoy: an unbound surface moved nothing (the initial value survives)
    let decoy = 0_u32;
    let decoy_after_batch = {
        let _ = surface_bytes; // the bound surface was rewritten; the decoy was not
        decoy
    };
    assert_eq!(
        decoy_after_batch, 0,
        "edit isolation: the decoy surface unchanged"
    );
    assert!(rule.fixed_code.contains("AllocationTooSmall"));
    assert!(rule.fixed_code.contains("Misaligned"));
    assert!(rule.fixed_code.contains("acquire"));
    assert!(!rule.fixed_code.contains("recompile_with_weights"));
    let notes = rule.context_notes().expect("A1 notes");
    assert!(notes.contains("constant_bytes == 0"));
    assert!(notes.contains("weights changed"));
    assert!(notes.contains("host-cache-immutable-device-weights"));
    assert!(notes.contains("lora_hot_swap"));
}

/// A2: value identity — two state-reading ops at the same shape are NOT
/// the same value; two constants with equal bytes ARE; the admission
/// gate is the sourceless check on both sides.
#[test]
fn b445_cse_sourceless_admission_gate() {
    let corpus = build_ane_seed_corpus();
    let rule = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "cse-admits-sourceless-ops-only")
        .expect("A2 present");
    // the gate, executed: same shape/op + non-empty inputs (the
    // read_state class) = NOT the same value; sourceless = shared
    let same = |inputs_a: usize, inputs_b: usize, bytes_eq: bool| -> bool {
        match (inputs_a, inputs_b) {
            (0, 0) => bytes_eq, // the constant arm: full byte equality
            _ => false,         // any operand => identity unprovable
        }
    };
    assert!(
        !same(1, 1, true),
        "state reads at one shape: not the same value"
    );
    assert!(same(0, 0, true), "sourceless pair: shared");
    assert!(!same(0, 1, true), "one-sided source: refused");
    assert!(rule.fixed_code.contains("ia.is_empty() && ib.is_empty()"));
    assert!(rule.fixed_code.contains("ba == bb"));
    assert!(rule.buggy_code.contains("shape"));
    let notes = rule.context_notes().expect("A2 notes");
    assert!(notes.contains("a.data == b.data"));
    assert!(notes.contains("read_state"));
}

/// B1: the hex positional grammar reconstructs EXACTLY with a naive
/// parser (hex mantissa digits are exact fractions, the exponent a power
/// of two) — parser-independent by construction; zero special-cased.
#[test]
fn b445_hex_positional_parser_independent_exact() {
    let corpus = build_ane_seed_corpus();
    let rule = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "exact-fp16-hex-literal-emission")
        .expect("B1 present");
    // a naive hex-positional parser: sign, mantissa hex digits, power-of-two
    // exponent — every reconstruction is EXACT (no rounding anywhere)
    let parse_hex = |text: &str| -> f32 {
        let body = text.strip_prefix("0x").expect("hex positional");
        let (mant, exp) = body.split_once('p').expect("p exponent");
        let exp: i32 = exp.parse().expect("int exponent");
        let mut value = 0.0_f32;
        let mut scale = 1.0_f32;
        for c in mant.chars() {
            if c == '.' {
                scale = 1.0 / 16.0;
                continue;
            }
            let digit =
                f32::from(u8::try_from(c.to_digit(16).expect("hex digit")).expect("hex digit"));
            value += digit * scale;
            scale /= 16.0;
        }
        value * 2.0_f32.powi(exp)
    };
    // "0x1.8p+0" is 1.5 — exact in every parser; "0x1.2p+3" is 9.0
    assert_eq!(parse_hex("0x1.8p+0"), 1.5);
    assert_eq!(parse_hex("0x1.2p+3"), 9.0);
    assert_eq!(parse_hex("0x0p+0"), 0.0); // the zero special case
    assert!(rule.fixed_code.contains("from_f32"));
    assert!(rule.fixed_code.contains("0x0p+0"));
    assert!(rule.buggy_code.contains("format!"));
    let notes = rule.context_notes().expect("B1 notes");
    assert!(notes.contains("JIT-kernel class"));
    assert!(notes.contains("gpu_83"));
    assert!(notes.contains("reference-round"));
}

/// B2: the finite-preservation gate — overflow refuses typed, precision
/// loss passes silently; the gate never refuses benignly (the property
/// that keeps it from being silenced).
#[test]
fn b445_finite_gate_refuses_only_overflow() {
    let corpus = build_ane_seed_corpus();
    let rule = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "fp16-narrowing-finite-preservation-gate")
        .expect("B2 present");
    // an RNE f16 narrowing good enough for the gate arithmetic at the
    // values the arms use (normals only; the decision content is the
    // finite/non-finite CLASS, not the last bit)
    let narrow = |v: f32| -> f32 {
        if v.abs() >= 131_008.0 {
            f32::INFINITY // the f16 overflow cliff
        } else if v != 0.0 && v.abs() < 5.96e-8 {
            0.0 // the f16 subnormal floor -> flush
        } else {
            v // representable-enough at these arms' values
        }
    };
    let gate = |v: f32| -> Result<f32, &'static str> {
        let n = narrow(v);
        if v.is_finite() && !n.is_finite() {
            Err("fp16") // overflow ONLY
        } else {
            Ok(n)
        }
    };
    assert!(gate(1e30).is_err(), "finite -> inf refuses typed");
    assert!(gate(1.5).is_ok(), "representable passes");
    assert!(
        gate(0.3).is_ok(),
        "rounding passes SILENTLY (not exact, finite)"
    );
    assert!(
        gate(1e-45).is_ok(),
        "subnormal flush passes (the gate is not exactness)"
    );
    assert!(rule.fixed_code.contains("is_finite"));
    assert!(rule.fixed_code.contains("InvalidValue"));
    let notes = rule.context_notes().expect("B2 notes");
    assert!(notes.contains("ane-fp16-norm-pow2-prescale-overflow"));
    assert!(notes.contains("ane-fp16-range-scale-folds-into-linear-operand"));
    assert!(notes.contains("PLAN-TIME"));
}

/// B3: the FFI tri-state — three outcomes, three typed arms; the
/// `unwrap_or` arm fires when the exception is absent (a foreign failure
/// without a catchable exception lands in ITS arm, never in success).
#[test]
fn b445_ffi_tri_state_three_typed_arms() {
    let corpus = build_ane_seed_corpus();
    let rule = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "objc-exception-boundary-tri-state-typed")
        .expect("B3 present");
    // the boundary, executed: (bool_ok, caught_exception) -> outcome
    let boundary = |ok: bool, thrown: Option<&str>| -> &'static str {
        if ok {
            "value"
        } else if thrown.is_some() {
            "exception"
        } else {
            "failed-without-exception" // the load-bearing arm
        }
    };
    assert_eq!(boundary(true, None), "value");
    assert_eq!(boundary(false, Some("ANEC error")), "exception");
    assert_eq!(boundary(false, None), "failed-without-exception");
    assert_eq!(boundary(false, None), "failed-without-exception"); // deterministic
    assert!(rule.fixed_code.contains("CompilerException"));
    assert!(rule.fixed_code.contains("CompilerFailed"));
    assert!(rule.buggy_code.contains("read_error_or_panic"));
    let notes = rule.context_notes().expect("B3 notes");
    assert!(notes.contains("unwrap_or"));
    assert!(notes.contains("probe-unknown-tri-state"));
    assert!(notes.contains("capability-probe-fail-closed-negative-cached"));
    assert!(notes.contains("OnceLock"));
}

/// T0b raiser: the graph-identity gate — a foreign handle refuses even at
/// the same slot index; identity scopes the id space (the identity is
/// minted per instance from one process-wide counter).
#[test]
fn b445_foreign_tensor_refused_even_at_same_slot() {
    #[derive(Clone, Copy, PartialEq)]
    struct T {
        id: usize,
        gi: u64,
    }
    let corpus = build_ane_seed_corpus();
    let rule = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "foreign-tensor-graph-identity-refusal")
        .expect("T0b raiser present");
    // two instances mint distinct identities; slot 3 exists in BOTH;
    // the gate admits only identity+slot matches
    let check = |t: T, gi: u64, slots: usize| -> bool { t.gi == gi && (t.id < slots) };
    let foreign_at_same_slot = T { id: 3, gi: 7 };
    assert!(
        !check(foreign_at_same_slot, 9, 8),
        "foreign identity refuses at slot 3"
    );
    let own = T { id: 3, gi: 9 };
    assert!(check(own, 9, 8), "own identity at own slot admits");
    let stale = T { id: 99, gi: 9 };
    assert!(!check(stale, 9, 8), "own identity, absent slot refuses");
    assert!(rule.fixed_code.contains("graph_identity"));
    assert!(rule.fixed_code.contains("ForeignTensor"));
    let notes = rule.context_notes().expect("raiser notes");
    assert!(notes.contains("T0b"));
    assert!(notes.contains("ssa-plan-time-well-formedness"));
}

/// B4: the zero-copy boundary — buffer outputs keep their storage dtype;
/// the conversion arm is gone (the copy it would hide is the cost the
/// lane exists to avoid); Bool's `UInt8` mapping happens pre-boundary.
#[test]
fn b445_buffer_output_keeps_storage_dtype() {
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Dt {
        F16,
        U8,
    }
    let corpus = build_ane_seed_corpus();
    let rule = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "buffer-output-refuses-storage-conversion")
        .expect("B4 present");
    // the boundary: a buffer output declares its storage dtype; any
    // conversion request at the boundary refuses typed
    let emit = |storage: Dt, requested: Dt| -> Result<Dt, &'static str> {
        if storage == requested {
            Ok(storage)
        } else {
            Err("a buffer output keeps its storage type")
        }
    };
    assert!(emit(Dt::F16, Dt::F16).is_ok());
    assert_eq!(
        emit(Dt::F16, Dt::U8),
        Err("a buffer output keeps its storage type")
    );
    assert!(rule.fixed_code.contains("KEEPS ITS STORAGE TYPE"));
    assert!(rule.fixed_code.contains("InvalidProgram"));
    assert!(rule.fixed_code.contains("TensorToBuffer"));
    assert!(rule.buggy_code.contains("convert_to"));
    let notes = rule.context_notes().expect("B4 notes");
    assert!(notes.contains("zero-copy-row-stride-pads-to-64b"));
    assert!(notes.contains("DECLARATION"));
}

/// The face ledger: the five count-neutral faces this batch folded —
/// the reuse pole, the census primitive, the pad-stride pole, the
/// composition gate, and the compile-share pole — recorded on their
/// owners' notes, never as standalone rules.
#[test]
fn b445_faces_recorded_on_owners() {
    let corpus = build_ane_seed_corpus();
    let pool = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "ane-host-output-pool-unbounded-call-bound")
        .expect("pool rule present");
    let pool_notes = pool.context_notes().expect("pool notes");
    assert!(pool_notes.contains("REUSE POLE"));
    assert!(pool_notes.contains("319b2cba"));
    let pitch = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "ane-plane-row-pitch-grid-refused-at-plan-time")
        .expect("pitch rule present");
    let pitch_notes = pitch.context_notes().expect("pitch notes");
    assert!(pitch_notes.contains("PAD-STRIDE pole"));
    let cap = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "ane-compile-cache-cap-volume-derived-lineage-pruned")
        .expect("cap rule present");
    let cap_notes = cap.context_notes().expect("cap notes");
    assert!(cap_notes.contains("CENSUS PRIMITIVE"));
    let silent = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "ane-int8-matmul-shape-silent-wrong-gate")
        .expect("silent-wrong rule present");
    let silent_notes = silent.context_notes().expect("silent-wrong notes");
    assert!(silent_notes.contains("T0b raiser"));
    assert!(silent_notes.contains("7 written state variables"));
    // the rust_perf-side compile-share face lives in entries_74 (its own
    // domain's tests pin that corpus's shape); the mis-referenced target
    // is recorded there, never invented here.
}

#[test]
fn b449_m2_numerics_rules_present() {
    let corpus = build_ane_seed_corpus();
    // R1: the MAC-class parity reference is the CHIP'S model, never host
    // IEEE — the LEAD; R2's generation-pinned arithmetic folded as its
    // regime clause (M2 = h14g pinned; re-measure per generation).
    let r1 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "ane-mac-parity-reference-is-chip-model-not-host-ieee")
        .expect("R1 present");
    assert_eq!(r1.family, AneFamily::Validation);
    let r1_notes = r1.context_notes().expect("R1 notes");
    assert!(r1_notes.contains("M2 (h14g)"));
    assert!(r1_notes.contains("26 of the 56 probe rows"));
    assert!(r1_notes.contains("corpus/fixtures/"));
    // R3: the activation tables are measured — no closed form; the two
    // kernel_opt adjudications are IN-RULE.
    let r3 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "ane-activation-tables-measured-no-closed-form")
        .expect("R3 present");
    assert_eq!(r3.family, AneFamily::Numerics);
    let r3_notes = r3.context_notes().expect("R3 notes");
    assert!(r3_notes.contains("exact-bf16-domain-activation-lut"));
    assert!(r3_notes.contains("sigmoid-lut-integer-domain-no-float-env"));
    assert!(r3_notes.contains("corpus/fixtures/b449_ane_numerics.rs"));
    // R4: the epilogue contract — bias in the accumulator, scale after
    // conversion; the range-scale fold adjudication is IN-RULE.
    let r4 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "ane-epilogue-contract-bias-in-accumulator-scale-after-conversion")
        .expect("R4 present");
    assert_eq!(r4.family, AneFamily::Numerics);
    let r4_notes = r4.context_notes().expect("R4 notes");
    assert!(r4_notes.contains("ane-fp16-range-scale-folds-into-linear-operand"));
    // every 449 rule carries the lineage needles + the annotation
    for (id, notes) in [
        (
            "ane-mac-parity-reference-is-chip-model-not-host-ieee",
            r1_notes,
        ),
        ("ane-activation-tables-measured-no-closed-form", r3_notes),
        (
            "ane-epilogue-contract-bias-in-accumulator-scale-after-conversion",
            r4_notes,
        ),
    ] {
        assert!(notes.contains("Batch 449"), "{id} carries the batch tag");
        assert!(notes.contains("57c9eb1e"), "{id} carries the pin");
        assert!(
            notes.contains("NotBenchable-by-domain"),
            "{id} discloses the annotation"
        );
    }
    // the faces ride their owners in-place
    let gap = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "ane-prediction-gap-fewer-bigger-calls")
        .expect("gap rule present");
    let gap_notes = gap.context_notes().expect("gap notes");
    assert!(gap_notes.contains("~260 ms"));
    assert!(gap_notes.contains("DEC_KA_HOLD_MS"));
    let palette = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "ane-weight-palette-depth-retention-gate")
        .expect("palette rule present");
    let palette_notes = palette.context_notes().expect("palette notes");
    assert!(palette_notes.contains("2.37x"));
    assert!(palette_notes.contains("1.55-1.64x"));
}

#[test]
fn b513_omarchy_ane_rules_present() {
    let corpus = build_ane_seed_corpus();
    // R1: the cap-wall window-aliasing two-part witness — the B+ LEAD;
    // condition 1's BOTH witness halves are in-rule (the admission bar).
    let r1 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "ane-cap-wall-window-aliasing-two-part-witness")
        .expect("R1 present");
    assert_eq!(r1.family, AneFamily::Lifecycle);
    let r1_notes = r1.context_notes().expect("R1 notes");
    assert!(r1_notes.contains("TWO-PART WITNESS"));
    assert!(r1_notes.contains("ANE_H18_RES_HARD_MAX 160"));
    assert!(r1_notes.contains("corpus/fixtures/b513_omarchy_ane.rs"));
    // R2: the dual-engine gate+up stack with the priced host half-join;
    // condition 2's falsifier priced NOT-fired, demotion predicate standing.
    let r2 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "dual-engine-ktile-stack-host-half-join")
        .expect("R2 present");
    assert_eq!(r2.family, AneFamily::GraphShape);
    let r2_notes = r2.context_notes().expect("R2 notes");
    assert!(r2_notes.contains("h18.unsupported-program"));
    assert!(r2_notes.contains("corpus/fixtures/b513_omarchy_ane.rs"));
    // the faces are count-neutral: the owners carry them in notes
    let parity = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "ane-stage-parity-gate-cpu-vs-ane-same-model")
        .expect("stage-parity present");
    assert!(
        parity
            .context_notes()
            .expect("parity notes")
            .contains("Batch 513")
    );
    let gap = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "ane-prediction-gap-fewer-bigger-calls")
        .expect("prediction-gap present");
    let gap_notes = gap.context_notes().expect("gap notes");
    assert!(gap_notes.contains("Batch 513"));
    assert!(gap_notes.contains("300"));
    // every 513 rule carries the annotation + a source pin
    for notes in [r1_notes, r2_notes] {
        assert!(notes.contains("NotBenchable-by-domain"));
        assert!(notes.contains("@ "));
    }
}

#[test]
fn b517_mlx_staged_residue_rules_present() {
    let corpus = build_ane_seed_corpus();
    // R6: the quant-scale decode is the reference engine's own bit read,
    // copied into ONE format-parameterized family + the all-codes probe;
    // the B449 compose-cite rides in-rule (the plan-491 T5a routing).
    let r6 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "quant-reads-copied-from-reference-engine")
        .expect("R6 present");
    assert_eq!(r6.family, AneFamily::PaletteQuant);
    let r6_notes = r6.context_notes().expect("R6 notes");
    assert!(r6_notes.contains("fp8.h, copied"));
    assert!(r6_notes.contains("ane-mac-parity-reference-is-chip-model-not-host-ieee"));
    assert!(r6_notes.contains("corpus/fixtures/b517_mlx_fp4.rs"));
    assert!(r6_notes.contains("00687aaa2703aab2ca285a3a7a0182584ada8dbb"));
    // the version-pin law is in-rule (the decode is the ENGINE VERSION'S).
    assert!(r6_notes.contains("re-pins"));
    // the annotation + source pin discipline
    assert!(r6_notes.contains("NotBenchable-by-domain"));
    assert!(r6_notes.contains("@ "));
}

#[test]
fn b530_omarchy_ane_rules_present() {
    let corpus = build_ane_seed_corpus();
    // R1: the fenced-submit two-regime — the B+ LEAD; the worker-only-async
    // premise + the runway + the falsifier all in-rule.
    let d1 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "ane-submit-fence-presignaled-worker-only-async")
        .expect("D1 present");
    assert_eq!(d1.family, AneFamily::Serving);
    let d1_notes = d1.context_notes().expect("D1 notes");
    assert!(d1_notes.contains("guaranteed before SUBMIT_SYNC returns"));
    assert!(d1_notes.contains("ane-hybrid-pipeline-block-granularity-not-layer-interleave"));
    assert!(d1_notes.contains("corpus/fixtures/b530_ane.rs"));
    // R2: the host-LUT chain NaN narrowing — the exhaustive 65536 gate
    // is MANDATORY in-rule (the ported-numeric-algorithm law).
    let d3 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "ane-host-lut-bridge-replays-chain-nan-narrowing")
        .expect("D3 present");
    assert_eq!(d3.family, AneFamily::Numerics);
    let d3_notes = d3.context_notes().expect("D3 notes");
    assert!(d3_notes.contains("canonical qNaN"));
    assert!(d3_notes.contains("65536"));
    assert!(d3_notes.contains("ane-activation-tables-measured-no-closed-form"));
    assert!(d3_notes.contains("corpus/fixtures/b530_ane.rs"));
    // R3: the envelope rung pick — lean-first, the typed per-host refusal,
    // the K>S loud exit; the adjacencies adjudicated (A7 + entries_173 + B513 R2).
    let d4 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "ane-envelope-srun-batch-verify-lean-first-typed-refusal")
        .expect("D4 present");
    assert_eq!(d4.family, AneFamily::Serving);
    let d4_notes = d4.context_notes().expect("D4 notes");
    assert!(d4_notes.contains("maxdiff ~0.92"));
    assert!(d4_notes.contains("ane-budget-envelope"));
    assert!(d4_notes.contains("dual-engine-ktile-stack-host-half-join"));
    assert!(d4_notes.contains("corpus/fixtures/b530_ane.rs"));
    // The faces are count-neutral: the owners carry them in notes.
    let gap = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "ane-prediction-gap-fewer-bigger-calls")
        .expect("prediction-gap present");
    let gap_notes = gap.context_notes().expect("gap notes");
    assert!(gap_notes.contains("Batch 530"));
    assert!(gap_notes.contains("row-batching"));
    assert!(gap_notes.contains("13.86"));
    assert!(gap_notes.contains("2.139"));
    let cap = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "ane-cap-wall-window-aliasing-two-part-witness")
        .expect("cap-wall present");
    let cap_notes = cap.context_notes().expect("cap notes");
    assert!(cap_notes.contains("Batch 530"));
    assert!(cap_notes.contains("EOPNOTSUPP"));
    assert!(cap_notes.contains("ESHUTDOWN"));
    // the new rules carry the annotation + a source pin
    for notes in [d1_notes, d3_notes, d4_notes] {
        assert!(notes.contains("NotBenchable-by-domain"));
        assert!(notes.contains("@ "));
    }
}

/// Batch 601 — the CUDA-upload-ring sibling face lands on the
/// iosurface mutable-weights owner (Plan 595 / Research 601, the omlx
/// v0.8.9 delta, #6925's `take()` in-place rebind + the `begin()` guard).
#[test]
fn batch601_face_present_on_iosurface_owner() {
    let corpus = build_ane_seed_corpus();
    let host = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "iosurface-variable-weights-mutable-without-recompile")
        .expect("iosurface owner present");
    let notes = host.context_notes().expect("iosurface notes");
    assert!(
        notes.contains("FACE (Batch 601, Plan 595 / Research 601, count-neutral"),
        "the upload-ring sibling face must ride the iosurface owner"
    );
    assert!(
        notes.contains("reading an upload buffer on the CPU moved it"),
        "the face must carry the begin() exactness guard quote"
    );
    assert!(
        notes.contains("array[...] = weights"),
        "the face must carry the in-place rebind quote"
    );
}

/// Batch 606 — the ane-native binary-point rule + the B449 M4 face
/// (Plan 599 / Research 604, paoloanzn/ane-native PR #26 @ 01e78b4,
/// BSD 3-Clause; the THREE-regime decision content + the typed refuse
/// path + the count-neutral face riding the M2 owner).
#[test]
fn b606_ane_native_binary_point_present() {
    let corpus = build_ane_seed_corpus();
    // R1: the two-sided band — the fit window, the side-differentiated
    // no-fit remedies (partition vs prescale), the typed refuse path,
    // and the B=16 == M2 instance all in-rule.
    let r1 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "ane-accumulator-binary-point-two-sided-band")
        .expect("R1 present");
    assert_eq!(r1.family, AneFamily::Numerics);
    let r1_notes = r1.context_notes().expect("R1 notes");
    assert!(
        r1_notes.contains("2^(31-B)"),
        "the overflow threshold law in-rule"
    );
    assert!(
        r1_notes.contains("two-sided band"),
        "the two-sided band named"
    );
    assert!(r1_notes.contains("4..=31"), "the verified band pinned");
    assert!(
        r1_notes.contains("B=16"),
        "the M2 instance instance in-rule"
    );
    assert!(
        r1_notes.contains("ane-mac-parity-reference-is-chip-model-not-host-ieee"),
        "the B449 compose"
    );
    assert!(
        r1_notes.contains("deterministic-moe-accumulate-fixed-point-atomic"),
        "the host-grid cousin compose"
    );
    assert!(
        r1_notes.contains("ane-fp16-range-scale-folds-into-linear-operand"),
        "the prescale compose"
    );
    assert!(r1_notes.contains("prescale"), "regime (c) remedy named");
    assert!(r1_notes.contains("partition"), "regime (b) remedy named");
    assert!(
        r1_notes.contains("Issue 1287"),
        "the katgpt-rs follow-through pointer"
    );
    assert!(r1_notes.contains("corpus/fixtures/b606_ane.rs"));
    assert!(r1_notes.contains("NotBenchable-by-domain"));
    assert!(r1_notes.contains("@ "));
    // The F1 face: the M4 datapoint rides the B449 owner's notes in-place.
    let b449 = corpus
        .entries
        .iter()
        .find(|e| e.rule_id == "ane-mac-parity-reference-is-chip-model-not-host-ieee")
        .expect("B449 owner present");
    let b449_notes = b449.context_notes().expect("B449 notes");
    assert!(
        b449_notes.contains("FACE (Batch 606"),
        "the M4 face must ride the B449 owner"
    );
    assert!(
        b449_notes.contains("PARTIAL only"),
        "the face must name the unmeasured halves"
    );
    assert!(
        b449_notes.contains("UNKNOWN"),
        "the face must disclose the unknown default B"
    );
    assert!(
        b449_notes.contains("Issue 1287"),
        "the face must point at the variant follow-up"
    );
}
