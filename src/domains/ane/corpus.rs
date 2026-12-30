//! Seed corpus — the ANE host-orchestration rules (Research 409 R1–R6 seed
//! + the Research 421 anemll branch-delta wave, Batch 376; the two-source
//!   convergences kept).
//!
//! Each rule pairs a **reference shape** (the stateful / mis-placed /
//! overflow-prone host pattern) with a **fixed shape** (the stateless /
//! placed / guarded pattern). The patterns are Rust-shaped pseudocode of the
//! HOST side (the CoreML/ANE graph and its placement config), so the shared
//! `RustAnalyzerPruner` can validate them in the fast path — the ANE
//! *concept* is encoded in the structure and the `notes` decision content,
//! not in `CoreML` tooling syntax. Every rule carries its source provenance
//! and regime condition in `notes` (the `context_notes` channel) and is
//! disclosed `NotBenchable-by-domain` — the win metric lives in the
//! CoreML/ANE runtime.
//!
//! Sources (quotes re-verified at the pins in Research 409 + 421; the 421
//! wave re-verified at the NEW tip `fe8de185d7ff45e5663a21f2ecfd3d9e1f2ffe40`
//! — the batch T0 re-pin, the verdict pin `912925f7` had moved):
//! - `shershah1024/liquidcodec-ane` @ `177f90246605f60d10df0372396acc3f5222d597`
//!   (LFM Open License v1.0; NOTICE transcribes Liquid AI attribution +
//!   CC-BY-4.0 samples).
//! - `beshkenadze/nemotron-3.5-asr-streaming-0.6b-coreml-ane-stream` README
//!   @ `3dabd79` (the second source — caches-in/caches-out convergence).
//! - `Anemll/anemll-forge` @ `fe8de185` branch `v8-gpu-ane-prefill` (MIT;
//!   the V8 hybrid prefill + Core AI port notes + the two-pinned diff
//!   `117ded62..fe8de185` proving the `v8_prefill` docs NEW since the 09-30
//!   verdict pin).
//! - `ddalcu/mlx-serve` @ `96311b26` (MIT; the Batch 399 ANE wave — the
//!   `docs/reference.md` "ANE prefill rules" + media-offload + share-table
//!   sections and the gotchas incidents they cite; Research 432 §Queue
//!   named this surface "the ane domain's next seed", the Batch 398 T0 pin
//!   still the tip at this batch's T0).

// Uniform `r#"..."#` raw-string style is deliberate for the data table —
// several shapes embed double quotes in their comments (the eval_fixtures
// convention; the allow is the shape, not a lint dodge).
#![allow(clippy::needless_raw_string_hashes)]

use crate::corpus::Corpus;
use crate::domains::ane::{AneDomain, AneFamily, AneRule};

/// The liquidcodec ANE provenance every rule cites (one constant, one line
/// per rule's notes — never a per-rule copy that can drift).
const LC_ANE: &str = "liquidcodec-ane @ 177f902 (lc_ane.py)";
const BESH: &str = "beshkenadze/nemotron-3.5-asr-streaming-0.6b-coreml-ane-stream README @ 3dabd79";
const ANEM: &str = "Anemll/anemll-forge @ fe8de185 (v8-gpu-ane-prefill branch; re-pinned at the batch T0 past the 912925f verdict pin)";
const MLXS: &str = "ddalcu/mlx-serve @ 96311b26 (docs/reference.md; the Batch-398 T0 pin, re-verified at the Batch-401 T0 — the tip has since moved, the pin is the record)";
const MLXSG: &str = "ddalcu/mlx-serve @ 96311b26 (docs/gotchas/engine-mlx.md)";
const ANE_CG: &str = "computer-graphics-tools/ane @ 319b2cba (the direct AppleNeuralEngine.framework bindings; MIT in-tree; the uzu exp/ane dep layer below — the tip UNMOVED at this batch's T0 re-clone, HEAD == pin verified)";
const ANE_M2: &str = "123-code/Apple-Neural-Engine @ 57c9eb1e (the M2 (h14g) measured oracle + the author's M2-ANE blog; NO LICENSE — transcription-only, decision content quoted, original Rust fixtures; HEAD == pin at the batch T0)";
const OMARCHY_ANE: &str = "joshuaswarren/omarchy-ane @ 8d5850662 (re-pinned at the Batch 530 T0; was 8e5cb999 at B513 — the 74-commit delta 8e5cb999..8d585066 re-verified the load-bearing quote sites: the res160 receipt + ANE_H18_RES_HARD_MAX 160 (ane_h18_progtab.h:43), the w82 README lever row, the SUBMIT_SYNC fence contract (ane_accel.h:186-192), lut_bridge.c, pick_envelope_s; MIT in-tree at the pin; receipts/ + ane/h18 + tools/qwen4; the narrative pin is the author's blog https://joshuawarren.com/blog/qwen4-35b-dual-ane-m6-linux/ — POST-ONLY, live-fetched 2026-12-13)";
const MLXSM: &str = "ddalcu/mlx-serve @ 96311b26 (docs/gotchas/models-media.md)";
const MLXSV3: &str = "ddalcu/mlx-serve @ 00687aaa2703aab2ca285a3a7a0182584ada8dbb (tag v26.12.3, MIT in-tree; the B515/B517 pin; src/sdk/quant/fp4.zig)";
const ANEM_Q4: &str = "Anemll/anemll-forge @ 3a819580db328afd434e47f4c13a9ceea9d0c07e (branch qwen4-35B; MIT in-tree; the Batch 598 pin — the research/qwen4/ subtree NEW since the B376 pin fe8de185, a 350-commit delta; blobless clone .raw/anemll-forge-q4 KEPT until batch landing, then rm)";
const ANE_NATIVE: &str = "paoloanzn/ane-native PR #26 @ merge pin 01e78b4677671ba520e9d916c2db669f06d3ab29 (2026-12-23; BSD 3-Clause in-tree, license-clean — PR-able unlike the B449 oracle source; verified config M4 + macOS 26.7.1 (25G241), Apple clang 21.0.0; the Batch 606 pin)";
const ANNOTATION: &str = "suggestion-only, NotBenchable-by-domain (the win metric lives in the CoreML/ANE runtime; no validator on this box hosts it) — measure on the target host before adopting";

