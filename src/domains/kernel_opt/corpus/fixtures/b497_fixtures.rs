//! Batch 497 `kernel_opt` fixture preflight — the fusion reuse-admission
//! slice (Plan 474). Source: ggml-org/llama.cpp @ `5feeada592b0` (#34163,
//! the CUDA guard) + `a420321aa41a6` (#34108, the Metal guard), MIT; the
//! T0 clones `.raw/b497-*` 2026-12-12, both commits verified merged into
//! master, every quote byte-verified at the pins; clones removed at the
//! landing commit.
//!
//! ORIGINAL plain-Rust syntheses — zero upstream source pasted (the
//! corpus convention). The rule is a GPU-shaped fusion-admission law
//! whose elided-intermediate reuse guard is portable; the fixture pins
//! the portable half as a CPU model, disclosed:
//! - R1 `fusion-reused-intermediate-refusal`: the use-count guard over
//!   elided intermediates (exactly one use, counted per consuming SRC
//!   slot so mul(a, a) counts twice), the operand-identity arms (a mul
//!   whose two inputs are identical; a rope whose factor sources an
//!   elided intermediate), the never-written-buffer demonstrator (a
//!   second consumer of an elided intermediate reads a buffer the
//!   fused kernel never wrote — silent wrong numbers, no crash), and
//!   the planted control (an admitted chain's output equals the
//!   unfused reference, bit-identical).
//!
//! The faces (count-neutral, their OWNERS' files) carry no fixture
//! arms of their own — the argmax all-neg-inf atom, the
//! no-shared-input-no-barrier overlap atom and the estimator
//! NaN-exclusion atom are note edits on `entries_gpu_149`,
//! `entries_gpu_111` and sec `entries_04`.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b497_fixtures.rs`
//! at debug AND -O (both green, zero warnings).

#![allow(dead_code)]

// ── the CPU model: a tiny tensor graph ──────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Op {
    Norm,
    Mul,
    Rope,
    View,
    Store,
}

#[derive(Clone, Debug)]
struct Node {
    id: usize,
    op: Op,
    srcs: Vec<usize>,
}

#[derive(Clone, Debug, Default)]
struct Graph {
    nodes: Vec<Node>,
}

impl Graph {
    /// Uses counted per consuming SRC SLOT (the Metal spelling):
    /// mul(a, a) contributes TWO uses of `a`, because each operand slot
    /// reads the buffer the fused chain elides.
    fn use_count(&self, id: usize) -> usize {
        self.nodes
            .iter()
            .map(|n| n.srcs.iter().filter(|&&s| s == id).count())
            .sum()
    }

    fn node(&self, id: usize) -> &Node {
        self.nodes.iter().find(|n| n.id == id).expect("node exists")
    }
}

/// A fused chain: the kernel computes the whole chain but stores ONLY
/// the last node's buffer; every other member is elided (never written).
#[derive(Clone, Debug)]
struct Chain {
    members: Vec<usize>, // in execution order; last member = the stored node
}

impl Chain {
    fn elided(&self) -> Vec<usize> {
        self.members[..self.members.len() - 1].to_vec()
    }
    fn last(&self) -> usize {
        *self.members.last().unwrap()
    }
}

// ── the buffer plane ────────────────────────────────────────────────

/// `None` = the buffer was never written (the fused kernel elided it).
/// A consumer that reads `None` in the real engine reads whatever the
/// allocation held before the step — garbage that masquerades as data.
type Buffers = Vec<Option<f32>>;

/// The unfused reference: every node writes its own buffer, in order.
fn execute_unfused(graph: &Graph, inputs: &[f32]) -> Buffers {
    let mut bufs: Buffers = vec![None; graph.nodes.len() + 1];
    for (i, x) in inputs.iter().enumerate() {
        bufs[i] = Some(*x);
    }
    for n in &graph.nodes {
        let v = match n.op {
            Op::Norm => {
                let x = bufs[n.srcs[0]].expect("input written");
                x.abs().max(1.0) // a stable stand-in for the RMS scale
            }
            Op::Mul => {
                let a = bufs[n.srcs[0]].expect("input written");
                let b = bufs[n.srcs[1]].expect("input written");
                a * b
            }
            Op::Rope => {
                let a = bufs[n.srcs[0]].expect("input written");
                let f = bufs[n.srcs[1]].expect("input written");
                a + 0.25 * f // a stable stand-in for the rotation
            }
            Op::View | Op::Store => bufs[n.srcs[0]].expect("input written"),
        };
        bufs[n.id] = Some(v);
    }
    let _ = inputs;
    bufs
}

// ── the admission seam ──────────────────────────────────────────────

#[derive(Debug, PartialEq)]
enum Refusal {
    /// an elided intermediate is consumed by more than its chain successor
    ReusedElidedIntermediate { node: usize, uses: usize },
    /// the mul's two operand slots name the same node (mul(a, a))
    MulInputsIdentical { mul: usize },
    /// a rope non-consumer slot sources an elided intermediate (freq factors)
    RopeFactorFromChain { rope: usize, src: usize },
}

