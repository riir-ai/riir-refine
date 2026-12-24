//! Batch 504 — the 12-13 staged-leads kernel slice (Plan 482). THREE rules
//! from the 12-13 delta-sweep staging addendum: R1 the cubecl
//! `#[likely_uniform]` optimizer-admission law (#2454), R2 the llamacpp
//! routed-slot index-width law (#34505), R3 the llamacpp hexagon
//! narrow-consumer-into-producer-epilogue fusion (#34506); +4 count-neutral
//! face rows on their OWNERS (`entries_97` output-buffer-prezero ← vllm
//! `a38bef8` #71490; `entries_133` two-class-eviction ← tensorfold
//! `bd80c7c0`; `entries_gpu_175` affine-bias ← vllm `80cb704` #71803;
//! `entries_gpu_03` fast-math ← cubecl `f9868a4` #2406 — the faces ride the
//! owners' files, never this one). T0 clones `.raw/leads1213b/`
//! {cubecl, llama.cpp, vllm, tensorfold} 2026-12-13 at the lead pins —
//! cubecl HEAD == pin EXACT (the pin IS origin/main's tip at clone time);
//! every quote byte-verified at its pin. The staging's three disclosed
//! gaps read clean at T0: R1's PRE-snapshot files read IN FULL
//! (`pre.rs` + `comptime_short_circuit.rs`), FACE-3's diff read IN FULL
//! (`linear.py` + `vision.py`), FACE-4's diff read clean (artifact.rs — the
//! scaffold noise did not recur in the blobless clone). TWO staging
//! corrections carried: FACE-1's owner is `entries_97` (the rule lives at
//! `src/domains/rust_perf/corpus/entries_97.rs:36` — the staging's
//! `entries_96` cite corrected en route), and R1's commit message names
//! `Iterable::expand_with_no_speculate` — the PRE-RENAME spelling from the
//! stacked commits; the landed API is `expand_with_likely_uniform` (the
//! rename commit is inside the squash). Dedup at authoring HEAD (3+
//! vocabularies over `kernel_opt` + `rust_perf`, every hit read and ruled
//! in-row): `likely_uniform`/`likely.uniform` ZERO corpus-wide; speculat-hoist
//! hits are the speculative-DECODE serving axis (`gpu_01`/02/05/07) +
//! `gpu_152`'s speculation early-exit — none own the optimizer-admission
//! axis; uniform-branch hits are `gpu_02` broadcast-uniform-skip-reduce
//! (a REDUCTION correctness law) — no control-flow-uniformity owner;
//! ushort/65535/index-width hits are `gpu_149` (the i64 ADDRESS-multiply
//! pole, adjacent-distinct, cited both directions), `gpu_138` (the
//! gridDim.z launch ceiling — a different silent wall), `gpu_137` (a
//! normalization constant), `gpu_185` (a deliberate u16 table index under
//! a typed guard — the opposite posture); epilogue/VTCM/round-trip hits
//! are `gpu_72` (the CONSUMER-side fold direction — compose), `gpu_163`
//! (the reduce consumed in place — distinct mechanism), `gpu_190` (the
//! elided-intermediate independence admission — re-instantiated here at
//! the producer-epilogue site, cite both directions), `gpu_03`
//! epilogue-must-be-workgroup-local (the epilogue's own constraint —
//! compose). NOTHING INVENTED: ORIGINAL Rust CPU-twin fixtures only (the
//! transcription law) — every rule is NotBenchable-by-platform or
//! NotBenchable-by-model (no GOAT cells owed, asserted, the Batch-136
//! taxonomy). Fixture: `fixtures/b504_fixtures.rs` (standalone debug
//! AND -O).

#![allow(dead_code)]

use crate::domains::kernel_opt::KernelRule;

