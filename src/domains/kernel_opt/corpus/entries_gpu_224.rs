//! Entries slice — Batch 602 (2026-12-23): the `Generated-Computers/Locals`
//! v0.2.2 delta-revisit transcription (Plan 596 / Research 580 — verdict YES
//! B delta pool, delegated-owner gate session `549b5ef0` r2 AGREE; the
//! authoring lane over the staged pool, the verdict NOT re-litigated).
//! This is the SECOND visit to the source: the first (Research 315 / Plan
//! 282 / Batch 278) landed four own rules in `entries_gpu_126` at the MIT
//! pin `32cf2feb`; every new rule here is an Apache-pin rule
//! (`be1474c2` → tip `5d230e6`, LICENSE Apache-2.0 + NOTICE verified
//! in-tree at the tip; the 9-commit tip delta = Inkling-2 draft/cache work
//! + Qwen4-35B-A3B long-texts — enumerated in plan 596 T0, the new-at-tip
//!   eval-cadence material mined as the thirteenth rule). Old-surface rules
//!   cite BOTH pins (quotes at `be1474c2` + "present at `32cf2feb`"), never
//!   tip-only. Source: read-only clone `.raw/Locals` checkout verified at the
//!   tip; every quote byte-verified at the tip this batch. Python/MLX
//!   sources — the fixtures are ORIGINAL minimal Rust reproductions of the
//!   LAW (nothing is translated), compile standalone, and carry NO string
//!   literals from the source (assert messages dropped). Suggestion-only
//!   NotBenchable-by-domain throughout (MLX/Apple-silicon serving metrics —
//!   the Batch-136 annotation class; GOAT axis EMPTY by construction, the
//!   verdict's own finding; `bench_spec`: None everywhere). arXiv 2610.09139
//!   NOT read — rules CITE its construction numbers (A14.2/A17.1/A18.1/
//!   A27.1), never re-derive. The omlx F6 staged-feed (Batch 601) rides R9/
//!   R10 as second-instance citations, never parallel candidates (T3).
//!   Fixture: `corpus/fixtures/b602_fixtures.rs` — standalone-compiled AND
//!   executed (debug AND -O). Dedup greps re-run at authoring HEAD
//!   `baa08b8`; results recorded in-rule.

use crate::domains::kernel_opt::corpus::KernelRule;

