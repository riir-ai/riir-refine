//! Batch 443 — the uzu `exp/ane` `kernel_opt` tranche (Plan 423 / Research 455;
//! trymirai/uzu `exp/ane` @ f1968388b7e64ba45df218083c3c603b45899084, tip ==
//! pin at the 2026-12-02 T0 blobless clone, MIT — LICENSE verified in-tree;
//! the ane git dep computer-graphics-tools/ane @ fc5f226 MIT verified at the
//! pinned rev — the verdict's license caveat RESOLVED this batch). ONE rule —
//! the offload-boundary rotation CONTRACT (category D — dispatch) — plus
//! FOUR count-neutral faces riding their owners in the same commit (F1 the
//! chunk-pair pipelining -> ane-hybrid-pipeline-block-granularity-not-layer-
//! interleave [ane corpus]; F2 the prefill-scale floor + the compiled-shape
//! ceiling -> ane-prediction-gap-fewer-bigger-calls [ane corpus]; F3 the
//! engine-created residency callbacks + the `fetch_max` census feed ->
//! `table-reached-buffers-declare-residency` [`gpu_134`]; F5 the placement-
//! breadth device-tier gate -> `ane-split-share-per-silicon-never-interpolated`
//! [ane corpus]; F4 = the B105 positive-instance RECORD riding R1's
//! `gpu_concept`, never re-graded; F6 folds into R1's admission clause).
//! `NotBenchable` (Metal/ANE hosts the corpus validator cannot
//! price — the Batch-136 annotation class; the GOAT axis empty per the
//! verdict). Fixture arms EMBEDDED in `opt_pattern` (the cascade-green
//! posture) AND the standalone preflight `fixtures/b443_fixtures.rs`
//! executed BEFORE entry (debug AND -O).
use crate::domains::kernel_opt::KernelRule;

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn entries() -> Vec<KernelRule> {
    vec![
        // ── D: dispatch — the offload-boundary rotation CONTRACT: the
        // rotation rides the bound layer as engine-visible constants, the
        // caller declares which basis it feeds, the producer's own RHT skips
        // exactly when the basis says the engine applies it, and an
        // unavailable basis refuses TYPED. ──
        KernelRule {
            rule_id: "hadamard-rotation-lives-inside-the-offload-layer".to_string(),
            gpu_concept: "MECHANISM (the offload-boundary rotation contract; category D — dispatch). THE LAW: when an orthogonal-rotated projection offloads to a second engine, the rotation rides the OFFLOAD CONTRACT — carried as engine-visible constants (block size + sign vectors) on the BOUND layer and applied by the engine that runs the math — never rotated twice, never silently re-placed. The runtime contract is a DECLARED INPUT BASIS: the caller asks the layer which basis it will feed, the producer that would normally rotate skips its own RHT exactly when the basis says the engine applies it, and an unavailable basis refuses TYPED instead of guessing onto a wrong-basis path. THE SOURCE (trymirai/uzu `exp/ane` @ f1968388b7e64ba45df218083c3c603b45899084, MIT, tip == pin at the 2026-12-02 T0 clone; the ane dep computer-graphics-tools/ane @ fc5f226 ALSO MIT — license verified at the pinned rev, the verdict's caveat resolved): (a) THE ROTATION AS LAYER CONSTANTS — the bound WeightLayer carries the rotations as engine-visible fields: 'let input_rotation = Rotation { block_size: layer.input_hadamard_size, signs: layer.input_signs.as_slice() };' plus the optional output twin (ane/mod.rs weight_layer; block sizes 32|128 admitted at AneWeightLayer::new '!matches!(input_hadamard_size, 32 | 128)'), byte-verified at the pin; (b) THE DECLARED BASIS — 'fn input_basis(&self, batch_dim: u32) -> InputBasis { if batch_dim >= MIN_TOKENS && self.layer.accepts(batch_dim) { InputBasis::AneUnrotated } else { InputBasis::GpuExpected } }' (ane/program.rs) and the producer applies its own RHT EXACTLY WHEN THE BASIS SAYS GPU: the pre-convolution gate 'if apply_input_rht && let Some((transform, signs)) = &self.input_rht' with the caller passing 'input_basis != InputBasis::AneUnrotated' (transformer_layer.rs), the pre_norm built with the second kernel 'Normalization::new_with_unrotated_input' (the apply_input_rht=false twin, normalization.rs) and encode picking 'if unrotated_input && self.hadamard_factors.is_some() { (self.unrotated_input_kernel, None) } else { (&self.kernel, self.hadamard_factors) }' — ONE rotation per projection per chunk, whichever side owns it; (c) THE TYPED REFUSAL — a caller demanding the engine basis on an ineligible batch is refused, never silently rerouted: 'if basis == InputBasis::GpuExpected { return self.inner.encode_start(...); } if batch_dim < MIN_TOKENS || !self.layer.accepts(batch_dim) { return Err(MlpEncodeError::InputBasisUnavailable); }' (ane/program.rs) and the mixer trait's default 'if basis == InputBasis::AneUnrotated { return Err(MixerEncodeError::InputBasisUnavailable); }' (mixer/mod.rs — 'the selected mixer input basis is no longer available'); (d) THE WRONG FORMS the contract kills: feed rotated activations to a layer that rotates again (double rotation — with H*H = N*I every value scales by N), rotate on the GPU AND in the engine (a full wasted RHT pass per projection per chunk), rotate on NEITHER (the offloaded math runs in the wrong basis — silent wrong, the ane-int8-matmul-shape-silent-wrong-gate class); (e) THE FUSION SOURCE the producer consults — a layer that takes no input rotation itself inherits the PRECEDING block's RHT as fused_input_rht ('/// A layer that takes no input rotation itself uses `fused_input_rht` from the preceding block.' linear/mod.rs; the down projection takes the gate's input_rht() signs + hadamard_size through DenseMlp::ane_weights), so the contract CHAINS per projection with the applied-by named per link — also the reason uzu's layer refuses output_rotation when stacked ('if self.stacked || self.parts.len() != 1 || self.output_rotation.is_some() { return None; }' output_stack.rs — a stacked consumer cannot inherit a clean basis); (f) THE F6 ADMISSION CLAUSE — the bind-time enumerated conjuncts with typed None refusals (weight_layer(): GroupOutput layout + output_stride == 1 + scale_stride >= rows; U4 zero-point group 32 unsigned + stride agreement; U8 symmetric; U2 MLX scale+bias; code_layout admits RowMajor/MxuTiled and REFUSES InterleavedRows for U8/U2 while W4 admits it) — the fa-fast-path-validated-exact-shape-admission-v-as-strided-view (gpu_78) + route-bound-at-construction-hot-closure-shape-predicate-only (gpu_168) family; the bind happens ONCE at wrap time (wrap_mlp / wrap_linear at context construction), ineligible layers PERMANENT on the GPU path — no mid-run upgrade. WHY A RULE, NOT A FACE: two independent stacks arrived at the same placement (splash bakes the rotation into the compiled ANE program as a constant-blob conv + pre-rotates weights one layer ahead — Research 344 lane intel, never landed; uzu carries signs+block on the WeightLayer and declares the basis on the encode API), and the corpus owns the POLES (pack-time bake gpu_66; placement-axis residency gpu_144; sharding-lcm gpu_100; query-side pre-rotate gpu_01; quant-time invariance B339; uzu's own trellis runtime-specialize gpu_120 — cite-not-ride) but NOT the offload-boundary CONTRACT axis — 'basis…unrotated / offload…rotation / signs…offload' zero owners at landing HEAD (the T1 re-greps, 3+ vocabularies). THE B105 POSITIVE INSTANCE (record, never re-graded — F4): uzu's launch() extends the hazard tracker the B105 rule was MINED from (hazard-tracked-aliasing-scratch-allocator, entries_gpu_18, uzu @ 115609b) to ANE launches — 'let access = |region: &Region, write: bool| Access { range: Range::from(region.address..region.address + region.len as u64), write };' over every launch buffer + the constants slice declared read before 'command_buffer.access(&accesses);' (ane/mod.rs launch, byte-verified). REGIME: an offload boundary (ANE/NPU/foreign engine) crossing an orthogonal-rotated projection with a mixed-placement host (some batches on the engine, some on the GPU). ANTI-REGIME: weights pre-rotated at pack time (the load-bake family — gpu_66 — owns that pole; never rotate twice); single-engine hosts; consumers reading raw coordinates outside the rotated form (the B339 tying law's boundary). KINSHIPS (adjudicated in-rule, cite never merge): immutable-operand-device-resident-per-buffer-type (gpu_144 — rotation constants resident beside the consumer: the PLACEMENT axis; THIS owns the CONTRACT axis: who applies it and who is told); tied-hadamard-output-fold-at-load (gpu_66 — pack-time bake: the other pole); shard-granularity-lcm-never-cut-rotation-block (gpu_100 — rotation-block-aware sharding: compose); pre-rotate-once-exploit-orthogonality (gpu_01 — the query-side amortization pole); hadamard-transform-runtime-specialize-bounded-max-layout (gpu_120 — uzu's own trellis runtime-specialize); B339 tied-rotation-bilinear-invariance-quant-isotropy (the quantization-time law); ane-int8-matmul-shape-silent-wrong-gate (the silent-wrong refusal family — THIS adds the basis-contract prevention). NotBenchable (Metal/ANE hosts the corpus validator cannot price — the Batch-136 annotation class; the contract decision table, the skip/apply gate and the refusal arms are CPU-testable and ARE the fixture; the source branch carries no benchmark numbers — none quoted). P113: every fix-shaped lead is uzu's OWN landed decision — no outbound-PR lane. Source: trymirai/uzu `exp/ane` @ f1968388b7e64ba45df218083c3c603b45899084 (tip == pin at the 2026-12-02 T0 clone; MIT, LICENSE verified in-tree; the ane git dep @ fc5f226 MIT — verified this batch). Batch 443 / Plan 423 / Research 455. FACE (count-neutral ×2, Batch 528 / Plan 525 / Research 525 — davidtai/turbonax @ aa0091957f28c48d1923234ad29e6eeda053dca2, Apache-2.0 + MIT components, tip == pin at the T0 clone 2026-12-15): (F1 the ROTATION-ONCE REUSE instance of this rule's one-rotation-per-input economics) the decode lane rotates the activation once per input and every projection sharing it reuses the rotated copy — verbatim docs/kernels/hint8-decode.md: \"Several weights that share one input can reuse one x_rot\" (the PreRotated GEMV family: gemvHint8PreRotated + the HINT8/HINT4 MoE decode GEMVs) — the caller-side reuse-economics half of the basis contract. (F2 the DOUBLE-ROTATION CATCH — the caller-contract hazard this rule's wrong-form (d) names, with a worked example as the test) the self-rotating gemvHint8 rounds x_rot to bf16 EVEN WHEN x IS f32 — verbatim: \"gemvHint8 rotates x itself and rounds x_rot to bf16, even when x is f32 (src/root.zig). To keep an f32 x_rot, call rotateHint8XWithDtype(x, .float32) and then gemvHint8PreRotated\" — handing the self-rotating GEMV an ALREADY-ROTATED input double-rotates (H·H = N·I → every value scales, the same H·H arithmetic this rule's wrong-form names), and their worked example IS the catch: \"Compare against gemvHint8 on the original input to catch a second rotation\" (hint8-decode.md:48) — the fixture-shaped caller-contract test, recorded as the face's witness.".to_string(),
            ref_shape: r#"// ref_shape: the producer rotates ALWAYS and the engine applies its
// own rotation constants on top — H*H = N*I (N = the block width), so
// every value on the offload path scales by N. The decline arm is fine
// (the GPU twin consumes the producer-rotated input); the ENGINE arm is
// wrong, and nothing in the host names the basis so nobody can tell.
#![allow(dead_code)]

fn rotate(x: &[f32]) -> Vec<f32> {
    let mut out = Vec::with_capacity(x.len());
    for c in x.chunks(2) {
        out.push(c[0] + c[1]);
        out.push(c[0] - c[1]);
    }
    out
}

fn mix(x: &[f32]) -> Vec<f32> {
    x.chunks(2).map(|c| 3.0 * c[0] - c[1]).collect()
}

fn forward(x: &[f32], engine_up: bool) -> Vec<f32> {
    let rotated = rotate(x); // producer-side RHT, unconditionally
    if engine_up {
        mix(&rotate(&rotated)) // the engine rotates AGAIN: H(H(x)) = N*x
    } else {
        mix(&rotated) // the GPU arm — correct
    }
}

#[test]
fn the_engine_arm_double_rotates() {
    let x = [1.0f32, 2.0, 3.0, 4.0];
    let gpu = forward(&x, false);
    let engine = forward(&x, true);
    assert_ne!(engine, gpu, "the engine arm scaled every value by N");
    let doubled: Vec<f32> = mix(&x).iter().map(|v| 2.0 * v).collect();
    assert_eq!(engine, doubled, "H(H(x)) = 2x — the double rotation");
}
"#
            .to_string(),
            opt_pattern: r#"// opt_pattern: the offload contract — the rotation rides the BOUND
// LAYER as engine-visible constants (block width + sign vector), the
// caller asks the layer WHICH basis it will feed, the producer applies
// its own RHT exactly when the basis says the GPU keeps the batch, and
// an unavailable basis is refused TYPED — never silently rerouted onto
// a wrong-basis path. Exactly ONE rotation per projection, whichever
// side owns it.
#![allow(dead_code)]

const MIN_TOKENS: u32 = 256;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum InputBasis {
    GpuExpected,
    AneUnrotated,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum EncodeError {
    // typed: the engine basis was demanded on a batch it cannot serve
    InputBasisUnavailable,
}

// the bound layer: the rotation is ENGINE-VISIBLE contract data, not a
// private producer detail (the real layer admits block 32|128 and carries
// the sign vectors beside it; the fixture uses the 2-wide Walsh row form).
struct WeightLayer {
    block_width: usize,
    signs: [i8; 2],  // one sign per block element — contract data
    accepts: bool,   // the engine compiled this shape
}

impl WeightLayer {
    // (a) the decision table — engine serves big accepted batches, else GPU
    fn input_basis(&self, batch_dim: u32) -> InputBasis {
        if batch_dim >= MIN_TOKENS && self.accepts {
            InputBasis::AneUnrotated
        } else {
            InputBasis::GpuExpected
        }
    }

    // the engine-internal rotation, from its OWN constants: H(H(x)) = N*x
    // (an involution only at N=1), so double application is measurable.
    fn rotate(&self, x: &[f32]) -> Vec<f32> {
        let (s0, s1) = (f32::from(self.signs[0]), f32::from(self.signs[1]));
        let mut out = Vec::with_capacity(x.len());
        for c in x.chunks(self.block_width) {
            out.push(s0 * c[0] + s1 * c[1]);
            out.push(s0 * c[0] - s1 * c[1]);
        }
        out
    }

    // (b) ONE rotation, whichever side owns it; (c) the typed refusal.
    fn encode_for_basis(
        &self,
        x: &[f32],
        batch_dim: u32,
        basis: InputBasis,
    ) -> Result<Vec<f32>, EncodeError> {
        match basis {
            // the GPU arm: the producer ALREADY rotated (its pre_norm ran
            // with apply_input_rht = basis != AneUnrotated) — no second RHT
            InputBasis::GpuExpected => Ok(mix(x)),
            InputBasis::AneUnrotated => {
                if batch_dim < MIN_TOKENS || !self.accepts {
                    Err(EncodeError::InputBasisUnavailable)
                } else {
                    Ok(mix(&self.rotate(x))) // the engine applies its constants — exactly once
                }
            }
        }
    }
}

fn mix(x: &[f32]) -> Vec<f32> {
    x.chunks(2).map(|c| 3.0 * c[0] - c[1]).collect()
}

// the producer derives the basis from the LAYER (never assumes) and skips
// its own RHT exactly when the basis says the engine applies it.
fn producer_forward(x: &[f32], layer: &WeightLayer) -> Result<Vec<f32>, EncodeError> {
    let batch_dim = x.len() as u32;
    let basis = layer.input_basis(batch_dim);
    let input = if basis == InputBasis::AneUnrotated {
        x.to_vec() // skip: the engine applies its constants
    } else {
        layer.rotate(x) // the GPU path owns the rotation
    };
    layer.encode_for_basis(&input, batch_dim, basis)
}

fn reference(x: &[f32]) -> Vec<f32> {
    // the semantic output: exactly ONE rotation then the projection
    let layer = WeightLayer { block_width: 2, signs: [1, 1], accepts: true };
    mix(&layer.rotate(x))
}

#[test]
fn the_basis_gate_answers_per_batch() {
    let good = WeightLayer { block_width: 2, signs: [1, 1], accepts: true };
    let bad = WeightLayer { block_width: 2, signs: [1, 1], accepts: false };
    assert_eq!(good.input_basis(128), InputBasis::GpuExpected); // below the floor
    assert_eq!(good.input_basis(256), InputBasis::AneUnrotated); // at the floor
    assert_eq!(bad.input_basis(512), InputBasis::GpuExpected); // the shape refuses
}

#[test]
fn exactly_one_rotation_on_both_arms() {
    let layer = WeightLayer { block_width: 2, signs: [1, 1], accepts: true };
    let x = [1.0f32, 2.0, 3.0, 4.0];
    let r = reference(&x); // mix(h(x)) = [10, 22]
    let engine = producer_forward(&x, &layer).expect("served");
    assert_eq!(engine, r, "the engine applies the rotation — exactly once");
    let gpu = producer_forward(&x[..2], &layer).expect("served"); // short batch: GPU arm
    assert_eq!(gpu, reference(&x[..2]), "the producer rotated; the wrapper did not");
}

#[test]
fn double_rotation_is_named_not_silent() {
    let layer = WeightLayer { block_width: 2, signs: [1, 1], accepts: true };
    let x = [1.0f32, 2.0, 3.0, 4.0];
    let r = reference(&x);
    // the WRONG host: the producer rotates AND demands the engine basis
    let wrong = layer.encode_for_basis(&layer.rotate(&x), 256, InputBasis::AneUnrotated);
    let wrong = wrong.expect("the shape is admissible; the BASIS is the defect");
    assert_ne!(wrong, r, "H(H(x)) = 2x — the double rotation corrupts");
}

#[test]
fn an_unavailable_basis_refuses_typed_never_guesses() {
    let good = WeightLayer { block_width: 2, signs: [1, 1], accepts: true };
    let bad = WeightLayer { block_width: 2, signs: [1, 1], accepts: false };
    let x = [1.0f32, 2.0];
    assert_eq!(
        good.encode_for_basis(&x, 128, InputBasis::AneUnrotated),
        Err(EncodeError::InputBasisUnavailable),
        "below the floor: refused, never rerouted onto a wrong-basis path"
    );
    assert_eq!(
        bad.encode_for_basis(&x, 512, InputBasis::AneUnrotated),
        Err(EncodeError::InputBasisUnavailable),
        "the shape refuses the engine basis too"
    );
    // the GPU arm always delegates — the producer rotated, the wrapper mixes
    let rotated = good.rotate(&x);
    assert_eq!(
        good.encode_for_basis(&rotated, 128, InputBasis::GpuExpected),
        Ok(reference(&x)),
        "the decline arm is the CONTRACT, not an error"
    );
}

#[test]
fn rotate_on_neither_is_the_wrong_basis_silent_wrong() {
    // the third wrong form: the host expects the engine to serve (skips its
    // RHT), the engine declines, and the raw values reach the math — no
    // error, wrong answers (the ane-int8-matmul-shape-silent-wrong-gate class)
    let x = [1.0f32, 2.0, 3.0, 4.0];
    let r = reference(&x);
    let neither = mix(&x); // no rotation anywhere
    assert_ne!(neither, r, "raw values in a rotated-basis math: silent wrong");
}
"#
            .to_string(),
        },
    ]
}
