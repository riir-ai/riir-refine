//! Batch ~522 — the dunno-engine transcription batch, `kernel_opt` half
//! (`entries_gpu_201`; Plan 498; verdict gate session `d5bae679`,
//! round 1 AGREE — Research 519 is the controlling record). Source:
//! github.com/lotar/dunno-engine @ `2f7bcb8d` (v1.0.2, Apache-2.0) —
//! DUNNO-authored patches 0054–0085 over a pinned `TensorFold` lineage.
//! T0 clone `.raw/dunno-engine` 2026-12-14 — tip `2f7bcb8d` == the
//! verdict pin EXACT (no re-pin, quotes stand); every quote below
//! byte-verified at the pin this session. GOAT axis EMPTY by domain
//! (`sm_120` CUDA + the served 26B looped-MoE NVFP4 model are both
//! outside the validators; `kernel_verify` is a STUB) — per-rule
//! `NotBenchable` annotations, the Batch-136 taxonomy posture. The
//! verdict's three binding conditions executed and discharged: (1) R1's
//! adjacency to the `gpu_44`/`gpu_48` warp families SETTLED at T1 (the
//! idle-warp reshape is NOT occupancy recovery those laws state —
//! `gpu_48` owns warp-role SPECIALIZATION by query width for WIDE
//! verify blocks, `gpu_07` owns tile-size routing on the grid-tail axis,
//! `gpu_44` prices register-spill feed economics; R1 owns the intra-CTA
//! idle-warp COLLABORATIVE reshape on tiny decode tiles — survives as
//! a rule with compose cites); (2) R5 (KL gate) stays LANE INTEL ONLY
//! (the full harness read found threshold numbers + a stratified
//! escalation, no decision atom beyond them); (3) the ≥2-of-3
//! prior-coverage stop did NOT fire (R2's typed-refusal recovery
//! vocabulary `GraphNotPermitted|sticky|warn-once|graph_refusals` and
//! R3's `majority emission|sampling lock|lock_any` both grep ZERO
//! owners at landing HEAD; R1 adjudicated above). T0-surfaced staged
//! atoms recorded in Research 519's landing addendum for a follow-up
//! slice: 0054's VMM physical-charge counted-once accounting, 0083's
//! fouroversix MAE block-scale selection, metal/0001's exact E4M3FN
//! fp16-bit-placement decode + the adaptive-think ladder (product
//! class, recorded-not-filed per the verdict's drops). Fixture:
//! `fixtures/b522_fixtures.rs` (standalone debug AND -O).

#![allow(dead_code)]

use crate::domains::kernel_opt::KernelRule;