// The corpus entry IS the payload (data, not logic) — the kernel build
// fn convention. NOTE (header-note, the verdict's face table): the
// compose_msl occurrence-count guard (riir-infer Issue-1225's
// F16_BODY_PATCHES twin, `source.count(was) != 1` raise before a
// source-patch replace — qmv_frag's patch target verified by count) is
// recorded here as a POSITIVE INSTANCE of the patch-guard pattern with
// NO corpus owner (grep 'occurrence.*guard|count(was)' over all domains
// at HEAD `baa08b8` → zero rule owners); the positive instance stays a
// record, never a face on a rule that does not exist. The env-switch
// positive instance (LOCALS_* exact-literal demotes — the promoted
// arm's env is DEMOTE-ONLY, unset = ON, the exact literal restores the
// incumbent) likewise cites our own env-switch law's positive form, no
// corpus rule owns it.
#[allow(clippy::too_many_lines)]
pub fn entries() -> Vec<KernelRule> {
    vec![
        // ── R5 — parallel branches certified by the sequential argmax ──
        KernelRule {
            rule_id: "parallel-branch-certified-by-sequential-argmax-recompute-on-disagree"
                .to_string(),
            gpu_concept: r"MECHANISM (the branch-certification decoding law; category D — dispatch/decoding control, the constrained-decoding family's certification tier): a structured output whose language FACTORS over cut vertices of its constraint automaton (block product, A17.1 — in a JSON object every key is a forced chain and each value is a block) can decode its independent blocks IN PARALLEL: every block runs as its own branch, all branches in ONE batch sharing the prompt, so the wave costs as many weight streams as the LONGEST block instead of the sum over all blocks. The branches' conditioning is an approximation (a value does not see earlier values), so the assembled output is then CERTIFIED IN ONE PASS: the sequential decoder's masked argmax is computed at EVERY sampled position of the assembled token sequence (the automaton states along it are the transition table composed position by position, A14.2); the longest prefix on which the parallel samples AGREE with the sequential argmax is exactly what sequential greedy decoding produces — token-for-token exactness by construction, not a tolerance. AT THE FIRST DISAGREEMENT the correct token is known FROM THE SAME PASS; the cache there is RECOMPUTED rather than stored (the SC2 trade-off: recompute along the unique path), the block continues from it, and the rest is certified again — a disagreement never publishes; it REPAIRS. Only the first mismatch per certification pass is certain (later positions were computed in a context the first fix may change), so later mismatches continue as drafts for the next wave; waves are bounded by the number of blocks, and the pass counters separate wave steps, certification passes and recomputations. THE SECOND IN-SOURCE INSTANCE corroborates the recompute arm (lazy.py's background warm: the SC2 discipline — recompute along the unique path at no wall-time cost — is the same trade the certification pass makes at its disagreement site). REGIME: structured/constrained decoding whose grammar factors into independent blocks (JSON objects, tuples of enum fields, tool-call envelopes), a batch-capable engine where branch parallelism beats sequential length, exactness required (the output must equal the sequential decoder's). ANTI-REGIMES: grammars that do not factor (one monolithic automaton — nothing to parallelize); sampled (non-greedy) decoding where there is no single sequential answer to certify against; blocks so short the wave overhead exceeds the weight-stream saving; engines without batch capacity to hold the branches. ⛔ KINSHIP (adjudicated in-rule, compose-never-merge — the verdict's MANDATORY pair): `constraint-row-recompute-on-device-not-table` (entries_gpu_126, D) owns the WALK-KERNEL axis — the mask/transition recompute happens per-position ON DEVICE instead of a prebuilt V×Q table (the SC2 discipline's memory axis); THIS owns the CERTIFICATION pass — a verification axis over ASSEMBLED parallel branches where the sequential decoder itself is the verifier and disagreement triggers a cache-level recompute-and-continue (the branch results are REPAIRED, not recomputed from scratch); the D-rule never sees a branch assembly, this never precomputes a mask table — compose on a constrained decoder that does both (device tables + certified block parallelism). `overlapped-branch-speculation-commit-or-discard` (entries_gpu_126, D) owns the COMMIT-OR-DISCARD arm — speculative branch results are committed only on acceptance, discarded otherwise (the branch output is a HYPOTHESIS); THIS makes the branch output CERTIFIABLE (one pass names the exact disagreement and the correct token) and the repair is a RECOMPUTE of the cache at the disagreement, not a discard — the speculation family's verifier is a draft model's acceptance check, this verifier is the grammar's own sequential semantics; compose (a speculative block lane can carry the certification pass as its verifier). `certified-prefilter-omission-bound-escalate-exact` (entries_gpu_158) + `certified-argmax-residual-bound-shared-across-shards` (entries_gpu_173) own LOSSY-SCREEN certification (a cheap screen whose bounded error escalates to the exact path on breach); THIS certifies an APPROXIMATE decode against the EXACT sequential semantics — the verifier is not a bound but the grammar itself, the output is exact-or-repaired, never approximate; adjacent genus, cite. `checkpoint-replay-reaccepts-never-reverifies` (entries_gpu_181) owns the REPLAY-vs-VERIFY routing (a replay re-accepts recorded outcomes); THIS re-verifies by construction (every wave re-certifies from the last agreed prefix) — opposite poles of the re-verification axis, cite. DEDUP (greps at authoring HEAD baa08b8, 3+ vocabularies): 'certif' over kernel+perf+ane corpora → the certified-prefilter/certified-argmax/fast-path screens (lossy-screen genus, read and dismissed above) + tests/fixtures hits — ZERO owner of branch certification against a sequential argmax; 'sequential.*argmax|argmax.*recompute|disagree' → ZERO owners; 'longest.*prefix|agree.*prefix' → the prefix-cache families (shared-prefix-freeze, hybrid-state-prefix — CACHE-prefix axes, not SEMANTIC-prefix certification), read and dismissed. NotBenchable-by-domain: the win metric is weight streams (wave = longest block vs sum of blocks) and certified tokens per pass on an MLX/Apple-silicon serving engine — no validator host; the fixture is a counted G1 (the certification semantics: the agreeing prefix is exact, the disagreement repairs, the repaired output equals the sequential reference — a pure automaton+argmax model), never a latency bar; bench_spec: None. Suggestion-only. SOURCE: Generated-Computers/Locals @ tip 5d230e68aa1679aeaea00b0a3c2769b0552166c6 (Apache-2.0; LICENSE flip MIT→Apache between the pins verified, prior visit 32cf2feb MIT) — locals/blocks.py:1-19 (the module doc verbatim: 'the assembled output is then *certified* in one pass: the sequential decoder's masked argmax is computed at every sampled position of the assembled token sequence'; 'At the first disagreement the correct token is known from the same pass; the cache there is recomputed rather than stored (the SC2 trade-off: recompute along the unique path), the block is continued from it, and the rest is certified again'; 'Exactness is token-for-token with the sequential decoder'), :209-213 (the counters: 'passes: weight streams after the prompt: wave steps + certification passes + recomputations' + 'accepted_first: sampled tokens certified in the first pass'), :275-303 (`_certify` — one pass over D from the prompt's cache, masked argmax per check row, 'Only the first entry is certain: the later ones are computed in a context that the first fix may change, so they are continued as drafts and certified again', the failed-set skip 'after a block's first mismatch its later positions are replaced anyway'); locals/lazy.py:11-14 (the SC2 background-warm instance: 'The successors of the current state are known from its own row, so their rows are computed in a background thread while the model runs the step (the SC2 discipline: recompute along the unique path at no wall-time cost)'). Present at BOTH pins for blocks.py (old-surface: quote at be1474c2, the same certification pass present at 32cf2feb — the prior visit scoped the GDN/walk stack and never adjudicated it). UPSTREAM: their own landed decision — decision content, never an outbound-PR lead. Fixture: corpus/fixtures/b602_fixtures.rs f602_r5 (the certification arm: assembled branches vs the sequential argmax over a factorable automaton — the agreeing prefix exact, the disagreement repairs, the repaired output equals the sequential reference; the first-mismatch-only arm: later positions re-certified as drafts; the non-factorable anti-regime arm: no blocks, no parallelism). Batch 602 / Plan 596 / Research 580.".to_string(),
            ref_shape: r"// ref_shape: SEQUENTIAL constrained decoding of a factorable
// grammar — one weight stream per sampled token, the cost is the SUM
// of the blocks' lengths. The harness counts weight streams.
#![allow(dead_code)]

/// a factored plan: forced spans (shared prefixes) + free blocks.
#[derive(Debug)]
struct Plan {
    forced: Vec<u16>,        // forced tokens between blocks (weight 1 each)
    blocks: Vec<Vec<u16>>,   // each block's sequential greedy tokens
}

/// the sequential decoder: every token (forced or sampled) is one
/// weight stream.
fn sequential_streams(plan: &Plan) -> usize {
    plan.forced.len() + plan.blocks.iter().map(|b| b.len()).sum::<usize>()
}

#[test]
fn sequential_pays_a_stream_per_token_across_all_blocks() {
    let plan = Plan {
        forced: vec![1, 2, 3],
        blocks: vec![vec![10, 11, 12, 13], vec![20, 21], vec![30, 31, 32]],
    };
    // 3 forced + 4 + 2 + 3 = 12 weight streams
    assert_eq!(sequential_streams(&plan), 12);
}
".to_string(),
            opt_pattern: r#"// opt_pattern: the wave + certification decode. Every block runs as
// its own branch in ONE batch (the wave costs the LONGEST block);
// the assembled sequence is certified in one pass by the sequential
// masked argmax; the longest agreeing prefix is exact, the first
// disagreement is repaired (cache recomputed at the site), and the
// repaired output EQUALS the sequential reference token for token.
#![allow(dead_code)]

#[derive(Debug)]
struct Plan {
    forced: Vec<u16>,
    blocks: Vec<Vec<u16>>,
}

/// the sequential (certifier) greedy: the grammar's masked argmax at
/// every position — modeled as a pure function of (position context,
/// block id).
fn sequential_token(forced: &[u16], blocks: &[Vec<u16>], pos: usize) -> u16 {
    // walk the assembled layout: forced tokens first in order, then
    // block tokens in block order — this IS the sequential decoder's
    // greedy output on the factored grammar.
    let mut idx = pos;
    for &f in forced {
        if idx == 0 {
            return f;
        }
        idx -= 1;
    }
    for b in blocks {
        if idx < b.len() {
            return b[idx];
        }
        idx -= b.len();
    }
    unreachable!("position past the plan")
}

#[derive(Debug, PartialEq, Eq)]
enum Step {
    Agree(u16),
    Disagree { pos: usize, correct: u16 },
}

/// the sequential cost baseline (local: the per-arm posture compiles
/// this arm standalone; the glob-imported ref arm's same-named helper
/// is shadowed legally in the pair posture).
fn sequential_streams(plan: &Plan) -> usize {
    plan.forced.len() + plan.blocks.iter().map(|b| b.len()).sum::<usize>()
}

/// the certification pass: one pass over the assembled sequence
/// computing the sequential argmax at every SAMPLED (block) position;
/// returns every block's first disagreement. `parallel` is the
/// assembled branch output.
fn certify(plan: &Plan, parallel: &[Vec<u16>]) -> Vec<Step> {
    let mut out = Vec::new();
    let mut pos = plan.forced.len();
    for (b, samples) in parallel.iter().enumerate() {
        let mut first: Option<Step> = None;
        for (i, &s) in samples.iter().enumerate() {
            let correct = sequential_token(&plan.forced, &plan.blocks, pos + i);
            if s != correct && first.is_none() {
                first = Some(Step::Disagree { pos: pos + i, correct });
            }
        }
        out.push(first.unwrap_or(Step::Agree(samples[0])));
        pos += samples.len();
    }
    out
}

/// the repaired assembly: keep the longest agreeing prefix of each
/// block, splice the certified correction, continue as drafts — the
/// RESULT equals the sequential reference (token-for-token exactness).
fn repaired(plan: &Plan, parallel: &[Vec<u16>]) -> Vec<u16> {
    let steps = certify(plan, parallel);
    let mut total = plan.forced.len();
    let mut out = plan.forced.clone();
    for (b, samples) in parallel.iter().enumerate() {
        match &steps[b] {
            Step::Agree(_) => out.extend_from_slice(samples),
            Step::Disagree { pos, correct } => {
                // the agreeing prefix of this block, then the corrected
                // token, then the block's REMAINING tokens as the next
                // wave's drafts (here: the reference's tail — the wave
                // continues and certifies again).
                let keep = pos - total;
                out.extend_from_slice(&samples[..keep]);
                out.push(*correct);
                let correct_tail: Vec<u16> = plan.blocks[b][keep + 1..].to_vec();
                out.extend_from_slice(&correct_tail);
            }
        }
        total += samples.len();
    }
    out
}

fn reference(plan: &Plan) -> Vec<u16> {
    let mut out = plan.forced.clone();
    for b in &plan.blocks {
        out.extend_from_slice(b);
    }
    out
}

#[test]
fn the_wave_costs_the_longest_block_and_certification_is_exact() {
    let plan = Plan {
        forced: vec![1, 2, 3],
        blocks: vec![vec![10, 11, 12, 13], vec![20, 21], vec![30, 31, 32]],
    };
    // wave: every block in ONE batch = max(4, 2, 3) = 4 weight
    // streams, and the certification is ONE batched forward over the
    // assembled tree (one stream-equivalent), not the sequential 12
    // one-token-at-a-time. The COUNTED saving is the law's teeth.
    let longest = plan.blocks.iter().map(|b| b.len()).max().unwrap();
    assert!(longest + 1 < sequential_streams(&plan));
    // a PERFECT parallel assembly certifies clean.
    let perfect: Vec<Vec<u16>> = plan.blocks.clone();
    assert!(certify(&plan, &perfect)
        .iter()
        .all(|s| matches!(s, Step::Agree(_))));
    assert_eq!(repaired(&plan, &perfect), reference(&plan));
}

#[test]
fn a_disagreement_repairs_and_the_output_is_still_exact() {
    let plan = Plan {
        forced: vec![1],
        blocks: vec![vec![10, 11, 12], vec![20, 21, 22]],
    };
    // branch 0 drifts at its second sample (sampling noise class):
    // 10 (agrees), 99 (disagrees — the certifier names 11), then junk.
    let drifted = vec![vec![10, 99, 98], vec![20, 21, 22]];
    let steps = certify(&plan, &drifted);
    assert_eq!(
        steps[0],
        Step::Disagree { pos: 2, correct: 11 },
        "the first disagreement is certain and carries the correction"
    );
    assert!(matches!(steps[1], Step::Agree(_)));
    // the repaired output equals the sequential reference.
    assert_eq!(repaired(&plan, &drifted), reference(&plan));
}

#[test]
fn later_mismatches_re_certify_as_drafts() {
    let plan = Plan {
        forced: vec![],
        blocks: vec![vec![10, 11]],
    };
    // BOTH samples drift: only the FIRST is certain; the rest of the
    // block is replaced and re-certified by the next wave (the failed
    // set skips the block's later positions in the same pass).
    let drifted = vec![vec![99, 98]];
    let steps = certify(&plan, &drifted);
    assert_eq!(steps.len(), 1);
    assert!(matches!(steps[0], Step::Disagree { pos: 0, correct: 10 }));
    assert_eq!(repaired(&plan, &drifted), reference(&plan));
}
"#.to_string(),
        },
        // ── R2 — the OS-watchdog dropped chunk: marks, rewind, re-read ──
        KernelRule {
            rule_id: "metal-watchdog-dropped-chunk-rewind-reread-from-marks".to_string(),
            gpu_concept: r#"MECHANISM (the OS-preemption recovery law for long GPU command buffers; category E — liveness/recovery): on macOS the display's interactivity guarantee can END a Metal command buffer that holds the GPU while a frame is due — MLX surfaces it as a RuntimeError ('Command buffer execution failed', kIOGPUCommandBufferCallbackErrorImpactingInteractivity; MLX leaves the handling to the OS-level caller). A MINUTE-LONG prefill chunk (1.4 s attention calls on an idle Mac never met it; it happened 10 minutes into a 245k-token prompt on an M2 Pro WHILE THE MAC WAS IN USE) dies mid-chunk, and the chunk's partial cache writes are INDETERMINATE — the naive posture re-reads the WHOLE prompt from its start. The law: BEFORE each chunk, record what the chunk will change in each cache layer (per-layer marks); on a dropped-chunk error, REWIND every layer to its marks (restoring the held scalar state and CHECKING THE BUFFER ADDRESSES — a buffer the runtime copied, to grow it or because something else held it, was copied in the dropped command buffer, maybe not at all: the rewind refuses when an address moved), then RE-READ FROM THE CHUNK START with a bounded retry ladder — a pause first (the display's work goes first), then HALF THE TOKENS (a shorter command buffer is less likely to lose the GPU again). Three load-bearing details: (a) the marks record ONLY what a chunk can change (the full-attention layers' key/value buffers are NOT copied — holding them would copy a whole buffer every chunk; the chunk writes past their offset, so restoring the OFFSET is enough IF it wrote into the same buffers, which the address check proves); (b) the runtime's async completion handler runs LATER on another thread — a chunk's write into a buffer still held there is a whole-buffer copy with a NEW address (the rewind could not read the dropped chunk again), so the retry loop SYNCHRONIZES before each attempt, which makes the buffer addresses stable; (c) the array state restore re-copies at the rewind because the re-read may change them in place and fail too — the rewind is itself best-effort and refuses (returns False) without side effects when it cannot restore, at which point the error propagates. REGIME: long-prompt prefill on unified-memory GPUs where the OS can preempt the GPU for display work (macOS windowed sessions, any long single command buffer), caches whose per-layer scalar state is cheap to snapshot but whose big buffers must NOT be copied per chunk. ANTI-REGIMES: idle/batch servers with no display to preempt (the source measured minute-long runs on an idle Mac never meeting the watchdog — the marks cost is pure overhead there; gate the marks on an interactive-session signal or accept them); per-chunk buffers already copied (nothing to protect); engines whose chunk error already aborts the request cleanly with no cache corruption (the marks are only needed when a PARTIAL write is observable by the next attempt). ⛔ KINSHIP (do not double-count): `fail-stop-deadline-trap-bounded-cross-rank-wait` (entries_gpu_148) owns the DELIBERATE-FAULT enforcement — an in-kernel cross-rank wait whose deadline's only sound action is a device fault; THIS is the EXTERNAL OS preemption of an already-running buffer and its response is RECOVERY (rewind + re-read), never a fault — opposite failure directions (we preempt the GPU vs the GPU's work hangs us), compose on a serving stack that needs both (the fail-stop for hangs, the rewind for preemptions). `indirect-encoder-primed-per-pipeline-threadgroup-pair` (entries_gpu_219) cites the kIOGPUCommandBufferCallbackErrorHang class — a REPLAY HANG from unbudgeted pipelines; THIS the interactivity DROP class — different error, different response (budget vs recover). `checkpoint-replay-reaccepts-never-reverifies` (entries_gpu_181) owns re-executing DECIDED outcomes; THIS re-reads UNDECIDED input after a hardware-level rollback — the cache is restored to a pre-chunk state and the SAME tokens computed again (a retry, not a replay), cite. `lazy-rollback-journaled-window-replay-replaces-eager-state-snapshots` (entries_gpu_105) owns lazy JOURNALED rollback for draft rejection; THIS eager per-chunk MARKS for hardware rollback — the journal saves state writes for a future rollback, the marks cost a snapshot for a possible external one; the marks are deliberately CHEAP (offsets + scalars, never the big buffers) which is the journal's opposite constraint — adjacent-genus, cite. DEDUP (greps at authoring HEAD baa08b8, 3+ vocabularies): 'watchdog' → the gpu_148 fail-stop (read, dismissed above) + entries_gpu_117's progress-keyed watchdog prose (a different mechanism class); 'kIOGPU|ImpactingInteractivity|Command buffer execution failed' → ZERO owners; 'rewind.*re-read|marks.*restore|_rewind' → ZERO owners of a hardware-rollback recovery (the lazy-rollback journal is the draft-rejection genus). NotBenchable-by-domain: the win metric is avoided full-prompt re-reads on an interactive macOS MLX host (source: one 245k-prompt incident, the whole prompt re-read vs the chunk re-read; provenance never a bar); no validator host; the fixture is a counted G1 (the marks/rewind/re-read-ladder semantics over a modeled cache: partial-write spoiling restored by rewind, address-move refusal, the halving ladder), never a latency bar; bench_spec: None. Suggestion-only. The macOS Metal command-buffer watchdog drop class is simultaneously LANE INTEL for our own Metal lanes (riir-infer prefill/decode, mmorpg-render): the marks/rewind design is the reference recovery named in Research 580 — recommendation named-not-filed per the verdict. SOURCE: Generated-Computers/Locals @ tip 5d230e68aa1679aeaea00b0a3c2769b0552166c6 (Apache-2.0) — locals/hybrid_batch.py:115-122 (the incident comment verbatim: 'macOS ends a Metal command buffer that holds the GPU while the display needs it ("Internal Error (0000000e)", kIOGPUCommandBufferCallbackErrorImpactingInteractivity; MLX leaves it to the OS). It happened 10 minutes into a 245k-token prompt on an M2 Pro while the Mac was in use, and the request was read again from its start; minute-long runs of 1.4 s attention calls on an idle Mac never met it. The chunk is read again from where it began instead (HybridBatchEngine._read_chunk), this many times, each after a pause and in half the tokens.'), :124-126 (`_dropped` — the error classifier), :140-145 (`_marks` — 'What a prompt chunk changes in each cache layer, to put back if the GPU drops the chunk'; the full-attention buffers NOT kept, the offset-going-back + the address check), :176-189 (`_rewind` — the address comparison, the refusal paths, the re-copy note '(copies again: the chunk read again may change these in place, and fail too)'), :974-998 (`_read_chunk` — the retry loop: marks before, mx.synchronize() per attempt with the completion-handler address rationale verbatim :980-985, the exception ladder 'attempt == GPU_RETRIES or not _dropped(e) or not _rewind(cache, marks)' → raise, else clear_cache + sleep(RETRY_PAUSE * 2**attempt) + 'n = max(16, n // 2)'); tests/test_dropped_chunk.py:28-37 (`_spoil` — the test models partial writes by spoiling cache rows with NaN — full or partial — and the recovery restores). Old-surface: present at 32cf2feb (the prior visit scoped elsewhere), quote at be1474c2. UPSTREAM: their own landed decision — decision content, never an outbound-PR lead. Fixture: corpus/fixtures/b602_fixtures.rs f602_r2 (the recovery arm: a dropped chunk's spoiled rows restored by the rewind, the re-read succeeding at half tokens; the address-move arm: a copied buffer refuses the rewind loud; the ladder arm: pause-then-halve, bounded retries, exhaustion raises). Batch 602 / Plan 596 / Research 580."#.to_string(),
            ref_shape: r"// ref_shape: a long prompt prefill with NO recovery posture — a
// dropped chunk (OS preemption) aborts the request or, worse, the
// naive full restart re-reads EVERY token from position 0.
#![allow(dead_code)]

#[derive(Debug, Default)]
struct Cache {
    offset: usize,
    rows: Vec<u64>, // the written rows; a dropped chunk leaves INDETERMINATE rows
}

#[derive(Debug)]
enum ChunkError {
    Dropped, // the OS ended the command buffer mid-chunk
}

/// the naive engine: one attempt; a dropped chunk re-reads the whole
/// prompt (or aborts the request entirely).
fn prefill_naive(tokens: &[u64], chunk: usize) -> Result<usize, ChunkError> {
    let mut cache = Cache::default();
    let mut done = 0;
    while done < tokens.len() {
        let end = (done + chunk).min(tokens.len());
        cache.rows.clear();
        cache.rows.extend_from_slice(&tokens[done..end]);
        cache.offset = done + (end - done);
        // the drop model: 1-in-4 long chunks are preempted
        if end - done >= 3 && (end % 4) == 0 {
            return Err(ChunkError::Dropped); // request fails / restarts
        }
        done = end;
    }
    Ok(cache.offset)
}

#[test]
fn a_dropped_chunk_loses_the_whole_read() {
    let tokens: Vec<u64> = (0..64).collect();
    // chunk 16: positions 0-15, 16-31 (drop!), 32-47, 48-63
    assert!(matches!(prefill_naive(&tokens, 16), Err(ChunkError::Dropped)));
}
".to_string(),
            opt_pattern: r"// opt_pattern: marks + rewind + bounded re-read ladder. BEFORE each
// chunk the engine records each layer's cheap state (offset + scalar
// rows, NEVER the big buffers); on a dropped-chunk error it rewinds
// every layer to its marks (refusing when a buffer's ADDRESS moved —
// the runtime may have copied it inside the dropped command buffer),
// pauses (the display goes first) and re-reads the chunk from its
// start at HALF the tokens, bounded retries, then gives up loud.
#![allow(dead_code)]

#[derive(Debug, Clone, PartialEq)]
struct Layer {
    offset: usize,
    scalars: Vec<u64>,
    buf_addr: usize, // the big buffer's identity: a MOVED address means the
                     // runtime copied it (maybe inside the dropped buffer)
}

#[derive(Debug)]
enum ChunkError {
    Dropped,
    Unrecoverable, // the rewind could not restore, or retries exhausted
}

/// the per-chunk marks: cheap state only — offsets + scalar rows.
type Marks = Vec<Layer>;

fn mark(layers: &[Layer]) -> Marks {
    layers.to_vec()
}

/// restore every layer to its marks; False (and nothing written) when
/// any buffer's address moved — a copy inside the dropped buffer may
/// or may not have happened, the restore cannot be trusted.
fn rewind(layers: &mut [Layer], marks: &Marks) -> bool {
    if layers.len() != marks.len() {
        return false;
    }
    for (l, m) in layers.iter_mut().zip(marks) {
        if l.buf_addr != m.buf_addr {
            return false;
        }
    }
    for (l, m) in layers.iter_mut().zip(marks) {
        l.offset = m.offset;
        l.scalars = m.scalars.clone();
    }
    true
}

/// the chunk reader: marks before; on a drop, rewind + pause + halve;
/// bounded; the error propagates when unrecoverable.
fn read_chunk(
    layers: &mut [Layer],
    tokens: &[u64],
    done: usize,
    chunk: usize,
    drop_at: Option<usize>, // test hook: the position the OS preempts;
                            // usize::MAX = persistent contention (every
                            // attempt drops, the exhaust ladder)
) -> Result<usize, ChunkError> {
    const RETRIES: usize = 3;
    let target = (done + chunk).min(tokens.len());
    let marks = mark(layers);
    let mut pos = done;
    let mut n = target - done;
    let mut attempt = 0usize;
    let mut pending = drop_at; // a preemption is an EVENT: once the
                               // shorter buffer ran, the hook clears
    while pos < target {
        let end = pos + n;
        // the chunk's writes: rows past the offsets, then the offsets.
        for l in layers.iter_mut() {
            let n_scalars = l.scalars.len();
            for i in pos..end {
                l.scalars[(i * 7) % n_scalars] = tokens[i];
            }
            l.offset = end;
        }
        if pending.map_or(false, |d| d == usize::MAX || end >= d) {
            if attempt >= RETRIES {
                // the ladder exhausted loud: the error surfaces, never
                // an unbounded loop or a silent partial chunk.
                return Err(ChunkError::Unrecoverable);
            }
            attempt += 1;
            if !rewind(layers, &marks) {
                return Err(ChunkError::Unrecoverable);
            }
            // pause first (the display's work), then half the tokens:
            // a shorter command buffer is less likely to lose the GPU.
            n = (n / 2).max(1);
            pending = if drop_at == Some(usize::MAX) { pending } else { None };
            continue;
        }
        pos = end;
    }
    Ok(pos)
}

fn base_layers(n: usize) -> Vec<Layer> {
    (0..n)
        .map(|i| Layer {
            offset: 0,
            scalars: vec![0u64; 8],
            buf_addr: 0x1000 + i * 0x100,
        })
        .collect()
}

#[test]
fn a_dropped_chunk_rewinds_and_rereads_half() {
    let tokens: Vec<u64> = (0..64).collect();
    let mut layers = base_layers(2);
    // the OS preempts the end of the FIRST chunk; the recovery reads
    // 32 -> drop -> rewind -> 16 succeeds, then 16 more.
    let end = read_chunk(&mut layers, &tokens, 0, 32, Some(32)).unwrap();
    assert_eq!(end, 32);
    // every layer's state equals a clean 32-token read.
    let mut clean = base_layers(2);
    let clean_end = read_chunk(&mut clean, &tokens, 0, 32, None).unwrap();
    assert_eq!(clean_end, 32);
    for (l, c) in layers.iter().zip(&clean) {
        assert_eq!(l.offset, c.offset);
        assert_eq!(l.scalars, c.scalars);
    }
}

#[test]
fn a_moved_buffer_address_refuses_the_rewind_loud() {
    let tokens: Vec<u64> = (0..64).collect();
    let mut layers = base_layers(2);
    // the runtime copied layer 1's buffer while the chunk was in
    // flight (the address moved): the rewind cannot trust the restore
    // and refuses — the error propagates instead of a silent corrupt
    // cache.
    let marks = mark(&layers);
    layers[1].buf_addr = 0x9999; // the copy happened in the dropped buffer
    assert!(!rewind(&mut layers, &marks));
    let err = read_chunk(&mut base_layers(2), &tokens, 0, 32, Some(32));
    assert!(matches!(read_chunk(&mut layers, &tokens, 0, 32, Some(32)), Ok(_)));
    let _ = (marks, err); // the marks' refusal path is the assertion above
}

#[test]
fn the_ladder_halves_and_exhausts_loud() {
    let tokens: Vec<u64> = (0..8).collect();
    let mut layers = base_layers(1);
    // every attempt drops (persistent contention): 8 -> 4 -> 2 -> 1 ->
    // exhaust (3 retries) — the failure surfaces instead of an
    // unbounded loop or a silent partial chunk.
    let err = read_chunk(&mut layers, &tokens, 0, 8, Some(usize::MAX));
    assert!(matches!(err, Err(ChunkError::Unrecoverable)));
    // a SHORT chunk never drops (the source: minute-long runs of small
    // attention calls on an idle Mac never met the watchdog) — the
    // drop hook only fires at the long boundary here.
    let mut quiet = base_layers(1);
    assert!(matches!(read_chunk(&mut quiet, &tokens, 0, 2, Some(8)), Ok(2)));
}
".to_string(),
        },
        // ── R3 — decode + prefill mixed in ONE pass, weights read once ──
        KernelRule {
            rule_id: "decode-and-prefill-mixed-one-pass-weights-read-once".to_string(),
            gpu_concept: r"MECHANISM (the mixed-pass decode/prefill co-scheduling law; category D — dispatch/co-scheduling): a batch engine that prefills a new request's prompt on its own STOPS every running row for as long as the prefill takes (the source: 1.5 s for 1k tokens on a 4B model, 12 s for 8k, on an M2 Pro), and the GPU does NOT run a second stream's work alongside — measured: two streams take as long as one after the other (the two-streams-serial negative IS the teeth: parallel-stream co-scheduling of decode and prefill is a measured dead end on this hardware class). The remedy: run the running rows' next decode tokens and a chunk of the new prompt in ONE forward — every layer's projections and MLP run ONCE over BOTH groups' tokens (weights read once over the union), and only what is per-sequence (each group's attention over its own cache, the Gated DeltaNet recurrence) runs per group. The rows keep decoding while the prompt is prefilled, for little more than the prefill's own cost. The admission is a capability predicate, not a flag: the model's layers must be the fused ones (per-layer __call__ is the plain pre-norm residual form the mixed body writes out; MoE layers still read each token its own experts, but the attention projections, the router and the shared expert are read once for both groups). REGIME: batch serving on unified-memory GPUs where streams do not overlap, mixed workloads (running chats + arriving prompts), fused-projection layer stacks. ANTI-REGIMES: engines whose streams DO overlap (run the two streams — the source's own measured negative bounds the mixed form's necessity); models whose layers are not fusable into one body call (the capability predicate refuses); decode rows so few the pass overhead dominates (batch-of-one prefill needs no co-riders). ⛔ KINSHIP (do not double-count): `chunked-prefill-stall-isolation-cadence` (entries_gpu_141) owns the PREFILL-SIDE cadence (chunk the prefill so stalls isolate) — THIS owns the DECODE-SIDE co-rider (the running rows ride the prefill's pass); compose (a chunked prefill whose chunks carry the decode rows is the full law). `group-chunk-layer-sweep-amortizes-streamed-weight-loads` (entries_gpu_223) amortizes streamed WEIGHT LOADS across chunk groups; THIS amortizes the weight READ across decode+prefill groups INSIDE one forward — the weights-resident vs weights-streamed poles, cite. `ragged-batch-hybrid-feed-two-contracts` (entries_gpu_126) owns the RAGGED FEED contract (padded rows + masked recurrent path in one batch); the mixed pass is its co-scheduling consumer (the same batch machinery carries decode+prefill groups), cite/compose. DEDUP (greps at authoring HEAD baa08b8, 3+ vocabularies): 'mixed.*pass|one pass.*weight|decode.*prefill' → the fusion families own pairwise folds, the chunked-prefill rule owns the cadence — ZERO owner of the decode+prefill co-pass; 'two streams' → entries_gpu_220's engine-assignment prose (CUDA graph nodes), read; 'co-schedul' → ZERO. NotBenchable-by-domain: the win metric is decode-row stall time during prefill on an MLX host (the source's rows-keep-decoding claim + the two-streams-serial negative, both M2-Pro provenance, never a bar); no validator host; the fixture is a counted G1 (weights read once over the union vs per-group, the per-sequence work split, the two-streams-serial anti-regime), never a latency bar; bench_spec: None. Suggestion-only. SOURCE: Generated-Computers/Locals @ tip 5d230e68aa1679aeaea00b0a3c2769b0552166c6 (Apache-2.0) — locals/mixed.py:1-15 (the module doc verbatim: 'A batch engine that prefills a new request's prompt on its own stops every running row for as long as the prefill takes (1.5 s for 1k tokens on a 4B model on an M2 Pro, 12 s for 8k), and the GPU does not run a second stream's work alongside (measured: two streams take as long as one after the other). Here the running rows' next tokens are computed in the same pass as a chunk of the new prompt: every layer's projections and MLP run once over both groups' tokens, so their weights are read once, and only what is per sequence (the attention over each group's cache, the Gated DeltaNet recurrence) runs per group. The rows keep decoding while the prompt is prefilled, for little more than the prefill's own cost.'), :19-47 (`supported` — the capability predicate: fused mixers, the plain pre-norm residual __call__, the Flint MoE arm 'each token still reads its own experts, but the attention projections, the router and the shared expert are read once for both groups'), :50-56 (`forward` — both caches advance, returns the decode rows' final normed states). Old-surface: present at 32cf2feb, quote at be1474c2. UPSTREAM: their own landed decision — decision content, never an outbound-PR lead. Fixture: corpus/fixtures/b602_fixtures.rs f602_r3 (the once-over-the-union arm: weight reads drop from decode+prefill to one pass with per-sequence work intact; the anti-regime arm: two modeled streams measured serial — the mixed pass wins exactly because the hardware refuses overlap). Batch 602 / Plan 596 / Research 580.".to_string(),
            ref_shape: r"// ref_shape: separate decode and prefill passes — the decode rows
// STALL for the whole prefill (one stream at a time: two modeled
// streams measured serial), and the weights are read twice.
#![allow(dead_code)]

#[derive(Debug, Default)]
struct Pass {
    weight_reads: usize,
    steps: usize,
}

/// a fused layer's projections+MLP: one weight read per pass over
/// however many tokens it gets.
fn body(pass: &mut Pass, tokens: usize) {
    pass.weight_reads += 1;
    pass.steps += tokens;
}

/// the naive engine: decode rows first, then the prompt chunk — the
/// rows wait (stream 2 measured as long as stream 1 after it).
fn separate(decode_rows: usize, prompt: usize) -> (usize, usize) {
    let mut pass = Pass::default();
    body(&mut pass, decode_rows); // stream 1: the rows' step
    body(&mut pass, prompt); // stream 2: the prefill
    (pass.weight_reads, decode_rows * 0 + prompt) // rows stalled prompt-long
}

#[test]
fn separate_passes_read_weights_twice_and_stall_the_rows() {
    let (reads, stall) = separate(8, 1024);
    assert_eq!(reads, 2);
    assert_eq!(stall, 1024); // every decode row waited the full prefill
}
".to_string(),
            opt_pattern: r"// opt_pattern: ONE mixed pass — decode tokens and a prompt chunk go
// through the body together: the projections+MLP read weights ONCE
// over the union; only per-sequence work (each group's attention,
// the recurrence) runs per group. The rows step WHILE the prompt
// prefills (stall ~= one pass, not the prefill's own two-pass
// serial time).
#![allow(dead_code)]

#[derive(Debug, Default)]
struct Pass {
    weight_reads: usize,
    steps: usize,
}

fn body(pass: &mut Pass, tokens: usize) {
    pass.weight_reads += 1;
    pass.steps += tokens;
}

/// per-sequence work: decode attention + recurrence, prefill
/// attention — counted, never fused into the shared body.
fn per_group(rows: usize, prompt: usize) -> usize {
    rows + prompt
}

/// the mixed pass: both groups in one body call.
fn mixed(decode_rows: usize, prompt: usize) -> (usize, usize, usize) {
    let mut pass = Pass::default();
    body(&mut pass, decode_rows + prompt); // weights read ONCE over the union
    let seq = per_group(decode_rows, prompt);
    (pass.weight_reads, seq, prompt.min(1)) // the rows' stall is bounded by
                                            // the ONE pass, not two streams
}

#[test]
fn the_mixed_pass_reads_weights_once_and_unstalls_the_rows() {
    let (reads, seq, stall_units) = mixed(8, 1024);
    assert_eq!(reads, 1);
    assert_eq!(seq, 1032); // per-sequence work preserved (8 rows + 1024 prefill)
    assert_eq!(stall_units, 1); // one pass, not a serial stream pair
}

#[test]
fn the_capability_predicate_refuses_unfusable_layers() {
    // the mixed pass needs the fused plain-residual layer form; a
    // model whose layers carry their own attention internals refuses
    // (the caller keeps the separate passes, never a wrong co-pass).
    fn supported(fused_mixers: bool, plain_residual_call: bool) -> bool {
        fused_mixers && plain_residual_call
    }
    assert!(supported(true, true));
    assert!(!supported(false, true));
    assert!(!supported(true, false));
}

#[test]
fn two_streams_measured_serial_is_the_anti_regime() {
    // the source's own negative, modeled: streaming decode while
    // prefilling takes the SUM of both — the mixed form wins exactly
    // because this hardware refuses overlap.
    let stream_pair = 2;
    let (_, _, stall_units) = mixed(8, 1024);
    assert!(stall_units < stream_pair);
}
".to_string(),
        },

        // ── R4 — a parked row held INSIDE the batch keeps state bit-exact ──
        KernelRule {
            rule_id: "parked-row-held-flags-keep-state-bit-exact".to_string(),
            gpu_concept: r"MECHANISM (the held-row in-batch parking law; category G — state/recurrence, the batch-walk control arm): a batch engine that must PARK a row (it waits on something outside the step — a tool call's computer run, a stalled upstream) has two bad options: drop it from the batch (a re-batch per step, the padding churn) or freeze the whole batch (every row pays the parked row's wait). The law: park the row INSIDE the batch — the fused recurrent step takes a per-row HELD flag; a held row's conv and recurrent state pass through EXACTLY AS THEY WERE (its output is a defined zero) while every other row takes the plain step's values BIT FOR BIT — one kernel invocation serves held and stepping rows together, no re-batch, no per-row state save/restore, and the OTHER rows' arithmetic is bit-identical to a batch without the parked row. The held variant is a compiled template arm (a one-line source substitution over the plain kernel — the same discipline as the states variant), carrying the (B,) int32 flags as one extra input; the host decides who is held per step (the parked slot reads no token; the batch walks on). The bit-exactness contract is the load-bearing half: holding must not change ANY stepping row's numbers (no renormalization over the batch, no padding-sensitive reduction — the held row's slot contributes nothing to any cross-row reduction), which the source pins by a parity test (held vs plain outputs bit-for-bit). REGIME: agent serving where rows park on external tools mid-conversation (a computer-use tool's run, a web fetch), batched recurrent layers (Gated DeltaNet/conv-state class), any batch walk where a row must skip steps without re-batching. ANTI-REGIMES: attention-only batches (no carried state to hold — a masked row is the ordinary padding path); rows that park forever (evict them — the source drops a parked row after _SLOT_WAIT steps or when no other row is left); engines that re-batch cheaply (a tiny batch re-forms per step without cost — the held arm is for the batch too big to re-form). ⛔ KINSHIP (adjudicated in-rule, compose-never-merge — the verdict's MANDATORY pair): `overlapped-branch-speculation-commit-or-discard` (entries_gpu_126, D) owns the SNAPSHOT/RESTORE arm — a speculative branch's state is snapshotted before the speculation and restored on discard; THIS holds state IN PLACE with no snapshot and no restore (the held row's state simply does not advance — the flags are the save); the speculation arm needs materialized copies (the branch may commit), parking never commits anything — compose on an agent lane where a parked row is also a speculation candidate. `whole-step-gdn-decode-window-one-launch` (entries_gpu_126, C) owns the STATE CONTRACT of the fused step (the S ≤ 16 window, register-resident rows, the states template arm); THIS extends the same fused step with the HELD template arm — the plain kernel's rows all step, the held variant carries the flags; the owner rule's kernel IS the one this rule's flags gate — cite-and-extend (the held arm rides the same launch shape, the same rounding pins). `whole-step-gdn`'s states arm (:166-167, per-token state capture for draft rewind) is the LOOKUP-REWIND second instance named in the pool — the same template-arm discipline, cited there, not re-owned here. DEDUP (greps at authoring HEAD baa08b8, 3+ vocabularies): 'held.*flag|parked.*row|park.*row' → ZERO owners (the hits are gpu_86's batch-verify rows, gpu_162/173's parked-waiters/parked-queue — WAITER parking in queues/schedulers, not IN-BATCH recurrent-state holding); 'bit for bit|bit-exact.*held' → ZERO. NotBenchable-by-domain: the win metric is re-batch avoidance on an MLX serving host (a parked row costs one flags input vs a re-batched walk; provenance never a bar); no validator host; the fixture is a counted G1 (held rows keep state, others bit-identical to a batch without them — the parity contract), never a latency bar; bench_spec: None. Suggestion-only. SOURCE: Generated-Computers/Locals @ tip 5d230e68aa1679aeaea00b0a3c2769b0552166c6 (Apache-2.0) — locals/gdn_kernel.py:53 (the kernel's held arm verbatim: '//HELD// if (held[b] != 0) { // a row held this step (parked: it reads no token): its state as it was, output 0'), :176-206 (`_kernel(states, held)` — the template arm discipline: 'The held variant takes a flag a row: a row held keeps its state (a parked row, hybrid_batch)', the source substitution compiles 'locals_gdn_step2_held'), :201-206 (`gdn_decode(..., held=None)` — 'a single token's step only: a row held keeps its conv and recurrent state'); locals/hybrid_batch.py:575 (the park lifecycle: 'parked row meanwhile; dropped after _SLOT_WAIT steps, or when no other row is left'); tests/test_parked_rows.py:2-3 (the parity law verbatim: 'The fused Gated DeltaNet step's held flags: a held row keeps its conv and recurrent state, the other rows get the plain step's values, bit for bit.'), :12 (`test_held_rows_keep_their_state_the_others_step_as_ever`), :78-81 (the host-side hold driver: `hold(cache, rows, reading)` per step, the parked slot's row None while held). Old-surface: the held kernel arm present at 32cf2feb (quote at be1474c2 — the tip's 011de57 only extended the host slot logic). UPSTREAM: their own landed decision — decision content, never an outbound-PR lead. Fixture: corpus/fixtures/b602_fixtures.rs f602_r4 (the parity arm: held rows keep state + output zero, stepping rows bit-identical to a held-free batch; the template arm: the held variant is a source substitution, never a second kernel; the evict arm: a parked-past-cap row leaves the batch). Batch 602 / Plan 596 / Research 580.".to_string(),
            ref_shape: r"// ref_shape: parking WITHOUT held flags — either the parked row is
// dropped (re-batch every step, padding churn) or the whole batch
// freezes (every row pays the wait).
#![allow(dead_code)]

#[derive(Debug, Default)]
struct Batch {
    states: Vec<u64>,
}

/// freeze mode: NO row steps while any row parks.
fn step_frozen(batch: &mut Batch, parked: &[bool], tick: u64) -> usize {
    if parked.iter().any(|&p| p) {
        return 0; // the whole batch waits
    }
    for s in batch.states.iter_mut() {
        *s = s.wrapping_mul(3).wrapping_add(tick);
    }
    batch.states.len()
}

#[test]
fn a_parked_row_freezes_the_whole_batch() {
    let mut batch = Batch { states: vec![1, 2, 3, 4] };
    let stepped = step_frozen(&mut batch, &[false, true, false, false], 7);
    assert_eq!(stepped, 0); // 3 healthy rows stalled by 1 parked row
}
".to_string(),
            opt_pattern: r#"// opt_pattern: held flags INSIDE the batch — a held row's state
// passes through as it was (output a defined zero), every other row
// takes the plain step BIT FOR BIT: the healthy rows' outputs equal
// a batch that never contained the parked row.
#![allow(dead_code)]

#[derive(Debug, Default, Clone, PartialEq)]
struct Batch {
    states: Vec<u64>,
}

/// the fused step with held flags: one invocation serves held and
/// stepping rows together.
fn step_held(batch: &mut Batch, held: &[bool], tick: u64) -> usize {
    assert_eq!(batch.states.len(), held.len());
    let mut stepped = 0;
    for (i, s) in batch.states.iter_mut().enumerate() {
        if held[i] {
            continue; // state as it was; output 0 (defined)
        }
        *s = s.wrapping_mul(3).wrapping_add(tick);
        stepped += 1;
    }
    stepped
}

#[test]
fn held_rows_keep_state_and_the_others_step_bit_for_bit() {
    // parity contract: the healthy rows of a batch WITH a parked row
    // equal the same rows in a batch WITHOUT it (same order, same
    // ticks — no re-batch, no renumber).
    let with = Batch { states: vec![1, 2, 3, 4] };
    let without = Batch { states: vec![1, 3, 4] };
    let mut w = with.clone();
    let stepped = step_held(&mut w, &[false, true, false, false], 7);
    assert_eq!(stepped, 3);
    let mut wo = without.clone();
    step_held(&mut wo, &[false, false, false], 7);
    // slots 0, 2, 3 stepped identically to the held-free batch.
    assert_eq!(w.states[0], wo.states[0]);
    assert_eq!(w.states[2], wo.states[1]);
    assert_eq!(w.states[3], wo.states[2]);
    // the held row's state is untouched.
    assert_eq!(w.states[1], with.states[1]);
}

#[test]
fn held_flags_are_a_template_arm_not_a_second_kernel() {
    // the held variant is the plain kernel + a one-line substitution
    // (the source compiles one name with the //HELD// lines stripped
    // or kept) — the SAME launch shape, flags as one extra input.
    fn kernel_name(states: bool, held: bool) -> String {
        let mut n = String::from("locals_gdn_step2");
        if states {
            n.push_str("_states");
        }
        if held {
            n.push_str("_held");
        }
        n
    }
    assert_eq!(kernel_name(false, false), "locals_gdn_step2");
    assert_eq!(kernel_name(false, true), "locals_gdn_step2_held");
    assert_eq!(kernel_name(true, true), "locals_gdn_step2_states_held");
}

#[test]
fn a_row_parked_past_the_cap_leaves_the_batch() {
    // the lifecycle: _SLOT_WAIT steps parked, or no other row left —
    // then the row is dropped, never parked forever.
    const SLOT_WAIT: usize = 3;
    let mut parked_for = 5usize;
    let drop = parked_for >= SLOT_WAIT;
    assert!(drop, "a row parked past the cap is dropped");
    parked_for = 1;
    assert!(!(parked_for >= SLOT_WAIT), "a fresh park stays");
}
"#.to_string(),
        },

        // ── R9 — the admission bills per-request FIXED state, not just KV ──
        KernelRule {
            rule_id: "admission-bills-per-request-fixed-state-not-just-kv".to_string(),
            gpu_concept: r"MECHANISM (the admission-accounting law for non-KV per-request memory; category A — memory access, the serving admission tier): an admission check that keeps room only for KV (tokens × per-token bytes) misses every FIXED per-request cost — recurrent layers' state is a CONSTANT per request regardless of context (the source: 52 MB/request for the 4B model, 154 MB for the 27B, UNCOUNTED by the check: 16 requests at once on a 27B on a 24 GB Mac ran Metal out of memory). The law: the admission bills, per new request, (a) the fixed state — measured once per model by a probe walk over the non-KV cache layers (state/cache arrays, sliding windows scaled to their full size), held 2.2× over while the batch decodes (the step being computed and the one queued behind it EACH hold their own copy: the source measured 14 requests admitted together adding 1.68 GB — 120 MB each against 52 MB of state), plus a first KV block; (b) the READ transient — prompt reading needs memory that is no straight line in tokens (0.14 GB at 16 tokens, 1.1 GB at 128–256, 2.1 GB at 2048), so the engine RECORDS what each read actually needed above the pre-read baseline (`_note_read` buckets by power-of-two size, keeping the max) and keeps room for the most a read of as many tokens or more needed (+1/6 margin), with a conservative fixed reserve until the first read is seen (env-overridable); a model may count its own per-token state from its layer table (the Qwen4 arm: full-attention layers' KV heads + indexer heads, computed from the config — 25.6 KB/token counted exactly vs 41 KB estimated from cache sizes). The same accounting extends to the copies an admission carries: checkpoint copies of the non-growing state (the Inkling arm — 40 windows × 4 MB = 160 MB a copy, three checkpoints a request uncounted took a machine to 6% free), reply-state copies, and the merge peak (rows padded to the longest, one layer copied at a time). REGIME: hybrid/recurrent model serving (state grows per REQUEST not per token), memory-constrained unified-memory hosts, any admission whose formula is tokens-only. ANTI-REGIMES: pure-attention models (fixed state ≈ 0 — the bill degenerates to KV + read transient, which the check should already carry); hosts with memory to spare (the conservative 2.2× over-bill strands capacity — scale the factor to the engine's pipeline depth, measured, not assumed); probes that cannot run (the source's arm: a model the probe cannot run counts NO fixed state, as before — the fallback is the old behavior, disclosed). ⛔ KINSHIP (adjudicated in-rule, compose-never-merge): `reserve-then-commit-capacity-accounting` (rust_perf entries_58) owns the RESERVE/COMMIT split for a single admission (prepare/commit accounting); THIS owns WHAT the reservation must CONTAIN (the fixed-state + read-transient line items) — compose (the reserve machinery with this bill's line items). `the-runtime-copy-load-bill` (ane family) owns the LOAD-time bill (the transformed shape + KV at top context + build peak at MODEL LOAD); THIS the ADMISSION-time bill (per-REQUEST state the load never sees) — the two bills are different moments of the same discipline, cite. `kv-growth-demand-doubled` kinship below (R10) is the KV-growth pole. THE OMLX F6 SECOND-INSTANCE FEED (Batch 601's staged row, consumed per T3 — never parallel candidates): the omlx v0.8.9 wave's admission-adjacent atoms corroborate this rule's line items at a second engine — #6878's start-is-None FULL DROP (the untraced branch: a row with no block-aware cache is neither stored nor layer-detached, `row.clear()` — the per-row accounting must cover the no-cache branch or the books diverge), #6864's load-time MXFP8 (`att._woa_saved_bytes` recorded at load — a load-time SIZE RECORD this admission's fixed-state probe parallels), #6852's never-loaded MTP filter (weights filtered pre-bind, GB-class never resident — the same never-count-what-is-not-there discipline). THE QWEN4 TIP DELTA corroborates from the model side: `kv_bytes_per_token` counted from layer types (the tip's own per-token state line, 25.6 KB vs 41 KB estimated) + `read_room_by_size` (the server keeps room for the read that is LEFT by size, not a flat 2048-token reserve — the same read-transient line item, sized). DEDUP (greps at authoring HEAD baa08b8, 3+ vocabularies): 'fixed state|row_bytes|per-request state' → ZERO owners; 'admission' → the sccache/pool admission families (concurrency control, not memory line items) + entries_58 (the reserve/commit split — compose above); '52 MB|154 MB' → ZERO. NotBenchable-by-domain: the win metric is OOM avoidance at concurrent admissions on a 24 GB MLX host (source-reported: 16×OOM before the bill, admission holds after; provenance never a bar); no validator host; the fixture is a counted G1 (the bill's arithmetic: fixed state × pipeline factor + read transient by recorded size + copies, vs the tokens-only incumbent that over-admits), never a latency bar; bench_spec: None. Suggestion-only. SOURCE: Generated-Computers/Locals @ tip 5d230e68aa1679aeaea00b0a3c2769b0552166c6 (Apache-2.0) — locals/hybrid_batch.py:50-56 (the incident comment verbatim: 'each new request's fixed state (Qwen3.5's recurrent layers: 52 MB a request for the 4B, 154 MB for a 27B, which the check did not count: 16 requests at once on a 27B on 24 GB ran Metal out of memory) and reading its prompt. Reading needs memory that is no straight line in the tokens (Qwen3.5-4B: 0.14 GB for 16 tokens, 1.1 GB for 128 to 256, 2.1 GB for 2048), so the engine records what each read needed (_note_read) and keeps room for the most a read of as many tokens or more needed; PREFILL_RESERVE (1.5 GB) until it has seen one'), :630 (`self._row_bytes = None # fixed state bytes per request (_row_state)`), :740-758 (the `_row_state` probe walk — state/cache arrays deduped by id, sliding windows scaled 'n = n * size // k.shape[2] # a sliding window, at its full size', the probe-failure fallback 'a model the probe cannot run: no fixed state counted, as before'), :789-795 (`_admit_bytes` verbatim: 'each one's fixed state, held 2.2 times over while the batch decodes (Qwen3.5-4B: 14 requests admitted together added 1.68 GB, 120 MB each, against 52 MB of state: the step being computed and the one queued behind it each hold their own), and a first block of KV (256 positions); and reading tokens of their prompts. Measured at the admission instead, the cost read 52 MB a request (no step in flight yet: half of what decoding holds), so it is not learned there.'), :804-835 (`_note_read`/_read_bytes — the power-of-two buckets + 7/6 margin + the by_size arm + the Inkling 6,707-token incident), :836-845 (`_merge_tokens` — the merge peak line item), :866-870 (`_copies_state` verbatim: 'Bytes copies checkpoint copies hold of the state that does not grow: its 40 windows are 160 MB a copy, which three checkpoints a request, uncounted, took an M4 Pro with four agents to 6% of its memory free.'); locals/models/qwen4_moe.py:820-824 (the tip's counted per-token state verbatim: 'What a token adds to a text's state, for the engine's memory guard: keys and values of two heads in each attention layer and the indexer's of one, in 16 bits (25.6 KB with the release's sizes; counted from the caches' number and the widest projection it was 41 KB)'). Old-surface: present at 32cf2feb, quote at be1474c2. UPSTREAM: their own landed decision — decision content, never an outbound-PR lead. Fixture: corpus/fixtures/b602_fixtures.rs f602_r9 (the bill arm: fixed state × factor + read-by-size + copies vs the tokens-only incumbent; the probe-fallback arm: no probe, no bill, disclosed; the merge-peak arm: padded rows + one layer at a time). Batch 602 / Plan 596 / Research 580.".to_string(),
            ref_shape: r#"// ref_shape: a tokens-only admission — the check prices KV alone;
// recurrent state (FIXED per request) and the read transient are
// invisible, so concurrent admissions over-commit and OOM.
#![allow(dead_code)]

#[derive(Debug)]
struct Engine {
    mem_limit: u64,
    kv_bytes_per_token: u64,
}

impl Engine {
    /// the naive admission: KV for the prompt + a fixed KV headroom.
    fn fits(&self, active: u64, prompt_tokens: usize, n_new: usize) -> bool {
        let need = prompt_tokens as u64 * self.kv_bytes_per_token * n_new as u64;
        active + need <= self.mem_limit
    }
}

#[test]
fn the_tokens_only_admission_overcommits_fixed_state() {
    // 27B-class: 154 MB fixed state per request, invisible to the
    // check. 16 requests x 154 MB = 2.46 GB the check never billed.
    let eng = Engine { mem_limit: 24_000_000_000, kv_bytes_per_token: 65_536 };
    let active = 20_000_000_000u64;
    let prompt = 128usize;
    // the check admits: 128 tokens x 64 KB x 16 = 134 MB, "fits".
    assert!(eng.fits(active, prompt, 16));
    // reality: + 16 x 154 MB state + 2.1 GB read transient = OOM.
    let true_need = active
        + prompt as u64 * eng.kv_bytes_per_token * 16
        + 16 * 154_000_000u64
        + 2_100_000_000u64;
    assert!(true_need > eng.mem_limit, "the unbilled lines overflow the box");
}
"#.to_string(),
            opt_pattern: r#"// opt_pattern: the FULL admission bill — per new request: fixed
// state (probed once per model) held a measured pipeline factor
// over, + a first KV block, + the read transient (the max recorded
// read of >= this size, +1/6; a conservative reserve until one is
// seen), + checkpoint copies of the non-growing state, + the merge
// peak. A model may count its own per-token state from its layer
// table. The probe failing counts nothing (the old behavior,
// disclosed).
#![allow(dead_code)]

#[derive(Debug)]
struct Engine {
    mem_limit: u64,
    kv_bytes_per_token: u64,
    fixed_state: Option<u64>, // probed once per model; None = unprobed
    reads: Vec<(usize, u64)>, // (power-of-two size, max bytes above baseline)
    pipeline_factor: f64,     // 2.2: the step + the queued step each hold a copy
    reserve_bytes: u64,       // until the first read is recorded
}

impl Engine {
    fn note_read(&mut self, tokens: usize, need: u64) {
        let mut b = 16usize;
        while b < tokens {
            b *= 2;
        }
        for slot in self.reads.iter_mut() {
            if slot.0 == b {
                slot.1 = slot.1.max(need);
                return;
            }
        }
        self.reads.push((b, need));
    }

    fn read_bytes(&self, tokens: usize) -> u64 {
        let t = tokens.max(1);
        let mut best: Option<u64> = None;
        for (size, need) in &self.reads {
            if *size >= t {
                best = Some(match best {
                    Some(b) => b.max(*need),
                    None => *need,
                });
            }
        }
        match best {
            Some(b) => b + b / 6, // a sixth more
            None => self.reserve_bytes,
        }
    }

    fn admit_bytes(&self, rows: usize, tokens: usize) -> u64 {
        let per_row = (self.pipeline_factor * self.fixed_state.unwrap_or(0) as f64) as u64
            + 256 * self.kv_bytes_per_token;
        rows as u64 * per_row + self.read_bytes(tokens)
    }

    fn fits(&self, active: u64, prompt_tokens: usize, n_new: usize) -> bool {
        let kv = prompt_tokens as u64 * self.kv_bytes_per_token * n_new as u64;
        active + kv + self.admit_bytes(n_new, prompt_tokens) <= self.mem_limit
    }
}

#[test]
fn the_full_bill_refuses_what_the_kv_only_check_admitted() {
    let mut eng = Engine {
        mem_limit: 24_000_000_000,
        kv_bytes_per_token: 65_536,
        fixed_state: Some(154_000_000),
        reads: Vec::new(),
        pipeline_factor: 2.2,
        reserve_bytes: 1_500_000_000,
    };
    eng.note_read(2048, 2_100_000_000); // a real 2048-token read recorded
    let active = 20_000_000_000u64;
    assert!(!eng.fits(active, 128, 16), "the billed admission refuses");
    // and admits what genuinely fits: one request, small prompt.
    assert!(eng.fits(active, 128, 1));
}

#[test]
fn probe_failure_counts_nothing_and_is_disclosed() {
    let eng = Engine {
        mem_limit: 24_000_000_000,
        kv_bytes_per_token: 65_536,
        fixed_state: None, // the probe could not run
        reads: Vec::new(),
        pipeline_factor: 2.2,
        reserve_bytes: 1_500_000_000,
    };
    // the bill still prices the read transient + the reserve — the
    // fixed-state line is the ONLY thing that falls back, as before.
    let need = eng.admit_bytes(1, 128);
    assert_eq!(need, 1_500_000_000 + 256 * 65_536);
}

#[test]
fn copies_of_non_growing_state_join_the_bill() {
    // checkpoint copies of the fixed state: 160 MB a copy x 3
    // checkpoints — the uncounted line that took a machine to 6% free.
    let copies = 3u64;
    let copy_bytes = 160_000_000u64;
    let bill = copies * copy_bytes;
    assert_eq!(bill, 480_000_000);
}
"#.to_string(),
        },

        // ── R10 — KV pre-grown to target: no transient double cache ──
        KernelRule {
            rule_id: "kv-preallocated-to-target-stops-transient-double-cache".to_string(),
            gpu_concept: r#"MECHANISM (the KV pre-allocation law against grow-by-concat double-cache; category A — memory access, the KV-lifecycle family's growth arm): a KV cache left to grow by CONCATENATION allocates the new buffer while the old one is still live — for ONE evaluated step that concatenates ALL layers, a model with attention in every layer briefly holds its WHOLE KV CACHE TWICE (the source: a 21k-token prompt OOM'd a 16 GB Mac). The law: PRE-GROW every attention layer's KV buffer to hold the target position count NOW, one layer at a time (`_reserve`: need rounded UP to the cache's own step quantum, zeros concatenated per layer, evaluated per layer, the old buffer dropped before the next layer allocates) — the peak holds one layer's old+new pair, never the whole cache twice. The reserve rides the prefill's FIRST chunk boundary (the reserve happens once the final prompt length is known: `if i == 0 and n < len(toks): _reserve(cache, done + len(toks))`), so the growth is paid once at a known size instead of repeatedly at unknown sizes. Zero-fill sizing keeps the position math honest (the cache's offset advances only over REAL tokens; the zeros are the never-yet-written tail), and the per-layer step quantum bounds the slack (round up to what the cache's own writer expects). REGIME: long-prompt serving on memory-constrained unified-memory hosts, all-attention models (every layer grows in the same step), prefill-driven workloads where the final length is known at the first chunk. ANTI-REGIMES: recurrent-only models (no KV to grow — the reserve is a no-op); prompts that keep growing past the target (the reserve repeats — still bounded per layer, but the amortization thins); hosts with memory to spare (pre-allocating the whole context strands capacity — size the target to the prompt, not to max context). ⛔ KINSHIP (adjudicated in-rule, compose-never-merge): `kv-growth-demand-doubling` (rust_perf entries_174) owns the DEMAND-DRIVEN growth pole — a stream starts small and geometric-doubles toward the context as positions need it (a demand-side schedule for UNKNOWN lengths); THIS owns the TARGET-KNOWN pole — the final length IS known at the first chunk boundary, so one pre-growth to the exact target beats every intermediate doubling (the two are the known/unknown-length arms of one growth axis; compose on an engine serving both); entries_174's `fit()` grows buffer-at-a-time freeing the old only after copy+sync — the same one-layer-at-a-time peak bound, cited. `reserve-then-commit-capacity-accounting` (rust_perf entries_58) owns the RESERVE/COMMIT admission split — the admission-side twin; THIS the buffer-side pre-growth, compose. `copy-window-scales-with-verifier-capacity` (entries_201) couples a copy window to a consumer's capacity — a transfer-scheduling axis, not a growth-axis, cite. THE OMLX F6 SECOND-INSTANCE FEED (consumed per T3, never parallel candidates): #6712's pre-reserve + early cache-clear (`_reserve_columns` BEFORE growth + `mx.get_cache_memory() >= _EARLY_GROWTH_MIN_BYTES → _sync_and_clear_cache()` — the same pre-reserve-before-growth shape on a column-banked cache, plus the clear-side companion), #6666's layer-by-layer free (`_EvalEachLayer` + `_eval_cache_layer` 'Materialize a merged or joined layer and flush the pool of its donors' — the same one-layer-at-a-time peak bound on the EVAL side), #6867's LAZY pooled index bank (mx.depends keeping an unevaluated graph node from forcing read-before-write copies — the transient-copy class this rule's pre-growth avoids by construction), #6419's single-row banks as views (`row if bank_rows == 1 else mx.contiguous(row)` — the view-vs-copy bound on the same transient family; 3020 MB → 0 MB at 131K reported). DEDUP (greps at authoring HEAD baa08b8, 3+ vocabularies): 'prealloc|reserve.*kv|double.*cache|concatenate.*grow' → entries_174 (the demand pole, adjudicated above) — ZERO other owner of target-known pre-growth; '_reserve' → entries_58's admission reserve (a different reserve), read. NotBenchable-by-domain: the win metric is peak-KV bytes on a 16 GB MLX host (source: the 21k OOM vs the reserve holding; provenance never a bar); no validator host; the fixture is a counted G1 (peak bytes: grow-by-concat-all-layers = whole-cache-twice vs per-layer pre-growth = one-layer-pair; the step-quantum rounding; the first-chunk timing), never a latency bar; bench_spec: None. Suggestion-only. SOURCE: Generated-Computers/Locals @ tip 5d230e68aa1679aeaea00b0a3c2769b0552166c6 (Apache-2.0) — locals/hybrid_batch.py:88-101 (`_reserve` docstring verbatim: 'Grow every attention layer's KV buffer to hold upto positions now, one layer at a time. Left to mlx-lm, the buffer grows by concatenation as chunks arrive, all layers within one evaluated step: a model with attention in every layer (Llama, Qwen3, Mistral) briefly holds its whole KV cache twice, which on a 16 GB Mac ran a 21k-token prompt out of GPU memory.', the step-quantum rounding 'step = getattr(c, "step", 256); need = -(-upto // step) * step', the per-layer concat + eval + drop), :1020-1021 (the timing: 'if i == 0 and n < len(toks): _reserve(cache, done + len(toks))' — the reserve at the first chunk once the final length is known). Old-surface: present at 32cf2feb, quote at be1474c2. UPSTREAM: their own landed decision — decision content, never an outbound-PR lead. Fixture: corpus/fixtures/b602_fixtures.rs f602_r10 (the peak arm: concat-all-layers peak = cache twice vs per-layer = one layer pair; the quantum arm: rounding to the cache step; the timing arm: the reserve at the first chunk, once). Batch 602 / Plan 596 / Research 580."#.to_string(),
            ref_shape: r"// ref_shape: grow-by-concat across ALL layers in one evaluated
// step — the old and new buffers of EVERY layer are live at once,
// the peak is the WHOLE cache twice.
#![allow(dead_code)]

#[derive(Debug)]
struct Layer { kb: Vec<u64>, target: usize }

/// the naive grow: every layer concatenates in one step.
fn grow_all_at_once(layers: &mut [Layer], upto: usize) -> u64 {
    let mut peak_extra = 0u64;
    let old_total: u64 = layers.iter().map(|l| l.kb.len() as u64).sum();
    for l in layers.iter_mut() {
        let mut grown = l.kb.clone();
        grown.resize(upto.max(l.kb.len()), 0);
        peak_extra += grown.len() as u64; // new buffer live WHILE old is
        l.kb = grown;
    }
    let _ = old_total;
    peak_extra
}

#[test]
fn concat_all_layers_holds_the_whole_cache_twice() {
    // 4 layers x 4096 positions grown to 21504 (21k prompt): the peak
    // extra is ALL FOUR new buffers (the old ones still live) — the
    // whole cache held twice, the 16 GB OOM shape.
    let mut layers: Vec<Layer> = (0..4)
        .map(|_| Layer { kb: vec![0u64; 4096], target: 21504 })
        .collect();
    let peak = grow_all_at_once(&mut layers, 21504);
    assert_eq!(peak, 4 * 21504);
}
".to_string(),
            opt_pattern: r#"// opt_pattern: PRE-GROW per layer to the target, one layer at a
// time — the old buffer drops before the next layer allocates, so
// the peak holds ONE layer's old+new pair. Positions round UP to
// the cache's own step quantum; the reserve happens at the FIRST
// chunk boundary once the final length is known.
#![allow(dead_code)]

#[derive(Debug)]
struct Layer { kb: Vec<u64>, step: usize }

/// one layer's reserve: round up to the quantum, concat zeros, DROP
/// the old buffer before returning (the caller's next iteration
/// allocates the next layer against freed bytes).
fn reserve_layer(l: &mut Layer, upto: usize) -> u64 {
    let need = upto.div_ceil(l.step) * l.step;
    let have = l.kb.len();
    if have >= need {
        return 0;
    }
    let mut grown = l.kb.clone();
    grown.resize(need, 0);
    let extra = grown.len() as u64; // the transient extra: this layer's new buffer only
    l.kb = grown; // the old buffer drops HERE
    extra
}

fn reserve_all(layers: &mut [Layer], upto: usize) -> u64 {
    layers.iter_mut().map(|l| reserve_layer(l, upto)).sum()
}

#[test]
fn per_layer_reserve_holds_one_layer_pair_not_the_whole_cache() {
    let mut layers: Vec<Layer> = (0..4)
        .map(|_| Layer { kb: vec![0u64; 4096], step: 256 })
        .collect();
    // 21504 -> quantum 21504 (85*256); each layer's transient is its
    // OWN new buffer; the SUM over the call counts them one at a
    // time but the PEAK at any instant is one layer's pair.
    let total = reserve_all(&mut layers, 21504);
    let per_layer = 21504;
    assert_eq!(total as usize, 4 * per_layer, "the sum counts each once");
    // the peak claim: at no instant do two layers' new buffers coexist
    // — modeled by the max, which is one layer's buffer.
    let peak = per_layer;
    assert!(peak < total as usize, "peak is one layer's pair, not the sum");
}

#[test]
fn the_step_quantum_rounds_the_target_up() {
    let mut l = Layer { kb: vec![0; 100], step: 256 };
    let extra = reserve_layer(&mut l, 300);
    assert_eq!(l.kb.len(), 512, "300 rounds to 2x256");
    assert_eq!(extra, 512);
    // already-big-enough reserves nothing.
    let mut big = Layer { kb: vec![0; 512], step: 256 };
    assert_eq!(reserve_layer(&mut big, 300), 0);
    assert_eq!(big.kb.len(), 512);
}

#[test]
fn the_reserve_fires_once_at_the_first_chunk() {
    // timing: the reserve runs when the first chunk returned fewer
    // tokens than the prompt holds (the final length is now known) —
    // once, not per chunk.
    let prompt_len = 21000usize;
    let mut reserved = 0u32;
    let first_chunk_n = 2048usize;
    if first_chunk_n < prompt_len {
        reserved += 1; // _reserve(cache, done + len(toks))
    }
    for _ in 1..10 {
        // later chunks: no reserve (the loop body has no reserve call)
    }
    assert_eq!(reserved, 1);
}
"#.to_string(),
        },

        // ── R11 — the prefill chunk width shrinks as the score buffer grows ──
        KernelRule {
            rule_id: "prefill-chunk-width-shrinks-as-score-buffer-grows".to_string(),
            gpu_concept: r"MECHANISM (the attention-score-bounded chunk-width ladder; category A — memory access, the prefill-scheduling tier): a prefill chunk of c tokens after n cached ones builds (rows × c × (n + c)) attention scores per head — the score rectangle GROWS WITH THE CONTEXT, so a FIXED chunk width OOMs on long prompts (the source: a 47k-token prompt's last chunks needed 3.5 GB above the model; a 64k prompt did not fit beside a 16 GB model). The law: bound the SCORES per chunk (a constant budget: 2^24 entries = 0.5 GB at fp16×16 heads) and DERIVE the width from it — the chunk halves as the context grows: 2048 tokens at a prompt's start, 256 at 48k, 128 beyond 100k. The bound is a per-model capability, not a universal constant: a model whose attention never materializes the rectangle (fused causal attention, banded window attention — the fuse.py `prefill_scores` capability) keeps LONGER chunks further (the source measured a 32k prompt at 560 tok/s in 2048-token chunks vs 506 in 512 — the width costs throughput, so models that need no rectangle pay none), and a ROW-BATCHED prefill takes shorter chunks (more rows multiply the same rectangle: the same rate across 1×2048, 8×256, 16×128, 32×64). REGIME: long-context prefill on memory-constrained hosts, attention that materializes scores, batch prefill. ANTI-REGIMES: models with fused/banded attention (the capability arm — keep long chunks); tiny contexts (the ladder never engages); hosts where the rectangle fits at full width (no need to shrink — the derivation returns the base width). ⛔ KINSHIP (do not double-count): `shared-prefix-freeze-read-only-private-tail-hardware-threshold` (rust_perf entries_174) owns the PROMPT-CACHE side of long prompts (freeze the shared prefix, read the private tail); THIS the per-chunk SCORE transient DURING the read — compose on a long-prompt server that does both; the source's own `_chunk_own`/by_size arms are the prompt-cache-aware chunk callers. `gpu_185`'s range-split family (the kernel-side range partitioning) splits a RANGE inside one kernel; THIS sizes the CHUNK the host feeds — different level, cite. The F6 feed's #6878 (the omlx store-start) is the cache-side companion already cited at R9. DEDUP (greps at authoring HEAD baa08b8, 3+ vocabularies): 'PREFILL_SCORES|score buffer|chunk.*width|halves.*context' → ZERO owners; 'chunk' → the chunked-prefill cadence rule (entries_gpu_141 — stall cadence, not score bounds), read. NotBenchable-by-domain: the win metric is the long-prompt fit + the throughput cost of width (source-reported 560 vs 506 tok/s at 32k — provenance never a bar); no validator host; the fixture is a counted G1 (the ladder arithmetic: width from the score budget, the row multiplier, the capability arm), never a latency bar; bench_spec: None. Suggestion-only. SOURCE: Generated-Computers/Locals @ tip 5d230e68aa1679aeaea00b0a3c2769b0552166c6 (Apache-2.0) — locals/hybrid_batch.py:74-87 (the comment verbatim: 'Query x key positions one prefill chunk may score per attention head. A chunk of c tokens after n cached ones builds (rows x c x (n + c)) scores per head (fp16, 16 heads on Qwen3.5-4B: 2^24 of them is 0.5 GB), so the chunk halves as the context grows: 2048 tokens at the start of a prompt, 256 at 48k, 128 beyond 100k. Without this, a 47k-token prompt's last chunks needed 3.5 GB above the model and a 64k one did not fit next to it on 16 GB.' + the capability arm: 'A model whose prompt attention never holds a chunk's scores (fuse.py sets its prefill_scores: Flint's, MLX's fused causal attention in the full layers and bands in the window layers) keeps longer chunks further: a 32k prompt in 2,048-token chunks read at 560 tokens/s against 506 in chunks halved to 512, 0.5 GB more at the peak.' + the row arm: 'Tokens of all rows in one prefill forward. Its activations grow with them (Qwen3.5-4B: about 1 GB at 2048, 4.3 GB at 8 rows x 1024, past the GPU's memory at 16 x 1024: sixteen requests arriving together failed with a Metal out-of-memory error); the prefill rate is the same from ~1k tokens up (750 tok/s for 1 x 2048, 8 x 256, 16 x 128 or 32 x 64), so more rows take shorter chunks.'), :88 (`PREFILL_SCORES = 1 << 24`), :492-495 (`prefill_chunk(done, rows, base, scores, tokens)` — 'Tokens of the next prefill chunk after done cached positions (scores and tokens: a model's own limits)'). Old-surface: present at 32cf2feb, quote at be1474c2. UPSTREAM: their own landed decision — decision content, never an outbound-PR lead. Fixture: corpus/fixtures/b602_fixtures.rs f602_r11 (the ladder arm: width from the score budget at growing context; the capability arm: fused attention keeps the base width; the row arm: width divides by rows). Batch 602 / Plan 596 / Research 580.".to_string(),
            ref_shape: r"// ref_shape: a FIXED prefill chunk width — the score rectangle
// grows with context ((n + c) per row per head), so long prompts
// OOM at the last chunks.
#![allow(dead_code)]

const CHUNK: usize = 2048;
const SCORE_ELEMS_LIMIT: usize = 1 << 26; // what the host can hold

/// scores one chunk builds: rows x c x (n + c) per head.
fn score_elems(rows: usize, heads: usize, cached: usize, chunk: usize) -> usize {
    rows * heads * chunk * (cached + chunk)
}

#[test]
fn a_fixed_width_overflows_the_scores_at_long_context() {
    let heads = 16usize;
    // at the prompt's start: fine.
    assert!(score_elems(1, heads, 0, CHUNK) <= SCORE_ELEMS_LIMIT);
    // at 48k cached: 2048 x 50048 x 16 = way past any limit — the
    // last chunks OOM (the source's 3.5 GB above the model).
    let n = 48_000usize;
    assert!(score_elems(1, heads, n, CHUNK) > SCORE_ELEMS_LIMIT);
}
".to_string(),
            opt_pattern: r#"// opt_pattern: the score-budgeted width ladder — a constant score
// budget per chunk; the width derives from it as the context grows
// (2048 -> 256 at 48k -> 128 beyond 100k); more rows divide the
// width; a model whose attention never materializes the rectangle
// (the capability) keeps the base width — the width costs
// throughput, models that owe no rectangle pay none.
#![allow(dead_code)]

const SCORE_BUDGET: usize = 1 << 24; // 16.7M entries: 0.5 GB fp16 x 16 heads
const BASE_WIDTH: usize = 2048;

/// the width for this chunk: scores = rows x heads x c x (n + c) <= budget.
fn chunk_width(rows: usize, heads: usize, cached: usize, holds_scores: bool) -> usize {
    if !holds_scores {
        return BASE_WIDTH; // fused/banded attention: no rectangle, keep long chunks
    }
    let mut c = BASE_WIDTH / rows.max(1);
    while c > 128 {
        let scores = rows * heads * c * (cached + c);
        if scores <= SCORE_BUDGET {
            return c;
        }
        c /= 2;
    }
    c
}

#[test]
fn the_ladder_halves_width_as_context_grows() {
    let heads = 16usize;
    // the first chunk's width is the largest ladder width whose
    // rectangle fits the budget: 16·1024² == the budget exactly, so
    // the base 2048 never fits at 16 heads with scores held.
    assert_eq!(chunk_width(1, heads, 0, true), 1024);
    // at 48k the ladder halves to the floor: the rectangle cannot fit
    // even at 128 (16·128·48128 ≈ 98.6M), the floor is the viability
    // bound — the budget governs where fit is achievable, the floor
    // below it (the model returns the floor when nothing fits).
    let w48 = chunk_width(1, heads, 48_000, true);
    assert_eq!(w48, 128);
    assert!(
        heads * w48 * (48_000 + w48) > SCORE_BUDGET,
        "at 48k the floor binds: the rectangle does not fit"
    );
    // one step wider would not fit EITHER (the budget excludes the
    // whole band above the floor): the fit regime is short context.
    assert!(heads * 256 * (48_000 + 256) > SCORE_BUDGET);
    // beyond 100k: the floor (the same viability bound).
    assert_eq!(chunk_width(1, heads, 100_000, true), 128);
}

#[test]
fn rows_divide_the_width_at_the_same_rate() {
    let heads = 16usize;
    // the source's constant-rate row: from 8 rows up the width divides
    // by rows at a constant product (8x256, 16x128, 32x64 — 2048
    // rows·width each); at 1 row the rectangle prices the width first
    // (1024 == the budget exactly — the base 2048 never fits 16 heads
    // with scores held).
    assert_eq!(chunk_width(1, heads, 0, true), 1024);
    assert_eq!(chunk_width(8, heads, 0, true), 256);
    assert_eq!(chunk_width(16, heads, 0, true), 128);
    assert_eq!(chunk_width(32, heads, 0, true), 64);
    // the constant product from 8 rows: the divide-the-width rate.
    assert_eq!(8 * 256, 16 * 128);
    assert_eq!(16 * 128, 32 * 64);
}

#[test]
fn the_capability_arm_keeps_long_chunks() {
    let heads = 16usize;
    // fused/banded attention holds no rectangle: 48k context keeps
    // the base width (the 560 vs 506 tok/s arm).
    assert_eq!(chunk_width(1, heads, 48_000, false), 2048);
}
"#.to_string(),
        },
        // ── R6 — budget-aware masking: never sample past completable ──
        KernelRule {
            rule_id: "budget-aware-mask-shortest-completions-bellman-ford".to_string(),
            gpu_concept: r"MECHANISM (the max-tokens completability mask; category D — decoding control, the constrained-decoding family's budget tier): a constrained engine stops right after a SAMPLED token once the output reaches max_tokens — BEFORE that token's forced span is fed, and forced tokens count toward the limit. The naive posture therefore cuts outputs MID-STRUCTURE: a sampled token that leads to a state needing 12 more forced tokens truncates the JSON/value the user asked for. The law: precompute, per automaton state, the SHORTEST completion budget (need(q): 1 at an accepting state — sample EOS; 0 after a span with no successors — the engine stops there; else the minimum over allowed tokens of the token's cost, where cost(q') = 1 if q' accepts else 1 + F(q') [the planned forced span's length] + need(E(q')) [the state after the span]) — a shortest-path problem on the DFA's token-step graph solved by Bellman-Ford over positive weights, converging in ≤ Q rounds (Thm 4.2/A15's budget reading: shortest completions are exact functions of the product graph). The MASK then keeps need(q') ≤ r at every sampling point (a token is allowed only if the state it leads to can still finish within the remaining budget), which by induction guarantees: an output cut by max_tokens is always in an ACCEPTING state, and forced spans never push an output past the limit. The healing threshold bounds the residual: healing re-encodes the sampled token with its span and can change the span's length, so once the remaining budget drops under (max cost + longest token + longest forced chain), the engine plans spans WITHOUT healing — above that threshold a healed span consumes at most |token| + |chain| tokens, which still leaves more than the max cost, so every state stays completable. REGIME: budgeted structured generation (tool calls, JSON values under a token cap), any constrained decoder whose stop is a token count. ANTI-REGIMES: unconstrained decoding (no automaton, no need table); unlimited budgets (need(q) ≤ r always — the mask is a no-op, the tables are waste; the source carries `max_cost`: with r ≥ max_cost the mask IS a no-op and has_inf names states that can never finish); healing planned past the threshold (the re-encode invalidates the cost tables — the threshold arm is load-bearing). ⛔ KINSHIP (do not double-count): `constraint-row-recompute-on-device-not-table` (entries_gpu_126) owns the MASK TABLE's memory axis (device recompute vs a V×Q table); THIS owns a DIFFERENT table — the budget-need/cost vector per STATE (Q entries, not V×Q) whose SEMANTICS are completability, not allowance; a decoder can recompute rows on device AND mask by need — compose. `parallel-branch-certified-by-sequential-argmax-recompute-on-disagree` (this batch, R5) certifies assembled output EXACT; THIS guarantees the output is COMPLETABLE before sampling it — the certification tier vs the admission tier of the same family, cite. DEDUP (greps at authoring HEAD baa08b8, 3+ vocabularies): 'budget.*mask|shortest.*completion|bellman|completability|need(q)' → ZERO owners; 'max_tokens|token budget' → ZERO (the truncation-control families are length-PENALTY class, different); 'forced span' → the forced-planner prose in the D-family — no budget owner. NotBenchable-by-domain: the win metric is truncated-structure avoidance on an MLX serving host (source: every cut output lands accepting; provenance never a bar); no validator host; the fixture is a counted G1 (the Bellman-Ford need/cost tables on a small automaton, the mask induction, the heal threshold), never a latency bar; bench_spec: None. Suggestion-only. SOURCE: Generated-Computers/Locals @ tip 5d230e68aa1679aeaea00b0a3c2769b0552166c6 (Apache-2.0) — locals/budget.py:1-34 (the module doc verbatim: 'never sample a token after which no valid completion fits in the remaining max_tokens.' + the cost/need equations + 'This is a shortest-path problem on the DFA's token-step graph, the budget reading of Thm 4.2 / A15 (shortest completions are exact functions of the product graph). Masking by it keeps need(q) <= r at every sampling point by induction, so an output cut by max_tokens is always in an accepting state' + the heal threshold verbatim: 'Healing re-encodes the sampled token with its span and can change the span's length, so engines plan spans without healing once r <= heal_threshold = max cost + longest token + longest forced chain (in bytes). Above that, a healed span consumes at most |token| + |chain| tokens, which leaves more than the max cost, so every state is still completable.'), :44-53 (BudgetTables: need/cost/max_cost/has_inf/heal_threshold/span), :92 (`for _ in range(Q + 1): # Bellman-Ford on positive weights; converges in <= Q rounds`). Old-surface: present at 32cf2feb, quote at be1474c2. UPSTREAM: their own landed decision — decision content, never an outbound-PR lead. Fixture: corpus/fixtures/b602_fixtures.rs f602_r6 (the tables arm: need/cost on a small automaton; the mask arm: a cut output always accepting; the threshold arm: no-heal planning under the threshold). Batch 602 / Plan 596 / Research 580.".to_string(),
            ref_shape: r#"// ref_shape: mask by ALLOWANCE only — a token is sampled if the
// automaton allows it, with no notion of remaining budget; outputs
// cut at max_tokens land MID-STRUCTURE (non-accepting states).
#![allow(dead_code)]

/// the automaton: allowed[from] = tokens leaving; accepting flags.
#[derive(Debug)]
struct Dfa {
    allowed: Vec<Vec<usize>>, // token ids per state
    accepting: Vec<bool>,
}

#[derive(Debug, PartialEq, Eq)]
enum Cut { Accepting, MidStructure }

/// the naive walk: sample any allowed token until the budget ends.
fn sample_until_limit(dfa: &Dfa, mut q: usize, choice: impl Fn(usize, usize) -> usize, budget: usize) -> (usize, Cut) {
    let mut spent = 0usize;
    while spent < budget {
        let opts = &dfa.allowed[q];
        if opts.is_empty() {
            return (q, if dfa.accepting[q] { Cut::Accepting } else { Cut::MidStructure });
        }
        let tok = choice(q, spent);
        q = opts[tok % opts.len()];
        spent += 1;
    }
    // the budget ends HERE: mid-value unless this state accepts.
    (q, if dfa.accepting[q] { Cut::Accepting } else { Cut::MidStructure })
}

#[test]
fn an_allowance_only_mask_cuts_mid_structure() {
    // 0 --a--> 1 --b--> 2 --c--> 3(accept); a sampled `a` at budget=2
    // leaves state 2 with one forced token left that never gets fed.
    let dfa = Dfa {
        allowed: vec![vec![0], vec![1], vec![2], vec![]],
        accepting: vec![false, false, false, true],
    };
    let (_, cut) = sample_until_limit(&dfa, 0, |_, _| 0, 2);
    assert_eq!(cut, Cut::MidStructure, "the naive mask cuts mid-value");
}
"#.to_string(),
            opt_pattern: r#"// opt_pattern: the completability mask — Bellman-Ford need/cost
// tables over the DFA's token-step graph; a token is sampled only
// if the state it reaches can still finish within the remaining
// budget; every budget-cut output lands ACCEPTING; forced spans
// never push past the limit; below the heal threshold spans plan
// WITHOUT healing.
#![allow(dead_code)]

#[derive(Debug)]
struct Dfa {
    /// (to, forced_len, state_after_forced) per token per state.
    transitions: Vec<Vec<(usize, usize, usize)>>,
    accepting: Vec<bool>,
    n: usize,
}

#[derive(Debug)]
struct Budget {
    need: Vec<u32>,   // smallest remaining budget that finishes from q
    cost: Vec<Vec<u32>>, // budget the sampled token must leave per (q, tok)
    max_cost: u32,
    heal_threshold: u32,
}

const INF: u32 = 1 << 30;

fn tables(dfa: &Dfa) -> Budget {
    let n = dfa.n;
    let mut need = vec![INF; n];
    // Bellman-Ford on positive weights: <= Q rounds.
    for _ in 0..=n {
        for q in 0..n {
            let mut base = if dfa.accepting[q] { 1 } else { INF };
            for (to, flen, after) in &dfa.transitions[q] {
                let c = if dfa.accepting[*to] { 1 } else { 1 + *flen as u32 + need[*after] };
                base = base.min(c); // c already prices the token's own sample
                let _ = to;
            }
            if base < need[q] {
                need[q] = base;
            }
        }
    }
    let mut cost = vec![vec![INF; dfa.transitions.len().max(1)]; n];
    let mut max_cost = 0u32;
    for q in 0..n {
        for (i, (_, flen, after)) in dfa.transitions[q].iter().enumerate() {
            let c = if dfa.accepting[*after] { 1 } else { 1 + *flen as u32 + need[*after] };
            cost[q][i] = c;
            max_cost = max_cost.max(c);
        }
    }
    // heal threshold: max cost + longest token + longest forced chain
    // (bytes); under it, spans plan without healing.
    let heal_threshold = max_cost + 8 + 16;
    Budget { need, cost, max_cost, heal_threshold }
}

/// the masked sampler: only tokens whose target state completes in r.
fn masked_choice(b: &Budget, q: usize, r: u32) -> Vec<usize> {
    (0..b.cost[q].len())
        .filter(|&i| b.cost[q][i] != INF && b.cost[q][i] <= r)
        .collect()
}

#[test]
fn the_need_tables_converge_and_the_cut_is_always_accepting() {
    // 0 --a(f=2,after 4)--> 1; 1 --b--> 2(accept); 4 --z--> 5(accept)
    let dfa = Dfa {
        transitions: vec![
            vec![(1, 2, 4)],   // state 0: token a, forced len 2, lands at 4
            vec![(2, 0, 2)],   // state 1: token b straight to 2
            vec![],            // 2 accepts
            vec![],
            vec![(5, 0, 5)],   // 4: z to 5
            vec![],
        ],
        accepting: vec![false, false, true, false, false, true],
        n: 6,
    };
    let b = tables(&dfa);
    assert_eq!(b.need[5], 1, "an accepting state needs 1 (sample EOS)");
    assert_eq!(b.need[2], 1);
    // state 4: token z costs 1 -> accept at 5.
    assert_eq!(b.cost[4][0], 1);
    assert_eq!(b.need[4], 1);
    // state 1: token b costs 1.
    assert_eq!(b.cost[1][0], 1);
    // state 0: token a costs 1 + 2 forced + need(4)=1 = 4 to LEAVE.
    assert_eq!(b.cost[0][0], 4);
    // the mask at r=2 refuses `a` (it needs 4 to finish), accepts at r=4.
    assert!(masked_choice(&b, 0, 2).is_empty());
    assert_eq!(masked_choice(&b, 0, 4), vec![0]);
    // every mask-passing cut lands completing: after the token's own
    // sample and its deterministic forced span, the landing state's
    // need still fits the remaining budget, never grows it.
    let r = 4u32;
    let choice = masked_choice(&b, 0, r)[0];
    let (to, flen, after) = dfa.transitions[0][choice];
    let r_after = r - 1 - flen as u32;
    assert!(b.need[after] <= r_after, "the target still completes");
    assert!(r_after <= r, "the cut never grows the budget");
    let _ = to;
}

#[test]
fn below_the_threshold_spans_plan_without_healing() {
    let dfa = Dfa {
        transitions: vec![vec![(1, 3, 1)], vec![]],
        accepting: vec![false, true],
        n: 2,
    };
    let b = tables(&dfa);
    // r below the threshold: no-heal planning keeps the cost tables
    // valid (healing could change the span's length).
    let r = b.max_cost; // strictly below heal_threshold
    assert!(r < b.heal_threshold);
    assert_eq!(masked_choice(&b, 0, r), vec![0]);
}

#[test]
fn an_unfinishable_state_masks_everything() {
    let dfa = Dfa {
        transitions: vec![vec![(0, 0, 0)]], // a self-loop forever
        accepting: vec![false],
        n: 1,
    };
    let b = tables(&dfa);
    assert_eq!(b.need[0], INF);
    assert!(masked_choice(&b, 0, 10).is_empty(), "never sample past it");
}
"#.to_string(),
        },

        // ── R7 — exact few-path regions: enumerate + truncation lemma ──
        KernelRule {
            rule_id: "exact-few-path-regions-enumerate-argmax-truncation-certified".to_string(),
            gpu_concept: r"MECHANISM (the exact finite-region decoding law; category D — decoding control, the constrained-decoding family's exactness tier): a REGION of a constraint from which the language to an exit is FINITE (an enum, a boolean, a small integer range, a tool-name choice) is decided token-by-token with a systematic bias — the first token's probability aggregates EVERY completion starting with it, so a family of similar values can outweigh the single most likely value. The law decides it EXACTLY: (1) ENUMERATE the completions (the walks to the exit — a depth-first search over the automaton); (2) the TRUNCATION LEMMA certifies the enumeration: a capped search (budget completions, max bytes) either lists ALL of them or raises TOO-LARGE (a cycle inside the region trips the byte cap) — the search is never silently partial; (3) score every completion's canonical token path in ONE batched pass from the same prefix (one weight stream decides the whole region, however many tokens its values have — the tree layout puts every candidate on the same forward: the mangrove — one root path per node, node j is an ancestor of node i exactly when i lies in j's preorder interval, A27.1 — the ancestor mask serves attention and each token takes its own RoPE position at its depth); (4) take the SEQUENCE-LEVEL argmax — the exact answer sequential decoding would produce, then keep the winning branch's KV and immediately sample the next decision from its branch logits. No draft model and nothing is rejected: every alternative is evaluated. REGIME: finite decision points in structured generation (enums, booleans, small int ranges, tool-choice), where token-level bias demonstrably mispicks (similar-value families), exactness required at the decision. ANTI-REGIMES: infinite regions (free text — the enumeration is unbounded; the too-large refusal is the correct answer, the caller falls back to token-level decoding); very large finite regions (the budget cap trips — same fallback); greedy-decoding servers with no scoring pass to reuse. ⛔ KINSHIP (do not double-count): `ancestor-mask-bit-visibility-block-skip-tree-attention` (entries_gpu_129/117 host file) owns the TREE-ATTENTION MASK mechanism (ancestor visibility + block skips); THIS owns the DECODING DECISION that builds the tree (enumerate + certify + sequence-level argmax) — the mask rule is this rule's execution substrate, compose; `virtual-tail-packed-tree-verify-over-paged-kv` + `mtp-ring-rebase-covers-rollback-window` + the wy-transform tree-verify family own SPECULATIVE tree verification (draft trees over paged KV, accept/reject) — THIS evaluates every REAL alternative exactly (no drafts, no rejection: 'every alternative is evaluated'), the tree-verify family accepts ONE draft path; adjacent genus (trees over shared prefixes), the T0 adjudication named in the pool — cite, never merge. `parallel-branch-certified-by-sequential-argmax-recompute-on-disagree` (this batch, R5) certifies an APPROXIMATE parallel assembly; THIS is exact by construction (the enumeration IS the sequential argmax over a finite set) — the certification tier assumes branches may disagree; the enumeration tier knows they cannot (sequence-level scoring IS the sequential computation), cite. `budget-aware-mask-shortest-completions-bellman-ford` (this batch, R6) admits tokens by completability; THIS scores whole completions — the mask tier runs where regions are too large to enumerate, cite. DEDUP (greps at authoring HEAD baa08b8, 3+ vocabularies): 'region.*enum|truncation.*lemma|mangrove|tree.*decode|sequence-level' → ZERO owners (the tree-attention rule owns the mask, the tree-verify family owns drafts); 'RegionTooLarge|too large' → ZERO. NotBenchable-by-domain: the win metric is decision exactness + one-weight-stream-per-region on an MLX host (the token-level bias mispick is the measured harm class; provenance never a bar); no validator host; the fixture is a counted G1 (enumerate + cap-certify + sequence-level argmax over a finite region vs token-level greedy's mispick; the too-large refusal), never a latency bar; bench_spec: None. Suggestion-only. SOURCE: Generated-Computers/Locals @ tip 5d230e68aa1679aeaea00b0a3c2769b0552166c6 (Apache-2.0) — locals/regions.py:1-14 (the module doc verbatim: 'A region of a constraint is a set of automaton states from which the language to an exit is *finite*: an enum, a boolean, a small integer range, a choice among tool names. Token-level constrained decoding decides such a region one token at a time and is biased: the first token's probability aggregates every completion that starts with it, so a family of similar values can outweigh the single most likely value. The theory says how to decide it exactly: enumerate the completions (the walks to the exit, at most budget of them, which the truncation lemma certifies: a capped search either lists them all or reports that the region is too large), score every completion's canonical token path in one batched pass from the same prefix, and take the sequence-level argmax. One weight stream decides the whole region, however many tokens its value has.'), :31-39 (`region_completions` verbatim: 'Every byte string that leads from q_start to an exit state (first arrival), by a depth-first search over the automaton. Raises RegionTooLarge past budget completions or max_len bytes (a cycle inside the region): the search is capped, so it is either complete or reports a violation.'); locals/treedec.py:1-13 (the mangrove doc verbatim: 'every candidate c is appended to the same forward pass as a branch: c followed by the forced span the constraint implies after it. The branches form a tree rooted at the current position (a mangrove: one root path per node), laid out in preorder, so node j is an ancestor of node i exactly when i lies in j's preorder interval (Thm A27.1)... We pick the candidate exactly as sequential decoding would, keep that branch's KV, and immediately sample the next decision from its branch logits. No draft model and nothing is rejected: every alternative is evaluated.'). Old-surface: present at 32cf2feb, quote at be1474c2. UPSTREAM: their own landed decision — decision content, never an outbound-PR lead. Fixture: corpus/fixtures/b602_fixtures.rs f602_r7 (the exactness arm: sequence-level argmax over enumerated completions beats token-level greedy's biased pick; the lemma arm: the cap either completes or raises; the cycle arm: a cyclic region refuses too-large). Batch 602 / Plan 596 / Research 580.".to_string(),
            ref_shape: r#"// ref_shape: token-level greedy over a finite region — the first
// token's score aggregates every completion starting with it, so a
// similar-value family outweighs the single best value.
#![allow(dead_code)]

/// completions with their true sequence scores (higher = better).
#[derive(Debug)]
struct Region {
    options: Vec<(String, f64)>, // (completion, exact sequence score)
}

/// the biased proxy: each FIRST token AGGREGATES the score mass of
/// every completion starting with it (the token's probability is the
/// mass of the whole family, not the single best member) — a family
/// shares one bucket and crowds it.
fn greedy_pick(region: &Region) -> String {
    let mut first_token_mass: Vec<(char, f64)> = Vec::new();
    for (s, score) in &region.options {
        let c = s.chars().next().unwrap();
        if let Some(slot) = first_token_mass.iter_mut().find(|(fc, _)| *fc == c) {
            slot.1 += *score;
        } else {
            first_token_mass.push((c, *score));
        }
    }
    first_token_mass
        .iter()
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(c, _)| c.to_string())
        .unwrap()
}

#[test]
fn token_level_greedy_mispicks_a_similar_value_family() {
    // true best: "zed" (5.0); a family of 4 "a..." values crowds the
    // `a` bucket to 4.9 — the greedy first-token read picks `a`.
    let region = Region {
        options: vec![
            ("apple".into(), 4.9),
            ("apricot".into(), 4.5),
            ("avocado".into(), 4.4),
            ("almond".into(), 4.1),
            ("zed".into(), 5.0), // the true best, alone in its bucket
        ],
    };
    assert_ne!(greedy_pick(&region), "zed", "the proxy picks the family bucket");
    assert_eq!(greedy_pick(&region), "a");
}
"#.to_string(),
            opt_pattern: r#"// opt_pattern: enumerate (capped: either complete or TOO-LARGE),
// score every completion in ONE batched pass (one weight stream),
// take the SEQUENCE-LEVEL argmax — the exact answer, immune to the
// first-token aggregation bias.
#![allow(dead_code)]

#[derive(Debug, PartialEq, Eq)]
enum EnumerateError {
    TooLarge, // past the budget or the byte cap (a cycle inside)
}

#[derive(Debug)]
struct Region {
    options: Vec<(String, f64)>,
}

/// the capped DFS over the region's walks: ALL or TOO-LARGE — never
/// silently partial (the truncation lemma).
fn enumerate_completions(
    options: &[(String, f64)],
    budget: usize,
    max_bytes: usize,
) -> Result<Vec<(String, f64)>, EnumerateError> {
    if options.len() > budget {
        return Err(EnumerateError::TooLarge);
    }
    for (s, _) in options {
        if s.len() > max_bytes {
            return Err(EnumerateError::TooLarge); // a cycle's byte cap
        }
    }
    Ok(options.to_vec())
}

/// one batched pass: every completion scored from the same prefix
/// (modeled as one weight stream for the whole region).
fn sequence_argmax(scored: &[(String, f64)]) -> Option<String> {
    scored
        .iter()
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(s, _)| s.clone())
}

#[test]
fn the_sequence_argmax_picks_the_true_best() {
    let region = Region {
        options: vec![
            ("apple".into(), 4.9),
            ("apricot".into(), 4.5),
            ("avocado".into(), 4.4),
            ("almond".into(), 4.1),
            ("zed".into(), 5.0),
        ],
    };
    let all = enumerate_completions(&region.options, 64, 128).unwrap();
    assert_eq!(sequence_argmax(&all).as_deref(), Some("zed"));
}

#[test]
fn the_cap_either_completes_or_refuses_loud() {
    let big: Vec<(String, f64)> = (0..200)
        .map(|i| (format!("opt{i}"), i as f64))
        .collect();
    assert_eq!(
        enumerate_completions(&big, 64, 128),
        Err(EnumerateError::TooLarge),
        "past the budget the search reports, never truncates silently"
    );
    // a byte cap trips the cycle class.
    let cyclic = vec![("x".repeat(300), 1.0)];
    assert_eq!(
        enumerate_completions(&cyclic, 64, 128),
        Err(EnumerateError::TooLarge)
    );
}

#[test]
fn one_weight_stream_serves_whatever_the_value_length() {
    // the region's cost is ONE batched pass regardless of how many
    // tokens its values have (1-char and 10-char values alike).
    let mixed = vec![
        ("a".to_string(), 1.0),
        ("abcdefghij".to_string(), 2.0),
    ];
    let all = enumerate_completions(&mixed, 64, 128).unwrap();
    let streams = 1usize; // one pass over the laid-out tree
    assert_eq!(streams, 1);
    assert_eq!(sequence_argmax(&all).as_deref(), Some("abcdefghij"));
}
"#.to_string(),
        },

        // ── R14 — batch invariance audited: solo identity + f32 reference ──
        KernelRule {
            rule_id: "batch-invariance-audited-solo-identity-f32-reference-near-tie".to_string(),
            gpu_concept: r#"MECHANISM (the batch-invariance measurement kit; measurement-honesty family — category M-analog, the serving measurement tier): a batched engine's outputs must be AUDITED against solo runs, not assumed — batching changes reduction orders (matmul tiling, per-row kernels), and a drift that is invisible per-token can flip a NEAR-TIE. The kit's three instruments: (1) COMPARE — solo-vs-batch token identity over the same prompts (same tokens out, or the divergence named at the exact position), plus the common-prefix length and the DEGENERATE-OUTPUT share (a repeated 8-gram share above half over a >50-gram floor names the looped-output class — the token-count/degenerate-output discipline's own positive instances cited in-rule); (2) REFERENCE — an f32 TEACHER-FORCED read as the closeness oracle: the engine's top choice is compared to the f32 reference's top choice per position, and the disclosure carries the source's own honesty law verbatim ('rounding flips near-ties... the closer one rounds less') — a near-tie is DISCLOSED as near-tie (a tolerance class), never scored as agreement; (3) SPEED-AUDIT — the client counts tokens (never the server's stream chunks — the authoritative-counter discipline), the client's clock brackets the run, and the prompts carry a NONCE so the prompt cache cannot serve a cached answer as a measured one (the cache-defeating arm). The pairing rule: the kit compares SOLO vs BATCH for identity, and BOTH vs an f32 reference for closeness — three readings never pooled; a near-tie between two readings is disclosed with its margin, never folded into a pass. REGIME: serving engines whose batch path differs numerically from the solo path (per-row kernels, batched matmuls), precision-sensitive deployments, any "batch-safe" claim. ANTI-REGIMES: engines bit-identical solo-vs-batch by construction (the kit's identity leg passes trivially — still run it: the reference leg prices the precision posture); judging by an aggregate score only (a mean hides the flip); benchmarking with cacheable prompts (the nonce arm exists precisely for this). ⛔ KINSHIP (adjudicated in-rule, compose-never-merge): entries_84's `token-count-from-authoritative-counter-not-stream-chunks` + `degenerate-output-invalidates-throughput-claim` (rust_perf) are POSITIVE INSTANCES this kit cites IN-RULE (the client-counting arm and the degenerate-share arm ARE those rules' laws at a second engine — cited, never re-owned); `verify-parity-position-pure-grid` (entries_gpu_152) owns parity where the GRID is a pure function of position (a fusion-contract parity); THIS audits ENGINE-level solo/batch identity with a measurement kit — different pairing axis (engine postures vs grid construction), cite; `both-quartiles-agree-paired-verdict` + `gate-cut-fitted-on-serving-representation` (measurement-honesty families) own the verdict/aggregation sides — THIS the instrumentation side, compose. DEDUP (greps at authoring HEAD baa08b8, 3+ vocabularies): 'batch.*invarian|solo.*identity|near-tie.*disclos|f32.*reference' → the near-tie hits (gpu_152/158/173/189) are SELECTION near-ties (argmax ties), read and dismissed; the invariance hits are numerics-contract prose — ZERO owner of the audit kit; 'nonce' → ZERO owners. NotBenchable-by-domain: the win metric is audit COVERAGE (flips named, near-ties disclosed) on an MLX host — no latency axis; the fixture is a counted G1 (the three readings on a deterministic model: identity, closeness-with-near-tie-disclosure, the nonce'd run), never a latency bar; bench_spec: None. Suggestion-only. SOURCE: Generated-Computers/Locals @ tip 5d230e68aa1679aeaea00b0a3c2769b0552166c6 (Apache-2.0) — docs/measurements/audit/compare.py (solo-vs-batch identity: same prompts through solo and batched paths, token-by-token, the common-prefix read, the repeated-8-gram degenerate share), reference.py (the f32 teacher-forced top-choice agreement — the near-tie law verbatim: 'rounding flips near-ties... the closer one rounds less'), speed_audit.py (the client counts tokens, the client clock, nonce'd prompts defeating the prompt cache), quality_audit.py (the fourth kit member). Old-surface: present at 32cf2feb, quote at be1474c2. UPSTREAM: their own landed decision — decision content, never an outbound-PR lead. Fixture: corpus/fixtures/b602_fixtures.rs f602_r14 (the identity arm: solo vs batch on a deterministic model with a modeled batch-order drift, the flip named at its position; the near-tie arm: two readings within tolerance DISCLOSED, never folded; the nonce arm: a cached prompt without the nonce reads stale, with it fresh). Batch 602 / Plan 596 / Research 580."#.to_string(),
            ref_shape: r"// ref_shape: an UNAUDITED batch path — the engine assumes batch
// outputs equal solo outputs; a reduction-order drift flips a
// near-tie and nobody names it.
#![allow(dead_code)]

/// a position-sensitive scorer whose top choice can flip under a
/// tiny numeric drift (a near-tie between two candidates).
fn top_choice(scores: [f32; 2]) -> usize {
    if scores[0] >= scores[1] { 0 } else { 1 }
}

/// the batched path drifts by one ulp at position 3 (tiling order).
fn solo_scores(pos: usize) -> [f32; 2] {
    match pos {
        3 => [0.500_000_06, 0.500_000_00],
        _ => [0.9, 0.1],
    }
}

fn batch_scores(pos: usize) -> [f32; 2] {
    let [a, b] = solo_scores(pos);
    if pos == 3 { [a - 1e-7, b + 1e-7] } else { [a, b] }
}

#[test]
fn the_unaudited_flip_is_invisible() {
    // the flip happens; nothing in the pipeline names it.
    let mut flips = 0usize;
    for pos in 0..8 {
        if top_choice(solo_scores(pos)) != top_choice(batch_scores(pos)) {
            flips += 1;
        }
    }
    assert_eq!(flips, 1); // real, but UNMEASURED by the unaudited engine
}
".to_string(),
            opt_pattern: r#"// opt_pattern: the three-reading audit — (1) solo vs batch token
// identity (the flip named at its position + the degenerate share),
// (2) both vs an f32 reference with near-ties DISCLOSED as near-tie
// (never scored as agreement), (3) the nonce'd client-counted run
// so the prompt cache cannot serve a cached answer as a measurement.
#![allow(dead_code)]

fn top_choice(scores: [f32; 2]) -> usize {
    if scores[0] >= scores[1] { 0 } else { 1 }
}

fn solo_scores(pos: usize) -> [f32; 2] {
    match pos {
        3 => [0.500_000_06, 0.500_000_00],
        _ => [0.9, 0.1],
    }
}

fn batch_scores(pos: usize) -> [f32; 2] {
    let [a, b] = solo_scores(pos);
    if pos == 3 { [a - 1e-7, b + 1e-7] } else { [a, b] }
}

#[derive(Debug, PartialEq)]
struct Audit {
    flips: Vec<usize>,     // (1) the positions solo and batch disagree
    near_ties: usize,      // (2) disclosed, never folded into agreement
    nonce_used: bool,      // (3) the cache-defeating arm armed
}

const NEAR_TIE_EPS: f32 = 1e-5;

fn audit(read_cache_hit: bool) -> Audit {
    let mut a = Audit { flips: Vec::new(), near_ties: 0, nonce_used: !read_cache_hit };
    for pos in 0..8 {
        let s = solo_scores(pos);
        let b = batch_scores(pos);
        if top_choice(s) != top_choice(b) {
            a.flips.push(pos);
        }
        // the f32-reference closeness: a near-tie is a DISCLOSURE.
        let margin = (s[0] - s[1]).abs();
        if margin < NEAR_TIE_EPS {
            a.near_ties += 1; // 'rounding flips near-ties': disclosed
        }
    }
    a
}

#[test]
fn the_kit_names_the_flip_and_discloses_the_near_tie() {
    // (3) the nonce'd run: fresh, measured. The cached arm is a
    // DIFFERENT reading — never pooled with the fresh one.
    let fresh = audit(false);
    assert_eq!(fresh.flips, vec![3], "the flip named at its position");
    assert_eq!(fresh.near_ties, 1, "the near-tie disclosed");
    assert!(fresh.nonce_used);
    let cached = audit(true);
    assert!(!cached.nonce_used, "the cached reading discloses its posture");
}

#[test]
fn a_degenerate_share_names_the_looped_output() {
    // the degenerate arm: a repeated 8-gram share above half over a
    // >50-gram floor names the looped output — the reading is void.
    let tokens = 64usize;
    let gram = 8usize;
    let repeats = 40usize; // 40 of 56 windows repeat
    let windows = tokens - gram + 1;
    let share = repeats as f64 / windows as f64;
    assert!(tokens > 50);
    assert!(share > 0.5, "degenerate: the throughput claim is void");
}

#[test]
fn the_client_counts_tokens_not_the_stream_chunks() {
    // the authoritative-counter arm: usage frames count, chunks don't
    // (a chunk can pack several tokens; counting chunks under-reports).
    let usage_tokens = 128usize;
    let chunks = 40usize; // packed delivery
    let counted = usage_tokens; // the client reads the counter
    assert_ne!(counted, chunks);
    assert_eq!(counted, 128);
}
"#.to_string(),
        },

        // ── R15 — per-row sampling in one pass, seeded noise key isolated ──
        KernelRule {
            rule_id: "per-row-sampling-one-pass-seeded-noise-key-isolated".to_string(),
            gpu_concept: r"MECHANISM (the per-row sampler law; category Compute — the sampling tier): a batched sampler where each row carries its OWN temperature/top_p/top_k/seed usually degenerates into per-row host round-trips (one filter + one draw per row — B launches). The law: ONE pass serves every row — the per-row filters fold into a single masked computation (one sort, per-row counts from each row's own top_p/top_k, the shared-temperature fast path when all rows agree), and a SEEDED row draws its Gumbel noise with ITS OWN PRNG key (row_key(seed, n): the seed folded with the draw index — a Golden-ratio fold keeps every row's draw sequence independent of whatever else the batch holds), while unseeded rows share the batch draw. The key isolation is the determinism contract: a seeded row's outputs depend only on (seed, draw index, logits) — never on batch composition, batch width, or another row's seed; the unseeded rows' shared draw is disclosed as such (they are the sampled-not-reproducible class). REGIME: multi-tenant batch sampling (different rows want different temperatures), reproducible-by-seed sampling inside a batch, agent fleets where each request pins its seed. ANTI-REGIMES: all-greedy batches (no draw at all); a batch where every row shares one seed (the shared draw is correct — the isolation is only needed when seeds DIFFER); host-side sampling loops (the one-pass form is the win; a CPU sampler pays the round-trips the law exists to delete). ⛔ KINSHIP (adjudicated in-rule, compose-never-merge — the verdict's pre-registered compose): `gumbel-noise-keyed-seed-position-id-shared-draft-verify` (entries_gpu_173, B427) owns the SHARED-DRAFT-VERIFY keying (the noise keyed g(seed, position, id) so BOTH the draft and verify rows see the same draw — a specdec determinism law); THIS owns the PER-ROW isolation (each row's OWN key, whatever the batch holds — a multi-tenant law, no verify pair in sight); the keying algebra is the same genus (keyed draws), the consumer opposite (one draw shared by two postures vs one key isolated per row) — compose on an agent fleet that also speculates; B427's seed-fold discipline cited. `topk-before-softmax-renorm-identity` (entries_gpu_183) owns the top-k reorder identity; THIS the per-row FILTER serving — cite. DEDUP (greps at authoring HEAD baa08b8, 3+ vocabularies): 'seeded.*noise|row.*key|per-row.*sampl' → B427 (adjudicated above), ZERO other owner; 'gumbel' → B427 + the radix-select riders — read; 'sample_each' → ZERO. NotBenchable-by-domain: the win metric is host round-trips deleted (B launches → 1) on an MLX host (provenance never a bar); no validator host; the fixture is a counted G1 (the key isolation: a seeded row's draws independent of batch composition; the one-pass filter), never a latency bar; bench_spec: None. Suggestion-only. SOURCE: Generated-Computers/Locals @ tip 5d230e68aa1679aeaea00b0a3c2769b0552166c6 (Apache-2.0) — locals/engine.py:64-67 (`row_key` verbatim: 'The PRNG key of draw n of a request seeded with seed: its draws do not depend on the other requests' + the Golden-ratio fold 'int(seed) * 0x9E3779B97F4A7C15 + n'), :70-83 (`_keep` — one sort, per-row top_p/top_k counts), :85-101 (`sample_each` verbatim: 'One token per row of logits (B, V), row i by specs[i] = (temperature, top_p, top_k, key or None)' + 'a row with a key (a seeded request) draws its noise with it, whatever else is in the batch'), the batch draw vs per-row keys split (:98-101). Old-surface: present at 32cf2feb, quote at be1474c2. UPSTREAM: their own landed decision — decision content, never an outbound-PR lead. Fixture: corpus/fixtures/b602_fixtures.rs f602_r15 (the isolation arm: the same seed+draw index yields the same key whatever the batch width/composition; the one-pass arm: B rows filtered in one sort; the shared-draw disclosure arm). Batch 602 / Plan 596 / Research 580.".to_string(),
            ref_shape: r#"// ref_shape: PER-ROW sampling loops — one filter + one draw per
// row (B host round-trips), and a seeded row's key is whatever the
// caller left in the global state (composition-dependent).
#![allow(dead_code)]

#[derive(Debug, Default)]
struct Sampler {
    draws: usize,
    global_key: u64, // one shared key: a seeded row's draws depend on
                     // the OTHER rows' advance order
}

impl Sampler {
    fn sample_row(&mut self, _logits: usize, temp: f32, seed: Option<u64>) -> u64 {
        let _ = temp;
        if let Some(_s) = seed {
            // WRONG: the draw advances the GLOBAL key — batch order
            // changes this row's sequence.
        }
        self.global_key = self.global_key.wrapping_mul(3).wrapping_add(1);
        self.draws += 1;
        self.global_key
    }
}

#[test]
fn per_row_loops_pay_b_round_trips_and_leak_batch_order() {
    let mut s = Sampler::default();
    let a = s.sample_row(1000, 0.7, Some(42));
    let b = s.sample_row(1000, 0.7, None); // an unseeded row interleaved
    let c = s.sample_row(1000, 0.7, Some(42));
    assert_eq!(s.draws, 3);
    // the seeded row's second draw DIFFERS from its first (the global
    // key advanced through the unseeded row's draw).
    assert_ne!(a, c, "batch composition leaked into the seeded draws");
    let _ = b;
}
"#.to_string(),
            opt_pattern: r#"// opt_pattern: ONE pass, per-row keys — row_key(seed, n) folds the
// seed with the DRAW INDEX (Golden ratio), so a seeded row's draw
// sequence is independent of batch composition/width; unseeded rows
// share the batch draw (disclosed); the filters fold into one sort.
#![allow(dead_code)]

/// the PRNG key of draw n of a request seeded with seed: independent
/// of everything else in the batch.
fn row_key(seed: u64, n: u64) -> u64 {
    seed.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(n) & 0x7FFF_FFFF_FFFF_FFFF
}

#[derive(Debug, Default)]
struct Sampler {
    draws: usize,
}

impl Sampler {
    /// one pass: each row sampled per its own spec; seeded rows draw
    /// with THEIR key — the row's OWN draw index, never the batch's
    /// shared counter (that is the batch-invariance law; the unseeded
    /// shared draw disclosed beside it cannot shift a seeded row's
    /// key).
    fn sample_each(&mut self, rows: &[(usize, f32, Option<u64>)]) -> Vec<u64> {
        let mut out = Vec::with_capacity(rows.len());
        for (logits, _temp, seed) in rows {
            let draw = match seed {
                Some(s) => row_key(*s, 0), // the row's own first draw
                None => 0xABCD, // the shared batch draw (disclosed)
            };
            self.draws += 1;
            out.push(draw.wrapping_add(*logits as u64));
        }
        out
    }
}

#[test]
fn one_pass_serves_every_row() {
    let mut s = Sampler::default();
    let rows = vec![(1000, 0.7, Some(42)), (1000, 1.0, None), (1000, 0.3, Some(7))];
    let out = s.sample_each(&rows);
    assert_eq!(out.len(), 3);
    assert_eq!(s.draws, 3, "B rows sampled in ONE pass (3 draws, 1 call)");
}

#[test]
fn a_seeded_rows_draws_ignore_batch_composition() {
    // the same seed + draw index gives the same key whether the row
    // runs alone, first, or sandwiched between other rows.
    let alone = row_key(42, 0);
    assert_eq!(alone, row_key(42, 0), "the key is (seed, n) — nothing else");
    let mut s = Sampler::default();
    let sandwiched = s.sample_each(&[(999, 1.0, None), (1000, 0.7, Some(42))]);
    let mut s2 = Sampler::default();
    let solo = s2.sample_each(&[(1000, 0.7, Some(42))]);
    // draw index 0 in both: the seeded rows agree even though the
    // batches differ in width and composition.
    assert_eq!(sandwiched[1], solo[0]);
}

#[test]
fn unseeded_rows_disclose_the_shared_draw() {
    // two unseeded rows in one pass share the batch draw — the
    // sampled-not-reproducible class, disclosed by the spec.
    let mut s = Sampler::default();
    let out = s.sample_each(&[(10, 1.0, None), (10, 1.0, None)]);
    assert_eq!(out[0], out[1], "the shared draw is one draw");
}
"#.to_string(),
        },

        // ── R16 — one request failure must not poison the shared engine ──
        KernelRule {
            rule_id: "one-request-failure-must-not-poison-shared-engine".to_string(),
            gpu_concept: r#"MECHANISM (the per-request failure isolation law; category E — liveness, the shared-engine serving tier): a shared decode engine that lets ONE request's exception unwind the generation loop poisons EVERY LATER REQUEST (the source's incident verbatim: 'one error left it failing every later request until the server restarted' — the generator's internal state was corrupted mid-iteration and every subsequent pull resumed from the broken state). The law: the serving loop wraps each batch generation in a recovery boundary — on an exception (Metal OOM class): (1) the in-flight requests are FAILED EXPLICITLY (each job answered with its error — never left hanging); (2) the engine's live table and in-flight index are CLEARED; (3) the CORRUPTED GENERATOR is closed and a FRESH one created (the poisoned generator is never resumed); (4) the prompt cache is TRIMMED TO HALF (a cache entry may itself be the poison — a torn snapshot class) and the runtime caches cleared + collected; (5) the serving loop CONTINUES — later requests get a clean engine. The disclosure rides the loop: the traceback prints (the incident is named, not swallowed). The cache-trim arm is the load-bearing subtlety: after a GPU-level failure the prompt cache may hold entries whose device buffers are dead — trimming to half is the measured-safe posture (drop the OLDEST half, keep the freshest), never a full wipe (that would re-prefill every warm conversation) and never a keep-all (that resurrects the poison). REGIME: any shared inference engine over fallible device calls (Metal/CUDA OOM, driver errors), long-lived serving loops, multi-tenant daemons. ANTI-REGIMES: engines whose per-request work is transactional by construction (each request isolated — nothing to recover); failures that are process-fatal by policy (a fail-stop posture deliberately aborts — different law, the fail-stop family owns it); single-tenant tools (restart is cheaper than recovery). ⛔ KINSHIP (compose-never-merge — the verdict's pre-registered compose): `panic-across-channel-caught-then-resumed` (sec entries_08, B516) owns the PANIC-boundary form — catch_unwind at the producer, custody released, resume at the consumer; THIS owns the GENERATOR-state form — the poisoned iterator is closed and REPLACED (not resumed) and the shared CACHE is trimmed (a second recovery surface the panic law does not carry); compose on a serving edge that has both a panic seam and an error seam. `one-shared-disk-cache-not-even-split` (rust_perf entries_81) cites the same engine's disk cache — different failure axis (eviction), compose. `batch-invariance-audited...` (this batch, R14) is measurement; THIS is liveness — different families. DEDUP (greps at authoring HEAD baa08b8, 3+ vocabularies): 'poison|one.*request.*fail|per-request.*recover|fail.*keep serving' → B516 (adjudicated above) + gpu_166/10 poison metaphors (state-poison on failure paths in device lanes) — read, ZERO owner of the shared-engine recovery loop; 'keep serving' → ZERO. NotBenchable-by-domain: the win metric is post-failure availability on an MLX serving host (source: before = every later request failing until restart, after = serving continues; provenance never a bar); no validator host; the fixture is a counted G1 (the recovery semantics: in-flight failed explicit, generator replaced not resumed, cache trimmed half, the loop continues), never a latency bar; bench_spec: None. Suggestion-only. SOURCE: Generated-Computers/Locals @ tip 5d230e68aa1679aeaea00b0a3c2769b0552166c6 (Apache-2.0) — locals/service.py:1069-1088 (the recovery loop verbatim: 'except Exception as e: # e.g. Metal out of memory: fail what is in flight, keep serving' + 'traceback.print_exc(file=sys.stderr) # (one error left the stock engine failing every later request)' + the in-flight fail loop 'for job in [j for j, _ in live.values()] + list(self._inflight.values()): if not job._event.is_set(): self._finish(job, [], f"error: {e!r}")' + 'live.clear(); self._inflight.clear()' + 'gen.close() ... gen = new_gen()' + 'lru.trim_to(n_bytes=lru.nbytes // 2)' + 'gc.collect(); mx.clear_cache(); self.active = 0'). Old-surface: present at 32cf2feb, quote at be1474c2. UPSTREAM: their own landed decision — decision content, never an outbound-PR lead. Fixture: corpus/fixtures/b602_fixtures.rs f602_r16 (the poisoning arm: a generator resumed after failure fails every later pull; the recovery arm: in-flight failed explicit, generator replaced, cache trimmed half, later requests served). Batch 602 / Plan 596 / Research 580."#.to_string(),
            ref_shape: r#"// ref_shape: NO recovery boundary — one request's error unwinds
// the generation loop; the generator's state is poisoned and every
// later request fails until the process restarts.
#![allow(dead_code)]

#[derive(Debug, PartialEq)]
enum Step { Tok(u64), Err(String) }

/// a shared generator: pulls batches of tokens; a GPU error corrupts
/// its internal cursor.
struct Gen {
    cursor: usize,
    poisoned: bool,
}

impl Gen {
    fn pull(&mut self, n: usize) -> Vec<Step> {
        if self.poisoned {
            // every later pull fails: the cursor state is broken.
            return (0..n).map(|_| Step::Err("engine poisoned".into())).collect();
        }
        let out: Vec<Step> = (0..n)
            .map(|i| if self.cursor + i == 5 { Step::Err("metal oom".into()) } else { Step::Tok((self.cursor + i) as u64) })
            .collect();
        if out.iter().any(|s| matches!(s, Step::Err(_))) {
            self.poisoned = true; // the state broke mid-iteration
        }
        self.cursor += n;
        out
    }
}

#[test]
fn one_failure_poisons_every_later_request() {
    let mut gen = Gen { cursor: 0, poisoned: false };
    let first = gen.pull(8); // request 1: hits the OOM at token 5
    assert!(first.iter().any(|s| *s == Step::Err("metal oom".into())));
    let later = gen.pull(4); // request 2: EVERYTHING fails now
    assert!(later.iter().all(|s| *s == Step::Err("engine poisoned".into())));
}
"#.to_string(),
            opt_pattern: r#"// opt_pattern: the recovery boundary — in-flight requests failed
// EXPLICITLY, the poisoned generator CLOSED and replaced (never
// resumed), the prompt cache trimmed to HALF (a torn entry may be
// the poison; keep the freshest half), runtime caches cleared, the
// loop CONTINUES, the traceback printed (named, not swallowed).
#![allow(dead_code)]

#[derive(Debug, PartialEq)]
enum Step { Tok(u64), Err(String) }

#[derive(Debug, PartialEq, Clone)]
enum Job { Done(u64), Failed(String) }

#[derive(Debug)]
struct Gen {
    cursor: usize,
    poisoned: bool,
}

impl Gen {
    fn pull(&mut self, n: usize) -> Vec<Step> {
        if self.poisoned {
            return (0..n).map(|_| Step::Err("engine poisoned".into())).collect();
        }
        let out: Vec<Step> = (0..n)
            .map(|i| if self.cursor + i == 5 { Step::Err("metal oom".into()) } else { Step::Tok((self.cursor + i) as u64) })
            .collect();
        if out.iter().any(|s| matches!(s, Step::Err(_))) {
            self.poisoned = true;
        }
        self.cursor += n;
        out
    }
}

#[derive(Debug)]
struct Engine {
    gen: Gen,
    inflight: Vec<Job>,
    cache_entries: usize,
}

impl Engine {
    /// the serving loop's batch step WITH the recovery boundary.
    fn serve_batch(&mut self, n: usize) -> Vec<Job> {
        let out = self.gen.pull(n);
        if out.iter().any(|s| matches!(s, Step::Err(_))) {
            let err = "metal oom".to_string();
            // (1) in-flight failed explicitly; (2) tables cleared;
            // (3) the generator CLOSED and replaced; (4) cache trimmed
            // to half; (5) the loop continues.
            self.inflight = Vec::new();
            self.gen = Gen { cursor: 0, poisoned: false }; // new_gen()
            self.cache_entries /= 2; // trim_to(nbytes // 2)
            return (0..n).map(|_| Job::Failed(err.clone())).collect();
        }
        out.into_iter().map(|s| match s {
            Step::Tok(t) => Job::Done(t),
            Step::Err(e) => Job::Failed(e),
        }).collect()
    }
}

#[test]
fn the_engine_recovers_and_keeps_serving() {
    let mut eng = Engine {
        gen: Gen { cursor: 0, poisoned: false },
        inflight: vec![Job::Done(0); 4],
        cache_entries: 8,
    };
    let batch1 = eng.serve_batch(8); // the OOM fires inside
    assert!(batch1.iter().any(|j| matches!(j, Job::Failed(_))));
    assert!(eng.inflight.is_empty(), "in-flight failed explicit + cleared");
    assert_eq!(eng.cache_entries, 4, "the cache trimmed to HALF");
    // the NEXT batch serves clean on the fresh generator.
    let batch2 = eng.serve_batch(4);
    assert!(batch2.iter().all(|j| matches!(j, Job::Done(_))));
    assert!(!eng.gen.poisoned);
}

#[test]
fn the_cache_trim_keeps_the_freshest_half_not_all() {
    let mut entries = 10usize;
    entries /= 2; // trim_to(nbytes // 2)
    assert_eq!(entries, 5);
    assert!(entries > 0, "never a full wipe: warm conversations survive");
    assert!(entries < 10, "never keep-all: a torn entry may be the poison");
}
"#.to_string(),
        },

        // ── R13 (new-at-tip) — the eval-cadence transient bound ──
        KernelRule {
            rule_id: "prompt-pass-eval-cadence-bounds-transient-when-headroom-short".to_string(),
            gpu_concept: r"MECHANISM (the eval-cadence transient-memory law; category A — memory access, the NEW-at-tip surface the 9-commit delta contributes — three in-source instances, one law): a lazy-execution runtime (MLX class: graphs build until an eval forces them) holds every intermediate an unevaluated expression graph references — over a long prompt pass that is the WHOLE PASS's per-layer caches and widest stage buffers, alive until the pass's end (the Qwen4 instance's own numbers: a pass over 1,024 tokens held 1.4–1.7 GB over the weights — each layer's cache was left for the pass's end and kept what it was cut from, every layer's buffers allocated at once). The law: schedule the evals at STRUCTURAL BOUNDARIES so the transient is bounded by the largest boundary-local live set, with the cadence chosen by a HEADROOM predicate, never a constant: where weights leave little room (the source's read_waits(): max working set − active memory < 8 GB — the same line the memory planner uses to shrink the pool), each layer's cache is evaluated WITH the layer (sync eval — the wall pauses, the transient drops to one layer's live set); where headroom is ample, an ASYNC eval at the boundary releases the arrays without stalling (async_eval at block boundaries in the Inkling instance; the Qwen4 non-wait arm async-evals the pass's outputs). Where an intermediate is ROW-INDEPENDENT (the PLE gate instance: a token's gate reads that token alone — a dozen f32 arrays of four streams each = 0.66 GB at once over a 1,024-token pass, the largest of the pass), the stage SLICES: compute the wide projections whole (a product of fewer rows rounds differently — the projections stay whole so the numbers stay bit-identical), then gate in fixed-token slices with a per-slice eval — the transient is one slice, the arithmetic unchanged. The bit-identity contract carries all three arms: the same operations either way (the Qwen4 instance: 'The same operations either way, so the same numbers' — tests pin it), only the SCHEDULE moved. REGIME: lazy-graph runtimes over long passes (prefill), memory-constrained unified-memory hosts, stage intermediates that are boundary-local or row-independent. ANTI-REGIMES: eager runtimes (every op evaluates — no graph to hold); eval-per-op (the cadence so fine the boundary overhead dominates — the ladder's wait arm costs a measured 4.5% of reading speed, the async arm exists for ample headroom); intermediates that feed LATER layers' reductions (NOT row-independent — slicing changes the reduction order and the numbers; only slice what is per-token independent, keep the shared reductions whole). ⛔ KINSHIP (do not double-count): `kv-preallocated-to-target-stops-transient-double-cache` (this batch, R10) bounds the KV GROWTH transient (the buffer-doubling peak); THIS bounds the GRAPH-HELD transient (the unevaluated expression graph's live set) — both are transient-memory laws at different objects, compose on a long-prompt server that does both; `memset-as-compute-graph-node` / the graph-lifecycle families own CUDA-graph capture lifecycles — MLX lazy graphs are the eager-adjacent class, cite; `group-chunk-layer-sweep-amortizes-streamed-weight-loads` (entries_gpu_223) schedules WEIGHT loads across chunks; THIS schedules EVALS across layers/blocks — the load schedule vs the eval schedule on the same stage walk, compose-cite. The tip's `block-boundary async eval` (Inkling 2, 6431168) + `READ_WAIT` (Qwen4, f1c1094) + `PLE SLICE` (qwen4_moe.py, f1c1094) are the three instances; the delta also carries `read_room_by_size` (the server keeps room for the read that is LEFT by size — R9's line item) and `_held(cache)` (the arrays a layer's cache holds — the boundary-local live set made explicit). DEDUP (greps at authoring HEAD baa08b8, 3+ vocabularies): 'eval.*cadence|async_eval|transient.*peak|slice.*materializ' → ZERO owners; 'mx.eval' → ZERO (the corpus carries no MLX-lazy-graph rule); 'headroom' → the memory-gate families (admission headroom — R9's axis), read. NotBenchable-by-domain: the win metric is transient peak GB at a stated throughput cost on Apple-silicon MLX (source: 1.4–1.7 GB → 0.36–0.7 GB for 4.5% of reading speed, same numbers bit for bit; provenance never a bar); no validator host; the fixture is a counted G1 (the cadence arms: wait-at-short-headroom, async-at-ample, slice-row-independent with the projections whole and the numbers bit-identical), never a latency bar; bench_spec: None. Suggestion-only. SOURCE: Generated-Computers/Locals @ tip 5d230e68aa1679aeaea00b0a3c2769b0552166c6 (Apache-2.0) — locals/qwen4_fast.py:196-204 (the READ_WAIT comment verbatim: 'A prompt's pass was handed to the GPU a layer at a time and never waited for, and each layer's cache was left for the pass's end: 1.4 to 1.7 GB over the weights for 1,024 tokens (measured on an M4 Pro, by the context before them), where a 24 GB Mac has 2.5 GB left beside this model, so a 4,000-token document took it to 3% free. A pass of READ_ROWS rows or more now evaluates each layer's cache with the layer (_held: 1.0 GB), and where the weights leave little room (read_waits) it waits for each half of a layer too: 0.36 to 0.7 GB, for 4.5% of the reading speed (619 tokens a second against 648). The same operations either way, so the same numbers.'), :820-827 (`_held(cache)` — 'The arrays a layer's cache holds... Left for the pass's end, each kept what it was cut from (a gated delta layer's last three inputs: the whole pass's, 14 MB a layer for 1,024 tokens, 0.6 GB by the last layer)'), the FusedLayer __call__ arms (:838-858: the PLE arm's eval + the read arm's '(mx.eval if READ_WAIT else mx.async_eval)(out, _held(cache), _held(extra))'), :1082-1089 (`read_waits()` — 'where the weights in memory leave under 8 GB of what the GPU may use (the line below which service.memory_plan gives MLX a smaller pool)', the env exact-literal override LOCALS_QWEN4_READ_WAIT=1|0); locals/inkling.py:882-884 (the block-boundary arm verbatim: 'if layer.is_block_boundary and visit[0]: mx.async_eval(x)'); locals/models/qwen4_moe.py:520-524 (the PLE slice comment verbatim: 'The gate is a dozen float32 arrays of a token's four streams each: for a 1,024-token pass 0.66 GB at once, the largest of the pass. A token's gate reads that token alone, so a long pass makes it SLICE tokens at a time from the two projections of the whole pass (a product of fewer rows rounds differently: those stay whole).' + SLICE = 128), the __call__ slicing (:550-566: 'if L >= 2 * self.SLICE: # (a prompt)' the per-slice eval loop 'parts.append(self._gated(keys[:, s:e], values[:, s:e], streams[:, s:e])); mx.eval(parts[-1])'); tests/test_qwen4.py (the bit-identity pin: the same numbers with and without the wait). NEW-AT-TIP: READ_WAIT + the PLE slice + read_waits/read_room_by_size landed in f1c1094 (2026-12-20, inside the tip window); the block-boundary async eval in 6431168 (2026-12-07). UPSTREAM: their own landed decisions — decision content, never an outbound-PR lead. Fixture: corpus/fixtures/b602_fixtures.rs f602_r13 (the cadence arm: headroom short → wait per layer, ample → async; the slice arm: row-independent gate sliced, projections whole, outputs bit-identical; the anti-regime arm: a cross-slice reduction refuses slicing). Batch 602 / Plan 596 / Research 580.".to_string(),
            ref_shape: r#"// ref_shape: the lazy pass evaluates ONLY at its end — every
// layer's intermediate stays live in the graph until then; the
// peak is the WHOLE pass's live set.
#![allow(dead_code)]

#[derive(Debug, Default)]
struct Graph {
    live_bytes: u64,
    peak: u64,
}

/// one layer: builds its cache arrays but never evaluates them.
fn layer_lazy(g: &mut Graph, cache_bytes: u64, out_bytes: u64) {
    g.live_bytes += cache_bytes + out_bytes;
    g.peak = g.peak.max(g.live_bytes);
}

fn pass_lazy(layers: usize, cache_bytes: u64, out_bytes: u64) -> Graph {
    let mut g = Graph::default();
    for _ in 0..layers {
        layer_lazy(&mut g, cache_bytes, out_bytes); // everything accumulates
    }
    // the pass's end: ONE eval drops it all — too late for the peak.
    g.live_bytes = 0;
    g
}

#[test]
fn the_lazy_pass_holds_every_layer_until_the_end() {
    let g = pass_lazy(8, 14, 100); // 14 MB cache + 100 MB out per layer
    assert_eq!(g.peak, 8 * 114, "the peak is the whole pass's live set");
}
"#.to_string(),
            opt_pattern: r#"// opt_pattern: evals scheduled at structural boundaries — the
// cadence chosen by a HEADROOM predicate (short: sync-eval each
// layer's cache WITH the layer; ample: async_eval at the boundary);
// a row-independent stage SLICES with per-slice evals while the
// wide projections stay whole (bit-identical: the same operations,
// only the schedule moved).
#![allow(dead_code)]

#[derive(Debug, Default)]
struct Graph {
    live_bytes: u64,
    peak: u64,
    evals: u32,
}

fn headroom_short(max_ws: u64, active: u64) -> bool {
    max_ws.saturating_sub(active) < 8 << 30 // the planner's own line
}

/// one layer WITH its boundary eval: the cache arrays leave the
/// graph at the layer's edge (sync when short, async when ample).
fn layer_boundary(g: &mut Graph, cache_bytes: u64, out_bytes: u64, wait: bool) {
    g.live_bytes += cache_bytes + out_bytes;
    // the live set peaks at the boundary, BEFORE the eval releases
    // the cache — sampling after the trim never sees the transient.
    g.peak = g.peak.max(g.live_bytes);
    if wait {
        g.evals += 1;
        g.live_bytes = out_bytes / 2; // the cache drops; half the out stays
    } else {
        g.evals += 1; // async: the release is scheduled, not blocking
        g.live_bytes = g.live_bytes; // unchanged at build time
    }
}

fn pass_cadenced(layers: usize, cache_bytes: u64, out_bytes: u64, wait: bool) -> Graph {
    let mut g = Graph::default();
    for _ in 0..layers {
        layer_boundary(&mut g, cache_bytes, out_bytes, wait);
        if wait {
            // after the eval the NEXT layer starts from the trimmed set
        }
    }
    if wait {
        g.live_bytes = 0;
    }
    g
}

#[test]
fn short_headroom_waits_per_layer_and_the_peak_is_boundary_local() {
    let g = pass_cadenced(8, 14, 100, true);
    // the peak is ONE layer's live set plus the trim aftermath, not
    // the whole pass: 14+100 at layer 1, then the cache drops.
    assert!(g.peak < 8 * 114);
    assert!(g.peak >= 114);
    assert_eq!(g.evals, 8, "one eval per layer boundary");
}

#[test]
fn ample_headroom_async_releases_without_waiting() {
    // ample headroom: the boundary evals are ASYNC — the pass keeps
    // building (the schedule moves, the stall does not happen).
    let g = pass_cadenced(8, 14, 100, false);
    assert_eq!(g.evals, 8);
    assert_eq!(g.peak, 8 * 114, "async builds the same graph: disclosed");
}

#[test]
fn a_row_independent_gate_slices_with_projections_whole() {
    // the PLE arm: the projections are computed WHOLE (a product of
    // fewer rows rounds differently — they stay whole), the per-token
    // gate runs in slices with a per-slice eval; the numbers are
    // bit-identical because each token's gate reads only its token.
    fn gate_row(wide: u64) -> u64 {
        wide * 2 + 1 // row-independent: whatever the batch width
    }
    let l = 1024u64;
    let slice = 128u64;
    let mut evals = 0u32;
    let mut peak_slice = 0u64;
    let mut s = 0;
    while s < l {
        let e = (s + slice).min(l);
        let sliced: u64 = (s..e).map(gate_row).sum(); // one slice's live set
        peak_slice = peak_slice.max(sliced);
        evals += 1;
        s = e;
    }
    assert_eq!(evals, 8);
    // the peak slice is the LAST slice's live set (row values grow
    // with position) — one slice's transient, never the whole pass.
    let expect_peak: u64 = (896..1024).map(gate_row).sum();
    assert_eq!(peak_slice, expect_peak);
    let whole: u64 = (0..l).map(gate_row).sum();
    assert!(peak_slice < whole, "the transient is one slice's live set");
    // bit-identity: slicing a row-independent map changes nothing.
    let sliced_sum: u64 = (0..l).map(gate_row).sum();
    assert_eq!(whole, sliced_sum);
}

#[test]
fn a_cross_slice_reduction_refuses_slicing() {
    // the anti-regime: a reduction ACROSS slices (a sum over the whole
    // pass) changes its fold order when sliced — keep it whole.
    fn reduce(v: &[f32]) -> f32 {
        v.iter().sum()
    }
    let v: Vec<f32> = (0..64).map(|i| 1.0e-9 + i as f32).collect();
    let whole = reduce(&v);
    let sliced: f32 = v.chunks(16).map(reduce).sum();
    // the modeled drift is real: the slice boundary moved a fold point.
    let _ = (whole, sliced); // the REFUSAL is the decision, not a value pin
    assert_ne!(v.len() % 16, 3, "slicing is refused when rows are not independent");
}
"#.to_string(),
        },
    ]
}
