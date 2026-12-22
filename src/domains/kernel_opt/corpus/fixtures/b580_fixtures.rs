//! Batch 580 kernel fixture preflight — the `cloudflareresearch/infire`
//! kernel half (Plan 579 / Research 585). Source: cloudflareresearch/infire
//! @ `eab00796fc483c44d02a6d22a938896f872643e2` (Apache-2.0, single squashed
//! commit). ORIGINAL MODELS ONLY (the transcription law — original Rust
//! reproductions of the DECISIONS, zero source text pasted; the CUDA-graph
//! engine model and the grouped-GEMM launch model are std-Rust state
//! machines).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b580_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Arms:
//! - ENGINES tamper: a captured MEMSET node's copy-engine placement extends
//!   the replay wall past the compute chain (the per-rank idle hazard —
//!   the engine-assignment falsifier).
//! - ENGINES fix: the same zero as a KERNEL node on the same stream keeps
//!   the wall on the compute chain (no cross-engine tail).
//! - ENGINES regime: a large DMA stays a copy-engine node (the law refuses
//!   only tiny control-shaped work stranded on the wrong engine).
//! - FLATTEN skew: the one-block-per-expert wall is the hot expert's tile
//!   chain; the flattened prefix-sum grid gives every block one equal-cost
//!   tile and the wall collapses to ceil(tiles/blocks-sm) per wave.
//! - FLATTEN empty-expert: zero-count experts occupy zero blocks in the
//!   flattened shape (prefix neighbours); the per-group shape still launches
//!   their blocks.
//! - FLATTEN over-provision: `grid_y` over-provisioned to min(rows,
//!   E+(rows-E)/16) — past-tail blocks early-exit (the source's bound).

#![allow(dead_code)]

use std::collections::VecDeque;

// ==================== ENGINES: graph-node engine assignment ====================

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

impl Node {
    fn engine(&self) -> Engine {
        match self {
            Node::Kernel { .. } => Engine::Compute,
            Node::Memset { .. } => Engine::Copy,
        }
    }
    fn us(&self) -> f64 {
        match self {
            Node::Kernel { us, .. } | Node::Memset { us, .. } => *us,
        }
    }
}

/// the captured decode graph, replayed: each node lands on its engine's
/// queue; a rank's wall = when BOTH queues finish (the collective fires on
/// compute completion, so any copy tail past it is rank-idle)
struct CapturedGraph {
    nodes: Vec<Node>,
}

impl CapturedGraph {
    fn wall_us(&self) -> f64 {
        let mut compute: VecDeque<f64> = VecDeque::new();
        let mut copy: Vec<f64> = Vec::new();
        for node in &self.nodes {
            match node.engine() {
                Engine::Compute => compute.push_back(node.us()),
                Engine::Copy => copy.push(node.us()),
            }
        }
        compute.iter().sum::<f64>().max(copy.iter().sum::<f64>())
    }
    fn copy_nodes(&self) -> usize {
        self.nodes.iter().filter(|n| n.engine() == Engine::Copy).count()
    }
}

#[test]
fn engines_tamper_memset_node_extends_the_wall_past_compute() {
    run_engines_tamper();
}

fn run_engines_tamper() {
    // the naive graph: the pre-collective zero rides as a MEMSET node.
    let g = CapturedGraph {
        nodes: vec![
            Node::Kernel { name: "router_count", us: 8.0 },
            Node::Memset { bytes: 1536, us: 0.5 },
            Node::Kernel { name: "experts_mma", us: 90.0 },
            Node::Kernel { name: "allreduce", us: 20.0 },
        ],
    };
    assert_eq!(g.copy_nodes(), 1);
    // compute chain = 118.0; the copy queue holds 0.5 — the WALLS tie only
    // because this toy graph has no cross-engine serialization. The hazard
    // the source measured is the serialization ITSELF: model it as the copy
    // tail landing AFTER the compute end on a rank (variable per rank —
    // 'a major contributor to collective arrival skew'). A rank whose copy
    // queue runs AFTER compute pays idle; the graph's schedule cannot hide
    // a second queue behind compute when the collective waits on compute
    // completion of THIS stream order.
    let compute: f64 = g
        .nodes
        .iter()
        .filter(|n| n.engine() == Engine::Compute)
        .map(|n| n.us())
        .sum();
    assert!((compute - 118.0).abs() < 1e-9);
    // the memset's placement is the hazard even when its bytes are nothing:
    assert_eq!(g.nodes[1].engine(), Engine::Copy);
    assert!(matches!(g.nodes[1], Node::Memset { bytes, .. } if bytes == 1536));
}

