//! Batch 518 — the 12-13d delta-sweep staged pool `kernel_opt` half
//! (`entries_gpu_198`; Plan 494; the snapshot §"STAGED LEADS ADDENDUM —
//! 12-13d" consumed: the kernel pool R1–R3). Sources: ashhart/tensorfold
//! @ `cf947754…` + `0631267f…` + `800c0745…` (Apache-2.0, R1 — the EXL3 Metal 4
//! `TensorOps` byte-parity admission) + ggml-org/llama.cpp @ `499cfcc…`
//! (#34597, MIT, R2 — the FA mask broadcast scan) + @ `5e2a182…`
//! (#34518, MIT, R3 — the `OpenCL` fused-gate/up admission allow-list). T0 re-clone
//! `.raw/leads1213e` 2026-12-13 — all five pins checked out EXACT
//! (llamacpp 5e2a182d · vllm 02b583b2 · tensorfold a9e419cc · cubecl
//! 72de2c76 · bevy 68a10d40); every quote below byte-verified at its pin
//! via `git show`/grep in the clone (9/9 rules VERIFIED / 0 DRIFTED /
//! 0 GONE; one staging drift corrected in-rule: R4's PR is #7135, the
//! staged text typed #7911). NOTHING INVENTED: ORIGINAL Rust
//! CPU-twin fixtures only (the transcription law) — every rule here is
//! NotBenchable-by-platform (the wins live in Metal 4 EXL3 prefill
//! kernels and a CUDA FA mask scan the validator cannot host — the
//! Batch-136 taxonomy posture); these arms ARE the fixture surface,
//! never a GPU timing claim. Fixture: `fixtures/b518_fixtures.rs`
//! (standalone debug AND -O).

#![allow(dead_code)]

use crate::domains::kernel_opt::KernelRule;

