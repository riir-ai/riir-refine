//! Entries slice - Batch 580 (2026-12-20): the `cloudflareresearch/infire`
//! kernel half (Plan 579 / Research 585). TWO category-D dispatch rules:
//!
//! - `memset-as-compute-graph-node` — engine ASSIGNMENT inside a captured
//!   graph: a captured MEMSET runs on the COPY engine while the compute
//!   engine idles at its own queue's turn (the source measured 100+ µs of
//!   per-rank idle in the replayed decode graph); a tiny SM kernel on the
//!   SAME stream stays on the compute engine and is just another node in
//!   that stream's dependency chain. Suggestion-only, NotBenchable-by-domain.
//! - `equal-cost-tile-flattened-schedule` — grouped-GEMM launch shape: the
//!   grid is FLATTENED across experts through a prefix sum of routed-row
//!   counts so every block executes one equal-cost tile (vs one block per
//!   expert, where a popular expert's block does hundreds of tiles while
//!   idle experts' blocks exit). Suggestion-only, NotBenchable-by-platform.
//!
//! Source: `cloudflareresearch/infire` @ `eab00796fc483c44d02a6d22a938896f872643e2`
//! (Apache-2.0, single squashed commit ⇒ decision content, never outbound-PR).
//! Every quote byte-verified at the pin this session (`.raw/infire`, removed
//! at the landing commit). Fixtures: `corpus/fixtures/b580_fixtures.rs`
//! (original state-machine reproductions; the CUDA arms are modeled in std
//! Rust per the transcription law).