/// THE BUGGY SHAPE (the pre-fix admission): the chain's op sequence
/// matches, so the fusion is admitted — no independence check at all.
fn admit_unguarded(chain: &Chain) -> Result<(), Refusal> {
    let _ = chain;
    Ok(())
}

/// THE GUARD (the two engines, one law): each elided intermediate must
/// have EXACTLY ONE use (the Metal spelling, per consuming src slot),
/// and the CUDA operand-identity arms are refused by name before the
/// generic count even runs.
fn admit_guarded(graph: &Graph, chain: &Chain) -> Result<(), Refusal> {
    let elided = chain.elided();
    // (b) the CUDA operand-identity arms, checked first, typed by name
    for &m in &chain.members {
        let n = graph.node(m);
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
    // (a) the use-count guard: each elided intermediate exactly one use
    for &e in &elided {
        let uses = graph.use_count(e);
        if uses != 1 {
            return Err(Refusal::ReusedElidedIntermediate { node: e, uses });
        }
    }
    Ok(())
}

/// The fused execution: writes ONLY the chain's last node. In the real
/// engine the elided intermediates are never written — their buffers
/// keep whatever the allocation held before the step.
fn execute_fused_only_last_writes(graph: &Graph, chain: &Chain, inputs: &[f32]) -> Buffers {
    let mut bufs: Buffers = vec![None; graph.nodes.len() + 1];
    for (i, x) in inputs.iter().enumerate() {
        bufs[i] = Some(*x);
    }
    // walk the chain, computing into a scratch plane, storing only last
    let mut scratch: Buffers = vec![None; graph.nodes.len() + 1];
    for &m in &chain.members {
        let n = graph.node(m);
        let read = |bufs: &Buffers, s: usize, scratch: &Buffers| -> f32 {
            scratch[s].or(bufs[s]).expect("operand available")
        };
        let v = match n.op {
            Op::Norm => {
                let x = read(&bufs, n.srcs[0], &scratch);
                x.abs().max(1.0)
            }
            Op::Mul => {
                let a = read(&bufs, n.srcs[0], &scratch);
                let b = read(&bufs, n.srcs[1], &scratch);
                a * b
            }
            Op::Rope => {
                let a = read(&bufs, n.srcs[0], &scratch);
                let f = read(&bufs, n.srcs[1], &scratch);
                a + 0.25 * f
            }
            Op::View | Op::Store => read(&bufs, n.srcs[0], &scratch),
        };
        scratch[n.id] = Some(v);
    }
    bufs[chain.last()] = scratch[chain.last()];
    bufs
}

// ── builders ────────────────────────────────────────────────────────

/// n0 = input; norm(n0); mul(norm, b); rope(mul, f); store(rope)
/// Clean chain: every elided intermediate (norm, mul) has exactly one use.
fn clean_chain_graph() -> (Graph, Chain) {
    let g = Graph {
        nodes: vec![
            Node {
                id: 1,
                op: Op::Norm,
                srcs: vec![0],
            },
            Node {
                id: 2,
                op: Op::Mul,
                srcs: vec![1, 0],
            },
            Node {
                id: 3,
                op: Op::Rope,
                srcs: vec![2, 0],
            },
            Node {
                id: 4,
                op: Op::Store,
                srcs: vec![3],
            },
        ],
    };
    let chain = Chain {
        members: vec![1, 2, 3, 4],
    };
    (g, chain)
}

/// mul(a, a): the mul consumes the norm output through BOTH operand
/// slots — the CUDA arm and the per-slot use count both see the reuse.
fn mul_aa_graph() -> (Graph, Chain) {
    let g = Graph {
        nodes: vec![
            Node {
                id: 1,
                op: Op::Norm,
                srcs: vec![0],
            },
            Node {
                id: 2,
                op: Op::Mul,
                srcs: vec![1, 1],
            },
            Node {
                id: 3,
                op: Op::Rope,
                srcs: vec![2, 0],
            },
            Node {
                id: 4,
                op: Op::Store,
                srcs: vec![3],
            },
        ],
    };
    let chain = Chain {
        members: vec![1, 2, 3, 4],
    };
    (g, chain)
}

/// rope sources its FACTOR slot (slot >= 1) from the chain's own mul —
/// the factor buffer is never written by the fused kernel.
fn rope_factor_from_chain_graph() -> (Graph, Chain) {
    let g = Graph {
        nodes: vec![
            Node {
                id: 1,
                op: Op::Norm,
                srcs: vec![0],
            },
            Node {
                id: 2,
                op: Op::Mul,
                srcs: vec![1, 0],
            },
            Node {
                id: 3,
                op: Op::Rope,
                srcs: vec![2, 2],
            },
            Node {
                id: 4,
                op: Op::Store,
                srcs: vec![3],
            },
        ],
    };
    let chain = Chain {
        members: vec![1, 2, 3, 4],
    };
    (g, chain)
}

/// a SECOND consumer outside the chain: another mul reads the norm
/// output that the fused kernel never writes.
fn external_second_consumer_graph() -> (Graph, Chain) {
    let g = Graph {
        nodes: vec![
            Node {
                id: 1,
                op: Op::Norm,
                srcs: vec![0],
            },
            Node {
                id: 2,
                op: Op::Mul,
                srcs: vec![1, 0],
            },
            Node {
                id: 3,
                op: Op::Rope,
                srcs: vec![2, 0],
            },
            Node {
                id: 4,
                op: Op::Store,
                srcs: vec![3],
            },
            Node {
                id: 5,
                op: Op::Mul,
                srcs: vec![1, 0],
            }, // the second use
        ],
    };
    let chain = Chain {
        members: vec![1, 2, 3, 4],
    };
    (g, chain)
}

const INPUTS: [f32; 1] = [2.0];

// ── arms ────────────────────────────────────────────────────────────

/// `f497_r1a` THE REFUSAL BATTERY: the clean chain is admitted; every
/// reuse shape refuses BY NAME — mul(a, a), a rope factor sourced from
/// the chain, an external second consumer.
#[test]
fn f497_r1a_refusal_battery() {
    let (g, c) = clean_chain_graph();
    assert_eq!(admit_guarded(&g, &c), Ok(()));

    let (g, c) = mul_aa_graph();
    assert_eq!(
        admit_guarded(&g, &c),
        Err(Refusal::MulInputsIdentical { mul: 2 })
    );

    let (g, c) = rope_factor_from_chain_graph();
    assert_eq!(
        admit_guarded(&g, &c),
        Err(Refusal::RopeFactorFromChain { rope: 3, src: 2 })
    );

    let (g, c) = external_second_consumer_graph();
    assert_eq!(
        admit_guarded(&g, &c),
        Err(Refusal::ReusedElidedIntermediate { node: 1, uses: 2 })
    );
}

/// `f497_r1b` THE NEVER-WRITTEN DEMONSTRATOR: the unguarded admission
/// executes the fused kernel, whose second consumer reads a buffer the
/// kernel never wrote — the read returns the allocation's stale content
/// (None → the model's stand-in for garbage), silently wrong against
/// the unfused reference, with NO error surfaced. The guarded seam
/// refuses, so the wrong read cannot happen.
#[test]
fn f497_r1b_never_written_demonstrator() {
    let (g, c) = external_second_consumer_graph();

    // the buggy seam admits
    assert_eq!(admit_unguarded(&c), Ok(()));
    let fused = execute_fused_only_last_writes(&g, &c, &INPUTS);
    // node 5 (the second consumer) reads node 1's buffer: never written
    assert_eq!(fused[1], None, "the elided intermediate was never written");
    let stale_read = fused[1].unwrap_or(f32::NAN); // garbage masquerading as data
    assert!(
        stale_read.is_nan(),
        "the second consumer's operand is the never-written buffer, not a value"
    );

    // the reference writes everything; the two disagree SILENTLY
    let reference = execute_unfused(&g, &INPUTS);
    assert_ne!(
        fused[5], reference[5],
        "the fused read differs from the reference — and no error fired"
    );

    // the guarded seam refuses: the wrong read becomes impossible
    assert!(admit_guarded(&g, &c).is_err());
}

/// `f497_r1c` THE USE-COUNT SEMANTICS: uses are counted per consuming SRC
/// SLOT, so mul(a, a) is two uses of `a` — the count guard alone would
/// catch it, and the identity arm catches it first with a typed name.
#[test]
fn f497_r1c_use_count_edge_semantics() {
    let (g, _) = mul_aa_graph();
    assert_eq!(g.use_count(1), 2, "mul(a, a) reads `a` through both slots");
    // one consuming NODE, two consuming SLOTS — the distinction the two
    // engine guards sit on either side of.
    let consuming_nodes = g
        .nodes
        .iter()
        .filter(|n| n.srcs.iter().any(|&s| s == 1))
        .count();
    assert_eq!(consuming_nodes, 1);

    let (g, _) = clean_chain_graph();
    assert_eq!(g.use_count(1), 1);
    assert_eq!(g.use_count(2), 1);
}

/// `f497_r1d` THE PLANTED CONTROL: an admitted chain is value-preserving —
/// the fused execution (only the last node stored) produces the same
/// stored value as the unfused reference.
#[test]
fn f497_r1d_planted_control_value_preserving() {
    let (g, c) = clean_chain_graph();
    assert_eq!(admit_guarded(&g, &c), Ok(()));
    let fused = execute_fused_only_last_writes(&g, &c, &INPUTS);
    let reference = execute_unfused(&g, &INPUTS);
    assert_eq!(fused[c.last()], reference[c.last()]);
}
