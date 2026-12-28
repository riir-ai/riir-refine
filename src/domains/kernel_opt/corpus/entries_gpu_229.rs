//! Entries slice — Batch 624 (2026-12-28): the mlx PR #5229 + #5217
//! JACCL host-orchestration `kernel_opt` half (Plan 615 / Research 619
//! the controlling record — verdict YES B−, delegated-owner session
//! `39866026-3e01-453e-a377-59a7594e2178` r1 REVISE, 8 fixes verified;
//! expired-lease takeover zed-98edcf02@4090 same day, T0/T0b receipts of
//! katgpt-rs-cd@amo preserved). Source: ml-explore/mlx PR #5229 "More
//! optimizations for JACCL!" (merge `de54280a69d82dbdb0e7394b696773e79
//! 61317cc`, head `031eed36`, 9 commits) + base PR #5217 (merge
//! `692952e7`, 6 commits) — Apple's RDMA-over-Thunderbolt/InfraBand
//! collective host engines, MIT in-tree. The 13 cited commit shas are
//! PR-HEAD commits (refs/pull/{5229,5217}/head), absent from main's
//! history — T0 byte-verified them there. The shape below is an
//! ORIGINAL minimal Rust model of the law (C++ source never pasted).
//! `NotBenchable`-by-domain (no validator hosts a 4-node Mac RDMA
//! cluster; the Batch-136 annotation class). Fixture preflight:
//! `corpus/fixtures/b615_fixtures.rs`, debug AND -O.

use crate::domains::kernel_opt::corpus::KernelRule;

/// Data table, not logic.
#[must_use]
pub fn entries() -> Vec<KernelRule> {
    vec![cut_through_hop_reduces_inplace_and_forwards_recv_buffer_zero_copy()]
}

