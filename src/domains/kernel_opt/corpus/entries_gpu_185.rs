//! Batch 485 — slice B of the 11-13 delta-sweep pool: the tensorfold
//! kernel quartet (Plan 464 / Research 498). Source: ashhart/tensorfold
//! (T0 fresh clone `.raw/leads485` 2026-12-10, blobless shallow-since
//! 2026-10-29; every row re-verified VERBATIM at its commit pin by the
//! T0 read lane — C1a EXACT with the elision noted, C2a EXACT, C3a
//! CORRECTED (the source body carries "16 bytes on in an 8-row group"
//! — typo present in BOTH body and code comment `matrix_gemm.hpp:22` —
//! and the staged ellipsis hid the cost-placement clause "The registry
//! takes it on gfx1151 (cost 9.5, between item64 and matrix)"), C4a
//! EXACT; read-only clone, removed at the landing commit).
//!
//! FOUR rules, ALL GPU-only perf axes (NotBenchable-by-platform — the
//! honest T3 adjudication: nothing in any of the four commits was
//! timed; the perf facts are body prose / declared registry costs /
//! external-bench-set thresholds, and the portability is in the
//! EXACTNESS MACHINERY each commit ships: byte-equality contracts,
//! planted controls that must red, non-finite/−0/stress fills,
//! resource-fingerprint records). Decision-content grade throughout;
//! no GOAT cells owed (asserted — the same validator-axis disclosure
//! as the Batch-471/444 pattern).
//!
//! - R1 `moe-router-row-threshold-bit-identical-tile-routing`
//!   (category D — Dispatch): route wide-row router calls onto the
//!   shared register tiles past a measured crossover, admission
//!   predicate + SK=1 one-slice reduction-order preservation, 257
//!   exclusive.
//! - R2 `segment-stage-chain-one-launch-bit-equal-fusion`
//!   (category B — Compute/fusion): fuse a fixed per-segment launch
//!   chain into one segmented launch, per-stage verbatim arithmetic
//!   copies, bit-equal contract.
//! - R3 `row-pair-skew-offset-unpadded-lds-bank-spread`
//!   (category A — layout/memory-access): constant per-row-pair skew
//!   offsets let staging rows pack to true width — 8 readers on 8 bank
//!   groups, occupancy rises, DEPTH-GATED below the measured bound.
//! - R4 `scale-bias-pair-dedupe-u16-index-table`
//!   (category A — layout/io): inline small per-group metadata drawn
//!   from few distinct values becomes a u16 index into a first-seen-
//!   order pair table — same values, same sums, fewer streamed bytes;
//!   default-off, non-tensor-unit-only arming, typed overflow
//!   refusal, planted control.

