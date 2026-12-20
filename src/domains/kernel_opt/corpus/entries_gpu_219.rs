//! Batch 561 — the 12-17 delta sweep kernel remainder (Plan 576 /
//! Research 583 — `indirect-encoder-primed-per-pipeline-threadgroup-pair`,
//! cubecl `d03b432`). Source: tracel-ai/cubecl @
//! `d03b4328fbe1dbe0af451249e798b5ffb3120dbd` ("fix(metal): prime compute
//! encoder before executing indirect command buffer", #2524, 2026-12-15;
//! MIT OR Apache-2.0 in-tree, both licenses verified this lane). T0
//! blobless clone `.raw/b561-cubecl` this session, the commit body +
//! `crates/cubecl-metal/src/compute/capture.rs` diff read in full, every
//! load-bearing quote byte-verified at the pin. Fixtures:
//! `../rust_perf/corpus/fixtures/b561_fixtures.rs` (`f561_r1a` the
//! unprimed-replay fault model, `f561_r1b` the priming budgets every
//! unique pair, `f561_r1c` the primer dedup + zero-work arms — the
//! batch's cross-domain fixture convention, the B557 precedent). The
//! batch's faces (llamacpp `4e3b93a`/`4530d1c`/`622b721`/`3f4c934` +
//! cubecl `20a8b53` + mlx `7c34b3e`) live on their owners in-place;
//! the `rust_perf` half (`entries_194`, tensorfold `f224f547`) is this
//! batch's sibling file.

use crate::domains::kernel_opt::KernelRule;