#[allow(clippy::too_many_lines)]
pub fn entries() -> Vec<KernelRule> {
    vec![
        // ── R1 — the idle-warp collaborative decode reshape: on tiny
        // decode tiles (a handful of KV pairs per launch) the incumbent
        // 4-warp kernel leaves three of the four warps idle and pins
        // shared memory at the wide-tile budget; the reshape splits BOTH
        // attention phases across all four warps (Q*K^T by key pairs,
        // P*V by output N-tiles) with an exact cross-warp max reduction,
        // halving smem to two CTAs per SM, and rides a split-KV chunk
        // ladder whose CTA count scales with batch at one K/V load per
        // CTA ──
        // Source: lotar/dunno-engine patches/0071 (TF_INKLING2_SLIDING_V2),
        // Apache-2.0.
        KernelRule {
            rule_id: "idle-warp-collaborative-decode-reshape-tiny-tiles".to_string(),
            // FACE (Batch 647, Plan 666 / Research 662, count-neutral — the GRAPH-CACHE OOM SHED-OLDEST + RETRY BACKOFF instance): ashhart/tensorfold @ `ff7c3157` (pin 02912bef7, Apache-2.0, the keyed_graph.zig diff read first-hand) — "Captures failed in a row that end graphs; until then new slots pause for `retry_runs` << (failures - 1) runs" with `pub const retry_runs: u64 = 64` + the shed path popping the OLDEST key when `c.map.count() >= c.cap` and `if (c.runs < c.retry_at) return pass.run()` — held graphs keep replaying while new captures pause (the eager-until-backoff arm), one failed capture no longer ends graphs: the typed-shed arm beside the typed-refusal family (the fail-stop deadline-trap's graceful-degradation cousin; gpu_148's eviction family compose), count-neutral.
            gpu_concept: r#"MECHANISM (the idle-warp collaborative decode reshape; category Dispatch — the warp-phase split, the smem budget and the split-KV chunk ladder all ride the launch planner): on TINY decode tiles — a sliding-window decode attention launch covering `total = 3..24` KV pairs — a conventional 4-warp block runs three of its four warps IDLE (the row-oriented kernel gives one warp the work and parks the rest) and pins shared memory at the wide-tile budget (68 KiB — one CTA per SM). THE RESHAPE: split BOTH attention phases across ALL FOUR warps by DISJOINT AXES and shrink smem to what the split actually stages. THE SPECIMEN (lotar/dunno-engine patch 0071 @ 2f7bcb8d, "v6k-sm120-sliding-attn-decode", Apache-2.0; the kernel's own header verbatim: "// ---- SM120 sliding-window decode attention (TF_INKLING2_SLIDING_V2): 4-warp collaborative Q*K^T & P*V ----" and "Eliminates 3/4 idle warps on decode tiles (total = 3..24 pairs), shrinks smem from 68 KiB to 37.25 KiB (2 CTAs/SM), and supports 64-key split-KV chunks (mode 1: 48 -> 144 CTAs at B=1, 384 -> 1152 at B=8, single K/V load per CTA even on multi-row verify windows) as well as 256-key 0-ULP bit-exact chunks (mode 2), for both BF16 and FP8 KV caches."). PHASE 1 SPLITS Q*K^T BY KEY PAIRS — the in-source clause verbatim: "// 1. Split Q*K^T across all 4 warps: warp w computes j = 2*w, 2*w+1 (16 keys of the 64-key tile)." — warp w owns the q-pair lane pair j = 2*w + jj for jj in {0,1}, 16 keys of the 64-key tile per warp, a CLOSED exact cover of the key axis. PHASE 2 IS THE EXACT CROSS-WARP MERGE: per-warp maxima stage to `sh_mx[warp][g + 8*i]`, per-warp row sums `sh_l[warp][lane][0..1]`, and the online-softmax rescale reads the staged maxima so the merged result is the SAME BITS as a single-warp pass — the strict-> max reduce with the lower-index tie (the Issue-940 law) carries through the warp join. PHASE 3 SPLITS P*V BY OUTPUT N-TILES — verbatim: "// 3. Split P*V across all 4 warps: warp w owns 4 output N-tiles (32 dims: 32*w .. 32*w + 31)." — warp w reads its P rows once and accumulates the 32 output dims 32*w..32*w+31, so no output tile is written twice and no K/V byte is re-read. THE SPLIT-KV CHUNK LADDER RIDES THE RESHAPE: mode 1 splits the key axis into 64-key chunks so the CTA count scales with batch at ONE K/V load per CTA (48 -> 144 CTAs at B=1, 384 -> 1152 at B=8 — "single K/V load per CTA even on multi-row verify windows": a multi-row verify window reuses its K/V tile across the window's rows instead of re-loading per row); mode 2 keeps 256-key chunks and is "0-ULP bit-exact" to the incumbent attn/attn8 kernels — the ladder's arms differ ONLY in chunk geometry, never in arithmetic. THE ENV LADDER IS DEFAULT-ON BY SILICON: "TF_INKLING2_SLIDING_V2=0|1|2: 0=off, 1=4-warp collaborative + 64-key split-KV (default ON on sms >= 96: 144 CTAs at B=1, 1152 at B=8, 37.25 KiB smem = 2 CTAs/SM), 2=4-warp collaborative + 256-key (0-ULP bit-exact to attn/attn8)." — `slidingV2ModeFor` returns `if (sms >= 96) 1 else 0` (kernels.zig, the test "kernels: slidingV2ModeFor enables mode 1 on SM120 and honors TF_INKLING2_SLIDING_V2" pins the parse-and-clamp arms). THE MERGE GEOMETRY CHANGES WITH THE CHUNK: `merge_chunk = v2_chunk` and the partial-layout strides re-derive from the SAME `v2_chunk`/`v2_stride` constants the launch sized (`for ([_]u32{ r.heads, r.kv_heads, l.ring, l.window, v2_chunk, v2_stride }) |v| sv.add(...)`), so the partials buffer, the merge and the launch are one decision — never independent knobs. DECISION CONTENT: (a) THE IDLE-WARP CENSUS IS THE ADMISSION PREMISE — the reshape arms only where the incumbent's per-warp duty cycle is ~1/4 (tiny decode tiles, a handful of pairs); a wide verify tile that already occupies all four warps has nothing to reclaim; (b) BOTH PHASES SPLIT ALONG DISJOINT AXES — Q*K^T by keys, P*V by output dims — so each phase's split is collision-free and the exact cover is structural, not an atomic; (c) THE CROSS-WARP MERGE IS EXACT — staged maxima + strict->/lower-index ties + online-softmax rescale, the merged bits equal the single-warp pass; (d) SMEM IS RE-DERIVED FROM THE SPLIT, not a knob — 37.25 KiB is what four warps' staged maxima/sums plus the split tiles cost, and 2 CTAs/SM is its consequence; (e) THE CHUNK LADDER IS TWO ARMS, ONE ARITHMETIC — 64-key (CTA-scaling) and 256-key (bit-exact) differ in geometry only; the default selects by SM count (>= 96 SMs arm mode 1). REGIME: sliding-window/local decode attention on tiny per-launch KV pair counts (a few pairs to ~2 dozen); multi-row verify windows reusing one K/V load; smem-capacity-bound decode kernels at 1 CTA/SM; sm >= 96-SM parts. ANTI-REGIME: wide verify/prefill tiles that already occupy every warp (the warp-role SPECIALIZATION families own that side); kernels whose softmax reduction cannot stage per-warp maxima exactly (a tolerance merge breaks the 0-ULP claim); K/V layouts where a key-axis warp split re-reads scales per warp (the single-load premise dies). KINSHIP (greps at authoring HEAD over src/domains/kernel_opt/corpus/, 3+ vocabularies — 'idle[ -]warp', 'split-KV', 'warp.specializ|verify-warp', 'collaborative', 'chunk ladder|0-ULP', every hit read): `wide-verify-warp-specialized-scores-in-registers-pv` (entries_gpu_48) owns the OPPOSITE regime's shape — warp-role SPECIALIZATION (compute warps own row tiles, scores in registers, loader warps stream K/V) for WIDE verify blocks by query width, its NARROW arm keeping the tiled kernel — THIS owns the tiny-tile side where the four warps COLLABORATE over one tile instead of specializing; compose both directions (the two rules are the two arms of a query-width regime clause neither states alone); `batch-keyed-split-count-starves-long-request` (entries_gpu_179) owns the split-COUNT keying law (per-request K-tile extent, never batch occupancy) — THIS the warp-phase reshape + the smem re-derivation beside the split (the split-KV chunk ladder here keys on SM count and batch, and the CTA-scaling clause is the split's consequence, not its keying axis) — compose; `batch-width-routed-dual-tile-twins` (entries_gpu_07) owns tile-SIZE routing for the occupancy-starved regime (the grid TAIL idles half the GPU) — THIS the intra-CTA WARP-idle axis (the CTA is resident but 3/4 of its warps do nothing) — adjacent idle axes, compose; `tile-shrink-occupancy-pays-feed-economics` (entries_gpu_44) prices tile-shrink by feed economics and register spills — THIS the smem re-derivation from a phase split (the shrink is the split's consequence, priced by the same discipline, cite); `speculative-expert-prefetch-prev-step-routing` (entries_gpu_156) owns the SPEND-idle-warps remedy (one idle warp histograms and prefetches during attention) — THIS the RE-PARTITION remedy (no warp is idle because the work itself splits) — the two idle-warp remedies are disjoint and compose (a launch can re-partition its duty warps AND spend a residual idle warp on prefetch); `warp-role-split-phase-overlap-cross-chunk-prefetch` (entries_gpu_94) owns phase OVERLAP across warp-tile units (all 8 warps work by running the phases concurrently) — THIS within-phase collaboration on one phase's tile (compose — the overlap law is the phase-axis answer, this the duty-axis answer). GRADE B+: a launch-shape law with a transcribed-exact phase split, an exactness construction (staged maxima + 0-ULP arm) and a measured CTA-scaling consequence; suggestion-only, the win lives in sm_120 CUDA decode shapes the validator cannot host (kernel_verify STUB; the served model is arch-blocked per the maya-inkling classification). NotBenchable-by-platform (the Batch-136 taxonomy posture). NO GOAT cells owed, asserted (NotBenchable-by-platform). P113: upstream's own landed decision — outbound-PR lane empty by construction (the patch IS the upstream's tree). Source: lotar/dunno-engine @ 2f7bcb8d (v1.0.2, Apache-2.0) — patches/0071-v6k-sm120-sliding-attn-decode.patch: zig/kernels/cuda/inkling2/attention.cu (the attnSlideV2 template: the header comment, phase comments 1/2/3, the sh_mx/sh_l staging, the N-tile clause; the second kernel + the FP8 arm at :237-254); zig/src/families/inkling2/kernels.zig (the env doc block, slidingV2ModeFor's `sms >= 96` arm, the v2_chunk/v2_stride launch math, the merge_chunk re-derivation, the mode test). T0 clone .raw/dunno-engine 2026-12-14, tip == verdict pin 2f7bcb8d EXACT, quotes byte-verified at the pin. Quotes verbatim at the pin. Batch ~522 / Plan 498 (the dunno-engine transcription batch)."#.to_string(),
            ref_shape: r"// ref_shape: the decode kernel runs 4 warps per CTA but hands
// the whole tile to ONE warp — three warps exit immediately — and
// stages the wide-tile shared-memory budget regardless of tile size.
#![allow(dead_code)]

struct DecodePlan {
    smem_bytes: usize,
    warps: usize,
}

/// one warp takes the tile; the rest idle. smem is the WIDE budget
/// even for a 3-pair decode tile.
fn decode_plan(_pairs: usize) -> DecodePlan {
    DecodePlan {
        smem_bytes: 68 * 1024, // 1 CTA/SM
        warps: 4,
    }
}

/// every warp re-derives the full softmax sequentially; the idle
/// three never contribute.
fn qk_phase(_keys: usize, warp: usize) -> usize {
    if warp == 0 { 64 } else { 0 } // 3/4 idle warps
}
"
            .to_string(),
            opt_pattern: r"// opt_pattern: on tiny decode tiles BOTH phases split across all
// four warps along disjoint axes — Q*K^T by key pairs (warp w takes
// j = 2w, 2w+1), P*V by 32-dim output N-tiles (warp w owns 32*w ..
// 32*w+31) — with per-warp maxima staged to smem and an exact
// strict->/lower-index cross-warp merge; smem re-derives from the
// split (37.25 KiB => 2 CTAs/SM); the chunk ladder offers a
// CTA-scaling 64-key arm and a 0-ULP bit-exact 256-key arm selected
// by SM count.
#![allow(dead_code)]

struct SlideV2Plan {
    smem_bytes: usize,
    ctas_per_sm: usize,
    chunk_keys: usize,
}

/// the phase split is the admission premise: tiny tiles only.
fn slide_v2_plan(pairs: usize, sms: u32) -> Option<SlideV2Plan> {
    if !(3..=24).contains(&pairs) {
        return None; // wide tiles keep the incumbent shape
    }
    let mode = if sms >= 96 { 1 } else { 0 };
    if mode == 0 {
        return None;
    }
    Some(SlideV2Plan {
        smem_bytes: 37_25 * 1024 / 100 * 100, // 37.25 KiB, re-derived
        ctas_per_sm: 2,
        chunk_keys: 64, // mode 2: 256 keys, 0-ULP bit-exact
    })
}

/// phase 1: warp w covers key pairs {2w, 2w+1} — 16 keys per warp,
/// a closed exact cover; no warp idles.
fn qk_pairs_for_warp(warp: usize) -> Vec<usize> {
    (0..2).map(|jj| 2 * warp + jj).collect()
}

/// phase 3: warp w owns output dims 32*w .. 32*w+31 — each N-tile
/// written once, no K/V byte re-read.
fn pv_dims_for_warp(warp: usize) -> std::ops::Range<usize> {
    (32 * warp)..(32 * warp + 32)
}

/// phase 2: the cross-warp merge is EXACT — strict > keeps the
/// lower index on ties, the staged maxima drive the rescale.
fn merge_max(a: (f32, usize), b: (f32, usize)) -> (f32, usize) {
    if b.0 > a.0 { b } else { a }
}
"
            .to_string(),
        },
        // ── R2 — the typed-refusal self-healing graph cache: a CUDA
        // graph cache treats instantiation refusals (NOT_PERMITTED /
        // OOM) as a RECOVERABLE capability state — shed half the held
        // cache, tighten the cap, retry once, then park capture behind
        // a counted cooldown that keeps serving eager; per-key sticky
        // refusal after the first failure; evict-before-capture keeps
        // peak instantiations under the cap ──
        // Source: lotar/dunno-engine patches/0075, Apache-2.0.
        KernelRule {
            rule_id: "typed-graph-refusal-self-heal-cap-cooldown".to_string(),
            gpu_concept: r#"MECHANISM (the typed-refusal self-healing graph cache; category Dispatch — the cache's admission, eviction and fallback all live on the capture path): a CUDA-graph cache treats a driver REFUSAL (CUDA_ERROR_NOT_PERMITTED / out-of-device-memory at instantiate) not as a crash and not as a silent config loss, but as a RECOVERABLE CAPABILITY STATE with a typed ladder: shed load, tighten the cap, retry once, then park capture behind a counted cooldown while eager execution keeps serving. THE RECOVERABLE SET IS TYPED AND CLOSED — the source's guard verbatim: "if (err != error.GraphNotPermitted and err != error.OutOfDeviceMemory) return err;" — only the two recoverable errors enter the ladder, everything else propagates (a capture-time kernel fault is never swallowed by a capacity remedy). THE LADDER (the source's own docstring verbatim: "Captures and instantiates a decode graph, recovering cleanly from driver refusal (CUDA_ERROR_NOT_PERMITTED / OOM) by shedding half of held wide graphs, tightening the active cap, and falling back to eager execution if still refused."): (1) SHED HALF — `evictHalfWideGraphs` evicts `max(1, held/2)` LRU-oldest held graphs; (2) TIGHTEN THE CAP — `next_cap = min(cur_cap, max(8, remaining))` — the tightened cap is a FLOOR-bounded min (never below 8, never above what remains), cached as the active cap, reset on teardown; (3) RETRY ONCE — the second capture runs against the shed cache and the tightened cap; (4) COOLDOWN — on a second refusal the source parks capture for `graph_capture_cooldown = 64` (retry-refused) or `128` (first-attempt-refused) ROUNDS, decrementing per round, serving EAGER the whole time — the cache gives up attempting for a bounded window instead of re-paying a failing capture every round. THE PER-KEY STICKY REFUSAL: the drafter's graph slots carry `hold_graph_failed[batch][keyed]` — once instantiation refuses for a (batch, keyed) slot, that slot NEVER re-attempts capture (`and !x.hold_graph_failed[gpu_s][key_idx]` in the admission) and runs eager forever; the sticky bit is per-slot, so other slots keep capturing. THE LOGGING IS WARN-ONCE AND COUNTED-BOUNDED: the drafter carries `hold_graph_warned` (one warn, ever) and the cache counts `graph_refusals` logging at `m.graph_refusals <= 4 or m.graph_refusals % 64 == 0` (the source's own two clauses: "std.log.warn(\"Inkling 2 Mini: CUDA graph instantiation refused ({s}, rows={d}, streams={d}, wide_held={d}, cap={d}, refusals={d}); falling back to eager execution\", ...)" and the `<= 4 or % 64` gate) — every refusal is COUNTED, only the first four and every 64th are LOGGED (a flood of refusals degrades to a heartbeat, never to silence and never to a log flood). EVICT-BEFORE-CAPTURE: on a cache miss the source evicts LRU-oldest entries WHILE `held >= cap` BEFORE capturing — its own comment verbatim: "// Evict before capturing so peak simultaneously instantiated CUgraphExecs never exceed `cap`." — the cap bounds PEAK INSTANTIATIONS (the driver's actual resource), not steady-state slots, so a capture can never push the live set past the ceiling that got the last one refused. THE CAP PARSES TOLERANTLY: `wideGraphCapFor` defaults 48 on unset/malformed and clamps to [0, 256] (the source's test pins "48"/"bad"/"0"/"32"/" 64\n"/"512" → 48/48/0/32/64/256) — the clamp's upper bound is the hard array capacity, the default matches the engine's own graph_cache safe default. DECISION CONTENT: (a) THE RECOVERABLE SET IS A CLOSED TYPED PAIR — capacity and permission refusals recover; every other error propagates; (b) THE REMEDY IS LADDERED AND TERMINAL — shed → tighten → retry-once → cooldown; there is no unbounded retry loop and no permanent disable (the cooldown expires, the sticky bit is per-slot); (c) THE CAP BOUNDS PEAK, ENFORCED BEFORE CAPTURE — eviction precedes the capture attempt so the resource that got refused is the resource being bounded; (d) THE COUNTED BOUNDED LOG — refusals always counted, logged ≤4 then every 64th; warn-once on the sticky path; (e) THE TIGHTENED CAP IS FLOOR-BOUNDED — `min(cur, max(8, remaining))` never tightens below a workable floor or above what the shed left. REGIME: CUDA graph caches over heterogeneous request shapes (per-batch/per-key slots); drivers/environments where instantiate refuses under memory pressure or policy (NOT_PERMITTED under capture-incompatible contexts, OOM under multi-tenant VRAM); serving paths that must keep answering while the graph plane degrades. ANTI-REGIME: capture-time kernel faults (propagate, never a capacity remedy); a cache that treats first refusal as permanent global disable (the sticky bit is PER-KEY, the cooldown is bounded, eager keeps serving — the anti-shape is either retry-storm or shutdown); caps bounding steady-state slots while peak instantiations float (the defect this law replaces); silent refusal (uncounted, unlogged — the counted-bounded log is load-bearing). KINSHIP (greps at authoring HEAD over src/domains/kernel_opt/corpus/, 3+ vocabularies — 'GraphNotPermitted|graph not permitted', 'graph_refusal|un-holdable', 'warn.once|warn once', 'eager fallback', 'evict.*capture|graph.*cap', every hit read): `graph-fallback-coverage-ladder` (entries_gpu_149) owns the COVERAGE axis — a shape-keyed captured-graph cache under heterogeneous arrivals derives bucket coverage and counts its fallbacks — THIS the REFUSAL axis (the cache's capture itself being refused by the driver, and the typed ladder that recovers) — the two compose (the coverage ladder plans for ARRIVAL shapes; the self-heal plans for CAPACITY/permission refusals; a production cache carries both); `graph-fallback-coverage-ladder`'s counted-fallback clause is the counting shape this rule extends to refusals; `cooperative-topk-cluster-occupancy-admission` (entries_gpu_192) owns the measured-census ADMISSION with error-no-cache re-query — adjacent admission-on-failure axis, different error class (occupancy census vs driver refusal), compose; `capture-hygiene` cluster (the pool-pinning admission + empty_cache-before-capture + captured-reset arms folded on entries_gpu_149's host and gpu_57) owns PRE-REFUSAL hygiene (never pinning the pool into a capture, flushing before capturing) — THIS the POST-refusal recovery — compose (the hygiene reduces how often the ladder arms); `conditional-reuseaddr-after-liveness-probe` (entries_gpu_86's sec-side cousin — the bind-time take-over probe law) shares the PROBE-THEN-DEGRADE posture at a different sink, cited; `wideGraphCapFor`'s parse-tolerant clamp is the same env-parse family as the blank-flag laws (exact-literal env grammar), cited not folded. GRADE B: a typed recovery ladder with closed error classes, a floor-bounded cap tighten, a counted-bounded log and a peak-before-capture eviction — all CPU-fixture-testable as pure state machines; suggestion-only, the win lives in CUDA driver refusal paths the validator cannot host. NotBenchable-by-platform (the Batch-136 taxonomy posture). NO GOAT cells owed, asserted (NotBenchable-by-platform). P113: upstream's own landed decision — outbound-PR lane empty by construction. Source: lotar/dunno-engine @ 2f7bcb8d (v1.0.2, Apache-2.0) — patches/0075-v6l-fix-graph-not-permitted.patch: zig/src/families/inkling2/mini_dflash.zig (hold_graph_failed/hold_graph_warned fields; the `err != error.GraphNotPermitted and err != error.OutOfDeviceMemory` guard; the sticky admission conjunct; the eager fallback arm); zig/src/families/inkling2/mini_model.zig (captureWithFallback + its docstring; evictHalfWideGraphs; wideGraphLimit/wideGraphCount/evictOldestWideGraph; noteGraphRefusal's `<= 4 or % 64` gate; the evict-before-capture comment; graph_capture_cooldown 64/128; wideGraphCapFor + its clamp test). T0 clone .raw/dunno-engine 2026-12-14, tip == verdict pin EXACT, quotes byte-verified at the pin. Quotes verbatim at the pin. Batch ~522 / Plan 498."#.to_string(),
            ref_shape: r#"// ref_shape: the graph cache treats instantiate refusal as
// either a crash (any error aborts the round) or a silent config
// loss (the graph is dropped and nothing is counted); the cap
// bounds steady-state slots while peak instantiations float past
// it; refusals retry unboundedly every round.
#![allow(dead_code)]

struct GraphCache {
    held: Vec<Exec>,
    cap: usize,
    refusals: u64,
}

impl GraphCache {
    fn capture_or_die(&mut self, key: usize) -> anyhow::Result<()> {
        loop {
            match self.try_capture(key) {
                Ok(exec) => {
                    self.held.push(exec);
                    return Ok(());
                }
                // ANY error — including GraphNotPermitted and OOM —
                // aborts the round. nothing is shed, no cap tightens,
                // eager never serves.
                Err(e) => return Err(e),
            }
        }
    }

    fn try_capture(&mut self, _key: usize) -> anyhow::Result<Exec> {
        self.refusals += 1;
        anyhow::bail!("not permitted")
    }

    // no eviction before capture: `held` can exceed `cap` at the
    // moment the failing capture runs — the resource that got
    // refused was never the bounded one.
    fn maybe_evict(&mut self) {
        while self.held.len() > self.cap {
            self.held.pop();
        }
    }
}
"#
            .to_string(),
            opt_pattern: r#"// opt_pattern: the cache types its recoverable refusals, sheds
// half the held set, tightens the cap to min(cur, max(floor,
// remaining)), retries ONCE, then parks capture behind a counted
// cooldown serving eager; a per-key sticky bit stops re-attempts
// for refused slots; eviction runs BEFORE the capture so peak
// instantiations never exceed the cap; refusals are always
// counted and logged at most four times then every 64th.
#![allow(dead_code)]

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum GraphErr {
    NotPermitted, // recoverable: capacity ladder
    OutOfDeviceMemory, // recoverable: capacity ladder
    KernelFault, // NOT recoverable: propagate
}

struct GraphCache {
    held: Vec<(usize, Exec)>,
    cap_cur: usize,
    cooldown: u32,
    refusals: u64,
    sticky_failed: std::collections::HashSet<usize>,
}

impl GraphCache {
    fn is_recoverable(e: GraphErr) -> bool {
        matches!(e, GraphErr::NotPermitted | GraphErr::OutOfDeviceMemory)
    }

    fn shed_half(&mut self) -> usize {
        let drop = usize::max(1, self.held.len() / 2);
        let dropped = drop.min(self.held.len());
        self.held.truncate(self.held.len() - dropped);
        dropped
    }

    /// capture with the typed ladder; `None` = serve eager this round.
    fn capture_with_fallback(&mut self, key: usize) -> Result<Option<Exec>, GraphErr> {
        if self.sticky_failed.contains(&key) || self.cooldown > 0 {
            self.cooldown = self.cooldown.saturating_sub(1);
            return Ok(None);
        }
        match self.capture(key) {
            Ok(exec) => return Ok(Some(exec)),
            Err(e) if Self::is_recoverable(e) => {
                let shed = self.shed_half();
                let remaining = self.held.len();
                let cur = self.cap_cur;
                // floor-bounded tighten: never below 8, never above
                // what the shed left.
                self.cap_cur = usize::min(cur, usize::max(8, remaining));
                match self.capture(key) {
                    Ok(exec) => {
                        self.note_refusal();
                        let _ = shed;
                        return Ok(Some(exec));
                    }
                    Err(e2) if Self::is_recoverable(e2) => {
                        self.note_refusal();
                        self.cooldown = 64;
                        return Ok(None);
                    }
                    Err(e2) => return Err(e2),
                }
            }
            Err(e) => return Err(e),
        }
    }

    fn note_refusal(&mut self) {
        // always counted, logged <= 4 then every 64th.
        self.refusals += 1;
        if self.refusals <= 4 || self.refusals % 64 == 0 {
            eprintln!("graph instantiation refused; falling back to eager (refusals={})", self.refusals);
        }
    }

    fn capture(&mut self, key: usize) -> Result<Exec, GraphErr> {
        // evict BEFORE capturing so peak instantiations never
        // exceed the cap — the refused resource is the bounded one.
        while self.held.len() >= self.cap_cur {
            if self.held.is_empty() { break; }
            let _ = self.held.remove(0); // LRU-oldest
        }
        if key % 2 == 0 {
            self.sticky_failed.insert(key);
            Err(GraphErr::NotPermitted)
        } else {
            Ok(Exec)
        }
    }
}

struct Exec;
"#
            .to_string(),
        },
        // ── R3 — the provenance-gated majority lock: a sampler may
        // emit its confident top-1 ahead of the draw ONLY at positions
        // whose copy provenance a backwards suffix lookup classifies
        // trustworthy — self-runs never lock, cross-transcriptions
        // from assistant-originated spans lock only onto the copied
        // token, novel positions lock only outside thinking — and the
        // whole gate is a pad-bit encoding, so gated-off is bit-exact ──
        // Source: lotar/dunno-engine patches/0084, Apache-2.0.
        KernelRule {
            rule_id: "provenance-gated-majority-emission-lock".to_string(),
            gpu_concept: r#"MECHANISM (the provenance-gated majority emission lock; category Compute — the gate rides the sampling kernel's emission path): a majority/sampling lock that skips the draw and emits the row's top-1 directly is only as safe as the POSITION's copy provenance — a position that is about to transcribe a trustworthy source can lock onto the majority token, while a position inside a self-repetition run MUST NOT (locking a self-run bakes the loop in). So the gate CLASSIFIES provenance first and arms the lock per class. THE SPECIMEN (lotar/dunno-engine patch 0084 @ 2f7bcb8d, "pgmd-and-answer-loop-guard", Apache-2.0; the kernel's own header verbatim: "// Provenance-Gated Majority Decoding (PGMD, Rule.pad != 0):" / "pad & 0x80000000u : lock_any       (NOVEL answer phase: emit x1 if p1 >= 0.5 i.e. Z <= 2.0)" / "pad & 0x40000000u : lock_if_token  (XSCRIBE: emit x1 if x1 == (pad & 0x00FFFFFFu) and p1 >= 0.5)" / "When rl.pad == 0 (PGMD off), this helper is never called -> 100% bit-exact baseline."). THE CLASSIFIER RUNS HOST-SIDE PER POSITION (zig/src/families/inkling2/pgmd.zig): a backwards suffix lookup over the conversation (max_k = 8, scan window `max_scan = 262_144`, min_k default 4) finds the longest prior occurrence of the position's context; then `lockFor` maps provenance → lock, the switch verbatim: ".self => .none," / ".xscribe => if (prov.copy_tok != none) .{ .lock_if_token = prov.copy_tok } else .none," / ".novel => if (!think_open) .lock_any else .none," — SELF-RUNS NEVER LOCK (the detector `isShortSelfRun` catches a period-1 run — ">= 3 identical tail tokens in reply" — and period-2..4 self-repetition — ">= p + 2 matching tail tokens" — so a loop's continuation is never majority-locked); CROSS-TRANSCRIPTIONS LOCK ONLY ONTO THE COPIED TOKEN (`lock_if_token(copy_tok)` — the emitted token must EQUAL the copy source, and the copy source's ORIGIN is checked (`isAssistantOrigin`: the hit inside assistant spans, role markers, or the reply itself — a user-text source never locks)); NOVEL POSITIONS LOCK ANYWHERE OUTSIDE THINKING (`lock_any` only while `think_open` is false — a reasoning block's novel positions keep their full distribution). THE KERNEL GATE IS CONFIDENCE-BOUNDED: `pgmd_majority_lock` computes the exact top-1 (the tie rule `(k > bk || (k == bk && i < bi))` — strictly-greater key, lower index on ties, the Issue-940 law) and the partition sum z; the emission fires only at `zt > 0.0f && zt <= 2.0f` — top-1 probability `1/zt >= 0.5` — and writes `PROB = 1.0f / zt` so downstream stays consistent. THE OFF STATE IS STRUCTURAL: the lock rides `Rule.pad` bit-encoding (bit 31 lock_any, bit 30 lock_if_token + a 24-bit token mask; `encodePad`/`decodePad`), `pad == 0` never calls the helper — the ungated kernel is byte-identical (the G3 demote is structural, not a branch). OPT-IN BY DEFAULT-OFF: `default_enabled: bool = false`, armed by `DUNNO_PGMD` then `TF_INKLING2_PGMD` (`parseEnabled` trims and compares; the process-cached toggle). SOURCE-REPORTED EFFECT (provenance, never a bar): +1 pass cost, 5.3x fewer minority draws. DECISION CONTENT: (a) PROVENANCE CLASSIFIES BEFORE ANY LOCK — the three classes (self / xscribe / novel) map to three different lock strengths, never one global rule; (b) SELF-RUNS ARE THE HARD REFUSAL — the periodicity detector runs BEFORE the suffix hit so a loop continuation never inherits a trustworthy classification; (c) THE XSCRIBE LOCK IS TOKEN-PINNED AND ORIGIN-CHECKED — only the copied token, only from assistant-originated text; (d) NOVEL LOCKS RESPECT THINKING — `lock_any` holds only outside an open think block; (e) THE CONFIDENCE BOUND IS PARTITION-EXACT — z ≤ 2.0 (p1 ≥ 0.5) computed from the same row the draw would read; (f) GATED-OFF IS BIT-EXACT BY STRUCTURE — pad == 0 skips the helper, never a runtime branch on the hot path. REGIME: autoregressive samplers with a majority/top-1 fast path; agent sessions where most reply tokens transcribe visible context (code, logs, quoted spans) but loop continuations and reasoning blocks must keep their distributions; engines that can carry a per-position lock from host to sampling kernel in side data. ANTI-REGIME: greedy-only serving (the draw IS the top-1 — nothing to gate); samplers whose top-1 reduction is tolerance-based (the confidence bound needs the exact partition sum); classifiers that skip the self-run detector (the loop-baking defect is THE failure this gate exists to refuse); locks armed inside reasoning blocks on novel positions (the think-block carve-out is load-bearing). KINSHIP (greps at authoring HEAD over src/domains/kernel_opt/corpus/, 3+ vocabularies — 'majority emission|sampling lock|lock_any', 'majority|quorum' (every kernel-side hit read — determinism prose, no owner), 'specdec.*gate|gate.*threshold|acceptance', 'suffix|backward match|copy.*draft', every hit read): the specdec-gate cluster (`specdec-gate-metric-normalized-by-drafts-per-round`, `specdec-gate-threshold-arch-normalized`, `specdec-gate-sticky-decline-tail-match-re-enable` — entries_gpu_161) owns ACCEPTANCE gating on DRAFTED multi-token rounds (the verify side of speculation) — THIS EMISION gating on the sampler's own draw (no drafter, no verify round; the gate decides whether the draw may be replaced by the top-1) — adjacent gate-on-confidence axes, compose (a specdec pipeline can carry both gates); `copy-drafts-verified-never-trusted-single-request-steps` (entries_gpu_173) owns the DRAFT-side twin — context-sourced draft candidates are verified, never trusted — THIS the emission-side twin (the copied token's provenance is checked, then the copy is still confidence-bounded before emission) — the provenance-never-trusted law composes across both; `gumbel-argmax-filtered-sampling-descent` + `topk-sampler-specialization-carries-general-tie-rule` (entries_gpu_98/20 family) own the sampler's TIE-RULE and specialization laws — THIS a new emission-gate axis beside them (the tie rule here is their exact first-index law carried into the lock path), compose; the answer-loop guard in the same patch (long_loop.zig: `answer_short_min_run` 512 / `answer_warm_in` 64 / `answer_long_min_repeat` 1024 — "high enough that legitimate code indentation/boilerplate never trips, while runaway heredoc/repetition cycles terminate cleanly") is recorded LANE INTEL per the verdict (agent-loop safety class, adjacent to the end-anchored loop-detector atoms — everystate B425's end-anchored clause owns the detector family), never landed. GRADE B−: a provenance classifier + a three-class lock matrix + an exact confidence bound, all CPU-fixture-testable as a pure classifier; suggestion-only, the win lives in sm_120 sampling paths the validator cannot host. NotBenchable-by-platform (the Batch-136 taxonomy posture). NO GOAT cells owed, asserted (NotBenchable-by-platform). P113: upstream's own landed decision — outbound-PR lane empty by construction. Source: lotar/dunno-engine @ 2f7bcb8d (v1.0.2, Apache-2.0) — patches/0084-pgmd-and-answer-loop-guard.patch: zig/kernels/cuda/sample.cu (the PGMD header comment; pgmd_majority_lock: the tie rule, the lo window, the zt ≤ 2.0 gate, the PROB write; the draw() call site); zig/src/families/inkling2/pgmd.zig (the constants max_k/max_scan/default_min_k/default_enabled; the pad bit encoding; lockFor's three-class switch; isShortSelfRun's period-1..4 clauses; isAssistantOrigin; classifySplit's backwards suffix walk; parseEnabled). T0 clone .raw/dunno-engine 2026-12-14, tip == verdict pin EXACT, quotes byte-verified at the pin. Quotes verbatim at the pin. Batch ~522 / Plan 498."#.to_string(),
            ref_shape: r"// ref_shape: the sampler locks onto the top-1 EVERYWHERE the
// draw looks peaked (or nowhere), with no provenance classifier —
// a position inside a repetition run locks just as eagerly as a
// clean transcription, baking the loop in; gated-off changes the
// hot path (a branch or a different reduction).
#![allow(dead_code)]

/// one lock rule for every position: confident top-1 wins.
/// no provenance, no carve-outs.
fn should_lock(z: f32, _position_class: PositionClass) -> bool {
    0.0 < z && z <= 2.0 // p1 >= 0.5, everywhere — self-runs included
}

enum PositionClass {
    SelfRun,
    Xscribe,
    Novel,
}

/// gated-off still pays: the hot path branches on the flag.
fn draw_with_flag(enabled: bool, logits: &[f32]) -> u32 {
    if enabled {
        0 // locked path
    } else {
        full_draw(logits) // same work, now behind a branch
    }
}

fn full_draw(_logits: &[f32]) -> u32 {
    0
}
"
            .to_string(),
            opt_pattern: r"// opt_pattern: the host classifies each position's copy
// provenance (self-run / cross-transcribe-from-assistant-origin /
// novel) by backwards suffix lookup BEFORE any lock; the lock
// matrix is three-class (self never locks; xscribe locks only the
// copied token; novel locks only outside thinking); the kernel
// emits the exact top-1 only when the partition sum z <= 2.0
// (p1 >= 0.5) AND the lock wants that token; pad == 0 never calls
// the helper, so gated-off is bit-exact.
#![allow(dead_code)]

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Provenance {
    SelfRun,
    Xscribe { copy_tok: Option<u32> },
    Novel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Lock {
    None,
    LockAny,
    LockIfToken(u32),
}

/// the three-class matrix: self runs are the hard refusal.
fn lock_for(prov: Provenance, think_open: bool) -> Lock {
    match prov {
        Provenance::SelfRun => Lock::None,
        Provenance::Xscribe { copy_tok } => match copy_tok {
            Some(t) => Lock::LockIfToken(t),
            None => Lock::None,
        },
        Provenance::Novel => {
            if !think_open {
                Lock::LockAny
            } else {
                Lock::None
            }
        }
    }
}

/// a period-1 run (>= 3 identical tail tokens) is a self-run —
/// detected BEFORE the suffix hit so loops never classify clean.
fn is_short_self_run(tail: &[u32]) -> bool {
    let n = tail.len();
    n >= 3 && tail[n - 1] == tail[n - 2] && tail[n - 2] == tail[n - 3]
}

/// the kernel gate: exact top-1 (strict >, lower-index ties) and
/// the partition bound z <= 2.0 (p1 >= 0.5).
fn pgmd_emit(z: f32, want: bool, top1: u32, lock: Lock) -> Option<(u32, f32)> {
    if !(z > 0.0 && z <= 2.0) {
        return None;
    }
    let hit = match lock {
        Lock::None => false,
        Lock::LockAny => want,
        Lock::LockIfToken(t) => want && top1 == t,
    };
    hit.then(|| (top1, 1.0 / z))
        }
    }

    /// gated-off: pad == 0 means the helper is never called — the
    /// incumbent path is byte-identical, no branch on the hot path.
    fn emission_gate(pad: u32) -> bool {
        pad != 0
    }
    "
                .to_string(),
            },
        ]
}
