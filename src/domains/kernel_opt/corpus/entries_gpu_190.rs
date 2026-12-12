//! Batch 497 — the fusion reuse-admission slice, rule half (Plan 474).
//! ONE rule from the 12-12 staged-leads addendum's `kernel_opt` pool head
//! (`.distill/001_mining_queue_snapshot.md`, staged zed-1ad792bb@amo):
//! ggml-org/llama.cpp `5feeada592b0` (#34163, the CUDA guard) +
//! `a420321aa41a6` (#34108, the Metal guard), MIT — TWO engines, ONE
//! law, one window. T0 clones `.raw/b497-*` 2026-12-12, both commits
//! verified MERGED into master (P113: the guards are the source's OWN
//! landed decisions — decision content, never an outbound-PR surface),
//! the commit bodies + both diffs read in full, every quote
//! byte-verified at the pins; clones removed at the landing commit.
//!
//! Faces (count-neutral, their OWNERS' files — this file never carries
//! a face): the argmax all-neg-inf valid-index atom (llamacpp
//! `6668410446f9` #33974) → `entries_gpu_149`'s
//! `chunked-argmax-strict-gt-tie-identical`; the no-shared-input-
//! no-barrier overlap admission atom (uzu `534e8fac` #1415) →
//! `entries_gpu_111`'s sync-cost family host; the estimator
//! NaN-exclusion atom (vllm `88e210375ec5` #68199) → sec
//! `entries_04`'s `excluded-sumexp-complement-cancellation`.
//!
//! NOTHING INVENTED: every quote read at the pinned clones this
//! session. ORIGINAL Rust CPU-twin fixtures only (the transcription
//! law): the decision shape re-authored std-only, never a GPU timing
//! claim — NotBenchable-by-domain (the win metric is CORRECTNESS — the
//! fused kernel refuses to run on a chain whose elided intermediates
//! are reused, because a second consumer would read a buffer the fused
//! kernel never wrote; the corpus validator prices ns/iter + allocs,
//! it cannot price a silent-wrong-read refusal). The typed refusal
//! battery, the per-slot use-count semantics and the never-written
//! demonstrator are CPU-testable and ARE the fixtures (the
//! Batch-485/493 validator-axis disclosure posture).
//!
//! Fixture: `fixtures/b497_fixtures.rs` (standalone-compiled AND
//! executed at debug AND -O before entry; the gate caught TWO
//! authoring defects en route: position-vs-id node indexing in the
//! model, and a junk placeholder node — both fixed before entry).

#![allow(dead_code)]

use crate::domains::kernel_opt::KernelRule;