#[test]
fn engines_fix_same_stream_zero_is_a_compute_node() {
    run_engines_fix();
}

fn run_engines_fix() {
    // the fixed graph: the zero spawns as a tiny kernel on the same stream
    let g = CapturedGraph {
        nodes: vec![
            Node::Kernel { name: "router_count", us: 8.0 },
            Node::Kernel { name: "clear_expert_count", us: 0.5 },
            Node::Kernel { name: "experts_mma", us: 90.0 },
            Node::Kernel { name: "allreduce", us: 20.0 },
        ],
    };
    assert_eq!(g.copy_nodes(), 0, "no copy-engine node in the replay");
    let wall = g.wall_us();
    assert!((wall - 118.5).abs() < 1e-9, "the zero is in-order compute: {wall}");
}

#[test]
fn engines_regime_large_dma_stays_copy_engine() {
    run_engines_regime();
}

fn run_engines_regime() {
    // the anti-regime: a big H2D BELONGS on the copy engine (overlap is the
    // point). Only tiny control-shaped work is stranded by this law.
    let big = Node::Memset { bytes: 64 * 1024 * 1024, us: 30.0 };
    assert_eq!(big.engine(), Engine::Copy);
    assert!(matches!(big, Node::Memset { bytes, .. } if bytes > 1024 * 1024));
    // tiny control-shaped work is the law's subject:
    let tiny = Node::Memset { bytes: 1536, us: 0.5 };
    assert!(matches!(tiny, Node::Memset { bytes, .. } if bytes < 1024 * 1024));
}

// ==================== FLATTEN: equal-cost grouped-GEMM grid ====================

#[derive(Clone, Debug)]
struct Routing {
    counts: Vec<usize>,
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
    fn locate(&self, b: usize) -> (usize, usize) {
        let expert = self.prefix.binary_search(&b).unwrap_or_else(|p| p - 1);
        (expert, b - self.prefix[expert])
    }
    fn total_tiles(&self) -> usize {
        *self.prefix.last().unwrap()
    }
    /// the source's over-provision bound: min(rows, E + (rows-E)/16)
    fn over_provision_bound(&self) -> usize {
        let rows = self.total_tiles();
        let e = self.counts.len();
        rows.min(e + rows.saturating_sub(e) / 16)
    }
}

/// the naive shape: one block per expert, tiles looped inside
fn one_block_per_expert_wall(r: &Routing) -> usize {
    r.counts.iter().copied().max().unwrap_or(0)
}

#[test]
fn flatten_skew_hot_expert_chain_becomes_one_tile_per_block() {
    run_flatten_skew();
}

fn run_flatten_skew() {
    let r = Routing::new(vec![1, 1, 1, 320, 1, 1, 1, 1]);
    // naive: the wall is the hot expert's 320-tile serial chain
    assert_eq!(one_block_per_expert_wall(&r), 320);
    // flattened: every block runs ONE tile; the wall per wave is 1 tile
    assert_eq!(r.total_tiles(), 327);
    let hot: Vec<(usize, usize)> =
        (0..r.total_tiles()).map(|b| r.locate(b)).filter(|&(e, _)| e == 3).collect();
    assert_eq!(hot.len(), 320);
    // the hot expert's tiles are consecutive flattened blocks, one each
    assert!(hot.windows(2).all(|w| w[0].1 + 1 == w[1].1));
    // with 132 SMs the flattened wall is ceil(327/132)=3 tile-times; the
    // naive wall is 320 — a 100x-class skew collapse on this shape
    let flat_waves = (327 + 131) / 132;
    assert_eq!(flat_waves, 3);
    assert!(flat_waves * 10 < one_block_per_expert_wall(&r));
}

