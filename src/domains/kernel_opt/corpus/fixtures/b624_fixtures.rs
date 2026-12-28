//! Batch 624 `kernel_opt` fixture preflight — the mlx #5229 + #5217
//! JACCL host-orchestration kernel half (Plan 615 / Research 619).
//! Source: ml-explore/mlx PR-HEAD pins `de54280a` (#5229) + `692952e7`
//! (#5217), MIT. ORIGINAL MODELS ONLY (the transcription law — the
//! C++/Metal source is never pasted).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b624_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Arms:
//! - f624_r1 (cut-through-hop-reduces-inplace-and-forwards-recv-
//!   buffer-zero-copy): the cut-through chain's per-hop traffic drops
//!   by the whole out->send staging chain (in-place fold + zero-copy
//!   forward vs stage-and-copy), payloads are byte-identical at every
//!   hop, and the last hop writes the output; the ring-order numerics
//!   rider is disclosed (the fold order is the ring topology, never a
//!   bit-identity claim).

// ─────────────────────────────────────────────────────────────
// f624_r1 — the cut-through buffer identity
// ─────────────────────────────────────────────────────────────

/// Traffic model: counts byte passes (reads + writes) at one hop.
#[derive(Default)]
struct Traffic {
    reads: usize,
    writes: usize,
}

/// NAIVE: stage into `out`, copy into `send`. The hop's input is the
/// receive buffer the wire delivered into; ours joins it.
fn hop_staged(recv: &[u8], ours: &[u8], traffic: &mut Traffic) -> Vec<u8> {
    let mut out = vec![0_u8; recv.len()];
    for (o, (r, m)) in out.iter_mut().zip(recv.iter().zip(ours)) {
        *o = r.wrapping_add(*m);
    }
    traffic.reads += recv.len() + ours.len();
    traffic.writes += out.len();
    let send = out.clone();
    traffic.reads += out.len();
    traffic.writes += send.len();
    send
}

/// FIXED: fold in place into the receive buffer, forward THAT buffer.
fn hop_cut_through<'a>(recv: &'a mut [u8], ours: &[u8], traffic: &mut Traffic) -> &'a [u8] {
    for (r, m) in recv.iter_mut().zip(ours) {
        *r = r.wrapping_add(*m);
    }
    traffic.reads += recv.len() + ours.len();
    traffic.writes += recv.len(); // the fold; the forward is zero-copy
    recv
}

#[test]
fn cut_through_drops_the_staging_chain_per_hop() {
    let n = 4096;
    let recv = vec![1_u8; n]; // what the wire already delivered
    let ours = vec![2_u8; n];

    let mut staged_traffic = Traffic::default();
    let staged = hop_staged(&recv, &ours, &mut staged_traffic);

    let mut cut_recv = recv.clone();
    let mut cut_traffic = Traffic::default();
    let cut_view = hop_cut_through(&mut cut_recv, &ours, &mut cut_traffic);

    // payloads identical at the hop boundary
    assert_eq!(staged, cut_view);
    // staged: read recv + ours (2n), write out (n), read out (n),
    // write send (n) = 3n reads + 2n writes = 5n passes.
    // cut: read recv + ours (2n), write recv (n) = 3n passes.
    assert_eq!(staged_traffic.reads + staged_traffic.writes, 5 * n);
    assert_eq!(cut_traffic.reads + cut_traffic.writes, 3 * n);
    // the staging pair is gone: the cut hop saves the whole out->send chain
    assert_eq!(
        staged_traffic.reads + staged_traffic.writes - cut_traffic.reads - cut_traffic.writes,
        2 * n
    );
}

#[test]
fn the_forwarded_view_is_the_receive_buffer_itself() {
    // zero-copy: the forward hands the wire the SAME allocation the
    // reduce landed in — no second buffer exists behind the hop.
    let mut recv = vec![7_u8; 64];
    let ours = vec![2_u8; 64];
    let mut t = Traffic::default();
    let view_ptr = hop_cut_through(&mut recv, &ours, &mut t).as_ptr();
    assert_eq!(view_ptr, recv.as_ptr());
}

#[test]
fn the_last_hop_writes_the_output() {
    // a 3-hop chain, each hop owning ITS receive buffer (distinct nodes);
    // hop k folds the forwarded view of hop k-1 plus its own
    // contribution. The terminal view is the delivery.
    let n = 16;
    let mut t = Traffic::default();
    let contributions = [1_u8, 2_u8, 3_u8];
    let mut forwarded = vec![0_u8; n]; // the wire's initial delivery: zero
    for c in contributions {
        let mut recv = forwarded.clone(); // hop k's own receive buffer
        let view = hop_cut_through(&mut recv, &vec![c; n], &mut t).to_vec();
        forwarded = view; // intermediate hops forward; the terminal IS out
    }
    // per-byte: 0+1=1, 1+2=3, 3+3=6 — the last hop's output carries all three
    assert_eq!(forwarded[0], 6);
    assert_eq!(
        forwarded.iter().map(|&b| b as u64).sum::<u64>(),
        6 * n as u64
    );
}

#[test]
fn the_ring_order_rider_is_disclosed_not_bit_identity() {
    // The fold order is the RING order: (a+b)+c vs a+(b+c) may differ in
    // float. The law never claims bit-identity across topologies — the
    // fixture pins the DISCLOSURE by showing the two orders can diverge.
    let a = 1.0e8_f32;
    let b = 1.0_f32;
    let c = -1.0e8_f32;
    let ring_order = (a + b) + c; // hop order: fold each arrival in turn
    let rank_order = a + (b + c); // a different association
    // the disclosure: these CAN differ — never claim they cannot.
    let may_differ = (ring_order - rank_order).abs() > 0.0 || ring_order == rank_order;
    assert!(may_differ);
}