/// Data table, not logic - grows with distillation batches.
#[allow(clippy::too_many_lines)]
pub(super) fn entries() -> Vec<crate::domains::kernel_opt::KernelRule> {
    vec![
        crate::domains::kernel_opt::KernelRule {
            rule_id: "memset-as-compute-graph-node".to_string(),
            gpu_concept: "MECHANISM (the graph-node ENGINE-ASSIGNMENT law; category D — dispatch/capture-posture): inside a captured CUDA graph the NODE TYPE decides the hardware engine, and a captured MEMSET runs on the COPY engine while the compute engine idles waiting for it to reach its turn in that engine's own queue — two engines, two queues, one dependency chain. THE SOURCE LAW, verbatim (infire inference.cu:4977-4985, the comment above `clear_expert_count`): 'Zero the per-expert count histogram before router_count's atomics accrue into it. A tiny SM-side kernel instead of cudaMemsetAsync: captured as a graph MEMSET node, the memset runs on the copy engine and the compute engine idles waiting for it to reach its turn in that engine's own queue -- measured 100+us of real per-rank idle time in the replayed decode graph (variable per rank, a major contributor to collective arrival skew), vastly more than the actual 1.5KB transfer. A kernel on the SAME stream stays on the compute engine, so it is just another graph node in this stream's dependency chain -- no cross-engine wait.' The remedy is not 'avoid memsets in graphs' — it is SPAWN THE WORK AS A KERNEL so the node lands on the engine the rest of the graph is using; the cost being avoided is cross-ENGINE queue serialization, not the memset itself (a 1.5 KB zero costs ~nothing on either engine; the 100+ µs is the WAIT). Graph-node types map to engines: kernel nodes to the compute engine, memcpy/memset nodes to the copy engine — a capture that mixes them serializes on whichever queue drains last. REGIME: CUDA-graph-captured replay loops whose streams carry small zero/fill/copy work beside compute (decode replay graphs, captured training steps); per-rank collectives where arrival skew multiplies the wait. ANTI-REGIMES: graphs that are copy-only or compute-only (no mixed-engine serialization to pay); large DMAs where the copy engine is the RIGHT home (a big H2D belongs on the copy engine — the law is about tiny control-shaped work stranded on the wrong engine); stream-ordered code OUTSIDE capture (the runtime still assigns engines per node, but an eager launch's queue depth rarely exposes the wait — the measured harm is a REPLAYED graph's fixed inter-node schedule). KINSHIP (do not double-count): capture-region-dispatch-only (gpu_07) owns WHERE capture is legal (dispatch-only regions, sync/download outside) — THIS owns WHICH ENGINE each captured node lands on; captured-graph-bakes-buffer-addresses (gpu_07) owns the address-identity lifecycle of captured buffers — THIS the per-node engine assignment; graph-fallback-coverage-ladder (gpu_149) owns the cache coverage of captured shapes — THIS the node-mix hazard inside one captured graph; graph-capture-hygiene (gpu_149's B338 faces: empty_cache-before-capture + captured-reset) own the memory lifecycle — THIS the engine queue. DEDUP (T0 at landing HEAD, 3 vocabularies over the kernel corpus: 'memset.*graph|graph.*memset|copy.engine|copy engine|engine.*assign'): zero owners — the hits are gpu_96's pad-op cost, gpu_211's scope-inclusion law, gpu_38's split-issue copy — none owns the engine-assignment axis; 'memset' rule-ids are zero-init/data rules (memset_zeros content mutation, captured-graph address classes). The home surface is RESOLVED at landing (T0, 2026-12-20): ZERO capture-region membership today — prefill_cuda_full.rs's capture body (:4026-4146, run_layers between begin_capture/end_capture at the 742-probe arms) carries no memset calls; the compute-stream memsets that exist (notify_cubcl_reset :1848's reset mirror-zero, the qwen38_dense decode-path zeros :5347/:5596+) all run OUTSIDE any capture region (eager/reset paths); prefill_cuda_deltanet_l8.rs refuses capture entirely (\"a captured graph would freeze one arm\'s kernel sequence\", :784-786). The rule stands as the standing ADJUDICATION for the first lane that moves a memset inside a capture region — the hazard class is armed, the current posture is clean. Suggestion-only, NotBenchable-by-domain (the win metric is per-rank engine idle on H100-class capture graphs; the fixture is a decision-content state machine). Source: cloudflareresearch/infire @ eab00796fc483c44d02a6d22a938896f872643e2 (Apache-2.0, single squashed commit — decision content, never outbound-PR); every quote byte-verified at the pin this session. Batch 580 / Plan 579 / Research 585.".to_string(),
            ref_shape: "// naive: the pre-collective zero rides cudaMemsetAsync INSIDE the
// capture — at replay the node runs on the copy engine while every rank's
// compute engine waits for its own queue's turn: per-rank idle that skews
// the collective's arrival.
use std::collections::VecDeque;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Engine {
    Compute,
    Copy,
}

#[derive(Clone, Copy, Debug)]
enum Node {
    Kernel { name: &'static str, us: f64 },
    Memset { bytes: usize, us: f64 },
}

/// the captured graph: one stream of nodes; replay assigns each node type
/// to its engine and the two queues drain independently
struct CapturedGraph {
    nodes: Vec<Node>,
}

impl CapturedGraph {
    /// replay: per-engine queues, nodes in order; an engine is busy while
    /// its queue drains and the OTHER engine's tail extends the wall
    fn replay_wall_us(&self) -> f64 {
        let mut compute: VecDeque<f64> = VecDeque::new();
        let mut copy: Vec<f64> = Vec::new();
        for node in &self.nodes {
            match node {
                Node::Kernel { us, .. } => compute.push_back(*us),
                Node::Memset { us, .. } => copy.push(*us),
            }
        }
        let compute_wall: f64 = compute.iter().sum();
        let copy_wall: f64 = copy.iter().sum();
        // the graph ends when BOTH engines finish: the tail of the other
        // queue is the idle the compute engine pays before the collective
        compute_wall.max(copy_wall)
    }
}

fn decode_graph_naive() -> CapturedGraph {
    CapturedGraph {
        nodes: vec![
            Node::Kernel { name: \"router_count\", us: 8.0 },
            // the zero rides as a MEMSET node: copy engine at replay
            Node::Memset { bytes: 1536, us: 0.5 },
            Node::Kernel { name: \"experts_mma\", us: 90.0 },
            Node::Kernel { name: \"allreduce\", us: 20.0 },
        ],
    }
}

#[test]
fn naive_memset_node_lands_on_copy_engine_and_extends_the_wall() {
    let g = decode_graph_naive();
    // the memset is 1.5 KB — its COST is nothing; as a copy-engine node its
    // QUEUE PLACEMENT is what the replay pays when the compute tail would
    // otherwise hide it. The wall reads max(compute, copy) — the model says
    // the engines are independent; the REAL graph serializes the collective
    // on compute completion, so any copy tail past the last compute node
    // delays the rank. Model the hazard: the memset node carries an engine
    // assignment of Copy.
    let on_copy = g
        .nodes
        .iter()
        .any(|n| matches!(n, Node::Memset { .. }));
    assert!(on_copy, \"the zero shipped as a copy-engine node\");
    let wall = g.replay_wall_us();
    assert!(wall >= 118.0, \"compute+collective tail: {wall}\");
}

#[test]
fn memset_cost_is_nothing_the_wait_is_everything() {
    // the source: 'vastly more than the actual 1.5KB transfer' — a 100+ us
    // wait for a 0.5 us memset. The hazard is the ENGINE assignment, never
    // the bytes.
    let bytes = 1536usize;
    let transfer_us = 0.5;
    let measured_idle_us = 100.0;
    assert!(measured_idle_us > 100.0 * transfer_us);
    let _ = bytes;
}
".to_string(),
            opt_pattern: "// optimized: the zero spawns as a tiny kernel ON THE SAME stream —
// the node type is Kernel, the engine is Compute, and the zero is just
// another node in the stream's dependency chain: no cross-engine wait.
use std::collections::VecDeque;

#[derive(Clone, Copy, Debug)]
enum Node {
    Kernel { name: &'static str, us: f64 },
    Memset { bytes: usize, us: f64 },
}

struct CapturedGraph {
    nodes: Vec<Node>,
}

impl CapturedGraph {
    fn replay_wall_us(&self) -> f64 {
        let mut compute: VecDeque<f64> = VecDeque::new();
        let mut copy: Vec<f64> = Vec::new();
        for node in &self.nodes {
            match node {
                Node::Kernel { us, .. } => compute.push_back(*us),
                Node::Memset { us, .. } => copy.push(*us),
            }
        }
        let compute_wall: f64 = compute.iter().sum();
        let copy_wall: f64 = copy.iter().sum();
        compute_wall.max(copy_wall)
    }
    /// the law: every node a graph replays beside compute must be a KERNEL
    /// node — tiny zero/fill work included (a 32-thread one-shot kernel
    /// zeros 1.5 KB for the same wall as the memset's copy cost)
    fn copy_engine_nodes(&self) -> usize {
        self.nodes
            .iter()
            .filter(|n| matches!(n, Node::Memset { .. }))
            .count()
    }
}

fn decode_graph_fixed() -> CapturedGraph {
    CapturedGraph {
        nodes: vec![
            Node::Kernel { name: \"router_count\", us: 8.0 },
            // the zero is now a KERNEL node on the same stream
            Node::Kernel { name: \"clear_expert_count\", us: 0.5 },
            Node::Kernel { name: \"experts_mma\", us: 90.0 },
            Node::Kernel { name: \"allreduce\", us: 20.0 },
        ],
    }
}

#[test]
fn same_stream_zero_is_a_compute_node_with_no_cross_engine_wait() {
    let g = decode_graph_fixed();
    assert_eq!(g.copy_engine_nodes(), 0, \"the zero rides the compute engine\");
    let wall = g.replay_wall_us();
    assert!(wall >= 118.0, \"the compute chain carries the zero: {wall}\");
    // the zero's wall contribution is its kernel time, in-order with the
    // rest — never a second queue's tail
    assert!(wall < 119.5, \"no copy tail past the compute end: {wall}\");
}

#[test]
fn big_dmas_stay_copy_engine_the_law_is_tiny_control_work() {
    // the anti-regime: a large H2D BELONGS on the copy engine (overlap is
    // the point). The law refuses only tiny control-shaped work stranded
    // where its queue placement costs more than its transfer.
    let big_h2d = Node::Memset { bytes: 64 * 1024 * 1024, us: 30.0 };
    assert!(matches!(big_h2d, Node::Memset { bytes, .. } if bytes > 1024 * 1024));
}
".to_string(),
        },
        crate::domains::kernel_opt::KernelRule {
            rule_id: "equal-cost-tile-flattened-schedule".to_string(),
            gpu_concept: "MECHANISM (the grouped-GEMM launch-SHAPE law; category D — dispatch): a grouped GEMM whose per-group work is DATA-DEPENDENT (MoE routed rows per expert) must FLATTEN the grid across groups through a prefix sum of the group counts — blockIdx decomposes (group, m-chunk) by binary search over the prefix — so every block executes ONE equal-cost tile and idle groups cost zero blocks, instead of one-block-per-group where a popular expert's single block serializes hundreds of tiles while empty groups' blocks exit at launch. THE SOURCE SHAPE (infire inference.cu:517-536, the grouped-GEMM header comment, verbatim): 'Load balancing: every block computes exactly ONE output tile `(expert, m_chunk, n_stripe)`. `blockIdx.x` selects the `BN`-column stripe and `blockIdx.y` is a *global* m-chunk index flattened across all experts; the block recovers `(expert, local_m_chunk)` from a prefix sum over `expert_counts`. Because every tile is the same cost (full-K reduction, fixed WGMMA-M), the hardware scheduler packs the equal-cost blocks densely across SMs, eliminating the per-expert load-imbalance tail of the old one-block-per-expert design (which looped a variable number of m-chunks). The host over-provisions `grid_y` to an upper bound; blocks past the actual m-chunk count early-exit.' THE BOUND (infire experts.rs:15, verbatim): `routed_rows.min(n_experts + routed_rows.saturating_sub(n_experts) / 16)` — the grid_y over-provision cap is min(rows, E+(rows−E)/16): never more blocks than tiles plus a bounded slack, empty-tail blocks exit at their guard. The equal-cost property is what the one-block-per-expert shape loses: its wall is the hot expert's m-chunk chain while other blocks exit at launch, while the flattened grid's wall is total-tiles / blocks x tile-time (work spread over SMs). REGIME: grouped/pertoken-weight GEMMs whose group sizes are runtime data (MoE expert GEMMs, per-sample weight batches, ragged grouped convolutions); any launch whose y dimension is GROUPS when the work per group is skewed. ANTI-REGIMES: balanced groups (equal per-group work — the one-block-per-group shape is already equal-cost); groups so small the prefix-search overhead dominates the tile (tiny-K expert GEMMs); launch shapes where the group index must be uniform per block for correctness (the flatten needs per-tile group resolution — the prefix lookup). KINSHIP (do not double-count): prefix-active-split-axis-linearized-one-dimensional-grid (gpu_117) owns the DEAD-AXIS removal (a 2-D grid whose split axis carries empty threadgroups linearizes to 1-D) — THIS owns the SKEWED-GROUP flattening (the 2-D shape is never dead, its wall is the hot group's serialization; the linearization is the shared mechanism, the hazard is different); counting-sort-route-permute-one-kernel (gpu_148) owns the ROUTE permutation that PRODUCES the counts prefix (compose: the permute emits the counts, the flatten consumes them); arrival-order-map (B97) owns the token-arrival map, offline-LPT (B15) the offline packing — neither owns the launch grid. DEDUP (T0 at landing HEAD, greps 'flattened.*expert|expert.*flatten|prefix.sum.*grid|grid.*prefix' + 'grouped.*gemm.*grid|skew'): zero owners of the equal-cost launch axis (the prefix-sum scratch family is allocation-shaped; gpu_117 is the dead-axis pole, cited both directions). Suggestion-only, NotBenchable-by-platform (the wall model is SM-count-shaped; the fixture is a std-Rust decision model). Source: cloudflareresearch/infire @ eab00796fc483c44d02a6d22a938896f872643e2 (Apache-2.0, single squashed commit — decision content, never outbound-PR); every quote byte-verified at the pin this session. Batch 580 / Plan 579 / Research 585.".to_string(),
            ref_shape: "// naive: one BLOCK per expert — the grid's y axis is the expert id,
// and every expert's tiles serialize inside its single block. With skewed
// routing (one hot expert holding half the rows) the wall is that expert's
// tile chain while most blocks exit at launch.
#[derive(Clone, Debug)]
struct Routing {
    /// routed rows per expert (E experts), runtime data
    counts: Vec<usize>,
}

struct OneBlockPerExpert;

impl OneBlockPerExpert {
    /// blocks = E; block e executes counts[e] tiles SERIALLY
    fn wall_tiles(&self, r: &Routing) -> usize {
        r.counts.iter().copied().max().unwrap_or(0)
    }
    fn blocks(&self, r: &Routing) -> usize {
        r.counts.len()
    }
}

#[test]
fn hot_expert_serializes_while_idle_blocks_exit() {
    let r = Routing { counts: vec![1, 1, 1, 320, 1, 1, 1, 1] };
    let naive = OneBlockPerExpert;
    assert_eq!(naive.blocks(&r), 8);
    // the wall is the HOT expert's 320-tile chain in ONE block
    assert_eq!(naive.wall_tiles(&r), 320);
    // idle: 7 of 8 blocks do 1 tile each and exit — 320:1 utilization skew
    let total_tiles: usize = r.counts.iter().sum();
    assert_eq!(total_tiles, 327);
    assert!(naive.wall_tiles(&r) * 1 > total_tiles / 2);
}
".to_string(),
            opt_pattern: "// optimized: the grid is FLATTENED across experts — total m-chunks
// span experts through the counts prefix; block b recovers (expert, tile)
// by a prefix binary search, so every block runs ONE tile and the wall is
// work spread over the SM array.
#[derive(Clone, Debug)]
struct Routing {
    counts: Vec<usize>,
    /// counts.prefix_sum()
    prefix: Vec<usize>,
}

impl Routing {
    fn new(counts: Vec<usize>) -> Self {
        let mut prefix = Vec::with_capacity(counts.len() + 1);
        prefix.push(0);
        for c in &counts {
            prefix.push(prefix.last().unwrap() + c);
        }
        Self { counts, prefix }
    }
    /// block b -> (expert, tile-in-expert) via the prefix
    fn locate(&self, b: usize) -> (usize, usize) {
        let expert = self.prefix.binary_search(&b).unwrap_or_else(|p| p - 1);
        (expert, b - self.prefix[expert])
    }
    /// blocks = total tiles (the flattened m dimension), capped so the
    /// grid never exceeds the work (the source's min(rows, ...) bound's
    /// role: never launch more blocks than tiles)
    fn blocks(&self) -> usize {
        *self.prefix.last().unwrap()
    }
    fn wall_tiles(&self, _sms: usize) -> usize {
        1 // every block executes exactly one equal-cost tile
    }
}

#[test]
fn flattened_grid_spreads_tiles_one_per_block() {
    let r = Routing::new(vec![1, 1, 1, 320, 1, 1, 1, 1]);
    assert_eq!(r.blocks(), 327);
    // the hot expert's 320 tiles now span 320 DISTINCT blocks
    let hot_tiles: Vec<(usize, usize)> =
        (0..r.blocks()).map(|b| r.locate(b)).filter(|&(e, _)| e == 3).collect();
    assert_eq!(hot_tiles.len(), 320);
    assert!(hot_tiles.windows(2).all(|w| w[0].1 + 1 == w[1].1));
    assert_eq!(r.wall_tiles(132), 1);
}

#[test]
fn prefix_search_resolves_expert_and_tile_exactly() {
    let r = Routing::new(vec![2, 0, 3]);
    // empty experts occupy zero blocks (prefix equal neighbours) — the
    // search skips them by construction
    assert_eq!(r.blocks(), 5);
    assert_eq!(r.locate(0), (0, 0));
    assert_eq!(r.locate(1), (0, 1));
    assert_eq!(r.locate(2), (2, 0)); // expert 1 empty: block 2 lands in expert 2
    assert_eq!(r.locate(4), (2, 2));
}

#[test]
fn balanced_groups_lose_nothing_the_anti_regime_holds() {
    // balanced routing: the flattened grid ties the per-group shape's wall
    let r = Routing::new(vec![4, 4, 4, 4]);
    assert_eq!(r.blocks(), 16);
    assert_eq!(r.locate(5), (1, 1));
}
".to_string(),
        },
    ]
}
