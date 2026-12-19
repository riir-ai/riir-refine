//! Batch 557 — the weird-silicon `03-lop3-net` `kernel_opt` half
//! (`entries_gpu_217`; Research 561 — the compiled-boolean-network family
//! seed: a trained gate network compiles to KERNEL INSTRUCTION IMMEDIATES,
//! the instruction budget IS the weight budget). Source:
//! alesha-pro/weird-silicon `03-lop3-net` @ `063d4e43b0018a066648b13bc0c42a55a02f220c`
//! (tip 2026-12-16, MIT in-tree; credited prior art: Petersen et al.,
//! credited prior art: Petersen et al., 2022 (`difflogic`).
//! T0 clone `.raw/weird-silicon` HEAD == pin EXACT 2026-12-18, every
//! Research-561 quote byte-verified at the pin (the `export_imm8` snap at
//! `lop3_net/layers.py:94-99`, the SWAR packer at `:23-45`, the
//! `_CSAEmitter` Wallace/CSA machinery at `lop3_net/compiler.py:50-267`,
//! the README SASS census rows), the T0b unread residue closed
//! (`train.py` body, `benchmark_cpp.cu`, `benchmark_and_profile.py`,
//! `metrics/`, `sass/` — nothing above C+ staged; the selection-on-
//! discrete-val + snap-gap training clauses fold HERE, the SMEM `tile[32][33]`
//! bank padding is textbook annotation-class, and the cold-DRAM ring +
//! `ncu ERR_NVGPUCTRPERM` four-instrument disclosure are POSITIVE INSTANCES
//! of the landed `constant-fill-defeats-dram-bandwidth-microbench` —
//! recorded never re-landed).
//!
//! The `rust_perf` half of this batch (the bit-sliced vote epilogue) lives in
//! `entries_190`; the epilogue mechanism is CITED here, never re-owned.
//!
//! Fixtures: `../rust_perf/corpus/fixtures/b557_perf_fixtures.rs` — the
//! R2 bit-exactness battery (pack → gate-graph SWAR eval → CSA popcount →
//! bit-parallel argmax vs the per-sample oracle) executed standalone
//! debug AND -O before entry.

use crate::domains::kernel_opt::KernelRule;