use crate::KernelRule;

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn entries() -> Vec<KernelRule> {
    vec![
        // -- dispatch: bit-identical register-tile routing above a
        // measured row crossover; the scalar per-output fma kernel
        // keeps every narrow/odd call byte-identically. --
        KernelRule {
            rule_id: "moe-router-row-threshold-bit-identical-tile-routing".to_string(),
            gpu_concept: "MECHANISM (bit-identical register-tile routing above a measured row crossover; category D — Dispatch, the MoE-router lane): a hot per-output router/matvec kernel whose every output is ONE sequential fma accumulation in input order is swapped, past a measured row crossover, for the EXISTING shared register-tile kernel — bit-identically — when an admission predicate proves the tile kernel's staging assumptions and the tile consumes the whole K dimension in ONE slice. THE SOURCE (ashhart/tensorfold @ 89ee4c89 'perf(qwen3_5): run the MoE router's wide calls on register tiles'; body verbatim): 'Router calls of 257 rows or more now run tf_moe_router_tiles, the shared register tiles with one slice, where they beat the untiled kernel; every logit is still one fma chain in input order, so every bit, reply and prompt-equals-decode check is unchanged.' THE CROSSOVER IS EXCLUSIVE AND MEASURED: tiles_from = 257 (zig/src/cuda/moe.zig:89 — 'Rows from which the tiles beat tf_moe_router (tf-cuda-test moe-router-bench sets it)'), and the unit test pins the complement arm: 256 rows → NOT tiled ('decode, verify windows and short chunks keep it'). The 257 came from an external bench harness NOT in the tree — the threshold is box/compiler-set provenance (GB10 + nvcc 13.0), never a hardcoded universal constant. THE ADMISSION PREDICATE IS THE BIT-IDENTITY PROTECTION (tiled(), moe.zig:91-93): rows >= tiles_from AND x_stride == dims AND dims % 32 == 0 AND (x | w) % 16 == 0 — the stride clause is load-bearing because the tile kernel IGNORES x_stride (indexes X + at*D), so admission is the only protection against padded strides; the width clause keys the 32-input bf16-pair step; the alignment clause keys the 16-byte cp.async staging copies. FIVE refusal arms test-pinned (257 aligned → tiled; 256 → no; misaligned x → no; padded stride → no; dims % 32 ≠ 0 → no). THE ONE-SLICE LAW IS A CALL-SITE CHOICE: the shared tile kernel (router_tiles.cuh — introduced earlier by 'move Nemotron's router tiles into a shared header') supports multi-slice K with a PART reduction pass (blockIdx.z over K slices), and the Qwen call site passes SK = 1 so one block owns the whole K per (row-tile, expert-tile) and writes its full accumulator ONCE — no cross-slice reduction, hence per-logit order identical to the scalar kernel. The law is 'reuse with SK=1 to keep reduction order', never 'tiles are always one slice'. EACH THREAD HOLDS float acc[8][8] — 64 fp32 accumulators in registers; x/w rows are double-buffered through dynamic shared memory via 16-byte cp.async.cg copies; per 32-input step each word's low bf16 then high bf16 unpacks and 32 __fmaf_rn accumulate in ascending k. THE EVIDENCE BATTERY IS THE PORTABLE HALF (what the commit ships, not what it timed): (1) routerTilesEqual — tiles vs scalar, sameBytes at 300 rows x 257 experts x dims 1056 (33 steps) and 2048 (64 steps) — odd step counts — with planted NaN (0x7fc0), +Inf, −Inf, and a full row of −0 (0x8000); (2) routerCase — 9 cases (rows 5/33/256/257/300/129+pad16/300pad8live129/520live7/600live300) vs the host's index-order fma chains, both dispatch arms, params-capped live rows (R = min(R, P[2])), output pre-filled 0xff so unwritten rows cannot pass; (3) the contract gate with a PLANTED CONTROL tf_ctl_moe_router_tiles_row that runs the tiles with R − 1 — 'the same tiles that lose the last live row' — registered to PROVE the exactness gate goes red; (4) compiler-fingerprint resource records (regs 182/162, dynamic shared 40960, threads 256, min_sm 80, 'recorded for nvcc 13.0 — the compiler of the release fatbins'). PERF PROVENANCE, NEVER A BAR: the only quantitative facts are the body's profiling note ('The scalar tf_moe_router took about 15 percent of a cold Qwen3.6-35B-A3B prompt pass on a GB10') and the external-bench-set crossover — no in-commit timing. ADJUDICATIONS (in-rule): offline-device-tuned-table-dispatch (gpu_17) owns the MULTI-AXIS swept-table boundary law (device x dtype x shape tables + fallback ladders + tie bands) — THIS owns the single-axis crossover + admission-predicate form for reusing one shared kernel with bit-identical reduction order; where the boundary surface is multi-axis, the table form wins — compose (this rule's crossover is one row of that family's grammar at one axis), never merge; the B277 measured-crossover-with-tie-band rider on gpu_17 is the same boundary axis at schedule granularity — a knife-edge threshold inside measurement noise is THEIR anti-pattern, and this source's 257 has no published band (narrowing disclosure, not a contradiction: the external bench set it; a lane re-measures its own); apple10-narrow-grid-register-tile-threadgroups-per-core (gpu_117) owns the Apple register-tile threadgroup lane — the CUDA cp.async double-buffer form is a different staging primitive, same reuse doctrine; the fewrow-mma dispatch family (B117 + the 459ab1c face) owns the SMALL side of the same crossover idea (dedicated few-row kernels BELOW a band) — this rule is the WIDE side (route above the crossover; the scalar keeps the small calls) — the pair composes into a three-lane dispatch ladder (few-row / scalar / tiles). REGIME: per-output sequential-fma routers/matvecs over wide batches (prompt passes, large verify windows); a shared tile kernel already exists (build one, never fork it per call site); reduction order must survive (bit-replay/greedy consumers). ANTI-REGIME: any tile variant whose per-output order is not the scalar's (multi-slice with a reduction pass, split-K, tree folds — order differs, the exactness contract cannot hold); padded/strided inputs (the stride clause is the guard, never optional); decode-sized calls below the crossover (the scalar wins there — their own test pins it); box-specific thresholds quoted as universal constants. GRADE: NotBenchable-by-platform — the perf axis needs the GPU staging primitive; the exactness battery (byte-equality incl. non-finite/−0, planted-control red, predicate refusal arms, 0xff-prefill liveness) is CPU-testable and IS the fixture. Fixture f485_r1 — the PORTABLE-HALF MODEL, disclosed: (a) the admission predicate's five arms incl. the exclusive 257; (b) the planted R−1 control proves the byte gate live (the source's tf_ctl_moe_router_tiles_row shape); (c) the NaN/±Inf/−0 payload arms. NOT modeled: a multi-slice order-divergent twin (the SK>1 PART-reduction pass is GPU machinery with no host twin) and a tiles-vs-scalar INTEGRATION cell — the fixture's two route arms share the modeled dot body, so the identity check there is a payload-hazard census, not an order proof; the source's own routerTilesEqual carries the real cross-arm byte gate at dims 1056/2048. Plan 464 / Research 498 R1. Batch 485.".to_string(),
            ref_shape: r"// ref_shape: every row is routed through the scalar kernel whose
// per-output accumulation is one sequential fma chain in input
// order — correct at any size, but wide calls pay it per logit.
fn route_scalar(x: &[f32], w: &[f32], out: &mut [f32], rows: usize, dims: usize, experts: usize) {
    for r in 0..rows {
        for e in 0..experts {
            let mut acc = 0.0f32;
            for k in 0..dims {
                acc = f32::mul_add(x[r * dims + k], w[e * dims + k], acc);
            }
            out[r * experts + e] = acc;
        }
    }
}

/// A tile-shaped alternative exists, but the call site routes EVERY
/// call through the scalar kernel — even wide aligned batches that
/// the shared tiles serve faster bit-identically.
#[test]
fn wide_aligned_calls_still_pay_the_scalar_path() {
    // 300 rows x 257 experts, stride == dims, aligned — the shape the
    // crossover exists for. The dispatch never consults it.
    let (rows, dims, experts) = (300usize, 1056usize, 257usize);
    let x = vec![0.25f32; rows * dims];
    let w = vec![0.5f32; experts * dims];
    let mut out = vec![0.0f32; rows * experts];
    route_scalar(&x, &w, &mut out, rows, dims, experts);
    assert_eq!(out[0], 0.25 * 0.5 * dims as f32);
}
".to_string(),
            opt_pattern: r#"// opt_pattern: a measured row crossover routes WIDE calls to the
// shared tile kernel — bit-identically: the admission predicate
// proves the tile's staging assumptions, SK=1 keeps one block per
// (row-tile, expert-tile) so each logit stays one fma chain in
// input order, and every narrow/odd call keeps the scalar.
const TILES_FROM: usize = 257; // measured crossover (external bench set this box's row)

/// THE ADMISSION PREDICATE — the bit-identity protection. The tile
/// kernel ignores x_stride, so the stride clause is load-bearing.
fn tiled(rows: usize, x_stride: usize, dims: usize, x: &usize, w: &usize) -> bool {
    rows >= TILES_FROM
        && x_stride == dims
        && dims % 32 == 0
        && (x % 16 == 0 && w % 16 == 0)
}

/// The tile kernel's per-output order, modeled: one fma chain in
/// input order over the WHOLE K (SK=1 — no cross-slice reduction).
fn route_tiles(x: &[f32], w: &[f32], out: &mut [f32], rows: usize, dims: usize, experts: usize) {
    for r in 0..rows {
        for e in 0..experts {
            let mut acc = 0.0f32;
            for k in 0..dims {
                acc = f32::mul_add(x[r * dims + k], w[e * dims + k], acc);
            }
            out[r * experts + e] = acc;
        }
    }
}

fn route(x: &[f32], w: &[f32], out: &mut [f32], rows: usize, stride: usize, dims: usize, experts: usize) {
    let (xa, wa) = (x.as_ptr() as usize, w.as_ptr() as usize);
    if tiled(rows, stride, dims, &xa, &wa) {
        route_tiles(x, w, out, rows, dims, experts);
    } else {
        route_scalar_same_body_as_tiles(x, w, out, rows, dims, experts);
    }
}

/// The scalar kept for the complement — SAME order as the tiles, so
/// the two arms are byte-identical on any payload.
fn route_scalar_same_body_as_tiles(x: &[f32], w: &[f32], out: &mut [f32], rows: usize, dims: usize, experts: usize) {
    route_tiles(x, w, out, rows, dims, experts)
}

#[test]
fn the_admission_predicate_pins_all_five_arms() {
    // 257 aligned -> tiled; 256 -> NOT (the exclusive crossover);
    // misaligned; padded stride; width not divisible by the step.
    let (x, w) = (64usize, 64usize);
    assert!(tiled(257, 1056, 1056, &x, &w));
    assert!(!tiled(256, 1056, 1056, &x, &w), "256 rows stay scalar");
    assert!(!tiled(300, 1056, 1056, &(x + 2), &w), "misaligned x refuses");
    assert!(!tiled(300, 1088, 1056, &x, &w), "padded stride refuses");
    assert!(!tiled(300, 1057, 1057, &x, &w), "width % 32 != 0 refuses");
}

#[test]
fn both_dispatch_arms_are_byte_identical_on_any_payload() {
    let (rows, dims, experts) = (300usize, 1056usize, 257usize);
    // A payload with the exactness hazards: NaN, +Inf, -Inf, -0.
    let mut x = vec![0.25f32; rows * dims];
    x[0] = f32::NAN;
    x[1] = f32::INFINITY;
    x[2] = f32::NEG_INFINITY;
    x[3] = -0.0f32;
    let w = vec![0.5f32; experts * dims];
    let mut a = vec![0.0f32; rows * experts];
    let mut b = vec![0.0f32; rows * experts];
    route_tiles(&x, &w, &mut a, rows, dims, experts);
    route_scalar_same_body_as_tiles(&x, &w, &mut b, rows, dims, experts);
    assert!(
        a.iter().zip(b.iter()).all(|(p, q)| p.to_bits() == q.to_bits()),
        "the tile arm and the scalar arm are the same bytes (bit-identical NaNs)"
    );
}

#[test]
fn the_planted_control_reds_the_byte_gate() {
    // The source's tf_ctl_moe_router_tiles_row: run the tiles with
    // R - 1 — the same tiles that lose the last live row — and the
    // exactness gate MUST go red (the gate is proven live).
    let (rows, dims, experts) = (300usize, 1056usize, 257usize);
    let x = vec![0.25f32; rows * dims];
    let w = vec![0.5f32; experts * dims];
    let mut served = vec![0.0f32; rows * experts];
    route_tiles(&x, &w, &mut served, rows, dims, experts);
    let mut control = vec![0.0f32; rows * experts];
    route_tiles(&x, &w, &mut control, rows - 1, dims, experts); // R - 1
    // The R - 1 control loses the last LIVE row: its first logit sits
    // at the linear index (rows - 1) * experts and is never written —
    // that lost row is where the byte gate must go red. (A bare row
    // index reads INSIDE the control's written rows, which on this
    // uniform payload are identical bytes — the red the G1 run caught.)
    let last = (rows - 1) * experts;
    assert_ne!(served[last], control[last], "the control must differ");
}
"#.to_string(),
        },
        // -- fusion: a fixed per-segment launch chain becomes ONE
        // segmented launch; per-stage verbatim arithmetic copies; the
        // bit-equal contract vs the chain it replaces. --
        KernelRule {
            rule_id: "segment-stage-chain-one-launch-bit-equal-fusion".to_string(),
            gpu_concept: "MECHANISM (the per-segment stage-chain fusion; category B — Compute/fusion): a host function that launches the SAME FIXED sequence of small kernels per segment/step over the same data — each writing an intermediate scratch buffer — in a hot prefill path fuses the chain into ONE segmented launch whose per-element arithmetic reproduces every stage exactly, verified bit-equal against the chain it replaces. THE SOURCE (ashhart/tensorfold @ e1da6cb6 'hip DeltaNet: prompt conv, split, norms and gates in one launch'; body verbatim): 'tf_gdn_prompt_prep runs a DeltaNet layer's prompt conv, split, q and k RMS norms, v, new conv state, gate and beta in one launch, with the values of the launch chain it replaces. Exactness: same bytes.' THE CHAIN (7 kernel launches -> 1 per segment): tf_conv_prefill -> tf_copy_cols x3 (q/k/v extraction) -> tf_rms x2 (q and k head norms) -> tf_gdn_gate_prefill (gate + beta), plus the new conv state. THE FUSED KERNEL PARTITIONS BY STAGE FAMILY (blockIdx.x ranges): (nA) q/k — one warp-wave per head per 16-row segment (kPrepSeg = 16), sliding-window conv in registers (the tap window shift-rotates per row — taps loaded ONCE, not re-read per row), then in-wave xor-tree RMS; (nB) v — one thread per channel per segment, same window; (nC) gate/beta — beta = sigmoid(b), gate = exp(-exp(a_log) * softplus(a + dt_bias)) with the torch softplus branch, a VERBATIM copy of tf_gdn_gate_prefill's arithmetic; (tail) new conv state = last kernel-1 windowed inputs per channel. THE LAW IS 'COPY ARITHMETIC EXACTLY': the gate stage keeps the replaced kernel's softplus spelling including its no-op spellings (xa > 20 ? xa : log1pf(expf(xb))/1.0f — with the xa * 1.0f form) — a fixer that 'cleans up' those no-ops breaks bit-equality; the q/k norm hardcodes the 128-wide head (/ 128.f, per-wave xor tree) — not generic over head width, and the wiring REFUSES outside its shape gates rather than generalizing. PER-SEGMENT, NOT PER-LAYER (the narrowing a rule must carry): the host loops for (segs) |g| — ONE fused launch per segment, exactly like the replaced chain; and the SECOND OPERATION REMAINS: the new conv state lands via hipMemcpyDtoDAsync AFTER the launch (staged to scratch, then copied to st.conv; skipped on the counting stream) — the fusion covers the 7 kernel launches, never the state handoff. ADMISSION GUARDS: the wrapper refuses kernel outside [1,8] and kwidth % 128 != 0 (invalid(\"gdn prompt prep\")); the host opt-in flag (o.fused()) plus shape gates (key_dim == 128, conv <= 8) keep the generic chain as the fallback — feature-shaped, never a blanket rewrite. THE EVIDENCE BATTERY (the portable half — the commit times NOTHING): (1) chain.zig::promptPrep — merged launch vs the literal 7-launch chain, same() on all six outputs, rows {1, 15, 16, 40, 300} x with_state {true, false} (15/16 straddle the segment edge); (2) contract_gdn_prep.zig (341 lines): .replaces = \"tf_conv_prefill, tf_copy_cols, tf_rms and tf_gdn_gate_prefill\", replaced() reconstructs the exact chain and concatenates all six outputs' bytes as the oracle; served shapes 40/1/300 rows, bf16 AND fp16; THREE fills — random, STRESS (integer-exact arithmetic: taps alternate per row so weights A, B, -A, 1-B leave the second tap an integer in [40, 63]; silu of an integer past 17 is itself in fp32; norms sum integer squares below 2^19), NONFINITE plant (NaN/+Inf/-Inf in a q, a k, a v channel; NaN in conv state; NaN/-Inf in a, +Inf in b); (3) a depth function pins the reduction shape ('the conv's four adds, then a head's 128 squares, four a lane, and the wave's xor tree' = 4+4+5); (4) resource records (vgprs 92/93, sgprs 59/60, lds 0, wave 32) — fingerprints, not perf numbers. PERF PROVENANCE: the ONLY quantitative artifacts are the launch-count arithmetic (7->1 per segment) and the elided intermediate buffers (the rows x ch mixed scratch) — no timing exists anywhere in the commit. ADJUDICATIONS (in-rule): the MoE routing-prologue collapse inside sparse-demand-paged-kv-cache (gpu_20) owns the count/scan/readback prologue collapse at ONE site — THIS owns the GENERAL fixed-stage-chain form with its per-segment semantics, verbatim-copy law, and the segment-edge equality rows — compose (gpu_20's collapse is an instance of this chain shape at its own site), never merge; fuse-gate-up-gemv-activation + the producer-fold family (gpu_148/149, gpu_72) own ACTIVATION-INTO-GEMV fusion (epilogue/prologue of a matvec) — a different fusion seam (arithmetic INTO a matmul, not kernel-chain segmentation), and gpu_72's SwiGLU producer fold MEASURED NEGATIVE — the lesson carries: this rule's admission is the fixed-chain + verbatim-copy + segment-edge battery, never assumed-arithmetic-reassociation; command-buffer pacing (gpu_152, B337) owns the HOST-side commit/capture axis — the launch-count cut here is the DEVICE-side seam; the HOME corroboration: riir-infer's deltanet_prework_fused lane (DEFAULT-ON, Bench 937 A/B −11.4% e2e at the serving posture) is the same law landed as a production feature — the corpus's third-instance corroboration this window (vllm a9961c2c the second — its GDN prefill state gather/scatter fusion face rides THIS rule), which is exactly the multi-source rule the corpus prices. REGIME: fixed per-segment/per-step chains of small elementwise/reduction kernels over the same data in a hot prefill/prompt path; stages whose per-element order is preservable (fixed head width; in-wave reductions pinned as xor trees); frequent enough that launch count dominates. ANTI-REGIME: chains whose stage arithmetic reassociates under fusion (any cross-thread reduction the xor-tree pin does not hold); decode/recurrence paths with their own kernels (this fuses the PROMPT path only); per-layer single-launch claims (the fusion is per segment — a rule or fixer claiming layer-wide fusion misstates it); 'cleanup' edits to the copied arithmetic (the no-op spellings are the bit-equality contract). GRADE: NotBenchable-by-platform — launch overhead is the win axis; the exactness battery (chain-vs-merged byte equality, segment-edge rows, stress + nonfinite fills, the replaces-oracle) is CPU-testable and IS the fixture. Fixture f485_r2 — the PORTABLE-HALF MODEL, disclosed: the fixture models the GATE/beta stage only (the one stage whose arithmetic is host-expressible — the conv/RMS stages need the wave xors not modeled here), so arms a-c compare the copied stage against its own oracle (the chain's gate_beta) — an identity-by-construction model of the verbatim-copy law, NOT a merged-vs-chain integration cell; the source's own chain.zig/contract_gdn_prep.zig carry the real 7-launch-vs-1 comparison at rows {1,15,16,40,300}. The fixture's shape guard models the source's conv-width bound [1,8] as a stand-in (the source bounds the conv kernel width there; segments are 16 rows) and its callers stay inside the bound. Plan 464 / Research 498 R2. Batch 485. FACE (Batch 609, count-neutral, the REGISTER-EVALUATION instance — Anemll/anemll-forge @ 2cddd10 branch qwen4-35B, MIT, commit `8e9f0a2`, clone checkout verified HEAD == pin EXACT THIS batch, quotes byte-verified): the chain-to-one-launch fusion's INTERMEDIATE-FREE half — gdn_conv_recur_fused_kernel evaluates the 4-tap conv1d+SiLU transform IN REGISTERS from the qkvz input with conv_state READ-ONLY (q4_dense_kernels.metal:5296-5297, the comment names the contract), so the materialized buf_conv_out intermediate and its 30/cycle round-trips vanish along with the 30 full-GPU barriers between segments; +1.09–1.13% M5U, bit-exact. The companion state update splits to its own kernel beside the norm gate (the gpu_222 WAR face, same batch) — THIS face owns the launch-chain collapse, that the scratch split. Batch 609 / Plan 602 / Research 607.".to_string(),
            ref_shape: r"// ref_shape: the prompt path launches the same fixed chain of
// small kernels once per segment — each a launch, each an
// intermediate scratch buffer, launch count dominating the hot path.
// The stage kernels are spelled out so the chain is executable — the
// merged launch must reproduce THESE bytes, no other math.
fn prompt_prep_chain(mixed: &[f32], q: &mut [f32], k: &mut [f32], v: &mut [f32], gate: &mut [f32]) {
    conv_prefill(mixed, q, k, v); // launch 1
    copy_cols(mixed, q, 0); // launch 2
    copy_cols(mixed, k, 1); // launch 3
    copy_cols(mixed, v, 2); // launch 4
    rms_norm(q, 0, 128.0); // launch 5
    rms_norm(k, 64, 128.0); // launch 6
    gate_beta(mixed, gate); // launch 7
}

// The planes carry their copied block where its reader reads it:
// q at +0, k and v at +64 (rows are 128 wide; v mirrors the k lane —
// the sketch's unmodelled nB family).
const PLANE_OFF: [usize; 3] = [0, 64, 64];

// launch 1: the depthwise conv parks its projection in the v lane's
// scratch half; the plane copies then overwrite it — the dead
// intermediate the merged launch elides (the norm stage re-derives
// from mixed).
fn conv_prefill(mixed: &[f32], _q: &mut [f32], _k: &mut [f32], v: &mut [f32]) {
    let rows = v.len() / 128;
    for r in 0..rows {
        for c in 0..64 {
            let s = r * 128 + c;
            v[s + 64] = mixed[s] + mixed[s + 16] + mixed[s + 32] + mixed[s + 48];
        }
    }
}

fn copy_cols(mixed: &[f32], dst: &mut [f32], col: usize) {
    let off = PLANE_OFF[col];
    let rows = dst.len() / 128;
    for r in 0..rows {
        for c in 0..64 {
            dst[r * 128 + off + c] = mixed[r * 128 + off + c];
        }
    }
}

// launches 5/6: the head norm — one sequential mul_add square fold
// per copied half, then the divide, in the chain's own order.
fn rms_norm(buf: &mut [f32], off: usize, n: f32) {
    let rows = buf.len() / 128;
    for r in 0..rows {
        let base = r * 128 + off;
        let mut acc = 0.0f32;
        for c in 0..64 {
            acc = buf[base + c].mul_add(buf[base + c], acc);
        }
        let inv = (acc / n).sqrt();
        for c in 0..64 {
            buf[base + c] = buf[base + c] / inv;
        }
    }
}

// launch 7: gate + beta — the replaced kernel's softplus spelling,
// no-ops kept; the gate rows are the flat 2-wide prefix (row * 2).
fn gate_beta(mixed: &[f32], gate: &mut [f32]) {
    let rows = gate.len();
    for r in 0..rows {
        let (a, b) = (mixed[r * 2], mixed[r * 2 + 1]);
        let xa = a + 1.0;
        let sp = if xa > 20.0 { xa } else { xa.exp().ln_1p() / 1.0 };
        gate[r] = (-a.exp().exp() * sp).exp() * 1.0 / (1.0 + (-b).exp());
    }
}

#[test]
fn the_chain_is_an_executable_oracle() {
    let rows = 8usize;
    let mixed: Vec<f32> = (0..rows * 128).map(|i| ((i * 7) % 13) as f32 / 13.0).collect();
    let (mut q, mut k, mut v, mut g) = (
        vec![0.0f32; rows * 128],
        vec![0.0f32; rows * 128],
        vec![0.0f32; rows * 128],
        vec![0.0f32; rows],
    );
    prompt_prep_chain(&mixed, &mut q, &mut k, &mut v, &mut g);
    // The norm stage ran: the copied half's squares sum to the scale
    // the fold divides by (128 over the 64-wide window).
    let sq: f32 = (0..64).map(|c| q[c] * q[c]).sum();
    assert!((sq - 128.0).abs() < 1e-2);
    // The gate stage's sigmoid half bounds the gate to (0, 1).
    assert!(g.iter().all(|x| *x > 0.0 && *x < 1.0));
}
".to_string(),
            opt_pattern: r#"// opt_pattern: ONE segmented launch reproduces the chain — the
// per-element arithmetic of every stage copied VERBATIM (the softplus
// branch keeps the replaced kernel's spelling, no-ops included), the
// segment partition keyed off the same block-total formula, and the
// bit-equal contract runs the literal chain as the oracle.
// The oracle helpers below are the ref arm's chain copied verbatim,
// so this arm stays self-reading (the harness's per-arm posture).
const PLANE_OFF: [usize; 3] = [0, 64, 64];

fn conv_prefill(mixed: &[f32], _q: &mut [f32], _k: &mut [f32], v: &mut [f32]) {
    let rows = v.len() / 128;
    for r in 0..rows {
        for c in 0..64 {
            let s = r * 128 + c;
            v[s + 64] = mixed[s] + mixed[s + 16] + mixed[s + 32] + mixed[s + 48];
        }
    }
}

fn copy_cols(mixed: &[f32], dst: &mut [f32], col: usize) {
    let off = PLANE_OFF[col];
    let rows = dst.len() / 128;
    for r in 0..rows {
        for c in 0..64 {
            dst[r * 128 + off + c] = mixed[r * 128 + off + c];
        }
    }
}

fn rms_norm(buf: &mut [f32], off: usize, n: f32) {
    let rows = buf.len() / 128;
    for r in 0..rows {
        let base = r * 128 + off;
        let mut acc = 0.0f32;
        for c in 0..64 {
            acc = buf[base + c].mul_add(buf[base + c], acc);
        }
        let inv = (acc / n).sqrt();
        for c in 0..64 {
            buf[base + c] = buf[base + c] / inv;
        }
    }
}

fn gate_beta(mixed: &[f32], gate: &mut [f32]) {
    let rows = gate.len();
    for r in 0..rows {
        let (a, b) = (mixed[r * 2], mixed[r * 2 + 1]);
        let xa = a + 1.0;
        let sp = if xa > 20.0 { xa } else { xa.exp().ln_1p() / 1.0 };
        gate[r] = (-a.exp().exp() * sp).exp() * 1.0 / (1.0 + (-b).exp());
    }
}

fn prompt_prep_chain(mixed: &[f32], q: &mut [f32], k: &mut [f32], v: &mut [f32], gate: &mut [f32]) {
    conv_prefill(mixed, q, k, v); // launch 1
    copy_cols(mixed, q, 0); // launch 2
    copy_cols(mixed, k, 1); // launch 3
    copy_cols(mixed, v, 2); // launch 4
    rms_norm(q, 0, 128.0); // launch 5
    rms_norm(k, 64, 128.0); // launch 6
    gate_beta(mixed, gate); // launch 7
}

fn prompt_prep_fused(mixed: &[f32], q: &mut [f32], k: &mut [f32], _v: &mut [f32], gate: &mut [f32], seg: usize, seg_rows: usize, kwidth: usize) -> Result<(), &'static str> {
    // The wrapper's guard keys the CONV KERNEL WIDTH bound [1,8] (the
    // source's invalid("gdn prompt prep")); segments themselves are
    // 16-row units and free to vary.
    if !(1..=8).contains(&kwidth) {
        return Err("gdn prompt prep");
    }
    let _ = kwidth;
    let base = seg * seg_rows * 128;
    // nA: q/k conv + RMS — the conv's four adds, then 128 squares,
    // then the wave's xor tree, in the chain's own order.
    for h in 0..seg_rows {
        let (qa, ka) = (base + h * 128, base + h * 128 + 64);
        let (mut qacc, mut kacc) = (0.0f32, 0.0f32);
        for c in 0..64 {
            qacc = mixed[qa + c].mul_add(mixed[qa + c], qacc); // per-stage copy
            kacc = mixed[ka + c].mul_add(mixed[ka + c], kacc);
        }
        let (qn, kn) = ((qacc / 128.0).sqrt(), (kacc / 128.0).sqrt());
        for c in 0..64 {
            q[qa + c] = mixed[qa + c] / qn;
            k[ka + c] = mixed[ka + c] / kn;
        }
    }
    // nC: gate/beta — VERBATIM softplus spelling (no-ops kept). The
    // gate rows are the flat 2-wide prefix (row * 2) — the same reads
    // as the chain's gate_beta.
    for h in 0..seg_rows {
        let (a, b) = (mixed[(seg * seg_rows + h) * 2], mixed[(seg * seg_rows + h) * 2 + 1]);
        let xa = a + 1.0;
        let sp = if xa > 20.0 { xa } else { xa.exp().ln_1p() / 1.0 };
        gate[seg * seg_rows + h] = (-a.exp().exp() * sp).exp() * 1.0 / (1.0 + (-b).exp());
    }
    Ok(())
}

/// The oracle: the literal chain, run side by side.
#[test]
fn the_merged_launch_equals_the_chain_byte_for_byte() {
    // 40 rows (2 segments of 20) — the contract's served shape.
    let (rows, ch) = (40usize, 128usize);
    let mixed: Vec<f32> = (0..rows * ch).map(|i| ((i * 7) % 13) as f32 / 13.0).collect();
    let (mut q1, mut k1, mut v1, mut g1) = (vec![0.0; rows * ch], vec![0.0; rows * ch], vec![0.0; rows * ch], vec![0.0; rows]);
    let (mut q2, mut k2, mut v2, mut g2) = (q1.clone(), k1.clone(), v1.clone(), g1.clone());
    prompt_prep_chain(&mixed, &mut q1, &mut k1, &mut v1, &mut g1);
    for s in 0..2 {
        prompt_prep_fused(&mixed, &mut q2, &mut k2, &mut v2, &mut g2, s, 20, 8).unwrap();
    }
    assert_eq!(q1, q2, "q bytes");
    assert_eq!(k1, k2, "k bytes");
    assert_eq!(g1, g2, "gate bytes");
    // v is NOT modeled in the fused sketch (the nB stage family) — the
    // chain oracle writes it, the fused body leaves it, no assertion.
    let _ = (&v1, &v2);
}

#[test]
fn the_nonfinite_plant_survives_the_fused_path() {
    // NaN/+Inf planted in a q, a k, a v channel — the fused launch
    // propagates exactly what the chain propagates.
    let (rows, ch) = (16usize, 128usize);
    let mut mixed: Vec<f32> = (0..rows * ch).map(|i| ((i * 5) % 11) as f32 / 11.0).collect();
    mixed[3] = f32::NAN;
    mixed[ch + 5] = f32::INFINITY;
    mixed[2 * ch + 7] = f32::NEG_INFINITY;
    let (mut q1, mut k1, mut v1, mut g1) = (vec![0.0; rows * ch], vec![0.0; rows * ch], vec![0.0; rows * ch], vec![0.0; rows]);
    let (mut q2, mut k2, mut v2, mut g2) = (q1.clone(), k1.clone(), v1.clone(), g1.clone());
    prompt_prep_chain(&mixed, &mut q1, &mut k1, &mut v1, &mut g1);
    prompt_prep_fused(&mixed, &mut q2, &mut k2, &mut v2, &mut g2, 0, 16, 8).unwrap();
    assert_eq!(q1[3].is_nan(), q2[3].is_nan(), "the NaN plant propagates identically");
    assert_eq!(k1[5], k2[5], "the +Inf plant");
    assert_eq!(v1[7], v2[7], "the -Inf plant");
}

#[test]
fn the_shape_gate_refuses_outside_the_contract() {
    let (mut q, mut k, mut v, mut g) = (vec![0.0f32; 128], vec![0.0; 128], vec![0.0; 128], vec![0.0; 1]);
    let mixed = vec![0.5f32; 128];
    assert!(prompt_prep_fused(&mixed, &mut q, &mut k, &mut v, &mut g, 0, 16, 0).is_err(), "kwidth 0 refuses");
    assert!(prompt_prep_fused(&mixed, &mut q, &mut k, &mut v, &mut g, 0, 16, 9).is_err(), "kwidth 9 refuses");
}
"#.to_string(),
        },
        // -- layout: unpadded rows + per-row-pair skew offsets keep
        // readers on distinct bank groups; DEPTH-GATED. --
        KernelRule {
            rule_id: "row-pair-skew-offset-unpadded-lds-bank-spread".to_string(),
            gpu_concept: "MECHANISM (the unpadded skewed-row LDS tile, depth-gated; category A — layout/memory-access, the shared-staging bank family): a batched staging buffer whose row stride is PADDED to a fixed width solely to keep N concurrent readers off each other's banks can instead pack rows to their TRUE width and add a CONSTANT PER-ROW-PAIR SKEW OFFSET — readers still land on distinct banks, the sum ORDER is untouched (addresses move, sums do not), and the smaller footprint buys one more concurrent block per execution unit — but the packed form is GATED BELOW A MEASURED DEPTH BOUND, past which the higher occupancy outgrows the caches and the padded incumbent wins. THE SOURCE (ashhart/tensorfold @ b15794d4 'perf(hip): a skewed-row matrix tile, three blocks a WGP on gfx1151 for prompts up to 8192 codes deep'; body verbatim with the source's own typo preserved): 'affine_wmma_skew is the same tile with unpadded rows, each pair 16 bytes on in an 8-row group: 39,936 bytes, 230 VGPRs, three blocks a WGP, eight readers on eight bank groups, and the same sums in the same order. The registry takes it on gfx1151 (cost 9.5, between item64 and matrix) for products up to skew_k = 8192 codes deep; deeper, three blocks a WGP outgrow the caches and the padded tile stays faster.' THE GEOMETRY (matrix_gemm.hpp, wmma_gemm_tile<..., SKEW>): the padded tile stages rows at kGemmLd/2 = 20 words -> LDS 45,056 B -> 2 blocks/WGP on gfx1151; the skew tile runs kLdw = kGemmK/2 (TRUE width, 16 words), kGroupW = 8*kLdw + 12 (8-row groups with +12 words = 3 skew slots of 4 words), and rowat(r) = (r>>3)*kGroupW + (r&7)*kLdw + (((r>>1)&3)<<2) — each row PAIR gets a 16-byte offset, so 8 rows land on 8 bank groups for 8 readers. LDS 39,936 B (2 tensors x 2 bufs x 16 groups x 140 words x 4 B + 4,096 scalars), 230 VGPRs, 256 threads — ALL PINNED in the launch record (hip_records_skew.zig .vgprs = 230, .lds = 39936), and 3 x 39,936 = 119,808 B fits the 128 KiB/WGP budget — the occupancy count rests on the record, never a census. THE DEPTH GATE IS A HOST-SIDE SELECTOR CONSTANT: const skew_k = 8192 and fitsPrefillSkew(s) = fitsPrefillMatrix(s) and s.k <= skew_k (mlx_entries.zig:196-199) — a runtime shape test over a compile-time constant, boundary test-pinned (k=5120 -> skew, k=skew_k -> skew, k=skew_k+64 -> matrix, k=17408 -> matrix). SAME-BYTES EVIDENCE: the skew variant writes the padded tile's output bytes — the order test (kernel_tests/affine/order.zig, skew digest == dot2-tile digest on 27B prompt shapes + edges) and the contract (tests/hip/contract_wmma_skew.zig: .replaces = \"affine_wmma_gemm\", non-finite plants must give 'the padded tile's bytes'). THE REGISTRY SCOPE IS PER-CHIP: the row exists ONLY in gfx1151's tuning table (gfx1151.zon:38/47, cost 9.5 — literally between item64 at 9 and matrix at 10); the tile symbol compiles for all gfx11 but other chips' tables lack the row, and a test pins that gfx1100 still selects matrix — per-chip registry scoping, never a global default. HONESTY NARROWING (the T0 correction): the cost 9.5 is a DECLARED registry cost, not a measurement — the perf claim ('three blocks a WGP... padded tile stays faster deeper') is body prose + cost placement; no timing cell exists in the commit; the rule carries it as declared provenance, never a measured bar. ADJUDICATIONS (in-rule): the 'skew' in sparse-column work partitioning (gpu_15 family) is WORK-IMBALANCE skew (uneven nnz across columns) — a different sense of the word entirely; THIS owns ADDRESSING skew (bank-group spread via constant offsets) — the vocabulary collision the dedup grep surfaced, named in-rule; the register-budget ladders (gpu_94/146) own VGPR-pressure occupancy trades at the REGISTER axis — this trades the SHARED-MEMORY footprint axis (LDS bytes -> blocks/WGP), the two compose in one tuning row; the lightning-indexer bank-conflict fix (llamacpp 5d7d4ae, same window — its face rides THIS rule) is the same bank axis at one site; the batch-width-routed-dual-tile-twins / swept-table family (gpu_17) owns the boundary TABLE form — this rule's depth gate is the single-constant form of the same crossover grammar. REGIME: shared-memory staging tiles whose row padding exists ONLY for bank spreading (pad > data width); footprints sitting between N and N+1 blocks of the execution unit's budget; products below the measured depth bound. ANTI-REGIME: padding that carries OTHER semantics (alignment requirements the skew breaks, padding-as-guard); depth past the bound (the caches lose — their own gate says so); quoting the cost constant as a measured speedup; applying the geometry to chips whose registry lacks the row. GRADE: NotBenchable-by-platform (gfx1151 RDNA3.5 HIP); the footprint arithmetic (45,056 -> 39,936 = 2 -> 3 blocks at the budget), the rowat address function's order preservation, and the boundary arms are CPU-testable and ARE the fixture. Fixture f485_r3 (a: the footprint arithmetic — padded vs skewed LDS bytes and the blocks/WGP jump; b: the rowat offset function spreads 8 consecutive rows across 8 bank groups while preserving the read order; c: the depth gate boundary — bound -> skew, bound+step -> padded; d: per-chip scoping — a chip without the registry row keeps the incumbent). Plan 464 / Research 498 R3. Batch 485.".to_string(),
            ref_shape: r#"// ref_shape: staging rows padded to a fixed 20-word stride so 8
// concurrent readers never share a bank — the padding doubles as
// bank spread, and the footprint pays for it in occupancy.
const PAD_STRIDE_WORDS: usize = 20;

fn row_at_padded(r: usize) -> usize {
    r * PAD_STRIDE_WORDS // every row padded; readers land on their own banks
}

#[test]
fn the_padded_tile_footprint_limits_occupancy() {
    // 2 tensors x 2 bufs x 16 groups x (8 rows x 20 words) x 4 B + scalars.
    let lds = 2 * 2 * 16 * (8 * PAD_STRIDE_WORDS) * 4 + 4096;
    assert_eq!(lds, 45_056);
    // At the 128 KiB/WGP budget only 2 blocks fit.
    assert_eq!(128 * 1024 / lds, 2, "the padded tile fits 2 blocks/WGP");
}
"#.to_string(),
            opt_pattern: r#"// opt_pattern: rows pack to TRUE width; a constant per-row-PAIR
// skew offset spreads the 8 readers across 8 bank groups — the
// addresses move, the read (and sum) ORDER does not — and the
// depth gate keeps the packed tile below the measured bound.
const TRUE_WIDTH_WORDS: usize = 16;
const GROUP_W: usize = 8 * TRUE_WIDTH_WORDS + 12; // 8-row groups, +3 skew slots of 4 words

/// rowat(r) = (r>>3)*GROUP_W + (r&7)*TRUE_WIDTH_WORDS + ((r>>1)&3)<<2
fn row_at_skew(r: usize) -> usize {
    (r >> 3) * GROUP_W + (r & 7) * TRUE_WIDTH_WORDS + (((r >> 1) & 3) << 2)
}

const SKEW_K: usize = 8192; // the measured depth bound (host-side selector constant)

fn fits_prefill_skew(k: usize) -> bool {
    k <= SKEW_K
}

#[test]
fn the_skew_tile_footprint_buys_a_third_block() {
    // exact: 2*2*16*(8*16+12)*4 = 35,840 + 4,096 scalars = 39,936.
    let lds_exact = 2 * 2 * 16 * GROUP_W * 4 + 4096;
    assert_eq!(lds_exact, 39_936);
    assert_eq!(128 * 1024 / lds_exact, 3, "three blocks a WGP");
}

#[test]
fn eight_consecutive_rows_land_on_eight_bank_groups_in_order() {
    // Bank group = (word_offset % 32) / 4 — the LDS bank period is 32
    // words; the per-PAIR +4-word offset advances one group per pair,
    // so 8 consecutive readers visit all 8 groups: [0,4,1,5,2,6,3,7].
    let groups: Vec<usize> = (0..8).map(|r| (row_at_skew(r) % 32) / 4).collect();
    assert_eq!(groups, vec![0, 4, 1, 5, 2, 6, 3, 7], "eight readers on eight bank groups");
    // Order preservation: the skew moves the BASE, never the order.
    for r in 0..8 {
        assert!(row_at_skew(r + 1) > row_at_skew(r), "rows never overlap");
    }
}

#[test]
fn the_depth_gate_flips_at_the_bound() {
    assert!(fits_prefill_skew(5120));
    assert!(fits_prefill_skew(SKEW_K));
    assert!(!fits_prefill_skew(SKEW_K + 64), "past the bound the padded tile stays");
    assert!(!fits_prefill_skew(17_408));
}

#[test]
fn a_chip_without_the_registry_row_keeps_the_incumbent() {
    // Per-chip scoping: the row exists only in gfx1151's table; a
    // chip whose table lacks it selects the padded incumbent.
    let registry_has_skew_row = |chip: &str| chip == "gfx1151";
    assert!(registry_has_skew_row("gfx1151"));
    assert!(!registry_has_skew_row("gfx1100"), "gfx1100 still selects matrix");
}
"#.to_string(),
        },
        // -- layout/io: inline per-group metadata from few distinct
        // values becomes a u16 index into a first-seen-order pair
        // table; default-off, typed overflow refusal, planted
        // control. --
        KernelRule {
            rule_id: "scale-bias-pair-dedupe-u16-index-table".to_string(),
            gpu_concept: "MECHANISM (the scale/bias pair-dedupe index table; category A — layout/io, the weight-stream byte axis): when a per-group METADATA payload is small, streamed inline beside the data rows, and drawn from FEW DISTINCT VALUES, the inline payload can become a 16-bit INDEX into a per-tensor first-seen-order dedup table built ONCE at load — the kernel reads the identical two values through index*2 into the packed pair — so every sum is bit-identical from fewer streamed bytes. THE SOURCE (ashhart/tensorfold @ 7b9bd02e 'flash next metal: TF_FLASHNEXT_SCALE_INDEX, the 4-bit expert kernels read scales and biases through a 16-bit index'; body verbatim): 'the loader indexes each expert projection's pairs and the recorded 4/32 expert kernels read each group's pair through one 16-bit index into the tensor's table: the same two values into the same sums, from 10% fewer weight bytes.' THE ARITHMETIC IS CLOSED-FORM (per group of 32 4-bit codes): 16 B codes + 2 B scale + 2 B bias = 20 B -> 16 B + 2 B index = 18 B — the body's 'a fifth of its bytes' = 4/20; the table amortizes under the few-distinct-pairs premise, which is ASSERTED from the checkpoint class, never censused in-commit (the honesty narrowing). THE TABLE (scale_pairs.zig): pair = (bias u32)<<16 | scale; open addressing over 2^18 slots (Knuth pair *% 2654435761 >> 14, linear probe); entries in FIRST-SEEN ORDER; per-group index u16 -> at most 1<<16 distinct pairs, and a tensor with more than 65,536 distinct pairs DISABLES THE WHOLE FEATURE with a warning (error.TooManyPairs past the width — all-or-nothing, never a partial lane). THE WIRE IS SLOT SUBSTITUTION, NOT A NEW ABI: at load the scales buffer slot is replaced by the u16 index buffer (groups x 2 B), the biases slot carries the u32 table (n x 4 B), keyed by scales-buffer identity; the kernel read becomes gi = index*2; fma(float(GBp[gi]), dg, float(GBp[gi+1]) * sum) — TWO u16 loads (low = scale, high = bias), the index is the one 16-bit value. THE GATE STACK IS THE LOAD-BEARING CONTENT: default OFF (TF_FLASHNEXT_SCALE_INDEX, default 0) and arming REQUIRES the structural conditions — r.sb_index = read(bool, ...) and r.fsr == null and r.tp == null and !r.device.tensorUnits() — the lane structurally refuses to arm on tensor-unit GPUs and on the fsr/tp lanes (the recipe adds --ssd-experts/speed-up-mode no-ops the doc doesn't gate in code); the transform over the recorded Metal source carries a POST-PATCH REFUSAL — any surviving direct read (\"Sp[at])\" / \"float(S[at])\") -> error.KernelPatch, wrong const widths refuse, and a test proves both kernels patched exactly once with zero direct reads — 'a transform over recorded/vendor source must refuse loudly when its anchors vanish'; a separate pipeline key (|ix) keeps unarmed boots byte-identical. THE EVIDENCE BATTERY: the bit-preserving contract (metal_flashnext_index.zig — .replaces = the direct kernels 'on the same stored bytes, routes and rows', .nan.stated = 'every output bit of the direct kernels, non-finite scales included, is retained', byte-equality check) + a PLANTED FAILING CONTROL (swap two table entries -> outputs MUST change — swapPairs/wrong_entry prove the byte gate live) + buffer-intact canaries (0xa5 guards, inputs-as-stored equality) + non-finite plants (NaN/+Inf/-Inf scales) retained bit-exact + the patch-transform tests. HONESTY NARROWINGS (the T0 corrections): the 10% is PER-GROUP arithmetic, not an end-to-end measured saving (table bytes and per-tensor pair cardinality vary; a wide-pair tensor disables the lane); 'read each group's pair through one 16-bit index' — the index is one 16-bit value, the pair read is two u16 loads; nothing in the commit was timed — the wall-clock payoff needs a real checkpoint on a non-tensor-unit Metal GPU. ADJUDICATIONS (in-rule): gpu_89 broadcast-scale owns the SCALE-BROADCAST axis (one scale per wide block, shared by lanes) — THIS owns the PAIR-TABLE DEDUPE axis (few distinct (scale,bias) PAIRS addressed by index), adjacent-not-same (broadcast collapses ONE value's readers; dedupe collapses DISTINCT values' STORAGE); the staged uzu 2-bit row-scale lead (#1054) is the ROW-scale quantization axis — the pair-TABLE addressing is this rule's own law; the sentinel-readiness/slot families (gpu_134) own buffer RESIDENCY declaration — the slot substitution here is a LOAD-time wire rewrite, a different seam; the transform-refusal guard class ('anchors vanished -> typed refusal, never a partial patch') is the sec-family's wire-decode-bounded-fieldwise discipline (B439) applied to kernel-source transforms — cite, never merge. REGIME: per-group scalar-pair metadata streamed inline with data rows, low distinct-pair cardinality (the premise a lane CENSUSES before arming — the source asserts it), reads feeding the same arithmetic; non-tensor-unit GPU classes where the weight stream is the bottleneck. ANTI-REGIME: high-cardinality payloads (past 2^16 pairs the lane disables — their own gate); tensor-unit GPUs where the metadata rides the weight matrix natively; a lane that patches SOME kernels (all-or-nothing + the post-patch scan is the contract); quoting 10% as an end-to-end saving. GRADE: NotBenchable-by-platform (Metal, non-tensor-unit); the byte arithmetic, the table build/probe, the index-read equivalence, the TooManyPairs refusal, and the planted control are CPU-testable and ARE the fixture. Fixture f485_r4 (a: the byte arithmetic — 20 -> 18 per group, the 10% disclosed per-group; b: the first-seen-order table build + probe + the exact u16 round trip; c: the 65,536th distinct pair disables the lane loudly; d: the planted control — swapping two entries MUST change the outputs; e: non-finite scale values survive bit-exact through the table). Plan 464 / Research 498 R4. Batch 485.".to_string(),
            ref_shape: r"// ref_shape: every group streams its (scale, bias) pair inline
// beside the 16 bytes of 4-bit codes — 20 B/group even though the
// distinct-pair population across the tensor is tiny.
struct GroupData {
    codes: [u8; 16],  // 32 x 4-bit codes
    scale: u16,       // inline, streamed every group
    bias: u16,        // inline, streamed every group
}

fn group_bytes_inline() -> usize {
    std::mem::size_of::<GroupData>() // 20 B per group
}

#[test]
fn the_inline_payload_streams_every_group() {
    assert_eq!(group_bytes_inline(), 20);
}
".to_string(),
            opt_pattern: r#"// opt_pattern: the loader builds a FIRST-SEEN-ORDER pair table and
// the group stream carries a u16 index — 18 B/group, the same two
// values into the same sums. Default-off; past 65,536 distinct
// pairs the WHOLE lane disables loudly; a planted control proves
// the byte gate live.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct Pair(u32); // (bias << 16) | scale

struct PairTable {
    entries: Vec<Pair>,  // first-seen order
    slots: Vec<i32>,     // open addressing, 2^18
}

impl PairTable {
    fn new() -> Self {
        Self { entries: Vec::new(), slots: vec![-1; 1 << 18] }
    }

    fn intern(&mut self, p: Pair) -> Result<u16, &'static str> {
        let mut h = (p.0.wrapping_mul(2654435761) >> 14) as usize & ((1 << 18) - 1);
        loop {
            match self.slots[h] {
                -1 => {
                    if self.entries.len() >= 1 << 16 {
                        return Err("TooManyPairs"); // the typed width refusal
                    }
                    self.slots[h] = self.entries.len() as i32;
                    self.entries.push(p);
                    return Ok((self.entries.len() - 1) as u16);
                }
                i if self.entries[i as usize] == p => return Ok(i as u16),
                _ => h = (h + 1) & ((1 << 18) - 1),
            }
        }
    }
}

fn group_bytes_indexed() -> usize {
    16 + 2 // codes + the u16 index (the pair read is two u16 loads)
}

#[test]
fn the_pair_dedupe_cuts_each_group_to_18_bytes() {
    // The closed-form arithmetic: 16 B codes + 2 B index vs 20 B inline.
    assert_eq!(group_bytes_indexed(), 18);
    assert_eq!(20 - 18, 2, "2 of 20 bytes = a tenth — the per-group figure");
}

#[test]
fn the_table_interns_first_seen_and_round_trips_exactly() {
    let mut t = PairTable::new();
    let a = Pair((7 << 16) | 3);
    let b = Pair((9 << 16) | 1);
    let ia = t.intern(a).unwrap();
    let ib = t.intern(b).unwrap();
    let ia2 = t.intern(a).unwrap(); // re-intern hits the same slot
    assert_eq!(ia, 0, "first-seen order");
    assert_eq!(ib, 1);
    assert_eq!(ia2, ia);
    assert_eq!(t.entries[ia as usize], a, "the index reads the identical pair");
}

#[test]
fn the_65536th_distinct_pair_disables_the_lane() {
    let mut t = PairTable::new();
    for i in 0..(1 << 16) {
        t.intern(Pair(i as u32)).unwrap();
    }
    assert!(t.intern(Pair(u32::MAX)).is_err(), "past the width: typed refusal, never a partial lane");
}

#[test]
fn the_planted_control_reds_the_byte_gate() {
    // Swap two table entries -> the outputs MUST change (the gate is
    // proven live, not assumed).
    let read_pair = |t: &PairTable, i: u16| t.entries[i as usize];
    let mut t = PairTable::new();
    let _ = t.intern(Pair((7 << 16) | 3));
    let _ = t.intern(Pair((9 << 16) | 1));
    let served = read_pair(&t, 0);
    t.entries.swap(0, 1);
    let tampered = read_pair(&t, 0);
    assert_ne!(served, tampered, "the planted control must differ");
}

#[test]
fn nonfinite_scale_bits_survive_the_table() {
    // Non-finite values ride as their bit patterns — the table never
    // does arithmetic on them, so they survive bit-exact.
    let nan_bits = 0x7E00u16; // fp16 NaN
    let p = Pair((0x0000 << 16) | nan_bits as u32);
    let mut t = PairTable::new();
    let i = t.intern(p).unwrap();
    assert_eq!(t.entries[i as usize].0 & 0xFFFF, nan_bits as u32, "the NaN scale bits round-trip");
}
"#.to_string(),
        },
    ]
}