fn cut_through_hop_reduces_inplace_and_forwards_recv_buffer_zero_copy() -> KernelRule {
    KernelRule {
        rule_id: "cut-through-hop-reduces-inplace-and-forwards-recv-buffer-zero-copy".to_string(),
        gpu_concept: r"MECHANISM (multi-hop collectives — ring all-reduce / reduce-scatter / mesh gather; category: memory access + fusion, the buffer-IDENTITY law): an intermediate hop of a distributed collective reduces the incoming slice IN PLACE into its own receive buffer and forwards THAT buffer zero-copy, instead of staging an intermediate output buffer and re-copying into a send buffer. THE LAW (mlx #5229 `e79c4dac`, the per-QP cut-through commit, source-reported over a 4xM5-Ultra JACCL cluster): 'reduces in_ptr in-place into recv_buffer on the recv thread and forwards recv_buffer zero-copy on the send thread ... eliminating intermediate out_ptr reads/writes and send_buffer copies'. Each hop saves one full read AND one full write of every byte it forwards — at ring scale (N-2 forwarding hops) that is 2(N-2) buffer passes eliminated per collective. THE ENABLING FACT (load-bearing — the zero-copy forward is impossible without it): receive buffers are registered to BOTH QPs' protection domains, so a buffer the NIC receives into is also one it may send from — the RDMA verbs family (SPSC queues per direction, tag-bit WR-id encoding with `0x80` marking reduce-phase work, dual-PD registration, inline-512 ScatterReduceSync) is R1's enabling-notes, not standalone rules. THE REDUCE ARITY: the in-place fold is legal because every hop's contribution is ASSOCIATIVE into the arriving buffer; the LAST hop writes to the output, never a forward. THE NUMERICS RIDER (compose with `cross-rank-reduce-pins-rank-order-not-ring-order`, entries_gpu_102): the hop fold follows RING order, not rank order — the float sum's association order is the ring topology itself — so the law is NEVER usable under a bit-identity contract across topologies; ranks agree within one collective run, and the fold order is a disclosed property of the chosen ring, never an accident. REGIME: multi-hop host-orchestrated collectives (RDMA ring/mesh, NUMA multi-hop, multi-NIC pipelines) where an intermediate hop stages bytes it could fold and forward; any per-hop copy whose only purpose is buffer-format conversion between the receive and send sides. ANTI-REGIME: single-hop transfers (nothing to forward — the copy IS the delivery); hops that must TRANSFORM the payload before forwarding (format conversion, dtype cast — the transform needs its own buffer); a consumer that reads the intermediate out_ptr while the collective runs (the staging buffer is the read-side snapshot — cut-through removes it); a bit-identity contract across differing topologies (the ring-order rider). KINSHIP, compose never merge: `splitk-reduce-consumed-in-place-by-consumer-kernel` (entries_gpu_163) is the ONE-terminal-consumer pole — the in-place fold there serves a fixed consumer that reads the buffer itself; THIS is the per-hop consume-AND-forward pole, where the buffer's next reader is the wire, not a kernel; the entries_gpu_07 NCCL rider (receive-grants-reuse credit, `buffer-handle-rotation...` ~:109) owns the CREDIT law that makes buffer reuse between receive and send legal — this rule spends that credit across a forwarding chain; `peer-mailbox-rotation-depth-reader-residency-plus-one` (entries_gpu_148) owns the recycle-depth law for buffers that outlive a launch. UPSTREAM: present at the merge pin `de54280a` — decision content, never a PR (P113: both PRs merged). FIXTURE f624_r1: the forwarding chain's per-hop traffic counts halve under cut-through (in-place fold + zero-copy forward vs stage-and-copy), byte-identical payloads at every hop, the last hop writes the output. SOURCE: ml-explore/mlx @ merge `de54280a69d82dbdb0e7394b696773e7961317cc` (MIT), PR #5229 commit `e79c4dac` (the cut-through law, verbatim above) + `44e09a7e` (the fused all_reduce dispatch the cut-through hops serve); T0 byte-verified on refs/pull/5229/head by katgpt-rs-cd@amo (commit-message leg 32/32 + hunk leg 8/8, 2026-12-26). Batch 624 / Plan 615 / Research 619.".to_string(),
        ref_shape: r"// ref_shape: every intermediate hop STAGES the slice — a full read
// of the incoming buffer into an intermediate out buffer, then a full
// copy into a separate send buffer. Two extra passes per byte, per hop.
#![allow(dead_code)]

struct RecvBuffer {
    bytes: Vec<u8>,
}

struct Hop {
    recv: RecvBuffer,   // what the wire delivered (already carries prior
                        // ranks' partial sums for our slice)
    out: Vec<u8>,       // intermediate staging — read into, then copied
    send: Vec<u8>,      // separate send staging — the wire reads from here
}

impl Hop {
    /// Receive-reduce-forward with staging: out is a full copy of recv,
    /// then send is a full copy of out.
    fn step(&mut self, peer_bytes: &[u8], our_partial: &[u8]) -> usize {
        debug_assert_eq!(peer_bytes.len(), our_partial.len());
        self.out = vec![0_u8; peer_bytes.len()];
        for (o, (p, mine)) in self.out.iter_mut().zip(peer_bytes.iter().zip(our_partial)) {
            *o = p.wrapping_add(*mine); // the reduce lands in OUT, not recv
        }
        self.send = self.out.clone(); // the copy the cut-through deletes
        self.send.len()
    }
}

#[test]
fn every_hop_pays_two_extra_passes() {
    let mut hop = Hop {
        recv: RecvBuffer { bytes: vec![] },
        out: vec![],
        send: vec![],
    };
    let payload = vec![1_u8; 4096];
    let forwarded = hop.step(&payload, &vec![2_u8; 4096]);
    assert_eq!(forwarded, 4096);
    // out AND send both hold full copies of what recv already carried
    assert_eq!(hop.out.len() + hop.send.len(), 2 * 4096);
}
"
        .to_string(),
        opt_pattern: r"// opt_pattern: the hop folds IN PLACE into the receive buffer it
// already owns and forwards THAT buffer — the send side reads recv,
// out_ptr staging and the send_buffer copy both vanish.
#![allow(dead_code)]

struct CutThroughHop {
    recv: Vec<u8>, // registered to BOTH QPs' protection domains — the
                   // buffer the NIC receives into is one it may send from
}

impl CutThroughHop {
    /// Reduce in place + forward zero-copy: no `out`, no `send`.
    /// Returns the forwardable view of the receive buffer.
    fn step<'a>(&'a mut self, peer_bytes: &[u8], our_partial: &[u8]) -> &'a [u8] {
        debug_assert_eq!(peer_bytes.len(), our_partial.len());
        for (r, (p, mine)) in self.recv.iter_mut().zip(peer_bytes.iter().zip(our_partial)) {
            *r = r.wrapping_add(*p).wrapping_add(*mine); // both contributions
        }
        let _ = our_partial; // folded above — the borrow ends here
        &self.recv // zero-copy forward: the wire reads what we reduced
    }
}

#[test]
fn the_forwarded_view_is_the_receive_buffer() {
    let mut hop = CutThroughHop { recv: vec![0_u8; 4096] };
    let peer = vec![1_u8; 4096];
    let ours = vec![2_u8; 4096];
    let view = hop.step(&peer, &ours);
    assert_eq!(view[0], 3); // peer + ours folded into the recv buffer
    assert_eq!(view.len(), 4096);
    // exactly ONE buffer exists behind the hop — the staging pair is gone
    let resolved: Vec<u8> = view.to_vec();
    assert_eq!(resolved, hop.recv); // the forwarded view IS the recv buffer
}
"
        .to_string(),
    }
}