#[allow(clippy::too_many_lines)]
pub fn entries() -> Vec<KernelRule> {
    vec![
        // ── D: the uniform-branch hint vs speculative code motion — the
        // source declares the branch/loop the optimizer must not speculate
        // across, and every rewrite site preserves the declaration. ──
        // Source: tracel-ai/cubecl @ 6ef45d13, Apache-2.0.
        KernelRule {
            rule_id: "likely-uniform-branch-loop-hint-skips-speculative-pre".to_string(),
            gpu_concept: r#"MECHANISM (the uniform-branch hint vs speculative code motion; category D — dispatch, the optimizer's speculation admission): a GPU kernel compiler's speculative pass (partial redundancy elimination) treats a branch it cannot prove uniform as a speculation boundary it may CROSS — hoisting the branch arms' loads/stores out of the branch or loop so they run once per unit instead of once per taken path. When each path reads DIFFERENT memory ("one input out of many"), that hoist turns one read into a read per branch — the optimizer pays for a divergence the kernel author knows is not there. The law: when the branch or loop's condition/bound is LIKELY uniform across the plane (every unit takes the same path), the SOURCE declares it — `#[likely_uniform]` — and the compiler keeps speculative code motion from crossing the marked boundary. The source's own mechanism paragraph, verbatim (cubecl-book/src/core-features/comptime.md at the pin): "At a divergent branch, the optimizer may hoist work out of the branches so it runs once for every unit instead of once on each path. When each branch reads different memory, such as one input out of many, that turns one read into a read per branch. Use `#[likely_uniform]` when units in a plane are likely to take the same path. The optimizer treats that branch as uniform for speculative code motion, so it does not speculate across the branch. The hint does not require the condition to be uniform for correctness. It also applies to `for`, `while`, and `loop` conditions and has no effect on an unrolled loop." THE HINT IS PERF-ONLY: a wrong hint forfeits a hoist, never breaks execution — the attribute only BLOCKS speculation, it never enables uniform execution of a divergent branch. THE SPECIMEN (tracel-ai/cubecl @ 6ef45d13e28b51b24c035f1f07d6400168e5e40b #2454, "feat(opt): add #[likely_uniform] for branches and loops", Apache-2.0): the attribute parses on if/for/while/loop (cubecl-macros/src/parse/branch.rs reads `is_likely_uniform_attr` on each statement's attrs); the marker rides the IR as a unit attribute keyed "likely_uniform" (`dict_key!(LIKELY_UNIFORM_ATTR, "likely_uniform");`, cubecl-ir/src/dialect/branch.rs); the commit's expansion law, verbatim (renamed from the stacked commits' `#[no_speculate]`/`expand_with_no_speculate` spellings — the landed API is the likely_uniform name): "Loops are branches too: a divergent loop bound or condition lets speculative PRE hoist work out of the loop. while and loop pass the marker to WhileBuilder, which sets it on the loop it creates, as if does for its branch. for passes it through Iterable::expand_with_likely_uniform, a provided method that ignores it by default; the runtime range, slice, indexed and adapter iterables and the cubecl-tile iterables pass it to the loops they create, but not to loops in the body. A range loop rewritten into a while loop for break, return or terminate!() keeps the marker, lowering keeps it on scf.for and scf.while, and PRE stops speculation past a marked while condition." THE PRESERVATION MACHINERY (every site that could silently drop the hint carries it): `register_range_loop` re-reads the attribute off the RangeLoopOp and re-sets it on the WhileOp the rewrite produces (`let likely_uniform = for_op.get_operation().get_attr::<UnitAttr>(ctx, &LIKELY_UNIFORM_ATTR).is_some();` ... `if likely_uniform { set_likely_uniform(scope, while_op.get_operation()); }`); the branch→scf lowering copies it at all three to_scf sites (`copy_likely_uniform(ctx, branch, op)` on IfOp/ForOp/WhileOp); while/loop expand through `WhileBuilder::new_with_likely_uniform`. THE PRE GUARD (the deciding seam): seed_speculative's divergent-terminator arm gates on the hint BEFORE its own divergence verdict — `} else if let Some(term) = op.cast::<dyn UniformRegionTerminatorOpInterface>(ctx) && let Some(region_op) = term.get_operation().deref(ctx).get_parent_op(ctx) && !is_likely_uniform(ctx, region_op) && is_region_terminator_divergent(ctx, solver, &*term)` — a marked region never seeds speculation regardless of the solver's verdict (`fn is_likely_uniform(ctx: &Context, op: Ptr<Operation>) -> bool { op.get_attr::<UnitAttr>(ctx, &LIKELY_UNIFORM_ATTR).is_some() }` — "Whether the kernel hints that this control-flow operation is likely uniform across a plane."). THE PROOF (cubecl-opt/tests/pre.rs, both arms at the pin): `pre_likely_uniform_branch_keeps_shape_conditional` — an scf.if over plane.elect() whose then-arm computes cube.shape: UNMARKED, PRE hoists the shape op to the entry block (entry count 1, then count 0); MARKED, the op STAYS in the then-arm (entry 0, then 1) — the total count is 1 either way, the hint moves WHERE the work runs, never whether it runs. Same law for loops: `pre_likely_uniform_for_keeps_work_in_loop` — the marked scf.for keeps its math.i_add in the loop body; unmarked it hoists to the entry. DECISION CONTENT: (a) the hint is a SOURCE-level declaration the optimizer may ACT on, not a proof it must verify — the divergence solver's verdict is bypassed by the attribute, so the admission cost is one attribute lookup, never an analysis; (b) the marker must SURVIVE every rewrite that could lose it (range→while for break/return/terminate; branch→scf lowering; iterable expansion through adapters) — each of those sites is a place the hint could silently drop and the speculation returns, so the preservation is part of the law, not an implementation detail; (c) the hint is per-boundary (one branch/loop), never kernel-global — the unmarked divergent branches around it keep their normal treatment. CLASS SIGNATURE: a source attribute on a branch/loop whose condition or bound is uniform across the plane; the compiler's speculative pass checks the attribute before its own divergence verdict; every lowering/rewrite site preserves the attribute. REGIME: kernel DSLs whose optimizer runs speculative code motion (PRE-class hoisting) over control flow the source author knows is plane-uniform — boundary checks, early-exit guards, loop bounds derived from uniform tile counts; the common case is a guard whose arms read different memory. ANTI-REGIME: branches that genuinely benefit from hoisting (the hint forfeits the hoist's win — blanket marking is the anti-pattern, the hint's value is declaring the EXCEPTIONAL uniform case); unrolled loops (no effect — the pass runs on loops, not unrollings); comptime-resolved conditions (the branch does not exist at runtime). KINSHIP (greps over src/domains/kernel_opt/corpus/ at authoring HEAD, 3+ vocabularies — 'likely_uniform|likely.uniform', 'speculat.*hoist|hoist.*speculat', 'uniform.*branch|branch.*uniform', 'code motion|LICM|loop-invariant', every hit read): `elect-sync-single-thread-issue-serialization-loop` (gpu_172) owns the DEVICE-side issue form of a single-lane instruction (the assembler's election loop) — a different guard (the issue site, not the branch), a different payer (the assembler, not the optimizer's speculation pass); `broadcast-uniform-skip-reduce` (gpu_02) owns a REDUCTION correctness law over already-uniform VALUES (thread-uniform data, not control-flow uniformity); `hoist-group-invariant-scale-out-of-word-loop` (gpu_01) is the MANUAL hoist law (the author hoists a loop-invariant scale by hand — the inverse posture: THIS rule stops the COMPILER from hoisting work the author placed deliberately); the corpus's `speculat` vocabulary is the speculative-DECODE serving axis (gpu_01/02/05/07) + gpu_152's per-position speculation early-exit — none own the optimizer-admission axis (the sweep's staging greps found the same zero, re-verified here at 3+ vocabularies). Grade B (the family lead — a compiler-admission axis with zero prior owners; the mechanism verified by the upstream's own PRE tests). NotBenchable-by-platform: the win is the optimizer's hoist decision on a GPU runtime (where work executes); the corpus validator prices CPU ns/iter + allocs and cannot host the cubecl-opt pass pipeline; decision content verifiable by inspection — the hoisted-op counts are integer and reconstruct at the fixture (the marked/unmarked entry-vs-then counts). NO GOAT cells owed, asserted (NotBenchable-by-platform, no GOAT cells). P113: the source's own landed feature (shipped API at the pin, tested at the pin, HEAD == pin at clone) — decision content, never an outbound-PR candidate. Source: tracel-ai/cubecl @ 6ef45d13e28b51b24c035f1f07d6400168e5e40b #2454, Apache-2.0 (LICENSE-APACHE in-tree, dual MIT) — crates/cubecl-macros/src/parse/branch.rs (the attribute reads on if/for/while/loop) + crates/cubecl-ir/src/dialect/branch.rs (dict_key! LIKELY_UNIFORM_ATTR) + crates/cubecl-core/src/frontend/branch.rs (expand_with_likely_uniform + WhileBuilder::new_with_likely_uniform + register_range_loop's marker preservation + loop_expand_with_likely_uniform) + crates/cubecl-ir/src/dialect/scf.rs (copy_likely_uniform at the three to_scf sites) + crates/cubecl-opt/src/analyses/dataflow_solver/pre.rs (the seed_speculative guard + is_likely_uniform) + crates/cubecl-opt/tests/pre.rs (the two marked/unmarked count tests) + cubecl-book/src/core-features/comptime.md (the mechanism paragraph, quoted). T0 clone .raw/leads1213b/cubecl 2026-12-13, HEAD == pin EXACT, quotes byte-verified at the pin, clone removed at the landing commit. Quotes verbatim at the pin. Batch 504 / Plan 482 (the 12-13 staged-leads slice)."#.to_string(),
            ref_shape: r#"// ref_shape: the UNMARKED divergent-looking guard — the optimizer's
// speculative pass cannot prove the condition uniform, so it treats the
// branch as a speculation boundary it may cross: both arms' loads hoist
// to the entry block and every unit pays BOTH reads, where each arm
// reads different memory (one input out of many).
#[derive(Default, Debug)]
struct SpeculativePre {
    hoisted_to_entry: Vec<&'static str>,
}

fn select_lhs_rhs_unmarked(
    pre: &mut SpeculativePre,
    lhs: &[f32],
    rhs: &[f32],
    pos: usize,
    take_lhs: bool,
) -> f32 {
    // source: if take_lhs { lhs[pos] } else { rhs[pos] } — unmarked.
    // the pass hoists each arm's load "out of the branch" (modeled by
    // recording the hoist): 2 loads per unit instead of 1.
    pre.hoisted_to_entry.push("lhs_load");
    pre.hoisted_to_entry.push("rhs_load");
    if take_lhs {
        lhs[pos]
    } else {
        rhs[pos]
    }
}

#[test]
fn r1_ref_unmarked_hoists_both_arms() {
    let mut pre = SpeculativePre::default();
    let _ = select_lhs_rhs_unmarked(&mut pre, &[1.0], &[2.0], 0, true);
    assert_eq!(pre.hoisted_to_entry.len(), 2); // both arms' loads paid
}"#.to_string(),
            opt_pattern: r"// opt_pattern: the MARKED form — the hint names the branch
// plane-uniform and the pass checks it BEFORE its divergence verdict, so
// the loads keep their arms: each unit reads only the path it takes,
// and a wrong hint costs only the missed hoist (perf-only, never
// correctness).
#[derive(Default, Debug)]
struct SpeculativePre {
    hoisted_to_entry: Vec<&'static str>,
}

/// the compiler's seed_speculative guard, modeled: a marked region never
/// seeds speculation regardless of the solver's divergence verdict.
fn seeds_speculation(marked: bool, solver_says_divergent: bool) -> bool {
    solver_says_divergent && !marked
}

fn select_lhs_rhs_marked(
    pre: &mut SpeculativePre,
    lhs: &[f32],
    rhs: &[f32],
    pos: usize,
    take_lhs: bool,
) -> f32 {
    // source: #[likely_uniform] if take_lhs { lhs[pos] } else { rhs[pos] }
    let _ = seeds_speculation(true, true); // hint bypasses the solver
    if take_lhs {
        lhs[pos] // the load stays in ITS arm
    } else {
        rhs[pos]
    }
}

#[test]
fn r1_opt_marked_keeps_work_in_arms() {
    let mut pre = SpeculativePre::default();
    let _ = select_lhs_rhs_marked(&mut pre, &[1.0], &[2.0], 0, true);
    assert!(pre.hoisted_to_entry.is_empty()); // nothing hoisted past the mark
}

#[test]
fn r1_opt_hint_is_perf_only() {
    // a WRONG hint (the condition actually diverges) changes no executed
    // value — the modeled pass only refuses to hoist.
    assert!(!seeds_speculation(true, true));
    assert!(seeds_speculation(false, true));
}".to_string(),
        },
        // ── O: the routed-slot index-width law — a locally-computed gather
        // index must cover the routed domain's cardinality, never the
        // per-call row count or a sibling variant's dtype. ──
        // Source: ggml-org/llama.cpp @ b7eeced2, MIT.
        KernelRule {
            rule_id: "routed-slot-index-width-covers-global-slot-domain".to_string(),
            gpu_concept: r#"MECHANISM (the routed-domain index-width law; category O — index-width correctness): a gather/reorder kernel that materializes a routed view of its input — each post-routing slot reads the pre-routing row its router table names — must size the LOCAL index it computes from the router to the ROUTED DOMAIN's cardinality, never to the per-call row count, a per-launch tile bound, or a sibling variant's dtype. The routed domain is rows × experts across the WHOLE batch (the producer writes `post_router[out_pos] = n * topK + k;` over N×topK slots), and the derived source-row index enumerates the activation rows the routed view spans — a local `ushort` there wraps at 65,535 and EVERY row past it reads ANOTHER TOKEN'S activations: the silent-wrong-row class (no crash, no trap, plausible numbers downstream). THE SPECIMEN (ggml-org/llama.cpp @ b7eeced21d8310ff20ff920138e25fd64bfa070d #34505 "opencl: index the MoE activation reorder with 32 bits", MIT): kernel_moe_reorder_b computed the source row as `ushort activation_idx = router_idx / map_ratio;` where router_idx is the uint the router table holds (`uint router_idx = router[post_router_idx];` — padded slots carry the 0xFFFFFFFF sentinel and return before the read) and map_ratio divides routed slots to activation rows (host-side: `unsigned short map_ratio = ne20 / ne11;`). The one-line fix `ushort activation_idx` → `uint activation_idx`; the commit body verbatim: "kernel_moe_reorder_b held the source row in a ushort, so once a batch routes more than 65535 token-expert slots every row past that wraps and the GEMM reads another token's activations. test-backend-ops MUL_MAT_ID q8_0 n_mats=16 n_used=16 n=65536 (1M routed rows) fails with ERR 1.87 on the X2-90 when it takes this path. The f16 variant already used uint." THE VARIANT-DIVERGENCE TELL: the sibling f16 variant (kernel_moe_reorder_b_f16, same file) ALREADY carried the wide `uint activation_idx` — the two variants of ONE reorder kernel disagreed on their local index width, and only the q8_0 path took the narrow one; when sibling variants of the same kernel disagree on a local width, the narrow one is the suspect (the wide sibling is the proof the domain needs the width). DECISION CONTENT: (a) the width is chosen from the DOMAIN the index enumerates (the routed view's row space — what router_idx/map_ratio can produce), never from the per-launch grid, a dtype habit, or what today's test size happens to fit; (b) the wrap is SILENT — OpenCL ushort arithmetic truncates, no trap, no NaN; the GEMM downstream consumes plausible-looking numbers (measured ERR 1.87 at the named shape, not an error), so the review must ASK the domain-cardinality question at every derived gather index, not wait for a failure; (c) the fix is the DERIVED value's width — the router table already carries uint (re-widening the table is not the fix; narrowing the derived value was the defect). CLASS SIGNATURE: a reorder/gather kernel indexes its source through a locally-computed value derived from a router/dispatch table; the local index's type is narrower than the routed domain; past the narrow type's ceiling the gather reads foreign rows. REGIME: MoE/dispatched GEMMs with routed activation reordering (token×expert slot spaces), sparse gather pipelines whose derived index crosses a 16-bit boundary at production batch sizes, any kernel where a sibling variant's index dtype already disagrees. ANTI-REGIME: domains provably under the narrow ceiling (a per-call grid-local index into a per-call tile — bounded by the tile, not the batch); indices the producer itself already carries wide with a typed guard at the boundary (gpu_185's deliberate u16 pair-table under its enumerated admission — the OPPOSITE posture: a CHOSEN narrow index with a domain guard, vs this rule's unguarded domain mismatch); addressing math where the PRODUCT (index × stride) wraps rather than the index value itself — that pole is `i64-index-promote-before-stride-multiply` (entries_gpu_149, category O: promote the index to the wide type BEFORE the stride multiply — address-math width over >2^31-BYTE pools; THIS owns the index VALUE's width choice at the producer/consumer boundary feeding a gather — adjacent-distinct both directions: that rule's product wraps in the address computation, this rule's value wraps before the address even forms). KINSHIP (greps over src/domains/kernel_opt/corpus/ at authoring HEAD, 3+ vocabularies — 'ushort|u16.*wrap|65535|index.width|slot.count', every hit read): `i64-index-promote-before-stride-multiply` (gpu_149) — the ADDRESS-multiply pole, cited above, adjacent-distinct; `silent-zero-launch-row-chunked-past-grid-z-ceiling` (gpu_138) owns the GRID-DIMENSION ceiling (CUDA gridDim.z caps at 65535 and a launch over it fails WITHOUT RAISING — a launch-API wall, not an index-type wrap; both are silent 65,535-class walls, different walls, cite both directions); gpu_137's 65535.0 is a normalization CONSTANT (fp16 normalize), unrelated; `scale-bias-pair-dedupe-u16-index-table` (gpu_185) owns a u16 index TABLE as a size optimization under its own typed admission — the deliberate-narrow-with-guard posture, opposite. Grade B− (decision content — the win metric is correctness: the silent wrong-row read class; the upstream failure datum ERR 1.87 at the named shape is the record). NotBenchable-by-model: the deciding read is the wrap behavior of a 16-bit index over a routed domain — integer decision content the fixture reconstructs exactly; the corpus validator prices ns/iter + allocs, never correctness refusals. NO GOAT cells owed, asserted. P113: the fix is upstream's own landed decision (merged at the pin) — decision content, never an outbound-PR candidate. Source: ggml-org/llama.cpp @ b7eeced21d8310ff20ff920138e25fd64bfa070d #34505, MIT — ggml/src/ggml-opencl/kernels/moe_reorder_b.cl (the one-line width fix; the f16 variant's uint below it) + ggml/src/ggml-opencl/kernels/moe_sort_by_expert.cl (kernel_moe_scatter's `post_router[out_pos] = n * topK + k;` — the routed-domain producer) + ggml/src/ggml-opencl/ops/mul_mat_id.cpp (the map_ratio host math). T0 clone .raw/leads1213b/llama.cpp 2026-12-13, quotes byte-verified at the pin, clone removed at the landing commit. Quotes verbatim at the pin. Batch 504 / Plan 482 (the 12-13 staged-leads slice)."#.to_string(),
            ref_shape: r"// ref_shape: the routed-reorder kernel computes its source row in a
// NARROW local type — the routed domain outgrows it and every row past
// the ceiling wraps to a FOREIGN row (silent: no trap, plausible
// numbers downstream). The wrap arm models the truncating cast.
const U16_CEILING: u32 = u16::MAX as u32; // 65,535

/// the defect: `ushort activation_idx = router_idx / map_ratio;`
fn activation_idx_narrow(router_idx: u32, map_ratio: u32) -> u16 {
    (router_idx / map_ratio) as u16 // truncating cast = the silent wrap
}

/// the row the gather ACTUALLY reads when the wide value past the ceiling
fn gathered_row_narrow(router_idx: u32, map_ratio: u32) -> u32 {
    u32::from(activation_idx_narrow(router_idx, map_ratio))
}

#[test]
fn r2_ref_ushort_wraps_to_foreign_row() {
    // routed domain 1,048,576 slots (65,536 tokens x 16 experts),
    // activation rows 65,536: token row 65,535 names slot 1,048,560+.
    let router_idx: u32 = 65535 * 16; // the LAST token row's first slot
    assert_eq!(gathered_row_narrow(router_idx, 16), 65_535); // still fits
    // one slot further names token row 65,536 — PAST the activation rows:
    let past: u32 = 65_536 * 16;
    assert_eq!(65_536 * 16 / 16, 65_536); // wide: row 65,536 (out of range)
    assert_eq!(gathered_row_narrow(past, 16), 0); // narrow: wraps to row 0
}".to_string(),
            opt_pattern: r"// opt_pattern: the index width chosen from the ROUTED DOMAIN's
// cardinality — the derived index stays wide end to end and the gather
// reads the row the router named. The sibling variants agree.
const U16_CEILING: u32 = u16::MAX as u32;

/// the law as a decision function: the width covers the domain the
/// index ENUMERATES (here the activation rows the routed view spans),
/// never the per-call row count alone.
fn required_index_width(domain_rows: u32) -> u32 {
    if domain_rows > U16_CEILING {
        32
    } else {
        16
    }
}

fn activation_idx_wide(router_idx: u32, map_ratio: u32) -> u32 {
    router_idx / map_ratio // no narrowing cast: the domain decided the width
}

#[test]
fn r2_opt_wide_index_reads_named_row() {
    let past: u32 = 65_536 * 16;
    assert_eq!(activation_idx_wide(past, 16), 65_536); // the named row
}

#[test]
fn r2_opt_width_from_domain_not_row_count() {
    // the routed domain (tokens x experts) decides; a per-call row count
    // that fits today proves nothing about the domain.
    assert_eq!(required_index_width(65_536), 32); // 65,536 rows: wide
    assert_eq!(required_index_width(4_096), 16); // small batch: narrow fits
}".to_string(),
        },
        // ── C: the narrow consumer chain absorbed into the producer's
        // on-chip epilogue — segment-routed, admission-gated, round-trip-
        // free. ──
        // Source: ggml-org/llama.cpp @ 8612d68, MIT.
        KernelRule {
            rule_id: "narrow-consumer-chain-fuses-into-on-chip-producer-epilogue".to_string(),
            gpu_concept: r#"MECHANISM (the narrow-consumer chain absorbed into the producer's on-chip epilogue; category C — fusion): a producer kernel already staged in on-chip memory (VTCM tile buffers, a DMA-pipelined tile loop) writes its output to DRAM, and a downstream NARROW consumer chain — per-slice normalizations over head-dim slices of that output — reads it back: one DRAM writeback + one reload + one launch per consumer op, per forward pass. The law: when the consumer chain's arithmetic is narrow (per-slice normalize + scale, no cross-slice reduction beyond its own head dim) and the producer's epilogue still holds the tile on-chip, the chain fuses INTO the producer's epilogue — the epilogue applies the consumer arithmetic per SEGMENT and routes each segment's result to its own destination through the DMA pipeline — eliminating the writeback+reload round-trip entirely. THE SPECIMEN (ggml-org/llama.cpp @ 8612d6819788aa8a8e454b16a1f648e3e8b917fe #34506 "hexagon : fuse L2Norm into staged SSM_CONV epilogue pipeline", MIT) — the commit body verbatim: "Refactor token-major SSM_CONV to run in-place VTCM epilogue stages with segment-based output routing, and fuse downstream Q/K RMS_NORM+SCALE (L2Norm) ops directly into SSM_CONV to eliminate DDR round-trips and 48 ops per forward pass on Qwen3.5 / GDN models." The fusion pass `htp_fuse_ssm_conv_l2_norm` (htp-fusion.cpp) matches the Q and K RMS_NORM consumers INDEPENDENTLY of graph order — Q's view of conv_dst at view_offs == 0, K's at view_offs == q_end * es (head-dim slices of the conv output) — through `htp_ssm_conv_match_l2_view`, whose geometry gates are the sliced layout itself (`hd < 64 || hd > (int64_t) d_inner || (hd % 64) != 0 || (d_inner % (uint32_t) hd) != 0` → refuse; the strides the slice implies → refuse). THE ADMISSION (each gate is a correctness proof the fusion needs, every refusal a `continue`): the producer is token-major and not already L2-fused (`kp->flags & HTP_SSM_CONV_FLAG_TOKEN_MAJOR` set, L2 clear); conv_dst is not an OUTPUT (`conv_dst->flags & GGML_TENSOR_FLAG_OUTPUT` → refuse — the graph result escapes); each consumer is SINGLE-USE (`if (htp_graph_tensor_uses(graph, q_view) != 1 || htp_graph_tensor_uses(graph, k_view) != 1) { continue; }`); q_dst/k_dst disjoint from each other and from the producer's own inputs and outputs (`htp_tensors_overlap` walk); equal eps (`if (q_eps != k_eps) { continue; }`), zero scales default to 1 (`if (q_scale == 0.0f) { q_scale = 1.0f; }`); the fused-count cap holds (`nodes[p].fused.size() + add_fused > HTP_OP_MAX_FUSED → refuse`); AND THE GRAPH-LEVEL LAW — "// Graph-level check: every other user of conv_dst must be a view strictly in [k_end, d_inner)" — any OTHER user of the producer's output OUTSIDE the fused span (a raw read of conv_dst, a view outside the allowed range, an intervening node's input or output aliasing) refuses the fusion, because the epilogue no longer writes the raw bytes those readers expect: the elided-intermediate independence law at the producer-epilogue site (the fail-closed direction — a refusal keeps the unfused chain, correct and slower). The fused form: the kernel params gain `HTP_SSM_CONV_FLAG_L2_NORM` + `l2_rms_eps`/`l2_q_scale`/`l2_k_scale` (htp/ssm-conv.h), the epilogue runs `hvx_ssm_conv_l2norm128_*` over the 128-lane head slices while the tile is in VTCM, and the SEGMENT DESCRIPTOR TABLE routes each slice's tile to its own destination (`for (uint32_t sg = 0; sg < scctx->n_segs; ++sg) { const struct htp_ssm_conv_seg_desc * seg = &scctx->segs[sg]; ... const dma_addr_t d_base = seg->dst_data + ...; }`) — Q and K (different downstream tensors) fuse into ONE epilogue without merging their outputs; the two consumer nodes are erased from the op list. DECISION CONTENT: (a) the fusion is PRODUCER-EPILOGUE-side — the consumer chain's arithmetic is applied where the bytes are still on-chip; the reverse direction (folding the PRODUCER's arithmetic into the CONSUMER's read) is gpu_72's family — compose, never merge, one direction each; (b) the admission is the independence contract the fusion must prove — single-use per consumer, disjoint destinations, and the whole-graph V-range check over every other user (the same elided-intermediate independence gpu_190 owns for chain-fusion admission, re-instantiated at the producer-epilogue site, cited both directions); (c) segment-based output routing is what makes multi-consumer fusion possible on ONE producer — each head-dim segment keeps its own destination, so distinct downstream tensors fuse into one epilogue; (d) the round-trip elimination IS the staged epilogue's value — on a producer not staged on-chip the fusion buys nothing over the classic fusion families. CLASS SIGNATURE: a staged producer's epilogue gains the narrow consumer chain's arithmetic per segment; every consumer is a single-use slice view at a pinned offset; every other user of the producer's output is a view inside the fused span or the fusion refuses; the segment table routes each slice to its own destination. REGIME: hexagon/VTCM-class (and any DMA-pipelined on-chip-tile) producers whose downstream consumers are narrow per-slice normalizations over the output's own slices; decode-side recurrent/stateful blocks where per-token DRAM round-trips dominate. ANTI-REGIME: consumers needing cross-slice reductions beyond their own head dim (the epilogue's on-chip window holds one tile — a chain that reduces ACROSS segments needs the global view); consumers with a second use (single-use is the admission, not a tunable); producers NOT staged on-chip (no round-trip to eliminate); outputs flagged OUTPUT (the graph result escapes — refuse). KINSHIP (greps over src/domains/kernel_opt/corpus/ at authoring HEAD, 3+ vocabularies — 'epilogue.*fuse|fuse.*epilogue', 'VTCM|on.chip', 'round.trip|writeback|DDR', 'view.*range|single.use', every hit read): `producer-folds-single-consumer-family` (gpu_72) — the CONSUMER-side fold direction ("fold the producer's arithmetic INTO the consumer's read"), cited above, compose both directions; `splitk-reduce-consumed-in-place-by-consumer-kernel` (gpu_163) — the reduce kernel ELIMINATED by its single narrow consumer reading the chunk partials itself — the closest single-consumer elimination, distinct mechanism (a reduce absorbed into a consumer's READ vs a chain absorbed into a producer's WRITE path); `fusion-reused-intermediate-refusal` (gpu_190) — the elided-intermediate independence admission THIS rule's graph-level check re-instantiates at the producer-epilogue site (a use outside the fused range reads never-written raw bytes — the same silent-wrong class, cite both directions); `epilogue-must-be-workgroup-local` (gpu_03) owns the EPILOGUE's execution constraint (a fused epilogue must be workgroup-local) — compose (its constraint binds the epilogue this rule extends); `fused-conv-state-shift-dot-silu` (gpu_02) + `fuse-gate-up-gemv-activation` (gpu_01) own the classic two-kernel fusion families (norm+act+linear, launch-count eliminations) — not staged-epilogue absorptions. Grade B (the slice lead — a measured two-atom win, DRAM round-trips + 48 ops/forward on Qwen3.5/GDN at the pin, source-reported; the admission machinery is the transferable law). NotBenchable-by-platform: the win lives on Hexagon HTP (VTCM/DMA pipeline, no host in the validator); decision content verifiable by inspection — the admission gates are integer predicates (offsets, use counts, range membership, disjointness) and reconstruct at the fixture. NO GOAT cells owed, asserted (NotBenchable-by-platform, no GOAT cells). P113: upstream's own landed refactor (merged at the pin) — decision content, never an outbound-PR candidate (the commit's "Assisted-by: Gemini" credit disclosed — the corpus transcribes the landed decision either way). Source: ggml-org/llama.cpp @ 8612d6819788aa8a8e454b16a1f648e3e8b917fe #34506, MIT — ggml/src/ggml-hexagon/htp-fusion.cpp (htp_fuse_ssm_conv_l2_norm: the match/admission/gating body + htp_ssm_conv_match_l2_view + htp_ssm_conv_view_in_v_range + the graph-level check + the node surgery) + ggml/src/ggml-hexagon/htp/ssm-conv.h (HTP_SSM_CONV_FLAG_L2_NORM + the l2 params) + ggml/src/ggml-hexagon/htp/ssm-conv.c (the in-place VTCM epilogue stages + hvx_ssm_conv_l2norm128_* + the segment routing loop) + ggml/src/ggml-hexagon/htp-opnode.cpp (the "+l2norm" params annotation). T0 clone .raw/leads1213b/llama.cpp 2026-12-13, quotes byte-verified at the pin, clone removed at the landing commit. Quotes verbatim at the pin. Batch 504 / Plan 482 (the 12-13 staged-leads slice). RIDER (Batch 526, the sigmoid-gate-to-f16 face, CerebralCoding/refract @ 45411d91 (Apache-2.0), kernels/qwen38_gdn.metal section 15: `out_f16 = half(attn_out * sigmoid(gate))` -- the narrow-consumer fusion eliminating the FP32 write + cast pass on the W8A16 NAX prefill path: the attention output feeds exactly one consumer (the sigmoid gate), so the product folds into the producer's epilogue in f16 and the intermediate f32 buffer never lands. Count-neutral face, Batch 526 / Research 522 / Plan 522. RIDER (Batch 611, Plan 604 / Research 609, count-neutral — the CPU-SCALAR TWIN): vixhal-baraiya/microgpt-blood @ `4047c5838a7f32e91960b852d9f0c366e0990090` MIT, quotes at the pin — the SAME producer-epilogue absorption at scalar-CPU decode grain: the lm_head Strip-GEMV loop stores each y tile AND folds the running max in the same pass (`top0 = std.simd.f32x4.max(top0, y0)` riding the store loop, src/microgpt.blood L752-767), so the separate argmax/max pass over the logits is ELIMINATED — one store+reload pass gone; their own measured row: 'Find the largest logit while computing the logits | 445 → 437 cycles/token' (PERFORMANCE.md — provenance, never a bar). THE NO-PIN NOTE: max is ORDER-INSENSITIVE — no Issue-940 fold-order pin is owed (a sum variant of this absorption WOULD need one); the consumer (temperature/softmax sampling) reads only the max VALUE, not its reduction order. Same law as the host's staged-epilogue absorption, one tier down: the producer's loop body gains the narrow consumer's arithmetic where the bytes are still in registers."#.to_string(),
            ref_shape: r"// ref_shape: the staged producer writes its tile to DRAM; the narrow
// consumer chain (two per-slice norms over head-dim slices) launches
// separately and reads it back — the DRAM round-trips and the extra
// launches per forward the fusion deletes.
// (ForwardCensus + l2norm_scale borrow the ref arm through the pair glob —
// this arm redefines only the fusion decision: FusionVerdict,
// admit_fusion, forward_fused.)

#[derive(Default)]
struct ForwardCensus {
    dram_writebacks: u32,
    dram_reloads: u32,
    launches: u32,
}

fn forward_naive(conv_out: &mut [f32], q: &mut [f32], k: &mut [f32], c: &mut ForwardCensus) {
    // producer: SSM_CONV epilogue -> DRAM (the raw conv bytes land, then
    // two consumer launches each reload the slice they own).
    c.launches += 1;
    c.dram_writebacks += 1;
    let (q_view, k_view) = conv_out.split_at_mut(64);
    c.launches += 1;
    c.dram_reloads += 1;
    l2norm_scale(q_view, q, 1e-5, 1.0);
    c.launches += 1;
    c.dram_reloads += 1;
    l2norm_scale(k_view, k, 1e-5, 1.0);
}

fn l2norm_scale(src: &[f32], dst: &mut [f32], eps: f32, scale: f32) {
    let n = src.len() as f32;
    let mean_sq = src.iter().map(|x| x * x).sum::<f32>() / n;
    let inv = 1.0 / (mean_sq + eps).sqrt();
    for (d, s) in dst.iter_mut().zip(src.iter()) {
        *d = s * inv * scale;
    }
}

#[test]
fn r3_ref_roundtrips_paid_per_forward() {
    let mut c = ForwardCensus::default();
    let mut raw = vec![0.5f32; 128];
    let mut q = vec![0.0f32; 64];
    let mut k = vec![0.0f32; 64];
    forward_naive(&mut raw, &mut q, &mut k, &mut c);
    assert_eq!((c.dram_writebacks, c.dram_reloads, c.launches), (1, 2, 3));
}".to_string(),
            opt_pattern: r#"// opt_pattern: the chain fused into the producer's ON-CHIP epilogue —
// per-segment norm+scale applied while the tile is still on-chip, each
// segment routed to its own destination through the segment table; the
// admission gates (single-use, disjoint, V-range) refuse otherwise and
// the caller keeps the naive chain.

#[derive(Debug, PartialEq, Eq)]
enum FusionVerdict {
    Fused,
    Refused(&'static str),
}

/// the producer-epilogue admission, modeled from htp_fuse_ssm_conv_l2_norm:
/// single-use per consumer, disjoint destinations, and the graph-level
/// law — every OTHER user of the producer's output is a view strictly in
/// [k_end, d_inner) (the fused segments' raw bytes are never written).
fn admit_fusion(
    uses_q: usize,
    uses_k: usize,
    q_dst_disjoint_k: bool,
    conv_dst_is_output: bool,
    other_users_in_v_range: bool,
    q_eps: f32,
    k_eps: f32,
) -> FusionVerdict {
    if conv_dst_is_output {
        return FusionVerdict::Refused("graph result escapes");
    }
    if uses_q != 1 || uses_k != 1 {
        return FusionVerdict::Refused("consumer not single-use");
    }
    if !q_dst_disjoint_k {
        return FusionVerdict::Refused("destinations overlap");
    }
    if q_eps != k_eps {
        return FusionVerdict::Refused("eps mismatch");
    }
    if !other_users_in_v_range {
        return FusionVerdict::Refused("user outside the fused V-range");
    }
    FusionVerdict::Fused
}

fn forward_fused(
    tile: &mut [f32], // the on-chip tile: no DRAM writeback of raw bytes
    q: &mut [f32],
    k: &mut [f32],
    c: &mut ForwardCensus,
    admission: &FusionVerdict,
) {
    match admission {
        FusionVerdict::Fused => {
            c.launches += 1; // ONE launch, zero DRAM round-trips
            let (q_seg, k_seg) = tile.split_at_mut(64);
            l2norm_scale(q_seg, q, 1e-5, 1.0); // epilogue, on-chip
            l2norm_scale(k_seg, k, 1e-5, 1.0);
        }
        FusionVerdict::Refused(_) => {
            // fail-closed: the raw writeback + the separate consumers.
            c.launches += 1;
            c.dram_writebacks += 1;
        }
    }
}

#[test]
fn r3_opt_fused_kills_roundtrips() {
    let mut c = ForwardCensus::default();
    let mut tile = vec![0.5f32; 128];
    let mut q = vec![0.0f32; 64];
    let mut k = vec![0.0f32; 64];
    let v = admit_fusion(1, 1, true, false, true, 1e-5, 1e-5);
    forward_fused(&mut tile, &mut q, &mut k, &mut c, &v);
    assert_eq!(v, FusionVerdict::Fused);
    assert_eq!((c.dram_writebacks, c.dram_reloads, c.launches), (0, 0, 1));
    // the fused values equal the naive chain's (bit-identical arithmetic).
    let mut raw = vec![0.5f32; 128];
    let mut q2 = vec![0.0f32; 64];
    let mut k2 = vec![0.0f32; 64];
    let mut c2 = ForwardCensus::default();
    forward_naive(&mut raw, &mut q2, &mut k2, &mut c2);
    assert_eq!(q, q2);
    assert_eq!(k, k2);
}

#[test]
fn r3_opt_admission_refuses_by_name() {
    // a user outside the fused V-range reads never-written raw bytes.
    assert_eq!(
        admit_fusion(1, 1, true, false, false, 1e-5, 1e-5),
        FusionVerdict::Refused("user outside the fused V-range")
    );
    assert_eq!(
        admit_fusion(2, 1, true, false, true, 1e-5, 1e-5),
        FusionVerdict::Refused("consumer not single-use")
    );
    assert_eq!(
        admit_fusion(1, 1, true, true, true, 1e-5, 1e-5),
        FusionVerdict::Refused("graph result escapes")
    );
}"#.to_string(),
        },
    ]
}