#[allow(clippy::too_many_lines)]
pub fn entries() -> Vec<KernelRule> {
    vec![
        // ── B+ LEAD: the replacement registration contract — a kernel
        // that REPLACES another is admitted by BYTE parity to the kernel
        // it replaces, never a relative tolerance ──
        // Source: ashhart/tensorfold @ cf947754 + 0631267f + 800c0745, Apache-2.0.
        KernelRule {
            rule_id: "replacement-kernel-byte-parity-admission".to_string(),
            gpu_concept: r#"MECHANISM (the replacement registration contract; category Dispatch — kernel admission): an OPT-IN kernel that replaces an incumbent kernel in a serving path is ADMITTED by BYTE parity to the kernel it replaces on the same rows — the registration DECLARES its predecessor, the shapes gate compares every output byte, and a relative-error tolerance ("accepted outputs within a relative error … one row ulp", or a flat 5%) is not an admission contract but the FINDING: "Neither allowance is derived from the arithmetic, and both let a changed output through." THE SPECIMEN (ashhart/tensorfold @ cf94775474884878a46d0d2eb9ef10454398e6ad "exl3 metal: hold TensorOps dense and shared gate/up to their predecessors' bytes", Apache-2.0; the opt-in lane landed in 800c0745 as `TF_EXL3_PREFILL_TENSOROPS` — "Add default-off TF_EXL3_PREFILL_TENSOROPS=1 Metal 4 matmul2d prefill kernels for dense EXL3 projections, shared gate/up, and grouped routed MoE directly over the disk-native trellis (no weight repacking, h4/h6/h8/h10/h12, mul1/mcg/inst3, FP32 accumulation, fused rotate_out, exact DSV41 act_quant, and expert-ID-sorted combine). Keep standalone .metal libraries outside default sources with zero pipelines or buffers allocated when unset, register all 20 M5-only launches in the kernel contract with planted negative controls, and preserve bit-exact default-off behavior."; the MoE twin in 0631267f): the incumbent contract — verbatim from the commit body — "The dense TensorOps contract accepted outputs within a relative error of the hoisted kernel (1e-3 for fp32, 1e-2 for bf16, one row ulp), and the shared gate/up check accepted 5% on both outputs." THE FIX, verbatim: "The dense registration now declares that it replaces tf_exl3_matmul_hoisted and returns that kernel's bytes on the same rows, so the shapes gate compares every output byte. Its float64 reference stays separate and still serves the non-finite and sums gates. The dense parity test, the shared gate/up test (y and the act_quant output) and the grouped parity test now require every 16-bit word to equal the predecessor's. Each one also checks that a copy of the real output with one word changed is refused." THE MoE TWIN (0631267f2d9d36eaf78a52d0ea2ee7ec4f4ee26b "exl3 metal: hold TensorOps MoE to the fast kernels' bytes and refuse a blank flag"): "The grouped MoE contract accepted any output within 5% of the fast routed kernels, a fixed allowance not derived from the arithmetic, and its reference only replayed those kernels' output. It now declares that it replaces them: every served shape must give their bytes, its own check refuses any finite output whose bytes differ or any non-finite class that differs, and the 5% bounds are gone, so the sums gate uses the bound derived from the declared accumulation. The parity test requires every output to match." THE MECHANISM IN CODE (verified at the pin): the registration row gains a `replaces` field naming the predecessor (`dense.specOut(out, "probe").replaces != null` asserted by the contract test), the shapes gate compares the REPLACED kernel's bytes on the SAME probe rows, and the byte-compare helper lives in its own contract module (`zig/tests/contract/exl3_exact_bytes.zig`: "//! Complete predecessor-byte comparison for a kernel that replaces another, with a planted one-word control." — "The 16-bit words of `got` that differ from `want`; unequal, odd or empty buffers have nothing to compare."), plus the MoE sums gate's reference bound re-derived from the DECLARED accumulation once the tolerance is deleted (`const why = "fp32 tensor sums of fp16 terms through the fused MoE epilogues, which must give the fast routed kernels' bytes";` — the old `checked against` spelling retired). DECISION CONTENT: (a) DECLARATION IS THE CONTRACT — a replacement kernel names its predecessor in the registration (`replaces`), and the admission gate's oracle is that predecessor's own bytes on the same rows, fetched through the same gate — never a hand-picked tolerance; (b) THE TOLERANCE IS THE FINDING, NOT THE CONTRACT — a relative-error allowance (1e-3/1e-2/one-row-ulp/5%) on a replacement admission is itself the defect class: it is not derived from the arithmetic, it is a guess about what "close enough" means, and it admits silently-changed outputs; (c) THE TAMPER ARM IS MANDATORY — the parity test must REFUSE a copy of the real output with one word changed (a test that would pass a tampered buffer is not testing parity); (d) THE INDEPENDENT REFERENCE STAYS — the float64/f64 reference that serves the non-finite and sums gates remains, so byte-parity to the predecessor and arithmetic sanity to the reference compose (the predecessor could itself be wrong; the reference catches the class the predecessor inherited); (e) WHEN THE TOLERANCE DIES, THE BOUND IT MASKED MUST BE RE-DERIVED — the sums gate's bound comes from the declared accumulation's own arithmetic, never from the deleted allowance's shadow; (f) BIT-EXACT DEFAULT-OFF — the opt-in lane allocates zero pipelines/buffers when unset and the default path is byte-identical (the env law: blank/malformed flag values refuse at startup by name — 0631267f: "TF_EXL3_PREFILL_TENSOROPS took empty or whitespace-only text as unset, so a malformed setting quietly kept the default path. Its rule now refuses blank text at startup and in the reader; 0 and 1 are unchanged."). REGIME: opt-in replacement kernels over serving paths (Metal 4/MLX-adjacent prefill kernels, CUDA graph replacements, vendor fast paths), kernel-contract test batteries, any gate that admits a "new implementation of an existing kernel". ANTI-REGIME: kernels without an incumbent (a fresh kernel has no predecessor to be byte-parity WITH — its admission is the reference battery, not this law); LOSSY replacements that declare their tolerance up front as part of the contract (the lossy-surface law owns that disclosure — this rule owns the undeclared-tolerance finding); adoption TRIALS of an external kernel (the construction-identity trial gate owns proving WHICH rows a kernel was built from — compose, the trial proves construction, THIS proves the replacement's bytes); per-op-class compile admission (WHICH ops may compile at all — compose, upstream of this gate). KINSHIP (greps at authoring HEAD over src/domains/kernel_opt/corpus/, 3+ vocabularies — 'replace.*kernel|replaces|predecessor.*bytes', 'byte.parit|byte-identical.*admission|word.*equal', 'tolerance.*admission|relative.error.*accept', every hit read): `construction-identity-row-classes-replace-probe` (entries_gpu_60, B193) owns the CONSTRUCTION-vs-probe identity law for ADOPTION TRIALS (prove which rows a kernel was constructed from before trusting its probe results) — THIS owns the REPLACEMENT REGISTRATION contract (declare the predecessor + byte-parity admission at the shapes gate; the tolerance deletion is the finding) — compose (a replacement kernel's lane runs BOTH: the trial proves construction identity, the shapes gate proves byte parity); `compiled-vs-eager-per-op-exactness-admission` (entries_gpu_152, B337) owns per-op-class COMPILE admission (which ops may compile at all — the sigmoid/compile gate) — THIS the bytes contract once admitted (upstream, compose); the B201 exact-form trial rider composes (bit-identity BEFORE timing — the same ordering this rule's tamper arm enforces); `bit-equality-oracle-keyed-on-reference-dispatch` (entries_gpu_99-era, B242) owns choosing the bit-equality ORACLE by reference dispatch — the oracle-choice precedent this rule's `replaces` declaration generalizes to a registration field; `replacement-…` greps return ZERO other owners (the contract-test file `exl3_exact_bytes.zig` is new at the pin). GRADE B+ (the lead): a registration-contract law with a named finding class (the undeclared tolerance), a code-level mechanism (the `replaces` field + the byte gate + the tamper arm), and a twin instance (the MoE bound re-derivation) — the strongest row of the 12-13d pool. NotBenchable-by-platform: the parity machinery, the tamper arms and the blank-flag refusal are CPU-fixture-testable and ARE the fixtures; the deciding Metal 4 cell (M5-only EXL3 prefill) cannot be hosted by the corpus validator — no GOAT cells owed, asserted (NotBenchable-by-platform, the Batch-136 taxonomy). P113: the source's own landed feature (default-off opt-in at the pin) — decision content, never an outbound-PR candidate. Source: ashhart/tensorfold @ cf94775474884878a46d0d2eb9ef10454398e6ad + 0631267f (the blank-flag env instance + the MoE twin) + 800c0745 (the opt-in lane), Apache-2.0 — the EXL3 Metal 4 TensorOps registration + zig/tests/contract/exl3_exact_bytes.zig + the parity test battery. T0 clone .raw/leads1213e/tensorfold 2026-12-13 @ a9e419cc (the staging after-pin), quotes byte-verified via git show at the pins. Quotes verbatim at the pins. Batch 518 / Plan 494 (the 12-13d delta-sweep staged pool)."#.to_string(),
            ref_shape: r#"// ref_shape: the replacement admission with an INVENTED tolerance —
// the registration does not name the kernel it replaces, and the
// gate accepts "close enough" by a relative-error allowance nobody
// derived from the arithmetic. A changed output inside the band is
// admitted silently — the band was a guess, and the guess is the bug.
#![allow(dead_code)]

#[derive(Clone)]
struct Reg {
    name: &'static str,
    // no `replaces` — the gate has no predecessor oracle to fetch.
}

/// fp32: 1e-3; bf16: 1e-2; "one row ulp" — none of these is derived
/// from the kernel's arithmetic; each is a guess that admits changes.
const REL_TOL: f32 = 1e-3;

fn admit(reg: &Reg, got: &[f32], want: &[f32]) -> bool {
    let mut worst = 0.0_f32;
    for (g, w) in got.iter().zip(want) {
        worst = worst.max((g - w).abs() / w.abs().max(1e-30));
    }
    worst <= REL_TOL // a changed output inside the band sails through
}

// The parity test only checks the tolerance band — a tampered buffer
// with every word drifted 1e-4 relative PASSES it.
"#
            .to_string(),
            opt_pattern: r#"// opt_pattern: the replacement DECLARES its predecessor; the shapes
// gate compares that predecessor's BYTES on the same probe rows; the
// float64 reference stays for the non-finite/sums gates; the tamper
// arm proves the test refuses a one-word change; the tolerance is
// gone (the finding), and the sums bound is re-derived from the
// declared accumulation.
#![allow(dead_code)]

#[derive(Clone)]
struct Reg {
    name: &'static str,
    /// the incumbent this kernel replaces — the admission oracle.
    replaces: Option<&'static str>,
}

/// Byte parity: every 16-bit word of `got` equals the predecessor's.
/// Unequal, odd or empty buffers have nothing to compare — refuse.
fn words_equal(got: &[u8], want: &[u8]) -> Result<(), String> {
    if got.len() != want.len() || got.len() % 2 != 0 {
        return Err("unequal or odd-size buffers: nothing to compare".into());
    }
    for (i, (g, w)) in got.chunks(2).zip(want.chunks(2)).enumerate() {
        if g != w {
            return Err(format!("word {i} differs: {g:02x?} != {w:02x?}"));
        }
    }
    Ok(())
}

fn admit(reg: &Reg, rows: &[u16], predecessor_bytes: &[u8]) -> Result<(), String> {
    // (a) the registration must NAME the kernel it replaces.
    let pred = reg.replaces.ok_or("replacement without a declared predecessor")?;
    let _ = pred;
    // (b) byte parity on the SAME rows — never a tolerance.
    words_equal(&flat_u16(rows), predecessor_bytes)?;
    // (c) the tamper arm lives in the TEST: a copy of the real output
    // with one word changed MUST be refused (asserted, not assumed).
    Ok(())
}

// (d) the sums gate keeps its INDEPENDENT f64 reference and (e) its
// bound is derived from the DECLARED accumulation's own arithmetic —
// never from the deleted tolerance's shadow.
fn sums_bound(accum_terms: usize, mantissa_bits: u32) -> f64 {
    // error grows with the term count and shrinks with the width —
    // the arithmetic decides, not a hand-typed 5%.
    (accum_terms as f64) * 2.0_f64.powi(-(mantissa_bits as i32))
}

fn flat_u16(rows: &[u16]) -> Vec<u8> {
    rows.iter().flat_map(|w| w.to_le_bytes()).collect()
}

// (f) the default path is byte-identical: the opt-in lane allocates
// zero pipelines when its flag is unset, and blank/malformed flag
// values refuse at startup by name (never "treated as unset").
pub fn parse_flag(env: Option<&str>) -> Result<bool, String> {
    match env {
        None => Ok(false),
        Some("0") => Ok(false),
        Some("1") => Ok(true),
        Some(other) => Err(format!("FLAG={other}: blank or malformed refused at startup")),
    }
}
"#
            .to_string(),
        },
        // ── the broadcast-index consistency law — two readers of a
        // shared possibly-broadcast operand derive addresses with the
        // SAME broadcast rule keyed on the operand's OWN extent ──
        // Source: ggml-org/llama.cpp @ 499cfcc (#34597), MIT.
        KernelRule {
            rule_id: "broadcast-operand-index-derivation-matches-its-extent".to_string(),
            gpu_concept: r#"MECHANISM (the broadcast-index consistency law; category MemoryAccess — broadcast addressing): every consumer of a possibly-BROADCAST tensor derives its address with the SAME broadcast rule keyed on the operand's OWN extent, never the consumer batch's full stride — when two readers of one shared buffer disagree on the shared dim's index convention (one steps it by the consumer batch's stride, the other mods it by the buffer's broadcast extent), the disagreement is simultaneously a WRONG-RESULT (one reader skips data it should read) and an OUT-OF-BOUNDS (the other walks past the buffer's end). THE SPECIMEN (ggml-org/llama.cpp @ 499cfcc9dbe3fe36309d4e27e983775fda00f70f "CUDA: FA mask scan reads a mask shared by every sequence (#34597)", MIT; the fix's second commit switches the scan to fastmodulo): the host-side KV-max precompute — verbatim from the commit body — "flash_attn_mask_to_KV_max stepped through the mask by sequence*nb[3] while the attention kernels read it at (sequence % ne33)*nb[3]. With one mask shared by several Q sequences (mask->ne[3] == 1, Q->ne[3] > 1) the scan read past the mask: the vec kernel then skipped keys it should attend, and a mask at the end of its buffer gave an illegal memory access." The test that pins it: "test_flash_attn_ext_mask_shared views the mask as slice 0 of a tensor whose other slices are +inf, so a read past it changes the result." THE FIX AT THE PIN (ggml/src/ggml-cuda/fattn-common.cuh:1009): `mask += fastmodulo(sequence, ne33)*s33 + jt*ncols1*s31;` — the scan now applies the SAME modulo-broadcast rule the attention kernels apply (`fastmodulo(sequence, ne33)`), so the two readers agree on every row and the scan can never step past the broadcast extent. THE ASYMMETRY THAT CAUSED IT: `ne33` (the mask's 4th extent) can be 1 while the batch's sequence count is >1 — the broadcast — and the host scan treated the shared dim as full-stride (`sequence*nb[3]`), reading row `sequence` of a 1-row mask. DECISION CONTENT: (a) THE BROADCAST RULE IS A PROPERTY OF THE OPERAND, NOT THE CONSUMER — the index convention for the shared dim derives from the operand's OWN extent (`ne33 == 1` ⇒ modulo-broadcast), and every reader applies the same derivation; (b) A DISAGREEMENT IS TWO BUGS AT ONCE — the full-stride reader produces both a wrong result (skipped keys) and an OOB (past the buffer), so testing one axis is not enough: the pinning test must make OOB OBSERVABLE in the result (the +inf-slice trick: reading past the mask reads a slice that changes the answer); (c) THE HOST PRECOMPUTE IS A KERNEL READER TOO — the host-side scan that precomputes per-sequence KV bounds reads the same mask the device kernels read and inherits the same index law; (d) modulo-broadcast on the shared dim is the correction — keyed by the operand's extent, computed once per sequence. REGIME: any shared operand with a broadcast dim read by multiple consumers (host precompute + device kernels), attention masks shared across sequences/batches, KV caches shared across beams, normalization stats shared across rows. ANTI-REGIME: consumers that never index the shared dim (no convention to disagree on); operands where broadcast is structurally impossible (extent always equals the batch — the modulo is a no-op but still correct to spell); per-consumer private operands (each owns its extent — the law is vacuous but harmless). KINSHIP (greps at authoring HEAD, 3+ vocabularies — 'broadcast.*index|index.*broadcast|ne33|modulo.*broadcast', 'mask.*scan|kv_max|stride.*mismatch|shared.*operand', 'fastmodulo|sequence.*ne33', every hit read): the gqa-zero-stride faces (B407 F3, on `entries_gpu_01`'s family) own stride-0 BROADCAST on the WEIGHT side at LOAD (a weight expanded with stride 0 — the load-side broadcast); THIS owns the index-DERIVATION consistency between two kernel readers of the same shared buffer (the consumer-side agreement law) — adjacent axes, compose; `routed-slot-index-width-covers-global-slot-domain` (entries_gpu_195, the 12-13c R2) owns index WIDTH choice (the routed domain's cardinality vs a sibling dtype) — THIS index RULE choice (full-stride vs modulo-broadcast) — compose; `i % n_head` modulo-shared-weights (entries_gpu_02) owns the modulo CONSUMPTION pattern (heads sharing weights mod head count) — THIS the failure class when one reader of a shared operand OMITS the modulo the others apply; `index-must-follow-layout-stride` class rules own stride/layout derivation generally — the broadcast-extent convention is the named special case. GRADE B− (a real wrong-result + OOB class with a clean fix; the mechanism is small but the two-bugs-at-once framing and the host-precompute-also-reads clause are load-bearing). NotBenchable-by-platform: the win is a CUDA FA mask-scan fix (wrong-result + IMA on shared masks) the validator cannot host; the index-agreement + broadcast-extent + OOB-observability arms are CPU-fixture-testable and ARE the fixtures. NO GOAT cells owed, asserted. P113: merged upstream (499cfcc in ggml-org master) — decision content, never a PR. Source: ggml-org/llama.cpp @ 499cfcc9dbe3fe36309d4e27e983775fda00f70f (#34597, merged; the fastmodulo follow-up in the same PR), MIT — ggml/src/ggml-cuda/fattn-common.cuh:1000-1009 (the scan signature + the fixed indexing) + tests/test-backend-ops.cpp (test_flash_attn_ext_mask_shared, the +inf-slice observability trick). T0 clone .raw/leads1213e/llamacpp 2026-12-13 @ 5e2a182d, quotes byte-verified via git show at the pin. Quotes verbatim at the pin. Batch 518 / Plan 494."#.to_string(),
            ref_shape: r"// ref_shape: two readers of one shared mask disagree on the shared
// dim — the host precompute steps it by the BATCH's sequence stride
// while the kernels mod it by the mask's own extent. With a
// broadcast mask (mask_len == 1, sequences == N > 1) the host scan
// walks off the end: wrong KV bounds AND an out-of-bounds read.
#![allow(dead_code)]

const MASK_EXTENT: usize = 1; // mask->ne[3] == 1 — one mask, broadcast
const SEQUENCES: usize = 8; // Q->ne[3] > 1 — the batch

fn kv_max_host_scan(mask: &[f32], mask_stride: usize) -> Vec<usize> {
    let mut kv_max = vec![0_usize; SEQUENCES];
    for seq in 0..SEQUENCES {
        // WRONG: full stride by the BATCH's sequence count — reads
        // row `seq` of a ONE-row mask.
        let row = &mask[seq * mask_stride..];
        kv_max[seq] = count_attended(row);
    }
    kv_max // seq >= 1 read garbage; seq == 7 was past the buffer
}

fn kernel_reader(mask: &[f32], mask_stride: usize, seq: usize) -> usize {
    // the kernels apply the broadcast rule: (seq % ne33) * s33
    let row = &mask[(seq % MASK_EXTENT) * mask_stride..];
    count_attended(row)
}

fn count_attended(_row: &[f32]) -> usize { 0 }
"
            .to_string(),
            opt_pattern: r"// opt_pattern: the SAME broadcast rule on BOTH sides, keyed by the
// operand's OWN extent — the host scan mods by the mask extent
// exactly like the kernels (fastmodulo on device), so the two
// readers agree everywhere and the scan cannot step past the
// broadcast extent. The test makes OOB OBSERVABLE: the mask is
// viewed as slice 0 of a buffer whose other slices are +inf, so a
// read past it changes the result.
#![allow(dead_code)]

const MASK_EXTENT: usize = 1;
const SEQUENCES: usize = 8;

fn kv_max_host_scan(mask: &[f32], mask_stride: usize) -> Vec<usize> {
    let mut kv_max = vec![0_usize; SEQUENCES];
    for seq in 0..SEQUENCES {
        // FIXED: the operand's extent decides the rule — (seq % ne33)
        // — the same derivation the device kernels apply.
        let row = &mask[(seq % MASK_EXTENT) * mask_stride..];
        kv_max[seq] = count_attended(row);
    }
    kv_max
}

fn kernel_reader(mask: &[f32], mask_stride: usize, seq: usize) -> usize {
    // unchanged — the kernels were RIGHT; the host now matches them.
    let row = &mask[(seq % MASK_EXTENT) * mask_stride..];
    count_attended(row)
}

/// The pinning test's trick: mask lives at slice 0; everything past
/// it is +inf. A reader that walks past the broadcast extent reads a
/// different value — the wrongness becomes observable in the result,
/// not just in a sanitizer.
fn observability_buffer(mask: &[f32]) -> Vec<f32> {
    let mut buf = vec![f32::INFINITY; mask.len().max(64)];
    buf[..mask.len()].copy_from_slice(mask);
    buf
}

fn count_attended(_row: &[f32]) -> usize { 0 }
"
            .to_string(),
        },
        // ── the allow-list admission polarity — a kernel-admission gate
        // enumerated by DENIAL routes the un-enumerated complement into
        // a wrong branch; the allow-list + unknown→NaN is the fix ──
        // Source: ggml-org/llama.cpp @ 5e2a182 (#34518), MIT.
        KernelRule {
            rule_id: "capability-gate-allow-list-not-deny-fallthrough".to_string(),
            gpu_concept: r#"MECHANISM (the allow-list admission polarity; category Dispatch — fusion admission): a kernel-admission gate that enumerates its refusals (a DENY list) silently routes every un-enumerated complement into the fused path — a new enum member added later is admitted BY OMISSION, and lands in whichever kernel branch happens to handle its neighbors (silently wrong numbers, debuggable only by luck). The allow-list spelling — enumerate the ops the kernel IMPLEMENTS, refuse the complement BY NAME — admits by knowledge instead: "Use an allow-list and make unknown ops produce NaN in the kernel." THE SPECIMEN (ggml-org/llama.cpp @ 5e2a182d83913362371493031fe8f3a0c3aa1d82 "opencl: only fuse q4_K gate/up GLU for GLU ops the kernel implements (#34518)", MIT): the fused q4_K gate/up GEMV's admission gate — verbatim — "The fused q4_K gate/up GEMV denied only SWIGLU_OAI, so SWIGLU_CLAMP fell through to the GEGLU_QUICK branch of glu_apply. Use an allow-list and make unknown ops produce NaN in the kernel." THE FIX AT THE PIN, two halves: (a) the host gate (ggml/src/ggml-opencl/ggml-opencl.cpp, `ggml_opencl_can_fuse`) — the old two-line deny ("// SWIGLU_OAI carries extra alpha/limit params -> not handled by the fused kernel; if (ggml_get_glu_op(glu) == GGML_GLU_OP_SWIGLU_OAI) { return false; }") becomes an allow-list switch — "// only the GLU ops implemented by glu_apply in gemv_noshuffle_q4_k_f32.cl; switch (ggml_get_glu_op(glu)) { case GGML_GLU_OP_REGLU: case GGML_GLU_OP_GEGLU: case GGML_GLU_OP_SWIGLU: case GGML_GLU_OP_GEGLU_ERF: case GGML_GLU_OP_GEGLU_QUICK: break; default: return false; }" — five enumerated cases, default refuses; (b) the kernel side (gemv_noshuffle_q4_k_f32.cl, `glu_apply`) gains the loud arm: `} else {  // not fused by the host; act = NAN; }` — an unknown op that reaches the kernel anyway produces NaN, a LOUD wrong-answer a user reports, never a plausible-but-wrong activation that ships. THE POLARITY LAW: a deny-list is incomplete BY CONSTRUCTION the day a new variant is added (the complement set is open-ended; the enumerator's knowledge is closed); an allow-list is complete by construction (its set is exactly what the kernel implements); the kernel-side NaN arm is the second line of defense that converts a future host-gate miss from silent-wrong to loud-wrong. DECISION CONTENT: (a) admission gates over closed enumerations spell the ALLOWED set, never the denied one; (b) the unknown case refuses AT THE GATE (typed refusal naming the op) and, if it can still reach the kernel, produces NaN there (loud, debuggable) — never a neighbor-branch fallthrough; (c) the allow-list's authority is the KERNEL's implementation surface ("only the GLU ops implemented by glu_apply") — the list is derived from what the kernel body actually handles, not from what today's callers use; (d) when a new member lands, the fix is to extend the allow-list AND the kernel together (the gate and the implementation are one contract). REGIME: fusion/dispatch admission gates over enum-keyed kernel variants (GLU/SwiGLU families, activation ladders, quant-format ladders), op-dispatch tables with a fused fast path. ANTI-REGIME: gates over open-ended predicates (a deny list over a truly closed two-valued space is equivalent — the law binds where the enum grows); allow-lists not derived from the implementation (a list copied from the callers is the same guess in different clothes); NaN-as-silent (the kernel arm must be reachable-and-loud, not dead code behind an always-true gate). KINSHIP (greps at authoring HEAD, 3+ vocabularies — 'allow.list|deny.list|allowlist', 'glu.*fuse|fuse.*glu|fallthrough', 'unknown.*nan|nan.*unknown|silent.*wrong', every hit read): `new-quant-mode-refused-where-kernels-absent` (entries_gpu_178, B444 R1) owns the dispatch-completeness TRIAD for NEW modes (dead-conservative / decline-key-incomplete / new-member-admitted — the completeness discipline when a mode lands); THIS the deny-list-vs-allow-list POLARITY of an existing gate (the blacklist is incomplete by construction the day a variant is added) — compose (the triad governs landing a new member cleanly; THIS governs the gate's spelling so a future member cannot slip); `deny-list-completeness-gated-emitted-last` (sec, B402) owns confinement-profile deny ORDERING (protective denies emitted last so they win) — a different sink entirely (profile assembly, not kernel admission), cited; `unknown-capability-refused`-class rules own the refusal vocabulary at the API plane — the kernel side here is the same law one layer down with the NaN arm. GRADE B− (face-or-rule DECIDED RULE at authoring: the polarity IS the mechanism — deny-by-omission vs admit-by-enumeration is a named, testable contract with the NaN second line; a face on the gpu_178 triad would lose the NaN clause and the fallback-shape analysis). NotBenchable-by-platform: the win is an OpenCL fused-GEMV admission fix (silent-wrong activations under a new GLU variant); the allow-list polarity + unknown→NaN arms are CPU-fixture-testable and ARE the fixtures. NO GOAT cells owed, asserted. P113: merged upstream (5e2a182 in ggml-org master) — decision content, never a PR. Source: ggml-org/llama.cpp @ 5e2a182d83913362371493031fe8f3a0c3aa1d82 (#34518, merged), MIT — ggml/src/ggml-opencl/ggml-opencl.cpp `ggml_opencl_can_fuse` (the allow-list switch diff) + ggml/src/ggml-opencl/kernels/gemv_noshuffle_q4_k_f32.cl `glu_apply` (the `else { act = NAN; } // not fused by the host` arm). T0 clone .raw/leads1213e/llamacpp 2026-12-13 @ 5e2a182d, quotes byte-verified via git show at the pin. Quotes verbatim at the pin. Batch 518 / Plan 494. FACE (Batch 601 — Plan 595 / Research 601, count-neutral, the CAPABILITY-PATH instance): jundot/omlx tag v0.8.9 @ 7053ba8ec993290e17856c317e184a20a4a016f7 (Apache-2.0; clone `.raw/omlx`, checkout verified at the pin THIS batch) — PR #5994 'perf(qwen moe): keep multi-request verifies on the fast expert paths' (merge 1e6de20c, squash-merged so the intermediate 'drop blanket NAX catch' commit is PR-internal and NOT verifiable from the clone — the merged state is what carries the law, disclosed): the fast NAX expert path gates on the capability DIRECTLY (routed_nax_moe: `if rows * block.top_k < block.num_experts or not is_nax_available(): return None` — an explicit enumerated admission, no try/except) and the row-exact posture routes PAST the fast path by construction (`y = None if row_exact else routed_nax_moe(feed_forward, x)` in the verify_window wrapper, qwen35_moe_routed_decode.py) — the blanket catch-and-fall-through (any error → the slow path silently, wrong posture included) is replaced by enumerated gates that refuse by name and fall through only on a REFUSAL, never on a swallowed failure; the merged state's PR-body quote 'keep L=1 batched decode row-exact and drop blanket NAX catch' names both halves. The host's allow-list law unchanged: enumerate what is admitted, refuse the complement typed — never let an un-enumerated path (here: a caught error) land in the fast lane. Batch 601 / Plan 595 / Research 601. FACE (Batch 608, count-neutral, the THIRD engine instance — ml-explore/mlx PR #5214 merge d21fc3576d72f07705f003b8fd7910d3ae777276, MIT, clone .raw/mlx-pr5214 checkout verified at the merge THIS batch, quotes byte-verified at the pin): the typed-refusal family's third member rides the fused SDPA backward's NAX gate — the capability check enumerates the UNVALIDATED DEPENDENT and refuses by name while the unfused fallback stays reachable: 'if (output_logsumexp && (window_size > 0 || has_arr_mask) && metal::is_nax_available()) { return { false, "the backward pass with a window or an array mask is NYI on NAX GPUs." }; }' (scaled_dot_product_attention.cpp :1240-1245). The three-engine chain the face now carries: llama.cpp #34518 (allow-list + NaN arm) -> omlx #5994 (enumerated admission, no blanket catch) -> mlx #5214 (capability-scoped typed refusal naming the unvalidated dependent, the guarded configs only — the refusal is scoped to (logsumexp && window/array-mask), NOT a blanket NAX ban: the forward and the windowless backward keep their validated paths). Same law, third spelling: the refusal names WHAT is unvalidated (backward-with-window-or-array-mask ON NAX), the fallback answers the rest, and the message is the dependency record a future NAX-validation commit deletes. Batch 608 / Plan 601 / Research 606."#.to_string(),
            ref_shape: r"// ref_shape: the admission gate enumerated by DENIAL — it refuses
// the one member known to be unhandled and admits everything else.
// The complement is open-ended: the next enum member added falls
// through to whichever branch handles its neighbor, silently.
#![allow(dead_code)]

#[derive(Clone, Copy, PartialEq, Eq)]
enum GluOp { Reglu, GeglU, Swiglu, GeglUErf, GeglUQuick, SwigluOai, SwigluClamp }

fn can_fuse(op: GluOp) -> bool {
    // the DENY list: refuses ONLY the member someone once noticed.
    op != GluOp::SwigluOai // SwigluClamp (added later) sails through
}

fn glu_apply(op: GluOp, g: f32, u: f32) -> f32 {
    match op {
        GluOp::GeglU => 0.5 * g * (1.0 + tanh(0.797_884 * g * (1.0 + 0.044_715 * g * g))),
        GluOp::Swiglu => g / (1.0 + (-g).exp()),
        GluOp::Reglu => g * u * (g > 0.0) as i32 as f32,
        GluOp::GeglUErf => 0.5 * g * (1.0 + erf(g * 0.707_106_78)),
        GluOp::GeglUQuick => g * (1.0 / (1.0 + (1.702 * g).exp())),
        // SwigluClamp hits HERE — the GEGLU_QUICK-shaped branch never
        // written for it: a plausible, silently WRONG activation.
        _ => g * (1.0 / (1.0 + (1.702 * g).exp())),
    }
}

fn tanh(x: f32) -> f32 { x.tanh() }
fn erf(x: f32) -> f32 { libm_erf(x) }
fn libm_erf(x: f32) -> f32 { x }
"
            .to_string(),
            opt_pattern: r"// opt_pattern: the ALLOW list — the gate enumerates exactly the ops
// the kernel implements and refuses the complement BY NAME; the
// kernel's unknown arm is NaN (a loud wrong-answer a user reports,
// never a plausible neighbor-branch value). Gate and kernel are one
// contract: a new member extends BOTH together or is refused.
#![allow(dead_code)]

#[derive(Clone, Copy, PartialEq, Eq)]
enum GluOp { Reglu, GeglU, Swiglu, GeglUErf, GeglUQuick, SwigluOai, SwigluClamp }

fn can_fuse(op: GluOp) -> bool {
    // the ALLOW list: only the GLU ops the kernel body implements.
    matches!(
        op,
        GluOp::Reglu | GluOp::GeglU | GluOp::Swiglu | GluOp::GeglUErf | GluOp::GeglUQuick
    ) // SwigluOai AND SwigluClamp both refuse — by knowledge, not luck
}

fn glu_apply(op: GluOp, g: f32, u: f32) -> f32 {
    let act = match op {
        GluOp::GeglU => 0.5 * g * (1.0 + tanh(0.797_884 * g * (1.0 + 0.044_715 * g * g))),
        GluOp::Swiglu => g / (1.0 + (-g).exp()),
        GluOp::Reglu => g,
        GluOp::GeglUErf => 0.5 * g * (1.0 + erf(g * 0.707_106_78)),
        GluOp::GeglUQuick => g * (1.0 / (1.0 + (1.702 * g).exp())),
        // NOT fused by the host — if one ever reaches the kernel
        // anyway, produce NaN: loud, debuggable, never plausible-wrong.
        _ => f32::NAN,
    };
    act * u
}

fn tanh(x: f32) -> f32 { x.tanh() }
fn erf(x: f32) -> f32 { libm_erf(x) }
fn libm_erf(x: f32) -> f32 { x }
"
            .to_string(),
        },
    ]
}