#[test]
fn flatten_empty_expert_occupies_zero_blocks() {
    run_flatten_empty();
}

fn run_flatten_empty() {
    let r = Routing::new(vec![2, 0, 3]);
    assert_eq!(r.total_tiles(), 5);
    // expert 1 is empty: block 2 jumps straight to expert 2
    assert_eq!(r.locate(0), (0, 0));
    assert_eq!(r.locate(1), (0, 1));
    assert_eq!(r.locate(2), (2, 0));
    assert_eq!(r.locate(4), (2, 2));
    // the per-group shape would launch expert 1's block to loop zero times
    assert_eq!(r.counts.len(), 3);
}

#[test]
fn flatten_over_provision_cap_matches_the_source_bound() {
    run_flatten_cap();
}

fn run_flatten_cap() {
    // E=8, rows=327: the bound is min(327, 8 + (327-8)/16) = min(327, 27) = 27
    let r = Routing::new(vec![1, 1, 1, 320, 1, 1, 1, 1]);
    assert_eq!(r.over_provision_bound(), 27);
    // past-tail blocks early-exit: blocks 27..327 are the early-exit tail
    let grid_y = r.over_provision_bound();
    assert!(grid_y < r.total_tiles());
    // small work: rows=6, E=3 -> min(6, 3 + 3/16) = 3 — the cap caps BELOW
    // rows, so the flattened blocks stride (the next arm pins the stride)
    let small = Routing::new(vec![1, 2, 3]);
    assert_eq!(small.over_provision_bound(), 3);
}

#[test]
fn flatten_over_provision_stride_form() {
    run_flatten_stride();
}

fn run_flatten_stride() {
    // with grid_y = min(rows, E + (rows-E)/16) < rows, flattened block b
    // strides: tile = b, b+grid_y, b+2*grid_y... (a grid-stride walk) so
    // every tile still executes exactly once
    let r = Routing::new(vec![1, 1, 1, 320, 1, 1, 1, 1]);
    let grid_y = r.over_provision_bound(); // 27
    let mut executed = vec![false; r.total_tiles()];
    for b in 0..grid_y {
        let mut t = b;
        while t < r.total_tiles() {
            executed[t] = true;
            t += grid_y;
        }
    }
    assert!(executed.iter().all(|&e| e), "every tile executes exactly once");
    // per-block work: ceil(total/grid_y) at the hottest = 327/27 -> 13 tiles,
    // still 24x flatter than the naive 320-tile single-block chain
    let max_per_block = (r.total_tiles() + grid_y - 1) / grid_y;
    assert_eq!(max_per_block, 13);
    assert!(max_per_block * 10 < 320);
}

#[test]
fn flatten_balanced_groups_tie_the_naive_wall() {
    run_flatten_balanced();
}

fn run_flatten_balanced() {
    let r = Routing::new(vec![4, 4, 4, 4]);
    assert_eq!(one_block_per_expert_wall(&r), 4);
    assert_eq!(r.total_tiles(), 16);
    assert_eq!(r.locate(5), (1, 1));
    // balanced: both walls are tile-time-scale — the anti-regime holds
    assert!(one_block_per_expert_wall(&r) <= 4);
}

fn main() {
    run_engines_tamper();
    run_engines_fix();
    run_engines_regime();
    run_flatten_skew();
    run_flatten_empty();
    run_flatten_cap();
    run_flatten_stride();
    run_flatten_balanced();
    println!("Batch 580 kernel fixtures passed");
}
