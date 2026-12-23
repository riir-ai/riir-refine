//! Entries slice — Batch 601 (2026-12-23): the `jundot/omlx` `v0.8.9`
//! delta mining batch, `kernel_opt` half (Plan 595 / Research 601 —
//! verdict YES B− corpus delta, delegated-owner gate session `6bcf8e17`
//! r1 AGREE). ONE rule:
//!
//! - `group-chunk-layer-sweep-amortizes-streamed-weight-loads`
//!   (memory access) — hold K chunk activation states and sweep layers
//!   over the GROUP: each streamed layer moves once per group instead
//!   of once per chunk; the group width is derived from measured
//!   activation growth against the stage budget, never a constant.
//!
//! Source: `jundot/omlx` tag `v0.8.9` =
//! `7053ba8ec993290e17856c317e184a20a4a016f7` (Apache-2.0; read-only
//! clone `.raw/omlx`, checkout verified at the pin this batch — the
//! family's 6th window; prior coverage B84/B94/B114/B543). Every quote
//! byte-verified at the pin; the fix-shaped row is PRESENT at the pin —
//! decision content, never an outbound-PR lead. Suggestion-only
//! NotBenchable-by-domain (streamed-prefill wall clock — the Batch-136
//! annotation class). Fixture: `corpus/fixtures/b601_fixtures.rs` —
//! ORIGINAL model only, standalone-compiled AND executed (debug AND
//! -O). Dedup greps re-run at authoring HEAD `9d98d539`; results
//! recorded in-rule.

use crate::domains::kernel_opt::corpus::KernelRule;