#[must_use]
#[allow(clippy::too_many_lines)] // the notes carry the full adjudication (the corpus convention)
pub fn entries() -> Vec<KernelRule> {
    vec![KernelRule {
        rule_id: "logic-gate-network-compiled-into-kernel-immediates-zero-vram".into(),
        gpu_concept: r#"MECHANISM (a trained boolean gate network compiles to KERNEL INSTRUCTION IMMEDIATES — the weights live in the code stream, the instruction budget IS the weight budget; category — Compute): a sidecar classifier trained as a differentiable logic-gate network (each neuron an 8-parameter trilinear LUT-3 relaxation over all 256 3-input boolean truth tables, the index order matching the hardware opcode's bit packing — `m = 4a + 2b + c`, the operand truth tables `ta = 0xF0, tb = 0xCC, tc = 0xAA`) SNAPS at compile time to one immediate per gate: `imm8 = sum(I[theta_m > 0] * 2^m)` (the sign test, deterministic, one gate = one immediate operand), and the whole network executes as BRANCHLESS WORD OPS over the immediate operands — on SM86 each gate is one `LOP3.LUT`, on any other substrate the same imm8 table drives a 2-3 instruction select ladder (the trilinear mux-nesting `(t0 & ~c) | (t1 & c)` nested over b then a is exact on plain words — the fixture proves it). THE LAW has four load-bearing parts: (1) WEIGHTS-AS-CODE — a compiled artifact allocates ZERO weight VRAM and performs ZERO weight loads: the census that defines the class (SASS static: 7,312 instructions, 114.2 KiB of the 128 KiB L1 I-cache, 88.8% of instructions the LUT opcode, weight LDG 0, spills 0/0 — author-reported, provenance never a bar) reads the CODE SIZE as the capacity ceiling; the instruction budget IS the weight budget, so the capacity ceiling is an ACCURACY ceiling (~3.8k sparse boolean gates inside one I-cache; the honest cost is the disclosed 2.84-5.33% accuracy gap vs dense FP16 MLPs on their fixtures — never quoted as eliminable). (2) THE TRAINING BRIDGE IS THE SNAP CONTRACT — the relaxation trains soft (`sigmoid(theta / tau)` with optional straight-through hardening), the compile snaps sign-deterministically, and the discipline that makes the artifact real is SELECT-ON-DISCRETE: the best checkpoint is chosen by the DISCRETE validation accuracy (the post-snap artifact), never the soft accuracy, and the snap-gap (`soft − discrete`) is tracked as a first-class training signal — a model selected on the relaxation can deploy a different network than the one validated. (3) THE EXECUTION IS SWAR WORD-PARALLEL — the input bits pack warp-tiled (one word = 32 lanes here; 64 on u64) with COMPILE-TIME CONSTANT byte offsets per feature (`base[feat_idx * 32]` — the address arithmetic folds to a literal offset, no index multiply in the hot loop), every gate evaluates one word-op, and the per-word state ping-pongs between two fixed register banks across branches/depths so the whole net runs from registers with zero spills (the branch boundary carries a compile-order barrier — modeled `asm volatile("" ::: "memory")` — so the scheduler cannot interleave banks). (4) THE CO-EXECUTION CLAIM IS MEASURED, NOT ASSUMED — the zero-DRAM property (a decode stream beside the sidecar retains 98.8-100.3% of its solo bandwidth vs 62.4-83.2% beside FP16 MLPs) is author-reported by four non-privileged instruments (static SASS census, ptxas spill log, live dmon, a >300 MB cold-DRAM ring cudaEvent duel) and a parity-claiming port measures its own retained-bandwidth cell with an instrument of the landed `constant-fill-defeats-dram-bandwidth-microbench` class before citing the number. THE METAL ANALOG IS A NAMED DIFFERENCE SET, never a silent port: the documented Apple GPU ISA (G13 docs) has a 2-INPUT truth-table op with per-source invert but NO 3-input truth-table op and no inline asm — each LUT3 gate lowers to ~2-3 bitops (an ESTIMATE: compiler CSE/reassociation moves the realized count), network specialization rides function constants (one template + per-net constant tables — cleaner than text patching), the ISA facts are G13-docs-reverse-engineered and UNVERIFIED on G16+ silicon, and the I-cache residency on AGX is UNMEASURED until a real cell (a metallib size proxy is the standing disclosure, never a residency claim). KINSHIPS (adjudicated 3+ vocabularies at claim HEAD: logic gate / LOP3 / imm8 / weights-as-code / truth table / difflogic — zero owners; the grep hits read and ruled): `bitplane-transpose-repeated-predicate-scan` (rust_perf entries_05, B83) owns the DATA-side bit-plane layout for repeated PREDICTING scans — compose, never merge: B83 encodes the INPUT column once and evaluates predicates on planes; THIS compiles the MODEL into the instruction stream and evaluates the network on packed input words (the same word-parallel boolean instinct, opposite half — the face fold names the gate-graph DAG as B83's learned-wiring instance); `bit-sliced-radix-select-median` (entries_161, B509) owns bit-sliced SELECTION — the vote epilogue (rust_perf entries_190, this batch) is its nearest relative, cited never re-owned here; the `lop3-int4-to-half2-dequant` family (gpu_27 + the gpu_125/gpu_18 prmt/lop3 conversion-ladder riders) owns REGISTER DEQUANT through bit ops — different class: those unpack quantized WEIGHTS per element, THIS has no weight bytes at all; `counter-derived-seed-stateless-noise` (gpu_03) owns the stateless derivation genus (not exercised here — the gates are trained, not derived); the substitute-and-patch cubin family (gpu_125's humming transcription) owns the ENCODING-GAP reach surface — THIS bakes arithmetic into DOCUMENTED immediates, no patching; `lut-free`/materialize families are the OPPOSITE move (decode weights to registers per element vs never materialize). ANTI-REGIMES: dense backbones and accuracy-critical heads (the I-cache ceiling caps the circuit — the gap is the price, disclosed, and fixed-wire boolean circuits are not shift- or flip-invariant, the source's own hflip disclosure); runtime-mutable weights (the weights ARE code — an update is a recompile/re-JIT, never a buffer write; a hot-swap consumer needs the artifact-swap laws, not this rule); accumulation-heavy layers (a gate network is boolean-decidable — votes need an EXTERNAL adder, which is exactly the bit-sliced epilogue's CSA domain, and float accumulation leaves the class entirely); citing the AGX gate-lowering count or residency on unverified silicon. REGIME: zero-VRAM sidecar classifiers, routers, filters and policy heads beside a memory-saturated serving stream; embedded/edge inference where the weight budget is the binding constraint; any model small enough to be boolean-expressible and hot enough that weight bytes steal decode bandwidth. SUGGESTION-ONLY NotBenchable-by-platform (the win metrics are code-residency and DRAM co-execution — SASS/AGX codegen, no validator axis; the imm8 snap determinism, the SWAR word-parity with per-sample evaluation, the CSA/argmax bit-exactness and the zero-weight-artifact property are CPU-testable and ARE the fixture). UPSTREAM: present at the pin — their own landed pipeline, decision content, transcription-only. Sources: alesha-pro/weird-silicon `03-lop3-net` @ `063d4e43b0018a066648b13bc0c42a55a02f220c` (MIT; `lop3_net/layers.py:94-99` the `export_imm8` snap, `:23-45` the warp-tiled SWAR packer with the constant-offset contract, `lop3_net/compiler.py:50-165 + :247-267` the CSA emitter + the bit-parallel argmax + the ping-pong banks, `train.py:145-155` the select-on-discrete best-state law + the snap-gap print, README the SASS census + the co-execution duel + the capacity-ceiling disclosure), Petersen et al. NeurIPS 2022 (`difflogic`) the credited 2-input prior art — the 3-input native-opcode mapping is the delta, cited never re-claimed. Batch 557 / Research 561."#.to_string(),
        ref_shape: r"// naive: the trained sidecar ships as a DENSE WEIGHT MATRIX — every
// inference allocates the weights in VRAM and streams them per call,
// and the sidecar's bandwidth competes with the serving stream it
// sits beside.
//
pub struct Sidecar {
    w1: Vec<u16>, // [hidden, in] FP16 weights — VRAM-resident
    w2: Vec<u16>, // [classes, hidden]
}
//
impl Sidecar {
    // every call streams 2 * weights * 2 bytes from memory; beside a
    // decode stream the sidecar's weight traffic stalls the stream
    // (the co-execution duel's 62-84% retained-bandwidth arm), and the
    // capacity grows linearly with the model instead of the code size.
    pub fn infer(&self, x: &[f32]) -> usize {
        let mut h = vec![0f32; self.w1.len() / x.len()];
        for (r, hr) in h.iter_mut().enumerate() {
            let mut acc = 0f32;
            for (c, &xv) in x.iter().enumerate() {
                acc += f16_to_f32(self.w1[r * x.len() + c]) * xv;
            }
            *hr = acc;
        }
        // ... second matmul + argmax, same weight streaming ...
        0
    }
}".into(),
        opt_pattern: r#"// optimized: the network IS the code. The trained relaxation snapped
// to imm8 truth tables at compile time; the artifact below holds wire
// INDICES and CONST IMMEDIATES — zero weight bytes, zero weight
// loads. (The rust_perf half of this batch owns the bit-sliced vote
// epilogue; this model carries the gate-graph law end to end.)
//
const DEPTH: usize = 2;
const WIDTH: usize = 8;   // gates per layer (the I-cache budget analog)
const N_IN: usize = 8;    // 256 exhaustive inputs
const N_OUT: usize = 4;   // classes
const VOTES: usize = 2;   // votes per class (the epilogue sums them)

// THE ARTIFACT: indices + imm8 tables. No weight buffer exists — the
// struct's total size is wire indices + one byte per gate, and the
// weights themselves live in the instruction stream (SM86: the LOP3
// immediate operand; modeled here as const tables in .rodata).
pub struct CompiledGateNet {
    // [layer][gate] wiring — the only learned topology that survives
    wire_a: [[u8; WIDTH]; DEPTH],
    wire_b: [[u8; WIDTH]; DEPTH],
    wire_c: [[u8; WIDTH]; DEPTH],
    // THE WEIGHTS: one imm8 truth table per gate, baked as consts.
    imm8: [[u8; WIDTH]; DEPTH],
    // final vote wiring: [class][vote] -> (layer-1 gate)
    vote_wire: [[u8; VOTES]; N_OUT],
}

impl CompiledGateNet {
    /// The compile-time snap: the training bridge's deterministic end.
    /// theta_m > 0 -> bit m set (the sign test, exact, no rounding).
    pub fn snap(theta: &[[f32; 8]]) -> Vec<u8> {
        theta
            .iter()
            .map(|t| {
                let mut imm = 0u8;
                for (m, &th) in t.iter().enumerate() {
                    if th > 0.0 {
                        imm |= 1 << m;
                    }
                }
                imm
            })
            .collect()
    }

    /// One gate over ONE bit-triple — the exact discrete forward. On
    /// SM86 this whole fn is one LOP3.LUT with `imm` as the operand.
    #[inline]
    pub fn lut3(a: u8, b: u8, c: u8, imm: u8) -> u8 {
        let idx = ((a & 1) << 2) | ((b & 1) << 1) | (c & 1);
        (imm >> idx) & 1
    }

    /// SWAR word eval: 64 samples per u64, the same `lut3` applied
    /// word-wide through the trilinear mux-nesting (bit-exact with the
    /// per-sample form — the fixture proves all 256 imm8 x 256 inputs).
    #[inline]
    pub fn lut3_word(a: u64, b: u64, c: u64, imm: u8) -> u64 {
        // unrolled mux-nest over the imm's 8 selects, bit-parallel:
        let mut acc = 0u64;
        for m in 0..8u32 {
            if (imm >> m) & 1 == 0 {
                continue;
            }
            let am = if (m >> 2) & 1 == 1 { a } else { !a };
            let bm = if (m >> 1) & 1 == 1 { b } else { !b };
            let cm = if m & 1 == 1 { c } else { !c };
            acc |= am & bm & cm;
        }
        acc
    }
}

// zero-weight property: the artifact names no weight buffer — the
// fields above are indices and imm8 bytes; `core::mem::size_of` on a
// real net is O(gates) BYTES OF CODE METADATA, never O(params) weight
// bytes, and `infer` performs zero weight loads (the fixture pins the
// struct-shape and the load-free read path).

#[test]
fn snap_is_deterministic_and_swar_is_bit_exact() {
    // exhaustively: every imm8 x every 3-input combination — the SWAR
    // word form matches the per-sample truth-table lookup exactly.
    // (The (m >> 2) & 1 mask is load-bearing: an unmasked shift reads
    // m's higher bits into `a` and the a==1 comparison diverges from
    // the per-sample a & 1 — the B558 G1-cascade repair of the B557
    // embedded pair, disclosed on the landing.)
    for imm in 0..=255u8 {
        for m in 0..256u32 {
            let (a, b, c) = (((m >> 2) & 1) as u8, ((m >> 1) & 1) as u8, (m & 1) as u8);
            let per_sample = CompiledGateNet::lut3(a, b, c, imm);
            // broadcast the bits across a word and evaluate word-wide:
            let wa = if a == 1 { u64::MAX } else { 0 };
            let wb = if b == 1 { u64::MAX } else { 0 };
            let wc = if c == 1 { u64::MAX } else { 0 };
            let word = CompiledGateNet::lut3_word(wa, wb, wc, imm);
            let lane0 = word & 1;
            assert_eq!(lane0, u64::from(per_sample), "imm {imm} mux {m}");
        }
    }
    // the snap is a pure sign test: same theta -> same imm8, twice.
    let theta = [[0.5, -0.25, 1.0, -1.0, 0.0, 0.25, -0.5, 2.0]];
    let i1 = CompiledGateNet::snap(&theta);
    let i2 = CompiledGateNet::snap(&theta);
    assert_eq!(i1, i2);
    // theta > 0 at indices 0,2,5,7 (the 0.0 gate snaps to 0 — the STRICT
    // sign test): imm8 = 1 + 4 + 32 + 128 = 165.
    assert_eq!(i1[0], 0b1010_0101);
}"#.into(),
    }]
}