#[allow(clippy::too_many_lines)]
pub fn entries() -> Vec<KernelRule> {
    vec![
        // ── F: fusion — a fused kernel that stores only the LAST node
        // elides its intermediates, so the admission guard must refuse
        // any chain where an elided intermediate has a use outside the
        // fused chain: a second consumer reads a buffer the fused
        // kernel NEVER WRITES, silently, with no crash. ──
        KernelRule {
            rule_id: "fusion-reused-intermediate-refusal".to_string(),
            gpu_concept: "MECHANISM (the fusion-elision reuse-admission law; category F — Fusion): a fused kernel that stores only the LAST node of its chain elides the intermediates — rms_norm, mul — so any use of an elided intermediate OUTSIDE the fused chain reads a buffer the fused kernel never writes: 'The fused kernel never writes rms_norm or mul, so a mul of the norm with itself or a rope that takes the norm or mul as freq factors read memory that was never written' (llama.cpp #34163 commit body, ggml-org/llama.cpp @ 5feeada592b0519aa06b65c258932aee59613e03, MIT; the failure class is SILENT-WRONG — the numbers are garbage, no crash, no error, the step completes and publishes the wrong read). TWO ENGINES, ONE LAW, ONE WINDOW (both merged within days of the same repro #33234): the CUDA guard checks the two reuse shapes by OPERAND IDENTITY — `if (mul->src[0] == mul->src[1]) { return false; }` (a mul of the norm with itself) and `for (int i = 1; i < GGML_MAX_SRC; ++i) { if (rope->src[i] == rms_norm || rope->src[i] == mul) { return false; } }` (a rope sourcing its FACTOR slots — slot >= 1, never the chain-consumed slot 0 — from an elided intermediate), both in ggml_cuda_should_fuse_rms_norm_mul_rope (fusion.cu, 5feeada); the Metal guard checks the same law by USE COUNT — `for (int j = 0; j < n_ops - 1; j++) { if (ggml_node_get_use_count(gf, node_idxs[idx + j]) != 1) { return false; } }` over every ELIDED member of the chain in ggml_metal_fusion_check_norm ('the fused kernel stores only the last node; each elided intermediate must be consumed exactly once, else a second use (e.g. mul(a, a)) reads a buffer that is never written. Require each elided intermediate to have exactly one use, mirroring the Vulkan guard', ggml-metal-fusion.cpp, a420321aa41a6261d0efd48212b329343efac897) — the Vulkan guard the prior art, the third engine. THE TWO SPELLINGS ARE TWO GRANULARITIES OF ONE COUNT: per-SRC-SLOT (mul(a, a) is TWO uses of the norm output — one consuming node, two consuming slots) and per-OPERAND-IDENTITY (the mul's two slots name the same node — refused by name before the count runs); a per-NODE count would MISS mul(a, a), which is exactly why the count must be slot-granular or paired with the identity arms. THE SUBGRAPH-CHECK HAZARD: the chain was validated with ggml_can_fuse_subgraph, 'which lets an intermediate have several uses as long as they are inside the fused nodes' — a shape-validity check is NOT an independence check; the fused kernel's WRITE SET is only its last node, so admission must verify every elided intermediate's READ SET equals the chain's own consumption. DECISION CONTENT: the admission guard refuses the FUSION (the chain executes unfused, correct and slower), never rewrites the chain — a refusal is silent-safe, an admission of a reused intermediate is silent-wrong; the asymmetry pins the fail-closed direction. REGIME: fused-kernel builders over a graph (norm/mul/rope-class chains, any engine that elides intermediates: kernel fusions storing only the tail node, graph-capture rewrites, template-default fused paths); the guard runs at ADMISSION time (fusion decision), not in the kernel. ANTI-REGIME: fusions that WRITE every member (no elision — nothing to refuse); an intermediate consumed only inside the chain (the normal case, use-count exactly 1 — admitted); runtime cache-elision of VALUES whose reuse the kernel itself serves (different mechanism). KINSHIP (grep over src/domains/kernel_opt/corpus/, 3+ vocabularies at landing HEAD — 'never-written', 'use_count|use-count', 'reused|reuse', 'elided', 'fuse', every hit read): fuse-count-into-mutation-pass (entries_gpu_03) owns the HOST-side batch ELISION axis — one comparison skips the whole step sequence when the workset is empty; THIS owns the fusion ADMISSION axis — whether a multi-node chain may fuse given its intermediates' external uses; adjacent-step-kernels-fuse-mode-specialized + the B321 comms-boundary fusion + gpu_104's grouped-expert graph-fusion own the fuse-WHEN-SAFE mechanism builders (pattern matching, capability arming) — none checks the ELIDED-INTERMEDIATE independence contract (the B496 rule's own dedup note named this axis unowned: 'the fusion families own fuse-WHEN-safe, this owns the REUSE-ADMISSION half'); smem-staging-gated-by-cross-thread-reuse (entries_gpu_07) owns a REUSE-COUNT gate on WHETHER TO STAGE an operand in shared memory — a resource-placement decision, not a fusion admission; write-coverage-proven-uninitialized-alloc (the vllm zero-fill elision law) owns the HOST-side skip-a-FILL gate under an enumerated write-coverage proof — its proof half names never-written REGIONS for skipping, THIS names never-written REGIONS created by fusion and refused; grouped-expert-routing (entries_gpu_104) is the graph-fusion whose matcher-side refusals inspired the shape — different guard object (route shape, not intermediate independence). NotBenchable-by-domain: the win metric is the REFUSAL of a silent-wrong read — no latency axis exists (the unfused fallback is the correct-but-slower path by design), and the corpus validator prices ns/iter+allocs, not correctness refusals; the typed refusal battery, the slot-granular use-count semantics and the never-written demonstrator ARE the fixture surface (the Batch-485/493 validator-axis disclosure posture, asserted pre-landing — no GOAT cells owed); the FIXTURE IS A CPU MODEL of the graph-admission DECISION SHAPE — the engines' graph walks and fused kernels are never executed, the model reproduces the elision contract (what admits, what refuses by name, what a never-written read costs), never the engines' bytes PAST-PIN DISCLOSURE (verdict-gate finding, 2026-12-12): master's ggml_node_has_n_uses — the helper the Metal count check rides — has hardened PAST the a420321 pin to ALSO refuse views and output-flagged nodes; the pin's guard loop read ggml_node_get_use_count(...) != 1 directly, the view/output-flag exclusions are a later hardening of the same count, disclosed here so the rule never claims the pin carried them. P113: both guards are the source's OWN landed decisions (verified merged into master at the pins, merge-base-checked) — decision content, never an outbound-PR candidate. Fixture b497: the refusal battery (the clean chain admitted; mul(a, a) by identity; a rope factor sourced from the chain; an external second consumer by use count — each refusal TYPED by name), the never-written demonstrator (the unguarded admission executes, the second consumer reads the never-written buffer as garbage, silently wrong against the unfused reference — then the guarded seam refuses), the slot-granular use-count semantics (one consuming NODE, two consuming SLOTS), and the planted control (an admitted chain's stored value equals the unfused reference, bit-identical). Source: ggml-org/llama.cpp @ 5feeada592b0519aa06b65c258932aee59613e03 (CUDA, #34163) + a420321aa41a6261d0efd48212b329343efac897 (Metal, #34108), MIT — ggml/src/ggml-cuda/fusion.cu (ggml_cuda_should_fuse_rms_norm_mul_rope, the two identity arms) + ggml/src/ggml-metal/ggml-metal-fusion.cpp (ggml_metal_fusion_check_norm, the use-count loop + the law comment). Quotes verbatim at the pins. Batch 497 / Plan 474 (the 12-12 staged-leads addendum, B+ LEAD).".to_string(),
            ref_shape: r"// ref_shape: the fusion is admitted on CHAIN SHAPE alone — the
// subgraph check validates the op sequence and lets an intermediate
// carry any number of uses as long as they sit inside the fused
// nodes, so a reused intermediate (mul(a, a); a rope factor sourced
// from the chain; a second consumer elsewhere in the graph) admits.
// The fused kernel writes ONLY its last node; every elided
// intermediate keeps whatever the allocation held before the step.
#![allow(dead_code)]

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Op { Norm, Mul, Rope, Store }

struct Node { id: usize, op: Op, srcs: Vec<usize> }

struct Graph { nodes: Vec<Node> }

#[derive(Clone, Debug)]
struct Chain { members: Vec<usize> } // last = the stored node

// the pre-fix admission: shape matches → fuse. No independence check.
fn admit_unguarded(_graph: &Graph, _chain: &Chain) -> Result<(), String> {
    Ok(())
}

// the fused kernel: computes the chain, stores ONLY the last node.
// `bufs[e]` for an elided intermediate e stays None — in the engine
// that is whatever the allocation held before the step (garbage).
fn execute_fused(graph: &Graph, chain: &Chain) -> Vec<Option<f32>> {
    let mut bufs = vec![None; graph.nodes.len() + 1];
    bufs[chain.members[chain.members.len() - 1]] = Some(0.0); // only last
    bufs
}

// a second consumer OUTSIDE the chain reads the elided buffer:
// silently wrong, no error, the step completes and publishes it.
fn second_consumer_reads(bufs: &[Option<f32>], elided: usize) -> f32 {
    bufs[elided].unwrap_or(f32::NAN) // garbage masquerading as data
}".to_string(),
            opt_pattern: r"// opt_pattern: the admission guard refuses the fusion BEFORE it
// runs, two spellings of one law — the CUDA OPERAND-IDENTITY arms
// (typed by name, checked first) and the Metal USE-COUNT gate over
// every elided intermediate, counted PER CONSUMING SRC SLOT (mul(a, a)
// is one consuming node and two uses — a per-node count misses it).
#![allow(dead_code)]

#[derive(Debug, PartialEq)]
enum Refusal {
    ReusedElidedIntermediate { node: usize, uses: usize },
    MulInputsIdentical { mul: usize },
    RopeFactorFromChain { rope: usize, src: usize },
}

fn admit_guarded(graph: &Graph, chain: &Chain) -> Result<(), Refusal> {
    let elided: Vec<usize> =
        chain.members[..chain.members.len() - 1].to_vec();

    // (a) the identity arms, typed by name before the count runs
    for &m in &chain.members {
        let n = &graph.nodes.iter().find(|x| x.id == m).unwrap();
        if n.op == Op::Mul && n.srcs.len() == 2 && n.srcs[0] == n.srcs[1] {
            return Err(Refusal::MulInputsIdentical { mul: m });
        }
        if n.op == Op::Rope {
            for (slot, &s) in n.srcs.iter().enumerate() {
                if slot >= 1 && elided.contains(&s) {
                    return Err(Refusal::RopeFactorFromChain { rope: m, src: s });
                }
            }
        }
    }

    // (b) the use-count gate: each elided intermediate exactly ONE use,
    // counted per consuming src slot (the Metal spelling)
    for &e in &elided {
        let uses: usize = graph
            .nodes
            .iter()
            .map(|n| n.srcs.iter().filter(|&&s| s == e).count())
            .sum();
        if uses != 1 {
            return Err(Refusal::ReusedElidedIntermediate { node: e, uses });
        }
    }
    Ok(())
}

// a refusal is silent-safe: the chain executes unfused — correct and
// slower, the value-preserving fallback. Only an ADMITTED chain runs
// the fused kernel, and only when every elided read is internal.".to_string(),
        },
    ]
}