#[must_use]
#[allow(clippy::too_many_lines)] // data table, not logic
pub fn build_ane_seed_corpus() -> Corpus<AneDomain> {
    let entries = vec![
        // ── R1 (B+ LEAD) — two-source convergence ────────────────────────────
        AneRule {
            rule_id: "ane-fixed-window-mask-stateless-streaming".to_string(),
            ane_concept: "fixed-shape stateless windowing replaces stateful streaming caches"
                .to_string(),
            trigger: "a streaming host that carries decoder/conv state across chunks \
                      (an MLState handle, a cache ring, KV-style state) where the model's \
                      receptive field fits a fixed window"
                .to_string(),
            buggy_code: r#"// Stateful streaming: every chunk re-opens the cached state; the
// conversion must carry MLState in/out and the runtime pays the stateful path.
struct StreamDecoder {
    cache: Vec<f32>,
}

impl StreamDecoder {
    fn next_chunk(&mut self, chunk: &[f32]) -> Vec<f32> {
        self.cache.extend_from_slice(chunk);
        decode(&self.cache)
    }
}

fn decode(window: &[f32]) -> Vec<f32> {
    window.iter().map(|x| x * 2.0).collect()
}"#
            .to_string(),
            fixed_code: r#"// Stateless fixed window: the receptive field is bounded by the window,
// so the graph needs NO state — chunks are identical to the full read
// (the chunked ≡ full property the conversion proves once).
const WINDOW: usize = 120;

const fn receptive_field() -> usize {
    // conv(5, d=6) + dilated stack (3, d=29) — must fit the window, or the
    // stateless conversion is REFUSED (the admission gate).
    5 * 6 + 3 * 29
}

fn window_chunk(frames: &[f32], start: usize) -> Vec<f32> {
    let field = receptive_field();
    let mut window = vec![0.0f32; WINDOW];
    let valid = WINDOW.min(frames.len().saturating_sub(start));
    window[..valid].copy_from_slice(&frames[start..start + valid]);
    // The validity mask zeroes conv inputs and masks attention keys, so the
    // zero-padded tail contributes nothing — chunked == full by construction.
    mask_tail(&mut window, valid);
    decode(&window)
}

const fn admission_gate() -> bool {
    receptive_field() <= WINDOW
}

fn mask_tail(window: &mut [f32], valid: usize) {
    for slot in window.iter_mut().skip(valid) {
        *slot = 0.0;
    }
}

fn decode(window: &[f32]) -> Vec<f32> {
    window.iter().map(|x| x * 2.0).collect()
}"#
            .to_string(),
            family: AneFamily::Streaming,
            notes: Some(format!(
                "ADMISSION GATE is the decision content: receptive field <= window \
                 (liquidcodec: \"receptive field is 5*6 + 3*29 = 117 frames < 120\"); the validity \
                 mask zeroes conv inputs + masks attention keys; chunked == full proven by a check \
                 whose negative control fails by design (chunks without left context differ 3.2). \
                 TWO-SOURCE convergence: {BESH} does the same with caches as explicit in/out \
                 (\"no MLState\"). KINSHIP: pad-tail-to-fixed-tile (gpu_08) owns tail-padding — THIS \
                 owns whole-graph windowing replacing the stateful path; cite both. Regime: CoreML/ANE \
                 streaming hosts. {ANNOTATION}. Sources: {LC_ANE}; {BESH}. FACE (plan-376 hardening, \
                 riir-infer bench 1220 T5 rows — the chunk CADENCE at this shape): our streaming \
                 ASR pipeline ran chunked with two fixed shapes ([1,128,49] first / [1,128,65] \
                 step) exactly as this rule prescribes, and the measured lesson is SEQUENTIAL, \
                 never intra-stream overlapped: a producer/consumer SPSC pipe (encoder chunk N+1 \
                 under chunk N's decode tail) read 27.18x/30.30x = 0.552x/0.669x of the best-CPU \
                 ceiling — under the 0.74x preregistered bar — because the decode tail's joint \
                 calls share the ANE with the next chunk's encoder and encoder RTFx drops -13%/-15% \
                 under overlap (measured overlap fraction 24.5%/29.2%); CLOSED NEGATIVE, the pipe \
                 not adopted. The stateless-window property itself held (CER integrity 10.76 vs \
                 10.75 sequential) — what failed is co-SCHEDULING, not windowing: the fixed-window \
                 host stays sequential across its own chunks."
            )),
        },
        // ── R2 (B) — the overflow pole of the pow2 prescale family ──────────
        AneRule {
            rule_id: "ane-fp16-norm-pow2-prescale-overflow".to_string(),
            ane_concept: "power-of-2 prescale keeps fp16 norm statistics from overflowing FACE (Batch 561 - ml-explore/mlx @ 7c34b3e4fdd193858574f44180fd28369430a684 '[Metal] Keep two-pass attention partials in float16 range' #5127, MIT, quotes byte-verified at the T0 clone .raw/b561-mlx this lane; count-neutral - the pow2-prescale range-management LAW stays this rule's, the face adds the STORE-BOUNDARY MEAN-NORMALIZE instance for cross-block attention partials): two-pass attention stores per-block partials (sum(exp(s - max_b) * v)) in the OUTPUT dtype (half) - unnormalized partials overflow f16's 65504 at large values (v=16384 over 4096 keys); the repair PRE-NORMALIZES at the store - `U inv = sum_exp_score > 0 ? 1.0f / sum_exp_score : 0.0f; for (...) o[i] *= inv;` (a block MEAN, always in range; the zero-denominator arm stores zeros) - and the second pass's combine factor carries the block sum back: `factor = fast::exp(maxs[simd_gid] - max_score); if constexpr (is_half) factor *= sums[simd_gid];` - the scale is FACTORED between store and combine, never lost, and the normalization fires ONLY for the narrow store dtype (`if constexpr (is_same_v<T, half>)`; the f32 path keeps the incumbent bytes). Batch 561."
                .to_string(),
            trigger: "an fp16 mean-of-squares / RMS norm whose squared accumulator can \
                      overflow half precision (residual streams reach thousands while fp16 \
                      maxes at 65,504 and x^2 quadruples the exponent headroom)"
                .to_string(),
            buggy_code: r#"// fp16 norm on a hot residual stream: x^2 overflows half precision
// before the mean lands (x ~ 2300 on the residual; 2300^2 over fp16 max).
fn rms_norm_fp16(x: &[f32]) -> Vec<f32> {
    let sum_sq: f32 = x.iter().map(|v| v * v).sum();
    let inv = 1.0 / sum_sq.sqrt();
    x.iter().map(|v| v * inv).collect()
}"#
            .to_string(),
            fixed_code: r#"// Power-of-2 prescale: scale each norm so the scaled max |x| <= 32
// (x^2 mean stays far below the fp16 max); the prescale is a power of two,
// so the un-scale is EXACT (no mantissa change, only the exponent).
const PRESCALE_SHIFT: i32 = 6; // 2^6 = 64: max |x| 2048 -> 32; (32)^2 = 1024 << 65,504

fn rms_norm_fp16_prescaled(x: &[f32]) -> Vec<f32> {
    let scale = f32::from(2u8).powi(PRESCALE_SHIFT);
    let scaled: Vec<f32> = x.iter().map(|v| v / scale).collect();
    let sum_sq: f32 = scaled.iter().map(|v| v * v).sum();
    let inv = 1.0 / sum_sq.sqrt();
    // The norm result is scale-invariant: no un-scale needed on the output.
    scaled.iter().map(|v| v * inv).collect()
}"#
            .to_string(),
            family: AneFamily::Numerics,
            notes: Some(format!(
                "Regime: fp16/ANE-class arithmetic on norm statistics — never needed on f32 hosts. \
                 Source quote: \"prescale each norm so the scaled max |x| is <= 32 (x^2 mean stays far \
                 below fp16 max)\" — the residual stream reaches ~2,300 vs fp16 max 65,504. KINSHIP: \
                 the prescale family (B242 masked-in-place, hi-lo-split-pow2) owns the SUBNORMAL-FLOOR \
                 pole on GEMM operands — THIS owns the OVERFLOW pole on norm statistics. Distinct pole \
                 of the same pow2 law; merge refused. FACE (Batch 376, the UNDERFLOW pole of the \
                 prescale itself): a prescale sized for LARGE magnitudes creates subnormals at TINY \
                 ones — anemll's RMSNorm with a /64 pre-scale hit embeddings with rms 0.015, where \
                 (x/64)^2 ~= 5e-8 is fp16-subnormal and Core AI's ANE lowering mis-normalized (qkv \
                 0.70x per-token scalar, cos still 1.0 — invisible to cosine checks; their lesson \
                 verbatim: \"check norms / magnitudes, not only cosines\"). The pole law: a prescale \
                 factor must keep BOTH ends in range — max|x|/s below the format max AND \
                 (min|x|/s)^2 above the subnormal floor; a scale-free spelling (xs = x / max|x|, \
                 squares in [0,1]) sidesteps both poles when a fixed factor cannot. {ANNOTATION}. \
                 Sources: {LC_ANE} L40+L237; the pole: {ANEM} (COREAI_PORT_NOTES.md compiler \
                 differences #2)."
            )),
        },
        // ── R3 (B−) — host placement ─────────────────────────────────────────
        AneRule {
            rule_id: "ane-compute-plan-pin-cpu-and-neural-engine".to_string(),
            ane_concept: "pin compute units to CPU+ANE, never .all — placement decides residency"
                .to_string(),
            trigger: "a CoreML host whose compute-unit policy is left at `.all` (or unset) \
                      while the model is meant to run on the Neural Engine"
                .to_string(),
            buggy_code: r#"// `.all` lets the runtime place the whole graph wherever it likes —
// in practice the GPU wins and the ANE idles.
fn load_model(path: &str) -> LoadedModel {
    let config = ComputeUnits::All;
    load_with(path, config)
}

struct LoadedModel;
fn load_with(_path: &str, _units: ComputeUnits) -> LoadedModel {
    LoadedModel
}

enum ComputeUnits {
    All,
    CpuAndNeuralEngine,
}"#
            .to_string(),
            fixed_code: r#"// cpuAndNeuralEngine keeps 100% cost-weighted ANE residency; the int32
// mask ops drop to CPU as a negligible island — placement islands are
// acceptable, a whole-graph GPU demotion is not.
fn load_model(path: &str) -> LoadedModel {
    let config = ComputeUnits::CpuAndNeuralEngine;
    load_with(path, config)
}

struct LoadedModel;
fn load_with(_path: &str, _units: ComputeUnits) -> LoadedModel {
    LoadedModel
}

enum ComputeUnits {
    All,
    CpuAndNeuralEngine,
}"#
            .to_string(),
            family: AneFamily::Placement,
            notes: Some(format!(
                "Regime: CoreML/ANE hosts. Source quotes: \"with .all, CoreML places the whole graph on \
                 the GPU (~2% ANE)\"; \".cpuAndNeuralEngine keeps 100% cost-weighted ANE residency\"; \
                 \"int32 mask ops drop to CPU as one negligible island\" — placement islands are \
                 acceptable. Zero prior corpus owners for compute-unit placement. {ANNOTATION}. \
                 Source: {BESH}. MEASURED (riir-infer bench 1220, the plan-633 ASR stage record — \
                 our own placement census on M5 Ultra, not the source's claim): at \
                 cpuAndNeuralEngine the encoder+joint graphs place 100%/100% COST-WEIGHTED on ANE \
                 (placed-op share 97.78/97.79% — the 36-op int-mask island carries ~zero cost \
                 weight) at every batch b1/b28/b56/b112, while dec_step (a 2-layer one-step LSTM) \
                 stays 0% CPU-resident — a SECOND legitimate island class (recurrent-op, beside the \
                 int-mask one): islands are fine when cost-weighted ~zero, and the census that \
                 proves it is the SYNC `MLComputePlan.load_from_path(compute_units=cpuAndNeuralEngine)` \
                 returning `MLComputePlanCost` (the async-None instrument finding superseded). \
                 PLACEMENT != SPEED: the same record's G2 FAILED at 0.57x/0.67x of the best CPU \
                 cell — a graph can place perfectly and still lose the lane; measure RTFx vs the \
                 best CPU cell before adopting (the roofline harness `AnePeaks::m5` is the \
                 calibration row). RESIDENCY (the T4 rows): a graph recompiled from `.mlpackage` \
                 costs ~6,600 ms EVERY load; from a stable compiled plan 49 ms (135x; joints \
                 64-82 -> 4.5-6.7 ms) — pin the placement AND the compiled-plan cache, never \
                 re-derive at boot; the host model (21 s, 6.1 GB) is the true cold cost, the graphs \
                 reload in ~0.15 s total from a stable `.mlmodelc` path. CO-RESIDENCY (the T2 \
                 rows): the ANE lane is ADDITIVE to a CPU-1T lane at this load class (concurrent \
                 over serial 1.875x/1.383x system; per-lane deltas within ±3.1%; CER delta 0.00 on \
                 all four lanes x both scorer contracts) — placement policy and co-scheduling \
                 policy are independent decisions; co-schedule freely at light load and re-measure \
                 at heavy."
            )),
        },
        // ── R4 (B−) — graph shape decides lowering ───────────────────────────
        AneRule {
            rule_id: "ane-graph-restructure-for-ane-lowering".to_string(),
            ane_concept: "restructure the graph so ops lower onto the ANE (fold projections, 1x1 convs)"
                .to_string(),
            trigger: "a converted model whose op census shows most ops falling back to the CPU \
                      (the negative control: post-training int4 left 386 of 464 ops on the CPU)"
                .to_string(),
            buggy_code: r#"// Separated projections + linear-as-matmul ops: shapes the ANE lowering
// cannot fuse, so the ops fall back to the CPU.
fn projections(x: &[f32], w_q: &[f32], w_k: &[f32]) -> (Vec<f32>, Vec<f32>) {
    let q = matmul(x, w_q);
    let k = matmul(x, w_k);
    (q, k)
}

fn matmul(x: &[f32], w: &[f32]) -> Vec<f32> {
    x.iter().map(|v| v * w[0]).collect()
}"#
            .to_string(),
            fixed_code: r#"// One folded projection + 1x1 convs instead of linears: the graph shape
// the ANE lowers whole. (The measured negative stands as the regime
// evidence: plain post-training int4 "dropped to 9.8 dB and left the ANE
// (386 of 464 ops on the CPU)" — restructure, don't just quantize.)
fn projections_folded(x: &[f32], w_qk: &[f32]) -> (Vec<f32>, Vec<f32>) {
    let half = w_qk.len() / 2;
    let q = conv1x1(x, &w_qk[..half]);
    let k = conv1x1(x, &w_qk[half..]);
    (q, k)
}

fn conv1x1(x: &[f32], w: &[f32]) -> Vec<f32> {
    x.iter().map(|v| v * w[0]).collect()
}"#
            .to_string(),
            family: AneFamily::GraphShape,
            notes: Some(format!(
                "Source quotes: \"projections folded into one 48->512 linear; 1x1 convs instead of \
                 linears\"; the NEGATIVE is the regime evidence — plain post-training int4 \"dropped to \
                 9.8 dB and left the ANE (386 of 464 ops on the CPU)\". Adjacent to \
                 one-program-many-functions-accelerator-service-memory (residency axis) — THIS owns \
                 the lowering axis; distinct. FACE (Batch 376, two second instances — algebraic \
                 rewrite + op substitution both decide placement): (a) the doubling inverse spelled \
                 as chained matmuls of COMPUTED matrices, (I+N)^-1 = (I-N)(I+N^2)(I+N^4), put NO ANE \
                 region in the whole graph (layer 0 ran 131 ms off-ANE) while a single dynamic 8x8 \
                 batched matmul placed fine — the fix is an ALGEBRAICALLY equivalent rewrite (forward \
                 substitution over the 8 rows, elementwise + reduce) that lands fully on the ANE \
                 (1.6 ms standalone): restructure means RE-SPELLING the math, not just reshaping ops. \
                 (b) `index_copy_` KV writes lower to `scatter_nd` and the graph goes to the GPU \
                 (15 ms); the placed design keeps KV read-only inputs with host-committed rows — one \
                 placement-hostile op demotes the whole graph, so the op SUBSTITUTION (what crosses \
                 the boundary, what stays) is part of the same decision. {ANNOTATION}. Sources: \
                 {LC_ANE} L5+L52; the instances: {ANEM} (COREAI_PORT_NOTES.md compiler differences \
                 #1 + #3)."
            )),
        },
        // ── R5 (B−) — precision-critical DSP edge ────────────────────────────
        AneRule {
            rule_id: "ane-precision-dsp-stays-cpu-fp32".to_string(),
            ane_concept: "keep the STFT/iFFT tail on CPU fp32; the learned stack takes the ANE"
                .to_string(),
            trigger: "a DSP head/tail (complex exp, iFFT, overlap-add) converted into the ANE \
                      package where fp16 phase error compounds"
                .to_string(),
            buggy_code: r#"// The whole pipeline — STFT head included — rides the fp16 graph; the
// complex exponentials lose phase precision at half width.
fn pipeline_fp16(samples: &[f32]) -> Vec<f32> {
    let spec = stft_fp16(samples);
    decode_fp16(&spec)
}

fn stft_fp16(_samples: &[f32]) -> Vec<f32> {
    Vec::new()
}

fn decode_fp16(spec: &[f32]) -> Vec<f32> {
    spec.to_vec()
}"#
            .to_string(),
            fixed_code: r#"// The STFT head runs OUTSIDE the package (CPU, fp32); the learned stack
// runs on the ANE. Complex exp / iFFT / overlap-add stay exact where they
// are precision-critical.
fn pipeline_split(samples: &[f32]) -> Vec<f32> {
    let spec = stft_fp32_cpu(samples);
    let frames = decode_ane(&spec);
    overlap_add_fp32_cpu(&frames)
}

fn stft_fp32_cpu(_samples: &[f32]) -> Vec<f32> {
    Vec::new()
}

fn decode_ane(spec: &[f32]) -> Vec<f32> {
    spec.to_vec()
}

fn overlap_add_fp32_cpu(frames: &[f32]) -> Vec<f32> {
    frames.to_vec()
}"#
            .to_string(),
            family: AneFamily::PrecisionDsp,
            notes: Some(format!(
                "Regime: precision-critical DSP at graph edges. Source quote: \"the STFT head runs \
                 outside the package (CPU, fp32)\" — complex exp / iFFT / overlap-add tail stays CPU \
                 fp32 for precision while the learned stack runs ANE. {ANNOTATION}. Source: {LC_ANE} \
                 L6 + the tail. FACE (plan-376 hardening, our own pipeline — riir-infer bench 1220): \
                 the split posture is what made parity PROVABLE — mel front-end + greedy decode tail \
                 outside the ANE graphs, the learned encoder/joint inside: encoder parity 100% token \
                 identity x3 real clips (12-39 steps, real-buffer chunks, caches threaded \
                 end-to-end; ANE fp16 encoded frames max-abs <= 0.134 / rel-RMS <= 3.8% vs torch \
                 fp32 — close floats, identical tokens), decoder+joint 100% token identity + \
                 exact_match x3 clips (drift g <= 0.007 on a 0.27 scale; per-step argmax agreement \
                 100%; max_symbols None — the model cfg carries NO cap, a recipe-level =2 is not \
                 the model's). Parity lanes compare PER-STEP quantities; the cumulative `y_sequence` \
                 comparison is a recorded artifact class (bench 1220)."
            )),
        },
        // ── R6 (B−) — palette depth retention gate ───────────────────────────
        AneRule {
            rule_id: "ane-weight-palette-depth-retention-gate".to_string(),
            ane_concept: "palette depth is a measured retention gate, never a published verdict"
                .to_string(),
            trigger: "adopting a palettization depth because a published card claims it neutral \
                      (8-bit palettized won +28% word-identical on one model; 6-bit degraded the \
                      transcript there, while another shipper claims 6-bit WER-neutral)"
                .to_string(),
            buggy_code: r#"// Adopt the depth a README claims: 6-bit palettized "WER-neutral" —
// measured elsewhere, transferred here unverified.
fn pack_weights_6bit(weights: &[f32]) -> Vec<u8> {
    palette_quantize(weights, 6)
}

fn palette_quantize(_w: &[f32], bits: u8) -> Vec<u8> {
    vec![bits]
}"#
            .to_string(),
            fixed_code: r#"// Measure retention per posture; adopt only a depth whose transcript
// retention on THIS model is neutral (int8 weight-only = size-not-speed on
// ANE: 316x vs 320x fp16; 8-bit won +28% word-identical once; 6-bit
// degraded there AND was claimed neutral elsewhere — method-dependent).
fn pack_weights_measured(weights: &[f32], depth: u8, retention: f64) -> Option<Vec<u8>> {
    if retention_gate(retention) {
        Some(palette_quantize(weights, depth))
    } else {
        None
    }
}

const fn retention_gate(retention: f64) -> bool {
    retention >= 1.0
}

fn palette_quantize(_w: &[f32], bits: u8) -> Vec<u8> {
    vec![bits]
}"#
            .to_string(),
            family: AneFamily::PaletteQuant,
            notes: Some(format!(
                "MEASURED TWICE INDEPENDENTLY: int8 weight-only = size-not-speed on ANE (316x vs 320x \
                 fp16, {LC_ANE}); 8-bit palettized \"+28% faster ... word-for-word identical\" while \
                 their 6-bit \"degraded the transcript\" ({BESH}); liquidcodec 4/6-bit k-means gave \
                 4.4/16.6 dB. REGIME-CONDITION DISCREPANCY RECORDED HONESTLY: FluidAudio ships 6-bit \
                 palettized encoder layers claiming WER-neutral — palette tolerance is METHOD-dependent \
                 (group size/quantizer differ); the rule lands as \"measure retention per posture, \
                 never assume either published verdict transfers\". {ANNOTATION}. FACE (Batch 449 / \
                 Plan 436 / Research 469 — 123-code/Apple-Neural-Engine @ 57c9eb1e, NO LICENSE — \
                 transcription-only; the blog's Memory section): the chip's weights stream from \
                 DRAM on EVERY dispatch as a separate stream — compression is a THROUGHPUT \
                 lever, not disk savings: int4 2.37x faster, sparse 1.55-1.64x (the M1 blog \
                 measurements). The retention-gate decision already consumes this axis via the \
                 cost model; the face names the MECHANISM so a palette-depth choice never reads \
                 compression as a storage-only trade. Compose, never a second owner. THIRD \
                 MEASUREMENT (our own, riir-infer bench 1220 P2.5): coremltools 9 \
                 `palettize_weights` (kmeans, nbits=8) FAILED the parity leg on a real pipeline — \
                 1 of 3 clips catastrophic (fleurs 13.08 s at 11.1% identity, early diverge + \
                 length drift; the other two exact) — so the published \"8-bit palettized \
                 word-for-word identical\" class does not transfer to this method either; the arm \
                 was refused before RTFx/CER (the parity gate did its job). The gate now has \
                 THREE independent owners of \"measure per posture\": FluidAudio 6-bit neutral \
                 (their method), {BESH} 8-bit identical (their method), ours 8-bit kmeans FAILING \
                 identity per-clip — and the OURS row sharpens the gate: PER-CLIP, not aggregate \
                 (the failure was 1 of 3 clips; a pooled identity score would have read 66% \
                 \"mostly identical\" and passed — the gate reads per-clip worst-case). FACE (the \
                 fp16 tier binds the same gate): the SAME record's G1 FAILED at the fp16 tier — \
                 CER delta vs the fp32 reference +1.46 (fleurs) / +7.22 (tvspeech) against the \
                 +0.5 bar, family-ASYMMETRIC at identical code and two byte-identical passes — \
                 precision-tier retention is per-family conditional (the lossy-surface law), the \
                 tier is demoted by the ungate law, and token identity on 3 parity clips did NOT \
                 predict transcript retention at n=100. FACE (the CPU lane too): int8 dynamic \
                 quantization (DynamicQuantizeLinear islands) is CPU-NEGATIVE on M5 Ultra MLAS \
                 (16-18x vs fp's 28-32x — the islands cost more than int8 saves); liquidcodec's \
                 \"int8 ~ neutral\" does not transfer to the CPU SIMD lane either."
            )),
        },
        // ── Batch 449 (Plan 436 / Research 469) — the ANE M2 numerics wave:
        // 123-code/Apple-Neural-Engine @ 57c9eb1e (NO LICENSE —
        // transcription-only). The measured M2 (h14g) MAC+epilogue contract,
        // bit-exact against ~221k silicon outputs + 296,323 FPGA outputs.
        // 3 rules + 2 count-neutral faces (the faces ride their owners
        // in-place); R2's generation-pinned arithmetic clause FOLDED into R1
        // at the T1.4 face-or-rule call (the pin is R1's regime condition,
        // never a standalone rule).
        // ── R1 (A− LEAD) — the parity reference for the MAC class ────
        AneRule {
            rule_id: "ane-mac-parity-reference-is-chip-model-not-host-ieee".to_string(),
            ane_concept: "a bit-exactness/parity claim on the accelerator MAC class compares
                          against the CHIP'S ARITHMETIC MODEL, never host IEEE fp16/fp32 — the
                          M2 instance: products rounded onto a 2^-16 grid ties-away-from-zero,
                          one exact 32-bit signed fixed-point sum (LSB 2^-16), sticky ±Inf when
                          |sum| >= 2^15, NaN acting as inf WITH ITS OWN SIGN, denormal inputs
                          kept, products dropped when Ea+Eb < -16 — host IEEE disagrees on
                          predictable inputs (2048+1: chip 2050, RNE 2048; 4096+1024 ones:
                          chip 5120, the M1 tile model 5116)"
                .to_string(),
            trigger: "a numerics-parity harness, a stage-parity comparison, or a ported
                      kernel whose acceptance check taps host fp16/fp32 math as the ground
                      truth for what the accelerator's multiply-accumulate must produce"
                .to_string(),
            buggy_code: r#"// The parity oracle is host math: fp16 products, fp32 accumulation,
// round-half-to-even back to fp16, every NaN +Inf. It ACCEPTS a
// graph whose MAC semantics differ from the chip's, and REJECTS
// (or mis-tunes) a graph the chip executes exactly.
fn mac_parity(x: &[u16], w: &[u16], ane_out: u16) -> Result<(), String> {
    let host = host_dot(x, w); // IEEE: RNE + fp32 sum + NaN -> +Inf
    if host != ane_out {
        return Err(format!("parity drift: host {host:#06x} vs ane {ane_out:#06x}"));
    }
    Ok(())
}

fn host_dot(x: &[u16], w: &[u16]) -> u16 {
    // 2048 + 1 lands at 2048 here; the chip says 2050.
    let mut acc = 0.0f32;
    for (xi, wi) in x.iter().zip(w.iter()) {
        acc += f32::from(*xi) * f32::from(*wi);
    }
    f32::to_rne_fp16(acc)
}

trait F16Bits {
    fn f32_from_bits(b: u16) -> f32;
}
"#
            .to_string(),
            fixed_code: r#"// FIXED: the parity reference is the chip's arithmetic MODEL — the
// measured contract ported once, replayed against recorded outputs,
// then used as the oracle for every MAC-class parity claim.
enum ChipModel {
    // M2 (h14g): the measured instance this workspace pins.
    M2,
}

fn chip_dot(model: ChipModel, x: &[u16], w: &[u16], ane_out: u16) -> Result<(), String> {
    let reference = match model {
        ChipModel::M2 => m2_dot(x, w), // 2^-16 grid, ties away,
    }; // 32-bit fixed-point sum, sticky ±Inf at 2^15
    if reference != ane_out {
        return Err(format!(
            "parity drift: chip-model {reference:#06x} vs ane {ane_out:#06x}"
        ));
    }
    Ok(())
}

fn m2_dot(_x: &[u16], _w: &[u16]) -> u16 {
    0
}

enum ChipModelUnused {}
"#
            .to_string(),
            family: AneFamily::Validation,
            notes: Some(format!(
                "THE LAW, verbatim at the pin (oracle/m2_mac.py docstring): products are the exact
                 fp16 x fp16 product (a NaN acts as inf WITH ITS OWN SIGN; 0 x inf -> +0); if
                 Ea + Eb < -16 the product is dropped (denormals count as exponent -14), else it
                 is rounded to a multiple of 2^-16, ties away from zero; products are summed
                 exactly (sign + 31-bit fixed point, LSB 2^-16); a running sum with |sum| >= 2^15
                 sticks at +/-inf (no wrap-around; inf - inf -> +0; index order matched every
                 order probe); the sum converts to fp16 ties away from zero. THE ORACLE GAP: 'standard
                 CPUs round differently (IEEE ties-to-even and floating-point accumulation), so
                 ordinary fp16 or float32 CPU math doesn't match the chip on every input' — the
                 discriminating probes: [4096] + [1]*1024 -> chip 5120 vs the M1 tile model 5116;
                 [B,-B,1]*16 keeps all 16 ones at B=4096 on the chip where the M1 model keeps 4;
                 2048+1 -> 2050 (RNE 2048); an interior partial > 2^15 sticks at inf even when
                 later terms cancel. THE MODEL IS VERIFIED, not fitted: replayed bit-exact against
                 every vector in silicon/vectors/ (~221k outputs) and re-implemented in
                 SystemVerilog, verified bit-for-bit on 296,323 FPGA outputs. THE GENERATION PIN
                 (R2, folded at the T1.4 call): this contract is MEASURED ON M2 (h14g) ONLY — the
                 paper's M1 model predicted only 26 of the 56 probe rows on the M2 ('same company,
                 one generation apart, different arithmetic'); the repo's own open question is
                 whether the M2 accumulator holds on M3/M4/M5 — an M1-class or unverified-silicon
                 parity claim using these rules is the MISUSE class; re-pin per generation before
                 trusting the reference. FACE (Batch 606, the PARTIAL M4 answer — paoloanzn/ane-native
                 PR #26 @ 01e78b4 BSD-3, M4 + macOS 26.7.1): the M4 accumulator is 32-bit fixed
                 point with the binary point PROGRAMMABLE 4..=31 via the private MIL attribute
                 ANEBinaryPoint — increment 2^-B, sticky overflow at 2^(31-B), so B=16 reproduces
                 THIS pin's contract exactly (2^-16 grid, sticky at 2^15); the mechanism generalizes
                 with B as the parameter and this rule is the B=16 point. PARTIAL only: the
                 product-drop rule, NaN-own-sign, denormal-keep, ties-away and the fp16-output
                 conversion are UNMEASURED on M4, and the M4 compiler DEFAULT binary point is
                 UNKNOWN — never imply 16. The variant follow-up rides katgpt-rs Issue 1287
                 (open at the batch). ADJUDICATIONS: compose with ane-stage-parity-gate-
                 cpu-vs-ane-same-model (A1 — THAT owns WHEN to tap stages and the magnitude/
                 subnormal checks; THIS supplies WHAT the comparison reference is for the MAC
                 class; a stage tap whose oracle is host IEEE mis-classifies exact chip behavior
                 as drift) and ane-int8-matmul-shape-silent-wrong-gate (A4 — form admission,
                 host-checked; THIS the value-level oracle once the form admits); the third
                 granularity is kernel_opt accelerator-backend-first-tile-acceptance-gate
                 (adoption on the first real input). Distinct from ane-fp16-norm-pow2-prescale-
                 overflow (norm-statistics overflow at a partial-sum seam — a RANGE lever, not
                 the accumulator's arithmetic semantics) and from ane-fp16-range-scale-folds-
                 into-linear-operand (range folding — R4 owns the epilogue contract). LANE DISCIPLINE:
                 'for long contractions where precision matters, keep the accumulation off the ANE'
                 (the blog's rules of thumb) — the fixed-point accumulator is still fp16 at the
                 output, so error grows with long dot products; the chip oracle tells you EXACTLY
                 how. REGIME: MAC-class bit-exactness/parity claims on Apple-silicon ANE (M2
                 pinned; other generations re-measure first), direct-ANE compilation postures,
                 ANE-vs-host reference-model debugging. ANTI-REGIME: tolerance-class checks (a
                 1e-3 stage gate never needed bit-exactness — host IEEE is a fine REFERENCE THERE,
                 disclosed as such); non-ANE backends. Fixture: src/domains/ane/corpus/fixtures/
                 b449_ane_numerics.rs (the original Rust port of the contract — differentially
                 tested against the source's Python scalar reference at the pin: 54 published
                 probe rows + 768 K=1 products + 3000 random dots + 8000 scale products, ZERO
                 mismatches; the goldens are the published probe values).
                 {ANNOTATION}. Sources: Batch 449 / Plan 436 / Research 469 — {ANE_M2} (oracle/m2_mac.py:1-11 + docs/numerics.md §0
                 table + README:22; the blog's M1-vs-M2 table and the tile probe; the FPGA
                 verification README:7)."
            )),
        },
        // ── R3 (B) — activation tables are MEASURED, no closed form ────────
        AneRule {
            rule_id: "ane-activation-tables-measured-no-closed-form".to_string(),
            ane_concept: "the accelerator's activation functions are MEASURED 65,536-entry \
                          tables, not formulas — no closed form reproduces them: a 33-knot \
                          piecewise-linear fit misses ~40 ulp, a bit-segmented tanh fit \
                          reaches only ~0.75 ulp, and the chip's gelu(0) reads -0.000754 \
                          where the mathematical answer is exactly +0 — bit-exact activation \
                          claims need the measured table, and tolerance claims must \
                          DISCLOSE the ~0.003 error class"
                .to_string(),
            trigger: "an activation (gelu / sigmoid / tanh) on the accelerator is implemented \
                      from a host formula, a fitted approximation, or a tolerance-band \
                      check, and presented as matching the chip's numerics — bit-exact \
                      or 'correct'"
                .to_string(),
            buggy_code: r#"// The activation is 'the formula': a host gelu assumed to match the
// chip because the formula IS the mathematical definition. The
// tolerance check even passes — the chip is CLOSE to the formula
// (~3e-3 class) — so the drift ships as 'correct'.
fn gelu_ane(x: &[f16], out: &mut [f16]) -> Result<(), &'static str> {
    for (i, xi) in x.iter().enumerate() {
        let f = 0.5 * f32::from(*xi) * (1.0 + erf(f32::from(*xi)));
        out[i] = f16::from_f32(f);
    }
    Ok(()) // claimed: chip-parity
}

fn erf(_x: f32) -> f32 {
    0.0
}
"#
                .to_string(),
            fixed_code: r#"// FIXED: the activation's oracle is the chip's MEASURED table —
// dumped once per generation and loaded as data. A closed form may
// serve only with its error class DISCLOSED, never as bit-exact.
enum ActivationSource {
    MeasuredTable,
    ClosedForm { max_abs_err: f32 },
}

fn gelu_ane(source: ActivationSource, out: &mut [f16]) -> Result<(), String> {
    match source {
        // the chip's own numbers, bit-exact by construction
        ActivationSource::MeasuredTable => lut_gelu(out),
        // approximation: disclose the ~3e-3 class, never claim parity
        ActivationSource::ClosedForm { max_abs_err } if max_abs_err > 0.0 => {
            formula_gelu(out);
            Ok(())
        }
        ActivationSource::ClosedForm { .. } => Err(
            "a closed form is never bit-exact: the chip's gelu(0) is \
             -7.54e-4, the formula's is +0"
                .into(),
        ),
    }
}

fn lut_gelu(_out: &mut [f16]) {}
fn formula_gelu(_out: &mut [f16]) {}
"#
                .to_string(),
            family: AneFamily::Numerics,
            notes: Some(format!(
                "THE MEASUREMENT (epilogue_summary.json at the pin): the chip's activations are \
                 measured 65,536-entry tables; the source tried to fit closed forms and \
                 REJECTED them all — a uniform 33-knot piecewise-linear approximation misses \
                 ~40 ulp, bit-segmented tables fit tanh to ~0.75 ulp only. THE DISCRIMINATING \
                 BOUNDARIES: gelu(0) = -0.0007538795471191406 on the chip where the \
                 mathematical answer is exactly +0 — bit-parity dies at f(0) alone; sigmoid's \
                 max absolute error on |x| < 16 is ~0.0033548 — close, never bit-exact; \
                 sigmoid reads flat below -9.93; exp saturates to Inf above 11.09. THE \
                 CONSISTENCY LAW: the source reports fused epilogue == standalone activation \
                 composed with the MAC output on its inputs — recorded here, not re-adjudicated \
                 by the fixture. MANDATORY ADJUDICATIONS vs kernel_opt, both directions: \
                 exact-bf16-domain-activation-lut (B189) is the FLOAT-domain EXACT table — \
                 OUR class is the CHIP's own table being APPROXIMATE, so a 'recompute the \
                 activation correctly' host formula can never be bit-exact; the two compose \
                 (a float-domain exact LUT for a host kernel's own answer; a measured table \
                 for chip parity) and neither subsumes the other; \
                 sigmoid-lut-integer-domain-no-float-env (B436) is the no-float REGIME's \
                 256-entry int8 clamp table — a legality boundary where float is banned, \
                 disjoint from THIS's approximation-vs-measured axis on float hardware. \
                 Distinct from ane-fp16-range-scale-folds-into-linear-operand (R4's epilogue \
                 contract) and from ane-fp16-norm-pow2-prescale-overflow (range management). \
                 Fixture: src/domains/ane/corpus/fixtures/b449_ane_numerics.rs \
                 f449_r3_closed_form_fails + f449_r3_mac_identity (the K=1 MAC round-trip \
                 census over ALL 65,536 fp16 inputs pins 20,479 change bits — the port's \
                 fingerprint); the port is differentially tested against the source's Python \
                 scalar reference: 54 published probe rows + 768 K=1 products + 3000 random \
                 dots + 8000 scale products, ZERO mismatches. {ANNOTATION}. Sources: Batch 449 / \
                 Plan 436 / Research 469 — {ANE_M2} \
                 (oracle/m2_epilogue.py + silicon/vectors/act_*.npz + docs/numerics.md + \
                 epilogue_summary.json)."
            )),
        },
        // ── R4 (B−) — the epilogue CONTRACT: bias in the accumulator, scale after ─
        AneRule {
            rule_id: "ane-epilogue-contract-bias-in-accumulator-scale-after-conversion".to_string(),
            ane_concept: "the accelerator's matmul epilogue is a CONTRACT with an order: the \
                          bias (a 2^-16-grid value, ties-away) is the accumulator's FIRST \
                          product — literally prepending (bias, 1.0) to the (x, w) lanes — \
                          the sum converts to fp16 ties-away ONCE, the scale is a SEPARATE \
                          ties-away fp16 multiply after that conversion (zero loses its \
                          sign), and ReLU runs on the fp16 result — a bias-last epilogue \
                          or a scale folded into an operand is a different contract, not \
                          chip parity"
                .to_string(),
            trigger: "an epilogue implementation or a parity fixture places the bias or the \
                      scale differently from the chip — a bias added in fp16 after the dot, \
                      a scale folded into an operand, a swapped scale/ReLU order — and the \
                      result is called chip-matching"
                .to_string(),
            buggy_code: r#"// The epilogue is 'bias, then scale' in host order: the dot runs, THEN
// the fp16 bias is added, then the scale. The overflow timing is wrong
// (bias-last survives rows the chip sticks at Inf) and 0 x scale keeps
// -0 where the chip yields +0.
fn epilogue_host(dot: f16, bias: f16, scale: f16) -> f16 {
    let biased = dot + bias; // bias AFTER the sum — wrong place
    let scaled = biased * scale; // -0 x scale -> -0 — wrong sign
    if scaled < f16::ZERO {
        f16::ZERO
    } else {
        scaled
    } // relu
}
"#
                .to_string(),
            fixed_code: r#"// FIXED: the chip's order — bias enters the accumulator FIRST
// (prepend (bias, 1.0) to the lanes), one fp16 conversion, then the
// scale as a SEPARATE ties-away multiply (zero -> +0), then ReLU.
fn epilogue_chip(x: &[u16], w: &[u16], bias: u16, scale: u16) -> u16 {
    let mut lanes_x = vec![bias]; // the bias is the accumulator's first product
    lanes_x.extend_from_slice(x);
    let mut lanes_w = vec![ONE]; // w = 1.0 for the bias lane
    lanes_w.extend_from_slice(w);
    let sum = m2_dot(&lanes_x, &lanes_w); // fixed-point sum + ONE fp16 conversion
    relu16(fp16_mul_away(sum, scale)) // separate mul, ties-away, 0 -> +0
}

const ONE: u16 = 0x3C00;

fn relu16(v: u16) -> u16 {
    if v >> 15 == 1 && v & 0x7FFF != 0 {
        0x0000
    } else {
        v
    }
}
"#
                .to_string(),
            family: AneFamily::Numerics,
            notes: Some(format!(
                "THE MEASURED ORDER (oracle/m2_epilogue.py at the pin): bias-first is the \
                 overflow-timing DISCRIMINATOR — with bias +2e4 and lanes +2e4, -2e4 the chip \
                 sticks at +Inf at the SECOND term (2e4 + 2e4 crosses the 2^15 sticky boundary \
                 mid-accumulation) while a bias-last epilogue ends at 2e4 finite; the bias is \
                 literally the lane (bias, 1.0) PREPENDED to the (x, w) lanes, and an fp32 \
                 bias converts to fp16 RNE first. THEN one fp16 conversion, ties away from \
                 zero (2048+1 -> 2050 where RNE gives 2048). THEN the scale: a SEPARATE fp16 \
                 multiply, ties away — the oracle tie 0x3802 x 0x3900 lands halfway and rounds \
                 to 0x3503 where the host half-even twin gives 0x3502 — and zero loses its \
                 sign (0 x -2.5 -> +0; -0 in -> +0 out); 2^-14 x -2.5 lands exactly at 0x8900. \
                 ReLU runs on the fp16 result. MANDATORY ADJUDICATION vs \
                 ane-fp16-range-scale-folds-into-linear-operand, both directions: THAT rule \
                 folds a RANGE scale into the linear operand to pre-manage overflow headroom \
                 on ane statistics — a numerics-DESIGN lever that changes what the kernel \
                 computes by construction; THIS owns the chip's OWN output contract at the \
                 boundary the consumer cannot change — a scale folded into the operand is \
                 exactly the BUGGY class here, so the two compose (fold for range on your own \
                 kernels; keep the chip's order when you claim chip parity) and neither \
                 replaces the other. The overflow-timing fact composes with R1 \
                 (ane-mac-parity-reference-is-chip-model-not-host-ieee): bias-first is one of \
                 the probes where the host-IEEE reference disagrees with the chip on \
                 PREDICTABLE inputs. Fixture: src/domains/ane/corpus/fixtures/ \
                 b449_ane_numerics.rs f449_r4_bias_first + f449_r4_scale_after + \
                 f449_r4_output_ties; the port receipt (54 published probe rows + 768 K=1 \
                 products + 3000 random dots + 8000 scale products vs the source's Python \
                 reference, ZERO mismatches) covers the epilogue path. {ANNOTATION}. Sources: \
                 Batch 449 / Plan 436 / Research 469 — {ANE_M2} (oracle/m2_epilogue.py + \
                 docs/numerics.md epilogue section)."
            )),
        },
        // ── Batch 376 wave (Research 421, the anemll branch delta) ─────────
        // ── A4 (B, the LEAD) — shape-dependent silent wrongness of INT8 forms ─
        AneRule {
            rule_id: "ane-int8-matmul-shape-silent-wrong-gate".to_string(),
            ane_concept: "an accelerator's quantized matmul is correct only at shapes its lowering \
                          supports — wrong results arrive with no error signal, so every NEW form \
                          (shape, split, fusion) is checked against a host reference before it serves"
                .to_string(),
            trigger: "a new quantized (INT8/FP8-class) accelerator matmul form — a different K \
                      width, a K-split, a fused gate+up pair, a new batch width — about to enter \
                      service on the strength of its measured speed alone"
                .to_string(),
            buggy_code: r#"// The new INT8 form benchs faster, so it is adopted on the speed
// number alone. Two of its shapes compute near-zero (rel err ~1.0)
// and one computes rel err ~1.24 — silently; nothing in the serving
// path compares against the reference.
fn serve_ffn(x: &[f32], rows: usize, form: Form) -> Vec<f32> {
    match form {
        Form::GateUpK5120 => int8_matmul_pair(x, W_GATE, W_UP), // rel 0.98: wrong
        Form::Blocks17x1024NoSplit => int8_matmul(x, W17),      // rel 1.24: wrong
        Form::SplitK => int8_matmul_split_k(x, W17),            // the fast, correct form
    }
}

enum Form { GateUpK5120, Blocks17x1024NoSplit, SplitK }

fn int8_matmul_pair(_x: &[f32], _a: &[i8], _b: &[i8]) -> Vec<f32> {
    Vec::new()
}

fn int8_matmul(_x: &[f32], _w: &[i8]) -> Vec<f32> {
    Vec::new()
}

fn int8_matmul_split_k(_x: &[f32], _w: &[i8]) -> Vec<f32> {
    Vec::new()
}"#
                .to_string(),
            fixed_code: r#"// FIXED: the host-reference gate runs ONCE per new form at the
// shapes it will serve; a form that fails the check is refused
// (or kept behind its proven-good shapes only) — the speed number
// never certifies correctness.
enum Form { GateUpK5120, Blocks17x1024NoSplit, SplitK }

fn host_reference(x: &[f32]) -> Vec<f32> {
    // fp32 ground truth on the same weights
    x.iter().map(|v| v * 2.0).collect()
}

fn rel_err(a: &[f32], b: &[f32]) -> f64 {
    let num: f64 = a
        .iter()
        .zip(b.iter())
        .map(|(p, q)| (p - q).abs() as f64)
        .sum();
    let den: f64 = b.iter().map(|v| v.abs() as f64).sum::<f64>().max(1e-12);
    num / den
}

fn admit_form(form: Form, probe: &[f32]) -> Result<Form, &'static str> {
    let got = serve_form(probe, form);
    if rel_err(&got, &host_reference(probe)) <= 0.01 {
        Ok(form)
    } else {
        // "with nothing to signal it" — the check IS the signal
        Err("quantized form silently wrong at this shape; refuse or K-split")
    }
}

fn serve_form(x: &[f32], form: Form) -> Vec<f32> {
    let _ = (x, form);
    Vec::new()
}"#
                .to_string(),
            family: AneFamily::Validation,
            notes: Some(format!(
                "THE LAW, verbatim at the pin (PREFILL_RESEARCH.md shape probe + lesson 3): \"Gate and \
                 up as separate K=5120 matmuls compute wrong results (rel 0.98) at any width, and so \
                 does 17x1024 without the K split at 1024 rows (rel 1.24), with nothing to signal it. \
                 Always check ANE INT8 output against a host reference.\" / \"Fast ANE INT8 forms can \
                 be silently wrong. Check every new form against a host reference.\" THE MEASURED \
                 ADMISSION: the SAME weights run 13 TOPS at the wrong shape and 48.5 TOPS once the K \
                 dimension is split in two 2560 parts — the wrong form is not slower, it is FASTER \
                 garbage; the speed probe alone cannot certify a form. Distinct from A1 \
                 (ane-stage-parity-gate: whole-model gates blind to per-stage fp16 EXECUTION \
                 wrongness — found by stage taps) — THIS is quantized-FORM shape wrongness found by \
                 a direct host check on every new form; the two regimes compose (a form passes the \
                 host check AND the compiled artifact passes the stage-parity gate). Distinct from \
                 accelerator-backend-first-tile-acceptance-gate (kernel_opt gpu_154): THAT owns \
                 backend ADOPTION (first-real-input, per-machine verdict cache) — THIS owns form/shape \
                 admission INSIDE one adopted backend (every new shape/fusion/split is a new decision; \
                 the check is cheap and per-form, not a cached machine verdict). Regime: any \
                 quantized form admitted to serve on an accelerator whose lowering is shape-sensitive \
                 (INT8/FP8-class matmuls, fused pairs, K-splits, batch-width entries). ANTI-REGIME: \
                 forms already proven at the exact serving shape (re-checking a frozen form per call \
                 is dead weight — the gate runs at FORM ADMISSION, never per call); bit-exact \
                 integer paths with no tolerance question. {ANNOTATION}. Source: {ANEM} \
                 (research/v8_prefill/PREFILL_RESEARCH.md:302-303, :406-407; the probe at \
                 w8a8/a8_ffn_shape_probe.py). Batch 409 FACE (Plan 408 / Research 442 — PrismML-Eng/ \
                 llama.cpp @ d12ca13bb #428, the pq2_0m KV type's sub-commits, MIT): the law's \
                 attention-kernel instance — a lossy-codec landing caught by its reference CENSUS, \
                 never by a build. Three defects in one PR chain, none build-detectable: (a) the GPU \
                 V-dequant read only 2 of 4 two-bit codes per byte and broadcast each — verbatim \
                 'read only 2 of 4 two-bit codes per byte and broadcast each via __half2half2 / \
                 repeated shift, producing [c0,c0,c1,c1] instead of [c0,c1,c2,c3] — the missing c2,c3 \
                 inflated KV-cache KLD (1.6) vs the Vulkan reference (0.05)' — fixed by extracting \
                 all four codes explicitly, matching the .comp reference; (b) the K shmem-staging \
                 scale index hit the wrong field ('indexed the packed scale with a_offset + buf_ib/4 \
                 in the wrong field; index by a_offset + global_ib instead') plus dequant-formula \
                 comment drift (y = m + (q−1)·d vs the actual y = m + q·d — PQ2_0M uses q in {{0..3}} \
                 directly, unlike PQ2_0's (q−1)); (c) the CPU flash-attention vec_dot table lacked \
                 the type row entirely — 'stops dereferencing a NULL vec_dot (null pointer segfault \
                 at threadpool init)'. Only (a) had a runtime census to catch it (the KLD read); \
                 (b) was review-caught, (c) was a crash waiting for the first mixed-cache boot — the \
                 law's admission gate must run AT LANDING on a lossy codec (the reference census \
                 ships in the same commit), not after the first anomaly. FACE (Batch 445 / Plan 434 \
                 / Research 467 — computer-graphics-tools/ane @ 319b2cba, MIT, HEAD == pin — the \
                 T0b raiser: this rule's plan-time silent-wrong GATE across COMPOSITIONS): the \
                 graph builder refuses, with a reason naming what would be silently wrong, every \
                 composition the ANE compiler would ACCEPT but mishandle — a buffer output that \
                 feeds other operations (zero-copy broken mid-graph), single-use floor followed by \
                 scalar scaling, native attention with Float32 inputs and Float16 outputs (writes \
                 Float32 data), more than 7 written state variables (pack or split with \
                 compile_shared), Int32 outside scalar state/slice positions, and 16-bit integer \
                 outputs without ranking or an explicit 8-bit cast (passthrough can round large \
                 integers). The genus of THIS rule (admit on measured correctness) made PLAN-TIME: \
                 the refusal reason IS the evidence, checked at graph build before any compile — \
                 and the composition class complements the shape class (both are \
                 compiler-accepts-but-mishandles). Anchors: graph/graph.rs:245-360 (the eight \
                 UnsupportedComposition sites). Count-neutral."
            )),
        },
        // ── A1 (B− RE-READ, rule form landed) — whole-model gates are blind ──
        AneRule {
            rule_id: "ane-stage-parity-gate-cpu-vs-ane-same-model".to_string(),
            ane_concept: "whole-model gates (cosine, KL, end-to-end NLL) are BLIND to per-stage \
                          accelerator numerics bugs — tap the stages of the ANE program and compare \
                          CPU_ONLY vs CPU_AND_NE of the SAME compiled model, checking magnitudes and \
                          subnormal fractions, not only cosine"
                .to_string(),
            trigger: "an accelerator build whose end-to-end metrics look acceptable (fluent \
                      output, plausible NLL, whole-model cosine above threshold) while a per-stage \
                      numerical defect is suspected, or before trusting a new compiled artifact"
                .to_string(),
            buggy_code: r#"// The whole-model gate passes, so the build ships. Every DeltaNet
// layer is ~50% wrong at the tensor entering out_proj — invisible
// here: the model still generates fluent text and the trace NLL
// even IMPROVED (the copying artifact: memorized context reads well).
fn accept(build: &Build) -> bool {
    let out = build.generate(PROMPT);
    fluent(&out) && cosine(out_probs(build), ref_probs(build)) > 0.99
}

fn fluent(_t: &str) -> bool {
    true
}

fn out_probs(_b: &Build) -> Vec<f32> {
    Vec::new()
}

fn ref_probs(_b: &Build) -> Vec<f32> {
    Vec::new()
}

fn cosine(_a: Vec<f32>, _b: Vec<f32>) -> f32 {
    0.995
}

struct Build;
struct PROMPT;

impl Build {
    fn generate(_p: PROMPT) -> String {
        String::new()
    }
}"#
                .to_string(),
            fixed_code: r#"// FIXED: the stage-parity gate — same compiled artifact, both
// compute-unit postures, per-stage tensors compared with MAGNITUDE
// checks (subnormal fraction, near-zero absolute error), not only
// cosine. A stage that diverges on one unit refuses the build.
const MAX_SUBNORMAL_FRACTION: f64 = 0.01;
const MAX_STAGE_REL_ERR: f64 = 0.02;

struct StageTap {
    name: &'static str,
    cpu: Vec<f32>,
    ane: Vec<f32>,
}

fn stage_parity(build: &Build) -> Result<(), String> {
    for tap in taps(build) {
        // cosine alone hides a 51% relative error when directions agree
        let rel = rel_l2(&tap.cpu, &tap.ane);
        let subnormals = fraction_subnormal(&tap.ane);
        if rel > MAX_STAGE_REL_ERR || subnormals > MAX_SUBNORMAL_FRACTION {
            return Err(format!(
                "stage {}: rel {rel:.3}, subnormal share {subnormals:.2} — the ANE executes this stage wrong",
                tap.name
            ));
        }
    }
    Ok(())
}

fn taps(_b: &Build) -> Vec<StageTap> {
    Vec::new()
}

fn rel_l2(a: &[f32], b: &[f32]) -> f64 {
    0.0
}

fn fraction_subnormal(_v: &[f32]) -> f64 {
    0.0
}

struct Build;
impl Build {
    fn stages_cpu_only(&self) {}
}"#
                .to_string(),
            family: AneFamily::Validation,
            notes: Some(format!(
                "THE LAW, verbatim at the pin (ANE_DELTANET_NUMERICS.md): \"Neither bug is visible in \
                 cosine-similarity checks of the whole model (the model still generates fluent text), \
                 in the M3U KL runs (PyTorch), or in small test graphs (they run on the CPU). Look at \
                 per-stage tensors of the ANE program, compare CPU_ONLY vs CPU_AND_NE of the SAME \
                 compiled model, and check magnitudes (subnormal fraction) and near-zero activation \
                 accuracy.\" THE MEASURED PREMISE: two fp16 bugs left every DeltaNet layer ~50% wrong \
                 (51% rel-L2 at out_proj input) while end-to-end NLL looked BETTER (2.651 vs the \
                 honest 2.420 — the copying artifact); the per-stage method + the fixes (tanh-form \
                 silu, GDN_SQ=16/GDN_SV=64 prescale) took the stage error 51% -> 1.3% at no \
                 measurable cost (\"the extra elementwise ops disappear in the weight-bandwidth-bound \
                 chunk time\"). RE-READ PROVENANCE (the 09-30 verdict @ 117ded62): the per-stage-tap \
                 method and the fp16 numerics triple were named LANE INTEL for the laya lane there — \
                 what this entry adds is the RULE FORM (the detection-GRANULARITY law as a corpus \
                 gate); the ane corpus did not exist at that verdict. The gate is an \
                 admission/build-time discipline, never per-call. REGIME: any compiled accelerator \
                 artifact whose host reference can run the same graph (CPU_ONLY vs the accelerated \
                 posture of the SAME build); the subnormal-fraction check is the near-zero regime's \
                 detector where cosine cannot see scale loss. ANTI-REGIME: a backend with no \
                 dual-posture execution (nothing to compare — use A4's form-level host check); \
                 bit-exact paths. Distinct from ane-int8-matmul-shape-silent-wrong-gate (A4, this \
                 batch — quantized-FORM shape wrongness, direct host check per new form) and from \
                 accelerator-backend-first-tile-acceptance-gate (kernel_opt gpu_154 — backend \
                 adoption on the first REAL INPUT, per-machine cached verdict): THIS taps \
                 INTERMEDIATE stages of ONE adopted build to find where inside it the execution goes \
                 wrong; compose (adoption gate -> form gate -> stage gate, three granularities of the \
                 same validity law). KINSHIP: the \"check norms/magnitudes, not only cosines\" \
                 discipline is shared with the prescale rule's underflow-pole face (same batch). \
                 {ANNOTATION}. Source: {ANEM} (ANE_DELTANET_NUMERICS.md:46-48, :21, :130-134, :138). \
                 FACE (Batch 513 / Plan 486 / Research 514 — the REMEDIATION twin, count-neutral; \
                 {OMARCHY_ANE} — the blog's \"One bonus compiler bug\" section, the facts \
                 blog-only at the pin, disclosed): detection is this gate; the REMEDIATION is the \
                 narrow typed skip — a numerics-corrupt stage (the milc H18 compiler corrupted ONE \
                 output column in 2 of 41 layers: layer 14 column 233, layer 38 column 9) skips \
                 to the CPU cleanly, typed and per-layer (39 resident layers stayed on the \
                 accelerator with coherent output while the column bug was isolated) — never a \
                 blanket backend demotion, never a silent pass-through: the skip names the layer \
                 and column and keeps the rest resident. Compose: this gate finds the column; the \
                 face's skip keeps the model serving while the fix compiles."
            )),
        },
        // ── A8 (B−) — pipeline granularity: split across BLOCKS, not layers ──
        AneRule {
            rule_id: "ane-hybrid-pipeline-block-granularity-not-layer-interleave".to_string(),
            ane_concept: "a two-accelerator pipeline must split work at a granularity that keeps \
                          BOTH units busy — split within a layer and the second unit idles through \
                          the other's half; pipeline whole ops per unit across prompt BLOCKS instead"
                .to_string(),
            trigger: "a hybrid host partitioning model work between two accelerators (an ANE and \
                      a GPU) where the split puts part of one layer's work on each unit"
                .to_string(),
            buggy_code: r#"// The FFN's channels are split inside each layer: the ANE takes its
// share, then WAITS while the GPU runs the mixers and the remaining
// quarter — the ANE is busy about 42% of each block.
fn run_layer(x: &Tensor) -> Tensor {
    let ffn_ane = ane_ffn_channels(x, 0.76);
    let ffn_gpu = gpu_ffn_channels(x, 0.24);
    // both units serialize on the mixer
    gpu_mixers(add(ffn_ane, ffn_gpu))
}

fn ane_ffn_channels(_x: &Tensor, _share: f32) -> Tensor {
    Tensor::new()
}

fn gpu_ffn_channels(_x: &Tensor, _share: f32) -> Tensor {
    Tensor::new()
}

fn gpu_mixers(_x: Tensor) -> Tensor {
    Tensor::new()
}

fn add(_a: Tensor, _b: Tensor) -> Tensor {
    Tensor::new()
}

struct Tensor;

impl Tensor {
    fn new() -> Self {
        Tensor
    }
}"#
                .to_string(),
            fixed_code: r#"// FIXED: whole ops per unit, pipelined across prompt BLOCKS —
// the ANE runs block k's FFN while the GPU mixes block k-1's layer,
// so neither idles. A per-layer comparative-advantage table decides
// WHICH whole op goes where (ANE LUT FFN 23.2us vs GPU 36.3us per
// token-layer; mixers about equal).
fn run_prompt_blocks(blocks: &[Tensor]) -> Vec<Tensor> {
    blocks
        .iter()
        .enumerate()
        .map(|(k, blk)| {
            let ffn = ane_ffn_whole(blk); // 1.56x better on the ANE
            let prev_mixed = if k > 0 {
                gpu_mixers(&blocks[k - 1]) // overlap, not wait
            } else {
                Tensor::new()
            };
            add(ffn, prev_mixed)
        })
        .collect()
}

fn ane_ffn_whole(_x: &Tensor) -> Tensor {
    Tensor::new()
}

fn gpu_mixers(_x: &Tensor) -> Tensor {
    Tensor::new()
}

fn add(_a: Tensor, _b: Tensor) -> Tensor {
    Tensor::new()
}

struct Tensor;

impl Tensor {
    fn new() -> Self {
        Tensor
    }
}"#
                .to_string(),
            family: AneFamily::Placement,
            notes: Some(format!(
                "THE HEADLINE, verbatim at the pin (PREFILL_RESEARCH.md): splash's Neural Engine \
                 \"takes 76% of each FFN's channels inside each layer and waits while the GPU runs \
                 the mixers (busy about 42% of each 2,048-row chunk)\" — hybrid speedup 1.31-1.51x \
                 over the GPU-alone baseline — \"while V8 pipelines prompt blocks so both units stay \
                 busy\" (V8 adds 1.83/2.08/2.02/1.92/1.72/1.60x at 2K..95K vs splash's \
                 1.49/1.51/1.48/1.43/1.35/1.31 over the same baseline). THE ADMISSION RULE'S SHAPE: \
                 the per-layer comparative-advantage table — \"Per token per layer, the ANE LUT FFN \
                 costs 23.2 us against 36.3 on the GPU (1.56x better on the ANE), while the mixers \
                 cost about the same on both\" — WHOLE OP to the unit that wins it, then pipeline \
                 BLOCKS so the dependency chain crosses units once per layer, never mid-op. \
                 Source-own caveat carried: \"their shares are not isolated (no matched phase \
                 profiles or scheduling ablations yet, and the quantizations differ)\" — the \
                 mechanism attribution is their stated hypothesis beside the measured busy fractions, \
                 never a proven decomposition. REGIME: any dual-accelerator host partitioning one \
                 model's ops (ANE+GPU, NPU+GPU-class). ANTI-REGIME: single-accelerator hosts; ops \
                 with no cross-unit dependency chain (independent streams already overlap); units \
                 whose submission overhead exceeds the block compute (pipeline granularity BELOW the \
                 overhead floor re-introduces idle — A9's gap law is the floor). Distinct from \
                 liquidcodec R3/R4 (placement REPORTING + graph restructure for lowering) and from \
                 ane-split-calibration-fit-bandwidth-interference-term (rust_perf entries_74 — a \
                 WITHIN-op channel split calibrated per device; the coarse pipeline decision decides \
                 WHETHER such a within-layer split should exist at all). KINSHIP: the 09-30 record's \
                 hybrid addendum names the binding decision (\"split by LAYER TYPE, not layer range \
                 and not per-tensor\") — lane intel there, the rule lands here. {ANNOTATION}. FACE (Batch 443 / \
                 Plan 423 / Research 455 — trymirai/uzu `exp/ane` @ f1968388b7e64ba45df218083c3c603b45899084, MIT, \
                 tip == pin at the T0 clone — the SECOND STACK INSTANCE of this rule's block-granularity law, \
                 landing in Rust): uzu's paired prefill cuts the prompt into an EVEN number of near-equal \
                 chunks ('Chunks run through the layers in overlapped pairs of at most 2 * MAX_TOKENS tokens: \
                 the prompt is cut into an even number of near-equal chunks. A short prompt stays one chunk.' — \
                 ane/mod.rs pipelined_chunk_lengths doc, byte-verified) and the transformer walks step 0..=layer_count \
                 x chunk 0..2 — encode_until_mlp parks the chunk as MlpPending, the NEXT chunk's encode_before_mlp \
                 runs, then encode_from_mlp drains the pending (the layer-k/layer-k+1 overlap = the fixed_code shape \
                 verbatim in law), ONE command-buffer timeline with the admission harness-gated ('lengths.len() >= 2 \
                 && all > 0 && <= max_batch_size && sum == input.len()' + TooManyPrefillChunks(2) above it) and the \
                 even-chunk pairing license pinned by uzu's own unit test \
                 ('pipelined_chunks_are_even_bounded_and_cover_the_prompt' over 1..=9000) — the even count IS the \
                 pairing license: an odd tail leaves one chunk's next layer with no partner to hide under. \
                 Face-default held: the second instance rides here, never promoted. Source: \
                 {ANEM} (research/v8_prefill/PREFILL_RESEARCH.md:78-84, :164-168)."
            )),
        },
        // ── A9 (B−) — the per-call firmware gap: fewer, bigger predictions ──
        AneRule {
            rule_id: "ane-prediction-gap-fewer-bigger-calls".to_string(),
            ane_concept: "every accelerator evaluation carries a fixed firmware/driver gap no \
                          submission trick hides — the lever is FEWER, BIGGER calls: batch rows \
                          per call up to the measured per-row efficiency cliff, never past it"
                .to_string(),
            trigger: "a serving loop issuing many small accelerator calls whose profiler shows a \
                      fixed idle gap before every evaluation, hidden by neither event chaining nor \
                      any submission trick"
                .to_string(),
            buggy_code: r#"// One 64-row call per block: N blocks, N gaps. The host tries
// shared events and pre-submission to hide the gap; the gap stays
// (driver/firmware-side), and wider 128-row calls measured WORSE per
// token (19%), so the loop sits at the small-call floor.
fn run_blocks(x: &Tensor, n_blocks: usize) -> Vec<Tensor> {
    (0..n_blocks)
        .map(|b| {
            let ev = chain_event(last()); // the trick everyone tries — gap stays
            ane_ffn_64rows(x, b, ev)
        })
        .collect()
}

fn chain_event(_prev: Event) -> Event {
    Event
}

fn last() -> Event {
    Event
}

fn ane_ffn_64rows(_x: &Tensor, _b: usize, _ev: Event) -> Tensor {
    Tensor::new()
}

struct Tensor;
struct Event;

impl Tensor {
    fn new() -> Self {
        Tensor
    }
}"#
                .to_string(),
            fixed_code: r#"// FIXED: batch rows per call — one 128-row call per PAIR of
// 64-row blocks (two blocks' weights in one function), halving the
// gap count; the batch width stops at the measured per-row cliff
// (128-row calls stay 19% worse per token than 64-row ones).
fn run_blocks_paired(x: &Tensor, n_blocks: usize) -> Vec<Tensor> {
    (0..n_blocks)
        .step_by(2)
        .map(|b| {
            // two blocks in one call: one gap per pair, not per block
            ane_ffn_128rows_two_blocks(x, b)
        })
        .collect()
}

fn ane_ffn_128rows_two_blocks(_x: &Tensor, _b: usize) -> Tensor {
    // serves both blocks' rows; measured ~18% faster per call than two
    Tensor::new()
}

struct Tensor;

impl Tensor {
    fn new() -> Self {
        Tensor
    }
}"#
                .to_string(),
            family: AneFamily::Serving,
            notes: Some(format!(
                "THE LAW, verbatim at the pin: \"**Fewer, bigger ANE predictions.** Every evaluation \
                 has a fixed 0.11-0.23 ms gap that no submission trick hides.\" (PREFILL_RESEARCH.md \
                 lesson 1) — the Instruments evidence: \"a 0.23 ms idle gap before every ANE \
                 evaluation. It comes from the driver or firmware: private _ANEClient calls and Metal \
                 shared-event chaining (splash's method) show it too. Only fewer, bigger predictions \
                 help: `ffn2` entries run two 64-row blocks in one function, saving one gap per \
                 pair.\" THE CLIFF (the admission bound): \"128-row ANE calls stay 19% worse per token \
                 than 64-row ones\" — batch per call UP TO the measured per-row efficiency cliff, \
                 never past it; the chunked-FFN variant measured -18% per call at the same rows. \
                 RIDER (the submission-gap stall, the server findings): submitting the next \
                 accelerator call within ~2 ms of the previous one's return caused SPORADIC 300-700 \
                 ms stalls a few times per 100 cycles; a 3 ms host-side gap after each call \
                 eliminated them (greedy leaves ~1.5 ms of natural host work; sampled ~6 ms — the \
                 stall showed only in greedy runs): pacing beats zero-gap submission even though the \
                 fixed gap itself cannot be hidden. REGIME: any accelerator serving loop whose \
                 profiler shows a fixed per-call idle gap (ANE/CoreML-class firmware gaps; similar \
                 per-launch floors on queued NPU-class runtimes). ANTI-REGIME: gap-free runtimes \
                 (batch anyway for the usual reasons, not for this law); workloads whose batch width \
                 is latency-bound by the caller (batching past the caller's wait is a different \
                 trade). Distinct from entries_74's one-program-many-functions (the PROGRAM-count \
                 memory axis) — THIS owns the CALL-count latency axis; distinct from A8 (pipeline \
                 granularity — the units' overlap; A9 is the per-unit call shape under any pipeline). \
                 {ANNOTATION}. Source: {ANEM} (research/v8_prefill/PREFILL_RESEARCH.md:404-405, \
                 :179-187; the stall: COREAI_PORT_NOTES.md context-ladder section, the \
                 DRAFT_GAP_MS fix). FACE (Batch 399, the free-width face, count-neutral; \
                 ddalcu/mlx-serve @ 96311b26 docs/reference.md, MIT): a runtime whose rows up \
                 to its free width cost what a small batch does gives the batch width a FLOOR \
                 before any cliff tuning — \"a program object runs one call at a time, and up to \
                 64 rows cost what 8 do\": batch to the free width (64) first, THEN tune past \\
                 it against this rule's measured cliff. Compose: the free width is the cliff \
                 search's starting bound, never a replacement for the cliff measurement. FACE (Batch 443 / \
                 Plan 423 / Research 455 — trymirai/uzu `exp/ane` @ f1968388b7e64ba45df218083c3c603b45899084, \
                 MIT, tip == pin at the T0 clone — the PREFILL-SCALE instance of the fixed-cost floor): uzu's \
                 ANE admission carries the floor + the compiled-shape ceiling as named constants — '/// Smaller \
                 batches stay on the GPU (the ANE's fixed cost dominates), larger ones are not compiled for.' \
                 'const MIN_TOKENS: u32 = 256;' 'const MAX_TOKENS: u32 = *TOKENS.end();' (ane/mod.rs, \
                 byte-verified) — the basis gate reads 'batch_dim >= MIN_TOKENS && self.layer.accepts(batch_dim)' \
                 (ane/program.rs input_basis) and the typed refusal names the same floor ('if batch_dim < \
                 MIN_TOKENS || !self.layer.accepts(batch_dim) {{ return Err(MlpEncodeError::InputBasisUnavailable); }}'). \
                 The floor axis is THIS rule's fewer-bigger-calls law at the prefill grain: below 256 rows the \
                 fixed engine cost dominates so the GPU keeps the batch; past the TOKENS ceiling the program was \
                 never compiled so the shape refuses rather than recompiling per width (MAX_TOKENS's VALUE lives \
                 in the ane dep — cited as such, unread value). Face-default held: the prefill-scale floor rides \
                 here, never a second owner. FACE (Batch 449 / Plan 436 / Research 469 — \
                 123-code/Apple-Neural-Engine @ 57c9eb1e, NO LICENSE — transcription-only; the \
                 blog's Power section): the rail turns OFF when idle and wakes COLD — the first \
                 call after ~5 s of idle costs ~260 ms, the SECOND cost term in this same \
                 fewer-bigger-calls decision beside the 0.11-0.23 ms per-call gap; a keep-alive \
                 decision must price the cold wake against idle rails-off, not only the per-call \
                 gap (kernel_opt B376's DEC_KA_HOLD_MS face is the GPU-side positive form of \
                 the same hold-warm lever). Compose, never a second owner. FACE (plan-376 \
                 hardening — riir-infer bench 1220 P0.2 postures, our ASR encoder): the \
                 per-call cost is FLAT across batch tiers at this shape (Posture A held: pair p50 \
                 0.4095 ms = 1.215x the model's own runtime_ms 0.3371) and the published \
                 working-set COLLAPSE (small tiers 3x+ excess per row) never appeared — excess \
                 0.78x/0.92x/1.03x/1.22x at b1/b28/b56/b112, b112 = 1.8x b1 for 112x the frames \
                 (dispatch amortization) — so a published tier-collapse shape is a \
                 batching/amortization artifact until measured on THIS graph: the cliff search \
                 this rule mandates is per-graph, and on a flat shape the answer is simply \
                 \"batch as wide as the caller allows\" (per-row efficiency monotone across the \
                 measured tiers). FACE (Batch 513 / Plan 486 / Research 514 — the H18/Linux \
                 doorbell corroboration + the dispatch-overhead magnitude, count-neutral; \
                 {OMARCHY_ANE} — the blog, live-fetched, the numbers self-reported on one M6 box, \
                 provenance never bars): a NEW generation confirms the floor axis — the H18 \
                 firmware per-PROCEDURE_CALL doorbell floor is ~300 us (this rule's macOS-class \
                 gap was 0.11–0.23 ms — same class), and the same lever wins the same way: tile \
                 widening to 1024 + S=8 batch rows cut a layer from 48 calls to 6 (and the fused \
                 4-call stack, dual-engine-ktile-stack-host-half-join, to 4). THE MAGNITUDE ROW \
                 (the honest batch-1 disclosure, the D2 note folded): with tile compute at only \
                 ~32 us/call, 4 ioctls/layer at ~0.2 ms syscall+DMA round-trip each cost ~0.9 \
                 ms/layer against 0.15 ms/layer for the host's IQ2_XS shared-expert math — ~96% \
                 of batch-1 Dual-ANE decode time is Linux ioctl/DMA dispatch overhead, not \
                 accelerator compute; and the async CPU+ANE overlap WORKED as wired (submit-to-join \
                 0.4–3.4 ms, join wait 0.0–0.5 ms) yet decode did not move (14 vs 25 host-only \
                 tok/s) — the overlap succeeded and the bottleneck MOVED; reading a stall-free \
                 overlap as a win without re-reading the bottleneck is the measured-negative class. \
                 Next levers per the source: batched/chained kernel-side submission collapsing the \
                 per-layer ioctls into one trip. FACE (Batch 530 / Plan 539 / Research 539 — the \
                 LEVER DISCRIMINATION row, D9; {OMARCHY_ANE} at the re-pin 8d5850662; the receipts \
                 wave — the magnitudes live HERE per the D2/D9 ownership split): the H18 amortization \
                 lever is **ROW-BATCHING, not launch amortization** — \"The measured H18 amortization \
                 lever is **row-batching**, not launch\" (receipts/2026-12-12-w82-ane-wavefront-verify/ \
                 README.md:146): serial vs callm burst at N=4/8/12/16 = 0.82x/0.93x/0.96x/0.97x — \
                 the burst NEVER wins, converging to parity (the model's premise was wrong on H18: \
                 the serial ack path ALREADY overlaps the next submit with in-flight execution — each \
                 ~350 us matvec covers the next submit); row-batching amortizes EXECUTION through \
                 the single ~350 us firmware-ack window, not submission: batch-K decode verify 7.19x/ \
                 10.55x/13.86x at K=4/6/8 (5018.1 us serial vs 362.1 us batched at K=8, bit-exact real \
                 outputs, l00-gate0-h18g-fixed3). The dual-engine wavefront arm was FALSIFIED on the \
                 pre-fix driver (w82): idle near-parity (747 us vs ~682 us serial cost) COLLAPSING to \
                 21.5 ms under any concurrent CPU load (~29x the 341 us single-engine arm) — the \
                 host-poll-bound finish drain starves; after the w7S patched callm build + the driver \
                 fix, the SAME arm measured 2.139x (receipts/2026-12-15-w7r-m6-h18g-wavefront/) — the \
                 falsification was the DRIVER's finish path, not the mechanism. SUBMIT_BATCH fixed \
                 tax (the D6 crossover face, same batch, #756): ~40-90 us/submit across 0.041-1.187 ms \
                 programs (T6001 M1 Max) — a fixed per-submit tax, never amortized away by count; and \
                 on identical submits SUBMIT_BATCH moved only ~0.5-1.8% — \"the win is overlap, not \
                 syscall count\" (w7s-pipelined-dispatch). THE ATTRIBUTION DISCIPLINE behind this row \
                 (the D2 half, carried as the general FACE on rust_perf \
                 instrumented-attribution-not-production-times): the batcher's burst measured parity \
                 (1.037x) while the ENGINE-PARALLELISM axis — same 32-program work serial on eng0 as \
                 the control — owned the win; isolate the parallelism axis before attributing a \
                 batched-submission win to the batcher (no magnitudes there by the split). FACE \
                 (Batch 598 / Plan 592 / Research 598 — the VISION CHUNK-CHAIN face, count-neutral; \
                 {ANEM_Q4} research/qwen4/ios_qwen4_verify/AnemllForge/Qwen4VisionEncoder.swift): the \
                 fewer-bigger-calls law at the vision grain — the Resident Fast Path 'preload/cache \
                 all 3 InferenceFunctions + reusable buffers and chain all 3 chunks onto one \
                 ComputeStream with a single GPU/ANE sync!' (Qwen4VisionEncoder.swift:905-906, \
                 byte-verified): the three chunk encodes ride CACHED compiled functions (compiled \
                 once per bucket, never per image), REUSABLE per-bucket MTLBuffers \
                 (getOrAllocBucketBuffers — no per-call allocation), and ONE shared ComputeStream \
                 so the chunk chain pays ONE GPU/ANE sync instead of three. Compose: row-batching \
                 amortizes the gap per CALL; chunk chaining amortizes the SYNC per GROUP of calls — \
                 both are fewer-bigger shapes, neither replaces the other; the single stream also \
                 keeps the chunk hand-offs on the one-caller-per-function law (the \
                 concurrent-corruption owner's serialize posture). FACE \
                 default held: the lever row rides here, never a second owner.")),
        },
        // ── A10 (B) — concurrent same-function calls corrupt silently ──────
        AneRule {
            rule_id: "ane-concurrent-same-function-silent-corruption".to_string(),
            ane_concept: "one compiled accelerator function serves ONE call stream — two threads \
                          calling the SAME function concurrently, even with separate bindings, \
                          corrupt outputs at random with no error; serialize per function handle"
                .to_string(),
            trigger: "a multi-threaded host sharing one compiled accelerator function across \
                      worker threads, each thread holding its own binding/output arrays"
                .to_string(),
            buggy_code: r#"// Each worker has its OWN binding (separate output arrays, separate
// input staging), but they share the compiled function — the runtime's
// internal state is per-function, not per-binding. Outputs corrupt at
// random: KL spikes 0.6 to 4.0, no error, wrong answers ship.
fn serve_workers(program: Program, workers: usize) {
    let function = compile(program)?;
    let handles: Vec<JoinHandle<()>> = (0..workers)
        .map(|_| {
            let f = function.clone_binding(); // the SAME function underneath
            spawn_worker(move || loop {
                let out = f.evaluate(next_input()); // concurrent = corrupted
                publish(out);
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
}

fn compile(p: Program) -> Result<Function, Error> {
    let _ = p;
    Ok(Function)
}

fn next_input() -> Input {
    Input
}

fn publish(_o: Vec<f32>) {}

struct Program;
struct Input;
struct Function;
struct Error;
struct JoinHandle<T>(T);

impl JoinHandle<()> {
    fn join(self) -> Result<(), Box<dyn std::any::Any>> {
        Ok(())
    }
}

fn spawn_worker<F>(_f: F) -> JoinHandle<()>
where
    F: FnOnce(),
{
    JoinHandle(())
}

impl Function {
    fn clone_binding(&self) -> Self {
        Function
    }

    fn evaluate(&self, _i: Input) -> Vec<f32> {
        Vec::new()
    }
}"#
                .to_string(),
            fixed_code: r#"// FIXED: ONE call thread owns every evaluate on this function
// (the pair design: one ANE thread per two units); workers stage
// inputs and ship them over a channel — the runtime's per-function
// state is never entered from two threads at once.
fn serve_workers_serialized(program: Program, workers: usize) {
    let function = compile(program)?;
    let (tx, rx) = mpsc::channel::<Input>();
    let caller = spawn_worker(move || {
        for input in rx {
            publish(function.evaluate(input)); // serialized: no corruption
        }
    });
    for _ in 0..workers {
        let tx = tx.clone();
        spawn_worker(move || loop {
            tx.send(next_input()).unwrap(); // workers stage, never call
        });
    }
    drop(tx);
    caller.join().unwrap();
}

fn compile(p: Program) -> Result<Function, Error> {
    let _ = p;
    Ok(Function)
}

fn next_input() -> Input {
    Input
}

fn publish(_o: Vec<f32>) {}

struct Program;
struct Input;
struct Function;
struct Error;

impl Function {
    fn evaluate(&self, _i: Input) -> Vec<f32> {
        Vec::new()
    }
}"#
                .to_string(),
            family: AneFamily::Concurrency,
            notes: Some(format!(
                "THE LAW, verbatim at the pin: \"**one ANE thread per pair**: two threads calling the \
                 same Core AI function concurrently (different bindings) corrupt outputs at random \
                 (KL spikes 0.6 to 4).\" / lesson 2: \"**Never call the same Core AI function from two \
                 threads at once**, even with different bindings.\" (PREFILL_RESEARCH.md:176-177, \
                 :405-406). THE SHAPE OF THE HAZARD: the corruption is UNDETECTABLE at the call site \
                 — outputs come back well-formed; the damage is statistical (KL spikes 0.6-4.0 over \
                 a healthy ~0.0-0.02), so no check-on-return catches it — the rule is the GUARD, not \
                 a check. The measured fix IS the pair design: one dedicated call thread per \
                 function (their V8 runs one ANE thread per two GPU calls). Distinct from the sec \
                 FFI family (arc-refcount-across-raw-boundary owns custody across the raw boundary; \
                 ffi-callback-invoke-outside-lock owns cross-FFI DEADLOCK) — THIS owns silent DATA \
                 corruption inside ONE framework's runtime across same-process threads, no FFI \
                 boundary needed. Regime: any compiled accelerator function whose runtime documents \
                 (or measures) single-caller semantics — CoreML MLModel's documented thread-safety \
                 exception, Core AI functions (measured here), vendor NPU contexts. ANTI-REGIME: \
                 runtimes that DOCUMENT thread-safe evaluate on independent sessions (verify against \
                 the vendor doc, never assume either way); single-threaded hosts. {ANNOTATION}. \
                 Source: {ANEM} (research/v8_prefill/PREFILL_RESEARCH.md:176-177, :405-406; the pair \
                 mode at :175-179). FACE (Batch 598 / Plan 592 / Research 598 — the VISION \
                 CHUNK-CHAIN face, count-neutral; {ANEM_Q4} Qwen4VisionEncoder.swift + \
                 HybridEngine.swift): the RECOVERY/LIFECYCLE instance of this rule's neighborhood \
                 — when a chunk's load fails, recovery is SURGICAL: \
                 `try? AIModelCache.default.deleteEntries(for: url)` purges ONLY that chunk's cache \
                 entry and recompiles it (Qwen4VisionEncoder.swift:265, :780 — the \
                 'PURGE_AND_RECOMPILE chunk<i>:<fn>' arm), and the purge is DELAYED behind \
                 multi-step backoff retries (250/600/1200 ms) 'so transient coreaid/aned settle \
                 delays never wipe healthy caches' (HybridEngine.swift:1424-1426, byte-verified); \
                 the mid-stream law is explicit: 'Never call deleteAll() mid-stream (that wipes \
                 other valid chunks and wedges ANECompilerService)' (HybridEngine.swift:2602) — a \
                 whole-cache wipe mid-stream is the mass-loss twin of this rule's concurrent-call \
                 corruption (other chunks' VALID entries die with the wipe, and the compiler \
                 service itself wedges). The compile path is SERIALIZED (the chunk-serial \
                 precompileBundles loop, one chunk at a time with cancellation checks), so the \
                 compile stream never runs the concurrent class this rule guards. Compose: this \
                 rule serializes the CALL stream per function; the face serializes the COMPILE \
                 stream and scopes every purge to the failing entry — neither covers the other's \
                 axis. FACE default held: the recovery row rides here, never a second owner."
            )),
        },
        // ── A6 (B−) — the runtime-owned output-pool leak: budget the unfixable ─
        AneRule {
            rule_id: "ane-host-output-pool-unbounded-call-bound".to_string(),
            ane_concept: "a runtime that allocates fresh output buffers per call and never recycles \
                          them grows until it aborts — when the leak is RUNTIME-OWNED (no caller \
                          API to supply outputs), the host must bound call counts, watch the \
                          resource, and budget the recycle, never assume the loop can run forever"
                .to_string(),
            trigger: "a long-running accelerator inference loop whose per-call time climbs and \
                      whose wired/resident memory grows linearly with call count on a runtime that \
                      offers no output-buffer reuse API"
                .to_string(),
            buggy_code: r#"// The decode loop calls the chunk function forever; every call
// allocates 12 fresh output arrays the runtime pools and never frees.
// Per-call time 8.7 -> 12.9 ms, wired memory +0.5 GB per 600 calls,
// abort at ~850 calls (NDArray+Pool: Failed to allocate storage).
// gc.collect() every call changes nothing: not Python object lifetime.
fn decode_loop(chunk: &Chunk, tokens: usize) -> Vec<Token> {
    let mut out = Vec::new();
    for _ in 0..tokens {
        let outputs = chunk.call(next_state()); // fresh NDArrays every call
        out.push(read_token(&outputs));
    }
    out
}

fn read_token(_o: &[Buffer]) -> Token {
    Token
}

fn next_state() -> State {
    State
}

struct Chunk;
struct State;
struct Token;
struct Buffer;

impl Chunk {
    fn call(&self, _s: State) -> Vec<Buffer> {
        Vec::new()
    }
}"#
                .to_string(),
            fixed_code: r#"// FIXED: the leak is inside the runtime — budget it. Bound the
// call count per process epoch, watch wired memory against the
// budget, recycle (reload the program) at the bound, and treat the
// reload cost as part of the serving math (their reload: 60-80 s).
const CALL_BUDGET: usize = 600;
const WIRED_BUDGET_BYTES: usize = 512 * 1024 * 1024;

fn decode_loop_bounded(chunk: &Chunk, tokens: usize, mut wired: usize) -> Vec<Token> {
    let mut out = Vec::new();
    let mut calls = 0;
    for _ in 0..tokens {
        if calls >= CALL_BUDGET || wired >= WIRED_BUDGET_BYTES {
            // the runtime-owned leak: recycle BEFORE the abort, not after
            chunk.reload(); // the budgeted recycle (60-80 s, priced into the lane)
            calls = 0;
            wired = 0;
        }
        let outputs = chunk.call(next_state());
        wired += outputs_wired_delta(&outputs);
        out.push(read_token(&outputs));
        calls += 1;
    }
    out
}

fn outputs_wired_delta(_o: &[Buffer]) -> usize {
    0
}

fn read_token(_o: &[Buffer]) -> Token {
    Token
}

fn next_state() -> State {
    State
}

struct Chunk;
struct State;
struct Token;
struct Buffer;

impl Chunk {
    fn call(&self, _s: State) -> Vec<Buffer> {
        Vec::new()
    }

    fn reload(&self) {}
}"#
                .to_string(),
            family: AneFamily::Lifecycle,
            notes: Some(format!(
                "THE LAW, verbatim at the pin (FEEDBACK_ANE_MULTIFUNCTION_MEMORY.md + \
                 COREAI_PORT_NOTES.md): \"every call allocates new output NDArrays (12 per chunk \
                 call for our model), the runtime's output pool keeps growing (per-chunk call time \
                 8.7 -> 12.9 ms, wired memory +0.5 GB over 600 calls), and after ~850 function calls \
                 the process aborts\" (NDArray+Pool.swift:77 Fatal error) — \"No API to supply output \
                 buffers (Core ML has `outputBackings`)\"; gc every call with a frozen heap changes \
                 nothing; the source's candidate fix names the direction (DeltaNet states as \
                 runtime state buffers updated in place, \"whole-buffer writes, not scatter\", so a \
                 chunk returns only the small outputs — test it stays on the ANE) and otherwise \
                 \"report to Apple\". THE RULE: when the leak is runtime-owned, the HOST carries the \
                 lifecycle budget — bound calls per epoch, watch the resource (wired memory read \
                 cheaply via host_statistics64 wire_count, or the runtime's own per-call-time \
                 climb: 8.7 -> 12.9 ms is itself the gauge), recycle at the budget BEFORE the \
                 abort, price the recycle (reload 60-80 s even warm) into the serving math. A \
                 decoder calling many programs per token (theirs: 17/token) cannot run at all \
                 without the budget. DISTINCT-FROM: `untrusted-keyed-state-unbounded` (sec) owns \
                 peer-keyed table growth (attacker-keyed cardinality) — THIS owns a fixed-call-count \
                 runtime leak with no adversary; `capacity-gated-exact-undo-loud-degrade` (entries_82) \
                 owns undo budget admission — adjacent budget discipline, different axis; \
                 `derived-cache-throwaway-version-reset-recovery` (entries_75) owns \
                 discard-and-recover on a disposable cache — the recycle-at-budget shape is that \
                 law's resource twin, adjudicated compose. Regime: any long-running accelerator \
                 serving loop on a runtime that allocates per call. ANTI-REGIME: runtimes with \
                 output-buffer reuse (supply the buffers — the leak does not exist); workloads whose \
                 total call count is naturally bounded below the budget. {ANNOTATION}. Sources: \
                 {ANEM} (FEEDBACK_ANE_MULTIFUNCTION_MEMORY.md §2; COREAI_PORT_NOTES.md the \
                 output-pool blocker + the state-buffer candidate). FACE (Batch 445 / Plan 434 / \
                 Research 467 — computer-graphics-tools/ane @ 319b2cba, MIT, HEAD == pin at the T0 \
                 re-clone — the REUSE POLE of this law, the constructive answer to this rule's \
                 anti-regime): when the caller CAN bind outputs, binding a STABLE set keyed by \
                 (model, surface-ID-tuple) makes the native request mapped ONCE and returned from \
                 the LRU (cap 64, move-to-back, unmap-on-Drop) — mapping is the expensive step; \
                 results return on the caller's own surfaces with identity asserted; concurrent \
                 in-flight on one binding set rides the idle-rotation pool (reuse idle, grow on \
                 demand — one in-flight per request). The anti-regime of THIS rule ('supply the \
                 buffers — the leak does not exist') is this face's design: stable bindings + the \
                 request cache are HOW the supply works, and the pool rule stays the host-side \
                 budget for runtimes where the caller cannot bind. Anchors: executable.rs:120-121, \
                 167-174; request_cache.rs:13,21-24; request.rs:74,193-196; \
                 tests/anec_execution.rs:237-241; bound_execution.rs:40-48. Count-neutral."
            )),
        },
        // ── A7 (C+) — gate size/complexity + version at BUILD time: the panic ─
        AneRule {
            rule_id: "ane-package-size-build-gate-before-kernel-panic".to_string(),
            ane_concept: "a failure class the process cannot catch (a kernel panic in the \
                          accelerator driver, a segfault on a package-version mismatch) must be \
                          gated BEFORE it fires — size/complexity gates at build time and an \
                          explicit version check before load, never a runtime try"
                .to_string(),
            trigger: "an accelerator package build whose size/complexity is growing past a \
                      measured-stable envelope, or a package load where the producer's format \
                      version may exceed what the runtime reads"
                .to_string(),
            buggy_code: r#"// The build ships whatever size it lands at; the load path assumes
// a version mismatch would fail with a version error. Past the
// measured-stable envelope the driver panics THE KERNEL (uncatchable
// from user space); a format mismatch segfaults instead of erroring.
fn load(path: &str) -> Model {
    // no size gate, no version check — trust the runtime
    load_unchecked(path)
}

fn build(spec: &Spec) -> Package {
    compile_all_layers(spec) // 12 layers, 1.67 GB — nobody checks
}

fn compile_all_layers(_s: &Spec) -> Package {
    Package
}

fn load_unchecked(_p: &str) -> Model {
    Model
}

struct Spec;
struct Package;
struct Model;

impl Package {
    fn layers(&self) -> usize {
        12
    }
}"#
                .to_string(),
            fixed_code: r#"// FIXED: the envelope is a measured build gate — stay inside the
// measured-stable size/layer budget (their data: 4-layer/0.52-0.72 GB
// stable for thousands of calls; 8-layer/1.1 GB panics the kernel,
// reproduced on a fresh boot), and the producer's format version is
// checked against the runtime's known-good range BEFORE load, with a
// typed refusal naming both versions.
const MAX_LAYERS: usize = 4;
const MAX_PACKAGE_BYTES: usize = 800 * 1024 * 1024; // inside 0.52-0.72 GB stable
const KNOWN_GOOD_FORMAT: u32 = 7;

fn build(spec: &Spec) -> Result<Package, BuildRefusal> {
    let pkg = compile_all_layers(spec);
    if pkg.layers() > MAX_LAYERS || pkg.size_bytes() > MAX_PACKAGE_BYTES {
        return Err(BuildRefusal::OverStableEnvelope {
            layers: pkg.layers(),
            bytes: pkg.size_bytes(),
            note: "past the measured-stable envelope the driver panics the kernel — split the package",
        });
    }
    Ok(pkg)
}

fn load(pkg: &Package, format_version: u32) -> Result<Model, LoadRefusal> {
    if format_version > KNOWN_GOOD_FORMAT {
        // the runtime segfaults on newer formats — refuse typed instead
        return Err(LoadRefusal::FormatTooNew {
            got: format_version,
            known_good: KNOWN_GOOD_FORMAT,
        });
    }
    Ok(load_checked(pkg))
}

fn load_checked(_p: &Package) -> Model {
    Model
}

struct Spec;
struct Package;
struct Model;

enum BuildRefusal {
    OverStableEnvelope { layers: usize, bytes: usize, note: &'static str },
}

enum LoadRefusal {
    FormatTooNew { got: u32, known_good: u32 },
}

impl Package {
    fn layers(&self) -> usize {
        4
    }

    fn size_bytes(&self) -> usize {
        700 * 1024 * 1024
    }
}"#
                .to_string(),
            family: AneFamily::Lifecycle,
            notes: Some(format!(
                "THE MEASURED CLASS, at the pin (FEEDBACK_ANE_MULTIFUNCTION_MEMORY.md §4): a \
                 12-layer 1.67 GB Core AI chunk failed every call with a typed runtime error \
                 (MPSGraphDelegateError, reproducible); loading an 8-layer 1.1 GB chunk PANICKED THE \
                 KERNEL — \"panic(cpu 7 ...): Break 0x0800 instruction exception from kernel. Panic \
                 (by design)\", panicked task `aned`, backtrace in the ANE driver, reproduced on a \
                 freshly booted machine; 4-layer chunks (0.52-0.72 GB) of the same model ran \
                 thousands of calls stable; a watchdog reset hit during large-context compiles; and \
                 a package-format version mismatch \"the load segfaults the process instead of \
                 failing with a version error\" (writer emits 7.1.2, runtime reads up to 7.0.80). \
                 THE LAW: a failure the process cannot catch (kernel panic, segfault) can only be \
                 PREVENTED upstream — gate package size/complexity at BUILD time against a \
                 measured-stable envelope (split past it), and version-check before load with a \
                 typed refusal; a runtime `try` around the load is worthless against this class. \
                 Grade C+ honesty: the envelope numbers are one machine/OS generation's measurements \
                 (M6, macOS 27) — re-measure the envelope per target; the RULE (gate before the \
                 uncatchable) is the transferable part. DISTINCT-FROM: \
                 batch-load-admission-sized-from-files-refuses-past-the-hard-budget (B274) owns \
                 WORK admission at a budget — THIS owns artifact admission against an UNCACTCHABLE \
                 failure class (the refusal protects the host, not a budget); \
                 ane-host-output-pool-unbounded-call-bound (this batch) owns the runtime's OWN leak \
                 at serve time — THIS the build/load-time gate. Regime: accelerator package \
                 producers and load paths (Core ML / Core AI / vendor NPU containers). ANTI-REGIME: \
                 failures with typed runtime errors (handle them at load, no gate needed); packages \
                 far inside any measured envelope with a pinned format range. {ANNOTATION}. Source: \
                 {ANEM} (FEEDBACK_ANE_MULTIFUNCTION_MEMORY.md §4)."
            )),
        },

        // ── Batch 399 wave (Research 432 §Queue slice 2 — the mlx-serve ANE seed) ──
        // ── M1 (B+ LEAD) — the fp16 range scale folds into the LINEAR operand ───
        AneRule {
            rule_id: "ane-fp16-range-scale-folds-into-linear-operand".to_string(),
            ane_concept: "a split/seam accelerator graph is fp16 end to end, so a partial-sum \
                          range guard must SCALE — and the fold lands on the LINEAR operand of \
                          the fused product (multiplied back on read), never on the operand \
                          sitting under a nonlinearity and never on the output alone"
                .to_string(),
            trigger: "an accelerator (ANE/CoreML-class) offload seam whose fused product \
                      (silu(gate)*up-class) feeds a reduction whose partial sums can peak far \
                      past the fp16 max — the seam plans its weight copies and its parity probe"
                .to_string(),
            buggy_code: r#"// Split MLP offload: ANE holds gate/up channels + the down conv, GPU
// the complement; partials ADD at the seam. No range scale anywhere:
// the graph computes fp16 throughout, and the down-conv partial sum
// peaks at ~1.7M on real latents while fp16 maxes at 65_504 —
// saturation to INF from block 36, then NaN; the video renders BLACK.
// The parity probe misses it: per-block cos reads 0.99999 on probe
// inputs that never reach the saturating amplitude.
fn split_mlp_offload(gate: &[f16], up: &[f16], down_w: &[f16]) -> Vec<f16> {
    let act: Vec<f16> = gate.iter().zip(up).map(|(g, u)| g * u).collect();
    let mut out = vec![0f16; act.len()];
    for (o, a) in out.iter_mut().zip(&act) {
        *o = dot_f16(down_w, a); // partial peaks ~1.7M > 65_504: INF, NaN
    }
    debug_assert!(cos_ratio(&out, gpu_reference()).abs() > 0.99); // probe-blind
    out
}

fn dot_f16(_w: &[f16], _a: &f16) -> f16 {
    f16::ZERO
}

fn cos_ratio(_a: &[f16], _b: &[f16]) -> f16 {
    f16::ONE
}

fn gpu_reference() -> Vec<f16> {
    Vec::new()
}"#
                .to_string(),
            fixed_code: r#"// FIXED: the range scale rides the LINEAR operand's weight copy
// AT BUILD TIME — `up` is linear into silu(gate)*up, so folding 1/256
// there scales the whole product exactly (a power of two is exact in
// fp16: no mantissa change, only the exponent), and the read-back
// multiplies it out. Scaling `gate` is WRONG (it sits under the
// nonlinearity — the product stops being the scaled one); scaling the
// down-conv output alone is WRONG (the partial already saturated).
const OUT_PLANE_SCALE_LOG2: i32 = -8; // 2^-8 = 1/256, folded into `up`

fn build_up_copy(up_host: &[f16]) -> Vec<f16> {
    let s = f16::from(2u8).powi(OUT_PLANE_SCALE_LOG2);
    up_host.iter().map(|u| *u * s).collect() // build-time, once per weight
}

fn split_mlp_offload_scaled(
    gate: &[f16],
    up_copy: &[f16], // the scaled copy
    down_w: &[f16],
) -> Vec<f16> {
    let act: Vec<f16> = gate.iter().zip(up_copy).map(|(g, u)| g * u).collect();
    let mut out = vec![0f16; act.len()];
    for (o, a) in out.iter_mut().zip(&act) {
        *o = dot_f16(down_w, a); // partial now peaks ~1.7M/256 < 65_504
    }
    let back = f16::from(2u8).powi(-OUT_PLANE_SCALE_LOG2);
    out.iter().map(|v| *v * back).collect() // multiply back ON READ
}

/// The probe discipline: range headroom is invisible to cos on probe
/// inputs — the parity gate runs amplitude probes PAST the real peak.
fn parity_with_amplitude_probes(out: &[f16], reference: &[f16]) -> bool {
    cos_ratio(out, reference) > f16::from_f32(0.99)
        && amplitude_probe(out, reference, 16.0) // 16x the real amplitude
}

fn amplitude_probe(_out: &[f16], _reference: &[f16], _factor: f32) -> bool {
    true
}"#
                .to_string(),
            family: AneFamily::Numerics,
            notes: Some(format!(
                "THE MEASURED CLASS: the ANE MLP offload on H3 gave 1.24x and an all-zero video; \
                 the program computes in fp16 and H3's fc2 partial peaks at ~1.7M (fp16 max \
                 65_504): INF, then NaN; per-block parity read cos 0.99999 on probes that never \
                 reached the saturating amplitude; Krea had been silently losing precision (cos \
                 vs GPU 0.996 → 0.9993 after the fix). \"A correct-looking image is not evidence \
                 of range headroom.\" THE LAW, verbatim: \"The ANE graph is fp16 END TO END, so a \
                 partial-sum seam must SCALE — folded into the `up` copy at build time, \
                 multiplied back on read — exact: per-row int8 puts it in the row scale, and `up` \
                 is linear into silu(gate)*up. Scaling `gate`, under a nonlinearity, or fc2 alone \
                 is wrong.\" OPERAND-PLACEMENT is the decision content: the fold's operand must be \
                 LINEAR INTO THE PRODUCT (the fused output scales exactly); the nonlinearity-side \
                 operand and the output alone both break the scaling identity. KINSHIPS (all \
                 adjudicated, merge refused): \
                 ane-fp16-norm-pow2-prescale-overflow (this corpus) owns the OVERFLOW pole on \
                 NORM STATISTICS (x² of a residual stream) with a scale-invariant output and NO \
                 read-back — THIS owns the partial-sum/product pole with a read-back multiply; \
                 constant-scale-folded-into-upload-copy (kernel gpu_04, B242) folds a LoRA \
                 alpha/rank scale into the upload copy for DISPATCH ELIMINATION (perf motive, \
                 no range constraint) — THIS folds for RANGE (the numerics motive) and adds the \
                 placement law the perf fold never needed; \
                 fp16-subnormal-product-power-of-two-rescale + hi-lo-split-pow2-prescale (rust_perf, \
                 B352) own the UNDERFLOW pole on GEMM operands — THIS the overflow pole at a \
                 partial-sum seam; masked-in-place-field-prescale-other-operand (kernel gpu_98) \
                 cancels a PER-PASS BIT OFFSET through the other operand — a bit-alignment axis, \
                 not a range axis. Regime: fp16 end-to-end accelerator graphs with fused \
                 nonlinearity products feeding reductions (ANE/CoreML-class; never needed on \
                 f32 hosts). ANTI-REGIME: the scale factor not a power of two in fp16 (mantissa \
                 rounds — the exactness claim dies); a graph whose fused operand is NOT linear \
                 into the read product (place the scale on the true linear input or widen the \
                 accumulator instead). {ANNOTATION}. Sources: {MLXS} (ANE prefill rules, the \
                 OUT_PLANE_SCALE bullet); the incident: {MLXSM} (\"The ANE seam is fp16 end to \
                 end, and H3's DiT rendered black\"); the probe discipline (16x amplitude probes): \
                 {MLXSG} (\"What the ANE build taught\")."
            )),
        },

        // ── M2 (B+) — the load bill is the runtime COPY's shape, not the shard ──
        AneRule {
            rule_id: "ane-load-bills-runtime-copy-shape-not-shard-bytes".to_string(),
            ane_concept: "an accelerator load-admission gate bills the engine's RUNTIME footprint \
                          — the transformed weight copy (a sub-byte pack's int8 copy GROWS), each \
                          slot's KV at the top context, and the build-time transient peak — never \
                          the on-disk shard bytes, which under-admit and swap inside a ranked \
                          request with nothing logged"
                .to_string(),
            trigger: "an accelerator model-load gate (or a media-offload build gate) sizing \
                      admission from the pack/shard bytes on disk, while the runtime will hold \
                      a converted copy, per-slot KV at the top context, and a compile transient"
                .to_string(),
            buggy_code: r#"// Admission sized from the SHARD bytes on disk. Three blind spots:
// (1) the runtime copies weights to int8 — a 4-bit pack's int8 copy
//     GROWS (~1.8x its linears), so shard bytes UNDER-bill the copy;
// (2) KV is held per slot AT THE TOP CONTEXT — shard bytes carry none;
// (3) the ANE build's transient peak (f32 scratch during compile).
// The total-RAM gate alone admitted 6.8 GB on a 32 GB box beside a
// 14.7 GB pack and swapped ~380 MB inside the ranked request, with
// nothing logged.
fn admit_model(pack_shard_bytes: u64, free_ram: u64) -> bool {
    pack_shard_bytes + KV_STAGING < free_ram // shard bytes != runtime bytes
}

const KV_STAGING: u64 = 0; // "KV? that's runtime, figure it out later""#
                .to_string(),
            fixed_code: r#"// FIXED: the bill names the runtime shapes. The int8 copy is
// billed PER MODEL from the conversion plan (not the shard); KV is
// billed at the TOP context per slot; the build peak (hidden*ffn
// scratch in f32) is billed against what is available NOW under a
// swap floor. A bill past the headroom refuses BY NAME.
const SWAP_FLOOR_BYTES: u64 = 4 * 1024 * 1024 * 1024;

struct LoadBill {
    int8_copy_bytes: u64,    // from the conversion plan, NOT the shard
    kv_top_context_bytes: u64, // per slot, at the top context rung
    build_peak_bytes: u64,   // 4 * hidden * ffn * sizeof::<f32>() class
}

fn bill(pack: &Pack, plan: &ConvertPlan, slots: usize, top_ctx_rows: usize) -> LoadBill {
    LoadBill {
        // a 4-bit pack's linears GROW ~1.8x when copied to int8 —
        // the plan knows the per-linear shapes, the shard does not
        int8_copy_bytes: plan.converted_bytes(pack),
        kv_top_context_bytes: plan.kv_bytes_per_slot(top_ctx_rows) * slots as u64,
        build_peak_bytes: plan.build_peak_bytes(),
    }
}

fn gate_allows(b: &LoadBill, free_ram_now: u64, wired_floor: u64) -> Result<(), String> {
    let available = free_ram_now.saturating_sub(wired_floor);
    let total = b.int8_copy_bytes + b.kv_top_context_bytes;
    if total > available {
        return Err(format!(
            "load refused: copy+KV {total} > available {available} (shard bytes were smaller)"
        ));
    }
    if b.build_peak_bytes > available.saturating_sub(SWAP_FLOOR_BYTES) {
        return Err("load refused: build transient would cross the swap floor".into());
    }
    Ok(())
}"#
                .to_string(),
            family: AneFamily::Lifecycle,
            notes: Some(format!(
                "THE MEASURED CLASS, verbatim: \"The media gate bills the BUILD PEAK too \
                 (mediaGateRefusal: total-RAM bill, then int8 copy + buildPeakBytes = 4 x hidden \
                 x ffn x f32 against what is available now under a 4 GB SWAP_FLOOR_BYTES). The \
                 total-RAM gate alone admitted 6.8 GB on a 32 GB M1 Pro beside a 14.7 GB pack \
                 and swapped ~380 MB inside the ranked request with nothing logged.\" And the \
                 load gate: \"the gate and the preflight bill the int8 copies and each slot's KV \
                 at the top context (load_bytes), not the pack's shards.\" THE GROWTH LAW: the \
                 runtime copy of a sub-byte pack is LARGER than the shard — \"a 4-bit pack \
                 therefore grows (~1.8x its linears)\" and \"ANE copy stays int8, billed per \
                 model (engineBillBytes + gateAllows, headroom 12 GB)\"; the bill implementation \
                 reads shard headers and RE-BILLS the linears the conversion names \
                 (w8a8.residentBytes + expectBilled, the arm asserting resident bytes against \
                 the bill). Loading peaks at the CONVERTED size, not packed-plus-copy (the \
                 struct loaders convert then drop the shard keys). Distinct-from (all \
                 adjudicated): batch-load-admission-sized-from-files-refuses-past-the-hard-budget \
                 (B274) owns admission SIZED FROM FILES (metadata, nothing read) — THIS is the \
                 pole it must be paired with: when the runtime TRANSFORMS what it loaded, the \
                 file-sized bill is the under-bill, and the transformed shape is the billable; \
                 gpu-residency-summed-beyond-process-and-cgroup-accounting (B367) dedups a \
                 measured FOOTPRINT by owner — THIS derives the bill from the conversion PLAN \
                 before anything is resident; one-program-many-functions-accelerator-service-memory \
                 (B358) bills PER LOADED PROGRAM at the accelerator service — THIS bills the \
                 load-time copy + KV + transient at the host gate; \
                 budget-room-from-constructed-artifact-not-configured-cap (B375) derives budget \
                 room from the CONSTRUCTED artifact's true size — kin in motive, but THAT corrects \
                 a configured cap vs built rows, THIS replaces the shard proxy with the runtime \
                 shape class entirely. ANE-side notes: sub-byte ANE weights are a NO-GO on the \
                 compile path (int4/sub-byte constexpr forms fail on macOS 26.x aned, bisected) \
                 so the copy is int8 by construction and the growth is structural; probe convs \
                 need ROWS>=32. DATED ANNOTATION 2026-12-23: REGIME-SCOPED — the NO-GO binds \
                 the macOS 26.x compile path + third-party conversion routes; Google's \
                 first-party LiteRT-LM Core AI ANE-dispatch backend ran an INT4 per-channel \
                 QAT build whole-graph on ANE under macOS 27.2.1 (pratikgx/local-ai-field-notes \
                 notes/2026-12-22-gemma-4-e2b-coreai.md, CC BY 4.0; ane prefill 1.86x / \
                 decode ~0.5x GPU) — a dated annotation, never a corroboration (the \
                 conversion-route negative — plain PTQ int4 left 386 of 464 ops on the CPU — \
                 still binds those). Regime: accelerator load/build admission gates (ANE/CoreML, \
                 NPU containers, quantized-pack loaders). ANTI-REGIME: a runtime that serves \
                 shards in place with no conversion and no per-slot KV (the shard IS the \
                 footprint — then file sizing is exact); budgets with an external hard floor \
                 already carried per-shape. {ANNOTATION}. Sources: {MLXS} (the engine section's \
                 Loading bullet + the ANE prefill rules' build-peak + int8 bullets + the w8a8 \
                 \"The bill\" bullet); the int8 no-go: {MLXSG} (\"What the ANE build taught\")."
            )),
        },

        // ── M3 (B+) — the compile-cache cap is volume-derived, pruned by lineage ──
        AneRule {
            rule_id: "ane-compile-cache-cap-volume-derived-lineage-pruned".to_string(),
            ane_concept: "an accelerator compile cache's byte cap is DERIVED FROM THE LIVE VOLUME \
                          (min(configured, free - reserve)) and pruned by lineage before bytes, \
                          never evicting the in-flight build set — a fixed cap above free space \
                          is no cap and ships SILENT PARTIAL COVERAGE, and evicting the loading \
                          model's entries recompiles into an eviction thrash"
                .to_string(),
            trigger: "a compile-artifact cache (ANE programs, tuned kernels, graphs) whose byte \
                      cap is a configured constant and whose eviction is LRU-only — on a small \
                      disk or a share sweep, coverage decays boot over boot"
                .to_string(),
            buggy_code: r#"// The cap is a fixed constant and eviction is plain LRU. Two measured
// failures: (1) a fixed cap above the disk's free space is no cap —
// a full disk ships SILENT PARTIAL COVERAGE, advertised as ready: 19/64
// (coverage fell 112 -> 29 programs/boot over one night; 49 GB in an
// evening); (2) LRU evicts the model STILL LOADING: with two layouts of
// one model over the cap, every cold store evicted the loading model's
// entries, which recompiled and evicted more — a thrash loop.
const CAP_GB: u64 = 40; // configured; the volume's free space unread

fn prune(cache: &mut Cache) {
    while cache.bytes() > CAP_GB * GB {
        // plain LRU: the oldest entry, whatever it belongs to
        let victim = cache.lru_oldest().expect("non-empty");
        cache.remove(victim); // may be the model currently building
    }
}

struct Cache;

impl Cache {
    fn bytes(&self) -> u64 {
        0
    }

    fn lru_oldest(&self) -> Option<EntryId> {
        None
    }

    fn remove(&mut self, _id: EntryId) {}
}

struct EntryId;
const GB: u64 = 1024 * 1024 * 1024;"#
                .to_string(),
            fixed_code: r#"// FIXED: the cap is min(configured, volume free + cache - reserve);
// the prune drops the group's OTHER VARIANTS first (a share sweep once
// stacked 7.9 GB for five values), then LRU; the set being built is
// never evicted. A free-disk floor refuses the build BY NAME, and
// coverage converges across boots via the cache (in-session retries
// after a full disk are futile — the compiler service holds its budget
// for the connection's lifetime).
const CONFIGURED_CAP_GB: u64 = 40;
const DISK_RESERVE_BYTES: u64 = 8 * 1024 * 1024 * 1024;
const BUILD_FLOOR_BYTES: u64 = 1024 * 1024 * 1024; // refused by name below

fn effective_cap(volume_free: u64, cache_bytes: u64) -> u64 {
    // a fixed cap above free space was no cap: a full disk ships
    // silent partial coverage (the ready: N/M under-count is the tell)
    CONFIGURED_CAP_GB * GB
        .min(volume_free + cache_bytes)
        .saturating_sub(DISK_RESERVE_BYTES)
}

fn prune_lineage(cache: &mut Cache, building_group: GroupId) {
    let cap = effective_cap(volume_free("/private/tmp"), cache.bytes());
    // 1) same-group OTHER variants first (stale shares/shapes),
    // 2) then LRU past the cap,
    // 3) NEVER the in-flight build set.
    cache.drop_other_variants_of(building_group);
    while cache.bytes() > cap {
        match cache.lru_oldest_not_in(building_group) {
            Some(id) => cache.remove(id),
            None => break, // nothing evictable: refuse the next build
        }
    }
}

fn volume_free(_path: &str) -> u64 {
    0
}

struct Cache;

struct GroupId;

struct EntryId;

const GB: u64 = 1024 * 1024 * 1024;

impl Cache {
    fn bytes(&self) -> u64 {
        0
    }

    fn drop_other_variants_of(&mut self, _g: GroupId) {}

    fn lru_oldest_not_in(&self, _g: GroupId) -> Option<EntryId> {
        None
    }

    fn remove(&mut self, _id: EntryId) {}
}

fn preflight_build(volume_free: u64) -> Result<(), String> {
    if volume_free < BUILD_FLOOR_BYTES {
        return Err(format!(
            "ANE build refused: free disk {volume_free} < floor {BUILD_FLOOR_BYTES}"
        ));
    }
    Ok(())
}"#
                .to_string(),
            family: AneFamily::Lifecycle,
            notes: Some(format!(
                "THE MEASURED CLASS: coverage fell 112 to 29 programs per boot over one night, \
                 the server advertised ready: 19/64 and ran an A/B at 30% coverage; 49 GB of \
                 cache in an evening; a share sweep stacked 7.9 GB for five values of one group; \
                 with two layouts of one model over the cap, every cold store evicted entries of \
                 the model still loading, which then recompiled and evicted more. THE LAWS, \
                 verbatim: \"A fixed cap above free space was no cap: a full disk ships SILENT \
                 PARTIAL COVERAGE (ready: N/M under-count is the tell)\"; \"The prune drops the \
                 group's other variants first and never evicts the set being built\"; cap = \
                 \"min(MLX_SERVE_ANE_CACHE_CAP_GB 40, volume free + cache - CACHE_DISK_RESERVE \
                 8 GB)\"; \"A compile session's budget is the INTERNAL free disk at boot \
                 (~260 MB/program); in-session retries are futile — a cold build CONVERGES \
                 across boots\"; \"When ANE compiles fail bare, check disk first.\" STAGING NOTES \
                 (the lifecycle ring around the cache): killed-server staging leaks 8-20 GB/boot \
                 and is reaped by pid-marker ownership on first create (the framework owns \
                 $TMPDIR/<identifier>); compile INPUTS are deleted after load but the COMPILED \
                 artifacts must stay — the compiler service demand-reads them for the \
                 connection's lifetime (deleting a live program's staging is unsafe; only \
                 weights blob + MIL text are deletable post-load). KINSHIPS (adjudicated): \
                 reserve-then-commit-capacity-accounting (kernel entries_58, B242-sccache) owns \
                 RESERVE-then-commit capacity accounting at store time — THIS derives the cap \
                 from live volume state and orders the EVICTION (lineage first, in-flight \
                 protected); budget-room-from-constructed-artifact-not-configured-cap (B375) \
                 corrects a configured cap against the CONSTRUCTED artifact's true size — THIS \
                 corrects it against the EXTERNAL volume (the disk is the constraint, not the \
                 artifact); vanished-entry-tolerant-eviction-panic-else (B343-sccache) owns the \
                 eviction ERROR classes (peer NotFound vs panic) — THIS the eviction ORDER and \
                 the cap derivation; derived-cache-throwaway-version-reset-recovery (B359-ajika) \
                 owns discard-and-recompute recovery — the converge-across-boots clause is that \
                 posture applied to compile coverage; persistent-cache-teardown-needs-second-witness \
                 owns teardown witness, not cap derivation. Regime: compile-artifact caches \
                 (ANE programs, Metal/CUDA tuned kernels, ML graph caches) on volumes the build \
                 does not own. ANTI-REGIME: caches on a volume dedicated to them (the cap IS \
                 the volume); LRU correctness proven under the real dual-layout load. \
                 {ANNOTATION}. Sources: {MLXS} (the engine section's Compile-cache bullet + the \
                 ANE prefill rules' disk/lineage/session bullets); the incidents: {MLXSG} \
                 (\"The compile budget is the internal free disk, and a killed server leaks its \
                 staging\"). FACE (Batch 445 / Plan 434 / Research 467 — computer-graphics-tools/ane \
                 @ 319b2cba, MIT, HEAD == pin — the CENSUS PRIMITIVE this cap's volume meter \
                 reads): the program's constant-bytes census is the volume meter — \
                 `executable.report().constant_bytes` (the mutable-weights example ASSERTS it == 0 \
                 to prove no constant copied into the model, examples/mutable_matmul.rs:76; the \
                 census feeding the report lives at program.rs:89-98) — a volume-derived cap \
                 without the census is a guess, and the assertion pattern ('census == expected') \
                 doubles as the no-copy proof for the zero-copy lane. Count-neutral."
            )),
        },

        // ── M4 (B+) — the plane row-pitch grid: compiles fine, fails EVERY eval ──
        AneRule {
            rule_id: "ane-plane-row-pitch-grid-refused-at-plan-time".to_string(),
            ane_concept: "an accelerator plane/tile whose per-channel row pitch misses its byte \
                          grid compiles silently and fails EVERY evaluation — the shape grid is \
                          checked and the row count FLOORED at plan time with a typed refusal, \
                          never trusted to compile-time or eval-time signals"
                .to_string(),
            trigger: "a split/offload planner computing tile or share row counts whose byte pitch \
                      (rows x dtype width) must sit on the accelerator's grid — the share \
                      parameter straddles a rounding line"
                .to_string(),
            buggy_code: r#"// The share parameter picks the row split directly. rows = 16 mod 32
// (e.g. 0.35 of a 6144-row plane) COMPILES silently — then fails EVERY
// eval ("Program Inference error"), and the per-chunk fallback recomputes
// the whole layer on the GPU: the v2 share-0.35 collapse measured BELOW
// the off arm, with no compile-time or load-time error anywhere.
fn split_rows(plane_rows: usize, share: f64) -> usize {
    let rows = (plane_rows as f64 * share) as usize;
    rows // 2150: pitch 2150*2 = 4300 bytes — off the 64-byte grid
}

fn compile_tile(_rows: usize) -> Program {
    Program // compiles fine
}

struct Program;"#
                .to_string(),
            fixed_code: r#"// FIXED: the grid is a PLAN-TIME check. The row count floors to the
// alignment the pitch demands (rows*2 bytes on a 64-byte grid == rows
// % 32 == 0) and BOTH emitters refuse an off-grid row count BY NAME —
// compile-acceptance is never evidence (off-grid compiles fine, then
// fails every eval).
const GRID_BYTES: usize = 64;
const DTYPE_BYTES: usize = 2;
const ROW_MULTIPLE: usize = GRID_BYTES / DTYPE_BYTES; // 32

const fn floor_rows_to_grid(rows: usize) -> usize {
    rows - (rows % ROW_MULTIPLE)
}

fn split_rows_checked(plane_rows: usize, share: f64) -> Result<usize, String> {
    let raw = (plane_rows as f64 * share) as usize;
    let rows = floor_rows_to_grid(raw);
    if rows == 0 {
        return Err("split refused: share floors to zero rows".into());
    }
    if raw != rows {
        // both emitters refuse by name — never let an off-grid shape
        // reach the compiler
        return Err(format!(
            "split refused: {raw} rows off the {ROW_MULTIPLE}-row grid (pitch must sit on {GRID_BYTES}B)"
        ));
    }
    Ok(rows)
}

struct Program;"#
                .to_string(),
            family: AneFamily::GraphShape,
            notes: Some(format!(
                "THE MEASURED CLASS, verbatim: \"fp16 plane row pitch must be equivalent 0 mod 32 \
                 — off-grid tiles compile fine then fail EVERY eval ('Program Inference error'; \
                 the v2 share-0.35 collapse). aneShareRows floors to 32; both C emitters refuse \
                 by name.\" And the incident: \"share 0.35 measured below the off arm. Cause: an \
                 fp16 plane's per-channel pitch (rows x 2 bytes) must sit on a 64-byte grid; \
                 rows == 16 mod 32 compile silently and fail every eval, and the per-chunk \
                 fallback recomputed on the GPU.\" THE GRID IDENTITY: rows x dtype-width on a \
                 64-byte grid equals rows % 32 for fp16 — the byte grid and the row multiple are \
                 ONE constraint stated in two units; keep the dtype width IN the constant so a \
                 dtype change re-derives the grid. THE FAILURE SHAPE is the class: \
                 compile-acceptance and eval-failure are SPLIT — the compiler accepts the shape, \
                 every evaluation fails, and the fallback silently eats the win (the measured \
                 arm read WORSE than off). THE LAW: plan-time floor + typed refusal at BOTH \
                 emitters; never a compile-time or load-time trust. KINSHIPS (adjudicated): \
                 ane-int8-matmul-shape-silent-wrong-gate (this corpus, A4) owns the silent-WRONG \
                 shape class (quantized matmul computes near-zero/wrong with NO error — the \
                 defense is a host-reference gate); THIS owns the silent-FAIL shape class \
                 (compiles, then every eval errors — the defense is the plan-time grid floor); \
                 both are \"compile-success is not serve-correctness\" but the failure signal \
                 differs (wrong data vs loud eval error) and so does the defense (reference gate \
                 vs grid floor); align-64-false-sharing (kernel entries_gpu_02 class) aligns \
                 CACHE LINES on the host — a different grid (L1 line vs eval-plane pitch), a \
                 different cost (shuffling vs every-eval failure); pow2-block-alignment (kernel) \
                 aligns for mask arithmetic — likewise. Regime: accelerator tile/share planners \
                 whose row counts feed compiled programs (ANE/CoreML-class; any accelerator \
                 with an eval-side pitch grid). ANTI-REGIME: shapes already floored upstream \
                 with a refusal at the same grid; accelerators that reject off-grid shapes at \
                 compile time with a typed error (the compiler IS the check — then only the \
                 floor-for-usability half applies). {ANNOTATION}. Sources: {MLXS} (ANE prefill \
                 rules, the pitch bullet); the incident: {MLXSG} (\"The share 0.35 'tiling cliff' \
                 was every eval failing\"). FACE (Batch 445 / Plan 434 / Research 467 — \
                 computer-graphics-tools/ane @ 319b2cba, MIT, HEAD == pin — the PAD-STRIDE pole, \
                 this rule's complement): buffer rows pad STRIDE (in elements, per dtype) to \
                 64-byte alignment while dimensions are NEVER padded — padding legal where \
                 invisible (stride), illegal where visible (shape); THIS rule owns the \
                 refuse-geometry pole (the plan-time grid floor for the pitch the program \
                 DECLARES), the face owns the pad-where-invisible complement (the emitter pads \
                 the stride it CONTROLS to meet the grid without touching the caller's logical \
                 shape). Anchors: core/data_type.rs:35-38; core/mod.rs:15; core/shape.rs:20-23. \
                 Count-neutral."
            )),
        },

        // ── M5 (B) — the split share is calibrated per silicon, never interpolated ──
        AneRule {
            rule_id: "ane-split-share-per-silicon-never-interpolated".to_string(),
            ane_concept: "a split/offload share's optimum is PER SILICON and PER WORKLOAD — the \
                          analytic solve is only the SEED for a once-per-model calibration whose \
                          result STICKS as a lineage tag, an explicit override is NEVER cached as \
                          calibrated, and a share change needs its own A/B (never interpolation)"
                .to_string(),
            trigger: "a host/accelerator split ratio (channel share, layer split, CPU/GPU \
                      partition) whose value is derived from a formula or copied across chips, \
                      and a compiled artifact is keyed by the value"
                .to_string(),
            buggy_code: r#"// The share is solved per request (or copied from another chip), and
// every re-solve RECOMPILES the program set: the share straddled a
// rounding line, so per-request re-solve recompiled + pruned the whole
// set on every request size and on probe jitter. Measured optima:
// M4 0.85/0.60/0.45 per model; M3 Ultra 0.35; 0.50 REGRESSES on M4 —
// interpolation across chips is wrong by construction.
fn share_for(request: &Request) -> f64 {
    // re-solve per request: probe jitter moves the answer, the answer
    // keys compiled artifacts, artifacts recompile + evict per request
    solve_share(request.size).unwrap_or(0.45)
}

fn solve_share(_size: usize) -> Option<f64> {
    None
}

struct Request;

impl Request {
    fn size(&self) -> usize {
        0
    }
}"#
                .to_string(),
            fixed_code: r#"// FIXED: the analytic solve is the SEED, clamped; calibration runs
// ONCE per model on real tiles (the GPU fed the dtype the workload
// really sees) and the result STICKS as the compiled set's lineage tag;
// an explicit override tags PLAIN and is never reused as calibrated;
// unknown silicon keeps the seed; the plateau is ~6% wide, so landing
// near is enough — never interpolate across chips.
const SEED_CLAMP: (f64, f64) = (0.25, 0.85);

enum ShareTag {
    Calibrated(f64),  // reused by every later build of the set
    Plain(f64),       // an explicit override or an uncalibrated seed: never reused
}

fn solve_seed(ane_tflops: f64, gpu_tflops: f64) -> f64 {
    let s = ane_tflops / (ane_tflops + gpu_tflops); // s* = A / (A + G)
    s.clamp(SEED_CLAMP.0, SEED_CLAMP.1)
}

fn calibrate_once(model: &Model, seed: f64, probe: &Probe) -> ShareTag {
    if probe.explicit_override.is_some() {
        // "--ane-split always wins" — and is never cached as calibrated
        return ShareTag::Plain(probe.explicit_override.unwrap());
    }
    let share = balance_two_timings(model, seed, probe.dtype_of_stream());
    ShareTag::Calibrated(share) // the set's `calibrated share=X` lineage tag
}

struct Model;

struct Probe {
    explicit_override: Option<f64>,
    dtype_of_stream: fn() -> &'static str,
}

fn balance_two_timings(_m: &Model, _seed: f64, _dtype: &str) -> f64 {
    0.45
}"#
                .to_string(),
            family: AneFamily::Placement,
            notes: Some(format!(
                "THE MEASURED CLASS, verbatim: \"The ANE split's optimum is per SILICON \
                 (ane.defaultShare; M4 channel 0.45 → 311/304, 0.50 regresses; M3 Ultra 0.45 = \
                 nothing, 0.35 +8.5%/+13.7%). A share change needs its own A/B, never \
                 interpolation.\" And the calibration law: \"The LM prefill share is a \
                 per-silicon table because the seam races a live decode; a denoise step is a \
                 batch job, and its optimum is per (chip, workload). Balance point s* = A / \
                 (A + G) ... That solve is only the SEED ... Calibration runs ONCE per model: \
                 every later build reuses the share of its most recently used compiled set \
                 (ane.cachedShare, the entry's `calibrated share=X` lineage tag; an explicit \
                 share or an uncalibrated seed tags plain `share=X` and is never reused; a \
                 build-time cache hit re-tags the entry). A re-solve per build recompiled + \
                 pruned the whole set on every request size and on probe jitter.\" THE FOUR \
                 SUB-LAWS: (1) per-silicon-per-workload table, never interpolated (the same \
                 formula lands 0.85/0.60/0.45 across models on ONE chip); (2) solve-once-then-
                 stick (the tagged-share cache — and the artifact-keying parameter is resolved \
                 ONCE per model, never per request: per-request re-solve thrashes the compile \
                 cache through M3's eviction path); (3) the override/cached distinction (an \
                 explicit share is a Plain tag — an operator's number must not masquerade as a \
                 measured one on later builds); (4) the seed's honest fallback (unknown silicon \
                 keeps 0.45; the plateau is ~6% wide, so landing near is enough — precision \
                 beyond the plateau is waste). MEASUREMENT POSTURE: \"Judge a calibrated share in \
                 a boot WITHOUT a cold compile: the requests after one run 3-5% slow for a \
                 while.\" KINSHIPS (adjudicated): ane-split-calibration-fit-bandwidth-interference-term \
                 (this corpus, B376) owns the WITHIN-op calibration FIT T(s) = max(A, G + u x A) \
                 with the argmin search — THIS owns the share's LIFETIME (per-silicon table, \
                 solve-once-stick, override-vs-cached tags, never-interpolate); \
                 measured-round-cost-spec-controller (kernel, B398) owns a measured per-bucket \
                 table with contamination guards — same measured-table law, different axis \
                 (round cost per shape vs split share per silicon); \
                 per-generation-plan-table-unmeasured-generation-fallback (kernel, B376-anemll) \
                 owns the unmeasured-generation fallback — THIS's unknown-silicon 0.45 seed is \
                 that law's instance; launch-heuristic-pinned-to-calibration-arch (kernel) pins \
                 a heuristic to the calibration arch — kin in the per-arch posture. Regime: \
                 host/accelerator split ratios keying compiled artifacts. ANTI-REGIME: shares \
                 with no compiled artifact downstream (re-solving is cheap, no thrash); a single \
                 chip family with the workload mix pinned. {ANNOTATION}. Sources: {MLXS} (the \
                 ANE prefill rules' per-silicon bullet + the \"Media offload share\" section). FACE (Batch 443 / \
                 Plan 423 / Research 455 — trymirai/uzu `exp/ane` @ f1968388b7e64ba45df218083c3c603b45899084, MIT, \
                 tip == pin at the T0 clone — the PLACEMENT-BREADTH instance): uzu keys WHICH surfaces offload \
                 on the device class — '/// Whether the DeltaNet and attention projections run on the ANE, not \
                 only the MLPs.' 'projections: gpu_core_count <= 10' (ane/mod.rs Ane::new, byte-verified) — small-GPU \
                 hosts offload the projections too, larger hosts keep them on the GPU (the MLPs always eligible); \
                 the breadth is FIXED at construction from the core count, never interpolated across silicon. \
                 Face-default held: the breadth axis rides here; the share VALUES stay this rule's per-silicon \
                 calibration law. KIN NOTE (Batch 598 / Plan 592 / Research 598 — the ANE-SIDE half \
                 of a compile-mode kin pair; the kernel_opt-side half rides B444 R4 \
                 kernel-crossover-remeasured-per-mode-generation in the kernel agent's scope, never \
                 edited here; count-neutral; {ANEM_Q4} docs/ANE_COMPILE_MODE_POLICY.md): the bonded \
                 ANE compile mode is a per-GENERATION policy table, not a constant — mode 2 is \
                 M6/H18's measured default AND is the compile FAILURE on M5/H17 ('ANECCompile() \
                 FAILED ... Couldn't do topological sort'), an undocumented mode 1 is empirically \
                 required on H17 (M5 base confirmed by a full load; M5 Pro/Max by directive, \
                 unreproduced in-tree), H19+ inherits M6 settings with an unvalidated-generation \
                 log (this rule's unknown-silicon seed posture at the generation axis), pre-M5 \
                 refuses fail-closed before any load, an explicit env override is honored and \
                 LOGGED (never silent — this rule's override-vs-cached tag law), and detection \
                 keys on SoC GENERATION (h17*/h18* arch, ioreg soc-generation, then model class), \
                 never the marketing name. THE CROSSOVER LAW SHARED WITH THIS RULE: a value that \
                 keys compiled artifacts and flips across hardware generations needs a \
                 per-generation measured policy plus a typed fallback for the unmeasured \
                 generation — never an interpolation from another generation's working value; and \
                 a policy-driven mode change purges the cross-mode cache ONCE (_align_mode — the \
                 solve-once-stick law at the compile-mode axis). Kin: \
                 per-generation-plan-table-unmeasured-generation-fallback (kernel, B376-anemll) is \
                 the third instance; cited, never merged."
            )),
        },

        // ── M6 (B) — a full-activation adapter makes the partial split ineligible ──
        AneRule {
            rule_id: "ane-full-activation-adapter-declines-split".to_string(),
            ane_concept: "an adapter (LoRA-class) summed at forward from the FULL activation makes \
                          a partial accelerator split INELIGIBLE — the block declines to the GPU \
                          whole until the adapter is folded into the snapshot; a fused-projection \
                          consumer of the same full activation declines the same way"
                .to_string(),
            trigger: "an eligibility check for a partial accelerator offload (channels or rows \
                      split across engines) on a block that carries a forward-time adapter, or \
                      whose projections are fused into one weight the split would half-own"
                .to_string(),
            buggy_code: r#"// The split eligibility check reads only the weights being split.
// The LoRA is applied AT FORWARD by summing over the FULL activation —
// but the split hands the accelerator only half of it, so the adapter's
// sum reads an activation the split never makes whole. Result: wrong
// deltas on every split block.
fn block_eligible(weights: &Weights, split: &Split) -> bool {
    // only checks the split's own byte/shape budget — never asks what
    // else READS the full activation at forward
    split.fits(weights)
}

struct Weights;

struct Split;

impl Split {
    fn fits(&self, _w: &Weights) -> bool {
        true
    }
}"#
                .to_string(),
            fixed_code: r#"// FIXED: eligibility asks EVERY forward-time consumer of the FULL
// activation. An adapter summed at forward declines the block (the GPU
// runs it whole until the adapter is folded into the snapshot); a
// fused multi-projection weight the split would half-own declines too.
fn block_eligible(weights: &Weights, split: &Split, adapter: Option<&Adapter>) -> Eligibility {
    if adapter.is_some() {
        // the adapter's sum reads the FULL activation — half never
        // leaves the accelerator program: decline until folded
        return Eligibility::Declined("adapter summed at forward from the full activation");
    }
    if weights.projections_fused() && split.partitions_projection_inputs() {
        // combined-proj archs stay GPU: the fused weight is one forward
        // consumer the split cannot half-serve
        return Eligibility::Declined("fused projections read the full activation");
    }
    if split.fits(weights) {
        Eligibility::Eligible
    } else {
        Eligibility::Declined("split does not fit the block's budget")
    }
}

enum Eligibility {
    Eligible,
    Declined(&'static str),
}

struct Weights;

impl Weights {
    fn projections_fused(&self) -> bool {
        false
    }
}

struct Split;

impl Split {
    fn fits(&self, _w: &Weights) -> bool {
        true
    }

    fn partitions_projection_inputs(&self) -> bool {
        false
    }
}

struct Adapter;"#
                .to_string(),
            family: AneFamily::GraphShape,
            notes: Some(format!(
                "THE MEASURED CLASS, verbatim: \"A LoRA-attached block DECLINES (aneBlockEligible \
                 in both): the adapter is summed at forward from the FULL activation, half of \
                 which never leaves the ANE program. Turbo binds blocks.N.mlp.fc1/fc2, so H3's \
                 fast path is GPU-only until the LoRA is folded into the int8 snapshot.\" And the \
                 fused-consumer instance: \"combined-proj archs stay GPU\" (a fused qkv/z \
                 projection is one forward consumer of the full input — the split half-owns it \
                 and cannot serve it). The w8a8 layer carries the SAME law on the GPU side: \
                 \"with an adapter attached the plain GEMM is split instead (forwardPair)\" — the \
                 stacked/interleaved fusion that serves the adapter-free path is REPLACED by the \
                 split form when an adapter attaches. THE LAW: eligibility is a property of the \
                 block's FULL-ACTIVATION CONSUMERS, not of the split's own budget — enumerate \
                 every forward-time reader of the whole activation (adapters, fused \
                 projections, residual taps) and decline on any one the split cannot half-serve; \
                 the remedy is not a smaller split, it is FOLDING the consumer into the snapshot \
                 (adapter into the int8 snapshot) and re-eligibility. Clean (no corpus owner): \
                 the nearest kin are the split/fusion families in kernel_opt, none of which \
                 owns the adapter-vs-split eligibility axis. Regime: split-offload planners over \
                 adapter-carrying or fused-projection blocks. ANTI-REGIME: adapters applied to \
                 the SPLIT portion only (the split owns the whole consumer); adapters pre-folded \
                 at load (the snapshot is whole again — re-check eligibility after the fold). \
                 {ANNOTATION}. Sources: {MLXS} (the Media offload section's LoRA bullet + the \
                 GDN fused-conv bullet + the w8a8 Fused-weights bullet)."
            )),
        },

        // ── M7 (B-) — the deep-K reduction chunks in-graph past the cliff ──
        AneRule {
            rule_id: "ane-deep-k-reduction-chunked-in-graph".to_string(),
            ane_concept: "a single accelerator conv/matmul whose reduction dim K runs deep pays \
                          a measured cliff — K is CHUNKED IN-GRAPH into slabs past the cliff \
                          width, ONE compiled tile width carries every chunk, and tails run the \
                          host GPU"
                .to_string(),
            trigger: "an accelerator program whose down-projection/conv K width runs thousands \
                      of inputs deep (a large-FFN model's down conv) compiled as one operator"
                .to_string(),
            buggy_code: r#"// The down conv compiles as ONE operator with its natural K:
// a single K=17408 conv runs at 4.3 TFLOPS on the accelerator —
// a 2.6x cliff under the engine's 11.8 TFLOPS rate.
fn build_down_conv(k: usize) -> Program {
    compile_conv(/* out */ 1, /* K */ k) // one deep operator
}

fn compile_conv(_out: usize, _k: usize) -> Program {
    Program
}

struct Program;"#
                .to_string(),
            fixed_code: r#"// FIXED: K is chunked IN-GRAPH into slabs (partial sums carried
// between chunks), past the measured cliff width (~4.6k inputs) —
// ONE compiled tile width serves every chunk (a second width is a
// second program set: disk + compile time), and the tail chunk that
// does not fill a slab runs the host GPU instead.
const K_CHUNK: usize = 4_600; // past the measured cliff

fn build_down_conv_chunked(k: usize) -> Program {
    // one tile width for every chunk — the graph carries the partial
    // sums between slabs; the accumulator add is exact in fp32
    compile_conv_chunked(/* K */ k, /* chunk */ K_CHUNK)
}

fn compile_conv_chunked(_k: usize, _chunk: usize) -> Program {
    Program
}

struct Program;"#
                .to_string(),
            family: AneFamily::GraphShape,
            notes: Some(format!(
                "THE MEASURED CLASS, verbatim: \"A single deep-K ANE conv is a 2.6x cliff: K-chunk \
                 past ~4.6k inputs in-graph; ONE compiled tile width (denseMLPMaybeAne), tails \
                 run GPU.\" And the numbers: \"A single K=17408 down conv runs at 4.3 TFLOPS; \
                 K-chunking into slabs restores 11.8.\" THE THREE SUB-LAWS: (1) chunk IN-GRAPH \
                 (the graph carries partial sums between slabs — not a host-side loop over \
                 separate programs, which re-pays the per-call gap the ane-prediction-gap rule \
                 owns); (2) ONE tile width (every chunk compiles into the same program set — a \
                 width per chunk class is disk + compile time for no rate); (3) tails run GPU \
                 (the ragged last slab is the host's, never a second accelerator shape). \
                 Regime: accelerator graph builders over large-FFN/down-projection operators \
                 (ANE/CoreML-class; the cliff width is per-engine — re-measure, the ~4.6k is ONE \
                 engine generation's). ANTI-REGIME: K inside the cliff width (one operator is \
                 faster — chunking pays the accumulator adds); hosts where the in-graph partial \
                 carry is unsupported (fall back to operator splits and measure). Clean (no \
                 corpus owner; the deep-K axis is new — the closest kernel kin are the split-K \
                 GEMM families, which split for OCCUPANCY on GPU, not for an engine-rate cliff \
                 on an accelerator graph). {ANNOTATION}. Sources: {MLXS} (ANE prefill rules, \
                 the staging/deep-K bullet); the numbers: {MLXSG} (\"What the ANE build taught\")."
            )),
        },

        // ── M8 (B-) — I/O planes shared per shape class within a unit ──
        AneRule {
            rule_id: "ane-io-planes-shared-per-shape-class".to_string(),
            ane_concept: "an accelerator unit's I/O planes are SHARED across its shape classes — \
                          evals are serial, so one plane per class-role (not per shape) bounds the \
                          footprint (3 surfaces replace 224) and binding memsets nothing"
                .to_string(),
            trigger: "an accelerator unit (program set) whose every shape class binds its own \
                      fresh I/O surfaces, multiplying the resident footprint by the shape count"
                .to_string(),
            buggy_code: r#"// Every shape class binds fresh I/O planes: N shapes x input/output
// planes each, all resident for the unit's lifetime. On a 224-shape
// unit the plane bill alone ran ~32 GB.
struct Unit {
    planes: Vec<Surfaces>, // one Surfaces per shape class
}

struct Surfaces;

impl Surfaces {
    fn bind(&mut self, input: &[f16]) {
        // fresh bind, fresh zero-fill
        zero_fill();
        copy(input);
    }
}

fn zero_fill() {}

fn copy(_input: &[f16]) {}"#
                .to_string(),
            fixed_code: r#"// FIXED: evals are SERIAL (the concurrency contract — see
// ane-concurrent-same-function-silent-corruption for what happens when
// that is violated), so ONE plane per class-role is shared across the
// unit's shape classes: 3 surfaces replace 224, and the bind COPIES
// over the previous contents (memset at bind is paid nowhere).
struct UnitShared {
    // role-keyed, shape-shared: input, output, scratch
    planes: Roles<Surfaces>,
}

struct Roles<T> {
    input: T,
    output: T,
    scratch: T,
}

impl UnitShared {
    fn eval(&mut self, input: &[f16], shape: Shape) {
        // copy OVER the plane (no memset): evals are serial, so the
        // previous eval's contents are dead by construction
        copy_into(&mut self.planes.input, input);
        run_program_for(shape, &self.planes);
    }
}

struct Surfaces;

struct Shape;

fn copy_into(_dst: &mut Surfaces, _src: &[f16]) {}

fn run_program_for(_shape: Shape, _planes: &Roles<Surfaces>) {}"#
                .to_string(),
            family: AneFamily::Lifecycle,
            notes: Some(format!(
                "THE MEASURED CLASS, verbatim: \"ANE I/O planes shared per SHAPE CLASS within a \
                 unit (evals serial; 3 surfaces replace 224; never memset at bind).\" And the \
                 bill: \"evals are serial, so I/O planes are shared per shape class (bill 32 → \
                 20 GB).\" THE PREMISE IS THE CONCURRENCY CONTRACT: sharing is legal BECAUSE \
                 evals are serial — the previous eval's plane contents are dead by construction, \
                 so the bind COPIES over them and memsets nothing (the memset is paid at every \
                 bind under the naive shape). The concurrency rule (\"another side of the same \
                 constraint\" (ane-concurrent-same-function-silent-corruption, A10) owns the \
                 corruption when two evals overlap; THIS owns the footprint win the serial \
                 contract buys. KINSHIPS (adjudicated): dual-bank-scratch-retention-per-round-class \
                 (kernel entries_gpu_138, B379) retains PER-CLASS scratch banks and swaps the \
                 active bank on class flip — THAT separates classes with disjoint row regimes \
                 into banks; THIS shares ONE set of role planes ACROSS classes because the \
                 evals serialize (the axis flips: bank-per-class vs plane-shared-across-classes; \
                 the discriminator is whether the class transitions INTERLEAVE — they do not \
                 here, evals are serial); scratch-bank-isolates-one-shot-operands-from-hot-cache \
                 (kernel) isolates one-shot operands — a residency-class axis, not a shape-class \
                 axis. Regime: accelerator program sets evaluated serially over many shape \
                 classes. ANTI-REGIME: concurrent evaluation of the unit (the planes race — see \
                 A10; give each in-flight eval its own surfaces); shape classes whose lifetimes \
                 overlap (streams/slots — per-slot planes, then share across shapes within the \
                 slot). {ANNOTATION}. Sources: {MLXS} (ANE prefill rules, the I/O planes bullet); \
                 the bill: {MLXSG} (\"The share 0.35 'tiling cliff' was every eval failing\")."
            )),
        },

        // ── Batch 401 — the procedure-bank wrong-API-twin (the swallowed-  ──
        // ── slowdown law; Research 434's staged candidate #1, executed)    ──
        AneRule {
            rule_id: "ane-procedure-bank-wrong-symbol-api-swallowed-slowdown".to_string(),
            ane_concept: "a capability query that answers a DEFAULT (0 / empty) instead of \
                          erroring converts a functional break into a silent perf loss: resolve \
                          per-procedure symbol indices from the OWNER object (the in-memory \
                          wrapper is not a subclass of the model carrying the selectors), \
                          require the returned count, and refuse a multi-procedure bank BY NAME \
                          when the capability is unreachable — never degrade into identity \
                          indices that serve only procedure 0"
                .to_string(),
            trigger: "an accelerated-device program bank (N > 1 procedures sharing one weight \
                      buffer, each its own procedureIndex) whose host resolves per-procedure \
                      I/O symbol indices through a selector on the wrapper object — especially \
                      a twin spelling that answers 0/an empty array for every procedure — or \
                      falls back to the identity mapping when the query cannot answer"
                .to_string(),
            buggy_code: r#"// NAIVE: the symbol query rides the wrapper the host happens to hold.
// The twin selector answers 0 for every procedure instead of erroring,
// so the code falls back to identity indices 0..count-1 — which serve
// procedure 0 and fail EVERY other one. The GPU recompute absorbs each
// failure, so the break reads as 'the bank is slow', not 'the bank is
// broken': the only observable is the failure counter.
struct AneInMemoryModel {
    model: Option<AneModel>, // the wrapper OWNS the model; it is NOT one
}

impl AneInMemoryModel {
    fn symbol_indices(&self, proc: usize, count: usize) -> Vec<usize> {
        // wrong twin on the wrong receiver: answers 0, never errors
        match input_symbol_indices_for_procedure(proc) {
            Some(v) if v.len() == count => v,
            _ => (0..count).collect(), // identity: right for proc 0, wrong for > 0
        }
    }
}

fn input_symbol_indices_for_procedure(_proc: usize) -> Option<Vec<usize>> {
    Some(Vec::new()) // the swallowed-slowdown shape: a default, not an error
}"#
                .to_string(),
            fixed_code: r#"// FIXED: resolve from the capability's OWNER (unwrap the wrapper
// first — the right selector on the wrong receiver is unreachable, not
// wrong); require the returned count to match; and when the capability
// is unreachable for a shape that cannot work without it, refuse the
// create BY NAME so the caller's split ladder walks down to banks of one.
struct AneInMemoryModel {
    model: Option<AneModel>,
}

impl AneInMemoryModel {
    fn inner_model(&self) -> Option<&AneModel> {
        self.model.as_ref() // the selectors live on the model, not the wrapper
    }

    fn has_symbol_api(&self) -> bool {
        self.inner_model().is_some() // query the owner, never the wrapper
    }

    fn symbol_indices(&self, proc: usize, count: usize) -> Option<Vec<usize>> {
        let model = self.inner_model()?;
        let v = model.symbol_indices_for_procedure(proc)?;
        (v.len() == count).then_some(v) // count-validated before use
    }
}

fn create_bank(procs: &[Proc], m: &AneInMemoryModel) -> Result<Handle, String> {
    // a bank of one is fine on identity; a bank of N > 1 without the
    // capability is refused BY NAME — the swallowed-slowdown posture is
    // the defect this gate exists to prevent
    if procs.len() > 1 && !m.has_symbol_api() {
        return Err(format!(
            "exposes no per-procedure symbol indices, so a bank of {} cannot be dispatched",
            procs.len()
        ));
    }
    Ok(Handle::new(procs, m))
}

struct AneModel;

impl AneModel {
    fn symbol_indices_for_procedure(&self, _proc: usize) -> Option<Vec<usize>> {
        None
    }
}

struct Proc;

struct Handle;

impl Handle {
    fn new(_procs: &[Proc], _m: &AneInMemoryModel) -> Self {
        Self
    }
}"#
                .to_string(),
            family: AneFamily::Lifecycle,
            notes: Some(format!(
                "THE MEASURED CLASS, verbatim (docs/reference.md:847): \"symbol indices READ \
                 from `procedureInfoForProcedureIndex:` on the `_ANEModel` behind `-model` \
                 (NOT `inputSymbolIndicesForProcedureIndex:`, which answers 0 and fails every \
                 procedure >0 as a swallowed slowdown; `eval_failures` is the tell).\" And the \
                 bill (lib/ane/ane_bridge.m:302-307): \"a bank's procedures do NOT share one \
                 symbol numbering — the identity mapping serves procedure 0 and fails EVERY \
                 other one with a bare \"Program Inference error\" (measured 2026-08-20: 200 \
                 of 252 evals dead on a 42-procedure bank).\" THE RECEIVER TRAP (:307-311): \
                 \"The selectors live on `_ANEModel`, and `_ANEInMemoryModel` is NOT a subclass \
                 of it (checked: `instancesRespondToSelector:` is NO) — it OWNS one, reachable \
                 through its `-model` accessor once the net is loaded.\" THE FAIL-CLOSED GATE \
                 (:335-341 + :580-585): \"A bank of more than one procedure CANNOT be served \
                 without it — identity indices make every procedure past the first fail at \
                 eval, which reads as a slow offload rather than a broken one — so the create \
                 is refused by name and the caller's split ladder walks down to banks of \
                 one.\" THE SILENCE CONTRACT (tests/test_ane_prefill.sh:120-122): \"A failed \
                 eval never fails the REQUEST — the seam recomputes that chunk on the GPU — \
                 so the only evidence is this line. Silence here is the contract.\" And the \
                 misattribution it produced (docs/gotchas/engine-mlx.md:759-762): \"identity \
                 indices made 200 of 210 evals fail into the GPU fallback, reading as 'banks \
                 cost 23%'.\" DECISION CONTENT: this is a PARTIAL zero — procedure 0 succeeds \
                 under identity indices, so a single-procedure smoke arm reads green; the \
                 capability path must be exercised per-procedure (N > 1) before any bank arm \
                 claims success, and the failure counter must sit beside the success signal \
                 (/props per-unit evals + eval_failures, asserted zero in every test arm) \
                 because the request path is contractually silent. KINSHIPS (adjudicated): \
                 degenerate-output-invalidates-throughput-claim (rust_perf entries_84) owns \
                 the WRONG-OUTPUT axis (degraded text invalidates the claim) — THIS ships \
                 correct outputs (every failed eval is recovered by an exact GPU recompute) \
                 and only the claim of acceleration is false: a capability-boundary failure \
                 wearing a perf-regression costume; the kernel fail-open family (gpu_24, \
                 gpu_50) fails OPEN because the query's subject is a MEASUREMENT — THIS \
                 refuses fail-CLOSED because the subject is a LOAD-BEARING CAPABILITY the \
                 dispatch cannot work without (the polarity flips with the subject); \
                 ane-int8-matmul-shape-silent-wrong-gate owns silent-WRONG (bad data, no \
                 error — host-reference gate) and ane-row-pitch-grid-refused-at-plan-time \
                 owns silent-FAIL (compiles, then every eval errors LOUD) — THIS owns \
                 silent-DEGRADE: right data, wrong device, no error ever reaches the caller; \
                 silent-zero-launch-row-chunked-past-grid-z-ceiling (kernel gpu_137/138) is \
                 a launch doing NO work — THIS is a PARTIAL zero. Regime: multi-procedure \
                 program banks served through an exact-but-slower recovery path. \
                 ANTI-REGIME: a procedure that genuinely takes zero inputs (the empty index \
                 array IS the answer); single-procedure programs where identity indices are \
                 the contract (the refusal is gated on procedure_count > 1 at the source, \
                 ane_bridge.m:582); postures where unavailability is already typed and \
                 surfaced. FACE (Batch 402, the capability-nil fail-safe twin, count-neutral): a
                 type-erased capability seam must distinguish ABSENT from ZERO — the
                 contract-seam twin from the same delta (mlxfast-bonsai2-27b-engine @
                 0c7c3923, MTPContractsV2.swift:136-138: \"nil means compatibility cannot be
                 proven and must fail safe to plain decode\"; the capability key is the
                 ObjectIdentifier of the EXACT owner instance, :123-125, so a type-erased
                 wrapper \"answers at runtime\" :128-130) — compose: resolve from the owner,
                 refuse by name when unreachable (this rule), and when the seam DOES answer,
                 the answer key is instance identity, never type identity. {ANNOTATION}.
                 Sources: {MLXS} (docs/reference.md:847, the \
                 procedure-bank bullet) + {MLXSG} (the eval-fallback misattribution) — \
                 quotes re-verified at the pin at this batch's T0. FACE (Batch 515 / Plan 491 / Research 515, \
                 count-neutral face on ane-procedure-bank-wrong-symbol-api-swallowed-slowdown — the \
                 FAMILY-MEMBER completeness extension, the amendment-1 kin folded onto its kin-host): \
                 a distribution-signature classifier (~99% negatives) must probe EVERY member carrying \
                 the signature — the MTP delta-norm probe reads all seven norms the head owns because \
                 'the wide pre_fc norms run ~99%, so EVERY norm the head owns is probed' \
                 (src/sdk/spec/mtp/mtp.zig:1322-1333, the seven-key probes list), and the old \
                 three-key probe is the measured miss: a raw-HF head slipped it at 0-1% negatives on \
                 the probed subset (under the 5% bar) while the unprobed pre_fc norms ran ~99% and the \
                 head loaded unfolded (~0% acceptance, docs/gotchas/engine-mlx.md:298-300); the \
                 in-source test names the law — 'mtp: delta detection probes the wide pre_fc norms a \
                 tight-gamma head hides behind' (:3998, its comment 'the three keys the old probe read \
                 all stay under the negative bar'). Kin re-justified as a face, own shape re-stated per \
                 the verdict amendment: the host owns the swallowed-slowdown law (a wrong default answer \
                 converts a break into a silent loss, refused by name); this face is the same completeness \
                 discipline one axis over — not which API the query calls, but how MANY members a \
                 negative-rate classifier must sample before its negative is evidence. Sources: {MLXS} \
                 (src/sdk/spec/mtp/mtp.zig + docs/gotchas/engine-mlx.md at 00687aa, quotes re-verified \
                 this batch)."
            )),
        },
        // ── Batch 445 (Plan 434 / Research 467) — the ane-cgtools direct-framework
        // wave: computer-graphics-tools/ane @ 319b2cba (MIT; the layer BELOW uzu's
        // exp/ane — the family's 6th source). 7 rules + 5 count-neutral faces on
        // their OWNERS; the fail-closed framing VERIFIED at T0b in amended form
        // (graph-layer typed Unsupported* refusals + memoized fail-closed probes;
        // IrError::Lowering itself is a DEAD variant — zero construction sites —
        // and no rule cites it).
        // ── A1 (A− LEAD) — the caller-mutable weight surface ──────────────
        AneRule {
            rule_id: "iosurface-variable-weights-mutable-without-recompile".to_string(),
            ane_concept: "a variable weight binds the CALLER's storage by surface id — the CPU \
                          rewrites the surface bytes between runs and the next execution reads \
                          the new bytes with no recompile; bind time refuses undersized or \
                          misaligned storage, the access registry excludes a concurrent submit, \
                          and exactness is proven (to_bits outputs, the weight surface \
                          re-read, a decoy unbound surface proving edit isolation)"
                .to_string(),
            trigger: "weights that must change between inference runs on a fixed-function \
                      accelerator — an adapter hot-swap, a control-loop coefficient update — \
                      where the current path recompiles the model or copies weights INTO the \
                      graph per update"
                .to_string(),
            buggy_code: r#"// NAIVE: every coefficient update recompiles the model (seconds, per
// update) or copies the weights INTO the graph, so the accelerator holds
// a stale private copy nobody can reach. The control loop pays the
// compile per tick, and the 'updated' weights the host wrote are never
// the weights the next run reads.
struct HotSwapModel;

impl HotSwapModel {
    fn update_weights(&mut self, weights: &[F16]) -> Result<(), String> {
        self.recompile_with_weights(weights) // the whole model, again
    }

    fn recompile_with_weights(&mut self, _w: &[F16]) -> Result<(), String> {
        Err("compile".into()) // seconds per update; called per tick
    }

    fn run(&self) -> Result<Vec<u32>, String> {
        Ok(vec![0u32; 4]) // reads the graph's own stale copy
    }
}

#[repr(transparent)]
#[derive(Clone, Copy)]
struct F16(u16);
"#
                .to_string(),
            fixed_code: r#"// FIXED: the variable weight binds the CALLER's storage by surface
// id — constant_bytes == 0 proves the model copied nothing — so the CPU
// rewrites the surface bytes between runs and the next execution reads
// the new bytes. Bind time refuses undersized or misaligned storage;
// the shared access registry excludes a concurrent submit; exactness
// is proven, not assumed.
struct HotSwapModel {
    surface_id: u64,
}

struct BoundWeights {
    surface_id: u64,
    byte_len: usize,
}

enum BindError {
    AllocationTooSmall { required: usize, available: usize },
    Misaligned(usize),
}

fn bind_weights(
    surface_id: u64,
    base: usize,
    byte_len: usize,
    dtype_width: usize,
) -> Result<BoundWeights, BindError> {
    let required = required_allocation();
    if byte_len < required {
        return Err(BindError::AllocationTooSmall { required, available: byte_len });
    }
    if base % dtype_width != 0 {
        return Err(BindError::Misaligned(dtype_width));
    }
    Ok(BoundWeights { surface_id, byte_len })
}

fn required_allocation() -> usize {
    4096
}

impl HotSwapModel {
    // rewrite the bound surface in place; no recompile, no copy
    fn update_weights(&mut self, _w: &[F16]) -> Result<(), String> {
        Ok(())
    }

    fn run(&self, registry: &AccessRegistry) -> Result<Vec<u32>, String> {
        let _lease = registry.acquire(self.surface_id)?; // submit excluded until released
        Ok(vec![0u32; 4]) // reads the CURRENT surface bytes
    }
}

struct AccessRegistry;

impl AccessRegistry {
    fn acquire(&self, _id: u64) -> Result<Lease, String> {
        Ok(Lease)
    }
}

struct Lease;

#[repr(transparent)]
#[derive(Clone, Copy)]
struct F16(u16);
"#
                .to_string(),
            family: AneFamily::Serving,
            notes: Some(format!(
                "THE LAW (examples/mutable_matmul.rs + tensor_data.rs + memory_ops.rs, byte-verified \
                 at the pin): a variable weight binds the CALLER's IOSurface-backed storage by \
                 surface id — the example asserts `constant_bytes == 0` (the model copied nothing) \
                 and proves identity by `variable_data(&w)?.surface().surfaceID()` equality; the \
                 graph-layer doc is the law verbatim: 'A variable stored in the caller's \
                 IOSurface-backed data (Float16, Int8 or UInt8), which the CPU can read and rewrite \
                 between runs.' The CPU rewrites the surface bytes between executions and the next \
                 run reads the new bytes — no recompile, no copy. BIND-TIME GATES (tensor_data.rs): \
                 capacity ≥ the spec's allocation (typed AllocationTooSmall{{required, available}}) \
                 and the base address a multiple of the dtype's byte width (typed Misaligned(dtype)). \
                 RACE EXCLUSION: the request acquires the shared access registry BEFORE submit \
                 (`let _leases = self.acquire()?;`) — a concurrent rewrite of the same surface \
                 cannot interleave with an in-flight execution. EXACTNESS DISCIPLINE (the example's \
                 proof, not an assumption): every output compared to_bits; the weight surface \
                 re-read post-run and byte-checked ('weights changed' assertion); a DECOY unbound \
                 surface written 0xff proving edit isolation — rewriting the bound surface moved \
                 nothing else. KINSHIP (never merge): compose vs kernel gpu_04 \
                 `host-cache-immutable-device-weights` — the OPPOSITE pole: that owns immutable \
                 operands bound once and copied by the host; THIS owns caller-mutable storage the \
                 accelerator reads in place. LANE INTEL (recorded-not-filed per the verdict): this \
                 is THE on-device hot-swap reference design — the missing mechanism under \
                 riir-engine's lora_hot_swap / sst_merge_admission on ANE devices: swap adapter \
                 bytes on a bound surface, no recompile, exactness provable. REGIME: fixed-function \
                 accelerator weights that must change between runs. ANTI-REGIME: truly static \
                 weights (bind once as constants — the weight-blob dedup + constant-bytes census \
                 plane); runtimes with no caller-addressable storage (the host-side budget/recycle \
                 law of ane-host-output-pool-unbounded-call-bound is the fallback). {ANNOTATION}. \
                 FACE (Batch 601, Plan 595 / Research 601, count-neutral — the CUDA-upload-ring SIBLING of the mutable-weights law): jundot/omlx tag v0.8.9 @ \
                 7053ba8ec993290e17856c317e184a20a4a016f7 (Apache-2.0; clone `.raw/omlx`, checkout verified at the pin THIS batch; PR #6925's CUDA helper) — the rotating \
                 upload-buffer ring's `take()` rebinds a held layer's parameters IN PLACE (`array[...] = weights` over the layer object's own arrays, streaming.py:325-342), the docstring \
                 verbatim 'The layer object stays, and with it the kernels it takes.' — the Metal/CUDA mirror of THIS rule's IOSurface law (rewrite the bound storage between runs, no recompile, the \
                 object + its compiled kernels survive the rotation; `next_turn()` recycles buffers, `free_weights` zeroes in place keeping shapes). The exactness guard is the same discipline \
                 as THIS rule's to_bits proof: `begin()` re-reads every upload buffer's GPU address and refuses loud on drift — 'reading an upload buffer on the CPU moved it' \
                 (RuntimeError, streaming.py:223-224) — rewrite-by-surface-id is safe ONLY while the storage did not silently move. Sources: {ANE_CG} (examples/mutable_matmul.rs:76,81-83,118-123; \
                 src/tensor_data/tensor_data.rs:66-77; src/request.rs:93; \
                 src/ops/memory_ops.rs variable_with_tensor_data doc)."
            )),
        },
        // ── A2 (A−) — sourceless-only value identity ──────────────────────
        AneRule {
            rule_id: "cse-admits-sourceless-ops-only".to_string(),
            ane_concept: "value identity — and therefore legal common-subexpression reuse — is \
                          provable ONLY for operations with no tensor inputs; identical \
                          shape/rank/dtype is NOT value equality while any op can read state or \
                          observe ordering; constants qualify through full data-byte equality"
                .to_string(),
            trigger: "an IR or pass pipeline that dedups or reuses computed values keyed on \
                      operation + attributes + output shape while the op vocabulary contains \
                      state-reading or order-sensitive ops"
                .to_string(),
            buggy_code: r#"// NAIVE: the pass dedups computed values keyed on operation +
// attributes + output shape. A state-reading op (read_state-class) is
// NOT a pure function of its shape — two state reads at the same shape
// return DIFFERENT values at different points of the program, and the
// cache folds them into one slot.
#[derive(PartialEq, Eq, Hash, Clone)]
struct Key {
    op: &'static str,
    shape: [usize; 4],
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Slot(usize);

#[derive(Default)]
struct ValueCache {
    seen: Vec<(Key, Slot)>,
}

impl ValueCache {
    fn intern(&mut self, op: &'static str, shape: [usize; 4], _inputs: &[Slot]) -> Slot {
        let key = Key { op, shape };
        if let Some((_, slot)) = self.seen.iter().find(|(k, _)| k == &key) {
            return *slot; // shape alone: the state read is folded
        }
        let slot = Slot(self.seen.len());
        self.seen.push((key, slot));
        slot
    }
}
"#
                .to_string(),
            fixed_code: r#"// FIXED: value identity is provable ONLY for operations with no
// tensor inputs; identical shape/rank/dtype is NOT value equality while
// any op can read state or observe ordering. Constants qualify through
// FULL data-byte equality.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Slot(usize);

enum Leaf {
    Builtin {
        op: &'static str,
        shape: [usize; 4],
        inputs: Vec<Slot>,
    },
    Constant {
        shape: [usize; 4],
        bytes: Vec<u8>,
    },
}

fn same_value(a: &Leaf, b: &Leaf) -> bool {
    match (a, b) {
        (
            Leaf::Constant { shape: sa, bytes: ba },
            Leaf::Constant { shape: sb, bytes: bb },
        ) => sa == sb && ba == bb, // constants: full byte equality
        (
            Leaf::Builtin { op: oa, shape: sa, inputs: ia },
            Leaf::Builtin { op: ob, shape: sb, inputs: ib },
        ) => {
            // the admission gate: BOTH sides must be sourceless — a
            // state-reading op may return a different value at a different
            // point of the program even at the same shape
            ia.is_empty() && ib.is_empty() && oa == ob && sa == sb
        }
        _ => false,
    }
}
"#
                .to_string(),
            family: AneFamily::GraphShape,
            notes: Some(format!(
                "THE LAW (src/ir/op.rs same_value, byte-verified at the pin): the Builtin arm \
                 requires `a.inputs.is_empty() && b.inputs.is_empty()` alongside the one-output, \
                 shaped, operation/attributes/blobs equality — identical shape/rank/dtype alone is \
                 NOT value identity, because an op that reads a tensor may be order- or \
                 state-sensitive (the read_state-class exists in the same vocabulary); Constants \
                 qualify via FULL data-byte equality (`a.data == b.data`). THE FIX-SPACE: gate \
                 CSE/value-dedup admission on 'no operand can carry state or ordering' — never \
                 dedup on shape alone. DEDUP (research 467, re-verified at landing HEAD): zero \
                 owners — the rust_perf 'alias' hits are fxhashmap iterator invalidation (a \
                 different class), the CSE-vocabulary hits in kernel/rust_perf are fusion-family \
                 mentions (common-subexpression language, no state-aware admission law), zero ane \
                 hits. KINSHIP: the complement of ane-fixed-window-mask-stateless-streaming (that \
                 owns the RUNTIME streaming face — stateless windows; THIS owns the IR-value-identity \
                 face — which values may be shared at all). REGIME: IRs whose op vocabulary can \
                 observe external state or ordering. ANTI-REGIME: pure-op IRs where shape-keyed \
                 dedup is sound (the gate is vacuously true there — carrying it is still free). \
                 {ANNOTATION}. Sources: {ANE_CG} (src/ir/op.rs:43-63)."
            )),
        },
        // ── B1 (B+, condition a) — emitter-grammar hex literals ───────────
        AneRule {
            rule_id: "exact-fp16-hex-literal-emission".to_string(),
            ane_concept: "an emitter generating text for a downstream parser must narrow to the \
                          target precision FIRST and serialize THAT exact value as hex positional \
                          (zero special-cased) — reconstruction then never depends on the \
                          target's decimal rounding; a decimal literal of the wider type rounds \
                          twice and can land one ulp off"
                .to_string(),
            trigger: "generated kernel/graph/program text carrying numeric literals whose \
                      consumer parses at a narrower precision than the emitter's working type — \
                      string-compiled kernels, MIL-class graph text, config emission"
                .to_string(),
            buggy_code: r#"// NAIVE: the emitter serializes the f32 working value as decimal
// text and lets the target parser narrow it. The value rounds TWICE
// (f32 -> decimal -> f16, the second rounding inside the target's
// decimal parser), and can land one ulp off the value the emitter
// held — the parity fixture then fails only at that literal, and only
// on the target whose decimal parser rounds differently.
fn emit_scalar(out: &mut String, v: f32) {
    out.push_str(&format!("{v}")); // decimal: the target rounds it again
}
"#
                .to_string(),
            fixed_code: r#"// FIXED: narrow to the target precision FIRST, then serialize
// THAT exact value as hex positional so the target's parser
// reconstructs bit-identical f16 — hex mantissa digits are exact
// fractions and the exponent is a power of two, so no correctly-rounded
// decimal parser is needed on the far side. Zero is special-cased
// ('0x0p+0'): the general path's exponent formatting is not defined for it.
fn emit_f16_scalar(out: &mut String, v: f32) {
    let narrowed = F16::from_f32(v); // narrow FIRST: one rounding, owned here
    out.push_str(&hex_positional(narrowed));
}

struct F16(u16);

impl F16 {
    fn from_f32(v: f32) -> F16 {
        F16(narrow_bits(v))
    }

    fn to_f32(self) -> f32 {
        widen_bits(self.0)
    }
}

fn hex_positional(v: F16) -> String {
    if v.to_f32() == 0.0 {
        return "0x0p+0".to_string(); // the zero special case
    }
    let f = v.to_f32();
    let exp = f.abs().log2().floor() as i32;
    let mantissa = f / 2.0_f32.powi(exp);
    format!("0x{mantissa:.4}p{exp:+}")
}

fn narrow_bits(_v: f32) -> u16 {
    0
}

fn widen_bits(_b: u16) -> f32 {
    0.0
}
"#
                .to_string(),
            family: AneFamily::Numerics,
            notes: Some(format!(
                "THE LAW (src/ir/mil_emitter.rs, byte-verified at the pin): constants narrow to \
                 the target precision FIRST (half::f16::from_f32), then serialize THAT exact value \
                 as hex positional (`0x1.<mantissa>p<exp>`, zero special-cased `0x0p+0`) so the \
                 target's parser reconstructs bit-identical fp16 — a decimal literal of the wider \
                 type rounds twice (f32→decimal→fp16) and can land one ulp off. THE MIL CLASS IS \
                 THE PRE-REGISTERED GRADUATION SURFACE: gpu_83's tunazip rider pre-registered \
                 'the string-compiled JIT-kernel class' — source text handed to a runtime compiler \
                 that never sees the host's flags — as the graduation trigger; the MIL emitter IS \
                 that class (the text feeds `modelWithMILText:`). ADJUDICATION (reviewer condition \
                 a, SURVIVED): the sink difference holds — gpu_83's rider owns source-level \
                 hex-float literals as CONTRACTION-avoidance authoring practice (constants written \
                 so two compilers parse identical bits), entries_88 reference-round owns the \
                 reference-parity CONSTRUCTION of one rounding decision, gpu_13's `0x1.715476p+0` \
                 hits are in-source magic-anchor constants; THIS owns the EMITTER-GRAMMAR axis — \
                 generator code producing parser-exact text for a TARGET's parser, with the \
                 narrow-first step the source-authoring faces never carry. Cited in-rule, never \
                 merged. REGIME: emitters generating text consumed at narrower precision. \
                 ANTI-REGIME: source-level constant authoring (gpu_13/gpu_83's planes); text whose \
                 consumer parses at the emitter's own width. {ANNOTATION}. Sources: {ANE_CG} \
                 (src/ir/mil_emitter.rs:662-678,647,655)."
            )),
        },
        // ── B2 (B+, condition b) — plan-time finite preservation ──────────
        AneRule {
            rule_id: "fp16-narrowing-finite-preservation-gate".to_string(),
            ane_concept: "a plan-time constant-narrowing gate refuses ONLY when a finite input \
                          becomes non-finite (overflow to inf) — the gate asks 'is the value \
                          representable', not 'is it exact'; rounding and subnormal flush pass \
                          silently, and a blanket exactness bar is the over-refusal that gets \
                          the gate deleted — after which nothing refuses the overflow"
                .to_string(),
            trigger: "converting constant/weight data to a narrower float at plan/load time — \
                      with either no overflow check (inf poisons the program silently) or a \
                      blanket exactness bar whose over-refusal invites silencing"
                .to_string(),
            buggy_code: r#"// NAIVE: constants narrow at plan time with no representability
// gate. The large constant (1e30) narrows to infinity — a FINITE input
// became NON-FINITE — and the poisoned program compiles fine and serves
// wrong numbers downstream. Nothing names the value or the dtype.
fn narrow_constants(values: &[f32]) -> Vec<F16> {
    values.iter().map(|v| F16::from_f32(*v)).collect() // 1e30 -> inf, silently
}

struct F16(u16);

impl F16 {
    fn from_f32(_v: f32) -> F16 {
        F16(0)
    }
}
"#
                .to_string(),
            fixed_code: r#"// FIXED: the gate refuses ONLY the overflow class — a finite
// input whose narrowing is non-finite — typed with the offending dtype.
// Precision loss (rounding, subnormal flush) passes silently: the gate
// asks 'is the value representable', not 'is it exact'. The blanket
// exactness bar is the anti-gate: its over-refusal gets it deleted,
// and the deleted gate refuses nothing.
enum NarrowError {
    InvalidValue(&'static str),
}

struct F16(u16);

impl F16 {
    fn from_f32(_v: f32) -> F16 {
        F16(0)
    }

    fn is_finite(self) -> bool {
        true
    }
}

fn narrow_constants(values: &[f32]) -> Result<Vec<F16>, NarrowError> {
    values
        .iter()
        .map(|v| {
            let n = F16::from_f32(*v);
            if v.is_finite() && !n.is_finite() {
                return Err(NarrowError::InvalidValue("fp16")); // overflow only
            }
            Ok(n)
        })
        .collect()
}
"#
                .to_string(),
            family: AneFamily::Numerics,
            notes: Some(format!(
                "THE LAW (src/ir/weight_blob.rs + value.rs, byte-verified at the pin): the \
                 plan-time fp32→fp16 conversion gate refuses ONLY when a finite input becomes \
                 non-finite — `v.is_finite() && !half::f16::from_f32(v).is_finite()` → typed \
                 Err(InvalidValue(\"fp16\")) naming the dtype. Precision loss (rounding, subnormal \
                 flush) passes silently: the gate asks 'is the value representable', never 'is it \
                 exact'. THE ANTI-GATE: a blanket exactness bar refuses benign rounding, users \
                 silence it, and the silenced gate refuses nothing — the narrow overflow gate \
                 survives because it never refuses benignly. ADJUDICATION (reviewer condition b, \
                 SURVIVED): compose, never merge — the two owned fp16 rules (\
                 ane-fp16-norm-pow2-prescale-overflow, ane-fp16-range-scale-folds-into-linear-operand) \
                 own COMPUTE-side overflow transforms (prescale/fold placement for values already \
                 IN the program); THIS owns PLAN-TIME admission of constant data. ANTI-REGIME: \
                 activation-time narrowing, where refusal is impossible and the remedy IS a \
                 prescale transform (the owned rules' pole). REGIME: plan/load-time constant \
                 narrowing lanes (weight blobs, declared constants). {ANNOTATION}. Sources: \
                 {ANE_CG} (src/ir/weight_blob.rs:41-47; src/ir/value.rs:24,38-39). FACE (Batch 474 T2 / \
                 Plan 452 / Research 486 — PcificLtd/perence @ 72e5739f161b5900a9305ee667d2bcfee42be761, MIT, \
                 T0 re-clone 2026-12-08 HEAD == pin, quotes byte-verified at the pin — the RUNTIME per-op \
                 instance of this gate's axis, count-neutral): where the backend offers two narrow types \
                 the activation dtype is chosen BY THE OP'S OUTPUT ENVELOPE, verbatim \
                 (qwen4_sm120_v28_decode.cuh:5-6): 'SwiGLU outputs above 65,504 overflow FP16; BF16 keeps \
                 the FP32 8-bit exponent, so +-1e5 spikes lose only 2^-9 relative precision and never \
                 clip.' — the same finite-preservation question this gate asks at plan time (refuse \
                 finite-becomes-non-finite), asked at RUN time per op where refusal is impossible and the \
                 remedy is the dtype swap: BF16's 8-bit exponent keeps the SwiGLU spike range \
                 representable where FP16's 5-bit exponent clips to inf. The ANTI-REGIME clause names \
                 activation-time narrowing with prescale as the remedy; this instance adds the SECOND \
                 remedy beside prescale — narrow-type selection by output envelope (a swap, not a scale). \
                 Compose, never a second owner."
            )),
        },
        // ── B3 (B+, condition c) — the FFI tri-state (ONE rule + ONE face) ─
        AneRule {
            rule_id: "objc-exception-boundary-tri-state-typed".to_string(),
            ane_concept: "a call into an exception-throwing foreign runtime is a TRI-STATE — \
                          value, thrown exception, failed-without-exception — and all three are \
                          typed; a foreign failure without a catchable exception must never fold \
                          into success or into the exception arm (the unwrap_or arm is \
                          load-bearing)"
                .to_string(),
            trigger: "an FFI/Objective-C/COM-style boundary where the callee reports failure \
                      through an out-error pointer AND may throw, and the wrapper maps the \
                      outcomes onto fewer than three arms"
                .to_string(),
            buggy_code: r#"// NAIVE: the foreign call answers Bool and the wrapper folds BOTH
// failure modes (the callee's out-error pointer AND a thrown exception
// the runtime delivers) onto fewer arms. The thrown exception's message
// is lost into the generic arm, and a failure with NO catchable
// exception unwraps a null error pointer — the crash hides which of the
// three outcomes happened.
fn compile_program(mil: &str) -> Result<Handle, String> {
    let ok = foreign_compile(mil, &mut null_error());
    if ok {
        Ok(Handle)
    } else {
        // the exception (if any) is never read; a null error panics here
        Err(read_error_or_panic())
    }
}

fn foreign_compile(_mil: &str, _err: *mut *mut NSError) -> bool {
    false
}

fn null_error() -> *mut NSError {
    std::ptr::null_mut()
}

fn read_error_or_panic() -> String {
    String::new()
}

struct NSError;

struct Handle;
"#
                .to_string(),
            fixed_code: r#"// FIXED: the boundary is a TRI-STATE and all three arms are
// typed: Some(exception) -> the exception arm carrying its message;
// None -> the foreign-failure arm (the unwrap_or is LOAD-BEARING — a
// failure without a catchable exception never folds into success or
// into the exception arm); the Bool twin maps true -> Ok, a retained
// error -> the mapped error, and a NULL error -> the typed fallback.
enum CompileError {
    CompilerException { message: String },
    CompilerFailed,
}

fn compile_program(mil: &str) -> Result<Handle, CompileError> {
    let mut error: *mut NSError = std::ptr::null_mut();
    if foreign_compile(mil, &mut error) {
        return Ok(Handle);
    }
    let thrown = catch_exception(); // Option<String>: the caught exception
    match thrown {
        Some(message) => Err(CompileError::CompilerException { message }),
        None => Err(CompileError::CompilerFailed), // the load-bearing arm
    }
}

fn foreign_compile(_mil: &str, _err: *mut *mut NSError) -> bool {
    false
}

fn catch_exception() -> Option<String> {
    None
}

struct NSError;

struct Handle;
"#
                .to_string(),
            family: AneFamily::Lifecycle,
            notes: Some(format!(
                "THE LAW (src/ir/compiler_exception.rs + error.rs, byte-verified at the pin; the \
                 SECOND instance src/apple_neural_engine/ane_client.rs `with_error`): the FFI \
                 boundary into an exception-throwing runtime is a TRI-STATE — value, thrown \
                 exception, failed-without-exception — and all three are typed: catch_native maps \
                 Some(exception) → CompilerException{{message}}, None → CompilerFailed (the \
                 unwrap_or arm is LOAD-BEARING: a foreign failure without a catchable NSException \
                 must never fold into success or into the exception arm); the Bool-result twin \
                 maps true → Ok, a retained error → the mapped error, and a NULL error → the \
                 typed fallback (EvaluationFailed) — never a panic on the null pointer. FACE \
                 (Batch 445, capability-probe-fail-closed-negative-cached, folded in-notes — ONE \
                 rule + ONE face per the verdict): the private-framework capability probe is the \
                 face — `static AVAILABILITY: OnceLock<Result<(), E>>` memoizes INCLUDING THE \
                 FAILURE (first caller gets the typed error, later callers the same error without \
                 re-probing), class/selector names obfuscated, duck-typed responds-to gates before \
                 any unchecked cast, and every failure names the exact missing class/selector — \
                 the same FFI-availability plane, the probe half of the boundary. ADJUDICATION \
                 (reviewer condition c, SURVIVED as ONE rule + ONE face): vs sec \
                 probe-unknown-tri-state — adjacent genus, DIFFERENT sink: sec owns probe VERDICTS \
                 (an API outage must not fold into the negative verdict, the consumer-side \
                 security probe); THIS owns foreign CALL outcomes (a failure without a catchable \
                 exception must not fold into success or into the exception arm, the \
                 wrapper-side FFI boundary). entries_87's R3 tri-state serving-gate face (\
                 passed/abstained/unevaluated) is the third plane, cited not merged. REGIME: any \
                 exception-throwing foreign runtime reached through a Bool + out-error boundary. \
                 ANTI-REGIME: Rust-native Result boundaries (Result already carries the arms). \
                 {ANNOTATION}. Sources: {ANE_CG} (src/ir/compiler_exception.rs:22-28; \
                 src/ir/error.rs:6-9; src/apple_neural_engine/ane_client.rs with_error; \
                 src/apple_neural_engine/availability.rs). FACE (Batch 622, Plan 614 / Research 618 — the                  process-once LATCH instance beside the B445 negative-cache face above, count-neutral, HKV                  HorizonKV @ 29b30469 MIT, verified at the pin): `_NOFILE_BUMPED` (l4_archive.py:32 +                  :34-45; qwen4_hkv.py:45 `_ensure_nofile`) gates the RLIMIT_NOFILE bump on a module-global                  bool set TRUE even on the FAILURE path — the probe runs at most once per process, later                  calls return immediately, and the failure is MEMOIZED exactly like the OnceLock probe                  above (the difference is the medium: a static bool vs OnceLock carrying the typed                  result); the swallow-on-failure arm is the F2 face this batch lands on the sec                  probe-unknown-tri-state host. The family kin: vrooom's probe-memo (gpu_148) and                  entries_127's per-thread shadow — the same amortize-the-side-effect-once law at process                  grain. Compose, never merge."
            )),
        },
        // ── T0b RAISER — the graph-identity admission gate ────────────────
        AneRule {
            rule_id: "foreign-tensor-graph-identity-refusal".to_string(),
            ane_concept: "a tensor carries the identity of the graph instance that built it and \
                          every consuming admission checks identity AND slot — a handle from \
                          another builder (or a stale handle from a rebuilt one) refuses typed, \
                          even at the same slot index: identity scopes the id space"
                .to_string(),
            trigger: "a builder/arena/IR whose node handles are plain indices consumed by \
                      construction APIs, where two instances can exchange handles or a stale \
                      handle from a rebuilt instance can be consumed"
                .to_string(),
            buggy_code: r#"// NAIVE: tensor handles are plain slot indices. A second graph
// instance (or the same builder after a reset) reuses slot 3, and an op
// built from the old handle silently reads the NEW graph's slot-3
// tensor — nothing compares where the handle came from.
#[derive(Clone, Copy)]
struct Tensor {
    id: usize,
}

struct GraphState {
    tensors: Vec<Tensor>,
}

impl GraphState {
    fn admit(&self, t: Tensor) -> Tensor {
        // the foreign handle is accepted: only the slot is consulted,
        // and the slot exists in EVERY instance
        self.tensors[t.id]
    }
}
"#
                .to_string(),
            fixed_code: r#"// FIXED: every consuming admission checks the handle's graph
// identity AND the slot: a tensor built by another instance (or a stale
// handle from a rebuilt one) refuses typed, even at the same slot index
// — identity scopes the id space. The identity is minted per instance
// (one process-wide atomic counter, incremented at construction).
#[derive(Clone, Copy, PartialEq)]
struct Tensor {
    id: usize,
    graph_identity: u64,
}

struct GraphState {
    identity: u64,
    tensors: Vec<Tensor>,
}

enum GraphError {
    ForeignTensor,
}

impl GraphState {
    fn check_tensor(&self, t: Tensor) -> Result<(), GraphError> {
        if t.graph_identity == self.identity && self.tensors.get(t.id) == Some(&t) {
            Ok(())
        } else {
            Err(GraphError::ForeignTensor)
        }
    }
}
"#
                .to_string(),
            family: AneFamily::GraphShape,
            notes: Some(format!(
                "THE LAW (src/graph/graph_state.rs check_tensor, byte-verified at the pin): every \
                 consuming admission checks `tensor.graph_identity() == self.identity && \
                 self.tensors.get(tensor.id()) == Some(&tensor)` and refuses typed ForeignTensor \
                 otherwise — a tensor from another graph instance (or a stale handle from a \
                 rebuilt one) is refused even at the same slot index, because identity scopes the \
                 id space. THE IDENTITY MINT (GraphState::default): one process-wide atomic \
                 counter incremented per instance ('graph identity space exhausted' panics only \
                 after a u64 wrap — never reachable in practice). T0b NOTE (the raiser record): \
                 the enforcement site was FOUND at this batch's T0b — the staged \
                 ssa-plan-time-well-formedness-graph-identity candidate's KEEPER half (the \
                 graph-identity admission gate) raises with it; the SSA half stays textbook and \
                 unauthored. DEDUP (re-verified at landing HEAD): gpu_78's 'cross graphs' hit is a \
                 structurally-safe mention (different axis); zero owners of identity-scoped \
                 admission across ane/rust_perf/kernel/sec. REGIME: multi-instance builders, \
                 concurrent construction, rebuild-in-place flows. ANTI-REGIME: single-instance \
                 builders whose type system already scopes handles (the borrow checker IS the \
                 gate). {ANNOTATION}. Sources: {ANE_CG} (src/graph/graph_state.rs:71-77,15-33)."
            )),
        },
        // ── B4 — the zero-copy boundary keeps its storage dtype ──────────
        AneRule {
            rule_id: "buffer-output-refuses-storage-conversion".to_string(),
            ane_concept: "a zero-copy buffer output keeps its STORAGE dtype end to end — any \
                          conversion at the boundary would silently materialize the copy the \
                          zero-copy lane exists to avoid, so it refuses typed; casts are legal \
                          only at explicit tensor-to-buffer transitions, which carry strides and \
                          interleave factors"
                .to_string(),
            trigger: "a zero-copy output path (buffer/surface-backed) whose element type could \
                      be silently converted at emission, or whose API offers dtype conversion \
                      on buffer outputs"
                .to_string(),
            buggy_code: r#"// NAIVE: the buffer output (the zero-copy surface lane) takes a
// dtype conversion at the boundary. The conversion MATERIALIZES a copy
// — the exact cost the zero-copy lane exists to avoid — and nothing
// tells the caller the surface bytes no longer ARE the program's
// output dtype.
#[derive(Debug, Clone, Copy, PartialEq)]
enum DataType {
    Float16,
    UInt8,
}

struct Output {
    storage: DataType,
    convert_to: DataType,
}

fn emit(op: &Output) -> String {
    // the conversion arm: the copy is hidden inside the emitter
    format!("buffer-out dtype={:?} (converted from {:?})", op.convert_to, op.storage)
}
"#
                .to_string(),
            fixed_code: r#"// FIXED: a zero-copy buffer output KEEPS ITS STORAGE TYPE end
// to end — any conversion at the boundary refuses typed, naming the
// transition. Casts are legal only at the explicit tensor<->buffer
// transitions, which carry the strides and interleave factors the copy
// lane needs; Bool's UInt8 storage mapping happens at DECLARATION,
// before the boundary.
#[derive(Debug, Clone, Copy, PartialEq)]
enum DataType {
    Float16,
    UInt8,
    Bool,
}

enum EmitError {
    InvalidProgram(&'static str),
}

enum Op {
    BufferOutput { storage: DataType },
    TensorToBuffer { from: DataType, strides: [usize; 4] },
}

fn emit(op: &Op) -> Result<String, EmitError> {
    match op {
        // no conversion arm exists: the boundary keeps the storage dtype
        Op::BufferOutput { storage } => Ok(format!("buffer-out dtype={storage:?}")),
        Op::TensorToBuffer { from, strides } => {
            let _ = (from, strides); // the DECLARED transition carries the copy lane
            Ok("tensor->buffer transition".to_string())
        }
    }
}

fn declare_bool_output() -> DataType {
    DataType::UInt8 // Bool's storage mapping at declaration, pre-boundary
}
"#
                .to_string(),
            family: AneFamily::GraphShape,
            notes: Some(format!(
                "THE LAW (src/ir/mil_emitter.rs + core/data_type.rs, byte-verified at the pin): a \
                 zero-copy IOSurface buffer output keeps its STORAGE dtype end to end — typed \
                 refusal (`a buffer output keeps its storage type`) on any conversion, because \
                 conversion at the boundary would silently materialize the copy the zero-copy \
                 lane exists to avoid. Casts are legal ONLY at the explicit tensor↔buffer \
                 transitions, which carry strides + interleave factors; Bool's UInt8 storage \
                 mapping happens at DECLARATION, before the boundary. DEDUP: fresh (research 467 — \
                 zero owners). KINSHIP: the zero-copy-row-stride-pads-to-64b face (Batch 445, on \
                 ane-plane-row-pitch-grid-refused-at-plan-time) is the same plane's stride half — \
                 padding legal where invisible (stride); THIS owns the dtype half — conversion \
                 illegal where visible (the boundary dtype). REGIME: zero-copy I/O lanes \
                 (surface-backed outputs). ANTI-REGIME: tensor outputs, where conversion is the \
                 normal lowering. {ANNOTATION}. Sources: {ANE_CG} (src/ir/mil_emitter.rs:148-155, \
                 116-119,424-426; src/core/data_type.rs:21)."
            )),
        },

        // ── Batch 513 (Plan 486 / Research 514) — the omarchy-ane M6 dual-ANE \
        //    wave: the cap-wall aliasing law + the fused gate+up dual-engine stack ──
        // ── R1 (B+ LEAD, condition 1) — a cap read under a SHARED window may be \
        //    aliasing, not the ceiling: the TWO-PART witness ─────────────────
        AneRule {
            rule_id: "ane-cap-wall-window-aliasing-two-part-witness".to_string(),
            ane_concept: "a program/handle ceiling read from repeated failures under a SHARED \
                          resource window may be window aliasing, not the real cap — admit the \
                          raised ceiling only on the TWO-PART witness: the aliased wall MOVES \
                          under isolated per-handle windows AND slot ceiling+1 then fails clean \
                          and typed"
                .to_string(),
            trigger: "an accelerator residency/handle cap derived from repeated retain failures \
                      where programs share one IOVA/memory window, about to be raised in code"
                .to_string(),
            buggy_code: r#"// The cap was read from a sweep where every program mapped into the
// SAME 16 MiB IOVA window: retains collided and the count walled at 16,
// later 116. The host raises ANE_RES_HARD_MAX to 116 and calls it the
// firmware ceiling.
const ANE_RES_HARD_MAX: u32 = 116; // "measured": retains failed past this

fn probe_cap(engine: &Engine, want: u32) -> Result<u32, CapError> {
    let mut retained = 0u32;
    for id in 0..want {
        // every program shares engine.window(0) — collisions read as cap
        if engine.retain_program(id, engine.window(0)).is_err() {
            break; // the alias looks like the ceiling
        }
        retained += 1;
    }
    Ok(retained)
}

struct CapError;

struct Engine;

impl Engine {
    fn window(&self, _i: u32) -> Window {
        Window
    }

    fn retain_program(&self, _id: u32, _w: Window) -> Result<(), CapError> {
        Err(CapError) // collision-shaped, not ceiling-shaped
    }
}

struct Window;"#
                .to_string(),
            fixed_code: r#"// FIXED: re-run the sweep with DISJOINT per-handle windows. The
// aliased wall MOVES (16/116 -> 144 resident), and the NEXT slot fails
// clean and typed every time (a deterministic EIO, no crash, dmesg
// clean). BOTH halves observed -> the ceiling is real; the raised cap
// carries headroom above it and clamps out-of-range settings at probe.
const ANE_RES_HARD_MAX: u32 = 160; // above the 144 measured bound, with headroom

struct SweepWitness {
    /// arm 1: the wall MOVED under isolated windows (alias exposed)
    aliased_wall_moved: bool,
    /// arm 2: slot ceiling+1 refused clean and typed (the ceiling is real)
    next_slot_typed_refusal: bool,
}

fn probe_cap(engine: &Engine, want: u32) -> Result<(u32, SweepWitness), CapError> {
    let mut retained = 0u32;
    for id in 0..want {
        // each program gets its OWN window — collisions eliminated
        if engine.retain_program(id, engine.window(id)).is_err() {
            break;
        }
        retained += 1;
    }
    let ceiling = retained;
    // arm 2: the next slot must fail CLEAN and TYPED, every time
    let next_slot_typed_refusal = matches!(
        engine.retain_program(ceiling, engine.window(ceiling)),
        Err(CapError::FirmwareEio)
    );
    let witness = SweepWitness {
        aliased_wall_moved: ceiling > 116, // the old shared-window wall
        next_slot_typed_refusal,
    };
    if !witness.aliased_wall_moved || !witness.next_slot_typed_refusal {
        return Err(CapError::UnprovenCeiling); // one arm alone is not the rule
    }
    Ok((ceiling, witness))
}

enum CapError {
    FirmwareEio,
    UnprovenCeiling,
}

struct Engine;

impl Engine {
    fn window(&self, _i: u32) -> Window {
        Window
    }

    fn retain_program(&self, _id: u32, _w: Window) -> Result<(), CapError> {
        Err(CapError::FirmwareEio)
    }
}

struct Window;"#
                .to_string(),
            family: AneFamily::Lifecycle,
            notes: Some(format!(
                "THE TWO-PART WITNESS, verbatim at the pins: \"Our earlier 16-program and \
                 116-program walls were same-IOVA-window clashes, not the firmware table. Once \
                 each program got its own 16 MiB IOVA window, each M6 engine held 144 resident \
                 programs cleanly. Slot 145 returned a clean EIO every time. All 144 retained \
                 programs still ran after the sweep, and dmesg stayed clean.\" (the blog; the \
                 receipt repeats: \"The earlier 16- and 116-program bounds were layout bounds \
                 (same-IOVA-window collisions), not the firmware table\") — receipts/ \
                 2026-12-11-m6-h18-res160-ceiling/README.md at the driver pin. THE CAP IN CODE \
                 (byte-verified): `#define ANE_H18_RES_HARD_MAX 160` (ane/h18/ane_h18_progtab.h:43) \
                 — above the measured 144 bound with headroom \"for another H18 firmware \
                 revision\"; the probe CLAMPS out-of-range settings (ane_h18_main.c:3906-3909: over \
                 hard-max -> dev_warn + clamp; default stays 16; the clamp is sim-tested: \
                 sim_harness.c:3415-3418 \"RP4e max_resident over the 160 hard max clamps at \
                 probe\"). CONDITION 1 (the verdict's demotion clause, honored): \"more programs \
                 fit\" alone is NOT the rule — a fixture/benchmark that moves the count under a \
                 window change but never shows slot N+1 failing clean and typed proves an alias, \
                 not a ceiling; BOTH halves are the admission witness. THE OPERATING POINT (the \
                 residency magnitude, folded here as the face-style note instead of a separate \
                 rule — the T1 face-or-thin call): `free` is the expensive verb (~25 ms/program, \
                 TERMINATE_PROCESS + DESTROY_PROGRAM + unmap), retain is cheap (128 programs in \
                 0.56 s, ~6 ms each), so streaming five layers per pass costs ~0.9 s/streamed \
                 layer (+4.5 s/pass) against a 49.98 ms full-resident pass — hold resident past \
                 the verified ceiling whenever the working set fits, and never read a residency \
                 decision off a shared-window sweep. KINSHIP: ane-compile-cache-cap owns the \
                 rebuild-BILLING cap (a different bound); persistent-cache-teardown-needs- \
                 second-witness owns the teardown-witness axis — THIS owns the cap-DERIVATION \
                 witness (the alias-vs-ceiling split). D1 of the same source (the union-kernel \
                 ABI arity fault, `__kvmalloc_node_noprof` 4->6 args under `CONFIG_SLAB_BUCKETS`, \
                 the module built from a stock .config put x1=1 into the kmem_buckets* slot and \
                 faulted at 0x59) is the DROP recorded as lane intel: match the union kernel \
                 .config when building out-of-tree modules — never a corpus rule (kernel-build \
                 environment, no bounded fix-space). REGIME: accelerator residency/handle caps, \
                 IOVA/DMA-windowed devices, any cap about to be raised off a failure count. \
                 ANTI-REGIME: caps whose failure mode is already typed per-slot (the witness \
                 arms collapse); window-less handle spaces. Fixture: \
                 src/domains/ane/corpus/fixtures/b513_omarchy_ane.rs (f513_r1_* — the two-part \
                 witness, the one-arm-is-not-the-rule falsifier, the tamper arm). {ANNOTATION}. Sources: {OMARCHY_ANE} \
                 (receipts/2026-12-11-m6-h18-res160-ceiling/README.md; ane/h18/ \
                 ane_h18_progtab.h:43 + ane_h18_main.c:3904-3913; the blog's \"Measuring the \
                 144-program firmware ceiling\" section). FACE (Batch 530 / Plan 539 / Research 539 — \
                 the DRIVER TYPED-REFUSAL family extension, D7, count-neutral; {OMARCHY_ANE} at the \
                 re-pin 8d5850662 — the commits read at the tip, never re-lands R1/R2's shapes): the \
                 same driver's refusal-ladder hardening corroborates the typed-refusal half of the \
                 witness law at four new sites — (a) #780 refuse resident call on embedded-input \
                 programs (issue #731): a resident call whose ANEP io table embeds its inputs wedges \
                 the ENGINE (the embedded-io DMA lane undriven, 5 s call timeout, the recovery unload \
                 unanswered, the slot HELD, the engine dead until reboot); the fix refuses BEFORE any \
                 td is built — -EOPNOTSUPP + a ratelimited dev_err naming the embedded input, and \
                 \"embedded-input programs still retain and report their io table honestly - the \
                 refusal is at the call, not the retain, so the resident session survives for its \
                 other programs\" — the CALL-site vs RETAIN-site refusal split is the design content; \
                 (b) #784 name why a resident open returns ESHUTDOWN: a timed-out call whose \
                 terminate also goes unanswered sets live_broken; the next open returned ESHUTDOWN \
                 \"with no line of its own\" — the fix logs the reason + the last program id and \
                 publishes broken on ane_stats (\"this change only makes the refusal say why\"); (c) \
                 #787 the resident-program workspace bounds receipt (r100): H18 exposes no BO ABI — \
                 the bounds are 640 MiB/program, 160 MiB/buffer, 144 programs/engine x2, proven 428 \
                 MiB program (receipts/r100-ane-memory-budget/README.md; the M1/T6001 BO ladder arms \
                 measure 3580/4095 MiB largest-BO — per-ABI tables, never interpolated); (d) the \
                 libane hardening trio #782/#783/#785: exact byte checks replacing integer-quotient \
                 dense fast-path checks (trailing-padding overreads), the sync-fence EINVAL BEFORE \
                 the ioctl (\"so the kernel never installs and leaks a sync_file fd\"), overflow-checked \
                 BO sizing, the thread-unsafe global stderr reassignment removed, LOADIDX channel \
                 mapping fixed, BAR binding ref derivation hardened — every refusal typed at the site \
                 that can check it. REGIME note for the family: a refusal that says WHY (the named \
                 reason + the state that caused it) is the difference between a recoverable session \
                 and a reboot — the face rides the witness rule's typed-refusal half, never a second \
                 rule."
            )),
        },

        // ── R2 (B-, condition 2) — dual-engine gate+up stack, host half-join ──
        AneRule {
            rule_id: "dual-engine-ktile-stack-host-half-join".to_string(),
            ane_concept: "two identical accelerators run ONE wide fused weight as two K-tiles \
                          in the same call window — each engine computes its own partial, the \
                          host joins the halves (sum + split) AFTER — when the priced host \
                          join is smaller than the dispatch saving"
                .to_string(),
            trigger: "a dual-accelerator serving path issuing the same gate/up-style weight pair \
                      as separate sequential calls per engine, with a host-side join available \
                      after the call window"
                .to_string(),
            buggy_code: r#"// Gate and up are TWO separate weights -> TWO sequential calls per
// layer (one per engine at best), doubling the per-layer call count.
fn shexp_layer(x: &Tensor, w_gate: &Tensor, w_up: &Tensor, e0: &Eng, e1: &Eng) -> Tensor {
    let g = e0.call(x, w_gate); // call 1: gate only
    let u = e1.call(x, w_up); //   call 2: up only
    silu_mul(&g, &u)
}

fn silu_mul(_g: &Tensor, _u: &Tensor) -> Tensor {
    Tensor
}

struct Tensor;

struct Eng;

impl Eng {
    fn call(&self, _x: &Tensor, _w: &Tensor) -> Tensor {
        Tensor
    }
}"#
                .to_string(),
            fixed_code: r#"// FIXED: W_gu = concat(W_gate, W_up) is ONE [1024, 2048] weight,
// compiled as two [1024, 1024] K-tiles — one per engine. Both engines
// run their K-tile in the SAME call window; the host sums the two
// partial [S, 1024] halves and splits gate = gu[:, :512], up =
// gu[:, 512:]. Two [S, 512] N-tiles then run the down step in
// parallel. 6 calls/layer -> 4; the priced join is host-side adds.
fn shexp_layer_fused(x: &Tensor, w_gu: &Tensor, e0: &Eng, e1: &Eng) -> Tensor {
    // one call window, both engines: partial [S, 1024] each
    let p0 = e0.call_ktile(x, w_gu, /* k_half */ 0);
    let p1 = e1.call_ktile(x, w_gu, /* k_half */ 1);
    let gu = host_sum_halves(&p0, &p1); // the priced join: one add
    let g = gu.slice_cols(..512);
    let u = gu.slice_cols(512..);
    silu_mul(&g, &u)
}

fn host_sum_halves(_a: &Tensor, _b: &Tensor) -> Tensor {
    Tensor
}

trait SliceCols {
    fn slice_cols(&self, _r: std::ops::Range<usize>) -> Tensor {
        Tensor
    }
}

impl SliceCols for Tensor {}

fn silu_mul(_g: &Tensor, _u: &Tensor) -> Tensor {
    Tensor
}

struct Tensor;

struct Eng;

impl Eng {
    fn call_ktile(&self, _x: &Tensor, _w: &Tensor, _k: usize) -> Tensor {
        Tensor
    }
}"#
                .to_string(),
            family: AneFamily::GraphShape,
            notes: Some(format!(
                "THE TOPOLOGY, verbatim at the pins: \"[omarchy-ane #737] stacked W_gate and W_up \
                 into one [1024, 2048] matrix. We compiled it as two [1024, 1024] K-tiles, one \
                 per engine. Both engines run gate and up at the same time in one call window. \
                 The host sums the two halves and splits gate and up back apart. Two [1024, 512] \
                 N-tiles then run the down step in parallel across both engines.\" (the blog; the \
                 receipt: \"W_gu = concat(W_gate, W_up), plain N=1024 envelope — no new compiler \
                 support\"); measured 6-call 1.727 ms/layer -> fused 4-call 1.187 ms/layer at S=1 \
                 (fused-multilayer receipt table; S=8: 2.048 -> 1.772), 20.55 tok/s vs 14.12 at \
                 20 resident layers, 1.62x vs SME2. CONDITION 2 (the pre-registered host-half-join \
                 falsifier, priced here per its own law — NOT fired): the join is one [S, 1024] \
                 f32 add + two column-slices (microseconds host-side, no device readback in the \
                 measured path); the dispatch saving at batch-1 is TWO per-layer calls, each \
                 riding the H18 ~300 us doorbell floor (the blog's R5 facts) = ~600 us/layer — \
                 join << saving, the fused form wins at the measured operating point. THE \
                 DEMOTION PREDICATE stands in-rule: a path whose join pays a device readback or \
                 a synchronization per call (join >= dispatch saving at batch-1) does NOT get \
                 this rule — it demotes to a face on ane-prediction-gap-fewer-bigger-calls (the \
                 call-count law still holds; only this STACKING form is refused). THE FLOOR (the \
                 tried-and-refused alternatives, the receipt): weights-as-runtime-input so one \
                 program serves every layer compile-refuses (`mil-hwxc` rejects non-constant \
                 rank-2 weights, `h18.unsupported-program`); a 3-call layer fails — both \
                 slice_by_size and K=2048 sit outside the H18 parity envelope, and a two-input \
                 graph splits back into three dispatches; four programs per layer is the floor. \
                 The fp16 concat layout accumulates slightly differently than the split path \
                 (rel_l2 0.0024 vs 9e-4 single-layer vs fp64) — parity is per-layout, pin the \
                 envelope per topology. KINSHIP: ane-split-share-per-silicon owns ANE<->GPU \
                 split CALIBRATION (a different axis — compose); ktile64 is riir-infer Metal \
                 GEMM tile geometry (a different substrate — the NAME rhymes, the law does not); \
                 ane-hybrid-pipeline-block-granularity owns the OVERLAP granularity across units \
                 — THIS owns the intra-layer weight-pair stacking across TWO identical engines. \
                 Cross-layer program switching measured nearly free (~5% over the same-6-program \
                 loop at 120 distinct resident programs) — stacking composes with full-residency \
                 tables. REGIME: dual (or N-way identical) accelerator serving of paired weights \
                 (gate/up, dual-proj) with a host-side join available. ANTI-REGIME: joins that \
                 ANTI-REGIME: joins that \
                 pay per-call readbacks; engines with heterogeneous timing (the call window \
                 serialization eats the saving); single-accelerator hosts. Fixture: \
                 src/domains/ane/corpus/fixtures/b513_omarchy_ane.rs (f513_r2_* — the priced \
                 falsifier arm, the join-ge-saving demotion arm, the partial-sum parity arm). \
                 {ANNOTATION}. Sources: \
                 {OMARCHY_ANE} (receipts/2026-12-11-m6-h18-fused-multilayer/README.md; commit \
                 b3da7de1 \"(#737)\"; the blog's \"From about 1 tok/s to 111 tok/s\" section)."
            )),
        },
        // ── Batch 517 (Plan 493 / Research 515 landing addendum) — the
        // mlx-serve v26.12.3 staged residue, R6 routed here from the
        // plan-491 T5a row (the compose-cite B449 named at the verdict).
        // ── R6 — the quant-scale decode is the reference engine's own
        // bit read, copied and probed ────
        AneRule {
            rule_id: "quant-reads-copied-from-reference-engine".to_string(),
            ane_concept: "a quantized-scale decode on the accelerator path copies the REFERENCE
                          ENGINE's own bit read verbatim (its header's decode semantics, attribution
                          + version pin recorded) into ONE kernel family parameterized by format
                          (compile-time MXFP4/NVFP4 arms), and pins it BIT-FOR-BIT with an
                          all-codes probe — dequantize a bank whose every element code is the
                          same value and whose group g carries scale code g: every code's read
                          from both implementations must agree exactly, including the corner
                          codes (the NaN code, the subnormal flush the GPU applies to both)"
                .to_string(),
            trigger: "a ported quantization kernel whose scale decode is re-derived from the
                      format spec (or a second-hand description) instead of copied from the
                      production reader, and whose parity claim rests on spec-reading rather
                      than an all-codes probe against the reference engine"
                .to_string(),
            buggy_code: r#"// THE SPEC-DERIVED TRAP: the scale decode is re-derived from the
// format spec by a second reader — the production engine's real
// semantics differ in the corners (the NaN code, the code-0
// subnormal the dequant product flushes), so parity holds on the
// common codes and breaks silently on exactly the codes real
// checkpoints carry.
fn scale_decode_spec(code: u8, fmt: Fmt) -> f32 {
    match fmt {
        // spec-read: every code is a pure power (the corner codes
        // mis-decoded; the NaN spelling differs from the reader's).
        Fmt::Mxfp4 => 2.0f32.powi(code as i32 - 127),
        Fmt::Nvfp4 => e4m3_from_spec(code),
    }
}
// the kernel family: a decode PER CALL SITE, each re-derived —
// the formats drift apart over time, and no probe pins any of them.
fn decode_scale_nvfp4(code: u8) -> f32 { scale_decode_spec(code, Fmt::Nvfp4) }
fn decode_scale_mxfp4(code: u8) -> f32 { scale_decode_spec(code, Fmt::Mxfp4) }
"#
                .to_string(),
            fixed_code: r#"// FIXED: ONE kernel family, the decode copied from the reference
// engine's own reader (attribution + version pin in the comment),
// parameterized by format at compile time; the all-codes probe is
// the acceptance gate — every code read by both implementations
// must agree bit-for-bit, corners included.
/// `scale_of<GS>`: an e8m0 or e4m3 group scale as the reference engine
/// reads it (its fp8.h, copied; v26.12.3 pinned).
fn scale_of(fmt: Fmt, code: u8) -> f32 {
    match fmt {
        // the reference read: code 0 is the SUBNORMAL 2^-127, the top
        // code is NaN — exactly the reader's own corners.
        Fmt::Mxfp4 => mxfp4_scale_ref(code),
        Fmt::Nvfp4 => nvfp4_scale_ref(code),
    }
}

/// THE PROBE: every e4m3/e8m0 code is the reference engine's read,
/// and times a run-time 1.0 its dequant, bit for bit — BOTH sides run
/// the same GPU flush (a subnormal product reads 0 on the device), so
/// the mxfp4 code-0 corner agrees instead of false-failing.
fn all_codes_probe(fmt: Fmt, ref_read: impl Fn(u8) -> f32, ref_deq: impl Fn(u8) -> f32) -> bool {
    (0..=255u8).all(|code| {
        let ours = scale_of(fmt, code);
        let flushed = gpu_flush(ours * 1.0); // the device flush BOTH sides take
        same_bits(ours, ref_read(code))
            && same_bits(flushed, ref_deq(code))
    })
}

fn gpu_flush(v: f32) -> f32 {
    if v != 0.0 && v.abs() < 2.0f32.powi(-126) { 0.0 } else { v }
}
"#
                .to_string(),
            family: AneFamily::PaletteQuant,
            notes: Some(format!(
                "THE LAW, verbatim at the pin — {MLXSV3}: src/sdk/quant/fp4.zig:37 attributed \
                 verbatim: \"/// `mlxserve_fp4_scale_of<GS>`: an e8m0 or e4m3 group scale as \
                 MLX reads it (its fp8.h, copied).\" + SCALE_HEADER = the ONE kernel source \
                 shared by the family (kernels/common/fp4_scale.metal). The probe :102-133: \
                 \"MLX's own read of the 256 scale codes: `mlx_dequantize` of a bank whose \
                 every e2m1 code is 1.0 (code 2) and whose group g has scale code g, as f32 \
                 (element g * GS)\" — the test \"fp4 scale decode: every e4m3 and e8m0 code is \
                 MLX's fp8.h read, and times a run-time 1.0 MLX's dequant bit for bit\" asserts \
                 `sameValue(ours[code], read)` AND `sameValue(ours[256 + code], dq)` for every \
                 code of BOTH formats (nvfp4 + mxfp4), with the per-code mismatch printed, not \
                 swallowed. THE CORNER the probe exists for (the test's own disclosure): \"The \
                 dequant product flushes e8m0 0x00 (2^-127, a subnormal) to 0 on the GPU, MLX's \
                 and ours alike\" — the copied read keeps code 0 = the SUBNORMAL 2^-127 and the \
                 top code = NaN exactly as the reader does, and the product-side flush is \
                 asserted, never assumed. THE LAW: (a) COPY THE READER, NOT THE SPEC — a scale \
                 decode on the accelerator path is the production reader's own bit read, \
                 transcribed with attribution + version pin; a spec re-derivation is a SECOND \
                 reader whose corners (NaN spelling, subnormal handling, flush behavior) drift \
                 silently from the engine's. (b) ONE FAMILY, FORMAT-PARAMETERIZED — the decode \
                 lives in ONE kernel source with compile-time format arms (MXFP4/NVFP4), never \
                 per-call-site re-derivations that drift apart. (c) THE ALL-CODES PROBE IS THE \
                 GATE — 256 codes × {{read, ×1.0 dequant}} × every format, bit-for-bit against \
                 the reference engine's own read AND its dequant on the same bank; a probe on \
                 sampled codes misses exactly the corner a real checkpoint carries. (d) THE \
                 VERSION PIN IS LOAD-BEARING — the bit read is the ENGINE VERSION'S; a version \
                 bump re-pins (re-copy + re-probe), never assumed stable. COMPOSE-CITE: \
                 ane-mac-parity-reference-is-chip-model-not-host-ieee (B449) owns the CHIP-MODEL \
                 oracle for the MAC class — THIS is the same discipline one layer up: the SCALE \
                 DECODE's oracle is the reference engine's own READER, copied, never re-derived \
                 from a description; a quant parity claim composes both (the MAC oracle + the \
                 scale read are each pinned to their production source). REGIME: any quantized \
                 weight path whose group scales the accelerator kernel reads (MXFP4/NVFP4/FP8 \
                 scales) — serving or benchmark. ANTI-REGIME: decodes the kernel derives at \
                 runtime from tensors the engine also reads directly (the engine's own reader \
                 IS the consumer — nothing to copy); host-side analysis tools (no parity claim \
                 on the accelerator path). GRADE: B+ decision content, suggestion-only — the \
                 win metric is decode parity on the CoreML/ANE runtime; no validator on this \
                 box hosts it. UPSTREAM: n/a — v26.12.3 tagged release. Fixture: \
                 src/domains/ane/corpus/fixtures/b517_mlx_fp4.rs (f517_r6_all_codes_probe — \
                 the 256-code bit-for-bit read + x1.0-dequant sweep over BOTH formats against \
                 the modelled reference read; f517_r6_spec_derived_tamper — the spec-derived \
                 variant mis-decodes the corner codes and the probe catches it; \
                 f517_r6_subnormal_flush — the mxfp4 code-0 product flushes to 0 on both \
                 sides). {ANNOTATION}. Source: {MLXSV3}."
            )),
        },

        // ── Batch 530 (Plan 539 / Research 539) — the omarchy-ane delta
        // re-distill wave: the fenced-submit two-regime, the host-LUT
        // NaN-payload chain, the envelope rung pick — 3 rules + 4 faces
        // (D2 on rust_perf entries_05, D9/D6 on ane-prediction-gap,
        // D7 on ane-cap-wall-window-aliasing — all count-neutral).
        // ── R1 (B+ LEAD) — ABI-1 fenced submission: concurrent execs
        //    serialize on the engine; worker threads are the ONLY async
        //    submit mechanism ──────────────────────────────────────
        AneRule {
            rule_id: "ane-submit-fence-presignaled-worker-only-async".to_string(),
            ane_concept: "on a driver whose concurrent exec ioctls queue and serialize on the \
                          engine while SUBMIT_SYNC returns with its out-fence already \
                          signaled, host worker threads are the ONLY async submit \
                          mechanism — pipeline through double-buffered dispatch with >=2 \
                          execs of device runway ahead of every host bridge, never by \
                          expecting the driver to overlap"
                .to_string(),
            trigger: "a host loop driving an accelerator whose submit ioctl is blocking with the \
                      completion fence pre-signaled on return (ABI-1-class fenced submission), \
                      about to be made asynchronous"
                .to_string(),
            buggy_code: r#"// The host wants blocks pipelined and assumes the driver
// overlaps concurrent execs — it fires three execs in a row
// from one thread and waits each before submitting the next.
// Wall = sum of execs: the driver queued them and serialized.
fn run_blocks(prog: &Prog) {
    for b in 0..N {
        let fence = prog.exec_blocking(b); // returns pre-signaled
        fence.wait_explicitly();           // waits on an already-set fence
        bridge(b);                          // engine idles through the bridge
    }
}

struct Prog;
struct Fence;

impl Fence {
    fn wait_explicitly(&self) {}
}

impl Prog {
    fn exec_blocking(&self, _b: usize) -> Fence {
        Fence
    }
}"#
                .to_string(),
            fixed_code: r#"// FIXED: worker threads + double-buffered submit order.
// Each Prog instance gets one worker thread; the submit order
// gu0,gu1,dn0,gu2,dn1,... keeps two execs of device runway
// ahead of every host bridge (dn_{i-2} precedes gu_i on-device,
// so a buffer is free to re-bridge once gu_i completes). The
// fence needs NO explicit wait — ABI 1 guarantees it signaled
// before SUBMIT_SYNC returned.
struct Dispatcher {
    workers: Vec<SubmitWorker>, // one per Prog instance
    runway: usize,              // in-flight cap, >= 2
}

impl Dispatcher {
    fn submit(&mut self, w: usize, task: Task) -> Result<(), Full> {
        if self.in_flight() >= self.runway {
            return Err(Full); // bridge before submitting further
        }
        self.workers[w].submit_off_thread(task); // the blocking ioctl
        Ok(())                                   // runs on the worker
    }

    fn in_flight(&self) -> usize {
        0
    }
}

struct Full;
struct Task;
struct SubmitWorker;

impl SubmitWorker {
    fn submit_off_thread(&self, _t: Task) {}
}"#
                .to_string(),
            family: AneFamily::Serving,
            notes: Some(format!(
                "THE TWO-REGIME, verbatim at the pin: \"On ABI 1 (h13) concurrent exec ioctls \
                 queue in the driver and serialize on the engine -- SUBMIT_SYNC returns with its \
                 out-fence already signaled, so worker threads are the only async submit \
                 mechanism.\" (verify_batch_k.py docstring) and the header contract: \"the fd is \
                 readable/pollable (POLLIN = the task's terminal completion is already visible, \
                 which on this driver is guaranteed before SUBMIT_SYNC returns, ABI 1 completion \
                 contract)\" (ane/src/uapi/drm/ane_accel.h:186-192, DRM_ANE_SUBMIT_SYNC 0x0b + \
                 ANE_SUBMIT_SYNC_OUT_FENCE 1u<<0). THE WORKER (the source's own design): \
                 SubmitWorker = \"One Prog + one worker thread: submit() issues the blocking \
                 ane_exec ioctl off the caller's thread, done.set() fires when the kernel \
                 returns ... Two workers on double-buffered instances of the same .anec let a \
                 loop pipeline blocks: submit gu_{{i+1}} while bridging block i.\" \
                 (tools/qwen4/ane_direct.py SubmitWorker). THE RUNWAY: the submit order \
                 `gu0,gu1,dn0,gu2,dn1,...` leaves two execs of device runway ahead of every \
                 bridge, and `dn_{{i-2}}` always precedes `gu_i` on-device, so a buffer is free \
                 to re-bridge once `gu_i` completes (receipts/2026-12-15-w7s-pipelined- \
                 dispatch/README.md, measured -5% to -8% on independent consecutive blocks). \
                 BIT-IDENTICAL by construction: same .anec execs, same mapped surfaces, same \
                 LUT bridge — only submit timing changes; and \"SUBMIT_BATCH helped only \
                 ~0.5-1.8% on identical submits — the win here is overlap, not syscall count\" \
                 (same receipt; the syscall-count lever's face rides \
                 ane-prediction-gap-fewer-bigger-calls). THE SCOPE CLAUSE (load-bearing): the \
                 win applies to INDEPENDENT consecutive blocks — in a DEPENDENT chain (the next \
                 layer of one sequence, the next verify step) block i+1's input does not exist \
                 until dn_i completes and its bridge runs, so gu_{{i+1}} cannot be \
                 pre-submitted and the arm hides nothing; the win is for concurrent \
                 sequences/batches/sessions interleaved through the same resident weights. THE \
                 BLOCK-STAT DISCLOSURE (the measurement shape, in-rule): the pipelined arm's \
                 per-block number is a ROUND MEAN (total wall / rounds, pipeline fill + drain \
                 included), never a per-block median — a pipelined-vs-serial A/B quoting \
                 medians on the pipelined side misprices the drain. KINSHIP: \
                 ane-hybrid-pipeline-block-granularity-not-layer-interleave owns the pipeline \
                 GRANULARITY axis (which units interleave) — THIS owns the submit-MECHANISM \
                 axis (how a single unit's blocking ioctl goes async); compose cite, never \
                 merge. ane-prediction-gap-fewer-bigger-calls owns the per-call gap THIS rule \
                 hides UNDER (fewer, bigger calls first; runway pipelining hides the host \
                 bridge inside the remaining calls). FALSIFIER (standing): a driver-side-async \
                 posture (concurrent execs pipeline WITHOUT workers — wall < sum of execs) \
                 demotes this rule to a face on that driver; per-ABI scope (ABI-2 changed BO \
                 sizing, #782). Fixture: src/domains/ane/corpus/fixtures/b530_ane.rs \
                 (f530_d1_* — the two-regime arms, the runway cap, the falsifier). \
                 {ANNOTATION}. Sources: {OMARCHY_ANE} (ane/src/uapi/drm/ane_accel.h:186-206; \
                 tools/qwen4/ane_direct.py SubmitWorker; tools/qwen4/verify_batch_k.py \
                 docstring; receipts/2026-12-15-w7s-pipelined-dispatch/README.md)."
            )),
        },
        // ── R2 (B) — the host-LUT bridge narrows NaN payloads like the
        //    CHAIN, never like the hardware ──────────────────────────
        AneRule {
            rule_id: "ane-host-lut-bridge-replays-chain-nan-narrowing".to_string(),
            ane_concept: "a fused single-pass replacement of a library ufunc chain must narrow \
                          NaN payloads the way the CHAIN did — per-operand source selection \
                          (LUT-NaN → operand → product), never the hardware fcvt/fmul \
                          canonical qNaN — and the 65536-pattern fp16 domain makes the \
                          EXHAUSTIVE equivalence gate the cheap proof"
                .to_string(),
            trigger: "a fused numeric bridge or lookup-table fast path replacing a library \
                      elementwise chain over half-precision data, whose store converts through \
                      hardware narrow ops"
                .to_string(),
            buggy_code: r#"// The fused bridge multiplies LUT[g] by u and stores fp16
// via hardware convert ops. On NaN lanes the hardware fcvt
// emits the canonical qNaN where the numpy chain narrowed the
// wide NaN's payload; fmul canonicalizes where numpy propagated
// the first NaN operand's payload. Digests diverge on NaN lanes.
fn bridge(g: &[u16], u: &[u16], lut: &[f64], out: &mut [u16]) {
    for i in 0..g.len() {
        let a = lut[g[i] as usize];
        let ud = f16_to_f64(u[i]);
        let p = a * ud;
        out[i] = hw_convert_f16(p); // fcvt: canonical qNaN on NaN
    }
}

fn f16_to_f64(_b: u16) -> f64 {
    0.0
}

fn hw_convert_f16(_v: f64) -> u16 {
    0
}"#
                .to_string(),
            fixed_code: r#"// FIXED: the per-operand source selection — narrow from the
// operand the chain's product would carry: the LUT value's NaN
// first, then the widened operand's, then the product's; RNE
// everywhere else. Verified by the EXHAUSTIVE 65536-pattern
// gate (all fp16 patterns x NaN payloads x +/-inf x subnormals).
fn bridge(g: &[u16], u: &[u16], lut: &[f64], out: &mut [u16]) {
    for i in 0..g.len() {
        let a = lut[g[i] as usize];
        let ud = f16_to_f64(u[i]);
        out[i] = if a != a {
            narrow_nan64(a) // LUT-NaN: payload from a
        } else if ud != ud {
            narrow_nan64(ud) // operand-NaN: payload from ud
        } else {
            let p = a * ud;
            if p != p {
                narrow_nan64(p) // inf*0-class product NaN
            } else {
                f64_to_f16_rne(p)
            }
        };
    }
}

fn narrow_nan64(v: f64) -> u16 {
    let b = v.to_bits();
    let m = ((b >> 42) & 0x3ff) as u16;
    ((b >> 48) as u16 & 0x8000) | 0x7c00 | if m == 0 { 1 } else { m }
}

fn f16_to_f64(_b: u16) -> f64 {
    0.0
}

fn f64_to_f16_rne(_v: f64) -> u16 {
    0
}"#
                .to_string(),
            family: AneFamily::Numerics,
            notes: Some(format!(
                "THE LAW, verbatim at the pin: \"_Float16 converts compile to single-step fcvt \
                 on aarch64 (round-to-nearest-even, matching numpy's fp64->fp16 and fp32->fp16 \
                 casts) -- except NaN, where fcvt emits the canonical qNaN and numpy narrows \
                 the wide NaN's payload instead. numpy's multiply also propagates the first NaN \
                 operand's payload where hardware fmul canonicalizes, so NaN lanes are narrowed \
                 from the operand that numpy's product would carry, keeping every lane \
                 bit-identical.\" (tools/qwen4/lut_bridge.c:13-19); the per-operand helpers \
                 narrow_nan64/narrow_nan32 implement the selection (LUT-NaN -> operand -> \
                 product, the mantissa top-10-bits payload, all-zero -> the smallest NaN). THE \
                 CONTEXT: \"Fused silu-LUT * up bridge for the envelope MLP block paths ... \
                 bit-identical replacement for the np.take(lut) + np.multiply + strided-store \
                 ufunc chain ... The LUT contents stay the caller's problem: each caller tables \
                 silu over all 65536 fp16 patterns with the same ufunc chain it always used, so \
                 NaN/inf patterns and the fp32/fp64 product rounding are unchanged\" (the file \
                 header). THE GATE IS THE POINT: \"fp16 has only 65536 bit patterns\" — the \
                 exhaustive equivalence gate (all patterns x NaN payloads x +/-inf x \
                 subnormals) is CHEAP and mandatory for any ported numeric algorithm (the \
                 ported-numeric-algorithm law); sampled fixtures miss exactly the payload \
                 corners (the mxfp4 code-0 subnormal class, B517's lesson). THE LUT-DOMAIN \
                 SPLIT: the caller-side table covers all 65536 fp16 patterns (D3's LUT is the \
                 caller's; the BRIDGE is the store path) — distinct from \
                 ane-activation-tables-measured-no-closed-form (the DEVICE's measured tables, \
                 a different substrate — compose) and from exact-fp16-hex-literal-emission \
                 (B445, the emitter serialization axis). Measured -11..-23% block wall (the \
                 NEON fast path #805 carried it further); measured on one host class, \
                 provenance. KINSHIP: rust_perf entries_88 reference-round family (the \
                 reference-runtime-parity genus — THIS is the chain-semantics member; compose \
                 cite). REGIME: any fused bridge over half-precision chains (numpy -> C/Rust \
                 ports, LUT fast paths, fused activation*mul stores). ANTI-REGIME: chains with \
                 no NaN reachability (plain finite data — the RNE-only path is identical \
                 either way); targets where the reference itself is hardware-narrowed. Fixture: \
                 src/domains/ane/corpus/fixtures/b530_ane.rs (f530_d3_* — the EXHAUSTIVE \
                 65536-pattern arm, the hardware-divergence arm, the tamper arm). \
                 {ANNOTATION}. Sources: {OMARCHY_ANE} (tools/qwen4/lut_bridge.c:11-52; \
                 tools/qwen4/verify_batch_k.py docstring; receipts/2026-12-15-w7r-lut-bridge/ + \
                 2026-12-15-w7p-lut-neon/README.md)."
            )),
        },
        // ── R3 (B) — the envelope rung pick: smallest covering lean rung,
        //    the typed per-ABI parity-envelope refusal ────────────────
        AneRule {
            rule_id: "ane-envelope-srun-batch-verify-lean-first-typed-refusal".to_string(),
            ane_concept: "batch K candidate rows through one S-row envelope program — probe the \
                          LEAN rung family first (a covering lean rung beats the fat fallback \
                          family even below its capacity), refuse a K > S call instead of \
                          silently truncating the real rows, and carry the fat-run \
                          parity-envelope refusal PER HOST (a fat rung that produced wrong \
                          outputs on one ABI is refused on hosts that observed it, never \
                          globally)"
                .to_string(),
            trigger: "a decode-verify or batched serving loop choosing an envelope program rung \
                      for K rows from a minted family of S-row packs"
                .to_string(),
            buggy_code: r#"// The picker sorts ALL rungs by size and takes the biggest
// that fits, trusting the fat family because it predates the
// lean one; a K bigger than the chosen S silently truncates the
// real rows; and the fat S>=256 packs — wrong outputs on one
// host's ABI — are still admitted everywhere.
fn pick_rung(k: usize, rungs: &[(usize, bool)]) -> usize {
    let mut best = 0usize;
    for (s, _fat) in rungs {
        if *s >= k {
            best = *s; // last (largest) fit wins — wrong direction
        }
    }
    best.min(k) // silent truncation of the real rows
}

fn main() {}"#
                .to_string(),
            fixed_code: r#"// FIXED: lean-first probe, K > S refuses, the fat refusal
// is per-host and typed.
struct Rung {
    s: usize,
    lean: bool,
}

struct Host {
    rungs: Vec<Rung>,
    fat_large_refused: bool, // observed wrong outputs on THIS ABI
}

impl Host {
    fn pick_envelope_s(&self, k: usize) -> Option<usize> {
        let covering = |r: &Rung| r.s >= k;
        let lean = self.rungs.iter().find(|r| r.lean && covering(r));
        if let Some(r) = lean {
            return Some(r.s);
        }
        self.rungs
            .iter()
            .find(|r| {
                !r.lean && covering(r)
                    && !(r.s >= 256 && self.fat_large_refused)
            })
            .map(|r| r.s)
    }
}

fn main() {}"#
                .to_string(),
            family: AneFamily::Serving,
            notes: Some(format!(
                "THE PICKER, read at the pin (tools/qwen4/verify_batch_k.py pick_envelope_s): \
                 the lean constant-folded guN/downK pairs are probed first — \"at every \
                 coverage they beat the fat envpack_gu/envpack_down family (S=144 lean ~1.12 \
                 ms/block vs S=128 fat ~1.48 ms on jw16), so a covering lean rung is the \
                 fastest batched choice regardless of padding\"; the fat rungs \"remain for \
                 hosts that never minted guN/downK, and stop at 128\". THE REFUSAL: \"the fat \
                 S >= 256 packs produced wrong outputs on T6001 ABI-1 (K=1 already diverges at \
                 maxdiff ~0.92)\" — a PER-HOST typed refusal (the fat_large_refused flag \
                 shape), never a global family ban: on a host that never observed it the fat \
                 rung is the legitimate covering pick. THE PARITY GATE: every batched run \
                 carries dK = max|y[:K] - oracle[:K]| with PARITY-FAIL -> exit 1 (never a \
                 green zero); and \"a K > S misuse now exits instead of silently truncating \
                 the real rows\" (the w7s receipt — the loud exit is the load-bearing half; a \
                 silent truncation turns a coverage bug into a wrong-but-plausible score). \
                 THE FLOOR: \"S=144 is the envelope floor (mil-hwxc's apple-parity-matvec table \
                 starts at 144 rows)\" — the family's first lean rung; the stale \"S<=128 \
                 ceiling\" note was FALSIFIED by the guN/downK 256/512 verification \
                 (#794/#796) — never carry a family ceiling note past its own falsification. \
                 THE FLAT-WALL LAW (the measured shape): \"Exec walls are ~flat in S, so the \
                 smallest covering lean rung is always the right pick\" (the w7s auto-S sweep: \
                 K=64..512 all PARITY-OK, us/candidate monotone DOWN in K at the covering \
                 rung) — the pick is smallest-covering, never largest-fitting. Measured \
                 7.19x/10.55x/13.86x at K=4/6/8 batch-K decode verify (the receipts wave); \
                 per-host magnitudes, provenance. KINSHIP: ane-prediction-gap-fewer-bigger- \
                 calls owns the CALL-COUNT law (batch rows to amortize the fixed gap; THIS \
                 owns WHICH S-row rung serves K rows and the refusal discipline — compose); \
                 ane-budget-envelope owns the measured-stable MEMORY envelope (a different \
                 mechanism, adjudicated at the verdict); rust_perf entries_173 owns the kernel \
                 reduction tier (a different axis); dual-engine-ktile-stack-host-half-join \
                 (B513 R2) owns the TWO-ENGINE weight-pair stack (THIS is single-engine \
                 row-coverage). REGIME: batched decode-verify rows, MLP envelope passes, any \
                 rung-family pick over padded S-row programs. ANTI-REGIME: single-row serving \
                 (no rung choice exists); families where walls grow with S past the covering \
                 point (then largest-fitting is wrong differently — measure the family's own \
                 wall curve first). Fixture: src/domains/ane/corpus/fixtures/b530_ane.rs \
                 (f530_d4_* — the lean-first arm, the K>S exit, the per-host refusal, the \
                 no-refusal-flag contrast arm). {ANNOTATION}. Sources: {OMARCHY_ANE} \
                 (tools/qwen4/verify_batch_k.py:11-16, 92-110, 340-375; \
                 receipts/2026-12-15-w7s-jw16-s144-envelope-rung/README.md + \
                 2026-12-15-w7s-envelope-mid-rungs/ + 2026-12-12-jw16-h13-batched-ffn/)."
            )),
        },
        // ── Batch 598 (Plan 592 / Research 598) — the anemll qwen4-35B wave ─
        // ── R6 (C+) — hang-class capability: boot-scoped warmup probe ─────
        AneRule {
            rule_id: "ane-bonded-cold-boot-warmup-guard".to_string(),
            ane_concept: "a capability whose failure mode is a HANG (a bonded-only accelerator \
                          request that hangs ~100 s until reboot when the driver's load balancer \
                          has not switched to bonded dispatch after reboot) needs an ACTIVE \
                          warmup probe with a BOOT-SCOPED marker — probe once per boot, memoize \
                          per boot (never per process), and stop the load fail-closed when the \
                          probe fails"
                .to_string(),
            trigger: "a model/capability load whose known-bad state is a post-reboot driver state \
                      that hangs requests instead of erroring, and a guard whose verdict must not \
                      re-run for every process of the same boot"
                .to_string(),
            buggy_code: r#"// The hang class is handled as an ERROR path and the probe result is
// memoized PER PROCESS on the first ATTEMPT (pass or fail alike), with
// no boot scope: every new process re-probes (waste — the driver state
// lives for the whole boot), and a probe failure is downgraded to a
// warn so the load proceeds into the ~100 s hang no retry can unwind.
fn bonded_mode2_load(state: &mut Guard) -> Result<Model, LoadError> {
    if !state.probed_this_process {
        state.probed_this_process = true; // set on the ATTEMPT, not a pass
        if let Err(e) = warmup_probe() {
            eprintln!("warn: warmup probe failed ({e}); continuing");
        }
    }
    retry(3, || load_bonded()) // a hang never returns for the retry to see
}

fn retry(n: u32, mut f: impl FnMut() -> Result<Model, LoadError>) -> Result<Model, LoadError> {
    let mut last = LoadError::Other;
    for _ in 0..n {
        match f() {
            Ok(m) => return Ok(m),
            Err(e) => last = e,
        }
    }
    Err(last)
}

struct Guard {
    probed_this_process: bool,
}

impl Default for Guard {
    fn default() -> Self {
        Self {
            probed_this_process: false,
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum LoadError {
    TimedOut,
    Other,
}

struct Model;

fn warmup_probe() -> Result<(), String> {
    Err("bonded probe timed out".to_string())
}

fn load_bonded() -> Result<Model, LoadError> {
    Err(LoadError::TimedOut)
}"#
                .to_string(),
            fixed_code: r#"// FIXED: the probe is an ACTIVE gate on the hang class — run
// ONCE PER BOOT, memoized in a marker keyed by the boot session id
// (~1 ms to read), the per-process latch set ONLY on a pass, and a
// failed probe stops the load fail-closed (the stuck arm asks for the
// one remedy a hang accepts: reboot).
enum ProbeVerdict {
    Passed,
    StuckNeedsReboot,
    Failed(u32),
}

fn bonded_mode2_load(boot: &Boot, state: &mut Guard) -> Result<Model, GuardError> {
    if state.process_passed {
        return load_bonded();
    }
    if marker_ok(&boot.session_id) {
        // same boot, already probed: every process of this boot skips
        state.process_passed = true;
        return load_bonded();
    }
    match run_guard(&boot.session_id) {
        ProbeVerdict::Passed => {
            write_marker(&boot.session_id, true);
            state.process_passed = true; // the latch rides a PASS only
            load_bonded()
        }
        ProbeVerdict::StuckNeedsReboot => Err(GuardError::RebootRequired),
        ProbeVerdict::Failed(rc) => Err(GuardError::Refused(rc)), // fail-closed
    }
}

struct Boot {
    session_id: String,
}

struct Guard {
    process_passed: bool,
}

impl Default for Guard {
    fn default() -> Self {
        Self {
            process_passed: false,
        }
    }
}

#[derive(Debug)]
enum GuardError {
    RebootRequired,
    Refused(u32),
}

struct Model;

fn marker_ok(_session_id: &str) -> bool {
    false
}

fn run_guard(_session_id: &str) -> ProbeVerdict {
    ProbeVerdict::Passed
}

fn write_marker(_session_id: &str, _ok: bool) {}

fn load_bonded() -> Result<Model, GuardError> {
    Ok(Model)
}"#
                .to_string(),
            family: AneFamily::Lifecycle,
            notes: Some(format!(
                "THE LAW, verbatim at the pin (scripts/ane_guard.py, 109 lines + \
                 tests/test_ane_guard.py): \"Right after a reboot the ANE driver's load balancer \
                 has not switched to bonded dispatch yet; a bonded-only request then hangs about \
                 100 s and the kernel keeps retrying it until the next reboot.\" — the failure \
                 mode is a HANG, not an error: no exception to catch, no error code to see; a \
                 retry loop cannot unwind a call that never returns. THE REMEDY IS AN ACTIVE \
                 WARMUP PROBE, not exception handling: the guard \"warms the load balancer up \
                 with a small dual-variant model, checks that a bonded-only probe runs quickly \
                 with no kernel retry errors, and writes a marker for this boot in /tmp.\" THE \
                 MEMOIZATION SCOPE IS THE DECISION: the marker is keyed kern.bootsessionuuid — \
                 \"the key of the guard's marker (fixed for the whole boot)\" — and \"ensure() \
                 reads that marker in about a millisecond and runs the guard only when it is \
                 missing\": the probe runs ONCE PER BOOT, not once per process, because the \
                 certified state (the driver's post-reboot balancer) lives as long as the BOOT, \
                 not as long as a process — every process of the same boot skips (the ~1 ms \
                 marker read IS the skip path). The PROCESS-level latch (`_done`, \"one check per \
                 process\") is only the fast path and is set ONLY on a pass or an explicit \
                 opt-out: a failed probe leaves it cold so the next load re-probes \
                 (test_stuck_ane_asks_for_a_reboot: `assert ane_guard._done is False  # the next \
                 load checks again`). FAIL-CLOSED: \"a failed guard stops the load (fail \
                 closed)\" — exit 3 is the STUCK arm (\"the startup guard found a kernel retry \
                 loop that only a reboot clears: reboot this Mac\"), any other non-zero rc \
                 refuses the bonded-only load for the boot; and the marker's VERDICT is checked, \
                 not just its existence: `data.get(\"mode2_probe_ok\") is True` — a marker of \
                 another boot or a failed probe is treated as missing (the test writes \
                 mode2_probe_ok=False and the guard RUNS). SCOPED DEMOTION: the guard is keyed \
                 to the capability class that needs it (mode != 2 returns immediately — \"No-op \
                 unless mode == 2\"), ANE_BONDED_WARMUP=0 skips at the operator's risk with the \
                 hazard NAMED (\"a bonded-only load right after a reboot can hang the ANE until \
                 the next reboot\"), and =force re-runs it. DEDUP re-run at this HEAD \
                 (2026-12-23, batch lane): grep warmup/warm-up/cold.boot/boot.marker/ \
                 bootsessionuuid/bonded over the ane corpus — ZERO owners (the one fleet hit = \
                 entries_188's cold-boot-ramp warmup clause, a measurement-honesty bench warmup, \
                 not a boot-scoped capability probe — unrelated plane). KINSHIP: B445's \
                 capability-probe face (folded on objc-exception-boundary-tri-state-typed, \
                 `OnceLock<Result>` memoizing INCLUDING the failure) is the PROCESS-scoped pole \
                 — its memo dies with the process and a restart re-probes; THIS is the \
                 BOOT-scoped pole — the certified state outlives every process of the boot, so \
                 per-process re-probing is waste and per-boot memoization is the correct scope; \
                 compose (memoize at the scope of the state being certified, never wider, never \
                 narrower). Typed-refusal kins: ane-package-size-build-gate-before-kernel-panic \
                 (the A7 load-time gate against an uncatchable failure class — THIS is its \
                 post-boot runtime twin: the gate against a HANG class) and the driver \
                 typed-refusal family (the D6/D7 face rows folded on \
                 ane-cap-wall-window-aliasing-two-part-witness). REGIME: any capability whose \
                 failure mode is a hang (bonded-mode accelerator dispatch, driver-config \
                 dependent fast paths, post-reboot service warmup) served through a per-boot \
                 probe + boot-keyed marker. ANTI-REGIME: failures that arrive as errors \
                 (exception handling is the right tool); state that dies with the process (the \
                 B445 OnceLock posture); capabilities where the probe costs more than the hang \
                 risk. Fixture: src/domains/ane/corpus/fixtures/b598_ane.rs (f598_r6_* — the \
                 boot-scoped memoization model, the boot-vs-process scope contrast, the \
                 fail-closed stop). {ANNOTATION}. Sources: {ANEM_Q4} (scripts/ane_guard.py \
                 :1-17, :31, :38-45, :48-57, :71-109; tests/test_ane_guard.py:56-79; \
                 docs/ANE_COMPILE_MODE_POLICY.md section 8a)."
            )),
        },
        // ── R7 (C+) — vendor power cliff: pure-kernel probe + proactive ──
        AneRule {
            rule_id: "vendor-power-cliff-pure-kernel-probe-proactive-backend-switch".to_string(),
            ane_concept: "the OS thermal signal is BLIND to vendor power management (a 3.10x GPU \
                          clock clamp lands while ProcessInfo.thermalState still reads nominal) \
                          — a pure kernel's latency (zero CPU/ANE/SSD involvement) is an exact \
                          clock probe that classifies the discrete P-states, and the remedy is a \
                          PROACTIVE backend switch through a leaky power budget, never a \
                          reactive switch after the floor has bitten"
                .to_string(),
            trigger: "a sustained serving loop on a power-managed accelerator whose reported \
                      thermal state stays nominal through a measured multi-x slowdown, where a \
                      cheap second backend exists and the floor arrives on a timescale the \
                      budget can see"
                .to_string(),
            buggy_code: r#"// The vendor power cliff is trusted to the OS thermal signal, and
// the backend is switched REACTIVELY — after the decode rate has
// already collapsed. The thermal read stays `nominal` straight through
// the clamp (the signal is blind), so the switch fires only once the
// floor has bitten and the handoff starts with the bucket depleted.
fn decode_turn(ctx: &mut TurnCtx) {
    if thermal_state() != Thermal::Nominal {
        switch_backend(Backend::Ane40L); // too late: reactive (Rejected)
    }
    let t = gpu_shexp_decode(&ctx.prompt, ctx.budget);
    ctx.emit(&t);
}

#[derive(PartialEq, Clone, Copy)]
enum Thermal {
    Nominal,
    Fair,
}

#[derive(Clone, Copy, PartialEq)]
enum Backend {
    GpuShExp,
    Ane40L,
}

struct TurnCtx {
    prompt: Vec<u8>,
    budget: usize,
    out: Vec<u8>,
}

impl TurnCtx {
    fn emit(&mut self, tokens: &[u8]) {
        self.out.extend_from_slice(tokens);
    }
}

fn thermal_state() -> Thermal {
    Thermal::Nominal
}

fn switch_backend(_b: Backend) {}

fn gpu_shexp_decode(_prompt: &[u8], _budget: usize) -> Vec<u8> {
    Vec::new()
}"#
                .to_string(),
            fixed_code: r#"// FIXED: the pure-kernel probe (head_ms, zero CPU/ANE/SSD
// involvement) is the clock witness; a leaky power budget + the ladder
// arm the switch PROACTIVELY — before the floor, while a < 1 us toggle
// with zero reload and zero KV reset makes the gate free to be
// conservative — and once on the second backend it stays (both
// flip-back postures measured worse).
const MID_EXIT_MS: f64 = 7.8;
const WARMUP_CYCLES: u32 = 16;

fn decode_turn(ctx: &mut TurnCtx) {
    ctx.bucket.refill_idle(ctx.idle_secs);
    let head = head_ms_probe(); // pure kernel: an exact clock witness
    let pstate = classify(head, &LADDER); // discrete P-states
    if pstate == PState::Floor
        || ctx.thermal != Thermal::Nominal
        || (ctx.cycles >= WARMUP_CYCLES && ctx.head4_avg() >= MID_EXIT_MS)
        || ctx.bucket.drained()
    {
        switch_backend(Backend::Ane40L); // < 1 us, zero reload, zero KV reset
        ctx.on_ane = true; // and it STAYS (flip-back rejected)
    }
    let t = if ctx.on_ane {
        ane40l_decode(&ctx.prompt, ctx.budget)
    } else {
        gpu_shexp_decode(&ctx.prompt, ctx.budget)
    };
    ctx.emit(&t);
}

#[derive(Clone, Copy, PartialEq)]
enum PState {
    Peak,
    Mid,
    LowMid,
    Floor,
}

const LADDER: [(f64, PState); 3] = [
    (6.5, PState::Peak),
    (10.0, PState::Mid),
    (14.5, PState::LowMid),
];

fn classify(head_ms: f64, ladder: &[(f64, PState); 3]) -> PState {
    for (edge, state) in ladder {
        if head_ms < *edge {
            return *state;
        }
    }
    PState::Floor
}

fn head_ms_probe() -> f64 {
    5.9 // the pure LM-head matvec's latency — the probe itself
}

#[derive(PartialEq, Clone, Copy)]
enum Thermal {
    Nominal,
    Fair,
}

#[derive(Clone, Copy, PartialEq)]
enum Backend {
    GpuShExp,
    Ane40L,
}

struct TurnCtx {
    prompt: Vec<u8>,
    budget: usize,
    idle_secs: f64,
    thermal: Thermal,
    cycles: u32,
    on_ane: bool,
    bucket: Pl2Bucket,
    head: Vec<f64>,
    out: Vec<u8>,
}

impl TurnCtx {
    fn head4_avg(&self) -> f64 {
        let n = self.head.len().min(4);
        if n == 0 {
            return 0.0;
        }
        self.head[self.head.len() - n..].iter().sum::<f64>() / n as f64
    }

    fn emit(&mut self, tokens: &[u8]) {
        self.out.extend_from_slice(tokens);
    }
}

struct Pl2Bucket(f64);

impl Pl2Bucket {
    fn refill_idle(&mut self, idle_secs: f64) {
        self.0 = (self.0 + 0.5 * idle_secs).min(15.0);
    }

    fn drained(&self) -> bool {
        self.0 < 3.0
    }
}

fn switch_backend(_b: Backend) {}

fn gpu_shexp_decode(_prompt: &[u8], _budget: usize) -> Vec<u8> {
    Vec::new()
}

fn ane40l_decode(_prompt: &[u8], _budget: usize) -> Vec<u8> {
    Vec::new()
}"#
                .to_string(),
            family: AneFamily::Serving,
            notes: Some(format!(
                "THE LAW, verbatim at the pin (docs/SHARED_EXPERTS_ANE_VS_GPU_STUDY.md): \"GPU \
                 Shared Experts consistently hit a sharp 3.10x GPU clock cliff at t ~= 27-35 \
                 seconds — even while ProcessInfo.thermalState still reported nominal\" — THE OS \
                 THERMAL SIGNAL IS BLIND to vendor power management: CLPC enforces its clamp \
                 INSIDE the nominal band, so an armed cliff and a nominal read coexist (the \
                 blind-signal case is the rule's premise, not an edge). THE PROBE IS A PURE \
                 KERNEL: \"head_ms (248K Q5_K LM Head matvec) is a 100% pure Metal GPU kernel \
                 with zero CPU, ANE, or SSD I/O involvement, it serves as an exact hardware \
                 clock probe\" — a pure kernel's latency is a CLOCK WITNESS: \"head_ms revealed \
                 three discrete GPU P-states enforced by iOS CLPC long before \
                 ProcessInfo.thermalState leaves nominal\" (the measured ladder: Peak/PL2 \
                 5.7-6.0 ms = 1.00x, Mid 7.4-8.6 ms ~= 0.72x, Low-Mid 12.3-13.1 ms ~= 0.46x, \
                 Floor 17.3-18.0 ms = 0.32x — the exact 3.10x the title names; the snap is clean \
                 BECAUSE the kernel is pure: nothing else can move it). THE REMEDY IS PROACTIVE, \
                 NEVER REACTIVE: \"reactive (Rejected): Waiting until head_ms already degraded \
                 starts the ANE handoff with an already-depleted PL2 bucket\" — the winner \
                 models the budget: \"a 0..15s bucket (+0.5s per idle second, -0.6s per prefill \
                 second, linearly tapered 15s @ 0K -> 0s @ 16K, zeroed whenever thermal != \
                 nominal, minimum 3.0s hysteresis). Starts eligible turns on GPU ShExp ... then \
                 proactively flips in < 1 us to 40L ANE ShExp ... when the budget drains, \
                 thermal != nominal, or post-warmup (cycles >= 16) 4-cycle head_ms >= 7.8 ms.\" \
                 THE SWITCH IS CHEAP BY CONSTRUCTION, which is what lets the gate be \
                 conservative: \"toggles GPU ShExp <-> 40L ANE ShExp in < 1 us with zero engine \
                 reload, zero memory reallocation, and zero KV-cache invalidation\" (the engine \
                 seam: every layer checks the ANE shared-expert pointer dynamically at runtime, \
                 q4_metal4_full.inc.mm per the study). THE WIN: moving the 40 shared-expert \
                 layers off the GPU keeps GPU power inside the sustained envelope, delaying the \
                 floor ~4x (35 s -> 150 s). THE STATE IS OS-STATE, NOT APP-STATE: \"Survived full \
                 process kill & relaunch\" — a brand-new process resumed at the throttled \
                 P-state, so the probe must run in whatever process serves (the P-state \
                 persists; only the BUDGET is per-turn). IDLE REFILLS: \"Pausing for 20-60s \
                 refills CLPC's short-term PL2 energy bucket ... restored 30+ tok/s for another \
                 ~25-30s\" — and both flip-back postures are REJECTED measurements: \"duty \
                 (Rejected): Flipping back from ANE -> GPU at t = 40s immediately heated the GPU \
                 (head_ms jumped 5.7 -> 8.4 ms)\"; \"Zone 3 gpu_floor flip-back (Tested & \
                 Rejected) ... Staying on 40L ANE once warm is strictly better.\" MAGNITUDES ARE \
                 n=1 iPHONE-SILICON PROVENANCE, NEVER BARS (one Apple A20 Pro, iOS 27.x; the \
                 ladder's ms bands are that device's — the LAW is the probe/classify/switch \
                 structure, the bands re-derive per device). DEDUP re-run at this HEAD \
                 (2026-12-23, batch lane): grep clock probe/P-state/thermalState/power clamp/ \
                 power cliff over the ane + rust_perf + kernel_opt corpora — face targets only \
                 (entries_188's thermal-throttle-counter-delta-witness owns the KERNEL-COUNTER \
                 witness class; entries_140's throttle-probe tri-state owns the probe-verdict \
                 axis; gpu_36's GPU-clock axis is the thermal router) — no owner of a \
                 pure-kernel LATENCY witness or a backend-switch posture. KINSHIP: B517 \
                 single-flight-decode-spin-holds-memory-clock is the SPIN tier (hold the clock \
                 by burning a bounded spin; THIS is the SWITCH tier — move the load off the \
                 constrained unit; same power-management genus, different lever, compose); B537 \
                 w2 thermal-throttle-counter-delta-witness owns the kernel-counter witness \
                 (monotone counters bracket a run) — THIS owns the pure-kernel-latency witness \
                 where no counter is exposed (different evidence surface, compose); entries_74's \
                 heat-axis faces (ane-split-calibration-fit-bandwidth-interference-term's \
                 DRAM-interference axis) name the adjacent measurement plane, cited not merged. \
                 Distinct from ane-split-share-per-silicon-never-interpolated (the SHARE is a \
                 calibrated per-silicon table; THIS is a RUNTIME switch inside one calibrated \
                 split, keyed by a live probe — compose). REGIME: power-managed accelerator \
                 serving where the OS clamp is invisible to the reported thermal state \
                 (iOS-class vendor power management) and a cheap second backend exists. \
                 ANTI-REGIME: hosts whose thermal signal actually leads the clamp (the signal \
                 is enough there); no second backend (report, don't switch — the switch has \
                 nowhere to go); latency-bound single-request serving where a burst-side floor \
                 is acceptable. Fixture: src/domains/ane/corpus/fixtures/b598_ane.rs \
                 (f598_r7_* — the ladder classification, the blind-signal case, the \
                 proactive-before-floor arm, the no-flip-back arm, the idle refill). \
                 {ANNOTATION}. Sources: {ANEM_Q4} (docs/SHARED_EXPERTS_ANE_VS_GPU_STUDY.md \
                 :11-20, :46-63, :83-107)."
            )),
        },
        // ── Batch 606 (Plan 599 / Research 604) — the ane-native binary-point wave:
        // paoloanzn/ane-native PR #26 @ 01e78b4 (BSD 3-Clause — license-clean).
        // The M4-measured accumulator binary-point band: the fixed-point
        // accumulator's precision lever WITHIN fp16 matmul. 1 rule + 1
        // count-neutral face (the face rides B449's notes in-place).
        // ── R1 — the two-sided accumulator band ────────────────
        AneRule {
            rule_id: "ane-accumulator-binary-point-two-sided-band".to_string(),
            ane_concept: "the ANE fixed-point accumulator's binary point is a programmable per-program \"
                          private MIL attribute (ANEBinaryPoint), and it is a TWO-SIDED band: \"
                          increment 2^-B (products below round to zero BEFORE addition) vs overflow \"
                          threshold 2^(31-B) (partial sums past stick at +/-Inf even when later terms \"
                          cancel) — each +1 bit halves BOTH, so the fit is a band [ceil(-log2 p_min), \"
                          31 - ceil(log2 s_max)] over the workload's smallest retained product p_min \"
                          and largest partial sum s_max; outside the band the remedy DIFFERS by side: \"
                          overflow-no-fit partitions the accumulation dimension, underflow-no-fit \"
                          PRESCALES the operand (partitioning does nothing below the 2^-31 floor)"
                .to_string(),
            trigger: "an ANE fp16 matmul whose accumulated rows lose small products to rounding or \"
                      whose sums saturate to inf mid-accumulation — any precision plan that moves \"
                      the accumulator binary point, or that answers an overflow or underflow loss \"
                      with a single-side remedy"
                .to_string(),
            buggy_code: r#"// The accumulation plan is ONE-SIDED: overflow is answered by
// partitioning the reduction, and underflow is answered the
// same way — but products below the 2^-31 floor are
// unrepresentable at ANY binary point, so the partition arm
// silently rounds them to zero regardless; and the overflow
// arm clamps instead of refusing, hiding the stick-at-inf.
fn plan_accumulation(products: &[f16], partials: &[f16]) -> Plan {
    let p_min = products.iter().cloned().fold(f16::MAX, f16::min);
    let s_max = partials.iter().cloned().fold(f16::ZERO, f16::max);
    if s_max > f16::from_f32(2f32.powi(15)) {
        // overflow: split the reduction (clamp the rest)
        return Plan::Partition { chunks: 4, clamp: true };
    }
    if p_min < f16::from_f32(2f32.powi(-15)) {
        // underflow: ALSO partition (wrong side — does nothing)
        return Plan::Partition { chunks: 4, clamp: false };
    }
    Plan::Single
}

enum Plan {
    Single,
    Partition { chunks: u32, clamp: bool },
}
"#
            .to_string(),
            fixed_code: r#"// FIXED: the plan derives the band FIRST, then routes by the side
// that has no fit — overflow-no-fit partitions the accumulation
// dimension; underflow-no-fit prescales the operand; the refuse
// path is TYPED so underflow can never quietly ride the
// partition arm.
fn plan_accumulation(products: &[f16], partials: &[f16]) -> Result<Plan, NoFit> {
    let p_min = min_abs(products);
    let s_max = max_abs(partials);
    let lo = ceil_log2_inv(p_min); // smallest B that keeps p_min off the floor
    let hi = 31 - ceil_log2(s_max); // largest B whose 2^(31-B) clears s_max
    if lo <= hi {
        return Ok(Plan::BinaryPoint { bits: pick_in(lo, hi) });
    }
    if s_max > threshold_at(lo) {
        return Err(NoFit::Overflow); // -> partition the accumulation dimension
    }
    Err(NoFit::Underflow) // -> prescale the operand; never partition
}

enum NoFit {
    Overflow,
    Underflow,
}
"#
            .to_string(),
            family: AneFamily::Numerics,
            notes: Some(format!(
                "THE LAW, verbatim at the pin (docs/api-guide.md 'Set the accumulator binary point'): \
                 'The private MIL attribute ANEBinaryPoint requests B fractional bits in the ANE \
                 fixed-point accumulator. Operands and outputs remain FP16.' 'On this M4, each step \
                 halves both the accumulation increment (2^-B) and the positive overflow threshold \
                 (2^(31-B)). At B = 20, summing 64 products of 2^-10 x 2^-10 gives 2^-14. At B = 16, \
                 the same products round to zero. At B = 31, even a partial sum of 1 can overflow \
                 before later terms cancel it.' VERIFIED BAND 4..=31 (all 28 integers on M4 + \
                 macOS 26.7.1); emission rides the program(1.3) header as ANEBinaryPoint = int32(B), \
                 ONLY when requested (unset = compiler default, byte-identical MIL — their preflight \
                 asserts the attribute is absent and the exact program(1.3) prefix for unset graphs); \
                 one setting covers the WHOLE program including every row/width partition; \
                 out-of-range -> ANE_ARGUMENT leaving the prior setting intact; sealed graph -> \
                 ANE_STATE. PUBLISHED PROBE ROWS (license-clean goldens): row mean of four 0.0625 \
                 products at B=4/6/31 -> 0, 0.0625, 0.0625; row mean of [0,1,1,2] at B=4/6/31 -> \
                 1, 1, inf; products alternating 2^-13/2^-20 -> B=4 both vanish, B>=20 both exact; \
                 the exact sum 64x16x2^-10 = 1 fits FP16 but overflows the B=31 accumulator (inf, \
                 both rows). THE B=16 INSTANCE REPRODUCES THE M2 PIN (B449's rule_id: \
                 ane-mac-parity-reference-is-chip-model-not-host-ieee): increment 2^-16, \
                 threshold 2^15 — the M2 contract exactly; the accumulator MECHANISM generalizes \
                 with B as the parameter. FACE on B449 (in-place, this batch): the generation-pin \
                 open question now carries a PARTIAL M4 answer (32-bit fixed point, B programmable \
                 4..31, B=16 = the M2 point); the UNMEASURED halves are named (product-drop rule, \
                 NaN-own-sign, denormal-keep, ties-away, fp16-output conversion) and the M4 \
                 compiler DEFAULT B is UNKNOWN — never imply 16. THREE-REGIME DECISION CONTENT per \
                 verdict condition 1: (a) B fits the band [ceil(-log2 p_min), 31 - ceil(log2 \
                 s_max)] -> set it; (b) overflow side no-fit -> PARTITION the accumulation \
                 dimension; (c) underflow side no-fit -> PRESCALE the operand (products below the \
                 2^-31 floor are unrepresentable at ANY B; partitioning does nothing for them — \
                 the refuse path must be TYPED so underflow cannot quietly ride the partition arm; \
                 prescale composes ane-fp16-range-scale-folds-into-linear-operand). Dedup at \
                 authoring HEAD (2026-12-24, batch lane): binary.point|BinaryPoint + 2^(31|overflow \
                 -threshold vocabulary over src/domains/ — ZERO owners; cousins COMPOSE: B449 (the \
                 M2 instance at B=16), kernel_opt deterministic-moe-accumulate-fixed-point-atomic \
                 (the HOST fixed-point grid as the determinism lever vs THIS the HARDWARE band \
                 attribute — grid-vs-band, compose), ane-fp16-range-scale-folds-into-linear-operand \
                 (regime (c)'s prescale), B517 single-flight-decode-spin (unrelated axis). REGIME: \
                 fp16 ANE matmul accumulation whose workload's p_min/s_max sit outside the \
                 compiler's default point; device/OS support is PRIVATE-ATTRIBUTE dependent \
                 (Apple may remove; other compilers reject or ignore). ANTI-REGIME: workloads \
                 already inside the default band (omit the attribute — the ordinary calls are \
                 byte-identical); hosts without the attribute (report, don't tune). M4-ONLY \
                 MEASUREMENT: n=1 device class, the bands are that config's — the LAW is the \
                 two-sided band + the side-differentiated remedy, the numbers re-derive per host. \
                 No home firing until a first-hand cell on our M1-class/M5-Ultra fleet (the \
                 generation-pin open question rides katgpt-rs Issue 1287, OPEN/UNCLAIMED at \
                 authoring — left to its own lane). Fixture: \
                 src/domains/ane/corpus/fixtures/b606_ane.rs (f606_r1_band — regime (a) fit, \
                 regime (b) overflow falsifier, regime (c) underflow falsifier). {ANNOTATION}. \
                 Sources: {ANE_NATIVE} (docs/api-guide.md :98-118; include/ane/ane.h :94-104; \
                 src/ane.cpp :938-945; examples/graph/binary_point.{{c,cpp}})."
            )),
        },
    ]
    .into_iter()
    .collect();

    Corpus::new(entries)
}

#[cfg(test)]
mod tests;