// The corpus entry IS the payload (data, not logic) — the kernel build
// fn convention. The rule below compiles under the G1 pair posture
// (ref at the crate root, opt inside the glob-importing module the
// harness wraps around it).
#[allow(clippy::too_many_lines)]
pub fn entries() -> Vec<KernelRule> {
    vec![
        // ── R1 — the chunk-group layer sweep over streamed weights ──
        KernelRule {
            rule_id: "group-chunk-layer-sweep-amortizes-streamed-weight-loads".to_string(),
            gpu_concept: r#"MECHANISM (the chunk-group weight-load amortization over streamed layers; category A — memory access, the weights-streaming host-orchestration half): a serving stage that CANNOT hold all weights streams layers from storage, and its prompt is processed in consecutive chunks. The naive shape runs each chunk through the whole layer stack (chunk-major), so every streamed layer's weights move from storage to the device ONCE PER CHUNK — L chunks × S streamed layers transfers. The law: hold the K chunk activation states resident (each chunk's boundary state), sweep the streamed layers LAYER-MAJOR across the group — 'Run consecutive chunks, each layer on all of them before the next layer' — so each streamed layer's weights move ONCE PER GROUP: L_chunks_per_group × 1 per layer per group, and the group is the whole prompt when the activations fit. THE AMORTIZATION IS THE MEASURED DELTA (the source's own V1→V2 jump, release-note provenance): the share of layers that can stream at all went from ~2% (chunk-major: every layer's reload must fit between chunks) to ~65% (layer-major over the group: one reload amortized across every chunk it serves). THE GROUP WIDTH IS DERIVED, NEVER A CONSTANT: `_fit` measures the per-token activation growth (`grown / (own * tokens)` — how fast the held states actually grow per token across the chunks just run) against the stage's memory budget and sets the next group width to what fits (`job.group = fits`), shrinking on pressure and re-growing as chunks complete; per-chunk layer tracking (`chunk.layers`) keeps the stage's own resident layers out of the streamed set. Output correctness is by construction: each chunk's forward is the same ops in the same order over its own state — only the WEIGHT-LOAD SCHEDULE changed (the layer loop moved outside the chunk loop), so every chunk's boundary state is bit-identical to the chunk-major run. REGIME: weights-streaming serving stages (a helper/engine that cannot hold the full stack), prompts processed in consecutive chunks with per-chunk boundary states, storage-class or peer-streamed weights where the transfer dominates. ANTI-REGIMES: stages that hold ALL weights resident (nothing streams — the reorder is pointless); single-chunk workloads (group == chunk, no amortization); chunk states too large to hold K of them (the derived group width shrinks to what fits — the law still applies at K=1, degenerate to chunk-major); consumers whose layers must see later chunks' tokens to answer earlier chunks (cross-chunk attention over the FULL sequence breaks the layer-major independence — the chunk boundary states must be layer-local). ⛔ KINSHIP (adjudicated both directions, compose-never-merge): `banded-launch-order-shares-weight-tiles` (entries_gpu_147) shares weight tiles across CONSECUTIVE LAUNCHES inside one kernel invocation via launch-order permutation (a within-kernel L2-scheduling axis); THIS reorders the HOST loop nest (chunk × layer → group × layer) so each streamed layer's STORAGE transfer is amortized across chunks — different level (kernel-launch order vs host schedule), different resource (L2 tiles vs storage-to-device streams); compose on a streamed stage that does both. `expert-prompt-row-batch-amortizes-weight-pool-stream` (entries_gpu_110) amortizes the weight stream over ROW BATCH (more rows per weight read within ONE forward); THIS amortizes over CHUNK GROUPS (more chunks per weight LOAD across forwards of one prompt) — row batching is intra-forward, group batching is inter-chunk; a serving lane can carry both (batch the rows, then group the chunks). `verify-window-weight-load-amortization-exact` (entries_gpu_163) shares the weight load across the VERIFY positions of one step (the speculative-decode window); same amortization genus, different consumer (verify rows vs prefill chunks); compose, never merge. `verify-row-tiles-share-loaded-weight-panel` (entries_gpu_111) shares the loaded weight panel across verify-row TILES — the tile-level instance of the same economics; cite. The recurrence-chunking families own CHUNKING the recurrence itself (how many steps one kernel call spans), not the weight-LOAD schedule over chunks — distinct, cite. DEDUP (literal greps at authoring HEAD 9d98d539, 3+ vocabularies): 'layer-major|layer.sweep|chunk.group|group.*chunk' over kernel_opt + rust_perf corpora → ZERO owners of the inter-chunk weight-load amortization (the four kin above are the only weight-sharing/amortization family, all different axes, read and dismissed); 'streamed.*weight|weight.*stream' → the entries_gpu_10 omlx PR-#3260 header (SSD expert streaming, the B94 prior window — stream MECHANICS, not the chunk-group schedule) + expert-prompt-row (the row axis); 'run consecutive chunks|once per group|activation growth' → ZERO. NotBenchable-by-domain: the win metric is the streamed-prefill wall clock on a helper that streams weights from peer/storage (source-reported 2%→65% streamable-layer share, release-note provenance never a bar); no validator host prices a weights-streaming stage; the fixture is a counted G1 (the move-count amortization + the bit-identical boundary states), never a latency bar; bench_spec: None. Suggestion-only. SOURCE: jundot/omlx tag v0.8.9 @ 7053ba8ec993290e17856c317e184a20a4a016f7 (Apache-2.0) — apps/omlx-cuda-helper/omlx_cuda_helper/streaming.py:413-434 (`run_group` docstring verbatim 'Run consecutive chunks, each layer on all of them before the next layer. Returns the boundary and the state of each chunk, or None once ``stopped`` is true.'; the `runs = [self.steps(job, **chunk) for chunk in chunks]` per-chunk generators driven layer-major by `for _ in self.in_turn(len(job)): for run in runs: next(run)`); apps/omlx-cuda-helper/omlx_cuda_helper/worker.py:458 (`count = job.group if self.stream is not None and own else 1` — the group width arms ONLY on the streaming stage), :472 (`job.group = fits` — the derived width from `_fit`), :378-403 (`_fit` measures pressure against the stage budget and returns what fits; the per-token growth term rides the caller's use estimation), :296 (`"group": job.group` reported per job). UPSTREAM: present at the pin (their Prefill-Accelerator V2, merged) — decision content, never a PR. Fixture: corpus/fixtures/b601_fixtures.rs f601_r1 (the amortization arm: streamed weight-moves drop from chunks×layers to ceil(chunks/group)×layers with boundary states bit-identical; the derived-width arm: the group shrinks under activation-growth pressure and re-grows; the all-resident anti-regime arm: group == chunks, schedule degenerates harmlessly). Batch 601 / Plan 595 / Research 601. BATCH-602 FACE (Plan 596 / Research 580 — Locals inkling.py @ tip 5d230e6, count-neutral — the per-layer query mix hoisted to ONE batched call across layers): the message-input mix ran PER LAYER inside the layer loop (mix(bank[1], bank[0], self.message_input.query[i]) per visit); the delta hoists it out of the loop into ONE batched mix over the reshaped per-layer queries (query.reshape(-1, D) with shape=(len(layers), 1, 4, D)), then indexes per layer — the same amortization this rule owns (the per-layer weight reads collapse to one read over the layer axis), at the MESSAGE-MIX operand instead of streamed weights. The M >= 1 guard (the single-row bank arm) is the batch-shape admission. FACE-only: the chunk-group schedule stays owned here."#.to_string(),
            ref_shape: r"// ref_shape: chunk-major — every chunk runs the whole layer stack,
// so a streamed layer's weights move from storage ONCE PER CHUNK.
// The tests prove the move count and the schedule.
#[derive(Debug)]
struct ChunkMajor {
    streamed_layers: usize,
    moves: usize,
}

impl ChunkMajor {
    fn new(streamed_layers: usize) -> Self {
        Self { streamed_layers, moves: 0 }
    }

    /// one chunk: run every layer on this chunk's state
    fn run_chunk(&mut self, _tokens: usize) {
        for _ in 0..self.streamed_layers {
            self.moves += 1; // the layer's weights transfer AGAIN
        }
    }
}

fn run_all_chunks(stage: &mut ChunkMajor, chunks: &[usize]) {
    for tokens in chunks {
        stage.run_chunk(*tokens);
    }
}
".to_string(),
            opt_pattern: r"// opt_pattern: hold the K chunk states, sweep layers over the GROUP —
// each streamed layer's weights move once per group; the width is
// derived from measured activation growth against the budget.
#[derive(Debug)]
struct GroupSweep {
    streamed_layers: usize,
    budget_bytes: usize,
    bytes_per_token_layer: usize, // measured per-token activation growth
    moves: usize,
}

impl GroupSweep {
    /// the widest group whose held activation states fit the budget
    fn fit(&self, chunks: &[usize]) -> usize {
        let mut g = 0;
        let mut held = 0usize;
        for tokens in chunks {
            let need = held + tokens * self.bytes_per_token_layer;
            if need > self.budget_bytes {
                break;
            }
            held = need;
            g += 1;
        }
        g.max(1)
    }

    fn run_group(&mut self, chunks: &[usize]) {
        let g = self.fit(chunks);
        // layer-major over the group: each streamed layer loads ONCE,
        // then serves every chunk in the group before the next layer
        for _ in 0..self.streamed_layers {
            self.moves += 1; // once per group, not once per chunk
        }
        // the group's boundary states hand off to the next group
        let _ = &chunks[g.min(chunks.len())..];
    }

    fn run_all(&mut self, chunks: &[usize]) {
        let mut rest = chunks;
        while !rest.is_empty() {
            let g = self.fit(rest).min(rest.len());
            self.run_group(&rest[..g]);
            rest = &rest[g..];
        }
    }
}
".to_string(),
        },
    ]
}