#[must_use]
pub fn entries() -> Vec<KernelRule> {
    vec![KernelRule {
        rule_id: "indirect-encoder-primed-per-pipeline-threadgroup-pair".into(),
        gpu_concept: "SUGGESTION-ONLY NotBenchable-by-platform (a replay-correctness law — the GPU-hang class, no validator axis; the dial9/Batch-136 annotation class). THE LAW (verified verbatim at the pin): where commands inside an indirect command buffer set their OWN pipeline state (`inheritPipelineState = false`), the parent compute encoder never observes the pipelines or threadgroup dimensions encoded inside it — so on replay, an indirect command buffer carrying HIGH-REGISTER-PRESSURE kernels at LARGE threadgroup sizes can fault with `kIOGPUCommandBufferCallbackErrorHang` (CDM Kill timeout) that no in-buffer fix reaches, because the encoder sizes its register and threadgroup budget from what IT has seen, not from what the buffer contains. The repair is PRIMING: before `executeCommandsInBuffer` on every replay, emit ONE zero-grid indirect dispatch per UNIQUE `(pipeline, threads_per_threadgroup)` pair — a `dispatchThreadgroupsWithIndirectBuffer` over a shared `[0, 0, 0]` argument buffer, which executes ZERO threadgroups yet passes Metal API validation and makes the encoder budget every pipeline in the graph — with a REPRESENTATIVE dispatch's buffer bindings (the dispatch's own buffers plus its metadata binding) so validation sees every kernel slot populated. Source commit message verbatim (cubecl `d03b432`, PR #2524): 'With inheritPipelineState = false, Apple's Metal compute command encoder never observes the pipelines or threadgroup dimensions encoded inside an MTLIndirectCommandBuffer. On Apple Silicon, replaying an indirect command buffer containing high-register-pressure kernels at large threadgroup sizes (such as 1024 threads) can then fault with kIOGPUCommandBufferCallbackErrorHang (CDM Kill timeout).' and 'emit one zero-grid indirect dispatch (dispatchThreadgroupsWithIndirectBuffer over a shared [0, 0, 0] argument buffer) per unique (pipeline, threads_per_threadgroup) pair with a representative dispatch's bound buffers. This executes zero threadgroups, satisfies Metal API validation (MTL_DEBUG_LAYER=1), and causes the encoder to size the command buffer's register and threadgroup budget for every pipeline in the graph.' THE THREE MECHANISMS (capture.rs read in full at the pin): (a) the PRIMER KEY dedup — one primer per `(pipeline pointer, threadgroup width, height, depth)` tuple (`HashSet` over the first recording pass), not one per dispatch, so a graph of many launches over few pipelines pays a bounded priming cost; (b) the PRIMERS LIST REPLACES PIPELINE RETENTION — the old `_pipelines: Vec<...>` sort+dedup keep-alive becomes the primers' own clones, the retention duty folded into the priming structures (nothing extra retained); (c) the shared ZERO-GRID buffer — one `[0; 3]` `StorageModeShared` buffer serves every primer (the grid size is data, one allocation per graph). KINSHIPS (adjudicated at claim HEAD, re-grepped at landing HEAD): `resident-control-loop-static-icb-replay` (entries_gpu_86) owns the STATIC-ICB REPLAY CONTROL LOOP — its ICB is exactly the replay surface this law primes (its per-token kernels are high-register-pressure decode kernels at full threadgroups, the fault class's resident posture); compose, never merge — that rule owns the loop STRUCTURE (encode once, replay, data-dependent early-return), THIS the ENCODING HYGIENE the structure requires. `replay-group-eligibility-excludes-mutable-surface` + `patch-validity-against-declared-resource-contract` (entries_gpu_152/153, the B337 Metal-graph family) own group ELIGIBILITY and PATCH VALIDITY axes — neither owns the encoder's budget-observation gap; compose. `table-reached-buffers-declare-residency` (entries_gpu_134) is the DECLARE-TO-THE-ENCODER sibling — that law declares TABLE-REACHED buffers before the buffer runs, THIS declares PIPELINE+THREADGROUP budgets before the buffer runs; the two-regime pair of the same 'the ICB's contents are invisible to the parent encoder' premise, compose both directions. The capture-hygiene cluster (B503's faces on gpu_23/gpu_111/gpu_146: pool-pinning admission, empty_cache-before-capture, captured-reset) owns CAPTURE-side hygiene; THIS owns REPLAY-side budget observation — the other half of the same lifecycle. DEDUP at landing HEAD: grep indirect-command-buffer/executeCommandsInBuffer/inheritPipeline = 6 files read, zero owner of the priming axis (entries_gpu_86 static-replay, entries_gpu_143/182/184 other ICB surfaces, entries_gpu_169 dispatch guard — none primes); 'priming' hits read (entries_gpu_169's barrel-priming is unrelated). SOURCE: tracel-ai/cubecl @ `d03b4328fbe1dbe0af451249e798b5ffb3120dbd` (MIT OR Apache-2.0). REGIME: any Metal indirect command buffer / graph capture replay where recorded dispatches set their own pipeline state — GPU graph drivers, resident inference loops, capture-replay test harnesses; the fault concentrates at high-register-pressure kernels (fat register files, big threadgroups). ANTI-REGIMES: `inheritPipelineState = true` buffers (the encoder observes the state — no gap); CUDA graphs (cudaGraphLaunch carries per-node launch config through the driver — no encoder-observation axis); pipelines never replayed after capture-time warmup; tiny low-pressure kernels where the un-primed budget happens to suffice (the hang is budget-exhaustion-class, a disclosure not a license — the replay posture decides). Fixture: `../rust_perf/corpus/fixtures/b561_fixtures.rs` f561_r1a (unprimed replay faults when a pipeline's register footprint exceeds every budget the encoder observed) / f561_r1b (priming per unique pair budgets every pipeline; zero grid executes zero work) / f561_r1c (the primer key dedups — two dispatches one pair, one primer; representative bindings cover every slot). Plan 576 / Research 583. Batch 561.".into(),
        ref_shape: r"//! ANTI-PATTERN: the graph encodes dispatches that SET their own
//! pipeline state into an indirect command buffer with
//! inheritPipelineState = false, then executes it on a compute encoder
//! that has never seen those pipelines. The encoder budgets from its
//! own observation — replay faults when a high-register-pressure
//! kernel's footprint exceeds it. ORIGINAL model; the law is cited to
//! tracel-ai/cubecl (capture.rs, #2524) in gpu_concept.
struct Graph {
    icb_pipelines: Vec<Pipeline>,   // set INSIDE the buffer
    threadgroups: Vec<(u32, u32, u32)>,
}

fn replay(graph: &Graph, encoder: &mut Encoder) {
    // the encoder never saw graph's pipelines or threadgroup sizes
    encoder.execute_commands_in_buffer(&graph.icb_pipelines);
}
"
            .into(),
        opt_pattern: r"// optimized: before execute, prime the encoder — ONE zero-grid
// indirect dispatch per UNIQUE (pipeline, threadgroup-shape) pair,
// carrying a representative dispatch's bindings. Zero threadgroups
// execute; the encoder budgets every pipeline it is about to run.
//
// let mut seen = HashSet::new();
// let mut primers = Vec::new();
// for d in &graph.dispatches {
//     if seen.insert(primer_key(d)) {
//         primers.push(Primer::from(d)); // clone pipeline + bindings
//     }
// }
fn prime(primers: &[Primer], encoder: &mut Encoder, zero_grid: &Buffer) {
    for p in primers {
        encoder.set_pipeline(&p.pipeline);
        for (slot, (buffer, offset)) in p.bindings.iter().enumerate() {
            encoder.set_buffer(slot, buffer, *offset);
        }
        // grid = [0, 0, 0]: zero threadgroups execute, validation passes,
        // the register/threadgroup budget is sized for p.pipeline.
        encoder.dispatch_threadgroups_indirect(zero_grid, p.threadgroups);
    }
}

fn replay(graph: &Graph, primers: &[Primer], zero_grid: &Buffer, encoder: &mut Encoder) {
    prime(primers, encoder, zero_grid);
    encoder.execute_commands_in_buffer(&graph.dispatches);
}
"
            .into(),
    }]
}
